//! ArcMap 10.1 MapSurround 族开放对象体（LegendFormat/Scalebar 及四个子类/
//! ScaleText/MarkerNorthArrow/MapTitle）的严格读取子集。
//!
//! 证据来源：`docs/arcmap-10.1-legend-family.md`（2026-11-16 本轮研究记录）。
//! 二进制证据为 Map.dll 10.1.0.3035（SHA-256 `1c0675cc…b1bb8`，与既有基线
//! 一致）的静态反编译；各coclass 的身份经 esri.clsid.ecfg 声明模块 +
//! GetClassID 指令写出（或 RTTI TD→COL→identity 虚表 +0x14）三方互证。
//! 各类 Load 先读**自己的版本 short**，再调 MapSurround 基类共享前缀
//! （[`read_map_surround_common_prefix_10_1`]，`0x794413d0`），随后读各自
//! 尾段；Save 侧对称（版本经静态常量或 `AfStreamGetSaveVersion` 版本表）。
//!
//! **样本边界（先声明）**：仓库参考样本 `samples/测试底图.mxd` 的
//! MapSurround 循环计数为 0，本模块全部类 CLSID 在全流 0 命中，全部布局
//! 结论**无样本字节佐证**，仅有反编译一手证据；单元测试全部使用合成输入，
//! 不得声称样本验证。
//!
//! ## 持久化入口与字段序摘要（详见研究文档）
//!
//! | 类 | Load 实体 | Save 实体 | 版本门（读侧） | 10.1 写侧版本 |
//! | --- | --- | --- | --- | --- |
//! | LegendFormat `{7A3F91E5}` | `0x793e0c50` | `0x793e0ec0` | 有符号 >2 拒绝 | 表 `[1,1,1,1,1,2]` → 2 |
//! | Scalebar `{7A3F91DB}` | `0x794460b0` | `0x79446550` | 有符号 >1 拒绝 | 恒写 1 |
//! | ScaleText `{7A3F91DC}` | `0x79457410` | `0x794576a0` | 有符号 >3 拒绝 | 表 `[2,2,2,3]` → 3 |
//! | MarkerNorthArrow `{7A3F91DD}` | `0x79444b80` | `0x79444ca0` | 无拒绝门 | 恒写 2 |
//! | MapTitle `{7A3F91DF}` | `0x794426f0` | `0x79442740` | 无拒绝门 | 恒写 1 |
//! | Hollow/Alternating/DoubleAlternating `{6589F143/147/148}` | `0x793a1be0`（三类共享） | `0x793a1c60`/`0x793b3410` | 有符号 >1 拒绝 | 恒写 1 |
//! | SingleDivisionScaleBar `{6589F146}` | `0x79458830` | `0x794588b0` | 有符号 >1 拒绝 | 恒写 1 |
//!
//! 比例尺子类在自身 short 之后调**基类装载链**（全部含共同前缀）：基类
//! 段（Load `0x79451120`，版本门有符号 >6 拒绝，写侧表 `[3,3,3,3,4,6]` →
//! 10.1 恒写 6）→ 中段（Hollow/Alt/DblAlt 共享 `0x793b3bf0`，SingleDiv
//! `0x79459000`；各读 short + double + 1..2 个 IFillSymbol）→ 尾段（共享
//! `0x79454ee0`，版本门有符号 >2 拒绝，写侧恒写 2；2 个 ILineSymbol +
//! double ×2 + int32 ×2）。MarkerNorthArrow 在自身 short 之后调
//! BaseNorthArrow::Load（`0x793a3b90`，版本门有符号 >4 拒绝，写侧表
//! `[3,3,3,3,3,4]` → 10.1 恒写 4）。
//!
//! 嵌套对象槽按已闭合读取器分派：ITextSymbol 新对象且类标识为 TextSymbol
//! 时整体消费（[`crate::objects::element_body`]）、IFont 槽为 OLE StdFont
//! 时整体消费（[`crate::objects::ole_font`]）、ITextElement/IMarkerElement
//! 同理、IPoint 槽经几何读取器、ILinePatch/IAreaPatch 槽经
//! [`crate::layers::patch`]、INumberFormat 槽仅分派 NumericFormat、
//! ISymbol 族槽经 [`crate::objects::display_symbol::read_symbol_slot_full_10_1`]
//! 全量分派；其余实现类新对象为停止点（成功返回，游标回退到槽位起点）。
//!
//! 与 [`crate::layers::legend_item`] 的分派差异（写给整合轮）：本模块的
//! ITextSymbol/INumberFormat 槽分派已闭合类，而 legend_item（Horizontal-
//! LegendItem）在这些槽上一律停止；整合轮建议把 legend_item 的槽分派对齐
//! 到本模块口径，并复用本模块的 BaseLegendItem 字段序读取器消除副本。
//!
//! 调用约定与事务性：调用者已用
//! [`crate::storage::object_stream::read_header_10_1`] 读取对象头、比对
//! 相应 `*_CLASS_ID` 常量并取得键，从对象头之后的位置传入 Reader。停止点
//! 是成功返回（游标回退到槽位起点、该键不保留）；截断、版本超限为错误，
//! 游标与登记表整体不动。`max_bytes` 约束各 String 声明长度与
//! [`read_symbol_slot_full_10_1`] 的透传，`usize::MAX` 表示不额外设限。
//!
//! 未解决问题（详见研究文档开放项）：全部标量字段的业务语义未定性；
//! Scalebar 三个 IFont 槽、ScaleText 两个字符串等的候选语义按类名与写侧
//! 槽位推断；版本短体形态（全部 <10.1 写侧版本）无字节佐证；共同前缀的
//! 版本门语义沿用 [`read_map_surround_common_prefix_10_1`]。全部结论为
//! 静态反编译观察，未经目标软件运行验证，不得声称已验证。

