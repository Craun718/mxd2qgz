//! 要素、关联及分组图层的节点构造。

use super::crs::{MapCoordinates, feature_layer_crs};
use super::raster::{image_server_layer_node, raster_node};
use super::source::feature_layer_source;
use super::variant_bool_to_model;
use crate::layers::basemap_layer::BasemapPrefix10_1;
use crate::layers::fdo_graphics_layer::AssociatedLayer10_1;
use crate::layers::layer_list::LayerBodyPrefix10_1;
use crate::model::{Layer, LayerGroup, LayerNode};
use crate::objects::ole_font::StdFontCodePage;
use crate::storage::object_refs::ObjectEntry10_1;
use std::collections::HashMap;

/// 由体前缀构造图层节点（组图层子图层递归共用；仅已确认字段）。
///
/// 返回 `None` 的情况与图层列表条目级填充一致：CompositeGraphicsLayer 无对应
/// 节点类型、FDO 关联槽无前缀等，只保留诊断。
pub(super) fn feature_prefix_node(
    fl: &crate::layers::feature_layer::FeatureLayerPrefix10_1,
    entry_index: usize,
    source_offset: Option<u64>,
    map_coordinates: &mut MapCoordinates,
    code_page: Option<StdFontCodePage>,
    diagnostics: &mut Vec<String>,
) -> Option<LayerNode> {
    let (visible, note) = variant_bool_to_model(fl.visibility_raw, "可见性");
    if let Some(note) = note {
        diagnostics.push(note);
    }
    let source = feature_layer_source(fl, entry_index, diagnostics);
    let crs = feature_layer_crs(fl, map_coordinates, entry_index, diagnostics);
    let (drawing, labeling, style_notes) =
        super::style_projection::project_layer_style_with_code_page(
            &fl.renderer,
            fl.successor.as_ref(),
            code_page,
        );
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

fn basemap_node(
    basemap: &BasemapPrefix10_1,
    entry_index: usize,
    map_coordinates: &mut MapCoordinates,
    code_page: Option<StdFontCodePage>,
    diagnostics: &mut Vec<String>,
    shared_nodes: &[(u32, LayerNode)],
) -> LayerNode {
    let formal_bodies: HashMap<_, _> = basemap
        .sublayer_bodies
        .iter()
        .map(|(key, body)| (key, body))
        .collect();
    let prepared_features: HashMap<_, _> = basemap
        .prepare_feature_bodies
        .iter()
        .map(|(key, body)| (key, body))
        .collect();
    let prepared_maps: HashMap<_, _> = basemap
        .prepare_map_bodies
        .iter()
        .map(|(key, body)| (key, body))
        .collect();
    let mut children = Vec::new();
    // 正式集合决定层级与顺序，准备结果只提供回引所需的图层体。
    for slot in &basemap.sublayers {
        let key = match slot {
            ObjectEntry10_1::NewObject { key, .. } | ObjectEntry10_1::BackReference { key, .. } => {
                key
            }
            ObjectEntry10_1::Null => continue,
        };
        let child = if let Some(body) = formal_bodies.get(key) {
            body_prefix_node(
                body,
                entry_index,
                None,
                map_coordinates,
                code_page,
                diagnostics,
                shared_nodes,
            )
        } else if let Some(body) = prepared_maps.get(key) {
            body_prefix_node(
                body,
                entry_index,
                None,
                map_coordinates,
                code_page,
                diagnostics,
                shared_nodes,
            )
        } else if let Some(feature) = prepared_features.get(key) {
            feature_prefix_node(
                feature,
                entry_index,
                None,
                map_coordinates,
                code_page,
                diagnostics,
            )
        } else if let Some((_, node)) = shared_nodes.iter().find(|(seen, _)| seen == key) {
            // 回引指向共享引用表中更早登记的图层（如同一图层列表的前序条目）：
            // 复用其节点，与图层列表回引条目的处理一致。
            diagnostics.push(format!(
                "条目 {}：底图正式子图层回引（键 {key}）命中共享引用表中已构造的图层\
                 节点，复用该节点",
                entry_index + 1,
            ));
            Some(node.clone())
        } else {
            None
        };
        if let Some(child) = child {
            children.push(child);
        } else {
            diagnostics.push(format!(
                "条目 {}：底图正式子图层键 {key} 无可投影的图层体",
                entry_index + 1,
            ));
        }
    }
    LayerNode::Group(LayerGroup {
        name: basemap.name.clone(),
        visible: basemap.visibility_raw != 0,
        children,
        unknown_fields: Vec::new(),
        degrade_unwritable_children: true,
    })
}

pub(super) fn body_prefix_node(
    prefix: &LayerBodyPrefix10_1,
    entry_index: usize,
    source_offset: Option<u64>,
    map_coordinates: &mut MapCoordinates,
    code_page: Option<StdFontCodePage>,
    diagnostics: &mut Vec<String>,
    shared_nodes: &[(u32, LayerNode)],
) -> Option<LayerNode> {
    match prefix {
        LayerBodyPrefix10_1::TemporalFeatureLayer(layer) => feature_prefix_node(
            &layer.prefix.feature,
            entry_index,
            source_offset,
            map_coordinates,
            code_page,
            diagnostics,
        ),
        LayerBodyPrefix10_1::FeatureLayer(fl) => feature_prefix_node(
            fl,
            entry_index,
            source_offset,
            map_coordinates,
            code_page,
            diagnostics,
        ),
        LayerBodyPrefix10_1::FdoGraphicsLayer(fdo) => match &fdo.associated_layer {
            AssociatedLayer10_1::FeatureLayer(associated) => feature_prefix_node(
                associated,
                entry_index,
                source_offset,
                map_coordinates,
                code_page,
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
            // 组内已构造的子节点按键登记，与外层共享节点一起供回引子条目复用。
            let mut local_nodes: Vec<(u32, LayerNode)> = Vec::new();
            for child in &group.children {
                let (key, node) = match child {
                    crate::layers::group_layer::GroupChildEntry10_1::ParsedNewObject {
                        key,
                        parsed,
                        ..
                    } => (
                        Some(key),
                        body_prefix_node(
                            parsed,
                            entry_index,
                            source_offset,
                            map_coordinates,
                            code_page,
                            diagnostics,
                            shared_nodes,
                        ),
                    ),
                    crate::layers::group_layer::GroupChildEntry10_1::SkippedNewObject {
                        key,
                        parsed: Some(parsed),
                        ..
                    } => (
                        Some(key),
                        body_prefix_node(
                            parsed,
                            entry_index,
                            source_offset,
                            map_coordinates,
                            code_page,
                            diagnostics,
                            shared_nodes,
                        ),
                    ),
                    crate::layers::group_layer::GroupChildEntry10_1::BackReference {
                        key, ..
                    } => {
                        // 回引子条目：先查同组先前子层，再查外层共享节点。
                        let reused = local_nodes
                            .iter()
                            .chain(shared_nodes.iter())
                            .find(|(seen, _)| seen == key)
                            .map(|(_, node)| node.clone());
                        if reused.is_some() {
                            diagnostics.push(format!(
                                "条目 {}：组图层回引子图层（键 {key}）命中已构造的图层节点，\
                                 复用该节点",
                                entry_index + 1,
                            ));
                        }
                        (None, reused)
                    }
                    _ => (None, None),
                };
                if let Some(node) = node {
                    if let Some(key) = key {
                        local_nodes.push((*key, node.clone()));
                    }
                    children.push(node);
                }
            }
            Some(LayerNode::Group(LayerGroup {
                name: group.name.clone(),
                visible,
                children,
                unknown_fields: Vec::new(),
                degrade_unwritable_children: false,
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
        LayerBodyPrefix10_1::BasemapLayer(basemap) => Some(basemap_node(
            basemap,
            entry_index,
            map_coordinates,
            code_page,
            diagnostics,
            shared_nodes,
        )),
        LayerBodyPrefix10_1::NaLayer(_)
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
