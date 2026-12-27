//! 从中间模型 [`Labeling`] 构造 QGIS 图层标注 XML（`<labeling>` 元素）。
//!
//! 只映射模型中已确认的字段：标注表达式、字体、文字颜色、光晕、文字背景、
//! 引线与放置属性。点放置优先级等模型没有的属性一律不写，由 QGIS 读回时
//! 取自身默认值。元素与属性名来自 QGIS 4.4.0-Auckland 的 API 实测
//! （`temp/probe_qgis_labels.py`、`temp/h-labels/probe_qgis_placement.py`，
//! `temp/probe_qgis_background.py`，不提交）：
//!
//! * 单标注类：`<labeling type="simple"><settings>`；
//! * 多标注类、含隐藏类或任一标注类的查询条件可翻译：
//!   `<labeling type="rule-based"><rules><rule>`，规则属性为 `filter`
//!   （QGIS 4.4 实测属性名；`filterExpression` 不被持久化）、`description`、
//!   `active`（隐藏类为 `0`），`key` 可省略，规则内嵌同一套 `<settings>`；
//! * 字体属性写在 `<text-style>` 上：`fontFamily`、`fontSize`、
//!   `fontSizeUnit="Point"`、`fontWeight`、`fontItalic`、`fontUnderline`、
//!   `fontStrikeout`。`fontWeight` 是 Qt 的 1–1000 数值，与 LOGFONT
//!   `lfWeight` 同一数值体系（400 常规、700 粗体）。
//! * 文字颜色是 `<text-style>` 的 `textColor="r,g,b,a"`（第四位为不透明度，
//!   `rgb:` 后缀可省略）。
//! * 光晕是 `<text-style>` 之后的 `<text-buffer>`：启用必须写
//!   `bufferDraw="1"`（只写颜色不启用），`bufferSize`、
//!   `bufferSizeUnits="Point"`、`bufferColor="r,g,b,a"`。QGIS 4.4 没有
//!   `bufferColorAlpha` 属性，alpha 直接写在 `bufferColor` 第四位。
//! * 文字背景是 `<text-buffer>` 之后的 `<background>`，引线是 `<settings>`
//!   末尾的 `<callout type="simple">`（见子模块 [`background`]）；
//!   有引线时 `<settings>` 还必须写 `calloutType="simple"`。
//! * 放置属性写在 `<placement>` 与 `<rendering>` 上：
//!   `placement`（`Qgis.LabelPlacement`：0 AroundPoint、1 OverPoint、
//!   2 Line、3 Curved、4 Horizontal、5 Free）、`dist`/`distUnits`、
//!   `placementFlags`（`Qgis.LabelLinePlacementFlag`：1 OnLine、2 AboveLine、
//!   4 BelowLine、8 MapOrientation）、`priority`（0–10）、
//!   `scaleVisibility`/`scaleMin`/`scaleMax`、`mergeLines`。

mod background;
mod where_clause;

use crate::model::{Color, LabelClass, LabelFont, LabelWhichFeatures, Labeling};
use background::{background_element, callout_element};

/// QGIS `Qgis.LabelLinePlacementFlag` 位值（QGIS 4.4.0-Auckland 实测）。
const LINE_ON_LINE: u32 = 1;
const LINE_ABOVE: u32 = 2;
const LINE_BELOW: u32 = 4;
const LINE_MAP_ORIENTATION: u32 = 8;

/// QGIS `Qgis.LabelPlacement` 枚举值（QGIS 4.4.0-Auckland 实测）。
const PLACEMENT_LINE: u8 = 2;
const PLACEMENT_CURVED: u8 = 3;
const PLACEMENT_HORIZONTAL: u8 = 4;

/// 单个字段引用 `[FIELD]` 中可接受的字段名字符。
///
/// QGIS 表达式解析器对双引号内几乎任意字符都不报错（含空格、引号、换行），
/// 因此不能以“能否解析”作为依据；这里保守地只接受 ASCII 字母、数字、
/// 下划线与 CJK 统一表意文字，其余一律视为不可映射。
pub(super) fn is_field_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || matches!(c, '\u{4e00}'..='\u{9fff}')
}

