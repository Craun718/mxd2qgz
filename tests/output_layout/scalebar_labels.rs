//! `IScaleBar` 剩余标签属性与 `<numericFormat id="basic">` 的端到端测试。
//!
//! 覆盖 `ScaleBarStyle::Bar` 与 `ScaleBarStyle::LineTicks` 两条路径：
//! 14 个 `esriScaleBarPos`、`esriVertPosEnum`（0..4 及越界）、`LabelGap` 磅→毫米及负值/NaN、
//! `NumericFormat` 与 `<numericFormat id="basic">` 非自闭合 XML、`UnitLabelGap`/`LabelFrequency`
//! 诊断，以及 PyQGIS 4.4.1 读回测试（`#[ignore]`）。

use crate::qgis_layout_surrounds::{
    ROOT_MAP_KEY, common_prefix, entry, layout_xml_with_diagnostics, map_frame_element, null_slot,
    push_element, sample_maps, string, surround_element,
};
use mxd2qgz::maps::map_surround_family::{SCALE_LINE_CLASS_ID, SINGLE_DIVISION_SCALEBAR_CLASS_ID};
use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
use mxd2qgz::model::*;
use mxd2qgz::objects::number_format::NUMERIC_FORMAT_CLASS_ID;
use roxmltree::Document;

const MAP_FRAME_KEY: u32 = 31_007;
const ESRI_METERS: i32 = 9;

#[allow(clippy::too_many_arguments)]
fn numeric_format_slot(
    key: u32,
    rounding_option: i32,
    rounding_value: i32,
    align_option: i32,
    align_width: i32,
    use_sep: i16,
    zero_pad: i16,
    show_plus: i16,
) -> Vec<u8> {
    let mut bytes = entry(&NUMERIC_FORMAT_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rounding_option.to_le_bytes());
    bytes.extend(rounding_value.to_le_bytes());
    bytes.extend(align_option.to_le_bytes());
    bytes.extend(align_width.to_le_bytes());
    bytes.extend(use_sep.to_le_bytes());
    bytes.extend(zero_pad.to_le_bytes());
    bytes.extend(show_plus.to_le_bytes());
    bytes
}

#[allow(clippy::too_many_arguments)]
fn single_division_bar_body(
    unit_label_pos: i32,
    unit_label_gap: f64,
    label_frequency: i32,
    label_position: i32,
    label_gap: f64,
    number_format: &[u8],
) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec(); // own version
    bytes.extend(6_u16.to_le_bytes()); // base version
    bytes.extend(common_prefix("填充比例尺", Some(ROOT_MAP_KEY)));
    bytes.extend(500.0_f64.to_le_bytes()); // Division
    bytes.extend(4_u16.to_le_bytes()); // Divisions
    bytes.extend(0_u16.to_le_bytes()); // DivisionsBeforeZero
    bytes.extend(2_u16.to_le_bytes()); // Subdivisions
    bytes.extend(ESRI_METERS.to_le_bytes()); // Units
    bytes.extend(string("m")); // UnitLabel
    bytes.extend(unit_label_pos.to_le_bytes()); // UnitLabelPosition
    bytes.extend(unit_label_gap.to_le_bytes()); // UnitLabelGap
    bytes.extend(null_slot()); // label_symbol
    bytes.extend(label_frequency.to_le_bytes()); // LabelFrequency
    bytes.extend(label_position.to_le_bytes()); // LabelPosition
    bytes.extend(label_gap.to_le_bytes()); // LabelGap
    bytes.extend(null_slot()); // second_symbol
    bytes.extend(number_format); // NumberFormat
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
    bytes.extend(0_i32.to_le_bytes()); // MarkPosition
    bytes.extend(3_i32.to_le_bytes()); // MarkFrequency
    bytes
}

