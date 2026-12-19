//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn feature_bookmark_reads_spatial_analyst_values_with_legacy_name_slots() {
    use mxd2qgz::maps::map_surround::{
        GP_EVALUATION_SCALE_CLASS_ID, GP_SA_MAP_ALGEBRA_EXP_CLASS_ID, GP_SA_RADIUS_CLASS_ID,
        GpCodedValue10_1,
    };

    for version in [1_u16, 2] {
        let legacy_name = (version == 1).then(|| Box::new(BookmarkNameEntry10_1::Null));
        let prefix = if version == 1 {
            vec![0; 16]
        } else {
            Vec::new()
        };
        let raw_longs = [-3_i32, 17];
        let distance_bits = 10.75_f64.to_bits();
        let mut payload = prefix.clone();
        payload.extend(raw_longs.into_iter().flat_map(i32::to_le_bytes));
        payload.extend(distance_bits.to_le_bytes());
        assert_legacy_topo_coded_value(
            GP_SA_RADIUS_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::SaRadius {
                legacy_name: legacy_name.clone(),
                raw_longs,
                distance_bits,
            },
        );

        let raw_longs = [-7_i32, 12, 4];
        let mut payload = prefix.clone();
        payload.extend(raw_longs.into_iter().flat_map(i32::to_le_bytes));
        assert_legacy_topo_coded_value(
            GP_EVALUATION_SCALE_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::EvaluationScale {
                legacy_name: legacy_name.clone(),
                raw_longs,
            },
        );

        let expression = "[高程] / 2";
        let mut payload = prefix;
        payload.extend((expression.encode_utf16().count() as u32).to_le_bytes());
        payload.extend(
            expression
                .encode_utf16()
                .chain([0])
                .flat_map(u16::to_le_bytes),
        );
        assert_legacy_topo_coded_value(
            GP_SA_MAP_ALGEBRA_EXP_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::SaMapAlgebraExpression {
                legacy_name,
                expression: expression.into(),
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_gp_sa_fuzzy_function_arguments() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_LONG_CLASS_ID, GP_SA_FUZZY_FUNCTION_CLASS_ID, GpCodedValue10_1, GpCodedValueBody10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut payload = bookmark_entry_10_1(&GP_LONG_CLASS_ID, 20);
    payload.extend([1, 0, 1, 0, 7, 0]);
    payload.extend((-6_i32).to_le_bytes());
    payload.extend(bookmark_entry_10_1(&GP_LONG_CLASS_ID, 20));
    payload.extend([0; 16]);
    let raw_flags = [0, 0xf0];
    payload.extend(raw_flags);
    assert_legacy_topo_coded_value(
        GP_SA_FUZZY_FUNCTION_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::SaFuzzyFunction {
            arguments: [
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: GP_LONG_CLASS_ID,
                        key: 20,
                    },
                    body: Some(Box::new(GpCodedValueBody10_1 {
                        version: 1,
                        base_version: 1,
                        base_short: 7,
                        value: GpCodedValue10_1::Long(-6),
                    })),
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::BackReference {
                        class_id: GP_LONG_CLASS_ID,
                        key: 20,
                    },
                    body: None,
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::Null,
                    body: None,
                },
            ],
            raw_flags,
        },
    );
}

