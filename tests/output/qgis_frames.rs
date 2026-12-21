use mxd2qgz::model::*;
use mxd2qgz::output::qgis_frames::*;
use roxmltree::Document;

fn crs(definition: &str) -> CoordinateSystem {
    CoordinateSystem {
        definition: definition.into(),
        projected: None,
        unknown_fields: vec![],
    }
}

fn layer(name: &str, visible: bool, kind: LayerKind) -> LayerNode {
    LayerNode::Layer(Layer {
        name: name.into(),
        source_offset: None,
        visible,
        kind,
        source: Some(DataSource {
            provider: None,
            path: Some("data/unused.shp".into()),
            connection: None,
            workspace_factory: None,
            unknown_fields: vec![],
        }),
        raster_band_sources: Vec::new(),
        drawing: None,
        raster_drawing: None,
        labeling: None,
        crs: None,
        extent: None,
        unknown_fields: vec![],
    })
}

fn group(name: &str, visible: bool, children: Vec<LayerNode>) -> LayerNode {
    LayerNode::Group(LayerGroup {
        name: name.into(),
        visible,
        children,
        unknown_fields: vec![],
    })
}

fn frame(name: &str, children: Vec<LayerNode>, definition: Option<&str>) -> DataFrame {
    DataFrame {
        name: name.into(),
        secondary_name: None,
        children,
        crs: definition.map(crs),
        extent: None,
        unknown_fields: vec![],
    }
}

fn map() -> Map {
    Map {
        name: Some("多框".into()),
        frames: vec![
            frame(
                "主框",
                vec![layer("主图层", true, LayerKind::Vector)],
                Some("EPSG:4326"),
            ),
            frame(
                "概览 <&> \"'\t\n",
                vec![
                    layer("道路 <&>", true, LayerKind::Vector),
                    group(
                        "地形组",
                        false,
                        vec![
                            layer("影像", false, LayerKind::Raster),
                            group("深层", true, vec![]),
                        ],
                    ),
                ],
                Some("epsg:4326  "),
            ),
            frame("第三框", vec![], Some("EPSG:3857")),
        ],
        layout: None,
        unknown_fields: vec![],
    }
}

fn with_tree<T>(xml: &str, f: impl FnOnce(roxmltree::Node<'_, '_>) -> T) -> T {
    let text = format!(
        "<layer-tree-group name=\"\" checked=\"Qt::Checked\" expanded=\"1\">{xml}</layer-tree-group>"
    );
    let document = Document::parse(&text).unwrap();
    f(document.root_element())
}

#[test]
fn selection_first_index_and_name() {
    let model = map();
    let (index, frame) = select_frame(&model, &FrameSelection::default()).unwrap();
    assert_eq!(index, 0);
    assert_eq!(frame.name, "主框");
    let (index, frame) = select_frame(&model, &FrameSelection::Index(2)).unwrap();
    assert_eq!(index, 2);
    assert_eq!(frame.name, "第三框");
    let (index, frame) =
        select_frame(&model, &FrameSelection::Name("概览 <&> \"'\t\n".into())).unwrap();
    assert_eq!(index, 1);
    assert_eq!(frame.name, "概览 <&> \"'\t\n");
}

#[test]
fn selection_errors() {
    let model = map();
    let error = select_frame(&model, &FrameSelection::Index(3)).unwrap_err();
    assert!(error.contains("0..3"), "{error}");
    let error = select_frame(&model, &FrameSelection::Index(usize::MAX)).unwrap_err();
    assert!(error.contains("0..3"), "{error}");
    let error = select_frame(&model, &FrameSelection::Name("不存在 <x>".into())).unwrap_err();
    assert!(error.contains("可用框名："), "{error}");
    assert!(error.contains("主框、概览"), "{error}");
    assert!(error.contains("不存在 <x>"), "{error}");
    assert!(!error.contains('\n'), "{error}");

    let empty = Map {
        name: None,
        frames: vec![],
        layout: None,
        unknown_fields: vec![],
    };
    assert!(
        select_frame(&empty, &FrameSelection::First)
            .unwrap_err()
            .contains("没有数据框")
    );
    assert!(
        select_frame(&empty, &FrameSelection::Index(0))
            .unwrap_err()
            .contains("没有数据框")
    );
    assert!(
        select_frame(&empty, &FrameSelection::Name("a".into()))
            .unwrap_err()
            .contains("没有数据框")
    );
}

#[test]
fn name_preview_is_escaped_and_truncated() {
    let long = "长".repeat(100);
    let model = Map {
        name: None,
        frames: vec![frame("甲\n乙", vec![], None), frame(&long, vec![], None)],
        layout: None,
        unknown_fields: vec![],
    };
    let error = select_frame(&model, &FrameSelection::Name("乙".into())).unwrap_err();
    assert!(error.contains("甲\\n乙"), "{error}");
    assert!(!error.contains('\n'), "{error}");
    assert!(error.contains("..."), "{error}");
    assert!(error.chars().count() < 160, "{error}");
}

