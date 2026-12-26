//! Intermediate map representation. All source locations are stream-relative.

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

/// 页面布局。仅保留解析器已确认的元素；比例尺文本、比例线、地图
/// 标题等尚未映射的元素不进入模型。
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// 布局名称；源没有可确认的名称字段时为 `None`。
    pub name: Option<String>,
    /// 页面尺寸；源页面扩展或打印设置未读到时为 `None`。
    pub page: Option<PageSize>,
    /// 布局元素，按源元素顺序排列。
    pub items: Vec<LayoutItem>,
}

/// 页面尺寸与单位。数值保留源页面单位；样本观察为厘米（A4 横向
/// 29.7 × 21.0），单位本身尚未由 10.1 原生取证确认。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: f64,
    pub height: f64,
    pub unit: PageUnit,
}

/// 布局页面与元素几何的源单位。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageUnit {
    /// 样本页面尺寸与元素几何均按厘米解释（A4 横向 29.7 × 21.0 与
    /// 参考样本相容）；原生 `IPage::Units` 的持久化字段尚未定位。
    Centimeters,
}

/// 布局元素。
#[derive(Debug, Clone, PartialEq)]
pub enum LayoutItem {
    MapFrame(MapFrameItem),
    Text(TextItem),
    Legend(LegendItem),
    ScaleBar(ScaleBarItem),
    NorthArrow(NorthArrowItem),
    Picture(PictureItem),
    Shape(ShapeItem),
}

/// 布局中的地图框。位置与大小为页面单位下的轴对齐包围盒，坐标系原点
/// 与页面方向按源几何原样保留，写出层负责换成 QGIS 的毫米与左上原点。
#[derive(Debug, Clone, PartialEq)]
pub struct MapFrameItem {
    /// 源元素名称；空串表示源没有名称。
    pub name: String,
    /// 对应 [`Map::frames`] 的数据框序号；内嵌 Map 无法对应根数据框时为
    /// `None`。
    pub map_frame_index: Option<usize>,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 地图框的显示范围；源没有可确认范围时为 `None`。
    pub extent: Option<Extent>,
    /// 地图框的坐标系；源没有可确认坐标系时为 `None`。
    pub crs: Option<CoordinateSystem>,
}

/// 布局中的文本。位置与大小为页面单位下的轴对齐包围盒；源几何只有
/// 锚点（点）时宽高为 0，由写出层按字号与文本长度估算。
#[derive(Debug, Clone, PartialEq)]
pub struct TextItem {
    /// 源元素名称；空串表示源没有名称。
    pub name: String,
    pub text: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub font: Option<LabelFont>,
    pub color: Option<Color>,
}

/// 布局中的图例。位置与大小为页面单位下的轴对齐包围盒。
#[derive(Debug, Clone, PartialEq)]
pub struct LegendItem {
    /// 源元素名称（MapSurround 共同前缀的名称字段）；空串表示源没有名称。
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 图例关联的数据框序号（装饰物共同前缀的 IMap 回引）；槽为空、
    /// 回引不在 `/Maps` 根循环中或体未解析时为 `None`。
    pub map_frame_index: Option<usize>,
    /// 图例标题（Legend 体的标题字段）；体未读到标题时为 `None`。
    pub title: Option<String>,
}

/// 布局中的比例尺。位置与大小为页面单位下的轴对齐包围盒。
#[derive(Debug, Clone, PartialEq)]
pub struct ScaleBarItem {
    /// 源元素名称（MapSurround 共同前缀的名称字段）；空串表示源没有名称。
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 比例尺关联的数据框序号（装饰物共同前缀的 IMap 回引）；不可用时
    /// 为 `None`。
    pub map_frame_index: Option<usize>,
    /// 比例尺子类基类段的 Divisions 字段（短整型原值）；只有填充比例尺
    /// 子类的字段序已确认名称，其余类为 `None`。
    pub divisions: Option<u32>,
    /// `IScaleBar::Units` 的 `esriUnits` 枚举名称（如 `esriMeters`）；
    /// 未读到或枚举值不在 10.1 类型库中时为 `None`。
    pub units: Option<String>,
    /// `IScaleBar::UnitLabel` 的单位标签原文；未读到时为 `None`。
    pub unit_label: Option<String>,
    /// `IScaleBar::Division`（每个分划的地图单位数）；未读到时为 `None`。
    pub division: Option<f64>,
}

