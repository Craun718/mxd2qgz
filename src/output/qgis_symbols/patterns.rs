//! 渐变、线与点状填充层的写出（QGIS 4.4.0-Auckland 实测的 XML 结构）。
//!
//! - `GradientFill`：`type` 为 0 Linear、1 Radial、2 Conical；`color_type`
//!   0 为双色（`color` 与 `gradient_color2`），1 为色带（`color`、`color1`、
//!   `color2` 与 `stops`）。`stops` 的每项为 `位置;r,g,b,a;rgb;ccw`，各项以
//!   `:` 分隔，只含首末之间的停靠点（首末颜色由 `color1`/`color2` 承担）；
//!   省略 `,rgb:…` 后缀的颜色也能正确读回。Linear 的渐变轴由
//!   `reference_point1/2` 与 `angle`（围绕包围盒中心顺时针旋转参考点，
//!   度）决定；参考点为包围盒内 0..1 的归一化坐标，y 轴向下。Radial 以
//!   `reference_point1` 为圆心、到 `reference_point2` 的距离为半径。
//!
//! 渐变方向的约定（未经 10.1 原生取证确认，按 ArcObjects 公开文档的通行
//! 理解）：Linear 样式自左向右、首色在左，`GradientAngle` 为自北顺时针的
//! 角度。QGIS 的 `reference_point1` 是首色起点、`angle` 围绕中心顺时针
//! 旋转参考点，因此起点写 `(0, 0.5)`、终点写 `(1, 0.5)`，`angle` 直通。
//! - `LinePatternFill`：`angle`、`distance`、`offset`。`angle` 的实际约定经
//!   像素渲染确认：0 为水平线、45 为「/」、90 为竖线、135 为「\」，即自
//!   水平方向逆时针（度），与文档字符串「自北顺时针」不符。
//!   图案线的宽度与颜色来自内嵌的线子符号：实测层属性 `line_width` 与
//!   `color` 对渲染无效（属性写 0.2 而子符号 0.8 时仍按 0.8 mm 绘出），
//!   故与 QGIS 自身写出一致，`line_width` 写 0、不写 `color`。
//! - `PointPatternFill`：`distance_x/y`、`offset_x/y`、`angle`（图案整体
//!   旋转），点子符号同样内嵌。
//! - 子符号是层元素内、`data_defined_properties` 之后的完整
//!   `<symbol name="@0@0" type="line|marker">`，不是属性。
//!
//! 线填充的 `Angle` 与点状填充的 `GridAngle` 按两者同向的假设直通（10.1
//! 绘制路径未定位，见投影模块的说明）。

use super::{
    ImageRegistry, color_xml, data_defined_xml, degrees, layer_open_xml, layer_xml, layer_xml_for,
    points_to_mm, xml,
};
use crate::model::{GradientFillSymbol, LinePatternFillSymbol, PointPatternFillSymbol, Symbol};
use std::fmt::Write as _;

/// 渐变类型与 QGIS `type` 值；第二个值表示是否为已确认的 ESRI 成员，
/// 第三个表示是否为近似映射。
fn gradient_type_name(style: Option<i32>) -> (&'static str, bool, bool) {
    match style {
        // 线性渐变直接对应。
        Some(0) => ("0", true, false),
        // 圆形渐变对应径向渐变。
        Some(2) => ("1", true, false),
        // 矩形与缓冲渐变在 QGIS 没有对应，按径向渐变近似。
        Some(1) | Some(3) => ("1", true, true),
        _ => ("0", false, true),
    }
}

/// `QgsGradientColorRamp::stops` 的写出形式：`位置;颜色;rgb;ccw`。
/// 位置先钳制到 `0..=1`，避免 `-0` 或非有限值进入 XML。
fn stop_xml(position: f64, color: &str) -> String {
    let clamped = position.clamp(0.0, 1.0);
    if clamped < 5e-7 {
        return format!("0;{color};rgb;ccw");
    }
    let mut text = format!("{clamped:.6}");
    if text.contains('.') {
        text = text.trim_end_matches('0').trim_end_matches('.').into();
    }
    format!("{text};{color};rgb;ccw")
}

