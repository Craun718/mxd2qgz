//! 中间模型渲染器到 QGIS `renderer-v2` XML。
//!
//! 结构以 QGIS 4.4.0-Auckland 的 `QgsCategorizedSymbolRenderer::save()` 与
//! `QgsGraduatedSymbolRenderer::save()` 实测输出为准，并用 `QgsFeatureRenderer::load()`
//! 读回核对（探测脚本见 `temp/renderer-probe/`，未提交）：
//!
//! - 分类字段（或表达式）放在根元素 `attr` 属性；多字段时 QGIS 的 GUI 只提供
//!   单字段下拉，表达式由用户在表达式构建器书写，`concat(a, ',', b)` 与
//!   `a || ',' || b` 都是合法写法；本模块采用 `concat`，字段名按
//!   `QgsExpression::quotedColumnRef` 的双引号包裹。
//! - 未匹配要素的符号：QGIS 的 `originalSymbolForFeature` 在没有命中类别时回退到
//!   **值为空的那个类别**（`symbolForValue(QVariant(""))`），`<source-symbol>` 只是
//!   GUI 新建类别的模板，渲染时不参与。因此源 `default` 符号写成一个
//!   `value="NULL" type="NULL"` 的兜底类别，同时也写入 `<source-symbol>`
//!   供 GUI 使用；写成驼峰 `<sourceSymbol>` 会被静默忽略。
//! - 分级的 `lower` 是上一级 `upper`（相邻级共享边界），第一级写 `-inf`；
//!   `upper` 是本级上界。读回后 `-inf` 为负无穷。
//! - `uuid`、`type`、`<rotation>`、`<sizescale>`、`<data-defined-properties>`
//!   省略后仍可正确读回；本模块只写 `data-defined-properties`，保持与 QGIS
//!   自身输出接近的外形。

use crate::model::{Renderer, Symbol, SymbolClass};
use crate::output::qgis_symbols::{
    ImageRegistry, single_symbol_renderer_xml_with_images, symbol_dimension, symbol_xml_with_images,
};
use std::fmt::Write as _;

/// 带诊断的写出结果：`xml` 是渲染器 XML，`diagnostics` 是保留性说明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RendererXml {
    pub xml: String,
    pub diagnostics: Vec<String>,
}

/// XML 1.0 属性值转义；与 `qgis::xml` 规则相同，返回 `String` 供本模块拼接。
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

fn is_xml_char(c: char) -> bool {
    matches!(c, '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..)
}

/// 字段名能否安全地写成 QGIS 表达式的带引号列引用。
///
/// QGIS 的 `quotedColumnRef` 用双写引号转义 `"`，解析器也接受 `]`（已实测）；
/// 但这些字符在 Shapefile、FileGDB 等后端和旧版表达式引擎中的行为没有逐一
/// 证据，本模块不猜测，遇到即拒绝并交给调用方诊断。
fn unsafe_field_reason(name: &str) -> Option<&'static str> {
    if name.is_empty() {
        return Some("字段名为空");
    }
    for c in name.chars() {
        match c {
            '"' => return Some("含双引号"),
            ']' | '[' => return Some("含方括号"),
            '\\' => return Some("含反斜杠"),
            '\n' | '\r' | '\t' => return Some("含控制字符"),
            _ => {}
        }
    }
    None
}

fn check_field_name(name: &str) -> Result<(), String> {
    match unsafe_field_reason(name) {
        Some(reason) => Err(format!(
            "unsafe-field-name: 字段名 {name:?} {reason}，QGIS 表达式无法安全引用，拒绝写出"
        )),
        None => Ok(()),
    }
}

/// QGIS 表达式的列引用：`name` → `"name"`。
fn quoted_field(name: &str) -> String {
    format!("\"{name}\"")
}

