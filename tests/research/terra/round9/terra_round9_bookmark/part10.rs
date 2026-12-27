//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_gp_address_locator_style_reference_rows() {
    use mxd2qgz::layers::feature_layer_tail::{UID_CLASS_ID, UidBody10_1};
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        BookmarkEnvelopeEntry10_1, ConnectivityRule10_1, DE_FEATURE_CLASS_CLASS_ID,
        DE_FEATURE_DATASET_CLASS_ID, DE_GEOMETRIC_NETWORK_CLASS_ID, DE_RASTER_CATALOG_CLASS_ID,
        DE_RELATIONSHIP_CLASS_CLASS_ID, DE_TABLE_CLASS_ID, DE_TOPOLOGY_CLASS_ID, DataElement10_1,
        DeChild10_1, DeDataset10_1, DeFeatureClassTable10_1, DeGeometricNetwork10_1,
        DeRelationshipBase10_1, DeRelationshipClass10_1, DeRelationshipMetadata10_1, DeTable10_1,
        DeTableIndex10_1, DeTableIndexes10_1, EDGE_CONNECTIVITY_RULE_CLASS_ID,
        GP_ADDRESS_LOCATOR_STYLE_CLASS_ID, GP_GEOMETRIC_NETWORK_MEMBERSHIP_CLASS_ID,
        GP_RELATIONSHIP_CLASS_KEY_CLASS_ID, GP_SUBTYPE_CLASS_ID, GP_TOPOLOGY_MEMBERSHIP_CLASS_ID,
        GpAddressLocatorStyleConfig10_1, GpAddressLocatorStyleRow10_1,
        GpAddressLocatorStyleRowValues10_1, GpCodedValue10_1, GpControllerMembership10_1,
        GpRelationshipClassKey10_1, GpSubtype10_1, GpSubtypeField10_1, INDEX_CLASS_ID,
        INDEXES_CLASS_ID, JUNCTION_CONNECTIVITY_RULE_CLASS_ID, NET_WEIGHT_ASSOCIATION_CLASS_ID,
        NET_WEIGHT_CLASS_ID, NetWeight10_1, RELATIONSHIP_RULE_CLASS_ID, RelationshipRule10_1,
        TOPOLOGY_RULE_CLASS_ID, TopologyRule10_1,
    };
    use mxd2qgz::objects::envelope::SpatialReferenceEntry10_1;
    use mxd2qgz::objects::fields::{FIELDS_CLASS_ID, FieldsBody10_1};
    use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};
    use mxd2qgz::objects::string_array::StringArraySlot10_1;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for version in 0_u16..=4 {
        let mut payload = bookmark_string_10_1("");
        payload.extend(bookmark_string_10_1(""));
        payload.extend(1_u16.to_le_bytes());
        payload.extend(bookmark_entry_10_1(&FIELDS_CLASS_ID, 21));
        payload.extend(2_u16.to_le_bytes());
        payload.extend(0_i32.to_le_bytes());
        payload.extend([0; 32]);
        payload.extend(1_i32.to_le_bytes());
        payload.extend(bookmark_string_10_1("参考数据"));
        if version == 4 {
            payload.extend(0xffff_u16.to_le_bytes());
        }
        let raw_object_count = if version >= 2 { 2_i32 } else { 0 };
        payload.extend(raw_object_count.to_le_bytes());
        let mut uids = Vec::new();
        if version >= 2 {
            let guid = [0x47; 16];
            payload.extend(bookmark_entry_10_1(&UID_CLASS_ID, 20));
            payload.extend(1_u16.to_le_bytes());
            payload.push(1);
            payload.extend(guid);
            payload.extend(7_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&UID_CLASS_ID, 20));
            uids.extend([
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: UID_CLASS_ID,
                        key: 20,
                    },
                    body: Some(Box::new(UidBody10_1 {
                        key: 20,
                        version: 1,
                        flag: 1,
                        guid,
                        value_18: 7,
                    })),
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::BackReference {
                        class_id: UID_CLASS_ID,
                        key: 20,
                    },
                    body: None,
                },
            ]);
        }
        payload.extend(1_i32.to_le_bytes());
        payload.extend(bookmark_entry_10_1(&FIELDS_CLASS_ID, 21));
        let values = if version < 2 {
            payload.extend(1_i32.to_le_bytes());
            payload.extend(bookmark_string_10_1("字段"));
            GpAddressLocatorStyleRowValues10_1::Strings(vec![vec!["字段".into()]])
        } else {
            payload.extend(3_u16.to_le_bytes());
            payload.extend([0; 14]);
            payload.extend(5_i32.to_le_bytes());
            GpAddressLocatorStyleRowValues10_1::Variants(vec![
                PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw4(5_i32.to_le_bytes())),
            ])
        };
        payload.extend(bookmark_entry_10_1(&DE_TABLE_CLASS_ID, 22));
        payload.extend(version.to_le_bytes());
        payload.extend(2_u16.to_le_bytes());
        payload.extend(2_u16.to_le_bytes());
        payload.extend(1_u16.to_le_bytes());
        payload.extend(7_u16.to_le_bytes());
        for name in ["目录", "名称", "标题"] {
            payload.extend(bookmark_string_10_1(name));
        }
        payload.extend([0; 4]);
        payload.extend(u16::MAX.to_le_bytes());
        payload.extend(4_u32.to_le_bytes());
        for unit in "<x/>".encode_utf16().chain([0]) {
            payload.extend(unit.to_le_bytes());
        }
        payload.extend(6_i32.to_le_bytes());
        let catalog_version = (version >= 3).then_some(1_u16);
        let feature_class_id = if catalog_version.is_some() {
            DE_RASTER_CATALOG_CLASS_ID
        } else {
            DE_FEATURE_CLASS_CLASS_ID
        };
        payload.extend(bookmark_entry_10_1(&feature_class_id, 28));
        if let Some(catalog_version) = catalog_version {
            payload.extend(catalog_version.to_le_bytes());
        }
        payload.extend(1_u16.to_le_bytes());
        payload.extend([0; 10]);
        for _ in 0..3 {
            payload.extend(bookmark_string_10_1(""));
        }
        payload.extend([0; 24]);
        for _ in 0..6 {
            payload.extend(bookmark_string_10_1(""));
        }
        payload.extend([0; 76]);
        payload.extend(3_i32.to_le_bytes());
        payload.extend(4_i32.to_le_bytes());
        payload.extend(bookmark_string_10_1("形状"));
        payload.extend([1, 0, 2, 0, 3, 0]);
        payload.extend([0; 32]);
        payload.extend(bookmark_string_10_1("面积"));
        payload.extend(bookmark_string_10_1("长度"));
        payload.extend(bookmark_entry_10_1(&feature_class_id, 28));
        payload.extend(bookmark_entry_10_1(&DE_FEATURE_DATASET_CLASS_ID, 29));
        payload.extend([1, 0, 1, 0]);
        payload.extend([0; 8]);
        for _ in 0..3 {
            payload.extend(bookmark_string_10_1(""));
        }
        payload.extend([0; 54]);
        payload.extend(bookmark_entry_10_1(&DE_GEOMETRIC_NETWORK_CLASS_ID, 32));
        let network_version = version + 2;
        payload.extend(network_version.to_le_bytes());
        payload.extend([1, 0]);
        payload.extend([0; 8]);
        for _ in 0..3 {
            payload.extend(bookmark_string_10_1(""));
        }
        payload.extend([0; 54]);
        payload.extend(15_i32.to_le_bytes());
        payload.extend(bookmark_string_10_1("网络"));
        payload.extend([0; 16]);
        if network_version >= 3 {
            payload.extend(2_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&EDGE_CONNECTIVITY_RULE_CLASS_ID, 35));
            payload.extend(1_u16.to_le_bytes());
            payload.extend(bookmark_string_10_1("边"));
            payload.extend([0; 32]);
            payload.extend(1_i32.to_le_bytes());
            payload.extend(2_i32.to_le_bytes());
            payload.extend(3_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(
                &JUNCTION_CONNECTIVITY_RULE_CLASS_ID,
                36,
            ));
            payload.extend(0_u16.to_le_bytes());
            payload.extend(bookmark_string_10_1("交汇点"));
            payload.extend([0; 40]);
            payload.extend(4_u16.to_le_bytes());
            payload.extend(1_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&NET_WEIGHT_CLASS_ID, 33));
            payload.extend(1_u16.to_le_bytes());
            payload.extend(7_i32.to_le_bytes());
            payload.extend([1, 0, 0, 0, b'W', 0, 0, 0]);
            payload.extend(8_i32.to_le_bytes());
            payload.extend(9_i32.to_le_bytes());
            payload.extend(1_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&NET_WEIGHT_ASSOCIATION_CLASS_ID, 34));
            payload.extend(0_u16.to_le_bytes());
            payload.extend(7_i32.to_le_bytes());
            for name in [b'A', b'B'] {
                payload.extend([1, 0, 0, 0, name, 0, 0, 0]);
            }
        }
        if network_version >= 4 {
            payload.extend(5_u16.to_le_bytes());
            payload.extend(1.5_f64.to_le_bytes());
            payload.extend(2.5_f64.to_le_bytes());
        }
        if network_version >= 5 {
            payload.extend(6_i32.to_le_bytes());
            payload.extend(7_i32.to_le_bytes());
        }
        if network_version >= 6 {
            payload.extend(8_u16.to_le_bytes());
        }
        payload.extend(bookmark_entry_10_1(&DE_TOPOLOGY_CLASS_ID, 30));
        payload.extend([2, 0, 1, 0]);
        payload.extend([0; 8]);
        for _ in 0..3 {
            payload.extend(bookmark_string_10_1(""));
        }
        payload.extend([0; 54]);
        payload.extend(0.25_f64.to_le_bytes());
        payload.extend(0.5_f64.to_le_bytes());
        payload.extend(42_i32.to_le_bytes());
        payload.extend([0; 16]);
        payload.extend(2_i32.to_le_bytes());
        payload.extend(bookmark_entry_10_1(&TOPOLOGY_RULE_CLASS_ID, 31));
        payload.extend([1, 0, 0, 0]);
        payload.extend(bookmark_string_10_1("规则"));
        for number in [1_i32, 2] {
            payload.extend(number.to_le_bytes());
        }
        for name in ["源", "目标"] {
            payload.extend(bookmark_string_10_1(name));
        }
        for number in [3_i32, 4, 5, 6] {
            payload.extend(number.to_le_bytes());
        }
        for number in [7_u16, 8, 9, 10, 11] {
            payload.extend(number.to_le_bytes());
        }
        payload.extend(12_i32.to_le_bytes());
        payload.extend(bookmark_entry_10_1(&TOPOLOGY_RULE_CLASS_ID, 31));
        payload.extend(bookmark_entry_10_1(&DE_RELATIONSHIP_CLASS_CLASS_ID, 37));
        payload.extend(version.to_le_bytes());
        payload.extend([0; 8]);
        for _ in 0..3 {
            payload.extend(bookmark_string_10_1(""));
        }
        payload.extend([0; 22]);
        if version >= 2 {
            payload.extend([0; 40]);
            payload.extend(bookmark_string_10_1("正向"));
            payload.extend(bookmark_string_10_1("反向"));
            payload.extend([0; 8]);
            payload.extend([0, 0, 1, 0, 0, 0]);
            payload.extend(1_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&GP_RELATIONSHIP_CLASS_KEY_CLASS_ID, 38));
            payload.extend(1_u16.to_le_bytes());
            payload.extend(3_i32.to_le_bytes());
            payload.extend(bookmark_string_10_1("源键"));
            payload.extend(bookmark_string_10_1("目标键"));
            payload.extend(1_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&GP_RELATIONSHIP_CLASS_KEY_CLASS_ID, 38));
        }
        if version >= 3 {
            payload.extend(2_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&RELATIONSHIP_RULE_CLASS_ID, 39));
            payload.extend(1_u16.to_le_bytes());
            payload.extend(bookmark_string_10_1("关系规则"));
            for value in 1_i32..=10 {
                payload.extend(value.to_le_bytes());
            }
            payload.extend(bookmark_entry_10_1(&RELATIONSHIP_RULE_CLASS_ID, 39));
        }
        if version >= 2 {
            payload.extend(bookmark_entry_10_1(&FIELDS_CLASS_ID, 21));
        }
        payload.extend(11_i32.to_le_bytes());
        payload.extend(12_u16.to_le_bytes());
        payload.extend(13_u16.to_le_bytes());
        payload.extend(14_i32.to_le_bytes());
        payload.extend(bookmark_string_10_1("数据集"));
        payload.extend(15_u16.to_le_bytes());
        for name in ["A", "B", "C", "D", "E", "F"] {
            payload.extend(bookmark_string_10_1(name));
        }
        payload.extend(16_i32.to_le_bytes());
        payload.extend([0; 32]);
        payload.extend(1_i32.to_le_bytes());
        payload.extend(bookmark_entry_10_1(&GP_SUBTYPE_CLASS_ID, 25));
        payload.extend(1_u16.to_le_bytes());
        payload.extend(bookmark_string_10_1("子类型"));
        payload.extend(8_i32.to_le_bytes());
        payload.extend(1_i32.to_le_bytes());
        payload.extend(bookmark_string_10_1("字段"));
        payload.extend(bookmark_string_10_1("域"));
        payload.extend(3_u16.to_le_bytes());
        payload.extend(6_i32.to_le_bytes());
        payload.extend(2_i32.to_le_bytes());
        payload.extend(bookmark_entry_10_1(&GP_TOPOLOGY_MEMBERSHIP_CLASS_ID, 26));
        payload.extend(1_u16.to_le_bytes());
        payload.extend(bookmark_string_10_1("拓扑"));
        payload.extend((-0.0_f64).to_bits().to_le_bytes());
        payload.extend(3_i32.to_le_bytes());
        payload.extend((-4_i32).to_le_bytes());
        payload.extend(7_u16.to_le_bytes());
        payload.extend(bookmark_entry_10_1(
            &GP_GEOMETRIC_NETWORK_MEMBERSHIP_CLASS_ID,
            27,
        ));
        payload.extend(0_u16.to_le_bytes());
        for name in ["A", "B", "C"] {
            payload.extend(bookmark_string_10_1(name));
        }
        payload.extend(16_i32.to_le_bytes());
        if version >= 2 {
            payload.extend(17_u16.to_le_bytes());
            for _ in 0..2 {
                payload.extend(bookmark_string_10_1("v2"));
            }
        }
        if version >= 3 {
            payload.extend(18_u16.to_le_bytes());
            for _ in 0..4 {
                payload.extend(bookmark_string_10_1("v3"));
            }
        }
        if version >= 4 {
            payload.extend(19_u16.to_le_bytes());
        }
        payload.extend(bookmark_entry_10_1(&FIELDS_CLASS_ID, 21));
        payload.extend(bookmark_entry_10_1(&INDEXES_CLASS_ID, 23));
        payload.extend(1_u16.to_le_bytes());
        payload.extend(1_i32.to_le_bytes());
        payload.extend(bookmark_entry_10_1(&INDEX_CLASS_ID, 24));
        payload.extend([1, 0, 1, 0, 7, 0]);
        payload.extend(bookmark_string_10_1("索引"));
        payload.extend([1, 0, 1]);
        payload.extend(bookmark_entry_10_1(&FIELDS_CLASS_ID, 21));
        if version == 1 {
            payload.push(0);
        }
        if version >= 2 {
            payload.extend([0; 16]);
        }
        if version >= 3 {
            payload.extend(0_u16.to_le_bytes());
        }
        assert_legacy_topo_coded_value(
            GP_ADDRESS_LOCATOR_STYLE_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::AddressLocatorStyle {
                strings: [String::new(), String::new()],
                configuration: Some(Box::new(GpAddressLocatorStyleConfig10_1 {
                    raw_flag: 1,
                    fields: [
                        RuleSlot10_1 {
                            entry: ObjectEntry10_1::NewObject {
                                class_id: FIELDS_CLASS_ID,
                                key: 21,
                            },
                            body: Some(Box::new(FieldsBody10_1 {
                                version: 2,
                                fields: Vec::new(),
                                longs_v2: Some(Vec::new()),
                            })),
                        },
                        RuleSlot10_1 {
                            entry: ObjectEntry10_1::Null,
                            body: None,
                        },
                        RuleSlot10_1 {
                            entry: ObjectEntry10_1::Null,
                            body: None,
                        },
                    ],
                    raw_row_count: 1,
                    rows: vec![GpAddressLocatorStyleRow10_1 {
                        name: "参考数据".into(),
                        raw_short: (version == 4).then_some(0xffff),
                        raw_object_count,
                        uids,
                        raw_value_count: 1,
                        fields: RuleSlot10_1 {
                            entry: ObjectEntry10_1::BackReference {
                                class_id: FIELDS_CLASS_ID,
                                key: 21,
                            },
                            body: None,
                        },
                        values,
                        table: RuleSlot10_1 {
                            entry: ObjectEntry10_1::NewObject {
                                class_id: DE_TABLE_CLASS_ID,
                                key: 22,
                            },
                            body: Some(Box::new(DeChild10_1::Table(DeTable10_1 {
                                version,
                                dataset: DeDataset10_1 {
                                    dataset_version: 2,
                                    element: DataElement10_1 {
                                    element_version: 2,
                                    gp_value_version: 1,
                                    gp_value_short: 7,
                                    element_strings: ["目录", "名称", "标题"].map(String::from),
                                    element_shorts: [0, 0, u16::MAX],
                                    element_legacy_xml: Some("<x/>".into()),
                                    raw_child_count: 6,
                                    children: vec![
                                        RuleSlot10_1 {
                                            entry: ObjectEntry10_1::NewObject {
                                                class_id: feature_class_id,
                                                key: 28,
                                            },
                                            body: Some(Box::new(DeChild10_1::FeatureClass {
                                                derived_version: catalog_version,
                                                coverage: None,
                                                version: 1,
                                                raw_longs: [3, 4],
                                                name: "形状".into(),
                                                raw_shorts: [1, 2, 3],
                                                extent: BookmarkEnvelopeEntry10_1::Null,
                                                spatial_reference: SpatialReferenceEntry10_1::Null,
                                                strings: Some(["面积".into(), "长度".into()]),
                                                table: DeFeatureClassTable10_1::Extended(DeTable10_1 {
                                                    version: 0,
                                                    dataset: DeDataset10_1 {
                                                        dataset_version: 0,
                                                        element: DataElement10_1 {
                                                        element_version: 0,
                                                        gp_value_version: 0,
                                                        gp_value_short: 0,
                                                        element_strings: Default::default(),
                                                        element_shorts: [0; 3],
                                                        element_legacy_xml: None,
                                                        raw_child_count: 0,
                                                        children: Vec::new(),
                                                        },
                                                        dataset_longs: [0; 2],
                                                        dataset_shorts: [0; 2],
                                                        dataset_string: None,
                                                    },
                                                    raw_short: 0,
                                                    strings: Default::default(),
                                                    raw_long: 0,
                                                    string_array: StringArraySlot10_1 {
                                                        entry: ObjectEntry10_1::Null,
                                                        body: None,
                                                    },
                                                    properties: RuleSlot10_1 {
                                                        entry: ObjectEntry10_1::Null,
                                                        body: None,
                                                    },
                                                    raw_subtype_count: 0,
                                                    subtypes: Vec::new(),
                                                    raw_membership_count: 0,
                                                    memberships: Vec::new(),
                                                    v2: None,
                                                    v3: None,
                                                    v4: None,
                                                    fields: RuleSlot10_1 {
                                                        entry: ObjectEntry10_1::Null,
                                                        body: None,
                                                    },
                                                    indexes: RuleSlot10_1 {
                                                        entry: ObjectEntry10_1::Null,
                                                        body: None,
                                                    },
                                                }),
                                            })),
                                        },
                                        RuleSlot10_1 {
                                            entry: ObjectEntry10_1::BackReference {
                                                class_id: feature_class_id,
                                                key: 28,
                                            },
                                            body: None,
                                        },
                                        RuleSlot10_1 {
                                            entry: ObjectEntry10_1::NewObject {
                                                class_id: DE_FEATURE_DATASET_CLASS_ID,
                                                key: 29,
                                            },
                                            body: Some(Box::new(DeChild10_1::FeatureDataset {
            vpf_base_version: None,
                                                version: 1,
                                                geo_dataset_version: 1,
                                                dataset: DeDataset10_1 {
                                                    dataset_version: 0,
                                                    element: DataElement10_1 {
                                                    element_version: 0,
                                                    gp_value_version: 0,
                                                    gp_value_short: 0,
                                                    element_strings: Default::default(),
                                                    element_shorts: [0; 3],
                                                    element_legacy_xml: None,
                                                    raw_child_count: 0,
                                                    children: Vec::new(),
                                                    },
                                                    dataset_longs: [0; 2],
                                                    dataset_shorts: [0; 2],
                                                    dataset_string: None,
                                                },
                                                extent: BookmarkEnvelopeEntry10_1::Null,
                                                spatial_reference: SpatialReferenceEntry10_1::Null,
                                            })),
                                        },
                                        RuleSlot10_1 {
                                            entry: ObjectEntry10_1::NewObject {
                                                class_id: DE_GEOMETRIC_NETWORK_CLASS_ID,
                                                key: 32,
                                            },
                                            body: Some(Box::new(DeChild10_1::GeometricNetwork {
                                                version: network_version,
                                                geo_dataset_version: 1,
                                                dataset: DeDataset10_1 {
                                                    dataset_version: 0,
                                                    element: DataElement10_1 {
                                                    element_version: 0,
                                                    gp_value_version: 0,
                                                    gp_value_short: 0,
                                                    element_strings: Default::default(),
                                                    element_shorts: [0; 3],
                                                    element_legacy_xml: None,
                                                    raw_child_count: 0,
                                                    children: Vec::new(),
                                                    },
                                                    dataset_longs: [0; 2],
                                                    dataset_shorts: [0; 2],
                                                    dataset_string: None,
                                                },
                                                extent: BookmarkEnvelopeEntry10_1::Null,
                                                spatial_reference: SpatialReferenceEntry10_1::Null,
                                                network: DeGeometricNetwork10_1 {
                                                    metadata: Some((
                                                        15,
                                                        "网络".into(),
                                                        StringArraySlot10_1 {
                                                            entry: ObjectEntry10_1::Null,
                                                            body: None,
                                                        },
                                                    )),
                                                    raw_counts: (network_version >= 3)
                                                        .then_some([2, 1, 1]),
                                                    rules: if network_version >= 3 {
                                                        vec![
                                                            RuleSlot10_1 {
                                                                entry: ObjectEntry10_1::NewObject { class_id: EDGE_CONNECTIVITY_RULE_CLASS_ID, key: 35 },
                                                                body: Some(Box::new(ConnectivityRule10_1::Edge {
                                                                    version: 1, name: "边".into(), longs: [0; 8], raw_count: 1, pairs: vec![[2, 3]],
                                                                })),
                                                            },
                                                            RuleSlot10_1 {
                                                                entry: ObjectEntry10_1::NewObject { class_id: JUNCTION_CONNECTIVITY_RULE_CLASS_ID, key: 36 },
                                                                body: Some(Box::new(ConnectivityRule10_1::Junction {
                                                                    version: 0, name: "交汇点".into(), longs: [0; 10], short: 4,
                                                                })),
                                                            },
                                                        ]
                                                    } else {
                                                        Vec::new()
                                                    },
                                                    weights: (network_version >= 3)
                                                        .then(|| RuleSlot10_1 {
                                                            entry: ObjectEntry10_1::NewObject {
                                                                class_id: NET_WEIGHT_CLASS_ID,
                                                                key: 33,
                                                            },
                                                            body: Some(Box::new(
                                                                NetWeight10_1::Weight {
                                                                    version: 1,
                                                                    raw_long: 7,
                                                                    name: "W".into(),
                                                                    trailing_longs: [8, 9],
                                                                },
                                                            )),
                                                        })
                                                        .into_iter()
                                                        .collect(),
                                                    associations: (network_version >= 3)
                                                        .then(|| RuleSlot10_1 {
                                                            entry: ObjectEntry10_1::NewObject {
                                                                class_id:
                                                                    NET_WEIGHT_ASSOCIATION_CLASS_ID,
                                                                key: 34,
                                                            },
                                                            body: Some(Box::new(
                                                                NetWeight10_1::Association {
                                                                    version: 0,
                                                                    raw_long: 7,
                                                                    strings: [
                                                                        "A".into(),
                                                                        "B".into(),
                                                                    ],
                                                                },
                                                            )),
                                                        })
                                                        .into_iter()
                                                        .collect(),

                                                    v4: (network_version >= 4).then_some((
                                                        5,
                                                        [1.5_f64.to_bits(), 2.5_f64.to_bits()],
                                                    )),
                                                    v5: (network_version >= 5).then_some([6, 7]),
                                                    v6: (network_version >= 6).then_some(8),
                                                },
                                            })),
                                        },
                                        RuleSlot10_1 {
                                            entry: ObjectEntry10_1::NewObject {
                                                class_id: DE_TOPOLOGY_CLASS_ID,
                                                key: 30,
                                            },
                                            body: Some(Box::new(DeChild10_1::Topology {
                                                version: 2,
                                                geo_dataset_version: 1,
                                                dataset: DeDataset10_1 {
                                                    dataset_version: 0,
                                                    element: DataElement10_1 {
                                                    element_version: 0,
                                                    gp_value_version: 0,
                                                    gp_value_short: 0,
                                                    element_strings: Default::default(),
                                                    element_shorts: [0; 3],
                                                    element_legacy_xml: None,
                                                    raw_child_count: 0,
                                                    children: Vec::new(),
                                                    },
                                                    dataset_longs: [0; 2],
                                                    dataset_shorts: [0; 2],
                                                    dataset_string: None,
                                                },
                                                extent: BookmarkEnvelopeEntry10_1::Null,
                                                spatial_reference: SpatialReferenceEntry10_1::Null,
                                                value_bits: [0.25_f64.to_bits(), 0.5_f64.to_bits()],
                                                raw_long: 42,
                                                names: StringArraySlot10_1 {
                                                    entry: ObjectEntry10_1::Null,
                                                    body: None,
                                                },
                                                raw_rule_count: Some(2),
                                                rules: vec![
                                                    RuleSlot10_1 {
                                                        entry: ObjectEntry10_1::NewObject {
                                                            class_id: TOPOLOGY_RULE_CLASS_ID,
                                                            key: 31,
                                                        },
                                                        body: Some(Box::new(TopologyRule10_1 {
                                                            version: 1,
                                                            base_version: 0,
                                                            base_name: "规则".into(),
                                                            base_longs: [1, 2],
                                                            strings: ["源".into(), "目标".into()],
                                                            longs: [3, 4, 5, 6],
                                                            shorts: [7, 8, 9, 10, 11],
                                                            trailing_long: 12,
                                                        })),
                                                    },
                                                    RuleSlot10_1 {
                                                        entry: ObjectEntry10_1::BackReference {
                                                            class_id: TOPOLOGY_RULE_CLASS_ID,
                                                            key: 31,
                                                        },
                                                        body: None,
                                                    },
                                                ],
                                            })),
                                        },
                                        RuleSlot10_1 {
                                            entry: ObjectEntry10_1::NewObject {
                                                class_id: DE_RELATIONSHIP_CLASS_CLASS_ID,
                                                key: 37,
                                            },
                                            body: Some(Box::new(DeChild10_1::RelationshipClass(
                                                Box::new(DeRelationshipClass10_1 {
                                                    version,
                                                    base: DeRelationshipBase10_1::Dataset(
                                                        DeDataset10_1 {
                                                            dataset_version: 0,
                                                            element: DataElement10_1 {
                                                            element_version: 0,
                                                            gp_value_version: 0,
                                                            gp_value_short: 0,
                                                            element_strings: Default::default(),
                                                            element_shorts: [0; 3],
                                                            element_legacy_xml: None,
                                                            raw_child_count: 0,
                                                            children: Vec::new(),
                                                            },
                                                            dataset_longs: [0; 2],
                                                            dataset_shorts: [0; 2],
                                                            dataset_string: None,
                                                        },
                                                    ),
                                                    metadata: (version >= 2).then(|| {
                                                        DeRelationshipMetadata10_1 {
                                                            names: std::array::from_fn(|_| {
                                                                StringArraySlot10_1 {
                                                                    entry: ObjectEntry10_1::Null,
                                                                    body: None,
                                                                }
                                                            }),
                                                            longs: [0; 4],
                                                            strings: ["正向".into(), "反向".into()],
                                                            shorts: [0, 1, 0],
                                                            raw_key_counts: [1; 2],
                                                            keys: [
                                                                vec![RuleSlot10_1 {
                                                                    entry: ObjectEntry10_1::NewObject { class_id: GP_RELATIONSHIP_CLASS_KEY_CLASS_ID, key: 38 },
                                                                    body: Some(Box::new(GpRelationshipClassKey10_1 {
                                                                        version: 1, raw_long: 3,
                                                                        strings: ["源键".into(), "目标键".into()],
                                                                    })),
                                                                }],
                                                                vec![RuleSlot10_1 {
                                                                    entry: ObjectEntry10_1::BackReference { class_id: GP_RELATIONSHIP_CLASS_KEY_CLASS_ID, key: 38 },
                                                                    body: None,
                                                                }],
                                                            ],
                                                        }
                                                    }),
                                                    raw_rule_count: (version >= 3).then_some(2),
                                                    rules: if version >= 3 {
                                                        vec![
                                                            RuleSlot10_1 {
                                                                entry: ObjectEntry10_1::NewObject { class_id: RELATIONSHIP_RULE_CLASS_ID, key: 39 },
                                                                body: Some(Box::new(RelationshipRule10_1 {
                                                                    version: 1, name: "关系规则".into(),
                                                                    raw_longs: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
                                                                })),
                                                            },
                                                            RuleSlot10_1 {
                                                                entry: ObjectEntry10_1::BackReference { class_id: RELATIONSHIP_RULE_CLASS_ID, key: 39 },
                                                                body: None,
                                                            },
                                                        ]
                                                    } else { Vec::new() },
                                                    fields: (version >= 2).then_some(
                                                        RuleSlot10_1 {
                                                            entry: ObjectEntry10_1::BackReference {
                                                                class_id: FIELDS_CLASS_ID,
                                                                key: 21,
                                                            },
                                                            body: None,
                                                        },
                                                    ),
                                                    v6: None,
                                                }),
                                            ))),
                                        },
                                    ],
                                    },
                                    dataset_longs: [11, 14],
                                    dataset_shorts: [12, 13],
                                    dataset_string: Some("数据集".into()),
                                },
                                raw_short: 15,
                                strings: ["A", "B", "C", "D", "E", "F"].map(String::from),
                                raw_long: 16,
                                string_array: StringArraySlot10_1 {
                                    entry: ObjectEntry10_1::Null,
                                    body: None,
                                },
                                properties: RuleSlot10_1 {
                                    entry: ObjectEntry10_1::Null,
                                    body: None,
                                },
                                raw_subtype_count: 1,
                                subtypes: vec![RuleSlot10_1 {
                                    entry: ObjectEntry10_1::NewObject {
                                        class_id: GP_SUBTYPE_CLASS_ID,
                                        key: 25,
                                    },
                                    body: Some(Box::new(GpSubtype10_1 {
                                        version: 1,
                                        name: "子类型".into(),
                                        raw_code: 8,
                                        raw_count: 1,
                                        fields: vec![GpSubtypeField10_1 {
                                            strings: ["字段".into(), "域".into()],
                                            default: PropertyValueObjectStream10_1::Inline(
                                                PropertyValue10_1::Raw4(6_i32.to_le_bytes()),
                                            ),
                                        }],
                                    })),
                                }],
                                raw_membership_count: 2,
                                memberships: vec![
                                    RuleSlot10_1 {
                                        entry: ObjectEntry10_1::NewObject {
                                            class_id: GP_TOPOLOGY_MEMBERSHIP_CLASS_ID,
                                            key: 26,
                                        },
                                        body: Some(Box::new(
                                            GpControllerMembership10_1::Topology {
                                                version: 1,
                                                name: "拓扑".into(),
                                                value_bits: (-0.0_f64).to_bits(),
                                                raw_longs: [3, -4],
                                                raw_short: 7,
                                            },
                                        )),
                                    },
                                    RuleSlot10_1 {
                                        entry: ObjectEntry10_1::NewObject {
                                            class_id: GP_GEOMETRIC_NETWORK_MEMBERSHIP_CLASS_ID,
                                            key: 27,
                                        },
                                        body: Some(Box::new(
                                            GpControllerMembership10_1::GeometricNetwork {
                                                version: 0,
                                                strings: ["A", "B", "C"].map(String::from),
                                                raw_long: 16,
                                            },
                                        )),
                                    },
                                ],
                                v2: (version >= 2)
                                    .then(|| (17, std::array::from_fn(|_| "v2".into()))),
                                v3: (version >= 3)
                                    .then(|| (18, std::array::from_fn(|_| "v3".into()))),
                                v4: (version >= 4).then_some(19),
                                fields: RuleSlot10_1 {
                                    entry: ObjectEntry10_1::BackReference {
                                        class_id: FIELDS_CLASS_ID,
                                        key: 21,
                                    },
                                    body: None,
                                },
                                indexes: RuleSlot10_1 {
                                    entry: ObjectEntry10_1::NewObject {
                                        class_id: INDEXES_CLASS_ID,
                                        key: 23,
                                    },
                                    body: Some(Box::new(DeTableIndexes10_1 {
                                        version: 1,
                                        raw_count: 1,
                                        entries: vec![RuleSlot10_1 {
                                            entry: ObjectEntry10_1::NewObject {
                                                class_id: INDEX_CLASS_ID,
                                                key: 24,
                                            },
                                            body: Some(Box::new(DeTableIndex10_1 {
                                                version: 1,
                                                gp_value_version: 1,
                                                gp_value_short: 7,
                                                name: "索引".into(),
                                                flags: [1, 0, 1],
                                                fields: RuleSlot10_1 {
                                                    entry: ObjectEntry10_1::BackReference {
                                                        class_id: FIELDS_CLASS_ID,
                                                        key: 21,
                                                    },
                                                    body: None,
                                                },
                                            })),
                                        }],
                                    })),
                                },
                            }))),
                        },
                    }],
                    legacy_byte: (version == 1).then_some(0),
                    properties: (version >= 2).then_some(RuleSlot10_1 {
                        entry: ObjectEntry10_1::Null,
                        body: None,
                    }),
                    variant_flag: (version >= 3).then_some(0),
                    variant: None,
                    table: None,
                })),
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_index_coded_value() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{DeTableIndex10_1, GpCodedValue10_1, INDEX_CLASS_ID};
    use mxd2qgz::objects::fields::{FIELDS_CLASS_ID, FieldsBody10_1};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut payload = bookmark_string_10_1("索引");
    payload.extend([1, 0, 1]);
    payload.extend(bookmark_entry_10_1(&FIELDS_CLASS_ID, 21));
    payload.extend(0_u16.to_le_bytes());
    payload.extend(0_i32.to_le_bytes());

    for version in 0_u16..=1 {
        assert_legacy_topo_coded_value(
            INDEX_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::Index(Box::new(DeTableIndex10_1 {
                version,
                gp_value_version: 1,
                gp_value_short: 7,
                name: "索引".into(),
                flags: [1, 0, 1],
                fields: RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: FIELDS_CLASS_ID,
                        key: 21,
                    },
                    body: Some(Box::new(FieldsBody10_1 {
                        version: 0,
                        fields: Vec::new(),
                        longs_v2: None,
                    })),
                },
            })),
        );
    }
}

