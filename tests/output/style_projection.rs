//! 样式投影模块的单元测试：只验证投影自身契约，不代表 MXD 格式已验证。

use mxd2qgz::model::{Color, Renderer, SymbolLayer};
use mxd2qgz::objects::display_color::{
    ColorBody10_1, ColorSlot10_1, RGB_COLOR_CLASS_ID, RgbColorBody10_1,
};
use mxd2qgz::objects::display_symbol::{
    SimpleFillSymbolBody10_1, SimpleLineSymbolBody10_1, SimpleMarkerSymbolPrefix10_1,
    SymbolSlotFull10_1,
};
use mxd2qgz::objects::ole_font::StdFontBody10_1;
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::{
    flatten_legend_classes, font_from_std, project_color, project_label_class, project_renderer,
    project_symbol,
};

fn rgb_color(packed: u32, transparency_wire: u8) -> ColorSlot10_1 {
    ColorSlot10_1::Color {
        class_id: RGB_COLOR_CLASS_ID,
        body: ColorBody10_1::Rgb(Box::new(RgbColorBody10_1 {
            key: 1,
            version_outer: 1,
            version_inner: 1,
            branch_flag: 1,
            doubles: None,
            cmyk_raw: Some(packed),
            trailing_byte: 0,
            complement_byte_raw: transparency_wire,
        })),
    }
}

/// AfCore `String::Write` 布局：字节数（含终止零）+ UTF-16LE + 终止零。
fn string_bytes(text: &str) -> Vec<u8> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut bytes = ((units.len() * 2 + 2) as u32).to_le_bytes().to_vec();
    for unit in units {
        bytes.extend(unit.to_le_bytes());
    }
    bytes.extend(0_u16.to_le_bytes());
    bytes
}

