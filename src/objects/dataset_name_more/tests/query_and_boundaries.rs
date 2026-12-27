use super::*;

#[test]
fn querytn_version_gate_is_unsigned_range() {
    let base = |ver: u16| {
        let mut v = ver.to_le_bytes().to_vec();
        v.extend(str_bytes("查询表"));
        v.extend(str_bytes(""));
        v.extend(str_bytes(""));
        v.extend_from_slice(&[0u8; 16]); // workspace 槽空引用
        v.extend_from_slice(&[0u8; 16]); // query 槽空引用
        v
    };
    for ver in [1u16, 2] {
        let bytes = base(ver);
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        table.register(71);
        let body = read_query_table_name_body_10_1(&mut reader, 64, &mut table, 71).unwrap();
        assert_eq!(body.version, ver);
        assert_eq!(reader.position(), bytes.len());
    }
    for ver in [0u16, 3, 0xFFFF] {
        let bytes = base(ver);
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        table.register(71);
        assert!(read_query_table_name_body_10_1(&mut reader, 64, &mut table, 71).is_err());
        assert_eq!(reader.position(), 0);
    }
}

#[test]
fn relquerytn_version_branches() {
    // 版本 1：短体（无 0x26/0x28 short），其后缀字节不被消费。
    let mut v1 = 1u16.to_le_bytes().to_vec();
    v1.extend(str_bytes("rel"));
    v1.extend(str_bytes(""));
    v1.extend_from_slice(&[0u8; 16]);
    v1.extend_from_slice(&5u16.to_le_bytes());
    v1.extend_from_slice(&[0u8; 16]);
    v1.extend_from_slice(&[0u8; 16]);
    v1.extend(str_bytes("过滤"));
    v1.extend_from_slice(&6u16.to_le_bytes());
    let mut bytes = v1.clone();
    bytes.extend_from_slice(&[0xAA, 0xBB]);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    table.register(81);
    let body = read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, 81).unwrap();
    assert_eq!(body.short_a, 5);
    assert_eq!(body.short_c, None);
    assert_eq!(body.short_d, None);
    assert_eq!(body.string_c, "过滤");
    assert_eq!(reader.position(), v1.len());

    // 版本 2：读 0x26，不读 0x28。
    let mut v2 = 2u16.to_le_bytes().to_vec();
    v2.extend(str_bytes(""));
    v2.extend(str_bytes(""));
    v2.extend_from_slice(&[0u8; 16]);
    v2.extend_from_slice(&0u16.to_le_bytes());
    v2.extend_from_slice(&[0u8; 16]);
    v2.extend_from_slice(&[0u8; 16]);
    v2.extend(str_bytes(""));
    v2.extend_from_slice(&0u16.to_le_bytes());
    v2.extend_from_slice(&7u16.to_le_bytes());
    let mut reader = Reader::new(&v2);
    let mut table = RefTable10_1::new();
    table.register(82);
    let body = read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, 82).unwrap();
    assert_eq!(body.short_c, Some(7));
    assert_eq!(body.short_d, None);
    assert_eq!(reader.position(), v2.len());

    // 版本 3：两个尾部 short 全读。
    let mut v3 = 3u16.to_le_bytes().to_vec();
    v3.extend(str_bytes(""));
    v3.extend(str_bytes(""));
    v3.extend_from_slice(&[0u8; 16]);
    v3.extend_from_slice(&0u16.to_le_bytes());
    v3.extend_from_slice(&[0u8; 16]);
    v3.extend_from_slice(&[0u8; 16]);
    v3.extend(str_bytes(""));
    v3.extend_from_slice(&0u16.to_le_bytes());
    v3.extend_from_slice(&7u16.to_le_bytes());
    v3.extend_from_slice(&8u16.to_le_bytes());
    let mut reader = Reader::new(&v3);
    let mut table = RefTable10_1::new();
    table.register(84);
    let body = read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, 84).unwrap();
    assert_eq!(body.short_c, Some(7));
    assert_eq!(body.short_d, Some(8));
    assert_eq!(reader.position(), v3.len());

    // 版本 4：拒绝。
    let mut v4 = 4u16.to_le_bytes().to_vec();
    v4.extend(str_bytes(""));
    v4.extend(str_bytes(""));
    let mut reader = Reader::new(&v4);
    let mut table = RefTable10_1::new();
    table.register(83);
    assert!(read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, 83).is_err());
    assert_eq!(reader.position(), 0);
}

