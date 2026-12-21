//! 构造模型输出层，不读取 MXD。数据源 URI 按模型携带的工作空间工厂 CLSID
//! 构造，坐标系按模型给出的 ESRI WKT 或 EPSG 简写写出；不推断源格式语义。

use crate::model::*;
use crate::output::source_path;
use std::fmt::Write as _;
use std::io::{self, ErrorKind, Seek, Write};
use std::path::Path;
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

pub const QGIS_BASELINE_VERSION: &str = "4.2.3-Belém do Pará";

/// ShapefileWorkspaceFactory `{A06ADB96-D95C-11D1-AA81-00C04FA33A15}` 的
/// 16 字节内存序；证据见 `docs/arcmap-10.1-map-object.md` 第六轮。
pub const SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID: [u8; 16] = [
    0x96, 0xdb, 0x6a, 0xa0, 0x5c, 0xd9, 0xd1, 0x11, 0xaa, 0x81, 0x00, 0xc0, 0x4f, 0xa3, 0x3a, 0x15,
];
/// FileGDBWorkspaceFactory `{71FE75F0-EA0C-4406-873E-B7D53748AE7E}` 的
/// 16 字节内存序；类名来自 10.1 `esri.clsid.xml` 声明。
pub const FILE_GDB_WORKSPACE_FACTORY_CLASS_ID: [u8; 16] = [
    0xf0, 0x75, 0xfe, 0x71, 0x0c, 0xea, 0x06, 0x44, 0x87, 0x3e, 0xb7, 0xd5, 0x37, 0x48, 0xae, 0x7e,
];
/// RasterWorkspaceFactory `{4C91D963-3390-11D2-8D25-0000F8780535}` 的
/// 16 字节内存序；类名来自 10.1 `esri.clsid.xml` 声明。
pub const RASTER_WORKSPACE_FACTORY_CLASS_ID: [u8; 16] = [
    0x63, 0xd9, 0x91, 0x4c, 0x90, 0x33, 0xd2, 0x11, 0x8d, 0x25, 0x00, 0x00, 0xf8, 0x78, 0x05, 0x35,
];

/// 从 ESRI WKT 根节点提取 `AUTHORITY["EPSG",<code>]`。
///
/// 只接受深度 1（根节点的直接子节点）的 EPSG 授权，忽略 GEOGCS、SPHEROID 等
/// 嵌套节点中的同名授权。WKT 语法按括号深度扫描，字符串内的括号不计数。
fn wkt_root_epsg(wkt: &str) -> Option<u32> {
    let bytes = wkt.as_bytes();
    let mut depth: usize = 0;
    let mut in_string = false;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => in_string = !in_string,
            b'[' if !in_string => depth += 1,
            b']' if !in_string => depth = depth.saturating_sub(1),
            b'A' if !in_string && depth == 1 => {
                let rest = &wkt[index..];
                if rest.starts_with("AUTHORITY") {
                    let mut cursor = index + "AUTHORITY".len();
                    while bytes.get(cursor).is_some_and(|b| b.is_ascii_whitespace()) {
                        cursor += 1;
                    }
                    if bytes.get(cursor) == Some(&b'[') {
                        let start = cursor + 1;
                        let mut end = start;
                        let mut inner_depth = 0usize;
                        while end < bytes.len() {
                            match bytes[end] {
                                b'[' => inner_depth += 1,
                                b']' => {
                                    if inner_depth == 0 {
                                        break;
                                    }
                                    inner_depth -= 1;
                                }
                                _ => {}
                            }
                            end += 1;
                        }
                        let args = &wkt[start..end];
                        let mut parts = args.split(',');
                        let key = parts.next()?.trim().trim_matches('"');
                        if key.eq_ignore_ascii_case("EPSG") {
                            let code =
                                parts.next()?.trim().trim_matches('"').parse::<u32>().ok()?;
                            return Some(code);
                        }
                    }
                }
                index += 1;
                continue;
            }
            _ => {}
        }
        index += 1;
    }
    None
}

#[derive(Debug, Clone)]
pub struct WriteOptions {
    /// 源 MXD 所在绝对目录；允许 Windows 盘符、UNC 或 POSIX 语法。
    pub source_directory: String,
    /// 默认禁止覆盖；开启后只在完整临时文件写入成功后替换目标。
    pub overwrite: bool,
    /// 多数据框时的主画布选择；未选框以未勾选的图层树组保留层级。
    pub frame_selection: crate::output::qgis_frames::FrameSelection,
}

