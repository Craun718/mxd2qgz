//! 中间模型 [`Layout`] 到 QGIS 工程 `<Layouts>` 段。
//!
//! 结构与属性名以 QGIS 4.4.0-Auckland 的 `QgsPrintLayout::writeXml()` 实测
//! 输出为准，并用 `QgsProject.read()` 读回核对（探测脚本
//! `temp/probe_layout.py`、`temp/probe_minimal_layout.py`，未提交）：
//!
//! - `<Layouts>` 是 `<qgis>` 的子元素，位于 `<properties>` 之后；
//! - 布局元素 `<Layout name="..." printResolution="300" units="mm">`，内部
//!   先 `<PageCollection>`（页面项 `type="65638"`），再逐个 `<LayoutItem>`；
//! - 地图项 `type="65639"`，位置/大小为 `position="x,y,mm"`、
//!   `size="w,h,mm"`，范围写 `<Extent xmax xmin ymax ymin/>`，
//!   `keepLayerSet="false"` + `<LayerSet/>` 表示跟随工程图层树；
//!   `keepLayerSet="true"` 时 `<LayerSet>` 内每个图层写
//!   `<Layer name provider source>图层id</Layer>`（QGIS 4.4 `writeXml()` 的形态）。
//!   读回时以文本中的 id 定位工程图层；id 短于 10 字符会被 QGIS 替换，
//!   此时改按 `provider` + `source` 匹配，同源图层无法区分。`name` 不参与
//!   匹配，但保持与工程图层一致。即使图层位于未勾选的图层树组，地图项
//!   仍按图层集渲染。
//! - 文本项 `type="65641"`，`labelText` 为文本，字体与颜色写在
//!   `<text-style>`（`fontFamily`、`fontSize`、`fontSizeUnit="Point"`、
//!   `fontWeight`、`fontItalic`、`fontUnderline`、`fontStrikeout`、
//!   `textColor="r,g,b,a"`）。文本项不裁剪文字，点锚点文本可写 0×0 尺寸。
//! - 图例 `type="65642"`：`map_uuid` 绑定地图项，`syncMode="AllProjectLayers"`
//!   让图例列出工程图层树（QGIS 新建图例的默认同步模式），
//!   `resizeToContents="0"` 保留源框大小，`title` 写图例标题。
//! - 比例尺 `type="65646"`：`mapUuid` 绑定地图项，`unitType` 由
//!   `esriUnits` 映射，`numSegments`/`numSegmentsLeft`/`numSubdivisions`
//!   写分划数。10.1 `Map.dll` `0x7944bea0` 证明 `IScaleBar::Division` 以
//!   `IScaleBar::Units` 保存而非 `Map.Units`；成功映射到 QGIS `unitType`
//!   且 `Division` 为有限正数时直接写为固定分划（`segmentSizeMode="0"` +
//!   `numUnitsPerSegment`，`numMapUnitsPerScaleBarUnit="1"`），单位无法
//!   映射或分划无效时退回适应宽度（`segmentSizeMode="1"`）并附诊断。`style` 按源类别写 `Single Box`、`Line Ticks
//!   Middle` 或 `Numeric`；写出逻辑在 [`super::qgis_layout_surrounds`]。
//! - 指北针用 `QgsLayoutItemPicture`（`type="65640"`）加 QGIS 内置指北针
//!   SVG（`mode="2"`），`northMode="0"` 表示不随地图旋转。
//! - 点标记、折线与多边形项由 [`graphics`] 分别写出为
//!   `QgsLayoutItemMarker`（`type="65653"`）、`QgsLayoutItemPolyline`
//!   （`type="65645"`）、`QgsLayoutItemPolygon`（`type="65644"`）。
//! - 图片项同用 `QgsLayoutItemPicture`（`type="65640"`）：`file` 为相对工程
//!   目录的路径（与符号图片共用 `{主干}_images/` 侧车目录），
//!   `resizeMode="0"`（Zoom）把图像等比缩放到项框内并居中，`itemRotation`
//!   为项旋转。4.4 实测：渲染时项围绕 `position`（左上角）顺时针旋转，
//!   QGIS 自己保存旋转项时把 `position` 写成「项中心 + 旋转后的
//!   (−w/2, −h/2)」以保持中心不动；写出旋转项时沿用该约定。QGIS 读回时
//!   按文件内容判定图片格式，不必写 `mode`。
//! - 矩形用 `QgsLayoutItemShape`（`type="65643"`）：`shapeType="1"` 为矩形，
//!   符号直接作为 `<LayoutItem>` 的子元素 `<symbol type="fill">` 写出，
//!   结构与图层符号一致（`qgis_symbols`）。
//!
//! 坐标换算：页面与元素几何先按源 `IPage::Units`（见
//! [`crate::model::PageUnit`]）统一换算为厘米，QGIS 布局固定毫米，再乘以
//! 10；源坐标按左下原点、Y 向上换算为 QGIS 的左上原点：
//! `y_qgis = page_height - (y + height)`，其中 `page_height` 与元素坐标
//! 同为源单位，先换算再转毫米。原点方向仍是样本推断，写出时附诊断。
//!
//! 地图项写出固定格式的 `uuid`，图例与比例尺通过 `map_uuid`/`mapUuid`
//! 引用它；没有可引用的地图项时省略绑定并输出 `layout-surround-partial`。

