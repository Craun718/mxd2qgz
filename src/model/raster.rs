//! 栅格渲染器的中间模型。

use super::symbols::Color;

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
    /// 分级渲染器（`IRasterClassifyColorRampRenderer`）。原生
    /// `get_ClassCount = breaks.len() − 1`，`get_Break(i) = breaks[i]`，
    /// `get_Symbol(i)`/`get_Label(i)` 取 `ILegendGroup[0].Class(i)`，即第 i 个
    /// 区间对应第 i 个图例类。`breaks` 因此是 `entries.len() + 1` 个断点，
    /// 区间开闭未取证。`band` 为零基波段索引。
    Classify {
        band: i32,
        breaks: Vec<f64>,
        entries: Vec<RasterClassEntry>,
    },
    /// 唯一值渲染器（`IRasterUniqueValueRenderer`）。原生 `AddValue(h, i, v)`
    /// 的键为 `(h << 16) | (i & 0xFFFF)`，持久化类别沿用同一键，符号与标签取
    /// `ILegendGroup[h].Class(i)`；一个类可含多个像元值。`band` 为零基索引。
    /// 旧体（v1/v2）经同一投影归一：其 UI 侧颜色枚举与采样统计不进入模型。
    UniqueValue {
        band: i32,
        entries: Vec<RasterUniqueEntry>,
    },
    /// 离散颜色渲染器（`IRasterDiscreteColorRenderer`）。持久化颜色数组按
    /// 像元值索引：`colors[i]` 是像元值 i 的颜色。原生有两条来源：梯度
    /// 路径（`IColor::get_RGB`）写 `0xFFRRGGBB`；`IRasterColormap::
    /// RemappedColors` 路径写 `0xAABBGGRR`（OLE_COLOR 序）。两条路径在
    /// 流内无法区分，投影按梯度路径拆成 RGB 与 alpha；若源实际来自
    /// `RemappedColors`，红蓝通道会互换。字节序证据见
    /// `docs/mxd-10.1-raster-renderer.md` 的「2026-12-26 实现记录」。
    DiscreteColor {
        colors: Vec<Color>,
        /// 10.1 显示参数；只有旧共用体 v1 的亮度/对比度进入持久化流，
        /// 透明度由图层侧注入，见 [`RasterDisplayEffects`]。
        effects: RasterDisplayEffects,
    },
}

/// 栅格显示参数：透明度百分比与 10.1 的亮度、对比度。
///
/// 10.1 把亮度放在渲染器对象的 `+0x114`、对比度放在 `+0x118`（构造均置 0，
/// `RasterRenderer.dll` `0x7c989c4b`/`0x7c989c51`），只有共用体 v1 把这两个
/// 成员写入持久化流；共用体 v2–v9 的 RasterIO 记录不写它们。全局透明度在
/// `+0x11c`（构造置 `0xff`），由图层侧在绘制期注入，**不在渲染器流内**。
/// `None` 表示源没有可映射的值；0 归一为 `None`，因为原生 0 即恒等。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RasterDisplayEffects {
    /// 全局透明度百分比（0 不透明，100 全透明）。投影层目前恒为 `None`，
    /// 保留字段以表达写出层的契约。
    pub transparency: Option<i32>,
    /// 10.1 亮度（`obj+0x114`）：每单位平移 2.55 级，0 为恒等。
    pub brightness: Option<i32>,
    /// 10.1 对比度（`obj+0x118`）：以斜率 `100/(100−对比度)` 放大反差，
    /// 100 为硬阈值；负值压缩反差。
    pub contrast: Option<i32>,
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

/// 分级渲染器的一个图例类：第 i 个断点区间使用的颜色与标签。
#[derive(Debug, Clone, PartialEq)]
pub struct RasterClassEntry {
    pub color: Color,
    pub label: String,
}

/// 唯一值渲染器的一个图例类：归入该类的全部像元值及其颜色与标签。
#[derive(Debug, Clone, PartialEq)]
pub struct RasterUniqueEntry {
    /// 已按 VARTYPE 换算的有限数值；写出层按值精确匹配。
    pub values: Vec<f64>,
    pub color: Color,
    pub label: String,
}
