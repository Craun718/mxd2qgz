//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn extra_safe_empty_wrapper_and_null_header_are_placeholders() {
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;

    for version in 7_u16..=15 {
        let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
        page.extend(1_u32.to_le_bytes());
        page.extend(version.to_le_bytes());
        page.extend(0_u32.to_le_bytes());
        page.extend(2_u32.to_le_bytes());
        let empty_offset = page.len();
        page.extend(0_u64.to_le_bytes());
        let next_offset = page.len();
        // 原生占位器复制完整声明范围，空对象头后也可带未解释字节。
        let suffix = if version % 2 == 0 {
            &[0xca, 0xfe][..]
        } else {
            &[]
        };
        page.extend((16 + suffix.len() as u64).to_le_bytes());
        page.extend([0; 16]);
        page.extend(suffix);
        let tail_offset = page.len();
        page.extend(layout_tail(version, 2));
        page.extend(0_u16.to_le_bytes());

        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(
            layout.placeholder_elements,
            [
                (0, empty_offset, vec![0; 8]),
                (1, next_offset, page[next_offset..tail_offset].to_vec())
            ]
        );
        assert!(layout.indirect_elements.is_empty());
        assert_eq!(layout.consumed_end_offset(), page.len());

        for end in next_offset..tail_offset {
            let report = parse_mxd_streams_10_1(&[0; 8], Some(&page[..end])).unwrap();
            let layout = report.page_layout.unwrap();
            assert_eq!(layout.placeholder_elements.len(), 1);
            assert_eq!(layout.consumed_end_offset(), next_offset);
        }
        for end in empty_offset..next_offset {
            let report = parse_mxd_streams_10_1(&[0; 8], Some(&page[..end])).unwrap();
            let layout = report.page_layout.unwrap();
            assert!(layout.placeholder_elements.is_empty());
            assert_eq!(layout.consumed_end_offset(), empty_offset);
        }
    }
}

#[test]
fn layout_reads_native_property_set_extension() {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    // 10.1 LayerLib 在 Wine 中写出的单条 PropertySet 扩展。
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(6_u64.to_le_bytes());
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend([1, 0, 0, 0, 0, 0]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert_eq!(tail.property_set_extensions.len(), 1);
    assert_eq!(tail.property_set_extensions[0].index, 0);
    assert_eq!(tail.property_set_extensions[0].body.version, 1);
    assert_eq!(tail.property_set_extensions[0].body.count, 0);
    assert!(tail.opaque_extensions.is_empty());
    assert!(tail.version_11_slot.is_some());
    assert_eq!(reader.remaining(), 0);
    let mut baseline_reader = Reader::new(&baseline);
    let mut baseline_refs = RefTable10_1::new();
    read_page_layout_tail_10_1(
        &mut baseline_reader,
        &mut baseline_refs,
        11,
        0,
        8192,
        |_| false,
    )
    .unwrap();
    assert_eq!(refs.len(), baseline_refs.len());

    bytes[offset + 4] = 5;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs.len());
}

#[test]
fn layout_preserves_property_set_extension_with_unsupported_variant() {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut properties = 1_u16.to_le_bytes().to_vec();
    properties.extend(2_i32.to_le_bytes());
    for (name, class_id, key) in [('A', PROPERTY_SET_CLASS_ID, 90_u32), ('B', [0x81; 16], 91)] {
        properties.extend(4_u32.to_le_bytes());
        properties.extend((name as u16).to_le_bytes());
        properties.extend(0_u16.to_le_bytes());
        properties.extend(13_u16.to_le_bytes());
        properties.extend(class_id);
        properties.extend(key.to_le_bytes());
        if key == 90 {
            properties.extend([1, 0, 0, 0, 0, 0]);
        }
    }
    let read_layout = |body: &[u8], refs: &mut RefTable10_1| {
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(body);
        bytes.extend(&baseline[offset + 4..]);
        let mut reader = Reader::new(&bytes);
        let result = read_page_layout_tail_10_1(&mut reader, refs, 11, 0, 8192, |_| false);
        assert_eq!(
            reader.position(),
            if result.is_ok() { bytes.len() } else { 0 }
        );
        result
    };

    let mut refs = RefTable10_1::new();
    let layout = read_layout(&properties, &mut refs).unwrap();
    assert!(layout.property_set_extensions.is_empty());
    let [opaque] = layout.opaque_extensions.as_slice() else {
        panic!("应保留一条原始扩展");
    };
    assert_eq!(opaque.index, 0);
    assert_eq!(opaque.class_id, PROPERTY_SET_CLASS_ID);
    assert_eq!(opaque.body, properties);
    assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
    assert!(!refs.contains(90) && !refs.contains(91));

    let mut refs = RefTable10_1::new();
    assert!(read_layout(&properties[..properties.len() - 1], &mut refs).is_err());
    assert!(refs.is_empty());
}