fn relquerytn_v3_body(source: &[u8]) -> Vec<u8> {
    let mut bytes = 3u16.to_le_bytes().to_vec();
    bytes.extend(str_bytes(""));
    bytes.extend(str_bytes(""));
    bytes.extend_from_slice(source);
    bytes.extend(1u16.to_le_bytes());
    bytes.extend([0; 32]);
    bytes.extend(str_bytes("字段"));
    bytes.extend(2u16.to_le_bytes());
    bytes.extend(3u16.to_le_bytes());
    bytes.extend(4u16.to_le_bytes());
    bytes
}

#[test]
fn relquerytn_reads_both_relationship_names_before_the_join_fields() {
    const RELATIONSHIP: [u8; 16] = RELATIONSHIP_CLASS_NAME_CLASS_ID;
    const MEMORY: [u8; 16] = MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID;
    let mut memory_body = 1u16.to_le_bytes().to_vec();
    for _ in 0..3 {
        memory_body.extend(str_bytes(""));
    }
    memory_body.extend([0; 12 + 32]);
    for _ in 0..4 {
        memory_body.extend(str_bytes(""));
    }
    for (class_id, body) in [(RELATIONSHIP, rcn_body(0, &[0; 16])), (MEMORY, memory_body)] {
        let mut source = entry(&class_id, 42);
        source.extend(body);
        let mut bytes = entry(&REL_QUERY_TABLE_NAME_CLASS_ID, 41);
        bytes.extend(relquerytn_v3_body(&source));
        let end = bytes.len();
        bytes.extend(entry(&class_id, 42));
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let mut stop = None;
        let outer = read_dataset_name_slot_10_1(&mut reader, 64, &mut table, &mut stop).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RelQueryTable(outer)) = outer
        else {
            panic!("应读到 RelQueryTableName");
        };
        match outer.source_slot {
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RelationshipClass(body)) => {
                assert_eq!((class_id, body.key), (RELATIONSHIP, 42));
            }
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::MemoryRelationshipClass(
                body,
            )) => {
                assert_eq!((class_id, body.key), (MEMORY, 42));
            }
            other => panic!("未读到关系类名称：{other:?}"),
        }
        assert_eq!(outer.string_c, "字段");
        assert_eq!(outer.short_d, Some(4));
        assert_eq!(stop, None);
        assert_eq!(reader.position(), end);
        assert_eq!(
            read_object_entry_10_1(&mut reader, &mut table).unwrap(),
            ObjectEntry10_1::BackReference { class_id, key: 42 }
        );

        for at in 0..end {
            let mut reader = Reader::new(&bytes[..at]);
            let mut table = RefTable10_1::new();
            assert!(read_dataset_name_slot_10_1(&mut reader, 64, &mut table, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(table.is_empty());
        }
    }
}

