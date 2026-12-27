//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn full_dispatcher_resolves_new_classes_and_stops_unknown() {
    // 全闭合入口直接分派 GradientFillSymbol（对象条目头 + 体版本 + 体）。
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &GRADIENT_FILL_SYMBOL_CLASS_ID, 985);
    bytes.extend(1_u16.to_le_bytes());
    push_null(&mut bytes);
    push_null(&mut bytes);
    push_null(&mut bytes);
    bytes.extend(0.0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0.0_f64.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(0_i32.to_le_bytes());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_symbol_slot_full_10_1(
        &mut reader,
        1024,
        &mut RefTable10_1::new(),
        MAX_SYMBOL_NESTING_DEPTH,
    )
    .unwrap();
    assert!(matches!(slot, SymbolSlotFull10_1::GradientFillSymbol(_)));
    assert_eq!(reader.position(), bytes.len());

    // 未知类回退 + Unsupported。
    let unknown = [0xcc_u8; 16];
    let mut bytes = Vec::new();
    push_entry(&mut bytes, &unknown, 980);
    bytes.extend([0x22_u8; 4]);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    match read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, MAX_SYMBOL_NESTING_DEPTH)
        .unwrap()
    {
        SymbolSlotFull10_1::Unsupported { class_id, key } => {
            assert_eq!(class_id, unknown);
            assert_eq!(key, 980);
        }
        other => panic!("期望 Unsupported，得到 {other:?}"),
    }
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

#[test]
fn full_dispatcher_nests_template_and_line_decoration() {
    // Template 体（无嵌套对象）与 LineDecoration（内嵌元素）经全闭合入口
    // 相邻消费（对应 MarkerLine 的模板槽 + 装饰槽序）。
    let template_body = {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(1.0_f64.to_le_bytes());
        push_count(&mut bytes, 1);
        bytes.extend(0.5_f64.to_le_bytes());
        bytes.extend(0.0_f64.to_le_bytes());
        bytes
    };
    let mut element = 1_u16.to_le_bytes().to_vec();
    element.push(0);
    element.push(0);
    element.push(0);
    element.extend(0_i16.to_le_bytes());
    push_null(&mut element);
    push_count(&mut element, 0);

    let mut bytes = Vec::new();
    push_entry(&mut bytes, &TEMPLATE_CLASS_ID, 140);
    bytes.extend(&template_body);
    push_entry(&mut bytes, &LINE_DECORATION_CLASS_ID, 141);
    bytes.extend(1_u16.to_le_bytes()); // 体版本
    push_count(&mut bytes, 1);
    push_entry(&mut bytes, &SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID, 142);
    bytes.extend(&element);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();

    let template =
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, MAX_SYMBOL_NESTING_DEPTH)
            .unwrap();
    match &template {
        SymbolSlotFull10_1::Template(body) => {
            assert_eq!(body.key, 140);
            assert_eq!(body.marks, [[0.5, 0.0]]);
        }
        other => panic!("期望 Template 体，得到 {other:?}"),
    }

    let decoration =
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, MAX_SYMBOL_NESTING_DEPTH)
            .unwrap();
    match &decoration {
        SymbolSlotFull10_1::LineDecoration(body) => {
            assert_eq!(body.key, 141);
            assert_eq!(body.elements.len(), 1);
            assert!(body.stop.is_none());
        }
        other => panic!("期望 LineDecoration 体，得到 {other:?}"),
    }
    assert_eq!(reader.position(), bytes.len());
    for key in [140_u32, 141, 142] {
        assert!(table.contains(key), "键 {key} 应已登记");
    }
}

