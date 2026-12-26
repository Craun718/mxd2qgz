//! 中间模型栅格渲染器到 QGIS `<rasterrenderer>` XML。
//!
//! 结构以 QGIS 4.4.1-Auckland 的 `QgsPalettedRasterRenderer::writeXml()`、
//! `QgsMultiBandColorRenderer::writeXml()` 与 `QgsSingleBandGrayRenderer::writeXml()`
//! 实测输出为准，并用 `QgsProject.read()` 读回核对（探测脚本未提交）：
//!
//! - 色表 → `type="paletted"`，条目写在 `<colorPalette>` 的
//!   `<paletteEntry value color label alpha/>`。`singlebandpseudocolor` 也能表达
//!   「离散值 → RGBA」（`classificationMode="2"`），但它需要 `minimumValue`/
//!   `maximumValue` 并按区间插值；`paletted` 的语义与 ArcMap 色表一致，且半透明
//!   条目读回后的 alpha 与写出值相同，因此选它。
//! - 分级 → `type="singlebandpseudocolor"`，`<colorrampshader>` 的
//!   `colorRampType="DISCRETE"`、`classificationMode="1"`；每个 `<item>` 的
//!   `value` 是该类的上界（含），取 ArcMap 的下一个断点。实测 `shade()`：
//!   低于首界的值归第一类，高于末界的值不着色。ArcMap 区间开闭未取证，因此
//!   每次写出都追加 `raster-classify-boundary-approximate` 诊断。
//! - 唯一值 → `type="paletted"`，每个像元值一条 `<paletteEntry>`；一个类含
//!   多个值时图例显示为多条。重复值只保留首个类别并诊断。
//! - 离散颜色 → `type="paletted"`，`band="1"`，每个持久化颜色按数组序号写成
//!   `<paletteEntry value=i>`。ArcMap 的 Draw 索引路径未取证，因此每次写出都
//!   追加 `raster-discrete-index-approximate` 诊断。
//! - RGB → `type="multibandcolor"`，`redBand`/`greenBand`/`blueBand` 是 QGIS 的
//!   **一基**波段号；源 MXD 为零基，写出时 `+1`。
//! - 拉伸 → `type="singlebandgray"`，`grayBand` 同样 `+1`。`<contrastEnhancement>`
//!   的 `<algorithm>` 由 `esriRasterStretchTypesEnum` 映射；标准差与最值拉伸
//!   另写 `<minMaxOrigin><limits>`。映射依据与 QGIS 4.4 实测见
//!   `docs/mxd-10.1-raster-renderer.md` 的「拉伸类型枚举与 min/max」。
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

/// 有限数值的 XML 文本；`-0.0` 归一为 `0`，与唯一值判重的键保持一致。
fn number_text(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        value.to_string()
    }
}

