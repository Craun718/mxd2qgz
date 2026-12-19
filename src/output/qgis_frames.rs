//! 多数据框的 QGIS 输出辅助。
//!
//! QGIS 工程只有一个图层树和一个画布，多个数据框没有直接对应物。本模块让
//! 调用方明确选择一个主数据框，其余框以未勾选的图层树组保留层级，避免静默
//! 丢弃。未选框的图层只生成占位条目，不构造数据源 URI。

use crate::model::{DataFrame, LayerKind, LayerNode, Map};
use std::fmt::Write as _;

/// 主数据框的选择方式。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FrameSelection {
    /// 源顺序的第 0 框。
    First,
    /// 源顺序中的指定序号。
    Index(usize),
    /// 按名称精确匹配。
    Name(String),
}

impl Default for FrameSelection {
    fn default() -> Self {
        Self::First
    }
}

/// 解析 `--frame` 选项值：`first`、`index:N` 或 `name:...`。
///
/// `index:` 后必须是 0 起的非负十进制整数（允许前导零，不允许正负号）；
/// `name:` 后的名称原样使用（可为空串）。
pub fn parse_frame_selection(value: &str) -> Option<FrameSelection> {
    if value == "first" {
        return Some(FrameSelection::First);
    }
    if let Some(index) = value.strip_prefix("index:") {
        if index.is_empty() || !index.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        return index.parse::<usize>().ok().map(FrameSelection::Index);
    }
    value
        .strip_prefix("name:")
        .map(|name| FrameSelection::Name(name.to_owned()))
}

/// 未选中框的诊断前缀；每条诊断以此开头。
pub const FRAME_NOT_SELECTED: &str = "frame-not-selected";

/// 图层树允许的最大嵌套层数，与单框输出保持一致。
const MAX_DEPTH: usize = 128;
/// 错误消息中框名的最大字符数。
const NAME_PREVIEW_CHARS: usize = 60;

/// 按选择方式返回主数据框的序号与引用。
pub fn select_frame<'a>(
    map: &'a Map,
    selection: &FrameSelection,
) -> Result<(usize, &'a DataFrame), String> {
    let len = map.frames.len();
    match selection {
        FrameSelection::First => map
            .frames
            .first()
            .map(|frame| (0, frame))
            .ok_or_else(|| "模型没有数据框，无法选择主数据框".to_string()),
        FrameSelection::Index(index) => {
            if *index >= len {
                return Err(if len == 0 {
                    format!("数据框序号 {index} 越界；模型没有数据框")
                } else {
                    format!("数据框序号 {index} 越界；合法范围为 0..{len}")
                });
            }
            Ok((*index, &map.frames[*index]))
        }
        FrameSelection::Name(name) => map
            .frames
            .iter()
            .enumerate()
            .find(|(_, frame)| frame.name == *name)
            .map(|(index, frame)| (index, frame))
            .ok_or_else(|| {
                if len == 0 {
                    format!("没有名为 {} 的数据框；模型没有数据框", preview(name))
                } else {
                    let names: Vec<String> = map
                        .frames
                        .iter()
                        .map(|frame| preview(&frame.name))
                        .collect();
                    format!(
                        "没有名为 {} 的数据框；可用框名：{}",
                        preview(name),
                        names.join("、")
                    )
                }
            }),
    }
}

