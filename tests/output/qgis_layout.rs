//! 布局投影、写出与 QGIS API 读回测试。

use mxd2qgz::model::*;
use mxd2qgz::output::qgis::to_qgs;
use roxmltree::Document;
use std::io::Read;
use std::path::Path;

/// 本文件不含图片项；用空登记表调用四参数入口。
fn layout_xml_with_diagnostics(
    layout: Option<&Layout>,
    selected_frame: Option<usize>,
    frame_layers: &[Vec<mxd2qgz::output::qgis_frames::FrameLayerRef>],
) -> Result<mxd2qgz::output::qgis_layout::LayoutXml, String> {
    mxd2qgz::output::qgis_layout::layout_xml_with_diagnostics(
        layout,
        selected_frame,
        frame_layers,
        &mut mxd2qgz::output::qgis_symbols::ImageRegistry::default(),
    )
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
        xmax: 20.,
        // 与 20 × 15 cm 的地图框同纵横比；ArcMap 的地图框范围与框同比例，
        // QGIS 读回时也按范围保持该项纵横比。
        ymax: 15.,
    }
}

fn page() -> Option<PageSize> {
    Some(PageSize {
        width: 29.7,
        height: 21.0,
        unit: PageUnit::Centimeters,
    })
}

fn map_frame(index: Option<usize>, extent: Option<Extent>) -> MapFrameItem {
    MapFrameItem {
        name: "主图 <&>".into(),
        map_frame_index: index,
        x: 2.0,
        y: 2.0,
        width: 20.0,
        height: 15.0,
        extent,
        crs: Some(crs()),
    }
}

fn text(name: &str, text: &str) -> TextItem {
    TextItem {
        name: name.into(),
        text: text.into(),
        x: 22.0,
        y: 18.0,
        width: 0.0,
        height: 0.0,
        font: Some(LabelFont {
            name: Some("SimSun".into()),
            charset: 0,
            weight: 700,
            size_pt: 12.0,
            style_bits: 0b001,
        }),
        color: Some(Color::Rgb {
            r: 255,
            g: 43,
            b: 6,
            alpha: 255,
        }),
        dynamic_scale: None,
    }
}

/// 以真实 Shapefile 为数据源的点图层。
fn points_layer(name: &str) -> LayerNode {
    LayerNode::Layer(Layer {
        name: name.into(),
        source_offset: None,
        visible: true,
        kind: LayerKind::Vector,
        source: Some(DataSource {
            provider: Some("Shapefile".into()),
            path: Some("data/points.shp".into()),
            connection: None,
            workspace_factory: None,
            unknown_fields: vec![],
        }),
        raster_band_sources: vec![],
        drawing: None,
        raster_drawing: None,
        labeling: None,
        crs: Some(crs()),
        extent: Some(extent()),
        unknown_fields: vec![],
    })
}

fn layout(items: Vec<LayoutItem>) -> Layout {
    Layout {
        name: Some("布局 <一>".into()),
        page: page(),
        items,
    }
}

fn map_with_layout(layout: Option<Layout>) -> Map {
    Map {
        name: Some("布局测试".into()),
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: vec![],
            crs: Some(crs()),
            extent: Some(extent()),
            unknown_fields: vec![],
        }],
        layout,
        unknown_fields: vec![],
    }
}

fn code_of(diagnostic: &str) -> &str {
    diagnostic
        .split_once(": ")
        .map_or(diagnostic, |(code, _)| code)
}

fn diagnostics<'a>(output: &'a mxd2qgz::output::qgis::QgsOutput) -> Vec<&'a str> {
    output
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect()
}

#[test]
fn without_layout_no_layouts_element() {
    let rendered = to_qgs(
        &map_with_layout(None),
        &mxd2qgz::output::qgis::WriteOptions::new("/tmp/source"),
        "/tmp/output",
    )
    .unwrap();
    assert!(!rendered.xml.contains("<Layouts>"));
    assert!(
        !rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("layout-"))
    );
}

