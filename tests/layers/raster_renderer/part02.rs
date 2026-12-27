//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn raster_unique_value_reads_both_layouts_and_nested_values() {
    use mxd2qgz::layers::raster_unique_value::{
        RASTER_UNIQUE_VALUE_COLORS_CLASS_ID, RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID,
        RasterUniqueValueColorKey10_1, RasterUniqueValueLayout10_1, UNIQUE_VALUES_CLASS_ID,
    };
    use mxd2qgz::objects::color_ramp::ColorRampSlot10_1;
    use mxd2qgz::objects::geometry::{GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, POINT_CLASS_ID};
    use mxd2qgz::objects::property_set::{
        PROPERTY_SET_CLASS_ID, PropertyValue10_1,
        PropertyValueObjectStream10_1::{self, Inline},
        VariantArrayObjectValues10_1,
    };
    use mxd2qgz::objects::string_array::STR_ARRAY_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;
    use mxd2qgz::stream::variant_array::ClassVariantArray10_1;

    fn string(bytes: &mut Vec<u8>, value: u16) {
        bytes.extend(4_u32.to_le_bytes());
        bytes.extend(value.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }

    for (version, legacy_colors) in [
        (1_i32, None),
        (1, Some(0_i32)),
        (2, Some(1)),
        (3, None),
        (4, None),
        (5, None),
        (i32::MAX, None),
    ] {
        let legacy = version < 3;
        let mut bytes = RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID.to_vec();
        bytes.extend(81_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        for c in if legacy { &b"ab"[..] } else { &b"abc"[..] } {
            string(&mut bytes, u16::from(*c));
        }
        bytes.extend(7_u16.to_le_bytes());
        bytes.extend([0; 16]); // ISymbol。
        string(&mut bytes, b'x'.into());
        if legacy {
            bytes.extend(17_i32.to_le_bytes());
        }
        let legend_count_offset = bytes.len();
        bytes.extend(1_i32.to_le_bytes()); // 一个空 ILegendGroup 槽。
        bytes.extend([0; 16]);
        if legacy {
            bytes.extend([0; 16]); // ILegendItem。
        }
        let class_count_offset = bytes.len();
        bytes.extend(1_i32.to_le_bytes()); // 类别数。
        bytes.extend(0xfe76_1234_u32.to_le_bytes());
        let value_count = bytes.len();
        bytes.extend((if version >= 4 { 6_i32 } else { 2 }).to_le_bytes());
        bytes.extend(3_u16.to_le_bytes());
        bytes.extend([0; 14]);
        bytes.extend(19_i32.to_le_bytes());
        bytes.extend(0x2011_u16.to_le_bytes()); // 字节数组。
        bytes.extend([0; 14]);
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend([0x80, 0xff]);
        if version >= 4 {
            bytes.extend(9_u16.to_le_bytes());
            bytes.extend([0; 30]); // 保留区及空 GUID，无键。
            bytes.extend(13_u16.to_le_bytes());
            bytes.extend([0; 14]);
            bytes.extend(PROPERTY_SET_CLASS_ID);
            bytes.extend(83_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(13_u16.to_le_bytes());
            bytes.extend([0; 14]);
            bytes.extend(STR_ARRAY_CLASS_ID);
            bytes.extend(84_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            string(&mut bytes, '乙' as u16);
            bytes.extend(13_u16.to_le_bytes());
            bytes.extend([0; 14]);
            bytes.extend(GEOMETRY_BAG_CLASS_ID);
            bytes.extend(85_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend([0; 16]); // 缓存几何。
            bytes.extend(POINT_CLASS_ID);
            bytes.extend(86_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(20_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(14.5_f64.to_le_bytes());
            bytes.extend(27.5_f64.to_le_bytes());
            bytes.extend([0; 17]); // 空空间参考和标志字节。
        }
        bytes.extend(9_u16.to_le_bytes());
        let tail_object = bytes.len();
        let mut sample_count_offset = None;
        if legacy {
            if let Some(string_flag) = legacy_colors {
                bytes.extend(RASTER_UNIQUE_VALUE_COLORS_CLASS_ID);
                bytes.extend(82_u32.to_le_bytes());
                bytes.extend(1_i32.to_le_bytes());
                bytes.extend(1_i32.to_le_bytes());
                bytes.extend(string_flag.to_le_bytes());
                if string_flag == 0 {
                    bytes.extend(9.25_f64.to_le_bytes());
                } else {
                    string(&mut bytes, '甲' as u16);
                }
                bytes.extend(2_i32.to_le_bytes());
                bytes.extend(0xaa00_ff11_u32.to_le_bytes());
                bytes.extend(0x0000_1234_u32.to_le_bytes());
            } else {
                bytes.extend([0; 16]);
            }
            bytes.extend(1_i32.to_le_bytes());
            sample_count_offset = Some(bytes.len() - 4);
            bytes.extend(13.25_f64.to_le_bytes());
            bytes.extend(23_i32.to_le_bytes());
        } else {
            bytes.extend(UNIQUE_VALUES_CLASS_ID);
            bytes.extend(82_u32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend((if version >= 4 { 4_i32 } else { 1 }).to_le_bytes());
            bytes.extend(8_u16.to_le_bytes()); // Variant 的标量 BSTR。
            bytes.extend([0; 14]);
            string(&mut bytes, '项' as u16);
            bytes.extend(33_i32.to_le_bytes());
            if version >= 4 {
                bytes.extend(9_u16.to_le_bytes());
                bytes.extend([0; 14]);
                bytes.extend(PROPERTY_SET_CLASS_ID);
                bytes.extend(83_u32.to_le_bytes()); // 回引类别值里的对象。
                bytes.extend(34_i32.to_le_bytes());
                bytes.extend(13_u16.to_le_bytes());
                bytes.extend([0; 14]);
                bytes.extend(STR_ARRAY_CLASS_ID);
                bytes.extend(84_u32.to_le_bytes());
                bytes.extend(35_i32.to_le_bytes());
                bytes.extend(13_u16.to_le_bytes());
                bytes.extend([0; 14]);
                bytes.extend(POINT_CLASS_ID);
                bytes.extend(86_u32.to_le_bytes()); // 回引几何集合内部登记的点。
                bytes.extend(36_i32.to_le_bytes());
                bytes.extend([0; 16]); // v4 自身 IColorRamp。
            }
        }
        bytes.extend(1_i32.to_le_bytes()); // 共用体。
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.push(0x7e);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let parsed = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
            .unwrap()
            .body
            .unwrap();
        assert!(parsed.is_complete());
        let RasterRendererPrefix10_1::UniqueValue(body) = parsed else {
            panic!("应读到栅格唯一值渲染器");
        };
        assert_eq!(body.strings.len(), if legacy { 2 } else { 3 });
        assert_eq!(body.label, "x");
        assert_eq!(body.legend_groups.len(), 1);
        assert_eq!(body.classes[0].raw_key, 0xfe76_1234);
        assert_eq!(
            body.classes[0].key,
            if version == 1 {
                0x1234_fe76
            } else {
                0xfe76_1234
            }
        );
        assert_eq!(
            body.classes[0].values[..2],
            [
                Inline(PropertyValue10_1::Raw4(19_i32.to_le_bytes())),
                Inline(PropertyValue10_1::Array(ClassVariantArray10_1::Fixed {
                    vartype: 17,
                    element_bytes: 1,
                    raw: vec![0x80, 0xff],
                })),
            ]
        );
        if version >= 4 {
            assert_eq!(
                body.classes[0].values[2],
                Inline(PropertyValue10_1::NullObject)
            );
            assert!(matches!(
                &body.classes[0].values[3],
                PropertyValueObjectStream10_1::Object { class_id: PROPERTY_SET_CLASS_ID, key: 83, body }
                    if body.version == 1 && body.entries.is_empty()
            ));
            assert_eq!(
                body.classes[0].values[4],
                PropertyValueObjectStream10_1::ArrayObject {
                    class_id: STR_ARRAY_CLASS_ID,
                    key: 84,
                    version: 1,
                    values: VariantArrayObjectValues10_1::Strings(vec!["乙".into()]),
                }
            );
            let PropertyValueObjectStream10_1::Geometry(geometry) = &body.classes[0].values[5]
            else {
                panic!("应读到 Variant 几何对象");
            };
            assert_eq!(
                (geometry.class_id, geometry.key),
                (GEOMETRY_BAG_CLASS_ID, 85)
            );
            let GeometryBody10_1::GeometryBag(bag) = geometry.body() else {
                panic!("应读到几何集合");
            };
            assert!(matches!(
                bag.members[0].body.as_deref(),
                Some(GeometryBody10_1::Point(point)) if point.record.x == Some(14.5)
                   && point.record.y == Some(27.5)
            ));
        } else {
            assert_eq!(body.classes[0].values.len(), 2);
        }
        // 读取器在标量/对象值之前窥视 VARTYPE，供投影层换算像元值。
        assert_eq!(
            body.classes[0].value_types,
            if version >= 4 {
                vec![3, 0x2011, 9, 13, 13, 13]
            } else {
                vec![3, 0x2011]
            }
        );
        assert_eq!((body.first_short, body.second_short), (7, 9));
        match body.layout {
            RasterUniqueValueLayout10_1::Legacy {
                before_groups,
                colors,
                samples,
                ..
            } => {
                assert!(legacy);
                assert_eq!(before_groups, 17);
                assert_eq!(samples, [(13.25, 23)]);
                if let Some(string_flag) = legacy_colors {
                    assert_eq!(
                        colors.entry,
                        ObjectEntry10_1::NewObject {
                            class_id: RASTER_UNIQUE_VALUE_COLORS_CLASS_ID,
                            key: 82,
                        }
                    );
                    let colors = colors.body.unwrap();
                    assert_eq!((colors.version, colors.string_flag), (1, string_flag));
                    assert_eq!(colors.entries.len(), 1);
                    assert_eq!(
                        colors.entries[0].value,
                        if string_flag == 0 {
                            RasterUniqueValueColorKey10_1::Number(9.25)
                        } else {
                            RasterUniqueValueColorKey10_1::Text("甲".into())
                        }
                    );
                    assert_eq!(colors.entries[0].colors, [0xaa00_ff11, 0x1234]);
                } else {
                    assert_eq!(colors.entry, ObjectEntry10_1::Null);
                    assert!(colors.body.is_none());
                }
            }
            RasterUniqueValueLayout10_1::Modern {
                unique_values,
                ramp,
            } => {
                assert!(!legacy);
                assert_eq!(
                    unique_values.entry,
                    ObjectEntry10_1::NewObject {
                        class_id: UNIQUE_VALUES_CLASS_ID,
                        key: 82,
                    }
                );
                let values = unique_values.body.unwrap().values;
                assert_eq!(
                    values[0],
                    (Inline(PropertyValue10_1::String("项".into())), 33)
                );
                if version >= 4 {
                    assert_eq!(
                        values[1],
                        (
                            PropertyValueObjectStream10_1::BackReference {
                                class_id: PROPERTY_SET_CLASS_ID,
                                key: 83
                            },
                            34,
                        )
                    );
                    assert_eq!(
                        values[2],
                        (
                            PropertyValueObjectStream10_1::BackReference {
                                class_id: STR_ARRAY_CLASS_ID,
                                key: 84,
                            },
                            35,
                        )
                    );
                    assert_eq!(
                        values[3],
                        (
                            PropertyValueObjectStream10_1::BackReference {
                                class_id: POINT_CLASS_ID,
                                key: 86,
                            },
                            36,
                        )
                    );
                }
                assert_eq!(values.len(), if version >= 4 { 4 } else { 1 });
                assert_eq!(ramp, (version >= 4).then_some(ColorRampSlot10_1::Null));
            }
        }
        assert_eq!(reader.read_bytes(1).unwrap(), [0x7e]);
        assert_eq!(reader.position(), end + 1);
        assert_eq!(
            refs.len(),
            if version >= 4 {
                6
            } else if legacy && legacy_colors.is_none() {
                1
            } else {
                2
            }
        );

        if matches!(version, 1 | 3) {
            let mut negative_groups = bytes.clone();
            negative_groups.splice(
                legend_count_offset..legend_count_offset + 20,
                i32::MIN.to_le_bytes(),
            );
            let mut reader = Reader::new(&negative_groups);
            let mut refs = RefTable10_1::new();
            let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
            assert!(matches!(
                slot.body,
                Some(RasterRendererPrefix10_1::UniqueValue(body))
                    if body.legend_groups.is_empty() && !body.classes.is_empty()
            ));
            assert_eq!(reader.read_bytes(1).unwrap(), &[0x7e]);
        }

        if matches!(version, 1 | 3) {
            let mut negative_classes = bytes.clone();
            negative_classes.splice(class_count_offset..tail_object - 2, (-1_i32).to_le_bytes());
            let mut reader = Reader::new(&negative_classes);
            let mut refs = RefTable10_1::new();
            let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
            assert!(matches!(
                slot.body,
                Some(RasterRendererPrefix10_1::UniqueValue(body))
                    if body.classes.is_empty() && body.second_short == 9
            ));
            assert_eq!(reader.read_bytes(1).unwrap(), &[0x7e]);
        }

        if matches!(version, 1 | 3) {
            let mut negative_values = bytes.clone();
            negative_values.splice(value_count..tail_object - 2, i32::MIN.to_le_bytes());
            let mut reader = Reader::new(&negative_values);
            let mut refs = RefTable10_1::new();
            let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
            assert!(matches!(
                slot.body,
                Some(RasterRendererPrefix10_1::UniqueValue(body))
                    if body.classes.len() == 1 && body.classes[0].values.is_empty()
                        && body.classes[0].raw_key == 0xfe76_1234 && body.second_short == 9
            ));
            assert_eq!(reader.read_bytes(1).unwrap(), &[0x7e]);
        }

        if let Some(offset) = sample_count_offset {
            let mut negative_samples = bytes.clone();
            negative_samples.splice(offset..offset + 16, (-1_i32).to_le_bytes());
            let mut reader = Reader::new(&negative_samples);
            let mut refs = RefTable10_1::new();
            let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).unwrap();
            assert!(matches!(
                slot.body,
                Some(RasterRendererPrefix10_1::UniqueValue(body))
                    if matches!(&body.layout, RasterUniqueValueLayout10_1::Legacy { samples, .. }
                        if samples.is_empty())
            ));
            assert_eq!(reader.read_bytes(1).unwrap(), &[0x7e]);
        }

        let assert_rollback = |input: &[u8]| {
            let mut reader = Reader::new(input);
            let mut refs = RefTable10_1::new();
            assert!(read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        };
        for cut in 0..end {
            assert_rollback(&bytes[..cut]);
        }
        let mut broken = bytes.clone();
        broken[tail_object] ^= 1;
        assert_rollback(&broken);
        if legacy_colors.is_some() {
            let count = tail_object + 24;
            let mut broken = bytes.clone();
            broken[count..count + 4].copy_from_slice(&i32::MAX.to_le_bytes());
            assert_rollback(&broken);
        }
        bytes[value_count..value_count + 4].copy_from_slice(&i32::MAX.to_le_bytes());
        assert_rollback(&bytes);
    }
}

#[test]
fn raster_classify_reads_legacy_and_current_versions_with_optional_raster_io() {
    use mxd2qgz::layers::feature_layer_tail::{LEGEND_CLASS_CLASS_ID, NumberFormatSlot10_1};
    use mxd2qgz::layers::raster_classify_renderer::{
        ClassificationIo10_1, ClassificationMethod10_1, RASTER_CLASSIFY_RENDERER_CLASS_ID,
    };
    use mxd2qgz::layers::raster_unique_value::UNIQUE_VALUES_CLASS_ID;
    use mxd2qgz::objects::number_format::CURRENCY_FORMAT_CLASS_ID;
    use mxd2qgz::objects::property_set::{
        PropertyValue10_1, PropertyValueObjectStream10_1::Inline,
    };

    fn text(bytes: &mut Vec<u8>, c: u16) {
        bytes.extend(4_u32.to_le_bytes());
        bytes.extend(c.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }

    for version in [1_i32, 2, 3, 4, 5, 6, i32::MAX] {
        let mut bytes = RASTER_CLASSIFY_RENDERER_CLASS_ID.to_vec();
        bytes.extend(91_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        if version == 1 {
            bytes.extend((-7_i32).to_le_bytes());
        }
        text(&mut bytes, b'a'.into());
        text(&mut bytes, b'b'.into());
        if version == 1 {
            text(&mut bytes, b'x'.into());
        } else if version == 2 {
            bytes.push(0); // 无分类方法 GUID。
        } else {
            bytes.push(1);
            bytes.extend([0x4e; 16]); // 内联 GUID 无 ObjectStream 键。
        }
        text(&mut bytes, b'c'.into());
        let legend_group_count = bytes.len();
        bytes.extend(1_i32.to_le_bytes()); // 一个空 ILegendGroup。
        bytes.extend([0; 16]);
        bytes.extend([0; 16]); // ILegendItem。
        if version == 1 {
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend((-4_i32).to_le_bytes());
            bytes.extend(7_i32.to_le_bytes());
        }
        let break_count = bytes.len();
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(10.0_f64.to_le_bytes());
        bytes.extend(20.5_f64.to_le_bytes());
        let format_offset = bytes.len() + 2;
        if version >= 2 {
            bytes.extend(4_u16.to_le_bytes());
            bytes.extend(CURRENCY_FORMAT_CLASS_ID);
            bytes.extend(92_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(0.125_f64.to_le_bytes());
        }
        let mut legend_offset = None;
        if version >= 3 {
            for value in [2_i32, 15] {
                bytes.extend(3_u16.to_le_bytes());
                bytes.extend([0; 14]);
                bytes.extend(value.to_le_bytes());
            }
            if version == 3 {
                bytes.extend((-1_i16).to_le_bytes());
            } else {
                bytes.extend(0_u16.to_le_bytes());
                legend_offset = Some(bytes.len());
                bytes.extend(LEGEND_CLASS_CLASS_ID);
                bytes.extend(93_u32.to_le_bytes());
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend([0; 16]); // LegendClass 符号。
                text(&mut bytes, b'z'.into());
                text(&mut bytes, b'w'.into());
                bytes.extend([0; 16]); // LegendClass 格式。
            }
        }
        if version >= 4 {
            bytes.extend(UNIQUE_VALUES_CLASS_ID);
            bytes.extend(94_u32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            record(&mut bytes, 0xff00ff, &[]);
            if version >= 5 {
                record(&mut bytes, 1, &47_i32.to_le_bytes());
            }
            record(&mut bytes, 2, &3.5_f64.to_le_bytes());
            bytes.extend([0xff; 8]);
        }
        if version >= 5 {
            bytes.extend(17_u16.to_le_bytes());
        }
        bytes.extend(1_i32.to_le_bytes()); // 共用体。
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.push(0xa7);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut refs).unwrap();
        assert!(slot.body.as_ref().unwrap().is_complete());
        let Some(RasterRendererPrefix10_1::Classify(body)) = slot.body else {
            panic!("应读到栅格分类渲染器");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.strings, ["a", "b", "c"]);
        assert_eq!(body.breaks, [10.0, 20.5]);
        assert_eq!(body.legend_groups.len(), 1);
        assert_eq!(body.legacy_long, (version == 1).then_some(-7));
        assert_eq!(body.legacy_values, (version == 1).then_some(vec![-4, 7]));
        assert_eq!(
            body.classification_method,
            match version {
                1 => ClassificationMethod10_1::LegacyString("x".into()),
                2 => ClassificationMethod10_1::Guid {
                    flag: 0,
                    value: None
                },
                _ => ClassificationMethod10_1::Guid {
                    flag: 1,
                    value: Some([0x4e; 16])
                },
            }
        );
        if version >= 2 {
            let numeric = body.numeric_fields.as_ref().unwrap();
            assert!(
                matches!(&numeric.format, NumberFormatSlot10_1::CurrencyFormat(f) if f.key == 92)
            );
            assert_eq!(
                (numeric.short_a, numeric.short_b, numeric.double),
                (4, 3, 0.125)
            );
        } else {
            assert!(body.numeric_fields.is_none());
        }
        if version >= 3 {
            let bounds = body.value_bounds.as_ref().unwrap();
            assert_eq!(
                bounds.values,
                [
                    Inline(PropertyValue10_1::Raw4(2_i32.to_le_bytes())),
                    Inline(PropertyValue10_1::Raw4(15_i32.to_le_bytes()))
                ]
            );
            if version == 3 {
                assert_eq!(bounds.legend_selector, -1);
                assert!(bounds.legend_class.is_none());
            } else {
                assert_eq!(
                    bounds
                        .legend_class
                        .as_ref()
                        .unwrap()
                        .body
                        .as_ref()
                        .unwrap()
                        .label,
                    "z"
                );
            }
        }
        assert_eq!(
            body.records,
            (version >= 4).then_some(ClassificationIo10_1 {
                tag1: (version >= 5).then_some(47),
                tag2: Some(3.5),
            })
        );
        assert_eq!(body.trailing_short, (version >= 5).then_some(17));
        assert_eq!(body.shared.version, 1);
        assert_eq!(reader.read_bytes(1).unwrap(), [0xa7]);
        assert_eq!(reader.position(), end + 1);
        assert_eq!(
            refs.len(),
            match version {
                1 => 1,
                2 | 3 => 2,
                _ => 4,
            }
        );

        let reject = |input: &[u8]| {
            let mut reader = Reader::new(input);
            let mut refs = RefTable10_1::new();
            assert!(read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        };
        if version == 1 {
            let mut negative_groups = bytes.clone();
            negative_groups.splice(
                legend_group_count..legend_group_count + 20,
                i32::MIN.to_le_bytes(),
            );
            let mut reader = Reader::new(&negative_groups);
            let mut refs = RefTable10_1::new();
            let renderer =
                read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut refs).unwrap();
            assert!(matches!(
                renderer.body,
                Some(RasterRendererPrefix10_1::Classify(body))
                    if body.legend_groups.is_empty() && body.breaks == [10.0, 20.5]
            ));
            assert_eq!(reader.read_bytes(1).unwrap(), &[0xa7]);
        }
        if version == 2 {
            let mut reference = bytes.clone();
            reference[format_offset..format_offset + 16].copy_from_slice(&RGB_COLOR_CLASS_ID);
            reference.drain(format_offset + 20..format_offset + 22);
            for registered in [CURRENCY_FORMAT_CLASS_ID, RGB_COLOR_CLASS_ID] {
                let mut prior = registered.to_vec();
                prior.extend(92_u32.to_le_bytes());
                let mut refs = RefTable10_1::new();
                mxd2qgz::storage::object_refs::read_object_entry_10_1(
                    &mut Reader::new(&prior),
                    &mut refs,
                )
                .unwrap();
                let before = refs.clone();
                let mut reader = Reader::new(&reference);
                let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 1024, &mut refs);
                if registered == CURRENCY_FORMAT_CLASS_ID {
                    let Some(RasterRendererPrefix10_1::Classify(body)) = slot.unwrap().body else {
                        panic!("缺少分级渲染器");
                    };
                    assert!(matches!(
                        body.numeric_fields.unwrap().format,
                        NumberFormatSlot10_1::BackReference {
                            class_id: CURRENCY_FORMAT_CLASS_ID,
                            key: 92
                        }
                    ));
                    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa7]);
                } else {
                    assert_eq!(slot.unwrap_err().kind(), std::io::ErrorKind::InvalidData);
                    assert_eq!(reader.position(), 0);
                    assert_eq!(refs, before);
                }
            }
        }
        if let Some(offset) = legend_offset {
            let mut wrong = bytes.clone();
            wrong[offset + 16..offset + 20].copy_from_slice(&92_u32.to_le_bytes());
            reject(&wrong);
        }
        for cut in 0..end {
            reject(&bytes[..cut]);
        }
        bytes[break_count..break_count + 4].copy_from_slice(&i32::MAX.to_le_bytes());
        reject(&bytes);
    }
}

#[test]
fn raster_stretch_reads_versioned_records_and_raw_tail_before_end() {
    use mxd2qgz::layers::feature_layer_tail::{LEGEND_CLASS_CLASS_ID, LEGEND_GROUP_CLASS_ID};
    use mxd2qgz::layers::raster_renderer::RasterHistogramSlot10_1;
    use mxd2qgz::layers::raster_stretch_renderer::{
        RASTER_STRETCH_RENDERER_CLASS_ID, RasterStretchLayout10_1,
    };
    use mxd2qgz::objects::color_ramp::RANDOM_COLOR_RAMP_CLASS_ID;
    use mxd2qgz::objects::display_color::GRAY_COLOR_CLASS_ID;

    fn text(bytes: &mut Vec<u8>, c: u16) {
        bytes.extend(4_u32.to_le_bytes());
        bytes.extend(c.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }

    fn obj(bytes: &mut Vec<u8>, tag: i32, class_id: [u8; 16]) {
        bytes.extend(tag.to_le_bytes());
        bytes.extend((-1_i32).to_le_bytes());
        bytes.extend(class_id);
    }

    for version in (1_i32..=10).chain([i32::MAX]) {
        let mut bytes = RASTER_STRETCH_RENDERER_CLASS_ID.to_vec();
        bytes.extend(91_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        let mut sample_count = None;
        if version < 3 {
            bytes.extend(2_i32.to_le_bytes());
            text(&mut bytes, b's'.into());
            bytes.extend([0x31; 0x930]);
            bytes.extend(8_i32.to_le_bytes());
            bytes.extend(1.5_f64.to_le_bytes());
            bytes.extend(5_i32.to_le_bytes());
            bytes.extend(17_i32.to_le_bytes());
            bytes.extend(2.5_f64.to_le_bytes());
            bytes.extend([0; 5 * 16]);
            if version == 2 {
                bytes.extend(19_i32.to_le_bytes());
            }
        } else {
            text(&mut bytes, b's'.into());
            record(&mut bytes, 0xff00ff, &[]);
            record(&mut bytes, 1, &2_i32.to_le_bytes());
            record(&mut bytes, 2, &[0x31; 0x930]);
            record(&mut bytes, 3, &8_i32.to_le_bytes());
            record(&mut bytes, 4, &1.5_f64.to_le_bytes());
            record(&mut bytes, 5, &5_i32.to_le_bytes());
            record(&mut bytes, 6, &2.5_f64.to_le_bytes());
            if version >= 9 {
                obj(&mut bytes, 7, RANDOM_COLOR_RAMP_CLASS_ID);
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend(0_u32.to_le_bytes()); // BSTR 码元数。
                bytes.extend([0; 22]); // 随机梯度的三个标量及六个 short。
                obj(&mut bytes, 8, GRAY_COLOR_CLASS_ID);
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend([1, 1, 2, 3, 4, 0x11, 0xee]);
            }
            obj(&mut bytes, 9, LEGEND_GROUP_CLASS_ID);
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            text(&mut bytes, b'g'.into());
            bytes.extend(i32::from(version >= 9).to_le_bytes());
            if version >= 9 {
                bytes.extend(LEGEND_CLASS_CLASS_ID);
                bytes.extend(92_u32.to_le_bytes());
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend([0; 16]); // ISymbol。
                text(&mut bytes, b'c'.into());
                text(&mut bytes, b'd'.into());
                bytes.extend([0; 16]); // ILegendClassFormat。
            }
            record(&mut bytes, 10, &53_i32.to_le_bytes());
            record(&mut bytes, 11, &71_i32.to_le_bytes());
            record(&mut bytes, 12, &72_u16.to_le_bytes());
            let pair: Vec<_> = [7.5_f64, 8.5]
                .into_iter()
                .flat_map(f64::to_le_bytes)
                .collect();
            record(&mut bytes, 13, &pair);
            if version >= 9 {
                obj(
                    &mut bytes,
                    17,
                    [
                        0xc1, 0x27, 0x30, 0xba, 0xca, 0x49, 0x88, 0x47, 0x8b, 0x5a, 0x3a, 0x6b,
                        0x38, 0x7d, 0xe7, 0x8c,
                    ],
                );
                bytes.extend(3_i32.to_le_bytes());
                bytes.extend([0; 6 * 8]);
                bytes.extend(1_i32.to_le_bytes());
                bytes.extend(10.0_f64.to_le_bytes());
                bytes.extend(11.0_f64.to_le_bytes());
            }
            if version >= 5 {
                record(&mut bytes, 18, &81_i32.to_le_bytes());
                record(&mut bytes, 19, &3.5_f64.to_le_bytes());
                record(&mut bytes, 20, &83_i32.to_le_bytes());
                sample_count = Some(bytes.len() + 8);
                record(&mut bytes, 21, &1_i32.to_le_bytes());
                record(&mut bytes, 22, &i32::from(version >= 9).to_le_bytes());
                bytes.extend(9.5_f64.to_le_bytes());
                if version >= 9 {
                    text(&mut bytes, '色' as u16);
                }
            }
            if version >= 6 {
                bytes.extend(&pair);
            }
            if version >= 7 {
                bytes.extend((-1_i32).to_le_bytes());
            }
            if version >= 9 {
                bytes.extend(&pair);
            }
            bytes.extend([0xff; 8]);
        }
        bytes.extend(1_i32.to_le_bytes()); // 共用体。
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.push(0x52);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs)
            .unwrap_or_else(|error| panic!("v{version}: {error}"));
        assert!(slot.body.as_ref().unwrap().is_complete());
        let Some(RasterRendererPrefix10_1::Stretch(body)) = slot.body else {
            panic!("应读到栅格拉伸渲染器");
        };
        assert_eq!(body.version, version);
        assert_eq!(
            (body.band, body.label.as_str(), body.stretch_type),
            (2, "s", 8)
        );
        assert_eq!(body.lookup, [0x31; 0x930]);
        assert_eq!((body.double_a, body.long_a, body.double_b), (1.5, 5, 2.5));
        match body.layout {
            RasterStretchLayout10_1::Legacy {
                extra_long,
                trailing_long,
                ..
            } => {
                assert!(version < 3);
                assert_eq!(extra_long, 17);
                assert_eq!(trailing_long, (version == 2).then_some(19));
            }
            RasterStretchLayout10_1::RasterIo(io) => {
                assert!(version >= 3);
                assert_eq!(io.tag11, Some(71));
                assert_eq!(io.tag12, Some(72));
                assert_eq!(io.tag13, Some([7.5, 8.5]));
                assert_eq!(
                    io.extra.as_ref().map(|extra| &extra.values[..]),
                    (version >= 5)
                        .then(|| if version >= 9 {
                            [(9.5, Some("色".into()))]
                        } else {
                            [(9.5, None)]
                        })
                        .as_ref()
                        .map(|array| &array[..])
                );
                assert_eq!(io.pair_v6, (version >= 6).then_some([7.5, 8.5]));
                assert_eq!(io.long_v7, (version >= 7).then_some(-1));
                assert_eq!(io.pair_v9, (version >= 9).then_some([7.5, 8.5]));
                if version >= 9 {
                    assert_eq!(io.ramp.as_ref().unwrap()[..16], RANDOM_COLOR_RAMP_CLASS_ID);
                    let color = io.color.as_ref().unwrap();
                    assert_eq!(color[..16], GRAY_COLOR_CLASS_ID);
                    assert_eq!(&color[16..], &[1, 0, 1, 0, 1, 1, 2, 3, 4, 0x11, 0xee]);
                    assert!(!refs.contains(0));
                    assert_eq!(io.legend_group[..16], LEGEND_GROUP_CLASS_ID);
                    assert_eq!(io.tag10, Some(53));
                    assert!(
                        matches!(io.histogram, Some(RasterHistogramSlot10_1::Histogram(h)) if h.bins == [10.0])
                    );
                }
            }
        }
        assert_eq!(reader.read_bytes(1).unwrap(), [0x52]);
        assert_eq!(refs.len(), if version >= 9 { 2 } else { 1 });
        assert_eq!(refs.contains(92), version >= 9);

        let reject = |input: &[u8]| {
            let mut reader = Reader::new(input);
            let mut refs = RefTable10_1::new();
            assert!(read_raster_renderer_slot_prefix_10_1(&mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        };
        for cut in 0..end {
            reject(&bytes[..cut]);
        }
        if let Some(count) = sample_count {
            bytes[count..count + 4].copy_from_slice(&i32::MAX.to_le_bytes());
            reject(&bytes);
        }
    }
}

#[test]
#[ignore = "需要本地 10.1 SDK 安装介质提取工程"]
fn sdk_raster_renderers_consume_color_symbols_and_finish_their_bodies() {
    use mxd2qgz::layers::feature_layer_tail::{
        LegendClassEntry10_1, LegendGroupSlot10_1, read_legend_group_body_10_1,
    };
    use mxd2qgz::layers::raster_stretch_renderer::RasterStretchLayout10_1;
    use mxd2qgz::objects::display_symbol::SymbolSlotFull10_1;
    use std::io::Read;

    for (path, start, end, keys, stretch) in [
        (
            "temp/terra-round8-old/sdk-dotnet/BloomfieldTownship.mxd.89833ED7_0681_4032_BE76_9AB6C721CEB2",
            0x4b73,
            0x6d0f,
            &[218, 233, 248][..],
            true,
        ),
        (
            "temp/terra-round8-old/sdk-java/portland.mxd.4896861F_D89C_46BA_ABEC_17591162B2B1",
            0x73b30,
            0x75da0,
            &[953, 956, 959, 962, 965][..],
            false,
        ),
    ] {
        let mut doc = cfb::open(path).unwrap();
        let mut bytes = Vec::new();
        doc.open_stream("/Maps")
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        let mut reader = Reader::new(&bytes);
        reader.read_bytes(start).unwrap();
        let mut refs = RefTable10_1::new();
        let slot =
            read_raster_renderer_slot_prefix_10_1(&mut reader, 1_000_000, &mut refs).unwrap();
        let body = slot.body.unwrap();
        assert!(body.is_complete());
        assert_eq!(reader.position(), end);
        let group = match body {
            RasterRendererPrefix10_1::Stretch(body) if stretch => {
                let RasterStretchLayout10_1::RasterIo(body) = body.layout else {
                    panic!("预期 RasterIO 拉伸渲染器");
                };
                let mut raw = Reader::new(&body.legend_group);
                raw.read_bytes(16).unwrap(); // 标签 9 的图例组有 CLSID，无键。
                let group =
                    read_legend_group_body_10_1(&mut raw, 1_000_000, &mut RefTable10_1::new(), 0)
                        .unwrap();
                assert_eq!(raw.remaining(), 0);
                group
            }
            RasterRendererPrefix10_1::Classify(body) if !stretch => {
                let LegendGroupSlot10_1::LegendGroup(group) =
                    body.legend_groups.into_iter().next().unwrap()
                else {
                    panic!("预期分类渲染器图例组");
                };
                *group
            }
            other => panic!("渲染器类型不符: {other:?}"),
        };
        assert!(group.stop.is_none());
        assert_eq!(group.classes.len(), keys.len());
        for (index, (entry, key)) in group.classes.into_iter().zip(keys).enumerate() {
            let LegendClassEntry10_1::NewObject(class) = entry else {
                panic!("预期新建图例类");
            };
            assert!(class.stop.is_none());
            match class.symbol {
                SymbolSlotFull10_1::ColorRampSymbol(body) if stretch => {
                    assert_eq!((body.key, body.version), (*key, 5));
                    assert_eq!(body.tail.unwrap().integer, index as i32);
                }
                SymbolSlotFull10_1::ColorSymbol(body) if !stretch => {
                    assert_eq!(
                        (body.key, body.version, body.integers),
                        (*key, 1, Some([13, 0, 0]))
                    );
                }
                slot => panic!("图例符号类不符: {slot:?}"),
            }
            assert!(refs.contains(*key));
        }
    }
}
