//! 组元素的布局投影：遍历 `GroupElement10_1` 的子元素，并说明回引子元素。
//!
//! 10.1 原生（GraphicElements.dll 10.1.0.3035）`GroupElement::Draw`
//! （`0x75035560`）画完背景后逐个子元素调用 `IElement::Draw`，传入同一个
//! display，不读取组的持久化几何槽，也不对子元素施加变换。版本 ≥3 写入
//! 的 IGeometry 槽（持久化对象 `+0x118`）是由子元素几何合并出的缓存：
//! 几何为空或 display 变更时由 `FUN_75037090` 重建，只服务
//! `get_Geometry`、命中测试与选择。因此投影直接使用每个子元素自身的
//! 几何，组本身不进入模型。证据见
//! `docs/mxd-layout-surrounds-20261226.md`「八、组元素的几何槽与回引子元素」。
//!
//! `GroupChild10_1::Indirect` 是回引条目：原生 `Load`（`0x75035ef0`）对
//! 每个子元素执行 `LoadObject(IID_IElement)`，SystemCore `0x7ffd0063` 对
//! 已登记的键直接查询该实例的接口，得到的是此前已读入的同一元素，几何
//! 与原元素相同，再投影一次会生成重复项。所以只有回引目标不是本布局
//! 已逐个投影过的元素时才输出说明；空槽忽略。
//!
//! 没有 QGIS 布局对应项的元素体（MultiPatchElement、Text3DElement、
//! InkGraphic）在根级 `other_elements` 与组内 `Element` 子元素两处用
//! 同一说明逐个报告；段落文本缺 TextElement 体时同样说明。

use super::layout_projection::{
    Context, FrameLookup, LayoutNote, project_circle_or_ellipse, project_picture, project_shape,
    project_text,
};
use crate::maps::group_element::{GroupChild10_1, GroupElement10_1};
use crate::maps::page_layout_prefix::PageLayoutElements10_1;
use crate::model::{LayoutItem, ShapeKind};
use crate::objects::element_body::ElementBody10_1;
use crate::storage::class_id_hex;
use crate::storage::object_refs::ObjectEntry10_1;
use std::collections::{HashMap, HashSet};

/// 记录 MapFrame 对象键与其 IMap 槽回引的 Map 键（含嵌套组）。
pub(super) fn remember_group_frame_keys(group: &GroupElement10_1, keys: &mut HashMap<u32, u32>) {
    for child in &group.children {
        match child {
            GroupChild10_1::MapFrame(frame) => {
                super::layout_projection::remember_frame_key(frame, keys)
            }
            GroupChild10_1::Group(nested) => remember_group_frame_keys(nested, keys),
            _ => {}
        }
    }
}

/// 本布局逐个投影过的元素键：根级各列表与组内（递归）的元素自身键。
///
/// 投影失败但已输出说明的元素也计入，其回引不再重复说明；装饰框内嵌的
/// MapFrame 与只剩 `BaseFrameElement` 的根级元素不进入模型，不计入。
pub(super) fn projected_element_keys(layout: &PageLayoutElements10_1) -> HashSet<u32> {
    let mut keys = HashSet::new();
    for frame in &layout.map_frames {
        keys.insert(frame.prefix.frame_key);
    }
    for frame in &layout.surround_frames {
        keys.insert(frame.key);
    }
    for rectangle in &layout.rectangles {
        keys.insert(rectangle.key);
    }
    for (_, shape) in &layout.circles_and_ellipses {
        keys.insert(shape.key);
    }
    for key in layout
        .paragraphs
        .iter()
        .map(|(key, _)| *key)
        .chain(layout.text_elements.iter().map(|(key, _)| *key))
        .chain(layout.pictures.iter().map(|(key, _)| *key))
    {
        keys.insert(key);
    }
    for group in &layout.groups {
        keys.insert(group.key);
        remember_child_keys(group, &mut keys);
    }
    // 已投影或已输出说明的根级元素体计入，其回引不再重复说明。
    for (key, body) in &layout.other_elements {
        if unprojected_body_reason(body).is_some()
            || matches!(
                body,
                ElementBody10_1::MarkerElement(_)
                    | ElementBody10_1::LineElement(_)
                    | ElementBody10_1::PolygonElement(_)
            )
        {
            keys.insert(*key);
        }
    }
    keys
}

