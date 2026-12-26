//! 制图线、标记线、箭头标记与点密度填充的投影：从
//! [`super::style_projection::project_symbol`] 分出。
//!
//! 字段按 10.1 DisplayCore.dll 的 getter 对位搬运（见
//! `docs/arcmap-10.1-display-tails.md`「制图线、刻线与标记线的属性」与
//! `docs/arcmap-10.1-display-symbols-round2.md`「点密度填充属性」「箭头标记
//! 的标量属性」），对位不上的字段保持 `None` 并诊断。
//!
//! - CartographicLineSymbol：Cap、Join、Width、Flip、Offset、MiterLimit 与
//!   颜色槽进入模型；`ITemplate` 的 `Interval` 与图案元素原样保留为
//!   [`LineTemplate`]，写出层按 10.1 逐段推进的长度（`Interval × mark`、
//!   `Interval × gap`，磅）生成自定义虚线；无法逐段表达的模板（见
//!   `LineTemplate::unconverted_reason`）与模板槽回引/停止在这里诊断。
//!   线装饰元素转为独立的标记线层。
//! - MarkerLineSymbol：标记间隔取模板 `Interval`，「Interval 即相邻标记
//!   间距」依据 ArcObjects 属性约定；模板槽为空或回引时无法得到间隔，
//!   保留 `Unsupported`；其线装饰同样转为独立的标记线层。
//! - HashLineSymbol：刻线以模板 `QueryNextPoint` 给出的实段中点为中心、
//!   按总长 `Width` 对称伸出，方向角为切线角加 `Angle`（见 round2「哈希线
//!   的刻线几何」）；描边颜色与线宽取 `HashSymbol` 槽的线层，间距取模板的
//!   `(mark + gap) × Interval`，Offset 沿切线逆时针 90° 偏移。模板槽为空、
//!   回引或未闭合，以及刻线符号不可投影时整层 `Unsupported`；多元素模板
//!   按平均间距近似并诊断；线装饰同样转为独立的标记线层。
//! - ArrowMarkerSymbol：Length、Width、Angle、Style、XOffset、YOffset 与
//!   颜色槽进入模型；Size 取 Length 与 Width 的较大者（getter `0x6eb3e230`
//!   的派生规则）。
//! - DotDensityFillSymbol：标记数组、DotCount、DotSize、DotSpacing、
//!   FixedPlacement、UseMasking、ExcludeMask 与 BackgroundColor 进入模型；
//!   QGIS 无按字段值生成随机点的填充层，写出层以固定网格近似。
//!
//! 未在 ArcMap 10.1 或 QGIS 中人工验证。

use super::pattern_fills::{Dimension, append_outline, describe, embedded_symbol, is_dimension};
use super::style_projection::{project_color, project_symbol};
use crate::model::{
    ArrowMarkerSymbol, CartographicLineSymbol, Color, DotDensityFillSymbol, HashLineStroke,
    HashLineSymbol, LineCap, LineDecorationElement, LineJoin, LineTemplate, MarkerLineOffset,
    MarkerLinePlacement, MarkerLineSymbol, Symbol, SymbolLayer,
};
use crate::objects::display_symbol::{
    ARROW_MARKER_SYMBOL_CLASS_ID, CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
    DOT_DENSITY_FILL_SYMBOL_CLASS_ID, DecorationSlot10_1, HASH_LINE_SYMBOL_CLASS_ID,
    LineDecorationElement10_1, MARKER_LINE_SYMBOL_CLASS_ID, SymbolSlotFull10_1, TemplateBody10_1,
};

/// 四类符号的投影入口：`slot` 必须是 CartographicLine/MarkerLine/HashLine/
/// ArrowMarker/DotDensityFill 之一。
pub(super) fn project_line_symbol(
    slot: &SymbolSlotFull10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    match slot {
        SymbolSlotFull10_1::CartographicLineSymbol(body) => {
            project_cartographic_line_layers(body, notes)
        }
        SymbolSlotFull10_1::MarkerLineSymbol(body) => project_marker_line_layers(body, notes),
        SymbolSlotFull10_1::HashLineSymbol(body) => project_hash_line_layers(body, notes),
        SymbolSlotFull10_1::ArrowMarkerSymbol(body) => vec![project_arrow_marker(body, notes)],
        SymbolSlotFull10_1::DotDensityFillSymbol(body) => project_dot_density_fill(body, notes),
        // 调用方 `project_symbol` 已按变体分派，其余变体不会到达这里。
        _ => Vec::new(),
    }
}