/// 栅格渲染器 → `<rasterrenderer>` XML，附带诊断。
///
/// 致命错误：颜色空间未换算（`unsupported-color`）、波段索引为负
/// （`invalid-band`）、断点数量或单调性不成立（`invalid-breaks`）、像元值
/// 非有限（`invalid-number`）、标签含 XML 非法字符（`xml-invalid-char`）。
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
        RasterRenderer::DiscreteColor { colors } => {
            if colors.is_empty() {
                return Err(vec!["no-entries: 离散颜色渲染器没有颜色".to_string()]);
            }
            let mut palette = String::new();
            for (index, color) in colors.iter().enumerate() {
                let (hex, alpha) = color_hex(color).map_err(|e| vec![e])?;
                // 源没有标签字段；用像元值文本作标签，便于在 QGIS 图例中区分。
                let label = index.to_string();
                write!(
                    palette,
                    "<paletteEntry alpha=\"{alpha}\" color=\"{hex}\" label=\"{label}\" value=\"{index}\"/>"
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
            let diagnostics = vec![
                "raster-discrete-index-approximate: 离散颜色按持久化数组序号作为像元值\
                 写出；颜色按梯度路径的 0xAARRGGBB 解码，IRasterColormap::\
                 RemappedColors 路径为 0xAABBGGRR（红蓝互换），流内无法区分；\
                 ArcMap 10.1 Draw 的实际索引路径、越界像元值与背景色行为未取证，\
                 透明度/亮度/对比度等显示参数未映射"
                    .to_string(),
            ];
            Ok(RasterRendererXml {
                xml: out,
                diagnostics,
            })
        }
        RasterRenderer::Classify {
            band,
            breaks,
            entries,
        } => {
            let band = qgis_band(*band, "分级").map_err(|e| vec![e])?;
            if entries.is_empty() {
                return Err(vec!["no-entries: 分级渲染器没有图例类".to_string()]);
            }
            if breaks.len() != entries.len() + 1 {
                return Err(vec![format!(
                    "invalid-breaks: 分级渲染器断点 {} 个，图例类 {} 个；应为断点数 = 类数 + 1",
                    breaks.len(),
                    entries.len()
                )]);
            }
            if breaks.iter().any(|value| !value.is_finite())
                || breaks.windows(2).any(|pair| pair[0] >= pair[1])
            {
                return Err(vec![
                    "invalid-breaks: 分级渲染器断点含非有限值或未严格递增".to_string(),
                ]);
            }
            let mut items = String::new();
            for (index, entry) in entries.iter().enumerate() {
                let (hex, alpha) = color_hex(&entry.color).map_err(|e| vec![e])?;
                let label = xml(&entry.label).map_err(|e| vec![e])?;
                // QGIS 的 DISCRETE 把条目值当作该类上界（含）；ArcMap 第 i 个
                // 区间以 breaks[i+1] 结束。
                write!(
                    items,
                    "<item alpha=\"{alpha}\" color=\"{hex}\" label=\"{label}\" value=\"{}\"/>",
                    number_text(breaks[index + 1])
                )
                .unwrap();
            }
            let first = number_text(breaks[0]);
            let last = number_text(breaks[breaks.len() - 1]);
            let diagnostics = vec![
                "raster-classify-boundary-approximate: ArcMap 10.1 分级区间的开闭未取证；\
                 QGIS 离散着色把每个条目值当作该类上界（含），恰在断点上的像元归入\
                 上一类，低于首界的值归第一类，末界以上的值不着色"
                    .to_string(),
            ];
            let mut out = String::new();
            write!(
                out,
                "<rasterrenderer alphaBand=\"-1\" band=\"{band}\" classificationMax=\"{last}\" \
                 classificationMin=\"{first}\" opacity=\"1\" type=\"singlebandpseudocolor\">\
                 <rastershader><colorrampshader classificationMode=\"1\" clip=\"0\" \
                 colorRampType=\"DISCRETE\" labelPrecision=\"6\" maximumValue=\"{last}\" \
                 minimumValue=\"{first}\">{items}</colorrampshader></rastershader></rasterrenderer>"
            )
            .unwrap();
            Ok(RasterRendererXml {
                xml: out,
                diagnostics,
            })
        }
        RasterRenderer::UniqueValue { band, entries } => {
            let band = qgis_band(*band, "唯一值").map_err(|e| vec![e])?;
            if entries.is_empty() {
                return Err(vec!["no-entries: 唯一值渲染器没有图例类".to_string()]);
            }
            let mut palette = String::new();
            let mut diagnostics = Vec::new();
            let mut seen: Vec<(u64, usize)> = Vec::new();
            for (class_index, entry) in entries.iter().enumerate() {
                let (hex, alpha) = color_hex(&entry.color).map_err(|e| vec![e])?;
                let label = xml(&entry.label).map_err(|e| vec![e])?;
                for value in &entry.values {
                    if !value.is_finite() {
                        return Err(vec![format!(
                            "invalid-number: 唯一值渲染器第 {} 个类别含非有限像元值，无法写出",
                            class_index + 1
                        )]);
                    }
                    let bits = if *value == 0.0 {
                        0.0f64.to_bits()
                    } else {
                        value.to_bits()
                    };
                    if let Some((_, previous_class)) =
                        seen.iter().find(|(seen_bits, _)| *seen_bits == bits)
                    {
                        if *previous_class == class_index {
                            diagnostics.push(format!(
                                "raster-unique-value-partial: 第 {} 个类别中的像元值 {value} 重复，只保留首个",
                                class_index + 1
                            ));
                        } else {
                            diagnostics.push(format!(
                                "raster-unique-value-partial: 值 {value} 在第 {} 个与第 {} 个类别中重复，只保留第 {} 个类别",
                                previous_class + 1,
                                class_index + 1,
                                previous_class + 1
                            ));
                        }
                        continue;
                    }
                    seen.push((bits, class_index));
                    write!(
                        palette,
                        "<paletteEntry alpha=\"{alpha}\" color=\"{hex}\" label=\"{label}\" value=\"{}\"/>",
                        number_text(*value)
                    )
                    .unwrap();
                }
            }
            let mut out = String::new();
            write!(
                out,
                "<rasterrenderer alphaBand=\"-1\" band=\"{band}\" opacity=\"1\" type=\"paletted\">\
                 <colorPalette>{palette}</colorPalette></rasterrenderer>"
            )
            .unwrap();
            Ok(RasterRendererXml {
                xml: out,
                diagnostics,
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
        RasterRenderer::Stretch {
            band,
            stretch_type,
            standard_deviations,
            invert,
            min,
            max,
            ..
        } => {
            let gray = qgis_band(*band, "灰度").map_err(|e| vec![e])?;
            let mut diagnostics = Vec::new();
            // 原生 `Invert` 是 VARIANT_BOOL；QGIS 4.4 的灰度渲染器用
            // `gradient="WhiteToBlack"` 表达反转。
            let gradient = if invert.unwrap_or(false) {
                "WhiteToBlack"
            } else {
                "BlackToWhite"
            };
            let enhancement = contrast_enhancement_xml(
                *stretch_type,
                *standard_deviations,
                *min,
                *max,
                &mut diagnostics,
            );
            Ok(RasterRendererXml {
                xml: format!(
                    "<rasterrenderer alphaBand=\"-1\" gradient=\"{gradient}\" grayBand=\"{gray}\" opacity=\"1\" type=\"singlebandgray\">{enhancement}</rasterrenderer>"
                ),
                diagnostics,
            })
        }
    }
}

/// `esriRasterStretchTypesEnum`（esriCarto.olb 10.1，`AAEFAA10-CB5A-11D2-8CCA00C04F5B951E`）。
mod stretch_type {
    pub const NONE: i32 = 0;
    pub const DEFAULT_FROM_SOURCE: i32 = 1;
    pub const CUSTOM: i32 = 2;
    pub const STANDARD_DEVIATIONS: i32 = 3;
    pub const HISTOGRAM_EQUALIZE: i32 = 4;
    pub const MINIMUM_MAXIMUM: i32 = 5;
    pub const HISTOGRAM_SPECIFICATION: i32 = 6;
    pub const PERCENT_MINIMUM_MAXIMUM: i32 = 7;
    pub const ESRI: i32 = 8;
    pub const COUNT: i32 = 9;
}

/// 拉伸类型 → `<contrastEnhancement>` 与 `<minMaxOrigin>`；未映射的成员只留诊断。
///
/// QGIS 4.4 的 `QgsContrastEnhancementAlgorithm` 没有「标准差」算法：标准差拉伸由
/// `<minMaxOrigin><limits>StdDev</limits>` 与 `<stdDevFactor>` 表达，`<algorithm>`
/// 仍为 `StretchToMinimumMaximum`。`<minValue>`/`<maxValue>` 省略时读回为
/// `±DBL_MAX`，表示由 `minMaxOrigin` 在加载时计算。
fn contrast_enhancement_xml(
    stretch_type: i32,
    standard_deviations: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    diagnostics: &mut Vec<String>,
) -> String {
    let name = match stretch_type {
        stretch_type::NONE => "esriRasterStretch_NONE",
        stretch_type::DEFAULT_FROM_SOURCE => "esriRasterStretch_DefaultFromSource",
        stretch_type::CUSTOM => "esriRasterStretch_Custom",
        stretch_type::STANDARD_DEVIATIONS => "esriRasterStretch_StandardDeviations",
        stretch_type::HISTOGRAM_EQUALIZE => "esriRasterStretch_HistogramEqualize",
        stretch_type::MINIMUM_MAXIMUM => "esriRasterStretch_MinimumMaximum",
        stretch_type::HISTOGRAM_SPECIFICATION => "esriRasterStretch_HistogramSpecification",
        stretch_type::PERCENT_MINIMUM_MAXIMUM => "esriRasterStretch_PercentMinimumMaximum",
        stretch_type::ESRI => "esriRasterStretch_ESRI",
        stretch_type::COUNT => "esriRasterStretch_Count",
        _ => "",
    };
    let label = || {
        if name.is_empty() {
            format!("源拉伸类型 {stretch_type}（不在 esriRasterStretchTypesEnum 内）")
        } else {
            format!("{name}（{stretch_type}）")
        }
    };
    match stretch_type {
        stretch_type::MINIMUM_MAXIMUM => min_max_origin("MinMax", None, min, max, diagnostics),
        stretch_type::STANDARD_DEVIATIONS => {
            let factor = match standard_deviations {
                Some(value) if value.is_finite() && value > 0.0 => value,
                Some(value) => {
                    diagnostics.push(format!(
                        "raster-stretch-unconverted: {} 的标准差参数 {value} 无效，\
                         改用 QGIS 默认 2.0",
                        label()
                    ));
                    2.0
                }
                None => {
                    diagnostics.push(format!(
                        "raster-stretch-unconverted: {} 没有标准差参数，改用 QGIS 默认 2.0",
                        label()
                    ));
                    2.0
                }
            };
            min_max_origin("StdDev", Some(factor), min, max, diagnostics)
        }
        stretch_type::PERCENT_MINIMUM_MAXIMUM => {
            // 截取百分比未在 10.1 接口中定名，先沿用 QGIS 默认 2%–98% 并诊断。
            diagnostics.push(format!(
                "raster-stretch-unconverted: {} 的截取百分比未映射，\
                 按 QGIS 默认累计截取 2%–98% 显示",
                label()
            ));
            min_max_origin("CumulativeCut", None, min, max, diagnostics)
        }
        stretch_type::CUSTOM => match (min, max) {
            (Some(min), Some(max)) if min.is_finite() && max.is_finite() && min < max => {
                min_max_origin("None", None, Some(min), Some(max), diagnostics)
            }
            _ => {
                diagnostics.push(format!(
                    "raster-stretch-unconverted: {} 的自定义 min/max 不在持久化流中，\
                         无法还原，改按 QGIS 默认的最值拉伸显示",
                    label()
                ));
                min_max_origin("MinMax", None, None, None, diagnostics)
            }
        },
        _ => {
            diagnostics.push(format!(
                "raster-stretch-unconverted: {} 没有对应的 QGIS 增强算法，未映射，\
                 按无增强显示",
                label()
            ));
            String::from(
                "<contrastEnhancement><algorithm>NoEnhancement</algorithm></contrastEnhancement>",
            )
        }
    }
}

/// 写出 `<minMaxOrigin>`（可选）与 `<contrastEnhancement>`。
///
/// `limits` 为 QGIS `QgsRasterMinMaxOrigin::Limits` 的文本名；`factor` 只对
/// `StdDev` 有意义，其余沿用 QGIS 默认 2.0（QGIS 自己的写出也总是包含该元素）。
/// `min`/`max` 同时有值且有限时写出 `<minValue>`/`<maxValue>`。
fn min_max_origin(
    limits: &str,
    factor: Option<f64>,
    min: Option<f64>,
    max: Option<f64>,
    diagnostics: &mut Vec<String>,
) -> String {
    let origin = format!(
        "<minMaxOrigin><limits>{limits}</limits><extent>WholeRaster</extent>\
         <statAccuracy>Estimated</statAccuracy><cumulativeCutLower>0.02</cumulativeCutLower>\
         <cumulativeCutUpper>0.98</cumulativeCutUpper>"
    );
    let factor = factor.unwrap_or(2.0);
    let mut values = String::new();
    if let (Some(min), Some(max)) = (min, max) {
        if min.is_finite() && max.is_finite() {
            write!(
                values,
                "<minValue>{min}</minValue><maxValue>{max}</maxValue>"
            )
            .unwrap();
        } else {
            diagnostics.push(format!(
                "raster-stretch-unconverted: 自定义 min/max（{min}, {max}）含非有限值，\
                 未写出，由 QGIS 按最值计算"
            ));
        }
    }
    format!(
        "{origin}<stdDevFactor>{factor}</stdDevFactor></minMaxOrigin>\
         <contrastEnhancement>{values}\
         <algorithm>StretchToMinimumMaximum</algorithm></contrastEnhancement>"
    )
}

/// 栅格渲染器 → `<rasterrenderer>` XML。
pub fn raster_renderer_xml(renderer: &RasterRenderer) -> Result<String, Vec<String>> {
    raster_renderer_xml_with_diagnostics(renderer).map(|r| r.xml)
}
