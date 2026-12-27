//! 从中间模型的 [`Symbol`] 写出 QGIS 单一符号渲染器 XML。
//!
//! XML 结构、属性键名与合法取值以 QGIS 4.4.0-Auckland 实际写出的工程为准
//! （本机 `/usr/bin/python3` 的 PyQGIS 实测；探针脚本在忽略目录 `temp/`）：
//!
//! - `<symbol>` 属性按字母序为 `alpha clip_to_extent force_rhr frame_rate
//!   is_animated name type`；符号层属性写在层内 `<Option type="Map">` 的
//!   `name`/`value` 中（不是旧版 `<prop k= v=>`），层末尾另有
//!   `<data_defined_properties>`。
//! - `SimpleMarker.name` 合法值由 `QgsSimpleMarkerSymbolLayerBase::encodeShape`
//!   对全部 37 个枚举成员的输出确定：`square diamond pentagon hexagon triangle
//!   equilateral_triangle star arrow circle cross cross_fill cross2 line
//!   arrowhead filled_arrowhead semi_circle ...`。`diag_cross`、`horizontal`
//!   不是合法名（`decodeShape` 回退 `circle`）；`x` 是 `cross2` 的别名。
//! - `SimpleFill.style` 合法值由 `QgsSymbolLayerUtils::encodeBrushStyle` 确定：
//!   `no solid dense1..dense7 horizontal vertical cross b_diagonal f_diagonal
//!   diagonal_x`。`bdiag`、`fdiag`、`diagcross`、`horizontalline` 均非法。
//! - `SimpleLine.line_style` 合法值：`no solid dash dot "dash dot" "dash dot dot"`。
//!
//! ESRI 枚举取值以 10.1 原生实现为准：MapLib.dll 10.1.0.3035 的
//! `JSONDeserializerCarto::ToSimpleMarkerStyle`（`0x7982b690`）、
//! `ToSimpleLineStyle`（`0x7982b890`）、`ToSimpleFillStyle`（`0x7982bb10`）
//! 按字符串分支写出数值，序列化方向 `QueryJSONSimple*JO` 的 switch 互证：
//!
//! - `esriSimpleMarkerStyle`：0 Circle、1 Square、2 Cross、3 X、4 Diamond。
//!   10.1 介质只有这 5 个成员，没有 Triangle / HorizontalLine。
//! - `esriSimpleLineStyle`：0 Solid、1 Dash、2 Dot、3 DashDot、4 DashDotDot、
//!   5 Null、6 InsideFrame。
//! - `esriSimpleFillStyle`：0 Solid、1 Hollow（= Null）、2 Horizontal、
//!   3 Vertical、4 ForwardDiagonal、5 BackwardDiagonal、6 Cross、7 DiagonalCross。
//!   填充样式 2–7 与 Windows 画刷的对应由 DisplayCore.dll 10.1 的
//!   `0x6ebbbd80` 确定：`style >= 2` 时直接 `lbHatch = style - 2`、
//!   `lbStyle = BS_HATCHED`，即 2=`HS_HORIZONTAL`、3=`HS_VERTICAL`、
//!   4=`HS_FDIAGONAL`、5=`HS_BDIAGONAL`、6=`HS_CROSS`、7=`HS_DIAGCROSS`。
//!   Qt 的 `FDiagPattern`/`BDiagPattern` 经像素渲染确认与 Windows 同名
//!   常量方向一致（`/` 与 `\`）。
//!
//! 角度按原值直通：ArcObjects `IMarkerSymbol.Angle` 与 QGIS
//! `QgsMarkerSymbolLayer::setAngle` 的公开文档均为顺时针；10.1 反编译成果中
//! 角度 getter `0x6eb5d310` 只转发存储值，绘制时的旋转方向尚未定位，因此
//! 该同向假设未由 10.1 原生取证确认。
//!
//! 字体标记（`FontMarker`，QGIS `QgsFontMarkerSymbolLayer`）的属性键名与
//! 取值同样经 QGIS 4.4.0 实测：字体族写在 `font`，字符写在 `chr`，值为
//! 字面字符（UTF-8，不是码点；代理对字符直接以原字符写出），`font_style`
//! 只接受 `Normal`/`Italic`/`Oblique`（`QFont::Style`），没有粗体、字重、
//! 下划线或删除线属性。源字体的这些属性无法表达时产生
//! `font-marker-style-partial` 诊断。
//!
//! 图片标记（`Picture`，QGIS `QgsRasterMarkerSymbolLayer`）同样经 QGIS 4.4.0
//! 实测：属性为 `alpha angle fixedAspectRatio horizontal_anchor_point imageFile
//! offset offset_map_unit_scale offset_unit scale_method size size_map_unit_scale
//! size_unit vertical_anchor_point`。`imageFile` 只接受图像文件路径（不支持
//! 内嵌 base64）；写成相对工程文件所在目录的路径（`目录/picture_N.ext`）
//! 时，QGS 与 QGZ 读回后都按工程文件所在目录解析并正常渲染。内嵌图像字节
//! 由 [`ImageRegistry`] 登记为侧车文件，同一字节只登记一次。
//!
//! 图片填充（`PictureFill`，QGIS `QgsRasterFillSymbolLayer`）与图片线
//! （`PictureLine`，QGIS `QgsRasterLineSymbolLayer`）同样经 QGIS 4.4.0 实测：
//!
//! - `RasterFill` 属性为 `alpha angle coordinate_mode height imageFile offset
//!   offset_map_unit_scale offset_unit width width_map_unit_scale width_unit`。
//!   图像被拉伸到 `width`×`height` 的图块并在面内重复平铺（不是拉伸到面的
//!   边界），`angle` 旋转整个平铺图案，`offset` 平移图案原点（+y 在画面上
//!   向下）。没有「图块间距」属性：图像总是填满图块，XSeparation/
//!   YSeparation 无对应，只能诊断。`width_unit` 写 `MM`（QGIS 默认 `Pixel`）。
//! - `RasterLine` 属性为 `alpha capstyle imageFile joinstyle line_width
//!   line_width_unit offset offset_map_unit_scale offset_unit
//!   width_map_unit_scale`。图像被拉伸到线宽并沿线重复（图案画刷），`offset`
//!   为线偏移；`line_width` 为 0 时不绘制。没有旋转、缩放与间距属性。
//! - 渐变、线与点状填充的结构见子模块 [`patterns`]；制图线、标记线、
//!   箭头标记与点密度填充的结构见子模块 [`lines`]；哈希线见 [`hash_line`]。

