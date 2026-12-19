//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn symbol_mimic_preserves_rule_body_and_reuses_rule_key() {
    use mxd2qgz::objects::display_symbol::{
        REPRESENTATION_RULE_CLASS_ID, RepresentationRuleBody10_1, RepresentationRuleOverride10_1,
        SYMBOL_MIMIC_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SYMBOL_MIMIC_CLASS_ID, 21);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_entry(&mut bytes, &REPRESENTATION_RULE_CLASS_ID, 22);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    let counts_start = bytes.len();
    for value in [-1_i32, 81, 0, 1, -2, 3] {
        bytes.extend(value.to_le_bytes());
    }
    push_string(&mut bytes, "覆盖值");
    for value in [2_i32, -2, 3, 82, 9] {
        bytes.extend(value.to_le_bytes());
    }
    let first_end = bytes.len();
    push_entry(&mut bytes, &SYMBOL_MIMIC_CLASS_ID, 23);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_entry(&mut bytes, &REPRESENTATION_RULE_CLASS_ID, 22);
    bytes.extend(10_i32.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let SymbolSlotFull10_1::SymbolMimic {
        rule_body: Some(body),
        trailing_value: 9,
        ..
    } = read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 2).unwrap()
    else {
        panic!("未读出 RepresentationRule");
    };
    assert_eq!(
        body,
        RepresentationRuleBody10_1 {
            version: 1,
            effect_list_version: 2,
            effect_count: -1,
            effects: Vec::new(),
            leading_value: 81,
            layer_count: 0,
            layers: Vec::new(),
            override_count: 1,
            overrides: vec![RepresentationRuleOverride10_1 {
                ids: [-2, 3],
                value: "覆盖值".into(),
            }],
            order_count: 2,
            order_ids: vec![-2, 3],
            trailing_value: 82,
        }
    );
    assert_eq!(reader.position(), first_end);
    assert!(refs.contains(22));
    assert!(matches!(
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 2).unwrap(),
        SymbolSlotFull10_1::SymbolMimic {
            rule: ObjectEntry10_1::BackReference { key: 22, .. },
            rule_body: None,
            trailing_value: 10,
            ..
        }
    ));
    assert_eq!(reader.remaining(), 0);
    for end in counts_start..first_end {
        let mut reader = Reader::new(&bytes[..end]);
        let mut refs = RefTable10_1::new();
        assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 2).is_err());
        assert_eq!(reader.position(), 0);
        assert!(!refs.contains(22));
    }
    for count_index in [2] {
        let mut unsupported = bytes[..first_end].to_vec();
        let start = counts_start + 4 * count_index;
        unsupported[start..start + 4].copy_from_slice(&1_i32.to_le_bytes());
        let mut reader = Reader::new(&unsupported);
        let mut refs = RefTable10_1::new();
        assert!(matches!(
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 2).unwrap(),
            SymbolSlotFull10_1::Unsupported { key: 21, .. }
        ));
        assert_eq!(reader.position(), 0);
        assert!(!refs.contains(21));
        assert!(!refs.contains(22));
    }
}

