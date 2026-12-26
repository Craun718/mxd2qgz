//! MapTitle、ScaleText、ScaleLine 与组内装饰框的投影、写出与 QGIS API 读回
//! 测试。
//!
//! 参考样本 `samples/测试底图.mxd` 的 `/PageLayout` 既没有 MapSurroundFrame
//! 也没有组元素，因此投影测试用合成流：`/Maps` 沿用样本（根 Map 键 29），
//! `/PageLayout` 含 1 个回引它的地图框、4 个根级装饰框（MapTitle、Absolute
//! ScaleText、Relative ScaleText、ScaleLine）与 1 个组，组内含 1 个经
//! IMapFrame 回引到根地图框的 Legend 装饰框。字段序依据
//! `docs/mxd-layout-surrounds-20261226.md`；合成输入只覆盖代码契约，不代表
//! 格式已在目标软件中验证。

use super::qgis_layout_surrounds::{
    ROOT_MAP_KEY, base_frame, common_prefix, crs, entry, layout, layout_xml_with_diagnostics,
    legend_body, map_frame, map_frame_element, null_slot, push_element, sample_maps, string,
    surround_element,
};
use mxd2qgz::maps::group_element::{GROUP_ELEMENT_CLASS_ID, GroupChild10_1};
use mxd2qgz::maps::map_surround::LEGEND_CLASS_ID;
use mxd2qgz::maps::map_surround_family::{
    MAP_TITLE_CLASS_ID, SCALE_LINE_CLASS_ID, SCALE_TEXT_CLASS_ID,
};
use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};
use mxd2qgz::model::*;
use mxd2qgz::output::qgis::to_qgs;
use roxmltree::Document;
use std::path::Path;

/// `esriScaleTextStyleEnum`（esriCarto.olb 10.1）：Absolute=0、Relative=1。
const SCALE_TEXT_ABSOLUTE: i32 = 0;
const SCALE_TEXT_RELATIVE: i32 = 1;
/// `esriUnits::esriMeters`。
const ESRI_METERS: i32 = 9;

/// 根地图框的对象键；样本 `/Maps` 的最高对象键约 2238，取空段。
const MAP_FRAME_KEY: u32 = 31_007;

/// MapTitle 体（自身版本 1）：只有共同前缀，名称字段就是标题文本。
fn map_title_body(title: &str, map_key: u32) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(common_prefix(title, Some(map_key)));
    bytes
}

/// ScaleText 体（自身版本 3）：共同前缀 + Style / Format / PageUnits /
/// MapUnits + 空 ITextElement + PageUnitLabel / MapUnitLabel + 空
/// INumberFormat + Separator。
fn scale_text_body(map_key: Option<u32>, style: i32) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    bytes.extend(common_prefix("比例文本", map_key));
    bytes.extend(style.to_le_bytes());
    bytes.extend(string("1:%s"));
    bytes.extend(2_i32.to_le_bytes()); // PageUnits
    bytes.extend(ESRI_METERS.to_le_bytes()); // MapUnits
    bytes.extend(null_slot()); // ITextElement
    bytes.extend(string("cm")); // PageUnitLabel
    bytes.extend(string("m")); // MapUnitLabel
    bytes.extend(null_slot()); // INumberFormat
    bytes.extend(string("/")); // Separator
    bytes
}

