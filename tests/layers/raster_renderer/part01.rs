//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn renderer_reference_uses_registered_class() {
    use mxd2qgz::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};

    for registered in [
        Some(RASTER_RGB_RENDERER_CLASS_ID),
        Some(RGB_COLOR_CLASS_ID),
        None,
    ] {
        let mut refs = RefTable10_1::new();
        if let Some(class_id) = registered {
            let mut previous = class_id.to_vec();
            previous.extend(71_u32.to_le_bytes());
            read_object_entry_10_1(&mut Reader::new(&previous), &mut refs).unwrap();
        } else {
            refs.register(71);
        }
        let before = refs.clone();
        let header_class = if registered.is_some() {
            RGB_COLOR_CLASS_ID
        } else {
            RASTER_RGB_RENDERER_CLASS_ID
        };
        let mut bytes = header_class.to_vec();
        bytes.extend(71_u32.to_le_bytes());
        bytes.push(0xaa);
        let mut reader = Reader::new(&bytes);
        let result = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs);
        if registered == Some(RASTER_RGB_RENDERER_CLASS_ID) {
            let slot = result.unwrap();
            assert!(slot.body.is_none());
            assert_eq!(
                slot.entry,
                ObjectEntry10_1::BackReference {
                    class_id: RASTER_RGB_RENDERER_CLASS_ID,
                    key: 71
                }
            );
            assert_eq!(reader.read_bytes(1).unwrap(), &[0xaa]);
        } else {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
            assert_eq!(reader.position(), 0);
        }
        assert_eq!(refs, before);
    }
}

#[test]
fn raster_colormap_legend_group_reference_checks_registered_class() {
    use mxd2qgz::layers::feature_layer_tail::{LEGEND_GROUP_CLASS_ID, LegendGroupSlot10_1};
    use mxd2qgz::layers::raster_renderer::RASTER_COLORMAP_RENDERER_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    for registered in [LEGEND_GROUP_CLASS_ID, RGB_COLOR_CLASS_ID] {
        let mut previous = registered.to_vec();
        previous.extend(72_u32.to_le_bytes());
        let mut refs = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&previous), &mut refs).unwrap();
        let before = refs.clone();
        let mut bytes = RASTER_COLORMAP_RENDERER_CLASS_ID.to_vec();
        bytes.extend(71_u32.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes()); // 色表版本。
        bytes.extend(1_i32.to_le_bytes()); // 一个图例组。
        bytes.extend(RASTER_COLORMAP_RENDERER_CLASS_ID);
        bytes.extend(72_u32.to_le_bytes());
        bytes.extend(0_i32.to_le_bytes()); // 无色表项。
        bytes.extend(1_i32.to_le_bytes()); // 共用体版本。
        bytes.extend([0; 16]);
        let mut reader = Reader::new(&bytes);
        let result = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs);
        if registered == LEGEND_GROUP_CLASS_ID {
            assert!(matches!(
                result.unwrap().body,
                Some(RasterRendererPrefix10_1::Colormap { legend_groups, tail: Some(_), .. })
                    if legend_groups == [LegendGroupSlot10_1::BackReference {
                        class_id: LEGEND_GROUP_CLASS_ID, key: 72,
                    }]
            ));
            assert_eq!(reader.position(), bytes.len());
        } else {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn raster_colormap_reads_native_version_thresholds() {
    use mxd2qgz::layers::raster_renderer::RASTER_COLORMAP_RENDERER_CLASS_ID;

    for (version, values) in [
        (i32::MIN, &[][..]),
        (0, &[][..]),
        (1, &[][..]),
        (2, &[10_i32][..]),
        (3, &[10, 11, 12][..]),
        (i32::MAX, &[10, 11, 12][..]),
    ] {
        let mut bytes = RASTER_COLORMAP_RENDERER_CLASS_ID.to_vec();
        bytes.extend(71_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 8]); // 空图例组及色表。
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]); // 共用体。
        bytes.extend(values.iter().flat_map(|value| value.to_le_bytes()));
        bytes.push(0xaa);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
        assert!(matches!(
            slot.body,
            Some(RasterRendererPrefix10_1::Colormap { version: actual, tail: Some(tail), .. })
                if actual == version && tail.colormap_values == values
        ));
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xaa]);
        assert!(refs.contains(71));
    }
}