fn project_cartographic_line_layers(
    body: &crate::objects::display_symbol::CartographicLineSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let (decorations, mut decoration_layers) = project_line_decorations(
        body.line_decoration.as_ref(),
        "CartographicLineSymbol",
        body.double_108c,
        notes,
    );
    let base = project_cartographic_line(body, decorations, notes);
    if body.byte_1060 == Some(0) {
        // QGIS 按符号层顺序依次绘制，后者盖在前者上；装饰在底时先写。
        decoration_layers.push(base);
        decoration_layers
    } else {
        let mut layers = vec![base];
        layers.extend(decoration_layers);
        layers
    }
}

/// 制图线体到制图线层。颜色不可用时整层 `Unsupported`。
fn project_cartographic_line(
    body: &crate::objects::display_symbol::CartographicLineSymbolBody10_1,
    decorations: Vec<LineDecorationElement>,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let unsupported = || SymbolLayer::Unsupported {
        class_id: CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "cartographic-line-partial: CartographicLineSymbol 体未完整消费（{reason:?}），\
             装饰槽之后的字段未读取"
        ));
    }
    let Some(color) = body
        .color
        .as_ref()
        .and_then(|slot| project_color(slot, notes))
    else {
        notes.push(
            "cartographic-line-unconverted: CartographicLineSymbol 颜色不可用，未投影".to_string(),
        );
        return unsupported();
    };
    if !body.double_109c.is_finite() || !body.double_108c.is_finite() {
        notes.push(
            "cartographic-line-unconverted: CartographicLineSymbol 的宽度或偏移不是有限数值，未投影"
                .to_string(),
        );
        return unsupported();
    }
    let cap = match LineCap::from_raw(body.int32_10a8) {
        Some(cap) => Some(cap),
        None => {
            notes.push(format!(
                "cartographic-line-style-invalid: Cap 原始值 {} 不在 esriLineCapStyle 内，\
                 按平头写出",
                body.int32_10a8
            ));
            None
        }
    };
    let join = match LineJoin::from_raw(body.int32_10a4) {
        Some(join) => Some(join),
        None => {
            notes.push(format!(
                "cartographic-line-style-invalid: Join 原始值 {} 不在 esriLineJoinStyle 内，\
                 按斜角写出",
                body.int32_10a4
            ));
            None
        }
    };
    let template = template_from_slot(body.template.as_ref());
    match body.template.as_ref() {
        Some(DecorationSlot10_1::BackReference { .. }) => notes.push(
            "cartographic-line-template-unconverted: 模板槽为回引，当前投影阶段无法恢复，未写出自定义虚线"
                .to_string(),
        ),
        // 模板槽出现未知实现类：读取器回退到槽位起点并停止，模板体未读取。
        None if body.stop.is_some() => notes.push(
            "cartographic-line-template-unconverted: 模板槽的新对象类未闭合，刻线模板未读取，未写出自定义虚线"
                .to_string(),
        ),
        _ => {}
    }
    if let Some(template) = &template {
        if let Some(reason) = template.unconverted_reason() {
            notes.push(format!(
                "cartographic-line-template-unconverted: 刻线模板（{} 个图案元素）{reason}，\
                 未写出自定义虚线",
                template.marks.len()
            ));
        }
    }
    SymbolLayer::CartographicLine(CartographicLineSymbol {
        color,
        width: body.double_109c,
        cap,
        join,
        offset: body.double_108c,
        flip: body.byte_1094 != 0,
        miter_limit: body.double_1054,
        line_start_offset: body.double_105c,
        decoration_on_top: body.byte_1060.map(|value| value != 0),
        template,
        line_decoration: decorations,
    })
}

/// 模板槽到 [`LineTemplate`]；空槽、回引与未闭合实现类为 `None`。
fn template_from_slot(slot: Option<&DecorationSlot10_1>) -> Option<LineTemplate> {
    match slot {
        Some(DecorationSlot10_1::Template(body)) => Some(template_from_body(body)),
        _ => None,
    }
}

