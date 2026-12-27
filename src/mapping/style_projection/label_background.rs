//! `ITextSymbol::Background` 槽（BalloonCallout / LineCallout / SimpleLineCallout
//! / MarkerTextBackground）到模型文字背景与引线的投影。
//!
//! 字段语义以 10.1 原生虚表 getter 对位为准（DisplayCore.dll 10.1.0.3035，
//! 证据见 `docs/arcmap-10.1-display-slots-round3.md` 末节「字段语义复核与
//! 枚举取证」）：
//!
//! - Balloon：`style` 即 `IBalloonCallout::Style`（`esriBalloonCalloutStyle`：
//!   0 矩形、1 圆角矩形、2 椭圆）；`margins` 为 `ITextMargins` 的
//!   [Left, Top, Right, Bottom]；`symbol` 为 `IBalloonCallout::Symbol`
//!   （IFillSymbol）；`rounded_rate` 实为 `ICallout::LeaderTolerance`，
//!   不是圆角，本模块不使用。
//! - Line：`symbols` = [Border(IFillSymbol), AccentBar(ILineSymbol),
//!   LeaderLine(ILineSymbol)]；`double_1` = `Gap`；`style` 即
//!   `ILineCallout::Style`（`esriLineCalloutStyle`）；`margins` =
//!   [Left, Right, Top, Bottom, LeaderTolerance]。
//! - SimpleLine：`line_symbol` 即 `ISimpleLineCallout::LineSymbol`；
//!   `double_1` = `LeaderTolerance`、`short_1` = `AutoSnap`，没有背景。
//! - MarkerTextBackground：`symbol` 即 `IMarkerTextBackground::Symbol`，
//!   `short_1` = `ScaleToFit`。
//!
//! 本模块只搬运读取器已确认的字段：背景主色取填充符号单层主色（渐变取首
//! 色），轮廓取简单线轮廓；引线保留整只线符号。边距单位按 ArcObjects
//! 属性惯例假定为磅，10.1 原生 setter 只原样存储，未经运行取证确认。
//! AccentBar、AnchorPoint、LeaderTolerance、AutoSnap、ScaleToFit 与
//! `esriLineCalloutStyle` 的形态语义没有 QGIS 对应，不进入模型。

use crate::model::{
    Color, LabelBackground, LabelBackgroundShape, LabelCallout, LabelCalloutKind, Symbol,
    SymbolLayer,
};
use crate::objects::callout_background::CalloutSlot10_1;
use crate::objects::display_symbol::{SymbolSlotFull10_1, SymbolStop10_1};
use crate::objects::element_body::TextSymbolBody10_1;
use crate::storage::class_id_hex;

/// 10.1 esriDisplay.olb `esriBalloonCalloutStyle`。
const BALLOON_STYLE_RECTANGLE: i32 = 0;
const BALLOON_STYLE_ROUNDED_RECTANGLE: i32 = 1;
const BALLOON_STYLE_OVAL: i32 = 2;

