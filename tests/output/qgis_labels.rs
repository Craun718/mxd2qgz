use mxd2qgz::model::{
    CoordinateSystem, DataFrame, DataSource, Extent, LabelClass, LabelFont, Labeling, Layer,
    LayerKind, LayerNode, Map,
};
use mxd2qgz::output::qgis::{WriteOptions, to_qgs};
use mxd2qgz::output::qgis_labels::labeling_xml;
use roxmltree::Document;
use std::path::Path;

fn font(name: Option<&str>) -> LabelFont {
    LabelFont {
        name: name.map(str::to_owned),
        charset: 134,
        weight: 400,
        size_pt: 9.0,
        style_bits: 0,
    }
}

fn class(visible: bool, expression: &str, name: &str, font: Option<LabelFont>) -> LabelClass {
    LabelClass {
        visible,
        expression: expression.to_owned(),
        where_clause: String::new(),
        name: name.to_owned(),
        font,
    }
}

fn has<'a>(diagnostics: &'a [String], code: &str) -> bool {
    diagnostics.iter().any(|d| d.starts_with(code))
}

/// 把 `<labeling>` 片段包进根元素，返回调用方持有后再解析的字符串。
fn wrap_fragment(xml: &str) -> String {
    format!(
        "<r>{}</r>",
        xml.replace("<labeling", "<labeling xmlns=\"urn:x\"")
    )
}

/// 成功路径：返回 XML 与诊断。
fn ok(labeling: &Labeling) -> (String, Vec<String>) {
    match labeling_xml(labeling) {
        Ok((xml, diagnostics)) => (xml.expect("应写出标注配置"), diagnostics),
        Err(diagnostics) => panic!("{diagnostics:?}"),
    }
}

#[test]
fn disabled_labeling_is_not_written() {
    let labeling = Labeling {
        enabled: false,
        classes: vec![class(true, "[JZDH]", "默认", Some(font(Some("SimSun"))))],
    };
    let (xml, diagnostics) = match labeling_xml(&labeling) {
        Ok(result) => result,
        Err(diagnostics) => panic!("禁用标注不应报错：{diagnostics:?}"),
    };
    assert!(xml.is_none());
    assert!(has(&diagnostics, "labeling-disabled"), "{diagnostics:?}");
}

#[test]
fn enabled_labeling_without_classes_is_not_written() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![],
    };
    let (xml, diagnostics) = match labeling_xml(&labeling) {
        Ok(result) => result,
        Err(diagnostics) => panic!("{diagnostics:?}"),
    };
    assert!(xml.is_none());
    assert!(has(&diagnostics, "labeling-partial"), "{diagnostics:?}");
}

#[test]
fn where_clause_is_preserved_as_a_diagnostic_not_a_filter() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![LabelClass {
            visible: true,
            expression: "[JZDH]".into(),
            where_clause: "TYPE = 1".into(),
            name: "默认".into(),
            font: None,
        }],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(
        has(&diagnostics, "where-clause-unconverted"),
        "{diagnostics:?}"
    );
    // 不得把 ArcMap SQL 原文当作 QGIS 过滤器写出。
    assert!(!xml.contains("filter="), "{xml}");
    assert!(!xml.contains("TYPE = 1"), "{xml}");
}

#[test]
fn single_class_maps_field_reference_to_quoted_field_name() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![class(true, "[JZDH]", "默认", Some(font(Some("SimSun"))))],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(
        xml.starts_with("<labeling type=\"simple\"><settings><text-style"),
        "{xml}"
    );
    assert!(
        xml.contains(" fieldName=\"&quot;JZDH&quot;\" isExpression=\"1\""),
        "{xml}"
    );
    assert!(xml.contains("fontFamily=\"SimSun\""), "{xml}");
    assert!(
        xml.contains("fontSize=\"9\" fontSizeUnit=\"Point\""),
        "{xml}"
    );
    assert!(xml.contains("fontWeight=\"400\""), "{xml}");
    assert!(
        has(&diagnostics, "expression-engine-unknown"),
        "{diagnostics:?}"
    );
    assert!(has(&diagnostics, "labeling-partial"), "{diagnostics:?}");
    assert!(has(&diagnostics, "font-charset"), "{diagnostics:?}");
}

#[test]
fn complex_expression_is_not_converted() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![class(
            true,
            "[JZDH] & \"号\"",
            "默认",
            Some(font(Some("SimSun"))),
        )],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(xml.contains(" fieldName=\"\" isExpression=\"0\""), "{xml}");
    assert!(
        !xml.contains("JZDH"),
        "VBScript 原文不得出现在 XML 中：{xml}"
    );
    assert!(
        diagnostics
            .iter()
            .any(|d| d.contains("JZDH") && d.starts_with("labeling-partial")),
        "{diagnostics:?}"
    );
}

