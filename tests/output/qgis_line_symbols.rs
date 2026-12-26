//! 制图线、标记线、哈希线、箭头标记与点密度填充符号：合成流经真实解析器
//! 读出、投影为 `CartographicLine`/`MarkerLine`/`ArrowMarker`/
//! `DotDensityFillSymbol`、经 `to_qgs` 写出 QGIS 同名符号层，以及 QGIS 4.4
//! API 读回与渲染。
//!
//! 仓库参考样本 `samples/测试底图.mxd` 与 10.1 介质模板都没有这几类符号的
//! 实例；本文件只有合成流与 API 读回，不代表 MXD 格式或 ArcMap 显示已验证。

use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    ARROW_MARKER_SYMBOL_CLASS_ID, CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
    DOT_DENSITY_FILL_SYMBOL_CLASS_ID, HASH_LINE_SYMBOL_CLASS_ID, MARKER_LINE_SYMBOL_CLASS_ID,
    SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID, SymbolSlotFull10_1,
    TEMPLATE_CLASS_ID, read_symbol_slot_full_10_1,
};
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::project_symbol;
use roxmltree::Document;
use std::path::{Path, PathBuf};

const DEPTH: usize = mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH;

const BLUE: u32 = 0x00ff_0000;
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

/// Template 槽（版本 1）：Interval 与 count × (mark, gap)。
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

/// CartographicLineSymbol 槽（版本 1）：Cap、Join、Width、Flip、Offset、
/// 颜色、模板、线装饰、ROP2、MapLevel、DecorationOnTop、LineStartOffset、
/// MiterLimit。装饰槽之后的尾段固定为 DecorationOnTop=1、
/// LineStartOffset=2.5、MiterLimit=1.5。
fn cartographic_line_slot(
    key: u32,
    cap: i32,
    join: i32,
    width: f64,
    flip: u8,
    offset: f64,
    template: Option<Vec<u8>>,
    decoration: Option<Vec<u8>>,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(cap.to_le_bytes());
    bytes.extend(join.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.push(flip);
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
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.push(1); // DecorationOnTop
    bytes.extend(2.5_f64.to_le_bytes()); // LineStartOffset
    bytes.extend(1.5_f64.to_le_bytes()); // MiterLimit
    bytes
}

/// MarkerLineSymbol 槽（版本 2）：Flip、Offset、标记、模板、线装饰、
/// ROP2、MapLevel、DecorationOnTop、LineStartOffset、Cap、Join、MiterLimit。
fn marker_line_slot(
    key: u32,
    flip: u8,
    offset: f64,
    marker: Vec<u8>,
    template: Option<Vec<u8>>,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &MARKER_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.push(flip);
    bytes.extend(offset.to_le_bytes());
    bytes.extend_from_slice(&marker);
    match template {
        Some(template) => bytes.extend_from_slice(&template),
        None => push_null(&mut bytes),
    }
    push_null(&mut bytes); // ILineDecoration
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.push(0); // DecorationOnTop
    bytes.extend(0.0_f64.to_le_bytes()); // LineStartOffset
    bytes.extend(0_i32.to_le_bytes()); // Cap
    bytes.extend(0_i32.to_le_bytes()); // Join
    bytes.extend(2.0_f64.to_le_bytes()); // MiterLimit
    bytes
}

/// HashLineSymbol 槽（版本 1）：Angle、Cap、Join、Width、Flip、Offset、
/// 线符号、颜色、模板、线装饰、ROP2、MapLevel、DecorationOnTop、
/// LineStartOffset、MiterLimit。
fn hash_line_slot(key: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &HASH_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(45.0_f64.to_le_bytes()); // Angle
    bytes.extend(0_i32.to_le_bytes()); // Cap
    bytes.extend(0_i32.to_le_bytes()); // Join
    bytes.extend(2.0_f64.to_le_bytes()); // Width
    bytes.push(0); // Flip
    bytes.extend(0.0_f64.to_le_bytes()); // Offset
    bytes.extend(simple_line_slot(key + 1, BLACK, 1.0));
    bytes.extend(rgb_color_slot(key + 3, RED));
    push_null(&mut bytes); // ITemplate
    push_null(&mut bytes); // ILineDecoration
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.push(0); // DecorationOnTop
    bytes.extend(0.0_f64.to_le_bytes()); // LineStartOffset
    bytes.extend(2.0_f64.to_le_bytes()); // MiterLimit
    bytes
}

/// ArrowMarkerSymbol 槽（版本 2）：颜色、Length、Width、Angle、Style、
/// ROP2、MapLevel、XOffset、YOffset、RotateWithTransform。
fn arrow_marker_slot(
    key: u32,
    packed: u32,
    length: f64,
    width: f64,
    angle: f64,
    style: i32,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &ARROW_MARKER_SYMBOL_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, packed));
    bytes.extend(length.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.extend(angle.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.extend(1.0_f64.to_le_bytes()); // XOffset
    bytes.extend(2.0_f64.to_le_bytes()); // YOffset
    bytes.extend(0_i16.to_le_bytes()); // RotateWithTransform
    bytes
}

/// DotDensityFillSymbol 槽（版本 1）：FixedPlacement、DotSpacing、
/// UseMasking、颜色 #1、轮廓、ROP2、MapLevel、RandomSeed、DotSize、
/// ExcludeMask、标记数组、DotCount 数组、背景色。
fn dot_density_slot(key: u32, markers: &[Vec<u8>], outline: Option<Vec<u8>>) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &DOT_DENSITY_FILL_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1); // FixedPlacement
    bytes.extend(4.0_f64.to_le_bytes()); // DotSpacing
    bytes.push(1); // UseMasking
    bytes.extend(rgb_color_slot(key + 1, BLACK)); // 属性名未定名的颜色 #1
    match outline {
        Some(outline) => bytes.extend_from_slice(&outline),
        None => push_null(&mut bytes),
    }
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.extend(7_i32.to_le_bytes()); // RandomSeed
    bytes.extend(2.0_f64.to_le_bytes()); // DotSize
    bytes.push(0); // ExcludeMask
    bytes.extend((markers.len() as u32).to_le_bytes());
    for marker in markers {
        bytes.extend_from_slice(marker);
    }
    for index in 0..markers.len() {
        bytes.extend((index as i32 + 3).to_le_bytes()); // DotCount
    }
    bytes.extend(rgb_color_slot(key + 9, YELLOW)); // BackgroundColor
    bytes
}

