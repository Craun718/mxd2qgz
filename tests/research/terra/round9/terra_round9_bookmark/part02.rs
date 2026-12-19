//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn route_event_name_keeps_locator_and_property_versions_aligned() {
    use mxd2qgz::layers::feature_layer::{
        DataSource10_1, FeatureLayerStop10_1, read_feature_layer_prefix_10_1,
    };
    use mxd2qgz::maps::standalone_table::{
        StandaloneNameBody10_1, StandaloneTableStop10_1, read_standalone_table_prefix_10_1,
    };
    use mxd2qgz::objects::dataset_name_more::{DatasetNameMoreBody10_1, DatasetNameMoreSlot10_1};
    use mxd2qgz::objects::route_event_name::{
        ROUTE_EVENT_SOURCE_NAME_CLASS_ID, ROUTE_MEASURE_LINE_PROPERTIES_CLASS_ID,
        ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID, ROUTE_MEASURE_POINT_PROPERTIES_CLASS_ID,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    const EMPTY: [u8; 6] = [2, 0, 0, 0, 0, 0];
    const NAME: [u8; 8] = [4, 0, 0, 0, b'r', 0, 0, 0];
    for (base, props_version, point) in [
        (0_u16, 0_u16, true),
        (1, 1, true),
        (2, 2, true),
        (3, 3, false),
        (4, 4, true),
        (4, 5, true),
        (4, 5, false),
    ] {
        let mut name = ROUTE_EVENT_SOURCE_NAME_CLASS_ID.to_vec();
        name.extend(17_u32.to_le_bytes());
        name.extend(1_u16.to_le_bytes());
        name.extend(EMPTY.repeat(2));

        name.extend(ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID);
        name.extend(18_u32.to_le_bytes());
        name.extend(1_u16.to_le_bytes());
        name.extend(base.to_le_bytes());
        name.extend(EMPTY.repeat(4));
        let route_offset = name.len();
        name.extend(TABLE_NAME_CLASS_ID);
        name.extend(19_u32.to_le_bytes());
        name.extend(1_u16.to_le_bytes());
        name.extend(EMPTY.repeat(3));
        name.extend([0; 16]);
        name.extend(NAME);
        if base < 4 {
            name.extend(0x1234_u16.to_le_bytes());
        }
        name.extend(17_i32.to_le_bytes());
        if base == 2 {
            name.extend((-92_i32).to_le_bytes());
        }

        name.extend(TABLE_NAME_CLASS_ID);
        name.extend(19_u32.to_le_bytes());
        name.extend(if point {
            ROUTE_MEASURE_POINT_PROPERTIES_CLASS_ID
        } else {
            ROUTE_MEASURE_LINE_PROPERTIES_CLASS_ID
        });
        name.extend(20_u32.to_le_bytes());
        name.extend(props_version.to_le_bytes());
        name.extend(EMPTY.repeat(4));
        name.push(1);
        name.extend(23_i32.to_le_bytes());
        if props_version >= 3 {
            name.extend(0x4321_u16.to_le_bytes());
            name.extend(NAME);
        }
        if props_version >= 5 {
            name.extend(0x2468_u16.to_le_bytes());
        }
        if point && props_version != 1 {
            name.extend(4_u16.to_le_bytes());
            name.extend(5_u16.to_le_bytes());
            name.extend(NAME);
            name.extend(6_u16.to_le_bytes());
            if props_version >= 4 {
                name.extend(7_u16.to_le_bytes());
            }
        }

        let mut bookmark = 1_u16.to_le_bytes().to_vec();
        bookmark.extend(12_i32.to_le_bytes());
        bookmark.extend(&name);
        bookmark.extend(NAME);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bookmark);
        let parsed = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
        let BookmarkNameEntry10_1::RouteEventSourceName(source) = parsed.name_object else {
            panic!("缺少路线事件源");
        };
        let locator = source.locator_body.unwrap();
        assert_eq!(locator.base_version, base);
        let suffix = locator.suffix.unwrap();
        assert_eq!(suffix.string_40, "r");
        assert_eq!(suffix.legacy_short, (base < 4).then_some(0x1234));
        assert_eq!(suffix.long_44, 17);
        assert_eq!(suffix.legacy_long_v2, (base == 2).then_some(-92));
        assert!(matches!(
            source.event_table,
            Some(DatasetNameMoreSlot10_1::BackReference { key: 19, .. })
        ));
        assert!(matches!(
            source.properties,
            Some(ObjectEntry10_1::NewObject { key: 20, .. })
        ));
        let properties = source.properties_body.unwrap();
        assert_eq!(properties.long_1c, 23);
        assert_eq!(
            properties.fields_v3.as_ref().map(|(s, _)| *s),
            (props_version >= 3).then_some(0x4321)
        );
        assert_eq!(properties.short_v5, (props_version >= 5).then_some(0x2468));
        assert_eq!(
            properties.point_fields.is_some(),
            point && props_version != 1
        );
        if let Some(fields) = properties.point_fields {
            assert_eq!(fields.shorts, [4, 5]);
            assert_eq!(fields.short_4c, 6);
            assert_eq!(fields.short_v4, (props_version >= 4).then_some(7));
        }
        assert_eq!(parsed.name, "r");
        assert_eq!(reader.remaining(), 0);
        assert!((17..=20).all(|key| refs.contains(key)));

        let mut unknown_route = bookmark.clone();
        unknown_route[6 + route_offset..6 + route_offset + 16].fill(0x74);
        for bad in [&bookmark[..6 + name.len() - 1], &unknown_route] {
            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(bad);
            assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
            assert!(refs.is_empty());
            assert_eq!(reader.position(), 0);
        }

        let mut layer = 0_u16.to_le_bytes().to_vec();
        layer.extend(EMPTY.repeat(2));
        layer.extend([0; 6]);
        layer.extend(&name);
        let end = layer.len();
        layer.extend([0x55; 16]);
        layer.extend(21_u32.to_le_bytes());
        let mut reader = Reader::new(&layer);
        let mut refs = RefTable10_1::new();
        let parsed = read_feature_layer_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
        assert!(
            matches!(parsed.data_source, DataSource10_1::RouteEventSourceName(body) if body.key == 17)
        );
        assert!(matches!(
            parsed.stop,
            FeatureLayerStop10_1::RendererNewObject { key: 21, .. }
        ));
        assert_eq!(reader.position(), end);
        assert!(refs.contains(20) && !refs.contains(21));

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
                if matches!(*body, DatasetNameMoreBody10_1::RouteEventSource(_))
        ));
        assert!(refs.contains(20));
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn coverage_wrappers_share_inner_object_keys() {
    use mxd2qgz::layers::feature_layer::{
        COVERAGE_FEATURE_CLASS_NAME_CLASS_ID, DatasetNameEntry10_1, FeatureClassNameNested10_1,
    };
    use mxd2qgz::objects::dataset_name::{COVERAGE_NAME_CLASS_ID, WorkspaceNameSlot10_1};
    use mxd2qgz::objects::dataset_name_more::DatasetNameMoreBody10_1;
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    const EMPTY: [u8; 6] = [2, 0, 0, 0, 0, 0];
    for version in [0_u16, 1] {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(11_i32.to_le_bytes());
        bytes.extend(COVERAGE_FEATURE_CLASS_NAME_CLASS_ID);
        bytes.extend(17_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend((-23_i32).to_le_bytes());
        bytes.extend(24_i32.to_le_bytes());
        bytes.push(0xff);
        bytes.extend(2_u16.to_le_bytes()); // 内联 FeatureClassName。
        bytes.extend(EMPTY.repeat(4));
        bytes.extend([0; 8]);
        bytes.extend(1_u16.to_le_bytes()); // 按 IDatasetName 分派 CoverageName。
        bytes.extend(COVERAGE_NAME_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend(25_i32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes()); // 内联 FeatureDatasetName。
        bytes.extend(EMPTY.repeat(4));
        bytes.push(1);
        bytes.extend(WORKSPACE_NAME_CLASS_ID);
        bytes.extend(7_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes()); // 内联 FeatureClassName 的第二选择子。
        bytes.extend([4, 0, 0, 0, b'C', 0, 0, 0]);

        let mut refs = RefTable10_1::new();
        refs.register(7);
        let before = refs.clone();
        let mut reader = Reader::new(&bytes);
        let mark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
        let BookmarkNameEntry10_1::FeatureClassName(feature) = mark.name_object else {
            panic!("缺少 Coverage 要素类名称");
        };
        let header = feature.coverage_wrapper.unwrap();
        assert_eq!(header.version, version);
        assert_eq!(header.longs, [-23, 24]);
        assert_eq!(header.flag, 0xff);
        assert_eq!(feature.key, 17);
        assert_eq!(feature.version1_selector, Some(0));
        let FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(dataset)) =
            feature.nested
        else {
            panic!("缺少 Coverage 数据集名称")
        };
        let DatasetNameMoreBody10_1::FeatureDataset(dataset) = *dataset else {
            panic!("缺少内联 FeatureDatasetName");
        };
        assert_eq!(dataset.key, 18);
        assert_eq!(dataset.coverage_wrapper, Some((version, 25)));
        assert!(matches!(
            dataset.workspace,
            WorkspaceNameSlot10_1::BackReference { key: 7, .. }
        ));
        assert_eq!(mark.name, "C");
        assert_eq!(reader.remaining(), 0);
        assert!(refs.contains(17) && refs.contains(18));
        assert_eq!(refs.len(), 3);

        for end in [28, bytes.len() - 9, bytes.len() - 1] {
            let mut reader = Reader::new(&bytes[..end]);
            let mut refs = before.clone();
            assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn cad_drawing_name_reads_workspace_reference_before_feature_class_suffix() {
    use mxd2qgz::layers::feature_layer::{
        DatasetNameEntry10_1, FEATURE_CLASS_NAME_CLASS_ID, FeatureClassNameNested10_1,
    };
    use mxd2qgz::objects::dataset_name::WorkspaceNameSlot10_1;
    use mxd2qgz::objects::dataset_name_more::{CAD_DRAWING_NAME_CLASS_ID, DatasetNameMoreBody10_1};
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    const EMPTY: [u8; 6] = [2, 0, 0, 0, 0, 0];
    const NAME: [u8; 8] = [4, 0, 0, 0, b'D', 0, 0, 0];
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(11_i32.to_le_bytes());
    bytes.extend(FEATURE_CLASS_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(EMPTY.repeat(4));
    bytes.extend([0; 8]);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(CAD_DRAWING_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    let drawing_version = bytes.len();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(NAME);
    bytes.extend(EMPTY.repeat(2));
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(7_u32.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(NAME);

    let mut refs = RefTable10_1::new();
    refs.register(7);
    let before = refs.clone();
    let mut reader = Reader::new(&bytes);
    let mark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
    let BookmarkNameEntry10_1::FeatureClassName(feature) = mark.name_object else {
        panic!("缺少要素类名称");
    };
    let FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(drawing)) =
        feature.nested
    else {
        panic!("缺少 CAD 图名")
    };
    let DatasetNameMoreBody10_1::CadDrawing(drawing) = *drawing else {
        panic!("缺少 CadDrawingName 对象体");
    };
    assert_eq!(drawing.version, 1);
    assert_eq!(drawing.strings, ["D", "", ""]);
    assert!(matches!(
        drawing.workspace,
        WorkspaceNameSlot10_1::BackReference { key: 7, .. }
    ));
    assert_eq!(feature.version1_selector, Some(0));
    assert_eq!(mark.name, "D");
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(17) && refs.contains(18));

    for version in [0_u16, 2] {
        let mut malformed = bytes.clone();
        malformed[drawing_version..drawing_version + 2].copy_from_slice(&version.to_le_bytes());
        for bad in [&malformed[..], &bytes[..bytes.len() - 12]] {
            let mut reader = Reader::new(bad);
            let mut refs = before.clone();
            assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn ams_bookmark_reads_ole_workspace_and_preserves_object_stream_keys() {
    use mxd2qgz::objects::{
        ams_dataset_name::AMS_DATASET_NAME_CLASS_ID,
        property_set::PROPERTY_SET_CLASS_ID,
        workspace_name::{PropertySetSlot10_1, WORKSPACE_NAME_CLASS_ID},
    };

    let mut data = 1_u16.to_le_bytes().to_vec();
    data.extend(42_i32.to_le_bytes());
    data.extend(AMS_DATASET_NAME_CLASS_ID);
    data.extend(17_u32.to_le_bytes());
    let bstr_offset = data.len();
    data.extend(5_u32.to_le_bytes());
    data.extend([0xff, 0, 0x20, 0, 0]);
    data.extend(0_u32.to_le_bytes());
    data.extend(2_u32.to_le_bytes());
    data.extend([0, 0]);
    data.extend(0_u32.to_le_bytes());
    for value in [5_i32, -2, 99] {
        data.extend(value.to_le_bytes());
    }

    let variant_offset = data.len();
    data.extend(13_u16.to_le_bytes());
    let workspace_offset = data.len();
    data.extend(WORKSPACE_NAME_CLASS_ID);
    data.extend(1_u16.to_le_bytes());
    for _ in 0..3 {
        data.extend([2, 0, 0, 0, 0, 0]);
    }
    data.extend(PROPERTY_SET_CLASS_ID);
    data.extend(18_u32.to_le_bytes());
    data.extend(1_u16.to_le_bytes());
    data.extend(0_i32.to_le_bytes());
    data.extend([0; 5]); // 工厂标志和尾随整数。
    data.extend((-12_i16).to_le_bytes());
    data.extend([4, 0, 0, 0, b'B', 0, 0, 0]);
    let end = data.len();
    data.push(0xa5);

    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let bookmark = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
    let BookmarkNameEntry10_1::AmsDatasetName(body) = bookmark.name_object else {
        panic!("预期 AMSDatasetName");
    };
    assert_eq!(
        body.strings,
        [Some(vec![0xff, 0, 0x20]), None, Some(vec![]), None]
    );
    assert_eq!(body.scalars, [5, -2, 99]);
    assert!(matches!(
        body.workspace_name.property_set,
        PropertySetSlot10_1::PropertySet(_)
    ));
    assert_eq!(body.trailing_short, -12);
    assert_eq!(bookmark.name, "B");
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), [0xa5]);
    let mut expected_refs = RefTable10_1::new();
    for (class_id, key) in [
        (AMS_DATASET_NAME_CLASS_ID, 17_u32),
        (PROPERTY_SET_CLASS_ID, 18),
    ] {
        let mut header = class_id.to_vec();
        header.extend(key.to_le_bytes());
        mxd2qgz::storage::object_refs::read_object_entry_10_1(
            &mut Reader::new(&header),
            &mut expected_refs,
        )
        .unwrap();
    }
    assert_eq!(refs, expected_refs);

    let verify_failure = |input: &[u8], max_bytes| {
        let mut reader = Reader::new(input);
        let mut refs = RefTable10_1::new();
        refs.register(3);
        let before = refs.clone();
        let error = read_feature_bookmark_10_1(&mut reader, max_bytes, &mut refs).unwrap_err();
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, before);
        error.kind()
    };
    for prefix in 1..end {
        verify_failure(&data[..prefix], 4096);
    }
    use std::io::ErrorKind::{InvalidData, Unsupported};
    let mut bad_length = data.clone();
    bad_length[bstr_offset..bstr_offset + 4].copy_from_slice(&1_u32.to_le_bytes());
    assert_eq!(verify_failure(&bad_length, 4096), InvalidData);
    assert_eq!(verify_failure(&data, 4), InvalidData);

    let mut wrong_variant = data.clone();
    wrong_variant[variant_offset] = 9;
    assert_eq!(verify_failure(&wrong_variant, 4096), InvalidData);
    let mut unknown_workspace = data.clone();
    unknown_workspace[workspace_offset..workspace_offset + 16].fill(0x5a);
    assert_eq!(verify_failure(&unknown_workspace, 4096), Unsupported);
    let mut null_workspace = data;
    null_workspace[workspace_offset..workspace_offset + 16].fill(0);
    assert_eq!(verify_failure(&null_workspace, 4096), InvalidData);
}

#[test]
fn bookmark_name_reference_retains_the_registered_class() {
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut definition = FGDB_FEATURE_CLASS_NAME_CLASS_ID.to_vec();
    definition.extend(17_u32.to_le_bytes());
    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&definition), &mut refs).unwrap();
    let saved = refs.clone();

    let mut body = 1_u16.to_le_bytes().to_vec();
    body.extend(42_i32.to_le_bytes());
    body.extend(TABLE_NAME_CLASS_ID);
    body.extend(17_u32.to_le_bytes());
    body.extend([4, 0, 0, 0, b'X', 0, 0, 0, 0x42]);
    let mut reader = Reader::new(&body);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(
        bookmark.name_object,
        BookmarkNameEntry10_1::BackReference {
            class_id: FGDB_FEATURE_CLASS_NAME_CLASS_ID,
            key: 17,
        }
    );
    assert_eq!(bookmark.name, "X");
    assert_eq!(reader.read_bytes(1).unwrap(), &[0x42]);
    assert_eq!(refs, saved);
}

#[test]
fn bookmark_rejects_references_to_objects_without_iname() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::{
        GP_AREAL_UNIT_CLASS_ID, GP_BOOLEAN_CLASS_ID, GP_DATE_CLASS_ID, GP_DOUBLE_CLASS_ID,
        GP_ENCRYPTED_STRING_CLASS_ID, GP_LINEAR_UNIT_CLASS_ID, GP_LONG_CLASS_ID,
        GP_MULTI_VALUE_CLASS_ID, GP_RANDOM_NUMBER_GENERATOR_CLASS_ID, GP_SA_TOPO_FEATURES_CLASS_ID,
        GP_STRING_CLASS_ID, GP_VALUE_TABLE_CLASS_ID, GP_VARIANT_CLASS_ID,
    };
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    for class_id in [
        PROPERTY_SET_CLASS_ID,
        UID_CLASS_ID,
        GP_MULTI_VALUE_CLASS_ID,
        GP_STRING_CLASS_ID,
        GP_BOOLEAN_CLASS_ID,
        GP_LONG_CLASS_ID,
        GP_DOUBLE_CLASS_ID,
        GP_DATE_CLASS_ID,
        GP_LINEAR_UNIT_CLASS_ID,
        GP_AREAL_UNIT_CLASS_ID,
        GP_SA_TOPO_FEATURES_CLASS_ID,
        GP_VARIANT_CLASS_ID,
        GP_ENCRYPTED_STRING_CLASS_ID,
        GP_RANDOM_NUMBER_GENERATOR_CLASS_ID,
        GP_VALUE_TABLE_CLASS_ID,
    ] {
        let definition = bookmark_entry_10_1(&class_id, 17);
        let mut refs = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&definition), &mut refs).unwrap();
        let saved = refs.clone();

        let mut body = 1_u16.to_le_bytes().to_vec();
        body.extend(42_i32.to_le_bytes());
        body.extend(bookmark_entry_10_1(&TABLE_NAME_CLASS_ID, 17));
        body.extend([4, 0, 0, 0, b'X', 0, 0, 0]);
        let mut reader = Reader::new(&body);
        let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, saved);
    }
}

