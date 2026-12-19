use super::*;

#[test]
fn gp_range_domain_preserves_object_endpoint_accepted_by_native_load() {
    use crate::stream::variant_stream::VariantValue10_8;

    for back_reference in [false, true] {
        // 10.1 原生 Load 接受空 PropertySet，第二端点可为标量或同键回引。
        let mut bytes = GP_RANGE_DOMAIN_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(3_u32.to_le_bytes());
        bytes.extend(13_u16.to_le_bytes());
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        let second = if back_reference {
            bytes.extend(13_u16.to_le_bytes());
            bytes.extend(PROPERTY_SET_CLASS_ID);
            bytes.extend(1_u32.to_le_bytes());
            VariantValue10_1::BackReference {
                value_type: 13,
                class_id: PROPERTY_SET_CLASS_ID,
                key: 1,
            }
        } else {
            bytes.extend(5_u16.to_le_bytes());
            bytes.extend(11.5_f64.to_le_bytes());
            VariantValue10_1::Scalar(VariantValue10_8::Raw8(11.5_f64.to_le_bytes()))
        };
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_topo_domain_slot_10_1(&mut reader, 4096, &mut refs, 0).unwrap();
        let Some(GpTopoDomain10_1::Range { bounds, .. }) = slot.body.as_deref() else {
            panic!("应读取范围域");
        };
        assert!(matches!(
            &bounds[0], VariantValue10_1::Object { value_type: 13, body, .. }
                if matches!(body.as_ref(), PropertyValueObjectStream10_1::Object { key: 1, body, .. } if body.count == 0)
        ));
        assert_eq!(bounds[1], second);
        assert_eq!(refs.registered_class(1), Some(PROPERTY_SET_CLASS_ID));
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}

#[test]
fn gp_range_domain_preserves_uid_and_point_endpoints_and_references() {
    use crate::layers::feature_layer_tail::UID_CLASS_ID;

    let mut uid = 1_u16.to_le_bytes().to_vec();
    uid.extend([0; 21]);
    // Geometry.dll 10.1 原生保存的默认 Point 对象体。
    let mut point = 2_u16.to_le_bytes().to_vec();
    point.extend(20_u32.to_le_bytes());
    point.extend(1_u32.to_le_bytes());
    for _ in 0..2 {
        point.extend(0xffef_ffff_ffff_ffff_u64.to_le_bytes());
    }
    point.extend([0; 16]);

    for (class, endpoint, version) in [
        (UID_CLASS_ID, uid.as_slice(), 1_i16),
        (POINT_CLASS_ID, point.as_slice(), 1),
        (POINT_CLASS_ID, point.as_slice(), 0),
        (POINT_CLASS_ID, point.as_slice(), i16::MIN),
    ] {
        let mut bytes = GP_RANGE_DOMAIN_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend(3_u32.to_le_bytes());
        bytes.extend(13_u16.to_le_bytes());
        bytes.extend(class);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(endpoint);
        bytes.extend(13_u16.to_le_bytes());
        bytes.extend(class);
        bytes.extend(1_u32.to_le_bytes());
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_topo_domain_slot_10_1(&mut reader, 4096, &mut refs, 0).unwrap();
        let Some(GpTopoDomain10_1::Range {
            bounds,
            version: parsed_version,
            ..
        }) = slot.body.as_deref()
        else {
            panic!("应读取范围域");
        };
        assert_eq!(*parsed_version, version);
        let VariantValue10_1::Object {
            value_type: 13,
            body,
            ..
        } = &bounds[0]
        else {
            panic!("应读取对象端点");
        };
        match (class, body.as_ref()) {
            (UID_CLASS_ID, PropertyValueObjectStream10_1::Uid(uid)) => assert_eq!(uid.key, 1),
            (POINT_CLASS_ID, PropertyValueObjectStream10_1::Geometry(point)) => {
                assert_eq!(point.key, 1);
                assert!(matches!(point.body(), GeometryBody10_1::Point(_)));
            }
            _ => panic!("端点对象类不匹配"),
        }
        assert_eq!(
            bounds[1],
            VariantValue10_1::BackReference {
                value_type: 13,
                class_id: class,
                key: 1,
            }
        );
        assert_eq!(refs.registered_class(1), Some(class));
        assert_eq!(reader.read_bytes(1).unwrap(), [0xa5]);

        bytes[20..22].copy_from_slice(&2_i16.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let error = read_gp_topo_domain_slot_10_1(&mut reader, 4096, &mut refs, 0).unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(!refs.contains(1));
    }
}

#[test]
fn gp_range_domain_reads_keyed_toolbox_record() {
    use crate::stream::variant_stream::VariantValue10_8;

    // Desktop 10.8 Spatial Statistics Tools.tbx，/Tool27:0x3ae1。
    // 只取范围域对象和后继 short，布局以 10.1 的 Load 为依据。
    let mut bytes = GP_RANGE_DOMAIN_CLASS_ID.to_vec();
    bytes.extend([
        0x92, 0x00, 0x00, 0x00, 0x01, 0x00, 0x03, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x05, 0x00, 0xf8, 0xff, 0x33, 0x26, 0xf5, 0x6b, 0x0c, 0x43,
        0xff, 0xff,
    ]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();

    let domain = read_gp_topo_domain_slot_10_1(&mut reader, 4096, &mut refs, 0).unwrap();

    assert_eq!(refs.registered_class(146), Some(GP_RANGE_DOMAIN_CLASS_ID));
    assert_eq!(
        domain.body.as_deref(),
        Some(&GpTopoDomain10_1::Range {
            version: 1,
            flags: 3,
            bounds: [
                VariantValue10_1::Scalar(VariantValue10_8::Raw8(0_f64.to_le_bytes())),
                VariantValue10_1::Scalar(VariantValue10_8::Raw8(
                    999_999_999_999_999_f64.to_le_bytes()
                )),
            ],
        })
    );
    assert_eq!(reader.position(), 46);
    assert_eq!(reader.read_u16_le().unwrap(), u16::MAX);
}

#[test]
fn gp_raster_data_layer_reads_feature_drawing_with_label_classes() {
    for (version, placement_class) in [
        (0_i16, POINT_PLACEMENT_CLASS_ID),
        (1, POINT_PLACEMENT_CLASS_ID),
        (2, POINT_PLACEMENT_CLASS_ID),
        (3, POINT_PLACEMENT_CLASS_ID),
        (4, POINT_PLACEMENT_CLASS_ID),
        (4, LINE_PLACEMENT_CLASS_ID),
        (5, POLYGON_PLACEMENT_CLASS_ID),
    ] {
        let mut bytes = GP_RASTER_DATA_LAYER_CLASS_ID.to_vec();
        bytes.extend(10_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 7, 0]);
        bytes.extend([0; 16]);
        let empty_string = [2, 0, 0, 0, 0, 0];
        bytes.extend(empty_string);
        bytes.extend(FEATURE_LAYER_DRAWING_CLASS_ID);
        bytes.extend(11_u32.to_le_bytes());
        let version_offset = bytes.len();
        bytes.extend(version.to_le_bytes());
        bytes.extend(crate::layers::feature_layer_tail::SIMPLE_RENDERER_CLASS_ID);
        bytes.extend(16_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend([0; 48]);
        bytes.extend(0_u16.to_le_bytes());
        bytes.extend(empty_string);
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend(empty_string);
        if version >= 2 {
            bytes.extend(7_u16.to_le_bytes());
        }
        if version >= 3 {
            bytes.extend([1, 0, 2, 0, 3, 0]);
        }
        if version >= 4 {
            for (class, key) in [(LABELING_CLASS_ID, 12_u32), (LABEL_CLASSES_CLASS_ID, 13)] {
                bytes.extend(class);
                bytes.extend(key.to_le_bytes());
                bytes.extend(1_i16.to_le_bytes());
            }
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend(LABEL_CLASS_CLASS_ID);
            bytes.extend(14_u32.to_le_bytes());
            bytes.extend(3_i16.to_le_bytes());
            bytes.extend(placement_class);
            bytes.extend(15_u32.to_le_bytes());
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend((-7_i32).to_le_bytes());
            bytes.extend(empty_string);
            bytes.extend([0; 16]);
            bytes.extend(2.5_f64.to_le_bytes());
            bytes.extend(5.0_f64.to_le_bytes());
            bytes.extend(9_u16.to_le_bytes());
            bytes.extend(30_i32.to_le_bytes());
            bytes.extend(empty_string);
            bytes.extend(LABEL_CLASS_CLASS_ID);
            bytes.extend(14_u32.to_le_bytes());
        }
        if version >= 5 {
            bytes.extend(123_i32.to_le_bytes());
        }
        let parse = |reader: &mut Reader<'_>| {
            read_gp_coded_value_slot(reader, 1024, &mut RefTable10_1::new(), 0)
        };
        for cut in 0..bytes.len() {
            assert!(
                parse(&mut Reader::new(&bytes[..cut])).is_err(),
                "截断于 {cut}"
            );
        }
        let mut invalid = bytes.clone();
        invalid[version_offset..version_offset + 2].copy_from_slice(&6_i16.to_le_bytes());
        assert_eq!(
            parse(&mut Reader::new(&invalid)).unwrap_err().kind(),
            ErrorKind::InvalidData
        );
        let end = bytes.len();
        bytes.push(0x5a);
        let mut reader = Reader::new(&bytes);
        let GpCodedValue10_1::RasterDataLayer { drawing, .. } =
            parse(&mut reader).unwrap().body.unwrap().value
        else {
            panic!("应读取 GPRasterDataLayer");
        };
        let LayerDrawingDescription10_1::Feature(drawing) = *drawing.body.unwrap() else {
            panic!("应读取矢量绘制描述");
        };
        assert_eq!(reader.position(), end);
        assert!(matches!(
            drawing.renderer,
            crate::layers::feature_layer::RendererSlot10_1::SimpleRenderer(_)
        ));
        assert_eq!(drawing.version, version);
        assert_eq!(drawing.raw_short, (version >= 2).then_some(7));
        assert_eq!(drawing.raw_shorts, (version >= 3).then_some([1, 2, 3]));
        assert_eq!(drawing.raw_long, (version >= 5).then_some(123));
        if let Some(labeling) = drawing.labeling {
            let classes = labeling.body.unwrap().classes.body.unwrap().classes;
            let class = classes[0].body.as_ref().unwrap();
            assert_eq!(class.placement.body.as_ref().unwrap().raw_long, -7);
            assert_eq!(class.raw_doubles, [2.5, 5.0]);
            assert_eq!(class.raw_short, Some(9));
            assert_eq!(class.tail, Some((30, String::new())));
            assert!(matches!(
                classes[1].entry,
                ObjectEntry10_1::BackReference { key: 14, .. }
            ));
        } else {
            assert!(version < 4);
        }
    }
}

#[test]
fn gp_raster_data_layer_reads_versioned_drawing_tail() {
    for version in [-1_i16, 0, 1, 2] {
        let mut bytes = GP_RASTER_DATA_LAYER_CLASS_ID.to_vec();
        bytes.extend(10_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 7, 0]);
        bytes.extend([0; 16]);
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend(RASTER_LAYER_DRAWING_DESCRIPTION_CLASS_ID);
        bytes.extend(11_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 16]);
        if version == 2 {
            bytes.extend([1, 0, 2, 0, 3, 0]);
        }
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0x5a);
        let mut reader = Reader::new(&bytes);
        let slot =
            read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
        let GpCodedValue10_1::RasterDataLayer { drawing, .. } = slot.body.unwrap().value else {
            panic!("应读取 GPRasterDataLayer");
        };
        let LayerDrawingDescription10_1::Raster(drawing) = *drawing.body.unwrap() else {
            panic!("应读取栅格绘制描述");
        };
        assert_eq!(drawing.version, version);
        assert_eq!(drawing.renderer.entry, ObjectEntry10_1::Null);
        assert_eq!(drawing.raw_shorts, (version == 2).then_some([1, 2, 3]));
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn raster_builder_reuses_mosaic_raster_type_body() {
    let mut bytes = GP_RASTER_BUILDER_CLASS_ID.to_vec();
    bytes.extend(10_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 7, 0]);
    bytes.extend([
        0x57, 0x29, 0xee, 0xc7, 0x30, 0xe2, 0xe0, 0x4b, 0xae, 0x55, 0xa4, 0x59, 0xb9, 0x64, 0x7e,
        0x21,
    ]);
    bytes.extend(11_u32.to_le_bytes());
    bytes.extend([0; 18 + 16]);
    bytes.extend(2_u16.to_le_bytes());
    for cut in 0..bytes.len() {
        assert!(
            read_gp_coded_value_slot(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0x5a);
    let mut reader = Reader::new(&bytes);
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
    let GpCodedValue10_1::RasterBuilder(raster_type) = slot.body.unwrap().value else {
        panic!("应读取 GPRasterBuilder");
    };
    assert_eq!(raster_type.body.unwrap().mosaic_version, Some(2));
    assert_eq!(reader.position(), end);
    bytes[20] = 2;
    assert!(
        read_gp_coded_value_slot(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new(), 0,)
            .is_err()
    );
}

#[test]
fn raster_formulated_reads_legacy_and_compact_variant_tails() {
    for version in 0_u16..=2 {
        let mut bytes = GP_RASTER_FORMULATED_CLASS_ID.to_vec();
        bytes.extend(10_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 7, 0]);
        bytes.extend(8_u32.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 32]);
        bytes.extend(9_u32.to_le_bytes());
        if version < 2 {
            bytes.extend([0xff; 24]);
        } else {
            bytes.extend([0; 2]);
        }
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0x5a);
        let mut reader = Reader::new(&bytes);
        let slot =
            read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
        let GpCodedValue10_1::RasterFormulated(raster) = slot.body.unwrap().value else {
            panic!("应读取 GPRasterFormulated");
        };
        assert_eq!(
            (raster.raster_version, raster.raster_long, raster.raw_long),
            (1, 8, 9)
        );
        assert_eq!(raster.envelope, BookmarkEnvelopeEntry10_1::Null);
        assert_eq!(raster.spatial_reference, SpatialReferenceEntry10_1::Null);
        match raster.value {
            GpRasterFormulatedValue10_1::Legacy(value) => {
                assert!(version < 2);
                assert_eq!(value, [0xff; 24]);
            }
            GpRasterFormulatedValue10_1::Variant(_) => assert_eq!(version, 2),
        }
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn gp_raster_data_reads_name_reference_and_trailing_text() {
    let mut name_header = RASTER_DATASET_NAME_CLASS_ID.to_vec();
    name_header.extend(11_u32.to_le_bytes());
    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&name_header), &mut refs).unwrap();
    for version in [0, 1] {
        let mut bytes = GP_RASTER_DATA_CLASS_ID.to_vec();
        bytes.extend(10_u32.to_le_bytes());
        bytes.extend([version, 0, 1, 0, 7, 0]);
        bytes.extend(&name_header);
        bytes.extend([4, 0, 0, 0, b'x', 0, 0, 0]);
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut refs.clone(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0x5a);
        let mut reader = Reader::new(&bytes);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs.clone(), 0).unwrap();
        assert_eq!(
            slot.body.unwrap().value,
            GpCodedValue10_1::RasterData {
                name: Box::new(BookmarkNameEntry10_1::BackReference {
                    class_id: RASTER_DATASET_NAME_CLASS_ID,
                    key: 11,
                }),
                text: "x".into(),
            },
        );
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn gp_field_mapping_reads_rows_and_rejects_wrong_registered_class() {
    let mut bytes = GP_FIELD_MAPPING_CLASS_ID.to_vec();
    bytes.extend(10_u32.to_le_bytes());
    bytes.extend([2, 0, 1, 0, 0, 0]);
    bytes.extend(2_i32.to_le_bytes());
    let mut map_header = GP_FIELD_MAP_CLASS_ID.to_vec();
    map_header.extend(11_u32.to_le_bytes());
    bytes.extend(&map_header);
    bytes.extend([2, 0, 7, 0, 0, 0]);
    bytes.extend([2, 0, 0, 0, 0, 0]);
    bytes.extend([0; 16]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    let mut text_file_header = DE_TEXT_FILE_CLASS_ID.to_vec();
    text_file_header.extend(12_u32.to_le_bytes());
    bytes.extend(&text_file_header);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 6]);
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend([0; 10]);
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(&map_header);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(&text_file_header);
    let tail_start = bytes.len();
    bytes.extend(&text_file_header);

    for cut in 0..bytes.len() {
        assert!(
            read_gp_coded_value_slot(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0x5a);
    let mut reader = Reader::new(&bytes);
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
    let GpCodedValue10_1::FieldMapping {
        maps, tables, tail, ..
    } = slot.body.unwrap().value
    else {
        panic!("应读取 GPFieldMapping");
    };
    let map = maps[0].body.as_deref().unwrap();
    assert_eq!((map.version, map.raw_long, map.raw_count), (2, 7, 1));
    assert_eq!(map.rows[0].raw_longs, [3, 5]);
    assert!(matches!(
        maps[1].entry,
        ObjectEntry10_1::BackReference { key: 11, .. }
    ));
    assert!(maps[1].body.is_none());
    assert!(matches!(
        map.rows[0].table.body.as_deref(),
        Some(DeChild10_1::TextFile { version: 1, .. })
    ));
    for reference in [&tables[0], tail.as_ref().unwrap()] {
        assert_eq!(
            reference.entry,
            ObjectEntry10_1::BackReference {
                class_id: DE_TEXT_FILE_CLASS_ID,
                key: 12,
            }
        );
        assert!(reference.body.is_none());
    }
    assert_eq!(reader.position(), end);

    bytes.splice(tail_start..end, map_header);
    let error =
        read_gp_coded_value_slot(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new(), 0)
            .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
}

#[test]
fn replica_value_reads_description_and_version_two_tail() {
    for version in 0_u16..=2 {
        let mut header = GP_REPLICA_CLASS_ID.to_vec();
        header.extend(10_u32.to_le_bytes());
        let mut bytes = header.clone();
        bytes.extend(version.to_le_bytes());
        bytes.extend(9_u32.to_le_bytes());
        bytes.extend([0; 16 + 2 + 4]);
        bytes.extend(GP_REPLICA_DESCRIPTION_CLASS_ID);
        bytes.extend(11_u32.to_le_bytes());
        bytes.extend([0; 2 + 10 + 16 + 16 + 2]);
        for value in 1_u32..=6 {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(42_u16.to_le_bytes());
        if version == 2 {
            bytes.extend([0; 6]);
            bytes.extend([1, 0, 2, 0, 3, 0]);
        }
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.extend(header);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        let GpCodedValue10_1::Replica(replica) = slot.body.unwrap().value else {
            panic!("应读取 GPReplica");
        };
        assert_eq!(replica.initial_long, 9);
        assert!(matches!(
            replica.description.body.as_deref().map(|body| &body.value),
            Some(GpCodedValue10_1::ReplicaDescription { .. })
        ));
        assert_eq!(replica.trailing_longs, [1, 2, 3, 4, 5, 6]);
        assert_eq!(replica.trailing_short, 42);
        assert_eq!(
            replica.v2.map(|tail| tail.raw_shorts),
            (version == 2).then_some([1, 2, 3])
        );
        assert_eq!(reader.position(), end);
        let reference = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            reference.entry,
            ObjectEntry10_1::BackReference { key: 10, .. }
        ));
        assert!(reference.body.is_none());
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn replica_description_reads_dataset_collection_and_child_reference() {
    let mut bytes = GP_REPLICA_DESCRIPTION_CLASS_ID.to_vec();
    bytes.extend(10_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 10 + 16]);
    bytes.extend(GP_REPLICA_DATASETS_CLASS_ID);
    bytes.extend(11_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(GP_REPLICA_DATASET_CLASS_ID);
    bytes.extend(12_u32.to_le_bytes());
    bytes.extend([0; 2 + 4 + 8 + 4 + 4 + 16]);
    bytes.extend(GP_REPLICA_DATASET_CLASS_ID);
    bytes.extend(12_u32.to_le_bytes());
    bytes.extend(42_u16.to_le_bytes());

    for cut in 0..bytes.len() {
        assert!(
            read_gp_coded_value_slot(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0x5a);
    let mut reader = Reader::new(&bytes);
    let result = read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
    let GpCodedValue10_1::ReplicaDescription {
        geometry,
        datasets,
        raw_shorts,
        ..
    } = result.body.unwrap().value
    else {
        panic!("应读取复制描述");
    };
    assert_eq!(raw_shorts, [0, 42]);
    assert_eq!(geometry.entry, ObjectEntry10_1::Null);
    let datasets = datasets.body.unwrap();
    assert_eq!((datasets.version, datasets.raw_count), (1, 2));
    assert!(datasets.datasets[0].body.is_some());
    assert_eq!(
        datasets.datasets[1].entry,
        ObjectEntry10_1::BackReference {
            class_id: GP_REPLICA_DATASET_CLASS_ID,
            key: 12
        }
    );
    assert!(datasets.datasets[1].body.is_none());
    assert_eq!(reader.position(), end);
}

#[test]
fn replica_dataset_value_reads_versioned_suffixes() {
    for version in 0_u16..=3 {
        for kind in [0_u32, 11] {
            let mut bytes = GP_REPLICA_DATASET_CLASS_ID.to_vec();
            bytes.extend(18_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes.extend(kind.to_le_bytes());
            bytes.extend([0; 12]);
            if kind == 11 {
                bytes.extend(42_u32.to_le_bytes());
                if version > 1 {
                    bytes.extend([0; 8]);
                }
            }
            bytes.extend([0; 16]);
            if version == 3 {
                bytes.extend([0; 20]);
            }
            for cut in 0..bytes.len() {
                assert!(
                    read_gp_coded_value_slot(
                        &mut Reader::new(&bytes[..cut]),
                        1024,
                        &mut RefTable10_1::new(),
                        0,
                    )
                    .is_err()
                );
            }
            let end = bytes.len();
            bytes.push(0x5a);
            let mut reader = Reader::new(&bytes);
            let result =
                read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
            let GpCodedValue10_1::ReplicaDataset {
                raw_longs,
                type_11,
                v3,
                ..
            } = result.body.unwrap().value
            else {
                panic!("应读取 GPReplicaDataset");
            };
            assert_eq!(raw_longs, [kind, 0]);
            assert_eq!(type_11.is_some(), kind == 11);
            if let Some((raw, strings)) = type_11 {
                assert_eq!(raw, 42);
                assert_eq!(strings.is_some(), version > 1);
            }
            assert_eq!(v3.is_some(), version == 3);
            assert_eq!(reader.position(), end);
        }
    }
}

#[test]
fn gp_line_and_polygon_follow_native_keyed_save_order() {
    for class_id in [GP_LINE_CLASS_ID, GP_POLYGON_CLASS_ID] {
        let mut header = class_id.to_vec();
        header.extend(0_u32.to_le_bytes());
        let mut bytes = header.clone();
        bytes.extend([1, 0]);
        bytes.extend(2_i32.to_le_bytes());
        let mut point = GP_POINT_CLASS_ID.to_vec();
        point.extend(1_u32.to_le_bytes());
        bytes.extend(&point);
        bytes.extend([1, 0, 1, 0, 0xff, 0xff]);
        bytes.extend([0; 16]);
        bytes.extend(&point);
        bytes.extend([1, 0, 0xff, 0xff]);
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.extend(header);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let body = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(
            (body.version, body.base_version, body.base_short),
            (1, 1, 0xffff)
        );
        let GpCodedValue10_1::LineOrPolygon { raw_count, points } = body.value else {
            panic!("应读取 GP 线面点集合");
        };
        assert_eq!(raw_count, 2);
        assert!(matches!(
            points[0].body.as_deref().map(|body| &body.value),
            Some(GpCodedValue10_1::Point {
                x_bits: 0,
                y_bits: 0
            })
        ));
        assert!(matches!(
            points[1].entry,
            ObjectEntry10_1::BackReference { key: 1, .. }
        ));
        assert_eq!(reader.position(), end);
        let reference = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            reference.entry,
            ObjectEntry10_1::BackReference { key: 0, .. }
        ));
        assert!(reference.body.is_none());
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn field_coded_value_reuses_field_body_and_reference() {
    for version in [0_u16, 1, 2] {
        let mut header = FIELD_CLASS_ID.to_vec();
        header.extend(55_u32.to_le_bytes());
        let mut bytes = header.clone();
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 7, 0]);
        for has_flag in [true, true, false, true] {
            bytes.extend([2, 0, 0, 0, 0, 0]);
            if has_flag {
                bytes.push(1);
            }
        }
        bytes.extend([0; 2 + 16 + 5 + 16 + 16]);
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.extend(header);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        let body = slot.body.unwrap();
        assert_eq!(
            (body.version, body.base_version, body.base_short),
            (version, 1, 7)
        );
        let GpCodedValue10_1::Field(field) = body.value else {
            panic!("应读取 Field 值对象");
        };
        assert_eq!(field.string_flags, [1; 3]);
        assert_eq!(reader.position(), end);
        let reference = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            reference.entry,
            ObjectEntry10_1::BackReference { key: 55, .. }
        ));
        assert!(reference.body.is_none());
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn fme_dataset_reads_unversioned_bstr_and_reference() {
    for (payload, expected) in [
        (vec![], None),
        (vec![0, 0], Some(vec![])),
        (vec![b'A', 0, 0, 0], Some(vec![b'A', 0])),
    ] {
        let mut header = FME_DATASET_CLASS_ID.to_vec();
        header.extend(55_u32.to_le_bytes());
        let mut bytes = header.clone();
        bytes.extend((payload.len() as u32).to_le_bytes());
        bytes.extend(payload);
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.extend(header);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let first = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert_eq!(
            first.body.unwrap().value,
            GpCodedValue10_1::FmeDataset(expected)
        );
        assert_eq!(reader.position(), end);
        let second = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            second.entry,
            ObjectEntry10_1::BackReference { key: 55, .. }
        ));
        assert!(second.body.is_none());
        assert_eq!(reader.remaining(), 0);
    }
    for length in [1_u32, 0x100001] {
        let mut bytes = FME_DATASET_CLASS_ID.to_vec();
        bytes.extend(55_u32.to_le_bytes());
        bytes.extend(length.to_le_bytes());
        let err = read_gp_coded_value_slot(
            &mut Reader::new(&bytes),
            usize::MAX,
            &mut RefTable10_1::new(),
            0,
        )
        .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidData);
    }
}