#[test]
fn feature_bookmark_reads_xml_index_tag_coded_values() {
    use mxd2qgz::maps::map_surround::{GpCodedValue10_1, XML_INDEX_TAG_CLASS_ID};

    let mut payload = 3_u32.to_le_bytes().to_vec();
    for unit in "tag".encode_utf16().chain([0]) {
        payload.extend(unit.to_le_bytes());
    }
    payload.extend(0x8765_4321_u32.to_le_bytes());
    payload.extend(7_u32.to_le_bytes());
    payload.extend(0_u32.to_le_bytes());

    for version in [0, 1] {
        assert_legacy_topo_coded_value(
            XML_INDEX_TAG_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::XmlIndexTag {
                first: "tag".into(),
                raw_longs: [0x8765_4321, 7],
                second: String::new(),
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_xml_index_tags_collection() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GpCodedValue10_1, GpCodedValueBody10_1, XML_INDEX_TAG_CLASS_ID, XML_INDEX_TAGS_CLASS_ID,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let tag = bookmark_entry_10_1(&XML_INDEX_TAG_CLASS_ID, 20);
    let mut payload = 2_i32.to_le_bytes().to_vec();
    payload.extend(&tag);
    payload.extend([1, 0, 1, 0, 0, 0]);
    payload.extend([0; 16]);
    payload.extend(&tag);
    assert_legacy_topo_coded_value(
        XML_INDEX_TAGS_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::XmlIndexTags {
            raw_count: 2,
            tags: vec![
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: XML_INDEX_TAG_CLASS_ID,
                        key: 20,
                    },
                    body: Some(Box::new(GpCodedValueBody10_1 {
                        version: 1,
                        base_version: 1,
                        base_short: 0,
                        value: GpCodedValue10_1::XmlIndexTag {
                            first: String::new(),
                            raw_longs: [0, 0],
                            second: String::new(),
                        },
                    })),
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::BackReference {
                        class_id: XML_INDEX_TAG_CLASS_ID,
                        key: 20,
                    },
                    body: None,
                },
            ],
        },
    );
}
