//! 符号层、符号与矢量渲染器的中间模型。

use super::labels::LabelFont;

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
    /// 哈希线（HashLineSymbol）：沿线的线型模板在每个实段中点放一条以该点
    /// 为中心对称的短线，写出为 QGIS `MarkerLine`，子标记为 `line` 形状的
    /// `SimpleMarker`。
    HashLine(HashLineSymbol),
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
/// `GetPatternElement` `0x6eb86fa0` 按 index×16 取 mark 与 gap）。绘制路径
/// （DisplayCore.dll 10.1.0.3035）确认实段/空段长度 = `Interval × mark` /
/// `Interval × gap`：设备空间重算 `0x6eb877b0` 先把 mark、gap 乘每磅像素数
/// （DPI ÷ 72，常量 `0x6ec18c10` = 72.0），逐段推进 `0x6eb874e0` 再乘
/// `Interval`，所以 `Interval` 的单位是磅，mark/gap 是 `Interval` 的倍数；
/// 图案元素按序循环使用。详见
/// `docs/arcmap-10.1-display-symbols-round2.md`「线型模板的实段与空段」。
#[derive(Debug, Clone, PartialEq)]
pub struct LineTemplate {
    pub interval: f64,
    pub marks: Vec<[f64; 2]>,
}

impl LineTemplate {
    /// 按绘制顺序展开的实段/空段长度（磅）：每个图案元素依次给出
    /// `Interval × mark`、`Interval × gap`，与 QGIS `customdash` 以实段
    /// 开头、实段与空段交替的数组一一对应。
    ///
    /// 无法逐段表达时为 `None`，原因见 [`Self::unconverted_reason`]。
    pub fn segment_lengths(&self) -> Option<Vec<f64>> {
        self.unconverted_reason().is_none().then(|| {
            self.marks
                .iter()
                .flat_map(|[mark, gap]| [self.interval * mark, self.interval * gap])
                .collect()
        })
    }

    /// 无法写成逐段虚线的原因；可以写出时为 `None`。
    ///
    /// - `Interval` 不是正的有限数：原生逐段推进在 `Interval` 为 0 时直接
    ///   返回，为负时位置回退并终止，都不画实段；`put_Interval`
    ///   `0x6eb86f50` 拒绝 0 但接受负值。
    /// - 没有图案元素：原生不画实段。
    /// - mark 或 gap 不是正的有限数：零实段在原生被跳过，负长度无法对应
    ///   QGIS 的自定义虚线数组。
    pub fn unconverted_reason(&self) -> Option<String> {
        if !self.interval.is_finite() || self.interval <= 0.0 {
            return Some(format!(
                "Interval={} 不是正的有限数，10.1 逐段推进不画实段",
                self.interval
            ));
        }
        if self.marks.is_empty() {
            return Some("没有图案元素，10.1 逐段推进不画实段".into());
        }
        for (index, [mark, gap]) in self.marks.iter().enumerate() {
            if !mark.is_finite() || !gap.is_finite() || *mark <= 0.0 || *gap <= 0.0 {
                return Some(format!(
                    "第 {} 个图案元素 mark={mark}、gap={gap} 不都是正的有限数",
                    index + 1
                ));
            }
        }
        None
    }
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
    /// 曲线坐标单位的绝对距离；按 QGIS 地图单位写出。
    MapUnits(f64),
    /// 沿线长度比例；写出层用几何长度表达式动态计算。
    Fraction(f64),
}

/// 线装饰的单个位置元素；字段身份见 `SimpleLineDecorationElement`。
#[derive(Debug, Clone, PartialEq)]
pub struct LineDecorationElement {
    pub marker: Symbol,
    /// `PositionAsRatio=true` 时为沿线 0..1 比例；否则为曲线坐标单位的绝对距离。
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

/// 哈希线符号层（`IHashLineSymbol`）的单条刻线描边。
#[derive(Debug, Clone, PartialEq)]
pub struct HashLineStroke {
    pub color: Color,
    /// 刻线线宽（`HashSymbol` 的 `Width`，磅）。
    pub width: f64,
    /// `Cap`；不在 `esriLineCapStyle` 内或源为简单线时为 `None`。
    pub cap: Option<LineCap>,
    /// `Join`；不在 `esriLineJoinStyle` 内或源为简单线时为 `None`。
    pub join: Option<LineJoin>,
}

/// 哈希线符号层（`IHashLineSymbol`）。
///
/// 10.1 DisplayCore.dll 的 Draw `0x6eb54ba0` 按模板 `QueryNextPoint` 逐点
/// 放置刻线：每个刻线以模板点为中心、总长 `Width` 对称伸出，方向角为
/// 模板切线角加 `Angle`（度，逆时针；默认 90 即垂直于线），见
/// `docs/arcmap-10.1-display-symbols-round2.md`「哈希线的刻线几何」。
/// 刻线的外观取自 `HashSymbol` 槽的线层；线装饰另写为 `MarkerLine` 层。
#[derive(Debug, Clone, PartialEq)]
pub struct HashLineSymbol {
    /// 刻线描边（按 `HashSymbol` 的层序）。
    pub strokes: Vec<HashLineStroke>,
    /// 刻线总长（`Width`，磅）。
    pub length: f64,
    /// 刻线相对模板切线的角度（`Angle`，度，逆时针；默认 90）。
    pub angle: f64,
    /// 相邻刻线的间距（磅）：单元素模板为 `(mark + gap) × Interval`。
    pub interval: f64,
    /// 线偏移（`Offset`，磅）；正值沿切线逆时针 90°，即线的左侧。
    pub offset: f64,
    /// 线起点到首枚刻线的距离（磅）：首个实段的中点。
    pub offset_along_line: f64,
    /// `Flip` 原始字节是否非零；Draw 路径未消费，只保留不写出。
    pub flip: bool,
    /// 模板含多个图案元素或空实段；刻线按平均间距近似放置。
    pub template_pattern: bool,
    /// `MiterLimit`；体停止时为 `None`。无 QGIS 对应，只诊断。
    pub miter_limit: Option<f64>,
    /// `LineStartOffset`；体停止时为 `None`。无 QGIS 对应，只诊断。
    pub line_start_offset: Option<f64>,
    pub line_decoration: Vec<LineDecorationElement>,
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
/// RGB 分支（flag≠0）直接取低三字节；CIELAB 分支（flag=0）按标准 D65
/// 公式换算，CmykColor 按 DisplayLib 10.1 的原生公式换算（版本 ≤2 模拟
/// `CmykToRgb(RgbToCmyk)` 往返）；其余颜色类或缺失的共享核心段保留为
/// [`Color::Unsupported`]。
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
