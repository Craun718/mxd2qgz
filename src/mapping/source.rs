//! 由要素类名称和工作空间提取数据源。

use crate::layers::feature_layer::{
    DataSource10_1, DatasetNameEntry10_1, FeatureClassNameNested10_1, FeatureClassNamePrefix10_1,
    WorkspaceNameEntry10_1,
};
use crate::model::DataSource;
use crate::objects::dataset_name::WorkspaceNameSlot10_1;
use crate::objects::dataset_name_more::{DatasetNameMoreBody10_1, DatasetNameMoreSlot10_1};

/// 由 FeatureLayer 前缀构造数据源模型项与诊断（FCN 名称 → connection，
/// WorkspaceName 路径 → path；均为已确认字段，语义见 feature_layer 模块）。
pub(crate) fn feature_layer_source(
    prefix: &crate::layers::feature_layer::FeatureLayerPrefix10_1,
    entry_index: usize,
    diagnostics: &mut Vec<String>,
) -> Option<DataSource> {
    match &prefix.data_source {
        DataSource10_1::FeatureClassName(fcn) => {
            if let Some(coverage) = fcn.coverage_wrapper {
                diagnostics.push(format!(
                    "条目 {}：数据源 CoverageFeatureClassName（键 {}，版本 {}）",
                    entry_index + 1,
                    fcn.key,
                    coverage.version
                ));
                return None;
            }
            let (path, workspace_factory, workspace_note) = match &fcn.nested {
                FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::NewObject(
                    ws,
                )) => {
                    let note = format!(
                        "工作空间（键 {}）：路径 {:?}，类型描述 {:?}{}{}",
                        ws.key,
                        ws.path,
                        ws.type_description,
                        match ws.factory_class_id {
                            Some(class_id) => format!(
                                "，工厂 CLSID {}（原样保留）",
                                crate::layers::layer_list::class_id_hex(&class_id)
                            ),
                            None => String::new(),
                        },
                        if ws.stop.is_some() {
                            "；IPropertySet 槽新对象处停止，标志及之后字段未读取"
                        } else {
                            ""
                        }
                    );
                    (Some(ws.path.clone()), ws.factory_class_id, Some(note))
                }
                FeatureClassNameNested10_1::WorkspaceName(
                    WorkspaceNameEntry10_1::BackReference { key, .. },
                ) => {
                    let path = fcn.workspace_back_reference_path.clone();
                    let factory = fcn.workspace_back_reference_factory;
                    let state = if path.is_some() {
                        "已解析路径"
                    } else {
                        "缺少已确认的路径"
                    };
                    (
                        path,
                        factory,
                        Some(format!("工作空间回引键 {key}，{state}")),
                    )
                }
                FeatureClassNameNested10_1::WorkspaceName(_) => {
                    (None, None, Some("工作空间槽为空或未支持".to_string()))
                }
                FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(body)) => {
                    if let DatasetNameMoreBody10_1::FeatureDataset(dataset) = body.as_ref() {
                        let detail = match &dataset.workspace {
                            WorkspaceNameSlot10_1::WorkspaceName(ws) => match &ws.stop {
                                Some(stop) => {
                                    format!("工作空间键 {}，路径已读，后续停止：{stop:?}", ws.key)
                                }
                                None => format!("工作空间键 {}，路径已读", ws.key),
                            },
                            WorkspaceNameSlot10_1::Null => "工作空间槽为空".to_string(),
                            WorkspaceNameSlot10_1::BackReference { key, .. } => {
                                format!("工作空间槽回引键 {key}")
                            }
                            WorkspaceNameSlot10_1::Unsupported { class_id, key } => format!(
                                "工作空间槽类 {}（键 {key}）未解析",
                                crate::layers::layer_list::class_id_hex(class_id),
                            ),
                        };
                        (
                            dataset.workspace_path().map(str::to_owned),
                            dataset.workspace.factory_class_id(),
                            Some(format!(
                                "FeatureDatasetName（键 {}）：{detail}",
                                dataset.key
                            )),
                        )
                    } else {
                        // 其余已闭合的 IDatasetName 实现类（表名、查询表、
                        // 示意图数据集等）同样带 IWorkspaceName 槽，按同一
                        // 规则取工作空间；没有该槽的类保持 `None`。
                        let (path, workspace_factory, detail) =
                            body_workspace(body.as_ref(), "IDatasetName 槽");
                        (path, workspace_factory, Some(detail))
                    }
                }
                FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::BackReference {
                    key,
                    ..
                }) => {
                    let path = fcn.workspace_back_reference_path.clone();
                    let factory = fcn.workspace_back_reference_factory;
                    let state = if path.is_some() {
                        "已解析路径"
                    } else {
                        "缺少已确认的路径"
                    };
                    (
                        path,
                        factory,
                        Some(format!("数据集名称回引键 {key}，{state}")),
                    )
                }
                FeatureClassNameNested10_1::DatasetName(_) => (
                    None,
                    None,
                    Some("选择子 !=0 的 IDatasetName 分支：槽位保留未知".to_string()),
                ),
            };
            if let Some(note) = workspace_note {
                diagnostics.push(format!("条目 {}：{note}", entry_index + 1));
            }
            diagnostics.push(format!(
                "条目 {}：数据源 FeatureClassName（键 {}，版本 {}）：类型描述 {:?}，数据集名 \
                 {:?}，int32 对 ({}, {})；connection=要素类名，path=工作空间路径（均不解释\
                 语义）",
                entry_index + 1,
                fcn.key,
                fcn.version,
                fcn.type_description,
                fcn.dataset_name,
                fcn.int32_a,
                fcn.int32_b
            ));
            Some(DataSource {
                provider: None,
                path,
                connection: Some(fcn.name.clone()),
                workspace_factory,
                unknown_fields: Vec::new(),
            })
        }
        DataSource10_1::NetCdfFeatureClassName(body) => {
            // NetCDFDB.dll Load `0x7ae1fd40`：四条 String 依次写入 +8/+0xc/
            // +0x14/+0x10，随后两个 LONG 与 IWorkspaceName 槽（证据见
            // docs/mxd-terra-round9-old.md「NetCDFFeatureClassName」）。四条
            // String 的业务语义未由访问器对位，这里只取 IWorkspaceName 槽
            // 已确认的路径与工厂 CLSID，名称串不进模型。
            let (path, workspace_factory, workspace_note) = workspace_slot(&body.workspace);
            diagnostics.push(format!(
                "条目 {}：数据源 NetCDFFeatureClassName（键 {}，版本 {}）：{workspace_note}；四条\
                 String 原文 {:?} 与两个 LONG {:?} 仅保留在解析结果，未投影",
                entry_index + 1,
                body.key,
                body.version,
                body.strings,
                body.longs
            ));
            workspace_only_source(path, workspace_factory)
        }
        DataSource10_1::XyEventSourceName(body) => {
            // XYEvents.dll Load `0x810365d0`：两个 String 后依次为 IName、
            // IXYEventProperties、ISpatialReference 三个槽。两个 String 的
            // 业务语义未对位；事件表来源在 IName 槽。
            let (path, workspace_factory, source_note) = source_workspace(Some(&body.source));
            let fields = body
                .properties
                .as_ref()
                .and_then(|(_, fields)| fields.as_ref());
            diagnostics.push(format!(
                "条目 {}：数据源 XYEventSourceName（键 {}，版本 {}）：{source_note}；两条 String\
                 原文 {:?} 与 X/Y/Z 字段 {:?} 仅保留在解析结果，未投影",
                entry_index + 1,
                body.key,
                body.version,
                body.strings,
                fields.map(|fields| [&fields.x_field, &fields.y_field, &fields.z_field])
            ));
            workspace_only_source(path, workspace_factory)
        }
        DataSource10_1::RouteEventSourceName(body) => {
            // RouteEvents.dll Load `0x7cc4bf60`：两个 String 后依次为
            // IRouteLocatorName、IName、IRouteEventProperties 三个槽；事件表
            // 来源在 IName 槽，路线参照在 IRouteLocatorName 槽内的事件表。
            let (path, workspace_factory, source_note) =
                source_workspace(body.event_table.as_ref());
            diagnostics.push(format!(
                "条目 {}：数据源 RouteEventSourceName（键 {}，版本 {}）：{source_note}；两条\
                 String 原文 {:?}、定位器与事件属性仅保留在解析结果，未投影",
                entry_index + 1,
                body.key,
                body.version,
                body.strings
            ));
            workspace_only_source(path, workspace_factory)
        }
        DataSource10_1::Null => None,
        DataSource10_1::BackReference { key, .. } => {
            let source = prefix.data_source_reference.as_ref();
            let state = if source.is_some() {
                "已解析名称"
            } else {
                "缺少已确认的名称"
            };
            diagnostics.push(format!(
                "条目 {}：数据源回引键 {key}，{state}",
                entry_index + 1
            ));
            source.map(|source| DataSource {
                provider: None,
                path: source.path.as_deref().map(str::to_owned),
                connection: Some(source.name.to_string()),
                workspace_factory: source.workspace_factory,
                unknown_fields: Vec::new(),
            })
        }
    }
}

