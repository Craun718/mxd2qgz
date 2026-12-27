//! 标注类 WHERE 条件的保守翻译与 QGIS 规则过滤器写出测试。
//!
//! 查询条件来自数据源 SQL 方言，不是 MXD 原生解析规则。这里只验证合成
//! `Labeling` 模型的翻译、XML 写出和 PyQGIS 4.4 API 读回，未在 ArcMap
//! 10.1 或 QGIS 界面目视验证。

use mxd2qgz::model::{LabelClass, Labeling};
use mxd2qgz::output::qgis_labels::labeling_xml;
use roxmltree::Document;

fn class(where_clause: &str, visible: bool, name: &str) -> LabelClass {
    LabelClass {
        visible,
        expression: "[NAME]".into(),
        where_clause: where_clause.into(),
        name: name.into(),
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
    }
}

fn ok(labeling: &Labeling) -> (String, Vec<String>) {
    match labeling_xml(labeling) {
        Ok((xml, diagnostics)) => (xml.expect("应写出标注配置"), diagnostics),
        Err(diagnostics) => panic!("{diagnostics:?}"),
    }
}

fn has(diagnostics: &[String], code: &str) -> bool {
    diagnostics
        .iter()
        .any(|diagnostic| diagnostic.starts_with(code))
}

fn filters(xml: &str) -> Vec<Option<String>> {
    let wrapped = format!("<r>{xml}</r>");
    let document = Document::parse(&wrapped).unwrap();
    document
        .descendants()
        .filter(|node| node.has_tag_name("rule"))
        .map(|node| node.attribute("filter").map(str::to_owned))
        .collect()
}

