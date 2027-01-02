use super::*;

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
