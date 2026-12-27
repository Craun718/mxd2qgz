//! `IColor` 槽颜色体到模型颜色的换算：packed RGB、CIELAB 与 CMYK。
//!
//! 本模块不解释新的流字段，只把读取器已确认的分量换算为 RGB：
//!
//! - packed RGB：`IColor.RGB` 低三字节依次为红、绿、蓝（证据见
//!   `docs/arcmap-10.1-display-tails.md`「颜色属性与流字段」）。
//! - CIELAB：标准 D65 公式，不是 ArcMap 原生实现取证。
//! - CMYK（CmykColor 版本 ≥3）：4 字节位模式按 C、M、Y、K 排列，按
//!   DisplayLib.dll `CmykToRgb` `0x6ed7a100` 的原生减色公式换算（见同文档
//!   「CmykColor 字节序与 RGB 换算」）。版本 ≤2 的 CmykColor 以共享 Color
//!   核心收尾，沿用 packed/CIELAB 路径，并模拟原生
//!   `CmykToRgb(RgbToCmyk(wire))` 的显示往返。
//!
//! 换算结果未在 ArcMap 10.1 / QGIS 中人工验证。

use crate::model::Color;
use crate::objects::display_color::ColorBody10_1;

/// DisplayLib.dll `CmykToRgb`（`0x6ed7a100`，10.1.0.3035）的原生换算。
///
/// 分量按 0–100 的百分比参与计算（类型库帮助串写 0–255，与实现不一致，
/// 以实现为准）。朴素减色相加，无 ICC、无黑版补偿：
///
/// - C=M=Y=0（灰阶特例）：`gray = 0xff − trunc(K/100·255 + 0.5)`，三通道
///   相同，**不 clamp**，按 u32 回绕后取低字节（K>100 时与原生一致回绕，
///   如 K=255 → 117）；
/// - 否则：`clamp(trunc((1 − (分量+K)/100)·255 ± 0.5), 0, 255)`；舍入为
///   d≥0 加 0.5、d<0 减 0.5 后向零截断（即四舍五入远离零）。
///
/// 原生返回值的 bit25 是 `UseWindowsDithering` 相关标志（`IColor::get_RGB`
/// `0x6eb34540` 随后按对象 +0x18 置位/清除），不属于颜色分量，这里不保留。
pub fn cmyk_to_rgb(c: u8, m: u8, y: u8, k: u8) -> [u8; 3] {
    if c == 0 && m == 0 && y == 0 {
        // K 为字节，d 恒非负，原生负分支不可达。
        let d = f64::from(k) / 100.0 * 255.0;
        let gray = 255_u32.wrapping_sub((d + 0.5) as i32 as u32);
        return [gray as u8; 3];
    }
    let channel = |component: u8| -> u8 {
        let sum = f64::from(u16::from(component) + u16::from(k));
        let d = (1.0 - sum / 100.0) * 255.0;
        let rounded = if d >= 0.0 { d + 0.5 } else { d - 0.5 };
        (rounded as i32).clamp(0, 255) as u8
    };
    [channel(c), channel(m), channel(y)]
}

/// DisplayLib.dll `RgbToCmyk`（`0x6ed79de0`，10.1.0.3035）的原生换算。
///
/// 分量按 0–255 字节参与计算；`DAT_6edb6558` = 100/255、`DAT_6edb93c0` =
/// 0.5，`cvttsd2si` 向零截断，即 `trunc(分量·100/255 + 0.5)`（四舍五入）。
/// 灰阶（R=G=B）时只产生 K = 100 − round(R·100/255)、C=M=Y=0；非灰时
/// C/M/Y = 100 − round(分量·100/255)、K=0。第二参数 `bool` 在函数体内
/// 未被引用（objdump 只访问 `0x8(%ebp)`，即第一参数），已恢复调用点恒传
/// `true`，对结果无影响。
pub fn rgb_to_cmyk(r: u8, g: u8, b: u8) -> (u8, u8, u8, u8) {
    let percent = |v: u8| (f64::from(v) * (100.0 / 255.0) + 0.5) as i32;
    if r == g && r == b {
        return (0, 0, 0, (100 - percent(r)) as u8);
    }
    (
        (100 - percent(r)) as u8,
        (100 - percent(g)) as u8,
        (100 - percent(b)) as u8,
        0,
    )
}

/// 旧版 CmykColor（版本 ≤2）的原生显示链：
/// `CmykToRgb(RgbToCmyk(wire))`。
fn legacy_cmyk_roundtrip(rgb: [u8; 3]) -> [u8; 3] {
    let [r, g, b] = rgb;
    let (c, m, y, k) = rgb_to_cmyk(r, g, b);
    cmyk_to_rgb(c, m, y, k)
}

