//! ArcMap 10.1 地理处理编码值的类分派与回引校验。

use super::*;
use crate::layers::image_server_rules::{RuleSlot10_1, read_raster_type_slot_10_1};
use crate::objects::envelope::read_spatial_reference_entry_10_1;
use crate::objects::fields::{FIELD_CLASS_ID, read_field_body_10_1};
use crate::objects::property_set::{
    read_padded_variant_object_stream_nested_10_1, read_variant_object_stream_value_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub(super) fn read_gp_coded_value_list(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<(i32, Vec<RuleSlot10_1<GpCodedValueBody10_1>>)> {
    let (raw_value_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
    let mut values = Vec::new();
    for _ in 0..count {
        values.push(read_gp_coded_value_slot(reader, max_bytes, table, depth)?);
    }
    Ok((raw_value_count, values))
}

pub(super) fn read_gp_coded_value_count(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    min_row_bytes: usize,
) -> io::Result<(i32, usize)> {
    let raw_count = reader.read_u32_le()? as i32;
    let count = raw_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / min_row_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "IGPValue 列表数量超限",
        ));
    }
    Ok((raw_count, count))
}

pub(super) fn read_gp_coded_value_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpCodedValueBody10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    read_gp_coded_value_entry(reader, max_bytes, table, depth, entry)
}

