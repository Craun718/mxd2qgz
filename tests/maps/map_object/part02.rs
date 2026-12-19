//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn map_suffix_stops_at_each_unwired_new_object_slot() {
    let prefix_and_empty_list = |bytes: &mut Vec<u8>| {
        bytes.extend(0_i32.to_le_bytes()); // 图层列表计数 0
        bytes.extend((-1_i32).to_le_bytes()); // 活动索引
    };
    // (a) 基本图形层新对象（CompositeGraphicsLayer，样本 0x16fba 键 1553 同款）。
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    prefix_and_empty_list(&mut bytes);
    let slot_offset = bytes.len();
    bytes.extend(object_header(&COMPOSITE_GRAPHICS_LAYER_CLASS_ID, 1553));
    bytes.extend([0x55; 16]); // 未接入读取器的体 + 后续字段
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut table).unwrap();
    assert_eq!(
        suffix.stop,
        MapSuffixStop::BaseGraphicsLayerBody {
            offset: slot_offset,
            class_id: COMPOSITE_GRAPHICS_LAYER_CLASS_ID,
            key: 1553,
        }
    );
    assert_eq!(suffix.map_surround_count, None);
    assert_eq!(suffix.extent, None);
    assert_eq!(reader.position(), slot_offset + 20);
    assert_eq!(suffix.remaining_bytes, 16);
    assert!(!table.contains(1553));
    assert!(table.contains(SAMPLE_PCS_KEY));

    // (b) MapSurround 条目新对象：计数后首条目即停止，WKSEnvelope 不读取。
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    prefix_and_empty_list(&mut bytes);
    bytes.extend([0_u8; 16]); // 基本图形层空标记
    bytes.extend(1_i32.to_le_bytes()); // MapSurround 计数 1
    let slot_offset = bytes.len();
    bytes.extend(object_header(&[0x66; 16], 5));
    bytes.extend([0x77; 8]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(
        suffix.stop,
        MapSuffixStop::MapSurroundBody {
            index: 0,
            offset: slot_offset,
            class_id: [0x66; 16],
            key: 5,
        }
    );
    assert_eq!(suffix.map_surround_count, Some(1));
    assert_eq!(suffix.extent, None);
    assert!(!refs.contains(5));
    assert!(refs.contains(SAMPLE_PCS_KEY));

    // (c) IEnvelope 槽位新对象：WKSEnvelope 已到达，书签计数不读取。
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    prefix_and_empty_list(&mut bytes);
    bytes.extend([0_u8; 16]); // 基本图形层空标记
    bytes.extend(0_i32.to_le_bytes()); // MapSurround 计数 0
    for value in [1.5_f64, 2.5, 3.5, 4.5] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(9_i32.to_le_bytes());
    let slot_offset = bytes.len();
    bytes.extend(object_header(&[0x5a; 16], 6));
    bytes.extend([0x88; 4]);
    let mut reader = Reader::new(&bytes);
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut RefTable10_1::new()).unwrap();
    assert_eq!(
        suffix.stop,
        MapSuffixStop::EnvelopeObjectBody {
            offset: slot_offset,
            class_id: [0x5a; 16],
            key: 6,
        }
    );
    assert_eq!(suffix.extent.map(|e| e.xmax), Some(3.5));
    assert_eq!(suffix.bookmark_count, None);

    // (d) 书签条目新对象：最后阶段停止，extent 与计数均已到达。
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    prefix_and_empty_list(&mut bytes);
    bytes.extend([0_u8; 16]);
    bytes.extend(0_i32.to_le_bytes());
    for value in [1.5_f64, 2.5, 3.5, 4.5] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend([0_u8; 16]); // IEnvelope 空标记
    bytes.extend(2_i32.to_le_bytes()); // 一条完整书签后跟未支持的对象
    bytes.extend(object_header(
        &mxd2qgz::maps::map_surround::AOI_BOOKMARK_CLASS_ID,
        7,
    ));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(encoded("保留"));
    let slot_offset = bytes.len();
    bytes.extend(object_header(&[0x3c; 16], 8));
    bytes.extend(b"tail");
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(
        suffix.stop,
        MapSuffixStop::BookmarkBody {
            index: 1,
            offset: slot_offset,
            class_id: [0x3c; 16],
            key: 8,
        }
    );
    assert_eq!(suffix.extent.map(|e| e.ymin), Some(2.5));
    assert_eq!(suffix.bookmark_count, Some(2));
    assert!(refs.contains(7));
    assert!(!refs.contains(8));
    assert_eq!(suffix.remaining_bytes, 4);
}

