//! ArcMap 10.1 图片载荷与图片点、线符号。

use super::*;
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::objects::ole_font::{
    STDPICTURE_CLASS_ID, StdPictureBody10_1, read_std_picture_body_10_1,
};
use crate::objects::picture_fill_symbol::{
    PictureFillSymbolSlot10_1, read_picture_fill_symbol_slot_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// PictureMarkerSymbol 实体版本上限：`9 < ver` 有符号拒绝；Save 版本表
/// `DAT_6ec0b29c`（docVer 0..5 → 4,4,4,5,8,9），10.1 写 9。
const MAX_PICTURE_MARKER_VERSION: i16 = 9;

/// PictureMarkerSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{7914E602-C892-11D0-8BB6-080009EE4E41}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb77da0` 写出（虚表 `0x6ec10738`）。样本中
/// 无实例，无字节佐证。
pub const PICTURE_MARKER_SYMBOL_CLASS_ID: [u8; 16] = [
    0x02, 0xe6, 0x14, 0x79, 0x92, 0xc8, 0xd0, 0x11, 0x8b, 0xb6, 0x08, 0x00, 0x09, 0xee, 0x4e, 0x41,
];

/// PictureLineSymbol 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{22C8C5A1-84FC-11D4-834D-0080C79F0371}`。证据：
/// esri.clsid 声明；GetClassID `0x6eb76160` 写出（虚表 `0x6ec10344`）。样本中
/// 无实例，无字节佐证。
pub const PICTURE_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0xa1, 0xc5, 0xc8, 0x22, 0xfc, 0x84, 0xd4, 0x11, 0x83, 0x4d, 0x00, 0x80, 0xc7, 0x9f, 0x03, 0x71,
];

/// IPicture 类槽位条目（StdPicture 分派形态；PictureMarkerSymbol 四处
/// IPicture 槽共用）。
///
/// 接线轮起 StdPicture 新对象（`{0BE35204-…}`，OLE oleaut32 系统类）经
/// [`read_std_picture_body_10_1`] 整体解析（体无停止点）；其余实现类新对
/// 象维持停止回退。证据：docs/arcmap-10.1-ole-stdfont.md「接线建议」1
/// （样本 0 实例，接线契约由合成测试固定）。
#[derive(Debug, Clone, PartialEq)]
pub enum StdPictureSlot10_1 {
    /// 16 字节全零类标识：空引用。
    Null,
    /// 键已见：回引条目，无对象体。类标识原样保留、不校验。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 StdPicture 对象（类标识经 [`STDPICTURE_CLASS_ID`] 校验）：已解析
    /// 体（图像数据原样保留，不解释格式）。
    StdPicture(Box<StdPictureBody10_1>),
}