fn remember_child_keys(group: &GroupElement10_1, keys: &mut HashSet<u32>) {
    for child in &group.children {
        match child {
            GroupChild10_1::Group(nested) => {
                keys.insert(nested.key);
                remember_child_keys(nested, keys);
            }
            GroupChild10_1::Rectangle(rectangle) => {
                keys.insert(rectangle.key);
            }
            GroupChild10_1::CircleOrEllipse(_, shape) => {
                keys.insert(shape.key);
            }
            GroupChild10_1::MapFrame(frame) => {
                keys.insert(frame.prefix.frame_key);
            }
            GroupChild10_1::SurroundFrame(frame) => {
                keys.insert(frame.key);
            }
            GroupChild10_1::Element(key, _) => {
                keys.insert(*key);
            }
            GroupChild10_1::Indirect(_) => {}
        }
    }
}

/// 投影全部组元素；组本身不进入模型，子元素使用自身几何。
pub(super) fn project_groups<F: FrameLookup>(
    context: &mut Context<'_, F>,
    groups: &[GroupElement10_1],
    frame_key_to_map_key: &HashMap<u32, u32>,
    projected_keys: &HashSet<u32>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    for group in groups {
        context.group(group, frame_key_to_map_key, projected_keys, items, notes);
    }
}

/// 根级元素槽中的回引条目：与组内 `Indirect` 同一判定，说明挂在布局上。
pub(super) fn note_root_indirect(
    indirect: &[(u32, usize, ObjectEntry10_1)],
    projected_keys: &HashSet<u32>,
    notes: &mut Vec<LayoutNote>,
) {
    for (index, _, entry) in indirect {
        let what = format!("/PageLayout 元素 {index} 槽");
        if let Some(reason) = indirect_reason(entry, projected_keys, &what) {
            notes.push(LayoutNote { key: None, reason });
        }
    }
}

/// 回引条目指向本布局已投影的元素或为空槽时返回 `None`，否则返回说明；
/// `what` 是槽的名称，直接拼在说明开头。
fn indirect_reason(
    entry: &ObjectEntry10_1,
    projected_keys: &HashSet<u32>,
    what: &str,
) -> Option<String> {
    match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            if projected_keys.contains(key) {
                None
            } else {
                Some(format!(
                    "{what}回引键 {key}（类 {}）不是本布局已投影的元素，\
                     未投影",
                    class_id_hex(class_id)
                ))
            }
        }
        ObjectEntry10_1::NewObject { key, .. } => {
            Some(format!("{what}是新对象键 {key}，体未读取，未投影"))
        }
    }
}

/// 没有 QGIS 布局对应项的元素体说明；有映射路径或等待映射的体返回 `None`。
///
/// 三类都是 10.1 `GraphicElements.dll` 的三维图形容器或墨迹元素，类标识
/// 与 Load/Save 地址见 `docs/arcmap-10.1-dep-tail.md`。
pub(super) fn unprojected_body_reason(body: &ElementBody10_1) -> Option<&'static str> {
    match body {
        ElementBody10_1::MultiPatchElement(_) => {
            Some("MultiPatchElement 是三维图形容器的元素，QGIS 布局没有对应项")
        }
        ElementBody10_1::Text3dElement(_) => {
            Some("Text3DElement 是三维图形容器的文字元素，QGIS 布局没有对应项")
        }
        ElementBody10_1::InkGraphic(_) => Some("InkGraphic 是墨迹元素，QGIS 布局没有对应项"),
        _ => None,
    }
}

