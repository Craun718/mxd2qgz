//! 哈希线层（源 HashLineSymbol）的写出：QGIS `MarkerLine`，每条刻线描边
//! 一个 `SimpleMarker name="line"` 子标记（QGIS 4.4.0-Auckland 实测的 XML 结构）。
//!
//! - `rotate=1`：子标记随线的方向旋转。QGIS 的 `line` 形状在角度 0 时竖直、
//!   角度顺时针；像素实测刻线方向（地图坐标、自 x 轴逆时针）= 切线角 +
//!   90° − 子标记角度。ArcMap 10.1 的刻线方向 = 切线角 + `Angle`（逆时针，
//!   Draw `0x6eb54e53` 把 `Angle` 加到模板切线角上），故子标记角度 =
//!   (90 − Angle) mod 180：默认 `Angle`=90 对应子标记角度 0（垂直于线）。
//! - `size` 是刻线中心线的长度（`Width`，磅 → 毫米；flat 端帽像素实测
//!   20 mm = 76 px，20 mm = 75.59 px），可见描边由 `outline_*` 绘制，颜色与
//!   线宽取 `HashSymbol` 的线层，`cap_style`/`joinstyle` 取制图线的 Cap/Join。
//!   源为简单线时没有 Cap 属性，取 flat 使可见长度等于 `Width`；简单线在
//!   10.1 中的端点样式未取证。
//! - `interval` 是相邻刻线的中心间距，`offset_along_line` 是线起点到首枚
//!   刻线的距离：QGIS 4.4 像素实测，标记位于 `offsetAlongLine + k × interval`
//!   （k ≥ 0；起点之前的位置不绘制，也不取模——along=53.3 px、interval=
//!   26.7 px 时首刻线仍在 53.3 px 处）。ArcMap 的正 `Offset` 沿切线逆时针
//!   90°（线的左侧，`0x6eb55327`），QGIS 的正偏移在线的右侧（像素实测），
//!   故 QGIS 偏移 = −`Offset`。

use super::{
    EMPTY_DATA_DEFINED, color_xml, data_defined_xml, degrees, layer_open_xml_with_data_defined,
    layer_xml, points_to_mm,
};
use crate::model::{HashLineStroke, HashLineSymbol, LineCap, LineJoin};
use std::fmt::Write as _;

/// 刻线子标记角度：见模块说明的角度公式。
fn tick_angle(angle: f64) -> f64 {
    (90.0 - angle).rem_euclid(180.0)
}

