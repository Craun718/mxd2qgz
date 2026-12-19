//! ArcMap 10.1 书签和地理处理对象共用的 IName 与 IEnvelope 槽。

use super::*;
use crate::layers::cache_tile_reader::{
    AGS_SERVER_CONNECTION_NAME, AGS_SERVER_OBJECT_NAME, AgsServerConnectionName10_1,
    AgsServerObjectName10_1, read_ags_server_connection_name_body,
    read_ags_server_object_name_body,
};
use crate::layers::feature_layer::{
    COVERAGE_FEATURE_CLASS_NAME_CLASS_ID, FEATURE_CLASS_NAME_CLASS_ID,
    FGDB_FEATURE_CLASS_NAME_CLASS_ID, FeatureClassNamePrefix10_1,
    read_coverage_feature_class_name_body_10_1, read_feature_class_name_body_10_1,
    read_fgdb_feature_class_name_body_10_1,
};
use crate::layers::feature_layer_tail::{UID_CLASS_ID, UidBody10_1, read_uid_body_10_1};
use crate::layers::fgdb_raster_dataset_name::FGDB_RASTER_DATASET_NAME_CLASS_ID;
use crate::layers::image_server_layer_tail::IMAGE_SERVER_NAME_CLASS_ID;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::layers::na_layer::{
    NETWORK_DATASET_NAME_CLASS_ID, NetworkDatasetName10_1, read_network_dataset_name,
};
use crate::layers::raster_dataset_name::RASTER_CATALOG_NAME_CLASS_ID;
use crate::layers::raster_dataset_name::{
    ACCESS_RASTER_DATASET_NAME_CLASS_ID, AIS_IMAGE_SERVICE_NAME_CLASS_ID,
    CACHE_RASTER_DATASET_NAME_CLASS_ID, FUNCTION_RASTER_DATASET_NAME_CLASS_ID,
    INTERNET_TILED_LAYER_NAME_CLASS_ID, IS_RASTER_DATASET_NAME_CLASS_ID,
    MOSAIC_DATASET_NAME_CLASS_ID, NETCDF_RASTER_DATASET_NAME_CLASS_ID,
    RASTER_BAND_COLLECTION_NAME_CLASS_ID, RASTER_BAND_NAME_CLASS_ID, RASTER_DATASET_NAME_CLASS_ID,
    RASTER_DATASET_NAME83_CLASS_ID, RASTER_TYPE_NAME_CLASS_ID, RasterDatasetNameEntryBody10_1,
    SDE_RASTER_DATASET_NAME_CLASS_ID, read_supported_raster_name_body_10_1,
};
use crate::layers::scene_layer_properties::{
    TIN_NAME_CLASS_ID, TinName10_1, read_tin_name_body_10_1,
};
use crate::layers::terrain_layer::{
    TERRAIN_NAME_CLASS_ID, TerrainName10_1, read_terrain_name_body_10_1,
};
use crate::layers::wcs_name::{
    WCS_CONNECTION_NAME_CLASS_ID, WCS_COVERAGE_NAME_CLASS_ID, WMS_CONNECTION_NAME_CLASS_ID,
    WMTS_CONNECTION_NAME_CLASS_ID,
};
use crate::maps::standalone_table::{
    FGDB_TABLE_NAME_CLASS_ID, OBJECT_CLASS_NAME_CLASS_ID, TABLE_NAME_CLASS_ID,
    read_fgdb_table_name_body_10_1, read_table_name_body_10_1,
};
use crate::objects::ams_dataset_name::{
    AMS_DATASET_NAME_CLASS_ID, AmsDatasetName10_1, read_ams_dataset_name_10_1,
};
use crate::objects::dataset_name::{
    COVERAGE_NAME_CLASS_ID, FEATURE_DATASET_NAME_CLASS_ID, FeatureDatasetNameBody10_1,
    TOPOLOGY_NAME_CLASS_ID, TopologyNameBody10_1, read_coverage_name_body_10_1,
    read_feature_dataset_name_body_10_1, read_topology_name_body_10_1,
};
use crate::objects::dataset_name_more::{
    CAD_DRAWING_NAME_CLASS_ID, CadDrawingNameBody10_1, DB_TABLE_NAME_CLASS_ID, DbTableNameBody10_1,
    FEATURE_QUERY_NAME_CLASS_ID, FeatureQueryNameBody10_1, GEOMETRIC_NETWORK_NAME_CLASS_ID,
    GeometricNetworkNameBody10_1, MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID,
    MemoryRelationshipClassNameBody10_1, NETCDF_FEATURE_CLASS_NAME_CLASS_ID,
    NETCDF_TABLE_NAME_CLASS_ID, NetCdfFeatureClassNameBody10_1, NetCdfTableNameBody10_1,
    QUERY_TABLE_NAME_CLASS_ID, QueryTableNameBody10_1, REFERENCED_TABLE_NAME_CLASS_ID,
    REL_QUERY_TABLE_NAME_CLASS_ID, RELATIONSHIP_CLASS_NAME_CLASS_ID, ReferencedTableNameBody10_1,
    RelQueryTableNameBody10_1, RelationshipClassNameBody10_1,
    SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID, SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID,
    SchematicClassNameBody10_1, TABLE_QUERY_NAME_CLASS_ID, TableQueryNameBody10_1,
    XY_EVENT_SOURCE_NAME_CLASS_ID, XyEventSourceNameBody10_1, read_cad_drawing_name_body_10_1,
    read_cadastral_fabric_name_body_10_1, read_db_table_name_body_10_1,
    read_feature_query_name_body_10_1, read_geometric_network_name_body_10_1,
    read_memory_relationship_class_name_body_10_1, read_netcdf_feature_class_name_body_10_1,
    read_netcdf_table_name_body_10_1, read_query_table_name_body_10_1,
    read_referenced_table_name_body_10_1, read_rel_query_table_name_body_10_1,
    read_relationship_class_name_body_10_1, read_schematic_class_name_body_10_1,
    read_table_query_name_body_10_1, read_xy_event_source_name_body_10_1,
};
use crate::objects::dataset_name_more::{
    SCHEMATIC_DATASET_NAME_CLASS_ID, SCHEMATIC_FOLDER_NAME_CLASS_ID, SchematicDatasetNameBody10_1,
    SchematicFolderNameBody10_1, read_schematic_dataset_name_body_10_1,
    read_schematic_folder_name_body_10_1,
};
use crate::objects::dataset_name_more::{
    SCHEMATIC_DIAGRAM_NAME_CLASS_ID, SchematicDiagramNameBody10_1,
    read_schematic_diagram_name_body_10_1,
};
use crate::objects::envelope::{ENVELOPE_CLASS_ID, Envelope10_1, read_envelope_10_1};
use crate::objects::property_set::{
    PROPERTY_SET_CLASS_ID, PropertySetObjectStream10_1, read_property_set_object_stream_10_1,
};
use crate::objects::route_event_name::{
    ROUTE_EVENT_SOURCE_NAME_CLASS_ID, ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID,
    RouteEventSourceNameBody10_1, RouteMeasureLocatorName10_1,
    read_route_event_source_name_body_10_1, read_route_measure_locator_name_body_10_1,
};
use crate::objects::workspace_name::WorkspaceNameEntry10_1;
use crate::objects::workspace_name::{
    WORKSPACE_NAME_CLASS_ID, WorkspaceNamePrefix10_1, read_workspace_name_body_10_1,
};
use crate::storage::class_id_hex;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// AOIBookmark 位置包络槽（请求 IID `{1B077914-…}` IEnvelope）的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum BookmarkEnvelopeEntry10_1 {
    /// 16 字节全零类标识：空引用标记，无键、无对象体。
    Null,
    /// 键已在本会话登记：20 字节回引条目，其后没有对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 未见过的新键且类标识为 Envelope：已读取完整 Envelope 对象体
    /// （[`crate::objects::envelope`] 覆盖全部版本分支，整体消费）。
    Envelope { key: u32, body: Envelope10_1 },
}

