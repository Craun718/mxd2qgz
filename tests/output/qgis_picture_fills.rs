//! 图片填充与图片线符号：合成流经真实解析器读出、投影为
//! `PictureFill`/`PictureLine`、经 `to_qgs` 写出 QGIS `RasterFill`/
//! `RasterLine`，以及 QGIS 4.4 API 读回与渲染。

use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    PICTURE_LINE_SYMBOL_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID, SymbolSlotFull10_1,
    read_symbol_slot_full_10_1,
};
use mxd2qgz::objects::ole_font::STDPICTURE_CLASS_ID;
use mxd2qgz::objects::picture_fill_symbol::PICTURE_FILL_SYMBOL_CLASS_ID;
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::output::qgis_symbols::{SymbolDimension, symbol_dimension};
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::project_symbol;
use roxmltree::Document;
use std::path::{Path, PathBuf};

const DEPTH: usize = mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH;

/// 4×4 不透明红色 PNG。
const RED_PNG: [u8; 75] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x04, 0x08, 0x06, 0x00, 0x00, 0x00, 0xa9, 0xf1, 0x9e,
    0x7e, 0x00, 0x00, 0x00, 0x12, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x19, 0x33, 0x90, 0x2e, 0x00, 0x00, 0x3c, 0x40, 0x1f, 0xe1, 0xe0, 0x81, 0x77, 0xb4, 0x00,
    0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// 8×4 PNG：左半红色、右半不透明黑色（渲染时能看出平铺周期）。
const HALF_PNG: [u8; 77] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x08, 0x00, 0x00, 0x00, 0x04, 0x08, 0x06, 0x00, 0x00, 0x00, 0xb3, 0xcd, 0x7e,
    0xf0, 0x00, 0x00, 0x00, 0x14, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x19, 0x33, 0xa0, 0x63, 0xda, 0x2b, 0x00, 0x00, 0xbc, 0x70, 0x2f, 0xd1, 0x79, 0xd4, 0x3d,
    0x1b, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// 只有 SOF0 段的 JPEG 头（高 4、宽 8），用于尺寸嗅探，不含可解码数据。
fn jpeg_header() -> Vec<u8> {
    let mut bytes = vec![0xff, 0xd8, 0xff, 0xc0, 0x00, 0x11, 0x08];
    bytes.extend(4_u16.to_be_bytes());
    bytes.extend(8_u16.to_be_bytes());
    bytes.extend([0x03, 0x01, 0x11, 0x00, 0x02, 0x11, 0x00, 0x03, 0x11, 0x00]);
    bytes
}

/// 8×4 像素的 BMP 头（BITMAPINFOHEADER），不含像素数据。
fn bmp_header() -> Vec<u8> {
    let mut bytes = b"BM".to_vec();
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(54_u32.to_le_bytes());
    bytes.extend(40_u32.to_le_bytes());
    bytes.extend(8_i32.to_le_bytes());
    bytes.extend(4_i32.to_le_bytes());
    bytes.extend([0_u8; 24]);
    bytes
}

fn push_null(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

fn push_entry(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

/// AfCore `String::Read`：字节数（含终止零）+ UTF-16 正文 + 终止零。
fn push_string(bytes: &mut Vec<u8>, text: &str) {
    let raw: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    bytes.extend(((raw.len() + 2) as u32).to_le_bytes());
    bytes.extend_from_slice(&raw);
    bytes.extend_from_slice(&[0, 0]);
}

/// RgbColor 体（版本 1/1，flag≠0 的 packed 分支）。
fn rgb_color_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    bytes
}

/// SimpleLineSymbol 体（版本 1）：颜色、宽、样式。
fn simple_line_slot(key: u32, packed: u32, width: f64) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1, packed));
    bytes.extend(width.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// PictureFillSymbol 体（版本 8，类型 2 位图块）的可调形态。
struct FillBody<'a> {
    bytes: &'a [u8],
    /// 依次为 Angle、XScale、YScale、XOffset、YOffset、XSeparation、YSeparation。
    doubles: [f64; 7],
    /// Save 写入的图片尺寸（Load 读后即弃）。
    discard: [f64; 2],
    /// 三个颜色槽是否为 RGB 颜色对象。
    colors: bool,
    /// 前景背景交换标志。
    swap: u8,
    /// 透明度、亮度、对比度。
    shorts: [u16; 3],
    /// 轮廓：`None` 为空槽，`Some(key)` 为 SimpleLineSymbol。
    outline: Option<u32>,
}

