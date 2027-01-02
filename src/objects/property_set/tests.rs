use super::*;

mod raster_and_dispatch;
mod variants_and_arrays;

fn object(bytes: &mut Vec<u8>, class_id: [u8; 16], key: u32) {
    bytes.extend(class_id);
    bytes.extend(key.to_le_bytes());
}
fn variant_array(bytes: &mut Vec<u8>, key: u32, count: u32) {
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(bytes, VAR_ARRAY_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(count.to_le_bytes());
}

// RasterInfo v1 的首批对象槽及固定标量，直到带保留区的 Variant。
fn raster_info_prefix(bytes: &mut Vec<u8>) {
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 4 * 16 + 2 * 8 + 2 * 4]);
}
