//! 将 ArcMap 10.1 `/Maps` 数据流的已确认前缀与后缀解析为中间模型。
//!
//! 本模块是显式 10.1 读取器与 [`crate::model`] 中间模型的接线层，仅调用
//! 以下已确认读取器，不新增任何字段解释：
//!
//! - [`crate::maps::maps_stream::read_root_prefix_10_1`]：4 字节有符号数量、首个
//!   对象头、循环后的 4 字节尾部原始值（证据：`docs/arcmap-10.1-object-body.md`）；
//! - [`crate::storage::object_stream::read_header_10_1`]：Map 对象头；
//! - [`crate::maps::map_object::read_map_prefix_10_1`]：Map 对象体已确认前缀
//!   （架构版本 short、双名称字符串、嵌套空间参考对象）；
//! - [`crate::objects::spatial_reference::read_projected_coordinate_system_10_1`]：
//!   ProjectedCoordinateSystem 对象体（经 Map 前缀读取器内部调用）；
//! - [`crate::maps::map_object::read_map_suffix_10_1`]：Map 对象体后缀序列
//!   （图层列表 → 基本图形层 → MapSurround 循环 → WKSEnvelope → 两个
//!   int32 → IEnvelope → 书签循环，到书签循环为止，其后保留为未知尾部；
//!   内部经 [`crate::layers::layer_list::read_layer_list_10_1`] 读取图层列表）。
//!
//! 模型填充规则（仅已确认字段）：
//!
//! - 数据框名称与第二名称 → [`DataFrame`](crate::model::DataFrame) 的
//!   `name` 与 `secondary_name`；
//! - 嵌套 PCS 的 ASCII WKT → [`CoordinateSystem`](crate::model::CoordinateSystem)
//!   的 `definition`（域字符串、垂向标志、精度标志与 double 已解析但语义
//!   未确认，不写入模型，仅在诊断中说明）；
//! - WKSEnvelope 到达时 → `DataFrame.extent`（`[XMin,YMin,XMax,YMax]`，
//!   写方向确定）；未到达时保留 `None` 并在诊断中说明原因；
//! - 图层条目经 [`crate::layers::layer_list`] 的类分派解析出体前缀时构造
//!   [`LayerNode`](crate::model::LayerNode)（FeatureLayer → 名称/第二名称/
//!   可见性/数据源链；FDOGraphicsLayer → 以其关联要素图层的名称/可见性/
//!   数据源构造节点（第六轮），委派注记图层只进诊断；GroupLayer → 名称/
//!   可见性与经类分派递归的子图层节点），按条目顺序进入 `children`（绘制
//!   顺序候选）；回引条目命中先前已解析键时复用同对象节点。数据源链
//!   （FeatureClassName → WorkspaceName，GdbCore.dll 两个 Load 已闭合，第
//!   六轮）填充 `connection`（要素类名）与 `path`（工作空间路径，语义候选）；
//!   CompositeGraphicsLayer 图形层、未解析体与解析失败的条目不构造节点，
//!   体剩余/整段未解析体按条目保留为数据框未知字段，停止点之后的全部字节
//!   保留为尾部未知字段；
//! - 活动图层索引与各对象槽位只进诊断与报告
//!   （[`MapsParseReport10_1::layer_list`]）；
//! - 工程名称、未闭合的数据框对象与根尾部值之后的字段保留为
//!   [`UnknownField`](crate::model::UnknownField) 或空字段。
//!
//! 仅当当前 Map 对象体到达已确认的结束位置时，才循序读下一对象头。整个根
//! 循环完成后读出实际根尾值；正数量时，根前缀在首对象头后试读的 4 字节属于
//! 对象体，不解释为根尾。未知对象没有通用长度，不跳过。
//!
//! 解析失败（根前缀错误、首对象非 Map、已确认前缀或后缀内的截断与非法值）
//! 返回明确错误且不返回部分模型；后缀在结构停止点（标志 1 新对象体、未接入
//! 读取器的新对象体、书签循环之后的未闭合区）的输出是成功返回 + 未知尾部。
//! 解析结果与诊断都是候选观察：单元测试仅验证代码自身契约，解析规则未在
//! ArcMap 10.1 或 QGIS 中人工目视验证；通过解析不代表 MXD 格式已验证。

