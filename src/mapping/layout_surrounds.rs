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
//!   不写出并附说明。Relative（1）/Custom（2）映射为带
//!   [`DynamicScaleText`] 的 [`TextItem`]，由写出层生成 QGIS 动态表达式文本项。
//! - **ScaleLine / SteppedScaleLine**：实现 IScaleBar，基类段与四个填充比例尺
//!   子类同构，按同一组字段取 Divisions/Units/UnitLabel/Division，映射为
//!   [`ScaleBarStyle::LineTicks`]。DivisionsBeforeZero、Subdivisions 与
//!   IScaleMarks 的 MarkPosition/MarkFrequency、两个刻度高度和三个
//!   ILineSymbol 槽进入 [`ScaleLineTicks`]；SteppedScaleLine 的 BarHeight
//!   作为阶梯横线纵向偏移进入模型，QGIS 4.4 无阶梯样式，写出层用它参与
//!   线刻度高度近似并保留诊断。

use super::layout_projection::{LayoutNote, Placement};
use super::style_projection::project_symbol;
use crate::maps::map_surround_family::{
    MapTitleBody10_1, ScaleLineBody10_1, ScaleLineField10_1, ScaleLineKind10_1, ScaleTextBody10_1,
    ScalebarSubclassBody10_1, SlotEntry10_1,
};
use crate::model::{
    BasicNumberFormat, DynamicScaleText, LayoutItem, NumericRoundingType, ScaleBarItem,
    ScaleBarLabels, ScaleBarSegments, ScaleBarStyle, ScaleLabelVerticalPlacement, ScaleLineTicks,
    ScaleTickPosition, Symbol, TextItem, UnitLabelPlacement,
};
use crate::objects::number_format::NumericFormatBody10_1;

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

/// `esriScaleTextStyleEnum`（esriCarto.olb 10.1 实测）。
const SCALE_TEXT_STYLE_ABSOLUTE: i32 = 0;
const SCALE_TEXT_STYLE_RELATIVE: i32 = 1;
const SCALE_TEXT_STYLE_CUSTOM: i32 = 2;

/// 线型 `esriUnits` 到米的精确 SI/国际英尺换算系数；未知单位、经纬度或
/// 枚举外值返回 `None`。
pub(super) fn meters_per_esri_unit(unit: i32) -> Option<f64> {
    Some(match unit {
        1 => 0.0254,        // esriInches
        2 => 0.0254 / 72.0, // esriPoints
        3 => 0.3048,        // esriFeet
        4 => 0.9144,        // esriYards
        5 => 1609.344,      // esriMiles
        6 => 1852.0,        // esriNauticalMiles
        7 => 0.001,         // esriMillimeters
        8 => 0.01,          // esriCentimeters
        9 => 1.0,           // esriMeters
        10 => 1000.0,       // esriKilometers
        12 => 0.1,          // esriDecimeters
        _ => return None,
    })
}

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
        dynamic_scale: None,
    }));
}

/// ScaleText → Numeric 比例尺（Absolute）或动态表达式文本项（Relative / Custom）。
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
                resolved_map_units: None,
                unit_label: None,
                division: None,
                labels: None,
            }));
            notes.push(LayoutNote {
                key: Some(key),
                reason: "ScaleText 为 Absolute 样式，按 QGIS Numeric 比例尺写出；Format、\
                         PageUnits、MapUnits、单位标签与 Separator 没有 QGIS 对应字段，未写出"
                    .to_owned(),
            });
        }
        Some(style @ (SCALE_TEXT_STYLE_RELATIVE | SCALE_TEXT_STYLE_CUSTOM)) => {
            project_relative_scale_text(
                key,
                text,
                style,
                name,
                placement,
                map_frame_index,
                items,
                notes,
            );
        }
        style => notes.push(LayoutNote {
            key: Some(key),
            reason: format!(
                "ScaleText 样式 {} 不在 10.1 已知枚举中，未投影到中间模型",
                style.map_or("未读到".to_owned(), |value| value.to_string())
            ),
        }),
    }
}

