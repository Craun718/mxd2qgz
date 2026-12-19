use super::*;

#[test]
fn gp_value_reads_de_feature_class_and_back_reference() {
    for (class_id, derived_version) in [
        (DE_FEATURE_CLASS_CLASS_ID, None),
        (DE_RASTER_CATALOG_CLASS_ID, Some(0_u16)),
        (DE_RASTER_CATALOG_CLASS_ID, Some(1_u16)),
    ] {
        let mut bytes = class_id.to_vec();
        bytes.extend(28_u32.to_le_bytes());
        if let Some(version) = derived_version {
            bytes.extend(version.to_le_bytes());
        }
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 24]);
        for _ in 0..6 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 76]);
        bytes.extend(3_i32.to_le_bytes());
        bytes.extend(4_i32.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([1, 0, 2, 0, 3, 0]);
        bytes.extend([0; 32]);
        bytes.extend([2, 0, 0, 0, 0, 0].repeat(2));
        let end = bytes.len();
        bytes.extend_from_within(..20);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 4096, &mut refs, 0).unwrap();
        let coded = value.body.unwrap();
        assert_eq!(coded.version, derived_version.unwrap_or(1));
        let GpCodedValue10_1::FeatureClassDataElement(body) = coded.value else {
            panic!("应读取完整要素类数据元素");
        };
        assert!(matches!(
            *body,
            DeChild10_1::FeatureClass {
                raw_longs: [3, 4],
                derived_version: parsed_derived,
                ..
            } if parsed_derived == derived_version
        ));
        assert_eq!(reader.position(), end);
        let again = read_gp_coded_value_slot(&mut reader, 4096, &mut refs, 0).unwrap();
        assert!(matches!(
            again.entry,
            ObjectEntry10_1::BackReference { key: 28, .. }
        ));
        assert_eq!(reader.remaining(), 0);
        let mut reader = Reader::new(&bytes[..end - 1]);
        assert!(read_gp_coded_value_slot(&mut reader, 4096, &mut RefTable10_1::new(), 0).is_err());
    }
}

