//! 哈希线（`HashLineSymbol`）映射的集成测试：合成流经真实读取器投影为
//! `HashLine` 层，写出 QGIS `MarkerLine`（子标记 `line`）并用 QGIS 4.4 API
//! 读回属性与渲染像素。
//!
//! 仓库样本与 10.1 介质模板没有哈希线实例；这里只验证读取器之后的投影、
//! QGIS 属性与渲染，不代替 ArcMap 目视验证。

use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, HASH_LINE_SYMBOL_CLASS_ID, LINE_DECORATION_CLASS_ID,
    SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID,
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

/// 每个合成对象的键互不相同：登记表按已见键区分回引。
#[derive(Default)]
struct Keys(u32);

impl Keys {
    fn next(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }
}

fn push_null(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

fn push_entry(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

/// RgbColor 槽（版本 1/1，flag≠0 的 packed 分支；packed 为 0x00BBGGRR）。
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

/// SimpleLineSymbol 槽（版本 1）：颜色、宽、样式、ROP2、MapLevel。
fn simple_line_slot(key: u32, packed: u32, width: f64, style: i32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1000, packed));
    bytes.extend(width.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// SimpleMarkerSymbol 槽（版本 1）：主色、Size、Style、Angle、X、Y。
fn simple_marker_slot(key: u32, packed: u32, size: f64, angle: f64) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_MARKER_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1000, packed));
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
/// MiterLimit（尾段固定 13、0、0、0.0、10.0）。
fn cartographic_line_slot(
    key: u32,
    cap: i32,
    join: i32,
    width: f64,
    offset: f64,
    packed: u32,
    template: Option<Vec<u8>>,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(cap.to_le_bytes());
    bytes.extend(join.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    bytes.push(0);
    bytes.extend(offset.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1000, packed));
    match template {
        Some(template) => bytes.extend_from_slice(&template),
        None => push_null(&mut bytes),
    }
    push_null(&mut bytes); // 线装饰
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(10.0_f64.to_le_bytes());
    bytes
}

/// 刻线符号（`HashSymbol`）槽的形态。
#[derive(Clone)]
enum Stroke {
    SimpleLine {
        packed: u32,
        width: f64,
        style: i32,
    },
    /// 制图线刻线；`template` 给出时写入刻线自己的虚线模板，其键可供哈希线
    /// 的模板槽回引。
    CartographicLine {
        packed: u32,
        width: f64,
        cap: i32,
        join: i32,
        template: Option<(f64, Vec<[f64; 2]>)>,
    },
    /// 点符号：不是线层。
    Marker,
}

/// 哈希线模板槽的形态。
#[derive(Clone)]
enum Template {
    Marks(f64, Vec<[f64; 2]>),
    /// 回引刻线符号的虚线模板键（刻线须为带模板的制图线）。
    BackReference,
    /// 未知装饰实现类：体在此槽停止。
    UnknownClass,
}

/// 合成 HashLineSymbol 槽（版本 1）的参数；[`HashLine::default`] 为常见
/// 形态：Angle 90、Cap 0、Join 0、Width 2 磅、Flip 0、Offset 0、1 磅红色实线
/// 刻线、模板 `[[1, 0]] × 2 磅`、无装饰、LineStartOffset 0、MiterLimit 10。
#[derive(Clone)]
struct HashLine {
    angle: f64,
    cap: i32,
    join: i32,
    width: f64,
    flip: u8,
    offset: f64,
    /// `None` 写空槽。
    stroke: Option<Stroke>,
    /// `None` 写空槽。
    template: Option<Template>,
    /// 线装饰：一个比例位置元素（圆形标记）的位置数组。
    decoration: Option<Vec<f64>>,
    line_start_offset: f64,
    miter_limit: f64,
}

impl Default for HashLine {
    fn default() -> Self {
        Self {
            angle: 90.0,
            cap: 0,
            join: 0,
            width: 2.0,
            flip: 0,
            offset: 0.0,
            stroke: Some(Stroke::SimpleLine {
                packed: RED,
                width: 1.0,
                style: 0,
            }),
            template: Some(Template::Marks(2.0, vec![[1.0, 0.0]])),
            decoration: None,
            line_start_offset: 0.0,
            miter_limit: 10.0,
        }
    }
}

