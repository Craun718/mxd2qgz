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
//! - **图例 / 比例尺 / 指北针**：按 `MapSurroundFrame` 的 IMapSurround 槽
//!   体分派（Legend、四个填充比例尺子类、MarkerNorthArrow）；名称取
//!   `BaseFrameElement` 的元素名称，为空时回退到装饰物共同前缀的名称。
//!   位置与大小优先取装饰框自己的 `bounds` 槽（版本 <2 为几何、≥2 为
//!   IEnvelope），不可用时回退到 `BaseFrameElement` 几何槽。关联数据框按
//!   装饰物共同前缀的 IMap 回引解析；该槽为空时依次尝试内嵌 MapFrame 与
//!   IMapFrame 回引所指向的 MapFrame 的 IMap 槽，三者都要求目标是 `/Maps`
//!   根循环中的 Map 键。MapTitle、ScaleText、ScaleLine 由
//!   [`super::layout_surrounds`] 按同一路径投影；组内装饰框
//!   （`GroupChild10_1::SurroundFrame`）与根级装饰框走同一分派。无子类的
//!   Scalebar 不进入模型，仅保留诊断。
//! - **图片**：几何取 `BaseFrameElement`（版本 ≥3）或旧 `RectShapeElement`
//!   （版本 ≤2）几何槽的包围盒；图像字节优先取内嵌 StdPicture 槽，其次
//!   取历史路径的内嵌位图块，魔数识别复用符号层的 `sniff_picture_format`。
//!   只有路径引用、EMF/WMF、未识别字节或无数据时保留诊断，不回显路径原文。
//! - **矩形**：几何取 `shape` 的轴对齐包围盒；`fill` 经
//!   [`super::style_projection::project_symbol`] 投影，符号维度不是填充时
//!   不写填充并诊断。
//!
//! 页面坐标的单位与原点：样本页面扩展 `size = [29.7, 21.0]`、纸张编号 7
//! （A4）、方向 2，元素几何与页面尺寸同一数值尺度，按厘米解释；元素坐标
//! 的 Y 轴方向未由 10.1 原生取证确认（ArcObjects 页面坐标为左下原点、Y
//! 向上），写出层按该约定换算并在诊断中说明。

use super::layout_surrounds::esri_units_name;
use super::style_projection::{font_from_std, project_color, project_symbol};
use crate::maps::group_element::{GroupChild10_1, GroupElement10_1};
use crate::maps::map_frame::{FrameGeometrySlot10_1, MapFrame10_1};
use crate::maps::map_object::MapSurroundElement10_1;
use crate::maps::map_surround::MapSurroundCommonPrefix10_1;
use crate::maps::page_layout_prefix::PageLayoutElements10_1;
use crate::maps::picture_element::{PictureElement10_1, PictureElementBase10_1};
use crate::maps::rectangle_element::{
    CIRCLE_ELEMENT_CLASS_ID, ELLIPSE_ELEMENT_CLASS_ID, RectShapeElement10_1,
};
use crate::maps::surround_frame::{MapSurroundFrame10_1, SurroundFrameBounds10_1};
use crate::model::{
    CoordinateSystem, Extent, Layout, LayoutItem, LegendItem, MapFrameItem, NorthArrowItem,
    PageSize, PageUnit, PictureImage, PictureItem, ScaleBarItem, ScaleBarStyle, ShapeItem,
    ShapeKind, Symbol, TextItem,
};
use crate::objects::element_body::{
    ElementBody10_1, FontSlot10_1, GeometrySlot10_1, TextElementBody10_1,
};
use crate::objects::envelope::Envelope10_1;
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
pub(super) struct Placement {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) width: f64,
    pub(super) height: f64,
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
    // MapFrame 对象键 → 其 IMap 槽回引的 Map 键，供装饰框的 IMapFrame 回引
    // 解析到数据框。
    let mut frame_key_to_map_key = HashMap::new();
    for frame in &layout.map_frames {
        remember_frame_key(frame, &mut frame_key_to_map_key);
    }
    for group in &layout.groups {
        remember_group_frame_keys(group, &mut frame_key_to_map_key);
    }
    for frame in &layout.map_frames {
        context.map_frame(frame, &mut items, notes);
    }
    for group in &layout.groups {
        context.group(group, &frame_key_to_map_key, &mut items, notes);
    }
    for frame in &layout.surround_frames {
        context.surround_frame(frame, &frame_key_to_map_key, &mut items, notes);
    }
    for (key, text) in &layout.text_elements {
        project_text(Some(*key), text, &mut items, notes);
    }
    for (key, paragraph) in &layout.paragraphs {
        if let Some(text) = &paragraph.text_element {
            project_text(Some(*key), text, &mut items, notes);
        }
    }
    for (key, picture) in &layout.pictures {
        project_picture(Some(*key), picture, &mut items, notes);
    }
    for rectangle in &layout.rectangles {
        project_shape(rectangle, ShapeKind::Rectangle, &mut items, notes);
    }
    for (class_id, shape) in &layout.circles_and_ellipses {
        project_circle_or_ellipse(class_id, shape, &mut items, notes);
    }
    Layout {
        name: None,
        page: project_page(layout, notes),
        items,
    }
}

