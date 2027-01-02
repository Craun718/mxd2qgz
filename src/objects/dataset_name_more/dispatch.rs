use super::*;

/// 把 IDatasetName 槽的新对象按类标识分派到已闭合读取器（FeatureDatasetName
/// + 本模块六类；含相互递归）。失败向上传播；嵌套体停止透传为
/// [`DatasetNameMoreStop10_1::Nested`]。
fn read_dataset_name_object_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<(DatasetNameMoreBody10_1, Option<DatasetNameMoreStop10_1>)> {
    table.with_nested_dataset_name(|table| {
        read_dataset_name_object_body_10_1(reader, max_bytes, table, class_id, key)
    })
}

fn read_dataset_name_object_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<(DatasetNameMoreBody10_1, Option<DatasetNameMoreStop10_1>)> {
    macro_rules! nested_stop {
        ($body:expr) => {
            $body
                .stop
                .take()
                .map(|inner| DatasetNameMoreStop10_1::Nested {
                    class_id,
                    key,
                    inner: Box::new(inner),
                })
        };
    }
    match class_id {
        TIN_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::Tin(Box::new(read_tin_name_body_10_1(
                reader, max_bytes, table,
            )?)),
            None,
        )),
        REPRESENTATION_CLASS_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::RepresentationClass(Box::new(
                read_representation_class_name_body_10_1(reader, max_bytes, table)?,
            )),
            None,
        )),
        LAS_DATASET_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::LasDataset(Box::new(read_las_dataset_name_body_10_1(
                reader, max_bytes, table,
            )?)),
            None,
        )),
        TERRAIN_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::Terrain(Box::new(read_terrain_name_body_10_1(
                reader, max_bytes, table,
            )?)),
            None,
        )),
        NETWORK_DATASET_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::NetworkDataset(Box::new(read_network_dataset_name(
                reader, max_bytes, table,
            )?)),
            None,
        )),
        AGS_SERVER_OBJECT_NAME => Ok((
            DatasetNameMoreBody10_1::AgsServerObject(Box::new(read_ags_server_object_name_body(
                reader, max_bytes, table,
            )?)),
            None,
        )),
        AGS_SERVER_CONNECTION_NAME => Ok((
            DatasetNameMoreBody10_1::AgsServerConnection(Box::new(
                read_ags_server_connection_name_body(reader, max_bytes, table)?,
            )),
            None,
        )),
        CADASTRAL_FABRIC_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::CadastralFabric(Box::new(
                read_cadastral_fabric_name_body_10_1(reader, max_bytes, table)?,
            )),
            None,
        )),
        TOPOLOGY_NAME_CLASS_ID => {
            let body = read_topology_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!("TopologyName 的名称子槽未读完：{stop:?}"),
                ));
            }
            Ok((DatasetNameMoreBody10_1::Topology(Box::new(body)), None))
        }
        FILE_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::File(Box::new(read_file_name_body_10_1(reader, max_bytes)?)),
            None,
        )),
        SHORTCUT_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::Shortcut(Box::new(read_shortcut_name_body_10_1(
                reader, max_bytes, table, 0,
            )?)),
            None,
        )),
        class_id if is_overlay_gp_name(class_id) => Ok((
            read_overlay_gp_name_body_10_1(reader, max_bytes, table, class_id)?,
            None,
        )),
        LOCATOR_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::Locator(Box::new(read_locator_name_body_10_1(
                reader, max_bytes, table, 0,
            )?)),
            None,
        )),
        LOCATOR_WORKSPACE_NAME_CLASS_ID => Ok((
            DatasetNameMoreBody10_1::LocatorWorkspace(Box::new(
                read_locator_workspace_name_body_10_1(reader, max_bytes, table, 0)?,
            )),
            None,
        )),
        WORKSPACE_NAME_CLASS_ID => {
            let body = read_workspace_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = body.stop.map(
                |WorkspaceNameStop10_1::PropertySetNewObject { class_id, key }| {
                    DatasetNameMoreStop10_1::WorkspacePropertySet { class_id, key }
                },
            );
            Ok((DatasetNameMoreBody10_1::Workspace(Box::new(body)), stop))
        }

        AMS_DATASET_NAME_CLASS_ID => {
            let body = read_ams_dataset_name_10_1(reader, max_bytes, table)?;
            Ok((
                DatasetNameMoreBody10_1::AmsDatasetName(Box::new(body)),
                None,
            ))
        }
        SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID | SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID => {
            let (body, stop) = read_schematic_class_name_body_10_1(reader, max_bytes, table, key)?;
            Ok((
                DatasetNameMoreBody10_1::SchematicClass(Box::new(body)),
                stop,
            ))
        }
        SCHEMATIC_DIAGRAM_NAME_CLASS_ID => {
            let mut stop = None;
            let body = read_schematic_diagram_name_body_10_1(reader, max_bytes, table, &mut stop)?;
            Ok((
                DatasetNameMoreBody10_1::SchematicDiagram(Box::new(body)),
                stop,
            ))
        }
        SCHEMATIC_FOLDER_NAME_CLASS_ID => {
            let mut stop = None;
            let body = read_schematic_folder_name_body_10_1(reader, max_bytes, table, &mut stop)?;
            Ok((
                DatasetNameMoreBody10_1::SchematicFolder(Box::new(body)),
                stop,
            ))
        }
        SCHEMATIC_DATASET_NAME_CLASS_ID | SCHEMATIC_WORKSPACE_NAME_CLASS_ID => {
            let (body, stop) =
                read_schematic_dataset_name_body_10_1(reader, max_bytes, table, key)?;
            Ok((
                DatasetNameMoreBody10_1::SchematicDataset(Box::new(body)),
                stop,
            ))
        }
        CAD_DRAWING_NAME_CLASS_ID => {
            let mut body = read_cad_drawing_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((DatasetNameMoreBody10_1::CadDrawing(Box::new(body)), stop))
        }
        ROUTE_EVENT_SOURCE_NAME_CLASS_ID => {
            let mut body = read_route_event_source_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((
                DatasetNameMoreBody10_1::RouteEventSource(Box::new(body)),
                stop,
            ))
        }
        ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID => {
            let mut stop = None;
            let body =
                read_route_measure_locator_name_body_10_1(reader, max_bytes, table, &mut stop)?;
            Ok((
                DatasetNameMoreBody10_1::RouteMeasureLocator(Box::new(body)),
                stop,
            ))
        }
        IMS_SERVICE_NAME_CLASS_ID => {
            let BookmarkNameEntry10_1::ImsServiceName(body) =
                read_ims_service_name_body_10_1(reader, max_bytes, table)?
            else {
                unreachable!("IMSServiceName 分派返回了其他名称体");
            };
            Ok((DatasetNameMoreBody10_1::ImsServiceName(body), None))
        }
        IMS_METADATA_SERVICE_NAME_CLASS_ID => {
            let BookmarkNameEntry10_1::ImsMetadataServiceName(body) =
                read_ims_metadata_service_name_body_10_1(reader, max_bytes, table)?
            else {
                unreachable!("IMSMetadataServiceName 分派返回了其他名称体");
            };
            Ok((DatasetNameMoreBody10_1::ImsMetadataServiceName(body), None))
        }
        XY_EVENT_SOURCE_NAME_CLASS_ID => {
            let mut body = read_xy_event_source_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((DatasetNameMoreBody10_1::XyEventSource(Box::new(body)), stop))
        }
        NETCDF_FEATURE_CLASS_NAME_CLASS_ID => {
            let mut body = read_netcdf_feature_class_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((
                DatasetNameMoreBody10_1::NetCdfFeatureClass(Box::new(body)),
                stop,
            ))
        }
        NETCDF_TABLE_NAME_CLASS_ID => {
            let mut body = read_netcdf_table_name_body_10_1(reader, max_bytes, table)?;
            let stop = nested_stop!(body);
            Ok((DatasetNameMoreBody10_1::NetCdfTable(Box::new(body)), stop))
        }
        REFERENCED_TABLE_NAME_CLASS_ID => {
            let mut stop = None;
            let body =
                read_referenced_table_name_body_10_1(reader, max_bytes, table, key, &mut stop)?;
            let stop = stop.map(|inner| DatasetNameMoreStop10_1::Nested {
                class_id,
                key,
                inner: Box::new(inner),
            });
            Ok((
                DatasetNameMoreBody10_1::ReferencedTable(Box::new(body)),
                stop,
            ))
        }
        FGDB_FEATURE_CLASS_NAME_CLASS_ID | COVERAGE_FEATURE_CLASS_NAME_CLASS_ID => {
            let body = if class_id == COVERAGE_FEATURE_CLASS_NAME_CLASS_ID {
                read_coverage_feature_class_name_body_10_1(reader, max_bytes, table, key)?
            } else {
                read_fgdb_feature_class_name_body_10_1(reader, max_bytes, table, key)?
            };
            let stop =
                body.stop
                    .as_ref()
                    .map(|reason| DatasetNameMoreStop10_1::FeatureClassNameStopped {
                        class_id,
                        key,
                        reason: format!("{reason:?}"),
                    });
            Ok((
                DatasetNameMoreBody10_1::FeatureClassName(Box::new(body)),
                stop,
            ))
        }
        TABLE_NAME_CLASS_ID | FGDB_TABLE_NAME_CLASS_ID | OBJECT_CLASS_NAME_CLASS_ID => {
            let (body, _) = if class_id == FGDB_TABLE_NAME_CLASS_ID {
                read_fgdb_table_name_body_10_1(reader, table, max_bytes)?
            } else {
                read_table_name_body_10_1(reader, table, max_bytes)?
            };
            if matches!(class_id, TABLE_NAME_CLASS_ID | OBJECT_CLASS_NAME_CLASS_ID)
                && matches!(body.workspace, WorkspaceNameEntry10_1::Null)
            {
                table.mark_table_name_with_null_workspace(key);
            }
            let stop = match &body.workspace {
                WorkspaceNameEntry10_1::Unsupported { class_id, key } => {
                    Some(DatasetNameMoreStop10_1::SlotUnsupported {
                        class_id: *class_id,
                        key: *key,
                    })
                }
                WorkspaceNameEntry10_1::NewObject(workspace) => workspace.stop.map(|reason| {
                    let WorkspaceNameStop10_1::PropertySetNewObject { class_id, key } = reason;
                    DatasetNameMoreStop10_1::WorkspacePropertySet { class_id, key }
                }),
                _ => None,
            };
            let stop = stop.map(|inner| DatasetNameMoreStop10_1::Nested {
                class_id,
                key,
                inner: Box::new(inner),
            });
            Ok((DatasetNameMoreBody10_1::Table(Box::new(body)), stop))
        }
        RASTER_DATASET_NAME_CLASS_ID
        | RASTER_DATASET_NAME83_CLASS_ID
        | FGDB_RASTER_DATASET_NAME_CLASS_ID
        | NETCDF_RASTER_DATASET_NAME_CLASS_ID
        | CACHE_RASTER_DATASET_NAME_CLASS_ID
        | INTERNET_TILED_LAYER_NAME_CLASS_ID
        | FUNCTION_RASTER_DATASET_NAME_CLASS_ID
        | RASTER_TYPE_NAME_CLASS_ID
        | WCS_CONNECTION_NAME_CLASS_ID
        | IMAGE_SERVER_NAME_CLASS_ID
        | IS_RASTER_DATASET_NAME_CLASS_ID
        | AIS_IMAGE_SERVICE_NAME_CLASS_ID
        | ACCESS_RASTER_DATASET_NAME_CLASS_ID
        | SDE_RASTER_DATASET_NAME_CLASS_ID
        | MOSAIC_DATASET_NAME_CLASS_ID
        | RASTER_BAND_COLLECTION_NAME_CLASS_ID
        | WCS_COVERAGE_NAME_CLASS_ID
        | WMS_CONNECTION_NAME_CLASS_ID
        | WMTS_CONNECTION_NAME_CLASS_ID => {
            let body =
                read_supported_raster_name_body_10_1(reader, max_bytes, table, class_id, key)?;
            Ok((DatasetNameMoreBody10_1::RasterDataset(Box::new(body)), None))
        }
        RASTER_BAND_NAME_CLASS_ID | RASTER_CATALOG_NAME_CLASS_ID => {
            let body =
                read_supported_raster_name_body_10_1(reader, max_bytes, table, class_id, key)?;
            Ok((DatasetNameMoreBody10_1::RasterTable(Box::new(body)), None))
        }
        FEATURE_DATASET_NAME_CLASS_ID | COVERAGE_NAME_CLASS_ID => {
            let body = if class_id == COVERAGE_NAME_CLASS_ID {
                read_coverage_name_body_10_1(reader, max_bytes, table, key)?
            } else {
                read_feature_dataset_name_body_10_1(reader, max_bytes, table, key)?
            };
            let stop = body.stop.map(|inner| match inner {
                FeatureDatasetNameStop10_1::WorkspacePropertySetNewObject { class_id, key } => {
                    DatasetNameMoreStop10_1::WorkspacePropertySet { class_id, key }
                }
                FeatureDatasetNameStop10_1::WorkspaceUnsupported { class_id, key } => {
                    DatasetNameMoreStop10_1::SlotUnsupported { class_id, key }
                }
            });
            Ok((
                DatasetNameMoreBody10_1::FeatureDataset(Box::new(body)),
                stop,
            ))
        }
        GEOMETRIC_NETWORK_NAME_CLASS_ID => {
            let mut body = read_geometric_network_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((
                DatasetNameMoreBody10_1::GeometricNetwork(Box::new(body)),
                stop,
            ))
        }
        RELATIONSHIP_CLASS_NAME_CLASS_ID => {
            let mut body = read_relationship_class_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((
                DatasetNameMoreBody10_1::RelationshipClass(Box::new(body)),
                stop,
            ))
        }
        MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID => {
            let mut body =
                read_memory_relationship_class_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((
                DatasetNameMoreBody10_1::MemoryRelationshipClass(Box::new(body)),
                stop,
            ))
        }
        QUERY_TABLE_NAME_CLASS_ID => {
            let mut body = read_query_table_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((DatasetNameMoreBody10_1::QueryTable(Box::new(body)), stop))
        }
        TABLE_QUERY_NAME_CLASS_ID => {
            let mut body = read_table_query_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((DatasetNameMoreBody10_1::TableQuery(Box::new(body)), stop))
        }
        FEATURE_QUERY_NAME_CLASS_ID => {
            let mut body = read_feature_query_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = body
                .table
                .stop
                .take()
                .map(|inner| DatasetNameMoreStop10_1::Nested {
                    class_id,
                    key,
                    inner: Box::new(inner),
                });
            Ok((DatasetNameMoreBody10_1::FeatureQuery(Box::new(body)), stop))
        }
        REL_QUERY_TABLE_NAME_CLASS_ID => {
            let mut body = read_rel_query_table_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((DatasetNameMoreBody10_1::RelQueryTable(Box::new(body)), stop))
        }
        DB_TABLE_NAME_CLASS_ID => {
            let mut body = read_db_table_name_body_10_1(reader, max_bytes, table, key)?;
            let stop = nested_stop!(body);
            Ok((DatasetNameMoreBody10_1::DbTable(Box::new(body)), stop))
        }
        _ => unreachable!("调用方先按类标识判定，此处必为支持的类"),
    }
}