#[test]
fn gp_projection_file_preserves_spatial_reference() {
    use crate::objects::spatial_reference_slots::UNKNOWN_COORDINATE_SYSTEM_CLASS_ID;

    let mut bytes = DE_PRJ_FILE_CLASS_ID.to_vec();
    bytes.extend(54_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 1, 0, 7, 0]);
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend([0; 10]);
    bytes.extend(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(55_u32.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(4));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut child_reader = Reader::new(&bytes);
    let child =
        read_gp_data_element_child(&mut child_reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
    let Some(DeChild10_1::FileSystem {
        element: expected,
        spatial_reference: Some(expected_reference),
        ..
    }) = child.body.as_deref()
    else {
        panic!("应读取投影文件空间参考");
    };
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let body = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
        .unwrap()
        .body
        .unwrap();
    assert_eq!((body.version, body.base_short), (1, 7));
    let GpCodedValue10_1::ProjectionFile {
        element,
        spatial_reference,
    } = body.value
    else {
        panic!("应读取编码值中的投影文件");
    };
    assert_eq!(element.as_ref(), expected);
    assert_eq!(spatial_reference.as_ref(), expected_reference.as_ref());
    assert_eq!(reader.position(), end);
    assert_eq!(child_reader.position(), end);
    assert_eq!(
        refs.registered_class(55),
        Some(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID)
    );

    let mut reader = Reader::new(&bytes[..20]);
    let referenced = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        referenced.entry,
        ObjectEntry10_1::BackReference { key: 54, .. }
    ));
    assert!(referenced.body.is_none());
    assert_eq!(reader.remaining(), 0);

    let mut reader = Reader::new(&bytes[..end - 1]);
    assert!(read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).is_err());
}
