//! 标注配置的中间模型。

use super::symbols::Color;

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
