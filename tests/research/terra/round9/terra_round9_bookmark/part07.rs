//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_legacy_topo_coverage_domains() {
    use mxd2qgz::maps::map_surround::{
        GP_COVERAGE_DOMAIN_CLASS_ID, GP_COVERAGE_FEATURE_CLASS_DOMAIN_CLASS_ID,
        GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpCoverageFeatureClassDomain10_1, GpTopoDomain10_1,
    };

    for nested in [false, true] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        if nested {
            bytes.extend(GP_COVERAGE_DOMAIN_CLASS_ID);
            bytes.extend(18_u32.to_le_bytes());
            bytes.extend(1_i16.to_le_bytes());
        }
        bytes.extend(GP_COVERAGE_FEATURE_CLASS_DOMAIN_CLASS_ID);
        bytes.extend((if nested { 19_u32 } else { 18 }).to_le_bytes());
        let version = if nested { 2_i16 } else { 1 };
        bytes.extend(version.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend((-7_i32).to_le_bytes());
        if nested {
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(9_i32.to_le_bytes());
        }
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
        let domain = body.legacy_entries[0]
            .legacy_domain
            .as_ref()
            .unwrap()
            .body
            .as_deref();
        let feature_class = match domain {
            Some(GpTopoDomain10_1::Coverage {
                version: 1,
                feature_class,
            }) if nested => feature_class.body.as_deref().unwrap(),
            Some(GpTopoDomain10_1::CoverageFeatureClass(body)) if !nested => body,
            _ => panic!("应读取对应的 Coverage 域"),
        };
        assert_eq!(
            *feature_class,
            GpCoverageFeatureClassDomain10_1 {
                version,
                long_list: (1, vec![-7]),
                v2_tail: nested.then_some((3, 9)),
            }
        );
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(17) && refs.contains(18));
        assert_eq!(refs.contains(19), nested);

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
fn feature_bookmark_reads_legacy_topo_composite_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_COMPOSITE_DOMAIN_CLASS_ID, GP_DATA_ELEMENT_DOMAIN_CLASS_ID,
        GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(GP_COMPOSITE_DOMAIN_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(GP_DATA_ELEMENT_DOMAIN_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("数据元素"));
    bytes.extend(GP_DATA_ELEMENT_DOMAIN_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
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
    let Some(GpTopoDomain10_1::Composite {
        version: 1,
        raw_count: 2,
        domains,
    }) = body.legacy_entries[0]
        .legacy_domain
        .as_ref()
        .unwrap()
        .body
        .as_deref()
    else {
        panic!("应读取组合域");
    };
    let [first, second] = domains.as_slice() else {
        panic!("应读取两个子域");
    };
    assert_eq!(
        first.body.as_deref(),
        Some(&GpTopoDomain10_1::DataElement {
            version: 1,
            raw_count: 1,
            strings: vec!["数据元素".into()],
        })
    );
    assert!(matches!(
        second.entry,
        ObjectEntry10_1::BackReference { key: 19, .. }
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!([17, 18, 19].into_iter().all(|key| refs.contains(key)));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_legacy_topo_field_info_and_coded_value_domains() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::{
        GP_AREAL_UNIT_CLASS_ID, GP_BOOLEAN_CLASS_ID, GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID,
        GP_DATE_CLASS_ID, GP_DOUBLE_CLASS_ID, GP_ENCRYPTED_STRING_CLASS_ID,
        GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID, GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID,
        GP_LINEAR_UNIT_CLASS_ID, GP_MULTI_VALUE_CLASS_ID, GP_MULTI_VALUE_TYPE_NAME_CLASS_ID,
        GP_RANDOM_NUMBER_GENERATOR_CLASS_ID, GP_VALUE_TABLE_CLASS_ID, GP_VARIANT_CLASS_ID,
    };
    use mxd2qgz::maps::map_surround::{
        GP_CODED_VALUE_DOMAIN_CLASS_ID, GP_DATA_TYPE_NAME_CLASS_ID, GP_FIELD_INFO_DOMAIN_CLASS_ID,
        GP_FUNCTION_NAME_CLASS_ID, GP_LONG_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
        GP_STRING_CLASS_ID, GP_VALUE_TABLE_TYPE_NAME_CLASS_ID, GpCodedValue10_1, GpTopoDomain10_1,
    };
    use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for type_class in [
        None,
        Some(GP_FUNCTION_NAME_CLASS_ID),
        Some(GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID),
        Some(GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID),
        Some(GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID),
        Some(GP_DATA_TYPE_NAME_CLASS_ID),
        Some(GP_MULTI_VALUE_TYPE_NAME_CLASS_ID),
        Some(GP_VALUE_TABLE_TYPE_NAME_CLASS_ID),
        Some(GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID),
    ] {
        let nested = type_class.is_some();
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        if nested {
            bytes.extend(GP_FIELD_INFO_DOMAIN_CLASS_ID);
            bytes.extend(18_u32.to_le_bytes());
            bytes.extend(1_i16.to_le_bytes());
        }
        bytes.extend(GP_CODED_VALUE_DOMAIN_CLASS_ID);
        bytes.extend((if nested { 19_u32 } else { 18 }).to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(bookmark_string_10_1("标签"));
        bytes.extend(17_i32.to_le_bytes());
        for (class, key) in [(GP_STRING_CLASS_ID, 20_u32), (GP_LONG_CLASS_ID, 21)] {
            bytes.extend(class);
            bytes.extend(key.to_le_bytes());
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend(7_u16.to_le_bytes());
            if class == GP_STRING_CLASS_ID {
                bytes.extend(bookmark_string_10_1("值"));
            } else {
                bytes.extend((-7_i32).to_le_bytes());
            }
        }
        bytes.extend(GP_LONG_CLASS_ID);
        bytes.extend(21_u32.to_le_bytes());
        for (class_id, key, payload) in [
            (
                GP_DOUBLE_CLASS_ID,
                22_u32,
                (-0.0_f64).to_le_bytes().to_vec(),
            ),
            (GP_BOOLEAN_CLASS_ID, 23, 0xffff_u16.to_le_bytes().to_vec()),
            (
                GP_DATE_CLASS_ID,
                24,
                [
                    7_u16.to_le_bytes().as_slice(),
                    &[0; 14],
                    &45000.5_f64.to_le_bytes(),
                ]
                .concat(),
            ),
            (
                GP_LINEAR_UNIT_CLASS_ID,
                25,
                [(-2.5_f64).to_le_bytes().as_slice(), &(-1_i32).to_le_bytes()].concat(),
            ),
            (
                GP_VARIANT_CLASS_ID,
                26,
                [
                    3_u16.to_le_bytes().as_slice(),
                    &[0; 14],
                    &42_i32.to_le_bytes(),
                ]
                .concat(),
            ),
            (
                GP_AREAL_UNIT_CLASS_ID,
                27,
                [(3.25_f64).to_le_bytes().as_slice(), &(-2_i32).to_le_bytes()].concat(),
            ),
        ] {
            bytes.extend(class_id);
            bytes.extend(key.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(payload);
        }
        bytes.extend(GP_VARIANT_CLASS_ID);
        bytes.extend(26_u32.to_le_bytes());
        bytes.extend(GP_AREAL_UNIT_CLASS_ID);
        bytes.extend(27_u32.to_le_bytes());
        bytes.extend(GP_ENCRYPTED_STRING_CLASS_ID);
        bytes.extend(28_u32.to_le_bytes());
        let encrypted_version_offset = bytes.len();
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(7_u16.to_le_bytes());
        bytes.extend(bookmark_string_10_1("synthetic-persisted-value"));
        bytes.extend(GP_ENCRYPTED_STRING_CLASS_ID);
        bytes.extend(28_u32.to_le_bytes());
        bytes.extend(GP_RANDOM_NUMBER_GENERATOR_CLASS_ID);
        bytes.extend(29_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(7_u16.to_le_bytes());
        bytes.extend((-79_i32).to_le_bytes());
        bytes.extend((-9_i32).to_le_bytes());
        bytes.extend(GP_RANDOM_NUMBER_GENERATOR_CLASS_ID);
        bytes.extend(29_u32.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_MULTI_VALUE_CLASS_ID, 30));
        bytes.extend([1, 0, 1, 0, 7, 0]);
        let type_offset = bytes.len();
        if let Some(class_id) = type_class {
            bytes.extend(bookmark_entry_10_1(&class_id, 32));
            if class_id == GP_MULTI_VALUE_TYPE_NAME_CLASS_ID {
                bytes.extend(1_i16.to_le_bytes());
                bytes.extend(bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 34));
                bytes.extend(2_i16.to_le_bytes());
                bytes.extend(2_i16.to_le_bytes());
                bytes.extend([0; 16]);
            } else if class_id == GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID {
                bytes.extend(1_i16.to_le_bytes());
                for text in ["名称", "显示名", "说明", "类别"] {
                    bytes.extend(bookmark_string_10_1(text));
                }
                bytes.extend(bookmark_entry_10_1(&UID_CLASS_ID, 34));
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend([0; 17]);
                bytes.extend(0_i32.to_le_bytes());
            } else if class_id == GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID {
                bytes.extend(1_i16.to_le_bytes());
                bytes.extend(2_i32.to_le_bytes());
                bytes.extend(bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 34));
                bytes.extend([2, 0, 2, 0]);
                bytes.extend([0; 16]);
                bytes.extend(bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 34));
            } else if class_id == GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID {
                bytes.extend(1_i16.to_le_bytes());
                bytes.extend([1, 0, 0, 0, b't', 0, 0, 0]);
            } else if class_id == GP_FUNCTION_NAME_CLASS_ID {
                bytes.extend(2_i16.to_le_bytes());
                bytes.extend(2_i16.to_le_bytes());
                bytes.extend([0; 16]);
            } else if class_id == GP_DATA_TYPE_NAME_CLASS_ID {
                bytes.extend(2_i16.to_le_bytes());
                bytes.extend(2_i16.to_le_bytes());
                bytes.extend([0; 16]);
            } else if class_id == GP_VALUE_TABLE_TYPE_NAME_CLASS_ID {
                bytes.extend(3_i16.to_le_bytes());
                bytes.extend(0_i32.to_le_bytes());
            } else {
                bytes.extend(4_i16.to_le_bytes());
            }
        } else {
            bytes.extend([0; 16]);
        }
        let type_end = bytes.len();
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_LONG_CLASS_ID, 21));
        bytes.extend(bookmark_entry_10_1(&GP_MULTI_VALUE_CLASS_ID, 31));
        bytes.extend([1, 0, 1, 0, 7, 0]);
        if let Some(class_id) = type_class {
            bytes.extend(bookmark_entry_10_1(&class_id, 32));
        } else {
            bytes.extend([0; 16]);
        }
        bytes.extend((-1_i32).to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_VALUE_TABLE_CLASS_ID, 33));
        bytes.extend([1, 0, 1, 0, 7, 0]);
        bytes.extend(2_i32.to_le_bytes());
        let column_type = type_class.filter(|id| {
            !matches!(
                *id,
                GP_FUNCTION_NAME_CLASS_ID | GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID
            )
        });
        if let Some(class_id) = column_type {
            bytes.extend(bookmark_entry_10_1(&class_id, 32));
        } else {
            bytes.extend([0; 16]);
        }
        bytes.extend([0; 16]);
        let row_count_offset = bytes.len();
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_LONG_CLASS_ID, 21));
        bytes.extend([0; 16]);
        bytes.extend(bookmark_entry_10_1(&GP_MULTI_VALUE_CLASS_ID, 31));
        bytes.extend(bookmark_entry_10_1(&GP_STRING_CLASS_ID, 20));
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
        let domain = body.legacy_entries[0]
            .legacy_domain
            .as_ref()
            .unwrap()
            .body
            .as_deref();
        let coded = match domain {
            Some(GpTopoDomain10_1::FieldInfo {
                version: 1,
                coded_values,
            }) if nested => coded_values.body.as_deref().unwrap(),
            Some(GpTopoDomain10_1::CodedValue(coded)) if !nested => coded,
            _ => panic!("应读取编码值域"),
        };
        assert_eq!(coded.labels, (1, vec!["标签".into()]));
        assert_eq!(coded.raw_value_count, 17);
        let GpCodedValue10_1::ValueTable {
            raw_column_count,
            column_types,
            raw_row_count,
            cells,
        } = &coded.values[16].body.as_ref().unwrap().value
        else {
            panic!("应读取 GP 值表");
        };
        assert_eq!((*raw_column_count, *raw_row_count), (2, 2));
        assert_eq!(column_types[1], BookmarkNameEntry10_1::Null);
        if column_type.is_some() {
            assert!(matches!(
                column_types[0],
                BookmarkNameEntry10_1::BackReference { key: 32, .. }
            ));
        }
        assert!(matches!(
            cells[0].entry,
            ObjectEntry10_1::BackReference { key: 21, .. }
        ));
        assert_eq!(cells[1].entry, ObjectEntry10_1::Null);
        assert!(matches!(
            cells[2].entry,
            ObjectEntry10_1::BackReference { key: 31, .. }
        ));
        assert!(matches!(
            cells[3].entry,
            ObjectEntry10_1::BackReference { key: 20, .. }
        ));
        let GpCodedValue10_1::MultiValue {
            type_name,
            raw_count,
            values,
        } = &coded.values[15].body.as_ref().unwrap().value
        else {
            panic!("应读取 GP 多值对象");
        };
        match type_class {
            Some(GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpInMemoryToolboxName { version: 1, name }
                    if name == "t"
            )),
            Some(GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpGraphDataTableTypeName { version: 1, strings, type_uid }
                    if strings == &["名称", "显示名", "说明", "类别"]
                        && type_uid.body.is_some() && refs.contains(34)
            )),
            Some(GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpCompositeDataTypeName {
                    version: 1, raw_member_count: 2, members
                } if matches!(members.as_slice(), [
                    BookmarkNameEntry10_1::GpDataTypeName(_),
                    BookmarkNameEntry10_1::BackReference {
                        class_id: GP_DATA_TYPE_NAME_CLASS_ID, key: 34
                    }
                ])
            )),
            Some(GP_FUNCTION_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpFunctionName(body) if body.version == 2
            )),
            Some(GP_DATA_TYPE_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpDataTypeName(body) if body.version == 2
            )),
            Some(GP_MULTI_VALUE_TYPE_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpMultiValueTypeName { version: 1, element_type }
                    if matches!(element_type.as_ref(), BookmarkNameEntry10_1::GpDataTypeName(body)
                        if body.version == 2)
            )),
            Some(GP_VALUE_TABLE_TYPE_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpValueTableTypeName { version: 3, columns, .. }
                    if columns.is_empty()
            )),
            Some(GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID) => assert!(matches!(
                type_name.as_ref(),
                BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(body) if body.version == 4
            )),
            None => assert_eq!(type_name.as_ref(), &BookmarkNameEntry10_1::Null),
            _ => unreachable!(),
        }
        assert_eq!(*raw_count, 2);
        assert_eq!(
            values[0].entry,
            ObjectEntry10_1::BackReference {
                class_id: GP_LONG_CLASS_ID,
                key: 21,
            }
        );
        assert_eq!(
            values[1].body.as_ref().unwrap().value,
            GpCodedValue10_1::MultiValue {
                type_name: Box::new(if let Some(class_id) = type_class {
                    BookmarkNameEntry10_1::BackReference { class_id, key: 32 }
                } else {
                    BookmarkNameEntry10_1::Null
                }),
                raw_count: -1,
                values: Vec::new()
            }
        );
        assert_eq!(
            coded.values[13].body.as_ref().unwrap().value,
            GpCodedValue10_1::RandomNumberGenerator {
                seed: -79,
                raw_generator: -9
            }
        );
        assert_eq!(
            coded.values[14].entry,
            ObjectEntry10_1::BackReference {
                class_id: GP_RANDOM_NUMBER_GENERATOR_CLASS_ID,
                key: 29
            }
        );
        assert!(coded.values[14].body.is_none());
        let encrypted = coded.values[11].body.as_ref().unwrap();
        assert_eq!(encrypted.version, 2);
        assert_eq!(
            encrypted.value,
            GpCodedValue10_1::EncryptedString("synthetic-persisted-value".into())
        );
        assert_eq!(
            coded.values[12].entry,
            ObjectEntry10_1::BackReference {
                class_id: GP_ENCRYPTED_STRING_CLASS_ID,
                key: 28,
            }
        );
        assert!(coded.values[12].body.is_none());
        assert_eq!(
            coded.values[6].body.as_ref().unwrap().value,
            GpCodedValue10_1::LinearUnit {
                value_bits: (-2.5_f64).to_bits(),
                unit: -1
            }
        );
        assert_eq!(
            coded.values[7].body.as_ref().unwrap().value,
            GpCodedValue10_1::Variant(Box::new(PropertyValueObjectStream10_1::Inline(
                PropertyValue10_1::Raw4(42_i32.to_le_bytes())
            )))
        );
        assert_eq!(
            coded.values[9].entry,
            ObjectEntry10_1::BackReference {
                class_id: GP_VARIANT_CLASS_ID,
                key: 26,
            }
        );
        assert!(coded.values[9].body.is_none());
        assert_eq!(
            coded.values[8].body.as_ref().unwrap().value,
            GpCodedValue10_1::ArealUnit {
                value_bits: 3.25_f64.to_bits(),
                unit: -2,
            }
        );
        assert_eq!(
            coded.values[10].entry,
            ObjectEntry10_1::BackReference {
                class_id: GP_AREAL_UNIT_CLASS_ID,
                key: 27
            }
        );
        assert!(coded.values[10].body.is_none());
        assert_eq!(
            coded.values[3].body.as_ref().unwrap().value,
            GpCodedValue10_1::DoubleBits((-0.0_f64).to_bits())
        );
        assert_eq!(
            coded.values[4].body.as_ref().unwrap().value,
            GpCodedValue10_1::Boolean(0xffff)
        );
        assert_eq!(
            coded.values[5].body.as_ref().unwrap().value,
            GpCodedValue10_1::Date(Box::new(PropertyValueObjectStream10_1::Inline(
                PropertyValue10_1::Raw8(45000.5_f64.to_le_bytes())
            )))
        );
        assert_eq!(
            coded.values[0].body.as_ref().unwrap().value,
            GpCodedValue10_1::String("值".into())
        );
        assert_eq!(
            coded.values[1].body.as_ref().unwrap().value,
            GpCodedValue10_1::Long(-7)
        );
        assert!(matches!(
            coded.values[2].entry,
            ObjectEntry10_1::BackReference { key: 21, .. }
        ));
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        assert!([17, 18, 20, 21].into_iter().all(|key| refs.contains(key)));
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        for key in [20, 21, 24, 25, 26, 27, 28, 29, 30] {
            let mut wrong_type = bytes.clone();
            wrong_type.splice(
                type_offset..type_end,
                bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, key),
            );
            let mut reader = Reader::new(&wrong_type);
            let mut refs = RefTable10_1::new();
            let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        let mut oversized = bytes.clone();
        oversized[row_count_offset..row_count_offset + 4].copy_from_slice(&i32::MAX.to_le_bytes());
        let mut reader = Reader::new(&oversized);
        let mut refs = RefTable10_1::new();
        assert_eq!(
            read_feature_bookmark_10_1(&mut reader, 1024, &mut refs)
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidData
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());

        bytes[encrypted_version_offset] = 3;
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_object_endpoints_in_legacy_topo_range_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_RANGE_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };
    use mxd2qgz::objects::property_set::{PROPERTY_SET_CLASS_ID, PropertyValueObjectStream10_1};
    use mxd2qgz::stream::variant_stream::{VariantObjectHeader10_1, VariantValue10_1};

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(GP_RANGE_DOMAIN_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(13_u16.to_le_bytes());
    let class_offset = bytes.len();
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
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
    let Some(GpTopoDomain10_1::Range { bounds, .. }) = body.legacy_entries[0]
        .legacy_domain
        .as_ref()
        .unwrap()
        .body
        .as_deref()
    else {
        panic!("应读取范围域");
    };
    assert!(matches!(
        &bounds[0],
        VariantValue10_1::Object {
            value_type: 13,
            header: VariantObjectHeader10_1 { class_id: PROPERTY_SET_CLASS_ID, key: Some(19) },
            body,
        } if matches!(body.as_ref(), PropertyValueObjectStream10_1::Object { key: 19, body, .. }
            if body.count == 0)
    ));
    assert!(matches!(
        bounds[1],
        VariantValue10_1::BackReference {
            value_type: 13,
            class_id: PROPERTY_SET_CLASS_ID,
            key: 19
        }
    ));
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!([17, 18, 19].into_iter().all(|key| refs.contains(key)));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    bytes[class_offset..class_offset + 16].fill(0xaa);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_gp_value_table_type_name_columns() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::{
        GP_DATA_TYPE_NAME_CLASS_ID, GP_VALUE_TABLE_TYPE_NAME_CLASS_ID,
        GP_WORKSPACE_DOMAIN_CLASS_ID, GpTopoDomain10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for version in [1_i16, 2, 3] {
        let mut bytes = bookmark_header_10_1(&GP_VALUE_TABLE_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 18));
        bytes.extend([2, 0, 2, 0]);
        bytes.extend([0; 16]);
        if version < 2 {
            bytes.extend(bookmark_entry_10_1(&GP_WORKSPACE_DOMAIN_CLASS_ID, 19));
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
        }
        bytes.extend(bookmark_string_10_1("列"));
        bytes.extend((-5_i32).to_le_bytes());
        if version > 2 {
            bytes.extend(bookmark_entry_10_1(&UID_CLASS_ID, 20));
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend([0; 17]);
            bytes.extend(9_i32.to_le_bytes());
        }
        bytes.extend(bookmark_string_10_1("表"));
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut table).unwrap();
        let BookmarkNameEntry10_1::GpValueTableTypeName {
            version: actual_version,
            raw_column_count,
            columns,
        } = result.name_object
        else {
            panic!("应读取 GP 值表类型名称");
        };
        assert_eq!((actual_version, raw_column_count), (version, 1));
        let column = &columns[0];
        assert!(matches!(
            column.data_type,
            BookmarkNameEntry10_1::GpDataTypeName(_)
        ));
        assert_eq!((&*column.name, column.raw_long), ("列", -5));
        assert_eq!(column.legacy_domain.is_some(), version < 2);
        if let Some(domain) = &column.legacy_domain {
            assert!(matches!(
                domain.body.as_deref(),
                Some(GpTopoDomain10_1::Workspace { .. })
            ));
        }
        assert_eq!(column.uid.is_some(), version > 2);
        if let Some(uid) = &column.uid {
            assert_eq!(
                uid.entry,
                ObjectEntry10_1::NewObject {
                    class_id: UID_CLASS_ID,
                    key: 20
                }
            );
            assert!(uid.body.is_some());
        }
        assert_eq!(result.name, "表");
        assert_eq!(reader.position(), end);

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut table = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut table).is_err());
            assert_eq!(reader.position(), 0);
            assert!(table.is_empty());
        }
    }
}

