//! 多层与字体标记符号的投影测试：合成流经真实解析器读出后再投影，
//! 固定「读取器 → 投影」的衔接契约。不代表 MXD 格式或 ArcMap 显示已验证。

use mxd2qgz::model::{Color, PictureFormat, PictureImage, SymbolLayer};
use mxd2qgz::model::{LayerNode, Renderer};
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::{
    CHARACTER_MARKER_SYMBOL_CLASS_ID, MULTI_LAYER_MARKER_SYMBOL_CLASS_ID,
    PICTURE_LINE_SYMBOL_CLASS_ID, PICTURE_MARKER_SYMBOL_CLASS_ID, PictureMarkerSymbolBody10_1,
    SIMPLE_LINE_SYMBOL_CLASS_ID, SIMPLE_MARKER_SYMBOL_CLASS_ID, SymbolSlotFull10_1,
    read_character_marker_symbol_body_10_1, read_multi_layer_fill_symbol_body_10_1,
    read_multi_layer_line_symbol_body_10_1, read_picture_marker_symbol_body_10_1,
    read_symbol_slot_full_10_1,
};
use mxd2qgz::objects::ole_font::{STDFONT_CLASS_ID, STDPICTURE_CLASS_ID};
use mxd2qgz::objects::picture_fill_symbol::{
    PictureFillImage10_1, PictureFillSymbolBody10_1, PictureFillSymbolSlot10_1,
};
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::project_symbol;
use std::io::Read;

const DEPTH: usize = mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH;

fn push_null(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

fn push_entry(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

fn push_string(bytes: &mut Vec<u8>, text: &str) {
    let raw: Vec<u8> = text.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    bytes.extend(((raw.len() + 2) as u32).to_le_bytes());
    bytes.extend_from_slice(&raw);
    bytes.extend_from_slice(&[0, 0]);
}

/// RgbColor 体（版本 1/1，flag≠0 的 packed 分支）。
fn rgb_color_body(packed: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    bytes
}

/// SimpleMarkerSymbol 体（版本 1）：主色 packed、Size、Style、Angle、X、Y。
fn simple_marker_body(packed: u32, size: f64, style: i32) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    push_entry(bytes.as_mut(), &RGB_COLOR_CLASS_ID, 900);
    bytes.extend(rgb_color_body(packed));
    bytes.extend(size.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    for value in [0.0_f64; 3] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(0);
    bytes.extend(0.0_f64.to_le_bytes());
    push_null(&mut bytes);
    bytes
}

/// SimpleLineSymbol 体（版本 1）：颜色、宽、样式。
fn simple_line_body(color_key: u32, packed: u32, width: f64, style: i32) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, color_key);
    bytes.extend(rgb_color_body(packed));
    bytes.extend(width.to_le_bytes());
    bytes.extend(style.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// 带对象头的符号槽；`allow_tail` 为真时允许读取器在停止点后留有未消费字节。
fn parse_slot(bytes: &[u8], allow_tail: bool) -> SymbolSlotFull10_1 {
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 64 * 1024, &mut table, DEPTH).unwrap();
    if !allow_tail {
        assert_eq!(reader.position(), bytes.len(), "合成流应被完整消费");
    }
    slot
}

/// 带对象头的 MultiLayerMarkerSymbol 槽：三个成员层依次为带颜色的
/// SimpleMarker（键 36）、未知类（键 37）与 SimpleLine（键 38）。
fn multi_layer_marker_slot() -> SymbolSlotFull10_1 {
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &MULTI_LAYER_MARKER_SYMBOL_CLASS_ID, 70);
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    for value in [1.0_f64, 2.0, 3.0, 4.0] {
        bytes.extend(value.to_le_bytes());
    }
    push_null(&mut bytes); // IColor
    bytes.extend(5_i32.to_le_bytes());
    bytes.extend(6.0_f64.to_le_bytes());
    push_null(&mut bytes); // ISymbol
    bytes.extend(3_i32.to_le_bytes()); // 层数
    push_entry(&mut bytes, &SIMPLE_MARKER_SYMBOL_CLASS_ID, 36);
    bytes.extend(simple_marker_body(0x0000_ff00, 6.0, 1));
    push_entry(&mut bytes, &[0xb1; 16], 37);
    bytes.extend([0_u8; 8]);
    push_entry(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, 38);
    bytes.extend(simple_line_body(910, 0x0000_ff00, 2.0, 1));
    bytes.extend(1_i32.to_le_bytes()); // ints_a8
    bytes.extend(2_i32.to_le_bytes()); // ints_94
    push_null(&mut bytes); // IMarkerBackground
    push_string(&mut bytes, "T");
    parse_slot(&bytes, true)
}

