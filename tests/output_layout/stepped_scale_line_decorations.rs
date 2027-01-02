//! SteppedScaleLine 独立刻度含沿线装饰层的端到端回归。
//!
//! 合成 `/PageLayout` 经真实 10.1 读取器、投影和 QGS 写出，检查
//! `MarkerLine` 子符号、图片侧车、异常位置和截断输入；QGIS API 读回
//! 与离屏渲染由忽略测试补充。

use super::stepped_scale_line::{
    HALF_PNG, RED_PNG, VERIFY_SCRIPT, projected_tick_map, scale_bars, simple_line_slot,
    stepped_surround,
};
use crate::qgis_layout_surrounds::{entry, null_slot, sample_maps};
use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, LINE_DECORATION_CLASS_ID, PICTURE_MARKER_SYMBOL_CLASS_ID,
    SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID,
};
use mxd2qgz::output::qgis::{self, WriteOptions};
use roxmltree::{Document, Node};
use std::path::Path;

const MAIN_BLUE: u32 = 0x00ff_0000;
const MINOR_BLUE: u32 = 0x00ff_0000;

fn rgb_color_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = entry(&RGB_COLOR_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.extend([0, 0]);
    bytes
}

/// 版本 9、图像类型 2 的 PictureMarkerSymbol 槽。
fn picture_marker_slot(key: u32, image: &[u8], size: f64) -> Vec<u8> {
    let mut bytes = entry(&PICTURE_MARKER_SYMBOL_CLASS_ID, key);
    bytes.extend(9_u16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((image.len() as i32).to_le_bytes());
    bytes.extend_from_slice(image);
    for _ in 0..3 {
        bytes.extend(null_slot());
    }
    for value in [0.0_f64, size, 0.0, 0.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0_i16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(0_i16.to_le_bytes());
    }
    bytes
}

fn decoration_element_slot(key: u32, rotate: bool, marker: Vec<u8>, positions: &[f64]) -> Vec<u8> {
    let mut bytes = entry(&SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(u8::from(rotate));
    bytes.push(0); // FlipFirst
    bytes.push(0); // FlipAll
    bytes.extend((-1_i16).to_le_bytes()); // PositionAsRatio
    bytes.extend(marker);
    bytes.extend((positions.len() as u32).to_le_bytes());
    for position in positions {
        bytes.extend(position.to_le_bytes());
    }
    bytes
}

fn line_decoration_slot(key: u32, elements: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = entry(&LINE_DECORATION_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend((elements.len() as u32).to_le_bytes());
    for element in elements {
        bytes.extend_from_slice(element);
    }
    bytes
}

fn decorated_cartographic_line(
    key: u32,
    rotate: bool,
    on_top: bool,
    marker: Vec<u8>,
    positions: &[f64],
) -> Vec<u8> {
    let element = decoration_element_slot(key + 10, rotate, marker, positions);
    let decoration = line_decoration_slot(key + 20, &[element]);
    let mut bytes = entry(&CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // Cap
    bytes.extend(0_i32.to_le_bytes()); // Join
    bytes.extend(1.0_f64.to_le_bytes()); // Width
    bytes.push(0); // Flip
    bytes.extend(0.0_f64.to_le_bytes()); // Offset
    bytes.extend(rgb_color_slot(key + 1, MINOR_BLUE));
    bytes.extend(null_slot()); // 刻线模板
    bytes.extend(decoration);
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.push(u8::from(on_top));
    bytes.extend(0.0_f64.to_le_bytes()); // LineStartOffset
    bytes.extend(0.0_f64.to_le_bytes()); // MiterLimit
    bytes
}

fn decorated_surround(
    key: u32,
    major_positions: &[f64],
    minor_positions: &[f64],
    minor_size: f64,
) -> Vec<u8> {
    // surround_element 把 key + 100 用作范围对象，符号键须避开该槽。
    let main = simple_line_slot(key + 300, MAIN_BLUE, 1.2, 0);
    let major_marker = picture_marker_slot(key + 110, &RED_PNG, 10.0);
    let major = decorated_cartographic_line(key + 120, true, true, major_marker, major_positions);
    let minor_marker = picture_marker_slot(key + 150, &HALF_PNG, minor_size);
    let minor = decorated_cartographic_line(key + 160, false, false, minor_marker, minor_positions);
    stepped_surround(key, [&main, &major, &minor], [3, 1, 3], 5)
}

fn decorated_bar(
    key: u32,
    major_positions: &[f64],
    minor_positions: &[f64],
    minor_size: f64,
) -> ScaleBarItem {
    parse_decorated_surround(decorated_surround(
        key,
        major_positions,
        minor_positions,
        minor_size,
    ))
}

fn parse_decorated_surround(surround: Vec<u8>) -> ScaleBarItem {
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&super::stepped_scale_line::page_stream_with_surrounds(
            vec![surround],
        )),
    )
    .expect("解析含线装饰的 SteppedScaleLine");
    let layout = report.map.layout.as_ref().expect("应有布局");
    let [bar] = scale_bars(layout)[..] else {
        panic!("应恰好投影一个比例尺；诊断：{:?}", report.diagnostics);
    };
    bar.clone()
}

fn write_decorated_project(root: &Path) -> (String, Vec<qgis::Diagnostic>) {
    let mut bar = decorated_bar(90_000, &[0.0, 0.5, 1.0], &[0.5], 8.0);
    bar.y = 6.0;
    let destination = root.join("decorations.qgs");
    let diagnostics = qgis::write_project(
        &projected_tick_map(vec![bar]),
        &destination,
        &WriteOptions::new(root.to_str().unwrap()),
    )
    .unwrap();
    (std::fs::read_to_string(destination).unwrap(), diagnostics)
}

fn stepped_item<'a>(document: &'a Document<'a>) -> Node<'a, 'a> {
    document
        .descendants()
        .find(|node| {
            node.has_tag_name("LayoutItem")
                && node.attribute("type") == Some("65646")
                && node.attribute("style") == Some("stepped")
        })
        .expect("应有阶梯比例尺")
}

fn generator_layers<'a>(item: Node<'a, 'a>) -> Vec<Node<'a, 'a>> {
    item.children()
        .find(|node| node.has_tag_name("lineSymbol"))
        .unwrap()
        .children()
        .find(|node| node.has_tag_name("symbol"))
        .unwrap()
        .children()
        .filter(|node| node.attribute("class") == Some("GeometryGenerator"))
        .collect()
}

