use super::*;

pub(super) fn scalebar_full_bytes() -> Vec<u8> {
    let mut data = vec![0xaau8; 16];
    data.extend_from_slice(&9u32.to_le_bytes());
    data.extend(1u16.to_le_bytes());
    data.extend_from_slice(&common_prefix_bytes());
    for _ in 0..3 {
        data.extend(7i32.to_le_bytes());
    }
    data.extend(2.5f64.to_le_bytes());
    for _ in 0..3 {
        data.extend(1u16.to_le_bytes());
    }
    for word in [0x0123_4567_u32, 0x89ab_cdef, 0xfedc_ba98, 0x7654_3210] {
        data.extend(word.to_le_bytes());
    }
    for _ in 0..16 {
        data.extend(0x11111111u32.to_le_bytes());
    }
    // IFont 槽 A（StdFont 新对象）。
    data.extend_from_slice(&crate::objects::ole_font::STDFONT_CLASS_ID);
    data.extend(11u32.to_le_bytes());
    data.extend_from_slice(&std_font_bytes());
    // uint32 + int32。
    data.extend(0x22222222u32.to_le_bytes());
    data.extend(8i32.to_le_bytes());
    // IFont 槽 B（空标记）。
    data.extend_from_slice(&[0u8; 16]);
    // uint32 + String + 4×int32。
    data.extend(0x33333333u32.to_le_bytes());
    data.extend_from_slice(&string_bytes("0.1"));
    for _ in 0..4 {
        data.extend(9i32.to_le_bytes());
    }
    // IFont 槽 C（StdFont 新对象）。
    data.extend_from_slice(&crate::objects::ole_font::STDFONT_CLASS_ID);
    data.extend(12u32.to_le_bytes());
    data.extend_from_slice(&std_font_bytes());
    // 尾随 uint32。
    data.extend(0x44444444u32.to_le_bytes());
    data
}

#[test]
fn reads_scalebar_full_body() {
    let data = scalebar_full_bytes();
    let body = read_body(&data, read_scalebar_body_10_1).expect("Scalebar 体");
    assert_eq!(body.version, 1);
    assert_eq!(body.common.name, "装饰物");
    assert_eq!(body.head_ints, [7; 3]);
    assert_eq!(body.bar_double, 2.5);
    assert_eq!(
        body.raw_before_tail,
        [0x0123_4567, 0x89ab_cdef, 0xfedc_ba98, 0x7654_3210]
    );
    assert_eq!(body.raw_tail, [0x11111111; 16]);
    match &body.font_a {
        SlotEntry10_1::Body(font) => {
            assert_eq!(font.weight, 400);
            assert_eq!(font.size_cy_lo, 120000);
        }
        other => panic!("font_a 应为 Body，得到 {other:?}"),
    }
    assert!(matches!(body.font_b, SlotEntry10_1::Null));
    assert_eq!(body.tail_string, "0.1");
    assert!(matches!(body.font_c, SlotEntry10_1::Body(_)));
    assert_eq!(body.last_uint, Some(0x44444444));
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn reads_scalebar_v1_with_legacy_common_prefix_v2() {
    let mut data = scalebar_full_bytes();
    let prefix_start = 20 + 2;
    let envelope_end = prefix_start + common_prefix_bytes().len();
    // 旧文档保存仅降低共同前缀版本，省略缓存包络。
    data[prefix_start..prefix_start + 2].copy_from_slice(&2_u16.to_le_bytes());
    data.drain(envelope_end - 32..envelope_end);
    data.push(0x55);

    let body = read_body(&data, read_scalebar_body_10_1).expect("旧文档 Scalebar 体");
    assert_eq!(body.version, 1);
    assert_eq!(body.common.version, 2);
    assert_eq!(body.common.raw_envelope, None);
    assert_eq!(body.head_ints, [7; 3]);
    assert_eq!(body.last_uint, Some(0x44444444));
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 1);
}

#[test]
fn scalebar_uses_native_signed_version_gate() {
    for version in [i16::MIN, -1, 0, 1] {
        let mut data = scalebar_full_bytes();
        data[20..22].copy_from_slice(&version.to_le_bytes());
        let body = read_body(&data, read_scalebar_body_10_1).unwrap();
        assert_eq!(body.version, version as u16);
        assert_eq!(body.last_uint, Some(0x44444444));
        assert_eq!(body.remaining_bytes, 0);
    }
    for version in [2_i16, i16::MAX] {
        let mut data = scalebar_full_bytes();
        data[20..22].copy_from_slice(&version.to_le_bytes());
        assert!(read_body(&data, read_scalebar_body_10_1).is_err());
    }
}

