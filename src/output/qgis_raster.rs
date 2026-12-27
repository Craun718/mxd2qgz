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
//!   `value` 是该类的上界（含），取 ArcMap 的下一个断点。10.1 原生取证与
//!   QGIS 4.4.1 实测确认：二者对所有有限值 `x ≤ breaks.last()` 逐点一致
//!   （低于首界归第一类，断点上归上一类）；因此不再发
//!   `raster-classify-boundary-approximate`。末界以上 `(breaks.last(), +∞)`
//!   原生归末类而 QGIS 留透明（未追加 `DBL_MAX` 尾条目以避免图例出现重复
//!   末类条目），`±∞`/NaN 差异见 `docs/mxd-10.1-raster-classify-boundary.md`。
//! - 唯一值 → `type="paletted"`，每个像元值一条 `<paletteEntry>`；一个类含
//!   多个值时图例显示为多条。重复值只保留首个类别并诊断。
//! - 离散颜色 → `type="paletted"`，`band="1"`，每个持久化颜色按数组序号写成
//!   `<paletteEntry value=i>`。10.1 静态分析（见
//!   `docs/mxd-10.1-raster-discrete-draw.md`）确认 Draw 对像元值按欧几里得取模
//!   回绕至 `0..N-1`、显示固定按 `0xAARRGGBB` 解释、仅 `N < 256` 时写背景槽，
//!   且 NaN/±Inf 静态推定越界读；由于未做运行取证且 QGIS `paletted` 不表达
//!   取模回绕与掩码覆写，每次写出仍追加 `raster-discrete-index-approximate`
//!   诊断。显示参数（透明度、亮度、对比度）写 `opacity` 与紧随其后的
//!   `<brightnesscontrast>`，见下文。
//! - 显示参数：透明度 `T` 写 `opacity="1−T/100"`（QGIS 4.4.1 实测
//!   `QgsRasterLayer.setOpacity(0.67)` 写出 `opacity="0.67"`，`setOpacity(1)` 写出
//!   `opacity="1"`）；10.1 的亮度/对比度按原生逐像元公式换算为
//!   `<brightnesscontrast brightness= contrast= gamma="1"/>`。QGIS 自身把它放在
//!   `<pipe>` 内渲染器之后；本模块的渲染器元素由 `qgis::layers` 直接放进
//!   `<maplayer>`，没有 `<pipe>` 时 QGIS 4.4.1 仍能读回。换算公式、误差与
//!   证据见 `docs/mxd-10.1-raster-renderer.md` 的「显示参数」。
//! - RGB → `type="multibandcolor"`，`redBand`/`greenBand`/`blueBand` 是 QGIS 的
//!   **一基**波段号；源 MXD 为零基，写出时 `+1`。
//! - 拉伸 → `type="singlebandgray"`，`grayBand` 同样 `+1`。`<contrastEnhancement>`
//!   的 `<algorithm>` 由 `esriRasterStretchTypesEnum` 映射；标准差与最值拉伸
//!   另写 `<minMaxOrigin><limits>`。映射依据与 QGIS 4.4 实测见
//!   `docs/mxd-10.1-raster-renderer.md` 的「拉伸类型枚举与 min/max」。
//! - `<minMaxOrigin>`、`nodataColor`、`opacity`、`alphaBand` 省略后读回为 QGIS
//!   默认值；本模块只写 `opacity="1"` 与 `alphaBand="-1"` 保持外形接近。

use crate::model::{Color, RasterDisplayEffects, RasterRenderer};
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

/// 透明度百分比 → QGIS `opacity` 文本；越界值钳到 0..100 并诊断。
///
/// QGIS 4.4.1 对 `setOpacity(0.67)` 写出 `opacity="0.67"`、对 `setOpacity(1)`
/// 写出 `opacity="1"`；`None` 表示源没有可映射的值，写默认的 `1`。
fn opacity_text(transparency: Option<i32>, diagnostics: &mut Vec<String>) -> String {
    let Some(value) = transparency else {
        return "1".to_string();
    };
    let clamped = value.clamp(0, 100);
    if clamped != value {
        diagnostics.push(format!(
            "raster-discrete-effects-out-of-range: 透明度 {value} 超出 0..100 的百分比范围，按 {clamped} 写出"
        ));
    }
    number_text(f64::from(100 - clamped) / 100.0)
}

/// 10.1 对比度 K → 原生逐像元公式的斜率 k。
///
/// `RasterRenderer.dll` 10.1 `0x7c98f660`：K≥0 时 `k = 100/(100−K)`，K<0 时
/// `k = (100+K)/100`。K=100 是硬阈值分支，K>100 除以负数、K≤−100 斜率不为正，
/// 都不是正常显示区间；这里取 QGIS 能表达的上限 4（对比度 100）与下限 0
/// （对比度 −100），由调用方诊断。
fn native_slope(contrast: i32) -> f64 {
    if contrast >= 100 {
        4.0
    } else if contrast >= 0 {
        100.0 / (100.0 - f64::from(contrast))
    } else {
        ((100.0 + f64::from(contrast)) / 100.0).max(0.0)
    }
}

