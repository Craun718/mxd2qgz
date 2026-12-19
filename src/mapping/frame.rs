//! 从已解析的 Map 对象构造数据框，保留未知范围和诊断。

use super::crs::{MapCoordinates, feature_layer_crs};
use super::diagnostics::{feature_layer_successor_note, push_slot_diagnostics};
use super::layer::body_prefix_node;
use super::raster::{image_server_layer_node, raster_node};
use super::source::feature_layer_source;
use super::variant_bool_to_model;
use crate::layers::fdo_graphics_layer::{AssociatedLayer10_1, ElementCollectionSlot10_1};
use crate::layers::layer_list::{LayerBodyPrefix10_1, LayerEntryObject};
use crate::maps::map_object::{
    MapPrefix10_1, MapSuffix10_1, MapSurroundElement10_1, MapTransformationDirection10_1,
};
use crate::model::{
    CoordinateSystem, DataFrame, Extent, Layer, LayerGroup, LayerNode, UnknownField,
};
use crate::storage::object_refs::ObjectEntry10_1;

pub(crate) fn preserve_maps_tail(maps: &[u8], offset: usize, unknown: &mut Vec<UnknownField>) {
    if let Some(bytes) = maps.get(offset..).filter(|bytes| !bytes.is_empty()) {
        unknown.push(UnknownField {
            stream: "/Maps".to_string(),
            offset: offset as u64,
            bytes: bytes.to_vec(),
        });
    }
}

