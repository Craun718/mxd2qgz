//! ArcMap 10.1 线装饰、装饰元素与模板。

use super::*;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// Template 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{41093A71-CCE1-11D0-BFAA-0080C7E24280}`。证据：
/// esri.clsid 声明（DisplayCore.dll）；GetClassID `0x6eb87aa0` 写出（虚表
/// `0x6ec1114c`）；反编译立即数互证。请求接口 ITemplate `{7914E5F4}` 经
/// esriDisplay 类型库 dump 定名。样本中无实例，无字节佐证。
pub const TEMPLATE_CLASS_ID: [u8; 16] = [
    0x71, 0x3a, 0x09, 0x41, 0xe1, 0xcc, 0xd0, 0x11, 0xbf, 0xaa, 0x00, 0x80, 0xc7, 0xe2, 0x42, 0x80,
];

/// LineDecoration 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{533D88F5-0A1A-11D2-B27F-0000F878229E}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb5c0a0` 写出（虚表 `0x6ec0e4e4`）；反编译
/// 立即数互证。请求接口 ILineDecoration `{533D88F0}` 经类型库 dump 定名。
/// 样本中无实例，无字节佐证。
pub const LINE_DECORATION_CLASS_ID: [u8; 16] = [
    0xf5, 0x88, 0x3d, 0x53, 0x1a, 0x0a, 0xd2, 0x11, 0xb2, 0x7f, 0x00, 0x00, 0xf8, 0x78, 0x22, 0x9e,
];

/// SimpleLineDecorationElement 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{533D88F3-0A1A-11D2-B27F-0000F878229E}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb840e0` 写出（虚表 `0x6ec10d54`）；反编译
/// 立即数互证。默认元素接口 ILineDecorationElement `{533D88F2}` 经类型库
/// dump 定名。样本中无实例，无字节佐证。
pub const SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID: [u8; 16] = [
    0xf3, 0x88, 0x3d, 0x53, 0x1a, 0x0a, 0xd2, 0x11, 0xb2, 0x7f, 0x00, 0x00, 0xf8, 0x78, 0x22, 0x9e,
];