fn push_note(key: u32, reason: &str, notes: &mut Vec<LayoutNote>) {
    notes.push(LayoutNote {
        key: Some(key),
        reason: reason.to_owned(),
    });
}

/// 根级已解析但没有 QGIS 对应项的元素体：说明挂在元素自身的键上。
pub(super) fn note_root_unprojected(
    elements: &[(u32, ElementBody10_1)],
    notes: &mut Vec<LayoutNote>,
) {
    for (key, body) in elements {
        if let Some(reason) = unprojected_body_reason(body) {
            push_note(*key, reason, notes);
        }
    }
}

/// 段落文本缺 TextElement 体：读取器拒绝带停止原因的体，读取成功时不会
/// 出现，这里只是不让防御分支静默。
pub(super) fn note_paragraph_without_text(key: u32, notes: &mut Vec<LayoutNote>) {
    push_note(
        key,
        "ParagraphTextElement 缺少 TextElement 体，没有可投影的文本",
        notes,
    );
}

impl<F: FrameLookup> Context<'_, F> {
    /// 遍历组的子元素；组本身不进入模型，子元素使用自身几何。
    fn group(
        &mut self,
        group: &GroupElement10_1,
        frame_key_to_map_key: &HashMap<u32, u32>,
        projected_keys: &HashSet<u32>,
        items: &mut Vec<LayoutItem>,
        notes: &mut Vec<LayoutNote>,
    ) {
        for child in &group.children {
            match child {
                GroupChild10_1::MapFrame(frame) => self.map_frame(frame, items, notes),
                GroupChild10_1::Group(nested) => {
                    self.group(nested, frame_key_to_map_key, projected_keys, items, notes)
                }
                GroupChild10_1::Element(key, body) => match body.as_ref() {
                    ElementBody10_1::TextElement(text)
                    | ElementBody10_1::PmfTitleTextElement(text) => project_text(
                        Some(*key),
                        text,
                        self.frame_count,
                        self.frames,
                        self.code_page,
                        items,
                        notes,
                    ),
                    ElementBody10_1::ParagraphTextElement(paragraph) => {
                        match &paragraph.text_element {
                            Some(text) => project_text(
                                Some(*key),
                                text,
                                self.frame_count,
                                self.frames,
                                self.code_page,
                                items,
                                notes,
                            ),
                            None => note_paragraph_without_text(*key, notes),
                        }
                    }
                    ElementBody10_1::PictureElement(picture) => {
                        project_picture(Some(*key), picture, items, notes)
                    }
                    ElementBody10_1::MarkerElement(marker) => {
                        super::layout_graphics::project_marker(Some(*key), marker, items, notes)
                    }
                    ElementBody10_1::LineElement(line) => {
                        super::layout_graphics::project_line(Some(*key), line, items, notes)
                    }
                    ElementBody10_1::PolygonElement(polygon) => {
                        super::layout_graphics::project_polygon(Some(*key), polygon, items, notes)
                    }
                    // 没有 QGIS 对应项的体挂在子元素自身的键上说明。
                    body => {
                        if let Some(reason) = unprojected_body_reason(body) {
                            push_note(*key, reason, notes);
                        }
                    }
                },
                GroupChild10_1::Rectangle(rectangle) => {
                    project_shape(rectangle, ShapeKind::Rectangle, items, notes);
                }
                GroupChild10_1::CircleOrEllipse(class_id, shape) => {
                    project_circle_or_ellipse(class_id, shape, items, notes);
                }
                GroupChild10_1::SurroundFrame(frame) => {
                    self.surround_frame(frame, frame_key_to_map_key, items, notes);
                }
                GroupChild10_1::Indirect(entry) => {
                    // 回引与原元素是同一实例；原元素已投影时不再重复说明。
                    if let Some(reason) = indirect_reason(entry, projected_keys, "组子元素槽")
                    {
                        notes.push(LayoutNote {
                            key: Some(group.key),
                            reason,
                        });
                    }
                }
            }
        }
    }
}
