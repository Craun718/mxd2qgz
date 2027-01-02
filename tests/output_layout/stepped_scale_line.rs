//! SteppedScaleLine.BarHeight 与三个比例尺刻度符号图片的端到端测试。
//!
//! 合成 `/PageLayout` 经真实解析器与投影，再通过 `write_project` 发布，
//! 核对阶梯样式、线刻度回退、图片侧车去重、非线符号隔离和 QGIS 4.4 API 读回。

use crate::qgis_layout_surrounds::{
    ROOT_MAP_KEY, common_prefix, entry, layout_xml_with_diagnostics, map_frame_element, null_slot,
    push_element, sample_maps, string, surround_element,
};
use mxd2qgz::maps::map_surround_family::{SCALE_LINE_CLASS_ID, STEPPED_SCALE_LINE_CLASS_ID};
use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, MULTI_LAYER_LINE_SYMBOL_CLASS_ID,
    PICTURE_LINE_SYMBOL_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID, TEMPLATE_CLASS_ID,
};
use mxd2qgz::objects::picture_fill_symbol::PICTURE_FILL_SYMBOL_CLASS_ID;
use mxd2qgz::output::qgis::{self, WriteOptions};
use roxmltree::{Document, Node};
use std::path::Path;

const MAP_FRAME_KEY: u32 = 71_000;
const ESRI_METERS: i32 = 9;

/// 4×4 不透明红色 PNG。
pub(super) const RED_PNG: [u8; 75] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x04, 0x08, 0x06, 0x00, 0x00, 0x00, 0xa9, 0xf1, 0x9e,
    0x7e, 0x00, 0x00, 0x00, 0x12, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x19, 0x33, 0x90, 0x2e, 0x00, 0x00, 0x3c, 0x40, 0x1f, 0xe1, 0xe0, 0x81, 0x77, 0xb4, 0x00,
    0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// 8×4 PNG，左半红色、右半不透明黑色。
pub(super) const HALF_PNG: [u8; 77] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x04, 0x08, 0x06, 0x00, 0x00, 0x00, 0xb3, 0xcd, 0x7e,
    0xf0, 0x00, 0x00, 0x00, 0x14, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x19, 0x33, 0xa0, 0x63, 0xda, 0x2b, 0x00, 0x00, 0xbc, 0x70, 0x2f, 0xd1, 0x79, 0xd4, 0x3d,
    0x1b, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

fn scale_line_body(
    line_symbol: &[u8],
    division_mark_symbol: &[u8],
    subdivision_mark_symbol: &[u8],
    division_mark_height: f64,
    subdivision_mark_height: f64,
    segments: [i16; 3],
) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec(); // 自身版本
    bytes.extend(6_u16.to_le_bytes()); // 基类版本
    bytes.extend(common_prefix("阶梯比例尺", Some(ROOT_MAP_KEY)));
    bytes.extend(500.0_f64.to_le_bytes()); // Division
    for count in segments {
        bytes.extend(count.to_le_bytes()); // Divisions、DivisionsBeforeZero、Subdivisions
    }
    bytes.extend(ESRI_METERS.to_le_bytes()); // Units
    bytes.extend(string("m")); // UnitLabel
    bytes.extend(0_i32.to_le_bytes()); // UnitLabelPosition
    bytes.extend(3.0_f64.to_le_bytes()); // UnitLabelGap
    bytes.extend(null_slot()); // label_symbol
    bytes.extend(0_i32.to_le_bytes()); // LabelFrequency
    bytes.extend(0_i32.to_le_bytes()); // LabelPosition
    bytes.extend(3.0_f64.to_le_bytes()); // LabelGap
    bytes.extend(null_slot()); // second_symbol
    bytes.extend(null_slot()); // number_format
    bytes.extend(0_i32.to_le_bytes()); // base_tail_int
    bytes.extend(0.0_f64.to_le_bytes()); // base_tail_double
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_a
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_b
    bytes.extend(1_u16.to_le_bytes()); // 中段版本
    bytes.extend_from_slice(line_symbol);
    bytes.extend(2_u16.to_le_bytes()); // 刻度尾段版本
    bytes.extend_from_slice(division_mark_symbol);
    bytes.extend_from_slice(subdivision_mark_symbol);
    bytes.extend(division_mark_height.to_le_bytes());
    bytes.extend(subdivision_mark_height.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // MarkPosition
    bytes.extend(3_i32.to_le_bytes()); // MarkFrequency：只画分划刻度
    bytes
}

fn scale_line_surround(
    key: u32,
    class_id: &[u8; 16],
    bar_height: Option<f64>,
    symbols: [&[u8]; 3],
) -> Vec<u8> {
    scale_line_surround_with_segments(key, class_id, bar_height, symbols, [4, 0, 2])
}