#[test]
fn representation_rule_reads_fill_and_line_attribute_lists_and_keys() {
    use mxd2qgz::objects::display_symbol::{
        BASIC_FILL_SYMBOL_CLASS_ID, BASIC_LINE_SYMBOL_CLASS_ID, GRADIENT_PATTERN_CLASS_ID,
        LINE_PATTERN_CLASS_ID, LINE_STROKE_CLASS_ID, REPRESENTATION_RULE_CLASS_ID,
        SOLID_COLOR_PATTERN_CLASS_ID, SYMBOL_MIMIC_CLASS_ID, SymbolSlotFull10_1,
        read_symbol_slot_full_10_1,
    };
    use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for (symbol_class, style_class) in [
        (BASIC_FILL_SYMBOL_CLASS_ID, SOLID_COLOR_PATTERN_CLASS_ID),
        (BASIC_FILL_SYMBOL_CLASS_ID, LINE_PATTERN_CLASS_ID),
        (BASIC_FILL_SYMBOL_CLASS_ID, GRADIENT_PATTERN_CLASS_ID),
        (BASIC_LINE_SYMBOL_CLASS_ID, LINE_STROKE_CLASS_ID),
    ] {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &SYMBOL_MIMIC_CLASS_ID, 11);
        bytes.extend([1, 0, 0, 0, 0, 0]);
        push_entry(&mut bytes, &REPRESENTATION_RULE_CLASS_ID, 12);
        bytes.extend([1, 0, 2, 0]);
        for value in [0_i32, 0, 3] {
            bytes.extend(value.to_le_bytes());
        }

        push_entry(&mut bytes, &symbol_class, 13);
        bytes.extend([1, 0, 2, 0, 0, 0, 0, 0]);
        push_entry(&mut bytes, &style_class, 14);
        bytes.extend(1_u16.to_le_bytes());
        if style_class == GRADIENT_PATTERN_CLASS_ID {
            bytes.extend(2_i32.to_le_bytes());
            for id in [0_i32, 1] {
                bytes.extend(id.to_le_bytes());
                bytes.extend(13_u16.to_le_bytes());
                bytes.extend([0; 14]);
                push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 16);
                if id == 0 {
                    bytes.extend([1, 0, 1, 0, 1, 4, 3, 2, 1, 0, 255]);
                }
            }
        } else {
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(7_i32.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend([0; 14]);
            bytes.extend(19_i32.to_le_bytes());
        }
        bytes.extend(20_i32.to_le_bytes());

        push_entry(&mut bytes, &symbol_class, 15);
        bytes.extend([1, 0, 2, 0, 0, 0, 0, 0]);
        push_entry(&mut bytes, &style_class, 14);
        bytes.extend(21_i32.to_le_bytes());
        push_entry(&mut bytes, &symbol_class, 13);
        for value in [0_i32, 0, 0, 22] {
            bytes.extend(value.to_le_bytes());
        }

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::SymbolMimic {
            rule_body: Some(rule),
            trailing_value: 22,
            ..
        } = read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 4).unwrap()
        else {
            panic!("未读出符号层");
        };
        let attributes = if symbol_class == BASIC_FILL_SYMBOL_CLASS_ID {
            let first = rule.layers[0].fill.as_ref().unwrap();
            let second = rule.layers[1].fill.as_ref().unwrap();
            assert_eq!(first.trailing_value, 20);
            assert_eq!(second.trailing_value, 21);
            assert!(matches!(
                second.pattern,
                ObjectEntry10_1::BackReference { key: 14, .. }
            ));
            &first.pattern_body.as_ref().unwrap().attributes
        } else {
            let first = rule.layers[0].line.as_ref().unwrap();
            let second = rule.layers[1].line.as_ref().unwrap();
            assert_eq!(first.trailing_value, 20);
            assert_eq!(second.trailing_value, 21);
            assert!(matches!(
                second.stroke,
                ObjectEntry10_1::BackReference { key: 14, .. }
            ));
            &first.stroke_body.as_ref().unwrap().attributes
        };
        if style_class == GRADIENT_PATTERN_CLASS_ID {
            assert_eq!(attributes.len(), 2);
            assert!(matches!(
                &attributes[0],
                (0, PropertyValueObjectStream10_1::Color(color)) if color.key == 16
            ));
            assert_eq!(
                attributes[1],
                (
                    1,
                    PropertyValueObjectStream10_1::BackReference {
                        class_id: RGB_COLOR_CLASS_ID,
                        key: 16,
                    }
                )
            );
        } else {
            assert_eq!(
                attributes,
                &vec![(
                    7,
                    PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw4(
                        19_i32.to_le_bytes()
                    ))
                )]
            );
        }
        assert!(matches!(
            rule.layers[2].entry,
            ObjectEntry10_1::BackReference { key: 13, .. }
        ));
        assert_eq!(reader.remaining(), 0);

        for end in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..end]);
            let mut refs = RefTable10_1::new();
            assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 4).is_err());
            assert_eq!(reader.position(), 0);
            assert!(!refs.contains(14));
            assert!(!refs.contains(16));
        }
    }
}

