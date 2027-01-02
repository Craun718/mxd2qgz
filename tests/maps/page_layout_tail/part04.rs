//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn layout_optimization_extension_reads_prepare_result_versions_and_options() {
    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let converter_class = [
        0x24, 0x42, 0x31, 0x97, 0xa2, 0x2d, 0x39, 0x49, 0xac, 0xc5, 0xdd, 0x7c, 0x0a, 0x7b, 0xfc,
        0x8b,
    ];
    let mut body = 1_u16.to_le_bytes().to_vec();
    body.extend(2_i32.to_le_bytes());
    for version in [1_i16, 2] {
        body.extend(version.to_le_bytes());
        body.extend(17_u32.to_le_bytes());
        body.extend(19_u32.to_le_bytes());
        body.extend(converter_class);
        body.extend(73_u32.to_le_bytes());
        if version == 1 {
            body.extend(1_i16.to_le_bytes());
            body.extend(23_u32.to_le_bytes());
            body.extend([
                0x4f, 0xfa, 0xe9, 0xe7, 0xc6, 0xfc, 0x3d, 0x48, 0x94, 0x50, 0xff, 0x38, 0xb6, 0xa2,
                0xc3, 0x15,
            ]);
            body.extend(74_u32.to_le_bytes());
            body.extend(1_u16.to_le_bytes());
            body.extend([0; 16]); // 模板参数内的空属性集。
            body.extend([0; 32]); // 空 IUnknown 和 IMap。
        } else {
            body.extend(1_i32.to_le_bytes());
            body.extend([0; 16]);
        }
    }
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(optimization_class);
    bytes.extend(body);
    bytes.extend(&baseline[extensions_offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let results = &tail.optimization_extensions[0].prepare_results;
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].raw_longs, [17, 19]);
    assert_eq!(results[0].converter.body.as_ref().unwrap().raw_long, 23);
    assert_eq!(
        results[0].legacy_map.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(results[1].objects, [ObjectEntry10_1::Null]);
    assert!(matches!(
        results[1].converter.entry,
        ObjectEntry10_1::BackReference { key: 73, .. }
    ));
    assert!(matches!(
        results[0].converter.body.as_ref().unwrap().properties.body,
        Some(mxd2qgz::maps::page_layout_tail::ConverterProperties10_1::RasterTemplate(_))
    ));
    assert!(refs.contains(73) && refs.contains(74));
    assert_eq!(reader.position(), bytes.len());

    let mut reader = Reader::new(&bytes[..bytes.len() - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
    // 转换选项或其属性集类未知时仍读到布局后继字段。
    let body_start = extensions_offset + 4 + 24;
    let converter_class = body_start + 2 + 4 + 2 + 8;
    let property_class = converter_class + 20 + 2 + 4;
    for offset in [converter_class, property_class] {
        let mut bytes = bytes.clone();
        bytes[offset..offset + 16].fill(0x77);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        refs.register(91);
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        assert!(tail.optimization_extensions.is_empty());
        let [opaque] = tail.opaque_extensions.as_slice() else {
            panic!("应保留一条布局优化扩展");
        };
        assert_eq!(opaque.body, bytes[body_start..bytes.len() - 8]);
        assert_eq!(refs.len(), 2);
        assert!(refs.contains(91));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_preserves_optimization_with_unknown_prepare_result_object() {
    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let mut body = 1_u16.to_le_bytes().to_vec();
    body.extend(1_u32.to_le_bytes());
    body.extend(2_u16.to_le_bytes());
    body.extend([0; 8 + 16]); // 两个 LONG 和空转换选项。
    body.extend(1_u32.to_le_bytes());
    body.extend([0x77; 16]);
    body.extend(74_u32.to_le_bytes());
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(optimization_class);
    bytes.extend(&body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.optimization_extensions.is_empty());
    let [opaque] = tail.opaque_extensions.as_slice() else {
        panic!("应保留一条有界扩展");
    };
    assert_eq!(
        (opaque.index, opaque.class_id, &opaque.body),
        (0, optimization_class, &body)
    );
    assert!(!refs.contains(74));
    assert_eq!(reader.position(), bytes.len());

    use mxd2qgz::layers::group_layer::GROUP_LAYER_CLASS_ID;
    let body_start = offset + 4 + 24;
    let class_start = body_start + body.len() - 20;
    bytes[class_start..class_start + 16].copy_from_slice(&GROUP_LAYER_CLASS_ID);
    let mut group = 1_u16.to_le_bytes().to_vec();
    group.extend([2, 0, 0, 0, 0, 0]); // 空名称。
    group.extend([0; 6 + 16 + 4]); // 标量和空子层集合。
    let size = (body.len() + group.len()) as u64;
    bytes[offset + 4..offset + 12].copy_from_slice(&size.to_le_bytes());
    bytes.splice(body_start + body.len()..body_start + body.len(), group);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.opaque_extensions.is_empty());
    assert!(matches!(
        tail.optimization_extensions[0].prepare_results[0]
            .objects
            .as_slice(),
        [ObjectEntry10_1::NewObject {
            class_id: GROUP_LAYER_CLASS_ID,
            key: 74
        }]
    ));
    assert!(refs.contains(74));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_prepare_results_read_new_maps_and_validate_legacy_map_key() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let map = complete_layout_map_v18();

    let mut body = 1_u16.to_le_bytes().to_vec();
    body.extend(3_i32.to_le_bytes());
    for (version, key, is_new) in [(1_u16, 73_u32, true), (2, 74, true), (1, 74, false)] {
        body.extend(version.to_le_bytes());
        body.extend([0; 8 + 16]);
        if version == 1 {
            body.extend([0; 16]); // 空 IUnknown，随后是固定 IMap。
        } else {
            body.extend(1_i32.to_le_bytes());
        }
        // 回引槽按实际登记的 Map 实例查询接口。
        body.extend(if is_new { MAP_CLASS_ID } else { [0x93; 16] });
        body.extend(key.to_le_bytes());
        if is_new {
            body.extend(&map);
        }
    }
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(optimization_class);
    bytes.extend(&body);
    bytes.extend(&baseline[extensions_offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let results = &tail.optimization_extensions[0].prepare_results;
    let legacy_map = results[0]
        .legacy_map
        .as_ref()
        .unwrap()
        .body
        .as_ref()
        .unwrap();
    assert_eq!(legacy_map.0.version, 18);
    assert!(matches!(
        results[1].objects[0],
        ObjectEntry10_1::NewObject { key: 74, .. }
    ));
    assert!(matches!(
        results[2].legacy_map.as_ref().unwrap().entry,
        ObjectEntry10_1::BackReference { key: 74, .. }
    ));
    assert_eq!(reader.position(), bytes.len());

    let back_reference_key = bytes.len() - 8 - 4;
    bytes[back_reference_key..back_reference_key + 4].copy_from_slice(&9_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn page_layout_tail_reads_new_map_and_checks_registered_map_references() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;

    let baseline = layout_tail(0, 0);
    let offset = baseline.len() - (16 + 8 + 64);
    let mut new_map = MAP_CLASS_ID.to_vec();
    new_map.extend(73_u32.to_le_bytes());
    new_map.extend(complete_layout_map_v18());
    let mut bytes = baseline.clone();
    bytes.splice(offset..offset + 16, new_map);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 0, 0, 8192, |_| false).unwrap();
    assert_eq!(result.map_body.unwrap().0.version, 18);
    assert_eq!(reader.position(), bytes.len());

    let mut reference = baseline;
    reference[offset..offset + 16].copy_from_slice(&[0x93; 16]);
    reference.splice(offset + 16..offset + 16, 73_u32.to_le_bytes());
    // 第二次读取时将纸张改为前一条已读对象的回引。
    reference.drain(20..20 + (2 + 4 + 4 + 2 + 4 + 16 + 32 + 4 + 3 * 16));
    let mut reader = Reader::new(&reference);
    let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 0, 0, 8192, |_| false).unwrap();
    assert!(matches!(
        result.map,
        ObjectEntry10_1::BackReference { key: 73, .. }
    ));
    assert_eq!(reader.position(), reference.len());
}

#[test]
fn page_layout_v11_reads_bounded_page_index_and_rolls_back_short_regions() {
    let class = [
        0x02, 0xb3, 0x84, 0x93, 0xe4, 0x16, 0x27, 0x4f, 0xa6, 0xa8, 0x8c, 0x0c, 0x99, 0xf1, 0x25,
        0x79,
    ];
    let mut object = class.to_vec();
    object.extend(73_u32.to_le_bytes());
    object.extend(2_u16.to_le_bytes());
    object.extend(mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID);
    object.extend(74_u32.to_le_bytes());
    object.extend(4_u16.to_le_bytes());
    object.extend(mxd2qgz::maps::map_object::MAP_CLASS_ID);
    object.extend(75_u32.to_le_bytes());
    object.extend(complete_layout_map_v18());
    object.extend([0; 8 + 2 + 2 + 16 + 2]);
    object.extend([2, 0, 0, 0, 0, 0].repeat(2));
    object.extend([0; 4 + 16 + 16 + 16 + 2]);
    object.extend([0; 16]); // 空要素图层。
    let string_count_offset = object.len();
    object.extend(1_i32.to_le_bytes());
    object.extend([2, 0, 0, 0, 0, 0]);
    object.extend(17_u32.to_le_bytes());
    let raw_offset = object.len();
    object.extend([0x93; 32]);
    let feature = mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID;
    object.extend(2_i32.to_le_bytes());
    object.extend(feature);
    object.extend(76_u32.to_le_bytes());
    object.extend(1_u16.to_le_bytes());
    object.extend([2, 0, 0, 0, 0, 0].repeat(2));
    object.extend([0; 6 + 16 + 16 + 16]);
    object.extend([2, 0, 0, 0, 0, 0]);
    object.extend([0; 16 + 2 + 4 + 16]);
    object.extend([2, 0, 0, 0, 0, 0].repeat(2));
    object.extend([0; 8 + 16 + 2 + 16 + 4 + 2]);
    object.extend(feature);
    object.extend(76_u32.to_le_bytes());
    object.extend(18_u32.to_le_bytes());
    object.extend([0; 48]);
    object.extend(19_u32.to_le_bytes());

    let baseline = layout_tail(11, 0);
    let extension_offset = baseline.len() - 12;
    let mut extension = baseline[..extension_offset].to_vec();
    extension.extend(1_u32.to_le_bytes());
    extension.extend(((object.len() - 20) as u64).to_le_bytes());
    extension.extend(class);
    extension.extend(&object[20..]);
    extension.extend(&baseline[extension_offset + 4..]);

    let mut reader = Reader::new(&extension);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [(0, index)] = tail.page_index_extensions.as_slice() else {
        panic!("应读取无键 PageIndex 扩展");
    };
    assert_eq!(index.loaded_index_modes(), [0x9393_9393, 19]);
    assert!(refs.contains(74) && refs.contains(75));
    assert!(!refs.contains(73));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), extension.len());

    // 未知列表项出现在内联地图框和 Map 之后，整条扩展的子键都应回滚。
    let body_offset = extension_offset + 28;
    let first_object = body_offset + raw_offset - 20 + 32 + 4;
    extension[first_object..first_object + 16].fill(0x81);
    let mut reader = Reader::new(&extension);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.page_index_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        extension[body_offset..body_offset + object.len() - 20]
    );
    assert!(!refs.contains(74) && !refs.contains(75) && !refs.contains(76));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), extension.len());

    let mut bytes = layout_tail(11, 0);
    let offset = bytes.len() - 8;
    bytes.truncate(offset);
    bytes.extend((object.len() as u64).to_le_bytes());
    bytes.extend(object);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let index = tail.page_index.unwrap();
    assert_eq!(index.loaded_index_modes(), [0x9393_9393, 19]);
    let frame = index.frame_body.unwrap();
    assert_eq!(frame.prefix.frame_key, 74);
    assert_eq!(frame.embedded_map.unwrap().0.version, 18);
    assert!(refs.contains(74) && refs.contains(75));
    assert_eq!(index.strings, [""]);
    assert_eq!(index.raw_fields, [0x93; 32]);
    assert!(index.objects[0].body.is_some());
    assert!(matches!(
        index.objects[1].entry,
        ObjectEntry10_1::BackReference { key: 76, .. }
    ));
    assert!(refs.contains(76));
    assert_eq!(
        (index.first_long, index.second_long, index.version_2_long),
        (17, 18, Some(19))
    );
    assert!(refs.contains(73));
    assert_eq!(reader.position(), bytes.len());

    let mut reference = layout_tail(11, 0);
    reference.truncate(reference.len() - 8);
    reference.drain(20..20 + (2 + 4 + 4 + 2 + 4 + 16 + 32 + 4 + 3 * 16));
    reference.extend(23_u64.to_le_bytes());
    reference.extend([0x95; 16]);
    reference.extend(73_u32.to_le_bytes());
    reference.extend([0xaa, 0xbb, 0xcc]);
    let mut reader = Reader::new(&reference);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(matches!(
        tail.version_11_slot,
        Some(ObjectEntry10_1::BackReference { key: 73, .. })
    ));
    assert_eq!(tail.page_index_reference_suffix, [0xaa, 0xbb, 0xcc]);
    assert_eq!(reader.position(), reference.len());

    // 把同一包装改成指向已登记的 MapFrame，不能把它当作 PageIndex。
    let key_offset = reference.len() - 7;
    reference[key_offset..key_offset + 4].copy_from_slice(&74_u32.to_le_bytes());
    let original_refs = refs.len();
    let mut reader = Reader::new(&reference);
    let error =
        read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), original_refs);

    for end in offset..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), 0);
    }
    let count_offset = offset + 8 + string_count_offset;
    bytes[count_offset..count_offset + 4].copy_from_slice(&(-1_i32).to_le_bytes());
    bytes.drain(count_offset + 4..count_offset + 10);
    let size = (bytes.len() - offset - 8) as u64;
    bytes[offset..offset + 8].copy_from_slice(&size.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let index = tail.page_index.unwrap();
    assert_eq!(index.string_count, -1);
    assert!(index.strings.is_empty());
    assert_eq!(index.first_long, 17);
    assert_eq!(reader.position(), bytes.len());
    let raw_position = offset + 8 + raw_offset - 6;
    bytes.truncate(bytes.len() - 4);
    let size = (bytes.len() - offset - 8) as u64;
    bytes[offset..offset + 8].copy_from_slice(&size.to_le_bytes());
    for version in [0_u16, 1] {
        bytes[offset + 28..offset + 30].copy_from_slice(&version.to_le_bytes());
        for (stored, modes) in [[0, 2], [0, 0], [0, 1], [1, 2], [2, 2], [5, 2]]
            .into_iter()
            .enumerate()
        {
            bytes[raw_position + 12..raw_position + 16]
                .copy_from_slice(&(stored as u32).to_le_bytes());
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let tail =
                read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
            let index = tail.page_index.unwrap();
            assert_eq!(index.version, version);
            assert_eq!(index.loaded_index_modes(), modes);
            assert_eq!(reader.position(), bytes.len());
        }
    }
}

