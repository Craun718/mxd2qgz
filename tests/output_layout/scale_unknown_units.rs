//! `esriUnknownUnits`（0）按绑定数据框坐标系单位解析与固定分划写出测试。
//!
//! 覆盖：
//! - 投影层：`AlternatingScaleBar` 与 `ScaleLine` 在 `Units = 0` 下绑定/未绑定
//!   数据框时的解析与诊断，以及具体单位（如 `esriMeters`）不被覆盖；
//! - 写出层：`esriUnknownUnits` 配合已解析的 `esriMeters`/`esriFeet`/
//!   `esriDecimalDegrees` 写出对应 `unitType` 与 `segmentSizeMode="0"`；
//!   解析为 QGIS 无对应的 `esriYards` 或分划值无效时保守退回适应宽度并诊断；
//!   未解析时保持既有 `unitType="unknown"` 行为。

use crate::qgis_layout_surrounds::{
    ROOT_MAP_KEY, common_prefix, entry, layout_xml_with_diagnostics, map_frame_element, null_slot,
    push_element, sample_maps, string, surround_element,
};
use mxd2qgz::maps::map_surround_family::{SCALE_LINE_CLASS_ID, SINGLE_DIVISION_SCALEBAR_CLASS_ID};
use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
use mxd2qgz::model::*;
use roxmltree::Document;

const MAP_FRAME_KEY: u32 = 31_007;
const ESRI_UNKNOWN_UNITS: i32 = 0;
const ESRI_METERS: i32 = 9;

fn single_division_bar_body(
    name: &str,
    map_key: Option<u32>,
    units: i32,
    division: f64,
) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec(); // own version
    bytes.extend(6_u16.to_le_bytes()); // base version
    bytes.extend(common_prefix(name, map_key));
    bytes.extend(division.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes()); // Divisions
    bytes.extend(0_u16.to_le_bytes()); // DivisionsBeforeZero
    bytes.extend(2_u16.to_le_bytes()); // Subdivisions
    bytes.extend(units.to_le_bytes());
    bytes.extend(string("m")); // UnitLabel
    bytes.extend(0_i32.to_le_bytes()); // UnitLabelPosition
    bytes.extend(0.0_f64.to_le_bytes()); // UnitLabelGap
    bytes.extend(null_slot()); // label_symbol
    bytes.extend(3_i32.to_le_bytes()); // LabelFrequency
    bytes.extend(0_i32.to_le_bytes()); // LabelPosition
    bytes.extend(0.0_f64.to_le_bytes()); // LabelGap
    bytes.extend(null_slot()); // second_symbol
    bytes.extend(null_slot()); // NumberFormat
    bytes.extend(0_i32.to_le_bytes()); // ResizeHint (v3)
    bytes.extend(0.0_f64.to_le_bytes()); // tail_double (v4)
    bytes.extend(0_u16.to_le_bytes()); // tail_short_a (v5)
    bytes.extend(0_u16.to_le_bytes()); // tail_short_b (v6)
    // mid section (SingleDivision: 1 fill symbol)
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(5.0_f64.to_le_bytes());
    bytes.extend(null_slot());
    // tail section (v2)
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(null_slot()); // DivisionMarkSymbol
    bytes.extend(null_slot()); // SubdivisionMarkSymbol
    bytes.extend(5.0_f64.to_le_bytes()); // DivisionMarkHeight
    bytes.extend(2.0_f64.to_le_bytes()); // SubdivisionMarkHeight
    bytes.extend(2_i32.to_le_bytes()); // MarkPosition = Middle
    bytes.extend(3_i32.to_le_bytes()); // MarkFrequency = Divisions
    bytes
}