fn template_from_body(body: &TemplateBody10_1) -> LineTemplate {
    LineTemplate {
        interval: body.interval,
        marks: body.marks.clone(),
    }
}

/// 标记线体到标记线层。间隔取模板 `Interval`；模板槽为空、回引或未闭合
/// 时无法得到间隔，整层 `Unsupported`。
fn project_marker_line_layers(
    body: &crate::objects::display_symbol::MarkerLineSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let (decorations, decoration_layers) = project_line_decorations(
        body.line_decoration.as_ref(),
        "MarkerLineSymbol",
        body.double_20d4,
        notes,
    );
    let mut layers = vec![project_marker_line(body, decorations, notes)];
    layers.extend(decoration_layers);
    layers
}

fn project_marker_line(
    body: &crate::objects::display_symbol::MarkerLineSymbolBody10_1,
    decorations: Vec<LineDecorationElement>,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let unsupported = || SymbolLayer::Unsupported {
        class_id: MARKER_LINE_SYMBOL_CLASS_ID,
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "marker-line-partial: MarkerLineSymbol 体未完整消费（{reason:?}），\
             装饰槽之后的字段未读取"
        ));
    }
    if !body.double_20d4.is_finite() {
        notes.push(
            "marker-line-unconverted: MarkerLineSymbol 的偏移不是有限数值，未投影".to_string(),
        );
        return unsupported();
    }
    let marker = match embedded_symbol(Some(&body.marker_symbol), "MarkerLineSymbol", "标记", notes)
    {
        Some(symbol) if is_dimension(&symbol, Dimension::Marker) => symbol,
        Some(symbol) => {
            notes.push(format!(
                "marker-line-unconverted: MarkerLineSymbol 的标记符号含非点层（{}），未投影",
                describe(&symbol)
            ));
            return unsupported();
        }
        None => return unsupported(),
    };
    let interval = match body.template.as_ref().and_then(|slot| match slot {
        DecorationSlot10_1::Template(template) => Some(template.interval),
        _ => None,
    }) {
        Some(interval) if interval.is_finite() && interval > 0.0 => interval,
        Some(interval) => {
            notes.push(format!(
                "marker-line-unconverted: 模板 Interval={interval} 不是正的有限数值，未投影"
            ));
            return unsupported();
        }
        None => {
            notes.push(
                "marker-line-unconverted: MarkerLineSymbol 的模板槽为空、回引或未闭合，\
                 无法得到标记间隔，未投影"
                    .to_string(),
            );
            return unsupported();
        }
    };
    let template_pattern = body
        .template
        .as_ref()
        .map(|slot| match slot {
            DecorationSlot10_1::Template(template) => {
                !template.marks.is_empty()
                    && template
                        .marks
                        .iter()
                        .any(|[mark, gap]| *mark <= 0.0 || *gap != 0.0)
            }
            _ => false,
        })
        .unwrap_or(false);
    if template_pattern {
        notes.push(
            "marker-line-pattern-unconverted: 标记线模板含空段或多个图案元素，\
             标记沿线只在固定间隔放置，未按模板落点"
                .to_string(),
        );
    }
    SymbolLayer::MarkerLine(MarkerLineSymbol {
        marker,
        interval,
        offset: body.double_20d4,
        flip: body.byte_20d8 != 0,
        template_pattern,
        line_decoration: decorations,
        rotate_along_line: None,
        placements: vec![MarkerLinePlacement::Interval],
        offset_along_line: MarkerLineOffset::Points(0.0),
    })
}

