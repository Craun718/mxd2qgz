//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::layers::annotate_props::EnvelopeSlot10_1;

pub(super) use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;

pub(super) use super::super::common::*;

pub(super) use mxd2qgz::layers::annotate_props::{
    ANNOTATE_PROPS_COLLECTION_CLASS_ID, AlpcEntrySlot10_1, AnnotatePropsStop10_1,
    EDIT_TEMPLATE_MANAGER_CLASS_ID, EditTemplateManagerStop10_1, LABEL_ENGINE_PROPS_CLASS_ID,
    LelpStop10_1, LelpTextSymbolSlot10_1, read_annotate_props_collection_body_10_1,
    read_edit_template_manager_body_10_1, read_label_engine_props_body_10_1,
};

pub(super) use mxd2qgz::layers::edit_template::EDIT_TEMPLATE_CLASS_ID;

pub(super) use mxd2qgz::layers::feature_id_set::{
    FEATURE_ID_SET_CLASS_ID, read_feature_id_set_body_10_1,
};

pub(super) use mxd2qgz::layers::feature_layer_tail::{
    AnnotatePropsSlot10_1, FeatureIdSetSlot10_1, FeatureLayerSuccessor10_1, LayerExtension10_1,
    RefSlot10_1,
};

pub(super) use mxd2qgz::objects::element_body::ElementBodyStop10_1;

/// TextSymbol 类标识（CLSID）字节（样本键 61 对象头，仅用于合成测试）。
pub(super) const TEXT_SYMBOL_CLASS_ID: [u8; 16] = [
    0x74, 0x3e, 0x5a, 0xb6, 0x93, 0x29, 0xd1, 0x11, 0x9a, 0x43, 0x00, 0x80, 0xc7, 0xec, 0x5c, 0x96,
];

/// FeatureLayer 后继段到 FieldInfo 循环为止的前缀（样本形态）。
pub(super) fn successor_prefix() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(string_bytes("BSM"));
    b.extend(0_f64.to_le_bytes()); // +0x158
    b.extend(0_f64.to_le_bytes()); // +0x160
    b.extend(0_i16.to_le_bytes()); // +0x168
    b.extend(0_i32.to_le_bytes()); // IHyperlink 计数
    push_null_marker(&mut b); // IColor 槽
    b.extend(string_bytes("")); // +0x1a8
    b.extend(string_bytes("")); // +0x184
    b.extend(0_i32.to_le_bytes()); // +0x188
    b.extend(0_i32.to_le_bytes()); // FieldInfo 计数 0
    b
}

/// LabelEngineLayerProperties 体（版本 7）⑯ 槽之前的标量段前缀。
pub(super) fn lelp_body_v7_prefix() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(7_i16.to_le_bytes()); // 版本 7
    b.extend(string_bytes("[JZDH]")); // ② 串 1（表达式候选）
    b.extend((-1_i16).to_le_bytes()); // ③ short -0x74
    // ④ 版本 ≤1 的 short：版本 7 不写
    b.extend(0_f64.to_le_bytes()); // ⑤ double -0x54
    b.extend(0_i32.to_le_bytes()); // ⑥ int32 -0x60
    b.extend((-1_i16).to_le_bytes()); // ⑦ short -0x5c
    b.extend(0_i16.to_le_bytes()); // ⑧ short -0x4c
    b.extend((-1_i16).to_le_bytes()); // ⑨ short -0x4a
    b.extend(0_i32.to_le_bytes()); // ⑩ int32 -0x80
    b.extend(0_f64.to_le_bytes()); // ⑪ double -0x34
    b.extend(0_f64.to_le_bytes()); // ⑫ double -0x3c
    b.extend((-1_i16).to_le_bytes()); // ⑬ short -0x48
    b.extend(string_bytes("默认")); // ⑭ 串 2（标注类名候选）
    b.extend(string_bytes("")); // ⑮ 串 3
    b
}

