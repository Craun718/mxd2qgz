//! 制图线、标记线、箭头标记与点密度填充层的写出（QGIS 4.4.0-Auckland 实测
//! 的 XML 结构）。
//!
//! - `SimpleLine`（源 CartographicLineSymbol）：`capstyle` 取 `flat`/`round`/
//!   `square`，`joinstyle` 取 `miter`/`round`/`bevel`（`QgsSymbolLayerUtils::
//!   encodePenCapStyle/encodePenJoinStyle` 的全部合法值）；`MiterLimit` 没有
//!   对应属性（Qt 画笔固定斜接限制），`Flip`、`LineStartOffset`、
//!   `DecorationOnTop` 只影响层序；线装饰另写为 `MarkerLine` 层。刻线模板
//!   写成 `customdash`：图案元素按绘制顺序展开为 `Interval × mark;Interval
//!   × gap`（磅），`customdash_unit="Point"`、`use_custom_dash="1"`。
//!   PyQGIS 4.4.1 实测：数组以实段开头、实段与空段交替并循环，任意偶数长度
//!   的多元素数组都能正确重复；缺少 `use_custom_dash` 或为 0 时渲染为实线；
//!   奇数长度数组不会自动补空段。无法逐段表达的模板（见
//!   `LineTemplate::unconverted_reason`）保留实线属性，由投影层诊断。
//! - `MarkerLine`（源 MarkerLineSymbol）：属性为 `interval`、`interval_unit`、
//!   `offset`、`offset_unit`、`offset_along_line`、`rotate`、`placements`；子符号是层内
//!   `data_defined_properties` 之后的 `<symbol type="marker">`。`placements`
//!   接受 `|` 分隔的名字（`FirstVertex|CentralPoint|LastVertex`）或数值。
//!   最小属性集（只含 interval/offset/rotate/placements 与单位）读回正确，
//!   这里仍写出 QGIS 自身保存时的完整默认属性。`rotate` 默认为沿线旋转
//!   （`QgsMarkerLineSymbolLayer::rotateSymbols()` 默认 `True`）。
//! - `SimpleMarker` 的 `arrow` 形状（源 ArrowMarkerSymbol）：QGIS 4.4 的
//!   `arrow` 是一支朝上的实心箭头（像素实测），而 ArcObjects 的箭头标记在
//!   角度 0 时沿 x 轴向右，因此写出角度为源角度 + 90°。QGIS 箭头的
//!   `size` 是箭头长度，头部宽度固定为长度的一半（像素实测）；长度按源
//!   `Length` 写出，源 `Width` 的比例无法表达，只诊断。
//!   `arrowhead` 在描边宽度为 0 时几乎不绘制，`filled_arrowhead` 朝左，
//!   都不选。
//! - `PointPatternFill`（源 DotDensityFillSymbol）：`distance_x/y` 取
//!   `DotSpacing`，点子符号取第一个标记。ArcMap 的点密度按渲染器字段值
//!   生成随机点，QGIS 没有对应的填充层，这里只是固定网格的视觉近似。

use super::{
    EMPTY_DATA_DEFINED, ImageRegistry, color_xml, degrees, layer_open_xml_with_data_defined,
    layer_xml, points_to_mm,
};
use crate::model::{
    ArrowMarkerSymbol, CartographicLineSymbol, DotDensityFillSymbol, LineCap, LineJoin,
    LineTemplate, MarkerLineOffset, MarkerLinePlacement, MarkerLineSymbol, Symbol,
};

/// 磅值的十进制文本（最多 6 位小数，去掉尾零）。
fn points_text(value: f64) -> String {
    let mut text = format!("{value:.6}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').into();
    }
    text
}

fn placement_name(placement: MarkerLinePlacement) -> &'static str {
    match placement {
        MarkerLinePlacement::Interval => "Interval",
        MarkerLinePlacement::Vertex => "Vertex",
        MarkerLinePlacement::FirstVertex => "FirstVertex",
        MarkerLinePlacement::LastVertex => "LastVertex",
        MarkerLinePlacement::CentralPoint => "CentralPoint",
    }
}