/// Relative（1）/ Custom（2）ScaleText → 带 [`DynamicScaleText`] 的文本项。
#[allow(clippy::too_many_arguments)]
fn project_relative_scale_text(
    key: u32,
    text: &ScaleTextBody10_1,
    style: i32,
    name: String,
    placement: Placement,
    map_frame_index: Option<usize>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let style_label = if style == SCALE_TEXT_STYLE_RELATIVE {
        "Relative"
    } else {
        "Custom"
    };
    let Some(frame_index) = map_frame_index else {
        notes.push(LayoutNote {
            key: Some(key),
            reason: format!(
                "ScaleText 为 {style_label}（{style}）样式，但未绑定数据框，无法生成动态比例表达式，未投影到中间模型"
            ),
        });
        return;
    };
    let (Some(page_units), Some(map_units)) = (text.page_units(), text.map_units()) else {
        notes.push(LayoutNote {
            key: Some(key),
            reason: format!(
                "ScaleText 为 {style_label}（{style}）样式，但 PageUnits/MapUnits 未读到，未投影到中间模型"
            ),
        });
        return;
    };
    let (Some(page_meters), Some(map_meters)) = (
        meters_per_esri_unit(page_units),
        meters_per_esri_unit(map_units),
    ) else {
        let page_name = esri_units_name(page_units).unwrap_or("未知枚举值");
        let map_name = esri_units_name(map_units).unwrap_or("未知枚举值");
        notes.push(LayoutNote {
            key: Some(key),
            reason: format!(
                "ScaleText 为 {style_label}（{style}）样式，单位换算不支持 \
                 （PageUnits={page_name}({page_units})，MapUnits={map_name}({map_units})），\
                 无法用固定比例系数表达，未投影到中间模型"
            ),
        });
        return;
    };
    let scale_factor = page_meters / map_meters;
    if !scale_factor.is_finite() || scale_factor <= 0.0 {
        notes.push(LayoutNote {
            key: Some(key),
            reason: format!(
                "ScaleText 为 {style_label}（{style}）样式，单位换算因子 {scale_factor} 无效，未投影到中间模型"
            ),
        });
        return;
    }
    let mut reasons = Vec::new();
    let decimals = extract_scale_text_decimals(text, &mut reasons);
    let page_unit_label = text.page_unit_label().unwrap_or_default().to_owned();
    let map_unit_label = text.map_unit_label().unwrap_or_default().to_owned();
    // 版本 <3 未序列化 Separator，10.1 内存默认值为 " = "（0x79455df0）。
    let separator = text.separator().unwrap_or(" = ").to_owned();
    if text.separator().is_none() {
        reasons.push("ScaleText 版本 <3 未存 Separator，按 10.1 默认值 \" = \" 写出".to_owned());
    }
    if !matches!(text.text_element, SlotEntry10_1::Null) {
        reasons.push("ScaleText 的 ITextElement 字体/颜色尚未投影，沿用文本项默认样式".to_owned());
    }
    items.push(LayoutItem::Text(TextItem {
        name,
        // 实际显示文本由写出层按 dynamic_scale 生成 QGIS 动态表达式。
        text: String::new(),
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        font: None,
        color: None,
        dynamic_scale: Some(DynamicScaleText {
            map_frame_index: Some(frame_index),
            page_unit_label,
            map_unit_label,
            separator,
            scale_factor,
            decimals,
        }),
    }));
    if !reasons.is_empty() {
        notes.push(LayoutNote {
            key: Some(key),
            reason: reasons.join("；"),
        });
    }
}

/// 从 ScaleText 的 `INumberFormat` 槽读取近似小数位数并收集未完整映射的细节诊断。
fn extract_scale_text_decimals(text: &ScaleTextBody10_1, reasons: &mut Vec<String>) -> Option<u32> {
    if text.other_number_format.is_some() {
        reasons.push(
            "ScaleText 的 INumberFormat 不是 NumericFormat 子类，未完整映射，按默认 2 位小数格式化"
                .to_owned(),
        );
        return None;
    }
    match &text.number_format {
        SlotEntry10_1::Body(numeric) => {
            let [rounding_option, rounding_value, align_option, align_width] = numeric.int32s;
            let [_use_sep, zero_pad, show_plus] = numeric.shorts;
            if rounding_option != 0 {
                reasons.push(format!(
                    "ScaleText NumericFormat.RoundingOption={rounding_option} 无法由 QGIS format_number 精确表达，\
                     仅近似使用 RoundingValue"
                ));
            }
            if align_option != 0 || align_width != 0 || zero_pad != 0 || show_plus != 0 {
                reasons.push(
                    "ScaleText NumericFormat 的 Alignment/ZeroPad/ShowPlusSign 未在 QGIS format_number 中表达"
                        .to_owned(),
                );
            }
            if rounding_value >= 0 {
                Some(rounding_value as u32)
            } else {
                reasons.push(format!(
                    "ScaleText NumericFormat.RoundingValue={rounding_value} 为负，按默认 2 位小数格式化"
                ));
                None
            }
        }
        SlotEntry10_1::Null => None,
        SlotEntry10_1::BackReference { .. } | SlotEntry10_1::Unsupported { .. } => {
            reasons.push(
                "ScaleText 的 INumberFormat 槽未内联为 NumericFormat，按默认 2 位小数格式化"
                    .to_owned(),
            );
            None
        }
    }
}

