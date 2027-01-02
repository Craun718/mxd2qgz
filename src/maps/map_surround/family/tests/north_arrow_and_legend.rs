use super::*;

/// MarkerNorthArrow 完整体（版本 2 + 基类版本 4 + 前缀 + 基类字段 +
/// MarkerElement 槽空标记）。
fn mna_v2_bytes() -> Vec<u8> {
    let mut data = vec![0xaau8; 16];
    data.extend_from_slice(&9u32.to_le_bytes());
    data.extend(2u16.to_le_bytes()); // 自身版本 ≥2
    data.extend(4u16.to_le_bytes()); // 基类版本
    data.extend_from_slice(&common_prefix_bytes());
    data.extend(1.0f64.to_le_bytes());
    data.extend(2.0f64.to_le_bytes());
    data.extend(3.0f64.to_le_bytes()); // 基类 ≥2 double
    data.extend_from_slice(&[0u8; 16]); // 基类 ≥3 IPoint 槽（空标记）
    data.extend(4i32.to_le_bytes()); // 基类 ≥4 int32
    // IMarkerElement 槽（空标记）。
    data.extend_from_slice(&[0u8; 16]);
    data
}

#[test]
fn reads_marker_north_arrow_v2_body() {
    let data = mna_v2_bytes();
    let body = read_body(&data, read_marker_north_arrow_body_10_1).expect("MNA 体");
    assert_eq!(body.version, 2);
    assert_eq!(body.base_version, 4);
    assert_eq!(body.base_double_c, Some(3.0));
    assert!(matches!(body.base_point, SlotEntry10_1::Null));
    assert_eq!(body.base_int32, Some(4));
    assert!(matches!(body.marker_element, SlotEntry10_1::Null));
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn reads_marker_north_arrow_v2_with_base_v3() {
    for prefix_version in [2_u16, 3] {
        let mut data = mna_v2_bytes();
        let prefix_start = 24;
        let prefix_end = prefix_start + common_prefix_bytes().len();
        let base_long_start = prefix_end + 3 * 8 + 16;
        data[22..24].copy_from_slice(&3_u16.to_le_bytes());
        data.drain(base_long_start..base_long_start + 4);
        data[prefix_start..prefix_start + 2].copy_from_slice(&prefix_version.to_le_bytes());
        if prefix_version == 2 {
            data.drain(prefix_end - 32..prefix_end);
        }
        data.push(0x55);

        let body = read_body(&data, read_marker_north_arrow_body_10_1).unwrap();
        assert_eq!(body.version, 2);
        assert_eq!(body.base_version, 3);
        assert_eq!(body.common.version, prefix_version);
        assert_eq!(body.base_double_c, Some(3.0));
        assert_eq!(body.base_int32, None);
        assert_eq!(body.legacy_marker_long, None);
        assert!(matches!(body.marker_element, SlotEntry10_1::Null));
        assert_eq!(body.stop, None);
        assert_eq!(body.remaining_bytes, 1);
    }
}

/// 元素共同前缀版本 6；VT_EMPTY、空名称与类型字符串。
fn marker_element_prefix() -> Vec<u8> {
    let mut bytes = 3u16.to_le_bytes().to_vec();
    bytes.extend(6u16.to_le_bytes());
    bytes.extend(string_bytes(""));
    bytes.extend(string_bytes("Marker"));
    bytes.extend(0u16.to_le_bytes());
    bytes.extend(0u16.to_le_bytes());
    bytes.extend(0f64.to_le_bytes());
    bytes.extend(0i32.to_le_bytes());
    bytes
}

#[test]
fn marker_north_arrow_propagates_element_stop_to_map_suffix() {
    use crate::maps::map_object::{MapSuffixStop, read_map_suffix_10_1};
    use crate::objects::element_body::ElementBodyStop10_1;
    let mut data = 51u16.to_le_bytes().to_vec();
    data.extend(string_bytes("Map"));
    data.extend(string_bytes(""));
    data.extend([0u8; 16]); // 地图空间参考为空。
    data.extend(0i32.to_le_bytes()); // 空图层列表。
    data.extend((-1i32).to_le_bytes());
    data.extend([0u8; 16]); // 基本图形层为空。
    data.extend(1i32.to_le_bytes());
    let surround_offset = data.len();
    data.extend(MARKER_NORTH_ARROW_CLASS_ID);
    data.extend(41u32.to_le_bytes());
    let arrow = mna_v2_bytes();
    data.extend_from_slice(&arrow[20..arrow.len() - 16]);
    data.extend(MARKER_ELEMENT_CLASS_ID);
    data.extend(42u32.to_le_bytes());
    data.extend(marker_element_prefix());
    let symbol_offset = data.len();
    data.extend([0x77u8; 16]); // 未知 IMarkerSymbol 新对象。
    data.extend(43u32.to_le_bytes());
    data.extend([0u8; 64]); // 确保错误继续时能观察是否读取后续字段。

    let mut table = RefTable10_1::new();
    table.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID); // 共同前缀中的地图回引。
    let mut reader = Reader::new(&data);
    let suffix = read_map_suffix_10_1(&mut reader, 4096, &mut table).unwrap();
    assert_eq!(
        suffix.stop,
        MapSuffixStop::MapSurroundFamilyBody {
            index: 0,
            offset: surround_offset,
            class_id: MARKER_NORTH_ARROW_CLASS_ID,
            key: 41,
            reason: FamilyStop10_1::MarkerElementIncomplete,
        }
    );
    assert_eq!(reader.position(), symbol_offset);
    assert!(table.contains(30));
    assert!(!table.contains(41) && !table.contains(42) && !table.contains(43));
    assert!(suffix.extent.is_none());
    let Some(crate::maps::map_object::MapSurroundElement10_1::MarkerNorthArrow(arrow)) =
        &suffix.map_surround_parsed[0]
    else {
        panic!("缺少指北针体")
    };
    let SlotEntry10_1::Body(element) = &arrow.marker_element else {
        panic!("缺少元素体")
    };
    assert!(
        matches!(element.stop, Some(ElementBodyStop10_1::NestedObjectNotClosed { key: 43, offset, .. }) if offset == symbol_offset)
    );
}