#[test]
fn vpf_coverage_reads_its_own_and_base_versions() {
    let mut bytes = DE_VPF_COVERAGE_CLASS_ID.to_vec();
    bytes.extend(40_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 1, 0]);
    bytes.extend([0; 8]);
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend([0; 54]);
    for cut in 0..bytes.len() {
        assert!(
            read_gp_data_element_child(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let slot = read_gp_data_element_child(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
    assert!(matches!(
        slot.body.as_deref(),
        Some(DeChild10_1::FeatureDataset {
            version: 1,
            vpf_base_version: Some(0),
            geo_dataset_version: 1,
            ..
        })
    ));
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
        .unwrap()
        .body
        .unwrap();
    assert_eq!(value.version, 1);
    assert!(
        matches!(value.value, GpCodedValue10_1::FeatureDatasetDataElement(body)
        if Some(body.as_ref()) == slot.body.as_deref())
    );
    assert_eq!(reader.position(), end);

    let mut reader = Reader::new(&bytes[..20]);
    let backref = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        backref.entry,
        ObjectEntry10_1::BackReference { key: 40, .. }
    ));
    assert!(backref.body.is_none());
    assert_eq!(reader.remaining(), 0);

    let mut reader = Reader::new(&bytes[..end - 1]);
    assert!(read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).is_err());
    bytes[22] = 2;
    assert_eq!(
        read_gp_data_element_child(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new(), 0,)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );

    bytes[..16].copy_from_slice(&DE_FEATURE_DATASET_CLASS_ID);
    bytes.drain(22..24); // DEFeatureDataset 没有 VPF 专有基类版本。
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    let value = slot.body.unwrap();
    assert_eq!(value.version, 1);
    assert!(
        matches!(value.value, GpCodedValue10_1::FeatureDatasetDataElement(body)
        if matches!(*body, DeChild10_1::FeatureDataset { vpf_base_version: None, geo_dataset_version: 1, .. }))
    );
    assert_eq!(reader.position(), end - 2);
    let mut reader = Reader::new(&bytes[..20]);
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        slot.entry,
        ObjectEntry10_1::BackReference { key: 40, .. }
    ));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn las_dataset_reads_tail_only_in_version_two() {
    for version in 0_u16..=2 {
        let mut bytes = DE_LAS_DATASET_CLASS_ID.to_vec();
        bytes.extend(39_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 54]);
        if version == 2 {
            for value in [-1_i32, 2, 3] {
                bytes.extend(value.to_le_bytes());
            }
            for value in [4_u16, u16::MAX, 6] {
                bytes.extend(value.to_le_bytes());
            }
        }
        for cut in 0..bytes.len() {
            assert!(
                read_gp_data_element_child(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let slot =
            read_gp_data_element_child(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
        let Some(DeChild10_1::LasDataset {
            version: parsed_version,
            tail,
            ..
        }) = slot.body.as_deref()
        else {
            panic!("应读取 DELasDataset");
        };
        assert_eq!(*parsed_version, version);
        assert_eq!(
            *tail,
            (version == 2).then_some(DeLasDatasetTail10_1 {
                raw_longs: [-1, 2, 3],
                raw_shorts: [4, u16::MAX, 6],
            })
        );
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(value.version, version);
        assert!(
            matches!(value.value, GpCodedValue10_1::GeoDatasetDataElement(body)
            if Some(body.as_ref()) == slot.body.as_deref())
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let backref = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            backref.entry,
            ObjectEntry10_1::BackReference { .. }
        ));
        assert!(backref.body.is_none());
        assert_eq!(reader.remaining(), 0);

        bytes[20] = 3;
        assert_eq!(
            read_gp_data_element_child(
                &mut Reader::new(&bytes),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .unwrap_err()
            .kind(),
            ErrorKind::InvalidData,
        );
    }
}

#[test]
fn coverage_data_element_reads_property_set() {
    let mut bytes = DE_COVERAGE_CLASS_ID.to_vec();
    bytes.extend(37_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 10]);
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend([0; 54]);
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(38_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 0, 0]);
    for cut in 0..bytes.len() {
        assert!(
            read_gp_data_element_child(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(DeChild10_1::Coverage {
        version: 1,
        properties,
        ..
    }) = object.body.as_deref()
    else {
        panic!("应读取 DECoverage");
    };
    assert!(properties.body.is_some());
    assert_eq!(refs.registered_class(38), Some(PROPERTY_SET_CLASS_ID));
    assert_eq!(reader.position(), end);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(
        matches!(slot.body.unwrap().value, GpCodedValue10_1::CoverageDataElement(body)
        if Some(body.as_ref()) == object.body.as_deref())
    );
    assert_eq!(refs.registered_class(38), Some(PROPERTY_SET_CLASS_ID));
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes[..20]);
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        slot.entry,
        ObjectEntry10_1::BackReference { key: 37, .. }
    ));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn tin_data_element_reads_tail_and_fields_slot() {
    let mut bytes = DE_TIN_CLASS_ID.to_vec();
    bytes.extend(35_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 10]);
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend([0; 54]);
    bytes.extend((-0.0_f64).to_le_bytes());
    for value in [1_u16, 0xffff, 3, 4] {
        bytes.extend(value.to_le_bytes());
    }
    let mut refs = RefTable10_1::new();
    let mut fields = FIELDS_CLASS_ID.to_vec();
    fields.extend(36_u32.to_le_bytes());
    read_object_entry_10_1(&mut Reader::new(&fields), &mut refs).unwrap();
    bytes.extend(fields);
    for cut in 0..bytes.len() {
        assert!(
            read_gp_data_element_child(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut refs.clone(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(DeChild10_1::Tin {
        value_bits,
        raw_shorts,
        fields,
        ..
    }) = object.body.as_deref()
    else {
        panic!("应读取 DETin");
    };
    assert_eq!(*value_bits, (-0.0_f64).to_bits());
    assert_eq!(*raw_shorts, [1, 0xffff, 3, 4]);
    assert!(matches!(
        fields.entry,
        ObjectEntry10_1::BackReference { key: 36, .. }
    ));
    assert_eq!(reader.position(), end);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let mut fields = FIELDS_CLASS_ID.to_vec();
    fields.extend(36_u32.to_le_bytes());
    read_object_entry_10_1(&mut Reader::new(&fields), &mut refs).unwrap();
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
        .unwrap()
        .body
        .unwrap();
    assert_eq!(value.version, 1);
    assert!(
        matches!(value.value, GpCodedValue10_1::GeoDatasetDataElement(body)
        if Some(body.as_ref()) == object.body.as_deref())
    );
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes[..20]);
    let backref = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        backref.entry,
        ObjectEntry10_1::BackReference { key: 35, .. }
    ));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn cad_drawing_dataset_reads_four_trailing_shorts() {
    let mut bytes = DE_CAD_DRAWING_DATASET_CLASS_ID.to_vec();
    bytes.extend(34_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 10]);
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend([0; 54]);
    for value in [1_u16, 0xffff, 3, 4] {
        bytes.extend(value.to_le_bytes());
    }
    for cut in 0..bytes.len() {
        assert!(
            read_gp_data_element_child(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let object =
        read_gp_data_element_child(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
    assert!(matches!(
        object.body.as_deref(),
        Some(DeChild10_1::CadDrawingDataset {
            version: 1,
            raw_shorts: [1, 0xffff, 3, 4],
            ..
        })
    ));
    assert_eq!(reader.position(), end);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        value.body.unwrap().value,
        GpCodedValue10_1::CadDrawingDataElement(body)
            if Some(body.as_ref()) == object.body.as_deref()
    ));
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes[..20]);
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        value.entry,
        ObjectEntry10_1::BackReference { key: 34, .. }
    ));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn catalog_dataset_reads_signed_version_and_trailing_longs() {
    for version in [1_u16, u16::MAX] {
        let mut bytes = DE_CATALOG_DATASET_CLASS_ID.to_vec();
        bytes.extend(34_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]); // DEGeoDataset、DEDataset、DataElement、GPValue。
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 54]); // 基类定宽字段、空范围和空间参考。
        bytes.extend((-2_i32).to_le_bytes());
        bytes.extend(11_i32.to_le_bytes());
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
        }
        let end = bytes.len();
        bytes.extend(DE_CATALOG_DATASET_CLASS_ID);
        bytes.extend(34_u32.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            object.body.as_deref(),
            Some(DeChild10_1::CatalogDataset { version: value, raw_longs: [-2, 11], .. })
                if *value == version
        ));
        assert_eq!(reader.position(), end);
        {
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
                .unwrap()
                .body
                .unwrap();
            assert_eq!(value.version, version);
            assert!(
                matches!(value.value, GpCodedValue10_1::GeoDatasetDataElement(body)
            if Some(body.as_ref()) == object.body.as_deref())
            );
            assert_eq!(reader.position(), end);
            let mut reader = Reader::new(&bytes[..20]);
            let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
            assert!(matches!(
                value.entry,
                ObjectEntry10_1::BackReference { key: 34, .. }
            ));
            assert!(value.body.is_none());
            assert_eq!(reader.remaining(), 0);
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..end - 1]),
                    1024,
                    &mut RefTable10_1::new(),
                    0
                )
                .is_err()
            );
        }

        let back_reference = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            back_reference.entry,
            ObjectEntry10_1::BackReference { key: 34, .. }
        ));
        assert!(back_reference.body.is_none());
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn server_elements_read_data_element_and_two_strings() {
    for class_id in [
        DE_SERVER_CONNECTION_CLASS_ID,
        DE_GEO_DATA_SERVER_CLASS_ID,
        DE_MAP_SERVER_CLASS_ID,
        DE_GLOBE_SERVER_CLASS_ID,
        DE_GP_SERVER_CLASS_ID,
        DE_IMAGE_SERVER_CLASS_ID,
        DE_WCS_COVERAGE_CLASS_ID,
        DE_WMS_MAP_CLASS_ID,
    ] {
        let mut bytes = class_id.to_vec();
        bytes.extend(35_u32.to_le_bytes());
        bytes.extend([1, 0, 0, 0, 1, 0, 7, 0]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 10]);
        for value in [b'A', b'B'] {
            bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
        }
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(DeChild10_1::Server {
            version,
            element,
            strings,
        }) = object.body.as_deref()
        else {
            panic!("应读取服务数据元素");
        };
        assert_eq!(*version, 1);
        assert_eq!(element.gp_value_short, 7);
        assert_eq!(strings, &["A", "B"]);
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!((value.version, value.base_short), (1, 7));
        assert!(matches!(value.value,
            GpCodedValue10_1::ServerDataElement { element: file, strings: values }
                if file.as_ref() == element && &values == strings));
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes[..20]);
        let backref = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            backref.entry,
            ObjectEntry10_1::BackReference { key: 35, .. }
        ));
        assert!(backref.body.is_none());
        assert_eq!(reader.remaining(), 0);

        let mut reader = Reader::new(&bytes[..end - 1]);
        assert!(read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).is_err());
    }
}