#[test]
fn representation_rule_reads_basic_marker_and_bounded_placement() {
    use mxd2qgz::objects::display_symbol::{
        BASIC_MARKER_SYMBOL_CLASS_ID, MARKER_PLACEMENT_CLASSES_10_1, REPRESENTATION_RULE_CLASS_ID,
        SYMBOL_MIMIC_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for placement_class in MARKER_PLACEMENT_CLASSES_10_1 {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &SYMBOL_MIMIC_CLASS_ID, 11);
        bytes.extend([1, 0, 0, 0, 0, 0]);
        push_entry(&mut bytes, &REPRESENTATION_RULE_CLASS_ID, 12);
        bytes.extend([1, 0, 2, 0]);
        for value in [0_i32, 0, 3] {
            bytes.extend(value.to_le_bytes());
        }
        let mut placement_size_offset = 0;
        for (key, version) in [(13, 1_u16), (14, 2), (15, 2)] {
            push_entry(&mut bytes, &BASIC_MARKER_SYMBOL_CLASS_ID, key);
            bytes.extend(version.to_le_bytes());
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([1, 0, 0, 0, 0, 0]);
            if version == 2 {
                push_string(&mut bytes, "点上");
            }
            if key == 13 {
                bytes.extend([0; 8]);
            } else {
                let size = if key == 14 {
                    placement_size_offset = bytes.len();
                    26_u32
                } else {
                    20
                };
                bytes.extend(size.to_le_bytes());
                bytes.extend(0_u32.to_le_bytes());
                push_entry(&mut bytes, &placement_class, 16);
                if key == 14 {
                    bytes.extend([1, 0, 0, 0, 0, 0]);
                }
            }
            bytes.extend(33_i32.to_le_bytes());
        }
        for value in [0_i32, 0, 0, 44] {
            bytes.extend(value.to_le_bytes());
        }

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::SymbolMimic {
            rule_body: Some(rule),
            trailing_value: 44,
            ..
        } = read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 4).unwrap()
        else {
            panic!("未读出标记符号层");
        };
        let markers: Vec<_> = rule
            .layers
            .iter()
            .map(|entry| entry.marker.as_ref().unwrap())
            .collect();
        assert_eq!(markers[0].placement_name, None);
        assert_eq!(markers[0].placement, ObjectEntry10_1::Null);
        assert_eq!(markers[1].placement_name.as_deref(), Some("点上"));
        assert_eq!(markers[1].placement_body.as_ref().unwrap().version, 1);
        assert!(matches!(
            markers[2].placement,
            ObjectEntry10_1::BackReference { key: 16, .. }
        ));
        assert_eq!(markers[2].trailing_value, 33);
        assert_eq!(reader.remaining(), 0);

        for bad_length in [25_u32, 27] {
            bytes[placement_size_offset..placement_size_offset + 4]
                .copy_from_slice(&bad_length.to_le_bytes());
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 4).is_err());
            assert_eq!(reader.position(), 0);
            assert!(!refs.contains(16));
        }
    }
}

