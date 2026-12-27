//! 页面布局的中间模型：布局、页面与各类布局元素。

use super::labels::LabelFont;
use super::symbols::{Color, PictureImage, Symbol};
use super::{CoordinateSystem, Extent};

/// 页面布局。仅保留解析器已确认的元素：MapTitle 与 ScaleText（Relative /
/// Custom 动态表达式）映射为文本，ScaleText（Absolute 样式）与 ScaleLine
/// 映射为带 [`ScaleBarStyle`] 的比例尺；不可换算或未绑定地图框的 ScaleText
/// 只保留诊断，不进入模型。
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// 布局名称；源没有可确认的名称字段时为 `None`。
    pub name: Option<String>,
    /// 页面尺寸；源页面扩展或打印设置未读到时为 `None`。
    pub page: Option<PageSize>,
    /// 布局元素，按源元素顺序排列。
    pub items: Vec<LayoutItem>,
}

/// 页面尺寸与单位。数值保留源页面单位；单位来自 10.1 `IPage::Units` 的
/// 持久化字段（Page 正文 orientation 之后的 `esriUnits` 整数）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageSize {
    pub width: f64,
    pub height: f64,
    pub unit: PageUnit,
}

/// 布局页面与元素几何的源单位：10.1 `IPage::Units` 可持久化的线性
/// `esriUnits`。`PageLayout.dll` 10.1.0.3035 的 Load `0x7b6aaee0` 与
/// Save `0x7b6ab2f0` 在 orientation 之后按 4 字节读写该值，getter
/// `0x7b6abca0` 读完整 Page 对象 `+0x38`；`IPage::put_Units`
/// `0x7b6abd90` 换算宽高后改写同一字段，证明宽高以该单位保存。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageUnit {
    /// `esriInches`（1）；10.1 介质模板 Africa.mxd 存盘 8.5 × 11。
    Inches,
    /// `esriPoints`（2）。
    Points,
    /// `esriFeet`（3）。
    Feet,
    /// `esriYards`（4）。
    Yards,
    /// `esriMiles`（5）。
    Miles,
    /// `esriNauticalMiles`（6）。
    NauticalMiles,
    /// `esriMillimeters`（7）。
    Millimeters,
    /// `esriCentimeters`（8）；参考样本 `samples/测试底图.mxd` 为
    /// A4 横向 29.7 × 21.0。
    Centimeters,
    /// `esriMeters`（9）。
    Meters,
    /// `esriKilometers`（10）。
    Kilometers,
    /// `esriDecimeters`（12）。
    Decimeters,
}

impl PageUnit {
    /// 从 `IPage::Units` 的持久化整数还原线性单位。`esriUnknownUnits`（0）、
    /// `esriDecimalDegrees`（11）、`esriUnitsLast`（13）与枚举外值不是
    /// 页面长度单位，返回 `None`。
    pub fn from_esri_units(value: i32) -> Option<Self> {
        Some(match value {
            1 => Self::Inches,
            2 => Self::Points,
            3 => Self::Feet,
            4 => Self::Yards,
            5 => Self::Miles,
            6 => Self::NauticalMiles,
            7 => Self::Millimeters,
            8 => Self::Centimeters,
            9 => Self::Meters,
            10 => Self::Kilometers,
            12 => Self::Decimeters,
            _ => return None,
        })
    }

    /// 每个源单位对应的毫米数。
    pub fn millimetres(self) -> f64 {
        match self {
            Self::Inches => 25.4,
            Self::Points => 25.4 / 72.0,
            Self::Feet => 304.8,
            Self::Yards => 914.4,
            Self::Miles => 1_609_344.0,
            Self::NauticalMiles => 1_852_000.0,
            Self::Millimeters => 1.0,
            Self::Centimeters => 10.0,
            Self::Meters => 1_000.0,
            Self::Kilometers => 1_000_000.0,
            Self::Decimeters => 100.0,
        }
    }
}

