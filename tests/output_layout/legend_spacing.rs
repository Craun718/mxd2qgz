//! 布局图例间距（`ILegendFormat`）与 `ShowTitle` 的写出和 QGIS 4.4.1 读回测试。

use crate::qgis_layout_surrounds::layout_xml_with_diagnostics;
use mxd2qgz::model::{
    Extent, Layout, LayoutItem, LegendItem, LegendSpacing, MapFrameItem, PageSize, PageUnit,
};
use roxmltree::Document;

fn layout_with_legend(legend: LegendItem) -> Layout {
    Layout {
        name: Some("布局".into()),
        page: Some(PageSize {
            width: 29.7,
            height: 21.0,
            unit: PageUnit::Centimeters,
        }),
        items: vec![
            LayoutItem::MapFrame(MapFrameItem {
                name: "主框".into(),
                x: 1.0,
                y: 1.0,
                width: 20.0,
                height: 18.0,
                map_frame_index: Some(0),
                extent: Some(Extent {
                    xmin: 0.0,
                    ymin: 0.0,
                    xmax: 10.0,
                    ymax: 10.0,
                }),
                crs: None,
            }),
            LayoutItem::Legend(legend),
        ],
    }
}

fn full_spacing() -> LegendSpacing {
    LegendSpacing {
        title_gap_pt: Some(8.0),
        vertical_item_gap_pt: Some(5.0),
        horizontal_item_gap_pt: Some(6.0),
        layer_name_gap_pt: Some(4.0),
        group_gap_pt: Some(7.0),
        horizontal_patch_gap_pt: Some(3.0),
        default_patch_width_pt: Some(24.0),
        default_patch_height_pt: Some(12.0),
    }
}

fn assert_near(actual: Option<&str>, expected: f64) {
    let val: f64 = actual.expect("缺少属性").parse().expect("浮点解析失败");
    assert!(
        (val - expected).abs() < 1e-6,
        "actual={val}, expected={expected}"
    );
}

#[test]
fn legend_spacing_xml_emits_attributes_and_style_margins() {
    let layout = layout_with_legend(LegendItem {
        name: "图例".into(),
        x: 22.0,
        y: 2.0,
        width: 6.0,
        height: 10.0,
        map_frame_index: Some(0),
        title: Some("图例标题".into()),
        show_title: Some(true),
        spacing: Some(full_spacing()),
    });
    let xml = layout_xml_with_diagnostics(Some(&layout), Some(0), &[vec![]])
        .expect("生成布局 XML")
        .xml
        .expect("应产出布局 XML");
    let doc = Document::parse(&xml).expect("XML 解析失败");
    let legend = doc
        .descendants()
        .find(|n| n.has_tag_name("LayoutItem") && n.attribute("type") == Some("65642"))
        .expect("未找到图例项");
    let pt = 25.4 / 72.0;
    assert_eq!(legend.attribute("title"), Some("图例标题"));
    assert_near(legend.attribute("symbolWidth"), 24.0 * pt);
    assert_near(legend.attribute("symbolHeight"), 12.0 * pt);
    assert_near(legend.attribute("columnSpace"), 6.0 * pt);

    let style_attr = |name: &str, attr: &str| {
        legend
            .descendants()
            .find(|n| n.has_tag_name("style") && n.attribute("name") == Some(name))
            .and_then(|n| n.attribute(attr))
    };
    assert_near(style_attr("title", "marginBottom"), 8.0 * pt);
    assert_near(style_attr("group", "marginTop"), 7.0 * pt);
    assert_near(style_attr("subgroup", "marginTop"), 4.0 * pt);
    assert_near(style_attr("symbol", "marginTop"), 5.0 * pt);
    assert_near(style_attr("symbolLabel", "marginLeft"), 3.0 * pt);
}

