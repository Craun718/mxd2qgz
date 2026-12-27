//! 构造模型输出层，不读取 MXD。数据源 URI 按模型携带的工作空间工厂 CLSID
//! 构造，坐标系按模型给出的 ESRI WKT 或 EPSG 简写写出；不推断源格式语义。
//!
//! 本文件是写出层的模块根：保留输出合同（`WriteOptions`、`Diagnostic`、
//! `QgsOutput`）与组装流程（`to_qgs`、`write_project`）；XML 转义、数据源
//! URI、图层树、坐标系、多数据框与归档分别在 `xml`、`sources`、`layers`、
//! `crs`、`frames`、`archive` 子模块中实现。图片标记符号的内嵌图像由
//! `qgis_symbols::ImageRegistry` 登记为侧车文件：`to_qgs` 在 `QgsOutput.images`
//! 中返回相对路径与字节，`write_project` 在发布工程前把它们写到
//! `{输出文件主干}_images/`。

mod archive;
mod crs;
mod frames;
mod images;
mod layers;
mod sources;
mod xml;

use crate::model::*;
use crate::output::qgis_symbols::ImageRegistry;
use crate::output::source_path;
use std::fmt::Write as _;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use archive::archive;
pub(super) use crs::spatial_ref_sys_xml;
pub use frames::frame_layer_ids;
use frames::{split_diagnostic, write_frames};
pub use sources::{
    FILE_GDB_WORKSPACE_FACTORY_CLASS_ID, RASTER_WORKSPACE_FACTORY_CLASS_ID,
    SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID,
};
use xml::xml;

pub const QGIS_BASELINE_VERSION: &str = "4.2.3-Belém do Pará";

#[derive(Debug, Clone)]
pub struct WriteOptions {
    /// 源 MXD 所在绝对目录；允许 Windows 盘符、UNC 或 POSIX 语法。
    pub source_directory: String,
    /// 默认禁止覆盖；开启后只在完整临时文件写入成功后替换目标。
    pub overwrite: bool,
    /// 多数据框时的主画布选择；未选框以未勾选的图层树组保留层级。
    pub frame_selection: crate::output::qgis_frames::FrameSelection,
    /// 侧车图片目录名（相对工程文件所在目录，如 `demo_images`）；`None` 表示
    /// 图片与工程文件同目录。`write_project` 忽略此值，按输出文件主干设为
    /// `{主干}_images`。
    pub image_prefix: Option<String>,
}

impl WriteOptions {
    pub fn new(source_directory: impl Into<String>) -> Self {
        Self {
            source_directory: source_directory.into(),
            overwrite: false,
            frame_selection: Default::default(),
            image_prefix: None,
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
    /// 图片标记符号的侧车图片：(相对工程文件的路径, 字节)。调用方须把这些
    /// 文件写到工程文件所在目录，`imageFile` 才能解析。
    pub images: Vec<(String, Vec<u8>)>,
}

pub(super) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(ErrorKind::InvalidInput, message.into())
}

pub(super) struct Builder<'a> {
    pub(super) options: &'a WriteOptions,
    pub(super) output_directory: &'a str,
    pub(super) diagnostics: Vec<Diagnostic>,
    pub(super) layers: String,
    pub(super) layer_count: usize,
    /// 当前数据框已生成的真实图层引用（布局地图项绑定用）；每框写完后由
    /// 调用方取走。
    pub(super) layer_refs: Vec<crate::output::qgis_frames::FrameLayerRef>,
    /// 整个工程共用的侧车图片登记；同一字节只登记一个文件。
    pub(super) images: ImageRegistry,
}

impl Builder<'_> {
    pub(super) fn warn(&mut self, code: &'static str, location: &str, message: &'static str) {
        self.warn_owned(code, location, message.to_owned());
    }

    pub(super) fn warn_owned(&mut self, code: &'static str, location: &str, message: String) {
        self.diagnostics.push(Diagnostic {
            code,
            location: location.into(),
            message,
        });
    }

    pub(super) fn unknown(&mut self, fields: &[UnknownField], location: &str) {
        if !fields.is_empty() {
            self.warn(
                "unknown-fields",
                location,
                "模型含未解释字节，未写入 QGIS 工程；原模型须另行保留",
            );
        }
    }
}