#[test]
fn raster_colormap_distinguishes_legend_and_palette_counts() {
    use mxd2qgz::layers::raster_renderer::RASTER_COLORMAP_RENDERER_CLASS_ID;

    for negative in [-1_i32, i32::MIN] {
        let mut bytes = RASTER_COLORMAP_RENDERER_CLASS_ID.to_vec();
        bytes.extend(71_u32.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(negative.to_le_bytes()); // 图例组数。
        bytes.extend(0_i32.to_le_bytes()); // 色值数。
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
        assert!(slot.body.unwrap().is_complete());
        assert_eq!(reader.position(), bytes.len());

        bytes[28..32].copy_from_slice(&negative.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert_eq!(
            read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidData
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn rgb_versions_one_to_three_consume_their_own_tail_and_keep_color_keys() {
    for version in 1..=3 {
        let (mut bytes, _, _) = rgb(version);
        bytes.push(0x4f);
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut table).unwrap();
        assert!(slot.body.as_ref().unwrap().is_complete());
        let Some(RasterRendererPrefix10_1::LegacyRgb(body)) = slot.body else {
            panic!("应读到旧版 RGB");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.bands, [2, 1, 0]);
        assert_eq!(body.lookup_table, [0x73; 0x930]);
        assert_eq!(body.byte_value, 0xd1);
        assert_eq!(body.double_value, 1.5);
        assert_eq!(body.longs, [8, 123, -42]);
        assert_eq!(
            body.double_groups,
            [[1.0, 2.0, 3.0, 4.0], [5.0, 6.0, 7.0, 8.0]]
        );
        assert!(matches!(body.colors[0], ColorSlot10_1::Color { .. }));
        assert_eq!(
            body.colors[1],
            ColorSlot10_1::BackReference {
                key: 72,
                class_id: RGB_COLOR_CLASS_ID
            },
        );
        assert_eq!(body.shared.version, 1);
        assert_eq!(
            body.shared.layout,
            RasterRendererSharedLayout10_1::Legacy([15, 5, 17, 18])
        );
        assert_eq!(body.trailing_flag, (version >= 2).then_some(-1));
        assert_eq!(body.trailing_long, (version >= 3).then_some(90));
        assert!(table.contains(71) && table.contains(72));
        assert_eq!(reader.read_bytes(1).unwrap(), [0x4f]);
    }
}

#[test]
fn malformed_legacy_rgb_keeps_outer_and_color_keys_uncommitted() {
    fn assert_transactional_failure(bytes: &[u8]) {
        let mut reader = Reader::new(bytes);
        let mut table = RefTable10_1::new();
        assert!(read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut table).is_err());
        assert_eq!(reader.position(), 0);
        assert!(table.is_empty());
    }

    let (bytes, color, shared) = rgb(3);
    for cut in 0..bytes.len() {
        assert_transactional_failure(&bytes[..cut]);
    }
    let mut unknown = bytes.clone();
    unknown[color] ^= 0x80;
    assert_transactional_failure(&unknown);
    let mut invalid_version = bytes.clone();
    invalid_version[shared..shared + 4].copy_from_slice(&0_i32.to_le_bytes());
    assert_transactional_failure(&invalid_version);
    invalid_version = bytes;
    invalid_version[20..24].copy_from_slice(&0_i32.to_le_bytes());
    assert_transactional_failure(&invalid_version);
}

#[test]
fn tagged_rgb_accepts_hsv_color_without_an_object_key() {
    use mxd2qgz::objects::display_color::HSV_COLOR_CLASS_ID;

    let mut bytes = tagged_rgb_filter_prefix();
    let color_offset = bytes.len() - 4 - 24 - 16;
    let mut color = HSV_COLOR_CLASS_ID.to_vec();
    color.extend(1_u16.to_le_bytes());
    color.extend(1_u16.to_le_bytes());
    color.extend([1, 1, 2, 3, 4, 0x11, 0xee]);
    bytes.splice(color_offset..color_offset + 16, color);
    bytes.extend([0; 32]); // 两个空栅格名称。
    finish_tagged_rgb_filter(&mut bytes);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert!(slot.body.unwrap().is_complete());
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(71));
}

#[test]
fn tagged_rgb_filter_consumes_empty_rasters_and_preserves_next_record() {
    use mxd2qgz::layers::raster_renderer::{PansharpeningFilter10_1, PansharpeningSlot10_1};

    let mut bytes = tagged_rgb_filter_prefix();
    let raster_a = bytes.len();
    bytes.extend([0; 32]);
    finish_tagged_rgb_filter(&mut bytes);
    let body_end = bytes.len();
    bytes.push(0x65);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut table).unwrap();
    let Some(RasterRendererPrefix10_1::Rgb {
        tail: Some(tail), ..
    }) = slot.body
    else {
        panic!("应读完含过滤器的 RGB 对象");
    };
    assert_eq!(
        tail.pansharpening,
        Some(PansharpeningSlot10_1::Filter(Box::new(
            PansharpeningFilter10_1 {
                version: 1,
                rasters: [None, None],
                method: 3,
                weights: [0.125, 0.25, 0.5, 0.75],
            }
        ))),
    );
    assert_eq!(tail.tag19, Some(63));
    assert_eq!(reader.position(), body_end);
    assert_eq!(reader.read_bytes(1).unwrap(), [0x65]);
    assert_eq!(table.len(), 1); // 过滤器在 RasterIO 内，不带共享键。

    let mut truncated = Reader::new(&bytes[..raster_a + 31]);
    let mut truncated_table = RefTable10_1::new();
    let prefix = read_raster_renderer_slot_prefix_10_1(&mut truncated, 4096, &mut truncated_table)
        .unwrap()
        .body
        .unwrap();
    assert!(!prefix.is_complete());
    let mut nonempty = bytes.clone();
    nonempty[raster_a + 16] = 0x7e;
    let mut unsupported = Reader::new(&nonempty);
    let mut unsupported_table = RefTable10_1::new();
    let partial =
        read_raster_renderer_slot_prefix_10_1(&mut unsupported, 4096, &mut unsupported_table)
            .unwrap()
            .body
            .unwrap();
    assert!(!partial.is_complete());
    assert_eq!(unsupported.position(), truncated.position());
    assert_eq!(unsupported_table, truncated_table);
}

#[test]
fn tagged_rgb_filter_reads_raster_names_and_references_with_the_original_stream() {
    use mxd2qgz::layers::fgdb_raster_dataset_name::FGDB_RASTER_DATASET_NAME_CLASS_ID;
    use mxd2qgz::layers::raster_dataset_name::{
        ACCESS_RASTER_DATASET_NAME_CLASS_ID, RASTER_DATASET_NAME_CLASS_ID,
        RASTER_DATASET_NAME83_CLASS_ID, SDE_RASTER_DATASET_NAME_CLASS_ID,
    };
    use mxd2qgz::layers::raster_renderer::{LoadedRasterName10_1, PansharpeningSlot10_1};
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::geodata_xform::IDENTITY_XFORM_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    fn entry(bytes: &mut Vec<u8>, class_id: [u8; 16], key: u32) {
        bytes.extend(class_id);
        bytes.extend(key.to_le_bytes());
    }
    fn string(bytes: &mut Vec<u8>, text: &str) {
        let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
        bytes.extend(((units.len() * 2) as u32).to_le_bytes());
        bytes.extend(units.into_iter().flat_map(u16::to_le_bytes));
    }

    for class_id in [
        RASTER_DATASET_NAME_CLASS_ID,
        RASTER_DATASET_NAME83_CLASS_ID,
        FGDB_RASTER_DATASET_NAME_CLASS_ID,
        ACCESS_RASTER_DATASET_NAME_CLASS_ID,
        SDE_RASTER_DATASET_NAME_CLASS_ID,
    ] {
        let mut bytes = tagged_rgb_filter_prefix();
        let first_raster = bytes.len();
        entry(&mut bytes, class_id, 72);
        bytes.extend(4_i32.to_le_bytes());
        for text in ["raster", "", "", ""] {
            string(&mut bytes, text);
        }
        bytes.extend([0; 16]); // 空工作空间。
        bytes.extend([0; 8]); // 名称版本 4 的两个 int32。
        if matches!(
            class_id,
            FGDB_RASTER_DATASET_NAME_CLASS_ID
                | ACCESS_RASTER_DATASET_NAME_CLASS_ID
                | SDE_RASTER_DATASET_NAME_CLASS_ID
        ) {
            record(&mut bytes, 0xff00fa, &[]);
            record(&mut bytes, 1, &29_i32.to_le_bytes());
            record(&mut bytes, 2, &[b'a', 0, 0, 0]);
            record(&mut bytes, 3, &[b'b', 0, 0, 0]);
            record(&mut bytes, 4, &7_i32.to_le_bytes());
            record(&mut bytes, 5, &[0; 2]);
            bytes.extend(6_i32.to_le_bytes());
            bytes.extend([0xff; 4]);
            bytes.extend([0; 16]);
            if class_id == ACCESS_RASTER_DATASET_NAME_CLASS_ID {
                record(&mut bytes, 7, &1_i32.to_le_bytes());
            }
            bytes.extend([0xff; 8]); // 数据库名称自身的 RasterIO 结束对。
        } else if class_id == RASTER_DATASET_NAME83_CLASS_ID {
            record(&mut bytes, 0xff00fa, &[]);
            record(&mut bytes, 1, &31_i32.to_le_bytes());
            record(&mut bytes, 2, &[b'c', 0, 0, 0]);
            bytes.extend([0xff; 8]);
        }

        let bands = bytes.len();
        bytes.extend(2_i32.to_le_bytes());
        string(&mut bytes, "红");
        string(&mut bytes, "绿");
        entry(&mut bytes, IDENTITY_XFORM_CLASS_ID, 73);
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend([0; 16]); // IdentityXform 的空坐标参考。
        entry(&mut bytes, ENVELOPE_CLASS_ID, 74);
        bytes.extend(1_u16.to_le_bytes());
        for ordinate in [1.0_f64, 2.0, 3.0, 4.0] {
            bytes.extend(ordinate.to_le_bytes());
        }
        let reference = bytes.len();
        entry(&mut bytes, [0x7d; 16], 72); // 以登记对象的类为准。
        let second_band_count = if class_id == RASTER_DATASET_NAME83_CLASS_ID {
            -1_i32
        } else {
            1
        };
        bytes.extend(second_band_count.to_le_bytes());
        if second_band_count > 0 {
            string(&mut bytes, "全色");
        }
        let transform_reference = bytes.len();
        entry(&mut bytes, [0x7d; 16], 73);
        let envelope_reference = bytes.len();
        entry(&mut bytes, [0x7d; 16], 74);
        finish_tagged_rgb_filter(&mut bytes);
        let end = bytes.len();
        bytes.push(0x6f);

        let mut r = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let body = read_raster_renderer_slot_prefix_10_1(&mut r, 4096, &mut refs)
            .unwrap()
            .body
            .unwrap();
        let RasterRendererPrefix10_1::Rgb {
            tail: Some(tail), ..
        } = body
        else {
            panic!("应完整消费包含两个非空栅格槽的 RGB：{body:?}");
        };
        let Some(PansharpeningSlot10_1::Filter(filter)) = tail.pansharpening else {
            panic!("应读到全色锐化体");
        };
        let first = filter.rasters[0].as_ref().unwrap();
        match first.name_body.as_ref().unwrap() {
            LoadedRasterName10_1::Dataset(name) => assert_eq!(name.key, 72),
            LoadedRasterName10_1::Dataset83 { name, records } => {
                assert_eq!(name.key, 72);
                let records = records.as_ref().unwrap();
                assert_eq!((records.first_long, records.text.as_str()), (31, "c"));
            }
            LoadedRasterName10_1::FileGeodatabase { name, records } => {
                assert_eq!(name.delegated_name.key, 72);
                assert_eq!(records.tag1_value, 29);
            }
            LoadedRasterName10_1::Database(name) => {
                assert_eq!(name.delegated_name.key, 72);
                let records = name.records.as_ref().unwrap();
                assert_eq!(records.longs_1_4, [29, 7]);
                assert_eq!(records.strings_2_3_5, ["a", "b", ""]);
                assert!(records.tag6_name.is_none());
                assert_eq!(
                    records.tag7_long,
                    (class_id == ACCESS_RASTER_DATASET_NAME_CLASS_ID).then_some(1)
                );
            }
            other => panic!("预期测试构造的栅格数据集名称，读取为 {other:?}"),
        }
        assert_eq!(first.declared_band_count, 2);
        assert_eq!(first.band_names, ["红", "绿"]);
        assert!(first.transform.body.is_some());
        assert_eq!(
            first.extent.body.as_ref().unwrap().coords,
            [1.0, 2.0, 3.0, 4.0]
        );
        let second = filter.rasters[1].as_ref().unwrap();
        assert_eq!(
            second.name_entry,
            ObjectEntry10_1::BackReference { class_id, key: 72 }
        );
        assert!(second.name_body.is_none());
        assert_eq!(second.declared_band_count, second_band_count);
        if second_band_count > 0 {
            assert_eq!(second.band_names, ["全色"]);
        } else {
            assert!(second.band_names.is_empty());
        }
        assert!(matches!(
            second.transform.entry,
            ObjectEntry10_1::BackReference {
                class_id: IDENTITY_XFORM_CLASS_ID,
                key: 73
            }
        ));
        assert!(matches!(
            second.extent.entry,
            ObjectEntry10_1::BackReference {
                class_id: ENVELOPE_CLASS_ID,
                key: 74
            }
        ));
        assert_eq!(tail.tag19, Some(63));
        assert_eq!(refs.len(), 4);
        assert_eq!(r.position(), end);

        let assert_uncommitted = |input: &[u8]| {
            let mut r = Reader::new(input);
            let mut refs = RefTable10_1::new();
            let body = read_raster_renderer_slot_prefix_10_1(&mut r, 4096, &mut refs)
                .unwrap()
                .body
                .unwrap();
            assert!(!body.is_complete());
            assert!(r.position() < first_raster);
            assert!(refs.contains(71) && refs.len() == 1);
        };
        let mut wrong_class = bytes.clone();
        wrong_class[reference..reference + 16].copy_from_slice(&class_id);
        wrong_class[reference + 16..reference + 20].copy_from_slice(&73_u32.to_le_bytes());
        assert_uncommitted(&wrong_class);
        let mut wrong_envelope = bytes.clone();
        wrong_envelope[envelope_reference..envelope_reference + 16]
            .copy_from_slice(&ENVELOPE_CLASS_ID);
        wrong_envelope[envelope_reference + 16..envelope_reference + 20]
            .copy_from_slice(&73_u32.to_le_bytes());
        assert_uncommitted(&wrong_envelope);
        let mut wrong_transform = bytes.clone();
        wrong_transform[transform_reference + 16..transform_reference + 20]
            .copy_from_slice(&74_u32.to_le_bytes());
        assert_uncommitted(&wrong_transform);
        for cut in first_raster..end {
            assert_uncommitted(&bytes[..cut]);
        }
        bytes[bands..bands + 4].copy_from_slice(&i32::MAX.to_le_bytes());
        assert_uncommitted(&bytes);
    }
}

#[test]
fn tagged_rgb_filter_reads_wms_and_wmts_connection_names() {
    use mxd2qgz::layers::raster_renderer::{LoadedRasterName10_1, PansharpeningSlot10_1};
    use mxd2qgz::layers::wcs_name::{WMS_CONNECTION_NAME_CLASS_ID, WMTS_CONNECTION_NAME_CLASS_ID};
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for (class_id, version) in [
        (WMS_CONNECTION_NAME_CLASS_ID, 1_u16),
        (WMTS_CONNECTION_NAME_CLASS_ID, 3_u16),
    ] {
        let mut bytes = tagged_rgb_filter_prefix();
        bytes.extend(class_id);
        bytes.extend(72_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(73_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        if version >= 2 {
            bytes.extend(PROPERTY_SET_CLASS_ID);
            bytes.extend(73_u32.to_le_bytes());
        }
        bytes.extend(0_i32.to_le_bytes()); // 不含额外波段名。
        bytes.extend([0; 16]); // 空 IGeodataXform。
        bytes.extend([0; 16]); // 空 IEnvelope。
        bytes.extend([0; 16]); // 第二个 LoadRaster 为空。
        finish_tagged_rgb_filter(&mut bytes);
        let end = bytes.len();
        bytes.push(0x6f);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let body = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
            .unwrap()
            .body
            .unwrap();
        let RasterRendererPrefix10_1::Rgb {
            tail: Some(tail), ..
        } = body
        else {
            panic!("应完整读取 RGB tag 18：{body:?}");
        };
        let Some(PansharpeningSlot10_1::Filter(filter)) = tail.pansharpening else {
            panic!("应读取全色锐化过滤器");
        };
        let raster = filter.rasters[0].as_ref().unwrap();
        let Some(LoadedRasterName10_1::OgcConnection(name)) = raster.name_body.as_ref() else {
            panic!("应读取 OGC 连接名称");
        };
        assert_eq!(name.class_id, class_id);
        assert_eq!(name.version, version as i16);
        assert_eq!(name.properties.body.as_ref().unwrap().count, 0);
        assert_eq!(
            name.extra_properties
                .as_ref()
                .map(|slot| slot.entry.clone()),
            (version >= 2).then_some(ObjectEntry10_1::BackReference {
                class_id: PROPERTY_SET_CLASS_ID,
                key: 73,
            }),
        );
        assert_eq!(raster.declared_band_count, 0);
        assert!(raster.band_names.is_empty());
        assert_eq!(tail.tag19, Some(63));
        assert_eq!(refs.len(), 3);
        assert!(refs.contains(71) && refs.contains(72) && refs.contains(73));
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn tagged_rgb_filter_reuses_cache_and_netcdf_name_children_across_slots() {
    use mxd2qgz::layers::raster_dataset_name::{
        CACHE_RASTER_DATASET_NAME_CLASS_ID, NETCDF_RASTER_DATASET_NAME_CLASS_ID,
        RasterDatasetWorkspaceSlot10_1,
    };
    use mxd2qgz::layers::raster_renderer::{LoadedRasterName10_1, PansharpeningSlot10_1};
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let empty_string = [2, 0, 0, 0, 0, 0];
    let mut bytes = tagged_rgb_filter_prefix();
    let first_name_offset = bytes.len();
    bytes.extend(CACHE_RASTER_DATASET_NAME_CLASS_ID);
    bytes.extend(72_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(empty_string.repeat(2));
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(73_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(empty_string.repeat(3));
    bytes.extend([0; 21]);
    bytes.extend([0; 16]); // 缓存名称的空瓦片读取器。
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(74_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for ordinate in [1.0_f64, 2.0, 3.0, 4.0] {
        bytes.extend(ordinate.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend([0; 16]); // 空栅格变换。
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(74_u32.to_le_bytes());

    let second_name_offset = bytes.len();
    bytes.extend(NETCDF_RASTER_DATASET_NAME_CLASS_ID);
    bytes.extend(75_u32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(empty_string.repeat(8));
    bytes.extend([0; 32]); // 空名称和值数组。
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(73_u32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(74_u32.to_le_bytes());
    finish_tagged_rgb_filter(&mut bytes);
    let end = bytes.len();
    bytes.push(0x6f);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let renderer = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
        .unwrap()
        .body
        .unwrap();
    let RasterRendererPrefix10_1::Rgb {
        tail: Some(tail), ..
    } = renderer
    else {
        panic!("应完整读取 RGB 尾段");
    };
    let Some(PansharpeningSlot10_1::Filter(filter)) = tail.pansharpening else {
        panic!("应读取全色锐化过滤器");
    };
    let cache = filter.rasters[0].as_ref().unwrap();
    let netcdf = filter.rasters[1].as_ref().unwrap();
    assert!(matches!(
        cache.name_body.as_ref(),
        Some(LoadedRasterName10_1::Cache(name)) if name.envelope.body.is_some()
    ));
    assert!(matches!(
        netcdf.name_body.as_ref(),
        Some(LoadedRasterName10_1::NetCdf(name))
            if matches!(name.workspace, RasterDatasetWorkspaceSlot10_1::BackReference { key: 73, .. })
    ));
    for raster in [cache, netcdf] {
        assert_eq!(
            raster.extent.entry,
            ObjectEntry10_1::BackReference {
                class_id: ENVELOPE_CLASS_ID,
                key: 74,
            }
        );
    }
    assert_eq!(tail.tag19, Some(63));
    assert_eq!(reader.position(), end);
    assert_eq!(refs.len(), 5);

    let mut unknown = bytes.clone();
    unknown[second_name_offset] ^= 0xff;
    for invalid in [&bytes[..second_name_offset + 27], &unknown[..]] {
        let mut reader = Reader::new(invalid);
        let mut refs = RefTable10_1::new();
        let renderer = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
            .unwrap()
            .body
            .unwrap();
        assert!(!renderer.is_complete());
        assert!(reader.position() < first_name_offset);
        assert!(refs.contains(71) && refs.len() == 1);
    }
}

#[test]
fn simple_raster_renderer_uses_signed_short_field_gate() {
    use mxd2qgz::layers::raster_renderer::SIMPLE_RASTER_RENDERER_CLASS_ID;

    for version in [i32::MIN, -1, 0, 1, 2, 3, i32::MAX] {
        let mut bytes = SIMPLE_RASTER_RENDERER_CLASS_ID.to_vec();
        bytes.extend(76_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        if version >= 2 {
            bytes.extend(0x8123_u16.to_le_bytes());
        }
        bytes.extend(1_i32.to_le_bytes()); // 共用体版本。
        for value in [2_i32, 3, 4, 5] {
            bytes.extend(value.to_le_bytes());
        }
        let mut reader = Reader::new(&bytes[..bytes.len() - 1]);
        let mut table = RefTable10_1::new();
        assert!(read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut table).is_err());
        assert_eq!(reader.position(), 0);
        assert!(table.is_empty());

        bytes.push(0x7e);
        let mut reader = Reader::new(&bytes);
        let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut table).unwrap();
        assert!(slot.body.as_ref().unwrap().is_complete());
        let Some(RasterRendererPrefix10_1::Simple {
            version: actual,
            short,
            shared,
        }) = slot.body
        else {
            panic!("应读到 SimpleRasterRenderer");
        };
        assert_eq!(actual, version);
        assert_eq!(short, (version >= 2).then_some(0x8123));
        assert_eq!(
            shared.layout,
            RasterRendererSharedLayout10_1::Legacy([2, 3, 4, 5])
        );
        assert_eq!(reader.read_bytes(1).unwrap(), [0x7e]);
        assert!(table.contains(76));
    }
}

#[test]
fn discrete_renderer_preserves_unsigned_colors_and_the_ramp_key() {
    use mxd2qgz::layers::raster_renderer::DISCRETE_COLOR_RENDERER_CLASS_ID;
    use mxd2qgz::objects::color_ramp::{ColorRampSlot10_1, RANDOM_COLOR_RAMP_CLASS_ID};

    let mut bytes = DISCRETE_COLOR_RENDERER_CLASS_ID.to_vec();
    bytes.extend(71_u32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    let count_offset = bytes.len();
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(0x80a1_23b4_u32.to_le_bytes());
    bytes.extend(0xffff_ffff_u32.to_le_bytes());
    bytes.extend(4_u32.to_le_bytes()); // AfCore String：4 字节含终止零。
    bytes.extend(('色' as u16).to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    let ramp_offset = bytes.len();
    bytes.extend(RANDOM_COLOR_RAMP_CLASS_ID);
    bytes.extend(72_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes()); // 自由函数 BSTR 布局中的空名称。
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(18_i32.to_le_bytes());
    bytes.extend([0; 12]);
    bytes.extend(1_i32.to_le_bytes()); // 共用体版本。
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.push(0x76);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(slot.body.as_ref().unwrap().is_complete());
    let Some(RasterRendererPrefix10_1::Discrete(body)) = slot.body else {
        panic!("应读到离散色渲染器");
    };
    assert_eq!(body.colors, [0x80a1_23b4, 0xffff_ffff]);
    assert_eq!(body.text, "色");
    assert!(
        matches!(body.ramp, ColorRampSlot10_1::Random(ramp) if ramp.key == 72 && ramp.seed_int32 == 18)
    );
    assert_eq!(body.shared.version, 1);
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), [0x76]);
    assert!(refs.contains(71) && refs.contains(72));

    for version in [0_i32, -1, i32::MIN] {
        bytes[20..24].copy_from_slice(&version.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut refs).unwrap();
        assert!(matches!(
            slot.body,
            Some(RasterRendererPrefix10_1::Discrete(body))
                if body.version == version && body.colors.len() == 2 && body.shared.version == 1
        ));
        assert_eq!(reader.position(), end);
        assert!(refs.contains(71) && refs.contains(72));
    }

    let assert_failure = |input: &[u8], budget| {
        let mut reader = Reader::new(input);
        let mut refs = RefTable10_1::new();
        assert!(read_raster_renderer_slot_prefix_10_1(&mut reader, budget, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    };
    for cut in 0..end {
        assert_failure(&bytes[..cut], 1024);
    }
    let mut newer = bytes.clone();
    newer[20..24].copy_from_slice(&2_i32.to_le_bytes());
    assert_failure(&newer, 1024);
    assert_failure(&bytes, 7);
    let mut unknown = bytes.clone();
    unknown[ramp_offset] ^= 1;
    assert_failure(&unknown, 1024);
    for count in [-1_i32, i32::MAX] {
        bytes[count_offset..count_offset + 4].copy_from_slice(&count.to_le_bytes());
        assert_failure(&bytes, 1024);
    }
}