fn scale_line_surround_with_segments(
    key: u32,
    class_id: &[u8; 16],
    bar_height: Option<f64>,
    symbols: [&[u8]; 3],
    segments: [i16; 3],
) -> Vec<u8> {
    let mut body = scale_line_body(symbols[0], symbols[1], symbols[2], 5.0, 2.0, segments);
    if let Some(height) = bar_height {
        body.extend(height.to_le_bytes());
    }
    let mut surround = entry(class_id, key + 1);
    surround.extend(body);
    surround_element(key, &surround, &null_slot(), [2.0, 1.0, 10.0, 2.0])
}

pub(super) fn page_stream_with_surrounds(surrounds: Vec<Vec<u8>>) -> Vec<u8> {
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(((1 + surrounds.len()) as u32).to_le_bytes());
    push_element(&mut page, &map_frame_element(MAP_FRAME_KEY, ROOT_MAP_KEY));
    for surround in surrounds {
        push_element(&mut page, &surround);
    }
    page
}

pub(super) fn scale_bars(layout: &Layout) -> Vec<&ScaleBarItem> {
    layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::ScaleBar(bar) => Some(bar),
            _ => None,
        })
        .collect()
}

fn ticks(bar: &ScaleBarItem) -> &ScaleLineTicks {
    let ScaleBarStyle::LineTicks(ticks) = &bar.style else {
        panic!("应为线刻度比例尺");
    };
    ticks
}

fn picture_fill_body(bytes: &[u8], discard: [f64; 2]) -> Vec<u8> {
    let mut body = 8_u16.to_le_bytes().to_vec();
    body.extend(2_i32.to_le_bytes()); // 位图块
    body.extend(7_i32.to_le_bytes()); // PNG
    body.extend((bytes.len() as u32).to_le_bytes());
    body.extend_from_slice(bytes);
    for _ in 0..4 {
        body.extend(null_slot());
    }
    for value in [0.0_f64, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0] {
        body.extend(value.to_le_bytes());
    }
    for value in discard {
        body.extend(value.to_le_bytes());
    }
    body.extend(11_i32.to_le_bytes());
    body.extend(12_i32.to_le_bytes());
    body.extend([0_u8; 7]);
    body
}

fn picture_fill_slot(key: u32, bytes: &[u8], discard: [f64; 2]) -> Vec<u8> {
    let mut slot = entry(&PICTURE_FILL_SYMBOL_CLASS_ID, key);
    slot.extend(picture_fill_body(bytes, discard));
    slot
}

fn picture_line_slot(key: u32, bytes: &[u8], discard: [f64; 2]) -> Vec<u8> {
    let mut slot = entry(&PICTURE_LINE_SYMBOL_CLASS_ID, key);
    slot.extend(1_u16.to_le_bytes());
    slot.push(0); // Rotate
    slot.extend(0.0_f64.to_le_bytes()); // Offset
    slot.extend(2.0_f64.to_le_bytes()); // Width
    slot.extend(picture_fill_slot(key + 1, bytes, discard));
    slot
}

fn picture_scale_surround(key: u32) -> Vec<u8> {
    let line = picture_line_slot(key + 10, &RED_PNG, [4.0, 4.0]);
    let division = picture_line_slot(key + 20, &RED_PNG, [4.0, 4.0]);
    let subdivision = picture_line_slot(key + 30, &HALF_PNG, [6.0, 3.0]);
    stepped_surround(key, [&line, &division, &subdivision], [4, 1, 3], 6)
}

pub(super) fn stepped_surround(
    key: u32,
    symbols: [&[u8]; 3],
    segments: [i16; 3],
    frequency: i32,
) -> Vec<u8> {
    let mut body = scale_line_body(symbols[0], symbols[1], symbols[2], 17.0, 7.0, segments);
    let last = body.len() - 8;
    body[last..last + 4].copy_from_slice(&1_i32.to_le_bytes()); // 向下刻度
    body[last + 4..].copy_from_slice(&frequency.to_le_bytes());
    body.extend(3.5_f64.to_le_bytes());
    let mut surround = entry(&STEPPED_SCALE_LINE_CLASS_ID, key + 1);
    surround.extend(body);
    surround_element(key, &surround, &null_slot(), [2.0, 1.0, 10.0, 2.0])
}

fn parse_picture_scale_surround(surround: Vec<u8>) -> ScaleBarItem {
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&page_stream_with_surrounds(vec![surround])),
    )
    .expect("解析含图片刻度的 SteppedScaleLine");
    let layout = report.map.layout.as_ref().expect("应有布局");
    let [bar] = scale_bars(layout)[..] else {
        panic!("应恰好投影一个比例尺");
    };
    bar.clone()
}

fn crs() -> CoordinateSystem {
    CoordinateSystem {
        definition: "EPSG:4326".into(),
        projected: None,
        unknown_fields: vec![],
    }
}

fn extent() -> Extent {
    Extent {
        xmin: 0.0,
        ymin: 0.0,
        xmax: 10.0,
        ymax: 10.0,
    }
}