impl Layout {
    /// 返回页面与所有元素几何按 `unit` 换算后的副本。地图框显示范围与
    /// 比例尺参数属于地图单位，保持不变；页面缺失或单位相同时直接克隆。
    pub fn rescaled_to(&self, unit: PageUnit) -> Layout {
        let factor = self
            .page
            .map_or(1.0, |page| page.unit.millimetres() / unit.millimetres());
        let mut layout = self.clone();
        if factor == 1.0 {
            return layout;
        }
        if let Some(page) = layout.page.as_mut() {
            scale_point(&mut page.width, &mut page.height, factor);
            page.unit = unit;
        }
        for item in &mut layout.items {
            match item {
                LayoutItem::MapFrame(frame) => {
                    scale_box(
                        &mut frame.x,
                        &mut frame.y,
                        &mut frame.width,
                        &mut frame.height,
                        factor,
                    );
                }
                LayoutItem::Text(text) => {
                    scale_box(
                        &mut text.x,
                        &mut text.y,
                        &mut text.width,
                        &mut text.height,
                        factor,
                    );
                }
                LayoutItem::Legend(legend) => {
                    scale_box(
                        &mut legend.x,
                        &mut legend.y,
                        &mut legend.width,
                        &mut legend.height,
                        factor,
                    );
                }
                LayoutItem::ScaleBar(scalebar) => {
                    scale_box(
                        &mut scalebar.x,
                        &mut scalebar.y,
                        &mut scalebar.width,
                        &mut scalebar.height,
                        factor,
                    );
                }
                LayoutItem::NorthArrow(arrow) => {
                    scale_box(
                        &mut arrow.x,
                        &mut arrow.y,
                        &mut arrow.width,
                        &mut arrow.height,
                        factor,
                    );
                }
                LayoutItem::Picture(picture) => {
                    scale_box(
                        &mut picture.x,
                        &mut picture.y,
                        &mut picture.width,
                        &mut picture.height,
                        factor,
                    );
                }
                LayoutItem::Shape(shape) => {
                    scale_box(
                        &mut shape.x,
                        &mut shape.y,
                        &mut shape.width,
                        &mut shape.height,
                        factor,
                    );
                }
                LayoutItem::Marker(marker) => {
                    scale_point(&mut marker.x, &mut marker.y, factor);
                }
                LayoutItem::Polyline(polyline) => {
                    for point in &mut polyline.points {
                        let [x, y] = point;
                        scale_point(x, y, factor);
                    }
                }
                LayoutItem::Polygon(polygon) => {
                    for point in &mut polygon.points {
                        let [x, y] = point;
                        scale_point(x, y, factor);
                    }
                }
            }
        }
        layout
    }
}

/// 按因子换算轴对齐包围盒的位置与大小。
fn scale_box(x: &mut f64, y: &mut f64, width: &mut f64, height: &mut f64, factor: f64) {
    scale_point(x, y, factor);
    *width *= factor;
    *height *= factor;
}

/// 按因子换算页面单位下的一个坐标。
fn scale_point(x: &mut f64, y: &mut f64, factor: f64) {
    *x *= factor;
    *y *= factor;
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
    Marker(MarkerItem),
    Polyline(PolylineItem),
    Polygon(PolygonItem),
}

/// 布局中的地图框。位置与大小为页面单位下的轴对齐包围盒，坐标系原点
/// 与页面方向按源几何原样保留，写出层负责换成 QGIS 的毫米与左上原点。
#[derive(Debug, Clone, PartialEq)]
pub struct MapFrameItem {
    /// 源元素名称；空串表示源没有名称。
    pub name: String,
    /// 对应 [`crate::model::Map::frames`] 的数据框序号；内嵌 Map 无法对应根数据框时为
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
    /// 动态比例文本参数（ScaleText Relative / Custom 映射为 QGIS 表达式文本项）。
    pub dynamic_scale: Option<DynamicScaleText>,
}

/// ScaleText Relative / Custom 样式的动态比例文本参数。
///
/// 写出层将其渲染为 QGIS `QgsLayoutItemLabel`（`type="65641"`）中的
/// `[% concat(...) %]` 动态表达式，通过 `item_variables('<map_id>')` 联动地图项比例。
#[derive(Debug, Clone, PartialEq)]
pub struct DynamicScaleText {
    /// 绑定数据框序号；对应地图项的 `id="map-{frame_index}"`。
    pub map_frame_index: Option<usize>,
    /// `IScaleText::PageUnitLabel`。
    pub page_unit_label: String,
    /// `IScaleText::MapUnitLabel`。
    pub map_unit_label: String,
    /// `IScaleText2::Separator`；版本 `<3` 缺省为 `" = "`。
    pub separator: String,
    /// 线型单位换算因子：`meters_per(PageUnit) / meters_per(MapUnit)`。
    pub scale_factor: f64,
    /// 近似小数位数（来自 `NumericFormat.RoundingValue`）；`None` 时按 2 位小数默认格式化。
    pub decimals: Option<u32>,
}