#[allow(clippy::too_many_arguments)]
fn scale_line_body(
    unit_label_pos: i32,
    unit_label_gap: f64,
    label_frequency: i32,
    label_position: i32,
    label_gap: f64,
    number_format: &[u8],
) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec(); // own version
    bytes.extend(6_u16.to_le_bytes()); // base version
    bytes.extend(common_prefix("线比例尺", Some(ROOT_MAP_KEY)));
    bytes.extend(500.0_f64.to_le_bytes()); // Division
    bytes.extend(4_u16.to_le_bytes()); // Divisions
    bytes.extend(0_u16.to_le_bytes()); // DivisionsBeforeZero
    bytes.extend(2_u16.to_le_bytes()); // Subdivisions
    bytes.extend(ESRI_METERS.to_le_bytes()); // Units
    bytes.extend(string("m")); // UnitLabel
    bytes.extend(unit_label_pos.to_le_bytes()); // base_int_b
    bytes.extend(unit_label_gap.to_le_bytes()); // base_double_b
    bytes.extend(null_slot()); // label_symbol
    bytes.extend(label_frequency.to_le_bytes()); // base_int_c
    bytes.extend(label_position.to_le_bytes()); // base_int_d
    bytes.extend(label_gap.to_le_bytes()); // base_double_c
    bytes.extend(null_slot()); // second_symbol
    bytes.extend(number_format); // number_format
    bytes.extend(0_i32.to_le_bytes()); // base_tail_int (v3)
    bytes.extend(0.0_f64.to_le_bytes()); // base_tail_double (v4)
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_a (v5)
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_b (v6)
    // mid section (ScaleLine: 1 line symbol)
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(null_slot());
    // tail section (v2)
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(null_slot()); // DivisionMarkSymbol
    bytes.extend(null_slot()); // SubdivisionMarkSymbol
    bytes.extend(5.0_f64.to_le_bytes());
    bytes.extend(2.0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(3_i32.to_le_bytes());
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

fn surround_entry(key: u32, class_id: &[u8; 16], body: Vec<u8>, bounds: [f64; 4]) -> Vec<u8> {
    let mut surround = entry(class_id, key + 1);
    surround.extend(body);
    surround_element(key, &surround, &null_slot(), bounds)
}

#[test]
fn all_fourteen_unit_label_positions_map_to_expected_qgis_flags() {
    let expected = [
        (0, "CenteredAbove"),
        (1, "BeforeFirstDistanceLabel"),
        (2, "AfterLastDistanceLabel"),
        (3, "BeforeBar"),
        (4, "AfterBar"),
        (5, "CenteredBelow"),
        (6, "LeftAbove"),
        (7, "RightAbove"),
        (8, "LeftAbove|RightAbove"),
        (9, "BeforeFirstDistanceLabel|AfterLastDistanceLabel"),
        (10, "BeforeBar|AfterBar"),
        (11, "LeftBelow"),
        (12, "RightBelow"),
        (13, "LeftBelow|RightBelow"),
    ];
    let surrounds: Vec<_> = expected
        .iter()
        .map(|(code, _)| {
            surround_entry(
                50_000 + (*code as u32) * 200,
                &SINGLE_DIVISION_SCALEBAR_CLASS_ID,
                single_division_bar_body(*code, 0.0, 3, 0, 3.0, &null_slot()),
                [2.0, 1.0, 10.0, 2.0],
            )
        })
        .collect();
    let report =
        parse_mxd_streams_10_1(&sample_maps(), Some(&page_stream_with_surrounds(surrounds)))
            .expect("解析 14 个 UnitLabelPosition");
    let layout = report.map.layout.as_ref().unwrap();
    let rendered = layout_xml_with_diagnostics(Some(layout), Some(0), &[]).unwrap();
    let doc = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let flags: Vec<_> = doc
        .descendants()
        .filter(|n| n.attribute("type") == Some("65646"))
        .map(|n| n.attribute("unitLabelPlacement"))
        .collect();
    assert_eq!(flags.len(), 14);
    for ((code, want), got) in expected.iter().zip(flags) {
        assert_eq!(got, Some(*want), "esriScaleBarPos={code}");
    }
}

#[test]
fn vert_pos_gap_diagnostics_and_numeric_format_xml_cover_bar_and_line() {
    // Bar: Above(1), valid gap 6.0 pt, NumericFormat (SignificantFigures, 3, align, sep=0, zero_pad=1, plus=1)
    let bar = surround_entry(
        60_000,
        &SINGLE_DIVISION_SCALEBAR_CLASS_ID,
        single_division_bar_body(
            8,
            2.5,
            1,
            1,
            6.0,
            &numeric_format_slot(60_050, 1, 3, 1, 8, 0, 1, 1),
        ),
        [2.0, 1.0, 10.0, 2.0],
    );
    // LineTicks: Below(4), negative gap -1.0 pt, NumericFormat (DecimalPlaces, -2, ...)
    let line_neg = surround_entry(
        60_200,
        &SCALE_LINE_CLASS_ID,
        scale_line_body(
            4,
            0.0,
            3,
            4,
            -1.0,
            &numeric_format_slot(60_250, 0, -2, 0, 0, 1, 0, 0),
        ),
        [2.0, 3.0, 10.0, 4.0],
    );
    // Bar: esriOn(2), NaN gap, out-of-range UnitLabelPosition(99)
    let edge_on = surround_entry(
        60_400,
        &SINGLE_DIVISION_SCALEBAR_CLASS_ID,
        single_division_bar_body(99, 0.0, 3, 2, f64::NAN, &null_slot()),
        [2.0, 5.0, 10.0, 6.0],
    );
    // LineTicks: out-of-range LabelPosition(7)
    let edge_oob = surround_entry(
        60_600,
        &SCALE_LINE_CLASS_ID,
        scale_line_body(2, 0.0, 3, 7, 3.0, &null_slot()),
        [2.0, 7.0, 10.0, 8.0],
    );
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&page_stream_with_surrounds(vec![
            bar, line_neg, edge_on, edge_oob,
        ])),
    )
    .expect("解析标签边界与数字格式");
    let diags = &report.diagnostics;
    assert!(
        diags.iter().any(|d| d.contains("UnitLabelGap")),
        "{diags:?}"
    );
    assert!(
        diags.iter().any(|d| d.contains("LabelFrequency")),
        "{diags:?}"
    );
    assert!(diags.iter().any(|d| d.contains("ZeroPad")), "{diags:?}");
    assert!(
        diags.iter().any(|d| d.contains("AlignmentOption")),
        "{diags:?}"
    );
    assert!(
        diags.iter().any(|d| d.contains("RoundingValue=-2")),
        "{diags:?}"
    );
    assert!(
        diags.iter().any(|d| d.contains("LabelGap 源值 -1")),
        "{diags:?}"
    );
    assert!(diags.iter().any(|d| d.contains("esriOn")), "{diags:?}");
    assert!(
        diags.iter().any(|d| d.contains("UnitLabelPosition 值 99")),
        "{diags:?}"
    );
    assert!(
        diags.iter().any(|d| d.contains("LabelPosition 值 7")),
        "{diags:?}"
    );
    assert!(diags.iter().any(|d| d.contains("NaN")), "{diags:?}");

    let layout = report.map.layout.as_ref().unwrap();
    let rendered = layout_xml_with_diagnostics(Some(layout), Some(0), &[]).unwrap();
    let xml = rendered.xml.unwrap();
    let doc = Document::parse(&xml).unwrap();
    let nodes: Vec<_> = doc
        .descendants()
        .filter(|n| n.attribute("type") == Some("65646"))
        .collect();
    assert_eq!(nodes.len(), 4);

    // nodes[0] (Bar) 必须非自闭合，且含 <numericFormat id="basic"><Option type="Map">...
    assert_eq!(
        nodes[0].attribute("unitLabelPlacement"),
        Some("LeftAbove|RightAbove")
    );
    assert_eq!(nodes[0].attribute("labelVerticalPlacement"), Some("0"));
    assert_eq!(nodes[0].attribute("labelBarSpace"), Some("2.116667"));
    let nf = nodes[0]
        .children()
        .find(|c| c.has_tag_name("numericFormat") && c.attribute("id") == Some("basic"))
        .expect("Bar 分支有 numericFormat 时必须输出非自闭合子元素");
    let map_opt = nf
        .children()
        .find(|c| c.has_tag_name("Option") && c.attribute("type") == Some("Map"))
        .expect("numericFormat 内必须包含 <Option type=\"Map\">");
    let opt = |name: &str| {
        map_opt
            .children()
            .find(|c| c.attribute("name") == Some(name))
            .and_then(|c| c.attribute("value"))
    };
    assert_eq!(opt("decimals"), Some("3"));
    assert_eq!(opt("rounding_type"), Some("1"));
    assert_eq!(opt("show_plus"), Some("true"));
    assert_eq!(opt("show_thousand_separator"), Some("false"));
    assert_eq!(opt("show_trailing_zeros"), Some("true"));

    // nodes[1] (LineTicks): Below(1), 负 gap 未写, decimals 钳为 0
    assert_eq!(nodes[1].attribute("labelVerticalPlacement"), Some("1"));
    assert_eq!(nodes[1].attribute("labelBarSpace"), None);
    let nf1 = nodes[1]
        .children()
        .find(|c| c.has_tag_name("numericFormat"))
        .expect("LineTicks 应包含 numericFormat");
    let map1 = nf1.children().find(|c| c.has_tag_name("Option")).unwrap();
    let dec1 = map1
        .children()
        .find(|c| c.attribute("name") == Some("decimals"))
        .and_then(|c| c.attribute("value"));
    assert_eq!(dec1, Some("0"));

    // nodes[2]: UnitLabelPosition=99 未写, esriOn 回退为 0, NaN gap 未写
    assert_eq!(nodes[2].attribute("unitLabelPlacement"), None);
    assert_eq!(nodes[2].attribute("labelVerticalPlacement"), Some("0"));
    assert_eq!(nodes[2].attribute("labelBarSpace"), None);

    // nodes[3]: LabelPosition=7 未写
    assert_eq!(nodes[3].attribute("labelVerticalPlacement"), None);
}