impl Default for FillBody<'_> {
    fn default() -> Self {
        Self {
            bytes: &[],
            doubles: [0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
            discard: [0.0, 0.0],
            colors: false,
            swap: 0,
            shorts: [0; 3],
            outline: None,
        }
    }
}

fn fill_body_v8(body: &FillBody<'_>) -> Vec<u8> {
    let mut bytes = 8_u16.to_le_bytes().to_vec();
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend((body.bytes.len() as u32).to_le_bytes());
    bytes.extend_from_slice(body.bytes);
    for key in 1..=3 {
        if body.colors {
            bytes.extend(rgb_color_slot(key, 0x0000_ff00));
        } else {
            push_null(&mut bytes);
        }
    }
    match body.outline {
        Some(key) => bytes.extend(simple_line_slot(key, 0x000000ff, 1.5)),
        None => push_null(&mut bytes),
    }
    for value in body.doubles {
        bytes.extend(value.to_le_bytes());
    }
    for value in body.discard {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(11_i32.to_le_bytes());
    bytes.extend(12_i32.to_le_bytes());
    bytes.push(body.swap);
    for value in body.shorts {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

fn parse_slot(bytes: &[u8]) -> SymbolSlotFull10_1 {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, DEPTH).unwrap();
    assert_eq!(reader.position(), bytes.len(), "合成流应被完整消费");
    slot
}

fn picture_fill_slot(body: &FillBody<'_>) -> SymbolSlotFull10_1 {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &PICTURE_FILL_SYMBOL_CLASS_ID, 200);
    bytes.extend(fill_body_v8(body));
    parse_slot(&bytes)
}

/// PictureLineSymbol（版本 1）：Rotate、Offset、Width 与内嵌 PictureFillSymbol。
fn picture_line_slot(
    body: &FillBody<'_>,
    rotate: u8,
    offset: f64,
    width: f64,
) -> SymbolSlotFull10_1 {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &PICTURE_LINE_SYMBOL_CLASS_ID, 210);
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(rotate);
    bytes.extend(offset.to_le_bytes());
    bytes.extend(width.to_le_bytes());
    push_entry(&mut bytes, &PICTURE_FILL_SYMBOL_CLASS_ID, 211);
    bytes.extend(fill_body_v8(body));
    parse_slot(&bytes)
}

fn project(slot: &SymbolSlotFull10_1) -> (Symbol, Vec<String>) {
    let mut notes = Vec::new();
    let symbol = project_symbol(slot, &mut notes).expect("应投影出符号");
    (symbol, notes)
}

fn fill_layer(symbol: &Symbol) -> &PictureFillSymbol {
    match symbol.layers.first() {
        Some(SymbolLayer::PictureFill(fill)) => fill,
        other => panic!("首个符号层应为图片填充：{other:?}"),
    }
}

/// 图片字节的 (格式, 数据)；非 `Bytes` 形态直接失败。
fn image_bytes(image: &PictureImage) -> (PictureFormat, &[u8]) {
    match image {
        PictureImage::Bytes { format, data } => (*format, data),
    }
}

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

fn layer(name: &str, symbol: Symbol) -> Layer {
    Layer {
        name: name.to_owned(),
        source_offset: None,
        visible: true,
        kind: LayerKind::Vector,
        source: Some(DataSource {
            provider: Some("Shapefile".to_owned()),
            path: Some(format!("data/{name}.shp")),
            connection: None,
            workspace_factory: None,
            unknown_fields: vec![],
        }),
        raster_band_sources: vec![],
        drawing: Some(Drawing {
            renderer: Renderer::SingleSymbol { symbol },
            notes: vec![],
        }),
        raster_drawing: None,
        labeling: None,
        crs: Some(crs()),
        extent: Some(extent()),
        unknown_fields: vec![],
    }
}

fn map(layers: Vec<Layer>) -> Map {
    Map {
        name: Some("pictures".to_owned()),
        frames: vec![DataFrame {
            name: "主框".to_owned(),
            secondary_name: None,
            children: layers.into_iter().map(LayerNode::Layer).collect(),
            crs: Some(crs()),
            extent: Some(extent()),
            unknown_fields: vec![],
        }],
        layout: None,
        unknown_fields: vec![],
    }
}

fn properties<'a>(doc: &'a Document, class: &str) -> Vec<(&'a str, &'a str)> {
    let layer = doc
        .descendants()
        .find(|n| n.has_tag_name("layer") && n.attribute("class") == Some(class))
        .unwrap_or_else(|| panic!("没有 {class} 层"));
    let mut result: Vec<(&str, &str)> = layer
        .children()
        .find(|n| n.has_tag_name("Option") && n.attribute("type") == Some("Map"))
        .expect("层内没有 Option Map")
        .children()
        .filter(|n| n.has_tag_name("Option"))
        .map(|n| {
            (
                n.attribute("name").unwrap(),
                n.attribute("value").unwrap_or_default(),
            )
        })
        .collect();
    result.sort_by(|a, b| a.0.cmp(b.0));
    result
}

