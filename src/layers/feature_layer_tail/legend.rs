//! 图例组、图例类和嵌套符号的停止位置。

use super::*;
use crate::layers::legend_format::{
    LEGEND_CLASS_FORMAT_CLASS_ID, LegendClassFormatBody10_1, LegendClassFormatStop10_1,
    read_legend_class_format_body_10_1,
};
use crate::objects::display_symbol::{
    MAX_SYMBOL_NESTING_DEPTH, SimpleMarkerSymbolStop10_1, SymbolStop10_1,
    read_symbol_slot_full_10_1, slot_full_stop_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;

/// LegendGroup::Load 接受的最大版本：`3 < (short)ver`；样本 3。
const MAX_LEGEND_GROUP_VERSION: i16 = 3;

/// LegendGroup 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{167C5EA2-AF20-11D1-8817-080009EC732A}`。证据：
/// esri.clsid.ecfg 声明（模块 Layer.dll）；Layer.dll GetClassID `0x78665c80`
/// 写出；样本 `/Maps:0x4b6`（SimpleRenderer 体内 ILegendGroup 槽，键 39）
/// 逐字节相同。
pub const LEGEND_GROUP_CLASS_ID: [u8; 16] = [
    0xa2, 0x5e, 0x7c, 0x16, 0x20, 0xaf, 0xd1, 0x11, 0x88, 0x17, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];

/// LegendClass 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{167C5EA3-AF20-11D1-8817-080009EC732A}`。证据：
/// esri.clsid.ecfg 声明（模块 Layer.dll）；Layer.dll GetClassID `0x78662fe0`
/// 写出；样本 `/Maps:0x4da`（LegendGroup 体内嵌对象头，键 40）逐字节相同。
pub const LEGEND_CLASS_CLASS_ID: [u8; 16] = [
    0xa3, 0x5e, 0x7c, 0x16, 0x20, 0xaf, 0xd1, 0x11, 0x88, 0x17, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];

/// ILegendGroup 槽位条目的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum LegendGroupSlot10_1 {
    /// 空引用标记。
    Null,
    /// 回引条目（无体）。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 LegendGroup 对象：已解析体（体内停止经 `stop` 传播）。
    LegendGroup(Box<LegendGroupPrefix10_1>),
}

/// LegendGroup 体内 ILegendClass 循环条目的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum LegendClassEntry10_1 {
    /// 空引用标记（原生 LoadObject 返回空对象、仍入集合）。
    Null,
    /// 回引条目：无体，类标识原样保留（样本对键 36 的 SimpleMarkerSymbol
    /// 回引发生在 LegendClass 体内，不在本层）。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 LegendClass 对象：已解析体。
    NewObject(Box<LegendClassPrefix10_1>),
}

/// LegendGroup 体读取的停止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegendGroupStop10_1 {
    /// 第 `index` 个 ILegendClass 循环条目的新对象类标识不是 LegendClass：
    /// 游标回退到该条目对象头起点，版本 >2 尾 short 不可达。
    ClassUnsupported {
        class_id: [u8; 16],
        key: u32,
        index: usize,
    },
    /// 某个 LegendClass 体内的停止（游标停在其停止点）。
    ClassBody(LegendClassStop10_1),
}

/// LegendGroup（Layer.dll `0x78665cc0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct LegendGroupPrefix10_1 {
    /// 对象头键（样本 39）。
    pub key: u32,
    /// 体首 short 版本（样本 3）；有符号比较 >3 拒绝。
    pub version: u16,
    /// short → obj+0xc（样本 -1），语义未定（可编辑标志候选）。
    pub heading_short: i16,
    /// 版本 ≥2 的 short → obj+0xe（<2 时原生内存默认 -1，不读流；样本 -1）。
    pub editable_short: Option<i16>,
    /// String → obj+0x14（样本空串；标题候选）。
    pub heading: String,
    /// int32 LegendClass 计数（样本 1）。负数原生不进循环，原样保留。
    pub class_count: i32,
    /// LegendClass 循环条目（按流内顺序）。
    pub classes: Vec<LegendClassEntry10_1>,
    /// 版本 >2 的 short → obj+0x12（样本 0）。`None` = 版本 ≤2 或前置停止。
    pub trailing_short: Option<i16>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<LegendGroupStop10_1>,
}

/// ISymbol 槽或 ILegendClassFormat 槽的新对象在 LegendClass 体内的停止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegendClassStop10_1 {
    /// ISymbol 槽的新对象类标识不在闭合符号集合：游标回退到该槽位起点
    /// （由符号槽分派内部完成）。
    SymbolUnsupported { class_id: [u8; 16], key: u32 },
    /// ISymbol 槽 SimpleMarkerSymbol 体内的停止（游标停在其停止点）。
    SymbolBody(SimpleMarkerSymbolStop10_1),
    /// ISymbol 槽为本轮闭合的 DisplayCore 同族符号且其体内出现嵌套停止
    /// （原因透传，游标停在其停止点）。
    SymbolNested(SymbolStop10_1),
    /// ILegendClassFormat 槽的新对象类标识非 LegendClassFormat：游标回退到
    /// 该槽位起点，版本 >1 的 int32 不可达。
    FormatNewObject { class_id: [u8; 16], key: u32 },
    /// ILegendClassFormat 槽的 LegendClassFormat 体自身停止（原因透传，游标
    /// 停在其停止点）。
    FormatBody(LegendClassFormatStop10_1),
}

