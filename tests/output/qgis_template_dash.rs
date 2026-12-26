//! 制图线刻线模板（`ITemplate`）到 QGIS `SimpleLine` 自定义虚线的映射。
//! 合成流经真实读取器投影为模型，再由 `to_qgs` 写出 `customdash`，并用
//! QGIS 4.4 API 读回属性与渲染像素。
//!
//! 仓库样本与 10.1 介质模板没有刻线模板实例；这里只有合成流与 API 读回，
//! 未在 ArcMap 10.1 / QGIS 界面目视验证。

use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, MAX_SYMBOL_NESTING_DEPTH, TEMPLATE_CLASS_ID,
    read_symbol_slot_full_10_1,
};
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::project_symbol;
use roxmltree::Document;
use std::path::Path;

const RED: u32 = 0x0000_00ff;
const TEMPLATE_CODE: &str = "cartographic-line-template-unconverted";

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

/// CartographicLineSymbol 槽（版本 1）：Cap=圆、Join=斜接、宽 1.5、Flip=0、
/// Offset=0、颜色、模板槽、空线装饰槽、ROP2、MapLevel、DecorationOnTop=1、
/// LineStartOffset=2.5、MiterLimit=1.5。
fn cartographic_line_slot(key: u32, template: Option<Vec<u8>>) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes()); // Cap
    bytes.extend(0_i32.to_le_bytes()); // Join
    bytes.extend(1.5_f64.to_le_bytes()); // Width
    bytes.push(0); // Flip
    bytes.extend(0.0_f64.to_le_bytes()); // Offset
    bytes.extend(rgb_color_slot(key + 1, RED));
    match template {
        Some(template) => bytes.extend_from_slice(&template),
        None => push_null(&mut bytes),
    }
    push_null(&mut bytes); // ILineDecoration
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.push(1); // DecorationOnTop
    bytes.extend(2.5_f64.to_le_bytes()); // LineStartOffset
    bytes.extend(1.5_f64.to_le_bytes()); // MiterLimit
    bytes
}

/// `pre_registered` 中的键在读取前登记，使流中同键的对象头被分类为回引。
fn project_with_table(bytes: &[u8], pre_registered: &[u32]) -> (Symbol, Vec<String>, usize) {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    for key in pre_registered {
        table.register(*key);
    }
    let slot =
        read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, MAX_SYMBOL_NESTING_DEPTH)
            .unwrap();
    let consumed = reader.position();
    let mut notes = Vec::new();
    let symbol = project_symbol(&slot, &mut notes).expect("应投影出符号");
    (symbol, notes, consumed)
}

fn project(bytes: &[u8]) -> (Symbol, Vec<String>) {
    let (symbol, notes, consumed) = project_with_table(bytes, &[]);
    assert_eq!(consumed, bytes.len(), "合成流应完整消费");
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
        name: Some("template-dash".into()),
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
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, value)| *value)
        .unwrap_or_else(|| panic!("缺少属性 {key}"))
}

fn diagnostic_codes(output: &qgis::QgsOutput) -> Vec<&'static str> {
    output.diagnostics.iter().map(|d| d.code).collect()
}

fn prop<'a>(props: &'a [(String, String)], key: &str) -> &'a str {
    props
        .iter()
        .find(|(candidate, _)| candidate == key)
        .map(|(_, value)| value.as_str())
        .unwrap_or_else(|| panic!("缺少属性 {key}"))
}

fn assert_code(output: &qgis::QgsOutput, code: &str) {
    assert!(
        diagnostic_codes(output).contains(&code),
        "缺少诊断 {code}：{:?}",
        diagnostic_codes(output)
    );
}

fn assert_no_code(output: &qgis::QgsOutput, code: &str) {
    assert!(
        !diagnostic_codes(output).contains(&code),
        "不应有诊断 {code}：{:?}",
        diagnostic_codes(output)
    );
}

fn template_notes(notes: &[String]) -> Vec<&str> {
    notes
        .iter()
        .filter(|note| note.starts_with(&format!("{TEMPLATE_CODE}:")))
        .map(String::as_str)
        .collect()
}