/// LabelEngineLayerProperties 体（版本 7）：标量段取样本形态；⑯ 槽可注
/// 入新对象头（停止点形态），⑰ 起默认空标记。
pub(super) fn lelp_body_v7(symbol_slot: Option<(&[u8; 16], u32)>) -> Vec<u8> {
    let mut b = lelp_body_v7_prefix();
    match symbol_slot {
        Some((class_id, key)) => push_entry_header(&mut b, class_id, key),
        None => push_null_marker(&mut b),
    }
    push_null_marker(&mut b); // ⑰ 过摄属性槽
    push_null_marker(&mut b); // ⑱ 表达式引擎槽
    push_null_marker(&mut b); // ⑲ Envelope 槽
    b.extend(0_f64.to_le_bytes()); // ⑳ double -0x24
    b.extend(0_f64.to_le_bytes()); // ㉑ double -0x1c
    b.extend(0_i32.to_le_bytes()); // ㉒ int32 -0x14
    b.extend(0_i32.to_le_bytes()); // ㉓ int32 -0x2c
    push_null_marker(&mut b); // ㉔ 容器槽（版本 >2）
    b.extend(0_i16.to_le_bytes()); // ㉕ short -0x46（版本 ≥4）
    b.extend(0_i32.to_le_bytes()); // ㉖ int32 -0x7c（版本 ≥5）
    b
}

/// TextSymbol 体（版本 4）：槽位默认空标记 + 标量段样本形态；IFontDisp
/// 槽可注入新对象头（接线轮停止点形态）。返回（字节，IFontDisp 槽对
/// 象头在返回字节内的偏移）。
pub(super) fn text_symbol_body_v4(font_slot: Option<(&[u8; 16], u32)>) -> (Vec<u8>, usize) {
    let mut b = Vec::new();
    b.extend(4_u16.to_le_bytes()); // 版本 4
    push_null_marker(&mut b); // 颜色槽 #1
    for value in [0_i32; 3] {
        b.extend(value.to_le_bytes()); // int32 ×3
    }
    b.extend([0_u8; 2]); // byte ×2
    for value in [0_f64; 3] {
        b.extend(value.to_le_bytes()); // double ×3
    }
    for value in [0_i32; 2] {
        b.extend(value.to_le_bytes()); // int32 ×2
    }
    push_null_marker(&mut b); // 颜色槽 #2
    for value in [0_f64; 2] {
        b.extend(value.to_le_bytes()); // ⑧ double ×2
    }
    for value in [0_i32; 2] {
        b.extend(value.to_le_bytes()); // ⑧ int32 ×2
    }
    for value in [0_f64; 3] {
        b.extend(value.to_le_bytes()); // ⑧ double ×3
    }
    b.push(0); // ⑧ byte
    b.extend(0_f64.to_le_bytes()); // ⑧ double
    b.extend(0_i32.to_le_bytes()); // ⑧ int32
    b.extend(0_f64.to_le_bytes()); // ⑧ double
    b.push(0); // ⑧ byte
    b.extend([0x11_u8; 16]); // ⑨ 原样 GUID
    push_null_marker(&mut b); // ⑩ ITextPath 槽
    push_null_marker(&mut b); // ⑪ ISymbol 槽 #1
    b.extend(string_bytes("")); // ⑫ String
    b.extend(0_f64.to_le_bytes()); // ⑬ double
    b.extend(0_i32.to_le_bytes()); // ⑬ int32
    b.extend(0_f64.to_le_bytes()); // ⑬ double
    push_null_marker(&mut b); // ⑭ ISymbol 槽 #2
    let font_slot_offset = b.len();
    match font_slot {
        Some((class_id, key)) => push_entry_header(&mut b, class_id, key),
        None => push_null_marker(&mut b),
    }
    // 版本门尾段：>1 short、≥3 GUID、≥4 short。
    b.extend(0_u16.to_le_bytes());
    b.extend([0x22_u8; 16]);
    b.extend(0_u16.to_le_bytes());
    (b, font_slot_offset)
}

/// LELP 体中 ITextSymbol 槽的偏移（版本 7 形态的字节长度表）。
pub(super) fn lelp_symbol_slot_offset() -> usize {
    let mut n = 2; // 版本
    n += string_bytes("[JZDH]").len() + 2;
    n += 8 + 4 + 2 + 2 + 2 + 4 + 8 + 8 + 2;
    n += string_bytes("默认").len() + string_bytes("").len();
    n
}

