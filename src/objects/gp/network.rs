//! ArcMap 10.1 网络数据集、权重与拓扑规则。

use super::*;
use crate::layers::feature_layer_tail::UidBody10_1;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::envelope::{SpatialReferenceEntry10_1, read_spatial_reference_entry_10_1};
use crate::objects::network_source_directions::{
    DirectionSlot10_1, NetworkAttributeEntryBody10_1, NetworkDirections10_1, NetworkSource10_1,
    TrafficData10_1, read_network_attribute_slot_10_1, read_network_directions_slot_10_1,
    read_network_source_slot_10_1, read_traffic_data_slot_10_1,
};
use crate::objects::property_set::PropertySetObjectStream10_1;
use crate::objects::string_array::{StringArraySlot10_1, read_string_array_slot_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub struct DeNetworkDataset10_1 {
    pub version: u16,
    pub geo_dataset_version: u16,
    pub dataset: DeDataset10_1,
    pub extent: BookmarkEnvelopeEntry10_1,
    pub spatial_reference: SpatialReferenceEntry10_1,
    pub name: String,
    pub initial_values: [u32; 6],
    pub directions: Option<DirectionSlot10_1<NetworkDirections10_1>>,
    pub properties: [RuleSlot10_1<PropertySetObjectStream10_1>; 2],
    pub sources: (i32, Vec<DirectionSlot10_1<NetworkSource10_1>>),
    pub attributes: (i32, Vec<DirectionSlot10_1<NetworkAttributeEntryBody10_1>>),
    pub evaluator_rows: (i32, Vec<DeNetworkEvaluatorRow10_1>),
    pub extra_name: String,
    pub attribute_flag: u32,
    pub extra_attribute: Option<DirectionSlot10_1<NetworkAttributeEntryBody10_1>>,
    pub values: (i32, Vec<u32>),
    pub extra_value: Option<u32>,
    pub traffic: Option<DeNetworkTraffic10_1>,
    pub final_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeNetworkEvaluatorRow10_1 {
    pub values: [u32; 4],
    pub uid: RuleSlot10_1<UidBody10_1>,
    pub properties: RuleSlot10_1<PropertySetObjectStream10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeNetworkTraffic10_1 {
    pub values: [u32; 3],
    pub data: Option<DirectionSlot10_1<TrafficData10_1>>,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeGeometricNetwork10_1 {
    pub metadata: Option<(i32, String, StringArraySlot10_1)>,
    pub raw_counts: Option<[i32; 3]>,
    pub rules: Vec<RuleSlot10_1<ConnectivityRule10_1>>,
    pub weights: Vec<RuleSlot10_1<NetWeight10_1>>,
    pub associations: Vec<RuleSlot10_1<NetWeight10_1>>,
    pub v4: Option<(u16, [u64; 2])>,
    pub v5: Option<[i32; 2]>,
    pub v6: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConnectivityRule10_1 {
    Edge {
        version: u16,
        name: String,
        longs: [i32; 8],
        raw_count: i32,
        pairs: Vec<[i32; 2]>,
    },
    Junction {
        version: u16,
        name: String,
        longs: [i32; 10],
        short: u16,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum NetWeight10_1 {
    Weight {
        version: u16,
        raw_long: i32,
        name: String,
        trailing_longs: [i32; 2],
    },
    Association {
        version: u16,
        raw_long: i32,
        strings: [String; 2],
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct TopologyRule10_1 {
    pub version: u16,
    pub base_version: u16,
    pub base_name: String,
    pub base_longs: [i32; 2],
    pub strings: [String; 2],
    pub longs: [i32; 4],
    pub shorts: [u16; 5],
    pub trailing_long: i32,
}

fn read_network_dataset_list<T>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    min_size: usize,
    mut read: impl FnMut(&mut Reader<'_>) -> io::Result<T>,
) -> io::Result<(i32, Vec<T>)> {
    let raw_count = reader.read_u32_le()? as i32;
    let count = raw_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / min_size {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DENetworkDataset 列表数量超限",
        ));
    }
    let mut rows = Vec::new();
    for _ in 0..count {
        rows.push(read(reader)?);
    }
    Ok((raw_count, rows))
}

pub(super) fn read_de_network_dataset(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeNetworkDataset10_1> {
    let version = reader.read_u16_le()?;
    if !(1..=4).contains(&version) {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DENetworkDataset 版本超限",
        ));
    }
    let geo_dataset_version = read_de_layer_version(reader, 1, "DEGeoDataset")?;
    let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth)?;
    let extent = read_surround_envelope_slot(reader, max_bytes, refs, "DENetworkDataset 范围")?;
    let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, refs)?;
    let name = read_string_10_1(reader, max_bytes)?;
    let mut initial_values = [0; 6];
    for value in &mut initial_values {
        *value = reader.read_u32_le()?;
    }
    let directions = (initial_values[5] != 0)
        .then(|| read_network_directions_slot_10_1(reader, max_bytes, refs))
        .transpose()?;
    let properties = [
        read_gp_property_set_slot(reader, max_bytes, refs)?,
        read_gp_property_set_slot(reader, max_bytes, refs)?,
    ];
    let sources = read_network_dataset_list(reader, max_bytes, 16, |r| {
        read_network_source_slot_10_1(r, max_bytes, refs)
    })?;
    let attributes = read_network_dataset_list(reader, max_bytes, 16, |r| {
        read_network_attribute_slot_10_1(r, max_bytes, refs)
    })?;
    let evaluator_rows = read_network_dataset_list(reader, max_bytes, 48, |r| {
        let values = [
            r.read_u32_le()?,
            r.read_u32_le()?,
            r.read_u32_le()?,
            r.read_u32_le()?,
        ];
        let uid = read_gp_uid_slot(r, refs)?;
        let properties = read_gp_property_set_slot(r, max_bytes, refs)?;
        Ok(DeNetworkEvaluatorRow10_1 {
            values,
            uid,
            properties,
        })
    })?;
    let extra_name = read_string_10_1(reader, max_bytes)?;
    let attribute_flag = reader.read_u32_le()?;
    let extra_attribute = (attribute_flag != 0)
        .then(|| read_network_attribute_slot_10_1(reader, max_bytes, refs))
        .transpose()?;
    let values = read_network_dataset_list(reader, max_bytes, 4, |r| r.read_u32_le())?;
    let extra_value = (version >= 2).then(|| reader.read_u32_le()).transpose()?;
    let traffic = (version >= 3)
        .then(|| -> io::Result<_> {
            let values = [
                reader.read_u32_le()?,
                reader.read_u32_le()?,
                reader.read_u32_le()?,
            ];
            let data = (values[2] != 0)
                .then(|| read_traffic_data_slot_10_1(reader, max_bytes, refs))
                .transpose()?;
            let name = read_string_10_1(reader, max_bytes)?;
            Ok(DeNetworkTraffic10_1 { values, data, name })
        })
        .transpose()?;
    let final_name = (version == 4)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;
    Ok(DeNetworkDataset10_1 {
        version,
        geo_dataset_version,
        dataset,
        extent,
        spatial_reference,
        name,
        initial_values,
        directions,
        properties,
        sources,
        attributes,
        evaluator_rows,
        extra_name,
        attribute_flag,
        extra_attribute,
        values,
        extra_value,
        traffic,
        final_name,
    })
}

pub(super) fn read_de_geometric_network(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    version: u16,
) -> io::Result<DeGeometricNetwork10_1> {
    let metadata = if version >= 2 {
        Some((
            reader.read_u32_le()? as i32,
            read_string_10_1(reader, max_bytes)?,
            read_string_array_slot_10_1(reader, max_bytes, refs)?,
        ))
    } else {
        None
    };
    let mut rules = Vec::new();
    let mut weights = Vec::new();
    let mut associations = Vec::new();
    let raw_counts = if version >= 3 {
        let (raw_rules, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        for _ in 0..count {
            rules.push(read_connectivity_rule_slot(reader, max_bytes, refs)?);
        }
        let (raw_weights, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        for _ in 0..count {
            weights.push(read_net_weight_slot(
                reader,
                max_bytes,
                refs,
                NET_WEIGHT_CLASS_ID,
            )?);
        }
        let (raw_associations, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        for _ in 0..count {
            associations.push(read_net_weight_slot(
                reader,
                max_bytes,
                refs,
                NET_WEIGHT_ASSOCIATION_CLASS_ID,
            )?);
        }
        Some([raw_rules, raw_weights, raw_associations])
    } else {
        None
    };
    let v4 = if version >= 4 {
        Some((
            reader.read_u16_le()?,
            [
                reader.read_f64_le()?.to_bits(),
                reader.read_f64_le()?.to_bits(),
            ],
        ))
    } else {
        None
    };
    let v5 = if version >= 5 {
        Some([reader.read_u32_le()? as i32, reader.read_u32_le()? as i32])
    } else {
        None
    };
    let v6 = (version >= 6).then(|| reader.read_u16_le()).transpose()?;
    Ok(DeGeometricNetwork10_1 {
        metadata,
        raw_counts,
        rules,
        weights,
        associations,
        v4,
        v5,
        v6,
    })
}

fn read_connectivity_rule_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<ConnectivityRule10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                refs.registered_class(key).unwrap_or(class_id),
                EDGE_CONNECTIVITY_RULE_CLASS_ID | JUNCTION_CONNECTIVITY_RULE_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (EDGE_CONNECTIVITY_RULE_CLASS_ID | JUNCTION_CONNECTIVITY_RULE_CLASS_ID),
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "网络连接规则版本超限",
                ));
            }
            let name = read_string_10_1(reader, max_bytes)?;
            let body = if class_id == EDGE_CONNECTIVITY_RULE_CLASS_ID {
                let mut longs = [0; 8];
                for value in &mut longs {
                    *value = reader.read_u32_le()? as i32;
                }
                let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 8)?;
                if count > 64 {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "边连接规则条目超过原生数组容量",
                    ));
                }
                let mut pairs = Vec::new();
                for _ in 0..count {
                    pairs.push([reader.read_u32_le()? as i32, reader.read_u32_le()? as i32]);
                }
                ConnectivityRule10_1::Edge {
                    version,
                    name,
                    longs,
                    raw_count,
                    pairs,
                }
            } else {
                let mut longs = [0; 10];
                for value in &mut longs {
                    *value = reader.read_u32_le()? as i32;
                }
                ConnectivityRule10_1::Junction {
                    version,
                    name,
                    longs,
                    short: reader.read_u16_le()?,
                }
            };
            Some(Box::new(body))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IConnectivityRule 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_net_weight_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    expected_class: [u8; 16],
) -> io::Result<RuleSlot10_1<NetWeight10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == expected_class =>
        {
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } if class_id == expected_class => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "网络权重对象版本超限",
                ));
            }
            let raw_long = reader.read_u32_le()? as i32;
            let first = read_bstr_string_10_1(reader, max_bytes)?;
            let value = if expected_class == NET_WEIGHT_CLASS_ID {
                NetWeight10_1::Weight {
                    version,
                    raw_long,
                    name: first,
                    trailing_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
                }
            } else {
                NetWeight10_1::Association {
                    version,
                    raw_long,
                    strings: [first, read_bstr_string_10_1(reader, max_bytes)?],
                }
            };
            Some(Box::new(value))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "网络权重槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_topology_rule_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<TopologyRule10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == TOPOLOGY_RULE_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: TOPOLOGY_RULE_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            let base_version = reader.read_u16_le()?;
            if version > 1 || base_version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "TopologyRule 或 Rule 版本超限",
                ));
            }
            let base_name = read_string_10_1(reader, max_bytes)?;
            let base_longs = [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32];
            let strings = [
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ];
            let mut longs = [0; 4];
            for value in &mut longs {
                *value = reader.read_u32_le()? as i32;
            }
            let mut shorts = [0; 5];
            for value in &mut shorts {
                *value = reader.read_u16_le()?;
            }
            Some(Box::new(TopologyRule10_1 {
                version,
                base_version,
                base_name,
                base_longs,
                strings,
                longs,
                shorts,
                trailing_long: reader.read_u32_le()? as i32,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "ITopologyRule 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}