mod hash_line;
mod lines;
mod patterns;

use crate::model::{
    Color, FillSymbol, FontMarker, LineSymbol, MarkerSymbol, PictureFillSymbol, PictureFormat,
    PictureImage, PictureLineSymbol, PictureSymbol, Symbol, SymbolLayer,
};
use std::fmt::Write as _;

/// 磅换算为毫米：1 pt = 25.4 / 72 mm。QGIS 的尺寸与线宽单位字段均为 `MM`。
const MM_PER_POINT: f64 = 25.4 / 72.0;

/// 空的 data-defined 属性块；QGIS 对每个符号与符号层都写出。
const EMPTY_DATA_DEFINED: &str = "<data_defined_properties><Option type=\"Map\"><Option name=\"name\" type=\"QString\" value=\"\"/><Option name=\"properties\"/><Option name=\"type\" type=\"QString\" value=\"collection\"/></Option></data_defined_properties>";

/// 把磅换算为毫米并写成 QGIS 数值；保留 6 位小数并裁掉尾零。
///
/// 实测 QGIS 把输入 `2.116667` 写为 `2.11667`（6 位有效数字）；本模块保留
/// 6 位小数，读回误差小于 1e-6 mm。非有限值不在 QGIS 数值语法内，按 `0`
/// 写出并诊断 `invalid-number`。
fn points_to_mm(value: f64, diagnostics: &mut Vec<String>) -> String {
    if !value.is_finite() {
        diagnostics.push("invalid-number".into());
        return "0".into();
    }
    let mm = value * MM_PER_POINT;
    if mm.abs() < 5e-7 {
        return "0".into();
    }
    let mut text = format!("{mm:.6}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').into();
    }
    text
}

/// 把角度等以度为单位的数值写成 QGIS 数值；保留 6 位小数并裁掉尾零。
fn degrees(value: f64, diagnostics: &mut Vec<String>) -> String {
    if !value.is_finite() {
        diagnostics.push("invalid-number".into());
        return "0".into();
    }
    if value.abs() < 5e-7 {
        return "0".into();
    }
    let mut text = format!("{value:.6}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').into();
    }
    text
}

/// QGIS 颜色语法 `r,g,b,alpha`；`alpha` 为不透明度（255 不透明），与模型一致。
/// `Unsupported` 不写出该属性并诊断 `unsupported-color`。
fn color_xml(color: &Color, diagnostics: &mut Vec<String>) -> Option<String> {
    match color {
        Color::Rgb { r, g, b, alpha } => Some(format!("{r},{g},{b},{alpha}")),
        Color::Unsupported { .. } => {
            diagnostics.push("unsupported-color".into());
            None
        }
    }
}

