use super::*;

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
