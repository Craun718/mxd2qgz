//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn field_info_rejects_out_of_range_versions_without_advancing() {
    // 原生 `4 < (short)ver` 拒绝；负值位模式一并拒绝（较原生更严）。
    for version in [5_u16, 0x8000, 0xFFFF] {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend([0_u8; 8]);
        let mut reader = Reader::new(&bytes);
        let position = reader.position();
        let mut table = table_with_keys(&[9]);
        assert!(
            read_field_info_body_10_1(&mut reader, 1024, &mut table, 5).is_err(),
            "版本 {version:#x} 应拒绝"
        );
        assert_eq!(reader.position(), position, "失败不得推进游标");
        assert!(table.contains(9), "失败不得修改登记表");
    }
}

#[test]
fn field_info_truncation_scan_keeps_cursor_and_table() {
    let mut nested = NUMERIC_FORMAT_CLASS_ID.to_vec();
    nested.extend(42_u32.to_le_bytes());
    nested.extend(numeric_format_body([0, 0, 0, 12]));
    let bytes = field_info_body_v4("BSM", &nested);
    for cut in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..cut]);
        let position = reader.position();
        let mut table = table_with_keys(&[7]);
        assert!(
            read_field_info_body_10_1(&mut reader, 1024, &mut table, 8).is_err(),
            "截断 {cut} 应失败"
        );
        assert_eq!(reader.position(), position, "截断 {cut} 不得推进游标");
        assert!(
            table.contains(7) && table.len() == 1,
            "截断 {cut} 不得修改登记表"
        );
    }
    // 完整输入成功且完整消费。
    let mut reader = Reader::new(&bytes);
    assert!(read_field_info_body_10_1(&mut reader, 1024, &mut RefTable10_1::new(), 8).is_ok());
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn field_info_stops_at_unknown_number_format_class() {
    // 嵌套槽新对象类标识非 NumericFormat（PercentageFormat 等同族未闭合）：
    // 游标回退到槽位起点，键不保留，版本尾段不可达（槽位占位字节随剩余
    // 保留——停止点之后无真实尾段，占位即未知对象体开头）。
    let mut slot = RGB_COLOR_CLASS_ID.to_vec();
    slot.extend(55_u32.to_le_bytes());
    slot.extend([0_u8; 8]); // 未知体的占位
    let bytes = field_info_body_v4("X", &slot);
    // 槽位起点 = 版本 2 + -0x16 2 + -0x14 2 + 别名字符串。
    let slot_offset = 2 + 2 + 2 + string_bytes("X").len();
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let body = read_field_info_body_10_1(&mut reader, 1024, &mut table, 41).unwrap();
    assert_eq!(
        body.stop,
        Some(FieldInfoStop10_1::NumberFormatUnsupported {
            class_id: RGB_COLOR_CLASS_ID,
            key: 55,
        })
    );
    assert_eq!(body.number_format, NumberFormatSlot10_1::Null);
    assert_eq!(body.short_18, None, "停止点后的尾段不可达");
    assert_eq!(reader.position(), slot_offset, "游标回退到槽位起点");
    assert!(!table.contains(55), "停止回退不保留该键");
}

