use mxd2qgz::model::{
    CoordinateSystem, DataFrame, DataSource, Extent, LabelClass, LabelFont, LabelWhichFeatures,
    Labeling, Layer, LayerKind, LayerNode, LineLabelPosition, Map,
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
        offset: None,
        units: None,
        which_features: None,
        priority: None,
        min_scale: None,
        max_scale: None,
        line_position: None,
        color: None,
        halo: None,
        background: None,
        callout: None,
    }
}

/// ArcMap 10.1 默认的线放置标志（Above、InLine、Parallel 为真）。
fn default_line_position() -> LineLabelPosition {
    LineLabelPosition {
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
fn unsupported_where_clause_is_preserved_as_a_diagnostic_not_a_filter() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![LabelClass {
            visible: true,
            expression: "[JZDH]".into(),
            where_clause: "UPPER([TYPE]) = 'A'".into(),
            name: "默认".into(),
            font: None,
            offset: None,
            units: None,
            which_features: None,
            priority: None,
            min_scale: None,
            max_scale: None,
            line_position: None,
            color: None,
            halo: None,
            background: None,
            callout: None,
        }],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(
        has(&diagnostics, "where-clause-unconverted"),
        "{diagnostics:?}"
    );
    // 不得把 ArcMap SQL 原文当作 QGIS 过滤器写出。
    assert!(!xml.contains("filter="), "{xml}");
    assert!(!xml.contains("UPPER"), "{xml}");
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

/// 取 `<placement>` 元素。
fn placement_element<'a>(document: &'a roxmltree::Document<'a>) -> roxmltree::Node<'a, 'a> {
    document
        .descendants()
        .find(|n| n.has_tag_name("placement"))
        .expect("应有 placement 元素")
}

fn rendering_element<'a>(document: &'a roxmltree::Document<'a>) -> Option<roxmltree::Node<'a, 'a>> {
    document.descendants().find(|n| n.has_tag_name("rendering"))
}

#[test]
fn placement_without_any_placement_fields_is_not_written() {
    let labeling = Labeling {
        enabled: true,
        classes: vec![class(true, "[A]", "类", None)],
    };
    let (xml, diagnostics) = ok(&labeling);
    assert!(!xml.contains("<placement"), "{xml}");
    assert!(!xml.contains("<rendering"), "{xml}");
    assert!(
        !has(&diagnostics, "labeling-placement"),
        "无放置字段时不应产生放置诊断：{diagnostics:?}"
    );
}

#[test]
fn line_position_flags_map_to_qgis_placement_flags() {
    let mut c = class(true, "[A]", "线", None);
    c.line_position = Some(LineLabelPosition {
        above: true,
        below: true,
        on_top: true,
        ..default_line_position()
    });
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![c],
    });
    let wrapped = wrap_fragment(&xml);
    let document = Document::parse(&wrapped).unwrap();
    let placement = placement_element(&document);
    // OnLine(1) | AboveLine(2) | BelowLine(4) | MapOrientation(8)。
    assert_eq!(placement.attribute("placement"), Some("2"));
    assert_eq!(placement.attribute("placementFlags"), Some("15"));
    // InLine 与 Parallel 在 ArcMap 默认为真，QGIS 无对应，只诊断。
    assert!(
        diagnostics
            .iter()
            .any(|d| d.starts_with("labeling-placement-partial")
                && d.contains("InLine")
                && d.contains("Parallel")),
        "{diagnostics:?}"
    );
    assert!(
        !has(&diagnostics, "labeling-placement-approximate"),
        "{diagnostics:?}"
    );
}

#[test]
fn curved_and_horizontal_are_approximate_and_win_over_line_flags() {
    let mut curved = class(true, "[A]", "曲线", None);
    let mut position = default_line_position();
    position.curved = Some(true);
    curved.line_position = Some(position);
    let mut horizontal = class(false, "[B]", "水平", None);
    let mut position = default_line_position();
    position.curved = Some(false);
    position.horizontal = true;
    horizontal.line_position = Some(position);
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![curved, horizontal],
    });
    let wrapped = wrap_fragment(&xml);
    let document = Document::parse(&wrapped).unwrap();
    let placements: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("placement"))
        .collect();
    assert_eq!(placements.len(), 2);
    assert_eq!(placements[0].attribute("placement"), Some("3"));
    assert_eq!(placements[1].attribute("placement"), Some("4"));
    assert_eq!(
        diagnostics
            .iter()
            .filter(|d| d.starts_with("labeling-placement-approximate"))
            .count(),
        2,
        "{diagnostics:?}"
    );
}