fn cartographic_line(symbol: &Symbol) -> &CartographicLineSymbol {
    let [SymbolLayer::CartographicLine(line)] = symbol.layers.as_slice() else {
        panic!("应为单层制图线：{symbol:?}")
    };
    line
}

/// 写出单个制图线并返回其 SimpleLine 属性表。
fn simple_line_properties(symbol: Symbol, notes: Vec<String>) -> Vec<(String, String)> {
    let (_, doc) = output(vec![layer("line", symbol, notes)]);
    properties(&doc, "SimpleLine", 0)
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.to_owned()))
        .collect()
}

#[test]
fn multi_element_template_writes_every_mark_and_gap_in_points() {
    // Interval=10，两个图案元素：(10, 4) 与 (6, 3)。
    let (symbol, notes) = project(&cartographic_line_slot(
        100,
        Some(template_slot(200, 10.0, &[[1.0, 0.4], [0.6, 0.3]])),
    ));
    assert!(template_notes(&notes).is_empty(), "{notes:?}");
    let props = simple_line_properties(symbol, notes);
    assert_eq!(prop(&props, "customdash"), "10;4;6;3");
    assert_eq!(prop(&props, "customdash_unit"), "Point");
    assert_eq!(prop(&props, "use_custom_dash"), "1");
    assert_eq!(prop(&props, "line_style"), "solid");
    assert_eq!(prop(&props, "capstyle"), "round");
    assert_eq!(prop(&props, "joinstyle"), "miter");
}

#[test]
fn three_element_template_round_trips_through_xml() {
    let (symbol, notes) = project(&cartographic_line_slot(
        110,
        Some(template_slot(
            210,
            8.0,
            &[[1.0, 1.0], [0.5, 0.5], [0.25, 0.25]],
        )),
    ));
    let line = cartographic_line(&symbol);
    assert_eq!(
        line.template
            .as_ref()
            .and_then(LineTemplate::segment_lengths),
        Some(vec![8.0, 8.0, 4.0, 4.0, 2.0, 2.0])
    );
    let props = simple_line_properties(symbol, notes);
    assert_eq!(prop(&props, "customdash"), "8;8;4;4;2;2");
    assert_eq!(prop(&props, "customdash_unit"), "Point");
    assert_eq!(prop(&props, "use_custom_dash"), "1");
}

#[test]
fn non_positive_or_non_finite_interval_keeps_the_solid_line() {
    for interval in [0.0, -5.0, f64::NAN] {
        let (symbol, notes) = project(&cartographic_line_slot(
            120,
            Some(template_slot(220, interval, &[[1.0, 1.0]])),
        ));
        let [note] = template_notes(&notes)[..] else {
            panic!("Interval={interval} 应有一条模板诊断：{notes:?}")
        };
        assert!(note.contains("不是正的有限数"), "{note}");
        let (written, doc) = output(vec![layer("line", symbol, notes)]);
        let props = properties(&doc, "SimpleLine", 0);
        assert_eq!(value(&props, "customdash"), "5;2");
        assert_eq!(value(&props, "customdash_unit"), "MM");
        assert_eq!(value(&props, "use_custom_dash"), "0");
        assert_eq!(value(&props, "line_style"), "solid");
        assert_code(&written, TEMPLATE_CODE);
    }
}

#[test]
fn zero_or_negative_mark_and_gap_keep_the_solid_line() {
    let cases: &[(&[[f64; 2]], &str)] = &[
        (&[], "没有图案元素"),
        (&[[0.0, 1.0]], "第 1 个图案元素"),
        (&[[1.0, 0.0]], "第 1 个图案元素"),
        (&[[1.0, 0.4], [-1.0, 0.3]], "第 2 个图案元素"),
        (&[[1.0, 0.4], [0.6, f64::INFINITY]], "第 2 个图案元素"),
    ];
    for (marks, expected) in cases {
        let (symbol, notes) = project(&cartographic_line_slot(
            130,
            Some(template_slot(230, 10.0, marks)),
        ));
        let [note] = template_notes(&notes)[..] else {
            panic!("marks={marks:?} 应有一条模板诊断：{notes:?}")
        };
        assert!(note.contains(expected), "{note} 应包含 {expected}");
        assert!(note.contains("未写出自定义虚线"), "{note}");
        let (written, doc) = output(vec![layer("line", symbol, notes)]);
        let props = properties(&doc, "SimpleLine", 0);
        assert_eq!(value(&props, "customdash"), "5;2");
        assert_eq!(value(&props, "customdash_unit"), "MM");
        assert_eq!(value(&props, "use_custom_dash"), "0");
        assert_code(&written, TEMPLATE_CODE);
        assert_no_code(&written, "style-diagnostic");
    }
}