#[test]
fn marker_line_body_parses_closed_template_and_decoration_slots() {
    // MarkerLineSymbol（第一轮体）的 ITemplate/ILineDecoration 槽在本轮起
    // 按类分派：槽内 Template/LineDecoration 新对象整体解析。
    let template_body = {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(1.0_f64.to_le_bytes());
        push_count(&mut bytes, 1);
        bytes.extend(0.5_f64.to_le_bytes());
        bytes.extend(0.0_f64.to_le_bytes());
        bytes
    };
    let mut element = 1_u16.to_le_bytes().to_vec();
    element.push(0);
    element.push(0);
    element.push(0);
    element.extend(0_i16.to_le_bytes());
    push_null(&mut element);
    push_count(&mut element, 0);

    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.push(0);
    bytes.extend(1.0_f64.to_le_bytes());
    push_null(&mut bytes); // IMarkerSymbol
    push_entry(&mut bytes, &TEMPLATE_CLASS_ID, 150);
    bytes.extend(&template_body);
    push_entry(&mut bytes, &LINE_DECORATION_CLASS_ID, 151);
    bytes.extend(1_u16.to_le_bytes()); // 体版本
    push_count(&mut bytes, 1);
    push_entry(&mut bytes, &SIMPLE_LINE_DECORATION_ELEMENT_CLASS_ID, 152);
    bytes.extend(&element);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.push(0);
    bytes.extend(3.0_f64.to_le_bytes());
    bytes.extend(4_i32.to_le_bytes());
    bytes.extend(5_i32.to_le_bytes());
    bytes.extend(6.0_f64.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_marker_line_symbol_body_10_1(
        &mut reader,
        1024,
        &mut table,
        130,
        MAX_SYMBOL_NESTING_DEPTH,
    )
    .unwrap();
    match &result.template {
        Some(DecorationSlot10_1::Template(body)) => {
            assert_eq!(body.key, 150);
            assert_eq!(body.marks, [[0.5, 0.0]]);
        }
        other => panic!("期望 Template 槽体，得到 {other:?}"),
    }
    match &result.line_decoration {
        Some(DecorationSlot10_1::LineDecoration(body)) => {
            assert_eq!(body.key, 151);
            assert_eq!(body.elements.len(), 1);
        }
        other => panic!("期望 LineDecoration 槽体，得到 {other:?}"),
    }
    assert_eq!(result.int32_2134, Some(1));
    assert_eq!(result.int32_2094, Some(4));
    assert_eq!(result.double_208c, Some(6.0));
    assert_eq!(result.stop, None);
    assert_eq!(reader.position(), bytes.len());
    for key in [150_u32, 151, 152] {
        assert!(table.contains(key), "键 {key} 应已登记");
    }
}

// ---------------------------------------------------------------------------
// 整合接线轮：CharacterMarkerSymbol 字体槽与 PictureMarkerSymbol IPicture 槽
// 接 OLE StdFont/StdPicture 分派（`docs/arcmap-10.1-ole-stdfont.md`「接线建
// 议」1/2；样本 16 处 StdFont 在 CharacterMarker 字体槽语境、StdPicture 样本
// 0 实例——接线契约由合成测试固定）。
// ---------------------------------------------------------------------------

#[test]
fn character_marker_font_slot_v3_parses_stdfont_inline() {
    // 版本 2（<3）：v<3 IFontDisp 槽 = StdFont 新对象；槽位整体消费后宿主
    // 续读字段可达（int32 ×2 + short），体完整消费无停止。
    use mxd2qgz::objects::display_symbol::StdFontSlot10_1;
    use mxd2qgz::objects::ole_font::STDFONT_CLASS_ID;
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    push_null(&mut bytes); // IColor 槽
    bytes.extend(0_i32.to_le_bytes()); // int32 → this−0xc0
    for _ in 0..6 {
        bytes.extend(0.0_f64.to_le_bytes());
    }
    push_entry(&mut bytes, &STDFONT_CLASS_ID, 76); // v<3 IFontDisp 槽
    bytes.extend(std_font_body());
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend(4_i32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_character_marker_symbol_body_10_1(&mut reader, 1024, &mut table, 75).unwrap();
    let StdFontSlot10_1::StdFont(font) = result.font_slot_v3.expect("槽位应存在") else {
        panic!("v<3 字体槽应为 StdFont 体");
    };
    assert_eq!(font.charset, Some(134));
    assert_eq!(result.int32_124, Some(3), "槽位整体消费后续段可达");
    assert_eq!(result.font_slot_v5, None);
    assert_eq!(result.stop, None);
    assert_eq!(reader.position(), bytes.len());
    assert!(table.contains(76), "StdFont 键已登记");
}

#[test]
fn character_marker_font_slot_v5_parses_stdfont_inline() {
    // 版本 4（>3）：字体描述符段之后的第二 IFontDisp 槽 = StdFont 新对象，
    // 体完整消费（样本 16 处 StdFont 的宿主语境为 v≤3/v>3 两类字体槽；本
    // 用例取 v>3 重写门）。
    use mxd2qgz::objects::display_symbol::StdFontSlot10_1;
    use mxd2qgz::objects::ole_font::STDFONT_CLASS_ID;
    let mut bytes = 4_u16.to_le_bytes().to_vec();
    push_null(&mut bytes); // IColor 槽
    bytes.extend(0_i32.to_le_bytes()); // int32 → this−0xc0
    for _ in 0..6 {
        bytes.extend(0.0_f64.to_le_bytes());
    }
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend(8_i32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes()); // v>1 short
    push_string(&mut bytes, "Arial"); // v≥3 字体名
    for value in [16_i32, 700, 0, 0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i16.to_le_bytes());
    bytes.extend(204_i16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    push_entry(&mut bytes, &STDFONT_CLASS_ID, 77); // v>3 第二 IFontDisp 槽
    bytes.extend(std_font_body());
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_character_marker_symbol_body_10_1(&mut reader, 1024, &mut table, 75).unwrap();
    let StdFontSlot10_1::StdFont(font) = result.font_slot_v5.expect("槽位应存在") else {
        panic!("v>3 字体槽应为 StdFont 体");
    };
    assert_eq!(font.weight, 400);
    assert_eq!(result.stop, None);
    assert_eq!(reader.position(), bytes.len());
    assert!(table.contains(77));
}

#[test]
fn character_marker_font_slot_unknown_class_stops() {
    // 字体槽未知实现类：停止回退到槽位起点、键不保留（与 TextSymbol 字体
    // 槽语义一致）。
    let unknown = [0x77_u8; 16];
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    push_null(&mut bytes); // IColor 槽
    bytes.extend(0_i32.to_le_bytes()); // int32 → this−0xc0
    for _ in 0..6 {
        bytes.extend(0.0_f64.to_le_bytes());
    }
    let slot_offset = bytes.len();
    push_entry(&mut bytes, &unknown, 76); // v<3 IFontDisp 槽未知类
    bytes.extend([0_u8; 8]); // 占位
    let mut reader = Reader::new(&bytes);
    let result =
        read_character_marker_symbol_body_10_1(&mut reader, 1024, &mut RefTable10_1::new(), 75)
            .unwrap();
    assert_eq!(result.font_slot_v3, None, "未知类不出现在字段中");
    assert_eq!(
        result.stop,
        Some(SymbolStop10_1::Slot {
            kind: mxd2qgz::objects::display_symbol::DisplaySlotKind10_1::Font,
            class_id: unknown,
            key: 76,
        })
    );
    assert_eq!(reader.position(), slot_offset, "游标回退到槽位起点");
}

#[test]
fn picture_marker_type3_slot_parses_stdpicture_inline() {
    // 版本 9 图像类型 3：IPicture 槽 = StdPicture 新对象；槽位整体消费后
    // 共享尾段（IColor ×3 等）可达。
    use mxd2qgz::objects::display_symbol::{
        PictureImage10_1, PictureImagePayload10_1, StdPictureSlot10_1,
    };
    let mut bytes = 9_u16.to_le_bytes().to_vec();
    bytes.extend(3_i32.to_le_bytes()); // 图像类型 3
    bytes.extend(0_i32.to_le_bytes()); // aux int32
    // 固定流内 GUID 字节，避免与被测常量共用同一个转录错误。
    push_entry(
        &mut bytes,
        &[
            0x04, 0x52, 0xe3, 0x0b, 0x91, 0x8f, 0xce, 0x11, 0x9d, 0xe3, 0x00, 0xaa, 0x00, 0x4b,
            0xb8, 0x51,
        ],
        96,
    ); // IPicture 槽
    bytes.extend(std_picture_body());
    for _ in 0..3 {
        push_null(&mut bytes); // IColor ×3
    }
    for _ in 0..6 {
        bytes.extend(0.0_f64.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0_u8); // byte
    bytes.extend(0_i16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(0_i16.to_le_bytes());
    }
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_picture_marker_symbol_body_10_1(&mut reader, 1024, &mut table, 95).unwrap();
    let PictureImage10_1::V9 {
        image_type,
        payload,
        ..
    } = &result.image
    else {
        panic!("期望 V9 图像块");
    };
    assert_eq!(*image_type, 3);
    let PictureImagePayload10_1::Picture(StdPictureSlot10_1::StdPicture(picture)) =
        payload.as_ref().expect("类型 3 应有载荷")
    else {
        panic!("IPicture 槽应为 StdPicture 体");
    };
    assert_eq!(picture.data_size, 0, "空图合法形态");
    assert_eq!(result.stop, None, "槽位整体消费后续段可达");
    assert_eq!(reader.position(), bytes.len());
    assert!(table.contains(96));
}

#[test]
fn picture_marker_legacy_picture_slot_unknown_class_stops() {
    // 版本 <4 的第一个 IPicture 槽未知实现类：停止回退到槽位起点。
    let unknown = [0x88_u8; 16];
    let mut bytes = 3_u16.to_le_bytes().to_vec(); // 版本 3（<4：第一个槽）
    let slot_offset = bytes.len();
    push_entry(&mut bytes, &unknown, 96);
    bytes.extend([0_u8; 8]); // 占位
    let mut reader = Reader::new(&bytes);
    let result =
        read_picture_marker_symbol_body_10_1(&mut reader, 1024, &mut RefTable10_1::new(), 95)
            .unwrap();
    assert_eq!(
        result.stop,
        Some(SymbolStop10_1::Slot {
            kind: mxd2qgz::objects::display_symbol::DisplaySlotKind10_1::Picture,
            class_id: unknown,
            key: 96,
        })
    );
    assert_eq!(reader.position(), slot_offset);
}

#[test]
fn chart_symbols_read_variant_fields_nested_objects_and_following_slot() {
    use mxd2qgz::objects::callout_background::{CalloutSlot10_1, LINE_CALLOUT_CLASS_ID};
    use mxd2qgz::objects::display_symbol::{
        BAR_CHART_SYMBOL_CLASS_ID, ChartSymbolFields10_1, PIE_CHART_SYMBOL_CLASS_ID,
        STACKED_CHART_SYMBOL_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };
    let mut bar_fields = vec![1, 0];
    bar_fields.extend(6.0_f64.to_le_bytes());
    bar_fields.extend(7.0_f64.to_le_bytes());
    let mut pie_fields = 17_i32.to_le_bytes().to_vec();
    pie_fields.extend([0, 1]);
    let mut stacked_fields = vec![1, 0, 1];
    stacked_fields.extend(8.0_f64.to_le_bytes());

    for (class, fields, expected, common_version) in [
        (
            BAR_CHART_SYMBOL_CLASS_ID,
            bar_fields,
            ChartSymbolFields10_1::Bar {
                flags: [1, 0],
                values: [6.0, 7.0],
            },
            2_u16,
        ),
        (
            PIE_CHART_SYMBOL_CLASS_ID,
            pie_fields,
            ChartSymbolFields10_1::Pie {
                value: 17,
                flags: [0, 1],
            },
            1_u16,
        ),
        (
            STACKED_CHART_SYMBOL_CLASS_ID,
            stacked_fields,
            ChartSymbolFields10_1::Stacked {
                flags: [1, 0, 1],
                value: 8.0,
            },
            2_u16,
        ),
    ] {
        let mut bytes = chart_symbol_prefix(&class, &fields);
        push_null(&mut bytes); // 轮廓
        bytes.extend(common_version.to_le_bytes());
        bytes.extend(19_i32.to_le_bytes());
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(14.0_f64.to_le_bytes());
        if common_version == 1 {
            push_entry(&mut bytes, &LINE_CALLOUT_CLASS_ID, 11);
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend([0; 4 * 16]); // 三个符号槽和锚点槽
            bytes.extend([0; 6 * 8 + 4]);
        }
        bytes.extend(2_i32.to_le_bytes());
        push_entry(&mut bytes, &SIMPLE_FILL_SYMBOL_CLASS_ID, 12);
        bytes.extend(1_u16.to_le_bytes());
        push_null(&mut bytes); // 填充符号的轮廓
        push_null(&mut bytes); // 颜色
        bytes.extend([0; 12]);
        bytes.extend(101.0_f64.to_le_bytes());
        push_entry(&mut bytes, &SIMPLE_FILL_SYMBOL_CLASS_ID, 12);
        bytes.extend(51.0_f64.to_le_bytes());
        if common_version == 1 {
            push_entry(&mut bytes, &LINE_CALLOUT_CLASS_ID, 11);
        } else {
            push_null(&mut bytes);
        }
        let end = bytes.len();
        push_entry(&mut bytes, &class, 10);

        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let slot = read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).unwrap();
        let SymbolSlotFull10_1::ChartSymbol(body) = slot else {
            panic!("预期统计图符号，实际为 {slot:?}");
        };
        assert_eq!(reader.position(), end);
        assert_eq!(body.fields, expected);
        assert_eq!(body.initial_values, [1.25, 2.5, 3.75, 4.0]);
        assert_eq!(body.flag, 1);
        assert_eq!(body.value, 5.5);
        assert_eq!(body.common_integers, [19, 2]);
        assert_eq!(body.common_value, 14.0);
        assert!(matches!(
            body.entries[0].0,
            SymbolSlotFull10_1::SimpleFillSymbol(_)
        ));
        assert_eq!(body.entries[0].1, 101.0);
        assert_eq!(
            body.entries[1],
            (
                SymbolSlotFull10_1::BackReference {
                    class_id: SIMPLE_FILL_SYMBOL_CLASS_ID,
                    key: 12
                },
                51.0
            )
        );
        if common_version == 1 {
            assert!(matches!(
                body.legacy_callout,
                Some(CalloutSlot10_1::Line(_))
            ));
            assert!(matches!(
                body.marker_background,
                CalloutSlot10_1::BackReference { key: 11, .. }
            ));
        } else {
            assert_eq!(body.legacy_callout, None);
            assert_eq!(body.marker_background, CalloutSlot10_1::Null);
        }
        assert_eq!(
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).unwrap(),
            SymbolSlotFull10_1::BackReference {
                class_id: class,
                key: 10
            }
        );
        assert_eq!(reader.remaining(), 0);

        for length in 0..end {
            let mut reader = Reader::new(&bytes[..length]);
            let mut table = RefTable10_1::new();
            assert!(
                read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).is_err(),
                "截断位置 {length}"
            );
            assert_eq!(reader.position(), 0);
            assert!(table.is_empty());
        }
    }
}

#[test]
fn chart_symbol_rejects_negative_count_and_rewinds_unknown_background() {
    use mxd2qgz::objects::display_symbol::{
        PIE_CHART_SYMBOL_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };
    let mut bytes = chart_symbol_prefix(&PIE_CHART_SYMBOL_CLASS_ID, &[0; 6]);
    push_null(&mut bytes); // 轮廓
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend([0; 16]); // 公共标量段
    let count_offset = bytes.len();
    bytes.extend((-1_i32).to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    assert_eq!(
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());

    bytes[count_offset..].copy_from_slice(&1_i32.to_le_bytes());
    push_entry(&mut bytes, &SIMPLE_FILL_SYMBOL_CLASS_ID, 12);
    bytes.extend(1_u16.to_le_bytes());
    push_null(&mut bytes);
    push_null(&mut bytes);
    bytes.extend([0; 12]);
    bytes.extend(10.0_f64.to_le_bytes());
    push_entry(&mut bytes, &[0xaa; 16], 90);
    let mut reader = Reader::new(&bytes);
    assert_eq!(
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).unwrap(),
        SymbolSlotFull10_1::Unsupported {
            class_id: PIE_CHART_SYMBOL_CLASS_ID,
            key: 10,
        }
    );
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

#[test]
fn raster_color_symbols_preserve_the_color_and_all_integer_fields() {
    use mxd2qgz::objects::display_symbol::{
        COLOR_SYMBOL_CLASS_ID, RASTER_RGB_SYMBOL_CLASS_ID, SymbolSlotFull10_1,
        read_symbol_slot_full_10_1,
    };

    for (class, version) in [COLOR_SYMBOL_CLASS_ID, RASTER_RGB_SYMBOL_CLASS_ID]
        .into_iter()
        .flat_map(|class| [1_u16, 0x8000, 0xffff].map(|version| (class, version)))
    {
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &class, 41);
        bytes.extend(version.to_le_bytes());
        push_entry(&mut bytes, &RGB_COLOR_CLASS_ID, 42);
        bytes.extend(rgb_color_body());
        for value in [13_i32, -5, 17] {
            bytes.extend(value.to_le_bytes());
        }
        let end = bytes.len();
        push_entry(&mut bytes, &class, 41);
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let body = match read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).unwrap() {
            SymbolSlotFull10_1::ColorSymbol(body) if class == COLOR_SYMBOL_CLASS_ID => body,
            SymbolSlotFull10_1::RasterRgbSymbol(body) if class == RASTER_RGB_SYMBOL_CLASS_ID => {
                body
            }
            slot => panic!("符号类不符: {slot:?}"),
        };
        assert_eq!(
            (body.key, body.version, body.integers, body.stop),
            (41, version, Some([13, -5, 17]), None)
        );
        assert_eq!(body.rop2(), Some(13));
        assert!(matches!(body.color, ColorSlot10_1::Color { .. }));
        assert!(table.contains(42));
        assert_eq!(reader.position(), end);
        assert_eq!(
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).unwrap(),
            SymbolSlotFull10_1::BackReference {
                class_id: class,
                key: 41
            }
        );
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn raster_color_ramp_symbol_consumes_only_fields_for_its_version() {
    use mxd2qgz::objects::color_ramp::ColorRampSlot10_1;
    use mxd2qgz::objects::display_symbol::{
        COLOR_RAMP_SYMBOL_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };

    for signed_version in [-32768_i16, -1, 0, 1, 2, 3, 4, 5] {
        let version = signed_version as u16;
        let mut bytes = Vec::new();
        push_entry(&mut bytes, &COLOR_RAMP_SYMBOL_CLASS_ID, 41);
        bytes.extend(version.to_le_bytes());
        push_null(&mut bytes); // 颜色
        for value in [13_i32, -5, 17] {
            bytes.extend(value.to_le_bytes());
        }
        push_null(&mut bytes); // 渐变
        bytes.extend(30_u16.to_le_bytes());
        if signed_version < 2 {
            bytes.extend(31_u16.to_le_bytes());
        }
        bytes.extend(32_i32.to_le_bytes());
        if signed_version >= 3 {
            for value in [33_u16, 0xffde, 35] {
                bytes.extend(value.to_le_bytes());
            }
        }
        if signed_version >= 4 {
            bytes.extend((-36_i32).to_le_bytes());
        }
        if signed_version >= 5 {
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(0xffff_u16.to_le_bytes());
        }
        let end = bytes.len();
        bytes.push(0xb1);
        let mut reader = Reader::new(&bytes);
        let SymbolSlotFull10_1::ColorRampSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut RefTable10_1::new(), 8).unwrap()
        else {
            panic!("预期颜色渐变符号");
        };
        assert_eq!((body.key, body.version, body.stop), (41, version, None));
        assert_eq!(body.integers, Some([13, -5, 17]));
        assert_eq!(body.rop2(), Some(13));
        assert_eq!(body.ramp, Some(ColorRampSlot10_1::Null));
        let tail = body.tail.unwrap();
        assert_eq!(tail.first_short, 30);
        assert_eq!(tail.legacy_short, (signed_version < 2).then_some(31));
        assert_eq!(tail.integer, 32);
        assert_eq!(
            tail.shorts_v3,
            (signed_version >= 3).then_some([33, 0xffde, 35])
        );
        assert_eq!(
            tail.color_effects(),
            (signed_version >= 3).then_some((33, -34, 35))
        );
        assert_eq!(tail.integer_v4, (signed_version >= 4).then_some(-36));
        assert_eq!(tail.shorts_v5, (signed_version >= 5).then_some([0, 0xffff]));
        assert!(tail.invert());
        assert_eq!(tail.legend_class_index(), 32);
        assert_eq!(tail.show_tics(), (signed_version >= 5).then_some(false));
        assert_eq!(tail.horizontal(), (signed_version >= 5).then_some(true));
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xb1]);

        for length in 0..end {
            let mut reader = Reader::new(&bytes[..length]);
            let mut table = RefTable10_1::new();
            assert!(
                read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).is_err(),
                "版本 {version} 截断于 {length}"
            );
            assert_eq!(reader.position(), 0);
            assert!(table.is_empty());
        }
    }
}