#[test]
fn map_frame_and_text_write_positions_units_and_extent() {
    let rendered = to_qgs(
        &map_with_layout(Some(layout(vec![
            LayoutItem::MapFrame(map_frame(Some(0), Some(extent()))),
            LayoutItem::Text(text("标题", "测试 <文本> & \"引号\"")),
        ]))),
        &mxd2qgz::output::qgis::WriteOptions::new("/tmp/source"),
        "/tmp/output",
    )
    .unwrap();
    let document = Document::parse(&rendered.xml).unwrap();
    let layouts: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("Layouts"))
        .collect();
    assert_eq!(layouts.len(), 1);
    // <Layouts> 是 <qgis> 的直接子元素，位于 <properties> 段之后、</qgis> 之前。
    let layouts_start = rendered.xml.find("<Layouts>").unwrap();
    assert!(rendered.xml[..layouts_start].contains("<properties name=\"properties\">"));
    assert!(rendered.xml[..layouts_start].ends_with("</properties>"));
    assert!(rendered.xml[layouts_start..].ends_with("</Layouts></qgis>\n"));
    let layout = document
        .descendants()
        .find(|n| n.has_tag_name("Layout"))
        .unwrap();
    assert_eq!(layout.attribute("name"), Some("布局 <一>"));
    assert_eq!(layout.attribute("units"), Some("mm"));
    let page_item = document
        .descendants()
        .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65638"))
        .unwrap();
    assert_eq!(page_item.attribute("size"), Some("297,210,mm"));
    let map_item = document
        .descendants()
        .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65639"))
        .unwrap();
    // 厘米 → 毫米；Y 从页底换算到页顶：21 − (2 + 15) = 4 cm → 40 mm。
    assert_eq!(map_item.attribute("position"), Some("20,40,mm"));
    assert_eq!(map_item.attribute("size"), Some("200,150,mm"));
    assert_eq!(map_item.attribute("keepLayerSet"), Some("false"));
    let extent = map_item
        .descendants()
        .find(|n| n.has_tag_name("Extent"))
        .unwrap();
    assert_eq!(extent.attribute("xmin"), Some("0"));
    assert_eq!(extent.attribute("ymin"), Some("0"));
    assert_eq!(extent.attribute("xmax"), Some("20"));
    assert_eq!(extent.attribute("ymax"), Some("15"));
    let label = document
        .descendants()
        .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65641"))
        .unwrap();
    assert_eq!(label.attribute("labelText"), Some("测试 <文本> & \"引号\""));
    // 点锚点文本：宽高 0，顶边 = 21 − 18 = 3 cm → 30 mm。
    assert_eq!(label.attribute("position"), Some("220,30,mm"));
    assert_eq!(label.attribute("size"), Some("0,0,mm"));
    let style = label
        .descendants()
        .find(|n| n.has_tag_name("text-style"))
        .unwrap();
    assert_eq!(style.attribute("fontFamily"), Some("SimSun"));
    assert_eq!(style.attribute("fontSize"), Some("12"));
    assert_eq!(style.attribute("fontSizeUnit"), Some("Point"));
    assert_eq!(style.attribute("fontWeight"), Some("700"));
    assert_eq!(style.attribute("fontItalic"), Some("1"));
    assert_eq!(style.attribute("fontUnderline"), Some("0"));
    assert_eq!(style.attribute("fontStrikeout"), Some("0"));
    assert_eq!(style.attribute("textColor"), Some("255,43,6,255"));
    let codes = diagnostics(&rendered);
    assert!(codes.contains(&"layout-page-origin-assumed"));
    assert!(
        !codes
            .iter()
            .any(|code| code.starts_with("layout-map-frame") || *code == "layout-item-skipped")
    );
}

