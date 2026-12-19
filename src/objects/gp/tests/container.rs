use super::*;

#[test]
fn gp_container_schema_preserves_null_array_children() {
    // 通用 Array 不提供 IPersistStream，原生保存保留两个空槽。
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend([0; 32]);
    let end = bytes.len();
    assert_eq!(end, 64);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container {
        raw_child_count,
        children,
        ..
    }) = slot.body.as_deref()
    else {
        panic!("应读取容器模式");
    };
    assert_eq!(*raw_child_count, 2);
    assert_eq!(children.len(), 2);
    assert!(
        children
            .iter()
            .all(|child| child.entry == ObjectEntry10_1::Null && child.body.is_none())
    );
    assert_eq!(refs.len(), 1);
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    assert!(
        read_gp_parameter_schema_slot_10_1(
            &mut Reader::new(&bytes[..end - 1]),
            1024,
            &mut RefTable10_1::new(),
            0,
        )
        .is_err()
    );
}

#[test]
fn gp_container_schema_reports_unknown_child_and_rolls_back() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(40_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(NUMERIC_FORMAT_CLASS_ID);
    bytes.extend(41_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 22]);
    let offset = bytes.len();
    bytes.extend([0x81; 16]);
    bytes.extend(42_u32.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    refs.register(7);
    let error = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert!(
        error
            .to_string()
            .contains(&format!("子项[1] offset 0x{offset:x}"))
    );
    assert!(
        error
            .to_string()
            .contains("类 81818181818181818181818181818181，键 42")
    );
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(7));
}

#[test]
fn gp_container_schema_reads_native_uid_child_and_back_reference() {
    // 10.1 GpObjects 与 SystemCore 在 Wine 中写出的 95 字节对象。
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(UID_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 21]);
    bytes.extend(UID_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 95);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert_eq!(children.len(), 2);
    assert!(
        matches!(children[0].body.as_deref(), Some(GpContainerChild10_1::Uid(uid)) if uid.key == 1)
    );
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(reader.position(), 95);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_number_formats_and_back_references() {
    // 10.1 原生 ObjectStream 写出的模式和两个子项。
    for (class_id, is_percentage, end) in [
        (NUMERIC_FORMAT_CLASS_ID, false, 96),
        (PERCENTAGE_FORMAT_CLASS_ID, true, 100),
    ] {
        let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        if is_percentage {
            bytes.extend([2, 0, 0, 0]);
        }
        bytes.extend(1_u16.to_le_bytes());
        for value in [0_i32, 6, 1, 12] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend([0; 6]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        assert_eq!(bytes.len(), end);
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
            panic!("应读取容器模式");
        };
        let [format, reference] = children.as_slice() else {
            panic!("应读取两个子项");
        };
        let numeric = match (is_percentage, format.body.as_deref()) {
            (true, Some(GpContainerChild10_1::PercentageFormat(body))) => {
                assert_eq!((body.key, body.version, body.short_0c), (1, 2, 0));
                body.numeric.as_deref().unwrap()
            }
            (false, Some(GpContainerChild10_1::NumericFormat(body))) => body,
            _ => panic!("应读取数字格式子项"),
        };
        assert_eq!((numeric.key, numeric.version), (1, 1));
        assert_eq!(numeric.int32s, [0, 6, 1, 12]);
        assert_eq!(numeric.shorts, [0; 3]);
        assert_eq!(
            reference.entry,
            ObjectEntry10_1::BackReference { class_id, key: 1 }
        );
        assert!(reference.body.is_none());
        assert_eq!(refs.registered_class(1), Some(class_id));
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..end - 21]),
                1024,
                &mut RefTable10_1::new(),
                0
            )
            .is_err()
        );
    }
}

