//! 多数据框输出：每个数据框都生成真实 `maplayer`，未选框整体位于未勾选的
//! 图层树组；布局地图项按数据框绑定图层集。

use mxd2qgz::model::*;
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::output::qgis_frames::*;
use roxmltree::Document;
use std::path::{Path, PathBuf};

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis")
}

fn options() -> WriteOptions {
    WriteOptions::new(fixtures().to_str().unwrap())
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
        xmin: 0.,
        ymin: 0.,
        xmax: 10.,
        ymax: 10.,
    }
}

fn layer(name: &str, visible: bool) -> LayerNode {
    LayerNode::Layer(Layer {
        name: name.into(),
        source_offset: None,
        visible,
        kind: LayerKind::Vector,
        source: Some(DataSource {
            provider: Some("Shapefile".into()),
            path: Some("data/points.shp".into()),
            connection: None,
            workspace_factory: None,
            unknown_fields: vec![],
        }),
        raster_band_sources: Vec::new(),
        drawing: None,
        raster_drawing: None,
        labeling: None,
        crs: Some(crs()),
        extent: Some(extent()),
        unknown_fields: vec![],
    })
}

fn group(name: &str, visible: bool, children: Vec<LayerNode>) -> LayerNode {
    LayerNode::Group(LayerGroup {
        name: name.into(),
        visible,
        children,
        degrade_unwritable_children: false,
        unknown_fields: vec![],
    })
}

fn frame(name: &str, children: Vec<LayerNode>, definition: Option<&str>) -> DataFrame {
    DataFrame {
        name: name.into(),
        secondary_name: None,
        children,
        crs: definition.map(|definition| CoordinateSystem {
            definition: definition.into(),
            projected: None,
            unknown_fields: vec![],
        }),
        extent: Some(extent()),
        unknown_fields: vec![],
    }
}