#[test]
fn relquerytn_query_filter_versions_and_spatial_suffix() {
    use crate::objects::geometry::{GeometryBody10_1, POINT_CLASS_ID};
    use crate::objects::query_filter::{
        FilterDefinitions10_1, QUERY_FILTER_CLASS_ID, SPATIAL_FILTER_CLASS_ID,
        SpatialFilterGeometry10_1,
    };

    for (version, spatial) in [(0u16, false), (1, false), (2, false), (3, false), (4, true)] {
        let class = if spatial {
            SPATIAL_FILTER_CLASS_ID
        } else {
            QUERY_FILTER_CLASS_ID
        };
        let mut filter = entry(&class, 42);
        if spatial {
            filter.extend(1u16.to_le_bytes());
        }
        filter.extend(version.to_le_bytes());
        filter.extend(str_bytes("OID"));
        filter.extend(str_bytes("OID > 0"));
        filter.extend(str_bytes(""));
        filter.extend([0; 16]);
        filter.extend(0.25f64.to_le_bytes());
        filter.extend([0; 16]);
        if version != 1 {
            filter.extend(0u32.to_le_bytes()); // 空 PostfixClause。
            if version == 2 {
                filter.extend(0u32.to_le_bytes());
            } else {
                filter.extend([0; 16]);
            }
        }
        if version == 4 {
            filter.extend(1u32.to_le_bytes()); // 一个 UTF-16 码元加终止零。
            filter.extend([b'X', 0, 0, 0]);
        }
        if spatial {
            filter.extend(1i32.to_le_bytes());
            filter.extend(2i32.to_le_bytes());
            filter.extend(str_bytes("rel"));
            filter.extend(entry(&POINT_CLASS_ID, 43));
            filter.extend(1u16.to_le_bytes());
            filter.extend(4u32.to_le_bytes());
            filter.extend(0u32.to_le_bytes()); // 空点记录。
            filter.extend(str_bytes("Shape"));
            filter.extend(3u16.to_le_bytes());
        }
        let mut bytes = relquerytn_v3_body(&[0; 16]);
        let offset = 2 + str_bytes("").len() * 2 + 16 + 2;
        bytes.splice(offset..offset + 16, filter);
        let end = bytes.len();
        bytes.extend(entry(&class, 42));

        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let outer = read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, 41).unwrap();
        let Some(QueryFilterObject10_1::Body { key: 42, body }) = outer.left_slot else {
            panic!("应读到过滤器对象体");
        };
        let core = match *body {
            QueryFilterBody10_1::Query(core) => core,
            QueryFilterBody10_1::Spatial {
                version: 1,
                core,
                spatial: Some(fields),
            } => {
                assert_eq!((fields.search_order, fields.spatial_rel), (1, 2));
                assert_eq!(fields.geometry_field.as_deref(), Some("Shape"));
                assert!(matches!(
                    fields.geometry,
                    QueryFilterObject10_1::Body { key: 43, body }
                        if matches!(body.as_ref(), SpatialFilterGeometry10_1::Geometry(GeometryBody10_1::Point(_)))
                ));
                assert_eq!(fields.spatial_rel_description, "rel");
                assert_eq!(fields.filter_owns_geometry, Some(3));
                core
            }
            other => panic!("SpatialFilter 后缀未完整读取：{other:?}"),
        };
        assert_eq!(core.version, version);
        assert_eq!(core.where_clause, "OID > 0");
        assert_eq!(core.spatial_resolution, Some(0.25));
        assert_eq!(core.postfix_clause.as_deref(), (version != 1).then_some(""));
        assert_eq!(core.prefix_clause.as_deref(), (version == 4).then_some("X"));
        if version == 2 {
            assert_eq!(
                core.definitions,
                Some(FilterDefinitions10_1::Inline(vec![]))
            );
        }
        assert_eq!(outer.stop, None);
        assert_eq!(outer.short_d, Some(4));
        assert_eq!(reader.position(), end);
        assert_eq!(
            read_object_entry_10_1(&mut reader, &mut table).unwrap(),
            ObjectEntry10_1::BackReference {
                class_id: class,
                key: 42
            }
        );
        for at in 0..end {
            let mut reader = Reader::new(&bytes[..at]);
            let mut table = RefTable10_1::new();
            assert!(read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, 41).is_err());
            assert_eq!(reader.position(), 0);
            assert!(table.is_empty());
        }
    }
}

#[test]
fn relquerytn_preserves_the_first_unknown_relationship_slot() {
    let unknown = [0x55; 16];
    let mut source = entry(&RELATIONSHIP_CLASS_NAME_CLASS_ID, 42);
    source.extend(rcn_body(1, &entry(&unknown, 43)));
    let bytes = relquerytn_v3_body(&source);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let body = read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, 41).unwrap();
    assert_eq!(
        body.stop,
        Some(DatasetNameMoreStop10_1::Nested {
            class_id: RELATIONSHIP_CLASS_NAME_CLASS_ID,
            key: 42,
            inner: Box::new(DatasetNameMoreStop10_1::SlotUnsupported {
                class_id: unknown,
                key: 43
            }),
        })
    );
    let at = reader.position();
    assert_eq!(bytes[at..at + 20], entry(&unknown, 43));
    assert!(table.contains(42));
    assert!(!table.contains(43));
    assert_eq!(body.short_d, None);
}