#[test]
#[ignore = "需要本地下载的 ArcGIS Online 地图册示例"]
fn map_book_data_driven_pages_reads_page_index() {
    use mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID;
    use mxd2qgz::layers::layer_list::{LayerBodyPrefix10_1, LayerEntryObject};
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID;
    use mxd2qgz::version::mxd_version::identify_version;

    let mut document =
        cfb::open("temp/pageindex-public/GenerateMapBookWithIndexPages_10_v2/7_MapPages_DDP.mxd")
            .unwrap();
    let mut read = |name| {
        let mut bytes = Vec::new();
        document
            .open_stream(name)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    };
    let version = identify_version(&read("/Version")).unwrap();
    assert_eq!(
        (version.text.as_str(), version.compatibility_short),
        ("10.0", 18)
    );
    let maps = read("/Maps");
    let page = read("/PageLayout");
    let report = parse_mxd_streams_10_1_with_version(&maps, Some(&page), Some(&version)).unwrap();
    assert_eq!(report.confirmed_tail.unwrap().0 + 4, maps.len());
    let layers = report.layer_list.unwrap();
    let index_layer = &layers.entries[3];
    assert_eq!(index_layer.offset, 0xbda4);
    assert!(matches!(
        index_layer.parsed,
        Some(LayerBodyPrefix10_1::FeatureLayer(_))
    ));
    assert!(matches!(
        index_layer.object,
        LayerEntryObject::Entry(ObjectEntry10_1::NewObject {
            class_id: FEATURE_LAYER_CLASS_ID,
            key: 346,
        })
    ));
    let layout = report.page_layout.unwrap();
    let index_frame = &layout.map_frames[0].prefix;
    assert_eq!(index_frame.frame_key, 706);
    assert_eq!(
        index_frame.map,
        ObjectEntry10_1::BackReference {
            class_id: MAP_CLASS_ID,
            key: 29,
        }
    );
    assert_eq!(layout.consumed_end_offset(), page.len());
    let tail = layout.tail.unwrap();
    let index = tail.page_index.unwrap();
    assert_eq!(layout.prefix.version, 14);
    assert_eq!(layout.consumed_elements, 32);
    assert_eq!(index.version, 2);
    assert_eq!(
        index.frame,
        ObjectEntry10_1::BackReference {
            class_id: MAP_FRAME_CLASS_ID,
            key: 706,
        }
    );
    assert_eq!(
        index.layer.entry,
        ObjectEntry10_1::BackReference {
            class_id: FEATURE_LAYER_CLASS_ID,
            key: 346,
        }
    );
    assert_eq!(index.strings, ["PageName", "PageNumber", "", "", "", ""]);
    assert_eq!(index.loaded_index_modes(), [0, 2]);
}