#[test]
fn scalebar_font_references_use_registered_class() {
    let mut data = scalebar_full_bytes();
    let slot_c = data.len() - 4 - std_font_bytes().len() - 20;
    let slot_b =
        20 + 2 + common_prefix_bytes().len() + 12 + 8 + 6 + 80 + 20 + std_font_bytes().len() + 8;
    let mut reference = [0xa5; 20];
    reference[16..].copy_from_slice(&11_u32.to_le_bytes());
    data.splice(slot_c..data.len() - 4, reference);
    data.splice(slot_b..slot_b + 16, reference);

    let body = read_body(&data, read_scalebar_body_10_1).unwrap();
    let registered = SlotEntry10_1::BackReference {
        class_id: STDFONT_CLASS_ID,
        key: 11,
    };
    assert_eq!(body.font_b, registered);
    assert_eq!(body.font_c, registered);
    assert_eq!(body.last_uint, Some(0x44444444));
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn scalebar_font_slot_unsupported_stops_at_slot_start() {
    let mut data = scalebar_full_bytes();
    // 把槽 A 类标识换成未知类。
    let slot_a_offset = 20 + 2 + common_prefix_bytes().len() + (4 * 3) + 8 + (2 * 3) + 4 * 20;
    replace_entry(&mut data, slot_a_offset, &[0x55; 16], 99);
    let body = read_body(&data, read_scalebar_body_10_1).expect("停止是成功返回");
    match body.font_a {
        SlotEntry10_1::Unsupported { key, .. } => assert_eq!(key, 99),
        other => panic!("应为 Unsupported，得到 {other:?}"),
    }
    assert_eq!(body.mid_pair, [0; 2]);
    assert!(matches!(body.font_b, SlotEntry10_1::Null));
    assert_eq!(body.tail_string, "");
    assert_eq!(body.last_uint, None);
    assert!(matches!(
        body.stop,
        Some(FamilyStop10_1::SlotUnsupported { .. })
    ));
}

/// ScaleText 完整体（版本 3 + 前缀 + 标量段 + TextElement 空标记 +
/// 两个字符串 + NumericFormat 新对象 + 格式串）。
fn scale_text_v3_bytes() -> Vec<u8> {
    let mut data = vec![0xaau8; 16];
    data.extend_from_slice(&9u32.to_le_bytes());
    data.extend(3u16.to_le_bytes());
    data.extend_from_slice(&common_prefix_bytes());
    data.extend(1i32.to_le_bytes());
    data.extend_from_slice(&string_bytes("1:1000"));
    data.extend(2i32.to_le_bytes());
    data.extend(3i32.to_le_bytes());
    // TextElement 槽（空标记）。
    data.extend_from_slice(&[0u8; 16]);
    data.extend_from_slice(&string_bytes("%"));
    data.extend_from_slice(&string_bytes("m"));
    // NumericFormat 槽（新对象）。
    data.extend_from_slice(&NUMERIC_FORMAT_CLASS_ID);
    data.extend(21u32.to_le_bytes());
    data.extend_from_slice(&numeric_format_bytes());
    // 版本 ≥3 格式串。
    data.extend_from_slice(&string_bytes("1:%s"));
    data
}

#[test]
fn reads_scale_text_v3_body() {
    let data = scale_text_v3_bytes();
    let body = read_body(&data, read_scale_text_body_10_1).expect("ScaleText 体");
    assert_eq!(body.version, 3);
    assert_eq!(body.label, "1:1000");
    assert!(body.legacy_text.is_none());
    assert!(matches!(body.text_element, SlotEntry10_1::Null));
    assert_eq!(body.style(), Some(1));
    assert_eq!(body.format(), Some("1:1000"));
    assert_eq!(body.page_units(), Some(2));
    assert_eq!(body.map_units(), Some(3));
    assert_eq!(body.page_unit_label(), Some("%"));
    assert_eq!(body.map_unit_label(), Some("m"));
    assert_eq!(body.separator(), Some("1:%s"));
    match &body.number_format {
        SlotEntry10_1::Body(nf) => assert_eq!(nf.int32s, [1, 2, 3, 4]),
        other => panic!("number_format 应为 NumericFormat，得到 {other:?}"),
    }
    assert_eq!(body.scale_format.as_deref(), Some("1:%s"));
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn scale_text_commits_text_element_key_only_after_complete_read() {
    let mut data = scale_text_v3_bytes().split_off(20);
    let offset = 2 + common_prefix_bytes().len() + 12 + string_bytes("1:1000").len();
    let mut element = TEXT_ELEMENT_CLASS_ID.to_vec();
    element.extend(22_u32.to_le_bytes());
    element.extend(0_u16.to_le_bytes());
    element.extend(0_u16.to_le_bytes());
    element.extend(string_bytes(""));
    element.extend(string_bytes(""));
    element.extend(0_i32.to_le_bytes());
    element.extend([0; 16]);
    element.extend(string_bytes("1:1000"));
    element.extend(0_i32.to_le_bytes());
    let symbol_offset = offset + element.len();
    element.extend([0; 32]);
    data.splice(offset..offset + 16, element);

    let mut reader = Reader::new(&data[..data.len() - 1]);
    let mut table = RefTable10_1::new();
    table.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID);
    assert!(read_scale_text_body_10_1(&mut reader, 4096, &mut table, 9).is_err());
    assert_eq!(reader.position(), 0);
    assert!(!table.contains(22));

    let mut reader = Reader::new(&data);
    let body = read_scale_text_body_10_1(&mut reader, 4096, &mut table, 9).unwrap();
    assert!(matches!(body.text_element, SlotEntry10_1::Body(_)));
    assert_eq!(body.stop, None);
    assert_eq!(reader.position(), data.len());
    assert_eq!(table.registered_class(22), Some(TEXT_ELEMENT_CLASS_ID));

    data.splice(
        symbol_offset..symbol_offset + 16,
        backref_header(&[0xab; 16], 23),
    );
    let mut reader = Reader::new(&data);
    let mut table = RefTable10_1::new();
    table.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID);
    let body = read_scale_text_body_10_1(&mut reader, 4096, &mut table, 9).unwrap();
    assert!(matches!(
        body.stop,
        Some(FamilyStop10_1::SlotUnsupported { key: 22, .. })
    ));
    assert_eq!(body.page_unit_label(), None);
    assert_eq!(body.map_unit_label(), None);
    assert_eq!(reader.position(), offset);
    assert_eq!(table.len(), 1);
}