/// 读取并分类一个 IDatasetName 槽（请求 IID `{89E75917-…}`）：空引用/回引
/// 原样返回；新对象命中支持的类时分派（嵌套体停止透传为 `Nested`）；其余类为
/// 停止点并回退到槽位起点。`stop_out` 带出停止原因（无停止时为 `None`）。
///
/// B 轮接线起为本模块与 `dataset_name` / `layers::feature_layer`（FCN ⑦
/// 选择子 !=0 槽）共用的统一分派入口（支持的类含 FeatureDatasetName，与第六轮
/// 读取器的 FeatureDatasetName 臂互斥不复读）。
pub fn read_dataset_name_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<DatasetNameMoreSlot10_1> {
    read_dataset_name_slot_with_depth_10_1(reader, max_bytes, table, stop_out, 0)
}

/// 带 FCN 递归深度预算的 IDatasetName 槽分派器。
pub(crate) fn read_dataset_name_slot_with_depth_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
    depth: usize,
) -> io::Result<DatasetNameMoreSlot10_1> {
    read_name_slot_with_depth_10_1(reader, max_bytes, table, stop_out, depth, |class_id| {
        matches!(
            class_id,
            FEATURE_CLASS_NAME_CLASS_ID
                | FEATURE_DATASET_NAME_CLASS_ID
                | COVERAGE_NAME_CLASS_ID
                | CAD_DRAWING_NAME_CLASS_ID
                | COVERAGE_FEATURE_CLASS_NAME_CLASS_ID
                | GEOMETRIC_NETWORK_NAME_CLASS_ID
                | RELATIONSHIP_CLASS_NAME_CLASS_ID
                | MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID
                | QUERY_TABLE_NAME_CLASS_ID
                | TABLE_QUERY_NAME_CLASS_ID
                | FEATURE_QUERY_NAME_CLASS_ID
                | REL_QUERY_TABLE_NAME_CLASS_ID
                | DB_TABLE_NAME_CLASS_ID
        )
    })
}