#[test]
fn marker_north_arrow_legacy_symbol_stops_are_propagated() {
    use crate::objects::display_symbol::SIMPLE_MARKER_SYMBOL_CLASS_ID;
    for nested in [false, true] {
        let mut data = mna_v2_bytes();
        data[20..22].copy_from_slice(&1u16.to_le_bytes());
        data.truncate(data.len() - 16);
        data.extend(0i32.to_le_bytes());
        if nested {
            data.extend(SIMPLE_MARKER_SYMBOL_CLASS_ID);
            data.extend(50u32.to_le_bytes());
            data.extend(1u16.to_le_bytes());
        }
        let stop_offset = data.len();
        data.extend([0x77u8; 16]);
        data.extend(51u32.to_le_bytes());
        let mut table = RefTable10_1::new();
        table.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID);
        let mut reader = Reader::new(&data);
        reader.read_bytes(20).unwrap();
        let body = read_marker_north_arrow_body_10_1(&mut reader, 4096, &mut table, 9).unwrap();
        let expected = if nested {
            SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_MARKER_SYMBOL_CLASS_ID,
                key: 50,
            }
        } else {
            SymbolStop10_1::Slot {
                kind: DisplaySlotKind10_1::MarkerSymbol,
                class_id: [0x77; 16],
                key: 51,
            }
        };
        assert_eq!(
            body.stop,
            Some(FamilyStop10_1::LegacyMarkerSymbol(expected))
        );
        assert_eq!(reader.position(), stop_offset);
        assert_eq!(table.contains(50), nested);
        assert!(!table.contains(51));
    }
}

#[test]
fn marker_north_arrow_rejects_non_marker_symbol_classes() {
    use crate::objects::display_symbol::{
        SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID,
    };
    use crate::storage::object_refs::read_object_entry_10_1;

    for is_back_reference in [false, true] {
        let mut data = mna_v2_bytes();
        data[20..22].copy_from_slice(&1_u16.to_le_bytes());
        data.truncate(data.len() - 16);
        data.extend(0_i32.to_le_bytes());
        let stop_offset = data.len();
        let mut refs = RefTable10_1::new();
        refs.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID);
        let class_id = if is_back_reference {
            let mut header = SIMPLE_LINE_SYMBOL_CLASS_ID.to_vec();
            header.extend(50_u32.to_le_bytes());
            read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
            SIMPLE_MARKER_SYMBOL_CLASS_ID
        } else {
            SIMPLE_LINE_SYMBOL_CLASS_ID
        };
        data.extend(class_id);
        data.extend(50_u32.to_le_bytes());
        let mut reader = Reader::new(&data);
        reader.read_bytes(20).unwrap();
        let body = read_marker_north_arrow_body_10_1(&mut reader, 4096, &mut refs, 9).unwrap();
        assert_eq!(
            body.stop,
            Some(FamilyStop10_1::LegacyMarkerSymbol(SymbolStop10_1::Slot {
                kind: DisplaySlotKind10_1::MarkerSymbol,
                class_id,
                key: 50,
            }))
        );
        assert_eq!(reader.position(), stop_offset);
        assert_eq!(refs.contains(50), is_back_reference);
    }
}

