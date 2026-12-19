//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::layers::layer_list::{
    BodyBoundBasis, COMPOSITE_GRAPHICS_LAYER_CLASS_ID, FEATURE_LAYER_CLASS_ID,
    GROUP_LAYER_CLASS_ID, LayerBodyPrefix10_1, LayerEntryObject, LayerListStop,
    read_layer_list_10_1,
};

pub(super) use mxd2qgz::maps::map_object::{
    ILLUMINATION_PROPS_CLASS_ID, MAP_CLASS_ID, MapSuffixStop, read_map_prefix_10_1,
    read_map_suffix_10_1,
};

pub(super) use mxd2qgz::objects::spatial_reference::{
    PROJECTED_COORDINATE_SYSTEM_CLASS_ID, ProjectedCoordinateSystem10_1,
};

pub(super) use mxd2qgz::storage::object_refs::{ObjectEntry10_1, RefTable10_1};

pub(super) use mxd2qgz::storage::object_stream::{ObjectHeader, read_header_10_1};

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) use std::io::ErrorKind;

/// 样本记载的 Map 架构版本（`/Maps:0x18`）。
pub(super) const SAMPLE_VERSION: u16 = 51;

/// 样本首个 PCS 对象键（`/Maps:0x30` 键 30）。
pub(super) const SAMPLE_PCS_KEY: u32 = 0x1e;

/// 样本记载的 7 个域 double（语义未确认，按证据文档原样引用）。
pub(super) const SAMPLE_SEVEN_DOUBLES: [f64; 7] = [
    31876800.0,
    -10002100.0,
    450265407.00157917,
    -100000.0,
    10000.0,
    -100000.0,
    10000.0,
];

/// 样本记载的 3 个尾随 double。
pub(super) const SAMPLE_THREE_DOUBLES: [f64; 3] = [0.001, 0.001, 0.001];

/// AfCore String::Write 布局的合法输入：u32 字节长度前缀 + 含终止零的 UTF-16LE。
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

/// 追加版本 >2 分支的域字符串块（4 组长度前缀字符串 + 1 字节垂向标志）。
pub(super) fn push_domain_block(bytes: &mut Vec<u8>, strings: &[&[u8]], vertical_flag: u8) {
    assert_eq!(strings.len(), 4);
    for string in strings {
        bytes.extend((string.len() as u32).to_le_bytes());
        bytes.extend(*string);
    }
    bytes.push(vertical_flag);
}

/// 追加版本 >=4 分支的 2 字节标志与 7 个 double。
pub(super) fn push_precision_block(bytes: &mut Vec<u8>, flags: u16, doubles: &[f64; 7]) {
    bytes.extend(flags.to_le_bytes());
    for value in doubles {
        bytes.extend(value.to_le_bytes());
    }
}

/// 追加版本 >=5 分支的 3 个尾随 double。
pub(super) fn push_trailing_doubles(bytes: &mut Vec<u8>, doubles: &[f64; 3]) {
    for value in doubles {
        bytes.extend(value.to_le_bytes());
    }
}

/// 样本布局（版本 6）的 PCS 对象体：4 个空域字符串、垂向标志 0、标志
/// 0x0001、样本记载的 7+3 个 double；字节布局与 tests/spatial_reference.rs
/// 的合成体一致（集成测试无法互相引用，此处按同一证据独立构造）。
pub(super) fn sample_pcs_body(wkt: &str) -> Vec<u8> {
    let mut bytes = (6_u16).to_le_bytes().to_vec();
    bytes.extend((wkt.len() as u32).to_le_bytes());
    bytes.extend(wkt.as_bytes());
    push_domain_block(&mut bytes, &[b"", b"", b"", b""], 0x00);
    push_precision_block(&mut bytes, 0x0001, &SAMPLE_SEVEN_DOUBLES);
    push_trailing_doubles(&mut bytes, &SAMPLE_THREE_DOUBLES);
    bytes
}

/// 与参考样本布局对齐的完整已确认前缀：版本 51 + 「新建数据框」 + 空第二
/// 名称（`/Maps:0x2a` 的 6 字节模式）+ PCS 对象头（键 0x1e）+ 版本 6 PCS
/// 体 + 调用者提供的未知尾部。
pub(super) fn sample_prefix_bytes(wkt: &str, tail: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(SAMPLE_VERSION.to_le_bytes());
    bytes.extend(encoded("新建数据框"));
    bytes.extend(encoded(""));
    bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(SAMPLE_PCS_KEY.to_le_bytes());
    bytes.extend(sample_pcs_body(wkt));
    bytes.extend(tail);
    bytes
}

/// 与参考样本长度一致的 455 字节合成 WKT。
pub(super) fn sample_length_wkt() -> String {
    let prefix = "PROJCS[\"CGCS2000_3_Degree_GK_Zone_37\",";
    let wkt = format!("{prefix}{}]", ".".repeat(455 - prefix.len() - 1));
    assert_eq!(wkt.len(), 455);
    wkt
}

/// 断言嵌套 PCS 解析结果与样本记载逐项一致。
pub(super) fn assert_sample_pcs(spatial_reference: &ProjectedCoordinateSystem10_1) {
    assert_eq!(spatial_reference.save_version, 6);
    assert_eq!(spatial_reference.wkt.len(), 455);
    let domains = spatial_reference.domains.as_ref().unwrap();
    assert_eq!(domains.strings, [vec![], vec![], vec![], vec![]]);
    assert_eq!(domains.vertical_flag, 0);
    let precision = spatial_reference.precision.as_ref().unwrap();
    assert_eq!(precision.flags, 0x0001);
    assert_eq!(precision.doubles, SAMPLE_SEVEN_DOUBLES);
    assert_eq!(
        spatial_reference.trailing_doubles,
        Some(SAMPLE_THREE_DOUBLES)
    );
}

/// 对象头字节：16 字节类标识 + 4 字节键。
pub(super) fn object_header(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

/// 样本条目 1 的 FDOGraphicsLayer 类标识（/Maps:0x27a，键 31；类名归属候选）。
pub(super) fn fdo_graphics_layer_class_id() -> [u8; 16] {
    [
        0x83, 0xef, 0xb2, 0x34, 0xac, 0xf4, 0xd1, 0x11, 0xa2, 0x45, 0x08, 0x00, 0x09, 0xb6, 0xf2,
        0x2b,
    ]
}

/// Map 对象体（样本布局前缀 + 完整后缀链）：返回字节与 WKSEnvelope 起点。
pub(super) fn map_body_with_full_suffix(wkt: &str) -> (Vec<u8>, usize) {
    let mut bytes = sample_prefix_bytes(wkt, b"");
    bytes.extend(0_i32.to_le_bytes()); // 图层列表计数 0
    bytes.extend((-1_i32).to_le_bytes()); // 活动图层索引（样本 -1）
    bytes.extend([0_u8; 16]); // 基本图形层：空标记
    bytes.extend(0_i32.to_le_bytes()); // MapSurround 计数（样本 0）
    let extent_offset = bytes.len();
    for value in [1.5_f64, 2.5, 3.5, 4.5] {
        bytes.extend(value.to_le_bytes()); // WKSEnvelope
    }
    bytes.extend(9_i32.to_le_bytes()); // 两个 int32（第二个用 -3 验证顺序）
    bytes.extend((-3_i32).to_le_bytes());
    bytes.extend([0_u8; 16]); // IEnvelope：空标记
    bytes.extend(0_i32.to_le_bytes()); // 书签计数（样本 0）
    (bytes, extent_offset)
}
