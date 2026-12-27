//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn bookmark_reads_filegdb_catalog_and_query_names_with_transactional_boundaries() {
    const EMPTY: [u8; 6] = [2, 0, 0, 0, 0, 0];
    for class in [
        FGDB_FEATURE_CLASS_NAME_CLASS_ID,
        RASTER_CATALOG_NAME_CLASS_ID,
        FEATURE_QUERY_NAME_CLASS_ID,
        TABLE_QUERY_NAME_CLASS_ID,
    ] {
        let mut data = 1_u16.to_le_bytes().to_vec();
        data.extend(42_i32.to_le_bytes());
        data.extend(class);
        data.extend(17_u32.to_le_bytes());
        let workspace_offset;
        if matches!(
            class,
            FGDB_FEATURE_CLASS_NAME_CLASS_ID | RASTER_CATALOG_NAME_CLASS_ID
        ) {
            if class == FGDB_FEATURE_CLASS_NAME_CLASS_ID {
                data.extend(1_u16.to_le_bytes());
                data.extend(0x1234_u16.to_le_bytes());
            }
            data.extend(2_u16.to_le_bytes()); // 内嵌 FeatureClassName，无第二个对象头。
            for _ in 0..4 {
                data.extend(EMPTY);
            }
            data.extend([0; 8 + 2]);
            workspace_offset = data.len();
            data.extend([0; 16 + 2]);
        } else {
            data.extend(2_u16.to_le_bytes());
            for _ in 0..3 {
                data.extend(EMPTY);
            }
            workspace_offset = data.len();
            data.extend([0; 16]);
            for _ in 0..4 {
                data.extend(EMPTY);
            }
            data.extend(0x1234_u16.to_le_bytes());
            if class == FEATURE_QUERY_NAME_CLASS_ID {
                data.extend(EMPTY);
                data.extend(11_u32.to_le_bytes());
                data.extend(22_u32.to_le_bytes());
            }
        }
        data.extend([4, 0, 0, 0, b'B', 0, 0, 0]);
        let end = data.len();
        data.push(0xa5);
        let mut reader = Reader::new(&data);
        let mut refs = RefTable10_1::new();
        let bookmark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
        match bookmark.name_object {
            BookmarkNameEntry10_1::FeatureClassName(body) => {
                assert_eq!(class, FGDB_FEATURE_CLASS_NAME_CLASS_ID);
                assert!(body.fgdb_wrapper.is_some());
            }
            BookmarkNameEntry10_1::RasterCatalogName(body) => {
                assert_eq!(class, RASTER_CATALOG_NAME_CLASS_ID);
                assert_eq!(body.key, 17);
                assert!(body.stop.is_none());
            }
            BookmarkNameEntry10_1::FeatureQueryName(body) => {
                assert_eq!(class, FEATURE_QUERY_NAME_CLASS_ID);
                assert_eq!(body.feature_tail, Some((String::new(), 11, 22)));
            }
            BookmarkNameEntry10_1::TableQueryName(body) => {
                assert_eq!(class, TABLE_QUERY_NAME_CLASS_ID);
                assert_eq!(body.version_two_tail, Some((String::new(), 0x1234)));
            }
            other => panic!("非预期的书签名称：{other:?}"),
        }
        assert_eq!(bookmark.name, "B");
        assert_eq!(reader.read_bytes(1).unwrap(), [0xa5]);
        assert!(refs.contains(17));

        let mut unknown = data.clone();
        let mut entry = vec![0x5a; 16];
        entry.extend(18_u32.to_le_bytes());
        unknown.splice(workspace_offset..workspace_offset + 16, entry);
        for input in [&data[..end - 1], &unknown[..]] {
            let mut reader = Reader::new(input);
            let mut refs = RefTable10_1::new();
            refs.register(5);
            let before = refs.clone();
            assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn bookmark_reads_relationship_query_and_its_relationship_reference() {
    const EMPTY: [u8; 6] = [2, 0, 0, 0, 0, 0];
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(REL_QUERY_TABLE_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend(EMPTY.repeat(2));
    let source_offset = bytes.len();
    bytes.extend(RELATIONSHIP_CLASS_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 32]);
    bytes.extend(EMPTY);
    for flag in [2_u16, 3, 4] {
        bytes.extend(flag.to_le_bytes());
    }
    bytes.extend([4, 0, 0, 0, b'B', 0, 0, 0]);
    let end = bytes.len();
    bytes.push(0x53);

    let mut existing = RefTable10_1::new();
    existing.register(18);
    let mut refs = existing.clone();
    let mut reader = Reader::new(&bytes);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RelQueryTableName(query) = bookmark.name_object else {
        panic!("应读取关系查询名称");
    };
    assert_eq!(query.key, 17);
    assert!(matches!(
        query.source_slot,
        DatasetNameMoreSlot10_1::BackReference {
            class_id: RELATIONSHIP_CLASS_NAME_CLASS_ID,
            key: 18
        }
    ));
    assert_eq!((query.short_c, query.short_d), (Some(3), Some(4)));
    assert_eq!(bookmark.name, "B");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17));

    let mut unknown = bytes.clone();
    unknown[source_offset] ^= 0xff;
    unknown[source_offset + 16..source_offset + 20].copy_from_slice(&19_u32.to_le_bytes());
    for input in [&bytes[..end - 1], &unknown] {
        let mut refs = existing.clone();
        let mut reader = Reader::new(input);
        assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, existing);
    }
}