/// 来源名称槽（IName，`DatasetNameMoreSlot10_1`）→ 工作空间路径、工厂 CLSID
/// 与诊断说明。
///
/// 只取读取器已对位到 WorkspaceName 体的路径与工厂；名称串留在解析结果。
/// 回引槽的路径由宿主登记表持有，名称体不带该字段，这里保持 `None`。
fn source_workspace(
    slot: Option<&DatasetNameMoreSlot10_1>,
) -> (Option<String>, Option<[u8; 16]>, String) {
    use DatasetNameMoreSlot10_1 as Slot;
    let missing = |reason: String| (None, None, format!("事件表{reason}"));
    match slot {
        None => missing("槽未读取".to_owned()),
        Some(Slot::Null) => missing("槽为空".to_owned()),
        Some(Slot::BackReference { key, .. }) => {
            missing(format!("槽回引键 {key}，缺少已确认的路径"))
        }
        Some(Slot::Unsupported { class_id, key }) => missing(format!(
            "槽类 {}（键 {key}）未解析",
            crate::layers::layer_list::class_id_hex(class_id)
        )),
        Some(Slot::Body(body)) => body_workspace(body, "事件表"),
    }
}

/// 来源名称体 → 工作空间路径与工厂。
///
/// 覆盖读取器已闭合、且带 IWorkspaceName 槽的类：表名族、要素类名称、
/// 要素数据集、CAD 绘图、示意图数据集与 NetCDF 名称。没有该槽的类返回
/// `None` 并在说明中注明，不猜测。
fn body_workspace(
    body: &DatasetNameMoreBody10_1,
    what: &str,
) -> (Option<String>, Option<[u8; 16]>, String) {
    use DatasetNameMoreBody10_1 as Body;
    match body {
        Body::Table(table) => workspace_entry(&table.workspace, what),
        Body::FeatureClassName(fcn) => feature_class_workspace(fcn, what),
        Body::FeatureDataset(name) => match &name.workspace {
            WorkspaceNameSlot10_1::BackReference { .. } => {
                let path = name.workspace_back_reference_path.clone();
                let state = if path.is_some() {
                    "路径已恢复"
                } else {
                    "缺少已确认的路径"
                };
                (path, None, format!("{what}的工作空间回引{state}"))
            }
            workspace => workspace_slot(workspace),
        },
        Body::CadDrawing(name) => workspace_slot(&name.workspace),
        Body::SchematicDataset(name) => workspace_slot(&name.workspace),
        Body::QueryTable(name) => workspace_slot(&name.workspace),
        Body::TableQuery(name) => workspace_slot(&name.workspace),
        Body::FeatureQuery(name) => workspace_slot(&name.table.workspace),
        Body::DbTable(name) => workspace_slot(&name.workspace),
        Body::NetCdfTable(name) => workspace_slot(&name.workspace),
        Body::NetCdfFeatureClass(name) => workspace_slot(&name.workspace),
        other => (
            None,
            None,
            format!(
                "{what}的名称类 {} 没有已对位的工作空间槽",
                dataset_name_label(other)
            ),
        ),
    }
}