fn scale_line_body(name: &str, map_key: Option<u32>, units: i32, division: f64) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec(); // own version
    bytes.extend(6_u16.to_le_bytes()); // base version
    bytes.extend(common_prefix(name, map_key));
    bytes.extend(division.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes()); // Divisions
    bytes.extend(0_u16.to_le_bytes()); // DivisionsBeforeZero
    bytes.extend(2_u16.to_le_bytes()); // Subdivisions
    bytes.extend(units.to_le_bytes());
    bytes.extend(string("m")); // UnitLabel
    bytes.extend(0_i32.to_le_bytes()); // UnitLabelPosition
    bytes.extend(0.0_f64.to_le_bytes()); // UnitLabelGap
    bytes.extend(null_slot()); // label_symbol
    bytes.extend(3_i32.to_le_bytes()); // LabelFrequency
    bytes.extend(0_i32.to_le_bytes()); // LabelPosition
    bytes.extend(0.0_f64.to_le_bytes()); // LabelGap
    bytes.extend(null_slot()); // second_symbol
    bytes.extend(null_slot()); // NumberFormat
    bytes.extend(0_i32.to_le_bytes()); // ResizeHint (v3)
    bytes.extend(0.0_f64.to_le_bytes()); // tail_double (v4)
    bytes.extend(0_u16.to_le_bytes()); // tail_short_a (v5)
    bytes.extend(0_u16.to_le_bytes()); // tail_short_b (v6)
    // mid section (ScaleLine: 1 line symbol)
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(null_slot());
    // tail section (v2)
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(null_slot()); // 分划刻度符号
    bytes.extend(null_slot()); // 细分刻度符号
    bytes.extend(5.0_f64.to_le_bytes()); // DivisionMarkHeight
    bytes.extend(2.0_f64.to_le_bytes()); // SubdivisionMarkHeight
    bytes.extend(2_i32.to_le_bytes()); // MarkPosition = Middle
    bytes.extend(3_i32.to_le_bytes()); // MarkFrequency = Divisions
    bytes
}

fn synthetic_page_layout(surrounds: Vec<(&[u8; 16], u32, u32, Vec<u8>)>) -> Vec<u8> {
    let mut bytes = entry(&PAGE_LAYOUT_CLASS_ID, 1);
    bytes.extend(9_u16.to_le_bytes()); // version
    bytes.extend([0; 4]);
    bytes.extend(((1 + surrounds.len()) as u32).to_le_bytes());
    let map_frame = map_frame_element(MAP_FRAME_KEY, ROOT_MAP_KEY);
    push_element(&mut bytes, &map_frame);
    for (idx, (clsid, frame_key, body_key, body)) in surrounds.into_iter().enumerate() {
        let y = 1.0 + idx as f64 * 2.0;
        let x0 = 2.0;
        let x1 = 10.0;
        let y1 = y + 1.0;
        let mut surround = entry(clsid, body_key);
        surround.extend(body);
        let frame = surround_element(frame_key, &surround, &null_slot(), [x0, y, x1, y1]);
        push_element(&mut bytes, &frame);
    }
    bytes
}

fn base_layout(items: Vec<LayoutItem>) -> Layout {
    Layout {
        name: Some("UnknownUnitsLayout".into()),
        page: Some(PageSize {
            width: 29.7,
            height: 21.0,
            unit: PageUnit::Centimeters,
        }),
        items,
    }
}

fn scalebar_item(
    units: Option<&str>,
    resolved: Option<&str>,
    division: Option<f64>,
) -> ScaleBarItem {
    ScaleBarItem {
        name: "比例尺".into(),
        x: 2.0,
        y: 1.0,
        width: 10.0,
        height: 1.5,
        map_frame_index: Some(0),
        style: ScaleBarStyle::Bar(ScaleBarSegments {
            divisions_before_zero: Some(0),
            subdivisions: Some(2),
        }),
        divisions: Some(4),
        units: units.map(str::to_owned),
        resolved_map_units: resolved.map(str::to_owned),
        unit_label: Some("u".into()),
        division,
        labels: None,
    }
}