#[test]
fn feature_bookmark_reads_numeric_and_string_remap_rows() {
    use mxd2qgz::maps::map_surround::{
        GP_SA_NUMBER_REMAP_CLASS_ID, GP_SA_STRING_REMAP_CLASS_ID, GpCodedValue10_1, GpSaRemap10_1,
        GpSaRemapRow10_1,
    };

    let range_bits = [(-0.0_f64).to_bits(), 12.5_f64.to_bits()];
    for version in [1_u16, 2, 3, 4] {
        for (class_id, row) in [
            (
                GP_SA_NUMBER_REMAP_CLASS_ID,
                GpSaRemapRow10_1::Number {
                    range_bits,
                    raw_long: 7,
                    text_bytes: vec![0xb2, 0xe2],
                },
            ),
            (
                GP_SA_STRING_REMAP_CLASS_ID,
                GpSaRemapRow10_1::String {
                    source_bytes: vec![0xd6, 0xb5],
                    raw_long: -4,
                    text_bytes: vec![],
                },
            ),
        ] {
            let legacy_name = (version == 1).then(|| Box::new(BookmarkNameEntry10_1::Null));
            let version_three_fields = (version >= 3).then_some((0xffff_u16, -9_i32));
            let mut payload = Vec::new();
            if legacy_name.is_some() {
                payload.extend([0; 16]);
            }
            payload.extend((-2_i32).to_le_bytes());
            payload.extend(1_i32.to_le_bytes());
            if let Some((short, long)) = version_three_fields {
                payload.extend(short.to_le_bytes());
                payload.extend(long.to_le_bytes());
            }
            let push_bytes = |payload: &mut Vec<u8>, bytes: &[u8]| {
                payload.extend((bytes.len() as u32).to_le_bytes());
                payload.extend(bytes);
            };
            match &row {
                GpSaRemapRow10_1::Number {
                    range_bits,
                    raw_long,
                    text_bytes,
                } => {
                    payload.extend(range_bits.iter().flat_map(|bits| bits.to_le_bytes()));
                    payload.extend(raw_long.to_le_bytes());
                    push_bytes(&mut payload, text_bytes);
                }
                GpSaRemapRow10_1::String {
                    source_bytes,
                    raw_long,
                    text_bytes,
                } => {
                    push_bytes(&mut payload, source_bytes);
                    payload.extend(raw_long.to_le_bytes());
                    push_bytes(&mut payload, text_bytes);
                }
            }
            assert_legacy_topo_coded_value(
                class_id,
                version,
                &payload,
                GpCodedValue10_1::SaRemap(Box::new(GpSaRemap10_1 {
                    legacy_name,
                    raw_long: -2,
                    raw_count: 1,
                    version_three_fields,
                    version_four_fields: None,
                    rows: vec![row],
                })),
            );
        }
    }
}

#[test]
fn feature_bookmark_reads_all_spatial_analyst_neighborhood_branches() {
    use mxd2qgz::maps::map_surround::{
        GP_SA_NEIGHBORHOOD_CLASS_ID, GpCodedValue10_1, GpSaNeighborhood10_1,
        GpSaNeighborhoodParameters10_1 as Parameters,
    };
    use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};

    for (version, shape_kind, storage_kind) in [
        (1_u16, 1_i32, 0_i32),
        (2, 2, 1),
        (2, 3, 0),
        (2, 4, 0),
        (2, 5, 1),
        (2, 5, 0),
        (2, 6, 1),
        (2, 6, 0),
        (2, -7, 1),
    ] {
        let mut payload = Vec::new();
        let legacy_name = (version == 1).then(|| Box::new(BookmarkNameEntry10_1::Null));
        if legacy_name.is_some() {
            payload.extend([0; 16]);
        }
        payload.extend(storage_kind.to_le_bytes());
        payload.extend(shape_kind.to_le_bytes());
        payload.extend((-3_i32).to_le_bytes());
        let parameters = match shape_kind {
            1..=4 => {
                let count = [2, 1, 2, 3][shape_kind as usize - 1];
                let bits = [(-0.0_f64).to_bits(), 12.0_f64.to_bits(), 17.0_f64.to_bits()];
                payload.extend(bits[..count].iter().flat_map(|value| value.to_le_bytes()));
                Parameters::Dimensions(bits[..count].to_vec())
            }
            5 | 6 if storage_kind == 1 => {
                let raw_longs = [-4_i32, 5];
                payload.extend(raw_longs.into_iter().flat_map(i32::to_le_bytes));
                payload.extend(3_u16.to_le_bytes());
                payload.extend([0; 14]);
                payload.extend(11_i32.to_le_bytes());
                Parameters::Embedded {
                    raw_longs,
                    values: Box::new(PropertyValueObjectStream10_1::Inline(
                        PropertyValue10_1::Raw4(11_i32.to_le_bytes()),
                    )),
                }
            }
            5 | 6 => {
                payload.extend(bookmark_string_10_1("邻域.txt"));
                Parameters::Path("邻域.txt".into())
            }
            _ => Parameters::None,
        };
        assert_legacy_topo_coded_value(
            GP_SA_NEIGHBORHOOD_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::SaNeighborhood(Box::new(GpSaNeighborhood10_1 {
                legacy_name,
                storage_kind,
                shape_kind,
                raw_long: -3,
                parameters,
            })),
        );
    }
}