fn value<'a>(props: &[(&'a str, &'a str)], key: &str) -> &'a str {
    props
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("缺少属性 {key}"))
}

fn assert_mm(actual: &str, expected: f64) {
    let actual: f64 = actual.parse().unwrap();
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} 与 {expected} 相差超过 1e-5"
    );
}

#[test]
fn picture_fill_projects_blob_with_saved_size_and_geometry() {
    let slot = picture_fill_slot(&FillBody {
        bytes: &RED_PNG,
        doubles: [30.0, 2.0, 0.5, 1.5, -2.0, 3.0, 4.0],
        discard: [6.0, 8.0],
        ..FillBody::default()
    });
    let (symbol, notes) = project(&slot);
    assert_eq!(symbol_dimension(&symbol), Some(SymbolDimension::Fill));
    let fill = fill_layer(&symbol);
    assert_eq!(
        fill.image,
        PictureImage::Bytes {
            format: PictureFormat::Png,
            data: RED_PNG.to_vec(),
        }
    );
    assert_eq!((fill.image_width, fill.image_height), (6.0, 8.0));
    assert_eq!((fill.x_scale, fill.y_scale), (2.0, 0.5));
    assert_eq!(fill.angle, 30.0);
    assert_eq!((fill.x_offset, fill.y_offset), (1.5, -2.0));
    assert_eq!((fill.x_separation, fill.y_separation), (3.0, 4.0));
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn picture_fill_falls_back_to_pixel_size_from_file_headers() {
    for (bytes, format, width, height) in [
        (&RED_PNG[..], PictureFormat::Png, 4.0, 4.0),
        (&HALF_PNG[..], PictureFormat::Png, 8.0, 4.0),
        (&bmp_header(), PictureFormat::Bmp, 8.0, 4.0),
        (&jpeg_header(), PictureFormat::Jpeg, 8.0, 4.0),
    ] {
        let (symbol, notes) = project(&picture_fill_slot(&FillBody {
            bytes,
            discard: [0.0, 0.0],
            ..FillBody::default()
        }));
        let fill = fill_layer(&symbol);
        assert_eq!(image_bytes(&fill.image).0, format);
        // 96 dpi：1 像素 = 0.75 磅。
        assert_eq!(
            (fill.image_width, fill.image_height),
            (width * 0.75, height * 0.75)
        );
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(
            notes[0].starts_with("picture-fill-size-assumed"),
            "{}",
            notes[0]
        );
    }

    // 流内尺寸非有限：同样回退，说明里不出现 NaN 字面量。
    let (symbol, notes) = project(&picture_fill_slot(&FillBody {
        bytes: &RED_PNG,
        discard: [f64::NAN, 8.0],
        ..FillBody::default()
    }));
    assert_eq!(fill_layer(&symbol).image_width, 3.0);
    assert!(notes[0].contains("非有限"), "{}", notes[0]);
}

#[test]
fn picture_fill_reads_std_picture_slot_and_legacy_bitmap() {
    // v8 类型 3：IPicture 槽为 StdPicture 对象（魔数 0x746c）。
    let mut picture = 0x746c_u16.to_le_bytes().to_vec();
    picture.extend(0_u16.to_le_bytes());
    picture.extend((RED_PNG.len() as u32).to_le_bytes());
    picture.extend(RED_PNG);
    let mut bytes = 8_u16.to_le_bytes().to_vec();
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_entry(&mut bytes, &STDPICTURE_CLASS_ID, 220);
    bytes.extend(picture);
    for _ in 0..3 {
        push_null(&mut bytes);
    }
    push_null(&mut bytes);
    for value in [0.0_f64, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 5.0, 5.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend([0_u8; 8 + 1 + 6]);
    let mut slot_bytes = Vec::new();
    push_entry(&mut slot_bytes, &PICTURE_FILL_SYMBOL_CLASS_ID, 221);
    slot_bytes.extend(bytes);
    let (symbol, notes) = project(&parse_slot(&slot_bytes));
    let fill = fill_layer(&symbol);
    assert_eq!(image_bytes(&fill.image).1, RED_PNG);
    assert_eq!((fill.image_width, fill.image_height), (5.0, 5.0));
    assert!(notes.is_empty(), "{notes:?}");

    // 版本 7 旧路径：路径串为空 → StdPicture 槽；尾部的位图块也保留。
    let mut legacy = 7_u16.to_le_bytes().to_vec();
    push_string(&mut legacy, ""); // 空路径串
    push_entry(&mut legacy, &STDPICTURE_CLASS_ID, 222);
    legacy.extend(0x746c_u16.to_le_bytes());
    legacy.extend(0_u16.to_le_bytes());
    legacy.extend(0_u32.to_le_bytes()); // StdPicture 无图像数据
    for _ in 0..3 {
        push_null(&mut legacy);
    }
    push_null(&mut legacy);
    for _ in 0..9 {
        legacy.extend(0.0_f64.to_le_bytes());
    }
    legacy.extend([0_u8; 8 + 1 + 6]);
    legacy.extend((HALF_PNG.len() as u32).to_le_bytes());
    legacy.extend(HALF_PNG);
    let mut slot_bytes = Vec::new();
    push_entry(&mut slot_bytes, &PICTURE_FILL_SYMBOL_CLASS_ID, 223);
    slot_bytes.extend(legacy);
    let (symbol, _) = project(&parse_slot(&slot_bytes));
    let fill = fill_layer(&symbol);
    assert_eq!(image_bytes(&fill.image).1, HALF_PNG);
    assert_eq!((fill.image_width, fill.image_height), (6.0, 3.0));
}

#[test]
fn picture_fill_reports_path_emf_and_missing_images() {
    // 类型 1 路径引用：不复制外部文件，诊断不含路径原文。
    let mut bytes = 8_u16.to_le_bytes().to_vec();
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_string(&mut bytes, "D:/secret/logo.png");
    bytes.extend(1.0_f64.to_le_bytes());
    bytes.extend(2.0_f64.to_le_bytes());
    for _ in 0..3 {
        push_null(&mut bytes);
    }
    push_null(&mut bytes);
    for _ in 0..9 {
        bytes.extend(0.0_f64.to_le_bytes());
    }
    bytes.extend([0_u8; 8 + 1 + 6]);
    let mut slot_bytes = Vec::new();
    push_entry(&mut slot_bytes, &PICTURE_FILL_SYMBOL_CLASS_ID, 230);
    slot_bytes.extend(bytes);
    let (symbol, notes) = project(&parse_slot(&slot_bytes));
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { class_id }] if *class_id == PICTURE_FILL_SYMBOL_CLASS_ID
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("picture-symbol-path-unconverted"),
        "{}",
        notes[0]
    );
    assert!(!notes[0].contains("secret"), "{}", notes[0]);

    // EMF 字节：魔数识别为 EMF，保留 Unsupported。
    let mut emf = vec![0x01, 0x00, 0x00, 0x00, 0x6c, 0x00, 0x00, 0x00];
    emf.resize(44, 0);
    emf[40..44].copy_from_slice(b" EMF");
    let (symbol, notes) = project(&picture_fill_slot(&FillBody {
        bytes: &emf,
        ..FillBody::default()
    }));
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { class_id }] if *class_id == PICTURE_FILL_SYMBOL_CLASS_ID
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("picture-symbol-format-unsupported"),
        "{}",
        notes[0]
    );

    // 位图块声明 0 字节：没有可写出的图像。
    let (symbol, notes) = project(&picture_fill_slot(&FillBody::default()));
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { .. }]
    ));
    assert!(
        notes[0].starts_with("picture-symbol-unconverted"),
        "{}",
        notes[0]
    );
}