/// 从 IName 槽读取已有对象体布局的表或要素类名称。
pub(crate) fn read_tabular_name_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<DatasetNameMoreSlot10_1> {
    read_name_slot_with_depth_10_1(reader, max_bytes, table, stop_out, 0, is_tabular_name)
}

fn is_tabular_name(class_id: [u8; 16]) -> bool {
    matches!(
        class_id,
        FEATURE_CLASS_NAME_CLASS_ID
            | FGDB_FEATURE_CLASS_NAME_CLASS_ID
            | COVERAGE_FEATURE_CLASS_NAME_CLASS_ID
            | TABLE_NAME_CLASS_ID
            | OBJECT_CLASS_NAME_CLASS_ID
            | FGDB_TABLE_NAME_CLASS_ID
            | RASTER_BAND_NAME_CLASS_ID
            | RASTER_CATALOG_NAME_CLASS_ID
            | RELATIONSHIP_CLASS_NAME_CLASS_ID
            | SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID
            | SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID
            | NETCDF_TABLE_NAME_CLASS_ID
            | REFERENCED_TABLE_NAME_CLASS_ID
            | NETCDF_FEATURE_CLASS_NAME_CLASS_ID
            | XY_EVENT_SOURCE_NAME_CLASS_ID
            | ROUTE_EVENT_SOURCE_NAME_CLASS_ID
            | AMS_DATASET_NAME_CLASS_ID
            | QUERY_TABLE_NAME_CLASS_ID
            | TABLE_QUERY_NAME_CLASS_ID
            | FEATURE_QUERY_NAME_CLASS_ID
            | REL_QUERY_TABLE_NAME_CLASS_ID
            | DB_TABLE_NAME_CLASS_ID
    )
}

