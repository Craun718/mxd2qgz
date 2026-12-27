//! 渐变、线与点状填充符号：合成流经真实解析器读出、投影为
//! `GradientFill`/`LinePatternFill`/`PointPatternFill`、经 `to_qgs` 写出
//! QGIS 同名符号层，以及 QGIS 4.4 API 读回与渲染。
//!
//! 仓库参考样本 `samples/测试底图.mxd` 与 10.1 介质模板都没有这三类符号的
//! 实例；本文件只有合成流与 API 读回，不代表 MXD 格式或 ArcMap 显示已验证。

use mxd2qgz::model::*;
use mxd2qgz::objects::color_ramp::{
    ALGORITHMIC_COLOR_RAMP_CLASS_ID, MULTI_PART_COLOR_RAMP_CLASS_ID, PRESET_COLOR_RAMP_CLASS_ID,
    RANDOM_COLOR_RAMP_CLASS_ID,
};
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    GRADIENT_FILL_SYMBOL_CLASS_ID, LINE_FILL_SYMBOL_CLASS_ID, MARKER_FILL_SYMBOL_CLASS_ID,
    SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID, SymbolSlotFull10_1,
    read_symbol_slot_full_10_1,
};
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::project_symbol;
use roxmltree::Document;
use std::path::{Path, PathBuf};

const DEPTH: usize = mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH;

const BLUE: u32 = 0x00ff_0000;
const GREEN: u32 = 0x0000_ff00;
const RED: u32 = 0x0000_00ff;
const YELLOW: u32 = 0x0000_ffff;
const BLACK: u32 = 0x0000_0000;

fn push_null(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

fn push_entry(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

/// AfCore BSTR（`ReadString`）：UTF-16 码元数 + 正文 + 终止零。
fn push_bstr(bytes: &mut Vec<u8>, text: &str) {
    let units: Vec<u16> = text.encode_utf16().collect();
    bytes.extend((units.len() as u32).to_le_bytes());
    for unit in units {
        bytes.extend(unit.to_le_bytes());
    }
    bytes.extend_from_slice(&[0, 0]);
}

/// RgbColor 槽（版本 1/1，flag≠0 的 packed 分支）。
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

/// SimpleLineSymbol 槽（版本 1）：颜色、宽、样式。
fn simple_line_slot(key: u32, packed: u32, width: f64) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, packed));
    bytes.extend(width.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// SimpleMarkerSymbol 槽（版本 1）：主色、Size、Style、Angle、X、Y。
fn simple_marker_slot(key: u32, packed: u32, size: f64, style: i32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_MARKER_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, packed));
    bytes.extend(size.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(0.0_f64.to_le_bytes());
    }
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    push_null(&mut bytes);
    bytes
}

/// AlgorithmicColorRamp 槽（版本 1）：名称、int32、起止颜色。
fn algorithmic_ramp_slot(key: u32, first: u32, second: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &ALGORITHMIC_COLOR_RAMP_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    push_bstr(&mut bytes, "algorithmic");
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, first));
    bytes.extend(rgb_color_slot(key + 2, second));
    bytes
}

/// PresetColorRamp 槽（版本 1）：名称、int32、N 个颜色。
fn preset_ramp_slot(key: u32, colors: &[u32]) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &PRESET_COLOR_RAMP_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    push_bstr(&mut bytes, "preset");
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((colors.len() as u32).to_le_bytes());
    for (index, color) in colors.iter().enumerate() {
        bytes.extend(rgb_color_slot(key + 1 + index as u32, *color));
    }
    bytes
}

/// MultiPartColorRamp 槽：版本 1 无权重数组，版本 2 带权重。
fn multi_part_ramp_slot(key: u32, ramps: &[Vec<u8>], weights: Option<&[f64]>) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &MULTI_PART_COLOR_RAMP_CLASS_ID, key);
    let version: u16 = if weights.is_some() { 2 } else { 1 };
    bytes.extend(version.to_le_bytes());
    push_bstr(&mut bytes, "multipart");
    bytes.extend((ramps.len() as u32).to_le_bytes());
    for ramp in ramps {
        bytes.extend_from_slice(ramp);
    }
    if let Some(weights) = weights {
        for weight in weights {
            bytes.extend(weight.to_le_bytes());
        }
    }
    bytes
}

