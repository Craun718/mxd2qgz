use mxd2qgz::model::{
    Color, FillSymbol, FontMarker, LabelFont, LineSymbol, MarkerSymbol, Symbol, SymbolLayer,
    SymbolLayer::Unsupported,
};
use mxd2qgz::output::qgis_symbols::{
    SymbolDimension, fill_style_name, line_style_name, marker_style_name,
    single_symbol_renderer_xml_with_diagnostics, symbol_dimension, symbol_xml_with_diagnostics,
};
use roxmltree::Document;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb {
        r,
        g,
        b,
        alpha: 255,
    }
}

fn marker() -> MarkerSymbol {
    MarkerSymbol {
        color: rgb(255, 0, 0),
        size: 6.0,
        style: 0,
        angle: 30.0,
        x_offset: 1.0,
        y_offset: -2.0,
        outline_width: Some(1.5),
        outline_color: Some(rgb(0, 0, 255)),
    }
}

fn line() -> LineSymbol {
    LineSymbol {
        color: rgb(1, 2, 3),
        width: 6.0,
        style: 1,
    }
}

fn fill() -> FillSymbol {
    FillSymbol {
        color: rgb(10, 20, 30),
        style: 4,
        outline: Some(LineSymbol {
            color: rgb(9, 8, 7),
            width: 3.0,
            style: 2,
        }),
    }
}

fn font_marker() -> FontMarker {
    FontMarker {
        color: rgb(255, 0, 0),
        font: LabelFont {
            name: Some("Arial".into()),
            charset: 0,
            weight: 400,
            size_pt: 12.0,
            style_bits: 0,
        },
        // 'A'
        character_index: 65,
        size_pt: 12.0,
        angle: 30.0,
        x_offset: 1.0,
        y_offset: -2.0,
    }
}

fn symbol(layer: SymbolLayer) -> Symbol {
    Symbol {
        layers: vec![layer],
    }
}

/// 从 `<Option type="Map">` 里取指定层的属性。
fn properties<'a, 'input>(doc: &'a Document, class: &'input str) -> Vec<(&'a str, &'a str)> {
    let layer = doc
        .descendants()
        .find(|n| n.has_tag_name("layer") && n.attribute("class") == Some(class))
        .unwrap_or_else(|| panic!("没有 {class} 层"));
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

fn has(props: &[(&str, &str)], key: &str) -> bool {
    props.iter().any(|(k, _)| *k == key)
}

fn assert_mm(actual: &str, expected: f64) {
    let actual: f64 = actual.parse().unwrap();
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} 与 {expected} 相差超过 1e-5"
    );
}

#[test]
fn marker_symbol_writes_shape_color_size_outline_angle_and_offset() {
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Marker(marker())), "0").unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    let root = doc.root_element();
    assert_eq!(root.tag_name().name(), "symbol");
    assert_eq!(root.attribute("type"), Some("marker"));
    assert_eq!(root.attribute("name"), Some("0"));
    let props = properties(&doc, "SimpleMarker");
    assert_eq!(value(&props, "name"), "circle");
    assert_eq!(value(&props, "color"), "255,0,0,255");
    assert_eq!(value(&props, "outline_color"), "0,0,255,255");
    assert_mm(value(&props, "size"), 6.0 * 25.4 / 72.0);
    assert_mm(value(&props, "outline_width"), 1.5 * 25.4 / 72.0);
    assert_eq!(value(&props, "size_unit"), "MM");
    // 角度直通（ArcObjects 与 QGIS 公开文档均为顺时针，未由 10.1 原生取证确认）。
    assert_eq!(value(&props, "angle"), "30");
    let offset: Vec<&str> = value(&props, "offset").split(',').collect();
    assert_mm(offset[0], 25.4 / 72.0);
    assert_mm(offset[1], -2.0 * 25.4 / 72.0);
}