#[test]
fn frame_reference_diagnostics_cover_missing_index_extent_and_selection() {
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![
            LayoutItem::MapFrame(map_frame(None, Some(extent()))),
            LayoutItem::MapFrame(map_frame(Some(3), None)),
        ])),
        Some(0),
        &[],
    )
    .unwrap();
    assert_eq!(
        rendered
            .diagnostics
            .iter()
            .map(|diagnostic| code_of(diagnostic))
            .collect::<Vec<_>>(),
        vec![
            "layout-map-frame-index-unavailable",
            "layout-map-frame-extent-unavailable",
            "layout-map-frame-not-selected",
            "layout-page-origin-assumed",
        ]
    );
    let wrapped = format!("<root>{}</root>", rendered.xml.unwrap());
    let document = Document::parse(&wrapped).unwrap();
    let frames: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65639"))
        .collect();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].attribute("keepLayerSet"), Some("true"));
    assert!(frames[0].descendants().any(|n| n.has_tag_name("Extent")));
    assert!(!frames[1].descendants().any(|n| n.has_tag_name("Extent")));
    // 两个地图项都没有可跟随的图层树，各自写空图层集。
    for frame in frames {
        assert!(frame.descendants().any(|n| n.has_tag_name("LayerSet")));
    }
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains(
                "layout-map-frame-not-selected: 地图框 1 指向的数据框不是主画布，\
                 该框没有可写出图层的工程图层，地图项按空图层集写出"
            )),
        "{:?}",
        rendered.diagnostics
    );
}

#[test]
fn unselected_map_reports_unsupported_crs_and_skips_degenerate_extent() {
    let mut unsupported = map_frame(Some(1), Some(extent()));
    unsupported.crs.as_mut().unwrap().definition = "not a CRS".into();
    let invalid_extent = map_frame(
        Some(2),
        Some(Extent {
            xmax: 0.0,
            ..extent()
        }),
    );
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![
            LayoutItem::MapFrame(unsupported),
            LayoutItem::MapFrame(invalid_extent),
        ])),
        Some(0),
        &[],
    )
    .unwrap();
    let xml = rendered.xml.unwrap();
    let document = Document::parse(&xml).unwrap();
    let map = |id| {
        document
            .descendants()
            .find(|n| n.attribute("id") == Some(id))
            .unwrap()
    };
    assert!(!map("map-1").children().any(|n| n.has_tag_name("crs")));
    assert!(map("map-1").children().any(|n| n.has_tag_name("Extent")));
    assert!(map("map-2").children().any(|n| n.has_tag_name("crs")));
    assert!(!map("map-2").children().any(|n| n.has_tag_name("Extent")));
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|d| { d.starts_with("layout-map-frame-crs-unavailable: 地图框 0") })
    );
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|d| { d.starts_with("layout-map-frame-extent-unavailable: 地图框 1") })
    );
}

