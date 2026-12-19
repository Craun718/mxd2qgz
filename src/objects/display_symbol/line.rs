//! ArcMap 10.1 简单线、制图线、标记线、散列线及三维线符号。

use super::*;
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::storage::object_refs::RefTable10_1;
use crate::stream::reader::Reader;
use std::io::{self};

/// MarkerLineSymbol 实体版本上限：`2 < ver` 有符号拒绝；Save 恒写 2。
const MAX_MARKER_LINE_VERSION: i16 = 2;

/// SimpleLineSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E5F9-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明（DisplayCore.dll，progID esriDisplay.SimpleLineSymbol）；
/// GetClassID `0x6ebbd090` 写出（IPersistStream 虚表 `0x6ec15498` 槽 +0x0c
/// thunk `0x6ebbd9a0`）。样本中无实例，无字节佐证。
pub const SIMPLE_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0xf9, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// MarkerLineSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E5FD-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明（DisplayCore.dll）；GetClassID `0x6eb61410` 写出（虚表
/// `0x6ec0eca0` 槽 +0x0c thunk `0x6eb636e0`）。样本中无实例，无字节佐证。
pub const MARKER_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0xfd, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// CartographicLineSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E5FB-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明（DisplayCore.dll）；GetClassID `0x6eb99100` 写出（虚表
/// `0x6ec11ca8` 槽 +0x0c thunk `0x6eb99e90`）。样本中无实例，无字节佐证。
pub const CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0xfb, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// HashLineSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E5FC-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明（DisplayCore.dll）；GetClassID `0x6eb53c30` 写出（虚表
/// `0x6ec0e0b8` 槽 +0x0c thunk `0x6eb56f50`）。样本中无实例，无字节佐证。
pub const HASH_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0xfc, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

pub const SIMPLE_LINE_3D_SYMBOL_CLASS_ID: [u8; 16] = [
    0x75, 0x72, 0x0b, 0x47, 0x52, 0x35, 0xd6, 0x11, 0xa1, 0x2d, 0x00, 0x50, 0x8b, 0xd6, 0x0c, 0xb9,
];

pub const TEXTURE_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0x9c, 0x0c, 0x71, 0xb5, 0xbc, 0xa9, 0x16, 0x4a, 0xb5, 0x78, 0x54, 0xbe, 0x17, 0x6e, 0xd5, 0x7b,
];

#[derive(Debug, Clone, PartialEq)]
pub struct TextureLineSymbolBody10_1 {
    pub key: u32,
    pub version: u16,
    pub first_double: f64,
    pub fill: SymbolSlotFull10_1,
    pub trailing_byte: Option<u8>,
    pub stop: Option<SymbolStop10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimpleLine3dSymbolBody10_1 {
    pub key: u32,
    pub version: u16,
    pub color: ColorSlot10_1,
    pub fields: Option<SimpleLine3dSymbolFields10_1>,
    pub stop: Option<SymbolStop10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SimpleLine3dSymbolFields10_1 {
    pub first_double: f64,
    pub first_integer: i32,
    pub second_double: f64,
    pub second_integer: i32,
    pub third_integer: i32,
}

/// SimpleLineSymbol（DisplayCore.dll `0x6ebbced0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleLineSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（Save 恒写 1）。
    pub version: u16,
    /// IColor 槽（请求 IID `{20CD40B0-…}`）：空标记 / 回引 / 五类闭合颜色体 /
    /// 不支持停止。
    pub color: ColorSlot10_1,
    /// double → this−0x24（Width 的持久化值）。`None` = 颜色槽停止。
    pub width: Option<f64>,
    /// ISimpleLineSymbol.Style（this−0x28）。`None` = 前置停止。
    pub style: Option<i32>,
    /// ISymbol.ROP2（this−0x7c）。`None` = 前置停止。
    pub int32_7c: Option<i32>,
    /// MapLevel（this−0x74）。`None` = 前置停止。
    pub int32_74: Option<i32>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 SimpleLineSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`SIMPLE_LINE_SYMBOL_CLASS_ID`] 并取
/// 得键 `key`。颜色槽为未闭合新对象时是成功停止（游标已回退到该槽位起点，
/// 其后标量字段不可达）；截断与版本超限为错误。
pub fn read_simple_line_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<SimpleLineSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    // ① short 版本（有符号 >1 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "SimpleLineSymbol",
        entry_offset,
    )?;
    // ② IColor 槽（读取器内部对未知类回退）。
    let color = read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?;
    let stop = color_slot_stop(&color);
    // ③ `FUN_6eb406f0` 无流内字节（前轮证据），跳过。
    // ④-⑦ 标量段（前置停止时不读取）。
    let (width, style, int32_7c, int32_74) = if stop.is_none() {
        let width = trial.read_f64_le()?;
        let style = read_i32_le(&mut trial)?;
        let a = read_i32_le(&mut trial)?;
        let b = read_i32_le(&mut trial)?;
        (Some(width), Some(style), Some(a), Some(b))
    } else {
        (None, None, None, None)
    };

    *table = staged;
    *reader = trial;
    Ok(SimpleLineSymbolBody10_1 {
        key,
        version,
        color,
        width,
        style,
        int32_7c,
        int32_74,
        stop,
    })
}