#[test]
fn feature_bookmark_reads_horizontal_and_vertical_distance_factors() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_SA_HORIZONTAL_FACTOR_CLASS_ID, GP_SA_VERTICAL_FACTOR_CLASS_ID, GpCodedValue10_1,
        PATH_DISTANCE_HORIZONTAL_FACTOR_CLASS_ID, PATH_DISTANCE_VERTICAL_FACTOR_CLASS_ID,
        PathDistanceFactor10_1, PathDistanceFactorParameters10_1 as Parameters,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let numbers = [1.5_f64.to_bits(), (-0.0_f64).to_bits(), u64::MAX, 0];
    for (wrapper, nested, counts) in [
        (
            GP_SA_HORIZONTAL_FACTOR_CLASS_ID,
            PATH_DISTANCE_HORIZONTAL_FACTOR_CLASS_ID,
            &[2, 2, 3, 3, 0][..],
        ),
        (
            GP_SA_VERTICAL_FACTOR_CLASS_ID,
            PATH_DISTANCE_VERTICAL_FACTOR_CLASS_ID,
            &[3, 4, 4, 0, 4, 4, 3, 3, 4, 4][..],
        ),
    ] {
        assert_legacy_topo_coded_value(
            wrapper,
            1,
            &[0; 16],
            GpCodedValue10_1::SaDistanceFactor(RuleSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            }),
        );
        for (kind, count) in (1_i32..).zip(counts.iter().copied()).chain([(-7, 0)]) {
            for version in [0_u16, 1] {
                let mut payload = bookmark_entry_10_1(&nested, 20);
                payload.extend(version.to_le_bytes());
                payload.extend(kind.to_le_bytes());
                let parameters = match (count, kind) {
                    (_, -7) => Parameters::None,
                    (0, _) => {
                        let name = "距离因子.txt";
                        payload.extend(bookmark_string_10_1(name));
                        Parameters::Path(name.to_owned())
                    }
                    _ => {
                        let numbers = numbers[..count].to_vec();
                        payload.extend(numbers.iter().flat_map(|bits| bits.to_le_bytes()));
                        Parameters::Numbers(numbers)
                    }
                };
                assert_legacy_topo_coded_value(
                    wrapper,
                    version,
                    &payload,
                    GpCodedValue10_1::SaDistanceFactor(RuleSlot10_1 {
                        entry: ObjectEntry10_1::NewObject {
                            class_id: nested,
                            key: 20,
                        },
                        body: Some(Box::new(PathDistanceFactor10_1 {
                            version,
                            kind,
                            parameters,
                        })),
                    }),
                );
            }
        }
    }
}