use crate::layers::patch::{
    AREA_PATCH_CLASS_ID, LINE_PATCH_CLASS_ID, PatchBody10_1, read_patch_body_10_1,
};
use crate::maps::map_surround::{
    MapSurroundCommonPrefix10_1, read_map_surround_common_prefix_10_1,
};
use crate::objects::display_symbol::{
    DisplaySlotKind10_1, MARKER_SYMBOL_CLASSES, MAX_SYMBOL_NESTING_DEPTH, SymbolSlotFull10_1,
    SymbolStop10_1, read_symbol_slot_full_10_1, slot_full_stop_10_1,
};
use crate::objects::element_body::{
    MARKER_ELEMENT_CLASS_ID, MarkerElementBody10_1, TEXT_ELEMENT_CLASS_ID, TEXT_SYMBOL_CLASS_ID,
    TextElementBody10_1, TextSymbolBody10_1, read_marker_element_body_10_1,
    read_text_element_body_10_1, read_text_symbol_body_10_1,
};
use crate::objects::geometry::{POINT_CLASS_ID, PointBody10_1, read_point_body_10_1};
#[cfg(test)]
use crate::objects::number_format::NUMERIC_FORMAT_CLASS_ID;
use crate::objects::number_format::NumericFormatBody10_1;
use crate::objects::number_format::{NumberFormatSlot10_1, read_number_format_body_for_class_10_1};
use crate::objects::ole_font::{STDFONT_CLASS_ID, StdFontBody10_1, read_std_font_body_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[path = "map_surround/family/filled_scalebar.rs"]
mod filled_scalebar;
pub use filled_scalebar::*;

#[path = "map_surround/family/scale_line.rs"]
mod scale_line;
pub use scale_line::*;

#[path = "map_surround/family/scale_text.rs"]
mod scale_text;
pub use scale_text::*;

#[path = "map_surround/family/scalebar.rs"]
mod scalebar;
pub use scalebar::*;

#[cfg(test)]
#[path = "map_surround/family/tests/mod.rs"]
mod tests;

/// LegendFormat 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{7A3F91E5-B9E3-11D1-8756-0000F8751720}`。证据：
/// esri.clsid.ecfg 声明（模块 Map.dll，类名 LegendFormat）；Map.dll
/// GetClassID `0x793dfd50` 写出（`DAT_79485128/79485130`）。样本全流
/// 0 命中。
pub const LEGEND_FORMAT_CLASS_ID: [u8; 16] = [
    0xe5, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20,
];

/// Scalebar 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{7A3F91DB-B9E3-11D1-8756-0000F8751720}`。证据：
/// esri.clsid.ecfg 声明（模块 Map.dll）；Map.dll GetClassID `0x79446040`
/// 写出（`DAT_794850c8/794850d0`）。样本全流 0 命中。
pub const SCALEBAR_CLASS_ID: [u8; 16] = [
    0xdb, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20,
];

/// ScaleText 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{7A3F91DC-B9E3-11D1-8756-0000F8751720}`。证据：
/// GetClassID `0x79455970` 写出（`DAT_794850d8/794850e0`）。样本全流
/// 0 命中。
pub const SCALE_TEXT_CLASS_ID: [u8; 16] = [
    0xdc, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20,
];

/// MarkerNorthArrow 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{7A3F91DD-B9E3-11D1-8756-0000F8751720}`。证据：
/// esri.clsid.ecfg 声明（模块 Map.dll）；identity 虚表 +0x14 槽
/// `0x79444b40` 写出 `DAT_794850e8/794850f0`（该 CLSID）。样本全流 0 命中。
pub const MARKER_NORTH_ARROW_CLASS_ID: [u8; 16] = [
    0xdd, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20,
];

/// MapTitle 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{7A3F91DF-B9E3-11D1-8756-0000F8751720}`。证据：
/// esri.clsid.ecfg 声明（模块 Map.dll）；identity 虚表 +0x14 槽
/// `0x794426b0` 写出 `DAT_79485108/79485110`（该 CLSID）。样本全流 0 命中。
pub const MAP_TITLE_CLASS_ID: [u8; 16] = [
    0xdf, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20,
];

/// HollowScaleBar 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{6589F143-F7F7-11D2-B872-00600802E603}`。证据：
/// esri.clsid.ecfg 声明（模块 Map.dll）；GetClassID `0x793c5ea0` 写出
/// （`DAT_79483b24/79483b2c`）。样本全流 0 命中。
pub const HOLLOW_SCALEBAR_CLASS_ID: [u8; 16] = [
    0x43, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02, 0xe6, 0x03,
];

/// SingleDivisionScaleBar 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{6589F146-F7F7-11D2-B872-00600802E603}`。证据：
/// GetClassID `0x79457db0` 写出（`DAT_794850b8/794850c0`）。样本全流
/// 0 命中。
pub const SINGLE_DIVISION_SCALEBAR_CLASS_ID: [u8; 16] = [
    0x46, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02, 0xe6, 0x03,
];

/// AlternatingScaleBar 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{6589F147-F7F7-11D2-B872-00600802E603}`。证据：
/// GetClassID `0x793a12b0` 写出（`DAT_79481430/79481438`）。样本全流
/// 0 命中。
pub const ALTERNATING_SCALEBAR_CLASS_ID: [u8; 16] = [
    0x47, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02, 0xe6, 0x03,
];

/// DoubleAlternatingScaleBar 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{6589F148-F7F7-11D2-B872-00600802E603}`。证据：
/// GetClassID `0x793b2950` 写出（`DAT_79482900/79482908`）。样本全流
/// 0 命中。
pub const DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID: [u8; 16] = [
    0x48, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02, 0xe6, 0x03,
];

/// ScaleLine `{6589F140-F7F7-11D2-B872-00600802E603}`，见续查记录。
pub const SCALE_LINE_CLASS_ID: [u8; 16] = [
    0x40, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02, 0xe6, 0x03,
];
/// SteppedScaleLine `{6589F141-F7F7-11D2-B872-00600802E603}`。
pub const STEPPED_SCALE_LINE_CLASS_ID: [u8; 16] = [
    0x41, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02, 0xe6, 0x03,
];

/// 版本门上限：Scalebar/比例尺子类自身版本（有符号 >1 拒绝；Save 恒写 1）。
const MAX_OWN_VERSION_1: i16 = 1;
/// 版本门上限：BaseNorthArrow 版本（有符号 >4 拒绝；10.1 写 4）。
const MAX_BASE_NORTH_ARROW_VERSION: i16 = 4;
/// 版本门上限：比例尺子类基类段版本（有符号 >6 拒绝；10.1 写 6）。
const MAX_SCALEBAR_BASE_VERSION: i16 = 6;
/// 版本门上限：比例尺子类中段版本（有符号 >1 拒绝；Save 恒写 1）。
const MAX_SCALEBAR_MID_VERSION: i16 = 1;
/// 版本门上限：比例尺子类尾段版本（有符号 >2 拒绝；Save 恒写 2）。
const MAX_SCALEBAR_TAIL_VERSION: i16 = 2;

/// 族内对象槽的通用分类结果：空标记 / 回引 / 已闭合类整体消费 / 其余类
/// 停止点（`Unsupported`，游标已回退到槽位起点）。
#[derive(Debug, Clone, PartialEq)]
pub enum SlotEntry10_1<T> {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。字体槽优先保留该键的登记类。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新对象且类标识为分派目标类：已整体消费其对象体。
    Body(Box<T>),
    /// 新对象但类标识非分派目标类：停止点，游标回退到槽位起点、该键
    /// 不保留。
    Unsupported { class_id: [u8; 16], key: u32 },
}

/// 族读取的停止原因（体内在首个不可闭合处停止，非错误）。
///
/// C 轮接线起被 map_object 的 MapSuffixStop（Copy）携带，补 `Copy`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyStop10_1 {
    /// 第 `slot` 个对象槽（槽名诊断用）出现新对象且类体未闭合；游标已
    /// 回退到该槽位起点。
    SlotUnsupported {
        /// 槽名（诊断用，如 `"title_symbol(ITextSymbol)"`）。
        slot: &'static str,
        class_id: [u8; 16],
        key: u32,
    },
    /// MarkerElement 的内层读取未完成；具体原因保存在元素体的 stop 字段。
    MarkerElementIncomplete,
    /// 旧版 IMarkerSymbol 槽或其嵌套体未完成。
    LegacyMarkerSymbol(SymbolStop10_1),
    /// 比例尺的填充或线符号槽未完整读取。
    ScalebarSymbol(SymbolStop10_1),
}