/// 记录 MapFrame 对象键与其 IMap 槽回引的 Map 键。
fn remember_frame_key(frame: &MapFrame10_1, keys: &mut HashMap<u32, u32>) {
    if let ObjectEntry10_1::BackReference { key: map_key, .. } = frame.prefix.map {
        keys.insert(frame.prefix.frame_key, map_key);
    }
}

fn remember_group_frame_keys(group: &GroupElement10_1, keys: &mut HashMap<u32, u32>) {
    for child in &group.children {
        match child {
            GroupChild10_1::MapFrame(frame) => remember_frame_key(frame, keys),
            GroupChild10_1::Group(nested) => remember_group_frame_keys(nested, keys),
            _ => {}
        }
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
    fn surround_frame(
        &mut self,
        frame: &MapSurroundFrame10_1,
        frame_key_to_map_key: &HashMap<u32, u32>,
        items: &mut Vec<LayoutItem>,
        notes: &mut Vec<LayoutNote>,
    ) {
        let key = frame.key;
        let Some(body) = frame.surround_body.as_ref() else {
            notes.push(LayoutNote {
                key: Some(key),
                reason: format!(
                    "IMapSurround 槽{}，装饰物体不可用，未投影",
                    describe_surround_slot(&frame.surround)
                ),
            });
            return;
        };
        let Some(placement) =
            surround_placement(&frame.bounds).or_else(|| placement(&frame.base.geometry))
        else {
            notes.push(LayoutNote {
                key: Some(key),
                reason: format!(
                    "装饰框几何不可用（bounds {}，BaseFrameElement {}），未投影",
                    describe_surround_bounds(&frame.bounds),
                    describe_geometry(&frame.base.geometry)
                ),
            });
            return;
        };
        let common = surround_common(body);
        let name = if frame.base.properties.name.is_empty() {
            common.name.clone()
        } else {
            frame.base.properties.name.clone()
        };
        let (index, unresolved) = resolve_surround_map(
            frame,
            common,
            frame_key_to_map_key,
            self.map_index_by_key,
            self.frame_count,
        );
        if let Some(reason) = unresolved {
            notes.push(LayoutNote {
                key: Some(key),
                reason,
            });
        }
        match body {
            MapSurroundElement10_1::Legend(legend) => {
                items.push(LayoutItem::Legend(LegendItem {
                    name,
                    x: placement.x,
                    y: placement.y,
                    width: placement.width,
                    height: placement.height,
                    map_frame_index: index,
                    title: Some(legend.title.clone()),
                }));
            }
            MapSurroundElement10_1::ScalebarSubclass(element) => {
                let body = &element.body;
                // base_shorts[0] 是 IScaleBar.Divisions（填充比例尺子类基类段
                // 的字段序已由 docs/arcmap-10.1-legend-family.md 确认）。
                let divisions = u32::from(body.base_shorts[0]);
                let units = esri_units_name(body.base_int32_a).map(str::to_owned);
                if units.is_none() {
                    notes.push(LayoutNote {
                        key: Some(key),
                        reason: format!(
                            "比例尺 IScaleBar.Units 值 {} 不在 10.1 esriUnits 枚举中，单位未投影",
                            body.base_int32_a
                        ),
                    });
                }
                items.push(LayoutItem::ScaleBar(ScaleBarItem {
                    name,
                    x: placement.x,
                    y: placement.y,
                    width: placement.width,
                    height: placement.height,
                    map_frame_index: index,
                    style: ScaleBarStyle::Bar,
                    divisions: Some(divisions),
                    units,
                    unit_label: Some(body.base_number_string.clone()),
                    division: body.division(),
                }));
            }
            MapSurroundElement10_1::MarkerNorthArrow(_) => {
                items.push(LayoutItem::NorthArrow(NorthArrowItem {
                    name,
                    x: placement.x,
                    y: placement.y,
                    width: placement.width,
                    height: placement.height,
                }));
            }
            MapSurroundElement10_1::MapTitle(title) => {
                super::layout_surrounds::project_map_title(title, name, placement, items);
            }
            MapSurroundElement10_1::ScaleText(text) => {
                super::layout_surrounds::project_scale_text(
                    key, text, name, placement, index, items, notes,
                );
            }
            MapSurroundElement10_1::ScaleLine(line) => {
                super::layout_surrounds::project_scale_line(
                    key, line, name, placement, index, items, notes,
                );
            }
            MapSurroundElement10_1::Scalebar(_) => {
                notes.push(LayoutNote {
                    key: Some(key),
                    reason: format!(
                        "{} 尚未映射到中间模型，不进入布局",
                        describe_surround_body(body)
                    ),
                });
            }
        }
    }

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
        frame_key_to_map_key: &HashMap<u32, u32>,
        items: &mut Vec<LayoutItem>,
        notes: &mut Vec<LayoutNote>,
    ) {
        for child in &group.children {
            match child {
                GroupChild10_1::MapFrame(frame) => self.map_frame(frame, items, notes),
                GroupChild10_1::Group(nested) => {
                    self.group(nested, frame_key_to_map_key, items, notes)
                }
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
                    ElementBody10_1::PictureElement(picture) => {
                        project_picture(Some(*key), picture, items, notes)
                    }
                    _ => {}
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
                GroupChild10_1::Indirect(_) => {}
            }
        }
    }
}

