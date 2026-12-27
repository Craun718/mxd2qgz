//! ArcMap 10.1 简单、字符和箭头点符号。

use super::*;
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::storage::object_refs::RefTable10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self};

/// SimpleMarkerSymbol::Load 接受的最大版本：`2 < (short)ver` 有符号拒绝；
/// 样本 2。证据：DisplayCore.dll 实体 Load `0x6ebbefa0`（第七轮记录）。
const MAX_SIMPLE_MARKER_VERSION: i16 = 2;

/// SimpleMarkerSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E5FE-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid.ecfg 声明（模块 DisplayCore.dll）；DisplayCore.dll GetClassID
/// `0x6ebbf310` 写出；样本 `/Maps:0x403`（SimpleRenderer 体内 ISymbol 槽，
/// 键 36）与 LegendClass 体内的回引头逐字节相同（辅助观察）。
pub const SIMPLE_MARKER_SYMBOL_CLASS_ID: [u8; 16] = [
    0xfe, 0xe5, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// CharacterMarkerSymbol 实体版本上限：`4 < ver` 有符号拒绝；Save 版本表
/// `DAT_6ec0b270`（docVer 0..5 → …,4），10.1 写 4。
const MAX_CHARACTER_MARKER_VERSION: i16 = 4;

/// ArrowMarkerSymbol 实体版本上限：`2 < ver` 有符号拒绝；版本常量
/// `DAT_6ec0b314`=2（Save 恒写 2，含尾部 short）。
const MAX_ARROW_MARKER_VERSION: i16 = 2;

/// CharacterMarkerSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E600-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb9b9b0` 写出（虚表 `0x6ec11fa0`）。样本中
/// 无实例，无字节佐证。
pub const CHARACTER_MARKER_SYMBOL_CLASS_ID: [u8; 16] = [
    0x00, 0xe6, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// ArrowMarkerSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{88539431-E06E-11D1-B277-0000F878229E}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb3ef60` 写出（虚表 `0x6ec0c9dc`）。样本中
/// 无实例，无字节佐证。
pub const ARROW_MARKER_SYMBOL_CLASS_ID: [u8; 16] = [
    0x31, 0x94, 0x53, 0x88, 0x6e, 0xe0, 0xd1, 0x11, 0xb2, 0x77, 0x00, 0x00, 0xf8, 0x78, 0x22, 0x9e,
];

/// SimpleMarkerSymbol 体的停止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimpleMarkerSymbolStop10_1 {
    /// 首个 IColor 槽的新对象类标识不在五类闭合颜色集合（同族未知颜色类）：
    /// 游标回退到该槽位起点，其后的标量字段不可达。
    ColorUnsupported { class_id: [u8; 16], key: u32 },
    /// 第二个 IColor 槽（轮廓色）同类停止；首个颜色与标量段已消费。
    OutlineColorUnsupported { class_id: [u8; 16], key: u32 },
}

/// SimpleMarkerSymbol（DisplayCore.dll `0x6ebbefa0`，第七轮闭合）体的已确认
/// 字段。
#[derive(Debug, Clone, PartialEq)]
pub struct SimpleMarkerSymbolPrefix10_1 {
    /// 对象头键（样本 36）。
    pub key: u32,
    /// 体首 short 版本（样本 2）；有符号比较 >2 拒绝。
    pub version: u16,
    /// IColor 槽（主色）：空标记 / 回引 / 五类闭合颜色体 / 不支持停止。
    pub color: ColorSlot10_1,
    /// double → obj-0x6c（样本 6.0；Size 的存储值）。`None` = 首色槽停止。
    pub size: Option<f64>,
    /// ISimpleMarkerSymbol.Style（样本 0）。
    pub int32_a: Option<i32>,
    /// ISymbol.ROP2（样本 13）。
    pub int32_b: Option<i32>,
    /// MapLevel（样本 0）。
    pub int32_c: Option<i32>,
    /// 依次为 Angle、XOffset、YOffset 的存储值（样本均为 0）。
    pub doubles: Option<[f64; 3]>,
    /// Outline 的原始字节（样本 1）。
    pub byte_flag: Option<u8>,
    /// OutlineSize 的存储值（样本 1.0）。
    pub double_ratio: Option<f64>,
    /// 第二个 IColor 槽（轮廓色）。`None` = 在其之前已停止。
    pub outline_color: Option<ColorSlot10_1>,
    /// 版本 >1 的 RotateWithTransform 持久化值（样本 0xFFFF）。
    /// 原生加载完成后会根据用户配置覆盖内存值。
    pub rotate_short: Option<i16>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SimpleMarkerSymbolStop10_1>,
}

impl SimpleMarkerSymbolPrefix10_1 {
    /// 返回磁盘上的 RotateWithTransform 开关。
    pub fn stored_rotate_with_transform(&self) -> Option<bool> {
        self.rotate_short.map(|value| value != 0)
    }
}

/// 从对象头之后的位置读取 10.1 SimpleMarkerSymbol 对象体，失败时不推进游
/// 标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`SIMPLE_MARKER_SYMBOL_CLASS_ID`] 并
/// 取得键 `key`。两个 IColor 槽经 [`read_color_slot_10_1`] 分派（五类闭合
/// 颜色全部解析；接线轮起对象层共享，原实现位于 `feature_layer_tail`），
/// 新对象类标识不在闭合集合时是成功停止（停止原因携带类标识与键，游标回
/// 退到该槽位起点）；截断与版本超限为错误。
pub fn read_simple_marker_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<SimpleMarkerSymbolPrefix10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged_table = table.clone();

    // 1. 版本 short（有符号 >2 拒绝）。
    let version = read_version_short(
        &mut trial,
        MAX_SIMPLE_MARKER_VERSION,
        "SimpleMarkerSymbol",
        entry_offset,
    )?;

    // 2. 首个 IColor 槽（主色）：五类闭合颜色经分派整体解析；未知颜色类
    //    由分派内部回退到槽位起点、登记表不保留该键，此处映射为本体停止。
    let (color, stop) = match read_color_slot_10_1(&mut trial, max_bytes, &mut staged_table)? {
        ColorSlot10_1::Unsupported { class_id, key } => (
            ColorSlot10_1::Null,
            Some(SimpleMarkerSymbolStop10_1::ColorUnsupported { class_id, key }),
        ),
        other => (other, None),
    };

    // 3-8. 标量段：double、int32 ×3、double ×3、byte、double（前置停止时不
    //       读取）。
    let mut size = None;
    let mut int32_a = None;
    let mut int32_b = None;
    let mut int32_c = None;
    let mut doubles = None;
    let mut byte_flag = None;
    let mut double_ratio = None;
    let mut outline_color = None;
    let mut rotate_short = None;
    let mut stop = stop;
    if stop.is_none() {
        size = Some(trial.read_f64_le()?);
        int32_a = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        int32_b = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        int32_c = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        let mut values = [0_f64; 3];
        for slot in values.iter_mut() {
            *slot = trial.read_f64_le()?;
        }
        doubles = Some(values);
        byte_flag = Some(trial.read_bytes(1)?[0]);
        double_ratio = Some(trial.read_f64_le()?);

        // 9. 第二个 IColor 槽（轮廓色）：同一分派；停止时首个颜色与标量段
        //    已消费并保留，游标停在该槽位起点。
        outline_color = Some(
            match read_color_slot_10_1(&mut trial, max_bytes, &mut staged_table)? {
                ColorSlot10_1::Unsupported { class_id, key } => {
                    stop =
                        Some(SimpleMarkerSymbolStop10_1::OutlineColorUnsupported { class_id, key });
                    ColorSlot10_1::Null
                }
                other => other,
            },
        );

        // 10. 版本 >1 的 short（前置停止时不读取）。
        if stop.is_none() && (version as i16) > 1 {
            rotate_short = Some(trial.read_u16_le()? as i16);
        }
    }

    let result = SimpleMarkerSymbolPrefix10_1 {
        key,
        version,
        color,
        size,
        int32_a,
        int32_b,
        int32_c,
        doubles,
        byte_flag,
        double_ratio,
        outline_color,
        rotate_short,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// CharacterMarkerSymbol（DisplayCore.dll `0x6eb9b150`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct CharacterMarkerSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>4 原生拒绝（Save 版本表 `DAT_6ec0b270`，10.1 写 4）。
    pub version: u16,
    /// IColor 槽（→ this−0xc4）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// int32 → this−0xc0，CharacterIndex。
    pub int32_c0: i32,
    /// double → this−0xb4，Angle。
    pub double_b4: f64,
    /// double → this−0xac，Size。
    pub double_ac: f64,
    /// double → this−0xa4，XOffset。
    pub double_a4: f64,
    /// double → this−0x9c，YOffset。
    pub double_9c: f64,
    /// double → this−0x94，XScale。
    pub double_94: f64,
    /// double → this−0x8c，YScale。
    pub double_8c: f64,
    /// 版本 <3 的 IFont 槽（请求 IID `{BEF6E002-A874-101A-8BBA-…}`，
    /// Save 槽 this−0xbc；接线轮起 StdFont 分派，其余实现类 = 停止）。
    /// `None` = 版本 ≥3 或前置停止。
    pub font_slot_v3: Option<StdFontSlot10_1>,
    /// int32 → this−0x124，ROP2。`None` = 前置停止。
    pub int32_124: Option<i32>,
    /// int32 → this−0x11c，MapLevel。`None` = 前置停止。
    pub int32_11c: Option<i32>,
    /// 版本 >1 的 RotateWithTransform 原始 short → this−0x10c（读取后原生内存槽被
    /// `Symbol::GetDefaultRotateWithTransformValue` 覆盖，流内值读取即弃；
    /// 反汇编同 ArrowMarker）。`None` = 版本 ≤1 或前置停止。
    pub short_10c: Option<i16>,
    /// 版本 ≥3 的 String（字体名称）。`None` = 版本 <3 或前置停止。
    pub font_name: Option<String>,
    /// 版本 ≥3 的 int32 ×4（依次为 Bold、Italic、Underline、Strikethrough）。`None` = 版本 <3 或前置停止。
    pub font_ints_a: Option<[i32; 4]>,
    /// 版本 ≥3 的 short ×2（依次为 Weight、Charset）。
    /// `None` = 版本 <3 或前置停止。
    pub font_shorts: Option<[i16; 2]>,
    /// 版本 ≥3 的 int32 ×2（Size 的 CY 高、低 32 位）。
    /// `None` = 版本 <3 或前置停止。
    pub font_ints_b: Option<[i32; 2]>,
    /// 版本 >3 的第二 IFont 槽（Save 恒写同槽 this−0xbc 重写；接线轮起
    /// StdFont 分派，其余实现类 = 停止）。`None` = 版本 ≤3 或前置停止。
    pub font_slot_v5: Option<StdFontSlot10_1>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

impl CharacterMarkerSymbolBody10_1 {
    /// 按磁盘上的高、低字顺序还原 IFont::Size，单位为万分之一磅。
    pub fn font_size_cy(&self) -> Option<i64> {
        self.font_ints_b
            .map(|[high, low]| (i64::from(high) << 32) | i64::from(low as u32))
    }
}

/// 从对象头之后的位置读取 10.1 CharacterMarkerSymbol 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对
/// [`CHARACTER_MARKER_SYMBOL_CLASS_ID`] 并取得键 `key`。颜色槽 / 字体槽
/// （版本 <3 或 >3）新对象未知类为成功停止。版本分支（<3 字体对象 /
/// ≥3 字体描述符 / >3 字体对象重写）按反编译如实覆盖。
pub fn read_character_marker_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<CharacterMarkerSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_version_short(
        &mut trial,
        MAX_CHARACTER_MARKER_VERSION,
        "CharacterMarkerSymbol",
        entry_offset,
    )?;
    // ② IColor 槽（请求 IID `{20CD40B0}` → this−0xc4）。
    let color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let mut stop = color_slot_stop(color.as_ref().unwrap());
    // ③ helper 不读流；④-⑨ 标量段（颜色槽停止时不可达）。
    let mut int32_c0 = 0;
    let mut double_b4 = 0.0;
    let mut double_ac = 0.0;
    let mut double_a4 = 0.0;
    let mut double_9c = 0.0;
    let mut double_94 = 0.0;
    let mut double_8c = 0.0;
    let mut font_slot_v3 = None;
    let mut int32_124 = None;
    let mut int32_11c = None;
    let mut short_10c = None;
    let mut font_name = None;
    let mut font_ints_a = None;
    let mut font_shorts = None;
    let mut font_ints_b = None;
    let mut font_slot_v5 = None;
    if stop.is_none() {
        int32_c0 = read_i32_le(&mut trial)?;
        double_b4 = trial.read_f64_le()?;
        double_ac = trial.read_f64_le()?;
        double_a4 = trial.read_f64_le()?;
        double_9c = trial.read_f64_le()?;
        double_94 = trial.read_f64_le()?;
        double_8c = trial.read_f64_le()?;
        // ⑩ 版本 <3 的 IFontDisp 槽（接线轮起 StdFont 分派，其余类停止）。
        if (version as i16) < 3 {
            let (slot, inner) = read_std_font_slot_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                DisplaySlotKind10_1::Font,
            )?;
            font_slot_v3 = slot;
            if let Some(inner) = inner {
                stop = Some(inner);
            }
        }
    }
    if stop.is_none() {
        int32_124 = Some(read_i32_le(&mut trial)?);
        int32_11c = Some(read_i32_le(&mut trial)?);
        if version as i16 > 1 {
            // short 读取后原生覆盖内存槽（GetDefaultRotateWithTransformValue），
            // 流内位模式原样保留。
            short_10c = Some(trial.read_u16_le()? as i16);
        }
        if version as i16 >= 3 {
            font_name = Some(read_string_10_1(&mut trial, max_bytes)?);
            let mut a = [0_i32; 4];
            for slot in a.iter_mut() {
                *slot = read_i32_le(&mut trial)?;
            }
            font_ints_a = Some(a);
            let s1 = trial.read_u16_le()? as i16;
            let s2 = trial.read_u16_le()? as i16;
            font_shorts = Some([s1, s2]);
            let b1 = read_i32_le(&mut trial)?;
            let b2 = read_i32_le(&mut trial)?;
            font_ints_b = Some([b1, b2]);
        }
        if version as i16 > 3 {
            let (slot, inner) = read_std_font_slot_10_1(
                &mut trial,
                max_bytes,
                &mut staged,
                DisplaySlotKind10_1::Font,
            )?;
            font_slot_v5 = slot;
            if let Some(inner) = inner {
                stop = Some(inner);
            }
        }
    }

    *table = staged;
    *reader = trial;
    Ok(CharacterMarkerSymbolBody10_1 {
        key,
        version,
        color,
        int32_c0,
        double_b4,
        double_ac,
        double_a4,
        double_9c,
        double_94,
        double_8c,
        font_slot_v3,
        int32_124,
        int32_11c,
        short_10c,
        font_name,
        font_ints_a,
        font_shorts,
        font_ints_b,
        font_slot_v5,
        stop,
    })
}