#[test]
fn line_symbol_writes_style_color_and_width_in_millimetres() {
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Line(line())), "0").unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(doc.root_element().attribute("type"), Some("line"));
    let props = properties(&doc, "SimpleLine");
    assert_eq!(value(&props, "line_style"), "dash");
    assert_eq!(value(&props, "line_color"), "1,2,3,255");
    assert_mm(value(&props, "line_width"), 2.116667);
    assert_eq!(value(&props, "line_width_unit"), "MM");
    assert_eq!(value(&props, "capstyle"), "square");
    assert_eq!(value(&props, "joinstyle"), "bevel");
    assert_eq!(value(&props, "offset"), "0");
}

#[test]
fn fill_symbol_writes_style_color_and_outline() {
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Fill(fill())), "0").unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(doc.root_element().attribute("type"), Some("fill"));
    let props = properties(&doc, "SimpleFill");
    assert_eq!(value(&props, "style"), "f_diagonal");
    assert_eq!(value(&props, "color"), "10,20,30,255");
    assert_eq!(value(&props, "outline_style"), "dot");
    assert_eq!(value(&props, "outline_color"), "9,8,7,255");
    assert_mm(value(&props, "outline_width"), 3.0 * 25.4 / 72.0);
    assert_eq!(value(&props, "outline_width_unit"), "MM");
    assert_eq!(value(&props, "joinstyle"), "bevel");
}

#[test]
fn fill_without_outline_disables_the_outline() {
    let result = symbol_xml_with_diagnostics(
        &symbol(SymbolLayer::Fill(FillSymbol {
            color: rgb(1, 1, 1),
            style: 0,
            outline: None,
        })),
        "0",
    )
    .unwrap();
    let doc = Document::parse(&result.xml).unwrap();
    let props = properties(&doc, "SimpleFill");
    assert_eq!(value(&props, "outline_style"), "no");
}

#[test]
fn alpha_is_written_as_opacity() {
    let marker = MarkerSymbol {
        color: Color::Rgb {
            r: 1,
            g: 2,
            b: 3,
            alpha: 128,
        },
        ..marker()
    };
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Marker(marker)), "0").unwrap();
    let doc = Document::parse(&result.xml).unwrap();
    let props = properties(&doc, "SimpleMarker");
    assert_eq!(value(&props, "color"), "1,2,3,128");
}

#[test]
fn unsupported_color_is_omitted_and_diagnosed() {
    let marker = MarkerSymbol {
        color: Color::Unsupported {
            description: "cmyk",
        },
        outline_color: Some(Color::Unsupported {
            description: "cmyk",
        }),
        ..marker()
    };
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Marker(marker)), "0").unwrap();
    assert_eq!(
        result.diagnostics,
        vec!["unsupported-color", "unsupported-color"]
    );
    let doc = Document::parse(&result.xml).unwrap();
    let props = properties(&doc, "SimpleMarker");
    assert!(!has(&props, "color"));
    assert!(!has(&props, "outline_color"));
    // 其余属性照常写出。
    assert_eq!(value(&props, "name"), "circle");
}

#[test]
fn unknown_styles_fall_back_and_are_diagnosed() {
    let marker = MarkerSymbol {
        style: 99,
        ..marker()
    };
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Marker(marker)), "0").unwrap();
    assert_eq!(result.diagnostics, vec!["unknown-style"]);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(value(&properties(&doc, "SimpleMarker"), "name"), "circle");

    let variant = LineSymbol {
        style: -1,
        ..line()
    };
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Line(variant)), "0").unwrap();
    assert_eq!(result.diagnostics, vec!["unknown-style"]);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(
        value(&properties(&doc, "SimpleLine"), "line_style"),
        "solid"
    );

    let variant = FillSymbol {
        style: 42,
        outline: Some(LineSymbol {
            style: 77,
            ..line()
        }),
        ..fill()
    };
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Fill(variant)), "0").unwrap();
    assert_eq!(result.diagnostics, vec!["unknown-style", "unknown-style"]);
    let doc = Document::parse(&result.xml).unwrap();
    let props = properties(&doc, "SimpleFill");
    assert_eq!(value(&props, "style"), "solid");
    assert_eq!(value(&props, "outline_style"), "solid");
}