#[path = "qgis_layout_graphics.rs"]
mod graphics;

use crate::model::{
    Color, Layout, LayoutItem, LegendItem, MapFrameItem, NorthArrowItem, PageUnit, PictureImage,
    PictureItem, ShapeItem, TextItem,
};
use crate::output::qgis_frames::FrameLayerRef;
use crate::output::qgis_symbols::{ImageRegistry, symbol_xml_with_images};
use std::collections::HashMap;
use std::fmt::Write as _;

/// 布局 XML 与诊断；`xml` 为 `None` 表示模型没有可写出的布局。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutXml {
    pub xml: Option<String>,
    pub diagnostics: Vec<String>,
}

/// 生成 `<Layouts>...</Layouts>` 段。
///
/// `selected_frame` 是主画布数据框序号；地图框指向它时跟随工程图层树
/// （`keepLayerSet="false"`），指向其他框时按 `frame_layers` 写出该框的
/// 图层集（`keepLayerSet="true"`）。`frame_layers` 按数据框序号给出每个框
/// 在工程中实际生成的图层引用。
pub fn layout_xml_with_diagnostics(
    layout: Option<&Layout>,
    selected_frame: Option<usize>,
    frame_layers: &[Vec<FrameLayerRef>],
    images: &mut ImageRegistry,
) -> Result<LayoutXml, String> {
    let Some(layout) = layout else {
        return Ok(LayoutXml {
            xml: None,
            diagnostics: Vec::new(),
        });
    };
    // 页面与元素几何统一换算为厘米，再按左上原点换算并乘 10 写成毫米。
    let rescaled = layout.rescaled_to(PageUnit::Centimeters);
    let layout = &rescaled;
    let mut diagnostics = Vec::new();
    let mut xml = String::new();
    let name = layout.name.as_deref().unwrap_or("Layout");
    write!(
        xml,
        "<Layouts><Layout name=\"{}\" printResolution=\"300\" units=\"mm\">",
        escape(name)?
    )
    .unwrap();
    let (page_width, page_height) = match layout.page {
        Some(page) => {
            write!(
                xml,
                "<PageCollection><LayoutItem type=\"65638\" position=\"0,0,mm\" size=\"{},{},mm\" visibility=\"1\"/></PageCollection>",
                millimetres(page.width),
                millimetres(page.height)
            )
            .unwrap();
            (Some(page.width), Some(page.height))
        }
        None => {
            diagnostics.push(
                "layout-page-unavailable: 源页面尺寸未读到，未写出页面项，QGIS 采用默认页面；\
                 元素纵向位置无法换算，按源坐标原样写出"
                    .to_owned(),
            );
            (None, None)
        }
    };
    // 第一遍：为会写出的地图项分配 uuid 与唯一 id，并记录「数据框序号 → uuid/id」，
    // 供图例、比例尺及动态比例文本绑定。同一数据框有多个地图项时取序号最小者；
    // 无效地图项（位置非有限或宽高为零）不参与绑定。
    let mut map_uuid_by_frame: HashMap<usize, String> = HashMap::new();
    let mut map_id_by_frame: HashMap<usize, String> = HashMap::new();
    let mut map_uuid_by_item: HashMap<usize, &str> = HashMap::new();
    let mut map_id_by_item: HashMap<usize, String> = HashMap::new();
    let uuids: Vec<String> = (0..layout.items.len()).map(item_uuid).collect();
    layout
        .items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| match item {
            LayoutItem::MapFrame(frame)
                if frame.map_frame_index.is_some() && map_frame_writable(frame, page_height) =>
            {
                Some((index, frame.map_frame_index?))
            }
            _ => None,
        })
        .for_each(|(index, frame_index)| {
            map_uuid_by_item.insert(index, uuids[index].as_str());
            let is_primary = !map_id_by_frame.contains_key(&frame_index);
            let id = if is_primary {
                format!("map-{frame_index}")
            } else {
                format!("map-item-{index}")
            };
            map_id_by_item.insert(index, id.clone());
            map_uuid_by_frame
                .entry(frame_index)
                .or_insert_with(|| uuids[index].clone());
            map_id_by_frame.entry(frame_index).or_insert(id);
        });
    let mut skipped = 0usize;
    for (index, item) in layout.items.iter().enumerate() {
        outside_page(item, index, page_width, page_height, &mut diagnostics);
        match item {
            LayoutItem::MapFrame(frame) => {
                let uuid = map_uuid_by_item
                    .get(&index)
                    .copied()
                    .unwrap_or(&uuids[index]);
                let fallback_id = format!("map-item-{index}");
                let map_id = map_id_by_item
                    .get(&index)
                    .map(String::as_str)
                    .unwrap_or(&fallback_id);
                write_map_frame(
                    &mut xml,
                    &mut diagnostics,
                    frame,
                    index,
                    selected_frame,
                    frame_layers,
                    page_height,
                    uuid,
                    map_id,
                )
                .map_err(|reason| format!("layout-xml-invalid-char: {reason}"))?;
            }
            LayoutItem::Text(text) => {
                match write_text(
                    &mut xml,
                    &mut diagnostics,
                    text,
                    index,
                    &map_id_by_frame,
                    page_height,
                ) {
                    Ok(true) => {}
                    Ok(false) => skipped += 1,
                    Err(reason) => return Err(format!("layout-xml-invalid-char: {reason}")),
                }
            }
            LayoutItem::Legend(legend) => write_legend(
                &mut xml,
                &mut diagnostics,
                legend,
                index,
                &map_uuid_by_frame,
                page_height,
            ),
            LayoutItem::ScaleBar(scalebar) => super::qgis_layout_surrounds::write_scalebar(
                &mut xml,
                &mut diagnostics,
                scalebar,
                index,
                &map_uuid_by_frame,
                page_height,
                images,
            ),
            LayoutItem::NorthArrow(arrow) => {
                write_north_arrow(&mut xml, &mut diagnostics, arrow, index, page_height)
            }
            LayoutItem::Picture(picture) => write_picture(
                &mut xml,
                &mut diagnostics,
                picture,
                index,
                page_height,
                images,
            ),
            LayoutItem::Shape(shape) => write_shape(
                &mut xml,
                &mut diagnostics,
                shape,
                index,
                page_height,
                images,
            ),
            LayoutItem::Marker(marker) => graphics::write_marker(
                &mut xml,
                &mut diagnostics,
                marker,
                index,
                page_height,
                images,
            ),
            LayoutItem::Polyline(polyline) => graphics::write_polyline(
                &mut xml,
                &mut diagnostics,
                polyline,
                index,
                page_height,
                images,
            ),
            LayoutItem::Polygon(polygon) => graphics::write_polygon(
                &mut xml,
                &mut diagnostics,
                polygon,
                index,
                page_height,
                images,
            ),
        }
    }
    xml.push_str("</Layout></Layouts>");
    if page_height.is_some() {
        diagnostics.push(
            "layout-page-origin-assumed: 源页面坐标按左下原点、Y 向上换算为 QGIS 左上原点；\
             该方向未由 10.1 原生取证确认，依据为参考样本标题位于 y≈20.5/21、\
             比例与坐标说明位于 y≈1.9 的版面布局"
                .to_owned(),
        );
    }
    if skipped != 0 {
        diagnostics.push(format!(
            "layout-item-skipped: {skipped} 个布局项无效，未写出"
        ));
    }
    Ok(LayoutXml {
        xml: Some(xml),
        diagnostics,
    })
}

