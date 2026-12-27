//! 布局点标记、折线与多边形元素：合成 `/PageLayout` 流经真实解析器、投影、
//! `to_qgs` 与 `write_project`，以及 QGIS 4.4 API 读回验证。
//!
//! 涵盖：
//! - 根级 `MarkerElement`、`LineElement`、`PolygonElement` 正常符号投影与 XML 断言；
//! - 组内（`GroupElement`）子元素投影，以及回引已投影元素不重复报未投影；
//! - 符号维度不匹配、空/回引符号的回退与诊断；
//! - 空/回引几何跳过与诊断；
//! - 多路径折线、多环多边形只保留首路径/首环并输出诊断；
//! - `#[ignore]` 的 QGIS 4.4 API 读回测试。

use mxd2qgz::maps::group_element::GROUP_ELEMENT_CLASS_ID;
use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    SIMPLE_FILL_SYMBOL_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID,
};
use mxd2qgz::objects::element_body::{
    LINE_ELEMENT_CLASS_ID, MARKER_ELEMENT_CLASS_ID, POLYGON_ELEMENT_CLASS_ID,
};
use mxd2qgz::objects::geometry::{POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID};
use mxd2qgz::output::qgis::{self, WriteOptions};
use roxmltree::Document;
use std::io::Read;
use std::path::{Path, PathBuf};