#[test]
fn every_confirmed_esri_style_maps_to_a_qgis_name() {
    let marker_names: Vec<_> = (0..=4).map(|s| marker_style_name(s)).collect();
    assert_eq!(
        marker_names,
        vec![
            ("circle", true),
            ("square", true),
            ("cross", true),
            ("cross2", true),
            ("diamond", true)
        ]
    );
    assert_eq!(marker_style_name(5), ("circle", false));
    assert_eq!(marker_style_name(6), ("circle", false));

    let line_names: Vec<_> = (0..=6).map(|s| line_style_name(s)).collect();
    assert_eq!(
        line_names,
        vec![
            ("solid", true),
            ("dash", true),
            ("dot", true),
            ("dash dot", true),
            ("dash dot dot", true),
            ("no", true),
            ("solid", true)
        ]
    );
    assert_eq!(line_style_name(7), ("solid", false));

    let fill_names: Vec<_> = (0..=7).map(|s| fill_style_name(s)).collect();
    assert_eq!(
        fill_names,
        vec![
            ("solid", true),
            ("no", true),
            ("horizontal", true),
            ("vertical", true),
            ("f_diagonal", true),
            ("b_diagonal", true),
            ("cross", true),
            ("diagonal_x", true)
        ]
    );
    assert_eq!(fill_style_name(8), ("solid", false));
}

#[test]
fn dimension_uses_first_supported_layer_and_rejects_empty_or_unsupported() {
    assert_eq!(
        symbol_dimension(&symbol(SymbolLayer::Marker(marker()))),
        Some(SymbolDimension::Marker)
    );
    assert_eq!(
        symbol_dimension(&symbol(SymbolLayer::Line(line()))),
        Some(SymbolDimension::Line)
    );
    assert_eq!(
        symbol_dimension(&symbol(SymbolLayer::Fill(fill()))),
        Some(SymbolDimension::Fill)
    );
    let mixed = Symbol {
        layers: vec![
            Unsupported { class_id: [0; 16] },
            SymbolLayer::Line(line()),
            SymbolLayer::Fill(fill()),
        ],
    };
    assert_eq!(symbol_dimension(&mixed), Some(SymbolDimension::Line));
    assert_eq!(
        symbol_dimension(&Symbol {
            layers: vec![Unsupported { class_id: [1; 16] }]
        }),
        None
    );
    assert_eq!(symbol_dimension(&Symbol { layers: vec![] }), None);

    let err = symbol_xml_with_diagnostics(
        &Symbol {
            layers: vec![Unsupported { class_id: [2; 16] }],
        },
        "0",
    )
    .unwrap_err();
    assert_eq!(err, vec!["no-supported-layer"]);
    assert_eq!(
        symbol_xml_with_diagnostics(&Symbol { layers: vec![] }, "0").unwrap_err(),
        vec!["no-supported-layer"]
    );
}

#[test]
fn unsupported_layers_are_skipped_and_mixed_layers_keep_source_order() {
    let mixed = Symbol {
        layers: vec![
            Unsupported { class_id: [3; 16] },
            SymbolLayer::Fill(fill()),
            SymbolLayer::Line(line()),
        ],
    };
    let result = symbol_xml_with_diagnostics(&mixed, "0").unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(doc.root_element().attribute("type"), Some("fill"));
    let classes: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("layer"))
        .filter_map(|n| n.attribute("class"))
        .collect();
    assert_eq!(classes, vec!["SimpleFill", "SimpleLine"]);
}

#[test]
fn single_symbol_renderer_wraps_the_symbol_with_name_zero() {
    let result =
        single_symbol_renderer_xml_with_diagnostics(&symbol(SymbolLayer::Line(line()))).unwrap();
    assert!(result.diagnostics.is_empty());
    let doc = Document::parse(&result.xml).unwrap();
    let root = doc.root_element();
    assert_eq!(root.tag_name().name(), "renderer-v2");
    assert_eq!(root.attribute("type"), Some("singleSymbol"));
    let sym = root
        .descendants()
        .find(|n| n.has_tag_name("symbol"))
        .unwrap();
    assert_eq!(sym.attribute("type"), Some("line"));
    assert_eq!(sym.attribute("name"), Some("0"));
    assert!(root.descendants().any(|n| n.has_tag_name("rotation")));
    assert!(root.descendants().any(|n| n.has_tag_name("sizescale")));
    assert_eq!(
        sym.children().filter(|n| n.has_tag_name("layer")).count(),
        1
    );
}

