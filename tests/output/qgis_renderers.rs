//! 渲染器 XML 的构造契约测试；不代表 MXD 格式或 QGIS 目视检查已验证。

use mxd2qgz::model::{
    Color, FillSymbol, LineSymbol, MarkerSymbol, Renderer, Symbol, SymbolClass, SymbolLayer,
};
use mxd2qgz::output::qgis_renderers::{
    categorized_renderer_xml, categorized_renderer_xml_with_diagnostics, graduated_renderer_xml,
    renderer_xml,
};
use roxmltree::Document;
use std::path::{Path, PathBuf};
use std::process::Command;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb {
        r,
        g,
        b,
        alpha: 255,
    }
}

fn marker(r: u8, g: u8, b: u8) -> Symbol {
    Symbol {
        layers: vec![SymbolLayer::Marker(MarkerSymbol {
            color: rgb(r, g, b),
            size: 3.,
            style: 0,
            angle: 0.,
            x_offset: 0.,
            y_offset: 0.,
            outline_width: None,
            outline_color: None,
        })],
    }
}

fn line(r: u8, g: u8, b: u8) -> Symbol {
    Symbol {
        layers: vec![SymbolLayer::Line(LineSymbol {
            color: rgb(r, g, b),
            width: 1.,
            style: 0,
        })],
    }
}

fn fill(r: u8, g: u8, b: u8) -> Symbol {
    Symbol {
        layers: vec![SymbolLayer::Fill(FillSymbol {
            color: rgb(r, g, b),
            style: 0,
            outline: None,
        })],
    }
}

fn class(value: &str, label: &str, symbol: Symbol) -> SymbolClass {
    SymbolClass {
        value: value.into(),
        label: label.into(),
        symbol,
    }
}

fn renderers() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis")
}

/// 把渲染器 XML 嵌入最小 QGS 的 maplayer，供 QGIS API 读回。
///
/// `fields` 非空时用内存图层（仅能读回属性）；为空时用仓库的 `points.shp`
/// （`value` 字段，两个要素值 0、1），可以真实渲染。
fn minimal_qgs(renderer: &str, fields: &str, layer_id: &str) -> String {
    let crs = std::fs::read_to_string(renderers().join("epsg4326.xml")).unwrap();
    let datasource = if fields.is_empty() {
        renderers().join("data/points.shp").display().to_string()
    } else {
        format!("Point?crs=EPSG:4326{}", fields.replace('&', "&amp;"))
    };
    let provider = if fields.is_empty() { "ogr" } else { "memory" };
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<qgis version="4.4.0-Auckland">
  <projectCrs>{crs}</projectCrs>
  <layer-tree-group/>
  <projectlayers>
    <maplayer type="vector" geometry="Point" labelsEnabled="0">
      <id>{layer_id}</id>
      <datasource>{datasource}</datasource>
      <layername>renderer</layername>
      <srs>{crs}</srs>
      <provider encoding="UTF-8">{provider}</provider>
      {renderer}
    </maplayer>
  </projectlayers>
  <layerorder><id>{layer_id}</id></layerorder>
</qgis>
"#
    )
}

#[test]
fn categorized_single_field_matches_qgis_structure() {
    let xml = categorized_renderer_xml(
        &["类型".to_string()],
        ",",
        None,
        &[
            class("甲", "甲 标签", marker(255, 0, 0)),
            class("乙", "乙 标签", marker(0, 255, 0)),
        ],
    )
    .unwrap();
    let doc = Document::parse(&xml).unwrap();
    let root = doc.root_element();
    assert_eq!(root.attribute("type"), Some("categorizedSymbol"));
    assert_eq!(root.attribute("attr"), Some("\"类型\""));
    let categories: Vec<_> = root
        .descendants()
        .filter(|n| n.has_tag_name("category"))
        .collect();
    assert_eq!(categories.len(), 2);
    assert_eq!(categories[0].attribute("symbol"), Some("0"));
    assert_eq!(categories[0].attribute("value"), Some("甲"));
    assert_eq!(categories[0].attribute("label"), Some("甲 标签"));
    assert_eq!(categories[0].attribute("render"), Some("true"));
    let symbols: Vec<_> = root
        .children()
        .find(|n| n.has_tag_name("symbols"))
        .unwrap()
        .children()
        .filter(|n| n.is_element())
        .collect();
    assert_eq!(symbols.len(), 2);
    assert_eq!(symbols[0].attribute("name"), Some("0"));
    assert_eq!(symbols[0].attribute("type"), Some("marker"));
    // 未指定默认符号时用第一类符号，放在连字符的 source-symbol 元素中。
    let source = root
        .children()
        .find(|n| n.has_tag_name("source-symbol"))
        .expect("source-symbol");
    let source_symbol = source
        .children()
        .find(|n| n.has_tag_name("symbol"))
        .unwrap();
    assert_eq!(source_symbol.attribute("name"), Some("0"));
    assert!(!root.children().any(|n| n.has_tag_name("sourceSymbol")));
    println!("{xml}");
}