/// HashLineSymbol 槽（版本 1）：Angle、Cap、Join、Width、Flip、Offset、
/// 刻线符号、颜色、模板、线装饰、ROP2、MapLevel、DecorationOnTop、
/// LineStartOffset、MiterLimit。
fn hash_line_slot(spec: &HashLine) -> Vec<u8> {
    let mut keys = Keys::default();
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &HASH_LINE_SYMBOL_CLASS_ID, keys.next());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(spec.angle.to_le_bytes());
    bytes.extend(spec.cap.to_le_bytes());
    bytes.extend(spec.join.to_le_bytes());
    bytes.extend(spec.width.to_le_bytes());
    bytes.push(spec.flip);
    bytes.extend(spec.offset.to_le_bytes());
    let mut stroke_template_key = None;
    match &spec.stroke {
        None => push_null(&mut bytes),
        Some(Stroke::SimpleLine {
            packed,
            width,
            style,
        }) => {
            bytes.extend(simple_line_slot(keys.next(), *packed, *width, *style));
        }
        Some(Stroke::CartographicLine {
            packed,
            width,
            cap,
            join,
            template,
        }) => {
            let template = template.as_ref().map(|(interval, marks)| {
                let key = keys.next();
                stroke_template_key = Some(key);
                template_slot(key, *interval, marks)
            });
            bytes.extend(cartographic_line_slot(
                keys.next(),
                *cap,
                *join,
                *width,
                0.0,
                *packed,
                template,
            ));
        }
        Some(Stroke::Marker) => {
            bytes.extend(simple_marker_slot(keys.next(), RED, 4.0, 0.0));
        }
    }
    bytes.extend(rgb_color_slot(keys.next(), RED));
    match &spec.template {
        None => push_null(&mut bytes),
        Some(Template::Marks(interval, marks)) => {
            bytes.extend(template_slot(keys.next(), *interval, marks));
        }
        Some(Template::BackReference) => {
            let key = stroke_template_key.expect("模板回引需要刻线符号带虚线模板");
            push_entry(&mut bytes, &TEMPLATE_CLASS_ID, key);
        }
        Some(Template::UnknownClass) => {
            push_entry(&mut bytes, &[0x11_u8; 16], keys.next());
        }
    }
    match &spec.decoration {
        None => push_null(&mut bytes),
        Some(positions) => {
            let marker = simple_marker_slot(keys.next(), RED, 3.0, 0.0);
            let mut element = Vec::new();
            push_entry(
                &mut element,
                &SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID,
                keys.next(),
            );
            element.extend(1_u16.to_le_bytes());
            element.push(1); // RotateWithLine
            element.push(0); // FlipFirst
            element.push(0); // FlipAll
            element.extend((-1_i16).to_le_bytes()); // 位置为比例
            element.extend(marker);
            element.extend((positions.len() as u32).to_le_bytes());
            for position in positions {
                element.extend(position.to_le_bytes());
            }
            let mut decoration = Vec::new();
            push_entry(&mut decoration, &LINE_DECORATION_CLASS_ID, keys.next());
            decoration.extend(1_u16.to_le_bytes());
            decoration.extend(1_u32.to_le_bytes());
            decoration.extend_from_slice(&element);
            bytes.extend(decoration);
        }
    }
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(spec.line_start_offset.to_le_bytes());
    bytes.extend(spec.miter_limit.to_le_bytes());
    bytes
}

/// 读取并投影；`full` 要求合成流被完整消费（体在槽位停止的用例为 false）。
fn project_slot(bytes: &[u8], full: bool) -> (Symbol, Vec<String>) {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, DEPTH).unwrap();
    if full {
        assert_eq!(reader.position(), bytes.len(), "合成流应完整消费");
    } else {
        assert!(
            reader.position() < bytes.len(),
            "体应在槽位停止，其后的字段不消费"
        );
    }
    let mut notes = Vec::new();
    let symbol = project_symbol(&slot, &mut notes).expect("应投影出符号");
    (symbol, notes)
}