#[test]
fn de_workspace_reads_version_fields_in_wire_order() {
    for version in 0_u16..=5 {
        let mut bytes = DE_WORKSPACE_CLASS_ID.to_vec();
        bytes.extend(36_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 6]);
        let empty = [2, 0, 0, 0, 0, 0];
        for _ in 0..3 {
            bytes.extend(empty);
        }
        bytes.extend([0; 10]);
        if version >= 3 {
            bytes.extend([1, 0, 0, 0, b'F', 0, 0, 0]);
            bytes.extend(empty);
            bytes.extend(empty);
        }
        bytes.extend([0; 16]);
        bytes.extend((-1_i32).to_le_bytes());
        if version == 1 {
            bytes.extend(11_i32.to_le_bytes());
        }
        if version >= 4 {
            for value in [12_i32, 13, 14] {
                bytes.extend(value.to_le_bytes());
            }
        }
        if version == 5 {
            bytes.extend([4, 0, 0, 0, b'T', 0, 0, 0]);
        }
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(DeChild10_1::Workspace(workspace)) = object.body.as_deref() else {
            panic!("应读取 DEWorkspace");
        };
        assert_eq!(workspace.version, version);
        assert_eq!(
            workspace.factory.as_ref().map(|factory| factory.0.as_str()),
            (version >= 3).then_some("F")
        );
        assert_eq!(workspace.raw_domain_count, -1);
        assert_eq!(workspace.v1, (version == 1).then_some(11));
        assert_eq!(workspace.v4, (version >= 4).then_some([12, 13, 14]));
        assert_eq!(workspace.v5.as_deref(), (version == 5).then_some("T"));
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            value.body.unwrap().value,
            GpCodedValue10_1::WorkspaceDataElement(body) if body == *workspace
        ));
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            value.entry,
            ObjectEntry10_1::BackReference { key: 36, .. }
        ));
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn gp_geometric_network_preserves_weights_and_v6_tail() {
    let mut bytes = DE_GEOMETRIC_NETWORK_CLASS_ID.to_vec();
    bytes.extend(40_u32.to_le_bytes());
    bytes.extend([6, 0, 1, 0]);
    bytes.extend([0; 8]);
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend([0; 54]);
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend([2, 0, 0, 0, 0, 0]);
    bytes.extend([0; 16]); // 空名称数组。
    bytes.extend(0_i32.to_le_bytes()); // 无规则。
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(NET_WEIGHT_CLASS_ID);
    bytes.extend(41_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, b'W', 0, 0, 0]);
    bytes.extend(8_i32.to_le_bytes());
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // 无关联。
    bytes.extend([0; 18 + 8]);
    bytes.extend(23_u16.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
        .unwrap()
        .body
        .unwrap();
    assert_eq!(value.version, 6);
    let GpCodedValue10_1::GeoDatasetDataElement(body) = value.value else {
        panic!("应读取几何网络数据元素");
    };
    let DeChild10_1::GeometricNetwork { network, .. } = *body else {
        panic!("应保留几何网络正文");
    };
    assert_eq!(network.raw_counts, Some([0, 1, 0]));
    assert!(network.weights[0].body.is_some());
    assert_eq!(network.v6, Some(23));
    assert_eq!(refs.registered_class(41), Some(NET_WEIGHT_CLASS_ID));
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes[..20]);
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        slot.entry,
        ObjectEntry10_1::BackReference { key: 40, .. }
    ));
    assert!(slot.body.is_none());
    assert!(
        read_gp_coded_value_slot(
            &mut Reader::new(&bytes[..end - 1]),
            1024,
            &mut RefTable10_1::new(),
            0
        )
        .is_err()
    );
}