#[test]
fn categorized_default_symbol_becomes_null_fallback_category() {
    // 源有「其他值」符号时，写成 QGIS 的 NULL 兜底类别；未匹配要素才会被绘制。
    let xml = categorized_renderer_xml(
        &["k".to_string()],
        ",",
        Some(&marker(9, 9, 9)),
        &[class("x", "X", marker(255, 0, 0))],
    )
    .unwrap();
    let doc = Document::parse(&xml).unwrap();
    let categories: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("category"))
        .collect();
    assert_eq!(categories.len(), 2);
    assert_eq!(categories[0].attribute("value"), Some("x"));
    assert_eq!(categories[1].attribute("value"), Some("NULL"));
    assert_eq!(categories[1].attribute("type"), Some("NULL"));
    assert_eq!(categories[1].attribute("symbol"), Some("1"));
    let symbol_names: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("symbol"))
        .map(|n| n.attribute("name").unwrap())
        .collect();
    // 两个类符号 + 一个 source-symbol。
    assert_eq!(symbol_names, ["0", "1", "0"]);
}

#[test]
fn categorized_without_default_does_not_add_fallback() {
    // 没有默认符号时不追加兜底类别：未匹配要素不绘制，与 ArcMap 一致。
    let xml = categorized_renderer_xml(
        &["k".to_string()],
        ",",
        None,
        &[class("x", "X", marker(255, 0, 0))],
    )
    .unwrap();
    let doc = Document::parse(&xml).unwrap();
    let categories: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("category"))
        .collect();
    assert_eq!(categories.len(), 1);
    assert_eq!(categories[0].attribute("value"), Some("x"));
}

#[test]
fn categorized_two_fields_uses_concat_with_escaped_names_and_values() {
    let xml = categorized_renderer_xml(
        &["a<b".to_string(), "c&d".to_string()],
        "-",
        Some(&marker(9, 9, 9)),
        &[class("x\"y", "标 <签> 'q'", marker(255, 0, 0))],
    )
    .unwrap();
    let doc = Document::parse(&xml).unwrap();
    let root = doc.root_element();
    // 字段名经 XML 转义后仍是 QGIS 表达式文本。
    assert_eq!(
        root.attribute("attr"),
        Some("concat(\"a<b\", '-', \"c&d\")")
    );
    let category = root
        .descendants()
        .find(|n| n.has_tag_name("category"))
        .unwrap();
    assert_eq!(category.attribute("value"), Some("x\"y"));
    assert_eq!(category.attribute("label"), Some("标 <签> 'q'"));
    // 指定默认符号时它既写入兜底类别，也写入 source-symbol。
    let categories: Vec<_> = root
        .descendants()
        .filter(|n| n.has_tag_name("category"))
        .collect();
    assert_eq!(categories.len(), 2);
    assert_eq!(categories[1].attribute("type"), Some("NULL"));
    let source = root
        .children()
        .find(|n| n.has_tag_name("source-symbol"))
        .unwrap();
    let color = source
        .descendants()
        .find(|n| n.has_tag_name("Option") && n.attribute("name") == Some("color"))
        .expect("source symbol color");
    assert!(
        color
            .attribute("value")
            .is_some_and(|value| value.starts_with("9,9,9,")),
        "{color:?}"
    );
    println!("{xml}");
}

