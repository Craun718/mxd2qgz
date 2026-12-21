//! 多数据框的 QGIS 输出辅助。
//!
//! QGIS 工程只有一个图层树和一个画布，多个数据框没有直接对应物。本模块让
//! 调用方明确选择一个主数据框；其余框的图层同样经 `output::qgis` 生成为真实
//! `maplayer`（含数据源 URI、样式与诊断），只是整体放进未勾选的图层树组，
//! 避免静默丢弃。布局中的地图项可按 [`FrameLayerRef`] 绑定到该框的图层。

use crate::model::{DataFrame, LayerNode, Map};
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

/// 错误消息中框名的最大字符数。
const NAME_PREVIEW_CHARS: usize = 60;

/// 布局地图项绑定某数据框图层时引用的单个图层。
///
/// QGIS 4.4 读回 `<LayerSet>` 时用 `<Layer>` 文本中的图层 id 定位工程图层
/// （id 短于 10 字符会被 QGIS 替换，改按 `provider` + `source` 匹配，同源图层
/// 无法区分）；`name`/`provider`/`source` 属性按 QGIS 自身写出的形态保留。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameLayerRef {
    pub id: String,
    pub name: String,
    pub provider: &'static str,
    pub source: String,
}

/// 数据框图层在工程中的 id 前缀；与 `output::qgis::Builder::nodes` 一致。
pub fn frame_layer_prefix(index: usize) -> String {
    format!("mxd2qgz_frame_{index}")
}

/// 按图层树写出规则收集数据框全部叶图层的 id：前缀为
/// `mxd2qgz_frame_{index}`，组与叶子都追加在父 id 下的序号。顺序与
/// `Builder::nodes` 的深度优先遍历一致（首项绘制在最上层）。
///
/// 这里只按模型计算，不构造数据源；未选框中无法构造数据源的叶图层会以占位
/// 条目保留而没有 `maplayer`，布局绑定应以 `to_qgs` 实际记录的
/// [`FrameLayerRef`] 为准。
pub fn frame_layer_ids(frame: &DataFrame, index: usize) -> Vec<String> {
    fn collect(nodes: &[LayerNode], parent: &str, out: &mut Vec<String>) {
        for (index, node) in nodes.iter().enumerate() {
            let id = format!("{parent}_{index}");
            match node {
                LayerNode::Group(group) => collect(&group.children, &id, out),
                LayerNode::Layer(_) => out.push(id),
            }
        }
    }
    let mut out = Vec::new();
    collect(&frame.children, &frame_layer_prefix(index), &mut out);
    out
}

/// 把未选框的真实图层树包进未勾选组，并生成该框的 `frame-not-selected` 诊断。
///
/// `degraded` 是该框中无法构造数据源、只保留占位条目的叶图层数。诊断保留框名
/// 与序号，并说明该框图层已作为真实图层写出，勾选组即可在主画布显示。
pub fn unselected_frame_group_xml(
    frame: &DataFrame,
    index: usize,
    tree: &str,
    degraded: usize,
) -> Result<(String, String), String> {
    let name = escape(&frame.name)?;
    let mut xml = String::new();
    write!(
        xml,
        "<layer-tree-group name=\"{name}\" checked=\"Qt::Unchecked\" expanded=\"0\">{tree}</layer-tree-group>"
    )
    .unwrap();
    let mut diagnostic = format!(
        "{FRAME_NOT_SELECTED}: frame_{index}（序号 {index}）「{}」未选中；\
         该框图层已作为真实图层写出，位于未勾选组；在 QGIS 中勾选该组即可显示",
        preview(&frame.name)
    );
    if degraded != 0 {
        write!(
            diagnostic,
            "；其中 {degraded} 个图层无法构造数据源，仅保留占位条目"
        )
        .unwrap();
    }
    Ok((xml, diagnostic))
}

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
