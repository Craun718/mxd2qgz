use super::*;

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