fn parse(bytes: &[u8]) -> SymbolSlotFull10_1 {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, DEPTH).unwrap();
    assert_eq!(reader.position(), bytes.len(), "合成流应被完整消费");
    slot
}

fn project(bytes: &[u8]) -> (Symbol, Vec<String>) {
    let mut notes = Vec::new();
    let symbol = project_symbol(&parse(bytes), &mut notes).expect("应投影出符号");
    (symbol, notes)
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
        name: Some("lines".to_owned()),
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

/// 某类符号层（第 `nth` 个）的属性表。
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

fn assert_code(output: &qgis::QgsOutput, code: &str) {
    assert!(
        diagnostic_codes(output).contains(&code),
        "缺少诊断 {code}：{:?}",
        diagnostic_codes(output)
    );
}

/// 层内嵌的子符号：`(类型, 各层的类名)`。
fn sub_symbol<'a>(doc: &'a Document, class: &str) -> (&'a str, Vec<&'a str>) {
    let layer = doc
        .descendants()
        .find(|n| n.has_tag_name("layer") && n.attribute("class") == Some(class))
        .unwrap_or_else(|| panic!("没有 {class} 层"));
    let symbol = layer
        .children()
        .find(|n| n.has_tag_name("symbol"))
        .unwrap_or_else(|| panic!("{class} 层内没有子符号"));
    let classes = symbol
        .children()
        .filter(|n| n.has_tag_name("layer"))
        .map(|n| n.attribute("class").unwrap())
        .collect();
    (symbol.attribute("type").unwrap(), classes)
}

