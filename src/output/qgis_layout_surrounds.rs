//! 布局比例尺的写出：填充比例尺子类、ScaleLine / SteppedScaleLine 与
//! ScaleText 的 Numeric 样式。
//!
//! `QgsLayoutItemScaleBar`（`type="65646"`）的结构与属性名以 QGIS 4.4.1
//! `writeXml()` 实测为准：`style` 为样式 ID（`Single Box`、`Numeric`、
//! `Line Ticks Up/Down/Middle`、`stepped` 等），`mapUuid` 绑定地图项，`unitType`、
//! `unitLabelString`、`numSegments`、`segmentSizeMode`、`numUnitsPerSegment`
//! 与 `numMapUnitsPerScaleBarUnit` 写单位与分划；线刻度样式另写
//! `numSegmentsLeft`、`numSubdivisions`、`height`、`subdivisionsHeight` 与
//! `<lineSymbol>`、`<divisionLineSymbol>`、`<subdivisionLineSymbol>` 子元素。
//!
//! - **填充比例尺 / 比例尺线**：`unitType` 由 `esriUnits` 映射，`numSegments`
//!   写 Divisions（线刻度拆成零点右侧段数与左侧段数）。10.1 `Map.dll`
//!   `0x7944bea0` 显示段长计算为
//!   `ConvertUnits(obj+0xf0, obj+0x100, 1 /* esriInches */) / map_scale * 72.0`，
//!   证明 `IScaleBar::Division` 以 `IScaleBar::Units` 保存，而非 `Map.Units`
//!   （`0x7944f920` `get_Division` 在 v4+ 且 `full+0x180 != 0.0` 时优先返回
//!   `full+0x180`，读取层 `division()` 已按此规则取值；`0x7944fb40`
//!   `put_Units` 会同时调 `AsString(new_unit, true)` 刷新 `UnitLabel`，写出层
//!   保留 MXD 已序列化的 `unit_label`）。PyQGIS 4.4.1 实测在 `segmentSizeMode="0"`、
//!   `numMapUnitsPerScaleBarUnit="1"` 且 `unitType` 已设置时，QGIS 直接按
//!   `unitType` 解释 `numUnitsPerSegment`。因此只要成功映射到 QGIS `unitType`
//!   且 `Division` 为有限正数，即直接写出固定分划；单位无法映射或分划无效时
//!   退回适应宽度交由 QGIS 取整，并附诊断。
//! - **Numeric**：只显示地图比例 1:N，QGIS 不使用单位与分划属性；ArcMap
//!   ScaleText 的 Format、PageUnits、MapUnits、单位标签与 Separator 没有
//!   对应字段，只写绑定与几何。