pub(super) fn read_gp_coded_value_entry(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    entry: ObjectEntry10_1,
) -> io::Result<RuleSlot10_1<GpCodedValueBody10_1>> {
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                table.registered_class(key).unwrap_or(class_id),
                DE_LAYER_CLASS_ID
                    | DE_CAD_DRAWING_DATASET_CLASS_ID
                    | DE_WORKSPACE_CLASS_ID
                    | DE_FEATURE_CLASS_CLASS_ID
                    | DE_SHAPE_FILE_CLASS_ID
                    | DE_VPF_COVERAGE_CLASS_ID
                    | DE_FEATURE_DATASET_CLASS_ID
                    | DE_COVERAGE_CLASS_ID
                    | DE_SERVER_CONNECTION_CLASS_ID
                    | DE_GEO_DATA_SERVER_CLASS_ID
                    | DE_MAP_SERVER_CLASS_ID
                    | DE_GLOBE_SERVER_CLASS_ID
                    | DE_GP_SERVER_CLASS_ID
                    | DE_IMAGE_SERVER_CLASS_ID
                    | DE_WCS_COVERAGE_CLASS_ID
                    | DE_WMS_MAP_CLASS_ID
                    | DE_TIN_CLASS_ID
                    | DE_LAS_DATASET_CLASS_ID
                    | DE_TOPOLOGY_CLASS_ID
                    | DE_GEOMETRIC_NETWORK_CLASS_ID
                    | DE_CATALOG_DATASET_CLASS_ID
                    | DE_SCHEMATIC_DIAGRAM_CLASS_ID
                    | DE_SCHEMATIC_DATASET_CLASS_ID
                    | DE_SCHEMATIC_FOLDER_CLASS_ID
                    | DE_TOOL_CLASS_ID
                    | DE_TOOLBOX_CLASS_ID
                    | DE_RASTER_DATASET_CLASS_ID
                    | DE_COVERAGE_FEATURE_CLASS_ID
                    | DE_FEATURE_CLASS_INFO_CLASS_ID
                    | DE_RASTER_CATALOG_INFO_CLASS_ID
                    | DE_RASTER_CATALOG_CLASS_ID
                    | DE_RASTER_BAND_CLASS_ID
                    | DE_MOSAIC_DATASET_CLASS_ID
                    | DE_CADASTRAL_FABRIC_CLASS_ID
                    | DE_NETWORK_DATASET_CLASS_ID
                    | DE_TERRAIN_CLASS_ID
                    | DE_ADDRESS_LOCATOR_CLASS_ID
                    | DE_REPRESENTATION_CLASS_ID
                    | DE_TABLE_CLASS_ID
                    | INDEX_CLASS_ID
                    | DE_FILE_CLASS_ID
                    | DE_FOLDER_CLASS_ID
                    | DE_MAP_DOCUMENT_CLASS_ID
                    | DE_DISK_CONNECTION_CLASS_ID
                    | DE_CATALOG_ROOT_CLASS_ID
                    | DE_REMOTE_DATABASE_FOLDER_CLASS_ID
                    | DE_SPATIAL_REFERENCES_FOLDER_CLASS_ID
                    | DE_PRJ_FILE_CLASS_ID
                    | DE_TEXT_FILE_CLASS_ID
                    | DE_DBASE_TABLE_CLASS_ID
                    | DE_VPF_TABLE_CLASS_ID
                    | DE_ARC_INFO_TABLE_CLASS_ID
                    | DE_TABLE_INFO_CLASS_ID
                    | DE_RELATIONSHIP_CLASS_CLASS_ID
                    | DE_RELATIONSHIP_CLASS_INFO_CLASS_ID
                    | MD_VARIABLE_CLASS_ID
                    | GP_STRING_CLASS_ID
                    | GP_TABLE_VIEW_CLASS_ID
                    | GP_RECORD_SET_CLASS_ID
                    | GP_FEATURE_RECORD_SET_LAYER_CLASS_ID
                    | GP_FIELD_MAPPING_CLASS_ID
                    | GP_RASTER_FORMULATED_CLASS_ID
                    | GP_RASTER_BUILDER_CLASS_ID
                    | GP_TERRAIN_LAYER_CLASS_ID
                    | GP_TOPOLOGY_LAYER_CLASS_ID
                    | GP_NETWORK_DATASET_LAYER_CLASS_ID
                    | GP_LAS_DATASET_LAYER_CLASS_ID
                    | GP_RASTER_LAYER_CLASS_ID
                    | GP_TIN_LAYER_CLASS_ID
                    | GP_FEATURE_LAYER_CLASS_ID
                    | GP_RASTER_CATALOG_LAYER_CLASS_ID
                    | GP_LAYER_CLASS_ID
                    | GP_COMPOSITE_LAYER_CLASS_ID
                    | GP_MOSAIC_LAYER_CLASS_ID
                    | GP_CADASTRAL_FABRIC_LAYER_CLASS_ID
                    | GP_GROUP_LAYER_CLASS_ID
                    | GP_NA_LAYER_CLASS_ID
                    | GP_RASTER_DATA_LAYER_CLASS_ID
                    | GP_RASTER_DATA_CLASS_ID
                    | GP_POINT_CLASS_ID
                    | GP_REPLICA_CLASS_ID
                    | GP_REPLICA_DESCRIPTION_CLASS_ID
                    | GP_REPLICA_DATASET_CLASS_ID
                    | GP_LINE_CLASS_ID
                    | GP_POLYGON_CLASS_ID
                    | GP_CELL_SIZE_XY_CLASS_ID
                    | GP_SA_CELL_SIZE_CLASS_ID
                    | GP_WORKSPACE_EXTENSION_CLASS_ID
                    | GP_DATA_FILE_CLASS_ID
                    | GP_ADDRESS_LOCATOR_STYLE_CLASS_ID
                    | GP_FIELD_INFO_EX_CLASS_ID
                    | GP_FIELD_INFO_CLASS_ID
                    | GP_3DA_DECIMATE_CLASS_ID
                    | GP_3DA_INTERPOLATE_CLASS_ID
                    | GP_NA_HIERARCHY_SETTINGS_CLASS_ID
                    | NA_CLASS_FIELD_MAP_CLASS_ID
                    | GP_ARC_INFO_ITEM_CLASS_ID
                    | GP_ANALYSIS_CELL_SIZE_CLASS_ID
                    | GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID
                    | GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID
                    | GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID
                    | GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID
                    | GP_RASTER_CALCULATOR_EXPRESSION_CLASS_ID
                    | GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID
                    | GP_SA_WEIGHTED_SUM_CLASS_ID
                    | GP_SA_EXTRACT_VALUES_CLASS_ID
                    | GP_SA_FUZZY_FUNCTION_CLASS_ID
                    | GP_SA_REMAP_CLASS_ID
                    | GP_SA_NUMBER_REMAP_CLASS_ID
                    | GP_SA_HORIZONTAL_FACTOR_CLASS_ID
                    | GP_SA_VERTICAL_FACTOR_CLASS_ID
                    | GP_SA_NEIGHBORHOOD_CLASS_ID
                    | GP_SA_TIME_CONFIGURATION_CLASS_ID
                    | GP_SA_SEMI_VARIOGRAM_CLASS_ID
                    | GP_SA_STRING_REMAP_CLASS_ID
                    | GP_SA_RADIUS_CLASS_ID
                    | GP_EVALUATION_SCALE_CLASS_ID
                    | GP_SA_MAP_ALGEBRA_EXP_CLASS_ID
                    | GP_ENVELOPE_CLASS_ID
                    | GP_EXTENT_CLASS_ID
                    | GP_SPATIAL_REFERENCE_CLASS_ID
                    | GP_COORDINATE_SYSTEM_CLASS_ID
                    | GP_XY_DOMAIN_CLASS_ID
                    | GP_Z_DOMAIN_CLASS_ID
                    | GP_M_DOMAIN_CLASS_ID
                    | GP_SQL_EXPRESSION_CLASS_ID
                    | GP_INFO_EXPRESSION_CLASS_ID
                    | GP_CALCULATOR_EXPRESSION_CLASS_ID
                    | GP_ROUTE_MEASURE_EVENT_PROPERTIES_CLASS_ID
                    | GP_ENCRYPTED_STRING_CLASS_ID
                    | GP_LONG_CLASS_ID
                    | GP_DOUBLE_CLASS_ID
                    | FIELD_CLASS_ID
                    | XML_INDEX_CLASS_ID
                    | XML_INDEX_TAGS_CLASS_ID
                    | XML_INDEX_TAG_CLASS_ID
                    | GP_BOOLEAN_CLASS_ID
                    | FME_DATASET_CLASS_ID
                    | GP_DATE_CLASS_ID
                    | GP_LINEAR_UNIT_CLASS_ID
                    | GP_AREAL_UNIT_CLASS_ID
                    | GP_VARIANT_CLASS_ID
                    | GP_MULTI_VALUE_CLASS_ID
                    | GP_SA_TOPO_FEATURES_CLASS_ID
                    | GP_VALUE_TABLE_CLASS_ID
                    | GP_RANDOM_NUMBER_GENERATOR_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_LAYER_CLASS_ID,
            ..
        } => {
            let slot = read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)?;
            let Some(body) = slot.body else {
                return Err(io::Error::new(ErrorKind::InvalidData, "DELayer 缺少对象体"));
            };
            let DeChild10_1::Layer {
                version, element, ..
            } = body.as_ref()
            else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "DELayer 对象体不匹配",
                ));
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version: *version,
                base_version: element.gp_value_version,
                base_short: element.gp_value_short,
                value: GpCodedValue10_1::LayerDataElement(body),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_CAD_DRAWING_DATASET_CLASS_ID,
            ..
        } => {
            let slot = read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)?;
            let Some(element) = slot.body else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "DECadDrawingDataset 缺少对象体",
                ));
            };
            let DeChild10_1::CadDrawingDataset {
                version, dataset, ..
            } = element.as_ref()
            else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "DECadDrawingDataset 对象体不匹配",
                ));
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version: *version,
                base_version: dataset.element.gp_value_version,
                base_short: dataset.element.gp_value_short,
                value: GpCodedValue10_1::CadDrawingDataElement(element),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_WORKSPACE_CLASS_ID,
            ..
        } => {
            let workspace = read_de_workspace(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: workspace.version,
                base_version: workspace.element.gp_value_version,
                base_short: workspace.element.gp_value_short,
                value: GpCodedValue10_1::WorkspaceDataElement(Box::new(workspace)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                DE_FEATURE_CLASS_CLASS_ID
                | DE_SHAPE_FILE_CLASS_ID
                | DE_COVERAGE_FEATURE_CLASS_ID
                | DE_FEATURE_CLASS_INFO_CLASS_ID
                | DE_RASTER_CATALOG_INFO_CLASS_ID
                | DE_RASTER_CATALOG_CLASS_ID,
            ..
        } => {
            let slot = read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)?;
            let Some(body) = slot.body else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "要素类数据元素缺少对象体",
                ));
            };
            let DeChild10_1::FeatureClass {
                derived_version,
                version,
                table,
                ..
            } = body.as_ref()
            else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "要素类数据元素对象体不匹配",
                ));
            };
            let dataset = match table {
                DeFeatureClassTable10_1::Extended(table) => &table.dataset,
                DeFeatureClassTable10_1::Compact(table) => &table.dataset,
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version: derived_version.unwrap_or(*version),
                base_version: dataset.element.gp_value_version,
                base_short: dataset.element.gp_value_short,
                value: GpCodedValue10_1::FeatureClassDataElement(body),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                DE_FILE_CLASS_ID
                | DE_FOLDER_CLASS_ID
                | DE_MAP_DOCUMENT_CLASS_ID
                | DE_DISK_CONNECTION_CLASS_ID
                | DE_CATALOG_ROOT_CLASS_ID
                | DE_REMOTE_DATABASE_FOLDER_CLASS_ID
                | DE_SPATIAL_REFERENCES_FOLDER_CLASS_ID,
            ..
        } => {
            let (version, element) = read_de_file_system_body(reader, max_bytes, table, depth)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: element.gp_value_version,
                base_short: element.gp_value_short,
                value: GpCodedValue10_1::FileDataElement(Box::new(element)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_PRJ_FILE_CLASS_ID,
            ..
        } => {
            let (version, element) = read_de_file_system_body(reader, max_bytes, table, depth)?;
            let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, table)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: element.gp_value_version,
                base_short: element.gp_value_short,
                value: GpCodedValue10_1::ProjectionFile {
                    element: Box::new(element),
                    spatial_reference: Box::new(spatial_reference),
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_TEXT_FILE_CLASS_ID,
            ..
        } => {
            let (version, base) = read_de_text_file_body(reader, max_bytes, table, depth)?;
            let element = match &base {
                DeTextFileBase10_1::Element(element) => element,
                DeTextFileBase10_1::Table(table) => &table.dataset.element,
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: element.gp_value_version,
                base_short: element.gp_value_short,
                value: GpCodedValue10_1::TextFile(Box::new(base)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id
                @ (DE_DBASE_TABLE_CLASS_ID | DE_VPF_TABLE_CLASS_ID | DE_ARC_INFO_TABLE_CLASS_ID),
            ..
        } => {
            let (version, body) = read_de_file_table_body(reader, max_bytes, table, depth)?;
            let base_version = body.dataset.element.gp_value_version;
            let base_short = body.dataset.element.gp_value_short;
            let value = if class_id == DE_ARC_INFO_TABLE_CLASS_ID {
                let (raw_item_count, items) =
                    read_gp_arc_info_items(reader, max_bytes, table, depth + 1)?;
                GpCodedValue10_1::ArcInfoTable {
                    table: Box::new(body),
                    raw_item_count,
                    items,
                }
            } else {
                GpCodedValue10_1::FileTable(Box::new(body))
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version,
                base_short,
                value,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_TABLE_INFO_CLASS_ID,
            ..
        } => {
            let body = read_de_compact_table(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.table_version,
                base_version: body.dataset.element.gp_value_version,
                base_short: body.dataset.element.gp_value_short,
                value: GpCodedValue10_1::FileTable(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (DE_RELATIONSHIP_CLASS_CLASS_ID | DE_RELATIONSHIP_CLASS_INFO_CLASS_ID),
            ..
        } => {
            let body = read_de_relationship_class(reader, class_id, max_bytes, table, depth + 1)?;
            let dataset = match &body.base {
                DeRelationshipBase10_1::Dataset(dataset) => dataset,
                DeRelationshipBase10_1::Table(table) => &table.dataset,
                DeRelationshipBase10_1::CompactTable(table) => &table.dataset,
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.version,
                base_version: dataset.element.gp_value_version,
                base_short: dataset.element.gp_value_short,
                value: GpCodedValue10_1::RelationshipClassDataElement(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (DE_VPF_COVERAGE_CLASS_ID
                | DE_FEATURE_DATASET_CLASS_ID
                | DE_COVERAGE_CLASS_ID
                | DE_TIN_CLASS_ID
                | DE_LAS_DATASET_CLASS_ID
                | DE_TOPOLOGY_CLASS_ID
                | DE_RASTER_DATASET_CLASS_ID
                | DE_GEOMETRIC_NETWORK_CLASS_ID
                | DE_CATALOG_DATASET_CLASS_ID
                | DE_SCHEMATIC_DIAGRAM_CLASS_ID),
            ..
        } => {
            let slot = read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)?;
            let Some(body) = slot.body else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "地理数据元素缺少对象体",
                ));
            };
            let (version, dataset) = match body.as_ref() {
                DeChild10_1::FeatureDataset {
                    version, dataset, ..
                }
                | DeChild10_1::Coverage {
                    version, dataset, ..
                }
                | DeChild10_1::Tin {
                    version, dataset, ..
                }
                | DeChild10_1::LasDataset {
                    version, dataset, ..
                }
                | DeChild10_1::Topology {
                    version, dataset, ..
                }
                | DeChild10_1::RasterDataset {
                    version, dataset, ..
                }
                | DeChild10_1::GeometricNetwork {
                    version, dataset, ..
                }
                | DeChild10_1::CatalogDataset {
                    version, dataset, ..
                } => (*version, dataset),
                DeChild10_1::SchematicDiagram { dataset, .. } => (1, dataset),
                _ => {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "地理数据元素对象体不匹配",
                    ));
                }
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: dataset.element.gp_value_version,
                base_short: dataset.element.gp_value_short,
                value: match class_id {
                    DE_COVERAGE_CLASS_ID => GpCodedValue10_1::CoverageDataElement(body),
                    DE_VPF_COVERAGE_CLASS_ID | DE_FEATURE_DATASET_CLASS_ID => {
                        GpCodedValue10_1::FeatureDatasetDataElement(body)
                    }
                    _ => GpCodedValue10_1::GeoDatasetDataElement(body),
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                DE_SERVER_CONNECTION_CLASS_ID
                | DE_GEO_DATA_SERVER_CLASS_ID
                | DE_MAP_SERVER_CLASS_ID
                | DE_GLOBE_SERVER_CLASS_ID
                | DE_GP_SERVER_CLASS_ID
                | DE_IMAGE_SERVER_CLASS_ID
                | DE_WCS_COVERAGE_CLASS_ID
                | DE_WMS_MAP_CLASS_ID,
            ..
        } => {
            let (version, element, strings) = read_de_server_body(reader, max_bytes, table, depth)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: element.gp_value_version,
                base_short: element.gp_value_short,
                value: GpCodedValue10_1::ServerDataElement {
                    element: Box::new(element),
                    strings,
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_RASTER_BAND_CLASS_ID,
            ..
        } => {
            let body = read_de_raster_band(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.version,
                base_version: body.table.dataset.element.gp_value_version,
                base_short: body.table.dataset.element.gp_value_short,
                value: GpCodedValue10_1::RasterBandDataElement(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_SCHEMATIC_DATASET_CLASS_ID | DE_SCHEMATIC_FOLDER_CLASS_ID,
            ..
        } => {
            let dataset = read_de_schematic_dataset_body(reader, max_bytes, table, depth)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: 1,
                base_version: dataset.element.gp_value_version,
                base_short: dataset.element.gp_value_short,
                value: GpCodedValue10_1::SchematicDataElement(Box::new(dataset)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_MOSAIC_DATASET_CLASS_ID,
            ..
        } => {
            let body = read_de_mosaic_dataset(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.version as u16,
                base_version: body.dataset.element.gp_value_version,
                base_short: body.dataset.element.gp_value_short,
                value: GpCodedValue10_1::MosaicDatasetDataElement(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_TOOL_CLASS_ID | DE_TOOLBOX_CLASS_ID,
            ..
        } => {
            let slot = read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)?;
            let Some(body) = slot.body else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "工具数据元素缺少对象体",
                ));
            };
            let (version, dataset) = match body.as_ref() {
                DeChild10_1::Tool { version, dataset } => (*version, dataset),
                DeChild10_1::Toolbox { dataset, extension } => (
                    extension
                        .as_ref()
                        .map_or(dataset.dataset_version, |tail| tail.version),
                    dataset,
                ),
                _ => {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "工具数据元素对象体不匹配",
                    ));
                }
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: dataset.element.gp_value_version,
                base_short: dataset.element.gp_value_short,
                value: GpCodedValue10_1::ToolDataElement(body),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_CADASTRAL_FABRIC_CLASS_ID,
            ..
        } => {
            let body = read_de_cadastral_fabric(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.version as u16,
                base_version: body.dataset.element.gp_value_version,
                base_short: body.dataset.element.gp_value_short,
                value: GpCodedValue10_1::CadastralFabricDataElement(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_NETWORK_DATASET_CLASS_ID,
            ..
        } => {
            let body = read_de_network_dataset(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.version,
                base_version: body.dataset.element.gp_value_version,
                base_short: body.dataset.element.gp_value_short,
                value: GpCodedValue10_1::NetworkDatasetDataElement(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_TERRAIN_CLASS_ID,
            ..
        } => {
            let slot = read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)?;
            let Some(body) = slot.body else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "地形数据元素缺少对象体",
                ));
            };
            let (version, base_version, base_short) = match body.as_ref() {
                // v1–4 不写 GPValue 基类；完整的旧正文仍在 value 中。
                DeChild10_1::TerrainLegacy(terrain) => (terrain.version as u16, 0, 0),
                DeChild10_1::TerrainGeoDataset(terrain) => (
                    terrain.version as u16,
                    terrain.dataset.element.gp_value_version,
                    terrain.dataset.element.gp_value_short,
                ),
                _ => {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "地形数据元素对象体不匹配",
                    ));
                }
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version,
                base_short,
                value: GpCodedValue10_1::TerrainDataElement(body),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_ADDRESS_LOCATOR_CLASS_ID,
            ..
        } => {
            let body = read_de_address_locator(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.version,
                base_version: body.element.gp_value_version,
                base_short: body.element.gp_value_short,
                value: GpCodedValue10_1::AddressLocatorDataElement(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_REPRESENTATION_CLASS_ID,
            ..
        } => {
            let body = read_de_representation_class(reader, max_bytes, table, depth + 1)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: body.version as u16,
                base_version: body.dataset.element.gp_value_version,
                base_short: body.dataset.element.gp_value_short,
                value: GpCodedValue10_1::RepresentationClassDataElement(Box::new(body)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: DE_TABLE_CLASS_ID,
            ..
        } => {
            let slot = read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)?;
            let Some(body) = slot.body else {
                return Err(io::Error::new(ErrorKind::InvalidData, "DETable 缺少对象体"));
            };
            let DeChild10_1::Table(table) = *body else {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "DETable 对象体不匹配",
                ));
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version: table.version,
                base_version: table.dataset.element.gp_value_version,
                base_short: table.dataset.element.gp_value_short,
                value: GpCodedValue10_1::TableDataElement(Box::new(table)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: MD_VARIABLE_CLASS_ID,
            ..
        } => Some(Box::new(read_md_variable_10_1(
            reader, max_bytes, table, depth,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (GP_TIN_LAYER_CLASS_ID
                | GP_TERRAIN_LAYER_CLASS_ID
                | GP_TOPOLOGY_LAYER_CLASS_ID
                | GP_NETWORK_DATASET_LAYER_CLASS_ID
                | GP_LAS_DATASET_LAYER_CLASS_ID
                | GP_RASTER_LAYER_CLASS_ID),
            ..
        } => {
            let layer = read_gp_layer_body(reader, max_bytes, table, depth, class_id)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: layer.derived_version.expect("GP 图层有派生层版本"),
                base_version: layer.gp_value_version,
                base_short: layer.gp_value_short,
                value: match class_id {
                    GP_TIN_LAYER_CLASS_ID => GpCodedValue10_1::TinLayer(Box::new(layer)),
                    GP_TERRAIN_LAYER_CLASS_ID => GpCodedValue10_1::TerrainLayer(Box::new(layer)),
                    GP_TOPOLOGY_LAYER_CLASS_ID => GpCodedValue10_1::TopologyLayer(Box::new(layer)),
                    GP_NETWORK_DATASET_LAYER_CLASS_ID => {
                        GpCodedValue10_1::NetworkDatasetLayer(Box::new(layer))
                    }
                    GP_LAS_DATASET_LAYER_CLASS_ID => {
                        GpCodedValue10_1::LasDatasetLayer(Box::new(layer))
                    }
                    _ => GpCodedValue10_1::RasterLayer(Box::new(layer)),
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (GP_RASTER_CATALOG_LAYER_CLASS_ID | GP_FEATURE_LAYER_CLASS_ID),
            ..
        } => {
            let layer = read_gp_layer_body(reader, max_bytes, table, depth, class_id)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: layer
                    .feature_layer
                    .as_ref()
                    .expect("GPFeatureLayerBase 有要素图层前缀")
                    .version,
                base_version: layer.gp_value_version,
                base_short: layer.gp_value_short,
                value: if class_id == GP_FEATURE_LAYER_CLASS_ID {
                    GpCodedValue10_1::FeatureLayer(Box::new(layer))
                } else {
                    GpCodedValue10_1::RasterCatalogLayer(Box::new(layer))
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (GP_MOSAIC_LAYER_CLASS_ID
                | GP_CADASTRAL_FABRIC_LAYER_CLASS_ID
                | GP_GROUP_LAYER_CLASS_ID
                | GP_NA_LAYER_CLASS_ID),
            ..
        } => {
            let layer = read_gp_layer_body(reader, max_bytes, table, depth, class_id)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: layer
                    .composite
                    .as_ref()
                    .expect("GP 组合图层有组合层前缀")
                    .version,
                base_version: layer.gp_value_version,
                base_short: layer.gp_value_short,
                value: match class_id {
                    GP_MOSAIC_LAYER_CLASS_ID => GpCodedValue10_1::MosaicLayer(Box::new(layer)),
                    GP_CADASTRAL_FABRIC_LAYER_CLASS_ID => {
                        GpCodedValue10_1::CadastralFabricLayer(Box::new(layer))
                    }
                    GP_GROUP_LAYER_CLASS_ID => GpCodedValue10_1::GroupLayer(Box::new(layer)),
                    _ => GpCodedValue10_1::NaLayer(Box::new(layer)),
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (GP_LAYER_CLASS_ID | GP_COMPOSITE_LAYER_CLASS_ID),
            ..
        } => {
            let layer = read_gp_layer_body(reader, max_bytes, table, depth, class_id)?;
            let version = if class_id == GP_LAYER_CLASS_ID {
                layer.version
            } else {
                layer
                    .composite
                    .as_ref()
                    .expect("GPCompositeLayer 有组合层前缀")
                    .version
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: layer.gp_value_version,
                base_short: layer.gp_value_short,
                value: if class_id == GP_LAYER_CLASS_ID {
                    GpCodedValue10_1::Layer(Box::new(layer))
                } else {
                    GpCodedValue10_1::CompositeLayer(Box::new(layer))
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_RASTER_FORMULATED_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            let raster_version = reader.read_u16_le()?;
            let base_version = reader.read_u16_le()?;
            if version > 2 || raster_version > 1 || base_version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPRasterFormulated 版本超限",
                ));
            }
            let base_short = reader.read_u16_le()?;
            let raster_long = reader.read_u32_le()?;
            let raster_text = read_string_10_1(reader, max_bytes)?;
            let envelope = read_surround_envelope_slot(
                reader,
                max_bytes,
                table,
                "GPRasterFormulated IEnvelope 槽",
            )?;
            let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, table)?;
            let raw_long = reader.read_u32_le()?;
            let value = if version < 2 {
                let mut raw = [0; 24];
                raw.copy_from_slice(reader.read_bytes(24)?);
                GpRasterFormulatedValue10_1::Legacy(raw)
            } else {
                GpRasterFormulatedValue10_1::Variant(read_variant_object_stream_value_10_1(
                    reader, max_bytes, table, depth,
                )?)
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version,
                base_short,
                value: GpCodedValue10_1::RasterFormulated(Box::new(GpRasterFormulated10_1 {
                    raster_version,
                    raster_long,
                    raster_text,
                    envelope,
                    spatial_reference,
                    raw_long,
                    value,
                })),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_REPLICA_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 2 {
                return Err(io::Error::new(ErrorKind::InvalidData, "GPReplica 版本超限"));
            }
            let initial_long = reader.read_u32_le()?;
            let strings = [
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
            ];
            let variant = read_variant_object_stream_value_10_1(reader, max_bytes, table, depth)?;
            let long_before_description = reader.read_u32_le()?;
            let description = read_gp_coded_value_slot_of_class(
                reader,
                max_bytes,
                table,
                depth,
                GP_REPLICA_DESCRIPTION_CLASS_ID,
            )?;
            let mut trailing_longs = [0; 6];
            for entry in &mut trailing_longs {
                *entry = reader.read_u32_le()?;
            }
            let trailing_short = reader.read_u16_le()?;
            let v2 = if version == 2 {
                let mut read_variant =
                    || read_variant_object_stream_value_10_1(reader, max_bytes, table, depth);
                Some(GpReplicaV2Tail10_1 {
                    variants: [read_variant()?, read_variant()?, read_variant()?],
                    raw_shorts: [
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                    ],
                })
            } else {
                None
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                // GPReplica 直接保存自己的字段，没有 GPValue 基类头。
                base_version: 0,
                base_short: 0,
                value: GpCodedValue10_1::Replica(Box::new(GpReplica10_1 {
                    initial_long,
                    strings,
                    variant,
                    long_before_description,
                    description,
                    trailing_longs,
                    trailing_short,
                    v2,
                })),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_REPLICA_DESCRIPTION_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPReplicaDescription 版本超限",
                ));
            }
            let first = reader.read_u32_le()?;
            let flag = reader.read_u16_le()?;
            let second = reader.read_u32_le()?;
            let geometry = read_gp_replica_geometry_slot(reader, max_bytes, table)?;
            let datasets = read_gp_replica_datasets_slot(reader, max_bytes, table, depth)?;
            let tail = reader.read_u16_le()?;
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version: 0,
                base_short: 0,
                value: GpCodedValue10_1::ReplicaDescription {
                    raw_longs: [first, second],
                    raw_shorts: [flag, tail],
                    geometry,
                    datasets,
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_REPLICA_DATASET_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 3 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPReplicaDataset 版本超限",
                ));
            }
            let first = read_bstr_string_10_1(reader, max_bytes)?;
            let raw_longs = [reader.read_u32_le()?, reader.read_u32_le()?];
            let raw_shorts = [reader.read_u16_le()?, reader.read_u16_le()?];
            let second = read_bstr_string_10_1(reader, max_bytes)?;
            let type_11 = if raw_longs[0] == 11 {
                let raw = reader.read_u32_le()?;
                let strings = if version > 1 {
                    Some([
                        read_bstr_string_10_1(reader, max_bytes)?,
                        read_bstr_string_10_1(reader, max_bytes)?,
                    ])
                } else {
                    None
                };
                Some((raw, strings))
            } else {
                None
            };
            let indices =
                crate::layers::raster_dataset_name::read_long_array_slot(reader, max_bytes, table)?;
            let v3 = if version == 3 {
                Some((
                    read_bstr_string_10_1(reader, max_bytes)?,
                    reader.read_u32_le()?,
                    [
                        read_bstr_string_10_1(reader, max_bytes)?,
                        read_bstr_string_10_1(reader, max_bytes)?,
                    ],
                    reader.read_u32_le()?,
                ))
            } else {
                None
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                // 该类直接保存自己的字段，没有 GPValue 基类头。
                base_version: 0,
                base_short: 0,
                value: GpCodedValue10_1::ReplicaDataset {
                    strings: [first, second],
                    raw_longs,
                    raw_shorts,
                    type_11,
                    indices,
                    v3,
                },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_LINE_CLASS_ID | GP_POLYGON_CLASS_ID,
            ..
        } => {
            // 原生 ObjectStream 写出基类字段的位置与原生 Load 不同。
            let version = reader.read_u16_le()?;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPLine/GPPolygon 版本超限",
                ));
            }
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
            let mut points = Vec::new();
            for _ in 0..count {
                points.push(read_gp_coded_value_slot_of_class(
                    reader,
                    max_bytes,
                    table,
                    depth,
                    GP_POINT_CLASS_ID,
                )?);
            }
            let base_version = reader.read_u16_le()?;
            if base_version > 1 {
                return Err(io::Error::new(ErrorKind::InvalidData, "GPValue 版本超限"));
            }
            let base_short = reader.read_u16_le()?;
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version,
                base_short,
                value: GpCodedValue10_1::LineOrPolygon { raw_count, points },
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: FIELD_CLASS_ID,
            ..
        } => {
            let field = read_field_body_10_1(reader, max_bytes, table, depth)?;
            Some(Box::new(GpCodedValueBody10_1 {
                version: field.version,
                base_version: field.gp_value_version,
                base_short: field.gp_value_short,
                value: GpCodedValue10_1::Field(Box::new(field)),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: FME_DATASET_CLASS_ID,
            ..
        } => Some(Box::new(GpCodedValueBody10_1 {
            // DIToolbox 对象体无版本头，三个公共字段没有流上值。
            version: 0,
            base_version: 0,
            base_short: 0,
            value: GpCodedValue10_1::FmeDataset(crate::stream::native_string::read_atl_bstr_10_1(
                reader, max_bytes,
            )?),
        })),
        ObjectEntry10_1::NewObject {
            class_id: INDEX_CLASS_ID,
            ..
        } => {
            let slot = read_de_table_index_entry(reader, max_bytes, table, depth, entry)?;
            let Some(index) = slot.body else {
                return Err(io::Error::new(ErrorKind::InvalidData, "Index 缺少对象体"));
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version: index.version,
                base_version: index.gp_value_version,
                base_short: index.gp_value_short,
                value: GpCodedValue10_1::Index(index),
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (GP_STRING_CLASS_ID
                | GP_TABLE_VIEW_CLASS_ID
                | GP_RECORD_SET_CLASS_ID
                | GP_FEATURE_RECORD_SET_LAYER_CLASS_ID
                | GP_FIELD_MAPPING_CLASS_ID
                | GP_RASTER_BUILDER_CLASS_ID
                | GP_RASTER_DATA_LAYER_CLASS_ID
                | GP_RASTER_DATA_CLASS_ID
                | GP_POINT_CLASS_ID
                | GP_CELL_SIZE_XY_CLASS_ID
                | GP_SA_CELL_SIZE_CLASS_ID
                | GP_WORKSPACE_EXTENSION_CLASS_ID
                | GP_DATA_FILE_CLASS_ID
                | GP_ADDRESS_LOCATOR_STYLE_CLASS_ID
                | GP_FIELD_INFO_EX_CLASS_ID
                | GP_FIELD_INFO_CLASS_ID
                | GP_3DA_DECIMATE_CLASS_ID
                | GP_3DA_INTERPOLATE_CLASS_ID
                | GP_NA_HIERARCHY_SETTINGS_CLASS_ID
                | NA_CLASS_FIELD_MAP_CLASS_ID
                | GP_ARC_INFO_ITEM_CLASS_ID
                | GP_ANALYSIS_CELL_SIZE_CLASS_ID
                | GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID
                | GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID
                | GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID
                | GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID
                | GP_RASTER_CALCULATOR_EXPRESSION_CLASS_ID
                | GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID
                | GP_SA_WEIGHTED_SUM_CLASS_ID
                | GP_SA_EXTRACT_VALUES_CLASS_ID
                | GP_SA_FUZZY_FUNCTION_CLASS_ID
                | GP_SA_REMAP_CLASS_ID
                | GP_SA_NUMBER_REMAP_CLASS_ID
                | GP_SA_HORIZONTAL_FACTOR_CLASS_ID
                | GP_SA_VERTICAL_FACTOR_CLASS_ID
                | GP_SA_NEIGHBORHOOD_CLASS_ID
                | GP_SA_TIME_CONFIGURATION_CLASS_ID
                | GP_SA_SEMI_VARIOGRAM_CLASS_ID
                | GP_SA_STRING_REMAP_CLASS_ID
                | GP_SA_RADIUS_CLASS_ID
                | GP_EVALUATION_SCALE_CLASS_ID
                | GP_SA_MAP_ALGEBRA_EXP_CLASS_ID
                | GP_ENVELOPE_CLASS_ID
                | GP_EXTENT_CLASS_ID
                | GP_SPATIAL_REFERENCE_CLASS_ID
                | GP_COORDINATE_SYSTEM_CLASS_ID
                | GP_XY_DOMAIN_CLASS_ID
                | GP_Z_DOMAIN_CLASS_ID
                | GP_M_DOMAIN_CLASS_ID
                | GP_SQL_EXPRESSION_CLASS_ID
                | GP_INFO_EXPRESSION_CLASS_ID
                | GP_CALCULATOR_EXPRESSION_CLASS_ID
                | GP_ROUTE_MEASURE_EVENT_PROPERTIES_CLASS_ID
                | GP_ENCRYPTED_STRING_CLASS_ID
                | GP_LONG_CLASS_ID
                | GP_DOUBLE_CLASS_ID
                | XML_INDEX_CLASS_ID
                | XML_INDEX_TAGS_CLASS_ID
                | XML_INDEX_TAG_CLASS_ID
                | GP_BOOLEAN_CLASS_ID
                | GP_DATE_CLASS_ID
                | GP_LINEAR_UNIT_CLASS_ID
                | GP_AREAL_UNIT_CLASS_ID
                | GP_VARIANT_CLASS_ID
                | GP_MULTI_VALUE_CLASS_ID
                | GP_SA_TOPO_FEATURES_CLASS_ID
                | GP_VALUE_TABLE_CLASS_ID
                | GP_RANDOM_NUMBER_GENERATOR_CLASS_ID),
            ..
        } => {
            let version = reader.read_u16_le()?;
            let base_version = reader.read_u16_le()?;
            let max_version = match class_id {
                GP_FEATURE_RECORD_SET_LAYER_CLASS_ID => 3,
                GP_FIELD_MAPPING_CLASS_ID | GP_TABLE_VIEW_CLASS_ID | GP_RECORD_SET_CLASS_ID => 2,
                GP_SPATIAL_REFERENCE_CLASS_ID
                | GP_SA_SEMI_VARIOGRAM_CLASS_ID
                | GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID => 3,
                GP_SA_REMAP_CLASS_ID => 5,
                GP_SA_NUMBER_REMAP_CLASS_ID
                | GP_SA_STRING_REMAP_CLASS_ID
                | GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID
                | GP_ADDRESS_LOCATOR_STYLE_CLASS_ID => 4,
                GP_ENCRYPTED_STRING_CLASS_ID
                | GP_SA_RADIUS_CLASS_ID
                | GP_EVALUATION_SCALE_CLASS_ID
                | GP_SA_MAP_ALGEBRA_EXP_CLASS_ID
                | GP_SA_NEIGHBORHOOD_CLASS_ID
                | GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID
                | GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID
                | GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID
                | GP_FIELD_INFO_CLASS_ID => 2,
                _ => 1,
            };
            let version_unsupported = if class_id == NA_CLASS_FIELD_MAP_CLASS_ID {
                (version as i16) > 1
            } else if class_id == GP_NA_HIERARCHY_SETTINGS_CLASS_ID {
                version == 0
            } else {
                version > max_version
            };
            if version_unsupported || base_version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GP 编码值对象或 GPValue 版本超出 10.1 上限",
                ));
            }
            let base_short = reader.read_u16_le()?;
            let value = match class_id {
                GP_FEATURE_RECORD_SET_LAYER_CLASS_ID => {
                    GpCodedValue10_1::FeatureRecordSetLayer(Box::new(
                        read_gp_feature_record_set_layer(reader, max_bytes, table, depth, version)?,
                    ))
                }
                GP_RECORD_SET_CLASS_ID => GpCodedValue10_1::RecordSet(Box::new(
                    read_gp_record_set(reader, max_bytes, table, depth, version)?,
                )),
                GP_TABLE_VIEW_CLASS_ID => GpCodedValue10_1::TableView(Box::new(
                    read_gp_table_view(reader, max_bytes, table, depth, version)?,
                )),
                GP_STRING_CLASS_ID => {
                    GpCodedValue10_1::String(read_string_10_1(reader, max_bytes)?)
                }
                GP_ENCRYPTED_STRING_CLASS_ID => {
                    GpCodedValue10_1::EncryptedString(read_string_10_1(reader, max_bytes)?)
                }
                GP_ENVELOPE_CLASS_ID | GP_EXTENT_CLASS_ID => {
                    let raw_mode = (class_id == GP_EXTENT_CLASS_ID)
                        .then(|| reader.read_u32_le().map(|mode| mode as i32))
                        .transpose()?;
                    let envelope =
                        read_surround_envelope_slot(reader, max_bytes, table, "GP IEnvelope 槽")?;
                    GpCodedValue10_1::Envelope {
                        envelope: Box::new(envelope),
                        raw_mode,
                    }
                }
                GP_SPATIAL_REFERENCE_CLASS_ID
                | GP_COORDINATE_SYSTEM_CLASS_ID
                | GP_XY_DOMAIN_CLASS_ID
                | GP_Z_DOMAIN_CLASS_ID
                | GP_M_DOMAIN_CLASS_ID => {
                    let reference = read_spatial_reference_entry_10_1(reader, max_bytes, table)?;
                    let legacy_short = (class_id == GP_SPATIAL_REFERENCE_CLASS_ID && version == 2)
                        .then(|| reader.read_u16_le())
                        .transpose()?;
                    GpCodedValue10_1::SpatialReference {
                        reference: Box::new(reference),
                        legacy_short,
                    }
                }
                GP_SQL_EXPRESSION_CLASS_ID => {
                    GpCodedValue10_1::SqlExpression(read_string_10_1(reader, max_bytes)?)
                }
                GP_INFO_EXPRESSION_CLASS_ID => {
                    GpCodedValue10_1::InfoExpression(read_string_10_1(reader, max_bytes)?)
                }
                GP_CALCULATOR_EXPRESSION_CLASS_ID => {
                    GpCodedValue10_1::CalculatorExpression(read_string_10_1(reader, max_bytes)?)
                }
                GP_ROUTE_MEASURE_EVENT_PROPERTIES_CLASS_ID => {
                    GpCodedValue10_1::RouteMeasureEventProperties([
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ])
                }
                GP_DOUBLE_CLASS_ID => GpCodedValue10_1::DoubleBits(reader.read_f64_le()?.to_bits()),
                GP_FIELD_MAPPING_CLASS_ID => {
                    let (raw_map_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
                    let mut maps = Vec::new();
                    for _ in 0..count {
                        maps.push(read_gp_field_map_slot(reader, max_bytes, table, depth)?);
                    }
                    let (raw_table_count, count) =
                        read_gp_coded_value_count(reader, max_bytes, 16)?;
                    let mut tables = Vec::new();
                    for _ in 0..count {
                        tables.push(read_de_table_interface_slot(
                            reader, max_bytes, table, depth,
                        )?);
                    }
                    let tail = (version >= 2)
                        .then(|| read_de_table_interface_slot(reader, max_bytes, table, depth))
                        .transpose()?;
                    GpCodedValue10_1::FieldMapping {
                        raw_map_count,
                        maps,
                        raw_table_count,
                        tables,
                        tail,
                    }
                }
                GP_RASTER_BUILDER_CLASS_ID => GpCodedValue10_1::RasterBuilder(
                    read_raster_type_slot_10_1(reader, max_bytes, table, depth)?,
                ),
                GP_RASTER_DATA_LAYER_CLASS_ID => {
                    if depth >= MAX_BOOKMARK_NAME_NESTING {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "GPRasterDataLayer 名称嵌套过深",
                        ));
                    }
                    GpCodedValue10_1::RasterDataLayer {
                        name: Box::new(read_bookmark_name_slot_10_1(
                            reader,
                            max_bytes,
                            table,
                            depth + 1,
                        )?),
                        text: read_string_10_1(reader, max_bytes)?,
                        drawing: read_layer_drawing_description_slot(reader, max_bytes, table)?,
                    }
                }
                GP_RASTER_DATA_CLASS_ID => {
                    if depth >= MAX_BOOKMARK_NAME_NESTING {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "GPRasterData 名称嵌套过深",
                        ));
                    }
                    GpCodedValue10_1::RasterData {
                        name: Box::new(read_bookmark_name_slot_10_1(
                            reader,
                            max_bytes,
                            table,
                            depth + 1,
                        )?),
                        text: read_string_10_1(reader, max_bytes)?,
                    }
                }
                GP_POINT_CLASS_ID => GpCodedValue10_1::Point {
                    x_bits: reader.read_f64_le()?.to_bits(),
                    y_bits: reader.read_f64_le()?.to_bits(),
                },
                GP_SA_RADIUS_CLASS_ID
                | GP_EVALUATION_SCALE_CLASS_ID
                | GP_SA_MAP_ALGEBRA_EXP_CLASS_ID => {
                    let legacy_name =
                        read_gp_legacy_name(reader, max_bytes, table, depth, version == 1)?;
                    match class_id {
                        GP_SA_RADIUS_CLASS_ID => GpCodedValue10_1::SaRadius {
                            legacy_name,
                            raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
                            distance_bits: reader.read_f64_le()?.to_bits(),
                        },
                        GP_EVALUATION_SCALE_CLASS_ID => GpCodedValue10_1::EvaluationScale {
                            legacy_name,
                            raw_longs: [
                                reader.read_u32_le()? as i32,
                                reader.read_u32_le()? as i32,
                                reader.read_u32_le()? as i32,
                            ],
                        },
                        _ => GpCodedValue10_1::SaMapAlgebraExpression {
                            legacy_name,
                            expression: read_bstr_string_10_1(reader, max_bytes)?,
                        },
                    }
                }
                GP_SA_HORIZONTAL_FACTOR_CLASS_ID | GP_SA_VERTICAL_FACTOR_CLASS_ID => {
                    GpCodedValue10_1::SaDistanceFactor(read_path_distance_factor_slot(
                        reader,
                        max_bytes,
                        table,
                        class_id == GP_SA_VERTICAL_FACTOR_CLASS_ID,
                    )?)
                }
                GP_SA_TIME_CONFIGURATION_CLASS_ID => GpCodedValue10_1::SaTimeConfiguration(
                    read_gp_sa_time_configuration(reader, table)?,
                ),
                GP_SA_SEMI_VARIOGRAM_CLASS_ID => GpCodedValue10_1::SaSemiVariogram(Box::new(
                    read_gp_sa_semi_variogram(reader, max_bytes, table, depth, version)?,
                )),
                GP_SA_NEIGHBORHOOD_CLASS_ID => GpCodedValue10_1::SaNeighborhood(Box::new(
                    read_gp_sa_neighborhood(reader, max_bytes, table, depth, version)?,
                )),
                GP_SA_REMAP_CLASS_ID
                | GP_SA_NUMBER_REMAP_CLASS_ID
                | GP_SA_STRING_REMAP_CLASS_ID => GpCodedValue10_1::SaRemap(Box::new(
                    read_gp_sa_remap(reader, max_bytes, table, depth, version, class_id)?,
                )),
                GP_WORKSPACE_EXTENSION_CLASS_ID => GpCodedValue10_1::WorkspaceExtension {
                    name: read_string_10_1(reader, max_bytes)?,
                    extension_guid: reader.read_bytes(16)?.try_into().unwrap(),
                },
                GP_DATA_FILE_CLASS_ID => GpCodedValue10_1::DataFile {
                    data: read_gp_data_file_transport(reader, max_bytes, table)?,
                    strings: [
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ],
                },
                GP_3DA_DECIMATE_CLASS_ID => GpCodedValue10_1::Decimate3da {
                    raw_leading_long: reader.read_u32_le()? as i32,
                    value_bits: reader.read_f64_le()?.to_bits(),
                    raw_trailing_long: reader.read_u32_le()? as i32,
                },
                GP_3DA_INTERPOLATE_CLASS_ID => {
                    let mut raw_longs = [0; 6];
                    for value in &mut raw_longs {
                        *value = reader.read_u32_le()? as i32;
                    }
                    GpCodedValue10_1::Interpolate3da {
                        raw_longs,
                        value_bits: reader.read_f64_le()?.to_bits(),
                    }
                }
                GP_NA_HIERARCHY_SETTINGS_CLASS_ID => GpCodedValue10_1::NaHierarchySettings {
                    raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
                },
                NA_CLASS_FIELD_MAP_CLASS_ID => {
                    let raw_count = reader.read_u32_le()? as i32;
                    let count = raw_count.max(0) as usize;
                    if count > max_bytes.min(reader.remaining()) / 24 {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "NAClassFieldMap 条目数量超限",
                        ));
                    }
                    let mut rows = Vec::new();
                    for _ in 0..count {
                        rows.push(NaClassFieldMapRow10_1 {
                            strings: [
                                read_bstr_string_10_1(reader, max_bytes)?,
                                read_bstr_string_10_1(reader, max_bytes)?,
                            ],
                            value: read_padded_variant_object_stream_nested_10_1(
                                reader, max_bytes, table, depth,
                            )?,
                        });
                    }
                    GpCodedValue10_1::NaClassFieldMap { raw_count, rows }
                }
                GP_ADDRESS_LOCATOR_STYLE_CLASS_ID => {
                    let strings = [
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ];
                    let raw_flag = reader.read_u16_le()?;
                    let configuration = (raw_flag != 0)
                        .then(|| {
                            read_gp_address_locator_style_config(
                                reader, max_bytes, table, depth, version, raw_flag,
                            )
                            .map(Box::new)
                        })
                        .transpose()?;
                    GpCodedValue10_1::AddressLocatorStyle {
                        strings,
                        configuration,
                    }
                }
                GP_FIELD_INFO_EX_CLASS_ID => {
                    GpCodedValue10_1::FieldInfoEx(read_string_10_1(reader, max_bytes)?)
                }
                GP_FIELD_INFO_CLASS_ID => read_gp_field_info(reader, max_bytes, version)?,
                GP_ARC_INFO_ITEM_CLASS_ID => GpCodedValue10_1::ArcInfoItem {
                    strings: [
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ],
                    raw_longs: [
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                    ],
                    raw_shorts: [
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                    ],
                },
                GP_ANALYSIS_CELL_SIZE_CLASS_ID => GpCodedValue10_1::AnalysisCellSize {
                    size_bits: reader.read_f64_le()?.to_bits(),
                    raw_text: read_string_10_1(reader, max_bytes)?,
                },
                GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID
                | GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID
                | GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID
                | GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID => {
                    GpCodedValue10_1::RasterEnvironment(Box::new(read_gp_raster_environment(
                        reader, max_bytes, table, depth, version, class_id,
                    )?))
                }
                GP_RASTER_CALCULATOR_EXPRESSION_CLASS_ID => {
                    if depth >= MAX_BOOKMARK_NAME_NESTING {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "GPRasterCalculatorExpression 嵌套层数超限",
                        ));
                    }
                    let expression = read_string_10_1(reader, max_bytes)?;
                    let (raw_count, inputs) =
                        read_gp_coded_value_list(reader, max_bytes, table, depth + 1)?;
                    GpCodedValue10_1::RasterCalculatorExpression {
                        expression,
                        raw_count,
                        inputs,
                    }
                }
                GP_SA_EXTRACT_VALUES_CLASS_ID => {
                    if depth >= MAX_BOOKMARK_NAME_NESTING {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "GPSAExtractValues 嵌套层数超限",
                        ));
                    }
                    let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 32)?;
                    let mut rows = Vec::new();
                    for _ in 0..count {
                        rows.push([
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                        ]);
                    }
                    GpCodedValue10_1::SaExtractValues { raw_count, rows }
                }
                GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID => {
                    GpCodedValue10_1::SaWeightedOverlayTable(Box::new(read_gp_sa_weighted_overlay(
                        reader, max_bytes, table, depth, version,
                    )?))
                }
                GP_SA_WEIGHTED_SUM_CLASS_ID => {
                    if depth >= MAX_BOOKMARK_NAME_NESTING {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "GPSAWeightedSum 嵌套层数超限",
                        ));
                    }
                    let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 48)?;
                    let mut rows = Vec::new();
                    for _ in 0..count {
                        rows.push([
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                        ]);
                    }
                    GpCodedValue10_1::SaWeightedSum { raw_count, rows }
                }
                GP_SA_FUZZY_FUNCTION_CLASS_ID => {
                    if depth >= MAX_BOOKMARK_NAME_NESTING {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "GPSAFuzzyFunction 嵌套层数超限",
                        ));
                    }
                    GpCodedValue10_1::SaFuzzyFunction {
                        arguments: [
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                            read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                        ],
                        raw_flags: reader.read_bytes(2)?.try_into().unwrap(),
                    }
                }
                GP_SA_CELL_SIZE_CLASS_ID => GpCodedValue10_1::SaCellSize {
                    raw_mode: reader.read_u32_le()? as i32,
                    x_bits: reader.read_f64_le()?.to_bits(),
                    y_bits: reader.read_f64_le()?.to_bits(),
                },
                GP_CELL_SIZE_XY_CLASS_ID => GpCodedValue10_1::CellSizeXy {
                    x_bits: reader.read_f64_le()?.to_bits(),
                    y_bits: reader.read_f64_le()?.to_bits(),
                },
                XML_INDEX_CLASS_ID => GpCodedValue10_1::XmlIndex {
                    first: read_bstr_string_10_1(reader, max_bytes)?,
                    fields: read_gp_fields_slot(reader, max_bytes, table, depth)?,
                    raw_long: reader.read_u32_le()?,
                    tags: Box::new([
                        read_gp_coded_value_slot_of_class(
                            reader,
                            max_bytes,
                            table,
                            depth,
                            XML_INDEX_TAGS_CLASS_ID,
                        )?,
                        read_gp_coded_value_slot_of_class(
                            reader,
                            max_bytes,
                            table,
                            depth,
                            XML_INDEX_TAGS_CLASS_ID,
                        )?,
                    ]),
                    second: read_bstr_string_10_1(reader, max_bytes)?,
                },
                XML_INDEX_TAGS_CLASS_ID => {
                    let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
                    let mut tags = Vec::new();
                    for _ in 0..count {
                        tags.push(read_gp_coded_value_slot_of_class(
                            reader,
                            max_bytes,
                            table,
                            depth,
                            XML_INDEX_TAG_CLASS_ID,
                        )?);
                    }
                    GpCodedValue10_1::XmlIndexTags { raw_count, tags }
                }
                XML_INDEX_TAG_CLASS_ID => GpCodedValue10_1::XmlIndexTag {
                    first: read_bstr_string_10_1(reader, max_bytes)?,
                    raw_longs: [reader.read_u32_le()?, reader.read_u32_le()?],
                    second: read_bstr_string_10_1(reader, max_bytes)?,
                },
                GP_BOOLEAN_CLASS_ID => GpCodedValue10_1::Boolean(reader.read_u16_le()?),
                GP_DATE_CLASS_ID => GpCodedValue10_1::Date(Box::new(
                    read_padded_variant_object_stream_nested_10_1(reader, max_bytes, table, depth)?,
                )),
                GP_LINEAR_UNIT_CLASS_ID => GpCodedValue10_1::LinearUnit {
                    value_bits: reader.read_f64_le()?.to_bits(),
                    unit: reader.read_u32_le()? as i32,
                },
                GP_AREAL_UNIT_CLASS_ID => GpCodedValue10_1::ArealUnit {
                    value_bits: reader.read_f64_le()?.to_bits(),
                    unit: reader.read_u32_le()? as i32,
                },
                GP_VARIANT_CLASS_ID => GpCodedValue10_1::Variant(Box::new(
                    read_padded_variant_object_stream_nested_10_1(reader, max_bytes, table, depth)?,
                )),
                GP_RANDOM_NUMBER_GENERATOR_CLASS_ID => GpCodedValue10_1::RandomNumberGenerator {
                    seed: reader.read_u32_le()? as i32,
                    raw_generator: reader.read_u32_le()? as i32,
                },
                GP_MULTI_VALUE_CLASS_ID => {
                    if depth >= MAX_BOOKMARK_NAME_NESTING {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            "GPMultiValue 嵌套层数超限",
                        ));
                    }
                    let type_name =
                        read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1)?;
                    // Load 要求 IName。Open 返回对象的接口查询不影响后续流读取。
                    let (raw_count, values) =
                        read_gp_coded_value_list(reader, max_bytes, table, depth + 1)?;
                    GpCodedValue10_1::MultiValue {
                        type_name: Box::new(type_name),
                        raw_count,
                        values,
                    }
                }
                GP_SA_TOPO_FEATURES_CLASS_ID | GP_VALUE_TABLE_CLASS_ID => {
                    read_gp_value_table(reader, max_bytes, table, depth)?
                }
                _ => GpCodedValue10_1::Long(reader.read_u32_le()? as i32),
            };
            Some(Box::new(GpCodedValueBody10_1 {
                version,
                base_version,
                base_short,
                value,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPCodedValueDomain 的 IGPValue 类未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}