/// EditTemplate 体（版本 2）：名称 T1、空串 B、16 字节 GUID、1 项
/// [F1 → BSTR "x"]、尾串 点。
pub(super) fn edit_template_body() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(2_i16.to_le_bytes());
    b.extend(string_bytes("T1"));
    b.extend(string_bytes(""));
    b.extend(0x1122_3344_5566_7788_u64.to_le_bytes());
    b.extend(0x9900_1122_3344_5566_u64.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    b.extend(string_bytes("F1"));
    b.extend(8_i16.to_le_bytes()); // VT_BSTR
    b.extend(string_bytes("x"));
    b.extend(string_bytes("点"));
    b
}

/// EditTemplateManager 体（版本 2）：1 个 EditTemplate 条目 + 尾字节。
pub(super) fn edit_template_manager_body(et_key: u32) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend(2_i16.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    push_entry_header(&mut b, &EDIT_TEMPLATE_CLASS_ID, et_key);
    b.extend(edit_template_body());
    b.push(0x00); // 版本 ≥2 尾字节
    b
}

/// ALPC 首条目的条目键（供透传停止断言复用）。
pub(super) fn body_entry_key_of(result: &FeatureLayerSuccessor10_1) -> Option<i32> {
    match &result.annotate_props {
        Some(AnnotatePropsSlot10_1::Collection(body)) => body.entries[0].entry_key,
        other => panic!("ALPC 槽分类不符：{other:?}"),
    }
}

