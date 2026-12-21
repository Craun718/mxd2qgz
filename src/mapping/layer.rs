//! 要素、关联及分组图层的节点构造。

use super::crs::{MapCoordinates, feature_layer_crs};
use super::raster::{image_server_layer_node, raster_node};
use super::source::feature_layer_source;
use super::variant_bool_to_model;
use crate::layers::fdo_graphics_layer::AssociatedLayer10_1;
use crate::layers::layer_list::LayerBodyPrefix10_1;
use crate::model::{Layer, LayerGroup, LayerNode};

/// 由体前缀构造图层节点（组图层子图层递归共用；仅已确认字段）。
///
/// 返回 `None` 的情况与图层列表条目级填充一致：CompositeGraphicsLayer 无对应
/// 节点类型、FDO 关联槽无前缀等，只保留诊断。
pub(super) fn feature_prefix_node(
    fl: &crate::layers::feature_layer::FeatureLayerPrefix10_1,
    entry_index: usize,
    source_offset: Option<u64>,
    map_coordinates: &mut MapCoordinates,
    diagnostics: &mut Vec<String>,
) -> Option<LayerNode> {
    let (visible, note) = variant_bool_to_model(fl.visibility_raw, "可见性");
    if let Some(note) = note {
        diagnostics.push(note);
    }
    let source = feature_layer_source(fl, entry_index, diagnostics);
    let crs = feature_layer_crs(fl, map_coordinates, entry_index, diagnostics);
    let (drawing, labeling, style_notes) =
        crate::mapping::style_projection::project_layer_style(&fl.renderer, fl.successor.as_ref());
    for note in style_notes {
        diagnostics.push(format!("条目 {}：样式投影：{note}", entry_index + 1));
    }
    if let Some(drawing) = &drawing {
        diagnostics.push(format!(
            "条目 {}：绘制描述已投影到中间模型：{}",
            entry_index + 1,
            describe_renderer(&drawing.renderer)
        ));
    }
    if let Some(labeling) = &labeling {
        diagnostics.push(format!(
            "条目 {}：标注配置已投影到中间模型：图层开关 {}，标注类 {} 个",
            entry_index + 1,
            labeling.enabled,
            labeling.classes.len()
        ));
    }
    Some(LayerNode::Layer(Layer {
        name: fl.name.clone(),
        source_offset,
        visible,
        kind: crate::model::LayerKind::Vector,
        source,
        raster_band_sources: Vec::new(),
        drawing,
        raster_drawing: None,
        labeling,
        crs,
        extent: None,
        unknown_fields: Vec::new(),
    }))
}

fn describe_renderer(renderer: &crate::model::Renderer) -> String {
    use crate::model::Renderer;
    match renderer {
        Renderer::SingleSymbol { symbol } => format!("单一符号（{} 层）", symbol.layers.len()),
        Renderer::UniqueValues {
            fields, classes, ..
        } => {
            format!("唯一值（字段 {:?}，{} 类）", fields, classes.len())
        }
        Renderer::ClassBreaks { field, breaks, .. } => {
            format!("分级（字段 {field:?}，{} 级）", breaks.len())
        }
    }
}

