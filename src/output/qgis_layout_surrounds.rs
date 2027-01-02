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
use crate::model::{
    BasicNumberFormat, ScaleBarItem, ScaleBarStyle, ScaleLineTicks, ScaleTickPosition, SymbolLayer,
};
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
            Ok(geometry) => Some(geometry),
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
            if let Some(SteppedGeometry {
                left,
                right,
                height,
            }) = &stepped
            {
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
            write_line_symbols(xml, diagnostics, ticks, stepped.as_ref(), index, images);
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

struct SteppedGeometry {
    left: u16,
    right: u16,
    height: String,
}

/// Map.dll 10.1 `0x79467e00` 把首段拆为 S 条 L/S 的横段，其余长段
/// 不细分。QGIS `stepped` 的左段合计恰好占一个长段，零点也在此处。
fn stepped_geometry(
    ticks: &ScaleLineTicks,
    divisions: Option<u32>,
) -> Result<SteppedGeometry, &'static str> {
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
    Ok(SteppedGeometry {
        left,
        right: divisions - before_zero,
        height,
    })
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
    stepped: Option<&SteppedGeometry>,
    index: usize,
    images: &mut ImageRegistry,
) {
    let tags = ["lineSymbol", "divisionLineSymbol", "subdivisionLineSymbol"];
    let symbols = [
        ("横线", &ticks.line_symbol),
        ("分划刻度", &ticks.division_mark_symbol),
        ("细分刻度", &ticks.subdivision_mark_symbol),
    ];
    let mut rendered = symbols.map(|(label, symbol)| {
        let symbol = symbol.as_ref()?;
        let reason = match symbol_dimension(symbol) {
            Some(SymbolDimension::Line) => {
                if let Ok(result) = symbol_xml_with_images(symbol, "", images) {
                    for diagnostic in result.diagnostics {
                        diagnostics.push(format!(
                            "{diagnostic}: 比例尺 {index} 的{label}符号未完整写出"
                        ));
                    }
                    return Some(result.xml);
                }
                "没有可写出的符号层"
            }
            Some(_) => "不是线符号",
            None => "没有可写出的符号层",
        };
        diagnostics.push(format!(
            "layout-surround-partial: 比例尺 {index} 的{label}符号{reason}，未写出"
        ));
        None
    });
    if let Some(geometry) = stepped {
        let mut notes = Vec::new();
        match stepped_marks(ticks, geometry) {
            Ok([major, minor]) if !major.0.is_empty() || !minor.0.is_empty() => {
                if let Some(main) = rendered[0].as_mut()
                    && let Some(layer_start) = main.find("<layer ")
                {
                    let layers = stepped_tick_layers(
                        ticks,
                        geometry,
                        [major, minor],
                        images,
                        diagnostics,
                        index,
                        &mut notes,
                    );
                    main.insert_str(layer_start, &layers);
                } else {
                    notes.push("缺少可承载独立刻度图层的显式阶梯线符号".into());
                }
            }
            Ok(_) => {}
            Err(reason) => notes.push(reason.into()),
        }
        if !notes.is_empty() {
            diagnostics.push(format!(
                "layout-surround-partial: 比例尺 {index} 的 SteppedScaleLine 部分独立刻度未写出：{}",
                notes.join("；")
            ));
        }
    }
    for (tag, symbol) in tags.into_iter().zip(rendered) {
        if let Some(symbol) = symbol {
            write!(xml, "<{tag}>{symbol}</{tag}>").unwrap();
        }
    }
}

/// 返回两类刻度的段长倍数。每个倍数用整数分子和同组分母表示。
fn stepped_marks(
    ticks: &ScaleLineTicks,
    geometry: &SteppedGeometry,
) -> Result<[(Vec<u32>, u32); 2], &'static str> {
    const MAX_MARKS: u32 = 4096;
    let left = u32::from(geometry.left);
    let before_zero = u32::from(left > 0);
    let divisions = u32::from(geometry.right) + before_zero;
    let frequency = ticks
        .stepped_mark_frequency
        .filter(|frequency| (0..=6).contains(frequency))
        .ok_or("源 MarkFrequency 或 MarkPosition 缺失或超出已验证范围")?;
    let [major_count, subdivided] = match frequency {
        0 => [0, 0],
        1 | 2 => [2 + u32::from(before_zero > 0 && divisions > 1), 0],
        5 => [divisions + 1, 1],
        6 => [divisions + 1, divisions],
        _ => [divisions + 1, 0],
    };
    let minor_count = if frequency == 4 {
        1
    } else {
        subdivided * left.saturating_sub(1)
    };
    if major_count + minor_count > MAX_MARKS {
        return Err("独立分划和细分刻度总数超过 4096 条");
    }
    let major = match frequency {
        0 => Vec::new(),
        1 | 2 if major_count == 3 => vec![0, before_zero, divisions],
        1 | 2 => vec![0, divisions],
        _ => (0..=divisions).collect(),
    };
    let (minor, denominator) = match frequency {
        4 => (vec![1], 2),
        5 | 6 if minor_count > 0 => (
            (0..subdivided)
                .flat_map(|i| (1..left).map(move |j| i * left + j))
                .collect(),
            left,
        ),
        _ => (Vec::new(), 1),
    };
    Ok([(major, 1), (minor, denominator)])
}

