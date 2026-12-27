//! ArcMap 10.1 IDatasetName 槽实现类体族（GeometricNetworkName /
//! RelationshipClassName / MemoryRelationshipClassName / QueryTableName /
//! RelQueryTableName / DBTableName）的严格读取子集。
//!
//! 证据来源：`docs/arcmap-10.1-dataset-name-slots.md`（2026-11-16 本轮研究记
//! 录）。二进制证据为 GdbCore.dll 10.1.0.3035（SHA-256 `ba5d8f5d…39ca1c4`，
//! 提取路径 `temp/agent-b-dsnames/`，与第六轮基线一致）的静态反编译；类身份
//! 经 esri.clsid.ecfg 声明、GetClassID 立即数写出、RTTI TD→COL→虚表链三方
//! 互证。全部为静态观察，未运行 ArcMap 10.1。
//!
//! ## 类身份与体布局（反编译一手证据；样本全文件 16 字节 CLSID 扫描全部
//! 0 命中，**无样本字节佐证**）
//!
//! | 类 | CLSID | GetClassID | Load | Save | 版本门 | 体字段序 |
//! | --- | --- | --- | --- | --- | --- | --- |
//! | GeometricNetworkName | `{F452B4D2-9A95-11D2-AACF-00C04FA37B82}` | `0x709b8560` | `0x709b8ca0` | `0x709b8d50` | 有符号 >1 拒绝（Save 恒写 1） | 版本 + String×3 + IDatasetName 槽（obj+0x1c，随后获取 WorkspaceName） |
//! | RelationshipClassName | `{311C2EE1-DA65-11D2-8A54-000000000000}` | `0x70a3ab30` | `0x70a3b330` | `0x70a3b4b0` | 有符号 >1 拒绝（Save 恒写 1） | 版本 + String×3 + int32×2（obj+0x20/0x24）+ short×2（obj+0x28/0x2a）+ int16 选择子：==0 → IWorkspaceName 槽（obj+0x30）；!=0 → IDatasetName 槽（obj+0x2c，随后获取 WorkspaceName） |
//! | MemoryRelationshipClassName | `{6DBA211B-EBDB-11D3-9F84-00C04F6BC886}` | `0x70a402a0` | `0x70a402e0` | `0x70a40440` | 有符号 >1 拒绝（Save 恒写 1） | 版本 + String×3 + int32×2（obj+0x10/0x14）+ short×2（obj+0x18/0x1a）+ LoadObject×2（请求 IID 均为 IName `{4BA33331-D55F-11D1-8882-0000F877762D}`，obj+0x1c/0x20）+ String×4 |
//! | QueryTableName | `{793873DE-C0BB-48F4-A6BF-F6F83FA3C1BC}` | `0x709329d0` | `0x70932a10` | `0x70932ae0` | **无符号** `(ver-1) ≤ 1`，仅 1/2 通过（0 与 ≥3 拒绝；Save 经 `AfStreamGetSaveVersion` 表 `0x70ab7b2c` = (ffff,ffff,ffff,ffff,1,2)） | 版本 + String×3 + IWorkspaceName 槽（obj+0x1c）+ 槽（请求 IID `{2E060684-E14C-44D3-858A-442AB6A0A863}`，obj+0x18；装载后调用 IsSpatialQuery） |
//! | RelQueryTableName | `{DAB3EE10-0F92-455D-8AA2-3D4ADE5B2F7D}` | `0x70a5a4f0` | `0x70a5a530` | `0x70a5a6f0` | 有符号 >3 拒绝（Save 表 `0x70a88fd8` = (2,3)，恒写 2/3） | 版本 + String×2 + 槽（`{4BA33331-…}`，obj+0x10）+ short（obj+0x14）+ 槽（`{FDFEBD93-ED75-11D0-9A95-080009EC734B}`，obj+0x18）+ 槽（`{F7AD47D1-D55E-11D1-8882-0000F877762D}`，obj+0x1c）+ String + short（obj+0x24）+ [版本 ≥2] short（obj+0x26，短体原生置内存 0）+ [版本 ≥3] short（obj+0x28） |
//! | DBTableName | `{4C9307B2-C125-4497-BA95-AAE875553B06}` | `0x708d7a00` | `0x708d7a40` | `0x708d7b20` | **无版本字段** | String×3 + IWorkspaceName 槽（obj+0x1c）+ String + int32（obj+0x14，原生 ≠7 时置内存标志）+ 槽（`{4434D680-F4DA-11D1-BCA6-0000F875BCCE}`，obj+0x20） |
//!
//! IDatasetName 槽（请求 IID `{89E75917-C287-11D1-AA77-00C04FA33A15}`）的
//! 新对象按类标识分派：FeatureDatasetName（第六轮，[`read_feature_dataset_name_body_10_1`]）
//! 与本模块其他已知类共用嵌套上限，登记先于体解析使循环呈回引；
//! 未确认类（TableName / UnknownDatasetName / 其他模块实现）
//! 为停止点。
//!
//! ## TableName、ObjectClassName 与未知名称
//!
//! TableName 和工厂别名 ObjectClassName 均经 FdbTableName 的持久化虚表，
//! 复用 GdbCoreLib 的 FdbDatasetName 版本、三条字符串和 IWorkspaceName 槽。
//! UnknownDatasetName 缺少已确认的对象体。
//! TableQueryName / FeatureQueryName 的 IPersistStream 读取见本模块；SystemCore
//! 优先查询 IPersistVariant，但两类静态 QI 路径均不支持该接口，详见
//! `docs/mxd-terra-integrate-query.md`。
//!
//! 调用约定与 [`crate::objects::dataset_name`] 一致：调用者先读对象头、比对
//! 类标识常量并取得键，从对象头之后传入 Reader；嵌套条目登记先于对象体解
//! 析，全部字段在 trial 游标与 trial 登记表上读取，失败不推进游标、不修改
//! 登记表；停止点是成功返回。字符串受 `max_bytes` 限额并原样转发给嵌套体。
//!
//! 已知偏离原生：负值版本位模式拒绝（较原生有符号比较更严，与仓库既有读取
//! 器口径一致）；QueryTableName 版本 0 原生被无符号门拒绝，读取器同拒。
//! RCN/FGN 装载 FeatureDatasetName 后获取 WorkspaceName，QueryTableName
//! 调用 IsSpatialQuery。读取器保留持久化字段的原值。五条请求 IID 已由
//! ArcMap 10.1 类型库定名为 IName、IQueryDescription、IQueryFilter、
//! ISelectionSet、ISpatialReference；只在中文注释标明对应请求槽，保留原公开
//! 字段名。接口名不表示流内类标识。
//! 已经由 FeatureClassName 的 IDatasetName 选择子接入 MXD 解析链；未闭合
//! 的嵌套新对象体仍是停止点。人工目视验收未做，不得声称已验证。