/// 读取一个 IPicture 类槽位（StdPicture 分派形态），返回 `(槽位, 停止)`。
pub(super) fn read_std_picture_slot_10_1(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    staged: &mut RefTable10_1,
    kind: DisplaySlotKind10_1,
) -> io::Result<(Option<StdPictureSlot10_1>, Option<SymbolStop10_1>)> {
    let origin = trial.clone();
    let saved = staged.clone();
    let mut forward = trial.clone();
    let entry = read_object_entry_10_1(&mut forward, staged)?;
    match entry {
        ObjectEntry10_1::Null => {
            *trial = forward;
            Ok((Some(StdPictureSlot10_1::Null), None))
        }
        ObjectEntry10_1::BackReference { class_id, key } => {
            *trial = forward;
            Ok((
                Some(StdPictureSlot10_1::BackReference { class_id, key }),
                None,
            ))
        }
        ObjectEntry10_1::NewObject { class_id, key: _ } if class_id == STDPICTURE_CLASS_ID => {
            // 键登记与提交语义同 read_std_font_slot_10_1；max_bytes 约束
            // StdPicture 图像数据声明长度。
            let body = read_std_picture_body_10_1(&mut forward, max_bytes)?;
            *trial = forward;
            Ok((Some(StdPictureSlot10_1::StdPicture(Box::new(body))), None))
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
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

/// PictureMarkerSymbol 图像块的版本 9 分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum PictureImagePayload10_1 {
    /// 类型 1：String（图像路径候选）+ double（→ this−0xac）。
    Path { path: String, double_value: f64 },
    /// 类型 2：int32 N（全局内存块尺寸候选）；N≠0 时其后 N 字节原始数据
    /// （反汇编核实 `0x6eb7a7b5`/`0x6eb7a7de`：尺寸即首 int32，条件读取）。
    Blob { size: u32, data: Option<Vec<u8>> },
    /// 类型 3：LoadObject（IPicture `{7BF80980-BF32-101A-8BBB-…}` → 槽
    /// this−0x88；接线轮起 StdPicture 分派，其余实现类 = 停止）。
    Picture(StdPictureSlot10_1),
}

/// PictureMarkerSymbol 图像块的版本 ≤8 历史路径分类结果。
#[derive(Debug, Clone, PartialEq)]
pub struct PictureImageLegacy10_1 {
    /// 版本 <4 的第一个 IPicture 槽（请求 IID `{7BF80980}`；接线轮起
    /// StdPicture 分派）。`None` = 版本 ≥4、槽位停止或未达。
    pub picture_a: Option<StdPictureSlot10_1>,
    /// 版本 ≤6 的第二个 IPicture 槽；版本 ≥7 且路径串为空时同样读此槽
    /// （StdPicture 分派）。`None` = 版本 ≥7 且路径非空、槽位停止或未达。
    pub picture_b: Option<StdPictureSlot10_1>,
    /// 版本 ≥7 的 String（图像路径候选）；版本 ≤6 为空。`None` = 前置停止。
    pub path: Option<String>,
    /// 版本 ≥7 且路径非空时的 double（→ +0xf8）。`None` = 前置停止或路径空。
    pub path_double: Option<f64>,
    /// 版本 ==6 的第二个 String。`None` = 版本 ≠6 或前置停止。
    pub string6: Option<String>,
    /// 版本 ==6 的 byte。`None` = 版本 ≠6 或前置停止。
    pub byte6: Option<u8>,
    /// 版本 ==6 的 double（→ +0xf8）。`None` = 版本 ≠6 或前置停止。
    pub double6: Option<f64>,
    /// 版本 >7（v8）的 int32 N（位图数据尺寸候选）。`None` = 版本 ≤7 或
    /// 前置停止。
    pub blob_size: Option<u32>,
    /// 版本 8 的 N 字节原始数据（N≠0 时存在）。`None` = N==0、版本 ≤7 或
    /// 前置停止。
    pub blob_data: Option<Vec<u8>>,
}

/// PictureMarkerSymbol 图像块（版本分支收拢）。
#[derive(Debug, Clone, PartialEq)]
pub enum PictureImage10_1 {
    /// 版本 9 的图像块：int32 图像类型（1/2/3，越界拒绝 `0x80004005`）→
    /// int32（→ this−0x10）→ 类型分支载荷。载荷为 `None` = 类型 3 的
    /// IPicture 槽停止（游标停在槽位起点）。
    V9 {
        image_type: u32,
        /// 原生图像编码标记，保留原始值。
        aux_int32: i32,
        payload: Option<PictureImagePayload10_1>,
    },
    /// 版本 ≤8 的历史路径（各版本门如实覆盖）。
    Legacy(Box<PictureImageLegacy10_1>),
}

/// PictureMarkerSymbol（DisplayCore.dll `0x6eb7a650`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct PictureMarkerSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>9 原生拒绝（Save 版本表 `DAT_6ec0b29c`，10.1 写 9）。
    pub version: u16,
    /// 图像块（版本 9 分支 / 版本 ≤8 历史路径）。体内槽位停止时保留已读
    /// 前缀（`stop` 携带原因）。
    pub image: PictureImage10_1,
    /// IColor 槽 ×3，依次为 Color、BackgroundColor、BitmapTransparencyColor。
    /// 第 i 项为 `None` = 在该槽停止或未达。
    pub colors: [Option<ColorSlot10_1>; 3],
    /// 六个 double，依次为 Angle、Size、XOffset、YOffset、XScale、YScale。
    /// `None` = 前置停止。
    pub doubles: Option<[f64; 6]>,
    /// 两个 int32，依次为 ROP2、MapLevel。`None` = 前置停止。
    pub int32s: Option<[i32; 2]>,
    /// SwapForeGroundBackGroundColor，保留原始 byte。`None` = 前置停止。
    pub byte_48: Option<u8>,
    /// RotateWithTransform 原始 short → this−0x134（读取后原生内存槽被
    /// `Symbol::GetDefaultRotateWithTransformValue` 覆盖，流内值读取即弃）。
    /// `None` = 前置停止。
    pub short_134: Option<i16>,
    /// 透明度、亮度、对比度的原始 short。旧版本无此段或前置停止时为 None。
    pub shorts: Option<[i16; 3]>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 PictureMarkerSymbol 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对
/// [`PICTURE_MARKER_SYMBOL_CLASS_ID`] 并取得键 `key`。版本 ≤8 走历史路径
/// （`FUN_6eb7d750`，各版本门如实覆盖），版本 ==9 走图像类型分支；IPicture
/// 槽实现类未闭合 = 停止点，颜色槽未知类 = 停止。位图 blob 尺寸以
/// `max_bytes` 设上限（读取器自身限额，非原生限制）。
pub fn read_picture_marker_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<PictureMarkerSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("PictureMarkerSymbol 对象体 offset 0x{entry_offset:x}: {reason}"),
        )
    };

    let version = read_signed_symbol_version(
        &mut trial,
        MAX_PICTURE_MARKER_VERSION,
        "PictureMarkerSymbol",
        entry_offset,
    )?;
    let signed = version as i16;
    let mut stop = None;

    // 图像块：版本 ≤8 历史路径 / 版本 9 分支。槽位停止记入 `stop`，共享
    // 尾段与附属段跳过（游标停在停止点）。
    let mut image = if version == 9 {
        let image_type_raw = read_i32_le(&mut trial)?;
        if ![1, 2, 3].contains(&image_type_raw) {
            return Err(invalid(format!(
                "图像类型 {image_type_raw} 不在 1/2/3（原生拒绝 0x80004005）"
            )));
        }
        let aux_int32 = read_i32_le(&mut trial)?;
        let payload = match image_type_raw {
            1 => {
                let path = read_string_10_1(&mut trial, max_bytes)?;
                let double_value = trial.read_f64_le()?;
                Some(PictureImagePayload10_1::Path { path, double_value })
            }
            2 => {
                let size = read_blob_size(&mut trial, max_bytes, entry_offset)?;
                let data = read_blob_data(&mut trial, size)?;
                Some(PictureImagePayload10_1::Blob { size, data })
            }
            _ => {
                let (slot, inner) = read_std_picture_slot_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    DisplaySlotKind10_1::Picture,
                )?;
                if let Some(inner) = inner {
                    stop = Some(inner);
                }
                slot.map(PictureImagePayload10_1::Picture)
            }
        };
        PictureImage10_1::V9 {
            image_type: image_type_raw as u32,
            aux_int32,
            payload,
        }
    } else {
        let mut legacy = PictureImageLegacy10_1 {
            picture_a: None,
            picture_b: None,
            path: None,
            path_double: None,
            string6: None,
            byte6: None,
            double6: None,
            blob_size: None,
            blob_data: None,
        };
        if signed <= 6 {
            // 版本 <4：第一个 IPicture 槽。
            if signed < 4 {
                let (slot, inner) = read_std_picture_slot_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    DisplaySlotKind10_1::Picture,
                )?;
                if let Some(inner) = inner {
                    stop = Some(inner);
                }
                legacy.picture_a = slot;
            }
            if stop.is_none() {
                let (slot, inner) = read_std_picture_slot_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    DisplaySlotKind10_1::Picture,
                )?;
                if let Some(inner) = inner {
                    stop = Some(inner);
                }
                legacy.picture_b = slot;
            }
        } else {
            // 版本 ≥7：String +（串空 → IPicture 槽 / 串非空 → double）。
            let path = read_string_10_1(&mut trial, max_bytes)?;
            legacy.path = Some(path.clone());
            if path.is_empty() {
                let (slot, inner) = read_std_picture_slot_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    DisplaySlotKind10_1::Picture,
                )?;
                if let Some(inner) = inner {
                    stop = Some(inner);
                }
                legacy.picture_b = slot;
            } else {
                legacy.path_double = Some(trial.read_f64_le()?);
            }
        }
        PictureImage10_1::Legacy(Box::new(legacy))
    };

    // 共享尾段：IColor ×3 → double ×6 → int32 ×2 → byte → short → short ×3
    //（图像槽已停止时全部跳过）。
    let mut colors = [None, None, None];
    for color_slot in colors.iter_mut() {
        if stop.is_some() {
            break;
        }
        let slot = read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?;
        let inner = color_slot_stop(&slot);
        *color_slot = Some(slot);
        if let Some(inner) = inner {
            stop = Some(inner);
        }
    }
    let mut doubles = None;
    let mut int32s = None;
    let mut byte_48 = None;
    let mut short_134 = None;
    let mut shorts = None;
    if stop.is_none() {
        let mut values = [0_f64; 6];
        for slot in values.iter_mut() {
            *slot = trial.read_f64_le()?;
        }
        doubles = Some(values);
        let a = read_i32_le(&mut trial)?;
        let b = read_i32_le(&mut trial)?;
        int32s = Some([a, b]);
        // 尾段版本门：版本 9 恒有；历史路径 byte >1、short >2、short ×3 >4。
        if signed > 1 {
            byte_48 = Some(trial.read_bytes(1)?[0]);
        }
        if signed > 2 {
            short_134 = Some(trial.read_u16_le()? as i16);
        }
        if signed > 4 {
            let s1 = trial.read_u16_le()? as i16;
            let s2 = trial.read_u16_le()? as i16;
            let s3 = trial.read_u16_le()? as i16;
            shorts = Some([s1, s2, s3]);
        }
    }

    // 版本 ≤8 的图像附属段（历史路径，位于共享尾段之后）：版本 ==6 的
    // String + byte + double；版本 >7（v8）的 int32 N +（N≠0 时 N 字节）。
    if stop.is_none() && signed <= 8 {
        if let PictureImage10_1::Legacy(legacy) = &mut image {
            if version == 6 {
                legacy.string6 = Some(read_string_10_1(&mut trial, max_bytes)?);
                legacy.byte6 = Some(trial.read_bytes(1)?[0]);
                legacy.double6 = Some(trial.read_f64_le()?);
            }
            if signed > 7 {
                let size = read_blob_size(&mut trial, max_bytes, entry_offset)?;
                legacy.blob_size = Some(size);
                legacy.blob_data = read_blob_data(&mut trial, size)?;
            }
        }
    }

    *table = staged;
    *reader = trial;
    Ok(PictureMarkerSymbolBody10_1 {
        key,
        version,
        image,
        colors,
        doubles,
        int32s,
        byte_48,
        short_134,
        shorts,
        stop,
    })
}