#[test]
fn gp_container_schema_reads_native_fraction_format() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(FRACTION_FORMAT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 0, 0, 1, 0, 0, 0]);
    bytes.extend(FRACTION_FORMAT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 82);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let schema = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = schema.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [format, reference] = children.as_slice() else {
        panic!("应读取两个子项");
    };
    assert!(
        matches!(format.body.as_deref(), Some(GpContainerChild10_1::FractionFormat(body))
        if body.key == 1 && body.version == 1 && body.int32_10 == 0 && body.int32_0c == 1)
    );
    assert_eq!(
        reference.entry,
        ObjectEntry10_1::BackReference {
            class_id: FRACTION_FORMAT_CLASS_ID,
            key: 1,
        }
    );
    assert!(reference.body.is_none());
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    assert!(
        read_gp_parameter_schema_slot_10_1(
            &mut Reader::new(&bytes[..61]),
            1024,
            &mut RefTable10_1::new(),
            0
        )
        .is_err()
    );
}

#[test]
fn gp_container_schema_reads_native_rate_format() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(RATE_FORMAT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(1000_f64.to_le_bytes());
    bytes.extend([2, 0, 0, 0, 0, 0]);
    bytes.extend(1_u16.to_le_bytes());
    for value in [0_i32, 6, 1, 12] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend([0; 6]);
    bytes.extend(RATE_FORMAT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 112);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let schema = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = schema.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [format, reference] = children.as_slice() else {
        panic!("应读取两个子项");
    };
    let Some(GpContainerChild10_1::RateFormat(body)) = format.body.as_deref() else {
        panic!("应读取速率格式子项");
    };
    assert_eq!((body.key, body.version, body.double_14), (1, 2, 1000.0));
    assert!(body.string_0c.is_empty());
    assert_eq!(body.numeric.as_ref().unwrap().int32s, [0, 6, 1, 12]);
    assert_eq!(
        reference.entry,
        ObjectEntry10_1::BackReference {
            class_id: RATE_FORMAT_CLASS_ID,
            key: 1,
        }
    );
    assert!(reference.body.is_none());
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    assert!(
        read_gp_parameter_schema_slot_10_1(
            &mut Reader::new(&bytes[..91]),
            1024,
            &mut RefTable10_1::new(),
            0
        )
        .is_err()
    );
}

#[test]
fn gp_container_schema_reads_remaining_native_number_formats() {
    use crate::objects::number_format::{
        ANGLE_FORMAT_CLASS_ID, CURRENCY_FORMAT_CLASS_ID, CUSTOM_NUMBER_FORMAT_CLASS_ID,
        LATLON_FORMAT_CLASS_ID, SCIENTIFIC_FORMAT_CLASS_ID,
    };

    // SystemCore 10.1 原生保存的五种默认格式正文。
    let fixtures: [([u8; 16], &[u8]); 5] = [
        (CURRENCY_FORMAT_CLASS_ID, &[1, 0]),
        (
            LATLON_FORMAT_CLASS_ID,
            &[
                4, 0, 255, 255, 0, 0, 255, 255, 255, 255, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0,
                12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            ],
        ),
        (
            ANGLE_FORMAT_CLASS_ID,
            &[
                3, 0, 0, 0, 1, 0, 0, 0, 0, 0, 6, 0, 0, 0, 1, 0, 0, 0, 12, 0, 0, 0, 0, 0, 0, 0, 0,
                0, 0, 0,
            ],
        ),
        (SCIENTIFIC_FORMAT_CLASS_ID, &[2, 0, 6, 0, 0, 0]),
        (CUSTOM_NUMBER_FORMAT_CLASS_ID, &[1, 0, 2, 0, 0, 0, 0, 0]),
    ];
    for (class_id, body) in fixtures {
        let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(body);
        let body_end = bytes.len();
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let schema = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(GpParameterSchema10_1::Container { children, .. }) = schema.body.as_deref() else {
            panic!("应读取容器模式");
        };
        let [format, reference] = children.as_slice() else {
            panic!("应读取两条格式记录");
        };
        let Some(GpContainerChild10_1::NumberFormat(format)) = format.body.as_deref() else {
            panic!("应读取数字格式子项");
        };
        assert!(matches!(
            (class_id, format),
            (
                CURRENCY_FORMAT_CLASS_ID,
                NumberFormatSlot10_1::CurrencyFormat(_)
            ) | (
                LATLON_FORMAT_CLASS_ID,
                NumberFormatSlot10_1::LatLonFormat(_)
            ) | (ANGLE_FORMAT_CLASS_ID, NumberFormatSlot10_1::AngleFormat(_))
                | (
                    SCIENTIFIC_FORMAT_CLASS_ID,
                    NumberFormatSlot10_1::ScientificFormat(_)
                )
                | (
                    CUSTOM_NUMBER_FORMAT_CLASS_ID,
                    NumberFormatSlot10_1::CustomNumberFormat(_)
                )
        ));
        assert_eq!(
            reference.entry,
            ObjectEntry10_1::BackReference { class_id, key: 1 }
        );
        assert!(reference.body.is_none());
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..body_end - 1]),
                1024,
                &mut RefTable10_1::new(),
                0
            )
            .is_err()
        );
    }
}