/// `ITextSymbol::Background` 槽到 `(文字背景, 引线)`。
///
/// 槽未到达（TextSymbol 体在背景槽前停止）或为空时均为 `None` 且不诊断；
/// 回引、嵌套停止、样式值不在枚举内或符号不可投影时诊断
/// `label-background-partial` / `label-callout-partial` 并保留 `None`。
pub fn project_label_background(
    text: &TextSymbolBody10_1,
    class_name: &str,
    notes: &mut Vec<String>,
) -> (Option<LabelBackground>, Option<LabelCallout>) {
    let Some(slot) = &text.background else {
        return (None, None);
    };
    match slot {
        CalloutSlot10_1::Null => (None, None),
        CalloutSlot10_1::BackReference { class_id, key } => {
            notes.push(format!(
                "label-background-partial: 标注类 {class_name:?} 的文字背景为回引（类 {}，\
                 键 {key}），体不在本槽，未投影",
                class_id_hex(class_id)
            ));
            (None, None)
        }
        CalloutSlot10_1::Balloon(body) => {
            if let Some(stop) = &body.stop {
                notes.push(stop_note(class_name, "BalloonCallout", stop));
                return (None, None);
            }
            let shape = match body.style {
                BALLOON_STYLE_RECTANGLE => LabelBackgroundShape::Rectangle,
                BALLOON_STYLE_ROUNDED_RECTANGLE => LabelBackgroundShape::RoundedRectangle,
                BALLOON_STYLE_OVAL => LabelBackgroundShape::Oval,
                other => {
                    notes.push(format!(
                        "label-background-partial: 标注类 {class_name:?} 的 BalloonCallout \
                         样式原始值 {other} 不在 10.1 esriBalloonCalloutStyle 枚举内\
                         （0 矩形、1 圆角矩形、2 椭圆），未写文字背景"
                    ));
                    return (None, None);
                }
            };
            let Some(fill) = fill_colors(&body.symbol, "BalloonCallout.Symbol", class_name, notes)
            else {
                return (None, None);
            };
            (
                Some(LabelBackground {
                    shape,
                    fill_color: Some(fill.color),
                    margin_left_pt: Some(f64::from_bits(body.margins[0])),
                    margin_top_pt: Some(f64::from_bits(body.margins[1])),
                    margin_right_pt: Some(f64::from_bits(body.margins[2])),
                    margin_bottom_pt: Some(f64::from_bits(body.margins[3])),
                    outline_color: fill.outline_color,
                    outline_width_pt: fill.outline_width,
                    marker: None,
                    style: Some(body.style),
                }),
                None,
            )
        }
        CalloutSlot10_1::Line(body) => {
            if let Some(stop) = &body.stop {
                notes.push(stop_note(class_name, "LineCallout", stop));
                return (None, None);
            }
            // Border 为空是合法状态（只有引线、没有边框），不诊断。
            let background = if matches!(body.symbols[0], SymbolSlotFull10_1::Null) {
                None
            } else {
                fill_colors(&body.symbols[0], "LineCallout.Border", class_name, notes).map(|fill| {
                    LabelBackground {
                        shape: LabelBackgroundShape::Rectangle,
                        fill_color: Some(fill.color),
                        margin_left_pt: Some(f64::from_bits(body.margins[0])),
                        margin_right_pt: Some(f64::from_bits(body.margins[1])),
                        margin_top_pt: Some(f64::from_bits(body.margins[2])),
                        margin_bottom_pt: Some(f64::from_bits(body.margins[3])),
                        outline_color: fill.outline_color,
                        outline_width_pt: fill.outline_width,
                        marker: None,
                        style: None,
                    }
                })
            };
            let callout = project_callout(
                Some(&body.symbols[2]),
                "LineCallout.LeaderLine",
                class_name,
                notes,
            )
            .map(|symbol| LabelCallout {
                kind: LabelCalloutKind::Line,
                symbol,
                style: Some(body.style),
                gap: Some(f64::from_bits(body.double_1)),
            });
            (background, callout)
        }
        CalloutSlot10_1::SimpleLine(body) => {
            if let Some(stop) = &body.stop {
                notes.push(stop_note(class_name, "SimpleLineCallout", stop));
                return (None, None);
            }
            let callout = project_callout(
                body.line_symbol.as_ref(),
                "SimpleLineCallout.LineSymbol",
                class_name,
                notes,
            )
            .map(|symbol| LabelCallout {
                kind: LabelCalloutKind::SimpleLine,
                symbol,
                style: None,
                gap: None,
            });
            (None, callout)
        }
        CalloutSlot10_1::MarkerBackground(body) => {
            if let Some(stop) = &body.stop {
                notes.push(stop_note(class_name, "MarkerTextBackground", stop));
                return (None, None);
            }
            let Some(symbol) = marker_symbol(
                &body.symbol,
                "MarkerTextBackground.Symbol",
                class_name,
                notes,
            ) else {
                return (None, None);
            };
            (
                Some(LabelBackground {
                    shape: LabelBackgroundShape::Marker,
                    fill_color: marker_primary_color(&symbol),
                    margin_left_pt: None,
                    margin_right_pt: None,
                    margin_top_pt: None,
                    margin_bottom_pt: None,
                    outline_color: None,
                    outline_width_pt: None,
                    marker: Some(symbol),
                    style: None,
                }),
                None,
            )
        }
    }
}

