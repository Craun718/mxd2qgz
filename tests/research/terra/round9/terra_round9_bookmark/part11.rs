//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_xml_index_with_reused_tags() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GpCodedValue10_1, GpCodedValueBody10_1, XML_INDEX_CLASS_ID, XML_INDEX_TAGS_CLASS_ID,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let tags = bookmark_entry_10_1(&XML_INDEX_TAGS_CLASS_ID, 20);
    let mut payload = vec![0; 20];
    payload.extend(42_u32.to_le_bytes());
    payload.extend(&tags);
    payload.extend([1, 0, 1, 0, 0, 0]);
    payload.extend(0_i32.to_le_bytes());
    payload.extend(&tags);
    payload.extend(0_u32.to_le_bytes());
    assert_legacy_topo_coded_value(
        XML_INDEX_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::XmlIndex {
            first: String::new(),
            fields: RuleSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            raw_long: 42,
            tags: Box::new([
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: XML_INDEX_TAGS_CLASS_ID,
                        key: 20,
                    },
                    body: Some(Box::new(GpCodedValueBody10_1 {
                        version: 1,
                        base_version: 1,
                        base_short: 0,
                        value: GpCodedValue10_1::XmlIndexTags {
                            raw_count: 0,
                            tags: vec![],
                        },
                    })),
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::BackReference {
                        class_id: XML_INDEX_TAGS_CLASS_ID,
                        key: 20,
                    },
                    body: None,
                },
            ]),
            second: String::new(),
        },
    );
}