fn map_with_scale_bars(bars: Vec<ScaleBarItem>) -> Map {
    let mut items = vec![LayoutItem::MapFrame(MapFrameItem {
        name: "地图框".into(),
        map_frame_index: Some(0),
        x: 2.0,
        y: 2.0,
        width: 20.0,
        height: 15.0,
        extent: Some(extent()),
        crs: Some(crs()),
    })];
    items.extend(bars.into_iter().map(LayoutItem::ScaleBar));
    Map {
        name: None,
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: vec![],
            crs: Some(crs()),
            extent: Some(extent()),
            unknown_fields: vec![],
        }],
        layout: Some(Layout {
            name: Some("Layout".into()),
            page: Some(PageSize {
                width: 29.7,
                height: 21.0,
                unit: PageUnit::Centimeters,
            }),
            items,
        }),
        unknown_fields: vec![],
    }
}

fn scale_bar_item(ticks: ScaleLineTicks, index: usize) -> ScaleBarItem {
    ScaleBarItem {
        name: format!("比例尺 {index}"),
        x: 2.0 + index as f64 * 6.0,
        y: 1.0,
        width: 5.0,
        height: 1.5,
        map_frame_index: Some(0),
        style: ScaleBarStyle::LineTicks(ticks),
        divisions: Some(4),
        units: Some("esriMeters".into()),
        resolved_map_units: None,
        unit_label: Some("m".into()),
        division: Some(500.0),
        labels: None,
    }
}

fn ticks_with_heights(
    bar_height: Option<f64>,
    division_mark_height: Option<f64>,
    subdivision_mark_height: Option<f64>,
) -> ScaleLineTicks {
    ScaleLineTicks {
        stepped: bar_height.is_some(),
        stepped_subdivisions: None,
        stepped_mark_frequency: None,
        position: ScaleTickPosition::Middle,
        divisions_before_zero: Some(0),
        subdivisions: Some(2),
        division_mark_height,
        subdivision_mark_height,
        bar_height,
        line_symbol: None,
        division_mark_symbol: None,
        subdivision_mark_symbol: None,
    }
}

fn assert_mm(actual: &str, expected_points: f64) {
    let actual: f64 = actual.parse().unwrap();
    let expected = expected_points * 25.4 / 72.0;
    assert!(
        (actual - expected).abs() < 1e-6,
        "{actual} 与 {expected} 相差超过 1e-6"
    );
}

#[test]
fn stepped_bar_height_projects_valid_and_invalid_values() {
    let nulls = [null_slot(), null_slot(), null_slot()];
    let cases = [
        (
            scale_line_surround(
                72_000,
                &SCALE_LINE_CLASS_ID,
                None,
                [&nulls[0], &nulls[1], &nulls[2]],
            ),
            None,
        ),
        (
            scale_line_surround(
                72_300,
                &STEPPED_SCALE_LINE_CLASS_ID,
                Some(8.5),
                [&nulls[0], &nulls[1], &nulls[2]],
            ),
            Some(8.5),
        ),
        (
            scale_line_surround(
                72_600,
                &STEPPED_SCALE_LINE_CLASS_ID,
                Some(-1.0),
                [&nulls[0], &nulls[1], &nulls[2]],
            ),
            None,
        ),
        (
            scale_line_surround(
                72_900,
                &STEPPED_SCALE_LINE_CLASS_ID,
                Some(f64::NAN),
                [&nulls[0], &nulls[1], &nulls[2]],
            ),
            None,
        ),
        (
            scale_line_surround(
                73_200,
                &STEPPED_SCALE_LINE_CLASS_ID,
                Some(f64::INFINITY),
                [&nulls[0], &nulls[1], &nulls[2]],
            ),
            None,
        ),
    ];
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&page_stream_with_surrounds(
            cases.iter().map(|(bytes, _)| bytes.clone()).collect(),
        )),
    )
    .expect("解析 BarHeight 边界流");
    let layout = report.map.layout.as_ref().unwrap();
    let bars = scale_bars(layout);
    assert_eq!(bars.len(), 5, "{layout:#?}");
    for (bar, (_, expected)) in bars.iter().zip(&cases) {
        assert_eq!(ticks(bar).bar_height, *expected);
    }
    assert!(!ticks(bars[0]).stepped);
    assert!(ticks(bars[1]).stepped);
    let diagnostics = report.diagnostics.join("\n");
    assert_eq!(diagnostics.matches("不是有限非负数").count(), 3);

    let rendered = layout_xml_with_diagnostics(Some(layout), Some(0), &[]).unwrap();
    let diagnostics = rendered.diagnostics.join("\n");
    assert!(diagnostics.contains("源 DivisionsBeforeZero 与 QGIS 阶梯分段的零点不匹配"));
    assert!(diagnostics.contains("与 DivisionMarkHeight 取较大值作为 height"));
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let heights: Vec<Option<&str>> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .map(|node| node.attribute("height"))
        .collect();
    let expected_heights = [Some(5.0), Some(8.5), Some(5.0), Some(5.0), Some(5.0)];
    assert_eq!(heights.len(), 5);
    for (actual, expected) in heights.iter().zip(expected_heights) {
        match (actual, expected) {
            (Some(actual), Some(expected)) => assert_mm(actual, expected),
            (None, None) => {}
            _ => panic!("高度属性不符：{actual:?}，期望 {expected:?}"),
        }
    }
}

