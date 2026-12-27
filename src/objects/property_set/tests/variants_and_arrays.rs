use super::super::object_stream::read_variant_object_stream_layout_10_1;
use super::*;

#[test]
fn variant_reads_fid_set_classes_and_keeps_their_distinct_id_rules() {
    use crate::layers::feature_id_set::{FEATURE_ID_SET_CLASS_ID, FID_SET_CLASS_ID};

    for (class_id, expected) in [
        (FEATURE_ID_SET_CLASS_ID, &[-2, 7][..]),
        (FID_SET_CLASS_ID, &[7][..]),
    ] {
        let mut bytes = 13_u16.to_le_bytes().to_vec();
        bytes.extend([0; 14]);
        object(&mut bytes, class_id, 18);
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(3_i32.to_le_bytes());
        for id in [-2_i32, 7, 7] {
            bytes.extend(id.to_le_bytes());
        }
        let end = bytes.len();
        bytes.push(0xaa);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
        assert!(
            matches!(value, PropertyValueObjectStream10_1::FeatureIdSet {
            class_id: actual, body,
        } if actual == class_id && body.key == 18 && body.count == 3 && body.ids == expected)
        );
        assert_eq!(reader.position(), end);
        assert!(refs.contains(18));

        let mut reader = Reader::new(&bytes[..end - 1]);
        let mut refs = RefTable10_1::new();
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn field_variants_share_the_depth_budget_with_default_values() {
    use crate::objects::fields::{FIELD_CLASS_ID, FIELDS_CLASS_ID};

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, FIELD_CLASS_ID, 11);
    bytes.extend([0; 6]);
    for (index, flag) in [true, true, false, true].into_iter().enumerate() {
        bytes.extend([2, 0, 0, 0, 0, 0]);
        if flag {
            bytes.push(index as u8);
        }
    }
    bytes.extend(13_u16.to_le_bytes());
    object(&mut bytes, FIELDS_CLASS_ID, 12);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([0; 16 + 5 + 16 + 16]);
    let end = bytes.len();
    bytes.push(0xaa);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let parsed = read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::Field(field) = parsed else {
        panic!("缺少字段对象");
    };
    assert_eq!(field.key, 11);
    assert!(
        matches!(&field.body().default, PropertyValueObjectStream10_1::Fields(fields)
        if fields.key == 12 && fields.body().fields.is_empty())
    );
    assert!(refs.contains(11) && refs.contains(12));
    assert_eq!(reader.position(), end);

    for (input, depth) in [
        (&bytes[..end - 1], 0),
        (&bytes[..], MAX_NESTED_VARIANT_OBJECTS - 1),
    ] {
        let mut reader = Reader::new(input);
        let mut refs = RefTable10_1::new();
        assert!(
            read_padded_variant_object_stream_nested_10_1(&mut reader, 1024, &mut refs, depth)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn property_set_str_array_can_be_resolved_from_a_typed_slot() {
    use crate::objects::string_array::read_string_array_slot_10_1;

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, STR_ARRAY_CLASS_ID, 4);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'x', 0, 0, 0]);
    let boundary = bytes.len();
    object(&mut bytes, STR_ARRAY_CLASS_ID, 4);
    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(reader.position(), boundary);
    let mut limited = reader.clone();
    assert!(
        read_string_array_slot_10_1(&mut limited, 13, &mut refs)
            .unwrap()
            .body
            .is_none()
    );
    let array = read_string_array_slot_10_1(&mut reader, 14, &mut refs).unwrap();
    assert_eq!(array.body, Some((1, vec!["x".to_owned()])));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn var_array_reads_padded_items_and_shares_keys_with_property_set_array() {
    let mut bytes = Vec::new();
    variant_array(&mut bytes, 1, 3);
    bytes.extend(9_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, PROPERTY_SET_ARRAY_CLASS_ID, 2);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_u32.to_le_bytes());
    object(&mut bytes, PROPERTY_SET_CLASS_ID, 3);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([2, 0, 0, 0, 0, 0]); // 空属性名。
    bytes.extend(13_u16.to_le_bytes()); // PropertySet 属性内的 Variant 无保留区。
    object(&mut bytes, VAR_STR_ARRAY_CLASS_ID, 4);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'x', 0, 0, 0]);
    let property_ref_offset = bytes.len();
    object(&mut bytes, PROPERTY_SET_CLASS_ID, 3);
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, VAR_STR_ARRAY_CLASS_ID, 4);
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend([0; 14]);
    bytes.extend(123_i32.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xbb);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::ArrayObject {
        key: 1,
        values: VariantArrayObjectValues10_1::Variants(values),
        ..
    } = value
    else {
        panic!("缺少 VarArray");
    };
    let [
        PropertyValueObjectStream10_1::ArrayObject {
            key: 2,
            values: VariantArrayObjectValues10_1::PropertySets(sets),
            ..
        },
        PropertyValueObjectStream10_1::BackReference {
            class_id: VAR_STR_ARRAY_CLASS_ID,
            key: 4,
        },
        PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw4(raw)),
    ] = values.as_slice()
    else {
        panic!("VarArray 元素与边界不符");
    };
    assert_eq!(*raw, 123_i32.to_le_bytes());
    assert_eq!(sets.len(), 2);
    assert_eq!(
        sets[0].body.as_ref().unwrap().entries[0].value,
        PropertyValueObjectStream10_1::ArrayObject {
            class_id: VAR_STR_ARRAY_CLASS_ID,
            key: 4,
            version: 1,
            values: VariantArrayObjectValues10_1::Strings(vec!["x".into()]),
        }
    );
    assert_eq!(
        sets[1],
        PropertySetArrayEntry10_1 {
            entry: ObjectEntry10_1::BackReference {
                class_id: PROPERTY_SET_CLASS_ID,
                key: 3
            },
            body: None,
        }
    );
    assert_eq!(refs.len(), 4);
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), [0xbb]);

    let mut invalid_item = bytes.clone();
    invalid_item[property_ref_offset..property_ref_offset + 16].fill(0);
    for invalid in [&invalid_item[..], &bytes[..end - 1]] {
        let mut reader = Reader::new(invalid);
        let mut refs = RefTable10_1::new();
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn variant_arrays_keep_the_depth_limit_when_reading_recursive_items() {
    let mut bytes = Vec::new();
    for key in 0..MAX_NESTED_VARIANT_OBJECTS as u32 {
        variant_array(&mut bytes, key, 1);
    }
    variant_array(&mut bytes, MAX_NESTED_VARIANT_OBJECTS as u32, 0);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_padded_variant_object_stream_10_1(&mut reader, 8192, &mut refs).unwrap_err();
    assert!(error.to_string().contains("嵌套深度"));
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn raster_variant_and_var_array_share_depth_limit_and_roll_back() {
    let mut bytes = Vec::new();
    for key in 0..MAX_NESTED_VARIANT_OBJECTS as u32 {
        if key % 2 == 0 {
            bytes.extend(13_u16.to_le_bytes());
            bytes.extend([0; 14]);
            object(&mut bytes, RASTER_COLORMAP, key);
            bytes.extend((-1_i16).to_le_bytes());
        } else {
            variant_array(&mut bytes, key, 1);
        }
    }
    let limit_offset = bytes.len();
    variant_array(&mut bytes, MAX_NESTED_VARIANT_OBJECTS as u32, 0);
    let mut refs = RefTable10_1::new();
    refs.register(101);
    let original = refs.clone();
    let mut reader = Reader::new(&bytes);
    let error = read_padded_variant_object_stream_10_1(&mut reader, 8192, &mut refs).unwrap_err();
    assert!(error.to_string().contains("嵌套深度"));
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, original);

    // 达到限额后仍可消费已登记的回引。
    bytes.truncate(limit_offset);
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, RASTER_COLORMAP, 0);
    for cut in [limit_offset - 1, bytes.len() - 1] {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 8192, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, original);
    }
    let mut reader = Reader::new(&bytes);
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 8192, &mut refs).is_ok());
    assert_eq!(reader.remaining(), 0);
    assert_eq!(refs.len(), MAX_NESTED_VARIANT_OBJECTS + 1);

    bytes[36..38].copy_from_slice(&3_u16.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = original.clone();
    let error = read_padded_variant_object_stream_10_1(&mut reader, 8192, &mut refs).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, original);
}