/// 填充比例尺子类（Hollow/SingleDivision/Alternating/DoubleAlternating）
/// → `Bar` 比例尺。
///
/// 基类段与 ScaleLine 同构：`base_shorts` 依次是 Divisions、
/// DivisionsBeforeZero、Subdivisions；`DivisionsBeforeZero` 与 `Subdivisions`
/// 按 10.1 putter 与 IScaleMarks.MarkFrequency 走同一裁决。
#[allow(clippy::too_many_arguments)]
pub(super) fn project_scalebar_subclass(
    key: u32,
    body: &ScalebarSubclassBody10_1,
    name: String,
    placement: Placement,
    map_frame_index: Option<usize>,
    map_crs: Option<&crate::model::CoordinateSystem>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let mut reasons = Vec::new();
    let divisions = u32::from(body.base_shorts[0]);
    let before_zero =
        project_divisions_before_zero(body.base_shorts[1] as i16, divisions, &mut reasons);
    let raw_subdivisions = body.base_shorts[2] as i16;
    let subdivisions = match body.scale_mark_properties() {
        Some(marks) => project_subdivisions(
            marks.mark_frequency,
            Some(raw_subdivisions),
            before_zero,
            &mut reasons,
        ),
        None => {
            reasons.push(
                "填充比例尺刻度尾段未读完，IScaleMarks.MarkFrequency 不可用，\
                 Subdivisions 未裁决，按不细分写出"
                    .to_owned(),
            );
            None
        }
    };
    let units = esri_units_name(body.base_int32_a).map(str::to_owned);
    if units.is_none() {
        reasons.push(format!(
            "比例尺 IScaleBar.Units 值 {} 不在 10.1 esriUnits 枚举中，单位未投影",
            body.base_int32_a
        ));
    }
    let resolved_map_units = resolve_unknown_map_units(
        Some(body.base_int32_a),
        map_frame_index,
        map_crs,
        &mut reasons,
    );
    let labels = project_scale_bar_labels(
        body.base_int32_b,
        Some(body.base_double_b),
        body.base_int32_c,
        body.base_int32_d,
        body.base_double_c,
        &body.number_format,
        body.other_number_format.is_some(),
        &mut reasons,
    );
    items.push(LayoutItem::ScaleBar(ScaleBarItem {
        name,
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        map_frame_index,
        style: ScaleBarStyle::Bar(ScaleBarSegments {
            divisions_before_zero: Some(before_zero),
            subdivisions,
        }),
        divisions: Some(divisions),
        units,
        resolved_map_units,
        unit_label: Some(body.base_number_string.clone()),
        division: body.division(),
        labels,
    }));
    if !reasons.is_empty() {
        notes.push(LayoutNote {
            key: Some(key),
            reason: reasons.join("；"),
        });
    }
}

