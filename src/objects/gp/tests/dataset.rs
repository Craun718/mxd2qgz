use super::*;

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

#[test]
fn cadastral_fabric_reads_field_edits_and_versioned_tail() {
    let empty = [2, 0, 0, 0, 0, 0];
    for tail_version in 0_u16..=3 {
        let mut bytes = DE_CADASTRAL_FABRIC_CLASS_ID.to_vec();
        bytes.extend(60_u32.to_le_bytes());
        bytes.extend(3_u16.to_le_bytes());
        bytes.extend([0; 10]);
        bytes.extend(empty.repeat(3));
        bytes.extend([0; 54]);
        bytes.extend(11_u32.to_le_bytes());
        bytes.extend(empty);
        bytes.extend(12_u32.to_le_bytes());
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(CADASTRAL_FIELD_EDITS_CLASS_ID);
        bytes.extend(61_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(empty);
        bytes.extend(CADASTRAL_FIELD_EDITS_CLASS_ID);
        bytes.extend(61_u32.to_le_bytes());
        bytes.extend(tail_version.to_le_bytes());
        if tail_version >= 2 {
            bytes.extend([0; 20]);
            bytes.extend(empty);
            bytes.extend([0; 22]);
        }
        if tail_version == 3 {
            bytes.extend([0; 80]);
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
        let Some(DeChild10_1::CadastralFabric(body)) = slot.body.as_deref() else {
            panic!("应读取 DECadastralFabric");
        };
        assert_eq!(body.longs, [11, 12]);
        assert_eq!(body.edits[0].body.as_ref().unwrap().version, 1);
        assert!(matches!(
            body.edits[1].entry,
            ObjectEntry10_1::BackReference { key: 61, .. }
        ));
        assert_eq!(body.tail.is_some(), tail_version >= 2);
        assert_eq!(
            body.tail
                .as_ref()
                .and_then(|tail| tail.properties.as_ref())
                .is_some(),
            tail_version == 3
        );
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(value.version, body.version as u16);
        assert!(
            matches!(value.value, GpCodedValue10_1::CadastralFabricDataElement(fabric)
            if fabric.as_ref() == body.as_ref())
        );
        assert!(refs.contains(61));
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(slot.entry, ObjectEntry10_1::BackReference { .. }));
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
fn network_dataset_dispatches_versions_and_nonempty_slots() {
    use crate::objects::network_source_directions::{
        NETWORK_ATTRIBUTE_CLASS_ID, NETWORK_DIRECTIONS_CLASS_ID, TURN_DELAY_CATEGORIES_CLASS_ID,
        TURN_DELAY_CATEGORY_CLASS_ID, TURN_FEATURE_SOURCE_CLASS_ID,
    };
    let empty = [2, 0, 0, 0, 0, 0];
    for version in 1_u16..=4 {
        let mut bytes = DE_NETWORK_DATASET_CLASS_ID.to_vec();
        bytes.extend(43_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]);
        bytes.extend(empty.repeat(3));
        bytes.extend([0; 54]);
        bytes.extend(empty);
        bytes.extend([0; 20]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(NETWORK_DIRECTIONS_CLASS_ID);
        bytes.extend(44_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(empty.repeat(3));
        bytes.extend([0; 36]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(TURN_FEATURE_SOURCE_CLASS_ID);
        bytes.extend(45_u32.to_le_bytes());
        bytes.extend([0; 10]);
        bytes.extend(empty);
        bytes.extend([0; 20]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(NETWORK_ATTRIBUTE_CLASS_ID);
        bytes.extend(46_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([0; 4]);
        bytes.extend(empty);
        bytes.extend([0; 28]);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; 32]);
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(47_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        let name = "NetworkGlobalTurnDelayCategories";
        let name_utf16: Vec<_> = name.encode_utf16().chain([0]).collect();
        bytes.extend(((name_utf16.len() * 2) as u32).to_le_bytes());
        bytes.extend(name_utf16.into_iter().flat_map(u16::to_le_bytes));
        bytes.extend(13_u16.to_le_bytes());
        bytes.extend(TURN_DELAY_CATEGORIES_CLASS_ID);
        bytes.extend(48_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(TURN_DELAY_CATEGORY_CLASS_ID);
        bytes.extend(49_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(7.5_f64.to_le_bytes());
        for value in [1_i32, 2, 4, 7] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(empty);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(NETWORK_ATTRIBUTE_CLASS_ID);
        bytes.extend(46_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(77_u32.to_le_bytes());
        if version >= 2 {
            bytes.extend(78_u32.to_le_bytes());
        }
        if version >= 3 {
            bytes.extend([0; 12]);
            bytes.extend(empty);
        }
        if version >= 4 {
            bytes.extend(empty);
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let slot =
            read_gp_data_element_child(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
        let DeChild10_1::NetworkDataset(body) = *slot.body.unwrap() else {
            panic!("应读取 DENetworkDataset");
        };
        assert_eq!(reader.position(), end);
        assert_eq!(body.sources.1.len(), 1);
        assert_eq!(body.attributes.1.len(), 1);
        let [evaluator] = body.evaluator_rows.1.as_slice() else {
            panic!("应读取一个网络求值器记录");
        };
        let [property] = evaluator
            .properties
            .body
            .as_ref()
            .unwrap()
            .entries
            .as_slice()
        else {
            panic!("应读取一个求值器配置属性");
        };
        assert_eq!(property.key, name);
        let PropertyValueObjectStream10_1::TurnDelayCategories(categories) = &property.value else {
            panic!("应读取转向延迟类别集合");
        };
        let [category] = categories.body().categories.as_slice() else {
            panic!("应读取一个转向延迟类别");
        };
        assert_eq!(
            f64::from_bits(category.body.as_ref().unwrap().seconds_bits),
            7.5
        );
        assert_eq!(body.values.1, [77]);
        assert_eq!(body.final_name.is_some(), version == 4);
        assert!(matches!(
            body.extra_attribute.as_ref().unwrap().entry,
            ObjectEntry10_1::BackReference { key: 46, .. }
        ));
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(value.version, version);
        assert!(
            matches!(value.value, GpCodedValue10_1::NetworkDatasetDataElement(network)
            if network == body)
        );
        assert!(refs.contains(44) && refs.contains(45) && refs.contains(46));
        assert!(refs.contains(47) && refs.contains(48) && refs.contains(49));
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 43, .. }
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
        for cut in 0..end {
            assert!(
                read_gp_data_element_child(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err(),
                "截断位置 {cut}"
            );
        }
    }
}

#[test]
fn terrain_v5_to_13_reads_versioned_fields_and_lists() {
    let empty = [2, 0, 0, 0, 0, 0];
    for version in 5_u32..=13 {
        let mut bytes = DE_TERRAIN_CLASS_ID.to_vec();
        bytes.extend(43_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]);
        bytes.extend(empty.repeat(3));
        bytes.extend([0; 54]);
        bytes.extend(1_u32.to_le_bytes());
        if version >= 6 {
            bytes.extend(6_u32.to_le_bytes());
        }
        if version >= 7 {
            bytes.extend(7_f64.to_le_bytes());
        }
        if version >= 8 {
            bytes.extend(8_u32.to_le_bytes());
        }
        bytes.extend([0; 16]);
        bytes.extend(empty);
        if version >= 9 {
            if version >= 11 {
                bytes.extend(11_u16.to_le_bytes());
            }
            if version == 13 {
                bytes.extend(13_u32.to_le_bytes());
            }
            bytes.extend(21_u32.to_le_bytes());
            bytes.extend(22_u32.to_le_bytes());
            for value in 1..=12 {
                bytes.extend(f64::from(value).to_le_bytes());
            }
        }
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; 46]);
        bytes.extend(empty.repeat(3));
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; 20]);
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
        let Some(DeChild10_1::TerrainGeoDataset(body)) = slot.body.as_deref() else {
            panic!("应读取 DETerrain v5–13");
        };
        assert_eq!(body.v6, (version >= 6).then_some(6));
        assert_eq!(body.v7_bits, (version >= 7).then_some(7_f64.to_bits()));
        assert_eq!(body.v8, (version >= 8).then_some(8));
        assert_eq!(body.v9_tail.is_some(), version >= 9);
        if let Some(tail) = &body.v9_tail {
            assert_eq!(tail.v11, (version >= 11).then_some(11));
            assert_eq!(tail.v13, (version == 13).then_some(13));
            assert_eq!(tail.longs, [21, 22]);
            assert_eq!(tail.envelopes[0][0], 1_f64.to_bits());
            assert_eq!(tail.envelopes[1][5], 12_f64.to_bits());
        }
        assert_eq!((body.sources.len(), body.levels.len()), (1, 1));
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let coded = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(coded.version, version as u16);
        assert!(
            matches!(coded.value, GpCodedValue10_1::TerrainDataElement(body)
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
    }
}

#[test]
fn legacy_terrain_reads_sources_levels_and_version_tail() {
    let empty = [2, 0, 0, 0, 0, 0];
    for version in 1_u32..=4 {
        let mut bytes = DE_TERRAIN_CLASS_ID.to_vec();
        bytes.extend(42_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 20]);
        bytes.extend(2_u32.to_le_bytes());
        for flag in [0_u32, 1] {
            bytes.extend(2_u32.to_le_bytes());
            bytes.extend([0; 12]);
            bytes.extend(flag.to_le_bytes());
            bytes.extend([0; 26]);
            bytes.extend(empty.repeat(3));
            bytes.extend(17_u32.to_le_bytes());
            bytes.extend(1_u32.to_le_bytes());
            if flag == 0 {
                bytes.extend(empty);
            }
        }
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; 20]);
        if version >= 2 {
            bytes.extend(empty);
            bytes.extend([0; 14]);
        }
        if version >= 3 {
            bytes.extend(empty);
        }
        if version == 4 {
            bytes.extend([0; 32]);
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
        let Some(DeChild10_1::TerrainLegacy(body)) = slot.body.as_deref() else {
            panic!("应读取旧版 DETerrain");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.sources[0].names, [""]);
        assert!(body.sources[1].names.is_empty());
        assert_eq!(body.sources[1].name_count, 1);
        assert_eq!(body.levels.len(), 1);
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let coded = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(coded.version, version as u16);
        assert!(
            matches!(coded.value, GpCodedValue10_1::TerrainDataElement(body)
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
    }
}

#[test]
fn relationship_class_v5_v6_read_table_base_and_version_tail() {
    for class_id in [
        DE_RELATIONSHIP_CLASS_CLASS_ID,
        DE_RELATIONSHIP_CLASS_INFO_CLASS_ID,
    ] {
        for version in [5_u16, 6] {
            let mut bytes = class_id.to_vec();
            bytes.extend(41_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            // DETableBase v0、DEDataset v0、DataElement v0、GPValue v0。
            bytes.extend([0; 10]);
            let empty_string = [2, 0, 0, 0, 0, 0];
            for _ in 0..3 {
                bytes.extend(empty_string);
            }
            bytes.extend([0; 22]); // DataElement 和 DEDataset 的定宽字段。
            bytes.extend(17_u16.to_le_bytes()); // DETableBase 前导 short。
            bytes.extend(empty_string);
            if class_id == DE_RELATIONSHIP_CLASS_CLASS_ID {
                for _ in 0..5 {
                    bytes.extend(empty_string);
                }
                bytes.extend([0; 44]);
            }
            bytes.extend([0; 16]); // 定宽字段、空对象槽和列表计数，直到 IIndexes。
            bytes.extend(INDEXES_CLASS_ID);
            bytes.extend(42_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());

            bytes.extend([0; 40]); // 两个 IStringArray 和两个 long。
            bytes.extend(empty_string);
            bytes.extend(empty_string);
            bytes.extend([0; 8]); // 两个 long。
            bytes.extend([0, 0, 1, 0, 0, 0]); // 旧版 IFields 标志非零。
            bytes.extend([0; 12]); // 两个键计数和一个规则计数。
            if version == 6 {
                bytes.extend(23_u16.to_le_bytes());
            }

            for end in 0..bytes.len() {
                let mut reader = Reader::new(&bytes[..end]);
                let mut refs = RefTable10_1::new();
                assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
            }
            let end = bytes.len();
            bytes.push(0xa5);
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let body = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
            let Some(DeChild10_1::RelationshipClass(body)) = body.body.as_deref() else {
                panic!("应读取关系类数据元素");
            };
            let indexes = match &body.base {
                DeRelationshipBase10_1::Table(table)
                    if class_id == DE_RELATIONSHIP_CLASS_CLASS_ID =>
                {
                    assert_eq!(table.raw_short, 17);
                    &table.indexes
                }
                DeRelationshipBase10_1::CompactTable(table)
                    if class_id == DE_RELATIONSHIP_CLASS_INFO_CLASS_ID =>
                {
                    assert_eq!(table.table_short, 17);
                    &table.indexes
                }
                _ => panic!("v5–6 应读取对应的 DETableBase 布局"),
            };
            assert_eq!(indexes.body.as_ref().unwrap().raw_count, 0);
            assert_eq!(refs.registered_class(42), Some(INDEXES_CLASS_ID));
            assert_eq!(body.metadata.as_ref().unwrap().shorts, [0, 1, 0]);
            assert_eq!(body.raw_rule_count, Some(0));
            assert_eq!(body.fields, None);
            assert_eq!(body.v6, (version == 6).then_some(23));
            assert_eq!(reader.position(), end);

            if class_id == DE_RELATIONSHIP_CLASS_CLASS_ID {
                let mut table_probe = Reader::new(&bytes[22..]);
                let table_body =
                    read_gp_de_table(&mut table_probe, 1024, &mut RefTable10_1::new(), 0).unwrap();
                let table_end = 22 + table_probe.position();
                let mut table_bytes = DE_TABLE_CLASS_ID.to_vec();
                table_bytes.extend(43_u32.to_le_bytes());
                table_bytes.extend_from_slice(&bytes[22..table_end]);
                let mut table_reader = Reader::new(&table_bytes);
                let mut table_refs = RefTable10_1::new();
                let table_slot =
                    read_gp_coded_value_slot(&mut table_reader, 1024, &mut table_refs, 0).unwrap();
                let Some(GpCodedValue10_1::TableDataElement(table)) =
                    table_slot.body.map(|body| body.value)
                else {
                    panic!("IGPValue 应读取 DETable");
                };
                assert_eq!(table.as_ref(), &table_body);
                assert_eq!(table.raw_short, 17);
                assert_eq!(table.indexes.body.as_ref().unwrap().raw_count, 0);
                assert_eq!(table_reader.remaining(), 0);

                let mut table_backref = DE_TABLE_CLASS_ID.to_vec();
                table_backref.extend(43_u32.to_le_bytes());
                let slot = read_gp_coded_value_slot(
                    &mut Reader::new(&table_backref),
                    1024,
                    &mut table_refs,
                    0,
                )
                .unwrap();
                assert!(matches!(
                    slot.entry,
                    ObjectEntry10_1::BackReference { key: 43, .. }
                ));
                assert!(slot.body.is_none());
            }

            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
            let coded = slot.body.unwrap();
            assert_eq!(coded.version, version);
            assert!(
                matches!(coded.value, GpCodedValue10_1::RelationshipClassDataElement(value) if value.as_ref() == body.as_ref())
            );
            assert_eq!(refs.registered_class(42), Some(INDEXES_CLASS_ID));
            assert_eq!(reader.position(), end);

            let mut reader = Reader::new(&bytes[..20]);
            let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
            assert!(matches!(slot.entry, ObjectEntry10_1::BackReference { .. }));
            assert!(slot.body.is_none());
            assert_eq!(reader.remaining(), 0);

            let mut reader = Reader::new(&bytes[..end - 1]);
            assert!(
                read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).is_err()
            );
        }
    }
}