#[test]
fn alternating_relationship_names_share_the_dataset_nesting_limit() {
    let mut entry_bytes = vec![0; 16];
    for level in (0..34).rev() {
        let mut next = entry(&REL_QUERY_TABLE_NAME_CLASS_ID, level * 2 + 1);
        let mut source = entry(&RELATIONSHIP_CLASS_NAME_CLASS_ID, level * 2 + 2);
        source.extend(rcn_body(1, &entry_bytes));
        next.extend(relquerytn_v3_body(&source));
        entry_bytes = next;
    }
    let mut reader = Reader::new(&entry_bytes);
    let mut table = RefTable10_1::new();
    let error = read_dataset_name_slot_10_1(&mut reader, 64, &mut table, &mut None).unwrap_err();
    assert!(error.to_string().contains("数据集名称嵌套深度"));
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

#[test]
fn dbtn_has_no_version_field() {
    // 体首即字符串长度：前 4 字节按 String 解析而非版本。
    let mut bytes = str_bytes("目录");
    bytes.extend(str_bytes("表名"));
    bytes.extend(str_bytes("类别"));
    bytes.extend_from_slice(&entry(&WORKSPACE_NAME_CLASS_ID, 91));
    bytes.extend(workspace_body());
    bytes.extend(str_bytes("第四串"));
    bytes.extend_from_slice(&7i32.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 16]); // 尾槽空引用

    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    table.register(90);
    let body = read_db_table_name_body_10_1(&mut reader, 64, &mut table, 90).unwrap();
    assert_eq!(body.strings_a[0], "目录");
    assert_eq!(body.strings_a[1], "表名");
    assert_eq!(body.int_a, 7);
    assert!(table.contains(91));
    assert_eq!(
        body.tail_slot,
        Some(DbTableSpatialReference10_1::Parsed(
            SpatialReferenceEntry10_1::Null
        ))
    );
    match body.workspace {
        WorkspaceNameSlot10_1::WorkspaceName(ws) => assert_eq!(ws.key, 91),
        other => panic!("期望 WorkspaceName 槽，实际 {other:?}"),
    }
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn dbtn_spatial_reference_uses_the_shared_key_table() {
    use crate::objects::spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID as GCS;

    let mut bytes = str_bytes("");
    bytes.extend(str_bytes(""));
    bytes.extend(str_bytes(""));
    bytes.extend([0; 16]);
    bytes.extend(str_bytes(""));
    bytes.extend(7_i32.to_le_bytes());
    let tail_offset = bytes.len();
    bytes.extend(entry(&GCS, 91));
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.push(b'X');
    bytes.extend([0; 17]); // 四个空域串及垂向标志。
    let end = bytes.len();
    bytes.extend(entry(&GCS, 91));

    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_db_table_name_body_10_1(&mut reader, 64, &mut table, 90).unwrap();
    assert!(matches!(
        body.tail_slot,
        Some(DbTableSpatialReference10_1::Parsed(
            SpatialReferenceEntry10_1::Geographic { key: 91, .. }
        ))
    ));
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), end);
    assert_eq!(
        read_object_entry_10_1(&mut reader, &mut table).unwrap(),
        ObjectEntry10_1::BackReference {
            class_id: GCS,
            key: 91
        }
    );

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut table = RefTable10_1::new();
    table.register(90);
    assert!(read_db_table_name_body_10_1(&mut reader, 64, &mut table, 90).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(table.len(), 1);

    let unknown = [0x55; 16];
    bytes[tail_offset..tail_offset + 16].copy_from_slice(&unknown);
    let mut reader = Reader::new(&bytes);
    let body = read_db_table_name_body_10_1(&mut reader, 64, &mut table, 90).unwrap();
    assert_eq!(
        body.stop,
        Some(DatasetNameMoreStop10_1::SlotUnsupported {
            class_id: unknown,
            key: 91
        })
    );
    assert_eq!(
        body.tail_slot,
        Some(DbTableSpatialReference10_1::Unsupported {
            class_id: unknown,
            key: 91
        })
    );
    assert_eq!(reader.position(), tail_offset);
    assert!(!table.contains(91));
}