/// 只生成 XML，便于独立测试；输出目录须使用目标平台的绝对路径语法。
///
/// 多数据框时按 `options.frame_selection` 选一个主画布；其余框的图层同样
/// 生成为真实 `maplayer`，放入未勾选的图层树组并产生 `frame-not-selected`
/// 诊断，不静默丢弃。布局地图项按数据框绑定这些图层（见 `qgis_layout`）。
/// 图片标记符号的侧车图片按 `options.image_prefix` 命名并在
/// [`QgsOutput::images`] 中返回；目录名只允许单个路径段。
pub fn to_qgs(map: &Map, options: &WriteOptions, output_directory: &str) -> io::Result<QgsOutput> {
    let image_prefix = match options.image_prefix.as_deref() {
        Some(prefix) => image_directory_name(prefix)?,
        None => String::new(),
    };
    render_qgs(map, options, output_directory, image_prefix)
}

fn render_qgs(
    map: &Map,
    options: &WriteOptions,
    output_directory: &str,
    image_prefix: String,
) -> io::Result<QgsOutput> {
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
        images: ImageRegistry::new(image_prefix),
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
                    "工程主画布沿用所选数据框的坐标系；该框图层按自身数据源的坐标系解释".to_owned(),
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
        &mut b.images,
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
        images: b.images.into_images(),
    })
}

/// 侧车图片目录名必须是单个路径段：不能为空、不能含分隔符或向上引用。
fn image_directory_name(prefix: &str) -> io::Result<String> {
    if prefix.is_empty() || prefix == "." || prefix == ".." || prefix.contains(['/', '\\', '\0']) {
        return Err(invalid(
            "image_prefix 必须是单个目录名，不能为空或含路径分隔符",
        ));
    }
    Ok(prefix.to_owned())
}

/// 完成序列化后在目标同目录写临时文件，成功后发布；失败自动删除临时文件。
/// 图片标记符号的侧车图片在发布工程前写到 `{输出文件主干}_images/`
/// （先写临时文件再重命名）；写图片或发布工程失败都清理本次写入的图片，
/// 不留下引用缺失图片的工程。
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
    let stem = destination
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| invalid("输出文件名不是 UTF-8"))?;
    let image_prefix = image_directory_name(&format!("{stem}_images"))?;
    let mut rendered = render_qgs(map, options, directory, image_prefix.clone())?;
    let mut image_generation = None;
    let sidecar = match images::write_sidecar_images(parent, &rendered.images) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            // 旧图片可能仍被同名工程引用，将本次图片写到独立子目录。
            let generation = tempfile::Builder::new()
                .prefix("export-")
                .tempdir_in(parent.join(&image_prefix))?;
            let generation_name = generation
                .path()
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| invalid("侧车图片子目录名不是 UTF-8"))?;
            let prefix = format!("{image_prefix}/{generation_name}");
            rendered = render_qgs(map, options, directory, prefix)?;
            let sidecar = images::write_sidecar_images(parent, &rendered.images)?;
            image_generation = Some(generation);
            sidecar
        }
        result => result?,
    };
    let result = (|| -> io::Result<()> {
        let mut temporary = tempfile::Builder::new()
            .prefix(".mxd2qgz-")
            .tempfile_in(parent)?;
        if extension == "qgz" {
            archive(&mut temporary, &rendered.xml)?;
        } else {
            temporary.write_all(rendered.xml.as_bytes())?;
        }
        temporary.as_file_mut().sync_all()?;
        if options.overwrite {
            temporary.persist(&destination)
        } else {
            temporary.persist_noclobber(&destination)
        }
        .map_err(|error| error.error)?;
        Ok(())
    })();
    if let Err(error) = result {
        sidecar.cleanup();
        return Err(error);
    }
    if let Some(generation) = image_generation {
        let _ = generation.keep();
    }
    Ok(rendered.diagnostics)
}
