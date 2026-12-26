//! CmykColor 投影与 DisplayLib.dll `CmykToRgb` 换算的合成输入测试。
//!
//! 公式来自 DisplayLib.dll 10.1.0.3035 `0x6ed7a100` 的静态反编译（证据见
//! `docs/arcmap-10.1-display-tails.md`「CmykColor 字节序与 RGB 换算」），
//! 期望值按该反编译手算；未在 ArcMap / QGIS 中人工核对。

use mxd2qgz::model::Color;
use mxd2qgz::objects::display_color::{
    CMYK_COLOR_CLASS_ID, CmykColorBody10_1, ColorBody10_1, ColorSlot10_1, CoreColorBody10_1,
    read_color_slot_10_1,
};
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use mxd2qgz::style_projection::{cmyk_to_rgb, project_color};

fn core(packed: Option<u32>, doubles: Option<[f64; 3]>, complement: u8) -> CoreColorBody10_1 {
    CoreColorBody10_1 {
        key: 1,
        version_outer: 2,
        version_inner: 1,
        branch_flag: u8::from(packed.is_some()),
        doubles,
        packed_rgb_raw: packed,
        trailing_byte: 0,
        complement_byte_raw: complement,
    }
}

fn cmyk_slot(
    version: u16,
    cmyk_raw: Option<u32>,
    core: Option<CoreColorBody10_1>,
    complement: Option<u8>,
) -> ColorSlot10_1 {
    ColorSlot10_1::Color {
        class_id: CMYK_COLOR_CLASS_ID,
        body: ColorBody10_1::Cmyk(Box::new(CmykColorBody10_1 {
            key: 1,
            version,
            byte_10: (version >= 2).then_some(0),
            string_flag: (version >= 2).then_some(0),
            string: None,
            string_short: None,
            cmyk_raw,
            byte_24: complement.map(|_| 0),
            complement_byte_raw: complement,
            core,
        })),
    }
}

/// 版本 ≤2 的 packed 共享核心（`IColor.RGB` 低三字节为 B、G、R）。
fn legacy_packed(r: u8, g: u8, b: u8) -> ColorSlot10_1 {
    let packed = u32::from(r) | u32::from(g) << 8 | u32::from(b) << 16;
    cmyk_slot(2, None, Some(core(Some(packed), None, 0)), None)
}

#[test]
fn cmyk_to_rgb_pure_process_colors() {
    // 原生把分量按 0–100 百分比处理：100 即全量。
    assert_eq!(cmyk_to_rgb(100, 0, 0, 0), [0, 255, 255]); // 青
    assert_eq!(cmyk_to_rgb(0, 100, 0, 0), [255, 0, 255]); // 品红
    assert_eq!(cmyk_to_rgb(0, 0, 100, 0), [255, 255, 0]); // 黄
    assert_eq!(cmyk_to_rgb(0, 0, 0, 100), [0, 0, 0]); // 黑（灰阶特例）
    assert_eq!(cmyk_to_rgb(0, 0, 0, 0), [255, 255, 255]); // 白（灰阶特例）
}

#[test]
fn cmyk_to_rgb_subtractive_sum_with_clamp() {
    // C=50, M=25, Y=0, K=10：R=(1−0.60)·255=102.0→102，
    // G=(1−0.35)·255=165.75→166，B=(1−0.10)·255=229.5→230。
    assert_eq!(cmyk_to_rgb(50, 25, 0, 10), [102, 166, 230]);
    // 分量+K 超过 100 时中间值为负：减 0.5 后截断再 clamp 到 0。
    assert_eq!(cmyk_to_rgb(100, 0, 0, 100), [0, 0, 0]);
    assert_eq!(cmyk_to_rgb(60, 0, 0, 50), [0, 128, 128]);
    assert_eq!(cmyk_to_rgb(255, 255, 255, 255), [0, 0, 0]);
    // 分量与 K 按整数相加不回绕：C=250、K=20 的和为 270（u8 回绕会得到 14）。
    assert_eq!(cmyk_to_rgb(250, 0, 0, 20), [0, 204, 204]);
}

#[test]
fn cmyk_to_rgb_gray_special_case_and_wrap() {
    // 灰阶特例与通式差 1：K=10 → 255 − trunc(25.5 + 0.5) = 229，通式为 230。
    assert_eq!(cmyk_to_rgb(0, 0, 0, 10), [229, 229, 229]);
    assert_eq!(cmyk_to_rgb(1, 0, 0, 10), [227, 230, 230]);
    assert_eq!(cmyk_to_rgb(0, 0, 0, 50), [127, 127, 127]);
    assert_eq!(cmyk_to_rgb(0, 0, 0, 100), [0, 0, 0]);
    // 灰阶分支不 clamp：K=255 → 255 − 650 = −395，按 u32 回绕后低字节 117。
    assert_eq!(cmyk_to_rgb(0, 0, 0, 255), [117, 117, 117]);
}