fn is_overlay_gp_name(class_id: [u8; 16]) -> bool {
    matches!(
        class_id,
        GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID
            | GP_DRAG_DROP_OBJECT_NAME_CLASS_ID
            | GP_TOOL_NAME_CLASS_ID
            | GP_SERVER_TOOL_NAME_CLASS_ID
            | GP_SERVER_TOOLBOX_NAME_CLASS_ID
            | GP_PYTHON_TOOLBOX_NAME_CLASS_ID
            | GP_TOOLBOX_NAME_CLASS_ID
            | GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID
            | GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID
            | GP_VALUE_TABLE_TYPE_NAME_CLASS_ID
            | GP_MULTI_VALUE_TYPE_NAME_CLASS_ID
            | GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID
            | GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID
            | GP_DATA_TYPE_NAME_CLASS_ID
            | GP_FUNCTION_NAME_CLASS_ID
    )
}

// 将地理处理名称分派独立为一个栈帧，避免数据集名称递归累积这些临时值。
#[inline(never)]
fn read_overlay_gp_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
) -> io::Result<DatasetNameMoreBody10_1> {
    match class_id {
        GP_DRAG_DROP_OBJECT_NAME_CLASS_ID => {
            let (version, source) =
                read_gp_drag_drop_object_name_body_10_1(reader, max_bytes, table, 0)?;
            Ok(DatasetNameMoreBody10_1::GpDragDropObjectName { version, source })
        }
        GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID => {
            let (version, name) = read_gp_in_memory_toolbox_name_body_10_1(reader, max_bytes)?;
            Ok(DatasetNameMoreBody10_1::GpInMemoryToolboxName { version, name })
        }
        GP_TOOL_NAME_CLASS_ID => Ok(DatasetNameMoreBody10_1::GpToolName(
            read_gp_tool_name_body_10_1(reader, max_bytes, table, 0)?,
        )),
        GP_SERVER_TOOL_NAME_CLASS_ID => Ok(DatasetNameMoreBody10_1::GpServerToolName(
            read_gp_server_tool_name_body_10_1(reader, max_bytes, table, 0)?,
        )),
        GP_SERVER_TOOLBOX_NAME_CLASS_ID => Ok(DatasetNameMoreBody10_1::GpServerToolboxName(
            Box::new(read_gp_server_toolbox_name_body_10_1(reader, max_bytes)?),
        )),
        GP_PYTHON_TOOLBOX_NAME_CLASS_ID => {
            Ok(DatasetNameMoreBody10_1::GpPythonToolboxName(Box::new(
                read_gp_python_toolbox_name_body_10_1(reader, max_bytes, table)?,
            )))
        }
        GP_TOOLBOX_NAME_CLASS_ID => Ok(DatasetNameMoreBody10_1::GpToolboxName(Box::new(
            read_gp_toolbox_name_body_10_1(reader, max_bytes, table)?,
        ))),
        GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID => {
            Ok(DatasetNameMoreBody10_1::GpGraphDataTableTypeName(Box::new(
                read_gp_graph_data_table_type_name_body_10_1(reader, max_bytes, table)?,
            )))
        }
        GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID => {
            Ok(DatasetNameMoreBody10_1::GpCompositeDataTypeName(Box::new(
                read_gp_composite_data_type_name_body_10_1(reader, max_bytes, table, 0)?,
            )))
        }
        GP_VALUE_TABLE_TYPE_NAME_CLASS_ID => {
            Ok(DatasetNameMoreBody10_1::GpValueTableTypeName(Box::new(
                read_gp_value_table_type_name_body_10_1(reader, max_bytes, table, 0)?,
            )))
        }
        GP_MULTI_VALUE_TYPE_NAME_CLASS_ID => {
            Ok(DatasetNameMoreBody10_1::GpMultiValueTypeName(Box::new(
                read_gp_multi_value_type_name_body_10_1(reader, max_bytes, table, 0)?,
            )))
        }
        GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID => {
            Ok(DatasetNameMoreBody10_1::GpSaGeoDataTypeName(Box::new(
                read_gp_sa_geo_data_type_name_body_10_1(reader, max_bytes, table, 0)?,
            )))
        }
        GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID => {
            Ok(DatasetNameMoreBody10_1::GpSaTopoFeaturesTypeName(Box::new(
                read_gp_sa_topo_features_type_name_body_10_1(reader, max_bytes, table, 0)?,
            )))
        }
        GP_DATA_TYPE_NAME_CLASS_ID => Ok(DatasetNameMoreBody10_1::GpDataTypeName(Box::new(
            read_gp_data_type_name_body_10_1(reader, max_bytes, table)?,
        ))),
        GP_FUNCTION_NAME_CLASS_ID => Ok(DatasetNameMoreBody10_1::GpFunctionName(Box::new(
            read_gp_function_name_body_10_1(reader, max_bytes, table)?,
        ))),
        _ => unreachable!("调用方已筛选地理处理名称"),
    }
}