/// RandomColorRamp 槽（版本 1）。
fn random_ramp_slot(key: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &RANDOM_COLOR_RAMP_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    push_bstr(&mut bytes, "random");
    bytes.extend(16_i32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(7_i32.to_le_bytes());
    for _ in 0..6 {
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes
}

/// GradientFillSymbol 槽（版本 1）：色带、填充色、轮廓、百分比、间隔数、
/// 角度、样式、ROP2、MapLevel。`ramp`/`outline` 为 `None` 时写空槽。
fn gradient_slot(
    key: u32,
    ramp: Option<Vec<u8>>,
    outline: Option<Vec<u8>>,
    percentage: f64,
    interval: i32,
    angle: f64,
    style: i32,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &GRADIENT_FILL_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    match ramp {
        Some(ramp) => bytes.extend_from_slice(&ramp),
        None => push_null(&mut bytes),
    }
    bytes.extend(rgb_color_slot(key + 1, BLACK));
    match outline {
        Some(outline) => bytes.extend_from_slice(&outline),
        None => push_null(&mut bytes),
    }
    bytes.extend(percentage.to_le_bytes());
    bytes.extend(interval.to_le_bytes());
    bytes.extend(angle.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// LineFillSymbol 槽（版本 1）：颜色、填充线、轮廓、Angle、Offset、
/// Separation、ROP2、MapLevel。
fn line_fill_slot(
    key: u32,
    line: Option<Vec<u8>>,
    outline: Option<Vec<u8>>,
    angle: f64,
    offset: f64,
    separation: f64,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &LINE_FILL_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, BLACK));
    match line {
        Some(line) => bytes.extend_from_slice(&line),
        None => push_null(&mut bytes),
    }
    match outline {
        Some(outline) => bytes.extend_from_slice(&outline),
        None => push_null(&mut bytes),
    }
    for value in [angle, offset, separation] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// MarkerFillSymbol 槽（版本 1）：样式、四个 double、颜色、填充点、轮廓、
/// ROP2、MapLevel、GridAngle。
fn marker_fill_slot(
    key: u32,
    marker: Option<Vec<u8>>,
    outline: Option<Vec<u8>>,
    style: i32,
    x_offset: f64,
    y_offset: f64,
    x_separation: f64,
    y_separation: f64,
    grid_angle: f64,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &MARKER_FILL_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    for value in [x_offset, y_offset, x_separation, y_separation] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(rgb_color_slot(key + 1, BLACK));
    match marker {
        Some(marker) => bytes.extend_from_slice(&marker),
        None => push_null(&mut bytes),
    }
    match outline {
        Some(outline) => bytes.extend_from_slice(&outline),
        None => push_null(&mut bytes),
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(grid_angle.to_le_bytes());
    bytes
}

fn parse_slot(bytes: &[u8]) -> SymbolSlotFull10_1 {
    parse_slot_inner(bytes, false)
}

/// `allow_tail` 为真时允许读取器在停止点后留有未消费字节（未知色带类会
/// 回退到槽位起点）。
fn parse_slot_inner(bytes: &[u8], allow_tail: bool) -> SymbolSlotFull10_1 {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, DEPTH).unwrap();
    if !allow_tail {
        assert_eq!(reader.position(), bytes.len(), "合成流应被完整消费");
    }
    slot
}

fn project(bytes: &[u8]) -> (Symbol, Vec<String>) {
    let mut notes = Vec::new();
    let symbol = project_symbol(&parse_slot(bytes), &mut notes).expect("应投影出符号");
    (symbol, notes)
}

fn project_allow_tail(bytes: &[u8]) -> (Symbol, Vec<String>) {
    let mut notes = Vec::new();
    let symbol = project_symbol(&parse_slot_inner(bytes, true), &mut notes).expect("应投影出符号");
    (symbol, notes)
}

fn color(packed: u32) -> Color {
    Color::Rgb {
        r: packed as u8,
        g: (packed >> 8) as u8,
        b: (packed >> 16) as u8,
        alpha: 255,
    }
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis")
}

fn options() -> WriteOptions {
    WriteOptions::new(fixtures().to_str().unwrap())
}

fn crs() -> CoordinateSystem {
    CoordinateSystem {
        definition: "EPSG:4326".into(),
        projected: None,
        unknown_fields: vec![],
    }
}

fn extent() -> Extent {
    Extent {
        xmin: 0.,
        ymin: 0.,
        xmax: 10.,
        ymax: 10.,
    }
}

fn layer(name: &str, symbol: Symbol, notes: Vec<String>) -> Layer {
    Layer {
        name: name.to_owned(),
        source_offset: None,
        visible: true,
        kind: LayerKind::Vector,
        source: Some(DataSource {
            provider: Some("Shapefile".to_owned()),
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
        extent: Some(extent()),
        unknown_fields: vec![],
    }
}

fn map(layers: Vec<Layer>) -> Map {
    Map {
        name: Some("patterns".to_owned()),
        frames: vec![DataFrame {
            name: "主框".to_owned(),
            secondary_name: None,
            children: layers.into_iter().map(LayerNode::Layer).collect(),
            crs: Some(crs()),
            extent: Some(extent()),
            unknown_fields: vec![],
        }],
        layout: None,
        unknown_fields: vec![],
    }
}

/// 写出工程并把 XML 解析为文档；文本泄漏以获得 `'static` 生命周期。
fn output(layers: Vec<Layer>) -> (qgis::QgsOutput, Document<'static>) {
    let output = qgis::to_qgs(&map(layers), &options(), "/out").unwrap();
    let text = Box::leak(output.xml.clone().into_boxed_str());
    (output, Document::parse(text).unwrap())
}

/// 某类符号层的属性表；`nth` 取同名类的第几个（轮廓线层在填充层之后）。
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
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("缺少属性 {key}"))
}

fn assert_mm(actual: &str, expected_pt: f64) {
    let actual: f64 = actual.parse().unwrap();
    let expected = expected_pt * 25.4 / 72.0;
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} 与 {expected_pt} 磅相差超过 1e-5 mm"
    );
}

fn diagnostic_codes(output: &qgis::QgsOutput) -> Vec<&'static str> {
    output.diagnostics.iter().map(|d| d.code).collect()
}

