use super::*;

mod file_elements;
mod raster;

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
