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
//!   [`ScaleBarStyle::LineTicks`]。DivisionsBeforeZero、Subdivisions 与
//!   IScaleMarks 的 MarkPosition/MarkFrequency、两个刻度高度和三个
//!   ILineSymbol 槽进入 [`ScaleLineTicks`]；QGIS 4.4 没有阶梯刻度样式，
//!   SteppedScaleLine 只保留 `stepped` 标记和说明。

use super::layout_projection::{LayoutNote, Placement};
use super::style_projection::project_symbol;
use crate::maps::map_surround_family::{
    MapTitleBody10_1, ScaleLineBody10_1, ScaleLineField10_1, ScaleLineKind10_1, ScaleTextBody10_1,
};
use crate::model::{
    LayoutItem, ScaleBarItem, ScaleBarStyle, ScaleLineTicks, ScaleTickPosition, Symbol, TextItem,
};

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
///
/// 基类段与填充比例尺子类同构（`docs/mxd-layout-surrounds-20261226.md`
/// 第三节的 IScaleBar getter 表）：`base_shorts` 依次是 Divisions、
/// DivisionsBeforeZero、Subdivisions 三个 short（Map.dll 10.1 getter
/// `0x7944f9d0` / `0x7944fa50` / `0x793a1070`），`base_int_a` 是 Units，
/// `base_string` 是 UnitLabel。刻度尾段依次是横线、DivisionMarkSymbol、
/// SubdivisionMarkSymbol 三个 ILineSymbol 槽、两个高度与 MarkPosition /
/// MarkFrequency；裁决依据见同一记录的第三、五节。
pub(super) fn project_scale_line(
    key: u32,
    line: &ScaleLineBody10_1,
    name: String,
    placement: Placement,
    map_frame_index: Option<usize>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let mut reasons = Vec::new();
    let (divisions, before_zero, subdivisions) = match raw_field::<6>(line, "base_shorts") {
        Some(bytes) => {
            let divisions = u32::from(u16::from_le_bytes([bytes[0], bytes[1]]));
            let before_zero = project_divisions_before_zero(
                i16::from_le_bytes([bytes[2], bytes[3]]),
                divisions,
                &mut reasons,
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
    let (position, subdivisions, heights, symbols) = match line.scale_mark_properties() {
        Some(marks) => {
            let position = project_mark_position(marks.mark_position, &mut reasons);
            let subdivisions = project_subdivisions(
                marks.mark_frequency,
                subdivisions,
                before_zero.unwrap_or_default(),
                &mut reasons,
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
    let stepped = line.kind == ScaleLineKind10_1::SteppedScaleLine;
    if stepped {
        reasons.push(match line.stepped_bar_height() {
            Some(height) => format!(
                "SteppedScaleLine 的 IScaleBar.BarHeight {height} 未写出：QGIS 4.4 没有等价的\
                 阶梯刻度样式（Stepped Line 读回回退为 Single Box），按线刻度写出"
            ),
            None => "SteppedScaleLine 按线刻度写出：QGIS 4.4 没有等价的阶梯刻度样式\
                     （Stepped Line 读回回退为 Single Box），BarHeight 未读到"
                .to_owned(),
        });
    }
    let [division_mark_height, subdivision_mark_height] = heights;
    let [line_symbol, division_mark_symbol, subdivision_mark_symbol] = symbols;
    items.push(LayoutItem::ScaleBar(ScaleBarItem {
        name,
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        map_frame_index,
        style: ScaleBarStyle::LineTicks(ScaleLineTicks {
            stepped,
            position,
            divisions_before_zero: before_zero,
            subdivisions,
            division_mark_height,
            subdivision_mark_height,
            line_symbol,
            division_mark_symbol,
            subdivision_mark_symbol,
        }),
        divisions,
        units: units_raw.and_then(esri_units_name).map(str::to_owned),
        unit_label: text_field(line, "base_string").map(str::to_owned),
        division: line.division(),
    }));
    if !reasons.is_empty() {
        notes.push(LayoutNote {
            key: Some(key),
            reason: reasons.join("；"),
        });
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