#[test]
fn legend_show_title_false_omits_title_attribute() {
    let layout = layout_with_legend(LegendItem {
        name: "图例".into(),
        x: 22.0,
        y: 2.0,
        width: 6.0,
        height: 10.0,
        map_frame_index: Some(0),
        title: Some("隐藏标题".into()),
        show_title: Some(false),
        spacing: Some(LegendSpacing::default()),
    });
    let xml = layout_xml_with_diagnostics(Some(&layout), Some(0), &[vec![]])
        .expect("生成布局 XML")
        .xml
        .expect("应产出布局 XML");
    assert!(!xml.contains("title=\"隐藏标题\""));
    assert!(!xml.contains("<styles>"));
}

#[test]
fn legend_without_spacing_emits_self_closing_item() {
    let layout = layout_with_legend(LegendItem {
        name: "图例".into(),
        x: 22.0,
        y: 2.0,
        width: 6.0,
        height: 10.0,
        map_frame_index: Some(0),
        title: Some("默认图例".into()),
        show_title: None,
        spacing: None,
    });
    let xml = layout_xml_with_diagnostics(Some(&layout), Some(0), &[vec![]])
        .expect("生成布局 XML")
        .xml
        .expect("应产出布局 XML");
    assert!(xml.contains("title=\"默认图例\"/>"));
}

#[test]
#[ignore = "需要本机 PyQGIS 4.4 环境"]
fn legend_spacing_roundtrips_through_qgis_api() {
    let layout = layout_with_legend(LegendItem {
        name: "图例".into(),
        x: 22.0,
        y: 2.0,
        width: 6.0,
        height: 10.0,
        map_frame_index: Some(0),
        title: Some("读回图例".into()),
        show_title: Some(true),
        spacing: Some(full_spacing()),
    });
    let layout_xml = layout_xml_with_diagnostics(Some(&layout), Some(0), &[vec![]])
        .expect("生成布局 XML")
        .xml
        .expect("应产出布局 XML");
    let qgs = format!(
        "<!DOCTYPE qgis PUBLIC 'http://mrcc.com/qgis.dtd' 'SYSTEM'>\n\
         <qgis version=\"4.4.1-Auckland\"><projectlayers/>{layout_xml}</qgis>"
    );
    let path =
        std::env::temp_dir().join(format!("mxd2qgz_legend_spacing_{}.qgs", std::process::id()));
    std::fs::write(&path, &qgs).expect("写入临时 QGS");
    let script = r#"
import sys
from qgis.core import QgsApplication, QgsProject, QgsLayoutItemLegend, QgsLegendStyle
app = QgsApplication([], False)
app.initQgis()
proj = QgsProject.instance()
assert proj.read(sys.argv[1])
layout = proj.layoutManager().layouts()[0]
legends = [item for item in layout.items() if isinstance(item, QgsLayoutItemLegend)]
assert len(legends) == 1
leg = legends[0]
assert leg.title() == "读回图例", repr(leg.title())
def near(a, b): assert abs(a - b) < 1e-4, f"{a} != {b}"
pt = 25.4 / 72.0
near(leg.symbolWidth(), 24.0 * pt)
near(leg.symbolHeight(), 12.0 * pt)
near(leg.columnSpace(), 6.0 * pt)
near(leg.style(QgsLegendStyle.Title).margin(QgsLegendStyle.Bottom), 8.0 * pt)
near(leg.style(QgsLegendStyle.Group).margin(QgsLegendStyle.Top), 7.0 * pt)
near(leg.style(QgsLegendStyle.Subgroup).margin(QgsLegendStyle.Top), 4.0 * pt)
near(leg.style(QgsLegendStyle.Symbol).margin(QgsLegendStyle.Top), 5.0 * pt)
near(leg.style(QgsLegendStyle.SymbolLabel).margin(QgsLegendStyle.Left), 3.0 * pt)
print("OK")
app.exitQgis()
"#;
    let status = std::process::Command::new("python3")
        .env("QT_QPA_PLATFORM", "offscreen")
        .arg("-c")
        .arg(script)
        .arg(&path)
        .output()
        .expect("执行 python3");
    let _ = std::fs::remove_file(&path);
    assert!(
        status.status.success(),
        "stdout: {}\nstderr: {}",
        String::from_utf8_lossy(&status.stdout),
        String::from_utf8_lossy(&status.stderr)
    );
}