/// XML 属性与文本转义；拒绝 XML 1.0 不允许的控制字符（替换为空格）。
fn xml(value: &str) -> String {
    let mut result = String::with_capacity(value.len());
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
            _ => result.push(' '),
        }
    }
    result
}

/// 点符号的 QGIS 形状名；第二个值表示是否为已确认的 ESRI 成员。
pub fn marker_style_name(style: i32) -> (&'static str, bool) {
    match style {
        0 => ("circle", true),
        1 => ("square", true),
        2 => ("cross", true),
        // ESRI 的 X 是旋转 45° 的十字；QGIS 的 `cross2` 正是 X 形（实测 `x` 为其别名）。
        3 => ("cross2", true),
        4 => ("diamond", true),
        _ => ("circle", false),
    }
}

/// 线型名；第二个值表示是否为已确认的 ESRI 成员。
pub fn line_style_name(style: i32) -> (&'static str, bool) {
    match style {
        0 => ("solid", true),
        1 => ("dash", true),
        2 => ("dot", true),
        3 => ("dash dot", true),
        4 => ("dash dot dot", true),
        5 => ("no", true),
        // InsideFrame 只在面边界内侧有效，简单线没有 frame，按实线写出。
        6 => ("solid", true),
        _ => ("solid", false),
    }
}

/// 面样式名；第二个值表示是否为已确认的 ESRI 成员。
pub fn fill_style_name(style: i32) -> (&'static str, bool) {
    match style {
        0 => ("solid", true),
        1 => ("no", true),
        2 => ("horizontal", true),
        3 => ("vertical", true),
        4 => ("f_diagonal", true),
        5 => ("b_diagonal", true),
        6 => ("cross", true),
        7 => ("diagonal_x", true),
        _ => ("solid", false),
    }
}

/// 点、线、面三类符号维度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolDimension {
    Marker,
    Line,
    Fill,
}

/// 多层符号以第一个已支持的层为准；没有层或全为 `Unsupported` 时返回 `None`。
pub fn symbol_dimension(symbol: &Symbol) -> Option<SymbolDimension> {
    symbol.layers.iter().find_map(|layer| match layer {
        SymbolLayer::Marker(_) | SymbolLayer::FontMarker(_) => Some(SymbolDimension::Marker),
        SymbolLayer::Picture(_) | SymbolLayer::ArrowMarker(_) => Some(SymbolDimension::Marker),
        SymbolLayer::PictureLine(_) | SymbolLayer::Line(_) => Some(SymbolDimension::Line),
        SymbolLayer::CartographicLine(_) | SymbolLayer::MarkerLine(_) => {
            Some(SymbolDimension::Line)
        }
        SymbolLayer::HashLine(_) => Some(SymbolDimension::Line),
        SymbolLayer::PictureFill(_) | SymbolLayer::Fill(_) => Some(SymbolDimension::Fill),
        SymbolLayer::GradientFill(_) => Some(SymbolDimension::Fill),
        SymbolLayer::LinePatternFill(_) | SymbolLayer::PointPatternFill(_) => {
            Some(SymbolDimension::Fill)
        }
        SymbolLayer::DotDensityFill(_) => Some(SymbolDimension::Fill),
        SymbolLayer::Unsupported { .. } => None,
    })
}

/// 侧车图片登记：整个工程共用一份，同一图像字节只登记一个文件，编号按
/// 首次出现的顺序分配，保证输出确定。
#[derive(Debug, Default)]
pub struct ImageRegistry {
    /// 相对工程文件的目录名；空串表示与工程文件同目录。
    prefix: String,
    /// 已登记的图片：(相对路径, 字节)。路径以 `/` 分隔，直接写入 XML。
    images: Vec<(String, Vec<u8>)>,
}

impl ImageRegistry {
    pub fn new(prefix: impl Into<String>) -> Self {
        Self {
            prefix: prefix.into(),
            images: Vec::new(),
        }
    }

    /// 登记一张图片并返回它相对工程文件的路径；字节相同的图片复用同一路径。
    pub fn register(&mut self, format: PictureFormat, data: &[u8]) -> String {
        if let Some((path, _)) = self.images.iter().find(|(_, existing)| existing == data) {
            return path.clone();
        }
        let name = format!("picture_{}.{}", self.images.len(), format.extension());
        let path = if self.prefix.is_empty() {
            name
        } else {
            format!("{}/{}", self.prefix.trim_end_matches('/'), name)
        };
        self.images.push((path.clone(), data.to_vec()));
        path
    }

