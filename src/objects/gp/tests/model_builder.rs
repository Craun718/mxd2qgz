use super::*;

#[test]
fn gp_messages_preserves_native_null_member() {
    for (version, legacy_long) in [(-1_i16, Some(-7_i32)), (3, None)] {
        // 原生 Load 接受 -1；重存同一对象后写出 v3。
        let mut bytes = GP_MESSAGES_CLASS_ID.to_vec();
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        if let Some(value) = legacy_long {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.push(0xa5);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let list = read_gp_messages_slot_10_1(&mut reader, 1024, &mut refs)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(
            (list.version, list.legacy_long, list.raw_count),
            (version, legacy_long, 1)
        );
        assert_eq!(list.messages.len(), 1);
        assert_eq!(list.messages[0].entry, ObjectEntry10_1::Null);
        assert!(list.messages[0].body.is_none());
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}

#[test]
fn gp_messages_reads_native_nested_list_with_back_reference() {
    // 10.1 ObjectStream 写出的两个 v3 列表，第二次出现的子项为回引。
    let bytes = [
        0x7c, 0x95, 0x59, 0x6d, 0xd2, 0xea, 0x1b, 0x49, 0x96, 0x3c, 0x2c, 0x41, 0xfe, 0xb7, 0x9c,
        0x2f, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x02, 0x00, 0x00, 0x00, 0x7c, 0x95, 0x59, 0x6d,
        0xd2, 0xea, 0x1b, 0x49, 0x96, 0x3c, 0x2c, 0x41, 0xfe, 0xb7, 0x9c, 0x2f, 0x01, 0x00, 0x00,
        0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x7c, 0x95, 0x59, 0x6d, 0xd2, 0xea, 0x1b, 0x49,
        0x96, 0x3c, 0x2c, 0x41, 0xfe, 0xb7, 0x9c, 0x2f, 0x01, 0x00, 0x00, 0x00,
    ];
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let outer = read_gp_messages_slot_10_1(&mut reader, 1024, &mut refs)
        .unwrap()
        .body
        .unwrap();
    assert_eq!((outer.version, outer.raw_count), (3, 2));
    let Some(GpMessageEntry10_1::List(child)) = outer.messages[0].body.as_deref() else {
        panic!("应读取嵌套消息列表");
    };
    assert_eq!((child.version, child.raw_count), (3, 0));
    assert!(matches!(
        outer.messages[1].entry,
        ObjectEntry10_1::BackReference {
            class_id: GP_MESSAGES_CLASS_ID,
            key: 1
        }
    ));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn md_variable_layer_uses_extra_safe_boundary_for_raster_v12() {
    use crate::layers::layer_list::{LayerBodyPrefix10_1, RASTER_LAYER_CLASS_ID};
    use crate::layers::raster_dataset_name::RASTER_DATASET_NAME_CLASS_ID;

    for pair in [false, true] {
        let mut layer = RASTER_LAYER_CLASS_ID.to_vec();
        layer.extend(40_u32.to_le_bytes());
        layer.extend(12_i32.to_le_bytes());
        layer.extend([2, 0, 0, 0, 0, 0].repeat(2));
        layer.extend([0; 6]);
        layer.extend(1_i32.to_le_bytes());
        layer.extend(RASTER_DATASET_NAME_CLASS_ID);
        layer.extend(41_u32.to_le_bytes());
        layer.extend(4_i32.to_le_bytes());
        layer.extend([2, 0, 0, 0, 0, 0].repeat(4));
        layer.extend([0; 16 + 8]);
        layer.extend([2, 0, 0, 0, 0, 0]);
        layer.extend([0; 16 + 22 + 4 + 4 + 8 + 32 + 8 + 16]);
        layer.extend([2, 0, 0, 0, 0, 0]);
        layer.extend([0; 16]);
        if pair {
            layer.extend([0; 32]);
        }
        let mut bytes = 0_u32.to_le_bytes().to_vec();
        bytes.extend((layer.len() as u32).to_le_bytes());
        bytes.extend(layer);
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_md_variable_layer(&mut reader, 4096, &mut refs).unwrap();
        let Some(LayerBodyPrefix10_1::RasterLayer(raster)) = slot.body.as_deref() else {
            panic!("应读取栅格图层");
        };
        assert_eq!(
            raster.tail.as_ref().unwrap().geodata_xform_v13.is_some(),
            pair
        );
        assert_eq!(
            refs.registered_class(41),
            Some(RASTER_DATASET_NAME_CLASS_ID)
        );
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
    }
}

#[test]
fn md_parameter_reference_requires_a_registered_parameter_class() {
    let key = 19_u32;
    for registered in [
        Some(MD_PARAMETER_CLASS_ID),
        Some(MD_VARIABLE_CLASS_ID),
        None,
    ] {
        let mut refs = RefTable10_1::new();
        if let Some(class_id) = registered {
            refs.register_new_class(key, class_id);
        } else {
            refs.register(key);
        }
        let before = refs.clone();
        let wire_class = if registered == Some(MD_PARAMETER_CLASS_ID) {
            MD_VARIABLE_CLASS_ID
        } else {
            MD_PARAMETER_CLASS_ID
        };
        let mut bytes = wire_class.to_vec();
        bytes.extend(key.to_le_bytes());
        bytes.push(0x7f);
        let mut reader = Reader::new(&bytes);
        let result = read_md_parameter_slot_10_1(&mut reader, 1024, &mut refs, 0);
        if registered == Some(MD_PARAMETER_CLASS_ID) {
            let slot = result.unwrap();
            assert_eq!(
                slot.entry,
                ObjectEntry10_1::BackReference {
                    class_id: wire_class,
                    key
                }
            );
            assert!(slot.body.is_none());
            assert_eq!(reader.read_bytes(1).unwrap(), [0x7f]);
        } else {
            assert_eq!(result.unwrap_err().kind(), ErrorKind::Unsupported);
        }
        assert_eq!(refs, before);
    }
}

#[test]
fn md_variable_reads_versioned_gp_value_slots() {
    for version in [3_u16, 6, 9, 10] {
        let mut bytes = MD_VARIABLE_CLASS_ID.to_vec();
        bytes.extend(40_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend(3_u16.to_le_bytes());
        bytes.extend(9_i32.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend([0; 6 + 16 + 2 + 2]);
        bytes.extend(GP_BOOLEAN_CLASS_ID);
        bytes.extend(41_u32.to_le_bytes());
        bytes.extend([1, 0, 1, 0, 0, 0, 1, 0]);
        bytes.extend(GP_MULTI_VALUE_TYPE_NAME_CLASS_ID);
        bytes.extend(42_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(GP_DATA_TYPE_NAME_CLASS_ID);
        bytes.extend(43_u32.to_le_bytes());
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend([0; 4 * 4]); // GPName v2 的四条空 BSTR。
        bytes.extend([0; 4]); // MdVariable v2、v3 的 short。
        if version >= 4 {
            if version <= 6 {
                bytes.extend(1_u16.to_le_bytes());
            } else {
                bytes.extend(1_u32.to_le_bytes());
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(GP_BOOLEAN_CLASS_ID);
            bytes.extend(41_u32.to_le_bytes());
        }
        let variable_offset = bytes.len();
        if version >= 5 {
            bytes.extend(GP_BOOLEAN_CLASS_ID);
            bytes.extend(40_u32.to_le_bytes());
        }
        if version >= 6 {
            bytes.extend([0; 4]);
        }
        if version >= 8 {
            bytes.extend([0; 8]);
        }
        if version >= 9 {
            bytes.extend([0; 2 + 16]);
        }
        if version >= 10 {
            bytes.extend(2_u32.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
        }
        let end = bytes.len();
        bytes.extend(0xabcd_u16.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let entry = read_gp_coded_value_slot(&mut reader, 4096, &mut refs, 0).unwrap();
        let body = entry.body.unwrap();
        assert_eq!(body.version, version);
        let GpCodedValue10_1::MdVariable(variable) = body.value else {
            panic!("应读取 MdVariable");
        };
        assert_eq!(variable.base_long, 9);
        assert!(matches!(
            variable.value_name,
            BookmarkNameEntry10_1::GpMultiValueTypeName { version: 1, element_type }
                if matches!(*element_type, BookmarkNameEntry10_1::GpDataTypeName(_))
        ));
        assert_eq!(variable.v2_short, Some(0));
        assert_eq!(variable.v3_short, Some(0));
        assert_eq!(
            refs.registered_class(42),
            Some(GP_MULTI_VALUE_TYPE_NAME_CLASS_ID)
        );
        assert_eq!(refs.registered_class(43), Some(GP_DATA_TYPE_NAME_CLASS_ID));
        assert!(matches!(
            variable.value.body.unwrap().value,
            GpCodedValue10_1::Boolean(1)
        ));
        if let Some((count, values)) = variable.values {
            assert_eq!(count, 1);
            assert!(matches!(
                values[0].entry,
                ObjectEntry10_1::BackReference { key: 41, .. }
            ));
        }
        if version >= 5 {
            assert!(matches!(
                variable.variable.unwrap().entry,
                ObjectEntry10_1::BackReference { key: 40, .. }
            ));
        }
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_u16_le().unwrap(), 0xabcd);
        let mut reader = Reader::new(&bytes[..end - 1]);
        let mut refs = RefTable10_1::new();
        read_object_entry_10_1(&mut reader, &mut refs).unwrap();
        let body_start = reader.position();
        assert!(read_md_variable_10_1(&mut reader, 4096, &mut refs, 0).is_err());
        assert_eq!(reader.position(), body_start);
        assert_eq!(refs.len(), 1);
        assert_eq!(refs.registered_class(40), Some(MD_VARIABLE_CLASS_ID));
        if version >= 5 {
            bytes[variable_offset..variable_offset + 16].copy_from_slice(&MD_VARIABLE_CLASS_ID);
            bytes[variable_offset + 16..variable_offset + 20]
                .copy_from_slice(&41_u32.to_le_bytes());
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let error = read_gp_coded_value_slot(&mut reader, 4096, &mut refs, 0).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Unsupported);
            bytes[variable_offset + 16..variable_offset + 20]
                .copy_from_slice(&44_u32.to_le_bytes());
            let mut refs = RefTable10_1::new();
            refs.register(44);
            let mut reader = Reader::new(&bytes);
            read_object_entry_10_1(&mut reader, &mut refs).unwrap();
            let body_start = reader.position();
            let before = refs.clone();
            let error = read_md_variable_10_1(&mut reader, 4096, &mut refs, 0).unwrap_err();
            assert!(error.to_string().contains("IGPVariable"));
            assert_eq!(reader.position(), body_start);
            assert_eq!(refs, before);
        }
    }
}

#[test]
#[ignore = "需要本地 Desktop 10.8 工具箱提取文件"]
fn toolbox_spatial_statistics_md_variable_name_reaches_its_body_end() {
    use std::io::Read;

    let path = std::env::var_os("MXD2QGZ_SPATIAL_STATISTICS_TBX")
        .expect("请提供 Spatial Statistics Tools.tbx 的路径");
    let mut document = cfb::open(path).unwrap();
    let mut tool = Vec::new();
    document
        .open_stream("/Tool27")
        .unwrap()
        .read_to_end(&mut tool)
        .unwrap();
    let mut reader = Reader::new(&tool);
    reader.read_bytes(0x3b11).unwrap();
    let mut refs = RefTable10_1::new();
    let slot = read_gp_coded_value_slot(&mut reader, tool.len(), &mut refs, 0).unwrap();
    assert_eq!(
        slot.entry,
        ObjectEntry10_1::NewObject {
            class_id: MD_VARIABLE_CLASS_ID,
            key: 147,
        }
    );
    let body = slot.body.unwrap();
    assert_eq!((body.version, body.base_version), (10, 3));
    let GpCodedValue10_1::MdVariable(variable) = body.value else {
        panic!("应读取模型变量正文");
    };
    assert!(matches!(
        variable.value_name,
        BookmarkNameEntry10_1::GpDataTypeName(name)
            if name.version == 2 && matches!(name.base_uid.as_ref().map(|uid| uid.entry),
                Some(ObjectEntry10_1::NewObject { class_id: UID_CLASS_ID, key: 150 }))
    ));
    assert_eq!(refs.registered_class(150), Some(UID_CLASS_ID));
    assert_eq!(reader.position(), 0x3c56);
}

#[test]
fn md_variable_reads_composite_type_name_and_same_key_reference() {
    // v2 的名称槽位于两个内联版本体和空 IGPValue 之后。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 4 + 4 + 6 + 2 + 16]);
    let name_start = bytes.len();
    bytes.extend(GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID);
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 32]);
    bytes.extend(7_i16.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let body = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let GpCodedValue10_1::MdVariable(variable) = body.value else {
        panic!("应读取 MdVariable");
    };
    assert!(matches!(variable.value_name,
        BookmarkNameEntry10_1::GpCompositeDataTypeName { version: 1, raw_member_count: 2, members }
            if members.len() == 2));
    assert_eq!(variable.v2_short, Some(7));
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    let mut reference = bytes[..name_start + 20].to_vec();
    // 回引头的类标识与登记对象的身份无关。
    reference[name_start..name_start + 16].copy_from_slice(&MD_VARIABLE_CLASS_ID);
    reference.extend(8_i16.to_le_bytes());
    let mut reader = Reader::new(&reference);
    let body = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let GpCodedValue10_1::MdVariable(variable) = body.value else {
        panic!("应读取 MdVariable");
    };
    assert!(matches!(
        variable.value_name,
        BookmarkNameEntry10_1::BackReference {
            class_id: GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID,
            key: 5
        }
    ));
    assert_eq!(variable.v2_short, Some(8));
    assert_eq!(reader.position(), reference.len());

    // 名称头不能使登记的模型对象实现 IName。
    reference[name_start..name_start + 16].copy_from_slice(&GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID);
    for class_id in [
        MD_VARIABLE_CLASS_ID,
        MD_PROCESS_CLASS_ID,
        MD_PARAMETER_CLASS_ID,
    ] {
        let mut refs = RefTable10_1::new();
        let mut registered = class_id.to_vec();
        registered.extend(5_u32.to_le_bytes());
        read_object_entry_10_1(&mut Reader::new(&registered), &mut refs).unwrap();
        let mut reader = Reader::new(&reference);
        let error = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(refs.registered_class(5), Some(class_id));
    }
    let mut refs = RefTable10_1::new();
    refs.register(5);
    let before = refs.clone();
    let mut reader = Reader::new(&reference);
    let error = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap_err();
    assert!(error.to_string().contains("回引键 5 缺少登记类"));
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, before);
}

#[test]
fn gp_ga_search_neighborhood_domain_reads_signed_version_list_and_backref() {
    let mut bytes = GP_GA_SEARCH_NEIGHBORHOOD_DOMAIN_CLASS_ID.to_vec();
    bytes.extend(11_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(10_i32.to_le_bytes());
    bytes.extend((-3_i32).to_le_bytes());
    let end = bytes.len();
    bytes.push(0x5a);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let slot = read_gp_topo_domain_slot_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        slot.body.as_deref(),
        Some(GpTopoDomain10_1::GaSearchNeighborhood {
            version: 1,
            raw_count: 2,
            values,
        }) if values == &[10, -3]
    ));
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0x5a]);

    // 负版本通过原生 cmpw $1; jg 版本门，负计数读取零项。
    let mut neg = GP_GA_SEARCH_NEIGHBORHOOD_DOMAIN_CLASS_ID.to_vec();
    neg.extend(12_u32.to_le_bytes());
    neg.extend((-1_i16).to_le_bytes());
    neg.extend((-2_i32).to_le_bytes());
    let mut neg_reader = Reader::new(&neg);
    let neg_slot = read_gp_topo_domain_slot_10_1(&mut neg_reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        neg_slot.body.as_deref(),
        Some(GpTopoDomain10_1::GaSearchNeighborhood {
            version: -1,
            raw_count: -2,
            values,
        }) if values.is_empty()
    ));
    assert_eq!(neg_reader.position(), neg.len());

    // 版本 2 被拒绝。
    let mut bad_ver = GP_GA_SEARCH_NEIGHBORHOOD_DOMAIN_CLASS_ID.to_vec();
    bad_ver.extend(13_u32.to_le_bytes());
    bad_ver.extend(2_i16.to_le_bytes());
    bad_ver.extend(0_i32.to_le_bytes());
    assert!(read_gp_topo_domain_slot_10_1(&mut Reader::new(&bad_ver), 1024, &mut refs, 0).is_err());

    // 同键回引。
    let mut backref = GP_GA_SEARCH_NEIGHBORHOOD_DOMAIN_CLASS_ID.to_vec();
    backref.extend(11_u32.to_le_bytes());
    let mut backref_reader = Reader::new(&backref);
    let backref_slot =
        read_gp_topo_domain_slot_10_1(&mut backref_reader, 1024, &mut refs, 0).unwrap();
    assert!(matches!(
        backref_slot.entry,
        ObjectEntry10_1::BackReference { key: 11, .. }
    ));
    assert!(backref_slot.body.is_none());
    assert_eq!(backref_reader.position(), backref.len());

    // 截断报错。
    for len in [18, 22, 26] {
        let mut trunc_refs = RefTable10_1::new();
        assert!(
            read_gp_topo_domain_slot_10_1(
                &mut Reader::new(&bytes[..len]),
                1024,
                &mut trunc_refs,
                0
            )
            .is_err()
        );
    }
}

#[test]
fn md_variable_reads_ga_value_table_type_name_and_reference() {
    // 构造 MdVariable v2 名称槽携带 GPGACore.dll 的 GPGAValueTableTypeName v1。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 4 + 4 + 6 + 2 + 16]);
    let name_start = bytes.len();
    bytes.extend(GP_GA_VALUE_TABLE_TYPE_NAME_CLASS_ID);
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes()); // version
    bytes.extend(1_i32.to_le_bytes()); // column count
    bytes.extend([0; 16]); // IGPDataTypeName 空槽
    let col_name: Vec<u8> = "val\0".encode_utf16().flat_map(u16::to_le_bytes).collect();
    bytes.extend((col_name.len() as u32).to_le_bytes());
    bytes.extend(col_name);
    bytes.extend(42_i32.to_le_bytes()); // column raw_long
    bytes.extend([0; 16]); // IUID 空槽
    bytes.extend(9_i16.to_le_bytes()); // MdVariable v2_short
    let end = bytes.len();
    bytes.push(0x5a);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let body = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let GpCodedValue10_1::MdVariable(variable) = body.value else {
        panic!("应读取 MdVariable");
    };
    let BookmarkNameEntry10_1::GpGaValueTableTypeName {
        version,
        raw_column_count,
        columns,
    } = variable.value_name
    else {
        panic!("应读取 GPGAValueTableTypeName");
    };
    assert_eq!((version, raw_column_count, columns.len()), (1, 1, 1));
    assert_eq!(columns[0].data_type, BookmarkNameEntry10_1::Null);
    assert_eq!(columns[0].name, "val");
    assert_eq!(columns[0].raw_long, 42);
    assert_eq!(columns[0].uid.entry, ObjectEntry10_1::Null);
    assert_eq!(variable.v2_short, Some(9));
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0x5a]);

    // 同键回引应保留首次登记的 GPGAValueTableTypeName 类标识。
    let mut reference = bytes[..name_start + 20].to_vec();
    reference[name_start..name_start + 16].copy_from_slice(&MD_VARIABLE_CLASS_ID);
    reference.extend(11_i16.to_le_bytes());
    let mut reader = Reader::new(&reference);
    let body = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let GpCodedValue10_1::MdVariable(variable) = body.value else {
        panic!("应读取 MdVariable");
    };
    assert!(matches!(
        variable.value_name,
        BookmarkNameEntry10_1::BackReference {
            class_id: GP_GA_VALUE_TABLE_TYPE_NAME_CLASS_ID,
            key: 5
        }
    ));
    assert_eq!(variable.v2_short, Some(11));

    // 版本超限应报错并回滚游标与引用表。
    let mut bad_version = bytes.clone();
    bad_version[name_start + 20..name_start + 22].copy_from_slice(&2_u16.to_le_bytes());
    let mut fresh = RefTable10_1::new();
    let before = fresh.clone();
    let mut reader = Reader::new(&bad_version);
    assert!(read_md_variable_10_1(&mut reader, 1024, &mut fresh, 0).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(fresh, before);

    // 截断应回滚游标与已登记的新键。
    let mut fresh = RefTable10_1::new();
    let before = fresh.clone();
    let mut reader = Reader::new(&bytes[..end - 1]);
    assert!(read_md_variable_10_1(&mut reader, 1024, &mut fresh, 0).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(fresh, before);
}

#[test]
fn md_variable_reads_md_model_name_versions_and_rollback() {
    // 构造 MdVariable v2 名称槽携带 MdObjects.dll 的 MdModelName v3。
    // 元素计数为 1（空元素槽），v2 两组 LONG 各 1 项，v3 尾槽为空 IStringArray。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 4 + 4 + 6 + 2 + 16]);
    let name_start = bytes.len();
    bytes.extend(MD_MODEL_NAME_CLASS_ID);
    bytes.extend(7_u32.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes()); // MdModelName v3
    bytes.extend(1_i32.to_le_bytes()); // raw_element_count
    bytes.extend([0; 16]); // BF5ADCDD 元素空槽（独立内层 ObjectStream）
    bytes.extend(101_i32.to_le_bytes()); // first_longs[0]
    bytes.extend((-202_i32).to_le_bytes()); // second_longs[0]
    bytes.extend([0; 16]); // IStringArray 空槽（外层 ObjectStream）
    bytes.extend(13_i16.to_le_bytes()); // MdVariable v2_short
    let end = bytes.len();
    bytes.push(0x6b);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let body = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let GpCodedValue10_1::MdVariable(variable) = body.value else {
        panic!("应读取 MdVariable");
    };
    let BookmarkNameEntry10_1::MdModelName(model_name) = variable.value_name else {
        panic!("应读取 MdModelName");
    };
    assert_eq!(model_name.version, 3);
    assert_eq!(model_name.raw_element_count, 1);
    assert_eq!(model_name.elements.len(), 1);
    assert_eq!(model_name.elements[0].entry, ObjectEntry10_1::Null);
    assert_eq!(model_name.first_longs, vec![101]);
    assert_eq!(model_name.second_longs, vec![-202]);
    assert_eq!(
        model_name.names.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(variable.v2_short, Some(13));
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0x6b]);

    // 同键回引应保留首次登记的 MdModelName 类标识。
    let mut reference = bytes[..name_start + 20].to_vec();
    reference[name_start..name_start + 16].copy_from_slice(&MD_VARIABLE_CLASS_ID);
    reference.extend(15_i16.to_le_bytes());
    let mut reader = Reader::new(&reference);
    let body = read_md_variable_10_1(&mut reader, 1024, &mut refs, 0).unwrap();
    let GpCodedValue10_1::MdVariable(variable) = body.value else {
        panic!("应读取 MdVariable");
    };
    assert!(matches!(
        variable.value_name,
        BookmarkNameEntry10_1::BackReference {
            class_id: MD_MODEL_NAME_CLASS_ID,
            key: 7
        }
    ));
    assert_eq!(variable.v2_short, Some(15));

    // v2 不读 IStringArray，负版本和负计数直接通过且无元素与数组。
    for (ver, raw_count) in [(2_i16, 0_i32), (1_i16, 0_i32), (-1_i16, -3_i32)] {
        let mut v_bytes = 2_u16.to_le_bytes().to_vec();
        v_bytes.extend(1_u16.to_le_bytes());
        v_bytes.extend([0; 4 + 4 + 6 + 2 + 16]);
        v_bytes.extend(MD_MODEL_NAME_CLASS_ID);
        v_bytes.extend(9_u32.to_le_bytes());
        v_bytes.extend(ver.to_le_bytes());
        v_bytes.extend(raw_count.to_le_bytes());
        v_bytes.extend(21_i16.to_le_bytes());
        let mut reader = Reader::new(&v_bytes);
        let mut fresh = RefTable10_1::new();
        let body = read_md_variable_10_1(&mut reader, 1024, &mut fresh, 0).unwrap();
        let GpCodedValue10_1::MdVariable(variable) = body.value else {
            panic!("应读取 MdVariable");
        };
        let BookmarkNameEntry10_1::MdModelName(model_name) = variable.value_name else {
            panic!("应读取 MdModelName");
        };
        assert_eq!(
            (
                model_name.version,
                model_name.raw_element_count,
                model_name.names.is_some()
            ),
            (ver, raw_count, false)
        );
        assert_eq!(reader.position(), v_bytes.len());
    }

    // 版本 4 超限及逐字节截断均应报错并回滚游标与引用表。
    let mut bad_version = bytes.clone();
    bad_version[name_start + 20..name_start + 22].copy_from_slice(&4_u16.to_le_bytes());
    let mut fresh = RefTable10_1::new();
    let before = fresh.clone();
    let mut reader = Reader::new(&bad_version);
    assert!(read_md_variable_10_1(&mut reader, 1024, &mut fresh, 0).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(fresh, before);

    for truncate_at in 0..end {
        let mut fresh = RefTable10_1::new();
        let before = fresh.clone();
        let mut reader = Reader::new(&bytes[..truncate_at]);
        assert!(
            read_md_variable_10_1(&mut reader, 1024, &mut fresh, 0).is_err(),
            "截断长度 {truncate_at} 应报错"
        );
        assert_eq!(reader.position(), 0, "截断长度 {truncate_at} 应回滚游标");
        assert_eq!(fresh, before, "截断长度 {truncate_at} 应回滚引用表");
    }
}