#[test]
fn multi_layer_marker_projects_members_in_source_order() {
    // 未知成员层会让体在该层处停止：已解析的前层保留，其后成员未解析。
    let mut notes = Vec::new();
    let symbol = project_symbol(&multi_layer_marker_slot(), &mut notes).unwrap();
    assert_eq!(symbol.layers.len(), 2, "{symbol:?}");
    let Some(SymbolLayer::Marker(marker)) = symbol.layers.first() else {
        panic!("首层应为点符号层：{symbol:?}");
    };
    assert_eq!(marker.style, 1);
    assert_eq!(marker.size, 6.0);
    assert!(
        matches!(
            symbol.layers[1],
            SymbolLayer::Unsupported { class_id } if class_id == [0xb1; 16]
        ),
        "{symbol:?}"
    );
    assert!(
        notes
            .iter()
            .any(|note| note.contains("MultiLayerMarkerSymbol 声明 3 层")),
        "{notes:?}"
    );
}

#[test]
fn multi_layer_line_projects_all_members_when_complete() {
    // 每个新对象使用唯一键：重复键会被读取器按回引处理。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    push_entry(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, 22);
    bytes.extend(simple_line_body(910, 0x00ff_0000, 4.0, 1));
    push_entry(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, 23);
    bytes.extend(simple_line_body(911, 0x0000_ff00, 2.0, 0));
    // 两个 int 数组与串数组均为每层一项。
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_string(&mut bytes, "a");
    push_string(&mut bytes, "b");
    let mut reader = Reader::new(&bytes);
    let body = read_multi_layer_line_symbol_body_10_1(
        &mut reader,
        4096,
        &mut RefTable10_1::new(),
        60,
        DEPTH,
    )
    .unwrap();
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::MultiLayerLineSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    assert_eq!(symbol.layers.len(), 2, "{symbol:?}");
    assert!(
        symbol
            .layers
            .iter()
            .all(|layer| matches!(layer, SymbolLayer::Line(_)))
    );
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn multi_layer_fill_keeps_unsupported_member_without_skipping() {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_null(&mut bytes); // IColor
    bytes.extend(2_i32.to_le_bytes());
    push_entry(&mut bytes, &[0xc2; 16], 51);
    bytes.extend([0_u8; 8]);
    let mut reader = Reader::new(&bytes);
    let body = read_multi_layer_fill_symbol_body_10_1(
        &mut reader,
        4096,
        &mut RefTable10_1::new(),
        50,
        DEPTH,
    )
    .unwrap();
    assert!(body.stop.is_some());
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::MultiLayerFillSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    assert_eq!(symbol.layers.len(), 1, "{symbol:?}");
    assert!(matches!(
        &symbol.layers[0],
        SymbolLayer::Unsupported { class_id } if *class_id == [0xc2; 16]
    ));
}

/// CharacterMarkerSymbol 体（版本 4）：颜色、CharacterIndex、六个 double、
/// 字体描述符与 v>3 重写 StdFont 槽（`std_font_name` 为 `None` 时写空标记）。
fn character_marker_bytes(name: &str, std_font_name: Option<&[u8]>) -> Vec<u8> {
    let mut bytes = 4_u16.to_le_bytes().to_vec();
    push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 80);
    bytes.extend(rgb_color_body(0x00ff_0000));
    bytes.extend(65_i32.to_le_bytes()); // CharacterIndex
    for value in [30.0_f64, 12.0, 1.0, -2.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(13_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i16.to_le_bytes());
    push_string(&mut bytes, name);
    for value in [0_i32, 0, 0, 0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(400_i16.to_le_bytes());
    bytes.extend(0_i16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(120_000_i32.to_le_bytes());
    if let Some(std_font_name) = std_font_name {
        push_entry(&mut bytes, &STDFONT_CLASS_ID, 77);
        bytes.push(1); // StdFont 版本
        bytes.extend(0_u16.to_le_bytes()); // charset
        bytes.push(0); // flags
        bytes.extend(700_u16.to_le_bytes()); // weight
        bytes.extend(140_000_i32.to_le_bytes()); // 字号 CY 低 32 位
        bytes.push(std_font_name.len() as u8);
        bytes.extend(std_font_name);
    } else {
        push_null(&mut bytes);
    }
    bytes
}

fn character_marker_body(
    bytes: &[u8],
) -> mxd2qgz::objects::display_symbol::CharacterMarkerSymbolBody10_1 {
    let mut reader = Reader::new(bytes);
    read_character_marker_symbol_body_10_1(&mut reader, 4096, &mut RefTable10_1::new(), 75).unwrap()
}

#[test]
fn character_marker_projects_font_marker_from_descriptor() {
    let body = character_marker_body(&character_marker_bytes("Arial", None));
    assert_eq!(body.stop, None);
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::CharacterMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::FontMarker(marker)) = symbol.layers.first() else {
        panic!("应为字体标记层：{symbol:?}");
    };
    assert_eq!(marker.character_index, 65);
    assert_eq!(marker.size_pt, 12.0);
    assert_eq!(marker.angle, 30.0);
    assert_eq!((marker.x_offset, marker.y_offset), (1.0, -2.0));
    assert_eq!(
        marker.color,
        Color::Rgb {
            r: 0,
            g: 0,
            b: 0xff,
            alpha: 255
        }
    );
    assert_eq!(marker.font.name.as_deref(), Some("Arial"));
    assert_eq!(marker.font.weight, 400);
    assert_eq!(marker.font.size_pt, 12.0);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn character_marker_prefers_v5_stdfont_slot() {
    let body = character_marker_body(&character_marker_bytes(
        "描述符字体",
        Some(b"Times New Roman"),
    ));
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::CharacterMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::FontMarker(marker)) = symbol.layers.first() else {
        panic!("应为字体标记层：{symbol:?}");
    };
    assert_eq!(marker.font.name.as_deref(), Some("Times New Roman"));
    assert_eq!(marker.font.weight, 700);
    // 字号采用符号 Size（12 pt），不采用 StdFont 的 14 pt，并给出说明。
    assert_eq!(marker.size_pt, 12.0);
    assert!(
        notes
            .iter()
            .any(|note| note.contains("字体字号 14 磅与符号 Size 12 磅不一致"))
    );
}

#[test]
fn character_marker_with_undecodable_font_name_stays_unsupported() {
    // 描述符字体名为空：QGIS 4.4 省略 `font` 时默认族为 Dingbats（符号字体），
    // 不写该层。
    let body = character_marker_body(&character_marker_bytes("", None));
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::CharacterMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { class_id }] if *class_id == CHARACTER_MARKER_SYMBOL_CLASS_ID
    ));
    assert!(
        notes
            .iter()
            .any(|note| note.contains("字体名不可解码或为空"))
    );
}

