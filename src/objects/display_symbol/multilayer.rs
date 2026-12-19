//! ArcMap 10.1 多层点、线、面符号。

use super::*;
use crate::objects::callout_background::{CalloutSlot10_1, read_marker_background_slot_10_1};
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::storage::object_refs::RefTable10_1;
use crate::stream::reader::Reader;
use std::io::{self};

/// MultiLayerLineSymbol 实体版本上限：`2 < ver` 有符号拒绝；Save 版本表
/// `DAT_6ec0b2c4`（docVer 0..4 → 1,1,1,1,2），10.1 写 2。
const MAX_MULTI_LAYER_LINE_VERSION: i16 = 2;

/// MultiLayerMarkerSymbol 实体版本上限：`3 < ver` 有符号拒绝；Save 版本表
/// `DAT_6ec0b2b8`（docVer 0..4 → 2,2,2,2,3），10.1 写 3。
const MAX_MULTI_LAYER_MARKER_VERSION: i16 = 3;

/// MultiLayerFillSymbol 实体版本上限：`2 < ver` 有符号拒绝；Save 版本表
/// `DAT_6ec0b2d0`（docVer 0..4 → 1,1,1,1,2），10.1 写 2。
const MAX_MULTI_LAYER_FILL_VERSION: i16 = 2;

/// MultiLayerLineSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E5FA-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明（DisplayCore.dll）；GetClassID `0x6eb67350` 写出（IPersistStream
/// 虚表 `0x6ec0f410` 槽 +0x0c）。样本中无实例，无字节佐证。
pub const MULTI_LAYER_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0xfa, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// MultiLayerMarkerSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E5FF-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb691c0` 写出（虚表 `0x6ec0f754`）。样本中
/// 无实例，无字节佐证。
pub const MULTI_LAYER_MARKER_SYMBOL_CLASS_ID: [u8; 16] = [
    0xff, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// MultiLayerFillSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E604-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb64d00` 写出（虚表 `0x6ec0f0fc`）。样本中
/// 无实例，无字节佐证。
pub const MULTI_LAYER_FILL_SYMBOL_CLASS_ID: [u8; 16] = [
    0x04, 0xe6, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// MultiLayerLineSymbol（DisplayCore.dll `0x6eb68280`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiLayerLineSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>2 原生拒绝（Save 版本表 `DAT_6ec0b2c4`，10.1 写 2）。
    pub version: u16,
    /// int32 → this−0xc4，语义未定。
    pub int32_c4: i32,
    /// int32 → this−0xbc，语义未定。
    pub int32_bc: i32,
    /// 流内 int32 循环长度（层数候选）。
    pub layer_count: u32,
    /// count × LoadObject（ILineSymbol `{E6BDAA7D-…}`，Save 槽 this−0x74
    /// 数组）经 [`read_display_symbol_slot_10_1`] 分派。未知层符号类 = 停止
    /// （游标停在该层条目起点，已解析层保留，其后数组/串段不可达）。
    pub layers: Vec<SymbolSlotFull10_1>,
    /// count × int32（Save 槽 this−0x60 数组，语义未定）。`None` = 前置停止。
    pub ints_60: Option<Vec<i32>>,
    /// count × int32（Save 槽 this−0x4c 数组，语义未定）。`None` = 前置停止。
    pub ints_4c: Option<Vec<i32>>,
    /// 版本 ≥2 的 count × String（Save 槽 this−0x38 向量，语义未定）；
    /// 版本 <2 无流内串段（原生内存补空串）。`None` = 前置停止。
    pub strings: Option<Vec<String>>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 MultiLayerLineSymbol 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`MULTI_LAYER_LINE_SYMBOL_CLASS_ID`]
/// 并取得键 `key`。层槽新对象未知类或嵌套体停止时为成功停止（游标停在该
/// 层条目起点）。版本 <2 的串段在流内不存在（原生补空串），读取器如实不
/// 消费字节。`depth` 为嵌套限额。
pub fn read_multi_layer_line_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<MultiLayerLineSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_MULTI_LAYER_LINE_VERSION,
        "MultiLayerLineSymbol",
        entry_offset,
    )?;
    let int32_c4 = read_i32_le(&mut trial)?;
    let int32_bc = read_i32_le(&mut trial)?;
    let layer_count =
        read_loop_count_10_1(&mut trial, max_bytes, "MultiLayerLineSymbol", entry_offset)?;
    let mut layers = Vec::with_capacity((layer_count as usize).min(4096));
    let mut stop = None;
    for _ in 0..layer_count {
        let (slot, inner) = read_symbol_slot_with_kind_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            depth.saturating_sub(1),
            DisplaySlotKind10_1::LineSymbol,
        )?;
        layers.push(slot);
        if let Some(inner) = inner {
            stop = Some(inner);
            break;
        }
    }
    let mut ints_60 = None;
    let mut ints_4c = None;
    let mut strings = None;
    if stop.is_none() {
        ints_60 = Some(read_i32_vec(&mut trial, layer_count)?);
        ints_4c = Some(read_i32_vec(&mut trial, layer_count)?);
        if version as i16 >= 2 {
            strings = Some(read_string_vec(&mut trial, max_bytes, layer_count)?);
        }
    }

    *table = staged;
    *reader = trial;
    Ok(MultiLayerLineSymbolBody10_1 {
        key,
        version,
        int32_c4,
        int32_bc,
        layer_count,
        layers,
        ints_60,
        ints_4c,
        strings,
        stop,
    })
}