/// 布局中的指北针。位置与大小为页面单位下的轴对齐包围盒；QGIS 侧用
/// 内置指北针 SVG 的图片项表达。
#[derive(Debug, Clone, PartialEq)]
pub struct NorthArrowItem {
    /// 源元素名称（MapSurround 共同前缀的名称字段）；空串表示源没有名称。
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// 布局中的图片。位置与大小为页面单位下的轴对齐包围盒。
#[derive(Debug, Clone, PartialEq)]
pub struct PictureItem {
    /// 源元素名称（ElementProperties 的名称字段）；空串表示源没有名称。
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 内嵌图像字节；只承接魔数可识别为 PNG/JPEG/BMP 的位图。
    pub image: PictureImage,
    /// 旋转角度（度）。图片元素体中没有已对位的旋转字段，当前恒为
    /// `None`；保留字段供后续按几何取证接入。
    pub rotation: Option<f64>,
}

/// 布局形状元素的几何种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeKind {
    /// QGIS `QgsLayoutItemShape` 没有单独的圆：`CircleElement` 与
    /// `EllipseElement` 都按椭圆写出，正方形包围盒的椭圆即为圆。
    Ellipse,
    Rectangle,
}

impl ShapeKind {
    /// 填充符号缺口的诊断文案类别名，以及部分投影与不可用两个诊断码；
    /// 投影层与写出层共用，保证同一类别只对应一组码。
    pub fn fill_diagnostic(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Rectangle => (
                "矩形",
                "layout-rectangle-fill-partial",
                "layout-rectangle-fill-unavailable",
            ),
            Self::Ellipse => (
                "圆/椭圆",
                "layout-ellipse-fill-partial",
                "layout-ellipse-fill-unavailable",
            ),
        }
    }

    /// QGIS `QgsLayoutItemShape` 的 `shapeType` 取值（QGIS 4.4 实测：
    /// Ellipse=0、Rectangle=1）。
    pub fn qgis_shape_type(self) -> u8 {
        match self {
            Self::Ellipse => 0,
            Self::Rectangle => 1,
        }
    }
}

/// 布局中的矩形、圆或椭圆。位置与大小为 `shape` 几何的轴对齐包围盒。
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeItem {
    /// 源元素名称（ElementProperties 的名称字段）；空串表示源没有名称。
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    /// 形状类别；决定 QGIS `QgsLayoutItemShape` 的 `shapeType`。
    pub kind: ShapeKind,
    /// 填充符号；源槽为空或符号体不可投影时为 `None`。
    pub fill: Option<Symbol>,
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

/// 图层绘制描述。当前只覆盖矢量渲染器；栅格渲染器另列。
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    pub renderer: Renderer,
    /// 渲染器体或其嵌套符号体内读取器停止后未解释的流内位置与原因，
    /// 按出现顺序保留；非空时渲染器仍按已读部分映射并附带近似诊断。
    pub notes: Vec<DrawingNote>,
}

/// 渲染器体内未闭合位置的说明，不改变已读字段的语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DrawingNote {
    /// `/Maps` 流内的偏移。
    pub offset: u64,
    pub reason: String,
}

/// 栅格渲染描述。仅覆盖已确认字段能可靠映射到 QGIS 的渲染器类；
/// 其余类在投影时保留诊断，不进入模型。
#[derive(Debug, Clone, PartialEq)]
pub struct RasterDrawing {
    pub renderer: RasterRenderer,
    /// 投影过程中丢弃或未解释的已读字段说明，按出现顺序保留。
    pub notes: Vec<String>,
}

