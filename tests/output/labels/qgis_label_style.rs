//! 标注文字颜色与光晕（`IMask`）的写出、投影与 QGIS API 读回测试。

use mxd2qgz::maps::mxd_maps::parse_maps_10_1_with_limits;
use mxd2qgz::model::{
    Color, LabelClass, LabelFont, LabelHalo, Labeling, LayerNode, LineLabelPosition,
};
use mxd2qgz::output::qgis_labels::labeling_xml;
use std::io::Read;
use std::path::Path;

fn class(name: &str, color: Option<Color>, halo: Option<LabelHalo>) -> LabelClass {
    LabelClass {
        visible: true,
        expression: "[JZDH]".into(),
        where_clause: String::new(),
        name: name.into(),
        font: Some(LabelFont {
            name: Some("Arial".into()),
            charset: 0,
            weight: 400,
            size_pt: 9.0,
            style_bits: 0,
        }),
        offset: None,
        units: None,
        which_features: None,
        priority: None,
        min_scale: None,
        max_scale: None,
        line_position: None,
        color,
        halo,
        background: None,
        callout: None,
    }
}

fn ok(labeling: &Labeling) -> (String, Vec<String>) {
    match labeling_xml(labeling) {
        Ok((xml, diagnostics)) => (xml.expect("应写出标注配置"), diagnostics),
        Err(diagnostics) => panic!("{diagnostics:?}"),
    }
}

fn has(diagnostics: &[String], code: &str) -> bool {
    diagnostics.iter().any(|d| d.starts_with(code))
}

fn rgb(r: u8, g: u8, b: u8, alpha: u8) -> Color {
    Color::Rgb { r, g, b, alpha }
}

#[test]
fn text_color_is_written_as_text_color_attribute() {
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class("着色", Some(rgb(12, 34, 56, 78)), None)],
    });
    assert!(
        xml.contains(
            "<text-style fieldName=\"&quot;JZDH&quot;\" isExpression=\"1\" \
             fontFamily=\"Arial\" \
             fontSize=\"9\" fontSizeUnit=\"Point\" fontWeight=\"400\" fontItalic=\"0\" \
             fontUnderline=\"0\" fontStrikeout=\"0\" textColor=\"12,34,56,78\"/>"
        ),
        "{xml}"
    );
    assert!(!xml.contains("<text-buffer"), "{xml}");
    assert!(!has(&diagnostics, "unsupported-color"), "{diagnostics:?}");
    assert!(!has(&diagnostics, "labeling-halo"), "{diagnostics:?}");
}

#[test]
fn missing_color_writes_no_text_color() {
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class("无色", None, None)],
    });
    assert!(!xml.contains("textColor"), "{xml}");
    assert!(!has(&diagnostics, "unsupported-color"), "{diagnostics:?}");
}

#[test]
fn unsupported_text_color_is_diagnosed_and_omitted() {
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class(
            "CMYK",
            Some(Color::Unsupported {
                description: "CmykColor 的 CMYK 字节序未闭合，未换算为 RGB",
            }),
            None,
        )],
    });
    assert!(!xml.contains("textColor"), "{xml}");
    assert!(has(&diagnostics, "unsupported-color"), "{diagnostics:?}");
}

#[test]
fn halo_writes_text_buffer_in_points() {
    let mut with_halo = class(
        "光晕",
        Some(rgb(0, 0, 0, 255)),
        Some(LabelHalo {
            size_pt: 2.0,
            color: rgb(255, 255, 255, 255),
            style: Some(1),
        }),
    );
    with_halo.line_position = Some(LineLabelPosition {
        above: true,
        below: false,
        on_top: false,
        left: false,
        right: false,
        in_line: true,
        at_start: false,
        at_end: false,
        parallel: true,
        perpendicular: false,
        horizontal: false,
        offset: 0.0,
        curved: Some(false),
    });
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![with_halo],
    });
    assert!(
        xml.contains(
            "<text-buffer bufferDraw=\"1\" bufferSize=\"2\" bufferSizeUnits=\"Point\" \
             bufferColor=\"255,255,255,255\"/>"
        ),
        "{xml}"
    );
    assert!(
        xml.contains("textColor=\"0,0,0,255\"/><text-buffer bufferDraw=\"1\"")
            && xml.contains("bufferColor=\"255,255,255,255\"/><placement placement=\"2\""),
        "text-buffer 应位于 text-style 之后、placement 之前：{xml}"
    );
    assert!(has(&diagnostics, "labeling-halo"), "{diagnostics:?}");
}