/// 请求 IID `{7914E5F4-C892-11D0-8BB6-080009EE4E41}` 的 16 字节内存序
/// （诊断对照用，不校验流内字节）。
///
/// MarkerLine/CartographicLine/HashLine 三类 Load 的中段 LoadObject 请求该
/// IID（反编译 `DAT_6ec0e0e8`）。接口名未定名；按符号属性面推断为 ITemplate
/// 候选（三类均有模板属性）。未经类型库定名，仅作对照。
pub const TEMPLATE_IID_CANDIDATE: [u8; 16] = [
    0xf4, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// 请求 IID `{533D88F0-0A1A-11D2-B27F-0000F878229E}` 的 16 字节内存序
/// （诊断对照用，不校验流内字节）。
///
/// 同三类 Load 的尾段 LoadObject 请求该 IID（反编译 `DAT_6ec0e0f8`）；esri
/// .clsid 中 LineDecoration coclass 为 `{533D88F5-0A1A-11D2-B27F-0000F878229E}`
/// （同族 Data1 相邻），接口名候选 ILineDecoration，未经类型库定名。
pub const LINE_DECORATION_IID_CANDIDATE: [u8; 16] = [
    0xf0, 0x88, 0x3d, 0x53, 0x1a, 0x0a, 0xd2, 0x11, 0xb2, 0x7f, 0x00, 0x00, 0xf8, 0x78, 0x22, 0x9e,
];

/// ITemplate / ILineDecoration 槽位条目的分类结果（第二轮起按类分派）。
#[derive(Debug, Clone, PartialEq)]
pub enum DecorationSlot10_1 {
    /// 16 字节全零类标识：空引用。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 Template 对象（体闭合；`0x6eb87ad0`）。
    Template(Box<TemplateBody10_1>),
    /// 新 LineDecoration 对象（体闭合；`0x6eb5c640`；体内元素槽停止经其
    /// `stop` 传播为嵌套未完整）。
    LineDecoration(Box<LineDecorationBody10_1>),
}

/// 读取 ITemplate / ILineDecoration 槽（MarkerLine/CartographicLine/HashLine
/// 三类共用的槽位）：空标记与回引可消费；新对象按类分派——Template/
/// LineDecoration 体已闭合则解析其体，其余实现类回退到槽位起点、不保留该
/// 键，以停止原因返回。
///
/// 返回 `(槽位, 停止)`：停止非 `None` 时槽位为 `None`（新对象的类标识与键
/// 在停止原因中）。`staged` 为调用者（体读取器）的 trial 登记表；回退时
/// 一并恢复，任何失败不修改登记表。`depth` 供嵌套体使用（Template 体无嵌
/// 套对象；LineDecoration → 元素 → 符号槽逐层下钻）。
pub(super) fn read_decoration_slot_10_1(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    staged: &mut RefTable10_1,
    depth: usize,
    kind: DisplaySlotKind10_1,
) -> io::Result<(Option<DecorationSlot10_1>, Option<SymbolStop10_1>)> {
    let origin = trial.clone();
    let saved = staged.clone();
    let mut forward = trial.clone();
    let entry = read_object_entry_10_1(&mut forward, staged)?;
    match entry {
        ObjectEntry10_1::Null => {
            *trial = forward;
            Ok((Some(DecorationSlot10_1::Null), None))
        }
        ObjectEntry10_1::BackReference { class_id, key } => {
            *trial = forward;
            Ok((
                Some(DecorationSlot10_1::BackReference { class_id, key }),
                None,
            ))
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            if depth == 0 {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "装饰槽位 offset 0x{:x}: 嵌套深度超过读取器限额 \
                         {MAX_SYMBOL_NESTING_DEPTH}（防栈溢出，非原生限制）",
                        origin.position()
                    ),
                ));
            }
            if class_id == TEMPLATE_CLASS_ID {
                let body = read_template_body_10_1(&mut forward, max_bytes, staged, key)?;
                *trial = forward;
                Ok((Some(DecorationSlot10_1::Template(Box::new(body))), None))
            } else if class_id == LINE_DECORATION_CLASS_ID {
                let body = read_line_decoration_body_10_1(
                    &mut forward,
                    max_bytes,
                    staged,
                    key,
                    depth - 1,
                )?;
                let slot = DecorationSlot10_1::LineDecoration(Box::new(body));
                // 体内容嵌套停止（元素槽未知类）以嵌套未完整原因传播；游标
                // 停在内层停止点（forward 已推进）。
                let stop = match &slot {
                    DecorationSlot10_1::LineDecoration(b) => {
                        b.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                            class_id: LINE_DECORATION_CLASS_ID,
                            key,
                        })
                    }
                    _ => None,
                };
                *trial = forward;
                Ok((Some(slot), stop))
            } else {
                // 未知装饰实现类：回退游标并丢弃该键登记。
                *trial = origin;
                *staged = saved;
                Ok((
                    None,
                    Some(SymbolStop10_1::Slot {
                        kind,
                        class_id,
                        key,
                    }),
                ))
            }
        }
    }
}

/// Template（DisplayCore.dll `0x6eb87ad0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct TemplateBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b280`=1）。
    pub version: u16,
    /// double → this−0x94（ITemplate::Interval）。
    pub interval: f64,
    /// 流内 int32 循环长度（PatternElementCount）。
    pub mark_count: u32,
    /// count × 16 字节（每个图案元素依次保存实段长度 mark、空段长度 Gap；
    /// Save 槽 this−0x88 数组）。
    pub marks: Vec<[f64; 2]>,
}

