//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_model_parameter_versions() {
    use mxd2qgz::maps::map_surround::{
        DE_FEATURE_DATASET_CLASS_ID, GP_ARC_INFO_ITEM_CHOICE_LIST_CLASS_ID,
        GP_CONTAINER_SCHEMA_CLASS_ID, GP_DRAG_DROP_OBJECT_NAME_CLASS_ID,
        GP_FEATURE_SCHEMA_CLASS_ID, GP_FIELD_CHOICE_LIST_CLASS_ID, GP_RASTER_SCHEMA_CLASS_ID,
        GP_TABLE_SCHEMA_CLASS_ID, GpParameterSchema10_1, MD_PARAMETER_CLASS_ID,
        MD_PROCESS_CLASS_ID,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for (version, schema_class) in (0_i16..=7).map(|v| (v, GP_TABLE_SCHEMA_CLASS_ID)).chain([
        (7, GP_FEATURE_SCHEMA_CLASS_ID),
        (7, GP_RASTER_SCHEMA_CLASS_ID),
        (7, GP_CONTAINER_SCHEMA_CLASS_ID),
    ]) {
        let feature = schema_class == GP_FEATURE_SCHEMA_CLASS_ID;
        let mut bytes = bookmark_header_10_1(&GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&MD_PROCESS_CLASS_ID, 18));
        bytes.extend([0; 34]);
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&MD_PARAMETER_CLASS_ID, 19));
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 0, 0, b'n', 0, 0, 0, 0, 0, 0, 0]);
        bytes.extend(13_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(17_i32.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([1, 0, 0, 0, b'd', 0, 0, 0]);
        bytes.extend([0; 34]);
        bytes.extend([8; 16]);
        bytes.extend([0; 4]);
        if version >= 2 {
            bytes.extend(23_i32.to_le_bytes());
        }
        for since in [3, 4] {
            if version >= since {
                bytes.extend((since as i16).to_le_bytes());
            }
        }
        if version >= 5 {
            bytes.extend([0; 4]);
            let class_id = if version == 5 {
                GP_ARC_INFO_ITEM_CHOICE_LIST_CLASS_ID
            } else {
                GP_FIELD_CHOICE_LIST_CLASS_ID
            };
            bytes.extend(bookmark_entry_10_1(&class_id, 20));
            bytes.extend(1_i16.to_le_bytes());
        }
        if version >= 6 {
            bytes.extend(6_i16.to_le_bytes());
        }
        if version >= 7 {
            bytes.extend(bookmark_entry_10_1(&schema_class, 22));
            bytes.extend([1, 0, 1, 0, 2, 0, 3, 0]);
            if schema_class == GP_CONTAINER_SCHEMA_CLASS_ID {
                bytes.extend(3_i32.to_le_bytes());
            } else {
                bytes.extend(41_i32.to_le_bytes());
            }
            if feature {
                for value in [42_i32, 43, 44, 45] {
                    bytes.extend(value.to_le_bytes());
                }
            }
            if schema_class == GP_RASTER_SCHEMA_CLASS_ID {
                bytes.extend([9; 8]);
                for value in [47_i32, 48, 49] {
                    bytes.extend(value.to_le_bytes());
                }
            }
            bytes.extend([0; 16]);
            if schema_class == GP_CONTAINER_SCHEMA_CLASS_ID {
                let child = bookmark_entry_10_1(&DE_FEATURE_DATASET_CLASS_ID, 23);
                bytes.extend(&child);
                bytes.extend([1, 0, 1, 0]);
                bytes.extend([0; 8]);
                for name in ["目录", "容器子项", "标题"] {
                    bytes.extend(bookmark_string_10_1(name));
                }
                bytes.extend([0; 54]);
                bytes.extend(&child);
            }
            if feature {
                bytes.extend(46_i32.to_le_bytes());
                bytes.extend([0; 16]);
            }
        }
        bytes.push(1);
        bytes.extend(bookmark_entry_10_1(&MD_PARAMETER_CLASS_ID, 19));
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
        let parameter = process.parameters[0].body.as_deref().unwrap();
        assert_eq!(parameter.base_version, version);
        assert_eq!(parameter.names, ["n", ""]);
        assert_eq!(parameter.first_long, 13);
        assert_eq!(parameter.second_long, 17);
        assert_eq!(parameter.dependencies, ["d"]);
        assert_eq!(parameter.guid, [8; 16]);
        assert_eq!(parameter.v2_long, (version >= 2).then_some(23));
        assert_eq!(
            parameter
                .choice_list
                .as_ref()
                .and_then(|slot| slot.body.as_deref())
                .copied(),
            (version >= 5).then_some(1)
        );
        let schema = parameter
            .schema
            .as_ref()
            .and_then(|slot| slot.body.as_deref());
        match schema {
            Some(GpParameterSchema10_1::Table(body)) if version == 7 && !feature => {
                assert_eq!((body.base_shorts, body.raw_long), ([2, 3], 41));
            }
            Some(GpParameterSchema10_1::Feature {
                base_shorts,
                raw_longs,
                trailing_long,
                envelope,
                ..
            }) if feature => {
                assert_eq!(
                    (*base_shorts, *raw_longs, *trailing_long),
                    ([2, 3], [41, 42, 43, 44, 45], 46)
                );
                assert!(matches!(
                    envelope,
                    mxd2qgz::maps::map_surround::BookmarkEnvelopeEntry10_1::Null
                ));
            }
            Some(GpParameterSchema10_1::Raster {
                first_long,
                raw_eight_bytes,
                trailing_longs,
                ..
            }) if schema_class == GP_RASTER_SCHEMA_CLASS_ID => {
                assert_eq!(
                    (*first_long, *raw_eight_bytes, *trailing_longs),
                    (41, [9; 8], [47, 48, 49])
                );
            }
            Some(GpParameterSchema10_1::Container {
                raw_child_count,
                children,
                ..
            }) if schema_class == GP_CONTAINER_SCHEMA_CLASS_ID => {
                assert_eq!(*raw_child_count, 3);
                assert_eq!(children[0].entry, ObjectEntry10_1::Null);
                assert!(children[1].body.is_some());
                assert!(matches!(
                    children[2].entry,
                    ObjectEntry10_1::BackReference { key: 23, .. }
                ));
                assert!(children[2].body.is_none());
            }
            None if version < 7 => {}
            _ => panic!("应读取对应版本的参数模式"),
        }
        assert_eq!(parameter.trailing_byte, 1);
        assert!(matches!(
            process.parameters[1].entry,
            ObjectEntry10_1::BackReference { key: 19, .. }
        ));
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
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
fn feature_bookmark_reads_drag_drop_model_process_value_versions() {
    use mxd2qgz::maps::map_surround::{
        GP_DATA_TYPE_NAME_CLASS_ID, GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, GP_LONG_CLASS_ID,
        GP_MESSAGE_CLASS_ID, GP_MESSAGES_CLASS_ID, GP_TOOL_NAME_CLASS_ID, GpCodedValue10_1,
        GpMessageEntry10_1, MD_PROCESS_CLASS_ID,
    };

    for version in [-1_i16, 0, 1, 2, 3, 4] {
        let mut bytes = bookmark_header_10_1(&GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&MD_PROCESS_CLASS_ID, 18));
        bytes.extend(version.to_le_bytes());
        bytes.extend(3_i16.to_le_bytes());
        bytes.extend(7_i32.to_le_bytes());
        bytes.extend([1, 0, 0, 0, b'm', 0, 0, 0]);
        bytes.extend([1, 0, 2, 0, 3, 0]);
        bytes.extend(bookmark_entry_10_1(&GP_MESSAGES_CLASS_ID, 20));
        let message_list_version = if version < 3 { 2_i16 } else { 3 };
        bytes.extend(message_list_version.to_le_bytes());
        if message_list_version == 2 {
            bytes.extend((-6_i32).to_le_bytes());
        }
        let message_count = if version == 4 { 4_i32 } else { 2 };
        bytes.extend(message_count.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_MESSAGE_CLASS_ID, 21));
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(51_i32.to_le_bytes());
        bytes.extend(42_i32.to_le_bytes());
        bytes.extend([1, 0, 0, 0, b'd', 0, 0, 0]);
        bytes.extend(bookmark_entry_10_1(&GP_MESSAGE_CLASS_ID, 21));
        if version == 4 {
            bytes.extend(bookmark_entry_10_1(&GP_MESSAGES_CLASS_ID, 23));
            bytes.extend(3_i16.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(bookmark_entry_10_1(&GP_MESSAGE_CLASS_ID, 21));
            bytes.extend(bookmark_entry_10_1(&GP_MESSAGES_CLASS_ID, 23));
        }
        bytes.extend(4_i16.to_le_bytes());
        if version == 4 {
            bytes.extend(bookmark_entry_10_1(&GP_TOOL_NAME_CLASS_ID, 22));
            bytes.extend(2_i16.to_le_bytes());
            for value in [b'a', b'b', b'c', b'd'] {
                bytes.extend([1, 0, 0, 0, value, 0, 0, 0]);
            }
            bytes.extend([0; 4 + 16 + 16 + 4]);
        } else if version == 3 {
            bytes.extend(bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 22));
            bytes.extend(2_i16.to_le_bytes());
            bytes.extend(2_i16.to_le_bytes());
            bytes.extend([0; 4 * 4]);
        } else {
            bytes.extend([0; 16]);
        }
        let parameter_count_offset = bytes.len();
        bytes.extend((-1_i32).to_le_bytes());
        if version >= 2 {
            bytes.extend([0; 16]);
        }
        if version == 4 {
            bytes.extend(1_i32.to_le_bytes());
        }
        if version >= 3 {
            bytes.extend(bookmark_entry_10_1(&GP_LONG_CLASS_ID, 19));
            bytes.extend([1, 0, 1, 0, 7, 0]);
            bytes.extend(29_i32.to_le_bytes());
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpDragDropObjectName { source, .. } = result.name_object else {
            panic!("应读取拖放对象名称");
        };
        let BookmarkNameEntry10_1::MdProcess(process) = *source else {
            panic!("应读取模型进程");
        };
        assert_eq!(
            (process.version, process.base_version, process.base_long),
            (version, 3, 7)
        );
        assert_eq!(process.base_name, "m");
        assert_eq!(process.base_shorts, [1, 2, 3]);
        let messages = process.messages.as_ref().unwrap().body.as_ref().unwrap();
        assert_eq!(messages.version, message_list_version);
        assert_eq!(
            messages.legacy_long,
            (message_list_version == 2).then_some(-6)
        );
        assert_eq!(messages.raw_count, message_count);
        let Some(GpMessageEntry10_1::Message(message)) = messages.messages[0].body.as_deref()
        else {
            panic!("应读取普通消息");
        };
        if version == 4 {
            let Some(GpMessageEntry10_1::List(nested)) = messages.messages[2].body.as_deref()
            else {
                panic!("应读取嵌套消息列表");
            };
            assert_eq!(nested.raw_count, 1);
            assert!(matches!(
                nested.messages[0].entry,
                mxd2qgz::storage::object_refs::ObjectEntry10_1::BackReference { key: 21, .. }
            ));
            assert!(matches!(
                messages.messages[3].entry,
                mxd2qgz::storage::object_refs::ObjectEntry10_1::BackReference { key: 23, .. }
            ));
        }
        assert_eq!(
            (message.version, message.raw_type, message.code),
            (1, 51, 42)
        );
        assert_eq!(message.description, "d");
        assert!(matches!(
            messages.messages[1].entry,
            mxd2qgz::storage::object_refs::ObjectEntry10_1::BackReference { key: 21, .. }
        ));
        assert_eq!(process.base_v3_short, Some(4));
        if version == 4 {
            let BookmarkNameEntry10_1::GpToolName(tool) = process.tool_name else {
                panic!("应读取模型进程的工具名称");
            };
            assert_eq!(tool.strings, ["a", "b", "c", "d"]);
        } else if version == 3 {
            assert!(matches!(process.tool_name,
                BookmarkNameEntry10_1::GpDataTypeName(name) if name.version == 2));
        } else {
            assert!(matches!(process.tool_name, BookmarkNameEntry10_1::Null));
        }
        assert_eq!(process.raw_parameter_count, -1);
        assert_eq!(process.raw_value_count, (version == 4).then_some(1));
        if version >= 3 {
            assert_eq!(
                process.values[0].body.as_ref().unwrap().value,
                GpCodedValue10_1::Long(29)
            );
        } else {
            assert!(process.values.is_empty());
        }
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        // 原生参数循环拒绝空 IMdParameter，即便 LoadObject 成功。
        bytes.splice(
            parameter_count_offset..parameter_count_offset + 4,
            1_i32.to_le_bytes().into_iter().chain([0; 16]),
        );
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_drag_drop_name_with_iunknown() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::GP_DRAG_DROP_OBJECT_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(bookmark_entry_10_1(&UID_CLASS_ID, 18));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 17]);
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object,
        BookmarkNameEntry10_1::GpDragDropObjectName { version: 1, source }
            if matches!(*source, BookmarkNameEntry10_1::LocatorWorkspaceUid(_))
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(18));
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_gp_server_tool_name_versions() {
    use mxd2qgz::maps::map_surround::{
        GP_SERVER_TOOL_NAME_CLASS_ID, GP_SERVER_TOOLBOX_NAME_CLASS_ID,
    };

    for version in [0_i16, 1, 2] {
        let mut bytes = bookmark_header_10_1(&GP_SERVER_TOOL_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        for value in b"abcd" {
            bytes.extend([1, 0, 0, 0, *value, 0, 0, 0]);
        }
        bytes.extend((-7_i32).to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_SERVER_TOOLBOX_NAME_CLASS_ID, 18));
        bytes.extend([1, 0, 1, 0, 0, 0, b's', 0, 0, 0]);
        bytes.extend([0; 16]);
        bytes.extend(9_i32.to_le_bytes());
        for value in b"efghi" {
            bytes.extend([1, 0, 0, 0, *value, 0, 0, 0]);
        }
        bytes.extend((-3_i16).to_le_bytes());
        bytes.extend([1, 0, 0, 0, b'j', 0, 0, 0]);
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpServerToolName(body) = result.name_object else {
            panic!("应读取服务器工具名称");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.strings, ["a", "b", "c", "d"]);
        assert_eq!(body.connection_strings, ["e", "f", "g", "h", "i"]);
        assert_eq!(
            (body.raw_long, body.trailing_long, body.trailing_short),
            (-7, 9, -3)
        );
        assert_eq!(body.trailing_string, "j");
        assert!(
            matches!(body.source, BookmarkNameEntry10_1::GpServerToolboxName { name, .. } if name == "s")
        );
        assert!(body.uid.body.is_none());
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(18));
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
fn feature_bookmark_reads_gp_server_toolbox_name_versions() {
    use mxd2qgz::maps::map_surround::GP_SERVER_TOOLBOX_NAME_CLASS_ID;

    for version in [0_i16, 1, 2, 3] {
        let mut bytes = bookmark_header_10_1(&GP_SERVER_TOOLBOX_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 0, 0, b's', 0, 0, 0]);
        let strings = ["a", "b", "c", "示例", "e"];
        if version >= 2 {
            for text in strings {
                bytes.extend(bookmark_string_10_1(text));
            }
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        assert!(matches!(
            result.name_object,
            BookmarkNameEntry10_1::GpServerToolboxName { version: found, name, connection_strings }
                if found == version && name == "s"
                    && connection_strings == (version >= 2).then(|| strings.map(String::from))
        ));
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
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
fn feature_bookmark_reads_gp_python_toolbox_workspace_reference() {
    use mxd2qgz::maps::map_surround::{GP_PYTHON_TOOLBOX_NAME_CLASS_ID, GP_TOOL_NAME_CLASS_ID};
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;
    use mxd2qgz::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};

    let definition = bookmark_entry_10_1(&WORKSPACE_NAME_CLASS_ID, 18);
    let mut initial_refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&definition), &mut initial_refs).unwrap();
    let mut bytes = bookmark_header_10_1(&GP_PYTHON_TOOLBOX_NAME_CLASS_ID, 17);
    bytes.extend([1, 0, 1, 0, 0, 0, b'p', 0, 0, 0]);
    let workspace_offset = bytes.len();
    bytes.extend(bookmark_entry_10_1(&GP_TOOL_NAME_CLASS_ID, 18));
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = initial_refs.clone();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::GpPythonToolboxName {
        version,
        name,
        workspace,
    } = result.name_object
    else {
        panic!("应读取 Python 工具箱名称");
    };
    assert_eq!((version, name.as_str()), (1, "p"));
    assert!(matches!(
        workspace.entry,
        ObjectEntry10_1::BackReference { key: 18, .. }
    ));
    assert!(workspace.body.is_none());
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = initial_refs.clone();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, initial_refs);
    }
    bytes[workspace_offset..workspace_offset + 16].copy_from_slice(&WORKSPACE_NAME_CLASS_ID);
    let mut refs = RefTable10_1::new();
    let wrong = bookmark_entry_10_1(&GP_TOOL_NAME_CLASS_ID, 18);
    read_object_entry_10_1(&mut Reader::new(&wrong), &mut refs).unwrap();
    let saved_refs = refs.clone();
    let mut reader = Reader::new(&bytes);
    let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, saved_refs);
}