#[test]
fn picture_fill_projects_outline_as_following_line_layer() {
    let (symbol, notes) = project(&picture_fill_slot(&FillBody {
        bytes: &RED_PNG,
        discard: [4.0, 4.0],
        outline: Some(240),
        ..FillBody::default()
    }));
    assert_eq!(symbol.layers.len(), 2, "{symbol:?}");
    assert!(matches!(symbol.layers[0], SymbolLayer::PictureFill(_)));
    let Some(SymbolLayer::Line(outline)) = symbol.layers.get(1) else {
        panic!("第二层应为轮廓线层：{symbol:?}");
    };
    assert_eq!(outline.width, 1.5);
    assert_eq!(symbol_dimension(&symbol), Some(SymbolDimension::Fill));
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn picture_fill_reports_effects_and_invalid_geometry() {
    let (symbol, notes) = project(&picture_fill_slot(&FillBody {
        bytes: &RED_PNG,
        colors: true,
        swap: 1,
        shorts: [0, 0, 5],
        ..FillBody::default()
    }));
    assert!(matches!(symbol.layers[0], SymbolLayer::PictureFill(_)));
    assert_eq!(notes.len(), 2, "{notes:?}");
    assert!(
        notes
            .iter()
            .any(|n| n.starts_with("picture-fill-effect-unconverted")
                && n.contains("颜色槽")
                && n.contains("前景背景交换")
                && n.contains("透明度/亮度/对比度")),
        "{notes:?}"
    );

    let (symbol, notes) = project(&picture_fill_slot(&FillBody {
        bytes: &RED_PNG,
        doubles: [f64::NAN, 0.0, -1.0, f64::INFINITY, 0.0, 0.0, 0.0],
        discard: [4.0, 4.0],
        ..FillBody::default()
    }));
    let fill = fill_layer(&symbol);
    assert_eq!(fill.angle, 0.0);
    assert_eq!((fill.x_scale, fill.y_scale), (1.0, 1.0));
    assert_eq!(fill.x_offset, 0.0);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("picture-fill-geometry-invalid"),
        "{}",
        notes[0]
    );
}