/// 双框加一个空框：主框两层（其中一层在组内），概览框含可见层、不可见组
/// 与空组。
fn map() -> Map {
    Map {
        name: Some("多框".into()),
        frames: vec![
            frame(
                "主框",
                vec![
                    layer("主图层", true),
                    group("底图组", false, vec![layer("底图", true)]),
                ],
                Some("EPSG:4326"),
            ),
            frame(
                "概览 <&> \"'\t\n",
                vec![
                    layer("道路 <&>", true),
                    group(
                        "地形组",
                        false,
                        vec![layer("影像", false), group("深层", true, vec![])],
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

fn render(map: &Map) -> qgis::QgsOutput {
    qgis::to_qgs(map, &options(), "/tmp/output").unwrap()
}

fn root_children<'a>(document: &'a Document) -> Vec<roxmltree::Node<'a, 'a>> {
    let root = document.root_element();
    let tree = root
        .children()
        .find(|n| n.has_tag_name("layer-tree-group"))
        .unwrap();
    tree.children()
        .filter(|n| n.is_element() && !n.has_tag_name("custom-order"))
        .collect()
}

fn names<'a>(children: &[roxmltree::Node<'a, 'a>]) -> Vec<&'a str> {
    children
        .iter()
        .map(|n| n.attribute("name").unwrap_or_default())
        .collect()
}

fn maplayer_ids<'a>(document: &'a Document, prefix: &str) -> Vec<&'a str> {
    document
        .descendants()
        .filter(|n| n.has_tag_name("maplayer"))
        .filter_map(|n| {
            let id = n
                .children()
                .find(|child| child.has_tag_name("id"))?
                .text()?;
            id.starts_with(prefix).then_some(id)
        })
        .collect()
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
fn every_frame_writes_real_layers_and_unselected_frames_are_unchecked_groups() {
    let model = map();
    let rendered = render(&model);
    let document = Document::parse(&rendered.xml).unwrap();

    // 每个框的叶图层都有真实 maplayer，id 与 frame_layer_ids 的规则一致。
    for (index, frame) in model.frames.iter().enumerate() {
        let expected = frame_layer_ids(frame, index);
        assert_eq!(
            maplayer_ids(&document, &frame_layer_prefix(index)),
            expected,
            "frame {index}"
        );
        assert_eq!(qgis::frame_layer_ids(frame, index), expected);
    }
    assert_eq!(
        frame_layer_ids(&model.frames[0], 0),
        ["mxd2qgz_frame_0_0", "mxd2qgz_frame_0_1_0"]
    );
    assert_eq!(
        frame_layer_ids(&model.frames[1], 1),
        ["mxd2qgz_frame_1_0", "mxd2qgz_frame_1_1_0"]
    );
    assert!(frame_layer_ids(&model.frames[2], 2).is_empty());

    // 选中框的树直接位于根下；未选框各为一个未勾选组，空框也保留组。
    let children = root_children(&document);
    let names = names(&children);
    assert_eq!(names, ["主图层", "底图组", "概览 <&> \"'\t\n", "第三框"]);
    assert_eq!(children[0].attribute("id"), Some("mxd2qgz_frame_0_0"));
    assert_eq!(children[1].attribute("checked"), Some("Qt::Unchecked"));
    let overview = children[2];
    assert_eq!(overview.attribute("checked"), Some("Qt::Unchecked"));
    assert_eq!(overview.attribute("expanded"), Some("0"));
    let entries: Vec<_> = overview.descendants().filter(|n| n.is_element()).collect();
    let names: Vec<_> = entries
        .iter()
        .map(|n| n.attribute("name").unwrap())
        .collect();
    assert_eq!(
        names,
        ["概览 <&> \"'\t\n", "道路 <&>", "地形组", "影像", "深层"]
    );
    // 组内勾选按源可见性保留；父组未勾选使其在主画布上不显示。
    let road = entries[1];
    assert_eq!(road.attribute("checked"), Some("Qt::Checked"));
    assert_eq!(road.attribute("id"), Some("mxd2qgz_frame_1_0"));
    assert_eq!(road.attribute("providerKey"), Some("ogr"));
    let terrain = entries[2];
    assert_eq!(terrain.attribute("checked"), Some("Qt::Unchecked"));
    assert_eq!(terrain.attribute("expanded"), Some("1"));
    let image = entries[3];
    assert_eq!(image.attribute("checked"), Some("Qt::Unchecked"));
    assert_eq!(image.attribute("id"), Some("mxd2qgz_frame_1_1_0"));
    assert_eq!(entries[4].attribute("id"), None);
    assert_eq!(entries[4].attribute("name"), Some("深层"));
    assert_eq!(children[3].attribute("checked"), Some("Qt::Unchecked"));
    assert!(!children[3].has_children());

    // 未选框图层条目带真实数据源，并与对应 maplayer 的 datasource 一致。
    for entry in [road, image] {
        let source = entry.attribute("source").unwrap();
        assert!(source.ends_with("points.shp"), "{source}");
        let id = entry.attribute("id").unwrap();
        let maplayer = document
            .descendants()
            .find(|n| {
                n.has_tag_name("maplayer")
                    && n.children()
                        .any(|child| child.has_tag_name("id") && child.text() == Some(id))
            })
            .unwrap();
        let datasource = maplayer
            .children()
            .find(|child| child.has_tag_name("datasource"))
            .unwrap()
            .text()
            .unwrap();
        assert_eq!(source, datasource);
    }

    // 每个未选框一条诊断：说明图层已作为真实图层写出、勾选组即可显示。
    let not_selected: Vec<_> = rendered
        .diagnostics
        .iter()
        .filter(|d| d.code == "frame-not-selected")
        .collect();
    assert_eq!(not_selected.len(), 2, "{:?}", rendered.diagnostics);
    assert!(
        not_selected[0]
            .message
            .contains("frame_1（序号 1）「概览 <&> \"'\\t\\n」")
    );
    assert!(
        not_selected[0]
            .message
            .contains("该框图层已作为真实图层写出，位于未勾选组；在 QGIS 中勾选该组即可显示")
    );
    assert!(!not_selected[0].message.contains("占位"));
    assert!(
        not_selected[1]
            .message
            .contains("frame_2（序号 2）「第三框」")
    );
    assert!(not_selected.iter().all(|d| d.location == "map"));
    // 未选框图层的样式诊断随图层一并写出。
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|d| d.code == "default-style" && d.location.starts_with("mxd2qgz_frame_1_0"))
    );
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|d| d.code == "frame-crs-differs" && d.location == "frame_2")
    );
}