#[test]
fn layout_reads_multipatch_extension_accepted_by_native_loader() {
    use mxd2qgz::objects::geometry::{GeometryBody10_1, MULTIPATCH_CLASS_ID};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(162_u64.to_le_bytes());
    bytes.extend(MULTIPATCH_CLASS_ID);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(140_u32.to_le_bytes());
    bytes.extend(0x20_u32.to_le_bytes());
    for value in [0.0_f64, 0.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    for value in [1_u32, 3, 0, 0] {
        bytes.extend(value.to_le_bytes());
    }
    for value in [0.0_f64, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend([0; 16]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.geometry_extensions.as_slice() else {
        panic!("应读取一条 MultiPatch 扩展");
    };
    let GeometryBody10_1::MultiPatch(patch) = &extension.body else {
        panic!("应读取 MultiPatch");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(patch.version, 2);
    assert_eq!(patch.record_bytes.len(), 140);
    assert!(patch.record.is_some());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 161;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_compressed_multipatch_extension() {
    use mxd2qgz::objects::geometry::GeometryBody10_1;

    // LayerLib 原生 SaveExtensions 输出，含计数、扩展头和压缩对象体。
    let extension = [
        0x01, 0x00, 0x00, 0x00, 0x42, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x41, 0xc0,
        0xf3, 0x4d, 0xae, 0xd2, 0x11, 0x9c, 0x93, 0x00, 0xc0, 0x4f, 0xb1, 0x78, 0x38, 0x02, 0x00,
        0x2c, 0x00, 0x00, 0x00, 0x36, 0x00, 0xf0, 0x80, 0xa0, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00,
        0x00, 0x78, 0xda, 0x33, 0x63, 0x60, 0x68, 0x60, 0xc0, 0x0a, 0x3e, 0xd8, 0xc3, 0x68, 0x46,
        0x20, 0xc9, 0xcc, 0x40, 0x08, 0xc0, 0xd4, 0x13, 0x12, 0x27, 0xc4, 0x47, 0x05, 0x00, 0xae,
        0x44, 0x07, 0xd5, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(extension);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.geometry_extensions.as_slice() else {
        panic!("应读取一条压缩 MultiPatch 扩展");
    };
    let GeometryBody10_1::MultiPatch(patch) = &extension.body else {
        panic!("应读取 MultiPatch");
    };
    assert_eq!(patch.version, 2);
    assert_eq!(patch.record_bytes.len(), 44);
    assert!(patch.record.is_some());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_native_geometry_bag_extension_without_object_key() {
    use mxd2qgz::objects::geometry::{GEOMETRY_BAG_CLASS_ID, GeometryBody10_1};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(39_u64.to_le_bytes());
    bytes.extend(GEOMETRY_BAG_CLASS_ID);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 37]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.geometry_extensions.as_slice() else {
        panic!("应读取一条 GeometryBag 扩展");
    };
    let GeometryBody10_1::GeometryBag(bag) = &extension.body else {
        panic!("应读取 GeometryBag");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(bag.version, 1);
    assert!(bag.members.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 38;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_geometry_bags_share_nested_object_keys() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::geometry::{GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, POINT_CLASS_ID};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    for is_reference in [false, true] {
        let mut bag = 1_u16.to_le_bytes().to_vec();
        bag.extend(0_i32.to_le_bytes());
        bag.extend(if is_reference {
            POINT_CLASS_ID
        } else {
            ENVELOPE_CLASS_ID
        });
        bag.extend(90_u32.to_le_bytes());
        if !is_reference {
            bag.extend(1_u16.to_le_bytes());
            bag.extend([0; 32]);
        }
        bag.extend([0; 17]); // 空空间参考和尾标志。
        bytes.extend((bag.len() as u64).to_le_bytes());
        bytes.extend(GEOMETRY_BAG_CLASS_ID);
        bytes.extend(bag);
    }
    let after_extensions = bytes.len();
    bytes.extend(&baseline[offset + 4..]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..after_extensions - 1]);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [first, second] = tail.geometry_extensions.as_slice() else {
        panic!("应读取两个几何集合扩展");
    };
    let (GeometryBody10_1::GeometryBag(first), GeometryBody10_1::GeometryBag(second)) =
        (&first.body, &second.body)
    else {
        panic!("应读取 GeometryBag");
    };
    assert!(matches!(
        first.cached_geometry.body.as_deref(),
        Some(GeometryBody10_1::Envelope(_))
    ));
    assert_eq!(
        second.cached_geometry.entry,
        ObjectEntry10_1::BackReference {
            class_id: POINT_CLASS_ID,
            key: 90
        }
    );
    assert_eq!(
        second.cached_geometry.registered_class,
        Some(ENVELOPE_CLASS_ID)
    );
    assert!(refs.contains(90));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_preserves_geometry_bag_with_unsupported_member() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bag = 1_u16.to_le_bytes().to_vec();
    bag.extend(1_i32.to_le_bytes());
    bag.extend(ENVELOPE_CLASS_ID);
    bag.extend(90_u32.to_le_bytes());
    bag.extend(1_u16.to_le_bytes());
    bag.extend([0; 32]);
    bag.extend([0x81; 16]);
    bag.extend(91_u32.to_le_bytes());
    bag.extend([0xa5; 8]);
    bag.extend([0; 17]);

    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((bag.len() as u64).to_le_bytes());
    bytes.extend(GEOMETRY_BAG_CLASS_ID);
    bytes.extend(&bag);
    bytes.extend(&baseline[offset + 4..]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.geometry_extensions.is_empty());
    let [extension] = tail.opaque_extensions.as_slice() else {
        panic!("应保留一条原始几何集合扩展");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(extension.class_id, GEOMETRY_BAG_CLASS_ID);
    assert_eq!(extension.body, bag);
    assert!(!refs.contains(90) && !refs.contains(91));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn layout_reads_native_polyline_polygon_and_multipoint_extensions() {
    use mxd2qgz::objects::geometry::{
        GeometryBody10_1, MULTIPOINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    for (class, kind, counts_size) in [
        (POLYLINE_CLASS_ID, 3_u32, 8_u32),
        (POLYGON_CLASS_ID, 5, 8),
        (MULTIPOINT_CLASS_ID, 8, 4),
    ] {
        let shape_size = 36 + counts_size;
        bytes.extend(u64::from(22 + shape_size).to_le_bytes());
        bytes.extend(class);
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(shape_size.to_le_bytes());
        bytes.extend(kind.to_le_bytes());
        for _ in 0..4 {
            bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
        }
        bytes.extend(vec![0; counts_size as usize]);
        bytes.extend([0; 16]);
    }
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [line, polygon, points] = tail.geometry_extensions.as_slice() else {
        panic!("应读取三条几何扩展");
    };
    assert_eq!([line.index, polygon.index, points.index], [0, 1, 2]);
    assert!(matches!(line.body, GeometryBody10_1::Polyline(_)));
    assert!(matches!(polygon.body, GeometryBody10_1::Polygon(_)));
    assert!(matches!(points.body, GeometryBody10_1::Multipoint(_)));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] -= 1;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_point_extension_without_object_key() {
    use mxd2qgz::objects::geometry::POINT_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(42_u64.to_le_bytes());
    bytes.extend(POINT_CLASS_ID);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    for _ in 0..2 {
        bytes.extend((-f64::MAX).to_le_bytes());
    }
    bytes.extend([0; 16]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [point] = tail.point_extensions.as_slice() else {
        panic!("应读取一条 Point 扩展");
    };
    assert_eq!(point.index, 0);
    assert_eq!(point.body.version, 2);
    assert_eq!(point.body.record.kind, 1);
    assert_eq!(point.body.record.x, Some(-f64::MAX));
    assert_eq!(point.body.record.y, Some(-f64::MAX));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 41;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_resaved_marker_north_arrow_extension() {
    use mxd2qgz::maps::map_surround_family::{MARKER_NORTH_ARROW_CLASS_ID, SlotEntry10_1};
    use mxd2qgz::objects::display_symbol::SymbolSlotFull10_1;

    // Map.dll 10.1 重保存的 377 字节 MarkerNorthArrow v2 对象体。
    let hex = concat!(
        "0200040003000200000000000000000000000000000000000000000000000100",
        "00000000f87f0000000000000000000000000000000000000000000000000000",
        "00000000f43f0000000000000440000000000000000000000000000000000000",
        "0000000000000000000012d70f530cefd01183a0080009b996cc000000000300",
        "06000200000000000e0000004d00610072006b006500720000000000ffff0000",
        "00000000000004000000fee5147992c8d0118bb6080009ee4e41010000000200",
        "0000000000000000000000000000000000000000000018400000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000000000000000000000ffff41cba500da52d011a8",
        "f200608c85ede502000000020014000000010000000000000000000000000000",
        "00000000000000000000000000000000000000000000000000010000000000f8",
        "7f000000000000000000000000000000000000000000000000",
    );
    let body: Vec<u8> = hex
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(MARKER_NORTH_ARROW_CLASS_ID);
    bytes.extend(&body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.marker_north_arrow_extensions.as_slice() else {
        panic!("应读取一条原生指北针扩展");
    };
    let arrow = &extension.body;
    assert_eq!(extension.index, 0);
    assert_eq!(
        (arrow.version, arrow.base_version, arrow.common.version),
        (2, 4, 3)
    );
    assert_eq!((arrow.base_double_a, arrow.base_double_b), (1.25, 2.5));
    assert_eq!(arrow.legacy_marker_long, None);
    assert!(arrow.stop.is_none());
    let SlotEntry10_1::Body(element) = &arrow.marker_element else {
        panic!("应读取原生标记元素");
    };
    let SymbolSlotFull10_1::SimpleMarkerSymbol(symbol) = &element.symbol else {
        panic!("应读取旧槽迁移后的简单标记符号");
    };
    assert_eq!(symbol.size, Some(6.0));
    assert!(refs.contains(0) && refs.contains(1) && refs.contains(2));
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    bytes[offset + 4] -= 1;
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn layout_reads_native_legend_format_extension() {
    use mxd2qgz::maps::map_surround_family::LEGEND_FORMAT_CLASS_ID;

    // 10.1 原生重存的无键 LegendFormat，三个嵌套槽为空。
    let mut body = [0_u8; 162];
    body[..4].copy_from_slice(&[2, 0, 1, 0]);
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(LEGEND_FORMAT_CLASS_ID);
    let body_offset = bytes.len();
    bytes.extend(body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [format] = tail.legend_format_extensions.as_slice() else {
        panic!("应读取一条无键 LegendFormat 扩展");
    };
    assert_eq!(format.index, 0);
    assert_eq!(format.body.version, 2);
    assert_eq!(format.body.extra_short, 1);
    assert_eq!(format.body.patch_doubles, Some([0.0; 2]));
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(refs.len(), 1); // 只有 Page 键。
    assert_eq!(reader.position(), bytes.len());

    let size = offset + 4..offset + 12;
    bytes[size.clone()].copy_from_slice(&161_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    bytes[size].copy_from_slice(&166_u64.to_le_bytes());
    bytes[body_offset + 4..body_offset + 20].fill(0xab);
    bytes.splice(body_offset + 20..body_offset + 20, 22_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.legend_format_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + 166]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 1);
    assert!(!refs.contains(22));
}

#[test]
fn layout_reads_native_legend_format_with_keyed_patches() {
    use mxd2qgz::maps::map_surround_family::{LEGEND_FORMAT_CLASS_ID, SlotEntry10_1};

    use mxd2qgz::layers::patch::PatchGeometrySlot10_1;
    use mxd2qgz::objects::geometry::GeometryBody10_1;

    // 原生 ObjectStream 重存的两个图斑、子几何和 LegendFormat 尾部。
    let native_tail = [
        0x7f, 0x26, 0x66, 0x20, 0xb8, 0xe3, 0xd2, 0x11, 0xb8, 0x68, 0x00, 0x60, 0x08, 0x02, 0xe6,
        0x03, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x10, 0x72, 0x70, 0x30, 0xd5, 0x52, 0xd0, 0x11,
        0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85, 0xed, 0xe5, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x2c,
        0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8,
        0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x4c, 0x00, 0x69, 0x00, 0x6e, 0x00, 0x65, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x7e, 0x26, 0x66, 0x20, 0xb8, 0xe3, 0xd2, 0x11, 0xb8, 0x68, 0x00,
        0x60, 0x08, 0x02, 0xe6, 0x03, 0x02, 0x00, 0x00, 0x00, 0x03, 0x00, 0x42, 0xcb, 0xa5, 0x00,
        0xda, 0x52, 0xd0, 0x11, 0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85, 0xed, 0xe5, 0x03, 0x00, 0x00,
        0x00, 0x02, 0x00, 0x2c, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x41, 0x00, 0x72, 0x00,
        0x65, 0x00, 0x61, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let mut body = vec![0; 112];
    body[..4].copy_from_slice(&[2, 0, 1, 0]);
    body.extend(native_tail);

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(LEGEND_FORMAT_CLASS_ID);
    let body_offset = bytes.len();
    let body_len = body.len();
    bytes.extend(body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let format = &tail.legend_format_extensions[0].body;
    let (SlotEntry10_1::Body(line), SlotEntry10_1::Body(area)) =
        (&format.line_patch, &format.area_patch)
    else {
        panic!("应读取原生线、面图斑");
    };
    assert_eq!((line.key, line.name.as_str()), (0, "Line"));
    assert_eq!((area.key, area.name.as_str()), (2, "Area"));
    assert!(matches!(
        line.geometry,
        PatchGeometrySlot10_1::Geometry(GeometryBody10_1::Polyline(_))
    ));
    assert!(matches!(
        area.geometry,
        PatchGeometrySlot10_1::Geometry(GeometryBody10_1::Polygon(_))
    ));
    assert_eq!(refs.len(), 5);
    assert!([0, 1, 2, 3, 9].into_iter().all(|key| refs.contains(key)));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    // 流在第二个图斑的 Polygon 类头中截断。
    let polygon_offset = body_offset + 258;
    let mut truncated = bytes.clone();
    truncated.drain(polygon_offset + 8..body_offset + body_len);
    let short_len = (polygon_offset + 8 - body_offset) as u64;
    truncated[offset + 4..offset + 12].copy_from_slice(&short_len.to_le_bytes());
    let mut reader = Reader::new(&truncated);
    let mut refs = RefTable10_1::new();
    refs.register(99);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(99));

    // 第二个图斑的几何类未知时，保留扩展并撤销两个图斑及第一个几何的键。
    bytes[polygon_offset..polygon_offset + 16].fill(0xab);
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.legend_format_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + body_len]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 2);
    assert!(refs.contains(9) && refs.contains(99));
}

#[test]
fn layout_legend_format_signed_versions_use_legacy_body() {
    use mxd2qgz::maps::map_surround_family::LEGEND_FORMAT_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    // 原生 Load 对版本 -1 消费 146 字节，之后的哨兵保持可读。
    for version in [0xffff_u16, 0x8000, 0, 1] {
        let mut body = [0_u8; 146];
        body[..2].copy_from_slice(&version.to_le_bytes());
        body[2] = 1;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(LEGEND_FORMAT_CLASS_ID);
        bytes.extend(body);
        bytes.extend(&baseline[offset + 4..]);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        let format = &tail.legend_format_extensions[0].body;
        assert_eq!(format.version, version);
        assert_eq!(format.tail_short, Some(0));
        assert_eq!(format.patch_doubles, None);
        assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(reader.position(), bytes.len());

        bytes[offset + 4..offset + 12].copy_from_slice(&145_u64.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn layout_reads_native_map_title_extension() {
    // LayerLib 10.1 保存的扩展计数、无键头和 MapTitle 对象体。
    let extension = [
        0x01, 0x00, 0x00, 0x00, 0x4e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xdf, 0x91, 0x3f,
        0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20, 0x01, 0x00,
        0x03, 0x00, 0x14, 0x00, 0x00, 0x00, 0x4d, 0x00, 0x61, 0x00, 0x70, 0x00, 0x20, 0x00, 0x54,
        0x00, 0x69, 0x00, 0x74, 0x00, 0x6c, 0x00, 0x65, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
        0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(extension);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [entry] = tail.map_title_extensions.as_slice() else {
        panic!("应读取一条无键 MapTitle 扩展");
    };
    assert_eq!(entry.index, 0);
    assert_eq!(entry.body.version, 1);
    assert_eq!(entry.body.common.version, 3);
    assert_eq!(entry.body.common.name, "Map Title");
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    for size in [77_u64, 79] {
        bytes[offset + 4..offset + 12].copy_from_slice(&size.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    let body_offset = offset + 28;
    let map_offset = body_offset + 28;
    bytes[map_offset..map_offset + 16].copy_from_slice(&MAP_CLASS_ID);
    bytes.splice(map_offset + 16..map_offset + 16, 22_u32.to_le_bytes());
    bytes[offset + 4..offset + 12].copy_from_slice(&82_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.map_title_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + 82]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));

    // Map v0，空名称、空空间参考及各空槽；末尾照明仍是内联定长字段。
    let mut map_body = 0_u16.to_le_bytes().to_vec();
    map_body.extend([2, 0, 0, 0, 0, 0].repeat(2));
    map_body.extend([0; 16 + 12 + 16 + 4 + 40 + 16 + 4 + 18 + 32]);
    bytes.splice(map_offset + 20..map_offset + 20, map_body.iter().copied());
    let size = 82 + map_body.len() as u64;
    bytes[offset + 4..offset + 12].copy_from_slice(&size.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [entry] = tail.map_title_extensions.as_slice() else {
        panic!("完整内联 Map 应保留在 MapTitle 扩展中");
    };
    let (key, map) = entry.body.common.embedded_map.as_ref().unwrap();
    assert_eq!(*key, 22);
    assert_eq!(map.0.version, 0);
    assert_eq!(
        map.1.stop,
        mxd2qgz::maps::map_object::MapSuffixStop::Complete
    );
    assert!(refs.contains(22));
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_bounded_scale_text_and_preserves_unknown_child() {
    use mxd2qgz::maps::map_surround_family::SCALE_TEXT_CLASS_ID;
    use mxd2qgz::objects::number_format::NUMERIC_FORMAT_CLASS_ID;

    fn write_string(body: &mut Vec<u8>, value: &str) {
        let units: Vec<_> = value.encode_utf16().chain([0]).collect();
        body.extend(((units.len() * 2) as u32).to_le_bytes());
        body.extend(units.into_iter().flat_map(u16::to_le_bytes));
    }

    let mut body = vec![3, 0, 3, 0];
    write_string(&mut body, "");
    body.extend([0; 50]); // 空 Map、标志和边界。
    body.extend(1_i32.to_le_bytes());
    write_string(&mut body, "1:1000");
    body.extend(2_i32.to_le_bytes());
    body.extend(3_i32.to_le_bytes());
    let text_element = body.len();
    body.extend([0; 16]);
    write_string(&mut body, "cm");
    write_string(&mut body, "m");
    body.extend(NUMERIC_FORMAT_CLASS_ID);
    body.extend(21_u32.to_le_bytes());
    body.extend(1_u16.to_le_bytes());
    body.extend([0; 22]);
    write_string(&mut body, ":");

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(SCALE_TEXT_CLASS_ID);
    let body_offset = bytes.len();
    bytes.extend(&body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [entry] = tail.scale_text_extensions.as_slice() else {
        panic!("应读取一条无键 ScaleText 扩展");
    };
    assert_eq!(entry.index, 0);
    assert_eq!(entry.body.format(), Some("1:1000"));
    assert_eq!(entry.body.separator(), Some(":"));
    assert_eq!(refs.len(), 2); // Page 键 9 和 NumericFormat 键 21。
    assert!(refs.contains(21));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let size = offset + 4..offset + 12;
    bytes[size.clone()].copy_from_slice(&((body.len() - 1) as u64).to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    bytes[size].copy_from_slice(&((body.len() + 4) as u64).to_le_bytes());
    let child_offset = body_offset + text_element;
    bytes[child_offset..child_offset + 16].fill(0xab);
    bytes.splice(child_offset + 16..child_offset + 16, 22_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.scale_text_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + body.len() + 4]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));
}

#[test]
fn layout_preserves_surround_extensions_with_inline_map() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::map_surround_family::{
        MARKER_NORTH_ARROW_CLASS_ID, SCALE_TEXT_CLASS_ID, SCALEBAR_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    let records = [
        (MARKER_NORTH_ARROW_CLASS_ID, &[2, 0, 4, 0][..]),
        (SCALE_TEXT_CLASS_ID, &[3, 0][..]),
        (SCALEBAR_CLASS_ID, &[1, 0][..]),
    ]
    .map(|(class, version)| {
        let mut body = version.to_vec();
        body.extend([3, 0, 2, 0, 0, 0, 0, 0]); // 共用版本 3 和空名称。
        body.extend(MAP_CLASS_ID);
        body.extend(22_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class);
        bytes.extend(&body);
        (class, body)
    });
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.marker_north_arrow_extensions.is_empty());
    assert!(tail.scale_text_extensions.is_empty());
    assert!(tail.scalebar_extensions.is_empty());
    assert_eq!(tail.opaque_extensions.len(), records.len());
    for (index, (entry, (class, body))) in tail.opaque_extensions.iter().zip(records).enumerate() {
        assert_eq!(entry.index, index);
        assert_eq!(entry.class_id, class);
        assert_eq!(entry.body, body);
    }
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}