#[test]
fn marker_north_arrow_rolls_back_point_key_when_legacy_long_is_truncated() {
    let mut data = mna_v2_bytes();
    data[20..22].copy_from_slice(&1_u16.to_le_bytes());
    let point_start = 24 + common_prefix_bytes().len() + 3 * 8;
    let mut point = POINT_CLASS_ID.to_vec();
    point.extend(71_u32.to_le_bytes());
    point.extend(2_u16.to_le_bytes());
    point.extend(20_u32.to_le_bytes());
    point.extend(1_u32.to_le_bytes());
    point.extend(2.0_f64.to_le_bytes());
    point.extend(3.0_f64.to_le_bytes());
    point.extend([0; 16]); // 空空间参考。
    data.splice(point_start..point_start + 16, point);
    let symbol_start = data.len() - 16;
    data.splice(symbol_start..symbol_start, 42_i32.to_le_bytes());

    let mut refs = RefTable10_1::new();
    refs.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID);
    let mut reader = Reader::new(&data[20..symbol_start + 3]);
    assert!(read_marker_north_arrow_body_10_1(&mut reader, 4096, &mut refs, 9).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(30));

    let mut reader = Reader::new(&data[20..]);
    let arrow = read_marker_north_arrow_body_10_1(&mut reader, 4096, &mut refs, 9).unwrap();
    assert!(matches!(arrow.base_point, SlotEntry10_1::Body(_)));
    assert_eq!(arrow.legacy_marker_long, Some(42));
    assert_eq!(reader.remaining(), 0);
    assert_eq!(refs.registered_class(71), Some(POINT_CLASS_ID));
}

#[test]
fn marker_north_arrow_follows_native_signed_version_branches() {
    let mut data = mna_v2_bytes();
    data[20] = 3;
    let arrow = read_body(&data, read_marker_north_arrow_body_10_1).unwrap();
    assert_eq!(arrow.version, 3);
    assert_eq!(arrow.legacy_marker_long, None);
    assert_eq!(arrow.remaining_bytes, 0);

    let mut data = vec![0xaa; 16];
    data.extend(9_u32.to_le_bytes());
    data.extend((-1_i16).to_le_bytes());
    data.extend(i16::MIN.to_le_bytes());
    data.extend(common_prefix_bytes());
    data.extend([0; 16]); // 基类的两个 double。
    data.extend(42_i32.to_le_bytes()); // 旧布局弃读的 LONG。
    data.extend([0; 16]); // 空标记符号。
    let arrow = read_body(&data, read_marker_north_arrow_body_10_1).unwrap();
    assert_eq!(arrow.version, u16::MAX);
    assert_eq!(arrow.base_version, 0x8000);
    assert_eq!(arrow.legacy_marker_long, Some(42));
    assert!(arrow.base_double_c.is_none());
    assert!(arrow.base_int32.is_none());
    assert_eq!(arrow.stop, None);
    assert_eq!(arrow.remaining_bytes, 0);

    // 基类版本 5 拒绝（>4 原生 0x80004005）。
    let mut data = mna_v2_bytes();
    data[22] = 5;
    assert!(read_body(&data, read_marker_north_arrow_body_10_1).is_err());
}