    /// 已登记的图片数；供写出层的失败回滚点使用。
    pub fn len(&self) -> usize {
        self.images.len()
    }

    /// 取走已登记的图片。
    pub fn into_images(self) -> Vec<(String, Vec<u8>)> {
        self.images
    }

    /// 丢弃第 `len` 张之后登记的图片（失败回滚）。
    pub fn truncate(&mut self, len: usize) {
        self.images.truncate(len);
    }
}

fn data_defined_xml() -> String {
    EMPTY_DATA_DEFINED.to_string()
}

/// 把 Unicode 码点写成 QGIS `chr` 的字面字符；非法标量或控制字符不写出。
fn character_xml(character_index: u32, diagnostics: &mut Vec<String>) -> Option<String> {
    match char::from_u32(character_index) {
        Some(c) if c.is_control() => {
            diagnostics.push("font-marker-character-unavailable".into());
            None
        }
        Some(c) => Some(xml(&c.to_string())),
        None => {
            diagnostics.push("font-marker-character-unavailable".into());
            None
        }
    }
}

/// 写出一个 `FontMarker` 层（源 CharacterMarkerSymbol）。
fn font_marker_layer_xml(marker: &FontMarker, diagnostics: &mut Vec<String>) -> String {
    let mut properties: Vec<(&str, String)> = vec![
        // 角度方向同 SimpleMarker：按两者均为顺时针的假设直通。
        ("angle", degrees(marker.angle, diagnostics)),
        ("horizontal_anchor_point", "1".into()),
        ("joinstyle", "miter".into()),
        (
            "offset",
            format!(
                "{},{}",
                points_to_mm(marker.x_offset, diagnostics),
                points_to_mm(marker.y_offset, diagnostics)
            ),
        ),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        // 源无轮廓属性；QGIS 默认白色描边宽度 0 即不绘制。
        ("outline_color", "255,255,255,255".into()),
        ("outline_width", "0".into()),
        ("outline_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("outline_width_unit", "MM".into()),
        ("size_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("size_unit", "MM".into()),
        ("vertical_anchor_point", "1".into()),
    ];
    if let Some(character) = character_xml(marker.character_index, diagnostics) {
        properties.push(("chr", character));
    }
    if let Some(color) = color_xml(&marker.color, diagnostics) {
        properties.push(("color", color));
    }
    match marker.font.name.as_deref() {
        Some(name) if !name.is_empty() => properties.push(("font", name.into())),
        Some(_) | None => {
            // 字体名为空或不是合法 UTF-8（如 GBK 字节）：不猜测字体族，
            // 省略 `font` 交给 QGIS 默认值并由诊断说明。
            diagnostics.push("font-marker-font-unavailable".into());
        }
    }
    // `font_style` 只表达斜体；粗体/字重、下划线、删除线没有对应属性。
    let italic = marker.font.style_bits & 0b001 != 0;
    let mut style_partial = false;
    if marker.font.weight != 400 && marker.font.weight != 0 {
        style_partial = true;
    }
    if marker.font.style_bits & 0b110 != 0 {
        style_partial = true;
    }
    if style_partial {
        diagnostics.push("font-marker-style-partial".into());
    }
    properties.push((
        "font_style",
        if italic { "Italic" } else { "Normal" }.into(),
    ));
    properties.push(("size", points_to_mm(marker.size_pt, diagnostics)));
    layer_xml("FontMarker", &mut properties)
}

/// 写出一个 `SimpleMarker` 层。
fn marker_layer_xml(marker: &MarkerSymbol, diagnostics: &mut Vec<String>) -> String {
    let (shape, known) = marker_style_name(marker.style);
    if !known {
        diagnostics.push("unknown-style".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        // 角度直通：ArcObjects `IMarkerSymbol.Angle` 与 QGIS
        // `QgsMarkerSymbolLayer::setAngle` 的公开文档均为顺时针，按两者同向
        // 直接写出；该方向未由 10.1 原生取证确认（角度 getter `0x6eb5d310`
        // 只转发存储值，未在反编译成果中定位到绘制时的旋转方向）。
        ("angle", degrees(marker.angle, diagnostics)),
        ("cap_style", "square".into()),
        ("horizontal_anchor_point", "1".into()),
        ("joinstyle", "bevel".into()),
        ("name", shape.into()),
        // 偏移单位为磅；QGIS `offset` 为 `"x,y"`（单位见 `offset_unit`），
        // 两者都以 x 向右、y 向上为正。
        (
            "offset",
            format!(
                "{},{}",
                points_to_mm(marker.x_offset, diagnostics),
                points_to_mm(marker.y_offset, diagnostics)
            ),
        ),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("outline_style", "solid".into()),
        ("outline_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("outline_width_unit", "MM".into()),
        ("scale_method", "diameter".into()),
        ("size_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("size_unit", "MM".into()),
        ("vertical_anchor_point", "1".into()),
    ];
    if let Some(color) = color_xml(&marker.color, diagnostics) {
        properties.push(("color", color));
    }
    if let Some(color) = marker
        .outline_color
        .as_ref()
        .and_then(|c| color_xml(c, diagnostics))
    {
        properties.push(("outline_color", color));
    }
    match marker.outline_width {
        Some(width) if width > 0.0 => {
            properties.push(("outline_width", points_to_mm(width, diagnostics)));
        }
        _ => properties.push(("outline_width", "0".into())),
    }
    properties.push(("size", points_to_mm(marker.size, diagnostics)));
    layer_xml("SimpleMarker", &mut properties)
}

/// 写出一个 `RasterMarker` 层（源 PictureMarkerSymbol）；图像字节登记到
/// `images`，`imageFile` 写成相对工程文件的路径。
fn picture_layer_xml(
    picture: &PictureSymbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    let PictureImage::Bytes { format, data } = &picture.image;
    let image_file = images.register(*format, data);
    // QGIS 对尺寸 ≤ 0 的标记不绘制；保留原值并说明。
    if picture.size <= 0.0 {
        diagnostics.push("picture-symbol-size-invalid".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("alpha", "1".into()),
        // 角度方向同 SimpleMarker：按两者均为顺时针的假设直通。
        ("angle", degrees(picture.angle, diagnostics)),
        ("fixedAspectRatio", "0".into()),
        ("horizontal_anchor_point", "1".into()),
        ("imageFile", image_file),
        (
            "offset",
            format!(
                "{},{}",
                points_to_mm(picture.x_offset, diagnostics),
                points_to_mm(picture.y_offset, diagnostics)
            ),
        ),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("scale_method", "diameter".into()),
        ("size", points_to_mm(picture.size, diagnostics)),
        ("size_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("size_unit", "MM".into()),
        ("vertical_anchor_point", "1".into()),
    ];
    layer_xml("RasterMarker", &mut properties)
}

/// 写出一个 `RasterFill` 层（源 PictureFillSymbol）；图像字节登记到
/// `images`，图块尺寸为图片原始尺寸 × XScale/YScale（磅 → 毫米）。
fn picture_fill_layer_xml(
    fill: &PictureFillSymbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    let PictureImage::Bytes { format, data } = &fill.image;
    let image_file = images.register(*format, data);
    let width = fill.image_width * fill.x_scale;
    let height = fill.image_height * fill.y_scale;
    // QGIS 对尺寸 ≤ 0 的图块退化为「拉伸到面的边界」，不是平铺；保留原值
    // 并说明。
    if !(width > 0.0 && height > 0.0) {
        diagnostics.push("picture-fill-size-invalid".into());
    }
    if fill.x_separation != 0.0 || fill.y_separation != 0.0 {
        diagnostics.push("picture-fill-separation-unconverted".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("alpha", "1".into()),
        // 角度直通（方向假设同 SimpleMarker）。
        ("angle", degrees(fill.angle, diagnostics)),
        // 0 = Feature：图案锚定在要素/地图坐标上（QGIS 默认）。
        ("coordinate_mode", "0".into()),
        ("height", points_to_mm(height, diagnostics)),
        ("imageFile", image_file),
        (
            "offset",
            format!(
                "{},{}",
                points_to_mm(fill.x_offset, diagnostics),
                // QGIS 的图案偏移 +y 在画面上向下；ArcObjects 的 YOffset 按
                // 同为「向上为正」的约定直通，方向未由原生取证确认。
                points_to_mm(fill.y_offset, diagnostics)
            ),
        ),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("width", points_to_mm(width, diagnostics)),
        ("width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("width_unit", "MM".into()),
    ];
    layer_xml("RasterFill", &mut properties)
}

/// 写出一个 `RasterLine` 层（源 PictureLineSymbol）：图像拉伸到线宽并沿
/// 线重复；线宽与偏移由外层标量给出，内嵌填充的缩放/间距/角度/偏移在
/// `RasterLine` 中没有对应属性。
fn picture_line_layer_xml(
    line: &PictureLineSymbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    let PictureImage::Bytes { format, data } = &line.fill.image;
    let image_file = images.register(*format, data);
    // QGIS 对 line_width ≤ 0 的线层不绘制；保留原值并说明。
    if !(line.width > 0.0) {
        diagnostics.push("picture-line-width-invalid".into());
    }
    let fill = &line.fill;
    if fill.x_scale != 1.0
        || fill.y_scale != 1.0
        || fill.x_separation != 0.0
        || fill.y_separation != 0.0
        || fill.angle != 0.0
        || fill.x_offset != 0.0
        || fill.y_offset != 0.0
        || line.rotate
    {
        diagnostics.push("picture-line-fill-partial".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("alpha", "1".into()),
        ("capstyle", "round".into()),
        ("imageFile", image_file),
        ("joinstyle", "round".into()),
        ("line_width", points_to_mm(line.width, diagnostics)),
        ("line_width_unit", "MM".into()),
        ("offset", points_to_mm(line.offset, diagnostics)),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
    ];
    layer_xml("RasterLine", &mut properties)
}

/// 写出一个 `SimpleLine` 层。
fn line_layer_xml(line: &LineSymbol, diagnostics: &mut Vec<String>) -> String {
    let (style, known) = line_style_name(line.style);
    if !known {
        diagnostics.push("unknown-style".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("align_dash_pattern", "0".into()),
        ("capstyle", "square".into()),
        ("customdash", "5;2".into()),
        ("customdash_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("customdash_unit", "MM".into()),
        ("dash_pattern_offset", "0".into()),
        (
            "dash_pattern_offset_map_unit_scale",
            "3x:0,0,0,0,0,0".into(),
        ),
        ("dash_pattern_offset_unit", "MM".into()),
        ("draw_inside_polygon", "0".into()),
        ("joinstyle", "bevel".into()),
        ("line_style", style.into()),
        ("line_width_unit", "MM".into()),
        ("offset", "0".into()),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("ring_filter", "0".into()),
        ("trim_distance_end", "0".into()),
        ("trim_distance_end_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("trim_distance_end_unit", "MM".into()),
        ("trim_distance_start", "0".into()),
        (
            "trim_distance_start_map_unit_scale",
            "3x:0,0,0,0,0,0".into(),
        ),
        ("trim_distance_start_unit", "MM".into()),
        ("tweak_dash_pattern_on_corners", "0".into()),
        ("use_custom_dash", "0".into()),
        ("width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
    ];
    if let Some(color) = color_xml(&line.color, diagnostics) {
        properties.push(("line_color", color));
    }
    properties.push(("line_width", points_to_mm(line.width, diagnostics)));
    layer_xml("SimpleLine", &mut properties)
}

/// 写出一个 `SimpleFill` 层；轮廓线按 QGIS 默认的 `SimpleLine` 属性合并。
fn fill_layer_xml(fill: &FillSymbol, diagnostics: &mut Vec<String>) -> String {
    let (style, known) = fill_style_name(fill.style);
    if !known {
        diagnostics.push("unknown-style".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("border_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("joinstyle", "bevel".into()),
        ("offset", "0,0".into()),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("outline_width_unit", "MM".into()),
        ("style", style.into()),
    ];
    if let Some(color) = color_xml(&fill.color, diagnostics) {
        properties.push(("color", color));
    }
    match fill.outline.as_ref() {
        Some(outline) => {
            let (outline_style, outline_known) = line_style_name(outline.style);
            if !outline_known {
                diagnostics.push("unknown-style".into());
            }
            properties.push(("outline_style", outline_style.into()));
            if let Some(color) = color_xml(&outline.color, diagnostics) {
                properties.push(("outline_color", color));
            }
            properties.push(("outline_width", points_to_mm(outline.width, diagnostics)));
        }
        None => {
            // 源无轮廓：QGIS 的 SimpleFill 没有单独的「无轮廓」开关，
            // 以 `outline_style=no` 表达。
            properties.push(("outline_style", "no".into()));
            properties.push(("outline_color", "35,35,35,255".into()));
            properties.push(("outline_width", "0.26".into()));
        }
    }
    layer_xml("SimpleFill", &mut properties)
}

/// 按键的字典序写出层属性（QGIS 的 QMap 顺序）。
fn layer_xml(class: &str, properties: &mut Vec<(&str, String)>) -> String {
    let mut out = layer_open_xml(class, properties);
    out.push_str("</layer>");
    out
}

/// 层元素的开头：起始标签、属性块与 data-defined 属性块，不含子符号与
/// 结束标签（图案填充在其后内嵌子符号）。
fn layer_open_xml(class: &str, properties: &mut Vec<(&str, String)>) -> String {
    layer_open_xml_with_data_defined(class, properties, EMPTY_DATA_DEFINED)
}

fn layer_open_xml_with_data_defined(
    class: &str,
    properties: &mut Vec<(&str, String)>,
    data_defined: &str,
) -> String {
    properties.sort_by(|a, b| a.0.cmp(b.0));
    let mut out = String::new();
    let _ = write!(
        out,
        "<layer class=\"{}\" enabled=\"1\" id=\"{}\" locked=\"0\" pass=\"0\">",
        class,
        xml(&layer_id(class))
    );
    out.push_str("<Option type=\"Map\">");
    for (key, value) in properties.iter() {
        let _ = write!(
            out,
            "<Option name=\"{}\" type=\"QString\" value=\"{}\"/>",
            xml(key),
            xml(value)
        );
    }
    out.push_str("</Option>");
    out.push_str(data_defined);
    out
}

/// 写出符号内的一层；图案填充层会内嵌子符号并登记其中的图片。
fn layer_xml_for(
    layer: &SymbolLayer,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    match layer {
        SymbolLayer::Marker(marker) => marker_layer_xml(marker, diagnostics),
        SymbolLayer::FontMarker(marker) => font_marker_layer_xml(marker, diagnostics),
        SymbolLayer::Picture(picture) => picture_layer_xml(picture, images, diagnostics),
        SymbolLayer::PictureFill(fill) => picture_fill_layer_xml(fill, images, diagnostics),
        SymbolLayer::PictureLine(line) => picture_line_layer_xml(line, images, diagnostics),
        SymbolLayer::GradientFill(fill) => patterns::gradient_fill_layer_xml(fill, diagnostics),
        SymbolLayer::LinePatternFill(fill) => {
            patterns::line_pattern_fill_layer_xml(fill, images, diagnostics)
        }
        SymbolLayer::PointPatternFill(fill) => {
            patterns::point_pattern_fill_layer_xml(fill, images, diagnostics)
        }
        SymbolLayer::CartographicLine(line) => {
            lines::cartographic_line_layer_xml(line, diagnostics)
        }
        SymbolLayer::MarkerLine(line) => lines::marker_line_layer_xml(line, images, diagnostics),
        SymbolLayer::HashLine(line) => hash_line::hash_line_layer_xml(line, diagnostics),
        SymbolLayer::ArrowMarker(arrow) => lines::arrow_marker_layer_xml(arrow, diagnostics),
        SymbolLayer::DotDensityFill(fill) => {
            lines::dot_density_fill_layer_xml(fill, images, diagnostics)
        }
        SymbolLayer::Line(line) => line_layer_xml(line, diagnostics),
        SymbolLayer::Fill(fill) => fill_layer_xml(fill, diagnostics),
        SymbolLayer::Unsupported { .. } => String::new(),
    }
}

/// 层 id：QGIS 写出 `{8-4-4-4-12}` 形式；这里按层类名生成固定值，保持输出确定。
fn layer_id(class: &str) -> String {
    let stem = match class {
        "SimpleMarker" => "0a1b2c3d",
        "SimpleLine" => "1b2c3d4e",
        "FontMarker" => "3d4e5f60",
        "RasterMarker" => "4e5f6071",
        "RasterFill" => "5f607182",
        "RasterLine" => "60718293",
        "GradientFill" => "718293a4",
        "LinePatternFill" => "8293a4b5",
        "PointPatternFill" => "93a4b5c6",
        "MarkerLine" => "a4b5c6d7",
        _ => "2c3d4e5f",
    };
    format!("{{{stem}-0000-4000-8000-000000000000}}")
}

/// 带诊断的符号写出结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymbolXml {
    pub xml: String,
    pub diagnostics: Vec<String>,
}

/// 写出完整的 `<symbol>` 并附带诊断；维度由 [`symbol_dimension`] 决定。
///
/// 致命错误（`Err`）只有没有可写出的层（`no-supported-layer`）。
/// 诊断（`Ok` 内）：`unsupported-color`（省略了颜色属性）、`unknown-style`
/// （已回退到默认样式）、`invalid-number`（已按 `0` 写出）、字体标记的
/// `font-marker-character-unavailable`（省略 `chr`）、
/// `font-marker-font-unavailable`（回退 `Arial`）与
/// `font-marker-style-partial`（字重/下划线/删除线未写出）、图片标记的
/// `picture-symbol-size-invalid`（尺寸 ≤ 0，QGIS 不绘制）、图片填充的
/// `picture-fill-size-invalid`（图块尺寸 ≤ 0，QGIS 退化为拉伸到面边界）与
/// `picture-fill-separation-unconverted`（图块间距无 QGIS 对应）、图片线的
/// `picture-line-width-invalid`（线宽 ≤ 0，QGIS 不绘制）与
/// `picture-line-fill-partial`（内嵌填充的缩放/间距/角度/偏移或 Rotate 未
/// 写出）、渐变填充的 `gradient-type-partial`（Rectangular/Buffered 按径向
/// 近似）、`gradient-percentage-unconverted`（GradientPercentage 未写出）与
/// 线/点状填充的 `line-pattern-distance-invalid` /
/// `point-pattern-distance-invalid`（间距 ≤ 0）与
/// `point-pattern-random-unconverted`（随机样式按网格写出）。
///
/// 本入口不收集图片字节：含 `Picture` 层的符号请用
/// [`symbol_xml_with_images`]，否则 `imageFile` 指向的文件不会被写出。
pub fn symbol_xml_with_diagnostics(symbol: &Symbol, name: &str) -> Result<SymbolXml, Vec<String>> {
    symbol_xml_with_images(symbol, name, &mut ImageRegistry::default())
}

/// [`symbol_xml_with_diagnostics`] 的收集图片版本：图片层登记到 `images`，
/// 调用方负责把 `images` 中的文件写到工程文件所在目录。
pub fn symbol_xml_with_images(
    symbol: &Symbol,
    name: &str,
    images: &mut ImageRegistry,
) -> Result<SymbolXml, Vec<String>> {
    let Some(dimension) = symbol_dimension(symbol) else {
        return Err(vec!["no-supported-layer".into()]);
    };
    let mut diagnostics = Vec::new();
    let mut out = String::new();
    let kind = match dimension {
        SymbolDimension::Marker => "marker",
        SymbolDimension::Line => "line",
        SymbolDimension::Fill => "fill",
    };
    let _ = write!(
        out,
        "<symbol alpha=\"1\" clip_to_extent=\"1\" force_rhr=\"0\" frame_rate=\"10\" is_animated=\"0\" name=\"{}\" type=\"{}\">",
        xml(name),
        kind
    );
    out.push_str(&data_defined_xml());
    for layer in &symbol.layers {
        out.push_str(&layer_xml_for(layer, images, &mut diagnostics));
    }
    out.push_str("</symbol>");
    Ok(SymbolXml {
        xml: out,
        diagnostics,
    })
}

/// [`symbol_xml_with_diagnostics`] 的简写：丢弃非致命诊断。
pub fn symbol_xml(symbol: &Symbol, name: &str) -> Result<String, Vec<String>> {
    symbol_xml_with_diagnostics(symbol, name).map(|result| result.xml)
}

/// 写出完整的 `singleSymbol` 渲染器 XML。
pub fn single_symbol_renderer_xml(symbol: &Symbol) -> Result<String, Vec<String>> {
    let body = symbol_xml(symbol, "0")?;
    let mut out = String::new();
    out.push_str(
        "<renderer-v2 enableorderby=\"0\" forceraster=\"0\" referencescale=\"-1\" symbollevels=\"0\" type=\"singleSymbol\">",
    );
    out.push_str("<symbols>");
    out.push_str(&body);
    out.push_str("</symbols>");
    out.push_str("<rotation/><sizescale/>");
    out.push_str(&data_defined_xml());
    out.push_str("</renderer-v2>");
    Ok(out)
}

/// [`single_symbol_renderer_xml`] 的带诊断版本。
pub fn single_symbol_renderer_xml_with_diagnostics(
    symbol: &Symbol,
) -> Result<SymbolXml, Vec<String>> {
    single_symbol_renderer_xml_with_images(symbol, &mut ImageRegistry::default())
}

/// [`single_symbol_renderer_xml_with_diagnostics`] 的收集图片版本。
pub fn single_symbol_renderer_xml_with_images(
    symbol: &Symbol,
    images: &mut ImageRegistry,
) -> Result<SymbolXml, Vec<String>> {
    let body = symbol_xml_with_images(symbol, "0", images)?;
    let mut out = String::new();
    out.push_str(
        "<renderer-v2 enableorderby=\"0\" forceraster=\"0\" referencescale=\"-1\" symbollevels=\"0\" type=\"singleSymbol\">",
    );
    out.push_str("<symbols>");
    out.push_str(&body.xml);
    out.push_str("</symbols>");
    out.push_str("<rotation/><sizescale/>");
    out.push_str(&data_defined_xml());
    out.push_str("</renderer-v2>");
    Ok(SymbolXml {
        xml: out,
        diagnostics: body.diagnostics,
    })
}