#[test]
fn picture_line_projects_embedded_fill_with_line_scalars() {
    let (symbol, notes) = project(&picture_line_slot(
        &FillBody {
            bytes: &HALF_PNG,
            discard: [6.0, 3.0],
            ..FillBody::default()
        },
        0,
        2.5,
        8.0,
    ));
    assert_eq!(symbol_dimension(&symbol), Some(SymbolDimension::Line));
    let Some(SymbolLayer::PictureLine(line)) = symbol.layers.first() else {
        panic!("应为图片线层：{symbol:?}");
    };
    assert_eq!((line.width, line.offset, line.rotate), (8.0, 2.5, false));
    assert_eq!(image_bytes(&line.fill.image).1, HALF_PNG);
    assert_eq!((line.fill.image_width, line.fill.image_height), (6.0, 3.0));
    assert!(notes.is_empty(), "{notes:?}");

    // Rotate 非零：保留标志并说明，不映射。
    let (_, notes) = project(&picture_line_slot(
        &FillBody {
            bytes: &HALF_PNG,
            discard: [6.0, 3.0],
            ..FillBody::default()
        },
        1,
        0.0,
        8.0,
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("Rotate"), "{}", notes[0]);

    // 内嵌填充槽为空标记：没有图像，保留 Unsupported。
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &PICTURE_LINE_SYMBOL_CLASS_ID, 250);
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(1.0_f64.to_le_bytes());
    push_null(&mut bytes);
    let (symbol, notes) = project(&parse_slot(&bytes));
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { class_id }] if *class_id == PICTURE_LINE_SYMBOL_CLASS_ID
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("picture-symbol-unconverted: PictureLineSymbol"),
        "{}",
        notes[0]
    );
    assert!(notes[0].contains("空标记"), "{}", notes[0]);
}