#[test]
fn graduated_three_ranges_share_boundaries_and_start_at_negative_infinity() {
    let xml = graduated_renderer_xml(
        "值",
        &[10., 20., 30.],
        &[marker(255, 0, 0), marker(0, 255, 0), marker(0, 0, 255)],
    )
    .unwrap();
    let doc = Document::parse(&xml).unwrap();
    let root = doc.root_element();
    assert_eq!(root.attribute("type"), Some("graduatedSymbol"));
    assert_eq!(root.attribute("attr"), Some("\"值\""));
    let ranges: Vec<_> = root
        .descendants()
        .filter(|n| n.has_tag_name("range"))
        .collect();
    assert_eq!(ranges.len(), 3);
    let bounds: Vec<_> = ranges
        .iter()
        .map(|r| {
            (
                r.attribute("lower").unwrap().to_string(),
                r.attribute("upper").unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        bounds,
        [
            ("-inf".to_string(), "10.000000000000000".to_string()),
            (
                "10.000000000000000".to_string(),
                "20.000000000000000".to_string()
            ),
            (
                "20.000000000000000".to_string(),
                "30.000000000000000".to_string()
            ),
        ]
    );
    assert_eq!(ranges[0].attribute("label"), Some("<= 10.000000000000000"));
    assert_eq!(ranges[2].attribute("symbol"), Some("2"));
    let symbols = root
        .children()
        .find(|n| n.has_tag_name("symbols"))
        .unwrap()
        .children()
        .filter(|n| n.is_element())
        .count();
    assert_eq!(symbols, 3);
}

#[test]
fn graduated_length_mismatch_is_an_error() {
    let error = graduated_renderer_xml("v", &[1., 2.], &[marker(1, 2, 3)]).unwrap_err();
    assert_eq!(error.len(), 1);
    assert!(error[0].starts_with("length-mismatch:"), "{error:?}");
}

#[test]
fn unsafe_field_names_are_rejected_for_both_renderer_kinds() {
    for bad in ["a\"b", "a]b", "a[b", "a\\b", "a\nb", ""] {
        let categorized = categorized_renderer_xml(
            &[bad.to_string()],
            ",",
            None,
            &[class("x", "X", marker(1, 2, 3))],
        )
        .unwrap_err();
        assert_eq!(categorized.len(), 1);
        assert!(
            categorized[0].starts_with("unsafe-field-name:"),
            "{categorized:?}"
        );

        let graduated = graduated_renderer_xml(bad, &[1.], &[marker(1, 2, 3)]).unwrap_err();
        assert_eq!(graduated.len(), 1);
        assert!(
            graduated[0].starts_with("unsafe-field-name:"),
            "{graduated:?}"
        );
    }
}

#[test]
fn mixed_symbol_dimensions_skip_other_classes_with_diagnostic() {
    let result = categorized_renderer_xml_with_diagnostics(
        &["k".to_string()],
        ",",
        None,
        &[
            class("点", "点", marker(255, 0, 0)),
            class("线", "线", line(0, 255, 0)),
            class("面", "面", fill(0, 0, 255)),
            class("点2", "点2", marker(1, 2, 3)),
        ],
    )
    .unwrap();
    let doc = Document::parse(&result.xml).unwrap();
    let categories: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("category"))
        .collect();
    assert_eq!(categories.len(), 2);
    assert_eq!(categories[0].attribute("value"), Some("点"));
    assert_eq!(categories[1].attribute("value"), Some("点2"));
    // 保留类按写出顺序重新编号，symbol 引用保持一致。
    assert_eq!(categories[1].attribute("symbol"), Some("1"));
    let symbol_names: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("symbol"))
        .map(|n| n.attribute("name").unwrap())
        .collect();
    assert_eq!(symbol_names, ["0", "1", "0"]);
    assert_eq!(result.diagnostics.len(), 1);
    assert!(
        result.diagnostics[0].starts_with("mixed-symbol-dimensions:"),
        "{:?}",
        result.diagnostics
    );
    assert!(result.diagnostics[0].contains("\"线\""));
    assert!(result.diagnostics[0].contains("\"面\""));
}

#[test]
fn empty_classes_and_fields_are_errors() {
    let error = categorized_renderer_xml(&["a".to_string()], ",", None, &[]).unwrap_err();
    assert!(error[0].starts_with("no-classes:"), "{error:?}");
    let error =
        categorized_renderer_xml(&[], ",", None, &[class("x", "X", marker(1, 2, 3))]).unwrap_err();
    assert!(error[0].starts_with("no-fields:"), "{error:?}");
    let error = graduated_renderer_xml("v", &[], &[]).unwrap_err();
    assert!(error[0].starts_with("no-ranges:"), "{error:?}");
}

#[test]
fn xml_special_characters_are_escaped_in_attributes() {
    let xml = categorized_renderer_xml(
        &["a<b&c".to_string()],
        "'",
        None,
        &[class("v\"1<2>&'\n", "L\t\r\"'", marker(1, 2, 3))],
    )
    .unwrap();
    let doc = Document::parse(&xml).unwrap();
    let category = doc
        .descendants()
        .find(|n| n.has_tag_name("category"))
        .unwrap();
    assert_eq!(category.attribute("value"), Some("v\"1<2>&'\n"));
    assert_eq!(category.attribute("label"), Some("L\t\r\"'"));
    assert!(xml.contains("&quot;") && xml.contains("&lt;") && xml.contains("&amp;"));
    assert!(xml.contains("&#10;") && xml.contains("&#9;") && xml.contains("&#13;"));
}