#[test]
fn unselected_frame_map_item_binds_frame_layers_by_id_provider_and_source() {
    let mut overview = map_frame(
        Some(1),
        Some(Extent {
            xmin: 100_000.000_000_1,
            ymin: 200_000.0,
            xmax: 500_000.0,
            ymax: 500_000.0,
        }),
    );
    overview.x = 16.0;
    overview.crs.as_mut().unwrap().definition = " epsg:3857 ".into();
    let mut map = map_with_layout(Some(layout(vec![
        LayoutItem::MapFrame(map_frame(Some(0), Some(extent()))),
        LayoutItem::MapFrame(overview.clone()),
    ])));
    map.frames[0].children = vec![points_layer("主点")];
    map.frames.push(DataFrame {
        name: "概览".into(),
        secondary_name: None,
        children: vec![
            points_layer("概览点"),
            LayerNode::Group(LayerGroup {
                name: "组".into(),
                visible: true,
                children: vec![points_layer("组内点")],
                degrade_unwritable_children: false,
                unknown_fields: vec![],
            }),
        ],
        crs: overview.crs,
        extent: overview.extent,
        unknown_fields: vec![],
    });
    let rendered = to_qgs(
        &map,
        &mxd2qgz::output::qgis::WriteOptions::new(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/qgis")
                .to_str()
                .unwrap(),
        ),
        "/tmp/output",
    )
    .unwrap();
    let document = Document::parse(&rendered.xml).unwrap();
    let map_items: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65639"))
        .collect();
    assert_eq!(map_items.len(), 2);
    // 选中框跟随工程图层树，不写图层集。
    assert_eq!(map_items[0].attribute("keepLayerSet"), Some("false"));
    assert!(!map_items[0].descendants().any(|n| n.has_tag_name("Layer")));
    assert!(!map_items[0].children().any(|n| n.has_tag_name("crs")));

    // 未选框按「图层 id + provider + source」绑定该框全部真实图层。
    assert_eq!(map_items[1].attribute("keepLayerSet"), Some("true"));
    let preset = map_items[1]
        .children()
        .find(|n| n.has_tag_name("crs"))
        .unwrap();
    let srs = preset
        .children()
        .find(|n| n.has_tag_name("spatialrefsys"))
        .unwrap();
    let authid = srs.children().find(|n| n.has_tag_name("authid")).unwrap();
    assert_eq!(authid.text(), Some("EPSG:3857"));
    let bounds = map_items[1]
        .children()
        .find(|n| n.has_tag_name("Extent"))
        .unwrap();
    assert_eq!(bounds.attribute("xmin"), Some("100000"));
    assert_eq!(bounds.attribute("ymin"), Some("200000"));
    assert_eq!(bounds.attribute("xmax"), Some("500000"));
    assert_eq!(bounds.attribute("ymax"), Some("500000"));
    assert!(bounds.range().start < preset.range().start);
    let bound: Vec<_> = map_items[1]
        .descendants()
        .filter(|n| n.has_tag_name("Layer"))
        .collect();
    let ids = mxd2qgz::output::qgis::frame_layer_ids(&map.frames[1], 1);
    assert_eq!(
        bound.iter().map(|n| n.text().unwrap()).collect::<Vec<_>>(),
        ids
    );
    assert_eq!(ids, ["mxd2qgz_frame_1_0", "mxd2qgz_frame_1_1_0"]);
    assert_eq!(bound[0].attribute("name"), Some("概览点"));
    assert_eq!(bound[0].attribute("provider"), Some("ogr"));
    assert_eq!(bound[1].attribute("name"), Some("组内点"));
    for entry in &bound {
        let source = entry.attribute("source").unwrap();
        assert!(source.ends_with("points.shp"), "{source}");
        let datasource = document
            .descendants()
            .find(|n| {
                n.has_tag_name("maplayer")
                    && n.children()
                        .any(|child| child.has_tag_name("id") && child.text() == entry.text())
            })
            .and_then(|n| n.children().find(|child| child.has_tag_name("datasource")))
            .unwrap()
            .text()
            .unwrap();
        assert_eq!(source, datasource);
    }
    let diagnostic = rendered
        .diagnostics
        .iter()
        .find(|d| d.code == "layout-map-frame-not-selected")
        .unwrap();
    assert!(
        diagnostic
            .message
            .contains("地图项绑定该框的 2 个图层（工程中位于未勾选组）"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn missing_page_keeps_source_y_without_conversion() {
    let rendered = layout_xml_with_diagnostics(
        Some(&Layout {
            name: None,
            page: None,
            items: vec![LayoutItem::Text(text("备注", "无页面"))],
        }),
        Some(0),
        &[],
    )
    .unwrap();
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.starts_with("layout-page-unavailable"))
    );
    let xml = rendered.xml.unwrap();
    assert!(!xml.contains("PageCollection"));
    assert!(xml.contains("position=\"220,180,mm\""));
    assert!(xml.contains("labelText=\"无页面\""));
}

#[test]
fn invalid_items_are_skipped_with_diagnostics() {
    let mut nan = text("坏", "x");
    nan.x = f64::NAN;
    let mut empty = text("空", "");
    empty.text = String::new();
    let mut zero = map_frame(Some(0), Some(extent()));
    zero.width = 0.0;
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![
            LayoutItem::Text(nan),
            LayoutItem::Text(empty),
            LayoutItem::MapFrame(zero),
        ])),
        Some(0),
        &[],
    )
    .unwrap();
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|diagnostic| code_of(diagnostic))
        .collect();
    assert_eq!(
        codes,
        vec![
            "layout-item-skipped",
            "layout-item-skipped",
            "layout-item-skipped",
            "layout-page-origin-assumed",
            "layout-item-skipped",
        ]
    );
    assert!(!rendered.xml.as_ref().unwrap().contains("type=\"6564"));
}

