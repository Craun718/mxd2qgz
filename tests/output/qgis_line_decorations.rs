//! 制图线/标记线的 `SimpleLineDecorationElement` 映射。合成流经真实读取器
//! 投影为模型，再写出 QGIS `MarkerLine` 并用 QGIS 4.4 API 读回。
//!
//! 仓库样本与 10.1 介质模板没有线装饰实例；这里只验证读取器之后的选择、
//! QGIS 属性与渲染，不代替 ArcMap 目视验证。

use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    ARROW_MARKER_SYMBOL_CLASS_ID, CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, LINE_DECORATION_CLASS_ID,
    MARKER_LINE_SYMBOL_CLASS_ID, SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID,
    SIMPLE_MARKER_SYMBOL_CLASS_ID, TEMPLATE_CLASS_ID, read_symbol_slot_full_10_1,
};
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::project_symbol;
use roxmltree::Document;
use std::path::Path;

const DEPTH: usize = mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH;
const RED: u32 = 0x0000_00ff;
const BLUE: u32 = 0x00ff_0000;

fn push_null(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

fn push_entry(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

fn rgb_color_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    bytes
}

fn simple_marker_slot(key: u32, packed: u32, size: f64, angle: f64) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_MARKER_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, packed));
    bytes.extend(size.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(angle.to_le_bytes());
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    push_null(&mut bytes);
    bytes
}

fn arrow_marker_slot(key: u32, packed: u32, length: f64, width: f64) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &ARROW_MARKER_SYMBOL_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, packed));
    bytes.extend(length.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(0_i16.to_le_bytes());
    bytes
}

fn template_slot(key: u32, interval: f64, marks: &[[f64; 2]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &TEMPLATE_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(interval.to_le_bytes());
    bytes.extend((marks.len() as u32).to_le_bytes());
    for [mark, gap] in marks {
        bytes.extend(mark.to_le_bytes());
        bytes.extend(gap.to_le_bytes());
    }
    bytes
}

fn decoration_element_slot(
    key: u32,
    rotate: bool,
    flip_first: bool,
    flip_all: bool,
    ratio: bool,
    marker: Vec<u8>,
    positions: &[f64],
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(u8::from(rotate));
    bytes.push(u8::from(flip_first));
    bytes.push(u8::from(flip_all));
    bytes.extend((if ratio { -1_i16 } else { 0 }).to_le_bytes());
    bytes.extend(marker);
    bytes.extend((positions.len() as u32).to_le_bytes());
    for position in positions {
        bytes.extend(position.to_le_bytes());
    }
    bytes
}

fn line_decoration_slot(key: u32, elements: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &LINE_DECORATION_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend((elements.len() as u32).to_le_bytes());
    for element in elements {
        bytes.extend_from_slice(element);
    }
    bytes
}

fn cartographic_line_slot(
    key: u32,
    offset: f64,
    template: Option<Vec<u8>>,
    decoration: Option<Vec<u8>>,
    decoration_on_top: bool,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(1.0_f64.to_le_bytes());
    bytes.push(0);
    bytes.extend(offset.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, BLUE));
    match template {
        Some(template) => bytes.extend_from_slice(&template),
        None => push_null(&mut bytes),
    }
    match decoration {
        Some(decoration) => bytes.extend_from_slice(&decoration),
        None => push_null(&mut bytes),
    }
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(u8::from(decoration_on_top));
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(1.5_f64.to_le_bytes());
    bytes
}

fn marker_line_slot(key: u32, marker: Vec<u8>, template: Vec<u8>, decoration: Vec<u8>) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &MARKER_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(marker);
    bytes.extend(template);
    bytes.extend(decoration);
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(2.0_f64.to_le_bytes());
    bytes
}

fn project(bytes: &[u8]) -> (Symbol, Vec<String>) {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, DEPTH).unwrap();
    assert_eq!(reader.position(), bytes.len(), "合成流应完整消费");
    let mut notes = Vec::new();
    let symbol = project_symbol(&slot, &mut notes).expect("应投影出符号");
    (symbol, notes)
}

fn options() -> WriteOptions {
    WriteOptions::new(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/qgis")
            .to_str()
            .unwrap(),
    )
}

fn crs() -> CoordinateSystem {
    CoordinateSystem {
        definition: "EPSG:4326".into(),
        projected: None,
        unknown_fields: vec![],
    }
}