fn project(bytes: &[u8]) -> (Symbol, Vec<String>) {
    project_slot(bytes, true)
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
        name: Some("hash-lines".into()),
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

fn assert_unsupported(symbol: &Symbol, notes: &[String]) {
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

fn cartographic_stroke(packed: u32, width: f64, cap: i32, join: i32) -> Option<Stroke> {
    Some(Stroke::CartographicLine {
        packed,
        width,
        cap,
        join,
        template: None,
    })
}

#[test]
fn hash_line_projects_to_ticks_and_writes_marker_line() {
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        angle: 45.0,
        width: 2.0,
        offset: 3.0,
        stroke: cartographic_stroke(RED, 1.0, 1, 0),
        template: Some(Template::Marks(1.0, vec![[2.0, 0.0]])),
        ..Default::default()
    }));
    let [SymbolLayer::HashLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单个哈希线层：{symbol:?}");
    };
    assert_eq!(line.angle, 45.0);
    assert_eq!(line.length, 2.0);
    // 单元素模板：刻线在实段中点，间距 = (mark + gap) × Interval。
    assert_eq!(line.interval, 2.0);
    assert_eq!(line.offset_along_line, 1.0);
    assert_eq!(line.offset, 3.0);
    assert!(!line.flip && !line.template_pattern);
    assert_eq!(line.miter_limit, Some(10.0));
    assert_eq!(line.line_start_offset, Some(0.0));
    assert!(line.line_decoration.is_empty());
    assert_eq!(
        line.strokes,
        vec![HashLineStroke {
            color: Color::Rgb {
                r: 255,
                g: 0,
                b: 0,
                alpha: 255
            },
            width: 1.0,
            cap: Some(LineCap::Round),
            join: Some(LineJoin::Miter),
        }]
    );
    assert!(notes.is_empty(), "{notes:?}");

    let (output, doc) = output(vec![layer("ticks", symbol, notes)]);
    let props = properties(&doc, "MarkerLine", 0);
    assert_eq!(value(&props, "rotate"), "1");
    assert_eq!(value(&props, "placements"), "Interval");
    assert_mm(value(&props, "interval"), 2.0);
    // ArcMap 正 Offset 在线左侧，QGIS 正偏移在右侧。
    assert_mm(value(&props, "offset"), -3.0);
    assert_mm(value(&props, "offset_along_line"), 1.0);
    for key in ["interval_unit", "offset_unit", "offset_along_line_unit"] {
        assert_eq!(value(&props, key), "MM");
    }
    let marker = properties(&doc, "SimpleMarker", 0);
    assert_eq!(value(&marker, "name"), "line");
    assert_eq!(value(&marker, "angle"), "45");
    assert_mm(value(&marker, "size"), 2.0);
    assert_mm(value(&marker, "outline_width"), 1.0);
    assert_eq!(value(&marker, "size_unit"), "MM");
    assert_eq!(value(&marker, "outline_width_unit"), "MM");
    assert_eq!(value(&marker, "outline_style"), "solid");
    assert_eq!(value(&marker, "outline_color"), "255,0,0,255");
    assert_eq!(value(&marker, "cap_style"), "round");
    assert_eq!(value(&marker, "joinstyle"), "miter");
    assert!(!diagnostic_codes(&output).contains(&"style-diagnostic"));
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| !diagnostic.code.starts_with("hash-line-")),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn default_hash_line_writes_vertical_ticks() {
    let (symbol, notes) = project(&hash_line_slot(&HashLine::default()));
    let [SymbolLayer::HashLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单个哈希线层：{symbol:?}");
    };
    // 默认 Angle=90：垂直于线；模板 [[1,0]]×2 的刻线间距 2 磅、首刻线 1 磅。
    assert_eq!(line.angle, 90.0);
    assert_eq!(line.interval, 2.0);
    assert_eq!(line.offset_along_line, 1.0);
    assert_eq!(line.strokes[0].cap, None);
    assert_eq!(line.strokes[0].join, None);
    assert!(notes.is_empty(), "{notes:?}");

    let (output, doc) = output(vec![layer("vertical", symbol, notes)]);
    let props = properties(&doc, "MarkerLine", 0);
    assert_mm(value(&props, "interval"), 2.0);
    assert_mm(value(&props, "offset"), 0.0);
    assert_mm(value(&props, "offset_along_line"), 1.0);
    let marker = properties(&doc, "SimpleMarker", 0);
    assert_eq!(value(&marker, "angle"), "0");
    assert_eq!(value(&marker, "cap_style"), "flat");
    assert_eq!(value(&marker, "joinstyle"), "bevel");
    assert!(!diagnostic_codes(&output).contains(&"style-diagnostic"));
}

