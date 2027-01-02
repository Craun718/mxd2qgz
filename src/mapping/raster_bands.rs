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

/// 渲染器波段字段定位用的 `(BandByName 名称, 零基索引)`；只在名称与单个非负索引
/// 同时已知时给出，供分级与唯一值渲染器按名称匹配。
///
/// 多索引波段集合（`band_indices.len() != 1`）不取首项，避免把集合首项误绑到
/// 单个波段名。若 `RasterBandCollectionName` 直接包装单个 `RasterBandName`
/// 且选择数组为 `[0]`，在原生 `Open` 路径中唯一对应 `Item(0)`，一并给出。
pub(crate) fn band_lookups(prefix: &RasterLayerPrefix10_1) -> Vec<RasterBandLookup<'_>> {
    use crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1 as Entry;

    prefix
        .names
        .iter()
        .filter(|name| name.entry != ObjectEntry10_1::Null)
        .filter_map(|name| {
            let (band_name, band_indices) = raster_band_parts(name);
            let [index] = band_indices? else {
                return None;
            };
            if *index < 0 {
                return None;
            }
            let band_name = band_name.or_else(|| match name.body.as_ref() {
                Some(Entry::BandCollection(collection)) if *index == 0 => {
                    match collection.name.body.as_ref() {
                        Some(Entry::Band(band)) => Some(band.band_lookup_name()),
                        _ => None,
                    }
                }
                _ => None,
            })?;
            Some((band_name, *index))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::band_lookups;
    use crate::layers::raster_dataset_name::{
        RASTER_BAND_COLLECTION_NAME_CLASS_ID, RASTER_BAND_NAME_CLASS_ID,
        RasterBandCollectionName10_1, RasterBandName10_1, RasterBandNameSource10_1,
        RasterDatasetNameEntryBody10_1, RasterDatasetWorkspaceSlot10_1, RasterNameSlot10_1,
    };
    use crate::layers::raster_layer::{RasterLayerName10_1, RasterLayerPrefix10_1};
    use crate::storage::object_refs::{DatasetSource10_1, ObjectEntry10_1};

    fn make_prefix(names: Vec<RasterLayerName10_1>) -> RasterLayerPrefix10_1 {
        RasterLayerPrefix10_1 {
            version: 12,
            first_string: "raster".to_owned(),
            continuation: None,
            names,
            names_stop: None,
            renderer: None,
            renderer_stop: None,
            tail: None,
            tail_stop: None,
        }
    }

    fn make_band(raw_name: &str) -> RasterBandName10_1 {
        RasterBandName10_1 {
            has_version_marker: true,
            strings: [raw_name.to_owned(), String::new(), String::new()],
            selector: 0,
            source: RasterBandNameSource10_1::Workspace(RasterDatasetWorkspaceSlot10_1::Null),
        }
    }

    fn make_band_entry(raw_name: &str, legacy: Option<(i32, Option<i32>)>) -> RasterLayerName10_1 {
        RasterLayerName10_1 {
            entry: ObjectEntry10_1::NewObject {
                class_id: RASTER_BAND_NAME_CLASS_ID,
                key: 1,
            },
            body: Some(RasterDatasetNameEntryBody10_1::Band(Box::new(make_band(
                raw_name,
            )))),
            source_reference: None,
            suffix: None,
            legacy,
        }
    }

    fn make_collection_entry(
        inner: RasterNameSlot10_1,
        indices: Option<Vec<i32>>,
        source_reference: Option<DatasetSource10_1>,
    ) -> RasterLayerName10_1 {
        RasterLayerName10_1 {
            entry: ObjectEntry10_1::NewObject {
                class_id: RASTER_BAND_COLLECTION_NAME_CLASS_ID,
                key: 2,
            },
            body: Some(RasterDatasetNameEntryBody10_1::BandCollection(Box::new(
                RasterBandCollectionName10_1 {
                    version: 1,
                    text: String::new(),
                    name: inner,
                    array_entry: ObjectEntry10_1::Null,
                    array: indices.map(|values| (1, values)),
                },
            ))),
            source_reference,
            suffix: None,
            legacy: None,
        }
    }

    fn source_ref(band_name: Option<&str>, band_indices: Option<&[i32]>) -> DatasetSource10_1 {
        DatasetSource10_1 {
            name: Arc::from("ds"),
            path: None,
            band_name: band_name.map(Arc::from),
            band_indices: band_indices.map(Arc::from),
            workspace_factory: None,
        }
    }

    #[test]
    fn matches_band_with_legacy_single_index_and_strips_prefix() {
        let prefix = make_prefix(vec![make_band_entry(r"dir\Band_2", Some((1, Some(1))))]);
        assert_eq!(band_lookups(&prefix), vec![("Band_2", 1)]);
    }

    #[test]
    fn skips_band_without_legacy_index_and_null_entries() {
        let prefix = make_prefix(vec![
            RasterLayerName10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
                source_reference: Some(source_ref(Some("Band_1"), Some(&[0]))),
                suffix: None,
                legacy: Some((1, Some(0))),
            },
            make_band_entry("Band_1", None),
            make_band_entry("Band_2", Some((0, None))),
        ]);
        assert!(band_lookups(&prefix).is_empty());
    }

    #[test]
    fn rejects_multi_index_and_empty_collections() {
        let empty = make_collection_entry(
            RasterNameSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            Some(vec![]),
            Some(source_ref(Some("Band_1"), None)),
        );
        let multi = make_collection_entry(
            RasterNameSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            Some(vec![2, 0, 1]),
            Some(source_ref(Some("Band_2"), None)),
        );
        let back_ref_multi = RasterLayerName10_1 {
            entry: ObjectEntry10_1::BackReference {
                class_id: RASTER_BAND_COLLECTION_NAME_CLASS_ID,
                key: 9,
            },
            body: None,
            source_reference: Some(source_ref(Some("Band_2"), Some(&[2, 0]))),
            suffix: None,
            legacy: None,
        };
        assert!(band_lookups(&make_prefix(vec![empty, multi, back_ref_multi])).is_empty());
    }

    #[test]
    fn accepts_single_index_back_reference_and_band_wrapped_in_collection() {
        let back_ref_single = RasterLayerName10_1 {
            entry: ObjectEntry10_1::BackReference {
                class_id: RASTER_BAND_COLLECTION_NAME_CLASS_ID,
                key: 10,
            },
            body: None,
            source_reference: Some(source_ref(Some("Band_3"), Some(&[2]))),
            suffix: None,
            legacy: None,
        };
        let wrapped_zero = make_collection_entry(
            RasterNameSlot10_1 {
                entry: ObjectEntry10_1::NewObject {
                    class_id: RASTER_BAND_NAME_CLASS_ID,
                    key: 11,
                },
                body: Some(RasterDatasetNameEntryBody10_1::Band(Box::new(make_band(
                    r"sub\Band_A",
                )))),
            },
            Some(vec![0]),
            None,
        );
        let wrapped_nonzero = make_collection_entry(
            RasterNameSlot10_1 {
                entry: ObjectEntry10_1::NewObject {
                    class_id: RASTER_BAND_NAME_CLASS_ID,
                    key: 12,
                },
                body: Some(RasterDatasetNameEntryBody10_1::Band(Box::new(make_band(
                    "Band_B",
                )))),
            },
            Some(vec![1]),
            None,
        );
        let wrapped_multi = make_collection_entry(
            RasterNameSlot10_1 {
                entry: ObjectEntry10_1::NewObject {
                    class_id: RASTER_BAND_NAME_CLASS_ID,
                    key: 13,
                },
                body: Some(RasterDatasetNameEntryBody10_1::Band(Box::new(make_band(
                    "Band_C",
                )))),
            },
            Some(vec![0, 0]),
            None,
        );
        let prefix = make_prefix(vec![
            back_ref_single,
            wrapped_zero,
            wrapped_nonzero,
            wrapped_multi,
        ]);
        assert_eq!(band_lookups(&prefix), vec![("Band_3", 2), ("Band_A", 0)]);
    }

    #[test]
    fn rejects_negative_single_indices() {
        let legacy_negative = make_band_entry("Band_Neg", Some((1, Some(-1))));
        let back_ref_negative = RasterLayerName10_1 {
            entry: ObjectEntry10_1::BackReference {
                class_id: RASTER_BAND_COLLECTION_NAME_CLASS_ID,
                key: 14,
            },
            body: None,
            source_reference: Some(source_ref(Some("Band_Neg2"), Some(&[-2]))),
            suffix: None,
            legacy: None,
        };
        assert!(band_lookups(&make_prefix(vec![legacy_negative, back_ref_negative])).is_empty());
    }
}