#[test]
fn unavailable_font_and_color_are_reported() {
    let mut item = text("标题", "文字");
    item.font = None;
    item.color = Some(Color::Unsupported {
        description: "CmykColor",
    });
    let rendered =
        layout_xml_with_diagnostics(Some(&layout(vec![LayoutItem::Text(item)])), Some(0), &[])
            .unwrap();
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|diagnostic| code_of(diagnostic))
        .collect();
    assert!(codes.contains(&"layout-text-font-unavailable"));
    assert!(codes.contains(&"layout-text-color-unavailable"));
    let xml = rendered.xml.unwrap();
    assert!(!xml.contains("fontFamily"));
    assert!(!xml.contains("textColor"));
}

#[test]
fn xml_invalid_character_is_rejected() {
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![LayoutItem::Text(text("坏", "\u{1}"))])),
        Some(0),
        &[],
    );
    assert!(rendered.unwrap_err().starts_with("layout-xml-invalid-char"));
}

/// 参考样本冒烟：布局含 1 个地图框（回引根 Map 键 29 → 数据框 0）与 5 个
/// 点锚点文本元素；页面扩展为 A4 横向 29.7 × 21.0。断言不硬编码文本内容，
/// 只检查结构、回引序号、页面尺寸与每项的有限坐标。
#[test]
fn sample_layout_projection_smoke() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(&path).expect("打开 OLE 复合文档");
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    let mut page = Vec::new();
    document
        .open_stream("/PageLayout")
        .unwrap()
        .read_to_end(&mut page)
        .unwrap();
    let report = mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&maps, Some(&page))
        .expect("解析 /Maps 与 /PageLayout");
    let layout = report.map.layout.expect("布局应投影");
    let page = layout.page.expect("页面扩展应投影");
    assert_eq!(page.unit, PageUnit::Centimeters);
    assert!((page.width - 29.7).abs() < 1e-9);
    assert!((page.height - 21.0).abs() < 1e-9);
    let map_frames: Vec<_> = layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::MapFrame(frame) => Some(frame),
            _ => None,
        })
        .collect();
    let texts: Vec<_> = layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::Text(text) => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(
        map_frames.len(),
        1,
        "样本 /PageLayout 有 1 个 MapFrame 元素"
    );
    assert!(texts.len() >= 1, "样本根元素中 5 个为 TextElement");
    let frame = map_frames[0];
    // 样本唯一的 MapFrame（键 2227）回引 /Maps 根 Map 键 29，即数据框 0。
    assert_eq!(frame.map_frame_index, Some(0));
    assert_eq!(frame.extent, report.map.frames[0].extent);
    assert_eq!(
        frame.crs.as_ref().map(|crs| &crs.definition),
        report.map.frames[0].crs.as_ref().map(|crs| &crs.definition)
    );
    for value in [frame.x, frame.y, frame.width, frame.height] {
        assert!(value.is_finite());
    }
    assert!(frame.width > 0.0 && frame.height > 0.0);
    for text in texts {
        assert!(text.x.is_finite() && text.y.is_finite());
        // 样本文本元素全部为点锚定几何，包围盒宽高为 0。
        assert_eq!((text.width, text.height), (0.0, 0.0));
        assert!(!text.text.is_empty());
    }
}