use crate::layers::layer_list::LayerList10_1;
use crate::mapping::{
    MapCoordinates, cache_map_envelope_crs, frame_from_body, layout_projection::FrameLookup,
    preserve_maps_tail, resolve_map_crs,
};
use crate::maps::map_object::{
    MAP_CLASS_ID, MapPrefix10_1, MapSuffix10_1, read_map_prefix_object_stream_10_1,
    read_map_suffix_10_1,
};
use crate::maps::maps_stream::read_root_prefix_10_1;
use crate::maps::page_layout_prefix::{PageLayoutElements10_1, read_page_layout_elements_10_1};
use crate::model::{CoordinateSystem, DataFrame, Extent, Map, UnknownField};
use crate::objects::ole_font::StdFontCodePage;
use crate::storage::document_metadata::DocumentMetadata10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::storage::object_stream::ObjectHeader;
use crate::stream::reader::Reader;
use crate::version::mxd_version::MxdVersionReport;
use std::io::{self, ErrorKind};

/// 数据框数量限额：进入对象循环前拒绝超过该值的数量，避免按异常数量申请解析工作。
pub const MAX_MAP_COUNT: u32 = 1024;

/// 单字段资源限额：约束名称字符串声明长度，并原样转发给嵌套 PCS 对象体
/// （约束 WKT 与域字符串长度），在任何读取与分配之前检查。
pub const MAX_FIELD_BYTES: usize = 1 << 20;

/// `/Maps` 已确认前缀与后缀的解析报告。
#[derive(Debug, Clone, PartialEq)]
pub struct MapsParseReport10_1 {
    /// 填充了已确认字段的中间模型；未确认字段保留为未知或空值。
    pub map: Map,
    /// 根前缀的有符号数量原始值（写侧为数据框个数）。
    pub count: i32,
    /// 根前缀读取器在首对象头之后读取的 4 字节原始位模式。
    ///
    /// 仅数量为 0（空循环）时它才是循环尾部值；数量为正时按写侧证据该位置
    /// 属于首对象体，本模块不解释，字段仅保留位模式供诊断。
    pub tail_raw: u32,
    /// 仅在对象循环完整消费后确认的根尾值（流内偏移、原始位模式）。
    pub confirmed_tail: Option<(usize, u32)>,
    /// 首个数据框的图层列表解析结果（含条目、活动图层索引与停止信息）。
    ///
    /// 活动图层索引按约定放报告不放模型。仅存在被解析的 Map 对象时为
    /// `Some`（数量为 0 或首对象头为空标记时为 `None`）。
    pub layer_list: Option<LayerList10_1>,
    /// 按相同 ObjectStream 键表解出的页面元素；尚未识别的后段保存在工程未知字段中。
    pub page_layout: Option<PageLayoutElements10_1>,
    /// `/Version` 识别候选的摘要行。
    ///
    /// `/Maps` 解析不读取其他数据流，本字段由调用方（`parse` 命令）按需
    /// 填充，库内解析路径保持为空；每行都是候选观察，未经目标软件验证。
    pub version_candidates: Vec<String>,
    /// 逐条诊断：已确认与未确认内容的边界、未知字节数及未验证声明。
    pub diagnostics: Vec<String>,
}

/// 用默认限额（[`MAX_MAP_COUNT`]、[`MAX_FIELD_BYTES`]）解析 `/Maps` 完整字节。
///
/// 输入须是 OLE `/Maps` 数据流的完整字节；解析失败返回明确错误且不返回
/// 部分模型。这是显式 10.1 解析路径，不识别 MXD 版本（版本候选请配合
/// `version` 命令或 [`crate::version::mxd_version::identify_version`] 使用）。
pub fn parse_maps_10_1(maps: &[u8]) -> io::Result<MapsParseReport10_1> {
    parse_maps_10_1_with_limits(maps, MAX_MAP_COUNT, MAX_FIELD_BYTES)
}

/// 以调用者提供的限额解析 `/Maps` 完整字节；限额语义见各常量文档。
pub fn parse_maps_10_1_with_limits(
    maps: &[u8],
    max_count: u32,
    max_bytes: usize,
) -> io::Result<MapsParseReport10_1> {
    parse_mxd_streams_10_1_with_limits(maps, None, None, max_count, max_bytes)
}

/// 在 /Maps 的根尾得到确认之后，从同一会话继续识别 /PageLayout 中的元素。
/// 布局缺失或读到未知字段，不改变 /Maps 的读取结果。
pub fn parse_mxd_streams_10_1(
    maps: &[u8],
    page_layout: Option<&[u8]>,
) -> io::Result<MapsParseReport10_1> {
    parse_mxd_streams_10_1_with_version(maps, page_layout, None)
}