#[test]
fn cmyk_v3_projects_cmyk_bytes_with_default_alpha() {
    // 版本 3 无透明度字段 → 构造默认 +0x19 = 0xff。C=0,M=1,Y=2,K=3 →
    // R=247.35→247，G=244.8→245，B=242.25→242。
    let slot = cmyk_slot(3, Some(0x0302_0100), None, None);
    let mut notes = Vec::new();
    assert_eq!(
        project_color(&slot, &mut notes),
        Some(Color::Rgb {
            r: 247,
            g: 245,
            b: 242,
            alpha: 255
        })
    );
    assert!(notes.is_empty());
}

#[test]
fn cmyk_v4_projects_cmyk_bytes_with_complement_alpha() {
    // 版本 4：流内 C=100 → 青；透明度字节 0x43 → alpha = 255 − 67 = 188。
    let slot = cmyk_slot(4, Some(0x64), None, Some(0x43));
    assert_eq!(
        project_color(&slot, &mut Vec::new()),
        Some(Color::Rgb {
            r: 0,
            g: 255,
            b: 255,
            alpha: 188
        })
    );
}

#[test]
fn cmyk_legacy_packed_core_simulates_native_roundtrip() {
    // 版本 ≤2 以共享 Color 核心收尾，显示为
    // CmykToRgb(RgbToCmyk(wire))：(18,52,86) → CMYK(93,80,66,0) →
    // (18,51,87)；透明度字节 0x37 → alpha = 255 − 55 = 200。
    let slot = cmyk_slot(2, None, Some(core(Some(0x0056_3412), None, 0x37)), None);
    assert_eq!(
        project_color(&slot, &mut Vec::new()),
        Some(Color::Rgb {
            r: 0x12,
            g: 0x33,
            b: 0x57,
            alpha: 200
        })
    );
}

#[test]
fn cmyk_legacy_cielab_core_projects_via_lab() {
    // 样本红色标注的 Lab 值；标准 D65 公式换算为 (255, 43, 6)，再按原生
    // 往返量化为 (255, 43, 5)（差值 ≤ 2）。
    let lab = [
        56.547_017_615_341_026,
        76.899_433_471_346_26,
        68.103_444_271_380_82,
    ];
    let slot = cmyk_slot(1, None, Some(core(None, Some(lab), 0)), None);
    assert_eq!(
        project_color(&slot, &mut Vec::new()),
        Some(Color::Rgb {
            r: 255,
            g: 43,
            b: 5,
            alpha: 255
        })
    );
}

#[test]
fn cmyk_legacy_packed_core_roundtrips_gray_ramp() {
    // 灰阶往返：K = 100 − round(R·100/255)，显示 = 255 − round(K·255/100)。
    // R=1/128 量化到 K=100/50，分别显示 0/127；R=254 量化到 K=0，显示 255。
    let cases = [
        (0_u8, 0_u8),
        (1, 0),
        (127, 127),
        (128, 127),
        (254, 255),
        (255, 255),
    ];
    for (input, expected) in cases {
        let slot = legacy_packed(input, input, input);
        assert_eq!(
            project_color(&slot, &mut Vec::new()),
            Some(Color::Rgb {
                r: expected,
                g: expected,
                b: expected,
                alpha: 255
            }),
            "gray {input}"
        );
        assert!(expected.abs_diff(input) <= 1, "gray {input} -> {expected}");
    }
    // 与直接投影的差：灰 128 → ArcMap 127，而不是 128。
    let slot = legacy_packed(128, 128, 128);
    assert_eq!(
        project_color(&slot, &mut Vec::new()),
        Some(Color::Rgb {
            r: 127,
            g: 127,
            b: 127,
            alpha: 255
        })
    );
}