impl WriteOptions {
    pub fn new(source_directory: impl Into<String>) -> Self {
        Self {
            source_directory: source_directory.into(),
            overwrite: false,
            frame_selection: Default::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: &'static str,
    /// 模型中的位置，不包含数据源路径或连接内容。
    pub location: String,
    /// 说明文本；由子模块的动态诊断（如字段名、样式值）拼接而成。
    pub message: String,
}

#[derive(Debug)]
pub struct QgsOutput {
    pub xml: String,
    pub diagnostics: Vec<Diagnostic>,
}

/// 按模型计算数据框全部叶图层的工程 id，规则与写出层一致。
pub fn frame_layer_ids(frame: &DataFrame, index: usize) -> Vec<String> {
    crate::output::qgis_frames::frame_layer_ids(frame, index)
}

/// 写出全部数据框的图层：选中框的树直接进入根图层树，未选框的树各自包进
/// 未勾选组并产生 `frame-not-selected` 诊断。返回根图层树 XML 与每个数据框
/// 的真实图层引用（按数据框序号；占位条目不计入，供布局地图项绑定）。
fn write_frames(
    b: &mut Builder<'_>,
    map: &Map,
    selected_index: usize,
) -> io::Result<(String, Vec<Vec<crate::output::qgis_frames::FrameLayerRef>>)> {
    let mut tree = String::new();
    let mut frames = Vec::with_capacity(map.frames.len());
    for (index, frame) in map.frames.iter().enumerate() {
        b.layer_refs.clear();
        let diagnostic_start = b.diagnostics.len();
        let (frame_tree, degraded) = b.nodes(
            &frame.children,
            &crate::output::qgis_frames::frame_layer_prefix(index),
            0,
            index != selected_index,
        )?;
        let refs = std::mem::take(&mut b.layer_refs);
        if index == selected_index {
            tree.push_str(&frame_tree);
        } else {
            let (group, diagnostic) = crate::output::qgis_frames::unselected_frame_group_xml(
                frame,
                index,
                &frame_tree,
                degraded,
            )
            .map_err(invalid)?;
            tree.push_str(&group);
            let (code, message) = split_diagnostic(&diagnostic);
            // 框级汇总排在该框的图层诊断之前。
            b.diagnostics.insert(
                diagnostic_start,
                Diagnostic {
                    code,
                    location: "map".into(),
                    message,
                },
            );
        }
        frames.push(refs);
    }
    Ok((tree, frames))
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message.into())
}

/// 拒绝构造数据源 URI 时，说明模型中已提取到的数据源要素。
///
/// 只报告连接名/路径是否存在以及模型给出的 provider，不输出路径或连接
/// 内容本身，避免把敏感信息写进错误与诊断。
fn source_availability(source: &DataSource) -> String {
    let connection = if source
        .connection
        .as_deref()
        .is_some_and(|value| !value.is_empty())
    {
        "已提取连接名或服务名"
    } else {
        "未提取连接名或服务名"
    };
    let path = if source
        .path
        .as_deref()
        .is_some_and(|value| !value.is_empty())
    {
        "已提取路径"
    } else {
        "未提取路径"
    };
    let provider = match source.provider.as_deref() {
        Some(provider) if !provider.is_empty() => format!("模型 provider 为 {provider:?}"),
        _ => "模型未给出 provider".to_owned(),
    };
    format!("{connection}；{path}；{provider}")
}

/// 同时用于文本和属性，拒绝 XML 1.0 不允许的控制字符；属性空白不被规范化。
fn xml(value: &str) -> io::Result<String> {
    let mut result = String::new();
    for c in value.chars() {
        match c {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&apos;"),
            '\n' => result.push_str("&#10;"),
            '\r' => result.push_str("&#13;"),
            '\t' => result.push_str("&#9;"),
            c if ('\u{20}'..='\u{d7ff}').contains(&c)
                || ('\u{e000}'..='\u{fffd}').contains(&c)
                || c >= '\u{10000}' =>
            {
                result.push(c)
            }
            _ => return Err(invalid("字符串含 XML 1.0 不允许的字符")),
        }
    }
    Ok(result)
}

struct Builder<'a> {
    options: &'a WriteOptions,
    output_directory: &'a str,
    diagnostics: Vec<Diagnostic>,
    layers: String,
    layer_count: usize,
    /// 当前数据框已生成的真实图层引用（布局地图项绑定用）；每框写完后由
    /// 调用方取走。
    layer_refs: Vec<crate::output::qgis_frames::FrameLayerRef>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayerKind {
    Vector,
    Raster,
}

impl Builder<'_> {
    fn warn(&mut self, code: &'static str, location: &str, message: &'static str) {
        self.warn_owned(code, location, message.to_owned());
    }

    fn warn_owned(&mut self, code: &'static str, location: &str, message: String) {
        self.diagnostics.push(Diagnostic {
            code,
            location: location.into(),
            message,
        });
    }

