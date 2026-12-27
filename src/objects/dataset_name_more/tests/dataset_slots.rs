use super::*;

#[test]
fn shared_tabular_slot_dispatches_every_confirmed_name_class() {
    let classes = [
        FEATURE_CLASS_NAME_CLASS_ID,
        FGDB_FEATURE_CLASS_NAME_CLASS_ID,
        COVERAGE_FEATURE_CLASS_NAME_CLASS_ID,
        TABLE_NAME_CLASS_ID,
        OBJECT_CLASS_NAME_CLASS_ID,
        FGDB_TABLE_NAME_CLASS_ID,
        RASTER_BAND_NAME_CLASS_ID,
        RASTER_CATALOG_NAME_CLASS_ID,
        RELATIONSHIP_CLASS_NAME_CLASS_ID,
        SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID,
        SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID,
        NETCDF_TABLE_NAME_CLASS_ID,
        REFERENCED_TABLE_NAME_CLASS_ID,
        NETCDF_FEATURE_CLASS_NAME_CLASS_ID,
        XY_EVENT_SOURCE_NAME_CLASS_ID,
        ROUTE_EVENT_SOURCE_NAME_CLASS_ID,
        AMS_DATASET_NAME_CLASS_ID,
        QUERY_TABLE_NAME_CLASS_ID,
        TABLE_QUERY_NAME_CLASS_ID,
        FEATURE_QUERY_NAME_CLASS_ID,
        REL_QUERY_TABLE_NAME_CLASS_ID,
        DB_TABLE_NAME_CLASS_ID,
    ];

    for class_id in classes {
        let bytes = entry(&class_id, 1);
        let mut stop = None;
        let result = read_tabular_name_slot_10_1(
            &mut Reader::new(&bytes),
            4096,
            &mut RefTable10_1::new(),
            &mut stop,
        );
        if let Ok(slot) = result {
            assert!(
                !matches!(slot, DatasetNameMoreSlot10_1::Unsupported { .. }),
                "共享表名槽把已确认类 {} 判为未支持",
                crate::storage::class_id_hex(&class_id),
            );
        }
        assert!(
            !matches!(stop, Some(DatasetNameMoreStop10_1::SlotUnsupported { .. })),
            "共享表名槽在类 {} 的对象头处停止",
            crate::storage::class_id_hex(&class_id),
        );
    }
}
#[test]
fn fcn_dataset_name_slot_recursively_dispatches_feature_class_name() {
    let inner_entry = entry(
        &crate::layers::feature_layer::FEATURE_CLASS_NAME_CLASS_ID,
        42,
    );
    let mut bytes = entry(
        &crate::layers::feature_layer::FEATURE_CLASS_NAME_CLASS_ID,
        41,
    );
    bytes.extend(fcn_body(&inner_entry));
    bytes.extend(fcn_body(&[0u8; 16]));

    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let mut stop = None;
    let result = read_dataset_name_slot_10_1(&mut reader, 64, &mut table, &mut stop).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::FeatureClassName(outer)) = result
    else {
        panic!("顶层 FCN 应完成类分派");
    };
    assert_eq!(outer.key, 41);
    assert!(matches!(
        outer.nested,
        crate::layers::feature_layer::FeatureClassNameNested10_1::DatasetName(
            crate::layers::feature_layer::DatasetNameEntry10_1::NewObject(inner)
        ) if matches!(*inner, DatasetNameMoreBody10_1::FeatureClassName(_))
    ));
    assert!(table.contains(41));
    assert!(table.contains(42));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(stop, None);
}

#[test]
fn fcn_recursion_depth_limit_fails_transactionally() {
    let bytes = entry(
        &crate::layers::feature_layer::FEATURE_CLASS_NAME_CLASS_ID,
        51,
    );
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let mut stop = None;
    let err = read_dataset_name_slot_with_depth_10_1(
        &mut reader,
        64,
        &mut table,
        &mut stop,
        MAX_FEATURE_CLASS_NAME_NESTING_DEPTH,
    )
    .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
    assert!(err.to_string().contains("递归深度超过读取器限额"));
    assert_eq!(reader.position(), 0);
    assert!(!table.contains(51));
    assert_eq!(stop, None);
}

#[test]
fn fgn_reads_full_body_and_gates_version_signed() {
    let mut table = RefTable10_1::new();
    table.register(3);
    let bytes = fgn_body(&[0u8; 16]);
    let mut reader = Reader::new(&bytes);
    let body = read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, 3).unwrap();
    assert_eq!(body.key, 3);
    assert_eq!(body.version, 1);
    assert_eq!(body.string_a, "管网");
    assert_eq!(body.string_c, "几何网络");
    assert_eq!(body.dataset, DatasetNameMoreSlot10_1::Null);
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), bytes.len());

    // 版本 0：有符号门内通过。
    let mut zero = 0u16.to_le_bytes().to_vec();
    zero.extend(str_bytes(""));
    zero.extend(str_bytes(""));
    zero.extend(str_bytes(""));
    zero.extend_from_slice(&[0u8; 16]);
    let mut reader = Reader::new(&zero);
    let mut table = RefTable10_1::new();
    table.register(1);
    let body = read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, 1).unwrap();
    assert_eq!(body.version, 0);

    // 版本 2 与负值位模式 0xFFFF：拒绝且不推进游标、不动登记表。
    for ver in [2u16, 0xFFFF] {
        let mut bad = ver.to_le_bytes().to_vec();
        bad.extend(str_bytes(""));
        let mut reader = Reader::new(&bad);
        let mut table = RefTable10_1::new();
        table.register(1);
        assert!(read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, 1).is_err());
        assert_eq!(reader.position(), 0);
        assert!(table.contains(1));
        assert_eq!(table.len(), 1);
    }
}