#[test]
fn renderer_xml_dispatches_by_variant() {
    let single = renderer_xml(&Renderer::SingleSymbol {
        symbol: marker(1, 2, 3),
    })
    .unwrap();
    assert!(single.contains("singleSymbol"));

    let categorized = renderer_xml(&Renderer::UniqueValues {
        fields: vec!["k".into()],
        delimiter: "-".into(),
        default: None,
        classes: vec![class("x", "X", marker(1, 2, 3))],
    })
    .unwrap();
    assert!(categorized.contains("categorizedSymbol"));

    let graduated = renderer_xml(&Renderer::ClassBreaks {
        field: "v".into(),
        breaks: vec![1., 2.],
        symbols: vec![marker(1, 2, 3), marker(4, 5, 6)],
    })
    .unwrap();
    assert!(graduated.contains("graduatedSymbol"));
}

/// QGIS API 读回核对：类型、类别数、range 数与边界。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test qgis_renderers qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_constructed_renderers() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let categorized = renderer_xml(&Renderer::UniqueValues {
        fields: vec!["a".into(), "b".into()],
        delimiter: ",".into(),
        default: Some(marker(9, 9, 9)),
        classes: vec![
            class("x,y", "XY", marker(255, 0, 0)),
            class("甲,乙", "甲乙 & <乙>", marker(0, 255, 0)),
        ],
    })
    .unwrap();
    let graduated = renderer_xml(&Renderer::ClassBreaks {
        field: "v".into(),
        breaks: vec![10., 20., 30.],
        symbols: vec![marker(255, 0, 0), marker(0, 255, 0), marker(0, 0, 255)],
    })
    .unwrap();
    let single = renderer_xml(&Renderer::SingleSymbol {
        symbol: marker(1, 2, 3),
    })
    .unwrap();
    std::fs::write(
        temp.path().join("categorized.qgs"),
        minimal_qgs(&categorized, "&field=a:string&field=b:string", "cat"),
    )
    .unwrap();
    std::fs::write(
        temp.path().join("graduated.qgs"),
        minimal_qgs(&graduated, "&field=v:double", "grad"),
    )
    .unwrap();
    std::fs::write(
        temp.path().join("single.qgs"),
        minimal_qgs(&single, "", "single"),
    )
    .unwrap();
    // 用 points.shp 的 value 字段真实渲染，核对分类与分级的匹配语义。
    let categorized_value = renderer_xml(&Renderer::UniqueValues {
        fields: vec!["value".into()],
        delimiter: ",".into(),
        default: Some(marker(9, 9, 9)),
        classes: vec![class("1", "一", marker(0, 255, 0))],
    })
    .unwrap();
    let graduated_value = renderer_xml(&Renderer::ClassBreaks {
        field: "value".into(),
        breaks: vec![0.5, 1.5],
        symbols: vec![marker(255, 0, 0), marker(0, 255, 0)],
    })
    .unwrap();
    std::fs::write(
        temp.path().join("categorized_value.qgs"),
        minimal_qgs(&categorized_value, "", "cat_value"),
    )
    .unwrap();
    std::fs::write(
        temp.path().join("graduated_value.qgs"),
        minimal_qgs(&graduated_value, "", "grad_value"),
    )
    .unwrap();
    // 调试时可用；正式运行不依赖。
    let _ = std::fs::create_dir_all("temp/renderer-probe/last-run");
    let _ = std::fs::copy(
        temp.path().join("categorized_value.qgs"),
        "temp/renderer-probe/last-run/categorized_value.qgs",
    );
    let _ = std::fs::copy(
        temp.path().join("graduated_value.qgs"),
        "temp/renderer-probe/last-run/graduated_value.qgs",
    );
    let script = temp.path().join("verify_renderers.py");
    std::fs::write(&script, VERIFY_SCRIPT).unwrap();
    let result = Command::new("/usr/bin/python3")
        .arg(&script)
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

const VERIFY_SCRIPT: &str = r##"'''API 读回与渲染核对；这不是在 QGIS 中目视检查。

