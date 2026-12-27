//! ArcMap 10.1 数据元素基类和子类分派。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::domain::{DomainSlot10_1, read_domain_slot_nested_10_1};
use crate::objects::envelope::SpatialReferenceEntry10_1;
use crate::objects::fields::FieldsBody10_1;
use crate::objects::property_set::{PropertySetObjectStream10_1, PropertyValueObjectStream10_1};
use crate::objects::string_array::{StringArraySlot10_1, read_string_array_slot_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

mod child_slot;

pub(super) use child_slot::{
    read_gp_data_element_child, read_gp_data_element_child_entry, read_typed_data_element_slot,
};

#[derive(Debug, Clone, PartialEq)]
pub struct DeTable10_1 {
    pub version: u16,
    pub dataset: DeDataset10_1,
    pub raw_short: u16,
    pub strings: [String; 6],
    pub raw_long: i32,
    pub string_array: StringArraySlot10_1,
    pub properties: RuleSlot10_1<PropertySetObjectStream10_1>,
    pub raw_subtype_count: i32,
    pub subtypes: Vec<RuleSlot10_1<GpSubtype10_1>>,
    pub raw_membership_count: i32,
    pub memberships: Vec<RuleSlot10_1<GpControllerMembership10_1>>,
    pub v2: Option<(u16, [String; 2])>,
    pub v3: Option<(u16, [String; 4])>,
    pub v4: Option<u16>,
    pub fields: RuleSlot10_1<FieldsBody10_1>,
    pub indexes: RuleSlot10_1<DeTableIndexes10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeDataset10_1 {
    pub dataset_version: u16,
    pub element: DataElement10_1,
    pub dataset_longs: [i32; 2],
    pub dataset_shorts: [u16; 2],
    pub dataset_string: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DataElement10_1 {
    pub element_version: u16,
    pub gp_value_version: u16,
    pub gp_value_short: u16,
    pub element_strings: [String; 3],
    pub element_shorts: [u16; 3],
    pub element_legacy_xml: Option<String>,
    pub raw_child_count: i32,
    pub children: Vec<RuleSlot10_1<DeChild10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeLasDatasetTail10_1 {
    pub raw_longs: [i32; 3],
    pub raw_shorts: [u16; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeCoverageFeatureClassTail10_1 {
    pub longs: [i32; 2],
    pub short: u16,
    pub raw_item_count: i32,
    pub items: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeToolboxExtension10_1 {
    pub version: u16,
    pub name: String,
    pub v2: Option<([String; 2], u32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeRepresentationClass10_1 {
    pub version: i16,
    pub dataset: DeDataset10_1,
    pub legacy_longs: Option<[u32; 2]>,
    pub first_name: Option<String>,
    pub names: [String; 2],
    pub rules: RuleSlot10_1<RepresentationRules10_1>,
    pub attributes: RuleSlot10_1<ClassAttributes10_1>,
    pub trailing_short: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RepresentationRules10_1 {
    pub version: i16,
    pub value: u32,
    pub raw_count: i32,
    pub items: Vec<RepresentationRuleItem10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RepresentationRuleItem10_1 {
    pub id: u32,
    pub name: String,
    pub v1: Option<u32>,
    pub rule: RuleSlot10_1<crate::objects::display_symbol::RepresentationRuleBody10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassAttributes10_1 {
    pub version: i16,
    pub attributes: crate::objects::display_symbol::GraphicAttributeList10_1,
    pub raw_count: i32,
    pub names: Vec<(u32, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeAddressLocator10_1 {
    pub version: u16,
    pub element: DataElement10_1,
    pub raw_short: u16,
    pub fields: [RuleSlot10_1<FieldsBody10_1>; 2],
    pub raw_count: i32,
    pub configuration: DeAddressLocatorConfiguration10_1,
    pub table: RuleSlot10_1<DeChild10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeAddressLocatorConfiguration10_1 {
    Legacy(Vec<DeAddressLocatorLegacyEntry10_1>),
    Properties(RuleSlot10_1<PropertySetObjectStream10_1>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeAddressLocatorLegacyEntry10_1 {
    pub name: String,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum DeChild10_1 {
    AddressLocator(Box<DeAddressLocator10_1>),
    MosaicDataset(Box<DeMosaicDataset10_1>),
    SchematicDiagram {
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        text: String,
    },
    SchematicDataset {
        dataset: DeDataset10_1,
    },
    RepresentationClass(Box<DeRepresentationClass10_1>),
    Toolbox {
        dataset: DeDataset10_1,
        extension: Option<DeToolboxExtension10_1>,
    },
    Tool {
        version: u16,
        dataset: DeDataset10_1,
    },
    CadastralFabric(Box<DeCadastralFabric10_1>),
    NetworkDataset(Box<DeNetworkDataset10_1>),
    TerrainLegacy(Box<DeTerrainLegacy10_1>),
    TerrainGeoDataset(Box<DeTerrainGeoDataset10_1>),
    TableInfo(DeCompactTable10_1),
    LasDataset {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        tail: Option<DeLasDatasetTail10_1>,
    },
    Coverage {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        properties: RuleSlot10_1<PropertySetObjectStream10_1>,
    },
    Tin {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        value_bits: u64,
        raw_shorts: [u16; 4],
        fields: RuleSlot10_1<FieldsBody10_1>,
    },
    CadDrawingDataset {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        raw_shorts: [u16; 4],
    },
    ArcInfoTable {
        version: u16,
        table: DeCompactTable10_1,
        raw_item_count: i32,
        items: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    },
    FileTable {
        version: u16,
        table: DeCompactTable10_1,
    },
    Layer {
        version: u16,
        element: DataElement10_1,
        layer: RuleSlot10_1<GpLayer10_1>,
    },
    TextFile {
        version: u16,
        base: DeTextFileBase10_1,
    },
    FileSystem {
        version: u16,
        element: DataElement10_1,
        spatial_reference: Option<Box<SpatialReferenceEntry10_1>>,
    },
    RasterBand(Box<DeRasterBand10_1>),
    Workspace(Box<DeWorkspace10_1>),
    Server {
        version: u16,
        element: DataElement10_1,
        strings: [String; 2],
    },
    RelationshipClass(Box<DeRelationshipClass10_1>),
    Table(DeTable10_1),
    Topology {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        value_bits: [u64; 2],
        raw_long: i32,
        names: StringArraySlot10_1,
        raw_rule_count: Option<i32>,
        rules: Vec<RuleSlot10_1<TopologyRule10_1>>,
    },
    GeometricNetwork {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        network: DeGeometricNetwork10_1,
    },
    RasterDataset {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        strings: [String; 3],
        raw_long: i32,
        raw_short: u16,
        storage: Option<RuleSlot10_1<RasterStorageDef10_1>>,
    },
    CatalogDataset {
        version: u16,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        raw_longs: [i32; 2],
    },
    FeatureDataset {
        version: u16,
        vpf_base_version: Option<u16>,
        geo_dataset_version: u16,
        dataset: DeDataset10_1,
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
    },
    FeatureClass {
        derived_version: Option<u16>,
        version: u16,
        table: DeFeatureClassTable10_1,
        raw_longs: [i32; 2],
        name: String,
        raw_shorts: [u16; 3],
        extent: BookmarkEnvelopeEntry10_1,
        spatial_reference: SpatialReferenceEntry10_1,
        strings: Option<[String; 2]>,
        coverage: Option<DeCoverageFeatureClassTail10_1>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeWorkspace10_1 {
    pub version: u16,
    pub element: DataElement10_1,
    pub factory: Option<(String, [String; 2])>,
    pub properties: RuleSlot10_1<PropertySetObjectStream10_1>,
    pub raw_domain_count: i32,
    pub domains: Vec<DomainSlot10_1>,
    pub v1: Option<i32>,
    pub v4: Option<[i32; 3]>,
    pub v5: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NaClassFieldMapRow10_1 {
    pub strings: [String; 2],
    pub value: PropertyValueObjectStream10_1,
}

fn read_de_toolbox(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeChild10_1> {
    let mut trial = reader.clone();
    let version = read_de_layer_version(&mut trial, 2, "DEToolbox")?;
    let mut trial_refs = refs.clone();
    let dataset = match read_gp_de_dataset(&mut trial, max_bytes, &mut trial_refs, depth) {
        Ok(dataset) => dataset,
        Err(_) => {
            // 基类读取失败时，原生回到对象体起点并直接重读基类。
            return Ok(DeChild10_1::Toolbox {
                dataset: read_gp_de_dataset(reader, max_bytes, refs, depth)?,
                extension: None,
            });
        }
    };
    let name = read_bstr_string_10_1(&mut trial, max_bytes)?;
    let v2 = if version == 2 {
        Some((
            [
                read_bstr_string_10_1(&mut trial, max_bytes)?,
                read_bstr_string_10_1(&mut trial, max_bytes)?,
            ],
            trial.read_u32_le()?,
        ))
    } else {
        None
    };
    *reader = trial;
    *refs = trial_refs;
    Ok(DeChild10_1::Toolbox {
        dataset,
        extension: Some(DeToolboxExtension10_1 { version, name, v2 }),
    })
}

fn read_representation_slot<T>(
    reader: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    expected: [u8; 16],
    read_body: impl FnOnce(&mut Reader<'_>, &mut RefTable10_1) -> io::Result<T>,
) -> io::Result<RuleSlot10_1<T>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == expected =>
        {
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } if class_id == expected => {
            Some(Box::new(read_body(reader, refs)?))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "制图表达槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_de_representation_class(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeRepresentationClass10_1> {
    use crate::objects::display_symbol::{
        REPRESENTATION_RULE_CLASS_ID, read_graphic_attribute_list_10_1,
        read_representation_rule_body_10_1,
    };
    let version = read_gp_name_version(reader, 5, "DERepresentationClass")?;
    let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth)?;
    let first = (version <= 2).then(|| reader.read_u32_le()).transpose()?;
    let first_name = (version != 4)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;
    let names = [
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
    ];
    let legacy_longs = first
        .map(|value| reader.read_u32_le().map(|last| [value, last]))
        .transpose()?;
    let rules = read_representation_slot(
        reader,
        refs,
        REPRESENTATION_RULES_CLASS_ID,
        |reader, refs| {
            let version = read_gp_name_version(reader, 2, "RepresentationRules")?;
            let value = reader.read_u32_le()?;
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 24)?;
            let mut items = Vec::new();
            for _ in 0..count {
                let id = reader.read_u32_le()?;
                let name = read_string_10_1(reader, max_bytes)?;
                let v1 = (version == 1).then(|| reader.read_u32_le()).transpose()?;
                let rule = read_representation_slot(
                    reader,
                    refs,
                    REPRESENTATION_RULE_CLASS_ID,
                    |reader, refs| {
                        read_representation_rule_body_10_1(
                            reader,
                            max_bytes,
                            refs,
                            MAX_BOOKMARK_NAME_NESTING.saturating_sub(depth),
                        )?
                        .ok_or_else(|| {
                            io::Error::new(ErrorKind::Unsupported, "制图表达规则含未知对象体")
                        })
                    },
                )?;
                items.push(RepresentationRuleItem10_1 { id, name, v1, rule });
            }
            Ok(RepresentationRules10_1 {
                version,
                value,
                raw_count,
                items,
            })
        },
    )?;
    let attributes =
        read_representation_slot(reader, refs, CLASS_ATTRIBUTES_CLASS_ID, |reader, refs| {
            let version = read_gp_name_version(reader, 1, "ClassAttributes")?;
            let attributes = read_graphic_attribute_list_10_1(reader, max_bytes, refs, 0)?
                .ok_or_else(|| {
                    io::Error::new(ErrorKind::Unsupported, "制图表达属性含未知对象体")
                })?;
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 8)?;
            let mut names = Vec::new();
            for _ in 0..count {
                names.push((reader.read_u32_le()?, read_string_10_1(reader, max_bytes)?));
            }
            Ok(ClassAttributes10_1 {
                version,
                attributes,
                raw_count,
                names,
            })
        })?;
    let trailing_short = (version > 1).then(|| reader.read_u16_le()).transpose()?;
    Ok(DeRepresentationClass10_1 {
        version,
        dataset,
        legacy_longs,
        first_name,
        names,
        rules,
        attributes,
        trailing_short,
    })
}

pub(super) fn read_de_schematic_dataset_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeDataset10_1> {
    if reader.read_u16_le()? != 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "Schematic 数据元素只接受版本 1",
        ));
    }
    read_gp_de_dataset(reader, max_bytes, refs, depth + 1)
}

pub(super) fn read_de_server_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<(u16, DataElement10_1, [String; 2])> {
    let version = read_de_layer_version(reader, 1, "服务数据元素")?;
    let element = read_gp_data_element(reader, max_bytes, refs, depth + 1)?;
    let strings = [
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
    ];
    Ok((version, element, strings))
}

pub(super) fn read_de_file_table_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<(u16, DeCompactTable10_1)> {
    let version = read_de_layer_version(reader, 1, "文件表数据元素")?;
    let table = read_de_compact_table(reader, max_bytes, refs, depth + 1)?;
    Ok((version, table))
}

pub(super) fn read_de_text_file_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<(u16, DeTextFileBase10_1)> {
    let version = reader.read_u16_le()?;
    let base = match version {
        1 => DeTextFileBase10_1::Element(read_gp_data_element(reader, max_bytes, refs, depth + 1)?),
        0 | 2 => {
            DeTextFileBase10_1::Table(read_de_compact_table(reader, max_bytes, refs, depth + 1)?)
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "DETextFile 版本超限",
            ));
        }
    };
    Ok((version, base))
}

pub(super) fn read_de_file_system_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<(u16, DataElement10_1)> {
    let version = read_de_layer_version(reader, 1, "文件数据元素")?;
    Ok((
        version,
        read_gp_data_element(reader, max_bytes, refs, depth + 1)?,
    ))
}

pub(super) fn read_de_workspace(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeWorkspace10_1> {
    let version = reader.read_u16_le()?;
    if version > 5 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DEWorkspace 版本超限",
        ));
    }
    let element = read_gp_data_element(reader, max_bytes, refs, depth)?;
    let factory = if version >= 3 {
        Some((
            read_bstr_string_10_1(reader, max_bytes)?,
            [
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ],
        ))
    } else {
        None
    };
    let properties = read_gp_property_set_slot(reader, max_bytes, refs)?;
    let (raw_domain_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut domains = Vec::new();
    for _ in 0..count {
        domains.push(read_domain_slot_nested_10_1(
            reader, max_bytes, refs, depth,
        )?);
    }
    let v1 = (version == 1)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let v4 = if version >= 4 {
        Some([
            reader.read_u32_le()? as i32,
            reader.read_u32_le()? as i32,
            reader.read_u32_le()? as i32,
        ])
    } else {
        None
    };
    let v5 = (version == 5)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;
    Ok(DeWorkspace10_1 {
        version,
        element,
        factory,
        properties,
        raw_domain_count,
        domains,
        v1,
        v4,
        v5,
    })
}

pub(super) fn read_de_address_locator(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeAddressLocator10_1> {
    let version = read_de_layer_version(reader, 2, "DEAddressLocator")?;
    let element = read_gp_data_element(reader, max_bytes, refs, depth)?;
    let raw_short = reader.read_u16_le()?;
    let fields = [
        read_gp_fields_slot(reader, max_bytes, refs, depth)?,
        read_gp_fields_slot(reader, max_bytes, refs, depth)?,
    ];
    let (raw_count, configuration) = if version >= 2 {
        let raw_count = reader.read_u32_le()? as i32;
        let properties = read_gp_property_set_slot(reader, max_bytes, refs)?;
        (
            raw_count,
            DeAddressLocatorConfiguration10_1::Properties(properties),
        )
    } else {
        let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 8)?;
        let mut entries = Vec::new();
        for _ in 0..count {
            let name = read_string_10_1(reader, max_bytes)?;
            let (raw_value_count, value_count) = read_gp_coded_value_count(reader, max_bytes, 4)?;
            if raw_value_count < 0 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "DEAddressLocator 旧配置的值数量为负",
                ));
            }
            let mut values = Vec::new();
            for _ in 0..value_count {
                values.push(read_string_10_1(reader, max_bytes)?);
            }
            entries.push(DeAddressLocatorLegacyEntry10_1 { name, values });
        }
        (
            raw_count,
            DeAddressLocatorConfiguration10_1::Legacy(entries),
        )
    };
    let table = read_de_table_interface_slot(reader, max_bytes, refs, depth)?;
    Ok(DeAddressLocator10_1 {
        version,
        element,
        raw_short,
        fields,
        raw_count,
        configuration,
        table,
    })
}

pub(super) fn read_gp_de_dataset(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeDataset10_1> {
    let dataset_version = reader.read_u16_le()?;
    if dataset_version > 2 {
        return Err(io::Error::new(ErrorKind::InvalidData, "DEDataset 版本超限"));
    }
    let element = read_gp_data_element(reader, max_bytes, refs, depth)?;
    let dataset_long = reader.read_u32_le()? as i32;
    let dataset_shorts = [reader.read_u16_le()?, reader.read_u16_le()?];
    let dataset_longs = [dataset_long, reader.read_u32_le()? as i32];
    let dataset_string = (dataset_version >= 2)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;
    Ok(DeDataset10_1 {
        dataset_version,
        element,
        dataset_longs,
        dataset_shorts,
        dataset_string,
    })
}

fn read_gp_data_element(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DataElement10_1> {
    let element_version = reader.read_u16_le()?;
    let gp_value_version = reader.read_u16_le()?;
    if element_version > 2 || gp_value_version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DataElement 或 GPValue 版本超限",
        ));
    }
    let gp_value_short = reader.read_u16_le()?;
    let element_strings = [
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
    ];
    let element_shorts = [
        reader.read_u16_le()?,
        reader.read_u16_le()?,
        reader.read_u16_le()?,
    ];
    let element_legacy_xml = (element_version == 2 && element_shorts[2] == u16::MAX)
        .then(|| read_bstr_string_10_1(reader, max_bytes))
        .transpose()?;
    let (raw_child_count, child_count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut children = Vec::new();
    for _ in 0..child_count {
        children.push(read_gp_data_element_child(reader, max_bytes, refs, depth)?);
    }

    Ok(DataElement10_1 {
        element_version,
        gp_value_version,
        gp_value_short,
        element_strings,
        element_shorts,
        element_legacy_xml,
        raw_child_count,
        children,
    })
}
