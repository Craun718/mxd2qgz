//! GPRangeDomain 对象端点的共享引用表与异常边界回归。

use super::common::*;

struct RangeBookmarkFixture {
    bytes: Vec<u8>,
    first_class_offset: usize,
    first_body_offset: usize,
    second_class_offset: usize,
    second_key_offset: usize,
    end: usize,
}

/// 构造旧拓扑书签中的 GPRangeDomain。首端点在 `body` 为 `None` 时只含
/// 对象头，供共享表中已存在键 19 的回引用例使用；第二端点始终回引键 19。
fn range_bookmark(class_id: &[u8; 16], body: Option<&[u8]>) -> RangeBookmarkFixture {
    use mxd2qgz::maps::map_surround::{
        GP_RANGE_DOMAIN_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
    };

    let mut bytes = bookmark_header_10_1(&GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID, 17);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(GP_RANGE_DOMAIN_CLASS_ID);
    bytes.extend(18_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(5_u32.to_le_bytes());

    bytes.extend(13_u16.to_le_bytes());
    let first_class_offset = bytes.len();
    bytes.extend(class_id);
    bytes.extend(19_u32.to_le_bytes());
    let first_body_offset = bytes.len();
    if let Some(body) = body {
        bytes.extend(body);
    }

    bytes.extend(13_u16.to_le_bytes());
    let second_class_offset = bytes.len();
    bytes.extend(class_id);
    bytes.extend(19_u32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("拓扑"));
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend(bookmark_string_10_1("书签"));
    let end = bytes.len();
    bytes.push(0xa5);
    let second_key_offset = second_class_offset + 16;

    RangeBookmarkFixture {
        bytes,
        first_class_offset,
        first_body_offset,
        second_class_offset,
        second_key_offset,
        end,
    }
}

fn uid_endpoint_body() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.push(0);
    bytes.extend([0; 16]);
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

fn point_endpoint_body() -> Vec<u8> {
    // 同版 Geometry.dll 原生工厂保存的默认 Point v2，长度 20 的记录与
    // 空空间引用槽合计 42 字节。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(0xffef_ffff_ffff_ffff_u64.to_le_bytes().repeat(2));
    bytes.extend([0; 16]);
    bytes
}

/// 用公开对象头读取接口预置类身份，模拟同一 ObjectStream 会话的较早流。
fn table_with_class(class_id: [u8; 16], key: u32) -> RefTable10_1 {
    use mxd2qgz::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};

    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    assert!(matches!(
        read_object_entry_10_1(&mut reader, &mut table).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: actual,
            key: actual_key,
        } if actual == class_id && actual_key == key
    ));
    table
}

fn unrelated_table() -> RefTable10_1 {
    let mut table = RefTable10_1::new();
    assert!(!table.register(81));
    assert!(!table.register(82));
    table
}

fn assert_prefix_truncation_rolls_back(bytes: &[u8], end: usize, existing: &RefTable10_1) {
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = existing.clone();
        assert!(
            read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).is_err(),
            "截断位置 {cut}"
        );
        assert_eq!(reader.position(), 0, "截断位置 {cut}");
        assert_eq!(refs, *existing, "截断位置 {cut}");
    }
}

#[test]
fn gp_range_domain_uid_and_point_endpoints_preserve_bodies_and_rollback() {
    use mxd2qgz::layers::feature_layer_tail::{UID_CLASS_ID, UidBody10_1};
    use mxd2qgz::maps::map_surround::GpTopoDomain10_1;
    use mxd2qgz::objects::geometry::{GeometryBody10_1, POINT_CLASS_ID};
    use mxd2qgz::objects::property_set::PropertyValueObjectStream10_1;
    use mxd2qgz::stream::variant_stream::{VariantObjectHeader10_1, VariantValue10_1};

    for (class_id, endpoint) in [
        (UID_CLASS_ID, uid_endpoint_body()),
        (POINT_CLASS_ID, point_endpoint_body()),
    ] {
        let fixture = range_bookmark(&class_id, Some(&endpoint));
        let mut reader = Reader::new(&fixture.bytes);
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
                header: VariantObjectHeader10_1 {
                    class_id: actual,
                    key: Some(19),
                },
                ..
            } if *actual == class_id
        ));
        let VariantValue10_1::Object { body, .. } = &bounds[0] else {
            panic!("应读取首对象端点");
        };
        match body.as_ref() {
            PropertyValueObjectStream10_1::Uid(uid) => {
                assert_eq!(class_id, UID_CLASS_ID);
                assert_eq!(
                    uid,
                    &UidBody10_1 {
                        key: 19,
                        version: 1,
                        flag: 0,
                        guid: [0; 16],
                        value_18: 0,
                    }
                );
            }
            PropertyValueObjectStream10_1::Geometry(point) => {
                assert_eq!(class_id, POINT_CLASS_ID);
                assert_eq!(point.key, 19);
                assert_eq!(point.bytes(), endpoint.as_slice());
                let GeometryBody10_1::Point(point_body) = point.body() else {
                    panic!("应读取 Point 正文");
                };
                assert_eq!(point_body.version, 2);
                assert_eq!(point_body.record.kind, 1);
                assert_eq!(
                    point_body.record.x.unwrap().to_bits(),
                    0xffef_ffff_ffff_ffff
                );
                assert_eq!(
                    point_body.record.y.unwrap().to_bits(),
                    0xffef_ffff_ffff_ffff
                );
                assert!(point_body.spatial_reference.is_some());
            }
            _ => panic!("端点对象类与正文不匹配"),
        }
        assert_eq!(
            bounds[1],
            VariantValue10_1::BackReference {
                value_type: 13,
                class_id,
                key: 19,
            }
        );
        assert_eq!(result.name, "书签");
        assert_eq!(reader.position(), fixture.end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
        assert!(refs.contains(17) && refs.contains(18) && refs.contains(19));

        assert_prefix_truncation_rolls_back(&fixture.bytes, fixture.end, &RefTable10_1::new());
        assert_prefix_truncation_rolls_back(&fixture.bytes, fixture.end, &unrelated_table());
    }
}