#[test]
fn successor_loads_explicit_aoi_and_preserves_following_range_ids() {
    let mut bytes = successor_minimal();
    push_null_marker(&mut bytes); // 标注集合。
    bytes.extend(0_i16.to_le_bytes());
    push_null_marker(&mut bytes); // FeatureIDSet。
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i16.to_le_bytes());
    push_null_marker(&mut bytes); // IDisplayFilter。
    bytes.extend([0; 6]); // 三个 short。
    push_null_marker(&mut bytes); // IName。
    bytes.extend(0_i32.to_le_bytes()); // 关系类条数。
    bytes.extend(string_bytes(""));
    let aoi_at = bytes.len();
    push_entry_header(&mut bytes, &ENVELOPE_CLASS_ID, 72);
    bytes.extend(1_u16.to_le_bytes());
    let coords = [1.0_f64, 2.0, 3.0, 4.0];
    for coord in coords {
        bytes.extend(coord.to_le_bytes());
    }
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(42_i32.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xa5);

    let mut table = RefTable10_1::new();
    for cut in aoi_at..end {
        let mut truncated = Reader::new(&bytes[..cut]);
        assert!(read_feature_layer_successor_10_1(&mut truncated, 10, 1024, &mut table).is_err());
        assert_eq!(truncated.position(), 0);
        assert!(table.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let tail = read_feature_layer_successor_10_1(&mut reader, 10, 1024, &mut table).unwrap();
    assert_eq!(tail.stop, SuccessorStop10_1::TailCompleted);
    assert_eq!(tail.explicit_area_of_interest.unwrap().coords, coords);
    assert_eq!(tail.range_ids, [42]);
    assert!(table.contains(72));
    assert_eq!(reader.position(), end);
}

#[test]
fn successor_reads_minimal_segment_and_completes_field_info_loop() {
    let bytes = successor_minimal();
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(result.string_154, "BSM");
    assert_eq!((result.double_158, result.double_160), (0.0, 0.0));
    assert_eq!(result.short_168, 0);
    assert_eq!(result.hyperlink_count, 0);
    assert!(result.hyperlinks.is_empty());
    assert_eq!(result.color, ColorSlot10_1::Null);
    assert_eq!(result.string_1a8, "");
    assert_eq!(result.string_184, "");
    assert_eq!(result.int32_188, 0);
    assert_eq!(result.field_info_count, 0);
    assert!(result.field_infos.is_empty());
    assert_eq!(result.stop, SuccessorStop10_1::FieldInfoLoopCompleted);
    assert_eq!(result.remaining_bytes, 0);
    assert_eq!(reader.remaining(), 0);
    assert!(table.is_empty(), "计数 0 无登记");
}

#[test]
fn successor_reads_sample_shaped_field_info_loop() {
    // 样本形态两条目：条目名 + FieldInfo 新对象（一条嵌 NumericFormat 新对
    // 象，一条空标记）；名字与 FieldInfo/NumericFormat 键登记。
    let mut nested = NUMERIC_FORMAT_CLASS_ID.to_vec();
    nested.extend(42_u32.to_le_bytes());
    nested.extend(numeric_format_body([0, 0, 0, 12]));
    let mut bytes = successor_prefix(0, b"", &[0_u8; 16]);
    bytes.extend(2_i32.to_le_bytes()); // FieldInfo 计数 2
    bytes.extend(string_bytes("OBJECTID"));
    push_entry_header(&mut bytes, &FIELD_INFO_CLASS_ID, 41);
    bytes.extend(field_info_body_v4("OBJECTID", &nested));
    bytes.extend(string_bytes("BSM"));
    push_entry_header(&mut bytes, &FIELD_INFO_CLASS_ID, 43);
    bytes.extend(field_info_body_v4("BSM", &[0_u8; 16])); // 空标记嵌套
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(result.field_info_count, 2);
    assert_eq!(result.field_infos.len(), 2);
    assert_eq!(result.field_infos[0].name.as_deref(), Some("OBJECTID"));
    let FieldInfoEntry10_1::FieldInfo(first) = &result.field_infos[0].slot else {
        panic!("条目 0 应为 FieldInfo：{:?}", result.field_infos[0].slot);
    };
    assert_eq!(first.key, 41);
    assert!(matches!(
        first.number_format,
        NumberFormatSlot10_1::NumericFormat(_)
    ));
    assert_eq!(result.field_infos[1].name.as_deref(), Some("BSM"));
    let FieldInfoEntry10_1::FieldInfo(second) = &result.field_infos[1].slot else {
        panic!("条目 1 应为 FieldInfo：{:?}", result.field_infos[1].slot);
    };
    assert_eq!(second.number_format, NumberFormatSlot10_1::Null);
    assert_eq!(result.stop, SuccessorStop10_1::FieldInfoLoopCompleted);
    assert_eq!(result.remaining_bytes, 0);
    assert_eq!(table.len(), 3, "FieldInfo ×2 + NumericFormat ×1 登记");
    assert!(table.contains(41) && table.contains(42) && table.contains(43));
}

#[test]
fn successor_skips_entry_names_at_architecture_version_five_and_below() {
    // 架构版本 ≤5：条目名由原生从要素类模式接口推导，流内无名字段；读取器
    // 跳过名字直接读条目头（汇编门 0x6f6e9c91）。
    let mut bytes = successor_prefix(0, b"", &[0_u8; 16]);
    bytes.extend(1_i32.to_le_bytes()); // FieldInfo 计数 1
    push_entry_header(&mut bytes, &FIELD_INFO_CLASS_ID, 41);
    bytes.extend(field_info_body_v4("别名", &[0_u8; 16]));
    for version in [0_u16, 5] {
        let mut probe = Reader::new(&bytes);
        // 每次迭代用独立登记表（键登记会让第二次读分类为回引、跳过体）。
        let mut table = RefTable10_1::new();
        let result =
            read_feature_layer_successor_10_1(&mut probe, version, 1024, &mut table).unwrap();
        assert_eq!(result.field_infos.len(), 1, "version={version}");
        assert_eq!(result.field_infos[0].name, None, "version={version}");
        assert_eq!(result.stop, SuccessorStop10_1::FieldInfoLoopCompleted);
        assert_eq!(probe.remaining(), 0, "version={version}");
    }
    // 版本 6 起名字在流内：同一字节流会把「别名」串误读为名字并把对象头错
    // 位——用带名字的完整形态验证版本 6 读取名字。
    let mut with_name = successor_prefix(0, b"", &[0_u8; 16]);
    with_name.extend(1_i32.to_le_bytes()); // FieldInfo 计数 1
    with_name.extend(string_bytes("名字"));
    push_entry_header(&mut with_name, &FIELD_INFO_CLASS_ID, 41);
    with_name.extend(field_info_body_v4("别名", &[0_u8; 16]));
    let mut probe = Reader::new(&with_name);
    let mut table6 = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut probe, 6, 1024, &mut table6).unwrap();
    assert_eq!(result.field_infos[0].name.as_deref(), Some("名字"));
    assert_eq!(probe.remaining(), 0);
}