#[test]
fn raster_color_ramp_symbol_stops_at_unrecognized_ramp() {
    use mxd2qgz::objects::display_symbol::{
        COLOR_RAMP_SYMBOL_CLASS_ID, DisplaySlotKind10_1, SymbolSlotFull10_1,
        read_symbol_slot_full_10_1, slot_full_stop_10_1,
    };

    let mut bytes = Vec::new();
    push_entry(&mut bytes, &COLOR_RAMP_SYMBOL_CLASS_ID, 41);
    bytes.extend(5_u16.to_le_bytes());
    push_null(&mut bytes);
    bytes.extend([0; 12]);
    let ramp_offset = bytes.len();
    push_entry(&mut bytes, &[0xe3; 16], 42);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let slot = read_symbol_slot_full_10_1(&mut reader, 1024, &mut table, 8).unwrap();
    assert_eq!(
        slot_full_stop_10_1(&slot, DisplaySlotKind10_1::Symbol),
        Some(SymbolStop10_1::NestedIncomplete {
            class_id: COLOR_RAMP_SYMBOL_CLASS_ID,
            key: 41
        })
    );
    let SymbolSlotFull10_1::ColorRampSymbol(body) = slot else {
        panic!("预期保留渐变符号前缀");
    };
    assert_eq!(
        body.stop,
        Some(SymbolStop10_1::Slot {
            kind: DisplaySlotKind10_1::ColorRamp,
            class_id: [0xe3; 16],
            key: 42
        })
    );
    assert!(body.tail.is_none());
    assert_eq!(reader.position(), ramp_offset);
    assert!(table.contains(41));
    assert!(!table.contains(42));
}