/// QGIS API 实测：写出的布局能被 `QgsProject.read()` 读回，页面尺寸、地图项
/// 的范围与图层、文本内容与字体均与模型一致。需要 `/usr/bin/python3` 的
/// QGIS 4.x；运行 `cargo test --test output qgis_api -- --ignored --nocapture`。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_layout_items() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis");
    let mut map = map_with_layout(Some(layout(vec![
        LayoutItem::MapFrame(map_frame(Some(0), Some(extent()))),
        LayoutItem::Text(text("标题", "布局标题 <&>")),
    ])));
    // 主画布挂一个真实图层，核对地图项跟随工程图层树。
    map.frames[0].children.push(LayerNode::Layer(Layer {
        name: "points".into(),
        source_offset: None,
        visible: true,
        kind: LayerKind::Vector,
        source: Some(DataSource {
            provider: Some("Shapefile".into()),
            path: Some("data/points.shp".into()),
            connection: None,
            workspace_factory: None,
            unknown_fields: vec![],
        }),
        raster_band_sources: vec![],
        drawing: None,
        raster_drawing: None,
        labeling: None,
        crs: Some(crs()),
        extent: Some(Extent {
            xmin: 0.,
            ymin: 0.,
            xmax: 10.,
            ymax: 10.,
        }),
        unknown_fields: vec![],
    }));
    mxd2qgz::output::qgis::write_project(
        &map,
        &temp.path().join("layout.qgs"),
        &mxd2qgz::output::qgis::WriteOptions::new(fixtures.to_str().unwrap()),
    )
    .unwrap();
    let script = temp.path().join("verify_layout.py");
    std::fs::write(&script, include_str!("../fixtures/qgis/verify_layout.py")).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(temp.path().join("layout.qgs"))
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

#[test]
fn inch_page_scales_page_and_element_geometry_to_millimetres() {
    // 10.1 介质模板 Africa.mxd 的页面：IPage::Units = esriInches，8.5 × 11。
    let mut layout = layout(vec![
        LayoutItem::MapFrame(map_frame(Some(0), Some(extent()))),
        LayoutItem::Text(text("标题", "坐标说明")),
    ]);
    layout.page = Some(PageSize {
        width: 8.5,
        height: 11.0,
        unit: PageUnit::Inches,
    });
    let [LayoutItem::MapFrame(frame), LayoutItem::Text(label)] = layout.items.as_mut_slice() else {
        panic!("测试构造两个布局项");
    };
    // 地图框距页面左下各 0.5 英寸；1 英寸 = 25.4 毫米。
    frame.x = 0.5;
    frame.y = 0.5;
    frame.width = 7.5;
    frame.height = 10.0;
    // 文本锚点距页面顶部 0.5 英寸。
    label.x = 0.5;
    label.y = 10.5;

    let rendered = layout_xml_with_diagnostics(Some(&layout), Some(0), &[vec![]]).unwrap();
    let wrapped = format!("<root>{}</root>", rendered.xml.unwrap());
    let document = Document::parse(&wrapped).unwrap();
    let item = |kind: &str| {
        document
            .descendants()
            .find(|node| node.attribute("type") == Some(kind))
            .unwrap_or_else(|| panic!("缺少布局项 {kind}"))
    };
    assert_eq!(item("65638").attribute("size"), Some("215.9,279.4,mm"));
    let map_item = item("65639");
    assert_eq!(map_item.attribute("position"), Some("12.7,12.7,mm"));
    assert_eq!(map_item.attribute("size"), Some("190.5,254,mm"));
    // y_qgis = 11 − 10.5 − 0 = 0.5 英寸。
    assert_eq!(item("65641").attribute("position"), Some("12.7,12.7,mm"));
    // 地图范围是地图单位坐标，不随页面单位缩放。
    let extent = map_item
        .descendants()
        .find(|node| node.has_tag_name("Extent"))
        .unwrap();
    assert_eq!(extent.attribute("ymax"), Some("15"));
    let codes: Vec<_> = rendered.diagnostics.iter().map(|d| code_of(d)).collect();
    assert!(codes.contains(&"layout-page-origin-assumed"), "{codes:?}");
    assert!(
        !codes.iter().any(|code| code.contains("page-unit")),
        "{codes:?}"
    );
}
