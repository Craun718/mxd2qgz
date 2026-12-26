//! MapTitle、ScaleText、ScaleLine 到中间模型的投影。
//!
//! 只搬运已确认字段（证据与未解决问题见
//! `docs/mxd-layout-surrounds-20261226.md`）：
//!
//! - **MapTitle** → [`TextItem`]：共同前缀的名称字段就是标题文本。Map.dll
//!   10.1 的 Load `0x794426f0` 以 IPS 子对象（完整对象 +0xdc）调用共同前缀
//!   `0x794413d0`，后者把 String 读到 `this − 0xa0`（完整对象 +0x3c）；构造
//!   函数 `0x79442410` 在同一偏移装入默认标题资源，QueryBounds `0x794425c0`
//!   也按该字符串算宽度。MapTitle 体没有字体与颜色字段，写出层按无字体
//!   文本处理。
//! - **ScaleText**：`esriScaleTextStyleEnum` 的 Absolute（0）与 QGIS
//!   `Numeric` 比例尺同为显示地图比例 1:N，映射为 [`ScaleBarStyle::Numeric`]；
//!   Format、PageUnits、MapUnits、单位标签与 Separator 没有 QGIS 对应字段，
//!   不写出并附说明。Relative（1）/Custom（2）的格式语义未闭合，只保留诊断。
//! - **ScaleLine / SteppedScaleLine**：实现 IScaleBar，基类段与四个填充比例尺
//!   子类同构，按同一组字段取 Divisions/Units/UnitLabel/Division，映射为
//!   [`ScaleBarStyle::LineTicksMiddle`]。DivisionsBeforeZero、Subdivisions、
//!   刻度符号与标签位置未写出。

use super::layout_projection::{LayoutNote, Placement};
use crate::maps::map_surround_family::{
    MapTitleBody10_1, ScaleLineBody10_1, ScaleLineField10_1, ScaleTextBody10_1,
};
use crate::model::{LayoutItem, ScaleBarItem, ScaleBarStyle, TextItem};

/// `esriUnits` 枚举名（10.1 esriSystem.olb，`LoadTypeLibEx` 解析）；超出
/// 枚举范围返回 `None`。
pub(super) fn esri_units_name(value: i32) -> Option<&'static str> {
    Some(match value {
        0 => "esriUnknownUnits",
        1 => "esriInches",
        2 => "esriPoints",
        3 => "esriFeet",
        4 => "esriYards",
        5 => "esriMiles",
        6 => "esriNauticalMiles",
        7 => "esriMillimeters",
        8 => "esriCentimeters",
        9 => "esriMeters",
        10 => "esriKilometers",
        11 => "esriDecimalDegrees",
        12 => "esriDecimeters",
        13 => "esriUnitsLast",
        _ => return None,
    })
}

/// `esriScaleTextStyleEnum::esriScaleTextAbsolute`（esriCarto.olb 10.1 实测）。
const SCALE_TEXT_STYLE_ABSOLUTE: i32 = 0;

/// MapTitle → 文本项；名称取元素名称，文本取共同前缀的名称字段。
pub(super) fn project_map_title(
    title: &MapTitleBody10_1,
    name: String,
    placement: Placement,
    items: &mut Vec<LayoutItem>,
) {
    items.push(LayoutItem::Text(TextItem {
        name,
        text: title.common.name.clone(),
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        // MapTitle 体只有共同前缀，没有 TextSymbol；字体与颜色未投影。
        font: None,
        color: None,
    }));
}

/// ScaleText → Numeric 比例尺（仅 Absolute 样式）；其余样式只保留诊断。
pub(super) fn project_scale_text(
    key: u32,
    text: &ScaleTextBody10_1,
    name: String,
    placement: Placement,
    map_frame_index: Option<usize>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    match text.style() {
        Some(SCALE_TEXT_STYLE_ABSOLUTE) => {
            items.push(LayoutItem::ScaleBar(ScaleBarItem {
                name,
                x: placement.x,
                y: placement.y,
                width: placement.width,
                height: placement.height,
                map_frame_index,
                style: ScaleBarStyle::Numeric,
                // Numeric 样式只显示地图比例，不使用分划与单位。
                divisions: None,
                units: None,
                unit_label: None,
                division: None,
            }));
            notes.push(LayoutNote {
                key: Some(key),
                reason: "ScaleText 为 Absolute 样式，按 QGIS Numeric 比例尺写出；Format、\
                         PageUnits、MapUnits、单位标签与 Separator 没有 QGIS 对应字段，未写出"
                    .to_owned(),
            });
        }
        style => notes.push(LayoutNote {
            key: Some(key),
            reason: format!(
                "ScaleText 样式 {} 的格式语义未闭合，未投影到中间模型",
                style.map_or("未读到".to_owned(), |value| value.to_string())
            ),
        }),
    }
}

/// ScaleLine / SteppedScaleLine → 线刻度比例尺。
pub(super) fn project_scale_line(
    key: u32,
    line: &ScaleLineBody10_1,
    name: String,
    placement: Placement,
    map_frame_index: Option<usize>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    // 基类段与填充比例尺子类同构（docs/mxd-terra-nextpass-scale.md 的
    // IScaleBar getter 表）：base_shorts 首项是 Divisions，base_int_a 是
    // Units，base_string 是 UnitLabel。
    let divisions = raw_field::<6>(line, "base_shorts")
        .map(|bytes| u32::from(u16::from_le_bytes([bytes[0], bytes[1]])));
    let units_raw = raw_field::<4>(line, "base_int_a").map(i32::from_le_bytes);
    if let Some(raw) = units_raw.filter(|raw| esri_units_name(*raw).is_none()) {
        notes.push(LayoutNote {
            key: Some(key),
            reason: format!(
                "比例尺线 IScaleBar.Units 值 {raw} 不在 10.1 esriUnits 枚举中，单位未投影"
            ),
        });
    }
    items.push(LayoutItem::ScaleBar(ScaleBarItem {
        name,
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        map_frame_index,
        style: ScaleBarStyle::LineTicksMiddle,
        divisions,
        units: units_raw.and_then(esri_units_name).map(str::to_owned),
        unit_label: text_field(line, "base_string").map(str::to_owned),
        division: line.division(),
    }));
}

/// 从 ScaleLine 已消费字段中取定长原始标量。
fn raw_field<const N: usize>(line: &ScaleLineBody10_1, key: &str) -> Option<[u8; N]> {
    line.fields.iter().find_map(|field| match field {
        ScaleLineField10_1::Raw { name, bytes } if *name == key => bytes.as_slice().try_into().ok(),
        _ => None,
    })
}

/// 从 ScaleLine 已消费字段中取字符串。
fn text_field<'a>(line: &'a ScaleLineBody10_1, key: &str) -> Option<&'a str> {
    line.fields.iter().find_map(|field| match field {
        ScaleLineField10_1::Text { name, value } if *name == key => Some(value.as_str()),
        _ => None,
    })
}
