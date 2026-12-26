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