#[test]
fn character_marker_stopped_body_is_unsupported() {
    let mut bytes = 4_u16.to_le_bytes().to_vec();
    push_entry(&mut bytes, &[0x99; 16], 80); // 未知颜色类
    bytes.extend([0_u8; 16]);
    let body = character_marker_body(&bytes);
    assert!(body.stop.is_some());
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::CharacterMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { .. }]
    ));
    assert!(notes.iter().any(|note| note.contains("未完整消费")));
}

/// 版本 9 图像类型 2 的 PictureMarkerSymbol 体：内嵌块 + 默认的三个空颜色
/// 槽与几何属性（Angle、Size、XOffset、YOffset、XScale、YScale）。
fn picture_marker_v9_blob_body(image: &[u8]) -> PictureMarkerSymbolBody10_1 {
    let mut bytes = 9_u16.to_le_bytes().to_vec();
    bytes.extend(2_i32.to_le_bytes()); // 图像类型 2
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend((image.len() as i32).to_le_bytes());
    bytes.extend(image);
    for _ in 0..3 {
        push_null(&mut bytes); // IColor ×3
    }
    for value in [30.0_f64, 12.0, 1.0, -2.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0_i16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(0_i16.to_le_bytes());
    }
    let mut reader = Reader::new(&bytes);
    let body =
        read_picture_marker_symbol_body_10_1(&mut reader, 4096, &mut RefTable10_1::new(), 90)
            .unwrap();
    assert_eq!(body.stop, None);
    body
}