#[test]
fn scale_text_and_filled_scalebar_read_fraction_format() {
    use crate::objects::number_format::FRACTION_FORMAT_CLASS_ID;

    let mut format = backref_header(&FRACTION_FORMAT_CLASS_ID, 21);
    format.extend(1_u16.to_le_bytes());
    format.extend([0; 8]);

    let mut data = scale_text_v3_bytes();
    let offset = data
        .windows(16)
        .position(|part| part == NUMERIC_FORMAT_CLASS_ID)
        .unwrap();
    data.splice(
        offset..offset + 20 + numeric_format_bytes().len(),
        format.clone(),
    );
    let body = read_body(&data, read_scale_text_body_10_1).unwrap();
    assert!(matches!(
        body.other_number_format.as_deref(),
        Some(NumberFormatSlot10_1::FractionFormat(_))
    ));
    assert_eq!(body.scale_format.as_deref(), Some("1:%s"));
    assert_eq!(body.remaining_bytes, 0);

    let mut reader = Reader::new(&data[..data.len() - 1]);
    reader.read_bytes(20).unwrap();
    let mut table = RefTable10_1::new();
    assert!(read_scale_text_body_10_1(&mut reader, 4096, &mut table, 9).is_err());
    assert_eq!(reader.position(), 20);
    assert!(!table.contains(21));

    let mut data = subclass_full_bytes(6);
    // 基类数字格式槽之后保留 v3–v6 共 16 字节，派生中尾段固定 84 字节。
    let offset = data.len() - 84 - 16 - 16;
    data.splice(offset..offset + 16, format);
    let body = read_body(&data, |r, m, t, k| {
        read_scalebar_subclass_body_10_1(r, m, t, k, ScalebarSubclassKind10_1::SingleDivision)
    })
    .unwrap();
    assert!(matches!(
        body.other_number_format.as_deref(),
        Some(NumberFormatSlot10_1::FractionFormat(_))
    ));
    assert_eq!(body.bar_height(), Some(13.0));
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn scale_text_signed_versions_consume_legacy_body() {
    for version in [0x8000_u16, 0xffff, 0, 1] {
        let mut data = version.to_le_bytes().to_vec();
        data.extend(common_prefix_bytes());
        data.extend(string_bytes("旧比例尺"));
        data.extend([0; 16]);
        data.extend(1_i32.to_le_bytes());
        data.extend(string_bytes("1:1000"));
        data.extend(2_i32.to_le_bytes());
        data.extend(3_i32.to_le_bytes());
        data.extend((-17_i32).to_le_bytes());
        let end = data.len();
        data.push(0xa5);

        let mut table = RefTable10_1::new();
        table.register_new_class(30, crate::maps::map_object::MAP_CLASS_ID);
        let mut reader = Reader::new(&data[..end - 1]);
        assert!(read_scale_text_body_10_1(&mut reader, 4096, &mut table, 9).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(table.len(), 1);

        let mut reader = Reader::new(&data);
        let body = read_scale_text_body_10_1(&mut reader, 4096, &mut table, 9).unwrap();
        assert_eq!(body.version, version);
        assert_eq!(body.legacy_text.as_deref(), Some("旧比例尺"));
        assert_eq!(body.legacy_discard, Some(-17));
        assert_eq!(body.separator(), None);
        assert_eq!(body.page_unit_label(), None);
        assert_eq!(body.map_unit_label(), None);
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), [0xa5]);
    }
}

#[test]
fn rejects_scale_text_version_out_of_range() {
    let mut data = scale_text_v3_bytes();
    data[20] = 4;
    assert!(read_body(&data, read_scale_text_body_10_1).is_err());
}