/// 地图项是否会被写出（位置有限且宽高非零）；决定它能否被装饰项绑定。
fn map_frame_writable(frame: &MapFrameItem, page_height: Option<f64>) -> bool {
    positioned(frame.x, frame.y, frame.width, frame.height, page_height)
        .is_some_and(|(_, _, width, height)| width != "0" && height != "0")
}

/// 布局项的确定性 uuid：固定前缀 + 布局中的序号。
pub(super) fn item_uuid(index: usize) -> String {
    format!("{{5d2a7b1c-0000-4000-8000-{index:012x}}}")
}

/// 位置或包围盒超出页面矩形时输出诊断；页面尺寸未知时不检查。
fn outside_page(
    item: &LayoutItem,
    index: usize,
    page_width: Option<f64>,
    page_height: Option<f64>,
    diagnostics: &mut Vec<String>,
) {
    let Some((page_width, page_height)) = page_width.zip(page_height) else {
        return;
    };
    let (x, y, width, height) = match item {
        LayoutItem::MapFrame(item) => (item.x, item.y, item.width, item.height),
        LayoutItem::Text(item) => (item.x, item.y, item.width, item.height),
        LayoutItem::Legend(item) => (item.x, item.y, item.width, item.height),
        LayoutItem::ScaleBar(item) => (item.x, item.y, item.width, item.height),
        LayoutItem::NorthArrow(item) => (item.x, item.y, item.width, item.height),
        LayoutItem::Picture(item) => (item.x, item.y, item.width, item.height),
        LayoutItem::Shape(item) => (item.x, item.y, item.width, item.height),
        LayoutItem::Marker(item) => (item.x, item.y, 0.0, 0.0),
        LayoutItem::Polyline(item) => {
            let Some([min_x, min_y, max_x, max_y]) = graphics::points_bounds(&item.points) else {
                return;
            };
            (min_x, min_y, max_x - min_x, max_y - min_y)
        }
        LayoutItem::Polygon(item) => {
            let Some([min_x, min_y, max_x, max_y]) = graphics::points_bounds(&item.points) else {
                return;
            };
            (min_x, min_y, max_x - min_x, max_y - min_y)
        }
    };
    if ![x, y, width, height].iter().all(|value| value.is_finite()) {
        return;
    }
    let outside = x < 0.0 || y < 0.0 || x + width > page_width || y + height > page_height;
    if outside {
        diagnostics.push(format!(
            "layout-item-outside-page: 布局项 {index} 的源几何（x {}、y {}、宽 {}、高 {}）\
             超出页面（{} × {}），可能属于组变换未应用或页面单位假设不成立；位置按源语义\
             原样写出",
            number(x),
            number(y),
            number(width),
            number(height),
            number(page_width),
            number(page_height)
        ));
    }
}