#[test]
fn successor_stops_at_hyperlink_new_object() {
    // IHyperlink 循环新对象（Hyperlink 族体未闭合）：游标回退到条目头起点、
    // 键不保留，其后 IColor 槽与字符串段不可达。
    let mut entries = Vec::new();
    push_entry_header(&mut entries, &RGB_COLOR_CLASS_ID, 61);
    let mut bytes = successor_prefix(1, &entries, &[0_u8; 16]);
    // 条目头起点 = 标量段（+0x154 串 + double ×2 + short）+ 计数 4。
    let header_offset = string_bytes("BSM").len() + 8 + 8 + 2 + 4;
    bytes.extend(string_bytes("不可达"));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(
        result.stop,
        SuccessorStop10_1::HyperlinkNewObject {
            class_id: RGB_COLOR_CLASS_ID,
            key: 61,
            index: 0,
        }
    );
    assert_eq!(result.hyperlinks, Vec::<HyperlinkSlot10_1>::new());
    assert_eq!(result.field_infos, Vec::new(), "停止点后循环不可达");
    assert!(!table.contains(61), "停止回退不保留该键");
    // 游标停在条目对象头起点（剩余 = 头 20 + 不可达尾部）。
    assert_eq!(
        result.remaining_bytes,
        bytes.len() - header_offset,
        "游标回退到条目头起点"
    );
}