#[test]
fn representation_rule_reads_known_effects_and_shares_keys_with_marker_layers() {
    use mxd2qgz::objects::display_symbol::{
        BASIC_MARKER_SYMBOL_CLASS_ID, GEOMETRIC_EFFECT_CLASSES_10_1, REPRESENTATION_RULE_CLASS_ID,
        SYMBOL_MIMIC_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    for effect_class in GEOMETRIC_EFFECT_CLASSES_10_1 {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &SYMBOL_MIMIC_CLASS_ID, 11);
        bytes.extend([1, 0, 0, 0, 0, 0]);
        push_entry(&mut bytes, &REPRESENTATION_RULE_CLASS_ID, 12);
        bytes.extend([1, 0, 2, 0]);
        bytes.extend(1_i32.to_le_bytes());
        push_string(&mut bytes, "效果");
        let size_offset = bytes.len();
        bytes.extend(26_u32.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        push_entry(&mut bytes, &effect_class, 13);
        bytes.extend([1, 0, 0, 0, 0, 0]);
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        push_entry(&mut bytes, &BASIC_MARKER_SYMBOL_CLASS_ID, 14);
        bytes.extend([1, 0, 1, 0]);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(20_u32.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes());
        push_entry(&mut bytes, &effect_class, 13);
        bytes.extend([1, 0, 0, 0, 0, 0]);
        bytes.extend([0; 8]);
        for value in [25_i32, 0, 0, 0, 44] {
            bytes.extend(value.to_le_bytes());
        }

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::SymbolMimic {
            rule_body: Some(rule),
            trailing_value: 44,
            ..
        } = read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 4).unwrap()
        else {
            panic!("未读出几何效果");
        };
        assert_eq!(rule.effects[0].name.as_deref(), Some("效果"));
        assert_eq!(rule.effects[0].body.as_ref().unwrap().declared_count, 0);
        let marker = rule.layers[0].marker.as_ref().unwrap();
        assert_eq!(marker.effects[0].name, None);
        assert_eq!(
            marker.effects[0].entry,
            ObjectEntry10_1::BackReference {
                class_id: effect_class,
                key: 13
            }
        );
        assert_eq!(marker.trailing_value, 25);
        assert_eq!(reader.remaining(), 0);

        bytes[size_offset..size_offset + 4].copy_from_slice(&27_u32.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 4).is_err());
        assert_eq!(reader.position(), 0);
        assert!(!refs.contains(13));
    }
}