/// 图案层内嵌的子符号：`(类型, 各层的类名)`。
fn sub_symbol<'a>(doc: &'a Document, class: &str) -> (&'a str, Vec<&'a str>) {
    let layer = doc
        .descendants()
        .find(|n| n.has_tag_name("layer") && n.attribute("class") == Some(class))
        .unwrap_or_else(|| panic!("没有 {class} 层"));
    let symbol = layer
        .children()
        .find(|n| n.has_tag_name("symbol"))
        .unwrap_or_else(|| panic!("{class} 层没有内嵌子符号"));
    let kinds = symbol
        .children()
        .filter(|n| n.has_tag_name("layer"))
        .filter_map(|n| n.attribute("class"))
        .collect();
    (symbol.attribute("type").unwrap(), kinds)
}

#[test]
fn algorithmic_ramp_projects_two_stops_as_linear_gradient() {
    let (symbol, notes) = project(&gradient_slot(
        100,
        Some(algorithmic_ramp_slot(200, BLUE, RED)),
        Some(simple_line_slot(300, BLACK, 1.0)),
        1.0,
        0,
        45.0,
        0,
    ));
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(symbol.layers.len(), 2, "{symbol:?}");
    let Some(SymbolLayer::GradientFill(fill)) = symbol.layers.first() else {
        panic!("首层应为渐变填充：{symbol:?}");
    };
    assert_eq!(fill.stops.len(), 2);
    assert_eq!(fill.stops[0], (0.0, color(BLUE)));
    assert_eq!(fill.stops[1], (1.0, color(RED)));
    assert_eq!(fill.angle, 45.0);
    assert_eq!(fill.style, Some(0));
    assert_eq!(fill.percentage, 1.0);
    assert!(matches!(symbol.layers[1], SymbolLayer::Line(_)));
}

#[test]
fn preset_ramp_spreads_colors_evenly() {
    let (symbol, _) = project(&gradient_slot(
        100,
        Some(preset_ramp_slot(200, &[BLUE, GREEN, RED, YELLOW])),
        None,
        1.0,
        5,
        0.0,
        2,
    ));
    let Some(SymbolLayer::GradientFill(fill)) = symbol.layers.first() else {
        panic!("首层应为渐变填充：{symbol:?}");
    };
    let positions: Vec<f64> = fill.stops.iter().map(|(position, _)| *position).collect();
    assert_eq!(positions, vec![0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0]);
    assert_eq!(fill.stops[1].1, color(GREEN));
    assert_eq!(fill.stops[2].1, color(RED));
    assert_eq!(fill.style, Some(2));
    assert_eq!(fill.interval_count, Some(5));
    assert_eq!(symbol.layers.len(), 1, "空轮廓槽不产生线层");
}

#[test]
fn single_color_preset_ramp_repeats_the_color_at_both_ends() {
    let (symbol, notes) = project(&gradient_slot(
        100,
        Some(preset_ramp_slot(200, &[GREEN])),
        None,
        1.0,
        0,
        0.0,
        0,
    ));
    assert!(notes.is_empty(), "{notes:?}");
    let Some(SymbolLayer::GradientFill(fill)) = symbol.layers.first() else {
        panic!("首层应为渐变填充：{symbol:?}");
    };
    assert_eq!(fill.stops, vec![(0.0, color(GREEN)), (1.0, color(GREEN))]);
}

