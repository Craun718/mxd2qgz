use super::*;

/// 比例尺子类完身体（SingleDivision：中段 1 个填充槽）。
pub(super) fn subclass_full_bytes(base_version: i16) -> Vec<u8> {
    let mut data = vec![0xaau8; 16];
    data.extend_from_slice(&9u32.to_le_bytes());
    data.extend(1u16.to_le_bytes()); // 自身版本
    data.extend(base_version.to_le_bytes()); // 基类版本
    data.extend_from_slice(&common_prefix_bytes());
    data.extend(1.0f64.to_le_bytes()); // −0x17c
    for _ in 0..3 {
        data.extend(2u16.to_le_bytes()); // −0x174..−0x170
    }
    data.extend(3i32.to_le_bytes()); // −0x16c
    data.extend_from_slice(&string_bytes("#,##0")); // −0x168
    data.extend(4i32.to_le_bytes()); // −0x164
    data.extend(5.0f64.to_le_bytes()); // −0x15c
    data.extend_from_slice(&[0u8; 16]); // TextSymbol 槽 −0x154（空标记）
    data.extend(6i32.to_le_bytes()); // −0x150
    if base_version < 2 {
        data.extend(42i32.to_le_bytes());
    }
    data.extend(7i32.to_le_bytes()); // −0x148
    data.extend(8.0f64.to_le_bytes()); // −0x144
    data.extend_from_slice(&[0u8; 16]); // TextSymbol 槽 −0x13c（空标记）
    if base_version >= 2 {
        data.extend_from_slice(&[0u8; 16]); // NumberFormat 槽。
    }
    if base_version >= 3 {
        data.extend(9i32.to_le_bytes());
    }
    if base_version >= 4 {
        data.extend(10.0f64.to_le_bytes());
    }
    if base_version >= 5 {
        data.extend(11u16.to_le_bytes());
    }
    if base_version >= 6 {
        data.extend(12u16.to_le_bytes()); // −0xba（≥6）
    }
    // 中段：版本 1 + double + 1 个 IFillSymbol 槽（空标记）。
    data.extend(1u16.to_le_bytes());
    data.extend(13.0f64.to_le_bytes());
    data.extend_from_slice(&[0u8; 16]);
    // 尾段：版本 2 + 2 个 ILineSymbol 槽（空标记）+ double ×2 + int32 ×2。
    data.extend(2u16.to_le_bytes());
    data.extend_from_slice(&[0u8; 16]);
    data.extend_from_slice(&[0u8; 16]);
    data.extend(14.0f64.to_le_bytes());
    data.extend(15.0f64.to_le_bytes());
    data.extend(16i32.to_le_bytes());
    data.extend(17i32.to_le_bytes());
    data
}

fn subclass_full_bytes_two_fills() -> Vec<u8> {
    let data = subclass_full_bytes(6);
    // 在中段填充槽后再补一个填充槽（Hollow/Alt/DblAlt 共 2 个）。
    // 尾段总长：版本 2 + 两符号槽 16×2 + double ×2 + int32 ×2 = 58；
    // 第二个填充槽插在尾段起点（即首个填充槽之后）。
    let insert_at = data.len() - 58;
    let mut out = Vec::new();
    out.extend_from_slice(&data[..insert_at]);
    out.extend_from_slice(&[0u8; 16]); // 第二个填充槽
    out.extend_from_slice(&data[insert_at..]);
    out
}

#[test]
fn filled_scale_bar_reads_negative_base_versions_with_legacy_fields() {
    for version in [i16::MIN, -1, 0] {
        let body = read_body(
            &subclass_full_bytes(version),
            |reader, limit, table, key| {
                read_scalebar_subclass_body_10_1(
                    reader,
                    limit,
                    table,
                    key,
                    ScalebarSubclassKind10_1::SingleDivision,
                )
            },
        )
        .unwrap();
        assert_eq!(body.stop, None);
        assert_eq!(body.base_version, version as u16);
        assert_eq!(body.legacy_discard, Some(42));
        assert_eq!(body.division(), Some(1.0));
        assert_eq!(body.tail_short_a, None);
        assert_eq!(body.bar_height(), Some(13.0));
        assert_eq!(body.tail_version, Some(2));
    }
}

