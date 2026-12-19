//! ArcMap 10.1 地形与地籍数据元素。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::envelope::{SpatialReferenceEntry10_1, read_spatial_reference_entry_10_1};
use crate::objects::fields::FieldsBody10_1;
use crate::objects::property_set::PropertySetObjectStream10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub struct DeTerrainSource10_1 {
    pub version: u32,
    pub longs: [u32; 5],
    pub shorts: [u16; 3],
    pub values: [u64; 2],
    pub strings: [String; 3],
    pub v2: Option<u32>,
    pub name_count: i32,
    pub names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeTerrainLegacy10_1 {
    pub version: u32,
    pub leading_long: u32,
    pub leading_value: u64,
    pub longs: [u32; 2],
    pub source_count: i32,
    pub sources: Vec<DeTerrainSource10_1>,
    pub level_count: i32,
    pub levels: Vec<([u32; 3], u64)>,
    pub v2: Option<(String, u32, [u16; 5])>,
    pub v3: Option<String>,
    pub v4: Option<(BookmarkEnvelopeEntry10_1, SpatialReferenceEntry10_1)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeTerrainV9Tail10_1 {
    pub v11: Option<u16>,
    pub v13: Option<u32>,
    pub longs: [u32; 2],
    pub envelopes: [[u64; 6]; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeTerrainGeoDataset10_1 {
    pub version: u32,
    pub geo_dataset_version: u16,
    pub dataset: DeDataset10_1,
    pub extent: BookmarkEnvelopeEntry10_1,
    pub spatial_reference: SpatialReferenceEntry10_1,
    pub level_type: u32,
    pub v6: Option<u32>,
    pub v7_bits: Option<u64>,
    pub v8: Option<u32>,
    pub value_bits: u64,
    pub longs: [u32; 2],
    pub name: String,
    pub v9_tail: Option<DeTerrainV9Tail10_1>,
    pub source_count: i32,
    pub sources: Vec<DeTerrainSource10_1>,
    pub level_count: i32,
    pub levels: Vec<([u32; 3], u64)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CadastralFieldEdits10_1 {
    pub version: i16,
    pub fields: RuleSlot10_1<FieldsBody10_1>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeCadastralTail10_1 {
    pub longs: [u32; 4],
    pub values: [u64; 2],
    pub name: String,
    pub shorts: [u16; 5],
    pub properties: Option<[RuleSlot10_1<PropertySetObjectStream10_1>; 5]>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeCadastralFabric10_1 {
    pub version: i16,
    pub geo_dataset_version: u16,
    pub dataset: DeDataset10_1,
    pub extent: BookmarkEnvelopeEntry10_1,
    pub spatial_reference: SpatialReferenceEntry10_1,
    pub longs: [u32; 2],
    pub name: String,
    pub edit_count: i32,
    pub edits: Vec<RuleSlot10_1<CadastralFieldEdits10_1>>,
    pub tail_version: i16,
    pub tail: Option<DeCadastralTail10_1>,
}

fn read_de_terrain_sources(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<(i32, Vec<DeTerrainSource10_1>)> {
    let (source_count, count) = read_gp_coded_value_count(reader, max_bytes, 62)?;
    let mut sources = Vec::new();
    for _ in 0..count {
        let version = reader.read_u32_le()?;
        if version > 3 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "DETerrain 源版本超限",
            ));
        }
        let mut longs = [0; 5];
        for value in &mut longs {
            *value = reader.read_u32_le()?;
        }
        let shorts = [
            reader.read_u16_le()?,
            reader.read_u16_le()?,
            reader.read_u16_le()?,
        ];
        let values = [
            reader.read_f64_le()?.to_bits(),
            reader.read_f64_le()?.to_bits(),
        ];
        let strings = [
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
        ];
        let v2 = (version == 2).then(|| reader.read_u32_le()).transpose()?;
        let name_count = reader.read_u32_le()? as i32;
        if name_count < 0 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "DETerrain 源名称计数为负",
            ));
        }
        let mut names = Vec::new();
        // 标志 1 的名称由父对象上下文提供。
        if longs[3] != 1 {
            if name_count as usize > reader.remaining().min(max_bytes) / 4 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "DETerrain 源名称计数超限",
                ));
            }
            for _ in 0..name_count {
                names.push(read_string_10_1(reader, max_bytes)?);
            }
        }
        sources.push(DeTerrainSource10_1 {
            version,
            longs,
            shorts,
            values,
            strings,
            v2,
            name_count,
            names,
        });
    }
    Ok((source_count, sources))
}