#[test]
fn map_suffix_propagates_layer_list_flag1_stop() {
    // 样本行为镜像：图层列表首条目即标志 1 新对象（FDOGraphicsLayer 键 31），
    // 后缀在图层列表内停止，基本图形层等后续阶段均未到达。
    let class_id = fdo_graphics_layer_class_id();
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    bytes.extend(6_i32.to_le_bytes()); // 图层列表计数（样本 6）
    bytes.extend(1_u16.to_le_bytes()); // 标志 1（样本条目 1）
    bytes.extend(object_header(&class_id, 31));
    bytes.extend([0xab; 32]); // 未解释体
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut table).unwrap();

    assert_eq!(
        suffix.stop,
        MapSuffixStop::LayerListFlag1Body {
            index: 0,
            offset: bytes.len() - 32 - 22,
            class_id,
            key: 31,
        }
    );
    assert_eq!(suffix.base_graphics_layer, None);
    assert_eq!(suffix.extent, None);
    assert_eq!(suffix.remaining_bytes, 32);
    // 前缀 PCS 键与停止条目的键都已登记（成功路径提交 trial 表）。
    assert!(table.contains(SAMPLE_PCS_KEY));
    assert!(table.contains(31));
}

#[test]
fn map_suffix_rejects_negative_loop_counts_transactionally() {
    // MapSurround 计数 -1：整体失败，游标与登记表不变。
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend([0_u8; 16]);
    bytes.extend((-1_i32).to_le_bytes()); // MapSurround 计数为负
    bytes.extend([0xff; 8]);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let error = read_map_suffix_10_1(&mut reader, 1024, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(error.to_string().contains("负数"), "{error}");
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());

    // 书签计数 -1：失败回滚包括前缀 PCS 键的登记。
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend([0_u8; 16]);
    bytes.extend(0_i32.to_le_bytes());
    for value in [1.5_f64, 2.5, 3.5, 4.5] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend([0_u8; 16]);
    bytes.extend((-1_i32).to_le_bytes()); // 书签计数为负
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let error = read_map_suffix_10_1(&mut reader, 1024, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(error.to_string().contains("负数"), "{error}");
    assert_eq!(reader.position(), 0);
    assert!(!table.contains(SAMPLE_PCS_KEY), "失败不得提交登记表");
}

#[test]
fn map_suffix_truncation_is_transactional() {
    // 逐字节截断完整后缀链：任何截断都必须失败、不推进游标、不修改登记表。
    let (bytes, _) = map_body_with_full_suffix("PROJCS[\"x\"]");
    for end in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        let mut table = RefTable10_1::new();
        assert!(
            read_map_suffix_10_1(&mut reader, 1024, &mut table).is_err(),
            "end={end}"
        );
        assert_eq!(reader.position(), 0, "end={end}");
        assert!(table.is_empty(), "end={end}");
    }
    // 完整输入成功。
    let mut reader = Reader::new(&bytes);
    assert!(read_map_suffix_10_1(&mut reader, 1024, &mut RefTable10_1::new()).is_ok());
}