/// MultiLayerMarkerSymbol（DisplayCore.dll `0x6eb6b010`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiLayerMarkerSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>3 原生拒绝（Save 版本表 `DAT_6ec0b2b8`，10.1 写 3）。
    pub version: u16,
    /// int32 → this−0x10c，语义未定。
    pub int32_10c: i32,
    /// int32 → this−0x104，语义未定。
    pub int32_104: i32,
    /// double → this−0x5c，语义未定（尺寸候选）。
    pub double_5c: f64,
    /// double → this−0x44，语义未定。
    pub double_44: f64,
    /// double → this−0x54，语义未定。
    pub double_54: f64,
    /// double → this−0x4c，语义未定。
    pub double_4c: f64,
    /// IColor 槽（Save 槽 this−0x3c）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// int32 → this−0x34，语义未定。`None` = 前置停止。
    pub int32_34: Option<i32>,
    /// double → this−0x24，语义未定。`None` = 前置停止。
    pub double_24: Option<f64>,
    /// ISymbol 槽（Save 槽 this−0x30，语义候选）。`None` = 前置停止。
    pub symbol: Option<SymbolSlotFull10_1>,
    /// 流内 int32 循环长度（层数候选）。
    pub layer_count: u32,
    /// count × LoadObject（IMarkerSymbol `{E6BDAA7C-…}`，Save 槽 this−0xbc
    /// 数组）。未知层符号类 = 停止。
    pub layers: Vec<SymbolSlotFull10_1>,
    /// count × int32（Save 槽 this−0xa8 数组）。`None` = 前置停止。
    pub ints_a8: Option<Vec<i32>>,
    /// count × int32（Save 槽 this−0x94 数组）。`None` = 前置停止。
    pub ints_94: Option<Vec<i32>>,
    /// 版本 ≥2 的 IMarkerBackground 槽（请求 IID `{AE41E4F0-DDE7-11D3-…}`，
    /// Save 槽 this−0xc；实现类未闭合 = 停止）。`None` = 版本 <2 或前置停止。
    /// IMarkerBackground 槽（G 轮接线起经 callout_background 槽分派：
    /// LineCallout 新对象整体消费；未知实现类映射为停止原因，
    /// 字段保持 `None`——`None` 同时表示前置停止未达，见 `stop`）。
    pub marker_background: Option<CalloutSlot10_1>,
    /// 版本 ≥3 的 count × String（Save 槽 this−0x7c 向量）；版本 <3 无流内
    /// 串段。`None` = 前置停止。
    pub strings: Option<Vec<String>>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 MultiLayerMarkerSymbol 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对