use super::qgis_layout::{escape, item_uuid, linked_map_uuid, number, surround_position};
use crate::model::{BasicNumberFormat, ScaleBarItem, ScaleBarStyle, ScaleLineTicks};
use crate::output::qgis_symbols::{
    ImageRegistry, SymbolDimension, symbol_dimension, symbol_xml_with_images,
};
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
    images: &mut ImageRegistry,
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
    let valid_division = scalebar
        .division
        .filter(|division| division.is_finite() && *division > 0.0);
    let effective_units = match scalebar.units.as_deref() {
        Some("esriUnknownUnits") => scalebar
            .resolved_map_units
            .as_deref()
            .or(Some("esriUnknownUnits")),
        other => other,
    };
    let unit_type = effective_units.and_then(esri_units_to_qgis);
    let stepped = if let ScaleBarStyle::LineTicks(ticks) = &scalebar.style
        && ticks.stepped
    {
        let display = stepped_geometry(ticks, scalebar.divisions).and_then(|geometry| {
            if map_uuid.is_none()
                || valid_division.is_none()
                || matches!(unit_type, None | Some("unknown"))
            {
                return Err("缺少地图绑定、有效分划长度或可用距离单位");
            }
            Ok(geometry)
        });
        match display {
            Ok(geometry) => {
                diagnostics.push(format!(
                    "layout-surround-partial: 比例尺 {index} 的 SteppedScaleLine 使用 QGIS 阶梯样式，\
                     该样式不绘制 IScaleMarks 的独立分划和细分刻度"
                ));
                Some(geometry)
            }
            Err(reason) => {
                diagnostics.push(format!(
                    "layout-surround-partial: 比例尺 {index} 的 SteppedScaleLine 按线刻度近似写出：{reason}，\
                     有效 BarHeight 与 DivisionMarkHeight 取较大值作为 height"
                ));
                None
            }
        }
    } else {
        None
    };
    let style = if stepped.is_some() {
        "stepped"
    } else {
        scalebar.style.qgis_style()
    };
    write!(
        xml,
        "<LayoutItem type=\"65646\" uuid=\"{}\" position=\"{x},{y},mm\" \
         size=\"{width},{height},mm\" visibility=\"1\" style=\"{style}\"",
        item_uuid(index)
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
    let ticks = match &scalebar.style {
        ScaleBarStyle::LineTicks(ticks) => {
            if let Some((left, right, height)) = stepped {
                write!(
                    xml,
                    " numSegments=\"{right}\" numSegmentsLeft=\"{left}\" height=\"{height}\""
                )
                .unwrap();
            } else {
                write_line_ticks(xml, diagnostics, ticks, scalebar.divisions, index);
            }
            Some(ticks)
        }
        ScaleBarStyle::Bar(segments) => {
            write_segments(
                xml,
                diagnostics,
                scalebar.divisions,
                segments.divisions_before_zero,
                segments.subdivisions,
                index,
            );
            None
        }
        ScaleBarStyle::Numeric => None,
    };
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
    // 10.1 `Map.dll` `0x7944bea0` 用 `ConvertUnits(Division, Units, esriInches)`
    // 计算页面段长，证明 `IScaleBar::Division` 以 `IScaleBar::Units` 保存。
    // `esriUnknownUnits`（0）在绑定地图时（`0x7944ca20`）取 `IMap->vtable[+0x3c]`
    // 回写自身单位字段（不改 Division）；若投影层已解析出具体单位，优先写出
    // 对应的 unitType。`0x7944fb40`（`put_Units`）会调 `AsString` 刷新
    // UnitLabel，此处保留 MXD 已序列化的 `unit_label`。
    // PyQGIS 4.4.1 实测 `segmentSizeMode="0"` + `numMapUnitsPerScaleBarUnit="1"`
    // 时 `numUnitsPerSegment` 直接按 `unitType` 解释，因此所有成功映射 `unitType`
    // 且 Division 为有限正数的比例尺均写出固定分划。
    let mut division_note = None;
    match unit_type {
        Some(unit_type) => {
            write!(xml, " unitType=\"{unit_type}\"").unwrap();
            match valid_division {
                Some(division) => write!(
                    xml,
                    " segmentSizeMode=\"0\" numUnitsPerSegment=\"{}\" \
                     numMapUnitsPerScaleBarUnit=\"1\"",
                    number(division)
                )
                .unwrap(),
                None => {
                    write!(xml, " segmentSizeMode=\"1\"").unwrap();
                    division_note = Some("源分划长度未读到或不是有限正数".to_owned());
                }
            }
        }
        None => {
            let reason = match (
                scalebar.units.as_deref(),
                scalebar.resolved_map_units.as_deref(),
            ) {
                (Some("esriUnknownUnits"), Some(resolved)) => format!(
                    "源单位 esriUnknownUnits 解析为地图单位 {resolved}，但 QGIS 没有对应 unitType"
                ),
                (Some(units), _) => format!("源单位 {units} 没有 QGIS 对应单位"),
                (None, _) => "源单位未读到".to_owned(),
            };
            diagnostics.push(format!(
                "layout-surround-partial: 比例尺 {index} 的{reason}，未写 unitType，\
                 QGIS 按米显示"
            ));
            write!(xml, " segmentSizeMode=\"1\"").unwrap();
            division_note = Some(if let Some(division) = valid_division {
                format!(
                    "源分划长度 {}（按源单位保存）因源单位无法映射到 QGIS unitType",
                    number(division)
                )
            } else {
                "源分划长度未读到或不是有限正数".to_owned()
            });
        }
    }
    if let Some(labels) = &scalebar.labels {
        if let Some(placement) = labels.unit_label_placement {
            write!(xml, " unitLabelPlacement=\"{}\"", placement.qgis_flag()).unwrap();
        }
        if let Some(vertical) = labels.label_vertical_placement {
            write!(xml, " labelVerticalPlacement=\"{}\"", vertical.qgis_value()).unwrap();
        }
        if let Some(gap_pt) = labels.label_bar_space_pt {
            write!(xml, " labelBarSpace=\"{}\"", number(gap_pt * 25.4 / 72.0)).unwrap();
        }
    }
    let numeric_format = scalebar
        .labels
        .as_ref()
        .and_then(|labels| labels.numeric_format);
    if ticks.is_some() || numeric_format.is_some() {
        xml.push('>');
        if let Some(numeric) = numeric_format {
            write_numeric_format(xml, numeric);
        }
        if let Some(ticks) = ticks {
            write_line_symbols(xml, diagnostics, ticks, index, images);
        }
        xml.push_str("</LayoutItem>");
    } else {
        xml.push_str("/>");
    }
    if let Some(reason) = division_note {
        diagnostics.push(format!(
            "layout-surround-partial: 比例尺 {index} 的{reason}，未写固定分划；按适应宽度\
             模式由 QGIS 取整分划值"
        ));
    }
}