/// 装饰物体所属的 MapSurround 族共同前缀。
fn surround_common(body: &MapSurroundElement10_1) -> &MapSurroundCommonPrefix10_1 {
    match body {
        MapSurroundElement10_1::Legend(legend) => &legend.common,
        MapSurroundElement10_1::MapTitle(title) => &title.common,
        MapSurroundElement10_1::Scalebar(scalebar) => &scalebar.common,
        MapSurroundElement10_1::ScaleText(text) => &text.common,
        MapSurroundElement10_1::MarkerNorthArrow(arrow) => &arrow.common,
        MapSurroundElement10_1::ScalebarSubclass(element) => &element.body.common,
        MapSurroundElement10_1::ScaleLine(line) => &line.common,
    }
}

/// 装饰框关联的数据框：装饰物共同前缀的 IMap 回引 → 内嵌 MapFrame 的
/// IMap 槽 → IMapFrame 回引所指 MapFrame 的 IMap 槽。返回解析到的序号与
/// 首个「有引用但无法解析」的原因。
fn resolve_surround_map(
    frame: &MapSurroundFrame10_1,
    common: &MapSurroundCommonPrefix10_1,
    frame_key_to_map_key: &HashMap<u32, u32>,
    map_index_by_key: &HashMap<u32, usize>,
    frame_count: usize,
) -> (Option<usize>, Option<String>) {
    if let Some(entry) = common.map_entry.as_ref() {
        return match map_index_by_key.get(&entry.key).copied() {
            Some(index) if index < frame_count => (Some(index), None),
            _ => (
                None,
                Some(format!(
                    "装饰物 IMap 回引键 {} 不在 /Maps 根循环中，关联数据框保留为空",
                    entry.key
                )),
            ),
        };
    }
    let map_key = if let Some(inline) = frame.map_frame_body.as_deref() {
        match &inline.prefix.map {
            ObjectEntry10_1::BackReference { key, .. } => Some(*key),
            _ => None,
        }
    } else {
        match &frame.map_frame {
            ObjectEntry10_1::BackReference { key, .. } => frame_key_to_map_key.get(key).copied(),
            _ => None,
        }
    };
    match map_key {
        Some(map_key) => match map_index_by_key.get(&map_key).copied() {
            Some(index) if index < frame_count => (Some(index), None),
            _ => (
                None,
                Some(format!(
                    "装饰框 IMapFrame 回引解析到的 Map 键 {map_key} 不在 /Maps 根循环中，\
                     关联数据框保留为空"
                )),
            ),
        },
        None => (None, None),
    }
}