/// 布局图例的间距与默认色块尺寸（单位：磅 pt）。
///
/// 对应 ArcMap 10.1 `ILegendFormat` 的已对位字段；`None` 表示源对象未包含
/// `LegendFormat` 体或相应字段不适用。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LegendSpacing {
    /// `TitleGap`（pt）：标题下方间距 → QGIS `style[name="title"]/@marginBottom`。
    pub title_gap_pt: Option<f64>,
    /// `VerticalItemGap`（pt）：图例项垂直间距 → QGIS `style[name="symbol"]/@marginTop`。
    pub vertical_item_gap_pt: Option<f64>,
    /// `HorizontalItemGap`（pt）：列/水平项间距 → QGIS `columnSpace`。
    pub horizontal_item_gap_pt: Option<f64>,
    /// `LayerNameGap`（pt）：图层名间距 → QGIS `style[name="subgroup"]/@marginTop`。
    pub layer_name_gap_pt: Option<f64>,
    /// `GroupGap`（pt）：组间距 → QGIS `style[name="group"]/@marginTop`。
    pub group_gap_pt: Option<f64>,
    /// `HorizontalPatchGap`（pt）：色块与标签间距 → QGIS `style[name="symbolLabel"]/@marginLeft`。
    pub horizontal_patch_gap_pt: Option<f64>,
    /// `DefaultPatchWidth`（pt）：默认色块宽 → QGIS `symbolWidth`。
    pub default_patch_width_pt: Option<f64>,
    /// `DefaultPatchHeight`（pt）：默认色块高 → QGIS `symbolHeight`。
    pub default_patch_height_pt: Option<f64>,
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
    /// `ILegendFormat::ShowTitle`；`Some(false)` 时写出层隐藏标题。
    pub show_title: Option<bool>,
    /// `ILegendFormat` 间距与默认色块尺寸（pt）。
    pub spacing: Option<LegendSpacing>,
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
    /// 源样式；决定 QGIS `QgsLayoutItemScaleBar` 的 `style`。
    pub style: ScaleBarStyle,
    /// 比例尺基类段的 Divisions 字段（短整型原值）；填充比例尺子类与
    /// ScaleLine 的字段序已确认名称，Numeric 比例尺不使用分划，为 `None`。
    pub divisions: Option<u32>,
    /// `IScaleBar::Units` 的 `esriUnits` 枚举名称（如 `esriMeters`）；
    /// 未读到或枚举值不在 10.1 类型库中时为 `None`。
    pub units: Option<String>,
    /// 当源 `IScaleBar::Units` 为 `esriUnknownUnits`（0）且绑定了已知单位的
    /// 地图坐标系时，按 10.1 绑定地图语义（`Map.dll` `0x7944ca20`，取
    /// `IMap->vtable[+0x3c]` 回写）解析出的地图单位 `esriUnits` 名称；
    /// 其余情况为 `None`。
    pub resolved_map_units: Option<String>,
    /// `IScaleBar::UnitLabel` 的单位标签原文；未读到时为 `None`。
    pub unit_label: Option<String>,
    /// `IScaleBar::Division`（每个分划的地图单位数）；未读到时为 `None`。
    pub division: Option<f64>,
    /// `IScaleBar` 剩余标签与数字格式属性；`Numeric` 样式不使用，为 `None`。
    pub labels: Option<ScaleBarLabels>,
}