    /// 按工作空间工厂把「工作空间路径 + 数据集名」组合为 QGIS 数据源 URI。
    ///
    /// FileGDB 以 OGR 的 `|layername=` 语法指定要素类；Shapefile 工作空间以
    /// 「目录 + 数据集名 + .shp」定位主文件。工厂不识别时返回错误，不猜测。
    fn workspace_uri(
        &mut self,
        path: &str,
        dataset_name: Option<&str>,
        factory: [u8; 16],
        id: &str,
        availability: &str,
    ) -> io::Result<String> {
        let Some(name) = dataset_name else {
            return Err(invalid(format!(
                "{id}: 工作空间路径没有数据集名，无法构造数据源 URI（工厂 {}；\
                 {availability}）",
                crate::storage::class_id_hex(&factory)
            )));
        };
        let resolved =
            source_path::resolve(path, &self.options.source_directory, self.output_directory)?;
        if resolved.foreign {
            self.warn(
                "foreign-path",
                id,
                "保留异平台绝对路径，无法在本机验证或承诺可加载；需在目标平台检查或重定位",
            );
        } else if !Path::new(&resolved.absolute).is_dir() {
            self.warn(
                "missing-source",
                id,
                "工作空间目录不存在，仍保留图层与断链路径",
            );
        }
        if factory == FILE_GDB_WORKSPACE_FACTORY_CLASS_ID {
            // FileGDB 经 OGR 打开时用 |layername= 指定要素类。
            return Ok(format!("{}|layername={}", xml(&resolved.qgis)?, xml(name)?));
        }
        if factory == SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID {
            let main = source_path::resolve(
                &format!("{path}\\{name}.shp"),
                &self.options.source_directory,
                self.output_directory,
            )?;
            if !main.foreign && !Path::new(&main.absolute).is_file() {
                self.warn(
                    "missing-source",
                    id,
                    "Shapefile 主文件不存在，仍保留图层与断链路径",
                );
            }
            return Ok(main.qgis);
        }
        if factory == RASTER_WORKSPACE_FACTORY_CLASS_ID {
            // RasterWorkspace：数据集名就是目录中的文件名，经 GDAL 打开。
            let file = source_path::resolve(
                &format!("{path}\\{name}"),
                &self.options.source_directory,
                self.output_directory,
            )?;
            if !file.foreign && !Path::new(&file.absolute).is_file() {
                self.warn("missing-source", id, "栅格文件不存在，仍保留图层与断链路径");
            }
            return Ok(file.qgis);
        }
        Err(invalid(format!(
            "{id}: 不支持的工作空间工厂 {}（{availability}），未构造数据源 URI",
            crate::storage::class_id_hex(&factory)
        )))
    }

    fn unknown(&mut self, fields: &[UnknownField], location: &str) {
        if !fields.is_empty() {
            self.warn(
                "unknown-fields",
                location,
                "模型含未解释字节，未写入 QGIS 工程；原模型须另行保留",
            );
        }
    }

    fn crs(
        &mut self,
        crs: Option<&CoordinateSystem>,
        location: &str,
    ) -> io::Result<(String, bool)> {
        self.crs_with_fallback(crs, location, None)
    }

    /// 把坐标系写入 QGIS 工程。MXD 的 ESRI WKT 原样放入 `<wkt>`，由 QGIS 的
    /// 坐标系数据库解析；`fallback_authid` 仅为调用方明确给出的候选。
    fn crs_with_fallback(
        &mut self,
        crs: Option<&CoordinateSystem>,
        location: &str,
        fallback_authid: Option<&str>,
    ) -> io::Result<(String, bool)> {
        let Some(crs) = crs else {
            self.warn(
                "missing-crs",
                location,
                "未提供坐标系；不指定默认 EPSG，图层可能采用数据提供者的坐标系",
            );
            return Ok(("<spatialrefsys/>".to_string(), false));
        };
        self.unknown(&crs.unknown_fields, location);
        let definition = crs.definition.trim();
        let supported = if definition.eq_ignore_ascii_case("EPSG:4326") {
            Some(include_str!("../../tests/fixtures/qgis/epsg4326.xml"))
        } else if definition.eq_ignore_ascii_case("EPSG:3857") {
            Some(include_str!("../../tests/fixtures/qgis/epsg3857.xml"))
        } else {
            None
        };
        // 即使定义未被采用，也验证其能否安全保留为 XML 文本。
        let escaped = xml(&crs.definition)?;
        if let Some(srs) = supported {
            return Ok((srs.to_string(), true));
        }
        // ESRI WKT（`PROJCS[` / `GEOGCS[` 开头）：QGIS 的 CRS 数据库可以直接解析
        // 该 WKT。把原文写入 <wkt>，srid/authid 用候选值（没有候选时留空），
        // 让 QGIS 自行匹配坐标系。
        if definition.starts_with("PROJCS[") || definition.starts_with("GEOGCS[") {
            let code = fallback_authid
                .and_then(|id| id.strip_prefix("EPSG:"))
                .and_then(|id| id.parse::<u32>().ok())
                .or_else(|| wkt_root_epsg(definition));
            let (authid, srid) = match code {
                Some(code) => (format!("EPSG:{code}"), code),
                None => (String::new(), 0),
            };
            return Ok((
                format!(
                    "<spatialrefsys nativeFormat=\"Wkt\"><wkt>{escaped}</wkt>\
                     <proj4/><srsid>{}</srsid><srid>{}</srid><authid>{authid}</authid>\
                     <description/><projectionacronym/><ellipsoidacronym/>\
                     <geographicflag>false</geographicflag></spatialrefsys>",
                    srid, srid,
                ),
                true,
            ));
        }
        self.warn(
            "unsupported-crs",
            location,
            "坐标系定义不是受支持的 EPSG 简写或 ESRI WKT；原定义保留为自定义属性，不猜测坐标系",
        );
        Ok(("<spatialrefsys/>".to_string(), false))
    }