#[test]
fn feature_bookmark_reads_gp_point_coded_value() {
    use mxd2qgz::maps::map_surround::{GP_POINT_CLASS_ID, GpCodedValue10_1};

    let (x_bits, y_bits) = ((-0.0_f64).to_bits(), 0x7ff8_0000_0000_0042_u64);
    let payload = [x_bits.to_le_bytes(), y_bits.to_le_bytes()].concat();
    assert_legacy_topo_coded_value(
        GP_POINT_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::Point { x_bits, y_bits },
    );
}

#[test]
fn feature_bookmark_reads_gp_expression_coded_values() {
    use mxd2qgz::maps::map_surround::{
        GP_INFO_EXPRESSION_CLASS_ID, GP_SQL_EXPRESSION_CLASS_ID, GpCodedValue10_1,
    };

    let sql = "类别 = '河流'";
    assert_legacy_topo_coded_value(
        GP_SQL_EXPRESSION_CLASS_ID,
        1,
        &bookmark_string_10_1(sql),
        GpCodedValue10_1::SqlExpression(sql.into()),
    );

    let info = "AREA GT 0";
    assert_legacy_topo_coded_value(
        GP_INFO_EXPRESSION_CLASS_ID,
        1,
        &bookmark_string_10_1(info),
        GpCodedValue10_1::InfoExpression(info.into()),
    );
}