#[test]
fn offset_requires_a_confirmed_unit() {
    let mut points = class(true, "[A]", "磅", None);
    points.offset = Some(3.0);
    points.units = Some(2);
    let mut unknown = class(false, "[B]", "未知单位", None);
    unknown.offset = Some(3.0);
    unknown.units = None;
    let mut degrees = class(false, "[C]", "度", None);
    degrees.offset = Some(3.0);
    degrees.units = Some(11);
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![points, unknown, degrees],
    });
    let wrapped = wrap_fragment(&xml);
    let document = Document::parse(&wrapped).unwrap();
    let placements: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("placement"))
        .collect();
    assert_eq!(placements.len(), 1, "只有单位已确认的类写 dist：{xml}");
    assert_eq!(placements[0].attribute("dist"), Some("3"));
    assert_eq!(placements[0].attribute("distUnits"), Some("Point"));
    assert_eq!(
        diagnostics
            .iter()
            .filter(|d| d.starts_with("labeling-placement-units-unknown"))
            .count(),
        2,
        "{diagnostics:?}"
    );
}

#[test]
fn priority_and_scale_range_are_written() {
    let mut c = class(true, "[A]", "类", None);
    c.priority = Some(7);
    // ArcMap：MinimumScale 是最缩小的分母，MaximumScale 是最放大的分母。
    c.min_scale = Some(25_000.0);
    c.max_scale = Some(5_000.0);
    let (xml, _) = ok(&Labeling {
        enabled: true,
        classes: vec![c],
    });
    let wrapped = wrap_fragment(&xml);
    let document = Document::parse(&wrapped).unwrap();
    let placement = placement_element(&document);
    assert_eq!(placement.attribute("priority"), Some("7"));
    let rendering = rendering_element(&document).expect("应有 rendering 元素");
    assert_eq!(rendering.attribute("scaleVisibility"), Some("1"));
    // QGIS：scaleMin 是最小分母（最放大），scaleMax 是最大分母（最缩小）。
    assert_eq!(rendering.attribute("scaleMin"), Some("5000"));
    assert_eq!(rendering.attribute("scaleMax"), Some("25000"));
}

#[test]
fn priority_out_of_range_is_clamped_and_zero_scale_range_is_omitted() {
    let mut c = class(true, "[A]", "类", None);
    c.priority = Some(99);
    c.min_scale = Some(0.0);
    c.max_scale = Some(0.0);
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![c],
    });
    let wrapped = wrap_fragment(&xml);
    let document = Document::parse(&wrapped).unwrap();
    assert_eq!(
        placement_element(&document).attribute("priority"),
        Some("10")
    );
    assert!(rendering_element(&document).is_none(), "{xml}");
    assert!(
        has(&diagnostics, "labeling-placement-clamped"),
        "{diagnostics:?}"
    );
}