/// 比例尺标签与数字格式属性（填充比例尺子类与线刻度共用；`Numeric` 样式不使用）。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScaleBarLabels {
    /// 单位标签位置（已映射为 QGIS `Qgis.ScaleBarUnitLabelPlacement` 标志名组合）。
    pub unit_label_placement: Option<UnitLabelPlacement>,
    /// 距离标签相对于比例尺的垂直位置（`AboveSegment=0` / `BelowSegment=1`）。
    pub label_vertical_placement: Option<ScaleLabelVerticalPlacement>,
    /// 标签与比例尺间距（磅 `pt`），写出层换算为毫米（`× 25.4 / 72.0`）。
    pub label_bar_space_pt: Option<f64>,
    /// 数字格式（一期支持 `NumericFormat` → `<numericFormat id="basic">`）。
    pub numeric_format: Option<BasicNumberFormat>,
}

/// 单位标签位置（10.1 `esriScaleBarPos` 0..13 → QGIS `unitLabelPlacement` 属性值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitLabelPlacement {
    Above,
    BeforeLabels,
    AfterLabels,
    BeforeBar,
    AfterBar,
    Below,
    AboveLeft,
    AboveRight,
    AboveEnds,
    BeforeAndAfterLabels,
    BeforeAndAfterBar,
    BelowLeft,
    BelowRight,
    BelowEnds,
}

impl UnitLabelPlacement {
    /// QGIS 4.4 `Qgis.ScaleBarUnitLabelPlacement` 标志名字符串（多标志用 `|` 连接）。
    pub fn qgis_flag(self) -> &'static str {
        match self {
            Self::Above => "CenteredAbove",
            Self::BeforeLabels => "BeforeFirstDistanceLabel",
            Self::AfterLabels => "AfterLastDistanceLabel",
            Self::BeforeBar => "BeforeBar",
            Self::AfterBar => "AfterBar",
            Self::Below => "CenteredBelow",
            Self::AboveLeft => "LeftAbove",
            Self::AboveRight => "RightAbove",
            Self::AboveEnds => "LeftAbove|RightAbove",
            Self::BeforeAndAfterLabels => "BeforeFirstDistanceLabel|AfterLastDistanceLabel",
            Self::BeforeAndAfterBar => "BeforeBar|AfterBar",
            Self::BelowLeft => "LeftBelow",
            Self::BelowRight => "RightBelow",
            Self::BelowEnds => "LeftBelow|RightBelow",
        }
    }
}

/// 距离标签相对于比例尺的垂直位置（QGIS `labelVerticalPlacement`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleLabelVerticalPlacement {
    /// `AboveSegment`（`0`）。
    Above,
    /// `BelowSegment`（`1`）。
    Below,
}

impl ScaleLabelVerticalPlacement {
    /// QGIS 4.4 `Qgis.ScaleBarDistanceLabelVerticalPlacement` 枚举值。
    pub fn qgis_value(self) -> u8 {
        match self {
            Self::Above => 0,
            Self::Below => 1,
        }
    }
}

/// `INumericFormat::RoundingOption`（`esriRoundingOptionEnum`）→ QGIS `rounding_type`。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumericRoundingType {
    /// `0 = esriRoundNumberOfDecimals` → QGIS `DecimalPlaces (0)`。
    DecimalPlaces,
    /// `1 = esriRoundNumberOfSignificantDigits` → QGIS `SignificantFigures (1)`。
    SignificantFigures,
}

impl NumericRoundingType {
    /// QGIS 4.4 `QgsBasicNumericFormat.RoundingType` 枚举值。
    pub fn qgis_value(self) -> u8 {
        match self {
            Self::DecimalPlaces => 0,
            Self::SignificantFigures => 1,
        }
    }
}

/// 比例尺数字格式（一期仅覆盖 `NumericFormat` → `<numericFormat id="basic">`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BasicNumberFormat {
    pub decimals: u32,
    pub rounding_type: NumericRoundingType,
    pub show_thousand_separator: bool,
    pub show_trailing_zeros: bool,
    pub show_plus: bool,
}

/// 比例尺的源类别；写出层据此选择 QGIS `QgsLayoutItemScaleBar` 的样式。
#[derive(Debug, Clone, PartialEq)]
pub enum ScaleBarStyle {
    /// 填充比例尺子类（Hollow/SingleDivision/Alternating/DoubleAlternating）。
    /// 四类的填充交替方式没有逐一取证，统一按 QGIS 默认的单框样式写出。
    Bar(ScaleBarSegments),
    /// ScaleText 的 `esriScaleTextAbsolute` 样式，只显示地图比例 1:N。
    Numeric,
    /// ScaleLine / SteppedScaleLine 的线刻度样式与刻度细节。
    LineTicks(ScaleLineTicks),
}