#[test]
fn cartographic_line_projects_cap_join_width_and_offset() {
    let (symbol, notes) = project(&cartographic_line_slot(
        100,
        1,
        0,
        1.5,
        0,
        0.25,
        Some(template_slot(200, 10.0, &[[1.0, 1.0], [0.0, 0.5]])),
        None,
    ));
    let [SymbolLayer::CartographicLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单层制图线：{symbol:?}");
    };
    assert_eq!(line.cap, Some(LineCap::Round));
    assert_eq!(line.join, Some(LineJoin::Miter));
    assert_eq!(line.width, 1.5);
    assert_eq!(line.offset, 0.25);
    assert!(!line.flip);
    assert_eq!(line.miter_limit, Some(1.5));
    assert_eq!(line.line_start_offset, Some(2.5));
    assert_eq!(line.decoration_on_top, Some(true));
    assert!(line.line_decoration.is_empty());
    let template = line.template.as_ref().expect("应有模板");
    assert_eq!(template.interval, 10.0);
    assert_eq!(template.marks, vec![[1.0, 1.0], [0.0, 0.5]]);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("cartographic-line-template-unconverted:")),
        "{notes:?}"
    );
}

#[test]
fn cartographic_line_reports_values_outside_the_enums() {
    let (symbol, notes) = project(&cartographic_line_slot(
        110,
        9,
        7,
        2.0,
        1,
        0.0,
        Some(template_slot(210, 5.0, &[[0.0, 0.0]])),
        None,
    ));
    let [SymbolLayer::CartographicLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单层制图线：{symbol:?}");
    };
    assert_eq!(line.cap, None);
    assert_eq!(line.join, None);
    assert!(line.flip);
    // 全零图案的 mark/gap 不是正的有限数：模板诊断。
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("cartographic-line-template-unconverted:")),
        "{notes:?}"
    );
    assert_eq!(
        notes
            .iter()
            .filter(|note| note.starts_with("cartographic-line-style-invalid:"))
            .count(),
        2,
        "{notes:?}"
    );
}

#[test]
fn cartographic_line_stopping_at_unknown_template_keeps_known_fields() {
    // 模板槽是未知类：体在该槽处停止，尾段标量与线装饰不可达，但已对位的
    // Cap/Join/Width/Offset/颜色仍投影，MiterLimit 等保持 `None`。
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, 120);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes()); // Cap
    bytes.extend(2_i32.to_le_bytes()); // Join
    bytes.extend(3.0_f64.to_le_bytes()); // Width
    bytes.push(0); // Flip
    bytes.extend(1.0_f64.to_le_bytes()); // Offset
    bytes.extend(rgb_color_slot(121, BLUE));
    push_entry(&mut bytes, &[0xd1; 16], 122); // 未知模板实现类
    bytes.extend([0_u8; 8]);
    // 尾段标量与线装饰槽留在流中，体应在未知模板处停止、不再消费它们。
    push_null(&mut bytes);
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(2.0_f64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, DEPTH).unwrap();
    let mut notes = Vec::new();
    let symbol = project_symbol(&slot, &mut notes).unwrap();
    let [SymbolLayer::CartographicLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单层制图线：{symbol:?}");
    };
    assert_eq!(line.cap, Some(LineCap::Square));
    assert_eq!(line.join, Some(LineJoin::Bevel));
    assert_eq!(line.width, 3.0);
    assert_eq!(line.miter_limit, None);
    assert!(line.template.is_none());
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("cartographic-line-partial:")),
        "{notes:?}"
    );
    // 模板槽的新对象类未闭合：除 partial 外还给出模板诊断，写出层保持实线。
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("cartographic-line-template-unconverted:")),
        "{notes:?}"
    );
}