#[test]
fn back_reference_and_stopped_template_slots_report_diagnostics() {
    // 模板槽键已见：回引条目无对象体，模板无法恢复。
    let bytes = cartographic_line_slot(
        140,
        Some({
            let mut entry = Vec::new();
            push_entry(&mut entry, &TEMPLATE_CLASS_ID, 240);
            entry
        }),
    );
    let (symbol, notes, consumed) = project_with_table(&bytes, &[240]);
    assert_eq!(consumed, bytes.len());
    assert!(
        template_notes(&notes)
            .iter()
            .any(|note| note.contains("回引")),
        "{notes:?}"
    );
    let (written, doc) = output(vec![layer("back", symbol, notes)]);
    assert_eq!(
        value(&properties(&doc, "SimpleLine", 0), "use_custom_dash"),
        "0"
    );
    assert_code(&written, TEMPLATE_CODE);

    // 模板槽是未知实现类：体在该槽处停止，模板未读取。
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, 150);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes()); // Cap
    bytes.extend(0_i32.to_le_bytes()); // Join
    bytes.extend(1.5_f64.to_le_bytes()); // Width
    bytes.push(0); // Flip
    bytes.extend(0.0_f64.to_le_bytes()); // Offset
    bytes.extend(rgb_color_slot(151, RED));
    let slot_offset = bytes.len();
    push_entry(&mut bytes, &[0xd1; 16], 250); // 未知模板实现类
    bytes.extend([0_u8; 8]);
    let (symbol, notes, consumed) = project_with_table(&bytes, &[]);
    // 游标回退到模板槽起点：未知类条目及其后的尾段都未消费。
    assert_eq!(consumed, slot_offset);
    assert!(
        template_notes(&notes)
            .iter()
            .any(|note| note.contains("未闭合")),
        "{notes:?}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("cartographic-line-partial:")),
        "{notes:?}"
    );
    let (written, doc) = output(vec![layer("stopped", symbol, notes)]);
    assert_eq!(
        value(&properties(&doc, "SimpleLine", 0), "use_custom_dash"),
        "0"
    );
    assert_code(&written, TEMPLATE_CODE);
    assert_code(&written, "cartographic-line-partial");
}

/// QGIS API 读回：多元素模板的 customdash 值/单位/开关、按元素循环的渲染
/// 像素，以及 Interval 非正时保持实线。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_template_dash -- --ignored --nocapture"]
fn qgis_api_reads_back_and_renders_template_dash() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    // 颜色槽占用 key+1，模板键须避开（同键会被分类为回引）。
    let (pattern, _) = project(&cartographic_line_slot(
        10,
        Some(template_slot(12, 10.0, &[[1.0, 0.4], [0.6, 0.3]])),
    ));
    let (zero, zero_notes) = project(&cartographic_line_slot(
        20,
        Some(template_slot(22, 0.0, &[[1.0, 1.0]])),
    ));
    let (written, doc) = output(vec![
        layer("pattern", pattern, vec![]),
        layer("zero", zero, zero_notes),
    ]);
    assert_eq!(
        value(&properties(&doc, "SimpleLine", 0), "customdash"),
        "10;4;6;3"
    );
    assert_eq!(
        value(&properties(&doc, "SimpleLine", 1), "customdash"),
        "5;2"
    );
    std::fs::write(temp.path().join("project.qgs"), &written.xml).unwrap();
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
    QgsRectangle,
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
assert set(by_name) == {"pattern", "zero"}, list(by_name)


