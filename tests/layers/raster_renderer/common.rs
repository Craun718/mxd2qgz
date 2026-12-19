//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::layers::raster_renderer::{
    RASTER_RGB_RENDERER_CLASS_ID, RasterRendererPrefix10_1, RasterRendererSharedLayout10_1,
    read_raster_renderer_slot_prefix_10_1,
};

pub(super) use mxd2qgz::objects::display_color::{ColorSlot10_1, RGB_COLOR_CLASS_ID};

pub(super) use mxd2qgz::storage::object_refs::RefTable10_1;

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) fn rgb(version: i32) -> (Vec<u8>, usize, usize) {
    let mut bytes = RASTER_RGB_RENDERER_CLASS_ID.to_vec();
    bytes.extend(71_u32.to_le_bytes());
    bytes.extend(version.to_le_bytes());
    for band in [2_i32, 1, 0] {
        bytes.extend(band.to_le_bytes());
    }
    bytes.extend([0x73; 0x930]);
    bytes.push(0xd1);
    bytes.extend(8_i32.to_le_bytes());
    bytes.extend(1.5_f64.to_le_bytes());
    bytes.extend(123_i32.to_le_bytes());
    bytes.extend((-42_i32).to_le_bytes());
    for i in 1..=8 {
        bytes.extend(f64::from(i).to_le_bytes());
    }
    let color_offset = bytes.len();
    bytes.extend(RGB_COLOR_CLASS_ID);
    bytes.extend(72_u32.to_le_bytes());
    bytes.extend([1, 0, 1, 0, 1, 0x01, 0x02, 0x03, 0x04, 0x4a, 0x4b]);
    bytes.extend(RGB_COLOR_CLASS_ID);
    bytes.extend(72_u32.to_le_bytes());
    let shared_offset = bytes.len();
    bytes.extend(1_i32.to_le_bytes()); // 旧共用体不含 RasterIO。
    for value in [15_i32, 5, 17, 18] {
        bytes.extend(value.to_le_bytes());
    }
    if version >= 2 {
        bytes.extend((-1_i32).to_le_bytes());
    }
    if version >= 3 {
        bytes.extend(90_i32.to_le_bytes());
    }
    (bytes, color_offset, shared_offset)
}

pub(super) fn record(bytes: &mut Vec<u8>, tag: i32, value: &[u8]) {
    bytes.extend(tag.to_le_bytes());
    bytes.extend((value.len() as i32).to_le_bytes());
    bytes.extend(value);
}

pub(super) fn tagged_rgb_filter_prefix() -> Vec<u8> {
    use mxd2qgz::layers::raster_renderer::PANSHARPENING_FILTER_CLASS_ID;

    let mut bytes = RASTER_RGB_RENDERER_CLASS_ID.to_vec();
    bytes.extend(71_u32.to_le_bytes());
    bytes.extend(4_i32.to_le_bytes());
    record(&mut bytes, 0x00ff_00ff, &[]);
    for (tag, width) in (1..=11).zip([4, 4, 4, 0x930, 1, 4, 8, 4, 4, 32, 2]) {
        record(&mut bytes, tag, &vec![0; width]);
    }
    for (tag, class_id) in [(12_i32, [0; 16]), (18, PANSHARPENING_FILTER_CLASS_ID)] {
        bytes.extend(tag.to_le_bytes());
        bytes.extend((-1_i32).to_le_bytes());
        bytes.extend(class_id);
    }
    bytes.extend(1_i32.to_le_bytes());
    bytes
}

pub(super) fn finish_tagged_rgb_filter(bytes: &mut Vec<u8>) {
    bytes.extend(3_i32.to_le_bytes());
    for weight in [0.125_f64, 0.25, 0.5, 0.75] {
        bytes.extend(weight.to_le_bytes());
    }
    record(bytes, 19, &63_i32.to_le_bytes());
    bytes.extend([0xff; 8]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]); // 共用体 v1。
}
