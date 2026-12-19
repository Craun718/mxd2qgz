//! 简单渲染器与旋转、大小渲染器的附加字段。

use super::*;
use crate::objects::display_symbol::{
    MAX_SYMBOL_NESTING_DEPTH, SimpleMarkerSymbolStop10_1, SymbolStop10_1,
    read_symbol_slot_full_10_1, slot_full_stop_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;

/// SimpleRenderer::Load 接受的最大版本：`3 < (short)ver` 有符号比较；样本 3。
const MAX_SIMPLE_RENDERER_VERSION: i16 = 3;

/// RotationRenderer::Load / SizeRenderer::Load 版本上限：各 `1 < ver`；样本 1/1。
const MAX_RENDERER_TAIL_VERSION: i16 = 1;

/// SimpleRenderer 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{F3435801-5779-11D0-98BF-00805F7CED21}`。证据：
/// esri.clsid.ecfg 声明（模块 FeatureLayer.dll）与 esriCarto 类型库
/// coclass #514；FeatureLayer.dll GetClassID `0x6f722e00` 写出同一 CLSID
/// （`0x11d05779f3435801`/`0x21ed7c5f8000bf98` 两个 8 字节立即数）；样本
/// `/Maps:0x3ed` 渲染器槽对象头逐字节相同（键 35）。
pub const SIMPLE_RENDERER_CLASS_ID: [u8; 16] = [
    0x01, 0x58, 0x43, 0xf3, 0x79, 0x57, 0xd0, 0x11, 0x98, 0xbf, 0x00, 0x80, 0x5f, 0x7c, 0xed, 0x21,
];

/// RotationRenderer::Load（LayerLib.dll `0x786f7e40`）的尾段字段。
#[derive(Debug, Clone, PartialEq)]
pub struct RotationRendererTail10_1 {
    /// short 版本（>1 拒绝；样本 1）。
    pub version: u16,
    /// int32 ×2（→ obj+8/+0xc；样本 0/0），语义未定（3D 旋转标志候选）。
    pub flags: [i32; 2],
    /// String ×3（→ obj+0x10/+0x14/+0x18；样本全空），语义未定（3D 旋转表
    /// 达式候选）。
    pub expressions: [String; 3],
    /// double ×6（→ obj+0x20..+0x48；样本 0/0/0/360/360/360），语义未定
    /// （3D 随机旋转上下限候选）。
    pub doubles: [f64; 6],
}

/// SizeRenderer::Load（LayerLib.dll `0x7870bbc0`）的尾段字段。
#[derive(Debug, Clone, PartialEq)]
pub struct SizeRendererTail10_1 {
    /// short 版本（>1 拒绝；样本 1）。
    pub version: u16,
    /// int32（→ obj+4；样本 0），语义未定（标志候选）。
    pub flags: i32,
    /// String（→ obj+8；样本空），语义未定（尺寸表达式候选）。
    pub expression: String,
    /// double ×2（→ obj+0x10/+0x18；样本 0.1/100.0），语义未定（尺寸上下
    /// 限候选）。
    pub doubles: [f64; 2],
}

/// SimpleRenderer 体读取的停止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimpleRendererStop10_1 {
    /// ISymbol 槽的新对象类标识不在闭合符号集合（DisplayCore 同族之外）：
    /// 游标回退到该槽位起点（由符号槽分派内部完成）。
    SymbolUnsupported { class_id: [u8; 16], key: u32 },
    /// ISymbol 槽 SimpleMarkerSymbol 体内的停止（游标停在其停止点，已闭合
    /// 前缀保留）。
    SymbolBody(SimpleMarkerSymbolStop10_1),
    /// ISymbol 槽为本轮闭合的 SimpleLineSymbol/Fill、MarkerLine/
    /// CartographicLine/HashLine 等符号且其体内出现嵌套停止（原因透传，
    /// 游标停在其停止点，已闭合字段保留）。
    SymbolNested(SymbolStop10_1),
    /// ILegendGroup 槽的新对象类标识不是 LegendGroup：游标回退到该槽位起点。
    LegendGroupUnsupported { class_id: [u8; 16], key: u32 },
    /// LegendGroup 体内的停止（游标停在其停止点）。
    LegendGroupBody(LegendGroupStop10_1),
    /// ILegendItem 槽的新对象（coclass 体未闭合，样本为空标记无字节佐证）：
    /// 游标回退到该槽位起点，其后的标量与尾段不可达。
    LegendItemNewObject { class_id: [u8; 16], key: u32 },
}