impl FamilyStop10_1 {
    /// 停止原因的固定说明（供诊断直接输出）。
    pub fn describe(self) -> String {
        match self {
            Self::MarkerElementIncomplete => {
                "MarkerNorthArrow 的 MarkerElement 体内停止；详情见元素体".to_owned()
            }
            Self::ScalebarSymbol(reason) => format!("比例尺符号槽停止：{reason:?}"),
            Self::LegacyMarkerSymbol(reason) => {
                format!("MarkerNorthArrow 的旧版符号槽停止：{reason:?}")
            }
            Self::SlotUnsupported {
                slot,
                class_id,
                key,
            } => {
                let id: String = class_id.iter().map(|byte| format!("{byte:02x}")).collect();
                format!(
                    "MapSurround 族对象体的 {slot} 槽为新对象（类 {id}，键 {key}）：实现类\
                     体未闭合，停止并保留剩余"
                )
            }
        }
    }
}

/// 对象槽通用读取：空标记/回引分类；新对象类标识命中 `target_class` 时
/// 经 `read_body`（收到槽位对象键）整体消费，否则停止（游标回退到槽位
/// 起点、该键不保留）。
///
/// 返回槽分类与停止原因（`Some` 时调用者终止后续字段读取）。
fn read_typed_slot_10_1<T>(
    reader: &mut Reader<'_>,
    _max_bytes: usize,
    table: &mut RefTable10_1,
    slot: &'static str,
    target_class: &[u8; 16],
    read_body: impl FnOnce(&mut Reader<'_>, &mut RefTable10_1, u32) -> io::Result<T>,
) -> io::Result<(SlotEntry10_1<T>, Option<FamilyStop10_1>)> {
    read_checked_family_slot(reader, table, slot, target_class, |r, t, k| {
        read_body(r, t, k).map(Some)
    })
}

fn read_scalebar_font_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    slot: &'static str,
) -> io::Result<(SlotEntry10_1<StdFontBody10_1>, Option<FamilyStop10_1>)> {
    let (mut entry, stop) = read_typed_slot_10_1(
        reader,
        max_bytes,
        table,
        slot,
        &STDFONT_CLASS_ID,
        |reader, _, _| read_std_font_body_10_1(reader, max_bytes),
    )?;
    if let SlotEntry10_1::BackReference { class_id, key } = &mut entry
        && let Some(registered) = table.registered_class(*key)
    {
        // ObjectStream 查询的是键命中的实例，记录其已知登记类。
        *class_id = registered;
    }
    Ok((entry, stop))
}

