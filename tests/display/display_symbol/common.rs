//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::objects::display_color::{
    CMYK_COLOR_CLASS_ID, ColorSlot10_1, RGB_COLOR_CLASS_ID, read_color_slot_10_1,
};

pub(super) use mxd2qgz::objects::display_symbol::{
    MAX_SYMBOL_NESTING_DEPTH, SIMPLE_FILL_SYMBOL_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID,
    SIMPLE_MARKER_SYMBOL_CLASS_ID, SimpleMarkerSymbolStop10_1, SymbolStop10_1,
    read_cartographic_line_symbol_body_10_1, read_display_symbol_slot_10_1,
    read_hash_line_symbol_body_10_1, read_marker_line_symbol_body_10_1,
    read_simple_fill_symbol_body_10_1, read_simple_line_symbol_body_10_1,
};

pub(super) use mxd2qgz::storage::object_refs::RefTable10_1;

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) use std::io::ErrorKind;

pub(super) use mxd2qgz::objects::display_symbol::{
    DecorationSlot10_1, GRADIENT_FILL_SYMBOL_CLASS_ID, LINE_DECORATION_CLASS_ID,
    SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID, StdFontSlot10_1, StdPictureSlot10_1,
    SymbolSlotFull10_1, TEMPLATE_CLASS_ID, read_arrow_marker_symbol_body_10_1,
    read_character_marker_symbol_body_10_1, read_dot_density_fill_symbol_body_10_1,
    read_gradient_fill_symbol_body_10_1, read_line_decoration_body_10_1,
    read_line_fill_symbol_body_10_1, read_marker_fill_symbol_body_10_1,
    read_multi_layer_fill_symbol_body_10_1, read_multi_layer_line_symbol_body_10_1,
    read_multi_layer_marker_symbol_body_10_1, read_picture_line_symbol_body_10_1,
    read_picture_marker_symbol_body_10_1, read_simple_line_decoration_element_body_10_1,
    read_symbol_slot_full_10_1, read_template_body_10_1,
};

/// 追加对象条目头（16 字节类标识 + 4 字节键）。
pub(super) fn push_entry(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

/// 追加 16 字节空标记。
pub(super) fn push_null(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

/// RgbColor 体（版本 1/1，flag==0）。
pub(super) fn rgb_color_body() -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(0);
    for value in [1.0_f64, 2.0, 3.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(0);
    bytes.push(0xFF);
    bytes
}

/// SimpleMarkerSymbol 体（版本 1 最小形）：颜色双槽空标记 + 标量段。
pub(super) fn sms_body_v1() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    push_null(&mut bytes); // 主色
    bytes.extend(6.0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    for value in [0.0_f64; 3] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(1);
    bytes.extend(1.0_f64.to_le_bytes());
    push_null(&mut bytes); // 轮廓色
    bytes
}

/// CmykColor 体（版本 4，无串分支）。
pub(super) fn cmyk_color_body() -> Vec<u8> {
    let mut bytes = 4_u16.to_le_bytes().to_vec();
    bytes.push(0); // byte → this-0x10
    bytes.push(0); // 标志 0：无串段
    bytes.extend(0x0302_0100_u32.to_le_bytes());
    bytes.push(0x21);
    bytes.push(0x43);
    bytes
}

/// 追加 4 字节计数（int32 LE）。
pub(super) fn push_count(bytes: &mut Vec<u8>, count: i32) {
    bytes.extend(count.to_le_bytes());
}

/// 追加 String（原生 4 字节长度[含终止零] + UTF-16LE 数据 + 终止零）。
pub(super) fn push_string(bytes: &mut Vec<u8>, text: &str) {
    let raw: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    bytes.extend(((raw.len() + 2) as u32).to_le_bytes());
    bytes.extend_from_slice(&raw);
    bytes.extend_from_slice(&[0, 0]);
}

/// StdFont 体（ole_font 轮样本首例形态）：版本 1 + charset 134 + flags 0 +
/// weight 400 + 字号 120000 + 名字 4 字节（GBK「宋体」）。
pub(super) fn std_font_body() -> Vec<u8> {
    [
        0x01, 0x86, 0x00, 0x00, 0x90, 0x01, 0xc0, 0xd4, 0x01, 0x00, 0x04, 0xcb, 0xce, 0xcc, 0xe5,
    ]
    .to_vec()
}

/// StdPicture 体（空图合法形态）：魔数 0x746c + 第二字 0 + 声明 0。
pub(super) fn std_picture_body() -> Vec<u8> {
    let mut bytes = 0x746c_u16.to_le_bytes().to_vec();
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes
}

pub(super) fn chart_symbol_prefix(class_id: &[u8; 16], fields: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, class_id, 10);
    bytes.extend(1_u16.to_le_bytes());
    for value in [1.25_f64, 2.5, 3.75, 4.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(1);
    bytes.extend(5.5_f64.to_le_bytes());
    bytes.extend(fields);
    bytes
}