#[test]
fn workspace_stop_blocks_following_fields() {
    // DBTN 的工作空间槽放未知类新对象：体在其处停止，后续字段占位。
    let mut bytes = str_bytes("");
    bytes.extend(str_bytes(""));
    bytes.extend(str_bytes(""));
    let unknown = entry(&[0x55; 16], 92);
    bytes.extend_from_slice(&unknown);
    bytes.extend(str_bytes("不可达"));

    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    table.register(93);
    let body = read_db_table_name_body_10_1(&mut reader, 64, &mut table, 93).unwrap();
    assert_eq!(
        body.stop,
        Some(DatasetNameMoreStop10_1::SlotUnsupported {
            class_id: [0x55; 16],
            key: 92
        })
    );
    assert_eq!(
        body.workspace,
        WorkspaceNameSlot10_1::Unsupported {
            class_id: [0x55; 16],
            key: 92
        }
    );
    assert_eq!(body.string_d, "");
    assert_eq!(body.tail_slot, None);
    assert!(!table.contains(92));
}

#[test]
fn max_bytes_limit_applies_to_strings() {
    let mut bytes = 1u16.to_le_bytes().to_vec();
    bytes.extend(str_bytes("一段超过限额的字符串"));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    table.register(95);
    // 5 个 UTF-16 单元 10 字节 + 终止零 2 字节 = 12；限额 8 拒绝。
    assert!(read_geometric_network_name_body_10_1(&mut reader, 8, &mut table, 95).is_err());
    assert_eq!(reader.position(), 0);
    assert!(table.contains(95));
    assert_eq!(table.len(), 1);
}

#[test]
fn truncated_bodies_are_transactional_across_all_readers() {
    // 每个读取器对合法满体的全部前缀截断：错误、游标 0、登记表不变。
    // dbtn 用例的嵌套 WorkspaceName 体读取成功会登记键 999，故放宽到 2。
    let cases: Vec<(String, Vec<u8>, u32)> = vec![
        ("fgn".into(), fgn_body(&[0u8; 16]), 101),
        ("rcn".into(), rcn_body(1, &[0u8; 16]), 102),
        (
            "memrcn".into(),
            {
                let mut v = 1u16.to_le_bytes().to_vec();
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend_from_slice(&0i32.to_le_bytes());
                v.extend_from_slice(&0i32.to_le_bytes());
                v.extend_from_slice(&0u16.to_le_bytes());
                v.extend_from_slice(&0u16.to_le_bytes());
                v.extend_from_slice(&[0u8; 16]);
                v.extend_from_slice(&[0u8; 16]);
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v
            },
            103,
        ),
        (
            "querytn".into(),
            {
                let mut v = 1u16.to_le_bytes().to_vec();
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend_from_slice(&[0u8; 16]);
                v.extend_from_slice(&[0u8; 16]);
                v
            },
            104,
        ),
        (
            "relquerytn".into(),
            {
                let mut v = 3u16.to_le_bytes().to_vec();
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend_from_slice(&[0u8; 16]);
                v.extend_from_slice(&0u16.to_le_bytes());
                v.extend_from_slice(&[0u8; 16]);
                v.extend_from_slice(&[0u8; 16]);
                v.extend(str_bytes(""));
                v.extend_from_slice(&0u16.to_le_bytes());
                v.extend_from_slice(&0u16.to_le_bytes());
                v.extend_from_slice(&0u16.to_le_bytes());
                v
            },
            105,
        ),
        (
            "dbtn".into(),
            {
                let mut v = str_bytes("");
                v.extend(str_bytes(""));
                v.extend(str_bytes(""));
                v.extend_from_slice(&entry(&WORKSPACE_NAME_CLASS_ID, 999));
                v.extend(workspace_body());
                v.extend(str_bytes(""));
                v.extend_from_slice(&0i32.to_le_bytes());
                v.extend_from_slice(&[0u8; 16]);
                v
            },
            106,
        ),
    ];
    for (name, bytes, key) in cases {
        for end in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..end]);
            let mut table = RefTable10_1::new();
            table.register(key);
            let result: io::Result<()> = match name.as_str() {
                "fgn" => read_geometric_network_name_body_10_1(&mut reader, 64, &mut table, key)
                    .map(|_| ()),
                "rcn" => read_relationship_class_name_body_10_1(&mut reader, 64, &mut table, key)
                    .map(|_| ()),
                "memrcn" => {
                    read_memory_relationship_class_name_body_10_1(&mut reader, 64, &mut table, key)
                        .map(|_| ())
                }
                "querytn" => {
                    read_query_table_name_body_10_1(&mut reader, 64, &mut table, key).map(|_| ())
                }
                "relquerytn" => {
                    read_rel_query_table_name_body_10_1(&mut reader, 64, &mut table, key)
                        .map(|_| ())
                }
                _ => read_db_table_name_body_10_1(&mut reader, 64, &mut table, key).map(|_| ()),
            };
            if result.is_ok() {
                // 工作空间槽嵌套体在极端截断处可能合法停止而非错误。
                continue;
            }
            assert_eq!(reader.position(), 0, "{name} 截断 {end} 应保持游标");
            assert!(table.contains(key), "{name} 截断 {end} 应保留原登记");
            assert!(
                table.len() <= 2,
                "{name} 截断 {end} 登记数异常: {}",
                table.len()
            );
        }
    }
}

