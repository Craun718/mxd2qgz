//! 由要素类名称和工作空间提取数据源。

use crate::layers::feature_layer::{
    DataSource10_1, DatasetNameEntry10_1, FeatureClassNameNested10_1, WorkspaceNameEntry10_1,
};
use crate::model::DataSource;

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
                    use crate::objects::dataset_name::WorkspaceNameSlot10_1;
                    use crate::objects::dataset_name_more::DatasetNameMoreBody10_1;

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
                        (
                            None,
                            None,
                            Some("IDatasetName 当前类未映射工作空间路径".to_string()),
                        )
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
            diagnostics.push(format!(
                "条目 {}：数据源 NetCDFFeatureClassName（键 {}，版本 {}）",
                entry_index + 1,
                body.key,
                body.version
            ));
            None
        }
        DataSource10_1::XyEventSourceName(body) => {
            diagnostics.push(format!(
                "条目 {}：数据源 XYEventSourceName（键 {}，版本 {}）",
                entry_index + 1,
                body.key,
                body.version
            ));
            None
        }
        DataSource10_1::RouteEventSourceName(body) => {
            diagnostics.push(format!(
                "条目 {}：数据源 RouteEventSourceName（键 {}，版本 {}）",
                entry_index + 1,
                body.key,
                body.version
            ));
            None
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
                workspace_factory: None,
                unknown_fields: Vec::new(),
            })
        }
    }
}