/// 比例尺的零点前分划数与细分刻度数（填充比例尺子类与线刻度共用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScaleBarSegments {
    /// `IScaleBar::DivisionsBeforeZero`；源值为负时按原生 putter 钳为 0。
    pub divisions_before_zero: Option<u16>,
    /// 按原生 MarkFrequency 裁决后的 QGIS `numSubdivisions`。
    pub subdivisions: Option<u16>,
}

impl ScaleBarStyle {
    /// QGIS `QgsLayoutItemScaleBar::writeXml()` 的 `style` 字符串（QGIS 4.4
    /// 实测：`Single Box`、`Numeric`、`Line Ticks Up/Down/Middle`）。
    pub fn qgis_style(&self) -> &'static str {
        match self {
            Self::Bar(_) => "Single Box",
            Self::Numeric => "Numeric",
            Self::LineTicks(ticks) => ticks.position.qgis_style(),
        }
    }
}

/// ScaleLine / SteppedScaleLine 的刻度方向；决定 QGIS 线刻度样式名。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleTickPosition {
    /// 刻度从横线向页面上方延伸（QGIS `Line Ticks Up`）。
    Up,
    /// 刻度从横线向页面下方延伸（QGIS `Line Ticks Down`）。
    Down,
    /// 刻度以横线为中心向两侧延伸（QGIS `Line Ticks Middle`）。
    Middle,
}

impl ScaleTickPosition {
    /// QGIS `QgsLayoutItemScaleBar::writeXml()` 的 `style` 字符串。
    pub fn qgis_style(self) -> &'static str {
        match self {
            Self::Up => "Line Ticks Up",
            Self::Down => "Line Ticks Down",
            Self::Middle => "Line Ticks Middle",
        }
    }
}