    fn extent(
        &mut self,
        extent: Option<Extent>,
        known_crs: bool,
        location: &str,
    ) -> io::Result<Option<Extent>> {
        let Some(e) = extent else {
            return Ok(None);
        };
        if ![e.xmin, e.ymin, e.xmax, e.ymax]
            .iter()
            .all(|v| v.is_finite())
            || e.xmin >= e.xmax
            || e.ymin >= e.ymax
            || !(e.xmax - e.xmin).is_finite()
            || !(e.ymax - e.ymin).is_finite()
        {
            return Err(invalid(format!(
                "{location}: 范围必须有限且 xmin<xmax、ymin<ymax"
            )));
        }
        if !known_crs {
            self.warn(
                "extent-without-crs",
                location,
                "范围未应用：没有受支持的所属坐标系；原值保留为自定义属性",
            );
            return Ok(None);
        }
        Ok(Some(e))
    }

    /// 写出一个数据框的图层树，并把叶图层引用追加到 `layer_refs`。
    ///
    /// `degrade` 为真（未选框）时，无法构造数据源的叶图层不中断整个工程：
    /// 回滚该图层失败前已写入的输出与诊断，改以 `source=""` 的占位条目保留
    /// 层级并计入返回的占位数；主画布沿用原规则直接报错。
    fn nodes(
        &mut self,
        nodes: &[LayerNode],
        parent: &str,
        depth: usize,
        degrade: bool,
    ) -> io::Result<(String, usize)> {
        if depth > 128 {
            return Err(invalid("图层树嵌套超过 128 层"));
        }
        let mut tree = String::new();
        let mut degraded = 0usize;
        for (index, node) in nodes.iter().enumerate() {
            let id = format!("{parent}_{index}");
            match node {
                LayerNode::Group(group) => {
                    self.unknown(&group.unknown_fields, &id);
                    write!(
                        tree,
                        "<layer-tree-group name=\"{}\" checked=\"{}\" expanded=\"1\">",
                        xml(&group.name)?,
                        checked(group.visible)
                    )
                    .unwrap();
                    let (inner, inner_degraded) =
                        self.nodes(&group.children, &id, depth + 1, degrade)?;
                    tree.push_str(&inner);
                    degraded += inner_degraded;
                    tree.push_str("</layer-tree-group>");
                }
                LayerNode::Layer(layer) => {
                    self.layer_count += 1;
                    if self.layer_count > 100_000 {
                        return Err(invalid("图层数超过 100000"));
                    }
                    // 失败回滚点：`layer()` 可能在中途已写入警告或半个 maplayer。
                    let checkpoint = (self.layers.len(), self.diagnostics.len());
                    let (path, provider) = match self.layer(layer, &id) {
                        Ok(resolved) => resolved,
                        Err(error) if degrade => {
                            self.layers.truncate(checkpoint.0);
                            self.diagnostics.truncate(checkpoint.1);
                            self.layer_count -= 1;
                            degraded += 1;
                            self.warn_owned(
                                "frame-layer-degraded",
                                &layer_location(&id, layer.source_offset),
                                format!("未选框图层无法构造数据源，仅保留占位条目：{error}"),
                            );
                            let provider = match layer.kind {
                                crate::model::LayerKind::Vector => "ogr",
                                crate::model::LayerKind::Raster => "gdal",
                            };
                            write!(tree, "<layer-tree-layer id=\"{id}\" name=\"{}\" checked=\"{}\" expanded=\"1\" providerKey=\"{provider}\" source=\"\"/>", xml(&layer.name)?, checked(layer.visible)).unwrap();
                            continue;
                        }
                        Err(error) => return Err(error),
                    };
                    write!(tree, "<layer-tree-layer id=\"{id}\" name=\"{}\" checked=\"{}\" expanded=\"1\" providerKey=\"{provider}\" source=\"{}\"/>", xml(&layer.name)?, checked(layer.visible), xml(&path)?).unwrap();
                    self.layer_refs
                        .push(crate::output::qgis_frames::FrameLayerRef {
                            id: id.clone(),
                            name: layer.name.clone(),
                            provider,
                            source: path.clone(),
                        });
                }
            }
        }
        Ok((tree, degraded))
    }