/// SimpleRenderer（FeatureLayer.dll `0x6f722b70`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleRendererPrefix10_1 {
    /// 对象头键（样本 35 @`/Maps:0x3fd`）。
    ///
    /// 解析成功时该键已按原生语义登记进调用者的登记表。
    pub key: u32,
    /// 体首 short 版本（样本 3）；有符号比较 >3 拒绝。
    pub version: u16,
    /// ISymbol 槽（请求 IID `{F3435802-…}`）结果。
    pub symbol: SymbolSlotFull10_1,
    /// ILegendGroup 槽（请求 IID `{167C5E9F-…}`）结果。`None` = 前置停止。
    pub legend_group: Option<LegendGroupSlot10_1>,
    /// ILegendItem 槽（请求 IID `{52AA5BC0-…}`）分类；新对象为停止点。
    /// `None` = 未读取。
    pub legend_item: Option<ObjectEntry10_1>,
    /// short → obj+0x128（样本 0），语义未定。`None` = 未读取。
    pub short_128: Option<i16>,
    /// LoadLegacyRotationFieldAndType 的 String 旋转字段（样本空串）。
    /// `None` = 未读取。本类调用不带版本 short（第三参 false）。
    pub rotation_field: Option<String>,
    /// LoadLegacyRotationFieldAndType 的 int32 旋转类型（样本 0）。
    pub rotation_type: Option<i32>,
    /// String → obj+0x12c 标签（样本空串）。`None` = 未读取。
    pub label: Option<String>,
    /// 版本 >2 时 RotationRenderer::Load 尾段（样本有，版本 3）。
    pub rotation_tail: Option<RotationRendererTail10_1>,
    /// 版本 >2 时 SizeRenderer::Load 尾段（样本有）。
    pub size_tail: Option<SizeRendererTail10_1>,
    /// 停止原因；`None` = 体已完整消费（样本形态）。
    pub stop: Option<SimpleRendererStop10_1>,
    /// 停止点之后剩余的字节数（相对传入 Reader 窗口）。
    pub remaining_bytes: usize,
}