fn write_map_frame(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    frame: &MapFrameItem,
    index: usize,
    selected_frame: Option<usize>,
    frame_layers: &[Vec<FrameLayerRef>],
    page_height: Option<f64>,
    uuid: &str,
    map_id: &str,
) -> Result<(), String> {
    let Some((x, y, width, height)) =
        positioned(frame.x, frame.y, frame.width, frame.height, page_height)
    else {
        diagnostics.push(format!(
            "layout-item-skipped: 地图框 {index} 的位置或大小不是有限数，未写出"
        ));
        return Ok(());
    };
    if width == "0" || height == "0" {
        diagnostics.push(format!(
            "layout-item-skipped: 地图框 {index} 的宽或高为零，未写出"
        ));
        return Ok(());
    }
    let selected = frame.map_frame_index.is_some() && frame.map_frame_index == selected_frame;
    let bound_layers = match frame.map_frame_index {
        Some(frame_index) if !selected => frame_layers.get(frame_index),
        _ => None,
    };
    write!(
        xml,
        "<LayoutItem type=\"65639\" id=\"{map_id}\" uuid=\"{uuid}\" position=\"{x},{y},mm\" \
         size=\"{width},{height},mm\" visibility=\"1\" keepLayerSet=\"{}\" frame=\"true\">",
        // 选中框跟随工程图层树；其余框固定为该框图层集（可为空）。
        if selected { "false" } else { "true" }
    )
    .unwrap();
    match frame.extent {
        Some(extent) if extent.xmin < extent.xmax && extent.ymin < extent.ymax => {
            write!(
                xml,
                "<Extent xmax=\"{}\" xmin=\"{}\" ymax=\"{}\" ymin=\"{}\"/>",
                number(extent.xmax),
                number(extent.xmin),
                number(extent.ymax),
                number(extent.ymin)
            )
            .unwrap();
            if frame.crs.is_none() {
                diagnostics.push(format!(
                    "layout-map-frame-crs-unavailable: 地图框 {index} 没有坐标系，范围写出后由 \
                     QGIS 按工程坐标系解释"
                ));
            }
        }
        _ => diagnostics.push(format!(
            "layout-map-frame-extent-unavailable: 地图框 {index} 没有可用范围，由 QGIS \
             使用工程默认视图"
        )),
    }
    let bound_layers: Vec<&FrameLayerRef> = bound_layers.into_iter().flatten().collect();
    // 空图层集保持自闭合写法，单框工程输出不因本次改动变化。
    match bound_layers.as_slice() {
        [] => xml.push_str("<LayerSet/>"),
        layers => {
            xml.push_str("<LayerSet>");
            for layer in layers {
                write!(
                    xml,
                    "<Layer name=\"{}\" provider=\"{}\" source=\"{}\">{}</Layer>",
                    escape(&layer.name)?,
                    layer.provider,
                    escape(&layer.source)?,
                    escape(&layer.id)?
                )
                .unwrap();
            }
            xml.push_str("</LayerSet>");
        }
    }
    xml.push_str("</LayoutItem>");
    if frame.map_frame_index.is_none() {
        diagnostics.push(format!(
            "layout-map-frame-index-unavailable: 地图框 {index} 引用内嵌 Map，工程图层树中\
             没有对应数据框，地图项按空图层集写出"
        ));
    } else if !selected {
        if bound_layers.is_empty() {
            diagnostics.push(format!(
                "layout-map-frame-not-selected: 地图框 {index} 指向的数据框不是主画布，\
                 该框没有可写出图层的工程图层，地图项按空图层集写出"
            ));
        } else {
            let count = bound_layers.len();
            diagnostics.push(format!(
                "layout-map-frame-not-selected: 地图框 {index} 指向的数据框不是主画布，\
                 地图项绑定该框的 {count} 个图层（工程中位于未勾选组）"
            ));
        }
    }
    Ok(())
}