#[test]
fn stepped_xml_uses_raw_subdivisions_and_matches_the_source_zero() {
    let null = null_slot();
    let cases = [
        ([3, 1, 3], 3.5, "stepped", ("3", "2")),
        ([3, 0, 0], 3.5, "stepped", ("0", "3")),
        ([1, 1, 3], 3.5, "stepped", ("3", "0")),
        ([3, 0, 3], 3.5, "Line Ticks Up", ("0", "3")),
        ([3, 1, 0], 3.5, "Line Ticks Up", ("1", "2")),
        ([3, 0, -1], 3.5, "Line Ticks Up", ("0", "3")),
        ([0, 0, 0], 3.5, "Line Ticks Up", ("0", "0")),
        ([3, 0, 0], 0.0, "Line Ticks Up", ("0", "3")),
    ];
    let surrounds = cases
        .iter()
        .enumerate()
        .map(|(index, &(segments, height, _, _))| {
            scale_line_surround_with_segments(
                76_000 + index as u32 * 300,
                &STEPPED_SCALE_LINE_CLASS_ID,
                Some(height),
                [&null, &null, &null],
                segments,
            )
        })
        .collect();
    let report =
        parse_mxd_streams_10_1(&sample_maps(), Some(&page_stream_with_surrounds(surrounds)))
            .unwrap();
    let layout = report.map.layout.as_ref().unwrap();
    let bars = scale_bars(layout);
    assert_eq!(bars.len(), cases.len());
    assert_eq!(ticks(bars[0]).subdivisions, Some(0));
    assert_eq!(ticks(bars[0]).stepped_subdivisions, Some(3));
    let rendered = layout_xml_with_diagnostics(Some(layout), Some(0), &[]).unwrap();
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let items: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .collect();
    assert_eq!(items.len(), cases.len());
    for (item, (_, height, style, (left, right))) in items.into_iter().zip(cases) {
        assert_eq!(item.attribute("style"), Some(style));
        assert_eq!(item.attribute("numSegmentsLeft"), Some(left));
        assert_eq!(item.attribute("numSegments"), Some(right));
        if style == "stepped" {
            assert_mm(item.attribute("height").unwrap(), height);
            assert_eq!(item.attribute("numSubdivisions"), None);
            assert_eq!(item.attribute("subdivisionsHeight"), None);
            assert_eq!(item.attribute("segmentSizeMode"), Some("0"));
            assert_eq!(item.attribute("numUnitsPerSegment"), Some("500"));
            assert!(item.attribute("mapUuid").is_some());
        } else {
            assert_mm(item.attribute("height").unwrap(), 5.0);
            assert_mm(item.attribute("subdivisionsHeight").unwrap(), 2.0);
        }
    }
    let diagnostics = rendered.diagnostics.join("\n");
    for reason in [
        "缺少可承载独立刻度图层的显式阶梯线符号",
        "源 DivisionsBeforeZero 与 QGIS 阶梯分段的零点不匹配",
        "原始 Subdivisions 未读到或为负",
        "Divisions 未读到或超出有效的正 short 范围",
        "BarHeight 未读到或无法写为有限正阶高",
    ] {
        assert!(diagnostics.contains(reason), "{diagnostics}");
    }
}

#[test]
fn height_uses_larger_step_or_division_height_and_keeps_subdivision_height() {
    let mut fallback = ticks_with_heights(None, Some(5.0), Some(2.0));
    fallback.stepped = true;
    let bars = [
        ticks_with_heights(Some(8.0), Some(5.0), Some(2.0)),
        ticks_with_heights(Some(2.0), Some(5.0), None),
        ticks_with_heights(Some(7.0), None, None),
        ticks_with_heights(None, Some(5.0), Some(2.0)),
        fallback,
    ]
    .into_iter()
    .enumerate()
    .map(|(index, ticks)| scale_bar_item(ticks, index))
    .collect();
    let map = map_with_scale_bars(bars);
    let rendered = layout_xml_with_diagnostics(map.layout.as_ref(), Some(0), &[]).unwrap();
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let items: Vec<Node<'_, '_>> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .collect();
    assert_eq!(items.len(), 5);
    for (item, expected) in items.iter().zip([8.0, 5.0, 7.0, 5.0, 5.0]) {
        assert_mm(item.attribute("height").unwrap(), expected);
    }
    assert_mm(items[0].attribute("subdivisionsHeight").unwrap(), 2.0);
    assert!(items[1].attribute("subdivisionsHeight").is_none());
    assert!(items[2].attribute("subdivisionsHeight").is_none());
    assert_mm(items[3].attribute("subdivisionsHeight").unwrap(), 2.0);
    assert_mm(items[4].attribute("subdivisionsHeight").unwrap(), 2.0);
}

