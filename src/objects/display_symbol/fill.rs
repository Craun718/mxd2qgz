//! ArcMap 10.1 简单、线、标记、渐变和点密度填充符号。

use super::*;
use crate::objects::color_ramp::{ColorRampSlot10_1, read_color_ramp_slot_10_1};
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::storage::object_refs::RefTable10_1;
use crate::stream::reader::Reader;
use std::io::{self};

/// LineFillSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E606-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb5caf0` 写出（虚表 `0x6ec0e72c`）。样本中
/// 无实例，无字节佐证。
pub const LINE_FILL_SYMBOL_CLASS_ID: [u8; 16] = [
    0x06, 0xe6, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// MarkerFillSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E608-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb5f3b0` 写出（虚表 `0x6ec0e9fc`）。样本中
/// 无实例，无字节佐证。
pub const MARKER_FILL_SYMBOL_CLASS_ID: [u8; 16] = [
    0x08, 0xe6, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// GradientFillSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E609-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb50b90` 写出（虚表 `0x6ec0dd5c`）。样本中
/// 无实例，无字节佐证。
pub const GRADIENT_FILL_SYMBOL_CLASS_ID: [u8; 16] = [
    0x09, 0xe6, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// DotDensityFillSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{9A1EBA10-CDF9-11D3-81EB-0080C79F0371}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb4de90` 写出（虚表 `0x6ec0da18`）。样本中
/// 无实例，无字节佐证。
pub const DOT_DENSITY_FILL_SYMBOL_CLASS_ID: [u8; 16] = [
    0x10, 0xba, 0x1e, 0x9a, 0xf9, 0xcd, 0xd3, 0x11, 0x81, 0xeb, 0x00, 0x80, 0xc7, 0x9f, 0x03, 0x71,
];

/// SimpleFillSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E603-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明（DisplayCore.dll）；GetClassID `0x6ebbb6a0` 写出（虚表
/// `0x6ec152ac` 槽 +0x0c thunk `0x6ebbc660`）。样本中无实例，无字节佐证。
pub const SIMPLE_FILL_SYMBOL_CLASS_ID: [u8; 16] = [
    0x03, 0xe6, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// SimpleFillSymbol（DisplayCore.dll `0x6ebbb4e0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleFillSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（Save 恒写 1）。
    pub version: u16,
    /// ISymbol 槽（请求 IID `{F3435802-…}`，轮廓线符号候选）。
    pub outline: SymbolSlotFull10_1,
    /// IColor 槽（填充色候选，Save 侧槽 `this−0x28`）。`None` = 轮廓槽停止。
    pub color: Option<ColorSlot10_1>,
    /// ISimpleFillSymbol.Style（this−0xc）。`None` = 前置停止。
    pub style: Option<i32>,
    /// MapLevel（this−0x74）。`None` = 前置停止。
    pub int32_74: Option<i32>,
    /// ISymbol.ROP2（this−0x7c）。
    pub int32_7c: Option<i32>,
    /// Style 的原始值（this−0xc），保留既有字段。`None` = 前置停止。
    pub int32_c: Option<i32>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 SimpleFillSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`SIMPLE_FILL_SYMBOL_CLASS_ID`] 并取
/// 得键 `key`。轮廓槽（ISymbol）经 [`read_symbol_slot_full_10_1`] 分派，
/// 未闭合新对象或嵌套体停止时其后的颜色槽与标量不可达（成功停止）。
pub fn read_simple_fill_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<SimpleFillSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    // ① short 版本（有符号 >1 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "SimpleFillSymbol",
        entry_offset,
    )?;
    // ② ISymbol 槽（轮廓线符号候选）。
    let outline =
        read_symbol_slot_full_10_1(&mut trial, max_bytes, &mut staged, depth.saturating_sub(1))?;
    let mut stop = slot_full_stop_10_1(&outline, DisplaySlotKind10_1::Symbol);
    // ③ IColor 槽 + ④-⑦ 标量段（前置停止时不读取）。
    let mut color = None;
    let mut int32_7c = None;
    let mut int32_74 = None;
    let mut int32_c = None;
    if stop.is_none() {
        color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
        if let Some(inner) = color_slot_stop(color.as_ref().unwrap()) {
            stop = Some(inner);
        } else {
            int32_7c = Some(read_i32_le(&mut trial)?);
            int32_74 = Some(read_i32_le(&mut trial)?);
            int32_c = Some(read_i32_le(&mut trial)?);
        }
    }

    *table = staged;
    *reader = trial;
    Ok(SimpleFillSymbolBody10_1 {
        key,
        version,
        outline,
        color,
        style: int32_c,
        int32_7c,
        int32_74,
        int32_c,
        stop,
    })
}

/// LineFillSymbol（DisplayCore.dll `0x6eb5e390`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct LineFillSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b2e8`=1）。
    pub version: u16,
    /// IColor 槽（→ this−0x6c，独立颜色槽，公开 Color 从线符号取值）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// ISymbol 槽 #1（Save 槽 this−0x74，LineSymbol）。
    /// `None` = 前置停止。
    pub symbol_a: Option<SymbolSlotFull10_1>,
    /// ISymbol 槽 #2（Save 槽 this−0x70，IFillSymbol::Outline）。
    /// `None` = 前置停止。
    pub symbol_b: Option<SymbolSlotFull10_1>,
    /// double ×3（→ this−0x64/−0x5c/−0x54，依次为 Angle、Offset、Separation）。
    /// `None` = 前置停止。
    pub doubles: Option<[f64; 3]>,
    /// int32 → this−0xc4，ROP2。`None` = 前置停止。
    pub int32_c4: Option<i32>,
    /// int32 → this−0xbc，MapLevel。`None` = 前置停止。
    pub int32_bc: Option<i32>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 LineFillSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`LINE_FILL_SYMBOL_CLASS_ID`] 并取得
