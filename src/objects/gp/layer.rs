//! ArcMap 10.1 地理处理图层、表视图与记录集。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::fields::{FIELD_CLASS_ID, FieldsBody10_1};
use crate::objects::property_set::{
    PropertySetObjectStream10_1, PropertyValueObjectStream10_1,
    read_padded_variant_object_stream_nested_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub struct GpCompositeLayerMembers10_1 {
    pub version: u16,
    pub base_version: u16,
    pub raw_count: i32,
    pub layers: Vec<RuleSlot10_1<GpLayer10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpFeatureLayerFields10_1 {
    pub version: u16,
    pub text: String,
    pub fid_set: RuleSlot10_1<crate::layers::feature_id_set::FeatureIdSetBody10_1>,
    pub table: Option<RuleSlot10_1<DeChild10_1>>,
    pub field_info: Option<RuleSlot10_1<GpCodedValueBody10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpFeatureRecordSetLayer10_1 {
    pub record_set: GpRecordSet10_1,
    pub layer_text: String,
    pub drawing: RuleSlot10_1<LayerDrawingDescription10_1>,
    pub templates: Option<RuleSlot10_1<crate::layers::annotate_props::EditTemplateManagerBody10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpRecordSet10_1 {
    pub records: RuleSlot10_1<RecordSet10_1>,
    pub v2: Option<(String, u16)>,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordSet10_1 {
    pub version: i16,
    pub fields: RuleSlot10_1<FieldsBody10_1>,
    pub raw_count: i32,
    pub rows: Vec<Record10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Record10_1 {
    pub version: i16,
    pub raw_count: i32,
    pub values: Vec<PropertyValueObjectStream10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpTableView10_1 {
    pub first_text: String,
    pub table: RuleSlot10_1<DeChild10_1>,
    pub second_text: String,
    pub fid_set: RuleSlot10_1<crate::layers::feature_id_set::FeatureIdSetBody10_1>,
    pub tail: Option<GpTableViewTail10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpTableViewTail10_1 {
    pub table: RuleSlot10_1<DeChild10_1>,
    pub field_info: RuleSlot10_1<GpCodedValueBody10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpRasterLayerFields10_1 {
    pub text: String,
    pub field: RuleSlot10_1<GpCodedValueBody10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpNaLayerFields10_1 {
    pub network: RuleSlot10_1<DeChild10_1>,
    pub definitions: Vec<RuleSlot10_1<crate::layers::na_class::NaClassDefinition10_1>>,
    pub linear_unit: RuleSlot10_1<GpCodedValueBody10_1>,
    pub agents: Vec<RuleSlot10_1<crate::layers::na_layer::NaLocatorFeatureAgent10_1>>,
    pub raw_short: u16,
    pub properties: [RuleSlot10_1<PropertySetObjectStream10_1>; 2],
    pub parameters: Option<RuleSlot10_1<crate::layers::na_layer::NaParameterArray10_1>>,
    pub tables: Option<Vec<RuleSlot10_1<GpCodedValueBody10_1>>>,
    pub tail_short: Option<u16>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpLayer10_1 {
    pub na: Option<Box<GpNaLayerFields10_1>>,
    pub raster: Option<GpRasterLayerFields10_1>,
    pub derived_version: Option<u16>,
    pub feature_layer: Option<GpFeatureLayerFields10_1>,
    pub composite: Option<GpCompositeLayerMembers10_1>,
    pub version: u16,
    pub gp_value_version: u16,
    pub gp_value_short: u16,
    pub name: String,
    pub area_of_interest: BookmarkEnvelopeEntry10_1,
    pub element: RuleSlot10_1<DeChild10_1>,
    pub legacy_layer: Option<RuleSlot10_1<crate::layers::layer_list::LayerBodyPrefix10_1>>,
}

pub(super) fn read_de_layer_version(
    reader: &mut Reader<'_>,
    max: u16,
    class: &str,
) -> io::Result<u16> {
    let version = reader.read_u16_le()?;
    if version > max {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{class} 版本超限"),
        ));
    }
    Ok(version)
}

pub(super) fn read_gp_layer_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpLayer10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                refs.registered_class(key).unwrap_or(class_id),
                GP_LAYER_CLASS_ID
                    | GP_COMPOSITE_LAYER_CLASS_ID
                    | GP_MOSAIC_LAYER_CLASS_ID
                    | GP_CADASTRAL_FABRIC_LAYER_CLASS_ID
                    | GP_GROUP_LAYER_CLASS_ID
                    | GP_NA_LAYER_CLASS_ID
                    | GP_TERRAIN_LAYER_CLASS_ID
                    | GP_TOPOLOGY_LAYER_CLASS_ID
                    | GP_NETWORK_DATASET_LAYER_CLASS_ID
                    | GP_LAS_DATASET_LAYER_CLASS_ID
                    | GP_RASTER_LAYER_CLASS_ID
                    | GP_TIN_LAYER_CLASS_ID
                    | GP_FEATURE_LAYER_CLASS_ID
                    | GP_RASTER_CATALOG_LAYER_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (GP_LAYER_CLASS_ID
                | GP_COMPOSITE_LAYER_CLASS_ID
                | GP_MOSAIC_LAYER_CLASS_ID
                | GP_CADASTRAL_FABRIC_LAYER_CLASS_ID
                | GP_GROUP_LAYER_CLASS_ID
                | GP_NA_LAYER_CLASS_ID
                | GP_TERRAIN_LAYER_CLASS_ID
                | GP_TOPOLOGY_LAYER_CLASS_ID
                | GP_NETWORK_DATASET_LAYER_CLASS_ID
                | GP_LAS_DATASET_LAYER_CLASS_ID
                | GP_RASTER_LAYER_CLASS_ID
                | GP_TIN_LAYER_CLASS_ID
                | GP_FEATURE_LAYER_CLASS_ID
                | GP_RASTER_CATALOG_LAYER_CLASS_ID),
            ..
        } => Some(Box::new(read_gp_layer_body(
            reader, max_bytes, refs, depth, class_id,
        )?)),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!("DELayer 的 IGPLayer 槽尚未支持：{entry:?}"),
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_layer_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    class_id: [u8; 16],
) -> io::Result<GpLayer10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(ErrorKind::InvalidData, "IGPLayer 嵌套过深"));
    }
    let derived_version = matches!(
        class_id,
        GP_TIN_LAYER_CLASS_ID
            | GP_TERRAIN_LAYER_CLASS_ID
            | GP_TOPOLOGY_LAYER_CLASS_ID
            | GP_NETWORK_DATASET_LAYER_CLASS_ID
            | GP_LAS_DATASET_LAYER_CLASS_ID
            | GP_RASTER_LAYER_CLASS_ID
    )
    .then(|| {
        let version = read_de_layer_version(reader, 1, "GP 图层派生类")?;
        if class_id == GP_LAS_DATASET_LAYER_CLASS_ID && version != 1 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "GPLasDatasetLayer 只接受版本 1",
            ));
        }
        Ok(version)
    })
    .transpose()?;
    let feature_layer_version = matches!(
        class_id,
        GP_FEATURE_LAYER_CLASS_ID | GP_RASTER_CATALOG_LAYER_CLASS_ID
    )
    .then(|| read_de_layer_version(reader, 2, "GPFeatureLayerBase"))
    .transpose()?;
    let composite_versions = matches!(
        class_id,
        GP_COMPOSITE_LAYER_CLASS_ID
            | GP_MOSAIC_LAYER_CLASS_ID
            | GP_CADASTRAL_FABRIC_LAYER_CLASS_ID
            | GP_GROUP_LAYER_CLASS_ID
            | GP_NA_LAYER_CLASS_ID
    )
    .then(|| {
        Ok::<_, io::Error>((
            if class_id == GP_NA_LAYER_CLASS_ID {
                {
                    let version = reader.read_u16_le()?;
                    if version as i16 > 3 {
                        return Err(io::Error::new(ErrorKind::InvalidData, "GPNALayer 版本超限"));
                    }
                    version
                }
            } else {
                read_de_layer_version(reader, 1, "GPCompositeLayer/GPMosaicLayer")?
            },
            read_de_layer_version(reader, 1, "GPCompositeLayerBase")?,
        ))
    })
    .transpose()?;
    let version = read_de_layer_version(reader, 2, "GPLayerBase")?;
    let gp_value_version = read_de_layer_version(reader, 1, "GPValue")?;
    let gp_value_short = reader.read_u16_le()?;
    let name = read_string_10_1(reader, max_bytes)?;
    let area_of_interest =
        read_surround_envelope_slot(reader, max_bytes, refs, "GPLayer IEnvelope 槽")?;
    let element = read_gp_data_element_child(reader, max_bytes, refs, depth)?;
    let legacy_layer = if version < 2 {
        // GP 层旧版在读取后释放这个 ILayer 槽，流中仍须完整消费。
        let entry = read_object_entry_10_1(reader, refs)?;
        let body = match entry {
            ObjectEntry10_1::NewObject { class_id, .. } => Some(Box::new(
                crate::layers::layer_list::read_complete_layer_body_10_1(
                    reader, class_id, max_bytes, refs,
                )?,
            )),
            _ => None,
        };
        Some(RuleSlot10_1 { entry, body })
    } else {
        None
    };
    let composite = if let Some((version, base_version)) = composite_versions {
        let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        let mut layers = Vec::new();
        for _ in 0..count {
            layers.push(read_gp_layer_slot(reader, max_bytes, refs, depth + 1)?);
        }
        Some(GpCompositeLayerMembers10_1 {
            version,
            base_version,
            raw_count,
            layers,
        })
    } else {
        None
    };
    let feature_layer = feature_layer_version
        .map(|version| read_gp_feature_layer_fields(reader, max_bytes, refs, depth, version))
        .transpose()?;
    let raster = if class_id == GP_RASTER_LAYER_CLASS_ID {
        Some(GpRasterLayerFields10_1 {
            text: read_string_10_1(reader, max_bytes)?,
            field: read_gp_coded_value_slot_of_class(
                reader,
                max_bytes,
                refs,
                depth,
                FIELD_CLASS_ID,
            )?,
        })
    } else {
        None
    };
    let na = if class_id == GP_NA_LAYER_CLASS_ID {
        let version = composite.as_ref().expect("GPNALayer 有组合层前缀").version as i16;
        Some(Box::new(read_gp_na_layer_fields(
            reader, max_bytes, refs, depth, version,
        )?))
    } else {
        None
    };
    Ok(GpLayer10_1 {
        na,
        raster,
        derived_version,
        feature_layer,
        composite,
        version,
        gp_value_version,
        gp_value_short,
        name,
        area_of_interest,
        element,
        legacy_layer,
    })
}

fn read_gp_na_layer_fields(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    version: i16,
) -> io::Result<GpNaLayerFields10_1> {
    use crate::layers::{
        na_class::read_na_class_definition_slot,
        na_layer::{
            NA_ATTRIBUTE_PARAMETER_VALUE_ARRAY_CLASS_ID, NA_LOCATOR_FEATURE_AGENT_CLASS_ID,
            read_na_locator_feature_agent_body, read_na_parameter_array,
        },
    };

    let network = read_gp_data_element_child(reader, max_bytes, refs, depth)?;
    if let ObjectEntry10_1::NewObject { class_id, .. }
    | ObjectEntry10_1::BackReference { class_id, .. } = network.entry
    {
        let class_id = match network.entry {
            ObjectEntry10_1::BackReference { key, .. } => {
                refs.registered_class(key).unwrap_or(class_id)
            }
            _ => class_id,
        };
        if class_id != DE_NETWORK_DATASET_CLASS_ID {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPNALayer 的 IDENetworkDataset 类尚未支持",
            ));
        }
    }
    let (_, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut definitions = Vec::new();
    for _ in 0..count {
        let (entry, body) = read_na_class_definition_slot(reader, max_bytes, refs)?;
        definitions.push(RuleSlot10_1 { entry, body });
    }
    let linear_unit =
        read_gp_coded_value_slot_of_class(reader, max_bytes, refs, depth, GP_LINEAR_UNIT_CLASS_ID)?;
    let (_, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut agents = Vec::new();
    for _ in 0..count {
        agents.push(read_typed_rule_slot(
            reader,
            refs,
            &[NA_LOCATOR_FEATURE_AGENT_CLASS_ID],
            |reader, _| read_na_locator_feature_agent_body(reader, max_bytes),
        )?);
    }
    let raw_short = reader.read_u16_le()?;
    let properties = [
        read_gp_property_set_slot(reader, max_bytes, refs)?,
        read_gp_property_set_slot(reader, max_bytes, refs)?,
    ];
    let parameters = (version >= 1)
        .then(|| {
            read_typed_rule_slot(
                reader,
                refs,
                &[NA_ATTRIBUTE_PARAMETER_VALUE_ARRAY_CLASS_ID],
                |reader, refs| read_na_parameter_array(reader, max_bytes, refs),
            )
        })
        .transpose()?;
    let tables = if version >= 2 {
        let (_, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        let mut tables = Vec::new();
        for _ in 0..count {
            tables.push(read_gp_coded_value_slot_of_class(
                reader,
                max_bytes,
                refs,
                depth,
                GP_TABLE_VIEW_CLASS_ID,
            )?);
        }
        Some(tables)
    } else {
        None
    };
    let tail_short = (version >= 3).then(|| reader.read_u16_le()).transpose()?;
    Ok(GpNaLayerFields10_1 {
        network,
        definitions,
        linear_unit,
        agents,
        raw_short,
        properties,
        parameters,
        tables,
        tail_short,
    })
}

fn read_gp_feature_layer_fields(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpFeatureLayerFields10_1> {
    let text = read_string_10_1(reader, max_bytes)?;
    let fid_set = read_gp_fid_set_slot(reader, refs)?;
    let (table, field_info) = if version >= 2 {
        (
            Some(read_gp_data_element_child(reader, max_bytes, refs, depth)?),
            Some(read_gp_coded_value_slot_of_class(
                reader,
                max_bytes,
                refs,
                depth,
                GP_FIELD_INFO_CLASS_ID,
            )?),
        )
    } else {
        (None, None)
    };
    Ok(GpFeatureLayerFields10_1 {
        version,
        text,
        fid_set,
        table,
        field_info,
    })
}

fn read_gp_fid_set_slot(
    reader: &mut Reader<'_>,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<crate::layers::feature_id_set::FeatureIdSetBody10_1>> {
    use crate::layers::feature_id_set::{FID_SET_CLASS_ID, read_fid_set_body_10_1};

    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == FID_SET_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: FID_SET_CLASS_ID,
            key,
        } => Some(Box::new(read_fid_set_body_10_1(reader, refs, key)?)),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GP 对象的 IFIDSet 类尚未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_feature_record_set_layer(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpFeatureRecordSetLayer10_1> {
    use crate::layers::annotate_props::{
        EDIT_TEMPLATE_MANAGER_CLASS_ID, read_edit_template_manager_body_10_1,
    };
    let record_set = read_gp_record_set(reader, max_bytes, refs, depth, version)?;
    let layer_text = read_string_10_1(reader, max_bytes)?;
    let drawing = read_layer_drawing_description_slot(reader, max_bytes, refs)?;
    let templates = if version >= 3 {
        let entry = read_object_entry_10_1(reader, refs)?;
        let body = match entry {
            ObjectEntry10_1::Null => None,
            ObjectEntry10_1::BackReference { class_id, key }
                if refs.registered_class(key).unwrap_or(class_id)
                    == EDIT_TEMPLATE_MANAGER_CLASS_ID =>
            {
                None
            }
            ObjectEntry10_1::NewObject {
                class_id: EDIT_TEMPLATE_MANAGER_CLASS_ID,
                key,
            } => {
                let parsed = read_edit_template_manager_body_10_1(reader, max_bytes, refs, key)?;
                if parsed.stop.is_some() {
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "GPFeatureRecordSetLayer 的编辑模板尚未读完",
                    ));
                }
                Some(Box::new(parsed))
            }
            _ => {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "GPFeatureRecordSetLayer 的编辑模板管理器类尚未支持",
                ));
            }
        };
        Some(RuleSlot10_1 { entry, body })
    } else {
        None
    };
    Ok(GpFeatureRecordSetLayer10_1 {
        record_set,
        layer_text,
        drawing,
        templates,
    })
}

