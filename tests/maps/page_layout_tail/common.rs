//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::{
    maps::{mxd_maps::parse_mxd_streams_10_1, page_layout_tail::read_page_layout_tail_10_1},
    storage::object_refs::{ObjectEntry10_1, RefTable10_1},
    stream::reader::Reader,
};

pub(super) use std::io::Read;

pub(super) fn layout_tail(version: u16, n: u32) -> Vec<u8> {
    let page_class = [
        0x6f, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73,
        0x2a,
    ];
    let mut bytes = page_class.to_vec();
    bytes.extend(9u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(12u32.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(1u16.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(8.5f64.to_le_bytes());
    bytes.extend(11.0f64.to_le_bytes());
    bytes.extend([0; 32 + 4 + 3 * 16]); // 可打印范围、两个 short 和 Page 的三个对象槽。
    bytes.extend([0; 4 * 16]); // 标尺、网格和两组辅助线。
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(0.2f64.to_le_bytes());
    bytes.extend([0; 8]); // 两组 GUID 数量。
    bytes.extend([0; 16 + 8 + 64]); // Map、short×4、视图和版面范围。
    for (first, size) in [
        (2, 8),
        (3, 2),
        (4, 8),
        (5, 2),
        (6, 4),
        (8, 2),
        (9, 4),
        (10, 4),
        (11, 8),
    ] {
        if version >= first {
            bytes.resize(bytes.len() + size, 0);
        }
    }
    if matches!(version, 12 | 13) {
        bytes.extend([0; 16]);
    }
    if version >= 13 {
        bytes.extend([0; 4]);
        bytes.extend(n.to_le_bytes());
        for value in 0..n {
            bytes.extend(value.to_le_bytes());
        }
    }
    if version >= 15 {
        for _ in 0..n {
            bytes.extend([0; 16]); // 空锚定范围。
            bytes.extend(1.0f64.to_le_bytes());
        }
    }
    bytes
}

pub(super) fn complete_layout_map_v18() -> Vec<u8> {
    let mut map = 18_u16.to_le_bytes().to_vec();
    map.extend([2, 0, 0, 0, 0, 0].repeat(2));
    map.extend([0; 16 + 8]); // 空空间参考及两组图层。
    map.extend((-1_i32).to_le_bytes());
    map.extend([0; 16 + 4 + 32 + 8 + 16 + 4]);
    map.extend(0xffff_u16.to_le_bytes());
    map.extend([0; 2 + 8 + 2 + 4 + 16 + 12 + 32]);
    map.extend([0; 2 + 16 + 2 + 16 + 2 + 2 + 8]);
    map.extend([0; 4 + 4 + 2 + 8 + 4 + 8 + 2 + 16]);
    map
}