#[test]
fn bookmark_reads_relationship_class_name_branches_transactionally() {
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    let null = [0; 16].to_vec();
    let back_reference = bookmark_entry_10_1(&RELATIONSHIP_CLASS_NAME_CLASS_ID, 7);
    let new_workspace = {
        let mut bytes = bookmark_entry_10_1(&WORKSPACE_NAME_CLASS_ID, 18);
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(BOOKMARK_EMPTY_STRING.repeat(3));
        bytes.extend([0; 16]);
        bytes.push(1);
        bytes.extend([0xa5; 16]);
        bytes.extend(0_i32.to_le_bytes());
        bytes
    };

    for (selector, tail, new_workspace_key) in [
        (0_u16, null.as_slice(), None),
        (0, back_reference.as_slice(), None),
        (0, new_workspace.as_slice(), Some(18)),
        (1, null.as_slice(), None),
        (1, back_reference.as_slice(), None),
    ] {
        let mut data = bookmark_header_10_1(&RELATIONSHIP_CLASS_NAME_CLASS_ID, 17);
        let tail_offset = data.len() + relationship_class_body_10_1(selector, &[]).len();
        data.extend(relationship_class_body_10_1(selector, tail));
        data.extend(bookmark_string_10_1("R"));
        let end = data.len();
        data.push(0xa5);

        let mut existing = RefTable10_1::new();
        existing.register(7);
        let before = existing.clone();
        let mut refs = existing.clone();
        let mut reader = Reader::new(&data);
        let bookmark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
        let BookmarkNameEntry10_1::RelationshipClassName(body) = bookmark.name_object else {
            panic!("RelationshipClassName 不得折叠为其他名称类");
        };
        assert_eq!(body.key, 17);
        assert_eq!(body.version, 1);
        assert_eq!(
            [&body.string_a, &body.string_b, &body.string_c],
            [
                &"源类".to_string(),
                &"目标类".to_string(),
                &"关系类".to_string()
            ]
        );
        assert_eq!((body.int_a, body.int_b), (7, -9));
        assert_eq!((body.short_a, body.short_b), (1, 2));
        assert_eq!(body.selector, selector);
        assert_eq!(body.stop, None);
        match &body.tail {
            RelationshipClassTail10_1::Workspace(workspace) => {
                assert_eq!(selector, 0);
                match workspace {
                    WorkspaceNameSlot10_1::Null => assert!(tail.iter().all(|byte| *byte == 0)),
                    WorkspaceNameSlot10_1::BackReference { key: 7, .. } => {
                        assert_eq!(tail, &back_reference)
                    }
                    WorkspaceNameSlot10_1::WorkspaceName(workspace) => {
                        assert_eq!(new_workspace_key, Some(workspace.key));
                    }
                    other => panic!("未预期的 WorkspaceName 槽：{other:?}"),
                }
            }
            RelationshipClassTail10_1::Dataset(dataset) => {
                assert_eq!(selector, 1);
                match dataset {
                    DatasetNameMoreSlot10_1::Null => assert!(tail.iter().all(|byte| *byte == 0)),
                    DatasetNameMoreSlot10_1::BackReference { key: 7, .. } => {
                        assert_eq!(tail, &back_reference)
                    }
                    other => panic!("未预期的 IDatasetName 槽：{other:?}"),
                }
            }
        }
        assert_eq!(bookmark.name, "R");
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), [0xa5]);
        assert!(refs.contains(17));
        assert_eq!(refs.contains(18), new_workspace_key.is_some());

        for cut in 0..end {
            assert_bookmark_read_error(&data[..cut], &before, None);
        }

        let mut unknown = data.clone();
        unknown[tail_offset..tail_offset + 16].fill(0x66);
        unknown[tail_offset + 16..tail_offset + 20].copy_from_slice(&19_u32.to_le_bytes());
        assert_bookmark_read_error(&unknown, &before, Some(std::io::ErrorKind::Unsupported));
    }
}