#[test]
fn hash_line_without_template_stays_unsupported() {
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        template: None,
        ..Default::default()
    }));
    assert_unsupported(&symbol, &notes);
    // 整层 Unsupported 的渲染器没有可写出的层，与现有 `Unsupported` 行为一致。
    assert!(
        notes.iter().any(|note| note.contains("模板槽为空或未闭合")),
        "{notes:?}"
    );
}

#[test]
fn back_referenced_and_unclosed_templates_stay_unsupported() {
    let stroke = Some(Stroke::CartographicLine {
        packed: RED,
        width: 1.0,
        cap: 0,
        join: 0,
        template: Some((2.0, vec![[1.0, 0.0]])),
    });
    // 回引：模板槽重复刻线符号虚线模板的键，体不在本槽。
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        stroke: stroke.clone(),
        template: Some(Template::BackReference),
        ..Default::default()
    }));
    assert_unsupported(&symbol, &notes);
    assert!(
        notes
            .iter()
            .any(|note| note.contains("回引或实际为其他装饰类")),
        "{notes:?}"
    );

    // 未闭合：模板槽是未知装饰类，体在该槽停止，其后的字段不消费。
    let (symbol, notes) = project_slot(
        &hash_line_slot(&HashLine {
            stroke,
            template: Some(Template::UnknownClass),
            ..Default::default()
        }),
        false,
    );
    assert_unsupported(&symbol, &notes);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("hash-line-partial:")),
        "{notes:?}"
    );
}

#[test]
fn hash_symbol_without_line_layers_stays_unsupported() {
    // 空槽。
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        stroke: None,
        ..Default::default()
    }));
    assert_unsupported(&symbol, &notes);
    // 点符号：没有线层可取颜色与线宽。
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        stroke: Some(Stroke::Marker),
        ..Default::default()
    }));
    assert_unsupported(&symbol, &notes);
    assert!(
        notes.iter().any(|note| note.contains("没有可投影的线层")),
        "{notes:?}"
    );
    // 非正刻线长度：Draw 不绘制。
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        width: 0.0,
        ..Default::default()
    }));
    assert_unsupported(&symbol, &notes);
}

#[test]
fn uneven_template_uses_average_interval_with_diagnostic() {
    // [[2,0],[1,1]]×1：刻线在 1 与 2.5（周期 4），平均间距 2，不等距。
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        template: Some(Template::Marks(1.0, vec![[2.0, 0.0], [1.0, 1.0]])),
        ..Default::default()
    }));
    let [SymbolLayer::HashLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单个哈希线层：{symbol:?}");
    };
    assert!(line.template_pattern);
    assert_eq!(line.interval, 2.0);
    assert_eq!(line.offset_along_line, 1.0);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("hash-line-pattern-unconverted:")),
        "{notes:?}"
    );
    let (output, doc) = output(vec![layer("pattern", symbol, notes)]);
    assert_code(&output, "hash-line-pattern-unconverted");
    let props = properties(&doc, "MarkerLine", 0);
    assert_mm(value(&props, "interval"), 2.0);
    assert_mm(value(&props, "offset_along_line"), 1.0);
}

#[test]
fn evenly_spaced_multi_element_template_has_no_diagnostic() {
    // [[1,0],[1,0]]×1：刻线在 0.5 与 1.5（周期 2），间距 1，等距。
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        template: Some(Template::Marks(1.0, vec![[1.0, 0.0], [1.0, 0.0]])),
        ..Default::default()
    }));
    let [SymbolLayer::HashLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单个哈希线层：{symbol:?}");
    };
    assert!(!line.template_pattern);
    assert_eq!(line.interval, 1.0);
    assert_eq!(line.offset_along_line, 0.5);
    assert!(notes.is_empty(), "{notes:?}");
    // 全零元素终止：其后的元素不产生刻线。
    let (symbol, _) = project(&hash_line_slot(&HashLine {
        template: Some(Template::Marks(
            1.0,
            vec![[1.0, 0.0], [0.0, 0.0], [3.0, 0.0]],
        )),
        ..Default::default()
    }));
    let [SymbolLayer::HashLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单个哈希线层：{symbol:?}");
    };
    assert_eq!((line.interval, line.offset_along_line), (1.0, 0.5));
}

