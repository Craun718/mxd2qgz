use super::*;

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