#[test]
fn gp_container_schema_reads_colors_accepted_by_native_loader() {
    for class_id in [
        RGB_COLOR_CLASS_ID,
        HSV_COLOR_CLASS_ID,
        HLS_COLOR_CLASS_ID,
        GRAY_COLOR_CLASS_ID,
        CMYK_COLOR_CLASS_ID,
    ] {
        let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        if class_id == CMYK_COLOR_CLASS_ID {
            bytes.extend([4, 0, 0, 0, 0x12, 0x34, 0x56, 0, 0, 0]);
        } else {
            bytes.extend([1, 0, 1, 0, 1, 0x12, 0x34, 0x56, 0, 0, 0]);
        }
        let body_end = bytes.len();
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        assert_eq!(
            bytes.len(),
            if class_id == CMYK_COLOR_CLASS_ID {
                82
            } else {
                83
            }
        );
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let schema = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(GpParameterSchema10_1::Container { children, .. }) = schema.body.as_deref() else {
            panic!("应读取容器模式");
        };
        let [color, reference] = children.as_slice() else {
            panic!("应读取两个子项");
        };
        match color.body.as_deref() {
            Some(GpContainerChild10_1::RgbColor(body)) => {
                assert_eq!(class_id, RGB_COLOR_CLASS_ID);
                assert_eq!((body.key, body.cmyk_raw), (1, Some(0x0056_3412)));
            }
            Some(GpContainerChild10_1::Color(ColorBody10_1::Core {
                class_id: actual,
                body,
            })) => {
                assert_eq!(*actual, class_id);
                assert_eq!((body.key, body.packed_rgb_raw), (1, Some(0x0056_3412)));
            }
            Some(GpContainerChild10_1::Color(ColorBody10_1::Cmyk(body))) => {
                assert_eq!(class_id, CMYK_COLOR_CLASS_ID);
                assert_eq!(
                    (body.key, body.version, body.cmyk_raw),
                    (1, 4, Some(0x0056_3412))
                );
            }
            _ => panic!("应读取容器颜色子项"),
        }
        assert_eq!(
            reference.entry,
            ObjectEntry10_1::BackReference { class_id, key: 1 }
        );
        assert!(reference.body.is_none());
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..body_end - 1]),
                1024,
                &mut RefTable10_1::new(),
                0
            )
            .is_err()
        );
    }
}