/// ArrowMarkerSymbol（DisplayCore.dll `0x6eb3ec40`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct ArrowMarkerSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>2 原生拒绝（版本常量 `DAT_6ec0b314`=2）。
    pub version: u16,
    /// IColor 槽（→ this−0x40）。`None` = 前置停止。
    pub color: Option<ColorSlot10_1>,
    /// double → this−0x8c，Length 的流内值。
    pub double_8c: f64,
    /// double → this−0x7c，Width 的流内值。
    pub double_7c: f64,
    /// double → this−0x6c，Angle 的流内值。
    pub double_6c: f64,
    /// int32 → this−0x64，Style。
    pub int32_64: i32,
    /// int32 → this−0xdc，ROP2。
    pub int32_dc: i32,
    /// int32 → this−0xd4，MapLevel。
    pub int32_d4: i32,
    /// double → this−0x2c，XOffset 的流内值。
    pub double_2c: f64,
    /// double → this−0x24，YOffset 的流内值。
    pub double_24: f64,
    /// 版本 ≥2 的 RotateWithTransform 原始 short → this−0xc4。读取后原生内存槽被
    /// `Symbol::GetDefaultRotateWithTransformValue` 覆盖（反汇编
    /// `0x6eb3edde..0x6eb3edf0`：读入 → 无条件覆写，流内值读取即弃），
    /// Save 恒写版本 2 并写该时刻的槽值。读取器保留流内位模式。`None` =
    /// 版本 ≤1 或前置停止。
    pub short_c4: Option<i16>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 ArrowMarkerSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`ARROW_MARKER_SYMBOL_CLASS_ID`] 并