#[test]
fn layout_last_prepare_result_layer_uses_extension_boundary() {
    const RASTER_LAYER_CLASS_ID: [u8; 16] = [
        0xc9, 0x71, 0x23, 0xd0, 0xf7, 0x35, 0xd2, 0x11, 0xb1, 0xf2, 0, 0xc0, 0x4f, 0x8e, 0xde, 0xff,
    ];
    use mxd2qgz::layers::raster_dataset_name::RASTER_DATASET_NAME_CLASS_ID;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let empty_string = [2, 0, 0, 0, 0, 0];
    for (version, pair) in [(1_u16, false), (1, true), (2, false)] {
        let mut body = version.to_le_bytes().to_vec();
        body.extend(1_u32.to_le_bytes());
        body.extend(2_u16.to_le_bytes());
        body.extend([0; 8 + 16]);
        body.extend(1_u32.to_le_bytes());
        body.extend(RASTER_LAYER_CLASS_ID);
        body.extend(74_u32.to_le_bytes());
        body.extend(12_i32.to_le_bytes());
        body.extend(empty_string.repeat(2));
        body.extend([0; 6]);
        body.extend(1_i32.to_le_bytes());
        body.extend(RASTER_DATASET_NAME_CLASS_ID);
        body.extend(75_u32.to_le_bytes());
        body.extend(4_i32.to_le_bytes());
        body.extend(empty_string.repeat(4));
        body.extend([0; 16 + 8]);
        body.extend(empty_string);
        body.extend([0; 16 + 22 + 4 + 4 + 8 + 32 + 8 + 16]);
        body.extend(empty_string);
        body.extend([0; 16]);
        if pair {
            body.extend([0; 32]);
        }
        if version == 2 {
            body.extend(empty_string);
        }
        let baseline = layout_tail(11, 0);
        let offset = baseline.len() - 12;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(optimization_class);
        bytes.extend(body);
        bytes.extend(&baseline[offset + 4..]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        assert_eq!(
            tail.optimization_extensions.len(),
            usize::from(version == 1)
        );
        assert_eq!(tail.opaque_extensions.len(), usize::from(version == 2));
        assert_eq!(refs.contains(74), version == 1);
        assert_eq!(refs.contains(75), version == 1);
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_reads_legend_extension_and_rolls_back_unknown_item() {
    use mxd2qgz::maps::map_surround::LEGEND_CLASS_ID;

    let mut legend = 2_u16.to_le_bytes().to_vec();
    legend.extend(1_u16.to_le_bytes());
    let empty = [2, 0, 0, 0, 0, 0];
    legend.extend(empty);
    legend.extend([0; 32]);
    legend.extend(empty);
    legend.extend([0; 8]);
    for unknown_item in [false, true] {
        let mut body = legend.clone();
        body.extend(u32::from(unknown_item).to_le_bytes());
        if unknown_item {
            body.extend([0x81; 16]);
            body.extend(111_u32.to_le_bytes());
            body.push(0xab);
        }
        let baseline = layout_tail(11, 0);
        let offset = baseline.len() - 12;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(LEGEND_CLASS_ID);
        bytes.extend(&body);
        bytes.extend(&baseline[offset + 4..]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        if unknown_item {
            assert!(tail.legend_extensions.is_empty());
            assert_eq!(tail.opaque_extensions[0].body, body);
        } else {
            assert_eq!(tail.legend_extensions[0].body.version, 2);
            assert!(tail.opaque_extensions.is_empty());
        }
        assert!(!refs.contains(111));
        assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_reads_bookmark_extensions_with_unknown_child_fallback() {
    use mxd2qgz::maps::map_object::BookmarkElement10_1;
    use mxd2qgz::maps::map_surround::{AOI_BOOKMARK_CLASS_ID, FEATURE_BOOKMARK_CLASS_ID};

    let name = [4, 0, 0, 0, b'A', 0, 0, 0];
    let mut aoi = 1_u16.to_le_bytes().to_vec();
    aoi.extend([0; 16]);
    aoi.extend(name);
    let mut feature = 1_u16.to_le_bytes().to_vec();
    feature.extend(42_i32.to_le_bytes());
    feature.extend([0; 16]);
    feature.extend(name);
    let mut unknown = feature[..6].to_vec();
    unknown.extend([0x81; 16]);
    unknown.extend(113_u32.to_le_bytes());
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    for (class_id, body) in [
        (AOI_BOOKMARK_CLASS_ID, aoi),
        (FEATURE_BOOKMARK_CLASS_ID, unknown.clone()),
        (FEATURE_BOOKMARK_CLASS_ID, feature),
    ] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(body);
    }
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [aoi, feature] = tail.bookmark_extensions.as_slice() else {
        panic!("应读取两条已知书签扩展");
    };
    assert_eq!((aoi.index, feature.index), (0, 2));
    assert!(matches!(&aoi.body, BookmarkElement10_1::AoiBookmark(value) if value.name == "A"));
    assert!(
        matches!(&feature.body, BookmarkElement10_1::FeatureBookmark(value) if value.raw_int32 == 42)
    );
    assert_eq!(tail.opaque_extensions[0].body, unknown);
    assert!(!refs.contains(113));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn unkeyed_map_frame_extension_reuses_session_map() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut root = MAP_CLASS_ID.to_vec();
    root.extend(77_u32.to_le_bytes());
    let mut frame = 4_u16.to_le_bytes().to_vec();
    frame.extend(&root);
    frame.extend([0; 8]);
    frame.extend(2_u16.to_le_bytes());
    frame.extend(3_u16.to_le_bytes());
    frame.extend([0; 16 + 4 + 2 + 2]);
    frame.extend([2, 0, 0, 0, 0, 0].repeat(2));
    frame.extend([0; 4 + 16 + 32 + 2 + 16]);

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((frame.len() as u64).to_le_bytes());
    bytes.extend(MAP_FRAME_CLASS_ID);
    let body_offset = bytes.len();
    bytes.extend(&frame);
    bytes.extend(&baseline[offset + 4..]);

    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&root), &mut refs).unwrap();
    let mut reader = Reader::new(&bytes);
    let tail =
        read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |key| key == 77).unwrap();
    let [(0, parsed)] = tail.map_frame_extensions.as_slice() else {
        panic!("应读取无键地图框");
    };
    assert_eq!(parsed.prefix.map_offset, body_offset + 2);
    assert!(matches!(
        parsed.prefix.map,
        ObjectEntry10_1::BackReference { key: 77, .. }
    ));
    assert_eq!(refs.len(), 2);
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&root), &mut refs).unwrap();
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.map_frame_extensions.is_empty());
    assert_eq!(tail.opaque_extensions[0].body, frame);
    assert_eq!(refs.len(), 2);
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_preserves_envelope_with_unknown_spatial_reference() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;

    let mut envelope = 3_u16.to_le_bytes().to_vec();
    envelope.extend([0; 32 + 4]);
    envelope.extend([0x81; 16]);
    envelope.extend(114_u32.to_le_bytes());
    envelope.push(0x7f);

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((envelope.len() as u64).to_le_bytes());
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(&envelope);
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.envelope_extensions.is_empty());
    assert_eq!(tail.opaque_extensions[0].body, envelope);
    assert!(!refs.contains(114));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn unkeyed_page_extension_preserves_unknown_color_and_continues() {
    let class_id = [
        0x6f, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73,
        0x2a,
    ];
    let mut page = 1_u16.to_le_bytes().to_vec();
    page.extend(55_u32.to_le_bytes());
    page.extend([0; 4 + 2 + 4 + 16 + 32 + 4]);
    let mut unknown = page.clone();
    unknown.extend([0x81; 16]);
    unknown.extend(115_u32.to_le_bytes());
    unknown.extend([0; 32]);
    page.extend([0; 48]);
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    for body in [&unknown, &page] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(body);
    }
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [(1, page)] = tail.page_extensions.as_slice() else {
        panic!("应读取第二条页面扩展");
    };
    assert_eq!(page.paper_id, 55);
    assert_eq!(tail.opaque_extensions[0].body, unknown);
    assert!(!refs.contains(115));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_unkeyed_ruler_grid_and_guides() {
    use mxd2qgz::maps::page_layout_tail::LayoutSnapSettings10_1;

    let mut ruler = vec![1, 0];
    ruler.extend(2.5_f64.to_le_bytes());
    let mut grid = vec![1, 0, 7, 0];
    grid.extend(3.0_f64.to_le_bytes());
    grid.extend(4.0_f64.to_le_bytes());
    let mut guides = vec![1, 0, 1, 0, 0, 0];
    guides.extend(5.0_f64.to_le_bytes());
    guides.extend([0; 6]);
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    for (id, body) in [(0xac, ruler), (0xad, grid), (0xae, guides)] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend([
            id, 0x81, 0xe0, 0x31, 0x02, 0xcb, 0xd1, 0x11, 0x87, 0x6c, 0, 0, 0xf8, 0x75, 0x17, 0x20,
        ]);
        bytes.extend(body);
    }
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [
        (0, LayoutSnapSettings10_1::Ruler(ruler)),
        (1, LayoutSnapSettings10_1::Grid(grid)),
        (2, LayoutSnapSettings10_1::Guides(guides)),
    ] = tail.snap_settings_extensions.as_slice()
    else {
        panic!("应读取三条设置扩展");
    };
    assert_eq!(ruler.interval, 2.5);
    assert_eq!(grid.spacing, [3.0, 4.0]);
    assert_eq!(guides.positions, [5.0]);
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_unkeyed_snap_environment_and_rejects_bad_version_or_truncation() {
    use mxd2qgz::maps::page_layout_tail::LayoutSnapSettings10_1;

    const SNAP_ENV_CLASS_ID: [u8; 16] = [
        0xf7, 0x87, 0xfd, 0x56, 0xce, 0xdd, 0xd1, 0x11, 0x87, 0x78, 0, 0, 0xf8, 0x75, 0x17, 0x20,
    ];
    let agent = [0x11; 16];
    let extra = [0x22; 16];
    let build = |version: u16, extra_bytes: &[u8]| {
        let mut body = version.to_le_bytes().to_vec();
        body.extend(1.25_f64.to_le_bytes());
        body.extend(1_u32.to_le_bytes());
        body.extend(agent);
        body.extend(1_u32.to_le_bytes());
        body.extend(extra);
        body.extend(extra_bytes);
        let baseline = layout_tail(11, 0);
        let offset = baseline.len() - 12;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(SNAP_ENV_CLASS_ID);
        bytes.extend(&body);
        bytes.extend(&baseline[offset + 4..]);
        bytes
    };

    for version in [0_u16, 1_u16] {
        let bytes = build(version, &[]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        let [(0, LayoutSnapSettings10_1::Environment(env))] =
            tail.snap_settings_extensions.as_slice()
        else {
            panic!("应读取 GraphicSnapEnvironment 扩展");
        };
        assert_eq!(env.version, version);
        assert_eq!(env.tolerance, 1.25);
        assert_eq!(env.agent_classes, vec![agent]);
        assert_eq!(env.extra_class_ids, vec![extra]);
        assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(reader.position(), bytes.len());
    }

    // 版本 2 超出原生上限（cmp 1; jle），应报错并回滚。
    let bad_version = build(2, &[]);
    let mut reader = Reader::new(&bad_version);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);

    // 声明体尾部存在未消费字节时报错并回滚。
    let trailing = build(1, &[0xaa]);
    let mut reader = Reader::new(&trailing);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);

    // 声明体长短于实际内容时报错并回滚。
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut truncated = baseline[..offset].to_vec();
    truncated.extend(1_u32.to_le_bytes());
    truncated.extend(10_u64.to_le_bytes());
    truncated.extend(SNAP_ENV_CLASS_ID);
    truncated.extend(1_u16.to_le_bytes());
    truncated.extend(1.25_f64.to_le_bytes());
    truncated.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&truncated);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn layout_reads_unkeyed_print_and_illumination_extensions_with_rollback() {
    use mxd2qgz::maps::map_object::ILLUMINATION_PROPS_CLASS_ID;
    use mxd2qgz::maps::print_settings::{
        ARC_PRESS_PRINTER_CLASS_ID, EMF_PRINTER_CLASS_ID, PAPER_CLASS_ID, PS_PRINTER_CLASS_ID,
        PrinterBody10_1,
    };

    let wrap = |entries: &[([u8; 16], Vec<u8>)]| {
        let baseline = layout_tail(11, 0);
        let offset = baseline.len() - 12;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend((entries.len() as u32).to_le_bytes());
        for (class_id, body) in entries {
            bytes.extend((body.len() as u64).to_le_bytes());
            bytes.extend(class_id);
            bytes.extend(body);
        }
        bytes.extend(&baseline[offset + 4..]);
        bytes
    };

    // Paper v0（空 DEVNAMES 和 DEVMODE）。
    let paper_body = vec![0; 10];
    // EmfPrinter v1 / PsPrinter v0。
    let emf_body = 1_u16.to_le_bytes().to_vec();
    let ps_body = 0_u16.to_le_bytes().to_vec();
    // ArcPressPrinter v1（空 AfCore 字符串与空驱动类 BSTR，5 个 LONG，1 字节尾标记）。
    let mut arc_press_body = 1_u16.to_le_bytes().to_vec();
    arc_press_body.extend(2_u32.to_le_bytes()); // name 长度 2（含 UTF-16 终止零）
    arc_press_body.extend(0_u16.to_le_bytes());
    arc_press_body.extend(7_u16.to_le_bytes()); // short
    arc_press_body.push(1); // first_flag
    arc_press_body.extend(0_u32.to_le_bytes()); // driver_class BSTR 字节长 0
    for value in [1_i32, 2, 3, 4, 5] {
        arc_press_body.extend(value.to_le_bytes());
    }
    arc_press_body.push(0x99); // last_flag
    // IlluminationProps v0xffff（原生 cmpw $1; jg 为有符号比较，允许负值）。
    let mut illum_body = 0xffff_u16.to_le_bytes().to_vec();
    for v in [1.0_f64, 2.0, 3.0, 4.5] {
        illum_body.extend(v.to_le_bytes());
    }

    let bytes = wrap(&[
        (PAPER_CLASS_ID, paper_body.clone()),
        (EMF_PRINTER_CLASS_ID, emf_body.clone()),
        (PS_PRINTER_CLASS_ID, ps_body.clone()),
        (ARC_PRESS_PRINTER_CLASS_ID, arc_press_body.clone()),
        (ILLUMINATION_PROPS_CLASS_ID, illum_body.clone()),
    ]);
    let baseline = layout_tail(11, 0);
    let mut base_reader = Reader::new(&baseline);
    let mut base_refs = RefTable10_1::new();
    read_page_layout_tail_10_1(&mut base_reader, &mut base_refs, 11, 0, 8192, |_| false).unwrap();

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert_eq!(tail.paper_extensions.len(), 1);
    assert_eq!(tail.paper_extensions[0].index, 0);
    assert_eq!(tail.paper_extensions[0].body.version, 0);
    assert_eq!(tail.printer_extensions.len(), 3);
    assert_eq!(
        tail.printer_extensions[0].body,
        PrinterBody10_1::Emf { version: 1 }
    );
    assert_eq!(
        tail.printer_extensions[1].body,
        PrinterBody10_1::PostScript { version: 0 }
    );
    match &tail.printer_extensions[2].body {
        PrinterBody10_1::ArcPress(ap) => {
            assert_eq!(ap.version, 1);
            assert_eq!(ap.short, 7);
            assert_eq!(ap.longs, [1, 2, 3, 4, 5]);
            assert_eq!(ap.last_flag, 0x99);
            assert!(ap.driver_data.is_none());
        }
        other => panic!("应读取 ArcPressPrinter：{other:?}"),
    }
    assert_eq!(tail.illumination_extensions.len(), 1);
    assert_eq!(tail.illumination_extensions[0].body.version, 0xffff);
    assert_eq!(tail.illumination_extensions[0].body.point, [1.0, 2.0, 3.0]);
    assert_eq!(tail.illumination_extensions[0].body.value, 4.5);
    assert!(tail.opaque_extensions.is_empty());
    // 五类无键扩展不会向引用表登记额外对象键。
    assert_eq!(refs.len(), base_refs.len());
    assert_eq!(reader.position(), bytes.len());

    // 逐字节截断回滚。
    for len in 0..bytes.len() {
        let mut r = Reader::new(&bytes[..len]);
        let mut t = RefTable10_1::new();
        assert!(read_page_layout_tail_10_1(&mut r, &mut t, 11, 0, 8192, |_| false).is_err());
        assert_eq!(r.position(), 0);
        assert!(t.is_empty());
    }

    // 超界版本及尾部多余字节均报错并回滚。
    let mut bad_paper = paper_body.clone();
    bad_paper[..2].copy_from_slice(&4_u16.to_le_bytes());
    let mut bad_emf = emf_body.clone();
    bad_emf[..2].copy_from_slice(&2_u16.to_le_bytes());
    let mut bad_ps = ps_body.clone();
    bad_ps[..2].copy_from_slice(&2_u16.to_le_bytes());
    let mut bad_ap = arc_press_body.clone();
    bad_ap[..2].copy_from_slice(&3_u16.to_le_bytes());
    let mut bad_illum = illum_body.clone();
    bad_illum[..2].copy_from_slice(&2_u16.to_le_bytes());
    let mut trailing_illum = illum_body.clone();
    trailing_illum.push(0xaa);
    for (class_id, body) in [
        (PAPER_CLASS_ID, bad_paper),
        (EMF_PRINTER_CLASS_ID, bad_emf),
        (PS_PRINTER_CLASS_ID, bad_ps),
        (ARC_PRESS_PRINTER_CLASS_ID, bad_ap),
        (ILLUMINATION_PROPS_CLASS_ID, bad_illum),
        (ILLUMINATION_PROPS_CLASS_ID, trailing_illum),
    ] {
        let bad = wrap(&[(class_id, body)]);
        let mut r = Reader::new(&bad);
        let mut t = RefTable10_1::new();
        assert!(read_page_layout_tail_10_1(&mut r, &mut t, 11, 0, 8192, |_| false).is_err());
        assert_eq!(r.position(), 0);
        assert!(t.is_empty());
    }
}
