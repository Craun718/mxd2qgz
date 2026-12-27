//! 渐变、线与点状填充符号的投影：从
//! [`super::style_projection::project_symbol`] 分出，只处理
//! GradientFillSymbol、LineFillSymbol 与 MarkerFillSymbol 三类。
//!
//! - 渐变填充的 `IColorRamp` 槽展开为按位置升序的停靠点：
//!   `AlgorithmicColorRamp` 为起止两色，`PresetColorRamp` 为等距 N 色，
//!   `MultiPartColorRamp` 按子渐变权重把各段接到同一条 0..1 轴上（权重
//!   参与原生 `CreateRamp` 的颜色数分配，见 `docs/mxd-terra-host-color.md`）。
//!   `RandomColorRamp` 在运行期按种子随机生成颜色，没有可保存的停靠点；
//!   未知实现类、回引与颜色不可换算的色带都保留 `Unsupported` 并诊断。
//! - 线填充与点状填充的内嵌符号经 `project_symbol` 递归投影后原样保留，
//!   写出层嵌入为 QGIS 图案填充的子符号；内嵌符号为空、没有可写出的同维度
//!   层或标量不是有限数时整层降级为 `Unsupported`。
//! - 三类的轮廓槽与图片填充一致：能投影为线层的轮廓紧随填充层写出，
//!   非线层不写出并说明。
//!
//! 标量对位见 `docs/arcmap-10.1-display-symbols-round2.md`「三种填充符号的
//! 标量属性」。角度方向、Separation 是线心间距还是线缘间距均未由 10.1
//! 原生取证确认；投影结果只在读取器契约内成立，未在 ArcMap 10.1 或 QGIS
//! 中人工验证。

use super::style_projection::{project_color, project_symbol};
use crate::model::{
    Color, GradientFillSymbol, LinePatternFillSymbol, PointPatternFillSymbol, Symbol, SymbolLayer,
};
use crate::objects::color_ramp::ColorRampSlot10_1;
use crate::objects::display_color::ColorSlot10_1;
use crate::objects::display_symbol::{
    GRADIENT_FILL_SYMBOL_CLASS_ID, LINE_FILL_SYMBOL_CLASS_ID, MARKER_FILL_SYMBOL_CLASS_ID,
    SymbolSlotFull10_1,
};
use crate::storage::class_id_hex;

/// 三类填充符号的投影入口：`slot` 必须是 Gradient/Line/MarkerFill 之一。
pub(super) fn project_pattern_fill(
    slot: &SymbolSlotFull10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    match slot {
        SymbolSlotFull10_1::GradientFillSymbol(body) => project_gradient_fill(body, notes),
        SymbolSlotFull10_1::LineFillSymbol(body) => project_line_fill(body, notes),
        SymbolSlotFull10_1::MarkerFillSymbol(body) => project_marker_fill(body, notes),
        // 调用方 `project_symbol` 已按变体分派，其余变体不会到达这里。
        _ => Vec::new(),
    }
}