/// 同时提供 /Version 的识别结果，供 /PageLayout 中与旧保存索引绑定的打印设置使用。
pub fn parse_mxd_streams_10_1_with_version(
    maps: &[u8],
    page_layout: Option<&[u8]>,
    version: Option<&MxdVersionReport>,
) -> io::Result<MapsParseReport10_1> {
    parse_mxd_streams_10_1_with_limits(maps, page_layout, version, MAX_MAP_COUNT, MAX_FIELD_BYTES)
}

/// 解析共享引用表的 Maps 和 PageLayout，使用调用方指定的数量与字段大小限额。
pub fn parse_mxd_streams_10_1_with_limits(
    maps: &[u8],
    page_layout: Option<&[u8]>,
    version: Option<&MxdVersionReport>,
    max_count: u32,
    max_bytes: usize,
) -> io::Result<MapsParseReport10_1> {
    parse_mxd_streams(maps, page_layout, version, max_count, max_bytes, None, None)
}

/// 在投影标注与布局文本时，按调用方确认的保存端代码页读取 StdFont 名称。
/// 不提供代码页时，名称沿用 UTF-8 校验。
pub fn parse_mxd_streams_10_1_with_std_font_code_page(
    maps: &[u8],
    page_layout: Option<&[u8]>,
    version: Option<&MxdVersionReport>,
    code_page: Option<StdFontCodePage>,
) -> io::Result<MapsParseReport10_1> {
    parse_mxd_streams(
        maps,
        page_layout,
        version,
        MAX_MAP_COUNT,
        MAX_FIELD_BYTES,
        code_page,
        None,
    )
}

/// 在代码页之外再提供 `/Metadata` 的已解析结果，供布局中的
/// `type="document"` 动态文本求值静态文档属性。
///
/// 传 `None` 时与 [`parse_mxd_streams_10_1_with_std_font_code_page`] 行为一致：
/// document 标签保留原文并记录说明。元数据由调用方负责容错读取，损坏或缺失
/// 不应使原本可转换的工程失败。
pub fn parse_mxd_streams_10_1_with_std_font_code_page_and_metadata(
    maps: &[u8],
    page_layout: Option<&[u8]>,
    version: Option<&MxdVersionReport>,
    code_page: Option<StdFontCodePage>,
    metadata: Option<&DocumentMetadata10_1>,
) -> io::Result<MapsParseReport10_1> {
    parse_mxd_streams(
        maps,
        page_layout,
        version,
        MAX_MAP_COUNT,
        MAX_FIELD_BYTES,
        code_page,
        metadata,
    )
}