/// 装饰项关联地图项的 uuid；`map_frame_index` 存在但布局中没有对应地图项
/// 时输出部分转换诊断。
pub(super) fn linked_map_uuid(
    map_frame_index: Option<usize>,
    kind: &str,
    index: usize,
    map_uuid_by_frame: &HashMap<usize, String>,
    diagnostics: &mut Vec<String>,
) -> Option<String> {
    let Some(frame_index) = map_frame_index else {
        diagnostics.push(format!(
            "layout-surround-partial: {kind} {index} 没有关联数据框，未绑定地图项"
        ));
        return None;
    };
    match map_uuid_by_frame.get(&frame_index) {
        Some(uuid) => Some(uuid.clone()),
        None => {
            diagnostics.push(format!(
                "layout-surround-partial: {kind} {index} 指向数据框 {frame_index}，但布局中\
                 没有可用的地图项，未绑定地图项"
            ));
            None
        }
    }
}

/// 装饰项的位置与大小；无效时诊断并返回 `None`。
pub(super) fn surround_position(
    kind: &str,
    index: usize,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    page_height: Option<f64>,
    diagnostics: &mut Vec<String>,
) -> Option<(String, String, String, String)> {
    let Some(placement) = positioned(x, y, width, height, page_height) else {
        diagnostics.push(format!(
            "layout-item-skipped: {kind} {index} 的位置或大小不是有限数，未写出"
        ));
        return None;
    };
    Some(placement)
}

fn write_legend(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    legend: &LegendItem,
    index: usize,
    map_uuid_by_frame: &HashMap<usize, String>,
    page_height: Option<f64>,
) {
    let Some((x, y, width, height)) = surround_position(
        "图例",
        index,
        legend.x,
        legend.y,
        legend.width,
        legend.height,
        page_height,
        diagnostics,
    ) else {
        return;
    };
    let map_uuid = linked_map_uuid(
        legend.map_frame_index,
        "图例",
        index,
        map_uuid_by_frame,
        diagnostics,
    );
    write!(
        xml,
        "<LayoutItem type=\"65642\" uuid=\"{}\" position=\"{x},{y},mm\" \
         size=\"{width},{height},mm\" resizeToContents=\"0\" visibility=\"1\"",
        item_uuid(index)
    )
    .unwrap();
    if let Some(map_uuid) = map_uuid {
        write!(
            xml,
            " map_uuid=\"{map_uuid}\" syncMode=\"AllProjectLayers\""
        )
        .unwrap();
    }
    if let Some(title) = legend.title.as_deref().filter(|title| !title.is_empty()) {
        match escape(title) {
            Ok(title) => write!(xml, " title=\"{title}\"").unwrap(),
            Err(reason) => diagnostics.push(format!(
                "layout-xml-invalid-char: 图例 {index} 的标题含 XML 1.0 不允许的字符，未写标题（{reason}）"
            )),
        }
    }
    xml.push_str("/>");
}