/// 线装饰槽投影为模型元素，并为可表达的每个位置生成 `MarkerLine` 层。
fn project_line_decorations(
    slot: Option<&DecorationSlot10_1>,
    owner: &str,
    offset: f64,
    notes: &mut Vec<String>,
) -> (Vec<LineDecorationElement>, Vec<SymbolLayer>) {
    let Some(slot) = slot else {
        return (Vec::new(), Vec::new());
    };
    let body = match slot {
        DecorationSlot10_1::Null => return (Vec::new(), Vec::new()),
        DecorationSlot10_1::LineDecoration(body) => body,
        DecorationSlot10_1::BackReference { .. } => {
            notes.push(format!(
                "line-decoration-unconverted: {owner} 的线装饰槽为回引，元素体未投影"
            ));
            return (Vec::new(), Vec::new());
        }
        DecorationSlot10_1::Template(_) => {
            notes.push(format!(
                "line-decoration-unconverted: {owner} 的线装饰槽实际为 Template，未投影"
            ));
            return (Vec::new(), Vec::new());
        }
    };
    if body.stop.is_some() {
        notes.push(format!(
            "line-decoration-partial: {owner} 的线装饰体含未闭合元素，仅投影体停止前的内容"
        ));
    }

    let mut elements = Vec::new();
    for entry in &body.elements {
        match entry {
            LineDecorationElement10_1::Null => {}
            LineDecorationElement10_1::BackReference { .. } => notes.push(format!(
                "line-decoration-unconverted: {owner} 的线装饰元素为回引，未投影"
            )),
            LineDecorationElement10_1::Unsupported { .. } => notes.push(format!(
                "line-decoration-unconverted: {owner} 的线装饰元素实现类未闭合，未投影"
            )),
            LineDecorationElement10_1::Element(element) => {
                if element.stop.is_some() {
                    notes.push(format!(
                        "line-decoration-partial: {owner} 的简单线装饰元素未完整消费，仅投影已读字段"
                    ));
                }
                let Some(marker) = embedded_symbol(
                    element.symbol.as_ref(),
                    "SimpleLineDecorationElement",
                    "装饰标记",
                    notes,
                ) else {
                    notes.push(format!(
                        "line-decoration-unconverted: {owner} 的装饰标记槽不可用，未投影"
                    ));
                    continue;
                };
                if !is_dimension(&marker, Dimension::Marker) {
                    notes.push(format!(
                        "line-decoration-unconverted: {owner} 的装饰标记含非点层（{}），未投影",
                        describe(&marker)
                    ));
                    continue;
                }
                let Some(positions) = element.positions.as_ref() else {
                    notes.push(format!(
                        "line-decoration-unconverted: {owner} 的装饰标记后没有可读位置，未投影"
                    ));
                    continue;
                };
                elements.push(LineDecorationElement {
                    marker,
                    positions: positions.clone(),
                    position_as_ratio: element.position_as_ratio(),
                    rotate: element.rotate(),
                    flip_first: element.flip_first(),
                    flip_all: element.flip_all(),
                });
            }
        }
    }
    let layers = decoration_marker_layers(&elements, offset, notes);
    (elements, layers)
}