#[test]
fn successor_hyperlink_loop_parses_new_null_and_repeated_key_in_order() {
    // 构造新对象、空标记和同一键回引，验证循环之后仍能读取 IColor 与 FieldInfo。
    use mxd2qgz::objects::hyperlink::HYPERLINK_CLASS_ID;

    let mut entries = Vec::new();
    push_entry_header(&mut entries, &HYPERLINK_CLASS_ID, 80);
    entries.extend(1_u16.to_le_bytes()); // Hyperlink 版本 1
    entries.extend(17_i32.to_le_bytes()); // FeatureId
    entries.extend(string_bytes("https://example.invalid/a"));
    entries.extend(0_i32.to_le_bytes()); // LinkType
    push_null_marker(&mut entries);
    push_entry_header(&mut entries, &HYPERLINK_CLASS_ID, 80);

    let mut bytes = successor_prefix(3, &entries, &[0_u8; 16]);
    // 之后只有 FieldInfo 计数 0、无延续段字节：循环完成、ALPC 槽头不可读。
    bytes.extend(0_i32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(result.stop, SuccessorStop10_1::FieldInfoLoopCompleted);
    assert_eq!(result.hyperlink_count, 3);
    assert_eq!(result.hyperlinks.len(), 3);
    match &result.hyperlinks[0] {
        HyperlinkSlot10_1::Hyperlink(body) => {
            assert_eq!(body.key, 80);
            assert_eq!(body.version, 1);
            assert_eq!(body.type_04, 17);
            assert_eq!(body.link, "https://example.invalid/a");
        }
        other => panic!("条目 0 应为 Hyperlink 体：{other:?}"),
    }
    assert!(matches!(result.hyperlinks[1], HyperlinkSlot10_1::Null));
    assert_eq!(
        result.hyperlinks[2],
        HyperlinkSlot10_1::BackReference {
            class_id: HYPERLINK_CLASS_ID,
            key: 80,
        }
    );
    assert!(table.contains(80));
    assert_eq!(table.len(), 1);
    assert!(matches!(result.color, ColorSlot10_1::Null));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn successor_stops_at_unsupported_color() {
    // IColor 槽新对象非 RgbColor：游标回退到槽位起点，字符串段不可达。
    let mut slot = Vec::new();
    push_entry_header(&mut slot, &LEGEND_GROUP_CLASS_ID, 62);
    let mut bytes = successor_prefix(0, b"", &slot);
    // 槽位起点 = 标量段（+0x154 串 + double ×2 + short）+ IHyperlink 计数 4。
    let slot_offset = string_bytes("BSM").len() + 8 + 8 + 2 + 4;
    bytes.extend(string_bytes("不可达"));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(
        result.stop,
        SuccessorStop10_1::ColorUnsupported {
            class_id: LEGEND_GROUP_CLASS_ID,
            key: 62,
        }
    );
    assert!(matches!(result.color, ColorSlot10_1::Null), "未知颜色回退");
    assert_eq!(result.field_infos, Vec::new(), "停止点后字符串段不可达");
    assert_eq!(result.remaining_bytes, bytes.len() - slot_offset);
    assert!(!table.contains(62));
}

#[test]
fn successor_stops_at_unsupported_field_info_entry() {
    // FieldInfo 循环条目新对象类标识非 FieldInfo：游标回退到条目头起点、
    // 键不保留；已读条目名保留在该条目记录中。
    let mut bytes = successor_prefix(0, b"", &[0_u8; 16]);
    bytes.extend(1_i32.to_le_bytes()); // FieldInfo 计数 1
    bytes.extend(string_bytes("名字"));
    let header_offset = bytes.len();
    push_entry_header(&mut bytes, &RGB_COLOR_CLASS_ID, 63);
    bytes.extend(string_bytes("不可达"));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(
        result.stop,
        SuccessorStop10_1::FieldInfoEntryUnsupported {
            class_id: RGB_COLOR_CLASS_ID,
            key: 63,
            index: 0,
        }
    );
    assert_eq!(result.field_infos.len(), 1);
    assert_eq!(result.field_infos[0].name.as_deref(), Some("名字"));
    assert!(matches!(
        result.field_infos[0].slot,
        FieldInfoEntry10_1::Null
    ));
    assert_eq!(result.remaining_bytes, bytes.len() - header_offset);
    assert!(!table.contains(63));
}

#[test]
fn successor_stops_inside_field_info_body_at_unknown_number_format() {
    // FieldInfo 体内嵌套停止传播为 Successor(FieldInfoBody)，游标停在内层
    // 槽位起点；FieldInfo 本体键保留（对象头已消费）。
    let mut bytes = successor_prefix(0, b"", &[0_u8; 16]);
    bytes.extend(1_i32.to_le_bytes()); // FieldInfo 计数 1
    bytes.extend(string_bytes("OBJECTID"));
    push_entry_header(&mut bytes, &FIELD_INFO_CLASS_ID, 41);
    bytes.extend(4_u16.to_le_bytes());
    bytes.extend(0xFFFF_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(string_bytes("OBJECTID"));
    let slot_offset = bytes.len();
    push_entry_header(&mut bytes, &RGB_COLOR_CLASS_ID, 64);
    bytes.extend(string_bytes("不可达"));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(
        result.stop,
        SuccessorStop10_1::FieldInfoBody(FieldInfoStop10_1::NumberFormatUnsupported {
            class_id: RGB_COLOR_CLASS_ID,
            key: 64,
        })
    );
    let FieldInfoEntry10_1::FieldInfo(body) = &result.field_infos[0].slot else {
        panic!("条目应为 FieldInfo");
    };
    assert_eq!(
        body.stop,
        Some(FieldInfoStop10_1::NumberFormatUnsupported {
            class_id: RGB_COLOR_CLASS_ID,
            key: 64,
        })
    );
    assert_eq!(result.remaining_bytes, bytes.len() - slot_offset);
    assert!(table.contains(41), "FieldInfo 键保留（对象头已消费）");
    assert!(!table.contains(64), "嵌套未知键不保留");
}

#[test]
fn successor_truncation_scan_keeps_cursor_and_table() {
    // 样本形态整链逐字节截断：全部失败、不 panic、游标不动、登记表不变。
    let mut nested = NUMERIC_FORMAT_CLASS_ID.to_vec();
    nested.extend(42_u32.to_le_bytes());
    nested.extend(numeric_format_body([0, 0, 0, 12]));
    let mut bytes = successor_prefix(0, b"", &[0_u8; 16]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(string_bytes("OBJECTID"));
    push_entry_header(&mut bytes, &FIELD_INFO_CLASS_ID, 41);
    bytes.extend(field_info_body_v4("OBJECTID", &nested));
    for cut in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..cut]);
        let position = reader.position();
        let mut table = table_with_keys(&[7]);
        assert!(
            read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).is_err(),
            "截断 {cut} 应失败"
        );
        assert_eq!(reader.position(), position, "截断 {cut} 不得推进游标");
        assert!(
            table.contains(7) && table.len() == 1,
            "截断 {cut} 不得修改登记表"
        );
    }
}