#[test]
fn feature_bookmark_reads_all_semivariogram_versions() {
    use mxd2qgz::maps::map_surround::{
        GP_SA_SEMI_VARIOGRAM_CLASS_ID, GpCodedValue10_1, GpSaSemiVariogram10_1,
        GpSaSemiVariogramLag10_1 as Lag,
    };

    let [range_bits, partial_sill_bits, nugget_bits] =
        [15.0_f64.to_bits(), (-0.0_f64).to_bits(), u64::MAX];
    for version in 0_u16..=3 {
        let mut payload = Vec::new();
        let legacy_name = (version == 1).then(|| {
            payload.extend([0; 16]);
            Box::new(BookmarkNameEntry10_1::Null)
        });
        payload.extend((-3_i32).to_le_bytes());
        let lag = if version == 3 {
            let bits = 2.5_f64.to_bits();
            payload.extend(bits.to_le_bytes());
            Lag::Number(bits)
        } else {
            let bytes: &[u8] = match version {
                0 => b"#\0",
                1 => b"12.5\0",
                _ => &[0xe9, 0],
            };
            payload.extend((bytes.len() as u32).to_le_bytes());
            payload.extend(bytes);
            Lag::LegacyText(bytes.to_vec())
        };
        payload.extend(
            [range_bits, partial_sill_bits, nugget_bits]
                .iter()
                .flat_map(|bits| bits.to_le_bytes()),
        );
        assert_legacy_topo_coded_value(
            GP_SA_SEMI_VARIOGRAM_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::SaSemiVariogram(Box::new(GpSaSemiVariogram10_1 {
                legacy_name,
                variogram_type: -3,
                lag,
                range_bits,
                partial_sill_bits,
                nugget_bits,
            })),
        );
    }
}

#[test]
fn feature_bookmark_reads_raster_calculator_expression_and_input_refs() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_LONG_CLASS_ID, GP_RASTER_CALCULATOR_EXPRESSION_CLASS_ID, GpCodedValue10_1,
        GpCodedValueBody10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let expression = "\"高程\" + 2";
    for (version, raw_count) in [(0_u16, -1_i32), (1, 3)] {
        let mut payload = bookmark_string_10_1(expression);
        payload.extend(raw_count.to_le_bytes());
        let mut inputs = Vec::new();
        if raw_count > 0 {
            let input = bookmark_entry_10_1(&GP_LONG_CLASS_ID, 20);
            payload.extend(&input);
            payload.extend([1, 0, 1, 0, 0, 0]);
            payload.extend(2_i32.to_le_bytes());
            payload.extend(&input);
            payload.extend([0; 16]);
            inputs.extend([
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: GP_LONG_CLASS_ID,
                        key: 20,
                    },
                    body: Some(Box::new(GpCodedValueBody10_1 {
                        version: 1,
                        base_version: 1,
                        base_short: 0,
                        value: GpCodedValue10_1::Long(2),
                    })),
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::BackReference {
                        class_id: GP_LONG_CLASS_ID,
                        key: 20,
                    },
                    body: None,
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::Null,
                    body: None,
                },
            ]);
        }
        assert_legacy_topo_coded_value(
            GP_RASTER_CALCULATOR_EXPRESSION_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::RasterCalculatorExpression {
                expression: expression.to_owned(),
                raw_count,
                inputs,
            },
        );
    }
}

#[test]
fn feature_bookmark_reads_extract_values_in_pairs() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_SA_EXTRACT_VALUES_CLASS_ID, GP_STRING_CLASS_ID, GpCodedValue10_1, GpCodedValueBody10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut payload = 2_i32.to_le_bytes().to_vec();
    let string_object = bookmark_entry_10_1(&GP_STRING_CLASS_ID, 20);
    payload.extend(&string_object);
    payload.extend([1, 0, 1, 0, 0, 0]);
    payload.extend(bookmark_string_10_1("栅格"));
    payload.extend([0; 16]);
    payload.extend([0; 16]);
    payload.extend(&string_object);
    let new_object = RuleSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: GP_STRING_CLASS_ID,
            key: 20,
        },
        body: Some(Box::new(GpCodedValueBody10_1 {
            version: 1,
            base_version: 1,
            base_short: 0,
            value: GpCodedValue10_1::String("栅格".to_owned()),
        })),
    };
    let reference = RuleSlot10_1 {
        entry: ObjectEntry10_1::BackReference {
            class_id: GP_STRING_CLASS_ID,
            key: 20,
        },
        body: None,
    };
    let null = RuleSlot10_1 {
        entry: ObjectEntry10_1::Null,
        body: None,
    };
    assert_legacy_topo_coded_value(
        GP_SA_EXTRACT_VALUES_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::SaExtractValues {
            raw_count: 2,
            rows: vec![[new_object, null.clone()], [null, reference]],
        },
    );
    assert_legacy_topo_coded_value(
        GP_SA_EXTRACT_VALUES_CLASS_ID,
        0,
        &(-1_i32).to_le_bytes(),
        GpCodedValue10_1::SaExtractValues {
            raw_count: -1,
            rows: Vec::new(),
        },
    );
}