#[test]
fn cmyk_legacy_packed_core_roundtrips_process_and_mixed_colors() {
    // 纯色往返无损；混合色按 0–100 百分比量化，本组差值不超过 1。
    let cases = [
        ([255_u8, 0, 0], [255_u8, 0, 0]),
        ([0, 255, 0], [0, 255, 0]),
        ([0, 0, 255], [0, 0, 255]),
        ([255, 255, 0], [255, 255, 0]),
        ([255, 0, 255], [255, 0, 255]),
        ([0, 255, 255], [0, 255, 255]),
        ([18, 52, 86], [18, 51, 87]),
        ([128, 128, 127], [128, 128, 128]),
        ([1, 2, 3], [0, 3, 3]),
        ([64, 128, 192], [64, 128, 191]),
        ([255, 43, 6], [255, 43, 5]),
    ];
    for (input, expected) in cases {
        let slot = legacy_packed(input[0], input[1], input[2]);
        assert_eq!(
            project_color(&slot, &mut Vec::new()),
            Some(Color::Rgb {
                r: expected[0],
                g: expected[1],
                b: expected[2],
                alpha: 255
            }),
            "{input:?}"
        );
        for (out, direct) in expected.iter().zip(input) {
            assert!(out.abs_diff(direct) <= 2, "{input:?} -> {expected:?}");
        }
    }
}

#[test]
fn cmyk_legacy_roundtrip_stays_within_two_of_direct_projection() {
    // 往返与直接换算的差值范围：按公式枚举 256³ 字节输入最大差 1，这里按
    // ±2 上限断言。
    let inputs = [
        [1_u8, 2, 3],
        [10, 20, 30],
        [64, 128, 192],
        [100, 150, 200],
        [200, 100, 50],
        [255, 43, 6],
        [128, 127, 127],
        [250, 250, 250],
    ];
    for rgb in inputs {
        let slot = legacy_packed(rgb[0], rgb[1], rgb[2]);
        let Color::Rgb { r, g, b, .. } = project_color(&slot, &mut Vec::new()).unwrap() else {
            panic!("{rgb:?} 未投影为 RGB");
        };
        let out = [r, g, b];
        for (value, direct) in out.iter().zip(rgb) {
            assert!(value.abs_diff(direct) <= 2, "{rgb:?} -> {out:?}");
        }
    }
}

#[test]
fn direct_cmyk_and_modern_cmyk_paths_bypass_roundtrip() {
    // cmyk_to_rgb 直接调用保持原有公式：K=50 → 127，K=255 → 回绕 117。
    assert_eq!(cmyk_to_rgb(0, 0, 0, 50), [127, 127, 127]);
    assert_eq!(cmyk_to_rgb(0, 0, 0, 255), [117, 117, 117]);
    // v3/v4 走流内 CMYK 分量，不经过 RgbToCmyk 往返。
    let v3 = cmyk_slot(3, Some(50_u32 << 24), None, None);
    assert_eq!(
        project_color(&v3, &mut Vec::new()),
        Some(Color::Rgb {
            r: 127,
            g: 127,
            b: 127,
            alpha: 255
        })
    );
    let v4 = cmyk_slot(4, Some(0x64), None, Some(0));
    assert_eq!(
        project_color(&v4, &mut Vec::new()),
        Some(Color::Rgb {
            r: 0,
            g: 255,
            b: 255,
            alpha: 255
        })
    );
}

#[test]
fn cmyk_without_components_or_core_stays_unsupported() {
    // 读取器契约不会产生这种体，但投影对残缺体保留明确诊断。
    let slot = cmyk_slot(2, None, None, None);
    assert_eq!(
        project_color(&slot, &mut Vec::new()),
        Some(Color::Unsupported {
            description: "CmykColor 版本 ≤2 缺少共享 Color 核心段"
        })
    );
    let slot = cmyk_slot(2, None, Some(core(None, None, 0)), None);
    assert_eq!(
        project_color(&slot, &mut Vec::new()),
        Some(Color::Unsupported {
            description: "共享颜色核心缺少 RGB 与 CIELAB 分支"
        })
    );
}

#[test]
fn cmyk_slot_projects_end_to_end_from_stream_bytes() {
    // 对象头 + 版本 4 + byte/标志 + 流内 64 00 00 00（C=100）+ byte_24 + 透明度 0。
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&CMYK_COLOR_CLASS_ID);
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes());
    bytes.extend([0, 0]);
    bytes.extend(0x64_u32.to_le_bytes());
    bytes.extend([0x21, 0x00]);
    bytes.push(0xad); // 哨兵：颜色体应完整消费。
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_color_slot_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(reader.position(), bytes.len() - 1);
    assert!(refs.contains(5));
    assert_eq!(
        project_color(&slot, &mut Vec::new()),
        Some(Color::Rgb {
            r: 0,
            g: 255,
            b: 255,
            alpha: 255
        })
    );
}