#[test]
fn successor_negative_counts_skip_loops_and_are_preserved() {
    // 负数计数原生不进循环（有符号比较），原样保留；随后字段照常读取。
    let mut bytes = string_bytes("");
    bytes.extend(0_f64.to_le_bytes());
    bytes.extend(0_f64.to_le_bytes());
    bytes.extend(0_i16.to_le_bytes());
    bytes.extend((-3_i32).to_le_bytes()); // IHyperlink 计数 -3
    push_null_marker(&mut bytes);
    bytes.extend(string_bytes(""));
    bytes.extend(string_bytes(""));
    bytes.extend((-7_i32).to_le_bytes()); // +0x188
    bytes.extend((-2_i32).to_le_bytes()); // FieldInfo 计数 -2
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(result.hyperlink_count, -3);
    assert_eq!(result.int32_188, -7);
    assert_eq!(result.field_info_count, -2);
    assert_eq!(result.stop, SuccessorStop10_1::FieldInfoLoopCompleted);
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn successor_back_references_pass_through_loops() {
    // 预登记键后，IHyperlink 循环与 FieldInfo 循环的条目分类为回引（无体），
    // 不新增登记。
    let mut entries = Vec::new();
    push_entry_header(&mut entries, &FIELD_INFO_CLASS_ID, 80); // 回引
    let mut bytes = successor_prefix(1, &entries, &[0_u8; 16]);
    bytes.extend(1_i32.to_le_bytes()); // FieldInfo 计数 1
    bytes.extend(string_bytes("字段"));
    push_entry_header(&mut bytes, &FIELD_INFO_CLASS_ID, 80); // 回引
    let mut reader = Reader::new(&bytes);
    let mut table = table_with_keys(&[80]);
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert_eq!(
        result.hyperlinks,
        vec![HyperlinkSlot10_1::BackReference {
            class_id: FIELD_INFO_CLASS_ID,
            key: 80,
        }]
    );
    assert_eq!(result.field_infos.len(), 1);
    assert_eq!(
        result.field_infos[0].slot,
        FieldInfoEntry10_1::BackReference {
            class_id: FIELD_INFO_CLASS_ID,
            key: 80,
        }
    );
    assert_eq!(result.stop, SuccessorStop10_1::FieldInfoLoopCompleted);
    assert_eq!(table.len(), 1, "回引不新增登记");
}

// ---------------------------------------------------------------------------
// 接线轮：渲染器/图例类/后继段接入对象层颜色与符号槽位分派的增量测试。
// ISymbol 槽与 IColor 槽按 `docs/arcmap-10.1-display-tails.md` 的建议接入点
// 改调 `objects::display_symbol::read_display_symbol_slot_10_1` 与
// `objects::display_color::read_color_slot_10_1`；ILegendClassFormat 槽按
// `docs/arcmap-10.1-legend-tails.md` 接 `legend_format` 体读取器。全部为合
// 成输入契约测试（正常/未知类停止/嵌套停止透传/截断）。
// ---------------------------------------------------------------------------

#[test]
fn simple_renderer_parses_closed_line_symbol_slot() {
    // 正常路径：ISymbol 槽为本轮闭合的 SimpleLineSymbol 新对象 → 整体解析
    // （嵌套 RgbColor 键登记），渲染器继续消费 LegendGroup 槽与标量段。
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    push_entry_header(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, 60);
    bytes.extend(simple_line_symbol_body_with_rgb());
    push_null_marker(&mut bytes); // ILegendGroup 槽
    push_null_marker(&mut bytes); // ILegendItem 槽
    bytes.extend(0_i16.to_le_bytes());
    bytes.extend(string_bytes(""));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(string_bytes(""));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let body = read_simple_renderer_body_10_1(&mut reader, usize::MAX, &mut table, 35).unwrap();
    assert!(matches!(
        &body.symbol,
        SymbolSlotFull10_1::SimpleLineSymbol(line) if line.key == 60 && line.width == Some(2.5)
    ));
    assert!(body.legend_group.is_some(), "符号体完整后组槽可达");
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 0);
    assert_eq!(reader.remaining(), 0);
    assert!(table.contains(60) && table.contains(61), "符号与颜色键登记");
}