/// ScaleLine / SteppedScaleLine → 线刻度比例尺。
///
/// 基类段与填充比例尺子类同构（`docs/mxd-layout-surrounds-20261226.md`
/// 第三节的 IScaleBar getter 表）：`base_shorts` 依次是 Divisions、
/// DivisionsBeforeZero、Subdivisions 三个 short（Map.dll 10.1 getter
/// `0x7944f9d0` / `0x7944fa50` / `0x793a1070`），`base_int_a` 是 Units，
/// `base_string` 是 UnitLabel。刻度尾段依次是横线、DivisionMarkSymbol、
/// SubdivisionMarkSymbol 三个 ILineSymbol 槽、两个高度与 MarkPosition /
/// MarkFrequency；裁决依据见同一记录的第三、五节。
#[allow(clippy::too_many_arguments)]
pub(super) fn project_scale_line(
    key: u32,
    line: &ScaleLineBody10_1,
    name: String,
    placement: Placement,
    map_frame_index: Option<usize>,
    map_crs: Option<&crate::model::CoordinateSystem>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let mut reasons = Vec::new();
    let stepped = line.kind == ScaleLineKind10_1::SteppedScaleLine;
    let mut tick_reasons = Vec::new();
    let (divisions, before_zero, raw_subdivisions) = match raw_field::<6>(line, "base_shorts") {
        Some(bytes) => {
            let divisions = u32::from(u16::from_le_bytes([bytes[0], bytes[1]]));
            let before_zero = project_divisions_before_zero(
                i16::from_le_bytes([bytes[2], bytes[3]]),
                divisions,
                &mut tick_reasons,
            );
            (
                Some(divisions),
                Some(before_zero),
                Some(i16::from_le_bytes([bytes[4], bytes[5]])),
            )
        }
        None => {
            reasons
                .push("基类段的 Divisions、DivisionsBeforeZero 与 Subdivisions 未读到".to_owned());
            (None, None, None)
        }
    };
    let units_raw = raw_field::<4>(line, "base_int_a").map(i32::from_le_bytes);
    if let Some(raw) = units_raw.filter(|raw| esri_units_name(*raw).is_none()) {
        reasons.push(format!(
            "IScaleBar.Units 值 {raw} 不在 10.1 esriUnits 枚举中，单位未投影"
        ));
    }
    let resolved_map_units =
        resolve_unknown_map_units(units_raw, map_frame_index, map_crs, &mut reasons);
    let marks = line.scale_mark_properties();
    let stepped_mark_frequency = marks
        .as_ref()
        .filter(|marks| {
            stepped && (marks.mark_frequency == 0 || (0..=4).contains(&marks.mark_position))
        })
        .map(|marks| marks.mark_frequency);
    let (position, subdivisions, heights, symbols) = match marks {
        Some(marks) => {
            let position = project_mark_position(marks.mark_position, &mut tick_reasons);
            let subdivisions = project_subdivisions(
                marks.mark_frequency,
                raw_subdivisions,
                before_zero.unwrap_or_default(),
                &mut tick_reasons,
            );
            let heights = [
                project_mark_height(
                    marks.division_mark_height,
                    "DivisionMarkHeight",
                    &mut reasons,
                ),
                project_mark_height(
                    marks.subdivision_mark_height,
                    "SubdivisionMarkHeight",
                    &mut reasons,
                ),
            ];
            (
                position,
                subdivisions,
                heights,
                project_line_symbols(line, &mut reasons),
            )
        }
        None => {
            // 装饰框读取器对未读完的体整体拒绝，这里只是防御：按居中、
            // 不细分且不带刻度符号写出，并说明未知范围。
            reasons.push(
                "刻度尾段未读完，IScaleMarks 的 MarkPosition、MarkFrequency、两个刻度高度\
                 与刻度符号未投影，按 Middle 且不细分写出"
                    .to_owned(),
            );
            (
                ScaleTickPosition::Middle,
                None,
                [None, None],
                [None, None, None],
            )
        }
    };
    if stepped {
        reasons.extend(
            tick_reasons
                .into_iter()
                .map(|reason| format!("线刻度回退时：{reason}")),
        );
    } else {
        reasons.extend(tick_reasons);
    }
    let bar_height = if stepped {
        project_stepped_bar_height(line.stepped_bar_height(), &mut reasons)
    } else {
        None
    };
    let [division_mark_height, subdivision_mark_height] = heights;
    let [line_symbol, division_mark_symbol, subdivision_mark_symbol] = symbols;
    let unit_label_pos = raw_field::<4>(line, "base_int_b").map(i32::from_le_bytes);
    let unit_label_gap = raw_field::<8>(line, "base_double_b").map(f64::from_le_bytes);
    let label_frequency = raw_field::<4>(line, "base_int_c").map(i32::from_le_bytes);
    let label_position = raw_field::<4>(line, "base_int_d").map(i32::from_le_bytes);
    let label_gap = raw_field::<8>(line, "base_double_c").map(f64::from_le_bytes);
    let (number_format_slot, has_other_number_format) = scale_line_number_format(line);
    let labels = unit_label_pos.map(|pos| {
        project_scale_bar_labels(
            pos,
            unit_label_gap,
            label_frequency,
            label_position,
            label_gap,
            number_format_slot,
            has_other_number_format,
            &mut reasons,
        )
    });
    items.push(LayoutItem::ScaleBar(ScaleBarItem {
        name,
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        map_frame_index,
        style: ScaleBarStyle::LineTicks(ScaleLineTicks {
            stepped,
            stepped_subdivisions: raw_subdivisions.filter(|_| stepped),
            stepped_mark_frequency,
            position,
            divisions_before_zero: before_zero,
            subdivisions,
            division_mark_height,
            subdivision_mark_height,
            bar_height,
            line_symbol,
            division_mark_symbol,
            subdivision_mark_symbol,
        }),
        divisions,
        units: units_raw.and_then(esri_units_name).map(str::to_owned),
        resolved_map_units,
        unit_label: text_field(line, "base_string").map(str::to_owned),
        division: line.division(),
        labels: labels.flatten(),
    }));
    if !reasons.is_empty() {
        notes.push(LayoutNote {
            key: Some(key),
            reason: reasons.join("；"),
        });
    }
}