/// 写出一枚刻线（`SimpleMarker name="line"`）：同一哈希线的各描边共用
/// 角度与长度，颜色、线宽、端点与连接样式取自该描边。
fn tick_marker_xml(
    stroke: &HashLineStroke,
    line: &HashLineSymbol,
    diagnostics: &mut Vec<String>,
) -> String {
    let cap = match stroke.cap {
        Some(LineCap::Butt) => "flat",
        Some(LineCap::Round) => "round",
        Some(LineCap::Square) => "square",
        None => "flat",
    };
    let join = match stroke.join {
        Some(LineJoin::Miter) => "miter",
        Some(LineJoin::Round) => "round",
        Some(LineJoin::Bevel) => "bevel",
        None => "bevel",
    };
    let mut properties: Vec<(&str, String)> = vec![
        ("angle", degrees(tick_angle(line.angle), diagnostics)),
        ("cap_style", cap.into()),
        ("horizontal_anchor_point", "1".into()),
        ("joinstyle", join.into()),
        ("name", "line".into()),
        ("offset", "0,0".into()),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("outline_style", "solid".into()),
        ("outline_width", points_to_mm(stroke.width, diagnostics)),
        ("outline_width_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("outline_width_unit", "MM".into()),
        ("scale_method", "diameter".into()),
        ("size", points_to_mm(line.length, diagnostics)),
        ("size_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("size_unit", "MM".into()),
        ("vertical_anchor_point", "1".into()),
    ];
    if let Some(color) = color_xml(&stroke.color, diagnostics) {
        // `line` 形状没有填充，`color` 不参与绘制；写成描边色，避免留下
        // QGIS 默认的红色填充值。
        properties.push(("color", color.clone()));
        properties.push(("outline_color", color));
    }
    layer_xml("SimpleMarker", &mut properties)
}

/// 刻线子符号：结构与 QGIS 保存的 `type="marker"` 子符号一致，各描边按
/// `HashSymbol` 的层序叠放。
fn tick_symbol_xml(line: &HashLineSymbol, diagnostics: &mut Vec<String>) -> String {
    let mut out = String::new();
    let _ = write!(
        out,
        "<symbol alpha=\"1\" clip_to_extent=\"1\" force_rhr=\"0\" frame_rate=\"10\" \
         is_animated=\"0\" name=\"@0@0\" type=\"marker\">"
    );
    out.push_str(&data_defined_xml());
    for stroke in &line.strokes {
        out.push_str(&tick_marker_xml(stroke, line, diagnostics));
    }
    out.push_str("</symbol>");
    out
}

/// 写出一个哈希线层（源 HashLineSymbol）：QGIS `MarkerLine`，属性集与
/// 标记线层相同，按间隔沿线放置刻线子符号。
pub(super) fn hash_line_layer_xml(line: &HashLineSymbol, diagnostics: &mut Vec<String>) -> String {
    if !(line.interval > 0.0) {
        diagnostics.push("hash-line-interval-invalid".into());
    }
    if !(line.length > 0.0) {
        diagnostics.push("hash-line-size-invalid".into());
    }
    let mut properties: Vec<(&str, String)> = vec![
        ("average_angle_length", "4".into()),
        ("average_angle_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("average_angle_unit", "MM".into()),
        ("blank_segments_unit", "MapUnit".into()),
        ("interval", points_to_mm(line.interval, diagnostics)),
        ("interval_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("interval_unit", "MM".into()),
        // ArcMap 的正 Offset 在线的左侧，QGIS 的正偏移在右侧。
        ("offset", points_to_mm(-line.offset, diagnostics)),
        // 首刻线位置：QGIS 的标记落在 offsetAlongLine + k × interval 处。
        (
            "offset_along_line",
            points_to_mm(line.offset_along_line, diagnostics),
        ),
        ("offset_along_line_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_along_line_unit", "MM".into()),
        ("offset_map_unit_scale", "3x:0,0,0,0,0,0".into()),
        ("offset_unit", "MM".into()),
        ("place_on_every_part", "true".into()),
        ("placements", "Interval".into()),
        ("ring_filter", "0".into()),
        ("rotate", "1".into()),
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
    let mut out =
        layer_open_xml_with_data_defined("MarkerLine", &mut properties, EMPTY_DATA_DEFINED);
    out.push_str(&tick_symbol_xml(line, diagnostics));
    out.push_str("</layer>");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Color, LineDecorationElement};

    fn stroke(
        color: Color,
        width: f64,
        cap: Option<LineCap>,
        join: Option<LineJoin>,
    ) -> HashLineStroke {
        HashLineStroke {
            color,
            width,
            cap,
            join,
        }
    }

    fn hash_line() -> HashLineSymbol {
        HashLineSymbol {
            strokes: vec![
                stroke(
                    Color::Rgb {
                        r: 1,
                        g: 2,
                        b: 3,
                        alpha: 255,
                    },
                    0.5,
                    Some(LineCap::Butt),
                    None,
                ),
                stroke(
                    Color::Rgb {
                        r: 9,
                        g: 8,
                        b: 7,
                        alpha: 128,
                    },
                    1.5,
                    Some(LineCap::Round),
                    Some(LineJoin::Miter),
                ),
            ],
            length: 2.0,
            angle: 45.0,
            interval: 2.0,
            offset: 3.0,
            offset_along_line: 1.0,
            flip: false,
            template_pattern: false,
            miter_limit: None,
            line_start_offset: None,
            line_decoration: Vec::<LineDecorationElement>::new(),
        }
    }

    fn option(xml: &str, layer_index: usize, key: &str) -> String {
        let doc = roxmltree::Document::parse(xml).unwrap();
        let layers: Vec<_> = doc
            .descendants()
            .filter(|node| node.has_tag_name("layer"))
            .collect();
        layers[layer_index]
            .children()
            .find(|node| node.has_tag_name("Option") && node.attribute("type") == Some("Map"))
            .unwrap()
            .children()
            .find(|node| node.attribute("name") == Some(key))
            .unwrap()
            .attribute("value")
            .unwrap()
            .to_string()
    }

    #[test]
    fn tick_angle_maps_arcmap_angle_to_qgis_marker_angle() {
        assert_eq!(tick_angle(90.0), 0.0);
        assert_eq!(tick_angle(45.0), 45.0);
        assert_eq!(tick_angle(0.0), 90.0);
        assert_eq!(tick_angle(135.0), 135.0);
        assert_eq!(tick_angle(180.0), 90.0);
        assert_eq!(tick_angle(-45.0), 135.0);
    }

    #[test]
    fn writes_marker_line_with_line_ticks() {
        let mut diagnostics = Vec::new();
        let xml = hash_line_layer_xml(&hash_line(), &mut diagnostics);
        assert!(diagnostics.is_empty(), "{diagnostics:?}");
        assert!(xml.starts_with("<layer class=\"MarkerLine\""));
        assert_eq!(option(&xml, 0, "rotate"), "1");
        assert_eq!(option(&xml, 0, "placements"), "Interval");
        assert_eq!(option(&xml, 0, "interval"), "0.705556");
        assert_eq!(option(&xml, 0, "offset"), "-1.058333");
        assert_eq!(option(&xml, 0, "offset_along_line"), "0.352778");
        assert_eq!(option(&xml, 0, "offset_unit"), "MM");
        let doc = roxmltree::Document::parse(&xml).unwrap();
        let sub = doc
            .descendants()
            .find(|node| node.has_tag_name("symbol"))
            .unwrap();
        assert_eq!(sub.attribute("type"), Some("marker"));
        assert_eq!(sub.attribute("name"), Some("@0@0"));
        let markers: Vec<_> = sub
            .children()
            .filter(|node| node.has_tag_name("layer"))
            .collect();
        assert_eq!(markers.len(), 2);
        assert!(
            markers
                .iter()
                .all(|marker| marker.attribute("class") == Some("SimpleMarker"))
        );
        // `option` 按全文 layer 序号取值：0 号是 MarkerLine 主层，两枚
        // 刻线子标记紧随其后（1、2 号）。
        for index in 1..=2 {
            assert_eq!(option(&xml, index, "name"), "line");
            assert_eq!(option(&xml, index, "angle"), "45");
            assert_eq!(option(&xml, index, "size"), "0.705556");
            assert_eq!(option(&xml, index, "size_unit"), "MM");
            assert_eq!(option(&xml, index, "outline_style"), "solid");
            assert_eq!(option(&xml, index, "outline_width_unit"), "MM");
            assert_eq!(
                option(&xml, index, "color"),
                option(&xml, index, "outline_color")
            );
        }
        assert_eq!(option(&xml, 1, "outline_color"), "1,2,3,255");
        assert_eq!(option(&xml, 1, "outline_width"), "0.176389");
        assert_eq!(option(&xml, 1, "cap_style"), "flat");
        assert_eq!(option(&xml, 1, "joinstyle"), "bevel");
        assert_eq!(option(&xml, 2, "outline_color"), "9,8,7,128");
        assert_eq!(option(&xml, 2, "outline_width"), "0.529167");
        assert_eq!(option(&xml, 2, "cap_style"), "round");
        assert_eq!(option(&xml, 2, "joinstyle"), "miter");
    }

    #[test]
    fn non_positive_interval_and_length_are_diagnosed() {
        let mut line = hash_line();
        line.interval = 0.0;
        line.length = -1.0;
        let mut diagnostics = Vec::new();
        hash_line_layer_xml(&line, &mut diagnostics);
        assert_eq!(
            diagnostics,
            ["hash-line-interval-invalid", "hash-line-size-invalid"]
        );
    }
}
