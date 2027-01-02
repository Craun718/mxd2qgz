//! 将 ArcMap 10.1 已确认的对象字段映射为中间模型。
//! 流读取和对象登记由 `maps::mxd_maps` 负责，此处只消费已解析的对象。

mod crs;
mod diagnostics;
mod dynamic_text;
mod dynamic_text_document;
mod frame;
mod layer;
mod layout_graphics;
mod layout_groups;
mod layout_legend;
pub mod layout_projection;
mod layout_surrounds;
mod line_symbols;
mod pattern_fills;
mod raster;
mod raster_bands;
pub mod raster_style_projection;
mod source;
pub mod style_projection;
mod symbol_layers;

#[cfg(test)]
pub(crate) use crs::envelope_reference_to_model;
pub(crate) use crs::{MapCoordinates, cache_map_envelope_crs, resolve_map_crs};
pub(crate) use frame::{frame_from_body, preserve_maps_tail};
#[cfg(test)]
pub(crate) use raster::raster_node;
#[cfg(test)]
pub(crate) use source::feature_layer_source;

/// VARIANT_BOOL 位模式 → 模型布尔值；非规范位模式按非零=真处理并返回说明。
///
/// 规范取值仅 0xFFFF（TRUE）与 0x0000（FALSE）；其余位模式的原生比较语义未
/// 取证，按 COM 惯例的非零=真处理，同时把位模式原样写入诊断，不静默吞掉。
fn variant_bool_to_model(raw: u16, what: &str) -> (bool, Option<String>) {
    match raw {
        0xFFFF => (true, None),
        0x0000 => (false, None),
        other => (
            true,
            Some(format!(
                "{what}为非规范 VARIANT_BOOL 位模式 0x{other:04x}，按非零=真处理\
                 （COM 惯例，原生比较语义未取证）"
            )),
        ),
    }
}