pub(super) fn body_prefix_node(
    prefix: &LayerBodyPrefix10_1,
    entry_index: usize,
    source_offset: Option<u64>,
    map_coordinates: &mut MapCoordinates,
    diagnostics: &mut Vec<String>,
) -> Option<LayerNode> {
    match prefix {
        LayerBodyPrefix10_1::TemporalFeatureLayer(layer) => feature_prefix_node(
            &layer.prefix.feature,
            entry_index,
            source_offset,
            map_coordinates,
            diagnostics,
        ),
        LayerBodyPrefix10_1::FeatureLayer(fl) => {
            feature_prefix_node(fl, entry_index, source_offset, map_coordinates, diagnostics)
        }
        LayerBodyPrefix10_1::FdoGraphicsLayer(fdo) => match &fdo.associated_layer {
            AssociatedLayer10_1::FeatureLayer(associated) => feature_prefix_node(
                associated,
                entry_index,
                source_offset,
                map_coordinates,
                diagnostics,
            ),
            _ => None,
        },
        LayerBodyPrefix10_1::GroupLayer(_) | LayerBodyPrefix10_1::ProcessLayer(_) => {
            let group = match prefix {
                LayerBodyPrefix10_1::GroupLayer(group) => group.as_ref(),
                LayerBodyPrefix10_1::ProcessLayer(body) => &body.group,
                _ => unreachable!(),
            };
            let (visible, note) = match group.visibility {
                Some(raw) => variant_bool_to_model(raw, "可见性"),
                None => (true, None),
            };
            if let Some(note) = note {
                diagnostics.push(note);
            }
            let mut children = Vec::new();
            for child in &group.children {
                match child {
                    crate::layers::group_layer::GroupChildEntry10_1::ParsedNewObject {
                        parsed,
                        ..
                    } => {
                        if let Some(node) = body_prefix_node(
                            parsed,
                            entry_index,
                            source_offset,
                            map_coordinates,
                            diagnostics,
                        ) {
                            children.push(node);
                        }
                    }
                    crate::layers::group_layer::GroupChildEntry10_1::SkippedNewObject {
                        parsed: Some(parsed),
                        ..
                    } => {
                        if let Some(node) = body_prefix_node(
                            parsed,
                            entry_index,
                            source_offset,
                            map_coordinates,
                            diagnostics,
                        ) {
                            children.push(node);
                        }
                    }
                    _ => {}
                }
            }
            Some(LayerNode::Group(LayerGroup {
                name: group.name.clone(),
                visible,
                children,
                unknown_fields: Vec::new(),
            }))
        }
        LayerBodyPrefix10_1::RasterLayer(raster) => {
            raster_node(raster, entry_index, source_offset, diagnostics)
        }
        LayerBodyPrefix10_1::WcsLayer(layer) => layer
            .raster
            .body
            .as_deref()
            .and_then(|raster| raster_node(raster, entry_index, source_offset, diagnostics)),
        LayerBodyPrefix10_1::ImageServerLayer(layer) => Some(image_server_layer_node(
            &layer.prefix,
            entry_index,
            source_offset,
            diagnostics,
        )),
        LayerBodyPrefix10_1::BasemapLayer(_)
        | LayerBodyPrefix10_1::NaLayer(_)
        | LayerBodyPrefix10_1::WmsMapLayer(_)
        | LayerBodyPrefix10_1::WmsGroupLayer(_)
        | LayerBodyPrefix10_1::WmsLayer(_)
        | LayerBodyPrefix10_1::TerrainLayer(_)
        | LayerBodyPrefix10_1::TinLayer(_)
        | LayerBodyPrefix10_1::NetworkLayer(_) => None,
        LayerBodyPrefix10_1::CadAnnotationLayer(_)
        | LayerBodyPrefix10_1::CoverageAnnotationLayer(_) => {
            diagnostics.push(format!(
                "条目 {}：已读取注记图层 {:?}",
                entry_index + 1,
                prefix.layer_name()
            ));
            None
        }
        LayerBodyPrefix10_1::CadLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取 CAD 绘图图层 {:?}",
                entry_index + 1,
                layer.name
            ));
            None
        }
        LayerBodyPrefix10_1::CadFeatureLayer(layer) => {
            let base = layer.feature.as_ref()?;
            let (visible, note) = variant_bool_to_model(base.visibility_raw, "可见性");
            if let Some(note) = note {
                diagnostics.push(note);
            }
            let crs = feature_layer_crs(base, map_coordinates, entry_index, diagnostics);
            Some(LayerNode::Layer(Layer {
                name: base.name.clone(),
                source_offset,
                visible,
                kind: crate::model::LayerKind::Vector,
                source: None,
                raster_band_sources: Vec::new(),
                drawing: None,
                raster_drawing: None,
                labeling: None,
                crs,
                extent: None,
                unknown_fields: Vec::new(),
            }))
        }
        LayerBodyPrefix10_1::MosaicLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取镶嵌图层 v{}",
                entry_index + 1,
                layer.version
            ));
            None
        }
        LayerBodyPrefix10_1::RasterBasemapLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取栅格底图图层 {:?}",
                entry_index + 1,
                layer.name
            ));
            None
        }
        LayerBodyPrefix10_1::SchematicLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取示意图图层 {:?}",
                entry_index + 1,
                layer.name
            ));
            None
        }
        LayerBodyPrefix10_1::TopologyLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取拓扑图层 {:?}",
                entry_index + 1,
                layer.name
            ));
            None
        }
        LayerBodyPrefix10_1::DimensionLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取尺寸标注图层 {:?}",
                entry_index + 1,
                layer.feature.name
            ));
            None
        }
        LayerBodyPrefix10_1::RasterCatalogLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取栅格目录图层 {:?}",
                entry_index + 1,
                layer.feature.name
            ));
            None
        }
        LayerBodyPrefix10_1::TiledLayer(layer) => {
            diagnostics.push(format!(
                "条目 {}：已读取瓦片图层 {:?}",
                entry_index + 1,
                layer.name()
            ));
            None
        }
        LayerBodyPrefix10_1::Graphics3d(layer) => {
            diagnostics.push(format!(
                "条目 {}：三维图形层 {:?}，已读取 {} 个元素",
                entry_index + 1,
                layer.name,
                layer.elements.len()
            ));
            None
        }
        LayerBodyPrefix10_1::CompositeGraphicsLayer(cgl) => {
            diagnostics.push(format!(
                "条目 {}：CompositeGraphicsLayer（名称 {:?}）为图形层，中间模型没有对应\
                 节点类型，仅保留诊断",
                entry_index + 1,
                cgl.name
            ));
            None
        }
    }
}
