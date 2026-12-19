//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::layers::feature_layer_tail::{
    LEGEND_CLASS_CLASS_ID, LEGEND_GROUP_CLASS_ID, LegendClassEntry10_1, LegendClassFormatSlot10_1,
    LegendClassStop10_1, LegendGroupSlot10_1, LegendGroupStop10_1, RGB_COLOR_CLASS_ID,
    SIMPLE_MARKER_SYMBOL_CLASS_ID, SIMPLE_RENDERER_CLASS_ID, SimpleRendererStop10_1,
    SymbolSlotFull10_1, read_legend_class_body_10_1, read_legend_group_body_10_1,
    read_simple_renderer_body_10_1,
};

pub(super) use mxd2qgz::layers::legend_format::LEGEND_CLASS_FORMAT_CLASS_ID;

pub(super) use mxd2qgz::objects::display_color::{
    ColorBody10_1, ColorSlot10_1, read_rgb_color_body_10_1,
};

pub(super) use mxd2qgz::objects::display_symbol::{
    SIMPLE_LINE_SYMBOL_CLASS_ID, SimpleMarkerSymbolStop10_1,
    SymbolStop10_1 as DisplaySymbolStop10_1, read_simple_marker_symbol_body_10_1,
};

pub(super) use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;

pub(super) use mxd2qgz::storage::object_refs::{
    ObjectEntry10_1, RefTable10_1, read_object_entry_10_1,
};

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) use std::io::ErrorKind;

pub(super) use mxd2qgz::layers::feature_layer_tail::{
    FIELD_INFO_CLASS_ID, FieldInfoEntry10_1, FieldInfoStop10_1, HyperlinkSlot10_1,
    NUMERIC_FORMAT_CLASS_ID, NumberFormatSlot10_1, SuccessorStop10_1,
    read_feature_layer_successor_10_1, read_field_info_body_10_1, read_numeric_format_body_10_1,
};

/// AfCore String 布局：4 字节长度（UTF-16LE 字节数含终止零）+ 编码 + 终止零。
pub(super) fn string_bytes(text: &str) -> Vec<u8> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut bytes = ((units.len() * 2 + 2) as u32).to_le_bytes().to_vec();
    for unit in units {
        bytes.extend(unit.to_le_bytes());
    }
    bytes.extend(0_u16.to_le_bytes());
    bytes
}

/// 追加对象条目头（16 字节类标识 + 4 字节键；回引与新对象同构）。
pub(super) fn push_entry_header(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

/// 追加 16 字节空标记。
pub(super) fn push_null_marker(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

/// 预登记键的登记表（模拟「外层对象头已登记」的会话状态）。
pub(super) fn table_with_keys(keys: &[u32]) -> RefTable10_1 {
    let mut table = RefTable10_1::new();
    for key in keys {
        table.register(*key);
    }
    table
}

/// RgbColor 体（版本 1/1）：flag==0 走 3 个 double 分支，flag!=0 走 4 字节
/// CMYK 分支；尾随两字节原样（补码字节用非常量值验证位模式保留）。
pub(super) fn rgb_color_body(flag: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(flag);
    if flag == 0 {
        for value in [1.0_f64, 2.0, 3.0] {
            bytes.extend(value.to_le_bytes());
        }
    } else {
        bytes.extend(0xAABB_CCDD_u32.to_le_bytes());
    }
    bytes.push(0x00);
    bytes.push(0x37);
    bytes
}

/// SimpleMarkerSymbol 体（版本 2）：主色/轮廓色各为一个 RgbColor 新对象
/// （键 37/38，与样本一致），标量段取样本值，尾随 short 0xFFFF。
pub(super) fn sms_body_v2() -> Vec<u8> {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    push_entry_header(&mut bytes, &RGB_COLOR_CLASS_ID, 37);
    bytes.extend(rgb_color_body(0));
    bytes.extend(6.0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    for value in [0.0_f64; 3] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(1);
    bytes.extend(1.0_f64.to_le_bytes());
    push_entry_header(&mut bytes, &RGB_COLOR_CLASS_ID, 38);
    bytes.extend(rgb_color_body(0));
    bytes.extend(0xFFFF_u16.to_le_bytes());
    bytes
}

/// LegendClass 体（版本 2）：符号槽为空标记（或回引键 `symbol_backref`）、
/// 标签/描述为空串、格式槽空标记、int32 -1。
pub(super) fn legend_class_body_v2(symbol_backref: Option<u32>) -> Vec<u8> {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    match symbol_backref {
        Some(key) => push_entry_header(&mut bytes, &SIMPLE_MARKER_SYMBOL_CLASS_ID, key),
        None => push_null_marker(&mut bytes),
    }
    bytes.extend(string_bytes(""));
    bytes.extend(string_bytes(""));
    push_null_marker(&mut bytes);
    bytes.extend((-1_i32).to_le_bytes());
    bytes
}

/// LegendGroup 体（版本 3）：两个 short -1、空标题、计数 1、一个 LegendClass
/// 新对象（键 40，符号回引键 `class_symbol_backref`）、尾 short 0。
pub(super) fn legend_group_body_v3(class_symbol_backref: Option<u32>) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    bytes.extend((-1_i16).to_le_bytes());
    bytes.extend((-1_i16).to_le_bytes());
    bytes.extend(string_bytes(""));
    bytes.extend(1_i32.to_le_bytes());
    push_entry_header(&mut bytes, &LEGEND_CLASS_CLASS_ID, 40);
    bytes.extend(legend_class_body_v2(class_symbol_backref));
    bytes.extend(0_i16.to_le_bytes());
    bytes
}

/// RotationRenderer::Load 尾段（版本 1）：样本形态 0/0/""/""/""/0×3/360×3。
pub(super) fn rotation_tail_bytes() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(string_bytes(""));
    }
    for value in [0.0_f64, 0.0, 0.0, 360.0, 360.0, 360.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

/// SizeRenderer::Load 尾段（版本 1）：样本形态 0/""/0.1/100.0。
pub(super) fn size_tail_bytes() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(string_bytes(""));
    bytes.extend(0.1_f64.to_le_bytes());
    bytes.extend(100.0_f64.to_le_bytes());
    bytes
}

/// SimpleRenderer 体（版本 3，样本形态）：SimpleMarkerSymbol 新对象 +
/// LegendGroup 新对象（内嵌 LegendClass 符号回引键 36）+ ILegendItem 空标记
/// + 标量段 + 双尾段。
pub(super) fn simple_renderer_body_v3() -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    push_entry_header(&mut bytes, &SIMPLE_MARKER_SYMBOL_CLASS_ID, 36);
    bytes.extend(sms_body_v2());
    push_entry_header(&mut bytes, &LEGEND_GROUP_CLASS_ID, 39);
    bytes.extend(legend_group_body_v3(Some(36)));
    push_null_marker(&mut bytes);
    bytes.extend(0_i16.to_le_bytes());
    bytes.extend(string_bytes(""));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(string_bytes(""));
    bytes.extend(rotation_tail_bytes());
    bytes.extend(size_tail_bytes());
    bytes
}

