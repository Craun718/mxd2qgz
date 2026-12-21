//! 影像服务、栅格图层及波段数据源映射。

use super::variant_bool_to_model;
use crate::layers::raster_dataset_name::RasterDatasetWorkspaceSlot10_1;
use crate::model::{DataSource, Layer, LayerNode};
use crate::storage::object_refs::ObjectEntry10_1;

/// RasterLayer 的名称和可见性均经 10.1 ILayer 虚表和 Load 的完整对象偏移对位。
pub(super) fn image_server_layer_node(
    prefix: &crate::layers::image_server_layer::ImageServerLayerPrefix10_1,
    entry_index: usize,
    source_offset: Option<u64>,
    diagnostics: &mut Vec<String>,
) -> LayerNode {
    let (visible, note) = variant_bool_to_model(prefix.visible_raw as u16, "可见性");
    if let Some(note) = note {
        diagnostics.push(format!("条目 {}：{note}", entry_index + 1));
    }
    LayerNode::Layer(Layer {
        name: prefix.name.clone(),
        source_offset,
        visible,
        kind: crate::model::LayerKind::Raster,
        source: None,
        raster_band_sources: Vec::new(),
        drawing: None,
        raster_drawing: None,
        labeling: None,
        crs: None,
        extent: None,
        unknown_fields: Vec::new(),
    })
}

pub(crate) fn raster_node(
    prefix: &crate::layers::raster_layer::RasterLayerPrefix10_1,
    entry_index: usize,
    source_offset: Option<u64>,
    diagnostics: &mut Vec<String>,
) -> Option<LayerNode> {
    let continuation = prefix.continuation.as_ref()?;
    let (visible, note) = variant_bool_to_model(continuation.fixed_shorts[0], "可见性");
    if let Some(note) = note {
        diagnostics.push(format!("条目 {}：{note}", entry_index + 1));
    }
    let (raster_drawing, style_notes) = match &prefix.renderer {
        Some(slot) => crate::mapping::raster_style_projection::project_raster_drawing(slot),
        None => (None, Vec::new()),
    };
    for note in &style_notes {
        diagnostics.push(format!("条目 {}：栅格样式投影：{note}", entry_index + 1));
    }
    if let Some(drawing) = &raster_drawing {
        diagnostics.push(format!(
            "条目 {}：栅格绘制描述已投影到中间模型：{}",
            entry_index + 1,
            describe_raster_renderer(&drawing.renderer)
        ));
    }
    let mut source = None;
    let mut raster_band_sources = Vec::new();
    if prefix.names_stop.is_none() {
        let mut names = prefix
            .names
            .iter()
            .filter(|name| name.entry != ObjectEntry10_1::Null);
        if let Some(first) = names.next() {
            let second = names.next();
            use crate::layers::raster_dataset_name::{
                RASTER_BAND_COLLECTION_NAME_CLASS_ID, RASTER_BAND_NAME_CLASS_ID,
            };
            let is_band_source = matches!(
                first.entry,
                ObjectEntry10_1::NewObject {
                    class_id: RASTER_BAND_NAME_CLASS_ID | RASTER_BAND_COLLECTION_NAME_CLASS_ID,
                    ..
                } | ObjectEntry10_1::BackReference {
                    class_id: RASTER_BAND_NAME_CLASS_ID | RASTER_BAND_COLLECTION_NAME_CLASS_ID,
                    ..
                }
            );
            if second.is_some()
                || is_band_source
                || first.legacy.is_some_and(|(_, index)| index.is_some())
            {
                if second.is_some() {
                    diagnostics.push(format!(
                        "条目 {}：栅格包含多条非空名称，ArcMap 逐项打开并追加波段，单一数据源字段留空",
                        entry_index + 1
                    ));
                }
                raster_band_sources.extend(std::iter::once(first).chain(second).chain(names).filter_map(
                    |name| match name.entry {
                        ObjectEntry10_1::NewObject { class_id, key }
                        | ObjectEntry10_1::BackReference { class_id, key } => {
                            Some(crate::model::RasterBandSource {
                                class_id,
                                object_key: key,
                                band_name: match &name.body {
                                    Some(crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1::Band(band)) => {
                                        Some(band.band_lookup_name().to_owned())
                                    }
                                    _ => name.source_reference.as_ref().and_then(|source| source.band_name.as_deref()).map(str::to_owned),
                                },
                                band_indices: match &name.body {
                                    _ if let Some((_, Some(index))) = name.legacy => Some(vec![index]),
                                    Some(crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1::BandCollection(collection)) => {
                                        collection.array.as_ref().map(|(_, values)| values.clone())
                                    }
                                    _ => name.source_reference.as_ref().and_then(|source| source.band_indices.as_deref()).map(<[i32]>::to_vec),
                                },
                                source: raster_name_source(name),
                            })
                        }
                        ObjectEntry10_1::Null => None,
                    },
                ));
            } else {
                source = raster_name_source(first);
            }
        }
    }
    Some(LayerNode::Layer(Layer {
        name: prefix.first_string.clone(),
        source_offset,
        visible,
        kind: crate::model::LayerKind::Raster,
        source,
        raster_band_sources,
        drawing: None,
        raster_drawing,
        labeling: None,
        crs: None,
        extent: None,
        unknown_fields: Vec::new(),
    }))
}

