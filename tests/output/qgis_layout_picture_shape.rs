//! 布局图片与形状元素（矩形、圆、椭圆）：合成 `/PageLayout` 流经真实
//! 解析器、投影、`to_qgs` 与 `write_project`，以及 QGIS 4.4 API 读回与渲染。
//!
//! 参考样本没有布局图片/圆/椭圆实例（只有 1 个矩形），介质模板也没有，
//! 这里用合成流覆盖代码
//! 契约：图片元素（v9，BaseFrameElement v2 + Envelope 几何 + 内嵌
//! StdPicture）与矩形元素（v1，`shape` 几何 + SimpleFillSymbol 填充），
//! 以及圆/椭圆元素（与矩形同体、类标识不同），还有只有路径引用、EMF
//! 字节与无图数据的诊断分支。字段序依据
//! `docs/mxd-page-layout-surround-20261118.md`「图片元素的普通对象体」与
//! `src/maps/rectangle_element.rs`；合成输入不代表格式已在目标软件中验证。

use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
use mxd2qgz::maps::picture_element::PICTURE_ELEMENT_CLASS_ID;
use mxd2qgz::maps::rectangle_element::{
    CIRCLE_ELEMENT_CLASS_ID, ELLIPSE_ELEMENT_CLASS_ID, RECTANGLE_ELEMENT_CLASS_ID,
};
use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::SIMPLE_FILL_SYMBOL_CLASS_ID;
use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
use mxd2qgz::objects::ole_font::STDPICTURE_CLASS_ID;
use mxd2qgz::output::qgis::{self, WriteOptions};
use roxmltree::Document;
use std::io::Read;
use std::path::{Path, PathBuf};

/// 4×4 不透明红色 PNG。
const RED_PNG: [u8; 75] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x04, 0x08, 0x06, 0x00, 0x00, 0x00, 0xa9, 0xf1, 0x9e,
    0x7e, 0x00, 0x00, 0x00, 0x12, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x19, 0x33, 0x90, 0x2e, 0x00, 0x00, 0x3c, 0x40, 0x1f, 0xe1, 0xe0, 0x81, 0x77, 0xb4, 0x00,
    0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// 带 `EMF` 魔数的 44 字节：图片元素内嵌矢量图时的诊断分支。
fn emf_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 44];
    bytes[40..44].copy_from_slice(b" EMF");
    bytes
}