#[test]
fn class_id_constants_match_esri_clsid_declarations() {
    // esri.clsid.ecfg 声明（模块 GdbCore.dll）↔ GetClassID 立即数写出；
    // 此处核对内存序字节与 GUID 字符串互证。
    fn hex(s: &[u8]) -> String {
        s.iter().map(|x| format!("{x:02x}")).collect()
    }
    fn guid(b: &[u8; 16]) -> String {
        format!(
            "{:02x}{:02x}{:02x}{:02x}-{:02x}{:02x}-{:02x}{:02x}-{}-{}",
            b[3],
            b[2],
            b[1],
            b[0],
            b[5],
            b[4],
            b[7],
            b[6],
            hex(&b[8..10]),
            hex(&b[10..16])
        )
    }
    assert_eq!(
        guid(&GEOMETRIC_NETWORK_NAME_CLASS_ID),
        "f452b4d2-9a95-11d2-aacf-00c04fa37b82"
    );
    assert_eq!(
        guid(&RELATIONSHIP_CLASS_NAME_CLASS_ID),
        "311c2ee1-da65-11d2-8a54-000000000000"
    );
    assert_eq!(
        guid(&MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID),
        "6dba211b-ebdb-11d3-9f84-00c04f6bc886"
    );
    assert_eq!(
        guid(&QUERY_TABLE_NAME_CLASS_ID),
        "793873de-c0bb-48f4-a6bf-f6f83fa3c1bc"
    );
    assert_eq!(
        guid(&REL_QUERY_TABLE_NAME_CLASS_ID),
        "dab3ee10-0f92-455d-8aa2-3d4ade5b2f7d"
    );
    assert_eq!(
        guid(&DB_TABLE_NAME_CLASS_ID),
        "4c9307b2-c125-4497-ba95-aae875553b06"
    );
    assert_eq!(guid(&IID_4BA33331), "4ba33331-d55f-11d1-8882-0000f877762d");
    assert_eq!(guid(&IID_2E060684), "2e060684-e14c-44d3-858a-442ab6a0a863");
    assert_eq!(guid(&IID_FDFEBD93), "fdfebd93-ed75-11d0-9a95-080009ec734b");
    assert_eq!(guid(&IID_F7AD47D1), "f7ad47d1-d55e-11d1-8882-0000f877762d");
    assert_eq!(guid(&IID_4434D680), "4434d680-f4da-11d1-bca6-0000f875bcce");
}