#[test]
fn multipart_ramp_stitches_sub_ramps_by_weight() {
    let (symbol, notes) = project(&gradient_slot(
        100,
        Some(multi_part_ramp_slot(
            200,
            &[
                algorithmic_ramp_slot(210, BLUE, GREEN),
                algorithmic_ramp_slot(220, RED, YELLOW),
            ],
            Some(&[1.0, 3.0]),
        )),
        None,
        1.0,
        0,
        0.0,
        0,
    ));
    assert!(notes.is_empty(), "{notes:?}");
    let Some(SymbolLayer::GradientFill(fill)) = symbol.layers.first() else {
        panic!("首层应为渐变填充：{symbol:?}");
    };
    // 第一段占 1/4、第二段占 3/4；两段在 0.25 处各有一个停靠点。
    let positions: Vec<f64> = fill.stops.iter().map(|(position, _)| *position).collect();
    assert_eq!(positions, vec![0.0, 0.25, 0.25, 1.0]);
    assert_eq!(fill.stops[1].1, color(GREEN));
    assert_eq!(fill.stops[2].1, color(RED));
    assert_eq!(fill.stops[3].1, color(YELLOW));
}

#[test]
fn multipart_without_weights_uses_equal_segments() {
    let (symbol, notes) = project(&gradient_slot(
        100,
        Some(multi_part_ramp_slot(
            200,
            &[
                algorithmic_ramp_slot(210, BLUE, GREEN),
                algorithmic_ramp_slot(220, RED, YELLOW),
            ],
            None,
        )),
        None,
        1.0,
        0,
        0.0,
        0,
    ));
    assert!(notes.is_empty(), "{notes:?}");
    let Some(SymbolLayer::GradientFill(fill)) = symbol.layers.first() else {
        panic!("首层应为渐变填充：{symbol:?}");
    };
    let positions: Vec<f64> = fill.stops.iter().map(|(position, _)| *position).collect();
    assert_eq!(positions, vec![0.0, 0.5, 0.5, 1.0]);
}

#[test]
fn random_ramp_and_unknown_ramp_stay_unsupported() {
    let (symbol, notes) = project(&gradient_slot(
        100,
        Some(random_ramp_slot(200)),
        None,
        1.0,
        0,
        0.0,
        0,
    ));
    assert!(
        matches!(symbol.layers.first(), Some(SymbolLayer::Unsupported { class_id }) if *class_id == GRADIENT_FILL_SYMBOL_CLASS_ID),
        "{symbol:?}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("gradient-ramp-unconverted")),
        "{notes:?}"
    );

    // 未闭合的色带实现类：读取器停止，体不可投影。
    let mut unknown = Vec::new();
    push_entry(&mut unknown, &[0xc1; 16], 250);
    unknown.extend([0_u8; 8]);
    let (symbol, notes) =
        project_allow_tail(&gradient_slot(100, Some(unknown), None, 1.0, 0, 0.0, 0));
    assert!(matches!(
        symbol.layers.first(),
        Some(SymbolLayer::Unsupported { .. })
    ));
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("gradient-fill-unconverted")),
        "{notes:?}"
    );
}

#[test]
fn line_fill_projects_line_sub_symbol_and_outline() {
    let (symbol, notes) = project(&line_fill_slot(
        100,
        Some(simple_line_slot(200, GREEN, 0.8)),
        Some(simple_line_slot(300, BLACK, 1.2)),
        45.0,
        2.0,
        4.0,
    ));
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(symbol.layers.len(), 2, "{symbol:?}");
    let Some(SymbolLayer::LinePatternFill(fill)) = symbol.layers.first() else {
        panic!("首层应为线填充：{symbol:?}");
    };
    assert_eq!(fill.angle, 45.0);
    assert_eq!(fill.offset, 2.0);
    assert_eq!(fill.separation, 4.0);
    assert!(matches!(
        fill.line.layers.first(),
        Some(SymbolLayer::Line(_))
    ));
    assert!(matches!(symbol.layers[1], SymbolLayer::Line(_)));
}

#[test]
fn line_fill_without_line_symbol_is_unsupported() {
    let (symbol, notes) = project(&line_fill_slot(100, None, None, 0.0, 0.0, 4.0));
    assert!(matches!(
        symbol.layers.first(),
        Some(SymbolLayer::Unsupported { .. })
    ));
    assert!(
        notes.iter().any(|note| note.contains("填充线符号槽为空")),
        "{notes:?}"
    );
}

