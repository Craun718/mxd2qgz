//! 标注文字背景与引线：合成 TextSymbol/LELP 流 → 投影 → `to_qgs` →
//! PyQGIS 4.4 读回。
//!
//! 仓库参考样本 `samples/测试底图.mxd` 中四类 callout 均为 0 实例，这里的
//! 流全部为合成输入（按 `src/objects/callout_background.rs` 记录的 10.1
//! Load 字段序拼接）。通过的结论是「合成流 + QGIS API 读回通过」，未在
//! ArcMap 10.1 / QGIS 界面目视验证。

use mxd2qgz::layers::annotate_props::{LelpBody10_1, read_label_engine_props_body_10_1};
use mxd2qgz::model::{Color, LabelBackgroundShape, LabelCalloutKind, LabelClass, Labeling};
use mxd2qgz::objects::callout_background::{
    BALLOON_CALLOUT_CLASS_ID, LINE_CALLOUT_CLASS_ID, MARKER_TEXT_BACKGROUND_CLASS_ID,
    SIMPLE_LINE_CALLOUT_CLASS_ID,
};
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    SIMPLE_FILL_SYMBOL_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID,
};
use mxd2qgz::objects::element_body::TEXT_SYMBOL_CLASS_ID;
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::project_label_class;

/// AfCore `String::Write` 布局：字节数（含终止零）+ UTF-16LE + 终止零。
fn string_bytes(text: &str) -> Vec<u8> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut bytes = ((units.len() * 2 + 2) as u32).to_le_bytes().to_vec();
    for unit in units {
        bytes.extend(unit.to_le_bytes());
    }
    bytes.extend(0_u16.to_le_bytes());
    bytes
}

fn push_entry_header(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

fn push_null_marker(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

/// `IColor.RGB` 的 packed 布局：低三字节依次为红、绿、蓝（0x00BBGGRR）。
fn packed_rgb(r: u8, g: u8, b: u8) -> u32 {
    u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
}

/// RgbColor（flag≠0 分支）：packed RGB + 透明 wire 0 → 不透明。
fn rgb_color(key: u32, packed: u32) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &RGB_COLOR_CLASS_ID, key);
    b.extend(1_u16.to_le_bytes());
    b.extend(1_u16.to_le_bytes());
    b.push(1);
    b.extend(packed.to_le_bytes());
    b.push(0);
    b.push(0);
    b
}

/// SimpleLineSymbol v1：颜色槽、线宽（磅）、样式（0 实线）、ROP2、MapLevel。
fn line_symbol(key: u32, color_key: u32, packed: u32, width: f64) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &SIMPLE_LINE_SYMBOL_CLASS_ID, key);
    b.extend(1_u16.to_le_bytes());
    b.extend(rgb_color(color_key, packed));
    b.extend(width.to_le_bytes());
    for value in [0_i32, 13, 0] {
        b.extend(value.to_le_bytes());
    }
    b
}

/// SimpleFillSymbol v1：轮廓槽（空或线符号）、填充色、ROP2、MapLevel、
/// 样式（0 实线）。
fn fill_symbol(key: u32, color_key: u32, packed: u32, outline: Option<&[u8]>) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &SIMPLE_FILL_SYMBOL_CLASS_ID, key);
    b.extend(1_u16.to_le_bytes());
    match outline {
        Some(outline) => b.extend_from_slice(outline),
        None => push_null_marker(&mut b),
    }
    b.extend(rgb_color(color_key, packed));
    for value in [13_i32, 0, 0] {
        b.extend(value.to_le_bytes());
    }
    b
}