#[test]
fn cartographic_line_writes_simple_line_with_cap_and_join() {
    let (symbol, notes) = project(&cartographic_line_slot(
        130,
        1,
        0,
        1.5,
        0,
        0.25,
        Some(template_slot(230, 10.0, &[[1.0, 1.0]])),
        None,
    ));
    let (output, doc) = output(vec![layer("carto", symbol, notes)]);
    let props = properties(&doc, "SimpleLine", 0);
    assert_eq!(value(&props, "capstyle"), "round");
    assert_eq!(value(&props, "joinstyle"), "miter");
    assert_eq!(value(&props, "line_style"), "solid");
    // Interval=10、(mark, gap)=(1, 1) → 10 pt 实段 + 10 pt 空段。
    assert_eq!(value(&props, "customdash"), "10;10");
    assert_eq!(value(&props, "customdash_unit"), "Point");
    assert_eq!(value(&props, "use_custom_dash"), "1");
    assert_mm(value(&props, "line_width"), 1.5);
    assert_mm(value(&props, "offset"), 0.25);
    assert_eq!(value(&props, "line_color"), "0,0,255,255");
    assert_code(&output, "cartographic-line-partial");
    assert!(!diagnostic_codes(&output).contains(&"cartographic-line-template-unconverted"));
    // 线装饰槽为空是正常情形，不产生线装饰诊断。
    assert!(!diagnostic_codes(&output).contains(&"cartographic-line-decoration-unconverted"));
    assert!(!diagnostic_codes(&output).contains(&"style-diagnostic"));
}

#[test]
fn marker_line_projects_interval_marker_and_offset() {
    let (symbol, notes) = project(&marker_line_slot(
        300,
        0,
        0.5,
        simple_marker_slot(310, RED, 4.0, 0),
        Some(template_slot(320, 12.0, &[[1.0, 0.0]])),
    ));
    let [SymbolLayer::MarkerLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单层标记线：{symbol:?}");
    };
    assert_eq!(line.interval, 12.0);
    assert_eq!(line.offset, 0.5);
    assert!(!line.flip);
    assert!(!line.template_pattern);
    assert!(line.line_decoration.is_empty());
    assert_eq!(line.rotate_along_line, None);
    assert_eq!(line.placements, vec![MarkerLinePlacement::Interval]);
    assert_eq!(line.offset_along_line, MarkerLineOffset::Points(0.0));
    let [SymbolLayer::Marker(marker)] = line.marker.layers.as_slice() else {
        panic!("标记线内应为单层点符号：{:?}", line.marker);
    };
    assert_eq!(marker.size, 4.0);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn marker_line_flags_template_gap_and_flip() {
    let (symbol, notes) = project(&marker_line_slot(
        330,
        1,
        0.0,
        simple_marker_slot(340, RED, 4.0, 0),
        Some(template_slot(350, 8.0, &[[1.0, 1.0], [1.0, 0.0]])),
    ));
    let [SymbolLayer::MarkerLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单层标记线：{symbol:?}");
    };
    assert!(line.flip);
    assert!(line.template_pattern);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("marker-line-pattern-unconverted:")),
        "{notes:?}"
    );
}

#[test]
fn marker_line_without_template_is_unsupported() {
    let (symbol, notes) = project(&marker_line_slot(
        360,
        0,
        0.0,
        simple_marker_slot(370, RED, 4.0, 0),
        None,
    ));
    assert!(
        matches!(
            symbol.layers.as_slice(),
            [SymbolLayer::Unsupported { class_id }] if *class_id == MARKER_LINE_SYMBOL_CLASS_ID
        ),
        "{symbol:?}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("marker-line-unconverted:")),
        "{notes:?}"
    );
}

#[test]
fn marker_line_writes_marker_line_with_embedded_marker() {
    let (symbol, notes) = project(&marker_line_slot(
        380,
        0,
        0.5,
        simple_marker_slot(390, RED, 4.0, 0),
        Some(template_slot(400, 12.0, &[[1.0, 0.0]])),
    ));
    let (output, doc) = output(vec![layer("markers", symbol, notes)]);
    let props = properties(&doc, "MarkerLine", 0);
    assert_mm(value(&props, "interval"), 12.0);
    assert_eq!(value(&props, "interval_unit"), "MM");
    assert_mm(value(&props, "offset"), 0.5);
    assert_eq!(value(&props, "offset_unit"), "MM");
    assert_eq!(value(&props, "rotate"), "1");
    assert_eq!(value(&props, "placements"), "Interval");
    let (kind, classes) = sub_symbol(&doc, "MarkerLine");
    assert_eq!(kind, "marker");
    assert_eq!(classes, vec!["SimpleMarker"]);
    let marker_props = properties(&doc, "SimpleMarker", 0);
    assert_mm(value(&marker_props, "size"), 4.0);
    assert_code(&output, "marker-line-rotation-unconfirmed");
    assert!(!diagnostic_codes(&output).contains(&"style-diagnostic"));
}

