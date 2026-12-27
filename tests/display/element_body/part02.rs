//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn shape_symbols_read_known_types_and_reject_wrong_interface() {
    use mxd2qgz::objects::display_symbol::{
        SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID,
    };
    for marker in [true, false] {
        let mut bytes = 3_u16.to_le_bytes().to_vec();
        bytes.extend(ep_prefix(6));
        let slot_offset = bytes.len();
        let class = if marker {
            SIMPLE_MARKER_SYMBOL_CLASS_ID
        } else {
            SIMPLE_LINE_SYMBOL_CLASS_ID
        };
        bytes.extend(entry(&class, 71));
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(null_entry());
        if marker {
            bytes.extend([0_u8; 8 + 12 + 24 + 1 + 8]);
            bytes.extend(null_entry());
        } else {
            bytes.extend([0_u8; 8 + 12]);
        }
        bytes.extend(null_entry());
        bytes.extend(0_i32.to_le_bytes());
        if marker {
            bytes.extend([0_u8; 32]);
        } else {
            bytes.extend(0_u16.to_le_bytes());
        }
        let mut table = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        if marker {
            let body = read_marker_element_body_10_1(&mut reader, 1024, &mut table).unwrap();
            assert!(matches!(
                body.symbol,
                SymbolSlotFull10_1::SimpleMarkerSymbol(_)
            ));
            assert!(body.stop.is_none());
        } else {
            let body = read_line_element_body_10_1(&mut reader, 1024, &mut table).unwrap();
            assert!(matches!(
                body.symbol,
                SymbolSlotFull10_1::SimpleLineSymbol(_)
            ));
            assert!(body.stop.is_none());
        }
        assert_eq!(reader.position(), bytes.len());
        assert!(table.contains(71));
        for end in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..end]);
            let mut table = RefTable10_1::new();
            table.register(4);
            let failed = if marker {
                read_marker_element_body_10_1(&mut reader, 1024, &mut table).is_err()
            } else {
                read_line_element_body_10_1(&mut reader, 1024, &mut table).is_err()
            };
            assert!(failed, "{marker} {end}");
            assert_eq!(reader.position(), 0);
            assert_eq!(table.len(), 1);
            assert!(table.contains(4));
        }
        let mut wrong = bytes[..slot_offset].to_vec();
        wrong.extend(entry(&SIMPLE_FILL_SYMBOL_CLASS_ID, 72));
        let mut table = RefTable10_1::new();
        let mut reader = Reader::new(&wrong);
        let stop = if marker {
            read_marker_element_body_10_1(&mut reader, 1024, &mut table)
                .unwrap()
                .stop
        } else {
            read_line_element_body_10_1(&mut reader, 1024, &mut table)
                .unwrap()
                .stop
        };
        assert!(matches!(
            stop,
            Some(
                mxd2qgz::objects::element_body::ElementBodyStop10_1::NestedObjectNotClosed {
                    key: 72,
                    ..
                }
            )
        ));
        assert_eq!(reader.position(), slot_offset);
        assert!(!table.contains(72));
    }
}

#[test]
fn shape_symbol_nested_unknown_stops_without_registering_inner_key() {
    use mxd2qgz::objects::display_symbol::{
        SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID,
    };
    use mxd2qgz::objects::element_body::ElementBodyStop10_1;
    for marker in [true, false] {
        let mut bytes = 3_u16.to_le_bytes().to_vec();
        bytes.extend(ep_prefix(6));
        bytes.extend(entry(
            if marker {
                &SIMPLE_MARKER_SYMBOL_CLASS_ID
            } else {
                &SIMPLE_LINE_SYMBOL_CLASS_ID
            },
            71,
        ));
        bytes.extend(1_u16.to_le_bytes());
        let inner_offset = bytes.len();
        bytes.extend(entry(&[0x55; 16], 72));
        let mut table = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let stop = if marker {
            read_marker_element_body_10_1(&mut reader, 1024, &mut table)
                .unwrap()
                .stop
        } else {
            read_line_element_body_10_1(&mut reader, 1024, &mut table)
                .unwrap()
                .stop
        };
        assert!(matches!(
            stop,
            Some(ElementBodyStop10_1::SymbolSlotNested { .. })
        ));
        assert_eq!(reader.position(), inner_offset);
        assert!(table.contains(71));
        assert!(!table.contains(72));
    }
}

