//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::{
    layers::{
        feature_layer::FGDB_FEATURE_CLASS_NAME_CLASS_ID,
        raster_dataset_name::{RASTER_BAND_NAME_CLASS_ID, RASTER_CATALOG_NAME_CLASS_ID},
    },
    maps::{
        map_surround::{BookmarkNameEntry10_1, read_feature_bookmark_10_1},
        standalone_table::{
            FGDB_TABLE_NAME_CLASS_ID, OBJECT_CLASS_NAME_CLASS_ID, TABLE_NAME_CLASS_ID,
        },
    },
    objects::{
        dataset_name::WorkspaceNameSlot10_1,
        dataset_name_more::{
            DatasetNameMoreBody10_1, DatasetNameMoreSlot10_1, FEATURE_QUERY_NAME_CLASS_ID,
            MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID, QUERY_TABLE_NAME_CLASS_ID,
            REL_QUERY_TABLE_NAME_CLASS_ID, RELATIONSHIP_CLASS_NAME_CLASS_ID,
            RelationshipClassTail10_1, SCHEMATIC_DATASET_NAME_CLASS_ID,
            SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID, SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID,
            TABLE_QUERY_NAME_CLASS_ID, UnknownSlot10_1,
        },
        workspace_name::WorkspaceNameEntry10_1,
    },
    storage::object_refs::RefTable10_1,
    stream::reader::Reader,
};

pub(super) const BOOKMARK_EMPTY_STRING: [u8; 6] = [2, 0, 0, 0, 0, 0];

pub(super) fn bookmark_string_10_1(text: &str) -> Vec<u8> {
    let mut bytes = ((text.encode_utf16().count() * 2 + 2) as u32)
        .to_le_bytes()
        .to_vec();
    for unit in text.encode_utf16() {
        bytes.extend(unit.to_le_bytes());
    }
    bytes.extend(0_u16.to_le_bytes());
    bytes
}

pub(super) fn bookmark_bstr_string_10_1(text: &str) -> Vec<u8> {
    let units = text.encode_utf16().count() as u32;
    let mut bytes = units.to_le_bytes().to_vec();
    if units != 0 {
        for unit in text.encode_utf16() {
            bytes.extend(unit.to_le_bytes());
        }
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes
}

pub(super) fn bookmark_entry_10_1(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

pub(super) fn bookmark_header_10_1(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(class_id);
    bytes.extend(key.to_le_bytes());
    bytes
}

pub(super) fn relationship_class_body_10_1(selector: u16, tail: &[u8]) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    for text in ["源类", "目标类", "关系类"] {
        bytes.extend(bookmark_string_10_1(text));
    }
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend((-9_i32).to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(selector.to_le_bytes());
    bytes.extend(tail);
    bytes
}

pub(super) fn feature_class_endpoint_body_10_1() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(BOOKMARK_EMPTY_STRING.repeat(4));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 16]);
    bytes
}

pub(super) fn memory_relationship_prefix_10_1() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    for text in ["内存关系", "源类", "关系类"] {
        bytes.extend(bookmark_string_10_1(text));
    }
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend((-4_i32).to_le_bytes());
    bytes.extend(5_u16.to_le_bytes());
    bytes.extend(6_u16.to_le_bytes());
    bytes
}

pub(super) fn memory_relationship_class_body_10_1(slot_a: &[u8], slot_b: &[u8]) -> Vec<u8> {
    let mut bytes = memory_relationship_prefix_10_1();
    bytes.extend(slot_a);
    bytes.extend(slot_b);
    for text in ["正向", "反向", "OID", "OriginID"] {
        bytes.extend(bookmark_string_10_1(text));
    }
    bytes
}

pub(super) fn assert_bookmark_read_error(
    input: &[u8],
    existing: &RefTable10_1,
    expected_kind: Option<std::io::ErrorKind>,
) {
    let mut reader = Reader::new(input);
    let mut refs = existing.clone();
    let error = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap_err();
    if let Some(expected) = expected_kind {
        assert_eq!(error.kind(), expected);
    }
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, *existing);
}

pub(super) fn fixture(workspace: &[u8]) -> Vec<u8> {
    fixture_for(TABLE_NAME_CLASS_ID, workspace)
}

pub(super) fn fixture_for(class_id: [u8; 16], workspace: &[u8]) -> Vec<u8> {
    let mut b = 1u16.to_le_bytes().to_vec();
    b.extend(42i32.to_le_bytes());
    b.extend(class_id);
    b.extend(17u32.to_le_bytes());
    b.extend(1u16.to_le_bytes());
    for _ in 0..3 {
        b.extend(2u32.to_le_bytes());
        b.extend([0, 0]);
    }
    b.extend(workspace);
    b.extend(2u32.to_le_bytes());
    b.extend([0, 0]);
    b
}

pub(super) fn assert_legacy_topo_version_only_domain(
    class_id: [u8; 16],
    expected: mxd2qgz::maps::map_surround::GpTopoDomain10_1,
) {
    assert_legacy_topo_version_only_domain_with_max(class_id, expected, 1);
}

