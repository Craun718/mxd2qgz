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

/// 从坐标系定义解析对应的 10.1 `esriUnits` 名称。
///
/// 仅在顶层 `PROJCS[...]` / `GEOGCS[...]` 的直接 `UNIT["名称", 系数]` 子句
/// 或受支持的 `EPSG:4326` / `EPSG:3857` 简写可唯一确认单位、且系数与标准值
/// 一致时返回 `Some`；美国测量英尺（`Foot_US`）、弧度、百分度或系数矛盾等
/// 情形保守返回 `None`，不做猜测。
pub(crate) fn esri_unit_from_crs(crs: &CoordinateSystem) -> Option<&'static str> {
    esri_unit_from_wkt(&crs.definition)
}

pub(crate) fn esri_unit_from_wkt(definition: &str) -> Option<&'static str> {
    let trimmed = definition.trim();
    if trimmed.eq_ignore_ascii_case("EPSG:4326") {
        return Some("esriDecimalDegrees");
    }
    if trimmed.eq_ignore_ascii_case("EPSG:3857") {
        return Some("esriMeters");
    }
    let is_projected = if trimmed.starts_with("PROJCS[") {
        true
    } else if trimmed.starts_with("GEOGCS[") {
        false
    } else {
        return None;
    };
    let (name, factor) = top_level_wkt_unit(trimmed)?;
    let normalized = name.trim().to_ascii_lowercase();
    if is_projected {
        let (unit, expected_meters) = match normalized.as_str() {
            "meter" | "metre" | "meters" | "metres" | "m" => ("esriMeters", 1.0),
            "kilometer" | "kilometre" | "kilometers" | "kilometres" | "km" => {
                ("esriKilometers", 1000.0)
            }
            "centimeter" | "centimetre" | "centimeters" | "centimetres" | "cm" => {
                ("esriCentimeters", 0.01)
            }
            "millimeter" | "millimetre" | "millimeters" | "millimetres" | "mm" => {
                ("esriMillimeters", 0.001)
            }
            "decimeter" | "decimetre" | "decimeters" | "decimetres" | "dm" => {
                ("esriDecimeters", 0.1)
            }
            "foot" | "feet" | "international foot" | "foot_international" => ("esriFeet", 0.3048),
            "yard" | "yards" | "international yard" | "yard_international" => ("esriYards", 0.9144),
            "mile" | "miles" | "international mile" | "mile_international" => {
                ("esriMiles", 1609.344)
            }
            "nautical mile" | "nautical miles" | "nautical_mile" => ("esriNauticalMiles", 1852.0),
            "inch" | "inches" | "international inch" | "inch_international" => {
                ("esriInches", 0.0254)
            }
            _ => return None,
        };
        if !factor_matches(factor, expected_meters) {
            return None;
        }
        Some(unit)
    } else {
        let expected_radians = std::f64::consts::PI / 180.0;
        match normalized.as_str() {
            "degree" | "degrees" | "decimal degree" | "decimal degrees" | "deg"
                if factor_matches(factor, expected_radians) =>
            {
                Some("esriDecimalDegrees")
            }
            _ => None,
        }
    }
}

/// 校验 WKT `UNIT` 系数与标准值是否一致；缺失系数或非有限正数返回 `false`。
fn factor_matches(factor: Option<f64>, expected: f64) -> bool {
    let Some(value) = factor else {
        return false;
    };
    if !value.is_finite() || value <= 0.0 {
        return false;
    }
    (value - expected).abs() <= expected * 1e-6
}

/// 提取 WKT 根节点的直接子句 `UNIT["name", factor, ...]`。
///
/// 忽略引号内的括号，仅匹配深度 1 的直接子句；发现多个顶层 `UNIT`、引号
/// 或括号未闭合时返回 `None`。
fn top_level_wkt_unit(wkt: &str) -> Option<(&str, Option<f64>)> {
    let bytes = wkt.as_bytes();
    let mut depth = 0usize;
    let mut in_quotes = false;
    let mut i = 0usize;
    let mut found: Option<(&str, Option<f64>)> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'"' {
                // WKT 转义双引号为 ""。
                if bytes.get(i + 1) == Some(&b'"') {
                    i += 2;
                    continue;
                }
                in_quotes = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => {
                in_quotes = true;
                i += 1;
            }
            b'[' => {
                depth += 1;
                i += 1;
            }
            b']' => {
                depth = depth.checked_sub(1)?;
                i += 1;
            }
            _ if depth == 1 && bytes[i..].starts_with(b"UNIT[") => {
                let (parsed, end) = parse_unit_clause(wkt, i + "UNIT[".len())?;
                if found.is_some() {
                    return None;
                }
                found = Some(parsed);
                i = end;
            }
            _ => i += 1,
        }
    }
    if in_quotes || depth != 0 {
        return None;
    }
    found
}

