//! 字段信息及其数字格式槽。

use super::*;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;

/// FieldInfo 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{A2BAAE2D-969B-11D2-AE77-080009EC732A}`。证据：
/// esri.clsid 声明（模块 Layer.dll，progID FieldInfo）；Layer.dll GetClassID
/// `0x7865b4e0` 经 0x11D2969BA2BAAE2D / 0x2A73EC09000877AE 两个 8 字节立即
/// 数写出（IPersistStream 虚表 `0x7866dd58` 槽 +0x0c 经调整器 thunk
/// `0x7865b8f0` 指向）；样本 `/Maps:0x61c` 起 14 个 FieldInfo 对象头逐字节
/// 相同（键 41..58 中的 FieldInfo 部分）。
pub const FIELD_INFO_CLASS_ID: [u8; 16] = [
    0x2d, 0xae, 0xba, 0xa2, 0x9b, 0x96, 0xd2, 0x11, 0xae, 0x77, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];

/// FieldInfo::Load 接受的最大版本：`4 < (short)ver` 有符号比较；样本 14 个
/// 实例全为 4。证据：Layer.dll `0x7865b520`。
const MAX_FIELD_INFO_VERSION: i16 = 4;

/// FieldInfo 体读取的停止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldInfoStop10_1 {
    /// INumberFormat 槽的新对象类标识不在九类闭合集合（esriSystem 同族之外
    /// 的实现类）：游标回退到该槽位起点，版本 >2/版本 >3 的尾段不可达。
    /// （原注释列举的 Currency/LatLon/Angle/Scientific/CustomNumber 五类已
    /// 于接线轮闭合分派，不再落入本停止。）
    NumberFormatUnsupported { class_id: [u8; 16], key: u32 },
}

/// FieldInfo（Layer.dll `0x7865b520`）体的已确认字段。
///
/// 字段序：① short 版本（`4 < ver` 有符号拒绝；样本 4）→ ② short →
/// obj-0x16（无条件；样本 OBJECTID 0xFFFF、BSM 0x0000，可见性候选）→
/// ③ 版本 >1：short → obj-0x14（样本 0）→ ④ String 别名 → obj-0x10（样本
/// 与循环条目名同文）→ ⑤ LoadObject(INumberFormat `{7E4F470D-…}`) →
/// obj-0xc → ⑥ 版本 >2：short → obj-0x18 + int32 → obj-0x1c（样本 -1/-1）
/// → ⑦ 版本 >3：short → obj-0x8 + short → obj-0x6（样本 0/-1 或 0/0）。
/// Save `0x7865b660` 对称（写版本表 docVersion→4；docVersion≥1 才写 ③、
/// >2 写 ⑥、>3 写 ⑦——读侧门在 10.1 docVersion 下逐段一致）。
#[derive(Debug, Clone, PartialEq)]
pub struct FieldInfoBody10_1 {
    /// 对象头键（样本 41..58 中的 FieldInfo 部分）。
    ///
    /// 解析成功时该键已按原生语义登记进调用者的登记表。
    pub key: u32,
    /// 体首 short 版本（样本 4）；有符号比较 >4 拒绝。
    pub version: u16,
    /// short → obj-0x16 的原始位模式（可见性 VARIANT_BOOL 候选；样本
    /// OBJECTID 0xFFFF=可见、BSM 0x0000=隐藏）。语义未定，原样保留。
    pub short_16: i16,
    /// 版本 >1 的 short → obj-0x14（样本 0），语义未定。`None` = 版本 ≤1。
    pub short_14: Option<i16>,
    /// String 别名 → obj-0x10（样本与条目名同文；别名候选）。
    pub alias: String,
    /// INumberFormat 槽（请求 IID `{7E4F470D-…}`=INumberFormat）分类。
    pub number_format: NumberFormatSlot10_1,
    /// 版本 >2 的 short → obj-0x18（样本 -1），语义未定。`None` = 版本 ≤2
    /// 或前置停止未读取。
    pub short_18: Option<i16>,
    /// 版本 >2 的 int32 → obj-0x1c（样本 -1），语义未定。`None` = 版本 ≤2
    /// 或前置停止未读取。
    pub int32_1c: Option<i32>,
    /// 版本 >3 的 short ×2 → obj-0x8/obj-0x6（样本 0/-1 或 0/0），语义未
    /// 定。`None` = 版本 ≤3 或前置停止未读取。
    pub tail_shorts: Option<[i16; 2]>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<FieldInfoStop10_1>,
}

