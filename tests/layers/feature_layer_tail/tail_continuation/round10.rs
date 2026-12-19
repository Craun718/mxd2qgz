//! 内联模块（由超限测试文件原样提取，内容未改）。

use super::common::*;
use mxd2qgz::layers::annotate_props::{
    BASIC_OVERPOSTER_LAYER_PROPS_CLASS_ID, BolpSlot10_1, BolpStop10_1, ExpressionEngineSlot10_1,
    LINE_LABEL_PLACEMENT_PRIORITIES_CLASS_ID, LINE_LABEL_POSITION_CLASS_ID,
    POINT_PLACEMENT_PRIORITIES_CLASS_ID, read_annotation_vbscript_engine_body_10_1,
    read_bolp_body_10_1, read_display_expression_props_prefix_10_1,
    read_hot_link_expression_props_body_10_1, read_line_label_placement_priorities_body_10_1,
    read_line_label_position_body_10_1, read_point_placement_priorities_body_10_1,
};
use mxd2qgz::layers::feature_layer_tail::read_uid_body_10_1;

/// BOLP 体(样本形态,键 69):20B 前缀 + 三槽 + 槽间块 + 44B 尾段。
fn bolp_body_sample() -> Vec<u8> {
    let mut b = Vec::new();
    // ① 前缀:ver 6、short ×3 = 0、int ×3 = 0/3/1。
    b.extend(6_i16.to_le_bytes());
    for _ in 0..3 {
        b.extend(0_i16.to_le_bytes());
    }
    b.extend(0_i32.to_le_bytes());
    b.extend(3_i32.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    // ② 槽 1 LineLabelPosition(键 70):ver 2、short ×11、double、尾 short。
    push_entry_header(&mut b, &LINE_LABEL_POSITION_CLASS_ID, 70);
    b.extend(2_i16.to_le_bytes());
    for value in [-1_i16, 0, 0, 0, 0, -1, 0, 0, -1, 0, 0] {
        b.extend(value.to_le_bytes());
    }
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    // ③ 槽 2 LineLabelPlacementPriorities(键 71):ver 1、int ×15。
    push_entry_header(&mut b, &LINE_LABEL_PLACEMENT_PRIORITIES_CLASS_ID, 71);
    b.extend(1_i16.to_le_bytes());
    for value in [0_i32, 3, 3, 3, 0, 0, 3, 3, 3, 0, 0, 3, 3, 3, 0] {
        b.extend(value.to_le_bytes());
    }
    // ④ 槽间块:short 0、int 0、double 0.0、short 0。
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    // ⑤ 槽 3 PointPlacementPriorities(键 72):ver 1、int ×8。
    push_entry_header(&mut b, &POINT_PLACEMENT_PRIORITIES_CLASS_ID, 72);
    b.extend(1_i16.to_le_bytes());
    for value in [2_i32, 2, 1, 2, 2, 3, 3, 3] {
        b.extend(value.to_le_bytes());
    }
    // ⑥ 公共尾段和 v3/v4/v5/v6 的附加字段。
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    b.extend(string_bytes(""));
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b
}

#[test]
fn bolp_body_parses_sample_shape_with_nested_slots() {
    let mut b = bolp_body_sample();
    push_entry_header(&mut b, &LABEL_ENGINE_PROPS_CLASS_ID, 999); // 哨兵
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body = read_bolp_body_10_1(&mut reader, 1024, &mut table, 69).unwrap();
    assert_eq!(body.key, 69);
    assert_eq!(body.version, 6);
    assert_eq!(body.shorts, [0, 0, 0]);
    assert_eq!(body.ints, [0, 3, 1]);
    assert_eq!(body.stop, None);
    match &body.label_position {
        mxd2qgz::layers::annotate_props::LineLabelPositionSlot10_1::Body(llp) => {
            assert_eq!(llp.key, 70);
            assert_eq!(llp.version, 2);
            assert_eq!(llp.shorts, [-1, 0, 0, 0, 0, -1, 0, 0, -1, 0, 0]);
            assert_eq!(llp.double, 0.0);
            assert_eq!(llp.tail_short, Some(0));
        }
        other => panic!("LLP 槽分类不符：{other:?}"),
    }
    match &body.priorities_line {
        mxd2qgz::layers::annotate_props::PlacementPrioritiesSlot10_1::Line(pp) => {
            assert_eq!(pp.key, 71);
            assert_eq!(pp.ints, [0, 3, 3, 3, 0, 0, 3, 3, 3, 0, 0, 3, 3, 3, 0]);
        }
        other => panic!("LLPP 槽分类不符：{other:?}"),
    }
    assert_eq!(body.between.short_a, 0);
    assert_eq!(body.between.double, 0.0);
    match &body.priorities_point {
        mxd2qgz::layers::annotate_props::PlacementPrioritiesSlot10_1::Point(pp) => {
            assert_eq!(pp.key, 72);
            assert_eq!(pp.ints, [2, 2, 1, 2, 2, 3, 3, 3]);
        }
        other => panic!("PPP 槽分类不符：{other:?}"),
    }
    assert_eq!(body.tail.count, 0);
    assert!(body.tail.doubles.is_empty());
    assert_eq!(body.tail.double_24, Some(0.0));
    assert_eq!(body.tail.v4_fields, Some((1, String::new(), 0)));
    assert_eq!(body.tail.v5_fields, Some((0, 0)));
    assert_eq!(body.tail.short_5a, Some(-1));
    // 哨兵未消费:BOLP 体完整结束。
    assert_eq!(reader.remaining(), 20);
    // 键已登记(登记先于持久化)。
    assert!(table.contains(70));
    assert!(table.contains(71));
    assert!(table.contains(72));
}

#[test]
fn bolp_tail_follows_native_version_gates() {
    let sample = bolp_body_sample();
    for version in [-1_i16, 0, 1, 2, 3, 4, 5, 6] {
        let mut bytes = sample[..sample.len() - 44].to_vec();
        bytes[..2].copy_from_slice(&version.to_le_bytes());
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(1.5_f64.to_le_bytes());
        bytes.extend((-2.5_f64).to_le_bytes());
        bytes.extend(8.0_f64.to_le_bytes());
        bytes.extend(9_i32.to_le_bytes());
        if version <= 1 {
            bytes.extend(string_bytes("旧"));
            bytes.extend((-10_i32).to_le_bytes());
        }
        if version >= 3 {
            bytes.extend(11.5_f64.to_le_bytes());
        }
        if version >= 4 {
            bytes.extend(12_i32.to_le_bytes());
            bytes.extend(string_bytes("标注"));
            bytes.extend((-13_i16).to_le_bytes());
        }
        if version >= 5 {
            bytes.extend(14_i32.to_le_bytes());
            bytes.extend((-15_i16).to_le_bytes());
        }
        if version >= 6 {
            bytes.extend((-16_i16).to_le_bytes());
        }

        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let body = read_bolp_body_10_1(&mut reader, 1024, &mut refs, 69).unwrap();
        assert_eq!(body.version as i16, version);
        assert_eq!(body.tail.doubles, [1.5, -2.5]);
        assert_eq!((body.tail.double_44, body.tail.int_70), (8.0, 9));
        assert_eq!(
            body.tail.legacy_fields,
            (version <= 1).then(|| ("旧".into(), -10))
        );
        assert_eq!(body.tail.double_24, (version >= 3).then_some(11.5));
        assert_eq!(
            body.tail.v4_fields,
            (version >= 4).then(|| (12, "标注".into(), -13))
        );
        assert_eq!(body.tail.v5_fields, (version >= 5).then_some((14, -15)));
        assert_eq!(body.tail.short_5a, (version >= 6).then_some(-16));
        assert_eq!(reader.position(), end);
        for cut in sample.len() - 44..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_bolp_body_10_1(&mut reader, 1024, &mut refs, 69).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
    let invalid = 7_i16.to_le_bytes();
    let mut reader = Reader::new(&invalid);
    assert!(read_bolp_body_10_1(&mut reader, 1024, &mut RefTable10_1::new(), 69).is_err());
    assert_eq!(reader.position(), 0);
}

#[test]
fn bolp_slot_unknown_class_stops_and_rolls_back() {
    let b = bolp_body_sample();
    // 槽 1 改为未知类新对象:整体停止 + 回退到该槽起点。
    let unknown = [0x66_u8; 16];
    let slot_offset = 20; // 前缀后
    let mut patched = b[..slot_offset].to_vec();
    push_entry_header(&mut patched, &unknown, 70);
    patched.extend_from_slice(&b[slot_offset + 20 + 4..]);
    let mut reader = Reader::new(&patched);
    let mut table = RefTable10_1::new();
    let body = read_bolp_body_10_1(&mut reader, 1024, &mut table, 69).unwrap();
    assert_eq!(
        body.stop,
        Some(BolpStop10_1::LabelPositionSlotUnsupported {
            class_id: unknown,
            key: 70,
        })
    );
    assert!(!table.contains(70));
    // 游标停在槽位起点(前缀之后)。
    assert_eq!(reader.remaining(), patched.len() - slot_offset);
}

#[test]
fn label_position_version_gate_rejects_over_two() {
    let b = 3_i16.to_le_bytes().to_vec();
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    assert!(read_line_label_position_body_10_1(&mut reader, 1024, &mut table, 1).is_err());
    // LLPP / PPP 版本 >1 拒绝。
    let b2 = 2_i16.to_le_bytes().to_vec();
    let mut reader2 = Reader::new(&b2);
    assert!(
        read_line_label_placement_priorities_body_10_1(&mut reader2, 1024, &mut table, 1).is_err()
    );
    let b3 = 2_i16.to_le_bytes().to_vec();
    let mut reader3 = Reader::new(&b3);
    assert!(read_point_placement_priorities_body_10_1(&mut reader3, 1024, &mut table, 1).is_err());
}

#[test]
fn annotation_vbscript_engine_body_parses_and_gates() {
    let mut b = 2_i16.to_le_bytes().to_vec();
    b.extend((-1_i16).to_le_bytes());
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body =
        read_annotation_vbscript_engine_body_10_1(&mut reader, 1024, &mut table, 73).unwrap();
    assert_eq!(body.version, 2);
    assert_eq!(body.short, Some(-1));
    assert_eq!(reader.remaining(), 0);
    // 版本 >2 拒绝。
    let over = 3_i16.to_le_bytes().to_vec();
    let mut reader2 = Reader::new(&over);
    assert!(read_annotation_vbscript_engine_body_10_1(&mut reader2, 1024, &mut table, 73).is_err());
}

#[test]
fn hot_link_expression_props_parses_sample_shape() {
    let mut b = 1_i16.to_le_bytes().to_vec();
    b.extend(2_u32.to_le_bytes()); // String cb=2(空串含终止零)
    b.extend(0_u16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend_from_slice(&[0u8; 16]);
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body = read_hot_link_expression_props_body_10_1(&mut reader, 1024, &mut table, 85).unwrap();
    assert_eq!(body.key, 85);
    assert_eq!(body.version, 1);
    assert_eq!(body.string, "");
    assert_eq!(body.short, -1);
    assert!(matches!(
        body.engine,
        mxd2qgz::layers::annotate_props::ExpressionEngineSlot10_1::Null
    ));
    assert_eq!(reader.remaining(), 0);

    b[..2].copy_from_slice(&2_u16.to_le_bytes());
    let mut reader = Reader::new(&b);
    assert!(read_hot_link_expression_props_body_10_1(&mut reader, 1024, &mut table, 85).is_err());
    assert_eq!(reader.position(), 0);
}

#[test]
fn uid_body_parses_both_sample_shapes() {
    // 形态 A:ver 1、flag 1、GUID = LELP CLSID(样本键 82)。
    let mut a = 1_i16.to_le_bytes().to_vec();
    a.push(1);
    a.extend_from_slice(&LABEL_ENGINE_PROPS_CLASS_ID);
    a.extend(42_i32.to_le_bytes());
    let mut reader = Reader::new(&a);
    let _table = RefTable10_1::new();
    let body = read_uid_body_10_1(&mut reader, 82).unwrap();
    assert_eq!(body.key, 82);
    assert_eq!(body.version, 1);
    assert_eq!(body.flag, 1);
    assert_eq!(body.guid, LABEL_ENGINE_PROPS_CLASS_ID);
    assert_eq!(body.value_18, 42);
    assert_eq!(reader.remaining(), 0);
    // 形态 B:ver 2、flag 0、零 GUID(样本键 82 的零值实例)。
    let mut zero = 2_i16.to_le_bytes().to_vec();
    zero.push(0);
    zero.extend_from_slice(&[0u8; 16]);
    zero.extend((-7_i32).to_le_bytes());
    let mut reader2 = Reader::new(&zero);
    let body2 = read_uid_body_10_1(&mut reader2, 82).unwrap();
    assert_eq!(body2.version, 2);
    assert_eq!(body2.flag, 0);
    assert_eq!(body2.guid, [0u8; 16]);
    assert_eq!(body2.value_18, -7);
    for cut in 0..zero.len() {
        let mut truncated = Reader::new(&zero[..cut]);
        assert!(read_uid_body_10_1(&mut truncated, 82).is_err());
        assert_eq!(truncated.position(), 0);
    }
}

#[test]
fn reference_sample_uid_ends_before_feature_layer_string() {
    use std::io::Read;

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut compound = cfb::open(path).unwrap();
    let mut maps = Vec::new();
    compound
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    assert_eq!(&maps[0x14a9..0x14b9], &UID_CLASS_ID);
    assert_eq!(&maps[0x14b9..0x14bd], &82_u32.to_le_bytes());
    let mut reader = Reader::new(&maps[0x14bd..0x14da]);
    let body = read_uid_body_10_1(&mut reader, 82).unwrap();
    assert_eq!(body.version, 1);
    assert_eq!(body.flag, 1);
    assert_eq!(body.guid, LABEL_ENGINE_PROPS_CLASS_ID);
    assert_eq!(body.value_18, 0);
    assert_eq!(reader.position(), 0x17);
    assert_eq!(reader.read_bytes(6).unwrap(), [2, 0, 0, 0, 0, 0]);
}

#[test]
fn display_expression_props_prefix_stops_before_unclosed_tail() {
    // 样本形态:ver 1、String "[BSM]"、short -1、引擎槽(键 84)。
    let mut b = 1_i16.to_le_bytes().to_vec();
    b.extend(12_u32.to_le_bytes());
    for unit in "[BSM]".encode_utf16() {
        b.extend_from_slice(&unit.to_le_bytes());
    }
    b.extend_from_slice(&[0u8; 2]); // 终止零
    b.extend((-1_i16).to_le_bytes());
    push_entry_header(
        &mut b,
        &mxd2qgz::layers::annotate_props::ANNOTATION_VBSCRIPT_ENGINE_CLASS_ID,
        84,
    );
    b.extend(2_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    let prefix_len = b.len();
    b.extend(0u8.to_le_bytes()); // 未闭合尾段哨兵
    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let prefix =
        read_display_expression_props_prefix_10_1(&mut reader, 1024, &mut table, 83).unwrap();
    assert_eq!(prefix.key, 83);
    assert_eq!(prefix.version, 1);
    assert_eq!(prefix.string, "[BSM]");
    assert_eq!(prefix.short, -1);
    match &prefix.engine {
        ExpressionEngineSlot10_1::VbscriptEngine(engine) => {
            assert_eq!(engine.key, 84);
            assert_eq!(engine.short, Some(-1));
        }
        other => panic!("引擎槽分类不符：{other:?}"),
    }
    // 游标停在尾段起点(哨兵未消费)。
    assert_eq!(reader.remaining(), 1);
    assert!(table.contains(84));
    let _ = prefix_len;
}

#[test]
fn lelp_slots_dispatch_bolp_engine_envelope() {
    // LELP v7(样本形态):⑯ TextSymbol 槽 = 空标记(简化)、⑰ BOLP 新
    // 对象、⑱ 引擎新对象、⑲ Envelope 空标记 + ⑳-㉖ 标量(样本值)。
    let mut b = 7_i16.to_le_bytes().to_vec();
    b.extend(string_bytes("[JZDH]"));
    b.extend((-1_i16).to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(string_bytes("默认"));
    b.extend(string_bytes(""));
    push_null_marker(&mut b); // ⑯ TextSymbol 槽
    // ⑰ BOLP 新对象(键 69,样本形态)。
    push_entry_header(&mut b, &BASIC_OVERPOSTER_LAYER_PROPS_CLASS_ID, 69);
    b.extend(bolp_body_sample());
    // ⑱ 引擎新对象(键 73)。
    push_entry_header(
        &mut b,
        &mxd2qgz::layers::annotate_props::ANNOTATION_VBSCRIPT_ENGINE_CLASS_ID,
        73,
    );
    b.extend(2_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    push_null_marker(&mut b); // ⑲ Envelope 槽
    b.extend(0.0_f64.to_le_bytes()); // ⑳
    b.extend(0.0_f64.to_le_bytes()); // ㉑
    b.extend(0_i32.to_le_bytes()); // ㉒
    b.extend(1_i32.to_le_bytes()); // ㉓
    push_null_marker(&mut b); // ㉔ 容器槽
    b.extend((-1_i16).to_le_bytes()); // ㉕
    b.extend(2_i32.to_le_bytes()); // ㉖

    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body = read_label_engine_props_body_10_1(&mut reader, 1024, &mut table, 60).unwrap();
    assert_eq!(body.stop, None);
    assert!(matches!(body.text_symbol, LelpTextSymbolSlot10_1::Null));
    match &body.overposter {
        BolpSlot10_1::Bolp(bolp) => {
            assert_eq!(bolp.key, 69);
            assert_eq!(bolp.stop, None);
        }
        other => panic!("⑰ 槽分类不符：{other:?}"),
    }
    match &body.engine {
        ExpressionEngineSlot10_1::VbscriptEngine(engine) => {
            assert_eq!(engine.key, 73);
        }
        other => panic!("⑱ 槽分类不符：{other:?}"),
    }
    assert!(matches!(body.envelope, EnvelopeSlot10_1::Null));
    assert_eq!(body.scale_ratio, Some(0.0));
    assert_eq!(body.int32_2c, Some(1));
    assert_eq!(body.short_46, Some(-1));
    assert_eq!(body.annotation_class_id, Some(2));
    assert_eq!(reader.remaining(), 0);
    assert!(table.contains(69));
    assert!(table.contains(70));
    assert!(table.contains(71));
    assert!(table.contains(72));
    assert!(table.contains(73));
}

#[test]
fn lelp_bolp_inner_stop_propagates() {
    // ⑰ 槽 BOLP 体内槽 1 为未知类:停止透传为 OverposterBody,游标停在
    // 内层停止点。
    let mut b = 7_i16.to_le_bytes().to_vec();
    b.extend(string_bytes("[JZDH]"));
    b.extend((-1_i16).to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(string_bytes("默认"));
    b.extend(string_bytes(""));
    push_null_marker(&mut b); // ⑯
    let bolp_offset = b.len();
    push_entry_header(&mut b, &BASIC_OVERPOSTER_LAYER_PROPS_CLASS_ID, 69);
    // BOLP 前缀 20B + 槽 1 未知类。
    b.extend(0_i16.to_le_bytes());
    for _ in 0..3 {
        b.extend(0_i16.to_le_bytes());
    }
    b.extend(0_i32.to_le_bytes());
    b.extend(3_i32.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    let unknown = [0x66_u8; 16];
    let inner_stop_offset = b.len();
    push_entry_header(&mut b, &unknown, 70);
    b.extend(0u8.to_le_bytes()); // 哨兵

    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let body = read_label_engine_props_body_10_1(&mut reader, 1024, &mut table, 60).unwrap();
    match body.stop {
        Some(LelpStop10_1::OverposterBody(BolpStop10_1::LabelPositionSlotUnsupported {
            class_id,
            key,
        })) => {
            assert_eq!(class_id, unknown);
            assert_eq!(key, 70);
        }
        other => panic!("停止原因不符：{other:?}"),
    }
    // 游标停在内层停止点(未知对象头起点;哨兵与该头均未消费)。
    assert_eq!(reader.remaining(), b.len() - inner_stop_offset);
    assert_eq!(bolp_offset + 20 + 20, inner_stop_offset);
    assert!(!table.contains(70));
    // BOLP 键已登记(登记先于持久化)。
    assert!(table.contains(69));
}

#[test]
fn extension_section_and_chart_symbol_leave_the_rest_of_the_tail_aligned() {
    // 样本形态扩展段(层 32):计数 1、尺寸 387(仅体)、CLSID、ETM 体
    // (ver 2、count 1、ET 条目、尾字节 0x01)。
    let mut b = successor_prefix();
    // ALPC:空集合(计数 0)→ 快速推进到扩展段之前的字段。
    push_entry_header(&mut b, &ANNOTATE_PROPS_COLLECTION_CLASS_ID, 59);
    b.extend(2_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i16.to_le_bytes()); // short +0x1bc
    push_entry_header(&mut b, &FEATURE_ID_SET_CLASS_ID, 75);
    b.extend(1_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes()); // 选择集计数
    b.extend(2_i16.to_le_bytes()); // short +0x1fe
    push_null_marker(&mut b); // IDisplayFilter
    for _ in 0..3 {
        b.extend(0_i16.to_le_bytes());
    }
    b.extend(0_i32.to_le_bytes());
    push_null_marker(&mut b); // IName
    b.extend(0_i32.to_le_bytes()); // 关系类计数
    b.extend(string_bytes("")); // String +0x18c
    push_null_marker(&mut b); // Envelope 槽 1
    b.extend(0_i32.to_le_bytes()); // 范围计数
    // 扩展段(样本形态):尺寸 = 体字节数,条目 = [CLSID][体],无键。
    b.extend(1_i32.to_le_bytes());
    let etm_body = edit_template_manager_body(77);
    b.extend((etm_body.len() as i64).to_le_bytes());
    b.extend_from_slice(&EDIT_TEMPLATE_MANAGER_CLASS_ID);
    // ETM 体:样本尾字节为 0x01(修正第九轮 0x00 记录);此处按 0x01。
    let mut etm = 2_i16.to_le_bytes().to_vec();
    etm.extend(1_i32.to_le_bytes());
    push_entry_header(&mut etm, &EDIT_TEMPLATE_CLASS_ID, 77);
    etm.extend(edit_template_body());
    etm.push(0x01);
    assert_eq!(etm.len(), etm_body.len()); // 尺寸一致性(合成体同长)
    b.extend_from_slice(&etm);
    // ㉖ 统计图符号之后继续读取 ㉗–㊸。
    use mxd2qgz::objects::display_symbol::{PIE_CHART_SYMBOL_CLASS_ID, SymbolSlotFull10_1};
    b.extend(98.0_f64.to_le_bytes()); // ㉕ double
    push_entry_header(&mut b, &PIE_CHART_SYMBOL_CLASS_ID, 78);
    b.extend(1_u16.to_le_bytes());
    b.extend([0; 4 * 8 + 1 + 8 + 4 + 2]); // 饼图首段字段
    push_null_marker(&mut b); // ILineSymbol
    b.extend(2_u16.to_le_bytes());
    b.extend([0; 4 + 4 + 8 + 4]); // 公共标量段和空填充数组
    push_null_marker(&mut b); // IMarkerBackground
    b.extend((-1_i16).to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    push_null_marker(&mut b); // Envelope 槽 2
    push_null_marker(&mut b); // IUID 槽
    b.extend(0_u32.to_le_bytes()); // String +0x28c:cb=0(BSTR 空,第十轮)
    b.extend(2_i16.to_le_bytes()); // short +0x1d8
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i32.to_le_bytes()); // PreJoin 计数；后接 +0x2c0
    b.extend(0_i32.to_le_bytes());
    for _ in 0..3 {
        b.extend(0_i16.to_le_bytes());
    }
    for _ in 0..4 {
        b.extend(string_bytes(""));
    }
    push_null_marker(&mut b); // ㊴ 表达式属性槽
    b.extend(0_i16.to_le_bytes());
    for _ in 0..3 {
        b.extend(string_bytes(""));
    }
    // TimeData 族 + ㊷ + ㊸(同 full-path 测试)。
    b.extend(2_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    push_null_marker(&mut b);
    b.extend(0_i16.to_le_bytes());
    b.extend(1_i16.to_le_bytes());
    for _ in 0..4 {
        b.extend(string_bytes(""));
    }
    push_null_marker(&mut b);
    b.extend(1_i16.to_le_bytes());
    b.extend(string_bytes(""));
    b.extend(string_bytes(""));
    b.extend(1_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    push_null_marker(&mut b); // ㊷ {E720618B} 槽
    b.extend(0_i16.to_le_bytes()); // ㊸

    let mut reader = Reader::new(&b);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 4096, &mut table).unwrap();
    assert_eq!(result.stop, SuccessorStop10_1::TailCompleted);
    assert!(matches!(result.symbol, Some(SymbolSlotFull10_1::ChartSymbol(body)) if body.key == 78));
    assert!(table.contains(78));
    assert_eq!(reader.remaining(), 0);
    assert_eq!(result.extension_count, Some(1));
    let LayerExtension10_1::EditTemplateManager(etm) = &result.extensions[0] else {
        panic!("预期 EditTemplateManager");
    };
    assert_eq!(etm.key, 0); // 扩展段无键
    assert_eq!(etm.version, 2);
    assert_eq!(etm.tail_byte, Some(1)); // 样本 0x01
    // ㉚ String cb=0 已消费(其后字段可达 → TailCompleted 已证)。
    assert_eq!(result.string_28c, Some(String::new()));
    assert!(!table.contains(76)); // ETM 无键不登记
    assert!(table.contains(77)); // ET 条目键登记
}