#[test]
fn unselected_groups_keep_hierarchy_visibility_and_prefixed_ids() {
    let model = map();
    let (xml, diagnostics) = unselected_frame_groups_xml(&model, 0).unwrap();
    with_tree(&xml, |root| {
        let groups: Vec<_> = root
            .children()
            .filter(|n| n.has_tag_name("layer-tree-group"))
            .collect();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].attribute("name"), Some("概览 <&> \"'\t\n"));
        assert_eq!(groups[0].attribute("checked"), Some("Qt::Unchecked"));
        assert_eq!(groups[0].attribute("expanded"), Some("0"));
        assert_eq!(groups[1].attribute("name"), Some("第三框"));

        let entries: Vec<_> = groups[0].descendants().filter(|n| n.is_element()).collect();
        let names: Vec<_> = entries
            .iter()
            .map(|n| n.attribute("name").unwrap())
            .collect();
        assert_eq!(
            names,
            ["概览 <&> \"'\t\n", "道路 <&>", "地形组", "影像", "深层"]
        );
        // 组内勾选按源可见性保留；父组未勾选使其在画布上不显示。
        let road = entries[1];
        assert_eq!(road.attribute("checked"), Some("Qt::Checked"));
        assert_eq!(road.attribute("id"), Some("frame_1_0"));
        assert_eq!(road.attribute("providerKey"), Some("ogr"));
        assert_eq!(road.attribute("source"), Some(""));
        let terrain = entries[2];
        assert_eq!(terrain.attribute("checked"), Some("Qt::Unchecked"));
        assert_eq!(terrain.attribute("expanded"), Some("1"));
        let image = entries[3];
        assert_eq!(image.attribute("checked"), Some("Qt::Unchecked"));
        assert_eq!(image.attribute("id"), Some("frame_1_1_0"));
        assert_eq!(image.attribute("providerKey"), Some("gdal"));
        assert_eq!(entries[4].attribute("id"), None);
        assert_eq!(entries[4].attribute("name"), Some("深层"));
    });
    assert_eq!(
        xml,
        "<layer-tree-group name=\"概览 &lt;&amp;&gt; &quot;&apos;&#9;&#10;\" checked=\"Qt::Unchecked\" expanded=\"0\">\
         <layer-tree-layer id=\"frame_1_0\" name=\"道路 &lt;&amp;&gt;\" checked=\"Qt::Checked\" expanded=\"1\" providerKey=\"ogr\" source=\"\"/>\
         <layer-tree-group name=\"地形组\" checked=\"Qt::Unchecked\" expanded=\"1\">\
         <layer-tree-layer id=\"frame_1_1_0\" name=\"影像\" checked=\"Qt::Unchecked\" expanded=\"1\" providerKey=\"gdal\" source=\"\"/>\
         <layer-tree-group name=\"深层\" checked=\"Qt::Checked\" expanded=\"1\"></layer-tree-group>\
         </layer-tree-group></layer-tree-group>\
         <layer-tree-group name=\"第三框\" checked=\"Qt::Unchecked\" expanded=\"0\"></layer-tree-group>"
    );

    assert_eq!(diagnostics.len(), 2);
    assert!(
        diagnostics[0].starts_with("frame-not-selected: frame_1（序号 1）"),
        "{}",
        diagnostics[0]
    );
    assert!(
        diagnostics[0].contains("概览 <&> \"'\\t\\n"),
        "{}",
        diagnostics[0]
    );
    assert!(
        diagnostics[0].contains("不构造数据源 URI"),
        "{}",
        diagnostics[0]
    );
    assert!(
        diagnostics[1].starts_with("frame-not-selected: frame_2（序号 2）"),
        "{}",
        diagnostics[1]
    );
    assert!(diagnostics[1].contains("第三框"), "{}", diagnostics[1]);
}

#[test]
fn selecting_last_frame_keeps_earlier_frames() {
    let model = map();
    let (index, _) = select_frame(&model, &FrameSelection::Name("第三框".into())).unwrap();
    let (xml, diagnostics) = unselected_frame_groups_xml(&model, index).unwrap();
    with_tree(&xml, |root| {
        let names: Vec<_> = root
            .children()
            .filter(|n| n.is_element())
            .map(|n| n.attribute("name").unwrap())
            .collect();
        assert_eq!(names, ["主框", "概览 <&> \"'\t\n"]);
    });
    assert_eq!(diagnostics.len(), 2);
    assert!(
        diagnostics
            .iter()
            .all(|d| d.starts_with("frame-not-selected: "))
    );
    assert!(diagnostics[1].contains("frame_1"));
}