fn write_north_arrow(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    arrow: &NorthArrowItem,
    index: usize,
    page_height: Option<f64>,
) {
    let Some((x, y, width, height)) = surround_position(
        "指北针",
        index,
        arrow.x,
        arrow.y,
        arrow.width,
        arrow.height,
        page_height,
        diagnostics,
    ) else {
        return;
    };
    write!(
        xml,
        "<LayoutItem type=\"65640\" uuid=\"{}\" \
         file=\":/images/north_arrows/layout_default_north_arrow.svg\" mode=\"2\" \
         northMode=\"0\" resizeMode=\"0\" position=\"{x},{y},mm\" \
         size=\"{width},{height},mm\" visibility=\"1\"/>",
        item_uuid(index)
    )
    .unwrap();
}

/// 写出布局图片项（QGIS `QgsLayoutItemPicture`，`type="65640"`）。
///
/// 图像字节登记到与符号图片共用的 `images`，`file` 为相对工程目录的路径。
/// `resizeMode="0"`（Zoom）把图像等比缩放到项框内，对应 ArcMap
/// `IPictureElement::MaintainAspectRatio` 的默认行为；QGIS 读回时按文件内容
/// 判定格式，不写 `mode`。
fn write_picture(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    picture: &PictureItem,
    index: usize,
    page_height: Option<f64>,
    images: &mut ImageRegistry,
) {
    let PictureImage::Bytes { format, data } = &picture.image;
    if data.is_empty() {
        diagnostics.push(format!(
            "layout-picture-image-unavailable: 图片项 {index} 没有图像字节，未写出"
        ));
        return;
    }
    let Some((x, y, width, height)) = positioned(
        picture.x,
        picture.y,
        picture.width,
        picture.height,
        page_height,
    ) else {
        diagnostics.push(format!(
            "layout-item-skipped: 图片项 {index} 的位置或大小不是有限数，未写出"
        ));
        return;
    };
    if width == "0" || height == "0" {
        diagnostics.push(format!(
            "layout-item-skipped: 图片项 {index} 的宽或高为零，未写出"
        ));
        return;
    }
    let image_file = images.register(*format, data);
    let (x, y) = match picture.rotation {
        // QGIS 围绕项框左上角旋转；要保住源元素中心，`position` 须写成
        // 「中心 + 旋转后的 (−w/2, −h/2)」（QGIS setItemRotation 的约定）。
        Some(rotation) if rotation.is_finite() && rotation != 0.0 => {
            let (left, top) = rotated_top_left(&x, &y, &width, &height, rotation);
            diagnostics.push(format!(
                "layout-item-rotation-assumed: 图片项 {index} 按顺时针写出旋转角 {}；\
                 ArcMap 元素旋转的方向与枢轴未由 10.1 原生取证确认",
                number(rotation)
            ));
            (left, top)
        }
        Some(_) => {
            diagnostics.push(format!(
                "layout-item-rotation-assumed: 图片项 {index} 的旋转角不是有限数，按未旋转写出"
            ));
            (x, y)
        }
        None => (x, y),
    };
    write!(
        xml,
        "<LayoutItem type=\"65640\" uuid=\"{}\" file=\"{}\" resizeMode=\"0\"",
        item_uuid(index),
        escape(&image_file).unwrap_or_default()
    )
    .unwrap();
    if let Some(rotation) = picture.rotation.filter(|value| value.is_finite()) {
        write!(xml, " itemRotation=\"{}\"", number(rotation)).unwrap();
    }
    write!(
        xml,
        " position=\"{x},{y},mm\" size=\"{width},{height},mm\" visibility=\"1\"/>"
    )
    .unwrap();
}

/// 旋转项的 QGIS `position`（毫米）：项中心保持不动，左上角按顺时针角度
/// 绕中心旋转。输入为未旋转时的左上角与宽高的 QGIS 数值文本。
fn rotated_top_left(
    x: &str,
    y: &str,
    width: &str,
    height: &str,
    rotation: f64,
) -> (String, String) {
    let (Ok(x), Ok(y), Ok(width), Ok(height)) = (
        x.parse::<f64>(),
        y.parse::<f64>(),
        width.parse::<f64>(),
        height.parse::<f64>(),
    ) else {
        return (x.to_owned(), y.to_owned());
    };
    let theta = rotation.to_radians();
    let (sin, cos) = theta.sin_cos();
    let centre_x = x + width / 2.0;
    let centre_y = y + height / 2.0;
    (
        number(centre_x - width / 2.0 * cos + height / 2.0 * sin),
        number(centre_y - width / 2.0 * sin - height / 2.0 * cos),
    )
}