/// AfCore String：u32 字节长度（含终止零）+ UTF-16LE + 终止零。
fn string(text: &str) -> Vec<u8> {
    let payload: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

fn null_slot() -> Vec<u8> {
    vec![0; 16]
}

fn entry(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

/// 最小 Envelope 体：版本 3 + 4 个坐标 + int32 + 空空间参考。
fn envelope(coords: [f64; 4]) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    for value in coords {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(null_slot());
    bytes
}

/// ElementProperties v0：名称 + 空类型串 + 旧 int32 + 空自定义属性槽。
fn properties_v0(name: &str) -> Vec<u8> {
    let mut bytes = 0_u16.to_le_bytes().to_vec();
    bytes.extend(string(name));
    bytes.extend(string(""));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(null_slot());
    bytes
}

/// `RectShapeGeometry` v3：Envelope 新对象几何 + long + short。
fn rect_geometry(key: u32, coords: [f64; 4]) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    bytes.extend(entry(&ENVELOPE_CLASS_ID, key));
    bytes.extend(envelope(coords));
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes
}

/// BaseFrameElement v2（图片元素版本 ≥3 的基类）：空装饰槽、DraftMode 与
/// 阴影槽。
fn base_frame_v2(name: &str, geometry_key: u32, coords: [f64; 4]) -> Vec<u8> {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(rect_geometry(geometry_key, coords));
    bytes.extend(properties_v0(name));
    bytes.extend(null_slot()); // 边框
    bytes.extend(null_slot()); // 背景
    bytes.extend(0_u16.to_le_bytes()); // DraftMode
    bytes.extend(null_slot()); // 阴影（版本 ≥2）
    bytes
}

/// StdPicture 体：魔数 0x746c + 第二字 + 数据长度 + 数据。
fn std_picture(data: &[u8]) -> Vec<u8> {
    let mut bytes = 0x746c_u16.to_le_bytes().to_vec();
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend((data.len() as u32).to_le_bytes());
    bytes.extend_from_slice(data);
    bytes
}

/// 图片元素（版本 9）。`embedded` 为 `Some` 时写内嵌 StdPicture 槽；为
/// `None` 时嵌入标志置 0（图片以外部文件引用，不内嵌在文档中）。
fn picture_element(key: u32, name: &str, coords: [f64; 4], embedded: Option<&[u8]>) -> Vec<u8> {
    let mut bytes = entry(
        match key % 2 {
            0 => &PICTURE_ELEMENT_CLASS_ID,
            _ => &mxd2qgz::maps::picture_element::BMP_PICTURE_ELEMENT_CLASS_ID,
        },
        key,
    );
    bytes.extend(9_u16.to_le_bytes());
    bytes.extend(base_frame_v2(name, key + 100, coords));
    match embedded {
        Some(data) => {
            bytes.extend(0xffff_u16.to_le_bytes());
            bytes.extend(entry(&STDPICTURE_CLASS_ID, key + 101));
            bytes.extend(std_picture(data));
        }
        None => bytes.extend(0_u16.to_le_bytes()),
    }
    // v5 的三个 String、v6 的 32 字节 WKSEnvelope、v7/v8/v9 的 String 与 short。
    for _ in 0..3 {
        bytes.extend(string(""));
    }
    bytes.extend([0; 32]);
    bytes.extend(string(""));
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(string(""));
    bytes.extend(string(""));
    bytes
}

/// SimpleFillSymbol v1：空轮廓 + RgbColor packed 分支 + 三个 int32。
fn simple_fill_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = entry(&SIMPLE_FILL_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(null_slot()); // 轮廓
    bytes.extend(entry(&RGB_COLOR_CLASS_ID, key + 1));
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    bytes.extend(0_i32.to_le_bytes()); // esriSFSSolid
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// 形状元素（版本 1）：`shape` 几何 + 属性 + 填充符号槽；矩形、圆与椭圆
/// 共用同一布局，只差类标识。
fn shape_element(
    class_id: &[u8; 16],
    key: u32,
    name: &str,
    coords: [f64; 4],
    fill: &[u8],
) -> Vec<u8> {
    let mut bytes = entry(class_id, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rect_geometry(key + 100, coords));
    bytes.extend(properties_v0(name));
    bytes.extend(fill);
    bytes
}

fn push_element(page: &mut Vec<u8>, element: &[u8]) {
    page.extend((element.len() as u32).to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(element);
}

/// 样本 `/Maps` 的根 Map 键 29 对应数据框 0（见样本冒烟测试）。
const PAGE_PICTURE_KEY: u32 = 31_000;
// 对象键与样本 /Maps 共享登记表：矩形用独立键段，避免与图片的 StdPicture
// 及 Envelope 键撞号（同键会被识别为回引）。
const PAGE_RECTANGLE_KEY: u32 = 32_000;
const PAGE_CIRCLE_KEY: u32 = 33_000;

/// 合成 `/PageLayout`：5 个图片元素（PNG、EMF、路径引用、空数据、PNG）、
/// 3 个矩形元素（蓝色填充、空填充槽、非填充符号）与 2 个圆/椭圆元素
/// （绿色填充的圆、空填充槽的椭圆）。参考样本与介质模板都没有圆/椭圆
/// 实例，这两项只由这里的合成流覆盖。
fn page_stream() -> Vec<u8> {
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(10_u32.to_le_bytes());
    push_element(
        &mut page,
        &picture_element(
            PAGE_PICTURE_KEY,
            "徽标",
            [1.0, 2.0, 6.0, 5.0],
            Some(&RED_PNG),
        ),
    );
    push_element(
        &mut page,
        &picture_element(
            PAGE_PICTURE_KEY + 2,
            "矢量徽标",
            [7.0, 2.0, 9.0, 4.0],
            Some(&emf_bytes()),
        ),
    );
    push_element(
        &mut page,
        &picture_element(
            PAGE_PICTURE_KEY + 4,
            "外部图片",
            [10.0, 2.0, 12.0, 4.0],
            None,
        ),
    );
    push_element(
        &mut page,
        &picture_element(
            PAGE_PICTURE_KEY + 6,
            "空图片",
            [13.0, 2.0, 15.0, 4.0],
            Some(&[]),
        ),
    );
    push_element(
        &mut page,
        &picture_element(
            PAGE_PICTURE_KEY + 8,
            "第二个徽标",
            [16.0, 2.0, 18.0, 4.0],
            Some(&RED_PNG),
        ),
    );
    push_element(
        &mut page,
        &shape_element(
            &RECTANGLE_ELEMENT_CLASS_ID,
            PAGE_RECTANGLE_KEY,
            "蓝色矩形",
            [2.0, 6.0, 12.0, 11.0],
            &simple_fill_slot(PAGE_RECTANGLE_KEY + 1, 0xff_0000),
        ),
    );
    push_element(
        &mut page,
        &shape_element(
            &RECTANGLE_ELEMENT_CLASS_ID,
            PAGE_RECTANGLE_KEY + 4,
            "无填充矩形",
            [13.0, 6.0, 20.0, 10.0],
            &null_slot(),
        ),
    );
    push_element(
        &mut page,
        &shape_element(
            &RECTANGLE_ELEMENT_CLASS_ID,
            PAGE_RECTANGLE_KEY + 8,
            "线填充矩形",
            [21.0, 6.0, 27.0, 10.0],
            // LineFillSymbol v1（完整但尚未细化的填充类）：投影为
            // Unsupported，不是可写出的填充层。
            &{
                let mut bytes = entry(
                    &mxd2qgz::objects::display_symbol::LINE_FILL_SYMBOL_CLASS_ID,
                    PAGE_RECTANGLE_KEY + 9,
                );
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend(entry(&RGB_COLOR_CLASS_ID, PAGE_RECTANGLE_KEY + 10));
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend(1_u16.to_le_bytes());
                bytes.push(1);
                bytes.extend(0x00_ff_00_u32.to_le_bytes());
                bytes.push(0);
                bytes.push(0);
                bytes.extend(null_slot()); // ISymbol 槽 #1
                bytes.extend(null_slot()); // ISymbol 槽 #2（轮廓）
                for value in [45.0_f64, 0.0, 2.0] {
                    bytes.extend(value.to_le_bytes());
                }
                bytes.extend(0_i32.to_le_bytes()); // ROP2
                bytes.extend(0_i32.to_le_bytes()); // MapLevel
                bytes
            },
        ),
    );
    push_element(
        &mut page,
        &shape_element(
            &CIRCLE_ELEMENT_CLASS_ID,
            PAGE_CIRCLE_KEY,
            "绿色圆",
            // 正方形包围盒：QGIS 没有圆形状，写出为椭圆即为圆。
            [2.0, 13.0, 7.0, 18.0],
            &simple_fill_slot(PAGE_CIRCLE_KEY + 1, 0x00_ff_00),
        ),
    );
    push_element(
        &mut page,
        &shape_element(
            &ELLIPSE_ELEMENT_CLASS_ID,
            PAGE_CIRCLE_KEY + 4,
            "无填充椭圆",
            [8.0, 13.0, 14.0, 16.0],
            &null_slot(),
        ),
    );
    page
}

fn sample_maps() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(&path).expect("打开 OLE 复合文档");
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    maps
}

fn parse_synthetic() -> mxd2qgz::maps::mxd_maps::MapsParseReport10_1 {
    mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&sample_maps(), Some(&page_stream()))
        .expect("解析样本 /Maps 与合成 /PageLayout")
}

fn pictures(layout: &Layout) -> Vec<&PictureItem> {
    layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::Picture(item) => Some(item),
            _ => None,
        })
        .collect()
}