/// MarkerLineSymbol（DisplayCore.dll `0x6eb62810`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerLineSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>2 原生拒绝（Save 恒写 2）。
    pub version: u16,
    /// byte → this−0x20d8，Flip。
    pub byte_20d8: u8,
    /// double → this−0x20d4，Offset。
    pub double_20d4: f64,
    /// IMarkerSymbol 槽（请求 IID `{E6BDAA7C-…}`）。
    pub marker_symbol: SymbolSlotFull10_1,
    /// `{7914E5F4}` ITemplate 候选槽；新对象 coclass 体未闭合 = `None` 停止。
    pub template: Option<DecorationSlot10_1>,
    /// `{533D88F0}` ILineDecoration 候选槽；新对象 coclass 体未闭合 = `None`
    /// 停止。`None` 亦表示前置停止未读取。
    pub line_decoration: Option<DecorationSlot10_1>,
    /// int32 → this−0x2134，ROP2。`None` = 前置停止。
    pub int32_2134: Option<i32>,
    /// int32 → this−0x212c，MapLevel。`None` = 前置停止。
    pub int32_212c: Option<i32>,
    /// byte → this−0x20ac，DecorationOnTop。`None` = 前置停止。
    pub byte_20ac: Option<u8>,
    /// double → this−0x20a4，LineStartOffset。`None` = 前置停止。
    pub double_20a4: Option<f64>,
    /// 版本 ≥2 的 Cap（this−0x2094）。`None` = 版本 ≤1 或前置停止。
    pub int32_2094: Option<i32>,
    /// 版本 ≥2 的 Join（this−0x2090）。`None` = 版本 ≤1 或前置停止。
    pub int32_2090: Option<i32>,
    /// 版本 ≥2 的 MiterLimit（this−0x208c）。`None` = 版本 ≤1 或前置停止。
    pub double_208c: Option<f64>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 MarkerLineSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`MARKER_LINE_SYMBOL_CLASS_ID`] 并取
/// 得键 `key`。ITemplate/ILineDecoration 候选槽的新对象（coclass 体未闭合）
/// 为成功停止（游标已回退到该槽位起点）；版本 ≥2 的尾段在前置停止时不读取。
pub fn read_marker_line_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<MarkerLineSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    // ① short 版本（有符号 >2 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_MARKER_LINE_VERSION,
        "MarkerLineSymbol",
        entry_offset,
    )?;
    // ②③ byte + double。
    let byte_20d8 = trial.read_bytes(1)?[0];
    let double_20d4 = trial.read_f64_le()?;
    // ④ IMarkerSymbol 槽（⑤ `FUN_6eb68fc0` 无流内字节，跳过）。
    let marker_symbol =
        read_symbol_slot_full_10_1(&mut trial, max_bytes, &mut staged, depth.saturating_sub(1))?;
    let mut stop = slot_full_stop_10_1(&marker_symbol, DisplaySlotKind10_1::MarkerSymbol);
    // ⑥⑦ ITemplate / ILineDecoration 候选槽（coclass 体未闭合）。
    let mut template = None;
    let mut line_decoration = None;
    if stop.is_none() {
        let (slot, inner) = read_decoration_slot_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth,
            DisplaySlotKind10_1::Template,
        )?;
        template = slot;
        if let Some(inner) = inner {
            stop = Some(inner);
        } else {
            let (slot, inner) = read_decoration_slot_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                depth,
                DisplaySlotKind10_1::LineDecoration,
            )?;
            line_decoration = slot;
            if let Some(inner) = inner {
                stop = Some(inner);
            }
        }
    }
    // ⑧-⑪ 标量段。
    let mut int32_2134 = None;
    let mut int32_212c = None;
    let mut byte_20ac = None;
    let mut double_20a4 = None;
    // ⑫ 版本 ≥2 尾段。
    let mut int32_2094 = None;
    let mut int32_2090 = None;
    let mut double_208c = None;
    if stop.is_none() {
        int32_2134 = Some(read_i32_le(&mut trial)?);
        int32_212c = Some(read_i32_le(&mut trial)?);
        byte_20ac = Some(trial.read_bytes(1)?[0]);
        double_20a4 = Some(trial.read_f64_le()?);
        if version as i16 >= 2 {
            int32_2094 = Some(read_i32_le(&mut trial)?);
            int32_2090 = Some(read_i32_le(&mut trial)?);
            double_208c = Some(trial.read_f64_le()?);
        }
    }

    *table = staged;
    *reader = trial;
    Ok(MarkerLineSymbolBody10_1 {
        key,
        version,
        byte_20d8,
        double_20d4,
        marker_symbol,
        template,
        line_decoration,
        int32_2134,
        int32_212c,
        byte_20ac,
        double_20a4,
        int32_2094,
        int32_2090,
        double_208c,
        stop,
    })
}