/// 解析 ArcMap 标注表达式；仅当它严格形如 `[FIELD]` 时返回字段名。
///
/// 空字段名、前后带其他字符、或字段名含未确认字符的表达式都返回 `None`。
fn single_field_reference(expression: &str) -> Option<&str> {
    if expression.len() < 3 || !expression.starts_with('[') || !expression.ends_with(']') {
        return None;
    }
    let name = &expression[1..expression.len() - 1];
    if name.is_empty() || !name.chars().all(is_field_name_char) {
        return None;
    }
    Some(name)
}

/// 把源表达式映射为 QGIS 表达式；仅单个字段引用可映射为 `"FIELD"`。
fn map_expression(expression: &str) -> Option<String> {
    single_field_reference(expression).map(|name| format!("\"{name}\""))
}

/// XML 1.0 允许的字符：`#x9 | #xA | #xD | [#x20-#xD7FF] | [#xE000-#xFFFD] |
/// [#x10000-#x10FFFF]`。Rust `char` 不含代理区，补充平面字符直接落入
/// `\u{10000}` 之后，无需单独判断。
pub(super) fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r') || matches!(c, '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}')
}

/// 转义属性值：`& < > " '` 与换行、回车、制表符；拒绝 XML 1.0 不允许的字符。
fn escape_attribute(value: &str) -> Result<String, String> {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            c if is_xml_char(c) => out.push(c),
            _ => {
                return Err(format!(
                    "label-xml-invalid-char: 字符 U+{:04X} 不是 XML 1.0 允许的字符",
                    c as u32
                ));
            }
        }
    }
    Ok(out)
}

/// 构造 `name="escaped"` 属性片段。
fn attribute(name: &str, value: &str) -> Result<String, String> {
    Ok(format!(" {name}=\"{}\"", escape_attribute(value)?))
}

/// QGIS 颜色语法 `r,g,b,a`（`a` 为不透明度，255 不透明）。
fn color_value(color: &Color) -> Option<String> {
    match color {
        Color::Rgb { r, g, b, alpha } => Some(format!("{r},{g},{b},{alpha}")),
        Color::Unsupported { .. } => None,
    }
}

/// `ITextSymbol::Color` → `<text-style>` 的 `textColor`。
///
/// `color` 为 `None` 时不写（QGIS 取默认黑色）；颜色空间未换算时不写并
/// 诊断 `unsupported-color`。
fn text_color_attribute(
    class: &LabelClass,
    diagnostics: &mut Vec<String>,
) -> Result<Option<String>, String> {
    let Some(color) = &class.color else {
        return Ok(None);
    };
    match color_value(color) {
        Some(value) => Ok(Some(attribute("textColor", &value)?)),
        None => {
            if let Color::Unsupported { description } = color {
                diagnostics.push(format!(
                    "unsupported-color: 标注类 {:?} 的文字颜色未换算（{description}），\
                     未写 textColor",
                    class.name
                ));
            }
            Ok(None)
        }
    }
}