同一进程加载多个 QgsProject 会触发 QGIS 4.4 的崩溃，渲染检查各自放到子进程。
'''
import os
import subprocess
import sys
import ast
from pathlib import Path
from qgis.core import Qgis, QgsApplication, QgsProject
from qgis.core import QgsMapSettings, QgsMapRendererSequentialJob, QgsCoordinateReferenceSystem, QgsRectangle
from qgis.PyQt.QtCore import QSize
from qgis.PyQt.QtGui import QColor

app = QgsApplication([], False)
app.initQgis()
root = Path(sys.argv[1])

if len(sys.argv) > 2:
    # 子进程：渲染一个点并打印主要非背景色。
    name, x, y = sys.argv[2], float(sys.argv[3]), float(sys.argv[4])
    project = QgsProject()
    assert project.read(str(root / name)), project.error()
    layer = list(project.mapLayers().values())[0]
    settings = QgsMapSettings()
    settings.setLayers([layer])
    settings.setDestinationCrs(QgsCoordinateReferenceSystem("EPSG:4326"))
    settings.setExtent(QgsRectangle(x - 0.2, y - 0.2, x + 0.2, y + 0.2))
    settings.setOutputSize(QSize(100, 100))
    settings.setBackgroundColor(QColor("white"))
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    image = job.renderedImage()
    counts = {}
    for py in range(100):
        for px in range(100):
            c = image.pixelColor(px, py)
            key = (c.red(), c.green(), c.blue())
            counts[key] = counts.get(key, 0) + 1
    # 返回出现至少 2 次的非背景色，避免小符号的发丝轮廓主导统计。
    non_bg = sorted(k for k, v in counts.items() if k != (255, 255, 255) and v >= 2)
    print(non_bg)
    # QGIS 4.4 的短生命周期进程在解释器退出阶段析构地图渲染作业时可能
    # 抛 std::bad_alloc（渲染结果已正确打印）；跳过析构，避免把该崩溃
    # 当成渲染失败。
    sys.stdout.flush()
    os._exit(0)

def load(name):
    project = QgsProject()
    assert project.read(str(root / name)), project.error()
    layers = list(project.mapLayers().values())
    assert len(layers) == 1, layers
    return project, layers[0]

project, layer = load("categorized.qgs")
renderer = layer.renderer()
assert renderer.type() == "categorizedSymbol", renderer.type()
categories = renderer.categories()
assert len(categories) == 3, len(categories)
assert [c.value() for c in categories] == ["x,y", "甲,乙", None], [c.value() for c in categories]
assert [c.label() for c in categories] == ["XY", "甲乙 & <乙>", "其他"]
assert renderer.classAttribute() == "concat(\"a\", ',', \"b\")", renderer.classAttribute()
assert renderer.sourceSymbol() is not None
assert renderer.sourceSymbol().color().name() == "#090909", renderer.sourceSymbol().color().name()
assert categories[2].symbol().color().name() == "#090909", categories[2].symbol().color().name()

project, layer = load("graduated.qgs")
renderer = layer.renderer()
assert renderer.type() == "graduatedSymbol", renderer.type()
ranges = renderer.ranges()
assert len(ranges) == 3, len(ranges)
lowers = [r.lowerValue() for r in ranges]
uppers = [r.upperValue() for r in ranges]
assert lowers[0] == float("-inf"), lowers
assert lowers[1:] == [10.0, 20.0], lowers
assert uppers == [10.0, 20.0, 30.0], uppers
assert [r.label() for r in ranges] == ["<= 10.000000000000000", "<= 20.000000000000000", "<= 30.000000000000000"]
assert renderer.classAttribute() == '"v"', renderer.classAttribute()

project, layer = load("single.qgs")
renderer = layer.renderer()
assert renderer.type() == "singleSymbol", renderer.type()
assert renderer.symbol().color().name() == "#010203", renderer.symbol().color().name()

def rendered_colors(name, x, y):
    '''在 (x, y) 周围渲染 100x100，返回出现至少 2 次的非白色 RGB 集合。'''
    out = subprocess.run(
        [sys.executable, __file__, str(root), name, str(x), str(y)],
        capture_output=True, text=True,
    )
    assert out.returncode == 0, out.stdout + out.stderr
    return {tuple(color) for color in ast.literal_eval(out.stdout.strip())}

# points.shp：(1,2) 的 value=0，(3,4) 的 value=1。
# 分类：value=1 命中绿色类，value=0 未命中落到 NULL 兜底（灰）。
assert (9, 9, 9) in rendered_colors("categorized_value.qgs", 1, 2)
assert (0, 255, 0) in rendered_colors("categorized_value.qgs", 3, 4)
# 分级：断点 0.5 / 1.5，value=0 落第一级（红），value=1 落第二级（绿）。
assert (255, 0, 0) in rendered_colors("graduated_value.qgs", 1, 2)
assert (0, 255, 0) in rendered_colors("graduated_value.qgs", 3, 4)

print("QGIS", Qgis.QGIS_VERSION, "read back: categorized=3 graduated=3 single=1; rendered: fallback+match OK")
"##;