fn string(text: &str) -> Vec<u8> {
    let payload: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

fn null_slot() -> Vec<u8> {
    vec![0; 16]
}

fn entry(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

/// RGBColor v1（flag=1，打包 COLORREF = 0x00BBGGRR）。
fn rgb_color_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = entry(&RGB_COLOR_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    bytes
}

fn properties_v0(name: &str) -> Vec<u8> {
    let mut bytes = 0_u16.to_le_bytes().to_vec();
    bytes.extend(string(name));
    bytes.extend(string(""));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(null_slot());
    bytes
}

fn simple_marker_slot(key: u32, packed: u32, size_pt: f64) -> Vec<u8> {
    let mut bytes = entry(&SIMPLE_MARKER_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(rgb_color_slot(key + 1, packed)); // 主色
    bytes.extend(size_pt.to_le_bytes()); // Size
    bytes.extend(0_i32.to_le_bytes()); // Style (circle)
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    for v in [0.0_f64; 3] {
        bytes.extend(v.to_le_bytes()); // Angle, XOffset, YOffset
    }
    bytes.push(1); // Outline
    bytes.extend(1.0_f64.to_le_bytes()); // OutlineSize
    bytes.extend(null_slot()); // OutlineColor
    bytes
}

fn simple_line_slot(key: u32, packed: u32, width_pt: f64) -> Vec<u8> {
    let mut bytes = entry(&SIMPLE_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(rgb_color_slot(key + 1, packed)); // 主色
    bytes.extend(width_pt.to_le_bytes()); // Width
    bytes.extend(0_i32.to_le_bytes()); // Style (solid)
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes
}

fn simple_fill_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = entry(&SIMPLE_FILL_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(null_slot()); // Outline
    bytes.extend(rgb_color_slot(key + 1, packed)); // FillColor
    bytes.extend(0_i32.to_le_bytes()); // ROP2
    bytes.extend(0_i32.to_le_bytes()); // MapLevel
    bytes.extend(0_i32.to_le_bytes()); // Style (solid)
    bytes
}

fn point_slot(key: u32, x: f64, y: f64) -> Vec<u8> {
    let mut bytes = entry(&POINT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(20_u32.to_le_bytes()); // 记录声明长度
    bytes.extend(1_u32.to_le_bytes()); // 类型 1 (XY)
    bytes.extend(x.to_le_bytes());
    bytes.extend(y.to_le_bytes());
    bytes
}

fn shape_record(kind: u32, parts: &[&[[f64; 2]]]) -> Vec<u8> {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let mut path_starts = Vec::new();
    let mut all_points = Vec::new();
    for part in parts {
        path_starts.push(all_points.len() as u32);
        for &[x, y] in *part {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
            all_points.push([x, y]);
        }
    }
    let mut rec = kind.to_le_bytes().to_vec();
    for v in [min_x, min_y, max_x, max_y] {
        rec.extend(v.to_le_bytes());
    }
    rec.extend((path_starts.len() as u32).to_le_bytes());
    rec.extend((all_points.len() as u32).to_le_bytes());
    for start in path_starts {
        rec.extend(start.to_le_bytes());
    }
    for [x, y] in all_points {
        rec.extend(x.to_le_bytes());
        rec.extend(y.to_le_bytes());
    }
    rec
}

fn polyline_slot(key: u32, parts: &[&[[f64; 2]]]) -> Vec<u8> {
    let rec = shape_record(3, parts);
    let mut bytes = entry(&POLYLINE_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend((rec.len() as u32).to_le_bytes());
    bytes.extend(rec);
    bytes
}

fn polygon_slot(key: u32, rings: &[&[[f64; 2]]]) -> Vec<u8> {
    let rec = shape_record(5, rings);
    let mut bytes = entry(&POLYGON_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend((rec.len() as u32).to_le_bytes());
    bytes.extend(rec);
    bytes
}

fn marker_element(key: u32, name: &str, symbol: Vec<u8>, geometry: Vec<u8>) -> Vec<u8> {
    let mut bytes = entry(&MARKER_ELEMENT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(properties_v0(name));
    bytes.extend(symbol);
    bytes.extend(geometry);
    bytes
}

fn line_element(key: u32, name: &str, symbol: Vec<u8>, geometry: Vec<u8>) -> Vec<u8> {
    let mut bytes = entry(&LINE_ELEMENT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(properties_v0(name));
    bytes.extend(symbol);
    bytes.extend(geometry);
    bytes
}

fn polygon_element(key: u32, name: &str, symbol: Vec<u8>, geometry: Vec<u8>) -> Vec<u8> {
    let mut bytes = entry(&POLYGON_ELEMENT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(properties_v0(name));
    bytes.extend(symbol);
    bytes.extend(geometry);
    bytes
}

/// GroupElement v1（无几何缓存槽）：ElementProperties + u32 计数 + 子元素条目 + BaseFrameElement。
fn group_element(key: u32, name: &str, children: Vec<Vec<u8>>) -> Vec<u8> {
    let mut bytes = entry(&GROUP_ELEMENT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // 版本 1
    bytes.extend(properties_v0(name));
    bytes.extend((children.len() as u32).to_le_bytes());
    for child in children {
        bytes.extend(child);
    }
    // BaseFrameElement v0：RectShapeGeometry v3（空几何槽）+ ElementProperties v0 + 空边框 + 空背景
    bytes.extend(0_u16.to_le_bytes()); // BaseFrameElement v0
    bytes.extend(3_u16.to_le_bytes()); // RectShapeGeometry v3
    bytes.extend(null_slot()); // geometry
    bytes.extend(0_u32.to_le_bytes()); // long
    bytes.extend(0_u16.to_le_bytes()); // short
    bytes.extend(properties_v0(name));
    bytes.extend(null_slot()); // border
    bytes.extend(null_slot()); // background
    bytes.extend(0_u16.to_le_bytes()); // DraftMode
    bytes
}

fn push_element(page: &mut Vec<u8>, element: &[u8]) {
    page.extend((element.len() as u32).to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(element);
}

fn page_layout_stream(elements: Vec<Vec<u8>>) -> Vec<u8> {
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend((elements.len() as u32).to_le_bytes());
    for element in elements {
        push_element(&mut page, &element);
    }
    page
}

fn sample_maps() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(&path).expect("打开 OLE 复合文档");
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    maps
}

fn parse_and_project(elements: Vec<Vec<u8>>) -> (Map, Vec<String>) {
    let page = page_layout_stream(elements);
    let report = mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&sample_maps(), Some(&page))
        .expect("解析样本 /Maps 与合成 /PageLayout");
    let mut map = report.map;
    // 合成流无页面扩展，给一个标准 A4 横向页面（29.7 × 21.0 cm）以验证 Y 轴翻转。
    if let Some(layout) = map.layout.as_mut() {
        layout.page = Some(PageSize {
            width: 29.7,
            height: 21.0,
            unit: PageUnit::Centimeters,
        });
    }
    (map, report.diagnostics)
}

fn to_qgs_xml(map: &Map) -> qgis::QgsOutput {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples");
    let dir_str = dir.to_str().unwrap();
    qgis::to_qgs(map, &WriteOptions::new(dir_str), dir_str).expect("to_qgs 应成功")
}

#[test]
fn root_marker_line_polygon_project_and_serialize_xml() {
    let (map, diagnostics) = parse_and_project(vec![
        marker_element(
            41_000,
            "m1",
            simple_marker_slot(41_001, 0x0000_00FF, 8.0), // 红
            point_slot(41_003, 5.0, 6.0),
        ),
        line_element(
            42_000,
            "l1",
            simple_line_slot(42_001, 0x00FF_0000, 2.0), // 蓝
            polyline_slot(42_003, &[&[[2.0, 3.0], [7.0, 9.0], [10.0, 4.0]]]),
        ),
        polygon_element(
            43_000,
            "p1",
            simple_fill_slot(43_001, 0x0000_FF00), // 绿
            polygon_slot(
                43_003,
                &[&[
                    [12.0, 2.0],
                    [18.0, 2.0],
                    [18.0, 8.0],
                    [12.0, 8.0],
                    [12.0, 2.0],
                ]],
            ),
        ),
    ]);
    assert!(
        diagnostics
            .iter()
            .any(|d| d.contains("标记 1，折线 1，多边形 1")),
        "布局汇总诊断应包含新三类计数：{diagnostics:?}"
    );
    let layout = map.layout.as_ref().expect("应有布局");
    assert_eq!(layout.items.len(), 3, "诊断：{diagnostics:?}");

    match &layout.items[0] {
        LayoutItem::Marker(item) => {
            assert_eq!(item.name, "m1");
            assert_eq!((item.x, item.y), (5.0, 6.0));
            assert!(item.symbol.is_some());
        }
        other => panic!("期望 Marker：{other:?}"),
    }
    match &layout.items[1] {
        LayoutItem::Polyline(item) => {
            assert_eq!(item.name, "l1");
            assert_eq!(item.points, vec![[2.0, 3.0], [7.0, 9.0], [10.0, 4.0]]);
            assert!(item.symbol.is_some());
        }
        other => panic!("期望 Polyline：{other:?}"),
    }
    match &layout.items[2] {
        LayoutItem::Polygon(item) => {
            assert_eq!(item.name, "p1");
            assert_eq!(
                item.points,
                vec![[12.0, 2.0], [18.0, 2.0], [18.0, 8.0], [12.0, 8.0]]
            );
            assert!(item.symbol.is_some());
        }
        other => panic!("期望 Polygon：{other:?}"),
    }

    let project = to_qgs_xml(&map);
    let doc = Document::parse(&project.xml).expect("XML 应合法");
    let items: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("LayoutItem") && n.attribute("type") != Some("65638"))
        .collect();
    assert_eq!(items.len(), 3);

    // 1. Marker: x=5cm=50mm, y=(21-6)cm=150mm, referencePoint=4
    assert_eq!(items[0].attribute("type"), Some("65653"));
    assert_eq!(items[0].attribute("position"), Some("50,150,mm"));
    assert_eq!(items[0].attribute("referencePoint"), Some("4"));
    assert!(
        items[0]
            .children()
            .any(|c| c.has_tag_name("symbol") && c.attribute("type") == Some("marker"))
    );

    // 2. Polyline: bbox=[2..10, 3..9] => pos=(20, (21-9)*10=120), size=(80, 60)
    assert_eq!(items[1].attribute("type"), Some("65645"));
    assert_eq!(items[1].attribute("position"), Some("20,120,mm"));
    assert_eq!(items[1].attribute("size"), Some("80,60,mm"));
    assert_eq!(items[1].attribute("referencePoint"), Some("0"));
    assert!(
        items[1]
            .children()
            .any(|c| c.has_tag_name("symbol") && c.attribute("type") == Some("line"))
    );
    let line_nodes: Vec<_> = items[1]
        .descendants()
        .filter(|n| n.has_tag_name("node"))
        .map(|n| (n.attribute("x").unwrap(), n.attribute("y").unwrap()))
        .collect();
    assert_eq!(line_nodes, vec![("0", "60"), ("50", "0"), ("80", "50")]);

    // 3. Polygon: bbox=[12..18, 2..8] => pos=(120, 130), size=(60, 60)
    assert_eq!(items[2].attribute("type"), Some("65644"));
    assert_eq!(items[2].attribute("position"), Some("120,130,mm"));
    assert_eq!(items[2].attribute("size"), Some("60,60,mm"));
    assert_eq!(items[2].attribute("referencePoint"), Some("0"));
    assert!(
        items[2]
            .children()
            .any(|c| c.has_tag_name("symbol") && c.attribute("type") == Some("fill"))
    );
    let poly_nodes: Vec<_> = items[2]
        .descendants()
        .filter(|n| n.has_tag_name("node"))
        .map(|n| (n.attribute("x").unwrap(), n.attribute("y").unwrap()))
        .collect();
    assert_eq!(
        poly_nodes,
        vec![("0", "60"), ("60", "60"), ("60", "0"), ("0", "0")]
    );
}

#[test]
fn grouped_elements_and_backreference_do_not_duplicate_notes() {
    let (map, diagnostics) = parse_and_project(vec![
        marker_element(
            41_000,
            "root_m",
            simple_marker_slot(41_001, 0x0000_00FF, 6.0),
            point_slot(41_003, 1.0, 2.0),
        ),
        group_element(
            44_000,
            "grp",
            vec![
                entry(&MARKER_ELEMENT_CLASS_ID, 41_000),
                line_element(
                    45_000,
                    "grp_l",
                    simple_line_slot(45_001, 0x0000_0000, 1.0),
                    polyline_slot(45_003, &[&[[1.0, 1.0], [4.0, 5.0]]]),
                ),
                polygon_element(
                    46_000,
                    "grp_p",
                    simple_fill_slot(46_001, 0x00FF_FF00),
                    polygon_slot(46_003, &[&[[5.0, 5.0], [9.0, 5.0], [7.0, 9.0]]]),
                ),
            ],
        ),
    ]);
    let layout = map.layout.as_ref().expect("应有布局");
    assert_eq!(layout.items.len(), 3, "诊断：{diagnostics:?}");
    assert!(
        !diagnostics
            .iter()
            .any(|d| d.contains("不是本布局已投影的元素")),
        "回引已投影 MarkerElement 不应重复报未投影：{diagnostics:?}"
    );
}

#[test]
fn symbol_dimension_mismatch_and_null_or_backref_geometry() {
    let (map, diagnostics) = parse_and_project(vec![
        // Marker 回引一个非标记符号键（此键已由前面元素登记）会在 project_symbol 走回引分支 → symbol=None + 不可用诊断
        marker_element(
            41_000,
            "null_sym_m",
            null_slot(),
            point_slot(41_003, 3.0, 4.0),
        ),
        line_element(
            42_000,
            "null_sym_l",
            null_slot(),
            polyline_slot(42_003, &[&[[0.0, 0.0], [2.0, 2.0]]]),
        ),
        polygon_element(
            43_000,
            "null_sym_p",
            null_slot(),
            polygon_slot(43_003, &[&[[0.0, 0.0], [2.0, 0.0], [1.0, 2.0]]]),
        ),
        marker_element(
            44_000,
            "null_geom_m",
            simple_marker_slot(44_001, 0x0000_0000, 4.0),
            null_slot(),
        ),
        line_element(
            45_000,
            "ref_geom_l",
            simple_line_slot(45_001, 0x0000_0000, 1.0),
            entry(&POLYLINE_CLASS_ID, 42_003),
        ),
        polygon_element(
            46_000,
            "null_geom_p",
            simple_fill_slot(46_001, 0x0000_0000),
            null_slot(),
        ),
    ]);
    let layout = map.layout.as_ref().expect("应有布局");
    assert_eq!(
        layout.items.len(),
        3,
        "只有几何有效的 3 个元素进入模型，诊断：{diagnostics:?}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.contains("layout-marker-symbol-unavailable"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.contains("layout-polyline-symbol-unavailable"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.contains("layout-polygon-symbol-unavailable"))
    );
    assert!(diagnostics.iter().any(|d| d.contains("标记元素几何槽为空")));
    assert!(
        diagnostics
            .iter()
            .any(|d| d.contains("折线元素几何槽为回引"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.contains("多边形元素几何槽为空"))
    );

    let project = to_qgs_xml(&map);
    let doc = Document::parse(&project.xml).expect("XML 应合法");
    let layouts = doc
        .descendants()
        .find(|n| n.has_tag_name("Layouts"))
        .expect("应有 Layouts 段");
    let symbols: Vec<_> = layouts
        .descendants()
        .filter(|n| n.has_tag_name("symbol"))
        .map(|n| n.attribute("type").unwrap())
        .collect();
    assert_eq!(symbols, vec!["marker", "line", "fill"]);
    assert!(
        project
            .diagnostics
            .iter()
            .any(|d| d.code == "layout-marker-symbol-unavailable")
    );
    assert!(
        project
            .diagnostics
            .iter()
            .any(|d| d.code == "layout-polyline-symbol-unavailable")
    );
    assert!(
        project
            .diagnostics
            .iter()
            .any(|d| d.code == "layout-polygon-symbol-unavailable")
    );
}

#[test]
fn multi_path_polyline_and_multi_ring_polygon_keep_first_part() {
    let (map, diagnostics) = parse_and_project(vec![
        line_element(
            41_000,
            "multi_l",
            simple_line_slot(41_001, 0x0000_00FF, 1.0),
            polyline_slot(
                41_003,
                &[&[[1.0, 1.0], [5.0, 1.0]], &[[1.0, 4.0], [5.0, 4.0]]],
            ),
        ),
        polygon_element(
            42_000,
            "multi_p",
            simple_fill_slot(42_001, 0x0000_FF00),
            polygon_slot(
                42_003,
                &[
                    &[[10.0, 2.0], [16.0, 2.0], [16.0, 8.0], [10.0, 8.0]],
                    &[[12.0, 4.0], [14.0, 4.0], [14.0, 6.0], [12.0, 6.0]],
                ],
            ),
        ),
    ]);
    let layout = map.layout.as_ref().expect("应有布局");
    assert_eq!(layout.items.len(), 2);
    match &layout.items[0] {
        LayoutItem::Polyline(item) => assert_eq!(item.points.len(), 2),
        other => panic!("期望 Polyline：{other:?}"),
    }
    match &layout.items[1] {
        LayoutItem::Polygon(item) => assert_eq!(item.points.len(), 4),
        other => panic!("期望 Polygon：{other:?}"),
    }
    assert!(diagnostics.iter().any(|d| d.contains("含 2 条路径")));
    assert!(diagnostics.iter().any(|d| d.contains("含 2 个环")));
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("mxd2qgz-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("创建临时目录");
    dir
}

#[test]
#[ignore = "需要本机 /usr/bin/python3 与 PyQGIS"]
fn qgis_api_reads_back_graphics() {
    let _guard = crate::QGIS_API_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let (map, _) = parse_and_project(vec![
        marker_element(
            41_000,
            "m1",
            simple_marker_slot(41_001, 0x0000_00FF, 8.0),
            point_slot(41_003, 5.0, 6.0),
        ),
        line_element(
            42_000,
            "l1",
            simple_line_slot(42_001, 0x00FF_0000, 2.0),
            polyline_slot(42_003, &[&[[2.0, 3.0], [7.0, 9.0], [10.0, 4.0]]]),
        ),
        polygon_element(
            43_000,
            "p1",
            simple_fill_slot(43_001, 0x0000_FF00),
            polygon_slot(
                43_003,
                &[&[
                    [12.0, 2.0],
                    [18.0, 2.0],
                    [18.0, 8.0],
                    [12.0, 8.0],
                    [12.0, 2.0],
                ]],
            ),
        ),
    ]);
    let dir = temp_dir("qgis-layout-graphics");
    let qgz = dir.join("graphics.qgz");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples");
    qgis::write_project(&map, &qgz, &WriteOptions::new(src.to_str().unwrap()))
        .expect("写出 qgz 失败");

    let script =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis/verify_layout_graphics.py");
    let output = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(&qgz)
        .output()
        .expect("启动 python3 失败");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        output.status.success(),
        "QGIS API 读回失败:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
