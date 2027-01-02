//! ArcMap 10.1 地理处理值域及拓扑类型。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::property_set::{PropertyValueObjectStream10_1, read_variant_object_body_10_1};
use crate::objects::uid::UidBody10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use crate::stream::variant_stream::{
    VariantObjectContext10_1, VariantValue10_1, read_value_with_objects_10_1,
};
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub struct GpCodedValueDomain10_1 {
    pub version: i16,
    pub labels: (i32, Vec<String>),
    pub raw_value_count: i32,
    pub values: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
}

pub const GP_COMPOSITE_DOMAIN_CLASS_ID: [u8; 16] = [
    0x25, 0x11, 0xae, 0xf9, 0xef, 0x48, 0x2d, 0x41, 0xab, 0x8c, 0xad, 0x91, 0x7f, 0x3d, 0x5f, 0x8e,
];

pub const GP_DATA_ELEMENT_DOMAIN_CLASS_ID: [u8; 16] = [
    0x28, 0x9d, 0xf3, 0xb6, 0xf6, 0xc6, 0xb4, 0x45, 0xa6, 0x0c, 0x26, 0x01, 0xa1, 0x1b, 0xe4, 0xbd,
];

pub const GP_REPRESENTATION_LAYER_DOMAIN_CLASS_ID: [u8; 16] = [
    0x85, 0xcb, 0x1a, 0x82, 0x63, 0x50, 0xa3, 0x48, 0xb2, 0xd5, 0x3a, 0x95, 0xf1, 0xc8, 0xc7, 0x3d,
];