#[test]
fn picture_line_reports_non_finite_width() {
    let (symbol, notes) = project(&picture_line_slot(
        &FillBody {
            bytes: &HALF_PNG,
            discard: [6.0, 3.0],
            ..FillBody::default()
        },
        0,
        0.0,
        f64::NAN,
    ));
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { .. }]
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("Width"), "{}", notes[0]);
}

#[test]
fn to_qgs_writes_raster_fill_and_raster_line_with_sidecar_images() {
    let (fill_symbol, _) = project(&picture_fill_slot(&FillBody {
        bytes: &HALF_PNG,
        doubles: [45.0, 2.0, 1.5, 1.0, 2.0, 3.0, 0.0],
        discard: [6.0, 3.0],
        ..FillBody::default()
    }));
    let (line_symbol, _) = project(&picture_line_slot(
        &FillBody {
            bytes: &RED_PNG,
            discard: [4.0, 4.0],
            ..FillBody::default()
        },
        0,
        1.0,
        5.0,
    ));
    let output = qgis::to_qgs(
        &map(vec![
            layer("areas", fill_symbol.clone()),
            layer("routes", line_symbol.clone()),
        ]),
        &options(),
        "/out",
    )
    .unwrap();
    let doc = Document::parse(&output.xml).unwrap();
    assert_eq!(symbol_dimension(&fill_symbol), Some(SymbolDimension::Fill));
    assert_eq!(symbol_dimension(&line_symbol), Some(SymbolDimension::Line));

    let fill = properties(&doc, "RasterFill");
    assert_eq!(value(&fill, "imageFile"), "picture_0.png");
    // 图块 = 原始尺寸 × 缩放：6×2 磅、3×1.5 磅。
    assert_mm(value(&fill, "width"), 12.0 * 25.4 / 72.0);
    assert_mm(value(&fill, "height"), 4.5 * 25.4 / 72.0);
    assert_eq!(value(&fill, "width_unit"), "MM");
    assert_eq!(value(&fill, "angle"), "45");
    assert_eq!(value(&fill, "coordinate_mode"), "0");
    assert_mm(
        value(&fill, "offset").split(',').next().unwrap(),
        25.4 / 72.0,
    );
    assert_eq!(value(&fill, "offset_unit"), "MM");
    assert_eq!(value(&fill, "alpha"), "1");

    let line = properties(&doc, "RasterLine");
    assert_eq!(value(&line, "imageFile"), "picture_1.png");
    assert_mm(value(&line, "line_width"), 5.0 * 25.4 / 72.0);
    assert_eq!(value(&line, "line_width_unit"), "MM");
    assert_mm(value(&line, "offset"), 25.4 / 72.0);
    assert_eq!(value(&line, "offset_unit"), "MM");

    assert_eq!(
        output.images,
        vec![
            ("picture_0.png".to_owned(), HALF_PNG.to_vec()),
            ("picture_1.png".to_owned(), RED_PNG.to_vec()),
        ]
    );
    // 分隔间距无法表达：图块仍是缩放后的图片尺寸，并输出诊断。
    let codes: Vec<&str> = output.diagnostics.iter().map(|d| d.code).collect();
    assert!(
        codes.contains(&"picture-fill-separation-unconverted"),
        "{codes:?}"
    );
    assert!(
        !codes.contains(&"style-diagnostic"),
        "子模块诊断码应已登记：{codes:?}"
    );

    // 相同字节的填充层与线层共用同一张侧车图片。
    let (same_fill, _) = project(&picture_fill_slot(&FillBody {
        bytes: &RED_PNG,
        discard: [4.0, 4.0],
        ..FillBody::default()
    }));
    let output = qgis::to_qgs(
        &map(vec![layer("a", same_fill.clone()), layer("b", line_symbol)]),
        &options(),
        "/out",
    )
    .unwrap();
    assert_eq!(output.images.len(), 1, "{:?}", output.images);
    assert_eq!(output.xml.matches("value=\"picture_0.png\"").count(), 2);
}