fn layer(name: &str, symbol: Symbol, notes: Vec<String>) -> Layer {
    Layer {
        name: name.into(),
        source_offset: None,
        visible: true,
        kind: LayerKind::Vector,
        source: Some(DataSource {
            provider: Some("Shapefile".into()),
            path: Some(format!("data/{name}.shp")),
            connection: None,
            workspace_factory: None,
            unknown_fields: vec![],
        }),
        raster_band_sources: vec![],
        drawing: Some(Drawing {
            renderer: Renderer::SingleSymbol { symbol },
            notes: notes
                .into_iter()
                .map(|reason| DrawingNote { offset: 0, reason })
                .collect(),
        }),
        raster_drawing: None,
        labeling: None,
        crs: Some(crs()),
        extent: Some(Extent {
            xmin: 0.0,
            ymin: 0.0,
            xmax: 10.0,
            ymax: 10.0,
        }),
        unknown_fields: vec![],
    }
}

fn map(layers: Vec<Layer>) -> Map {
    Map {
        name: Some("line-decorations".into()),
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: layers.into_iter().map(LayerNode::Layer).collect(),
            crs: Some(crs()),
            extent: Some(Extent {
                xmin: 0.0,
                ymin: 0.0,
                xmax: 10.0,
                ymax: 10.0,
            }),
            unknown_fields: vec![],
        }],
        layout: None,
        unknown_fields: vec![],
    }
}

fn output(layers: Vec<Layer>) -> (qgis::QgsOutput, Document<'static>) {
    let output = qgis::to_qgs(&map(layers), &options(), "/out").unwrap();
    let text = Box::leak(output.xml.clone().into_boxed_str());
    (output, Document::parse(text).unwrap())
}

fn properties<'a>(doc: &'a Document, class: &str, nth: usize) -> Vec<(&'a str, &'a str)> {
    let layer = doc
        .descendants()
        .filter(|n| n.has_tag_name("layer") && n.attribute("class") == Some(class))
        .nth(nth)
        .unwrap_or_else(|| panic!("没有第 {nth} 个 {class} 层"));
    let mut result: Vec<(&str, &str)> = layer
        .children()
        .find(|n| n.has_tag_name("Option") && n.attribute("type") == Some("Map"))
        .expect("层内没有 Option Map")
        .children()
        .filter(|n| n.has_tag_name("Option"))
        .map(|n| {
            (
                n.attribute("name").unwrap(),
                n.attribute("value").unwrap_or_default(),
            )
        })
        .collect();
    result.sort_by(|a, b| a.0.cmp(b.0));
    result
}

fn value<'a>(props: &[(&'a str, &'a str)], key: &str) -> &'a str {
    props
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, value)| *value)
        .unwrap_or_else(|| panic!("缺少属性 {key}"))
}

fn assert_mm(actual: &str, expected_pt: f64) {
    let actual: f64 = actual.parse().unwrap();
    let expected = expected_pt * 25.4 / 72.0;
    assert!((actual - expected).abs() < 1e-5, "{actual} != {expected}");
}

fn assert_code(output: &qgis::QgsOutput, code: &str) {
    assert!(
        output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == code),
        "缺少诊断 {code}：{:?}",
        output
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.code)
            .collect::<Vec<_>>()
    );
}

#[test]
fn ratio_positions_project_to_one_marker_line_with_combined_placements() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let element = decoration_element_slot(20, true, false, false, true, marker, &[0.0, 0.5, 1.0]);
    let decoration = line_decoration_slot(30, &[element]);
    let (symbol, notes) = project(&cartographic_line_slot(
        1,
        0.25,
        None,
        Some(decoration),
        true,
    ));
    let [
        SymbolLayer::CartographicLine(line),
        SymbolLayer::MarkerLine(markers),
    ] = symbol.layers.as_slice()
    else {
        panic!("应为制图线加一个标记线层：{symbol:?}");
    };
    assert_eq!(line.line_decoration.len(), 1);
    assert_eq!(
        markers.placements,
        [
            MarkerLinePlacement::FirstVertex,
            MarkerLinePlacement::CentralPoint,
            MarkerLinePlacement::LastVertex,
        ]
    );
    assert_eq!(markers.offset, 0.25);
    assert_eq!(markers.offset_along_line, MarkerLineOffset::Points(0.0));
    assert_eq!(markers.rotate_along_line, Some(true));
    assert_eq!(markers.interval, 0.0);
    assert!(notes.is_empty(), "{notes:?}");

    let (output, doc) = output(vec![layer("ratio", symbol, notes)]);
    let props = properties(&doc, "MarkerLine", 0);
    assert_eq!(
        value(&props, "placements"),
        "FirstVertex|CentralPoint|LastVertex"
    );
    assert_eq!(value(&props, "rotate"), "1");
    assert_mm(value(&props, "offset"), 0.25);
    assert_mm(value(&props, "offset_along_line"), 0.0);
    assert_eq!(
        output
            .diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.code.starts_with("line-decoration-"))
            .count(),
        0
    );
    assert!(
        !output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "style-diagnostic")
    );
}

