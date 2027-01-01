//! `DynamicText.dll` 10.1.0.3035 `<dyn .../>` 与 `<BOL>` 标记转换测试。

use mxd2qgz::maps::map_object::MAP_CLASS_ID;
use mxd2qgz::maps::mxd_maps::{
    MAX_FIELD_BYTES, MapsParseReport10_1, parse_mxd_streams_10_1,
    parse_mxd_streams_10_1_with_std_font_code_page_and_metadata,
};
use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
use mxd2qgz::model::LayoutItem;
use mxd2qgz::objects::element_body::TEXT_ELEMENT_CLASS_ID;
use mxd2qgz::objects::geometry::POINT_CLASS_ID;
use mxd2qgz::storage::document_metadata::{DocumentMetadata10_1, detect_document_metadata_10_1};
use mxd2qgz::storage::object_refs::ObjectEntry10_1;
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
fn dynamic_text_uses_the_persisted_layout_focus_map() {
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
                .any(|note| note.contains("已改用焦点数据框") || note.contains("已改用唯一数据框"))
        );
    }

    let parsed = parse_template("USA.mxd");
    assert_eq!(parsed.count, 3);
    assert!(layout_texts(&parsed).any(|text| {
        text.contains("Coordinate System: Albers") && text.contains("Central Meridian: 96°0'0\"W")
    }));
    assert!(layout_texts(&parsed).all(|text| !text.contains("<dyn")));
    assert!(layout_texts(&parsed).any(|text| text == "Alaska"));
    assert!(parsed.diagnostics.iter().any(|note| {
        note.contains("Central United States") && note.contains("已改用焦点数据框")
    }));
}

/// 10.8 安装介质中的 ExportWebMapTemplates 模板；`/Version` 识别为 10.1 候选，
/// `/Metadata.path` 指向 `Desktop10.1` 模板目录，但样本并非 10.1 原生运行取证。
const EXPORT_TEMPLATE_GUID: &str = "033E6C7A_C05C_4156_A988_DB59BD5F18B1";
const EXPORT_TEMPLATES: [&str; 8] = [
    "A3_Landscape",
    "A3_Portrait",
    "A4_Landscape",
    "A4_Portrait",
    "Letter_ANSI_A_Landscape",
    "Letter_ANSI_A_Portrait",
    "Tabloid_ANSI_B_Landscape",
    "Tabloid_ANSI_B_Portrait",
];

fn export_template_streams(name: &str) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let path =
        Path::new("temp/arcmap108-media-mxd").join(format!("{name}.mxd.{EXPORT_TEMPLATE_GUID}"));
    let mut doc =
        cfb::open(&path).unwrap_or_else(|error| panic!("打开 {}：{error}", path.display()));
    let mut read = |stream: &str| {
        let mut bytes = Vec::new();
        doc.open_stream(stream)
            .unwrap_or_else(|error| panic!("打开 {} 的 {stream}：{error}", path.display()))
            .read_to_end(&mut bytes)
            .unwrap_or_else(|error| panic!("读取 {} 的 {stream}：{error}", path.display()));
        bytes
    };
    (read("/Maps"), read("/PageLayout"), read("/Metadata"))
}

fn export_template_metadata(name: &str) -> DocumentMetadata10_1 {
    let (_, _, bytes) = export_template_streams(name);
    detect_document_metadata_10_1(&bytes, MAX_FIELD_BYTES).expect("解析模板 /Metadata")
}

fn parse_export_template(
    name: &str,
    metadata: Option<&DocumentMetadata10_1>,
) -> MapsParseReport10_1 {
    let (maps, page_layout, _) = export_template_streams(name);
    parse_mxd_streams_10_1_with_std_font_code_page_and_metadata(
        &maps,
        Some(&page_layout),
        None,
        None,
        metadata,
    )
    .expect("解析模板对象流")
}