/// 栅格渲染器。波段号一律保留原生零基索引，写出层负责换成 QGIS 的一基。
#[derive(Debug, Clone, PartialEq)]
pub enum RasterRenderer {
    /// 色表渲染器：离散像元值 → 颜色。`entries` 按源色值数组顺序，
    /// `value` 是色表索引（色表 LONG 数组原值），颜色取自同一序号的
    /// 图例类符号。
    Colormap { entries: Vec<RasterColorEntry> },
    /// RGB 合成：红、绿、蓝波段的零基索引。
    Rgb {
        red_band: i32,
        green_band: i32,
        blue_band: i32,
    },
    /// 灰度拉伸：单个波段的零基索引。
    Stretch {
        band: i32,
        /// `esriRasterStretchTypesEnum` 原值（Load `0x7c97f0d0` 的 tag 3，对象成员
        /// `+0x1b8`，即 `IRasterStretch::StretchType`）。成员名见
        /// `docs/mxd-10.1-raster-renderer.md` 的「拉伸类型枚举与 min/max」。
        stretch_type: i32,
        /// `IRasterStretch::StandardDeviationsParam`（tag 4，`+0x1bc`）；
        /// 仅 `esriRasterStretch_StandardDeviations` 使用。
        standard_deviations: Option<f64>,
        /// `IRasterStretch::Invert`（tag 5，`+0x1e4`）。原生 getter `0x7c97df30`
        /// 返回 `-(value != 0) - 1`，即非零即 `VARIANT_TRUE`；这里按布尔投影。
        invert: Option<bool>,
        /// `IRasterStretch::BackgroundValues`（tag 6，`+0x1dc`；类型库记为
        /// `VARIANT* pBkg`，原生 setter `0x7c97e060` 以 double 读写）。
        background_value: Option<f64>,
        /// 自定义拉伸的 min/max（`IRasterStretchMinMax::CustomStretchMin/Max`，
        /// 对象成员 `+0x208`/`+0x218`）。这两个成员**不进入** RasterStretchRenderer
        /// 的持久化流（Load `0x7c97f0d0` 与 Save `0x7c97f6b0` 均无对应 tag），
        /// 因此投影层恒为 `None`；保留字段以表达写出层的契约。
        min: Option<f64>,
        max: Option<f64>,
    },
}

/// 色表条目。
#[derive(Debug, Clone, PartialEq)]
pub struct RasterColorEntry {
    /// 色表索引原值（原生 LONG 数组元素）。
    pub value: i32,
    pub color: Color,
    /// 图例类标签；源为空串时保留为空。
    pub label: String,
}

/// 矢量渲染器。几何类型由 [`Symbol`] 的维度决定。
#[derive(Debug, Clone, PartialEq)]
pub enum Renderer {
    /// 单一符号：所有要素使用同一符号。
    SingleSymbol { symbol: Symbol },
    /// 唯一值：按 `fields` 的组合值匹配 `classes`；未命中时用 `default`。
    UniqueValues {
        fields: Vec<String>,
        delimiter: String,
        default: Option<Symbol>,
        classes: Vec<SymbolClass>,
    },
    /// 分级色彩：`field` 的值按升序 `breaks` 分级，每级用 `symbols[i]`。
    /// `breaks[i]` 是第 `i` 级的上界（含），共 `breaks.len()` 级。
    ClassBreaks {
        field: String,
        breaks: Vec<f64>,
        symbols: Vec<Symbol>,
    },
}

/// 带标签的符号项（唯一值类的值或分级标签）。
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolClass {
    pub value: String,
    pub label: String,
    pub symbol: Symbol,
}