/// 键 `key`。两个 ISymbol 槽与颜色槽未知类或嵌套体停止时为成功停止。
/// `depth` 为嵌套限额。
pub fn read_line_fill_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<LineFillSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "LineFillSymbol",
        entry_offset,
    )?;
    let color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let mut stop = color_slot_stop(color.as_ref().unwrap());
    let mut symbol_a = None;
    let mut symbol_b = None;
    let mut doubles = None;
    let mut int32_c4 = None;
    let mut int32_bc = None;
    for field in 0..2usize {
        if stop.is_some() {
            break;
        }
        let (slot, inner) = read_symbol_slot_with_kind_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth.saturating_sub(1),
            DisplaySlotKind10_1::Symbol,
        )?;
        if field == 0 {
            symbol_a = Some(slot);
        } else {
            symbol_b = Some(slot);
        }
        stop = inner;
    }
    if stop.is_none() {
        let mut values = [0_f64; 3];
        for slot in values.iter_mut() {
            *slot = trial.read_f64_le()?;
        }
        doubles = Some(values);
        int32_c4 = Some(read_i32_le(&mut trial)?);
        int32_bc = Some(read_i32_le(&mut trial)?);
    }

    *table = staged;
    *reader = trial;
    Ok(LineFillSymbolBody10_1 {
        key,
        version,
        color,
        symbol_a,
        symbol_b,
        doubles,
        int32_c4,
        int32_bc,
        stop,
    })
}

/// MarkerFillSymbol（DisplayCore.dll `0x6eb606c0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerFillSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b2e4`=1）。
    pub version: u16,
    /// int32 → this−0x7c，Style。
    pub int32_7c: i32,
    /// double → this−0x74，XOffset。
    pub double_74: f64,
    /// double → this−0x6c，YOffset。
    pub double_6c: f64,
    /// double → this−0x64，XSeparation。
    pub double_64: f64,
    /// double → this−0x5c，YSeparation。
    pub double_5c: f64,
    /// IColor 槽（Save 槽 this−0x34，独立颜色槽，公开 Color 从标记符号取值）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// ISymbol 槽 #1（Save 槽 this−0x80，MarkerSymbol）。`None` =
    /// 前置停止。
    pub symbol_a: Option<SymbolSlotFull10_1>,
    /// ISymbol 槽 #2（Save 槽 this−0x30，IFillSymbol::Outline）。`None` =
    /// 前置停止。
    pub symbol_b: Option<SymbolSlotFull10_1>,
    /// int32 ×2（→ this−0xd4/−0xcc，依次为 ROP2、MapLevel）。`None` = 前置停止。
    pub int32s: Option<[i32; 2]>,
    /// double → this−0xc，GridAngle。`None` = 前置停止。
    pub double_c: Option<f64>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 MarkerFillSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`MARKER_FILL_SYMBOL_CLASS_ID`] 并
/// 取得键 `key`。颜色/双符号槽未知类或嵌套体停止时为成功停止。`depth` 为
/// 嵌套限额。
pub fn read_marker_fill_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<MarkerFillSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "MarkerFillSymbol",
        entry_offset,
    )?;
    let int32_7c = read_i32_le(&mut trial)?;
    let double_74 = trial.read_f64_le()?;
    let double_6c = trial.read_f64_le()?;
    let double_64 = trial.read_f64_le()?;
    let double_5c = trial.read_f64_le()?;
    let color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let mut stop = color_slot_stop(color.as_ref().unwrap());
    let mut symbol_a = None;
    let mut symbol_b = None;
    let mut int32s = None;
    let mut double_c = None;
    for field in 0..2usize {
        if stop.is_some() {
            break;
        }
        let (slot, inner) = read_symbol_slot_with_kind_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth.saturating_sub(1),
            DisplaySlotKind10_1::Symbol,
        )?;
        if field == 0 {
            symbol_a = Some(slot);
        } else {
            symbol_b = Some(slot);
        }
        stop = inner;
    }
    if stop.is_none() {
        let a = read_i32_le(&mut trial)?;
        let b = read_i32_le(&mut trial)?;
        int32s = Some([a, b]);
        double_c = Some(trial.read_f64_le()?);
    }

    *table = staged;
    *reader = trial;
    Ok(MarkerFillSymbolBody10_1 {
        key,
        version,
        int32_7c,
        double_74,
        double_6c,
        double_64,
        double_5c,
        color,
        symbol_a,
        symbol_b,
        int32s,
        double_c,
        stop,
    })
}