fn read_family_text_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    slot: &'static str,
) -> io::Result<(SlotEntry10_1<TextSymbolBody10_1>, Option<FamilyStop10_1>)> {
    read_checked_family_slot(reader, table, slot, &TEXT_SYMBOL_CLASS_ID, |r, t, _| {
        let body = read_text_symbol_body_10_1(r, max_bytes, t)?;
        Ok(body.stop.is_none().then_some(body))
    })
}

fn read_checked_family_slot<T>(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
    slot: &'static str,
    target_class: &[u8; 16],
    read_body: impl FnOnce(&mut Reader<'_>, &mut RefTable10_1, u32) -> io::Result<Option<T>>,
) -> io::Result<(SlotEntry10_1<T>, Option<FamilyStop10_1>)> {
    read_dispatched_family_slot(reader, table, slot, |r, t, class_id, key| {
        if class_id == *target_class {
            read_body(r, t, key)
        } else {
            Ok(None)
        }
    })
}

fn read_dispatched_family_slot<T>(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
    slot: &'static str,
    read_body: impl FnOnce(&mut Reader<'_>, &mut RefTable10_1, [u8; 16], u32) -> io::Result<Option<T>>,
) -> io::Result<(SlotEntry10_1<T>, Option<FamilyStop10_1>)> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let entry = match read_object_entry_10_1(&mut trial, &mut staged)? {
        ObjectEntry10_1::Null => SlotEntry10_1::Null,
        ObjectEntry10_1::BackReference { class_id, key } => {
            SlotEntry10_1::BackReference { class_id, key }
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            let Some(body) = read_body(&mut trial, &mut staged, class_id, key)? else {
                return Ok((
                    SlotEntry10_1::Unsupported { class_id, key },
                    Some(FamilyStop10_1::SlotUnsupported {
                        slot,
                        class_id,
                        key,
                    }),
                ));
            };
            SlotEntry10_1::Body(Box::new(body))
        }
    };
    *reader = trial;
    *table = staged;
    Ok((entry, None))
}

fn read_family_number_format(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<(
    SlotEntry10_1<NumericFormatBody10_1>,
    Option<Box<NumberFormatSlot10_1>>,
    Option<FamilyStop10_1>,
)> {
    let (slot, stop) = read_dispatched_family_slot(
        reader,
        table,
        "number_format(INumberFormat)",
        |r, t, id, key| read_number_format_body_for_class_10_1(r, max_bytes, t, id, key),
    )?;
    let (numeric, other) = match slot {
        SlotEntry10_1::Null => (SlotEntry10_1::Null, None),
        SlotEntry10_1::BackReference { class_id, key } => {
            (SlotEntry10_1::BackReference { class_id, key }, None)
        }
        SlotEntry10_1::Unsupported { class_id, key } => {
            (SlotEntry10_1::Unsupported { class_id, key }, None)
        }
        SlotEntry10_1::Body(body) => match *body {
            NumberFormatSlot10_1::NumericFormat(body) => (SlotEntry10_1::Body(body), None),
            _ => (SlotEntry10_1::Null, Some(body)),
        },
    };
    Ok((numeric, other, stop))
}

/// 从对象头之后的位置读取 MapTitle（地图标题）对象体。
///
/// 字段序（Load `0x794426f0` / Save `0x79442740`）：① int16 自身版本
/// （Load 保留全部位模式；Save 恒写 1，见 `DAT_79480d48`）→ ② MapSurround 族共同前缀（含其
/// 自身的版本 short/String/IMap 槽/条件字段）。**MapTitle 的持久化体
/// 到此完结**（Save 侧同构：短 + 共同前缀 Save `0x79441510`）。
pub fn read_map_title_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<MapTitleBody10_1> {
    read_map_title_body(reader, max_bytes, table, key)
}

pub(super) fn read_map_title_body<K>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: K,
) -> io::Result<MapTitleBody10_1<K>> {
    let mut trial = reader.clone();
    // 原生仅检查 short 读取成功，随后无条件委派给共同前缀。
    let version = trial.read_u16_le()?;
    let common = read_map_surround_common_prefix_10_1(&mut trial, max_bytes, table)?;
    *reader = trial;
    Ok(MapTitleBody10_1 {
        key,
        version,
        common,
    })
}

/// MapTitle 对象体（Load `0x794426f0` 全部字段，体完全闭合）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapTitleBody10_1<K = u32> {
    /// 对象头键，无键扩展使用单元类型。
    pub key: K,
    /// int16 自身版本的无符号位模式（原生无拒绝门；Save 恒写 1）。
    pub version: u16,
    /// MapSurround 族共同前缀（第 2 字段起，含其版本门条件字段）。
    pub common: MapSurroundCommonPrefix10_1,
}