/// 诊断用的栅格渲染器摘要。
fn describe_raster_renderer(renderer: &crate::model::RasterRenderer) -> &'static str {
    match renderer {
        crate::model::RasterRenderer::Colormap { .. } => "色表渲染器",
        crate::model::RasterRenderer::Rgb { .. } => "RGB 渲染器",
        crate::model::RasterRenderer::Stretch { .. } => "拉伸渲染器",
    }
}

fn raster_name_source(
    name: &crate::layers::raster_layer::RasterLayerName10_1,
) -> Option<DataSource> {
    use crate::layers::raster_dataset_name::{
        RasterBandNameSource10_1, RasterDatasetNameEntryBody10_1,
    };

    let dataset = match name.body.as_ref() {
        Some(RasterDatasetNameEntryBody10_1::Band(band)) => match &band.source {
            RasterBandNameSource10_1::Dataset(slot) => slot.body.as_ref(),
            RasterBandNameSource10_1::Workspace(_) => None,
        },
        Some(RasterDatasetNameEntryBody10_1::BandCollection(collection)) => {
            collection.name.body.as_ref()
        }
        body => body,
    };
    // 新对象体：按类取读取器已对位的名称与工作空间（见 `raster_entry_source`）。
    // 已登记的回引来源沿用同一优先级：体优先，其次才是回引缓存。
    let (path, connection, workspace_factory) =
        dataset.and_then(raster_entry_source).or_else(|| {
            name.source_reference.as_ref().map(|source| {
                (
                    source.path.as_deref(),
                    Some(source.name.as_ref()),
                    source.workspace_factory,
                )
            })
        })?;
    let path = path.map(str::to_owned);
    let connection = connection
        .filter(|name| !name.is_empty())
        .map(str::to_owned);
    (path.is_some() || connection.is_some()).then_some(DataSource {
        provider: None,
        path,
        connection,
        workspace_factory,
        unknown_fields: Vec::new(),
    })
}