#[test]
fn turn_delay_categories_preserve_child_keys_and_roll_back() {
    use crate::objects::network_source_directions::{
        TURN_DELAY_CATEGORIES_CLASS_ID, TURN_DELAY_CATEGORY_CLASS_ID,
    };

    let mut bytes = 13u16.to_le_bytes().to_vec();
    bytes.extend(TURN_DELAY_CATEGORIES_CLASS_ID);
    bytes.extend(1u32.to_le_bytes());
    bytes.extend(1i16.to_le_bytes());
    bytes.extend(2i32.to_le_bytes());
    bytes.extend(TURN_DELAY_CATEGORY_CLASS_ID);
    bytes.extend(2u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(7.5f64.to_le_bytes());
    for value in [1i32, -2, 3, 4] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(TURN_DELAY_CATEGORY_CLASS_ID);
    bytes.extend(2u32.to_le_bytes());
    let end = bytes.len();
    bytes.extend(13u16.to_le_bytes());
    bytes.extend(TURN_DELAY_CATEGORY_CLASS_ID);
    bytes.extend(2u32.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::default();
    let PropertyValueObjectStream10_1::TurnDelayCategories(value) =
        read_variant_object_stream_value_10_1(&mut reader, bytes.len(), &mut refs, 0).unwrap()
    else {
        panic!("应读取转向延迟类别集合");
    };
    assert_eq!(reader.position(), end);
    assert_eq!(&*value.bytes, &bytes[22..end]);
    let category = value.body.categories[0].body.as_ref().unwrap();
    assert_eq!(f64::from_bits(category.seconds_bits), 7.5);
    assert_eq!(category.angle_category, 1);
    assert_eq!(category.from_road_category, -2);
    assert_eq!(category.to_road_category, 3);
    assert_eq!(category.cross_road_category, 4);
    assert!(matches!(
        value.body.categories[1].entry,
        ObjectEntry10_1::BackReference { key: 2, .. }
    ));
    assert_eq!(
        read_variant_object_stream_value_10_1(&mut reader, bytes.len(), &mut refs, 0).unwrap(),
        PropertyValueObjectStream10_1::BackReference {
            class_id: TURN_DELAY_CATEGORY_CLASS_ID,
            key: 2
        }
    );
    assert_eq!(reader.remaining(), 0);

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::default();
        assert!(read_variant_object_stream_value_10_1(&mut reader, end, &mut refs, 0).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut property_set = 1u16.to_le_bytes().to_vec();
    property_set.extend(1i32.to_le_bytes());
    let name: Vec<u16> = "NetworkGlobalTurnDelayCategories"
        .encode_utf16()
        .chain([0])
        .collect();
    property_set.extend(((name.len() * 2) as u32).to_le_bytes());
    for unit in name {
        property_set.extend(unit.to_le_bytes());
    }
    property_set.extend(&bytes[..end]);
    let mut reader = Reader::new(&property_set);
    let mut refs = RefTable10_1::default();
    let properties =
        read_property_set_object_stream_10_1(&mut reader, property_set.len(), &mut refs).unwrap();
    assert!(matches!(
        properties.entries[0].value,
        PropertyValueObjectStream10_1::TurnDelayCategories(_)
    ));
    assert_eq!(reader.remaining(), 0);

    // 未知子项、空子项以及子项的未来版本均无法消费。
    for (offset, invalid) in [(28, &[0xaa][..]), (28, &[0; 16]), (48, &[2])] {
        let mut broken = bytes[..end].to_vec();
        broken[offset..offset + invalid.len()].copy_from_slice(invalid);
        let mut reader = Reader::new(&broken);
        let mut refs = RefTable10_1::default();
        assert!(read_variant_object_stream_value_10_1(&mut reader, end, &mut refs, 0).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn graphic_attribute_variant_shares_keys_and_limits_recursion() {
    use crate::objects::display_symbol::LINE_STROKE_CLASS_ID;

    let mut bytes = Vec::new();
    for key in 1..=2_u32 {
        bytes.extend(13_u16.to_le_bytes());
        bytes.extend([0; 14]);
        object(&mut bytes, LINE_STROKE_CLASS_ID, key);
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(u32::from(key == 1).to_le_bytes());
        if key == 1 {
            bytes.extend(5_i32.to_le_bytes());
        }
    }
    let end = bytes.len();
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, LINE_STROKE_CLASS_ID, 2);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let PropertyValueObjectStream10_1::GraphicAttributes(outer) =
        read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).unwrap()
    else {
        panic!("未读出图形属性对象");
    };
    let (id, value) = &outer.body().attributes[0];
    assert_eq!(*id, 5);
    assert!(
        matches!(value, PropertyValueObjectStream10_1::GraphicAttributes(value) if value.key == 2)
    );
    assert_eq!(reader.position(), end);
    assert_eq!(
        read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).unwrap(),
        PropertyValueObjectStream10_1::BackReference {
            class_id: LINE_STROKE_CLASS_ID,
            key: 2
        }
    );

    for end in 0..end {
        let mut reader = Reader::new(&bytes[..end]);
        let mut refs = RefTable10_1::new();
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), 0);
    }

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(
        read_padded_variant_object_stream_nested_10_1(
            &mut reader,
            1024,
            &mut refs,
            MAX_NESTED_VARIANT_OBJECTS - 1,
        )
        .is_err()
    );
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn color_variant_preserves_boundary_and_rolls_back_truncation() {
    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(
        &mut bytes,
        crate::objects::display_color::RGB_COLOR_CLASS_ID,
        1,
    );
    let body = [1, 0, 1, 0, 1, 4, 3, 2, 1, 0, 255];
    bytes.extend(body);
    let mut refs = RefTable10_1::new();
    for end in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), 0);
    }
    bytes.push(0xac);
    let mut reader = Reader::new(&bytes);
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::Color(color) = value else {
        panic!("应为颜色对象");
    };
    assert_eq!(color.bytes(), body);
    assert_eq!(reader.remaining(), 1);
    assert_eq!(refs.len(), 1);
}