pub(super) fn successor_through_short_300() -> Vec<u8> {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    // 合成含多种扩展及其嵌套键的后继段前缀。
    let mut b = successor_prefix();
    // ALPC：版本 2、计数 0、尾 int32。
    push_entry_header(&mut b, &ANNOTATE_PROPS_COLLECTION_CLASS_ID, 59);
    b.extend(2_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes()); // 尾 int32
    b.extend((-1_i16).to_le_bytes()); // short +0x1bc
    // FIDSet（键 75，版本 1，计数 0）。
    push_entry_header(&mut b, &FEATURE_ID_SET_CLASS_ID, 75);
    b.extend(1_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes()); // 选择集计数 0
    b.extend(2_i16.to_le_bytes()); // short +0x1fe
    push_null_marker(&mut b); // IDisplayFilter 槽
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes()); // +0x22c
    push_null_marker(&mut b); // IName 槽
    b.extend(0_i32.to_le_bytes()); // 关系类计数 0
    b.extend(string_bytes("")); // String +0x18c
    push_null_marker(&mut b); // Envelope 槽 1
    b.extend(0_i32.to_le_bytes()); // 范围计数 0
    // 旧式扩展的体长之后写 CLSID 和对象体，无外层对象键。
    b.extend(11_i32.to_le_bytes());
    let etm_body = edit_template_manager_body(77);
    b.extend((etm_body.len() as i64).to_le_bytes());
    b.extend_from_slice(&EDIT_TEMPLATE_MANAGER_CLASS_ID);
    b.extend_from_slice(&etm_body);
    b.extend(2_i64.to_le_bytes());
    b.extend(mxd2qgz::layers::feature_layer_tail::REPRESENTATION_LAYER_EXTENSION_CLASS_ID);
    b.extend(1_i16.to_le_bytes());
    let mut route = 1_i16.to_le_bytes().to_vec();
    route.extend(string_bytes("路线编号"));
    push_null_marker(&mut route);
    push_null_marker(&mut route);
    b.extend((route.len() as i64).to_le_bytes());
    b.extend(mxd2qgz::layers::feature_layer_tail::ROUTE_LAYER_EXTENSION_CLASS_ID);
    b.extend(route);
    b.extend(7_i64.to_le_bytes());
    b.extend(mxd2qgz::layers::feature_layer_tail::HATCH_LAYER_EXTENSION_CLASS_ID);
    b.extend(1_i16.to_le_bytes());
    b.push(1);
    b.extend(0_i32.to_le_bytes());
    let mut tracking = 1_f64.to_le_bytes().to_vec();
    tracking.extend(0_i32.to_le_bytes());
    for _ in 0..2 {
        tracking.extend(13_u16.to_le_bytes());
        push_null_marker(&mut tracking);
    }
    tracking.extend([0; 8]); // 两个空 ATL BSTR 指针。
    b.extend((tracking.len() as i64).to_le_bytes());
    b.extend(mxd2qgz::layers::feature_layer_tail::TRACKING_FILTER_LAYER_EXTENSION_CLASS_ID);
    b.extend(tracking);
    b.extend(19_i64.to_le_bytes());
    b.extend(mxd2qgz::layers::feature_layer_tail::E2_LAYER_EXTENSION_VALUES_CLASS_ID);
    b.extend(1_i16.to_le_bytes());
    push_null_marker(&mut b);
    b.push(1);
    b.extend(38_i64.to_le_bytes());
    b.extend(mxd2qgz::layers::feature_layer_tail::FEATURE_SERVICE_LAYER_EDIT_EXTENSION_CLASS_ID);
    b.extend(1_i16.to_le_bytes());
    push_null_marker(&mut b);
    push_null_marker(&mut b);
    b.extend(0_u32.to_le_bytes()); // 空 BSTR。
    b.extend(22_i64.to_le_bytes());
    b.extend(mxd2qgz::layers::feature_layer_tail::TIME_LAYER_TRACK_EXTENSION_CLASS_ID);
    b.extend(1_u16.to_le_bytes());
    push_null_marker(&mut b);
    b.extend(0_u32.to_le_bytes()); // 空时间窗口列表。
    b.extend(6_i64.to_le_bytes());
    b.extend(PROPERTY_SET_CLASS_ID);
    b.extend(1_u16.to_le_bytes());
    b.extend(0_u32.to_le_bytes());
    let server = [
        0xc9, 0x0e, 0xfd, 0xf7, 0x15, 0xf2, 0x7f, 0x4e, 0xb1, 0xf8, 0x94, 0xba, 0x0e, 0xb6, 0x03,
        0xb9,
    ];
    for is_new in [true, false] {
        b.extend((if is_new { 28_i64 } else { 22 }).to_le_bytes());
        b.extend(server);
        b.extend(1_u16.to_le_bytes());
        push_entry_header(&mut b, &PROPERTY_SET_CLASS_ID, 93);
        if is_new {
            b.extend(1_u16.to_le_bytes());
            b.extend(0_u32.to_le_bytes());
        }
    }
    b.extend(1.5_f64.to_le_bytes()); // double +0x1e8
    // ISymbol 槽：SMS 新对象（键 90，全闭合符号族整体解析）。
    push_entry_header(&mut b, &SIMPLE_MARKER_SYMBOL_CLASS_ID, 90);
    b.extend(sms_body_v2());
    b.extend(0_i16.to_le_bytes()); // short +0x12e
    b.extend(0_i32.to_le_bytes()); // int32 +0x1f0
    // Envelope 槽 2：Envelope 新对象（键 91，版本 1 = 仅 4 个 double）。
    push_entry_header(&mut b, &ENVELOPE_CLASS_ID, 91);
    b.extend(1_i16.to_le_bytes());
    for value in [1.0_f64, 2.0, 3.0, 4.0] {
        b.extend(value.to_le_bytes());
    }
    // IUID 槽：UID 新对象（键 92，体 23 字节）。
    push_entry_header(&mut b, &UID_CLASS_ID, 92);
    b.extend(1_i16.to_le_bytes());
    b.push(1);
    b.extend_from_slice(&LABEL_ENGINE_PROPS_CLASS_ID);
    b.extend(42_i32.to_le_bytes()); // UID GUID 后的 int32
    b.extend(string_bytes("")); // String +0x28c
    b.extend(0_i16.to_le_bytes()); // short +0x1d8
    b.extend(0_f64.to_le_bytes()); // double +0x290
    b.extend(0_f64.to_le_bytes()); // double +0x298
    b.extend(0_i16.to_le_bytes()); // short +0x1da
    b.extend(0_i32.to_le_bytes()); // int32 +0x244
    b.extend(0_i16.to_le_bytes()); // short +0x1be
    b.extend(1_i32.to_le_bytes()); // PreJoin 计数；紧接一对 String
    b.extend(string_bytes("左表达式"));
    b.extend(string_bytes("右表达式"));
    b.extend(0_i32.to_le_bytes()); // int32 +0x2c0
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    for _ in 0..4 {
        b.extend(string_bytes(""));
    }
    push_null_marker(&mut b); // 表达式属性槽
    b.extend(0_i16.to_le_bytes()); // short +0x300
    for _ in 0..3 {
        b.extend(string_bytes(""));
    }
    b
}