/// Map.dll 10.1 `0x79467e00` 把首段拆为 S 条 L/S 的横段，其余长段
/// 不细分。QGIS `stepped` 的左段合计恰好占一个长段，零点也在此处。
fn stepped_geometry(
    ticks: &ScaleLineTicks,
    divisions: Option<u32>,
) -> Result<(u16, u16, String), &'static str> {
    let divisions = divisions
        .and_then(|raw| u16::try_from(raw).ok())
        .filter(|&count| (1..=i16::MAX as u16).contains(&count))
        .ok_or("Divisions 未读到或超出有效的正 short 范围")?;
    let left = ticks
        .stepped_subdivisions
        .and_then(|count| u16::try_from(count).ok())
        .ok_or("原始 Subdivisions 未读到或为负")?;
    let before_zero = u16::from(left > 0);
    if ticks.divisions_before_zero != Some(before_zero) {
        return Err("源 DivisionsBeforeZero 与 QGIS 阶梯分段的零点不匹配");
    }
    let height = ticks
        .bar_height
        .filter(|height| height.is_finite() && *height > 0.0)
        .map(|height| number(height * (25.4 / 72.0)))
        .filter(|height| height != "0")
        .ok_or("BarHeight 未读到或无法写为有限正阶高")?;
    Ok((left, divisions - before_zero, height))
}

/// 写出比例尺的段数与细分数（`Bar` 与 `LineTicks` 共用）。
///
/// Divisions 是总段数，零点在 DivisionsBeforeZero × 段长处：10.1 刻度绘制
/// `0x79454730` 从 0 到 Divisions × 段长逐段画分划刻度，左端标签
/// （`0x794522a0`）取 DivisionsBeforeZero × 段长。QGIS `numSegmentsLeft` 是
/// 零点左侧的段数，`numSegments` 是右侧段数。Divisions 为负时 10.1 按有符号
/// short 比较而不画分划刻度，按 0 段写出并说明。
fn write_segments(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    divisions: Option<u32>,
    divisions_before_zero: Option<u16>,
    subdivisions: Option<u16>,
    index: usize,
) {
    match divisions.map(|raw| raw as u16 as i16) {
        Some(divisions) if divisions >= 0 => {
            let divisions = divisions as u16;
            let left = divisions_before_zero.map_or(0, |before| before.min(divisions));
            write!(
                xml,
                " numSegments=\"{}\" numSegmentsLeft=\"{left}\"",
                divisions - left
            )
            .unwrap();
        }
        Some(divisions) => {
            write!(xml, " numSegments=\"0\" numSegmentsLeft=\"0\"").unwrap();
            diagnostics.push(format!(
                "layout-surround-partial: 比例尺 {index} 的 Divisions 源值 {divisions} 为负，\
                 10.1 刻度绘制按有符号 short 比较而不画分划刻度，按 0 段写出"
            ));
        }
        None => {}
    }
    if let Some(subdivisions) = subdivisions {
        write!(xml, " numSubdivisions=\"{subdivisions}\"").unwrap();
    }
}