#[test]
fn absolute_positions_use_first_vertex_and_individual_offsets() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let element = decoration_element_slot(20, false, true, false, false, marker, &[0.0, 36.0]);
    let decoration = line_decoration_slot(30, &[element]);
    let (symbol, notes) = project(&cartographic_line_slot(
        1,
        0.0,
        None,
        Some(decoration),
        true,
    ));
    let [
        SymbolLayer::CartographicLine(_),
        SymbolLayer::MarkerLine(zero),
        SymbolLayer::MarkerLine(distance),
    ] = symbol.layers.as_slice()
    else {
        panic!("应为制图线加两个绝对位置标记层：{symbol:?}");
    };
    assert_eq!(zero.placements, [MarkerLinePlacement::FirstVertex]);
    assert_eq!(zero.offset_along_line, MarkerLineOffset::Points(0.0));
    assert_eq!(distance.placements, [MarkerLinePlacement::FirstVertex]);
    assert_eq!(distance.offset_along_line, MarkerLineOffset::Points(36.0));
    assert_eq!(zero.rotate_along_line, Some(false));
    assert_eq!(distance.rotate_along_line, Some(false));
    let [SymbolLayer::Marker(zero_marker)] = zero.marker.layers.as_slice() else {
        panic!("零位置标记应为单点层");
    };
    let [SymbolLayer::Marker(distance_marker)] = distance.marker.layers.as_slice() else {
        panic!("距离位置标记应为单点层");
    };
    assert_eq!(zero_marker.angle, 193.0);
    assert_eq!(distance_marker.angle, 13.0);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("line-decoration-distance-unit-assumed:"))
    );

    let (output, doc) = output(vec![layer("absolute", symbol, notes)]);
    let first = properties(&doc, "MarkerLine", 0);
    let second = properties(&doc, "MarkerLine", 1);
    for props in [&first, &second] {
        assert_eq!(value(props, "placements"), "FirstVertex");
        assert_eq!(value(props, "rotate"), "0");
    }
    assert_mm(value(&first, "offset_along_line"), 0.0);
    assert_mm(value(&second, "offset_along_line"), 36.0);
    assert_code(&output, "line-decoration-distance-unit-assumed");
}

#[test]
fn flip_flags_match_the_native_zero_position_xor_rule() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let element = decoration_element_slot(20, true, true, true, true, marker, &[0.0, 0.5, 1.0]);
    let decoration = line_decoration_slot(30, &[element]);
    let (symbol, _) = project(&cartographic_line_slot(
        1,
        0.0,
        None,
        Some(decoration),
        true,
    ));
    let [
        SymbolLayer::CartographicLine(_),
        SymbolLayer::MarkerLine(zero),
        SymbolLayer::MarkerLine(other),
    ] = symbol.layers.as_slice()
    else {
        panic!("翻转状态不同应拆成两个标记层：{symbol:?}");
    };
    assert_eq!(zero.placements, [MarkerLinePlacement::FirstVertex]);
    assert_eq!(
        other.placements,
        [
            MarkerLinePlacement::CentralPoint,
            MarkerLinePlacement::LastVertex,
        ]
    );
    let [SymbolLayer::Marker(zero_marker)] = zero.marker.layers.as_slice() else {
        panic!("零位置标记应为单点层");
    };
    let [SymbolLayer::Marker(other_marker)] = other.marker.layers.as_slice() else {
        panic!("其他位置标记应为单点层");
    };
    assert_eq!(zero_marker.angle, 13.0);
    assert_eq!(other_marker.angle, 193.0);
}