/// 从对象头之后的位置读取 10.1 SimpleRenderer 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者（如 feature_layer 渲染器槽分派的后续接线）已读取对象
/// 头、比对 [`SIMPLE_RENDERER_CLASS_ID`] 并取得键 `key`。`max_bytes` 应用于
/// 全部字符串（含嵌套 LegendGroup/LegendClass 体内字符串）的声明长度。
///
/// ISymbol 槽经 [`read_display_symbol_slot_10_1`] 分派（SimpleMarkerSymbol
/// 与本轮闭合的 DisplayCore 同族符号整体解析，未知符号类由分派内部回退到
/// 槽位起点），ILegendGroup 槽仅支持 LegendGroup，ILegendItem 槽新对象为停
/// 止点（后两者均回退到槽位起点、不保留该键）；嵌套体内的停止传播为本读取
/// 器停止原因，游标停在内层停止点。截断、版本超限、字符串超限为错误（游
/// 标与登记表不动）。
pub fn read_simple_renderer_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<SimpleRendererPrefix10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    // 1. 版本 short（有符号 >3 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_SIMPLE_RENDERER_VERSION,
        "SimpleRenderer",
        entry_offset,
    )?;

    // 2. ISymbol 槽（请求 IID {F3435802-…}）：对象层符号槽位分派。
    let mut staged_table = table.clone();
    let mut stop = None;
    let symbol = match read_symbol_slot_full_10_1(
        &mut trial,
        max_bytes,
        &mut staged_table,
        MAX_SYMBOL_NESTING_DEPTH,
    )? {
        SymbolSlotFull10_1::Null => SymbolSlotFull10_1::Null,
        SymbolSlotFull10_1::BackReference { class_id, key } => {
            SymbolSlotFull10_1::BackReference { class_id, key }
        }
        SymbolSlotFull10_1::SimpleMarkerSymbol(sms) => {
            // 第一轮闭合类的停止沿用原 `SymbolBody` 变体（行为保真）。
            if let Some(inner) = sms.stop {
                stop = Some(SimpleRendererStop10_1::SymbolBody(inner));
            }
            SymbolSlotFull10_1::SimpleMarkerSymbol(sms)
        }
        SymbolSlotFull10_1::Unsupported { class_id, key } => {
            // 未知符号类：分派内部已回退到槽位起点、登记表未保留该键。
            stop = Some(SimpleRendererStop10_1::SymbolUnsupported { class_id, key });
            SymbolSlotFull10_1::Null
        }
        other_closed => {
            // 其余闭合符号（第一轮 SimpleLine/Fill、MarkerLine/
            // CartographicLine/HashLine 与第二轮 MultiLayer/装饰族）：体内嵌
            // 套停止透传（游标停在其停止点）；第一轮闭合类的归约结果与原
            // [`slot_stop_10_1`] 逐值一致。
            if let Some(inner) = slot_full_stop_10_1(
                &other_closed,
                crate::objects::display_symbol::DisplaySlotKind10_1::Symbol,
            ) {
                stop = Some(SimpleRendererStop10_1::SymbolNested(inner));
            }
            other_closed
        }
    };

    // 3. ILegendGroup 槽（请求 IID {167C5E9F-…}）。
    let mut legend_group = None;
    if stop.is_none() {
        let group_offset = trial.position();
        let pre_group_table = staged_table.clone();
        match read_object_entry_10_1(&mut trial, &mut staged_table)? {
            ObjectEntry10_1::Null => legend_group = Some(LegendGroupSlot10_1::Null),
            ObjectEntry10_1::BackReference { class_id, key } => {
                legend_group = Some(LegendGroupSlot10_1::BackReference { class_id, key });
            }
            ObjectEntry10_1::NewObject { class_id, key } if class_id == LEGEND_GROUP_CLASS_ID => {
                let lg =
                    read_legend_group_body_10_1(&mut trial, max_bytes, &mut staged_table, key)?;
                if let Some(inner) = lg.stop.clone() {
                    stop = Some(SimpleRendererStop10_1::LegendGroupBody(inner));
                }
                legend_group = Some(LegendGroupSlot10_1::LegendGroup(Box::new(lg)));
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                stop = Some(SimpleRendererStop10_1::LegendGroupUnsupported { class_id, key });
                trial = reposition_to(reader, group_offset);
                staged_table = pre_group_table;
                legend_group = Some(LegendGroupSlot10_1::Null);
            }
        }
    }

    // 4. ILegendItem 槽（请求 IID {52AA5BC0-…}）：coclass 体未闭合，新对象
    //    即停止（回退到槽位起点）。
    let mut legend_item = None;
    if stop.is_none() {
        let item_offset = trial.position();
        let pre_item_table = staged_table.clone();
        let entry = read_object_entry_10_1(&mut trial, &mut staged_table)?;
        if let ObjectEntry10_1::NewObject { class_id, key } = entry {
            stop = Some(SimpleRendererStop10_1::LegendItemNewObject { class_id, key });
            trial = reposition_to(reader, item_offset);
            staged_table = pre_item_table;
        }
        legend_item = Some(entry);
    }

    // 5-7. short +0x128、LoadLegacyRotationFieldAndType（无版本 short）与
    //      String +0x12c。
    let mut short_128 = None;
    let mut rotation_field = None;
    let mut rotation_type = None;
    let mut label = None;
    if stop.is_none() {
        short_128 = Some(trial.read_u16_le()? as i16);
        rotation_field = Some(read_string_10_1(&mut trial, max_bytes)?);
        rotation_type = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        label = Some(read_string_10_1(&mut trial, max_bytes)?);
    }

    // 8. 版本 >2：RotationRenderer::Load + SizeRenderer::Load 尾段。
    let mut rotation_tail = None;
    let mut size_tail = None;
    if stop.is_none() && (version as i16) > 2 {
        rotation_tail = Some(read_rotation_renderer_tail_10_1(&mut trial, max_bytes)?);
        size_tail = Some(read_size_renderer_tail_10_1(&mut trial, max_bytes)?);
    }

    let remaining_bytes = trial.remaining();
    let result = SimpleRendererPrefix10_1 {
        key,
        version,
        symbol,
        legend_group,
        legend_item,
        short_128,
        rotation_field,
        rotation_type,
        label,
        rotation_tail,
        size_tail,
        stop,
        remaining_bytes,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 读取各渲染器委派给 LayerLib 的现代旋转字段。
pub(crate) fn read_rotation_renderer_tail_10_1(
    trial: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<RotationRendererTail10_1> {
    let tail_offset = trial.position();
    let rv = read_version_short(
        trial,
        MAX_RENDERER_TAIL_VERSION,
        "RotationRenderer",
        tail_offset,
    )?;
    let mut flags = [0_i32; 2];
    for slot in flags.iter_mut() {
        *slot = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    }
    let mut expressions: [String; 3] = Default::default();
    for slot in expressions.iter_mut() {
        *slot = read_string_10_1(trial, max_bytes)?;
    }
    let mut doubles = [0_f64; 6];
    for slot in doubles.iter_mut() {
        *slot = trial.read_f64_le()?;
    }
    Ok(RotationRendererTail10_1 {
        version: rv,
        flags,
        expressions,
        doubles,
    })
}

/// 读取各渲染器委派给 LayerLib 的现代尺寸字段。
pub(crate) fn read_size_renderer_tail_10_1(
    trial: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<SizeRendererTail10_1> {
    let size_offset = trial.position();
    let sv = read_version_short(
        trial,
        MAX_RENDERER_TAIL_VERSION,
        "SizeRenderer",
        size_offset,
    )?;
    let size_flags = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let expression = read_string_10_1(trial, max_bytes)?;
    let mut size_doubles = [0_f64; 2];
    for slot in size_doubles.iter_mut() {
        *slot = trial.read_f64_le()?;
    }
    Ok(SizeRendererTail10_1 {
        version: sv,
        flags: size_flags,
        expression,
        doubles: size_doubles,
    })
}