#[test]
fn gp_range_domain_existing_keys_make_three_object_classes_back_references() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use mxd2qgz::maps::map_surround::GpTopoDomain10_1;
    use mxd2qgz::objects::geometry::POINT_CLASS_ID;
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
    use mxd2qgz::stream::variant_stream::VariantValue10_1;

    for class_id in [PROPERTY_SET_CLASS_ID, UID_CLASS_ID, POINT_CLASS_ID] {
        // 键 19 已由同一会话的前一流登记，本流两个端点都只有对象头。
        let existing = table_with_class(class_id, 19);
        let fixture = range_bookmark(&class_id, None);
        let mut reader = Reader::new(&fixture.bytes);
        let mut refs = existing.clone();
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
        let expected = VariantValue10_1::BackReference {
            value_type: 13,
            class_id,
            key: 19,
        };
        assert_eq!(bounds, &[expected.clone(), expected]);
        assert!(refs.contains(19));
        assert!(refs.contains(17) && refs.contains(18));
        assert_eq!(reader.position(), fixture.end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

        assert_prefix_truncation_rolls_back(&fixture.bytes, fixture.end, &existing);
    }
}

#[test]
fn gp_range_domain_unknown_endpoint_class_rolls_back_staged_keys() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;
    use std::io::ErrorKind;

    let existing = unrelated_table();
    for unknown_first in [true, false] {
        let fixture = range_bookmark(&UID_CLASS_ID, Some(&uid_endpoint_body()));
        let mut bytes = fixture.bytes.clone();
        if unknown_first {
            bytes[fixture.first_class_offset..fixture.first_class_offset + 16].fill(0xaa);
        } else {
            bytes[fixture.second_class_offset..fixture.second_class_offset + 16].fill(0xaa);
            // 新键避免被识别为首端点的回引，从而确实进入未知类正文分派。
            bytes[fixture.second_key_offset..fixture.second_key_offset + 4]
                .copy_from_slice(&20_u32.to_le_bytes());
        }

        let mut reader = Reader::new(&bytes);
        let mut refs = existing.clone();
        let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, existing);
    }
}

#[test]
fn gp_range_domain_point_uses_exact_resource_and_record_limits() {
    use mxd2qgz::objects::geometry::POINT_CLASS_ID;
    use std::io::ErrorKind;

    let endpoint = point_endpoint_body();
    assert_eq!(endpoint.len(), 42);
    let fixture = range_bookmark(&POINT_CLASS_ID, Some(&endpoint));

    // Point 的有界子窗口恰好覆盖 42 字节正文；少一字节会在空空间引用槽
    // 截断，且外层书签事务不得登记键 17、18、19。
    let mut reader = Reader::new(&fixture.bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_bookmark_10_1(&mut reader, 42, &mut refs).unwrap();
    assert_eq!(result.name, "书签");
    assert_eq!(reader.position(), fixture.end);
    assert!(refs.contains(19));

    let mut reader = Reader::new(&fixture.bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_feature_bookmark_10_1(&mut reader, 41, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut invalid = fixture.bytes.clone();
    invalid[fixture.first_body_offset + 2..fixture.first_body_offset + 6]
        .copy_from_slice(&81_u32.to_le_bytes());
    let mut reader = Reader::new(&invalid);
    let mut refs = RefTable10_1::new();
    let error = read_feature_bookmark_10_1(&mut reader, 1024, &mut refs).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}
