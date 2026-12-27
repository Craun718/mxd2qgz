//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_raster_band_collection_and_its_array() {
    use mxd2qgz::layers::raster_dataset_name::{
        RASTER_BAND_COLLECTION_NAME_CLASS_ID, RASTER_DATASET_NAME_CLASS_ID,
        RasterDatasetNameEntryBody10_1,
    };

    let mut bytes = bookmark_header_10_1(&RASTER_BAND_COLLECTION_NAME_CLASS_ID, 17);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("波段集合"));
    bytes.extend(RASTER_DATASET_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    for text in ["image.tif", "", "", ""] {
        bytes.extend(bookmark_string_10_1(text));
    }
    bytes.extend([0; 16]);
    bytes.extend([
        0x08, 0xb8, 0xbf, 0x98, 0x1f, 0xe9, 0xd2, 0x11, 0x9f, 0x81, 0, 0xc0, 0x4f, 0x8e, 0xce, 0x27,
    ]); // LongArray
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for value in [3_i32, 2, 0, 2] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::BandCollection(collection) = *body else {
        panic!("应读取波段集合");
    };
    assert_eq!(collection.array, Some((1, vec![2, 0, 2])));
    assert_eq!(collection.version, 2);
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
fn feature_bookmark_reads_netcdf_raster_name_with_versioned_dimensions() {
    use mxd2qgz::layers::raster_dataset_name::{
        NETCDF_RASTER_DATASET_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };
    use mxd2qgz::objects::string_array::STR_ARRAY_CLASS_ID;

    for version in [-1_i32, 1, 2] {
        let mut bytes = bookmark_header_10_1(&NETCDF_RASTER_DATASET_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        for text in ["name", "", "", "", "temperature", "", "", ""] {
            bytes.extend(bookmark_string_10_1(text));
        }
        if version == 1 {
            bytes.extend(bookmark_string_10_1("旧版字段"));
            bytes.extend([0; 16]);
        }
        bytes.extend(STR_ARRAY_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(bookmark_string_10_1("time"));
        bytes.extend([0; 32]); // 空维度值数组和工作空间。
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
            panic!("应读取栅格名称");
        };
        let RasterDatasetNameEntryBody10_1::NetCdf(name) = *body else {
            panic!("应读取 NetCDF 栅格名称");
        };
        assert_eq!(name.version, version);
        assert_eq!(name.variable(), "temperature");
        assert_eq!(name.legacy.is_some(), version == 1);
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
fn feature_bookmark_reads_cache_raster_name_and_envelope() {
    use mxd2qgz::layers::raster_dataset_name::{
        CACHE_RASTER_DATASET_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&CACHE_RASTER_DATASET_NAME_CLASS_ID, 17);
    bytes.extend(0xffff_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("缓存"));
    bytes.extend(bookmark_string_10_1("图层"));
    bytes.extend([0; 32]); // 空工作空间和瓦片读取器。
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 32]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::Cache(name) = *body else {
        panic!("应读取缓存名称");
    };
    assert_eq!(name.version, u16::MAX);
    assert_eq!(name.strings, ["缓存", "图层"]);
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
fn feature_bookmark_reads_mosaic_name_and_versioned_array() {
    use mxd2qgz::layers::raster_dataset_name::{
        MOSAIC_DATASET_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };
    use mxd2qgz::objects::string_array::STR_ARRAY_CLASS_ID;

    for version in [-1_i16, 4] {
        let mut bytes = bookmark_header_10_1(&MOSAIC_DATASET_NAME_CLASS_ID, 17);
        bytes.extend(version.to_le_bytes());
        bytes.extend(bookmark_string_10_1("镶嵌"));
        bytes.extend(bookmark_string_10_1("名称"));
        bytes.extend([0; 16]);
        if version == 4 {
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(33_i32.to_le_bytes());
            bytes.extend(STR_ARRAY_CLASS_ID);
            bytes.extend(18_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(bookmark_string_10_1("项"));
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
            panic!("应读取栅格名称");
        };
        let RasterDatasetNameEntryBody10_1::Mosaic(name) = *body else {
            panic!("应读取镶嵌数据集名称");
        };
        assert_eq!(name.version, version as u16);
        assert_eq!(name.strings, ["镶嵌", "名称"]);
        assert_eq!(name.long_48, (version == 4).then_some(33));
        assert_eq!(name.string_array.is_some(), version == 4);
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(17));
        assert_eq!(refs.contains(18), version == 4);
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
fn feature_bookmark_reads_sample_filegdb_raster_name_to_rasterio_end() {
    use mxd2qgz::layers::fgdb_raster_dataset_name::FGDB_RASTER_DATASET_NAME_CLASS_ID;
    use mxd2qgz::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1;
    use std::io::Read;

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    assert_eq!(maps[0x500a..0x501a], FGDB_RASTER_DATASET_NAME_CLASS_ID);
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(&maps[0x500a..0x51d9]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let result = read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::FileGeodatabase { name, records } = *body else {
        panic!("应读取 FileGDB 栅格名称");
    };
    assert_eq!(name.delegated_name.key, 260);
    assert!(records.stop.is_none());
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), end);
    assert!(refs.contains(260) && refs.contains(261));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_feature_bookmark_10_1(&mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn feature_bookmark_reads_function_raster_name_through_v7_tail() {
    use mxd2qgz::layers::image_server_rules::IDENTITY_FUNCTION_CLASS_ID;
    use mxd2qgz::layers::raster_dataset_name::{
        FUNCTION_RASTER_DATASET_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };

    let mut bytes = bookmark_header_10_1(&FUNCTION_RASTER_DATASET_NAME_CLASS_ID, 17);
    bytes.extend(7_u16.to_le_bytes());
    for text in ["函数栅格", "", ""] {
        bytes.extend(bookmark_string_10_1(text));
    }
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("image.afr"));
    bytes.extend(IDENTITY_FUNCTION_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 32]); // 空输入和属性集。
    for text in ["v6", "v7", "书签"] {
        bytes.extend(bookmark_string_10_1(text));
    }
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::Function(name) = *body else {
        panic!("应读取函数栅格名称");
    };
    assert_eq!(name.version, 7);
    assert_eq!(name.path, "image.afr");
    assert_eq!(name.string_48.as_deref(), Some("v7"));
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
fn feature_bookmark_reads_image_service_raster_name_and_transform() {
    use mxd2qgz::layers::raster_dataset_name::{
        IS_RASTER_DATASET_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };
    use mxd2qgz::objects::geodata_xform::IDENTITY_XFORM_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&IS_RASTER_DATASET_NAME_CLASS_ID, 17);
    bytes.extend(4_u16.to_le_bytes());
    for text in ["影像服务", "", "", "", "", ""] {
        bytes.extend(bookmark_string_10_1(text));
    }
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend([0; 32]); // 空工作空间和内部名称。
    bytes.extend(bookmark_string_10_1("v2"));
    bytes.extend(bookmark_string_10_1("v3"));
    bytes.extend(IDENTITY_XFORM_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::ImageService(name) = *body else {
        panic!("应读取影像服务栅格名称");
    };
    assert_eq!(name.version, 4);
    assert_eq!(name.long_44, 7);
    assert_eq!(name.string_54.as_deref(), Some("v3"));
    assert!(name.transform.is_some());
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
fn feature_bookmark_reads_direct_image_server_name() {
    use mxd2qgz::layers::image_server_layer_tail::IMAGE_SERVER_NAME_CLASS_ID;
    use mxd2qgz::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1;
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&IMAGE_SERVER_NAME_CLASS_ID, 17);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("影像名称"));
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::ImageServerReference(name) = *body else {
        panic!("应读取 ImageServerName");
    };
    assert_eq!(name.text, "影像名称");
    assert!(name.new_properties.is_some());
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
fn feature_bookmark_reads_access_and_sde_raster_records() {
    use mxd2qgz::layers::raster_dataset_name::{
        ACCESS_RASTER_DATASET_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
        SDE_RASTER_DATASET_NAME_CLASS_ID,
    };

    for class in [
        ACCESS_RASTER_DATASET_NAME_CLASS_ID,
        SDE_RASTER_DATASET_NAME_CLASS_ID,
    ] {
        for records_present in [false, true] {
            let mut bytes = bookmark_header_10_1(&class, 17);
            bytes.extend(2_i32.to_le_bytes());
            for text in ["栅格", "", "", ""] {
                bytes.extend(bookmark_string_10_1(text));
            }
            bytes.extend([0; 16]);
            let has_tag7 = records_present && class == ACCESS_RASTER_DATASET_NAME_CLASS_ID;
            if records_present {
                for value in [0x00ff_00fa_i32, 0, 1, 4, 33] {
                    bytes.extend(value.to_le_bytes());
                }
                for tag in [2_i32, 3] {
                    bytes.extend(tag.to_le_bytes());
                    bytes.extend(bookmark_string_10_1(""));
                }
                for value in [4_i32, 4, 12, 5] {
                    bytes.extend(value.to_le_bytes());
                }
                bytes.extend(bookmark_string_10_1(""));
                bytes.extend(6_i32.to_le_bytes());
                bytes.extend((-1_i32).to_le_bytes());
                bytes.extend([0; 16]);
                if has_tag7 {
                    for value in [7_i32, 4, 71] {
                        bytes.extend(value.to_le_bytes());
                    }
                }
                bytes.extend([0xff; 8]);
            }
            bytes.extend(bookmark_string_10_1("书签"));
            let end = bytes.len();
            bytes.push(0xa5);

            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(&bytes);
            let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
            let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
                panic!("应读取栅格名称");
            };
            let RasterDatasetNameEntryBody10_1::Database(name) = *body else {
                panic!("应读取数据库栅格名称");
            };
            assert_eq!(name.class_id, class);
            assert_eq!(name.records.is_some(), records_present);
            assert_eq!(
                name.records.and_then(|records| records.tag7_long),
                has_tag7.then_some(71)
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
}

#[test]
fn feature_bookmark_reads_tiled_layer_and_ais_image_service_names() {
    use mxd2qgz::layers::raster_dataset_name::{
        AIS_IMAGE_SERVICE_NAME_CLASS_ID, INTERNET_TILED_LAYER_NAME_CLASS_ID,
        RasterDatasetNameEntryBody10_1,
    };

    for class in [
        INTERNET_TILED_LAYER_NAME_CLASS_ID,
        AIS_IMAGE_SERVICE_NAME_CLASS_ID,
    ] {
        let mut bytes = bookmark_header_10_1(&class, 17);
        if class == INTERNET_TILED_LAYER_NAME_CLASS_ID {
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(bookmark_string_10_1("瓦片图层"));
            bytes.extend(9_i32.to_le_bytes());
            bytes.extend([0; 16]); // 空 ITileReader。
        } else {
            bytes.extend(1_i32.to_le_bytes());
            for value in ["影像服务", "名称", ""] {
                bytes.extend(bookmark_string_10_1(value));
            }
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
            panic!("应读取栅格名称");
        };
        match (class, *body) {
            (
                INTERNET_TILED_LAYER_NAME_CLASS_ID,
                RasterDatasetNameEntryBody10_1::InternetTiledLayer(name),
            ) => {
                assert_eq!(name.name_string, "瓦片图层");
                assert_eq!(name.integer, 9);
            }
            (
                AIS_IMAGE_SERVICE_NAME_CLASS_ID,
                RasterDatasetNameEntryBody10_1::AisImageService(name),
            ) => {
                assert_eq!(name.strings, ["影像服务", "名称", ""]);
            }
            _ => panic!("书签名称类型与对象头不符"),
        }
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
fn feature_bookmark_reads_wcs_coverage_and_connection_keys() {
    use mxd2qgz::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1;
    use mxd2qgz::layers::wcs_name::{WCS_CONNECTION_NAME_CLASS_ID, WCS_COVERAGE_NAME_CLASS_ID};
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&WCS_COVERAGE_NAME_CLASS_ID, 17);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([1, 0, 0, 0, b'c', 0, 0, 0]);
    bytes.extend(WCS_CONNECTION_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::WcsCoverage(name) = *body else {
        panic!("应读取 WCS 覆盖名称");
    };
    assert_eq!(name.identifier, "c");
    let connection = name.connection.body.unwrap();
    assert_eq!(connection.version, 3);
    assert!(matches!(
        connection.extra_properties.unwrap().entry,
        mxd2qgz::storage::object_refs::ObjectEntry10_1::BackReference { key: 19, .. }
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
fn feature_bookmark_preserves_ogc_connection_types() {
    use mxd2qgz::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1;
    use mxd2qgz::layers::wcs_name::{
        WCS_CONNECTION_NAME_CLASS_ID, WMS_CONNECTION_NAME_CLASS_ID, WMTS_CONNECTION_NAME_CLASS_ID,
    };
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for class in [
        WCS_CONNECTION_NAME_CLASS_ID,
        WMS_CONNECTION_NAME_CLASS_ID,
        WMTS_CONNECTION_NAME_CLASS_ID,
    ] {
        let mut bytes = bookmark_header_10_1(&class, 17);
        bytes.extend(3_u16.to_le_bytes());
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(18_u32.to_le_bytes());
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
            panic!("应读取 OGC 名称");
        };
        let RasterDatasetNameEntryBody10_1::OgcConnection(name) = *body else {
            panic!("应读取 OGC 连接");
        };
        assert_eq!(name.class_id, class);
        assert_eq!(name.version, 3);
        assert!(matches!(
            name.extra_properties.unwrap().entry,
            ObjectEntry10_1::BackReference { key: 18, .. }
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
}

#[test]
fn feature_bookmark_reads_raster_type_name_with_mosaic_dataset() {
    use mxd2qgz::layers::raster_dataset_name::{
        MOSAIC_DATASET_NAME_CLASS_ID, RASTER_TYPE_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    };

    let mut bytes = bookmark_header_10_1(&RASTER_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("名称字符串"));
    bytes.extend(bookmark_string_10_1("栅格类型"));
    bytes.extend((-7_i32).to_le_bytes());
    bytes.extend(MOSAIC_DATASET_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("镶嵌"));
    bytes.extend(bookmark_string_10_1("数据集"));
    bytes.extend([0; 16]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::RasterDatasetName(body) = result.name_object else {
        panic!("应读取栅格名称");
    };
    let RasterDatasetNameEntryBody10_1::RasterType(name) = *body else {
        panic!("应读取栅格类型名称");
    };
    assert_eq!(name.name_string, "名称字符串");
    assert_eq!(name.name, "栅格类型");
    assert_eq!(name.instance_id, -7);
    assert_eq!(
        name.mosaic_dataset.body.unwrap().strings,
        ["镶嵌", "数据集"]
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

#[test]
fn feature_bookmark_reads_network_dataset_name() {
    use mxd2qgz::layers::na_layer::NETWORK_DATASET_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&NETWORK_DATASET_NAME_CLASS_ID, 17);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("路网"));
    bytes.extend(bookmark_string_10_1("数据集"));
    bytes.extend([0; 32]);
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
    let BookmarkNameEntry10_1::NetworkDatasetName(name) = result.name_object else {
        panic!("应读取网络数据集名称");
    };
    assert_eq!(name.version, 1);
    assert_eq!(name.name, "路网");
    assert_eq!(name.second_string, "数据集");
    assert!(name.dataset.1.is_none() && name.workspace.1.is_none());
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
fn feature_bookmark_reads_tin_and_terrain_names() {
    use mxd2qgz::layers::scene_layer_properties::TIN_NAME_CLASS_ID;
    use mxd2qgz::layers::terrain_layer::TERRAIN_NAME_CLASS_ID;

    for class in [TIN_NAME_CLASS_ID, TERRAIN_NAME_CLASS_ID] {
        let mut bytes = bookmark_header_10_1(&class, 17);
        bytes.extend(1_u16.to_le_bytes());
        for value in ["地表", "数据", "名称"] {
            bytes.extend(bookmark_string_10_1(value));
        }
        bytes.extend([0; 16]);
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let strings = match (class, result.name_object) {
            (TIN_NAME_CLASS_ID, BookmarkNameEntry10_1::TinName(name)) => name.strings,
            (TERRAIN_NAME_CLASS_ID, BookmarkNameEntry10_1::TerrainName(name)) => name.strings,
            _ => panic!("应保留地表名称的原始类型"),
        };
        assert_eq!(strings, ["地表", "数据", "名称"]);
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
fn feature_bookmark_reads_las_dataset_name_and_workspace() {
    use mxd2qgz::layers::raster_dataset_name::RasterDatasetWorkspaceSlot10_1;
    use mxd2qgz::maps::map_surround::LAS_DATASET_NAME_CLASS_ID;
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&LAS_DATASET_NAME_CLASS_ID, 17);
    let version_offset = bytes.len();
    bytes.extend((-1_i16).to_le_bytes());
    for value in ["点云", "路径", "名称"] {
        bytes.extend(bookmark_string_10_1(value));
    }
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for value in ["工作空间", "", ""] {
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
    let BookmarkNameEntry10_1::LasDatasetName(name) = result.name_object else {
        panic!("应读取 LAS 数据集名称");
    };
    assert_eq!(name.version, -1);
    assert_eq!(name.strings, ["点云", "路径", "名称"]);
    assert!(matches!(
        name.workspace,
        RasterDatasetWorkspaceSlot10_1::WorkspaceName(workspace)
            if workspace.path == "工作空间" && workspace.key == 18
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
fn feature_bookmark_reads_cadastral_fabric_name() {
    use mxd2qgz::layers::raster_dataset_name::RasterDatasetWorkspaceSlot10_1;
    use mxd2qgz::maps::map_surround::CADASTRAL_FABRIC_NAME_CLASS_ID;
    use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;

    let mut bytes = bookmark_header_10_1(&CADASTRAL_FABRIC_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(bookmark_string_10_1("地籍"));
    bytes.extend(bookmark_string_10_1("名称"));
    let dataset_offset = bytes.len();
    bytes.extend([0; 16]);
    bytes.extend(WORKSPACE_NAME_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    for value in ["工作空间", "", ""] {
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
    let BookmarkNameEntry10_1::CadastralFabricName(name) = result.name_object else {
        panic!("应读取地籍数据集名称");
    };
    assert_eq!(name.version, 1);
    assert_eq!(name.strings, ["地籍", "名称"]);
    assert!(matches!(name.dataset, DatasetNameMoreSlot10_1::Null));
    assert!(matches!(
        name.workspace,
        RasterDatasetWorkspaceSlot10_1::WorkspaceName(workspace)
            if workspace.path == "工作空间" && workspace.key == 18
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

    bytes[dataset_offset..dataset_offset + 16].fill(0xaa);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let err = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(err.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn feature_bookmark_reads_ags_server_names() {
    use mxd2qgz::layers::cache_tile_reader::{AGS_SERVER_CONNECTION_NAME, AGS_SERVER_OBJECT_NAME};
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let bstr = [1, 0, 0, 0, b's', 0, 0, 0];
    for class in [AGS_SERVER_CONNECTION_NAME, AGS_SERVER_OBJECT_NAME] {
        let mut bytes = bookmark_header_10_1(&class, 17);
        if class == AGS_SERVER_OBJECT_NAME {
            bytes.extend(3_i16.to_le_bytes());
            bytes.extend(bstr.repeat(3));
            bytes.extend(AGS_SERVER_CONNECTION_NAME);
            bytes.extend(18_u32.to_le_bytes());
        }
        bytes.extend(2_i16.to_le_bytes());
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(19_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(bookmark_string_10_1("连接"));
        if class == AGS_SERVER_OBJECT_NAME {
            bytes.extend(bstr.repeat(3));
        }
        bytes.extend(bookmark_string_10_1("书签"));
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap();
        let connection = match (class, result.name_object) {
            (AGS_SERVER_OBJECT_NAME, BookmarkNameEntry10_1::AgsServerObjectName(name)) => {
                assert_eq!(name.strings, ["s", "s", "s"]);
                assert_eq!(name.extra_strings.unwrap(), ["s", "s"]);
                assert_eq!(name.last_string.as_deref(), Some("s"));
                assert!(refs.contains(18));
                name.connection.body.unwrap()
            }
            (AGS_SERVER_CONNECTION_NAME, BookmarkNameEntry10_1::AgsServerConnectionName(name)) => {
                name
            }
            _ => panic!("应保留 AGS 名称的原始类型"),
        };
        assert_eq!(connection.version, 2);
        assert_eq!(connection.extra_string.as_deref(), Some("连接"));
        assert_eq!(connection.properties.body.unwrap().count, 0);
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), end);
        assert!(refs.contains(17) && refs.contains(19));

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}