/// `IMask` 光晕 → `<text-buffer>`。
///
/// ArcMap 的光晕以 `MaskSymbol` 的颜色沿文字轮廓绘制，QGIS 对应
/// `QgsTextBufferSettings`。大小按点写出（`bufferSizeUnits="Point"`），
/// 颜色 alpha 写在 `bufferColor` 第四位。遮罩大小不是有限非负数时不写
/// 光晕并诊断 `invalid-number`；光晕颜色未换算时诊断 `unsupported-color`。
fn buffer_element(class: &LabelClass, diagnostics: &mut Vec<String>) -> Result<String, String> {
    let Some(halo) = &class.halo else {
        return Ok(String::new());
    };
    if !halo.size_pt.is_finite() || halo.size_pt < 0.0 {
        diagnostics.push(format!(
            "invalid-number: 标注类 {:?} 的 MaskSize {} 不是有限非负数，未写光晕",
            class.name, halo.size_pt
        ));
        return Ok(String::new());
    }
    let Some(color) = color_value(&halo.color) else {
        let Color::Unsupported { description } = &halo.color else {
            unreachable!("color_value 只对 Unsupported 返回 None");
        };
        diagnostics.push(format!(
            "unsupported-color: 标注类 {:?} 的光晕颜色未换算（{description}），\
             未写 text-buffer",
            class.name
        ));
        return Ok(String::new());
    };
    if let Some(style) = halo.style {
        diagnostics.push(format!(
            "labeling-halo: 标注类 {:?} 的光晕按 MaskStyle 原始值 {style} 写出\
             （10.1 esriMaskStyle：0 esriMSNone、1 esriMSHalo）；遮罩符号的填充\
             样式与轮廓未映射",
            class.name
        ));
    }
    Ok(format!(
        "<text-buffer bufferDraw=\"1\" bufferSize=\"{}\" bufferSizeUnits=\"Point\" \
         bufferColor=\"{color}\"/>",
        format_number(halo.size_pt)
    ))
}

/// 字体属性；`font` 为 `None` 时返回空串并记录诊断。
fn font_attributes(
    font: Option<&LabelFont>,
    class_name: &str,
    diagnostics: &mut Vec<String>,
) -> Result<String, String> {
    let Some(font) = font else {
        diagnostics.push(format!(
            "font-unavailable: 标注类 {class_name:?} 没有可用字体，未写字体属性"
        ));
        return Ok(String::new());
    };
    let mut out = String::new();
    match font.name.as_deref() {
        Some(name) if !name.is_empty() => out.push_str(&attribute("fontFamily", name)?),
        _ => diagnostics.push(format!(
            "font-name-unavailable: 标注类 {class_name:?} 的字体名不是合法 UTF-8 或为空，未写 fontFamily"
        )),
    }
    if font.size_pt.is_finite() {
        out.push_str(&attribute("fontSize", &format!("{}", font.size_pt))?);
        out.push_str(" fontSizeUnit=\"Point\"");
    } else {
        diagnostics.push(format!(
            "font-size-invalid: 标注类 {class_name:?} 的字号不是有限数值，未写 fontSize"
        ));
    }
    match font.weight {
        0 => diagnostics.push(format!(
            "font-weight-unspecified: 标注类 {class_name:?} 的字重为 0（FW_DONTCARE），未写 fontWeight"
        )),
        1..=1000 => out.push_str(&attribute("fontWeight", &font.weight.to_string())?),
        weight => {
            out.push_str(" fontWeight=\"1000\"");
            diagnostics.push(format!(
                "font-weight-clamped: 标注类 {class_name:?} 的字重 {weight} 超出 1–1000，按 1000 写出"
            ));
        }
    }
    out.push_str(" fontItalic=\"");
    out.push(if font.style_bits & 1 != 0 { '1' } else { '0' });
    out.push_str("\" fontUnderline=\"");
    out.push(if font.style_bits & 2 != 0 { '1' } else { '0' });
    out.push_str("\" fontStrikeout=\"");
    out.push(if font.style_bits & 4 != 0 { '1' } else { '0' });
    out.push('"');
    diagnostics.push(format!(
        "font-charset: 标注类 {class_name:?} 的字体字符集为 {}（QGIS 无对应属性，未映射）",
        font.charset
    ));
    Ok(out)
}

