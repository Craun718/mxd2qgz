use super::*;

#[test]
fn overlay_reads_drag_drop_name_and_nested_uid() {
    use crate::layers::feature_layer_tail::UID_CLASS_ID;

    let mut bytes = entry(&GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, 90);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(entry(&UID_CLASS_ID, 91));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 21]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..end - 1]);
    assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    assert!(matches!(
        slot,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpDragDropObjectName { version: 1, source })
            if matches!(*source, BookmarkNameEntry10_1::LocatorWorkspaceUid(_))
    ));
    assert_eq!(
        refs.registered_class(90),
        Some(GP_DRAG_DROP_OBJECT_NAME_CLASS_ID)
    );
    assert_eq!(refs.registered_class(91), Some(UID_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_reads_in_memory_toolbox_name() {
    let mut bytes = entry(&GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID, 90);
    let version_offset = bytes.len();
    bytes.extend([1, 0, 1, 0, 0, 0, b'M', 0, 0, 0]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    assert!(matches!(
        slot,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpInMemoryToolboxName { version: 1, name })
            if name == "M"
    ));
    assert_eq!(
        refs.registered_class(90),
        Some(GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID)
    );
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");

    let mut invalid_version = bytes.clone();
    invalid_version[version_offset] = 2;
    for invalid in [&bytes[..end - 1], &invalid_version] {
        let mut reader = Reader::new(invalid);
        let mut refs = RefTable10_1::new();
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn overlay_reads_tool_name_versioned_tails() {
    for version in [1_i16, 3] {
        let mut bytes = entry(&GP_TOOL_NAME_CLASS_ID, 90);
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 20]); // 四个空 BSTR 和首个 LONG。
        bytes.extend(entry(&GP_TOOLBOX_NAME_CLASS_ID, 91));
        bytes.extend(3_i16.to_le_bytes());
        bytes.extend([0; 24]); // 空 BSTR、LONG 和空 IWorkspaceName。
        bytes.extend([0; 16]); // IUID。
        if version < 2 {
            bytes.extend([0; 32]);
        }
        bytes.extend(7_i32.to_le_bytes());
        if version >= 3 {
            bytes.extend(str_bytes("工具尾段"));
        }
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes[..end - 1]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());

        let mut reader = Reader::new(&bytes);
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpToolName(body)) = slot else {
            panic!("应读取 GPToolName");
        };
        assert!(matches!(
            body.source,
            BookmarkNameEntry10_1::GpToolboxName(_)
        ));
        assert_eq!(body.legacy_uids.is_some(), version < 2);
        assert_eq!(body.trailing_long, 7);
        assert_eq!(
            body.trailing_string.as_deref(),
            (version >= 3).then_some("工具尾段")
        );
        assert_eq!(refs.registered_class(90), Some(GP_TOOL_NAME_CLASS_ID));
        assert_eq!(refs.registered_class(91), Some(GP_TOOLBOX_NAME_CLASS_ID));
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_reads_server_tool_with_nested_name_and_uid() {
    use crate::layers::feature_layer_tail::UID_CLASS_ID;

    let mut bytes = entry(&GP_SERVER_TOOL_NAME_CLASS_ID, 90);
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend([0; 20]); // 四个空 BSTR 和首个 LONG。
    bytes.extend(entry(&GP_SERVER_TOOLBOX_NAME_CLASS_ID, 91));
    bytes.extend([1, 0, 1, 0, 0, 0, b'S', 0, 0, 0]);
    bytes.extend(entry(&UID_CLASS_ID, 92));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 21]);
    bytes.extend([0; 26]); // 尾部 LONG、五个空 BSTR、short。
    bytes.extend([1, 0, 0, 0, b'T', 0, 0, 0]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..end - 1]);
    assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpServerToolName(body)) = slot
    else {
        panic!("应读取 GPServerToolName");
    };
    assert!(matches!(
        body.source,
        BookmarkNameEntry10_1::GpServerToolboxName { name, .. } if name == "S"
    ));
    assert!(body.uid.body.is_some());
    assert_eq!(body.trailing_string, "T");
    assert_eq!(
        refs.registered_class(90),
        Some(GP_SERVER_TOOL_NAME_CLASS_ID)
    );
    assert_eq!(
        refs.registered_class(91),
        Some(GP_SERVER_TOOLBOX_NAME_CLASS_ID)
    );
    assert_eq!(refs.registered_class(92), Some(UID_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_reads_server_toolbox_across_versions() {
    for version in [1_i16, 2, 3] {
        let mut bytes = entry(&GP_SERVER_TOOLBOX_NAME_CLASS_ID, 90);
        bytes.extend(version.to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([b'S', 0, 0, 0]);
        if version >= 2 {
            for value in ["一", "二", "三", "四", "五"] {
                bytes.extend(str_bytes(value));
            }
        }
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));

        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        let mut reader = Reader::new(&bytes);
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpServerToolboxName(body)) =
            slot
        else {
            panic!("应读取 GPServerToolboxName");
        };
        assert_eq!(
            *body,
            BookmarkNameEntry10_1::GpServerToolboxName {
                version,
                name: "S".to_owned(),
                connection_strings: (version >= 2)
                    .then(|| ["一", "二", "三", "四", "五"].map(str::to_owned)),
            }
        );
        assert_eq!(
            refs.registered_class(90),
            Some(GP_SERVER_TOOLBOX_NAME_CLASS_ID)
        );
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_reads_python_toolbox_and_rejects_wrong_workspace_class() {
    let mut bytes = entry(&GP_PYTHON_TOOLBOX_NAME_CLASS_ID, 90);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([b'P', 0, 0, 0]);
    let workspace_offset = bytes.len();
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    assert!(matches!(
        slot,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpPythonToolboxName(body))
            if matches!(body.as_ref(), BookmarkNameEntry10_1::GpPythonToolboxName { version: 1, name, .. } if name == "P")
    ));
    assert_eq!(
        refs.registered_class(90),
        Some(GP_PYTHON_TOOLBOX_NAME_CLASS_ID)
    );
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");

    bytes.truncate(workspace_offset);
    bytes.extend(entry(&FILE_NAME_CLASS_ID, 91));
    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn overlay_reads_toolbox_name_and_preserves_following_string() {
    let mut bytes = entry(&GP_TOOLBOX_NAME_CLASS_ID, 90);
    bytes.extend(3_i16.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([b'T', 0, 0, 0]);
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
    assert!(matches!(
        slot,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpToolboxName(body))
            if body.name == "T" && body.raw_kind == Some(7) && body.legacy_path.is_none()
    ));
    assert!(stop.is_none());
    assert_eq!(refs.registered_class(90), Some(GP_TOOLBOX_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_reads_graph_type_name_and_uid() {
    use crate::layers::feature_layer_tail::UID_CLASS_ID;

    let mut bytes = entry(&GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID, 90);
    bytes.extend(1_i16.to_le_bytes());
    for text in ["图表", "图层", "", ""] {
        bytes.extend(str_bytes(text));
    }
    bytes.extend(entry(&UID_CLASS_ID, 91));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 21]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
    assert!(matches!(
        slot,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpGraphDataTableTypeName(body))
            if matches!(body.as_ref(), BookmarkNameEntry10_1::GpGraphDataTableTypeName { version: 1, strings, .. } if strings[0] == "图表")
    ));
    assert!(stop.is_none());
    assert!(refs.contains(90) && refs.contains(91));
    assert_eq!(reader.position(), end);

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn overlay_reads_spatial_analyst_type_name_versions() {
    for version in [1_i16, 2] {
        let mut bytes = entry(&GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID, 90);
        bytes.extend(version.to_le_bytes());
        if version == 1 {
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(entry(&GP_DATA_TYPE_NAME_CLASS_ID, 91));
            bytes.extend(2_i16.to_le_bytes());
            bytes.extend(2_i16.to_le_bytes());
            bytes.extend([0; 16]);
        } else {
            bytes.extend([0; 16]);
        }
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let mut stop = None;
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
        assert!(matches!(
            slot,
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpSaGeoDataTypeName(_))
        ));
        assert!(stop.is_none());
        assert!(refs.contains(90));
        assert_eq!(refs.contains(91), version == 1);
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes[..end - 1]);
        let mut refs = RefTable10_1::new();
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn overlay_reads_composite_type_with_nested_member_key() {
    let mut bytes = entry(&GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID, 90);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(entry(&GP_DATA_TYPE_NAME_CLASS_ID, 91));
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
    assert!(matches!(
        slot,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpCompositeDataTypeName(body))
            if matches!(*body, BookmarkNameEntry10_1::GpCompositeDataTypeName { raw_member_count: 1, .. })
    ));
    assert!(stop.is_none());
    assert!(refs.contains(90) && refs.contains(91));
    assert_eq!(reader.position(), end);

    for cut in 0..end {
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert!(refs.is_empty());
        assert_eq!(reader.position(), 0);
    }
}

#[test]
fn overlay_gp_value_table_type_name_preserves_versioned_columns_and_grid_field() {
    for version in [1_i16, 2, 3] {
        let mut bytes = entry(&GP_VALUE_TABLE_TYPE_NAME_CLASS_ID, 90).to_vec();
        bytes.extend(version.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(entry(&GP_DATA_TYPE_NAME_CLASS_ID, 91));
        bytes.extend(2_i16.to_le_bytes());
        bytes.extend(2_i16.to_le_bytes());
        bytes.extend([0; 16]);
        if version == 1 {
            bytes.extend([0; 16]);
        }
        bytes.extend(str_bytes("列"));
        bytes.extend((-2_i32).to_le_bytes());
        if version == 3 {
            bytes.extend([0; 16]);
        }
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));

        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        let mut reader = Reader::new(&bytes);
        let mut stop = None;
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpValueTableTypeName(body)) =
            slot
        else {
            panic!("应读取 GPValueTableTypeName");
        };
        let BookmarkNameEntry10_1::GpValueTableTypeName {
            version: actual,
            raw_column_count,
            columns,
        } = *body
        else {
            panic!("应保留值表列记录");
        };
        assert_eq!((actual, raw_column_count), (version, 1));
        let [column] = columns.as_slice() else {
            panic!("应读取一列");
        };
        assert_eq!(column.name, "列");
        assert_eq!(column.raw_long, -2);
        assert_eq!(column.legacy_domain.is_some(), version == 1);
        assert_eq!(column.uid.is_some(), version == 3);
        assert_eq!(refs.registered_class(91), Some(GP_DATA_TYPE_NAME_CLASS_ID));
        assert!(stop.is_none());
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_gp_sa_topo_features_type_name_reads_legacy_rows_and_v4() {
    for version in [3_i16, 4] {
        let mut bytes = entry(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 90).to_vec();
        bytes.extend(version.to_le_bytes());
        if version == 3 {
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(entry(&GP_DATA_TYPE_NAME_CLASS_ID, 91));
            bytes.extend(2_i16.to_le_bytes());
            bytes.extend(2_i16.to_le_bytes());
            bytes.extend([0; 16]);
            bytes.extend(str_bytes("拓扑"));
            bytes.extend((-2_i32).to_le_bytes());
            bytes.extend([0; 16]);
        }
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));

        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        let mut reader = Reader::new(&bytes);
        let mut stop = None;
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpSaTopoFeaturesTypeName(body)) =
            slot
        else {
            panic!("应读取 GPSATopoFeaturesTypeName");
        };
        assert_eq!(body.version, version);
        if version == 3 {
            let [row] = body.legacy_entries.as_slice() else {
                panic!("应读取一条旧记录");
            };
            assert_eq!(row.string, "拓扑");
            assert_eq!(row.value, -2);
            assert_eq!(refs.registered_class(91), Some(GP_DATA_TYPE_NAME_CLASS_ID));
        } else {
            assert!(body.legacy_count.is_none());
            assert!(body.legacy_entries.is_empty());
        }
        assert!(stop.is_none());
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_gp_multi_value_type_name_preserves_nested_key_and_following_field() {
    let mut bytes = entry(&GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(entry(&GP_DATA_TYPE_NAME_CLASS_ID, 91));
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpMultiValueTypeName(body)) = slot
    else {
        panic!("应读取 GPMultiValueTypeName");
    };
    assert!(
        matches!(*body, BookmarkNameEntry10_1::GpMultiValueTypeName {
        version: 1, element_type,
    } if matches!(*element_type, BookmarkNameEntry10_1::GpDataTypeName(_)))
    );
    assert!(stop.is_none());
    assert_eq!(
        refs.registered_class(90),
        Some(GP_MULTI_VALUE_TYPE_NAME_CLASS_ID)
    );
    assert_eq!(refs.registered_class(91), Some(GP_DATA_TYPE_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_gp_data_type_name_reads_legacy_uid_and_following_field() {
    let mut bytes = entry(&GP_DATA_TYPE_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(3_i16.to_le_bytes());
    for _ in 0..4 {
        bytes.extend(0_u32.to_le_bytes());
    }
    bytes.extend([0; 16]);
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpDataTypeName(body)) = slot else {
        panic!("应读取 GPDataTypeName");
    };
    assert_eq!(body.version, 1);
    assert_eq!(body.base_version, 3);
    assert_eq!(body.base_uid.unwrap().entry, ObjectEntry10_1::Null);
    assert_eq!(body.legacy_uid.unwrap().entry, ObjectEntry10_1::Null);
    assert!(stop.is_none());
    assert_eq!(refs.registered_class(90), Some(GP_DATA_TYPE_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_gp_function_name_reads_v4_and_preserves_following_field() {
    let mut bytes = entry(&GP_FUNCTION_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(4_i16.to_le_bytes());
    bytes.extend(2_i16.to_le_bytes());
    for _ in 0..4 {
        bytes.extend(0_u32.to_le_bytes());
    }
    bytes.extend(12_i32.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend((-3_i32).to_le_bytes());
    bytes.extend(42_i32.to_le_bytes());
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));

    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::GpFunctionName(body)) = slot else {
        panic!("应读取 GPFunctionName");
    };
    assert_eq!(body.v3_fields, Some((12, String::new(), -3)));
    assert_eq!(body.v4_value, Some(42));
    assert!(stop.is_none());
    assert_eq!(refs.registered_class(90), Some(GP_FUNCTION_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}