/// `IScaleBar::Units == esriUnknownUnits`（0）时，按 10.1 绑定地图语义
/// （`Map.dll` `0x7944ca20`，取 `IMap->vtable[+0x3c]` 回写自身单位字段）
/// 尝试从绑定数据框坐标系解析具体 `esriUnits` 名称。
fn resolve_unknown_map_units(
    units_raw: Option<i32>,
    map_frame_index: Option<usize>,
    map_crs: Option<&crate::model::CoordinateSystem>,
    reasons: &mut Vec<String>,
) -> Option<String> {
    if units_raw != Some(0) {
        return None;
    }
    if map_frame_index.is_none() {
        reasons.push(
            "IScaleBar.Units 为 esriUnknownUnits（0），未绑定数据框，无法按 10.1 绑定语义\
             （Map.dll 0x7944ca20）解析地图单位，保留 esriUnknownUnits"
                .to_owned(),
        );
        return None;
    }
    match map_crs.and_then(super::crs::esri_unit_from_crs) {
        Some(unit) => {
            reasons.push(format!(
                "IScaleBar.Units 为 esriUnknownUnits（0），已按 10.1 绑定地图语义\
                 （Map.dll 0x7944ca20，IMap->vtable[+0x3c]）解析为地图坐标系单位 {unit}\
                 （静态取证，未由 10.1 运行取证确认）"
            ));
            Some(unit.to_owned())
        }
        None => {
            reasons.push(
                "IScaleBar.Units 为 esriUnknownUnits（0），绑定数据框坐标系单位未知或不支持，\
                 无法解析为具体 esriUnits，保留 esriUnknownUnits"
                    .to_owned(),
            );
            None
        }
    }
}

/// 保留有效 BarHeight（磅）；零高仍可用于原线刻度回退。
fn project_stepped_bar_height(value: Option<f64>, reasons: &mut Vec<String>) -> Option<f64> {
    match value {
        Some(height) if height.is_finite() && height >= 0.0 => Some(height),
        Some(height) => {
            reasons.push(format!(
                "SteppedScaleLine 的 IScaleBar.BarHeight 源值 {height} 不是有限非负数，\
                 未写出且不参与 height 近似"
            ));
            None
        }
        None => {
            reasons.push("SteppedScaleLine 的 BarHeight 未读到，不参与 height 近似".to_owned());
            None
        }
    }
}

/// IScaleBar.DivisionsBeforeZero：10.1 `put_DivisionsBeforeZero`（Map.dll
/// `0x7944fa80`）把负值钳为 0 后保存，这里按同一规则取值。
fn project_divisions_before_zero(raw: i16, divisions: u32, reasons: &mut Vec<String>) -> u16 {
    if raw < 0 {
        reasons.push(format!(
            "DivisionsBeforeZero 源值 {raw} 为负，按 10.1 put_DivisionsBeforeZero\
             （Map.dll 0x7944fa80）钳为 0"
        ));
        return 0;
    }
    let raw = raw as u16;
    if u32::from(raw) > divisions {
        reasons.push(format!(
            "DivisionsBeforeZero {raw} 大于 Divisions {divisions}，零点右侧没有段，\
             QGIS numSegments 饱和为 0"
        ));
    } else if raw > 0 {
        // 10.1 刻度绘制 0x79454730 对全部 Divisions 段按同一段长画分划刻度；
        // QGIS 把 numSegmentsLeft 段各画成半段宽，且只细分右侧各段。
        reasons.push(format!(
            "零点左侧 {raw} 段：QGIS 画成半段宽且不细分，10.1 对全部 Divisions 段等宽"
        ));
    }
    raw
}