#[test]
fn multi_class_uses_rule_based_with_active_flags() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![
            class(true, "[A]", "类一", Some(font(Some("Arial")))),
            class(true, "[C]", "类三", Some(font(Some("Arial")))),
            class(false, "[B]", "类二 <&> \"' 展开", Some(font(Some("KaiTi")))),
        ],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(
        xml.starts_with("<labeling type=\"rule-based\"><rules>"),
        "{xml}"
    );
    let wrapped = wrap_fragment(&xml);
    let document = Document::parse(&wrapped).unwrap();
    let rules: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("rule"))
        .collect();
    assert_eq!(rules.len(), 3);
    assert_eq!(rules[0].attribute("active"), Some("1"));
    assert_eq!(rules[0].attribute("description"), Some("类一"));
    assert_eq!(rules[1].attribute("active"), Some("1"));
    assert_eq!(rules[1].attribute("description"), Some("类三"));
    assert_eq!(rules[2].attribute("active"), Some("0"));
    assert_eq!(rules[2].attribute("description"), Some("类二 <&> \"' 展开"));
    assert!(has(&diagnostics, "label-class-hidden"), "{diagnostics:?}");
    assert!(
        diagnostics
            .iter()
            .any(|d| d.starts_with("labeling-partial") && d.contains("重复标注")),
        "{diagnostics:?}"
    );
}

#[test]
fn font_styles_weight_and_name() {
    let mut bold = font(Some("SimSun"));
    bold.weight = 700;
    bold.style_bits = 0b111;
    let labeling = Labeling {
        enabled: true,
        classes: vec![class(true, "[名称]", "粗体", Some(bold))],
    };
    let (xml, _) = ok(&labeling);
    assert!(xml.contains(" fontFamily=\"SimSun\""), "{xml}");
    assert!(
        xml.contains(
            " fontWeight=\"700\" fontItalic=\"1\" fontUnderline=\"1\" fontStrikeout=\"1\""
        ),
        "{xml}"
    );
    assert!(
        xml.contains(" fieldName=\"&quot;名称&quot;\" isExpression=\"1\""),
        "{xml}"
    );
}

#[test]
fn unavailable_font_name_omits_font_family() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![class(true, "[A]", "无字体名", Some(font(None)))],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(!xml.contains("fontFamily"), "{xml}");
    assert!(
        has(&diagnostics, "font-name-unavailable"),
        "{diagnostics:?}"
    );
    assert!(xml.contains(" fontSize=\"9\""), "{xml}");
}

#[test]
fn missing_font_writes_no_font_attributes() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![class(true, "[A]", "无字体", None)],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(
        xml.contains("<text-style fieldName=\"&quot;A&quot;\" isExpression=\"1\"/>"),
        "{xml}"
    );
    assert!(has(&diagnostics, "font-unavailable"), "{diagnostics:?}");
}

#[test]
fn attribute_values_are_escaped() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![
            class(
                true,
                "[A]",
                "类 <&> \"'\n\t",
                Some(font(Some("宋体 <&> \"'"))),
            ),
            class(false, "[B]", "隐藏", None),
        ],
    };
    let (xml, _) = ok(&labeling);
    assert!(xml.contains("&amp;"), "{xml}");
    assert!(xml.contains("&lt;"), "{xml}");
    assert!(xml.contains("&quot;"), "{xml}");
    assert!(xml.contains("&apos;"), "{xml}");
    assert!(xml.contains("&#10;"), "{xml}");
    assert!(xml.contains("&#9;"), "{xml}");
    let wrapped = wrap_fragment(&xml);
    let document = Document::parse(&wrapped).unwrap();
    let style = document
        .descendants()
        .find(|n| n.has_tag_name("text-style"))
        .unwrap();
    assert_eq!(style.attribute("fontFamily"), Some("宋体 <&> \"'"));
    let rule = document
        .descendants()
        .find(|n| n.has_tag_name("rule"))
        .unwrap();
    assert_eq!(rule.attribute("description"), Some("类 <&> \"'\n\t"));
}

#[test]
fn xml_invalid_control_character_is_rejected() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![class(true, "[A]", "类", Some(font(Some("坏\u{1}字体"))))],
    };
    let result = labeling_xml(&labeling);
    assert!(result.is_err());
    let diagnostics = result.unwrap_err();
    assert!(
        has(&diagnostics, "label-xml-invalid-char"),
        "{diagnostics:?}"
    );
}