#[test]
fn rcn_selector_chooses_slot_branch_and_keeps_scalars() {
    // 选择子 !=0：IDatasetName 槽（此处空引用）。
    let mut table = RefTable10_1::new();
    table.register(11);
    let bytes = rcn_body(1, &[0u8; 16]);
    let mut reader = Reader::new(&bytes);
    let body = read_relationship_class_name_body_10_1(&mut reader, 64, &mut table, 11).unwrap();
    assert_eq!(body.selector, 1);
    assert!(matches!(
        body.tail,
        RelationshipClassTail10_1::Dataset(DatasetNameMoreSlot10_1::Null)
    ));
    assert_eq!(body.int_a, 7);
    assert_eq!(body.int_b, -9);
    assert_eq!(body.short_b, 2);
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), bytes.len());

    // 选择子 ==0：IWorkspaceName 槽。
    let bytes = rcn_body(0, &[0u8; 16]);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    table.register(12);
    let body = read_relationship_class_name_body_10_1(&mut reader, 64, &mut table, 12).unwrap();
    assert_eq!(body.selector, 0);
    assert!(matches!(
        body.tail,
        RelationshipClassTail10_1::Workspace(WorkspaceNameSlot10_1::Null)
    ));
}

#[test]
fn rcn_workspace_slot_reads_workspace_body() {
    let mut table = RefTable10_1::new();
    table.register(21);
    let tail = entry(&WORKSPACE_NAME_CLASS_ID, 22);
    let mut bytes = rcn_body(0, &tail);
    bytes.extend(workspace_body());
    let mut reader = Reader::new(&bytes);
    let body = read_relationship_class_name_body_10_1(&mut reader, 64, &mut table, 21).unwrap();
    assert_eq!(body.stop, None);
    assert!(table.contains(22));
    match body.tail {
        RelationshipClassTail10_1::Workspace(WorkspaceNameSlot10_1::WorkspaceName(ws)) => {
            assert_eq!(ws.key, 22);
            assert_eq!(ws.factory_class_id, Some([0xa5; 16]));
            assert_eq!(ws.trailing_int32, Some(0));
        }
        other => panic!("期望 WorkspaceName 槽，实际 {other:?}"),
    }
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn idataset_slot_dispatches_nested_bodies() {
    // FGN 的 IDatasetName 槽放 RCN 新对象：嵌套读取，键均登记。
    let mut table = RefTable10_1::new();
    table.register(31);
    let tail = entry(&RELATIONSHIP_CLASS_NAME_CLASS_ID, 32);
    let mut bytes = fgn_body(&tail);
    bytes.extend(rcn_body(1, &[0u8; 16]));
    let mut reader = Reader::new(&bytes);
    let body = read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, 31).unwrap();
    assert!(table.contains(32));
    match body.dataset {
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RelationshipClass(rc)) => {
            assert_eq!(rc.key, 32);
            assert_eq!(rc.selector, 1);
        }
        other => panic!("期望嵌套 RelationshipClass，实际 {other:?}"),
    }
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn nested_stop_propagates_as_nested_variant() {
    // 嵌套停止透传：FGN → RCN → 未知类槽 → Nested{SlotUnsupported}。
    let tail = entry(&RELATIONSHIP_CLASS_NAME_CLASS_ID, 34);
    let mut bytes = fgn_body(&tail);
    bytes.extend(rcn_body(1, &entry(&[0x77; 16], 35)));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    table.register(33);
    let body = read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, 33).unwrap();
    // 登记先于体解析:嵌套体的键已登记不回滚(与 dataset_name 读取器口径
    // 一致);未知槽条目的新键(35)不登记。
    assert!(table.contains(34));
    assert!(!table.contains(35));
    match body.stop {
        Some(DatasetNameMoreStop10_1::Nested {
            class_id,
            key,
            inner,
        }) => {
            assert_eq!(class_id, RELATIONSHIP_CLASS_NAME_CLASS_ID);
            assert_eq!(key, 34);
            assert_eq!(
                *inner,
                DatasetNameMoreStop10_1::SlotUnsupported {
                    class_id: [0x77; 16],
                    key: 35
                }
            );
        }
        other => panic!("期望 Nested 停止，实际 {other:?}"),
    }
    // 游标停在未知对象头起点（= 全部已消费前缀之后、未知条目之前）。
    assert_eq!(reader.position(), bytes.len() - 20);
}