/// 读取叠加格网中已核对持久化体的 IName。
pub(crate) fn read_overlay_name_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<DatasetNameMoreSlot10_1> {
    read_name_slot_with_depth_10_1(
        reader,
        max_bytes,
        table,
        stop_out,
        0,
        is_supported_generic_name,
    )
}

/// 共用 IName 槽中已有持久化体读取器的类。
pub(crate) fn is_supported_generic_name(class_id: [u8; 16]) -> bool {
    is_tabular_name(class_id)
        || is_overlay_gp_name(class_id)
        || matches!(
            class_id,
            RASTER_DATASET_NAME_CLASS_ID
                | RASTER_DATASET_NAME83_CLASS_ID
                | FGDB_RASTER_DATASET_NAME_CLASS_ID
                | NETCDF_RASTER_DATASET_NAME_CLASS_ID
                | CACHE_RASTER_DATASET_NAME_CLASS_ID
                | INTERNET_TILED_LAYER_NAME_CLASS_ID
                | FUNCTION_RASTER_DATASET_NAME_CLASS_ID
                | RASTER_TYPE_NAME_CLASS_ID
                | WCS_CONNECTION_NAME_CLASS_ID
                | IMAGE_SERVER_NAME_CLASS_ID
                | IS_RASTER_DATASET_NAME_CLASS_ID
                | AIS_IMAGE_SERVICE_NAME_CLASS_ID
                | ACCESS_RASTER_DATASET_NAME_CLASS_ID
                | SDE_RASTER_DATASET_NAME_CLASS_ID
                | MOSAIC_DATASET_NAME_CLASS_ID
                | RASTER_BAND_COLLECTION_NAME_CLASS_ID
                | WCS_COVERAGE_NAME_CLASS_ID
                | WMS_CONNECTION_NAME_CLASS_ID
                | WMTS_CONNECTION_NAME_CLASS_ID
                | WORKSPACE_NAME_CLASS_ID
                | LOCATOR_NAME_CLASS_ID
                | LOCATOR_WORKSPACE_NAME_CLASS_ID
                | SHORTCUT_NAME_CLASS_ID
                | FILE_NAME_CLASS_ID
                | AGS_SERVER_OBJECT_NAME
                | AGS_SERVER_CONNECTION_NAME
                | FEATURE_DATASET_NAME_CLASS_ID
                | TOPOLOGY_NAME_CLASS_ID
                | CADASTRAL_FABRIC_NAME_CLASS_ID
                | ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID
                | COVERAGE_NAME_CLASS_ID
                | TIN_NAME_CLASS_ID
                | TERRAIN_NAME_CLASS_ID
                | LAS_DATASET_NAME_CLASS_ID
                | REPRESENTATION_CLASS_NAME_CLASS_ID
                | NETWORK_DATASET_NAME_CLASS_ID
                | GEOMETRIC_NETWORK_NAME_CLASS_ID
                | MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID
                | CAD_DRAWING_NAME_CLASS_ID
                | SCHEMATIC_DATASET_NAME_CLASS_ID
                | SCHEMATIC_DIAGRAM_NAME_CLASS_ID
                | SCHEMATIC_FOLDER_NAME_CLASS_ID
                | SCHEMATIC_WORKSPACE_NAME_CLASS_ID
                | IMS_SERVICE_NAME_CLASS_ID
                | IMS_METADATA_SERVICE_NAME_CLASS_ID
        )
}