/// 写出线刻度比例尺的段数、细分数、刻度高度（Stepped 时与 BarHeight
/// 取较大值近似）与细分刻度高度。
fn write_line_ticks(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    ticks: &ScaleLineTicks,
    divisions: Option<u32>,
    index: usize,
) {
    write_segments(
        xml,
        diagnostics,
        divisions,
        ticks.divisions_before_zero,
        ticks.subdivisions,
        index,
    );
    // 线刻度回退时，主刻度高度仍取有效 BarHeight 与 DivisionMarkHeight
    // 的较大值，细分刻度使用自身高度。
    let height = ticks
        .division_mark_height
        .into_iter()
        .chain(
            ticks
                .bar_height
                .filter(|height| height.is_finite() && *height >= 0.0),
        )
        .reduce(f64::max);
    if let Some(height) = height {
        write!(xml, " height=\"{}\"", number(height * 25.4 / 72.0)).unwrap();
    }
    if let Some(height) = ticks.subdivision_mark_height {
        write!(
            xml,
            " subdivisionsHeight=\"{}\"",
            number(height * 25.4 / 72.0)
        )
        .unwrap();
    }
}

/// 写出 `<numericFormat id="basic">` 子元素（QGIS 4.4.1 `writeXml()` 实测结构）。
fn write_numeric_format(xml: &mut String, format: BasicNumberFormat) {
    let bool_str = |v: bool| if v { "true" } else { "false" };
    write!(
        xml,
        "<numericFormat id=\"basic\"><Option type=\"Map\">\
         <Option name=\"decimal_separator\" type=\"invalid\"/>\
         <Option name=\"decimals\" type=\"int\" value=\"{}\"/>\
         <Option name=\"rounding_type\" type=\"int\" value=\"{}\"/>\
         <Option name=\"show_plus\" type=\"bool\" value=\"{}\"/>\
         <Option name=\"show_thousand_separator\" type=\"bool\" value=\"{}\"/>\
         <Option name=\"show_trailing_zeros\" type=\"bool\" value=\"{}\"/>\
         <Option name=\"thousand_separator\" type=\"invalid\"/>\
         </Option></numericFormat>",
        format.decimals,
        format.rounding_type.qgis_value(),
        bool_str(format.show_plus),
        bool_str(format.show_thousand_separator),
        bool_str(format.show_trailing_zeros),
    )
    .unwrap();
}

/// 写出线刻度比例尺的三个 ILineSymbol 子元素；QGIS 4.4 `writeXml()` 依次写
/// `<lineSymbol>`、`<divisionLineSymbol>`、`<subdivisionLineSymbol>`。
/// 图片线层登记到整个工程共用的侧车注册表，非线符号不登记图片。
fn write_line_symbols(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    ticks: &ScaleLineTicks,
    index: usize,
    images: &mut ImageRegistry,
) {
    for (tag, label, symbol) in [
        ("lineSymbol", "横线", &ticks.line_symbol),
        (
            "divisionLineSymbol",
            "分划刻度",
            &ticks.division_mark_symbol,
        ),
        (
            "subdivisionLineSymbol",
            "细分刻度",
            &ticks.subdivision_mark_symbol,
        ),
    ] {
        let Some(symbol) = symbol else {
            continue;
        };
        // 非线符号或没有可写层的符号都在登记图片前跳过，避免侧车
        // 出现布局中没有引用的图片。
        match symbol_dimension(symbol) {
            Some(SymbolDimension::Line) => {}
            Some(_) => {
                diagnostics.push(format!(
                    "layout-surround-partial: 比例尺 {index} 的{label}符号不是线符号，未写出"
                ));
                continue;
            }
            None => {
                diagnostics.push(format!(
                    "layout-surround-partial: 比例尺 {index} 的{label}符号没有可写出的\
                     符号层，未写出"
                ));
                continue;
            }
        }
        match symbol_xml_with_images(symbol, "", images) {
            Ok(rendered) => {
                write!(xml, "<{tag}>{}</{tag}>", rendered.xml).unwrap();
                for diagnostic in rendered.diagnostics {
                    // 符号层只给出码（如 `unknown-style`）；补上布局项位置，
                    // 由 qgis 的 split_diagnostic 按码归类。
                    diagnostics.push(format!(
                        "{diagnostic}: 比例尺 {index} 的{label}符号未完整写出"
                    ));
                }
            }
            Err(_) => diagnostics.push(format!(
                "layout-surround-partial: 比例尺 {index} 的{label}符号没有可写出的\
                 符号层，未写出"
            )),
        }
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