#[test]
fn hash_line_without_template_stays_unsupported_with_diagnostic() {
    let (symbol, notes) = project(&hash_line_slot(500));
    assert!(
        matches!(
            symbol.layers.as_slice(),
            [SymbolLayer::Unsupported { class_id }] if *class_id == HASH_LINE_SYMBOL_CLASS_ID
        ),
        "{symbol:?}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("hash-line-unconverted:")),
        "{notes:?}"
    );
}

#[test]
fn arrow_marker_projects_length_width_and_size_as_maximum() {
    let (symbol, notes) = project(&arrow_marker_slot(600, RED, 12.0, 6.0, 30.0, 0));
    let [SymbolLayer::ArrowMarker(arrow)] = symbol.layers.as_slice() else {
        panic!("应为单层箭头标记：{symbol:?}");
    };
    assert_eq!(arrow.length, 12.0);
    assert_eq!(arrow.width, 6.0);
    assert_eq!(arrow.size, 12.0);
    assert_eq!(arrow.angle, 30.0);
    assert_eq!(arrow.style, 0);
    assert_eq!(arrow.x_offset, 1.0);
    assert_eq!(arrow.y_offset, 2.0);
    assert_eq!(
        arrow.color,
        Color::Rgb {
            r: 255,
            g: 0,
            b: 0,
            alpha: 255
        }
    );
    assert!(
        !notes
            .iter()
            .any(|note| note.starts_with("arrow-marker-style-invalid:")),
        "{notes:?}"
    );
}

#[test]
fn arrow_marker_reports_style_outside_the_enum() {
    let (symbol, notes) = project(&arrow_marker_slot(610, RED, 8.0, 10.0, 0.0, 5));
    let [SymbolLayer::ArrowMarker(arrow)] = symbol.layers.as_slice() else {
        panic!("应为单层箭头标记：{symbol:?}");
    };
    // Width 大于 Length 时 Size 取 Width。
    assert_eq!(arrow.size, 10.0);
    assert_eq!(arrow.style, 5);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("arrow-marker-style-invalid:")),
        "{notes:?}"
    );
}

#[test]
fn arrow_marker_writes_arrow_shape_rotated_by_90_degrees() {
    let (symbol, notes) = project(&arrow_marker_slot(620, RED, 12.0, 6.0, 30.0, 0));
    let (output, doc) = output(vec![layer("arrow", symbol, notes)]);
    let props = properties(&doc, "SimpleMarker", 0);
    assert_eq!(value(&props, "name"), "arrow");
    assert_eq!(value(&props, "angle"), "120");
    assert_mm(value(&props, "size"), 12.0);
    assert_eq!(value(&props, "color"), "255,0,0,255");
    assert_eq!(value(&props, "outline_style"), "no");
    let mut offset = value(&props, "offset").split(',');
    assert_mm(offset.next().unwrap(), 1.0);
    assert_mm(offset.next().unwrap(), 2.0);
    assert_code(&output, "arrow-marker-partial");
}

#[test]
fn arrow_marker_writes_length_not_width_as_size() {
    // Width 大于 Length 时箭头长度仍按 Length 写出。
    let (symbol, notes) = project(&arrow_marker_slot(630, RED, 8.0, 10.0, 0.0, 0));
    let (output, doc) = output(vec![layer("arrow", symbol, notes)]);
    let props = properties(&doc, "SimpleMarker", 0);
    assert_mm(value(&props, "size"), 8.0);
    assert_code(&output, "arrow-marker-partial");
}

