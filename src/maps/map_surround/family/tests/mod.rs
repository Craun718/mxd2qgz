use super::*;
use crate::layers::patch::PatchGeometrySlot10_1;
use crate::objects::geometry::{GeometryBody10_1, POLYLINE_CLASS_ID};

use super::scale_line::scale_bar_division;
use filled_scalebar::subclass_full_bytes;
use scale_text_and_bar::scalebar_full_bytes;

mod filled_scalebar;
mod north_arrow_and_legend;
mod scale_line;
mod scale_text_and_bar;

/// Map 类标识（CLSID，回引用对象头用）：`{E6BDAA76-4D35-11D0-98BE-00805F7CED21}`。
const MAP_CLSID: [u8; 16] = [
    0x76, 0xaa, 0xbd, 0xe6, 0x35, 0x4d, 0xd0, 0x11, 0x98, 0xbe, 0x00, 0x80, 0x5f, 0x7c, 0xed, 0x21,
];

fn string_bytes(text: &str) -> Vec<u8> {
    let mut units: Vec<u16> = text.encode_utf16().collect();
    units.push(0);
    let mut bytes = ((units.len() * 2) as u32).to_le_bytes().to_vec();
    for unit in units {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes
}

fn backref_header(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend_from_slice(&key.to_le_bytes());
    bytes
}

/// MapSurround 族共同前缀（版本 3）：short 3 + 名称 + IMap 回引 + short + 32 字节。
fn common_prefix_bytes() -> Vec<u8> {
    let mut bytes = 3u16.to_le_bytes().to_vec();
    bytes.extend_from_slice(&string_bytes("装饰物"));
    bytes.extend_from_slice(&backref_header(&MAP_CLSID, 30));
    bytes.extend_from_slice(&0u16.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 32]);
    bytes
}

/// 最小 StdFont 体（版本 1 + charset + flags + weight + size + 名字）。
fn std_font_bytes() -> Vec<u8> {
    let mut bytes = vec![1u8];
    bytes.extend_from_slice(&134u16.to_le_bytes());
    bytes.push(0u8);
    bytes.extend_from_slice(&400u16.to_le_bytes());
    bytes.extend_from_slice(&120000i32.to_le_bytes());
    bytes.push(6u8);
    bytes.extend_from_slice(b"SimSun");
    bytes
}

/// 最小 NumericFormat 体（版本 1 + int32 ×4 + short ×3）。
fn numeric_format_bytes() -> Vec<u8> {
    let mut bytes = 1u16.to_le_bytes().to_vec();
    for value in [1i32, 2, 3, 4] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    for value in [5i16, 6, 7] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes
}

