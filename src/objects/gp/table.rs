//! ArcMap 10.1 表、子类型与索引。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::fields::FieldsBody10_1;
use crate::objects::property_set::{
    PropertyValueObjectStream10_1, read_variant_object_stream_value_10_1,
};
use crate::objects::string_array::read_string_array_slot_10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub enum DeFeatureClassTable10_1 {
    Compact(DeCompactTable10_1),
    Extended(DeTable10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeTextFileBase10_1 {
    Element(DataElement10_1),
    Table(DeCompactTable10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeCompactTable10_1 {
    pub table_version: u16,
    pub dataset: DeDataset10_1,
    pub table_short: u16,
    pub table_string: String,
    pub fields: RuleSlot10_1<FieldsBody10_1>,
    pub indexes: RuleSlot10_1<DeTableIndexes10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpControllerMembership10_1 {
    Topology {
        version: u16,
        name: String,
        value_bits: u64,
        raw_longs: [i32; 2],
        raw_short: u16,
    },
    GeometricNetwork {
        version: u16,
        strings: [String; 3],
        raw_long: i32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSubtype10_1 {
    pub version: u16,
    pub name: String,
    pub raw_code: i32,
    pub raw_count: i32,
    pub fields: Vec<GpSubtypeField10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSubtypeField10_1 {
    pub strings: [String; 2],
    pub default: PropertyValueObjectStream10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeTableIndexes10_1 {
    pub version: u16,
    pub raw_count: i32,
    pub entries: Vec<RuleSlot10_1<DeTableIndex10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeTableIndex10_1 {
    pub version: u16,
    pub gp_value_version: u16,
    pub gp_value_short: u16,
    pub name: String,
    pub flags: [u8; 3],
    pub fields: RuleSlot10_1<FieldsBody10_1>,
}

pub(super) fn read_de_compact_table(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeCompactTable10_1> {
    // 构造函数保留 DETableBase 的默认零扩展标志。
    let table_version = reader.read_u16_le()?;
    if table_version > 4 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DETableBase 版本超限",
        ));
    }
    let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth)?;
    let table_short = reader.read_u16_le()?;
    let table_string = read_string_10_1(reader, max_bytes)?;
    let fields = read_gp_fields_slot(reader, max_bytes, refs, depth)?;
    let indexes = read_de_table_indexes(reader, max_bytes, refs, depth)?;
    Ok(DeCompactTable10_1 {
        table_version,
        dataset,
        table_short,
        table_string,
        fields,
        indexes,
    })
}

pub(super) fn read_gp_de_table(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeTable10_1> {
    let version = reader.read_u16_le()?;
    if version > 4 {
        return Err(io::Error::new(ErrorKind::InvalidData, "DETable 版本超限"));
    }
    let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth)?;
    let raw_short = reader.read_u16_le()?;

    // 标准 DETable 构造函数启用扩展字段，流中没有标志字节。
    let strings = [
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
    ];
    let raw_long = reader.read_u32_le()? as i32;
    let string_array = read_string_array_slot_10_1(reader, max_bytes, refs)?;
    let properties = read_gp_property_set_slot(reader, max_bytes, refs)?;
    let (raw_subtype_count, subtype_count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut subtypes = Vec::new();
    for _ in 0..subtype_count {
        subtypes.push(read_de_table_subtype(reader, max_bytes, refs, depth)?);
    }
    let (raw_membership_count, membership_count) =
        read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut memberships = Vec::new();
    for _ in 0..membership_count {
        memberships.push(read_de_table_membership(reader, max_bytes, refs)?);
    }
    let v2 = if version >= 2 {
        Some((
            reader.read_u16_le()?,
            [
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ],
        ))
    } else {
        None
    };
    let v3 = if version >= 3 {
        Some((
            reader.read_u16_le()?,
            [
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ],
        ))
    } else {
        None
    };
    let v4 = (version >= 4).then(|| reader.read_u16_le()).transpose()?;
    let fields = read_gp_fields_slot(reader, max_bytes, refs, depth)?;
    let indexes = read_de_table_indexes(reader, max_bytes, refs, depth)?;
    Ok(DeTable10_1 {
        version,
        dataset,
        raw_short,
        strings,
        raw_long,
        string_array,
        properties,
        raw_subtype_count,
        subtypes,
        raw_membership_count,
        memberships,
        v2,
        v3,
        v4,
        fields,
        indexes,
    })
}

pub(super) fn read_de_table_interface_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<DeChild10_1>> {
    read_typed_data_element_slot(
        reader,
        max_bytes,
        refs,
        depth,
        "IDETable",
        &[
            DE_TABLE_CLASS_ID,
            DE_TABLE_INFO_CLASS_ID,
            DE_FEATURE_CLASS_CLASS_ID,
            DE_FEATURE_CLASS_INFO_CLASS_ID,
            DE_RELATIONSHIP_CLASS_CLASS_ID,
            DE_RELATIONSHIP_CLASS_INFO_CLASS_ID,
            DE_RASTER_CATALOG_CLASS_ID,
            DE_RASTER_CATALOG_INFO_CLASS_ID,
            DE_RASTER_BAND_CLASS_ID,
            DE_SHAPE_FILE_CLASS_ID,
            DE_DBASE_TABLE_CLASS_ID,
            DE_TEXT_FILE_CLASS_ID,
            DE_COVERAGE_FEATURE_CLASS_ID,
            DE_ARC_INFO_TABLE_CLASS_ID,
            DE_VPF_TABLE_CLASS_ID,
        ],
    )
}

fn read_de_table_membership(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<GpControllerMembership10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                refs.registered_class(key).unwrap_or(class_id),
                GP_TOPOLOGY_MEMBERSHIP_CLASS_ID | GP_GEOMETRIC_NETWORK_MEMBERSHIP_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (GP_TOPOLOGY_MEMBERSHIP_CLASS_ID | GP_GEOMETRIC_NETWORK_MEMBERSHIP_CLASS_ID),
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GP 控制器成员对象版本超限",
                ));
            }
            let value = if class_id == GP_TOPOLOGY_MEMBERSHIP_CLASS_ID {
                GpControllerMembership10_1::Topology {
                    version,
                    name: read_string_10_1(reader, max_bytes)?,
                    value_bits: reader.read_f64_le()?.to_bits(),
                    raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
                    raw_short: reader.read_u16_le()?,
                }
            } else {
                GpControllerMembership10_1::GeometricNetwork {
                    version,
                    strings: [
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ],
                    raw_long: reader.read_u32_le()? as i32,
                }
            };
            Some(Box::new(value))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IGPControllerMembership 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_de_table_subtype(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpSubtype10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == GP_SUBTYPE_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_SUBTYPE_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(ErrorKind::InvalidData, "GPSubtype 版本超限"));
            }
            let name = read_string_10_1(reader, max_bytes)?;
            let raw_code = reader.read_u32_le()? as i32;
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 10)?;
            let mut fields = Vec::new();
            for _ in 0..count {
                fields.push(GpSubtypeField10_1 {
                    strings: [
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ],
                    default: read_variant_object_stream_value_10_1(reader, max_bytes, refs, depth)?,
                });
            }
            Some(Box::new(GpSubtype10_1 {
                version,
                name,
                raw_code,
                raw_count,
                fields,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IGPSubtype 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_de_table_indexes(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<DeTableIndexes10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == INDEXES_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: INDEXES_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(ErrorKind::InvalidData, "Indexes 版本超限"));
            }
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
            let mut entries = Vec::new();
            for _ in 0..count {
                entries.push(read_de_table_index(reader, max_bytes, refs, depth)?);
            }
            Some(Box::new(DeTableIndexes10_1 {
                version,
                raw_count,
                entries,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IIndexes 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_de_table_index(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<DeTableIndex10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    read_de_table_index_entry(reader, max_bytes, refs, depth, entry)
}

pub(super) fn read_de_table_index_entry(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    entry: ObjectEntry10_1,
) -> io::Result<RuleSlot10_1<DeTableIndex10_1>> {
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == INDEX_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: INDEX_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            let gp_value_version = reader.read_u16_le()?;
            if version > 1 || gp_value_version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "Index 或其 GPValue 版本超限",
                ));
            }
            Some(Box::new(DeTableIndex10_1 {
                version,
                gp_value_version,
                gp_value_short: reader.read_u16_le()?,
                name: read_string_10_1(reader, max_bytes)?,
                flags: reader.read_bytes(3)?.try_into().unwrap(),
                fields: read_gp_fields_slot(reader, max_bytes, refs, depth)?,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IIndex 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}
