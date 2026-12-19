//! ArcMap 10.1 栅格环境和空间分析参数。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::property_set::{
    PropertyValueObjectStream10_1, read_padded_variant_object_stream_nested_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub struct GpRasterEnvironment10_1 {
    pub legacy_name: Option<Box<BookmarkNameEntry10_1>>,
    pub parameters: GpRasterEnvironmentParameters10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpRasterEnvironmentParameters10_1 {
    Compression([i32; 2]),
    TileSize([i32; 2]),
    Statistics {
        raw_short: u16,
        raw_longs: [i32; 2],
        ignore_values: GpRasterStatisticsIgnoreValues10_1,
    },
    Pyramid {
        raw_short: u16,
        raw_longs: [i32; 2],
        version_three_longs: Option<[i32; 2]>,
        version_four_short: Option<u16>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpRasterStatisticsIgnoreValues10_1 {
    LegacyBytes([u8; 4]),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct PathDistanceFactor10_1 {
    pub version: u16,
    pub kind: i32,
    pub parameters: PathDistanceFactorParameters10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PathDistanceFactorParameters10_1 {
    None,
    Numbers(Vec<u64>),
    Path(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaSemiVariogram10_1 {
    pub legacy_name: Option<Box<BookmarkNameEntry10_1>>,
    pub variogram_type: i32,
    pub lag: GpSaSemiVariogramLag10_1,
    pub range_bits: u64,
    pub partial_sill_bits: u64,
    pub nugget_bits: u64,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpSaSemiVariogramLag10_1 {
    LegacyText(Vec<u8>),
    Number(u64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct TimeConfiguration10_1 {
    pub version: u16,
    pub kind: i32,
    pub parameters: TimeConfigurationParameters10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TimeConfigurationParameters10_1 {
    None,
    LongAndDoubles {
        raw_long: i32,
        double_bits: [u64; 2],
    },
    Longs([i32; 3]),
    Long(i32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaWeightedOverlayTable10_1 {
    pub scale: GpSaOverlayScale10_1,
    pub raw_count: i32,
    pub rows: Vec<GpSaOverlayRow10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpSaOverlayScale10_1 {
    Legacy {
        name: Box<BookmarkNameEntry10_1>,
        limits_bits: [u64; 2],
        raw_long: i32,
    },
    Object(RuleSlot10_1<GpCodedValueBody10_1>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaOverlayRow10_1 {
    pub values: [RuleSlot10_1<GpCodedValueBody10_1>; 3],
    pub remap: GpSaOverlayRemap10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpSaOverlayRemap10_1 {
    Legacy {
        raw_count: i32,
        rows: Vec<GpSaRemapRow10_1>,
    },
    Object(RuleSlot10_1<GpCodedValueBody10_1>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaNeighborhood10_1 {
    pub legacy_name: Option<Box<BookmarkNameEntry10_1>>,
    pub storage_kind: i32,
    pub shape_kind: i32,
    pub raw_long: i32,
    pub parameters: GpSaNeighborhoodParameters10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpSaNeighborhoodParameters10_1 {
    None,
    Dimensions(Vec<u64>),
    Path(String),
    Embedded {
        raw_longs: [i32; 2],
        values: Box<PropertyValueObjectStream10_1>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaRemap10_1 {
    pub legacy_name: Option<Box<BookmarkNameEntry10_1>>,
    pub raw_long: i32,
    pub raw_count: i32,
    pub version_three_fields: Option<(u16, i32)>,
    pub version_four_fields: Option<(u16, [i32; 2])>,
    pub rows: Vec<GpSaRemapRow10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpSaRemapRow10_1 {
    Number {
        range_bits: [u64; 2],
        raw_long: i32,
        text_bytes: Vec<u8>,
    },
    String {
        source_bytes: Vec<u8>,
        raw_long: i32,
        text_bytes: Vec<u8>,
    },
}

pub(super) fn read_gp_raster_environment(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    version: u16,
    class_id: [u8; 16],
) -> io::Result<GpRasterEnvironment10_1> {
    use GpRasterEnvironmentParameters10_1 as Parameters;

    let name_version = if class_id == GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID {
        2
    } else {
        1
    };
    let legacy_name =
        read_gp_legacy_name(reader, max_bytes, table, depth, version == name_version)?;
    let read_longs = |reader: &mut Reader<'_>| -> io::Result<[i32; 2]> {
        Ok([reader.read_u32_le()? as i32, reader.read_u32_le()? as i32])
    };
    let parameters = match class_id {
        GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID => Parameters::Compression(read_longs(reader)?),
        GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID => Parameters::TileSize(read_longs(reader)?),
        GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID => Parameters::Statistics {
            raw_short: reader.read_u16_le()?,
            raw_longs: read_longs(reader)?,
            ignore_values: if version <= 1 {
                GpRasterStatisticsIgnoreValues10_1::LegacyBytes(
                    reader.read_bytes(4)?.try_into().unwrap(),
                )
            } else {
                GpRasterStatisticsIgnoreValues10_1::Text(read_bstr_string_10_1(reader, max_bytes)?)
            },
        },
        _ => Parameters::Pyramid {
            raw_short: reader.read_u16_le()?,
            raw_longs: read_longs(reader)?,
            version_three_longs: (version >= 3).then(|| read_longs(reader)).transpose()?,
            version_four_short: (version >= 4).then(|| reader.read_u16_le()).transpose()?,
        },
    };
    Ok(GpRasterEnvironment10_1 {
        legacy_name,
        parameters,
    })
}

pub(super) fn read_gp_legacy_name(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    has_legacy_name: bool,
) -> io::Result<Option<Box<BookmarkNameEntry10_1>>> {
    if !has_legacy_name {
        return Ok(None);
    }
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GP 值的旧 IName 槽嵌套层数超限",
        ));
    }
    read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1)
        .map(|name| Some(Box::new(name)))
}

pub(super) fn read_gp_sa_time_configuration(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<TimeConfiguration10_1>> {
    use TimeConfigurationParameters10_1 as Parameters;

    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == TIME_CONFIGURATION_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: TIME_CONFIGURATION_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "日照时间配置版本超出 10.1 上限",
                ));
            }
            let kind = reader.read_u32_le()? as i32;
            let parameters = match kind {
                2 => Parameters::LongAndDoubles {
                    raw_long: reader.read_u32_le()? as i32,
                    double_bits: [
                        reader.read_f64_le()?.to_bits(),
                        reader.read_f64_le()?.to_bits(),
                    ],
                },
                3 => Parameters::Longs([
                    reader.read_u32_le()? as i32,
                    reader.read_u32_le()? as i32,
                    reader.read_u32_le()? as i32,
                ]),
                4 => Parameters::Long(reader.read_u32_le()? as i32),
                _ => Parameters::None,
            };
            Some(Box::new(TimeConfiguration10_1 {
                version,
                kind,
                parameters,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "日照时间配置槽的对象类不受支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_path_distance_factor_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    vertical: bool,
) -> io::Result<RuleSlot10_1<PathDistanceFactor10_1>> {
    use PathDistanceFactorParameters10_1 as Parameters;

    let expected_class = if vertical {
        PATH_DISTANCE_VERTICAL_FACTOR_CLASS_ID
    } else {
        PATH_DISTANCE_HORIZONTAL_FACTOR_CLASS_ID
    };
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == expected_class =>
        {
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } if class_id == expected_class => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "距离因子对象版本超出 10.1 上限",
                ));
            }
            let kind = reader.read_u32_le()? as i32;
            // 分支依据 RasterDistanceOp 的两个 Load 跳转表，保留原始 double 位模式。
            let parameters = match (vertical, kind) {
                (false, 5) | (true, 4) => Parameters::Path(read_string_10_1(reader, max_bytes)?),
                _ => {
                    let count = match (vertical, kind) {
                        (false, 1 | 2) => 2,
                        (false, 3 | 4) | (true, 1 | 7 | 8) => 3,
                        (true, 2 | 3 | 5 | 6 | 9 | 10) => 4,
                        _ => 0,
                    };
                    if count == 0 {
                        Parameters::None
                    } else {
                        Parameters::Numbers(
                            (0..count)
                                .map(|_| reader.read_f64_le().map(f64::to_bits))
                                .collect::<io::Result<_>>()?,
                        )
                    }
                }
            };
            Some(Box::new(PathDistanceFactor10_1 {
                version,
                kind,
                parameters,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "距离因子槽的对象类不受支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_sa_neighborhood(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpSaNeighborhood10_1> {
    use GpSaNeighborhoodParameters10_1 as Parameters;

    let legacy_name = read_gp_legacy_name(reader, max_bytes, table, depth, version == 1)?;
    let storage_kind = reader.read_u32_le()? as i32;
    let shape_kind = reader.read_u32_le()? as i32;
    let raw_long = reader.read_u32_le()? as i32;
    let parameters = match shape_kind {
        1..=4 => {
            let count = match shape_kind {
                2 => 1,
                4 => 3,
                _ => 2,
            };
            let dimensions = (0..count)
                .map(|_| reader.read_f64_le().map(f64::to_bits))
                .collect::<io::Result<_>>()?;
            Parameters::Dimensions(dimensions)
        }
        5 | 6 if storage_kind == 1 => Parameters::Embedded {
            raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
            values: Box::new(read_padded_variant_object_stream_nested_10_1(
                reader, max_bytes, table, depth,
            )?),
        },
        5 | 6 => Parameters::Path(read_string_10_1(reader, max_bytes)?),
        _ => Parameters::None,
    };
    Ok(GpSaNeighborhood10_1 {
        legacy_name,
        storage_kind,
        shape_kind,
        raw_long,
        parameters,
    })
}

pub(super) fn read_gp_sa_weighted_overlay(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpSaWeightedOverlayTable10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPSAWeightedOverlayTable 嵌套层数超限",
        ));
    }
    let depth = depth + 1;
    let legacy = version == 1;
    let scale = if legacy {
        GpSaOverlayScale10_1::Legacy {
            name: Box::new(read_bookmark_name_slot_10_1(
                reader, max_bytes, table, depth,
            )?),
            limits_bits: [
                reader.read_f64_le()?.to_bits(),
                reader.read_f64_le()?.to_bits(),
            ],
            raw_long: reader.read_u32_le()? as i32,
        }
    } else {
        GpSaOverlayScale10_1::Object(read_gp_overlay_value_slot(
            reader,
            max_bytes,
            table,
            depth,
            &[GP_EVALUATION_SCALE_CLASS_ID],
        )?)
    };
    let (raw_count, count) =
        read_gp_coded_value_count(reader, max_bytes, if legacy { 52 } else { 64 })?;
    let mut rows = Vec::new();
    for _ in 0..count {
        let values = [
            read_gp_coded_value_slot(reader, max_bytes, table, depth)?,
            read_gp_coded_value_slot(reader, max_bytes, table, depth)?,
            read_gp_coded_value_slot(reader, max_bytes, table, depth)?,
        ];
        let remap = if legacy {
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 12)?;
            let mut rows = Vec::new();
            for _ in 0..count {
                rows.push(read_gp_string_remap_row(reader, max_bytes)?);
            }
            GpSaOverlayRemap10_1::Legacy { raw_count, rows }
        } else {
            GpSaOverlayRemap10_1::Object(read_gp_overlay_value_slot(
                reader,
                max_bytes,
                table,
                depth,
                &[
                    GP_SA_REMAP_CLASS_ID,
                    GP_SA_NUMBER_REMAP_CLASS_ID,
                    GP_SA_STRING_REMAP_CLASS_ID,
                ],
            )?)
        };
        rows.push(GpSaOverlayRow10_1 { values, remap });
    }
    Ok(GpSaWeightedOverlayTable10_1 {
        scale,
        raw_count,
        rows,
    })
}

fn read_gp_overlay_value_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    classes: &[[u8; 16]],
) -> io::Result<RuleSlot10_1<GpCodedValueBody10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let class = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            Some(table.registered_class(key).unwrap_or(class_id))
        }
        ObjectEntry10_1::NewObject { class_id, .. } => Some(class_id),
    };
    if class.is_some_and(|class| !classes.contains(&class)) {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "加权叠加表的比例尺或重分类槽包含不支持的类",
        ));
    }
    read_gp_coded_value_entry(reader, max_bytes, table, depth, entry)
}

pub(super) fn read_gp_sa_semi_variogram(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpSaSemiVariogram10_1> {
    let legacy_name = read_gp_legacy_name(reader, max_bytes, table, depth, version == 1)?;
    let variogram_type = reader.read_u32_le()? as i32;
    let lag = if version == 3 {
        GpSaSemiVariogramLag10_1::Number(reader.read_f64_le()?.to_bits())
    } else {
        GpSaSemiVariogramLag10_1::LegacyText(read_gp_narrow_text(reader, max_bytes)?)
    };
    Ok(GpSaSemiVariogram10_1 {
        legacy_name,
        variogram_type,
        lag,
        range_bits: reader.read_f64_le()?.to_bits(),
        partial_sill_bits: reader.read_f64_le()?.to_bits(),
        nugget_bits: reader.read_f64_le()?.to_bits(),
    })
}

fn read_gp_narrow_text(reader: &mut Reader<'_>, max_bytes: usize) -> io::Result<Vec<u8>> {
    let length = reader.read_u32_le()? as usize;
    if length > max_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "空间分析值的窄字符文本长度超限",
        ));
    }
    Ok(reader.read_bytes(length)?.to_vec())
}

fn read_gp_string_remap_row(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<GpSaRemapRow10_1> {
    Ok(GpSaRemapRow10_1::String {
        source_bytes: read_gp_narrow_text(reader, max_bytes)?,
        raw_long: reader.read_u32_le()? as i32,
        text_bytes: read_gp_narrow_text(reader, max_bytes)?,
    })
}

pub(super) fn read_gp_sa_remap(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    version: u16,
    class_id: [u8; 16],
) -> io::Result<GpSaRemap10_1> {
    let legacy_name = read_gp_legacy_name(reader, max_bytes, table, depth, version == 1)?;
    let raw_long = reader.read_u32_le()? as i32;
    let raw_count = reader.read_u32_le()? as i32;
    let version_three_fields = if version >= 3 {
        Some((reader.read_u16_le()?, reader.read_u32_le()? as i32))
    } else {
        None
    };
    let numeric = class_id == GP_SA_NUMBER_REMAP_CLASS_ID
        || (class_id == GP_SA_REMAP_CLASS_ID && raw_long == 1);
    let count = raw_count.max(0) as usize;
    let min_row_bytes = if numeric { 24 } else { 12 };
    if count > reader.remaining().min(max_bytes) / min_row_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "空间分析重分类行数超限",
        ));
    }

    let mut rows = Vec::new();
    for _ in 0..count {
        let row = if numeric {
            GpSaRemapRow10_1::Number {
                range_bits: [
                    reader.read_f64_le()?.to_bits(),
                    reader.read_f64_le()?.to_bits(),
                ],
                raw_long: reader.read_u32_le()? as i32,
                text_bytes: read_gp_narrow_text(reader, max_bytes)?,
            }
        } else {
            read_gp_string_remap_row(reader, max_bytes)?
        };
        rows.push(row);
    }
    let version_four_fields = if class_id == GP_SA_REMAP_CLASS_ID && version >= 4 {
        Some((
            reader.read_u16_le()?,
            [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
        ))
    } else {
        None
    };
    Ok(GpSaRemap10_1 {
        legacy_name,
        raw_long,
        raw_count,
        version_three_fields,
        version_four_fields,
        rows,
    })
}