#[test]
fn selecting_last_frame_keeps_earlier_frames_as_groups() {
    let mut options = options();
    options.frame_selection = FrameSelection::Index(2);
    let rendered = qgis::to_qgs(&map(), &options, "/tmp/output").unwrap();
    let document = Document::parse(&rendered.xml).unwrap();
    let children = root_children(&document);
    let names = names(&children);
    assert_eq!(names, ["主框", "概览 <&> \"'\t\n"]);
    assert!(
        children
            .iter()
            .all(|n| n.attribute("checked") == Some("Qt::Unchecked"))
    );
    // 选中框（空）没有条目，但其余两框的图层仍是真实 maplayer。
    assert_eq!(
        maplayer_ids(&document, "mxd2qgz_frame_0"),
        ["mxd2qgz_frame_0_0", "mxd2qgz_frame_0_1_0"]
    );
    assert_eq!(
        maplayer_ids(&document, "mxd2qgz_frame_1"),
        ["mxd2qgz_frame_1_0", "mxd2qgz_frame_1_1_0"]
    );
    let messages: Vec<_> = rendered
        .diagnostics
        .iter()
        .filter(|d| d.code == "frame-not-selected")
        .map(|d| d.message.as_str())
        .collect();
    assert_eq!(messages.len(), 2);
    assert!(messages[0].contains("「主框」") && messages[1].contains("「概览"));
}

#[test]
fn single_frame_output_has_no_frame_diagnostics() {
    let model = Map {
        name: None,
        frames: vec![frame(
            "唯一",
            vec![layer("叶", true), group("组", true, vec![])],
            Some("EPSG:4326"),
        )],
        layout: None,
        unknown_fields: vec![],
    };
    let rendered = render(&model);
    assert!(
        !rendered
            .diagnostics
            .iter()
            .any(|d| d.code.starts_with("frame-")),
        "{:?}",
        rendered.diagnostics
    );
    let document = Document::parse(&rendered.xml).unwrap();
    let children = root_children(&document);
    let names = names(&children);
    assert_eq!(names, ["叶", "组"]);
    assert_eq!(children[0].attribute("id"), Some("mxd2qgz_frame_0_0"));
    assert!(
        children[0]
            .attribute("source")
            .unwrap()
            .ends_with("points.shp")
    );
}

/// 范围非法的图层：写出层先记 `missing-crs` 警告，再在写范围时失败。
fn broken_layer(name: &str) -> Layer {
    let mut layer = match self::layer(name, true) {
        LayerNode::Layer(layer) => layer,
        _ => unreachable!(),
    };
    layer.crs = None;
    layer.extent = Some(Extent {
        xmin: 10.,
        ymin: 0.,
        xmax: 10.,
        ymax: 10.,
    });
    layer
}

#[test]
fn basemap_child_write_failure_keeps_placeholder_and_other_layers() {
    let model = Map {
        name: None,
        frames: vec![frame(
            "主框",
            vec![
                LayerNode::Group(LayerGroup {
                    name: "Basemap".into(),
                    visible: true,
                    children: vec![
                        LayerNode::Layer(broken_layer("坏底图")),
                        layer("同组底图", true),
                    ],
                    degrade_unwritable_children: true,
                    unknown_fields: vec![],
                }),
                layer("同框普通图层", true),
            ],
            Some("EPSG:4326"),
        )],
        layout: None,
        unknown_fields: vec![],
    };
    let rendered = render(&model);
    let document = Document::parse(&rendered.xml).unwrap();

    assert_eq!(
        maplayer_ids(&document, "mxd2qgz_frame_0"),
        ["mxd2qgz_frame_0_0_1", "mxd2qgz_frame_0_1",]
    );
    let placeholder = document
        .descendants()
        .find(|node| {
            node.has_tag_name("layer-tree-layer")
                && node.attribute("id") == Some("mxd2qgz_frame_0_0_0")
        })
        .unwrap();
    assert_eq!(placeholder.attribute("source"), Some(""));
    let degraded: Vec<_> = rendered
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "frame-layer-degraded")
        .collect();
    assert_eq!(degraded.len(), 1, "{:?}", rendered.diagnostics);
    assert!(degraded[0].message.contains("范围必须有限"));
}

