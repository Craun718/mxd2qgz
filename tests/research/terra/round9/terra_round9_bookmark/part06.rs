//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_legacy_topo_numeric_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_NUMERIC_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(3_i32.to_le_bytes());
    for index in 0..3 {
        bytes.extend([0; 16]);
        if index == 2 {
            bytes.extend([0; 16]);
        } else {
            bytes.extend(GP_NUMERIC_DOMAIN_CLASS_ID);
            bytes.extend(18_u32.to_le_bytes());
            if index == 0 {
                bytes.extend(1_i16.to_le_bytes());
                bytes.extend(2_u16.to_le_bytes());
                bytes.extend((-0.0_f64).to_le_bytes());
                bytes.extend(3_u16.to_le_bytes());
                bytes.extend(4_u16.to_le_bytes());
                bytes.extend(8.5_f64.to_le_bytes());
            }
        }
        bytes.extend(bookmark_string_10_1("拓扑"));
        bytes.extend((-9_i32).to_le_bytes());
    }
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(body) = result.name_object else {
        panic!("应读取拓扑要素类型名称");
    };
    let [first, second, third] = body.legacy_entries.as_slice() else {
        panic!("应读取三条旧版记录");
    };
    let GpTopoDomain10_1::Numeric(domain) = first
        .legacy_domain
        .as_ref()
        .unwrap()
        .body
        .as_deref()
        .unwrap()
    else {
        panic!("应读取数值域");
    };
    assert_eq!(domain.version, 1);
    assert_eq!(domain.first_short, 2);
    assert_eq!(domain.first_double_bits, (-0.0_f64).to_bits());
    assert_eq!(domain.middle_shorts, [3, 4]);
    assert_eq!(domain.second_double_bits, 8.5_f64.to_bits());
    assert!(matches!(
        second.legacy_domain.as_ref().unwrap().entry,
        ObjectEntry10_1::BackReference { key: 18, .. }
    ));
    assert_eq!(
        third.legacy_domain.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(third.string, "拓扑");
    assert_eq!(third.value, -9);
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
fn feature_bookmark_reads_legacy_topo_file_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_FILE_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };

    for raw_count in [-1_i32, 2] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(GP_FILE_DOMAIN_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        let count_offset = bytes.len();
        bytes.extend(raw_count.to_le_bytes());
        let strings = if raw_count > 0 {
            vec!["文件", ""]
        } else {
            vec![]
        };
        for value in &strings {
            bytes.extend(bookmark_string_10_1(value));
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
        let entry = &body.legacy_entries[0];
        assert!(matches!(
            entry.legacy_domain.as_ref().unwrap().body.as_deref(),
            Some(GpTopoDomain10_1::File { version: 1, raw_count: actual, strings: values })
                if *actual == raw_count && *values == strings
        ));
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

        bytes[count_offset..count_offset + 4].copy_from_slice(&i32::MAX.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_legacy_topo_range_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_RANGE_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };
    use mxd2qgz::stream::variant_stream::{VariantValue10_1, VariantValue10_8};

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(GP_RANGE_DOMAIN_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend((-7_i32).to_le_bytes());
    bytes.extend(5_u16.to_le_bytes());
    bytes.extend(3.5_f64.to_le_bytes());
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
        Some(&GpTopoDomain10_1::Range {
            version: 1,
            flags: 5,
            bounds: [
                VariantValue10_1::Scalar(VariantValue10_8::Raw4((-7_i32).to_le_bytes())),
                VariantValue10_1::Scalar(VariantValue10_8::Raw8(3.5_f64.to_le_bytes())),
            ],
        })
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
}

#[test]
fn feature_bookmark_reads_legacy_topo_workspace_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GP_WORKSPACE_DOMAIN_CLASS_ID, GpTopoDomain10_1,
    };

    for raw_count in [-1_i32, 2] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(GP_WORKSPACE_DOMAIN_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        let count_offset = bytes.len();
        bytes.extend(raw_count.to_le_bytes());
        let values = if raw_count > 0 {
            vec![-5_i32, 7]
        } else {
            vec![]
        };
        for value in &values {
            bytes.extend(value.to_le_bytes());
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
        let entry = &body.legacy_entries[0];
        assert_eq!(
            entry.legacy_domain.as_ref().unwrap().body.as_deref(),
            Some(&GpTopoDomain10_1::Workspace {
                version: 1,
                raw_count,
                values
            })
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

        bytes[count_offset..count_offset + 4].copy_from_slice(&i32::MAX.to_le_bytes());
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
}

#[test]
fn feature_bookmark_reads_legacy_topo_dataset_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_DATASET_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };

    for raw_count in [-1_i32, 2] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(GP_DATASET_DOMAIN_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(raw_count.to_le_bytes());
        let values = if raw_count > 0 {
            vec![-5_i32, 7]
        } else {
            vec![]
        };
        for value in &values {
            bytes.extend(value.to_le_bytes());
        }
        let trailing_shorts = [1_u16, 2, 0xffff, 4];
        for value in trailing_shorts {
            bytes.extend(value.to_le_bytes());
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
        let entry = &body.legacy_entries[0];
        assert_eq!(
            entry.legacy_domain.as_ref().unwrap().body.as_deref(),
            Some(&GpTopoDomain10_1::Dataset {
                version: 1,
                raw_count,
                values,
                trailing_shorts
            })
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
    }
}

#[test]
fn feature_bookmark_reads_legacy_topo_feature_class_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_FEATURE_CLASS_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };

    for version in [1_i16, 2, 3] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(GP_FEATURE_CLASS_DOMAIN_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend((-5_i32).to_le_bytes());
        for value in [1_u16, 2] {
            bytes.extend(value.to_le_bytes());
        }
        if version >= 2 {
            for value in [3_u16, 4, 5, 6] {
                bytes.extend(value.to_le_bytes());
            }
        }
        if version >= 3 {
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(7_i32.to_le_bytes());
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
        assert_eq!(
            body.legacy_entries[0]
                .legacy_domain
                .as_ref()
                .unwrap()
                .body
                .as_deref(),
            Some(&GpTopoDomain10_1::FeatureClass {
                version,
                raw_count: 1,
                values: vec![-5],
                shorts: [1, 2],
                v2_shorts: (version >= 2).then_some([3, 4, 5, 6]),
                v3_list: (version >= 3).then_some((1, vec![7])),
            }),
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

#[test]
fn feature_bookmark_reads_legacy_topo_arc_info_item_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_ARC_INFO_ITEM_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };

    for raw_count in [-2_i32, 1] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(GP_ARC_INFO_ITEM_DOMAIN_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(raw_count.to_le_bytes());
        let values = if raw_count > 0 { vec![-9_i32] } else { vec![] };
        for value in &values {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend((-7_i32).to_le_bytes());
        for value in [1_u16, 2, 3, 4] {
            bytes.extend(value.to_le_bytes());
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
        assert_eq!(
            body.legacy_entries[0]
                .legacy_domain
                .as_ref()
                .unwrap()
                .body
                .as_deref(),
            Some(&GpTopoDomain10_1::ArcInfoItem {
                version: 1,
                raw_count,
                values,
                trailing_long: -7,
                trailing_shorts: [1, 2, 3, 4],
            })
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

#[test]
fn feature_bookmark_reads_legacy_topo_field_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_FIELD_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpFieldDomain10_1,
        GpTopoDomain10_1,
    };

    for version in 1_i16..=4 {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(GP_FIELD_DOMAIN_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend((-5_i32).to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(2_u16.to_le_bytes());
        if version >= 2 {
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(bookmark_string_10_1("字段"));
        }
        if version >= 3 {
            bytes.extend((-1_i32).to_le_bytes());
        }
        if version >= 4 {
            bytes.extend(0xffff_u16.to_le_bytes());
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
        assert_eq!(
            body.legacy_entries[0]
                .legacy_domain
                .as_ref()
                .unwrap()
                .body
                .as_deref(),
            Some(&GpTopoDomain10_1::Field(GpFieldDomain10_1 {
                version,
                raw_count: 1,
                values: vec![-5],
                shorts: [1, 2],
                v2_strings: (version >= 2).then(|| (1, vec!["字段".into()])),
                v3_strings: (version >= 3).then(|| (-1, Vec::new())),
                v4_short: (version >= 4).then_some(0xffff),
            })),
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

#[test]
fn feature_bookmark_reads_legacy_topo_measure_fields_domain() {
    use mxd2qgz::maps::map_surround::{GP_MEASURE_FIELDS_DOMAIN_CLASS_ID, GpTopoDomain10_1};

    assert_legacy_topo_version_only_domain(
        GP_MEASURE_FIELDS_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::MeasureFields { version: -1 },
    );
}

#[test]
fn feature_bookmark_reads_legacy_topo_route_id_fields_domain() {
    use mxd2qgz::maps::map_surround::{GP_ROUTE_ID_FIELDS_DOMAIN_CLASS_ID, GpTopoDomain10_1};

    assert_legacy_topo_version_only_domain(
        GP_ROUTE_ID_FIELDS_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::RouteIdFields { version: -1 },
    );
}

#[test]
fn feature_bookmark_reads_legacy_topo_query_table_domains() {
    use mxd2qgz::maps::map_surround::{
        GP_QUERY_TABLE_FIELDS_DOMAIN_CLASS_ID, GP_QUERY_TABLE_IDS_DOMAIN_CLASS_ID, GpTopoDomain10_1,
    };

    assert_legacy_topo_version_only_domain(
        GP_QUERY_TABLE_IDS_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::QueryTableIds { version: -1 },
    );
    assert_legacy_topo_version_only_domain(
        GP_QUERY_TABLE_FIELDS_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::QueryTableFields { version: -1 },
    );
}

#[test]
fn feature_bookmark_reads_legacy_topo_virtual_table_domain() {
    use mxd2qgz::maps::map_surround::{GP_VIRTUAL_TABLE_DOMAIN_CLASS_ID, GpTopoDomain10_1};

    assert_legacy_topo_version_only_domain(
        GP_VIRTUAL_TABLE_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::VirtualTable { version: -1 },
    );
}

#[test]
fn feature_bookmark_reads_legacy_topo_route_domains() {
    use mxd2qgz::maps::map_surround::{
        GP_ROUTE_DOMAIN_CLASS_ID, GP_ROUTE_MEASURE_EVENT_DOMAIN_CLASS_ID, GpTopoDomain10_1,
    };

    assert_legacy_topo_version_only_domain(
        GP_ROUTE_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::Route { version: -1 },
    );
    assert_legacy_topo_version_only_domain(
        GP_ROUTE_MEASURE_EVENT_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::RouteMeasureEvent { version: -1 },
    );
}

#[test]
fn feature_bookmark_reads_legacy_topo_layers_and_tables_domains() {
    use mxd2qgz::maps::map_surround::{
        GP_LAYERS_AND_TABLES_DOMAIN_CLASS_ID, GP_TABLES_DOMAIN_CLASS_ID, GpTopoDomain10_1,
    };

    assert_legacy_topo_version_only_domain(
        GP_TABLES_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::Tables { version: -1 },
    );
    assert_legacy_topo_version_only_domain(
        GP_LAYERS_AND_TABLES_DOMAIN_CLASS_ID,
        GpTopoDomain10_1::LayersAndTables { version: -1 },
    );
}

#[test]
fn feature_bookmark_reads_legacy_topo_sa_geo_data_domain() {
    use mxd2qgz::maps::map_surround::{
        FILE_NAME_CLASS_ID, GP_SA_GEO_DATA_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
        GpTopoDomain10_1,
    };

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(GP_SA_GEO_DATA_DOMAIN_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(FILE_NAME_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend([1, 0, 0, 0, b'f', 0, 0, 0]);
    bytes.extend(FILE_NAME_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend((-8_i32).to_le_bytes());
    bytes.extend((-2_i32).to_le_bytes());
    bytes.extend(7_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("域"));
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
    let Some(GpTopoDomain10_1::SaGeoData(domain)) = body.legacy_entries[0]
        .legacy_domain
        .as_ref()
        .unwrap()
        .body
        .as_deref()
    else {
        panic!("应读取地理数据域");
    };
    assert_eq!(domain.version, 1);
    assert_eq!(domain.raw_name_count, 2);
    assert!(matches!(&domain.names[..], [
        BookmarkNameEntry10_1::FileName { name_string, .. },
        BookmarkNameEntry10_1::BackReference { class_id: FILE_NAME_CLASS_ID, key: 19 },
    ] if name_string == "f"));
    assert_eq!(domain.first_list, (1, vec![-8]));
    assert_eq!(domain.second_list, (-2, vec![]));
    assert_eq!(domain.trailing_short, 7);
    assert_eq!(domain.trailing_string, "域");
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
fn feature_bookmark_reads_legacy_topo_spatial_analyst_name_domains() {
    use mxd2qgz::maps::map_surround::{
        GP_SA_NAME_DOMAIN_CLASS_ID, GP_SA_TEXT_TABLE_NAME_DOMAIN_CLASS_ID,
        GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpTopoDomain10_1,
    };

    for (class_id, expected, payload) in [
        (
            GP_SA_NAME_DOMAIN_CLASS_ID,
            GpTopoDomain10_1::SaName {
                version: -1,
                long: -5,
                short: 7,
            },
            [(-5_i32).to_le_bytes().as_slice(), &7_u16.to_le_bytes()].concat(),
        ),
        (
            GP_SA_TEXT_TABLE_NAME_DOMAIN_CLASS_ID,
            GpTopoDomain10_1::SaTextTableName {
                version: -1,
                string: "文本表".into(),
            },
            bookmark_string_10_1("文本表"),
        ),
    ] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(class_id);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend((-1_i16).to_le_bytes());
        bytes.extend(payload);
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
        assert_eq!(
            body.legacy_entries[0]
                .legacy_domain
                .as_ref()
                .unwrap()
                .body
                .as_deref(),
            Some(&expected)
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

#[test]
fn feature_bookmark_reads_legacy_topo_sa_remap_domain() {
    use mxd2qgz::maps::map_surround::{GP_SA_REMAP_DOMAIN_CLASS_ID, GpTopoDomain10_1};
    assert_legacy_topo_long_list_domain(GP_SA_REMAP_DOMAIN_CLASS_ID, |raw_count, values| {
        GpTopoDomain10_1::SaRemap {
            version: 1,
            raw_count,
            values,
        }
    });
}

#[test]
fn feature_bookmark_reads_legacy_topo_sa_neighborhood_domain() {
    use mxd2qgz::maps::map_surround::{GP_SA_NEIGHBORHOOD_DOMAIN_CLASS_ID, GpTopoDomain10_1};
    assert_legacy_topo_long_list_domain(GP_SA_NEIGHBORHOOD_DOMAIN_CLASS_ID, |raw_count, values| {
        GpTopoDomain10_1::SaNeighborhood {
            version: 1,
            raw_count,
            values,
        }
    });
}

#[test]
fn feature_bookmark_reads_legacy_topo_ra_field_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_RA_FIELD_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, GpRaFieldDomain10_1,
        GpTopoDomain10_1,
    };

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(GP_RA_FIELD_DOMAIN_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend((-7_i32).to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("字段"));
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
        Some(&GpTopoDomain10_1::RaField(GpRaFieldDomain10_1 {
            version: 1,
            long_list: (1, vec![-7]),
            shorts: [2, 3],
            string_lists: [(-1, vec![]), (1, vec!["字段".into()])],
        }))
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
}

#[test]
fn feature_bookmark_reads_legacy_topo_representation_layer_domain() {
    use mxd2qgz::maps::map_surround::{
        GP_REPRESENTATION_LAYER_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
        GpTopoDomain10_1,
    };

    for (version, count) in [(1_i16, 0_i32), (2, -1), (2, 2)] {
        let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(GP_REPRESENTATION_LAYER_DOMAIN_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        let values = if count > 0 { vec![-7_i32, 9] } else { vec![] };
        if version == 2 {
            bytes.extend(count.to_le_bytes());
            for value in &values {
                bytes.extend(value.to_le_bytes());
            }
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
        assert_eq!(
            body.legacy_entries[0]
                .legacy_domain
                .as_ref()
                .unwrap()
                .body
                .as_deref(),
            Some(&GpTopoDomain10_1::RepresentationLayer {
                version,
                v2_list: (version == 2).then_some((count, values)),
            })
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

#[test]
fn feature_bookmark_reads_legacy_topo_annotation_domains() {
    use mxd2qgz::maps::map_surround::{
        GP_CAD_ANNO_DOMAIN_CLASS_ID, GP_COV_ANNO_DOMAIN_CLASS_ID, GP_GDB_ANNO_DOMAIN_CLASS_ID,
        GpTopoDomain10_1,
    };

    for (class_id, expected) in [
        (
            GP_GDB_ANNO_DOMAIN_CLASS_ID,
            GpTopoDomain10_1::GdbAnnotation { version: -1 },
        ),
        (
            GP_COV_ANNO_DOMAIN_CLASS_ID,
            GpTopoDomain10_1::CoverageAnnotation { version: -1 },
        ),
        (
            GP_CAD_ANNO_DOMAIN_CLASS_ID,
            GpTopoDomain10_1::CadAnnotation { version: -1 },
        ),
    ] {
        assert_legacy_topo_version_only_domain_with_max(class_id, expected, 0);
    }
}
