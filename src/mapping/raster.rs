//! 影像服务、栅格图层及波段数据源映射。

use super::variant_bool_to_model;
use crate::model::{DataSource, Layer, LayerNode};
use crate::storage::object_refs::ObjectEntry10_1;

/// RasterLayer 的名称和可见性均经 10.1 ILayer 虚表和 Load 的完整对象偏移对位。
pub(super) fn image_server_layer_node(
    prefix: &crate::layers::image_server_layer::ImageServerLayerPrefix10_1,
    entry_index: usize,
    diagnostics: &mut Vec<String>,
) -> LayerNode {
    let (visible, note) = variant_bool_to_model(prefix.visible_raw as u16, "可见性");
    if let Some(note) = note {
        diagnostics.push(format!("条目 {}：{note}", entry_index + 1));
    }
    LayerNode::Layer(Layer {
        name: prefix.name.clone(),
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
    let (path, connection, workspace_factory) = dataset
        .and_then(RasterDatasetNameEntryBody10_1::dataset_name_body)
        .map(|name| {
            (
                name.workspace_path(),
                name.dataset_name(),
                name.workspace_factory_class_id(),
            )
        })
        .or_else(|| {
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