    fn layer(&mut self, layer: &Layer, id: &str) -> io::Result<(String, &'static str)> {
        let location = layer_location(id, layer.source_offset);
        self.unknown(&layer.unknown_fields, &location);
        let source = layer
            .source
            .as_ref()
            .ok_or_else(|| invalid(format!("{location}: 缺少数据源")))?;
        self.unknown(&source.unknown_fields, &location);
        let dataset_name = source.connection.as_deref().filter(|s| !s.is_empty());
        let availability = source_availability(source);
        let path = source.path.as_deref().ok_or_else(|| {
            invalid(format!(
                "{id}: 缺少路径（{availability}），无法构造数据源 URI"
            ))
        })?;
        let kind = match layer.kind {
            crate::model::LayerKind::Vector => LayerKind::Vector,
            crate::model::LayerKind::Raster => LayerKind::Raster,
        };
        // 工作空间工厂命中已知类型时，按「工作空间 + 数据集名」构造 QGIS URI。
        if let Some(factory) = source.workspace_factory {
            let uri = self.workspace_uri(path, dataset_name, factory, &location, &availability)?;
            let provider = match kind {
                LayerKind::Vector => "ogr",
                LayerKind::Raster => "gdal",
            };
            self.write_maplayer(layer, id, &uri, provider, kind)?;
            return Ok((uri, provider));
        }
        if dataset_name.is_some() {
            return Err(invalid(format!(
                "{location}: 有数据集名但没有已知工作空间工厂，无法确定数据源 URI（{availability}）"
            )));
        }
        if source.connection.as_ref().is_some_and(|s| !s.is_empty()) {
            return Err(invalid(format!(
                "{location}: 不支持连接字符串，不能将其当作 Shapefile 路径"
            )));
        }
        if source
            .provider
            .as_ref()
            .is_some_and(|p| !p.eq_ignore_ascii_case("ogr") && !p.eq_ignore_ascii_case("shapefile"))
        {
            return Err(invalid(format!("{location}: 不支持的数据提供者")));
        }
        if !path.to_ascii_lowercase().ends_with(".shp") {
            return Err(invalid(format!("{location}: 仅支持 Shapefile 路径")));
        }
        let resolved =
            source_path::resolve(path, &self.options.source_directory, self.output_directory)?;
        if resolved.foreign {
            self.warn(
                "foreign-path",
                &location,
                "保留异平台绝对路径，无法在本机验证或承诺可加载；需在目标平台检查或重定位",
            );
        } else {
            let path = Path::new(&resolved.absolute);
            if !path.is_file() {
                self.warn(
                    "missing-source",
                    &location,
                    "Shapefile 主文件不存在，仍保留图层与断链路径",
                );
            } else if !path.with_extension("shx").is_file() || !path.with_extension("dbf").is_file()
            {
                self.warn(
                    "missing-sidecar",
                    &location,
                    "未找到同名小写 shx/dbf，数据完整性需由 QGIS 检查",
                );
            }
        }
        self.write_maplayer(layer, id, &resolved.qgis, "ogr", kind)?;
        Ok((resolved.qgis, "ogr"))
    }