#[test]
fn symbol_name_and_values_are_xml_escaped() {
    let marker = MarkerSymbol {
        color: rgb(1, 2, 3),
        ..marker()
    };
    let result =
        symbol_xml_with_diagnostics(&symbol(SymbolLayer::Marker(marker)), "a\"<b>&'c\n\td")
            .unwrap();
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(doc.root_element().attribute("name"), Some("a\"<b>&'c\n\td"));
}

#[test]
fn non_finite_numbers_are_written_as_zero_and_diagnosed() {
    let variant = LineSymbol {
        width: f64::NAN,
        ..line()
    };
    let result = symbol_xml_with_diagnostics(&symbol(SymbolLayer::Line(variant)), "0").unwrap();
    assert_eq!(result.diagnostics, vec!["invalid-number"]);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(value(&properties(&doc, "SimpleLine"), "line_width"), "0");
}

#[test]
fn font_marker_writes_font_character_size_color_angle_and_offset() {
    let result =
        symbol_xml_with_diagnostics(&symbol(SymbolLayer::FontMarker(font_marker())), "0").unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(doc.root_element().attribute("type"), Some("marker"));
    let props = properties(&doc, "FontMarker");
    assert_eq!(value(&props, "font"), "Arial");
    // QGIS 的 `chr` 是字面字符，不是码点。
    assert_eq!(value(&props, "chr"), "A");
    assert_eq!(value(&props, "font_style"), "Normal");
    assert_eq!(value(&props, "color"), "255,0,0,255");
    assert_mm(value(&props, "size"), 12.0 * 25.4 / 72.0);
    assert_eq!(value(&props, "size_unit"), "MM");
    assert_eq!(value(&props, "angle"), "30");
    let offset: Vec<&str> = value(&props, "offset").split(',').collect();
    assert_mm(offset[0], 25.4 / 72.0);
    assert_mm(offset[1], -2.0 * 25.4 / 72.0);
    assert_eq!(value(&props, "offset_unit"), "MM");
}

#[test]
fn multi_layer_symbol_keeps_layer_order_and_marker_dimension() {
    let symbol = Symbol {
        layers: vec![
            SymbolLayer::FontMarker(font_marker()),
            SymbolLayer::Marker(marker()),
            Unsupported { class_id: [7; 16] },
        ],
    };
    assert_eq!(symbol_dimension(&symbol), Some(SymbolDimension::Marker));
    let result = symbol_xml_with_diagnostics(&symbol, "0").unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    let classes: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("layer"))
        .filter_map(|n| n.attribute("class"))
        .collect();
    // 未支持层不写出，但其余层保持源顺序。
    assert_eq!(classes, vec!["FontMarker", "SimpleMarker"]);
}