pub(super) fn simple_renderer_reads_full_body_sample_shape_setup() -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry_header(&mut bytes, &SIMPLE_RENDERER_CLASS_ID, 35);
    bytes.extend(simple_renderer_body_v3());
    bytes
}

/// NumericFormat 体（版本 1）：int32 ×4 + short ×3，无嵌套对象。
pub(super) fn numeric_format_body(int32s: [i32; 4]) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    for value in int32s {
        bytes.extend(value.to_le_bytes());
    }
    for value in [0_i16; 3] {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

/// FieldInfo 体（版本 4）：short ×2（-0x16/-0x14）+ 别名串 + INumberFormat
/// 槽（`number_format` 字节：空标记 / 回引头 / NumericFormat 新对象头+体）+
/// 尾段 short/int32/short/short。
pub(super) fn field_info_body_v4(alias: &str, number_format: &[u8]) -> Vec<u8> {
    let mut bytes = 4_u16.to_le_bytes().to_vec();
    bytes.extend(0xFFFF_u16.to_le_bytes()); // -0x16（可见性候选）
    bytes.extend(0_u16.to_le_bytes()); // -0x14（版本 >1）
    bytes.extend(string_bytes(alias));
    bytes.extend_from_slice(number_format);
    bytes.extend((-1_i16).to_le_bytes()); // -0x18（版本 >2）
    bytes.extend((-1_i32).to_le_bytes()); // -0x1c
    bytes.extend(0_i16.to_le_bytes()); // -0x8（版本 >3）
    bytes.extend(0_i16.to_le_bytes()); // -0x6
    bytes
}

/// 后继段 +0x154..+0x188 前缀：标量段 + IHyperlink 计数 `hyperlink_count`
/// 及其条目字节 `hyperlink_entries` + IColor 槽字节 `color_slot` + 字符串段。
pub(super) fn successor_prefix(
    hyperlink_count: i32,
    hyperlink_entries: &[u8],
    color_slot: &[u8],
) -> Vec<u8> {
    let mut bytes = string_bytes("BSM"); // +0x154
    bytes.extend(0_f64.to_le_bytes()); // +0x158
    bytes.extend(0_f64.to_le_bytes()); // +0x160
    bytes.extend(0_i16.to_le_bytes()); // +0x168
    bytes.extend(hyperlink_count.to_le_bytes());
    bytes.extend_from_slice(hyperlink_entries);
    bytes.extend_from_slice(color_slot);
    bytes.extend(string_bytes("")); // +0x1a8
    bytes.extend(string_bytes("")); // +0x184
    bytes.extend(0_i32.to_le_bytes()); // +0x188
    bytes
}

/// 最小完整后继段（两计数 0 形态），循环完整消费即停止。
pub(super) fn successor_minimal() -> Vec<u8> {
    let mut bytes = successor_prefix(0, b"", &[0_u8; 16]);
    bytes.extend(0_i32.to_le_bytes()); // FieldInfo 计数 0
    bytes
}

/// SimpleLineSymbol 体（版本 1）：颜色槽为 RgbColor 新对象（键 61）+ 标量段。
pub(super) fn simple_line_symbol_body_with_rgb() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    push_entry_header(&mut bytes, &RGB_COLOR_CLASS_ID, 61);
    bytes.extend(rgb_color_body(0));
    bytes.extend(2.5_f64.to_le_bytes()); // 宽度候选
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}