#[test]
fn single_class_where_clause_switches_simple_labeling_to_one_rule() {
    for (where_clause, expected) in [
        ("[TYPE] = 1", "\"TYPE\" = 1"),
        ("\"TYPE\" = 'A'", "\"TYPE\" = 'A'"),
        ("TYPE = 1", "\"TYPE\" = 1"),
        ("[A] <> 1", "\"A\" <> 1"),
        ("[A] != 1", "\"A\" != 1"),
        ("[A] > 1", "\"A\" > 1"),
        ("[A] < 1", "\"A\" < 1"),
        ("[A] >= 1", "\"A\" >= 1"),
        ("[A] <= 1", "\"A\" <= 1"),
        (
            "[A] = 1 OR [B] = 2 AND NOT [C] = 3",
            "\"A\" = 1 OR \"B\" = 2 AND NOT (\"C\" = 3)",
        ),
        (
            "[A] = 1 AND ([B] = 2 OR [C] = 3)",
            "\"A\" = 1 AND (\"B\" = 2 OR \"C\" = 3)",
        ),
        ("[A] = '1' AND [B] = 2", "\"A\" = '1' AND \"B\" = 2"),
        ("[A] IS NULL", "\"A\" IS NULL"),
        ("[A] IS NOT NULL", "\"A\" IS NOT NULL"),
        ("[A] LIKE 'x%'", "\"A\" LIKE 'x%'"),
        ("[A] NOT LIKE 'x%'", "\"A\" NOT LIKE 'x%'"),
        ("[A] IN (1, 2, 3)", "\"A\" IN (1, 2, 3)"),
        ("[A] NOT IN ('x', 'y')", "\"A\" NOT IN ('x', 'y')"),
        ("[A] = 'O''Neil'", "\"A\" = 'O''Neil'"),
        (r"[A] = 'C:\temp\'", r#""A" = 'C:\\temp\\'"#),
        ("[名称_1] = '中文𠀀'", "\"名称_1\" = '中文𠀀'"),
        ("[A] = -1.5e-3", "\"A\" = -1.5e-3"),
        ("[A] = +1", "\"A\" = +1"),
        ("[A] = .5", "\"A\" = .5"),
        (
            "[A] = 'a & b < c > d \"e\"'",
            "\"A\" = 'a & b < c > d \"e\"'",
        ),
        ("[A] = 'line1\nline2\t!'", "\"A\" = 'line1\nline2\t!'"),
        ("NOT NOT [A] = 1", "NOT (NOT (\"A\" = 1))"),
        ("NOT [A] LIKE 'x%'", "NOT (\"A\" LIKE 'x%')"),
        (
            "[A] = 1 Or [B] = 2 aNd NoT [C] is not null",
            "\"A\" = 1 OR \"B\" = 2 AND NOT (\"C\" IS NOT NULL)",
        ),
    ] {
        let (xml, diagnostics) = ok(&Labeling {
            enabled: true,
            classes: vec![class(where_clause, true, "查询类")],
        });
        assert!(
            xml.starts_with("<labeling type=\"rule-based\"><rules><rule "),
            "{where_clause:?}: {xml}"
        );
        assert_eq!(filters(&xml), vec![Some(expected.to_owned())], "{xml}");
        assert!(!xml.contains("filterExpression="), "{xml}");
        assert!(
            !has(&diagnostics, "where-clause-unconverted"),
            "{diagnostics:?}"
        );
    }
}

#[test]
fn unsupported_where_clauses_are_diagnosed_and_omitted() {
    for where_clause in [
        "UPPER([TYPE]) = 'A'",
        "CAST([TYPE] AS INT) = 1",
        "DATE '2020-01-01'",
        "#2020-01-01#",
        "[TYPE] + 1 = 2",
        "[TYPE] BETWEEN 1 AND 2",
        "[TYPE] = NULL",
        "[TYPE] IN ()",
        "[TYPE] IN (SELECT [OTHER] FROM [TABLE])",
        "[TYPE] = 1;",
        "[A.B] = 1",
        "[] = 1",
        "\"A B\" = 1",
        "[ORDER] = 1",
        "[TYPE] = 'x",
        "[TYPE] = 1.",
        "[TYPE] = 1abc",
        "[TYPE] IN (1, 'x')",
        "[TYPE] LIKE 1",
        "[TYPE] LIKE [OTHER]",
        r"[A] LIKE 'x\%'",
        "[TYPE] LIKE 'A*'",
        "[TYPE] LIKE 'A?'",
        "[TYPE] LIKE 'x' ESCAPE '!'",
        "   ",
        "\"A\"\"B\" = 1",
        "\"\"\" = 1",
        "\"\" = 1",
        "[A] IN (1, 2,)",
        "[A] IN (1,,2)",
        "[A] NOT IS NULL",
        "([A] = 1) IS NULL",
        "([A] = 1) = 1",
        "[A] = 1--2",
        "[A] = 1+2",
        "[A] = - 1",
        "[A] = 1名称",
        "NOT [TYPE]",
        "[TYPE] = 1 AND",
        "[TYPE] = '\u{1}'",
    ] {
        let (xml, diagnostics) = ok(&Labeling {
            enabled: true,
            classes: vec![class(where_clause, true, "拒绝类")],
        });
        assert!(
            xml.starts_with("<labeling type=\"simple\"><settings"),
            "{where_clause:?}: {xml}"
        );
        assert_eq!(filters(&xml), Vec::<Option<String>>::new(), "{xml}");
        assert!(
            has(&diagnostics, "where-clause-unconverted"),
            "{diagnostics:?}"
        );
        assert!(
            diagnostics.iter().any(
                |diagnostic| diagnostic.starts_with("where-clause-unconverted")
                    && diagnostic.contains(&format!("{where_clause:?}"))
            ),
            "{where_clause:?}: {diagnostics:?}"
        );
    }
}

#[test]
fn empty_where_clause_keeps_simple_labeling() {
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class("", true, "普通类")],
    });
    assert!(
        xml.starts_with("<labeling type=\"simple\"><settings"),
        "{xml}"
    );
    assert!(!xml.contains("filter="), "{xml}");
    assert!(
        !has(&diagnostics, "where-clause-unconverted"),
        "{diagnostics:?}"
    );
}

#[test]
fn multi_class_and_hidden_class_filters_keep_rule_based_behavior() {
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![
            class("[TYPE] = 1", true, "可见查询类"),
            class("[TYPE] <> 1", false, "隐藏查询类"),
            class("", true, "普通可见类"),
        ],
    });
    assert!(
        xml.starts_with("<labeling type=\"rule-based\"><rules>"),
        "{xml}"
    );
    assert_eq!(
        filters(&xml),
        vec![
            Some("\"TYPE\" = 1".into()),
            Some("\"TYPE\" <> 1".into()),
            None
        ],
        "{xml}"
    );
    let wrapped = format!("<r>{xml}</r>");
    let document = Document::parse(&wrapped).unwrap();
    let active: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("rule"))
        .map(|node| node.attribute("active"))
        .collect();
    assert_eq!(active, vec![Some("1"), Some("0"), Some("1")], "{xml}");
    assert!(has(&diagnostics, "label-class-hidden"), "{diagnostics:?}");
}