/// 嵌套停止的诊断。
fn stop_note(class_name: &str, what: &str, stop: &SymbolStop10_1) -> String {
    let (class_id, key) = match stop {
        SymbolStop10_1::Slot { class_id, key, .. }
        | SymbolStop10_1::NestedIncomplete { class_id, key } => (*class_id, *key),
    };
    format!(
        "label-background-partial: 标注类 {class_name:?} 的 {what} 体在嵌套槽停止\
         （类 {}，键 {key}），背景与引线未投影",
        class_id_hex(&class_id)
    )
}

/// 填充类符号槽的主色与轮廓。
struct FillColors {
    color: Color,
    outline_color: Option<Color>,
    outline_width: Option<f64>,
}

/// 已投影的填充类符号槽 → 背景主色与轮廓。
///
/// 只接受单层符号：SimpleFill 取填充色与简单线轮廓，渐变填充取首色，点与线
/// 符号按主色（与光晕同法）；图片、图案、标记线与未细化层没有可取的主色。
/// 槽为空、回引、多层或不可取色时诊断 `label-background-partial`。
fn fill_colors(
    slot: &SymbolSlotFull10_1,
    what: &str,
    class_name: &str,
    notes: &mut Vec<String>,
) -> Option<FillColors> {
    if matches!(slot, SymbolSlotFull10_1::Null) {
        notes.push(format!(
            "label-background-partial: 标注类 {class_name:?} 的 {what} 槽为空，\
             没有填充色，未写文字背景"
        ));
        return None;
    }
    let symbol = super::project_symbol(slot, notes)?;
    let mut layers = symbol.layers.iter();
    let layer = layers.next()?;
    if layers.next().is_some() {
        notes.push(format!(
            "label-background-partial: 标注类 {class_name:?} 的 {what} 是多层符号，\
             主色不可唯一确定，未写文字背景"
        ));
        return None;
    }
    match layer {
        SymbolLayer::Fill(fill) => Some(FillColors {
            color: fill.color,
            outline_color: fill.outline.as_ref().map(|line| line.color),
            outline_width: fill.outline.as_ref().map(|line| line.width),
        }),
        SymbolLayer::GradientFill(gradient) => {
            gradient.stops.first().map(|(_, color)| FillColors {
                color: *color,
                outline_color: None,
                outline_width: None,
            })
        }
        SymbolLayer::Marker(marker) => Some(FillColors {
            color: marker.color,
            outline_color: None,
            outline_width: None,
        }),
        SymbolLayer::FontMarker(font_marker) => Some(FillColors {
            color: font_marker.color,
            outline_color: None,
            outline_width: None,
        }),
        SymbolLayer::ArrowMarker(arrow) => Some(FillColors {
            color: arrow.color,
            outline_color: None,
            outline_width: None,
        }),
        SymbolLayer::Line(line) => Some(FillColors {
            color: line.color,
            outline_color: None,
            outline_width: None,
        }),
        SymbolLayer::CartographicLine(line) => Some(FillColors {
            color: line.color,
            outline_color: None,
            outline_width: None,
        }),
        SymbolLayer::Picture(_)
        | SymbolLayer::PictureFill(_)
        | SymbolLayer::PictureLine(_)
        | SymbolLayer::LinePatternFill(_)
        | SymbolLayer::PointPatternFill(_)
        | SymbolLayer::MarkerLine(_)
        | SymbolLayer::HashLine(_)
        | SymbolLayer::DotDensityFill(_) => {
            notes.push(format!(
                "label-background-partial: 标注类 {class_name:?} 的 {what} 是图片或图案\
                 符号，没有可取的主色，未写文字背景"
            ));
            None
        }
        SymbolLayer::Unsupported { class_id } => {
            notes.push(format!(
                "label-background-partial: 标注类 {class_name:?} 的 {what} 符号类 {} \
                 未细化为模型符号层，未写文字背景",
                class_id_hex(class_id)
            ));
            None
        }
    }
}

