//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn geometry_bag_references_check_the_registered_geometry_class() {
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut header = PROPERTY_SET_CLASS_ID.to_vec();
    header.extend(90_u32.to_le_bytes());
    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
    for is_member in [false, true] {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(i32::from(is_member).to_le_bytes());
        if is_member {
            bytes.extend([0; 16]);
        }
        bytes.extend(POINT_CLASS_ID);
        bytes.extend(90_u32.to_le_bytes());
        bytes.extend([0; 17]);
        let mut reader = Reader::new(&bytes);
        let error = read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), 1);
        assert!(refs.contains(90));
    }
}

#[test]
fn geometry_bag_negative_count_skips_members_and_reads_the_tail() {
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend([0; 32]); // 空缓存几何及空空间参考。
    bytes.extend([3, 0xab]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let GeometryBody10_1::GeometryBag(body) =
        read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs).unwrap()
    else {
        panic!("应读取 GeometryBag");
    };
    assert_eq!(body.declared_member_count, -1);
    assert!(body.members.is_empty());
    assert_eq!(body.spatial_reference, SpatialReferenceEntry10_1::Null);
    assert_eq!(body.flags_byte, 3);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xab]);
    assert!(refs.is_empty());
}

#[test]
fn geometry_bag_rejects_invalid_count_unknown_member_and_overdeep_bags() {
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;

    let mut invalid_version = 2_u16.to_le_bytes().to_vec();
    invalid_version.extend([0; 37]);
    let mut reader = Reader::new(&invalid_version);
    let mut refs = RefTable10_1::new();
    assert!(read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut invalid_count = vec![0, 0];
    invalid_count.extend(i32::MAX.to_le_bytes());
    let mut unknown_member = vec![0, 0, 1, 0, 0, 0];
    unknown_member.extend([0; 16]);
    unknown_member.extend([0x55; 16]);
    unknown_member.extend(12_u32.to_le_bytes());

    let mut deep = vec![0; 2 + 4 + 16 + 16 + 1];
    for key in 1_u32..=32 {
        let mut parent = vec![0, 0, 1, 0, 0, 0];
        parent.extend([0; 16]);
        parent.extend(GEOMETRY_BAG_CLASS_ID);
        parent.extend(key.to_le_bytes());
        parent.extend(deep);
        parent.extend([0; 17]);
        deep = parent;
    }
    for (bytes, kind) in [
        (invalid_count, ErrorKind::InvalidData),
        (unknown_member, ErrorKind::Unsupported),
        (deep, ErrorKind::InvalidData),
    ] {
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert_eq!(
            read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs)
                .unwrap_err()
                .kind(),
            kind
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn multi_patch_keeps_bounded_record_and_reads_spatial_reference_in_both_versions() {
    use mxd2qgz::objects::geometry::MULTIPATCH_CLASS_ID;

    for (version, record) in [
        (
            1_u16,
            &[
                0x39, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0x31, 0x32, 0x33, 0x34,
            ][..],
        ),
        (2, &[0, 0, 0, 0][..]),
    ] {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend((record.len() as u32).to_le_bytes());
        bytes.extend(record);
        bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
        bytes.extend(70_u32.to_le_bytes());
        let end = bytes.len();
        bytes.extend(0x1234_u16.to_le_bytes());
        let mut refs = RefTable10_1::new();
        register_pcs(&mut refs, 70);

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(
                read_geometry_body_10_1(&MULTIPATCH_CLASS_ID, &mut reader, 4096, &mut refs)
                    .is_err()
            );
            assert_eq!(reader.position(), 0);
            assert_eq!(refs.len(), 1);
        }
        let mut reader = Reader::new(&bytes);
        assert!(
            read_geometry_body_10_1(
                &MULTIPATCH_CLASS_ID,
                &mut reader,
                record.len() - 1,
                &mut refs
            )
            .is_err()
        );
        assert_eq!(reader.position(), 0);
        let GeometryBody10_1::MultiPatch(body) =
            read_geometry_body_10_1(&MULTIPATCH_CLASS_ID, &mut reader, 4096, &mut refs).unwrap()
        else {
            panic!("缺少 MultiPatch");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.record_bytes, record);
        assert!(matches!(
            body.spatial_reference,
            SpatialReferenceEntry10_1::BackReference { key: 70, .. }
        ));
        assert_eq!(reader.read_u16_le().unwrap(), 0x1234);
    }
}