/// 从对象头之后的位置读取 MarkerNorthArrow（标记指北针）对象体。
///
/// 字段序（Load `0x79444b80` / Save `0x79444ca0`）：① int16 自身版本
/// （有符号分支，无单独拒绝门；Save 恒写 2（`DAT_79480d44`））→ ② BaseNorthArrow 基类段（Load `0x793a3b90`）：int16
/// 基类版本（有符号 >4 拒绝；Save 版本表 `DAT_79480ea0`=[3,3,3,3,3,4] →
/// 10.1 恒写 4）→ 共同前缀 → double（`−0x2c`）→ double（`−0x24`）→
/// [基类版本 ≥2] double（`−0x1c`；<2 内存清零不读流）→ [≥3] IPoint 槽
/// （`−0x14`，请求 IID `{1B077915-…}`；<3 内存释放不读流）→ [≥4] int32
/// （`−0x34`；<4 内存清零）→ ③ 自身版本 <2（10.1 写侧不生成）：int32 读入
/// 即丢 + IMarkerSymbol 槽（请求 IID `{E6BDAA7C-…}`，经虚表 setter 装入
/// `−0x1c`）→ ④ 自身版本 ≥2：IMarkerElement 槽（`−0x1c`，请求 IID
/// `{530FD711-…}`）。
pub fn read_marker_north_arrow_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<MarkerNorthArrowBody10_1> {
    read_marker_north_arrow_body(reader, max_bytes, table, key)
}

