use super::*;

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