#[test]
fn duplicate_warning_is_kept_for_multiple_visible_rules() {
    for labeling in [
        Labeling {
            enabled: true,
            classes: vec![class("", true, "一"), class("", true, "二")],
        },
        Labeling {
            enabled: true,
            classes: vec![
                class("[TYPE] = 1", true, "一"),
                class("[TYPE] = 2", true, "二"),
            ],
        },
        Labeling {
            enabled: true,
            classes: vec![
                class("[TYPE] = 1", true, "有条件"),
                class("", true, "无条件"),
            ],
        },
    ] {
        let (_, diagnostics) = ok(&labeling);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.contains("重复标注")),
            "{diagnostics:?}"
        );
    }
}

#[test]
fn unsupported_where_clause_diagnostic_survives_project_write() {
    let rendered = super::qgis_labels::render_project_with_layer(Some(Labeling {
        enabled: true,
        classes: vec![class("UPPER([TYPE]) = 'A'", true, "诊断类")],
    }));
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "where-clause-unconverted"
                && diagnostic.message.contains("UPPER")),
        "{:?}",
        rendered.diagnostics
    );
    assert!(!rendered.xml.contains("filter="), "{}", rendered.xml);
}

#[test]
fn rejects_overlong_and_deeply_nested_where_clauses() {
    let overlong = format!("[NAME] = '{}'", "a".repeat(17 * 1024));
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class(&overlong, true, "超长类")],
    });
    assert!(xml.starts_with("<labeling type=\"simple\">"), "{xml}");
    assert!(
        diagnostics
            .iter()
            .any(|d| d.starts_with("where-clause-unconverted") && d.contains("过长")),
        "{diagnostics:?}"
    );

    let mut nested = String::from("[TYPE] = 1");
    for _ in 0..100 {
        nested = format!("({nested})");
    }
    let (xml, diagnostics) = ok(&Labeling {
        enabled: true,
        classes: vec![class(&nested, true, "深层嵌套类")],
    });
    assert!(xml.starts_with("<labeling type=\"simple\">"), "{xml}");
    assert!(
        diagnostics
            .iter()
            .any(|d| d.starts_with("where-clause-unconverted") && d.contains("过深")),
        "{diagnostics:?}"
    );
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_label_where -- --ignored --nocapture --test-threads=1"]
fn qgis_api_reads_filters_and_evaluates_them_on_memory_layer() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
    let cases = [
        ("equality", "[TYPE] = 1"),
        ("and_or", "[A] = 1 OR [B] = 2 AND [C] = 3"),
        ("not", "NOT ([TYPE] = 1)"),
        ("double_not", "NOT NOT [TYPE] = 1"),
        ("like", "[NAME] LIKE 'A%'"),
        ("not_like", "[NAME] NOT LIKE 'A%'"),
        ("in", "[TYPE] IN (1, 3)"),
        ("not_in", "[TYPE] NOT IN (1, 3)"),
        ("is_null", "[NOTE] IS NULL"),
        ("is_not_null", "[NOTE] IS NOT NULL"),
        ("escape_quote", "[NOTE] = 'O''Neil'"),
        ("escape_backslash", r"[NOTE] = 'C:\temp\'"),
        ("xml_special", "[NOTE] = 'a & b < c > d \"e\"'"),
        ("unicode_field_ext", "[名称_1] = '中文𠀀'"),
        ("num_sci", "[VAL] = -1.5e-3"),
        ("num_dot", "[VAL] = .5"),
        ("num_plus", "[VAL] = +1"),
    ];
    let labeling = Labeling {
        enabled: true,
        classes: cases
            .iter()
            .map(|(name, where_clause)| class(where_clause, true, name))
            .collect(),
    };
    let rendered = super::qgis_labels::render_project_with_layer(Some(labeling));
    assert!(rendered.xml.contains("filter="), "{}", rendered.xml);
    assert!(
        !rendered.xml.contains("filterExpression="),
        "{}",
        rendered.xml
    );

    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("label_where.qgs");
    std::fs::write(&path, &rendered.xml).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg("-c")
        .arg(
            r###"
import sys
from qgis.core import (
    Qgis, QgsApplication, QgsProject, QgsVectorLayer, QgsFeature,
    QgsExpression, QgsExpressionContext, QgsExpressionContextUtils,
)

app = QgsApplication([], False)
app.initQgis()
project = QgsProject()
assert project.read(sys.argv[1]), project.error()
layers = list(project.mapLayers().values())
assert len(layers) == 1, len(layers)
labeling = layers[0].labeling()
assert labeling is not None and labeling.type() == "rule-based", labeling
rules = labeling.rootRule().children()
names = [
    "equality", "and_or", "not", "double_not", "like", "not_like",
    "in", "not_in", "is_null", "is_not_null",
    "escape_quote", "escape_backslash", "xml_special", "unicode_field_ext",
    "num_sci", "num_dot", "num_plus",
]
expected_filters = [
    '"TYPE" = 1',
    '"A" = 1 OR "B" = 2 AND "C" = 3',
    'NOT ("TYPE" = 1)',
    'NOT (NOT ("TYPE" = 1))',
    '"NAME" LIKE \'A%\'',
    '"NAME" NOT LIKE \'A%\'',
    '"TYPE" IN (1, 3)',
    '"TYPE" NOT IN (1, 3)',
    '"NOTE" IS NULL',
    '"NOTE" IS NOT NULL',
    '"NOTE" = \'O\'\'Neil\'',
    '"NOTE" = \'C:\\\\temp\\\\\'',
    '"NOTE" = \'a & b < c > d "e"\'',
    '"名称_1" = \'中文𠀀\'',
    '"VAL" = -1.5e-3',
    '"VAL" = .5',
    '"VAL" = +1',
]
assert [rule.description() for rule in rules] == names, [r.description() for r in rules]
assert [rule.filterExpression() for rule in rules] == expected_filters, [r.filterExpression() for r in rules]

memory = QgsVectorLayer(
    "Point?field=name:string&field=type:integer&field=a:integer&"
    "field=b:integer&field=c:integer&field=note:string&"
    "field=名称_1:string&field=val:double",
    "where_memory", "memory")
assert memory.isValid()
provider = memory.dataProvider()
rows = [
    ("Alpha", 1, 1, 0, 0, None, "中文𠀀", -0.0015),
    ("beta", 2, 0, 2, 3, "O'Neil", "其他", 0.5),
    ("Another", 3, 0, 0, 0, None, "x", 1.0),
    ("gamma", 4, 0, 0, 0, "C:\\temp\\", "y", 2.0),
    ("delta", 5, 0, 0, 0, 'a & b < c > d "e"', "z", 3.0),
]
features = []
for row in rows:
    feature = QgsFeature(memory.fields())
    for index, value in enumerate(row):
        feature[index] = value
    assert provider.addFeature(feature)
    features.append(feature)

expected_values = [
    [True, False, False, False, False],   # equality
    [True, True, False, False, False],    # and_or
    [False, True, True, True, True],      # not
    [True, False, False, False, False],   # double_not
    [True, False, True, False, False],    # like
    [False, True, False, True, True],     # not_like
    [True, False, True, False, False],    # in
    [False, True, False, True, True],     # not_in
    [True, False, True, False, False],    # is_null
    [False, True, False, True, True],     # is_not_null
    [False, True, False, False, False],   # escape_quote
    [False, False, False, True, False],   # escape_backslash
    [False, False, False, False, True],   # xml_special
    [True, False, False, False, False],   # unicode_field_ext
    [True, False, False, False, False],   # num_sci
    [False, True, False, False, False],   # num_dot
    [False, False, True, False, False],   # num_plus
]
for rule_index, rule in enumerate(rules):
    expression = QgsExpression(rule.filterExpression())
    assert not expression.hasParserError(), (rule.description(), expression.parserErrorString())
    for feature_index, feature in enumerate(features):
        context = QgsExpressionContext()
        context.setFeature(feature)
        context.appendScopes([QgsExpressionContextUtils.layerScope(memory)])
        value = expression.evaluate(context)
        assert not expression.hasEvalError(), (rule.description(), expression.evalErrorString())
        assert bool(value) == expected_values[rule_index][feature_index], (
            rule.description(), feature["name"], value, expected_values[rule_index][feature_index])
print("ok", Qgis.QGIS_VERSION, len(rules), "rules")
app.exitQgis()
"###,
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
