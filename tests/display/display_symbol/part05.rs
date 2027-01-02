//! 第二轮 DisplayCore 符号族补测：版本门拒绝、负/超限计数、逐字节截断回退与嵌套停止。
//!
//! 全部使用合成输入验证读取器自身契约（游标与登记表事务性、版本上限、循环限额），
//! 不代表目标软件运行验证或真实样本全族覆盖。

use super::common::*;
use mxd2qgz::objects::display_symbol::DisplaySlotKind10_1;
use mxd2qgz::objects::ole_font::STDFONT_CLASS_ID;

/// 断言给定完整输入在每一个截断长度 `0..full.len()` 上均返回 `UnexpectedEof`，
/// 且调用者游标与登记表均未修改。
fn assert_truncation_rollback<T: std::fmt::Debug>(
    full: &[u8],
    mut parse: impl FnMut(&mut Reader<'_>, &mut RefTable10_1) -> std::io::Result<T>,
) {
    for len in 0..full.len() {
        let mut reader = Reader::new(&full[..len]);
        let mut table = RefTable10_1::new();
        let err = parse(&mut reader, &mut table).unwrap_err();
        assert_eq!(
            err.kind(),
            ErrorKind::UnexpectedEof,
            "截断长度 {len}/{} 期望 UnexpectedEof",
            full.len()
        );
        assert_eq!(reader.position(), 0, "截断长度 {len} 游标未回退");
        assert!(table.is_empty(), "截断长度 {len} 登记表未回退");
    }
}

/// 断言给定版本短整数（含超上限与负位模式）均返回 `InvalidData` 且游标/登记表不变。
fn assert_invalid_versions<T: std::fmt::Debug>(
    versions: &[u16],
    mut parse: impl FnMut(&mut Reader<'_>, &mut RefTable10_1) -> std::io::Result<T>,
) {
    for &version in versions {
        let bytes = version.to_le_bytes();
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let err = parse(&mut reader, &mut table).unwrap_err();
        assert_eq!(
            err.kind(),
            ErrorKind::InvalidData,
            "版本 {version} 期望 InvalidData"
        );
        assert_eq!(reader.position(), 0, "版本 {version} 游标未回退");
        assert!(table.is_empty(), "版本 {version} 登记表未回退");
    }
}

#[test]
fn multi_layer_line_version_gates_limits_and_truncation() {
    assert_invalid_versions(&[3, 0xffff], |r, t| {
        read_multi_layer_line_symbol_body_10_1(r, 1024, t, 1, MAX_SYMBOL_NESTING_DEPTH)
    });

    // 负计数与超限计数。
    for count in [-1_i32, 5_i32] {
        let mut bytes = 2_u16.to_le_bytes().to_vec();
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend(0_i32.to_le_bytes());
        push_count(&mut bytes, count);
        let mut reader = Reader::new(&bytes);
        let mut table = RefTable10_1::new();
        let err = read_multi_layer_line_symbol_body_10_1(
            &mut reader,
            4,
            &mut table,
            2,
            MAX_SYMBOL_NESTING_DEPTH,
        )
        .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidData);
        assert_eq!(reader.position(), 0);
        assert!(table.is_empty());
    }

    // 完整 v2 体逐字节截断回退（含嵌套 SimpleLineSymbol）。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    push_count(&mut bytes, 1);
    push_entry(&mut bytes, &SIMPLE_LINE_SYMBOL_CLASS_ID, 301);
    bytes.extend(1_u16.to_le_bytes());
    push_null(&mut bytes);
    bytes.extend(2.0_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_count(&mut bytes, 7);
    push_count(&mut bytes, 9);
    push_string(&mut bytes, "L1");
    assert_truncation_rollback(&bytes, |r, t| {
        read_multi_layer_line_symbol_body_10_1(r, 1024, t, 3, MAX_SYMBOL_NESTING_DEPTH)
    });
}

#[test]
fn multi_layer_marker_version_gates_limits_and_truncation() {
    assert_invalid_versions(&[4, 0x8000], |r, t| {
        read_multi_layer_marker_symbol_body_10_1(r, 1024, t, 10, MAX_SYMBOL_NESTING_DEPTH)
    });

    // 构建最小 v1 / v2 / v3 体：检验 MarkerBackground 与 strings 的版本门。
    let make_body = |version: u16| {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(2_i32.to_le_bytes());
        for value in [1.0_f64, 2.0, 3.0, 4.0] {
            bytes.extend(value.to_le_bytes());
        }
        push_null(&mut bytes); // color
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend(0.0_f64.to_le_bytes());
        push_null(&mut bytes); // symbol
        push_count(&mut bytes, 1);
        push_entry(&mut bytes, &SIMPLE_MARKER_SYMBOL_CLASS_ID, 311);
        bytes.extend(sms_body_v1());
        push_count(&mut bytes, 5);
        push_count(&mut bytes, 6);
        if version >= 2 {
            push_null(&mut bytes); // MarkerBackground
        }
        if version >= 3 {
            push_string(&mut bytes, "M1");
        }
        bytes
    };

    let v1 = make_body(1);
    let mut r = Reader::new(&v1);
    let parsed_v1 = read_multi_layer_marker_symbol_body_10_1(
        &mut r,
        1024,
        &mut RefTable10_1::new(),
        11,
        MAX_SYMBOL_NESTING_DEPTH,
    )
    .unwrap();
    assert_eq!(parsed_v1.marker_background, None);
    assert_eq!(parsed_v1.strings, None);
    assert_eq!(r.position(), v1.len());

    let v2 = make_body(2);
    let mut r = Reader::new(&v2);
    let parsed_v2 = read_multi_layer_marker_symbol_body_10_1(
        &mut r,
        1024,
        &mut RefTable10_1::new(),
        12,
        MAX_SYMBOL_NESTING_DEPTH,
    )
    .unwrap();
    assert!(parsed_v2.marker_background.is_some());
    assert_eq!(parsed_v2.strings, None);
    assert_eq!(r.position(), v2.len());

    let v3 = make_body(3);
    assert_truncation_rollback(&v3, |r, t| {
        read_multi_layer_marker_symbol_body_10_1(r, 1024, t, 13, MAX_SYMBOL_NESTING_DEPTH)
    });

    // 负计数与超限计数。
    for count in [-2_i32, 3_i32] {
        let mut bytes = 3_u16.to_le_bytes().to_vec();
        bytes.extend([0_u8; 8]);
        bytes.extend([0_u8; 32]);
        push_null(&mut bytes);
        bytes.extend([0_u8; 12]);
        push_null(&mut bytes);
        push_count(&mut bytes, count);
        let mut r = Reader::new(&bytes);
        let mut t = RefTable10_1::new();
        assert_eq!(
            read_multi_layer_marker_symbol_body_10_1(
                &mut r,
                2,
                &mut t,
                14,
                MAX_SYMBOL_NESTING_DEPTH
            )
            .unwrap_err()
            .kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(r.position(), 0);
        assert!(t.is_empty());
    }
}

#[test]
fn multi_layer_fill_version_gates_stop_limits_and_truncation() {
    assert_invalid_versions(&[3, 0xfffe], |r, t| {
        read_multi_layer_fill_symbol_body_10_1(r, 1024, t, 20, MAX_SYMBOL_NESTING_DEPTH)
    });

    // 未知填充层停止于槽位起点，后续数组与串未消费。
    let unknown = [0xc4_u8; 16];
    let mut stop_bytes = 2_u16.to_le_bytes().to_vec();
    stop_bytes.extend([0_u8; 8]);
    push_null(&mut stop_bytes);
    push_count(&mut stop_bytes, 1);
    let slot_start = stop_bytes.len();
    push_entry(&mut stop_bytes, &unknown, 921);
    let mut r = Reader::new(&stop_bytes);
    let mut t = RefTable10_1::new();
    let res =
        read_multi_layer_fill_symbol_body_10_1(&mut r, 1024, &mut t, 21, MAX_SYMBOL_NESTING_DEPTH)
            .unwrap();
    assert!(matches!(
        res.stop,
        Some(SymbolStop10_1::Slot {
            kind: DisplaySlotKind10_1::FillSymbol,
            key: 921,
            ..
        })
    ));
    assert_eq!(res.ints_50, None);
    assert_eq!(res.strings, None);
    assert_eq!(r.position(), slot_start);
    assert!(t.is_empty());

    // 负计数与超限计数。
    for count in [-1_i32, 4_i32] {
        let mut bytes = 2_u16.to_le_bytes().to_vec();
        bytes.extend([0_u8; 8]);
        push_null(&mut bytes);
        push_count(&mut bytes, count);
        let mut r = Reader::new(&bytes);
        let mut t = RefTable10_1::new();
        assert_eq!(
            read_multi_layer_fill_symbol_body_10_1(&mut r, 3, &mut t, 22, MAX_SYMBOL_NESTING_DEPTH)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(r.position(), 0);
        assert!(t.is_empty());
    }

    // 完整 v2 体逐字节截断回退（含 SimpleFillSymbol 嵌套）。
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    push_null(&mut bytes);
    push_count(&mut bytes, 1);
    push_entry(&mut bytes, &SIMPLE_FILL_SYMBOL_CLASS_ID, 321);
    bytes.extend(1_u16.to_le_bytes());
    push_null(&mut bytes);
    push_null(&mut bytes);
    bytes.extend([0_u8; 12]);
    push_count(&mut bytes, 8);
    push_count(&mut bytes, 9);
    push_string(&mut bytes, "F1");
    assert_truncation_rollback(&bytes, |r, t| {
        read_multi_layer_fill_symbol_body_10_1(r, 1024, t, 23, MAX_SYMBOL_NESTING_DEPTH)
    });
}

#[test]
fn character_marker_version_gates_and_truncation() {
    assert_invalid_versions(&[5, 0xffff], |r, t| {
        read_character_marker_symbol_body_10_1(r, 1024, t, 30)
    });

    let mut bytes = 4_u16.to_le_bytes().to_vec();
    push_null(&mut bytes); // color
    bytes.extend(65_i32.to_le_bytes()); // char code
    for value in [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes()); // version > 1 short
    push_string(&mut bytes, "Arial");
    for _ in 0..4 {
        bytes.extend(0_i32.to_le_bytes());
    }
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    push_entry(&mut bytes, &STDFONT_CLASS_ID, 331);
    bytes.extend(std_font_body());
    assert_truncation_rollback(&bytes, |r, t| {
        read_character_marker_symbol_body_10_1(r, 1024, t, 31)
    });
}

#[test]
fn picture_marker_version_type_blob_limits_and_truncation() {
    // 仅版本 > 9 返回 InvalidData（负有符号版本走历史分支）。
    assert_invalid_versions(&[10, 100], |r, t| {
        read_picture_marker_symbol_body_10_1(r, 1024, t, 40)
    });

    // v9 图像类型越界（0 与 4）拒绝。
    for image_type in [0_i32, 4_i32] {
        let mut bytes = 9_u16.to_le_bytes().to_vec();
        bytes.extend(image_type.to_le_bytes());
        bytes.extend(0_i32.to_le_bytes());
        let mut r = Reader::new(&bytes);
        let mut t = RefTable10_1::new();
        assert_eq!(
            read_picture_marker_symbol_body_10_1(&mut r, 1024, &mut t, 41)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(r.position(), 0);
        assert!(t.is_empty());
    }

    // v9 类型 2 负位图尺寸与超 max_bytes 拒绝。
    for blob_size in [-1_i32, 9_i32] {
        let mut bytes = 9_u16.to_le_bytes().to_vec();
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend(blob_size.to_le_bytes());
        let mut r = Reader::new(&bytes);
        let mut t = RefTable10_1::new();
        assert_eq!(
            read_picture_marker_symbol_body_10_1(&mut r, 8, &mut t, 42)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(r.position(), 0);
        assert!(t.is_empty());
    }

    // v9 类型 2 完整体逐字节截断回退。
    let mut bytes = 9_u16.to_le_bytes().to_vec();
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend([0xde_u8, 0xad, 0xbe]);
    for _ in 0..3 {
        push_null(&mut bytes);
    }
    bytes.extend([0_u8; 48]); // 6 doubles
    bytes.extend([0_u8; 8]); // 2 int32s
    bytes.push(1);
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend([0_u8; 6]); // 3 shorts
    assert_truncation_rollback(&bytes, |r, t| {
        read_picture_marker_symbol_body_10_1(r, 1024, t, 43)
    });
}

#[test]
fn picture_line_and_arrow_marker_version_gates_and_truncation() {
    assert_invalid_versions(&[2, 99], |r, t| {
        read_picture_line_symbol_body_10_1(r, 1024, t, 50)
    });
    let mut pic_line = 1_u16.to_le_bytes().to_vec();
    pic_line.push(1);
    pic_line.extend(2.0_f64.to_le_bytes());
    pic_line.extend(3.0_f64.to_le_bytes());
    push_null(&mut pic_line);
    assert_truncation_rollback(&pic_line, |r, t| {
        read_picture_line_symbol_body_10_1(r, 1024, t, 51)
    });

    assert_invalid_versions(&[3, 99], |r, t| {
        read_arrow_marker_symbol_body_10_1(r, 1024, t, 52)
    });
    let mut arrow_v1 = 1_u16.to_le_bytes().to_vec();
    push_null(&mut arrow_v1);
    arrow_v1.extend([0_u8; 24]); // 3 doubles
    arrow_v1.extend([0_u8; 12]); // 3 int32s
    arrow_v1.extend([0_u8; 16]); // 2 doubles
    let mut r = Reader::new(&arrow_v1);
    let parsed =
        read_arrow_marker_symbol_body_10_1(&mut r, 1024, &mut RefTable10_1::new(), 53).unwrap();
    assert_eq!(parsed.short_c4, None);
    assert_eq!(r.position(), arrow_v1.len());

    let mut arrow_v2 = 2_u16.to_le_bytes().to_vec();
    arrow_v2.extend_from_slice(&arrow_v1[2..]);
    arrow_v2.extend(0x1234_u16.to_le_bytes());
    assert_truncation_rollback(&arrow_v2, |r, t| {
        read_arrow_marker_symbol_body_10_1(r, 1024, t, 54)
    });
}

#[test]
fn fill_family_version_gates_stops_and_truncation() {
    // LineFillSymbol
    assert_invalid_versions(&[2, 0xffff], |r, t| {
        read_line_fill_symbol_body_10_1(r, 1024, t, 60, MAX_SYMBOL_NESTING_DEPTH)
    });
    let mut line_fill = 1_u16.to_le_bytes().to_vec();
    push_null(&mut line_fill);
    push_null(&mut line_fill);
    push_null(&mut line_fill);
    line_fill.extend([0_u8; 24]);
    line_fill.extend([0_u8; 8]);
    assert_truncation_rollback(&line_fill, |r, t| {
        read_line_fill_symbol_body_10_1(r, 1024, t, 61, MAX_SYMBOL_NESTING_DEPTH)
    });

    // LineFillSymbol 第二个符号槽未知类停止。
    let unknown = [0xd1_u8; 16];
    let mut stop_bytes = 1_u16.to_le_bytes().to_vec();
    push_null(&mut stop_bytes);
    push_null(&mut stop_bytes);
    let slot_start = stop_bytes.len();
    push_entry(&mut stop_bytes, &unknown, 961);
    let mut r = Reader::new(&stop_bytes);
    let res = read_line_fill_symbol_body_10_1(
        &mut r,
        1024,
        &mut RefTable10_1::new(),
        62,
        MAX_SYMBOL_NESTING_DEPTH,
    )
    .unwrap();
    assert!(matches!(
        res.stop,
        Some(SymbolStop10_1::Slot {
            kind: DisplaySlotKind10_1::Symbol,
            key: 961,
            ..
        })
    ));
    assert_eq!(r.position(), slot_start);

    // MarkerFillSymbol
    assert_invalid_versions(&[2, 0xffff], |r, t| {
        read_marker_fill_symbol_body_10_1(r, 1024, t, 63, MAX_SYMBOL_NESTING_DEPTH)
    });
    let mut marker_fill = 1_u16.to_le_bytes().to_vec();
    marker_fill.extend([0_u8; 4]);
    marker_fill.extend([0_u8; 32]);
    push_null(&mut marker_fill);
    push_null(&mut marker_fill);
    push_null(&mut marker_fill);
    marker_fill.extend([0_u8; 16]);
    assert_truncation_rollback(&marker_fill, |r, t| {
        read_marker_fill_symbol_body_10_1(r, 1024, t, 64, MAX_SYMBOL_NESTING_DEPTH)
    });

    // GradientFillSymbol
    assert_invalid_versions(&[2, 0xffff], |r, t| {
        read_gradient_fill_symbol_body_10_1(r, 1024, t, 65, MAX_SYMBOL_NESTING_DEPTH)
    });
    let mut gradient_fill = 1_u16.to_le_bytes().to_vec();
    push_null(&mut gradient_fill);
    push_null(&mut gradient_fill);
    push_null(&mut gradient_fill);
    gradient_fill.extend([0_u8; 8]);
    gradient_fill.extend([0_u8; 4]);
    gradient_fill.extend([0_u8; 8]);
    gradient_fill.extend([0_u8; 12]);
    assert_truncation_rollback(&gradient_fill, |r, t| {
        read_gradient_fill_symbol_body_10_1(r, 1024, t, 66, MAX_SYMBOL_NESTING_DEPTH)
    });

    // DotDensityFillSymbol
    assert_invalid_versions(&[2, 0xffff], |r, t| {
        read_dot_density_fill_symbol_body_10_1(r, 1024, t, 67, MAX_SYMBOL_NESTING_DEPTH)
    });
    for count in [-1_i32, 3_i32] {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.push(0);
        bytes.extend([0_u8; 8]);
        bytes.push(0);
        push_null(&mut bytes);
        push_null(&mut bytes);
        bytes.extend([0_u8; 12]);
        bytes.extend([0_u8; 8]);
        bytes.push(0);
        push_count(&mut bytes, count);
        let mut r = Reader::new(&bytes);
        let mut t = RefTable10_1::new();
        assert_eq!(
            read_dot_density_fill_symbol_body_10_1(&mut r, 2, &mut t, 68, MAX_SYMBOL_NESTING_DEPTH)
                .unwrap_err()
                .kind(),
            ErrorKind::InvalidData
        );
        assert_eq!(r.position(), 0);
        assert!(t.is_empty());
    }
    let mut dot = 1_u16.to_le_bytes().to_vec();
    dot.push(1);
    dot.extend(2.0_f64.to_le_bytes());
    dot.push(0);
    push_null(&mut dot);
    push_null(&mut dot);
    dot.extend([0_u8; 12]);
    dot.extend(3.0_f64.to_le_bytes());
    dot.push(1);
    push_count(&mut dot, 1);
    push_entry(&mut dot, &SIMPLE_MARKER_SYMBOL_CLASS_ID, 369);
    dot.extend(sms_body_v1());
    push_count(&mut dot, 42);
    push_null(&mut dot);
    assert_truncation_rollback(&dot, |r, t| {
        read_dot_density_fill_symbol_body_10_1(r, 1024, t, 69, MAX_SYMBOL_NESTING_DEPTH)
    });
}