/// IScaleMarks.MarkPosition → 刻度方向。10.1 单刻度绘制（Map.dll `0x79454540`）：
/// 0 与 3 从基线画到基线 + h，1 与 4 从基线 − h 画到基线，2 以基线为中心画
/// ±h/2。按页面 +y 向上的 ArcObjects 约定，0/3 为向上、1/4 为向下、2 为居中；
/// 该方向约定未由 10.1 运行取证确认。
fn project_mark_position(raw: i32, reasons: &mut Vec<String>) -> ScaleTickPosition {
    let position = match raw {
        0 | 3 => ScaleTickPosition::Up,
        1 | 4 => ScaleTickPosition::Down,
        2 => ScaleTickPosition::Middle,
        _ => {
            reasons.push(format!(
                "IScaleMarks.MarkPosition 值 {raw} 不在 10.1 枚举中，按 Middle 写出"
            ));
            ScaleTickPosition::Middle
        }
    };
    if position != ScaleTickPosition::Middle {
        reasons.push(format!(
            "MarkPosition {raw} 按页面 +y 向上的约定映射为 QGIS {}，未由 10.1 运行取证确认",
            position.qgis_style()
        ));
    }
    position
}

/// 按 IScaleMarks.MarkFrequency 裁决 Subdivisions（10.1 刻度绘制 Map.dll
/// `0x79454730`）。0 不画任何刻度；1/2 只画起点、零点与终点；其余先从 0 到
/// Divisions × 段长逐段画分划刻度，再按频率细分：4 只在首段中点画一条（不读
/// Subdivisions），5 只细分首段，6 细分零点左右全部 Divisions 段；5/6 要求
/// Subdivisions ≥ 2。QGIS `numSubdivisions` 只细分零点右侧各段，每段画 N − 1 条。
fn project_subdivisions(
    frequency: i32,
    subdivisions: Option<i16>,
    before_zero: u16,
    reasons: &mut Vec<String>,
) -> Option<u16> {
    let Some(subdivisions) = subdivisions else {
        return None;
    };
    // 负值在 10.1 按有符号 short 比较，5/6 分支都不画细分刻度，与 0 同义。
    let count = u16::try_from(subdivisions).unwrap_or(0);
    let (count, reason): (u16, Option<String>) = match frequency {
        0 => (
            0,
            Some(
                "IScaleMarks.MarkFrequency 为 0（None），10.1 不画任何刻度；\
                 QGIS 线刻度样式仍画分划刻度"
                    .to_owned(),
            ),
        ),
        1 | 2 => (
            0,
            Some(format!(
                "MarkFrequency {frequency}（One / MajorDivisions）在 10.1 只画起点、零点与\
                 终点刻度；QGIS 每段画分划刻度"
            )),
        ),
        3 => (0, None),
        4 => (
            2,
            Some(
                "MarkFrequency 4（DivisionsAndFirstMidpoint）在 10.1 只在首段中点画一条\
                 细分刻度；QGIS 零点右侧每段的中点各画一条"
                    .to_owned(),
            ),
        ),
        5 if count >= 2 => (
            count,
            Some(
                "MarkFrequency 5（DivisionsAndFirstSubdivisions）在 10.1 只细分首段；\
                 QGIS 细分零点右侧每段"
                    .to_owned(),
            ),
        ),
        6 if count >= 2 => (
            count,
            (before_zero > 0).then(|| {
                "MarkFrequency 6（DivisionsAndSubdivisions）在 10.1 对零点左侧各段也细分；\
                 QGIS 不细分左段"
                    .to_owned()
            }),
        ),
        5 | 6 => (0, None),
        other => (
            0,
            Some(format!(
                "MarkFrequency {other} 不在 10.1 esriScaleBarMarkFrequency 枚举中，\
                 10.1 只画分划刻度，未写细分刻度"
            )),
        ),
    };
    reasons.extend(reason);
    Some(count)
}

/// IScaleMarks 刻度高度（磅）：只保留有限非负值；负值与非数在 10.1 绘制中
/// 没有可比的页面含义，不写出并说明。
fn project_mark_height(value: f64, label: &str, reasons: &mut Vec<String>) -> Option<f64> {
    if value.is_finite() && value >= 0.0 {
        return Some(value);
    }
    reasons.push(format!(
        "IScaleMarks.{label} 源值 {value} 不是有限非负数，未写出"
    ));
    None
}