fn image_file<'a>(item: Node<'a, 'a>, tag: &str) -> &'a str {
    let symbol = item
        .children()
        .find(|node| node.has_tag_name(tag))
        .unwrap_or_else(|| panic!("比例尺缺少 {tag}"));
    let main_layer = symbol
        .children()
        .find(|node| node.has_tag_name("symbol"))
        .unwrap()
        .children()
        .find(|node| node.attribute("class") == Some("RasterLine"))
        .unwrap();
    main_layer
        .descendants()
        .find(|node| node.has_tag_name("Option") && node.attribute("name") == Some("imageFile"))
        .expect("RasterLine 缺少 imageFile")
        .attribute("value")
        .unwrap()
}

fn write_picture_project(root: &Path) -> (Document<'_>, Vec<qgis::Diagnostic>) {
    let mut bar = parse_picture_scale_surround(picture_scale_surround(73_000));
    bar.y = 6.0;
    let destination = root.join("stepped.qgs");
    let diagnostics = qgis::write_project(
        &projected_tick_map(vec![bar]),
        &destination,
        &WriteOptions::new(root.to_str().unwrap()),
    )
    .unwrap();
    // 测试进程内保留文本，避免 Document 借用局部变量。
    let text: &'static str = Box::leak(
        std::fs::read_to_string(destination)
            .unwrap()
            .into_boxed_str(),
    );
    (Document::parse(text).unwrap(), diagnostics)
}

#[test]
fn picture_line_symbols_share_project_images_sidecar() {
    let temp = tempfile::tempdir().unwrap();
    let (document, diagnostics) = write_picture_project(temp.path());
    let item = document
        .descendants()
        .find(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .unwrap();
    assert_eq!(
        image_file(item, "lineSymbol"),
        "stepped_images/picture_0.png"
    );
    assert_eq!(
        image_file(item, "divisionLineSymbol"),
        "stepped_images/picture_0.png"
    );
    assert_eq!(
        image_file(item, "subdivisionLineSymbol"),
        "stepped_images/picture_1.png"
    );
    assert_eq!(
        std::fs::read(temp.path().join("stepped_images/picture_0.png")).unwrap(),
        RED_PNG
    );
    assert_eq!(
        std::fs::read(temp.path().join("stepped_images/picture_1.png")).unwrap(),
        HALF_PNG
    );
    let nested: Vec<_> = item
        .descendants()
        .filter(|node| node.attribute("class") == Some("GeometryGenerator"))
        .map(|layer| {
            let symbol = layer
                .children()
                .find(|node| node.has_tag_name("symbol"))
                .unwrap();
            let file = symbol
                .descendants()
                .find(|node| node.attribute("name") == Some("imageFile"))
                .unwrap()
                .attribute("value")
                .unwrap();
            (symbol.attribute("name").unwrap(), file)
        })
        .collect();
    assert_eq!(
        nested,
        [
            ("@@0", "stepped_images/picture_0.png"),
            ("@@1", "stepped_images/picture_1.png"),
        ]
    );
    let mut files: Vec<String> = std::fs::read_dir(temp.path().join("stepped_images"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_str().unwrap().to_owned())
        .collect();
    files.sort();
    assert_eq!(files, ["picture_0.png", "picture_1.png"]);
    assert!(
        diagnostics
            .iter()
            .all(|diagnostic| !diagnostic.message.contains("布局比例尺没有图片侧车")),
        "{diagnostics:?}"
    );
}

#[test]
fn non_line_picture_symbol_is_not_written_or_registered() {
    let line = picture_line_slot(74_010, &RED_PNG, [4.0, 4.0]);
    let fill = picture_fill_slot(74_020, &HALF_PNG, [6.0, 3.0]);
    let subdivision = picture_line_slot(74_030, &RED_PNG, [4.0, 4.0]);
    let surround = scale_line_surround(
        74_000,
        &STEPPED_SCALE_LINE_CLASS_ID,
        Some(7.0),
        [&line, &fill, &subdivision],
    );
    // 读取器在 ILineSymbol 槽遇到非线类时把该比例尺整体拒绝，不进入模型。
    let report = parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&page_stream_with_surrounds(vec![surround])),
    )
    .expect("解析含非线刻度符号的比例尺");
    assert!(
        scale_bars(report.map.layout.as_ref().unwrap()).is_empty(),
        "{:#?}",
        report.map.layout
    );

    // 写出层仍防御性跳过模型中的非线符号，且不登记其图片。
    let mut bar = parse_picture_scale_surround(picture_scale_surround(75_000));
    let fill = match &ticks(&bar).subdivision_mark_symbol.as_ref().unwrap().layers[0] {
        SymbolLayer::PictureLine(line) => line.fill.clone(),
        other => panic!("细分刻度应为图片线层：{other:?}"),
    };
    let ScaleBarStyle::LineTicks(ticks) = &mut bar.style else {
        panic!("应为线刻度比例尺");
    };
    ticks.subdivision_mark_symbol = Some(Symbol {
        layers: vec![SymbolLayer::PictureFill(fill)],
    });

    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("stepped.qgs");
    let diagnostics = qgis::write_project(
        &map_with_scale_bars(vec![bar]),
        &destination,
        &WriteOptions::new(temp.path().to_str().unwrap()),
    )
    .unwrap();
    let text = std::fs::read_to_string(&destination).unwrap();
    let document = Document::parse(&text).unwrap();
    let item = document
        .descendants()
        .find(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .unwrap();
    assert!(item.children().any(|node| node.has_tag_name("lineSymbol")));
    assert!(
        item.children()
            .any(|node| node.has_tag_name("divisionLineSymbol"))
    );
    assert!(
        !item
            .children()
            .any(|node| node.has_tag_name("subdivisionLineSymbol"))
    );
    assert_eq!(
        std::fs::read(temp.path().join("stepped_images/picture_0.png")).unwrap(),
        RED_PNG
    );
    assert!(!temp.path().join("stepped_images/picture_1.png").exists());
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("细分刻度符号不是线符号")),
        "{diagnostics:?}"
    );
}

