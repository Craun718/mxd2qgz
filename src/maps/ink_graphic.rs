//! 10.1 GraphicElements.dll InkGraphic 元素对象体。
//!
//! 证据为 `GraphicElements.dll` 10.1.0.3035 的主 QI、RTTI/COL、
//! `IPersistStream` 虚表 `0x75070184` 及其 Load `0x7503b930` /
//! Save `0x7503bdc0`。调用者已消费对象头；嵌套 Point 与 Polyline 均不带
//! 对象头，直接使用各自 `IPersistStream::Load` 的对象体布局。

use crate::objects::geometry::{
    PointBody10_1, PolylineBody10_1, read_point_body_10_1, read_polyline_body_10_1,
};
use crate::storage::object_refs::RefTable10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// GraphicElements.dll 的 InkGraphic CLSID。
pub const INK_GRAPHIC_CLASS_ID: [u8; 16] = [
    0xe8, 0x49, 0x22, 0xf4, 0x80, 0x62, 0xe2, 0x4c, 0xa7, 0x79, 0x45, 0x69, 0x1b, 0x68, 0x27, 0x4a,
];

#[derive(Debug, Clone, PartialEq)]
pub struct InkGraphicVersion4Tail10_1 {
    pub int: i32,
    pub string: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct InkGraphicElement10_1 {
    /// 有符号 short 版本，原生上限为 4；读取器额外拒绝负值。
    pub version: u16,
    /// 构造时创建的 Point/IPoint 内联持久化体。
    pub point: PointBody10_1,
    /// 构造时按 Polyline 类创建并作为 IGeometry 保存的内联持久化体。
    pub ink_geometry: PolylineBody10_1,
    /// 两个字符串之前的 8 字节字段，原样保留位模式。
    pub leading_double_bits: u64,
    /// 两个版本化字符串；版本 1 使用码元计数 BSTR 布局，其余版本使用
    /// AfCore String 的字节长度布局。
    pub strings: [String; 2],
    /// SafeArray 上界原值。空数组为 -1，非负值后随 `上界 + 1` 字节。
    pub ink_upper_bound_raw: i32,
    /// 原生 Ink 环境接收的字节数组载荷。
    pub ink_data: Vec<u8>,
    /// IInkGraphic.Color 的 LONG 存储。
    pub color: i32,
    /// IInkGraphic.Width 的 LONG 存储。
    pub width: i32,
    /// 两个单字节布尔字段。
    pub flags: [u8; 2],
    /// 版本 ≥3 的 int32 原样位模式。
    pub version_3_int: Option<i32>,
    /// 版本 ≥4 的 int32 与字符串。
    pub version_4_tail: Option<InkGraphicVersion4Tail10_1>,
}

/// 从对象头之后读取 InkGraphic。失败时不推进游标或修改引用表。
pub fn read_ink_graphic_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<InkGraphicElement10_1> {
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("InkGraphic 对象体 offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();
    let mut refs = table.clone();

    let version = trial.read_u16_le()?;
    if version > 4 || (version as i16) < 0 {
        return Err(invalid(format!(
            "版本位模式 {version} 超出 InkGraphic::Load 的原生接受范围 0..=4"
        )));
    }

    let point = read_point_body_10_1(&mut trial, max_bytes, &mut refs)?;
    let ink_geometry = read_polyline_body_10_1(&mut trial, max_bytes, &mut refs)?;
    let leading_double_bits = trial.read_f64_le()?.to_bits();
    let strings = if version == 1 {
        [
            read_ink_bstr_10_1(&mut trial, max_bytes)?,
            read_ink_bstr_10_1(&mut trial, max_bytes)?,
        ]
    } else {
        [
            read_string_10_1(&mut trial, max_bytes)?,
            read_string_10_1(&mut trial, max_bytes)?,
        ]
    };

    let ink_upper_bound_raw = trial.read_u32_le()? as i32;
    let ink_length = match ink_upper_bound_raw {
        -1 => 0,
        value if value >= 0 => usize::try_from(value)
            .ok()
            .and_then(|value| value.checked_add(1))
            .ok_or_else(|| invalid("Ink 字节数组上界溢出".to_string()))?,
        value => {
            return Err(invalid(format!("Ink 字节数组上界 {value} 小于 -1")));
        }
    };
    if ink_length > max_bytes {
        return Err(invalid(format!(
            "Ink 字节数组长度 {ink_length} 超过资源限额 {max_bytes}"
        )));
    }
    let ink_data = trial.read_bytes(ink_length)?.to_vec();

    let color = trial.read_u32_le()? as i32;
    let width = trial.read_u32_le()? as i32;
    let flags = [trial.read_bytes(1)?[0], trial.read_bytes(1)?[0]];
    let version_3_int = (version >= 3)
        .then(|| trial.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let version_4_tail = (version >= 4)
        .then(|| {
            Ok::<_, io::Error>(InkGraphicVersion4Tail10_1 {
                int: trial.read_u32_le()? as i32,
                string: read_string_10_1(&mut trial, max_bytes)?,
            })
        })
        .transpose()?;

    *reader = trial;
    *table = refs;
    Ok(InkGraphicElement10_1 {
        version,
        point,
        ink_geometry,
        leading_double_bits,
        strings,
        ink_upper_bound_raw,
        ink_data,
        color,
        width,
        flags,
        version_3_int,
        version_4_tail,
    })
}

/// InkGraphic v1 字符串分支：4 字节 UTF-16 码元数，后随 `2*n+2` 字节。
/// 与 AfCore 自由函数 `ReadString` 不同，`n == 0` 仍消费两个终止零字节。
fn read_ink_bstr_10_1(reader: &mut Reader<'_>, max_bytes: usize) -> io::Result<String> {
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("InkGraphic BSTR offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();
    let units =
        usize::try_from(trial.read_u32_le()?).map_err(|_| invalid("码元数无法表示".into()))?;
    let payload_length = units
        .checked_mul(2)
        .and_then(|value| value.checked_add(2))
        .ok_or_else(|| invalid("码元字节数溢出".into()))?;
    if payload_length > max_bytes {
        return Err(invalid(format!(
            "载荷 {payload_length} 字节超过资源限额 {max_bytes}"
        )));
    }
    let payload = trial.read_bytes(payload_length)?;
    if payload[payload_length - 2..] != [0, 0] {
        return Err(invalid("缺少末尾终止零".into()));
    }
    let text_length = payload_length - 2;
    if payload[..text_length]
        .chunks_exact(2)
        .any(|unit| unit == [0, 0])
    {
        return Err(invalid("含提前终止零".into()));
    }
    let value = Reader::new(&payload[..text_length])
        .read_utf16_le(text_length)
        .map_err(|error| invalid(format!("非法 UTF-16LE 内容：{error}")))?;
    *reader = trial;
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point_body() -> Vec<u8> {
        let mut bytes = 2_u16.to_le_bytes().to_vec();
        bytes.extend(20_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(2.5_f64.to_le_bytes());
        bytes.extend(3.5_f64.to_le_bytes());
        bytes.extend([0; 16]);
        bytes
    }

    fn polyline_body() -> Vec<u8> {
        let mut bytes = 2_u16.to_le_bytes().to_vec();
        bytes.extend(80_u32.to_le_bytes());
        bytes.extend(3_u32.to_le_bytes());
        for value in [2.0_f64, 3.0, 4.0, 5.0] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        for value in [2.0_f64, 3.0, 4.0, 5.0] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend([0; 16]);
        bytes
    }

    fn string(bytes: &mut Vec<u8>, value: &str) {
        let units: Vec<u16> = value.encode_utf16().chain([0]).collect();
        bytes.extend(((units.len() * 2) as u32).to_le_bytes());
        bytes.extend(units.into_iter().flat_map(u16::to_le_bytes));
    }

    fn bstr(bytes: &mut Vec<u8>, value: &str) {
        let units: Vec<u16> = value.encode_utf16().collect();
        bytes.extend((units.len() as u32).to_le_bytes());
        if !units.is_empty() {
            bytes.extend(units.into_iter().flat_map(u16::to_le_bytes));
            bytes.extend([0; 2]);
        }
    }

    fn body_with_ink(version: u16, ink_upper_bound: i32, ink_data: &[u8]) -> Vec<u8> {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend(point_body());
        bytes.extend(polyline_body());
        bytes.extend(7.25_f64.to_le_bytes());
        if version == 1 {
            bstr(&mut bytes, "一");
            bstr(&mut bytes, "二");
        } else {
            string(&mut bytes, "一");
            string(&mut bytes, "二");
        }
        bytes.extend(ink_upper_bound.to_le_bytes());
        bytes.extend(ink_data);
        bytes.extend(0x1020_3040_u32.to_le_bytes());
        bytes.extend(0x5060_7080_u32.to_le_bytes());
        bytes.extend([0xaa, 0xbb]);
        if version >= 3 {
            bytes.extend((-13_i32).to_le_bytes());
        }
        if version >= 4 {
            bytes.extend((-17_i32).to_le_bytes());
            string(&mut bytes, "尾");
        }
        bytes
    }

    fn body(version: u16) -> Vec<u8> {
        body_with_ink(version, 2, &[0x11, 0x22, 0x33])
    }

    #[test]
    fn ink_graphic_reads_all_versions_and_keeps_the_following_byte() {
        for version in 0..=4 {
            let mut bytes = body(version);
            let end = bytes.len();
            bytes.push(0xa5);
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let parsed = read_ink_graphic_body_10_1(&mut reader, 4096, &mut refs).unwrap();
            assert_eq!(parsed.version, version);
            assert_eq!(parsed.point.version, 2);
            assert_eq!(parsed.ink_geometry.version, 2);
            assert_eq!(parsed.leading_double_bits, 7.25_f64.to_bits());
            assert_eq!(parsed.strings, ["一", "二"]);
            assert_eq!(parsed.ink_upper_bound_raw, 2);
            assert_eq!(parsed.ink_data, [0x11, 0x22, 0x33]);
            assert_eq!(parsed.color, 0x1020_3040);
            assert_eq!(parsed.width, 0x5060_7080_u32 as i32);
            assert_eq!(parsed.flags, [0xaa, 0xbb]);
            assert_eq!(parsed.version_3_int, (version >= 3).then_some(-13));
            assert_eq!(
                parsed.version_4_tail,
                (version >= 4).then_some(InkGraphicVersion4Tail10_1 {
                    int: -17,
                    string: "尾".to_string(),
                })
            );
            assert_eq!(reader.position(), end);
            assert!(refs.is_empty());
        }
    }

    #[test]
    fn ink_graphic_accepts_empty_array_and_rejects_invalid_bounds() {
        let empty = body_with_ink(0, -1, &[]);
        let mut reader = Reader::new(&empty);
        let mut refs = RefTable10_1::new();
        let parsed = read_ink_graphic_body_10_1(&mut reader, 4096, &mut refs).unwrap();
        assert_eq!(parsed.ink_upper_bound_raw, -1);
        assert!(parsed.ink_data.is_empty());

        for bad in [-2_i32, 4095] {
            let bytes = body_with_ink(0, bad, &[]);
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            assert!(read_ink_graphic_body_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }

    #[test]
    fn ink_graphic_v1_empty_bstr_still_consumes_the_terminator() {
        let mut bytes = 0_u32.to_le_bytes().to_vec();
        bytes.extend([0, 0]);
        let mut reader = Reader::new(&bytes);
        assert_eq!(read_ink_bstr_10_1(&mut reader, 4096).unwrap(), "");
        assert_eq!(reader.position(), 6);

        let mut reader = Reader::new(&bytes[..5]);
        assert!(read_ink_bstr_10_1(&mut reader, 4096).is_err());
        assert_eq!(reader.position(), 0);
    }

    #[test]
    fn ink_graphic_rejects_unknown_version_and_every_truncated_prefix() {
        let bytes = body(4);
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_ink_graphic_body_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        let mut unsupported = body(0);
        unsupported[..2].copy_from_slice(&5_u16.to_le_bytes());
        let mut reader = Reader::new(&unsupported);
        let mut refs = RefTable10_1::new();
        assert_eq!(
            read_ink_graphic_body_10_1(&mut reader, 4096, &mut refs)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
    }
}
