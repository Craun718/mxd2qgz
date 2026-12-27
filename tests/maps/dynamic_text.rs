//! `DynamicText.dll` 10.1.0.3035 `<dyn .../>` 与 `<BOL>` 标记转换测试。

use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::model::LayoutItem;
use std::io::Read;
use std::path::Path;

#[test]
#[ignore = "需要本地 10.1 安装介质 Africa.mxd"]
fn dynamic_text_module_converts_africa_template() {
    let path = Path::new("temp/arcmap101-media-mxd/Africa.mxd");
    let mut doc = cfb::open(path).expect("open Africa.mxd");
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
    let parsed =
        parse_mxd_streams_10_1(&maps, Some(&page_layout)).expect("parse Africa.mxd streams");
    let layout = parsed.map.layout.expect("Africa.mxd layout");
    let texts: Vec<&str> = layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::Text(text) => Some(text.text.as_str()),
            _ => None,
        })
        .collect();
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