#[test]
fn marker_fill_projects_marker_sub_symbol_grid_and_outline() {
    let (symbol, notes) = project(&marker_fill_slot(
        100,
        Some(simple_marker_slot(200, RED, 6.0, 0)),
        Some(simple_line_slot(300, BLACK, 1.0)),
        0,
        1.0,
        2.0,
        8.0,
        6.0,
        15.0,
    ));
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(symbol.layers.len(), 2, "{symbol:?}");
    let Some(SymbolLayer::PointPatternFill(fill)) = symbol.layers.first() else {
        panic!("首层应为点状填充：{symbol:?}");
    };
    assert_eq!(fill.x_offset, 1.0);
    assert_eq!(fill.y_offset, 2.0);
    assert_eq!(fill.x_separation, 8.0);
    assert_eq!(fill.y_separation, 6.0);
    assert_eq!(fill.style, 0);
    assert_eq!(fill.grid_angle, Some(15.0));
    assert!(matches!(
        fill.marker.layers.first(),
        Some(SymbolLayer::Marker(_))
    ));
    assert!(matches!(symbol.layers[1], SymbolLayer::Line(_)));
}

#[test]
fn gradient_fill_writes_ramp_type_and_angle() {
    let (symbol, _) = project(&gradient_slot(
        100,
        Some(preset_ramp_slot(200, &[BLUE, GREEN, RED])),
        None,
        1.0,
        5,
        30.0,
        2,
    ));
    let (output, doc) = output(vec![layer("gradient", symbol, vec![])]);
    let props = properties(&doc, "GradientFill", 0);
    assert_eq!(value(&props, "color_type"), "1");
    assert_eq!(value(&props, "type"), "1", "Circular 按径向渐变写出");
    assert_eq!(value(&props, "angle"), "30");
    assert_eq!(value(&props, "color1"), "0,0,255,255");
    assert_eq!(value(&props, "color2"), "255,0,0,255");
    assert_eq!(value(&props, "stops"), "0.5;0,255,0,255;rgb;ccw");
    assert_eq!(value(&props, "reference_point1"), "0.5,0.5");
    assert_eq!(value(&props, "reference_point2"), "1,0.5");
    assert!(!diagnostic_codes(&output).contains(&"gradient-type-partial"));
}

#[test]
fn linear_gradient_writes_two_color_form_and_partial_types() {
    let (linear, _) = project(&gradient_slot(
        100,
        Some(algorithmic_ramp_slot(200, BLUE, RED)),
        None,
        1.0,
        0,
        90.0,
        0,
    ));
    let (rectangular, _) = project(&gradient_slot(
        110,
        Some(algorithmic_ramp_slot(210, BLUE, RED)),
        None,
        0.5,
        0,
        0.0,
        1,
    ));
    let (unknown, _) = project(&gradient_slot(
        120,
        Some(algorithmic_ramp_slot(220, BLUE, RED)),
        None,
        1.0,
        0,
        0.0,
        9,
    ));
    let (output, doc) = output(vec![
        layer("linear", linear, vec![]),
        layer("rectangular", rectangular, vec![]),
        layer("unknown", unknown, vec![]),
    ]);
    let props = properties(&doc, "GradientFill", 0);
    assert_eq!(value(&props, "type"), "0");
    assert_eq!(value(&props, "color_type"), "1");
    assert_eq!(value(&props, "reference_point1"), "0,0.5");
    assert_eq!(value(&props, "reference_point2"), "1,0.5");
    assert!(!props.iter().any(|(key, _)| *key == "stops"), "{props:?}");

    assert_eq!(value(&properties(&doc, "GradientFill", 1), "type"), "1");
    assert_eq!(value(&properties(&doc, "GradientFill", 2), "type"), "0");
    let codes = diagnostic_codes(&output);
    assert!(codes.contains(&"gradient-type-partial"), "{codes:?}");
    assert!(
        codes.contains(&"gradient-percentage-unconverted"),
        "{codes:?}"
    );
    assert!(codes.contains(&"unknown-style"), "{codes:?}");
}

#[test]
fn line_pattern_writes_distance_offset_and_embedded_line() {
    let (symbol, _) = project(&line_fill_slot(
        100,
        Some(simple_line_slot(200, GREEN, 0.8)),
        Some(simple_line_slot(300, BLACK, 1.2)),
        90.0,
        2.0,
        4.0,
    ));
    let (output, doc) = output(vec![layer("lines", symbol, vec![])]);
    let codes = diagnostic_codes(&output);
    assert!(
        codes
            .iter()
            .all(|code| matches!(*code, "missing-source" | "source-order")),
        "{codes:?}"
    );
    let props = properties(&doc, "LinePatternFill", 0);
    assert_eq!(value(&props, "angle"), "90");
    assert_mm(value(&props, "distance"), 4.0);
    assert_mm(value(&props, "offset"), 2.0);
    assert_eq!(value(&props, "distance_unit"), "MM");
    let (kind, layers) = sub_symbol(&doc, "LinePatternFill");
    assert_eq!(kind, "line");
    assert_eq!(layers, vec!["SimpleLine"]);
    // 子符号的线宽与颜色来自源线符号，层属性 `line_width` 恒为 0。
    let sub = properties(&doc, "SimpleLine", 0);
    assert_mm(value(&sub, "line_width"), 0.8);
    assert_eq!(value(&sub, "line_color"), "0,255,0,255");
    // 轮廓线层紧随填充层。
    let outline = properties(&doc, "SimpleLine", 1);
    assert_mm(value(&outline, "line_width"), 1.2);
}