/// 已确认字段的符号。符号层按源顺序保留，QGIS 侧按层叠顺序写出。
#[derive(Debug, Clone, PartialEq)]
pub struct Symbol {
    pub layers: Vec<SymbolLayer>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SymbolLayer {
    Marker(MarkerSymbol),
    /// 字体标记（CharacterMarkerSymbol）：以字体里的一个字符作为点符号。
    FontMarker(FontMarker),
    /// 图片标记（PictureMarkerSymbol 的内嵌位图）：写出为 QGIS `RasterMarker`，
    /// 图像字节由写出层登记为侧车文件。
    Picture(PictureSymbol),
    /// 图片填充（PictureFillSymbol 的内嵌位图）：写出为 QGIS `RasterFill`，
    /// 图块按 `width`×`height` 平铺。
    PictureFill(PictureFillSymbol),
    /// 图片线（PictureLineSymbol）：沿线的图片填充，写出为 QGIS `RasterLine`。
    PictureLine(PictureLineSymbol),
    /// 渐变填充（GradientFillSymbol）：写出为 QGIS `GradientFill`。
    GradientFill(GradientFillSymbol),
    /// 线填充（LineFillSymbol）：面内按角度与间距重复一条线，写出为 QGIS
    /// `LinePatternFill`，内嵌线符号作为其子符号。
    LinePatternFill(LinePatternFillSymbol),
    /// 点状填充（MarkerFillSymbol）：面内按网格重复一个点符号，写出为 QGIS
    /// `PointPatternFill`，内嵌点符号作为其子符号。
    PointPatternFill(PointPatternFillSymbol),
    /// 制图线（CartographicLineSymbol）：主层写出为 QGIS `SimpleLine`，
    /// 线装饰按位置另写为 `MarkerLine`；刻线模板缩放语义未闭合。
    CartographicLine(CartographicLineSymbol),
    /// 标记线（MarkerLineSymbol）：沿线按固定间隔重复一个点符号，写出为
    /// QGIS `MarkerLine`，内嵌点符号作为其子符号。
    MarkerLine(MarkerLineSymbol),
    /// 箭头标记（ArrowMarkerSymbol）：写出为 QGIS `SimpleMarker` 的
    /// `arrow` 形状；长宽比例无法表达。
    ArrowMarker(ArrowMarkerSymbol),
    /// 点密度填充（DotDensityFillSymbol）：面内的随机点按固定网格近似，
    /// 写出为 QGIS `PointPatternFill`。
    DotDensityFill(DotDensityFillSymbol),
    Line(LineSymbol),
    Fill(FillSymbol),
    /// 解析器已识别但模型未细化的符号层；写出时按未支持处理。
    Unsupported {
        class_id: [u8; 16],
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarkerSymbol {
    pub color: Color,
    /// 点大小（磅）。
    pub size: f64,
    /// `esriSimpleMarkerStyle` 原始值。
    pub style: i32,
    /// 旋转角度（度）。方向未由 10.1 原生取证确认；写出层按 ArcObjects 与
    /// QGIS 公开文档均为顺时针的假设直通。
    pub angle: f64,
    pub x_offset: f64,
    pub y_offset: f64,
    /// 轮廓宽（磅）；`None` = 源无轮廓。
    pub outline_width: Option<f64>,
    pub outline_color: Option<Color>,
}

/// 字体标记符号层（`ICharacterMarkerSymbol`）。
#[derive(Debug, Clone, PartialEq)]
pub struct FontMarker {
    pub color: Color,
    pub font: LabelFont,
    /// `ICharacterMarkerSymbol::CharacterIndex`；写出时按 Unicode 码点转成字符。
    pub character_index: u32,
    /// 字符大小（磅，`IMarkerSymbol::Size`）。
    pub size_pt: f64,
    /// 旋转角度（度）；方向语义同 [`MarkerSymbol::angle`]。
    pub angle: f64,
    pub x_offset: f64,
    pub y_offset: f64,
}

/// 图片标记符号层（`IPictureMarkerSymbol` 的内嵌图像）。
#[derive(Debug, Clone, PartialEq)]
pub struct PictureSymbol {
    pub image: PictureImage,
    /// 点大小（磅，`IMarkerSymbol::Size`）。
    pub size: f64,
    /// 旋转角度（度）；方向语义同 [`MarkerSymbol::angle`]。
    pub angle: f64,
    pub x_offset: f64,
    pub y_offset: f64,
}

/// 图片填充符号层（`IPictureFillSymbol` 的内嵌图像）。
///
/// 几何字段按 DisplayCore.dll 10.1 的 getter 对位（见
/// `docs/arcmap-10.1-display-symbols-round2.md`「图片填充的几何属性」）：
/// 流内七个 double 依次为 Angle、XScale、YScale、XOffset、YOffset、
/// XSeparation、YSeparation；单位按 ArcObjects 约定取磅，未由 10.1 绘制
/// 路径逐项确认。
#[derive(Debug, Clone, PartialEq)]
pub struct PictureFillSymbol {
    pub image: PictureImage,
    /// 图片的原始宽高（磅）：取 Save 时由 DisplayCore `0x6eb73580` 计算
    /// 并写入流、Load 读后即弃的两个 double；为 0 或非法时按 96 dpi 的
    /// 像素尺寸推算。
    pub image_width: f64,
    pub image_height: f64,
    /// 图块 X/Y 缩放（`XScale`/`YScale`，1.0 为原始尺寸）。
    pub x_scale: f64,
    pub y_scale: f64,
    /// 图块角度（`Angle`，度）。方向语义同 [`MarkerSymbol::angle`]。
    pub angle: f64,
    /// 图块原点的 X/Y 偏移（`XOffset`/`YOffset`）。
    pub x_offset: f64,
    pub y_offset: f64,
    /// 图块间 X/Y 间距（`XSeparation`/`YSeparation`）。
    pub x_separation: f64,
    pub y_separation: f64,
}

/// 图片线符号层（`IPictureLineSymbol`）：沿折线平铺内嵌的图片填充。
#[derive(Debug, Clone, PartialEq)]
pub struct PictureLineSymbol {
    /// 内嵌的图片填充（图像与图块几何）。
    pub fill: PictureFillSymbol,
    /// 线宽（`Width`，磅）。
    pub width: f64,
    /// 线偏移（`Offset`，磅）。
    pub offset: f64,
    /// `Rotate` 原始字节是否非零；绘制含义未由原生取证确认，只保留不映射。
    pub rotate: bool,
}

/// 渐变填充符号层（`IGradientFillSymbol`）。
///
/// 色带已展开为按位置升序的停靠点：`AlgorithmicColorRamp` 为起止两色
/// （0.0 与 1.0），`PresetColorRamp` 为等距的 N 色，`MultiPartColorRamp`
/// 按子渐变权重把各段停靠点接到同一条 0..1 轴上。`RandomColorRamp` 由
/// 随机种子在运行期生成颜色，没有可保存的停靠点，不投影。
#[derive(Debug, Clone, PartialEq)]
pub struct GradientFillSymbol {
    /// 色带停靠点 `(位置 0..1, 颜色)`，至少两项。
    pub stops: Vec<(f64, Color)>,
    /// `GradientAngle`（度）。
    pub angle: f64,
    /// `GradientPercentage`：ArcObjects 文档称其为渐变占要素的百分比
    /// （Buffered/Rectangular/Circular 样式下的幅度），QGIS 无对应属性，
    /// 只保留不写出。
    pub percentage: f64,
    /// `IntervalCount`；为 `None` 表示体在它之前停止。
    pub interval_count: Option<i32>,
    /// `esriGradientFillStyle` 原始值（0 Linear、1 Rectangular、2 Circular、
    /// 3 Buffered）。
    pub style: Option<i32>,
}

/// 线填充符号层（`ILineFillSymbol`）：三个连续 double 依次为 Angle、
/// Offset、Separation。
#[derive(Debug, Clone, PartialEq)]
pub struct LinePatternFillSymbol {
    /// 填充线符号（`ILineFillSymbol::LineSymbol`），递归投影结果。
    pub line: Symbol,
    pub angle: f64,
    pub offset: f64,
    /// 相邻线之间的距离（磅）。
    pub separation: f64,
}

/// 点状填充符号层（`IMarkerFillSymbol`）。
#[derive(Debug, Clone, PartialEq)]
pub struct PointPatternFillSymbol {
    /// 填充点符号（`IMarkerFillSymbol::MarkerSymbol`），递归投影结果。
    pub marker: Symbol,
    pub x_offset: f64,
    pub y_offset: f64,
    /// 网格单元的 X/Y 尺寸（磅）。
    pub x_separation: f64,
    pub y_separation: f64,
    /// `esriMarkerFillStyle` 原始值（0 Grid、1 Random）。
    pub style: i32,
    /// `GridAngle`（度）；为 `None` 表示体在它之前停止。
    pub grid_angle: Option<f64>,
}

/// `esriLineCapStyle`（10.1 esriDisplay.olb：0 `esriLCSButt`、1
/// `esriLCSRound`、2 `esriLCSSquare`；setter `0x6ebbcb80` 原样存储、无范围
/// 校验，其他数值不在枚举内）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineCap {
    Butt,
    Round,
    Square,
}

impl LineCap {
    /// 由类型库数值构造；不在枚举内的值返回 `None`。
    pub fn from_raw(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Butt),
            1 => Some(Self::Round),
            2 => Some(Self::Square),
            _ => None,
        }
    }
}