/// ScaleLine 体（自身 1、基类 6、中段 1、尾段 2；符号与数字格式槽为空）。
///
/// 基类段与填充比例尺子类同构：`base_double_a` 是 Division，
/// `base_shorts[0]` 是 Divisions，`base_int_a` 是 Units，`base_string` 是
/// UnitLabel。基类 ≥4 时 Division 由 `base_tail_double` 覆盖，0 表示回退到
/// `base_double_a`。
fn scale_line_body(map_key: u32, divisions: u16, units: i32, unit_label: &str) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(6_u16.to_le_bytes()); // 基类版本
    bytes.extend(common_prefix("比例线", Some(map_key)));
    bytes.extend(500.0_f64.to_le_bytes()); // base_double_a
    bytes.extend(divisions.to_le_bytes()); // Divisions
    bytes.extend(1_u16.to_le_bytes()); // DivisionsBeforeZero
    bytes.extend(0_u16.to_le_bytes()); // Subdivisions
    bytes.extend(units.to_le_bytes()); // base_int_a
    bytes.extend(string(unit_label)); // base_string
    bytes.extend(0_i32.to_le_bytes()); // base_int_b
    bytes.extend(2.0_f64.to_le_bytes()); // base_double_b
    bytes.extend(null_slot()); // label_symbol
    bytes.extend(0_i32.to_le_bytes()); // base_int_c
    bytes.extend(0_i32.to_le_bytes()); // base_int_d
    bytes.extend(3.0_f64.to_le_bytes()); // base_double_c
    bytes.extend(null_slot()); // second_symbol
    bytes.extend(null_slot()); // number_format
    bytes.extend(0_i32.to_le_bytes()); // base_tail_int
    bytes.extend(0.0_f64.to_le_bytes()); // base_tail_double：不覆盖 Division
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_a
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_b
    bytes.extend(1_u16.to_le_bytes()); // 中段版本
    bytes.extend(null_slot()); // LineSymbol
    bytes.extend(2_u16.to_le_bytes()); // 尾段版本
    bytes.extend(null_slot()); // tail_symbol_a
    bytes.extend(null_slot()); // tail_symbol_b
    bytes.extend(5.0_f64.to_le_bytes()); // DivisionMarkHeight
    bytes.extend(2.0_f64.to_le_bytes()); // SubdivisionMarkHeight
    bytes.extend(0_i32.to_le_bytes()); // MarkPosition
    bytes.extend(5_i32.to_le_bytes()); // MarkFrequency
    bytes
}

/// 组元素（版本 2，无几何槽）：ElementProperties v0 + 子元素 + BaseFrameElement。
fn group_element(key: u32, children: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = entry(&GROUP_ELEMENT_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes()); // ElementProperties v0
    for _ in 0..2 {
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0; 4 + 16]);
    bytes.extend((children.len() as u32).to_le_bytes());
    for child in children {
        bytes.extend(child);
    }
    bytes.extend(base_frame());
    bytes
}

/// 合成 `/PageLayout`：地图框 + MapTitle + 两个 ScaleText + ScaleLine + 组。
fn page_stream() -> Vec<u8> {
    let frame = map_frame_element(MAP_FRAME_KEY, ROOT_MAP_KEY);
    let mut surround = entry(&MAP_TITLE_CLASS_ID, 31_021);
    surround.extend(map_title_body("测试地图标题", ROOT_MAP_KEY));
    let title = surround_element(31_020, &surround, &null_slot(), [20.0, 18.0, 27.0, 19.5]);
    let mut surround = entry(&SCALE_TEXT_CLASS_ID, 31_023);
    surround.extend(scale_text_body(None, SCALE_TEXT_ABSOLUTE));
    let absolute = surround_element(
        31_022,
        &surround,
        &entry(&MAP_FRAME_CLASS_ID, MAP_FRAME_KEY),
        [2.0, 1.0, 7.0, 2.0],
    );
    let mut surround = entry(&SCALE_TEXT_CLASS_ID, 31_025);
    surround.extend(scale_text_body(Some(ROOT_MAP_KEY), SCALE_TEXT_RELATIVE));
    let relative = surround_element(31_024, &surround, &null_slot(), [8.0, 1.0, 13.0, 2.0]);
    let mut surround = entry(&SCALE_LINE_CLASS_ID, 31_027);
    surround.extend(scale_line_body(ROOT_MAP_KEY, 3, ESRI_METERS, "米"));
    let line = surround_element(31_026, &surround, &null_slot(), [14.0, 1.0, 19.0, 2.0]);
    let mut legend = entry(&LEGEND_CLASS_ID, 31_031);
    legend.extend(legend_body("组内图例", None, "组内图例标题"));
    let inner = surround_element(
        31_030,
        &legend,
        &entry(&MAP_FRAME_CLASS_ID, MAP_FRAME_KEY),
        [23.0, 10.0, 28.0, 19.0],
    );
    let group = group_element(31_029, &[inner]);

    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(6_u32.to_le_bytes());
    push_element(&mut page, &frame);
    push_element(&mut page, &title);
    push_element(&mut page, &absolute);
    push_element(&mut page, &relative);
    push_element(&mut page, &line);
    push_element(&mut page, &group);
    page
}

