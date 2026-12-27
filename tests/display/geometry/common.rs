//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::objects::envelope::SpatialReferenceEntry10_1;

pub(super) use mxd2qgz::objects::geometry::{
    GeometryBody10_1, MULTIPOINT_CLASS_ID, MultipointBody10_1, MultipointRecord10_1,
    POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID, PointBody10_1, PointRecord10_1,
    PolylineBody10_1, read_geometry_body_10_1, read_geometry_body_of_class_10_1,
    read_multipoint_body_10_1, read_point_body_10_1, read_polygon_body_10_1,
    read_polyline_body_10_1,
};

pub(super) use mxd2qgz::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;

pub(super) use mxd2qgz::storage::object_refs::RefTable10_1;

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) use std::io::ErrorKind;

/// 样本键 1618（/Maps:0x18724）记录块的 80 字节字节形态：类型 3、包络
/// (37398133.4893, 2528216.1470, 37398162.2060, 2528216.1470)、路径数 1、
/// 点数 2、路径起始 `[0]`、2 个二维点（辅助观察镜像）。
pub(super) const SAMPLE_RECORD_KEY_1618: [u8; 80] = [
    0x03, 0x00, 0x00, 0x00, 0x07, 0x2a, 0xea, 0xab, 0x33, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12,
    0xec, 0x49, 0x43, 0x41, 0x40, 0xf1, 0xa5, 0x91, 0x34, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12,
    0xec, 0x49, 0x43, 0x41, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x07, 0x2a, 0xea, 0xab, 0x33, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12, 0xec, 0x49, 0x43, 0x41,
    0x40, 0xf1, 0xa5, 0x91, 0x34, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12, 0xec, 0x49, 0x43, 0x41,
];

/// 版本 short + 声明长度 + 记录字节块 + 16 字节全零空标记（版本 2 的
/// LoadObject ISpatialReference 空引用，样本 16/16 形态）。
pub(super) fn sample_shaped_body() -> Vec<u8> {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend((SAMPLE_RECORD_KEY_1618.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RECORD_KEY_1618);
    bytes.extend_from_slice(&[0_u8; 16]);
    bytes
}

/// 记录布局常量（44 + 路径数×4 + 点数×16）下的合成记录。
pub(super) fn record_bytes(
    kind: u32,
    envelope: &[f64; 4],
    starts: &[u32],
    points: &[[f64; 2]],
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    for value in envelope {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend((starts.len() as u32).to_le_bytes());
    bytes.extend((points.len() as u32).to_le_bytes());
    for start in starts {
        bytes.extend(start.to_le_bytes());
    }
    for [x, y] in points {
        bytes.extend(x.to_le_bytes());
        bytes.extend(y.to_le_bytes());
    }
    bytes
}

/// 版本 short + 声明长度 + 记录 + 附加尾段的完整对象体。
pub(super) fn body_with(version: u16, record: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend((record.len() as u32).to_le_bytes());
    bytes.extend_from_slice(record);
    bytes.extend_from_slice(tail);
    bytes
}

/// 合成包络坐标（次序关系与样本一致：d0 ≤ d2、d1 ≤ d3）。
pub(super) const COORDS: [f64; 4] = [10.0, 20.0, 30.0, 40.0];

/// 两个合成点（落在包络角上，与样本「包络即点的包络」形态一致）。
pub(super) const POINTS: [[f64; 2]; 2] = [[10.0, 20.0], [30.0, 40.0]];

/// 追加嵌套对象条目头（16 字节类标识 + 4 字节键；回引与新对象同构）。
pub(super) fn push_entry_header(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

/// 版本 1 布局的最小合法 PCS 对象体（与 tests/envelope.rs 同形）。
pub(super) fn minimal_pcs_body(wkt: &str) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend((wkt.len() as u32).to_le_bytes());
    bytes.extend(wkt.as_bytes());
    bytes
}

pub(super) fn register_pcs(table: &mut RefTable10_1, key: u32) {
    let mut header = Vec::new();
    push_entry_header(&mut header, &PROJECTED_COORDINATE_SYSTEM_CLASS_ID, key);
    mxd2qgz::storage::object_refs::read_object_entry_10_1(&mut Reader::new(&header), table)
        .unwrap();
}

/// 从记录块内按布局读取一个小端 double（期望值与输入字节同源，保证按位相等）。
pub(super) fn record_f64(record: &[u8; 80], byte_offset: usize) -> f64 {
    f64::from_le_bytes(record[byte_offset..byte_offset + 8].try_into().unwrap())
}

/// 构造 Polyline/Polygon 共享布局的记录字节（类型 + 包络 + 路径/环数 + 点数 +
/// 起始数组 + 点集），期望值与输入同源（按位相等）。
pub(super) fn shape_record_bytes(
    kind: u32,
    envelope: &[f64; 4],
    starts: &[u32],
    points: &[[f64; 2]],
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    for value in envelope {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend((starts.len() as u32).to_le_bytes());
    bytes.extend((points.len() as u32).to_le_bytes());
    for start in starts {
        bytes.extend(start.to_le_bytes());
    }
    for [x, y] in points {
        bytes.extend(x.to_le_bytes());
        bytes.extend(y.to_le_bytes());
    }
    bytes
}

/// 构造 Point 记录字节（类型字 + X + Y + 可选 Z/M/ID）。
pub(super) fn point_record_bytes(
    kind: u32,
    x: f64,
    y: f64,
    z: Option<f64>,
    m: Option<f64>,
    id: Option<u32>,
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    bytes.extend(x.to_le_bytes());
    bytes.extend(y.to_le_bytes());
    // 段序：Z → M → ID（ID 仅低字节 0x34 变体的 0x10000000 位可达）。
    if let Some(value) = z {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = m {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = id {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

/// 构造 Multipoint 单点型记录字节（类型字 + X + Y + 可选 Z/M/ID）。
pub(super) fn multipoint_single_record_bytes(
    kind: u32,
    x: f64,
    y: f64,
    z: Option<f64>,
    m: Option<f64>,
    id: Option<u32>,
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    bytes.extend(x.to_le_bytes());
    bytes.extend(y.to_le_bytes());
    if let Some(value) = z {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = m {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = id {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

/// 构造 Multipoint 多点型记录字节（类型字 + 包络 + 点数 + 点集 + 段序
/// Z → M → ID）。
pub(super) fn multipoint_multi_record_bytes(
    kind: u32,
    envelope: &[f64; 4],
    points: &[[f64; 2]],
    z: Option<([f64; 2], &[f64])>,
    m: Option<([f64; 2], &[f64])>,
    ids: Option<&[u32]>,
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    for value in envelope {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend((points.len() as u32).to_le_bytes());
    for [x, y] in points {
        bytes.extend(x.to_le_bytes());
        bytes.extend(y.to_le_bytes());
    }
    if let Some((range, values)) = z {
        bytes.extend(range[0].to_le_bytes());
        bytes.extend(range[1].to_le_bytes());
        for value in values {
            bytes.extend(value.to_le_bytes());
        }
    }
    if let Some((range, values)) = m {
        bytes.extend(range[0].to_le_bytes());
        bytes.extend(range[1].to_le_bytes());
        for value in values {
            bytes.extend(value.to_le_bytes());
        }
    }
    if let Some(values) = ids {
        for value in values {
            bytes.extend(value.to_le_bytes());
        }
    }
    bytes
}