/// `esriLineJoinStyle`（10.1 esriDisplay.olb：0 `esriLJSMitre`、1
/// `esriLJSRound`、2 `esriLJSBevel`；setter `0x6eb61cc0` 同族的原样存储）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineJoin {
    Miter,
    Round,
    Bevel,
}

impl LineJoin {
    /// 由类型库数值构造；不在枚举内的值返回 `None`。
    pub fn from_raw(value: i32) -> Option<Self> {
        match value {
            0 => Some(Self::Miter),
            1 => Some(Self::Round),
            2 => Some(Self::Bevel),
            _ => None,
        }
    }
}

/// 线型模板（`ITemplate`）的原始图案：`Interval` 与每个图案元素的
/// `(mark, gap)`。
///
/// 字段身份由 10.1 getter 对位（`Interval` getter `0x6eba9f50` 读接口 +8，
/// `GetPatternElement` `0x6eb86fa0` 按 index×16 取 mark 与 gap），但
/// `Interval` 如何缩放 mark/gap、单位是否为磅均未在静态导出中找到消费方，
/// 写出层不据此生成虚线。
#[derive(Debug, Clone, PartialEq)]
pub struct LineTemplate {
    pub interval: f64,
    pub marks: Vec<[f64; 2]>,
}

/// 标记线的放置方式（与 QGIS `MarkerLine` 的放置位对应）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerLinePlacement {
    Interval,
    Vertex,
    FirstVertex,
    LastVertex,
    CentralPoint,
}

