//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_raster_statistics_versioned_ignore_values() {
    use mxd2qgz::maps::map_surround::{
        GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID, GpCodedValue10_1, GpRasterEnvironment10_1,
        GpRasterEnvironmentParameters10_1, GpRasterStatisticsIgnoreValues10_1 as IgnoreValues,
    };

    for version in 0_u16..=3 {
        let mut payload = Vec::new();
        let legacy_name = (version == 2).then(|| {
            payload.extend([0; 16]);
            Box::new(BookmarkNameEntry10_1::Null)
        });
        let raw_short = 0xffff_u16;
        let raw_longs = [7_i32, -8];
        payload.extend(raw_short.to_le_bytes());
        payload.extend(raw_longs.iter().flat_map(|value| value.to_le_bytes()));
        let ignore_values = if version <= 1 {
            let bytes = [1, 0, 0xfd, 0xff];
            payload.extend(bytes);
            IgnoreValues::LegacyBytes(bytes)
        } else {
            let text = "-1 0";
            payload.extend(4_u32.to_le_bytes());
            payload.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
            payload.extend([0, 0]);
            IgnoreValues::Text(text.to_owned())
        };
        assert_legacy_topo_coded_value(
            GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::RasterEnvironment(Box::new(GpRasterEnvironment10_1 {
                legacy_name,
                parameters: GpRasterEnvironmentParameters10_1::Statistics {
                    raw_short,
                    raw_longs,
                    ignore_values,
                },
            })),
        );
    }
}