/// ILegendClassFormat 槽位（请求 IID `{52AA5BC2-…}`）条目的分类结果
/// （接线轮接入 [`read_legend_class_format_body_10_1`]）。
#[derive(Debug, Clone, PartialEq)]
pub enum LegendClassFormatSlot10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体（样本形态）。
    Null,
    /// 键已见：回引条目，无对象体。类标识原样保留、不校验。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 LegendClassFormat 对象（类标识经 [`LEGEND_CLASS_FORMAT_CLASS_ID`]
    /// 校验）：已读取其闭合体（体内停止经 [`LegendClassStop10_1::FormatBody`]
    /// 传播）。
    Format(Box<LegendClassFormatBody10_1>),
    /// 新对象但类标识非 LegendClassFormat（其余 ILegendClassFormat 实现类体
    /// 未闭合）：停止点，游标已回退到该槽位起点、该键不保留。
    Unsupported { class_id: [u8; 16], key: u32 },
}

/// LegendClass（Layer.dll `0x78663560`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct LegendClassPrefix10_1 {
    /// 对象头键（样本 40）。
    pub key: u32,
    /// 体首 short 版本（样本 2）。**反编译未见上限拒绝**，本读取器不设上
    /// 限，仅按 ver>1 门分支。
    pub version: u16,
    /// ISymbol 槽（请求 IID `{F3435802-…}`）结果。
    pub symbol: SymbolSlotFull10_1,
    /// String 标签（样本空串）。
    pub label: String,
    /// String 描述（样本空串）。
    pub description: String,
    /// ILegendClassFormat 槽（请求 IID `{52AA5BC2-…}`）分类；新对象为停止
    /// 点。
    pub format: LegendClassFormatSlot10_1,
    /// 版本 >1 的 int32 → obj+0x1c（样本 -1）。`None` = 版本 ≤1 或前置停止。
    pub int32_1c: Option<i32>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<LegendClassStop10_1>,
}