fn child_symbol<'a>(layer: Node<'a, 'a>) -> Node<'a, 'a> {
    layer
        .children()
        .find(|node| node.has_tag_name("symbol"))
        .unwrap()
}

fn layer_classes<'a>(symbol: Node<'a, 'a>) -> Vec<&'a str> {
    symbol
        .children()
        .filter(|node| node.has_tag_name("layer"))
        .filter_map(|node| node.attribute("class"))
        .collect()
}

fn option_value<'a>(layer: Node<'a, 'a>, name: &str) -> &'a str {
    layer
        .children()
        .find(|node| node.has_tag_name("Option") && node.attribute("type") == Some("Map"))
        .unwrap()
        .children()
        .find(|node| node.attribute("name") == Some(name))
        .unwrap_or_else(|| panic!("缺少属性 {name}"))
        .attribute("value")
        .unwrap()
}

fn marker_line<'a>(symbol: Node<'a, 'a>) -> Node<'a, 'a> {
    symbol
        .children()
        .find(|node| node.attribute("class") == Some("MarkerLine"))
        .expect("线子符号应含 MarkerLine")
}

fn raster_marker<'a>(marker_line: Node<'a, 'a>) -> Node<'a, 'a> {
    let nested = child_symbol(marker_line);
    assert_eq!(nested.attribute("name"), Some("@0@0"));
    assert_eq!(nested.attribute("type"), Some("marker"));
    nested
        .children()
        .find(|node| node.attribute("class") == Some("RasterMarker"))
        .expect("装饰标记应为图片")
}