fn shapes(layout: &Layout) -> Vec<&ShapeItem> {
    layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::Shape(item) => Some(item),
            _ => None,
        })
        .collect()
}

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis")
}

/// 合成流没有 PageLayout 尾段（页面尺寸在尾段的 Page 扩展里），模型补上
/// 参考样本的 A4 横向页面，使写出层按厘米 → 毫米与左上原点换算位置。
fn with_a4_landscape(mut map: Map) -> Map {
    if let Some(layout) = map.layout.as_mut() {
        layout.page = Some(PageSize {
            width: 29.7,
            height: 21.0,
            unit: PageUnit::Centimeters,
        });
    }
    map
}

#[test]
fn picture_and_rectangle_projection_from_synthetic_page() {
    let report = parse_synthetic();
    let layout = report.map.layout.as_ref().expect("布局应投影");
    let pics = pictures(layout);
    assert_eq!(pics.len(), 2, "{:?}", layout.items);
    let first = &pics[0];
    assert_eq!(first.name, "徽标");
    assert_eq!(
        (first.x, first.y, first.width, first.height),
        (1.0, 2.0, 5.0, 3.0)
    );
    assert_eq!(first.rotation, None);
    match &first.image {
        PictureImage::Bytes { format, data } => {
            assert_eq!(*format, PictureFormat::Png);
            assert_eq!(data.as_slice(), &RED_PNG);
        }
    }
    // 第二个 PNG 与第一个字节相同：写出时共用同一侧车文件。
    assert_eq!(pics[1].name, "第二个徽标");
    let shapes = shapes(layout);
    assert_eq!(shapes.len(), 5);
    assert_eq!(shapes[0].name, "蓝色矩形");
    assert_eq!(shapes[0].kind, ShapeKind::Rectangle);
    assert_eq!(
        (shapes[0].x, shapes[0].y, shapes[0].width, shapes[0].height),
        (2.0, 6.0, 10.0, 5.0)
    );
    assert!(shapes[0].fill.is_some(), "蓝色矩形应有填充符号");
    assert!(shapes[1].fill.is_none(), "空填充槽应为无填充");
    assert!(shapes[2].fill.is_none(), "非填充符号应降级为无填充");
    // 圆与椭圆共用矩形的投影链，只由类标识区分形状类别。
    assert_eq!(shapes[3].name, "绿色圆");
    assert_eq!(shapes[3].kind, ShapeKind::Ellipse);
    assert_eq!(
        (shapes[3].x, shapes[3].y, shapes[3].width, shapes[3].height),
        (2.0, 13.0, 5.0, 5.0)
    );
    assert!(shapes[3].fill.is_some(), "绿色圆应有填充符号");
    assert_eq!(shapes[4].name, "无填充椭圆");
    assert_eq!(shapes[4].kind, ShapeKind::Ellipse);
    assert_eq!(
        (shapes[4].x, shapes[4].y, shapes[4].width, shapes[4].height),
        (8.0, 13.0, 6.0, 3.0)
    );
    assert!(shapes[4].fill.is_none(), "空填充槽应为无填充");
    // 诊断分支：EMF、路径引用、空数据与三类填充缺口。
    let joined = report.diagnostics.join("\n");
    assert!(
        joined.contains("layout-picture-format-unsupported"),
        "{joined}"
    );
    assert!(joined.contains("EMF"), "{joined}");
    assert!(joined.contains("引用外部文件"), "{joined}");
    assert!(!joined.contains("D:\\"), "诊断不应回显路径原文");
    assert!(
        joined.contains("layout-picture-image-unavailable"),
        "{joined}"
    );
    assert!(
        joined.contains("layout-ellipse-fill-unavailable"),
        "{joined}"
    );
    assert!(
        joined.contains("layout-rectangle-fill-unavailable"),
        "{joined}"
    );
    assert!(joined.contains("图片 2"), "{joined}");
    assert!(joined.contains("矩形 3"), "{joined}");
    assert!(joined.contains("圆/椭圆 2"), "{joined}");
}