/// GradientFillSymbol（DisplayCore.dll `0x6eb52710`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct GradientFillSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b2f8`=1）。
    pub version: u16,
    /// IColorRamp 槽（请求 IID `{BEB87091-C0B4-11D0-8379-…}` → this−0x4c；
    /// G 轮接线起经 color_ramp 槽分派：四类闭合色带整体消费；未知实现类
    /// 映射为停止原因，字段保持 `None`——`None` 同时表示前置停止未达，
    /// 见 `stop`）。
    pub color_ramp: Option<ColorRampSlot10_1>,
    /// IColor 槽（Save 槽 this−0x34，IFillSymbol::Color）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// ISymbol 槽（Save 槽 this−0x30，IFillSymbol::Outline）。`None` = 前置停止。
    pub symbol: Option<SymbolSlotFull10_1>,
    /// double → this−0x44，GradientPercentage。`None` = 前置停止。
    pub double_44: Option<f64>,
    /// int32 → this−0x2c，IntervalCount。`None` = 前置停止。
    pub int32_2c: Option<i32>,
    /// double → this−0x24，GradientAngle。`None` = 前置停止。
    pub double_24: Option<f64>,
    /// int32 ×3（→ this−0xc/−0x9c/−0x94，依次为 Style、ROP2、MapLevel）。`None` = 前置停止。
    pub int32s: Option<[i32; 3]>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 GradientFillSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`GRADIENT_FILL_SYMBOL_CLASS_ID`] 并
/// 取得键 `key`。色带槽（实现类族未闭合）/颜色槽/符号槽新对象未知类为成功
/// 停止。`depth` 为嵌套限额。
pub fn read_gradient_fill_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<GradientFillSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "GradientFillSymbol",
        entry_offset,
    )?;
    // ② IColorRamp 槽（G 轮接线：四类闭合色带整体消费；未知实现类回退并
    //    映射为停止原因，停止语义不变）。
    let (ramp_slot, ramp_stop) = read_color_ramp_slot_10_1(
        &mut trial,
        max_bytes,
        &mut staged,
        depth.saturating_sub(1),
        entry_offset,
    )?;
    let color_ramp = ramp_slot;
    let mut stop = ramp_stop;
    let mut color = None;
    let mut symbol = None;
    let mut double_44 = None;
    let mut int32_2c = None;
    let mut double_24 = None;
    let mut int32s = None;
    if stop.is_none() {
        color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
        stop = color_slot_stop(color.as_ref().unwrap());
    }
    if stop.is_none() {
        let (slot, inner) = read_symbol_slot_with_kind_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth.saturating_sub(1),
            DisplaySlotKind10_1::Symbol,
        )?;
        symbol = Some(slot);
        stop = inner;
    }
    if stop.is_none() {
        double_44 = Some(trial.read_f64_le()?);
        int32_2c = Some(read_i32_le(&mut trial)?);
        double_24 = Some(trial.read_f64_le()?);
        let a = read_i32_le(&mut trial)?;
        let b = read_i32_le(&mut trial)?;
        let c = read_i32_le(&mut trial)?;
        int32s = Some([a, b, c]);
    }

    *table = staged;
    *reader = trial;
    Ok(GradientFillSymbolBody10_1 {
        key,
        version,
        color_ramp,
        color,
        symbol,
        double_44,
        int32_2c,
        double_24,
        int32s,
        stop,
    })
}

