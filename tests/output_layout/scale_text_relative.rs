//! ScaleText Relative / Custom 到 QGIS 动态表达式文本项的端到端测试。

use crate::qgis_layout_surrounds::{
    ROOT_MAP_KEY, common_prefix, entry, layout_xml_with_diagnostics, map_frame_element, null_slot,
    push_element, sample_maps, string, surround_element,
};
use mxd2qgz::maps::map_surround_family::SCALE_TEXT_CLASS_ID;
use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
use mxd2qgz::model::*;
use mxd2qgz::objects::number_format::NUMERIC_FORMAT_CLASS_ID;
use roxmltree::Document;

const MAP_FRAME_KEY: u32 = 31_007;
const SCALE_TEXT_RELATIVE: i32 = 1;
const SCALE_TEXT_CUSTOM: i32 = 2;
const ESRI_UNKNOWN_UNITS: i32 = 0;
const ESRI_INCHES: i32 = 1;
const ESRI_POINTS: i32 = 2;
const ESRI_MILES: i32 = 5;
const ESRI_CENTIMETERS: i32 = 8;
const ESRI_KILOMETERS: i32 = 10;
const ESRI_DECIMAL_DEGREES: i32 = 11;

fn numeric_format(key: u32, rounding_option: i32, rounding_value: i32, show_plus: i16) -> Vec<u8> {
    let mut bytes = entry(&NUMERIC_FORMAT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes()); // version
    bytes.extend(rounding_option.to_le_bytes());
    bytes.extend(rounding_value.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // AlignmentOption
    bytes.extend(0_i32.to_le_bytes()); // AlignmentWidth
    bytes.extend(1_i16.to_le_bytes()); // UseSeparator
    bytes.extend(0_i16.to_le_bytes()); // ZeroPad
    bytes.extend(show_plus.to_le_bytes()); // ShowPlusSign
    bytes
}

#[allow(clippy::too_many_arguments)]
fn scale_text_body(
    version: u16,
    map_key: Option<u32>,
    style: i32,
    page_units: i32,
    map_units: i32,
    page_label: &str,
    map_label: &str,
    number_format: &[u8],
    separator: Option<&str>,
) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend(common_prefix("比例文本", map_key));
    bytes.extend(style.to_le_bytes());
    bytes.extend(string("ignored"));
    bytes.extend(page_units.to_le_bytes());
    bytes.extend(map_units.to_le_bytes());
    bytes.extend(null_slot()); // ITextElement
    bytes.extend(string(page_label));
    bytes.extend(string(map_label));
    bytes.extend(number_format);
    if version >= 3 {
        bytes.extend(string(separator.unwrap_or(" = ")));
    }
    bytes
}

fn page_stream_with_surrounds(surrounds: Vec<Vec<u8>>) -> Vec<u8> {
    let frame = map_frame_element(MAP_FRAME_KEY, ROOT_MAP_KEY);
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(((1 + surrounds.len()) as u32).to_le_bytes());
    push_element(&mut page, &frame);
    for surround in surrounds {
        push_element(&mut page, &surround);
    }
    page
}

fn surround_entry(key: u32, body: Vec<u8>, bounds: [f64; 4]) -> Vec<u8> {
    let mut surround = entry(&SCALE_TEXT_CLASS_ID, key + 1);
    surround.extend(body);
    surround_element(key, &surround, &null_slot(), bounds)
}