/// 构造分类表达式：单字段直接引用，多字段用 `concat` 以分隔符连接。
fn class_expression(fields: &[String], delimiter: &str) -> Result<String, Vec<String>> {
    if fields.is_empty() {
        return Err(vec!["no-fields: 唯一值渲染器没有分类字段".to_string()]);
    }
    let mut errors = Vec::new();
    for field in fields {
        if let Err(error) = check_field_name(field) {
            errors.push(error);
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    if fields.len() == 1 {
        return Ok(quoted_field(&fields[0]));
    }
    // QGIS 表达式字符串字面量用单引号，内部单引号双写转义。
    let delimiter_literal = format!("'{}'", delimiter.replace('\'', "''"));
    let mut parts = Vec::with_capacity(fields.len() * 2 - 1);
    for (index, field) in fields.iter().enumerate() {
        if index > 0 {
            parts.push(delimiter_literal.clone());
        }
        parts.push(quoted_field(field));
    }
    Ok(format!("concat({})", parts.join(", ")))
}

const EMPTY_DATA_DEFINED: &str = r#"<data-defined-properties><Option type="Map"><Option name="name" type="QString" value=""/><Option name="properties"/><Option name="type" type="QString" value="collection"/></Option></data-defined-properties>"#;

fn root_attributes(kind: &str, attr: &str) -> Result<String, String> {
    Ok(format!(
        "attr=\"{}\" enableorderby=\"0\" forceraster=\"0\" referencescale=\"-1\" symbollevels=\"0\" type=\"{kind}\"",
        xml(attr)?
    ))
}

/// `xml`/`root_attributes` 的单条错误转为错误列表。
fn one(result: Result<String, String>) -> Result<String, Vec<String>> {
    result.map_err(|e| vec![e])
}

/// 唯一值渲染器 → `categorizedSymbol` 渲染器，附带诊断。
///
/// 诊断（非致命，随 `Ok` 返回）：
/// - `mixed-symbol-dimensions`：类的符号维度与第一类不一致，该类跳过。
/// - 符号自身的诊断（`unsupported-color`、`unknown-style`、`invalid-number`）
///   以 `类值 {value:?}：` 前缀转记。
///
/// 致命错误：没有分类（`no-classes`）、字段名不安全（`unsafe-field-name`）、
/// 没有字段（`no-fields`）、第一类符号无法确定维度（`no-usable-symbol`）。
pub fn categorized_renderer_xml_with_diagnostics(
    fields: &[String],
    delimiter: &str,
    default: Option<&Symbol>,
    classes: &[SymbolClass],
) -> Result<RendererXml, Vec<String>> {
    categorized_renderer_xml_with_images(
        fields,
        delimiter,
        default,
        classes,
        &mut ImageRegistry::default(),
    )
}

/// [`categorized_renderer_xml_with_diagnostics`] 的收集图片版本：各类别
/// 符号中的图片层登记到 `images`。
pub fn categorized_renderer_xml_with_images(
    fields: &[String],
    delimiter: &str,
    default: Option<&Symbol>,
    classes: &[SymbolClass],
    images: &mut ImageRegistry,
) -> Result<RendererXml, Vec<String>> {
    if classes.is_empty() {
        return Err(vec!["no-classes: 唯一值渲染器没有分类".to_string()]);
    }
    let attr = class_expression(fields, delimiter)?;
    let first_dimension = symbol_dimension(&classes[0].symbol);
    if first_dimension.is_none() {
        return Err(vec![
            "no-usable-symbol: 唯一值渲染器的第一类符号无法确定维度".to_string(),
        ]);
    }
    let mut diagnostics = Vec::new();
    let mut categories = String::new();
    let mut symbols = String::new();
    let mut kept = 0usize;
    let mut skipped = Vec::new();
    for class in classes {
        if symbol_dimension(&class.symbol) != first_dimension {
            skipped.push(class.value.clone());
            continue;
        }
        let name = kept.to_string();
        let written = symbol_xml_with_images(&class.symbol, &name, images)?;
        for diagnostic in written.diagnostics {
            diagnostics.push(format!("类值 {:?}：{}", class.value, diagnostic));
        }
        symbols.push_str(&written.xml);
        let (value, label) = (one(xml(&class.value))?, one(xml(&class.label))?);
        write!(
            categories,
            "<category symbol=\"{name}\" value=\"{value}\" label=\"{label}\" render=\"true\"/>"
        )
        .unwrap();
        kept += 1;
    }
    if !skipped.is_empty() {
        diagnostics.push(format!(
            "mixed-symbol-dimensions: 类值 {} 的符号维度与第一类不一致，已跳过",
            skipped
                .iter()
                .map(|v| format!("{v:?}"))
                .collect::<Vec<_>>()
                .join("、")
        ));
    }
    // 源有「其他值」符号时追加 NULL 兜底类别，否则未匹配要素不会被绘制；
    // 没有 `default` 时不追加，与 ArcMap 未命中不绘制的行为一致。
    if let Some(default) = default {
        let name = kept.to_string();
        let written = symbol_xml_with_images(default, &name, images)?;
        for diagnostic in written.diagnostics {
            diagnostics.push(format!("未匹配类：{diagnostic}"));
        }
        symbols.push_str(&written.xml);
        categories.push_str(&format!(
            "<category symbol=\"{name}\" value=\"NULL\" type=\"NULL\" label=\"其他\" render=\"true\"/>"
        ));
    }
    // `<source-symbol>` 是 GUI 新建类别的模板；源没有默认符号时用第一类符号。
    let source = default.unwrap_or(&classes[0].symbol);
    let written = symbol_xml_with_images(source, "0", images)?;
    for diagnostic in written.diagnostics {
        diagnostics.push(format!("未匹配符号：{diagnostic}"));
    }
    let source_xml = written.xml;
    let mut out = String::new();
    write!(
        out,
        "<renderer-v2 {}>\n<categories>\n{categories}</categories>\n<symbols>\n{symbols}</symbols>\n<source-symbol>\n{source_xml}</source-symbol>\n{EMPTY_DATA_DEFINED}\n</renderer-v2>\n",
        one(root_attributes("categorizedSymbol", &attr))?
    )
    .unwrap();
    Ok(RendererXml {
        xml: out,
        diagnostics,
    })
}

/// 唯一值渲染器 → `categorizedSymbol` 渲染器。
pub fn categorized_renderer_xml(
    fields: &[String],
    delimiter: &str,
    default: Option<&Symbol>,
    classes: &[SymbolClass],
) -> Result<String, Vec<String>> {
    categorized_renderer_xml_with_diagnostics(fields, delimiter, default, classes).map(|r| r.xml)
}

/// 把 `f64` 写成 QGIS 自己使用的 15 位小数形式；无穷写 `-inf` / `inf`。
fn qgis_number(value: f64) -> String {
    if value.is_infinite() {
        return if value.is_sign_negative() {
            "-inf".to_string()
        } else {
            "inf".to_string()
        };
    }
    format!("{value:.15}")
}

/// 分级渲染器 → `graduatedSymbol` 渲染器，附带诊断。
///
/// `breaks[i]` 是第 `i` 级含端点的上界；`lower` 取上一级上界，第一级为 `-inf`。
/// `label` 按 `<= {upper}` 生成，不伪造源标签。
///
/// 致命错误：分级数与符号数不一致（`length-mismatch`）、没有分级（`no-ranges`）、
/// 字段名不安全（`unsafe-field-name`）。符号自身的诊断以 `分级 {i}：` 前缀转记。
pub fn graduated_renderer_xml_with_diagnostics(
    field: &str,
    breaks: &[f64],
    symbols: &[Symbol],
) -> Result<RendererXml, Vec<String>> {
    graduated_renderer_xml_with_images(field, breaks, symbols, &mut ImageRegistry::default())
}

/// [`graduated_renderer_xml_with_diagnostics`] 的收集图片版本：各级符号中
/// 的图片层登记到 `images`。
pub fn graduated_renderer_xml_with_images(
    field: &str,
    breaks: &[f64],
    symbols: &[Symbol],
    images: &mut ImageRegistry,
) -> Result<RendererXml, Vec<String>> {
    if breaks.len() != symbols.len() {
        return Err(vec![format!(
            "length-mismatch: 分级 {} 级与符号 {} 个数量不一致",
            breaks.len(),
            symbols.len()
        )]);
    }
    if breaks.is_empty() {
        return Err(vec!["no-ranges: 分级渲染器没有分级".to_string()]);
    }
    check_field_name(field).map_err(|e| vec![e])?;
    let mut diagnostics = Vec::new();
    let mut ranges = String::new();
    let mut symbol_xmls = Vec::with_capacity(symbols.len());
    for (index, (upper, symbol)) in breaks.iter().zip(symbols).enumerate() {
        // 相邻级共享边界：上一级的上界就是本级的下界，第一级取负无穷。
        let lower = if index == 0 {
            f64::NEG_INFINITY
        } else {
            breaks[index - 1]
        };
        let label = format!("<= {}", qgis_number(*upper));
        write!(
            ranges,
            "<range symbol=\"{index}\" lower=\"{}\" upper=\"{}\" label=\"{}\" render=\"true\"/>",
            qgis_number(lower),
            qgis_number(*upper),
            one(xml(&label))?
        )
        .unwrap();
        let written = symbol_xml_with_images(symbol, &index.to_string(), images)?;
        for diagnostic in written.diagnostics {
            diagnostics.push(format!("分级 {index}：{diagnostic}"));
        }
        symbol_xmls.push(written.xml);
    }
    let mut out = String::new();
    write!(
        out,
        "<renderer-v2 {} graduatedMethod=\"GraduatedColor\">\n<ranges>\n{ranges}</ranges>\n<symbols>\n{}</symbols>\n{EMPTY_DATA_DEFINED}\n</renderer-v2>\n",
        one(root_attributes("graduatedSymbol", &quoted_field(field)))?,
        symbol_xmls.concat(),
    )
    .unwrap();
    Ok(RendererXml {
        xml: out,
        diagnostics,
    })
}

/// 分级渲染器 → `graduatedSymbol` 渲染器。
pub fn graduated_renderer_xml(
    field: &str,
    breaks: &[f64],
    symbols: &[Symbol],
) -> Result<String, Vec<String>> {
    graduated_renderer_xml_with_diagnostics(field, breaks, symbols).map(|r| r.xml)
}

/// 按变体分派，附带诊断：单符号交给 `qgis_symbols`，其余在本模块构造。
pub fn renderer_xml_with_diagnostics(renderer: &Renderer) -> Result<RendererXml, Vec<String>> {
    renderer_xml_with_images(renderer, &mut ImageRegistry::default())
}

/// [`renderer_xml_with_diagnostics`] 的收集图片版本：渲染器内所有图片层
/// 登记到 `images`，调用方负责写出这些文件。
pub fn renderer_xml_with_images(
    renderer: &Renderer,
    images: &mut ImageRegistry,
) -> Result<RendererXml, Vec<String>> {
    match renderer {
        Renderer::SingleSymbol { symbol } => single_symbol_renderer_xml_with_images(symbol, images)
            .map(|result| RendererXml {
                xml: result.xml,
                diagnostics: result.diagnostics,
            }),
        Renderer::UniqueValues {
            fields,
            delimiter,
            default,
            classes,
        } => categorized_renderer_xml_with_images(
            fields,
            delimiter,
            default.as_ref(),
            classes,
            images,
        ),
        Renderer::ClassBreaks {
            field,
            breaks,
            symbols,
        } => graduated_renderer_xml_with_images(field, breaks, symbols, images),
    }
}

/// 按变体分派：单符号交给 `qgis_symbols`，其余在本模块构造。
pub fn renderer_xml(renderer: &Renderer) -> Result<String, Vec<String>> {
    renderer_xml_with_diagnostics(renderer).map(|r| r.xml)
}