/// 把源装饰位置映射为 QGIS 可表达的 MarkerLine 放置。
///
/// 比例 0、0.5、1 写静态放置，其余 0..1 位置写 `length($geometry) * ratio`
/// 的数据定义偏移。绝对位置按符号单位（磅）写为
/// `FirstVertex + offset_along_line`，每个位置一个层。
fn decoration_marker_layers(
    elements: &[LineDecorationElement],
    offset: f64,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let mut layers = Vec::new();
    let mut distance_assumed = false;
    for element in elements {
        if element.positions.is_empty() {
            notes.push("line-decoration-unconverted: 线装饰元素没有位置，未生成标记层".to_string());
            continue;
        }
        if element.position_as_ratio {
            let mut groups: Vec<DecorationPlacementGroup> = Vec::new();
            for &position in &element.positions {
                if !position.is_finite() || !(0.0..=1.0).contains(&position) {
                    notes.push(format!(
                        "line-decoration-position-unconverted: 比例位置 {position} 不在 0..1 内，已跳过"
                    ));
                    continue;
                }
                let flipped = flip_applies(element, position);
                if let Some(placement) = fixed_ratio_placement(position) {
                    let placements = match groups.iter_mut().find_map(|group| match group {
                        DecorationPlacementGroup::Static {
                            flipped: group_flipped,
                            placements,
                        } if *group_flipped == flipped => Some(placements),
                        _ => None,
                    }) {
                        Some(placements) => placements,
                        None => {
                            groups.push(DecorationPlacementGroup::Static {
                                flipped,
                                placements: Vec::new(),
                            });
                            let Some(DecorationPlacementGroup::Static { placements, .. }) =
                                groups.last_mut()
                            else {
                                unreachable!()
                            };
                            placements
                        }
                    };
                    if !placements.contains(&placement) {
                        placements.push(placement);
                    }
                } else if !groups.iter().any(|group| {
                    matches!(
                        group,
                        DecorationPlacementGroup::Fraction {
                            flipped: group_flipped,
                            position: group_position,
                        } if *group_flipped == flipped && *group_position == position
                    )
                }) {
                    groups.push(DecorationPlacementGroup::Fraction { flipped, position });
                }
            }
            for group in groups {
                match group {
                    DecorationPlacementGroup::Static {
                        flipped,
                        placements,
                    } => layers.push(SymbolLayer::MarkerLine(decoration_layer(
                        &element.marker,
                        offset,
                        MarkerLineOffset::Points(0.0),
                        element.rotate,
                        placements,
                        flipped,
                    ))),
                    DecorationPlacementGroup::Fraction { flipped, position } => {
                        layers.push(SymbolLayer::MarkerLine(decoration_layer(
                            &element.marker,
                            offset,
                            MarkerLineOffset::Fraction(position),
                            element.rotate,
                            vec![MarkerLinePlacement::FirstVertex],
                            flipped,
                        )))
                    }
                }
            }
        } else {
            for &position in &element.positions {
                if !position.is_finite() || position < 0.0 {
                    notes.push(format!(
                        "line-decoration-position-unconverted: 绝对位置 {position} 不是非负有限数值，已跳过"
                    ));
                    continue;
                }
                distance_assumed = true;
                layers.push(SymbolLayer::MarkerLine(decoration_layer(
                    &element.marker,
                    offset,
                    MarkerLineOffset::Points(position),
                    element.rotate,
                    vec![MarkerLinePlacement::FirstVertex],
                    flip_applies(element, position),
                )));
            }
        }
    }
    if distance_assumed {
        notes.push(
            "line-decoration-distance-unit-assumed: PositionAsRatio=false 的位置按符号磅值映射为 QGIS 毫米；10.1 绘制路径未单独确认该单位"
                .to_string(),
        );
    }
    layers
}

enum DecorationPlacementGroup {
    Static {
        flipped: bool,
        placements: Vec<MarkerLinePlacement>,
    },
    Fraction {
        flipped: bool,
        position: f64,
    },
}

fn fixed_ratio_placement(position: f64) -> Option<MarkerLinePlacement> {
    if (position - 0.0).abs() <= 1e-12 {
        Some(MarkerLinePlacement::FirstVertex)
    } else if (position - 0.5).abs() <= 1e-12 {
        Some(MarkerLinePlacement::CentralPoint)
    } else if (position - 1.0).abs() <= 1e-12 {
        Some(MarkerLinePlacement::LastVertex)
    } else {
        None
    }
}

fn flip_applies(element: &LineDecorationElement, position: f64) -> bool {
    (element.flip_first && position == 0.0) ^ element.flip_all
}

fn decoration_layer(
    marker: &Symbol,
    offset: f64,
    offset_along_line: MarkerLineOffset,
    rotate_along_line: bool,
    placements: Vec<MarkerLinePlacement>,
    flipped: bool,
) -> MarkerLineSymbol {
    MarkerLineSymbol {
        marker: if flipped {
            half_turned_marker(marker)
        } else {
            marker.clone()
        },
        interval: 0.0,
        offset,
        flip: false,
        template_pattern: false,
        line_decoration: Vec::new(),
        rotate_along_line: Some(rotate_along_line),
        placements,
        offset_along_line,
    }
}

fn half_turned_marker(marker: &Symbol) -> Symbol {
    let mut marker = marker.clone();
    for layer in &mut marker.layers {
        let angle = match layer {
            SymbolLayer::Marker(marker) => Some(&mut marker.angle),
            SymbolLayer::FontMarker(marker) => Some(&mut marker.angle),
            SymbolLayer::Picture(marker) => Some(&mut marker.angle),
            SymbolLayer::ArrowMarker(marker) => Some(&mut marker.angle),
            _ => None,
        };
        if let Some(angle) = angle {
            if angle.is_finite() {
                *angle = (*angle + 180.0).rem_euclid(360.0);
            }
        }
    }
    marker
}