/// SimpleMarkerSymbol v2：主色、尺寸（磅）、样式（0 圆）、ROP2、MapLevel、
/// 角度/偏移、轮廓开关（关）、轮廓宽、轮廓色槽、版本 >1 的 short。
fn marker_symbol(key: u32, color_key: u32, packed: u32, size: f64) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &SIMPLE_MARKER_SYMBOL_CLASS_ID, key);
    b.extend(2_u16.to_le_bytes());
    b.extend(rgb_color(color_key, packed));
    b.extend(size.to_le_bytes());
    for value in [0_i32, 13, 0] {
        b.extend(value.to_le_bytes());
    }
    for _ in 0..3 {
        b.extend(0_f64.to_le_bytes());
    }
    b.push(0);
    b.extend(0_f64.to_le_bytes());
    push_null_marker(&mut b);
    b.extend(0_u16.to_le_bytes());
    b
}

/// BalloonCallout v1 体：样式、边距 [Left, Top, Right, Bottom]、填充符号、
/// 锚点、LeaderTolerance。
fn balloon_callout(key: u32, style: i32, margins: [f64; 4], symbol: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &BALLOON_CALLOUT_CLASS_ID, key);
    b.extend(1_u16.to_le_bytes());
    b.extend(style.to_le_bytes());
    for value in margins {
        b.extend(value.to_le_bytes());
    }
    b.extend_from_slice(symbol);
    push_null_marker(&mut b);
    b.extend(7.5_f64.to_le_bytes());
    b
}

/// LineCallout v1 体：符号槽 ×3（Border / AccentBar / LeaderLine）、锚点、
/// Gap、样式、边距 [Left, Right, Top, Bottom, LeaderTolerance]。
fn line_callout(key: u32, border: &[u8], leader: &[u8], style: i32) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &LINE_CALLOUT_CLASS_ID, key);
    b.extend(1_u16.to_le_bytes());
    b.extend_from_slice(border);
    push_null_marker(&mut b);
    b.extend_from_slice(leader);
    push_null_marker(&mut b);
    b.extend(1.5_f64.to_le_bytes());
    b.extend(style.to_le_bytes());
    for value in [1.0_f64, 2.0, 3.0, 4.0, 5.0] {
        b.extend(value.to_le_bytes());
    }
    b
}

/// SimpleLineCallout v1 体：LeaderTolerance、AutoSnap、锚几何、引线符号、锚点。
fn simple_line_callout(key: u32, line: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &SIMPLE_LINE_CALLOUT_CLASS_ID, key);
    b.extend(1_u16.to_le_bytes());
    b.extend(5.0_f64.to_le_bytes());
    b.extend(0xffff_u16.to_le_bytes());
    push_null_marker(&mut b);
    b.extend_from_slice(line);
    push_null_marker(&mut b);
    b
}

/// MarkerTextBackground v1 体：ScaleToFit、标记符号槽。
fn marker_text_background(key: u32, marker: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &MARKER_TEXT_BACKGROUND_CLASS_ID, key);
    b.extend(1_u16.to_le_bytes());
    b.extend(0xffff_u16.to_le_bytes());
    b.extend_from_slice(marker);
    b
}

/// 未闭合符号类的对象头（体在类标识处停止）。
fn unclosed_symbol(key: u32) -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &[0x61; 16], key);
    b
}