/// CartographicLineSymbol（DisplayCore.dll `0x6eb99140`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct CartographicLineSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（Save 恒写 1）。
    pub version: u16,
    /// int32 → this−0x10a8，Cap。
    pub int32_10a8: i32,
    /// int32 → this−0x10a4，Join。
    pub int32_10a4: i32,
    /// double → this−0x109c，Width。
    pub double_109c: f64,
    /// byte → this−0x1094，Flip。
    pub byte_1094: u8,
    /// double → this−0x108c，Offset。
    pub double_108c: f64,
    /// IColor 槽（Save 槽 this−0x10ac）。`None` = 前置停止（正常流不可能，
    /// 标量段先于颜色槽，保留 defensive 语义）。
    pub color: Option<ColorSlot10_1>,
    /// `{7914E5F4}` ITemplate 候选槽；新对象 = `None` 停止。
    pub template: Option<DecorationSlot10_1>,
    /// `{533D88F0}` ILineDecoration 候选槽；新对象 = `None` 停止。
    pub line_decoration: Option<DecorationSlot10_1>,
    /// int32 → this−0x10fc，ROP2。`None` = 前置停止。
    pub int32_10fc: Option<i32>,
    /// int32 → this−0x10f4，MapLevel。`None` = 前置停止。
    pub int32_10f4: Option<i32>,
    /// byte → this−0x1060，DecorationOnTop。`None` = 前置停止。
    pub byte_1060: Option<u8>,
    /// double → this−0x105c，LineStartOffset。`None` = 前置停止。
    pub double_105c: Option<f64>,
    /// double → this−0x1054，MiterLimit。`None` = 前置停止。
    pub double_1054: Option<f64>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 CartographicLineSymbol 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID`]
/// 并取得键 `key`。ITemplate/ILineDecoration 候选槽新对象为成功停止。
pub fn read_cartographic_line_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<CartographicLineSymbolBody10_1> {
    let _ = depth; // 颜色槽无嵌套下钻；符号类分派不需要深度
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    // ① short 版本（有符号 >1 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "CartographicLineSymbol",
        entry_offset,
    )?;
    // ②-⑥ 标量段。
    let int32_10a8 = read_i32_le(&mut trial)?;
    let int32_10a4 = read_i32_le(&mut trial)?;
    let double_109c = trial.read_f64_le()?;
    let byte_1094 = trial.read_bytes(1)?[0];
    let double_108c = trial.read_f64_le()?;
    // ⑦ IColor 槽（⑧ `FUN_6eb406f0` 无流内字节，跳过）。
    let color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let mut stop = color_slot_stop(color.as_ref().unwrap());
    // ⑨⑩ ITemplate / ILineDecoration 候选槽。
    let mut template = None;
    let mut line_decoration = None;
    if stop.is_none() {
        let (slot, inner) = read_decoration_slot_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth,
            DisplaySlotKind10_1::Template,
        )?;
        template = slot;
        if let Some(inner) = inner {
            stop = Some(inner);
        } else {
            let (slot, inner) = read_decoration_slot_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                depth,
                DisplaySlotKind10_1::LineDecoration,
            )?;
            line_decoration = slot;
            if let Some(inner) = inner {
                stop = Some(inner);
            }
        }
    }
    // ⑪-⑮ 标量段（前置停止时不读取）。
    let mut int32_10fc = None;
    let mut int32_10f4 = None;
    let mut byte_1060 = None;
    let mut double_105c = None;
    let mut double_1054 = None;
    if stop.is_none() {
        int32_10fc = Some(read_i32_le(&mut trial)?);
        int32_10f4 = Some(read_i32_le(&mut trial)?);
        byte_1060 = Some(trial.read_bytes(1)?[0]);
        double_105c = Some(trial.read_f64_le()?);
        double_1054 = Some(trial.read_f64_le()?);
    }

    *table = staged;
    *reader = trial;
    Ok(CartographicLineSymbolBody10_1 {
        key,
        version,
        int32_10a8,
        int32_10a4,
        double_109c,
        byte_1094,
        double_108c,
        color,
        template,
        line_decoration,
        int32_10fc,
        int32_10f4,
        byte_1060,
        double_105c,
        double_1054,
        stop,
    })
}

/// HashLineSymbol（DisplayCore.dll `0x6eb554a0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct HashLineSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（Save 恒写 1）。
    pub version: u16,
    /// double → this−0x2124，Angle。
    pub double_2124: f64,
    /// int32 → this−0x2118，Cap。
    pub int32_2118: i32,
    /// int32 → this−0x2114，Join。
    pub int32_2114: i32,
    /// double → this−0x2104，Width。
    pub double_2104: f64,
    /// byte → this−0x20fc，Flip。
    pub byte_20fc: u8,
    /// double → this−0x20f4，Offset。
    pub double_20f4: f64,
    /// ISymbol 槽（Save 槽 this−0x20e4，语义候选：被刻线的线符号）。
    pub symbol: Option<SymbolSlotFull10_1>,
    /// IColor 槽（Save 槽 this−0x211c）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// `{7914E5F4}` ITemplate 候选槽；新对象 = `None` 停止。
    pub template: Option<DecorationSlot10_1>,
    /// `{533D88F0}` ILineDecoration 候选槽；新对象 = `None` 停止。
    pub line_decoration: Option<DecorationSlot10_1>,
    /// int32 → this−0x217c，ROP2。`None` = 前置停止。
    pub int32_217c: Option<i32>,
    /// int32 → this−0x2174，MapLevel。`None` = 前置停止。
    pub int32_2174: Option<i32>,
    /// byte → this−0x20a4，DecorationOnTop。`None` = 前置停止。
    pub byte_20a4: Option<u8>,
    /// double → this−0x209c，LineStartOffset。`None` = 前置停止。
    pub double_209c: Option<f64>,
    /// double → this−0x210c，MiterLimit。`None` = 前置停止。
    pub double_210c: Option<f64>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 HashLineSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`HASH_LINE_SYMBOL_CLASS_ID`] 并取得