#[test]
fn font_marker_reports_unavailable_font_character_and_partial_style() {
    let variant = FontMarker {
        font: LabelFont {
            name: None,
            weight: 700,
            style_bits: 0b110,
            ..font_marker().font
        },
        // U+1F600：代理对字符按字面写出。
        character_index: 0x1F600,
        ..font_marker()
    };
    let result =
        symbol_xml_with_diagnostics(&symbol(SymbolLayer::FontMarker(variant)), "0").unwrap();
    assert_eq!(
        result.diagnostics,
        vec!["font-marker-font-unavailable", "font-marker-style-partial"]
    );
    let doc = Document::parse(&result.xml).unwrap();
    let props = properties(&doc, "FontMarker");
    assert!(!has(&props, "font"));
    assert_eq!(value(&props, "chr"), "\u{1F600}");
    assert_eq!(value(&props, "font_style"), "Normal");

    // 孤立代理码点不是合法标量：省略 `chr` 并诊断。
    let variant = FontMarker {
        character_index: 0xD800,
        ..font_marker()
    };
    let result =
        symbol_xml_with_diagnostics(&symbol(SymbolLayer::FontMarker(variant)), "0").unwrap();
    assert_eq!(
        result.diagnostics,
        vec!["font-marker-character-unavailable"]
    );
    let doc = Document::parse(&result.xml).unwrap();
    assert!(!has(&properties(&doc, "FontMarker"), "chr"));

    // 斜体映射为 `font_style=Italic`；字重 400 与无下划线/删除线不产生诊断。
    let variant = FontMarker {
        font: LabelFont {
            style_bits: 0b001,
            ..font_marker().font
        },
        ..font_marker()
    };
    let result =
        symbol_xml_with_diagnostics(&symbol(SymbolLayer::FontMarker(variant)), "0").unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(
        value(&properties(&doc, "FontMarker"), "font_style"),
        "Italic"
    );
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test qgis_symbols qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_marker_line_and_fill_renderers() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    for (name, xml) in [
        (
            "marker",
            single_symbol_renderer_xml_with_diagnostics(&symbol(SymbolLayer::Marker(marker())))
                .unwrap()
                .xml,
        ),
        (
            "line",
            single_symbol_renderer_xml_with_diagnostics(&symbol(SymbolLayer::Line(line())))
                .unwrap()
                .xml,
        ),
        (
            "fill",
            single_symbol_renderer_xml_with_diagnostics(&symbol(SymbolLayer::Fill(fill())))
                .unwrap()
                .xml,
        ),
        (
            "fontmarker",
            single_symbol_renderer_xml_with_diagnostics(&symbol(SymbolLayer::FontMarker(
                FontMarker {
                    character_index: 0x4E2D,
                    ..font_marker()
                },
            )))
            .unwrap()
            .xml,
        ),
        (
            "multi",
            single_symbol_renderer_xml_with_diagnostics(&Symbol {
                layers: vec![
                    SymbolLayer::FontMarker(font_marker()),
                    SymbolLayer::Marker(marker()),
                ],
            })
            .unwrap()
            .xml,
        ),
    ] {
        std::fs::write(temp.path().join(format!("{name}.xml")), xml).unwrap();
    }
    std::fs::write(temp.path().join("verify_symbols_api.py"), VERIFY_SCRIPT).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(temp.path().join("verify_symbols_api.py"))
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

/// QGIS API 回读校验：把渲染器 XML 嵌进 API 写出的最小工程再读回。
///
/// 这只验证 QGIS 4.4 能按本模块的属性名与取值解析符号，不替代目视检查。
const VERIFY_SCRIPT: &str = r##"import sys
from pathlib import Path

from qgis.PyQt.QtCore import Qt
from qgis.core import (
    QgsApplication,
    QgsProject,
    QgsSimpleMarkerSymbolLayerBase,
    QgsSymbol,
    QgsVectorLayer,
)

app = QgsApplication([], False)
app.initQgis()
root = Path(sys.argv[1])

GEOMETRY = {
    "marker": "point",
    "line": "linestring",
    "fill": "polygon",
    "fontmarker": "point",
    "multi": "point",
}
SYMBOL_TYPE = {
    "marker": QgsSymbol.SymbolType.Marker,
    "line": QgsSymbol.SymbolType.Line,
    "fill": QgsSymbol.SymbolType.Fill,
    "fontmarker": QgsSymbol.SymbolType.Marker,
    "multi": QgsSymbol.SymbolType.Marker,
}


def close(actual, expected, tolerance=1e-5):
    assert abs(actual - expected) < tolerance, f"{actual} != {expected}"


def build(name, renderer_xml):
    project = QgsProject.instance()
    project.clear()
    layer = QgsVectorLayer(f"{GEOMETRY[name]}?crs=EPSG:4326", "t", "memory")
    project.addMapLayer(layer)
    base = root / f"{name}-base.qgs"
    assert project.write(str(base)), project.error()
    text = base.read_text()
    start = text.index("<renderer-v2")
    end = text.index("</renderer-v2>", start) + len("</renderer-v2>")
    target = root / f"{name}.qgs"
    target.write_text(text[:start] + renderer_xml + text[end:])
    read = QgsProject.instance()
    read.clear()
    assert read.read(str(target)), read.error()
    layers = read.mapLayers()
    assert len(layers) == 1, list(layers)
    return next(iter(layers.values()))


for name in ("marker", "line", "fill", "fontmarker", "multi"):
    layer = build(name, (root / f"{name}.xml").read_text())
    renderer = layer.renderer()
    assert type(renderer).__name__ == "QgsSingleSymbolRenderer", type(renderer).__name__
    symbol = renderer.symbol()
    assert symbol.type() == SYMBOL_TYPE[name], symbol.type()
    if name in ("fontmarker", "multi"):
        continue
    assert symbol.symbolLayerCount() == 1, symbol.symbolLayerCount()
    symbol_layer = symbol.symbolLayer(0)
    print(name, type(symbol_layer).__name__, symbol_layer.properties())

    if name == "marker":
        assert type(symbol_layer).__name__ == "QgsSimpleMarkerSymbolLayer"
        assert symbol_layer.shape() == QgsSimpleMarkerSymbolLayerBase.Shape.Circle
        assert symbol_layer.color().name() == "#ff0000", symbol_layer.color().name()
        close(symbol_layer.size(), 6.0 * 25.4 / 72.0)
        close(symbol_layer.strokeWidth(), 1.5 * 25.4 / 72.0)
        assert symbol_layer.strokeColor().name() == "#0000ff"
        close(symbol_layer.angle(), 30.0)
        offset = symbol_layer.offset()
        close(offset.x(), 25.4 / 72.0)
        close(offset.y(), -2.0 * 25.4 / 72.0)
    elif name == "line":
        assert type(symbol_layer).__name__ == "QgsSimpleLineSymbolLayer"
        assert symbol_layer.color().name() == "#010203", symbol_layer.color().name()
        close(symbol_layer.width(), 2.116667)
        assert symbol_layer.penStyle() == Qt.PenStyle.DashLine
    else:
        assert type(symbol_layer).__name__ == "QgsSimpleFillSymbolLayer"
        assert symbol_layer.color().name() == "#0a141e", symbol_layer.color().name()
        assert symbol_layer.brushStyle() == Qt.BrushStyle.FDiagPattern
        assert symbol_layer.strokeColor().name() == "#090807"
        assert symbol_layer.strokeStyle() == Qt.PenStyle.DotLine
        close(symbol_layer.strokeWidth(), 3.0 * 25.4 / 72.0)


layer = build("fontmarker", (root / "fontmarker.xml").read_text())
symbol = layer.renderer().symbol()
assert symbol.symbolLayerCount() == 1, symbol.symbolLayerCount()
font_layer = symbol.symbolLayer(0)
assert type(font_layer).__name__ == "QgsFontMarkerSymbolLayer", type(font_layer).__name__
assert font_layer.fontFamily() == "Arial", font_layer.fontFamily()
assert font_layer.character() == "\u4e2d", repr(font_layer.character())
close(font_layer.size(), 12.0 * 25.4 / 72.0)
assert font_layer.color().name() == "#ff0000", font_layer.color().name()
close(font_layer.angle(), 30.0)
offset = font_layer.offset()
close(offset.x(), 25.4 / 72.0)
close(offset.y(), -2.0 * 25.4 / 72.0)

layer = build("multi", (root / "multi.xml").read_text())
symbol = layer.renderer().symbol()
assert symbol.symbolLayerCount() == 2, symbol.symbolLayerCount()
assert type(symbol.symbolLayer(0)).__name__ == "QgsFontMarkerSymbolLayer"
assert type(symbol.symbolLayer(1)).__name__ == "QgsSimpleMarkerSymbolLayer"

print("QGIS_API_SYMBOLS_OK")
"##;