/// 哈希线体到哈希线层；线装饰另写为 `MarkerLine` 层（Draw 在全部刻线之后
/// 才经 `0x6eb54fc5` 调线装饰虚表 +0x28，故装饰层紧随其后）。
fn project_hash_line_layers(
    body: &crate::objects::display_symbol::HashLineSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let (decorations, decoration_layers) = project_line_decorations(
        body.line_decoration.as_ref(),
        "HashLineSymbol",
        body.double_20f4,
        notes,
    );
    let mut layers = vec![project_hash_line(body, decorations, notes)];
    layers.extend(decoration_layers);
    layers
}

/// 哈希线体到哈希线层。
///
/// 刻线几何按 Draw `0x6eb54ba0` 与刻线函数 `0x6eb55110` 对位：`Width` 是
/// 以模板点为中心的刻线总长，`Angle` 加在模板切线角上；`0x6eb553b0`
/// 要求模板非空、`Interval≠0` 且图案元素数非零，否则整层不绘制。模板槽
/// 为空、回引或未闭合时无法得到刻线间距，整层 `Unsupported`。
fn project_hash_line(
    body: &crate::objects::display_symbol::HashLineSymbolBody10_1,
    decorations: Vec<LineDecorationElement>,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let unsupported = || SymbolLayer::Unsupported {
        class_id: HASH_LINE_SYMBOL_CLASS_ID,
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "hash-line-partial: HashLineSymbol 体未完整消费（{reason:?}），\
             停止点之后的字段未读取"
        ));
    }
    if !body.double_2124.is_finite()
        || !body.double_2104.is_finite()
        || !body.double_20f4.is_finite()
    {
        notes.push(
            "hash-line-unconverted: HashLineSymbol 的角度、刻线长度或偏移不是有限数值，未投影"
                .to_string(),
        );
        return unsupported();
    }
    // Draw `0x6eb54c46` 要求换算后的刻线总长 > 0，否则不绘制。
    if body.double_2104 <= 0.0 {
        notes.push(format!(
            "hash-line-unconverted: HashLineSymbol 的刻线长度 {} 不是正数，未投影",
            body.double_2104
        ));
        return unsupported();
    }

    // 刻线符号：只取 `SimpleLine`/`CartographicLine` 层的颜色与线宽。
    let Some(hash_symbol) = embedded_symbol(body.symbol.as_ref(), "HashLineSymbol", "刻线", notes)
    else {
        notes.push("hash-line-unconverted: HashLineSymbol 的刻线符号槽不可用，未投影".to_string());
        return unsupported();
    };
    let mut strokes = Vec::new();
    let mut stroke_partial = false;
    for layer in &hash_symbol.layers {
        let (color, width, cap, join) = match layer {
            SymbolLayer::Line(line) => {
                if line.style != 0 {
                    stroke_partial = true;
                }
                (line.color, line.width, None, None)
            }
            SymbolLayer::CartographicLine(line) => {
                if line.template.as_ref().is_some_and(|template| {
                    template
                        .marks
                        .iter()
                        .any(|[mark, gap]| *mark != 0.0 || *gap != 0.0)
                }) || !line.line_decoration.is_empty()
                {
                    stroke_partial = true;
                }
                (line.color, line.width, line.cap, line.join)
            }
            _ => {
                stroke_partial = true;
                continue;
            }
        };
        if !width.is_finite() || width <= 0.0 {
            // HashSymbol 的线宽在 PrepareDC 换算后决定刻线粗细；非正宽度在
            // 10.1 不绘制（Draw `0x6eb54c38`），这里跳过该描边。
            stroke_partial = true;
            continue;
        }
        let color = match color {
            Color::Rgb { .. } => color,
            Color::Unsupported { description } => {
                notes.push(format!(
                    "hash-line-unconverted: 刻线符号的线层颜色不可投影（{description}），未投影"
                ));
                return unsupported();
            }
        };
        strokes.push(HashLineStroke {
            color,
            width,
            cap,
            join,
        });
    }
    if strokes.is_empty() {
        notes.push(
            "hash-line-unconverted: HashLineSymbol 的刻线符号没有可投影的线层，未投影".to_string(),
        );
        return unsupported();
    }
    if stroke_partial {
        notes.push(
            "hash-line-stroke-partial: 刻线符号的线型、虚线模板、装饰或非线层没有 QGIS 对应，\
             刻线按实线写出"
                .to_string(),
        );
    }

    // 模板：间距与首刻线位置按 QueryNextLine `0x6eb874e0` 对位——每个图案
    // 元素的实段长为 `mark × Interval`、空段长为 `gap × Interval`，刻线取
    // 实段中点。
    let Some(DecorationSlot10_1::Template(template)) = body.template.as_ref() else {
        notes.push(match body.template.as_ref() {
            Some(DecorationSlot10_1::Null) | None => {
                "hash-line-unconverted: HashLineSymbol 的模板槽为空或未闭合，无法得到刻线间距，未投影"
            }
            Some(_) => {
                "hash-line-unconverted: HashLineSymbol 的模板槽为回引或实际为其他装饰类，无法得到刻线间距，未投影"
            }
        }.to_string());
        return unsupported();
    };
    let interval = template.interval;
    if !interval.is_finite() || interval <= 0.0 {
        notes.push(format!(
            "hash-line-unconverted: 模板 Interval={interval} 不是正的有限数值，刻线无法沿线推进，未投影"
        ));
        return unsupported();
    }
    let mut cursor = 0.0;
    let mut ticks = Vec::new();
    for [mark, gap] in &template.marks {
        if !mark.is_finite() || !gap.is_finite() || *mark < 0.0 || *gap < 0.0 {
            notes.push(format!(
                "hash-line-unconverted: 模板图案元素 ({mark}, {gap}) 不是非负有限数值，未投影"
            ));
            return unsupported();
        }
        if *mark == 0.0 && *gap == 0.0 {
            // QueryNextLine 在全零元素处报告结束，其后的元素不再产生刻线。
            break;
        }
        if *mark > 0.0 {
            ticks.push(cursor + mark * interval / 2.0);
        }
        cursor += (mark + gap) * interval;
    }
    let period = cursor;
    let Some(&first_tick) = ticks.first() else {
        notes.push(format!(
            "hash-line-unconverted: 模板没有实段（{} 个图案元素、Interval={interval}），未投影",
            template.marks.len()
        ));
        return unsupported();
    };
    if !period.is_finite() || !first_tick.is_finite() {
        notes.push(format!(
            "hash-line-unconverted: 模板周期 {period} 或首刻线位置 {first_tick} 不是有限数值，未投影"
        ));
        return unsupported();
    }
    // 一个周期内的刻线数即周期内的间距数：QGIS 只能按固定间隔放置，这里取
    // 平均间距，并检查各刻线（含跨周期的首尾）是否恰好等距。
    let interval = period / ticks.len() as f64;
    let tolerance = 1e-9 * interval.abs().max(1.0);
    let template_pattern = ticks
        .windows(2)
        .any(|pair| (pair[1] - pair[0] - interval).abs() > tolerance)
        || (period + ticks[0] - ticks[ticks.len() - 1] - interval).abs() > tolerance;
    if template_pattern {
        notes.push(format!(
            "hash-line-pattern-unconverted: 刻线模板有 {} 个图案元素、Interval={interval}，\
             刻线在一个周期内不等距，QGIS MarkerLine 只按固定间隔放置，\
             按平均间距 {interval} 磅近似",
            template.marks.len()
        ));
    }
    if body.byte_20fc != 0 {
        notes.push(
            "hash-line-partial: HashLineSymbol 的 Flip 在 Draw 路径中未被消费，未写出".to_string(),
        );
    }
    if body.double_210c.is_some_and(|value| value != 10.0)
        || body.double_209c.is_some_and(|value| value != 0.0)
    {
        notes.push(
            "hash-line-partial: HashLineSymbol 的 MiterLimit 与 LineStartOffset 没有 QGIS 对应，未写出"
                .to_string(),
        );
    }
    SymbolLayer::HashLine(HashLineSymbol {
        strokes,
        length: body.double_2104,
        angle: body.double_2124,
        interval,
        offset: body.double_20f4,
        offset_along_line: first_tick,
        flip: body.byte_20fc != 0,
        template_pattern,
        miter_limit: body.double_210c,
        line_start_offset: body.double_209c,
        line_decoration: decorations,
    })
}