#[test]
fn gp_topology_consumes_v2_rule_list() {
    let mut bytes = DE_TOPOLOGY_CLASS_ID.to_vec();
    bytes.extend(40_u32.to_le_bytes());
    bytes.extend([2, 0, 1, 0]);
    bytes.extend([0; 8]);
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend([0; 54]);
    bytes.extend(0.25_f64.to_le_bytes());
    bytes.extend(0.5_f64.to_le_bytes());
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend([0; 16]); // 空名称数组。
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]); // 空规则对象槽。
    let end = bytes.len();
    bytes.push(0xa5);

    let child =
        read_gp_data_element_child(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new(), 0)
            .unwrap();
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
        .unwrap()
        .body
        .unwrap();
    assert_eq!(value.version, 2);
    assert!(
        matches!(value.value, GpCodedValue10_1::GeoDatasetDataElement(body)
        if Some(body.as_ref()) == child.body.as_deref())
    );
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes[..20]);
    let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        slot.entry,
        ObjectEntry10_1::BackReference { key: 40, .. }
    ));
    assert!(slot.body.is_none());
    assert!(
        read_gp_coded_value_slot(
            &mut Reader::new(&bytes[..end - 1]),
            1024,
            &mut RefTable10_1::new(),
            0
        )
        .is_err()
    );
}

