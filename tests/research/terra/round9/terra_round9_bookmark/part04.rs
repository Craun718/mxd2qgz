//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_file_name_bstr() {
    use mxd2qgz::maps::map_surround::FILE_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&FILE_NAME_CLASS_ID, 17);
    let version_offset = bytes.len();
    bytes.extend((-1_i16).to_le_bytes());
    bytes.extend(2_u32.to_le_bytes());
    for code in "文件".encode_utf16() {
        bytes.extend(code.to_le_bytes());
    }
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(
        result.name_object,
        BookmarkNameEntry10_1::FileName {
            version: -1,
            name_string: "文件".into(),
        }
    );
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    bytes[version_offset..version_offset + 2].copy_from_slice(&2_i16.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert_eq!(
        read_feature_bookmark_10_1(&mut reader, 1024, &mut refs)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_shortcut_chain_and_rolls_back_invalid_targets() {
    use mxd2qgz::maps::map_surround::{FILE_NAME_CLASS_ID, SHORTCUT_NAME_CLASS_ID};

    let mut bytes = bookmark_header_10_1(&SHORTCUT_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend([1, 0, 0, 0, b'S', 0, 0, 0]);
    let target_offset = bytes.len();
    bytes.extend(FILE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend([1, 0, 0, 0, b'F', 0, 0, 0]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object,
        BookmarkNameEntry10_1::ShortcutName { version: 1, name_string, target }
            if name_string == "S" && *target == (BookmarkNameEntry10_1::FileName {
                version: 1, name_string: "F".into()
            })
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17) && refs.contains(18));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut back_ref = bytes[..target_offset].to_vec();
    back_ref.extend(FILE_NAME_CLASS_ID);
    back_ref.extend(17_u32.to_le_bytes());
    back_ref.extend(bookmark_string_10_1("书签"));
    let mut reader = Reader::new(&back_ref);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object,
        BookmarkNameEntry10_1::ShortcutName { target, .. }
            if matches!(*target, BookmarkNameEntry10_1::BackReference {
                class_id: SHORTCUT_NAME_CLASS_ID, key: 17
            })
    ));

    let mut nested = bytes[..target_offset].to_vec();
    for key in 18_u32..=33 {
        nested.extend(SHORTCUT_NAME_CLASS_ID);
        nested.extend(key.to_le_bytes());
        nested.extend(1_i16.to_le_bytes());
        nested.extend([1, 0, 0, 0, b'S', 0, 0, 0]);
    }
    nested.extend([0; 16]);
    nested.extend(bookmark_string_10_1("书签"));
    let mut reader = Reader::new(&nested);
    let mut refs = RefTable10_1::new();
    let err = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert!(err.to_string().contains("ShortcutName 嵌套层数超限"));
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_representation_class_name() {
    use mxd2qgz::layers::raster_dataset_name::RasterDatasetWorkspaceSlot10_1;
    use mxd2qgz::maps::map_surround::REPRESENTATION_CLASS_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&REPRESENTATION_CLASS_NAME_CLASS_ID, 17);
    bytes.extend((-1_i16).to_le_bytes());
    for value in ["表示类", "要素", "名称"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RepresentationClassName(name) = result.name_object else {
        panic!("应读取表示类名称");
    };
    assert_eq!(name.version, -1);
    assert_eq!(name.strings, ["表示类", "要素", "名称"]);
    assert!(matches!(
        name.workspace,
        RasterDatasetWorkspaceSlot10_1::Null
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_direct_schematic_dataset_name() {
    let mut bytes = bookmark_header_10_1(&SCHEMATIC_DATASET_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    for value in ["示意图", "数据集", "名称"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    let workspace_offset = bytes.len();
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object,
        BookmarkNameEntry10_1::SchematicDatasetName(body)
            if body.key == 17 && body.version == 1
                && body.strings == ["示意图", "数据集", "名称"]
                && body.workspace == WorkspaceNameSlot10_1::Null
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    bytes[workspace_offset..workspace_offset + 16].fill(0xaa);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let err = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_direct_route_measure_locator_name() {
    use mxd2qgz::objects::route_event_name::ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(2_i16.to_le_bytes());
    for field in ["路线", "标识", "工作区", "定位器"] {
        bytes.extend(bookmark_string_10_1(field));
    }
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("度量"));
    bytes.extend(7_u16.to_le_bytes());
    bytes.extend((-3_i32).to_le_bytes());
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RouteMeasureLocatorName(body) = result.name_object else {
        panic!("应读取路线度量定位器名称");
    };
    assert_eq!((body.version, body.base_version), (1, 2));
    assert_eq!(body.strings, ["路线", "标识", "工作区", "定位器"]);
    assert!(matches!(body.route_name, DatasetNameMoreSlot10_1::Null));
    let suffix = body.suffix.unwrap();
    assert_eq!(suffix.string_40, "度量");
    assert_eq!(suffix.legacy_short, Some(7));
    assert_eq!(suffix.long_44, -3);
    assert_eq!(suffix.legacy_long_v2, Some(9));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_rejects_nonpersistent_unknown_dataset_name() {
    const UNKNOWN_DATASET_NAME: [u8; 16] = [
        0xb1, 0x3d, 0x78, 0x06, 0xee, 0xe5, 0xd1, 0x11, 0xb0, 0xa2, 0x00, 0x00, 0xf8, 0x78, 0x08,
        0x2e,
    ];
    let mut bytes = bookmark_header_10_1(&UNKNOWN_DATASET_NAME, 17);
    bytes.extend(bookmark_string_10_1("伪后继书签"));
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(!refs.register(16));

    let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert!(error.to_string().contains("键 17"));
    assert_eq!(reader.position(), 0);
    assert!(refs.contains(16));
    assert!(!refs.contains(17));
}

#[test]
fn feature_bookmark_reads_schematic_folder_name() {
    use mxd2qgz::objects::dataset_name_more::SCHEMATIC_FOLDER_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&SCHEMATIC_FOLDER_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    for value in ["文件夹", "目录", "名称", "路径"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend(SCHEMATIC_DATASET_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    for value in ["示意图", "数据集", "名称"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::SchematicFolderName(body) = result.name_object else {
        panic!("应读取示意图文件夹名称");
    };
    assert_eq!(body.version, 1);
    assert_eq!(body.strings, ["文件夹", "目录", "名称", "路径"]);
    assert!(matches!(
        body.dataset,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicDataset(dataset))
            if dataset.key == 18 && dataset.strings == ["示意图", "数据集", "名称"]
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17) && refs.contains(18));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_schematic_diagram_name() {
    use mxd2qgz::objects::dataset_name_more::SCHEMATIC_DIAGRAM_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&SCHEMATIC_DIAGRAM_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    for value in ["示意图", "图表", "名称"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    let class_offset = bytes.len();
    bytes.extend(SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    for value in ["示意图类", "数据", "名称"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::SchematicDiagramName(body) = result.name_object else {
        panic!("应读取示意图名称");
    };
    assert_eq!(body.version, 1);
    assert_eq!(body.strings, ["示意图", "图表", "名称"]);
    assert!(matches!(
        body.diagram_class,
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicClass(class))
            if class.key == 18 && class.strings == ["示意图类", "数据", "名称"]
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17) && refs.contains(18));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    bytes[class_offset..class_offset + 16].copy_from_slice(&SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let err = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_schematic_workspace_name() {
    use mxd2qgz::maps::map_surround::SCHEMATIC_WORKSPACE_NAME_CLASS_ID;
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&SCHEMATIC_WORKSPACE_NAME_CLASS_ID, 17);
    bytes.extend((-1_i16).to_le_bytes());
    for value in ["示意图", "工作区", "名称"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for value in ["地理数据库", "", ""] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend([0; 16]);
    bytes.push(0);
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::SchematicWorkspaceName(body) = result.name_object else {
        panic!("应保留示意图工作空间名称类型");
    };
    assert_eq!(body.key, 17);
    assert_eq!(body.version, -1);
    assert_eq!(body.strings, ["示意图", "工作区", "名称"]);
    assert!(matches!(
        body.workspace,
        WorkspaceNameSlot10_1::WorkspaceName(workspace)
            if workspace.key == 18 && workspace.path == "地理数据库"
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17) && refs.contains(18));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_locator_workspace_name_versions() {
    use mxd2qgz::maps::map_surround::{FILE_NAME_CLASS_ID, LOCATOR_WORKSPACE_NAME_CLASS_ID};

    for version in [-1_i16, 0, 1, 2] {
        let mut bytes = bookmark_header_10_1(&LOCATOR_WORKSPACE_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        bytes.extend(bookmark_string_10_1("定位器"));
        bytes.extend(bookmark_string_10_1("工作空间"));
        if version == 1 {
            bytes.extend(FILE_NAME_CLASS_ID);
            bytes.extend(18_u32.to_le_bytes());
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend([1, 0, 0, 0, b'F', 0, 0, 0]);
        } else {
            bytes.extend([0; 16]);
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::LocatorWorkspaceName {
            version: actual,
            strings,
            source,
        } = result.name_object
        else {
            panic!("应读取定位器工作空间名称");
        };
        assert_eq!(actual, version);
        assert_eq!(strings, ["定位器", "工作空间"]);
        if version == 1 {
            assert!(
                matches!(*source, BookmarkNameEntry10_1::FileName { name_string, .. } if name_string == "F")
            );
        } else {
            assert_eq!(*source, BookmarkNameEntry10_1::Null);
        }
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(17));
        assert_eq!(refs.contains(18), version == 1);

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn feature_bookmark_reads_locator_workspace_v2_ags_connection_name() {
    use mxd2qgz::layers::cache_tile_reader::AGS_SERVER_CONNECTION_NAME;
    use mxd2qgz::maps::map_surround::LOCATOR_WORKSPACE_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&LOCATOR_WORKSPACE_NAME_CLASS_ID, 17);
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("定位器"));
    bytes.extend(bookmark_string_10_1("工作空间"));
    let source_offset = bytes.len();
    bytes.extend(AGS_SERVER_CONNECTION_NAME);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("服务连接"));
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object,
        BookmarkNameEntry10_1::LocatorWorkspaceName { version: 2, source, .. }
            if matches!(source.as_ref(), BookmarkNameEntry10_1::AgsServerConnectionName(connection)
                if connection.extra_string.as_deref() == Some("服务连接"))
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17) && refs.contains(18));

    // AGSServerConnection 本身的 CLSID 与可持久化连接名称不同。
    let live_connection_class = [
        0xd0, 0xef, 0x9d, 0xb4, 0xc0, 0x85, 0xf4, 0x46, 0x91, 0x8b, 0x1f, 0xb7, 0xe0, 0x2a, 0x8c,
        0x70,
    ];
    bytes[source_offset..source_offset + 16].copy_from_slice(&live_connection_class);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn locator_workspace_reads_uid_in_iunknown_slot() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::LOCATOR_WORKSPACE_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&LOCATOR_WORKSPACE_NAME_CLASS_ID, 17);
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("定位器"));
    bytes.extend(bookmark_string_10_1("工作空间"));
    bytes.extend(bookmark_entry_10_1(&UID_CLASS_ID, 18));
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(0);
    bytes.extend([0; 16]);
    bytes.extend(29_i32.to_le_bytes());
    let uid_end = bytes.len();
    bytes.extend(bookmark_string_10_1("书签"));

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        bookmark.name_object,
        BookmarkNameEntry10_1::LocatorWorkspaceName { source, .. }
            if matches!(source.as_ref(), BookmarkNameEntry10_1::LocatorWorkspaceUid(uid)
                if uid.key == 18 && uid.value_18 == 29)
    ));
    assert_eq!(bookmark.name, "书签");
    assert_eq!(reader.position(), bytes.len());

    let mut reader = Reader::new(&bytes[..uid_end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn locator_workspace_reads_property_set_in_iunknown_slot() {
    use mxd2qgz::maps::map_surround::LOCATOR_WORKSPACE_NAME_CLASS_ID;
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&LOCATOR_WORKSPACE_NAME_CLASS_ID, 17);
    let version_offset = bytes.len();
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("定位器"));
    bytes.extend(bookmark_string_10_1("工作空间"));
    let source_offset = bytes.len();
    bytes.extend(bookmark_entry_10_1(&PROPERTY_SET_CLASS_ID, 18));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        bookmark.name_object,
        BookmarkNameEntry10_1::LocatorWorkspaceName { source, .. }
            if matches!(source.as_ref(), BookmarkNameEntry10_1::LocatorWorkspaceProperties(_))
    ));
    assert_eq!(bookmark.name, "书签");
    assert_eq!(reader.position(), bytes.len());
    assert!(refs.contains(18));

    let mut reference = bytes.clone();
    reference[source_offset..source_offset + 16].copy_from_slice(&TABLE_NAME_CLASS_ID);
    reference.drain(source_offset + 20..source_offset + 26);
    let mut prior = RefTable10_1::new();
    let definition = bookmark_entry_10_1(&PROPERTY_SET_CLASS_ID, 18);
    mxd2qgz::storage::object_refs::read_object_entry_10_1(
        &mut Reader::new(&definition),
        &mut prior,
    )
    .unwrap();
    for version in [1_i16, 2] {
        reference[version_offset..version_offset + 2].copy_from_slice(&version.to_le_bytes());
        let mut reader = Reader::new(&reference);
        let mut refs = prior.clone();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs);
        if version == 2 {
            assert!(matches!(
                result.unwrap().name_object,
                BookmarkNameEntry10_1::LocatorWorkspaceName { source, .. }
                    if matches!(*source, BookmarkNameEntry10_1::BackReference {
                        class_id: PROPERTY_SET_CLASS_ID, key: 18,
                    })
            ));
            assert_eq!(reader.position(), reference.len());
        } else {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, prior);
        }
    }

    bytes[version_offset..version_offset + 2].copy_from_slice(&1_i16.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_locator_name_with_workspace() {
    use mxd2qgz::maps::map_surround::{LOCATOR_NAME_CLASS_ID, LOCATOR_WORKSPACE_NAME_CLASS_ID};

    let mut bytes = bookmark_header_10_1(&LOCATOR_NAME_CLASS_ID, 17);
    let version_offset = bytes.len();
    bytes.extend((-1_i16).to_le_bytes());
    for value in ["定位器", "名称", "路径", "说明"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend(LOCATOR_WORKSPACE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("定位器"));
    bytes.extend(bookmark_string_10_1("工作区"));
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::LocatorName {
        version,
        strings,
        source,
    } = result.name_object
    else {
        panic!("应读取定位器名称");
    };
    assert_eq!(version, -1);
    assert_eq!(strings, ["定位器", "名称", "路径", "说明"]);
    assert!(matches!(
        *source,
        BookmarkNameEntry10_1::LocatorWorkspaceName { version: 1, strings, source }
            if strings == ["定位器", "工作区"] && *source == BookmarkNameEntry10_1::Null
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17) && refs.contains(18));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    bytes[version_offset..version_offset + 2].copy_from_slice(&2_i16.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let err = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_gp_data_type_name_versioned_uid_slots() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::GP_DATA_TYPE_NAME_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for (version, base_version) in [(1_i16, 1_i16), (2, 2), (2, 3), (1, 3)] {
        let mut bytes = bookmark_header_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        bytes.extend(base_version.to_le_bytes());
        for value in [b'a', b'b', b'c', b'd'] {
            bytes.extend([1, 0, 0, 0, value, 0, 0, 0]);
        }
        if base_version < 2 {
            bytes.extend([1, 0, 0, 0, b'e', 0, 0, 0]);
        }
        let mut uid_is_new = true;
        for present in [base_version == 3, version < 2] {
            if present {
                bytes.extend(UID_CLASS_ID);
                bytes.extend(18_u32.to_le_bytes());
                if uid_is_new {
                    bytes.extend(1_u16.to_le_bytes());
                    bytes.extend([0; 17]);
                    bytes.extend(9_i32.to_le_bytes());
                    uid_is_new = false;
                }
            }
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpDataTypeName(body) = result.name_object else {
            panic!("应读取 GPDataTypeName");
        };
        assert_eq!((body.version, body.base_version), (version, base_version));
        assert_eq!(body.strings, ["a", "b", "c", "d"]);
        assert_eq!(
            body.legacy_string.as_deref(),
            (base_version < 2).then_some("e")
        );
        assert_eq!(body.base_uid.is_some(), base_version == 3);
        assert_eq!(body.legacy_uid.is_some(), version < 2);
        if let Some(uid) = body.base_uid.as_ref().or(body.legacy_uid.as_ref()) {
            assert_eq!(uid.body.as_ref().unwrap().value_18, 9);
        }
        if version < 2 && base_version == 3 {
            assert!(matches!(
                body.legacy_uid.unwrap().entry,
                ObjectEntry10_1::BackReference { key: 18, .. }
            ));
        }
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(17));
        assert_eq!(refs.contains(18), !uid_is_new);

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn feature_bookmark_reads_model_environment_manager_versions() {
    use mxd2qgz::maps::map_surround::{
        GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, GP_ENVIRONMENT_CLASS_ID,
        GP_ENVIRONMENT_MANAGER_CLASS_ID, MD_PROCESS_CLASS_ID,
    };

    for version in 0_u16..=9 {
        let mut bytes = bookmark_header_10_1(&GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&MD_PROCESS_CLASS_ID, 18));
        bytes.extend(2_i16.to_le_bytes());
        bytes.extend([0; 36]);
        let environment_offset = bytes.len();
        bytes.extend(bookmark_entry_10_1(&GP_ENVIRONMENT_MANAGER_CLASS_ID, 19));
        bytes.extend(version.to_le_bytes());
        if version >= 2 {
            bytes.extend([1, 0, 2, 0, 3, 0, 4, 0]);
        }
        if version >= 3 {
            bytes.extend(5_i16.to_le_bytes());
        }
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_ENVIRONMENT_CLASS_ID, 20));
        let item_version = version.min(8);
        bytes.extend(item_version.to_le_bytes());
        bytes.extend([0; 40]);
        for present in [item_version < 3, item_version >= 2] {
            if present {
                bytes.extend([0; 4]);
            }
        }
        if item_version >= 4 {
            bytes.extend([0; 16]);
        }
        if item_version >= 5 {
            bytes.extend(57_i32.to_le_bytes());
        }
        if item_version >= 6 {
            bytes.extend([9; 16]);
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend([1, 0, 0, 0, b'z', 0, 0, 0]);
        }
        if item_version >= 7 {
            bytes.extend([0; 4]);
        }
        if item_version >= 8 {
            bytes.extend(61_i16.to_le_bytes());
        }
        bytes.extend(bookmark_entry_10_1(&GP_ENVIRONMENT_CLASS_ID, 20));
        if version >= 4 {
            bytes.extend(0_i32.to_le_bytes());
        }
        if version >= 5 {
            bytes.extend(29_u32.to_le_bytes());
        }
        if version >= 6 {
            bytes.extend([1, 0, 0, 0, b'a', 0, 0, 0, 0, 0, 0, 0]);
        }
        if version >= 7 {
            bytes.extend([6, 0, 7, 0]);
            if version == 7 {
                bytes.extend(8_i16.to_le_bytes());
            }
            bytes.extend(39_i32.to_le_bytes());
        }
        if version >= 9 {
            bytes.extend(9_i16.to_le_bytes());
        }
        let title_offset = bytes.len();
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpDragDropObjectName { source, .. } = result.name_object else {
            panic!("应读取拖放名称");
        };
        let BookmarkNameEntry10_1::MdProcess(process) = *source else {
            panic!("应读取模型进程");
        };
        let environment = process.environment.unwrap().body.unwrap();
        assert_eq!(environment.version, version);
        assert_eq!(environment.environments.0, 2);
        let [
            BookmarkNameEntry10_1::GpEnvironment(item),
            BookmarkNameEntry10_1::BackReference { key: 20, .. },
        ] = environment.environments.1.as_slice()
        else {
            panic!("应读取环境对象和回引");
        };
        assert_eq!(item.version, item_version);
        assert_eq!(item.v5_long, (item_version >= 5).then_some(57));
        assert_eq!(item.v6_guid, (item_version >= 6).then_some([9; 16]));
        assert_eq!(item.v8_short, (item_version >= 8).then_some(61));
        assert_eq!(environment.v7_long, (version >= 7).then_some(39));
        assert_eq!(environment.legacy_v7_short, (version == 7).then_some(8));
        assert_eq!(environment.v9_short, (version >= 9).then_some(9));
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        if version == 9 {
            use mxd2qgz::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};

            for (registered, wire_class) in [
                (GP_ENVIRONMENT_MANAGER_CLASS_ID, GP_ENVIRONMENT_CLASS_ID),
                (GP_ENVIRONMENT_CLASS_ID, GP_ENVIRONMENT_MANAGER_CLASS_ID),
            ] {
                let mut refs = RefTable10_1::new();
                let header = bookmark_entry_10_1(&registered, 19);
                read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
                let mut bytes_with_ref = bytes[..environment_offset].to_vec();
                bytes_with_ref.extend(bookmark_entry_10_1(&wire_class, 19));
                bytes_with_ref.extend(&bytes[title_offset..end]);
                let mut reader = Reader::new(&bytes_with_ref);
                let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs);
                if registered == GP_ENVIRONMENT_MANAGER_CLASS_ID {
                    let bookmark = result.unwrap();
                    assert_eq!(bookmark.name, "书签");
                    let BookmarkNameEntry10_1::GpDragDropObjectName { source, .. } =
                        bookmark.name_object
                    else {
                        panic!("应读取拖放名称");
                    };
                    let BookmarkNameEntry10_1::MdProcess(process) = *source else {
                        panic!("应读取模型进程");
                    };
                    let environment = process.environment.unwrap();
                    assert_eq!(
                        environment.entry,
                        ObjectEntry10_1::BackReference {
                            class_id: wire_class,
                            key: 19
                        }
                    );
                    assert!(environment.body.is_none());
                    assert_eq!(reader.remaining(), 0);
                } else {
                    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Unsupported);
                    assert_eq!(reader.position(), 0);
                    assert_eq!(refs.len(), 1);
                    assert!(refs.contains(19));
                }
            }
        }
    }
}
