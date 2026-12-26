//! `ITextSymbol::Background` 文字背景与标注引线的 QGIS 序列化
//! （`<background>` 与 `<callout>`）。
//!
//! 元素与属性名来自 QGIS 4.4.1-Auckland 的 PyQGIS 实测
//! （`temp/probe_qgis_background.py`，不提交；记录见
//! `docs/arcmap-10.1-display-slots-round3.md`「QGIS 4.4 序列化实测」）。

use super::{attribute, color_value, escape_attribute, format_number};
use crate::model::{Color, LabelBackground, LabelBackgroundShape, LabelClass};
use crate::output::qgis_symbols::{
    ImageRegistry, SymbolDimension, symbol_dimension, symbol_xml_with_images,
};

/// QGIS `QgsTextBackgroundSettings::ShapeType`（QGIS 4.4.0-Auckland 实测：
/// `ShapeRectangle=0`、`ShapeEllipse=2`、`ShapeMarkerSymbol=5`）。
const BACKGROUND_SHAPE_RECTANGLE: u8 = 0;
const BACKGROUND_SHAPE_OVAL: u8 = 2;
const BACKGROUND_SHAPE_MARKER: u8 = 5;

/// QGIS `shapeJoinStyle` 即 Qt `Qt::PenJoinStyle`（4.4 实测 64 读回
/// `BevelJoin`、128 读回 `RoundJoin`；0 为 `MiterJoin`）。
const JOIN_MITER: u8 = 0;
const JOIN_ROUND: u8 = 128;