#[test]
fn de_raster_dataset_reads_storage_slot_only_in_v2() {
    for version in 0_u16..=2 {
        let mut bytes = DE_RASTER_DATASET_CLASS_ID.to_vec();
        bytes.extend(40_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 54]);
        for value in [b'A', b'B', b'C'] {
            bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
        }
        bytes.extend((-4_i32).to_le_bytes());
        bytes.extend(7_u16.to_le_bytes());
        if version == 2 {
            bytes.extend([0; 16]);
        }
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(DeChild10_1::RasterDataset {
            strings,
            raw_long,
            raw_short,
            storage,
            ..
        }) = object.body.as_deref()
        else {
            panic!("应读取 DERasterDataset");
        };
        assert_eq!(strings, &["A", "B", "C"]);
        assert_eq!((*raw_long, *raw_short), (-4, 7));
        assert_eq!(
            storage.as_ref().map(|slot| slot.entry),
            (version == 2).then_some(ObjectEntry10_1::Null)
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(
            matches!(slot.body.unwrap().value, GpCodedValue10_1::GeoDatasetDataElement(body)
            if Some(body.as_ref()) == object.body.as_deref())
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 40, .. }
        ));
        assert!(slot.body.is_none());
    }
}

#[test]
fn raster_storage_def_reads_v4_and_nested_point_boundary() {
    let mut bytes = RASTER_STORAGE_DEF_CLASS_ID.to_vec();
    bytes.extend(51_u32.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes());
    for value in 1_i32..=6 {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(1);
    bytes.extend(1.25_f64.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(POINT_CLASS_ID);
    bytes.extend(52_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(3.0_f64.to_le_bytes());
    bytes.extend(4.0_f64.to_le_bytes());
    bytes.extend(8_u16.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'T', 0, 0, 0]);
    for cut in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_raster_storage_def_slot(&mut reader, 1024, &mut refs).is_err());
    }
    let end = bytes.len();
    bytes.extend(RASTER_STORAGE_DEF_CLASS_ID);
    bytes.extend(51_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let body = read_raster_storage_def_slot(&mut reader, 1024, &mut refs)
        .unwrap()
        .body
        .unwrap();
    assert_eq!(body.longs, [1, 2, 3, 4, 5, 6]);
    assert_eq!(body.xy_bits, Some([1.25_f64.to_bits(), 2.5_f64.to_bits()]));
    let point = body.point.unwrap();
    assert_eq!(
        point.entry,
        ObjectEntry10_1::NewObject {
            class_id: POINT_CLASS_ID,
            key: 52
        }
    );
    assert_eq!(point.body.unwrap().version, 1);
    assert_eq!(refs.registered_class(52), Some(POINT_CLASS_ID));
    assert_eq!(body.short, Some(8));
    assert_eq!(body.text.as_deref(), Some("T"));
    assert_eq!(reader.position(), end);
    let back_reference = read_raster_storage_def_slot(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(
        back_reference.entry,
        ObjectEntry10_1::BackReference {
            class_id: RASTER_STORAGE_DEF_CLASS_ID,
            key: 51,
        }
    );
    assert!(back_reference.body.is_none());
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn de_raster_band_reads_compact_table_and_versioned_variant() {
    for version in 0_u16..=3 {
        let mut bytes = DE_RASTER_BAND_CLASS_ID.to_vec();
        bytes.extend(53_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 22]);
        bytes.extend(7_u16.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 32]);
        bytes.extend(4_u16.to_le_bytes());
        bytes.extend(1.5_f64.to_le_bytes());
        bytes.extend(2.5_f64.to_le_bytes());
        bytes.extend([0; 8]);
        if version == 3 {
            bytes.extend(9_i32.to_le_bytes());
        }
        if version >= 2 {
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(42_i32.to_le_bytes());
        } else {
            bytes.extend([0; 24]);
        }
        bytes.extend(11_i32.to_le_bytes());
        bytes.extend(12_i32.to_le_bytes());
        bytes.extend([0; 32]);
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(DeChild10_1::RasterBand(body)) = object.body.as_deref() else {
            panic!("应读取 DERasterBand");
        };
        assert_eq!(body.table.table_short, 7);
        assert_eq!(body.raw_short, 4);
        assert_eq!(body.v3, (version == 3).then_some(9));
        assert_eq!(body.trailing_longs, [11, 12]);
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        let value = slot.body.unwrap();
        assert_eq!(value.version, version);
        assert!(
            matches!(value.value, GpCodedValue10_1::RasterBandDataElement(band) if band.as_ref() == body.as_ref())
        );
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 53, .. }
        ));
        assert!(slot.body.is_none());
        assert_eq!(reader.remaining(), 0);
        assert!(
            read_gp_coded_value_slot(
                &mut Reader::new(&bytes[..end - 1]),
                1024,
                &mut RefTable10_1::new(),
                0
            )
            .is_err()
        );
    }
}