#[test]
fn flip_first_only_matches_value_zero_not_the_first_array_entry() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let element = decoration_element_slot(20, true, true, false, true, marker, &[0.5, 1.0]);
    let decoration = line_decoration_slot(30, &[element]);
    let (symbol, _) = project(&cartographic_line_slot(
        1,
        0.0,
        None,
        Some(decoration),
        true,
    ));
    let [
        SymbolLayer::CartographicLine(_),
        SymbolLayer::MarkerLine(markers),
    ] = symbol.layers.as_slice()
    else {
        panic!("应为制图线加一个标记线层：{symbol:?}");
    };
    let [SymbolLayer::Marker(marker)] = markers.marker.layers.as_slice() else {
        panic!("标记应为单点层");
    };
    assert_eq!(marker.angle, 13.0);
}

#[test]
fn ratio_fraction_positions_use_data_defined_offsets() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let element = decoration_element_slot(20, true, false, false, true, marker, &[0.25, 0.5, 0.75]);
    let decoration = line_decoration_slot(30, &[element]);
    let (symbol, notes) = project(&cartographic_line_slot(
        1,
        0.0,
        None,
        Some(decoration),
        true,
    ));
    let [
        SymbolLayer::CartographicLine(_),
        SymbolLayer::MarkerLine(quarter),
        SymbolLayer::MarkerLine(center),
        SymbolLayer::MarkerLine(three_quarters),
    ] = symbol.layers.as_slice()
    else {
        panic!("应为制图线加三个比例标记层：{symbol:?}");
    };
    assert_eq!(quarter.placements, [MarkerLinePlacement::FirstVertex]);
    assert_eq!(quarter.offset_along_line, MarkerLineOffset::Fraction(0.25));
    assert_eq!(center.placements, [MarkerLinePlacement::CentralPoint]);
    assert_eq!(center.offset_along_line, MarkerLineOffset::Points(0.0));
    assert_eq!(
        three_quarters.offset_along_line,
        MarkerLineOffset::Fraction(0.75)
    );
    assert!(notes.is_empty(), "{notes:?}");

    let (output, doc) = output(vec![layer("fractions", symbol, notes)]);
    let props = properties(&doc, "MarkerLine", 0);
    assert_eq!(value(&props, "placements"), "FirstVertex");
    assert_eq!(value(&props, "offset_along_line_unit"), "MapUnit");
    let first_marker_line = doc
        .descendants()
        .filter(|node| node.has_tag_name("layer") && node.attribute("class") == Some("MarkerLine"))
        .next()
        .unwrap();
    let expression = first_marker_line
        .descendants()
        .find(|node| {
            node.attribute("name") == Some("expression") && node.tag_name().name() == "Option"
        })
        .and_then(|node| node.attribute("value"))
        .expect("缺少 offsetAlongLine 数据定义表达式");
    assert_eq!(expression, "length($geometry) * 0.25");
    assert!(
        !output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "line-decoration-position-unconverted")
    );
}

#[test]
fn out_of_range_ratio_positions_are_skipped() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let element = decoration_element_slot(20, true, false, false, true, marker, &[-0.1, 0.5, 1.1]);
    let decoration = line_decoration_slot(30, &[element]);
    let (symbol, notes) = project(&cartographic_line_slot(
        1,
        0.0,
        None,
        Some(decoration),
        true,
    ));
    assert!(matches!(
        symbol.layers.as_slice(),
        [SymbolLayer::CartographicLine(_), SymbolLayer::MarkerLine(markers)]
            if markers.placements == [MarkerLinePlacement::CentralPoint]
    ));
    assert_eq!(
        notes
            .iter()
            .filter(|note| note.starts_with("line-decoration-position-unconverted:"))
            .count(),
        2,
        "{notes:?}"
    );
    let (output, _) = output(vec![layer("partial", symbol, notes)]);
    assert_code(&output, "line-decoration-position-unconverted");
}

#[test]
fn invalid_absolute_positions_are_skipped() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let element = decoration_element_slot(
        20,
        true,
        false,
        false,
        false,
        marker,
        &[f64::NAN, -1.0, 36.0],
    );
    let decoration = line_decoration_slot(30, &[element]);
    let (symbol, notes) = project(&cartographic_line_slot(
        1,
        0.0,
        None,
        Some(decoration),
        true,
    ));
    let [
        SymbolLayer::CartographicLine(_),
        SymbolLayer::MarkerLine(markers),
    ] = symbol.layers.as_slice()
    else {
        panic!("应只保留一个有效绝对位置：{symbol:?}");
    };
    assert_eq!(markers.placements, [MarkerLinePlacement::FirstVertex]);
    assert_eq!(markers.offset_along_line, MarkerLineOffset::Points(36.0));
    assert_eq!(
        notes
            .iter()
            .filter(|note| note.starts_with("line-decoration-position-unconverted:"))
            .count(),
        2,
        "{notes:?}"
    );
}