/// 从对象头之后的位置读取 10.1 Template 对象体，失败时不推进游标、不修改
/// 登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`TEMPLATE_CLASS_ID`] 并取得键
/// `key`。体全部为标量，无停止点：要么完整消费，要么失败（截断 / 版本
/// 超限 / 负或超限计数）。
pub fn read_template_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<TemplateBody10_1> {
    let _ = table; // Template 体无嵌套对象，登记表仅在签名上保持一致
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    let version = read_version_short(&mut trial, MAX_SYMBOL_VERSION, "Template", entry_offset)?;
    let interval = trial.read_f64_le()?;
    let mark_count = read_loop_count_10_1(&mut trial, max_bytes, "Template", entry_offset)?;
    let mut marks = Vec::with_capacity((mark_count as usize).min(4096));
    for _ in 0..mark_count {
        let mark = trial.read_f64_le()?;
        let gap = trial.read_f64_le()?;
        marks.push([mark, gap]);
    }

    *reader = trial;
    Ok(TemplateBody10_1 {
        key,
        version,
        interval,
        mark_count,
        marks,
    })
}

/// LineDecoration 元素数组中的单条目分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum LineDecorationElement10_1 {
    /// 16 字节全零类标识：空引用。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 SimpleLineDecorationElement 对象（闭合体；体内停止经其 `stop`
    /// 传播）。
    Element(Box<SimpleLineDecorationElementBody10_1>),
    /// 新对象但类标识不是 SimpleLineDecorationElement：游标已回退到该条目
    /// 起点、登记表未保留该键。
    Unsupported { class_id: [u8; 16], key: u32 },
}

/// LineDecoration（DisplayCore.dll `0x6eb5c640`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct LineDecorationBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b2ec`=1）。
    pub version: u16,
    /// 流内 int32 循环长度（元素数候选）。
    pub element_count: u32,
    /// count × LoadObject（ILineDecorationElement `{533D88F2-…}` → 集合
    /// this−0x1c）：仅 SimpleLineDecorationElement 体闭合，其余类 = 停止
    /// （游标停在停止条目起点，已解析条目保留）。
    pub elements: Vec<LineDecorationElement10_1>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 LineDecoration 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`LINE_DECORATION_CLASS_ID`] 并取得
/// 键 `key`。元素条目新对象且类标识为 SimpleLineDecorationElement 时递归
/// 解析其体（符号槽经 [`read_display_symbol_slot_10_1`] 分派）；其余新类
/// 是成功停止（游标停在该条目起点，其后条目不可达）。`depth` 为嵌套限额。
pub fn read_line_decoration_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<LineDecorationBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "LineDecoration",
        entry_offset,
    )?;
    let element_count =
        read_loop_count_10_1(&mut trial, max_bytes, "LineDecoration", entry_offset)?;
    let mut elements = Vec::with_capacity((element_count as usize).min(4096));
    let mut stop = None;
    for _ in 0..element_count {
        let origin = trial.clone();
        let saved = staged.clone();
        let mut forward = trial.clone();
        let entry = read_object_entry_10_1(&mut forward, &mut staged)?;
        let item = match entry {
            ObjectEntry10_1::Null => LineDecorationElement10_1::Null,
            ObjectEntry10_1::BackReference { class_id, key } => {
                LineDecorationElement10_1::BackReference { class_id, key }
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                if class_id == SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID {
                    if depth == 0 {
                        return Err(io::Error::new(
                            ErrorKind::InvalidInput,
                            format!(
                                "LineDecoration 元素槽 offset 0x{:x}: 嵌套深度超过 \
                                 读取器限额 {MAX_SYMBOL_NESTING_DEPTH}（防栈溢出，非原生限制）",
                                origin.position()
                            ),
                        ));
                    }
                    let body = read_simple_line_decoration_element_body_10_1(
                        &mut forward,
                        max_bytes,
                        &mut staged,
                        key,
                        depth - 1,
                    )?;
                    let item = LineDecorationElement10_1::Element(Box::new(body));
                    // 体内容嵌套停止（其符号槽）→ 本层停止传播，循环中止。
                    if let LineDecorationElement10_1::Element(b) = &item {
                        if b.stop.is_some() {
                            stop = Some(SymbolStop10_1::NestedIncomplete {
                                class_id: SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID,
                                key,
                            });
                        }
                    }
                    item
                } else {
                    // 其余 ILineDecorationElement 实现类体未闭合：回退该条目
                    // 并停止。
                    forward = origin;
                    staged = saved;
                    stop = Some(SymbolStop10_1::Slot {
                        kind: DisplaySlotKind10_1::LineDecorationElement,
                        class_id,
                        key,
                    });
                    LineDecorationElement10_1::Unsupported { class_id, key }
                }
            }
        };
        elements.push(item);
        trial = forward;
        if stop.is_some() {
            break;
        }
    }

    *table = staged;
    *reader = trial;
    Ok(LineDecorationBody10_1 {
        key,
        version,
        element_count,
        elements,
        stop,
    })
}

