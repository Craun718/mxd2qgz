//! 布局比例尺的写出：填充比例尺子类、ScaleLine 与 ScaleText 的 Numeric 样式。
//!
//! `QgsLayoutItemScaleBar`（`type="65646"`）的结构与属性名以 QGIS 4.4.1
//! `writeXml()` 实测为准：`style` 为可读字符串（`Single Box`、`Numeric`、
//! `Line Ticks Middle` 等），`mapUuid` 绑定地图项，`unitType`、
//! `unitLabelString`、`numSegments`、`segmentSizeMode`、`numUnitsPerSegment`
//! 与 `numMapUnitsPerScaleBarUnit` 写单位与分划。
//!
//! - **填充比例尺 / 比例尺线**：`unitType` 由 `esriUnits` 映射，`numSegments`
//!   写 Divisions。源单位为 `esriUnknownUnits`（按地图单位显示）时
//!   `IScaleBar::Division` 直接写为固定分划；其余单位下 Division 以地图单位
//!   保存，换算需要地图坐标系的单位，写出层拿不到，改按适应宽度交由 QGIS
//!   取整，并附诊断。
//! - **Numeric**：只显示地图比例 1:N，QGIS 不使用单位与分划属性；ArcMap
//!   ScaleText 的 Format、PageUnits、MapUnits、单位标签与 Separator 没有
//!   对应字段，只写绑定与几何。

use super::qgis_layout::{escape, item_uuid, linked_map_uuid, number, surround_position};
use crate::model::{ScaleBarItem, ScaleBarStyle};
use std::collections::HashMap;
use std::fmt::Write as _;

/// 写出布局比例尺项（QGIS `QgsLayoutItemScaleBar`，`type="65646"`）。
pub(super) fn write_scalebar(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    scalebar: &ScaleBarItem,
    index: usize,
    map_uuid_by_frame: &HashMap<usize, String>,
    page_height: Option<f64>,
) {
    let Some((x, y, width, height)) = surround_position(
        "比例尺",
        index,
        scalebar.x,
        scalebar.y,
        scalebar.width,
        scalebar.height,
        page_height,
        diagnostics,
    ) else {
        return;
    };
    let map_uuid = linked_map_uuid(
        scalebar.map_frame_index,
        "比例尺",
        index,
        map_uuid_by_frame,
        diagnostics,
    );
    write!(
        xml,
        "<LayoutItem type=\"65646\" uuid=\"{}\" position=\"{x},{y},mm\" \
         size=\"{width},{height},mm\" visibility=\"1\" style=\"{}\"",
        item_uuid(index),
        scalebar.style.qgis_style()
    )
    .unwrap();
    if let Some(map_uuid) = map_uuid {
        write!(xml, " mapUuid=\"{map_uuid}\"").unwrap();
    }
    if scalebar.style == ScaleBarStyle::Numeric {
        // Numeric 只显示地图比例 1:N，QGIS 不读单位与分划属性。
        xml.push_str("/>");
        return;
    }
    if let Some(divisions) = scalebar.divisions {
        write!(xml, " numSegments=\"{divisions}\"").unwrap();
    }
    if let Some(unit_label) = scalebar.unit_label.as_deref() {
        match escape(unit_label) {
            Ok(unit_label) => {
                write!(xml, " unitLabelString=\"{unit_label}\"").unwrap();
            }
            Err(reason) => diagnostics.push(format!(
                "layout-xml-invalid-char: 比例尺 {index} 的单位标签含 XML 1.0 不允许的字符，\
                 未写 unitLabelString（{reason}）"
            )),
        }
    }
    let valid_division = scalebar
        .division
        .filter(|division| division.is_finite() && *division > 0.0);
    // `esriUnknownUnits` 表示比例尺按地图单位显示（ArcObjects 公开约定，未由
    // 10.1 原生取证确认）；此时 Division 可直接作为固定分划写出。具体单位
    // 需要把地图单位换算成比例尺单位，写出层拿不到地图坐标系的单位，改用
    // 适应宽度由 QGIS 取整。
    let fixed_division = match scalebar.units.as_deref() {
        Some("esriUnknownUnits") => valid_division,
        _ => None,
    };
    let mut division_note = None;
    match scalebar.units.as_deref().and_then(esri_units_to_qgis) {
        Some(unit_type) => {
            write!(xml, " unitType=\"{unit_type}\"").unwrap();
            match fixed_division {
                Some(division) => write!(
                    xml,
                    " segmentSizeMode=\"0\" numUnitsPerSegment=\"{}\" \
                     numMapUnitsPerScaleBarUnit=\"1\"",
                    number(division)
                )
                .unwrap(),
                None => {
                    write!(xml, " segmentSizeMode=\"1\"").unwrap();
                    division_note = Some(if valid_division.is_some() {
                        format!(
                            "源分划长度 {}（地图单位）需按地图坐标系单位换算为单位 {unit_type}",
                            number(valid_division.unwrap_or_default())
                        )
                    } else {
                        "源分划长度未读到或不是有限正数".to_owned()
                    });
                }
            }
        }
        None => {
            let reason = match scalebar.units.as_deref() {
                Some(units) => format!("源单位 {units} 没有 QGIS 对应单位"),
                None => "源单位未读到".to_owned(),
            };
            diagnostics.push(format!(
                "layout-surround-partial: 比例尺 {index} 的{reason}，未写 unitType，\
                 QGIS 按米显示"
            ));
            write!(xml, " segmentSizeMode=\"1\"").unwrap();
            division_note = Some(if valid_division.is_some() {
                format!(
                    "源分划长度 {}（地图单位）需按地图坐标系单位换算",
                    number(valid_division.unwrap_or_default())
                )
            } else {
                "源分划长度未读到或不是有限正数".to_owned()
            });
        }
    }
    xml.push_str("/>");
    if let Some(reason) = division_note {
        diagnostics.push(format!(
            "layout-surround-partial: 比例尺 {index} 的{reason}，未写固定分划；按适应宽度\
             模式由 QGIS 取整分划值"
        ));
    }
}

/// `esriUnits` 名称 → QGIS `unitType` 编码。
///
/// 枚举值与名称来自 10.1 esriSystem.olb（`LoadTypeLibEx` 解析），
/// `unitType` 字符串来自 QGIS 4.4 `QgsLayoutItemScaleBar::writeXml()` 实测。
/// `esriPoints`/`esriYards`/`esriDecimeters` 在 QGIS 距离单位中没有对应项，返回 `None`。
fn esri_units_to_qgis(units: &str) -> Option<&'static str> {
    Some(match units {
        "esriUnknownUnits" => "unknown",
        "esriInches" => "in",
        "esriFeet" => "feet",
        "esriMiles" => "mi",
        "esriNauticalMiles" => "nautical",
        "esriMillimeters" => "mm",
        "esriCentimeters" => "cm",
        "esriMeters" => "meters",
        "esriKilometers" => "km",
        "esriDecimalDegrees" => "degrees",
        _ => return None,
    })
}