#[test]
fn color_ramp_variant_preserves_nested_keys_and_rejects_unknown_color() {
    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, MULTI_PART_COLOR_RAMP_CLASS_ID, 1);
    let body_start = bytes.len();
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    object(&mut bytes, ALGORITHMIC_COLOR_RAMP_CLASS_ID, 2);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 8]);
    let color_start = bytes.len();
    object(
        &mut bytes,
        crate::objects::display_color::RGB_COLOR_CLASS_ID,
        3,
    );
    bytes.extend([1, 0, 1, 0, 1, 4, 3, 2, 1, 0, 255]);
    object(
        &mut bytes,
        crate::objects::display_color::RGB_COLOR_CLASS_ID,
        3,
    );
    bytes.extend(1.25_f64.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xac);

    let mut refs = RefTable10_1::new();
    refs.register(9);
    let original = refs.clone();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, original);
    }
    let mut unknown = bytes.clone();
    unknown[color_start..color_start + 16].fill(0xee);
    let mut reader = Reader::new(&unknown);
    let err = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, original);

    let mut reader = Reader::new(&bytes);
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::ColorRamp(ramp) = value else {
        panic!("应为颜色梯度对象");
    };
    assert_eq!(ramp.bytes(), &bytes[body_start..end]);
    let ColorRampSlot10_1::MultiPart(body) = ramp.body() else {
        panic!("应为组合渐变");
    };
    assert_eq!(
        body.tail_doubles.as_deref(),
        Some(&[1.25_f64.to_bits()][..])
    );
    assert_eq!(reader.position(), end);
    assert_eq!(refs.len(), 4);
}