#[test]
fn write_project_publishes_fill_and_line_images() {
    let temp = tempfile::tempdir().unwrap();
    let (fill_symbol, _) = project(&picture_fill_slot(&FillBody {
        bytes: &HALF_PNG,
        discard: [6.0, 3.0],
        ..FillBody::default()
    }));
    let (line_symbol, _) = project(&picture_line_slot(
        &FillBody {
            bytes: &RED_PNG,
            discard: [4.0, 4.0],
            ..FillBody::default()
        },
        0,
        0.0,
        5.0,
    ));
    let destination = temp.path().join("fill.qgs");
    qgis::write_project(
        &map(vec![
            layer("areas", fill_symbol),
            layer("routes", line_symbol),
        ]),
        &destination,
        &options(),
    )
    .unwrap();
    assert_eq!(
        std::fs::read(temp.path().join("fill_images/picture_0.png")).unwrap(),
        HALF_PNG
    );
    assert_eq!(
        std::fs::read(temp.path().join("fill_images/picture_1.png")).unwrap(),
        RED_PNG
    );
    let text = std::fs::read_to_string(&destination).unwrap();
    assert!(text.contains("value=\"fill_images/picture_0.png\""));
    assert!(text.contains("class=\"RasterFill\""));
    assert!(text.contains("class=\"RasterLine\""));
}

/// QGIS API 读回：RasterFill 与 RasterLine 都从侧车图片加载，面与线都
/// 渲染出非空白像素。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_picture_fills -- --ignored --nocapture"]
fn qgis_api_reads_back_raster_fill_and_raster_line() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let (fill_symbol, _) = project(&picture_fill_slot(&FillBody {
        bytes: &HALF_PNG,
        doubles: [0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        discard: [6.0, 3.0],
        ..FillBody::default()
    }));
    let (line_symbol, _) = project(&picture_line_slot(
        &FillBody {
            bytes: &RED_PNG,
            discard: [4.0, 4.0],
            ..FillBody::default()
        },
        0,
        0.0,
        5.0,
    ));
    let output = qgis::to_qgs(
        &map(vec![
            layer("areas", fill_symbol),
            layer("routes", line_symbol),
        ]),
        &options(),
        "/out",
    )
    .unwrap();
    std::fs::write(temp.path().join("project.qgs"), &output.xml).unwrap();
    for (relative, bytes) in &output.images {
        std::fs::write(temp.path().join(relative), bytes).unwrap();
    }
    std::fs::write(temp.path().join("verify_fills.py"), VERIFY_SCRIPT).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(temp.path().join("verify_fills.py"))
        .arg(temp.path())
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
    println!("{}", String::from_utf8_lossy(&result.stdout));
}