/// 两个端点槽请求 IName，共用已有表名称和要素类名称读取器。
pub(super) fn read_relationship_endpoint_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<DatasetNameMoreSlot10_1> {
    read_name_slot_with_depth_10_1(reader, max_bytes, table, stop_out, 0, |class_id| {
        matches!(
            class_id,
            FEATURE_CLASS_NAME_CLASS_ID
                | FGDB_FEATURE_CLASS_NAME_CLASS_ID
                | TABLE_NAME_CLASS_ID
                | OBJECT_CLASS_NAME_CLASS_ID
                | QUERY_TABLE_NAME_CLASS_ID
                | TABLE_QUERY_NAME_CLASS_ID
                | FEATURE_QUERY_NAME_CLASS_ID
                | DB_TABLE_NAME_CLASS_ID
        )
    })
}

pub(super) fn read_name_slot_with_depth_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
    depth: usize,
    accepts: impl Fn([u8; 16]) -> bool,
) -> io::Result<DatasetNameMoreSlot10_1> {
    // 整体事务：入口克隆 trial 游标与暂存登记表，成功返回（含停止）才提交；
    // 任何失败（截断、嵌套体错误）与未知类回退路径都不推进调用者游标、
    // 不修改登记表。
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let result = (|| -> io::Result<DatasetNameMoreSlot10_1> {
        let entry = match read_object_entry_10_1(&mut trial, &mut staged)? {
            ObjectEntry10_1::BackReference { class_id, key } => {
                // 原生按键取回对象并请求接口，回引头中的类标识不参与接口查询。
                let class_id = staged.registered_class(key).unwrap_or(class_id);
                ObjectEntry10_1::BackReference { class_id, key }
            }
            entry => entry,
        };
        match entry {
            ObjectEntry10_1::Null => Ok(DatasetNameMoreSlot10_1::Null),
            ObjectEntry10_1::BackReference { class_id, key }
            | ObjectEntry10_1::NewObject { class_id, key }
                if !accepts(class_id) =>
            {
                staged = table.clone();
                trial = reader.clone();
                *stop_out = Some(DatasetNameMoreStop10_1::SlotUnsupported { class_id, key });
                Ok(DatasetNameMoreSlot10_1::Unsupported { class_id, key })
            }
            ObjectEntry10_1::BackReference { class_id, key } => {
                Ok(DatasetNameMoreSlot10_1::BackReference { class_id, key })
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                if class_id == FEATURE_CLASS_NAME_CLASS_ID {
                    if depth >= MAX_FEATURE_CLASS_NAME_NESTING_DEPTH {
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            format!(
                                "FeatureClassName 递归深度超过读取器限额 {MAX_FEATURE_CLASS_NAME_NESTING_DEPTH}（防栈溢出，非原生限制）"
                            ),
                        ));
                    }
                    let body = staged.with_nested_dataset_name(|table| {
                        crate::layers::feature_layer::read_feature_class_name_body_with_depth_10_1(
                            &mut trial,
                            max_bytes,
                            table,
                            key,
                            depth + 1,
                        )
                    })?;
                    *stop_out = body.stop.as_ref().map(|reason| {
                        DatasetNameMoreStop10_1::FeatureClassNameStopped {
                            class_id,
                            key,
                            reason: format!("{reason:?}"),
                        }
                    });
                    return Ok(DatasetNameMoreSlot10_1::Body(
                        DatasetNameMoreBody10_1::FeatureClassName(Box::new(body)),
                    ));
                }
                let (body, stop) = read_dataset_name_object_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    class_id,
                    key,
                )?;
                *stop_out = stop;
                Ok(DatasetNameMoreSlot10_1::Body(body))
            }
        }
    })()?;
    *reader = trial;
    *table = staged;
    Ok(result)
}
/// 读取关系查询表的关系类名称槽，复用已验证的两种 IName 实现。
pub(crate) fn read_relationship_name_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<DatasetNameMoreSlot10_1> {
    read_name_slot_with_depth_10_1(reader, max_bytes, table, stop_out, 0, |class_id| {
        matches!(
            class_id,
            RELATIONSHIP_CLASS_NAME_CLASS_ID | MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID
        )
    })
}
