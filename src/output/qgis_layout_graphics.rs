//! 布局点标记、折线与多边形项的 QGIS XML 写出。
//!
//! 结构与属性名以 QGIS 4.4 `writeXml()` 实测为准：
//! - `QgsLayoutItemMarker`（`type="65653"`）：`referencePoint="4"`（中心锚点），
//!   子元素 `<symbol type="marker">`。
//! - `QgsLayoutItemPolyline`（`type="65645"`，`version="2"`）：
//!   `referencePoint="0"`（左上角），子元素 `<symbol type="line">` 与相对
//!   `position` 的 `<nodes><node x="..." y="..."/></nodes>`。
//! - `QgsLayoutItemPolygon`（`type="65644"`）：`referencePoint="0"`（左上角），
//!   子元素 `<symbol type="fill">` 与相对 `position` 的
//!   `<nodes><node x="..." y="..."/></nodes>`。

use super::{EMPTY_FILL_SYMBOL, item_uuid, millimetres, number};
use crate::model::{MarkerItem, PolygonItem, PolylineItem, Symbol};
use crate::output::qgis_symbols::{ImageRegistry, symbol_xml_with_images};
use std::fmt::Write as _;

/// 无符号或符号写出失败时的点标记回退符号（黑色 2mm 实心圆）。
const DEFAULT_MARKER_SYMBOL: &str = "<symbol alpha=\"1\" clip_to_extent=\"1\" force_rhr=\"0\" \
 frame_rate=\"10\" is_animated=\"0\" name=\"\" type=\"marker\"><layer class=\"SimpleMarker\" \
 enabled=\"1\" id=\"{00000000-0000-4000-8000-000000000002}\" locked=\"0\" pass=\"0\">\
 <Option type=\"Map\"><Option name=\"color\" type=\"QString\" value=\"0,0,0,255\"/>\
 <Option name=\"name\" type=\"QString\" value=\"circle\"/>\
 <Option name=\"size\" type=\"QString\" value=\"2\"/>\
 <Option name=\"size_unit\" type=\"QString\" value=\"MM\"/></Option></layer></symbol>";

/// 无符号或符号写出失败时的折线回退符号（黑色 0.26mm 实线）。
const DEFAULT_LINE_SYMBOL: &str = "<symbol alpha=\"1\" clip_to_extent=\"1\" force_rhr=\"0\" \
 frame_rate=\"10\" is_animated=\"0\" name=\"\" type=\"line\"><layer class=\"SimpleLine\" \
 enabled=\"1\" id=\"{00000000-0000-4000-8000-000000000003}\" locked=\"0\" pass=\"0\">\
 <Option type=\"Map\"><Option name=\"line_color\" type=\"QString\" value=\"0,0,0,255\"/>\
 <Option name=\"line_style\" type=\"QString\" value=\"solid\"/>\
 <Option name=\"line_width\" type=\"QString\" value=\"0.26\"/>\
 <Option name=\"line_width_unit\" type=\"QString\" value=\"MM\"/></Option></layer></symbol>";

/// 计算点集的轴对齐包围盒 `[min_x, min_y, max_x, max_y]`；存在非有限坐标或为空时返回 `None`。
pub(super) fn points_bounds(points: &[[f64; 2]]) -> Option<[f64; 4]> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in points {
        if !x.is_finite() || !y.is_finite() {
            return None;
        }
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    if min_x.is_finite() && min_y.is_finite() && max_x.is_finite() && max_y.is_finite() {
        Some([min_x, min_y, max_x, max_y])
    } else {
        None
    }
}

/// 写出点标记项（`QgsLayoutItemMarker`，`type="65653"`）。
pub(super) fn write_marker(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    marker: &MarkerItem,
    index: usize,
    page_height: Option<f64>,
    images: &mut ImageRegistry,
) {
    if !marker.x.is_finite() || !marker.y.is_finite() {
        diagnostics.push(format!(
            "layout-item-skipped: 标记项 {index} 的位置不是有限数，未写出"
        ));
        return;
    }
    let top = page_height.map_or(marker.y, |height| height - marker.y);
    write!(
        xml,
        "<LayoutItem type=\"65653\" uuid=\"{}\" position=\"{},{},mm\" \
         size=\"4,4,mm\" referencePoint=\"4\" visibility=\"1\">",
        item_uuid(index),
        millimetres(marker.x),
        millimetres(top)
    )
    .unwrap();
    write_symbol_or_fallback(
        xml,
        diagnostics,
        marker.symbol.as_ref(),
        "标记",
        "layout-marker-symbol-unavailable",
        DEFAULT_MARKER_SYMBOL,
        index,
        images,
    );
    xml.push_str("</LayoutItem>");
}