/// `ITextSymbol::Background` → `<background>`（`QgsTextBackgroundSettings`）。
///
/// 属性名与最小形态来自 QGIS 4.4 实测（见
/// `docs/arcmap-10.1-display-slots-round3.md`「QGIS 4.4 序列化实测」）：
/// `shapeDraw="1"`、`shapeType`、`shapeSizeType="0"`（SizeBuffer：
/// `shapeSizeX/Y` 为水平/垂直边距）、`shapeSizeUnit`、`shapeFillColor`、
/// `shapeBorderColor`、`shapeBorderWidth`、`shapeBorderWidthUnit`、
/// `shapeJoinStyle`。只写属性、不带内嵌 `<symbol>` 时 QGIS 按属性构造默认
/// 简单填充；标记背景（`shapeType="5"`）必须内嵌
/// `<symbol name="markerSymbol">`。
///
/// 近似与缺口（均诊断）：
///
/// - ArcMap 有四边边距，QGIS 缓冲背景只有水平/垂直两个：X 取左右均值、
///   Y 取上下均值，左右或上下不等时诊断 `label-background-approximate`；
///   任一边缺失、非有限或为负时不写尺寸并诊断 `label-background-partial`。
/// - 圆角矩形 QGIS 没有：按矩形加圆角连接（`shapeJoinStyle="128"`）近似
///   并诊断 `label-background-approximate`；矩形用斜接（`0`）保持方角；
///   椭圆无角，不写连接样式。
/// - 填充色未换算（`Color::Unsupported`）时诊断 `unsupported-color` 并省略
///   `shapeFillColor`；轮廓只在颜色与线宽都可用时写出。
/// - 标记背景符号的图片层需要侧车文件：含图片时不写背景并诊断。
pub(super) fn background_element(
    class: &LabelClass,
    diagnostics: &mut Vec<String>,
) -> Result<String, String> {
    let Some(background) = &class.background else {
        return Ok(String::new());
    };
    let name = &class.name;
    let shape_type = match background.shape {
        LabelBackgroundShape::Rectangle | LabelBackgroundShape::RoundedRectangle => {
            BACKGROUND_SHAPE_RECTANGLE
        }
        LabelBackgroundShape::Oval => BACKGROUND_SHAPE_OVAL,
        LabelBackgroundShape::Marker => BACKGROUND_SHAPE_MARKER,
    };
    let mut attributes = format!(" shapeDraw=\"1\" shapeType=\"{shape_type}\"");
    if background.shape == LabelBackgroundShape::Marker {
        return marker_background(background, name, attributes, diagnostics);
    }

    let (left, right, top, bottom) = (
        background.margin_left_pt,
        background.margin_right_pt,
        background.margin_top_pt,
        background.margin_bottom_pt,
    );
    if let (Some(left), Some(right), Some(top), Some(bottom)) = (left, right, top, bottom)
        && [left, right, top, bottom]
            .iter()
            .all(|value| value.is_finite() && *value >= 0.0)
    {
        let (size_x, size_y) = ((left + right) / 2.0, (top + bottom) / 2.0);
        attributes.push_str(" shapeSizeType=\"0\" shapeSizeUnit=\"Point\"");
        attributes.push_str(&attribute("shapeSizeX", &format_number(size_x))?);
        attributes.push_str(&attribute("shapeSizeY", &format_number(size_y))?);
        if left != right || top != bottom {
            diagnostics.push(format!(
                "label-background-approximate: 标注类 {name:?} 的四边边距（左 {left}、右 {right}、\
                 上 {top}、下 {bottom}）折算为 QGIS 水平/垂直边距（{size_x}、{size_y}），\
                 左右或上下不相等时有损失"
            ));
        }
    } else {
        diagnostics.push(format!(
            "label-background-partial: 标注类 {name:?} 的边距 {left:?}/{right:?}/{top:?}/{bottom:?}\
             缺失、非有限或为负，未写 shapeSizeX/Y"
        ));
    }

    match &background.fill_color {
        Some(color) => match color_value(color) {
            Some(value) => attributes.push_str(&attribute("shapeFillColor", &value)?),
            None => {
                let Color::Unsupported { description } = color else {
                    unreachable!("color_value 只对 Unsupported 返回 None");
                };
                diagnostics.push(format!(
                    "unsupported-color: 标注类 {name:?} 的文字背景填充色未换算（{description}），\
                     未写 shapeFillColor"
                ));
            }
        },
        None => diagnostics.push(format!(
            "label-background-partial: 标注类 {name:?} 的文字背景没有填充色，未写 shapeFillColor"
        )),
    }

    match (&background.outline_color, background.outline_width_pt) {
        (Some(color), Some(width)) if width.is_finite() && width >= 0.0 => {
            match color_value(color) {
                Some(value) => {
                    attributes.push_str(&attribute("shapeBorderColor", &value)?);
                    attributes.push_str(&attribute("shapeBorderWidth", &format_number(width))?);
                    attributes.push_str(" shapeBorderWidthUnit=\"Point\"");
                }
                None => {
                    let Color::Unsupported { description } = color else {
                        unreachable!("color_value 只对 Unsupported 返回 None");
                    };
                    diagnostics.push(format!(
                        "unsupported-color: 标注类 {name:?} 的文字背景轮廓色未换算（{description}），\
                         未写 shapeBorderColor"
                    ));
                }
            }
        }
        (Some(color), width) => diagnostics.push(format!(
            "label-background-partial: 标注类 {name:?} 的文字背景轮廓线宽 {width:?} 缺失、\
             非有限或为负，未写轮廓（颜色 {color:?}）"
        )),
        (None, _) => {}
    }

    match background.shape {
        LabelBackgroundShape::Rectangle => {
            attributes.push_str(&attribute("shapeJoinStyle", &JOIN_MITER.to_string())?);
        }
        LabelBackgroundShape::RoundedRectangle => {
            attributes.push_str(&attribute("shapeJoinStyle", &JOIN_ROUND.to_string())?);
            diagnostics.push(format!(
                "label-background-approximate: 标注类 {name:?} 的 BalloonCallout 为圆角矩形\
                 （esriBCSRoundedRectangle），QGIS 没有圆角矩形背景，按矩形加圆角连接写出"
            ));
        }
        LabelBackgroundShape::Oval | LabelBackgroundShape::Marker => {}
    }
    Ok(format!("<background{attributes}/>"))
}