/// 标记线的沿线起点偏移。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MarkerLineOffset {
    /// 磅值；写出层折算为毫米。
    Points(f64),
    /// 沿线长度比例；写出层用几何长度表达式动态计算。
    Fraction(f64),
}

/// 线装饰的单个位置元素；字段身份见 `SimpleLineDecorationElement`。
#[derive(Debug, Clone, PartialEq)]
pub struct LineDecorationElement {
    pub marker: Symbol,
    /// `PositionAsRatio=true` 时为沿线 0..1 比例；否则为沿线绝对距离。
    pub positions: Vec<f64>,
    pub position_as_ratio: bool,
    pub rotate: bool,
    /// 数值位置为 0 的标记翻转；与 [`Self::flip_all`] 同时为真时抵消。
    pub flip_first: bool,
    pub flip_all: bool,
}

/// 制图线符号层（`ICartographicLineSymbol`）。
///
/// 流内标量依次为 Cap、Join、Width、Flip、Offset，其后是颜色槽与模板 /
/// 线装饰槽，再后是 ROP2、MapLevel、DecorationOnTop、LineStartOffset 与
/// MiterLimit（见 `docs/arcmap-10.1-display-tails.md`「制图线、刻线与标记线
/// 的属性」）。`MiterLimit` 在体停止于装饰槽时为 `None`。
#[derive(Debug, Clone, PartialEq)]
pub struct CartographicLineSymbol {
    pub color: Color,
    /// 线宽（`Width`，磅）。
    pub width: f64,
    /// `Cap`；不在 `esriLineCapStyle` 内的数值为 `None`。
    pub cap: Option<LineCap>,
    /// `Join`；不在 `esriLineJoinStyle` 内的数值为 `None`。
    pub join: Option<LineJoin>,
    /// 线偏移（`Offset`，磅）。
    pub offset: f64,
    /// `Flip` 原始字节是否非零；只保留不写出。
    pub flip: bool,
    /// `MiterLimit`；为 `None` 表示体在装饰槽处停止。
    pub miter_limit: Option<f64>,
    /// `LineStartOffset`（体停止时为 `None`）；只保留不写出。
    pub line_start_offset: Option<f64>,
    /// `DecorationOnTop`（体停止时为 `None`）；控制线装饰层与主线的上下顺序。
    pub decoration_on_top: Option<bool>,
    /// 刻线模板；槽为空或回引时为 `None`。
    pub template: Option<LineTemplate>,
    pub line_decoration: Vec<LineDecorationElement>,
}

/// 标记线符号层（`IMarkerLineSymbol`）。
///
/// 流内标记槽之前是 Flip 与 Offset；标记间隔取自模板的 `ITemplate::Interval`
/// （getter 对位同 [`LineTemplate`]）。模板槽为空或回引时无法得到间隔，
/// 不构造本层。线装饰另写为 `MarkerLine` 层。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerLineSymbol {
    /// 沿线重复的点符号（`IMarkerLineSymbol::MarkerSymbol`），递归投影结果。
    pub marker: Symbol,
    /// 相邻标记的间距（模板 `Interval`，磅）；非 `Interval` 放置时为 0。
    pub interval: f64,
    /// 线偏移（`Offset`，磅）。
    pub offset: f64,
    /// `Flip` 原始字节是否非零；只保留不写出。
    pub flip: bool,
    /// 模板是否含空段或多个图案元素（标记沿线的具体落点未映射）。
    pub template_pattern: bool,
    pub line_decoration: Vec<LineDecorationElement>,
    /// 主标记线没有流内旋转字段；线装饰取 `ISimpleLineDecorationElement::Rotate`。
    pub rotate_along_line: Option<bool>,
    pub placements: Vec<MarkerLinePlacement>,
    /// 沿线起点偏移；仅 `FirstVertex` 等放置使用。
    pub offset_along_line: MarkerLineOffset,
}