/// PictureLineSymbol（DisplayCore.dll `0x6eb77250`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct PictureLineSymbolBody10_1 {
    /// 对象头键（样本中无实例）。
    pub key: u32,
    /// 体首 short 版本；>1 原生拒绝（版本常量 `DAT_6ec0b2a8`=1）。
    pub version: u16,
    /// byte → this−0x30，Rotate 原始位模式。
    pub byte_30: u8,
    /// double → this−0x2c，Offset 的流内值。
    pub double_2c: f64,
    /// double → this−0x24，Width 的流内值。
    pub double_24: f64,
    /// IPictureFillSymbol 槽（this−0x14）。未知对象体停在该槽，详见 stop。
    pub picture_fill_symbol: Option<PictureFillSymbolSlot10_1>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<SymbolStop10_1>,
}

/// 从对象头之后的位置读取 10.1 PictureLineSymbol 对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`PICTURE_LINE_SYMBOL_CLASS_ID`] 并
/// 取得键 `key`。未知图像填充符号实现为成功停止。
pub fn read_picture_line_symbol_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<PictureLineSymbolBody10_1> {
    read_picture_line_symbol_body_with_depth(
        reader,
        max_bytes,
        table,
        key,
        MAX_SYMBOL_NESTING_DEPTH,
    )
}

pub(super) fn read_picture_line_symbol_body_with_depth(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<PictureLineSymbolBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let mut staged = table.clone();

    let version = read_signed_symbol_version(
        &mut trial,
        MAX_SYMBOL_VERSION,
        "PictureLineSymbol",
        entry_offset,
    )?;
    let byte_30 = trial.read_bytes(1)?[0];
    let double_2c = trial.read_f64_le()?;
    let double_24 = trial.read_f64_le()?;
    let (slot, stop) =
        read_picture_fill_symbol_slot_10_1(&mut trial, max_bytes, &mut staged, depth)?;

    *table = staged;
    *reader = trial;
    Ok(PictureLineSymbolBody10_1 {
        key,
        version,
        byte_30,
        double_2c,
        double_24,
        picture_fill_symbol: slot,
        stop,
    })
}