#[test]
fn idataset_slot_unknown_class_rolls_back() {
    let mut table = RefTable10_1::new();
    table.register(41);
    let tail = entry(&[0x99; 16], 42);
    let bytes = fgn_body(&tail);
    let mut reader = Reader::new(&bytes);
    let body = read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, 41).unwrap();
    assert_eq!(
        body.dataset,
        DatasetNameMoreSlot10_1::Unsupported {
            class_id: [0x99; 16],
            key: 42
        }
    );
    assert_eq!(
        body.stop,
        Some(DatasetNameMoreStop10_1::SlotUnsupported {
            class_id: [0x99; 16],
            key: 42
        })
    );
    assert!(!table.contains(42));
    assert_eq!(reader.position(), bytes.len() - tail.len());
}

#[test]
fn slot_back_reference_with_pre_registered_key() {
    let tail = entry(&GEOMETRIC_NETWORK_NAME_CLASS_ID, 51);
    let bytes = fgn_body(&tail);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    table.register(52);
    table.register(51);
    let body = read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, 52).unwrap();
    assert_eq!(
        body.dataset,
        DatasetNameMoreSlot10_1::BackReference {
            class_id: GEOMETRIC_NETWORK_NAME_CLASS_ID,
            key: 51
        }
    );
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn memrcn_reads_scalars_and_stops_at_unknown_slot() {
    let mut table = RefTable10_1::new();
    table.register(61);
    let mut bytes = 1u16.to_le_bytes().to_vec();
    bytes.extend(str_bytes("内存关系"));
    bytes.extend(str_bytes(""));
    bytes.extend(str_bytes("类"));
    bytes.extend_from_slice(&1i32.to_le_bytes());
    bytes.extend_from_slice(&2i32.to_le_bytes());
    bytes.extend_from_slice(&3u16.to_le_bytes());
    bytes.extend_from_slice(&4u16.to_le_bytes());
    let unknown = entry(&[0x66; 16], 62);
    bytes.extend_from_slice(&unknown);
    bytes.extend(str_bytes("不应被消费"));

    let mut reader = Reader::new(&bytes);
    let body =
        read_memory_relationship_class_name_body_10_1(&mut reader, 64, &mut table, 61).unwrap();
    assert_eq!(body.strings_a[0], "内存关系");
    assert_eq!(body.short_b, 4);
    assert_eq!(
        body.slot_a,
        DatasetNameMoreSlot10_1::Unsupported {
            class_id: [0x66; 16],
            key: 62
        }
    );
    // 停止后 slot_b/strings_b 为占位。
    assert_eq!(body.slot_b, DatasetNameMoreSlot10_1::Null);
    assert!(body.strings_b.iter().all(|s| s.is_empty()));
    assert!(!table.contains(62));
    let consumed_before_slot =
        2 + str_bytes("内存关系").len() + str_bytes("").len() + str_bytes("类").len() + 12;
    assert_eq!(reader.position(), consumed_before_slot);
}

#[test]
fn memrcn_reads_named_endpoints_before_labels() {
    let mut bytes = entry(&MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID, 60);
    bytes.extend(1u16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(str_bytes(""));
    }
    bytes.extend([0; 12]);
    bytes.extend(entry(&FGDB_FEATURE_CLASS_NAME_CLASS_ID, 61));
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(20u16.to_le_bytes());
    bytes.extend(fcn_body(&[0; 16]));
    bytes.extend(entry(&TABLE_NAME_CLASS_ID, 62));
    bytes.extend(1u16.to_le_bytes());
    for text in ["目的表", "", "表"] {
        bytes.extend(str_bytes(text));
    }
    bytes.extend([0; 16]);
    for text in ["正向", "反向", "OID", "OriginID"] {
        bytes.extend(str_bytes(text));
    }
    let end = bytes.len();
    bytes.extend(entry(&TABLE_NAME_CLASS_ID, 62));

    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let mut stop = None;
    let result = read_dataset_name_slot_10_1(&mut reader, 64, &mut table, &mut stop).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::MemoryRelationshipClass(body)) =
        result
    else {
        panic!("应读到内存关系类名称");
    };
    assert!(matches!(
        &body.slot_a,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::FeatureClassName(fcn))
            if fcn.key == 61 && fcn.fgdb_wrapper.is_some()
    ));
    assert!(matches!(
        &body.slot_b,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::Table(table))
            if table.strings[0] == "目的表"
    ));
    assert_eq!(body.strings_b, ["正向", "反向", "OID", "OriginID"]);
    assert_eq!(stop, None);
    assert_eq!(reader.position(), end);
    assert!(table.contains(61));
    assert_eq!(
        read_object_entry_10_1(&mut reader, &mut table).unwrap(),
        ObjectEntry10_1::BackReference {
            class_id: TABLE_NAME_CLASS_ID,
            key: 62
        }
    );
    for at in 0..end {
        let mut reader = Reader::new(&bytes[..at]);
        let mut table = RefTable10_1::new();
        assert!(read_dataset_name_slot_10_1(&mut reader, 64, &mut table, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(table.is_empty());
    }
}