def is_red(color):
    return color.alpha() > 0 and color.red() > 200 and color.green() < 80 and color.blue() < 80


def render(layer):
    # 20 个地图单位长的水平线，范围 22×22 单位对应 480 px：约 21.8 px/单位。
    memory = QgsVectorLayer("LineString?crs=EPSG:4326", "probe", "memory")
    feature = QgsFeature(memory.fields())
    feature.setGeometry(QgsGeometry.fromWkt("LineString(0 0, 20 0)"))
    memory.dataProvider().addFeature(feature)
    memory.setRenderer(layer.renderer().clone())
    settings = QgsMapSettings()
    settings.setLayers([memory])
    settings.setExtent(QgsRectangle(-1.0, -11.0, 21.0, 11.0))
    settings.setOutputSize(QSize(480, 480))
    settings.setOutputDpi(96)
    settings.setBackgroundColor(QColor("white"))
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    return job.renderedImage()


def runs(image):
    """中线附近的 (像素数, 是否着色) 游程。"""
    xs = [any(is_red(image.pixelColor(x, y)) for y in range(225, 255)) for x in range(480)]
    result = []
    for x, on in enumerate(xs):
        if not result or result[-1][1] != on:
            result.append([1, on])
        else:
            result[-1][0] += 1
    return [(count, on) for count, on in result]


pattern = by_name["pattern"].renderer().symbol().symbolLayer(0)
assert pattern.layerType() == "SimpleLine", pattern.layerType()
assert pattern.useCustomDashPattern() is True, pattern.useCustomDashPattern()
vector = [round(v, 6) for v in pattern.customDashVector()]
assert vector == [10.0, 4.0, 6.0, 3.0], vector
assert pattern.customDashPatternUnit() == QgsUnitTypes.RenderPoints, pattern.customDashPatternUnit()
assert pattern.penStyle().name == "SolidLine", pattern.penStyle().name
print("pattern:", vector, pattern.customDashPatternUnit())

# 96 dpi 下 1 pt = 4/3 px：实段 10 pt≈13.3 px、空段 4 pt≈5.3 px、实段 6 pt=8 px、
# 空段 3 pt=4 px，周期 23 pt≈30.7 px。Cap=圆头把每个实段两端各延长约半个线宽
# （1.5 pt≈2 px），实段比标称长、空段比标称短；两个图案元素按序循环。
pattern_runs = runs(render(by_name["pattern"]))
assert pattern_runs[0][1] is False and pattern_runs[-1][1] is False, pattern_runs
body = pattern_runs[1:-1]  # 去掉首尾的白边
full_cycles = len(body) // 4
assert full_cycles >= 10, pattern_runs
for start in range(0, full_cycles * 4, 4):
    cycle = body[start:start + 4]
    assert [on for _, on in cycle] == [True, False, True, False], cycle
    lengths = [count for count, _ in cycle]
    # 实段 10 pt（含圆头）≈15 px、空段 4 pt（去圆头）≈3 px、实段 6 pt≈10 px、空段 3 pt≈2 px。
    assert 12 <= lengths[0] <= 17, lengths
    assert 2 <= lengths[1] <= 7, lengths
    assert 7 <= lengths[2] <= 11, lengths
    assert 1 <= lengths[3] <= 6, lengths
    assert lengths[0] > lengths[2], lengths
    assert abs(sum(lengths) - 30.7) <= 3.0, lengths
print("pattern cycles:", full_cycles, body[:8], body[-5:])

zero = by_name["zero"].renderer().symbol().symbolLayer(0)
assert zero.layerType() == "SimpleLine", zero.layerType()
assert zero.useCustomDashPattern() is False, zero.useCustomDashPattern()
assert [round(v, 6) for v in zero.customDashVector()] == [5.0, 2.0], zero.customDashVector()
assert zero.customDashPatternUnit() == QgsUnitTypes.RenderMillimeters, zero.customDashPatternUnit()
zero_runs = runs(render(by_name["zero"]))
zero_painted = [count for count, on in zero_runs if on]
assert len(zero_painted) == 1, zero_runs
assert zero_painted[0] > 400, zero_runs
print("zero runs:", zero_runs)
"##;
