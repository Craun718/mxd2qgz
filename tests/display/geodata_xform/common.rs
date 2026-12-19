//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::objects::geodata_xform::RPC_XFORM_CLASS_ID;

pub(super) use mxd2qgz::objects::geodata_xform::{
    ADJUST_XFORM_CLASS_ID, APPROXIMATION_XFORM_CLASS_ID, COMPOSITE_XFORM_CLASS_ID,
    COORDINATE_XFORM_CLASS_ID, GCS_SHIFT_XFORM_CLASS_ID, GeodataXformBody10_1,
    IDENTITY_XFORM_CLASS_ID, POLYNOMIAL_XFORM_CLASS_ID, read_geodata_xform_slot_10_1,
};

pub(super) use mxd2qgz::storage::object_refs::{ObjectEntry10_1, RefTable10_1};

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) const DOUBLE_ARRAY: [u8; 16] = [
    0xa7, 0x6c, 0xc0, 0x60, 0x9e, 0xe0, 0xd2, 0x11, 0x9f, 0x7b, 0, 0xc0, 0x4f, 0x8e, 0xce, 0x27,
];

pub(super) fn header(bytes: &mut Vec<u8>, class: [u8; 16], key: u32) {
    bytes.extend(class);
    bytes.extend(key.to_le_bytes());
}