const VERIFY_SCRIPT: &str = r##"import os
import sys
from pathlib import Path

from qgis.core import (
    QgsApplication,
    QgsGeometry,
    QgsMapRendererSequentialJob,
    QgsMapSettings,
    QgsProject,
    QgsVectorLayer,
)
from qgis.PyQt.QtCore import QSize

app = QgsApplication([], False)
app.initQgis()
root = Path(sys.argv[1])


def render(layer, geometry):
    memory = QgsVectorLayer(f"{geometry}?crs=EPSG:4326", "probe", "memory")
    memory.dataProvider().addFeatures([])
    feature = memory.fields()
    from qgis.core import QgsFeature

    feat = QgsFeature(memory.fields())
    feat.setGeometry(
        QgsGeometry.fromWkt(
            "Polygon((1 1, 9 1, 9 9, 1 9, 1 1))"
            if geometry == "Polygon"
            else "LineString(1 1, 9 1, 9 9)"
        )
    )
    memory.dataProvider().addFeature(feat)
    memory.setRenderer(layer.renderer().clone())
    settings = QgsMapSettings()
    settings.setLayers([memory])
    settings.setExtent(memory.extent())
    settings.setOutputSize(QSize(200, 200))
    settings.setOutputDpi(96)
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    image = job.renderedImage()
    return sum(
        1
        for y in range(200)
        for x in range(200)
        if image.pixelColor(x, y).alpha() > 0 and image.pixelColor(x, y).red() > 200
        and image.pixelColor(x, y).green() < 80
    )


project = QgsProject.instance()
assert project.read(str(root / "project.qgs")), project.error()
layers = project.mapLayers()
assert len(layers) == 2, list(layers)
by_name = {layer.name(): layer for layer in layers.values()}

areas = by_name["areas"]
fill = areas.renderer().symbol().symbolLayer(0)
assert fill.layerType() == "RasterFill", fill.layerType()
path = fill.imageFilePath()
if not os.path.isabs(path):
    path = os.path.join(root, path)
assert Path(path).read_bytes() == (root / "picture_0.png").read_bytes(), path
assert abs(fill.width() - 6.0 * 25.4 / 72.0) < 1e-5, fill.width()
assert abs(fill.height() - 3.0 * 25.4 / 72.0) < 1e-5, fill.height()
fill_pixels = render(areas, "Polygon")
assert fill_pixels > 0, fill_pixels
# 8×4 图片铺成 6×3 mm 的图块：面内应有红色也有非红色像素（平铺而非纯色）。
print("RasterFill", path, "red pixels:", fill_pixels)

routes = by_name["routes"]
line = routes.renderer().symbol().symbolLayer(0)
assert line.layerType() == "RasterLine", line.layerType()
path = line.path()
if not os.path.isabs(path):
    path = os.path.join(root, path)
assert Path(path).read_bytes() == (root / "picture_1.png").read_bytes(), path
assert abs(line.width() - 5.0 * 25.4 / 72.0) < 1e-5, line.width()
line_pixels = render(routes, "LineString")
assert line_pixels > 0, line_pixels
print("RasterLine", path, "red pixels:", line_pixels)
sys.stdout.flush()
app.exitQgis()
os._exit(0)
"##;