#[test]
fn weight_zero_is_omitted_and_out_of_range_is_clamped() {
    let mut light = font(Some("X"));
    light.weight = 0;
    let mut heavy = font(Some("X"));
    heavy.weight = 5000;
    let labeling = Labeling {
        enabled: true,
        classes: vec![
            class(true, "[A]", "常规", Some(light)),
            class(true, "[B]", "超重", Some(heavy)),
        ],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(xml.contains(" fontWeight=\"1000\""), "{xml}");
    assert!(
        has(&diagnostics, "font-weight-unspecified"),
        "{diagnostics:?}"
    );
    assert!(has(&diagnostics, "font-weight-clamped"), "{diagnostics:?}");
}

#[test]
fn non_reference_expressions_are_rejected() {
    for expression in [
        "",
        "[]",
        "[A B]",
        "[A.B]",
        "[A-B]",
        "[[A]]",
        " [A]",
        "[A] ",
        "[A][B]",
        "A",
        "[A]&[B]",
        "[A]&\"x\"",
        "UCase([A])",
        "[A]",
        "[中_1]",
    ] {
        let labeling = Labeling {
            enabled: true,
            classes: vec![class(true, expression, "类", None)],
        };
        let (xml, _) = ok(&labeling);
        let wrapped = wrap_fragment(&xml);
        let document = Document::parse(&wrapped).unwrap();
        let style = document
            .descendants()
            .find(|n| n.has_tag_name("text-style"))
            .unwrap();
        let expected = match expression {
            "[A]" => "\"A\"",
            "[中_1]" => "\"中_1\"",
            _ => "",
        };
        assert_eq!(
            style.attribute("fieldName"),
            Some(expected),
            "{expression:?}"
        );
    }
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test qgis_labels qgis_api -- --ignored --nocapture"]
fn qgis_api_round_trips_labeling_xml() {
    let mut bold = font(Some("SimSun"));
    bold.weight = 700;
    bold.style_bits = 0b011;
    let labeling = Labeling {
        enabled: true,
        classes: vec![
            class(true, "[JZDH]", "类 A", Some(font(Some("Arial")))),
            class(false, "复杂表达式 & \"x\"", "隐藏类", Some(bold)),
        ],
    };
    let (xml, _) = labeling_xml(&labeling).unwrap_or_else(|d| panic!("{d:?}"));
    let xml = xml.unwrap();
    let temp = tempfile::tempdir().unwrap();
    // 复用已通过 QGIS 读回验证的工程壳，只替换标注部分。
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis");
    let map = Map {
        name: Some("labeling".to_owned()),
        frames: vec![DataFrame {
            name: "主框".to_owned(),
            secondary_name: None,
            children: vec![LayerNode::Layer(Layer {
                name: "points".to_owned(),
                visible: true,
                kind: LayerKind::Vector,
                source: Some(DataSource {
                    provider: Some("Shapefile".to_owned()),
                    path: Some("data/points.shp".to_owned()),
                    connection: None,
                    workspace_factory: None,
                    unknown_fields: vec![],
                }),
                raster_band_sources: vec![],
                drawing: None,
                labeling: None,
                crs: Some(CoordinateSystem {
                    definition: "EPSG:4326".to_owned(),
                    projected: None,
                    unknown_fields: vec![],
                }),
                extent: Some(Extent {
                    xmin: 0.,
                    ymin: 0.,
                    xmax: 10.,
                    ymax: 10.,
                }),
                unknown_fields: vec![],
            })],
            crs: Some(CoordinateSystem {
                definition: "EPSG:4326".to_owned(),
                projected: None,
                unknown_fields: vec![],
            }),
            extent: Some(Extent {
                xmin: 0.,
                ymin: 0.,
                xmax: 10.,
                ymax: 10.,
            }),
            unknown_fields: vec![],
        }],
        unknown_fields: vec![],
    };
    let rendered = to_qgs(
        &map,
        &WriteOptions::new(fixtures.to_str().unwrap()),
        "/tmp/output",
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(rendered.xml.contains("labelsEnabled=\"0\""));
    let qgs = rendered
        .xml
        .replacen("labelsEnabled=\"0\"", "labelsEnabled=\"1\"", 1)
        .replacen("</maplayer>", &format!("{xml}</maplayer>"), 1);
    let path = temp.path().join("labels.qgs");
    std::fs::write(&path, qgs).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg("-c")
        .arg(
            r#"
import sys
from qgis.core import Qgis, QgsApplication, QgsProject
app = QgsApplication([], False)
app.initQgis()
project = QgsProject()
assert project.read(sys.argv[1]), project.error()
layer = next(iter(project.mapLayers().values()))
labeling = layer.labeling()
assert labeling.type() == "rule-based", labeling.type()
rules = labeling.rootRule().children()
assert len(rules) == 2, len(rules)
assert rules[0].active() and rules[0].description() == "类 A"
assert rules[0].settings().fieldName == '"JZDH"' and rules[0].settings().isExpression
assert rules[0].settings().format().font().family() == "Arial"
assert rules[1].active() is False and rules[1].description() == "隐藏类"
assert rules[1].settings().fieldName == ""
font = rules[1].settings().format().font()
assert font.weight() == 700 and font.italic() and font.underline() and not font.strikeOut()
assert rules[1].settings().format().size() == 9.0
assert int(rules[1].settings().format().sizeUnit()) == 4  # Points
print("ok", Qgis.QGIS_VERSION)
"#,
        )
        .arg(&path)
        .env("QT_QPA_PLATFORM", "offscreen")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