#[test]
fn point_pattern_writes_grid_offsets_and_embedded_marker() {
    let (symbol, _) = project(&marker_fill_slot(
        100,
        Some(simple_marker_slot(200, RED, 6.0, 0)),
        None,
        1,
        1.0,
        2.0,
        8.0,
        6.0,
        15.0,
    ));
    let (output, doc) = output(vec![layer("points", symbol, vec![])]);
    let props = properties(&doc, "PointPatternFill", 0);
    assert_eq!(value(&props, "angle"), "15");
    assert_mm(value(&props, "distance_x"), 8.0);
    assert_mm(value(&props, "distance_y"), 6.0);
    assert_mm(value(&props, "offset_x"), 1.0);
    assert_mm(value(&props, "offset_y"), 2.0);
    assert_eq!(value(&props, "distance_x_unit"), "MM");
    let (kind, layers) = sub_symbol(&doc, "PointPatternFill");
    assert_eq!(kind, "marker");
    assert_eq!(layers, vec!["SimpleMarker"]);
    let sub = properties(&doc, "SimpleMarker", 0);
    assert_mm(value(&sub, "size"), 6.0);
    assert_eq!(value(&sub, "color"), "255,0,0,255");
    assert!(diagnostic_codes(&output).contains(&"point-pattern-random-unconverted"));
}

#[test]
fn multipart_ramp_handles_invalid_weights_and_empty_ramps() {
    let sub = || {
        [
            algorithmic_ramp_slot(210, BLUE, GREEN),
            algorithmic_ramp_slot(220, RED, YELLOW),
        ]
    };
    // 非正或非有限权重逐项回退 1.0 并记录假设诊断。
    for bad in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        let ramp = multi_part_ramp_slot(200, &sub(), Some(&[bad, 1.0]));
        let (symbol, notes) = project(&gradient_slot(100, Some(ramp), None, 1.0, 0, 0.0, 0));
        let Some(SymbolLayer::GradientFill(fill)) = symbol.layers.first() else {
            panic!("权重 {bad} 应回退 1.0 后投影：{symbol:?}");
        };
        let pos: Vec<f64> = fill.stops.iter().map(|(p, _)| *p).collect();
        assert_eq!(pos, vec![0.0, 0.5, 0.5, 1.0], "weight={bad}");
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with("gradient-ramp-weight-assumed"))
        );
    }

    // 权重总和溢出为 Inf 时整层降级为 Unsupported。
    let ramp = multi_part_ramp_slot(200, &sub(), Some(&[f64::MAX, f64::MAX]));
    let (symbol, notes) = project(&gradient_slot(100, Some(ramp), None, 1.0, 0, 0.0, 0));
    assert!(matches!(
        symbol.layers.first(),
        Some(SymbolLayer::Unsupported { class_id }) if *class_id == GRADIENT_FILL_SYMBOL_CLASS_ID
    ));
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("gradient-ramp-unconverted"))
    );

    // 空子渐变列表整层降级并说明原因。
    let ramp = multi_part_ramp_slot(200, &[], Some(&[]));
    let (symbol, notes) = project(&gradient_slot(100, Some(ramp), None, 1.0, 0, 0.0, 0));
    assert!(matches!(
        symbol.layers.first(),
        Some(SymbolLayer::Unsupported { class_id }) if *class_id == GRADIENT_FILL_SYMBOL_CLASS_ID
    ));
    assert!(
        notes
            .iter()
            .any(|n| n.contains("gradient-ramp-unconverted") && n.contains("没有子渐变"))
    );
}

#[test]
fn gradient_fill_rejects_non_finite_scalars_and_empty_preset() {
    for (percentage, angle) in [(1.0, f64::NAN), (f64::INFINITY, 0.0)] {
        let ramp = algorithmic_ramp_slot(200, BLUE, RED);
        let (symbol, notes) = project(&gradient_slot(
            100,
            Some(ramp),
            None,
            percentage,
            0,
            angle,
            0,
        ));
        assert!(matches!(
            symbol.layers.first(),
            Some(SymbolLayer::Unsupported { class_id }) if *class_id == GRADIENT_FILL_SYMBOL_CLASS_ID
        ));
        assert!(
            notes
                .iter()
                .any(|n| n.starts_with("gradient-fill-unconverted"))
        );
    }

    let (symbol, notes) = project(&gradient_slot(
        100,
        Some(preset_ramp_slot(200, &[])),
        None,
        1.0,
        0,
        0.0,
        0,
    ));
    assert!(matches!(
        symbol.layers.first(),
        Some(SymbolLayer::Unsupported { .. })
    ));
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("gradient-ramp-unconverted"))
    );
}