    fn write_maplayer(
        &mut self,
        layer: &Layer,
        id: &str,
        uri: &str,
        provider: &str,
        kind: LayerKind,
    ) -> io::Result<()> {
        // 未转换或近似转换的诊断带上源图层条目偏移，便于回到 MXD 定位对象。
        let location = layer_location(id, layer.source_offset);
        let (srs, known) = self.crs(layer.crs.as_ref(), id)?;
        let extent = self.extent(layer.extent, known, id)?;
        let kind_name = match kind {
            LayerKind::Vector => "vector",
            LayerKind::Raster => "raster",
        };
        // 标注与矢量渲染器只对矢量图层有意义；栅格渲染器另走 `raster_drawing`。
        let labeling = match (kind, &layer.labeling) {
            (LayerKind::Vector, Some(labeling)) => {
                let (xml, diagnostics) = crate::output::qgis_labels::labeling_xml(labeling)
                    .map_err(|items| {
                        invalid(format!("{id}: 标注配置无法写出：{}", items.join("；")))
                    })?;
                for diagnostic in diagnostics {
                    let (code, message) = split_diagnostic(&diagnostic);
                    self.warn_owned(code, &location, message);
                }
                xml
            }
            _ => None,
        };
        let labels_enabled = if labeling.is_some() { "1" } else { "0" };
        write!(self.layers, "<maplayer type=\"{kind_name}\" hasScaleBasedVisibilityFlag=\"0\" labelsEnabled=\"{labels_enabled}\"><id>{id}</id><datasource>{}</datasource><layername>{}</layername><srs>{srs}</srs><provider encoding=\"\">{provider}</provider>", xml(uri)?, xml(&layer.name)?).unwrap();
        if let Some(e) = extent {
            write_extent(&mut self.layers, e);
        }
        if let Some(drawing) = &layer.drawing {
            for note in &drawing.notes {
                // 投影层用「code: 说明」标出可独立归类的缺口（如图片符号
                // 未转换）；其余说明仍归入 drawing-incomplete。
                let (code, message) = split_diagnostic(&note.reason);
                if code == "style-diagnostic" {
                    self.warn_owned(
                        "drawing-incomplete",
                        &location,
                        format!("绘制描述含未闭合位置 0x{:x}：{}", note.offset, note.reason),
                    );
                } else {
                    self.warn_owned(code, &location, format!("绘制描述：{message}"));
                }
            }
            let rendered =
                crate::output::qgis_renderers::renderer_xml_with_diagnostics(&drawing.renderer)
                    .map_err(|items| {
                        invalid(format!("{id}: 渲染器无法写出：{}", items.join("；")))
                    })?;
            for diagnostic in rendered.diagnostics {
                let (code, message) = split_diagnostic(&diagnostic);
                self.warn_owned(code, &location, message);
            }
            self.layers.push_str(&rendered.xml);
        } else if let Some(raster_drawing) = &layer.raster_drawing {
            let rendered = crate::output::qgis_raster::raster_renderer_xml_with_diagnostics(
                &raster_drawing.renderer,
            )
            .map_err(|items| invalid(format!("{id}: 栅格渲染器无法写出：{}", items.join("；"))))?;
            for diagnostic in rendered.diagnostics {
                let (code, message) = split_diagnostic(&diagnostic);
                self.warn_owned(code, &location, message);
            }
            self.layers.push_str(&rendered.xml);
        } else {
            if kind == LayerKind::Raster {
                self.warn(
                    "raster-renderer-unconverted",
                    &location,
                    "模型没有该栅格图层的渲染描述（渲染器未识别、未闭合或类别绑定未映射），\
                     由 QGIS 采用默认样式；未还原源外观",
                );
            } else {
                self.warn(
                    "default-style",
                    &location,
                    "模型没有该图层的绘制描述，由 QGIS 采用默认样式；未还原源外观",
                );
            }
        }
        if let Some(labeling) = labeling {
            self.layers.push_str(&labeling);
        }
        write!(
            self.layers,
            "<customproperties><Option type=\"Map\">{}</Option></customproperties></maplayer>",
            original_properties(layer.crs.as_ref(), layer.extent)?
        )
        .unwrap();
        Ok(())
    }
}

fn checked(visible: bool) -> &'static str {
    if visible {
        "Qt::Checked"
    } else {
        "Qt::Unchecked"
    }
}

/// 诊断位置：图层 id 加源条目偏移（已知时）。
fn layer_location(id: &str, source_offset: Option<u64>) -> String {
    match source_offset {
        Some(offset) => format!("{id}@0x{offset:x}"),
        None => id.to_owned(),
    }
}

/// 子模块的诊断形如 `code: 说明`；没有前缀时归入 `style-diagnostic`。
fn split_diagnostic(diagnostic: &str) -> (&'static str, String) {
    match diagnostic.split_once(": ") {
        Some((code, message)) => {
            // 子模块的码必须在此登记，以保持 `code` 为静态字符串。
            let known = SUBMODULE_DIAGNOSTIC_CODES
                .iter()
                .position(|candidate| *candidate == code);
            match known {
                Some(index) => (SUBMODULE_DIAGNOSTIC_CODES[index], message.to_owned()),
                None => ("style-diagnostic", diagnostic.to_owned()),
            }
        }
        None => ("style-diagnostic", diagnostic.to_owned()),
    }
}

/// 子模块诊断码登记表；新增子模块诊断码时同步维护。
const SUBMODULE_DIAGNOSTIC_CODES: &[&str] = &[
    "unsupported-color",
    "unknown-style",
    "invalid-number",
    "font-marker-character-unavailable",
    "font-marker-font-unavailable",
    "font-marker-style-partial",
    "picture-symbol-unconverted",
    "invalid-band",
    "stretch-unconverted",
    "mixed-symbol-dimensions",
    "labeling-disabled",
    "labeling-partial",
    "labeling-halo",
    "label-class-hidden",
    "font-unavailable",
    "font-name-unavailable",
    "font-size-invalid",
    "font-weight-unspecified",
    "font-weight-clamped",
    "font-charset",
    "expression-engine-unknown",
    "where-clause-unconverted",
    "labeling-placement-approximate",
    "labeling-scale-approximate",
    "labeling-placement-partial",
    "labeling-placement-units-unknown",
    "labeling-placement-clamped",
    "frame-not-selected",
    "frame-layer-degraded",
    "layout-page-unit-assumed",
    "layout-page-origin-assumed",
    "layout-page-unavailable",
    "layout-item-skipped",
    "layout-map-frame-crs-unavailable",
    "layout-map-frame-extent-unavailable",
    "layout-map-frame-index-unavailable",
    "layout-map-frame-not-selected",
    "layout-text-font-unavailable",
    "layout-text-font-name-unavailable",
    "layout-text-color-unavailable",
    "layout-item-outside-page",
    "layout-surround-partial",
    "layout-xml-invalid-char",
];