#[test]
fn bookmark_reads_memory_relationship_class_name_endpoints_transactionally() {
    use mxd2qgz::layers::feature_layer::FEATURE_CLASS_NAME_CLASS_ID;

    let new_feature_class = {
        let mut bytes = bookmark_entry_10_1(&FEATURE_CLASS_NAME_CLASS_ID, 18);
        bytes.extend(feature_class_endpoint_body_10_1());
        bytes
    };
    let back_reference = bookmark_entry_10_1(&TABLE_NAME_CLASS_ID, 7);
    let mut data = bookmark_header_10_1(&MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID, 17);
    let slot_a_offset = data.len() + memory_relationship_prefix_10_1().len();
    let slot_b_offset = slot_a_offset + new_feature_class.len();
    data.extend(memory_relationship_class_body_10_1(
        &new_feature_class,
        &back_reference,
    ));
    data.extend(bookmark_string_10_1("M"));
    let end = data.len();
    data.push(0xc3);

    let mut existing = RefTable10_1::new();
    existing.register(7);
    let before = existing.clone();
    let mut refs = existing.clone();
    let mut reader = Reader::new(&data);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
    let BookmarkNameEntry10_1::MemoryRelationshipClassName(body) = bookmark.name_object else {
        panic!("MemoryRelationshipClassName 不得折叠为其他名称类");
    };
    assert_eq!(body.key, 17);
    assert_eq!(body.version, 1);
    assert_eq!(
        body.strings_a,
        [
            "内存关系".to_string(),
            "源类".to_string(),
            "关系类".to_string()
        ]
    );
    assert_eq!((body.int_a, body.int_b), (3, -4));
    assert_eq!((body.short_a, body.short_b), (5, 6));
    assert!(matches!(
        body.slot_a,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::FeatureClassName(ref feature))
            if feature.key == 18
    ));
    assert!(matches!(
        body.slot_b,
        DatasetNameMoreSlot10_1::BackReference {
            class_id: TABLE_NAME_CLASS_ID,
            key: 7
        }
    ));
    assert_eq!(
        body.strings_b,
        [
            "正向".to_string(),
            "反向".to_string(),
            "OID".to_string(),
            "OriginID".to_string()
        ]
    );
    assert_eq!(body.stop, None);
    assert_eq!(bookmark.name, "M");
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), [0xc3]);
    assert!(refs.contains(17) && refs.contains(18) && refs.contains(7));

    for cut in 0..end {
        assert_bookmark_read_error(&data[..cut], &before, None);
    }

    for offset in [slot_a_offset, slot_b_offset] {
        let mut unknown = data.clone();
        unknown[offset..offset + 16].fill(0x67);
        unknown[offset + 16..offset + 20].copy_from_slice(&19_u32.to_le_bytes());
        assert_bookmark_read_error(&unknown, &before, Some(std::io::ErrorKind::Unsupported));
    }
}