pub(super) const MAX_BOOKMARK_NAME_NESTING: usize = 16;

/// FeatureBookmark 名称对象槽（请求 IID `{4BA33331-…}` IName）的分类结果。
///
/// 支持已取证且完整消费的名称体。
#[derive(Debug, Clone, PartialEq)]
pub enum BookmarkNameEntry10_1 {
    /// 16 字节全零类标识：空引用标记。
    Null,
    /// 键已在本会话登记：20 字节回引条目，其后没有对象体。
    BackReference {
        class_id: [u8; 16],
        key: u32,
    },
    /// 内联要素类名称对象。
    FeatureClassName(Box<FeatureClassNamePrefix10_1>),
    RasterCatalogName(Box<FeatureClassNamePrefix10_1>),
    /// 内联表名称对象；不代表能够打开为要素类。
    TableName(Box<crate::maps::standalone_table::TableNameBody10_1>),
    /// FileGDB 表名称包装；内联 TableName 体沿用同一读取器。
    FgdbTableName(Box<crate::maps::standalone_table::TableNameBody10_1>),
    /// 栅格波段名称。
    RasterBandName(Box<RasterDatasetNameEntryBody10_1>),
    RasterDatasetName(Box<RasterDatasetNameEntryBody10_1>),
    /// Schematic 图表类或元素类名称；内层数据源名称共享对象表。
    SchematicClassName(Box<SchematicClassNameBody10_1>),
    SchematicDatasetName(Box<SchematicDatasetNameBody10_1>),
    /// 与 SchematicDatasetName 共用持久化字段布局。
    SchematicWorkspaceName(Box<SchematicDatasetNameBody10_1>),
    SchematicFolderName(Box<SchematicFolderNameBody10_1>),
    SchematicDiagramName(Box<SchematicDiagramNameBody10_1>),
    /// ObjectClassName 工厂实际创建的 FdbTableName；持久化体与 TableName
    /// 相同，但保留流内身份。
    ObjectClassName(Box<crate::maps::standalone_table::TableNameBody10_1>),
    /// 查询表名称；查询描述新对象未闭合时作为停止点。
    QueryTableName(Box<QueryTableNameBody10_1>),
    FeatureQueryName(Box<FeatureQueryNameBody10_1>),
    NetCdfFeatureClassName(Box<NetCdfFeatureClassNameBody10_1>),
    NetCdfTableName(Box<NetCdfTableNameBody10_1>),
    DbTableName(Box<DbTableNameBody10_1>),
    GeometricNetworkName(Box<GeometricNetworkNameBody10_1>),
    NetworkDatasetName(Box<NetworkDatasetName10_1>),
    TinName(Box<TinName10_1>),
    LasDatasetName(Box<LasDatasetName10_1>),
    RepresentationClassName(Box<RepresentationClassName10_1>),
    GpDataTypeName(Box<GpDataTypeName10_1>),
    GpFunctionName(Box<GpFunctionName10_1>),
    GpSaTopoFeaturesTypeName(Box<GpSaTopoFeaturesTypeName10_1>),
    GpValueTableTypeName {
        version: i16,
        raw_column_count: i32,
        columns: Vec<GpValueTableColumnType10_1>,
    },
    GpEnvironment(Box<GpEnvironment10_1>),
    MdProcess(Box<MdProcess10_1>),
    GpDragDropObjectName {
        version: i16,
        source: Box<BookmarkNameEntry10_1>,
    },
    GpServerToolName(Box<GpServerToolName10_1>),
    GpServerToolboxName {
        version: i16,
        name: String,
        connection_strings: Option<[String; 5]>,
    },
    GpPythonToolboxName {
        version: i16,
        name: String,
        workspace: RuleSlot10_1<WorkspaceNamePrefix10_1>,
    },
    GpToolboxName(Box<GpToolboxName10_1>),
    GpToolName(Box<GpToolName10_1>),
    GpInMemoryToolboxName {
        version: i16,
        name: String,
    },
    GpSaGeoDataTypeName {
        version: i16,
        body: Box<GpSaGeoDataTypeName10_1>,
    },
    GpGraphDataTableTypeName {
        version: i16,
        strings: [String; 4],
        type_uid: RuleSlot10_1<UidBody10_1>,
    },
    GpCompositeDataTypeName {
        version: i16,
        raw_member_count: i32,
        members: Vec<BookmarkNameEntry10_1>,
    },
    GpMultiValueTypeName {
        version: i16,
        element_type: Box<BookmarkNameEntry10_1>,
    },
    LocatorName {
        version: i16,
        strings: [String; 4],
        source: Box<BookmarkNameEntry10_1>,
    },
    LocatorWorkspaceProperties(Box<PropertySetObjectStream10_1>),
    LocatorWorkspaceUid(UidBody10_1),
    LocatorWorkspaceName {
        version: i16,
        strings: [String; 2],
        source: Box<BookmarkNameEntry10_1>,
    },
    ShortcutName {
        version: i16,
        name_string: String,
        target: Box<BookmarkNameEntry10_1>,
    },
    FileName {
        version: i16,
        name_string: String,
    },
    ImsServiceName(Box<ImsServiceName10_1>),
    ImsMetadataServiceName(Box<ImsMetadataServiceName10_1>),
    AgsServerObjectName(Box<AgsServerObjectName10_1>),
    AgsServerConnectionName(Box<AgsServerConnectionName10_1>),
    CadastralFabricName(Box<CadastralFabricName10_1>),
    TerrainName(Box<TerrainName10_1>),
    TopologyName(Box<TopologyNameBody10_1>),
    FeatureDatasetName(Box<FeatureDatasetNameBody10_1>),
    CoverageName(Box<FeatureDatasetNameBody10_1>),
    WorkspaceName(Box<WorkspaceNamePrefix10_1>),
    CadDrawingName(Box<CadDrawingNameBody10_1>),
    ReferencedTableName(Box<ReferencedTableNameBody10_1>),
    XyEventSourceName(Box<XyEventSourceNameBody10_1>),
    RouteEventSourceName(Box<RouteEventSourceNameBody10_1>),
    RouteMeasureLocatorName(Box<RouteMeasureLocatorName10_1>),
    TableQueryName(Box<TableQueryNameBody10_1>),
    RelQueryTableName(Box<RelQueryTableNameBody10_1>),
    /// 关系类名称；可完整读取持久化体，不表示原生 IName::Open 后能取得
    /// IFeatureClass。
    RelationshipClassName(Box<RelationshipClassNameBody10_1>),
    /// 内存关系类名称；边界同 RelationshipClassName。
    MemoryRelationshipClassName(Box<MemoryRelationshipClassNameBody10_1>),
    AmsDatasetName(Box<AmsDatasetName10_1>),
}