pub(super) fn read_gp_record_set(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpRecordSet10_1> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == RECORD_SET_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: RECORD_SET_CLASS_ID,
            ..
        } => Some(Box::new(read_record_set(reader, max_bytes, refs, depth)?)),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPRecordSet 中的 RecordSet 类尚未支持",
            ));
        }
    };
    let v2 = if version >= 2 {
        Some((read_string_10_1(reader, max_bytes)?, reader.read_u16_le()?))
    } else {
        None
    };
    let text = read_string_10_1(reader, max_bytes)?;
    Ok(GpRecordSet10_1 {
        records: RuleSlot10_1 { entry, body },
        v2,
        text,
    })
}

fn read_record_set(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RecordSet10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(ErrorKind::InvalidData, "RecordSet 嵌套过深"));
    }
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(ErrorKind::InvalidData, "RecordSet 版本超限"));
    }
    let fields = read_gp_fields_slot(reader, max_bytes, refs, depth + 1)?;
    let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 6)?;
    let mut rows = Vec::new();
    for _ in 0..count {
        let version = reader.read_u16_le()? as i16;
        if version > 1 {
            return Err(io::Error::new(ErrorKind::InvalidData, "Record 版本超限"));
        }
        let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        let mut values = Vec::new();
        for _ in 0..count {
            values.push(read_padded_variant_object_stream_nested_10_1(
                reader,
                max_bytes,
                refs,
                depth + 1,
            )?);
        }
        rows.push(Record10_1 {
            version,
            raw_count,
            values,
        });
    }
    Ok(RecordSet10_1 {
        version,
        fields,
        raw_count,
        rows,
    })
}

