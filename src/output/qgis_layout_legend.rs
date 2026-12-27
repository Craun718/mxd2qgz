//! 布局图例的 QGIS 4.4.1 XML 写出（`QgsLayoutItemLegend`，`type="65642"`）。
//!
//! 实测 `QgsLayoutItemLegend`（PyQGIS 4.4.1-Auckland）支持：
//! - 属性 `symbolWidth` / `symbolHeight` / `columnSpace`（单位：mm）
//! - 子元素 `<styles>` 下的精简 `<style name="..." marginTop|marginBottom|marginLeft="..."/>`
//!   （不带 `<text-style>` 时 QGIS 保留默认字体并正确读回各项间距）。

use super::qgis_layout::{escape, item_uuid, linked_map_uuid, number, surround_position};
use crate::model::{LegendItem, LegendSpacing};
use std::collections::HashMap;
use std::fmt::Write as _;

/// 1 磅 = 25.4 / 72 毫米。
const PT_TO_MM: f64 = 25.4 / 72.0;

fn pt_to_mm(pt: f64) -> String {
    number(pt * PT_TO_MM)
}

/// 写出一个布局图例项。
pub(super) fn write_legend(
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
    let show_title = legend.show_title.unwrap_or(true);
    if show_title && let Some(title) = legend.title.as_deref().filter(|title| !title.is_empty()) {
        match escape(title) {
            Ok(title) => write!(xml, " title=\"{title}\"").unwrap(),
            Err(reason) => diagnostics.push(format!(
                "layout-xml-invalid-char: 图例 {index} 的标题含 XML 1.0 不允许的字符，未写标题（{reason}）"
            )),
        }
    }
    if let Some(spacing) = legend.spacing.as_ref() {
        write_spacing_attributes(xml, spacing);
        let styles = style_margins_xml(spacing);
        if styles.is_empty() {
            xml.push_str("/>");
        } else {
            xml.push('>');
            xml.push_str(&styles);
            xml.push_str("</LayoutItem>");
        }
    } else {
        xml.push_str("/>");
    }
}

fn write_spacing_attributes(xml: &mut String, spacing: &LegendSpacing) {
    if let Some(w) = spacing.default_patch_width_pt {
        write!(xml, " symbolWidth=\"{}\"", pt_to_mm(w)).unwrap();
    }
    if let Some(h) = spacing.default_patch_height_pt {
        write!(xml, " symbolHeight=\"{}\"", pt_to_mm(h)).unwrap();
    }
    if let Some(col) = spacing.horizontal_item_gap_pt {
        write!(xml, " columnSpace=\"{}\"", pt_to_mm(col)).unwrap();
    }
}

fn style_margins_xml(spacing: &LegendSpacing) -> String {
    let mut entries = String::new();
    let specs = [
        ("title", "marginBottom", spacing.title_gap_pt),
        ("group", "marginTop", spacing.group_gap_pt),
        ("subgroup", "marginTop", spacing.layer_name_gap_pt),
        ("symbol", "marginTop", spacing.vertical_item_gap_pt),
        ("symbolLabel", "marginLeft", spacing.horizontal_patch_gap_pt),
    ];
    for (name, attr, value) in specs {
        if let Some(pt) = value {
            write!(
                entries,
                "<style name=\"{name}\" {attr}=\"{}\"/>",
                pt_to_mm(pt)
            )
            .unwrap();
        }
    }
    if entries.is_empty() {
        entries
    } else {
        format!("<styles>{entries}</styles>")
    }
}