#[test]
fn flip_and_miter_limit_are_diagnosed_as_partial() {
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        flip: 1,
        miter_limit: 2.0,
        ..Default::default()
    }));
    let [SymbolLayer::HashLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单个哈希线层：{symbol:?}");
    };
    assert!(line.flip);
    assert_eq!(line.miter_limit, Some(2.0));
    assert_eq!(
        notes
            .iter()
            .filter(|note| note.starts_with("hash-line-partial:"))
            .count(),
        2,
        "{notes:?}"
    );
    let (output, _) = output(vec![layer("flip", symbol, notes)]);
    assert_code(&output, "hash-line-partial");
    assert!(!diagnostic_codes(&output).contains(&"style-diagnostic"));
}

#[test]
fn non_solid_stroke_is_written_as_solid_with_diagnostic() {
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        stroke: Some(Stroke::SimpleLine {
            packed: RED,
            width: 0.5,
            style: 1,
        }),
        ..Default::default()
    }));
    let [SymbolLayer::HashLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单个哈希线层：{symbol:?}");
    };
    assert_eq!(line.strokes[0].width, 0.5);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("hash-line-stroke-partial:")),
        "{notes:?}"
    );
    let (output, doc) = output(vec![layer("dashed", symbol, notes)]);
    assert_code(&output, "hash-line-stroke-partial");
    let marker = properties(&doc, "SimpleMarker", 0);
    assert_eq!(value(&marker, "outline_style"), "solid");
    assert_mm(value(&marker, "outline_width"), 0.5);
    assert_eq!(value(&marker, "cap_style"), "flat");
    assert_eq!(value(&marker, "joinstyle"), "bevel");
}

#[test]
fn line_decoration_becomes_marker_line_after_ticks() {
    let (symbol, notes) = project(&hash_line_slot(&HashLine {
        decoration: Some(vec![0.0, 0.5, 1.0]),
        ..Default::default()
    }));
    let [
        SymbolLayer::HashLine(line),
        SymbolLayer::MarkerLine(markers),
    ] = symbol.layers.as_slice()
    else {
        panic!("应为哈希线加一个标记线层：{symbol:?}");
    };
    assert_eq!(line.line_decoration.len(), 1);
    assert_eq!(
        markers.placements,
        [
            MarkerLinePlacement::FirstVertex,
            MarkerLinePlacement::CentralPoint,
            MarkerLinePlacement::LastVertex
        ]
    );
    assert!(notes.is_empty(), "{notes:?}");
    let (output, doc) = output(vec![layer("decorated", symbol, notes)]);
    let first = properties(&doc, "MarkerLine", 0);
    let second = properties(&doc, "MarkerLine", 1);
    assert_mm(value(&first, "interval"), 2.0);
    assert_eq!(value(&first, "placements"), "Interval");
    assert_eq!(
        value(&second, "placements"),
        "FirstVertex|CentralPoint|LastVertex"
    );
    assert!(!diagnostic_codes(&output).contains(&"style-diagnostic"));
}