fn write_extent(out: &mut String, e: Extent) {
    write!(
        out,
        "<extent><xmin>{}</xmin><ymin>{}</ymin><xmax>{}</xmax><ymax>{}</ymax></extent>",
        e.xmin, e.ymin, e.xmax, e.ymax
    )
    .unwrap();
}

fn original_properties(
    crs: Option<&CoordinateSystem>,
    extent: Option<Extent>,
) -> io::Result<String> {
    let mut out = String::new();
    if let Some(crs) = crs {
        write!(
            out,
            "<Option name=\"mxd2qgz/sourceCrs\" type=\"QString\" value=\"{}\"/>",
            xml(&crs.definition)?
        )
        .unwrap();
    }
    if let Some(e) = extent {
        write!(
            out,
            "<Option name=\"mxd2qgz/sourceExtent\" type=\"QString\" value=\"{},{},{},{}\"/>",
            e.xmin, e.ymin, e.xmax, e.ymax
        )
        .unwrap();
    }
    Ok(out)
}

/// 只生成 XML，便于独立测试；输出目录须使用目标平台的绝对路径语法。
///
/// 多数据框时按 `options.frame_selection` 选一个主画布；其余框的图层同样
/// 生成为真实 `maplayer`，放入未勾选的图层树组并产生 `frame-not-selected`
/// 诊断，不静默丢弃。布局地图项按数据框绑定这些图层（见 `qgis_layout`）。
pub fn to_qgs(map: &Map, options: &WriteOptions, output_directory: &str) -> io::Result<QgsOutput> {
    // 即使空工程也检查目录语义，避免延迟到首个图层才报错。
    source_path::resolve("probe.shp", &options.source_directory, output_directory)?;
    let selected = if map.frames.is_empty() {
        None
    } else {
        let (index, frame) =
            crate::output::qgis_frames::select_frame(map, &options.frame_selection)
                .map_err(invalid)?;
        Some((index, frame))
    };
    let mut b = Builder {
        options,
        output_directory,
        diagnostics: Vec::new(),
        layers: String::new(),
        layer_count: 0,
        layer_refs: Vec::new(),
    };
    b.unknown(&map.unknown_fields, "map");
    let title = xml(map.name.as_deref().unwrap_or_default())?;
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<qgis version=\"{QGIS_BASELINE_VERSION}\" projectname=\"{title}\"><homePath path=\"\"/><title>{title}</title>"
    );
    let mut tree = String::new();
    let mut project_properties = String::new();
    let mut frame_layers: Vec<Vec<crate::output::qgis_frames::FrameLayerRef>> = Vec::new();
    if let Some((selected_index, frame)) = selected {
        let frame_location = format!("frame_{selected_index}");
        b.unknown(&frame.unknown_fields, &frame_location);
        let (srs, known) = b.crs(frame.crs.as_ref(), &frame_location)?;
        let extent = b.extent(frame.extent, known, &frame_location)?;
        write!(out, "<projectCrs>{srs}</projectCrs>").unwrap();
        if let Some(e) = extent {
            write!(out, "<ProjectViewSettings rotation=\"0\" UseProjectScales=\"0\"><DefaultViewExtent xmin=\"{}\" ymin=\"{}\" xmax=\"{}\" ymax=\"{}\">{srs}</DefaultViewExtent></ProjectViewSettings>", e.xmin,e.ymin,e.xmax,e.ymax).unwrap();
        }
        write!(project_properties, "<properties name=\"mxd2qgz\"><properties name=\"frameName\" type=\"QString\">{}</properties>", xml(&frame.name)?).unwrap();
        if let Some(crs) = &frame.crs {
            write!(
                project_properties,
                "<properties name=\"sourceCrs\" type=\"QString\">{}</properties>",
                xml(&crs.definition)?
            )
            .unwrap();
        }
        if let Some(e) = frame.extent {
            write!(
                project_properties,
                "<properties name=\"sourceExtent\" type=\"QString\">{},{},{},{}</properties>",
                e.xmin, e.ymin, e.xmax, e.ymax
            )
            .unwrap();
        } else {
            b.warn(
                "missing-extent",
                &frame_location,
                "未提供主画布范围，交由 QGIS 决定初始视图",
            );
        }
        project_properties.push_str("</properties>");
        for (index, other) in map.frames.iter().enumerate() {
            if index != selected_index
                && crate::output::qgis_frames::frame_crs_differs(frame, other)
            {
                b.warn_owned(
                    "frame-crs-differs",
                    &format!("frame_{index}"),
                    "该框的坐标系与主画布不同；未写出其坐标系，图层按数据源自身坐标系加载"
                        .to_owned(),
                );
            }
        }
        // 所有数据框都生成真实 maplayer；QGIS readLayerXml 只接受长度大于
        // 10 的 ID（`mxd2qgz_frame_0_0` 满足），短 ID 会被随机替换。
        let (frame_tree, layers) = write_frames(&mut b, map, selected_index)?;
        tree = frame_tree;
        frame_layers = layers;
        b.warn(
            "source-order",
            &frame_location,
            "按模型顺序映射图层树，自上而下；QGIS 4.4 实测默认把树序首项绘制在最上层，\
             与 ArcMap 目录顺序一致，故不额外反转；源流内顺序是否等于目录顺序仍未经\
             ArcMap 运行取证",
        );
    } else {
        out.push_str("<projectCrs><spatialrefsys/></projectCrs>");
        b.warn(
            "empty-map",
            "map",
            "模型没有数据框，输出空工程且不指定坐标系",
        );
    }
    // QGIS 4.2 仍以此兼容属性决定是否读取 projectCrs，仅写 projectCrs 不够。
    write!(out, "<layer-tree-group name=\"\" checked=\"Qt::Checked\" expanded=\"1\">{tree}<custom-order enabled=\"0\"/></layer-tree-group><projectlayers>{}</projectlayers><properties name=\"properties\"><properties name=\"Paths\"><properties name=\"Absolute\" type=\"bool\">false</properties></properties><properties name=\"SpatialRefSys\"><properties name=\"ProjectionsEnabled\" type=\"int\">1</properties></properties>{project_properties}</properties>", b.layers).unwrap();
    // 布局段按 QGIS 4.4 实测顺序放在 <properties> 之后；没有布局时不写。
    let layout = crate::output::qgis_layout::layout_xml_with_diagnostics(
        map.layout.as_ref(),
        selected.map(|(index, _)| index),
        &frame_layers,
    )
    .map_err(invalid)?;
    for diagnostic in &layout.diagnostics {
        let (code, message) = split_diagnostic(diagnostic);
        b.warn_owned(code, "map", message);
    }
    if let Some(layout) = layout.xml {
        out.push_str(&layout);
    }
    out.push_str("</qgis>\n");
    Ok(QgsOutput {
        xml: out,
        diagnostics: b.diagnostics,
    })
}