#[test]
fn picture_marker_projects_png_blob_to_picture_layer() {
    // PNG 魔数开头的内嵌块：按魔数识别为 PNG，投影为图片标记层。
    let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0];
    let body = picture_marker_v9_blob_body(&png);
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::Picture(picture)) = symbol.layers.first() else {
        panic!("应为图片标记层：{symbol:?}");
    };
    assert_eq!(
        picture.image,
        PictureImage::Bytes {
            format: PictureFormat::Png,
            data: png.to_vec()
        }
    );
    assert_eq!(picture.size, 12.0);
    assert_eq!(picture.angle, 30.0);
    assert_eq!((picture.x_offset, picture.y_offset), (1.0, -2.0));
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn picture_marker_sniffs_jpeg_and_bmp_blobs() {
    for (bytes, format) in [
        ([0xff, 0xd8, 0xff, 0xe0, 0, 0, 0, 0], PictureFormat::Jpeg),
        ([b'B', b'M', 0x3a, 0, 0, 0, 0, 0], PictureFormat::Bmp),
    ] {
        let body = picture_marker_v9_blob_body(&bytes);
        let mut notes = Vec::new();
        let symbol = project_symbol(
            &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
            &mut notes,
        )
        .unwrap();
        let Some(SymbolLayer::Picture(picture)) = symbol.layers.first() else {
            panic!("应为图片标记层：{symbol:?}");
        };
        assert_eq!(
            picture.image,
            PictureImage::Bytes {
                format,
                data: bytes.to_vec()
            }
        );
        assert!(notes.is_empty(), "{notes:?}");
    }
}

#[test]
fn picture_marker_reports_emf_wmf_and_unknown_blobs_as_unsupported() {
    // EMF：`01 00 00 00` 头且偏移 40 处为 " EMF"。
    let mut emf = vec![0x01, 0x00, 0x00, 0x00, 0x6c, 0x00, 0x00, 0x00];
    emf.resize(44, 0);
    emf[40..44].copy_from_slice(b" EMF");
    // WMF（placeable 头）与未识别字节。
    let wmf = [0xd7, 0xcd, 0xc6, 0x9a, 0, 0, 0, 0];
    let unknown = [0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07];
    for (bytes, label) in [
        (emf, "EMF"),
        (wmf.to_vec(), "WMF（placeable 头）"),
        (unknown.to_vec(), "未识别"),
    ] {
        let body = picture_marker_v9_blob_body(&bytes);
        let mut notes = Vec::new();
        let symbol = project_symbol(
            &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
            &mut notes,
        )
        .unwrap();
        assert!(
            matches!(
                &symbol.layers[..],
                [SymbolLayer::Unsupported { class_id }]
                    if *class_id == PICTURE_MARKER_SYMBOL_CLASS_ID
            ),
            "{symbol:?}"
        );
        assert_eq!(notes.len(), 1, "{notes:?}");
        assert!(
            notes[0].starts_with("picture-symbol-format-unsupported: "),
            "{}",
            notes[0]
        );
        assert!(
            notes[0].contains(&format!("魔数识别为 {label}")),
            "{}",
            notes[0]
        );
    }
}