#[test]
#[ignore = "需要本机 /usr/bin/python3 中的 PyQGIS 4.4.1"]
fn qgis_api_reads_back_scalebar_labels_and_numeric_format() {
    let _guard = crate::QGIS_API_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let temp = tempfile::tempdir().unwrap();
    let crs = CoordinateSystem {
        definition: "EPSG:3857".into(),
        projected: None,
        unknown_fields: vec![],
    };
    let extent = Extent {
        xmin: 0.0,
        ymin: 0.0,
        xmax: 10_000.0,
        ymax: 7_500.0,
    };
    let labels = ScaleBarLabels {
        unit_label_placement: Some(UnitLabelPlacement::AboveEnds),
        label_vertical_placement: Some(ScaleLabelVerticalPlacement::Below),
        label_bar_space_pt: Some(6.0),
        numeric_format: Some(BasicNumberFormat {
            decimals: 3,
            rounding_type: NumericRoundingType::SignificantFigures,
            show_thousand_separator: false,
            show_trailing_zeros: true,
            show_plus: true,
        }),
    };
    let map = Map {
        name: Some("比例尺标签读回".into()),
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
                LayoutItem::ScaleBar(ScaleBarItem {
                    name: "Bar".into(),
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
                    units: Some("esriMeters".into()),
                    resolved_map_units: None,
                    unit_label: Some("m".into()),
                    division: Some(500.0),
                    labels: Some(labels.clone()),
                }),
                LayoutItem::ScaleBar(ScaleBarItem {
                    name: "Line".into(),
                    x: 13.0,
                    y: 1.0,
                    width: 10.0,
                    height: 1.5,
                    map_frame_index: Some(0),
                    style: ScaleBarStyle::LineTicks(ScaleLineTicks {
                        stepped: false,
                        stepped_subdivisions: None,
                        stepped_mark_frequency: None,
                        position: ScaleTickPosition::Up,
                        divisions_before_zero: Some(0),
                        subdivisions: Some(2),
                        division_mark_height: Some(5.0),
                        subdivision_mark_height: Some(2.0),
                        bar_height: None,
                        line_symbol: None,
                        division_mark_symbol: None,
                        subdivision_mark_symbol: None,
                    }),
                    divisions: Some(4),
                    units: Some("esriMeters".into()),
                    resolved_map_units: None,
                    unit_label: Some("m".into()),
                    division: Some(500.0),
                    labels: Some(labels),
                }),
            ],
        }),
        unknown_fields: vec![],
    };
    let qgs_path = temp.path().join("scalebar_labels.qgs");
    mxd2qgz::output::qgis::write_project(
        &map,
        &qgs_path,
        &mxd2qgz::output::qgis::WriteOptions::new(temp.path().to_str().unwrap()),
    )
    .unwrap();
    let script = temp.path().join("verify_scalebar_labels.py");
    std::fs::write(
        &script,
        r#"import sys
from qgis.core import (
    Qgis,
    QgsApplication,
    QgsBasicNumericFormat,
    QgsLayoutItemScaleBar,
    QgsProject,
)

app = QgsApplication([], False)
app.initQgis()
project = QgsProject.instance()
assert project.read(sys.argv[1]), f"读取工程失败: {sys.argv[1]}"
layout = project.layoutManager().layouts()[0]
bars = [item for item in layout.items() if isinstance(item, QgsLayoutItemScaleBar)]
assert len(bars) == 2, f"比例尺数量异常: {len(bars)}"
for bar in bars:
    expected_flags = (
        Qgis.ScaleBarUnitLabelPlacement.LeftAbove
        | Qgis.ScaleBarUnitLabelPlacement.RightAbove
    )
    assert bar.unitLabelPlacements() == expected_flags, bar.unitLabelPlacements()
    assert bar.labelVerticalPlacement() == Qgis.ScaleBarDistanceLabelVerticalPlacement.BelowSegment, bar.labelVerticalPlacement()
    assert abs(bar.labelBarSpace() - (6.0 * 25.4 / 72.0)) < 1e-4, bar.labelBarSpace()
    nf = bar.numericFormat()
    assert isinstance(nf, QgsBasicNumericFormat), type(nf)
    assert nf.numberDecimalPlaces() == 3, nf.numberDecimalPlaces()
    assert nf.roundingType() == QgsBasicNumericFormat.RoundingType.SignificantFigures, nf.roundingType()
    assert nf.showThousandsSeparator() is False, nf.showThousandsSeparator()
    assert nf.showTrailingZeros() is True, nf.showTrailingZeros()
    assert nf.showPlusSign() is True, nf.showPlusSign()
    print(f"style={bar.style()} flags={bar.unitLabelPlacements()} vert={bar.labelVerticalPlacement()} space={bar.labelBarSpace():.4f} decimals={nf.numberDecimalPlaces()} rounding={nf.roundingType()}")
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
