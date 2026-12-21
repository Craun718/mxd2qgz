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
//!   [`LineTemplate`]，但 `Interval` 如何缩放 mark/gap 在静态导出中没有
//!   消费方，写出层不据此生成虚线（只诊断）。
//! - MarkerLineSymbol：标记间隔取模板 `Interval`，「Interval 即相邻标记
//!   间距」依据 ArcObjects 属性约定；模板槽为空或回引时无法得到间隔，
//!   保留 `Unsupported`。
//! - HashLineSymbol：`IHashLineSymbol::HashSymbol` getter `0x6eb54500` 已把
//!   首槽定名为被刻线的线符号，但刻线模板与该线符号的几何关系（刻线角度、
//!   间距的含义）未闭合，整层保留 `Unsupported` + `hash-line-unconverted`。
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
    ArrowMarkerSymbol, CartographicLineSymbol, DotDensityFillSymbol, LineCap, LineJoin,
    LineTemplate, MarkerLineSymbol, Symbol, SymbolLayer,
};
use crate::objects::display_symbol::DecorationSlot10_1;
use crate::objects::display_symbol::{
    ARROW_MARKER_SYMBOL_CLASS_ID, CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
    DOT_DENSITY_FILL_SYMBOL_CLASS_ID, HASH_LINE_SYMBOL_CLASS_ID, MARKER_LINE_SYMBOL_CLASS_ID,
    SymbolSlotFull10_1, TemplateBody10_1,
};

/// 四类符号的投影入口：`slot` 必须是 CartographicLine/MarkerLine/HashLine/
/// ArrowMarker/DotDensityFill 之一。
pub(super) fn project_line_symbol(
    slot: &SymbolSlotFull10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    match slot {
        SymbolSlotFull10_1::CartographicLineSymbol(body) => {
            vec![project_cartographic_line(body, notes)]
        }
        SymbolSlotFull10_1::MarkerLineSymbol(body) => vec![project_marker_line(body, notes)],
        SymbolSlotFull10_1::HashLineSymbol(body) => vec![project_hash_line(body, notes)],
        SymbolSlotFull10_1::ArrowMarkerSymbol(body) => vec![project_arrow_marker(body, notes)],
        SymbolSlotFull10_1::DotDensityFillSymbol(body) => project_dot_density_fill(body, notes),
        // 调用方 `project_symbol` 已按变体分派，其余变体不会到达这里。
        _ => Vec::new(),
    }
}

/// 制图线体到制图线层。颜色不可用时整层 `Unsupported`。
fn project_cartographic_line(
    body: &crate::objects::display_symbol::CartographicLineSymbolBody10_1,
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
    if let Some(template) = &template {
        if !template.marks.is_empty()
            && template
                .marks
                .iter()
                .any(|[mark, gap]| *mark != 0.0 || *gap != 0.0)
        {
            notes.push(format!(
                "cartographic-line-template-unconverted: 刻线模板有 {} 个图案元素、Interval={}，\
                 模板缩放语义未闭合，未写出自定义虚线",
                template.marks.len(),
                template.interval
            ));
        }
    }
    if body.line_decoration.is_some()
        && !matches!(body.line_decoration, Some(DecorationSlot10_1::Null))
    {
        notes.push(
            "cartographic-line-decoration-unconverted: CartographicLineSymbol 含线装饰，未映射"
                .to_string(),
        );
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
        line_decoration: decoration_has_elements(body.line_decoration.as_ref()),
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

/// 线装饰槽是否含元素（空槽与回引都不算）。
fn decoration_has_elements(slot: Option<&DecorationSlot10_1>) -> bool {
    matches!(
        slot,
        Some(DecorationSlot10_1::LineDecoration(body)) if !body.elements.is_empty()
    )
}

/// 标记线体到标记线层。间隔取模板 `Interval`；模板槽为空、回引或未闭合
/// 时无法得到间隔，整层 `Unsupported`。
fn project_marker_line(
    body: &crate::objects::display_symbol::MarkerLineSymbolBody10_1,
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
        line_decoration: decoration_has_elements(body.line_decoration.as_ref()),
        rotate_along_line: None,
        placement: None,
    })
}

/// 刻线符号：模板与线符号的几何关系未闭合，整层保留 `Unsupported`。
fn project_hash_line(
    body: &crate::objects::display_symbol::HashLineSymbolBody10_1,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let _ = body;
    notes.push(
        "hash-line-unconverted: HashLineSymbol 的刻线模板与被刻线线符号的几何关系未闭合，未投影"
            .to_string(),
    );
    SymbolLayer::Unsupported {
        class_id: HASH_LINE_SYMBOL_CLASS_ID,
    }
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
