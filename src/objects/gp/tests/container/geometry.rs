use super::*;

#[test]
fn gp_container_schema_reads_native_point_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(POINT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生 Point v2 的默认点记录和空空间参考。
    bytes.extend([2, 0, 20, 0, 0, 0, 1, 0, 0, 0]);
    bytes.extend(0xffef_ffff_ffff_ffff_u64.to_le_bytes().repeat(2));
    bytes.extend([0; 16]);
    bytes.extend(POINT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 114);
    for end in 0..bytes.len() {
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..end]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err(),
            "截断位置 {end}"
        );
    }
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert!(matches!(
        children[0].body.as_deref(),
        Some(GpContainerChild10_1::Point(point)) if point.version == 2
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(refs.registered_class(1), Some(POINT_CLASS_ID));
    assert_eq!(reader.position(), 114);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_polyline_and_polygon() {
    for (class_id, shape_type) in [(POLYLINE_CLASS_ID, 3u32), (POLYGON_CLASS_ID, 5)] {
        let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        // 原生 v2 形状记录，零部件、零点及空空间参考。
        bytes.extend([2, 0, 44, 0, 0, 0]);
        bytes.extend(shape_type.to_le_bytes());
        bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes().repeat(4));
        bytes.extend([0; 8 + 16]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        let end = bytes.len();
        assert_eq!(end, 138);
        for cut in 0..end {
            assert!(
                read_gp_parameter_schema_slot_10_1(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err(),
                "截断位置 {cut}"
            );
        }
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
            panic!("应读取容器模式");
        };
        match (class_id, children[0].body.as_deref()) {
            (POLYLINE_CLASS_ID, Some(GpContainerChild10_1::Polyline(body))) => {
                assert_eq!(body.version, 2);
            }
            (POLYGON_CLASS_ID, Some(GpContainerChild10_1::Polygon(body))) => {
                assert_eq!(body.version, 2);
            }
            _ => panic!("应读取对应几何子项"),
        }
        assert!(matches!(
            children[1].entry,
            ObjectEntry10_1::BackReference { key: 1, .. }
        ));
        assert_eq!(refs.registered_class(1), Some(class_id));
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}

#[test]
fn gp_container_schema_reads_native_geographic_and_projected_references() {
    // 两条原生保存记录中的首个子项正文。
    let geographic = [
        0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8,
        0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00,
        0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01,
        0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8,
        0x7f,
    ];
    let projected = [
        0x06, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00,
        0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00,
        0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01,
        0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f,
    ];
    for (class_id, body, end) in [
        (
            GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID,
            geographic.as_slice(),
            193,
        ),
        (
            PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
            projected.as_slice(),
            177,
        ),
    ] {
        let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(body);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        assert_eq!(bytes.len(), end);
        for cut in 0..end {
            assert!(
                read_gp_parameter_schema_slot_10_1(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err(),
                "截断位置 {cut}"
            );
        }
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
            panic!("应读取容器模式");
        };
        let Some(GpContainerChild10_1::SpatialReference(reference)) = children[0].body.as_deref()
        else {
            panic!("应读取空间参考");
        };
        assert!(matches!(
            (class_id, reference.as_ref()),
            (
                GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID,
                SpatialReferenceEntry10_1::Geographic { key: 1, .. }
            ) | (
                PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
                SpatialReferenceEntry10_1::Projected { key: 1, .. }
            )
        ));
        assert!(matches!(
            children[1].entry,
            ObjectEntry10_1::BackReference { key: 1, .. }
        ));
        assert_eq!(refs.registered_class(1), Some(class_id));
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}

#[test]
fn gp_container_schema_reads_native_unknown_spatial_reference_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生默认 UnknownCoordinateSystem v3 的四个字符串和精度块。
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend(16_u32.to_le_bytes());
    for unit in "Unknown".encode_utf16().chain([0]) {
        bytes.extend(unit.to_le_bytes());
    }
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes().repeat(10));
    bytes.extend(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 194);
    for end in 0..bytes.len() {
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..end]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err(),
            "截断位置 {end}"
        );
    }
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert!(matches!(
        children[0].body.as_deref(),
        Some(GpContainerChild10_1::SpatialReference(body))
            if matches!(body.as_ref(), SpatialReferenceEntry10_1::UnknownCoordinateSystem { key: 1, body }
                if body.save_version == 3 && body.strings[0] == "Unknown")
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(
        refs.registered_class(1),
        Some(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID)
    );
    assert_eq!(reader.position(), 194);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    // 原生 Load 接受 Envelope 的内嵌槽回引前一条坐标系子项。
    bytes[28..32].copy_from_slice(&3_i32.to_le_bytes());
    let mut envelope = ENVELOPE_CLASS_ID.to_vec();
    envelope.extend(2_u32.to_le_bytes());
    envelope.extend(3_u16.to_le_bytes());
    for coord in [1.0_f64, 2.0, 7.0, 9.0] {
        envelope.extend(coord.to_le_bytes());
    }
    envelope.extend(0_u32.to_le_bytes());
    envelope.extend(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
    envelope.extend(1_u32.to_le_bytes());
    bytes.splice(174..174, envelope);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [_, envelope, reference] = children.as_slice() else {
        panic!("应读取三条子项");
    };
    let Some(GpContainerChild10_1::Envelope(envelope)) = envelope.body.as_deref() else {
        panic!("应读取 Envelope");
    };
    assert_eq!(envelope.coords, [1.0, 2.0, 7.0, 9.0]);
    assert!(matches!(
        envelope.spatial_reference,
        Some(SpatialReferenceEntry10_1::BackReference {
            class_id: UNKNOWN_COORDINATE_SYSTEM_CLASS_ID,
            key: 1
        })
    ));
    assert!(matches!(
        reference.entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(reader.position(), 272);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_geometry_bag_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(GEOMETRY_BAG_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生默认 GeometryBag v1，成员计数、缓存、空间参考和标志均为空。
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 4 + 16 + 16 + 1]);
    bytes.extend(GEOMETRY_BAG_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 111);
    for end in 0..bytes.len() {
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..end]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err(),
            "截断位置 {end}"
        );
    }
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert!(matches!(
        children[0].body.as_deref(),
        Some(GpContainerChild10_1::Geometry(body))
            if matches!(body.as_ref(), GeometryBody10_1::GeometryBag(bag)
                if bag.version == 1 && bag.members.is_empty())
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(refs.registered_class(1), Some(GEOMETRY_BAG_CLASS_ID));
    assert_eq!(reader.position(), 111);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_multipatch_accepted_by_native_loader_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(MULTIPATCH_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    let body_start = bytes.len();
    // 原生 Load 已接受的三角带和空空间参考。
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(140_u32.to_le_bytes());
    bytes.extend(0x20_u32.to_le_bytes());
    for v in [0.0_f64, 0.0, 1.0, 1.0] {
        bytes.extend(v.to_le_bytes());
    }
    for v in [1_u32, 3, 0, 0] {
        bytes.extend(v.to_le_bytes());
    }
    for v in [0.0_f64, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0] {
        bytes.extend(v.to_le_bytes());
    }
    bytes.extend([0; 16]);
    let body_end = bytes.len();
    bytes.extend(MULTIPATCH_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    let mut saved = bytes.clone();
    // 原生保存的压缩形状记录和空空间参考。
    saved.splice(
        body_start..body_end,
        [
            0x02, 0x00, 0x2b, 0x00, 0x00, 0x00, 0x36, 0x00, 0xf0, 0x80, 0x50, 0x00, 0x00, 0x00,
            0x1f, 0x00, 0x00, 0x00, 0x78, 0xda, 0x33, 0x63, 0x60, 0x68, 0x60, 0x64, 0x00, 0x81,
            0x1f, 0xf5, 0xb8, 0x68, 0x06, 0x28, 0xf8, 0x0f, 0x06, 0xef, 0xff, 0xc3, 0x68, 0x06,
            0x2c, 0x00, 0x00, 0x4d, 0xb1, 0x16, 0x67, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        ],
    );
    for (mut bytes, end, shape_size) in [(bytes, 234, 140), (saved, 137, 43)] {
        assert_eq!(bytes.len(), end);
        for end in 0..bytes.len() {
            assert!(
                read_gp_parameter_schema_slot_10_1(
                    &mut Reader::new(&bytes[..end]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err(),
                "截断位置 {end}"
            );
        }
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
            panic!("应读取容器模式");
        };
        assert!(matches!(
            children[0].body.as_deref(),
            Some(GpContainerChild10_1::Geometry(body))
                if matches!(body.as_ref(), GeometryBody10_1::MultiPatch(patch)
                    if patch.version == 2 && patch.record_bytes.len() == shape_size)
        ));
        assert!(matches!(
            children[1].entry,
            ObjectEntry10_1::BackReference { key: 1, .. }
        ));
        assert_eq!(refs.registered_class(1), Some(MULTIPATCH_CLASS_ID));
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}

#[test]
fn gp_container_schema_reads_native_multipoint_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(MULTIPOINT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生 Multipoint v2 的 MBR、零点计数和空空间参考。
    bytes.extend([2, 0, 40, 0, 0, 0, 8, 0, 0, 0]);
    bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes().repeat(4));
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(MULTIPOINT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 134);
    for end in 0..bytes.len() {
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..end]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err(),
            "截断位置 {end}"
        );
    }
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert!(matches!(
        children[0].body.as_deref(),
        Some(GpContainerChild10_1::Multipoint(point)) if point.version == 2
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(refs.registered_class(1), Some(MULTIPOINT_CLASS_ID));
    assert_eq!(reader.position(), 134);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_envelope_and_back_reference() {
    // 原生写出的 Envelope v3，含空空间参考及同键回引。
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    for coord in [1.0_f64, 2.0, 7.0, 9.0] {
        bytes.extend(coord.to_le_bytes());
    }
    bytes.extend([0; 20]);
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 126);
    for end in 0..bytes.len() {
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..end]),
                1024,
                &mut RefTable10_1::new(),
                0
            )
            .is_err(),
            "截断位置 {end}"
        );
    }
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert_eq!(children.len(), 2);
    assert!(
        matches!(children[0].body.as_deref(), Some(GpContainerChild10_1::Envelope(envelope))
        if envelope.version == 3 && envelope.coords == [1.0, 2.0, 7.0, 9.0])
    );
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert!(children[1].body.is_none());
    assert_eq!(refs.registered_class(1), Some(ENVELOPE_CLASS_ID));
    assert_eq!(reader.position(), 126);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}
