//! ArcMap 10.1 地理处理编码值的类分派与回引校验。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::envelope::read_spatial_reference_entry_10_1;
use crate::objects::fields::{FIELD_CLASS_ID, read_field_body_10_1};
use crate::objects::property_set::read_variant_object_stream_value_10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

mod references;
mod versioned_value;

use references::supports_gp_value_reference;
use versioned_value::{has_versioned_gp_value_body, read_versioned_gp_value_body};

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
            if supports_gp_value_reference(table.registered_class(key).unwrap_or(class_id)) =>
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
        ObjectEntry10_1::NewObject { class_id, .. } if has_versioned_gp_value_body(class_id) => {
            Some(Box::new(read_versioned_gp_value_body(
                reader, max_bytes, table, depth, class_id,
            )?))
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