/// 标记背景：`shapeType="5"` + 内嵌 `<symbol name="markerSymbol">`。
///
/// 点符号由 [`symbol_xml_with_images`] 写出；符号维度不是点、没有可写层或
/// 含图片（需要侧车文件）时不写背景并诊断 `label-background-partial`。
fn marker_background(
    background: &LabelBackground,
    name: &str,
    attributes: String,
    diagnostics: &mut Vec<String>,
) -> Result<String, String> {
    let Some(marker) = &background.marker else {
        diagnostics.push(format!(
            "label-background-partial: 标注类 {name:?} 的标记背景没有标记符号，未写文字背景"
        ));
        return Ok(String::new());
    };
    if symbol_dimension(marker) != Some(SymbolDimension::Marker) {
        diagnostics.push(format!(
            "label-background-partial: 标注类 {name:?} 的标记背景符号不是点维度，未写文字背景"
        ));
        return Ok(String::new());
    }
    let mut images = ImageRegistry::default();
    let symbol = match symbol_xml_with_images(marker, "markerSymbol", &mut images) {
        Ok(symbol) => symbol,
        Err(messages) => {
            diagnostics.extend(messages);
            return Ok(String::new());
        }
    };
    if images.len() > 0 {
        diagnostics.push(format!(
            "label-background-partial: 标注类 {name:?} 的标记背景符号含图片，需要侧车文件，\
             未写文字背景"
        ));
        return Ok(String::new());
    }
    diagnostics.extend(symbol.diagnostics);
    Ok(format!(
        "<background{attributes}>{}</background>",
        symbol.xml
    ))
}