use crate::layers::cache_tile_reader::{
    AGS_SERVER_CONNECTION_NAME, AGS_SERVER_OBJECT_NAME, AgsServerConnectionName10_1,
    AgsServerObjectName10_1, read_ags_server_connection_name_body,
    read_ags_server_object_name_body,
};
use crate::layers::feature_layer::{
    COVERAGE_FEATURE_CLASS_NAME_CLASS_ID, FEATURE_CLASS_NAME_CLASS_ID,
    FGDB_FEATURE_CLASS_NAME_CLASS_ID, read_coverage_feature_class_name_body_10_1,
    read_fgdb_feature_class_name_body_10_1,
};
use crate::layers::fgdb_raster_dataset_name::FGDB_RASTER_DATASET_NAME_CLASS_ID;
use crate::layers::image_server_layer_tail::IMAGE_SERVER_NAME_CLASS_ID;
use crate::layers::na_layer::{
    NETWORK_DATASET_NAME_CLASS_ID, NetworkDatasetName10_1, read_network_dataset_name,
};
use crate::layers::raster_dataset_name::{
    ACCESS_RASTER_DATASET_NAME_CLASS_ID, AIS_IMAGE_SERVICE_NAME_CLASS_ID,
    CACHE_RASTER_DATASET_NAME_CLASS_ID, FUNCTION_RASTER_DATASET_NAME_CLASS_ID,
    INTERNET_TILED_LAYER_NAME_CLASS_ID, IS_RASTER_DATASET_NAME_CLASS_ID,
    MOSAIC_DATASET_NAME_CLASS_ID, NETCDF_RASTER_DATASET_NAME_CLASS_ID,
    RASTER_BAND_COLLECTION_NAME_CLASS_ID, RASTER_BAND_NAME_CLASS_ID, RASTER_CATALOG_NAME_CLASS_ID,
    RASTER_DATASET_NAME_CLASS_ID, RASTER_DATASET_NAME83_CLASS_ID, RASTER_TYPE_NAME_CLASS_ID,
    RasterDatasetNameEntryBody10_1, RasterDatasetWorkspaceSlot10_1, RasterLongArraySlot10_1,
    SDE_RASTER_DATASET_NAME_CLASS_ID, read_long_array_slot, read_supported_raster_name_body_10_1,
};
use crate::layers::scene_layer_properties::{
    TIN_NAME_CLASS_ID, TinName10_1, read_surface_workspace_name_10_1, read_tin_name_body_10_1,
};
use crate::layers::terrain_layer::{
    TERRAIN_NAME_CLASS_ID, TerrainName10_1, read_terrain_name_body_10_1,
};
use crate::layers::wcs_name::{
    WCS_CONNECTION_NAME_CLASS_ID, WCS_COVERAGE_NAME_CLASS_ID, WMS_CONNECTION_NAME_CLASS_ID,
    WMTS_CONNECTION_NAME_CLASS_ID,
};
use crate::maps::standalone_table::{
    FGDB_TABLE_NAME_CLASS_ID, OBJECT_CLASS_NAME_CLASS_ID, TABLE_NAME_CLASS_ID, TableNameBody10_1,
    read_fgdb_table_name_body_10_1, read_table_name_body_10_1,
};
use crate::objects::ams_dataset_name::{
    AMS_DATASET_NAME_CLASS_ID, AmsDatasetName10_1, read_ams_dataset_name_10_1,
};
use crate::objects::dataset_name::{
    COVERAGE_NAME_CLASS_ID, FEATURE_DATASET_NAME_CLASS_ID, FeatureDatasetNameBody10_1,
    FeatureDatasetNameStop10_1, TOPOLOGY_NAME_CLASS_ID, TopologyNameBody10_1,
    WorkspaceNameSlot10_1, read_coverage_name_body_10_1, read_feature_dataset_name_body_10_1,
    read_topology_name_body_10_1,
};
use crate::objects::envelope::{
    SpatialReferenceEntry10_1, read_spatial_reference_body_10_1, read_spatial_reference_entry_10_1,
};
use crate::objects::gp::{
    BookmarkNameEntry10_1, FILE_NAME_CLASS_ID, GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID,
    GP_DATA_TYPE_NAME_CLASS_ID, GP_DRAG_DROP_OBJECT_NAME_CLASS_ID, GP_FUNCTION_NAME_CLASS_ID,
    GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID, GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID,
    GP_MULTI_VALUE_TYPE_NAME_CLASS_ID, GP_PYTHON_TOOLBOX_NAME_CLASS_ID,
    GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID, GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
    GP_SERVER_TOOL_NAME_CLASS_ID, GP_SERVER_TOOLBOX_NAME_CLASS_ID, GP_TOOL_NAME_CLASS_ID,
    GP_TOOLBOX_NAME_CLASS_ID, GP_VALUE_TABLE_TYPE_NAME_CLASS_ID, GpDataTypeName10_1,
    GpFunctionName10_1, GpSaTopoFeaturesTypeName10_1, GpServerToolName10_1, GpToolName10_1,
    GpToolboxName10_1, IMS_METADATA_SERVICE_NAME_CLASS_ID, IMS_SERVICE_NAME_CLASS_ID,
    ImsMetadataServiceName10_1, ImsServiceName10_1, LAS_DATASET_NAME_CLASS_ID,
    LOCATOR_NAME_CLASS_ID, LOCATOR_WORKSPACE_NAME_CLASS_ID, LasDatasetName10_1,
    REPRESENTATION_CLASS_NAME_CLASS_ID, RepresentationClassName10_1,
    SCHEMATIC_WORKSPACE_NAME_CLASS_ID, SHORTCUT_NAME_CLASS_ID, read_file_name_body_10_1,
    read_gp_composite_data_type_name_body_10_1, read_gp_data_type_name_body_10_1,
    read_gp_drag_drop_object_name_body_10_1, read_gp_function_name_body_10_1,
    read_gp_graph_data_table_type_name_body_10_1, read_gp_in_memory_toolbox_name_body_10_1,
    read_gp_multi_value_type_name_body_10_1, read_gp_python_toolbox_name_body_10_1,
    read_gp_sa_geo_data_type_name_body_10_1, read_gp_sa_topo_features_type_name_body_10_1,
    read_gp_server_tool_name_body_10_1, read_gp_server_toolbox_name_body_10_1,
    read_gp_tool_name_body_10_1, read_gp_toolbox_name_body_10_1,
    read_gp_value_table_type_name_body_10_1, read_ims_metadata_service_name_body_10_1,
    read_ims_service_name_body_10_1, read_las_dataset_name_body_10_1, read_locator_name_body_10_1,
    read_locator_workspace_name_body_10_1, read_representation_class_name_body_10_1,
    read_shortcut_name_body_10_1,
};
use crate::objects::query_filter::{
    QueryFilterBody10_1, QueryFilterObject10_1, read_query_filter_slot_10_1,
};
use crate::objects::route_event_name::{
    ROUTE_EVENT_SOURCE_NAME_CLASS_ID, ROUTE_MEASURE_LOCATOR_NAME_CLASS_ID,
    RouteEventSourceNameBody10_1, RouteMeasureLocatorName10_1,
    read_route_event_source_name_body_10_1, read_route_measure_locator_name_body_10_1,
};
use crate::objects::string_array::{StringArraySlot10_1, read_string_array_slot_10_1};
use crate::objects::workspace_name::{
    WORKSPACE_NAME_CLASS_ID, WorkspaceNameEntry10_1, WorkspaceNamePrefix10_1,
    WorkspaceNameStop10_1, read_workspace_name_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};