/// 从对象头之后的位置读取 10.1 LegendClass 对象体，失败时不推进游标、不
/// 修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`LEGEND_CLASS_CLASS_ID`] 并取得键。
/// ISymbol 槽经 [`read_symbol_slot_full_10_1`] 全闭合集分派（接线轮切换，
/// 证据：docs/arcmap-10.1-display-symbols-round2.md 第五节宿主切换——第一
/// 轮闭合类停止语义不变、第二轮闭合类获得递归解析，未知符号类由分派内部
/// 回退到槽位起点）；ILegendClassFormat 槽新对象且类标识为 LegendClassFormat
/// 时读取其闭合体（[`read_legend_class_format_body_10_1`]），其余类为停止点
/// （回退到槽位起点）；体内停止成功返回。
pub fn read_legend_class_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<LegendClassPrefix10_1> {
    let mut trial = reader.clone();

    // 1. 版本 short：反编译未见上限检查，原样保留（负值同样原样；门判断按
    //    有符号语义 ver > 1）。
    let version = trial.read_u16_le()?;

    // 2. ISymbol 槽（请求 IID {F3435802-…}）：对象层全闭合符号槽位分派。
    //    SimpleMarkerSymbol 体的停止沿用第一轮 `SymbolBody` 变体；其余闭合
    //    符号（第一轮 SimpleLine/Fill、MarkerLine/CartographicLine/HashLine
    //    与第二轮 MultiLayer/装饰族）体的嵌套停止统一经 `slot_full_stop_
    //    10_1` 归约为 `SymbolNested`（第一轮两入口归约同型，行为不变）。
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
                stop = Some(LegendClassStop10_1::SymbolBody(inner));
            }
            SymbolSlotFull10_1::SimpleMarkerSymbol(sms)
        }
        SymbolSlotFull10_1::Unsupported { class_id, key } => {
            // 未知符号类：分派内部已回退到槽位起点、登记表不保留该键。
            stop = Some(LegendClassStop10_1::SymbolUnsupported { class_id, key });
            SymbolSlotFull10_1::Null
        }
        other_closed => {
            // 其余闭合符号：体内嵌套停止透传（游标停在其停止点）；第一轮闭
            // 合类的归约结果与原 [`slot_stop_10_1`] 逐值一致。
            if let Some(inner) = slot_full_stop_10_1(
                &other_closed,
                crate::objects::display_symbol::DisplaySlotKind10_1::Symbol,
            ) {
                stop = Some(LegendClassStop10_1::SymbolNested(inner));
            }
            other_closed
        }
    };

    // 3-5. 标签、描述与 ILegendClassFormat 槽（前置停止时不读取）。
    let mut label = String::new();
    let mut description = String::new();
    let mut format = LegendClassFormatSlot10_1::Null;
    let mut int32_1c = None;
    if stop.is_none() {
        label = read_string_10_1(&mut trial, max_bytes)?;
        description = read_string_10_1(&mut trial, max_bytes)?;
        let format_offset = trial.position();
        let pre_format_table = staged_table.clone();
        format = match read_object_entry_10_1(&mut trial, &mut staged_table)? {
            ObjectEntry10_1::Null => LegendClassFormatSlot10_1::Null,
            ObjectEntry10_1::BackReference { class_id, key } => {
                LegendClassFormatSlot10_1::BackReference { class_id, key }
            }
            ObjectEntry10_1::NewObject { class_id, key }
                if class_id == LEGEND_CLASS_FORMAT_CLASS_ID =>
            {
                // 接线：LegendClassFormat 体闭合，整体消费（体内停止透传）。
                let body = read_legend_class_format_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged_table,
                    key,
                )?;
                if let Some(inner) = body.stop {
                    stop = Some(LegendClassStop10_1::FormatBody(inner));
                }
                LegendClassFormatSlot10_1::Format(Box::new(body))
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                // 其余 ILegendClassFormat 实现类体未闭合：回退到槽位起点并停
                // 止（该键不保留），版本 >1 的 int32 不可达。
                stop = Some(LegendClassStop10_1::FormatNewObject { class_id, key });
                trial = reposition_to(reader, format_offset);
                staged_table = pre_format_table;
                LegendClassFormatSlot10_1::Unsupported { class_id, key }
            }
        };
        // 6. 版本 >1 的 int32。
        if stop.is_none() && (version as i16) > 1 {
            int32_1c = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        }
    }

    let result = LegendClassPrefix10_1 {
        key,
        version,
        symbol,
        label,
        description,
        format,
        int32_1c,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 从对象头之后的位置读取 10.1 LegendGroup 对象体，失败时不推进游标、不
/// 修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`LEGEND_GROUP_CLASS_ID`] 并取得键。
/// 循环内非 LegendClass 新对象为停止点（回退到该条目对象头起点）。
pub fn read_legend_group_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<LegendGroupPrefix10_1> {
    let group = read_inline_legend_group_body_10_1(reader, max_bytes, table, key)?;
    if group.stop.is_none() {
        table.mark_legend_group(key, group.classes.len());
    }
    Ok(group)
}

pub(in crate::layers) fn read_inline_legend_group_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<LegendGroupPrefix10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    // 1. 版本 short（有符号 >3 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_LEGEND_GROUP_VERSION,
        "LegendGroup",
        entry_offset,
    )?;
    // 2. short → obj+0xc。
    let heading_short = trial.read_u16_le()? as i16;
    // 3. 版本 ≥2：short → obj+0xe（<2 时内存默认 -1，不读流）。
    let editable_short = if (version as i16) >= 2 {
        Some(trial.read_u16_le()? as i16)
    } else {
        None
    };
    // 4. String → obj+0x14。
    let heading = read_string_10_1(&mut trial, max_bytes)?;

    // 登记表副本：循环内条目登记先发生在副本上，完整成功（含停止）才随
    // 外层提交；任何失败路径直接向上传播，调用者的登记表不动。
    let mut staged_table = table.clone();

    // 5. int32 计数 + 循环 LoadObject(ILegendClass)。全部登记发生在
    //    staged_table 副本上，整体成功才随外层提交。
    let class_count = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let mut classes = Vec::new();
    let mut stop = None;
    for index in 0..class_count.max(0) as usize {
        let item_offset = trial.position();
        let pre_item_table = staged_table.clone();
        let entry = read_object_entry_10_1(&mut trial, &mut staged_table)?;
        match entry {
            ObjectEntry10_1::Null => classes.push(LegendClassEntry10_1::Null),
            ObjectEntry10_1::BackReference { class_id, key } => {
                classes.push(LegendClassEntry10_1::BackReference { class_id, key });
            }
            ObjectEntry10_1::NewObject { class_id, key } if class_id == LEGEND_CLASS_CLASS_ID => {
                let lc =
                    read_legend_class_body_10_1(&mut trial, max_bytes, &mut staged_table, key)?;
                if let Some(inner) = lc.stop.clone() {
                    stop = Some(LegendGroupStop10_1::ClassBody(inner));
                }
                classes.push(LegendClassEntry10_1::NewObject(Box::new(lc)));
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                stop = Some(LegendGroupStop10_1::ClassUnsupported {
                    class_id,
                    key,
                    index,
                });
                trial = reposition_to(reader, item_offset);
                // 回退本条目已做的登记（其后的条目尚未登记）。
                staged_table = pre_item_table;
            }
        }
        if stop.is_some() {
            break;
        }
    }

    // 6. 版本 >2 的 short → obj+0x12（前置停止时不读取）。
    let trailing_short = if stop.is_none() && (version as i16) > 2 {
        Some(trial.read_u16_le()? as i16)
    } else {
        None
    };

    let result = LegendGroupPrefix10_1 {
        key,
        version,
        heading_short,
        editable_short,
        heading,
        class_count,
        classes,
        trailing_short,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}