/// 标注引线 → `<callout type="simple">`（`QgsSimpleLineCallout`）。
///
/// QGIS 4.4 实测：引线挂在 `QgsPalLayerSettings::setCallout`，序列化为
/// `<settings>` 末尾的 `<callout type="simple"><Option type="Map">`，其中
/// `enabled`（缺省即禁用）与 `lineSymbol`（属性转义后的整只 `<symbol>` XML）
/// 必需；`<settings>` 必须同时写 `calloutType="simple"`，否则读回时引线被
/// 禁用。`QgsSimpleLineCallout` 没有 `setColor`/`setWidth`，线型全在线符号里。
///
/// ArcMap 的 `esriLineCalloutStyle`、`Gap`、`AccentBar`、`LeaderTolerance` 与
/// `SimpleLineCallout` 的 `AutoSnap`/锚几何没有 QGIS 对应，不写并诊断
/// `label-callout-partial`。引线符号含图片（需要侧车文件）时不写引线。
pub(super) fn callout_element(
    class: &LabelClass,
    diagnostics: &mut Vec<String>,
) -> Result<String, String> {
    let Some(callout) = &class.callout else {
        return Ok(String::new());
    };
    let name = &class.name;
    if symbol_dimension(&callout.symbol) != Some(SymbolDimension::Line) {
        diagnostics.push(format!(
            "label-callout-partial: 标注类 {name:?} 的引线符号不是线维度，未写引线"
        ));
        return Ok(String::new());
    }
    let mut images = ImageRegistry::default();
    let symbol = match symbol_xml_with_images(&callout.symbol, "symbol", &mut images) {
        Ok(symbol) => symbol,
        Err(messages) => {
            diagnostics.extend(messages);
            return Ok(String::new());
        }
    };
    if images.len() > 0 {
        diagnostics.push(format!(
            "label-callout-partial: 标注类 {name:?} 的引线符号含图片，需要侧车文件，未写引线"
        ));
        return Ok(String::new());
    }
    diagnostics.extend(symbol.diagnostics);
    if let Some(style) = callout.style {
        diagnostics.push(format!(
            "label-callout-partial: 标注类 {name:?} 的 LineCallout 样式原始值 {style}\
             （10.1 esriLineCalloutStyle：0 Base、1 Midpoint、2 ThreePoint、3 FourPoint、\
             4 Underline、5 Custom、6 CircularCW、7 CircularCCW）与 Gap {:?}、AccentBar、\
             LeaderTolerance、锚点没有 QGIS 对应，按单段直线引线写出",
            callout.gap
        ));
    }
    Ok(format!(
        "<callout type=\"simple\"><Option type=\"Map\">\
         <Option name=\"enabled\" type=\"QString\" value=\"1\"/>\
         <Option name=\"lineSymbol\" type=\"QString\" value=\"{}\"/></Option></callout>",
        escape_attribute(&symbol.xml)?
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        LabelCallout, LabelCalloutKind, LabelFont, LabelHalo, LineSymbol, MarkerSymbol,
        PictureFillSymbol, PictureFormat, PictureImage, PictureLineSymbol, Symbol, SymbolLayer,
    };

    fn rgb(r: u8, g: u8, b: u8, alpha: u8) -> Color {
        Color::Rgb { r, g, b, alpha }
    }

    fn line(color: u32, width: f64) -> Symbol {
        Symbol {
            layers: vec![SymbolLayer::Line(LineSymbol {
                color: rgb(
                    (color & 0xff) as u8,
                    ((color >> 8) & 0xff) as u8,
                    ((color >> 16) & 0xff) as u8,
                    255,
                ),
                width,
                style: 0,
            })],
        }
    }

    fn sample_background(shape: LabelBackgroundShape) -> LabelBackground {
        LabelBackground {
            shape,
            fill_color: Some(rgb(255, 200, 100, 180)),
            margin_left_pt: Some(2.0),
            margin_right_pt: Some(4.0),
            margin_top_pt: Some(1.0),
            margin_bottom_pt: Some(3.0),
            outline_color: Some(rgb(120, 0, 0, 200)),
            outline_width_pt: Some(1.25),
            marker: None,
            style: Some(0),
        }
    }

    fn class(
        name: &str,
        background: Option<LabelBackground>,
        callout: Option<LabelCallout>,
    ) -> LabelClass {
        LabelClass {
            visible: true,
            expression: "[JZDH]".into(),
            where_clause: String::new(),
            name: name.into(),
            font: Some(LabelFont {
                name: Some("Arial".into()),
                charset: 0,
                weight: 400,
                size_pt: 9.0,
                style_bits: 0,
            }),
            offset: None,
            units: None,
            which_features: None,
            priority: None,
            min_scale: None,
            max_scale: None,
            line_position: None,
            color: None,
            halo: None,
            background,
            callout,
        }
    }

    fn settings(class: &LabelClass) -> (String, Vec<String>) {
        let mut diagnostics = Vec::new();
        let settings =
            super::super::class_settings(class, Some("\"JZDH\""), &mut diagnostics).unwrap();
        (settings, diagnostics)
    }

    fn has(diagnostics: &[String], code: &str) -> bool {
        diagnostics.iter().any(|d| d.starts_with(code))
    }

    #[test]
    fn rectangle_background_writes_buffer_size_fill_and_stroke() {
        let mut with_halo = class(
            "矩形",
            Some(sample_background(LabelBackgroundShape::Rectangle)),
            None,
        );
        // 带光晕，顺便验证背景位于 <text-buffer> 之后。
        with_halo.halo = Some(LabelHalo {
            size_pt: 1.0,
            color: rgb(255, 255, 255, 255),
            style: Some(1),
        });
        let (xml, diagnostics) = settings(&with_halo);
        assert!(
            xml.contains(
                "<background shapeDraw=\"1\" shapeType=\"0\" shapeSizeType=\"0\" shapeSizeUnit=\"Point\" \
                 shapeSizeX=\"3\" shapeSizeY=\"2\" shapeFillColor=\"255,200,100,180\" \
                 shapeBorderColor=\"120,0,0,200\" shapeBorderWidth=\"1.25\" shapeBorderWidthUnit=\"Point\" \
                 shapeJoinStyle=\"0\"/>"
            ),
            "{xml}"
        );
        // 左 2/右 4、上 1/下 3 不相等：均值折算有损失，必须诊断。
        assert!(
            has(&diagnostics, "label-background-approximate"),
            "{diagnostics:?}"
        );
        assert!(
            !has(&diagnostics, "label-background-partial"),
            "{diagnostics:?}"
        );
        // 没有引线时不写 calloutType，也不写 <callout>。
        assert!(xml.starts_with("<settings><text-style"), "{xml}");
        assert!(!xml.contains("<callout"), "{xml}");
        // 背景位于 text-buffer 之后、placement 之前。
        let buffer_at = xml.find("<text-buffer").unwrap();
        let background_at = xml.find("<background").unwrap();
        assert!(buffer_at < background_at, "{xml}");
    }

    #[test]
    fn rounded_rectangle_and_oval_join_styles() {
        let (xml, diagnostics) = settings(&class(
            "圆角",
            Some(LabelBackground {
                shape: LabelBackgroundShape::RoundedRectangle,
                margin_left_pt: Some(2.0),
                margin_right_pt: Some(2.0),
                margin_top_pt: Some(1.0),
                margin_bottom_pt: Some(1.0),
                ..sample_background(LabelBackgroundShape::RoundedRectangle)
            }),
            None,
        ));
        assert!(
            xml.contains("shapeType=\"0\"") && xml.contains("shapeJoinStyle=\"128\""),
            "{xml}"
        );
        assert!(
            has(&diagnostics, "label-background-approximate"),
            "{diagnostics:?}"
        );
        assert!(!xml.contains("shapeSizeX=\"3\""), "{xml}");

        // 四边边距两两相等时不应有折算诊断。
        let (xml, diagnostics) = settings(&class(
            "椭圆",
            Some(LabelBackground {
                shape: LabelBackgroundShape::Oval,
                margin_right_pt: Some(2.0),
                margin_bottom_pt: Some(1.0),
                ..sample_background(LabelBackgroundShape::Oval)
            }),
            None,
        ));
        assert!(xml.contains("shapeType=\"2\""), "{xml}");
        assert!(!xml.contains("shapeJoinStyle"), "{xml}");
        assert!(
            !has(&diagnostics, "label-background-approximate"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn invalid_margins_and_unsupported_colors_are_diagnosed() {
        let mut invalid = sample_background(LabelBackgroundShape::Rectangle);
        invalid.margin_top_pt = Some(-1.0);
        let (xml, diagnostics) = settings(&class("负边距", Some(invalid), None));
        assert!(!xml.contains("shapeSizeX"), "{xml}");
        assert!(
            has(&diagnostics, "label-background-partial"),
            "{diagnostics:?}"
        );

        let mut unsupported = sample_background(LabelBackgroundShape::Rectangle);
        unsupported.fill_color = Some(Color::Unsupported {
            description: "CmykColor 的 CMYK 字节序未闭合，未换算为 RGB".into(),
        });
        unsupported.outline_color = Some(Color::Unsupported {
            description: "CmykColor 的 CMYK 字节序未闭合，未换算为 RGB".into(),
        });
        let (xml, diagnostics) = settings(&class("CMYK", Some(unsupported), None));
        assert!(
            !xml.contains("shapeFillColor") && !xml.contains("shapeBorderColor"),
            "{xml}"
        );
        assert!(xml.contains("<background shapeDraw=\"1\""), "{xml}");
        assert_eq!(
            diagnostics
                .iter()
                .filter(|d| d.starts_with("unsupported-color"))
                .count(),
            2,
            "{diagnostics:?}"
        );
    }

    #[test]
    fn marker_background_embeds_marker_symbol() {
        let marker = Symbol {
            layers: vec![SymbolLayer::Marker(MarkerSymbol {
                color: rgb(200, 100, 50, 255),
                size: 6.0,
                style: 0,
                angle: 0.0,
                x_offset: 0.0,
                y_offset: 0.0,
                outline_width: None,
                outline_color: None,
            })],
        };
        let mut background = sample_background(LabelBackgroundShape::Marker);
        background.marker = Some(marker);
        let (xml, diagnostics) = settings(&class("标记", Some(background), None));
        assert!(
            xml.contains("<background shapeDraw=\"1\" shapeType=\"5\"><symbol")
                && xml.contains("name=\"markerSymbol\" type=\"marker\""),
            "{xml}"
        );
        // 标记背景没有形状尺寸与填充色属性，颜色在内嵌符号里。
        assert!(
            !xml.contains("shapeSizeX") && !xml.contains("shapeFillColor"),
            "{xml}"
        );
        assert!(
            !has(&diagnostics, "label-background-partial"),
            "{diagnostics:?}"
        );

        let mut missing = sample_background(LabelBackgroundShape::Marker);
        missing.marker = None;
        let (xml, diagnostics) = settings(&class("缺符号", Some(missing), None));
        assert!(!xml.contains("<background"), "{xml}");
        assert!(
            has(&diagnostics, "label-background-partial"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn callout_writes_enabled_option_with_escaped_line_symbol() {
        let callout = LabelCallout {
            kind: LabelCalloutKind::Line,
            symbol: line(0x0000ff, 0.75),
            style: Some(2),
            gap: Some(1.5),
        };
        let (xml, diagnostics) = settings(&class("引线", None, Some(callout)));
        assert!(
            xml.starts_with("<settings calloutType=\"simple\">"),
            "{xml}"
        );
        assert!(
            xml.contains(
                "<callout type=\"simple\"><Option type=\"Map\">\
                 <Option name=\"enabled\" type=\"QString\" value=\"1\"/>\
                 <Option name=\"lineSymbol\" type=\"QString\" value=\"&lt;symbol "
            ),
            "{xml}"
        );
        // 内嵌符号 XML 作为属性值整体转义。
        let value_start = xml
            .find("name=\"lineSymbol\" type=\"QString\" value=\"")
            .unwrap()
            + "name=\"lineSymbol\" type=\"QString\" value=\"".len();
        let value_end = xml[value_start..].find("\"/></Option></callout>").unwrap() + value_start;
        assert!(!xml[value_start..value_end].contains('"'), "{xml}");
        // 线符号沿用图层的写出约定：颜色与线宽是 <layer> 内的 Option，
        // 线宽按 1 pt = 25.4/72 mm 换算成 MM（0.75 pt ≈ 0.264583 mm）。
        assert!(
            xml[value_start..value_end].contains(
                "name=&quot;line_color&quot; type=&quot;QString&quot; value=&quot;255,0,0,255&quot;"
            ),
            "{xml}"
        );
        assert!(
            xml[value_start..value_end].contains(
                "name=&quot;line_width&quot; type=&quot;QString&quot; value=&quot;0.264583&quot;"
            ) && xml[value_start..value_end].contains(
                "name=&quot;line_width_unit&quot; type=&quot;QString&quot; value=&quot;MM&quot;"
            ),
            "{xml}"
        );
        assert!(
            xml.contains("</rendering><callout") || xml.contains("><callout type=\"simple\">"),
            "{xml}"
        );
        // LineCallout 的样式与 Gap 没有 QGIS 对应。
        assert!(
            diagnostics
                .iter()
                .any(|d| d.starts_with("label-callout-partial")
                    && d.contains("样式原始值 2")
                    && d.contains("Gap")),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn simple_line_callout_has_no_style_diagnostic_and_no_background() {
        let callout = LabelCallout {
            kind: LabelCalloutKind::SimpleLine,
            symbol: line(0xff_ff_00, 1.5),
            style: None,
            gap: None,
        };
        let (xml, diagnostics) = settings(&class("简单引线", None, Some(callout)));
        assert!(
            xml.contains("calloutType=\"simple\"") && xml.contains("<callout type=\"simple\">"),
            "{xml}"
        );
        assert!(!xml.contains("<background"), "{xml}");
        assert!(
            !has(&diagnostics, "label-callout-partial"),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn callout_with_wrong_dimension_or_images_is_skipped() {
        let marker = Symbol {
            layers: vec![SymbolLayer::Marker(MarkerSymbol {
                color: rgb(1, 2, 3, 255),
                size: 6.0,
                style: 0,
                angle: 0.0,
                x_offset: 0.0,
                y_offset: 0.0,
                outline_width: None,
                outline_color: None,
            })],
        };
        let callout = LabelCallout {
            kind: LabelCalloutKind::Line,
            symbol: marker,
            style: None,
            gap: None,
        };
        let (xml, diagnostics) = settings(&class("非线", None, Some(callout)));
        assert!(
            !xml.contains("calloutType") && !xml.contains("<callout"),
            "{xml}"
        );
        assert!(
            has(&diagnostics, "label-callout-partial"),
            "{diagnostics:?}"
        );

        let picture_line = Symbol {
            layers: vec![SymbolLayer::PictureLine(PictureLineSymbol {
                fill: PictureFillSymbol {
                    image: PictureImage::Bytes {
                        format: PictureFormat::Png,
                        data: vec![0x89, 0x50, 0x4e, 0x47],
                    },
                    image_width: 4.0,
                    image_height: 4.0,
                    x_scale: 1.0,
                    y_scale: 1.0,
                    angle: 0.0,
                    x_offset: 0.0,
                    y_offset: 0.0,
                    x_separation: 0.0,
                    y_separation: 0.0,
                },
                width: 1.0,
                offset: 0.0,
                rotate: false,
            })],
        };
        let callout = LabelCallout {
            kind: LabelCalloutKind::SimpleLine,
            symbol: picture_line,
            style: None,
            gap: None,
        };
        let (xml, diagnostics) = settings(&class("图片线", None, Some(callout)));
        assert!(
            !xml.contains("calloutType") && !xml.contains("<callout"),
            "{xml}"
        );
        assert!(
            diagnostics
                .iter()
                .any(|d| d.starts_with("label-callout-partial") && d.contains("图片")),
            "{diagnostics:?}"
        );
    }
}