#[test]
fn halo_with_translucent_color_keeps_alpha_in_buffer_color() {
    let (xml, _) = ok(&Labeling {
        enabled: true,
        classes: vec![class(
            "半透明光晕",
            None,
            Some(LabelHalo {
                size_pt: 1.5,
                color: rgb(98, 76, 54, 210),
                style: Some(1),
            }),
        )],
    });
    assert!(
        xml.contains("bufferSize=\"1.5\"") && xml.contains("bufferColor=\"98,76,54,210\""),
        "{xml}"
    );
    assert!(!xml.contains("bufferColorAlpha"), "{xml}");
}

#[test]
fn halo_without_color_or_style_still_writes_buffer() {
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class(
            "无色光晕",
            None,
            Some(LabelHalo {
                size_pt: 3.0,
                color: rgb(1, 2, 3, 4),
                style: None,
            }),
        )],
    });
    assert!(xml.contains("bufferDraw=\"1\""), "{xml}");
    assert!(!has(&diagnostics, "labeling-halo"), "{diagnostics:?}");
}

#[test]
fn non_finite_or_negative_halo_size_is_diagnosed_and_omitted() {
    for size in [f64::NAN, f64::INFINITY, -1.0] {
        let (xml, diagnostics) = ok(&Labeling {
            enabled: true,
            classes: vec![class(
                "异常大小",
                None,
                Some(LabelHalo {
                    size_pt: size,
                    color: rgb(255, 255, 255, 255),
                    style: Some(1),
                }),
            )],
        });
        assert!(!xml.contains("<text-buffer"), "{size} {xml}");
        assert!(
            has(&diagnostics, "invalid-number"),
            "{size} {diagnostics:?}"
        );
    }
}

#[test]
fn unsupported_halo_color_is_diagnosed_and_omitted() {
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class(
            "CMYK 光晕",
            Some(rgb(0, 0, 0, 255)),
            Some(LabelHalo {
                size_pt: 2.0,
                color: Color::Unsupported {
                    description: "CmykColor 的 CMYK 字节序未闭合，未换算为 RGB",
                },
                style: Some(1),
            }),
        )],
    });
    assert!(!xml.contains("<text-buffer"), "{xml}");
    assert!(
        diagnostics
            .iter()
            .any(|d| d.starts_with("unsupported-color") && d.contains("光晕")),
        "{diagnostics:?}"
    );
}

#[test]
fn partial_diagnostic_no_longer_claims_color_and_buffer_are_unmapped() {
    let (_, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class("默认", Some(rgb(0, 0, 0, 255)), None)],
    });
    let partial: Vec<_> = diagnostics
        .iter()
        .filter(|d| d.starts_with("labeling-partial") && d.contains("已映射"))
        .collect();
    assert_eq!(partial.len(), 1, "{diagnostics:?}");
    assert!(partial[0].contains("文字颜色、光晕"), "{partial:?}");
    assert!(partial[0].contains("文字背景"), "{partial:?}");
    assert!(!partial[0].contains("颜色、缓冲区"), "{partial:?}");
}

