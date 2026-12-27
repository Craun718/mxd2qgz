//! `DynamicText.dll` 10.1.0.3035 `<dyn .../>` 与 `<BOL>` 标记转换测试。

use mxd2qgz::maps::mxd_maps::{MapsParseReport10_1, parse_mxd_streams_10_1};
use mxd2qgz::model::LayoutItem;
use std::io::Read;
use std::path::Path;

fn parse_template(name: &str) -> MapsParseReport10_1 {
    let path = Path::new("temp/arcmap101-media-mxd").join(name);
    let mut doc =
        cfb::open(&path).unwrap_or_else(|error| panic!("打开 {}：{error}", path.display()));
    let mut maps = Vec::new();
    doc.open_stream("/Maps")
        .expect("open /Maps")
        .read_to_end(&mut maps)
        .expect("read /Maps");
    let mut page_layout = Vec::new();
    doc.open_stream("/PageLayout")
        .expect("open /PageLayout")
        .read_to_end(&mut page_layout)
        .expect("read /PageLayout");
    parse_mxd_streams_10_1(&maps, Some(&page_layout)).expect("解析模板对象流")
}

fn layout_texts(parsed: &MapsParseReport10_1) -> impl Iterator<Item = &str> {
    parsed
        .map
        .layout
        .as_ref()
        .expect("模板布局")
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::Text(text) => Some(text.text.as_str()),
            _ => None,
        })
}

#[test]
#[ignore = "需要本地 10.1 安装介质 Africa.mxd"]
fn dynamic_text_module_converts_africa_template() {
    let parsed = parse_template("Africa.mxd");
    let texts: Vec<&str> = layout_texts(&parsed).collect();
    assert!(
        texts.contains(&"Africa & Madagascar"),
        "应将标题 <dyn property=\"name\"/> 替换为数据框名，实际：{texts:?}"
    );
    assert!(
        texts.iter().any(|t| {
            t.contains("Coordinate System: World_Robinson")
                && t.contains("Central Meridian: 30°0'0\"E")
                && !t.contains("<dyn")
                && !t.contains("<BOL>")
        }),
        "应替换 pcs/centralMeridian 并剥离 <BOL>，实际：{texts:?}"
    );
}

#[test]
#[ignore = "需要本地 10.1 安装介质 WorldRobinson.mxd、SouthwesternUSA.mxd 和 USA.mxd"]
fn dynamic_text_uses_focus_fallback_only_when_unambiguous() {
    for (name, expected, meridian) in [
        ("WorldRobinson.mxd", "World_Robinson", "0°0'0\""),
        ("SouthwesternUSA.mxd", "Albers", "96°0'0\"W"),
    ] {
        let parsed = parse_template(name);
        assert_eq!(parsed.count, 1, "{name}");
        let texts: Vec<&str> = layout_texts(&parsed).collect();
        assert!(
            texts.iter().any(|text| {
                text.contains(&format!("Coordinate System: {expected}"))
                    && text.contains(&format!("Central Meridian: {meridian}"))
                    && !text.contains("<dyn")
            }),
            "{name} 的坐标系说明未全部求值：{texts:?}"
        );
        assert!(
            parsed
                .diagnostics
                .iter()
                .any(|note| note.contains("已改用唯一数据框"))
        );
    }

    let parsed = parse_template("USA.mxd");
    assert_eq!(parsed.count, 3);
    assert!(layout_texts(&parsed).any(|text| {
        text.contains(r#"Coordinate System: <dyn type="dataFrame" name="Central United States""#)
    }));
    assert!(layout_texts(&parsed).any(|text| text == "Alaska"));
}