/// 投影：MapTitle → 文本；Absolute ScaleText → Numeric 比例尺；ScaleLine →
/// 线刻度比例尺；Relative ScaleText 只保留诊断；组内装饰框经 IMapFrame 回引
/// 根地图框解析到数据框 0。投影顺序为根地图框 → 组（递归）→ 根装饰框。
#[test]
fn title_scale_text_scale_line_and_group_surround_project() {
    let report =
        mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&sample_maps(), Some(&page_stream()))
            .expect("解析样本 /Maps 与合成 /PageLayout");
    let parsed = report.page_layout.expect("页面布局应解析");
    assert_eq!(
        parsed.surround_frames.len(),
        4,
        "stop={:?} diagnostics={:?}",
        parsed.stop,
        report.diagnostics
    );
    assert_eq!(parsed.groups.len(), 1);
    assert!(matches!(
        &parsed.groups[0].children[..],
        [GroupChild10_1::SurroundFrame(_)]
    ));

    let layout = report
        .map
        .layout
        .as_ref()
        .unwrap_or_else(|| panic!("布局应投影：{:?}", report.diagnostics));
    assert_eq!(layout.items.len(), 5, "{:?}", layout.items);
    assert!(matches!(layout.items[0], LayoutItem::MapFrame(_)));

    let LayoutItem::Legend(legend) = &layout.items[1] else {
        panic!("组内装饰框应投影为图例，得到 {:?}", layout.items[1]);
    };
    assert_eq!(legend.name, "组内图例");
    assert_eq!(
        legend.map_frame_index,
        Some(0),
        "组内 IMapFrame 回引 → 根地图框 31007 → IMap 键 29 → 数据框 0"
    );
    assert_eq!(legend.title.as_deref(), Some("组内图例标题"));
    assert_eq!(
        (legend.x, legend.y, legend.width, legend.height),
        (23.0, 10.0, 5.0, 9.0)
    );

    let LayoutItem::Text(text) = &layout.items[2] else {
        panic!("MapTitle 应投影为文本，得到 {:?}", layout.items[2]);
    };
    assert_eq!(text.name, "测试地图标题");
    assert_eq!(text.text, "测试地图标题", "共同前缀的名称字段就是标题文本");
    assert_eq!(
        (text.x, text.y, text.width, text.height),
        (20.0, 18.0, 7.0, 1.5)
    );
    assert_eq!(text.font, None);
    assert_eq!(text.color, None);

    let LayoutItem::ScaleBar(numeric) = &layout.items[3] else {
        panic!(
            "Absolute ScaleText 应投影为比例尺，得到 {:?}",
            layout.items[3]
        );
    };
    assert_eq!(numeric.name, "比例文本");
    assert_eq!(numeric.style, ScaleBarStyle::Numeric);
    assert_eq!(
        numeric.map_frame_index,
        Some(0),
        "IMapFrame 回引 → 根地图框 → 数据框 0"
    );
    assert_eq!(
        (numeric.x, numeric.y, numeric.width, numeric.height),
        (2.0, 1.0, 5.0, 1.0)
    );
    assert_eq!(numeric.divisions, None);
    assert_eq!(numeric.units, None);
    assert_eq!(numeric.unit_label, None);
    assert_eq!(numeric.division, None);

    let LayoutItem::ScaleBar(line) = &layout.items[4] else {
        panic!("ScaleLine 应投影为比例尺，得到 {:?}", layout.items[4]);
    };
    assert_eq!(line.name, "比例线");
    assert_eq!(line.style, ScaleBarStyle::LineTicksMiddle);
    assert_eq!(line.map_frame_index, Some(0));
    assert_eq!(
        (line.x, line.y, line.width, line.height),
        (14.0, 1.0, 5.0, 1.0)
    );
    assert_eq!(line.divisions, Some(3));
    assert_eq!(line.units.as_deref(), Some("esriMeters"));
    assert_eq!(line.unit_label.as_deref(), Some("米"));
    assert_eq!(line.division, Some(500.0));

    // Relative 样式只保留诊断；Absolute 附带未写出字段的说明。
    let notes: Vec<&str> = report
        .diagnostics
        .iter()
        .map(String::as_str)
        .filter(|diagnostic| diagnostic.contains("布局元素键 3102"))
        .collect();
    assert!(
        notes
            .iter()
            .any(|note| note.contains("ScaleText 样式 1 的格式语义未闭合")),
        "{notes:?}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note.contains("ScaleText 为 Absolute 样式") && note.contains("Separator")),
        "{notes:?}"
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("文本 1，图例 1，比例尺 2")),
        "{:?}",
        report.diagnostics
    );
}