fn parse_mxd_streams(
    maps: &[u8],
    page_layout: Option<&[u8]>,
    version: Option<&MxdVersionReport>,
    max_count: u32,
    max_bytes: usize,
    code_page: Option<StdFontCodePage>,
    metadata: Option<&DocumentMetadata10_1>,
) -> io::Result<MapsParseReport10_1> {
    let mut diagnostics = Vec::new();
    let mut reader = Reader::new(maps);
    let root = read_root_prefix_10_1(&mut reader, max_count)?;

    diagnostics.push(format!(
        "数量候选 {}：写侧该值为文档的数据框（Map 对象）个数",
        root.count
    ));

    let mut frames: Vec<DataFrame> = Vec::new();
    let mut map_unknown: Vec<UnknownField> = Vec::new();
    let mut report_layer_list: Option<LayerList10_1> = None;
    let mut confirmed_tail = None;
    let mut refs = RefTable10_1::new();
    let mut map_indices = std::collections::HashMap::<u32, (usize, usize)>::new();
    let mut nested_maps = std::collections::HashMap::new();
    let mut map_coordinates = MapCoordinates::new();

    if root.count == 0 {
        // 空循环：此处的 4 字节才是读侧循环结束后无条件读取的尾部值。
        diagnostics.push(format!(
            "循环尾部值原始位模式 0x{:08x}（写侧 0/1 语义属证据性解读，本模块不解释）",
            root.tail_raw
        ));
        let consumed = reader.position();
        confirmed_tail = Some((consumed - 4, root.tail_raw));
        if root.remaining_bytes > 0 {
            map_unknown.push(UnknownField {
                stream: "/Maps".to_string(),
                offset: consumed as u64,
                bytes: maps[consumed..].to_vec(),
            });
            diagnostics.push(format!(
                "尾部值之后保留 {} 字节未知数据（流内偏移 0x{consumed:x} 起），不解释",
                root.remaining_bytes
            ));
        }
    } else {
        let first_header = root
            .first_header
            .expect("正数量时根前缀读取器必返回首对象头");
        match first_header {
            ObjectHeader::Null => {
                // 全零对象头：没有类标识可解析，其后字节（含根前缀读取器在
                // 空头后读取的 4 字节）全部保留为未知，不猜测空头的语义。
                diagnostics.push(
                    "首对象头为全零空引用标记：无类标识可解析，其后字节保留为未知".to_string(),
                );
                let consumed = reader.position() - 4;
                if consumed < maps.len() {
                    map_unknown.push(UnknownField {
                        stream: "/Maps".to_string(),
                        offset: consumed as u64,
                        bytes: maps[consumed..].to_vec(),
                    });
                }
            }
            ObjectHeader::Object { class_id, key: _ } if class_id == MAP_CLASS_ID => {
                let mut reference_copy_budget = maps.len();
                let mut objects = Reader::new(maps).reposition_to(4);
                let mut complete = true;
                for index in 0..root.count {
                    let entry_offset = objects.position();
                    let entry = read_object_entry_10_1(&mut objects, &mut refs);
                    match entry {
                        Ok(ObjectEntry10_1::NewObject { class_id, key })
                            if class_id == MAP_CLASS_ID =>
                        {
                            refs.mark_map(key);
                            let body = parse_frame(
                                maps,
                                objects.position(),
                                index,
                                root.count,
                                &mut diagnostics,
                                max_bytes,
                                code_page,
                                (&mut refs, &mut map_coordinates),
                            );
                            let (frame, suffix, end) = match body {
                                Ok(result) => result,
                                Err(error) if index == 0 => return Err(error),
                                Err(error) => {
                                    diagnostics.push(format!(
                                        "数据框体读取失败（0x{entry_offset:x}）：{error}"
                                    ));
                                    preserve_maps_tail(maps, entry_offset, &mut map_unknown);
                                    complete = false;
                                    break;
                                }
                            };
                            if let Some(end) = end {
                                map_indices.insert(key, (frames.len(), end - entry_offset));
                            }
                            frames.push(frame);
                            if let Some(mut suffix) = suffix {
                                collect_nested_maps(
                                    &mut suffix,
                                    &mut nested_maps,
                                    &mut map_coordinates,
                                    maps.len(),
                                );
                                if index == 0 {
                                    report_layer_list = Some(suffix.layer_list);
                                }
                            }
                            let Some(end) = end else {
                                complete = false;
                                break;
                            };
                            objects = objects.reposition_to(end);
                        }
                        Ok(ObjectEntry10_1::BackReference { class_id, key })
                            if class_id == MAP_CLASS_ID && map_indices.contains_key(&key) =>
                        {
                            let (original, len) = map_indices[&key];
                            // 模型持有独立节点；限制大对象的重复回引复制量。
                            let Some(remaining) = reference_copy_budget.checked_sub(len) else {
                                diagnostics.push(format!(
                                    "数据框回引复制超过输入长度限额：0x{entry_offset:x}"
                                ));
                                preserve_maps_tail(maps, entry_offset, &mut map_unknown);
                                complete = false;
                                break;
                            };
                            reference_copy_budget = remaining;
                            frames.push(frames[original].clone());
                            diagnostics.push(format!(
                                "数据框 {}/{}：回引键 {key}",
                                index + 1,
                                root.count
                            ));
                        }
                        Ok(ObjectEntry10_1::BackReference {
                            class_id: MAP_CLASS_ID,
                            key,
                        }) if nested_maps.contains_key(&key) => {
                            let (body, len) = nested_maps.remove(&key).unwrap();
                            let (prefix, suffix) = *body;
                            let crs = resolve_map_crs(&prefix, &mut map_coordinates);
                            let (frame, _) = frame_from_body(
                                maps,
                                (prefix, crs, &mut map_coordinates),
                                &suffix,
                                index,
                                root.count,
                                code_page,
                                &mut diagnostics,
                            );
                            refs.mark_map(key);
                            map_indices.insert(key, (frames.len(), len));
                            frames.push(frame);
                            diagnostics.push(format!(
                                "数据框 {}/{}：回引内嵌 Map 键 {key}",
                                index + 1,
                                root.count
                            ));
                        }
                        _ => {
                            diagnostics.push(format!(
                                "未支持的数据框对象或无法确认的回引：0x{entry_offset:x}"
                            ));
                            preserve_maps_tail(maps, entry_offset, &mut map_unknown);
                            complete = false;
                            break;
                        }
                    }
                }
                if complete {
                    let offset = objects.position();
                    if let Ok(raw) = objects.read_u32_le() {
                        confirmed_tail = Some((offset, raw));
                        diagnostics.push(format!(
                            "循环尾部值原始位模式 0x{raw:08x}（流内偏移 0x{offset:x}）"
                        ));
                    } else {
                        diagnostics
                            .push(format!("数据框对象循环完成，但根尾值在 0x{offset:x} 截断"));
                    }
                    preserve_maps_tail(maps, objects.position(), &mut map_unknown);
                }
            }
            ObjectHeader::Object { class_id, key } => {
                // 首对象不是 Map 类：对象体无外部长度字段，无法跳过未知类
                // 继续解析；返回明确错误，不返回部分模型。
                let id: String = class_id.iter().map(|byte| format!("{byte:02x}")).collect();
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "/Maps 首对象头类标识 {id}（键 {key}）不是 Map 类；对象体无外部长度字段，\
                         本解析路径无法跳过未知类继续解析"
                    ),
                ));
            }
        }
    }

    let page_layout = page_layout.and_then(|page| {
        let result = if confirmed_tail.is_some() && map_unknown.is_empty() {
            match read_page_layout_elements_10_1(page, max_bytes, &mut refs, version, |key| {
                map_indices.contains_key(&key)
            }) {
                Ok(layout) => {
                    diagnostics.push(format!(
                        "/PageLayout 元素：已读 {}/{}，地图框 {}，装饰框 {}",
                        layout.consumed_elements,
                        layout.prefix.element_count,
                        layout.map_frames.len(),
                        layout.surround_frames.len()
                    ));
                    for (index, offset, _) in &layout.unresolved_element_references {
                        diagnostics.push(format!(
                            "/PageLayout:0x{offset:x} 元素 {index} 回引 Map，IElement 输出为空"
                        ));
                    }
                    for (index, offset, bytes) in &layout.placeholder_elements {
                        diagnostics.push(format!(
                            "/PageLayout:0x{offset:x} 元素 {index} 使用 ExtraSafe 占位恢复"
                        ));
                        map_unknown.push(UnknownField {
                            stream: "/PageLayout".into(),
                            offset: *offset as u64,
                            bytes: bytes.clone(),
                        });
                    }
                    for (index, offset, bytes) in &layout.element_reference_suffixes {
                        diagnostics.push(format!(
                            "/PageLayout:0x{offset:x} 元素 {index} 的 ExtraSafe 回引后有 {} 字节",
                            bytes.len()
                        ));
                        map_unknown.push(UnknownField {
                            stream: "/PageLayout".into(),
                            offset: *offset as u64,
                            bytes: bytes.clone(),
                        });
                    }
                    for frame in layout.map_frames.iter().chain(
                        layout
                            .surround_frames
                            .iter()
                            .filter_map(|frame| frame.map_frame_body.as_deref()),
                    ) {
                        if let ObjectEntry10_1::BackReference { key, .. } = frame.prefix.map {
                            let target = if map_indices.contains_key(&key) {
                                "/Maps 的 Map"
                            } else {
                                "内嵌 Map"
                            };
                            diagnostics.push(format!(
                                "MapFrame 键 {} 在 /PageLayout:0x{:x} 回引 {target} 键 {key}",
                                frame.prefix.frame_key, frame.prefix.map_offset
                            ));
                        }
                    }
                    if let Some(reason) = &layout.stop {
                        diagnostics.push(format!(
                            "/PageLayout 在 0x{:x} 停止：{reason}",
                            layout.end_offset
                        ));
                    }
                    if let Some(tail) = &layout.tail {
                        diagnostics.push(format!(
                            "/PageLayout 对象体完整消费至 0x{:x}，锚定条目 {}",
                            tail.end_offset,
                            tail.anchors.len()
                        ));
                        use crate::maps::page_layout_tail::LayoutSnapSettings10_1;
                        let mut snap_counts = [0; 4];
                        for (_, settings) in &tail.snap_settings_extensions {
                            let index = match settings {
                                LayoutSnapSettings10_1::Ruler(_) => 0,
                                LayoutSnapSettings10_1::Grid(_) => 1,
                                LayoutSnapSettings10_1::Guides(_) => 2,
                                LayoutSnapSettings10_1::Environment(_) => 3,
                            };
                            snap_counts[index] += 1;
                        }
                        let aoi_bookmarks = tail
                            .bookmark_extensions
                            .iter()
                            .filter(|entry| {
                                matches!(
                                    entry.body,
                                    crate::maps::map_object::BookmarkElement10_1::AoiBookmark(_)
                                )
                            })
                            .count();
                        for (name, count) in [
                            ("MarkerNorthArrow", tail.marker_north_arrow_extensions.len()),
                            ("Legend", tail.legend_extensions.len()),
                            ("Map", tail.map_extensions.len()),
                            ("MapFrame", tail.map_frame_extensions.len()),
                            ("Page", tail.page_extensions.len()),
                            ("RulerSettings", snap_counts[0]),
                            ("SnapGrid", snap_counts[1]),
                            ("SnapGuides", snap_counts[2]),
                            ("GraphicSnapEnvironment", snap_counts[3]),
                            ("PageIndex", tail.page_index_extensions.len()),
                            ("AOIBookmark", aoi_bookmarks),
                            (
                                "FeatureBookmark",
                                tail.bookmark_extensions.len() - aoi_bookmarks,
                            ),
                            ("LegendFormat", tail.legend_format_extensions.len()),
                            ("MapTitle", tail.map_title_extensions.len()),
                            ("ScaleText", tail.scale_text_extensions.len()),
                            (
                                "ScaleLine / SteppedScaleLine",
                                tail.scale_line_extensions.len(),
                            ),
                            ("填充比例尺", tail.scalebar_subclass_extensions.len()),
                            ("Scalebar", tail.scalebar_extensions.len()),
                            ("ShareInfo", tail.share_info_extensions.len()),
                            (
                                "MapOptimizationAppExtension",
                                tail.optimization_app_extensions.len(),
                            ),
                            (
                                "MapOptimizationLayoutExtension",
                                tail.optimization_extensions.len(),
                            ),
                            ("PropertySet", tail.property_set_extensions.len()),
                            ("UID", tail.uid_extensions.len()),
                            ("Envelope", tail.envelope_extensions.len()),
                            ("Point", tail.point_extensions.len()),
                            ("几何", tail.geometry_extensions.len()),
                            ("投影或地理坐标系", tail.coordinate_system_extensions.len()),
                            (
                                "UnknownCoordinateSystem",
                                tail.unknown_coordinate_system_extensions.len(),
                            ),
                            ("Paper", tail.paper_extensions.len()),
                            ("Printer", tail.printer_extensions.len()),
                            ("IlluminationProps", tail.illumination_extensions.len()),
                        ] {
                            if count != 0 {
                                diagnostics
                                    .push(format!("/PageLayout 已解析扩展 {name} × {count}"));
                            }
                        }
                        for extension in &tail.opaque_extensions {
                            diagnostics.push(format!(
                                "/PageLayout 保留扩展[{}]，类 {}，{} 字节",
                                extension.index,
                                crate::storage::class_id_hex(&extension.class_id),
                                extension.body.len()
                            ));
                        }
                    }
                    if let Some(flag) = layout.print_settings_flag {
                        diagnostics.push(format!("/PageLayout 打印设置标记 0x{flag:04x}"));
                    }
                    if let Some(settings) = &layout.print_settings {
                        diagnostics.push(format!(
                            "/PageLayout 已读 Paper v{} 及打印机槽至 0x{:x}",
                            settings.paper.version, settings.end_offset
                        ));
                    }
                    if let Some(reason) = &layout.tail_error {
                        diagnostics.push(format!(
                            "/PageLayout 尾段从 0x{:x} 保留：{reason}",
                            layout.consumed_end_offset()
                        ));
                    }
                    Some(layout)
                }
                Err(error) => {
                    diagnostics.push(format!("/PageLayout 根未解析：{error}"));
                    None
                }
            }
        } else {
            diagnostics.push("/Maps 根循环尚有未知内容，/PageLayout 暂保留原始字节".into());
            None
        };
        let offset = result
            .as_ref()
            .map_or(0, PageLayoutElements10_1::consumed_end_offset);
        if offset < page.len() {
            map_unknown.push(UnknownField {
                stream: "/PageLayout".into(),
                offset: offset as u64,
                bytes: page[offset..].to_vec(),
            });
        }
        result
    });

    // 布局元素 → 中间模型。只投影已确认的地图框、文本（含 MapTitle）、
    // 图例、比例尺（含 ScaleText 的 Absolute 样式与 ScaleLine）、指北针、
    // 图片与形状（矩形、圆、椭圆）；组本身不进入模型、子元素逐个投影，
    // 无子类的 Scalebar 与没有 QGIS 对应项的元素不进入模型，按元素说明。
    let layout = page_layout.as_ref().map(|parsed| {
        let mut notes = Vec::new();
        // map_indices 的值是 (数据框序号, 对象体长度)；布局只按序号回引。
        let frame_index_by_key: std::collections::HashMap<u32, usize> = map_indices
            .iter()
            .map(|(key, (index, _))| (*key, *index))
            .collect();
        let projected = crate::mapping::layout_projection::project_layout(
            parsed,
            &frame_index_by_key,
            frames.len(),
            &mut FramesLookup { frames: &frames },
            &mut map_coordinates,
            code_page,
            metadata,
            &mut notes,
        );
        let mut counts = [0usize; 11];
        for item in &projected.items {
            let slot = match item {
                crate::model::LayoutItem::MapFrame(_) => 0,
                crate::model::LayoutItem::Text(_) => 1,
                crate::model::LayoutItem::Legend(_) => 2,
                crate::model::LayoutItem::ScaleBar(_) => 3,
                crate::model::LayoutItem::NorthArrow(_) => 4,
                crate::model::LayoutItem::Picture(_) => 5,
                crate::model::LayoutItem::Shape(shape) => match shape.kind {
                    crate::model::ShapeKind::Rectangle => 6,
                    crate::model::ShapeKind::Ellipse => 7,
                },
                crate::model::LayoutItem::Marker(_) => 8,
                crate::model::LayoutItem::Polyline(_) => 9,
                crate::model::LayoutItem::Polygon(_) => 10,
            };
            counts[slot] += 1;
        }
        diagnostics.push(format!(
            "布局元素已投影：地图框 {}，文本 {}，图例 {}，比例尺 {}，指北针 {}，\
             图片 {}，矩形 {}，圆/椭圆 {}，标记 {}，折线 {}，多边形 {}；\
             组本身不进入模型、子元素逐个投影，\
             无子类的 Scalebar 与没有 QGIS 对应项的元素不进入模型，按元素说明",
            counts[0],
            counts[1],
            counts[2],
            counts[3],
            counts[4],
            counts[5],
            counts[6],
            counts[7],
            counts[8],
            counts[9],
            counts[10]
        ));
        for note in notes {
            match note.key {
                Some(key) => {
                    diagnostics.push(format!("布局元素键 {key} 未完整投影：{}", note.reason))
                }
                None => diagnostics.push(format!("布局：{}", note.reason)),
            }
        }
        projected
    });

    diagnostics.push(
        "解析仅覆盖显式 10.1 已确认前缀；单元测试不代表目标软件验证，\
         未在 ArcMap 10.1 或 QGIS 中人工目视验证"
            .to_string(),
    );

    Ok(MapsParseReport10_1 {
        map: Map {
            // 工程名称在 /Maps 中没有已确认字段，保留为未知。
            name: None,
            frames,
            layout,
            unknown_fields: map_unknown,
        },
        count: root.count,
        tail_raw: root.tail_raw,
        confirmed_tail,
        layer_list: report_layer_list,
        page_layout,
        version_candidates: Vec::new(),
        diagnostics,
    })
}