/// 单个标注类的 `<settings>` 元素。
fn class_settings(
    class: &LabelClass,
    field_name: Option<&str>,
    diagnostics: &mut Vec<String>,
) -> Result<String, String> {
    let font = font_attributes(class.font.as_ref(), &class.name, diagnostics)?;
    let text_color = text_color_attribute(class, diagnostics)?;
    let (field, is_expression) = match field_name {
        // 单个字段引用映射为 QGIS 表达式（带双引号），由表达式引擎求值。
        Some(expression) => (attribute("fieldName", expression)?, "1"),
        // 未转换的表达式不写原文，fieldName 留空。
        None => (" fieldName=\"\"".to_owned(), "0"),
    };
    let placement = placement_element(class, diagnostics)?;
    let rendering = rendering_element(class);
    let buffer = buffer_element(class, diagnostics)?;
    let background = background_element(class, diagnostics)?;
    let callout = callout_element(class, diagnostics)?;
    if !rendering.is_empty() {
        diagnostics.push(format!(
            "labeling-scale-approximate: 标注类 {:?} 的比例范围按「ArcMap 最大/最小比例\
             ↔ QGIS scaleMin/scaleMax」的制图惯例映射；10.1 原生比较逻辑未定位，\
             方向未经 ArcMap 运行取证",
            class.name
        ));
    }
    let text_color = text_color.unwrap_or_default();
    // calloutType 与 <callout> 必须同时存在，缺任一 QGIS 都把引线读回为禁用。
    let callout_type = if callout.is_empty() {
        ""
    } else {
        " calloutType=\"simple\""
    };
    Ok(format!(
        "<settings{callout_type}><text-style{field} isExpression=\"{is_expression}\"{font}{text_color}/>\
         {buffer}{background}{placement}{rendering}{callout}</settings>"
    ))
}