pub(crate) fn read_surround_envelope_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    slot: &str,
) -> io::Result<BookmarkEnvelopeEntry10_1> {
    let envelope_offset = reader.position();
    Ok(match read_object_entry_10_1(reader, table)? {
        ObjectEntry10_1::Null => BookmarkEnvelopeEntry10_1::Null,
        ObjectEntry10_1::BackReference { class_id, key } => {
            let registered = table.registered_class(key);
            if registered.is_some_and(|class| class != ENVELOPE_CLASS_ID) {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!("{slot} offset 0x{envelope_offset:x}: 回引键 {key} 的登记类不受支持"),
                ));
            }
            BookmarkEnvelopeEntry10_1::BackReference {
                class_id: registered.unwrap_or(class_id),
                key,
            }
        }
        ObjectEntry10_1::NewObject { class_id, key } if class_id == ENVELOPE_CLASS_ID => {
            // Envelope 全部版本分支已闭合：整体消费对象体（含嵌套空间参考）。
            let body = read_envelope_10_1(reader, max_bytes, table)?;
            BookmarkEnvelopeEntry10_1::Envelope { key, body }
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "{slot} offset 0x{envelope_offset:x}: 类标识 {}（键 \
                     {key}）不是 Envelope；本读取器仅支持 Envelope 新对象嵌套，且对象体\
                     无外部长度字段，无法跳过未知类继续读取",
                    class_id_hex(&class_id)
                ),
            ));
        }
    })
}