pub(super) fn read_gp_table_view(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpTableView10_1> {
    let first_text = read_string_10_1(reader, max_bytes)?;
    let table = read_de_table_interface_slot(reader, max_bytes, refs, depth)?;
    let second_text = read_string_10_1(reader, max_bytes)?;
    let fid_set = read_gp_fid_set_slot(reader, refs)?;
    let tail = if version >= 2 {
        Some(GpTableViewTail10_1 {
            table: read_de_table_interface_slot(reader, max_bytes, refs, depth)?,
            field_info: read_gp_coded_value_slot_of_class(
                reader,
                max_bytes,
                refs,
                depth,
                GP_FIELD_INFO_CLASS_ID,
            )?,
        })
    } else {
        None
    };
    Ok(GpTableView10_1 {
        first_text,
        table,
        second_text,
        fid_set,
        tail,
    })
}

pub(super) fn read_gp_arc_info_items(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<(i32, Vec<RuleSlot10_1<GpCodedValueBody10_1>>)> {
    let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut items = Vec::new();
    for _ in 0..count {
        let entry = read_object_entry_10_1(reader, refs)?;
        match entry {
            ObjectEntry10_1::Null => {}
            ObjectEntry10_1::NewObject {
                class_id: GP_ARC_INFO_ITEM_CLASS_ID,
                ..
            } => {}
            ObjectEntry10_1::BackReference { class_id, key }
                if refs.registered_class(key).unwrap_or(class_id) == GP_ARC_INFO_ITEM_CLASS_ID => {}
            _ => {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "IGPArcInfoItem 槽包含不支持的类",
                ));
            }
        }
        items.push(read_gp_coded_value_entry(
            reader, max_bytes, refs, depth, entry,
        )?);
    }
    Ok((raw_count, items))
}