type DeTerrainLevel10_1 = ([u32; 3], u64);

fn read_de_terrain_levels(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    level_type: u32,
) -> io::Result<(i32, Vec<DeTerrainLevel10_1>)> {
    let (level_count, count) = read_gp_coded_value_count(reader, max_bytes, 24)?;
    let mut levels = Vec::new();
    if count != 0 && level_type > 1 {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "DETerrain 层级类型尚未支持",
        ));
    }
    for _ in 0..count {
        if reader.read_u32_le()? != 1 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "DETerrain 层级版本超限",
            ));
        }
        levels.push((
            [
                reader.read_u32_le()?,
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ],
            reader.read_f64_le()?.to_bits(),
        ));
    }
    Ok((level_count, levels))
}

pub(super) fn read_de_terrain_geo_dataset(
    reader: &mut Reader<'_>,
    version: u32,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeTerrainGeoDataset10_1> {
    let geo_dataset_version = read_de_layer_version(reader, 1, "DEGeoDataset")?;
    let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth)?;
    let extent = read_surround_envelope_slot(reader, max_bytes, refs, "DETerrain 范围")?;
    let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, refs)?;
    let level_type = reader.read_u32_le()?;
    let v6 = (version >= 6).then(|| reader.read_u32_le()).transpose()?;
    let v7_bits = (version >= 7)
        .then(|| reader.read_f64_le().map(f64::to_bits))
        .transpose()?;
    let v8 = (version >= 8).then(|| reader.read_u32_le()).transpose()?;
    let value_bits = reader.read_f64_le()?.to_bits();
    let longs = [reader.read_u32_le()?, reader.read_u32_le()?];
    let name = read_string_10_1(reader, max_bytes)?;
    let v9_tail = if version >= 9 {
        let v11 = (version >= 11).then(|| reader.read_u16_le()).transpose()?;
        let v13 = (version == 13).then(|| reader.read_u32_le()).transpose()?;
        let longs = [reader.read_u32_le()?, reader.read_u32_le()?];
        let mut envelopes = [[0; 6]; 2];
        for envelope in &mut envelopes {
            for value in envelope {
                *value = reader.read_f64_le()?.to_bits();
            }
        }
        Some(DeTerrainV9Tail10_1 {
            v11,
            v13,
            longs,
            envelopes,
        })
    } else {
        None
    };
    let (source_count, sources) = read_de_terrain_sources(reader, max_bytes)?;
    let (level_count, levels) = read_de_terrain_levels(reader, max_bytes, level_type)?;
    Ok(DeTerrainGeoDataset10_1 {
        version,
        geo_dataset_version,
        dataset,
        extent,
        spatial_reference,
        level_type,
        v6,
        v7_bits,
        v8,
        value_bits,
        longs,
        name,
        v9_tail,
        source_count,
        sources,
        level_count,
        levels,
    })
}