/// 装饰框自身 bounds 槽的轴对齐包围盒。
fn surround_placement(bounds: &SurroundFrameBounds10_1) -> Option<Placement> {
    match bounds {
        SurroundFrameBounds10_1::Geometry(geometry) => placement(geometry),
        SurroundFrameBounds10_1::Envelope { body, .. } => {
            body.as_deref().and_then(envelope_placement)
        }
    }
}

fn envelope_placement(envelope: &Envelope10_1) -> Option<Placement> {
    let [xmin, ymin, xmax, ymax] = envelope.coords;
    from_bounds(xmin, ymin, xmax, ymax)
}

fn describe_surround_slot(entry: &ObjectEntry10_1) -> &'static str {
    match entry {
        ObjectEntry10_1::Null => "为空",
        ObjectEntry10_1::BackReference { .. } => "为回引",
        ObjectEntry10_1::NewObject { .. } => "体未解析",
    }
}

fn describe_surround_bounds(bounds: &SurroundFrameBounds10_1) -> &'static str {
    match bounds {
        SurroundFrameBounds10_1::Geometry(geometry) => match geometry.body.as_deref() {
            Some(GeometryBody10_1::Envelope(_)) => "Envelope",
            Some(GeometryBody10_1::Polygon(_)) => "Polygon",
            Some(GeometryBody10_1::Polyline(_)) => "Polyline",
            Some(GeometryBody10_1::Point(_)) => "Point",
            Some(GeometryBody10_1::Multipoint(_)) => "Multipoint",
            Some(GeometryBody10_1::GeometryBag(_)) => "GeometryBag",
            Some(GeometryBody10_1::MultiPatch(_)) => "MultiPatch",
            None => "体未解析",
        },
        SurroundFrameBounds10_1::Envelope { body: None, .. } => "Envelope 体未解析",
        SurroundFrameBounds10_1::Envelope { body: Some(_), .. } => "Envelope",
    }
}