#[test]
#[ignore = "需要本地 10.8 介质 ExportWebMapTemplates 的八份模板"]
fn document_tags_keep_empty_saved_values() {
    for name in EXPORT_TEMPLATES {
        let metadata = export_template_metadata(name);
        assert!(metadata.author.is_empty(), "{name} author");
        assert!(metadata.title.is_empty(), "{name} title");
        assert!(
            metadata.credits.as_deref().unwrap_or("").is_empty(),
            "{name} credits"
        );
        assert!(
            metadata
                .path
                .as_deref()
                .is_some_and(|path| !path.is_empty()),
            "{name} path 应非空"
        );

        let parsed = parse_export_template(name, Some(&metadata));
        let texts: Vec<&str> = layout_texts(&parsed).collect();
        let joined = texts.join("\n");
        assert_eq!(
            joined.matches("<dyn type=\"document\"").count(),
            4,
            "{name} 应保留四个 document 标签：{texts:?}"
        );
        for property in ["author", "credits", "title"] {
            assert!(
                joined.contains(&format!("property=\"{property}\"")),
                "{name} 的 {property} 标签应保留：{texts:?}"
            );
            assert!(
                parsed.diagnostics.iter().any(|note| {
                    note.contains(&format!("property=\"{property}\""))
                        && note.contains("属性值为空")
                        && note.contains("emptyStr")
                }),
                "{name} 的 {property} 应说明空值边界：{:?}",
                parsed.diagnostics
            );
        }
        assert!(
            parsed.diagnostics.iter().any(|note| {
                note.contains("property=\"servicelayercredits\"")
                    && note.contains("没有已解析的静态来源")
            }),
            "{name} 的 service layer credits 应说明无静态来源：{:?}",
            parsed.diagnostics
        );
    }
}

#[test]
#[ignore = "需要本地 10.8 介质 A3_Landscape 模板"]
fn document_tags_resolve_non_empty_saved_values() {
    let mut metadata = export_template_metadata("A3_Landscape");
    metadata.title = "Export Web Map".to_owned();
    metadata.author = "张三".to_owned();
    metadata.credits = Some("制作单位".to_owned());

    let parsed = parse_export_template("A3_Landscape", Some(&metadata));
    let texts: Vec<&str> = layout_texts(&parsed).collect();
    assert!(texts.contains(&"Export Web Map"), "{texts:?}");
    assert!(texts.contains(&"张三"), "{texts:?}");
    assert!(texts.contains(&"制作单位"), "{texts:?}");
    let joined = texts.join("\n");
    for property in ["author", "credits", "title"] {
        assert!(
            !joined.contains(&format!("property=\"{property}\"")),
            "{property} 应被替换：{texts:?}"
        );
    }
    assert!(
        joined.contains("property=\"service layer credits\""),
        "无静态来源的属性应保留：{texts:?}"
    );
}

#[test]
#[ignore = "需要本地 10.8 介质 A3_Landscape 模板"]
fn document_tags_stay_without_metadata() {
    let parsed = parse_export_template("A3_Landscape", None);
    let texts: Vec<&str> = layout_texts(&parsed).collect();
    let joined = texts.join("\n");
    assert_eq!(
        joined.matches("<dyn type=\"document\"").count(),
        4,
        "{texts:?}"
    );
    for property in ["author", "credits", "title"] {
        assert!(
            parsed.diagnostics.iter().any(|note| {
                note.contains(&format!("property=\"{property}\""))
                    && note.contains("/Metadata 未解析或不可用")
            }),
            "{property}：{:?}",
            parsed.diagnostics
        );
    }
}