pub(super) fn read_marker_north_arrow_body<K>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: K,
) -> io::Result<MarkerNorthArrowBody10_1<K>> {
    let start = reader.position();
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("MarkerNorthArrow 对象体 offset 0x{start:x}: {reason}"),
        )
    };

    let version = trial.read_u16_le()? as i16;
    let base_version = trial.read_u16_le()? as i16;
    if base_version > MAX_BASE_NORTH_ARROW_VERSION {
        return Err(invalid(format!("不支持的指北针基类版本 {base_version}")));
    }
    let common = read_map_surround_common_prefix_10_1(&mut trial, max_bytes, &mut staged)?;
    let base_double_a = trial.read_f64_le()?;
    let base_double_b = trial.read_f64_le()?;
    let mut base_double_c = None;
    if base_version >= 2 {
        base_double_c = Some(trial.read_f64_le()?);
    }
    let mut base_point: SlotEntry10_1<PointBody10_1> = SlotEntry10_1::Null;
    let mut stop = None;
    if base_version >= 3 {
        let (slot, reason) = read_typed_slot_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            "base_point(IPoint)",
            &POINT_CLASS_ID,
            |reader, table, _key| read_point_body_10_1(reader, max_bytes, table),
        )?;
        base_point = slot;
        stop = reason;
    }
    let mut base_int32 = None;
    if stop.is_none() && base_version >= 4 {
        base_int32 = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
    }

    // 3. 自身版本分支。
    let mut legacy_marker_long = None;
    let mut legacy_marker = SymbolSlotFull10_1::Null;
    let mut marker_element: SlotEntry10_1<MarkerElementBody10_1> = SlotEntry10_1::Null;
    if stop.is_none() {
        if version < 2 {
            legacy_marker_long = Some(trial.read_u32_le()? as i32);
            use crate::storage::object_stream::{ObjectHeader, read_header_10_1};

            legacy_marker = match read_header_10_1(&mut trial.clone())? {
                ObjectHeader::Object { class_id, key }
                    if !MARKER_SYMBOL_CLASSES
                        .contains(&staged.registered_class(key).unwrap_or(class_id)) =>
                {
                    SymbolSlotFull10_1::Unsupported { class_id, key }
                }
                _ => read_symbol_slot_full_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    MAX_SYMBOL_NESTING_DEPTH,
                )?,
            };
            stop = slot_full_stop_10_1(&legacy_marker, DisplaySlotKind10_1::MarkerSymbol)
                .map(FamilyStop10_1::LegacyMarkerSymbol);
        } else {
            let (slot, reason) = read_typed_slot_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                "marker_element(IMarkerElement)",
                &MARKER_ELEMENT_CLASS_ID,
                |reader, table, _key| read_marker_element_body_10_1(reader, max_bytes, table),
            )?;
            stop = reason.or_else(|| match &slot {
                SlotEntry10_1::Body(body) if body.stop.is_some() => {
                    Some(FamilyStop10_1::MarkerElementIncomplete)
                }
                _ => None,
            });
            marker_element = slot;
        }
    }

    let remaining = trial.remaining();
    *reader = trial;
    *table = staged;
    Ok(MarkerNorthArrowBody10_1 {
        key,
        version: version as u16,
        base_version: base_version as u16,
        common,
        base_double_a,
        base_double_b,
        base_double_c,
        base_point,
        base_int32,
        legacy_marker_long,
        legacy_marker,
        marker_element,
        stop,
        remaining_bytes: remaining,
    })
}