fn archive<W: Write + Seek>(sink: W, xml: &str) -> io::Result<()> {
    let mut zip = ZipWriter::new(sink);
    zip.start_file(
        "project.qgs",
        SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
    )
    .map_err(io::Error::other)?;
    zip.write_all(xml.as_bytes())?;
    zip.finish().map_err(io::Error::other)?;
    Ok(())
}

/// 完成序列化后在目标同目录写临时文件，成功后发布；失败自动删除临时文件。
/// 返回的诊断是输出合同的一部分，调用方必须展示或保存。
pub fn write_project(
    map: &Map,
    destination: &Path,
    options: &WriteOptions,
) -> io::Result<Vec<Diagnostic>> {
    let extension = destination
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if extension != "qgs" && extension != "qgz" {
        return Err(invalid("输出扩展名必须为 .qgs 或 .qgz"));
    }
    let destination = std::path::absolute(destination)?;
    let parent = destination
        .parent()
        .ok_or_else(|| invalid("输出文件缺少父目录"))?;
    let directory = parent
        .to_str()
        .ok_or_else(|| invalid("输出目录不是 UTF-8"))?;
    if !options.overwrite && destination.symlink_metadata().is_ok() {
        return Err(io::Error::new(
            ErrorKind::AlreadyExists,
            "输出已存在，默认禁止覆盖",
        ));
    }
    let rendered = to_qgs(map, options, directory)?;
    let mut temporary = tempfile::Builder::new()
        .prefix(".mxd2qgz-")
        .tempfile_in(parent)?;
    if extension == "qgz" {
        archive(&mut temporary, &rendered.xml)?;
    } else {
        temporary.write_all(rendered.xml.as_bytes())?;
    }
    temporary.as_file_mut().sync_all()?;
    let result = if options.overwrite {
        temporary.persist(&destination)
    } else {
        temporary.persist_noclobber(&destination)
    };
    result.map_err(|error| error.error)?;
    Ok(rendered.diagnostics)
}