/// 栅格名称体 → (工作空间路径, 名称串, 工厂 CLSID)。
///
/// 只取各读取器已由原生 IName/IDatasetName 访问器对位的字符串和
/// IWorkspaceName 槽；字段语义未对位的类（ISRasterDatasetName、
/// RasterTypeName 等）返回 `None`，不猜测。
fn raster_entry_source(
    body: &crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1,
) -> Option<(Option<&str>, Option<&str>, Option<[u8; 16]>)> {
    use crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1 as Entry;

    if let Some(name) = body.dataset_name_body() {
        return Some((
            name.workspace_path(),
            name.dataset_name(),
            name.workspace_factory_class_id(),
        ));
    }
    match body {
        // 栅格目录包装的要素类名称：目录本身不是数据集，取内层要素类的
        // 名称与工作空间。
        Entry::Catalog(fcn) => {
            let (path, workspace_factory) = feature_class_workspace(fcn);
            Some((path, Some(fcn.name.as_str()), workspace_factory))
        }
        // 缓存栅格名称：首串经 BasicRasterName::get_Name 对位；工作空间
        // 为 MapServerLayer.dll Load `0x79e22a40` 读取的 IWorkspaceName 槽。
        Entry::Cache(name) => Some((
            raster_workspace_path(&name.workspace),
            Some(name.strings[0].as_str()),
            raster_workspace_factory(&name.workspace),
        )),
        // NetCDF 栅格名称：第五串经 IMDRasterDatasetView::Variable 对位。
        Entry::NetCdf(name) => Some((
            raster_workspace_path(&name.workspace),
            Some(name.variable()),
            raster_workspace_factory(&name.workspace),
        )),
        // 镶嵌数据集名称：首串与回引登记同值；工作空间为 Load `0x7a3f5b30`
        // 读取的 IWorkspaceName 槽。
        Entry::Mosaic(name) => Some((
            raster_workspace_path(&name.workspace),
            Some(name.strings[0].as_str()),
            raster_workspace_factory(&name.workspace),
        )),
        // WCS 覆盖名称：唯一字符串经 IName `0x7b4248e0` 对位为覆盖标识。
        // 连接属性保存在 IWCSConnectionName 的属性集中，键名未取证，不投影。
        Entry::WcsCoverage(name) => Some((None, Some(name.identifier.as_str()), None)),
        // InternetTiledLayerName：单条字符串经 IName getter `0x79e26c10`
        // 对位为 NameString；瓦片读取器的 URL/缓存路径语义未对位，不投影。
        Entry::InternetTiledLayer(name) => {
            Some((None, Some(name.name_string.as_str()), None))
        }
        // AISImageServiceName：首串经 IName getter `0x77f01340` 对位为
        // NameString；后两串语义未对位。
        Entry::AisImageService(name) => Some((None, Some(name.strings[0].as_str()), None)),
        // ImageServerName：文本成员经 IName 对位；属性集保留在解析结果。
        Entry::ImageServerReference(name) => Some((None, Some(name.text.as_str()), None)),
        // FunctionRasterDatasetName：Load `0x6fc9dcf0` 在 IWorkspaceName
        // 之后读取的路径 String；前三条字符串语义未对位。
        Entry::Function(name) => Some((
            Some(name.path.as_str()),
            None,
            raster_workspace_factory(&name.workspace),
        )),
        Entry::Dataset(_)
        | Entry::Dataset83 { .. }
        | Entry::FileGeodatabase { .. }
        | Entry::Database(_)
        | Entry::Band(_)
        | Entry::BandCollection(_)
        | Entry::ImageService(_)
        // WMS/WMTS/WCS 连接名只有版本与一至两个 IPropertySet 槽；连接
        // URL 的键名未由 10.1 原生取证，不猜测。
        | Entry::OgcConnection(_)
        | Entry::RasterType(_) => None,
    }
}