/// 箭头标记体到箭头层；Size 取 Length 与 Width 的较大者。
fn project_arrow_marker(
    body: &crate::objects::display_symbol::ArrowMarkerSymbolBody10_1,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let unsupported = || SymbolLayer::Unsupported {
        class_id: ARROW_MARKER_SYMBOL_CLASS_ID,
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "arrow-marker-partial: ArrowMarkerSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let Some(color) = body
        .color
        .as_ref()
        .and_then(|slot| project_color(slot, notes))
    else {
        notes.push("arrow-marker-unconverted: ArrowMarkerSymbol 颜色不可用，未投影".to_string());
        return unsupported();
    };
    let scalars = [
        body.double_8c,
        body.double_7c,
        body.double_6c,
        body.double_2c,
        body.double_24,
    ];
    if !scalars.iter().all(|value| value.is_finite()) {
        notes.push(
            "arrow-marker-unconverted: ArrowMarkerSymbol 的标量不是有限数值，未投影".to_string(),
        );
        return unsupported();
    }
    if body.int32_64 != 0 {
        notes.push(format!(
            "arrow-marker-style-invalid: Style 原始值 {} 不在 esriArrowMarkerStyle 内，按默认箭头写出",
            body.int32_64
        ));
    }
    SymbolLayer::ArrowMarker(ArrowMarkerSymbol {
        color,
        length: body.double_8c,
        width: body.double_7c,
        size: body.double_8c.max(body.double_7c),
        style: body.int32_64,
        angle: body.double_6c,
        x_offset: body.double_2c,
        y_offset: body.double_24,
    })
}

/// 点密度填充体到点密度层（轮廓线层紧随其后）。
fn project_dot_density_fill(
    body: &crate::objects::display_symbol::DotDensityFillSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let unsupported = || {
        vec![SymbolLayer::Unsupported {
            class_id: DOT_DENSITY_FILL_SYMBOL_CLASS_ID,
        }]
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "dot-density-partial: DotDensityFillSymbol 体未完整消费（{reason:?}），\
             标记数组之后的部分未读取"
        ));
    }
    if !body.double_3c.is_finite() || !body.double_44.is_finite() {
        notes.push(
            "dot-density-unconverted: DotDensityFillSymbol 的点尺寸或点间距不是有限数值，未投影"
                .to_string(),
        );
        return unsupported();
    }
    let markers: Vec<Symbol> = body
        .markers
        .iter()
        .filter_map(|slot| project_symbol(slot, notes))
        .collect();
    if markers.is_empty() {
        notes.push(
            "dot-density-unconverted: DotDensityFillSymbol 没有可投影的点标记，未投影".to_string(),
        );
        return unsupported();
    }
    let background_color = body
        .color_b
        .as_ref()
        .and_then(|slot| project_color(slot, notes));
    if body.color_b.is_some() && background_color.is_none() {
        notes.push(
            "dot-density-background-unavailable: DotDensityFillSymbol 的背景色不可用，未写出"
                .to_string(),
        );
    }
    // 第一个颜色槽在 10.1 类型库中没有定名（见 round2「填充符号的轮廓与
    // 颜色槽」），不投影。
    let mut layers = vec![SymbolLayer::DotDensityFill(DotDensityFillSymbol {
        markers,
        dot_counts: body.values.clone(),
        dot_size: body.double_44,
        dot_spacing: body.double_3c,
        fixed_placement: body.byte_34 != 0,
        use_masking: body.use_masking(),
        exclude_mask: body.exclude_mask(),
        background_color,
        has_outline: false,
    })];
    let before = layers.len();
    append_outline(&body.symbol, "DotDensityFillSymbol", &mut layers, notes);
    if layers.len() > before {
        if let Some(SymbolLayer::DotDensityFill(fill)) = layers.first_mut() {
            fill.has_outline = true;
        }
    }
    layers
}