#[test]
fn unselected_frame_layer_without_source_is_kept_as_placeholder() {
    let mut model = map();
    model.frames[1]
        .children
        .insert(1, LayerNode::Layer(broken_layer("坏图层")));
    let rendered = render(&model);
    let document = Document::parse(&rendered.xml).unwrap();

    // 坏图层插在索引 1，原「地形组」顺延为索引 2。同一框内的其他图层仍是
    // 真实图层；坏图层只有占位条目，没有 maplayer。
    assert_eq!(
        maplayer_ids(&document, "mxd2qgz_frame_1"),
        ["mxd2qgz_frame_1_0", "mxd2qgz_frame_1_2_0"]
    );
    // 纯模型函数按规则列出全部叶图层，包含无法写出的那个。
    assert_eq!(
        qgis::frame_layer_ids(&model.frames[1], 1),
        [
            "mxd2qgz_frame_1_0",
            "mxd2qgz_frame_1_1",
            "mxd2qgz_frame_1_2_0"
        ]
    );
    let placeholder = document
        .descendants()
        .find(|n| {
            n.has_tag_name("layer-tree-layer") && n.attribute("id") == Some("mxd2qgz_frame_1_1")
        })
        .unwrap();
    assert_eq!(placeholder.attribute("name"), Some("坏图层"));
    assert_eq!(placeholder.attribute("checked"), Some("Qt::Checked"));
    assert_eq!(placeholder.attribute("source"), Some(""));
    assert_eq!(placeholder.attribute("providerKey"), Some("ogr"));
    let degraded: Vec<_> = rendered
        .diagnostics
        .iter()
        .filter(|d| d.code == "frame-layer-degraded")
        .collect();
    assert_eq!(degraded.len(), 1, "{:?}", rendered.diagnostics);
    assert!(degraded[0].message.contains("图层无法写出"));
    assert!(degraded[0].message.contains("范围必须有限"));
    // 失败前写入的 missing-crs 警告已回滚，不残留在诊断里。
    assert!(
        !rendered
            .diagnostics
            .iter()
            .any(|d| d.code == "missing-crs" && d.location == "mxd2qgz_frame_1_1")
    );
    let not_selected: Vec<_> = rendered
        .diagnostics
        .iter()
        .filter(|d| d.code == "frame-not-selected")
        .collect();
    assert_eq!(not_selected.len(), 2);
    assert!(
        not_selected[0]
            .message
            .contains("其中 1 个图层无法构造数据源，仅保留占位条目")
    );
    // 框级汇总排在该框图层诊断之前。
    let summary = rendered
        .diagnostics
        .iter()
        .position(|d| d.code == "frame-not-selected")
        .unwrap();
    let detail = rendered
        .diagnostics
        .iter()
        .position(|d| d.code == "frame-layer-degraded")
        .unwrap();
    assert!(summary < detail);

    // 同一个坏图层在选中框里仍按原规则使整个工程失败。
    let selected_bad = Map {
        name: None,
        frames: vec![frame(
            "主",
            vec![LayerNode::Layer(broken_layer("坏"))],
            None,
        )],
        layout: None,
        unknown_fields: vec![],
    };
    let error = qgis::to_qgs(&selected_bad, &options(), "/tmp/output").unwrap_err();
    assert!(error.to_string().contains("范围必须有限"), "{error}");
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

fn marker(r: u8, g: u8, b: u8) -> Drawing {
    Drawing {
        renderer: Renderer::SingleSymbol {
            symbol: Symbol {
                layers: vec![SymbolLayer::Marker(MarkerSymbol {
                    color: Color::Rgb {
                        r,
                        g,
                        b,
                        alpha: 255,
                    },
                    size: 8.0,
                    style: 0,
                    angle: 0.0,
                    x_offset: 0.0,
                    y_offset: 0.0,
                    outline_width: None,
                    outline_color: None,
                })],
            },
        },
        notes: vec![],
    }
}

fn map_item(frame_index: usize, x: f64) -> MapFrameItem {
    MapFrameItem {
        name: format!("地图框 {frame_index}"),
        map_frame_index: Some(frame_index),
        x,
        y: 2.0,
        width: 10.0,
        height: 7.5,
        extent: Some(extent()),
        crs: Some(crs()),
    }
}

/// QGIS API 实测：两个数据框的图层都作为真实图层读回；未选框位于未勾选组，
/// 主画布不显示，但绑定它的布局地图项以数据框自己的 CRS 和范围渲染图层。
/// 需要 `/usr/bin/python3`
/// 的 QGIS 4.x；运行
/// `cargo test --test output qgis_api_layout_item_renders_unselected_frame_layers -- --ignored --nocapture`。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API"]
fn qgis_api_layout_item_renders_unselected_frame_layers() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let mut model = map();
    model.frames[0].children = vec![layer("主图层", true)];
    model.frames[1].children = vec![layer("概览图层", true)];
    for (index, color) in [(255, 0, 0), (0, 0, 255)].into_iter().enumerate() {
        if let LayerNode::Layer(layer) = &mut model.frames[index].children[0] {
            layer.drawing = Some(marker(color.0, color.1, color.2));
        }
    }
    // ArcMap 的 ESRI WKT1，未附 EPSG 编号。图层仍使用 Shapefile 的度制 CRS。
    let overview_crs = CoordinateSystem {
        definition: r#"PROJCS["WGS_1984_Web_Mercator_Auxiliary_Sphere",GEOGCS["GCS_WGS_1984",DATUM["D_WGS_1984",SPHEROID["WGS_1984",6378137.0,298.257223563]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Mercator_Auxiliary_Sphere"],PARAMETER["False_Easting",0.0],PARAMETER["False_Northing",0.0],PARAMETER["Central_Meridian",0.0],PARAMETER["Standard_Parallel_1",0.0],PARAMETER["Auxiliary_Sphere_Type",0.0],UNIT["Meter",1.0]]"#.into(),
        projected: None,
        unknown_fields: vec![],
    };
    let overview_extent = Extent {
        xmin: 100_000.0,
        ymin: 200_000.0,
        xmax: 500_000.0,
        ymax: 500_000.0,
    };
    model.frames[1].crs = Some(overview_crs.clone());
    model.frames[1].extent = Some(overview_extent);
    let mut overview_item = map_item(1, 16.0);
    overview_item.crs = Some(overview_crs);
    overview_item.extent = Some(overview_extent);
    model.layout = Some(Layout {
        name: Some("双框布局".into()),
        page: Some(PageSize {
            width: 29.7,
            height: 21.0,
            unit: PageUnit::Centimeters,
        }),
        items: vec![
            LayoutItem::MapFrame(map_item(0, 2.0)),
            LayoutItem::MapFrame(overview_item),
        ],
    });
    let temp = tempfile::tempdir().unwrap();
    qgis::write_project(&model, &temp.path().join("frames.qgs"), &options()).unwrap();

    let script = temp.path().join("check.py");
    std::fs::write(
        &script,
        r#"import math, os, sys
from qgis.core import QgsApplication, QgsLayoutExporter, QgsLayoutItemMap, QgsProject

app = QgsApplication([], False)
app.initQgis()
project = QgsProject()
assert project.read(sys.argv[1]), project.error()
layers = {layer.id(): layer for layer in project.mapLayers().values()}
assert sorted(layers) == ["mxd2qgz_frame_0_0", "mxd2qgz_frame_1_0"], sorted(layers)
assert all(layer.isValid() for layer in layers.values())
root = project.layerTreeRoot()
assert root.findLayer("mxd2qgz_frame_0_0").isVisible()
overview = root.findGroup("概览 <&> \"'\t\n")
assert overview is not None and not overview.itemVisibilityChecked()
hidden = root.findLayer("mxd2qgz_frame_1_0")
assert hidden is not None and not hidden.isVisible()

layout = project.layoutManager().layouts()[0]
items = sorted(
    (item for item in layout.items() if isinstance(item, QgsLayoutItemMap)),
    key=lambda item: item.positionWithUnits().x(),
)
assert len(items) == 2
main, bound = items
assert not main.keepLayerSet()
assert bound.keepLayerSet()
assert [layer.id() for layer in bound.layers()] == ["mxd2qgz_frame_1_0"], bound.layers()
assert project.crs().authid() == main.crs().authid() == "EPSG:4326"
assert not main.presetCrs().isValid()
assert bound.crs().authid() == bound.presetCrs().authid() == "EPSG:3857"
assert bound.layers()[0].crs().authid() == "EPSG:4326"
extent = bound.extent()
assert (extent.xMinimum(), extent.yMinimum(), extent.xMaximum(), extent.yMaximum()) == (
    100000.0, 200000.0, 500000.0, 500000.0,
), extent.toString()

exporter = QgsLayoutExporter(layout)
image = exporter.renderPageToImage(0)
assert not image.isNull()
dpi_scale = 300 / 25.4

def count(item):
    red = blue = 0
    left = math.floor(item.positionWithUnits().x() * dpi_scale) + 6
    top = math.floor(item.positionWithUnits().y() * dpi_scale) + 6
    width = math.floor(item.sizeWithUnits().width() * dpi_scale) - 12
    height = math.floor(item.sizeWithUnits().height() * dpi_scale) - 12
    for y in range(top, top + height, 2):
        for x in range(left, left + width, 2):
            color = image.pixelColor(x, y)
            if color.red() > 200 and color.blue() < 80:
                red += 1
            elif color.blue() > 200 and color.red() < 80:
                blue += 1
    return red, blue

main_red, main_blue = count(main)
bound_red, bound_blue = count(bound)
assert main_red > 20 and main_blue == 0, (main_red, main_blue)
assert bound_blue > 20 and bound_red == 0, (bound_red, bound_blue)
print("ok", main_red, bound_blue)
del image, exporter
sys.stdout.flush()
app.exitQgis()
os._exit(0)
"#,
    )
    .unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(temp.path().join("frames.qgs"))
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