/// 从对象头之后的位置读取 10.1 FieldInfo 对象体，失败时不推进游标、不修改
/// 登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`FIELD_INFO_CLASS_ID`] 并取得键
/// `key`。INumberFormat 槽的新对象类标识非 NumericFormat 时是成功停止（停
/// 止原因携带类标识与键，游标回退到该槽位起点、该键不保留）；截断与版本
/// 超限为错误。
pub fn read_field_info_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<FieldInfoBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    // ① 版本 short（有符号 >4 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_FIELD_INFO_VERSION,
        "FieldInfo",
        entry_offset,
    )?;
    // ② short → obj-0x16。
    let short_16 = trial.read_u16_le()? as i16;
    // ③ 版本 >1：short → obj-0x14。
    let short_14 = if (version as i16) > 1 {
        Some(trial.read_u16_le()? as i16)
    } else {
        None
    };
    // ④ String 别名 → obj-0x10。
    let alias = read_string_10_1(&mut trial, max_bytes)?;

    // ⑤ INumberFormat 槽：接线轮起为 esriSystem 同族九类全分派
    //    （Numeric/Percentage/Fraction/Rate 既有 + Currency/LatLon/Angle/
    //    Scientific/CustomNumber 五类，证据与落位步骤见
    //    docs/arcmap-10.1-number-format.md「九类分派接入建议」）；清单之外
    //    的实现类维持停止点（回退到槽位起点、不保留该键）。各读取器失败路
    //    径只有整体报错（体内无停止点），事务性由 trial 游标/登记表保证；
    //    CustomNumber 沿用 Rate 臂的同一 max_bytes 限额传参（约束格式串）。
    let slot_offset = trial.position();
    let saved_table = table.clone();
    let mut staged_table = table.clone();
    let (number_format, stop) = match read_object_entry_10_1(&mut trial, &mut staged_table)? {
        ObjectEntry10_1::Null => (NumberFormatSlot10_1::Null, None),
        ObjectEntry10_1::BackReference { class_id, key } => {
            match staged_table.registered_class(key) {
                Some(registered) if !supports_number_format_class(registered) => {
                    trial = reposition_to(reader, slot_offset);
                    staged_table = saved_table;
                    (
                        NumberFormatSlot10_1::Null,
                        Some(FieldInfoStop10_1::NumberFormatUnsupported {
                            class_id: registered,
                            key,
                        }),
                    )
                }
                registered => (
                    NumberFormatSlot10_1::BackReference {
                        class_id: registered.unwrap_or(class_id),
                        key,
                    },
                    None,
                ),
            }
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            match read_number_format_body_for_class_10_1(
                &mut trial,
                max_bytes,
                &mut staged_table,
                class_id,
                key,
            )? {
                Some(body) => (body, None),
                None => {
                    let stop = FieldInfoStop10_1::NumberFormatUnsupported { class_id, key };
                    trial = reposition_to(reader, slot_offset);
                    staged_table = saved_table;
                    (NumberFormatSlot10_1::Null, Some(stop))
                }
            }
        }
    };

    // ⑥⑦ 版本 >2 / 版本 >3 的尾段（前置停止时不读取）。
    let (mut short_18, mut int32_1c, mut tail_shorts) = (None, None, None);
    if stop.is_none() && (version as i16) > 2 {
        short_18 = Some(trial.read_u16_le()? as i16);
        int32_1c = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        if (version as i16) > 3 {
            let a = trial.read_u16_le()? as i16;
            let b = trial.read_u16_le()? as i16;
            tail_shorts = Some([a, b]);
        }
    }

    let result = FieldInfoBody10_1 {
        key,
        version,
        short_16,
        short_14,
        alias,
        number_format,
        short_18,
        int32_1c,
        tail_shorts,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// FieldInfo 计数循环的单个条目。
///
/// FeatureLayer::Load（`0x6f6e9940`，汇编 `0x6f6e9c91`: `CMP word ptr
/// [ESP+0x20],5`/`JLE`）在架构版本 >5 时先读条目名字符串、≤5 时从要素类模
/// 式接口推导名字（流内无名字段，读取器保留 `None`）；随后加载 FieldInfo
/// 对象并在「名字与对象都非空」时经 this+0x1d0 接口虚表 +0x18 登记。
#[derive(Debug, Clone, PartialEq)]
pub struct FieldInfoLoopEntry10_1 {
    /// 条目名（样本为字段名同文串）。`None` = FeatureLayer 版本 ≤5（流内
    /// 无名字段）或前置停止未读取。
    pub name: Option<String>,
    /// FieldInfo 对象条目分类。
    pub slot: FieldInfoEntry10_1,
}

/// FieldInfo 计数循环条目的对象分类。
#[derive(Debug, Clone, PartialEq)]
pub enum FieldInfoEntry10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。类标识原样保留、不校验。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 FieldInfo 对象（类标识经 [`FIELD_INFO_CLASS_ID`] 校验）：已解析体
    /// （体内停止经 `FieldInfoBody10_1::stop` 传播）。
    FieldInfo(Box<FieldInfoBody10_1>),
}