/// 要素类名称体的工作空间（与要素图层 FeatureClassName 分支同规则）。
fn feature_class_workspace(
    fcn: &crate::layers::feature_layer::FeatureClassNamePrefix10_1,
) -> (Option<&str>, Option<[u8; 16]>) {
    use crate::layers::feature_layer::{
        DatasetNameEntry10_1, FeatureClassNameNested10_1, WorkspaceNameEntry10_1,
    };

    match &fcn.nested {
        FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::NewObject(ws)) => {
            (Some(ws.path.as_str()), ws.factory_class_id)
        }
        FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::BackReference {
            ..
        }) => (
            fcn.workspace_back_reference_path.as_deref(),
            fcn.workspace_back_reference_factory,
        ),
        FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(body)) => {
            match body.as_ref() {
                crate::objects::dataset_name_more::DatasetNameMoreBody10_1::FeatureDataset(
                    dataset,
                ) => (
                    dataset.workspace_path(),
                    dataset.workspace.factory_class_id(),
                ),
                _ => (None, None),
            }
        }
        FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::BackReference { .. }) => (
            fcn.workspace_back_reference_path.as_deref(),
            fcn.workspace_back_reference_factory,
        ),
        _ => (None, None),
    }
}

/// 栅格工作空间槽的新对象分支才有路径与工厂；回引路径由宿主登记表
/// 持有，本层不可得。
fn raster_workspace_path(slot: &RasterDatasetWorkspaceSlot10_1) -> Option<&str> {
    match slot {
        RasterDatasetWorkspaceSlot10_1::WorkspaceName(workspace) => Some(workspace.path.as_str()),
        _ => None,
    }
}