/// 把 ArcMap 的线放置标志映射为 QGIS `placementFlags` 位与 `placement` 模式。
///
/// 逐项结论（ArcMap 属性 → QGIS）：
///
/// - `Above` → `AboveLine`(2)，`Below` → `BelowLine`(4)：直接对应。同时
///   写 `MapOrientation`(8)，使 Above/Below 按地图方向解释（QGIS 4.4 头
///   文件：省略该位时 Above/Below 按线要素方向解释；QGIS 自身缺省也带
///   该位）。ArcMap 的 Above/Below 按地图方向理解，这一点未在 ArcMap
///   运行取证。
/// - `OnTop` → `OnLine`(1)：直接对应（ArcMap 的「在线上」即 QGIS 的 OnLine）。
/// - `ProduceCurvedLabels` → `placement="3"`（Curved）：近似。ArcMap 的
///   曲线是线放置的可选属性，QGIS 的 Curved 是独立放置模式，开启后
///   不再使用 Above/Below 位。
/// - `Horizontal` → `placement="4"`（Horizontal）：近似，同上。这两个
///   模式只对线图层有意义，而模型没有几何类型，所以只在线放置标志
///   显式开启时写出。
/// - `Parallel`/`Perpendicular`：无对应。QGIS 线放置总是沿线方向，没有
///   垂直于线的放置模式。
/// - `Left`/`Right`/`InLine`/`AtStart`/`AtEnd`：无对应，不写，只诊断。
/// - `Offset` → `dist`：单位未确认时不写（见 [`offset_attribute`]）。
///
/// 模型没有图层几何类型，因此不写点/面放置模式（`AroundPoint`、
/// `OverPoint`、`Free`），由 QGIS 按图层几何取默认值。
fn placement_element(class: &LabelClass, diagnostics: &mut Vec<String>) -> Result<String, String> {
    let mut attributes = String::new();
    let mut approximate: Vec<&str> = Vec::new();
    let mut unmapped: Vec<&str> = Vec::new();

    if let Some(which) = class.which_features {
        if which != LabelWhichFeatures::AllFeatures {
            // QGIS 的标注总是对全部要素求值（规则过滤器另算）；「仅可见/选中
            // 要素」没有对应的图层级开关。
            unmapped.push(match which {
                LabelWhichFeatures::VisibleFeatures => "LabelWhichFeatures=esriVisibleFeatures",
                LabelWhichFeatures::SelectedFeatures => "LabelWhichFeatures=esriSelectedFeatures",
                LabelWhichFeatures::AllFeatures => unreachable!(),
            });
        }
    }

    if let Some(position) = &class.line_position {
        let mut flags = 0u32;
        if position.on_top {
            flags |= LINE_ON_LINE;
        }
        if position.above {
            flags |= LINE_ABOVE;
        }
        if position.below {
            flags |= LINE_BELOW;
        }
        if flags & (LINE_ABOVE | LINE_BELOW) != 0 {
            // 保持 Above/Below 的地图方向语义，与 QGIS 自身缺省一致。
            flags |= LINE_MAP_ORIENTATION;
        }
        // ArcMap 的 Horizontal 与 Curved 是与 Above/Below/OnTop 并列的可选
        // 位置；QGIS 用独立放置模式表达，故只取其一并按近似处理。
        let line_mode = if position.curved == Some(true) {
            approximate.push("ProduceCurvedLabels→placement=Curved");
            Some(PLACEMENT_CURVED)
        } else if position.horizontal {
            approximate.push("Horizontal→placement=Horizontal");
            Some(PLACEMENT_HORIZONTAL)
        } else {
            None
        };
        if flags & (LINE_ON_LINE | LINE_ABOVE | LINE_BELOW) != 0 {
            // ArcMap 默认 Above 与 InLine 同时为真；QGIS 线放置默认也是
            // 沿线上方，这里显式写出放置模式与标志，读回后不依赖默认值。
            let mode = line_mode.unwrap_or(PLACEMENT_LINE);
            attributes.push_str(&attribute("placement", &mode.to_string())?);
            attributes.push_str(&attribute("placementFlags", &flags.to_string())?);
        } else if let Some(mode) = line_mode {
            // 只有 Curved/Horizontal 而没有任何上/下/线上标志时仍写出模式，
            // 因为这两个 ArcMap 属性本身就决定线放置形态。
            attributes.push_str(&attribute("placement", &mode.to_string())?);
        }
        for (enabled, name) in [
            (position.left, "Left"),
            (position.right, "Right"),
            (position.in_line, "InLine"),
            (position.at_start, "AtStart"),
            (position.at_end, "AtEnd"),
            (position.parallel, "Parallel"),
            (position.perpendicular, "Perpendicular"),
        ] {
            if enabled {
                unmapped.push(name);
            }
        }
    }

    if let Some(offset) = offset_attribute(class, diagnostics)? {
        attributes.push_str(&offset);
    }
    if let Some(priority) = priority_attribute(class, diagnostics)? {
        attributes.push_str(&priority);
    }

    if !approximate.is_empty() {
        diagnostics.push(format!(
            "labeling-placement-approximate: 标注类 {:?} 的放置属性为近似映射：{}",
            class.name,
            approximate.join("、")
        ));
    }
    if !unmapped.is_empty() {
        diagnostics.push(format!(
            "labeling-placement-partial: 标注类 {:?} 的放置属性在 QGIS 无对应，未映射：{}",
            class.name,
            unmapped.join("、")
        ));
    }
    if attributes.is_empty() {
        return Ok(String::new());
    }
    Ok(format!("<placement{attributes}/>"))
}

/// `Offset` → `dist`。ArcMap 的 Offset 单位由标注类的 `Units` 决定；
/// 单位未读到或不在已确认的换算表内时不写 `dist`，只诊断。
fn offset_attribute(
    class: &LabelClass,
    diagnostics: &mut Vec<String>,
) -> Result<Option<String>, String> {
    let Some(offset) = class.offset else {
        return Ok(None);
    };
    if !offset.is_finite() {
        diagnostics.push(format!(
            "labeling-placement-partial: 标注类 {:?} 的 Offset 不是有限数值，未写 dist",
            class.name
        ));
        return Ok(None);
    }
    // 只接受与 QGIS `distUnits` 同名的单位；其余单位（码、英里、度等）不换算。
    let unit = match class.units {
        Some(1) => Some("Inch"),
        Some(2) => Some("Point"),
        Some(3) => Some("Foot"),
        Some(7) => Some("MM"),
        Some(8) => Some("CM"),
        Some(9) => Some("M"),
        Some(10) => Some("KM"),
        _ => None,
    };
    let Some(unit) = unit else {
        diagnostics.push(format!(
            "labeling-placement-units-unknown: 标注类 {:?} 的 Offset {offset} 的单位 {:?} \
             未确认（esriUnits 4/5/6/11/12 尚未取证与 QGIS 单位的换算），未写 dist",
            class.name, class.units
        ));
        return Ok(None);
    };
    Ok(Some(format!(
        " dist=\"{}\" distUnits=\"{unit}\"",
        format_number(offset)
    )))
}