/// MarkerNorthArrow 对象体（Load `0x79444b80` 全部字段，体完全闭合）。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerNorthArrowBody10_1<K = u32> {
    /// 对象头键。
    pub key: K,
    /// 自身版本位模式，按有符号值选择标记槽。
    pub version: u16,
    /// 基类版本位模式，有符号上限为 4。
    pub base_version: u16,
    /// MapSurround 族共同前缀。
    pub common: MapSurroundCommonPrefix10_1,
    /// INorthArrow.Size 的持久化缓存值。
    pub base_double_a: f64,
    /// INorthArrow.Angle。
    pub base_double_b: f64,
    /// 基类版本 ≥2 的 INorthArrow.CalibrationAngle。
    pub base_double_c: Option<f64>,
    /// 基类版本 ≥3 的 INorthArrow.ReferenceLocation。
    pub base_point: SlotEntry10_1<PointBody10_1>,
    /// 基类版本 ≥4 的 int32（`−0x34`，位模式；<4 不读流）。
    pub base_int32: Option<i32>,
    /// 自身版本 <2 的 IMarkerSymbol 槽（10.1 写侧不可达；停止向外传播）。
    /// 旧标记符号前的 LONG 原值。10.1 Load 读入后弃用。
    pub legacy_marker_long: Option<i32>,
    pub legacy_marker: SymbolSlotFull10_1,
    /// 自身版本 ≥2 的 IMarkerElement 槽（`−0x1c`；标记元素候选）。
    pub marker_element: SlotEntry10_1<MarkerElementBody10_1>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<FamilyStop10_1>,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}

/// 从对象头之后的位置读取 LegendFormat（图例格式）对象体。
///
/// 字段序（Load `0x793e0c50` / Save `0x793e0ec0`，逐段对称）：① int16
/// 版本（有符号 >2 拒绝；Save 版本表 `DAT_79480db8`=[1,1,1,1,1,2] →
/// 10.1 恒写 2）→ ② int16（`−0x8c`，原样保留）→ ③ ITextSymbol 槽
/// （`−0x88`，请求 IID `{A80B5E91-…}`；标题符号候选）→ ④ int32（`−0x84`）
/// → ⑤ double ×11（`−0x7c..−0x2c`）→ ⑥ ILinePatch 槽（`−0x14`，请求 IID
/// `{BEB4EDB7-…}`）→ ⑦ IAreaPatch 槽（`−0x10`，请求 IID `{BEB4EDB6-…}`）
/// → ⑧ int16（`−0xc`）→ ⑨ 版本 ≥2：double ×2（`−0x24/−0x1c`；<2 内存
/// 清零不读流）。
///
/// 接入点提示（写给整合轮）：本读取器即 `map_surround::read_legend_prefix_10_1`
/// 的 ILegendFormat 槽（`LegendStop10_1::LegendFormatBody` 停止点）与
/// LegendClassFormat 尾段族之外 Legend 体其余 ILegendFormat 槽的分派目标。
pub fn read_legend_format_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<LegendFormatBody10_1> {
    read_legend_format_body(reader, max_bytes, table, key)
}