#[test]
fn geometric_effect_slots_read_bounded_rules_and_symbol_layers() {
    use mxd2qgz::objects::display_symbol::{
        BASIC_MARKER_SYMBOL_CLASS_ID, REPRESENTATION_RULE_CLASS_ID, SYMBOL_MIMIC_CLASS_ID,
        SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SYMBOL_MIMIC_CLASS_ID, 11);
    bytes.extend([1, 0, 0, 0, 0, 0]);
    push_entry(&mut bytes, &REPRESENTATION_RULE_CLASS_ID, 12);
    bytes.extend([1, 0, 1, 0]);
    bytes.extend(3_i32.to_le_bytes());
    for (class, key, body) in [
        (REPRESENTATION_RULE_CLASS_ID, 13, &[0; 28][..]),
        (BASIC_MARKER_SYMBOL_CLASS_ID, 14, &[0; 26][..]),
    ] {
        bytes.extend((20_u32 + body.len() as u32).to_le_bytes());
        bytes.extend([0; 4]);
        push_entry(&mut bytes, &class, key);
        bytes.extend(body);
    }
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend([0; 4]);
    push_entry(&mut bytes, &REPRESENTATION_RULE_CLASS_ID, 13);
    for value in [0_i32, 0, 0, 0, 41, 42] {
        bytes.extend(value.to_le_bytes());
    }

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let SymbolSlotFull10_1::SymbolMimic {
        rule_body: Some(rule),
        trailing_value: 42,
        ..
    } = read_symbol_slot_full_10_1(&mut reader, 2048, &mut refs, 3).unwrap()
    else {
        panic!("未读出嵌套几何效果");
    };
    assert!(rule.effects[0].rule.is_some());
    assert!(rule.effects[1].layer.as_ref().unwrap().marker.is_some());
    assert!(matches!(
        rule.effects[2].entry,
        ObjectEntry10_1::BackReference { key: 13, .. }
    ));
    assert_eq!(rule.trailing_value, 41);
    assert_eq!(reader.remaining(), 0);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(matches!(
        read_symbol_slot_full_10_1(&mut reader, 2048, &mut refs, 2).unwrap(),
        SymbolSlotFull10_1::Unsupported { key: 11, .. }
    ));
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn simple_line_3d_symbol_reads_color_and_scalar_fields() {
    use mxd2qgz::objects::display_symbol::{
        SIMPLE_LINE_3D_SYMBOL_CLASS_ID, SimpleLine3dSymbolFields10_1, SymbolSlotFull10_1,
        read_symbol_slot_full_10_1,
    };

    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_LINE_3D_SYMBOL_CLASS_ID, 71);
    bytes.extend(1_u16.to_le_bytes());
    push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 72);
    bytes.extend(rgb_color_body());
    bytes.extend(1.25_f64.to_le_bytes());
    bytes.extend((-2_i32).to_le_bytes());
    bytes.extend(3.5_f64.to_le_bytes());
    bytes.extend(4_i32.to_le_bytes());
    bytes.extend(5_i32.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xd5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let SymbolSlotFull10_1::SimpleLine3dSymbol(body) =
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
    else {
        panic!("预期 SimpleLine3DSymbol");
    };
    assert_eq!((body.key, body.version, body.stop), (71, 1, None));
    assert!(matches!(body.color, ColorSlot10_1::Color { .. }));
    assert_eq!(
        body.fields.unwrap(),
        SimpleLine3dSymbolFields10_1 {
            first_double: 1.25,
            first_integer: -2,
            second_double: 3.5,
            second_integer: 4,
            third_integer: 5,
        }
    );
    assert_eq!(reader.position(), end);
    assert!(refs.contains(71) && refs.contains(72));
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn texture_line_symbol_reads_versioned_tail_and_stops_at_unknown_fill() {
    use mxd2qgz::objects::display_symbol::{
        SymbolSlotFull10_1, TEXTURE_LINE_SYMBOL_CLASS_ID, read_symbol_slot_full_10_1,
    };

    for version in [0xffff_u16, 1, 2] {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &TEXTURE_LINE_SYMBOL_CLASS_ID, 70);
        bytes.extend(version.to_le_bytes());
        bytes.extend(2.5_f64.to_le_bytes());
        let fill_offset = bytes.len();
        push_null(&mut bytes);
        if version == 2 {
            bytes.push(1);
        }
        let end = bytes.len();
        bytes.push(0xd5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::TextureLineSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期 TextureLineSymbol");
        };
        assert_eq!(
            (body.version, body.first_double, body.stop),
            (version, 2.5, None)
        );
        assert_eq!(body.fill, SymbolSlotFull10_1::Null);
        assert_eq!(body.trailing_byte, (version == 2).then_some(1));
        assert_eq!(reader.position(), end);

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }

        bytes.truncate(fill_offset);
        push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 71);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::TextureLineSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期保留 TextureLineSymbol 前缀");
        };
        assert!(body.stop.is_some());
        assert_eq!(reader.position(), fill_offset);
        assert!(!refs.contains(71));
    }
}

