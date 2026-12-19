//! 投影坐标系映射及会话内的空间参考回引。

use crate::maps::map_object::{MapPrefix10_1, MapSuffix10_1};
use crate::model::{CoordinateSystem, ProjectedCoordinateSystem};

pub(crate) type MapCoordinates = std::collections::HashMap<u32, CoordinateSystem>;

pub(crate) fn resolve_map_crs(
    prefix: &MapPrefix10_1,
    coordinates: &mut MapCoordinates,
) -> Option<CoordinateSystem> {
    let key = prefix.spatial_reference_key?;
    if prefix.spatial_reference_back_reference.is_some() {
        return coordinates.get(&key).cloned();
    }
    let crs = map_spatial_reference_to_model(prefix.spatial_reference.as_ref()?)?;
    coordinates.insert(key, crs.clone());
    Some(crs)
}

pub(crate) fn cache_map_envelope_crs(suffix: &MapSuffix10_1, coordinates: &mut MapCoordinates) {
    use crate::maps::map_object::MapGeometryBody10_1;

    let clipping_envelope = match &suffix.post_illumination_geometry {
        Some((_, Some(MapGeometryBody10_1::Envelope(body)))) => Some(body),
        _ => None,
    };
    let tail = &suffix.post_border_tail;
    for reference in [
        suffix.envelope_object_parsed.as_ref(),
        clipping_envelope,
        tail.envelope_314_parsed.as_ref(),
    ]
    .into_iter()
    .chain(tail.scale_envelope_bodies.iter().map(Option::as_ref))
    .flatten()
    .filter_map(|body| body.spatial_reference.as_ref())
    {
        cache_inline_envelope_crs(reference, coordinates);
    }
}

fn map_spatial_reference_to_model(
    sr: &crate::maps::map_object::MapSpatialReference10_1,
) -> Option<CoordinateSystem> {
    match sr {
        crate::maps::map_object::MapSpatialReference10_1::Projected(pcs) => {
            Some(CoordinateSystem {
                definition: pcs.wkt.clone(),
                projected: Some(ProjectedCoordinateSystem {
                    save_version: pcs.save_version,
                    domains: pcs.domains.as_ref().map(|domains| domains.strings.clone()),
                    vertical_flag: pcs.domains.as_ref().map(|domains| domains.vertical_flag),
                    precision_flags: pcs
                        .precision
                        .as_ref()
                        .filter(|_| pcs.save_version >= 4)
                        .map(|p| p.flags),
                    precision_doubles: pcs.precision.as_ref().map(|p| p.doubles),
                    trailing_doubles: pcs.trailing_doubles,
                }),
                unknown_fields: Vec::new(),
            })
        }
        crate::maps::map_object::MapSpatialReference10_1::Geographic(gcs) => {
            Some(CoordinateSystem {
                definition: gcs.wkt.clone(),
                projected: None,
                unknown_fields: Vec::new(),
            })
        }
        crate::maps::map_object::MapSpatialReference10_1::UnknownCoordinateSystem(_) => None,
    }
}

/// 用 FeatureLayer 数据集范围缓存中的空间参考作为已序列化的图层 CRS 线索。
pub(super) fn feature_layer_crs(
    layer: &crate::layers::feature_layer::FeatureLayerPrefix10_1,
    map_coordinates: &mut MapCoordinates,
    entry_index: usize,
    diagnostics: &mut Vec<String>,
) -> Option<CoordinateSystem> {
    use crate::layers::annotate_props::EnvelopeSlot10_1;

    let successor = layer.successor.as_ref()?;
    let envelope = successor.cached_dataset_extent();
    let reference = match envelope {
        Some(EnvelopeSlot10_1::Envelope(body)) => body.spatial_reference.as_ref(),
        Some(EnvelopeSlot10_1::BackReference { .. })
            if successor.envelope_2_referenced_body.is_some() =>
        {
            successor
                .envelope_2_referenced_body
                .as_ref()?
                .spatial_reference
                .as_ref()
        }
        Some(EnvelopeSlot10_1::BackReference { key, .. }) => {
            diagnostics.push(format!(
                "条目 {}：+0x1f4 Envelope 本身为回引（键 {key}），没有该 Envelope 的已解析体；不推断图层 CRS",
                entry_index + 1
            ));
            return None;
        }
        Some(EnvelopeSlot10_1::Null) | None => return None,
    };
    envelope_reference_to_model(reference, map_coordinates, entry_index, diagnostics)
}

fn cache_inline_envelope_crs(
    reference: &crate::objects::envelope::SpatialReferenceEntry10_1,
    coordinates: &mut MapCoordinates,
) -> Option<CoordinateSystem> {
    use crate::maps::map_object::MapSpatialReference10_1;
    use crate::objects::envelope::SpatialReferenceEntry10_1;

    let (key, body) = match reference {
        SpatialReferenceEntry10_1::Projected { key, body } => {
            (*key, MapSpatialReference10_1::Projected(body.clone()))
        }
        SpatialReferenceEntry10_1::Geographic { key, body } => {
            (*key, MapSpatialReference10_1::Geographic(body.clone()))
        }
        _ => return None,
    };
    let crs = map_spatial_reference_to_model(&body)?;
    coordinates.entry(key).or_insert_with(|| crs.clone());
    Some(crs)
}

pub(crate) fn envelope_reference_to_model(
    reference: Option<&crate::objects::envelope::SpatialReferenceEntry10_1>,
    map_coordinates: &mut MapCoordinates,
    entry_index: usize,
    diagnostics: &mut Vec<String>,
) -> Option<CoordinateSystem> {
    use crate::objects::envelope::SpatialReferenceEntry10_1;

    match reference {
        Some(
            reference @ (SpatialReferenceEntry10_1::Projected { .. }
            | SpatialReferenceEntry10_1::Geographic { .. }),
        ) => cache_inline_envelope_crs(reference, map_coordinates),
        Some(SpatialReferenceEntry10_1::BackReference { class_id, key }) => {
            let crs = map_coordinates.get(key);
            let expected_class_id = crs.map(|crs| {
                if crs.projected.is_some() {
                    crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID
                } else {
                    crate::objects::spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID
                }
            });
            if expected_class_id == Some(*class_id) {
                return crs.cloned();
            }
            diagnostics.push(format!(
                "条目 {}：+0x1f4 Envelope 空间参考回引键 {key}/类标识 {} 与会话中的坐标系不匹配；图层 CRS 留空",
                entry_index + 1,
                crate::storage::class_id_hex(class_id),
            ));
            None
        }
        Some(SpatialReferenceEntry10_1::UnknownCoordinateSystem { key, .. }) => {
            diagnostics.push(format!(
                "条目 {}：+0x1f4 Envelope 空间参考为无已确认 WKT 的 UnknownCoordinateSystem（键 {key}）；图层 CRS 留空",
                entry_index + 1
            ));
            None
        }
        Some(SpatialReferenceEntry10_1::Null) | None => None,
    }
}