#[test]
fn bookmark_reads_a_netcdf_table_name() {
    use mxd2qgz::objects::dataset_name_more::NETCDF_TABLE_NAME_CLASS_ID;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(NETCDF_TABLE_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend([0; 16 * 5]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);
    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(
        matches!(bookmark.name_object, BookmarkNameEntry10_1::NetCdfTableName(body)
        if body.version == 1 && body.arrays.is_some())
    );
    assert_eq!(bookmark.name, "X");
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(17));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..bytes.len() - 9]);
    assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn bookmark_reads_db_table_name_without_a_version() {
    use mxd2qgz::objects::dataset_name_more::DB_TABLE_NAME_CLASS_ID;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(DB_TABLE_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    for value in [b'D', b'T', b'C'] {
        bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
    }
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'G', 0, 0, 0]);
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(
        matches!(bookmark.name_object, BookmarkNameEntry10_1::DbTableName(body)
        if body.strings_a == ["D", "T", "C"] && body.int_a == 7)
    );
    assert_eq!(bookmark.name, "X");
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(17));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..bytes.len() - 9]);
    assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn bookmark_reads_cad_drawing_name() {
    use mxd2qgz::objects::dataset_name_more::CAD_DRAWING_NAME_CLASS_ID;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(CAD_DRAWING_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    let name_start = bytes.len();
    bytes.extend(1_u16.to_le_bytes());
    for value in [b'D', b'N', b'C'] {
        bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
    }
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(
        matches!(bookmark.name_object, BookmarkNameEntry10_1::CadDrawingName(body)
        if body.key == 17 && body.strings == ["D", "N", "C"])
    );
    assert_eq!(bookmark.name, "X");
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(17));

    for end in name_start..bytes.len() {
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes[..end]);
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn bookmark_reads_a_referenced_table_and_its_child_key() {
    use mxd2qgz::objects::dataset_name_more::REFERENCED_TABLE_NAME_CLASS_ID;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(REFERENCED_TABLE_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    let version_offset = bytes.len();
    bytes.extend(i16::MIN.to_le_bytes());
    bytes.extend(TABLE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(
        matches!(bookmark.name_object, BookmarkNameEntry10_1::ReferencedTableName(body)
        if body.version == i16::MIN && matches!(body.source,
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::Table(_))))
    );
    assert_eq!(bookmark.name, "X");
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(17) && refs.contains(18));

    let mut newer = bytes.clone();
    newer[version_offset..version_offset + 2].copy_from_slice(&2_u16.to_le_bytes());
    for invalid in [&bytes[..bytes.len() - 9], newer.as_slice()] {
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(invalid);
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn bookmark_reads_geometric_network_name_before_its_label() {
    use mxd2qgz::objects::dataset_name_more::GEOMETRIC_NETWORK_NAME_CLASS_ID;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(GEOMETRIC_NETWORK_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for value in [b'N', b'D', b'C'] {
        bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
    }
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let bookmark = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(
        matches!(bookmark.name_object, BookmarkNameEntry10_1::GeometricNetworkName(body)
        if body.key == 17 && body.string_a == "N" && body.dataset == DatasetNameMoreSlot10_1::Null)
    );
    assert_eq!(bookmark.name, "X");
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(17));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..bytes.len() - 9]);
    assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn bookmark_uses_signed_version_comparison() {
    for version in [i16::MIN, -1, 0, 1, 2] {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend(42_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0, 0x42]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs);
        if version <= 1 {
            let bookmark = result.unwrap();
            assert_eq!(bookmark.version, version as u16);
            assert_eq!(bookmark.raw_int32, 42);
            assert_eq!(bookmark.name, "X");
            assert_eq!(reader.read_bytes(1).unwrap(), &[0x42]);
        } else {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
            assert_eq!(reader.position(), 0);
        }
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_topology_name_and_leaves_host_suffix() {
    use mxd2qgz::objects::dataset_name::{DatasetNameSlot10_1, TOPOLOGY_NAME_CLASS_ID};

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(TOPOLOGY_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend((-1_i16).to_le_bytes());
    for value in [b'T', b'C'] {
        bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
    }
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object, BookmarkNameEntry10_1::TopologyName(body)
            if body.key == 17 && body.version == u16::MAX && body.string_a == "T"
                && body.string_b == "C" && body.dataset == DatasetNameSlot10_1::Null
    ));
    assert_eq!(result.name, "X");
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
fn feature_bookmark_reads_feature_dataset_name_and_leaves_host_suffix() {
    use mxd2qgz::objects::dataset_name::{FEATURE_DATASET_NAME_CLASS_ID, WorkspaceNameSlot10_1};

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(FEATURE_DATASET_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend((-1_i16).to_le_bytes());
    for value in [b'T', b'C', b'D', b'E'] {
        bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
    }
    bytes.push(1);
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object, BookmarkNameEntry10_1::FeatureDatasetName(body)
            if body.key == 17 && body.version == u16::MAX && body.string_a == "T"
                && body.string_b == "C" && body.flag == 1 && body.workspace == WorkspaceNameSlot10_1::Null
    ));
    assert_eq!(result.name, "X");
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
fn feature_bookmark_reads_coverage_name_and_leaves_host_suffix() {
    use mxd2qgz::objects::dataset_name::{COVERAGE_NAME_CLASS_ID, WorkspaceNameSlot10_1};

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(COVERAGE_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend((-1_i16).to_le_bytes());
    bytes.extend(12_i32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for value in [b'T', b'C', b'D', b'E'] {
        bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
    }
    bytes.push(1);
    bytes.extend([0; 16]);
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object, BookmarkNameEntry10_1::CoverageName(body)
            if body.key == 17 && body.coverage_wrapper == Some((u16::MAX, 12)) && body.version == 1 && body.string_a == "T"
                && body.string_b == "C" && body.flag == 1 && body.workspace == WorkspaceNameSlot10_1::Null
    ));
    assert_eq!(result.name, "X");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(17));
    assert_eq!(refs.len(), 1);

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_workspace_name_without_opening_it() {
    use mxd2qgz::objects::workspace_name::{PropertySetSlot10_1, WORKSPACE_NAME_CLASS_ID};

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(17_u32.to_le_bytes());
    bytes.extend((-1_i16).to_le_bytes());
    for value in [b'W', b'P', b'T'] {
        bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
    }
    bytes.extend([0; 16]);
    bytes.push(0);
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'X', 0, 0, 0]);
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object, BookmarkNameEntry10_1::WorkspaceName(body)
            if body.key == 17 && body.version == u16::MAX && body.path == "W"
                && body.property_set == PropertySetSlot10_1::Null
    ));
    assert_eq!(result.name, "X");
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
fn feature_bookmark_reads_raster_dataset_name_before_bookmark_text() {
    use mxd2qgz::layers::raster_dataset_name::{
        RASTER_DATASET_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };

    let mut bytes = bookmark_header_10_1(&RASTER_DATASET_NAME_CLASS_ID, 17);
    bytes.extend(4_i32.to_le_bytes());
    for text in ["image.tif", "", "Raster Dataset", ""] {
        bytes.extend(bookmark_string_10_1(text));
    }
    bytes.extend([0; 16]);
    bytes.extend(10_i32.to_le_bytes());
    bytes.extend(20_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(matches!(
        result.name_object, BookmarkNameEntry10_1::RasterDatasetName(body)
            if matches!(*body, RasterDatasetNameEntryBody10_1::Dataset(_))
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
fn feature_bookmark_raster_dataset_name83_preserves_optional_record_boundary() {
    use mxd2qgz::layers::raster_dataset_name::{
        RASTER_DATASET_NAME83_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };

    for has_records in [false, true] {
        let mut bytes = bookmark_header_10_1(&RASTER_DATASET_NAME83_CLASS_ID, 17);
        bytes.extend(2_i32.to_le_bytes());
        for text in ["image", "", "Raster Dataset", ""] {
            bytes.extend(bookmark_string_10_1(text));
        }
        bytes.extend([0; 16]);
        if has_records {
            for value in [0x00ff_00fa_i32, 0, 1, 4, 27, 2] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend(bookmark_string_10_1("栅格记录"));
            bytes.extend([0xff; 8]);
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
            panic!("应读取旧版栅格名称");
        };
        let RasterDatasetNameEntryBody10_1::Dataset83 { records, .. } = *body else {
            panic!("应读取 RasterDatasetName83");
        };
        assert_eq!(
            records.map(|r| (r.first_long, r.text)),
            has_records.then(|| (27, "栅格记录".into()))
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
    }
}