/// 箭头标记符号层（`IArrowMarkerSymbol`）。
#[derive(Debug, Clone, PartialEq)]
pub struct ArrowMarkerSymbol {
    pub color: Color,
    /// 箭头长（`Length`，磅，沿未旋转的 x 轴）。
    pub length: f64,
    /// 箭头宽（`Width`，磅）。
    pub width: f64,
    /// `IMarkerSymbol::Size`：10.1 的 Size getter `0x6eb3e230` 比较 Length
    /// 与 Width 取较大者，没有独立持久化字段。
    pub size: f64,
    /// `Style` 原始值（10.1 类型库只有 0 `esriAMSPlain`）。
    pub style: i32,
    /// 旋转角度（度）；方向语义同 [`MarkerSymbol::angle`]。
    pub angle: f64,
    pub x_offset: f64,
    pub y_offset: f64,
}

/// 点密度填充符号层（`IDotDensityFillSymbol`）。
///
/// 点的数量由渲染器的取值字段决定，符号本身只有每个标记的 `DotCount`
/// 原始整数；QGIS 没有按字段值生成随机点的填充层，写出层以固定网格
/// 近似。
#[derive(Debug, Clone, PartialEq)]
pub struct DotDensityFillSymbol {
    /// 点标记数组（按流内顺序递归投影）；写出只用第一个。
    pub markers: Vec<Symbol>,
    /// 各标记的 `DotCount` 原始整数；体停止时为 `None`。
    pub dot_counts: Option<Vec<i32>>,
    /// `DotSize`（磅）。
    pub dot_size: f64,
    /// `DotSpacing`（磅）。
    pub dot_spacing: f64,
    /// `FixedPlacement` 原始字节是否非零。
    pub fixed_placement: bool,
    /// `UseMasking` 原始字节是否非零。
    pub use_masking: bool,
    /// `ExcludeMask`；体在轮廓槽停止时为 `None`。
    pub exclude_mask: Option<bool>,
    /// `BackgroundColor`；槽为空、回引或不可换算时为 `None`。
    pub background_color: Option<Color>,
    /// 轮廓槽是否含线层；轮廓紧随填充层写出。
    pub has_outline: bool,
}

/// 图片标记的图像来源；目前只承接流内嵌的字节块。
#[derive(Debug, Clone, PartialEq)]
pub enum PictureImage {
    /// 内嵌图像字节；`format` 由文件魔数识别，不是 ArcMap 的编码标记。
    Bytes {
        format: PictureFormat,
        data: Vec<u8>,
    },
}

/// 写出层能落盘的图像格式（按魔数识别）。EMF/WMF 等矢量格式保留为未支持。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PictureFormat {
    Png,
    Jpeg,
    Bmp,
}

impl PictureFormat {
    /// 侧车文件扩展名（不含点）。
    pub fn extension(self) -> &'static str {
        match self {
            PictureFormat::Png => "png",
            PictureFormat::Jpeg => "jpg",
            PictureFormat::Bmp => "bmp",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LineSymbol {
    pub color: Color,
    /// 线宽（磅）。
    pub width: f64,
    /// `esriSimpleLineStyle` 原始值。
    pub style: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FillSymbol {
    pub color: Color,
    /// `esriSimpleFillStyle` 原始值。
    pub style: i32,
    /// 轮廓线符号；`None` = 源无轮廓或轮廓不是简单线。
    pub outline: Option<LineSymbol>,
}

/// 由 IColor 槽已确认字段换算的颜色。`alpha` 为不透明度：255 完全不透明。
///
/// RGB 分支（flag≠0）直接取低三字节；CIELAB 分支（flag=0）与 CMYK 分支
/// 的色域转换未闭合，保留为 [`Color::Unsupported`]。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Rgb {
        r: u8,
        g: u8,
        b: u8,
        alpha: u8,
    },
    /// 已读到颜色体但颜色空间未换算；`description` 说明来源。
    Unsupported {
        description: &'static str,
    },
}

/// 标注配置（仅已确认字段）。
#[derive(Debug, Clone, PartialEq)]
pub struct Labeling {
    /// 图层级标注开关（IGeoFeatureLayer::DisplayAnnotation）。
    pub enabled: bool,
    pub classes: Vec<LabelClass>,
}

/// `ILineLabelPosition` 的放置标志（流内原始 BOOL 已转为 bool）。
///
/// 字段顺序与流内一致：Above、Below、OnTop、Left、Right、InLine、AtStart、
/// AtEnd、Parallel、Perpendicular、Horizontal，其后是版本 ≥2 的
/// ProduceCurvedLabels。证据见 `docs/mxd-terra-nextpass-expression.md`
/// 「Line Label Position 字段对位」（LabelPlacement.dll 10.1.0.3035）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineLabelPosition {
    pub above: bool,
    pub below: bool,
    pub on_top: bool,
    pub left: bool,
    pub right: bool,
    pub in_line: bool,
    pub at_start: bool,
    pub at_end: bool,
    pub parallel: bool,
    pub perpendicular: bool,
    pub horizontal: bool,
    /// `ILineLabelPosition::Offset`；单位随标注类的 `units`。
    pub offset: f64,
    /// `ProduceCurvedLabels`；`None` = 版本 ≤1（流内没有该字段）。
    pub curved: Option<bool>,
}