#[test]
fn dot_density_fill_projects_fields_markers_and_outline() {
    let (symbol, notes) = project(&dot_density_slot(
        700,
        &[
            simple_marker_slot(710, RED, 2.0, 0),
            simple_marker_slot(720, BLUE, 2.0, 0),
        ],
        Some(simple_line_slot(730, BLACK, 0.5)),
    ));
    assert_eq!(symbol.layers.len(), 2, "{symbol:?}");
    let [
        SymbolLayer::DotDensityFill(fill),
        SymbolLayer::Line(outline),
    ] = symbol.layers.as_slice()
    else {
        panic!("应为点密度层加轮廓线层：{symbol:?}");
    };
    assert_eq!(fill.markers.len(), 2);
    assert_eq!(fill.dot_counts, Some(vec![3, 4]));
    assert_eq!(fill.dot_size, 2.0);
    assert_eq!(fill.dot_spacing, 4.0);
    assert!(fill.fixed_placement);
    assert!(fill.use_masking);
    assert_eq!(fill.exclude_mask, Some(false));
    assert_eq!(
        fill.background_color,
        Some(Color::Rgb {
            r: 255,
            g: 255,
            b: 0,
            alpha: 255
        })
    );
    assert!(fill.has_outline);
    assert_eq!(outline.width, 0.5);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn dot_density_fill_writes_point_pattern_fill_with_spacing() {
    let (symbol, notes) = project(&dot_density_slot(
        740,
        &[
            simple_marker_slot(750, RED, 2.0, 0),
            simple_marker_slot(760, BLUE, 2.0, 0),
        ],
        None,
    ));
    let (output, doc) = output(vec![layer("dots", symbol, notes)]);
    let props = properties(&doc, "PointPatternFill", 0);
    assert_mm(value(&props, "distance_x"), 4.0);
    assert_mm(value(&props, "distance_y"), 4.0);
    assert_eq!(value(&props, "distance_x_unit"), "MM");
    let (kind, classes) = sub_symbol(&doc, "PointPatternFill");
    assert_eq!(kind, "marker");
    assert_eq!(classes, vec!["SimpleMarker"]);
    let marker_props = properties(&doc, "SimpleMarker", 0);
    assert_eq!(value(&marker_props, "color"), "255,0,0,255");
    assert_code(&output, "dot-density-approximate");
    assert_code(&output, "dot-density-partial");
    assert!(!diagnostic_codes(&output).contains(&"style-diagnostic"));
}

/// QGIS API 读回：制图线的端点/连接样式、标记线的间隔与子符号、箭头形状的
/// 朝向以及点密度网格的渲染像素。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_line_symbols -- --ignored --nocapture"]
fn qgis_api_reads_back_and_renders_line_symbols() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let (carto, _) = project(&cartographic_line_slot(
        800,
        1,
        0,
        2.0,
        0,
        0.0,
        Some(template_slot(810, 10.0, &[[1.0, 1.0]])),
        None,
    ));
    let (markers, _) = project(&marker_line_slot(
        820,
        0,
        0.0,
        simple_marker_slot(830, RED, 4.0, 0),
        // 36 磅 = 12.7 mm，在 96 dpi 下约 48 像素。
        Some(template_slot(840, 36.0, &[[1.0, 0.0]])),
    ));
    // 36 磅 = 12.7 mm，约 48 像素，便于按像素判断朝向。
    let (arrow, _) = project(&arrow_marker_slot(850, RED, 36.0, 18.0, 0.0, 0));
    let (dots, _) = project(&dot_density_slot(
        860,
        &[simple_marker_slot(870, RED, 3.0, 0)],
        None,
    ));
    let output = qgis::to_qgs(
        &map(vec![
            layer("carto", carto, vec![]),
            layer("markers", markers, vec![]),
            layer("arrow", arrow, vec![]),
            layer("dots", dots, vec![]),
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
assert set(by_name) == {"carto", "markers", "arrow", "dots"}, list(by_name)


def is_red(color):
    return color.alpha() > 0 and color.red() > 200 and color.green() < 80 and color.blue() < 80


def render(layer, wkt, kind):
    # 工程读回后的 shapefile 图层不可用：另建 memory 图层并克隆渲染器。
    memory = QgsVectorLayer(f"{kind}?crs=EPSG:4326", "probe", "memory")
    feature = QgsFeature(memory.fields())
    feature.setGeometry(QgsGeometry.fromWkt(wkt))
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


PT = 25.4 / 72.0

carto = by_name["carto"].renderer().symbol().symbolLayer(0)
assert carto.layerType() == "SimpleLine", carto.layerType()
assert carto.penCapStyle().name == "RoundCap", carto.penCapStyle().name
assert carto.penJoinStyle().name == "MiterJoin", carto.penJoinStyle().name
assert abs(carto.width() - 2.0 * PT) < 1e-6, carto.width()
assert carto.penStyle().name == "SolidLine", carto.penStyle().name
# 模板 Interval=10、(mark, gap)=(1, 1)：10 pt 实段 + 10 pt 空段。
assert carto.useCustomDashPattern() is True, carto.useCustomDashPattern()
assert carto.customDashVector() == [10.0, 10.0], carto.customDashVector()
assert carto.customDashPatternUnit() == QgsUnitTypes.RenderPoints, carto.customDashPatternUnit()
print("carto:", carto.penCapStyle().name, carto.penJoinStyle().name, carto.width(),
      carto.customDashVector())

markers = by_name["markers"].renderer().symbol().symbolLayer(0)
assert markers.layerType() == "MarkerLine", markers.layerType()
assert abs(markers.interval() - 36.0 * PT) < 1e-6, markers.interval()
assert markers.intervalUnit() == QgsUnitTypes.RenderMillimeters, markers.intervalUnit()
assert markers.rotateSymbols() is True, markers.rotateSymbols()
assert int(markers.placements()) == 1, int(markers.placements())
sub = markers.subSymbol()
assert sub is not None and sub.type() == 0, sub
assert sub.symbolLayer(0).layerType() == "SimpleMarker", sub.symbolLayer(0).layerType()
print("markers:", markers.interval(), int(markers.placements()))

# 水平线 10 个地图单位对应 480 像素（外扩 1 单位后约 40..440），12.7 mm
# 在 96 dpi 下约 48 像素，即每个单位放一个标记：沿中心行数红色连续段。
image = render(by_name["markers"], "LineString(0 0, 10 0)", "LineString")
runs = 0
painted = False
for x in range(480):
    on = any(is_red(image.pixelColor(x, y)) for y in range(230, 250))
    if on and not painted:
        runs += 1
    painted = on
assert 8 <= runs <= 12, runs
print("marker runs along the line:", runs)

arrow = by_name["arrow"].renderer().symbol().symbolLayer(0)
assert arrow.layerType() == "SimpleMarker", arrow.layerType()
assert arrow.shape().name == "Arrow", arrow.shape().name
assert abs(arrow.angle() - 90.0) < 1e-6, arrow.angle()
assert abs(arrow.size() - 36.0 * PT) < 1e-6, arrow.size()
image = render(by_name["arrow"], "Point(0 0)", "Point")
columns = {}
for x in range(480):
    count = sum(1 for y in range(480) if is_red(image.pixelColor(x, y)))
    if count:
        columns[x] = count
xs = sorted(columns)
assert xs, "箭头没有渲染出像素"
widest = max(columns, key=columns.get)
# QGIS 的 arrow 形状朝上，加 90° 后箭头头部在右侧：最宽的列在中线右侧，
# 整体横向跨度大于 40 像素。
assert widest > 240, (widest, xs[0], xs[-1])
assert xs[-1] - xs[0] > 40, (xs[0], xs[-1])
print("arrow columns:", xs[0], widest, xs[-1], columns[widest])

dots = by_name["dots"].renderer().symbol().symbolLayer(0)
assert dots.layerType() == "PointPatternFill", dots.layerType()
assert abs(dots.distanceX() - 4.0 * PT) < 1e-6, dots.distanceX()
assert abs(dots.distanceY() - 4.0 * PT) < 1e-6, dots.distanceY()
sub = dots.subSymbol()
assert sub is not None and sub.type() == 0, sub
image = render(by_name["dots"], "Polygon((0 0, 10 0, 10 10, 0 10, 0 0))", "Polygon")
red = sum(1 for y in range(480) for x in range(480) if is_red(image.pixelColor(x, y)))
assert 0 < red < 480 * 480 // 4, red
print("dot density red pixels:", red)
"##;