#[test]
fn marker_line_own_decoration_is_appended_and_cartographic_bottom_order_is_kept() {
    let marker = simple_marker_slot(21, RED, 4.0, 13.0);
    let decoration = line_decoration_slot(
        30,
        &[decoration_element_slot(
            20,
            true,
            false,
            false,
            true,
            simple_marker_slot(25, RED, 3.0, 0.0),
            &[0.5],
        )],
    );
    let (symbol, _) = project(&marker_line_slot(
        1,
        marker,
        template_slot(40, 12.0, &[[1.0, 0.0]]),
        decoration,
    ));
    assert!(matches!(
        symbol.layers.as_slice(),
        [SymbolLayer::MarkerLine(main), SymbolLayer::MarkerLine(extra)]
            if main.placements == [MarkerLinePlacement::Interval]
                && extra.placements == [MarkerLinePlacement::CentralPoint]
    ));

    let decoration = line_decoration_slot(
        50,
        &[decoration_element_slot(
            60,
            true,
            false,
            false,
            true,
            simple_marker_slot(61, RED, 3.0, 0.0),
            &[1.0],
        )],
    );
    let (bottom, _) = project(&cartographic_line_slot(
        2,
        0.0,
        None,
        Some(decoration),
        false,
    ));
    assert!(matches!(
        bottom.layers.as_slice(),
        [SymbolLayer::MarkerLine(extra), SymbolLayer::CartographicLine(_)]
            if extra.placements == [MarkerLinePlacement::LastVertex]
    ));
}

/// QGIS API 读回：比例三点的合并放置、绝对距离的沿线偏移、翻转角度与像素。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_line_decorations -- --ignored --nocapture"]
fn qgis_api_reads_back_and_renders_line_decorations() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();

    let ratio_decoration = line_decoration_slot(
        30,
        &[decoration_element_slot(
            20,
            true,
            false,
            false,
            true,
            simple_marker_slot(21, RED, 4.0, 0.0),
            &[0.0, 0.25, 0.5, 1.0],
        )],
    );
    let (ratio, _) = project(&cartographic_line_slot(
        1,
        0.0,
        None,
        Some(ratio_decoration),
        true,
    ));

    let absolute_decoration = line_decoration_slot(
        40,
        &[decoration_element_slot(
            31,
            false,
            false,
            false,
            false,
            simple_marker_slot(32, RED, 4.0, 0.0),
            &[0.0, 36.0],
        )],
    );
    let (absolute, absolute_notes) = project(&cartographic_line_slot(
        2,
        0.0,
        None,
        Some(absolute_decoration),
        true,
    ));

    let arrow_decoration = line_decoration_slot(
        50,
        &[decoration_element_slot(
            41,
            false,
            true,
            false,
            true,
            arrow_marker_slot(42, RED, 36.0, 18.0),
            &[0.0],
        )],
    );
    let (flipped, _) = project(&cartographic_line_slot(
        3,
        0.0,
        None,
        Some(arrow_decoration),
        true,
    ));

    let output = qgis::to_qgs(
        &map(vec![
            layer("ratio", ratio, vec![]),
            layer("absolute", absolute, absolute_notes),
            layer("flipped", flipped, vec![]),
        ]),
        &options(),
        "/out",
    )
    .unwrap();
    std::fs::write(temp.path().join("project.qgs"), &output.xml).unwrap();
    std::fs::write(temp.path().join("verify.py"), VERIFY_SCRIPT).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(temp.path().join("verify.py"))
        .arg(temp.path())
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QGIS_CUSTOM_CONFIG_PATH", temp.path().join("qgis-config"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    println!("{}", String::from_utf8_lossy(&result.stdout));
}

const VERIFY_SCRIPT: &str = r##"import sys
from pathlib import Path

from qgis.core import (
    QgsApplication,
    QgsFeature,
    QgsGeometry,
    QgsMapRendererSequentialJob,
    QgsMapSettings,
    QgsProject,
    QgsSymbolLayer,
    QgsUnitTypes,
    QgsVectorLayer,
)
from qgis.PyQt.QtCore import QSize
from qgis.PyQt.QtGui import QColor

