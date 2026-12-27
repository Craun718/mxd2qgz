use super::*;

mod arrays;
mod display;
mod geometry;
mod time;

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
