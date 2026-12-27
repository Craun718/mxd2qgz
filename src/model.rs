//! Intermediate map representation. All source locations are stream-relative.

mod labels;
mod layout;
mod raster;
mod symbols;

pub use labels::*;
pub use layout::*;
pub use raster::*;
pub use symbols::*;

/// Location and bytes of an input field that has not been interpreted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownField {
    pub stream: String,
    pub offset: u64,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Map {
    pub name: Option<String>,
    /// Data frames in source order.
    pub frames: Vec<DataFrame>,
    /// 页面布局；`None` = 源没有可解析的 `/PageLayout`、布局未读完或没有
    /// 可投影的元素。
    pub layout: Option<Layout>,
    pub unknown_fields: Vec<UnknownField>,
}
#[derive(Debug, Clone, PartialEq)]
pub struct DataFrame {
    pub name: String,
    /// 源数据框的第二名称字段（10.1 Map::Load 第 3 步确认）；没有该字段
    /// 证据的解析路径保留为 `None`。
    pub secondary_name: Option<String>,
    /// Children in source order; no rendering order is assumed.
    pub children: Vec<LayerNode>,
    pub crs: Option<CoordinateSystem>,
    pub extent: Option<Extent>,
    pub unknown_fields: Vec<UnknownField>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LayerNode {
    Group(LayerGroup),
    Layer(Layer),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayerGroup {
    pub name: String,
    pub visible: bool,
    pub children: Vec<LayerNode>,
    /// 子图层无法写出时是否保留占位条目并继续；用于附带的底图图层组。
    pub degrade_unwritable_children: bool,
    pub unknown_fields: Vec<UnknownField>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Layer {
    pub name: String,
    /// 图层条目在 `/Maps` 流内的字节偏移；`None` = 构造模型或条目未记录。
    /// 诊断用它定位未转换或近似转换的源对象，不参与写出。
    pub source_offset: Option<u64>,
    pub visible: bool,
    /// 源图层的类别；决定 QGIS 工程中的 maplayer 类型与数据提供者。
    pub kind: LayerKind,
    pub source: Option<DataSource>,
    /// Ordered saved names used to build a composite raster.
    pub raster_band_sources: Vec<RasterBandSource>,
    /// 源图层的绘制描述（渲染器与符号），仅保留解析器已确认的字段；
    /// `None` = 解析器未到达渲染器槽、类未闭合或体在槽内停止。
    pub drawing: Option<Drawing>,
    /// 栅格图层的渲染描述，仅保留解析器已确认的字段；与矢量 `drawing`
    /// 分列，避免符号维度与栅格波段混淆。`None` = 没有可映射的已确认
    /// 渲染器（槽为空、体未闭合或类未识别）。
    pub raster_drawing: Option<RasterDrawing>,
    /// 标注配置；`None` = 没有可映射的已确认标注信息。
    pub labeling: Option<Labeling>,
    pub crs: Option<CoordinateSystem>,
    pub extent: Option<Extent>,
    pub unknown_fields: Vec<UnknownField>,
}
/// 源图层类别。栅格图层数据源经 GDAL 打开，矢量图层经 OGR 打开。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerKind {
    Vector,
    Raster,
}

/// A saved raster name and the source fields resolved from that entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterBandSource {
    pub class_id: [u8; 16],
    pub object_key: u32,
    /// Band name as used for lookup within the dataset, when known.
    pub band_name: Option<String>,
    /// Ordered zero-based indices from a saved band collection, when available.
    pub band_indices: Option<Vec<i32>>,
    pub source: Option<DataSource>,
}

/// Source details as recorded; paths are not resolved or normalized here.
///
/// `path` 是 MXD 工作空间路径原文（目录，或旧构造模型中的 `.shp` 文件路径），
/// `connection` 是工作空间内的数据集名。写出层按 `workspace_factory` 判定
/// 数据源类型：工厂类命中 Shapefile / FileGDB 时以「工作空间 + 数据集名」
/// 组合 URI；没有工厂信息时回退到把 `path` 当作独立的 `.shp` 路径。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataSource {
    pub provider: Option<String>,
    pub path: Option<String>,
    pub connection: Option<String>,
    /// WorkspaceName 体中的工作空间工厂 CLSID（16 字节内存序，原样保留）。
    /// `None` = 槽位无工厂字段（旧模型或读取器未到达）。
    pub workspace_factory: Option<[u8; 16]>,
    pub unknown_fields: Vec<UnknownField>,
}

/// Preserve the source definition without assuming an authority or syntax.
#[derive(Debug, Clone, PartialEq)]
pub struct CoordinateSystem {
    pub definition: String,
    /// ProjectedCoordinateSystem 对象体中已读取的非 WKT 字段；其他坐标系类型
    /// 或没有相应版本字段时为 `None`。
    pub projected: Option<ProjectedCoordinateSystem>,
    pub unknown_fields: Vec<UnknownField>,
}

/// ProjectedCoordinateSystem 已读取字段的中间模型表示。
///
/// 所有值均按源数据保留；域字符串保留原始字节，标志与 double 保留原值。
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectedCoordinateSystem {
    pub save_version: u16,
    /// 4 个域字符串原始字节及垂向域标志（保存版本 >2）。
    pub domains: Option<[Vec<u8>; 4]>,
    pub vertical_flag: Option<u8>,
    /// 精度标志与 7 个原始 double（保存版本 >=4）。
    pub precision_flags: Option<u16>,
    pub precision_doubles: Option<[f64; 7]>,
    /// 末尾 3 个原始 double（保存版本 >=5）。
    pub trailing_doubles: Option<[f64; 3]>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Extent {
    pub xmin: f64,
    pub ymin: f64,
    pub xmax: f64,
    pub ymax: f64,
}