#[test]
fn resolved_unknown_units_write_fixed_division_with_qgis_unit_type() {
    for (resolved, expected_unit_type) in [
        ("esriMeters", "meters"),
        ("esriFeet", "feet"),
        ("esriDecimalDegrees", "degrees"),
        ("esriKilometers", "km"),
    ] {
        let rendered = layout_xml_with_diagnostics(
            Some(&base_layout(vec![LayoutItem::ScaleBar(scalebar_item(
                Some("esriUnknownUnits"),
                Some(resolved),
                Some(250.0),
            ))])),
            Some(0),
            &[],
        )
        .unwrap();
        let xml = rendered.xml.unwrap();
        let doc = Document::parse(&xml).unwrap();
        let bar = doc
            .descendants()
            .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65646"))
            .unwrap();
        assert_eq!(bar.attribute("unitType"), Some(expected_unit_type));
        assert_eq!(bar.attribute("segmentSizeMode"), Some("0"));
        assert_eq!(bar.attribute("numUnitsPerSegment"), Some("250"));
        assert_eq!(bar.attribute("numMapUnitsPerScaleBarUnit"), Some("1"));
        assert!(
            !rendered.diagnostics.iter().any(|d| d.contains("分划")),
            "unexpected diagnostic for {resolved}: {:?}",
            rendered.diagnostics
        );
    }
}

#[test]
fn concrete_units_write_fixed_division_matching_unit_type() {
    // 10.1 Map.dll 0x7944bea0 证明 IScaleBar::Division 以 IScaleBar::Units 保存，
    // 非 Map.Units；只要单位成功映射到 QGIS unitType 且分划有限正数，即直接写出。
    for (esri_unit, expected_unit_type, division) in [
        ("esriKilometers", "km", 5.0),
        ("esriMeters", "meters", 500.0),
        ("esriMiles", "mi", 2.5),
    ] {
        let rendered = layout_xml_with_diagnostics(
            Some(&base_layout(vec![LayoutItem::ScaleBar(scalebar_item(
                Some(esri_unit),
                None,
                Some(division),
            ))])),
            Some(0),
            &[],
        )
        .unwrap();
        let doc = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
        let bar = doc
            .descendants()
            .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65646"))
            .unwrap();
        assert_eq!(bar.attribute("unitType"), Some(expected_unit_type));
        assert_eq!(bar.attribute("segmentSizeMode"), Some("0"));
        assert_eq!(
            bar.attribute("numUnitsPerSegment"),
            Some(division.to_string().as_str())
        );
        assert_eq!(bar.attribute("numMapUnitsPerScaleBarUnit"), Some("1"));
        assert!(
            !rendered.diagnostics.iter().any(|d| d.contains("分划")),
            "unexpected diagnostic for {esri_unit}: {:?}",
            rendered.diagnostics
        );
    }
}

#[test]
fn resolved_unsupported_qgis_unit_or_invalid_division_falls_back_conservatively() {
    // esriYards 在 QGIS unitType 中没有对应项，不得把 yard 数值按米写成固定分划。
    let rendered = layout_xml_with_diagnostics(
        Some(&base_layout(vec![LayoutItem::ScaleBar(scalebar_item(
            Some("esriUnknownUnits"),
            Some("esriYards"),
            Some(100.0),
        ))])),
        Some(0),
        &[],
    )
    .unwrap();
    let doc = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let bar = doc
        .descendants()
        .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65646"))
        .unwrap();
    assert!(bar.attribute("unitType").is_none());
    assert_eq!(bar.attribute("segmentSizeMode"), Some("1"));
    assert!(bar.attribute("numUnitsPerSegment").is_none());
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|d| d.contains("esriUnknownUnits")
                && d.contains("esriYards")
                && d.contains("unitType")),
        "{:?}",
        rendered.diagnostics
    );

    // 无效分划值即使单位已解析，也必须退回适应宽度并诊断。
    for bad_division in [Some(0.0), Some(-5.0), Some(f64::NAN), None] {
        let rendered = layout_xml_with_diagnostics(
            Some(&base_layout(vec![LayoutItem::ScaleBar(scalebar_item(
                Some("esriUnknownUnits"),
                Some("esriMeters"),
                bad_division,
            ))])),
            Some(0),
            &[],
        )
        .unwrap();
        let doc = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
        let bar = doc
            .descendants()
            .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65646"))
            .unwrap();
        assert_eq!(bar.attribute("unitType"), Some("meters"));
        assert_eq!(bar.attribute("segmentSizeMode"), Some("1"));
        assert!(bar.attribute("numUnitsPerSegment").is_none());
        assert!(
            rendered
                .diagnostics
                .iter()
                .any(|d| d.contains("分划长度未读到或不是有限正数")),
            "{:?}",
            rendered.diagnostics
        );
    }
}