fn text_item() -> TextItem {
    TextItem {
        name: "测试地图标题".into(),
        text: "测试地图标题".into(),
        x: 20.0,
        y: 18.0,
        width: 7.0,
        height: 1.5,
        font: None,
        color: None,
    }
}

fn numeric_scalebar_item() -> ScaleBarItem {
    ScaleBarItem {
        name: "比例文本".into(),
        x: 2.0,
        y: 1.0,
        width: 5.0,
        height: 1.0,
        map_frame_index: Some(0),
        style: ScaleBarStyle::Numeric,
        divisions: None,
        units: None,
        unit_label: None,
        division: None,
    }
}

fn line_scalebar_item() -> ScaleBarItem {
    ScaleBarItem {
        name: "比例线".into(),
        x: 14.0,
        y: 1.0,
        width: 5.0,
        height: 1.0,
        map_frame_index: Some(0),
        style: ScaleBarStyle::LineTicksMiddle,
        divisions: Some(3),
        units: Some("esriMeters".into()),
        unit_label: Some("米".into()),
        division: Some(500.0),
    }
}

/// 写出：`style` 按源类别写 `Numeric` / `Line Ticks Middle`；Numeric 不写
/// 单位与分划属性；线刻度比例尺写单位、分划数与单位标签；MapTitle 写为
/// `labelText`。
#[test]
fn scale_bar_styles_and_title_write_qgis_xml() {
    let layout = layout(vec![
        LayoutItem::MapFrame(map_frame()),
        LayoutItem::Text(text_item()),
        LayoutItem::ScaleBar(numeric_scalebar_item()),
        LayoutItem::ScaleBar(line_scalebar_item()),
    ]);
    let rendered = layout_xml_with_diagnostics(Some(&layout), Some(0), &[]).unwrap();
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let scalebars: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .collect();
    assert_eq!(scalebars.len(), 2);
    let numeric = scalebars[0];
    assert_eq!(numeric.attribute("style"), Some("Numeric"));
    assert_eq!(
        numeric.attribute("mapUuid"),
        Some("{5d2a7b1c-0000-4000-8000-000000000000}")
    );
    for attribute in [
        "unitType",
        "numSegments",
        "unitLabelString",
        "segmentSizeMode",
    ] {
        assert!(
            numeric.attribute(attribute).is_none(),
            "Numeric 比例尺不应写 {attribute}"
        );
    }
    let line = scalebars[1];
    assert_eq!(line.attribute("style"), Some("Line Ticks Middle"));
    assert_eq!(
        line.attribute("mapUuid"),
        Some("{5d2a7b1c-0000-4000-8000-000000000000}")
    );
    assert_eq!(line.attribute("unitType"), Some("meters"));
    assert_eq!(line.attribute("numSegments"), Some("3"));
    assert_eq!(line.attribute("unitLabelString"), Some("米"));
    // 具体单位下 Division 以地图单位保存，写出层无法换算，按适应宽度交由 QGIS 取整。
    assert_eq!(line.attribute("segmentSizeMode"), Some("1"));
    assert!(
        rendered.diagnostics.iter().any(|diagnostic| diagnostic
            .starts_with("layout-surround-partial: 比例尺 3 的源分划长度 500")),
        "{:?}",
        rendered.diagnostics
    );

    let labels: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65641"))
        .collect();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].attribute("labelText"), Some("测试地图标题"));
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.starts_with("layout-text-font-unavailable: 文本项 1")),
        "{:?}",
        rendered.diagnostics
    );
}

