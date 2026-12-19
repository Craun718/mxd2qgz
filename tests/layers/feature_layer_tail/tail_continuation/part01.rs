//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn successor_tail_consumes_alpc_lelp_and_stops_at_unknown_symbol_slot() {
    // ⑯ 槽为 TextSymbol 之外的实现类（合成类标识）新对象：维持停止回退
    // 语义（键不保留、游标停在该槽位对象头起点）。
    let unknown = [0x66_u8; 16];
    let mut b = successor_prefix();
    push_entry_header(&mut b, &ANNOTATE_PROPS_COLLECTION_CLASS_ID, 59);
    b.extend(2_i16.to_le_bytes()); // ALPC 版本 2
    b.extend(1_i32.to_le_bytes()); // ALPC 计数 1
    push_entry_header(&mut b, &LABEL_ENGINE_PROPS_CLASS_ID, 60);
    let lelp_body_start = b.len();
    b.extend(lelp_body_v7(Some((&unknown, 61))));
    let text_symbol_slot = lelp_body_start + lelp_symbol_slot_offset();

    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(
        result.stop,
        SuccessorStop10_1::AnnotatePropsBody(AnnotatePropsStop10_1::LelpBody(
            LelpStop10_1::SymbolSlotUnsupported {
                class_id: unknown,
                key: 61,
            }
        ))
    );
    assert!(table.contains(59));
    assert!(table.contains(60));
    assert!(!table.contains(61));
    assert_eq!(reader.remaining(), b.len() - text_symbol_slot);
    match &result.annotate_props {
        Some(AnnotatePropsSlot10_1::Collection(body)) => {
            assert_eq!(body.key, 59);
            assert_eq!(body.version, 2);
            assert_eq!(body.count, 1);
            assert_eq!(body.entries.len(), 1);
            assert!(matches!(
                body.entries[0].slot,
                AlpcEntrySlot10_1::LabelEngineProps(_)
            ));
            assert_eq!(body.entries[0].entry_key, None);
        }
        other => panic!("ALPC 槽分类不符：{other:?}"),
    }
}

#[test]
fn successor_tail_parses_text_symbol_body_and_stops_at_font_slot() {
    // 样本形态接线轮推进：ALPC（键 59）→ LELP（键 60）→ ⑯ ITextSymbol
    // 槽 TextSymbol 新对象（键 61，整体解析）→ 体 IFontDisp 槽未知类新
    // 对象（键 62）= 透传停止点（体内键保留、游标停在内层对象头起点）。
    // 证据：display-symbols-round2 第一节（TextSymbol 虚表归属）+ 元素体
    // 轮 TextSymbol 体闭合（element_body::read_text_symbol_body_10_1）。
    let font_class_id = [0x77_u8; 16];
    let (text_symbol_body, font_slot_offset) = text_symbol_body_v4(Some((&font_class_id, 62)));
    let mut b = successor_prefix();
    push_entry_header(&mut b, &ANNOTATE_PROPS_COLLECTION_CLASS_ID, 59);
    b.extend(2_i16.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    push_entry_header(&mut b, &LABEL_ENGINE_PROPS_CLASS_ID, 60);
    b.extend(lelp_body_v7_prefix());
    let text_symbol_header_offset = b.len();
    push_entry_header(&mut b, &TEXT_SYMBOL_CLASS_ID, 61);
    b.extend_from_slice(&text_symbol_body);
    let font_slot = text_symbol_header_offset + 20 + font_slot_offset;

    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut table).unwrap();
    assert_eq!(
        result.stop,
        SuccessorStop10_1::AnnotatePropsBody(AnnotatePropsStop10_1::LelpBody(
            LelpStop10_1::TextSymbolBody {
                key: 61,
                reason: ElementBodyStop10_1::NestedObjectNotClosed {
                    slot: "IFontDisp 字体槽",
                    offset: font_slot,
                    class_id: font_class_id,
                    key: 62,
                },
            }
        ))
    );
    // TextSymbol 键按原生「登记先于持久化」语义保留；字体类键未登记。
    assert!(table.contains(59));
    assert!(table.contains(60));
    assert!(table.contains(61));
    assert!(!table.contains(62));
    assert_eq!(reader.remaining(), b.len() - font_slot);
    // LELP 体的 ⑯ 槽分类携带 TextSymbol 体；ALPC 条目键未读（LELP 体内
    // 停止）。
    match &result.annotate_props {
        Some(AnnotatePropsSlot10_1::Collection(body)) => match &body.entries[0].slot {
            AlpcEntrySlot10_1::LabelEngineProps(lelp) => match &lelp.text_symbol {
                LelpTextSymbolSlot10_1::TextSymbol(ts) => {
                    assert_eq!(ts.version, 4);
                    assert!(ts.stop.is_some());
                }
                other => panic!("TextSymbol 槽分类不符：{other:?}"),
            },
            other => panic!("ALPC 条目分类不符：{other:?}"),
        },
        other => panic!("ALPC 槽分类不符：{other:?}"),
    }
    assert_eq!(body_entry_key_of(&result), None);
}