/// ScaleLine / SteppedScaleLine 已确认的刻度细节。
///
/// `divisions_before_zero` 与 `subdivisions` 是 IScaleBar 的 short 字段；
/// 后者已经按 IScaleMarks.MarkFrequency 的绘制分支裁决为 QGIS 可表达的
/// 细分数，因此可能小于源字段。`division_mark_height` 与
/// `subdivision_mark_height` 以磅保存，写出层换算为 QGIS 毫米。
#[derive(Debug, Clone, PartialEq)]
pub struct ScaleLineTicks {
    /// 是否为 SteppedScaleLine；写出时按阶梯参数裁决原生样式或线刻度回退。
    pub stepped: bool,
    /// SteppedScaleLine 生成首段阶梯时使用的原始有符号 Subdivisions。
    pub stepped_subdivisions: Option<i16>,
    /// 源 IScaleMarks.MarkFrequency，供阶梯独立刻度使用；未知刻度方向时不投影。
    pub stepped_mark_frequency: Option<i32>,
    /// 刻度方向；由 IScaleMarks.MarkPosition 按绘制几何映射。
    pub position: ScaleTickPosition,
    /// `IScaleBar::DivisionsBeforeZero`；源值为负时按原生 putter 钳为 0。
    pub divisions_before_zero: Option<u16>,
    /// 按原生 MarkFrequency 裁决后的 QGIS `numSubdivisions`。
    pub subdivisions: Option<u16>,
    /// `IScaleMarks::DivisionMarkHeight`（磅）。
    pub division_mark_height: Option<f64>,
    /// `IScaleMarks::SubdivisionMarkHeight`（磅）。
    pub subdivision_mark_height: Option<f64>,
    /// SteppedScaleLine 的 `IScaleBar::BarHeight`（磅）；10.1 绘制用它作为
    /// 相邻阶梯横线的纵向偏移；线刻度回退时参与 `height` 的近似。
    pub bar_height: Option<f64>,
    /// ScaleLine 中段的横线 ILineSymbol。
    pub line_symbol: Option<Symbol>,
    /// IScaleMarks 的 DivisionMarkSymbol。
    pub division_mark_symbol: Option<Symbol>,
    /// IScaleMarks 的 SubdivisionMarkSymbol。
    pub subdivision_mark_symbol: Option<Symbol>,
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

/// 布局中的点标记元素。位置保留源页面单位（左下原点、Y 向上）下的锚点坐标。
#[derive(Debug, Clone, PartialEq)]
pub struct MarkerItem {
    /// 源元素名称（ElementProperties 的名称字段）；空串表示源没有名称。
    pub name: String,
    pub x: f64,
    pub y: f64,
    /// 点符号；源槽为空或符号体不可投影时为 `None`。
    pub symbol: Option<Symbol>,
}

/// 布局中的折线元素。节点保留源页面单位（左下原点、Y 向上）下的绝对坐标；
/// QGIS `QgsLayoutItemPolyline` 只表达单条路径，多路径时仅保留首条。
#[derive(Debug, Clone, PartialEq)]
pub struct PolylineItem {
    /// 源元素名称（ElementProperties 的名称字段）；空串表示源没有名称。
    pub name: String,
    pub points: Vec<[f64; 2]>,
    /// 线符号；源槽为空或符号体不可投影时为 `None`。
    pub symbol: Option<Symbol>,
}

/// 布局中的多边形元素。节点保留源页面单位（左下原点、Y 向上）下的绝对坐标；
/// QGIS `QgsLayoutItemPolygon` 只表达单个外环，多环时仅保留首环。
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonItem {
    /// 源元素名称（ElementProperties 的名称字段）；空串表示源没有名称。
    pub name: String,
    pub points: Vec<[f64; 2]>,
    /// 填充符号；源槽为空或符号体不可投影时为 `None`。
    pub symbol: Option<Symbol>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_esri_units_are_accepted_and_non_length_values_rejected() {
        assert_eq!(PageUnit::from_esri_units(1), Some(PageUnit::Inches));
        assert_eq!(PageUnit::from_esri_units(8), Some(PageUnit::Centimeters));
        assert_eq!(PageUnit::from_esri_units(12), Some(PageUnit::Decimeters));
        for raw in [0, 11, 13, -1, 14] {
            assert_eq!(PageUnit::from_esri_units(raw), None, "esriUnits {raw}");
        }
        assert!((PageUnit::Inches.millimetres() - 25.4).abs() < 1e-12);
        assert!((PageUnit::Centimeters.millimetres() - 10.0).abs() < 1e-12);
    }

    #[test]
    fn rescaled_to_changes_page_geometry_but_keeps_map_extent() {
        let layout = Layout {
            name: None,
            page: Some(PageSize {
                width: 8.5,
                height: 11.0,
                unit: PageUnit::Inches,
            }),
            items: vec![
                LayoutItem::MapFrame(MapFrameItem {
                    name: String::new(),
                    map_frame_index: Some(0),
                    x: 0.5,
                    y: 0.5,
                    width: 7.5,
                    height: 10.0,
                    extent: Some(Extent {
                        xmin: 0.0,
                        ymin: 0.0,
                        xmax: 20.0,
                        ymax: 15.0,
                    }),
                    crs: None,
                }),
                LayoutItem::Polygon(PolygonItem {
                    name: String::new(),
                    points: vec![[1.0, 2.0], [3.0, 4.0]],
                    symbol: None,
                }),
            ],
        };

        let rescaled = layout.rescaled_to(PageUnit::Centimeters);
        let page = rescaled.page.unwrap();
        assert_eq!(page.unit, PageUnit::Centimeters);
        assert!((page.width - 21.59).abs() < 1e-9);
        assert!((page.height - 27.94).abs() < 1e-9);
        let [LayoutItem::MapFrame(frame), LayoutItem::Polygon(polygon)] = rescaled.items.as_slice()
        else {
            panic!("布局项顺序应保持");
        };
        assert!((frame.x - 1.27).abs() < 1e-9);
        assert!((frame.width - 19.05).abs() < 1e-9);
        assert_eq!(
            frame.extent,
            Some(Extent {
                xmin: 0.0,
                ymin: 0.0,
                xmax: 20.0,
                ymax: 15.0,
            })
        );
        assert_eq!(polygon.points, vec![[2.54, 5.08], [7.62, 10.16]]);

        // 源布局保持源单位，换算只作用于副本。
        assert_eq!(layout.page.unwrap().unit, PageUnit::Inches);
        assert_eq!(layout.rescaled_to(PageUnit::Inches), layout);
    }
}