#[test]
fn line_and_point_pattern_boundaries_and_dimension_checks() {
    let line = simple_line_slot(200, GREEN, 0.8);
    let marker = simple_marker_slot(200, RED, 4.0, 0);
    let (sym, notes) = project(&line_fill_slot(
        100,
        Some(line.clone()),
        None,
        0.0,
        0.0,
        f64::NAN,
    ));
    assert!(
        matches!(sym.layers.first(), Some(SymbolLayer::Unsupported { class_id }) if *class_id == LINE_FILL_SYMBOL_CLASS_ID)
    );
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("line-pattern-unconverted"))
    );

    let (sym, notes) = project(&line_fill_slot(
        100,
        Some(marker.clone()),
        None,
        0.0,
        0.0,
        4.0,
    ));
    assert!(
        matches!(sym.layers.first(), Some(SymbolLayer::Unsupported { class_id }) if *class_id == LINE_FILL_SYMBOL_CLASS_ID)
    );
    assert!(notes.iter().any(|n| n.contains("非线层")));

    let (bad_line, _) = project(&line_fill_slot(
        100,
        Some(line.clone()),
        Some(simple_marker_slot(300, BLACK, 2.0, 0)),
        0.0,
        0.0,
        -1.0,
    ));
    assert_eq!(bad_line.layers.len(), 1, "非线轮廓应被过滤");

    let (sym, notes) = project(&marker_fill_slot(
        100,
        Some(marker.clone()),
        None,
        0,
        0.0,
        0.0,
        4.0,
        4.0,
        f64::INFINITY,
    ));
    assert!(
        matches!(sym.layers.first(), Some(SymbolLayer::Unsupported { class_id }) if *class_id == MARKER_FILL_SYMBOL_CLASS_ID)
    );
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("point-pattern-unconverted"))
    );

    let (sym, notes) = project(&marker_fill_slot(
        100,
        Some(line),
        None,
        0,
        0.0,
        0.0,
        4.0,
        4.0,
        0.0,
    ));
    assert!(
        matches!(sym.layers.first(), Some(SymbolLayer::Unsupported { class_id }) if *class_id == MARKER_FILL_SYMBOL_CLASS_ID)
    );
    assert!(notes.iter().any(|n| n.contains("非点层")));

    let (bad_point, _) = project(&marker_fill_slot(
        100,
        Some(marker),
        None,
        0,
        0.0,
        0.0,
        0.0,
        4.0,
        0.0,
    ));
    let (out, _) = output(vec![
        layer("bad_line", bad_line, vec![]),
        layer("bad_point", bad_point, vec![]),
    ]);
    let codes = diagnostic_codes(&out);
    assert!(
        codes.contains(&"line-pattern-distance-invalid"),
        "{codes:?}"
    );
    assert!(
        codes.contains(&"point-pattern-distance-invalid"),
        "{codes:?}"
    );
}

/// QGIS API 读回：三类符号层的属性、内嵌子符号与渲染像素。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_pattern_fills -- --ignored --nocapture"]
fn qgis_api_reads_back_and_renders_pattern_fills() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let (gradient, _) = project(&gradient_slot(
        100,
        Some(preset_ramp_slot(200, &[BLUE, GREEN, RED])),
        None,
        1.0,
        5,
        0.0,
        0,
    ));
    let (lines, _) = project(&line_fill_slot(
        110,
        Some(simple_line_slot(200, GREEN, 0.8)),
        None,
        45.0,
        0.0,
        4.0,
    ));
    let (points, _) = project(&marker_fill_slot(
        120,
        Some(simple_marker_slot(200, RED, 2.0, 0)),
        None,
        0,
        0.0,
        0.0,
        6.0,
        6.0,
        0.0,
    ));
    let output = qgis::to_qgs(
        &map(vec![
            layer("gradient", gradient, vec![]),
            layer("lines", lines, vec![]),
            layer("points", points, vec![]),
        ]),
        &options(),
        "/out",
    )
    .unwrap();
    std::fs::write(temp.path().join("project.qgs"), &output.xml).unwrap();
    std::fs::write(temp.path().join("verify.py"), VERIFY_SCRIPT).unwrap();
    if let Ok(keep) = std::env::var("MXD2QGZ_KEEP") {
        std::fs::write(Path::new(&keep).join("pattern_fills.qgs"), &output.xml).unwrap();
    }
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
    QgsVectorLayer,
)
from qgis.PyQt.QtCore import QSize

