//! ArcMap 10.1 关系类与关系规则。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::fields::FieldsBody10_1;
use crate::objects::string_array::{StringArraySlot10_1, read_string_array_slot_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub struct DeRelationshipClass10_1 {
    pub version: u16,
    pub base: DeRelationshipBase10_1,
    pub metadata: Option<DeRelationshipMetadata10_1>,
    pub raw_rule_count: Option<i32>,
    pub rules: Vec<RuleSlot10_1<RelationshipRule10_1>>,
    pub fields: Option<RuleSlot10_1<FieldsBody10_1>>,
    pub v6: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RelationshipRule10_1 {
    pub version: u16,
    pub name: String,
    pub raw_longs: [i32; 10],
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeRelationshipBase10_1 {
    Dataset(DeDataset10_1),
    Table(Box<DeTable10_1>),
    CompactTable(Box<DeCompactTable10_1>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeRelationshipMetadata10_1 {
    pub names: [StringArraySlot10_1; 2],
    pub longs: [i32; 4],
    pub strings: [String; 2],
    pub shorts: [u16; 3],
    pub raw_key_counts: [i32; 2],
    pub keys: [Vec<RuleSlot10_1<GpRelationshipClassKey10_1>>; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpRelationshipClassKey10_1 {
    pub version: u16,
    pub raw_long: i32,
    pub strings: [String; 2],
}

pub(super) fn read_de_relationship_class(
    reader: &mut Reader<'_>,
    class_id: [u8; 16],
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeRelationshipClass10_1> {
    let version = reader.read_u16_le()?;
    if version > 6 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DERelationshipClass 版本超限",
        ));
    }
    let base = if version < 5 {
        DeRelationshipBase10_1::Dataset(read_gp_de_dataset(reader, max_bytes, refs, depth)?)
    } else if class_id == DE_RELATIONSHIP_CLASS_INFO_CLASS_ID {
        DeRelationshipBase10_1::CompactTable(Box::new(read_de_compact_table(
            reader, max_bytes, refs, depth,
        )?))
    } else {
        DeRelationshipBase10_1::Table(Box::new(read_gp_de_table(reader, max_bytes, refs, depth)?))
    };
    let metadata = if version >= 2 {
        let names = [
            read_string_array_slot_10_1(reader, max_bytes, refs)?,
            read_string_array_slot_10_1(reader, max_bytes, refs)?,
        ];
        let leading = [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32];
        let strings = [
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
        ];
        let longs = [
            leading[0],
            leading[1],
            reader.read_u32_le()? as i32,
            reader.read_u32_le()? as i32,
        ];
        let shorts = [
            reader.read_u16_le()?,
            reader.read_u16_le()?,
            reader.read_u16_le()?,
        ];
        let mut raw_key_counts = [0; 2];
        let mut keys = [Vec::new(), Vec::new()];
        for (raw_count, entries) in raw_key_counts.iter_mut().zip(&mut keys) {
            let (raw, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
            *raw_count = raw;
            for _ in 0..count {
                entries.push(read_gp_relationship_key_slot(reader, max_bytes, refs)?);
            }
        }
        Some(DeRelationshipMetadata10_1 {
            names,
            longs,
            strings,
            shorts,
            raw_key_counts,
            keys,
        })
    } else {
        None
    };
    let mut rules = Vec::new();
    let raw_rule_count = if version >= 3 {
        let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        for _ in 0..count {
            rules.push(read_relationship_rule_slot(reader, max_bytes, refs)?);
        }
        Some(raw_count)
    } else {
        None
    };
    let fields = (version == 4
        || (version <= 3 && metadata.as_ref().is_some_and(|body| body.shorts[1] != 0)))
    .then(|| read_gp_fields_slot(reader, max_bytes, refs, depth))
    .transpose()?;
    let v6 = (version == 6).then(|| reader.read_u16_le()).transpose()?;
    Ok(DeRelationshipClass10_1 {
        version,
        base,
        metadata,
        raw_rule_count,
        rules,
        fields,
        v6,
    })
}

fn read_relationship_rule_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<RelationshipRule10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == RELATIONSHIP_RULE_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: RELATIONSHIP_RULE_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "RelationshipRule 版本超限",
                ));
            }
            let name = read_string_10_1(reader, max_bytes)?;
            let mut raw_longs = [0; 10];
            for value in &mut raw_longs {
                *value = reader.read_u32_le()? as i32;
            }
            Some(Box::new(RelationshipRule10_1 {
                version,
                name,
                raw_longs,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IRelationshipRule 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_gp_relationship_key_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<GpRelationshipClassKey10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id)
                == GP_RELATIONSHIP_CLASS_KEY_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_RELATIONSHIP_CLASS_KEY_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPRelationshipClassKey 版本超限",
                ));
            }
            Some(Box::new(GpRelationshipClassKey10_1 {
                version,
                raw_long: reader.read_u32_le()? as i32,
                strings: [
                    read_string_10_1(reader, max_bytes)?,
                    read_string_10_1(reader, max_bytes)?,
                ],
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "关系键槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}