/// 取得键 `key`。颜色槽新对象未知类为成功停止（标量段不可达）。
pub fn read_arrow_marker_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<ArrowMarkerSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_signed_symbol_version(
        &mut trial,
        MAX_ARROW_MARKER_VERSION,
        "ArrowMarkerSymbol",
        entry_offset,
    )?;
    let color = Some(read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?);
    let stop = color_slot_stop(color.as_ref().unwrap());
    // ③ helper 不读流；④-⑪ 标量段。
    let mut double_8c = 0.0;
    let mut double_7c = 0.0;
    let mut double_6c = 0.0;
    let mut int32_64 = 0;
    let mut int32_dc = 0;
    let mut int32_d4 = 0;
    let mut double_2c = 0.0;
    let mut double_24 = 0.0;
    let mut short_c4 = None;
    if stop.is_none() {
        double_8c = trial.read_f64_le()?;
        double_7c = trial.read_f64_le()?;
        double_6c = trial.read_f64_le()?;
        int32_64 = read_i32_le(&mut trial)?;
        int32_dc = read_i32_le(&mut trial)?;
        int32_d4 = read_i32_le(&mut trial)?;
        double_2c = trial.read_f64_le()?;
        double_24 = trial.read_f64_le()?;
        if version as i16 >= 2 {
            short_c4 = Some(trial.read_u16_le()? as i16);
        }
    }

    *table = staged;
    *reader = trial;
    Ok(ArrowMarkerSymbolBody10_1 {
        key,
        version,
        color,
        double_8c,
        double_7c,
        double_6c,
        int32_64,
        int32_dc,
        int32_d4,
        double_2c,
        double_24,
        short_c4,
        stop,
    })
}
