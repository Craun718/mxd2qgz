//! 栅格图层名称条目的波段名与索引提取。
//!
//! 数据源的波段列表与分级、唯一值渲染器的波段字段定位共用同一提取规则：
//! 名称优先取读取器已对位的 `BandByName` 名称，索引优先取旧体选择子携带的单个索引。

use crate::layers::raster_layer::{RasterLayerName10_1, RasterLayerPrefix10_1};
use crate::mapping::raster_style_projection::RasterBandLookup;
use crate::storage::object_refs::ObjectEntry10_1;

/// 栅格名称条目中读取器已对位的 `(BandByName 名称, 波段索引)`。
///
/// 名称取 `RasterBandName10_1::band_lookup_name()`，否则取回引缓存中的波段名；
/// 索引优先取旧体选择子携带的单个索引，其次取波段集合数组，最后取回引缓存。
pub(crate) fn raster_band_parts(name: &RasterLayerName10_1) -> (Option<&str>, Option<&[i32]>) {
    use crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1 as Entry;

    let band_name = match name.body.as_ref() {
        Some(Entry::Band(band)) => Some(band.band_lookup_name()),
        _ => name
            .source_reference
            .as_ref()
            .and_then(|source| source.band_name.as_deref()),
    };
    let band_indices: Option<&[i32]> =
        if let Some(index) = name.legacy.as_ref().and_then(|(_, index)| index.as_ref()) {
            Some(std::slice::from_ref(index))
        } else {
            match name.body.as_ref() {
                Some(Entry::BandCollection(collection)) => collection
                    .array
                    .as_ref()
                    .map(|(_, values)| values.as_slice()),
                _ => name
                    .source_reference
                    .as_ref()
                    .and_then(|source| source.band_indices.as_deref()),
            }
        };
    (band_name, band_indices)
}

/// 渲染器波段字段定位用的 `(BandByName 名称, 零基索引)`；只在名称与单个索引
/// 同时已知时给出，供分级与唯一值渲染器按名称匹配。
pub(crate) fn band_lookups(prefix: &RasterLayerPrefix10_1) -> Vec<RasterBandLookup<'_>> {
    prefix
        .names
        .iter()
        .filter(|name| name.entry != ObjectEntry10_1::Null)
        .filter_map(|name| {
            let (band_name, band_indices) = raster_band_parts(name);
            Some((band_name?, *band_indices?.first()?))
        })
        .collect()
}
