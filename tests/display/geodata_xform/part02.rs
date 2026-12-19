//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn composite_uses_one_table_for_nested_bodies_and_references() {
    let mut bytes = Vec::new();
    header(&mut bytes, COMPOSITE_XFORM_CLASS_ID, 51);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    header(&mut bytes, IDENTITY_XFORM_CLASS_ID, 52);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 16]); // Identity 的空空间参考。
    header(&mut bytes, IDENTITY_XFORM_CLASS_ID, 52);
    bytes.extend(31_u16.to_le_bytes());
    for cut in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    bytes.push(0x95);
    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap();
    let GeodataXformBody10_1::Composite {
        children, short_34, ..
    } = *slot.body.unwrap()
    else {
        panic!("应读为复合变换");
    };
    assert!(matches!(
        children[0].body.as_deref(),
        Some(GeodataXformBody10_1::Identity { .. })
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 52, .. }
    ));
    assert_eq!(short_34, Some(31));
    assert_eq!(reader.read_bytes(1).unwrap(), [0x95]);
    assert_eq!(refs.len(), 2);
}

#[test]
fn polynomial_reads_point_and_coefficient_arrays_in_native_order() {
    let mut bytes = Vec::new();
    header(&mut bytes, POLYNOMIAL_XFORM_CLASS_ID, 1);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    for flag in [1_i32, -1, 1] {
        bytes.extend(flag.to_le_bytes());
    }
    for value in 1..=18 {
        bytes.extend((value as f64).to_le_bytes());
    }
    bytes.extend(4_u32.to_le_bytes());
    bytes.extend([b'P', 0, 0, 0]);
    bytes.push(0x87);
    let mut reader = Reader::new(&bytes);
    let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut RefTable10_1::new()).unwrap();
    let GeodataXformBody10_1::Polynomial(body) = *slot.body.unwrap() else {
        panic!("应读为多项式变换");
    };
    assert_eq!(
        body.point_arrays.unwrap(),
        [vec![[1.0, 2.0]], vec![[3.0, 4.0]]]
    );
    assert_eq!(
        body.coefficients_e4.unwrap(),
        [vec![5.0, 6.0], vec![7.0, 8.0]]
    );
    assert_eq!(
        body.coefficients_e8.unwrap(),
        [vec![9.0, 10.0], vec![11.0, 12.0]]
    );
    assert_eq!(
        body.arrays_c8_cc.unwrap(),
        [vec![13.0, 14.0, 15.0], vec![16.0, 17.0, 18.0]]
    );
    assert_eq!(body.name.as_deref(), Some("P"));
    assert_eq!(reader.read_bytes(1).unwrap(), [0x87]);

    // 同一位置的有符号计数若异常，不能借用后续字节或保留对象键。
    for n in [-1, i32::MAX] {
        let mut bad = bytes.clone();
        bad[44..48].copy_from_slice(&n.to_le_bytes());
        let mut reader = Reader::new(&bad);
        let mut refs = RefTable10_1::new();
        assert!(read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn composite_rejects_excessive_nesting_before_committing_keys() {
    let mut bytes = Vec::new();
    for key in 1..=25 {
        header(&mut bytes, COMPOSITE_XFORM_CLASS_ID, key);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
    }
    bytes.extend([0; 16]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let err = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap_err();
    assert!(err.to_string().contains("嵌套深度"));
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn projective_geometry_compatibility_layout_preserves_outer_fields() {
    use mxd2qgz::objects::geodata_xform::{
        GEOMETRIC_XFORM_CLASS_ID, GeometricTransformation10_1, PROJECTIVE_XFORM_CLASS_ID,
    };
    use mxd2qgz::objects::geometry::{GeometryBody10_1, MULTIPOINT_CLASS_ID};

    let mut bytes = Vec::new();
    header(&mut bytes, GEOMETRIC_XFORM_CLASS_ID, 120);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 32]); // 空空间参考和集合。
    bytes.push(1);
    header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 121);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    header(&mut bytes, MULTIPOINT_CLASS_ID, 122);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(4_u32.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([0; 16]);
    let count_offset = bytes.len();
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    let points = [[[1., 2.], [3., 4.]], [[-1., -2.], [-3., -4.]]];
    for value in points.into_iter().flatten().flatten() {
        bytes.extend(f64::to_le_bytes(value));
    }
    bytes.extend(1.25_f64.to_le_bytes());
    for end in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        let mut refs = RefTable10_1::new();
        assert!(read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut oversized = bytes.clone();
    oversized[count_offset..count_offset + 4].copy_from_slice(&i32::MAX.to_le_bytes());
    let mut reader = Reader::new(&oversized);
    let mut refs = RefTable10_1::new();
    assert!(read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    bytes.push(0x5a);
    let mut reader = Reader::new(&bytes);
    let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap();
    let GeodataXformBody10_1::Geometric(geometric) = *slot.body.unwrap() else {
        panic!("应读取 GeometricXform");
    };
    let GeometricTransformation10_1::RasterObject { body, .. } = geometric.transformation else {
        panic!("应读取 GeometricXform 的栅格变换对象");
    };
    let GeodataXformBody10_1::Projective(projective) = *body else {
        panic!("应读取 ProjectiveXform");
    };
    assert_eq!(geometric.double_ac, Some(1.25));
    assert_eq!(projective.point_count, 2);
    assert_eq!(projective.point_arrays.unwrap(), points.map(Vec::from));
    assert!(matches!(
        projective.geometry.body.as_deref(),
        Some(GeometryBody10_1::Multipoint(_))
    ));
    assert!(refs.contains(120) && refs.contains(121) && refs.contains(122));
    assert_eq!(reader.read_bytes(1).unwrap(), [0x5a]);
}

#[test]
fn projective_xform_reads_geometry_collections_before_control_points() {
    use mxd2qgz::objects::geodata_xform::PROJECTIVE_XFORM_CLASS_ID;
    use mxd2qgz::objects::geometry::{
        GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, MULTIPATCH_CLASS_ID,
    };

    for class in [GEOMETRY_BAG_CLASS_ID, MULTIPATCH_CLASS_ID] {
        let mut bytes = Vec::new();
        header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 80);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        header(&mut bytes, class, 81);
        if class == GEOMETRY_BAG_CLASS_ID {
            bytes.extend([0; 2 + 4 + 16 + 16 + 1]);
        } else {
            let mut record = 0x1f_u32.to_le_bytes().to_vec();
            record.extend([0; 32]);
            for value in [1_u32, 3, 0, 0x100] {
                record.extend(value.to_le_bytes());
            }
            record.extend([0; 11 * 8]);
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend((record.len() as u32).to_le_bytes());
            bytes.extend(record);
            bytes.extend([0; 16]);
        }
        bytes.extend([0; 8]);
        let end = bytes.len();
        bytes.push(0xaa);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let slot = read_geodata_xform_slot_10_1(&mut reader, 256, &mut refs).unwrap();
        let GeodataXformBody10_1::Projective(body) = *slot.body.unwrap() else {
            panic!("缺少 ProjectiveXform");
        };
        assert!(matches!(
            (class, body.geometry.body.as_deref()),
            (
                GEOMETRY_BAG_CLASS_ID,
                Some(GeometryBody10_1::GeometryBag(_))
            ) | (MULTIPATCH_CLASS_ID, Some(GeometryBody10_1::MultiPatch(_)))
        ));
        assert_eq!(body.point_count, 0);
        assert_eq!(reader.position(), end);
        assert!(refs.contains(80) && refs.contains(81));

        let mut reader = Reader::new(&bytes[..end - 1]);
        let mut refs = RefTable10_1::new();
        assert!(read_geodata_xform_slot_10_1(&mut reader, 256, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn projective_geometry_reference_checks_the_registered_class() {
    use mxd2qgz::objects::geodata_xform::PROJECTIVE_XFORM_CLASS_ID;
    use mxd2qgz::objects::geometry::{MULTIPOINT_CLASS_ID, POINT_CLASS_ID};
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    for class_id in [Some(MULTIPOINT_CLASS_ID), Some(POINT_CLASS_ID), None] {
        let mut refs = RefTable10_1::new();
        if let Some(class_id) = class_id {
            let mut previous = Vec::new();
            header(&mut previous, class_id, 71);
            read_object_entry_10_1(&mut Reader::new(&previous), &mut refs).unwrap();
        } else {
            refs.register(71);
        }
        let before = refs.clone();
        let mut bytes = Vec::new();
        header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 80);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]);
        header(&mut bytes, MULTIPOINT_CLASS_ID, 71);
        bytes.extend([0; 8]);
        let mut reader = Reader::new(&bytes);
        let result = read_geodata_xform_slot_10_1(&mut reader, 128, &mut refs);
        if class_id == Some(MULTIPOINT_CLASS_ID) {
            let GeodataXformBody10_1::Projective(body) = *result.unwrap().body.unwrap() else {
                panic!("缺少 ProjectiveXform");
            };
            assert!(matches!(
                body.geometry.entry,
                ObjectEntry10_1::BackReference {
                    class_id: MULTIPOINT_CLASS_ID,
                    key: 71,
                }
            ));
            assert_eq!(reader.position(), bytes.len());
        } else {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn projective_xform_reads_explicit_projection_references_in_both_positions() {
    use mxd2qgz::objects::geodata_xform::{
        PROJECTIVE_TRANSFORMATION_2D_CLASS_ID, PROJECTIVE_XFORM_CLASS_ID,
    };
    use mxd2qgz::objects::geometry::{MULTIPOINT_CLASS_ID, POINT_CLASS_ID};

    for (geometry_present, empty_transform) in [(false, true), (false, false), (true, false)] {
        let mut bytes = Vec::new();
        header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 80);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 16]); // 空空间参考。
        if geometry_present {
            header(&mut bytes, MULTIPOINT_CLASS_ID, 81);
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(4_u32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes.extend([0; 16]);
        }
        let transform_offset = bytes.len();
        if empty_transform {
            bytes.extend([0; 16]);
        } else {
            header(&mut bytes, POINT_CLASS_ID, 75);
        }
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        for coordinate in [1.25_f64, 2.0, 3.0, -4.0] {
            bytes.extend(coordinate.to_le_bytes());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut refs = RefTable10_1::new();
        let mut definition = Vec::new();
        header(&mut definition, PROJECTIVE_TRANSFORMATION_2D_CLASS_ID, 75);
        mxd2qgz::storage::object_refs::read_object_entry_10_1(
            &mut Reader::new(&definition),
            &mut refs,
        )
        .unwrap();
        let mut reader = Reader::new(&bytes);
        let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap();
        let GeodataXformBody10_1::Projective(body) = *slot.body.unwrap() else {
            panic!("应读取 ProjectiveXform");
        };
        assert_eq!(body.geometry.body.is_some(), geometry_present);
        assert_eq!(
            body.transformation,
            (!empty_transform).then_some(ObjectEntry10_1::BackReference {
                class_id: PROJECTIVE_TRANSFORMATION_2D_CLASS_ID,
                key: 75,
            })
        );
        assert_eq!(
            body.point_arrays.unwrap(),
            [vec![[1.25, 2.0]], vec![[3.0, -4.0]]]
        );
        assert_eq!(reader.position(), end);
        assert_eq!(refs.contains(81), geometry_present);

        if !empty_transform {
            let mut wrong_bytes = bytes.clone();
            wrong_bytes[transform_offset..transform_offset + 16]
                .copy_from_slice(&PROJECTIVE_TRANSFORMATION_2D_CLASS_ID);
            let mut wrong_header = Vec::new();
            header(&mut wrong_header, MULTIPOINT_CLASS_ID, 75);
            let mut wrong_refs = RefTable10_1::new();
            mxd2qgz::storage::object_refs::read_object_entry_10_1(
                &mut Reader::new(&wrong_header),
                &mut wrong_refs,
            )
            .unwrap();
            let before = wrong_refs.clone();
            let mut wrong_reader = Reader::new(&wrong_bytes);
            assert!(
                read_geodata_xform_slot_10_1(&mut wrong_reader, 4096, &mut wrong_refs).is_err()
            );
            assert_eq!(wrong_reader.position(), 0);
            assert_eq!(wrong_refs, before);

            let mut reader = Reader::new(&wrong_bytes);
            let mut refs = RefTable10_1::new();
            let error = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap_err();
            assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            mxd2qgz::storage::object_refs::read_object_entry_10_1(
                &mut Reader::new(&definition),
                &mut refs,
            )
            .unwrap();
            assert!(
                read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).is_err(),
                "{cut}"
            );
            assert_eq!(reader.position(), 0);
            assert_eq!(refs.len(), 1);
        }
    }
}

#[test]
fn geometric_object_branch_reuses_other_module_xform_and_limits_nesting() {
    use mxd2qgz::objects::geodata_xform::{
        GEOMETRIC_XFORM_CLASS_ID, GeometricTransformation10_1, SPLINE_XFORM_CLASS_ID,
    };

    fn geometric_header(bytes: &mut Vec<u8>, key: u32) {
        header(bytes, GEOMETRIC_XFORM_CLASS_ID, key);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 32]);
        bytes.push(1);
    }

    let mut fixture = Vec::new();
    geometric_header(&mut fixture, 50);
    let spline_offset = fixture.len();
    header(&mut fixture, SPLINE_XFORM_CLASS_ID, 90);
    fixture.extend(1_i32.to_le_bytes());
    fixture.extend([0; 48]);
    let mut reader = Reader::new(&fixture);
    let mut refs = RefTable10_1::new();
    let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap();
    let GeodataXformBody10_1::Geometric(geometric) = *slot.body.unwrap() else {
        panic!("应读取 GeometricXform");
    };
    assert!(matches!(
        geometric.transformation,
        GeometricTransformation10_1::RasterObject { body, .. }
            if matches!(*body, GeodataXformBody10_1::Spline { version: 1, .. })
    ));
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(50) && refs.contains(90));

    let mut bytes = Vec::new();
    for key in 50..66 {
        geometric_header(&mut bytes, key);
    }
    bytes.extend(&fixture[spline_offset..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn projective_preserves_negative_count_when_arrays_are_absent() {
    use mxd2qgz::objects::geodata_xform::PROJECTIVE_XFORM_CLASS_ID;

    for flag in [0_i32, 1] {
        let mut bytes = Vec::new();
        header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 80);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([0; 32]);
        bytes.extend((-1_i32).to_le_bytes());
        bytes.extend(flag.to_le_bytes());
        let end = bytes.len();
        bytes.push(0xaa);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_geodata_xform_slot_10_1(&mut reader, 256, &mut refs);
        if flag == 0 {
            let GeodataXformBody10_1::Projective(body) = *result.unwrap().body.unwrap() else {
                panic!("缺少 ProjectiveXform");
            };
            assert_eq!(body.point_count, -1);
            assert!(body.point_arrays.is_none());
            assert_eq!(reader.position(), end);
            assert!(refs.contains(80));
        } else {
            assert!(result.is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn unbounded_projective_empty_third_slot_is_rejected_as_ambiguous() {
    use mxd2qgz::objects::geodata_xform::PROJECTIVE_XFORM_CLASS_ID;

    let mut bytes = Vec::new();
    header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 80);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]); // 空空间参考。
    bytes.extend([0; 16]); // 空几何集合。
    bytes.extend([0; 16]); // Load 布局的空投影变换第三槽。
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    for coordinate in [1.25_f64, 2.0, 3.0, -4.0] {
        bytes.extend(coordinate.to_le_bytes());
    }

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn unbounded_projective_two_slot_zero_tail_remains_readable() {
    use mxd2qgz::objects::geodata_xform::PROJECTIVE_XFORM_CLASS_ID;

    let mut bytes = Vec::new();
    header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 80);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 32]); // 空空间参考与空第二个对象槽。
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0x5a);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap();
    let GeodataXformBody10_1::Projective(body) = *slot.body.unwrap() else {
        panic!("缺少 ProjectiveXform");
    };
    assert_eq!(body.point_count, 0);
    assert_eq!(body.points_flag, 0);
    assert_eq!(reader.read_bytes(1).unwrap(), [0x5a]);
    assert!(refs.contains(80));
}

#[test]
fn geodata_xform_back_reference_requires_registered_class() {
    let mut bytes = Vec::new();
    header(&mut bytes, IDENTITY_XFORM_CLASS_ID, 75);
    let mut refs = RefTable10_1::new();
    refs.register(75);
    let saved = refs.clone();
    let mut reader = Reader::new(&bytes);
    let error = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("IGeodataXform 回引键 75 缺少登记类")
    );
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, saved);

    let mut refs = RefTable10_1::new();
    mxd2qgz::storage::object_refs::read_object_entry_10_1(&mut Reader::new(&bytes), &mut refs)
        .unwrap();
    bytes[..16].fill(0x81);
    let mut reader = Reader::new(&bytes);
    let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert_eq!(
        slot.entry,
        ObjectEntry10_1::BackReference {
            class_id: IDENTITY_XFORM_CLASS_ID,
            key: 75
        }
    );
    assert!(slot.body.is_none());
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn projective_control_points_can_contain_a_registered_transform_key() {
    use mxd2qgz::objects::geodata_xform::{
        PROJECTIVE_TRANSFORMATION_2D_CLASS_ID, PROJECTIVE_XFORM_CLASS_ID,
    };
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let key = 75_u32;
    let mut definition = Vec::new();
    header(&mut definition, PROJECTIVE_TRANSFORMATION_2D_CLASS_ID, key);
    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&definition), &mut refs).unwrap();

    let mut bytes = Vec::new();
    header(&mut bytes, PROJECTIVE_XFORM_CLASS_ID, 80);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 32]); // 空空间参考与空几何。
    let controls = bytes.len();
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    let y = f64::from_bits(2.0_f64.to_bits() | u64::from(key));
    for value in [1.25, y, 3.0, -4.0] {
        bytes.extend(value.to_le_bytes());
    }
    assert_eq!(&bytes[controls + 16..controls + 20], &key.to_le_bytes());
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let slot = read_geodata_xform_slot_10_1(&mut reader, 4096, &mut refs).unwrap();
    let GeodataXformBody10_1::Projective(body) = *slot.body.unwrap() else {
        panic!("应读取 ProjectiveXform");
    };
    assert!(body.transformation.is_none());
    assert_eq!(
        body.point_arrays.unwrap(),
        [vec![[1.25, y]], vec![[3.0, -4.0]]]
    );
    assert_eq!(reader.read_bytes(1).unwrap(), [0xa5]);
    assert!(refs.contains(key) && refs.contains(80));
}