#[test]
fn picture_marker_projects_std_picture_slot() {
    // 版本 9 图像类型 3：StdPicture 对象（魔数 0x746c + 第二字 + 长度 + 数据）。
    let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0];
    let mut bytes = 9_u16.to_le_bytes().to_vec();
    bytes.extend(3_i32.to_le_bytes()); // 图像类型 3
    bytes.extend(0_i32.to_le_bytes());
    push_entry(&mut bytes, &STDPICTURE_CLASS_ID, 95);
    bytes.extend(0x746c_u16.to_le_bytes()); // StdPicture 魔数
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend((png.len() as u32).to_le_bytes());
    bytes.extend(png);
    for _ in 0..3 {
        push_null(&mut bytes);
    }
    for value in [0.0_f64, 8.0, 0.0, 0.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0_i16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(0_i16.to_le_bytes());
    }
    let mut reader = Reader::new(&bytes);
    let body =
        read_picture_marker_symbol_body_10_1(&mut reader, 4096, &mut RefTable10_1::new(), 90)
            .unwrap();
    assert_eq!(body.stop, None);
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::Picture(picture)) = symbol.layers.first() else {
        panic!("应为图片标记层：{symbol:?}");
    };
    assert_eq!(
        picture.image,
        PictureImage::Bytes {
            format: PictureFormat::Png,
            data: png.to_vec()
        }
    );
    assert_eq!(picture.size, 8.0);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn picture_marker_path_reference_stays_unsupported_without_copying() {
    // 版本 9 图像类型 1：路径引用。路径语义未取证，不复制外部文件。
    let mut bytes = 9_u16.to_le_bytes().to_vec();
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_string(&mut bytes, "C:/secret/base.png");
    bytes.extend(0.0_f64.to_le_bytes());
    for _ in 0..3 {
        push_null(&mut bytes);
    }
    for value in [0.0_f64, 12.0, 0.0, 0.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0_i16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(0_i16.to_le_bytes());
    }
    let mut reader = Reader::new(&bytes);
    let body =
        read_picture_marker_symbol_body_10_1(&mut reader, 4096, &mut RefTable10_1::new(), 90)
            .unwrap();
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { class_id }] if *class_id == PICTURE_MARKER_SYMBOL_CLASS_ID
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("picture-symbol-path-unconverted: "),
        "{}",
        notes[0]
    );
    // 诊断不输出路径原文。
    assert!(!notes[0].contains("secret"), "{}", notes[0]);
}

/// 版本 ≤8 的共享尾段：颜色槽 ×3、六个 double、两个 int32、byte、short 与
/// （版本 >4 时）三个 short。`with_shorts` 对应版本 >4。
fn push_legacy_tail(bytes: &mut Vec<u8>, with_shorts: bool) {
    for _ in 0..3 {
        push_null(bytes);
    }
    for value in [45.0_f64, 10.0, 0.0, 0.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(0_i16.to_le_bytes());
    if with_shorts {
        for _ in 0..3 {
            bytes.extend(0_i16.to_le_bytes());
        }
    }
}

#[test]
fn legacy_v8_blob_projects_to_picture_layer() {
    // 版本 8：空路径串 → 第二个 IPicture 槽（空）→ 尾段 → 内嵌块。
    let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0];
    let mut bytes = 8_u16.to_le_bytes().to_vec();
    push_string(&mut bytes, "");
    push_null(&mut bytes);
    push_legacy_tail(&mut bytes, true);
    bytes.extend((png.len() as i32).to_le_bytes());
    bytes.extend(png);
    let mut reader = Reader::new(&bytes);
    let body =
        read_picture_marker_symbol_body_10_1(&mut reader, 4096, &mut RefTable10_1::new(), 90)
            .unwrap();
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), bytes.len());
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::Picture(picture)) = symbol.layers.first() else {
        panic!("应为图片标记层：{symbol:?}");
    };
    assert_eq!(
        picture.image,
        PictureImage::Bytes {
            format: PictureFormat::Png,
            data: png.to_vec()
        }
    );
    assert_eq!(picture.angle, 45.0);
    assert_eq!(picture.size, 10.0);
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn legacy_v3_first_picture_slot_projects_and_path_stays_unsupported() {
    let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0];
    // 版本 3：两个 IPicture 槽；只有第一个含数据。
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    push_entry(&mut bytes, &STDPICTURE_CLASS_ID, 96);
    bytes.extend(0x746c_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend((png.len() as u32).to_le_bytes());
    bytes.extend(png);
    push_null(&mut bytes);
    push_legacy_tail(&mut bytes, false);
    let mut reader = Reader::new(&bytes);
    let body =
        read_picture_marker_symbol_body_10_1(&mut reader, 4096, &mut RefTable10_1::new(), 90)
            .unwrap();
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), bytes.len());
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    assert!(matches!(&symbol.layers[..], [SymbolLayer::Picture(_)]));

    // 版本 7 的非空路径串：只诊断，不复制外部文件。
    let mut bytes = 7_u16.to_le_bytes().to_vec();
    push_string(&mut bytes, "D:/maps/logo.bmp");
    bytes.extend(0.0_f64.to_le_bytes());
    push_legacy_tail(&mut bytes, true);
    let mut reader = Reader::new(&bytes);
    let body =
        read_picture_marker_symbol_body_10_1(&mut reader, 4096, &mut RefTable10_1::new(), 90)
            .unwrap();
    assert_eq!(body.stop, None);
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(body)),
        &mut notes,
    )
    .unwrap();
    assert!(matches!(
        &symbol.layers[..],
        [SymbolLayer::Unsupported { class_id }] if *class_id == PICTURE_MARKER_SYMBOL_CLASS_ID
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("picture-symbol-path-unconverted: "),
        "{}",
        notes[0]
    );
    assert!(!notes[0].contains("logo"), "{}", notes[0]);
}