/// IDatasetName 槽（请求 IID `{89E75917-…}`）新对象的分派读取结果。
#[derive(Debug, Clone, PartialEq)]
pub enum DatasetNameMoreBody10_1 {
    AgsServerObject(Box<AgsServerObjectName10_1>),
    AgsServerConnection(Box<AgsServerConnectionName10_1>),
    File(Box<BookmarkNameEntry10_1>),
    Shortcut(Box<BookmarkNameEntry10_1>),
    Locator(Box<BookmarkNameEntry10_1>),
    GpFunctionName(Box<GpFunctionName10_1>),
    GpDataTypeName(Box<GpDataTypeName10_1>),
    GpSaTopoFeaturesTypeName(Box<GpSaTopoFeaturesTypeName10_1>),
    GpMultiValueTypeName(Box<BookmarkNameEntry10_1>),
    GpValueTableTypeName(Box<BookmarkNameEntry10_1>),
    GpCompositeDataTypeName(Box<BookmarkNameEntry10_1>),
    GpSaGeoDataTypeName(Box<BookmarkNameEntry10_1>),
    GpGraphDataTableTypeName(Box<BookmarkNameEntry10_1>),
    GpToolboxName(Box<GpToolboxName10_1>),
    GpPythonToolboxName(Box<BookmarkNameEntry10_1>),
    GpServerToolboxName(Box<BookmarkNameEntry10_1>),
    GpServerToolName(Box<GpServerToolName10_1>),
    GpToolName(Box<GpToolName10_1>),
    GpDragDropObjectName {
        version: i16,
        source: Box<BookmarkNameEntry10_1>,
    },
    GpInMemoryToolboxName {
        version: i16,
        name: String,
    },
    LocatorWorkspace(Box<BookmarkNameEntry10_1>),
    RepresentationClass(Box<RepresentationClassName10_1>),
    LasDataset(Box<LasDatasetName10_1>),
    Tin(Box<TinName10_1>),
    Terrain(Box<TerrainName10_1>),
    NetworkDataset(Box<NetworkDatasetName10_1>),
    Workspace(Box<WorkspaceNamePrefix10_1>),
    /// FeatureClassName 自身在 IDatasetName 槽中递归嵌套的对象体。
    FeatureClassName(Box<crate::layers::feature_layer::FeatureClassNamePrefix10_1>),
    /// TableName 在 IName 槽中的对象体。
    Table(Box<TableNameBody10_1>),
    /// 可经 IName 打开的栅格属性表及栅格目录。
    RasterTable(Box<RasterDatasetNameEntryBody10_1>),
    RasterDataset(Box<RasterDatasetNameEntryBody10_1>),
    SchematicClass(Box<SchematicClassNameBody10_1>),
    SchematicDataset(Box<SchematicDatasetNameBody10_1>),
    SchematicDiagram(Box<SchematicDiagramNameBody10_1>),
    SchematicFolder(Box<SchematicFolderNameBody10_1>),
    /// NetCDFTableName 在 IName 槽中的对象体。
    NetCdfTable(Box<NetCdfTableNameBody10_1>),
    /// MosaicDB 的 ReferencedTableName 包装体。
    ReferencedTable(Box<ReferencedTableNameBody10_1>),
    /// NetCDFFeatureClassName 的独立持久化体。
    NetCdfFeatureClass(Box<NetCdfFeatureClassNameBody10_1>),
    XyEventSource(Box<XyEventSourceNameBody10_1>),
    RouteEventSource(Box<RouteEventSourceNameBody10_1>),
    RouteMeasureLocator(Box<RouteMeasureLocatorName10_1>),
    ImsServiceName(Box<ImsServiceName10_1>),
    ImsMetadataServiceName(Box<ImsMetadataServiceName10_1>),
    AmsDatasetName(Box<AmsDatasetName10_1>),
    /// FeatureDatasetName（第六轮读取器）。
    FeatureDataset(Box<FeatureDatasetNameBody10_1>),
    Topology(Box<TopologyNameBody10_1>),
    CadDrawing(Box<CadDrawingNameBody10_1>),
    CadastralFabric(Box<CadastralFabricName10_1>),
    /// GeometricNetworkName（本模块）。
    GeometricNetwork(Box<GeometricNetworkNameBody10_1>),
    /// RelationshipClassName（本模块）。
    RelationshipClass(Box<RelationshipClassNameBody10_1>),
    /// MemoryRelationshipClassName（本模块）。
    MemoryRelationshipClass(Box<MemoryRelationshipClassNameBody10_1>),
    /// QueryTableName（本模块）。
    QueryTable(Box<QueryTableNameBody10_1>),
    /// TableQueryName（与 QueryTableName 为不同类）。
    TableQuery(Box<TableQueryNameBody10_1>),
    /// FeatureQueryName。
    FeatureQuery(Box<FeatureQueryNameBody10_1>),
    /// RelQueryTableName（本模块）。
    RelQueryTable(Box<RelQueryTableNameBody10_1>),
    /// DBTableName（本模块）。
    DbTable(Box<DbTableNameBody10_1>),
}