#[test]
fn map_suffix_prechecks_loop_counts_against_limit() {
    // MapSurround 计数 1000 × 最小条目 16 字节 > max_bytes 1024：预检拒绝。
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend([0_u8; 16]);
    bytes.extend(1000_i32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let error = read_map_suffix_10_1(&mut reader, 1024, &mut RefTable10_1::new()).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(error.to_string().contains("限额"), "{error}");
    assert_eq!(reader.position(), 0);
}

#[test]
fn ordinary_raster_entries_in_reference_map_leave_the_map_suffix_at_its_boundary() {
    use mxd2qgz::maps::map_object::MapSuffixStop;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;
    use std::io::Read;

    let mut maps = Vec::new();
    cfb::open("samples/测试底图.mxd")
        .unwrap()
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    // 使用参考工程中完整的两个 v17 对象体，保留原键并改用普通 LoadObject。
    for offset in [0x145a3, 0x4fbc] {
        assert_eq!(&maps[offset..offset + 2], &[2, 0]);
        maps[offset..offset + 2].copy_from_slice(&1_u16.to_le_bytes());
        maps.drain(offset + 2..offset + 10);
    }

    let mut reader = Reader::new(&maps);
    let mut refs = RefTable10_1::new();
    assert_eq!(reader.read_u32_le().unwrap(), 1);
    read_object_entry_10_1(&mut reader, &mut refs).unwrap();
    let suffix = read_map_suffix_10_1(&mut reader, 1 << 20, &mut refs).unwrap();
    assert_eq!(
        suffix.stop,
        MapSuffixStop::Complete,
        "{:?}",
        suffix.layer_list.stop
    );
    assert_eq!(suffix.layer_list.active_index, Some(-1));
    for entry in &suffix.layer_list.entries[4..] {
        assert_eq!(entry.flag, 1);
        assert!(
            matches!(&entry.parsed, Some(LayerBodyPrefix10_1::RasterLayer(body))
                if body.version == 17 && body.tail.is_some()),
            "{:?}",
            entry.parse_note
        );
    }
    assert!(refs.contains(259) && refs.contains(1544));
    assert_eq!(reader.position(), 0x25569 - 16);
    assert_eq!(reader.read_u32_le().unwrap(), 1);
    assert!(reader.remaining() == 0);
}

#[test]
fn ordinary_feature_entries_in_reference_map_reach_the_map_tail() {
    use mxd2qgz::layers::feature_layer::FeatureLayerStop10_1;
    use mxd2qgz::layers::feature_layer_tail::SuccessorStop10_1;
    use mxd2qgz::maps::map_object::MapSuffixStop;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;
    use std::io::Read;

    let mut maps = Vec::new();
    cfb::open("samples/测试底图.mxd")
        .unwrap()
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    let parse = |maps: &[u8]| {
        let mut reader = Reader::new(maps);
        let mut refs = RefTable10_1::new();
        assert_eq!(reader.read_u32_le().unwrap(), 1);
        read_object_entry_10_1(&mut reader, &mut refs).unwrap();
        let suffix = read_map_suffix_10_1(&mut reader, 1 << 20, &mut refs).unwrap();
        (suffix, reader.position())
    };

    let (original, original_end) = parse(&maps);
    let offsets: Vec<_> = original
        .layer_list
        .entries
        .iter()
        .filter_map(|entry| {
            let Some(LayerBodyPrefix10_1::FeatureLayer(body)) = &entry.parsed else {
                return None;
            };
            (entry.flag == 2
                && entry.body.as_ref().is_some_and(|body| body.len == 0)
                && matches!(
                    body.stop,
                    FeatureLayerStop10_1::Successor(SuccessorStop10_1::TailCompleted)
                ))
            .then_some(entry.offset)
        })
        .collect();
    assert!(!offsets.is_empty());
    for &offset in offsets.iter().rev() {
        maps[offset..offset + 2].copy_from_slice(&1_u16.to_le_bytes());
        maps.drain(offset + 2..offset + 10);
    }

    let (ordinary, end) = parse(&maps);
    assert_eq!(
        ordinary.stop,
        MapSuffixStop::Complete,
        "{:?}",
        ordinary.layer_list.stop
    );
    assert_eq!(
        ordinary.layer_list.active_index,
        original.layer_list.active_index
    );
    assert_eq!(
        ordinary.layer_list.entries.len(),
        original.layer_list.entries.len()
    );
    assert_eq!(end, original_end - offsets.len() * 8);
}

#[test]
fn map_spatial_reference_back_reference_uses_registered_class() {
    use mxd2qgz::maps::map_object::read_map_prefix_object_stream_10_1;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut first = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    first.extend(1_i32.to_le_bytes());
    first.extend(1_u16.to_le_bytes());
    first.extend(object_header(&fdo_graphics_layer_class_id(), 31));
    first.extend([0xab; 32]);
    let mut table = RefTable10_1::new();
    read_map_suffix_10_1(&mut Reader::new(&first), 1024, &mut table).unwrap();

    let mut reference = SAMPLE_VERSION.to_le_bytes().to_vec();
    reference.extend(encoded("第二数据框"));
    reference.extend(encoded(""));
    let slot_offset = reference.len();
    reference.extend(object_header(&MAP_CLASS_ID, SAMPLE_PCS_KEY));
    let mut reader = Reader::new(&reference);
    let prefix = read_map_prefix_object_stream_10_1(&mut reader, 1024, &table).unwrap();
    assert_eq!(prefix.spatial_reference_key, Some(SAMPLE_PCS_KEY));
    assert_eq!(prefix.spatial_reference_back_reference, Some(MAP_CLASS_ID));
    assert_eq!(reader.position(), reference.len());

    let mut wrong_table = RefTable10_1::new();
    read_object_entry_10_1(
        &mut Reader::new(&reference[slot_offset..]),
        &mut wrong_table,
    )
    .unwrap();
    reference[slot_offset..slot_offset + 16].copy_from_slice(&PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    let mut reader = Reader::new(&reference);
    assert!(read_map_prefix_object_stream_10_1(&mut reader, 1024, &wrong_table).is_err());
    assert_eq!(reader.position(), 0);
}

#[test]
fn map_surround_reference_validates_registered_class() {
    use mxd2qgz::maps::map_surround::LEGEND_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    for (registered, wire) in [
        (LEGEND_CLASS_ID, MAP_CLASS_ID),
        (MAP_CLASS_ID, LEGEND_CLASS_ID),
    ] {
        let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend((-1_i32).to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(1_i32.to_le_bytes());
        let slot_offset = bytes.len();
        bytes.extend(object_header(&wire, 75));
        bytes.extend([0; 40 + 16 + 4]);

        let mut table = RefTable10_1::new();
        read_object_entry_10_1(
            &mut Reader::new(&object_header(&registered, 75)),
            &mut table,
        )
        .unwrap();
        let mut reader = Reader::new(&bytes);
        let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut table).unwrap();
        if registered == LEGEND_CLASS_ID {
            assert_eq!(suffix.stop, MapSuffixStop::AfterBookmarks);
            assert_eq!(reader.position(), bytes.len());
        } else {
            assert!(matches!(
                suffix.stop,
                MapSuffixStop::MapSurroundBody { key: 75, .. }
            ));
            assert_eq!(reader.position(), slot_offset);
        }
        assert_eq!(
            suffix.map_surrounds[0].entry,
            ObjectEntry10_1::BackReference {
                class_id: wire,
                key: 75
            }
        );
    }
}

#[test]
fn map_basic_graphics_slot_reads_fdo_layer() {
    use mxd2qgz::layers::fdo_graphics_layer::FDO_GRAPHICS_LAYER_CLASS_ID;
    use std::io::Read;

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut original = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut original)
        .unwrap();
    assert_eq!(&original[0x27a..0x28a], &FDO_GRAPHICS_LAYER_CLASS_ID);
    let mut bytes = original[24..0x274].to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((-1_i32).to_le_bytes());
    let graphics_offset = bytes.len();
    bytes.extend(&original[0x27a..0x2d22]);
    bytes.extend([0; 4 + 40 + 16 + 4]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let suffix = read_map_suffix_10_1(&mut reader, 1 << 20, &mut refs).unwrap();
    assert!(
        suffix
            .base_fdo_graphics_layer
            .unwrap()
            .completion()
            .is_some()
    );
    assert_eq!(suffix.bookmark_count, Some(0));
    assert_eq!(reader.position(), bytes.len());

    let mut truncated = Reader::new(&bytes[..graphics_offset + 21]);
    let mut refs = RefTable10_1::new();
    let result = read_map_suffix_10_1(&mut truncated, 1 << 20, &mut refs).unwrap();
    assert!(matches!(
        result.stop,
        MapSuffixStop::BaseGraphicsLayerBody { key: 31, .. }
    ));
    assert!(!refs.contains(31));
    assert!(refs.contains(SAMPLE_PCS_KEY));
    assert_eq!(truncated.position(), graphics_offset + 20);

    let mut refs = RefTable10_1::new();
    mxd2qgz::storage::object_refs::read_object_entry_10_1(
        &mut Reader::new(&object_header(&FDO_GRAPHICS_LAYER_CLASS_ID, 77)),
        &mut refs,
    )
    .unwrap();
    bytes.splice(
        graphics_offset..graphics_offset + (0x2d22 - 0x27a),
        object_header(&MAP_CLASS_ID, 77),
    );
    let mut reader = Reader::new(&bytes);
    let suffix = read_map_suffix_10_1(&mut reader, 1 << 20, &mut refs).unwrap();
    assert!(matches!(
        suffix.base_graphics_layer.unwrap().entry,
        ObjectEntry10_1::BackReference { key: 77, .. }
    ));
    assert_eq!(suffix.bookmark_count, Some(0));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn basic_graphics_accepts_registered_graphics_sublayer_only() {
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    // FeatureLayer.dll 的 GraphicsSubLayer CLSID。
    let class_id = [
        0x7d, 0xd3, 0xa9, 0xd3, 0x3c, 0xec, 0xc7, 0x40, 0x87, 0xb6, 0x70, 0x57, 0xae, 0xb6, 0x05,
        0xf2,
    ];
    let key = 77;
    let mut bytes = sample_prefix_bytes("PROJCS[\"x\"]", b"");
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((-1_i32).to_le_bytes());
    let offset = bytes.len();
    bytes.extend(object_header(&MAP_CLASS_ID, key));
    bytes.extend([0; 4 + 40 + 16 + 4]);

    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&object_header(&class_id, key)), &mut refs).unwrap();
    let mut reader = Reader::new(&bytes);
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(suffix.bookmark_count, Some(0));
    assert_eq!(reader.position(), bytes.len());

    let fdo_sublayer = mxd2qgz::layers::fdo_legacy::FDO_GRAPHICS_SUBLAYER_CLASS_ID;
    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(
        &mut Reader::new(&object_header(&fdo_sublayer, key)),
        &mut refs,
    )
    .unwrap();
    let mut reader = Reader::new(&bytes);
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        suffix.stop,
        MapSuffixStop::BaseGraphicsLayerBody { key: 77, .. }
    ));
    assert_eq!(reader.position(), offset);

    bytes[offset..offset + 16].copy_from_slice(&class_id);
    let mut reader = Reader::new(&bytes);
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut RefTable10_1::new()).unwrap();
    assert!(matches!(
        suffix.stop,
        MapSuffixStop::BaseGraphicsLayerBody { key: 77, .. }
    ));
    assert!(suffix.bookmark_count.is_none());
    assert_eq!(reader.position(), offset + 20);
}