/// 写出折线项（`QgsLayoutItemPolyline`，`type="65645"`）。
pub(super) fn write_polyline(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    polyline: &PolylineItem,
    index: usize,
    page_height: Option<f64>,
    images: &mut ImageRegistry,
) {
    if polyline.points.len() < 2 {
        diagnostics.push(format!(
            "layout-item-skipped: 折线项 {index} 的节点少于 2 个，未写出"
        ));
        return;
    }
    let Some([min_x, min_y, max_x, max_y]) = points_bounds(&polyline.points) else {
        diagnostics.push(format!(
            "layout-item-skipped: 折线项 {index} 含非有限节点坐标，未写出"
        ));
        return;
    };
    let top = page_height.map_or(min_y, |height| height - max_y);
    write!(
        xml,
        "<LayoutItem type=\"65645\" version=\"2\" uuid=\"{}\" \
         position=\"{},{},mm\" size=\"{},{},mm\" referencePoint=\"0\" visibility=\"1\">",
        item_uuid(index),
        millimetres(min_x),
        millimetres(top),
        millimetres(max_x - min_x),
        millimetres(max_y - min_y)
    )
    .unwrap();
    write_symbol_or_fallback(
        xml,
        diagnostics,
        polyline.symbol.as_ref(),
        "折线",
        "layout-polyline-symbol-unavailable",
        DEFAULT_LINE_SYMBOL,
        index,
        images,
    );
    write_nodes(xml, &polyline.points, min_x, min_y, max_y, page_height);
    xml.push_str("</LayoutItem>");
}

/// 写出多边形项（`QgsLayoutItemPolygon`，`type="65644"`）。
pub(super) fn write_polygon(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    polygon: &PolygonItem,
    index: usize,
    page_height: Option<f64>,
    images: &mut ImageRegistry,
) {
    if polygon.points.len() < 3 {
        diagnostics.push(format!(
            "layout-item-skipped: 多边形项 {index} 的节点少于 3 个，未写出"
        ));
        return;
    }
    let Some([min_x, min_y, max_x, max_y]) = points_bounds(&polygon.points) else {
        diagnostics.push(format!(
            "layout-item-skipped: 多边形项 {index} 含非有限节点坐标，未写出"
        ));
        return;
    };
    let top = page_height.map_or(min_y, |height| height - max_y);
    write!(
        xml,
        "<LayoutItem type=\"65644\" uuid=\"{}\" \
         position=\"{},{},mm\" size=\"{},{},mm\" referencePoint=\"0\" visibility=\"1\">",
        item_uuid(index),
        millimetres(min_x),
        millimetres(top),
        millimetres(max_x - min_x),
        millimetres(max_y - min_y)
    )
    .unwrap();
    write_symbol_or_fallback(
        xml,
        diagnostics,
        polygon.symbol.as_ref(),
        "多边形",
        "layout-polygon-symbol-unavailable",
        EMPTY_FILL_SYMBOL,
        index,
        images,
    );
    write_nodes(xml, &polygon.points, min_x, min_y, max_y, page_height);
    xml.push_str("</LayoutItem>");
}

fn write_nodes(
    xml: &mut String,
    points: &[[f64; 2]],
    min_x: f64,
    min_y: f64,
    max_y: f64,
    page_height: Option<f64>,
) {
    xml.push_str("<nodes>");
    for &[x, y] in points {
        let nx = (x - min_x) * 10.0;
        let ny = match page_height {
            Some(_) => (max_y - y) * 10.0,
            None => (y - min_y) * 10.0,
        };
        write!(xml, "<node x=\"{}\" y=\"{}\"/>", number(nx), number(ny)).unwrap();
    }
    xml.push_str("</nodes>");
}

#[allow(clippy::too_many_arguments)]
fn write_symbol_or_fallback(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    symbol: Option<&Symbol>,
    label: &str,
    unavailable_code: &str,
    fallback: &str,
    index: usize,
    images: &mut ImageRegistry,
) {
    let mut written = false;
    if let Some(symbol) = symbol {
        match symbol_xml_with_images(symbol, "", images) {
            Ok(rendered) => {
                xml.push_str(&rendered.xml);
                written = true;
                for diagnostic in rendered.diagnostics {
                    diagnostics.push(format!("{diagnostic}: {label}项 {index} 的符号未完整写出"));
                }
            }
            Err(_) => diagnostics.push(format!(
                "{unavailable_code}: {label}项 {index} 的符号没有可写出的符号层，使用默认回退符号"
            )),
        }
    } else {
        diagnostics.push(format!(
            "{unavailable_code}: {label}项 {index} 没有可映射的符号，使用默认回退符号"
        ));
    }
    if !written {
        xml.push_str(fallback);
    }
}