/// IDatasetName 槽位的分类结果（本模块口径，含六类分派）。
#[derive(Debug, Clone, PartialEq)]
pub enum DatasetNameMoreSlot10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新对象且类标识命中支持的类：已读取其体；体内停止时经
    /// [`stop`](DatasetNameMoreSlot10_1::Body) 之外的第二通道（读取器
    /// `stop` 字段）透传。
    Body(DatasetNameMoreBody10_1),
    /// 新对象但类标识无已闭合体（TableName / UnknownDatasetName /
    /// 其他模块实现）：停止点，游标回退到该对象头起点、
    /// 该键不登记。
    Unsupported { class_id: [u8; 16], key: u32 },
}

/// 六类体读取的统一停止原因（体内在首个不可闭合处停止，非错误）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DatasetNameMoreStop10_1 {
    /// 嵌套 FeatureClassName 自身的已确认停止点。
    FeatureClassNameStopped {
        class_id: [u8; 16],
        key: u32,
        reason: String,
    },
    /// 槽位新对象无已闭合读取器（IDatasetName 槽的未知类、或请求 IID 语义
    /// 未知的槽出现新对象）：游标已回退到该槽位对象头起点。
    SlotUnsupported { class_id: [u8; 16], key: u32 },
    /// WorkspaceName 体内 IPropertySet 槽新对象（经 IWorkspaceName 槽透传，
    /// 第六轮既有停止点）。
    WorkspacePropertySet { class_id: [u8; 16], key: u32 },
    /// 嵌套对象体自身的停止点（`class_id`/`key` 为该嵌套对象，`inner` 为其
    /// 体内停止原因；游标停在该嵌套读取器的停止点）。
    Nested {
        class_id: [u8; 16],
        key: u32,
        inner: Box<DatasetNameMoreStop10_1>,
    },
}