fn describe_surround_body(body: &MapSurroundElement10_1) -> &'static str {
    match body {
        MapSurroundElement10_1::Legend(_) => "Legend",
        MapSurroundElement10_1::MapTitle(_) => "MapTitle",
        MapSurroundElement10_1::Scalebar(_) => "Scalebar",
        MapSurroundElement10_1::ScaleText(_) => "ScaleText",
        MapSurroundElement10_1::MarkerNorthArrow(_) => "MarkerNorthArrow",
        MapSurroundElement10_1::ScalebarSubclass(element) => match element.kind {
            crate::maps::map_surround_family::ScalebarSubclassKind10_1::Hollow => "HollowScaleBar",
            crate::maps::map_surround_family::ScalebarSubclassKind10_1::SingleDivision => {
                "SingleDivisionScaleBar"
            }
            crate::maps::map_surround_family::ScalebarSubclassKind10_1::Alternating => {
                "AlternatingScaleBar"
            }
            crate::maps::map_surround_family::ScalebarSubclassKind10_1::DoubleAlternating => {
                "DoubleAlternatingScaleBar"
            }
        },
        MapSurroundElement10_1::ScaleLine(_) => "ScaleLine",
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

/// 图片元素的几何槽：版本 ≥3 为 `BaseFrameElement`，≤2 为旧
/// `RectShapeElement`；两者共用 [`placement`] 的包围盒逻辑。
fn picture_placement(base: &PictureElementBase10_1) -> Option<Placement> {
    match base {
        PictureElementBase10_1::Frame(frame) => placement(&frame.geometry),
        PictureElementBase10_1::Legacy { geometry, .. } => placement(&geometry.geometry),
    }
}

/// 图片元素到布局图片项：图像字节取内嵌 StdPicture 槽，按魔数识别为可落盘
/// 的位图；只有路径引用、EMF/WMF、未识别字节或无数据时只保留诊断。
fn project_picture(
    key: Option<u32>,
    picture: &PictureElement10_1,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let Some(placement) = picture_placement(&picture.base) else {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "图片几何槽不可用（{}），未投影",
                describe_picture_geometry(&picture.base)
            ),
        });
        return;
    };
    let name = match &picture.base {
        PictureElementBase10_1::Frame(frame) => frame.properties.name.clone(),
        PictureElementBase10_1::Legacy { properties, .. } => properties.name.clone(),
    };
    // 元素类（Jpg/Bmp/...）只说明 ArcMap 的元素类，实际编码以字节魔数
    // 为准；StdPicture 槽为空或体未解析时视为无内嵌数据。
    let bytes = picture
        .picture
        .as_ref()
        .and_then(|(_, body)| body.as_ref())
        .filter(|body| !body.image_data.is_empty())
        .map(|body| &body.image_data[..]);
    let Some(bytes) = bytes else {
        let reason = if picture.picture.is_none() {
            // 嵌入标志未置位：图片以外部文件引用（SavePictureInDocument 为
            // 假），路径只作为源字符串读取，不复制也不回显。
            "图片未内嵌在文档中（引用外部文件），未复制外部文件，未投影"
        } else {
            "图片内嵌 StdPicture 槽没有图像数据，未投影"
        };
        notes.push(LayoutNote {
            key,
            reason: format!("layout-picture-image-unavailable: {reason}"),
        });
        return;
    };
    let Some(format) = super::symbol_layers::sniff_picture_format(bytes) else {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "layout-picture-format-unsupported: 图片内嵌图像 {} 字节，魔数识别为 {}，\
                 QGIS 图片项不能按该格式写出，未投影",
                bytes.len(),
                super::symbol_layers::sniff_image_format(bytes)
            ),
        });
        return;
    };
    items.push(LayoutItem::Picture(PictureItem {
        name,
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        image: PictureImage::Bytes {
            format,
            data: bytes.to_vec(),
        },
        // 图片元素体中没有已对位的旋转字段；旋转后的几何只能从多边形
        // 几何推得，本轮不猜测。
        rotation: None,
    }));
}

fn describe_picture_geometry(base: &PictureElementBase10_1) -> &'static str {
    match base {
        PictureElementBase10_1::Frame(frame) => describe_geometry(&frame.geometry),
        PictureElementBase10_1::Legacy { geometry, .. } => describe_geometry(&geometry.geometry),
    }
}

