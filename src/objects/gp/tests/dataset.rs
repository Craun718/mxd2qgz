use super::*;

mod advanced_datasets;

#[test]
fn de_representation_class_reads_rule_and_attribute_slots() {
    let empty = [2, 0, 0, 0, 0, 0];
    for version in 0_u16..=5 {
        let mut bytes = DE_REPRESENTATION_CLASS_ID.to_vec();
        bytes.extend(64_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 8]);
        bytes.extend(empty.repeat(3));
        bytes.extend([0; 22]);
        if version <= 2 {
            bytes.extend(7_u32.to_le_bytes());
        }
        bytes.extend(empty.repeat(if version == 4 { 2 } else { 3 }));
        if version <= 2 {
            bytes.extend(8_u32.to_le_bytes());
        }
        bytes.extend(REPRESENTATION_RULES_CLASS_ID);
        bytes.extend(65_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(9_u32.to_le_bytes());
        bytes.extend(empty);
        bytes.extend(10_u32.to_le_bytes());
        bytes.extend(crate::objects::display_symbol::REPRESENTATION_RULE_CLASS_ID);
        bytes.extend(66_u32.to_le_bytes());
        bytes.extend([0; 28]);
        bytes.extend(CLASS_ATTRIBUTES_CLASS_ID);
        bytes.extend(67_u32.to_le_bytes());
        bytes.extend([0; 8]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(11_u32.to_le_bytes());
        bytes.extend(empty);
        if version > 1 {
            bytes.extend(12_u16.to_le_bytes());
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
        let Some(DeChild10_1::RepresentationClass(body)) = slot.body.as_deref() else {
            panic!("应读取 DERepresentationClass");
        };
        assert_eq!(body.first_name.is_some(), version != 4);
        assert_eq!(body.legacy_longs, (version <= 2).then_some([7, 8]));
        let item = &body.rules.body.as_ref().unwrap().items[0];
        assert_eq!((item.id, item.v1), (9, Some(10)));
        assert!(item.rule.body.is_some());
        assert_eq!(
            body.attributes.body.as_ref().unwrap().names,
            [(11, String::new())]
        );
        assert_eq!(body.trailing_short, (version > 1).then_some(12));
        assert_eq!(reader.position(), end);

        let mut gp_reader = Reader::new(&bytes[..end]);
        let mut gp_refs = RefTable10_1::new();
        let gp_slot = read_gp_coded_value_slot(&mut gp_reader, 1024, &mut gp_refs, 0).unwrap();
        let Some(GpCodedValue10_1::RepresentationClassDataElement(gp_body)) =
            gp_slot.body.map(|body| body.value)
        else {
            panic!("IGPValue 应读取 DERepresentationClass");
        };
        assert_eq!(gp_body.version, version as i16);
        assert_eq!(gp_body.dataset.element.gp_value_version, 0);
        assert_eq!(gp_body.dataset.element.gp_value_short, 0);
        assert_eq!(gp_reader.position(), end);

        let mut backref = DE_REPRESENTATION_CLASS_ID.to_vec();
        backref.extend(64_u32.to_le_bytes());
        let slot =
            read_gp_coded_value_slot(&mut Reader::new(&backref), 1024, &mut gp_refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 64, .. }
        ));
        assert!(slot.body.is_none());
    }
}