/// 颜色体到模型颜色。透明度取存储值语义（`255 − 流内字节`）。
pub(super) fn project_color_body(body: &ColorBody10_1) -> Color {
    let alpha = body.transparency().unwrap_or(255);
    match body {
        ColorBody10_1::Rgb(rgb) => {
            project_packed_or_lab(rgb.cmyk_raw, rgb.doubles, alpha, "RgbColor")
        }
        // HsvColor/GrayColor/HlsColor 共享核心：packed 分支即 IColor.RGB。
        ColorBody10_1::Core { body, .. } => project_packed_or_lab(
            body.packed_rgb_raw,
            body.doubles,
            alpha,
            "HsvColor/GrayColor/HlsColor",
        ),
        ColorBody10_1::Cmyk(cmyk) => {
            if let Some([c, m, y, k]) = cmyk.cmyk_components() {
                let [r, g, b] = cmyk_to_rgb(c, m, y, k);
                return Color::Rgb { r, g, b, alpha };
            }
            // 版本 ≤2：以共享 Color 核心收尾，沿用 packed/CIELAB 路径。
            // 原生显示为 CmykToRgb(RgbToCmyk(wire))，与直接投影流内值可能
            // 有 ±1–2 的量化差（见文档）；这里按原生链模拟往返。
            match &cmyk.core {
                Some(core) => match project_packed_or_lab(
                    core.packed_rgb_raw,
                    core.doubles,
                    alpha,
                    "CmykColor 旧版核心",
                ) {
                    Color::Rgb { r, g, b, alpha } => {
                        let [r, g, b] = legacy_cmyk_roundtrip([r, g, b]);
                        Color::Rgb { r, g, b, alpha }
                    }
                    other => other,
                },
                None => Color::Unsupported {
                    description: "CmykColor 版本 ≤2 缺少共享 Color 核心段",
                },
            }
        }
    }
}

/// packed RGB 优先，其次 CIELAB；两者皆无时保留 `Unsupported` 诊断。
fn project_packed_or_lab(
    packed: Option<u32>,
    lab: Option<[f64; 3]>,
    alpha: u8,
    what: &str,
) -> Color {
    if let Some(packed) = packed {
        // IColor.RGB：低三字节依次为红、绿、蓝。
        return Color::Rgb {
            r: packed as u8,
            g: (packed >> 8) as u8,
            b: (packed >> 16) as u8,
            alpha,
        };
    }
    if let Some([l, a, b]) = lab {
        return match lab_to_srgb(l, a, b) {
            Some([r, g, b]) => Color::Rgb { r, g, b, alpha },
            None => Color::Unsupported {
                description: "CIELAB 分量超出可换算范围",
            },
        };
    }
    Color::Unsupported {
        description: match what {
            "RgbColor" => "RgbColor 缺少 RGB 与 CIELAB 分支",
            _ => "共享颜色核心缺少 RGB 与 CIELAB 分支",
        },
    }
}

/// 标准 CIELAB（D65）→ sRGB 换算；分量越界（NaN/无穷）时返回 `None`。
///
/// 这是 IEC 61966-2-1 的标准公式，不是 ArcMap 原生实现的取证；ArcMap 的
/// 实际显示可能因内部舍入或色彩管理略有差异。
pub fn lab_to_srgb(lightness: f64, a: f64, b: f64) -> Option<[u8; 3]> {
    if ![lightness, a, b].iter().all(|v| v.is_finite()) {
        return None;
    }
    let finv = |t: f64| {
        if t.powi(3) > 0.008_856 {
            t.powi(3)
        } else {
            (t - 16.0 / 116.0) / 7.787
        }
    };
    let fy = (lightness + 16.0) / 116.0;
    let fx = fy + a / 500.0;
    let fz = fy - b / 200.0;
    // D65 白点。
    let x = 0.950_47 * finv(fx);
    let y = 1.0 * finv(fy);
    let z = 1.088_83 * finv(fz);
    let linear = [
        3.2406 * x - 1.5372 * y - 0.4986 * z,
        -0.9689 * x + 1.8758 * y + 0.0415 * z,
        0.0557 * x - 0.2040 * y + 1.0570 * z,
    ];
    let mut rgb = [0u8; 3];
    for (out, c) in rgb.iter_mut().zip(linear) {
        if !c.is_finite() {
            return None;
        }
        let value = if c <= 0.003_130_8 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        *out = (value * 255.0).round().clamp(0.0, 255.0) as u8;
    }
    Some(rgb)
}