fn native_picture_path<'a>(item: Node<'a, 'a>, tag: &str) -> &'a str {
    let native = item.children().find(|node| node.has_tag_name(tag)).unwrap();
    let symbol = child_symbol(native);
    option_value(raster_marker(marker_line(symbol)), "imageFile")
}

#[test]
fn decorated_ticks_keep_order_nested_markers_and_shared_images() {
    let temp = tempfile::tempdir().unwrap();
    let (xml, diagnostics) = write_decorated_project(temp.path());
    let document = Document::parse(&xml).unwrap();
    let item = stepped_item(&document);
    let layers = generator_layers(item);
    assert_eq!(layers.len(), 2);
    let children: Vec<_> = layers.iter().map(|layer| child_symbol(*layer)).collect();
    assert_eq!(children[0].attribute("name"), Some("@@0"));
    assert_eq!(children[1].attribute("name"), Some("@@1"));
    assert_eq!(layer_classes(children[0]), ["SimpleLine", "MarkerLine"]);
    assert_eq!(layer_classes(children[1]), ["MarkerLine", "SimpleLine"]);

    let major_marker = marker_line(children[0]);
    let minor_marker = marker_line(children[1]);
    assert_eq!(
        option_value(major_marker, "placements"),
        "FirstVertex|CentralPoint|LastVertex"
    );
    assert_eq!(option_value(minor_marker, "placements"), "CentralPoint");
    assert_eq!(option_value(major_marker, "rotate"), "1");
    assert_eq!(option_value(minor_marker, "rotate"), "0");
    let major_image = raster_marker(major_marker);
    let minor_image = raster_marker(minor_marker);
    assert_eq!(
        option_value(major_image, "imageFile"),
        "decorations_images/picture_0.png"
    );
    assert_eq!(
        option_value(minor_image, "imageFile"),
        "decorations_images/picture_1.png"
    );
    assert_eq!(
        option_value(major_image, "imageFile"),
        native_picture_path(item, "divisionLineSymbol")
    );
    assert_eq!(
        option_value(minor_image, "imageFile"),
        native_picture_path(item, "subdivisionLineSymbol")
    );
    assert_eq!(
        std::fs::read(temp.path().join("decorations_images/picture_0.png")).unwrap(),
        RED_PNG
    );
    assert_eq!(
        std::fs::read(temp.path().join("decorations_images/picture_1.png")).unwrap(),
        HALF_PNG
    );
    assert_eq!(
        std::fs::read_dir(temp.path().join("decorations_images"))
            .unwrap()
            .count(),
        2
    );
    assert!(
        diagnostics
            .iter()
            .all(|note| !note.message.contains("部分独立刻度未写出")),
        "{diagnostics:?}"
    );
}

#[test]
fn invalid_ratio_and_zero_picture_size_are_diagnosed_without_losing_marks() {
    let surround = decorated_surround(91_000, &[-0.1, 0.5, 1.1], &[0.5], 0.0);
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&super::stepped_scale_line::page_stream_with_surrounds(
            vec![surround],
        )),
    )
    .unwrap();
    let layout = report.map.layout.as_ref().unwrap();
    let [bar] = scale_bars(layout)[..] else {
        panic!("应恰好投影一个比例尺");
    };
    let parse_notes = report.diagnostics.join("\n");
    assert!(
        parse_notes.contains("line-decoration-position-unconverted"),
        "{parse_notes}"
    );

    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("decorations.qgs");
    let diagnostics = qgis::write_project(
        &projected_tick_map(vec![bar.clone()]),
        &destination,
        &WriteOptions::new(temp.path().to_str().unwrap()),
    )
    .unwrap();
    let xml = std::fs::read_to_string(destination).unwrap();
    let document = Document::parse(&xml).unwrap();
    let children: Vec<_> = generator_layers(stepped_item(&document))
        .iter()
        .map(|layer| child_symbol(*layer))
        .collect();
    assert_eq!(children.len(), 2);
    assert_eq!(
        option_value(marker_line(children[0]), "placements"),
        "CentralPoint"
    );
    assert_eq!(
        option_value(marker_line(children[1]), "placements"),
        "CentralPoint"
    );
    assert!(
        diagnostics
            .iter()
            .filter(|note| note.code.contains("picture-symbol-size-invalid"))
            .count()
            >= 2,
        "{diagnostics:?}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|note| note.message.contains("细分刻度子符号未完整写出")),
        "{diagnostics:?}"
    );
}