fn stepped_tick_layers(
    ticks: &ScaleLineTicks,
    geometry: &SteppedGeometry,
    marks: [(Vec<u32>, u32); 2],
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
    index: usize,
    notes: &mut Vec<String>,
) -> String {
    let divisions = geometry.right + u16::from(geometry.left > 0);
    let channels = [
        (
            "分划",
            ticks.division_mark_height,
            &ticks.division_mark_symbol,
        ),
        (
            "细分",
            ticks.subdivision_mark_height,
            &ticks.subdivision_mark_symbol,
        ),
    ];
    let mut layers = String::new();
    let mut layer_index = 0;
    for ((offsets, denominator), (label, height, source)) in marks.into_iter().zip(channels) {
        if offsets.is_empty() || height == Some(0.0) {
            continue;
        }
        let height = height
            .map(|pt| pt * (25.4 / 72.0))
            .filter(|mm| mm.is_finite() && (0.000001..=1000.0).contains(mm));
        // 每类刻度共用一个生成图层，子符号保留全部已支持的图层及其顺序。
        // 子符号编号取实际生成层索引，图片登记沿用工程中的同一文件。
        // 简单线只接受实线、虚线、点线、点划线和双点划线；
        // no 不绘制任何线，InsideFrame 只对面边界有意义，均不能作为刻度写出。
        if let (Some(height), Some(symbol)) = (height, source)
            && !symbol.layers.is_empty()
            && symbol.layers.iter().all(|layer| match layer {
                SymbolLayer::Line(line) => matches!(line.style, 0..=4),
                // 线装饰已由投影层按 DecorationOnTop 转成 MarkerLine，
                // 其嵌套点符号和图片沿用同一写出入口。
                SymbolLayer::PictureLine(_)
                | SymbolLayer::CartographicLine(_)
                | SymbolLayer::MarkerLine(_) => true,
                _ => false,
            })
        {
            match symbol_xml_with_images(symbol, &format!("@@{layer_index}"), images) {
                Ok(child) => {
                    // 生成层沿用原生刻度槽的子符号写出诊断，避免只在原生槽
                    // 诊断一次而遗漏实际参与绘制的生成层。
                    for diagnostic in child.diagnostics {
                        diagnostics.push(format!(
                            "{diagnostic}: 比例尺 {index} 的{label}刻度子符号未完整写出"
                        ));
                    }
                    let offset_list = offsets
                        .iter()
                        .map(u32::to_string)
                        .collect::<Vec<_>>()
                        .join(",");
                    write_stepped_tick_layer(
                        &mut layers,
                        &child.xml,
                        ticks.position,
                        height,
                        divisions,
                        &offset_list,
                        denominator,
                    );
                    layer_index += 1;
                }
                Err(reasons) => {
                    notes.push(format!("{label}刻度子符号未写出：{}", reasons.join("；")));
                }
            }
        } else {
            notes.push(format!("{label}刻度缺少可用高度或含未支持的线符号层"));
        }
    }
    layers
}

fn write_stepped_tick_layer(
    out: &mut String,
    child: &str,
    position: ScaleTickPosition,
    height: f64,
    divisions: u16,
    offsets: &str,
    denominator: u32,
) {
    let (a, b) = match position {
        ScaleTickPosition::Up => (0.0, -height),
        ScaleTickPosition::Down => (height, 0.0),
        ScaleTickPosition::Middle => (height / 2.0, -height / 2.0),
    };
    // QGIS 传给主线符号的是整条阶梯折线，首点为底层基准点。必须写成
    // 多多线，几何集合中的线只会被 MarkerLine 处理第一部分。表达式只含
    // 固定语法、经验证的数值及逗号，在 XML 双引号属性内无需额外转义。
    write!(
        out,
        "<layer class=\"GeometryGenerator\" enabled=\"1\" pass=\"0\">\
         <Option type=\"Map\"><Option name=\"SymbolType\" type=\"QString\" value=\"Line\"/>\
         <Option name=\"units\" type=\"QString\" value=\"MM\"/>\
         <Option name=\"geometryModifier\" type=\"QString\" value=\"\
         with_variable('x0',x(start_point($geometry)),\
         with_variable('y0',y(start_point($geometry)),\
         with_variable('step',(x(end_point($geometry))-@x0)/{divisions}/{denominator},\
         with_variable('parts',array_foreach(array({offsets}),\
         with_variable('xx',@x0+@element*@step,\
         '(' || to_string(@xx) || ' ' || to_string(@y0+({a})) || ',' || \
         to_string(@xx) || ' ' || to_string(@y0+({b})) || ')')),\
         geom_from_wkt(concat('MULTILINESTRING(',array_to_string(@parts,','),')'))))))\"/>\
         </Option>{child}</layer>"
    )
    .unwrap();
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