fn raster_workspace_factory(slot: &RasterDatasetWorkspaceSlot10_1) -> Option<[u8; 16]> {
    match slot {
        RasterDatasetWorkspaceSlot10_1::WorkspaceName(workspace) => workspace.factory_class_id,
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layers::feature_layer::FeatureClassNamePrefix10_1;
    use crate::layers::image_server_layer_tail::ImageServerName10_1;
    use crate::layers::image_server_rules::RuleSlot10_1;
    use crate::layers::raster_dataset_name::{
        AisImageServiceName10_1, CacheRasterDatasetName10_1, FunctionRasterDatasetName10_1,
        InternetTiledLayerName10_1, IsRasterDatasetName10_1, MosaicDatasetName10_1,
        NetCdfRasterDatasetName10_1, RasterDatasetNameBody10_1,
        RasterDatasetNameEntryBody10_1 as Entry, RasterLongArraySlot10_1, RasterNameSlot10_1,
        RasterTypeName10_1,
    };
    use crate::layers::raster_layer_tail::RasterLayerEnvelopeSlot10_1;
    use crate::layers::wcs_name::{
        WCS_CONNECTION_NAME_CLASS_ID, WCS_COVERAGE_NAME_CLASS_ID, WMS_CONNECTION_NAME_CLASS_ID,
        WcsConnectionName10_1, WcsCoverageName10_1,
    };
    use crate::objects::string_array::StringArraySlot10_1;
    use crate::objects::workspace_name::{PropertySetSlot10_1, WorkspaceNamePrefix10_1};
    use crate::storage::object_refs::ObjectEntry10_1;

    const FACTORY: [u8; 16] = [0x5a; 16];
    const PATH: &str = "D:/rasters";

    fn workspace() -> RasterDatasetWorkspaceSlot10_1 {
        RasterDatasetWorkspaceSlot10_1::WorkspaceName(Box::new(WorkspaceNamePrefix10_1 {
            key: 7,
            version: 1,
            path: PATH.to_owned(),
            secondary_path: String::new(),
            type_description: String::new(),
            property_set: PropertySetSlot10_1::Null,
            factory_flag: Some(1),
            factory_class_id: Some(FACTORY),
            trailing_int32: Some(0),
            stop: None,
        }))
    }

    fn name(body: Entry) -> crate::layers::raster_layer::RasterLayerName10_1 {
        crate::layers::raster_layer::RasterLayerName10_1 {
            entry: ObjectEntry10_1::Null,
            body: Some(body),
            source_reference: None,
            suffix: None,
            legacy: None,
        }
    }

    fn source(body: Entry) -> Option<DataSource> {
        raster_name_source(&name(body))
    }

    fn fields(body: Entry) -> (Option<String>, Option<String>, Option<[u8; 16]>) {
        let source = source(body).expect("名称体应构造数据源");
        (source.path, source.connection, source.workspace_factory)
    }

    fn null_rule<T>() -> RuleSlot10_1<T> {
        RuleSlot10_1 {
            entry: ObjectEntry10_1::Null,
            body: None,
        }
    }

    #[test]
    fn workspace_names_project_path_factory_and_name() {
        assert_eq!(
            fields(Entry::Cache(Box::new(CacheRasterDatasetName10_1 {
                version: 1,
                strings: ["cache_dataset".into(), "显示".into()],
                workspace: workspace(),
                tile_reader: ObjectEntry10_1::Null,
                tile_reader_body: None,
                envelope: RasterLayerEnvelopeSlot10_1 {
                    entry: ObjectEntry10_1::Null,
                    body: None,
                },
            }))),
            (
                Some(PATH.into()),
                Some("cache_dataset".into()),
                Some(FACTORY)
            )
        );
        assert_eq!(
            fields(Entry::NetCdf(Box::new(NetCdfRasterDatasetName10_1 {
                version: 1,
                strings: std::array::from_fn(|index| {
                    if index == 4 {
                        "sst".to_owned()
                    } else {
                        String::new()
                    }
                }),
                legacy: None,
                labels: StringArraySlot10_1 {
                    entry: ObjectEntry10_1::Null,
                    body: None,
                },
                values: RasterLongArraySlot10_1 {
                    entry: ObjectEntry10_1::Null,
                    body: None,
                },
                workspace: workspace(),
            }))),
            (Some(PATH.into()), Some("sst".into()), Some(FACTORY))
        );
        assert_eq!(
            fields(Entry::Mosaic(Box::new(MosaicDatasetName10_1 {
                version: 1,
                strings: ["镶嵌".into(), String::new()],
                workspace: RasterDatasetWorkspaceSlot10_1::Null,
                short_44: None,
                long_48: None,
                string_array: None,
            }))),
            (None, Some("镶嵌".into()), None)
        );
        assert_eq!(
            fields(Entry::Function(Box::new(FunctionRasterDatasetName10_1 {
                version: 7,
                strings: std::array::from_fn(|_| String::new()),
                workspace: workspace(),
                path: "D:/fn/out.tif".into(),
                legacy: None,
                function: null_rule(),
                input_count: None,
                inputs: Vec::new(),
                properties: None,
                geometry: None,
                string_40: None,
                string_48: None,
            }))),
            (Some("D:/fn/out.tif".into()), None, Some(FACTORY))
        );
    }

    #[test]
    fn service_names_project_the_ir_name_string_only() {
        assert_eq!(
            fields(Entry::WcsCoverage(Box::new(WcsCoverageName10_1 {
                version: 1,
                identifier: "cov:dem".into(),
                connection: RuleSlot10_1 {
                    entry: ObjectEntry10_1::NewObject {
                        class_id: WCS_CONNECTION_NAME_CLASS_ID,
                        key: 9,
                    },
                    body: Some(Box::new(WcsConnectionName10_1 {
                        version: 1,
                        properties: null_rule(),
                        extra_properties: None,
                    })),
                },
            }))),
            (None, Some("cov:dem".into()), None)
        );
        assert_eq!(
            fields(Entry::InternetTiledLayer(Box::new(
                InternetTiledLayerName10_1 {
                    version: 1,
                    name_string: "http://tiles/service".into(),
                    integer: 0,
                    tile_reader: null_rule(),
                }
            ))),
            (None, Some("http://tiles/service".into()), None)
        );
        assert_eq!(
            fields(Entry::AisImageService(AisImageServiceName10_1 {
                version: 1,
                strings: ["service".into(), "server".into(), String::new()],
            })),
            (None, Some("service".into()), None)
        );
        assert_eq!(
            fields(Entry::ImageServerReference(Box::new(ImageServerName10_1 {
                version: 1,
                text: "http://image/service".into(),
                properties: ObjectEntry10_1::Null,
                new_properties: None,
            }))),
            (None, Some("http://image/service".into()), None)
        );
    }

    #[test]
    fn unverified_name_classes_stay_none() {
        let image_service = IsRasterDatasetName10_1 {
            version: 1,
            strings: std::array::from_fn(|_| String::new()),
            long_44: 0,
            workspace: workspace(),
            name: RasterNameSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            string_50: None,
            string_54: None,
            transform: None,
        };
        let raster_type = RasterTypeName10_1 {
            version: 1,
            name_string: "类型".into(),
            name: "类型".into(),
            instance_id: 0,
            mosaic_dataset: null_rule(),
        };
        let wms = crate::layers::wcs_name::OgcConnectionName10_1 {
            class_id: WMS_CONNECTION_NAME_CLASS_ID,
            version: 1,
            properties: null_rule(),
            extra_properties: None,
        };
        for body in [
            Entry::ImageService(Box::new(image_service)),
            Entry::RasterType(Box::new(raster_type)),
            Entry::OgcConnection(Box::new(wms)),
        ] {
            assert!(source(body).is_none(), "语义未对位的名称类不应构造数据源");
        }
    }

    #[test]
    fn raster_catalog_projects_wrapped_feature_class_workspace() {
        let feature_class = FeatureClassNamePrefix10_1 {
            key: 11,
            version: 2,
            name: "目录".into(),
            secondary_name: String::new(),
            type_description: String::new(),
            dataset_name: String::new(),
            int32_a: 0,
            int32_b: 0,
            selector: 0,
            nested: crate::layers::feature_layer::FeatureClassNameNested10_1::WorkspaceName(
                crate::layers::feature_layer::WorkspaceNameEntry10_1::NewObject(Box::new(
                    WorkspaceNamePrefix10_1 {
                        key: 12,
                        version: 1,
                        path: PATH.to_owned(),
                        secondary_path: String::new(),
                        type_description: String::new(),
                        property_set: PropertySetSlot10_1::Null,
                        factory_flag: Some(1),
                        factory_class_id: Some(FACTORY),
                        trailing_int32: Some(0),
                        stop: None,
                    },
                )),
            ),
            workspace_back_reference_path: None,
            workspace_back_reference_factory: None,
            version1_selector: None,
            topology_slot: None,
            stop: None,
            fgdb_wrapper: None,
            coverage_wrapper: None,
        };
        assert_eq!(
            fields(Entry::Catalog(Box::new(feature_class))),
            (Some(PATH.into()), Some("目录".into()), Some(FACTORY))
        );
    }

    #[test]
    fn plain_dataset_names_keep_the_existing_projection() {
        let plain = Entry::Dataset(Box::new(RasterDatasetNameBody10_1 {
            key: 13,
            version_gate: 4,
            strings: Some(["image".into(), String::new(), String::new(), String::new()]),
            workspace: Some(workspace()),
            workspace_back_reference_path: None,
            tail_at_6c: Some(0),
            tail_at_70: Some(0),
            stop: None,
        }));
        assert_eq!(
            fields(plain),
            (Some(PATH.into()), Some("image".into()), Some(FACTORY))
        );
        assert_eq!(
            raster_entry_source(&Entry::Dataset(Box::new(RasterDatasetNameBody10_1 {
                key: 14,
                version_gate: 4,
                strings: Some([String::new(), String::new(), String::new(), String::new()]),
                workspace: Some(RasterDatasetWorkspaceSlot10_1::Null),
                workspace_back_reference_path: None,
                tail_at_6c: None,
                tail_at_70: None,
                stop: None,
            })))
            .map(|(path, name, factory)| {
                (path.map(str::to_owned), name.map(str::to_owned), factory)
            }),
            Some((None, Some(String::new()), None))
        );
        let _ = WCS_COVERAGE_NAME_CLASS_ID;
    }
}