/// 生成未选中数据框的图层树组，以及每个未选框一条诊断。
///
/// 每个组以 `Qt::Unchecked` 写出，因此其中的图层在画布上不显示；组内条目的
/// `checked` 仍按源可见性保留，便于用户手动启用。图层条目只保留名称、勾选和
/// 层级，`source` 留空、`providerKey` 按图层类别写 `ogr` 或 `gdal`，不构造
/// 数据源 URI，也不生成对应的 `maplayer`。
///
/// 诊断格式为 `frame-not-selected: <位置>（序号 n）「框名」未选中；...`，每框
/// 一条，按源顺序排列。
pub fn unselected_frame_groups_xml(
    map: &Map,
    selected: usize,
) -> Result<(String, Vec<String>), String> {
    if selected >= map.frames.len() {
        return Err(format!(
            "主数据框序号 {selected} 越界；合法范围为 0..{}",
            map.frames.len()
        ));
    }
    let mut xml = String::new();
    let mut diagnostics = Vec::new();
    for (index, frame) in map.frames.iter().enumerate() {
        if index == selected {
            continue;
        }
        let name = escape(&frame.name)?;
        write!(
            xml,
            "<layer-tree-group name=\"{name}\" checked=\"Qt::Unchecked\" expanded=\"0\">"
        )
        .unwrap();
        xml.push_str(&nodes(&frame.children, &format!("frame_{index}_"), 0)?);
        xml.push_str("</layer-tree-group>");
        diagnostics.push(format!(
            "{FRAME_NOT_SELECTED}: frame_{index}（序号 {index}）「{}」未选中；该框图层仅保留层级，不构造数据源 URI",
            preview(&frame.name)
        ));
    }
    Ok((xml, diagnostics))
}

/// 递归生成图层树条目；形状与单框输出的 `nodes()` 一致，但只写占位信息。
fn nodes(items: &[LayerNode], parent: &str, depth: usize) -> Result<String, String> {
    if depth > MAX_DEPTH {
        return Err("图层树嵌套超过 128 层".to_string());
    }
    let mut tree = String::new();
    for (index, node) in items.iter().enumerate() {
        let id = format!("{parent}{index}");
        match node {
            LayerNode::Group(group) => {
                write!(
                    tree,
                    "<layer-tree-group name=\"{}\" checked=\"{}\" expanded=\"1\">",
                    escape(&group.name)?,
                    checked(group.visible)
                )
                .unwrap();
                tree.push_str(&nodes(&group.children, &format!("{id}_"), depth + 1)?);
                tree.push_str("</layer-tree-group>");
            }
            LayerNode::Layer(layer) => {
                let provider = match layer.kind {
                    LayerKind::Vector => "ogr",
                    LayerKind::Raster => "gdal",
                };
                write!(
                    tree,
                    "<layer-tree-layer id=\"{id}\" name=\"{}\" checked=\"{}\" expanded=\"1\" providerKey=\"{provider}\" source=\"\"/>",
                    escape(&layer.name)?,
                    checked(layer.visible)
                )
                .unwrap();
            }
        }
    }
    Ok(tree)
}

/// 比较两个数据框的坐标系定义；忽略大小写与首尾空白。
///
/// 任一侧没有 CRS 时无法确认一致，按不同处理。
pub fn frame_crs_differs(selected: &DataFrame, other: &DataFrame) -> bool {
    match (&selected.crs, &other.crs) {
        (Some(a), Some(b)) => !a
            .definition
            .trim()
            .eq_ignore_ascii_case(b.definition.trim()),
        _ => true,
    }
}

fn checked(visible: bool) -> &'static str {
    if visible {
        "Qt::Checked"
    } else {
        "Qt::Unchecked"
    }
}

/// 转义 XML 属性与文本；拒绝 XML 1.0 不允许的控制字符。
fn escape(value: &str) -> Result<String, String> {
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
            c if ('\u{20}'..='\u{d7ff}').contains(&c)
                || ('\u{e000}'..='\u{fffd}').contains(&c)
                || c >= '\u{10000}' =>
            {
                result.push(c)
            }
            _ => return Err(format!("字符串含 XML 1.0 不允许的字符 U+{:04X}", c as u32)),
        }
    }
    Ok(result)
}

/// 错误消息用的框名预览：转义控制字符并截断，避免破坏单行消息。
fn preview(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars().take(NAME_PREVIEW_CHARS) {
        match c {
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {
                write!(out, "\\u{{{:x}}}", c as u32).unwrap();
            }
            c => out.push(c),
        }
    }
    if name.chars().count() > NAME_PREVIEW_CHARS {
        out.push_str("...");
    }
    out
}