/// FCN 自身递归读取的安全上限（并非 ArcMap 格式限制）。
pub const MAX_FEATURE_CLASS_NAME_NESTING_DEPTH: usize = 16;

/// 尚未分派新对象体的槽位分类结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnknownSlot10_1 {
    /// 16 字节全零类标识：空引用。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新对象：体未知且无外部长度，停止点，游标回退到该对象头起点。
    Unsupported { class_id: [u8; 16], key: u32 },
}
/// 读取并分类一个 IWorkspaceName 槽（请求 IID `{FADD975C-…}`）：新对象为
/// WorkspaceName 类时读取其闭合体（第六轮），体内 PropertySet 新对象透传为
/// [`DatasetNameMoreStop10_1::WorkspacePropertySet`]；其余类停止并回退。
fn read_workspace_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<WorkspaceNameSlot10_1> {
    let at_slot = reader.clone();
    let mut staged_table = table.clone();
    match read_object_entry_10_1(reader, &mut staged_table)? {
        ObjectEntry10_1::Null => Ok(WorkspaceNameSlot10_1::Null),
        ObjectEntry10_1::BackReference { class_id, key } => match table.registered_class(key) {
            Some(class_id) if class_id != WORKSPACE_NAME_CLASS_ID => {
                *reader = at_slot;
                *stop_out = Some(DatasetNameMoreStop10_1::SlotUnsupported { class_id, key });
                Ok(WorkspaceNameSlot10_1::Unsupported { class_id, key })
            }
            registered => Ok(WorkspaceNameSlot10_1::BackReference {
                class_id: registered.unwrap_or(class_id),
                key,
            }),
        },
        ObjectEntry10_1::NewObject { class_id, key } if class_id == WORKSPACE_NAME_CLASS_ID => {
            let body = read_workspace_name_body_10_1(reader, max_bytes, &mut staged_table, key)?;
            if let Some(WorkspaceNameStop10_1::PropertySetNewObject { class_id, key }) = body.stop {
                *stop_out = Some(DatasetNameMoreStop10_1::WorkspacePropertySet { class_id, key });
            }
            *table = staged_table;
            Ok(WorkspaceNameSlot10_1::WorkspaceName(Box::new(body)))
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            *reader = at_slot;
            *stop_out = Some(DatasetNameMoreStop10_1::SlotUnsupported { class_id, key });
            Ok(WorkspaceNameSlot10_1::Unsupported { class_id, key })
        }
    }
}
/// 读取并分类一个具体对象体未知的槽：空引用/回引原样返回；新对象一律
/// 停止并回退到槽位起点。
fn read_unknown_slot_10_1(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
    stop_out: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<UnknownSlot10_1> {
    let at_slot = reader.clone();
    let saved_table = table.clone();
    let mut staged_table = table.clone();
    match read_object_entry_10_1(reader, &mut staged_table)? {
        ObjectEntry10_1::Null => Ok(UnknownSlot10_1::Null),
        ObjectEntry10_1::BackReference { class_id, key } => {
            *table = staged_table;
            Ok(UnknownSlot10_1::BackReference { class_id, key })
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            *table = saved_table;
            *reader = at_slot;
            *stop_out = Some(DatasetNameMoreStop10_1::SlotUnsupported { class_id, key });
            Ok(UnknownSlot10_1::Unsupported { class_id, key })
        }
    }
}

/// 版本门（有符号比较）：`(version as i16) > max || 负值` 拒绝。
pub(super) fn check_signed_version(
    version: u16,
    max: i16,
    context: &str,
    offset: usize,
) -> io::Result<()> {
    if (version as i16) > max || (version as i16) < 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "{context} 对象体 offset 0x{offset:x}: 架构版本 {version} 超出 Load 接受范围（>{max} 拒绝；负值位模式一并拒绝）"
            ),
        ));
    }
    Ok(())
}

mod bookmark;
mod dispatch;
mod geodatabase;
mod query_name;
mod specialized;

pub use bookmark::*;
use dispatch::read_relationship_endpoint_slot_10_1;
pub use dispatch::*;
pub use geodatabase::*;
pub use query_name::*;
pub use specialized::*;

#[cfg(test)]
mod tests;