/// 无填充形状（矩形/椭圆）的符号：面样式与轮廓都为 `no`，不遮挡下方的
/// 地图与其他元素。
pub(super) const EMPTY_FILL_SYMBOL: &str = "<symbol alpha=\"1\" clip_to_extent=\"1\" force_rhr=\"0\" \
 frame_rate=\"10\" is_animated=\"0\" name=\"\" type=\"fill\"><layer class=\"SimpleFill\" \
 enabled=\"1\" id=\"{00000000-0000-4000-8000-000000000001}\" locked=\"0\" pass=\"0\">\
 <Option type=\"Map\"><Option name=\"color\" type=\"QString\" value=\"255,255,255,0\"/>\
 <Option name=\"outline_style\" type=\"QString\" value=\"no\"/>\
 <Option name=\"style\" type=\"QString\" value=\"no\"/></Option></layer></symbol>";

/// 写出布局形状项（QGIS `QgsLayoutItemShape`，`type="65643"`；`shapeType`
/// `0` 为椭圆、`1` 为矩形）；填充符号作为 `<LayoutItem>` 的直接子元素写出。
fn write_shape(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    shape: &ShapeItem,
    index: usize,
    page_height: Option<f64>,
    images: &mut ImageRegistry,
) {
    let (label, _, unavailable_code) = shape.kind.fill_diagnostic();
    let Some((x, y, width, height)) =
        positioned(shape.x, shape.y, shape.width, shape.height, page_height)
    else {
        diagnostics.push(format!(
            "layout-item-skipped: {}项 {index} 的位置或大小不是有限数，未写出",
            label
        ));
        return;
    };
    write!(
        xml,
        "<LayoutItem type=\"65643\" shapeType=\"{}\" uuid=\"{}\" \
         position=\"{x},{y},mm\" size=\"{width},{height},mm\" visibility=\"1\">",
        shape.kind.qgis_shape_type(),
        item_uuid(index)
    )
    .unwrap();
    let mut fill_written = false;
    if let Some(fill) = &shape.fill {
        match symbol_xml_with_images(fill, "", images) {
            Ok(rendered) => {
                xml.push_str(&rendered.xml);
                fill_written = true;
                for diagnostic in rendered.diagnostics {
                    // 符号层只给出码（如 `unknown-style`）；补上布局项位置，
                    // 由 qgis 的 split_diagnostic 按码归类。
                    diagnostics.push(format!(
                        "{diagnostic}: {label}项 {index} 的填充符号未完整写出"
                    ));
                }
            }
            Err(_) => diagnostics.push(format!(
                "{unavailable_code}: {label}项 {index} 的填充符号没有可写出的符号层，\
                 写出为无填充"
            )),
        }
    } else {
        diagnostics.push(format!(
            "{unavailable_code}: {label}项 {index} 没有可映射的填充符号，写出为无填充"
        ));
    }
    if !fill_written {
        xml.push_str(EMPTY_FILL_SYMBOL);
    }
    xml.push_str("</LayoutItem>");
}