/// DotDensityFillSymbol（DisplayCore.dll `0x6eb4ded0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct DotDensityFillSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b2fc`=1）。
    pub version: u16,
    /// byte → this−0x34（FixedPlacement）。
    pub byte_34: u8,
    /// double → this−0x3c，DotSpacing。
    pub double_3c: f64,
    /// byte → this−0x28（UseMasking 原始字节）。
    pub byte_28: u8,
    /// IColor 槽 #1（Save 槽 this−0x54，独立颜色槽，尚未确认属性名）。`None` = 前置停止。
    pub color_a: Option<ColorSlot10_1>,
    /// ISymbol 槽（Save 槽 this−0x58，IFillSymbol::Outline）。`None` = 前置停止。
    pub symbol: Option<SymbolSlotFull10_1>,
    /// int32 → this−0xd4，ROP2。
    pub int32_d4: i32,
    /// int32 → this−0xcc，MapLevel。
    pub int32_cc: i32,
    /// int32 → this−0x1c，RandomSeed。
    pub int32_1c: i32,
    /// double → this−0x44，DotSize。
    pub double_44: f64,
    /// byte → this−0x27（ExcludeMask 原始字节，仅在标量段已读取时有效）。
    pub byte_27: u8,
    /// 流内 int32 循环长度（点标记数候选；Save 侧标记倒序写出、顺序读取）。
    pub marker_count: u32,
    /// count × LoadObject（IMarkerSymbol `{E6BDAA7C-…}`，Save 槽 this−0x7c
    /// 数组）经 [`read_display_symbol_slot_10_1`] 分派。未知标记符号类 = 停止。
    pub markers: Vec<SymbolSlotFull10_1>,
    /// count × int32（Save 槽 this−0x68 数组，各标记的 DotCount）。`None` = 前置停止。
    pub values: Option<Vec<i32>>,
    /// IColor 槽 #2（Save 槽 this−0x50，BackgroundColor）。
    /// `None` = 前置停止。
    pub color_b: Option<ColorSlot10_1>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

impl DotDensityFillSymbolBody10_1 {
    /// 是否启用点密度掩膜。
    pub fn use_masking(&self) -> bool {
        self.byte_28 != 0
    }

    /// 是否排除掩膜覆盖区域。前置对象槽停止时还未读取该标志。
    pub fn exclude_mask(&self) -> Option<bool> {
        self.symbol
            .as_ref()
            .filter(|symbol| slot_full_stop_10_1(symbol, DisplaySlotKind10_1::Symbol).is_none())
            .map(|_| self.byte_27 != 0)
    }
}

/// 从对象头之后的位置读取 10.1 DotDensityFillSymbol 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对
/// [`DOT_DENSITY_FILL_SYMBOL_CLASS_ID`] 并取得键 `key`。颜色/符号槽未知类
/// 或标记数组内嵌套停止时为成功停止（标记数组游标停在停止条目起点，其
/// 后值数组与尾颜色不可达）。`depth` 为嵌套限额。
pub fn read_dot_density_fill_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<DotDensityFillSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "DotDensityFillSymbol",
        entry_offset,
    )?;
    let byte_34 = trial.read_bytes(1)?[0];
    let double_3c = trial.read_f64_le()?;
    let byte_28 = trial.read_bytes(1)?[0];
    let color_a = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let mut stop = color_slot_stop(color_a.as_ref().unwrap());
    let mut symbol = None;
    let mut int32_d4 = 0;
    let mut int32_cc = 0;
    let mut int32_1c = 0;
    let mut double_44 = 0.0;
    let mut byte_27 = 0;
    let mut marker_count = 0;
    let mut markers = Vec::new();
    let mut values = None;
    let mut color_b = None;
    if stop.is_none() {
        let (slot, inner) = read_symbol_slot_with_kind_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth.saturating_sub(1),
            DisplaySlotKind10_1::Symbol,
        )?;
        symbol = Some(slot);
        stop = inner;
    }
    if stop.is_none() {
        // ⑦-⑪ 标量段（→ this−0xd4/−0xcc/−0x1c/−0x44/−0x27）。
        int32_d4 = read_i32_le(&mut trial)?;
        int32_cc = read_i32_le(&mut trial)?;
        int32_1c = read_i32_le(&mut trial)?;
        double_44 = trial.read_f64_le()?;
        byte_27 = trial.read_bytes(1)?[0];
        marker_count =
            read_loop_count_10_1(&mut trial, max_bytes, "DotDensityFillSymbol", entry_offset)?;
        for _ in 0..marker_count {
            let (slot, inner) = read_symbol_slot_with_kind_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                depth.saturating_sub(1),
                DisplaySlotKind10_1::MarkerSymbol,
            )?;
            markers.push(slot);
            if let Some(inner) = inner {
                stop = Some(inner);
                break;
            }
        }
    }
    if stop.is_none() {
        values = Some(read_i32_vec(&mut trial, marker_count)?);
        color_b = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
        stop = color_slot_stop(color_b.as_ref().unwrap());
    }

    *table = staged;
    *reader = trial;
    Ok(DotDensityFillSymbolBody10_1 {
        key,
        version,
        byte_34,
        double_3c,
        byte_28,
        color_a,
        symbol,
        int32_d4,
        int32_cc,
        int32_1c,
        double_44,
        byte_27,
        marker_count,
        markers,
        values,
        color_b,
        stop,
    })
}