/// SimpleLineDecorationElement（DisplayCore.dll `0x6eb84120`）体的已确认
/// 字段。
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleLineDecorationElementBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b290`=1）。
    pub version: u16,
    /// byte → this−0x18，Rotate 原始值。
    pub byte_18: u8,
    /// byte → this−0x17，FlipFirst 原始值。
    pub byte_17: u8,
    /// byte → this−0x16，FlipAll 原始值。
    pub byte_16: u8,
    /// short → this−0x14，PositionAsRatio 原始值。
    pub short_14: i16,
    /// ISymbol 槽（Save 槽 this−0x24；MarkerSymbol）经
    /// [`read_symbol_slot_full_10_1`] 分派。
    pub symbol: Option<SymbolSlotFull10_1>,
    /// 流内 int32 循环长度（PositionCount）。
    pub position_count: u32,
    /// count × double（→ this−0x40 集合，Position）。`None` = 符号槽停止。
    pub positions: Option<Vec<f64>>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

impl SimpleLineDecorationElementBody10_1 {
    /// 是否旋转标记以跟随线方向。
    pub fn rotate(&self) -> bool {
        self.byte_18 != 0
    }

    /// 是否翻转首个标记。
    pub fn flip_first(&self) -> bool {
        self.byte_17 != 0
    }

    /// 是否翻转所有标记。
    pub fn flip_all(&self) -> bool {
        self.byte_16 != 0
    }

    /// 是否将位置解释为沿线比例。
    pub fn position_as_ratio(&self) -> bool {
        self.short_14 != 0
    }
}

/// 从对象头之后的位置读取 10.1 SimpleLineDecorationElement 对象体，失败时
/// 不推进游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对
/// [`SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID`] 并取得键 `key`。符号槽未知
/// 类或嵌套体停止时其后的位置数组不可达（成功停止，游标停在停止点）。
/// `depth` 为嵌套限额。
pub fn read_simple_line_decoration_element_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<SimpleLineDecorationElementBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "SimpleLineDecorationElement",
        entry_offset,
    )?;
    let byte_18 = trial.read_bytes(1)?[0];
    let byte_17 = trial.read_bytes(1)?[0];
    let byte_16 = trial.read_bytes(1)?[0];
    let short_14 = trial.read_u16_le()? as i16;
    // ISymbol 槽（经符号类分派；⑤ 请求 IID `{F3435802}`）。
    let (symbol, stop) = read_symbol_slot_with_kind_10_1(
        &mut trial,
        max_bytes,
        &mut staged,
        depth,
        DisplaySlotKind10_1::Symbol,
    )?;
    let mut position_count = 0;
    let mut positions = None;
    if stop.is_none() {
        position_count = read_loop_count_10_1(
            &mut trial,
            max_bytes,
            "SimpleLineDecorationElement",
            entry_offset,
        )?;
        let mut values = Vec::with_capacity((position_count as usize).min(4096));
        for _ in 0..position_count {
            values.push(trial.read_f64_le()?);
        }
        positions = Some(values);
    }

    *table = staged;
    *reader = trial;
    Ok(SimpleLineDecorationElementBody10_1 {
        key,
        version,
        byte_18,
        byte_17,
        byte_16,
        short_14,
        symbol: Some(symbol),
        position_count,
        positions,
        stop,
    })
}