#[test]
fn de_toolbox_reads_bstr_tail_and_retries_legacy_dataset() {
    for version in [None, Some(0_u16), Some(1), Some(2)] {
        let mut bytes = DE_TOOLBOX_CLASS_ID.to_vec();
        bytes.extend(63_u32.to_le_bytes());
        if let Some(version) = version {
            bytes.extend(version.to_le_bytes());
        }
        bytes.extend([0; 8]);
        bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
        bytes.extend([0; 22]);
        if version.is_some() {
            bytes.extend([1, 0, 0, 0, b'T', 0, 0, 0]);
        }
        if version == Some(2) {
            bytes.extend([0; 8]);
            bytes.extend(9_u32.to_le_bytes());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let slot =
            read_gp_data_element_child(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
        let Some(DeChild10_1::Toolbox { extension, .. }) = slot.body.as_deref() else {
            panic!("应读取 DEToolbox");
        };
        assert_eq!(extension.as_ref().map(|tail| tail.version), version);
        if let Some(tail) = extension {
            assert_eq!(tail.name, "T");
            assert_eq!(
                tail.v2.as_ref().map(|(_, flag)| *flag),
                (version == Some(2)).then_some(9)
            );
        }
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(value.version, version.unwrap_or(0));
        assert!(
            matches!(value.value, GpCodedValue10_1::ToolDataElement(body)
            if Some(body.as_ref()) == slot.body.as_deref())
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let backref = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            backref.entry,
            ObjectEntry10_1::BackReference { key: 63, .. }
        ));
        assert!(backref.body.is_none());
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn de_tool_ends_after_dataset() {
    let mut bytes = DE_TOOL_CLASS_ID.to_vec();
    bytes.extend(62_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 8]);
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend([0; 22]);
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
        Some(DeChild10_1::Tool { version: 1, .. })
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
        matches!(value.value, GpCodedValue10_1::ToolDataElement(body)
        if Some(body.as_ref()) == slot.body.as_deref())
    );
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes[..20]);
    let backref = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        backref.entry,
        ObjectEntry10_1::BackReference { key: 62, .. }
    ));
    assert!(backref.body.is_none());
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn de_address_locator_reads_both_configuration_layouts() {
    for version in 0_u16..=2 {
        let mut bytes = DE_ADDRESS_LOCATOR_CLASS_ID.to_vec();
        bytes.extend(60_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 6]);
        bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
        bytes.extend([0; 10]);
        bytes.extend(7_u16.to_le_bytes());
        bytes.extend([0; 32]);
        bytes.extend(1_i32.to_le_bytes());
        if version < 2 {
            bytes.extend([4, 0, 0, 0, b'K', 0, 0, 0]);
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend([4, 0, 0, 0, b'A', 0, 0, 0]);
            bytes.extend([4, 0, 0, 0, b'B', 0, 0, 0]);
        } else {
            bytes.extend(PROPERTY_SET_CLASS_ID);
            bytes.extend(61_u32.to_le_bytes());
            bytes.extend([1, 0, 0, 0, 0, 0]);
        }
        let table_offset = bytes.len();
        bytes.extend([0; 16]);
        let read = |reader: &mut Reader<'_>, refs: &mut RefTable10_1| {
            read_gp_data_element_child(reader, 1024, refs, 0)
        };
        for cut in 0..bytes.len() {
            assert!(read(&mut Reader::new(&bytes[..cut]), &mut RefTable10_1::new()).is_err());
        }
        let mut wrong_table = bytes[..table_offset].to_vec();
        wrong_table.extend(DE_ADDRESS_LOCATOR_CLASS_ID);
        wrong_table.extend(60_u32.to_le_bytes());
        assert_eq!(
            read(&mut Reader::new(&wrong_table), &mut RefTable10_1::new())
                .unwrap_err()
                .kind(),
            ErrorKind::Unsupported
        );
        let end = bytes.len();
        bytes.extend(DE_ADDRESS_LOCATOR_CLASS_ID);
        bytes.extend(60_u32.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read(&mut reader, &mut refs).unwrap().body.unwrap();
        let DeChild10_1::AddressLocator(body) = *object else {
            panic!("应读取 DEAddressLocator");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.raw_short, 7);
        assert_eq!(body.raw_count, 1);
        match &body.configuration {
            DeAddressLocatorConfiguration10_1::Legacy(entries) => {
                assert!(version < 2);
                assert_eq!(entries.len(), 1);
                assert_eq!(entries[0].name, "K");
                assert_eq!(entries[0].values, ["A", "B"]);
            }
            DeAddressLocatorConfiguration10_1::Properties(properties) => {
                assert_eq!(version, 2);
                assert!(properties.body.is_some());
            }
        }
        assert_eq!(reader.position(), end);
        let reference = read(&mut reader, &mut refs).unwrap();
        assert!(matches!(
            reference.entry,
            ObjectEntry10_1::BackReference { key: 60, .. }
        ));
        assert!(reference.body.is_none());
        assert_eq!(reader.position(), bytes.len());

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(value.version, version);
        assert!(
            matches!(value.value, GpCodedValue10_1::AddressLocatorDataElement(locator)
            if locator == body)
        );
        assert_eq!(reader.position(), end);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 60, .. }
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
fn de_mosaic_dataset_reads_versioned_slots() {
    for version in [-1_i16, 0, 1, 2, 3, 4] {
        let mut bytes = DE_MOSAIC_DATASET_CLASS_ID.to_vec();
        bytes.extend(62_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([0; 8]);
        bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
        bytes.extend([0; 22]);
        bytes.extend([0; 32]);
        bytes.extend([0; 16]);
        bytes.extend(7_u16.to_le_bytes());
        if version >= 3 {
            bytes.extend((-9_i32).to_le_bytes());
        }
        if version >= 2 {
            bytes.extend(DE_RASTER_CATALOG_INFO_CLASS_ID);
            bytes.extend(63_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0; 10]);
            bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
            bytes.extend([0; 22]);
            bytes.extend(9_u16.to_le_bytes());
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([0; 32]);
            bytes.extend([0; 8]);
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([0; 38]);
        }
        bytes.extend([0; 16]);
        if version >= 4 {
            bytes.extend(DE_RASTER_CATALOG_INFO_CLASS_ID);
            bytes.extend(63_u32.to_le_bytes());
        }
        let read = |reader: &mut Reader<'_>| {
            read_gp_data_element_child(reader, 1024, &mut RefTable10_1::new(), 0)
        };
        for cut in 0..bytes.len() {
            assert!(read(&mut Reader::new(&bytes[..cut])).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let parsed = read(&mut reader).unwrap().body.unwrap();
        let DeChild10_1::MosaicDataset(body) = *parsed else {
            panic!("应读取 DEMosaicDataset");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.raw_short, 7);
        assert_eq!(body.raw_long, (version >= 3).then_some(-9));
        assert_eq!(body.catalog.is_some(), version >= 2);
        if let Some(catalog) = &body.catalog {
            assert_eq!(
                catalog.entry,
                ObjectEntry10_1::NewObject {
                    class_id: DE_RASTER_CATALOG_INFO_CLASS_ID,
                    key: 63,
                }
            );
            assert!(catalog.body.is_some());
        }
        assert_eq!(body.table.is_some(), version >= 4);
        if let Some(table) = &body.table {
            assert_eq!(
                table.entry,
                ObjectEntry10_1::BackReference {
                    class_id: DE_RASTER_CATALOG_INFO_CLASS_ID,
                    key: 63,
                }
            );
            assert!(table.body.is_none());
        }
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(value.version, version as u16);
        assert!(
            matches!(value.value, GpCodedValue10_1::MosaicDatasetDataElement(mosaic)
            if mosaic.as_ref() == body.as_ref())
        );
        assert_eq!(
            refs.registered_class(63),
            (version >= 2).then_some(DE_RASTER_CATALOG_INFO_CLASS_ID)
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 62, .. }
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
}

#[test]
fn de_schematic_diagram_reads_text_after_geo_dataset() {
    let mut bytes = DE_SCHEMATIC_DIAGRAM_CLASS_ID.to_vec();
    bytes.extend(62_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 8]);
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend([0; 22]);
    bytes.extend([0; 32]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);
    let read = |reader: &mut Reader<'_>| {
        read_gp_data_element_child(reader, 1024, &mut RefTable10_1::new(), 0)
    };
    for cut in 0..bytes.len() {
        assert!(read(&mut Reader::new(&bytes[..cut])).is_err());
    }
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let slot = read(&mut reader).unwrap();
    assert!(
        matches!(slot.body.as_deref(), Some(DeChild10_1::SchematicDiagram {
        geo_dataset_version: 1, text, ..
    }) if text == "X")
    );
    assert_eq!(reader.position(), end);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
        .unwrap()
        .body
        .unwrap();
    assert_eq!(value.version, 1);
    assert!(
        matches!(value.value, GpCodedValue10_1::GeoDatasetDataElement(body)
        if Some(body.as_ref()) == slot.body.as_deref())
    );
    assert_eq!(reader.position(), end);
    let mut reader = Reader::new(&bytes[..20]);
    let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        value.entry,
        ObjectEntry10_1::BackReference { key: 62, .. }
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

#[test]
fn de_schematic_dataset_and_folder_end_after_dataset() {
    for class_id in [DE_SCHEMATIC_DATASET_CLASS_ID, DE_SCHEMATIC_FOLDER_CLASS_ID] {
        let mut bytes = class_id.to_vec();
        bytes.extend(62_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([0; 8]);
        bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
        bytes.extend([0; 22]);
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
            Some(DeChild10_1::SchematicDataset { .. })
        ));
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(value.version, 1);
        let Some(DeChild10_1::SchematicDataset { dataset }) = slot.body.as_deref() else {
            panic!("应读取示意数据元素");
        };
        assert!(
            matches!(value.value, GpCodedValue10_1::SchematicDataElement(body)
            if body.as_ref() == dataset)
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 62, .. }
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
}
