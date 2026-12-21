//! 把 `/PageLayout` 已解析的地图框与文本元素投影为中间模型的 [`Layout`]。
//!
//! 只搬运已确认字段：
//!
//! - **地图框**：`IMap` 槽回引 `/Maps` 根 Map 时按调用方的键 → 序号映射得到
//!   `map_frame_index`，范围与坐标系取自对应数据框；内嵌 Map 时取内嵌体的
//!   显示范围与空间参考，`map_frame_index` 为 `None`。位置与大小取
//!   `BaseFrameElement` 几何槽的轴对齐包围盒（样本为 5 点闭合多边形，与
//!   矩形元素同形）；几何槽为空、回引或体未解析时不构造元素。
//! - **文本**：文本、名称取自 `TextElement` 体；字体经
//!   [`super::style_projection::font_from_std`]，颜色经
//!   [`super::style_projection::project_color`] 取 TextSymbol 的第一个
//!   IColor 槽。几何为点时 `width`/`height` 为 0，表示锚点而非包围盒。
//!
//! 页面坐标的单位与原点：样本页面扩展 `size = [29.7, 21.0]`、纸张编号 7
//! （A4）、方向 2，元素几何与页面尺寸同一数值尺度，按厘米解释；元素坐标
//! 的 Y 轴方向未由 10.1 原生取证确认（ArcObjects 页面坐标为左下原点、Y
//! 向上），写出层按该约定换算并在诊断中说明。

use super::style_projection::{font_from_std, project_color};
use crate::maps::group_element::{GroupChild10_1, GroupElement10_1};
use crate::maps::map_frame::{FrameGeometrySlot10_1, MapFrame10_1};
use crate::maps::page_layout_prefix::PageLayoutElements10_1;
use crate::model::{
    CoordinateSystem, Extent, Layout, LayoutItem, MapFrameItem, PageSize, PageUnit, TextItem,
};
use crate::objects::element_body::{
    ElementBody10_1, FontSlot10_1, GeometrySlot10_1, TextElementBody10_1,
};
use crate::objects::geometry::{GeometryBody10_1, PointBody10_1, ShapeRecord10_1};
use crate::storage::object_refs::ObjectEntry10_1;
use std::collections::HashMap;

/// 布局投影的说明；不改变已投影字段的语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutNote {
    /// 源元素在 `/PageLayout` 中的键；页面扩展等非元素来源为 `None`。
    pub key: Option<u32>,
    pub reason: String,
}

/// 布局投影所需的数据框查询：按序号取显示范围与坐标系。
pub(crate) trait FrameLookup {
    fn extent(&mut self, index: usize) -> Option<Extent>;
    fn crs(&mut self, index: usize) -> Option<CoordinateSystem>;
}