#[test]
fn file_system_elements_end_after_data_element() {
    for class_id in [
        DE_FILE_CLASS_ID,
        DE_FOLDER_CLASS_ID,
        DE_MAP_DOCUMENT_CLASS_ID,
        DE_DISK_CONNECTION_CLASS_ID,
        DE_CATALOG_ROOT_CLASS_ID,
        DE_REMOTE_DATABASE_FOLDER_CLASS_ID,
        DE_SPATIAL_REFERENCES_FOLDER_CLASS_ID,
        DE_PRJ_FILE_CLASS_ID,
    ] {
        let mut bytes = class_id.to_vec();
        bytes.extend(54_u32.to_le_bytes());
        bytes.extend([1, 0, 0, 0, 1, 0, 7, 0]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 10]);
        if class_id == DE_PRJ_FILE_CLASS_ID {
            bytes.extend([0; 16]);
        }
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(DeChild10_1::FileSystem {
            version,
            element,
            spatial_reference,
        }) = object.body.as_deref()
        else {
            panic!("应读取文件数据元素");
        };
        assert_eq!(*version, 1);
        assert_eq!(element.gp_value_short, 7);
        assert_eq!(
            spatial_reference.as_deref(),
            (class_id == DE_PRJ_FILE_CLASS_ID).then_some(&SpatialReferenceEntry10_1::Null),
        );
        assert_eq!(reader.position(), end);
        if matches!(
            class_id,
            DE_FILE_CLASS_ID
                | DE_FOLDER_CLASS_ID
                | DE_MAP_DOCUMENT_CLASS_ID
                | DE_DISK_CONNECTION_CLASS_ID
                | DE_CATALOG_ROOT_CLASS_ID
                | DE_REMOTE_DATABASE_FOLDER_CLASS_ID
                | DE_SPATIAL_REFERENCES_FOLDER_CLASS_ID
        ) {
            let mut reader = Reader::new(&bytes[..end - 1]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).is_err());
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
            assert!(matches!(
                value.body.unwrap().value,
                GpCodedValue10_1::FileDataElement(file) if file.as_ref() == element
            ));
            assert_eq!(reader.position(), end);
            let mut reader = Reader::new(&bytes[..20]);
            let entry = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
            assert!(matches!(
                entry.entry,
                ObjectEntry10_1::BackReference { key: 54, .. }
            ));
            assert_eq!(reader.remaining(), 0);
        }
    }
}