/// AfCore String：字节长度前缀与含终止零的 UTF-16LE 内容。
fn encoded(text: &str) -> Vec<u8> {
    let payload: Vec<_> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

/// 普通对象头：类标识与键。
fn object_entry(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

/// 空对象标记。
fn null_slot() -> Vec<u8> {
    vec![0; 16]
}

/// 可完整消费的 Map v18，只把首名称设为数据框名；其余空集合与尾段
/// 沿用 `page_layout_tail` 的合成 Map 骨架。
fn complete_map_v18(name: &str) -> Vec<u8> {
    let mut map = 18_u16.to_le_bytes().to_vec();
    map.extend(encoded(name));
    map.extend(encoded(""));
    map.extend([0; 16 + 8]); // 空空间参考及两组空图层。
    map.extend((-1_i32).to_le_bytes());
    map.extend([0; 16 + 4 + 32 + 8 + 16 + 4]);
    map.extend(0xffff_u16.to_le_bytes());
    map.extend([0; 2 + 8 + 2 + 4 + 16 + 12 + 32]);
    map.extend([0; 2 + 16 + 2 + 16 + 2 + 2 + 8]);
    map.extend([0; 4 + 4 + 2 + 8 + 4 + 8 + 2 + 16]);
    map
}

/// TextElement v0：空元素属性与符号槽，文本几何为带坐标的 Point v1。
fn dynamic_text_element(key: u32, point_key: u32, text: &str) -> Vec<u8> {
    let mut bytes = object_entry(&TEXT_ELEMENT_CLASS_ID, key);
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes()); // ElementProperties v0。
    bytes.extend(encoded(""));
    bytes.extend(encoded(""));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(null_slot()); // CustomProperty。
    bytes.extend(encoded(text));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(null_slot()); // TextSymbol。
    bytes.extend(object_entry(&POINT_CLASS_ID, point_key));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(3.5_f64.to_le_bytes());
    bytes
}

/// PageLayout v9：ExtraSafe 元素循环与完整尾段，焦点 Map 指向键 102。
fn focused_page_layout(elements: &[Vec<u8>]) -> Vec<u8> {
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend((elements.len() as u32).to_le_bytes());
    for element in elements {
        page.extend((element.len() as u64).to_le_bytes());
        page.extend(element);
    }

    let page_class = [
        0x6f, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73,
        0x2a,
    ];
    let mut tail = page_class.to_vec();
    tail.extend(9_u32.to_le_bytes());
    tail.extend(1_u16.to_le_bytes());
    tail.extend(12_u32.to_le_bytes());
    tail.extend([0; 4]);
    tail.extend(1_u16.to_le_bytes());
    tail.extend([0; 4]);
    tail.extend(8.5_f64.to_le_bytes());
    tail.extend(11.0_f64.to_le_bytes());
    tail.extend([0; 32 + 4 + 3 * 16]); // 可打印范围、short 与页面对象槽。
    tail.extend([0; 4 * 16]); // 标尺、网格和两组辅助线。
    tail.extend(1_u16.to_le_bytes());
    tail.extend(0.2_f64.to_le_bytes());
    tail.extend([0; 8]); // 两组 GUID 数量。
    tail.extend(object_entry(&MAP_CLASS_ID, 102)); // IActiveView::FocusMap。
    tail.extend([0; 8 + 64]); // 四个 short、视图和版面范围。
    for size in [8, 2, 8, 2, 4, 2, 4] {
        tail.resize(tail.len() + size, 0);
    }
    page.extend(tail);
    page.extend(0_u16.to_le_bytes()); // 打印设置标志。
    page
}

#[test]
fn synthetic_dynamic_text_uses_focus_map_with_or_without_stale_name() {
    let mut maps = 2_i32.to_le_bytes().to_vec();
    for (key, name) in [(101, "首幅地图"), (102, "焦点地图")] {
        maps.extend(object_entry(&MAP_CLASS_ID, key));
        maps.extend(complete_map_v18(name));
    }
    maps.extend(0_u32.to_le_bytes()); // 根循环尾值。

    let elements = [
        dynamic_text_element(301, 201, r#"<dyn type="dataFrame" property="name"/>"#),
        dynamic_text_element(
            302,
            202,
            r#"<dyn type="dataFrame" name="已删除的旧数据框" property="name"/>"#,
        ),
    ];
    let page = focused_page_layout(&elements);

    let parsed = parse_mxd_streams_10_1(&maps, Some(&page)).expect("解析合成对象流");
    assert_eq!(parsed.count, 2);
    assert_eq!(
        parsed.confirmed_tail,
        Some((maps.len() - 4, 0)),
        "{:?}",
        parsed.diagnostics
    );
    assert!(
        parsed.map.unknown_fields.is_empty(),
        "{:?}",
        parsed.diagnostics
    );
    let names: Vec<_> = parsed
        .map
        .frames
        .iter()
        .map(|frame| frame.name.as_str())
        .collect();
    assert_eq!(names, ["首幅地图", "焦点地图"]);
    assert!(
        parsed
            .map
            .frames
            .iter()
            .all(|frame| frame.unknown_fields.is_empty())
    );

    let layout = parsed.page_layout.as_ref().expect("布局已解析");
    assert_eq!(layout.consumed_elements, 2);
    assert!(layout.stop.is_none(), "{:?}", layout.stop);
    assert!(layout.tail_error.is_none(), "{:?}", layout.tail_error);
    assert_eq!(layout.consumed_end_offset(), page.len());
    assert_eq!(
        layout.tail.as_ref().expect("布局尾段").map,
        ObjectEntry10_1::BackReference {
            class_id: MAP_CLASS_ID,
            key: 102,
        }
    );

    let texts: Vec<_> = layout_texts(&parsed).collect();
    assert_eq!(texts, ["焦点地图", "焦点地图"]);

    // 只有显式名称未命中的键 302 说明回退；无名称标签直接使用焦点。
    let fallback_notes: Vec<_> = parsed
        .diagnostics
        .iter()
        .filter(|note| note.contains("未精确匹配数据框名称") || note.contains("已改用焦点数据框"))
        .collect();
    assert_eq!(fallback_notes.len(), 1, "{:?}", parsed.diagnostics);
    assert!(fallback_notes[0].contains("布局元素键 302"));
    assert!(fallback_notes[0].contains("已删除的旧数据框"));
    assert!(fallback_notes[0].contains("未精确匹配数据框名称"));
    assert!(fallback_notes[0].contains("已改用焦点数据框"));
}