/// [`MULTI_LAYER_MARKER_SYMBOL_CLASS_ID`] 并取得键 `key`。版本 ≥2 的
/// IMarkerBackground 槽新对象（实现类未闭合）为成功停止（其后的串段不可
/// 达）；层槽停止传播。`depth` 为嵌套限额。
pub fn read_multi_layer_marker_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<MultiLayerMarkerSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_MULTI_LAYER_MARKER_VERSION,
        "MultiLayerMarkerSymbol",
        entry_offset,
    )?;
    let int32_10c = read_i32_le(&mut trial)?;
    let int32_104 = read_i32_le(&mut trial)?;
    let double_5c = trial.read_f64_le()?;
    let double_44 = trial.read_f64_le()?;
    let double_54 = trial.read_f64_le()?;
    let double_4c = trial.read_f64_le()?;
    // ⑧ IColor 槽（请求 IID `{20CD40B0}`）。
    let color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let mut stop = color_slot_stop(color.as_ref().unwrap());
    let mut int32_34 = None;
    let mut double_24 = None;
    let mut symbol = None;
    let mut layer_count = 0;
    let mut layers = Vec::new();
    let mut ints_a8 = None;
    let mut ints_94 = None;
    let mut marker_background = None;
    let mut strings = None;
    if stop.is_none() {
        int32_34 = Some(read_i32_le(&mut trial)?);
        double_24 = Some(trial.read_f64_le()?);
        // ⑪ ISymbol 槽（请求 IID `{F3435802}`）。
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
        layer_count = read_loop_count_10_1(
            &mut trial,
            max_bytes,
            "MultiLayerMarkerSymbol",
            entry_offset,
        )?;
        for _ in 0..layer_count {
            let (slot, inner) = read_symbol_slot_with_kind_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                depth.saturating_sub(1),
                DisplaySlotKind10_1::MarkerSymbol,
            )?;
            layers.push(slot);
            if let Some(inner) = inner {
                stop = Some(inner);
                break;
            }
        }
    }
    if stop.is_none() {
        ints_a8 = Some(read_i32_vec(&mut trial, layer_count)?);
        ints_94 = Some(read_i32_vec(&mut trial, layer_count)?);
        if version as i16 >= 2 {
            // G 轮接线：IMarkerBackground 槽接 callout_background 槽分派
            //（LineCallout；未知实现类回退并映射为停止原因，
            // 停止语义不变）。
            let (slot, inner) = read_marker_background_slot_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                depth.saturating_sub(1),
            )?;
            marker_background = slot;
            if let Some(inner) = inner {
                stop = Some(inner);
            }
        }
    }
    if stop.is_none() && version as i16 >= 3 {
        strings = Some(read_string_vec(&mut trial, max_bytes, layer_count)?);
    }

    *table = staged;
    *reader = trial;
    Ok(MultiLayerMarkerSymbolBody10_1 {
        key,
        version,
        int32_10c,
        int32_104,
        double_5c,
        double_44,
        double_54,
        double_4c,
        color,
        int32_34,
        double_24,
        symbol,
        layer_count,
        layers,
        ints_a8,
        ints_94,
        marker_background,
        strings,
        stop,
    })
}

/// MultiLayerFillSymbol（DisplayCore.dll `0x6eb65af0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiLayerFillSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>2 原生拒绝（Save 版本表 `DAT_6ec0b2d0`，10.1 写 2）。
    pub version: u16,
    /// int32 → this−0xb4，语义未定。
    pub int32_b4: i32,
    /// int32 → this−0xac，语义未定。
    pub int32_ac: i32,
    /// IColor 槽（Save 槽 this−0xc）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// 流内 int32 循环长度（层数候选）。
    pub layer_count: u32,
    /// count × LoadObject（IFillSymbol `{E6BDAA7E-…}`，Save 槽 this−0x64
    /// 数组）经 [`read_display_symbol_slot_10_1`] 分派。未知层符号类 = 停止。
    pub layers: Vec<SymbolSlotFull10_1>,
    /// count × int32（Save 槽 this−0x50 数组）。`None` = 前置停止。
    pub ints_50: Option<Vec<i32>>,
    /// count × int32（Save 槽 this−0x3c 数组）。`None` = 前置停止。
    pub ints_3c: Option<Vec<i32>>,
    /// 版本 ≥2 的 count × String（Save 槽 this−0x28 向量）；版本 <2 无流内
    /// 串段。`None` = 前置停止。
    pub strings: Option<Vec<String>>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 MultiLayerFillSymbol 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对
/// [`MULTI_LAYER_FILL_SYMBOL_CLASS_ID`] 并取得键 `key`。层槽未知类或嵌套体
/// 停止时为成功停止。`depth` 为嵌套限额。
pub fn read_multi_layer_fill_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<MultiLayerFillSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_MULTI_LAYER_FILL_VERSION,
        "MultiLayerFillSymbol",
        entry_offset,
    )?;
    let int32_b4 = read_i32_le(&mut trial)?;
    let int32_ac = read_i32_le(&mut trial)?;
    let color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let mut stop = color_slot_stop(color.as_ref().unwrap());
    let mut layer_count = 0;
    let mut layers = Vec::new();
    let mut ints_50 = None;
    let mut ints_3c = None;
    let mut strings = None;
    if stop.is_none() {
        layer_count =
            read_loop_count_10_1(&mut trial, max_bytes, "MultiLayerFillSymbol", entry_offset)?;
        for _ in 0..layer_count {
            let (slot, inner) = read_symbol_slot_with_kind_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                depth.saturating_sub(1),
                DisplaySlotKind10_1::FillSymbol,
            )?;
            layers.push(slot);
            if let Some(inner) = inner {
                stop = Some(inner);
                break;
            }
        }
    }
    if stop.is_none() {
        ints_50 = Some(read_i32_vec(&mut trial, layer_count)?);
        ints_3c = Some(read_i32_vec(&mut trial, layer_count)?);
        if version as i16 >= 2 {
            strings = Some(read_string_vec(&mut trial, max_bytes, layer_count)?);
        }
    }

    *table = staged;
    *reader = trial;
    Ok(MultiLayerFillSymbolBody10_1 {
        key,
        version,
        int32_b4,
        int32_ac,
        color,
        layer_count,
        layers,
        ints_50,
        ints_3c,
        strings,
        stop,
    })
}