/// 键 `key`。ISymbol 槽经 [`read_symbol_slot_full_10_1`] 分派（未知类或
/// 嵌套体停止时其后的槽位与标量不可达）；ITemplate/ILineDecoration 候选槽
/// 新对象为成功停止。
pub fn read_hash_line_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<HashLineSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    // ① short 版本（有符号 >1 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "HashLineSymbol",
        entry_offset,
    )?;
    // ②-⑦ 标量段。
    let double_2124 = trial.read_f64_le()?;
    let int32_2118 = read_i32_le(&mut trial)?;
    let int32_2114 = read_i32_le(&mut trial)?;
    let double_2104 = trial.read_f64_le()?;
    let byte_20fc = trial.read_bytes(1)?[0];
    let double_20f4 = trial.read_f64_le()?;
    // ⑧ ISymbol 槽。
    let symbol = Some(read_symbol_slot_full_10_1(
        &mut trial,
        max_bytes,
        &mut staged,
        depth.saturating_sub(1),
    )?);
    let mut stop = slot_full_stop_10_1(symbol.as_ref().unwrap(), DisplaySlotKind10_1::Symbol);
    // ⑨ IColor 槽（⑩ `FUN_6eb406f0` 无流内字节，跳过）。
    let mut color = None;
    if stop.is_none() {
        color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
        if let Some(inner) = color_slot_stop(color.as_ref().unwrap()) {
            stop = Some(inner);
        }
    }
    // ⑪⑫ ITemplate / ILineDecoration 候选槽。
    let mut template = None;
    let mut line_decoration = None;
    if stop.is_none() {
        let (slot, inner) = read_decoration_slot_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth,
            DisplaySlotKind10_1::Template,
        )?;
        template = slot;
        if let Some(inner) = inner {
            stop = Some(inner);
        } else {
            let (slot, inner) = read_decoration_slot_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                depth,
                DisplaySlotKind10_1::LineDecoration,
            )?;
            line_decoration = slot;
            if let Some(inner) = inner {
                stop = Some(inner);
            }
        }
    }
    // ⑬-⑰ 标量段（前置停止时不读取）。
    let mut int32_217c = None;
    let mut int32_2174 = None;
    let mut byte_20a4 = None;
    let mut double_209c = None;
    let mut double_210c = None;
    if stop.is_none() {
        int32_217c = Some(read_i32_le(&mut trial)?);
        int32_2174 = Some(read_i32_le(&mut trial)?);
        byte_20a4 = Some(trial.read_bytes(1)?[0]);
        double_209c = Some(trial.read_f64_le()?);
        double_210c = Some(trial.read_f64_le()?);
    }

    *table = staged;
    *reader = trial;
    Ok(HashLineSymbolBody10_1 {
        key,
        version,
        double_2124,
        int32_2118,
        int32_2114,
        double_2104,
        byte_20fc,
        double_20f4,
        symbol,
        color,
        template,
        line_decoration,
        int32_217c,
        int32_2174,
        byte_20a4,
        double_209c,
        double_210c,
        stop,
    })
}