/// 写出一个 `GradientFill` 层。
pub(super) fn gradient_fill_layer_xml(
    fill: &GradientFillSymbol,
    diagnostics: &mut Vec<String>,
) -> String {
    let (kind, known, partial) = gradient_type_name(fill.style);
    if !known {
        diagnostics.push("unknown-style".into());
    }
    if partial {
        diagnostics.push("gradient-type-partial".into());
    }
    if (fill.percentage - 1.0).abs() > 1e-9 {
        diagnostics.push("gradient-percentage-unconverted".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("alpha", "1".into()),
        // 角度直通；QGIS 为顺时针（度），ArcMap 的 GradientAngle 方向未由
        // 原生取证确认。
        ("angle", degrees(fill.angle, diagnostics)),
        ("color_type", "1".into()),
        ("coordinate_mode", "0".into()),
        ("offset", "0,0".into()),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("rampType", "gradient".into()),
        ("type", kind.into()),
    ];
    let mut ordered: Vec<(f64, &crate::model::Color)> = fill
        .stops
        .iter()
        .map(|(position, color)| {
            let safe = if position.is_finite() {
                let clamped = position.clamp(0.0, 1.0);
                // 统一 `-0.0` 为 `+0.0`，避免 `total_cmp` 改变相同位置停靠点的顺序。
                if clamped == 0.0 { 0.0 } else { clamped }
            } else {
                diagnostics.push("invalid-number".into());
                0.0
            };
            (safe, color)
        })
        .collect();
    ordered.sort_by(|a, b| a.0.total_cmp(&b.0));
    if let (Some((_, first)), Some((_, last))) = (ordered.first(), ordered.last()) {
        if let Some(color) = color_xml(first, diagnostics) {
            properties.push(("color", color.clone()));
            properties.push(("color1", color));
        }
        if let Some(color) = color_xml(last, diagnostics) {
            properties.push(("color2", color));
        }
        if ordered.len() > 2 {
            let stops: Vec<String> = ordered[1..ordered.len() - 1]
                .iter()
                .filter_map(|(position, color)| {
                    color_xml(color, diagnostics).map(|color| stop_xml(*position, &color))
                })
                .collect();
            if !stops.is_empty() {
                properties.push(("stops", stops.join(":")));
            }
        }
    } else {
        diagnostics.push("gradient-ramp-unconverted".into());
    }
    // 线性渐变首色在包围盒左缘、沿 `angle` 自北顺时针转到右缘；径向渐变
    // 以包围盒中心为圆心、到右边缘中点为半径。ArcMap 的 Rectangular 与
    // Buffered 样式按径向近似。
    let (point1, point2) = if kind == "1" {
        ("0.5,0.5", "1,0.5")
    } else {
        ("0,0.5", "1,0.5")
    };
    properties.push(("reference_point1", point1.into()));
    properties.push(("reference_point1_iscentroid", "0".into()));
    properties.push(("reference_point2", point2.into()));
    properties.push(("reference_point2_iscentroid", "0".into()));
    layer_xml("GradientFill", &mut properties)
}

/// 写出一个 `LinePatternFill` 层；内嵌线符号作为子符号。
pub(super) fn line_pattern_fill_layer_xml(
    fill: &LinePatternFillSymbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    if !(fill.separation > 0.0) {
        diagnostics.push("line-pattern-distance-invalid".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("angle", degrees(fill.angle, diagnostics)),
        ("distance", points_to_mm(fill.separation, diagnostics)),
        ("distance_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("distance_unit", "MM".into()),
        ("line_width", "0".into()),
        ("line_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("line_width_unit", "MM".into()),
        ("offset", points_to_mm(fill.offset, diagnostics)),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("outline_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("outline_width_unit", "MM".into()),
    ];
    let mut out = layer_open_xml("LinePatternFill", &mut properties);
    out.push_str(&sub_symbol_xml("line", &fill.line, images, diagnostics));
    out.push_str("</layer>");
    out
}

/// 写出一个 `PointPatternFill` 层；内嵌点符号作为子符号。
pub(super) fn point_pattern_fill_layer_xml(
    fill: &PointPatternFillSymbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    if !(fill.x_separation > 0.0 && fill.y_separation > 0.0) {
        diagnostics.push("point-pattern-distance-invalid".into());
    }
    if fill.style != 0 {
        // esriMFSRandom 在 QGIS 没有对应的随机放置，按网格写出。
        diagnostics.push("point-pattern-random-unconverted".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        (
            "angle",
            degrees(fill.grid_angle.unwrap_or(0.0), diagnostics),
        ),
        ("distance_x", points_to_mm(fill.x_separation, diagnostics)),
        ("distance_x_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("distance_x_unit", "MM".into()),
        ("distance_y", points_to_mm(fill.y_separation, diagnostics)),
        ("distance_y_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("distance_y_unit", "MM".into()),
        ("offset_x", points_to_mm(fill.x_offset, diagnostics)),
        ("offset_x_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_x_unit", "MM".into()),
        ("offset_y", points_to_mm(fill.y_offset, diagnostics)),
        ("offset_y_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_y_unit", "MM".into()),
        ("outline_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("outline_width_unit", "MM".into()),
    ];
    let mut out = layer_open_xml("PointPatternFill", &mut properties);
    out.push_str(&sub_symbol_xml("marker", &fill.marker, images, diagnostics));
    out.push_str("</layer>");
    out
}

/// 图案填充的内嵌子符号（`name="@0@0"`），结构与顶层符号一致。
pub(super) fn sub_symbol_xml(
    kind: &str,
    symbol: &Symbol,
    images: &mut ImageRegistry,
    diagnostics: &mut Vec<String>,
) -> String {
    let mut out = String::new();
    let _ = write!(
        out,
        "<symbol alpha=\"1\" clip_to_extent=\"1\" force_rhr=\"0\" frame_rate=\"10\" \
         is_animated=\"0\" name=\"@0@0\" type=\"{}\">",
        xml(kind)
    );
    out.push_str(&data_defined_xml());
    for layer in &symbol.layers {
        out.push_str(&layer_xml_for(layer, images, diagnostics));
    }
    out.push_str("</symbol>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Color, GradientFillSymbol};

    fn rgb(r: u8, g: u8, b: u8) -> Color {
        Color::Rgb {
            r,
            g,
            b,
            alpha: 255,
        }
    }

    #[test]
    fn gradient_fill_handles_empty_unsorted_and_non_finite_stops() {
        let empty = GradientFillSymbol {
            stops: vec![],
            angle: 0.0,
            percentage: 1.0,
            interval_count: None,
            style: Some(0),
        };
        let mut diagnostics = Vec::new();
        let xml = gradient_fill_layer_xml(&empty, &mut diagnostics);
        assert!(diagnostics.contains(&"gradient-ramp-unconverted".to_string()));
        assert!(!xml.contains("name=\"color1\""));

        let messy = GradientFillSymbol {
            stops: vec![
                (1.5, rgb(255, 0, 0)),
                (f64::NAN, rgb(0, 0, 255)),
                (-0.0, rgb(0, 255, 0)),
                (0.5, rgb(255, 255, 0)),
            ],
            angle: 0.0,
            percentage: 1.0,
            interval_count: None,
            style: Some(0),
        };
        let mut diagnostics = Vec::new();
        let xml = gradient_fill_layer_xml(&messy, &mut diagnostics);
        assert!(diagnostics.contains(&"invalid-number".to_string()));
        assert!(xml.contains("name=\"color1\" type=\"QString\" value=\"0,0,255,255\""));
        assert!(xml.contains("name=\"color2\" type=\"QString\" value=\"255,0,0,255\""));
        assert!(xml.contains(
            "name=\"stops\" type=\"QString\" value=\"0;0,255,0,255;rgb;ccw:0.5;255,255,0,255;rgb;ccw\""
        ));
    }
}