#[test]
fn successor_display_expression_stops_at_unknown_engine() {
    use mxd2qgz::layers::annotate_props::{
        DISPLAY_EXPRESSION_PROPS_CLASS_ID, ExpressionEngineSlot10_1,
    };

    let bytes = successor_through_short_300();
    let slot_offset = bytes.len() - (16 + 2 + 3 * 6);
    let mut data = bytes[..slot_offset].to_vec();
    push_entry_header(&mut data, &DISPLAY_EXPRESSION_PROPS_CLASS_ID, 124);
    let version_offset = data.len();
    data.extend(1_u16.to_le_bytes());
    data.extend(string_bytes("[NAME]"));
    data.extend((-1_i16).to_le_bytes());
    let engine_offset = data.len();
    // 首 6 字节也能按 short 与空字符串读取，便于捕捉误读后继字段。
    let mut unknown = [0xa5; 16];
    unknown[..8].copy_from_slice(&[0, 0, 2, 0, 0, 0, 0, 0]);
    push_entry_header(&mut data, &unknown, 125);
    data.extend_from_slice(&bytes[slot_offset + 16..]);

    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let layer = read_feature_layer_successor_10_1(&mut reader, 0x1b, 4096, &mut refs).unwrap();
    assert_eq!(
        layer.stop,
        SuccessorStop10_1::ExpressionPropsUnsupported {
            class_id: unknown,
            key: 125,
        },
    );
    assert!(layer.short_300.is_none());
    assert!(matches!(
        layer.expression_props,
        Some(mxd2qgz::layers::feature_layer_tail::ExpressionPropsSlot10_1::Display(body))
            if matches!(body.engine, ExpressionEngineSlot10_1::Unsupported { key: 125, .. })
    ));
    assert_eq!(reader.position(), engine_offset);
    assert!(refs.contains(124) && !refs.contains(125));

    data[version_offset..version_offset + 2].copy_from_slice(&2_u16.to_le_bytes());
    let mut reader = Reader::new(&data);
    let mut refs = table_with_keys(&[7]);
    let before = refs.clone();
    assert!(read_feature_layer_successor_10_1(&mut reader, 0x1b, 4096, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, before);
}

#[test]
fn successor_legacy_time_slots_follow_each_version_gate() {
    use mxd2qgz::layers::annotate_props::{
        ANNOTATION_VBSCRIPT_ENGINE_CLASS_ID, ExpressionEngineSlot10_1,
        HOT_LINK_EXPRESSION_PROPS_CLASS_ID,
    };
    use mxd2qgz::layers::dep_tail::{
        TIME_EXTENT_CLASS_ID, TIME_REFERENCE_CLASS_ID, TimeExtentSlot10_1, TimeReferenceSlot10_1,
    };
    use mxd2qgz::layers::feature_layer_tail::HotLinkSlot10_1;

    let mut prefix = successor_through_short_300();
    let legacy_offset = prefix.len();
    prefix.extend(7_i16.to_le_bytes());
    for value in ["起点", "终点", "", "时间"] {
        prefix.extend(string_bytes(value));
    }
    prefix.extend((-2_i16).to_le_bytes());
    prefix.extend(2.5_f64.to_le_bytes());
    prefix.extend(23_i32.to_le_bytes());

    for (version, which, registered, claimed) in [
        (0x1d, 0, TIME_EXTENT_CLASS_ID, TIME_REFERENCE_CLASS_ID),
        (0x1e, 1, TIME_REFERENCE_CLASS_ID, TIME_EXTENT_CLASS_ID),
    ] {
        let mut bytes = prefix.clone();
        if which == 1 {
            push_null_marker(&mut bytes);
        }
        let offset = bytes.len();
        push_entry_header(&mut bytes, &claimed, 120);

        let mut prior = Vec::new();
        push_entry_header(&mut prior, &registered, 120);
        let mut refs = RefTable10_1::new();
        mxd2qgz::storage::object_refs::read_object_entry_10_1(&mut Reader::new(&prior), &mut refs)
            .unwrap();
        let mut reader = Reader::new(&bytes);
        let layer =
            read_feature_layer_successor_10_1(&mut reader, version, 4096, &mut refs).unwrap();
        assert_eq!(
            layer.stop,
            SuccessorStop10_1::LegacyTimeSlotUnsupported {
                class_id: claimed,
                key: 120,
                which,
            }
        );
        assert_eq!(reader.position(), offset);
        assert!(refs.contains(120));
    }

    let mut bytes = prefix;
    for version in 0x1c..=0x1f {
        match version {
            0x1d => {
                push_entry_header(&mut bytes, &TIME_REFERENCE_CLASS_ID, 120);
                bytes.extend(1_u16.to_le_bytes());
                push_null_marker(&mut bytes);
                bytes.extend([1, 0, 2, 0]);
            }
            0x1e => {
                push_entry_header(&mut bytes, &TIME_EXTENT_CLASS_ID, 121);
                bytes.extend(2_u16.to_le_bytes());
                push_null_marker(&mut bytes);
                push_null_marker(&mut bytes);
                push_entry_header(&mut bytes, &TIME_REFERENCE_CLASS_ID, 120);
                bytes.push(1);
            }
            0x1f => {
                push_entry_header(&mut bytes, &HOT_LINK_EXPRESSION_PROPS_CLASS_ID, 122);
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend(string_bytes("[URL]"));
                bytes.extend((-1_i16).to_le_bytes());
                push_entry_header(&mut bytes, &ANNOTATION_VBSCRIPT_ENGINE_CLASS_ID, 123);
                bytes.extend(2_u16.to_le_bytes());
                bytes.extend((-1_i16).to_le_bytes());
            }
            _ => {}
        }
        let body_end = bytes.len();
        bytes.extend([0xa5; 20]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer =
            read_feature_layer_successor_10_1(&mut reader, version, 4096, &mut refs).unwrap();
        assert_eq!(layer.stop, SuccessorStop10_1::TailCompleted);
        assert_eq!(reader.position(), body_end, "版本 {version:#x}");
        let scalars = layer.legacy_scalars.unwrap();
        assert_eq!(scalars.strings, ["起点", "终点", "", "时间"]);
        assert_eq!(
            (
                scalars.short_62,
                scalars.short_44,
                scalars.double_40,
                scalars.int32_38
            ),
            (7, -2, 2.5, 23)
        );
        assert!(layer.time_data.is_none() && layer.short_2ca.is_none());
        let slots = layer.legacy_time_slots.unwrap();
        assert_eq!(
            matches!(slots.time_reference, Some(TimeReferenceSlot10_1::Body(_))),
            version >= 0x1d
        );
        assert_eq!(
            matches!(slots.time_extent,
            Some(TimeExtentSlot10_1::Body(value)) if matches!(value.reference,
                TimeReferenceSlot10_1::BackReference { key: 120, .. }) && value.tail_byte == Some(1)),
            version >= 0x1e
        );
        assert_eq!(
            matches!(layer.hot_link_expression_props,
            Some(HotLinkSlot10_1::Body(value)) if value.string == "[URL]" &&
                matches!(&value.engine, ExpressionEngineSlot10_1::VbscriptEngine(engine) if engine.key == 123)),
            version == 0x1f
        );
        assert_eq!(refs.contains(123), version == 0x1f);
        bytes.truncate(body_end);
        for end in legacy_offset..body_end {
            let mut reader = Reader::new(&bytes[..end]);
            let mut table = table_with_keys(&[7]);
            assert!(
                read_feature_layer_successor_10_1(&mut reader, version, 4096, &mut table).is_err()
            );
            assert_eq!(reader.position(), 0);
            assert_eq!(table.len(), 1);
        }
    }

    let mut reader = Reader::new(&bytes[..bytes.len() - 4]);
    let mut table = table_with_keys(&[123]);
    let layer = read_feature_layer_successor_10_1(&mut reader, 0x1f, 4096, &mut table).unwrap();
    assert_eq!(layer.stop, SuccessorStop10_1::TailCompleted);
    assert_eq!(reader.remaining(), 0);
    assert!(matches!(
        layer.hot_link_expression_props,
        Some(HotLinkSlot10_1::Body(value))
            if matches!(value.engine, ExpressionEngineSlot10_1::BackReference { key: 123, .. })
    ));

    // 非空热链接对象内的新未知引擎应保留外层键，并在内层对象头处停止。
    let inner_offset = bytes.len() - 24;
    let unsupported = [0xa5; 16];
    bytes[inner_offset..inner_offset + 16].copy_from_slice(&unsupported);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let layer = read_feature_layer_successor_10_1(&mut reader, 0x1f, 4096, &mut table).unwrap();
    assert_eq!(
        layer.stop,
        SuccessorStop10_1::ExpressionPropsUnsupported {
            class_id: unsupported,
            key: 123,
        }
    );
    assert_eq!(reader.position(), inner_offset);
    assert!(table.contains(122));
    assert!(!table.contains(123));
}

#[test]
fn successor_tail_full_path_through_edit_template_extension_to_completion() {
    let mut b = successor_through_short_300();
    // TimeData（版本 2）：short、空槽、尾 short。
    b.extend(2_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    push_null_marker(&mut b);
    b.extend(0_i16.to_le_bytes());
    // TimeTable（版本 1）：String ×4 + 空槽。
    b.extend(1_i16.to_le_bytes());
    for _ in 0..4 {
        b.extend(string_bytes(""));
    }
    push_null_marker(&mut b);
    // TimeDimension（版本 1）：String ×2。
    b.extend(1_i16.to_le_bytes());
    b.extend(string_bytes(""));
    b.extend(string_bytes(""));
    // TimeDisplay（版本 1）：short、double、int32、double、int32。
    b.extend(1_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    push_null_marker(&mut b); // {E720618B} 槽（版本 >0x20）
    b.extend(0_i16.to_le_bytes()); // short +0x2ca（版本 >0x21）

    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut table).unwrap();
    assert_eq!(result.stop, SuccessorStop10_1::TailCompleted);
    assert_eq!(reader.remaining(), 0);
    let left_pair = string_bytes("左表达式");
    let pair_at = b
        .windows(left_pair.len())
        .position(|window| window == left_pair)
        .unwrap();
    let pre_join_at = pair_at - 4;
    for cut in pre_join_at..b.len() {
        let mut truncated = Reader::new(&b[..cut]);
        let mut refs = table_with_keys(&[7]);
        assert!(
            read_feature_layer_successor_10_1(&mut truncated, 34, 4096, &mut refs).is_err(),
            "PreJoin 至后继尾部在偏移 {cut} 截断应失败"
        );
        assert_eq!(truncated.position(), 0, "截断不得推进游标（cut={cut}）");
        assert_eq!(refs.len(), 1, "截断不得提交引用表（cut={cut}）");
        assert!(refs.contains(7));
    }
    assert!(table.contains(59));
    assert!(table.contains(75));
    // 扩展段 ETM 无 ObjectStream 键（第十轮）：仅其 EditTemplate 条目
    // （键 77）登记。
    assert!(!table.contains(76));
    assert!(table.contains(77));
    assert!(matches!(
        &result.feature_id_set,
        Some(FeatureIdSetSlot10_1::FeatureIdSet(body)) if body.count == 0
    ));
    assert!(matches!(
        result.display_filter,
        Some(
            mxd2qgz::layers::feature_layer_tail::DisplayFilterSlot10_1::Reference(
                RefSlot10_1::Null
            )
        )
    ));
    assert_eq!(result.shorts_21c_220_21e, Some([0, 0, 0]));
    assert_eq!(
        result.pre_join.as_ref().map(|block| block.pairs.as_slice()),
        Some(&[("左表达式".to_owned(), "右表达式".to_owned())][..])
    );
    assert_eq!(result.int32_2c0, Some(0));
    assert_eq!(result.extension_count, Some(11));
    assert!(matches!(
        &result.extensions[8],
        LayerExtension10_1::PropertySet(Some(properties)) if properties.count == 0
    ));
    assert!(matches!(
        &result.extensions[9],
        LayerExtension10_1::ServerLayerExtension(Some(server))
            if server.properties.body.as_ref().is_some_and(|body| body.count == 0)
    ));
    assert!(matches!(
        &result.extensions[10],
        LayerExtension10_1::ServerLayerExtension(Some(server))
            if matches!(server.properties.entry,
                mxd2qgz::storage::object_refs::ObjectEntry10_1::BackReference { key: 93, .. })
    ));
    assert!(table.contains(93));
    assert_eq!(
        result.extensions[1],
        LayerExtension10_1::RepresentationLayerExtension(Some(1))
    );
    let LayerExtension10_1::RouteLayerExtension(Some(route)) = &result.extensions[2] else {
        panic!("预期 RouteLayerExtension");
    };
    assert_eq!(route.string, "路线编号");
    assert!(route.anomaly.body.is_none());
    assert!(route.identify.body.is_none());
    let LayerExtension10_1::HatchLayerExtension(Some(hatch)) = &result.extensions[3] else {
        panic!("预期 HatchLayerExtension");
    };
    assert_eq!(hatch.flag, 1);
    assert!(hatch.classes.is_empty());
    let LayerExtension10_1::TrackingFilterLayerExtension(Some(tracking)) = &result.extensions[4]
    else {
        panic!("预期 TrackingFilterLayerExtension");
    };
    assert_eq!(tracking.properties, [None, None]);
    assert_eq!(tracking.strings, [None, None]);
    let LayerExtension10_1::E2LayerExtensionValues(Some(e2)) = &result.extensions[5] else {
        panic!("预期 E2LayerExtensionValues");
    };
    assert_eq!(e2.flag, 1);
    assert!(
        matches!(&result.extensions[6], LayerExtension10_1::FeatureServiceLayerEditExtension(Some(edit)) if edit.text.is_empty())
    );
    assert!(
        matches!(&result.extensions[7], LayerExtension10_1::TimeLayerTrackExtension(Some(track)) if track.windows.is_empty())
    );
    match &result.extensions[0] {
        LayerExtension10_1::EditTemplateManager(etm) => {
            // 扩展段条目无 ObjectStream 键：body.key 恒 0（第十轮）。
            assert_eq!(etm.key, 0);
            assert_eq!(etm.version, 2);
            assert_eq!(etm.count, 1);
            assert_eq!(etm.tail_byte, Some(0));
            match &etm.entries[0] {
                mxd2qgz::layers::annotate_props::EtmEntry10_1::EditTemplate(et) => {
                    assert_eq!(et.key, 77);
                    assert_eq!(et.name, "T1");
                    assert_eq!(et.fields.len(), 1);
                    assert_eq!(et.tail_string.as_deref(), Some("点"));
                }
                other => panic!("EditTemplate 条目分类不符：{other:?}"),
            }
        }
        other => panic!("扩展条目分类不符：{other:?}"),
    }
    // 第十轮接线断言：㉖ SMS 体、㉘ Envelope 体、㉙ UID 体。
    assert!(matches!(
        result.symbol,
        Some(mxd2qgz::layers::feature_layer_tail::SymbolSlotFull10_1::SimpleMarkerSymbol(_))
    ));
    assert_eq!(result.stop, SuccessorStop10_1::TailCompleted);
    match result.cached_dataset_extent() {
        Some(EnvelopeSlot10_1::Envelope(env)) => {
            assert_eq!(env.version, 1);
            assert_eq!(env.coords, [1.0, 2.0, 3.0, 4.0]);
        }
        other => panic!("Envelope 槽 2 分类不符：{other:?}"),
    }
    match &result.uid {
        Some(mxd2qgz::layers::feature_layer_tail::UidSlot10_1::Uid(uid)) => {
            assert_eq!(uid.key, 92);
            assert_eq!(uid.version, 1);
            assert_eq!(uid.flag, 1);
            assert_eq!(uid.guid, LABEL_ENGINE_PROPS_CLASS_ID);
        }
        other => panic!("IUID 槽分类不符：{other:?}"),
    }
    assert!(result.time_data.is_some());
    assert!(result.time_table_definition.is_some());
    assert!(result.time_dimension_definition.is_some());
    assert!(result.time_data_display.is_some());
    assert_eq!(result.short_2ca, Some(0));

    // 对同一完整后继段替换 ㉖ 为回引，两种头部 CLSID 均故意与登记类不同。
    let mut symbol_header = Vec::new();
    push_entry_header(&mut symbol_header, &SIMPLE_MARKER_SYMBOL_CLASS_ID, 90);
    let slot_start = b
        .windows(symbol_header.len())
        .position(|window| window == symbol_header)
        .unwrap();
    let mut text_symbol = Vec::new();
    push_entry_header(&mut text_symbol, &TEXT_SYMBOL_CLASS_ID, 90);
    text_symbol.extend(text_symbol_body_v4(None).0);
    let mut bytes = b.clone();
    let slot_end = slot_start + symbol_header.len() + sms_body_v2().len();
    bytes.splice(slot_start..slot_end, text_symbol);
    let end = bytes.len();
    bytes.extend(0xabcd_u16.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut refs).unwrap();
    assert_eq!(result.stop, SuccessorStop10_1::TailCompleted);
    match result.symbol {
        Some(mxd2qgz::objects::display_symbol::SymbolSlotFull10_1::TextSymbol {
            body,
            key: 90,
        }) => {
            assert_eq!(body.version, 4);
            assert!(body.stop.is_none());
        }
        other => panic!("符号槽分类不符：{other:?}"),
    }
    assert!(refs.contains(90));
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_u16_le().unwrap(), 0xabcd);

    use mxd2qgz::objects::display_symbol::{CO_TEXT_MARKER_SYMBOL_CLASS_ID, SymbolSlotFull10_1};

    let mut marker = Vec::new();
    push_entry_header(&mut marker, &CO_TEXT_MARKER_SYMBOL_CLASS_ID, 90);
    marker.extend(9.0_f64.to_le_bytes());
    marker.extend(5_u32.to_le_bytes());
    marker.extend([b'A', 0, b'B', 0, 0]);
    marker.extend(text_symbol_body_v4(None).0);
    let marker_end = slot_start + marker.len();
    let mut bytes = b.clone();
    bytes.splice(slot_start..slot_end, marker);
    let end = bytes.len();
    bytes.extend(0xabcd_u16.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut refs).unwrap();
    assert_eq!(result.stop, SuccessorStop10_1::TailCompleted);
    assert!(matches!(
        result.symbol,
        Some(SymbolSlotFull10_1::CoTextMarkerSymbol { key: 90, body, text })
            if body.stop.is_none() && text.as_deref() == Some(b"A\0B")
    ));
    assert!(refs.contains(90));
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_u16_le().unwrap(), 0xabcd);

    let mut unordered_version = bytes[slot_start..marker_end].to_vec();
    unordered_version[20..28].copy_from_slice(&f64::NAN.to_le_bytes());
    for invalid in [
        &bytes[slot_start..marker_end - 1],
        unordered_version.as_slice(),
    ] {
        let mut reader = Reader::new(invalid);
        let mut refs = RefTable10_1::new();
        assert!(
            mxd2qgz::objects::display_symbol::read_symbol_slot_full_10_1(
                &mut reader,
                4096,
                &mut refs,
                8
            )
            .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    for class_id in [
        mxd2qgz::objects::display_symbol::TEMPLATE_CLASS_ID,
        mxd2qgz::objects::display_symbol::LINE_DECORATION_CLASS_ID,
    ] {
        let mut data = b[..slot_start + symbol_header.len()].to_vec();
        data[slot_start..slot_start + 16].copy_from_slice(&class_id);
        let mut reader = Reader::new(&data);
        let mut refs = RefTable10_1::new();
        let result = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut refs).unwrap();
        assert_eq!(
            result.stop,
            SuccessorStop10_1::SymbolSlotUnsupported { class_id, key: 90 }
        );
        assert_eq!(reader.position(), slot_start);
        assert!(!refs.contains(90));
    }
    for (registered, header) in [
        (SIMPLE_MARKER_SYMBOL_CLASS_ID, RGB_COLOR_CLASS_ID),
        (RGB_COLOR_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID),
    ] {
        let mut data = b.clone();
        data.drain(
            slot_start + symbol_header.len()
                ..slot_start + symbol_header.len() + sms_body_v2().len(),
        );
        data[slot_start..slot_start + 16].copy_from_slice(&header);
        let mut definition = Vec::new();
        push_entry_header(&mut definition, &registered, 90);
        let mut refs = RefTable10_1::new();
        mxd2qgz::storage::object_refs::read_object_entry_10_1(
            &mut Reader::new(&definition),
            &mut refs,
        )
        .unwrap();
        let mut reader = Reader::new(&data);
        let result = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut refs).unwrap();
        assert!(refs.contains(90));
        if registered == SIMPLE_MARKER_SYMBOL_CLASS_ID {
            assert_eq!(result.stop, SuccessorStop10_1::TailCompleted);
            assert_eq!(
                result.symbol,
                Some(
                    mxd2qgz::layers::feature_layer_tail::SymbolSlotFull10_1::BackReference {
                        class_id: registered,
                        key: 90,
                    }
                )
            );
            assert_eq!(reader.remaining(), 0);
        } else {
            assert_eq!(
                result.stop,
                SuccessorStop10_1::SymbolSlotUnsupported {
                    class_id: registered,
                    key: 90,
                }
            );
            assert_eq!(reader.position(), slot_start);
            assert!(!refs.contains(91));
        }
    }
}

#[test]
fn alpc_body_version_gate_and_entry_stop_rollback() {
    // 版本 3 → 拒绝（有符号比较 >2）。
    let mut b = Vec::new();
    b.extend(3_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let err =
        read_annotate_props_collection_body_10_1(&mut reader, 64, &mut table, 59).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.remaining(), b.len());

    // 条目非 LELP 新对象 → 成功停止 + 回退 + 键不保留。
    let mut b = Vec::new();
    b.extend(2_i16.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    push_entry_header(&mut b, &RGB_COLOR_CLASS_ID, 90);
    b.extend(rgb_color_body(0));
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body = read_annotate_props_collection_body_10_1(&mut reader, 256, &mut table, 59).unwrap();
    assert_eq!(
        body.stop,
        Some(AnnotatePropsStop10_1::EntryUnsupported {
            class_id: RGB_COLOR_CLASS_ID,
            key: 90,
            index: 0,
        })
    );
    assert!(!table.contains(90));
    assert_eq!(reader.remaining(), b.len() - 6); // 游标停在条目头起点
}

#[test]
fn lelp_body_version_gate_and_truncation_sweep() {
    // 版本 8 → 拒绝。
    let mut b = Vec::new();
    b.extend(8_i16.to_le_bytes());
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    assert!(read_label_engine_props_body_10_1(&mut reader, 64, &mut table, 60).is_err());
    assert_eq!(reader.remaining(), b.len());

    // 完整体（版本 7，槽全空）逐字节截断扫描：任何截断都失败且不推进。
    let full = lelp_body_v7(None);
    for cut in 0..full.len() {
        let mut reader = Reader::new(&full[..cut]);
        let mut table = RefTable10_1::new();
        assert!(
            read_label_engine_props_body_10_1(&mut reader, 64, &mut table, 60).is_err(),
            "截断到 {cut} 字节应失败"
        );
        assert_eq!(reader.remaining(), cut, "截断扫描 {cut}：游标不得推进");
    }
    // 完整体成功。
    let mut reader = Reader::new(&full);
    let mut table = RefTable10_1::new();
    let body = read_label_engine_props_body_10_1(&mut reader, 64, &mut table, 60).unwrap();
    assert_eq!(body.stop, None);
    assert_eq!(body.version, 7);
    assert_eq!(body.expression, "[JZDH]");
    assert_eq!(body.name, "默认");
    assert_eq!(body.annotation_class_id, Some(0));
    assert!(body.short_ver1.is_none()); // 版本 7 不读 ④
    assert!(body.short_ver6.is_none()); // 版本 ≠6
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn lelp_legacy_short_and_annotation_class_id_have_separate_version_gates() {
    let mut v4 = lelp_body_v7(None);
    v4[..2].copy_from_slice(&4_u16.to_le_bytes());
    v4.truncate(v4.len() - 4);
    let mut v6 = lelp_body_v7(None);
    v6[..2].copy_from_slice(&6_u16.to_le_bytes());
    let id_offset = v6.len() - 4;
    v6[id_offset..].copy_from_slice(&31_i32.to_le_bytes());
    v6.extend(123_i16.to_le_bytes());
    for (mut bytes, id, legacy_short) in [(v4, None, None), (v6, Some(31), Some(123))] {
        bytes.push(0x9a);
        let mut reader = Reader::new(&bytes);
        let body = read_label_engine_props_body_10_1(&mut reader, 64, &mut RefTable10_1::new(), 60)
            .unwrap();
        assert_eq!(body.annotation_class_id, id);
        assert_eq!(body.short_ver6, legacy_short);
        assert_eq!(reader.read_bytes(1).unwrap(), [0x9a]);
    }
}

#[test]
fn feature_id_set_body_contract() {
    // 正常：版本 1、计数 2、两个 ID。
    let mut b = Vec::new();
    b.extend(1_i16.to_le_bytes());
    b.extend(2_i32.to_le_bytes());
    b.extend(10_i32.to_le_bytes());
    b.extend((-3_i32).to_le_bytes());
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body = read_feature_id_set_body_10_1(&mut reader, &mut table, 75).unwrap();
    assert_eq!(body.version, 1);
    assert_eq!(body.ids, vec![10, -3]);
    assert_eq!(reader.remaining(), 0);

    // 版本 2 → 拒绝；负版本位模式 → 拒绝（较原生更严）。
    for version in [2_i16, -1_i16] {
        let mut b = Vec::new();
        b.extend(version.to_le_bytes());
        let mut reader = Reader::new(&b);
        let mut table = RefTable10_1::new();
        assert!(read_feature_id_set_body_10_1(&mut reader, &mut table, 75).is_err());
        assert_eq!(reader.remaining(), b.len());
    }
    // 负计数 → 原生语义跳过循环（不报错），原样保留。
    let mut b = Vec::new();
    b.extend(1_i16.to_le_bytes());
    b.extend((-5_i32).to_le_bytes());
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body = read_feature_id_set_body_10_1(&mut reader, &mut table, 75).unwrap();
    assert_eq!(body.count, -5);
    assert!(body.ids.is_empty());
    assert_eq!(reader.remaining(), 0);
    // 截断扫描。
    let full = {
        let mut b = Vec::new();
        b.extend(1_i16.to_le_bytes());
        b.extend(1_i32.to_le_bytes());
        b.extend(7_i32.to_le_bytes());
        b
    };
    for cut in 0..full.len() {
        let mut reader = Reader::new(&full[..cut]);
        let mut table = RefTable10_1::new();
        assert!(read_feature_id_set_body_10_1(&mut reader, &mut table, 75).is_err());
        assert_eq!(reader.remaining(), cut);
    }
}

#[test]
fn edit_template_manager_contract_and_extension_mismatch() {
    // 正常体 + 版本门。
    let body = edit_template_manager_body(77);
    let mut reader = Reader::new(&body);
    let mut table = RefTable10_1::new();
    let parsed = read_edit_template_manager_body_10_1(&mut reader, 256, &mut table, 76).unwrap();
    assert_eq!(parsed.version, 2);
    assert_eq!(parsed.stop, None);
    assert_eq!(parsed.entries.len(), 1);
    assert_eq!(reader.remaining(), 0);

    let mut over = Vec::new();
    over.extend(3_i16.to_le_bytes());
    let mut reader = Reader::new(&over);
    let mut table = RefTable10_1::new();
    assert!(read_edit_template_manager_body_10_1(&mut reader, 256, &mut table, 76).is_err());

    // 循环条目非 EditTemplate → 停止 + 回退。
    let mut b = Vec::new();
    b.extend(2_i16.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    push_entry_header(&mut b, &RGB_COLOR_CLASS_ID, 90);
    b.extend(rgb_color_body(0));
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let parsed = read_edit_template_manager_body_10_1(&mut reader, 256, &mut table, 76).unwrap();
    assert_eq!(
        parsed.stop,
        Some(EditTemplateManagerStop10_1::EntryUnsupported {
            class_id: RGB_COLOR_CLASS_ID,
            key: 90,
            index: 0,
        })
    );
    assert!(!table.contains(90));

    // 扩展段尺寸声明与实际消费不一致 → 显式错误（事务性回退）。
    let mut b = successor_prefix();
    push_entry_header(&mut b, &ANNOTATE_PROPS_COLLECTION_CLASS_ID, 59);
    b.extend(2_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    push_entry_header(&mut b, &FEATURE_ID_SET_CLASS_ID, 75);
    b.extend(1_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    push_null_marker(&mut b);
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    push_null_marker(&mut b);
    b.extend(0_i32.to_le_bytes());
    b.extend(string_bytes(""));
    push_null_marker(&mut b);
    b.extend(0_i32.to_le_bytes());
    b.extend(1_i32.to_le_bytes()); // 扩展计数 1
    let mut etm = Vec::new();
    push_entry_header(&mut etm, &EDIT_TEMPLATE_MANAGER_CLASS_ID, 76);
    etm.extend(edit_template_manager_body(77));
    b.extend((etm.len() as i64 + 5).to_le_bytes()); // 尺寸多声明 5 字节
    b.extend_from_slice(&etm);
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let err = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut table).unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
    // 事务性：登记表与游标都不动。
    assert!(!table.contains(59));
    assert_eq!(reader.remaining(), b.len());
}
// -------------------------------------------------------------------------
// 第十轮:BOLP 族、标注表达式引擎、UID/表达式属性族、扩展段样本形态。
// 字段值取自样本 `temp/r6-maps.bin` 层 32 链(`0xda3..0x155a`)的逐字节
// 对位;样本对位为辅助观察,本模块仍只验证读取器契约。
// -------------------------------------------------------------------------