#[test]
fn feature_bookmark_reads_solar_time_configuration_records() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_SA_TIME_CONFIGURATION_CLASS_ID, GpCodedValue10_1, TIME_CONFIGURATION_CLASS_ID,
        TimeConfiguration10_1, TimeConfigurationParameters10_1 as Parameters,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for version in 0_u16..=1 {
        for (kind, parameters) in [
            (-1_i32, Parameters::None),
            (
                2,
                Parameters::LongAndDoubles {
                    raw_long: 87,
                    double_bits: [10.0_f64.to_bits(), 14.5_f64.to_bits()],
                },
            ),
            (3, Parameters::Longs([2026, 15, 50])),
            (4, Parameters::Long(2026)),
        ] {
            let mut payload = bookmark_entry_10_1(&TIME_CONFIGURATION_CLASS_ID, 20);
            payload.extend(version.to_le_bytes());
            payload.extend(kind.to_le_bytes());
            match &parameters {
                Parameters::None => {}
                Parameters::LongAndDoubles {
                    raw_long,
                    double_bits,
                } => {
                    payload.extend(raw_long.to_le_bytes());
                    payload.extend(double_bits.iter().flat_map(|bits| bits.to_le_bytes()));
                }
                Parameters::Longs(longs) => {
                    payload.extend(longs.iter().flat_map(|long| long.to_le_bytes()));
                }
                Parameters::Long(long) => payload.extend(long.to_le_bytes()),
            }
            assert_legacy_topo_coded_value(
                GP_SA_TIME_CONFIGURATION_CLASS_ID,
                version,
                &payload,
                GpCodedValue10_1::SaTimeConfiguration(RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: TIME_CONFIGURATION_CLASS_ID,
                        key: 20,
                    },
                    body: Some(Box::new(TimeConfiguration10_1 {
                        version,
                        kind,
                        parameters,
                    })),
                }),
            );
        }
    }
}

#[test]
fn feature_bookmark_reads_weighted_sum_in_triples() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_DOUBLE_CLASS_ID, GP_SA_WEIGHTED_SUM_CLASS_ID, GpCodedValue10_1, GpCodedValueBody10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let weight_bits = 0.25_f64.to_bits();
    let mut payload = 2_i32.to_le_bytes().to_vec();
    let double_object = bookmark_entry_10_1(&GP_DOUBLE_CLASS_ID, 20);
    payload.extend([0; 32]);
    payload.extend(&double_object);
    payload.extend([1, 0, 1, 0, 0, 0]);
    payload.extend(weight_bits.to_le_bytes());
    payload.extend([0; 32]);
    payload.extend(&double_object);
    let weight = RuleSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: GP_DOUBLE_CLASS_ID,
            key: 20,
        },
        body: Some(Box::new(GpCodedValueBody10_1 {
            version: 1,
            base_version: 1,
            base_short: 0,
            value: GpCodedValue10_1::DoubleBits(weight_bits),
        })),
    };
    let reference = RuleSlot10_1 {
        entry: ObjectEntry10_1::BackReference {
            class_id: GP_DOUBLE_CLASS_ID,
            key: 20,
        },
        body: None,
    };
    let null = RuleSlot10_1 {
        entry: ObjectEntry10_1::Null,
        body: None,
    };
    assert_legacy_topo_coded_value(
        GP_SA_WEIGHTED_SUM_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::SaWeightedSum {
            raw_count: 2,
            rows: vec![
                [null.clone(), null.clone(), weight],
                [null.clone(), null, reference],
            ],
        },
    );
    assert_legacy_topo_coded_value(
        GP_SA_WEIGHTED_SUM_CLASS_ID,
        0,
        &(-1_i32).to_le_bytes(),
        GpCodedValue10_1::SaWeightedSum {
            raw_count: -1,
            rows: Vec::new(),
        },
    );
}