/// 页面元素的已投影位置与大小（源页面单位）。
#[derive(Debug, Clone, Copy, PartialEq)]
struct Placement {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// 把已解析的布局元素集合投影为模型。
///
/// `map_index_by_key` 是 `/Maps` 根循环的 Map 键 → 数据框序号。
pub(crate) fn project_layout(
    layout: &PageLayoutElements10_1,
    map_index_by_key: &HashMap<u32, usize>,
    frame_count: usize,
    frames: &mut impl FrameLookup,
    map_coordinates: &mut super::crs::MapCoordinates,
    notes: &mut Vec<LayoutNote>,
) -> Layout {
    let mut context = Context {
        map_index_by_key,
        frame_count,
        frames,
        map_coordinates,
    };
    let mut items = Vec::new();
    for frame in &layout.map_frames {
        context.map_frame(frame, &mut items, notes);
    }
    for group in &layout.groups {
        context.group(group, &mut items, notes);
    }
    for (key, text) in &layout.text_elements {
        project_text(Some(*key), text, &mut items, notes);
    }
    for (key, paragraph) in &layout.paragraphs {
        if let Some(text) = &paragraph.text_element {
            project_text(Some(*key), text, &mut items, notes);
        }
    }
    Layout {
        name: None,
        page: project_page(layout, notes),
        items,
    }
}

fn project_page(layout: &PageLayoutElements10_1, notes: &mut Vec<LayoutNote>) -> Option<PageSize> {
    let Some(page) = layout
        .tail
        .as_ref()
        .and_then(|tail| tail.page.body.as_ref())
    else {
        notes.push(LayoutNote {
            key: None,
            reason: "页面扩展未读到，页面尺寸保留为 None".to_owned(),
        });
        return None;
    };
    let [width, height] = page.size;
    if ![width, height].iter().all(|v| v.is_finite() && *v > 0.0) {
        notes.push(LayoutNote {
            key: None,
            reason: format!("页面尺寸 {width} × {height} 不是有限正数，页面尺寸保留为 None"),
        });
        return None;
    }
    Some(PageSize {
        width,
        height,
        unit: PageUnit::Centimeters,
    })
}

struct Context<'a, F: FrameLookup> {
    map_index_by_key: &'a HashMap<u32, usize>,
    frame_count: usize,
    frames: &'a mut F,
    map_coordinates: &'a mut super::crs::MapCoordinates,
}

impl<F: FrameLookup> Context<'_, F> {
    fn map_frame(
        &mut self,
        frame: &MapFrame10_1,
        items: &mut Vec<LayoutItem>,
        notes: &mut Vec<LayoutNote>,
    ) {
        let key = frame.prefix.frame_key;
        let Some(placement) = placement(&frame.base.geometry) else {
            notes.push(LayoutNote {
                key: Some(key),
                reason: format!(
                    "地图框几何槽不可用（{}），未投影",
                    describe_geometry(&frame.base.geometry)
                ),
            });
            return;
        };
        let (index, extent, crs) = match &frame.prefix.map {
            ObjectEntry10_1::BackReference { key, .. } => {
                match self.map_index_by_key.get(key).copied() {
                    Some(index) if index < self.frame_count => (
                        Some(index),
                        self.frames.extent(index),
                        self.frames.crs(index),
                    ),
                    _ => {
                        notes.push(LayoutNote {
                            key: Some(frame.prefix.frame_key),
                            reason: format!(
                                "地图框 IMap 槽回引键 {key} 不在 /Maps 根循环中，未投影"
                            ),
                        });
                        return;
                    }
                }
            }
            ObjectEntry10_1::Null => {
                notes.push(LayoutNote {
                    key: Some(key),
                    reason: "地图框 IMap 槽为空，未投影".to_owned(),
                });
                return;
            }
            ObjectEntry10_1::NewObject { .. } => match frame.embedded_map.as_deref() {
                Some((prefix, suffix)) => {
                    let crs = super::resolve_map_crs(prefix, self.map_coordinates);
                    let extent = suffix.extent.map(|wks| Extent {
                        xmin: wks.xmin,
                        ymin: wks.ymin,
                        xmax: wks.xmax,
                        ymax: wks.ymax,
                    });
                    (None, extent, crs)
                }
                None => {
                    notes.push(LayoutNote {
                        key: Some(key),
                        reason: "地图框内嵌 Map 体未解析，未投影".to_owned(),
                    });
                    return;
                }
            },
        };
        items.push(LayoutItem::MapFrame(MapFrameItem {
            name: frame.base.properties.name.clone(),
            map_frame_index: index,
            x: placement.x,
            y: placement.y,
            width: placement.width,
            height: placement.height,
            extent,
            crs,
        }));
    }

    fn group(
        &mut self,
        group: &GroupElement10_1,
        items: &mut Vec<LayoutItem>,
        notes: &mut Vec<LayoutNote>,
    ) {
        for child in &group.children {
            match child {
                GroupChild10_1::MapFrame(frame) => self.map_frame(frame, items, notes),
                GroupChild10_1::Group(nested) => self.group(nested, items, notes),
                GroupChild10_1::Element(key, body) => match body.as_ref() {
                    ElementBody10_1::TextElement(text)
                    | ElementBody10_1::PmfTitleTextElement(text) => {
                        project_text(Some(*key), text, items, notes)
                    }
                    ElementBody10_1::ParagraphTextElement(paragraph) => {
                        if let Some(text) = &paragraph.text_element {
                            project_text(Some(*key), text, items, notes);
                        }
                    }
                    _ => {}
                },
                GroupChild10_1::Indirect(_)
                | GroupChild10_1::Rectangle(_)
                | GroupChild10_1::CircleOrEllipse(..)
                | GroupChild10_1::SurroundFrame(_) => {}
            }
        }
    }
}