#[test]
fn url_picture_marker_preserves_strings_and_reads_the_embedded_marker() {
    use mxd2qgz::objects::display_symbol::{
        PICTURE_MARKER_SYMBOL_CLASS_ID, SymbolSlotFull10_1, URL_PICTURE_MARKER_SYMBOL_CLASS_ID,
        read_symbol_slot_full_10_1,
    };

    let mut prefix = Vec::new();
    push_entry(&mut prefix, &URL_PICTURE_MARKER_SYMBOL_CLASS_ID, 61);
    prefix.extend(1_u16.to_le_bytes());
    push_string(&mut prefix, "https://example.invalid/图标.png");
    push_string(&mut prefix, "image/png");
    for (version, embedded) in [(1_u16, false), (1, true), (0xffff, false), (0x8000, true)] {
        let mut bytes = prefix.clone();
        bytes[20..22].copy_from_slice(&version.to_le_bytes());
        if embedded {
            push_entry(&mut bytes, &PICTURE_MARKER_SYMBOL_CLASS_ID, 62);
            bytes.extend(9_u16.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes()); // 路径图像分支
            bytes.extend(0_i32.to_le_bytes());
            push_string(&mut bytes, "图.png");
            bytes.extend(0.5_f64.to_le_bytes());
            bytes.extend([0; 3 * 16 + 6 * 8 + 2 * 4 + 1 + 4 * 2]);
        } else {
            push_null(&mut bytes);
        }
        let end = bytes.len();
        bytes.push(0xd5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let SymbolSlotFull10_1::UrlPictureMarkerSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期 URL 图像标记符号");
        };
        assert_eq!((body.key, body.version, body.stop), (61, version, None));
        assert_eq!(
            body.strings,
            ["https://example.invalid/图标.png", "image/png"]
        );
        assert!(if embedded {
            matches!(body.picture_marker, SymbolSlotFull10_1::PictureMarkerSymbol(nested) if nested.key == 62)
        } else {
            body.picture_marker == SymbolSlotFull10_1::Null
        });
        assert_eq!(refs.contains(62), embedded);
        assert_eq!(reader.read_bytes(1).unwrap(), [0xd5]);

        for length in 0..end {
            let mut reader = Reader::new(&bytes[..length]);
            let mut refs = RefTable10_1::new();
            assert!(
                read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).is_err(),
                "截断于 {length}"
            );
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }

    let slot_start = prefix.len();
    push_entry(&mut prefix, &SIMPLE_MARKER_SYMBOL_CLASS_ID, 70);
    let mut reader = Reader::new(&prefix);
    let mut refs = RefTable10_1::new();
    let SymbolSlotFull10_1::UrlPictureMarkerSymbol(body) =
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
    else {
        panic!("预期保留 URL 图像标记符号前缀");
    };
    assert!(body.stop.is_some());
    assert_eq!(reader.position(), slot_start);
    assert!(!refs.contains(70));
}