#[test]
fn filled_scale_bar_uses_signed_subclass_versions() {
    let mut bytes = subclass_full_bytes(6);
    let tail = bytes.len() - 58;
    let mid = tail - 26;
    bytes[20..22].copy_from_slice(&(-1_i16).to_le_bytes());
    bytes[mid..mid + 2].copy_from_slice(&i16::MIN.to_le_bytes());
    bytes[tail..tail + 2].copy_from_slice(&(-1_i16).to_le_bytes());
    bytes.truncate(bytes.len() - 4);
    bytes.splice(tail + 2..tail + 2, 1_u16.to_le_bytes());

    let body = read_body(&bytes, |reader, limit, table, key| {
        read_scalebar_subclass_body_10_1(
            reader,
            limit,
            table,
            key,
            ScalebarSubclassKind10_1::SingleDivision,
        )
    })
    .unwrap();
    assert_eq!(body.stop, None);
    assert_eq!(body.version, u16::MAX);
    assert_eq!(body.mid_version, Some(0x8000));
    assert_eq!(body.tail_version, Some(u16::MAX));
    assert_eq!(body.legacy_flag, Some(1));
    assert_eq!(body.tail_ints, Some([16, 5]));
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn filled_scale_bar_v5_reads_one_short_before_subclass_fields() {
    let data = subclass_full_bytes(5);
    let body = read_body(&data, |reader, limit, table, key| {
        read_scalebar_subclass_body_10_1(
            reader,
            limit,
            table,
            key,
            ScalebarSubclassKind10_1::SingleDivision,
        )
    })
    .expect("SingleDivision v5 体");
    assert_eq!(body.stop, None);
    assert_eq!(body.base_version, 5);
    assert_eq!(body.tail_short_a, Some(11));
    assert_eq!(body.uses_custom_anchor_offset(), Some(true));
    assert_eq!(body.use_fraction_characters(), None);
    assert_eq!(body.bar_height(), Some(13.0));
    assert_eq!(body.tail_version, Some(2));
}

#[test]
fn reads_single_division_full_body() {
    let data = subclass_full_bytes(6);
    let body = read_body(&data, |r, m, t, k| {
        read_scalebar_subclass_body_10_1(r, m, t, k, ScalebarSubclassKind10_1::SingleDivision)
    })
    .expect("SingleDivision 体");
    assert_eq!(body.version, 1);
    assert_eq!(body.base_version, 6);
    assert_eq!(body.base_number_string, "#,##0");
    assert_eq!(body.tail_int32, Some(9));
    assert_eq!(body.tail_double, Some(10.0));
    assert_eq!(body.division(), Some(10.0));
    assert_eq!(body.tail_short_a, Some(11));
    assert_eq!(body.tail_short_b, Some(12));
    assert_eq!(body.use_fraction_characters(), Some(true));
    assert_eq!(body.mid_version, Some(1));
    assert_eq!(body.mid_double, Some(13.0));
    assert_eq!(body.bar_height(), Some(13.0));
    assert_eq!(body.fill_symbols.len(), 1);
    assert_eq!(body.tail_version, Some(2));
    assert!(body.legacy_flag.is_none());
    assert_eq!(body.line_symbols.len(), 2);
    assert_eq!(body.tail_doubles, Some([14.0, 15.0]));
    assert_eq!(body.tail_ints, Some([16, 17]));
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn filled_scalebar_stops_at_incomplete_symbol_headers() {
    use crate::objects::display_symbol::SIMPLE_LINE_SYMBOL_CLASS_ID;
    let fixture = subclass_full_bytes(6);
    let tail = fixture.len() - 58;
    let label = 24 + common_prefix_bytes().len() + 8 + 6 + 4 + string_bytes("#,##0").len() + 4 + 8;
    for (offset, class_id, kind) in [
        (label, TEXT_SYMBOL_CLASS_ID, None),
        (tail - 16, [0x77; 16], Some(DisplaySlotKind10_1::FillSymbol)),
        (
            tail + 18,
            SIMPLE_LINE_SYMBOL_CLASS_ID,
            Some(DisplaySlotKind10_1::LineSymbol),
        ),
    ] {
        let mut data = fixture.clone();
        let mut entry = backref_header(&class_id, 55);
        if class_id != [0x77; 16] {
            entry.extend(1u16.to_le_bytes());
            entry.extend(backref_header(&[0x77; 16], 56));
        }
        data.splice(offset..offset + 16, entry);
        read_body(&data, |r, m, t, k| {
            let before = t.clone();
            let body = read_scalebar_subclass_body_10_1(
                r,
                m,
                t,
                k,
                ScalebarSubclassKind10_1::SingleDivision,
            )?;
            match kind {
                None => assert!(matches!(
                    body.stop,
                    Some(FamilyStop10_1::SlotUnsupported { key: 55, .. })
                )),
                Some(DisplaySlotKind10_1::FillSymbol) => assert!(matches!(
                    body.stop,
                    Some(FamilyStop10_1::ScalebarSymbol(SymbolStop10_1::Slot {
                        key: 55,
                        kind: DisplaySlotKind10_1::FillSymbol,
                        ..
                    }))
                )),
                _ => assert!(matches!(
                    body.stop,
                    Some(FamilyStop10_1::ScalebarSymbol(
                        SymbolStop10_1::NestedIncomplete { key: 55, .. }
                    ))
                )),
            }
            assert_eq!(r.position(), offset);
            assert_eq!(*t, before);
            assert!(body.tail_ints.is_none());
            assert!(body.scale_mark_properties().is_none());
            Ok(())
        })
        .unwrap();
    }
}

#[test]
fn legacy_scalebar_tail_leaves_successor_unread() {
    for (version, flag, expected) in [(0_u16, 0_u16, 0), (1, 0xffff, 5)] {
        let mut data = subclass_full_bytes(6);
        let start = data.len() - 58;
        data.truncate(data.len() - 4);
        data.splice(
            start..start + 2,
            version.to_le_bytes().into_iter().chain(flag.to_le_bytes()),
        );
        let body = read_body(&data, |r, m, t, k| {
            read_scalebar_subclass_body_10_1(r, m, t, k, ScalebarSubclassKind10_1::SingleDivision)
        })
        .unwrap();
        assert_eq!(body.tail_ints, Some([16, expected]));
        assert_eq!(
            body.scale_mark_properties().unwrap().mark_frequency,
            expected
        );
        data.pop();
        assert!(
            read_body(&data, |r, m, t, k| {
                read_scalebar_subclass_body_10_1(
                    r,
                    m,
                    t,
                    k,
                    ScalebarSubclassKind10_1::SingleDivision,
                )
            })
            .is_err()
        );
        data.extend([0, 0xde, 0xad, 0xbe, 0xef]);
        let body = read_body(&data, |r, m, t, k| {
            read_scalebar_subclass_body_10_1(r, m, t, k, ScalebarSubclassKind10_1::SingleDivision)
        })
        .unwrap();
        assert_eq!(body.remaining_bytes, 4);
    }
}

#[test]
fn reads_hollow_with_two_fill_slots() {
    let data = subclass_full_bytes_two_fills();
    let body = read_body(&data, |r, m, t, k| {
        read_scalebar_subclass_body_10_1(r, m, t, k, ScalebarSubclassKind10_1::Hollow)
    })
    .expect("Hollow 体");
    assert_eq!(body.fill_symbols.len(), 2);
    assert_eq!(body.stop, None);
    assert_eq!(body.remaining_bytes, 0);
}

#[test]
fn rejects_subclass_version_out_of_range() {
    // 自身版本 >1。
    let mut data = subclass_full_bytes(6);
    data[20] = 2;
    assert!(
        read_body(&data, |r, m, t, k| {
            read_scalebar_subclass_body_10_1(r, m, t, k, ScalebarSubclassKind10_1::Alternating)
        })
        .is_err()
    );
    // 基类版本 >6。
    let mut data = subclass_full_bytes(6);
    data[22] = 7;
    assert!(
        read_body(&data, |r, m, t, k| {
            read_scalebar_subclass_body_10_1(r, m, t, k, ScalebarSubclassKind10_1::Alternating)
        })
        .is_err()
    );
}