#[test]
fn feature_bookmark_reads_cad_dataset_and_workspace_chain() {
    use mxd2qgz::layers::feature_layer::{
        DatasetNameEntry10_1, FEATURE_CLASS_NAME_CLASS_ID, FeatureClassNameNested10_1,
    };
    use mxd2qgz::objects::dataset_name::{FEATURE_DATASET_NAME_CLASS_ID, WorkspaceNameSlot10_1};
    use mxd2qgz::objects::dataset_name_more::DatasetNameMoreBody10_1;
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    const EMPTY_STRING: [u8; 6] = [2, 0, 0, 0, 0, 0];
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(FEATURE_CLASS_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(EMPTY_STRING.repeat(4));
    bytes.extend([0; 8]);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(FEATURE_DATASET_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(EMPTY_STRING.repeat(4));
    bytes.push(1);
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'C', 0, 0, 0]);
    bytes.extend(EMPTY_STRING.repeat(2));
    bytes.extend([0; 16]);
    bytes.extend([0; 5]);
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'B', 0, 0, 0]);
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::FeatureClassName(feature) = bookmark.name_object else {
        panic!("缺少 CAD 要素类名称");
    };
    let FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(dataset)) =
        feature.nested
    else {
        panic!("缺少嵌套数据集名称");
    };
    let DatasetNameMoreBody10_1::FeatureDataset(dataset) = *dataset else {
        panic!("缺少 FeatureDatasetName");
    };
    assert_eq!(dataset.key, 18);
    assert!(
        matches!(dataset.workspace, WorkspaceNameSlot10_1::WorkspaceName(w) if w.key == 19 && w.stop.is_none())
    );
    assert_eq!(feature.version1_selector, Some(0));
    assert_eq!(bookmark.name, "B");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17) && refs.contains(18) && refs.contains(19));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_native_bound_feature_class_name() {
    // Map.dll 10.1 的 Save 输出，底层为带键的 SystemCore ObjectStream。
    let mut bytes = vec![
        0x01, 0x00, 0x2a, 0x00, 0x00, 0x00, 0xd0, 0x46, 0x88, 0x19, 0x42, 0xca, 0xd1, 0x11, 0xaa,
        0x7c, 0x00, 0xc0, 0x4f, 0xa3, 0x3a, 0x15, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(
        matches!(bookmark.name_object, BookmarkNameEntry10_1::FeatureClassName(body) if body.key == 0)
    );
    assert!(bookmark.name.is_empty());
    assert!(refs.contains(0));
    assert_eq!(reader.position(), end);
}

#[test]
fn feature_bookmark_reads_native_feature_query_name() {
    // Map.dll 与 GdbCore.dll 10.1 经 SystemCore ObjectStream 的实际输出。
    let mut bytes = vec![
        0x01, 0x00, 0x2a, 0x00, 0x00, 0x00, 0xd9, 0xa5, 0xca, 0x81, 0xc5, 0x90, 0xd3, 0x11, 0x9f,
        0x7b, 0x00, 0xc0, 0x4f, 0x6b, 0xc8, 0x86, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00,
        0x00, 0x00, 0x00,
    ];
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(bookmark.raw_int32, 42);
    assert!(matches!(
        bookmark.name_object,
        BookmarkNameEntry10_1::FeatureQueryName(_)
    ));
    assert!(bookmark.name.is_empty());
    assert!(refs.contains(0));
    assert_eq!(reader.position(), end);
}

#[test]
fn feature_bookmark_reads_native_fgdb_feature_class_name() {
    // Map.dll 和 FileGDB.dll 10.1 的带键对象流输出。
    let mut bytes = vec![
        0x01, 0x00, 0x2a, 0x00, 0x00, 0x00, 0x86, 0x00, 0xe1, 0x75, 0x26, 0x42, 0xac, 0x42, 0xaf,
        0xec, 0xcb, 0xb9, 0xb7, 0x48, 0xf8, 0x47, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x02, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(bookmark.raw_int32, 42);
    let BookmarkNameEntry10_1::FeatureClassName(body) = bookmark.name_object else {
        panic!("缺少 FileGDB 要素类名称");
    };
    assert_eq!(body.key, 0);
    assert_eq!(body.fgdb_wrapper.unwrap().version, 1);
    assert!(bookmark.name.is_empty());
    assert!(refs.contains(0));
    assert_eq!(reader.position(), end);
}

#[test]
fn feature_bookmark_reads_all_ims_service_name_versions() {
    use mxd2qgz::maps::map_surround::IMS_SERVICE_NAME_CLASS_ID;
    use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};

    for version in 0..=7 {
        let mut bytes = bookmark_header_10_1(&IMS_SERVICE_NAME_CLASS_ID, 17);
        bytes.extend(ims_service_name_body(version));
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::ImsServiceName(body) = bookmark.name_object else {
            panic!("应读取 IMSServiceName v{version}");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.strings, ["服务".to_string(), "地址".to_string()]);
        assert_eq!(body.raw_long, 7);
        assert_eq!(
            body.version_two_string.as_deref(),
            (version >= 2).then_some("用户")
        );
        assert_eq!(
            body.version_two_variant,
            (version >= 2).then_some(PropertyValueObjectStream10_1::Inline(
                PropertyValue10_1::Raw4(11_i32.to_le_bytes())
            ))
        );
        assert_eq!(body.version_three_long, (version >= 3).then_some(12));
        assert_eq!(body.version_four_short, (version >= 4).then_some(13));
        assert_eq!(body.version_five_short, (version >= 5).then_some(14));
        assert_eq!(body.version_six_long, (version >= 6).then_some(15));
        assert_eq!(bookmark.name, "书签");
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

    let mut bytes = bookmark_header_10_1(&IMS_SERVICE_NAME_CLASS_ID, 17);
    bytes.extend(ims_service_name_body(8));
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut empty = bookmark_header_10_1(&IMS_SERVICE_NAME_CLASS_ID, 20);
    empty.extend(0_i16.to_le_bytes());
    empty.extend(bookmark_bstr_string_10_1(""));
    empty.extend(bookmark_bstr_string_10_1(""));
    empty.extend(0_i32.to_le_bytes());
    empty.extend(bookmark_string_10_1("空串"));
    let empty_end = empty.len();
    empty.push(0xa5);
    let mut reader = Reader::new(&empty);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::ImsServiceName(body) = bookmark.name_object else {
        panic!("应读取空字符串 IMSServiceName");
    };
    assert_eq!(body.strings, [String::new(), String::new()]);
    assert_eq!(bookmark.name, "空串");
    assert_eq!(reader.position(), empty_end);
}

#[test]
fn feature_bookmark_reads_all_ims_metadata_service_name_versions() {
    use mxd2qgz::maps::map_surround::IMS_METADATA_SERVICE_NAME_CLASS_ID;

    for version in 0..=15 {
        let mut bytes = bookmark_header_10_1(&IMS_METADATA_SERVICE_NAME_CLASS_ID, 17);
        bytes.extend(ims_metadata_service_name_body(version, &[0; 16]));
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let bookmark = read_feature_bookmark_10_1(&mut reader, 2048, &mut refs).unwrap();
        let BookmarkNameEntry10_1::ImsMetadataServiceName(body) = bookmark.name_object else {
            panic!("应读取 IMSMetadataServiceName v{version}");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.strings, ["元数据".to_string(), "地址".to_string()]);
        assert_eq!(body.raw_long, 21);
        assert_eq!(body.version_three_long, (version >= 3).then_some(23));
        assert_eq!(body.version_four_short, (version >= 4).then_some(24));
        assert_eq!(body.version_five_short, (version >= 5).then_some(25));
        assert_eq!(
            body.version_six_strings,
            (version >= 6).then(|| ["六A".to_string(), "六B".to_string(), "六C".to_string()])
        );
        assert_eq!(
            body.version_seven_obsolete_strings,
            (version >= 7).then(|| ["obsolete".to_string(), "o".to_string(), "b".to_string()])
        );
        assert_eq!(body.version_nine_shorts, (version >= 9).then_some([91, 92]));
        assert_eq!(body.version_nine_long, (version >= 9).then_some(93));
        assert!(body.version_ten_envelope.is_some() == (version >= 10));
        assert_eq!(body.version_eleven_flag, (version >= 11).then_some(0x7f));
        assert_eq!(body.version_twelve_long, (version >= 12).then_some(94));
        assert_eq!(
            body.version_thirteen_string.as_deref(),
            (version >= 13).then_some("十三")
        );
        assert_eq!(body.version_fourteen_long, (version >= 14).then_some(95));
        assert_eq!(bookmark.name, "书签");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(17));

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 2048, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }

    let mut bytes = bookmark_header_10_1(&IMS_METADATA_SERVICE_NAME_CLASS_ID, 17);
    bytes.extend(ims_metadata_service_name_body(16, &[0; 16]));
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_feature_bookmark_10_1(&mut reader, 2048, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_ims_metadata_service_name_envelope() {
    use mxd2qgz::maps::map_surround::IMS_METADATA_SERVICE_NAME_CLASS_ID;
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut envelope = ENVELOPE_CLASS_ID.to_vec();
    envelope.extend(18_u32.to_le_bytes());
    envelope.extend(1_u16.to_le_bytes());
    for value in [1.5_f64, 2.5, 3.5, 4.5] {
        envelope.extend(value.to_le_bytes());
    }

    let mut bytes = bookmark_header_10_1(&IMS_METADATA_SERVICE_NAME_CLASS_ID, 17);
    bytes.extend(ims_metadata_service_name_body(10, &envelope));
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 2048, &mut refs).unwrap();
    let BookmarkNameEntry10_1::ImsMetadataServiceName(body) = bookmark.name_object else {
        panic!("应读取 IMSMetadataServiceName");
    };
    let envelope = body.version_ten_envelope.unwrap();
    assert!(matches!(
        envelope.entry,
        ObjectEntry10_1::NewObject {
            class_id: ENVELOPE_CLASS_ID,
            key: 18
        }
    ));
    assert_eq!(envelope.body.as_ref().unwrap().coords, [1.5, 2.5, 3.5, 4.5]);
    assert_eq!(reader.position(), end);
    assert!([17, 18].into_iter().all(|key| refs.contains(key)));

    let mut backref = bookmark_header_10_1(&IMS_METADATA_SERVICE_NAME_CLASS_ID, 19);
    let mut envelope_backref = ENVELOPE_CLASS_ID.to_vec();
    envelope_backref.extend(18_u32.to_le_bytes());
    backref.extend(ims_metadata_service_name_body(10, &envelope_backref));
    backref.extend(bookmark_string_10_1("回引"));
    let backref_end = backref.len();
    backref.push(0x5a);
    let mut reader = Reader::new(&backref);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 2048, &mut refs).unwrap();
    let BookmarkNameEntry10_1::ImsMetadataServiceName(body) = bookmark.name_object else {
        panic!("应读取回引 Envelope 的 IMSMetadataServiceName");
    };
    let envelope = body.version_ten_envelope.unwrap();
    assert!(matches!(
        envelope.entry,
        ObjectEntry10_1::BackReference {
            class_id: ENVELOPE_CLASS_ID,
            key: 18
        }
    ));
    assert!(envelope.body.is_none());
    assert_eq!(reader.position(), backref_end);
    assert!(refs.contains(19));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 2048, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let class_offset = bookmark_header_10_1(&IMS_METADATA_SERVICE_NAME_CLASS_ID, 17).len()
        + ims_metadata_service_name_body(10, &[]).len();
    let mut unknown = bytes.clone();
    unknown[class_offset..class_offset + 16].fill(0xaa);
    let mut reader = Reader::new(&unknown);
    let mut refs = RefTable10_1::new();
    let error = read_feature_bookmark_10_1(&mut reader, 2048, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}