/// TextSymbol v4 体：文字颜色 RGB(0x12,0x34,0x56)、无光晕，
/// `ITextBackground` 槽由调用者给出（空标记或完整 callout 体）。
fn text_symbol_body(background: &[u8]) -> Vec<u8> {
    let mut b = 4_u16.to_le_bytes().to_vec();
    b.extend(rgb_color(80, packed_rgb(0x12, 0x34, 0x56)));
    for value in [-1_i32, 3, 1] {
        b.extend(value.to_le_bytes());
    }
    b.extend([0_u8; 2]);
    for _ in 0..3 {
        b.extend(0_f64.to_le_bytes());
    }
    for value in [13_i32, 0] {
        b.extend(value.to_le_bytes());
    }
    push_null_marker(&mut b); // 颜色槽 #2（ShadowColor）
    for _ in 0..2 {
        b.extend(0_f64.to_le_bytes());
    }
    for _ in 0..2 {
        b.extend(0_i32.to_le_bytes());
    }
    for value in [0_f64, 100.0, 100.0] {
        b.extend(value.to_le_bytes());
    }
    b.push(1);
    b.extend(0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(90_f64.to_le_bytes());
    b.push(1);
    b.extend(TEXT_SYMBOL_CLASS_ID);
    b.extend_from_slice(background); // ITextBackground
    push_null_marker(&mut b); // ISymbol #1
    b.extend(string_bytes(""));
    b.extend(8_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes()); // MaskStyle = esriMSNone
    b.extend(0_f64.to_le_bytes()); // MaskSize
    push_null_marker(&mut b); // 遮罩符号
    push_null_marker(&mut b); // IFontDisp
    b.extend(0_u16.to_le_bytes());
    b.extend([0_u8; 16]);
    b.extend(0_u16.to_le_bytes());
    b
}

/// LELP v7 体：表达式 `[JZDH]`、类名「默认」、TextSymbol 槽由调用者给出，
/// BOLP/引擎/包络/容器槽为空。
fn lelp_body_with_text_symbol(text_symbol_slot: &[u8]) -> Vec<u8> {
    let mut b = 7_i16.to_le_bytes().to_vec();
    b.extend(string_bytes("[JZDH]"));
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_f64.to_le_bytes());
    b.extend(0_f64.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(string_bytes("默认"));
    b.extend(string_bytes(""));
    b.extend_from_slice(text_symbol_slot);
    push_null_marker(&mut b); // BOLP 槽
    push_null_marker(&mut b); // 引擎槽
    push_null_marker(&mut b); // 包络槽
    for _ in 0..2 {
        b.extend(0_f64.to_le_bytes());
    }
    b.extend(2_i32.to_le_bytes());
    b.extend(7_i32.to_le_bytes());
    push_null_marker(&mut b); // 容器槽
    b.extend((-1_i16).to_le_bytes());
    b.extend(2_i32.to_le_bytes());
    b
}

/// 解析 LELP 体；`strict` 时要求体完整消费。
fn parse_lelp(bytes: &[u8], strict: bool) -> LelpBody10_1 {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let body = read_label_engine_props_body_10_1(&mut reader, 4096, &mut table, 60)
        .expect("合成 LELP 体应可解析");
    if strict {
        assert_eq!(body.stop, None, "{:?}", body.stop);
        assert_eq!(reader.remaining(), 0);
    }
    body
}

/// 合成一个带 TextSymbol（含指定 `ITextBackground` 槽）的 LELP 体。
fn lelp_with_background(background: &[u8], strict: bool) -> LelpBody10_1 {
    let mut slot = Vec::new();
    push_entry_header(&mut slot, &TEXT_SYMBOL_CLASS_ID, 70);
    slot.extend(text_symbol_body(background));
    parse_lelp(&lelp_body_with_text_symbol(&slot), strict)
}

fn project(body: &LelpBody10_1) -> (LabelClass, Vec<String>) {
    let mut notes = Vec::new();
    let class = project_label_class(body, &mut notes).expect("LELP 应投影为标注类");
    (class, notes)
}

fn has(diagnostics: &[String], code: &str) -> bool {
    diagnostics.iter().any(|d| d.starts_with(code))
}

#[test]
fn balloon_callout_projects_shapes_margins_and_colors() {
    // 矩形：边距 [左 2, 上 1, 右 4, 下 3]，填充 RGB(255,200,100)，轮廓
    // RGB(120,0,0) 0.75 磅。
    let body = lelp_with_background(
        &balloon_callout(
            300,
            0,
            [2.0, 1.0, 4.0, 3.0],
            &fill_symbol(
                301,
                302,
                packed_rgb(255, 200, 100),
                Some(&line_symbol(303, 304, packed_rgb(120, 0, 0), 0.75)),
            ),
        ),
        true,
    );
    let (class, notes) = project(&body);
    assert!(
        !has(&notes, "label-background") && !has(&notes, "label-callout"),
        "{notes:?}"
    );
    assert!(class.callout.is_none());
    let background = class.background.expect("Balloon 应产出背景");
    assert_eq!(background.shape, LabelBackgroundShape::Rectangle);
    assert_eq!(background.style, Some(0));
    assert_eq!(
        background.fill_color,
        Some(Color::Rgb {
            r: 255,
            g: 200,
            b: 100,
            alpha: 255
        })
    );
    assert_eq!(
        background.outline_color,
        Some(Color::Rgb {
            r: 120,
            g: 0,
            b: 0,
            alpha: 255
        })
    );
    assert_eq!(background.outline_width_pt, Some(0.75));
    // Load 顺序 −0x4c/−0x3c/−0x44/−0x34 = Left/Top/Right/Bottom。
    assert_eq!(background.margin_left_pt, Some(2.0));
    assert_eq!(background.margin_top_pt, Some(1.0));
    assert_eq!(background.margin_right_pt, Some(4.0));
    assert_eq!(background.margin_bottom_pt, Some(3.0));

    // 圆角矩形与椭圆：样式枚举 1 / 2。
    for (style, shape) in [
        (1, LabelBackgroundShape::RoundedRectangle),
        (2, LabelBackgroundShape::Oval),
    ] {
        let body = lelp_with_background(
            &balloon_callout(
                300,
                style,
                [2.0, 1.0, 2.0, 1.0],
                &fill_symbol(301, 302, packed_rgb(1, 2, 3), None),
            ),
            true,
        );
        let (class, notes) = project(&body);
        assert!(
            !has(&notes, "label-background") && !has(&notes, "label-callout"),
            "{notes:?}"
        );
        let background = class.background.expect("Balloon 应产出背景");
        assert_eq!(background.shape, shape);
        assert_eq!(background.style, Some(style));
        assert!(background.outline_color.is_none());
        assert_eq!(background.margin_left_pt, Some(2.0));
        assert_eq!(background.margin_top_pt, Some(1.0));
        assert_eq!(background.margin_right_pt, Some(2.0));
        assert_eq!(background.margin_bottom_pt, Some(1.0));
    }
}

#[test]
fn line_callout_projects_border_background_and_leader() {
    let body = lelp_with_background(
        &line_callout(
            400,
            &fill_symbol(401, 402, packed_rgb(250, 240, 230), None),
            &line_symbol(403, 404, packed_rgb(10, 20, 30), 1.5),
            2,
        ),
        true,
    );
    let (class, notes) = project(&body);
    assert!(
        !has(&notes, "label-background") && !has(&notes, "label-callout"),
        "{notes:?}"
    );
    let background = class.background.expect("Border 应产出背景");
    assert_eq!(background.shape, LabelBackgroundShape::Rectangle);
    assert!(background.style.is_none());
    assert_eq!(
        background.fill_color,
        Some(Color::Rgb {
            r: 250,
            g: 240,
            b: 230,
            alpha: 255
        })
    );
    // 边距 [Left, Right, Top, Bottom, LeaderTolerance]。
    assert_eq!(background.margin_left_pt, Some(1.0));
    assert_eq!(background.margin_right_pt, Some(2.0));
    assert_eq!(background.margin_top_pt, Some(3.0));
    assert_eq!(background.margin_bottom_pt, Some(4.0));
    let callout = class.callout.expect("LeaderLine 应产出引线");
    assert_eq!(callout.kind, LabelCalloutKind::Line);
    assert_eq!(callout.style, Some(2));
    assert_eq!(callout.gap, Some(1.5));

    // Border 为空标记是合法状态：只有引线、没有背景，且不诊断。
    let mut empty_border = Vec::new();
    push_null_marker(&mut empty_border);
    let body = lelp_with_background(
        &line_callout(
            400,
            &empty_border,
            &line_symbol(403, 404, packed_rgb(10, 20, 30), 1.5),
            0,
        ),
        true,
    );
    let (class, notes) = project(&body);
    assert!(
        !has(&notes, "label-background") && !has(&notes, "label-callout"),
        "{notes:?}"
    );
    assert!(class.background.is_none());
    assert!(class.callout.is_some());
}

#[test]
fn simple_line_callout_projects_leader_without_background() {
    let body = lelp_with_background(
        &simple_line_callout(500, &line_symbol(501, 502, packed_rgb(9, 8, 7), 2.0)),
        true,
    );
    let (class, notes) = project(&body);
    assert!(
        !has(&notes, "label-background") && !has(&notes, "label-callout"),
        "{notes:?}"
    );
    assert!(class.background.is_none());
    let callout = class.callout.expect("SimpleLineCallout 应产出引线");
    assert_eq!(callout.kind, LabelCalloutKind::SimpleLine);
    assert!(callout.style.is_none() && callout.gap.is_none());
}

#[test]
fn marker_text_background_projects_marker_symbol() {
    let body = lelp_with_background(
        &marker_text_background(600, &marker_symbol(601, 602, packed_rgb(200, 100, 50), 6.0)),
        true,
    );
    let (class, notes) = project(&body);
    assert!(
        !has(&notes, "label-background") && !has(&notes, "label-callout"),
        "{notes:?}"
    );
    assert!(class.callout.is_none());
    let background = class.background.expect("标记背景应产出背景");
    assert_eq!(background.shape, LabelBackgroundShape::Marker);
    assert!(background.margin_left_pt.is_none());
    assert_eq!(
        background.fill_color,
        Some(Color::Rgb {
            r: 200,
            g: 100,
            b: 50,
            alpha: 255
        })
    );
    assert!(background.marker.is_some());
}

#[test]
fn stopped_fill_slot_is_diagnosed_and_writes_no_background() {
    let body = lelp_with_background(
        &balloon_callout(300, 0, [2.0, 1.0, 4.0, 3.0], &unclosed_symbol(301)),
        false,
    );
    assert!(body.stop.is_some(), "填充槽停止应透传到 LELP 体");
    let (class, notes) = project(&body);
    assert!(class.background.is_none() && class.callout.is_none());
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("label-background-partial") && n.contains("嵌套槽停止")),
        "{notes:?}"
    );
    let rendered = super::qgis_labels::render_project_with_layer(Some(Labeling {
        enabled: true,
        classes: vec![class],
    }));
    assert!(!rendered.xml.contains("<background"), "{}", rendered.xml);
    assert!(!rendered.xml.contains("<callout"), "{}", rendered.xml);
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_label_background -- --ignored --nocapture --test-threads=1"]
fn qgis_api_round_trips_background_and_callout() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();

    // 各用例：合成流 → 投影 → to_qgs → 工程文件。
    let cases: Vec<(&str, LabelClass, Vec<&str>)> = vec![
        (
            "balloon_rectangle",
            project(&lelp_with_background(
                &balloon_callout(
                    300,
                    0,
                    [2.0, 1.0, 4.0, 3.0],
                    &fill_symbol(
                        301,
                        302,
                        packed_rgb(255, 200, 100),
                        Some(&line_symbol(303, 304, packed_rgb(120, 0, 0), 0.75)),
                    ),
                ),
                true,
            ))
            .0,
            vec!["label-background-approximate"],
        ),
        (
            "balloon_rounded",
            project(&lelp_with_background(
                &balloon_callout(
                    300,
                    1,
                    [2.0, 1.0, 2.0, 1.0],
                    &fill_symbol(301, 302, packed_rgb(1, 2, 3), None),
                ),
                true,
            ))
            .0,
            vec!["label-background-approximate"],
        ),
        (
            "balloon_oval",
            project(&lelp_with_background(
                &balloon_callout(
                    300,
                    2,
                    [3.0; 4],
                    &fill_symbol(301, 302, packed_rgb(200, 0, 0), None),
                ),
                true,
            ))
            .0,
            vec![],
        ),
        (
            "line_callout",
            project(&lelp_with_background(
                &line_callout(
                    400,
                    &fill_symbol(401, 402, packed_rgb(250, 240, 230), None),
                    &line_symbol(403, 404, packed_rgb(10, 20, 30), 1.5),
                    2,
                ),
                true,
            ))
            .0,
            vec!["label-background-approximate", "label-callout-partial"],
        ),
        (
            "simple_line_callout",
            project(&lelp_with_background(
                &simple_line_callout(500, &line_symbol(501, 502, packed_rgb(9, 8, 7), 2.0)),
                true,
            ))
            .0,
            vec![],
        ),
        (
            "marker_background",
            project(&lelp_with_background(
                &marker_text_background(
                    600,
                    &marker_symbol(601, 602, packed_rgb(200, 100, 50), 6.0),
                ),
                true,
            ))
            .0,
            vec![],
        ),
    ];

    let mut args = Vec::new();
    for (case, class, expected_codes) in cases {
        let rendered = super::qgis_labels::render_project_with_layer(Some(Labeling {
            enabled: true,
            classes: vec![class],
        }));
        // 先在 XML 层确认背景与引线元素确实写出。
        assert!(
            rendered.xml.contains("<labeling type=\"simple\"><settings"),
            "{case}\n{}",
            rendered.xml
        );
        match case {
            "simple_line_callout" => {
                assert!(!rendered.xml.contains("<background"), "{case}");
            }
            "balloon_rectangle" | "balloon_rounded" => {
                assert!(
                    rendered.xml.contains("shapeType=\"0\""),
                    "{case}\n{}",
                    rendered.xml
                );
            }
            "balloon_oval" => assert!(rendered.xml.contains("shapeType=\"2\""), "{case}"),
            "line_callout" => {
                assert!(
                    rendered.xml.contains("<background")
                        && rendered.xml.contains("<callout type=\"simple\">"),
                    "{case}\n{}",
                    rendered.xml
                );
            }
            "marker_background" => assert!(
                rendered.xml.contains("shapeType=\"5\"")
                    && rendered.xml.contains("name=\"markerSymbol\""),
                "{case}\n{}",
                rendered.xml
            ),
            _ => unreachable!(),
        }
        let codes: Vec<&str> = rendered
            .diagnostics
            .iter()
            .map(|d| d.code)
            .filter(|code| {
                code.starts_with("label-background") || code.starts_with("label-callout")
            })
            .collect();
        assert_eq!(codes, expected_codes, "{case}: {codes:?}");
        let path = temp.path().join(format!("{case}.qgs"));
        std::fs::write(&path, &rendered.xml).unwrap();
        args.push(format!("{case}={}", path.display()));
    }

    let result = std::process::Command::new("/usr/bin/python3")
        .arg("-c")
        .arg(
            r#"
import sys
from qgis.core import (Qgis, QgsApplication, QgsProject, QgsUnitTypes,
    QgsTextBackgroundSettings, QgsSimpleLineCallout)
from qgis.PyQt.QtCore import Qt
app = QgsApplication([], False)
app.initQgis()
PT = QgsUnitTypes.RenderUnit.Points
MM = QgsUnitTypes.RenderUnit.Millimeters
PT_TO_MM = 25.4 / 72.0

def rgba(color):
    return (color.red(), color.green(), color.blue(), color.alpha())

def settings(path):
    project = QgsProject()
    assert project.read(path), project.error()
    layers = list(project.mapLayers().values())
    assert len(layers) == 1, len(layers)
    assert layers[0].labelsEnabled(), "labelsEnabled 应为 1"
    labeling = layers[0].labeling()
    assert labeling is not None and labeling.type() == "simple", labeling
    return labeling.settings()

def check_line(callout, rgb, width_pt):
    assert callout is not None and isinstance(callout, QgsSimpleLineCallout), type(callout)
    assert callout.enabled(), "callout 应启用"
    symbol = callout.lineSymbol()
    assert symbol is not None and symbol.symbolLayerCount() == 1, symbol
    layer = symbol.symbolLayer(0)
    assert rgba(layer.color()) == rgb, rgba(layer.color())
    # 线符号沿用图层写出约定：线宽换算为毫米。
    assert abs(layer.width() - width_pt * PT_TO_MM) < 1e-4, layer.width()
    assert layer.widthUnit() == MM, int(layer.widthUnit())

for arg in sys.argv[1:]:
    case, path = arg.split("=", 1)
    s = settings(path)
    format = s.format()
    bg = format.background()
    callout = s.callout()
    if case == "balloon_rectangle":
        assert bg.enabled() and bg.type() == QgsTextBackgroundSettings.ShapeRectangle, (bg.enabled(), bg.type())
        assert bg.sizeType() == QgsTextBackgroundSettings.SizeBuffer, int(bg.sizeType())
        # 左 2/右 4、上 1/下 3 的均值。
        assert abs(bg.size().width() - 3.0) < 1e-9 and abs(bg.size().height() - 2.0) < 1e-9, bg.size()
        assert bg.sizeUnit() == PT, int(bg.sizeUnit())
        assert rgba(bg.fillColor()) == (255, 200, 100, 255), rgba(bg.fillColor())
        assert rgba(bg.strokeColor()) == (120, 0, 0, 255), rgba(bg.strokeColor())
        assert abs(bg.strokeWidth() - 0.75) < 1e-9 and bg.strokeWidthUnit() == PT, (bg.strokeWidth(), int(bg.strokeWidthUnit()))
        assert bg.joinStyle() == Qt.PenJoinStyle.MiterJoin, bg.joinStyle()
        assert callout is None or not callout.enabled()
    elif case == "balloon_rounded":
        assert bg.enabled() and bg.type() == QgsTextBackgroundSettings.ShapeRectangle
        assert bg.joinStyle() == Qt.PenJoinStyle.RoundJoin, bg.joinStyle()
        assert abs(bg.size().width() - 2.0) < 1e-9 and abs(bg.size().height() - 1.0) < 1e-9, bg.size()
        assert rgba(bg.fillColor()) == (1, 2, 3, 255), rgba(bg.fillColor())
        assert callout is None or not callout.enabled()
    elif case == "balloon_oval":
        assert bg.enabled() and bg.type() == QgsTextBackgroundSettings.ShapeEllipse, bg.type()
        assert abs(bg.size().width() - 3.0) < 1e-9 and abs(bg.size().height() - 3.0) < 1e-9, bg.size()
        assert rgba(bg.fillColor()) == (200, 0, 0, 255), rgba(bg.fillColor())
        assert callout is None or not callout.enabled()
    elif case == "line_callout":
        assert bg.enabled() and bg.type() == QgsTextBackgroundSettings.ShapeRectangle
        assert abs(bg.size().width() - 1.5) < 1e-9 and abs(bg.size().height() - 3.5) < 1e-9, bg.size()
        assert rgba(bg.fillColor()) == (250, 240, 230, 255), rgba(bg.fillColor())
        check_line(callout, (10, 20, 30, 255), 1.5)
    elif case == "simple_line_callout":
        assert not bg.enabled(), "SimpleLineCallout 没有背景"
        check_line(callout, (9, 8, 7, 255), 2.0)
    elif case == "marker_background":
        assert bg.enabled() and bg.type() == QgsTextBackgroundSettings.ShapeMarkerSymbol, bg.type()
        marker = bg.markerSymbol()
        assert marker is not None and marker.symbolLayerCount() == 1, marker
        layer = marker.symbolLayer(0)
        assert rgba(layer.color()) == (200, 100, 50, 255), rgba(layer.color())
        assert abs(layer.size() - 6.0 * PT_TO_MM) < 1e-4, layer.size()
        assert layer.sizeUnit() == MM, int(layer.sizeUnit())
        assert callout is None or not callout.enabled()
    else:
        raise AssertionError(case)
    print("ok", case)
print("QGIS", Qgis.QGIS_VERSION)
"#,
        )
        .args(&args)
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
    let stdout = String::from_utf8_lossy(&result.stdout);
    for arg in &args {
        let case = arg.split('=').next().unwrap();
        assert!(
            stdout.lines().any(|line| line == format!("ok {case}")),
            "{case} 未读回：{stdout}"
        );
    }
    assert!(stdout.contains("QGIS "), "{stdout}");
}