/// GradientFillSymbol 体到渐变填充层（轮廓线层紧随其后）。
///
/// 流内 double/int32 依次为 GradientPercentage、IntervalCount、GradientAngle
/// 与 Style（getter `0x6ebbcc30`、`0x6eb514d0`、`0x6ebbe3f0`、
/// `0x6eb51310`）。体在标量前停止、色带不可展开或角度不是有限数时保留
/// `Unsupported`。
fn project_gradient_fill(
    body: &crate::objects::display_symbol::GradientFillSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let unsupported = || {
        vec![SymbolLayer::Unsupported {
            class_id: GRADIENT_FILL_SYMBOL_CLASS_ID,
        }]
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "gradient-fill-unconverted: GradientFillSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let (Some(percentage), Some(interval_count), Some(angle), Some(int32s)) =
        (body.double_44, body.int32_2c, body.double_24, body.int32s)
    else {
        notes.push(
            "gradient-fill-unconverted: GradientFillSymbol 体在标量字段前停止，未投影".to_string(),
        );
        return unsupported();
    };
    if !angle.is_finite() || !percentage.is_finite() {
        notes.push(
            "gradient-fill-unconverted: GradientFillSymbol 的角度或百分比不是有限数值，未投影"
                .to_string(),
        );
        return unsupported();
    }
    let Some(stops) = gradient_stops(body.color_ramp.as_ref(), notes) else {
        return unsupported();
    };
    let mut layers = vec![SymbolLayer::GradientFill(GradientFillSymbol {
        stops,
        angle,
        percentage,
        interval_count: Some(interval_count),
        style: Some(int32s[0]),
    })];
    append_outline(&body.symbol, "GradientFillSymbol", &mut layers, notes);
    layers
}

/// `IColorRamp` 槽到停靠点；不可展开时返回 `None` 并记录原因。
fn gradient_stops(
    slot: Option<&ColorRampSlot10_1>,
    notes: &mut Vec<String>,
) -> Option<Vec<(f64, Color)>> {
    let Some(slot) = slot else {
        notes
            .push("gradient-ramp-unconverted: GradientFillSymbol 的色带槽未达，未投影".to_string());
        return None;
    };
    let stops = match slot {
        ColorRampSlot10_1::Null => {
            notes.push(
                "gradient-ramp-unconverted: GradientFillSymbol 的色带槽为空引用，未投影"
                    .to_string(),
            );
            return None;
        }
        ColorRampSlot10_1::BackReference { class_id, key } => {
            notes.push(format!(
                "gradient-ramp-unconverted: GradientFillSymbol 的色带槽为回引（类 {}，键 {key}），\
                 体不在本槽，未投影",
                class_id_hex(class_id)
            ));
            return None;
        }
        ColorRampSlot10_1::Random(_) => {
            notes.push(
                "gradient-ramp-unconverted: RandomColorRamp 在运行期按种子随机生成颜色，\
                 没有可写出的停靠点，未投影"
                    .to_string(),
            );
            return None;
        }
        ColorRampSlot10_1::Algorithmic(body) => {
            let [first, second] = &body.colors;
            match (first, second) {
                (Some(first), Some(second)) => {
                    vec![(0.0, ramp_color(first)), (1.0, ramp_color(second))]
                }
                _ => {
                    notes.push(
                        "gradient-ramp-unconverted: AlgorithmicColorRamp 的起止颜色槽未达，未投影"
                            .to_string(),
                    );
                    return None;
                }
            }
        }
        ColorRampSlot10_1::Preset(body) => {
            if body.colors.is_empty() {
                notes.push(
                    "gradient-ramp-unconverted: PresetColorRamp 没有颜色，未投影".to_string(),
                );
                return None;
            }
            let last = (body.colors.len() - 1) as f64;
            if body.colors.len() == 1 {
                let only = ramp_color(&body.colors[0]);
                vec![(0.0, only), (1.0, only)]
            } else {
                body.colors
                    .iter()
                    .enumerate()
                    .map(|(index, color)| (index as f64 / last, ramp_color(color)))
                    .collect()
            }
        }
        ColorRampSlot10_1::MultiPart(body) => multipart_stops(body, notes)?,
    };
    if stops
        .iter()
        .any(|(_, color)| matches!(color, Color::Unsupported { .. }))
    {
        notes.push(
            "gradient-ramp-unconverted: 色带含不可用的颜色槽（空槽、回引或未闭合实现类），\
             停靠点不完整，未投影"
                .to_string(),
        );
        return None;
    }
    Some(stops)
}

fn ramp_color(slot: &ColorSlot10_1) -> Color {
    let mut notes = Vec::new();
    project_color(slot, &mut notes).unwrap_or(Color::Unsupported {
        description: "色带颜色槽为空、回引或未闭合",
    })
}

/// MultiPartColorRamp 的子渐变按权重接到一条 0..1 轴：每个子渐变占
/// `weight_i / Σweight` 的区间，其停靠点线性映射进该区间。权重缺失
/// （旧版本）按原生默认 1.0；非正或非有限值同样回退 1.0 并说明。
fn multipart_stops(
    body: &crate::objects::color_ramp::MultiPartColorRampBody10_1,
    notes: &mut Vec<String>,
) -> Option<Vec<(f64, Color)>> {
    if body.ramps.is_empty() {
        notes.push("gradient-ramp-unconverted: MultiPartColorRamp 没有子渐变，未投影".to_string());
        return None;
    }
    let mut weights = Vec::with_capacity(body.ramps.len());
    for index in 0..body.ramps.len() {
        let weight = body
            .loaded_weight_bits(index)
            .map(f64::from_bits)
            .filter(|weight| weight.is_finite() && *weight > 0.0);
        match weight {
            Some(weight) => weights.push(weight),
            None => {
                notes.push(format!(
                    "gradient-ramp-weight-assumed: MultiPartColorRamp 第 {} 个子渐变的权重缺失、\
                     非正或不是有限数值，按原生旧版本默认 1.0 处理",
                    index + 1
                ));
                weights.push(1.0);
            }
        }
    }
    let total: f64 = weights.iter().sum();
    if !(total.is_finite() && total > 0.0) {
        notes.push(
            "gradient-ramp-unconverted: MultiPartColorRamp 没有可用的子渐变权重，未投影"
                .to_string(),
        );
        return None;
    }
    let mut stops = Vec::new();
    let mut start = 0.0;
    for (index, sub) in body.ramps.iter().enumerate() {
        let end = if index + 1 == body.ramps.len() {
            1.0
        } else {
            (start + weights[index] / total).min(1.0)
        };
        let Some(sub_stops) = gradient_stops(Some(sub), notes) else {
            notes.push(format!(
                "gradient-ramp-unconverted: MultiPartColorRamp 第 {} 个子渐变不可展开，整个色带未投影",
                index + 1
            ));
            return None;
        };
        stops.extend(
            sub_stops
                .into_iter()
                .map(|(position, color)| (start + (end - start) * position.clamp(0.0, 1.0), color)),
        );
        start = end;
    }
    Some(stops)
}

/// LineFillSymbol 体到线填充层（轮廓线层紧随其后）。
///
/// 三个连续 double 依次为 Angle、Offset、Separation（getter `0x6eb76df0`、
/// `0x6eb5d280`、`0x6eb5d310`）。填充线符号为空或没有可写出的线层时整层
/// 降级为 `Unsupported`。
fn project_line_fill(
    body: &crate::objects::display_symbol::LineFillSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let unsupported = || {
        vec![SymbolLayer::Unsupported {
            class_id: LINE_FILL_SYMBOL_CLASS_ID,
        }]
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "line-pattern-unconverted: LineFillSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let Some([angle, offset, separation]) = body.doubles else {
        notes.push(
            "line-pattern-unconverted: LineFillSymbol 体在标量字段前停止，未投影".to_string(),
        );
        return unsupported();
    };
    if ![angle, offset, separation]
        .iter()
        .all(|value| value.is_finite())
    {
        notes.push(
            "line-pattern-unconverted: LineFillSymbol 的角度、偏移或间距不是有限数值，未投影"
                .to_string(),
        );
        return unsupported();
    }
    let line = match embedded_symbol(body.symbol_a.as_ref(), "LineFillSymbol", "填充线", notes) {
        Some(symbol) if is_dimension(&symbol, Dimension::Line) => symbol,
        Some(symbol) => {
            notes.push(format!(
                "line-pattern-unconverted: LineFillSymbol 的填充线符号含非线层（{}），未投影",
                describe(&symbol)
            ));
            return unsupported();
        }
        None => return unsupported(),
    };
    let mut layers = vec![SymbolLayer::LinePatternFill(LinePatternFillSymbol {
        line,
        angle,
        offset,
        separation,
    })];
    append_outline(&body.symbol_b, "LineFillSymbol", &mut layers, notes);
    layers
}

/// MarkerFillSymbol 体到点状填充层（轮廓线层紧随其后）。
///
/// 四个连续 double 依次为 XOffset、YOffset、XSeparation、YSeparation，末尾
/// double 为 GridAngle（getter `0x6eb5fe40`、`0x6eb5fea0`、`0x6eb54600`、
/// `0x6eb5ff90`、`0x6eb5fa90`）。标记符号为空或没有可写出的点层时整层
/// 降级为 `Unsupported`。
fn project_marker_fill(
    body: &crate::objects::display_symbol::MarkerFillSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let unsupported = || {
        vec![SymbolLayer::Unsupported {
            class_id: MARKER_FILL_SYMBOL_CLASS_ID,
        }]
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "point-pattern-unconverted: MarkerFillSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let scalars = [
        body.double_74,
        body.double_6c,
        body.double_64,
        body.double_5c,
        body.double_c.unwrap_or(0.0),
    ];
    if !scalars.iter().all(|value| value.is_finite()) {
        notes.push(
            "point-pattern-unconverted: MarkerFillSymbol 的偏移、间距或网格角度不是有限数值，未投影"
                .to_string(),
        );
        return unsupported();
    }
    let marker = match embedded_symbol(body.symbol_a.as_ref(), "MarkerFillSymbol", "填充点", notes)
    {
        Some(symbol) if is_dimension(&symbol, Dimension::Marker) => symbol,
        Some(symbol) => {
            notes.push(format!(
                "point-pattern-unconverted: MarkerFillSymbol 的填充点符号含非点层（{}），未投影",
                describe(&symbol)
            ));
            return unsupported();
        }
        None => return unsupported(),
    };
    let mut layers = vec![SymbolLayer::PointPatternFill(PointPatternFillSymbol {
        marker,
        x_offset: body.double_74,
        y_offset: body.double_6c,
        x_separation: body.double_64,
        y_separation: body.double_5c,
        style: body.int32_7c,
        grid_angle: body.double_c,
    })];
    append_outline(&body.symbol_b, "MarkerFillSymbol", &mut layers, notes);
    layers
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Dimension {
    Marker,
    Line,
}

/// 内嵌符号槽到投影符号：空槽、回引、不可投影或没有可写出层时返回 `None`
/// 并说明。
pub(super) fn embedded_symbol(
    slot: Option<&SymbolSlotFull10_1>,
    what: &str,
    role: &str,
    notes: &mut Vec<String>,
) -> Option<Symbol> {
    let slot = slot?;
    if matches!(slot, SymbolSlotFull10_1::Null) {
        notes.push(format!("{what} 的{role}符号槽为空，未投影"));
        return None;
    }
    let symbol = project_symbol(slot, notes)?;
    if !symbol
        .layers
        .iter()
        .any(|layer| !matches!(layer, SymbolLayer::Unsupported { .. }))
    {
        notes.push(format!("{what} 的{role}符号没有可写出的符号层，未投影"));
        return None;
    }
    Some(symbol)
}

/// 符号的可写出层是否全部属于给定维度。
pub(super) fn is_dimension(symbol: &Symbol, dimension: Dimension) -> bool {
    symbol.layers.iter().all(|layer| match (dimension, layer) {
        (_, SymbolLayer::Unsupported { .. }) => true,
        (Dimension::Marker, SymbolLayer::Marker(_))
        | (Dimension::Marker, SymbolLayer::FontMarker(_))
        | (Dimension::Marker, SymbolLayer::Picture(_))
        | (Dimension::Marker, SymbolLayer::ArrowMarker(_))
        | (Dimension::Line, SymbolLayer::Line(_))
        | (Dimension::Line, SymbolLayer::PictureLine(_))
        | (Dimension::Line, SymbolLayer::CartographicLine(_))
        | (Dimension::Line, SymbolLayer::MarkerLine(_))
        | (Dimension::Line, SymbolLayer::HashLine(_)) => true,
        _ => false,
    })
}

/// 是否为线维度的层（可作为填充符号的轮廓写出）。
pub(super) fn is_line_layer(layer: &SymbolLayer) -> bool {
    matches!(
        layer,
        SymbolLayer::Line(_) | SymbolLayer::CartographicLine(_)
    )
}

/// 轮廓槽（`IFillSymbol::Outline`）的线层紧随填充层；非线层与空槽只说明。
pub(super) fn append_outline(
    slot: &Option<SymbolSlotFull10_1>,
    what: &str,
    layers: &mut Vec<SymbolLayer>,
    notes: &mut Vec<String>,
) {
    match slot.as_ref() {
        None | Some(SymbolSlotFull10_1::Null) => {}
        Some(slot) => match project_symbol(slot, notes) {
            Some(symbol) => {
                let mut outline_layers = 0;
                for layer in symbol.layers {
                    if is_line_layer(&layer) {
                        layers.push(layer);
                        outline_layers += 1;
                    } else {
                        notes.push(format!("{what} 的轮廓符号不是线层，未写出轮廓"));
                    }
                }
                if outline_layers == 0 {
                    notes.push(format!("{what} 的轮廓符号未产生线层，未写出轮廓"));
                }
            }
            None => notes.push(format!("{what} 的轮廓符号槽为回引，未写出轮廓")),
        },
    }
}

/// 符号层的类别说明（不含颜色或数值）。
pub(super) fn describe(symbol: &Symbol) -> String {
    let names: Vec<&str> = symbol
        .layers
        .iter()
        .map(|layer| match layer {
            SymbolLayer::Marker(_) => "点",
            SymbolLayer::FontMarker(_) => "字体标记",
            SymbolLayer::Picture(_) => "图片标记",
            SymbolLayer::Line(_) => "线",
            SymbolLayer::PictureLine(_) => "图片线",
            SymbolLayer::Fill(_) => "面",
            SymbolLayer::PictureFill(_) => "图片面",
            SymbolLayer::GradientFill(_) => "渐变面",
            SymbolLayer::LinePatternFill(_) => "线填充面",
            SymbolLayer::PointPatternFill(_) => "点状填充面",
            SymbolLayer::CartographicLine(_) => "制图线",
            SymbolLayer::MarkerLine(_) => "标记线",
            SymbolLayer::HashLine(_) => "哈希线",
            SymbolLayer::ArrowMarker(_) => "箭头标记",
            SymbolLayer::DotDensityFill(_) => "点密度面",
            SymbolLayer::Unsupported { .. } => "未支持",
        })
        .collect();
    names.join("、")
}