/// `IAnnotateLayerProperties::LabelWhichFeatures`（esriLabelWhichFeatures，
/// 10.1 esriCarto.olb 枚举：0 全部要素、1 可见要素、2 选中要素）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelWhichFeatures {
    AllFeatures,
    VisibleFeatures,
    SelectedFeatures,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabelClass {
    /// 标注类自身的显示开关。
    pub visible: bool,
    /// 标注表达式原文（VBScript 或 JScript，引擎未定）。
    pub expression: String,
    /// 标注类的查询条件原文（`IAnnotateLayerProperties::WhereClause`）。
    /// SQL 方言未取证，写出层不把它当作 QGIS 表达式。
    pub where_clause: String,
    pub name: String,
    pub font: Option<LabelFont>,
    /// `ILabelEngineLayerProperties::Offset`；单位为 [`Self::units`]。
    /// `None` = LELP 体在该字段前停止。
    pub offset: Option<f64>,
    /// `IAnnotateLayerTransformationProperties::Units` 的原始 `esriUnits`
    /// 枚举值（10.1 esriSystem.olb）。`None` = 未读到。
    pub units: Option<i32>,
    /// `IAnnotateLayerProperties::LabelWhichFeatures`；未知枚举值为 `None`。
    pub which_features: Option<LabelWhichFeatures>,
    /// `IAnnotateLayerProperties::Priority`。`None` = 未读到。
    pub priority: Option<i32>,
    /// `AnnotationMinimumScale`：标注可见的「最小比例」，即最缩小的 1:N
    /// 分母（比它更缩小时不显示）；0 表示不限制。
    pub min_scale: Option<f64>,
    /// `AnnotationMaximumScale`：标注可见的「最大比例」，即最放大的 1:N
    /// 分母（比它更放大时不显示）；0 表示不限制。
    pub max_scale: Option<f64>,
    /// `IBasicOverposterLayerProperties::LineLabelPosition`；槽为空、回引
    /// 或停止时为 `None`。
    pub line_position: Option<LineLabelPosition>,
    /// `ITextSymbol::Color`（TextSymbol 颜色槽 #1）；槽为空、回引或体在
    /// 未知处停止时为 `None`。
    pub color: Option<Color>,
    /// `IMask` 光晕；`MaskStyle` 为 `esriMSNone`、体在遮罩字段前停止或
    /// 遮罩符号不可投影时为 `None`。
    pub halo: Option<LabelHalo>,
}

/// `IMask` 的文字光晕。
#[derive(Debug, Clone, PartialEq)]
pub struct LabelHalo {
    /// `IMask::MaskSize`，单位为点（与字号同单位）。
    pub size_pt: f64,
    /// `IMask::MaskSymbol` 填充符号的颜色。
    pub color: Color,
    /// `IMask::MaskStyle` 原始值（10.1 esriDisplay.olb：0 `esriMSNone`、
    /// 1 `esriMSHalo`）。投影只在值为 1 时构造光晕，原值保留供诊断。
    pub style: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabelFont {
    /// 字体名称原文；原始字节不是合法 UTF-8 时保留为 `None`。
    pub name: Option<String>,
    /// LOGFONT 字符集（`lfCharSet`）。
    pub charset: u8,
    /// 字重（`lfWeight`，例如 400 = 常规、700 = 粗体）。
    pub weight: u32,
    /// 字号（磅）。
    pub size_pt: f64,
    /// `lfItalic` 等样式位：bit0 斜体、bit1 下划线、bit2 删除线。
    pub style_bits: u8,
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
