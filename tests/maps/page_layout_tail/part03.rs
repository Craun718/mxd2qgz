//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn layout_reads_unkeyed_scale_line_extensions() {
    use mxd2qgz::maps::map_surround_family::{
        SCALE_LINE_CLASS_ID, STEPPED_SCALE_LINE_CLASS_ID, ScaleLineKind10_1,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    for (class, kind) in [
        (SCALE_LINE_CLASS_ID, ScaleLineKind10_1::ScaleLine),
        (
            STEPPED_SCALE_LINE_CLASS_ID,
            ScaleLineKind10_1::SteppedScaleLine,
        ),
    ] {
        let mut body = 1_u16.to_le_bytes().to_vec();
        body.extend(6_u16.to_le_bytes());
        body.extend(3_u16.to_le_bytes());
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 16 + 2 + 32]);
        body.extend([0; 8 + 6 + 4]);
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 4 + 8 + 16 + 4 + 4 + 8 + 16 + 16 + 4 + 8 + 2 + 2]);
        body.extend(1_u16.to_le_bytes());
        let symbol_offset = body.len();
        body.extend([0; 16]);
        body.extend(2_u16.to_le_bytes());
        body.extend([0; 32 + 16 + 8]);
        if kind == ScaleLineKind10_1::SteppedScaleLine {
            body.extend(13_f64.to_le_bytes());
        }

        let encode_layout = |body: &[u8]| {
            let mut bytes = baseline[..offset].to_vec();
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend((body.len() as u64).to_le_bytes());
            bytes.extend(class);
            bytes.extend(body);
            bytes.extend(&baseline[offset + 4..]);
            bytes
        };
        let bytes = encode_layout(&body);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let layout =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        let [line] = layout.scale_line_extensions.as_slice() else {
            panic!("应读取一条无键线式比例尺扩展");
        };
        assert_eq!(line.index, 0);
        assert_eq!(line.body.kind, kind);
        assert_eq!(
            line.body.stepped_bar_height(),
            (kind == ScaleLineKind10_1::SteppedScaleLine).then_some(13.0)
        );
        assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(refs.len(), 1);
        assert_eq!(reader.remaining(), 0);

        let bytes = encode_layout(&body[..body.len() - 1]);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert!(refs.is_empty());
        assert_eq!(reader.position(), 0);

        body[symbol_offset..symbol_offset + 16].fill(0x81);
        body.splice(symbol_offset + 16..symbol_offset + 16, 90_u32.to_le_bytes());
        let bytes = encode_layout(&body);
        let mut reader = Reader::new(&bytes);
        let layout =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        assert!(layout.scale_line_extensions.is_empty());
        assert_eq!(layout.opaque_extensions[0].body, body);
        assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
        assert!(!refs.contains(90));
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn layout_reads_unkeyed_fill_scalebar_subclasses() {
    use mxd2qgz::maps::map_surround_family::{
        ALTERNATING_SCALEBAR_CLASS_ID, DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID,
        HOLLOW_SCALEBAR_CLASS_ID, SINGLE_DIVISION_SCALEBAR_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    for (class, fill_count) in [
        (HOLLOW_SCALEBAR_CLASS_ID, 2),
        (ALTERNATING_SCALEBAR_CLASS_ID, 2),
        (DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID, 2),
        (SINGLE_DIVISION_SCALEBAR_CLASS_ID, 1),
    ] {
        let mut body = 1_u16.to_le_bytes().to_vec();
        body.extend(6_u16.to_le_bytes());
        body.extend(3_u16.to_le_bytes());
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 16 + 2 + 32]);
        body.extend([0; 8 + 6 + 4]);
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 4 + 8 + 16 + 4 + 4 + 8 + 16 + 16 + 4 + 8 + 2 + 2]);
        body.extend(1_u16.to_le_bytes());
        body.extend(13_f64.to_le_bytes());
        body.extend(vec![0; 16 * fill_count]);
        body.extend(2_u16.to_le_bytes());
        body.extend([0; 32 + 16 + 8]);
        for cut in [0, 1] {
            let mut bytes = baseline[..offset].to_vec();
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend(((body.len() - cut) as u64).to_le_bytes());
            bytes.extend(class);
            bytes.extend(&body[..body.len() - cut]);
            bytes.extend(&baseline[offset + 4..]);
            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(&bytes);
            let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false);
            if cut != 0 {
                assert!(result.is_err());
                assert!(refs.is_empty());
                assert_eq!(reader.position(), 0);
                continue;
            }
            let layout = result.unwrap();
            let [bar] = layout.scalebar_subclass_extensions.as_slice() else {
                panic!("应读取一条无键填充比例尺扩展");
            };
            assert_eq!(bar.index, 0);
            assert_eq!(bar.body.bar_height(), Some(13.0));
            assert_eq!(bar.body.fill_symbols.len(), fill_count);
            assert!(layout.opaque_extensions.is_empty());
            assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
            assert_eq!(refs.len(), 1);
            assert_eq!(reader.position(), bytes.len());
        }
    }
}