/// 要素类名称体嵌套槽（IWorkspaceName 或 IDatasetName）的工作空间。
fn feature_class_workspace(
    fcn: &FeatureClassNamePrefix10_1,
    what: &str,
) -> (Option<String>, Option<[u8; 16]>, String) {
    match &fcn.nested {
        FeatureClassNameNested10_1::WorkspaceName(entry) => workspace_entry(entry, what),
        FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(inner)) => {
            body_workspace(inner, &format!("{what}的数据集"))
        }
        FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::BackReference {
            key,
            ..
        }) => match &fcn.workspace_back_reference_path {
            Some(path) => (
                Some(path.clone()),
                fcn.workspace_back_reference_factory,
                format!("{what}的数据集回引键 {key}，路径已恢复"),
            ),
            None => (
                None,
                None,
                format!("{what}的数据集回引键 {key}，缺少已确认的路径"),
            ),
        },
        FeatureClassNameNested10_1::DatasetName(_) => {
            (None, None, format!("{what}的数据集槽为空或未支持"))
        }
    }
}

/// FeatureClassName 的 WorkspaceName 条目（`WorkspaceNameEntry10_1`）。
fn workspace_entry(
    entry: &WorkspaceNameEntry10_1,
    what: &str,
) -> (Option<String>, Option<[u8; 16]>, String) {
    match entry {
        WorkspaceNameEntry10_1::NewObject(workspace) => (
            Some(workspace.path.clone()),
            workspace.factory_class_id,
            format!("{what}的工作空间（键 {}）路径已读", workspace.key),
        ),
        WorkspaceNameEntry10_1::BackReference { key, .. } => (
            None,
            None,
            format!("{what}的工作空间回引键 {key}，缺少已确认的路径"),
        ),
        WorkspaceNameEntry10_1::Null => (None, None, format!("{what}的工作空间槽为空")),
        WorkspaceNameEntry10_1::Unsupported { class_id, key } => (
            None,
            None,
            format!(
                "{what}的工作空间槽类 {}（键 {key}）未解析",
                crate::layers::layer_list::class_id_hex(class_id)
            ),
        ),
    }
}

