//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::objects::display_color::{
    ColorBody10_1, ColorSlot10_1, RGB_COLOR_CLASS_ID,
};

pub(super) use mxd2qgz::objects::display_symbol::{
    SIMPLE_FILL_SYMBOL_CLASS_ID, SymbolSlotFull10_1,
};

pub(super) use mxd2qgz::objects::element_body::{
    CustomProperty10_1, FontSlot10_1, GeometrySlot10_1, LINE_ELEMENT_CLASS_ID,
    MARKER_ELEMENT_CLASS_ID, NestedEntry10_1, PointSlot10_1, TEXT_ELEMENT_CLASS_ID,
    TEXT_SYMBOL_CLASS_ID, read_element_body_of_class_10_1, read_line_element_body_10_1,
    read_marker_element_body_10_1, read_text_element_body_10_1, read_text_symbol_body_10_1,
};

pub(super) use mxd2qgz::objects::geometry::{
    MULTIPOINT_CLASS_ID, POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID,
};

pub(super) use mxd2qgz::objects::property_set::PropertyValue10_1;

pub(super) use mxd2qgz::storage::object_refs::RefTable10_1;

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) use std::io::ErrorKind;

/// AfCore String::Write 布局：u32 字节长度前缀（含终止零）+ UTF-16LE。
pub(super) fn encoded(text: &str) -> Vec<u8> {
    let payload: Vec<_> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

/// Variant 值：u16 VARTYPE + 载荷。
pub(super) fn value_bytes(value_type: u16, payload: &[u8]) -> Vec<u8> {
    value_type
        .to_le_bytes()
        .into_iter()
        .chain(payload.iter().copied())
        .collect()
}

/// 16 字节对象头：类标识 + 键。
pub(super) fn entry(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

/// 16 字节空标记。
pub(super) fn null_entry() -> Vec<u8> {
    [0_u8; 16].to_vec()
}

/// RgbColor 体（flag 0 分支，31 字节）：双版本 1 + flag 0 + 3 double + 2 字节。
pub(super) fn rgb_body(doubles: [f64; 3]) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(0);
    for value in doubles {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(0);
    bytes.push(0);
    bytes
}

/// ElementProperties 前缀（版本 6 路径，样本形态）：双 String + VT_EMPTY +
/// int16 + double + int32。
pub(super) fn ep_prefix(version: u16) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend(encoded(""));
    bytes.extend(encoded("文本"));
    if version < 2 {
        bytes.extend(0_i32.to_le_bytes());
    }
    if version < 4 {
        // LoadObject 槽位：本组装器统一附加空标记（回引/新对象场景见
        // element_properties_custom_property_slot_stop）。
        bytes.extend(null_entry());
        return bytes;
    }
    bytes.extend(value_bytes(0, &[]));
    if version > 2 {
        bytes.extend(0xffff_u16.to_le_bytes());
    }
    if version > 4 {
        bytes.extend(5393_f64.to_le_bytes());
    }
    if version > 5 {
        bytes.extend(6_i32.to_le_bytes());
    }
    bytes
}

/// TextSymbol 体前缀（版本 4 路径，样本形态）：字段 1..=13，随后由调用者按
/// 需附加 ISymbol #2 槽位。
pub(super) fn ts_prefix(version: u16) -> Vec<u8> {
    // 本函数返回不含槽位的版本骨架（字段 1），IColor #1 槽位由组装函数附加。
    version.to_le_bytes().to_vec()
}

/// 构造样本形态的完整 TextElement 体（到 TextSymbol 的 ISymbol #2 新对象为
/// 止）——字段序与仓库样本键 1613 @`0x18551` 逐字节同构（值可不同）。
pub(super) fn sample_shaped_te_body() -> Vec<u8> {
    let mut bytes = 8_u16.to_le_bytes().to_vec(); // TE 版本 8
    bytes.extend(ep_prefix(6)); // EP 版本 6：名称空、类型「文本」、VT_EMPTY、FFFF、5393.0、6
    bytes.extend(encoded("T35")); // 文本
    bytes.extend(1_i32.to_le_bytes()); // 布尔 int32
    // ITextSymbol 槽：TextSymbol 新对象（键 1614 形态）
    bytes.extend(entry(&TEXT_SYMBOL_CLASS_ID, 1614));
    // TextSymbol 体（版本 4）
    bytes.extend(ts_prefix(4));
    // 字段 2：IColor #1 = RgbColor 新对象
    bytes.extend(entry(&RGB_COLOR_CLASS_ID, 1615));
    bytes.extend(rgb_body([
        56.547_017_615_341_03,
        76.899_433_471_346_26,
        68.103_444_271_380_82,
    ]));
    // 字段 3..6：int32 ×3、byte ×2、double ×3、int32 ×2
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    for value in [0.0_f64; 3] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    // 字段 7：IColor #2 = RgbColor 新对象（全 0）
    bytes.extend(entry(&RGB_COLOR_CLASS_ID, 1616));
    bytes.extend(rgb_body([0.0; 3]));
    // 字段 8：double ×2、int32 ×2、double ×3、byte、double、int32、double、byte
    bytes.extend(0_f64.to_le_bytes());
    bytes.extend(0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_f64.to_le_bytes());
    bytes.extend(100_f64.to_le_bytes());
    bytes.extend(100_f64.to_le_bytes());
    bytes.push(1);
    bytes.extend(0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(90_f64.to_le_bytes());
    bytes.push(1);
    // 字段 9：16 字节原样 GUID（样本 = TextSymbol 自身 CLSID）
    bytes.extend(TEXT_SYMBOL_CLASS_ID);
    // 字段 10：ITextBackground 空标记；字段 11：ISymbol #1 空标记
    bytes.extend(null_entry());
    bytes.extend(null_entry());
    // 字段 12：String（与外层文本相同）；字段 13：double、int32、double
    bytes.extend(encoded("T35"));
    bytes.extend(8_f64.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(1.5_f64.to_le_bytes());
    // 字段 14：ISymbol #2 = 未知类新对象（停止点）。接线轮起样本真实类
    // {7914E603}（SimpleFillSymbol）已闭合并整体解析——见
    // text_element_parses_sample_shaped_symbol2_simple_fill_symbol；本函数
    // 用合成未知类固定「体恰在符号槽 #2 头起点停止」的既有分段语义。
    bytes.extend(entry(&UNCLOSED_SYMBOL_CLASS_ID, 1593));
    bytes
}

/// 合成的未闭合符号类（区别于样本真实类 {7914E603}）。
pub(super) const UNCLOSED_SYMBOL_CLASS_ID: [u8; 16] = [0x61; 16];

/// SimpleFillSymbol 体（版本 1，样本真实类 {7914E603} 的接线形态）：
/// 轮廓槽空标记 + 填充色 RgbColor（键 1600）+ int32 ×3。
pub(super) fn simple_fill_symbol_body() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(null_entry()); // ISymbol 轮廓槽
    bytes.extend(entry(&RGB_COLOR_CLASS_ID, 1600));
    bytes.extend(rgb_body([1.0, 2.0, 3.0]));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// 样本形态 TextElement 体 + ISymbol #2 = SimpleFillSymbol 新对象（接线轮
/// 闭合后的推进形态）：符号 #2 体整体解析后 TextSymbol 继续到 IFontDisp
/// 空标记与版本门尾段，TextElement 继续到几何槽与尾段。
pub(super) fn sample_shaped_te_body_with_fill_symbol() -> Vec<u8> {
    let mut bytes = sample_shaped_te_body_with_symbol2_header();
    // ISymbol #2：SimpleFillSymbol 新对象（键 1593，样本键形态）
    bytes.extend(entry(&SIMPLE_FILL_SYMBOL_CLASS_ID, 1593));
    bytes.extend(simple_fill_symbol_body());
    // TextSymbol 字段 15：IFontDisp 空标记；字段 16：版本门尾段（4 = 2+16+2）
    bytes.extend(null_entry());
    bytes.extend(0x8601_u16.to_le_bytes());
    bytes.extend(TEXT_SYMBOL_CLASS_ID);
    bytes.extend(0xf264_u16.to_le_bytes());
    // TextElement 字段 6：IGeometry 空标记；字段 7：版本 >2/>3 的双 int32
    bytes.extend(null_entry());
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend((-1_i32).to_le_bytes());
    bytes
}

/// sample_shaped_te_body 去掉 ISymbol #2 头之后的公共前缀（用于接线形态）。
pub(super) fn sample_shaped_te_body_with_symbol2_header() -> Vec<u8> {
    let body = sample_shaped_te_body();
    // 末尾 20 字节为 ISymbol #2 对象头（未知类合成形态），截去。
    body[..body.len() - 20].to_vec()
}