#[test]
fn projection_resolves_unknown_units_from_sample_map_and_keeps_concrete_units() {
    let maps = sample_maps();
    let page_layout = synthetic_page_layout(vec![
        (
            &SINGLE_DIVISION_SCALEBAR_CLASS_ID,
            32_001,
            32_011,
            single_division_bar_body("绑定填充", Some(ROOT_MAP_KEY), ESRI_UNKNOWN_UNITS, 500.0),
        ),
        (
            &SCALE_LINE_CLASS_ID,
            32_301,
            32_311,
            scale_line_body("绑定线刻度", Some(ROOT_MAP_KEY), ESRI_UNKNOWN_UNITS, 250.0),
        ),
        (
            &SCALE_LINE_CLASS_ID,
            32_601,
            32_611,
            scale_line_body("未绑定线刻度", None, ESRI_UNKNOWN_UNITS, 250.0),
        ),
        (
            &SCALE_LINE_CLASS_ID,
            32_901,
            32_911,
            scale_line_body("具体米", Some(ROOT_MAP_KEY), ESRI_METERS, 250.0),
        ),
    ]);
    let parsed = parse_mxd_streams_10_1(&maps, Some(&page_layout)).unwrap();
    let sample_crs_unit = parsed
        .map
        .frames
        .first()
        .and_then(|frame| frame.crs.as_ref())
        .map(|crs| crs.definition.as_str());
    let layout = parsed.map.layout.as_ref().expect("布局应已投影");
    let bars: Vec<&ScaleBarItem> = layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::ScaleBar(bar) => Some(bar),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), 4);

    // 源单位字段始终保留原值。
    assert_eq!(bars[0].units.as_deref(), Some("esriUnknownUnits"));
    assert_eq!(bars[1].units.as_deref(), Some("esriUnknownUnits"));
    assert_eq!(bars[2].units.as_deref(), Some("esriUnknownUnits"));
    assert_eq!(bars[3].units.as_deref(), Some("esriMeters"));

    // 未绑定数据框与具体源单位都不解析 resolved_map_units。
    assert_eq!(bars[2].resolved_map_units, None);
    assert_eq!(bars[3].resolved_map_units, None);
    assert!(
        parsed
            .diagnostics
            .iter()
            .any(|d| d.contains("未绑定数据框") && d.contains("esriUnknownUnits")),
        "{:?}",
        parsed.diagnostics
    );

    // 样本若含已知 WKT 单位，两个绑定比例尺必须解析出同一单位并留下静态取证说明。
    if let Some(def) = sample_crs_unit {
        if def.starts_with("PROJCS[") || def.starts_with("GEOGCS[") {
            assert_eq!(bars[0].resolved_map_units, bars[1].resolved_map_units);
            if let Some(resolved) = bars[0].resolved_map_units.as_deref() {
                assert!(
                    parsed
                        .diagnostics
                        .iter()
                        .any(|d| d.contains("0x7944ca20") && d.contains(resolved)),
                    "{:?}",
                    parsed.diagnostics
                );
            }
        }
    }
}
