//! 中间模型栅格渲染器到 QGIS `<rasterrenderer>` XML。
//!
//! 结构以 QGIS 4.4.0-Auckland 的 `QgsPalettedRasterRenderer::writeXml()`、
//! `QgsMultiBandColorRenderer::writeXml()` 与 `QgsSingleBandGrayRenderer::writeXml()`
//! 实测输出为准，并用 `QgsProject.read()` 读回核对（探测脚本未提交）：
//!
//! - 色表 → `type="paletted"`，条目写在 `<colorPalette>` 的
//!   `<paletteEntry value color label alpha/>`。`singlebandpseudocolor` 也能表达
//!   「离散值 → RGBA」（`classificationMode="2"`），但它需要 `minimumValue`/
//!   `maximumValue` 并按区间插值；`paletted` 的语义与 ArcMap 色表一致，且半透明
//!   条目读回后的 alpha 与写出值相同，因此选它。
//! - RGB → `type="multibandcolor"`，`redBand`/`greenBand`/`blueBand` 是 QGIS 的
//!   **一基**波段号；源 MXD 为零基，写出时 `+1`。
//! - 拉伸 → `type="singlebandgray"`，`grayBand` 同样 `+1`。拉伸类型与 min/max
//!   的源语义未闭合，不写 `<contrastEnhancement>`，交给 QGIS 默认增强。
//! - `<minMaxOrigin>`、`nodataColor`、`opacity`、`alphaBand` 省略后读回为 QGIS
//!   默认值；本模块只写 `opacity="1"` 与 `alphaBand="-1"` 保持外形接近。

use crate::model::{Color, RasterRenderer};
use std::fmt::Write as _;

/// 带诊断的写出结果：`xml` 是 `<rasterrenderer>` 元素，`diagnostics` 是保留性说明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterRendererXml {
    pub xml: String,
    pub diagnostics: Vec<String>,
}

/// XML 1.0 属性值转义；与 `qgis_renderers::xml` 规则相同。
fn xml(value: &str) -> Result<String, String> {
    let mut result = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&apos;"),
            '\n' => result.push_str("&#10;"),
            '\r' => result.push_str("&#13;"),
            '\t' => result.push_str("&#9;"),
            c if is_xml_char(c) => result.push(c),
            _ => {
                return Err(format!(
                    "xml-invalid-char: 字符串含 XML 1.0 不允许的字符 U+{:04X}",
                    c as u32
                ));
            }
        }
    }
    Ok(result)
}

/// XML 1.0 允许的字符（Char production）。
fn is_xml_char(c: char) -> bool {
    matches!(c, '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

/// 颜色 → QGIS 的 `#rrggbb`；未换算的颜色空间返回错误。
fn color_hex(color: &Color) -> Result<(String, u8), String> {
    match color {
        Color::Rgb { r, g, b, alpha } => Ok((format!("#{r:02x}{g:02x}{b:02x}"), *alpha)),
        Color::Unsupported { description } => Err(format!(
            "unsupported-color: 栅格颜色未换算（{description}），拒绝写出"
        )),
    }
}

/// 零基波段索引 → QGIS 一基波段号；负值或溢出时返回错误。
fn qgis_band(zero_based: i32, what: &str) -> Result<i64, String> {
    if zero_based < 0 {
        return Err(format!(
            "invalid-band: {what}的零基波段索引为负（{zero_based}），无法写成 QGIS 波段号"
        ));
    }
    Ok(i64::from(zero_based) + 1)
}

/// 栅格渲染器 → `<rasterrenderer>` XML，附带诊断。
///
/// 致命错误：颜色空间未换算（`unsupported-color`）、波段索引为负
/// （`invalid-band`）、标签含 XML 非法字符（`xml-invalid-char`）。
pub fn raster_renderer_xml_with_diagnostics(
    renderer: &RasterRenderer,
) -> Result<RasterRendererXml, Vec<String>> {
    match renderer {
        RasterRenderer::Colormap { entries } => {
            if entries.is_empty() {
                return Err(vec!["no-entries: 色表渲染器没有色表条目".to_string()]);
            }
            let mut palette = String::new();
            for entry in entries {
                let (hex, alpha) = color_hex(&entry.color).map_err(|e| vec![e])?;
                let label = xml(&entry.label).map_err(|e| vec![e])?;
                write!(
                    palette,
                    "<paletteEntry alpha=\"{alpha}\" color=\"{hex}\" label=\"{label}\" value=\"{}\"/>",
                    entry.value
                )
                .unwrap();
            }
            let mut out = String::new();
            write!(
                out,
                "<rasterrenderer alphaBand=\"-1\" band=\"1\" opacity=\"1\" type=\"paletted\">\
                 <colorPalette>{palette}</colorPalette></rasterrenderer>"
            )
            .unwrap();
            Ok(RasterRendererXml {
                xml: out,
                diagnostics: Vec::new(),
            })
        }
        RasterRenderer::Rgb {
            red_band,
            green_band,
            blue_band,
        } => {
            let red = qgis_band(*red_band, "红").map_err(|e| vec![e])?;
            let green = qgis_band(*green_band, "绿").map_err(|e| vec![e])?;
            let blue = qgis_band(*blue_band, "蓝").map_err(|e| vec![e])?;
            Ok(RasterRendererXml {
                xml: format!(
                    "<rasterrenderer alphaBand=\"-1\" blueBand=\"{blue}\" greenBand=\"{green}\" opacity=\"1\" redBand=\"{red}\" type=\"multibandcolor\"/>"
                ),
                diagnostics: Vec::new(),
            })
        }
        RasterRenderer::Stretch { band, stretch_type } => {
            let gray = qgis_band(*band, "灰度").map_err(|e| vec![e])?;
            Ok(RasterRendererXml {
                xml: format!(
                    "<rasterrenderer alphaBand=\"-1\" grayBand=\"{gray}\" opacity=\"1\" type=\"singlebandgray\"/>"
                ),
                diagnostics: vec![format!(
                    "stretch-unconverted: 源拉伸类型 {stretch_type} 与 min/max 未映射，QGIS 按默认增强显示"
                )],
            })
        }
    }
}

/// 栅格渲染器 → `<rasterrenderer>` XML。
pub fn raster_renderer_xml(renderer: &RasterRenderer) -> Result<String, Vec<String>> {
    raster_renderer_xml_with_diagnostics(renderer).map(|r| r.xml)
}