/// ScaleLine 尾段的三个 ILineSymbol 槽按流序依次是横线、DivisionMarkSymbol 与
/// SubdivisionMarkSymbol（Load `0x794537f0`）；读取在某槽停止时只保留前缀。
fn project_line_symbols(
    line: &ScaleLineBody10_1,
    reasons: &mut Vec<String>,
) -> [Option<Symbol>; 3] {
    const LABELS: [&str; 3] = ["横线", "分划刻度", "细分刻度"];
    let mut symbols = [None, None, None];
    for (slot, (label, symbol)) in line
        .fields
        .iter()
        .filter_map(|field| match field {
            ScaleLineField10_1::LineSymbol(slot) => Some(slot),
            _ => None,
        })
        .zip(LABELS.iter().zip(symbols.iter_mut()))
    {
        let mut symbol_notes = Vec::new();
        *symbol = project_symbol(slot, &mut symbol_notes);
        if !symbol_notes.is_empty() {
            reasons.push(format!(
                "比例尺线{label}符号未完整投影：{}",
                symbol_notes.join("；")
            ));
        }
    }
    symbols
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

/// 从 ScaleLine 已消费字段中提取 `INumberFormat` 槽。
fn scale_line_number_format(
    line: &ScaleLineBody10_1,
) -> (&SlotEntry10_1<NumericFormatBody10_1>, bool) {
    let mut slot = &SlotEntry10_1::Null;
    let mut has_other = false;
    for field in &line.fields {
        match field {
            ScaleLineField10_1::NumberFormat(entry) => slot = entry,
            ScaleLineField10_1::OtherNumberFormat(_) => has_other = true,
            _ => {}
        }
    }
    (slot, has_other)
}

/// 投影 `IScaleBar` 剩余标签属性与 `INumberFormat`（`Scalebar` 子类与 `ScaleLine` 共用）。
#[allow(clippy::too_many_arguments)]
fn project_scale_bar_labels(
    unit_label_position: i32,
    unit_label_gap: Option<f64>,
    label_frequency: Option<i32>,
    label_position: Option<i32>,
    label_gap: Option<f64>,
    number_format: &SlotEntry10_1<NumericFormatBody10_1>,
    has_other_number_format: bool,
    reasons: &mut Vec<String>,
) -> Option<ScaleBarLabels> {
    let unit_label_placement = project_unit_label_position(unit_label_position, reasons);
    if let Some(gap) = unit_label_gap
        && (gap != 0.0 || !gap.is_finite())
    {
        reasons.push(format!(
            "IScaleBar.UnitLabelGap ({gap} pt) 没有 QGIS 独立属性（单位标签与距离标签共用 labelBarSpace），未单独写出"
        ));
    }
    if let Some(freq) = label_frequency
        && freq != 3
    {
        // 10.1 esriScaleBarFrequency 0..6；3 = esriScaleBarDivisions 最接近 QGIS 默认。
        reasons.push(format!(
            "IScaleBar.LabelFrequency ({freq}) 在 QGIS 4.4.1 中无对应属性（始终标注主分划边界/段），未写出"
        ));
    }
    let label_vertical_placement = project_label_vertical_placement(label_position, reasons);
    let label_bar_space_pt = project_label_gap(label_gap, reasons);
    let numeric_format = project_numeric_format(number_format, has_other_number_format, reasons);
    let labels = ScaleBarLabels {
        unit_label_placement,
        label_vertical_placement,
        label_bar_space_pt,
        numeric_format,
    };
    (labels.unit_label_placement.is_some()
        || labels.label_vertical_placement.is_some()
        || labels.label_bar_space_pt.is_some()
        || labels.numeric_format.is_some())
    .then_some(labels)
}

/// 10.1 `esriScaleBarPos`（`carto.tlb` TypeInfo `[675]`，0..13）→ [`UnitLabelPlacement`]。
fn project_unit_label_position(raw: i32, reasons: &mut Vec<String>) -> Option<UnitLabelPlacement> {
    let placement = match raw {
        0 => UnitLabelPlacement::Above,
        1 => UnitLabelPlacement::BeforeLabels,
        2 => UnitLabelPlacement::AfterLabels,
        3 => UnitLabelPlacement::BeforeBar,
        4 => UnitLabelPlacement::AfterBar,
        5 => UnitLabelPlacement::Below,
        6 => UnitLabelPlacement::AboveLeft,
        7 => UnitLabelPlacement::AboveRight,
        8 => UnitLabelPlacement::AboveEnds,
        9 => UnitLabelPlacement::BeforeAndAfterLabels,
        10 => UnitLabelPlacement::BeforeAndAfterBar,
        11 => UnitLabelPlacement::BelowLeft,
        12 => UnitLabelPlacement::BelowRight,
        13 => UnitLabelPlacement::BelowEnds,
        other => {
            reasons.push(format!(
                "IScaleBar.UnitLabelPosition 值 {other} 不在 10.1 esriScaleBarPos 枚举（0..13）中，未写出"
            ));
            return None;
        }
    };
    Some(placement)
}

/// 10.1 `esriVertPosEnum`（`carto.tlb` TypeInfo `[623]`，0..4）→ [`ScaleLabelVerticalPlacement`]。
fn project_label_vertical_placement(
    raw: Option<i32>,
    reasons: &mut Vec<String>,
) -> Option<ScaleLabelVerticalPlacement> {
    match raw? {
        0 | 1 => Some(ScaleLabelVerticalPlacement::Above),
        3 | 4 => Some(ScaleLabelVerticalPlacement::Below),
        2 => {
            reasons.push(
                "IScaleBar.LabelPosition 为 2（esriOn），QGIS labelVerticalPlacement 无垂直居中叠加对应，回退为 AboveSegment"
                    .to_owned(),
            );
            Some(ScaleLabelVerticalPlacement::Above)
        }
        other => {
            reasons.push(format!(
                "IScaleBar.LabelPosition 值 {other} 不在 10.1 esriVertPosEnum 枚举（0..4）中，未写出"
            ));
            None
        }
    }
}

/// `IScaleBar.LabelGap`（磅 `pt`）：仅保留有限非负值；负值或 NaN/Inf 不写并诊断。
fn project_label_gap(raw: Option<f64>, reasons: &mut Vec<String>) -> Option<f64> {
    let value = raw?;
    if value.is_finite() && value >= 0.0 {
        return Some(value);
    }
    reasons.push(format!(
        "IScaleBar.LabelGap 源值 {value} 不是有限非负数，未写出"
    ));
    None
}

/// `INumberFormat` 槽 → [`BasicNumberFormat`]（一期仅支持 `NumericFormat`）。
fn project_numeric_format(
    slot: &SlotEntry10_1<NumericFormatBody10_1>,
    has_other: bool,
    reasons: &mut Vec<String>,
) -> Option<BasicNumberFormat> {
    if has_other {
        reasons.push(
            "比例尺的 INumberFormat 不是 NumericFormat 子类，未映射到 <numericFormat id=\"basic\">"
                .to_owned(),
        );
        return None;
    }
    match slot {
        SlotEntry10_1::Body(numeric) => {
            let [rounding_option, rounding_value, align_option, align_width] = numeric.int32s;
            let [use_sep, zero_pad, show_plus] = numeric.shorts;
            let rounding_type = match rounding_option {
                0 => NumericRoundingType::DecimalPlaces,
                1 => NumericRoundingType::SignificantFigures,
                other => {
                    reasons.push(format!(
                        "比例尺 NumericFormat.RoundingOption={other} 不在 10.1 esriRoundingOptionEnum（0/1）中，按 DecimalPlaces 写出"
                    ));
                    NumericRoundingType::DecimalPlaces
                }
            };
            let decimals = if rounding_value >= 0 {
                rounding_value as u32
            } else {
                reasons.push(format!(
                    "比例尺 NumericFormat.RoundingValue={rounding_value} 为负，钳为 0"
                ));
                0
            };
            if zero_pad != 0 {
                reasons.push(
                    "比例尺 NumericFormat.ZeroPad 与 QGIS show_trailing_zeros 语义近似".to_owned(),
                );
            }
            if align_option != 0 || align_width != 0 {
                reasons.push(format!(
                    "比例尺 NumericFormat 的 AlignmentOption={align_option}/AlignmentWidth={align_width} 在 QGIS 中无对应，已忽略"
                ));
            }
            Some(BasicNumberFormat {
                decimals,
                rounding_type,
                show_thousand_separator: use_sep != 0,
                show_trailing_zeros: zero_pad != 0,
                show_plus: show_plus != 0,
            })
        }
        SlotEntry10_1::Null => None,
        SlotEntry10_1::BackReference { .. } | SlotEntry10_1::Unsupported { .. } => {
            reasons.push(
                "比例尺的 INumberFormat 槽未内联为 NumericFormat，未映射到 <numericFormat id=\"basic\">"
                    .to_owned(),
            );
            None
        }
    }
}