app = QgsApplication([], False)
app.initQgis()
root = Path(sys.argv[1])
project = QgsProject.instance()
assert project.read(str(root / "project.qgs")), project.error()
by_name = {layer.name(): layer for layer in project.mapLayers().values()}
assert set(by_name) == {"gradient", "lines", "points"}, list(by_name)


def pixels(layer):
    # 工程读回后的 memory 图层不可写：另建同名 memory 图层并克隆渲染器。
    memory = QgsVectorLayer("Polygon?crs=EPSG:4326", "probe", "memory")
    feature = QgsFeature(memory.fields())
    feature.setGeometry(QgsGeometry.fromWkt("Polygon((1 1, 9 1, 9 9, 1 9, 1 1))"))
    memory.dataProvider().addFeature(feature)
    memory.setRenderer(layer.renderer().clone())
    settings = QgsMapSettings()
    settings.setLayers([memory])
    extent = memory.extent()
    extent.scale(1.2)
    settings.setExtent(extent)
    settings.setOutputSize(QSize(480, 480))
    settings.setOutputDpi(96)
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    return job.renderedImage()


def is_white(color):
    return color.red() > 240 and color.green() > 240 and color.blue() > 240


gradient = by_name["gradient"].renderer().symbol().symbolLayer(0)
assert gradient.layerType() == "GradientFill", gradient.layerType()
assert gradient.gradientType() == 0, gradient.gradientType()
assert gradient.gradientColorType() == 1, gradient.gradientColorType()
assert abs(gradient.angle()) < 1e-9, gradient.angle()
ramp = gradient.colorRamp()
stops = [(stop.offset, stop.color.name()) for stop in ramp.stops()]
assert stops == [(0.5, "#00ff00")], stops
assert ramp.color1().name() == "#0000ff", ramp.color1().name()
assert ramp.color2().name() == "#ff0000", ramp.color2().name()
image = pixels(by_name["gradient"])
# 范围外扩 1.2 倍后多边形约占 40..440 像素；角度 0 的线性渐变自左向右。
left = image.pixelColor(50, 240)
right = image.pixelColor(430, 240)
assert left.blue() > 200 and left.red() < 80, left.name()
assert right.red() > 200 and right.blue() < 80, right.name()
print("gradient left/right:", left.name(), right.name())

lines = by_name["lines"].renderer().symbol().symbolLayer(0)
assert lines.layerType() == "LinePatternFill", lines.layerType()
assert abs(lines.lineAngle() - 45.0) < 1e-9, lines.lineAngle()
assert abs(lines.distance() - 4.0 * 25.4 / 72.0) < 1e-6, lines.distance()
sub = lines.subSymbol()
assert sub is not None and sub.type() == 1, sub
sub_line = sub.symbolLayer(0)
assert sub_line.layerType() == "SimpleLine", sub_line.layerType()
assert abs(sub_line.width() - 0.8 * 25.4 / 72.0) < 1e-6, sub_line.width()
image = pixels(by_name["lines"])
painted = [
    (x, y)
    for y in range(480)
    for x in range(480)
    if not is_white(image.pixelColor(x, y))
]
assert 0 < len(painted) < 480 * 480 // 2, len(painted)


def along(dx, dy):
    # 已着色像素沿 (dx, dy) 方向 6 像素后仍着色的比例：平行于线时接近 1。
    hits = sum(
        1
        for x, y in painted
        if not is_white(image.pixelColor(x + 6 * dx, y + 6 * dy))
    )
    return hits / len(painted)


slash = along(1, -1)
backslash = along(1, 1)
assert slash > 0.8 and backslash < 0.5, (slash, backslash)
print("line pattern painted:", len(painted), "slash:", slash, "backslash:", backslash)

points = by_name["points"].renderer().symbol().symbolLayer(0)
assert points.layerType() == "PointPatternFill", points.layerType()
assert abs(points.distanceX() - 6.0 * 25.4 / 72.0) < 1e-6, points.distanceX()
assert abs(points.distanceY() - 6.0 * 25.4 / 72.0) < 1e-6, points.distanceY()
sub = points.subSymbol()
assert sub is not None and sub.type() == 0, sub
sub_marker = sub.symbolLayer(0)
assert sub_marker.layerType() == "SimpleMarker", sub_marker.layerType()
assert abs(sub_marker.size() - 2.0 * 25.4 / 72.0) < 1e-6, sub_marker.size()
image = pixels(by_name["points"])
red = 0
for y in range(480):
    for x in range(480):
        color = image.pixelColor(x, y)
        if color.alpha() > 0 and color.red() > 200 and color.green() < 80:
            red += 1
assert 0 < red < 480 * 480 // 4, red
print("point pattern red pixels:", red)
"##;
