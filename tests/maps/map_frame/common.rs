//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::maps::map_object::MAP_CLASS_ID;

pub(super) use mxd2qgz::maps::page_layout_prefix::{
    MAP_FRAME_CLASS_ID, read_page_layout_map_frame_10_1,
};

pub(super) use mxd2qgz::storage::object_refs::{ObjectEntry10_1, RefTable10_1};

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) fn wrap(body: &[u8]) -> Vec<u8> {
    let mut bytes = ((20 + body.len()) as u32).to_le_bytes().to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(MAP_FRAME_CLASS_ID);
    bytes.extend(43_u32.to_le_bytes());
    bytes.extend(body);
    bytes
}

pub(super) fn frame_body(version: i16) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(42_u32.to_le_bytes());
    if version < 4 {
        bytes.extend(3_u32.to_le_bytes());
        bytes.extend(500_f64.to_le_bytes());
        bytes.extend([0; 16]);
    }
    if version < 2 {
        bytes.extend([0; 16]);
        bytes.extend(9_u16.to_le_bytes());
        bytes.extend(10_u16.to_le_bytes());
        bytes.extend([0; 16]);
    }
    bytes.extend([0; 8]); // 两个空集合
    bytes.extend(2_u16.to_le_bytes()); // BaseFrameElement
    bytes.extend(3_u16.to_le_bytes()); // 几何基类
    bytes.extend([0; 16]);
    bytes.extend(0x1020_3040_u32.to_le_bytes());
    bytes.extend(0x5060_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes()); // ElementProperties
    for _ in 0..2 {
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0; 4 + 16]); // 旧式 CustomProperty
    bytes.extend([0; 32]); // IBorder + IBackground
    bytes.extend(0xffff_u16.to_le_bytes());
    bytes.extend([0; 16]); // IShadow
    if version == 3 {
        bytes.extend([0; 16]); // IMapFrame
        bytes.extend(0xffff_0001_u32.to_le_bytes());
        bytes.extend(1000_f64.to_le_bytes());
        bytes.extend(7_u32.to_le_bytes());
        bytes.extend([0; 16]); // IFeatureLayer
    }
    bytes
}