pub(super) fn assert_legacy_topo_version_only_domain_with_max(
    class_id: [u8; 16],
    expected: mxd2qgz::maps::map_surround::GpTopoDomain10_1,
    max_version: i16,
) {
    use mxd2qgz::maps::map_surround::GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(class_id);
    bytes.extend(18_u32.to_le_bytes());
    let version_offset = bytes.len();
    bytes.extend((-1_i16).to_le_bytes());
    bytes.extend(bookmark_string_10_1("拓扑"));
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(body) = result.name_object else {
        panic!("应读取拓扑要素类型名称");
    };
    let entry = &body.legacy_entries[0];
    assert_eq!(
        entry.legacy_domain.as_ref().unwrap().body.as_deref(),
        Some(&expected),
    );
    assert_eq!(entry.string, "拓扑");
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
    bytes[version_offset..version_offset + 2].copy_from_slice(&(max_version + 1).to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

pub(super) fn assert_legacy_topo_long_list_domain(
    class_id: [u8; 16],
    expected: impl Fn(i32, Vec<i32>) -> mxd2qgz::maps::map_surround::GpTopoDomain10_1,
) {
    use mxd2qgz::maps::map_surround::GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID;

    for count in [-2_i32, 2] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(class_id);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(count.to_le_bytes());
        let values = if count > 0 { vec![-7_i32, 9] } else { vec![] };
        for value in &values {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(bookmark_string_10_1("拓扑"));
        bytes.extend(7_i32.to_le_bytes());
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(body) = result.name_object else {
            panic!("应读取拓扑要素类型名称");
        };
        assert_eq!(
            body.legacy_entries[0]
                .legacy_domain
                .as_ref()
                .unwrap()
                .body
                .as_deref(),
            Some(&expected(count, values)),
        );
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

pub(super) fn assert_legacy_topo_coded_value(
    class_id: [u8; 16],
    version: u16,
    payload: &[u8],
    expected: mxd2qgz::maps::map_surround::GpCodedValue10_1,
) {
    use mxd2qgz::maps::map_surround::{
        GP_CODED_VALUE_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(bookmark_entry_10_1(&GP_CODED_VALUE_DOMAIN_CLASS_ID, 18));
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(bookmark_entry_10_1(&class_id, 19));
    let version_offset = bytes.len();
    bytes.extend(version.to_le_bytes());
    bytes.extend([1, 0, 7, 0]);
    bytes.extend(payload);
    bytes.extend(bookmark_entry_10_1(&class_id, 19));
    bytes.extend(bookmark_string_10_1("拓扑"));
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(body) = result.name_object else {
        panic!("应读取拓扑要素类型名称");
    };
    let domain = body.legacy_entries[0].legacy_domain.as_ref().unwrap();
    let Some(GpTopoDomain10_1::CodedValue(domain)) = domain.body.as_deref() else {
        panic!("应读取编码值域");
    };
    let value = domain.values[0].body.as_deref().unwrap();
    assert_eq!(
        (value.version, value.base_version, value.base_short),
        (version, 1, 7)
    );
    assert_eq!(value.value, expected);
    assert_eq!(
        domain.values[1].entry,
        ObjectEntry10_1::BackReference { class_id, key: 19 }
    );
    assert!(domain.values[1].body.is_none());
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    use mxd2qgz::maps::map_surround::GP_NA_HIERARCHY_SETTINGS_CLASS_ID;
    let invalid_version: u16 = if class_id == GP_NA_HIERARCHY_SETTINGS_CLASS_ID {
        0
    } else {
        0x7fff
    };
    bytes[version_offset..version_offset + 2].copy_from_slice(&invalid_version.to_le_bytes());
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

pub(super) fn ims_padded_i4(value: i32) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    bytes.extend(value.to_le_bytes());
    bytes
}

pub(super) fn ims_service_name_body(version: i16) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend(bookmark_bstr_string_10_1("服务"));
    bytes.extend(bookmark_bstr_string_10_1("地址"));
    bytes.extend(7_i32.to_le_bytes());
    if version >= 2 {
        bytes.extend(bookmark_bstr_string_10_1("用户"));
        bytes.extend(ims_padded_i4(11));
    }
    if version >= 3 {
        bytes.extend(12_i32.to_le_bytes());
    }
    if version >= 4 {
        bytes.extend(13_u16.to_le_bytes());
    }
    if version >= 5 {
        bytes.extend(14_u16.to_le_bytes());
    }
    if version >= 6 {
        bytes.extend(15_i32.to_le_bytes());
    }
    bytes
}

pub(super) fn ims_metadata_service_name_body(version: i16, envelope: &[u8]) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend(bookmark_bstr_string_10_1("元数据"));
    bytes.extend(bookmark_bstr_string_10_1("地址"));
    bytes.extend(21_i32.to_le_bytes());
    if version >= 2 {
        bytes.extend(bookmark_bstr_string_10_1("用户"));
        bytes.extend(ims_padded_i4(22));
    }
    if version >= 3 {
        bytes.extend(23_i32.to_le_bytes());
    }
    if version >= 4 {
        bytes.extend(24_u16.to_le_bytes());
    }
    if version >= 5 {
        bytes.extend(25_u16.to_le_bytes());
    }
    if version >= 6 {
        for text in ["六A", "六B", "六C"] {
            bytes.extend(bookmark_bstr_string_10_1(text));
        }
    }
    if version >= 7 {
        for text in ["obsolete", "o", "b"] {
            bytes.extend(bookmark_bstr_string_10_1(text));
        }
    }
    if version >= 8 {
        for text in ["八A", "八B", "八C"] {
            bytes.extend(bookmark_bstr_string_10_1(text));
        }
    }
    if version >= 9 {
        for text in ["九A", "九B", "九C", "九D", "九E", "九F"] {
            bytes.extend(bookmark_bstr_string_10_1(text));
        }
        bytes.extend(91_u16.to_le_bytes());
        bytes.extend(92_u16.to_le_bytes());
        bytes.extend(93_i32.to_le_bytes());
    }
    if version >= 10 {
        bytes.extend(envelope);
    }
    if version >= 11 {
        bytes.push(0x7f);
    }
    if version >= 12 {
        bytes.extend(94_i32.to_le_bytes());
    }
    if version >= 13 {
        bytes.extend(bookmark_bstr_string_10_1("十三"));
    }
    if version >= 14 {
        bytes.extend(95_i32.to_le_bytes());
    }
    bytes
}