/// QGIS API 读回：层类型、子标记形状/角度/尺寸/颜色/线宽/端点样式、
/// interval/offset/offsetAlongLine 与渲染像素（45° 刻线方向、偏移侧、
/// 多元素模板的平均间距与首刻线位置）。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_hash_line -- --ignored --nocapture"]
fn qgis_api_reads_back_and_renders_hash_lines() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();

    // 刻线 45°、长 12 磅；模板 [[1,3]]×10 → 间距 40 磅、首刻线 5 磅；线装饰。
    let (ticks, _) = project(&hash_line_slot(&HashLine {
        angle: 45.0,
        width: 12.0,
        stroke: cartographic_stroke(RED, 1.0, 1, 0),
        template: Some(Template::Marks(10.0, vec![[1.0, 3.0]])),
        decoration: Some(vec![0.0]),
        ..Default::default()
    }));
    // 默认 Angle=90（垂直）与正 Offset 3 磅（线的左侧）；简单线刻线。
    let (vertical, vertical_notes) = project(&hash_line_slot(&HashLine {
        width: 4.0,
        offset: 3.0,
        template: Some(Template::Marks(20.0, vec![[1.0, 0.0]])),
        ..Default::default()
    }));
    // 不等距模板：按平均间距 20 磅近似，首刻线 10 磅。
    let (pattern, pattern_notes) = project(&hash_line_slot(&HashLine {
        width: 4.0,
        template: Some(Template::Marks(10.0, vec![[2.0, 0.0], [1.0, 1.0]])),
        ..Default::default()
    }));

    let output = qgis::to_qgs(
        &map(vec![
            layer("ticks", ticks, vec![]),
            layer("vertical", vertical, vertical_notes),
            layer("pattern", pattern, pattern_notes),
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
    Qgis,
    QgsApplication,
    QgsFeature,
    QgsGeometry,
    QgsMapRendererSequentialJob,
    QgsMapSettings,
    QgsProject,
    QgsUnitTypes,
    QgsVectorLayer,
)
from qgis.PyQt.QtCore import QSize, Qt
from qgis.PyQt.QtGui import QColor

PT = 25.4 / 72.0  # 磅 → 毫米
PX_PER_PT = 96 / 72.0  # 96 dpi 下每磅的像素数

app = QgsApplication([], False)
app.initQgis()
root = Path(sys.argv[1])
project = QgsProject.instance()
assert project.read(str(root / "project.qgs")), project.error()
by_name = {layer.name(): layer for layer in project.mapLayers().values()}
assert set(by_name) == {"ticks", "vertical", "pattern"}, list(by_name)


def render(layer):
    """东向线 (0 0)→(10 0)：范围外扩 1 后 480×480、96 dpi，每地图单位 40 px，
    线起点 x=40 px、线在 y=240 px。"""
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


def is_red(color):
    # 1 磅描边在 96 dpi 下约 1.33 px，落在像素边界时相邻两列各约 67% 覆盖，
    # 绿/蓝被白底冲淡到约 84，按「偏红」判定。
    return (
        color.alpha() > 0
        and color.red() > 150
        and color.red() - color.green() > 60
        and color.red() - color.blue() > 60
    )


def red_points(image):
    """线两侧带内、线起点之后的红色像素。线起点在 x=40 px；QGIS 4.4 实测
    标记位于 offsetAlongLine + k × interval（起点之前的位置不绘制、不取模），
    首刻线可能紧随起点，须从起点后开始扫描。"""
    return [
        (x, y)
        for y in range(200, 280)
        for x in range(41, 440)
        if is_red(image.pixelColor(x, y))
    ]


def x_runs(points):
    xs = sorted({x for x, _ in points})
    runs = []
    for x in xs:
        if not runs or x > runs[-1][-1] + 1:
            runs.append([x])
        else:
            runs[-1].append(x)
    return runs


def run_points(points, run):
    return [p for p in points if run[0] <= p[0] <= run[-1]]


def bbox(points):
    xs = [x for x, _ in points]
    ys = [y for _, y in points]
    return min(xs), max(xs), min(ys), max(ys)


ticks_layers = by_name["ticks"].renderer().symbol().symbolLayers()
assert [layer.layerType() for layer in ticks_layers] == ["MarkerLine", "MarkerLine"], [
    layer.layerType() for layer in ticks_layers
]
ticks = ticks_layers[0]
assert int(ticks.placements()) == int(Qgis.MarkerLinePlacement.Interval)
assert ticks.rotateSymbols() is True
assert ticks.intervalUnit() == QgsUnitTypes.RenderMillimeters
assert abs(ticks.interval() - 40 * PT) < 1e-6, ticks.interval()
assert ticks.offsetUnit() == QgsUnitTypes.RenderMillimeters and abs(ticks.offset()) < 1e-9
assert ticks.offsetAlongLineUnit() == QgsUnitTypes.RenderMillimeters
assert abs(ticks.offsetAlongLine() - 5 * PT) < 1e-6, ticks.offsetAlongLine()
sub = ticks.subSymbol()
assert sub is not None and sub.symbolLayerCount() == 1
marker = sub.symbolLayer(0)
assert marker.layerType() == "SimpleMarker" and marker.shape().name == "Line"
assert abs(marker.angle() - 45.0) < 1e-6, marker.angle()
assert marker.sizeUnit() == QgsUnitTypes.RenderMillimeters
assert abs(marker.size() - 12 * PT) < 1e-6, marker.size()
assert marker.strokeColor().name() == "#ff0000", marker.strokeColor().name()
assert marker.strokeWidthUnit() == QgsUnitTypes.RenderMillimeters
assert abs(marker.strokeWidth() - PT) < 1e-6, marker.strokeWidth()
assert marker.penCapStyle() == Qt.PenCapStyle.RoundCap, marker.penCapStyle()
assert marker.penJoinStyle() == Qt.PenJoinStyle.MiterJoin, marker.penJoinStyle()
deco = ticks_layers[1]
assert int(deco.placements()) == int(Qgis.MarkerLinePlacement.FirstVertex)
assert deco.subSymbol().symbolLayer(0).shape().name == "Circle"
points = red_points(render(by_name["ticks"]))
run = min(x_runs(points), key=lambda r: abs(sum(r) / len(r) - 240))
near = run_points(points, run)
x0, x1, y0, y1 = bbox(near)
width, height = x1 - x0 + 1, y1 - y0 + 1
# 45° 刻线：中心线长 12 磅 = 16 px，在两轴各约 11.3 px，加 1 磅描边。
assert 9 <= width <= 18 and 9 <= height <= 18 and abs(width - height) <= 4, (width, height)
# 屏幕上为 "/"（地图坐标自 x 轴逆时针 45°）：最左像素在最下方。
left = min(near, key=lambda p: (p[0], -p[1]))
right = max(near, key=lambda p: (p[0], p[1]))
assert left[1] > right[1] + 4, (left, right)
print("ticks:", marker.angle(), ticks.interval(), (x0, x1, y0, y1))

vertical_layers = by_name["vertical"].renderer().symbol().symbolLayers()
assert [layer.layerType() for layer in vertical_layers] == ["MarkerLine"]
vertical = vertical_layers[0]
assert vertical.offsetUnit() == QgsUnitTypes.RenderMillimeters
assert abs(vertical.offset() - (-3 * PT)) < 1e-6, vertical.offset()
assert abs(vertical.interval() - 20 * PT) < 1e-6, vertical.interval()
assert abs(vertical.offsetAlongLine() - 10 * PT) < 1e-6, vertical.offsetAlongLine()
marker = vertical.subSymbol().symbolLayer(0)
assert marker.shape().name == "Line" and abs(marker.angle()) < 1e-9
assert abs(marker.size() - 4 * PT) < 1e-6, marker.size()
assert marker.penCapStyle() == Qt.PenCapStyle.FlatCap, marker.penCapStyle()
assert marker.penJoinStyle() == Qt.PenJoinStyle.BevelJoin, marker.penJoinStyle()
points = red_points(render(by_name["vertical"]))
runs = x_runs(points)
first = run_points(points, runs[0])
x0, x1, y0, y1 = bbox(first)
# 刻线 4 磅 ≈ 5.3 px、竖直；ArcMap 正 Offset 3 磅 = 4 px 在东向线的左侧
# （北侧 = 屏幕上方），QGIS 写出负偏移。
assert x1 - x0 <= 3, (x0, x1)
assert y1 < 240 and abs((y0 + y1) / 2 - 236) <= 1.5, (y0, y1)
print("vertical:", vertical.offset(), (x0, x1, y0, y1))

pattern_layers = by_name["pattern"].renderer().symbol().symbolLayers()
assert [layer.layerType() for layer in pattern_layers] == ["MarkerLine"]
pattern = pattern_layers[0]
assert abs(pattern.interval() - 20 * PT) < 1e-6, pattern.interval()
assert abs(pattern.offsetAlongLine() - 10 * PT) < 1e-6, pattern.offsetAlongLine()
points = red_points(render(by_name["pattern"]))
centers = [sum(run) / len(run) for run in x_runs(points)]
# 首刻线在线起点后 10 磅 = 13.3 px，其后每 20 磅 = 26.7 px。
assert abs(centers[0] - (40 + 10 * PX_PER_PT)) <= 2, centers
assert abs(centers[1] - centers[0] - 20 * PX_PER_PT) <= 1.5, centers
assert abs(centers[2] - centers[1] - 20 * PX_PER_PT) <= 1.5, centers
assert 14 <= len(centers) <= 16, centers
print("pattern:", pattern.interval(), pattern.offsetAlongLine(), centers[:4], len(centers))
"##;