/// 矩形、圆与椭圆元素到布局形状项：几何取 `shape` 的包围盒，填充符号经
/// [`project_symbol`] 投影；投影结果不是纯填充符号时降级为无填充并诊断。
/// 三者共用同一读取体，只由类标识决定 [`ShapeKind`]。
fn project_shape(
    element: &RectShapeElement10_1,
    kind: ShapeKind,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let (label, partial_code, unavailable_code) = kind.fill_diagnostic();
    let key = Some(element.key);
    let Some(placement) = placement(&element.shape.geometry) else {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "{label}几何槽不可用（{}），未投影",
                describe_geometry(&element.shape.geometry)
            ),
        });
        return;
    };
    let mut fill_notes = Vec::new();
    let fill = project_symbol(&element.fill, &mut fill_notes);
    for reason in fill_notes {
        notes.push(LayoutNote {
            key,
            reason: format!("{partial_code}: {label}填充符号未完整投影：{reason}"),
        });
    }
    let fill = match fill {
        Some(symbol) if is_fill_symbol(&symbol) => Some(symbol),
        Some(symbol) => {
            notes.push(LayoutNote {
                key,
                reason: format!(
                    "{unavailable_code}: {label}填充槽投影为非填充符号（{}），写出为无填充",
                    describe_symbol_layers(&symbol)
                ),
            });
            None
        }
        None => {
            notes.push(LayoutNote {
                key,
                reason: format!("{unavailable_code}: {label}填充槽为空或体不可投影，写出为无填充"),
            });
            None
        }
    };
    items.push(LayoutItem::Shape(ShapeItem {
        name: element.properties.name.clone(),
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        kind,
        fill,
    }));
}

/// `circles_and_ellipses` 的类标识到形状类别；两个类都按椭圆写出。
fn circle_or_ellipse_kind(class_id: &[u8; 16]) -> Option<ShapeKind> {
    match *class_id {
        CIRCLE_ELEMENT_CLASS_ID | ELLIPSE_ELEMENT_CLASS_ID => Some(ShapeKind::Ellipse),
        _ => None,
    }
}

/// 圆/椭圆元素到布局形状项；类标识不属于已确认两类时保留诊断。
fn project_circle_or_ellipse(
    class_id: &[u8; 16],
    element: &RectShapeElement10_1,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    match circle_or_ellipse_kind(class_id) {
        Some(kind) => project_shape(element, kind, items, notes),
        None => notes.push(LayoutNote {
            key: Some(element.key),
            reason: "形状元素的类标识不是已确认的 CircleElement/EllipseElement，未投影".to_owned(),
        }),
    }
}

/// 符号是否只含填充层（含图片、渐变与图案填充）；没有可写出层或含点/线层
/// 时为否。
fn is_fill_symbol(symbol: &Symbol) -> bool {
    let mut supported = false;
    for layer in &symbol.layers {
        match layer {
            crate::model::SymbolLayer::Fill(_)
            | crate::model::SymbolLayer::PictureFill(_)
            | crate::model::SymbolLayer::GradientFill(_)
            | crate::model::SymbolLayer::LinePatternFill(_)
            | crate::model::SymbolLayer::PointPatternFill(_)
            | crate::model::SymbolLayer::DotDensityFill(_) => supported = true,
            crate::model::SymbolLayer::Unsupported { .. } => {}
            _ => return false,
        }
    }
    supported
}

/// 符号层的类别说明（不含颜色或数值）。
fn describe_symbol_layers(symbol: &Symbol) -> String {
    let names: Vec<&str> = symbol
        .layers
        .iter()
        .map(|layer| match layer {
            crate::model::SymbolLayer::Marker(_) => "点",
            crate::model::SymbolLayer::FontMarker(_) => "字体标记",
            crate::model::SymbolLayer::Picture(_) => "图片标记",
            crate::model::SymbolLayer::Line(_) => "线",
            crate::model::SymbolLayer::PictureLine(_) => "图片线",
            crate::model::SymbolLayer::Fill(_) => "面",
            crate::model::SymbolLayer::PictureFill(_) => "图片面",
            crate::model::SymbolLayer::GradientFill(_) => "渐变面",
            crate::model::SymbolLayer::LinePatternFill(_) => "线填充面",
            crate::model::SymbolLayer::PointPatternFill(_) => "点状填充面",
            crate::model::SymbolLayer::DotDensityFill(_) => "点密度面",
            crate::model::SymbolLayer::CartographicLine(_) => "制图线",
            crate::model::SymbolLayer::MarkerLine(_) => "标记线",
            crate::model::SymbolLayer::HashLine(_) => "哈希线",
            crate::model::SymbolLayer::ArrowMarker(_) => "箭头标记",
            crate::model::SymbolLayer::Unsupported { .. } => "未支持",
        })
        .collect();
    names.join("、")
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