pub(super) fn read_de_terrain_legacy(
    reader: &mut Reader<'_>,
    version: u32,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<DeTerrainLegacy10_1> {
    let leading_long = reader.read_u32_le()?;
    let leading_value = reader.read_f64_le()?.to_bits();
    let longs = [reader.read_u32_le()?, reader.read_u32_le()?];
    let (source_count, sources) = read_de_terrain_sources(reader, max_bytes)?;
    let (level_count, levels) = read_de_terrain_levels(reader, max_bytes, leading_long)?;
    let v2 = if version >= 2 {
        let name = read_string_10_1(reader, max_bytes)?;
        let value = reader.read_u32_le()?;
        let mut shorts = [0; 5];
        for short in &mut shorts {
            *short = reader.read_u16_le()?;
        }
        Some((name, value, shorts))
    } else {
        None
    };
    let v3 = (version >= 3)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;
    let v4 = if version == 4 {
        Some((
            read_surround_envelope_slot(reader, max_bytes, refs, "DETerrain 范围")?,
            read_spatial_reference_entry_10_1(reader, max_bytes, refs)?,
        ))
    } else {
        None
    };
    Ok(DeTerrainLegacy10_1 {
        version,
        leading_long,
        leading_value,
        longs,
        source_count,
        sources,
        level_count,
        levels,
        v2,
        v3,
        v4,
    })
}

pub(super) fn read_de_cadastral_fabric(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeCadastralFabric10_1> {
    let version = read_gp_name_version(reader, 3, "DECadastralFabric")?;
    let geo_dataset_version = read_de_layer_version(reader, 1, "DEGeoDataset")?;
    let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth)?;
    let extent = read_surround_envelope_slot(reader, max_bytes, refs, "DECadastralFabric 范围")?;
    let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, refs)?;
    let first = reader.read_u32_le()?;
    let name = read_string_10_1(reader, max_bytes)?;
    let second = reader.read_u32_le()?;
    let (edit_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut edits = Vec::new();
    for _ in 0..count {
        let entry = read_object_entry_10_1(reader, refs)?;
        let body = match entry {
            ObjectEntry10_1::Null => None,
            ObjectEntry10_1::BackReference { class_id, key }
                if refs.registered_class(key).unwrap_or(class_id)
                    == CADASTRAL_FIELD_EDITS_CLASS_ID =>
            {
                None
            }
            ObjectEntry10_1::NewObject {
                class_id: CADASTRAL_FIELD_EDITS_CLASS_ID,
                ..
            } => Some(Box::new(CadastralFieldEdits10_1 {
                version: read_gp_name_version(reader, 1, "CadastralTableFieldEdits")?,
                fields: read_gp_fields_slot(reader, max_bytes, refs, depth)?,
                name: read_string_10_1(reader, max_bytes)?,
            })),
            _ => {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "地籍字段编辑槽包含不支持的类",
                ));
            }
        };
        edits.push(RuleSlot10_1 { entry, body });
    }
    let tail_version = reader.read_u16_le()? as i16;
    let tail = if tail_version >= 2 {
        let first = reader.read_u32_le()?;
        let second = reader.read_u32_le()?;
        let first_value = reader.read_f64_le()?.to_bits();
        let third = reader.read_u32_le()?;
        let name = read_string_10_1(reader, max_bytes)?;
        let second_value = reader.read_f64_le()?.to_bits();
        let fourth = reader.read_u32_le()?;
        let mut shorts = [0; 5];
        for value in &mut shorts {
            *value = reader.read_u16_le()?;
        }
        let properties = if tail_version >= 3 {
            Some([
                read_gp_property_set_slot(reader, max_bytes, refs)?,
                read_gp_property_set_slot(reader, max_bytes, refs)?,
                read_gp_property_set_slot(reader, max_bytes, refs)?,
                read_gp_property_set_slot(reader, max_bytes, refs)?,
                read_gp_property_set_slot(reader, max_bytes, refs)?,
            ])
        } else {
            None
        };
        Some(DeCadastralTail10_1 {
            longs: [first, second, third, fourth],
            values: [first_value, second_value],
            name,
            shorts,
            properties,
        })
    } else {
        None
    };
    Ok(DeCadastralFabric10_1 {
        version,
        geo_dataset_version,
        dataset,
        extent,
        spatial_reference,
        longs: [first, second],
        name,
        edit_count,
        edits,
        tail_version,
        tail,
    })
}