#[test]
fn object_class_name_keeps_distinct_identity_and_transaction_boundary() {
    let mut new_workspace = {
        use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;
        let mut bytes = WORKSPACE_NAME_CLASS_ID.to_vec();
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
        bytes.extend([0; 16]);
        bytes.push(0);
        bytes.extend(0_u32.to_le_bytes());
        bytes
    };
    let null = vec![0; 16];
    let back_reference = {
        let mut bytes = vec![0x31; 16];
        bytes.extend(7_u32.to_le_bytes());
        bytes
    };
    let fixtures = [
        (null, false),
        (back_reference, false),
        (std::mem::take(&mut new_workspace), true),
    ];

    for (workspace, is_new) in fixtures {
        let data = fixture_for(OBJECT_CLASS_NAME_CLASS_ID, &workspace);
        let mut refs = RefTable10_1::new();
        refs.register(7);
        let before = refs.clone();
        let mut reader = Reader::new(&data);
        let bookmark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
        let BookmarkNameEntry10_1::ObjectClassName(body) = bookmark.name_object else {
            panic!("ObjectClassName 不得折叠为 TableName");
        };
        assert_eq!(body.version, 1);
        assert_eq!(body.strings, [String::new(), String::new(), String::new()]);
        assert_eq!(body.fgdb_wrapper, None);
        assert!(match body.workspace {
            WorkspaceNameEntry10_1::Null => !is_new,
            WorkspaceNameEntry10_1::BackReference { key: 7, .. } => !is_new,
            WorkspaceNameEntry10_1::BackReference { .. } => false,
            WorkspaceNameEntry10_1::NewObject(workspace) => is_new && workspace.key == 18,
            WorkspaceNameEntry10_1::Unsupported { .. } => false,
        });
        assert_eq!(bookmark.name, "");
        assert_eq!(reader.position(), data.len());
        assert!(refs.contains(17));
        assert_eq!(refs.contains(18), is_new);

        for end in 0..data.len() {
            let mut reader = Reader::new(&data[..end]);
            let mut refs = before.clone();
            assert!(
                read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err(),
                "ObjectClassName 前缀 {end} 应失败"
            );
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
    }

    let mut unknown_workspace = vec![0x45; 16];
    unknown_workspace.extend(19_u32.to_le_bytes());
    let data = fixture_for(OBJECT_CLASS_NAME_CLASS_ID, &unknown_workspace);
    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    assert_eq!(
        read_feature_bookmark_10_1(&mut reader, 4096, &mut refs)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Unsupported
    );
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, RefTable10_1::new());
}