#[test]
fn simple_renderer_nested_symbol_stop_propagates() {
    // 嵌套停止：SimpleLineSymbol 体内颜色槽为未知类 → 符号体在其槽位停止 →
    // 渲染器以 SymbolNested 透传，游标停在内层槽位起点，组槽不可达。
    let unknown = [0x3d_u8; 16];
    let mut line = 1_u16.to_le_bytes().to_vec();
    push_entry_header(&mut line, &unknown, 70);
    line.extend(2.5_f64.to_le_bytes()); // 停止后不可达
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    push_entry_header(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, 60);
    bytes.extend(&line);
    bytes.extend(string_bytes("不可达"));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let body = read_simple_renderer_body_10_1(&mut reader, usize::MAX, &mut table, 35).unwrap();
    match body.stop {
        Some(SimpleRendererStop10_1::SymbolNested(DisplaySymbolStop10_1::NestedIncomplete {
            class_id,
            key,
        })) => {
            // 分派把嵌套体内停止归约为 NestedIncomplete（携带闭合符号自身的
            // 类标识与键）；未知颜色条目键 70 见嵌套体自身的 stop 字段。
            assert_eq!(class_id, SIMPLE_LINE_SYMBOL_CLASS_ID);
            assert_eq!(key, 60);
        }
        other => panic!("应为 SymbolNested 透传，得到 {other:?}"),
    }
    assert!(matches!(
        &body.symbol,
        SymbolSlotFull10_1::SimpleLineSymbol(line) if line.stop.is_some()
    ));
    assert!(body.legend_group.is_none(), "停止点后的槽位不可达");
    // 游标停在内层颜色槽起点：渲染器版本 2 + 符号头 20 + 线符号版本 2。
    assert_eq!(reader.position(), 2 + 20 + 2);
    assert!(table.contains(60), "符号键已登记（对象头已消费）");
    assert!(!table.contains(70), "未知颜色键不保留");
}

#[test]
fn legend_class_parses_legend_class_format_body() {
    // 正常路径：ILegendClassFormat 槽为 LegendClassFormat 新对象（键 50，版
    // 本 2 + 四空槽 + double ×2）→ 整体解析，版本 >1 的 int32 可达。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    push_null_marker(&mut bytes); // ISymbol 槽
    bytes.extend(string_bytes(""));
    bytes.extend(string_bytes(""));
    push_entry_header(&mut bytes, &LEGEND_CLASS_FORMAT_CLASS_ID, 50);
    bytes.extend(2_u16.to_le_bytes()); // LCF 体版本 2
    for _ in 0..4 {
        push_null_marker(&mut bytes);
    }
    bytes.extend(1.5_f64.to_le_bytes());
    bytes.extend((-2.5_f64).to_le_bytes());
    bytes.extend((-7_i32).to_le_bytes()); // 版本 >1 的 int32
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let lc = read_legend_class_body_10_1(&mut reader, usize::MAX, &mut table, 40).unwrap();
    let LegendClassFormatSlot10_1::Format(format) = &lc.format else {
        panic!("格式槽应为 LegendClassFormat 体：{:?}", lc.format);
    };
    assert_eq!(format.key, 50);
    assert_eq!(format.version, 2);
    assert_eq!(format.patch_doubles, Some([1.5, -2.5]));
    assert_eq!(lc.int32_1c, Some(-7), "格式体完整消费后 int32 可达");
    assert_eq!(lc.stop, None);
    assert_eq!(reader.remaining(), 0);
    assert!(table.contains(50), "格式对象键登记");
}

