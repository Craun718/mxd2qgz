//! 旧体（v1/v2）栅格唯一值渲染器的颜色枚举与采样统计合成流。

use super::common::*;
use mxd2qgz::layers::raster_unique_value::{
    RASTER_UNIQUE_VALUE_COLORS_CLASS_ID, RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID,
    RasterUniqueValueColorKey10_1, RasterUniqueValueLayout10_1, UNIQUE_VALUES_CLASS_ID,
};
use mxd2qgz::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};
use std::io::ErrorKind;

fn string(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend(4_u32.to_le_bytes());
    bytes.extend(value.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
}

/// 颜色槽：空对象、带新建体或回引。
enum Colors {
    Null,
    Body {
        version: i32,
        string_flag: i32,
        entries: Vec<(RasterUniqueValueColorKey10_1, Vec<u32>)>,
    },
    Reference,
}

fn write_colors(bytes: &mut Vec<u8>, colors: Colors) {
    match colors {
        Colors::Null => bytes.extend([0; 16]),
        Colors::Reference => {
            bytes.extend(RASTER_UNIQUE_VALUE_COLORS_CLASS_ID);
            bytes.extend(82_u32.to_le_bytes());
        }
        Colors::Body {
            version,
            string_flag,
            entries,
        } => {
            bytes.extend(RASTER_UNIQUE_VALUE_COLORS_CLASS_ID);
            bytes.extend(82_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend((entries.len() as i32).to_le_bytes());
            bytes.extend(string_flag.to_le_bytes());
            for (key, colors) in entries {
                match key {
                    RasterUniqueValueColorKey10_1::Number(value) => {
                        bytes.extend(value.to_le_bytes());
                    }
                    RasterUniqueValueColorKey10_1::Text(value) => {
                        let units: Vec<u16> = value.encode_utf16().collect();
                        // 长度为含终止零的字节数。
                        bytes.extend(((units.len() * 2 + 2) as u32).to_le_bytes());
                        for unit in units {
                            bytes.extend(unit.to_le_bytes());
                        }
                        bytes.extend(0_u16.to_le_bytes());
                    }
                }
                bytes.extend((colors.len() as i32).to_le_bytes());
                for color in colors {
                    bytes.extend(color.to_le_bytes());
                }
            }
        }
    }
}

struct LegacyStream {
    bytes: Vec<u8>,
    colors_offset: usize,
    samples_offset: usize,
}

/// 构造旧体渲染器流：一个类别（值 19），随后是颜色槽与采样对。
fn legacy_stream(version: i32, colors: Colors, samples: &[(f64, i32)]) -> LegacyStream {
    let mut bytes = RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID.to_vec();
    bytes.extend(81_u32.to_le_bytes());
    bytes.extend(version.to_le_bytes());
    for c in b"ab" {
        string(&mut bytes, u16::from(*c));
    }
    bytes.extend(7_u16.to_le_bytes());
    bytes.extend([0; 16]); // ISymbol。
    string(&mut bytes, u16::from(b'x'));
    bytes.extend(17_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // 无图例组。
    bytes.extend([0; 16]); // ILegendItem。
    bytes.extend(1_i32.to_le_bytes()); // 类别数。
    bytes.extend(0x1234_fe76_u32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend([0; 14]);
    bytes.extend(19_i32.to_le_bytes());
    bytes.extend(9_u16.to_le_bytes());
    let colors_offset = bytes.len();
    write_colors(&mut bytes, colors);
    let samples_offset = bytes.len();
    bytes.extend((samples.len() as i32).to_le_bytes());
    for (value, index) in samples {
        bytes.extend(value.to_le_bytes());
        bytes.extend(index.to_le_bytes());
    }
    bytes.extend(1_i32.to_le_bytes()); // 共用体 v1。
    bytes.extend([0; 16]);
    LegacyStream {
        bytes,
        colors_offset,
        samples_offset,
    }
}

fn parse<'a>(bytes: &'a [u8], refs: &mut RefTable10_1) -> (Reader<'a>, RasterRendererPrefix10_1) {
    let mut reader = Reader::new(bytes);
    let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, refs)
        .unwrap()
        .body
        .unwrap();
    assert!(slot.is_complete());
    (reader, slot)
}

#[test]
fn legacy_colors_and_samples_round_trip_with_multiple_entries() {
    let stream = legacy_stream(
        2,
        Colors::Body {
            version: 1,
            string_flag: 0,
            entries: vec![
                (
                    RasterUniqueValueColorKey10_1::Number(9.25),
                    vec![0xaa00_ff11, 0x1234],
                ),
                (RasterUniqueValueColorKey10_1::Number(-1.5), Vec::new()),
            ],
        },
        &[(1.5, 0), (2.5, 1), (3.5, 99)],
    );
    let end = stream.bytes.len();
    let mut input = stream.bytes.clone();
    input.push(0x7e);
    let mut refs = RefTable10_1::new();
    let (mut reader, slot) = parse(&input, &mut refs);
    let RasterRendererPrefix10_1::UniqueValue(body) = slot else {
        panic!("应读到唯一值渲染器");
    };
    assert_eq!(body.classes[0].key, 0x1234_fe76);
    let RasterUniqueValueLayout10_1::Legacy {
        colors, samples, ..
    } = body.layout
    else {
        panic!("应为旧体布局");
    };
    let colors = colors.body.unwrap();
    assert_eq!((colors.version, colors.string_flag), (1, 0));
    assert_eq!(colors.entries.len(), 2);
    assert_eq!(
        colors.entries[0].value,
        RasterUniqueValueColorKey10_1::Number(9.25)
    );
    assert_eq!(colors.entries[0].colors, [0xaa00_ff11, 0x1234]);
    assert_eq!(
        colors.entries[1].value,
        RasterUniqueValueColorKey10_1::Number(-1.5)
    );
    assert!(colors.entries[1].colors.is_empty());
    // 越界的集合索引按原值保留，由投影层诊断。
    assert_eq!(samples, [(1.5, 0), (2.5, 1), (3.5, 99)]);
    assert_eq!(reader.read_bytes(1).unwrap(), [0x7e]);
    assert_eq!(reader.position(), end + 1);
}

#[test]
fn legacy_colors_use_string_keys_and_keep_empty_lists() {
    let stream = legacy_stream(
        1,
        Colors::Body {
            version: 1,
            string_flag: 1,
            entries: vec![
                (RasterUniqueValueColorKey10_1::Text("甲".into()), vec![7]),
                (RasterUniqueValueColorKey10_1::Text("乙".into()), Vec::new()),
            ],
        },
        &[],
    );
    let mut refs = RefTable10_1::new();
    let (_, slot) = parse(&stream.bytes, &mut refs);
    let RasterRendererPrefix10_1::UniqueValue(body) = slot else {
        panic!("应读到唯一值渲染器");
    };
    // v1 在原生加载时交换类别键的高低半字。
    assert_eq!(body.classes[0].key, 0xfe76_1234);
    let RasterUniqueValueLayout10_1::Legacy {
        colors, samples, ..
    } = body.layout
    else {
        panic!("应为旧体布局");
    };
    let colors = colors.body.unwrap();
    assert_eq!((colors.version, colors.string_flag), (1, 1));
    assert_eq!(
        colors.entries[0].value,
        RasterUniqueValueColorKey10_1::Text("甲".into())
    );
    assert_eq!(colors.entries[0].colors, [7]);
    assert!(colors.entries[1].colors.is_empty());
    assert!(samples.is_empty());
}

#[test]
fn legacy_colors_null_and_back_reference_consume_no_body() {
    // 空对象：不消费对象体，采样与共用体紧随其后。
    let stream = legacy_stream(2, Colors::Null, &[(4.5, 0)]);
    let mut refs = RefTable10_1::new();
    let (_, slot) = parse(&stream.bytes, &mut refs);
    let RasterRendererPrefix10_1::UniqueValue(body) = slot else {
        panic!("应读到唯一值渲染器");
    };
    let RasterUniqueValueLayout10_1::Legacy {
        colors, samples, ..
    } = body.layout
    else {
        panic!("应为旧体布局");
    };
    assert_eq!(colors.entry, ObjectEntry10_1::Null);
    assert!(colors.body.is_none());
    assert_eq!(samples, [(4.5, 0)]);

    // 回引：预先登记同类键，槽内对象头按回引处理，不读体。
    let stream = legacy_stream(2, Colors::Reference, &[(5.5, 1)]);
    let mut refs = RefTable10_1::new();
    let mut header = RASTER_UNIQUE_VALUE_COLORS_CLASS_ID.to_vec();
    header.extend(82_u32.to_le_bytes());
    read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
    let (_, slot) = parse(&stream.bytes, &mut refs);
    let RasterRendererPrefix10_1::UniqueValue(body) = slot else {
        panic!("应读到唯一值渲染器");
    };
    let RasterUniqueValueLayout10_1::Legacy {
        colors, samples, ..
    } = body.layout
    else {
        panic!("应为旧体布局");
    };
    assert_eq!(
        colors.entry,
        ObjectEntry10_1::BackReference {
            class_id: RASTER_UNIQUE_VALUE_COLORS_CLASS_ID,
            key: 82,
        }
    );
    assert!(colors.body.is_none());
    assert_eq!(samples, [(5.5, 1)]);
}

#[test]
fn legacy_colors_reject_bad_version_count_and_unknown_class() {
    for version in [0_i32, 2, -1] {
        let stream = legacy_stream(
            2,
            Colors::Body {
                version,
                string_flag: 0,
                entries: Vec::new(),
            },
            &[],
        );
        let mut reader = Reader::new(&stream.bytes);
        let mut refs = RefTable10_1::new();
        assert_eq!(
            read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    // 负外层条目数：计数本身非法，读取器拒绝。
    let mut stream = legacy_stream(
        2,
        Colors::Body {
            version: 1,
            string_flag: 0,
            entries: Vec::new(),
        },
        &[],
    );
    let count_offset = stream.colors_offset + 24;
    stream.bytes[count_offset..count_offset + 4].copy_from_slice(&i32::MIN.to_le_bytes());
    let mut reader = Reader::new(&stream.bytes);
    let mut refs = RefTable10_1::new();
    assert_eq!(
        read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    // 未支持的新类：显式停止，不猜测对象体。
    let mut stream = legacy_stream(
        2,
        Colors::Body {
            version: 1,
            string_flag: 0,
            entries: vec![(RasterUniqueValueColorKey10_1::Number(1.0), vec![9])],
        },
        &[],
    );
    stream.bytes[stream.colors_offset..stream.colors_offset + 16]
        .copy_from_slice(&UNIQUE_VALUES_CLASS_ID);
    let mut reader = Reader::new(&stream.bytes);
    let mut refs = RefTable10_1::new();
    assert_eq!(
        read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
            .unwrap_err()
            .kind(),
        ErrorKind::Unsupported
    );
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn legacy_samples_negative_count_keeps_colors() {
    let mut stream = legacy_stream(
        2,
        Colors::Body {
            version: 1,
            string_flag: 0,
            entries: vec![(RasterUniqueValueColorKey10_1::Number(1.0), vec![9])],
        },
        &[(1.0, 0)],
    );
    // 用 -1 替换计数和一对采样，模拟原生跳过非正计数后的布局。
    let offset = stream.samples_offset;
    stream
        .bytes
        .splice(offset..offset + 16, (-1_i32).to_le_bytes());
    let mut refs = RefTable10_1::new();
    let (_, slot) = parse(&stream.bytes, &mut refs);
    let RasterRendererPrefix10_1::UniqueValue(body) = slot else {
        panic!("应读到唯一值渲染器");
    };
    let RasterUniqueValueLayout10_1::Legacy {
        colors, samples, ..
    } = body.layout
    else {
        panic!("应为旧体布局");
    };
    assert_eq!(colors.body.unwrap().entries[0].colors, [9]);
    assert!(samples.is_empty());
}

#[test]
fn legacy_colors_and_samples_truncate_at_every_byte() {
    let stream = legacy_stream(
        2,
        Colors::Body {
            version: 1,
            string_flag: 0,
            entries: vec![(
                RasterUniqueValueColorKey10_1::Number(9.25),
                vec![0x1122_3344],
            )],
        },
        &[(1.5, 0)],
    );
    let end = stream.bytes.len();
    for cut in 0..end {
        let mut reader = Reader::new(&stream.bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).is_err(),
            "cut={cut}"
        );
        assert_eq!(reader.position(), 0, "cut={cut}");
        assert!(refs.is_empty(), "cut={cut}");
    }
    let mut input = stream.bytes.clone();
    input.push(0x7e);
    let mut refs = RefTable10_1::new();
    let (mut reader, slot) = parse(&input, &mut refs);
    assert!(slot.is_complete());
    assert_eq!(reader.read_bytes(1).unwrap(), [0x7e]);
    assert_eq!(reader.position(), end + 1);
}