#[test]
#[ignore = "requires extracted ArcMap 10.1 and 10.8 media streams under temp"]
fn media_shape_candidates_reach_geometry_and_tail() {
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
    use mxd2qgz::objects::element_body::ElementBody10_1;
    use mxd2qgz::objects::envelope::SpatialReferenceEntry10_1;
    use mxd2qgz::objects::spatial_reference_slots::UNKNOWN_COORDINATE_SYSTEM_CLASS_ID;
    use mxd2qgz::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};

    for (path, offset, end) in [
        (
            "temp/arcmap101-media-streams/Africa.mxd.Maps",
            0xb53b,
            0xb6c3,
        ),
        (
            "temp/arcmap108-media-streams/asia.mxd.2319C344_B117_4BE0_8B98_93D6E4E94502.Maps",
            0xae25,
            0xafad,
        ),
    ] {
        let bytes =
            std::fs::read(path).unwrap_or_else(|error| panic!("无法读取介质流 {path}: {error}"));
        // 点候选可从实际对象头独立读取，无需预登记此前的键。
        let mut reader = Reader::new(&bytes);
        reader.read_bytes(offset).unwrap();
        let mut table = RefTable10_1::new();
        assert!(matches!(
            read_object_entry_10_1(&mut reader, &mut table).unwrap(),
            ObjectEntry10_1::NewObject {
                class_id: MARKER_ELEMENT_CLASS_ID,
                ..
            }
        ));
        let body = read_marker_element_body_10_1(&mut reader, 1_000_000, &mut table)
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        assert!(matches!(
            body.symbol,
            SymbolSlotFull10_1::CharacterMarkerSymbol(_)
        ));
        assert!(matches!(body.geometry, PointSlot10_1::Point(_)));
        assert!(body.stop.is_none());
        assert!(body.raw_envelope.is_some());
        assert_eq!(reader.position(), end, "{path}");
    }

    // CentralUSA 虽从 10.8 介质提取，但与 10.1 介质中的同名工程相同。
    for (stem, offset, end, line_key, spatial_key) in [
        (
            "temp/arcmap101-media-streams/Utilities.mxd",
            0x20cf,
            0x21ec,
            254,
            167,
        ),
        (
            "temp/arcmap108-media-streams/centralusa.mxd.756AEF33_7F48_48CE_804C_228E110C42CC",
            0xa0c,
            0xb29,
            744,
            743,
        ),
    ] {
        let read_stream = |name| {
            let path = format!("{stem}.{name}");
            std::fs::read(&path).unwrap_or_else(|error| panic!("无法读取介质流 {path}: {error}"))
        };
        let maps = read_stream("Maps");
        let page = read_stream("PageLayout");
        let mut wrapper = Reader::new(&page);
        wrapper.read_bytes(offset - 8).unwrap();
        assert_eq!(wrapper.read_u32_le().unwrap() as usize, end - offset);
        assert_eq!(wrapper.read_u32_le().unwrap(), 0);
        assert_eq!(
            wrapper.read_bytes(20).unwrap(),
            entry(&LINE_ELEMENT_CLASS_ID, line_key)
        );

        // 宿主读取器沿用 /Maps 的引用表，并在进入候选前按顺序读取页面元素。
        let report = parse_mxd_streams_10_1(&maps, Some(&page))
            .unwrap_or_else(|error| panic!("{stem}: {error}"));
        let layout = report
            .page_layout
            .unwrap_or_else(|| panic!("{stem}: 页面布局未解析：{:?}", report.diagnostics));
        let Some((_, ElementBody10_1::LineElement(body))) = layout
            .other_elements
            .iter()
            .find(|(key, _)| *key == line_key)
        else {
            panic!("{stem}: 未读到线元素键 {line_key}：{:?}", layout.stop);
        };
        assert!(matches!(
            body.symbol,
            SymbolSlotFull10_1::SimpleLineSymbol(_)
        ));
        let GeometrySlot10_1::Polyline(polyline) = &body.geometry else {
            panic!("{stem}: 线元素应包含折线几何");
        };
        assert_eq!(
            polyline.spatial_reference,
            Some(SpatialReferenceEntry10_1::BackReference {
                class_id: UNKNOWN_COORDINATE_SYSTEM_CLASS_ID,
                key: spatial_key,
            }),
            "{stem}"
        );
        assert!(body.stop.is_none());
        assert_eq!(body.tail_short, Some(0));
    }
}