#[test]
fn file_feature_classes_use_compact_layout() {
    for class_id in [
        DE_SHAPE_FILE_CLASS_ID,
        DE_COVERAGE_FEATURE_CLASS_ID,
        DE_FEATURE_CLASS_INFO_CLASS_ID,
        DE_RASTER_CATALOG_INFO_CLASS_ID,
    ] {
        let mut bytes = class_id.to_vec();
        bytes.extend(55_u32.to_le_bytes());
        let derived_version = (class_id != DE_FEATURE_CLASS_INFO_CLASS_ID).then_some(1_u16);
        if let Some(version) = derived_version {
            bytes.extend(version.to_le_bytes());
        }
        bytes.extend(0_u16.to_le_bytes());
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 22]);
        bytes.extend(9_u16.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 32]);
        bytes.extend((-4_i32).to_le_bytes());
        bytes.extend(7_i32.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 38]);
        if class_id == DE_COVERAGE_FEATURE_CLASS_ID {
            bytes.extend((-2_i32).to_le_bytes());
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(9_i32.to_le_bytes());
            bytes.extend(2_i32.to_le_bytes());
            for is_new in [true, false] {
                bytes.extend(GP_ARC_INFO_ITEM_CLASS_ID);
                bytes.extend(56_u32.to_le_bytes());
                if is_new {
                    bytes.extend([0; 6]);
                    bytes.extend([2, 0, 0, 0, 0, 0].repeat(2));
                    bytes.extend([0; 26]);
                }
            }
        }
        for cut in 0..bytes.len() {
            assert!(
                read_gp_data_element_child(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let slot =
            read_gp_data_element_child(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
        assert!(matches!(
            slot.body.as_deref(),
            Some(DeChild10_1::FeatureClass {
                derived_version: parsed_derived_version,
                version: 0,
                table: DeFeatureClassTable10_1::Compact(DeCompactTable10_1 {
                    table_short: 9,
                    ..
                }),
                raw_longs: [-4, 7],
                strings: None,
                ..
            }) if *parsed_derived_version == derived_version
        ));
        let Some(DeChild10_1::FeatureClass { coverage, .. }) = slot.body.as_deref() else {
            panic!("应读取文件要素类");
        };
        assert_eq!(coverage.is_some(), class_id == DE_COVERAGE_FEATURE_CLASS_ID);
        if let Some(tail) = coverage {
            assert_eq!(
                (tail.longs, tail.short, tail.raw_item_count),
                ([-2, 9], 7, 2)
            );
            assert!(tail.items[0].body.is_some());
            assert!(matches!(
                tail.items[1].entry,
                ObjectEntry10_1::BackReference { key: 56, .. }
            ));
        }
        assert_eq!(reader.position(), end);
        if matches!(
            class_id,
            DE_SHAPE_FILE_CLASS_ID
                | DE_COVERAGE_FEATURE_CLASS_ID
                | DE_FEATURE_CLASS_INFO_CLASS_ID
                | DE_RASTER_CATALOG_INFO_CLASS_ID
        ) {
            let mut reader = Reader::new(&bytes[..end - 1]);
            assert!(
                read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).is_err()
            );
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
            let body = value.body.unwrap();
            assert_eq!(body.version, derived_version.unwrap_or(0));
            assert!(matches!(
                body.value,
                GpCodedValue10_1::FeatureClassDataElement(body)
                    if Some(body.as_ref()) == slot.body.as_deref()
            ));
            if class_id == DE_COVERAGE_FEATURE_CLASS_ID {
                assert_eq!(refs.registered_class(56), Some(GP_ARC_INFO_ITEM_CLASS_ID));
            }
            assert_eq!(reader.position(), end);
            let mut reader = Reader::new(&bytes[..20]);
            let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
            assert!(matches!(
                value.entry,
                ObjectEntry10_1::BackReference { key: 55, .. }
            ));
            assert_eq!(reader.remaining(), 0);
        }
    }
}

#[test]
fn de_table_interface_rejects_wrong_registered_class_without_consuming_header() {
    let mut refs = RefTable10_1::new();
    let mut address_header = DE_ADDRESS_LOCATOR_CLASS_ID.to_vec();
    address_header.extend(55_u32.to_le_bytes());
    read_object_entry_10_1(&mut Reader::new(&address_header), &mut refs).unwrap();

    let mut table_header = DE_TABLE_CLASS_ID.to_vec();
    table_header.extend(55_u32.to_le_bytes());
    let mut reader = Reader::new(&table_header);
    let error = read_de_table_interface_slot(&mut reader, 1024, &mut refs, 0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.registered_class(55), Some(DE_ADDRESS_LOCATOR_CLASS_ID));

    address_header[16..].copy_from_slice(&56_u32.to_le_bytes());
    let mut reader = Reader::new(&address_header);
    let error = read_de_table_interface_slot(&mut reader, 1024, &mut refs, 0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(!refs.contains(56));
}

#[test]
fn de_table_interface_accepts_compact_info_classes() {
    for class_id in [
        DE_TABLE_INFO_CLASS_ID,
        DE_FEATURE_CLASS_INFO_CLASS_ID,
        DE_RELATIONSHIP_CLASS_INFO_CLASS_ID,
    ] {
        let mut header = class_id.to_vec();
        header.extend(55_u32.to_le_bytes());
        let mut refs = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
        let mut reader = Reader::new(&header);
        let slot = read_de_table_interface_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert_eq!(
            slot.entry,
            ObjectEntry10_1::BackReference { class_id, key: 55 }
        );
        assert!(slot.body.is_none());
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn file_table_elements_use_compact_table() {
    for class_id in [
        DE_DBASE_TABLE_CLASS_ID,
        DE_VPF_TABLE_CLASS_ID,
        DE_ARC_INFO_TABLE_CLASS_ID,
        DE_TABLE_INFO_CLASS_ID,
    ] {
        let mut bytes = class_id.to_vec();
        bytes.extend(55_u32.to_le_bytes());
        if class_id != DE_TABLE_INFO_CLASS_ID {
            bytes.extend([1, 0]);
        }
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 22]);
        bytes.extend(9_u16.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 32]);
        if class_id == DE_ARC_INFO_TABLE_CLASS_ID {
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend(GP_ARC_INFO_ITEM_CLASS_ID);
            bytes.extend(56_u32.to_le_bytes());
            bytes.extend([0; 6]);
            bytes.extend([2, 0, 0, 0, 0, 0].repeat(2));
            bytes.extend([0; 26]);
            bytes.extend(GP_ARC_INFO_ITEM_CLASS_ID);
            bytes.extend(56_u32.to_le_bytes());
        }
        for cut in 0..bytes.len() {
            assert!(
                read_gp_data_element_child(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let object =
            read_gp_data_element_child(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
        let table = match object.body.as_deref() {
            Some(DeChild10_1::ArcInfoTable {
                version,
                table,
                raw_item_count,
                items,
            }) if class_id == DE_ARC_INFO_TABLE_CLASS_ID => {
                assert_eq!(*raw_item_count, 2);
                assert!(items[0].body.is_some());
                assert_eq!(*version, 1);
                table
            }
            Some(DeChild10_1::FileTable { version, table })
                if class_id != DE_ARC_INFO_TABLE_CLASS_ID =>
            {
                assert_eq!(*version, 1);
                table
            }
            Some(DeChild10_1::TableInfo(table)) if class_id == DE_TABLE_INFO_CLASS_ID => table,
            _ => panic!("应读取文件表数据元素"),
        };
        assert_eq!(table.table_short, 9);
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        let body = slot.body.unwrap();
        assert_eq!(
            body.version,
            if class_id == DE_TABLE_INFO_CLASS_ID {
                table.table_version
            } else {
                1
            }
        );
        match body.value {
            GpCodedValue10_1::FileTable(file) => assert_eq!(file.as_ref(), table),
            GpCodedValue10_1::ArcInfoTable {
                table: file,
                raw_item_count,
                items,
            } => {
                assert_eq!(file.as_ref(), table);
                assert_eq!(raw_item_count, 2);
                assert!(items[0].body.is_some());
                assert!(matches!(
                    items[1].entry,
                    ObjectEntry10_1::BackReference { key: 56, .. }
                ));
                assert_eq!(refs.registered_class(56), Some(GP_ARC_INFO_ITEM_CLASS_ID));
            }
            _ => panic!("应读取编码值中的文件表"),
        }
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 55, .. }
        ));
        assert!(slot.body.is_none());
        assert_eq!(reader.remaining(), 0);

        let mut reader = Reader::new(&bytes[..end - 1]);
        assert!(read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).is_err());
    }
}

#[test]
fn de_text_file_selects_base_by_version() {
    for version in 0_u16..=2 {
        let mut bytes = DE_TEXT_FILE_CLASS_ID.to_vec();
        bytes.extend(55_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        if version != 1 {
            bytes.extend([0; 4]);
        }
        bytes.extend([0; 6]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 10]);
        if version != 1 {
            bytes.extend([0; 12]);
            bytes.extend(9_u16.to_le_bytes());
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([0; 32]);
        }
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(
                read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(DeChild10_1::TextFile {
            version: parsed_version,
            base,
        }) = value.body.as_deref()
        else {
            panic!("应读取 DETextFile");
        };
        assert_eq!(*parsed_version, version);
        match base {
            DeTextFileBase10_1::Element(_) => assert_eq!(version, 1),
            DeTextFileBase10_1::Table(table) => {
                assert_ne!(version, 1);
                assert_eq!(table.table_short, 9);
            }
        }
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        let body = slot.body.unwrap();
        assert_eq!(body.version, version);
        assert!(matches!(body.value, GpCodedValue10_1::TextFile(value) if value.as_ref() == base));
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 55, .. }
        ));
        assert!(slot.body.is_none());
        assert_eq!(reader.remaining(), 0);
    }
}