/// 把图层元素与内嵌子符号拼成完整的层元素。
fn layer_with_sub_symbol(
    class: &str,
    properties: &mut Vec<(&str, String)>,
    kind: &str,
    symbol: &Symbol,
    data_defined: &str,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    let mut out = layer_open_xml_with_data_defined(class, properties, data_defined);
    out.push_str(&super::patterns::sub_symbol_xml(
        kind,
        symbol,
        images,
        diagnostics,
    ));
    out.push_str("</layer>");
    out
}

/// 写出一个 `SimpleLine` 层（源 CartographicLineSymbol）。
pub(super) fn cartographic_line_layer_xml(
    line: &CartographicLineSymbol,
    diagnostics: &mut Vec<String>,
) -> String {
    let cap = match line.cap {
        Some(LineCap::Butt) => "flat",
        Some(LineCap::Round) => "round",
        Some(LineCap::Square) => "square",
        None => "flat",
    };
    let join = match line.join {
        Some(LineJoin::Miter) => "miter",
        Some(LineJoin::Round) => "round",
        Some(LineJoin::Bevel) => "bevel",
        None => "bevel",
    };
    let mut unmapped = Vec::new();
    if let Some(limit) = line.miter_limit {
        if limit.is_finite() && limit != 0.0 {
            unmapped.push(format!("MiterLimit={limit}"));
        }
    }
    if line.flip {
        unmapped.push("Flip".to_string());
    }
    if line.line_start_offset.is_some_and(|value| value != 0.0) {
        unmapped.push("LineStartOffset".to_string());
    }
    if !unmapped.is_empty() {
        diagnostics.push(format!(
            "cartographic-line-partial: 制图线的 {} 在 QGIS SimpleLine 中没有对应属性，未写出",
            unmapped.join("、")
        ));
    }
    // 刻线模板：每个图案元素依次写出 Interval × mark、Interval × gap（磅）。
    // QGIS 的 customdash 以实段开头、实段与空段交替并循环，正好对应 10.1
    // 逐段推进 0x6eb874e0 的元素顺序；use_custom_dash 必须为 1。
    let (customdash, customdash_unit, use_custom_dash) = match line
        .template
        .as_ref()
        .and_then(LineTemplate::segment_lengths)
    {
        Some(lengths) => (
            lengths
                .iter()
                .map(|length| points_text(*length))
                .collect::<Vec<_>>()
                .join(";"),
            "Point",
            "1",
        ),
        None => ("5;2".to_string(), "MM", "0"),
    };
    let mut properties: Vec<(&str, String)> = vec![
        ("align_dash_pattern", "0".into()),
        ("capstyle", cap.into()),
        ("customdash", customdash),
        ("customdash_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("customdash_unit", customdash_unit.into()),
        ("dash_pattern_offset", "0".into()),
        (
            "dash_pattern_offset_map_unit_scale",
            "3x:0,0,0,0,0,0".into(),
        ),
        ("dash_pattern_offset_unit", "MM".into()),
        ("draw_inside_polygon", "0".into()),
        ("joinstyle", join.into()),
        ("line_style", "solid".into()),
        ("line_width_unit", "MM".into()),
        ("offset", points_to_mm(line.offset, diagnostics)),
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
        ("use_custom_dash", use_custom_dash.into()),
        ("width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
    ];
    if let Some(color) = color_xml(&line.color, diagnostics) {
        properties.push(("line_color", color));
    }
    properties.push(("line_width", points_to_mm(line.width, diagnostics)));
    layer_xml("SimpleLine", &mut properties)
}

/// 写出一个 `MarkerLine` 层（源 MarkerLineSymbol）；内嵌点符号作为子符号。
pub(super) fn marker_line_layer_xml(
    line: &MarkerLineSymbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    let has_interval = line.placements.contains(&MarkerLinePlacement::Interval);
    if has_interval && !(line.interval > 0.0) {
        diagnostics.push("marker-line-interval-invalid".into());
    }
    let mut unmapped = Vec::new();
    if line.flip {
        unmapped.push("Flip".to_string());
    }
    if !unmapped.is_empty() {
        diagnostics.push(format!(
            "marker-line-partial: 标记线的 {} 在 QGIS MarkerLine 中没有对应属性，未写出",
            unmapped.join("、")
        ));
    }
    let rotate = match line.rotate_along_line {
        Some(true) => "1",
        Some(false) => "0",
        None => {
            // 主标记线源流没有旋转字段，按 QGIS 默认并说明。
            diagnostics.push(
                "marker-line-rotation-unconfirmed: 标记按线方向旋转（QGIS 默认）；ArcMap 标记线是否沿线旋转标记未由 10.1 原生取证确认"
                    .into(),
            );
            "1"
        }
    };
    let placements = if line.placements.is_empty() {
        diagnostics.push("marker-line-placement-invalid".into());
        "Interval".to_string()
    } else {
        line.placements
            .iter()
            .map(|placement| placement_name(*placement))
            .collect::<Vec<_>>()
            .join("|")
    };
    let (offset_along_line, offset_along_line_unit, data_defined) = match line.offset_along_line {
        MarkerLineOffset::Points(value) => (
            points_to_mm(value, diagnostics),
            "MM",
            EMPTY_DATA_DEFINED.to_string(),
        ),
        MarkerLineOffset::MapUnits(value) if value.is_finite() => {
            (value.to_string(), "MapUnit", EMPTY_DATA_DEFINED.to_string())
        }
        MarkerLineOffset::MapUnits(_) => {
            diagnostics.push("marker-line-offset-invalid".into());
            ("0".to_string(), "MapUnit", EMPTY_DATA_DEFINED.to_string())
        }
        MarkerLineOffset::Fraction(ratio) if ratio.is_finite() && (0.0..=1.0).contains(&ratio) => {
            let ratio = degrees(ratio, diagnostics);
            let expression = format!("length($geometry) * {ratio}");
            let data_defined = format!(
                "<data_defined_properties><Option type=\"Map\"><Option name=\"name\" type=\"QString\" value=\"\"/><Option name=\"properties\" type=\"Map\"><Option name=\"offsetAlongLine\" type=\"Map\"><Option name=\"active\" type=\"bool\" value=\"true\"/><Option name=\"expression\" type=\"QString\" value=\"{expression}\"/><Option name=\"type\" type=\"int\" value=\"3\"/></Option></Option><Option name=\"type\" type=\"QString\" value=\"collection\"/></Option></data_defined_properties>"
            );
            ("0".to_string(), "MapUnit", data_defined)
        }
        MarkerLineOffset::Fraction(_) => {
            diagnostics.push("marker-line-offset-invalid".into());
            ("0".to_string(), "MM", EMPTY_DATA_DEFINED.to_string())
        }
    };
    let mut properties: Vec<(&str, String)> = vec![
        ("average_angle_length", "4".into()),
        ("average_angle_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("average_angle_unit", "MM".into()),
        ("blank_segments_unit", "MapUnit".into()),
        ("interval", points_to_mm(line.interval, diagnostics)),
        ("interval_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("interval_unit", "MM".into()),
        ("offset", points_to_mm(line.offset, diagnostics)),
        ("offset_along_line", offset_along_line),
        ("offset_along_line_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_along_line_unit", offset_along_line_unit.into()),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("place_on_every_part", "true".into()),
        ("placements", placements),
        ("ring_filter", "0".into()),
        ("rotate", rotate.into()),
        ("trim_distance_end", "0".into()),
        ("trim_distance_end_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("trim_distance_end_unit", "MM".into()),
        ("trim_distance_start", "0".into()),
        (
            "trim_distance_start_map_unit_scale",
            "3x:0,0,0,0,0,0".into(),
        ),
        ("trim_distance_start_unit", "MM".into()),
    ];
    layer_with_sub_symbol(
        "MarkerLine",
        &mut properties,
        "marker",
        &line.marker,
        &data_defined,
        images,
        diagnostics,
    )
}

/// 写出一个 `SimpleMarker` 箭头层（源 ArrowMarkerSymbol）。
pub(super) fn arrow_marker_layer_xml(
    arrow: &ArrowMarkerSymbol,
    diagnostics: &mut Vec<String>,
) -> String {
    if !(arrow.length > 0.0) {
        diagnostics.push("arrow-marker-size-invalid".into());
    }
    // QGIS 箭头的 `size` 是箭头长度，头部宽度固定为长度的一半（像素实测）；
    // 长度按源 `Length` 写出，源 `Width` 与 Style 不保留。
    diagnostics.push(
        "arrow-marker-partial: 箭头长度按 Length 写出，箭头头部宽度固定为 Length 的一半；源 Width 与 Style 无法由 QGIS SimpleMarker 表达"
            .into(),
    );
    let mut properties: Vec<(&str, String)> = vec![
        // QGIS 的 arrow 形状朝上；源角度 0 时箭头沿 x 轴向右，加 90° 对齐。
        ("angle", degrees(arrow.angle + 90.0, diagnostics)),
        ("cap_style", "square".into()),
        ("horizontal_anchor_point", "1".into()),
        ("joinstyle", "bevel".into()),
        ("name", "arrow".into()),
        (
            "offset",
            format!(
                "{},{}",
                points_to_mm(arrow.x_offset, diagnostics),
                points_to_mm(arrow.y_offset, diagnostics)
            ),
        ),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("outline_style", "no".into()),
        ("outline_width", "0".into()),
        ("outline_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("outline_width_unit", "MM".into()),
        ("scale_method", "diameter".into()),
        ("size_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("size_unit", "MM".into()),
        ("vertical_anchor_point", "1".into()),
    ];
    if let Some(color) = color_xml(&arrow.color, diagnostics) {
        properties.push(("color", color));
    }
    properties.push(("size", points_to_mm(arrow.length, diagnostics)));
    layer_xml("SimpleMarker", &mut properties)
}

/// 写出一个 `PointPatternFill` 层（源 DotDensityFillSymbol）；第一个点标记
/// 作为子符号，网格间距取 `DotSpacing`。
pub(super) fn dot_density_fill_layer_xml(
    fill: &DotDensityFillSymbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    if !(fill.dot_spacing > 0.0) {
        diagnostics.push("dot-density-spacing-invalid".into());
    }
    diagnostics.push(
        "dot-density-approximate: ArcMap 点密度按渲染器字段值在面内随机布点，QGIS 没有对应的填充层，按 DotSpacing 的固定网格近似"
            .into(),
    );
    let mut unmapped = Vec::new();
    if fill.markers.len() > 1 {
        unmapped.push(format!("其余 {} 个点标记", fill.markers.len() - 1));
    }
    if fill.use_masking {
        unmapped.push("UseMasking".to_string());
    }
    if fill.exclude_mask == Some(true) {
        unmapped.push("ExcludeMask".to_string());
    }
    if fill.background_color.is_some() {
        unmapped.push("BackgroundColor".to_string());
    }
    if fill
        .dot_counts
        .as_ref()
        .is_some_and(|counts| !counts.is_empty())
    {
        unmapped.push("DotCount".to_string());
    }
    if fill.fixed_placement {
        // 固定布点由网格天然满足，不算缺口。
    }
    if !unmapped.is_empty() {
        diagnostics.push(format!(
            "dot-density-partial: 点密度的 {} 未映射",
            unmapped.join("、")
        ));
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("angle", "0".into()),
        ("distance_x", points_to_mm(fill.dot_spacing, diagnostics)),
        ("distance_x_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("distance_x_unit", "MM".into()),
        ("distance_y", points_to_mm(fill.dot_spacing, diagnostics)),
        ("distance_y_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("distance_y_unit", "MM".into()),
        ("offset_x", "0".into()),
        ("offset_x_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_x_unit", "MM".into()),
        ("offset_y", "0".into()),
        ("offset_y_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_y_unit", "MM".into()),
        ("outline_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("outline_width_unit", "MM".into()),
    ];
    let Some(marker) = fill.markers.first() else {
        // 投影层已保证至少一个标记；此分支只防御模型被手工构造的情况。
        diagnostics.push("dot-density-unconverted".into());
        return String::new();
    };
    layer_with_sub_symbol(
        "PointPatternFill",
        &mut properties,
        "marker",
        marker,
        EMPTY_DATA_DEFINED,
        images,
        diagnostics,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Color;

    fn line(template: Option<LineTemplate>) -> CartographicLineSymbol {
        CartographicLineSymbol {
            color: Color::Rgb {
                r: 0,
                g: 0,
                b: 255,
                alpha: 255,
            },
            width: 1.5,
            cap: Some(LineCap::Butt),
            join: Some(LineJoin::Miter),
            offset: 0.0,
            flip: false,
            miter_limit: None,
            line_start_offset: None,
            decoration_on_top: None,
            template,
            line_decoration: Vec::new(),
        }
    }

    fn template(interval: f64, marks: &[[f64; 2]]) -> LineTemplate {
        LineTemplate {
            interval,
            marks: marks.to_vec(),
        }
    }

    /// 层 XML 中某个属性的值。
    fn property(xml: &str, key: &str) -> Option<String> {
        let doc = roxmltree::Document::parse(xml).unwrap();
        doc.descendants()
            .find(|node| node.has_tag_name("Option") && node.attribute("name") == Some(key))
            .and_then(|node| node.attribute("value"))
            .map(str::to_owned)
    }

    #[test]
    fn template_flattens_every_pattern_element_in_points() {
        let mut diagnostics = Vec::new();
        let xml = cartographic_line_layer_xml(
            &line(Some(template(8.0, &[[1.0, 1.0], [0.5, 0.5], [0.25, 0.25]]))),
            &mut diagnostics,
        );
        assert_eq!(property(&xml, "customdash").as_deref(), Some("8;8;4;4;2;2"));
        assert_eq!(property(&xml, "customdash_unit").as_deref(), Some("Point"));
        assert_eq!(property(&xml, "use_custom_dash").as_deref(), Some("1"));
        assert_eq!(property(&xml, "line_style").as_deref(), Some("solid"));
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.contains("template")),
            "{diagnostics:?}"
        );
    }

    #[test]
    fn fractional_lengths_keep_six_decimals_at_most() {
        let mut diagnostics = Vec::new();
        let xml = cartographic_line_layer_xml(
            &line(Some(template(10.0, &[[1.0, 0.4], [0.6, 0.3]]))),
            &mut diagnostics,
        );
        assert_eq!(property(&xml, "customdash").as_deref(), Some("10;4;6;3"));
    }

    #[test]
    fn unconverted_templates_keep_the_solid_line_defaults() {
        for template in [
            template(0.0, &[[1.0, 1.0]]),
            template(-5.0, &[[1.0, 1.0]]),
            template(f64::NAN, &[[1.0, 1.0]]),
            template(10.0, &[]),
            template(10.0, &[[1.0, 0.0]]),
            template(10.0, &[[0.0, 1.0]]),
            template(10.0, &[[1.0, 1.0], [-1.0, 1.0]]),
        ] {
            assert!(template.unconverted_reason().is_some(), "{template:?}");
            assert!(template.segment_lengths().is_none(), "{template:?}");
            let mut diagnostics = Vec::new();
            let xml = cartographic_line_layer_xml(&line(Some(template)), &mut diagnostics);
            assert_eq!(property(&xml, "customdash").as_deref(), Some("5;2"));
            assert_eq!(property(&xml, "customdash_unit").as_deref(), Some("MM"));
            assert_eq!(property(&xml, "use_custom_dash").as_deref(), Some("0"));
        }
        let mut diagnostics = Vec::new();
        let xml = cartographic_line_layer_xml(&line(None), &mut diagnostics);
        assert_eq!(property(&xml, "use_custom_dash").as_deref(), Some("0"));
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
    }

    #[test]
    fn converted_templates_report_no_reason() {
        let template = template(10.0, &[[1.0, 0.4], [0.6, 0.3]]);
        assert_eq!(template.unconverted_reason(), None);
        assert_eq!(template.segment_lengths(), Some(vec![10.0, 4.0, 6.0, 3.0]));
    }
}