#[test]
fn feature_bookmark_reads_generic_remap_modes_and_versioned_tail() {
    use mxd2qgz::maps::map_surround::{
        GP_SA_REMAP_CLASS_ID, GpCodedValue10_1, GpSaRemap10_1, GpSaRemapRow10_1,
    };

    for version in 0_u16..=5 {
        for kind in [1_i32, 2] {
            let mut payload = Vec::new();
            let legacy_name = (version == 1).then(|| {
                payload.extend([0; 16]);
                Box::new(BookmarkNameEntry10_1::Null)
            });
            payload.extend(kind.to_le_bytes());
            payload.extend(1_i32.to_le_bytes());
            let version_three_fields = (version >= 3).then(|| {
                payload.extend(0xffff_u16.to_le_bytes());
                payload.extend((-9_i32).to_le_bytes());
                (0xffff, -9)
            });
            let row = if kind == 1 {
                let range_bits = [(-0.0_f64).to_bits(), 2.5_f64.to_bits()];
                payload.extend(range_bits.iter().flat_map(|bits| bits.to_le_bytes()));
                payload.extend(3_i32.to_le_bytes());
                payload.extend(1_u32.to_le_bytes());
                payload.push(0xe9);
                GpSaRemapRow10_1::Number {
                    range_bits,
                    raw_long: 3,
                    text_bytes: vec![0xe9],
                }
            } else {
                payload.extend(1_u32.to_le_bytes());
                payload.push(0xe9);
                payload.extend((-3_i32).to_le_bytes());
                payload.extend(0_u32.to_le_bytes());
                GpSaRemapRow10_1::String {
                    source_bytes: vec![0xe9],
                    raw_long: -3,
                    text_bytes: Vec::new(),
                }
            };
            let version_four_fields = (version >= 4).then(|| {
                payload.extend(7_u16.to_le_bytes());
                payload.extend((-8_i32).to_le_bytes());
                payload.extend(9_i32.to_le_bytes());
                (7, [-8, 9])
            });
            assert_legacy_topo_coded_value(
                GP_SA_REMAP_CLASS_ID,
                version,
                &payload,
                GpCodedValue10_1::SaRemap(Box::new(GpSaRemap10_1 {
                    legacy_name,
                    raw_long: kind,
                    raw_count: 1,
                    version_three_fields,
                    version_four_fields,
                    rows: vec![row],
                })),
            );
        }
    }
}

#[test]
fn feature_bookmark_reads_weighted_overlay_legacy_rows() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID, GpCodedValue10_1, GpSaOverlayRemap10_1,
        GpSaOverlayRow10_1, GpSaOverlayScale10_1, GpSaRemapRow10_1, GpSaWeightedOverlayTable10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let limits_bits = [1.5_f64.to_bits(), 9.0_f64.to_bits()];
    let mut payload = vec![0; 16];
    payload.extend(limits_bits.iter().flat_map(|bits| bits.to_le_bytes()));
    payload.extend(3_i32.to_le_bytes());
    payload.extend(2_i32.to_le_bytes());
    payload.extend([0; 48]);
    payload.extend(1_i32.to_le_bytes());
    payload.extend(2_u32.to_le_bytes());
    payload.extend([0xe9, b'A']);
    payload.extend((-5_i32).to_le_bytes());
    payload.extend(7_u32.to_le_bytes());
    payload.extend(b"ValueTo");
    payload.extend([0; 48]);
    payload.extend((-1_i32).to_le_bytes());
    let null = || RuleSlot10_1 {
        entry: ObjectEntry10_1::Null,
        body: None,
    };
    assert_legacy_topo_coded_value(
        GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::SaWeightedOverlayTable(Box::new(GpSaWeightedOverlayTable10_1 {
            scale: GpSaOverlayScale10_1::Legacy {
                name: Box::new(BookmarkNameEntry10_1::Null),
                limits_bits,
                raw_long: 3,
            },
            raw_count: 2,
            rows: vec![
                GpSaOverlayRow10_1 {
                    values: std::array::from_fn(|_| null()),
                    remap: GpSaOverlayRemap10_1::Legacy {
                        raw_count: 1,
                        rows: vec![GpSaRemapRow10_1::String {
                            source_bytes: vec![0xe9, b'A'],
                            raw_long: -5,
                            text_bytes: b"ValueTo".to_vec(),
                        }],
                    },
                },
                GpSaOverlayRow10_1 {
                    values: std::array::from_fn(|_| null()),
                    remap: GpSaOverlayRemap10_1::Legacy {
                        raw_count: -1,
                        rows: Vec::new(),
                    },
                },
            ],
        })),
    );
}