/// 表名族与 NetCDF 名称中的 IWorkspaceName 槽（`WorkspaceNameSlot10_1`）。
fn workspace_slot(slot: &WorkspaceNameSlot10_1) -> (Option<String>, Option<[u8; 16]>, String) {
    match slot {
        WorkspaceNameSlot10_1::WorkspaceName(workspace) => (
            Some(workspace.path.clone()),
            workspace.factory_class_id,
            format!(
                "工作空间（键 {}）路径已读{}",
                workspace.key,
                if workspace.stop.is_some() {
                    "；IPropertySet 槽新对象处停止，工厂字段未读"
                } else {
                    ""
                }
            ),
        ),
        WorkspaceNameSlot10_1::BackReference { key, .. } => (
            None,
            None,
            format!("工作空间槽回引键 {key}，缺少已确认的路径"),
        ),
        WorkspaceNameSlot10_1::Null => (None, None, "工作空间槽为空".to_owned()),
        WorkspaceNameSlot10_1::Unsupported { class_id, key } => (
            None,
            None,
            format!(
                "工作空间槽类 {}（键 {key}）未解析",
                crate::layers::layer_list::class_id_hex(class_id)
            ),
        ),
    }
}

/// 诊断用的来源名称类名；与原生 coclass 同名的变体给出类名。
fn dataset_name_label(body: &DatasetNameMoreBody10_1) -> &'static str {
    use DatasetNameMoreBody10_1 as Body;
    match body {
        Body::AgsServerObject(_) => "AGSServerObjectName",
        Body::AgsServerConnection(_) => "AGSServerConnectionName",
        Body::Table(_) => "TableName",
        Body::RasterTable(_) => "RasterTableName",
        Body::RasterDataset(_) => "RasterDatasetName",
        Body::SchematicClass(_) => "SchematicClassName",
        Body::SchematicDiagram(_) => "SchematicDiagramName",
        Body::SchematicFolder(_) => "SchematicFolderName",
        Body::ReferencedTable(_) => "ReferencedTableName",
        Body::XyEventSource(_) => "XYEventSourceName",
        Body::RouteEventSource(_) => "RouteEventSourceName",
        Body::RouteMeasureLocator(_) => "RouteMeasureLocatorName",
        Body::ImsServiceName(_) => "IMSServiceName",
        Body::ImsMetadataServiceName(_) => "IMSMetadataServiceName",
        Body::AmsDatasetName(_) => "AMSDatasetName",
        Body::Topology(_) => "TopologyName",
        Body::CadDrawing(_) => "CadDrawingName",
        Body::CadastralFabric(_) => "CadastralFabricName",
        Body::GeometricNetwork(_) => "GeometricNetworkName",
        Body::RelationshipClass(_) => "RelationshipClassName",
        Body::MemoryRelationshipClass(_) => "MemoryRelationshipClassName",
        Body::RelQueryTable(_) => "RelQueryTableName",
        Body::RepresentationClass(_) => "RepresentationClassName",
        Body::LasDataset(_) => "LasDatasetName",
        Body::Tin(_) => "TinName",
        Body::Terrain(_) => "TerrainName",
        Body::NetworkDataset(_) => "NetworkDatasetName",
        Body::Workspace(_) => "WorkspaceName",
        Body::Locator(_) | Body::LocatorWorkspace(_) => "LocatorName",
        Body::FeatureClassName(_)
        | Body::FeatureDataset(_)
        | Body::FeatureQuery(_)
        | Body::QueryTable(_)
        | Body::TableQuery(_)
        | Body::DbTable(_)
        | Body::NetCdfTable(_)
        | Body::NetCdfFeatureClass(_)
        | Body::SchematicDataset(_) => "IDatasetName 实现类",
        _ => "其他名称类",
    }
}