#[test]
fn sample_contains_no_multi_layer_or_font_marker_symbols() {
    // 参考样本只有单层 SimpleMarker/SimpleFill：既不产生 FontMarker，也不
    // 产生多层或图片符号的投影说明。这是样本现状的记录，不是格式验证。
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    if !path.exists() {
        return;
    }
    let mut maps = Vec::new();
    cfb::open(&path)
        .expect("打开 OLE 复合文档")
        .open_stream("/Maps")
        .expect("打开 /Maps 流")
        .read_to_end(&mut maps)
        .expect("读取 /Maps");
    let report = mxd2qgz::maps::mxd_maps::parse_maps_10_1_with_limits(&maps, 64, 16 * 1024 * 1024)
        .expect("解析 /Maps");
    let mut drawings = 0;
    for frame in &report.map.frames {
        for node in &frame.children {
            let LayerNode::Layer(layer) = node else {
                continue;
            };
            let Some(drawing) = &layer.drawing else {
                continue;
            };
            drawings += 1;
            for note in &drawing.notes {
                assert!(
                    !note.reason.contains("MultiLayer")
                        && !note.reason.contains("CharacterMarker")
                        && !note.reason.contains("picture-symbol-unconverted"),
                    "{:?}: {:?}",
                    layer.name,
                    note.reason
                );
            }
            let Renderer::SingleSymbol { symbol } = &drawing.renderer else {
                panic!("样本矢量图层应为单一符号，实际 {:?}", drawing.renderer);
            };
            assert_eq!(symbol.layers.len(), 1, "{:?}", layer.name);
            assert!(
                !matches!(symbol.layers[0], SymbolLayer::FontMarker(_)),
                "{:?}",
                layer.name
            );
        }
    }
    assert!(drawings >= 3, "样本应至少有 3 个带绘制描述的图层");
}

#[test]
fn picture_line_without_fill_slot_reports_unconverted() {
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureLineSymbol(Box::new(
            mxd2qgz::objects::display_symbol::PictureLineSymbolBody10_1 {
                key: 91,
                version: 1,
                byte_30: 0,
                double_2c: 0.0,
                double_24: 1.0,
                picture_fill_symbol: Some(PictureFillSymbolSlot10_1::Null),
                stop: None,
            },
        )),
        &mut notes,
    )
    .unwrap();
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

/// 内嵌块只有魔数、读不出像素尺寸时：图像仍投影为图片填充层，尺寸按
/// 0 保留并说明（写出层再给出 `picture-fill-size-invalid`）。
#[test]
fn picture_fill_with_unreadable_size_projects_with_note() {
    let mut notes = Vec::new();
    // PNG 魔数后没有 IHDR：格式可识别，但读不出像素尺寸。
    let mut header_only = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    header_only.extend([0_u8; 8]);
    let symbol = project_symbol(
        &SymbolSlotFull10_1::PictureFillSymbol(Box::new(PictureFillSymbolBody10_1 {
            key: 92,
            version: 8,
            image_type: 2,
            raw_int32: 0,
            image: PictureFillImage10_1::Blob(Some(header_only.clone())),
            legacy_bitmap: None,
            colors: [None, None, None],
            outline: None,
            doubles: [
                0.0_f64.to_bits(),
                1.0_f64.to_bits(),
                1.0_f64.to_bits(),
                0,
                0,
                0,
                0,
            ],
            discard_doubles: [0; 2],
            tail_int32s: [0; 2],
            tail_byte: 0,
            tail_shorts: [0; 3],
            stop: None,
        })),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::PictureFill(fill)) = symbol.layers.first() else {
        panic!("应为图片填充层：{symbol:?}");
    };
    assert_eq!(
        fill.image,
        PictureImage::Bytes {
            format: PictureFormat::Png,
            data: header_only,
        }
    );
    assert_eq!((fill.image_width, fill.image_height), (0.0, 0.0));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(
        notes[0].starts_with("picture-fill-size-unavailable: PictureFillSymbol"),
        "{}",
        notes[0]
    );
}