#[test]
fn truncated_last_decoration_position_reports_stopped_surround() {
    let full = decorated_cartographic_line(
        92_000,
        true,
        true,
        picture_marker_slot(92_050, &RED_PNG, 10.0),
        &[0.0, 0.5, 1.0],
    );
    // 装饰槽后还有 25 字节尾段；再截掉末位置 double 的最后 3 字节。
    let truncated = full[..full.len() - 25 - 3].to_vec();
    let main = simple_line_slot(92_100, MAIN_BLUE, 1.2, 0);
    let empty = null_slot();
    let surround = stepped_surround(92_200, [&main, &truncated, &empty], [3, 1, 3], 5);
    let result = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&super::stepped_scale_line::page_stream_with_surrounds(
            vec![surround],
        )),
    );
    let report = result.expect("截断输入应保留停止报告");
    let diagnostics = report.diagnostics.join("\n");
    assert!(
        diagnostics.contains("IMapSurround 体未完整") && diagnostics.contains("ScaleLine"),
        "{diagnostics}"
    );
    assert!(
        report
            .map
            .layout
            .as_ref()
            .is_none_or(|layout| scale_bars(layout).is_empty()),
        "截断的装饰不得投影为可写出比例尺"
    );
}

#[test]
fn unsupported_direct_layer_skips_only_that_mark_channel() {
    let mut bar = decorated_bar(93_000, &[0.0, 0.5, 1.0], &[0.5], 8.0);
    let ScaleBarStyle::LineTicks(ticks) = &mut bar.style else {
        panic!("应为线刻度比例尺");
    };
    ticks
        .division_mark_symbol
        .as_mut()
        .unwrap()
        .layers
        .push(SymbolLayer::Unsupported {
            class_id: [0xcc; 16],
        });

    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("decorations.qgs");
    let diagnostics = qgis::write_project(
        &projected_tick_map(vec![bar]),
        &destination,
        &WriteOptions::new(temp.path().to_str().unwrap()),
    )
    .unwrap();
    let xml = std::fs::read_to_string(destination).unwrap();
    let document = Document::parse(&xml).unwrap();
    let item = stepped_item(&document);
    let children: Vec<_> = generator_layers(item)
        .iter()
        .map(|layer| child_symbol(*layer))
        .collect();
    assert_eq!(children.len(), 1);
    assert_eq!(children[0].attribute("name"), Some("@@0"));
    assert_eq!(layer_classes(children[0]), ["MarkerLine", "SimpleLine"]);
    let main = item
        .children()
        .find(|node| node.has_tag_name("lineSymbol"))
        .unwrap();
    let main_simple = child_symbol(main)
        .children()
        .find(|node| node.attribute("class") == Some("SimpleLine"))
        .unwrap();
    assert_eq!(main_simple.attribute("class"), Some("SimpleLine"));
    assert!(
        !child_symbol(main)
            .children()
            .any(|node| node.attribute("class") == Some("MarkerLine"))
    );
    for tag in ["divisionLineSymbol", "subdivisionLineSymbol"] {
        let native = item.children().find(|node| node.has_tag_name(tag)).unwrap();
        assert!(
            native
                .descendants()
                .any(|node| node.attribute("class") == Some("RasterMarker"))
        );
    }
    assert!(
        diagnostics.iter().any(|note| note
            .message
            .contains("分划刻度缺少可用高度或含未支持的线符号层")),
        "{diagnostics:?}"
    );
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output stepped_scale_line_decorations -- --ignored --nocapture"]
fn qgis_api_reads_back_and_renders_decorated_stepped_ticks() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    write_decorated_project(temp.path());
    let script = temp.path().join("verify_stepped_scale_line.py");
    std::fs::write(&script, VERIFY_SCRIPT).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(temp.path())
        .arg("decorations")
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
    print!("{}", String::from_utf8_lossy(&result.stdout));
}