#[test]
fn layout_reads_native_default_scalebar_extension() {
    use mxd2qgz::maps::map_surround_family::SCALEBAR_CLASS_ID;

    // Map.dll 10.1 保存的 252 字节无键对象体。
    let body = [
        0x01, 0x00, 0x03, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
        0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x03, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x59, 0x40, 0x01, 0x00, 0x01, 0x00, 0x02, 0x00, 0x0a, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x04, 0x00, 0x00, 0x00, 0xfe, 0xff, 0xff, 0xff, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04,
        0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(SCALEBAR_CLASS_ID);
    bytes.extend(body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [bar] = tail.scalebar_extensions.as_slice() else {
        panic!("应读取一条独立比例尺扩展");
    };
    assert_eq!(bar.index, 0);
    assert_eq!(bar.body.version, 1);
    assert_eq!(bar.body.common.version, 3);
    assert_eq!(bar.body.head_ints, [3, 4, 5]);
    assert_eq!(bar.body.bar_double, 100.0);
    assert_eq!(bar.body.bar_shorts, [1, 1, 2]);
    assert!(bar.body.stop.is_none());
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    // 原生重存保留了首组旧标量和第一个字体槽之前的 20 个 DWORD。
    let body_start = offset + 4 + 24;
    bytes[body_start + 60..body_start + 86].copy_from_slice(&[
        0xf9, 0xff, 0xff, 0xff, 0x17, 0x00, 0x00, 0x00, 0x29, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xd0, 0x53, 0x40, 0x03, 0x00, 0x00, 0x00, 0xfe, 0xff,
    ]);
    for (index, chunk) in bytes[body_start + 86..body_start + 166]
        .chunks_exact_mut(4)
        .enumerate()
    {
        chunk.copy_from_slice(&(0xabc0_0000 + index as u32).to_le_bytes());
    }
    // 10.1 重存探针的字体槽间字段和非空字符串。
    for (index, field_offset) in [182, 186, 206, 216, 220, 224, 228, 248]
        .into_iter()
        .enumerate()
    {
        bytes[body_start + field_offset..body_start + field_offset + 4]
            .copy_from_slice(&(0xabd0_0000 + index as u32).to_le_bytes());
    }
    bytes.splice(
        body_start + 210..body_start + 216,
        [6, 0, 0, 0, b'k', 0, b'm', 0, 0, 0],
    );
    bytes[offset + 4..offset + 12].copy_from_slice(&256_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let bar = &tail.scalebar_extensions[0].body;
    assert_eq!(bar.head_ints, [(-7_i32) as u32, 23, 41]);
    assert_eq!(bar.bar_double, 79.25);
    assert_eq!(
        bar.raw_before_tail,
        [0xabc0_0000, 0xabc0_0001, 0xabc0_0002, 0xabc0_0003]
    );
    assert_eq!(
        bar.raw_tail,
        std::array::from_fn(|index| 0xabc0_0004 + index as u32)
    );
    assert!(bar.stop.is_none());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(bar.bar_shorts, [3, 0, (-2_i16) as u16]);
    assert_eq!(bar.mid_pair, [0xabd0_0000, 0xabd0_0001]);
    assert_eq!(bar.tail_uint, Some(0xabd0_0002));
    assert_eq!(bar.tail_string, "km");
    assert_eq!(
        bar.tail_ints,
        [0xabd0_0003, 0xabd0_0004, 0xabd0_0005, 0xabd0_0006]
    );
    assert_eq!(bar.last_uint, Some(0xabd0_0007));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4..offset + 12].copy_from_slice(&255_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_optimization_app_uses_native_legacy_version_boundaries() {
    let class_id = [
        0xbb, 0xd3, 0x13, 0x06, 0xfd, 0x0e, 0xc5, 0x45, 0x85, 0x1c, 0x4b, 0x25, 0xdf, 0xfa, 0x31,
        0x2e,
    ];
    // 10.1 LoadExtensions 探针中，各版本在哨兵前实际消费的体长。
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    for (version, size) in [
        (-1_i16, 2_u64),
        (0, 2),
        (1, 2),
        (2, 30),
        (3, 32),
        (4, 48),
        (5, 34),
        (6, 18),
        (10, 2),
    ] {
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(size.to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(version.to_le_bytes());
        if (2..=5).contains(&version) {
            bytes.extend([0x55; 16]);
        }
        if (2..=4).contains(&version) {
            bytes.extend([1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 0, 0]);
        }
        if (3..=4).contains(&version) {
            bytes.extend([6, 0]);
        }
        if (4..=6).contains(&version) {
            bytes.extend([0; 16]);
        }
        bytes.extend(&baseline[offset + 4..]);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false);
        if version == 10 {
            assert!(result.is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
            continue;
        }
        let tail = result.unwrap_or_else(|err| panic!("版本 {version}: {err}"));
        let [extension] = tail.optimization_app_extensions.as_slice() else {
            panic!("版本 {version} 应读取一条地图优化应用扩展");
        };
        assert_eq!(extension.version, version as u16);
        assert_eq!(
            extension.legacy_guid,
            (2..=5).contains(&version).then_some([0x55; 16])
        );
        assert_eq!(
            extension.legacy_values,
            (2..=4).contains(&version).then_some(([1, 2, 3, 4], 5))
        );
        assert_eq!(
            extension.legacy_short,
            (3..=4).contains(&version).then_some(6)
        );
        assert_eq!(
            extension.properties.as_ref().map(|slot| &slot.entry),
            (version >= 4).then_some(&ObjectEntry10_1::Null)
        );
        assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_reads_native_share_info_and_optimization_list_back_reference() {
    let share_id = [
        0x4f, 0x27, 0x02, 0x8f, 0x37, 0x29, 0x8e, 0x4e, 0xab, 0x1d, 0x0f, 0xd0, 0x1b, 0x3a, 0x20,
        0x8b,
    ];
    let app_id = [
        0xbb, 0xd3, 0x13, 0x06, 0xfd, 0x0e, 0xc5, 0x45, 0x85, 0x1c, 0x4b, 0x25, 0xdf, 0xfa, 0x31,
        0x2e,
    ];
    let mut share = [0_u8; 36];
    share[0] = 2;
    share[4] = 2;
    share[30] = 2;
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(36_u64.to_le_bytes());
    bytes.extend(share_id);
    bytes.extend(share);
    let app_header = bytes.len();
    bytes.extend(98_u64.to_le_bytes());
    bytes.extend(app_id);
    bytes.extend(8_u16.to_le_bytes());
    bytes.extend([0; 16]); // 空属性集。
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(share_id);
    bytes.extend(75_u32.to_le_bytes());
    bytes.extend(share);
    bytes.extend(share_id);
    bytes.extend(75_u32.to_le_bytes());
    bytes.extend(78_u64.to_le_bytes());
    bytes.extend(app_id);
    bytes.extend(7_u16.to_le_bytes());
    bytes.extend([0; 16]); // 空属性集。
    bytes.extend(share_id);
    bytes.extend(76_u32.to_le_bytes());
    bytes.extend(share);
    bytes.extend(0_u32.to_le_bytes()); // v7 单槽之后仍有列表计数。
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.share_info_extensions.as_slice() else {
        panic!("应读取一条无键 ShareInfo 扩展");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(extension.body.version, 2);
    assert_eq!(extension.body.flag, 0);
    assert_eq!(extension.body.first_string, "");
    assert_eq!(extension.body.second_string.as_deref(), Some(""));
    assert_eq!(
        extension.body.server_connection.entry,
        ObjectEntry10_1::Null
    );
    let [app, legacy] = tail.optimization_app_extensions.as_slice() else {
        panic!("应读取 v8 和 v7 地图优化应用扩展");
    };
    assert_eq!(app.entry_count, Some(2));
    let [first, second] = app.share_entries.as_slice() else {
        panic!("应读取新 ShareInfo 对象及其回引");
    };
    assert_eq!(first.body.as_ref(), Some(&extension.body));
    assert_eq!(
        second.entry,
        ObjectEntry10_1::BackReference {
            class_id: share_id,
            key: 75
        }
    );
    assert_eq!(legacy.version, 7);
    assert_eq!(legacy.entry_count, Some(0));
    assert!(legacy.share_entries.is_empty());
    assert_eq!(
        legacy.legacy_share_entry.as_ref().unwrap().body.as_ref(),
        Some(&extension.body)
    );
    assert!(refs.contains(76));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert!(refs.contains(75));

    bytes[app_header] -= 1;
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn layout_reads_optimization_app_extension_and_preserves_unknown_entries() {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let class_id = [
        0xbb, 0xd3, 0x13, 0x06, 0xfd, 0x0e, 0xc5, 0x45, 0x85, 0x1c, 0x4b, 0x25, 0xdf, 0xfa, 0x31,
        0x2e,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());

    // 原生 v9 默认记录。
    bytes.extend(38_u64.to_le_bytes());
    bytes.extend(class_id);
    bytes.extend(9_u16.to_le_bytes());
    bytes.extend([0; 36]);

    // 构造 v4 的旧字段和已支持的非空 PropertySet。
    bytes.extend(58_u64.to_le_bytes());
    bytes.extend(class_id);
    bytes.extend(4_u16.to_le_bytes());
    bytes.extend([0x55; 16]);
    for value in [1_u16, 2, 3, 4] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(6_u16.to_le_bytes());
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(71_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 0, 0]);

    // 后续对象未知时，回退整个扩展且撤销已登记的属性集。
    let mut opaque = 8_u16.to_le_bytes().to_vec();
    opaque.extend(PROPERTY_SET_CLASS_ID);
    opaque.extend(73_u32.to_le_bytes());
    opaque.extend([1, 0, 0, 0, 0, 0]);
    opaque.extend(1_u32.to_le_bytes());
    opaque.extend([0x77; 16]);
    opaque.extend(74_u32.to_le_bytes());
    bytes.extend((opaque.len() as u64).to_le_bytes());
    bytes.extend(class_id);
    bytes.extend(&opaque);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [default, legacy] = tail.optimization_app_extensions.as_slice() else {
        panic!("应读取两条地图优化应用扩展");
    };
    assert_eq!(
        (default.index, default.version, default.entry_count),
        (0, 9, Some(0))
    );
    assert_eq!(
        default.properties.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(
        default.server_connection.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(
        (legacy.index, legacy.version, legacy.legacy_guid),
        (1, 4, Some([0x55; 16]))
    );
    assert_eq!(legacy.legacy_values, Some(([1, 2, 3, 4], 5)));
    assert_eq!(legacy.legacy_short, Some(6));
    assert!(legacy.properties.as_ref().unwrap().body.is_some());
    assert!(refs.contains(71));
    assert!(!refs.contains(73));
    assert!(!refs.contains(74));
    let [unread] = tail.opaque_extensions.as_slice() else {
        panic!("应保留一条含未知对象的扩展");
    };
    assert_eq!(
        (unread.index, unread.class_id, &unread.body),
        (2, class_id, &opaque)
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 37;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_geographic_and_projected_coordinate_system_extensions() {
    use mxd2qgz::maps::page_layout_tail::LayoutCoordinateSystemBody10_1;
    use mxd2qgz::objects::{
        spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
        spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    let mut headers = Vec::new();
    for (class_id, size, version, double_count) in [
        (GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID, 121_u64, 7_u16, 12),
        (PROJECTED_COORDINATE_SYSTEM_CLASS_ID, 105, 6, 10),
    ] {
        headers.push(bytes.len());
        bytes.extend(size.to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 21]); // 空 WKT、四个空域字符串、垂向标志。
        for index in 0..double_count {
            if index == double_count - 10 {
                bytes.extend(0_u16.to_le_bytes()); // 精度标志在范围之后。
            }
            bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
        }
    }
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [geographic, projected] = tail.coordinate_system_extensions.as_slice() else {
        panic!("应读取地理和投影坐标系扩展");
    };
    assert_eq!((geographic.index, projected.index), (0, 1));
    let LayoutCoordinateSystemBody10_1::Geographic(geographic) = &geographic.body else {
        panic!("应读取地理坐标系");
    };
    let LayoutCoordinateSystemBody10_1::Projected(projected) = &projected.body else {
        panic!("应读取投影坐标系");
    };
    assert_eq!((geographic.save_version, projected.save_version), (7, 6));
    assert!(geographic.wkt.is_empty() && projected.wkt.is_empty());
    assert_eq!(
        geographic.extent.unwrap().map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 2]
    );
    assert_eq!(
        projected.trailing_doubles.unwrap().map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 3]
    );
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    for header in headers {
        let mut truncated = bytes.clone();
        truncated[header] -= 1;
        let mut reader = Reader::new(&truncated);
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), baseline_refs);
    }
}

#[test]
fn layout_reads_native_unknown_coordinate_system_extension() {
    use mxd2qgz::objects::spatial_reference_slots::UNKNOWN_COORDINATE_SYSTEM_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(122_u64.to_le_bytes());
    bytes.extend(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend(16_u32.to_le_bytes());
    for unit in "Unknown".encode_utf16().chain([0]) {
        bytes.extend(unit.to_le_bytes());
    }
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend(0_u16.to_le_bytes());
    for _ in 0..10 {
        bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
    }
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.unknown_coordinate_system_extensions.as_slice() else {
        panic!("应读取一条 UnknownCoordinateSystem 扩展");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(extension.body.save_version, 3);
    assert_eq!(extension.body.strings, ["Unknown", "", "", ""]);
    let precision = extension.body.precision.as_ref().unwrap();
    assert_eq!(precision.flags, 0);
    assert_eq!(
        precision.doubles.map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 7]
    );
    assert_eq!(
        extension.body.tolerances.unwrap().map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 3]
    );
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    for size in [121, 123] {
        bytes[offset + 4] = size;
        let mut reader = Reader::new(&bytes);
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), baseline_refs);
    }
}

#[test]
fn layout_reads_native_envelope_extension_without_object_key() {
    use mxd2qgz::objects::envelope::{ENVELOPE_CLASS_ID, SpatialReferenceEntry10_1};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(54_u64.to_le_bytes());
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(3_u16.to_le_bytes());
    for _ in 0..4 {
        bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
    }
    bytes.extend([0; 20]); // 属性标志和空空间参考对象头。
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [envelope] = tail.envelope_extensions.as_slice() else {
        panic!("应读取一条 Envelope 扩展");
    };
    assert_eq!(envelope.index, 0);
    assert_eq!(envelope.body.version, 3);
    assert_eq!(
        envelope.body.coords.map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 4]
    );
    assert_eq!(envelope.body.attribute_flags, Some(0));
    assert!(matches!(
        envelope.body.spatial_reference,
        Some(SpatialReferenceEntry10_1::Null)
    ));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 53;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_uid_extension_without_object_key() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;

    // 10.1 LayerLib 写出的 UID v1，扩展头后直接是 23 字节对象体。
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(23_u64.to_le_bytes());
    bytes.extend(UID_CLASS_ID);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 21]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [uid] = tail.uid_extensions.as_slice() else {
        panic!("应读取一条 UID 扩展");
    };
    assert_eq!(uid.index, 0);
    assert_eq!(uid.body.version, 1);
    assert_eq!(uid.body.flag, 0);
    assert_eq!(uid.body.guid, [0; 16]);
    assert_eq!(uid.body.value_18, 0);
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

    for bad_size in [22, 24] {
        bytes[offset + 4] = bad_size;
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
fn bounded_layout_extensions_preserve_unknown_and_leave_following_slot_aligned() {
    use std::io::Write;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    use mxd2qgz::maps::map_surround::{
        AOI_BOOKMARK_CLASS_ID, FEATURE_BOOKMARK_CLASS_ID, LEGEND_CLASS_ID,
    };
    use mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID;
    let empty = [2, 0, 0, 0, 0, 0];
    let mut aoi = vec![0; 2 + 16];
    aoi.extend(empty);
    let mut feature = vec![0; 2 + 4 + 16];
    feature.extend(empty);
    let mut legend = vec![2, 0, 1, 0];
    legend.extend(empty);
    legend.extend([0; 32]);
    legend.extend(empty);
    legend.extend([0; 12]);
    let mut frame = vec![4, 0];
    frame.extend([0; 16 + 8]);
    frame.extend([2, 0, 3, 0]);
    frame.extend([0; 16 + 4 + 2 + 2]);
    frame.extend(empty.repeat(2));
    frame.extend([0; 4 + 16 + 32 + 2 + 16]);
    let mut map = vec![0; 2];
    map.extend(empty.repeat(2));
    map.extend([0; 16 + 12 + 16 + 4 + 40 + 16 + 4 + 18 + 32]);
    let snap_class = |id| {
        [
            id, 0x81, 0xe0, 0x31, 0x02, 0xcb, 0xd1, 0x11, 0x87, 0x6c, 0, 0, 0xf8, 0x75, 0x17, 0x20,
        ]
    };
    let unknown_class = [0x93; 16];
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(12_u32.to_le_bytes());
    for (class_id, body) in [
        (unknown_class, &[0xaa, 0xbb, 0xcc][..]),
        (optimization_class, &[][..]),
        (optimization_class, &[1, 0, 0, 0, 0, 0][..]),
        (
            optimization_class,
            &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff][..],
        ),
        (AOI_BOOKMARK_CLASS_ID, aoi.as_slice()),
        (FEATURE_BOOKMARK_CLASS_ID, feature.as_slice()),
        (LEGEND_CLASS_ID, legend.as_slice()),
        (MAP_FRAME_CLASS_ID, frame.as_slice()),
        (mxd2qgz::maps::map_object::MAP_CLASS_ID, map.as_slice()),
        (snap_class(0xac), &[0; 10]),
        (snap_class(0xad), &[0; 20]),
        (snap_class(0xae), &[0; 12]),
    ] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(body);
    }
    bytes.extend(&baseline[extensions_offset + 4..]);
    let end = bytes.len();
    bytes.extend(0x1234_u16.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert_eq!(tail.map_extensions.len(), 1);
    assert_eq!(tail.map_extensions[0].index, 8);
    assert_eq!(tail.map_extensions[0].prefix.version, 0);
    assert_eq!(
        tail.map_extensions[0].suffix.stop,
        mxd2qgz::maps::map_object::MapSuffixStop::Complete
    );
    assert_eq!(tail.opaque_extensions.len(), 2);
    assert_eq!(tail.opaque_extensions[0].index, 0);
    assert_eq!(tail.opaque_extensions[0].class_id, unknown_class);
    assert_eq!(tail.opaque_extensions[0].body, [0xaa, 0xbb, 0xcc]);
    assert_eq!(tail.opaque_extensions[1].index, 1);
    assert!(tail.opaque_extensions[1].body.is_empty());
    assert_eq!(tail.optimization_extensions.len(), 2);
    assert_eq!(tail.optimization_extensions[0].version, 1);
    let old = &tail.optimization_extensions[1];
    assert_eq!(old.version, u16::MAX);
    assert!(old.prepare_results.is_empty());
    assert!(old.string_2.is_none());
    assert!(tail.version_11_slot.is_some());
    assert_eq!(reader.position(), end);

    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(11_u16.to_le_bytes());
    page.extend([0; 8]);
    page.extend(&bytes[..end]);
    page.extend(0_u16.to_le_bytes());

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("布局扩展.mxd");
    let mut document = cfb::create(&path).unwrap();
    for (name, data) in [("/Maps", &[0; 8][..]), ("/PageLayout", page.as_slice())] {
        document
            .create_stream(name)
            .unwrap()
            .write_all(data)
            .unwrap();
    }
    drop(document);
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mxd2qgz"))
        .arg("parse")
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("已解析扩展 MapOptimizationLayoutExtension × 2"),
        "{stdout}"
    );
    for class in [
        "AOIBookmark",
        "FeatureBookmark",
        "Legend",
        "MapFrame",
        "Map",
        "RulerSettings",
        "SnapGrid",
        "SnapGuides",
    ] {
        assert!(
            stdout.contains(&format!("已解析扩展 {class} × 1")),
            "{stdout}"
        );
    }
    for (index, class, length) in [(0, unknown_class, 3), (1, optimization_class, 0)] {
        let class = mxd2qgz::storage::class_id_hex(&class);
        assert!(
            stdout.contains(&format!("保留扩展[{index}]，类 {class}，{length} 字节")),
            "{stdout}"
        );
    }

    bytes[extensions_offset + 4..extensions_offset + 12].copy_from_slice(&8192_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn layout_optimization_extension_reads_connection_and_shared_reference() {
    use mxd2qgz::layers::cache_tile_reader::AGS_SERVER_CONNECTION_NAME;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    for is_new in [true, false] {
        let mut body = 3_u16.to_le_bytes().to_vec();
        body.extend([0; 4]); // 空准备结果。
        body.extend([2, 0, 0, 0, 0, 0]); // 空字符串。
        body.extend([0; 8]);
        body.extend(if is_new {
            AGS_SERVER_CONNECTION_NAME
        } else {
            [0x93; 16]
        });
        body.extend(73_u32.to_le_bytes());
        if is_new {
            body.extend(1_u16.to_le_bytes());
            body.extend([0; 16]); // 空 PropertySet。
        }
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(optimization_class);
        bytes.extend(body);
    }
    bytes.extend(&baseline[extensions_offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let connection = tail.optimization_extensions[0]
        .server_connection
        .as_ref()
        .unwrap();
    assert_eq!(connection.body.as_ref().unwrap().version, 1);
    let reference = tail.optimization_extensions[1]
        .server_connection
        .as_ref()
        .unwrap();
    assert!(matches!(
        reference.entry,
        ObjectEntry10_1::BackReference { key: 73, .. }
    ));
    assert!(refs.contains(73));
    assert_eq!(reader.position(), bytes.len());

    let mut reader = Reader::new(&bytes[..bytes.len() - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);

    // 未知连接名出现在第二条扩展时，第一条及其对象键仍应保留。
    let mut unknown = bytes.clone();
    let second_body_start = unknown.len() - 8 - (2 + 4 + 6 + 8 + 20);
    let second_connection = unknown.len() - 8 - 20;
    unknown[second_connection + 16..second_connection + 20].copy_from_slice(&74_u32.to_le_bytes());
    let mut reader = Reader::new(&unknown);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert_eq!(tail.optimization_extensions.len(), 1);
    let [opaque] = tail.opaque_extensions.as_slice() else {
        panic!("应保留未知连接名所在的布局扩展");
    };
    assert_eq!(opaque.index, 1);
    assert_eq!(opaque.body, unknown[second_body_start..unknown.len() - 8]);
    assert!(refs.contains(73));
    assert!(!refs.contains(74));
    assert_eq!(reader.position(), unknown.len());

    // 伪装为正确 CLSID 的回引仍不能把 Page 当作连接名。
    let reference_start = bytes.len() - 8 - 20;
    bytes[reference_start..reference_start + 16].copy_from_slice(&AGS_SERVER_CONNECTION_NAME);
    bytes[reference_start + 16..reference_start + 20].copy_from_slice(&9_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}