#[test]
fn bookmark_reads_fgdb_table_name_wrapper() {
    let mut data = bookmark_header_10_1(&FGDB_TABLE_NAME_CLASS_ID, 17);
    let wrapper_offset = data.len();
    data.extend(1_u16.to_le_bytes());
    data.extend(0x1234_u16.to_le_bytes());
    data.extend(1_u16.to_le_bytes());
    data.extend(BOOKMARK_EMPTY_STRING.repeat(3));
    data.extend([0; 16]);
    data.extend(bookmark_string_10_1("X"));
    let end = data.len();
    data.push(0x6d);

    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::FgdbTableName(body) = bookmark.name_object else {
        panic!("FgdbTableName 不得折叠为普通 TableName");
    };
    assert_eq!(body.version, 1);
    assert_eq!(body.fgdb_wrapper, Some((1, 0x1234)));
    assert_eq!(body.strings, [String::new(), String::new(), String::new()]);
    assert!(matches!(body.workspace, WorkspaceNameEntry10_1::Null));
    assert_eq!(bookmark.name, "X");
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), [0x6d]);
    assert!(refs.contains(17));

    for cut in 0..end {
        let mut reader = Reader::new(&data[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err(),
            "FgdbTableName 前缀 {cut} 应失败"
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut bad_version = data.clone();
    bad_version[wrapper_offset..wrapper_offset + 2].copy_from_slice(&2_u16.to_le_bytes());
    let mut reader = Reader::new(&bad_version);
    let mut refs = RefTable10_1::new();
    assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn bookmark_reads_raster_band_and_schematic_names() {
    let mut raster = bookmark_header_10_1(&RASTER_BAND_NAME_CLASS_ID, 17);
    raster.extend(1_u32.to_le_bytes());
    for text in ["image\\Band_1", "", ""] {
        raster.extend(bookmark_string_10_1(text));
    }
    raster.extend(0_u16.to_le_bytes());
    raster.extend([0; 16]);
    raster.extend(bookmark_string_10_1("R"));
    let raster_end = raster.len();

    let mut reader = Reader::new(&raster);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterBandName(body) = bookmark.name_object else {
        panic!("RasterBandName 未进入书签分派");
    };
    assert!(matches!(
        *body,
        mxd2qgz::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1::Band(_)
    ));
    assert_eq!(bookmark.name, "R");
    assert_eq!(reader.position(), raster_end);
    assert!(refs.contains(17));

    for class_id in [
        SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID,
        SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID,
    ] {
        let mut data = bookmark_header_10_1(&class_id, 17);
        data.extend(1_i16.to_le_bytes());
        for text in ["图表", "元素", "名称"] {
            data.extend(bookmark_string_10_1(text));
        }
        data.extend(SCHEMATIC_DATASET_NAME_CLASS_ID);
        data.extend(18_u32.to_le_bytes());
        data.extend(1_i16.to_le_bytes());
        for text in ["数据集", "", "类别"] {
            data.extend(bookmark_string_10_1(text));
        }
        data.extend([0; 16]);
        data.extend(bookmark_string_10_1("S"));
        let end = data.len();

        let mut reader = Reader::new(&data);
        let mut refs = RefTable10_1::new();
        let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::SchematicClassName(body) = bookmark.name_object else {
            panic!("Schematic 名称未进入书签分派");
        };
        assert_eq!(body.version, 1);
        assert_eq!(
            body.strings,
            ["图表".to_string(), "元素".to_string(), "名称".to_string()]
        );
        assert!(matches!(
            body.dataset,
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicDataset(_))
        ));
        assert_eq!(bookmark.name, "S");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(17) && refs.contains(18));

        for cut in 0..end {
            let mut reader = Reader::new(&data[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(
                read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err(),
                "Schematic 名称前缀 {cut} 应失败"
            );
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }

    for cut in 0..raster_end {
        let mut reader = Reader::new(&raster[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err(),
            "RasterBandName 前缀 {cut} 应失败"
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn query_table_name_reads_versions_and_rolls_back_unknown_query_description() {
    const EMPTY: [u8; 6] = [2, 0, 0, 0, 0, 0];
    const NAME: [u8; 8] = [4, 0, 0, 0, b'Q', 0, 0, 0];

    for version in [1_u16, 2] {
        let mut data = 1_u16.to_le_bytes().to_vec();
        data.extend(42_i32.to_le_bytes());
        data.extend(QUERY_TABLE_NAME_CLASS_ID);
        data.extend(17_u32.to_le_bytes());
        data.extend(version.to_le_bytes());
        data.extend(EMPTY.repeat(3));
        data.extend([0; 16]);
        let query_offset = data.len();
        if version == 1 {
            data.extend([0; 16]);
        } else {
            data.extend([0x44; 16]);
            data.extend(8_u32.to_le_bytes());
        }
        data.extend(NAME);
        let end = data.len();
        data.push(0x5a);

        let mut refs = RefTable10_1::new();
        refs.register(8);
        let before = refs.clone();
        let mut reader = Reader::new(&data);
        let bookmark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
        let BookmarkNameEntry10_1::QueryTableName(body) = bookmark.name_object else {
            panic!("应读取 QueryTableName");
        };
        assert_eq!(body.version, version);
        assert_eq!(
            [&body.string_a, &body.string_b, &body.string_c],
            [&String::new(), &String::new(), &String::new()]
        );
        assert_eq!(body.workspace, WorkspaceNameSlot10_1::Null);
        assert!(match body.query_slot {
            UnknownSlot10_1::Null => version == 1,
            UnknownSlot10_1::BackReference { class_id, key } => {
                version == 2 && class_id == [0x44; 16] && key == 8
            }
            UnknownSlot10_1::Unsupported { .. } => false,
        });
        assert_eq!(bookmark.name, "Q");
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), [0x5a]);
        assert!(refs.contains(17));

        for cut in 0..data.len() - 1 {
            let mut reader = Reader::new(&data[..cut]);
            let mut refs = before.clone();
            assert!(
                read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err(),
                "QueryTableName v{version} 前缀 {cut} 应失败"
            );
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }

        let mut unknown = data.clone();
        unknown[query_offset..query_offset + 16].fill(0x66);
        unknown[query_offset + 16..query_offset + 20].copy_from_slice(&19_u32.to_le_bytes());
        let mut reader = Reader::new(&unknown);
        let mut refs = before.clone();
        assert_eq!(
            read_feature_bookmark_10_1(&mut reader, 4096, &mut refs)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::Unsupported
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, before);
    }
}

#[test]
fn table_name_null_and_backreference() {
    for workspace in [vec![0; 16], {
        let mut v = vec![0x31; 16];
        v.extend(7u32.to_le_bytes());
        v
    }] {
        let data = fixture(&workspace);
        let mut r = Reader::new(&data);
        let mut refs = RefTable10_1::new();
        refs.register(7);
        let b = read_feature_bookmark_10_1(&mut r, 100, &mut refs).unwrap();
        let BookmarkNameEntry10_1::TableName(name) = b.name_object else {
            panic!()
        };
        assert!(matches!(
            name.workspace,
            WorkspaceNameEntry10_1::Null | WorkspaceNameEntry10_1::BackReference { key: 7, .. }
        ));
        assert_eq!(b.raw_int32, 42);
        assert_eq!(r.position(), data.len());
        assert!(refs.contains(17));
    }
}

#[test]
fn failures_rollback_bookmark_and_references() {
    let data = fixture(&[0; 16]);
    for end in 0..data.len() {
        let mut r = Reader::new(&data[..end]);
        let mut refs = RefTable10_1::new();
        refs.register(7);
        assert!(
            read_feature_bookmark_10_1(&mut r, 100, &mut refs).is_err(),
            "{end}"
        );
        assert_eq!(r.position(), 0);
        assert_eq!(refs.len(), 1);
    }
    let mut unknown = vec![0x45; 16];
    unknown.extend(18u32.to_le_bytes());
    let bad = fixture(&unknown);
    let mut r = Reader::new(&bad);
    let mut refs = RefTable10_1::new();
    assert_eq!(
        read_feature_bookmark_10_1(&mut r, 100, &mut refs)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Unsupported
    );
    assert_eq!(r.position(), 0);
    assert_eq!(refs.len(), 0);
    let mut bad_version = data.clone();
    bad_version[26..28].copy_from_slice(&2u16.to_le_bytes());
    let mut r = Reader::new(&bad_version);
    let mut refs = RefTable10_1::new();
    assert!(read_feature_bookmark_10_1(&mut r, 100, &mut refs).is_err());
    assert_eq!(r.position(), 0);
    assert_eq!(refs.len(), 0);
    let mut r = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    assert!(read_feature_bookmark_10_1(&mut r, 1, &mut refs).is_err());
    assert_eq!(r.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn new_workspace_and_incomplete_nested_object() {
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;
    let mut workspace = WORKSPACE_NAME_CLASS_ID.to_vec();
    workspace.extend(18u32.to_le_bytes());
    workspace.extend(1u16.to_le_bytes());
    for _ in 0..3 {
        workspace.extend(2u32.to_le_bytes());
        workspace.extend([0, 0]);
    }
    let prefix = workspace.clone();
    workspace.extend([0; 16]);
    workspace.push(0);
    workspace.extend(0u32.to_le_bytes());
    let data = fixture(&workspace);
    let mut r = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let b = read_feature_bookmark_10_1(&mut r, 100, &mut refs).unwrap();
    assert!(
        matches!(b.name_object, BookmarkNameEntry10_1::TableName(body) if matches!(body.workspace, WorkspaceNameEntry10_1::NewObject(ref w) if w.key == 18 && w.stop.is_none()))
    );
    assert_eq!(r.position(), data.len());
    assert!(refs.contains(17) && refs.contains(18));
    let mut incomplete = prefix;
    incomplete.extend([0x49; 16]);
    incomplete.extend(19u32.to_le_bytes());
    let data = fixture(&incomplete);
    let mut r = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    refs.register(7);
    assert_eq!(
        read_feature_bookmark_10_1(&mut r, 100, &mut refs)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Unsupported
    );
    assert_eq!(r.position(), 0);
    assert_eq!(refs.len(), 1);
}

#[test]
fn netcdf_feature_name_preserves_keys_and_boundaries_across_hosts() {
    use mxd2qgz::layers::feature_layer::{
        DataSource10_1, FeatureLayerStop10_1, read_feature_layer_prefix_10_1,
    };
    use mxd2qgz::maps::standalone_table::{
        StandaloneNameBody10_1, StandaloneTableStop10_1, read_standalone_table_prefix_10_1,
    };
    use mxd2qgz::objects::dataset_name_more::{
        DatasetNameMoreBody10_1, NETCDF_FEATURE_CLASS_NAME_CLASS_ID,
    };
    use mxd2qgz::objects::string_array::STR_ARRAY_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    const EMPTY: [u8; 6] = [2, 0, 0, 0, 0, 0];
    const NAMED: [u8; 8] = [4, 0, 0, 0, b'x', 0, 0, 0];
    const LONG_ARRAY: [u8; 16] = [
        0x08, 0xb8, 0xbf, 0x98, 0x1f, 0xe9, 0xd2, 0x11, 0x9f, 0x81, 0, 0xc0, 0x4f, 0x8e, 0xce, 0x27,
    ];
    for version in 0_u16..=2 {
        let mut name = NETCDF_FEATURE_CLASS_NAME_CLASS_ID.to_vec();
        name.extend(17_u32.to_le_bytes());
        name.extend(version.to_le_bytes());
        name.extend(EMPTY.repeat(4));
        name.extend((-1_i32).to_le_bytes());
        name.extend(24_i32.to_le_bytes());
        name.extend([0; 16]);

        name.extend(STR_ARRAY_CLASS_ID);
        name.extend(18_u32.to_le_bytes());
        name.extend(1_u16.to_le_bytes());
        name.extend(1_u32.to_le_bytes());
        name.extend(NAMED);
        name.extend([0; 16]);
        name.extend(STR_ARRAY_CLASS_ID);
        name.extend(18_u32.to_le_bytes());
        let indices_offset = name.len();
        name.extend(LONG_ARRAY);
        name.extend(19_u32.to_le_bytes());
        name.extend(1_u16.to_le_bytes());
        name.extend(1_u32.to_le_bytes());
        name.extend(3_i32.to_le_bytes());
        if version == 2 {
            name.extend(NAMED.repeat(4));
        }

        let mut bookmark = 1_u16.to_le_bytes().to_vec();
        bookmark.extend(42_i32.to_le_bytes());
        bookmark.extend(&name);
        bookmark.extend(NAMED);
        let mut reader = Reader::new(&bookmark);
        let mut refs = RefTable10_1::new();
        let parsed = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
        let BookmarkNameEntry10_1::NetCdfFeatureClassName(body) = parsed.name_object else {
            panic!("缺少 NetCDF 要素类名称");
        };
        assert_eq!(
            body.arrays.as_ref().unwrap()[2].body,
            Some((1, vec!["x".to_owned()])),
        );
        let mut no_indices = bookmark.clone();
        let offset = 6 + indices_offset;
        no_indices.splice(offset..offset + 30, [0; 16]);
        let mut invalid = Reader::new(&no_indices);
        let mut invalid_refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut invalid, 4096, &mut invalid_refs).is_err());
        assert_eq!(invalid.position(), 0);
        assert!(invalid_refs.is_empty());

        assert_eq!(parsed.name, "x");
        assert_eq!(body.version, version);
        assert_eq!(body.longs, [-1, 24]);
        assert_eq!(
            body.strings_v2,
            (version == 2).then(|| [
                "x".to_string(),
                "x".to_string(),
                "x".to_string(),
                "x".to_string()
            ])
        );
        assert!(matches!(
            body.arrays.unwrap()[2].entry,
            ObjectEntry10_1::BackReference { key: 18, .. }
        ));
        assert_eq!(body.dimension_indices.unwrap().body, Some((1, vec![3])));
        assert!((17..=19).all(|key| refs.contains(key)));
        assert_eq!(reader.remaining(), 0);

        for end in [bookmark.len() - 1, 6 + name.len() - 1] {
            let mut reader = Reader::new(&bookmark[..end]);
            let mut refs = RefTable10_1::new();
            refs.register(11);
            let before = refs.clone();
            assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }

        let mut layer = 0_u16.to_le_bytes().to_vec();
        layer.extend(EMPTY.repeat(2));
        layer.extend([0; 6]);
        layer.extend(&name);
        let renderer_offset = layer.len();
        layer.extend([0x55; 16]);
        layer.extend(20_u32.to_le_bytes());
        let mut reader = Reader::new(&layer);
        let mut refs = RefTable10_1::new();
        let parsed = read_feature_layer_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
        assert!(matches!(
            parsed.data_source,
            DataSource10_1::NetCdfFeatureClassName(body) if body.key == 17
        ));
        assert!(matches!(
            parsed.stop,
            FeatureLayerStop10_1::RendererNewObject { key: 20, .. }
        ));
        assert_eq!(reader.position(), renderer_offset);
        assert!(refs.contains(19) && !refs.contains(20));

        let mut table = 1_u16.to_le_bytes().to_vec();
        table.extend(&name);
        table.extend(0_u32.to_le_bytes());
        table.extend(EMPTY);
        let mut reader = Reader::new(&table);
        let mut refs = RefTable10_1::new();
        let parsed = read_standalone_table_prefix_10_1(&mut reader, &mut refs, 64, 4096).unwrap();
        assert_eq!(parsed.stop, StandaloneTableStop10_1::Complete);
        assert!(matches!(
            parsed.dataset_name_body,
            Some(StandaloneNameBody10_1::OtherTabularName(body))
                if matches!(*body, DatasetNameMoreBody10_1::NetCdfFeatureClass(_))
        ));
        assert!(refs.contains(19));
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn xy_event_bookmark_reads_nested_table_fields_and_spatial_reference() {
    use mxd2qgz::objects::dataset_name_more::{
        DatasetNameMoreBody10_1, DatasetNameMoreSlot10_1, XY_EVENT_2_FIELDS_PROPERTIES_CLASS_ID,
        XY_EVENT_SOURCE_NAME_CLASS_ID,
    };
    use mxd2qgz::objects::envelope::SpatialReferenceEntry10_1;
    use mxd2qgz::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let encoded_char = |c: u8| [4, 0, 0, 0, c, 0, 0, 0];
    let empty = [2, 0, 0, 0, 0, 0];
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(11_i32.to_le_bytes());
    bytes.extend(XY_EVENT_SOURCE_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(encoded_char(b'A'));
    bytes.extend(empty);
    let source_offset = bytes.len();
    bytes.extend(TABLE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(empty.repeat(3));
    bytes.extend([0; 16]);
    bytes.extend(XY_EVENT_2_FIELDS_PROPERTIES_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for field in [b'x', b'y', b'z'] {
        bytes.extend(encoded_char(field));
    }
    bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(7_u32.to_le_bytes());
    bytes.extend(encoded_char(b'B'));
    let mut refs = RefTable10_1::new();
    let mut sr_header = PROJECTED_COORDINATE_SYSTEM_CLASS_ID.to_vec();
    sr_header.extend(7_u32.to_le_bytes());
    mxd2qgz::storage::object_refs::read_object_entry_10_1(&mut Reader::new(&sr_header), &mut refs)
        .unwrap();
    let before = refs.clone();
    let mut reader = Reader::new(&bytes);
    let parsed = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
    let BookmarkNameEntry10_1::XyEventSourceName(source) = parsed.name_object else {
        panic!("缺少 XY 事件源");
    };
    assert_eq!(parsed.name, "B");
    assert!(matches!(
        source.source,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::Table(_))
    ));
    let (entry, fields) = source.properties.unwrap();
    let fields = fields.unwrap();
    assert_eq!(
        [fields.x_field, fields.y_field, fields.z_field],
        ["x", "y", "z"]
    );
    assert!(matches!(entry, ObjectEntry10_1::NewObject { key: 19, .. }));
    assert!(matches!(
        source.spatial_reference,
        Some(SpatialReferenceEntry10_1::BackReference { key: 7, .. })
    ));
    assert_eq!(reader.remaining(), 0);
    assert!((17..=19).all(|key| refs.contains(key)));

    let mut unknown = bytes.clone();
    unknown[source_offset..source_offset + 16].fill(0x69);
    for malformed in [&unknown[..], &bytes[..bytes.len() - 1]] {
        let mut reader = Reader::new(malformed);
        let mut refs = before.clone();
        assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, before);
    }
}