/// 引线符号槽 → 整只线符号。
///
/// 只接受全部层都是线类的符号；图片线需要侧车文件，在写出层另行拒绝。
/// 槽为空、符号不可投影或不是线符号时诊断 `label-callout-partial`。
fn project_callout(
    slot: Option<&SymbolSlotFull10_1>,
    what: &str,
    class_name: &str,
    notes: &mut Vec<String>,
) -> Option<Symbol> {
    let Some(slot) = slot else {
        return None;
    };
    if matches!(slot, SymbolSlotFull10_1::Null) {
        notes.push(format!(
            "label-callout-partial: 标注类 {class_name:?} 的 {what} 槽为空，未写引线"
        ));
        return None;
    }
    let symbol = super::project_symbol(slot, notes)?;
    if !is_line_symbol(&symbol) {
        notes.push(format!(
            "label-callout-partial: 标注类 {class_name:?} 的 {what} 不是可投影的线符号\
             （层为 {:?}），未写引线",
            symbol.layers.iter().map(layer_kind).collect::<Vec<_>>()
        ));
        return None;
    }
    Some(symbol)
}

/// 标记背景符号槽 → 整只点符号；非点符号或不可投影时诊断。
fn marker_symbol(
    slot: &SymbolSlotFull10_1,
    what: &str,
    class_name: &str,
    notes: &mut Vec<String>,
) -> Option<Symbol> {
    if matches!(slot, SymbolSlotFull10_1::Null) {
        notes.push(format!(
            "label-background-partial: 标注类 {class_name:?} 的 {what} 槽为空，未写文字背景"
        ));
        return None;
    }
    let symbol = super::project_symbol(slot, notes)?;
    if !is_marker_symbol(&symbol) {
        notes.push(format!(
            "label-background-partial: 标注类 {class_name:?} 的 {what} 不是可投影的点符号\
             （层为 {:?}），未写文字背景",
            symbol.layers.iter().map(layer_kind).collect::<Vec<_>>()
        ));
        return None;
    }
    Some(symbol)
}

/// 标记背景的主色（首层简单点/字体标记色），仅供诊断与模型记录。
fn marker_primary_color(symbol: &Symbol) -> Option<Color> {
    symbol.layers.iter().find_map(|layer| match layer {
        SymbolLayer::Marker(marker) => Some(marker.color),
        SymbolLayer::FontMarker(font_marker) => Some(font_marker.color),
        SymbolLayer::ArrowMarker(arrow) => Some(arrow.color),
        _ => None,
    })
}

/// 全部层都是线类（与写出层 `symbol_dimension` 的线维度判据一致）。
fn is_line_symbol(symbol: &Symbol) -> bool {
    !symbol.layers.is_empty()
        && symbol.layers.iter().all(|layer| {
            matches!(
                layer,
                SymbolLayer::Line(_)
                    | SymbolLayer::CartographicLine(_)
                    | SymbolLayer::MarkerLine(_)
                    | SymbolLayer::HashLine(_)
                    | SymbolLayer::PictureLine(_)
            )
        })
}

/// 全部层都是点类（与写出层 `symbol_dimension` 的点维度判据一致）。
fn is_marker_symbol(symbol: &Symbol) -> bool {
    !symbol.layers.is_empty()
        && symbol.layers.iter().all(|layer| {
            matches!(
                layer,
                SymbolLayer::Marker(_)
                    | SymbolLayer::FontMarker(_)
                    | SymbolLayer::Picture(_)
                    | SymbolLayer::ArrowMarker(_)
            )
        })
}