app = QgsApplication([], False)
app.initQgis()
root = Path(sys.argv[1])
project = QgsProject.instance()
assert project.read(str(root / "project.qgs")), project.error()
by_name = {layer.name(): layer for layer in project.mapLayers().values()}
assert set(by_name) == {"ratio", "absolute", "flipped"}, list(by_name)


def is_red(color):
    return color.alpha() > 0 and color.red() > 200 and color.green() < 80 and color.blue() < 80


def render(layer):
    memory = QgsVectorLayer("LineString?crs=EPSG:4326", "probe", "memory")
    feature = QgsFeature(memory.fields())
    feature.setGeometry(QgsGeometry.fromWkt("LineString(0 0, 10 0)"))
    memory.dataProvider().addFeature(feature)
    memory.setRenderer(layer.renderer().clone())
    settings = QgsMapSettings()
    settings.setLayers([memory])
    extent = memory.extent()
    extent.grow(1.0)
    settings.setExtent(extent)
    settings.setOutputSize(QSize(480, 480))
    settings.setOutputDpi(96)
    settings.setBackgroundColor(QColor("white"))
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    return job.renderedImage()


def red_runs(image):
    xs = []
    for x in range(480):
        if any(is_red(image.pixelColor(x, y)) for y in range(230, 250)):
            xs.append(x)
    runs = []
    for x in xs:
        if not runs or x > runs[-1][-1] + 1:
            runs.append([x])
        else:
            runs[-1].append(x)
    return [sum(run) / len(run) for run in runs]


ratio_layers = by_name["ratio"].renderer().symbol().symbolLayers()
assert [layer.layerType() for layer in ratio_layers] == ["SimpleLine", "MarkerLine", "MarkerLine"]
ratio = ratio_layers[1]
assert int(ratio.placements()) == 8 | 16 | 4, int(ratio.placements())
assert ratio.rotateSymbols() is True
fraction = ratio_layers[2]
assert int(fraction.placements()) == 8, int(fraction.placements())
assert fraction.offsetAlongLineUnit() == QgsUnitTypes.RenderMapUnits
offset_property = fraction.dataDefinedProperties().property(
    QgsSymbolLayer.PropertyOffsetAlongLine
)
assert fraction.dataDefinedProperties().isActive(
    QgsSymbolLayer.PropertyOffsetAlongLine
)
assert offset_property.asExpression() == "length($geometry) * 0.25", offset_property.asExpression()
centers = red_runs(render(by_name["ratio"]))
assert len(centers) == 4, centers
assert all(
    abs(actual - expected) <= 4
    for actual, expected in zip(centers, [40, 140, 240, 440])
), centers
print("ratio:", int(ratio.placements()), centers)

absolute_layers = by_name["absolute"].renderer().symbol().symbolLayers()
absolute = [layer for layer in absolute_layers if layer.layerType() == "MarkerLine"]
assert len(absolute) == 2
assert all(int(layer.placements()) == 8 for layer in absolute)
assert all(layer.rotateSymbols() is False for layer in absolute)
assert abs(absolute[0].offsetAlongLine()) < 1e-6, absolute[0].offsetAlongLine()
assert abs(absolute[1].offsetAlongLine() - 12.7) < 1e-6, absolute[1].offsetAlongLine()
assert absolute[0].offsetAlongLineUnit() == QgsUnitTypes.RenderMillimeters
centers = red_runs(render(by_name["absolute"]))
assert len(centers) == 2, centers
assert abs(centers[0] - 40) <= 4 and abs(centers[1] - 88) <= 4, centers
print("absolute:", [layer.offsetAlongLine() for layer in absolute], centers)

flipped_layers = by_name["flipped"].renderer().symbol().symbolLayers()
assert [layer.layerType() for layer in flipped_layers] == ["SimpleLine", "MarkerLine"]
flipped = flipped_layers[1]
assert int(flipped.placements()) == 8
assert flipped.rotateSymbols() is False
sub = flipped.subSymbol()
assert sub is not None and sub.symbolLayer(0).layerType() == "SimpleMarker"
assert sub.symbolLayer(0).shape().name == "Arrow"
assert abs(sub.symbolLayer(0).angle() - 270.0) < 1e-6, sub.symbolLayer(0).angle()
centers = red_runs(render(by_name["flipped"]))
assert len(centers) == 1, centers
print("flipped:", sub.symbolLayer(0).angle(), centers)
"##;