#[test]
fn which_features_other_than_all_is_reported_as_unmapped() {
    let mut c = class(true, "[A]", "类", None);
    c.which_features = Some(LabelWhichFeatures::SelectedFeatures);
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![c],
    });
    assert!(!xml.contains("<placement"), "{xml}");
    assert!(
        diagnostics
            .iter()
            .any(|d| d.starts_with("labeling-placement-partial")
                && d.contains("esriSelectedFeatures")),
        "{diagnostics:?}"
    );
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test qgis_labels qgis_api -- --ignored --nocapture"]
fn qgis_api_round_trips_labeling_xml() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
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
                source_offset: None,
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
                raster_drawing: None,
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
        layout: None,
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
/// 用已通过 QGIS 读回验证的工程壳包住一段 `<labeling>`，返回完整 `.qgs`。
pub(crate) fn render_project_with_layer(
    labeling: Option<Labeling>,
) -> mxd2qgz::output::qgis::QgsOutput {
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis");
    let map = Map {
        name: Some("labeling".to_owned()),
        frames: vec![DataFrame {
            name: "主框".to_owned(),
            secondary_name: None,
            children: vec![LayerNode::Layer(Layer {
                name: "points".to_owned(),
                source_offset: None,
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
                raster_drawing: None,
                labeling,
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
        layout: None,
        unknown_fields: vec![],
    };
    to_qgs(
        &map,
        &WriteOptions::new(fixtures.to_str().unwrap()),
        "/tmp/output",
    )
    .unwrap_or_else(|error| panic!("{error}"))
}

/// 用 [`render_project_with_layer`] 写出后，把 `labelsEnabled` 打开并插入
/// 一段 `<labeling>` XML（供 QGIS API 读回）。
pub(crate) fn project_xml_with_labeling(labeling_xml: &str) -> String {
    let rendered = render_project_with_layer(None);
    assert!(rendered.xml.contains("labelsEnabled=\"0\""));
    rendered
        .xml
        .replacen("labelsEnabled=\"0\"", "labelsEnabled=\"1\"", 1)
        .replacen("</maplayer>", &format!("{labeling_xml}</maplayer>"), 1)
}

#[test]
fn label_visibility_combinations_survive_project_write() {
    let visible = class(true, "[A]", "可见类", None);
    let hidden = class(false, "[B]", "隐藏类", None);
    for (layer_enabled, classes, labels_enabled, has_labeling, has_rule, active) in [
        (false, vec![visible.clone()], "0", false, false, None),
        (true, vec![visible.clone()], "1", true, false, None),
        (
            true,
            vec![visible.clone(), hidden.clone()],
            "1",
            true,
            true,
            Some("0"),
        ),
        (true, vec![hidden.clone()], "1", true, true, Some("0")),
    ] {
        let rendered = render_project_with_layer(Some(Labeling {
            enabled: layer_enabled,
            classes,
        }));
        assert!(
            rendered
                .xml
                .contains(&format!("labelsEnabled=\"{labels_enabled}\"")),
            "{labels_enabled:?}\n{}",
            rendered.xml
        );
        assert_eq!(rendered.xml.contains("<labeling"), has_labeling);
        assert_eq!(rendered.xml.contains("<rule "), has_rule);
        if let Some(active) = active {
            assert!(
                rendered.xml.contains(&format!(" active=\"{active}\"")),
                "{}",
                rendered.xml
            );
        }
        let codes: Vec<_> = rendered
            .diagnostics
            .iter()
            .map(|d| d.code)
            .filter(|code| code.starts_with("labeling") || code.starts_with("label-"))
            .collect();
        if !layer_enabled {
            assert!(codes.contains(&"labeling-disabled"), "{codes:?}");
        }
        if has_rule {
            assert!(codes.contains(&"label-class-hidden"), "{codes:?}");
        }
    }
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_labels -- --ignored --nocapture"]
fn qgis_api_round_trips_placement_xml() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
    let mut line = class(true, "[JZDH]", "线标注", Some(font(Some("Arial"))));
    line.offset = Some(2.5);
    line.units = Some(2);
    line.which_features = Some(LabelWhichFeatures::AllFeatures);
    line.priority = Some(8);
    line.min_scale = Some(50_000.0);
    line.max_scale = Some(5_000.0);
    line.line_position = Some(LineLabelPosition {
        above: true,
        below: true,
        ..default_line_position()
    });
    let (xml, diagnostics) = labeling_xml(&Labeling {
        enabled: true,
        classes: vec![line],
    })
    .unwrap_or_else(|d| panic!("{d:?}"));
    let xml = xml.unwrap();
    assert!(
        diagnostics
            .iter()
            .any(|d| d.starts_with("labeling-placement-partial")),
        "{diagnostics:?}"
    );
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("placement.qgs");
    std::fs::write(&path, project_xml_with_labeling(&xml)).unwrap();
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
assert s.placement == Qgis.LabelPlacement.Line, s.placement
flags = s.lineSettings().placementFlags()
assert flags & Qgis.LabelLinePlacementFlag.AboveLine, flags
assert flags & Qgis.LabelLinePlacementFlag.BelowLine, flags
assert flags & Qgis.LabelLinePlacementFlag.MapOrientation, flags
assert not flags & Qgis.LabelLinePlacementFlag.OnLine, flags
assert s.dist == 2.5, s.dist
assert s.distUnits == QgsUnitTypes.RenderUnit.Points, int(s.distUnits)
assert s.priority == 8, s.priority
assert s.scaleVisibility, "scaleVisibility 应开启"
assert s.minimumScale == 50000.0, s.minimumScale  # QGIS: most zoomed out
assert s.maximumScale == 5000.0, s.maximumScale  # QGIS: most zoomed in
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