fn layer_kind(layer: &SymbolLayer) -> &'static str {
    match layer {
        SymbolLayer::Marker(_) => "Marker",
        SymbolLayer::FontMarker(_) => "FontMarker",
        SymbolLayer::Picture(_) => "Picture",
        SymbolLayer::PictureFill(_) => "PictureFill",
        SymbolLayer::PictureLine(_) => "PictureLine",
        SymbolLayer::GradientFill(_) => "GradientFill",
        SymbolLayer::LinePatternFill(_) => "LinePatternFill",
        SymbolLayer::PointPatternFill(_) => "PointPatternFill",
        SymbolLayer::CartographicLine(_) => "CartographicLine",
        SymbolLayer::MarkerLine(_) => "MarkerLine",
        SymbolLayer::HashLine(_) => "HashLine",
        SymbolLayer::ArrowMarker(_) => "ArrowMarker",
        SymbolLayer::DotDensityFill(_) => "DotDensityFill",
        SymbolLayer::Line(_) => "Line",
        SymbolLayer::Fill(_) => "Fill",
        SymbolLayer::Unsupported { .. } => "Unsupported",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::objects::display_color::{
        ColorBody10_1, ColorSlot10_1, RGB_COLOR_CLASS_ID, RgbColorBody10_1,
    };
    use crate::objects::display_symbol::{
        SimpleFillSymbolBody10_1, SimpleLineSymbolBody10_1, SimpleMarkerSymbolPrefix10_1,
    };
    use crate::objects::element_body::{FontSlot10_1, NestedEntry10_1};

    fn rgb_color(packed: u32) -> ColorSlot10_1 {
        ColorSlot10_1::Color {
            class_id: RGB_COLOR_CLASS_ID,
            body: ColorBody10_1::Rgb(Box::new(RgbColorBody10_1 {
                key: 1,
                version_outer: 1,
                version_inner: 1,
                branch_flag: 1,
                doubles: None,
                cmyk_raw: Some(packed),
                trailing_byte: 0,
                complement_byte_raw: 0,
            })),
        }
    }

    fn fill_symbol(color: u32, outline: Option<(u32, f64)>) -> SymbolSlotFull10_1 {
        SymbolSlotFull10_1::SimpleFillSymbol(Box::new(SimpleFillSymbolBody10_1 {
            key: 2,
            version: 1,
            color: Some(rgb_color(color)),
            outline: match outline {
                Some((line_color, width)) => line_symbol(line_color, width),
                None => SymbolSlotFull10_1::Null,
            },
            style: Some(0),
            int32_74: None,
            int32_7c: None,
            int32_c: Some(0),
            stop: None,
        }))
    }

    fn line_symbol(color: u32, width: f64) -> SymbolSlotFull10_1 {
        SymbolSlotFull10_1::SimpleLineSymbol(Box::new(SimpleLineSymbolBody10_1 {
            key: 4,
            version: 1,
            color: rgb_color(color),
            width: Some(width),
            style: Some(0),
            int32_7c: None,
            int32_74: None,
            stop: None,
        }))
    }

    fn text_with_background(background: Option<CalloutSlot10_1>) -> TextSymbolBody10_1 {
        TextSymbolBody10_1 {
            version: 4,
            color1: ColorSlot10_1::Null,
            ints_1: [0; 3],
            bytes_1: [0; 2],
            doubles_1: [0.0; 3],
            ints_2: [0; 2],
            color2: ColorSlot10_1::Null,
            group_8a: ([0.0; 2], [0; 2]),
            doubles_2: [0.0; 3],
            byte_2: 0,
            double_3: 0.0,
            int_3: 0,
            double_4: 0.0,
            byte_3: 0,
            raw_path_clsid: [0; 16],
            text_path: NestedEntry10_1::Null,
            background,
            symbol1: NestedEntry10_1::Null,
            fill_symbol: SymbolSlotFull10_1::Null,
            name_string: String::new(),
            double_5: 0.0,
            int_4: 0,
            double_6: 0.0,
            symbol2: SymbolSlotFull10_1::Null,
            font: FontSlot10_1::Null,
            tail_short_1: None,
            tail_path_clsid: None,
            tail_short_2: None,
            stop: None,
            remaining_bytes: 0,
        }
    }

    fn balloon(
        style: i32,
        margins: [f64; 4],
        symbol: SymbolSlotFull10_1,
        stop: Option<SymbolStop10_1>,
    ) -> CalloutSlot10_1 {
        CalloutSlot10_1::Balloon(Box::new(
            crate::objects::callout_background::BalloonCalloutBody10_1 {
                key: 5,
                version: 1,
                style,
                margins: margins.map(f64::to_bits),
                symbol,
                anchor: None,
                rounded_rate: 7.5_f64.to_bits(),
                stop,
            },
        ))
    }

    fn line_callout(border: SymbolSlotFull10_1, leader: SymbolSlotFull10_1) -> CalloutSlot10_1 {
        CalloutSlot10_1::Line(Box::new(
            crate::objects::callout_background::LineCalloutBody10_1 {
                key: 6,
                version: 1,
                symbols: [border, SymbolSlotFull10_1::Null, leader],
                anchor: None,
                double_1: 1.25_f64.to_bits(),
                style: 2,
                margins: [1.0, 2.0, 3.0, 4.0, 5.0].map(f64::to_bits),
                stop: None,
            },
        ))
    }

    #[test]
    fn balloon_styles_map_to_shapes_with_left_top_right_bottom_margins() {
        for (style, shape) in [
            (0, LabelBackgroundShape::Rectangle),
            (1, LabelBackgroundShape::RoundedRectangle),
            (2, LabelBackgroundShape::Oval),
        ] {
            let slot = balloon(
                style,
                [1.0, 2.0, 3.0, 4.0],
                // IColor.RGB 低三字节依次为红、绿、蓝（0x00BBGGRR）。
                fill_symbol(0x00_ff_00, Some((0x00_00_ff, 0.75))),
                None,
            );
            let mut notes = Vec::new();
            let (background, callout) =
                project_label_background(&text_with_background(Some(slot)), "默认", &mut notes);
            assert!(notes.is_empty(), "{notes:?}");
            assert!(callout.is_none());
            let background = background.expect("Balloon 应产出背景");
            assert_eq!(background.shape, shape);
            assert_eq!(background.style, Some(style));
            assert_eq!(
                background.fill_color,
                Some(Color::Rgb {
                    r: 0,
                    g: 255,
                    b: 0,
                    alpha: 255
                })
            );
            assert_eq!(
                background.outline_color,
                Some(Color::Rgb {
                    r: 255,
                    g: 0,
                    b: 0,
                    alpha: 255
                })
            );
            assert_eq!(background.outline_width_pt, Some(0.75));
            // Load 顺序 −0x4c/−0x3c/−0x44/−0x34 = Left/Top/Right/Bottom。
            assert_eq!(background.margin_left_pt, Some(1.0));
            assert_eq!(background.margin_top_pt, Some(2.0));
            assert_eq!(background.margin_right_pt, Some(3.0));
            assert_eq!(background.margin_bottom_pt, Some(4.0));
        }
    }

    #[test]
    fn balloon_unknown_style_and_stop_are_diagnosed() {
        let mut notes = Vec::new();
        let (background, callout) = project_label_background(
            &text_with_background(Some(balloon(9, [0.0; 4], fill_symbol(0, None), None))),
            "默认",
            &mut notes,
        );
        assert!(background.is_none() && callout.is_none());
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with("label-background-partial") && n.contains("样式原始值 9")),
            "{notes:?}"
        );

        let mut notes = Vec::new();
        let stop = SymbolStop10_1::Slot {
            kind: crate::objects::display_symbol::DisplaySlotKind10_1::Symbol,
            class_id: [0x61; 16],
            key: 77,
        };
        let (background, callout) = project_label_background(
            &text_with_background(Some(balloon(
                0,
                [0.0; 4],
                SymbolSlotFull10_1::Null,
                Some(stop),
            ))),
            "默认",
            &mut notes,
        );
        assert!(background.is_none() && callout.is_none());
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with("label-background-partial") && n.contains("嵌套槽停止")),
            "{notes:?}"
        );
    }

    #[test]
    fn line_callout_projects_border_and_leader() {
        let mut notes = Vec::new();
        let (background, callout) = project_label_background(
            &text_with_background(Some(line_callout(
                fill_symbol(0x00_00_ff, None),
                line_symbol(0xff_ff_00, 1.5),
            ))),
            "默认",
            &mut notes,
        );
        assert!(notes.is_empty(), "{notes:?}");
        let background = background.expect("Border 应产出背景");
        assert_eq!(background.shape, LabelBackgroundShape::Rectangle);
        assert!(background.style.is_none());
        // Load 顺序 −0x5c/−0x54/−0x4c/−0x44 = Left/Right/Top/Bottom。
        assert_eq!(background.margin_left_pt, Some(1.0));
        assert_eq!(background.margin_right_pt, Some(2.0));
        assert_eq!(background.margin_top_pt, Some(3.0));
        assert_eq!(background.margin_bottom_pt, Some(4.0));
        let callout = callout.expect("LeaderLine 应产出引线");
        assert_eq!(callout.kind, LabelCalloutKind::Line);
        assert_eq!(callout.style, Some(2));
        assert_eq!(callout.gap, Some(1.25));
        assert!(
            matches!(callout.symbol.layers.as_slice(), [SymbolLayer::Line(line)] if line.width == 1.5)
        );
    }

    #[test]
    fn line_callout_without_border_has_only_leader() {
        let mut notes = Vec::new();
        let (background, callout) = project_label_background(
            &text_with_background(Some(line_callout(
                SymbolSlotFull10_1::Null,
                line_symbol(0xff_ff_00, 1.5),
            ))),
            "默认",
            &mut notes,
        );
        assert!(background.is_none());
        assert!(callout.is_some());
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn line_callout_with_null_leader_is_diagnosed() {
        let mut notes = Vec::new();
        let (background, callout) = project_label_background(
            &text_with_background(Some(line_callout(
                fill_symbol(0, None),
                SymbolSlotFull10_1::Null,
            ))),
            "默认",
            &mut notes,
        );
        assert!(background.is_some());
        assert!(callout.is_none());
        assert!(
            notes.iter().any(|n| n.starts_with("label-callout-partial")),
            "{notes:?}"
        );
    }

    #[test]
    fn simple_line_callout_projects_leader_only() {
        let slot = CalloutSlot10_1::SimpleLine(Box::new(
            crate::objects::callout_background::SimpleLineCalloutBody10_1 {
                key: 7,
                version: 1,
                double_1: 3.0_f64.to_bits(),
                short_1: 1,
                anchor_geometry: None,
                line_symbol: Some(line_symbol(0x12_34_56, 0.5)),
                anchor: None,
                stop: None,
            },
        ));
        let mut notes = Vec::new();
        let (background, callout) =
            project_label_background(&text_with_background(Some(slot)), "默认", &mut notes);
        assert!(background.is_none());
        let callout = callout.expect("LineSymbol 应产出引线");
        assert_eq!(callout.kind, LabelCalloutKind::SimpleLine);
        assert_eq!((callout.style, callout.gap), (None, None));
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn marker_background_projects_marker_symbol() {
        let marker =
            SymbolSlotFull10_1::SimpleMarkerSymbol(Box::new(SimpleMarkerSymbolPrefix10_1 {
                key: 8,
                version: 2,
                color: rgb_color(0xab_cd_ef),
                size: Some(6.0),
                int32_a: Some(0),
                int32_b: None,
                int32_c: None,
                doubles: Some([0.0; 3]),
                byte_flag: None,
                double_ratio: None,
                outline_color: None,
                rotate_short: None,
                stop: None,
            }));
        let slot = CalloutSlot10_1::MarkerBackground(Box::new(
            crate::objects::callout_background::MarkerTextBackgroundBody10_1 {
                key: 9,
                version: 1,
                short_1: 1,
                symbol: marker,
                stop: None,
            },
        ));
        let mut notes = Vec::new();
        let (background, callout) =
            project_label_background(&text_with_background(Some(slot)), "默认", &mut notes);
        assert!(callout.is_none());
        let background = background.expect("标记背景应产出");
        assert_eq!(background.shape, LabelBackgroundShape::Marker);
        assert!(background.marker.is_some());
        assert_eq!(
            background.fill_color,
            Some(Color::Rgb {
                r: 0xef,
                g: 0xcd,
                b: 0xab,
                alpha: 255
            })
        );
        assert!(notes.is_empty(), "{notes:?}");
    }

    #[test]
    fn null_and_absent_slots_are_silent() {
        let mut notes = Vec::new();
        assert_eq!(
            project_label_background(&text_with_background(None), "默认", &mut notes),
            (None, None)
        );
        assert_eq!(
            project_label_background(
                &text_with_background(Some(CalloutSlot10_1::Null)),
                "默认",
                &mut notes
            ),
            (None, None)
        );
        assert!(notes.is_empty(), "{notes:?}");
        let mut notes = Vec::new();
        let slot = CalloutSlot10_1::BackReference {
            class_id: [0x62; 16],
            key: 5,
        };
        let result =
            project_label_background(&text_with_background(Some(slot)), "默认", &mut notes);
        assert_eq!(result, (None, None));
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with("label-background-partial") && n.contains("回引")),
            "{notes:?}"
        );
    }
}