#[test]
fn feature_bookmark_reads_analysis_cell_size_and_member_string() {
    use mxd2qgz::maps::map_surround::{GP_ANALYSIS_CELL_SIZE_CLASS_ID, GpCodedValue10_1};

    for (version, size_bits, raw_text) in [
        (0_u16, (-0.0_f64).to_bits(), ""),
        (1, 12.5_f64.to_bits(), "栅格"),
    ] {
        let mut payload = size_bits.to_le_bytes().to_vec();
        payload.extend(bookmark_string_10_1(raw_text));
        assert_legacy_topo_coded_value(
            GP_ANALYSIS_CELL_SIZE_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::AnalysisCellSize {
                size_bits,
                raw_text: raw_text.to_owned(),
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_arc_info_item_fields_in_stream_order() {
    use mxd2qgz::maps::map_surround::{GP_ARC_INFO_ITEM_CLASS_ID, GpCodedValue10_1};

    let strings = ["编号", "CODE"];
    let raw_longs = [11_i32, -2, 3, -4, 5];
    let raw_shorts = [0x8001_u16, 2, 0xffff];
    let mut payload = bookmark_string_10_1(strings[0]);
    payload.extend(bookmark_string_10_1(strings[1]));
    payload.extend(raw_longs.iter().flat_map(|raw| raw.to_le_bytes()));
    payload.extend(raw_shorts.iter().flat_map(|raw| raw.to_le_bytes()));

    for version in [0, 1] {
        assert_legacy_topo_coded_value(
            GP_ARC_INFO_ITEM_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::ArcInfoItem {
                strings: strings.map(str::to_owned),
                raw_longs,
                raw_shorts,
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_gp_data_file_transport_and_properties() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GDS_DATA_CLASS_ID, GP_DATA_FILE_CLASS_ID, GdsData10_1, GpCodedValue10_1,
    };
    use mxd2qgz::objects::property_set::{PROPERTY_SET_CLASS_ID, PropertySetObjectStream10_1};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let strings = ["数据文件", "输出", ""].map(str::to_owned);
    let trailer = strings
        .iter()
        .flat_map(|value| bookmark_string_10_1(value))
        .collect::<Vec<_>>();
    for version in [-1_i16, 0, 1, 2, 3] {
        let data = [0, 0xff, 0x81, 1, 0];
        let mut payload = bookmark_entry_10_1(&GDS_DATA_CLASS_ID, 20);
        payload.extend(version.to_le_bytes());
        payload.extend((data.len() as u32).to_le_bytes());
        payload.extend(data);
        payload.extend(bookmark_string_10_1("表"));
        payload.extend((-12_i32).to_le_bytes());
        payload.extend(0xffff_u16.to_le_bytes());
        let extension = (version == 3).then(|| "扩展".to_owned());
        let extension_bytes = extension
            .as_deref()
            .map(bookmark_string_10_1)
            .unwrap_or_default();
        let properties = (version >= 2).then(|| {
            payload.extend(bookmark_entry_10_1(&PROPERTY_SET_CLASS_ID, 21));
            payload.extend(1_u16.to_le_bytes());
            payload.extend(0_u32.to_le_bytes());
            let following_fields = 20
                + bookmark_string_10_1("拓扑").len()
                + 4
                + bookmark_string_10_1("书签").len()
                + 1;
            RuleSlot10_1 {
                entry: ObjectEntry10_1::NewObject {
                    class_id: PROPERTY_SET_CLASS_ID,
                    key: 21,
                },
                body: Some(Box::new(PropertySetObjectStream10_1 {
                    version: 1,
                    count: 0,
                    entries: Vec::new(),
                    remaining_bytes: extension_bytes.len() + trailer.len() + following_fields,
                })),
            }
        });
        payload.extend(extension_bytes);
        payload.extend(&trailer);

        assert_legacy_topo_coded_value(
            GP_DATA_FILE_CLASS_ID,
            1,
            &payload,
            GpCodedValue10_1::DataFile {
                data: RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: GDS_DATA_CLASS_ID,
                        key: 20,
                    },
                    body: Some(Box::new(GdsData10_1 {
                        version,
                        bytes: data.to_vec(),
                        name: "表".to_owned(),
                        raw_long: -12,
                        raw_short: 0xffff,
                        properties,
                        extra_string: extension,
                    })),
                },
                strings: strings.clone(),
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_workspace_extension_value_guid() {
    use mxd2qgz::maps::map_surround::{GP_WORKSPACE_EXTENSION_CLASS_ID, GpCodedValue10_1};

    let extension_guid = [
        1, 0, 0xff, 0x81, 2, 0, 3, 0, 0xa0, 0x16, 0xef, 0x02, 9, 0, 0x98, 7,
    ];
    for (version, name) in [(0, ""), (1, "工作空间扩展")] {
        let mut payload = bookmark_string_10_1(name);
        payload.extend(extension_guid);
        assert_legacy_topo_coded_value(
            GP_WORKSPACE_EXTENSION_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::WorkspaceExtension {
                name: name.to_owned(),
                extension_guid,
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_gp_field_info_with_versioned_rows() {
    use mxd2qgz::maps::map_surround::{
        GP_FIELD_INFO_CLASS_ID, GpCodedValue10_1, GpFieldInfoRow10_1, GpFieldInfoRowV2Fields10_1,
    };

    let append_bstr = |buffer: &mut Vec<u8>, text: &str| {
        let count = text.encode_utf16().count();
        buffer.extend((count as u32).to_le_bytes());
        if count > 0 {
            buffer.extend(text.encode_utf16().flat_map(u16::to_le_bytes));
            buffer.extend([0, 0]);
        }
    };
    for version in 0_u16..=2 {
        let mut payload = 2_i32.to_le_bytes().to_vec();
        let mut rows = Vec::new();
        for (leading_long, name) in [(2_i32, "字段"), (-3, "ID")] {
            payload.extend(leading_long.to_le_bytes());
            append_bstr(&mut payload, name);
            append_bstr(&mut payload, "");
            payload.extend((-5_i32).to_le_bytes());
            payload.extend(0x8001_u16.to_le_bytes());
            let extra = (version == 2).then(|| {
                append_bstr(&mut payload, "别名");
                payload.extend(6_i32.to_le_bytes());
                append_bstr(&mut payload, "说明");
                payload.extend((-7_i32).to_le_bytes());
                payload.extend(8_i32.to_le_bytes());
                GpFieldInfoRowV2Fields10_1 {
                    first_text: "别名".to_owned(),
                    first_long: 6,
                    second_text: "说明".to_owned(),
                    remaining_longs: [-7, 8],
                }
            });
            rows.push(GpFieldInfoRow10_1 {
                leading_long,
                strings: [name.to_owned(), String::new()],
                trailing_long: -5,
                raw_short: 0x8001,
                extra,
            });
        }
        assert_legacy_topo_coded_value(
            GP_FIELD_INFO_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::FieldInfo { raw_count: 2, rows },
        );
    }
    assert_legacy_topo_coded_value(
        GP_FIELD_INFO_CLASS_ID,
        2,
        &(-1_i32).to_le_bytes(),
        GpCodedValue10_1::FieldInfo {
            raw_count: -1,
            rows: Vec::new(),
        },
    );
}

#[test]
fn feature_bookmark_reads_na_class_field_map_coded_value() {
    use mxd2qgz::maps::map_surround::{
        GpCodedValue10_1, NA_CLASS_FIELD_MAP_CLASS_ID, NaClassFieldMapRow10_1,
    };
    use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};

    let mut payload = 1_i32.to_le_bytes().to_vec();
    for name in [b'A', b'B'] {
        payload.extend(1_u32.to_le_bytes());
        payload.extend([name, 0, 0, 0]);
    }
    payload.extend(3_u16.to_le_bytes());
    payload.extend([0; 14]);
    payload.extend(42_i32.to_le_bytes());
    assert_legacy_topo_coded_value(
        NA_CLASS_FIELD_MAP_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::NaClassFieldMap {
            raw_count: 1,
            rows: vec![NaClassFieldMapRow10_1 {
                strings: ["A".into(), "B".into()],
                value: PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw4(
                    42_i32.to_le_bytes(),
                )),
            }],
        },
    );
    assert_legacy_topo_coded_value(
        NA_CLASS_FIELD_MAP_CLASS_ID,
        0xffff,
        &(-1_i32).to_le_bytes(),
        GpCodedValue10_1::NaClassFieldMap {
            raw_count: -1,
            rows: Vec::new(),
        },
    );
}

#[test]
fn feature_bookmark_reads_gp_na_hierarchy_settings_coded_value() {
    use mxd2qgz::maps::map_surround::{GP_NA_HIERARCHY_SETTINGS_CLASS_ID, GpCodedValue10_1};

    let raw_longs = [-3_i32, 25];
    let mut payload = raw_longs[0].to_le_bytes().to_vec();
    payload.extend(raw_longs[1].to_le_bytes());
    for version in [1, u16::MAX] {
        assert_legacy_topo_coded_value(
            GP_NA_HIERARCHY_SETTINGS_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::NaHierarchySettings { raw_longs },
        );
    }
}

#[test]
fn feature_bookmark_reads_3da_settings_coded_values() {
    use mxd2qgz::maps::map_surround::{
        GP_3DA_DECIMATE_CLASS_ID, GP_3DA_INTERPOLATE_CLASS_ID, GpCodedValue10_1,
    };

    let value_bits = (-0.0_f64).to_bits();
    let mut decimate = (-3_i32).to_le_bytes().to_vec();
    decimate.extend(value_bits.to_le_bytes());
    decimate.extend(25_i32.to_le_bytes());

    let raw_longs = [-1_i32, 2, 3, 4, 5, 6];
    let mut interpolate: Vec<_> = raw_longs.into_iter().flat_map(i32::to_le_bytes).collect();
    interpolate.extend(value_bits.to_le_bytes());
    for version in [0, 1] {
        assert_legacy_topo_coded_value(
            GP_3DA_DECIMATE_CLASS_ID,
            version,
            &decimate,
            GpCodedValue10_1::Decimate3da {
                raw_leading_long: -3,
                value_bits,
                raw_trailing_long: 25,
            },
        );
        assert_legacy_topo_coded_value(
            GP_3DA_INTERPOLATE_CLASS_ID,
            version,
            &interpolate,
            GpCodedValue10_1::Interpolate3da {
                raw_longs,
                value_bits,
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_gp_field_info_ex_coded_value() {
    use mxd2qgz::maps::map_surround::{GP_FIELD_INFO_EX_CLASS_ID, GpCodedValue10_1};

    for version in [0, 1] {
        assert_legacy_topo_coded_value(
            GP_FIELD_INFO_EX_CLASS_ID,
            version,
            &bookmark_string_10_1("字段说明"),
            GpCodedValue10_1::FieldInfoEx("字段说明".into()),
        );
    }
}

#[test]
fn feature_bookmark_reads_gp_address_locator_style_without_configuration() {
    use mxd2qgz::maps::map_surround::{GP_ADDRESS_LOCATOR_STYLE_CLASS_ID, GpCodedValue10_1};

    let mut payload = bookmark_string_10_1("地址定位器");
    payload.extend(bookmark_string_10_1("样式"));
    payload.extend(0_u16.to_le_bytes());
    for version in 0..=4 {
        assert_legacy_topo_coded_value(
            GP_ADDRESS_LOCATOR_STYLE_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::AddressLocatorStyle {
                strings: ["地址定位器".into(), "样式".into()],
                configuration: None,
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_gp_address_locator_style_configuration_without_rows() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        DE_TEXT_FILE_CLASS_ID, DataElement10_1, DeChild10_1, DeTextFileBase10_1,
        GP_ADDRESS_LOCATOR_STYLE_CLASS_ID, GpAddressLocatorStyleConfig10_1, GpCodedValue10_1,
    };
    use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for version in 0..=4 {
        let mut payload = bookmark_string_10_1("地址定位器");
        payload.extend(bookmark_string_10_1("样式"));
        payload.extend(0xffff_u16.to_le_bytes());
        payload.extend([0; 48]);
        payload.extend((-1_i32).to_le_bytes());
        if version == 1 {
            payload.push(1);
        }
        if version >= 2 {
            payload.extend([0; 16]);
        }
        let variant_flag = (version >= 3).then_some(u16::from(version == 4));
        if let Some(flag) = variant_flag {
            payload.extend(flag.to_le_bytes());
        }
        if version == 4 {
            payload.extend(3_u16.to_le_bytes());
            payload.extend([0; 14]);
            payload.extend(42_i32.to_le_bytes());
            payload.extend(bookmark_entry_10_1(&DE_TEXT_FILE_CLASS_ID, 22));
            payload.extend(1_u16.to_le_bytes());
            payload.extend([0; 6]);
            for _ in 0..3 {
                payload.extend(bookmark_string_10_1(""));
            }
            payload.extend([0; 10]);
        }
        assert_legacy_topo_coded_value(
            GP_ADDRESS_LOCATOR_STYLE_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::AddressLocatorStyle {
                strings: ["地址定位器".into(), "样式".into()],
                configuration: Some(Box::new(GpAddressLocatorStyleConfig10_1 {
                    raw_flag: 0xffff,
                    fields: std::array::from_fn(|_| RuleSlot10_1 {
                        entry: ObjectEntry10_1::Null,
                        body: None,
                    }),
                    raw_row_count: -1,
                    rows: Vec::new(),
                    legacy_byte: (version == 1).then_some(1),
                    properties: (version >= 2).then_some(RuleSlot10_1 {
                        entry: ObjectEntry10_1::Null,
                        body: None,
                    }),
                    variant_flag,
                    variant: (version == 4).then_some(PropertyValueObjectStream10_1::Inline(
                        PropertyValue10_1::Raw4(42_i32.to_le_bytes()),
                    )),
                    table: (version == 4).then(|| RuleSlot10_1 {
                        entry: ObjectEntry10_1::NewObject {
                            class_id: DE_TEXT_FILE_CLASS_ID,
                            key: 22,
                        },
                        body: Some(Box::new(DeChild10_1::TextFile {
                            version: 1,
                            base: DeTextFileBase10_1::Element(DataElement10_1 {
                                element_version: 0,
                                gp_value_version: 0,
                                gp_value_short: 0,
                                element_strings: Default::default(),
                                element_shorts: [0; 3],
                                element_legacy_xml: None,
                                raw_child_count: 0,
                                children: Vec::new(),
                            }),
                        })),
                    }),
                })),
            },
        );
    }
}