fn push_entry_header(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

fn push_null_marker(bytes: &mut Vec<u8>) {
    bytes.extend_from_slice(&[0_u8; 16]);
}

/// BOLP v6 体：LineLabelPosition 只开 Below 与 OnTop 并开启
/// ProduceCurvedLabels；两个优先级槽为空标记。
fn bolp_body_with_line_position() -> Vec<u8> {
    use mxd2qgz::layers::annotate_props::{
        BASIC_OVERPOSTER_LAYER_PROPS_CLASS_ID, LINE_LABEL_POSITION_CLASS_ID,
    };
    let mut b = Vec::new();
    push_entry_header(&mut b, &BASIC_OVERPOSTER_LAYER_PROPS_CLASS_ID, 69);
    b.extend(6_i16.to_le_bytes());
    for _ in 0..3 {
        b.extend(0_i16.to_le_bytes());
    }
    for value in [0_i32, 3, 1] {
        b.extend(value.to_le_bytes());
    }
    push_entry_header(&mut b, &LINE_LABEL_POSITION_CLASS_ID, 70);
    b.extend(2_i16.to_le_bytes());
    // Above=0、Below=-1、OnTop=-1，其余（Left…Horizontal）全为 0。
    for value in [0_i16, -1, -1, 0, 0, 0, 0, 0, 0, 0, 0] {
        b.extend(value.to_le_bytes());
    }
    b.extend(0.5_f64.to_le_bytes());
    b.extend((-1_i16).to_le_bytes()); // ProduceCurvedLabels
    push_null_marker(&mut b); // 线放置优先级槽
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    push_null_marker(&mut b); // 点放置优先级槽
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0.0_f64.to_le_bytes());
    b.extend(1_i32.to_le_bytes());
    b.extend(string_bytes(""));
    b.extend(0_i16.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b
}

/// 构造 LELP v7 体：放置标量取非默认值；`overposter_slot` 为 BOLP 体
/// （含对象头）或空标记。
fn lelp_body(overposter_slot: &[u8]) -> Vec<u8> {
    let mut b = 7_i16.to_le_bytes().to_vec();
    b.extend(string_bytes("[JZDH]"));
    b.extend((-1_i16).to_le_bytes()); // IsExpressionSimple
    b.extend(2.5_f64.to_le_bytes()); // Offset
    b.extend(1_i32.to_le_bytes()); // LabelWhichFeatures = esriVisibleFeatures
    b.extend((-1_i16).to_le_bytes()); // CreateUnplacedElements
    b.extend(0_i16.to_le_bytes()); // FeatureLinked
    b.extend((-1_i16).to_le_bytes()); // UseOutput
    b.extend(0_i32.to_le_bytes()); // SymbolID
    b.extend(5_000_f64.to_le_bytes()); // AnnotationMinimumScale
    b.extend(25_000_f64.to_le_bytes()); // AnnotationMaximumScale
    b.extend((-1_i16).to_le_bytes()); // DisplayAnnotation
    b.extend(string_bytes("默认"));
    b.extend(string_bytes(""));
    push_null_marker(&mut b); // TextSymbol 槽
    b.extend_from_slice(overposter_slot);
    push_null_marker(&mut b); // 引擎槽
    push_null_marker(&mut b); // 包络槽
    b.extend(0.0_f64.to_le_bytes()); // ScaleRatio
    b.extend(0.0_f64.to_le_bytes()); // ReferenceScale
    b.extend(2_i32.to_le_bytes()); // Units = esriPoints
    b.extend(7_i32.to_le_bytes()); // Priority
    push_null_marker(&mut b); // 容器槽
    b.extend((-1_i16).to_le_bytes()); // AddUnplacedToGraphicsContainer
    b.extend(2_i32.to_le_bytes()); // AnnotationClassID
    b
}

fn parse_lelp(bytes: &[u8]) -> mxd2qgz::layers::annotate_props::LelpBody10_1 {
    use mxd2qgz::layers::annotate_props::read_label_engine_props_body_10_1;
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    let body = read_label_engine_props_body_10_1(&mut reader, 4096, &mut table, 60).unwrap();
    assert_eq!(body.stop, None);
    assert_eq!(reader.remaining(), 0);
    body
}

#[test]
fn label_placement_fields_are_projected_from_lelp_and_bolp() {
    let body = parse_lelp(&lelp_body(&bolp_body_with_line_position()));
    let mut notes = Vec::new();
    let class = project_label_class(&body, &mut notes).expect("LELP 应投影为标注类");
    assert_eq!(class.offset, Some(2.5));
    assert_eq!(class.units, Some(2));
    assert_eq!(
        class.which_features,
        Some(mxd2qgz::model::LabelWhichFeatures::VisibleFeatures)
    );
    assert_eq!(class.priority, Some(7));
    assert_eq!(class.min_scale, Some(5_000.0));
    assert_eq!(class.max_scale, Some(25_000.0));
    let position = class.line_position.expect("BOLP 内应有 LineLabelPosition");
    assert!(position.below && position.on_top);
    assert!(!position.above && !position.in_line && !position.parallel);
    assert_eq!(position.curved, Some(true));
    assert_eq!(position.offset, 0.5);
    assert!(notes.is_empty(), "完整 LELP 体不应产生投影诊断：{notes:?}");
}

#[test]
fn label_class_without_bolp_keeps_line_position_unknown() {
    let mut null_slot = Vec::new();
    push_null_marker(&mut null_slot);
    let body = parse_lelp(&lelp_body(&null_slot));
    let mut notes = Vec::new();
    let class = project_label_class(&body, &mut notes).unwrap();
    assert_eq!(class.line_position, None);
    assert_eq!(class.offset, Some(2.5));
    assert!(notes.is_empty(), "{notes:?}");
}

/// TextSymbol v4 体：颜色槽 #1 为 RGB 颜色（键 80），`mask_style`、
/// `mask_size` 与遮罩符号槽由调用者指定；字体槽为空标记。
fn text_symbol_body(mask_style: i32, mask_size: f64, mask_symbol: &[u8], text_rgb: u32) -> Vec<u8> {
    let mut b = 4_u16.to_le_bytes().to_vec();
    // 颜色槽 #1：RgbColor flag≠0 分支（packed RGB + 透明字节 0 → 不透明）。
    let mut color = Vec::new();
    push_entry_header(&mut color, &RGB_COLOR_CLASS_ID, 80);
    color.extend(1_u16.to_le_bytes());
    color.extend(1_u16.to_le_bytes());
    color.push(1); // flag≠0：packed RGB
    color.extend(text_rgb.to_le_bytes());
    color.push(0); // 透明度 wire 0 → 不透明
    color.push(0);
    b.extend(color);
    // 字段 3..6。
    for value in [-1_i32, 3, 1] {
        b.extend(value.to_le_bytes());
    }
    b.extend([0_u8; 2]);
    for _ in 0..3 {
        b.extend(0_f64.to_le_bytes());
    }
    for value in [13_i32, 0] {
        b.extend(value.to_le_bytes());
    }
    // 颜色槽 #2（ShadowColor）：空标记。
    push_null_marker(&mut b);
    // 字段 8..11。
    for _ in 0..2 {
        b.extend(0_f64.to_le_bytes());
    }
    for _ in 0..2 {
        b.extend(0_i32.to_le_bytes());
    }
    for value in [0_f64, 100.0, 100.0] {
        b.extend(value.to_le_bytes());
    }
    b.push(1);
    b.extend(0_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(90_f64.to_le_bytes());
    b.push(1);
    b.extend(mxd2qgz::objects::element_body::TEXT_SYMBOL_CLASS_ID);
    push_null_marker(&mut b); // ITextBackground
    push_null_marker(&mut b); // ISymbol #1
    b.extend(string_bytes(""));
    b.extend(8_f64.to_le_bytes());
    b.extend(mask_style.to_le_bytes());
    b.extend(mask_size.to_le_bytes());
    b.extend_from_slice(mask_symbol);
    push_null_marker(&mut b); // IFontDisp
    // 版本门尾段：版本 4 读 short、16 字节 CLSID、short。
    b.extend(0_u16.to_le_bytes());
    b.extend([0_u8; 16]);
    b.extend(0_u16.to_le_bytes());
    b
}

/// 简单填充符号遮罩（SimpleFillSymbol v1，空轮廓，填充色为 packed RGB）。
fn fill_mask_symbol(packed: u32) -> Vec<u8> {
    use mxd2qgz::objects::display_symbol::SIMPLE_FILL_SYMBOL_CLASS_ID;
    let mut b = Vec::new();
    push_entry_header(&mut b, &SIMPLE_FILL_SYMBOL_CLASS_ID, 90);
    b.extend(1_u16.to_le_bytes());
    push_null_marker(&mut b); // 轮廓槽
    push_entry_header(&mut b, &RGB_COLOR_CLASS_ID, 91);
    b.extend(1_u16.to_le_bytes());
    b.extend(1_u16.to_le_bytes());
    b.push(1);
    b.extend(packed.to_le_bytes());
    b.push(0);
    b.push(0);
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b
}

/// 未闭合符号类的对象头（体在类标识处停止）。
fn unclosed_mask_symbol() -> Vec<u8> {
    let mut b = Vec::new();
    push_entry_header(&mut b, &[0x61; 16], 90);
    b
}

/// 与 [`parse_lelp`] 相同，但不要求体完整消费：遮罩符号未闭合时 TextSymbol
/// 体会停在槽头，这是第三个测试要构造的状态。
fn parse_lelp_lenient(bytes: &[u8]) -> mxd2qgz::layers::annotate_props::LelpBody10_1 {
    use mxd2qgz::layers::annotate_props::read_label_engine_props_body_10_1;
    let mut reader = Reader::new(bytes);
    let mut table = RefTable10_1::new();
    read_label_engine_props_body_10_1(&mut reader, 4096, &mut table, 60).unwrap()
}

fn lelp_with_text_symbol(text_symbol: &[u8]) -> mxd2qgz::layers::annotate_props::LelpBody10_1 {
    use mxd2qgz::objects::element_body::TEXT_SYMBOL_CLASS_ID;
    let mut slot = Vec::new();
    push_entry_header(&mut slot, &TEXT_SYMBOL_CLASS_ID, 70);
    slot.extend_from_slice(text_symbol);
    parse_lelp_lenient(&lelp_body_with_text_symbol(&slot))
}

/// 与 [`lelp_body`] 相同，但 TextSymbol 槽由调用者给出。
fn lelp_body_with_text_symbol(text_symbol_slot: &[u8]) -> Vec<u8> {
    let mut b = 7_i16.to_le_bytes().to_vec();
    b.extend(string_bytes("[JZDH]"));
    b.extend((-1_i16).to_le_bytes());
    b.extend(2.5_f64.to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i16.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(0_i32.to_le_bytes());
    b.extend(0_f64.to_le_bytes());
    b.extend(0_f64.to_le_bytes());
    b.extend((-1_i16).to_le_bytes());
    b.extend(string_bytes("默认"));
    b.extend(string_bytes(""));
    b.extend_from_slice(text_symbol_slot);
    push_null_marker(&mut b); // BOLP 槽
    push_null_marker(&mut b); // 引擎槽
    push_null_marker(&mut b); // 包络槽
    for _ in 0..2 {
        b.extend(0_f64.to_le_bytes());
    }
    b.extend(2_i32.to_le_bytes());
    b.extend(7_i32.to_le_bytes());
    push_null_marker(&mut b);
    b.extend((-1_i16).to_le_bytes());
    b.extend(2_i32.to_le_bytes());
    b
}

#[test]
fn label_color_and_halo_are_projected_from_text_symbol() {
    // 文字颜色低三字节 R,G,B = 0x12,0x34,0x56；遮罩填充色 0xFF00FF。
    let body = lelp_with_text_symbol(&text_symbol_body(
        1,
        2.0,
        &fill_mask_symbol(0xff_00ff),
        0x0056_3412,
    ));
    let mut notes = Vec::new();
    let class = project_label_class(&body, &mut notes).expect("LELP 应投影为标注类");
    assert_eq!(
        class.color,
        Some(Color::Rgb {
            r: 0x12,
            g: 0x34,
            b: 0x56,
            alpha: 255
        })
    );
    let halo = class.halo.expect("MaskStyle=esriMSHalo 应产出光晕");
    assert_eq!(halo.style, Some(1));
    assert_eq!(halo.size_pt, 2.0);
    assert_eq!(
        halo.color,
        Color::Rgb {
            r: 255,
            g: 0,
            b: 255,
            alpha: 255
        }
    );
    // 合成体的字体槽为空标记，只应产生字体诊断，不应有颜色或遮罩诊断。
    assert!(notes.iter().all(|note| note.contains("字体")), "{notes:?}");
}

#[test]
fn label_mask_style_none_projects_no_halo() {
    let body = lelp_with_text_symbol(&text_symbol_body(
        0,
        2.0,
        &fill_mask_symbol(0xff_00ff),
        0x0056_3412,
    ));
    let mut notes = Vec::new();
    let class = project_label_class(&body, &mut notes).unwrap();
    assert!(class.halo.is_none());
    assert!(class.color.is_some());
    assert!(
        notes.iter().all(|note| note.contains("字体")),
        "esriMSNone 不应产生遮罩诊断：{notes:?}"
    );
}

#[test]
fn label_halo_with_unclosed_mask_symbol_is_skipped_with_note() {
    // 未闭合遮罩符号使 TextSymbol 在槽头停止；三个遮罩访问器均为 None，
    // 不按默认值投影，文字颜色已读过仍保留。
    let body = lelp_with_text_symbol(&text_symbol_body(
        1,
        2.0,
        &unclosed_mask_symbol(),
        0x0056_3412,
    ));
    assert!(
        matches!(
            &body.stop,
            Some(
                mxd2qgz::layers::annotate_props::LelpStop10_1::TextSymbolBody {
                    reason:
                        mxd2qgz::objects::element_body::ElementBodyStop10_1::NestedObjectNotClosed {
                            slot: "ISymbol 符号槽 #2",
                            ..
                        },
                    ..
                }
            )
        ),
        "{:?}",
        body.stop
    );
    let mut notes = Vec::new();
    let class = project_label_class(&body, &mut notes).unwrap();
    assert!(class.halo.is_none());
    assert!(
        notes
            .iter()
            .any(|note| note.contains("字体") || note.contains("符号")),
        "{notes:?}"
    );
    // 体在遮罩字段前停止：颜色槽 #1 在停止点之前，文字颜色仍投影；三个
    // 遮罩访问器均为 None，不按默认值投影光晕。
    assert!(class.color.is_some());
}

#[test]
fn color_rgb_branch_uses_low_three_bytes_and_opacity() {
    let mut notes = Vec::new();
    // 低三字节依次为红、绿、蓝；流内透明字节 0x37 → 不透明度 0xC8。
    // 方向由原生构造（+0x19 初值 0xff）与 Load（0xff − wire）对位确定。
    let color = project_color(&rgb_color(0x0056_3412, 0x37), &mut notes).unwrap();
    assert_eq!(
        color,
        Color::Rgb {
            r: 0x12,
            g: 0x34,
            b: 0x56,
            alpha: 0xC8
        }
    );
    assert!(notes.is_empty());
}

#[test]
fn color_lab_branch_converts_to_srgb() {
    let mut notes = Vec::new();
    let slot = ColorSlot10_1::Color {
        class_id: RGB_COLOR_CLASS_ID,
        body: ColorBody10_1::Rgb(Box::new(RgbColorBody10_1 {
            key: 1,
            version_outer: 1,
            version_inner: 1,
            branch_flag: 0,
            // 样本红色标注的 Lab 值；标准 D65 公式换算为 (255, 43, 6)。
            doubles: Some([
                56.547_017_615_341_026,
                76.899_433_471_346_26,
                68.103_444_271_380_82,
            ]),
            cmyk_raw: None,
            trailing_byte: 1,
            complement_byte_raw: 0,
        })),
    };
    assert_eq!(
        project_color(&slot, &mut notes),
        Some(Color::Rgb {
            r: 255,
            g: 43,
            b: 6,
            alpha: 255
        })
    );
}

#[test]
fn lab_to_srgb_reference_values() {
    use mxd2qgz::style_projection::lab_to_srgb;
    assert_eq!(lab_to_srgb(0.0, 0.0, 0.0), Some([0, 0, 0]));
    assert_eq!(lab_to_srgb(100.0, 0.0, 0.0), Some([255, 255, 255]));
    assert_eq!(lab_to_srgb(50.0, 0.0, 0.0), Some([119, 119, 119]));
    // 同一公式的独立 Python 实现对照值：Lab(50, 40, 60) → rgb(195, 87, 0)。
    let [r, g, b] = lab_to_srgb(50.0, 40.0, 60.0).unwrap();
    assert!((r as i32 - 195).abs() <= 1, "r={r}");
    assert!((g as i32 - 87).abs() <= 1, "g={g}");
    assert!(b == 0, "b={b}");
    assert_eq!(lab_to_srgb(f64::NAN, 0.0, 0.0), None);
}

fn marker() -> SimpleMarkerSymbolPrefix10_1 {
    SimpleMarkerSymbolPrefix10_1 {
        key: 36,
        version: 2,
        color: rgb_color(0x0000_ff00, 0),
        size: Some(6.0),
        int32_a: Some(0),
        int32_b: Some(13),
        int32_c: Some(0),
        doubles: Some([15.0, 1.0, 2.0]),
        byte_flag: Some(1),
        double_ratio: Some(1.5),
        outline_color: Some(rgb_color(0x00ff_0000, 0)),
        rotate_short: Some(-1),
        stop: None,
    }
}

#[test]
fn marker_projection_carries_size_style_offset_and_outline() {
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::SimpleMarkerSymbol(Box::new(marker())),
        &mut notes,
    )
    .unwrap();
    assert!(notes.is_empty());
    let Some(SymbolLayer::Marker(marker)) = symbol.layers.first() else {
        panic!("应为点符号层");
    };
    assert_eq!(marker.size, 6.0);
    assert_eq!(marker.style, 0);
    assert_eq!(marker.angle, 15.0);
    assert_eq!((marker.x_offset, marker.y_offset), (1.0, 2.0));
    assert_eq!(marker.outline_width, Some(1.5));
    assert_eq!(
        marker.outline_color,
        Some(Color::Rgb {
            r: 0,
            g: 0,
            b: 0xff,
            alpha: 255
        })
    );
}

#[test]
fn line_projection_uses_width_and_style() {
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::SimpleLineSymbol(Box::new(SimpleLineSymbolBody10_1 {
            key: 40,
            version: 1,
            color: rgb_color(0x0012_3412, 0),
            width: Some(2.0),
            style: Some(1),
            int32_7c: Some(13),
            int32_74: Some(0),
            stop: None,
        })),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::Line(line)) = symbol.layers.first() else {
        panic!("应为线符号层");
    };
    assert_eq!(line.width, 2.0);
    assert_eq!(line.style, 1);
}

#[test]
fn fill_projection_keeps_outline_line() {
    let mut notes = Vec::new();
    let outline = SymbolSlotFull10_1::SimpleLineSymbol(Box::new(SimpleLineSymbolBody10_1 {
        key: 41,
        version: 1,
        color: rgb_color(0x0000_0000, 0),
        width: Some(0.4),
        style: Some(0),
        int32_7c: Some(13),
        int32_74: Some(0),
        stop: None,
    }));
    let symbol = project_symbol(
        &SymbolSlotFull10_1::SimpleFillSymbol(Box::new(SimpleFillSymbolBody10_1 {
            key: 42,
            version: 1,
            outline,
            color: Some(rgb_color(0x00ff_ff00, 0)),
            style: Some(0),
            int32_74: Some(0),
            int32_7c: Some(13),
            int32_c: Some(0),
            stop: None,
        })),
        &mut notes,
    )
    .unwrap();
    let Some(SymbolLayer::Fill(fill)) = symbol.layers.first() else {
        panic!("应为面符号层");
    };
    assert_eq!(fill.style, 0);
    assert_eq!(fill.outline.as_ref().map(|l| l.width), Some(0.4));
}

#[test]
fn unknown_symbol_class_becomes_unsupported_layer() {
    let mut notes = Vec::new();
    let symbol = project_symbol(
        &SymbolSlotFull10_1::Unsupported {
            class_id: [9; 16],
            key: 7,
        },
        &mut notes,
    )
    .unwrap();
    assert!(matches!(
        symbol.layers.first(),
        Some(SymbolLayer::Unsupported { class_id }) if *class_id == [9; 16]
    ));
    assert!(!notes.is_empty());
}

#[test]
fn class_breaks_projection_requires_matching_symbol_count() {
    let mut notes = Vec::new();
    // 空 LegendGroup → 0 个符号，但有 2 个分级，应拒绝投影并说明原因。
    let result = project_renderer(
        &mxd2qgz::layers::feature_layer::RendererSlot10_1::ClassBreaksRenderer(Box::new(
            mxd2qgz::layers::class_breaks_renderer::ClassBreaksRenderer10_1 {
                key: 1,
                version: 8,
                field: "POP".into(),
                secondary_field: String::new(),
                breaks: vec![10.0, 20.0],
                secondary_breaks: Vec::new(),
                minimum: 0.0,
                legend_group: None,
                legend_item: None,
                legacy_text_before_guid: None,
                optional_guid: None,
                raw_short_after_guid: None,
                number_format: None,
                legacy_number_format_text: None,
                label: None,
                legacy_short_after_label: None,
                raw_shorts: None,
                raw_int32s: None,
                legacy_rotation: None,
                raw_double: None,
                fill_symbol: None,
                raw_int32_after_fill: None,
                raw_double_after_fill: None,
                raw_int32_version_four: None,
                data_exclusion: None,
                rotation: None,
                size: None,
                color_ramp: None,
                symbol: None,
                trailing_short: None,
                stop: None,
            },
        )),
        &mut notes,
    );
    assert!(result.is_none());
    assert!(notes.iter().any(|n| n.contains("数量不一致")));
}

#[test]
fn flatten_legend_classes_skips_null_and_back_references() {
    use mxd2qgz::layers::feature_layer_tail::{
        LegendClassEntry10_1, LegendClassPrefix10_1, LegendGroupPrefix10_1, LegendGroupSlot10_1,
    };
    let class = |key: u32, label: &str| LegendClassPrefix10_1 {
        key,
        version: 2,
        symbol: SymbolSlotFull10_1::Null,
        label: label.into(),
        description: String::new(),
        format: mxd2qgz::layers::feature_layer_tail::LegendClassFormatSlot10_1::Null,
        int32_1c: None,
        stop: None,
    };
    let groups = vec![
        LegendGroupSlot10_1::Null,
        LegendGroupSlot10_1::LegendGroup(Box::new(LegendGroupPrefix10_1 {
            key: 1,
            version: 3,
            heading_short: -1,
            editable_short: Some(-1),
            heading: String::new(),
            class_count: 2,
            classes: vec![
                LegendClassEntry10_1::Null,
                LegendClassEntry10_1::BackReference {
                    class_id: [0; 16],
                    key: 5,
                },
                LegendClassEntry10_1::NewObject(Box::new(class(11, "A"))),
                LegendClassEntry10_1::NewObject(Box::new(class(12, "B"))),
            ],
            trailing_short: Some(0),
            stop: None,
        })),
    ];
    let flat = flatten_legend_classes(&groups);
    assert_eq!(flat.len(), 2);
    assert_eq!(flat[0].label, "A");
    assert_eq!(flat[1].label, "B");
}

#[test]
fn unique_values_projection_resolves_group_and_class_indices() {
    use mxd2qgz::layers::feature_layer::RendererSlot10_1;
    use mxd2qgz::layers::feature_layer_tail::{
        LegendClassEntry10_1, LegendClassPrefix10_1, LegendGroupPrefix10_1, LegendGroupSlot10_1,
    };
    use mxd2qgz::layers::unique_value_renderer::{UniqueValue10_1, UniqueValueRenderer10_1};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let class = |key: u32, label: &str, style: i32| LegendClassPrefix10_1 {
        key,
        version: 2,
        symbol: SymbolSlotFull10_1::SimpleMarkerSymbol(Box::new(SimpleMarkerSymbolPrefix10_1 {
            key: key + 1,
            version: 2,
            color: rgb_color(0x0000_0000, 0),
            size: Some(4.0),
            int32_a: Some(style),
            int32_b: Some(13),
            int32_c: Some(0),
            doubles: Some([0.0; 3]),
            byte_flag: Some(0),
            double_ratio: Some(1.0),
            outline_color: None,
            rotate_short: None,
            stop: None,
        })),
        label: label.into(),
        description: String::new(),
        format: mxd2qgz::layers::feature_layer_tail::LegendClassFormatSlot10_1::Null,
        int32_1c: None,
        stop: None,
    };
    let renderer = UniqueValueRenderer10_1 {
        key: 1,
        version: 3,
        fields: vec![("TYPE".into(), [0; 3])],
        delimiter: ",".into(),
        default_symbol: SymbolSlotFull10_1::Null,
        legend_groups: vec![LegendGroupSlot10_1::LegendGroup(Box::new(
            LegendGroupPrefix10_1 {
                key: 2,
                version: 3,
                heading_short: -1,
                editable_short: Some(-1),
                heading: String::new(),
                class_count: 2,
                classes: vec![
                    LegendClassEntry10_1::NewObject(Box::new(class(10, "住宅", 0))),
                    LegendClassEntry10_1::NewObject(Box::new(class(11, "商业", 1))),
                ],
                trailing_short: Some(0),
                stop: None,
            },
        ))],
        legend_item: Some(ObjectEntry10_1::Null),
        values: vec![
            UniqueValue10_1 {
                value: "R".into(),
                raw_values: [0; 2],
                optional_string: None,
            },
            UniqueValue10_1 {
                value: "C".into(),
                // 第二个值指向同组的第二个图例类。
                raw_values: [0, 1],
                optional_string: None,
            },
        ],
        tail: None,
        stop: None,
    };
    let mut notes = Vec::new();
    let drawing = project_renderer(
        &RendererSlot10_1::UniqueValueRenderer(Box::new(renderer)),
        &mut notes,
    )
    .expect("应投影唯一值渲染器");
    assert!(notes.is_empty(), "{notes:?}");
    let Renderer::UniqueValues {
        fields,
        delimiter,
        classes,
        ..
    } = &drawing.renderer
    else {
        panic!("应为唯一值渲染器");
    };
    assert_eq!(fields, &["TYPE".to_string()]);
    assert_eq!(delimiter, ",");
    assert_eq!(classes.len(), 2);
    assert_eq!(
        (classes[0].value.as_str(), classes[0].label.as_str()),
        ("R", "住宅")
    );
    assert_eq!(
        (classes[1].value.as_str(), classes[1].label.as_str()),
        ("C", "商业")
    );
    // 第一个值取 group[0].class[0]，第二个值取 group[0].class[1]。
    let Some(SymbolLayer::Marker(first)) = classes[0].symbol.layers.first() else {
        panic!("第一类应为点符号");
    };
    assert_eq!(first.style, 0);
}

#[test]
fn unique_values_projection_resolves_alias_to_target_class() {
    use mxd2qgz::layers::feature_layer::RendererSlot10_1;
    use mxd2qgz::layers::feature_layer_tail::{
        LegendClassEntry10_1, LegendClassPrefix10_1, LegendGroupPrefix10_1, LegendGroupSlot10_1,
    };
    use mxd2qgz::layers::unique_value_renderer::{UniqueValue10_1, UniqueValueRenderer10_1};

    let class = |key: u32, label: &str| LegendClassPrefix10_1 {
        key,
        version: 2,
        symbol: SymbolSlotFull10_1::SimpleMarkerSymbol(Box::new(SimpleMarkerSymbolPrefix10_1 {
            key: key + 1,
            version: 2,
            color: rgb_color(0x0000_0000, 0),
            size: Some(4.0),
            int32_a: Some(0),
            int32_b: Some(13),
            int32_c: Some(0),
            doubles: Some([0.0; 3]),
            byte_flag: Some(0),
            double_ratio: Some(1.0),
            outline_color: None,
            rotate_short: None,
            stop: None,
        })),
        label: label.into(),
        description: String::new(),
        format: mxd2qgz::layers::feature_layer_tail::LegendClassFormatSlot10_1::Null,
        int32_1c: None,
        stop: None,
    };
    let renderer = UniqueValueRenderer10_1 {
        key: 1,
        version: 3,
        fields: vec![("TYPE".into(), [0; 3])],
        delimiter: ",".into(),
        default_symbol: SymbolSlotFull10_1::Null,
        legend_groups: vec![LegendGroupSlot10_1::LegendGroup(Box::new(
            LegendGroupPrefix10_1 {
                key: 2,
                version: 3,
                heading_short: -1,
                editable_short: Some(-1),
                heading: String::new(),
                class_count: 1,
                classes: vec![LegendClassEntry10_1::NewObject(Box::new(class(
                    10,
                    "Lake; Ocean",
                )))],
                trailing_short: Some(0),
                stop: None,
            },
        ))],
        legend_item: None,
        values: vec![
            // 别名可以排在目标之前，输出时仍跟在已投影的常规分类之后。
            UniqueValue10_1 {
                value: "Sea".into(),
                raw_values: [u32::MAX, u32::MAX],
                optional_string: Some("Lake".into()),
            },
            UniqueValue10_1 {
                value: "Lake".into(),
                raw_values: [0, 0],
                optional_string: None,
            },
            // 别名值：目标为 Lake，共享其图例类（10.1 介质实档形态）。
            UniqueValue10_1 {
                value: "Ocean".into(),
                raw_values: [u32::MAX, u32::MAX],
                optional_string: Some("Lake".into()),
            },
        ],
        tail: None,
        stop: None,
    };
    let mut notes = Vec::new();
    let drawing = project_renderer(
        &RendererSlot10_1::UniqueValueRenderer(Box::new(renderer)),
        &mut notes,
    )
    .expect("应投影唯一值渲染器");
    assert!(notes.is_empty(), "{notes:?}");
    let Renderer::UniqueValues { classes, .. } = &drawing.renderer else {
        panic!("应为唯一值渲染器");
    };
    assert_eq!(classes.len(), 3);
    assert_eq!(classes[0].value, "Lake");
    assert_eq!(classes[1].value, "Sea");
    assert_eq!(classes[2].value, "Ocean");
    assert_eq!(classes[0].label, "Lake; Ocean");
    for alias in &classes[1..] {
        assert_eq!(alias.label, classes[0].label);
        assert_eq!(alias.symbol, classes[0].symbol);
    }
}

#[test]
fn font_projection_decodes_utf8_name_and_point_size() {
    let font = StdFontBody10_1 {
        version: 1,
        charset: Some(0),
        flags: 0b0000_0110,
        weight: 700,
        size_cy_lo: 120_000,
        name_bytes: b"Arial".to_vec(),
    };
    let projected = font_from_std(&font);
    assert_eq!(projected.name.as_deref(), Some("Arial"));
    assert_eq!(projected.charset, 0);
    assert_eq!(projected.weight, 700);
    assert_eq!(projected.size_pt, 12.0);
    // bit1 斜体、bit2 下划线 → 模型 bit0/1。
    assert_eq!(projected.style_bits, 0b011);
}

#[test]
fn font_projection_keeps_non_utf8_name_unknown() {
    // GBK「宋体」字节，不能当作 UTF-8 解码。
    let font = StdFontBody10_1 {
        version: 1,
        charset: Some(134),
        flags: 0,
        weight: 400,
        size_cy_lo: 160_000,
        name_bytes: vec![0xcb, 0xce, 0xcc, 0xe5],
    };
    let projected = font_from_std(&font);
    assert_eq!(projected.name, None);
    assert_eq!(projected.charset, 134);
    assert_eq!(projected.size_pt, 16.0);
}

#[test]
fn null_renderer_slot_does_not_project() {
    let mut notes = Vec::new();
    assert!(
        project_renderer(
            &mxd2qgz::layers::feature_layer::RendererSlot10_1::Null,
            &mut notes
        )
        .is_none()
    );
    assert!(notes.is_empty());
    // 单一符号的空 ISymbol 槽同样不投影。
    assert!(project_symbol(&SymbolSlotFull10_1::Null, &mut notes).is_none());
}