#[test]
fn feature_bookmark_reads_weighted_overlay_object_rows() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_EVALUATION_SCALE_CLASS_ID, GP_SA_REMAP_CLASS_ID, GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID,
        GpCodedValue10_1, GpCodedValueBody10_1, GpSaOverlayRemap10_1, GpSaOverlayRow10_1,
        GpSaOverlayScale10_1, GpSaRemap10_1, GpSaWeightedOverlayTable10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let scale_values = [1_i32, 9, 2];
    let mut payload = bookmark_entry_10_1(&GP_EVALUATION_SCALE_CLASS_ID, 20);
    payload.extend([2, 0, 1, 0, 0, 0]);
    payload.extend(scale_values.iter().flat_map(|value| value.to_le_bytes()));
    payload.extend(2_i32.to_le_bytes());
    let remap_header = bookmark_entry_10_1(&GP_SA_REMAP_CLASS_ID, 21);
    payload.extend([0; 48]);
    payload.extend(&remap_header);
    payload.extend([2, 0, 1, 0, 0, 0]);
    payload.extend(1_i32.to_le_bytes());
    payload.extend((-1_i32).to_le_bytes());
    payload.extend([0; 48]);
    payload.extend(&remap_header);

    let scale = RuleSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: GP_EVALUATION_SCALE_CLASS_ID,
            key: 20,
        },
        body: Some(Box::new(GpCodedValueBody10_1 {
            version: 2,
            base_version: 1,
            base_short: 0,
            value: GpCodedValue10_1::EvaluationScale {
                legacy_name: None,
                raw_longs: scale_values,
            },
        })),
    };
    let remap = RuleSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: GP_SA_REMAP_CLASS_ID,
            key: 21,
        },
        body: Some(Box::new(GpCodedValueBody10_1 {
            version: 2,
            base_version: 1,
            base_short: 0,
            value: GpCodedValue10_1::SaRemap(Box::new(GpSaRemap10_1 {
                legacy_name: None,
                raw_long: 1,
                raw_count: -1,
                version_three_fields: None,
                version_four_fields: None,
                rows: Vec::new(),
            })),
        })),
    };
    let reference = RuleSlot10_1 {
        entry: ObjectEntry10_1::BackReference {
            class_id: GP_SA_REMAP_CLASS_ID,
            key: 21,
        },
        body: None,
    };
    let null = || RuleSlot10_1 {
        entry: ObjectEntry10_1::Null,
        body: None,
    };
    for version in [0, 2] {
        assert_legacy_topo_coded_value(
            GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID,
            version,
            &payload,
            GpCodedValue10_1::SaWeightedOverlayTable(Box::new(GpSaWeightedOverlayTable10_1 {
                scale: GpSaOverlayScale10_1::Object(scale.clone()),
                raw_count: 2,
                rows: vec![
                    GpSaOverlayRow10_1 {
                        values: std::array::from_fn(|_| null()),
                        remap: GpSaOverlayRemap10_1::Object(remap.clone()),
                    },
                    GpSaOverlayRow10_1 {
                        values: std::array::from_fn(|_| null()),
                        remap: GpSaOverlayRemap10_1::Object(reference.clone()),
                    },
                ],
            })),
        );
    }
}