#[test]
fn feature_bookmark_reads_gp_values_with_spatial_references() {
    use mxd2qgz::maps::map_surround::{
        GP_COORDINATE_SYSTEM_CLASS_ID, GP_M_DOMAIN_CLASS_ID, GP_SPATIAL_REFERENCE_CLASS_ID,
        GP_XY_DOMAIN_CLASS_ID, GP_Z_DOMAIN_CLASS_ID, GpCodedValue10_1,
    };
    use mxd2qgz::objects::envelope::SpatialReferenceEntry10_1;

    for (class_id, version, legacy_short) in [
        (GP_COORDINATE_SYSTEM_CLASS_ID, 1, None),
        (GP_XY_DOMAIN_CLASS_ID, 1, None),
        (GP_Z_DOMAIN_CLASS_ID, 1, None),
        (GP_M_DOMAIN_CLASS_ID, 1, None),
        (GP_SPATIAL_REFERENCE_CLASS_ID, 1, None),
        (GP_SPATIAL_REFERENCE_CLASS_ID, 2, Some(0xf123_u16)),
        (GP_SPATIAL_REFERENCE_CLASS_ID, 3, None),
    ] {
        let mut payload = vec![0; 16];
        if let Some(raw) = legacy_short {
            payload.extend(raw.to_le_bytes());
        }
        assert_legacy_topo_coded_value(
            class_id,
            version,
            &payload,
            GpCodedValue10_1::SpatialReference {
                reference: Box::new(SpatialReferenceEntry10_1::Null),
                legacy_short,
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_gp_envelope_and_extent_values() {
    use mxd2qgz::maps::map_surround::{
        BookmarkEnvelopeEntry10_1, GP_ENVELOPE_CLASS_ID, GP_EXTENT_CLASS_ID, GpCodedValue10_1,
    };
    use mxd2qgz::objects::envelope::{ENVELOPE_CLASS_ID, Envelope10_1};

    let coords = [-12.0_f64, -8.0, 11.0, 17.0];
    let mut envelope_bytes = bookmark_entry_10_1(&ENVELOPE_CLASS_ID, 20);
    envelope_bytes.extend(1_u16.to_le_bytes());
    envelope_bytes.extend(coords.into_iter().flat_map(f64::to_le_bytes));

    assert_legacy_topo_coded_value(
        GP_ENVELOPE_CLASS_ID,
        1,
        &envelope_bytes,
        GpCodedValue10_1::Envelope {
            envelope: Box::new(BookmarkEnvelopeEntry10_1::Envelope {
                key: 20,
                body: Envelope10_1 {
                    version: 1,
                    coords,
                    attribute_flags: None,
                    z_domain: None,
                    m_domain: None,
                    spatial_reference: None,
                },
            }),
            raw_mode: None,
        },
    );

    let mode = -3_i32;
    let mut extent_bytes = mode.to_le_bytes().to_vec();
    extent_bytes.extend([0; 16]);
    assert_legacy_topo_coded_value(
        GP_EXTENT_CLASS_ID,
        1,
        &extent_bytes,
        GpCodedValue10_1::Envelope {
            envelope: Box::new(BookmarkEnvelopeEntry10_1::Null),
            raw_mode: Some(mode),
        },
    );
}

#[test]
fn feature_bookmark_reads_gp_cell_size_xy_coded_value() {
    use mxd2qgz::maps::map_surround::{GP_CELL_SIZE_XY_CLASS_ID, GpCodedValue10_1};

    let (x_bits, y_bits) = (4.5_f64.to_bits(), 2.75_f64.to_bits());
    let payload = [x_bits.to_le_bytes(), y_bits.to_le_bytes()].concat();
    assert_legacy_topo_coded_value(
        GP_CELL_SIZE_XY_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::CellSizeXy { x_bits, y_bits },
    );
}

#[test]
fn feature_bookmark_reads_gp_calculator_expression_value() {
    use mxd2qgz::maps::map_surround::{GP_CALCULATOR_EXPRESSION_CLASS_ID, GpCodedValue10_1};

    let expression = "[面积] * 2";
    assert_legacy_topo_coded_value(
        GP_CALCULATOR_EXPRESSION_CLASS_ID,
        1,
        &bookmark_string_10_1(expression),
        GpCodedValue10_1::CalculatorExpression(expression.into()),
    );
}

#[test]
fn feature_bookmark_reads_gp_route_measure_event_properties() {
    use mxd2qgz::maps::map_surround::{
        GP_ROUTE_MEASURE_EVENT_PROPERTIES_CLASS_ID, GpCodedValue10_1,
    };

    let strings = ["路线号", "LINE", "起点", "终点"];
    let payload: Vec<_> = strings.into_iter().flat_map(bookmark_string_10_1).collect();
    assert_legacy_topo_coded_value(
        GP_ROUTE_MEASURE_EVENT_PROPERTIES_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::RouteMeasureEventProperties(strings.map(String::from)),
    );
}

#[test]
fn feature_bookmark_reads_gp_sa_cell_size() {
    use mxd2qgz::maps::map_surround::{GP_SA_CELL_SIZE_CLASS_ID, GpCodedValue10_1};

    let raw_mode = -2_i32;
    let (x_bits, y_bits) = (30.0_f64.to_bits(), (-0.0_f64).to_bits());
    let mut payload = raw_mode.to_le_bytes().to_vec();
    payload.extend(x_bits.to_le_bytes());
    payload.extend(y_bits.to_le_bytes());
    assert_legacy_topo_coded_value(
        GP_SA_CELL_SIZE_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::SaCellSize {
            raw_mode,
            x_bits,
            y_bits,
        },
    );
}