/// 参考样本只作辅助观察：断言已开启标注的图层其文字颜色可投影，且样本中
/// 唯一 `MaskStyle=esriMSHalo` 的标注类产出 2 磅白色光晕。
#[test]
fn sample_label_color_and_halo_projection_smoke() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    if !path.exists() {
        return;
    }
    let mut maps = Vec::new();
    cfb::open(&path)
        .expect("打开 OLE 复合文档")
        .open_stream("/Maps")
        .expect("打开 /Maps 流")
        .read_to_end(&mut maps)
        .expect("读取 /Maps");
    let report = parse_maps_10_1_with_limits(&maps, 64, 16 * 1024 * 1024).expect("解析 /Maps");
    let mut labeled_classes = Vec::new();
    for frame in &report.map.frames {
        for node in &frame.children {
            if let LayerNode::Layer(layer) = node
                && let Some(labeling) = &layer.labeling
            {
                for class in &labeling.classes {
                    labeled_classes.push((layer.name.clone(), class.clone()));
                }
            }
        }
    }
    assert!(!labeled_classes.is_empty(), "样本应有标注类");
    for (layer_name, class) in &labeled_classes {
        assert!(
            matches!(class.color, Some(Color::Rgb { alpha, .. }) if alpha > 0),
            "{layer_name:?}/{:?} 的文字颜色应可投影且可见：{:?}",
            class.name,
            class.color
        );
    }
    // 样本两个图层各有一个「默认」标注类，均为 2 磅白色光晕（其中只有一个
    // 图层开启了标注开关）。
    let halos: Vec<_> = labeled_classes
        .iter()
        .filter_map(|(layer, class)| {
            class
                .halo
                .as_ref()
                .map(|halo| (layer.clone(), class.name.clone(), halo.clone()))
        })
        .collect();
    assert_eq!(halos.len(), 2, "{halos:?}");
    for (layer, name, halo) in &halos {
        assert_eq!(name, "默认", "{layer:?}");
        assert_eq!(halo.style, Some(1), "{layer:?}");
        assert_eq!(halo.size_pt, 2.0, "{layer:?}");
        assert_eq!(halo.color, rgb(255, 255, 255, 255), "{layer:?}");
    }
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_label_style -- --ignored --nocapture"]
fn qgis_api_round_trips_text_color_and_buffer() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
    let (xml, _) = labeling_xml(&Labeling {
        enabled: true,
        classes: vec![class(
            "默认",
            Some(rgb(12, 34, 56, 78)),
            Some(LabelHalo {
                size_pt: 2.5,
                color: rgb(98, 76, 54, 210),
                style: Some(1),
            }),
        )],
    })
    .unwrap_or_else(|d| panic!("{d:?}"));
    let xml = xml.expect("应写出标注配置");

    // 工程壳来自已通过 QGIS 读回验证的 `to_qgs`（见 `qgis_labels` 模块）。
    let document = super::qgis_labels::project_xml_with_labeling(&xml);
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("label_style.qgs");
    std::fs::write(&path, document).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg("-c")
        .arg(
            r#"
import sys
from qgis.core import Qgis, QgsApplication, QgsProject, QgsUnitTypes
app = QgsApplication([], False)
app.initQgis()
project = QgsProject()
assert project.read(sys.argv[1]), project.error()
layer = next(iter(project.mapLayers().values()))
labeling = layer.labeling()
assert labeling.type() == "simple", labeling.type()
s = labeling.settings()
format = s.format()
color = format.color()
assert (color.red(), color.green(), color.blue(), color.alpha()) == (12, 34, 56, 78), color
# 先绑定 format 再取 buffer：PyQt 中临时 QgsTextFormat 释放后，
# buffer() 返回的引用会悬空。
buf = format.buffer()
assert buf.enabled(), "bufferDraw=1 应启用光晕"
assert buf.size() == 2.5, buf.size()
assert buf.sizeUnit() == QgsUnitTypes.RenderUnit.Points, int(buf.sizeUnit())
c = buf.color()
assert (c.red(), c.green(), c.blue(), c.alpha()) == (98, 76, 54, 210), c
print("ok", Qgis.QGIS_VERSION)
"#,
        )
        .arg(&path)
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
}