fn write_text(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    text: &TextItem,
    index: usize,
    map_id_by_frame: &HashMap<usize, String>,
    page_height: Option<f64>,
) -> Result<bool, String> {
    let label_text = match &text.dynamic_scale {
        Some(dynamic) => {
            let Some(map_id) = dynamic
                .map_frame_index
                .and_then(|frame_index| map_id_by_frame.get(&frame_index))
            else {
                diagnostics.push(format!(
                    "layout-surround-partial: 动态比例文本 {index} 没有可用的绑定地图项，未写出"
                ));
                return Ok(false);
            };
            if !dynamic.scale_factor.is_finite() || dynamic.scale_factor <= 0.0 {
                diagnostics.push(format!(
                    "layout-item-skipped: 动态比例文本 {index} 的单位换算因子无效，未写出"
                ));
                return Ok(false);
            }
            let prefix = escape_qgis_expr_literal(&format!(
                "1 {}{}",
                dynamic.page_unit_label, dynamic.separator
            ));
            let suffix = escape_qgis_expr_literal(&format!(" {}", dynamic.map_unit_label));
            let map_id_expr = escape_qgis_expr_literal(map_id);
            let factor = factor_number(dynamic.scale_factor);
            let decimals = dynamic.decimals.unwrap_or(2);
            format!(
                "[% concat('{prefix}', format_number(map_get(item_variables('{map_id_expr}'), 'map_scale') * {factor}, {decimals}), '{suffix}') %]"
            )
        }
        None => {
            if text.text.is_empty() {
                diagnostics.push(format!(
                    "layout-item-skipped: 文本项 {index} 的文本为空，未写出"
                ));
                return Ok(false);
            }
            text.text.clone()
        }
    };
    let Some((x, y, width, height)) =
        positioned(text.x, text.y, text.width, text.height, page_height)
    else {
        diagnostics.push(format!(
            "layout-item-skipped: 文本项 {index} 的位置不是有限数，未写出"
        ));
        return Ok(false);
    };
    write!(
        xml,
        "<LayoutItem type=\"65641\" position=\"{x},{y},mm\" size=\"{width},{height},mm\" \
         labelText=\"{}\" visibility=\"1\">",
        escape(&label_text)?
    )
    .unwrap();
    xml.push_str("<text-style");
    match &text.font {
        Some(font) => {
            match font.name.as_deref() {
                Some(name) if !name.is_empty() => {
                    write!(xml, " fontFamily=\"{}\"", escape(name)?).unwrap();
                }
                _ => diagnostics.push(format!(
                    "layout-text-font-name-unavailable: 文本项 {index} 的字体名不是合法 \
                     UTF-8（样本为 GBK 字节），未写 fontFamily"
                )),
            }
            write!(
                xml,
                " fontSize=\"{}\" fontSizeUnit=\"Point\" fontWeight=\"{}\" fontItalic=\"{}\" \
                 fontUnderline=\"{}\" fontStrikeout=\"{}\"",
                number(font.size_pt),
                font.weight,
                bool_attribute(font.style_bits & 1 != 0),
                bool_attribute(font.style_bits & 2 != 0),
                bool_attribute(font.style_bits & 4 != 0)
            )
            .unwrap();
        }
        None => diagnostics.push(format!(
            "layout-text-font-unavailable: 文本项 {index} 没有可映射的字体，未写字体属性"
        )),
    }
    match &text.color {
        Some(Color::Rgb { r, g, b, alpha }) => {
            write!(xml, " textColor=\"{r},{g},{b},{alpha}\"").unwrap();
        }
        Some(Color::Unsupported { description }) => diagnostics.push(format!(
            "layout-text-color-unavailable: 文本项 {index} 的颜色未换算（{description}），\
             未写 textColor"
        )),
        None => {}
    }
    xml.push_str("/></LayoutItem>");
    Ok(true)
}

/// 源页面单位 → 毫米，并把左下原点换成左上原点。
fn positioned(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    page_height: Option<f64>,
) -> Option<(String, String, String, String)> {
    if ![x, y, width, height].iter().all(|value| value.is_finite()) || width < 0.0 || height < 0.0 {
        return None;
    }
    let top = page_height.map_or(y, |page_height| page_height - y - height);
    Some((
        millimetres(x),
        millimetres(top),
        millimetres(width),
        millimetres(height),
    ))
}

/// 厘米 → 毫米的数值文本。
fn millimetres(centimetres: f64) -> String {
    number(centimetres * 10.0)
}

/// QGIS 表达式字符串字面量转义：单引号加倍。
fn escape_qgis_expr_literal(value: &str) -> String {
    value.replace('\'', "''")
}

/// 单位换算因子数值文本（最多 12 位小数去尾随零，避免 `pt → km` 等极小值截断为 0）。
fn factor_number(value: f64) -> String {
    let mut text = format!("{value:.12}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" { "0".to_owned() } else { text }
}

/// 去掉尾随零的定点数值文本（最多 6 位小数）。
pub(super) fn number(value: f64) -> String {
    let mut text = format!("{value:.6}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" {
        text = "0".to_owned();
    }
    text
}

fn bool_attribute(value: bool) -> &'static str {
    if value { "1" } else { "0" }
}

/// XML 1.0 属性值转义；拒绝不允许的控制字符。
pub(super) fn escape(value: &str) -> Result<String, String> {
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
            c if matches!(
                c,
                '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}' | '\u{10000}'..='\u{10ffff}'
            ) =>
            {
                out.push(c)
            }
            _ => return Err(format!("字符串含 XML 1.0 不允许的字符 U+{:04X}", c as u32)),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_trim_trailing_zeroes() {
        assert_eq!(number(1.0), "1");
        assert_eq!(number(1.5), "1.5");
        assert_eq!(number(0.000_001), "0.000001");
        assert_eq!(number(-0.0), "0");
    }

    #[test]
    fn escape_rejects_control_characters() {
        assert_eq!(escape("a&b").unwrap(), "a&amp;b");
        assert_eq!(escape("𠀀🗺").unwrap(), "𠀀🗺");
        assert!(escape("\u{1}").is_err());
    }
}
