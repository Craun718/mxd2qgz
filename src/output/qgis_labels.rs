//! 从中间模型 [`Labeling`] 构造 QGIS 图层标注 XML（`<labeling>` 元素）。
//!
//! 只映射模型中已确认的字段：标注表达式与字体。颜色、缓冲区、放置等
//! 模型没有的属性一律不写，由 QGIS 读回时取自身默认值。元素与属性名来自
//! QGIS 4.4.0-Auckland 的 API 实测（`temp/probe_qgis_labels.py`，不提交）：
//!
//! * 单标注类：`<labeling type="simple"><settings>`；
//! * 多标注类或含隐藏类：`<labeling type="rule-based"><rules><rule>`，规则
//!   属性为 `description`、`active`（隐藏类为 `0`），`key` 可省略，规则内嵌
//!   同一套 `<settings>`；
//! * 字体属性写在 `<text-style>` 上：`fontFamily`、`fontSize`、
//!   `fontSizeUnit="Point"`、`fontWeight`、`fontItalic`、`fontUnderline`、
//!   `fontStrikeout`。`fontWeight` 是 Qt 的 1–1000 数值，与 LOGFONT
//!   `lfWeight` 同一数值体系（400 常规、700 粗体）。

use crate::model::{LabelClass, LabelFont, Labeling};

/// 单个字段引用 `[FIELD]` 中可接受的字段名字符。
///
/// QGIS 表达式解析器对双引号内几乎任意字符都不报错（含空格、引号、换行），
/// 因此不能以“能否解析”作为依据；这里保守地只接受 ASCII 字母、数字、
/// 下划线与 CJK 统一表意文字，其余一律视为不可映射。
fn is_field_name_char(c: char) -> bool {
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
fn is_xml_char(c: char) -> bool {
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
    let (field, is_expression) = match field_name {
        // 单个字段引用映射为 QGIS 表达式（带双引号），由表达式引擎求值。
        Some(expression) => (attribute("fieldName", expression)?, "1"),
        // 未转换的表达式不写原文，fieldName 留空。
        None => (" fieldName=\"\"".to_owned(), "0"),
    };
    Ok(format!(
        "<settings><text-style{field} isExpression=\"{is_expression}\"{font}/></settings>"
    ))
}

/// 单个标注类的 `<rule>` 元素；`filter` 不写，因为模型没有标注类查询条件。
fn class_rule(class: &LabelClass, settings: &str) -> Result<String, String> {
    let mut attributes = String::from(if class.visible {
        " active=\"1\""
    } else {
        " active=\"0\""
    });
    if !class.name.is_empty() {
        attributes.push_str(&attribute("description", &class.name)?);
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
    let rule_based = labeling.classes.len() > 1 || visible < labeling.classes.len();
    if rule_based && visible > 1 {
        diagnostics.push(
            "labeling-partial: 标注类查询条件未映射为 QGIS 规则过滤器，多个可见标注\
             类的规则会各自对全部要素求值，可能重复标注"
                .to_owned(),
        );
    }

    let mut rules = String::new();
    let mut simple_settings = None;
    for class in &labeling.classes {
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
        if !class.where_clause.is_empty() {
            diagnostics.push(format!(
                "where-clause-unconverted: 标注类 {:?} 的查询条件 {:?} 未映射；\
                 ArcMap SQL 方言与 QGIS 表达式的对应关系未取证",
                class.name, class.where_clause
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
            match class_rule(class, &settings) {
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

    diagnostics
        .push("labeling-partial: 仅映射标注表达式与字体；颜色、缓冲区、放置等未映射".to_owned());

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