/// 解析 `UNIT[` 之后的参数，返回 `(单位名, 换算系数)` 及 `]` 之后的字节偏移。
fn parse_unit_clause(wkt: &str, start: usize) -> Option<((&str, Option<f64>), usize)> {
    let bytes = wkt.as_bytes();
    let mut i = skip_ws(bytes, start);
    if bytes.get(i) != Some(&b'"') {
        return None;
    }
    i += 1;
    let name_start = i;
    while i < bytes.len() && bytes[i] != b'"' {
        i += 1;
    }
    if i >= bytes.len() {
        return None;
    }
    let name = &wkt[name_start..i];
    i = skip_ws(bytes, i + 1);
    let mut factor = None;
    if bytes.get(i) == Some(&b',') {
        i = skip_ws(bytes, i + 1);
        let num_start = i;
        while i < bytes.len() && bytes[i] != b',' && bytes[i] != b']' {
            i += 1;
        }
        let num_str = wkt[num_start..i].trim();
        if !num_str.is_empty() {
            factor = num_str.parse::<f64>().ok();
        }
    }
    // 跳过后续可选子句（如 AUTHORITY[...]）直到匹配的 ']'。
    let mut depth = 1usize;
    let mut in_quotes = false;
    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'"' {
                if bytes.get(i + 1) == Some(&b'"') {
                    i += 2;
                    continue;
                }
                in_quotes = false;
            }
            i += 1;
            continue;
        }
        match b {
            b'"' => in_quotes = true,
            b'[' => depth += 1,
            b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(((name, factor), i + 1));
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::esri_unit_from_wkt;

    #[test]
    fn parses_standard_projected_and_geographic_units() {
        let utm_meters = r#"PROJCS["WGS_1984_UTM_Zone_50N",GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Transverse_Mercator"],PARAMETER["False_Easting",500000.0],UNIT["Meter",1.0]]"#;
        assert_eq!(esri_unit_from_wkt(utm_meters), Some("esriMeters"));

        let quoted_brackets = r#"PROJCS["Test [Zone, 1] ""A""",GEOGCS["GCS_WGS_1984",UNIT["Degree",0.0174532925199433]],UNIT["Foot",0.3048,AUTHORITY["EPSG","9002"]]]"#;
        assert_eq!(esri_unit_from_wkt(quoted_brackets), Some("esriFeet"));

        let km = r#"PROJCS["Custom_KM",GEOGCS["GCS_WGS_1984",UNIT["Degree",0.0174532925199433]],UNIT["Kilometer",1000.0]]"#;
        assert_eq!(esri_unit_from_wkt(km), Some("esriKilometers"));

        let yard = r#"PROJCS["Custom_Yard",GEOGCS["GCS_WGS_1984",UNIT["Degree",0.0174532925199433]],UNIT["Yard",0.9144]]"#;
        assert_eq!(esri_unit_from_wkt(yard), Some("esriYards"));

        let wgs84 = r#"GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]]"#;
        assert_eq!(esri_unit_from_wkt(wgs84), Some("esriDecimalDegrees"));

        assert_eq!(esri_unit_from_wkt("EPSG:4326"), Some("esriDecimalDegrees"));
        assert_eq!(esri_unit_from_wkt(" epsg:3857 "), Some("esriMeters"));
    }

    #[test]
    fn rejects_ambiguous_or_unsupported_units() {
        let us_foot = r#"PROJCS["StatePlane",GEOGCS["GCS_NAD_1983",UNIT["Degree",0.0174532925199433]],UNIT["Foot_US",0.30480060960121924]]"#;
        assert_eq!(esri_unit_from_wkt(us_foot), None);

        let mismatched_factor = r#"PROJCS["Bad",GEOGCS["GCS_WGS_1984",UNIT["Degree",0.0174532925199433]],UNIT["Meter",0.3048]]"#;
        assert_eq!(esri_unit_from_wkt(mismatched_factor), None);

        let missing_factor = r#"PROJCS["NoFactor",UNIT["Meter"]]"#;
        assert_eq!(esri_unit_from_wkt(missing_factor), None);

        let duplicate_unit = r#"PROJCS["Dup",UNIT["Meter",1.0],UNIT["Foot",0.3048]]"#;
        assert_eq!(esri_unit_from_wkt(duplicate_unit), None);

        let radian = r#"GEOGCS["Rad",UNIT["Radian",1.0]]"#;
        assert_eq!(esri_unit_from_wkt(radian), None);

        assert_eq!(
            esri_unit_from_wkt(r#"LOCAL_CS["Local",UNIT["Meter",1.0]]"#),
            None
        );
        assert_eq!(
            esri_unit_from_wkt(r#"PROJCS["Unclosed",UNIT["Meter",1.0]"#),
            None
        );
        assert_eq!(esri_unit_from_wkt(""), None);
    }
}