pub(super) fn read_bookmark_unknown_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    use crate::storage::object_stream::{ObjectHeader, read_header_10_1};
    Ok(match read_header_10_1(&mut reader.clone())? {
        ObjectHeader::Object { class_id, key } if table.contains(key) => {
            read_object_entry_10_1(reader, table)?;
            BookmarkNameEntry10_1::BackReference {
                class_id: table.registered_class(key).unwrap_or(class_id),
                key,
            }
        }
        ObjectHeader::Object {
            class_id: PROPERTY_SET_CLASS_ID,
            ..
        } => {
            read_object_entry_10_1(reader, table)?;
            BookmarkNameEntry10_1::LocatorWorkspaceProperties(Box::new(
                read_property_set_object_stream_10_1(reader, max_bytes, table)?,
            ))
        }
        ObjectHeader::Object {
            class_id: UID_CLASS_ID,
            key,
        } => {
            read_object_entry_10_1(reader, table)?;
            BookmarkNameEntry10_1::LocatorWorkspaceUid(read_uid_body_10_1(reader, key)?)
        }
        ObjectHeader::Object {
            class_id: GP_ENVIRONMENT_CLASS_ID,
            ..
        } => {
            read_object_entry_10_1(reader, table)?;
            BookmarkNameEntry10_1::GpEnvironment(Box::new(read_gp_environment_body_10_1(
                reader, max_bytes, table, name_depth,
            )?))
        }
        ObjectHeader::Object {
            class_id: MD_PROCESS_CLASS_ID,
            ..
        } => {
            read_object_entry_10_1(reader, table)?;
            BookmarkNameEntry10_1::MdProcess(Box::new(read_md_process_body_10_1(
                reader, max_bytes, table, name_depth,
            )?))
        }
        _ => read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth)?,
    })
}