#[test]
fn feature_bookmark_reads_topo_features_value_table() {
    use mxd2qgz::layers::image_server_rules::RuleSlot10_1;
    use mxd2qgz::maps::map_surround::{
        GP_DATA_TYPE_NAME_CLASS_ID, GP_LONG_CLASS_ID, GP_SA_TOPO_FEATURES_CLASS_ID,
        GpCodedValue10_1, GpCodedValueBody10_1, GpDataTypeName10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let column = bookmark_entry_10_1(&GP_DATA_TYPE_NAME_CLASS_ID, 20);
    let value = bookmark_entry_10_1(&GP_LONG_CLASS_ID, 21);
    let mut payload = 2_i32.to_le_bytes().to_vec();
    payload.extend(&column);
    payload.extend([2, 0, 2, 0]);
    payload.extend([0; 16]);
    payload.extend(&column);
    payload.extend(1_i32.to_le_bytes());
    payload.extend(&value);
    payload.extend([1, 0, 1, 0, 0, 0]);
    payload.extend(42_i32.to_le_bytes());
    payload.extend(&value);

    let column_type = Box::new(GpDataTypeName10_1 {
        version: 2,
        base_version: 2,
        strings: std::array::from_fn(|_| String::new()),
        legacy_string: None,
        base_uid: None,
        legacy_uid: None,
    });
    assert_legacy_topo_coded_value(
        GP_SA_TOPO_FEATURES_CLASS_ID,
        1,
        &payload,
        GpCodedValue10_1::ValueTable {
            raw_column_count: 2,
            column_types: vec![
                BookmarkNameEntry10_1::GpDataTypeName(column_type),
                BookmarkNameEntry10_1::BackReference {
                    class_id: GP_DATA_TYPE_NAME_CLASS_ID,
                    key: 20,
                },
            ],
            raw_row_count: 1,
            cells: vec![
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: GP_LONG_CLASS_ID,
                        key: 21,
                    },
                    body: Some(Box::new(GpCodedValueBody10_1 {
                        version: 1,
                        base_version: 1,
                        base_short: 0,
                        value: GpCodedValue10_1::Long(42),
                    })),
                },
                RuleSlot10_1 {
                    entry: ObjectEntry10_1::BackReference {
                        class_id: GP_LONG_CLASS_ID,
                        key: 21,
                    },
                    body: None,
                },
            ],
        },
    );
}

#[test]
fn feature_bookmark_reads_raster_environment_options() {
    use mxd2qgz::maps::map_surround::{
        GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID, GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID,
        GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID, GpCodedValue10_1, GpRasterEnvironment10_1,
        GpRasterEnvironmentParameters10_1 as Parameters,
    };

    for (class_id, max_version) in [
        (GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID, 2_u16),
        (GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID, 2),
        (GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID, 4),
    ] {
        for version in 0..=max_version {
            let mut payload = Vec::new();
            let legacy_name = (version == 1).then(|| {
                payload.extend([0; 16]);
                Box::new(BookmarkNameEntry10_1::Null)
            });
            let raw_longs = [128_i32, -9];
            let raw_short = 0xffff_u16;
            if class_id == GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID {
                payload.extend(raw_short.to_le_bytes());
            }
            payload.extend(raw_longs.iter().flat_map(|value| value.to_le_bytes()));
            let version_three_longs = (version >= 3).then(|| {
                let longs = [7_i32, -8];
                payload.extend(longs.iter().flat_map(|value| value.to_le_bytes()));
                longs
            });
            let version_four_short = (version >= 4).then(|| {
                payload.extend(0x8001_u16.to_le_bytes());
                0x8001
            });
            let parameters = match class_id {
                GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID => Parameters::Compression(raw_longs),
                GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID => Parameters::TileSize(raw_longs),
                _ => Parameters::Pyramid {
                    raw_short,
                    raw_longs,
                    version_three_longs,
                    version_four_short,
                },
            };
            assert_legacy_topo_coded_value(
                class_id,
                version,
                &payload,
                GpCodedValue10_1::RasterEnvironment(Box::new(GpRasterEnvironment10_1 {
                    legacy_name,
                    parameters,
                })),
            );
        }
    }
}