/// 经 `to_qgs` 写出完整工程：文本与两种样式的比例尺进入 `<Layouts>`，诊断码
/// 经登记表保留。
#[test]
fn project_write_includes_title_and_scale_items() {
    let map = Map {
        name: None,
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: vec![],
            crs: Some(crs()),
            extent: None,
            unknown_fields: vec![],
        }],
        layout: Some(layout(vec![
            LayoutItem::MapFrame(map_frame()),
            LayoutItem::Text(text_item()),
            LayoutItem::ScaleBar(numeric_scalebar_item()),
            LayoutItem::ScaleBar(line_scalebar_item()),
        ])),
        unknown_fields: vec![],
    };
    let rendered = to_qgs(
        &map,
        &mxd2qgz::output::qgis::WriteOptions::new("/tmp/source"),
        "/tmp/output",
    )
    .unwrap();
    for expected in [
        "style=\"Numeric\"",
        "style=\"Line Ticks Middle\"",
        "labelText=\"测试地图标题\"",
    ] {
        assert!(rendered.xml.contains(expected), "缺少 {expected}");
    }
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect();
    assert!(codes.contains(&"layout-surround-partial"), "{codes:?}");
    assert!(codes.contains(&"layout-text-font-unavailable"), "{codes:?}");
    assert!(
        !codes.contains(&"style-diagnostic"),
        "布局诊断码应全部登记：{codes:?}"
    );
}

/// QGIS API 实测：写出的 MapTitle 文本与 Numeric / Line Ticks Middle 比例尺能被
/// `QgsProject.read()` 读回，样式字符串、绑定、分划数、单位、单位标签与文本
/// 一致，并且三者在渲染页上有像素。运行 `cargo test --test output qgis_api --
/// --ignored --nocapture`。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_title_and_scale_items() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis");
    let map = Map {
        name: None,
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: vec![LayerNode::Layer(Layer {
                name: "points".into(),
                source_offset: None,
                visible: true,
                kind: LayerKind::Vector,
                source: Some(DataSource {
                    provider: Some("Shapefile".into()),
                    path: Some("data/points.shp".into()),
                    connection: None,
                    workspace_factory: None,
                    unknown_fields: vec![],
                }),
                raster_band_sources: vec![],
                drawing: None,
                raster_drawing: None,
                labeling: None,
                crs: Some(crs()),
                extent: Some(Extent {
                    xmin: 0.,
                    ymin: 0.,
                    xmax: 10.,
                    ymax: 10.,
                }),
                unknown_fields: vec![],
            })],
            crs: Some(crs()),
            extent: Some(Extent {
                xmin: 0.,
                ymin: 0.,
                xmax: 10.,
                ymax: 10.,
            }),
            unknown_fields: vec![],
        }],
        layout: Some(layout(vec![
            LayoutItem::MapFrame(map_frame()),
            LayoutItem::Text(text_item()),
            LayoutItem::ScaleBar(numeric_scalebar_item()),
            LayoutItem::ScaleBar(line_scalebar_item()),
        ])),
        unknown_fields: vec![],
    };
    mxd2qgz::output::qgis::write_project(
        &map,
        &temp.path().join("scale_title.qgs"),
        &mxd2qgz::output::qgis::WriteOptions::new(fixtures.to_str().unwrap()),
    )
    .unwrap();
    let script = temp.path().join("verify_layout_scale_title.py");
    std::fs::write(
        &script,
        include_str!("../fixtures/qgis/verify_layout_scale_title.py"),
    )
    .unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(temp.path().join("scale_title.qgs"))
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