#[test]
fn texture_line_reads_fill_with_geometry_material_pixels() {
    use mxd2qgz::objects::display_symbol::{
        GEOMETRY_MATERIAL_CLASS_ID, SymbolSlotFull10_1, TEXTURE_FILL_SYMBOL_CLASS_ID,
        TEXTURE_LINE_SYMBOL_CLASS_ID, read_symbol_slot_full_10_1,
    };

    for version in [1_u16, 2] {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &TEXTURE_LINE_SYMBOL_CLASS_ID, 70);
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(4.0_f64.to_le_bytes());
        push_entry(&mut bytes, &TEXTURE_FILL_SYMBOL_CLASS_ID, 71);
        bytes.extend(version.to_le_bytes());
        push_entry(&mut bytes, &GEOMETRY_MATERIAL_CLASS_ID, 72);
        bytes.extend(version.to_le_bytes());
        for value in [2_i32, 1, 2] {
            bytes.extend(value.to_le_bytes());
        }
        bytes.extend([0; 32]);
        push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 73);
        bytes.extend(rgb_color_body());
        push_null(&mut bytes);
        if version == 2 {
            bytes.extend(4_i32.to_le_bytes());
        }
        bytes.extend([1, 2, 3, 4]);
        push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 73);
        push_null(&mut bytes);
        push_null(&mut bytes);
        bytes.extend([0; 16]);
        if version == 1 {
            bytes.extend(7.5_f64.to_le_bytes());
        }
        bytes.extend([0; 8]);
        bytes.push(1);
        let end = bytes.len();
        bytes.push(0xcc);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::TextureLineSymbol(line) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期 TextureLineSymbol");
        };
        let SymbolSlotFull10_1::TextureFillSymbol(fill) = line.fill else {
            panic!("预期 TextureFillSymbol");
        };
        let material = fill.material.unwrap();
        assert_eq!(material.dimensions, [2, 1, 2]);
        assert_eq!(material.pixels, [1, 2, 3, 4]);
        assert_eq!(fill.legacy_double, (version == 1).then_some(7.5));
        assert!(matches!(
            fill.colors[0],
            ColorSlot10_1::BackReference { key: 73, .. }
        ));
        assert_eq!(line.trailing_byte, Some(1));
        assert_eq!(reader.position(), end);

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn simple_marker_3d_symbol_follows_each_native_version_gate() {
    use mxd2qgz::objects::display_symbol::{
        SIMPLE_MARKER_3D_SYMBOL_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };

    for version in [-1_i16, 0, 1, 2, 3, 4, 5, 6] {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &SIMPLE_MARKER_3D_SYMBOL_CLASS_ID, 61);
        bytes.extend(version.to_le_bytes());
        push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 62);
        bytes.extend(rgb_color_body());
        bytes.extend(1.5_f64.to_le_bytes());
        bytes.extend(17_i32.to_le_bytes());
        if version < 4 {
            push_null(&mut bytes);
        }
        bytes.extend([0; 8 + 8 + 24]);
        if version > 1 {
            bytes.extend(2.5_f64.to_le_bytes());
        }
        bytes.extend(13_u16.to_le_bytes());
        if version > 2 {
            bytes.extend([0; 24]);
        }
        if version > 4 {
            bytes.extend([0; 32]);
            bytes.extend(15_u16.to_le_bytes());
        }
        if version > 5 {
            bytes.extend(16_u16.to_le_bytes());
        }
        let end = bytes.len();
        bytes.push(0xab);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::SimpleMarker3dSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期 SimpleMarker3DSymbol");
        };
        assert_eq!(body.version, version as u16);
        assert_eq!(body.first_double, 1.5);
        assert_eq!(body.first_integer, 17);
        assert_eq!(body.geometry_entry.is_some(), version < 4);
        assert_eq!(body.double_v2, (version > 1).then_some(2.5));
        assert_eq!(body.short, 13);
        assert_eq!(body.vector_v3, (version > 2).then_some([0.0; 3]));
        assert_eq!(body.fields_v5, (version > 4).then_some(([0.0; 4], 15)));
        assert_eq!(body.short_v6, (version > 5).then_some(16));
        assert_eq!(reader.position(), end);
        assert!(refs.contains(61) && refs.contains(62));
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn character_marker_3d_symbol_reads_legacy_and_versioned_fields() {
    use mxd2qgz::objects::display_symbol::{
        CHARACTER_MARKER_3D_SYMBOL_CLASS_ID, StdFontSlot10_1, SymbolSlotFull10_1,
        read_symbol_slot_full_10_1,
    };

    for version in [-1_i16, 0, 1, 2, 3, 4] {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &CHARACTER_MARKER_3D_SYMBOL_CLASS_ID, 51);
        bytes.extend(version.to_le_bytes());
        push_null(&mut bytes);
        bytes.extend([0; 8 + 9 * 8]);
        if version < 3 {
            bytes.extend([0; 16]);
        }
        push_null(&mut bytes);
        bytes.extend([0; 8]);
        bytes.extend(23_u16.to_le_bytes());
        push_null(&mut bytes);
        if version > 1 {
            bytes.push(1);
        }
        if version > 2 {
            bytes.extend([0; 24]);
            bytes.extend(24_u16.to_le_bytes());
        }
        if version > 3 {
            bytes.extend(25_u16.to_le_bytes());
        }
        let end = bytes.len();
        bytes.push(0x55);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::CharacterMarker3dSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期 CharacterMarker3DSymbol");
        };
        assert_eq!(body.version, version as u16);
        assert_eq!(body.legacy_doubles, (version < 3).then_some([0.0; 2]));
        assert_eq!(body.font, StdFontSlot10_1::Null);
        assert_eq!(body.short, 23);
        assert_eq!(body.character_marker, SymbolSlotFull10_1::Null);
        assert_eq!(body.byte_v2, (version > 1).then_some(1));
        assert_eq!(body.fields_v3, (version > 2).then_some(([0.0; 3], 24)));
        assert_eq!(body.short_v4, (version > 3).then_some(25));
        assert_eq!(reader.position(), end);
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn marker_3d_symbol_reads_versioned_tail_after_empty_geometry() {
    use mxd2qgz::objects::display_symbol::{
        MARKER_3D_SYMBOL_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };

    for version in -1_i16..=10 {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &MARKER_3D_SYMBOL_CLASS_ID, 51);
        bytes.extend(version.to_le_bytes());
        push_null(&mut bytes);
        bytes.extend(2.5_f64.to_le_bytes());
        let geometry_start = bytes.len();
        push_null(&mut bytes);
        bytes.extend([0; 4 + 24 + 2 + 8 + 24]);
        if version > 1 {
            bytes.extend([0; 8]);
        }
        bytes.extend(13_u16.to_le_bytes());
        if version >= 3 {
            push_null(&mut bytes);
        }
        if version >= 4 {
            bytes.extend([0; 32]);
            bytes.extend(14_u16.to_le_bytes());
        }
        if matches!(version, 5 | 6) {
            bytes.extend([0; 16]);
            bytes.extend(15_u16.to_le_bytes());
        }
        for (minimum, values) in [(6, &[16_u16][..]), (8, &[18][..]), (9, &[19, 20, 21][..])] {
            if version >= minimum {
                for value in values {
                    bytes.extend(value.to_le_bytes());
                }
            }
        }
        if version == 10 {
            push_string(&mut bytes, "模型来源");
        }
        let end = bytes.len();
        bytes.push(0xa4);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::Marker3dSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期 Marker3DSymbol");
        };
        assert_eq!(body.version, version as u16);
        assert_eq!(body.first_double, 2.5);
        assert_eq!(body.second_short, 13);
        assert_eq!(body.fields_v4, (version >= 4).then_some(([0.0; 4], 14)));
        assert_eq!(
            body.legacy_fields,
            matches!(version, 5 | 6).then_some(([0.0; 2], 15))
        );
        assert_eq!(body.short_v6, (version >= 6).then_some(16));
        assert_eq!(body.short_v8, (version >= 8).then_some(18));
        assert_eq!(body.shorts_v9, (version >= 9).then_some([19, 20, 21]));
        assert_eq!(
            body.string_v10.as_deref(),
            (version == 10).then_some("模型来源")
        );
        assert_eq!(reader.position(), end);
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        if version == 9 {
            use mxd2qgz::objects::geometry::{GeometryBody10_1, MULTIPATCH_CLASS_ID};
            let mut mesh = 0xdd00_0036_u32.to_le_bytes().to_vec();
            mesh.extend([0; 32]); // XY 范围。
            for value in [1_u32, 10, 0, 0] {
                mesh.extend(value.to_le_bytes());
            }
            mesh.extend([0; 10 * 16 + 12 * 8]); // XY、Z 范围及 Z。
            mesh.extend(0_u32.to_le_bytes()); // M 计数。
            mesh.extend(10_u32.to_le_bytes());
            for id in [
                0x00b8_342d_u32,
                0x7465_7374,
                0x2e64_6165,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ] {
                mesh.extend(id.to_le_bytes());
            }
            mesh.extend([0; 12]); // 法线、纹理和材质计数。

            for (record, expected) in [(&[0; 4][..], None), (mesh.as_slice(), Some("test.dae"))] {
                let mut geometry = Vec::new();
                push_entry(&mut geometry, &MULTIPATCH_CLASS_ID, 52);
                geometry.extend(2_u16.to_le_bytes());
                geometry.extend((record.len() as u32).to_le_bytes());
                geometry.extend(record);
                push_null(&mut geometry);
                let mut with_geometry = bytes.clone();
                with_geometry.splice(
                    geometry_start..geometry_start + 16,
                    geometry.iter().copied(),
                );
                let mut reader = Reader::new(&with_geometry);
                let mut refs = RefTable10_1::new();
                let SymbolSlotFull10_1::Marker3dSymbol(body) =
                    read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
                else {
                    panic!("预期读完 MultiPatch 对象");
                };
                assert!(matches!(
                    body.geometry,
                    Some(GeometryBody10_1::MultiPatch(_))
                ));
                assert_eq!(body.string_v9.as_deref(), expected);
                assert!(refs.contains(52));
                assert_eq!(reader.read_bytes(1).unwrap(), &[0xa4]);

                let mut reference = bytes.clone();
                reference[16..20].copy_from_slice(&53_u32.to_le_bytes());
                let mut header = Vec::new();
                push_entry(&mut header, &RGB_COLOR_CLASS_ID, 52);
                reference.splice(geometry_start..geometry_start + 16, header);
                let mut reader = Reader::new(&reference);
                let SymbolSlotFull10_1::Marker3dSymbol(referenced) =
                    read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
                else {
                    panic!("预期读完 MultiPatch 回引");
                };
                assert!(referenced.geometry.is_none());
                assert_eq!(referenced.string_v9.as_deref(), expected);
                assert_eq!(reader.read_bytes(1).unwrap(), &[0xa4]);
            }

            bytes.truncate(geometry_start);
            push_entry(&mut bytes, &[0x45; 16], 52);
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            assert!(matches!(
                read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap(),
                SymbolSlotFull10_1::Unsupported { key: 51, .. }
            ));
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn color_ramp_boundary_tick_index_depends_on_direction_and_invert() {
    use mxd2qgz::objects::display_symbol::ColorRampSymbolTail10_1;

    let mut tail = ColorRampSymbolTail10_1 {
        first_short: 0,
        legacy_short: None,
        integer: 0,
        shorts_v3: None,
        integer_v4: None,
        shorts_v5: None,
    };
    assert_eq!(tail.legend_class_count(), 3);
    assert_eq!(tail.boundary_tick_class_index(), Some(1));
    tail.integer_v4 = Some(9);
    assert_eq!(tail.legend_class_count(), 9);
    assert_eq!(tail.boundary_tick_class_index(), Some(7));
    tail.first_short = 0xffff;
    assert_eq!(tail.boundary_tick_class_index(), Some(0));
    tail.shorts_v5 = Some([0xffff, 0xffff]);
    assert_eq!(tail.boundary_tick_class_index(), Some(7));
    tail.first_short = 0;
    assert_eq!(tail.boundary_tick_class_index(), Some(0));
    tail.shorts_v5 = Some([0, 0xffff]);
    assert_eq!(tail.boundary_tick_class_index(), None);
}