pub(crate) fn read_bookmark_name_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    let name_offset = reader.position();
    Ok(match read_object_entry_10_1(reader, table)? {
        ObjectEntry10_1::Null => BookmarkNameEntry10_1::Null,
        ObjectEntry10_1::BackReference { key, .. } => {
            // ObjectStream 在原实例上查询接口，回引头里的 CLSID 不参与查询。
            let class_id = table.registered_class(key).ok_or_else(|| {
                io::Error::new(
                    ErrorKind::Unsupported,
                    format!("IName 槽 offset 0x{name_offset:x}: 回引键 {key} 缺少登记类"),
                )
            })?;
            if matches!(
                class_id,
                PROPERTY_SET_CLASS_ID
                    | UID_CLASS_ID
                    | GP_MULTI_VALUE_CLASS_ID
                    | GP_STRING_CLASS_ID
                    | GP_BOOLEAN_CLASS_ID
                    | GP_LONG_CLASS_ID
                    | GP_DOUBLE_CLASS_ID
                    | GP_DATE_CLASS_ID
                    | GP_LINEAR_UNIT_CLASS_ID
                    | GP_AREAL_UNIT_CLASS_ID
                    | GP_VARIANT_CLASS_ID
                    | GP_ENCRYPTED_STRING_CLASS_ID
                    | GP_RANDOM_NUMBER_GENERATOR_CLASS_ID
                    | GP_VALUE_TABLE_CLASS_ID
                    | GP_SA_TOPO_FEATURES_CLASS_ID
                    | MD_VARIABLE_CLASS_ID
                    | MD_PROCESS_CLASS_ID
                    | MD_PARAMETER_CLASS_ID
            ) {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!("IName 槽 offset 0x{name_offset:x}: 键 {key} 的对象不实现 IName"),
                ));
            }
            BookmarkNameEntry10_1::BackReference { class_id, key }
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (FEATURE_CLASS_NAME_CLASS_ID
                | FGDB_FEATURE_CLASS_NAME_CLASS_ID
                | COVERAGE_FEATURE_CLASS_NAME_CLASS_ID
                | RASTER_CATALOG_NAME_CLASS_ID),
            key,
        } => {
            let body = match class_id {
                FGDB_FEATURE_CLASS_NAME_CLASS_ID => {
                    read_fgdb_feature_class_name_body_10_1(reader, max_bytes, table, key)?
                }
                COVERAGE_FEATURE_CLASS_NAME_CLASS_ID => {
                    read_coverage_feature_class_name_body_10_1(reader, max_bytes, table, key)?
                }
                _ => read_feature_class_name_body_10_1(reader, max_bytes, table, key)?,
            };
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: FeatureClassName 未读完（{stop:?}）"
                    ),
                ));
            }
            if class_id == RASTER_CATALOG_NAME_CLASS_ID {
                BookmarkNameEntry10_1::RasterCatalogName(Box::new(body))
            } else {
                BookmarkNameEntry10_1::FeatureClassName(Box::new(body))
            }
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (TABLE_NAME_CLASS_ID | FGDB_TABLE_NAME_CLASS_ID | OBJECT_CLASS_NAME_CLASS_ID),
            key,
        } => {
            let (body, stopped) = if class_id == FGDB_TABLE_NAME_CLASS_ID {
                read_fgdb_table_name_body_10_1(reader, table, max_bytes)?
            } else {
                read_table_name_body_10_1(reader, table, max_bytes)?
            };
            if stopped {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: {} 未读完",
                        match class_id {
                            OBJECT_CLASS_NAME_CLASS_ID => "ObjectClassName",
                            FGDB_TABLE_NAME_CLASS_ID => "FgdbTableName",
                            _ => "TableName",
                        }
                    ),
                ));
            }
            if matches!(class_id, TABLE_NAME_CLASS_ID | OBJECT_CLASS_NAME_CLASS_ID)
                && matches!(body.workspace, WorkspaceNameEntry10_1::Null)
            {
                table.mark_table_name_with_null_workspace(key);
            }
            match class_id {
                OBJECT_CLASS_NAME_CLASS_ID => {
                    BookmarkNameEntry10_1::ObjectClassName(Box::new(body))
                }
                FGDB_TABLE_NAME_CLASS_ID => BookmarkNameEntry10_1::FgdbTableName(Box::new(body)),
                _ => BookmarkNameEntry10_1::TableName(Box::new(body)),
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: QUERY_TABLE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_query_table_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: QueryTableName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::QueryTableName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: REFERENCED_TABLE_NAME_CLASS_ID,
            key,
        } => {
            let mut stop = None;
            let body =
                read_referenced_table_name_body_10_1(reader, max_bytes, table, key, &mut stop)?;
            if let Some(stop) = stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: ReferencedTableName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::ReferencedTableName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: CAD_DRAWING_NAME_CLASS_ID,
            key,
        } => {
            let body = read_cad_drawing_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: CadDrawingName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::CadDrawingName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: TOPOLOGY_NAME_CLASS_ID,
            key,
        } => {
            let body = read_topology_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: TopologyName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::TopologyName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: WORKSPACE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_workspace_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: WorkspaceName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::WorkspaceName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (FEATURE_DATASET_NAME_CLASS_ID | COVERAGE_NAME_CLASS_ID),
            key,
        } => {
            let body = if class_id == COVERAGE_NAME_CLASS_ID {
                read_coverage_name_body_10_1(reader, max_bytes, table, key)?
            } else {
                read_feature_dataset_name_body_10_1(reader, max_bytes, table, key)?
            };
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: FeatureDatasetName 未读完（{stop:?}）"
                    ),
                ));
            }
            if class_id == COVERAGE_NAME_CLASS_ID {
                BookmarkNameEntry10_1::CoverageName(Box::new(body))
            } else {
                BookmarkNameEntry10_1::FeatureDatasetName(Box::new(body))
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: GEOMETRIC_NETWORK_NAME_CLASS_ID,
            key,
        } => {
            let body = read_geometric_network_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: GeometricNetworkName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::GeometricNetworkName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: DB_TABLE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_db_table_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: DBTableName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::DbTableName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: NETCDF_TABLE_NAME_CLASS_ID,
            ..
        } => {
            let body = read_netcdf_table_name_body_10_1(reader, max_bytes, table)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: NetCDFTableName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::NetCdfTableName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: NETCDF_FEATURE_CLASS_NAME_CLASS_ID,
            key,
        } => {
            let body = read_netcdf_feature_class_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: NetCDFFeatureClassName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::NetCdfFeatureClassName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: XY_EVENT_SOURCE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_xy_event_source_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: XYEventSourceName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::XyEventSourceName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID,
            ..
        } => {
            let mut stop = None;
            let body =
                read_route_measure_locator_name_body_10_1(reader, max_bytes, table, &mut stop)?;
            if let Some(stop) = stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: RouteMeasureLocatorName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::RouteMeasureLocatorName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: ROUTE_EVENT_SOURCE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_route_event_source_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: RouteEventSourceName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::RouteEventSourceName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: FEATURE_QUERY_NAME_CLASS_ID,
            key,
        } => {
            let body = read_feature_query_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.table.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: FeatureQueryName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::FeatureQueryName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: TABLE_QUERY_NAME_CLASS_ID,
            key,
        } => {
            let body = read_table_query_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: TableQueryName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::TableQueryName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: REL_QUERY_TABLE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_rel_query_table_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: RelQueryTableName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::RelQueryTableName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: RELATIONSHIP_CLASS_NAME_CLASS_ID,
            key,
        } => {
            let body = read_relationship_class_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: RelationshipClassName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::RelationshipClassName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID,
            key,
        } => {
            let body =
                read_memory_relationship_class_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: MemoryRelationshipClassName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::MemoryRelationshipClassName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: TERRAIN_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::TerrainName(Box::new(read_terrain_name_body_10_1(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id: GP_DRAG_DROP_OBJECT_NAME_CLASS_ID,
            ..
        } => {
            let (version, source) =
                read_gp_drag_drop_object_name_body_10_1(reader, max_bytes, table, name_depth)?;
            BookmarkNameEntry10_1::GpDragDropObjectName { version, source }
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_SERVER_TOOL_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::GpServerToolName(read_gp_server_tool_name_body_10_1(
            reader, max_bytes, table, name_depth,
        )?),
        ObjectEntry10_1::NewObject {
            class_id: GP_SERVER_TOOLBOX_NAME_CLASS_ID,
            ..
        } => read_gp_server_toolbox_name_body_10_1(reader, max_bytes)?,
        ObjectEntry10_1::NewObject {
            class_id: GP_PYTHON_TOOLBOX_NAME_CLASS_ID,
            ..
        } => read_gp_python_toolbox_name_body_10_1(reader, max_bytes, table)?,
        ObjectEntry10_1::NewObject {
            class_id: GP_TOOLBOX_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::GpToolboxName(Box::new(read_gp_toolbox_name_body_10_1(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id: GP_TOOL_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::GpToolName(read_gp_tool_name_body_10_1(
            reader, max_bytes, table, name_depth,
        )?),
        ObjectEntry10_1::NewObject {
            class_id: GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID,
            ..
        } => {
            let (version, name) = read_gp_in_memory_toolbox_name_body_10_1(reader, max_bytes)?;
            BookmarkNameEntry10_1::GpInMemoryToolboxName { version, name }
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID,
            ..
        } => read_gp_sa_geo_data_type_name_body_10_1(reader, max_bytes, table, name_depth)?,
        ObjectEntry10_1::NewObject {
            class_id: GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID,
            ..
        } => read_gp_graph_data_table_type_name_body_10_1(reader, max_bytes, table)?,
        ObjectEntry10_1::NewObject {
            class_id: GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID,
            ..
        } => read_gp_composite_data_type_name_body_10_1(reader, max_bytes, table, name_depth)?,
        ObjectEntry10_1::NewObject {
            class_id: GP_VALUE_TABLE_TYPE_NAME_CLASS_ID,
            ..
        } => read_gp_value_table_type_name_body_10_1(reader, max_bytes, table, name_depth)?,
        ObjectEntry10_1::NewObject {
            class_id: GP_MULTI_VALUE_TYPE_NAME_CLASS_ID,
            ..
        } => read_gp_multi_value_type_name_body_10_1(reader, max_bytes, table, name_depth)?,
        ObjectEntry10_1::NewObject {
            class_id: GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(Box::new(
            read_gp_sa_topo_features_type_name_body_10_1(reader, max_bytes, table, name_depth)?,
        )),
        ObjectEntry10_1::NewObject {
            class_id: GP_FUNCTION_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::GpFunctionName(Box::new(read_gp_function_name_body_10_1(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id: GP_DATA_TYPE_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::GpDataTypeName(Box::new(read_gp_data_type_name_body_10_1(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id: LOCATOR_NAME_CLASS_ID,
            ..
        } => read_locator_name_body_10_1(reader, max_bytes, table, name_depth)?,
        ObjectEntry10_1::NewObject {
            class_id: LOCATOR_WORKSPACE_NAME_CLASS_ID,
            ..
        } => read_locator_workspace_name_body_10_1(reader, max_bytes, table, name_depth)?,
        ObjectEntry10_1::NewObject {
            class_id: SHORTCUT_NAME_CLASS_ID,
            ..
        } => read_shortcut_name_body_10_1(reader, max_bytes, table, name_depth)?,
        ObjectEntry10_1::NewObject {
            class_id: FILE_NAME_CLASS_ID,
            ..
        } => read_file_name_body_10_1(reader, max_bytes)?,
        ObjectEntry10_1::NewObject {
            class_id: IMS_SERVICE_NAME_CLASS_ID,
            ..
        } => read_ims_service_name_body_10_1(reader, max_bytes, table)?,
        ObjectEntry10_1::NewObject {
            class_id: IMS_METADATA_SERVICE_NAME_CLASS_ID,
            ..
        } => read_ims_metadata_service_name_body_10_1(reader, max_bytes, table)?,
        ObjectEntry10_1::NewObject {
            class_id: AGS_SERVER_OBJECT_NAME,
            ..
        } => BookmarkNameEntry10_1::AgsServerObjectName(Box::new(
            read_ags_server_object_name_body(reader, max_bytes, table)?,
        )),
        ObjectEntry10_1::NewObject {
            class_id: AGS_SERVER_CONNECTION_NAME,
            ..
        } => BookmarkNameEntry10_1::AgsServerConnectionName(Box::new(
            read_ags_server_connection_name_body(reader, max_bytes, table)?,
        )),
        ObjectEntry10_1::NewObject {
            class_id: CADASTRAL_FABRIC_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::CadastralFabricName(Box::new(
            read_cadastral_fabric_name_body_10_1(reader, max_bytes, table)?,
        )),
        ObjectEntry10_1::NewObject {
            class_id: LAS_DATASET_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::LasDatasetName(Box::new(read_las_dataset_name_body_10_1(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id: REPRESENTATION_CLASS_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::RepresentationClassName(Box::new(
            read_representation_class_name_body_10_1(reader, max_bytes, table)?,
        )),
        ObjectEntry10_1::NewObject {
            class_id: TIN_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::TinName(Box::new(read_tin_name_body_10_1(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id: NETWORK_DATASET_NAME_CLASS_ID,
            ..
        } => BookmarkNameEntry10_1::NetworkDatasetName(Box::new(read_network_dataset_name(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id: AMS_DATASET_NAME_CLASS_ID,
            key: _,
        } => BookmarkNameEntry10_1::AmsDatasetName(Box::new(read_ams_dataset_name_10_1(
            reader, max_bytes, table,
        )?)),
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (RASTER_BAND_NAME_CLASS_ID
                | RASTER_BAND_COLLECTION_NAME_CLASS_ID
                | RASTER_DATASET_NAME_CLASS_ID
                | RASTER_DATASET_NAME83_CLASS_ID
                | NETCDF_RASTER_DATASET_NAME_CLASS_ID
                | CACHE_RASTER_DATASET_NAME_CLASS_ID
                | MOSAIC_DATASET_NAME_CLASS_ID
                | RASTER_TYPE_NAME_CLASS_ID
                | FGDB_RASTER_DATASET_NAME_CLASS_ID
                | FUNCTION_RASTER_DATASET_NAME_CLASS_ID
                | IS_RASTER_DATASET_NAME_CLASS_ID
                | IMAGE_SERVER_NAME_CLASS_ID
                | ACCESS_RASTER_DATASET_NAME_CLASS_ID
                | SDE_RASTER_DATASET_NAME_CLASS_ID
                | INTERNET_TILED_LAYER_NAME_CLASS_ID
                | AIS_IMAGE_SERVICE_NAME_CLASS_ID
                | WCS_COVERAGE_NAME_CLASS_ID
                | WCS_CONNECTION_NAME_CLASS_ID
                | WMS_CONNECTION_NAME_CLASS_ID
                | WMTS_CONNECTION_NAME_CLASS_ID),
            key,
        } => {
            let body =
                read_supported_raster_name_body_10_1(reader, max_bytes, table, class_id, key)?;
            if class_id == RASTER_BAND_NAME_CLASS_ID {
                BookmarkNameEntry10_1::RasterBandName(Box::new(body))
            } else {
                BookmarkNameEntry10_1::RasterDatasetName(Box::new(body))
            }
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID
                | SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID),
            key,
        } => {
            let (body, stopped) =
                read_schematic_class_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = stopped {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: {} 未读完（{stop:?}）",
                        if class_id == SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID {
                            "SchematicDiagramClassName"
                        } else {
                            "SchematicElementClassName"
                        }
                    ),
                ));
            }
            BookmarkNameEntry10_1::SchematicClassName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: SCHEMATIC_DIAGRAM_NAME_CLASS_ID,
            ..
        } => {
            let mut stop = None;
            let body = read_schematic_diagram_name_body_10_1(reader, max_bytes, table, &mut stop)?;
            if let Some(stop) = stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: SchematicDiagramName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::SchematicDiagramName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: SCHEMATIC_FOLDER_NAME_CLASS_ID,
            ..
        } => {
            let mut stop = None;
            let body = read_schematic_folder_name_body_10_1(reader, max_bytes, table, &mut stop)?;
            if let Some(stop) = stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: SchematicFolderName 未读完（{stop:?}）"
                    ),
                ));
            }
            BookmarkNameEntry10_1::SchematicFolderName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (SCHEMATIC_DATASET_NAME_CLASS_ID | SCHEMATIC_WORKSPACE_NAME_CLASS_ID),
            key,
        } => {
            let (body, stop) =
                read_schematic_dataset_name_body_10_1(reader, max_bytes, table, key)?;
            let is_workspace = class_id == SCHEMATIC_WORKSPACE_NAME_CLASS_ID;
            if let Some(stop) = stop {
                let class_name = if is_workspace {
                    "SchematicWorkspaceName"
                } else {
                    "SchematicDatasetName"
                };
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: {class_name} 未读完（{stop:?}）"
                    ),
                ));
            }
            if is_workspace {
                BookmarkNameEntry10_1::SchematicWorkspaceName(Box::new(body))
            } else {
                BookmarkNameEntry10_1::SchematicDatasetName(Box::new(body))
            }
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "FeatureBookmark 名称对象槽 offset 0x{name_offset:x}: 类标识 {}（键 {key}）为不支持的新对象",
                    class_id_hex(&class_id)
                ),
            ));
        }
    })
}