pub const GP_RA_FIELD_DOMAIN_CLASS_ID: [u8; 16] = [
    0x58, 0xa8, 0x6c, 0x4b, 0x16, 0x57, 0xc3, 0x4a, 0xa2, 0xee, 0x70, 0xee, 0x2d, 0x29, 0xc1, 0xbd,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpRaFieldDomain10_1 {
    pub version: i16,
    pub long_list: (i32, Vec<i32>),
    pub shorts: [u16; 2],
    pub string_lists: [(i32, Vec<String>); 2],
}

pub const GP_SA_GEO_DATA_DOMAIN_CLASS_ID: [u8; 16] = [
    0x5f, 0x90, 0x6f, 0x61, 0x6d, 0x75, 0xc1, 0x46, 0xa5, 0xe9, 0xa7, 0x70, 0x76, 0xc8, 0xc7, 0x40,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaGeoDataDomain10_1 {
    pub version: i16,
    pub raw_name_count: i32,
    pub names: Vec<BookmarkNameEntry10_1>,
    pub first_list: (i32, Vec<i32>),
    pub second_list: (i32, Vec<i32>),
    pub trailing_short: u16,
    pub trailing_string: String,
}

pub const GP_TABLES_DOMAIN_CLASS_ID: [u8; 16] = [
    0x02, 0x00, 0xda, 0x5b, 0x74, 0x25, 0x2e, 0x49, 0xa3, 0x97, 0x82, 0x55, 0xfd, 0xff, 0x2d, 0x58,
];

pub const GP_LAYERS_AND_TABLES_DOMAIN_CLASS_ID: [u8; 16] = [
    0x0d, 0xa4, 0xe7, 0xec, 0x9c, 0xc0, 0xa1, 0x4d, 0xbe, 0x5d, 0x1a, 0x6d, 0x17, 0xfe, 0x6a, 0x82,
];

pub const GP_ROUTE_DOMAIN_CLASS_ID: [u8; 16] = [
    0x2f, 0xff, 0x3f, 0x19, 0x23, 0xc9, 0x0b, 0x43, 0x87, 0x9f, 0x50, 0xbf, 0x65, 0xf6, 0x17, 0x03,
];

pub const GP_ROUTE_MEASURE_EVENT_DOMAIN_CLASS_ID: [u8; 16] = [
    0xf9, 0x4c, 0x7d, 0x5b, 0xe0, 0x95, 0x90, 0x49, 0xad, 0x6e, 0xd2, 0x5e, 0xf8, 0x9b, 0xae, 0xa8,
];

pub const GP_VIRTUAL_TABLE_DOMAIN_CLASS_ID: [u8; 16] = [
    0x40, 0x53, 0x35, 0xbe, 0xa9, 0xb5, 0x32, 0x44, 0xb2, 0xf4, 0x49, 0x7a, 0x50, 0xe0, 0x51, 0x15,
];

pub const GP_QUERY_TABLE_IDS_DOMAIN_CLASS_ID: [u8; 16] = [
    0x60, 0xb0, 0xf6, 0x74, 0xb6, 0x5e, 0x51, 0x48, 0x8f, 0xfd, 0x8b, 0x18, 0x8a, 0x84, 0x5f, 0x37,
];

pub const GP_QUERY_TABLE_FIELDS_DOMAIN_CLASS_ID: [u8; 16] = [
    0x68, 0x36, 0xc4, 0x9c, 0xd8, 0x43, 0x82, 0x41, 0x98, 0x20, 0xb2, 0xd6, 0x20, 0x30, 0x5b, 0xed,
];

pub const GP_ROUTE_ID_FIELDS_DOMAIN_CLASS_ID: [u8; 16] = [
    0xb0, 0x70, 0x4f, 0x4a, 0x3c, 0x91, 0x82, 0x4a, 0xa3, 0x3f, 0xe1, 0x90, 0xff, 0xa4, 0x09, 0xea,
];

pub const GP_MEASURE_FIELDS_DOMAIN_CLASS_ID: [u8; 16] = [
    0x25, 0x24, 0x6e, 0xc0, 0xd9, 0x30, 0x9d, 0x4c, 0x8c, 0xd3, 0x7f, 0xe2, 0x43, 0xb3, 0xaf, 0xcb,
];

pub const GP_FIELD_DOMAIN_CLASS_ID: [u8; 16] = [
    0xf1, 0xaf, 0xff, 0xd7, 0x90, 0x59, 0x28, 0x48, 0x82, 0x63, 0xaa, 0x93, 0xc1, 0xc0, 0xbd, 0x6a,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpFieldDomain10_1 {
    pub version: i16,
    pub raw_count: i32,
    pub values: Vec<i32>,
    pub shorts: [u16; 2],
    pub v2_strings: Option<(i32, Vec<String>)>,
    pub v3_strings: Option<(i32, Vec<String>)>,
    pub v4_short: Option<u16>,
}

pub const GP_ARC_INFO_ITEM_DOMAIN_CLASS_ID: [u8; 16] = [
    0x8c, 0xff, 0xc5, 0x01, 0x1b, 0xe0, 0x6d, 0x4a, 0xa9, 0x65, 0xe7, 0xe3, 0x02, 0x49, 0xe6, 0x41,
];

pub const GP_FEATURE_CLASS_DOMAIN_CLASS_ID: [u8; 16] = [
    0xff, 0xc5, 0x2e, 0x65, 0x72, 0x17, 0xab, 0x49, 0xb7, 0xc7, 0x43, 0x91, 0x43, 0xd4, 0x4d, 0x56,
];

pub const GP_DATASET_DOMAIN_CLASS_ID: [u8; 16] = [
    0x98, 0xda, 0x7c, 0x50, 0xfd, 0xce, 0xfc, 0x4b, 0xbf, 0x14, 0x21, 0xa4, 0x1b, 0x77, 0x3e, 0x2d,
];

pub const GP_WORKSPACE_DOMAIN_CLASS_ID: [u8; 16] = [
    0x1e, 0x38, 0x38, 0x02, 0x3f, 0x08, 0x29, 0x4d, 0x93, 0x3d, 0x09, 0xb4, 0x6e, 0xcc, 0xcf, 0x73,
];

pub const GP_RANGE_DOMAIN_CLASS_ID: [u8; 16] = [
    0xc0, 0x41, 0x22, 0x5b, 0x1c, 0xa6, 0xd5, 0x11, 0x93, 0x1d, 0x00, 0x80, 0xc7, 0x1a, 0x32, 0x26,
];

pub const GP_FILE_DOMAIN_CLASS_ID: [u8; 16] = [
    0x3a, 0x8e, 0xdc, 0x3e, 0x87, 0xff, 0xe1, 0x47, 0xaf, 0x34, 0x09, 0xbb, 0x4c, 0xb2, 0x2d, 0xa9,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpCoverageFeatureClassDomain10_1 {
    pub version: i16,
    pub long_list: (i32, Vec<i32>),
    pub v2_tail: Option<(u16, i32)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpTopoDomain10_1 {
    CodedValue(GpCodedValueDomain10_1),
    FieldInfo {
        version: i16,
        coded_values: RuleSlot10_1<GpCodedValueDomain10_1>,
    },
    Composite {
        version: i16,
        raw_count: i32,
        domains: Vec<RuleSlot10_1<GpTopoDomain10_1>>,
    },
    DataElement {
        version: i16,
        raw_count: i32,
        strings: Vec<String>,
    },
    Coverage {
        version: i16,
        feature_class: RuleSlot10_1<GpCoverageFeatureClassDomain10_1>,
    },
    CoverageFeatureClass(GpCoverageFeatureClassDomain10_1),
    GdbAnnotation {
        version: i16,
    },
    CoverageAnnotation {
        version: i16,
    },
    CadAnnotation {
        version: i16,
    },
    RepresentationLayer {
        version: i16,
        v2_list: Option<(i32, Vec<i32>)>,
    },
    RaField(GpRaFieldDomain10_1),
    SaNeighborhood {
        version: i16,
        raw_count: i32,
        values: Vec<i32>,
    },
    SaRemap {
        version: i16,
        raw_count: i32,
        values: Vec<i32>,
    },
    SaName {
        version: i16,
        long: i32,
        short: u16,
    },
    SaTextTableName {
        version: i16,
        string: String,
    },
    SaGeoData(GpSaGeoDataDomain10_1),
    Numeric(GpNumericDomain10_1),
    Field(GpFieldDomain10_1),
    Tables {
        version: i16,
    },
    LayersAndTables {
        version: i16,
    },
    Route {
        version: i16,
    },
    RouteMeasureEvent {
        version: i16,
    },
    VirtualTable {
        version: i16,
    },
    QueryTableIds {
        version: i16,
    },
    QueryTableFields {
        version: i16,
    },
    RouteIdFields {
        version: i16,
    },
    MeasureFields {
        version: i16,
    },
    ArcInfoItem {
        version: i16,
        raw_count: i32,
        values: Vec<i32>,
        trailing_long: i32,
        trailing_shorts: [u16; 4],
    },
    FeatureClass {
        version: i16,
        raw_count: i32,
        values: Vec<i32>,
        shorts: [u16; 2],
        v2_shorts: Option<[u16; 4]>,
        v3_list: Option<(i32, Vec<i32>)>,
    },
    Dataset {
        version: i16,
        raw_count: i32,
        values: Vec<i32>,
        trailing_shorts: [u16; 4],
    },
    Workspace {
        version: i16,
        raw_count: i32,
        values: Vec<i32>,
    },
    GaSearchNeighborhood {
        version: i16,
        raw_count: i32,
        values: Vec<i32>,
    },
    Range {
        version: i16,
        flags: u32,
        bounds: [VariantValue10_1<Box<PropertyValueObjectStream10_1>>; 2],
    },
    File {
        version: i16,
        raw_count: i32,
        strings: Vec<String>,
    },
}

pub const GP_NUMERIC_DOMAIN_CLASS_ID: [u8; 16] = [
    0x80, 0xe1, 0xdd, 0xad, 0x22, 0x39, 0xf7, 0x48, 0x87, 0xc8, 0x34, 0x2f, 0xfa, 0xe4, 0x11, 0x61,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpNumericDomain10_1 {
    pub version: i16,
    pub first_short: u16,
    pub first_double_bits: u64,
    pub middle_shorts: [u16; 2],
    pub second_double_bits: u64,
}

pub const GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0x7f, 0x55, 0x10, 0xaa, 0x72, 0x0b, 0x35, 0x43, 0x90, 0xad, 0x00, 0x65, 0x5b, 0x0d, 0x8b, 0xbe,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaTopoFeaturesTypeName10_1 {
    pub version: i16,
    pub legacy_count: Option<i32>,
    pub legacy_entries: Vec<GpSaTopoFeaturesTypeEntry10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpSaTopoFeaturesTypeEntry10_1 {
    pub data_type: BookmarkNameEntry10_1,
    pub legacy_domain: Option<RuleSlot10_1<GpTopoDomain10_1>>,
    pub string: String,
    pub value: i32,
    pub uid: Option<RuleSlot10_1<UidBody10_1>>,
}

fn read_gp_domain_longs(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    class: &str,
) -> io::Result<(i32, Vec<i32>)> {
    let raw_count = reader.read_u32_le()? as i32;
    let count = raw_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 4 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{class} 条目数量超限"),
        ));
    }
    let values = (0..count)
        .map(|_| reader.read_u32_le().map(|value| value as i32))
        .collect::<io::Result<Vec<_>>>()?;
    Ok((raw_count, values))
}

fn read_gp_domain_strings(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    class: &str,
) -> io::Result<(i32, Vec<String>)> {
    let raw_count = reader.read_u32_le()? as i32;
    let count = raw_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 6 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{class} 字符串数量超限"),
        ));
    }
    let strings = (0..count)
        .map(|_| read_string_10_1(reader, max_bytes))
        .collect::<io::Result<Vec<_>>>()?;
    Ok((raw_count, strings))
}

fn read_gp_coverage_feature_class_domain(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<GpCoverageFeatureClassDomain10_1> {
    let version = read_gp_name_version(reader, 2, "GPCoverageFeatureClassDomain")?;
    let long_list = read_gp_domain_longs(reader, max_bytes, "GPCoverageFeatureClassDomain")?;
    let v2_tail = (version == 2)
        .then(|| -> io::Result<_> { Ok((reader.read_u16_le()?, reader.read_u32_le()? as i32)) })
        .transpose()?;
    Ok(GpCoverageFeatureClassDomain10_1 {
        version,
        long_list,
        v2_tail,
    })
}

fn read_gp_coded_value_domain(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<GpCodedValueDomain10_1> {
    let version = read_gp_name_version(reader, 1, "GPCodedValueDomain")?;
    let labels = read_gp_domain_strings(reader, max_bytes, "GPCodedValueDomain")?;
    let (raw_value_count, values) = read_gp_coded_value_list(reader, max_bytes, table, depth)?;
    Ok(GpCodedValueDomain10_1 {
        version,
        labels,
        raw_value_count,
        values,
    })
}

pub(super) fn read_gp_topo_domain_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<RuleSlot10_1<GpTopoDomain10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                table.registered_class(key).unwrap_or(class_id),
                GP_NUMERIC_DOMAIN_CLASS_ID
                    | GP_FILE_DOMAIN_CLASS_ID
                    | GP_RANGE_DOMAIN_CLASS_ID
                    | GP_WORKSPACE_DOMAIN_CLASS_ID
                    | GP_GA_SEARCH_NEIGHBORHOOD_DOMAIN_CLASS_ID
                    | GP_DATASET_DOMAIN_CLASS_ID
                    | GP_FEATURE_CLASS_DOMAIN_CLASS_ID
                    | GP_ARC_INFO_ITEM_DOMAIN_CLASS_ID
                    | GP_FIELD_DOMAIN_CLASS_ID
                    | GP_MEASURE_FIELDS_DOMAIN_CLASS_ID
                    | GP_ROUTE_ID_FIELDS_DOMAIN_CLASS_ID
                    | GP_QUERY_TABLE_IDS_DOMAIN_CLASS_ID
                    | GP_VIRTUAL_TABLE_DOMAIN_CLASS_ID
                    | GP_ROUTE_MEASURE_EVENT_DOMAIN_CLASS_ID
                    | GP_ROUTE_DOMAIN_CLASS_ID
                    | GP_LAYERS_AND_TABLES_DOMAIN_CLASS_ID
                    | GP_SA_GEO_DATA_DOMAIN_CLASS_ID
                    | GP_SA_TEXT_TABLE_NAME_DOMAIN_CLASS_ID
                    | GP_SA_NAME_DOMAIN_CLASS_ID
                    | GP_SA_REMAP_DOMAIN_CLASS_ID
                    | GP_SA_NEIGHBORHOOD_DOMAIN_CLASS_ID
                    | GP_RA_FIELD_DOMAIN_CLASS_ID
                    | GP_REPRESENTATION_LAYER_DOMAIN_CLASS_ID
                    | GP_COMPOSITE_DOMAIN_CLASS_ID
                    | GP_CODED_VALUE_DOMAIN_CLASS_ID
                    | GP_FIELD_INFO_DOMAIN_CLASS_ID
                    | GP_DATA_ELEMENT_DOMAIN_CLASS_ID
                    | GP_CAD_ANNO_DOMAIN_CLASS_ID
                    | GP_COV_ANNO_DOMAIN_CLASS_ID
                    | GP_COVERAGE_DOMAIN_CLASS_ID
                    | GP_COVERAGE_FEATURE_CLASS_DOMAIN_CLASS_ID
                    | GP_GDB_ANNO_DOMAIN_CLASS_ID
                    | GP_TABLES_DOMAIN_CLASS_ID
                    | GP_QUERY_TABLE_FIELDS_DOMAIN_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_NUMERIC_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::Numeric(GpNumericDomain10_1 {
            version: read_gp_name_version(reader, 1, "GPNumericDomain")?,
            first_short: reader.read_u16_le()?,
            first_double_bits: reader.read_f64_le()?.to_bits(),
            middle_shorts: [reader.read_u16_le()?, reader.read_u16_le()?],
            second_double_bits: reader.read_f64_le()?.to_bits(),
        }))),
        ObjectEntry10_1::NewObject {
            class_id: GP_GDB_ANNO_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::GdbAnnotation {
            version: read_gp_name_version(reader, 0, "GPGdbAnnoDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_COVERAGE_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPCoverageDomain")?;
            let entry = read_object_entry_10_1(reader, table)?;
            let body = match entry {
                ObjectEntry10_1::Null => None,
                ObjectEntry10_1::NewObject {
                    class_id: GP_COVERAGE_FEATURE_CLASS_DOMAIN_CLASS_ID,
                    ..
                } => Some(Box::new(read_gp_coverage_feature_class_domain(
                    reader, max_bytes,
                )?)),
                ObjectEntry10_1::BackReference { class_id, key }
                    if table.registered_class(key).unwrap_or(class_id)
                        == GP_COVERAGE_FEATURE_CLASS_DOMAIN_CLASS_ID =>
                {
                    None
                }
                _ => {
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "GPCoverageDomain 的 IGPCoverageFeatureClassDomain 类未支持",
                    ));
                }
            };
            Some(Box::new(GpTopoDomain10_1::Coverage {
                version,
                feature_class: RuleSlot10_1 { entry, body },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_COVERAGE_FEATURE_CLASS_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::CoverageFeatureClass(
            read_gp_coverage_feature_class_domain(reader, max_bytes)?,
        ))),
        ObjectEntry10_1::NewObject {
            class_id: GP_COV_ANNO_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::CoverageAnnotation {
            version: read_gp_name_version(reader, 0, "GPCovAnnoDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_CAD_ANNO_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::CadAnnotation {
            version: read_gp_name_version(reader, 0, "GPCadAnnoDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_CODED_VALUE_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::CodedValue(
            read_gp_coded_value_domain(reader, max_bytes, table, name_depth)?,
        ))),
        ObjectEntry10_1::NewObject {
            class_id: GP_FIELD_INFO_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPFieldInfoDomain")?;
            let entry = read_object_entry_10_1(reader, table)?;
            let body = match entry {
                ObjectEntry10_1::Null => None,
                ObjectEntry10_1::BackReference { class_id, key }
                    if table.registered_class(key).unwrap_or(class_id)
                        == GP_CODED_VALUE_DOMAIN_CLASS_ID =>
                {
                    None
                }
                ObjectEntry10_1::NewObject {
                    class_id: GP_CODED_VALUE_DOMAIN_CLASS_ID,
                    ..
                } => Some(Box::new(read_gp_coded_value_domain(
                    reader, max_bytes, table, name_depth,
                )?)),
                _ => {
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "GPFieldInfoDomain 的 IGPCodedValueDomain 类未支持",
                    ));
                }
            };
            Some(Box::new(GpTopoDomain10_1::FieldInfo {
                version,
                coded_values: RuleSlot10_1 { entry, body },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_COMPOSITE_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPCompositeDomain")?;
            let raw_count = reader.read_u32_le()? as i32;
            let count = raw_count.max(0) as usize;
            if count > reader.remaining().min(max_bytes) / 16 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPCompositeDomain 子域数量超限",
                ));
            }
            if count > 0 && name_depth == MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPCompositeDomain 嵌套层数超限",
                ));
            }
            let mut domains = Vec::new();
            for _ in 0..count {
                domains.push(read_gp_topo_domain_slot_10_1(
                    reader,
                    max_bytes,
                    table,
                    name_depth + 1,
                )?);
            }
            Some(Box::new(GpTopoDomain10_1::Composite {
                version,
                raw_count,
                domains,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_DATA_ELEMENT_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "DataElementDomain")?;
            let (raw_count, strings) =
                read_gp_domain_strings(reader, max_bytes, "DataElementDomain")?;
            Some(Box::new(GpTopoDomain10_1::DataElement {
                version,
                raw_count,
                strings,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_REPRESENTATION_LAYER_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 2, "GPRepresentationLayerDomain")?;
            let v2_list = (version == 2)
                .then(|| read_gp_domain_longs(reader, max_bytes, "GPRepresentationLayerDomain"))
                .transpose()?;
            Some(Box::new(GpTopoDomain10_1::RepresentationLayer {
                version,
                v2_list,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_RA_FIELD_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::RaField(GpRaFieldDomain10_1 {
            version: read_gp_name_version(reader, 1, "GPRAFieldDomain")?,
            long_list: read_gp_domain_longs(reader, max_bytes, "GPRAFieldDomain")?,
            shorts: [reader.read_u16_le()?, reader.read_u16_le()?],
            string_lists: [
                read_gp_domain_strings(reader, max_bytes, "GPRAFieldDomain")?,
                read_gp_domain_strings(reader, max_bytes, "GPRAFieldDomain")?,
            ],
        }))),
        ObjectEntry10_1::NewObject {
            class_id: GP_SA_NEIGHBORHOOD_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPSANeighborhoodDomain")?;
            let (raw_count, values) =
                read_gp_domain_longs(reader, max_bytes, "GPSANeighborhoodDomain")?;
            Some(Box::new(GpTopoDomain10_1::SaNeighborhood {
                version,
                raw_count,
                values,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_SA_REMAP_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPSARemapDomain")?;
            let (raw_count, values) = read_gp_domain_longs(reader, max_bytes, "GPSARemapDomain")?;
            Some(Box::new(GpTopoDomain10_1::SaRemap {
                version,
                raw_count,
                values,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_SA_NAME_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::SaName {
            version: read_gp_name_version(reader, 1, "GPSANameDomain")?,
            long: reader.read_u32_le()? as i32,
            short: reader.read_u16_le()?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_SA_TEXT_TABLE_NAME_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::SaTextTableName {
            version: read_gp_name_version(reader, 1, "GPSATextTableNameDomain")?,
            string: read_string_10_1(reader, max_bytes)?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_SA_GEO_DATA_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPSAGeoDataDomain")?;
            let raw_name_count = reader.read_u32_le()? as i32;
            let count = raw_name_count.max(0) as usize;
            if count > reader.remaining().min(max_bytes) / 16 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPSAGeoDataDomain 名称数量超限",
                ));
            }
            let mut names = Vec::new();
            for _ in 0..count {
                names.push(read_bookmark_name_slot_10_1(
                    reader, max_bytes, table, name_depth,
                )?);
            }
            let first_list = read_gp_domain_longs(reader, max_bytes, "GPSAGeoDataDomain")?;
            let second_list = read_gp_domain_longs(reader, max_bytes, "GPSAGeoDataDomain")?;
            let trailing_short = reader.read_u16_le()?;
            let trailing_string = read_string_10_1(reader, max_bytes)?;
            Some(Box::new(GpTopoDomain10_1::SaGeoData(
                GpSaGeoDataDomain10_1 {
                    version,
                    raw_name_count,
                    names,
                    first_list,
                    second_list,
                    trailing_short,
                    trailing_string,
                },
            )))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_TABLES_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::Tables {
            version: read_gp_name_version(reader, 1, "GPTablesDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_LAYERS_AND_TABLES_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::LayersAndTables {
            version: read_gp_name_version(reader, 1, "GPLayersAndTablesDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_ROUTE_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::Route {
            version: read_gp_name_version(reader, 1, "GPRouteDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_ROUTE_MEASURE_EVENT_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::RouteMeasureEvent {
            version: read_gp_name_version(reader, 1, "GPRouteMeasureEventDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_VIRTUAL_TABLE_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::VirtualTable {
            version: read_gp_name_version(reader, 1, "GPVirtualTableDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_QUERY_TABLE_IDS_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::QueryTableIds {
            version: read_gp_name_version(reader, 1, "GPQueryTableIDsDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_QUERY_TABLE_FIELDS_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::QueryTableFields {
            version: read_gp_name_version(reader, 1, "GPQueryTableFieldsDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_ROUTE_ID_FIELDS_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::RouteIdFields {
            version: read_gp_name_version(reader, 1, "GPRouteIDFieldsDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_MEASURE_FIELDS_DOMAIN_CLASS_ID,
            ..
        } => Some(Box::new(GpTopoDomain10_1::MeasureFields {
            version: read_gp_name_version(reader, 1, "GPMeasureFieldsDomain")?,
        })),
        ObjectEntry10_1::NewObject {
            class_id: GP_FIELD_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 4, "GPFieldDomain")?;
            let (raw_count, values) = read_gp_domain_longs(reader, max_bytes, "GPFieldDomain")?;
            let shorts = [reader.read_u16_le()?, reader.read_u16_le()?];
            let v2_strings = (version >= 2)
                .then(|| read_gp_domain_strings(reader, max_bytes, "GPFieldDomain"))
                .transpose()?;
            let v3_strings = (version >= 3)
                .then(|| read_gp_domain_strings(reader, max_bytes, "GPFieldDomain"))
                .transpose()?;
            let v4_short = (version >= 4).then(|| reader.read_u16_le()).transpose()?;
            Some(Box::new(GpTopoDomain10_1::Field(GpFieldDomain10_1 {
                version,
                raw_count,
                values,
                shorts,
                v2_strings,
                v3_strings,
                v4_short,
            })))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_ARC_INFO_ITEM_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPArcInfoItemDomain")?;
            let (raw_count, values) =
                read_gp_domain_longs(reader, max_bytes, "GPArcInfoItemDomain")?;
            let trailing_long = reader.read_u32_le()? as i32;
            let trailing_shorts = [
                reader.read_u16_le()?,
                reader.read_u16_le()?,
                reader.read_u16_le()?,
                reader.read_u16_le()?,
            ];
            Some(Box::new(GpTopoDomain10_1::ArcInfoItem {
                version,
                raw_count,
                values,
                trailing_long,
                trailing_shorts,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_FEATURE_CLASS_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 3, "GPFeatureClassDomain")?;
            let (raw_count, values) =
                read_gp_domain_longs(reader, max_bytes, "GPFeatureClassDomain")?;
            let shorts = [reader.read_u16_le()?, reader.read_u16_le()?];
            let v2_shorts = (version >= 2)
                .then(|| -> io::Result<_> {
                    Ok([
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                    ])
                })
                .transpose()?;
            let v3_list = (version >= 3)
                .then(|| read_gp_domain_longs(reader, max_bytes, "GPFeatureClassDomain"))
                .transpose()?;
            Some(Box::new(GpTopoDomain10_1::FeatureClass {
                version,
                raw_count,
                values,
                shorts,
                v2_shorts,
                v3_list,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_DATASET_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPDatasetDomain")?;
            let (raw_count, values) = read_gp_domain_longs(reader, max_bytes, "GPDatasetDomain")?;
            let trailing_shorts = [
                reader.read_u16_le()?,
                reader.read_u16_le()?,
                reader.read_u16_le()?,
                reader.read_u16_le()?,
            ];
            Some(Box::new(GpTopoDomain10_1::Dataset {
                version,
                raw_count,
                values,
                trailing_shorts,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_WORKSPACE_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPWorkspaceDomain")?;
            let (raw_count, values) = read_gp_domain_longs(reader, max_bytes, "GPWorkspaceDomain")?;
            Some(Box::new(GpTopoDomain10_1::Workspace {
                version,
                raw_count,
                values,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_GA_SEARCH_NEIGHBORHOOD_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPGASearchNeighborhoodDomain")?;
            let (raw_count, values) =
                read_gp_domain_longs(reader, max_bytes, "GPGASearchNeighborhoodDomain")?;
            Some(Box::new(GpTopoDomain10_1::GaSearchNeighborhood {
                version,
                raw_count,
                values,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_RANGE_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPRangeDomain")?;
            let flags = reader.read_u32_le()?;
            let max_units = u32::try_from(max_bytes / 2).unwrap_or(u32::MAX);
            let mut read_bound = || {
                read_value_with_objects_10_1(
                    reader,
                    max_units,
                    VariantObjectContext10_1::ObjectStream(table),
                    |reader, header, context| {
                        let (Some(key), VariantObjectContext10_1::ObjectStream(table)) =
                            (header.key, context)
                        else {
                            return Err(io::Error::new(
                                ErrorKind::InvalidData,
                                "GPRangeDomain 缺少对象流上下文",
                            ));
                        };
                        read_variant_object_body_10_1(
                            reader,
                            max_bytes,
                            table,
                            name_depth,
                            ObjectEntry10_1::NewObject {
                                class_id: header.class_id,
                                key,
                            },
                        )
                        .map(Box::new)
                    },
                )
            };
            let bounds = [read_bound()?, read_bound()?];
            Some(Box::new(GpTopoDomain10_1::Range {
                version,
                flags,
                bounds,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_FILE_DOMAIN_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPFileDomain")?;
            let (raw_count, strings) = read_gp_domain_strings(reader, max_bytes, "GPFileDomain")?;
            Some(Box::new(GpTopoDomain10_1::File {
                version,
                raw_count,
                strings,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPSATopoFeaturesTypeName 的 IGPDomain 类未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn is_gp_data_type_name(name: &BookmarkNameEntry10_1) -> bool {
    matches!(
        name,
        BookmarkNameEntry10_1::Null
            | BookmarkNameEntry10_1::GpDataTypeName(_)
            | BookmarkNameEntry10_1::GpMultiValueTypeName { .. }
            | BookmarkNameEntry10_1::GpCompositeDataTypeName { .. }
            | BookmarkNameEntry10_1::GpGraphDataTableTypeName { .. }
            | BookmarkNameEntry10_1::GpSaGeoDataTypeName { .. }
            | BookmarkNameEntry10_1::GpValueTableTypeName { .. }
            | BookmarkNameEntry10_1::GpGaValueTableTypeName { .. }
            | BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(_)
            | BookmarkNameEntry10_1::BackReference {
                class_id: GP_DATA_TYPE_NAME_CLASS_ID
                    | GP_MULTI_VALUE_TYPE_NAME_CLASS_ID
                    | GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID
                    | GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID
                    | GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID
                    | GP_VALUE_TABLE_TYPE_NAME_CLASS_ID
                    | GP_GA_VALUE_TABLE_TYPE_NAME_CLASS_ID
                    | GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
                ..
            }
    )
}

pub(crate) fn read_gp_sa_topo_features_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<GpSaTopoFeaturesTypeName10_1> {
    let version = read_gp_name_version(reader, 4, "GPSATopoFeaturesTypeName")?;
    let legacy_count = (version < 4)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let count = legacy_count.unwrap_or(0).max(0) as usize;
    if count > 0 && name_depth == MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPSATopoFeaturesTypeName 嵌套层数超限",
        ));
    }
    // 每条至少占一个 16 字节对象头、一个 6 字节空字符串及一个 LONG。
    let minimum_entry_bytes = if version == 2 { 26 } else { 42 };
    if count > reader.remaining().min(max_bytes) / minimum_entry_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPSATopoFeaturesTypeName 条目数量超限",
        ));
    }
    let mut legacy_entries = Vec::new();
    for _ in 0..count {
        let data_type = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
        if !is_gp_data_type_name(&data_type) {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPSATopoFeaturesTypeName 的 IGPDataTypeName 类未支持",
            ));
        }
        let legacy_domain = (version < 2)
            .then(|| read_gp_topo_domain_slot_10_1(reader, max_bytes, table, name_depth + 1))
            .transpose()?;
        let string = read_string_10_1(reader, max_bytes)?;
        let value = reader.read_u32_le()? as i32;
        let uid = (version == 3)
            .then(|| read_gp_uid_slot(reader, table))
            .transpose()?;
        legacy_entries.push(GpSaTopoFeaturesTypeEntry10_1 {
            data_type,
            legacy_domain,
            string,
            value,
            uid,
        });
    }
    Ok(GpSaTopoFeaturesTypeName10_1 {
        version,
        legacy_count,
        legacy_entries,
    })
}