pub(super) fn read_legend_format_body<K>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: K,
) -> io::Result<LegendFormatBody10_1<K>> {
    let start = reader.position();
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("LegendFormat 对象体 offset 0x{start:x}: {reason}"),
        )
    };

    // 1. 版本 short：有符号 `2 < v` 拒绝。
    let version = trial.read_u16_le()?;
    let signed_version = version as i16;
    if signed_version > 2 {
        return Err(invalid(format!(
            "版本位模式 {version}（0x{version:04x}）超出 LegendFormat::Load 接受范围（有符号 \
             >2 拒绝 0x80004005；Save 版本表 DAT_79480db8 = [1,1,1,1,1,2]，10.1 恒写 2）"
        )));
    }

    // 2. int16（−0x8c，原样保留）。
    let extra_short = trial.read_u16_le()?;

    // 3. ITextSymbol 槽（−0x88）。
    let (title_symbol, mut stop) = read_family_text_slot(
        &mut trial,
        max_bytes,
        &mut staged,
        "title_symbol(ITextSymbol)",
    )?;

    // 4. int32（−0x84）。
    let mut raw_int32 = None;
    if stop.is_none() {
        raw_int32 = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
    }

    // 5. double ×11（−0x7c..−0x2c）。
    let mut doubles = [0_f64; 11];
    if stop.is_none() {
        for slot in &mut doubles {
            *slot = trial.read_f64_le()?;
        }
    }

    // 6./7. ILinePatch / IAreaPatch 槽。
    let read_patch = |reader: &mut Reader<'_>, table: &mut RefTable10_1, key| {
        let body = read_patch_body_10_1(reader, max_bytes, table, key)?;
        Ok(body.stop.is_none().then_some(body))
    };
    let mut line_patch: SlotEntry10_1<PatchBody10_1> = SlotEntry10_1::Null;
    let mut area_patch: SlotEntry10_1<PatchBody10_1> = SlotEntry10_1::Null;
    if stop.is_none() {
        let (slot, reason) = read_checked_family_slot(
            &mut trial,
            &mut staged,
            "line_patch(ILinePatch)",
            &LINE_PATCH_CLASS_ID,
            read_patch,
        )?;
        line_patch = slot;
        stop = reason;
    }
    if stop.is_none() {
        let (slot, reason) = read_checked_family_slot(
            &mut trial,
            &mut staged,
            "area_patch(IAreaPatch)",
            &AREA_PATCH_CLASS_ID,
            read_patch,
        )?;
        area_patch = slot;
        stop = reason;
    }

    // 8. int16（−0xc）。
    let mut tail_short = None;
    if stop.is_none() {
        tail_short = Some(trial.read_u16_le()?);
    }

    // 9. 版本 ≥2：double ×2。
    let mut patch_doubles = None;
    if stop.is_none() && signed_version >= 2 {
        let a = trial.read_f64_le()?;
        let b = trial.read_f64_le()?;
        patch_doubles = Some([a, b]);
    }

    let remaining = trial.remaining();
    *reader = trial;
    *table = staged;
    Ok(LegendFormatBody10_1 {
        key,
        version,
        extra_short,
        title_symbol,
        raw_int32,
        doubles,
        line_patch,
        area_patch,
        tail_short,
        patch_doubles,
        stop,
        remaining_bytes: remaining,
    })
}

/// LegendFormat 对象体（Load `0x793e0c50` 全部字段，体完全闭合）。
#[derive(Debug, Clone, PartialEq)]
pub struct LegendFormatBody10_1<K = u32> {
    /// 对象头键，无键扩展使用单元类型。
    pub key: K,
    /// int16 版本的原始位模式（原生有符号 >2 拒绝；负值走旧分支）。
    pub version: u16,
    /// ILegendFormat.ShowTitle 的原始 short 位模式。
    pub extra_short: u16,
    /// ILegendFormat.TitleSymbol。
    pub title_symbol: SlotEntry10_1<TextSymbolBody10_1>,
    /// ILegendFormat.TitlePosition 的枚举值。
    pub raw_int32: Option<i32>,
    /// 依次为 TitleGap、VerticalItemGap、HorizontalItemGap、LayerNameGap、GroupGap、
    /// HeadingGap、TextGap、VerticalPatchGap、HorizontalPatchGap、DefaultPatchWidth、DefaultPatchHeight。
    pub doubles: [f64; 11],
    /// ILegendFormat.DefaultLinePatch。
    pub line_patch: SlotEntry10_1<PatchBody10_1>,
    /// ILegendFormat.DefaultAreaPatch。
    pub area_patch: SlotEntry10_1<PatchBody10_1>,
    /// ILegendLayout.ScaleGraphicsOnResize 的原始 short 位模式。
    pub tail_short: Option<u16>,
    /// 版本 ≥2 的 ILegendFormat2.LabelWidth 和 DescriptionWidth。
    pub patch_doubles: Option<[f64; 2]>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<FamilyStop10_1>,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}

fn read_scale_version(reader: &mut Reader<'_>, max: i16, label: &str) -> io::Result<i16> {
    let offset = reader.position();
    let value = reader.read_u16_le()? as i16;
    if value > max {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{label} 版本 {value} 在 0x{offset:x} 超出上限 {max}"),
        ));
    }
    Ok(value)
}