#[test]
fn url_picture_marker_reference_uses_the_registered_class() {
    use mxd2qgz::objects::display_symbol::{
        PICTURE_MARKER_SYMBOL_CLASS_ID, SymbolSlotFull10_1, URL_PICTURE_MARKER_SYMBOL_CLASS_ID,
        read_symbol_slot_full_10_1,
    };
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    for (registered, header) in [
        (
            SIMPLE_MARKER_SYMBOL_CLASS_ID,
            PICTURE_MARKER_SYMBOL_CLASS_ID,
        ),
        (
            PICTURE_MARKER_SYMBOL_CLASS_ID,
            SIMPLE_MARKER_SYMBOL_CLASS_ID,
        ),
    ] {
        let mut refs = RefTable10_1::new();
        let mut definition = Vec::new();
        push_entry(&mut definition, &registered, 62);
        read_object_entry_10_1(&mut Reader::new(&definition), &mut refs).unwrap();

        let mut bytes = Vec::new();
        push_entry(&mut bytes, &URL_PICTURE_MARKER_SYMBOL_CLASS_ID, 61);
        bytes.extend(1_u16.to_le_bytes());
        push_string(&mut bytes, "");
        push_string(&mut bytes, "");
        let slot_start = bytes.len();
        push_entry(&mut bytes, &header, 62);
        let mut reader = Reader::new(&bytes);
        let SymbolSlotFull10_1::UrlPictureMarkerSymbol(body) =
            read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 8).unwrap()
        else {
            panic!("预期 URL 图像标记符号");
        };
        if registered == PICTURE_MARKER_SYMBOL_CLASS_ID {
            assert_eq!(
                body.picture_marker,
                SymbolSlotFull10_1::BackReference {
                    class_id: registered,
                    key: 62,
                }
            );
            assert!(body.stop.is_none());
            assert_eq!(reader.remaining(), 0);
        } else {
            assert_eq!(
                body.picture_marker,
                SymbolSlotFull10_1::Unsupported {
                    class_id: registered,
                    key: 62,
                }
            );
            assert!(body.stop.is_some());
            assert_eq!(reader.position(), slot_start);
        }
    }
}