/// 10.1 亮度 L、对比度 K → `<brightnesscontrast>` 元素与诊断。
///
/// 原生：`out = clamp(trunc(128 + (c − 127.5 + 2.55·L)·k))`。QGIS 4.4.1 实测：
/// `out = clamp((c − 127.5)·((100+C)/100)² + 127.5 + B)`，亮度在对比度之后相加。
/// 令斜率相等得 `C = 100(√k − 1)`，令截距相等得 `B = 0.5 + 2.55·L·k`。QGIS 的
/// setter 把 B 钳到 ±255、C 钳到 ±100，而 XML 里的越界值读回不钳制，所以这里
/// 先钳制再写出。两个参数都缺省时不写元素。
fn brightness_contrast_xml(effects: &RasterDisplayEffects) -> (String, Vec<String>) {
    let mut diagnostics = Vec::new();
    if effects.brightness.is_none() && effects.contrast.is_none() {
        return (String::new(), diagnostics);
    }
    let brightness = effects.brightness.unwrap_or(0);
    let contrast = effects.contrast.unwrap_or(0);
    let slope = native_slope(contrast);
    let contrast_raw = 100.0 * (slope.sqrt() - 1.0);
    let brightness_raw = 0.5 + 2.55 * f64::from(brightness) * slope;
    let contrast_q = contrast_raw.round().clamp(-100.0, 100.0) as i32;
    let brightness_q = brightness_raw.round().clamp(-255.0, 255.0) as i32;
    if let Some(value) = effects.contrast {
        if value >= 100 {
            diagnostics.push(format!(
                "raster-discrete-effects-out-of-range: 对比度 {value} 超出 QGIS 的 ±100；\
                 10.1 原生在 K=100 为硬阈值、K>100 为除以负数的异常分支，这里按 \
                 contrast=100（斜率 4）近似"
            ));
        } else if value <= -100 {
            diagnostics.push(format!(
                "raster-discrete-effects-out-of-range: 对比度 {value} 超出 QGIS 的 ±100；\
                 10.1 原生斜率 (100+K)/100 不大于 0，这里按 contrast=-100（斜率 0）近似"
            ));
        } else if contrast_raw.abs() > 100.0 {
            diagnostics.push(format!(
                "raster-discrete-effects-out-of-range: 对比度 {value} 的原生斜率 {slope:.3} \
                 超出 QGIS 对比度的 4 倍上限，{contrast_raw:.1} 钳到 {contrast_q}"
            ));
        }
    }
    if effects.brightness.is_some() && brightness_raw.abs() > 255.0 {
        diagnostics.push(format!(
            "raster-discrete-effects-out-of-range: 亮度 {brightness} 经斜率 {slope:.3} \
             放大后 {brightness_raw:.1} 超出 QGIS 的 ±255，钳到 {brightness_q}"
        ));
    }
    (
        format!(
            "<brightnesscontrast brightness=\"{brightness_q}\" contrast=\"{contrast_q}\" gamma=\"1\"/>"
        ),
        diagnostics,
    )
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
        RasterRenderer::DiscreteColor { colors, effects } => {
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
            let bg_note = if colors.len() < 256 {
                format!(
                    "N={} < 256 时存在背景槽 table[{}]",
                    colors.len(),
                    colors.len()
                )
            } else {
                format!("N={} >= 256 时无背景槽且走 32bpp", colors.len())
            };
            let mut diagnostics = vec![format!(
                "raster-discrete-index-approximate: 离散颜色按持久化数组序号作为像元值写出；\
                 Draw 显示固定按 0xAARRGGBB 解释（与来源无关）；\
                 10.1 静态分析（未运行取证）：像元值按欧几里得取模回绕至 0..N-1，\
                 NaN/±Inf 未标记为 NoData 时静态推定负余数越界读/低字节写入，\
                 {bg_note}，1bpp 掩码位为 1 时覆写为背景色或背景索引"
            )];
            let opacity = opacity_text(effects.transparency, &mut diagnostics);
            let (brightness_contrast, effect_diagnostics) = brightness_contrast_xml(effects);
            diagnostics.extend(effect_diagnostics);
            if effects.transparency.is_none() {
                // 10.1 的透明度持久化于 RasterLayer.long_f4（ILayerEffects::Transparency），
                // 经投影写入本字段；为 None 表示未提供图层尾段或源值为 0（完全不透明）。
                diagnostics.push(
                    "raster-discrete-effects-partial: 透明度未从图层侧注入（可能缺少图层尾段 RasterLayer.long_f4，或源值为 0）"
                        .to_string(),
                );
            }
            let mut out = String::new();
            write!(
                out,
                "<rasterrenderer alphaBand=\"-1\" band=\"1\" opacity=\"{opacity}\" type=\"paletted\">\
                 <colorPalette>{palette}</colorPalette></rasterrenderer>{brightness_contrast}"
            )
            .unwrap();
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
            // 10.1 原生（RasterCoreLib PrepareDiapasones / FindIndex + Wine 运行取证）
            // 与 QGIS 4.4.1 DISCRETE 实测均为上界含：对所有有限 x ≤ last 逐点一致，
            // 故不再发出 raster-classify-boundary-approximate。
            // 暂不追加 DBL_MAX 尾条目（避免 QGIS 图例多出重复末类条目，待 UI 目视核对）；
            // x > last 与 ±∞ / NaN 在 QGIS 留透明，见 docs/mxd-10.1-raster-classify-boundary.md。
            let diagnostics = Vec::new();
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