#[test]
fn paragraph_text_version_and_truncated_base_do_not_commit() {
    use mxd2qgz::objects::element_body::read_paragraph_text_element_10_1;
    let mut bytes = vec![0; 2 + 48 + 8 + 4 + 8];
    bytes[0] = 1;
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    refs.register(19);
    let saved = refs.clone();
    assert!(read_paragraph_text_element_10_1(&mut reader, 1024, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, saved);

    bytes[0] = 2;
    let mut reader = Reader::new(&bytes);
    assert_eq!(
        read_paragraph_text_element_10_1(&mut reader, 1024, &mut refs)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, saved);
}

#[test]
fn text_element_reads_background_and_fill_before_mask_back_reference() {
    use mxd2qgz::objects::callout_background::{
        BALLOON_CALLOUT_CLASS_ID, CalloutSlot10_1, LINE_CALLOUT_CLASS_ID,
        MARKER_TEXT_BACKGROUND_CLASS_ID, SIMPLE_LINE_CALLOUT_CLASS_ID,
    };

    let original = sample_shaped_te_body_with_fill_symbol();
    let slot_offset = original
        .windows(48)
        .position(|bytes| bytes[..16] == TEXT_SYMBOL_CLASS_ID && bytes[16..] == [0; 32])
        .unwrap()
        + 16;
    let mask_offset = original
        .windows(20)
        .position(|bytes| bytes == entry(&SIMPLE_FILL_SYMBOL_CLASS_ID, 1593))
        .unwrap();

    let mut backgrounds = Vec::new();
    let mut balloon = 1_u16.to_le_bytes().to_vec();
    balloon.extend([0; 4 + 4 * 8]);
    balloon.extend([0; 16 + 16 + 8]);
    backgrounds.push((BALLOON_CALLOUT_CLASS_ID, balloon));
    let mut line = 1_u16.to_le_bytes().to_vec();
    line.extend([0; 4 * 16 + 8 + 4 + 5 * 8]);
    backgrounds.push((LINE_CALLOUT_CLASS_ID, line));
    let mut simple_line = 1_u16.to_le_bytes().to_vec();
    simple_line.extend([0; 8 + 2 + 3 * 16]);
    backgrounds.push((SIMPLE_LINE_CALLOUT_CLASS_ID, simple_line));
    let mut marker = 1_u16.to_le_bytes().to_vec();
    marker.extend([0; 2 + 16]);
    backgrounds.push((MARKER_TEXT_BACKGROUND_CLASS_ID, marker));

    for (class_id, background) in backgrounds {
        let mut bytes = original[..slot_offset].to_vec();
        bytes.extend(entry(&class_id, 2000));
        bytes.extend(background);
        bytes.extend(entry(&SIMPLE_FILL_SYMBOL_CLASS_ID, 1593));
        bytes.extend(simple_fill_symbol_body());
        bytes.extend(&original[slot_offset + 32..mask_offset]);
        bytes.extend(entry(&SIMPLE_FILL_SYMBOL_CLASS_ID, 1593));
        bytes.extend(&original[mask_offset + 20 + simple_fill_symbol_body().len()..]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let parsed =
            read_element_body_of_class_10_1(&TEXT_ELEMENT_CLASS_ID, &mut reader, 1024, &mut refs)
                .unwrap();
        let mxd2qgz::objects::element_body::ElementBody10_1::TextElement(text) = parsed else {
            panic!("应为 TextElement");
        };
        let symbol = text.symbol.unwrap();
        assert!(text.stop.is_none() && symbol.stop.is_none());
        let background_class = match symbol.background {
            Some(CalloutSlot10_1::Balloon(_)) => BALLOON_CALLOUT_CLASS_ID,
            Some(CalloutSlot10_1::Line(_)) => LINE_CALLOUT_CLASS_ID,
            Some(CalloutSlot10_1::SimpleLine(_)) => SIMPLE_LINE_CALLOUT_CLASS_ID,
            Some(CalloutSlot10_1::MarkerBackground(_)) => MARKER_TEXT_BACKGROUND_CLASS_ID,
            other => panic!("预期文字背景：{other:?}"),
        };
        assert_eq!(background_class, class_id);
        assert!(matches!(
            symbol.fill_symbol,
            SymbolSlotFull10_1::SimpleFillSymbol(_)
        ));
        assert_eq!(
            symbol.symbol2,
            SymbolSlotFull10_1::BackReference {
                class_id: SIMPLE_FILL_SYMBOL_CLASS_ID,
                key: 1593,
            }
        );
        assert_eq!(symbol.name_string, "T35");
        assert_eq!(reader.position(), bytes.len());
        for key in [2000, 1593, 1600] {
            assert!(refs.contains(key));
        }

        let mut reader = Reader::new(&bytes[..bytes.len() - 1]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_element_body_of_class_10_1(&TEXT_ELEMENT_CLASS_ID, &mut reader, 1024, &mut refs,)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut unknown = original;
    unknown.splice(slot_offset..slot_offset + 16, entry(&[0x5a; 16], 2000));
    let mut reader = Reader::new(&unknown);
    let mut refs = RefTable10_1::new();
    let parsed =
        read_element_body_of_class_10_1(&TEXT_ELEMENT_CLASS_ID, &mut reader, 1024, &mut refs)
            .unwrap();
    let mxd2qgz::objects::element_body::ElementBody10_1::TextElement(text) = parsed else {
        panic!("应为 TextElement");
    };
    assert!(
        text.symbol
            .unwrap()
            .stop
            .unwrap()
            .describe()
            .contains("ITextBackground")
    );
    assert_eq!(reader.position(), slot_offset);
    assert!(!refs.contains(2000));
}