#[test]
fn legend_class_format_body_stop_propagates() {
    // 嵌套停止：LegendClassFormat 体首个对象槽为未知类新对象 → 格式体在其
    // 槽位停止 → LegendClass 以 FormatBody 透传，游标停在内层槽位起点。
    let unknown = [0x41_u8; 16];
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    push_null_marker(&mut bytes);
    bytes.extend(string_bytes(""));
    bytes.extend(string_bytes(""));
    let format_offset = bytes.len();
    push_entry_header(&mut bytes, &LEGEND_CLASS_FORMAT_CLASS_ID, 50);
    bytes.extend(2_u16.to_le_bytes()); // LCF 体版本 2
    push_entry_header(&mut bytes, &unknown, 71); // 格式体槽 0：未知类
    bytes.extend(string_bytes("不可达"));
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let lc = read_legend_class_body_10_1(&mut reader, usize::MAX, &mut table, 40).unwrap();
    match lc.stop {
        Some(LegendClassStop10_1::FormatBody(
            mxd2qgz::layers::legend_format::LegendClassFormatStop10_1::SlotUnsupported {
                index,
                class_id,
                key,
            },
        )) => {
            assert_eq!(index, 0);
            assert_eq!(class_id, unknown);
            assert_eq!(key, 71);
        }
        other => panic!("应为 FormatBody 透传，得到 {other:?}"),
    }
    assert!(matches!(
        &lc.format,
        LegendClassFormatSlot10_1::Format(body) if body.stop.is_some()
    ));
    assert_eq!(lc.int32_1c, None, "嵌套停止后 int32 不可达");
    // 游标停在内层槽位起点：LCF 头 20 + LCF 版本 2 之后。
    assert_eq!(reader.position(), format_offset + 20 + 2);
    assert!(table.contains(50), "格式对象键已登记");
    assert!(!table.contains(71), "嵌套未知键不保留");
}

#[test]
fn successor_parses_cmyk_color_slot() {
    // 正常路径：后继段 IColor 槽为 CmykColor 新对象（键 65，版本 4 无串分
    // 支）→ 整体解析，字符串段可达。
    let mut bytes = string_bytes("BSM"); // +0x154
    bytes.extend(0_f64.to_le_bytes()); // +0x158
    bytes.extend(0_f64.to_le_bytes()); // +0x160
    bytes.extend(0_i16.to_le_bytes()); // +0x168
    bytes.extend(0_i32.to_le_bytes()); // IHyperlink 计数 0
    // IColor 槽：CmykColor 新对象（键 65，版本 4 无串分支）。
    bytes.extend(mxd2qgz::objects::display_color::CMYK_COLOR_CLASS_ID);
    bytes.extend(65_u32.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    bytes.extend(0x0302_0100_u32.to_le_bytes());
    bytes.push(0x21);
    bytes.push(0x43);
    bytes.extend(string_bytes("")); // +0x1a8
    bytes.extend(string_bytes("")); // +0x184
    bytes.extend(0_i32.to_le_bytes()); // +0x188
    bytes.extend(0_i32.to_le_bytes()); // FieldInfo 计数 0
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let result = read_feature_layer_successor_10_1(&mut reader, 34, 1024, &mut table).unwrap();
    assert!(matches!(
        &result.color,
        ColorSlot10_1::Color {
            class_id,
            body: ColorBody10_1::Cmyk(_)
        } if *class_id == mxd2qgz::objects::display_color::CMYK_COLOR_CLASS_ID
    ));
    assert_eq!(result.stop, SuccessorStop10_1::FieldInfoLoopCompleted);
    assert!(table.contains(65));
    assert_eq!(reader.remaining(), 0);
}

// ===== 第九轮：FieldInfo 循环之后的延续段（ALPC/LELP/FeatureIDSet/扩展段
// （EditTemplate 宿主）/TimeData 族）。原生证据见
// docs/arcmap-10.1-featurelayer-tail.md「第九轮」。 =====