#[test]
fn symbol_mimic_reads_empty_rule_and_rolls_back_on_unknown_rule() {
    use mxd2qgz::objects::display_symbol::{
        SYMBOL_MIMIC_CLASS_ID, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
    };

    let mut bytes = Vec::new();
    push_entry(&mut bytes, &SYMBOL_MIMIC_CLASS_ID, 11);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend((-23_i32).to_le_bytes());
    let rule_start = bytes.len();
    bytes.extend([0; 16]);
    bytes.extend(19_i32.to_le_bytes());

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    assert_eq!(
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 2).unwrap(),
        SymbolSlotFull10_1::SymbolMimic {
            key: 11,
            version: 1,
            leading_value: -23,
            rule: mxd2qgz::storage::object_refs::ObjectEntry10_1::Null,
            rule_body: None,
            trailing_value: 19,
        }
    );
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(11));
    for end in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        let mut refs = RefTable10_1::new();
        assert!(read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 2).is_err());
        assert_eq!(reader.position(), 0);
        assert!(!refs.contains(11));
    }

    bytes.truncate(rule_start);
    push_entry(&mut bytes, &[0xff; 16], 12);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert_eq!(
        read_symbol_slot_full_10_1(&mut reader, 1024, &mut refs, 2).unwrap(),
        SymbolSlotFull10_1::Unsupported {
            class_id: SYMBOL_MIMIC_CLASS_ID,
            key: 11,
        }
    );
    assert_eq!(reader.position(), 0);
    assert!(!refs.contains(11));
    assert!(!refs.contains(12));
}