#[test]
fn relative_and_custom_scale_text_project_and_write_qgis_expressions() {
    let relative = surround_entry(
        40_000,
        scale_text_body(
            3,
            Some(ROOT_MAP_KEY),
            SCALE_TEXT_RELATIVE,
            ESRI_CENTIMETERS,
            ESRI_KILOMETERS,
            "cm",
            "km",
            &numeric_format(40_050, 0, 2, 0),
            Some(" = "),
        ),
        [2.0, 1.0, 8.0, 2.0],
    );
    // Custom 样式 + 版本 <3（缺省 Separator = " = "）+ 单引号标签转义。
    let custom = surround_entry(
        41_000,
        scale_text_body(
            2,
            Some(ROOT_MAP_KEY),
            SCALE_TEXT_CUSTOM,
            ESRI_INCHES,
            ESRI_MILES,
            "in's",
            "mi",
            &null_slot(),
            None,
        ),
        [9.0, 1.0, 15.0, 2.0],
    );
    // 极小换算因子：pt → km（≈ 3.52777777778e-7），验证不被 6 位小数截断为 0。
    let tiny = surround_entry(
        42_000,
        scale_text_body(
            3,
            Some(ROOT_MAP_KEY),
            SCALE_TEXT_RELATIVE,
            ESRI_POINTS,
            ESRI_KILOMETERS,
            "pt",
            "km",
            &numeric_format(40_250, 1, 3, 1),
            Some(" => "),
        ),
        [16.0, 1.0, 22.0, 2.0],
    );
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&page_stream_with_surrounds(vec![relative, custom, tiny])),
    )
    .expect("解析样本 /Maps 与合成 /PageLayout");
    let layout = report.map.layout.as_ref().expect("布局应投影");
    assert_eq!(layout.items.len(), 4, "{:?}", layout.items);

    let LayoutItem::Text(rel) = &layout.items[1] else {
        panic!("预期动态文本项，得到 {:?}", layout.items[1]);
    };
    let rel_dyn = rel.dynamic_scale.as_ref().expect("应含 dynamic_scale");
    assert_eq!(rel_dyn.map_frame_index, Some(0));
    assert_eq!(rel_dyn.page_unit_label, "cm");
    assert_eq!(rel_dyn.map_unit_label, "km");
    assert_eq!(rel_dyn.separator, " = ");
    assert!((rel_dyn.scale_factor - 0.000_01).abs() < 1e-12);
    assert_eq!(rel_dyn.decimals, Some(2));

    let LayoutItem::Text(cust) = &layout.items[2] else {
        panic!("预期动态文本项，得到 {:?}", layout.items[2]);
    };
    let cust_dyn = cust.dynamic_scale.as_ref().expect("应含 dynamic_scale");
    assert_eq!(cust_dyn.separator, " = ");
    assert_eq!(cust_dyn.page_unit_label, "in's");
    assert!((cust_dyn.scale_factor - (0.0254 / 1609.344)).abs() < 1e-12);
    assert_eq!(cust_dyn.decimals, None);

    // 验证诊断：版本 <3 默认分隔符、RoundingOption 与 ShowPlusSign。
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.contains("版本 <3") && d.contains("\" = \"")),
        "{:?}",
        report.diagnostics
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.contains("RoundingOption=1") && d.contains("ShowPlusSign")),
        "{:?}",
        report.diagnostics
    );

    let rendered = layout_xml_with_diagnostics(Some(layout), Some(0), &[]).unwrap();
    let xml = rendered.xml.unwrap();
    let doc = Document::parse(&xml).unwrap();
    let map_node = doc
        .descendants()
        .find(|n| n.attribute("type") == Some("65639"))
        .expect("应写出地图项");
    assert_eq!(map_node.attribute("id"), Some("map-0"));
    assert!(map_node.attribute("uuid").is_some());

    let labels: Vec<&str> = doc
        .descendants()
        .filter(|n| n.attribute("type") == Some("65641"))
        .filter_map(|n| n.attribute("labelText"))
        .collect();
    assert_eq!(labels.len(), 3, "{labels:?}");
    assert_eq!(
        labels[0],
        "[% concat('1 cm = ', format_number(map_get(item_variables('map-0'), 'map_scale') * 0.00001, 2), ' km') %]"
    );
    assert!(
        labels[1].starts_with(
            "[% concat('1 in''s = ', format_number(map_get(item_variables('map-0'), 'map_scale') * "
        ),
        "单引号应按 QGIS 规则转义为双单引号: {}",
        labels[1]
    );
    assert!(
        labels[1].ends_with(", 2), ' mi') %]"),
        "decimals=None 默认按 2 位小数写出: {}",
        labels[1]
    );
    assert!(
        !labels[2].contains("* 0,"),
        "pt→km 换算因子不得被截断为 0: {}",
        labels[2]
    );
    assert!(
        labels[2].contains("* 0.000000352778, 3)"),
        "pt→km 应保留足够小数位: {}",
        labels[2]
    );
}

#[test]
fn unsupported_units_and_unbound_scale_text_emit_diagnostics_without_items() {
    let deg = surround_entry(
        43_000,
        scale_text_body(
            3,
            Some(ROOT_MAP_KEY),
            SCALE_TEXT_RELATIVE,
            ESRI_CENTIMETERS,
            ESRI_DECIMAL_DEGREES,
            "cm",
            "deg",
            &null_slot(),
            Some(" = "),
        ),
        [2.0, 1.0, 8.0, 2.0],
    );
    let unknown = surround_entry(
        44_000,
        scale_text_body(
            3,
            Some(ROOT_MAP_KEY),
            SCALE_TEXT_CUSTOM,
            ESRI_UNKNOWN_UNITS,
            ESRI_KILOMETERS,
            "u",
            "km",
            &null_slot(),
            Some(" = "),
        ),
        [9.0, 1.0, 15.0, 2.0],
    );
    let unbound = surround_entry(
        45_000,
        scale_text_body(
            3,
            None,
            SCALE_TEXT_RELATIVE,
            ESRI_CENTIMETERS,
            ESRI_KILOMETERS,
            "cm",
            "km",
            &null_slot(),
            Some(" = "),
        ),
        [16.0, 1.0, 22.0, 2.0],
    );
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&page_stream_with_surrounds(vec![deg, unknown, unbound])),
    )
    .expect("解析样本 /Maps 与合成 /PageLayout");
    let layout = report.map.layout.as_ref().expect("应保留地图框");
    assert_eq!(layout.items.len(), 1, "三个异常项均不应进入模型");
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.contains("esriDecimalDegrees") && d.contains("未投影")),
        "{:?}",
        report.diagnostics
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.contains("esriUnknownUnits") && d.contains("未投影")),
        "{:?}",
        report.diagnostics
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.contains("未绑定数据框") && d.contains("未投影")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn writer_skips_dynamic_scale_text_when_bound_map_missing() {
    let layout = Layout {
        name: Some("MissingMap".into()),
        page: Some(PageSize {
            width: 29.7,
            height: 21.0,
            unit: PageUnit::Centimeters,
        }),
        items: vec![LayoutItem::Text(TextItem {
            name: "动态比例".into(),
            text: String::new(),
            x: 2.0,
            y: 1.0,
            width: 6.0,
            height: 1.0,
            font: None,
            color: None,
            dynamic_scale: Some(DynamicScaleText {
                map_frame_index: Some(9),
                page_unit_label: "cm".into(),
                map_unit_label: "km".into(),
                separator: " = ".into(),
                scale_factor: 0.000_01,
                decimals: Some(2),
            }),
        })],
    };
    let rendered = layout_xml_with_diagnostics(Some(&layout), Some(0), &[]).unwrap();
    let xml = rendered.xml.unwrap();
    assert!(!xml.contains("type=\"65641\""), "{xml}");
    assert!(
        rendered.diagnostics.iter().any(
            |d| d.starts_with("layout-surround-partial:") && d.contains("没有可用的绑定地图项")
        ),
        "{:?}",
        rendered.diagnostics
    );
}