#[test]
fn picture_and_rectangle_write_qgis_xml_and_sidecar() {
    let report = parse_synthetic();
    let map = with_a4_landscape(report.map);
    let temp = tempfile::tempdir().unwrap();
    let diagnostics = qgis::write_project(
        &map,
        &temp.path().join("layout.qgs"),
        &WriteOptions::new(fixtures().to_str().unwrap()),
    )
    .unwrap();
    let xml = std::fs::read_to_string(temp.path().join("layout.qgs")).unwrap();
    let document = Document::parse(&xml).unwrap();
    let picture_items: Vec<_> = document
        .descendants()
        .filter(|node| {
            node.has_tag_name("LayoutItem")
                && node.attribute("type") == Some("65640")
                && node
                    .attribute("file")
                    .is_some_and(|file| file.ends_with(".png"))
        })
        .collect();
    assert_eq!(picture_items.len(), 2);
    // 两张字节相同的图片共用一个侧车文件；路径相对工程文件。
    assert_eq!(
        picture_items[0].attribute("file"),
        Some("layout_images/picture_0.png")
    );
    assert_eq!(
        picture_items[1].attribute("file"),
        Some("layout_images/picture_0.png")
    );
    // 厘米 → 毫米；Y 从页底换算到页顶：21 − (2 + 3) = 16 cm → 160 mm。
    assert_eq!(picture_items[0].attribute("position"), Some("10,160,mm"));
    assert_eq!(picture_items[0].attribute("size"), Some("50,30,mm"));
    assert_eq!(picture_items[0].attribute("resizeMode"), Some("0"));
    assert!(picture_items[0].attribute("itemRotation").is_none());
    assert!(std::fs::read(temp.path().join("layout_images/picture_0.png")).unwrap() == RED_PNG);

    let shapes: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65643"))
        .collect();
    assert_eq!(shapes.len(), 5);
    assert!(
        shapes
            .iter()
            .filter(|shape| shape.attribute("shapeType") == Some("1"))
            .count()
            == 3
    );
    let ellipses: Vec<_> = shapes
        .iter()
        .filter(|shape| shape.attribute("shapeType") == Some("0"))
        .collect();
    assert_eq!(ellipses.len(), 2, "{ellipses:?}");
    assert!(
        shapes
            .iter()
            .all(|shape| matches!(shape.attribute("shapeType"), Some("0") | Some("1"))),
        "形状项的 shapeType 只能是椭圆 0 或矩形 1"
    );
    // 圆：(2, 13) 5×5 cm → (20, 30) mm（21 − 18）、50×50 mm。
    let circle = ellipses
        .iter()
        .find(|shape| shape.attribute("position") == Some("20,30,mm"))
        .unwrap();
    assert_eq!(circle.attribute("size"), Some("50,50,mm"));
    assert!(
        circle.descendants().any(|node| node.has_tag_name("Option")
            && node.attribute("name") == Some("color")
            && node.attribute("value") == Some("0,255,0,255")),
        "绿色圆应写出 SimpleFill 的 color"
    );
    // 椭圆：(8, 13) 6×3 cm → (80, 50) mm（21 − 16）、60×30 mm。
    let ellipse = ellipses
        .iter()
        .find(|shape| shape.attribute("position") == Some("80,50,mm"))
        .unwrap();
    assert_eq!(ellipse.attribute("size"), Some("60,30,mm"));
    // 蓝色矩形：填充色写出为 QGIS 颜色，轮廓样式由符号层给出。
    let blue = shapes
        .iter()
        .find(|shape| shape.attribute("position") == Some("20,100,mm"))
        .unwrap();
    let color = blue
        .descendants()
        .find(|node| {
            node.has_tag_name("Option")
                && node.attribute("name") == Some("color")
                && node.attribute("value") == Some("0,0,255,255")
        })
        .expect("蓝色矩形应写出 SimpleFill 的 color");
    assert!(color.parent().is_some());
    // 空填充槽与非填充符号：写出无填充符号（style=no，透明）。
    for position in ["130,110,mm", "210,110,mm", "80,50,mm"] {
        let shape = shapes
            .iter()
            .find(|shape| shape.attribute("position") == Some(position))
            .unwrap();
        assert!(
            shape.descendants().any(|node| node.has_tag_name("Option")
                && node.attribute("name") == Some("style")
                && node.attribute("value") == Some("no")),
            "{position} 应写出无填充符号"
        );
    }
    let codes: Vec<_> = diagnostics.iter().map(|d| d.code).collect();
    assert!(codes.contains(&"layout-rectangle-fill-unavailable"));
    assert!(codes.contains(&"layout-ellipse-fill-unavailable"));
    assert!(
        !codes.contains(&"layout-picture-image-unavailable"),
        "写出层不应重复投影层的缺口：{codes:?}"
    );
    assert!(
        !codes.iter().any(|code| code.starts_with("layout-picture")),
        "{codes:?}"
    );
}

/// QGIS API 实测：读回后图片项绑定侧车文件并渲染出红色像素，矩形项渲染
/// 出蓝色填充，圆项按椭圆渲染（包围盒角落无填充）。需要
/// `/usr/bin/python3` 的 QGIS 4.x；运行
/// `cargo test --test output qgis_api -- --ignored --nocapture`。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_layout_picture_and_shape() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let report = parse_synthetic();
    let map = with_a4_landscape(report.map);
    qgis::write_project(
        &map,
        &temp.path().join("layout.qgs"),
        &WriteOptions::new(fixtures().to_str().unwrap()),
    )
    .unwrap();
    let script = temp.path().join("verify_layout_picture_shape.py");
    std::fs::write(
        &script,
        include_str!("../fixtures/qgis/verify_layout_picture_shape.py"),
    )
    .unwrap();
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
