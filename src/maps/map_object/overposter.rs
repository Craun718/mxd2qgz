//! 基础标注放置属性。

use super::*;
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::storage::object_refs::RefTable10_1;
use crate::stream::reader::Reader;

/// LabelPlacement.dll 的 BasicOverposterProperties 类标识。
pub const BASIC_OVERPOSTER_PROPERTIES_CLASS_ID: [u8; 16] = [
    0x56, 0x3d, 0xc7, 0xe0, 0x88, 0x6c, 0x8c, 0x49, 0xb7, 0x7c, 0x78, 0x60, 0x6e, 0x68, 0x8c, 0x97,
];

/// 原始字段按流顺序保存；版本 0 和 1 无后续字段。
#[derive(Debug, Clone, PartialEq)]
pub struct BasicOverposterProperties10_1 {
    pub version: u16,
    pub short_before_color: Option<u16>,
    pub color: Option<ColorSlot10_1>,
    pub short_after_color: Option<u16>,
    pub double_bits: Option<u64>,
}

/// 读取已确认的对象体；短读、未知颜色或版本超界不推进或登记键。
pub fn read_basic_overposter_properties_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<BasicOverposterProperties10_1> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let version = trial.read_u16_le()?;
    if version > 2 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "BasicOverposterProperties 版本超界",
        ));
    }
    let mut body = BasicOverposterProperties10_1 {
        version,
        short_before_color: None,
        color: None,
        short_after_color: None,
        double_bits: None,
    };
    if version == 2 {
        body.short_before_color = Some(trial.read_u16_le()?);
        let color = read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?;
        if matches!(color, ColorSlot10_1::Unsupported { .. }) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "不支持的 BasicOverposterProperties 颜色类",
            ));
        }
        body.color = Some(color);
        body.short_after_color = Some(trial.read_u16_le()?);
        body.double_bits = Some(u64::from_le_bytes(
            trial.read_bytes(8)?.try_into().expect("固定长度"),
        ));
    }
    *reader = trial;
    *table = staged;
    Ok(body)
}