#[test]
#[ignore = "需要本机 /usr/bin/python3 中的 PyQGIS 4.4.1"]
fn qgis_api_evaluates_dynamic_scale_text_expression() {
    let _guard = crate::QGIS_API_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let temp = tempfile::tempdir().unwrap();
    let crs = CoordinateSystem {
        definition: "EPSG:3857".into(),
        projected: None,
        unknown_fields: vec![],
    };
    // 地图框宽 20 cm（0.2 m），范围宽 10000 m ⇒ 比例尺 1:50000 ⇒ 1 cm = 0.50 km。
    let extent = Extent {
        xmin: 0.0,
        ymin: 0.0,
        xmax: 10_000.0,
        ymax: 7_500.0,
    };
    let map = Map {
        name: Some("动态比例文本".into()),
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: vec![],
            crs: Some(crs.clone()),
            extent: Some(extent),
            unknown_fields: vec![],
        }],
        layout: Some(Layout {
            name: Some("Layout".into()),
            page: Some(PageSize {
                width: 29.7,
                height: 21.0,
                unit: PageUnit::Centimeters,
            }),
            items: vec![
                LayoutItem::MapFrame(MapFrameItem {
                    name: "地图框".into(),
                    map_frame_index: Some(0),
                    x: 2.0,
                    y: 2.0,
                    width: 20.0,
                    height: 15.0,
                    extent: Some(extent),
                    crs: Some(crs),
                }),
                LayoutItem::Text(TextItem {
                    name: "比例文本".into(),
                    text: String::new(),
                    x: 2.0,
                    y: 1.0,
                    width: 8.0,
                    height: 1.0,
                    font: None,
                    color: None,
                    dynamic_scale: Some(DynamicScaleText {
                        map_frame_index: Some(0),
                        page_unit_label: "cm".into(),
                        map_unit_label: "km".into(),
                        separator: " = ".into(),
                        scale_factor: 0.000_01,
                        decimals: Some(2),
                    }),
                }),
            ],
        }),
        unknown_fields: vec![],
    };
    let qgs_path = temp.path().join("dynamic_scale.qgs");
    mxd2qgz::output::qgis::write_project(
        &map,
        &qgs_path,
        &mxd2qgz::output::qgis::WriteOptions::new(temp.path().to_str().unwrap()),
    )
    .unwrap();
    let script = temp.path().join("verify_dynamic_scale.py");
    std::fs::write(
        &script,
        r#"import sys
from qgis.core import QgsApplication, QgsProject, QgsLayoutItemMap, QgsLayoutItemLabel

app = QgsApplication([], False)
app.initQgis()
project = QgsProject.instance()
assert project.read(sys.argv[1]), f"读取工程失败: {sys.argv[1]}"
layouts = project.layoutManager().layouts()
assert len(layouts) == 1, f"布局数量异常: {len(layouts)}"
layout = layouts[0]
maps = [item for item in layout.items() if isinstance(item, QgsLayoutItemMap)]
labels = [item for item in layout.items() if isinstance(item, QgsLayoutItemLabel)]
assert len(maps) == 1, f"地图项数量异常: {len(maps)}"
assert len(labels) == 1, f"标签项数量异常: {len(labels)}"
assert maps[0].id() == "map-0", f"地图项 id 错误: {maps[0].id()!r}"
current = labels[0].currentText()
print(f"map_id={maps[0].id()} scale={maps[0].scale():.2f} text={labels[0].text()!r} current={current!r}")
assert current == "1 cm = 0.50 km", f"动态求值错误: {current!r}"
app.exitQgis()
"#,
    )
    .unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(&qgs_path)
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
