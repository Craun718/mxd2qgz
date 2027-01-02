//! IDataElement 子对象及按接口约束的槽读取。

use super::*;
use crate::objects::envelope::read_spatial_reference_entry_10_1;

pub(in crate::objects::gp) fn read_gp_data_element_child(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<DeChild10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    read_gp_data_element_child_entry(reader, max_bytes, refs, depth, entry)
}

pub(in crate::objects::gp) fn read_gp_data_element_child_entry(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    entry: ObjectEntry10_1,
) -> io::Result<RuleSlot10_1<DeChild10_1>> {
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                refs.registered_class(key).unwrap_or(class_id),
                DE_TABLE_CLASS_ID
                    | DE_FEATURE_CLASS_CLASS_ID
                    | DE_RASTER_CATALOG_CLASS_ID
                    | DE_SHAPE_FILE_CLASS_ID
                    | DE_FEATURE_CLASS_INFO_CLASS_ID
                    | DE_RASTER_CATALOG_INFO_CLASS_ID
                    | DE_COVERAGE_FEATURE_CLASS_ID
                    | DE_RASTER_DATASET_CLASS_ID
                    | DE_ADDRESS_LOCATOR_CLASS_ID
                    | DE_MOSAIC_DATASET_CLASS_ID
                    | DE_CAD_DRAWING_DATASET_CLASS_ID
                    | DE_TIN_CLASS_ID
                    | DE_NETWORK_DATASET_CLASS_ID
                    | DE_TERRAIN_CLASS_ID
                    | DE_CADASTRAL_FABRIC_CLASS_ID
                    | DE_TOOL_CLASS_ID
                    | DE_TOOLBOX_CLASS_ID
                    | DE_REPRESENTATION_CLASS_ID
                    | DE_COVERAGE_CLASS_ID
                    | DE_LAS_DATASET_CLASS_ID
                    | DE_VPF_COVERAGE_CLASS_ID
                    | DE_RASTER_BAND_CLASS_ID
                    | DE_FEATURE_DATASET_CLASS_ID
                    | DE_CATALOG_DATASET_CLASS_ID
                    | DE_SERVER_CONNECTION_CLASS_ID
                    | DE_GEO_DATA_SERVER_CLASS_ID
                    | DE_MAP_SERVER_CLASS_ID
                    | DE_GLOBE_SERVER_CLASS_ID
                    | DE_GP_SERVER_CLASS_ID
                    | DE_IMAGE_SERVER_CLASS_ID
                    | DE_WCS_COVERAGE_CLASS_ID
                    | DE_WMS_MAP_CLASS_ID
                    | DE_WORKSPACE_CLASS_ID
                    | DE_FILE_CLASS_ID
                    | DE_FOLDER_CLASS_ID
                    | DE_MAP_DOCUMENT_CLASS_ID
                    | DE_DISK_CONNECTION_CLASS_ID
                    | DE_SCHEMATIC_DATASET_CLASS_ID
                    | DE_SCHEMATIC_FOLDER_CLASS_ID
                    | DE_CATALOG_ROOT_CLASS_ID
                    | DE_REMOTE_DATABASE_FOLDER_CLASS_ID
                    | DE_SPATIAL_REFERENCES_FOLDER_CLASS_ID
                    | DE_PRJ_FILE_CLASS_ID
                    | DE_TEXT_FILE_CLASS_ID
                    | DE_DBASE_TABLE_CLASS_ID
                    | DE_ARC_INFO_TABLE_CLASS_ID
                    | DE_TABLE_INFO_CLASS_ID
                    | DE_VPF_TABLE_CLASS_ID
                    | DE_LAYER_CLASS_ID
                    | DE_SCHEMATIC_DIAGRAM_CLASS_ID
                    | DE_TOPOLOGY_CLASS_ID
                    | DE_GEOMETRIC_NETWORK_CLASS_ID
                    | DE_RELATIONSHIP_CLASS_CLASS_ID
                    | DE_RELATIONSHIP_CLASS_INFO_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (DE_TABLE_CLASS_ID
                | DE_FEATURE_CLASS_CLASS_ID
                | DE_RASTER_CATALOG_CLASS_ID
                | DE_SHAPE_FILE_CLASS_ID
                | DE_FEATURE_CLASS_INFO_CLASS_ID
                | DE_RASTER_CATALOG_INFO_CLASS_ID
                | DE_COVERAGE_FEATURE_CLASS_ID
                | DE_RASTER_DATASET_CLASS_ID
                | DE_ADDRESS_LOCATOR_CLASS_ID
                | DE_MOSAIC_DATASET_CLASS_ID
                | DE_CAD_DRAWING_DATASET_CLASS_ID
                | DE_TIN_CLASS_ID
                | DE_NETWORK_DATASET_CLASS_ID
                | DE_TERRAIN_CLASS_ID
                | DE_CADASTRAL_FABRIC_CLASS_ID
                | DE_TOOL_CLASS_ID
                | DE_TOOLBOX_CLASS_ID
                | DE_REPRESENTATION_CLASS_ID
                | DE_COVERAGE_CLASS_ID
                | DE_LAS_DATASET_CLASS_ID
                | DE_VPF_COVERAGE_CLASS_ID
                | DE_RASTER_BAND_CLASS_ID
                | DE_FEATURE_DATASET_CLASS_ID
                | DE_CATALOG_DATASET_CLASS_ID
                | DE_SERVER_CONNECTION_CLASS_ID
                | DE_GEO_DATA_SERVER_CLASS_ID
                | DE_MAP_SERVER_CLASS_ID
                | DE_GLOBE_SERVER_CLASS_ID
                | DE_GP_SERVER_CLASS_ID
                | DE_IMAGE_SERVER_CLASS_ID
                | DE_WCS_COVERAGE_CLASS_ID
                | DE_WMS_MAP_CLASS_ID
                | DE_WORKSPACE_CLASS_ID
                | DE_FILE_CLASS_ID
                | DE_FOLDER_CLASS_ID
                | DE_MAP_DOCUMENT_CLASS_ID
                | DE_DISK_CONNECTION_CLASS_ID
                | DE_SCHEMATIC_DATASET_CLASS_ID
                | DE_SCHEMATIC_FOLDER_CLASS_ID
                | DE_CATALOG_ROOT_CLASS_ID
                | DE_REMOTE_DATABASE_FOLDER_CLASS_ID
                | DE_SPATIAL_REFERENCES_FOLDER_CLASS_ID
                | DE_PRJ_FILE_CLASS_ID
                | DE_TEXT_FILE_CLASS_ID
                | DE_DBASE_TABLE_CLASS_ID
                | DE_ARC_INFO_TABLE_CLASS_ID
                | DE_TABLE_INFO_CLASS_ID
                | DE_VPF_TABLE_CLASS_ID
                | DE_LAYER_CLASS_ID
                | DE_SCHEMATIC_DIAGRAM_CLASS_ID
                | DE_TOPOLOGY_CLASS_ID
                | DE_GEOMETRIC_NETWORK_CLASS_ID
                | DE_RELATIONSHIP_CLASS_CLASS_ID
                | DE_RELATIONSHIP_CLASS_INFO_CLASS_ID),
            ..
        } => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "DataElement 嵌套过深",
                ));
            }
            let body = if class_id == DE_TABLE_CLASS_ID {
                DeChild10_1::Table(read_gp_de_table(reader, max_bytes, refs, depth + 1)?)
            } else if class_id == DE_ADDRESS_LOCATOR_CLASS_ID {
                DeChild10_1::AddressLocator(Box::new(read_de_address_locator(
                    reader,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if matches!(
                class_id,
                DE_SCHEMATIC_DATASET_CLASS_ID | DE_SCHEMATIC_FOLDER_CLASS_ID
            ) {
                DeChild10_1::SchematicDataset {
                    dataset: read_de_schematic_dataset_body(reader, max_bytes, refs, depth)?,
                }
            } else if matches!(
                class_id,
                DE_FILE_CLASS_ID
                    | DE_FOLDER_CLASS_ID
                    | DE_MAP_DOCUMENT_CLASS_ID
                    | DE_DISK_CONNECTION_CLASS_ID
                    | DE_CATALOG_ROOT_CLASS_ID
                    | DE_REMOTE_DATABASE_FOLDER_CLASS_ID
                    | DE_SPATIAL_REFERENCES_FOLDER_CLASS_ID
                    | DE_PRJ_FILE_CLASS_ID
            ) {
                let (version, element) = read_de_file_system_body(reader, max_bytes, refs, depth)?;
                let spatial_reference = (class_id == DE_PRJ_FILE_CLASS_ID)
                    .then(|| {
                        read_spatial_reference_entry_10_1(reader, max_bytes, refs).map(Box::new)
                    })
                    .transpose()?;
                DeChild10_1::FileSystem {
                    version,
                    element,
                    spatial_reference,
                }
            } else if class_id == DE_LAYER_CLASS_ID {
                DeChild10_1::Layer {
                    version: read_de_layer_version(reader, 1, "DELayer")?,
                    element: read_gp_data_element(reader, max_bytes, refs, depth + 1)?,
                    layer: read_gp_layer_slot(reader, max_bytes, refs, depth + 1)?,
                }
            } else if class_id == DE_TABLE_INFO_CLASS_ID {
                DeChild10_1::TableInfo(read_de_compact_table(reader, max_bytes, refs, depth + 1)?)
            } else if matches!(
                class_id,
                DE_DBASE_TABLE_CLASS_ID | DE_VPF_TABLE_CLASS_ID | DE_ARC_INFO_TABLE_CLASS_ID
            ) {
                let (version, table) = read_de_file_table_body(reader, max_bytes, refs, depth)?;
                if class_id == DE_ARC_INFO_TABLE_CLASS_ID {
                    let (raw_item_count, items) =
                        read_gp_arc_info_items(reader, max_bytes, refs, depth + 1)?;
                    DeChild10_1::ArcInfoTable {
                        version,
                        table,
                        raw_item_count,
                        items,
                    }
                } else {
                    DeChild10_1::FileTable { version, table }
                }
            } else if class_id == DE_TEXT_FILE_CLASS_ID {
                let (version, base) = read_de_text_file_body(reader, max_bytes, refs, depth)?;
                DeChild10_1::TextFile { version, base }
            } else if class_id == DE_REPRESENTATION_CLASS_ID {
                DeChild10_1::RepresentationClass(Box::new(read_de_representation_class(
                    reader,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if class_id == DE_TOOLBOX_CLASS_ID {
                read_de_toolbox(reader, max_bytes, refs, depth + 1)?
            } else if class_id == DE_TOOL_CLASS_ID {
                DeChild10_1::Tool {
                    version: read_de_layer_version(reader, 1, "DETool")?,
                    dataset: read_gp_de_dataset(reader, max_bytes, refs, depth + 1)?,
                }
            } else if class_id == DE_CADASTRAL_FABRIC_CLASS_ID {
                DeChild10_1::CadastralFabric(Box::new(read_de_cadastral_fabric(
                    reader,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if class_id == DE_NETWORK_DATASET_CLASS_ID {
                DeChild10_1::NetworkDataset(Box::new(read_de_network_dataset(
                    reader,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if class_id == DE_TERRAIN_CLASS_ID {
                let version = reader.read_u32_le()?;
                match version {
                    1..=4 => DeChild10_1::TerrainLegacy(Box::new(read_de_terrain_legacy(
                        reader, version, max_bytes, refs,
                    )?)),
                    5..=13 => DeChild10_1::TerrainGeoDataset(Box::new(
                        read_de_terrain_geo_dataset(reader, version, max_bytes, refs, depth + 1)?,
                    )),
                    _ => {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!("DETerrain 版本 {version} 尚未支持"),
                        ));
                    }
                }
            } else if class_id == DE_RASTER_BAND_CLASS_ID {
                DeChild10_1::RasterBand(Box::new(read_de_raster_band(
                    reader,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if class_id == DE_WORKSPACE_CLASS_ID {
                DeChild10_1::Workspace(Box::new(read_de_workspace(
                    reader,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if matches!(
                class_id,
                DE_SERVER_CONNECTION_CLASS_ID
                    | DE_GEO_DATA_SERVER_CLASS_ID
                    | DE_MAP_SERVER_CLASS_ID
                    | DE_GLOBE_SERVER_CLASS_ID
                    | DE_GP_SERVER_CLASS_ID
                    | DE_IMAGE_SERVER_CLASS_ID
                    | DE_WCS_COVERAGE_CLASS_ID
                    | DE_WMS_MAP_CLASS_ID
            ) {
                let (version, element, strings) =
                    read_de_server_body(reader, max_bytes, refs, depth)?;
                DeChild10_1::Server {
                    version,
                    element,
                    strings,
                }
            } else if matches!(
                class_id,
                DE_RELATIONSHIP_CLASS_CLASS_ID | DE_RELATIONSHIP_CLASS_INFO_CLASS_ID
            ) {
                DeChild10_1::RelationshipClass(Box::new(read_de_relationship_class(
                    reader,
                    class_id,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if class_id == DE_MOSAIC_DATASET_CLASS_ID {
                DeChild10_1::MosaicDataset(Box::new(read_de_mosaic_dataset(
                    reader,
                    max_bytes,
                    refs,
                    depth + 1,
                )?))
            } else if matches!(
                class_id,
                DE_FEATURE_DATASET_CLASS_ID
                    | DE_SCHEMATIC_DIAGRAM_CLASS_ID
                    | DE_TOPOLOGY_CLASS_ID
                    | DE_GEOMETRIC_NETWORK_CLASS_ID
                    | DE_CATALOG_DATASET_CLASS_ID
                    | DE_RASTER_DATASET_CLASS_ID
                    | DE_CAD_DRAWING_DATASET_CLASS_ID
                    | DE_TIN_CLASS_ID
                    | DE_COVERAGE_CLASS_ID
                    | DE_LAS_DATASET_CLASS_ID
                    | DE_VPF_COVERAGE_CLASS_ID
            ) {
                let version = reader.read_u16_le()?;
                let vpf_base_version = (class_id == DE_VPF_COVERAGE_CLASS_ID)
                    .then(|| read_de_layer_version(reader, 1, "DEFeatureDatasetBase"))
                    .transpose()?;
                let geo_dataset_version = reader.read_u16_le()?;
                let max_version = match class_id {
                    DE_TOPOLOGY_CLASS_ID | DE_RASTER_DATASET_CLASS_ID | DE_LAS_DATASET_CLASS_ID => {
                        2
                    }
                    DE_GEOMETRIC_NETWORK_CLASS_ID => 6,
                    _ => 1,
                };
                let version_out_of_range = if class_id == DE_CATALOG_DATASET_CLASS_ID {
                    (version as i16) > 1
                } else if class_id == DE_SCHEMATIC_DIAGRAM_CLASS_ID {
                    version != 1
                } else {
                    version > max_version
                };
                if version_out_of_range || geo_dataset_version > 1 {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "地理数据集或其基类版本超限",
                    ));
                }
                let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth + 1)?;
                let extent =
                    read_surround_envelope_slot(reader, max_bytes, refs, "DEGeoDataset 范围")?;
                let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, refs)?;
                if class_id == DE_SCHEMATIC_DIAGRAM_CLASS_ID {
                    DeChild10_1::SchematicDiagram {
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        text: read_string_10_1(reader, max_bytes)?,
                    }
                } else if class_id == DE_TOPOLOGY_CLASS_ID {
                    let value_bits = [
                        reader.read_f64_le()?.to_bits(),
                        reader.read_f64_le()?.to_bits(),
                    ];
                    let raw_long = reader.read_u32_le()? as i32;
                    let names = read_string_array_slot_10_1(reader, max_bytes, refs)?;
                    let mut rules = Vec::new();
                    let raw_rule_count = if version == 2 {
                        let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
                        for _ in 0..count {
                            rules.push(read_topology_rule_slot(reader, max_bytes, refs)?);
                        }
                        Some(raw_count)
                    } else {
                        None
                    };
                    DeChild10_1::Topology {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        value_bits,
                        raw_long,
                        names,
                        raw_rule_count,
                        rules,
                    }
                } else if class_id == DE_GEOMETRIC_NETWORK_CLASS_ID {
                    DeChild10_1::GeometricNetwork {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        network: read_de_geometric_network(reader, max_bytes, refs, version)?,
                    }
                } else if class_id == DE_RASTER_DATASET_CLASS_ID {
                    let strings = [
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ];
                    let raw_long = reader.read_u32_le()? as i32;
                    let raw_short = reader.read_u16_le()?;
                    let storage = (version == 2)
                        .then(|| read_raster_storage_def_slot(reader, max_bytes, refs))
                        .transpose()?;
                    DeChild10_1::RasterDataset {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        strings,
                        raw_long,
                        raw_short,
                        storage,
                    }
                } else if class_id == DE_LAS_DATASET_CLASS_ID {
                    let tail = if version == 2 {
                        Some(DeLasDatasetTail10_1 {
                            raw_longs: [
                                reader.read_u32_le()? as i32,
                                reader.read_u32_le()? as i32,
                                reader.read_u32_le()? as i32,
                            ],
                            raw_shorts: [
                                reader.read_u16_le()?,
                                reader.read_u16_le()?,
                                reader.read_u16_le()?,
                            ],
                        })
                    } else {
                        None
                    };
                    DeChild10_1::LasDataset {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        tail,
                    }
                } else if class_id == DE_COVERAGE_CLASS_ID {
                    DeChild10_1::Coverage {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        properties: read_gp_property_set_slot(reader, max_bytes, refs)?,
                    }
                } else if class_id == DE_TIN_CLASS_ID {
                    DeChild10_1::Tin {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        value_bits: reader.read_f64_le()?.to_bits(),
                        raw_shorts: [
                            reader.read_u16_le()?,
                            reader.read_u16_le()?,
                            reader.read_u16_le()?,
                            reader.read_u16_le()?,
                        ],
                        fields: read_gp_fields_slot(reader, max_bytes, refs, depth + 1)?,
                    }
                } else if class_id == DE_CAD_DRAWING_DATASET_CLASS_ID {
                    DeChild10_1::CadDrawingDataset {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        raw_shorts: [
                            reader.read_u16_le()?,
                            reader.read_u16_le()?,
                            reader.read_u16_le()?,
                            reader.read_u16_le()?,
                        ],
                    }
                } else if class_id == DE_CATALOG_DATASET_CLASS_ID {
                    DeChild10_1::CatalogDataset {
                        version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                        raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
                    }
                } else {
                    DeChild10_1::FeatureDataset {
                        version,
                        vpf_base_version,
                        geo_dataset_version,
                        dataset,
                        extent,
                        spatial_reference,
                    }
                }
            } else {
                let derived_version = match class_id {
                    DE_RASTER_CATALOG_CLASS_ID | DE_RASTER_CATALOG_INFO_CLASS_ID => {
                        Some(read_de_layer_version(reader, 1, "DERasterCatalog")?)
                    }
                    DE_SHAPE_FILE_CLASS_ID => {
                        Some(read_de_layer_version(reader, 1, "DEShapeFile")?)
                    }
                    DE_COVERAGE_FEATURE_CLASS_ID => {
                        Some(read_de_layer_version(reader, 1, "DECoverageFeatureClass")?)
                    }
                    _ => None,
                };
                let version = reader.read_u16_le()?;
                if version > 1 {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "DEFeatureClassBase 版本超限",
                    ));
                }
                // 文件要素类沿用基类默认的零扩展标志。
                let extended = !matches!(
                    class_id,
                    DE_SHAPE_FILE_CLASS_ID
                        | DE_COVERAGE_FEATURE_CLASS_ID
                        | DE_FEATURE_CLASS_INFO_CLASS_ID
                        | DE_RASTER_CATALOG_INFO_CLASS_ID
                );
                let table = if extended {
                    DeFeatureClassTable10_1::Extended(read_gp_de_table(
                        reader,
                        max_bytes,
                        refs,
                        depth + 1,
                    )?)
                } else {
                    DeFeatureClassTable10_1::Compact(read_de_compact_table(
                        reader,
                        max_bytes,
                        refs,
                        depth + 1,
                    )?)
                };
                DeChild10_1::FeatureClass {
                    derived_version,
                    version,
                    table,
                    raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
                    name: read_string_10_1(reader, max_bytes)?,
                    raw_shorts: [
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                        reader.read_u16_le()?,
                    ],
                    extent: read_surround_envelope_slot(
                        reader,
                        max_bytes,
                        refs,
                        "DEFeatureClass 范围",
                    )?,
                    spatial_reference: read_spatial_reference_entry_10_1(reader, max_bytes, refs)?,
                    strings: extended
                        .then(|| {
                            Ok::<_, io::Error>([
                                read_string_10_1(reader, max_bytes)?,
                                read_string_10_1(reader, max_bytes)?,
                            ])
                        })
                        .transpose()?,
                    coverage: (class_id == DE_COVERAGE_FEATURE_CLASS_ID)
                        .then(|| {
                            let first = reader.read_u32_le()? as i32;
                            let short = reader.read_u16_le()?;
                            let second = reader.read_u32_le()? as i32;
                            let (raw_item_count, items) =
                                read_gp_arc_info_items(reader, max_bytes, refs, depth + 1)?;
                            Ok::<_, io::Error>(DeCoverageFeatureClassTail10_1 {
                                longs: [first, second],
                                short,
                                raw_item_count,
                                items,
                            })
                        })
                        .transpose()?,
                }
            };
            Some(Box::new(body))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IDataElement 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(in crate::objects::gp) fn read_typed_data_element_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    interface: &str,
    classes: &[[u8; 16]],
) -> io::Result<RuleSlot10_1<DeChild10_1>> {
    use crate::storage::object_stream::{ObjectHeader, read_header_10_1};

    // 预检只读对象头和登记类。通过接口检查后才消费并登记新键。
    let class = match read_header_10_1(&mut reader.clone())? {
        ObjectHeader::Null => None,
        ObjectHeader::Object { class_id, key } => {
            Some(refs.registered_class(key).unwrap_or(class_id))
        }
    };
    if class.is_some_and(|class_id| !classes.contains(&class_id)) {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            format!("{interface} 对象槽包含不支持的类"),
        ));
    }
    read_gp_data_element_child(reader, max_bytes, refs, depth)
}