pub(super) fn simple_line_slot(key: u32, packed: u32, width: f64, style: i32) -> Vec<u8> {
    let mut bytes = entry(&SIMPLE_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(entry(&RGB_COLOR_CLASS_ID, key + 1));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.extend([0, 0]);
    bytes.extend(width.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    bytes.extend([0; 8]);
    bytes
}

fn solid_tick_bar(key: u32, has_major: bool, frequency: i32, segments: [i16; 3]) -> ScaleBarItem {
    let main = simple_line_slot(key + 10, 0x0000ff, 1.2, 0);
    let major = if has_major {
        simple_line_slot(key + 20, 0x00aa00, 2.0, 1)
    } else {
        null_slot()
    };
    let minor = simple_line_slot(key + 30, 0xff0000, 1.6, 0);
    let bar = parse_picture_scale_surround(stepped_surround(
        key,
        [&main, &major, &minor],
        segments,
        frequency,
    ));
    assert_eq!(ticks(&bar).stepped_mark_frequency, Some(frequency));
    bar
}

pub(super) fn projected_tick_map(bars: Vec<ScaleBarItem>) -> Map {
    let mut map = map_with_scale_bars(bars);
    let crs = CoordinateSystem {
        definition: "EPSG:3857".into(),
        ..crs()
    };
    let extent = Extent {
        xmax: 5000.0,
        ymax: 3750.0,
        ..extent()
    };
    map.frames[0].crs = Some(crs.clone());
    map.frames[0].extent = Some(extent);
    let LayoutItem::MapFrame(frame) = &mut map.layout.as_mut().unwrap().items[0] else {
        unreachable!()
    };
    frame.crs = Some(crs);
    frame.extent = Some(extent);
    map
}

fn write_solid_tick_project(root: &Path) {
    let mut full = solid_tick_bar(81_000, true, 6, [3, 1, 3]);
    full.y = 6.0;
    let mut minor_only = solid_tick_bar(82_000, false, 5, [3, 1, 3]);
    minor_only.y = 3.0;
    let map = projected_tick_map(vec![full, minor_only]);
    let destination = root.join("line-ticks.qgs");
    let diagnostics = qgis::write_project(
        &map,
        &destination,
        &WriteOptions::new(root.to_str().unwrap()),
    )
    .unwrap();
    assert_eq!(
        diagnostics
            .iter()
            .filter(|d| d.message.contains("分划刻度缺少可用高度"))
            .count(),
        1
    );
    let xml = std::fs::read_to_string(destination).unwrap();
    let document = Document::parse(&xml).unwrap();
    let layers: Vec<Vec<&str>> = document
        .descendants()
        .filter(|node| node.attribute("style") == Some("stepped"))
        .map(|bar| {
            bar.descendants()
                .filter(|node| node.attribute("class") == Some("GeometryGenerator"))
                .map(|layer| {
                    layer
                        .children()
                        .find(|node| node.has_tag_name("symbol"))
                        .unwrap()
                        .attribute("name")
                        .unwrap()
                })
                .collect()
        })
        .collect();
    assert_eq!(layers, [vec!["@@0", "@@1"], vec!["@@0"]]);
}

fn multilayer_line_slot(key: u32, layers: [&[u8]; 2]) -> Vec<u8> {
    let mut bytes = entry(&MULTI_LAYER_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 8]); // ROP2、MapLevel
    bytes.extend(2_i32.to_le_bytes());
    for layer in layers {
        bytes.extend_from_slice(layer);
    }
    bytes.extend([0; 16]); // 两个每层整数数组
    bytes
}

fn cartographic_tick_slot(key: u32) -> Vec<u8> {
    let mut bytes = entry(&CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // 平头
    bytes.extend(0_i32.to_le_bytes()); // Join
    bytes.extend(2.0_f64.to_le_bytes()); // Width
    bytes.push(0); // Flip
    bytes.extend(0.0_f64.to_le_bytes()); // Offset
    bytes.extend(entry(&RGB_COLOR_CLASS_ID, key + 1));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(0x00aa00_u32.to_le_bytes());
    bytes.extend([0, 0]);
    bytes.extend(entry(&TEMPLATE_CLASS_ID, key + 2));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1.0_f64.to_le_bytes()); // Interval
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(3.0_f64.to_le_bytes()); // 实段
    bytes.extend(2.0_f64.to_le_bytes()); // 空段
    bytes.extend(null_slot()); // ILineDecoration
    bytes.extend(13_i32.to_le_bytes()); // ROP2
    bytes.extend([0; 21]); // MapLevel、DecorationOnTop、LineStartOffset、MiterLimit
    bytes
}

fn write_multilayer_tick_project(root: &Path) {
    let main = simple_line_slot(88_010, 0x0000ff, 1.2, 0);
    let major_base = simple_line_slot(88_021, 0xff0000, 5.0, 0);
    let major_top = cartographic_tick_slot(88_023);
    let major = multilayer_line_slot(88_020, [&major_base, &major_top]);
    let minor_base = picture_line_slot(88_031, &RED_PNG, [4.0, 4.0]);
    let minor_top = simple_line_slot(88_040, 0xff0000, 0.8, 0);
    let minor = multilayer_line_slot(88_030, [&minor_base, &minor_top]);
    let bar = parse_picture_scale_surround(stepped_surround(
        88_000,
        [&main, &major, &minor],
        [3, 1, 3],
        6,
    ));
    let diagnostics = qgis::write_project(
        &projected_tick_map(vec![bar]),
        &root.join("multilayer.qgs"),
        &WriteOptions::new(root.to_str().unwrap()),
    )
    .unwrap();
    assert!(
        diagnostics
            .iter()
            .all(|note| !note.message.contains("部分独立刻度未写出")),
        "{diagnostics:?}"
    );
    assert_eq!(
        std::fs::read(root.join("multilayer_images/picture_0.png")).unwrap(),
        RED_PNG
    );
    assert_eq!(
        std::fs::read_dir(root.join("multilayer_images"))
            .unwrap()
            .count(),
        1
    );
}

#[test]
fn stepped_ticks_write_multilayer_line_symbols() {
    let temp = tempfile::tempdir().unwrap();
    write_multilayer_tick_project(temp.path());
    let xml = std::fs::read_to_string(temp.path().join("multilayer.qgs")).unwrap();
    let document = Document::parse(&xml).unwrap();
    let mark_layers: Vec<Vec<&str>> = document
        .descendants()
        .filter(|node| node.attribute("class") == Some("GeometryGenerator"))
        .map(|layer| {
            layer
                .children()
                .find(|node| node.has_tag_name("symbol"))
                .unwrap()
                .children()
                .filter_map(|node| node.attribute("class"))
                .collect()
        })
        .collect();
    assert_eq!(
        mark_layers,
        [
            vec!["SimpleLine", "SimpleLine"],
            vec!["RasterLine", "SimpleLine"]
        ]
    );
    let custom_dash = document
        .descendants()
        .find(|node| node.attribute("class") == Some("GeometryGenerator"))
        .unwrap()
        .descendants()
        .filter(|node| node.attribute("name") == Some("customdash"))
        .filter_map(|node| node.attribute("value"))
        .collect::<Vec<_>>();
    assert_eq!(custom_dash, ["5;2", "3;2"]);
}

/// 收集一个节点内全部 SimpleLine 层的 `line_style`。
fn simple_line_styles<'a>(node: Node<'a, '_>) -> Vec<&'a str> {
    node.descendants()
        .filter(|layer| layer.attribute("class") == Some("SimpleLine"))
        .filter_map(|layer| {
            layer
                .descendants()
                .find(|option| option.attribute("name") == Some("line_style"))
                .and_then(|option| option.attribute("value"))
        })
        .collect()
}

/// SimpleLine 的点线、点划线和双点划线刻度应按原样式写入 QGS。
#[test]
fn stepped_ticks_write_dot_and_dash_dot_line_styles() {
    let temp = tempfile::tempdir().unwrap();
    let first_main = simple_line_slot(89_010, 0x0000ff, 1.2, 0);
    let second_main = simple_line_slot(90_010, 0x0000ff, 1.2, 0);
    let dot = simple_line_slot(89_020, 0xff0000, 2.0, 2);
    let dash_dot = simple_line_slot(89_030, 0x00aa00, 1.6, 3);
    let dash_dot_dot = simple_line_slot(90_020, 0xff0000, 2.0, 4);
    let solid_minor = simple_line_slot(90_030, 0x00aa00, 1.6, 0);
    let bars = vec![
        parse_picture_scale_surround(stepped_surround(
            89_000,
            [&first_main, &dot, &dash_dot],
            [3, 1, 3],
            6,
        )),
        parse_picture_scale_surround(stepped_surround(
            90_000,
            [&second_main, &dash_dot_dot, &solid_minor],
            [3, 1, 3],
            6,
        )),
    ];
    let destination = temp.path().join("dash-styles.qgs");
    let diagnostics = qgis::write_project(
        &projected_tick_map(bars),
        &destination,
        &WriteOptions::new(temp.path().to_str().unwrap()),
    )
    .unwrap();
    assert!(
        diagnostics
            .iter()
            .all(|note| !note.message.contains("含未支持的线符号层")),
        "{diagnostics:?}"
    );
    let xml = std::fs::read_to_string(destination).unwrap();
    let document = Document::parse(&xml).unwrap();
    // 只看刻度生成层，避免把比例尺主线的 solid 一并计入。
    let styles_by_bar: Vec<Vec<&str>> = document
        .descendants()
        .filter(|node| node.attribute("style") == Some("stepped"))
        .map(|bar| {
            bar.descendants()
                .filter(|node| node.attribute("class") == Some("GeometryGenerator"))
                .flat_map(simple_line_styles)
                .collect()
        })
        .collect();
    assert_eq!(
        styles_by_bar,
        [vec!["dot", "dash dot"], vec!["dash dot dot", "solid"],]
    );
}

/// no 与 InsideFrame 没有刻度绘制语义，仍只报告未支持而不写出几何生成层。
#[test]
fn stepped_ticks_reject_no_and_inside_frame_line_styles() {
    let temp = tempfile::tempdir().unwrap();
    let main = simple_line_slot(91_010, 0x0000ff, 1.2, 0);
    let no_line = simple_line_slot(91_020, 0xff0000, 2.0, 5);
    let inside_frame = simple_line_slot(91_030, 0x00aa00, 1.6, 6);
    let bar = parse_picture_scale_surround(stepped_surround(
        91_000,
        [&main, &no_line, &inside_frame],
        [3, 1, 3],
        6,
    ));
    let destination = temp.path().join("unsupported-styles.qgs");
    let diagnostics = qgis::write_project(
        &projected_tick_map(vec![bar]),
        &destination,
        &WriteOptions::new(temp.path().to_str().unwrap()),
    )
    .unwrap();
    let messages: Vec<&str> = diagnostics
        .iter()
        .map(|note| note.message.as_str())
        .collect();
    assert!(
        messages
            .iter()
            .any(|message| message.contains("分划刻度缺少可用高度或含未支持的线符号层")),
        "{messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|message| message.contains("细分刻度缺少可用高度或含未支持的线符号层")),
        "{messages:?}"
    );
    let xml = std::fs::read_to_string(destination).unwrap();
    assert!(xml.contains("style=\"stepped\""));
    assert_eq!(xml.matches("class=\"GeometryGenerator\"").count(), 0);
}

#[test]
fn stepped_mark_limits_keep_native_geometry_and_report_unsupported_inputs() {
    let cases = [
        (83_000, 0, [3, 1, 3], None, 0),
        (84_000, 6, [4095, 0, 0], None, 1),
        (85_000, 6, [4096, 0, 0], Some("总数超过 4096 条"), 0),
        (86_000, 6, [32767, 1, 32767], Some("总数超过 4096 条"), 0),
        (87_000, 7, [3, 1, 3], Some("缺失或超出已验证范围"), 0),
    ];
    for (key, frequency, segments, diagnostic, count) in cases {
        let bar = solid_tick_bar(key, true, frequency, segments);
        let map = map_with_scale_bars(vec![bar]);
        let result = layout_xml_with_diagnostics(map.layout.as_ref(), Some(0), &[]).unwrap();
        let xml = result.xml.unwrap();
        assert!(xml.contains("style=\"stepped\""));
        assert_eq!(xml.matches("class=\"GeometryGenerator\"").count(), count);
        let messages = result.diagnostics.join("\n");
        if let Some(diagnostic) = diagnostic {
            assert!(messages.contains(diagnostic), "{messages}");
        } else {
            assert!(!messages.contains("部分独立刻度未写出"), "{messages}");
        }
    }
}

/// QGIS 4.4 API 读回原生阶梯、地图绑定、固定分划与三个 RasterLine 侧车。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output stepped_scale_line -- --ignored --nocapture"]
fn qgis_api_reads_back_step_height_and_picture_line_symbols() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    write_picture_project(temp.path());
    write_solid_tick_project(temp.path());
    write_multilayer_tick_project(temp.path());
    let script = temp.path().join("verify_stepped_scale_line.py");
    std::fs::write(&script, VERIFY_SCRIPT).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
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
    print!("{}", String::from_utf8_lossy(&result.stdout));
}

pub(super) const VERIFY_SCRIPT: &str =
    include_str!("../fixtures/qgis/verify_stepped_scale_line.py");