fn project_text(
    key: Option<u32>,
    text: &TextElementBody10_1,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let Some(placement) = text_geometry(&text.geometry) else {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "文本几何槽不可用（{}），未投影",
                describe_text_geometry(&text.geometry)
            ),
        });
        return;
    };
    let mut style_notes = Vec::new();
    let (font, color) = match text.symbol.as_ref() {
        Some(symbol) => (
            match &symbol.font {
                FontSlot10_1::StdFont(font) => Some(font_from_std(font)),
                FontSlot10_1::Null => {
                    style_notes.push("TextSymbol 字体槽为空，字体未投影".to_owned());
                    None
                }
                FontSlot10_1::BackReference { key, .. } => {
                    style_notes.push(format!(
                        "TextSymbol 字体槽为回引（键 {key}），体不在本槽，字体未投影"
                    ));
                    None
                }
            },
            project_color(&symbol.color1, &mut style_notes),
        ),
        None => {
            style_notes.push("TextSymbol 槽没有已解析的符号体，字体与颜色未投影".to_owned());
            (None, None)
        }
    };
    let name = text
        .properties
        .as_ref()
        .map(|properties| properties.name.clone())
        .unwrap_or_default();
    if font.as_ref().is_some_and(|font| font.name.is_none()) {
        style_notes.push("字体名不是合法 UTF-8（样本为 GBK 字节），fontFamily 未写出".to_owned());
    }
    for reason in style_notes {
        notes.push(LayoutNote { key, reason });
    }
    items.push(LayoutItem::Text(TextItem {
        name,
        text: text.text.clone(),
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        font,
        color,
    }));
}

/// 页面元素几何槽的轴对齐包围盒；点几何退化为宽高 0 的位置。
fn placement(geometry: &FrameGeometrySlot10_1) -> Option<Placement> {
    match geometry.body.as_deref()? {
        GeometryBody10_1::Envelope(body) => {
            let [xmin, ymin, xmax, ymax] = body.coords;
            from_bounds(xmin, ymin, xmax, ymax)
        }
        GeometryBody10_1::Polygon(body) => shape_placement(&body.record),
        GeometryBody10_1::Polyline(body) => shape_placement(&body.record),
        GeometryBody10_1::Point(body) => point_xy(body).map(|(x, y)| Placement {
            x,
            y,
            width: 0.0,
            height: 0.0,
        }),
        GeometryBody10_1::Multipoint(_)
        | GeometryBody10_1::GeometryBag(_)
        | GeometryBody10_1::MultiPatch(_) => None,
    }
}

/// 共享 shape 记录的包围盒：优先取点集极值，空记录才退回记录包络。
fn shape_placement(record: &ShapeRecord10_1) -> Option<Placement> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in &record.points {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    if min_x.is_finite() && min_y.is_finite() && max_x.is_finite() && max_y.is_finite() {
        from_bounds(min_x, min_y, max_x, max_y)
    } else {
        let [xmin, ymin, xmax, ymax] = record.envelope;
        from_bounds(xmin, ymin, xmax, ymax)
    }
}