#[test]
fn variant_value_array_and_uid_have_distinct_body_boundaries() {
    let mut bytes = Vec::new();
    variant_array(&mut bytes, 1, 3);
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, VALUE_ARRAY_CLASS_ID, 2);
    let version_offset = bytes.len();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, UID_CLASS_ID, 3);
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend([0x4d; 16]);
    bytes.extend((-3_i32).to_le_bytes());
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, UID_CLASS_ID, 3);
    let end = bytes.len();
    bytes.push(0xac);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::ArrayObject {
        values: VariantArrayObjectValues10_1::Variants(values),
        ..
    } = value
    else {
        panic!("缺少 VarArray");
    };
    assert_eq!(
        values,
        [
            PropertyValueObjectStream10_1::ArrayObject {
                class_id: VALUE_ARRAY_CLASS_ID,
                key: 2,
                version: 1,
                values: VariantArrayObjectValues10_1::Variants(Vec::new()),
            },
            PropertyValueObjectStream10_1::Uid(UidBody10_1 {
                key: 3,
                version: 1,
                flag: 1,
                guid: [0x4d; 16],
                value_18: -3,
            }),
            PropertyValueObjectStream10_1::BackReference {
                class_id: UID_CLASS_ID,
                key: 3,
            },
        ],
    );
    assert_eq!(refs.len(), 3);
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), [0xac]);

    let mut nonempty = bytes.clone();
    nonempty[version_offset + 2] = 1;
    let mut invalid_version = bytes.clone();
    invalid_version[version_offset] = 2;
    for invalid in [&nonempty[..], &invalid_version, &bytes[..end - 1]] {
        let mut reader = Reader::new(invalid);
        let mut refs = RefTable10_1::new();
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 1024, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn variant_time_extent_preserves_nested_keys_and_rolls_back_unknown_slot() {
    for padded in [false, true] {
        let mut bytes = 13_u16.to_le_bytes().to_vec();
        if padded {
            bytes.extend([0; 14]);
        }
        bytes.extend(TIME_EXTENT_CLASS_ID);
        bytes.extend(41_u32.to_le_bytes());
        let body_offset = bytes.len();
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(TIME_CLASS_ID);
        bytes.extend(42_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(27.0_f64.to_le_bytes());
        bytes.extend(TIME_CLASS_ID);
        bytes.extend(42_u32.to_le_bytes());
        bytes.extend(TIME_REFERENCE_CLASS_ID);
        bytes.extend(43_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        let zone_offset = bytes.len();
        bytes.extend([0; 16]);
        bytes.extend([2, 0, 3, 0]);
        bytes.push(1);
        let end = bytes.len();
        bytes.push(0xee);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let PropertyValueObjectStream10_1::Time(value) =
            read_variant_object_stream_layout_10_1(&mut reader, 4096, &mut refs, 0, padded)
                .unwrap()
        else {
            panic!("TimeExtent 未分派");
        };
        let VariantTimeBody10_1::Extent(body) = value.body else {
            panic!("缺少 TimeExtent 体");
        };
        assert_eq!(body.tail_byte, Some(1));
        assert_eq!(&*value.bytes, &bytes[body_offset..end]);
        assert!(refs.contains(41) && refs.contains(42) && refs.contains(43));
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xee]);

        for end in 0..end {
            let mut reader = Reader::new(&bytes[..end]);
            let mut refs = RefTable10_1::new();
            assert!(
                read_variant_object_stream_layout_10_1(&mut reader, 4096, &mut refs, 0, padded)
                    .is_err()
            );
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        bytes[zone_offset..zone_offset + 16].fill(0x7d);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_variant_object_stream_layout_10_1(&mut reader, 4096, &mut refs, 0, padded)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn object_stream_double_array_keeps_bits_and_atomic_boundary() {
    let bits = [(-0.0_f64).to_bits(), 0x7ff8_0000_0000_0012];
    for padded in [false, true] {
        let mut bytes = 13_u16.to_le_bytes().to_vec();
        if padded {
            bytes.extend([0xa1; 14]);
        }
        bytes.extend(DOUBLE_ARRAY_CLASS_ID);
        bytes.extend(42_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(2_i32.to_le_bytes());
        for value in bits {
            bytes.extend(value.to_le_bytes());
        }
        let end = bytes.len();
        bytes.push(0x2b);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value =
            read_variant_object_stream_layout_10_1(&mut reader, 22, &mut refs, 0, padded).unwrap();
        assert_eq!(
            value,
            PropertyValueObjectStream10_1::ArrayObject {
                class_id: DOUBLE_ARRAY_CLASS_ID,
                key: 42,
                version: 1,
                values: VariantArrayObjectValues10_1::DoubleBits(bits.to_vec()),
            }
        );
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), [0x2b]);
        assert!(refs.contains(42));

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_variant_object_stream_layout_10_1(&mut reader, 21, &mut refs, 0, padded).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(!refs.contains(42));
    }
}

#[test]
fn property_set_version_zero_accepts_empty_set() {
    // Load 对版本 0 与 1 使用同一字段序；0 计数不进入属性循环。
    let mut bytes = 0_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let body = read_property_set_10_1(&mut reader, 64, &mut refs).unwrap();
    assert_eq!(body.version, 0);
    assert_eq!(body.count, 0);
    assert!(body.entries.is_empty());
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn property_set_version_above_one_rejects_without_advancing() {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_property_set_10_1(&mut reader, 64, &mut refs).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
}

#[test]
fn truncated_property_set_version_zero_rejects_without_advancing() {
    let bytes = 0_u16.to_le_bytes();
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_property_set_10_1(&mut reader, 64, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
}