/// 布局投影用的数据框查询；按 `/Maps` 根循环序号取已构造的数据框。
struct FramesLookup<'a> {
    frames: &'a [DataFrame],
}

impl FrameLookup for FramesLookup<'_> {
    fn name(&self, index: usize) -> Option<&str> {
        self.frames.get(index).map(|frame| frame.name.as_str())
    }

    fn extent(&mut self, index: usize) -> Option<Extent> {
        self.frames.get(index).and_then(|frame| frame.extent)
    }

    fn crs(&mut self, index: usize) -> Option<CoordinateSystem> {
        self.frames.get(index).and_then(|frame| frame.crs.clone())
    }
}

/// 从已登记的 Map 对象头之后解析一个数据框。仅完整对象返回下一根字段的偏移。
fn parse_frame(
    maps: &[u8],
    body_offset: usize,
    index: i32,
    count: i32,
    diagnostics: &mut Vec<String>,
    max_bytes: usize,
    code_page: Option<StdFontCodePage>,
    (table, map_coordinates): (&mut RefTable10_1, &mut MapCoordinates),
) -> io::Result<(DataFrame, Option<MapSuffix10_1>, Option<usize>)> {
    let mut body = Reader::new(maps).reposition_to(body_offset);
    let prefix = read_map_prefix_object_stream_10_1(&mut body, max_bytes, table)?;

    diagnostics.push(format!(
        "数据框 {}/{count}：名称 {:?}，第二名称 {:?}，架构版本 {}（>51 已由读取器拒绝）",
        index + 1,
        prefix.name,
        prefix.secondary_name,
        prefix.version
    ));
    match &prefix.spatial_reference {
        Some(sr) => diagnostics.push(match sr {
            crate::maps::map_object::MapSpatialReference10_1::Projected(pcs) => format!(
                "空间参考：ProjectedCoordinateSystem（保存版本 {}，WKT {} 字节）；\
                 域字符串、垂向标志、精度标志与 double 已由读取器解析但语义未确认，不写入模型",
                pcs.save_version,
                pcs.wkt.len()
            ),
            crate::maps::map_object::MapSpatialReference10_1::Geographic(gcs) => format!(
                "空间参考：GeographicCoordinateSystem（保存版本 {}，WKT {} 字节；F 轮三分派）；\
                 域字符串、范围与精度块已由读取器解析但语义未确认，不写入模型",
                gcs.save_version,
                gcs.wkt.len()
            ),
            crate::maps::map_object::MapSpatialReference10_1::UnknownCoordinateSystem(unk) => {
                format!(
                    "空间参考：UnknownCoordinateSystem（保存版本 {}，字符串 4 条，无 WKT；\
                     F 轮三分派）；字符串与精度块已由读取器解析但语义未确认，不写入模型",
                    unk.save_version
                )
            }
        }),
        None if prefix.spatial_reference_back_reference.is_some() => {
            if let Some(key) = prefix.spatial_reference_key {
                diagnostics.push(format!("空间参考：会话内回引键 {key}"));
            }
        }
        None => diagnostics
            .push("空间参考：嵌套对象头为 16 零字节空引用标记，该数据框未设置坐标系".to_string()),
    }
    let map_crs = resolve_map_crs(&prefix, map_coordinates);

    // 后缀读取器从对象体起点重读前缀；所有 Map 共用根流会话键表。
    let mut suffix_reader = Reader::new(maps).reposition_to(body_offset);
    let suffix = match read_map_suffix_10_1(&mut suffix_reader, max_bytes, table) {
        Ok(suffix) => suffix,
        Err(error) if prefix.version < 23 => {
            let stop_offset = body.position();
            let remaining = &maps[stop_offset..];
            diagnostics.push(format!(
                "Map 架构版本 {} 小于 23（0x17）：旧版后缀未读完（{error}），从 \
             /Maps:0x{stop_offset:x} 起保留 {} 字节",
                prefix.version,
                remaining.len()
            ));
            if let remaining_count @ 1.. = count - index - 1 {
                diagnostics.push(format!(
                    "其余 {remaining_count} 个数据框对象未解析：当前 Map 后缀边界未知"
                ));
            }
            let unknown_fields = if remaining.is_empty() {
                Vec::new()
            } else {
                vec![UnknownField {
                    stream: "/Maps".to_string(),
                    offset: stop_offset as u64,
                    bytes: remaining.to_vec(),
                }]
            };
            return Ok((
                DataFrame {
                    name: prefix.name,
                    secondary_name: Some(prefix.secondary_name),
                    children: Vec::new(),
                    crs: map_crs,
                    extent: None,
                    unknown_fields,
                },
                None,
                None,
            ));
        }
        Err(error) => return Err(error),
    };

    cache_map_envelope_crs(&suffix, map_coordinates);
    let (frame, end) = frame_from_body(
        maps,
        (prefix, map_crs, map_coordinates),
        &suffix,
        index,
        count,
        code_page,
        diagnostics,
    );
    Ok((frame, Some(suffix), end))
}

type NestedMaps = std::collections::HashMap<u32, (Box<(MapPrefix10_1, MapSuffix10_1)>, usize)>;

/// 把已完整消费的内嵌 Map 保留到根对象循环结束，供根列表回引复用。
fn collect_nested_maps(
    suffix: &mut MapSuffix10_1,
    maps: &mut NestedMaps,
    coordinates: &mut MapCoordinates,
    stream_len: usize,
) {
    let Some(slot) = suffix
        .post_border_tail
        .persist_collections
        .as_mut()
        .and_then(|collections| collections.map_interface.as_mut())
    else {
        return;
    };
    if let ObjectEntry10_1::NewObject { key, .. } = slot.entry
        && let Some(mut body) = slot.body.take()
    {
        resolve_map_crs(&body.0, coordinates);
        cache_map_envelope_crs(&body.1, coordinates);
        collect_nested_maps(&mut body.1, maps, coordinates, stream_len);
        let len = stream_len - body.1.remaining_bytes - slot.offset;
        maps.insert(key, (body, len));
    }
}

#[cfg(test)]
mod tests;