pub(crate) fn frame_from_body(
    maps: &[u8],
    (prefix, map_crs, map_coordinates): (
        MapPrefix10_1,
        Option<CoordinateSystem>,
        &mut MapCoordinates,
    ),
    suffix: &MapSuffix10_1,
    index: i32,
    count: i32,
    diagnostics: &mut Vec<String>,
) -> (DataFrame, Option<usize>) {
    // —— 图层列表诊断、体前缀模型填充与未知体保留 ——
    let list = &suffix.layer_list;
    diagnostics.push(format!(
        "图层列表候选：声明计数 {}，已消费 {} 个条目（元素为 Map 的图层列表与绘制顺序\
         候选，逐条目见下；样本闭合为辅助观察）",
        list.count,
        list.entries.len()
    ));
    let mut frame_unknown: Vec<UnknownField> = Vec::new();
    let mut children: Vec<LayerNode> = Vec::new();
    // 键 → 已构造节点：回引条目复用同对象节点（原生同一图层对象的再现）。
    let mut parsed_by_key: Vec<(u32, LayerNode)> = Vec::new();
    for entry in &list.entries {
        diagnostics.push(format!(
            "图层条目 {}/{}（offset 0x{:x}）：{}",
            entry.index + 1,
            list.count,
            entry.offset,
            entry.describe()
        ));
        // 体前缀按类分派结果构造图层节点；仅已确认字段进入模型。
        let mut node: Option<LayerNode> = match &entry.parsed {
            Some(LayerBodyPrefix10_1::FeatureLayer(prefix)) => {
                let (visible, note) = variant_bool_to_model(prefix.visibility_raw, "可见性");
                if let Some(note) = note {
                    diagnostics.push(format!("条目 {}：{note}", entry.index + 1));
                }
                feature_layer_successor_note(prefix, entry.index, diagnostics);
                let source = feature_layer_source(prefix, entry.index, diagnostics);
                let crs = feature_layer_crs(prefix, map_coordinates, entry.index, diagnostics);
                Some(LayerNode::Layer(Layer {
                    name: prefix.name.clone(),
                    visible,
                    kind: crate::model::LayerKind::Vector,
                    source,
                    raster_band_sources: Vec::new(),
                    crs,
                    extent: None,
                    unknown_fields: Vec::new(),
                }))
            }
            Some(LayerBodyPrefix10_1::TemporalFeatureLayer(_)) => entry
                .parsed
                .as_ref()
                .and_then(|body| body_prefix_node(body, entry.index, map_coordinates, diagnostics)),
            Some(LayerBodyPrefix10_1::FdoGraphicsLayer(prefix)) => {
                // FDO 注记图层：以关联要素图层（ILayer 槽）的名称/可见性/数
                // 源构造节点；委派注记图层只进诊断（第六轮）。
                match &prefix.associated_layer {
                    AssociatedLayer10_1::FeatureLayer(associated) => {
                        let (visible, note) =
                            variant_bool_to_model(associated.visibility_raw, "可见性");
                        if let Some(note) = note {
                            diagnostics.push(format!("条目 {}：{note}", entry.index + 1));
                        }
                        diagnostics.push(format!(
                            "条目 {}：FDOGraphicsLayer（版本 {}，int32={}，short=0x{:04x}）关\
                             联要素图层前缀已解析；{}",
                            entry.index + 1,
                            prefix.version,
                            prefix.int32_field,
                            prefix.short_field,
                            if prefix.completion().is_some() {
                                "委派 FeatureLayer 和 FDO 后续字段已完整消费".to_string()
                            } else if let Some(tail) = &prefix.fdo_tail {
                                format!("FDO 后续字段在未知内容处停止：{:?}", tail.stop)
                            } else {
                                prefix.stop.describe()
                            }
                        ));
                        feature_layer_successor_note(associated, entry.index, diagnostics);
                        let source = feature_layer_source(associated, entry.index, diagnostics);
                        let crs = feature_layer_crs(
                            associated,
                            map_coordinates,
                            entry.index,
                            diagnostics,
                        );
                        // IElementCollection2 槽（A 轮起 FL 体 TailCompleted 后
                        // 可达）：透传其消费摘要。
                        if let Some(slot) = &prefix.element_collection {
                            let detail = match slot {
                                ElementCollectionSlot10_1::Null => "空标记".to_string(),
                                ElementCollectionSlot10_1::BackReference { key, .. } => {
                                    format!("回引（键 {key}）")
                                }
                                ElementCollectionSlot10_1::ElementCollection(body) => format!(
                                    "ElementCollection 新对象：版本 {}，元素声明 {}、已消费 \
                                     {}（{}）",
                                    body.version,
                                    body.count,
                                    match &body.body {
                                        crate::objects::element_collection::ElementCollectionBody10_1::Interleaved { slots } => slots.len(),
                                        crate::objects::element_collection::ElementCollectionBody10_1::Sequential { elements, .. } => elements.len(),
                                    },
                                    match &body.stop {
                                        Some(stop) => format!("体内停止：{stop:?}"),
                                        None => "体完整消费".to_string(),
                                    }
                                ),
                                ElementCollectionSlot10_1::Unsupported { class_id, key } => format!(
                                    "新对象非 ElementCollection（类 {}，键 {key}）",
                                    crate::storage::class_id_hex(class_id)
                                ),
                            };
                            diagnostics.push(format!(
                                "条目 {}：IElementCollection2 槽：{detail}",
                                entry.index + 1
                            ));
                        }
                        if let Some(delegated) = &prefix.delegated_layer {
                            diagnostics.push(format!(
                                "条目 {}：委派注记图层（无对象头，按 FeatureLayer 字段序）前\
                                 缀：名称 {:?}，第二名称 {:?}；后续流剩余 {} 字节，\
                                 停止状态 {:?}，不构造节点",
                                entry.index + 1,
                                delegated.name,
                                delegated.secondary_name,
                                delegated.remaining_bytes,
                                delegated.stop
                            ));
                        }
                        Some(LayerNode::Layer(Layer {
                            name: associated.name.clone(),
                            visible,
                            kind: crate::model::LayerKind::Vector,
                            source,
                            raster_band_sources: Vec::new(),
                            crs,
                            extent: None,
                            unknown_fields: Vec::new(),
                        }))
                    }
                    other => {
                        let slot = match other {
                            AssociatedLayer10_1::Null => "空标记".to_string(),
                            AssociatedLayer10_1::BackReference { key, .. } => {
                                format!("回引（键 {key}）")
                            }
                            AssociatedLayer10_1::FeatureLayer(_) => unreachable!("上方已匹配"),
                        };
                        diagnostics.push(format!(
                            "条目 {}：FDOGraphicsLayer（版本 {}）关联要素图层槽为 {slot}，无前\
                             缀可填充；委派体与尾段保留未知",
                            entry.index + 1,
                            prefix.version
                        ));
                        None
                    }
                }
            }
            Some(LayerBodyPrefix10_1::GroupLayer(prefix)) => {
                let (visible, note) = match prefix.visibility {
                    Some(raw) => variant_bool_to_model(raw, "可见性"),
                    None => (
                        true,
                        Some(format!(
                            "条目 {}：可见性字段未读取（版本 <2 原生默认可见，或停止于\
                             读取点之前），按可见处理",
                            entry.index + 1
                        )),
                    ),
                };
                if let Some(note) = note {
                    diagnostics.push(note);
                }
                // 子图层递归（第六轮接入）：经类分派解析出前缀的子图层构造
                // 节点（回引子图层暂不在此复用——跨层键到节点的映射未建立）。
                let mut group_children = Vec::new();
                for child in &prefix.children {
                    match child {
                        crate::layers::group_layer::GroupChildEntry10_1::ParsedNewObject {
                            parsed,
                            ..
                        } => {
                            if let Some(node) =
                                body_prefix_node(parsed, entry.index, map_coordinates, diagnostics)
                            {
                                group_children.push(node);
                            }
                        }
                        crate::layers::group_layer::GroupChildEntry10_1::SkippedNewObject {
                            parsed: Some(parsed),
                            ..
                        } => {
                            if let Some(node) =
                                body_prefix_node(parsed, entry.index, map_coordinates, diagnostics)
                            {
                                group_children.push(node);
                            }
                        }
                        _ => {}
                    }
                }
                diagnostics.push(format!(
                    "条目 {}：组图层子图层声明 {} 个，已读取 {} 条，其中 {} 条进入中间模型；{}",
                    entry.index + 1,
                    prefix.child_count,
                    prefix.children.len(),
                    group_children.len(),
                    prefix.stop.describe()
                ));
                Some(LayerNode::Group(LayerGroup {
                    name: prefix.name.clone(),
                    visible,
                    children: group_children,
                    unknown_fields: Vec::new(),
                }))
            }
            Some(LayerBodyPrefix10_1::CompositeGraphicsLayer(prefix)) => {
                diagnostics.push(format!(
                    "条目 {}：CompositeGraphicsLayer（名称 {:?}）为图形层，中间模型\
                     没有对应节点类型，仅保留诊断；其子图层循环见报告",
                    entry.index + 1,
                    prefix.name
                ));
                None
            }
            Some(prefix @ LayerBodyPrefix10_1::ProcessLayer(_)) => {
                body_prefix_node(prefix, entry.index, map_coordinates, diagnostics)
            }
            Some(LayerBodyPrefix10_1::Graphics3d(layer)) => {
                diagnostics.push(format!(
                    "条目 {}：三维图形层 {:?}，已读取 {} 个元素",
                    entry.index + 1,
                    layer.name,
                    layer.elements.len()
                ));
                None
            }
            Some(LayerBodyPrefix10_1::RasterLayer(raster)) => {
                raster_node(raster, entry.index, diagnostics)
            }
            Some(LayerBodyPrefix10_1::WcsLayer(layer)) => {
                if let ObjectEntry10_1::BackReference {
                    class_id: crate::layers::layer_list::RASTER_LAYER_CLASS_ID,
                    key,
                } = layer.raster.entry
                {
                    parsed_by_key
                        .iter()
                        .find(|(seen, _)| *seen == key)
                        .map(|(_, layer)| layer.clone())
                } else {
                    layer
                        .raster
                        .body
                        .as_deref()
                        .and_then(|raster| raster_node(raster, entry.index, diagnostics))
                }
            }
            Some(LayerBodyPrefix10_1::ImageServerLayer(layer)) => Some(image_server_layer_node(
                &layer.prefix,
                entry.index,
                diagnostics,
            )),
            Some(
                LayerBodyPrefix10_1::BasemapLayer(_)
                | LayerBodyPrefix10_1::NaLayer(_)
                | LayerBodyPrefix10_1::WmsMapLayer(_)
                | LayerBodyPrefix10_1::WmsGroupLayer(_)
                | LayerBodyPrefix10_1::WmsLayer(_)
                | LayerBodyPrefix10_1::TerrainLayer(_)
                | LayerBodyPrefix10_1::TinLayer(_)
                | LayerBodyPrefix10_1::NetworkLayer(_)
                | LayerBodyPrefix10_1::TiledLayer(_)
                | LayerBodyPrefix10_1::SchematicLayer(_)
                | LayerBodyPrefix10_1::TopologyLayer(_)
                | LayerBodyPrefix10_1::DimensionLayer(_)
                | LayerBodyPrefix10_1::RasterCatalogLayer(_)
                | LayerBodyPrefix10_1::RasterBasemapLayer(_)
                | LayerBodyPrefix10_1::MosaicLayer(_)
                | LayerBodyPrefix10_1::CadLayer(_),
            ) => None,
            Some(
                LayerBodyPrefix10_1::CadAnnotationLayer(_)
                | LayerBodyPrefix10_1::CoverageAnnotationLayer(_),
            ) => None,
            Some(prefix @ LayerBodyPrefix10_1::CadFeatureLayer(_)) => {
                body_prefix_node(prefix, entry.index, map_coordinates, diagnostics)
            }
            None => None,
        };
        // 回引条目：键命中先前已解析条目时复用同对象节点（原生同一图层对象
        // 的再次引用，样本条目 2 即此形态；未命中时不构造节点，只保留诊断）。
        if let (None, LayerEntryObject::Entry(ObjectEntry10_1::BackReference { key, .. })) =
            (&node, &entry.object)
        {
            if let Some((_, existing)) = parsed_by_key.iter().find(|(seen, _)| seen == key) {
                diagnostics.push(format!(
                    "条目 {}：回引（键 {key}）命中先前已解析对象，复用其图层节点",
                    entry.index + 1
                ));
                node = Some(existing.clone());
            }
        }
        if let Some(node) = node {
            if let Some(LayerBodyPrefix10_1::WcsLayer(wcs)) = &entry.parsed
                && let ObjectEntry10_1::NewObject { key, .. } = wcs.raster.entry
            {
                parsed_by_key.push((key, node.clone()));
            }
            if let LayerEntryObject::Entry(ObjectEntry10_1::NewObject { key, .. }) = &entry.object {
                parsed_by_key.push((*key, node.clone()));
            }
            children.push(node);
        }
        if let Some(range) = &entry.body {
            // 体前缀之后被有界跳过的剩余（或整段未解析体）：字节按条目保留为
            // 数据框未知字段，不解释。
            if range.len > 0 {
                let start = range.offset;
                let end = start
                    .checked_add(range.len)
                    .expect("有界跳过已校验不超过流长度");
                frame_unknown.push(UnknownField {
                    stream: "/Maps".to_string(),
                    offset: start as u64,
                    bytes: maps[start..end].to_vec(),
                });
                diagnostics.push(format!(
                    "条目 {} 的体剩余 {} 字节未解析，保留为数据框未知字段（流内偏移 \
                     0x{start:x} 起）",
                    entry.index + 1,
                    range.len
                ));
            }
        }
    }
    match list.active_index {
        Some(index) => diagnostics.push(format!(
            "活动图层索引原始值 {index}（写侧初值 -1 = 无活动图层候选；0<=idx<count 时\
             指向活动层，语义候选；放报告不放模型）"
        )),
        None => diagnostics.push("活动图层索引未读取：图层列表中途停止（见停止原因）".to_string()),
    }

    // —— 基本图形层 / MapSurround / IEnvelope / 书签槽位诊断 ——
    if let Some(slot) = &suffix.base_graphics_layer {
        diagnostics.push(format!(
            "基本图形层对象（offset 0x{:x}）：{}",
            slot.offset,
            slot.describe()
        ));
    }
    if let Some(parsed) = &suffix.base_graphics_layer_parsed {
        diagnostics.push(format!(
            "基本图形层体前缀（CompositeGraphicsLayer）：名称 {:?}，元素组计数 {}（已消费 \
             {} 组），子图层计数 {}（已消费 {} 条）；{}",
            parsed.name,
            parsed.group_count,
            parsed.element_groups.len(),
            parsed.sublayer_count,
            parsed.sublayers.len(),
            parsed.stop.describe()
        ));
    }
    if let Some(surround_count) = suffix.map_surround_count {
        diagnostics.push(format!(
            "MapSurround 计数 {surround_count}（地图装饰物集合）；已消费 {} 个条目",
            suffix.map_surrounds.len()
        ));
        push_slot_diagnostics(&suffix.map_surrounds, "MapSurround 条目", diagnostics);
        for (index, parsed) in suffix.map_surround_parsed.iter().enumerate() {
            if let Some(MapSurroundElement10_1::Legend(legend)) = parsed {
                diagnostics.push(format!(
                    "MapSurround Legend 条目 {}：主体版本 {}",
                    index + 1,
                    legend.version
                ));
            }
        }
    }
    if let Some(envelope) = &suffix.envelope_object {
        diagnostics.push(format!(
            "IEnvelope 槽位对象（offset 0x{:x}）：{}（空标记按样本消费 16 字节，\
             依据见 map_object 模块文档）",
            envelope.offset,
            envelope.describe()
        ));
    }
    if let Some(parsed) = &suffix.envelope_object_parsed {
        diagnostics.push(format!(
            "IEnvelope 槽位 Envelope 对象体：版本 {}，坐标 [{}, {}, {}, {}]，int32 标志 \
             0x{:08x}；嵌套空间参考：{}；该对象语义（候选：地图全图范围）未闭合，\
             不写入模型",
            parsed.version,
            parsed.coords[0],
            parsed.coords[1],
            parsed.coords[2],
            parsed.coords[3],
            parsed.attribute_flags.unwrap_or(0),
            match &parsed.spatial_reference {
                Some(crate::objects::envelope::SpatialReferenceEntry10_1::Null) =>
                    "空引用标记".to_string(),
                Some(crate::objects::envelope::SpatialReferenceEntry10_1::BackReference {
                    key,
                    ..
                }) => format!("回引（键 {key}）"),
                Some(crate::objects::envelope::SpatialReferenceEntry10_1::Projected {
                    key,
                    ..
                }) => format!("内嵌 PCS（键 {key}）"),
                Some(crate::objects::envelope::SpatialReferenceEntry10_1::Geographic {
                    key,
                    ..
                }) => format!("内嵌 GCS（键 {key}；F 轮三分派）"),
                Some(
                    crate::objects::envelope::SpatialReferenceEntry10_1::UnknownCoordinateSystem {
                        key,
                        ..
                    },
                ) => format!("内嵌未知坐标系（键 {key}；F 轮三分派）"),
                None => "该版本分支无此段".to_string(),
            }
        ));
    }
    if let Some(bookmark_count) = suffix.bookmark_count {
        diagnostics.push(format!(
            "书签计数 {bookmark_count}（空间书签集合）；已消费 {} 个条目",
            suffix.bookmarks.len()
        ));
        push_slot_diagnostics(&suffix.bookmarks, "书签条目", diagnostics);
    }
    if let Some(post) = suffix.post_bookmark {
        diagnostics.push(format!(
            "书签后属性（offset 0x{:x}）：VerboseEvents(+0x19c)={}，\
             ReferenceScale(+0x200)={}，UseSymbolLevels(+0x264)={}，{}计数 {}，首个 short=0x{:04x}",
            post.offset,
            post.short_19c,
            post.double_200,
            post.short_264,
            if prefix.version < 11 {
                "旧表 IName"
            } else {
                "独立表"
            },
            post.standalone_table_count,
            post.leading_short,
        ));
    }

    if !suffix.legacy_table_names.is_empty() {
        diagnostics.push(format!(
            "已读旧表 IName 条目 {} 个",
            suffix.legacy_table_names.len()
        ));
    }

    for (index, (slot, body)) in suffix.standalone_tables.iter().enumerate() {
        diagnostics.push(format!(
            "独立表 {}（offset 0x{:x}）：{}",
            index + 1,
            slot.offset,
            slot.describe(),
        ));
        if let Some(body) = body {
            diagnostics.push(format!("独立表体版本 {}", body.version));
        }
    }

    if let Some(illumination) = suffix.illumination {
        diagnostics.push(format!(
            "IlluminationProps 槽位（offset 0x{:x}）：{}",
            illumination.object.offset,
            illumination.object.describe(),
        ));
    }
    if let Some((offset, values)) = suffix.legacy_illumination {
        diagnostics.push(format!(
            "内联照明（offset 0x{offset:x}，double 位）：{values:x?}"
        ));
    }
    if let Some(fields) = suffix.legacy_illumination_fields {
        diagnostics.push(format!("早期照明后字段（存盘值）：{fields:x?}"));
    }
    if let Some(post) = suffix.post_illumination {
        diagnostics.push(format!(
            "照明后定长字段（offset 0x{:x}，存盘值）：ConserveMemory(+0x1a0)=0x{:04x}，\
             临时值=0x{:04x}，OutputBandSize(+0x1b0)=0x{:08x}，\
             DelayBackgroundDraw(+0x1ac)=0x{:04x}，Expanded(+0x268)=0x{:04x}",
            post.offset,
            post.short_1a0,
            post.discarded_short,
            post.int_1b0,
            post.short_1ac,
            post.short_268,
        ));
    }
    if let Some((geometry, _)) = &suffix.post_illumination_geometry {
        diagnostics.push(format!(
            "照明后 IGeometry 槽位（offset 0x{:x}）：{}",
            geometry.offset,
            geometry.describe(),
        ));
    }
    if let Some((offset, border)) = &suffix.post_illumination_border {
        diagnostics.push(format!(
            "照明后 IBorder 槽位（offset 0x{:x}）：{:?}",
            offset, border,
        ));
    }

    if suffix.post_border_tail.short_308.is_some() {
        let tail = &suffix.post_border_tail;
        diagnostics.push(format!(
            "IBorder 后版本块：short={:?}、{:?}、{:?}、{:?}，double 位={:?}；\
             两个 int32={:?}、{:?}，临时 short={:?}、double 位={:?}；\
             坐标变换计数={:?}，完整对象槽 {} 条",
            tail.short_308,
            tail.short_310,
            tail.short_318,
            tail.short_31a,
            tail.double_bits,
            tail.int_1a4,
            tail.int_1a8,
            tail.temporary_short,
            tail.temporary_double_bits,
            tail.transformation_count,
            tail.transformations
                .iter()
                .filter(|item| item.object.is_some())
                .count()
        ));
        let (mut forward, mut reverse, mut unknown) = (0, 0, 0);
        for item in &tail.transformations {
            match item.direction_on_disk() {
                Some(MapTransformationDirection10_1::Forward) => forward += 1,
                Some(MapTransformationDirection10_1::Reverse) => reverse += 1,
                Some(MapTransformationDirection10_1::Unknown(_)) => unknown += 1,
                None => {}
            }
        }
        if forward + reverse + unknown > 0 {
            diagnostics.push(format!(
                "坐标变换存盘方向：正向 {forward} 条、反向 {reverse} 条、未知 {unknown} 条"
            ));
        }
    }

    if let Some(value) = suffix.post_border_tail.post_transform_double_bits {
        let tail = &suffix.post_border_tail;
        diagnostics.push(format!(
            "变换循环后：double 位={value:?}，short={:?}，背景槽={:?}，后续空对象槽={:?}",
            tail.post_transform_short,
            tail.post_transform_background,
            tail.post_transform_null_object
        ));
    }

    if let Some((slot, body)) = &suffix.post_border_tail.post_transform_overposter {
        diagnostics.push(format!(
            "BasicOverposterProperties（offset 0x{:x}）：{}，版本 {}，颜色槽 {:?}",
            slot.offset,
            slot.describe(),
            body.version,
            body.color
        ));
    }

    let tail = &suffix.post_border_tail;
    if tail.short_32a.is_some() {
        diagnostics.push(format!(
            "后续版本字段：short={:?}，double 位={:?}，short={:?}；IEnvelope 槽={:?}，double 位={:?}、{:?}，int32={:?}",
            tail.short_32a, tail.double_320_bits, tail.short_328,
            tail.scale_envelopes, tail.scale_double_2b8_bits, tail.scale_double_2d8_bits, tail.scale_ints
        ));
    }
    if tail.masking_version.is_some() {
        diagnostics.push(format!(
            "Map LayerMasking：版本={:?}，计数={:?}，已读条目={:?}，UseMasking 原始位={:?}",
            tail.masking_version,
            tail.masking_count,
            tail.masking_entries.as_ref().map(Vec::len),
            tail.masking_empty_short
        ));
    }

    if tail.post_masking.is_some() || !tail.layer_masking.is_empty() {
        diagnostics.push(format!(
            "Map 逐图层遮罩循环：已读 {} 条记录",
            tail.layer_masking.len()
        ));
    }

    if let Some(reason) = &tail.layer_masking_stop {
        diagnostics.push(format!("Map 逐图层遮罩停止：{reason}"));
    }

    for (key, record) in &tail.layer_masking {
        diagnostics.push(format!(
            "图层键 {key} 的 UseMasking 原始位为 0x{:04x}",
            record.use_masking_raw()
        ));
    }

    if let Some(fields) = &tail.post_masking {
        diagnostics.push(format!(
            "逐图层遮罩后的 IsFramed 原始位={:?}，+0x398 字符串偏移={:?}，+0x3a0 short={:?}，+0x15d 字节={:?}",
            fields.is_framed_bits,
            fields.string_398.as_ref().map(|(offset, _)| offset),
            fields.short_3a0,
            fields.byte_15d,
        ));
    }

    if let Some(collections) = &tail.persist_collections {
        diagnostics.push(format!(
            "Map 版本 33 集合：声明 {}，已读 {}，后续 LONG={:?}，停止={:?}",
            collections.count,
            collections.collection.len(),
            collections.long_value,
            collections.stop
        ));
    }

    if let Some(late) = &tail.late_tail {
        let stop = late.stop.as_deref().unwrap_or("已消费至对象终点");
        diagnostics.push(format!(
            "Map 版本 34 起的字段：已读 {} 项；{stop}",
            late.fields.len()
        ));
    }

    // —— 显示范围（WKSEnvelope，到达时才写入模型）——
    let extent = suffix.extent.map(|wks| Extent {
        xmin: wks.xmin,
        ymin: wks.ymin,
        xmax: wks.xmax,
        ymax: wks.ymax,
    });
    match (&suffix.extent, &suffix.raw_int32_pair) {
        (Some(wks), Some((first, second))) => diagnostics.push(format!(
            "显示范围（WKSEnvelope，offset 0x{:x}，字段序 [XMin,YMin,XMax,YMax] 写方向\
             确定）：xmin={} ymin={} xmax={} ymax={}；其后两个 int32 原样（{first}, \
             {second}），用途未定性，不写入模型",
            suffix.extent_offset.unwrap_or_default(),
            wks.xmin,
            wks.ymin,
            wks.xmax,
            wks.ymax
        )),
        _ => diagnostics.push(format!(
            "显示范围未到达，extent 保留为 None：{}",
            suffix.stop.describe()
        )),
    }

    // —— 停止点与尾部未知区 ——
    let stop_offset = maps.len() - suffix.remaining_bytes;
    let complete = suffix.stop == crate::maps::map_object::MapSuffixStop::Complete;
    if complete {
        diagnostics.push(format!("Map 对象体完整消费至 /Maps:0x{stop_offset:x}"));
    } else {
        diagnostics.push(format!(
            "后缀读取停止：{}；其后 {} 字节保留为数据框未知尾部（流内偏移 0x{stop_offset:x} 起），不解释",
            suffix.stop.describe(), suffix.remaining_bytes
        ));
        preserve_maps_tail(maps, stop_offset, &mut frame_unknown);
        if let remaining_count @ 1.. = count - index - 1 {
            diagnostics.push(format!(
                "其余 {remaining_count} 个数据框对象未解析：对象循环边界未闭合，对象体无外部长度字段，不跳过未知对象"
            ));
        }
    }
    if children.is_empty() {
        diagnostics.push(
            "图层树保持空（children=[]）：无经类分派解析出体前缀的图层条目，未解析\
             条目不构造 LayerNode"
                .to_string(),
        );
    } else {
        diagnostics.push(format!(
            "图层树已按条目顺序填充 {} 个节点：节点仅含各体前缀读取器的已确认字段\
             （FeatureLayer/FDOGraphicsLayer 名称/可见性/数据源链（要素类名 + 工作空间路\
             径）、GroupLayer 名称/可见性/子图层递归），其余字段保留为空或未知",
            children.len()
        ));
    }

    let frame = DataFrame {
        name: prefix.name,
        secondary_name: Some(prefix.secondary_name),
        children,
        crs: map_crs,
        extent,
        unknown_fields: frame_unknown,
    };
    (frame, complete.then_some(stop_offset))
}