/// 矢量数据源：只有读取器确实取到工作空间路径时才进入模型；来源名称串
/// 不是数据集名，不写入 `connection`。
fn workspace_only_source(
    path: Option<String>,
    workspace_factory: Option<[u8; 16]>,
) -> Option<DataSource> {
    path.map(|path| DataSource {
        provider: None,
        path: Some(path),
        connection: None,
        workspace_factory,
        unknown_fields: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layers::feature_layer::{
        FeatureLayerPrefix10_1, FeatureLayerStop10_1, RendererSlot10_1,
    };
    use crate::maps::standalone_table::TableNameBody10_1;
    use crate::objects::dataset_name::{FeatureDatasetNameBody10_1, TopologyNameBody10_1};
    use crate::objects::dataset_name_more::XyEventSourceNameBody10_1;
    use crate::objects::envelope::SpatialReferenceEntry10_1;
    use crate::objects::route_event_name::RouteEventSourceNameBody10_1;
    use crate::objects::workspace_name::WorkspaceNamePrefix10_1;

    const FACTORY: [u8; 16] = [0x3c; 16];
    const PATH: &str = "E:/data";
    const UNKNOWN: [u8; 16] = [0x77; 16];

    fn workspace() -> Box<WorkspaceNamePrefix10_1> {
        Box::new(WorkspaceNamePrefix10_1 {
            key: 21,
            version: 1,
            path: PATH.to_owned(),
            secondary_path: String::new(),
            type_description: String::new(),
            property_set: crate::objects::workspace_name::PropertySetSlot10_1::Null,
            factory_flag: Some(1),
            factory_class_id: Some(FACTORY),
            trailing_int32: Some(0),
            stop: None,
        })
    }

    fn table_name() -> TableNameBody10_1 {
        TableNameBody10_1 {
            version: 1,
            strings: ["events".into(), String::new(), String::new()],
            workspace: WorkspaceNameEntry10_1::NewObject(workspace()),
            fgdb_wrapper: None,
        }
    }

    fn feature_class_name(nested: FeatureClassNameNested10_1) -> FeatureClassNamePrefix10_1 {
        FeatureClassNamePrefix10_1 {
            key: 22,
            version: 2,
            name: "道路".into(),
            secondary_name: String::new(),
            type_description: String::new(),
            dataset_name: String::new(),
            int32_a: 0,
            int32_b: 0,
            selector: 0,
            nested,
            workspace_back_reference_path: None,
            workspace_back_reference_factory: None,
            version1_selector: None,
            topology_slot: None,
            stop: None,
            fgdb_wrapper: None,
            coverage_wrapper: None,
        }
    }

    /// 选择子 !=0 的 FeatureClassName，IDatasetName 槽为给定名称体。
    fn feature_class_with_dataset(body: DatasetNameMoreBody10_1) -> DataSource10_1 {
        DataSource10_1::FeatureClassName(Box::new(feature_class_name(
            FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(Box::new(
                body,
            ))),
        )))
    }

    fn prefix(data_source: DataSource10_1) -> FeatureLayerPrefix10_1 {
        FeatureLayerPrefix10_1 {
            version: 34,
            name: "图层".into(),
            secondary_name: String::new(),
            visibility_raw: 0xFFFF,
            unknown_short_a: 0,
            unknown_short_b: 0,
            data_source,
            data_source_reference: None,
            renderer: Some(RendererSlot10_1::Null),
            guid_after_renderer: None,
            successor: None,
            stop: FeatureLayerStop10_1::Successor(
                crate::layers::feature_layer_tail::SuccessorStop10_1::TailCompleted,
            ),
            remaining_bytes: 0,
        }
    }

    fn project(data_source: DataSource10_1) -> Option<DataSource> {
        let mut diagnostics = Vec::new();
        let source = feature_layer_source(&prefix(data_source), 0, &mut diagnostics);
        let text = diagnostics.join("\n");
        assert!(!text.contains(PATH), "诊断不应输出路径原文：{text}");
        source
    }

    fn xy_event(source: DatasetNameMoreSlot10_1) -> DataSource10_1 {
        DataSource10_1::XyEventSourceName(Box::new(XyEventSourceNameBody10_1 {
            key: 23,
            version: 1,
            strings: ["事件".into(), String::new()],
            source,
            properties: None,
            spatial_reference: Some(SpatialReferenceEntry10_1::Null),
            stop: None,
        }))
    }

    fn route_event(event_table: Option<DatasetNameMoreSlot10_1>) -> DataSource10_1 {
        DataSource10_1::RouteEventSourceName(Box::new(RouteEventSourceNameBody10_1 {
            key: 24,
            version: 1,
            strings: std::array::from_fn(|_| String::new()),
            locator: crate::storage::object_refs::ObjectEntry10_1::Null,
            locator_body: None,
            event_table,
            properties: None,
            properties_body: None,
            stop: None,
        }))
    }

    fn netcdf(workspace_slot: WorkspaceNameSlot10_1) -> DataSource10_1 {
        DataSource10_1::NetCdfFeatureClassName(Box::new(
            crate::objects::dataset_name_more::NetCdfFeatureClassNameBody10_1 {
                key: 25,
                version: 2,
                strings: std::array::from_fn(|_| String::new()),
                longs: [0; 2],
                workspace: workspace_slot,
                arrays: None,
                dimension_indices: None,
                strings_v2: None,
                stop: None,
            },
        ))
    }

    fn expected_path() -> Option<DataSource> {
        Some(DataSource {
            provider: None,
            path: Some(PATH.to_owned()),
            connection: None,
            workspace_factory: Some(FACTORY),
            unknown_fields: Vec::new(),
        })
    }

    #[test]
    fn feature_class_name_nested_table_name_projects_its_workspace() {
        // FeatureClassName 选择子 !=0 且 IDatasetName 槽为 TableName：此前被
        // 「IDatasetName 当前类未映射工作空间路径」整体丢弃。
        let source = project(feature_class_with_dataset(DatasetNameMoreBody10_1::Table(
            Box::new(table_name()),
        )))
        .expect("嵌套表名应构造数据源");
        assert_eq!(
            (source.path, source.workspace_factory),
            (Some(PATH.into()), Some(FACTORY))
        );
        assert_eq!(source.connection.as_deref(), Some("道路"));
    }

    #[test]
    fn feature_class_name_nested_feature_dataset_projects_dataset_workspace() {
        let dataset = FeatureDatasetNameBody10_1 {
            key: 26,
            version: 1,
            string_a: "数据集".into(),
            string_b: String::new(),
            string_c: String::new(),
            string_d: String::new(),
            flag: 0,
            workspace: WorkspaceNameSlot10_1::WorkspaceName(workspace()),
            workspace_back_reference_path: None,
            stop: None,
            coverage_wrapper: None,
        };
        let source = project(feature_class_with_dataset(
            DatasetNameMoreBody10_1::FeatureDataset(Box::new(dataset)),
        ))
        .expect("嵌套要素数据集应构造数据源");
        assert_eq!(
            (source.path, source.workspace_factory),
            (Some(PATH.into()), Some(FACTORY))
        );
    }

    #[test]
    fn feature_class_name_nested_unknown_class_keeps_none_with_class_identity() {
        let topology = TopologyNameBody10_1 {
            key: 27,
            version: 1,
            string_a: "拓扑".into(),
            string_b: String::new(),
            dataset: crate::objects::dataset_name::DatasetNameSlot10_1::Null,
            stop: None,
        };
        let mut diagnostics = Vec::new();
        let source = feature_layer_source(
            &prefix(feature_class_with_dataset(
                DatasetNameMoreBody10_1::Topology(Box::new(topology)),
            )),
            0,
            &mut diagnostics,
        );
        assert!(source.is_some(), "FeatureClassName 本身仍构造数据源");
        assert!(
            diagnostics.iter().any(|line| {
                line.contains("IDatasetName 槽") && line.contains("没有已对位的工作空间槽")
            }),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn xy_event_source_follows_tabular_name_bodies() {
        let source = project(xy_event(DatasetNameMoreSlot10_1::Body(
            DatasetNameMoreBody10_1::Table(Box::new(table_name())),
        )))
        .expect("事件表为 TableName 时应构造数据源");
        assert_eq!(source, expected_path().unwrap());

        let source = project(xy_event(DatasetNameMoreSlot10_1::Body(
            DatasetNameMoreBody10_1::FeatureClassName(Box::new(feature_class_name(
                FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::NewObject(
                    workspace(),
                )),
            ))),
        )))
        .expect("事件表为 FeatureClassName 时应构造数据源");
        assert_eq!(source, expected_path().unwrap());

        assert!(project(xy_event(DatasetNameMoreSlot10_1::Null)).is_none());
        assert!(
            project(xy_event(DatasetNameMoreSlot10_1::BackReference {
                class_id: UNKNOWN,
                key: 30,
            }))
            .is_none()
        );
        assert!(
            project(xy_event(DatasetNameMoreSlot10_1::Unsupported {
                class_id: UNKNOWN,
                key: 31,
            }))
            .is_none()
        );
    }

    #[test]
    fn route_event_source_requires_event_table_workspace() {
        let source = project(route_event(Some(DatasetNameMoreSlot10_1::Body(
            DatasetNameMoreBody10_1::Table(Box::new(table_name())),
        ))))
        .expect("路径事件表应构造数据源");
        assert_eq!(source, expected_path().unwrap());
        assert!(project(route_event(None)).is_none());
        assert!(project(route_event(Some(DatasetNameMoreSlot10_1::Null))).is_none());
        assert!(
            project(route_event(Some(DatasetNameMoreSlot10_1::Body(
                DatasetNameMoreBody10_1::ReferencedTable(Box::new(
                    crate::objects::dataset_name_more::ReferencedTableNameBody10_1 {
                        key: 34,
                        version: 1,
                        source: DatasetNameMoreSlot10_1::Null,
                    },
                )),
            ))))
            .is_none()
        );
    }

    #[test]
    fn netcdf_workspace_slot_variants() {
        assert_eq!(
            project(netcdf(WorkspaceNameSlot10_1::WorkspaceName(workspace()))),
            expected_path()
        );
        assert!(project(netcdf(WorkspaceNameSlot10_1::Null)).is_none());
        assert!(
            project(netcdf(WorkspaceNameSlot10_1::BackReference {
                class_id: UNKNOWN,
                key: 32,
            }))
            .is_none()
        );
        assert!(
            project(netcdf(WorkspaceNameSlot10_1::Unsupported {
                class_id: UNKNOWN,
                key: 33,
            }))
            .is_none()
        );
    }
}