/// 把 `f64` 写成 QGIS 使用的十进制形式；调用方已排除 NaN 与无穷。
fn format_number(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// `Priority` → `priority`。ArcGIS 与 QGIS 的取值范围都是 0–10（ArcGIS 10.1
/// 文档与 QGIS 4.4 `QgsPalLayerSettings.priority()` 文档一致），直接写出；
/// 越界值钳到 0–10 并诊断。
fn priority_attribute(
    class: &LabelClass,
    diagnostics: &mut Vec<String>,
) -> Result<Option<String>, String> {
    let Some(priority) = class.priority else {
        return Ok(None);
    };
    let clamped = priority.clamp(0, 10);
    if clamped != priority {
        diagnostics.push(format!(
            "labeling-placement-clamped: 标注类 {:?} 的 Priority {priority} 超出 0–10，\
             按 {clamped} 写出",
            class.name
        ));
    }
    Ok(Some(format!(" priority=\"{clamped}\"")))
}

/// 标注比例范围 → `<rendering>` 的 `scaleVisibility`/`scaleMin`/`scaleMax`。
///
/// 两边的「最小/最大比例」都按制图惯例（比例越大越放大）命名，分母方向
/// 相反：ArcMap `AnnotationMaximumScale`（最放大）对应 QGIS `scaleMin`
/// （最小分母，`QgsPalLayerSettings::maximumScale`），ArcMap
/// `AnnotationMinimumScale`（最缩小）对应 QGIS `scaleMax`。QGIS 4.4 头文件
/// 注明 `maximumScale` 是「most zoomed in」、`minimumScale` 是「most zoomed
/// out」。ArcMap 一侧的方向依据 ArcObjects 属性文档，10.1 原生比较代码
/// 未定位。两侧都是 0 表示不限制；任一侧非零时开启 `scaleVisibility`。
fn rendering_element(class: &LabelClass) -> String {
    let (zoomed_in, zoomed_out) = match (class.max_scale, class.min_scale) {
        (Some(zoomed_in), Some(zoomed_out)) => (zoomed_in, zoomed_out),
        _ => return String::new(),
    };
    let (in_finite, out_finite) = (zoomed_in.is_finite(), zoomed_out.is_finite());
    if !in_finite && !out_finite {
        return String::new();
    }
    let in_visible = in_finite && zoomed_in != 0.0;
    let out_visible = out_finite && zoomed_out != 0.0;
    if !in_visible && !out_visible {
        return String::new();
    }
    let format = |value: f64| {
        if value.is_finite() {
            format_number(value)
        } else {
            "0".to_owned()
        }
    };
    format!(
        "<rendering scaleVisibility=\"1\" scaleMin=\"{}\" scaleMax=\"{}\"/>",
        format(zoomed_in),
        format(zoomed_out)
    )
}

/// 单个标注类的 `<rule>` 元素；`filter` 是已翻译的 QGIS 表达式。
fn class_rule(class: &LabelClass, filter: Option<&str>, settings: &str) -> Result<String, String> {
    let mut attributes = String::from(if class.visible {
        " active=\"1\""
    } else {
        " active=\"0\""
    });
    if !class.name.is_empty() {
        attributes.push_str(&attribute("description", &class.name)?);
    }
    if let Some(filter) = filter {
        attributes.push_str(&attribute("filter", filter)?);
    }
    Ok(format!("<rule{attributes}>{settings}</rule>"))
}

/// 从中间模型构造 QGIS `<labeling>` 元素。
///
/// 返回 `(XML, 诊断)`；`None` 表示不写标注配置（图层标注关闭或没有标注类）。
/// 诊断以 `code: 说明` 形式给出，成功时也可能有（如隐藏类、字体缺失）。
/// 只有无法构造 XML（如属性值含 XML 1.0 不允许的字符）时才返回 `Err`。
pub fn labeling_xml(labeling: &Labeling) -> Result<(Option<String>, Vec<String>), Vec<String>> {
    let mut diagnostics = Vec::new();
    if !labeling.enabled {
        diagnostics.push("labeling-disabled: 图层标注开关关闭，未写出标注配置".to_owned());
        return Ok((None, diagnostics));
    }
    if labeling.classes.is_empty() {
        diagnostics.push("labeling-partial: 标注开关开启但没有标注类，未写出标注配置".to_owned());
        return Ok((None, diagnostics));
    }

    diagnostics.push(
        "expression-engine-unknown: ArcMap 标注表达式引擎（VBScript 或 JScript）未定，\
         仅转换形如 [字段] 的单字段表达式"
            .to_owned(),
    );

    let visible = labeling
        .classes
        .iter()
        .filter(|class| class.visible)
        .count();

    let filters = labeling
        .classes
        .iter()
        .map(|class| {
            if class.where_clause.is_empty() {
                return None;
            }
            match where_clause::translate(&class.where_clause) {
                Ok(filter) => Some(filter),
                Err(reason) => {
                    diagnostics.push(format!(
                        "where-clause-unconverted: 标注类 {:?} 的查询条件 {:?} 未映射\
                         （{reason}）；未写规则过滤器",
                        class.name, class.where_clause
                    ));
                    None
                }
            }
        })
        .collect::<Vec<_>>();
    let any_filter = filters.iter().any(Option::is_some);
    let rule_based = labeling.classes.len() > 1 || visible < labeling.classes.len() || any_filter;
    if rule_based && visible > 1 {
        diagnostics.push(format!(
            "labeling-partial: {visible} 个可见标注类的规则会各自对要素求值；\
             多个规则可能重叠并重复标注，仅凭查询条件语法无法判断是否互斥"
        ));
    }

    let mut rules = String::new();
    let mut simple_settings = None;
    for (class, filter) in labeling.classes.iter().zip(&filters) {
        let field_name = match map_expression(&class.expression) {
            Some(expression) => Some(expression),
            None => {
                diagnostics.push(format!(
                    "labeling-partial: 标注类 {:?} 的表达式 {:?} 不是单个字段引用，\
                     未转换，fieldName 留空",
                    class.name, class.expression
                ));
                None
            }
        };
        if !class.visible {
            diagnostics.push(format!(
                "label-class-hidden: 标注类 {:?} 不可见，规则按 active=\"0\" 写出",
                class.name
            ));
        }
        let settings = match class_settings(class, field_name.as_deref(), &mut diagnostics) {
            Ok(settings) => settings,
            Err(message) => {
                diagnostics.push(message);
                return Err(diagnostics);
            }
        };
        if rule_based {
            match class_rule(class, filter.as_deref(), &settings) {
                Ok(rule) => rules.push_str(&rule),
                Err(message) => {
                    diagnostics.push(message);
                    return Err(diagnostics);
                }
            }
        } else {
            simple_settings = Some(settings);
        }
    }

    diagnostics.push(
        "labeling-partial: 已映射标注表达式、可确定等价的查询条件、字体、文字颜色、\
         光晕、文字背景与引线，以及放置属性（线放置标志、偏移、优先级、比例\
         范围）；点放置优先级与 BOLP 前缀字段未映射"
            .to_owned(),
    );

    if rule_based {
        Ok((
            Some(format!(
                "<labeling type=\"rule-based\"><rules>{rules}</rules></labeling>"
            )),
            diagnostics,
        ))
    } else {
        Ok((
            Some(format!(
                "<labeling type=\"simple\">{}</labeling>",
                simple_settings.unwrap_or_default()
            )),
            diagnostics,
        ))
    }
}