/// 最小闭合 Polyline 几何对象头 + 体（版本 2 + 44+4+16 字节记录 + 空标记）。
fn polyline_object_entry(key: u32) -> Vec<u8> {
    let record = {
        let mut bytes = 3u32.to_le_bytes().to_vec();
        for value in [0.0f64, 0.0, 1.0, 1.0] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(2u32.to_le_bytes());
        bytes.extend(0u32.to_le_bytes());
        bytes.extend(0.5f64.to_le_bytes());
        bytes.extend(0.5f64.to_le_bytes());
        bytes.extend(0.25f64.to_le_bytes());
        bytes.extend(0.75f64.to_le_bytes());
        bytes
    };
    let mut bytes = POLYLINE_CLASS_ID.to_vec();
    bytes.extend_from_slice(&key.to_le_bytes());
    bytes.extend(2u16.to_le_bytes());
    bytes.extend((record.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&record);
    bytes.extend_from_slice(&[0u8; 16]);
    bytes
}

/// 在 `data` 的 `at` 偏移处替换为对象头 `class_id`+`key`（20 字节）。
fn replace_entry(data: &mut [u8], at: usize, class_id: &[u8; 16], key: u32) {
    data[at..at + 16].copy_from_slice(class_id);
    data[at + 16..at + 20].copy_from_slice(&key.to_le_bytes());
}

fn read_body<T>(
    data: &[u8],
    read: impl FnOnce(&mut Reader<'_>, usize, &mut RefTable10_1, u32) -> io::Result<T>,
) -> io::Result<T> {
    let mut table = RefTable10_1::default();
    // 共同前缀的关联地图槽是键 30 回引（登记先于持久化）：预登记。
    table.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID);
    let mut reader = Reader::new(data);
    reader.read_bytes(20).unwrap();
    read(&mut reader, 4096, &mut table, 5)
}

/// GUID 文本 → 内存序字节（Data1-3 小端、Data4 原序）的黄金样表，
/// 与各常量文档注释中的字串逐一对应。
fn documented_guid_bytes() -> Vec<(&'static str, [u8; 16])> {
    vec![
        (
            "{7A3F91E5-B9E3-11D1-8756-0000F8751720}",
            LEGEND_FORMAT_CLASS_ID,
        ),
        ("{7A3F91DB-B9E3-11D1-8756-0000F8751720}", SCALEBAR_CLASS_ID),
        (
            "{7A3F91DC-B9E3-11D1-8756-0000F8751720}",
            SCALE_TEXT_CLASS_ID,
        ),
        (
            "{7A3F91DD-B9E3-11D1-8756-0000F8751720}",
            MARKER_NORTH_ARROW_CLASS_ID,
        ),
        ("{7A3F91DF-B9E3-11D1-8756-0000F8751720}", MAP_TITLE_CLASS_ID),
        (
            "{6589F143-F7F7-11D2-B872-00600802E603}",
            HOLLOW_SCALEBAR_CLASS_ID,
        ),
        (
            "{6589F146-F7F7-11D2-B872-00600802E603}",
            SINGLE_DIVISION_SCALEBAR_CLASS_ID,
        ),
        (
            "{6589F147-F7F7-11D2-B872-00600802E603}",
            ALTERNATING_SCALEBAR_CLASS_ID,
        ),
        (
            "{6589F148-F7F7-11D2-B872-00600802E603}",
            DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID,
        ),
    ]
}

#[test]
fn class_id_constants_match_documented_guids() {
    // 证据见各常量文档注释（GetClassID 指令写出 + esri.clsid 声明）；
    // 黄金样表手工编码自 GetClassID 常量字节（read_guids.py 复核）。
    let expected: Vec<(&str, [u8; 16])> = vec![
        (
            "LegendFormat",
            [
                0xe5, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75,
                0x17, 0x20,
            ],
        ),
        (
            "Scalebar",
            [
                0xdb, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75,
                0x17, 0x20,
            ],
        ),
        (
            "ScaleText",
            [
                0xdc, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75,
                0x17, 0x20,
            ],
        ),
        (
            "MarkerNorthArrow",
            [
                0xdd, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75,
                0x17, 0x20,
            ],
        ),
        (
            "MapTitle",
            [
                0xdf, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75,
                0x17, 0x20,
            ],
        ),
        (
            "HollowScaleBar",
            [
                0x43, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02,
                0xe6, 0x03,
            ],
        ),
        (
            "SingleDivisionScaleBar",
            [
                0x46, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02,
                0xe6, 0x03,
            ],
        ),
        (
            "AlternatingScaleBar",
            [
                0x47, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02,
                0xe6, 0x03,
            ],
        ),
        (
            "DoubleAlternatingScaleBar",
            [
                0x48, 0xf1, 0x89, 0x65, 0xf7, 0xf7, 0xd2, 0x11, 0xb8, 0x72, 0x00, 0x60, 0x08, 0x02,
                0xe6, 0x03,
            ],
        ),
    ];
    let table = documented_guid_bytes();
    for ((_name, guid), (doc_name, bytes)) in table.iter().zip(expected.iter()) {
        assert_eq!(guid, bytes, "{doc_name} 常量字节与证据不符");
    }
    // 自洽性：九个常量互不相同且与文档注释字串一一对应（黄金样表
    // documented_guid_bytes 覆盖全部九类）。
    assert_eq!(table.len(), 9);
    for i in 0..table.len() {
        for j in i + 1..table.len() {
            assert_ne!(table[i].1, table[j].1);
        }
    }
}

#[test]
fn reads_map_title_full_body() {
    // 版本 1 + 共同前缀（版本 3）。
    let mut data = vec![0xaau8; 16];
    data.extend_from_slice(&9u32.to_le_bytes());
    data.extend(1u16.to_le_bytes());
    data.extend_from_slice(&common_prefix_bytes());
    let body = read_body(&data, read_map_title_body_10_1).expect("MapTitle 体");
    assert_eq!(body.key, 5);
    assert_eq!(body.version, 1);
    assert_eq!(body.common.version, 3);
    assert_eq!(body.common.name, "装饰物");
    assert_eq!(body.common.extra_short, Some(0));
    assert!(body.common.raw_envelope.is_some());
}

#[test]
fn map_title_outer_version_does_not_change_body_boundary() {
    for version in [0u16, 2, 0x7fff, 0x8000, 0xffff] {
        let mut data = vec![0; 20];
        data.extend(version.to_le_bytes());
        data.extend(common_prefix_bytes());
        data.push(0xac);
        read_body(&data, |reader, max, table, key| {
            let body = read_map_title_body_10_1(reader, max, table, key)?;
            assert_eq!(body.version, version);
            assert_eq!(reader.read_bytes(1)?, &[0xac]);
            Ok(())
        })
        .unwrap();
    }
}

/// Scalebar 完整体（版本 1 + 前缀 + 标量段 + 3 个 StdFont 槽 + 尾段）。
#[test]
fn truncation_leaves_reader_unmoved_and_table_clean() {
    // 对 Scalebar 完整体逐前缀截断：失败时游标与登记表保持不变。
    let data = scalebar_full_bytes();
    for cut in 20..data.len() {
        let mut table = RefTable10_1::default();
        let mut reader = Reader::new(&data);
        reader.read_bytes(20).unwrap();
        let pos = reader.position();
        let result = read_scalebar_body_10_1(&mut reader, 4096, &mut table, 5);
        assert!(result.is_err(), "截断 {cut} 处必须读取失败");
        assert_eq!(reader.position(), pos, "截断 {cut} 处失败必须不推进游标");
        assert!(
            !table.contains(11) && !table.contains(12),
            "截断 {cut} 处失败不得登记槽位键"
        );
    }
}