fn from_bounds(xmin: f64, ymin: f64, xmax: f64, ymax: f64) -> Option<Placement> {
    if ![xmin, ymin, xmax, ymax].iter().all(|v| v.is_finite()) {
        return None;
    }
    let (xmin, xmax) = if xmin <= xmax {
        (xmin, xmax)
    } else {
        (xmax, xmin)
    };
    let (ymin, ymax) = if ymin <= ymax {
        (ymin, ymax)
    } else {
        (ymax, ymin)
    };
    Some(Placement {
        x: xmin,
        y: ymin,
        width: xmax - xmin,
        height: ymax - ymin,
    })
}

fn point_xy(body: &PointBody10_1) -> Option<(f64, f64)> {
    Some((body.record.x?, body.record.y?)).filter(|(x, y)| x.is_finite() && y.is_finite())
}

/// 文本元素几何槽的位置；点为锚点（宽高 0），线与面取包围盒。
fn text_geometry(geometry: &GeometrySlot10_1) -> Option<Placement> {
    match geometry {
        GeometrySlot10_1::Point(body) => point_xy(body).map(|(x, y)| Placement {
            x,
            y,
            width: 0.0,
            height: 0.0,
        }),
        GeometrySlot10_1::Polyline(body) => shape_placement(&body.record),
        GeometrySlot10_1::Polygon(body) => shape_placement(&body.record),
        GeometrySlot10_1::Other(body) => match body.as_ref() {
            GeometryBody10_1::Envelope(body) => {
                let [xmin, ymin, xmax, ymax] = body.coords;
                from_bounds(xmin, ymin, xmax, ymax)
            }
            GeometryBody10_1::Point(body) => point_xy(body).map(|(x, y)| Placement {
                x,
                y,
                width: 0.0,
                height: 0.0,
            }),
            _ => None,
        },
        GeometrySlot10_1::Multipoint(_)
        | GeometrySlot10_1::Null
        | GeometrySlot10_1::BackReference { .. } => None,
    }
}

fn describe_geometry(geometry: &FrameGeometrySlot10_1) -> &'static str {
    match (&geometry.entry, geometry.body.as_deref()) {
        (ObjectEntry10_1::Null, _) => "空标记",
        (ObjectEntry10_1::BackReference { .. }, _) => "回引",
        (_, Some(GeometryBody10_1::Envelope(_))) => "Envelope",
        (_, Some(GeometryBody10_1::Polygon(_))) => "Polygon",
        (_, Some(GeometryBody10_1::Polyline(_))) => "Polyline",
        (_, Some(GeometryBody10_1::Point(_))) => "Point",
        (_, Some(GeometryBody10_1::Multipoint(_))) => "Multipoint",
        (_, Some(GeometryBody10_1::GeometryBag(_))) => "GeometryBag",
        (_, Some(GeometryBody10_1::MultiPatch(_))) => "MultiPatch",
        (_, None) => "体未解析",
    }
}

fn describe_text_geometry(geometry: &GeometrySlot10_1) -> &'static str {
    match geometry {
        GeometrySlot10_1::Null => "空标记",
        GeometrySlot10_1::BackReference { .. } => "回引",
        GeometrySlot10_1::Point(_) => "Point 无坐标",
        GeometrySlot10_1::Polyline(_) => "Polyline 无有限坐标",
        GeometrySlot10_1::Polygon(_) => "Polygon 无有限坐标",
        GeometrySlot10_1::Multipoint(_) => "Multipoint 未支持",
        GeometrySlot10_1::Other(_) => "其他几何类未支持",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_bounds_orders_axes_and_rejects_non_finite() {
        let placement = from_bounds(3.0, 4.0, 1.0, 2.0).unwrap();
        assert_eq!(placement.x, 1.0);
        assert_eq!(placement.y, 2.0);
        assert_eq!(placement.width, 2.0);
        assert_eq!(placement.height, 2.0);
        assert!(from_bounds(f64::NAN, 0.0, 1.0, 1.0).is_none());
    }
}