#[test]
fn gp_container_schema_reads_native_long_array_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(LONG_ARRAY_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([1, 0, 2, 0, 0, 0, 42, 0, 0, 0, 249, 255, 255, 255]);
    bytes.extend(LONG_ARRAY_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 86);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert_eq!(children.len(), 2);
    assert!(matches!(children[0].body.as_deref(),
        Some(GpContainerChild10_1::LongArray { version: 1, values }) if values == &[42, -7]));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert!(children[1].body.is_none());
    assert_eq!(refs.registered_class(1), Some(LONG_ARRAY_CLASS_ID));
    assert_eq!(reader.position(), 86);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    assert!(
        read_gp_parameter_schema_slot_10_1(
            &mut Reader::new(&bytes[..63]),
            1024,
            &mut RefTable10_1::new(),
            0
        )
        .is_err()
    );
}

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
fn gp_container_schema_reads_native_time_reference_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(TIME_REFERENCE_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生 TimeReference v1，含空时区与两个 -1 short。
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend([0xff; 4]);
    bytes.extend(TIME_REFERENCE_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 94);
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
        Some(GpContainerChild10_1::TimeReference(time)) if time.key == 1 && time.version == 1
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(refs.registered_class(1), Some(TIME_REFERENCE_CLASS_ID));
    assert_eq!(reader.position(), 94);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    bytes.splice(54..70, [0xab; 16].into_iter().chain(2_u32.to_le_bytes()));
    let error = read_gp_parameter_schema_slot_10_1(
        &mut Reader::new(&bytes),
        1024,
        &mut RefTable10_1::new(),
        0,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
}

#[test]
fn gp_container_schema_reads_native_time_zone_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(TIME_ZONE_INFO_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生 TimeZoneInfo v2：三个空字符串，其余字段为零。
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend([2, 0, 0, 0, 0, 0].repeat(3));
    bytes.extend([0; 178]);
    bytes.extend(TIME_ZONE_INFO_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 270);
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
        Some(GpContainerChild10_1::TimeZoneInfo(time)) if time.key == 1 && time.version == 2
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(refs.registered_class(1), Some(TIME_ZONE_INFO_CLASS_ID));
    assert_eq!(reader.position(), 270);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    // 原生 Load 接受 TimeReference 复用前一条时区子项的键。
    bytes[28..32].copy_from_slice(&3_i32.to_le_bytes());
    let mut time_reference = TIME_REFERENCE_CLASS_ID.to_vec();
    time_reference.extend(2_u32.to_le_bytes());
    time_reference.extend(1_u16.to_le_bytes());
    time_reference.extend(TIME_ZONE_INFO_CLASS_ID);
    time_reference.extend(1_u32.to_le_bytes());
    time_reference.extend([0xff; 4]);
    bytes.splice(250..250, time_reference);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [_, reference, last] = children.as_slice() else {
        panic!("应读取三条子项");
    };
    let Some(GpContainerChild10_1::TimeReference(reference)) = reference.body.as_deref() else {
        panic!("应读取 TimeReference");
    };
    assert!(matches!(
        reference.zone_info,
        TimeZoneInfoSlot10_1::BackReference {
            class_id: TIME_ZONE_INFO_CLASS_ID,
            key: 1
        }
    ));
    assert!(matches!(
        last.entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(reader.position(), 316);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_shares_property_keys_with_array_entries() {
    use crate::objects::property_set::VariantArrayObjectValues10_1;

    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 3, 0, 0, 0]);
    let mut property_header = PROPERTY_SET_CLASS_ID.to_vec();
    property_header.extend(1_u32.to_le_bytes());
    bytes.extend(&property_header);
    bytes.extend([1, 0, 0, 0, 0, 0]);
    bytes.extend(PROPERTY_SET_ARRAY_CLASS_ID);
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0]);
    bytes.extend(&property_header);
    bytes.extend(&property_header);
    assert_eq!(bytes.len(), 124);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let root = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = root.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [first, array, last] = children.as_slice() else {
        panic!("应读取三条子项");
    };
    assert!(matches!(
        first.body.as_deref(),
        Some(GpContainerChild10_1::PropertySet(_))
    ));
    let Some(GpContainerChild10_1::PropertySetArray(array)) = array.body.as_deref() else {
        panic!("应读取 PropertySetArray");
    };
    let PropertyValueObjectStream10_1::ArrayObject {
        values: VariantArrayObjectValues10_1::PropertySets(values),
        ..
    } = array.as_ref()
    else {
        panic!("应读取属性集数组成员");
    };
    let [member] = values.as_slice() else {
        panic!("应读取一条数组成员");
    };
    assert_eq!(member.entry, last.entry);
    assert!(matches!(
        member.entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert!(member.body.is_none());
    assert_eq!(reader.position(), 124);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_nonempty_var_array() {
    use crate::objects::property_set::{PropertyValue10_1, VariantArrayObjectValues10_1};

    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 3, 0, 0, 0]);
    let mut property_header = PROPERTY_SET_CLASS_ID.to_vec();
    property_header.extend(1_u32.to_le_bytes());
    bytes.extend(&property_header);
    bytes.extend([1, 0, 0, 0, 0, 0]);
    bytes.extend(VAR_ARRAY_CLASS_ID);
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend([1, 0, 2, 0, 0, 0]);
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend([0; 14]);
    bytes.extend(42_i32.to_le_bytes());
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    bytes.extend(&property_header);
    bytes.extend(&property_header);
    assert_eq!(bytes.len(), 160);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let root = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = root.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [first, array, last] = children.as_slice() else {
        panic!("应读取三条子项");
    };
    assert!(matches!(
        first.body.as_deref(),
        Some(GpContainerChild10_1::PropertySet(_))
    ));
    let Some(GpContainerChild10_1::VariantArray(array)) = array.body.as_deref() else {
        panic!("应读取 PropertySetArray");
    };
    let PropertyValueObjectStream10_1::ArrayObject {
        values: VariantArrayObjectValues10_1::Variants(values),
        ..
    } = array.as_ref()
    else {
        panic!("应读取属性集数组成员");
    };
    assert_eq!(
        values,
        &[
            PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw4(42_i32.to_le_bytes())),
            PropertyValueObjectStream10_1::BackReference {
                class_id: PROPERTY_SET_CLASS_ID,
                key: 1
            },
        ]
    );
    assert!(matches!(
        last.entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(reader.position(), 160);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_nonempty_var_str_array() {
    use crate::objects::property_set::VariantArrayObjectValues10_1;

    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    let mut array_header = VAR_STR_ARRAY_CLASS_ID.to_vec();
    array_header.extend(1_u32.to_le_bytes());
    bytes.extend(&array_header);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(6_u32.to_le_bytes());
    for unit in "中文".encode_utf16().chain([0]) {
        bytes.extend(unit.to_le_bytes());
    }
    bytes.extend(array_header);
    assert_eq!(bytes.len(), 88);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let root = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = root.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [array, reference] = children.as_slice() else {
        panic!("应读取两条子项");
    };
    let Some(GpContainerChild10_1::VariantArray(array)) = array.body.as_deref() else {
        panic!("应读取 VarStrArray");
    };
    assert!(matches!(
        array.as_ref(),
        PropertyValueObjectStream10_1::ArrayObject {
            class_id: VAR_STR_ARRAY_CLASS_ID,
            key: 1,
            values: VariantArrayObjectValues10_1::Strings(values),
            ..
        } if values == &["中文"]
    ));
    assert!(matches!(
        reference.entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(reader.position(), 88);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_arrays_and_back_reference() {
    for class_id in [
        PROPERTY_SET_ARRAY_CLASS_ID,
        VAR_ARRAY_CLASS_ID,
        VAR_STR_ARRAY_CLASS_ID,
    ] {
        let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        // 原生数组 v1，元素计数为零。
        bytes.extend([1, 0, 0, 0, 0, 0]);
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        assert_eq!(bytes.len(), 78);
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
            Some(GpContainerChild10_1::PropertySetArray(array) | GpContainerChild10_1::VariantArray(array))
                if matches!(array.as_ref(), PropertyValueObjectStream10_1::ArrayObject {
                    class_id: actual, key: 1, version: 1, ..
                } if *actual == class_id)
        ));
        assert!(matches!(
            children[1].entry,
            ObjectEntry10_1::BackReference { key: 1, .. }
        ));
        assert_eq!(refs.registered_class(1), Some(class_id));
        assert_eq!(reader.position(), 78);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}

#[test]
fn gp_container_schema_reads_native_time_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(TIME_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生默认 Time v1 的类型 2 和日期字段。
    bytes.extend([1, 0, 2, 0, 0, 0, 1, 0, 1, 0, 1, 0]);
    bytes.extend([0; 10]);
    bytes.extend(TIME_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 94);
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
        Some(GpContainerChild10_1::Time(time)) if time.key == 1 && time.version == 1
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(refs.registered_class(1), Some(TIME_CLASS_ID));
    assert_eq!(reader.position(), 94);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_shares_time_keys_with_extent_endpoints() {
    use crate::layers::dep_tail::TimeSlot10_1;

    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 3, 0, 0, 0]);
    let mut time_header = TIME_CLASS_ID.to_vec();
    time_header.extend(1_u32.to_le_bytes());
    bytes.extend(&time_header);
    bytes.extend([1, 0, 2, 0, 0, 0, 1, 0, 1, 0, 1, 0]);
    bytes.extend([0; 10]);
    bytes.extend(TIME_EXTENT_CLASS_ID);
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(&time_header);
    bytes.extend(&time_header);
    bytes.extend([0; 16]);
    bytes.push(1);
    bytes.extend(&time_header);
    assert_eq!(bytes.len(), 173);
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    let [first, second, third] = children.as_slice() else {
        panic!("应读取三条子项");
    };
    assert!(
        matches!(first.body.as_deref(), Some(GpContainerChild10_1::Time(time)) if time.key == 1)
    );
    let Some(GpContainerChild10_1::TimeExtent(extent)) = second.body.as_deref() else {
        panic!("应读取 TimeExtent");
    };
    for endpoint in [&extent.start, &extent.end] {
        assert!(matches!(
            endpoint,
            TimeSlot10_1::BackReference {
                class_id: TIME_CLASS_ID,
                key: 1
            }
        ));
    }
    assert!(matches!(
        third.entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(reader.position(), 173);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_time_extent_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(TIME_EXTENT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    // 原生 TimeExtent v2，三个空对象槽和一个尾字节。
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend([0; 48]);
    bytes.push(1);
    bytes.extend(TIME_EXTENT_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 123);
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
        Some(GpContainerChild10_1::TimeExtent(time)) if time.key == 1 && time.version == 2 && time.tail_byte == Some(1)
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(refs.registered_class(1), Some(TIME_EXTENT_CLASS_ID));
    assert_eq!(reader.position(), 123);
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

#[test]
fn gp_container_schema_reads_native_double_array_and_back_reference() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(DOUBLE_ARRAY_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([1, 0, 2, 0, 0, 0]);
    bytes.extend(1.25_f64.to_le_bytes());
    bytes.extend((-2.5_f64).to_le_bytes());
    bytes.extend(DOUBLE_ARRAY_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 94);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert_eq!(children.len(), 2);
    assert!(matches!(children[0].body.as_deref(),
        Some(GpContainerChild10_1::DoubleArray { version: 1, values }) if values == &[1.25, -2.5]));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert!(children[1].body.is_none());
    assert_eq!(refs.registered_class(1), Some(DOUBLE_ARRAY_CLASS_ID));
    assert_eq!(reader.position(), 94);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    assert!(
        read_gp_parameter_schema_slot_10_1(
            &mut Reader::new(&bytes[..73]),
            1024,
            &mut RefTable10_1::new(),
            0
        )
        .is_err()
    );
}

#[test]
fn gp_container_schema_reads_native_string_array_and_back_reference() {
    // 10.1 原生保存的空 StrArray v1 和同键回引。
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(STR_ARRAY_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 0, 0]);
    bytes.extend(STR_ARRAY_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 78);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let object = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = object.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert!(matches!(
        children[0].body.as_deref(),
        Some(GpContainerChild10_1::StringArray { version: 1, values }) if values.is_empty()
    ));
    assert!(matches!(
        children[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert!(children[1].body.is_none());
    assert_eq!(reader.remaining(), 0);

    for len in [57, 77] {
        let mut reader = Reader::new(&bytes[..len]);
        let mut refs = RefTable10_1::new();
        assert!(read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).is_err());
    }
}

#[test]
fn gp_container_schema_reads_native_property_set_and_back_reference() {
    // 原生探针写出的空 PropertySet v1，第二项回引同一个对象。
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 0, 0]);
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 78);
    for cut in 0..bytes.len() {
        assert!(
            read_gp_parameter_schema_slot_10_1(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let schema = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = schema.body.as_deref() else {
        panic!("应读取容器模式");
    };
    assert!(matches!(
        children[0].body.as_deref(),
        Some(GpContainerChild10_1::PropertySet(_))
    ));
    assert_eq!(
        children[1].entry,
        ObjectEntry10_1::BackReference {
            class_id: PROPERTY_SET_CLASS_ID,
            key: 1
        }
    );
    assert_eq!(reader.position(), 78);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
}

#[test]
fn gp_container_schema_reads_native_nested_container() {
    let mut bytes = GP_CONTAINER_SCHEMA_CLASS_ID.to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 2, 0, 0, 0]);
    bytes.extend(GP_CONTAINER_SCHEMA_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    bytes.extend(GP_CONTAINER_SCHEMA_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    assert_eq!(bytes.len(), 84);
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let Some(GpParameterSchema10_1::Container { children, .. }) = result.body.as_deref() else {
        panic!("应读取外层容器模式");
    };
    let Some(GpContainerChild10_1::Schema(child)) = children[0].body.as_deref() else {
        panic!("应读取嵌套容器模式");
    };
    assert!(matches!(
        child.as_ref(),
        GpParameterSchema10_1::Container {
            raw_child_count: 0,
            ..
        }
    ));
    assert_eq!(
        children[1].entry,
        ObjectEntry10_1::BackReference {
            class_id: GP_CONTAINER_SCHEMA_CLASS_ID,
            key: 1
        }
    );
    assert_eq!(reader.position(), 84);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    let error = read_gp_parameter_schema_slot_10_1(
        &mut Reader::new(&bytes),
        1024,
        &mut RefTable10_1::new(),
        MAX_BOOKMARK_NAME_NESTING - 1,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(error.to_string().contains("嵌套"));
}

#[test]
fn gp_container_schema_reads_native_table_feature_and_raster_children() {
    for (class_id, body, end) in [
        (
            GP_TABLE_SCHEMA_CLASS_ID,
            &[
                0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            ][..],
            100,
        ),
        (
            GP_FEATURE_SCHEMA_CLASS_ID,
            &[
                0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x01, 0x00,
                0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            ][..],
            136,
        ),
        (
            GP_RASTER_SCHEMA_CLASS_ID,
            &[
                0x01, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
                0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            ][..],
            120,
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
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_gp_parameter_schema_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(GpParameterSchema10_1::Container { children, .. }) = result.body.as_deref() else {
            panic!("应读取外层容器模式");
        };
        let Some(GpContainerChild10_1::Schema(child)) = children[0].body.as_deref() else {
            panic!("应读取模式子项");
        };
        assert!(matches!(
            (class_id, child.as_ref()),
            (GP_TABLE_SCHEMA_CLASS_ID, GpParameterSchema10_1::Table(_))
                | (
                    GP_FEATURE_SCHEMA_CLASS_ID,
                    GpParameterSchema10_1::Feature { .. }
                )
                | (
                    GP_RASTER_SCHEMA_CLASS_ID,
                    GpParameterSchema10_1::Raster { .. }
                )
        ));
        assert_eq!(
            children[1].entry,
            ObjectEntry10_1::BackReference { class_id, key: 1 }
        );
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}