#[test]
fn feature_bookmark_reads_gp_toolbox_name_versions() {
    use mxd2qgz::maps::map_surround::{GP_TOOL_NAME_CLASS_ID, GP_TOOLBOX_NAME_CLASS_ID};
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    for version in [0_i16, 1, 2, 3] {
        let mut bytes = bookmark_header_10_1(&GP_TOOLBOX_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 0, 0, b't', 0, 0, 0]);
        if version >= 2 {
            bytes.extend(2_i32.to_le_bytes());
        }
        if version < 3 {
            bytes.extend([1, 0, 0, 0, b'p', 0, 0, 0]);
        }
        let workspace_offset = bytes.len();
        bytes.extend(bookmark_entry_10_1(&WORKSPACE_NAME_CLASS_ID, 18));
        bytes.extend((-1_i16).to_le_bytes());
        for text in ["W", "P", "T"] {
            bytes.extend(bookmark_string_10_1(text));
        }
        bytes.extend([0; 17]);
        bytes.extend(13_i32.to_le_bytes());
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpToolboxName(body) = result.name_object else {
            panic!("应读取工具箱名称");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.name, "t");
        assert_eq!(body.raw_kind, (version >= 2).then_some(2));
        assert_eq!(body.legacy_path.as_deref(), (version < 3).then_some("p"));
        assert_eq!(body.workspace.body.unwrap().path, "W");
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        bytes[workspace_offset..workspace_offset + 16].copy_from_slice(&GP_TOOL_NAME_CLASS_ID);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert_eq!(
            read_feature_bookmark_10_1(&mut reader, 1024, &mut refs)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::Unsupported,
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_gp_tool_name_versions() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::{GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID, GP_TOOL_NAME_CLASS_ID};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for version in [0_i16, 1, 2, 3] {
        let mut bytes = bookmark_header_10_1(&GP_TOOL_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        for value in [b'a', b'b', b'c', b'd'] {
            bytes.extend([1, 0, 0, 0, value, 0, 0, 0]);
        }
        bytes.extend((-7_i32).to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID, 18));
        bytes.extend([1, 0, 1, 0, 0, 0, b't', 0, 0, 0]);
        bytes.extend(bookmark_entry_10_1(&UID_CLASS_ID, 19));
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([0; 17]);
        bytes.extend(0_i32.to_le_bytes());
        if version < 2 {
            bytes.extend(bookmark_entry_10_1(&UID_CLASS_ID, 19));
            bytes.extend([0; 16]);
        }
        bytes.extend(9_i32.to_le_bytes());
        if version >= 3 {
            bytes.extend(bookmark_string_10_1("尾串"));
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpToolName(body) = result.name_object else {
            panic!("应读取工具名称");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.strings, ["a", "b", "c", "d"]);
        assert_eq!((body.raw_long, body.trailing_long), (-7, 9));
        assert_eq!(
            body.trailing_string.as_deref(),
            (version >= 3).then_some("尾串")
        );
        assert!(
            matches!(body.source, BookmarkNameEntry10_1::GpInMemoryToolboxName { name, .. } if name == "t")
        );
        assert!(body.uid.body.is_some());
        if version < 2 {
            let [first, second] = body.legacy_uids.unwrap();
            assert!(matches!(
                first.entry,
                ObjectEntry10_1::BackReference { key: 19, .. }
            ));
            assert_eq!(second.entry, ObjectEntry10_1::Null);
        } else {
            assert!(body.legacy_uids.is_none());
        }
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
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
fn feature_bookmark_reads_geo_data_type_name_versions() {
    use mxd2qgz::maps::map_surround::{
        GP_DATA_TYPE_NAME_CLASS_ID, GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, GP_NUMERIC_DOMAIN_CLASS_ID,
        GP_SA_GEO_DATA_DOMAIN_CLASS_ID, GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID, GpSaGeoDataTypeName10_1,
        GpTopoDomain10_1,
    };

    for version in [0_i16, 1, 2] {
        let mut bytes = bookmark_header_10_1(&GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID, 18));
        bytes.extend(version.to_le_bytes());
        let slot_offset = bytes.len();
        if version == 2 {
            bytes.extend(bookmark_entry_10_1(&GP_SA_GEO_DATA_DOMAIN_CLASS_ID, 19));
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend([0; 14]);
            bytes.extend(bookmark_string_10_1("域"));
        } else {
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend(bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 19));
            bytes.extend([2, 0, 2, 0]);
            bytes.extend([0; 16]);
            bytes.extend(bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 19));
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpMultiValueTypeName { element_type, .. } = result.name_object
        else {
            panic!("应读取多值类型名称");
        };
        let BookmarkNameEntry10_1::GpSaGeoDataTypeName {
            version: read_version,
            body,
        } = *element_type
        else {
            panic!("应读取地理数据类型名称");
        };
        assert_eq!(read_version, version);
        match *body {
            GpSaGeoDataTypeName10_1::Domain(slot) if version == 2 => assert!(matches!(
                slot.body.as_deref(),
                Some(GpTopoDomain10_1::SaGeoData(domain)) if domain.trailing_string == "域"
            )),
            GpSaGeoDataTypeName10_1::LegacyMembers {
                raw_count: 2,
                members,
            } if version < 2 => {
                assert!(matches!(
                    members.as_slice(),
                    [
                        BookmarkNameEntry10_1::GpDataTypeName(_),
                        BookmarkNameEntry10_1::BackReference { key: 19, .. },
                    ]
                ));
            }
            _ => panic!("地理数据类型名称体与版本不符"),
        }
        assert_eq!(reader.position(), end);
        assert!(refs.contains(19));
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        if version == 2 {
            bytes[slot_offset..slot_offset + 16].copy_from_slice(&GP_NUMERIC_DOMAIN_CLASS_ID);
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn feature_bookmark_reads_gp_multi_value_type_name() {
    use mxd2qgz::maps::map_surround::{
        FILE_NAME_CLASS_ID, GP_DATA_TYPE_NAME_CLASS_ID, GP_MULTI_VALUE_TYPE_NAME_CLASS_ID,
    };

    let mut bytes = bookmark_header_10_1(&GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    let child_offset = bytes.len();
    bytes.extend(GP_DATA_TYPE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend([1, 0, 0, 0, b'g', 0, 0, 0].repeat(4));
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object,
        BookmarkNameEntry10_1::GpMultiValueTypeName { version: 1, element_type }
            if matches!(element_type.as_ref(), BookmarkNameEntry10_1::GpDataTypeName(body)
                if body.strings == ["g", "g", "g", "g"])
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

    let mut wrong_class = bytes[..child_offset].to_vec();
    wrong_class.extend(FILE_NAME_CLASS_ID);
    wrong_class.extend(18_u32.to_le_bytes());
    wrong_class.extend(1_i16.to_le_bytes());
    wrong_class.extend([1, 0, 0, 0, b'f', 0, 0, 0]);
    wrong_class.extend(bookmark_string_10_1("书签"));
    let mut reader = Reader::new(&wrong_class);
    let mut refs = RefTable10_1::new();
    let err = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_gp_function_name_versions_and_nested_slot() {
    use mxd2qgz::maps::map_surround::{
        GP_FUNCTION_NAME_CLASS_ID, GP_MULTI_VALUE_TYPE_NAME_CLASS_ID,
    };

    for version in [1_i16, 2, 3, 4] {
        let mut bytes = if version == 4 {
            let mut nested = bookmark_header_10_1(&GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, 17);
            nested.extend(1_i16.to_le_bytes());
            nested.extend(GP_FUNCTION_NAME_CLASS_ID);
            nested.extend(18_u32.to_le_bytes());
            nested
        } else {
            bookmark_header_10_1(&GP_FUNCTION_NAME_CLASS_ID, 17)
        };
        bytes.extend(version.to_le_bytes());
        bytes.extend(2_i16.to_le_bytes());
        bytes.extend([1, 0, 0, 0, b'g', 0, 0, 0].repeat(4));
        if version < 2 {
            bytes.extend([0; 16]);
        }
        if version >= 3 {
            bytes.extend(123_u32.to_le_bytes());
            bytes.extend([1, 0, 0, 0, b't', 0, 0, 0]);
            bytes.extend((-7_i32).to_le_bytes());
        }
        if version >= 4 {
            bytes.extend(42_u32.to_le_bytes());
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let name = match result.name_object {
            BookmarkNameEntry10_1::GpMultiValueTypeName { element_type, .. } => {
                assert_eq!(version, 4);
                assert!(refs.contains(18));
                *element_type
            }
            direct => direct,
        };
        let BookmarkNameEntry10_1::GpFunctionName(body) = name else {
            panic!("应读取 GPFunctionName");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.base.strings, ["g", "g", "g", "g"]);
        assert_eq!(body.legacy_uid.is_some(), version < 2);
        assert_eq!(
            body.v3_fields,
            (version >= 3).then_some((123, "t".into(), -7))
        );
        assert_eq!(body.v4_value, (version >= 4).then_some(42));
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
}

#[test]
fn feature_bookmark_reads_gp_sa_topo_features_type_name() {
    use mxd2qgz::maps::map_surround::{
        GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
    };

    for version in [2_i16, 3, 4] {
        let mut bytes = bookmark_header_10_1(&GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        if version < 4 {
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend([0; 16]);
            bytes.extend(bookmark_string_10_1("拓扑"));
            bytes.extend((-9_i32).to_le_bytes());
            if version == 3 {
                bytes.extend([0; 16]);
            }
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpMultiValueTypeName { element_type, .. } = result.name_object
        else {
            panic!("应读取多值类型名称");
        };
        let BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(body) = *element_type else {
            panic!("应读取拓扑要素类型名称");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.legacy_count, (version < 4).then_some(1));
        assert_eq!(body.legacy_entries.len(), usize::from(version < 4));
        if let Some(entry) = body.legacy_entries.first() {
            assert_eq!(entry.data_type, BookmarkNameEntry10_1::Null);
            assert_eq!(entry.string, "拓扑");
            assert_eq!(entry.value, -9);
            assert_eq!(entry.uid.is_some(), version == 3);
        }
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
}