/// LegendFormat 完整体（版本 2 + TextSymbol 空标记 + 标量 + 线/面补丁）。
fn legend_format_v2_bytes() -> Vec<u8> {
    let mut data = vec![0xaau8; 16];
    data.extend_from_slice(&9u32.to_le_bytes());
    data.extend(2u16.to_le_bytes());
    data.extend(5u16.to_le_bytes()); // −0x8c
    data.extend_from_slice(&[0u8; 16]); // TextSymbol 槽空标记
    data.extend(1i32.to_le_bytes()); // −0x84
    for _ in 0..11 {
        data.extend(1.5f64.to_le_bytes());
    }
    // ILinePatch 槽（LinePatch 新对象，内嵌 Polyline）。
    data.extend_from_slice(&LINE_PATCH_CLASS_ID);
    data.extend(31u32.to_le_bytes());
    data.extend(3u16.to_le_bytes()); // Patch 版本
    data.extend_from_slice(&polyline_object_entry(32));
    data.extend_from_slice(&string_bytes("线补丁"));
    data.extend(6u16.to_le_bytes());
    // IAreaPatch 槽（空标记）。
    data.extend_from_slice(&[0u8; 16]);
    // −0xc + 版本 ≥2 double ×2。
    data.extend(7u16.to_le_bytes());
    data.extend(1.0f64.to_le_bytes());
    data.extend(2.0f64.to_le_bytes());
    data
}

#[test]
fn reads_legend_format_v2_body() {
    let data = legend_format_v2_bytes();
    let body = read_body(&data, read_legend_format_body_10_1).expect("LegendFormat 体");
    assert_eq!(body.version, 2);
    assert_eq!(body.extra_short, 5);
    assert!(matches!(body.title_symbol, SlotEntry10_1::Null));
    assert_eq!(body.raw_int32, Some(1));
    assert_eq!(body.doubles, [1.5; 11]);
    match &body.line_patch {
        SlotEntry10_1::Body(patch) => {
            assert_eq!(patch.key, 31);
            assert_eq!(patch.name, "线补丁");
            assert!(matches!(
                patch.geometry,
                PatchGeometrySlot10_1::Geometry(GeometryBody10_1::Polyline(_))
            ));
        }
        other => panic!("line_patch 应为 Body，得到 {other:?}"),
    }
    assert!(matches!(body.area_patch, SlotEntry10_1::Null));
    assert_eq!(body.tail_short, Some(7));
    assert_eq!(body.patch_doubles, Some([1.0, 2.0]));
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn legend_format_patch_slot_unsupported_stops() {
    let mut data = legend_format_v2_bytes();
    // 线补丁槽起点 = 头 20 + 版本 2 + short 2 + TextSymbol 16 + int32 4
    // + double ×11 = 20+2+2+16+4+88 = 132。
    replace_entry(&mut data, 132, &[0x66; 16], 41);
    let body = read_body(&data, read_legend_format_body_10_1).expect("停止是成功返回");
    assert!(matches!(
        body.line_patch,
        SlotEntry10_1::Unsupported { key: 41, .. }
    ));
    assert!(matches!(body.area_patch, SlotEntry10_1::Null));
    assert_eq!(body.tail_short, None);
    assert_eq!(body.patch_doubles, None);
    assert!(body.stop.is_some());
}

#[test]
fn legend_format_rolls_back_unfinished_patch_and_truncated_suffix() {
    let fixture = legend_format_v2_bytes();
    for (at, id) in [
        (132, LINE_PATCH_CLASS_ID),
        (fixture.len() - 34, AREA_PATCH_CLASS_ID),
    ] {
        let mut bytes = fixture.clone();
        bytes.truncate(at);
        bytes.extend(backref_header(&id, 80));
        bytes.extend(3u16.to_le_bytes());
        bytes.extend(backref_header(&[0x77; 16], 81));
        let mut reader = Reader::new(&bytes);
        reader.read_bytes(20).unwrap();
        let mut refs = RefTable10_1::new();
        let body = read_legend_format_body_10_1(&mut reader, 4096, &mut refs, 9).unwrap();
        assert!(matches!(
            body.stop,
            Some(FamilyStop10_1::SlotUnsupported { key: 80, .. })
        ));
        assert_eq!(reader.position(), at);
        assert_eq!(refs.contains(31), id == AREA_PATCH_CLASS_ID);
        assert!(!refs.contains(80) && !refs.contains(81));
        assert!(body.tail_short.is_none());
    }
    let mut reader = Reader::new(&fixture[..fixture.len() - 1]);
    reader.read_bytes(20).unwrap();
    let mut refs = RefTable10_1::new();
    assert!(read_legend_format_body_10_1(&mut reader, 4096, &mut refs, 9).is_err());
    assert_eq!(reader.position(), 20);
    assert_eq!(refs.len(), 0);
}

#[test]
fn rejects_legend_format_version_out_of_range() {
    let mut data = legend_format_v2_bytes();
    data[20] = 3;
    assert!(read_body(&data, read_legend_format_body_10_1).is_err());
}