#[test]
fn single_frame_has_no_groups_or_diagnostics() {
    let model = Map {
        name: None,
        frames: vec![frame("唯一", vec![], None)],
        layout: None,
        unknown_fields: vec![],
    };
    let (xml, diagnostics) = unselected_frame_groups_xml(&model, 0).unwrap();
    assert_eq!(xml, "");
    assert!(diagnostics.is_empty());
}

#[test]
fn out_of_range_selected_index_is_an_error() {
    let model = map();
    assert!(unselected_frame_groups_xml(&model, 3).is_err());
    let error = unselected_frame_groups_xml(
        &Map {
            name: None,
            frames: vec![],
            layout: None,
            unknown_fields: vec![],
        },
        0,
    )
    .unwrap_err();
    assert!(error.contains("0..0"), "{error}");
}

#[test]
fn nesting_over_limit_is_an_error() {
    let mut node = layer("叶", true, LayerKind::Vector);
    for _ in 0..130 {
        node = group("g", true, vec![node]);
    }
    let model = Map {
        name: None,
        frames: vec![frame("主", vec![], None), frame("副", vec![node], None)],
        layout: None,
        unknown_fields: vec![],
    };
    assert!(unselected_frame_groups_xml(&model, 0).is_err());
}

#[test]
fn crs_difference_ignores_case_and_whitespace() {
    let a = frame("a", vec![], Some("EPSG:4326"));
    let b = frame("b", vec![], Some(" epsg:4326 "));
    let c = frame("c", vec![], Some("EPSG:3857"));
    let d = frame("d", vec![], None);
    assert!(!frame_crs_differs(&a, &b));
    assert!(!frame_crs_differs(&b, &a));
    assert!(frame_crs_differs(&a, &c));
    assert!(frame_crs_differs(&a, &d));
    assert!(frame_crs_differs(&d, &a));
    assert!(frame_crs_differs(&d, &d));
}

/// QGIS API 实测：占位图层条目在 `QgsProject.read()` 后保留名称、勾选与层级。
/// 需要 `/usr/bin/python3` 的 QGIS 4.x；运行
/// `cargo test --test qgis_frames qgis_api -- --ignored --nocapture`。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test qgis_frames qgis_api -- --ignored --nocapture"]
fn qgis_api_keeps_unselected_frame_groups() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let model = map();
    let (groups, diagnostics) = unselected_frame_groups_xml(&model, 0).unwrap();
    assert_eq!(diagnostics.len(), 2);
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <qgis version=\"4.2.3-Belém do Pará\" projectname=\"多框\">\
         <homePath path=\"\"/><title>多框</title>\
         <projectCrs><spatialrefsys/></projectCrs>\
         <layer-tree-group name=\"\" checked=\"Qt::Checked\" expanded=\"1\">{groups}\
         <custom-order enabled=\"0\"/></layer-tree-group>\
         <projectlayers></projectlayers>\
         <properties name=\"properties\"><properties name=\"Paths\"><properties name=\"Absolute\" type=\"bool\">false</properties></properties>\
         <properties name=\"SpatialRefSys\"><properties name=\"ProjectionsEnabled\" type=\"int\">1</properties></properties></properties>\
         </qgis>\n"
    );
    let temp = tempfile::tempdir().unwrap();
    let path = temp.path().join("frames.qgs");
    std::fs::write(&path, xml).unwrap();

    let script = temp.path().join("check.py");
    std::fs::write(
        &script,
        r#"import sys
from qgis.core import QgsApplication, QgsProject

app = QgsApplication([], False)
app.initQgis()
project = QgsProject.instance()
assert project.read(sys.argv[1]), project.error()
root = project.layerTreeRoot()
groups = root.findGroups()
assert len(groups) == 2, [g.name() for g in groups]
overview, third = groups
assert overview.name() == "概览 <&> \"'\t\n", overview.name()
assert not overview.itemVisibilityChecked()
assert not overview.isExpanded()
road = overview.findLayer("frame_1_0")
assert road is not None
assert road.name() == "道路 <&>"
assert road.itemVisibilityChecked()
assert not road.isVisible()
terrain = overview.findGroup("地形组")
assert terrain is not None
assert not terrain.itemVisibilityChecked()
image = terrain.findLayer("frame_1_1_0")
assert image is not None
assert not image.itemVisibilityChecked()
assert image.name() == "影像"
deep = terrain.findGroup("深层")
assert deep is not None
assert deep.itemVisibilityChecked()
assert third.name() == "第三框"
assert not third.itemVisibilityChecked()
assert not project.mapLayers()
print("ok", len(groups))
app.exitQgis()
"#,
    )
    .unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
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
    println!("{}", String::from_utf8_lossy(&result.stdout).trim());
}
