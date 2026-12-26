//! 把解析层已确认的渲染器、符号与标注字段投影为中间模型
//! （[`crate::model::Drawing`] / [`crate::model::Labeling`]）。
//!
//! 本模块不新增任何字段解释，只搬运读取器已确认的字段：
//!
//! - 颜色：`IColor.RGB` 分支（flag≠0 的 4 字节，低三字节依次为红、绿、蓝；
//!   证据见 `docs/arcmap-10.1-display-tails.md`「颜色属性与流字段」）直接
//!   取字节；CIELAB 分支（flag=0 的三个 double 为 L*、a*、b*，同一文档
//!   证实 setter 为 SetCIELAB）按标准 D65 公式换算为 sRGB——该换算是
//!   ICC/IEC 标准公式，不是 ArcMap 原生实现取证，结果可能与 ArcMap 的
//!   实际显示有舍入差异。CMYK 的字节序未闭合，投影为
//!   [`Color::Unsupported`](crate::model::Color::Unsupported)。
//!   流内透明字节与不透明度的方向由原生构造与 Load 对位确定：构造函数
//!   `0x6eb361f0`（HlsColor）/`0x6eb36990`（HsvColor）把 `+0x19` 初始化为
//!   `0xff`（新颜色默认不透明），Load `0x6eb35310` 把流字节按 `0xff − wire`
//!   存入同一成员。因此流内字节是透明度、`+0x19` 是不透明度，模型保存
//!   `alpha = 255 − wire`；不能按「0 为不透明」直接使用流字节。
//! - 简单点/线/面符号：仅体完整消费（`stop == None`）且标量字段齐全时投影；
//!   其余符号类保留为 `SymbolLayer::Unsupported`。
//! - 渲染器：SimpleRenderer 的 ISymbol 槽；UniqueValueRenderer 按值记录自带
//!   的 `(group_index, class_index, alias)` 定位图例类（原生
//!   `IUniqueValueRenderer::get_Symbol(value)` `0x6f72eb30` 按值查哈希后
//!   取 `ILegendGroup::get_Class(class_index)`；别名值共享目标值的图例类，
//!   见 `docs/mxd-10.1-display-style-enums.md` 第三节）；ClassBreaksRenderer
//!   的 LegendClass 序列按 `breaks` 顺序取符号。
//! - 多层、字体标记与图片符号：见子模块 [`symbol_layers`]（成员层按源
//!   顺序递归投影并展平；CharacterMarker →
//!   [`SymbolLayer::FontMarker`](crate::model::SymbolLayer::FontMarker)；
//!   PictureMarker →
//!   [`SymbolLayer::Picture`](crate::model::SymbolLayer::Picture)、
//!   PictureFill →
//!   [`SymbolLayer::PictureFill`](crate::model::SymbolLayer::PictureFill)、
//!   PictureLine →
//!   [`SymbolLayer::PictureLine`](crate::model::SymbolLayer::PictureLine)；
//!   不可写出的来源形态保留 `Unsupported` 并给出诊断）。
//! - 渐变、线与点状填充：见子模块 [`pattern_fills`]（色带展开为停靠点
//!   → [`SymbolLayer::GradientFill`](crate::model::SymbolLayer::GradientFill)；
//!   内嵌线/点符号递归投影 →
//!   [`SymbolLayer::LinePatternFill`](crate::model::SymbolLayer::LinePatternFill)
//!   与
//!   [`SymbolLayer::PointPatternFill`](crate::model::SymbolLayer::PointPatternFill)；
//!   轮廓线层紧随填充层）。
//! - 标注：图层级 `DisplayAnnotation`（`short_168`）、LELP 的表达式、类开关、
//!   类名与 TextSymbol 内 StdFont 的字体字段；放置属性（Offset、Units、
//!   LabelWhichFeatures、Priority、标注比例范围与 LineLabelPosition 各标志）
//!   只搬运读取器已确认的字段，未读到时保持 `None`；文字颜色取 TextSymbol
//!   颜色槽 #1（`ITextSymbol::Color`），光晕取 `IMask` 三项（MaskStyle 为
//!   `esriMSHalo` 时，MaskSize 与 MaskSymbol 填充色进入模型）；文字背景与
//!   引线见子模块 [`label_background`]（`ITextSymbol::Background` 槽的四类
//!   callout）。
//!
//! 投影结果只在读取器契约内成立；未在 ArcMap 10.1 或 QGIS 中人工验证。

mod label_background;

use crate::layers::annotate_props::{
    AlpcEntrySlot10_1, AnnotatePropsBody10_1, BolpSlot10_1, ExpressionEngineSlot10_1, LelpBody10_1,
    LelpTextSymbolSlot10_1, LineLabelPositionBody10_1, LineLabelPositionSlot10_1,
};
use crate::layers::feature_layer::RendererSlot10_1;
use crate::layers::feature_layer_tail::{
    AnnotatePropsSlot10_1, FeatureLayerSuccessor10_1, LegendClassEntry10_1, LegendClassPrefix10_1,
    LegendGroupSlot10_1,
};
use crate::model::{
    Color, Drawing, DrawingNote, FillSymbol, LabelClass, LabelFont, LabelHalo, Labeling,
    LineLabelPosition, LineSymbol, MarkerSymbol, Renderer, Symbol, SymbolClass, SymbolLayer,
};
use crate::objects::display_color::{ColorBody10_1, ColorSlot10_1};
use crate::objects::display_symbol::{
    SimpleFillSymbolBody10_1, SimpleLineSymbolBody10_1, SimpleMarkerSymbolPrefix10_1,
    SymbolSlotFull10_1,
};
use crate::objects::element_body::{FontSlot10_1, TextSymbolBody10_1};
use crate::objects::ole_font::StdFontBody10_1;
use crate::objects::picture_fill_symbol::PICTURE_FILL_SYMBOL_CLASS_ID;
use crate::storage::class_id_hex;

pub use label_background::project_label_background;

/// 投影过程中产生的说明；不改变已投影字段的语义。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectionNote {
    pub reason: String,
}

/// `IColor` 槽到模型颜色。空槽、回引（体不在本槽）与未闭合颜色类均为 `None`。
pub fn project_color(slot: &ColorSlot10_1, notes: &mut Vec<String>) -> Option<Color> {
    match slot {
        ColorSlot10_1::Null => None,
        ColorSlot10_1::BackReference { key, .. } => {
            notes.push(format!("颜色槽为回引（键 {key}），体不在本槽，未投影"));
            None
        }
        ColorSlot10_1::Unsupported { class_id, key } => {
            notes.push(format!(
                "颜色槽新对象类 {} 未闭合（键 {key}），未投影",
                class_id_hex(class_id)
            ));
            None
        }
        ColorSlot10_1::Color { body, .. } => Some(project_color_body(body)),
    }
}

fn project_color_body(body: &ColorBody10_1) -> Color {
    // 存储值即不透明度：`transparency()` 返回 `255 − 流内字节`。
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
        ColorBody10_1::Cmyk(_) => Color::Unsupported {
            description: "CmykColor 的 CMYK 字节序未闭合，未换算为 RGB",
        },
    }
}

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

/// 全闭合符号槽到模型符号。空槽为 `None`；无法细化时保留
/// `SymbolLayer::Unsupported` 并记录说明。
pub fn project_symbol(slot: &SymbolSlotFull10_1, notes: &mut Vec<String>) -> Option<Symbol> {
    match slot {
        SymbolSlotFull10_1::Null => None,
        SymbolSlotFull10_1::BackReference { class_id, key } => {
            notes.push(format!(
                "符号槽为回引（类 {}，键 {key}），体不在本槽，未投影",
                class_id_hex(class_id)
            ));
            None
        }
        SymbolSlotFull10_1::SimpleMarkerSymbol(body) => Some(Symbol {
            layers: vec![project_marker(body, notes)],
        }),
        SymbolSlotFull10_1::SimpleLineSymbol(body) => Some(Symbol {
            layers: vec![project_line(body, notes)],
        }),
        SymbolSlotFull10_1::SimpleFillSymbol(body) => Some(Symbol {
            layers: vec![project_fill(body, notes)],
        }),
        SymbolSlotFull10_1::MultiLayerMarkerSymbol(_)
        | SymbolSlotFull10_1::MultiLayerLineSymbol(_)
        | SymbolSlotFull10_1::MultiLayerFillSymbol(_)
        | SymbolSlotFull10_1::CharacterMarkerSymbol(_)
        | SymbolSlotFull10_1::PictureMarkerSymbol(_)
        | SymbolSlotFull10_1::PictureLineSymbol(_)
        | SymbolSlotFull10_1::PictureFillSymbol(_) => {
            super::symbol_layers::project_compound_symbol(slot, notes)
        }
        SymbolSlotFull10_1::GradientFillSymbol(_)
        | SymbolSlotFull10_1::LineFillSymbol(_)
        | SymbolSlotFull10_1::MarkerFillSymbol(_) => Some(Symbol {
            layers: super::pattern_fills::project_pattern_fill(slot, notes),
        }),
        SymbolSlotFull10_1::CartographicLineSymbol(_)
        | SymbolSlotFull10_1::MarkerLineSymbol(_)
        | SymbolSlotFull10_1::HashLineSymbol(_)
        | SymbolSlotFull10_1::ArrowMarkerSymbol(_)
        | SymbolSlotFull10_1::DotDensityFillSymbol(_) => Some(Symbol {
            layers: super::line_symbols::project_line_symbol(slot, notes),
        }),
        other => {
            let (class_id, kind) = symbol_slot_identity(other);
            notes.push(format!(
                "符号类 {kind}（{}）未细化为模型符号层",
                class_id_hex(&class_id)
            ));
            Some(Symbol {
                layers: vec![SymbolLayer::Unsupported { class_id }],
            })
        }
    }
}

fn symbol_slot_identity(slot: &SymbolSlotFull10_1) -> ([u8; 16], &'static str) {
    use crate::objects::display_symbol::*;
    use SymbolSlotFull10_1 as S;
    match slot {
        S::SimpleMarkerSymbol(_) => (SIMPLE_MARKER_SYMBOL_CLASS_ID, "SimpleMarkerSymbol"),
        S::SimpleLineSymbol(_) => (SIMPLE_LINE_SYMBOL_CLASS_ID, "SimpleLineSymbol"),
        S::SimpleFillSymbol(_) => (SIMPLE_FILL_SYMBOL_CLASS_ID, "SimpleFillSymbol"),
        S::MarkerLineSymbol(_) => (MARKER_LINE_SYMBOL_CLASS_ID, "MarkerLineSymbol"),
        S::CartographicLineSymbol(_) => {
            (CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, "CartographicLineSymbol")
        }
        S::HashLineSymbol(_) => (HASH_LINE_SYMBOL_CLASS_ID, "HashLineSymbol"),
        S::MultiLayerLineSymbol(_) => (MULTI_LAYER_LINE_SYMBOL_CLASS_ID, "MultiLayerLineSymbol"),
        S::MultiLayerMarkerSymbol(_) => {
            (MULTI_LAYER_MARKER_SYMBOL_CLASS_ID, "MultiLayerMarkerSymbol")
        }
        S::MultiLayerFillSymbol(_) => (MULTI_LAYER_FILL_SYMBOL_CLASS_ID, "MultiLayerFillSymbol"),
        S::CharacterMarkerSymbol(_) => (CHARACTER_MARKER_SYMBOL_CLASS_ID, "CharacterMarkerSymbol"),
        S::PictureMarkerSymbol(_) => (PICTURE_MARKER_SYMBOL_CLASS_ID, "PictureMarkerSymbol"),
        S::ArrowMarkerSymbol(_) => (ARROW_MARKER_SYMBOL_CLASS_ID, "ArrowMarkerSymbol"),
        S::LineFillSymbol(_) => (LINE_FILL_SYMBOL_CLASS_ID, "LineFillSymbol"),
        S::MarkerFillSymbol(_) => (MARKER_FILL_SYMBOL_CLASS_ID, "MarkerFillSymbol"),
        S::GradientFillSymbol(_) => (GRADIENT_FILL_SYMBOL_CLASS_ID, "GradientFillSymbol"),
        S::DotDensityFillSymbol(_) => (DOT_DENSITY_FILL_SYMBOL_CLASS_ID, "DotDensityFillSymbol"),
        S::PictureLineSymbol(_) => (PICTURE_LINE_SYMBOL_CLASS_ID, "PictureLineSymbol"),
        S::PictureFillSymbol(_) => (PICTURE_FILL_SYMBOL_CLASS_ID, "PictureFillSymbol"),
        S::Unsupported { class_id, key } => {
            let _ = key;
            (*class_id, "未知符号类")
        }
        _ => ([0u8; 16], "其他已识别符号类"),
    }
}

fn project_marker(body: &SimpleMarkerSymbolPrefix10_1, notes: &mut Vec<String>) -> SymbolLayer {
    let (Some(size), Some(style), Some([angle, x_offset, y_offset])) =
        (body.size, body.int32_a, body.doubles)
    else {
        notes.push("SimpleMarkerSymbol 体在标量字段前停止，未投影".to_string());
        return SymbolLayer::Unsupported {
            class_id: crate::objects::display_symbol::SIMPLE_MARKER_SYMBOL_CLASS_ID,
        };
    };
    let color = match project_color(&body.color, notes) {
        Some(color) => color,
        None => {
            notes.push("SimpleMarkerSymbol 主色不可用，未投影".to_string());
            return SymbolLayer::Unsupported {
                class_id: crate::objects::display_symbol::SIMPLE_MARKER_SYMBOL_CLASS_ID,
            };
        }
    };
    // Outline 为原始字节标志；OutlineSize 的存储值即轮廓宽（磅）。
    let (outline_width, outline_color) =
        match (body.byte_flag, body.double_ratio, &body.outline_color) {
            (Some(flag), Some(width), outline) if flag != 0 => (
                Some(width),
                outline.as_ref().and_then(|slot| project_color(slot, notes)),
            ),
            _ => (None, None),
        };
    SymbolLayer::Marker(MarkerSymbol {
        color,
        size,
        style,
        angle,
        x_offset,
        y_offset,
        outline_width,
        outline_color,
    })
}

fn project_line(body: &SimpleLineSymbolBody10_1, notes: &mut Vec<String>) -> SymbolLayer {
    let (Some(width), Some(style)) = (body.width, body.style) else {
        notes.push("SimpleLineSymbol 体在标量字段前停止，未投影".to_string());
        return SymbolLayer::Unsupported {
            class_id: crate::objects::display_symbol::SIMPLE_LINE_SYMBOL_CLASS_ID,
        };
    };
    let Some(color) = project_color(&body.color, notes) else {
        notes.push("SimpleLineSymbol 颜色不可用，未投影".to_string());
        return SymbolLayer::Unsupported {
            class_id: crate::objects::display_symbol::SIMPLE_LINE_SYMBOL_CLASS_ID,
        };
    };
    SymbolLayer::Line(LineSymbol {
        color,
        width,
        style,
    })
}

fn project_fill(body: &SimpleFillSymbolBody10_1, notes: &mut Vec<String>) -> SymbolLayer {
    let Some(style) = body.style else {
        notes.push("SimpleFillSymbol 体在 Style 前停止，未投影".to_string());
        return SymbolLayer::Unsupported {
            class_id: crate::objects::display_symbol::SIMPLE_FILL_SYMBOL_CLASS_ID,
        };
    };
    let Some(color) = body
        .color
        .as_ref()
        .and_then(|slot| project_color(slot, notes))
    else {
        notes.push("SimpleFillSymbol 填充色不可用，未投影".to_string());
        return SymbolLayer::Unsupported {
            class_id: crate::objects::display_symbol::SIMPLE_FILL_SYMBOL_CLASS_ID,
        };
    };
    // 轮廓槽经全闭合分派；仅简单线符号能细化，其余保留为「有轮廓但未细化」。
    let outline = match project_symbol(&body.outline, notes) {
        Some(Symbol { layers }) if layers.len() == 1 => {
            if let SymbolLayer::Line(line) = &layers[0] {
                Some(line.clone())
            } else {
                notes.push("SimpleFillSymbol 轮廓不是简单线符号，轮廓未细化".to_string());
                None
            }
        }
        _ => None,
    };
    SymbolLayer::Fill(FillSymbol {
        color,
        style,
        outline,
    })
}

/// 渲染器槽到模型绘制描述。槽为空或回引时返回 `None`。
pub fn project_renderer(slot: &RendererSlot10_1, notes: &mut Vec<String>) -> Option<Drawing> {
    let renderer = match slot {
        RendererSlot10_1::Null | RendererSlot10_1::BackReference { .. } => return None,
        RendererSlot10_1::Unsupported { class_id, key } => {
            notes.push(format!(
                "渲染器类 {} 未闭合（键 {key}），未投影",
                class_id_hex(class_id)
            ));
            return None;
        }
        RendererSlot10_1::SimpleRenderer(body) => {
            let symbol = project_symbol(&body.symbol, notes)?;
            Renderer::SingleSymbol { symbol }
        }
        RendererSlot10_1::UniqueValueRenderer(body) => {
            let fields: Vec<String> = body.fields.iter().map(|(name, _)| name.clone()).collect();
            let default = project_symbol(&body.default_symbol, notes);
            let classes = project_unique_values(body, notes);
            if classes.is_empty() {
                return None;
            }
            Renderer::UniqueValues {
                fields,
                delimiter: body.delimiter.clone(),
                default,
                classes,
            }
        }
        RendererSlot10_1::ClassBreaksRenderer(body) => {
            let flattened = flatten_legend_classes(std::slice::from_ref(
                &body
                    .legend_group
                    .clone()
                    .unwrap_or(LegendGroupSlot10_1::Null),
            ));
            let mut symbols = Vec::new();
            for class in &flattened {
                if let Some(symbol) = project_symbol(&class.symbol, notes) {
                    symbols.push(symbol);
                }
            }
            if symbols.len() != body.breaks.len() {
                notes.push(format!(
                    "ClassBreaksRenderer 分级 {} 级与可用符号 {} 个数量不一致，未投影分级",
                    body.breaks.len(),
                    symbols.len()
                ));
                return None;
            }
            Renderer::ClassBreaks {
                field: body.field.clone(),
                breaks: body.breaks.clone(),
                symbols,
            }
        }
        RendererSlot10_1::NaStopRenderer(_) => {
            notes.push("NaStopRenderer 不是要素渲染器，未投影".to_string());
            return None;
        }
    };
    Some(Drawing {
        renderer,
        notes: notes
            .iter()
            .map(|reason| DrawingNote {
                offset: 0,
                reason: reason.clone(),
            })
            .collect(),
    })
}

/// 唯一值记录到模型分类。每条记录的 12 字节为
/// `(group_index, class_index, alias_flag)`，其后可选 String 为别名目标值。
///
/// 原生 `get_Symbol(value)` 先按值查记录，再取
/// `legend_groups[group_index].classes[class_index]`；别名值递归取目标值
/// 的记录。QGIS 的 categorized 渲染器按值一一分类，因此别名值也写成独立
/// 分类并指向与目标相同的符号，不合并（合并会丢失一个源值）。
fn project_unique_values(
    body: &crate::layers::unique_value_renderer::UniqueValueRenderer10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolClass> {
    // 先解析所有非别名记录的 (group, class) → 图例类，供别名值回查。
    let mut resolved: std::collections::HashMap<
        String,
        (LegendClassPrefix10_1, crate::model::Symbol),
    > = std::collections::HashMap::new();
    let mut classes: Vec<SymbolClass> = Vec::new();
    // 第一遍：非别名值。
    for value in &body.values {
        if value.optional_string.is_some() {
            continue;
        }
        let Some(class) = legend_class_at(&body.legend_groups, value.raw_values, notes) else {
            continue;
        };
        let Some(symbol) = project_symbol(&class.symbol, notes) else {
            notes.push(format!("唯一值「{}」的符号不可用，跳过该值", value.value));
            continue;
        };
        resolved.insert(value.value.clone(), (class.clone(), symbol.clone()));
        classes.push(SymbolClass {
            value: value.value.clone(),
            label: class.label.clone(),
            symbol,
        });
    }
    // 第二遍：别名值复用目标值的图例类。
    for value in &body.values {
        let Some(alias) = &value.optional_string else {
            continue;
        };
        let Some((class, symbol)) = resolved.get(alias) else {
            notes.push(format!(
                "唯一值「{}」的别名目标 {alias:?} 不在值表或目标自身也是别名，跳过该值",
                value.value
            ));
            continue;
        };
        classes.push(SymbolClass {
            value: value.value.clone(),
            label: class.label.clone(),
            symbol: symbol.clone(),
        });
    }
    classes
}

/// 按 `(group_index, class_index)` 取图例类；越界时记录诊断并返回 `None`。
fn legend_class_at(
    groups: &[LegendGroupSlot10_1],
    indices: [u32; 2],
    notes: &mut Vec<String>,
) -> Option<LegendClassPrefix10_1> {
    let (group_index, class_index) = (indices[0], indices[1]);
    let group = groups.get(group_index as usize)?;
    let LegendGroupSlot10_1::LegendGroup(group) = group else {
        notes.push(format!("唯一值的图例组 {group_index} 为空或回引，跳过该值"));
        return None;
    };
    match group.classes.get(class_index as usize) {
        Some(LegendClassEntry10_1::NewObject(class)) => Some(*class.clone()),
        Some(_) => {
            notes.push(format!(
                "唯一值的图例类 ({group_index}, {class_index}) 为空或回引，跳过该值"
            ));
            None
        }
        None => {
            notes.push(format!(
                "唯一值的图例类 ({group_index}, {class_index}) 越界，跳过该值"
            ));
            None
        }
    }
}

/// 按图例组顺序展平 LegendClass；回引与空条目不在本槽，跳过。
pub fn flatten_legend_classes(groups: &[LegendGroupSlot10_1]) -> Vec<LegendClassPrefix10_1> {
    groups
        .iter()
        .filter_map(|group| match group {
            LegendGroupSlot10_1::LegendGroup(body) => Some(&body.classes),
            _ => None,
        })
        .flat_map(|classes| classes.iter().cloned())
        .filter_map(|class| match class {
            LegendClassEntry10_1::NewObject(body) => Some(*body),
            _ => None,
        })
        .collect()
}

/// 从 FeatureLayer 后继段与渲染器槽构造绘制描述与标注配置。
///
/// 返回 `(drawing, labeling)`；任一为 `None` 表示没有可映射的已确认信息。
pub fn project_layer_style(
    renderer: &Option<RendererSlot10_1>,
    successor: Option<&FeatureLayerSuccessor10_1>,
) -> (Option<Drawing>, Option<Labeling>, Vec<String>) {
    let mut notes = Vec::new();
    let drawing = renderer
        .as_ref()
        .and_then(|slot| project_renderer(slot, &mut notes));
    let mut labeling = None;
    if let Some(successor) = successor {
        let enabled = successor.short_168 != 0;
        let Some(AnnotatePropsSlot10_1::Collection(collection)) = &successor.annotate_props else {
            if enabled {
                notes.push("图层标注开关开启，但标注属性集合槽为空或回引，未投影标注".to_string());
            }
            return (drawing, None, notes);
        };
        let classes = project_label_classes(collection, &mut notes);
        labeling = Some(Labeling { enabled, classes });
    }
    (drawing, labeling, notes)
}

fn project_label_classes(
    collection: &AnnotatePropsBody10_1,
    notes: &mut Vec<String>,
) -> Vec<LabelClass> {
    let mut classes = Vec::new();
    for entry in &collection.entries {
        match &entry.slot {
            AlpcEntrySlot10_1::LabelEngineProps(body)
            | AlpcEntrySlot10_1::MaplexLabelEngineProps(body) => {
                if let Some(class) = project_label_class(body, notes) {
                    classes.push(class);
                }
            }
            AlpcEntrySlot10_1::Null => {}
            AlpcEntrySlot10_1::BackReference { key, .. } => {
                notes.push(format!("标注类条目为回引（键 {key}），体不在本槽，未投影"));
            }
        }
    }
    classes
}

/// 单个 LELP 体到模型标注类；放置属性只搬运读取器已确认的字段。
pub fn project_label_class(body: &LelpBody10_1, notes: &mut Vec<String>) -> Option<LabelClass> {
    let mut font = None;
    let mut color = None;
    let mut halo = None;
    let mut background = None;
    let mut callout = None;
    match &body.text_symbol {
        // 空槽是合法状态（旧工程或不带符号的标注类），不产生诊断。
        LelpTextSymbolSlot10_1::Null => {}
        LelpTextSymbolSlot10_1::BackReference { key, .. } => {
            notes.push(format!(
                "标注类 {:?} 的文字符号为回引（键 {key}），字体、文字颜色、光晕、\
                 文字背景与引线未投影",
                body.name
            ));
        }
        LelpTextSymbolSlot10_1::TextSymbol(text) => {
            font = project_font(text, notes);
            color = project_label_color(text, notes);
            halo = project_label_halo(text, &body.name, notes);
            let (projected_background, projected_callout) =
                project_label_background(text, &body.name, notes);
            background = projected_background;
            callout = projected_callout;
        }
    }
    if let ExpressionEngineSlot10_1::Unsupported { class_id, key } = &body.engine {
        notes.push(format!(
            "标注类 {:?} 的表达式引擎类 {} 未闭合（键 {key}）",
            body.name,
            class_id_hex(class_id)
        ));
    }
    let line_position = match &body.overposter {
        BolpSlot10_1::Bolp(overposter) => match &overposter.label_position {
            LineLabelPositionSlot10_1::Body(position) => {
                Some(project_line_label_position(position))
            }
            LineLabelPositionSlot10_1::Null => None,
            LineLabelPositionSlot10_1::BackReference { key, .. } => {
                notes.push(format!(
                    "标注类 {:?} 的 LineLabelPosition 为回引（键 {key}），线放置标志未投影",
                    body.name
                ));
                None
            }
        },
        BolpSlot10_1::Null => None,
        BolpSlot10_1::BackReference { key, .. } => {
            notes.push(format!(
                "标注类 {:?} 的 BasicOverposterLayerProperties 为回引（键 {key}），\
                 线放置标志未投影",
                body.name
            ));
            None
        }
    };
    Some(LabelClass {
        visible: body.short_48 != 0,
        expression: body.expression.clone(),
        where_clause: body.string_b.clone(),
        name: body.name.clone(),
        font,
        offset: Some(body.double_54),
        units: body.units,
        which_features: match body.int32_60 {
            0 => Some(crate::model::LabelWhichFeatures::AllFeatures),
            1 => Some(crate::model::LabelWhichFeatures::VisibleFeatures),
            2 => Some(crate::model::LabelWhichFeatures::SelectedFeatures),
            other => {
                notes.push(format!(
                    "标注类 {:?} 的 LabelWhichFeatures 值 {other} 不在 10.1 枚举内，未投影",
                    body.name
                ));
                None
            }
        },
        priority: body.int32_2c,
        min_scale: Some(body.double_34),
        max_scale: Some(body.double_3c),
        line_position,
        color,
        halo,
        background,
        callout,
    })
}

/// TextSymbol 颜色槽 #1（`ITextSymbol::Color`）到模型；不猜测未知颜色类。
fn project_label_color(text: &TextSymbolBody10_1, notes: &mut Vec<String>) -> Option<Color> {
    project_color(&text.color1, notes)
}

/// `IMask` 三项到模型光晕。
///
/// 10.1 esriDisplay.olb 的 `esriMaskStyle` 只有两个成员：0 `esriMSNone`、
/// 1 `esriMSHalo`。流内 MaskSize 的单位与字号同为点（MaskSize setter
/// `0x6ebcc340` 原样存储，不做换算；ArcObjects 属性文档注明单位为点）。
/// 遮罩颜色取 `MaskSymbol` 填充符号的主色：原生光晕以遮罩符号绘制文字
/// 轮廓，填充样式（实心/图案）不进入模型。
fn project_label_halo(
    text: &TextSymbolBody10_1,
    class_name: &str,
    notes: &mut Vec<String>,
) -> Option<LabelHalo> {
    // 体在遮罩字段前停止时三个访问器均为 None，不按默认值投影。
    let style = text.mask_style()?;
    let size_pt = text.mask_size()?;
    let symbol = text.mask_symbol()?;
    if style != MASK_STYLE_HALO {
        if style != MASK_STYLE_NONE {
            notes.push(format!(
                "标注类 {class_name:?} 的 MaskStyle 原始值 {style} 不在 10.1 \
                 esriMaskStyle 枚举内（0 esriMSNone、1 esriMSHalo），未写光晕"
            ));
        }
        return None;
    }
    if matches!(symbol, SymbolSlotFull10_1::Null) {
        notes.push(format!(
            "标注类 {class_name:?} 的 MaskStyle 为 esriMSHalo 但遮罩符号槽为空，未写光晕"
        ));
        return None;
    }
    let symbol = match project_symbol(symbol, notes) {
        Some(Symbol { layers }) if layers.len() == 1 => match &layers[0] {
            SymbolLayer::Fill(fill) => fill.clone(),
            SymbolLayer::Marker(marker) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是点符号而非填充符号，\
                     按点符号主色写光晕"
                ));
                FillSymbol {
                    color: marker.color,
                    style: 0,
                    outline: None,
                }
            }
            SymbolLayer::Line(line) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是线符号而非填充符号，\
                     按线符号主色写光晕"
                ));
                FillSymbol {
                    color: line.color,
                    style: 0,
                    outline: None,
                }
            }
            SymbolLayer::FontMarker(font_marker) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是字体标记而非填充符号，\
                     按字体标记主色写光晕"
                ));
                FillSymbol {
                    color: font_marker.color,
                    style: 0,
                    outline: None,
                }
            }
            SymbolLayer::Picture(_) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是图片标记，没有可取的主色，未写光晕"
                ));
                return None;
            }
            SymbolLayer::PictureFill(_) | SymbolLayer::PictureLine(_) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是图片填充或图片线，没有可取的主色，未写光晕"
                ));
                return None;
            }
            SymbolLayer::GradientFill(gradient) => {
                let Some((_, color)) = gradient.stops.first() else {
                    return None;
                };
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是渐变填充，按色带首色写光晕"
                ));
                FillSymbol {
                    color: *color,
                    style: 0,
                    outline: None,
                }
            }
            SymbolLayer::CartographicLine(line) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是制图线而非填充符号，按线符号主色写光晕"
                ));
                FillSymbol {
                    color: line.color,
                    style: 0,
                    outline: None,
                }
            }
            SymbolLayer::ArrowMarker(arrow) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是箭头标记而非填充符号，按点符号主色写光晕"
                ));
                FillSymbol {
                    color: arrow.color,
                    style: 0,
                    outline: None,
                }
            }
            SymbolLayer::MarkerLine(_) | SymbolLayer::DotDensityFill(_) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是标记线或点密度填充，没有可取的主色，未写光晕"
                ));
                return None;
            }
            SymbolLayer::LinePatternFill(_) | SymbolLayer::PointPatternFill(_) => {
                notes.push(format!(
                    "标注类 {class_name:?} 的遮罩符号是线或点状填充，没有可取的主色，未写光晕"
                ));
                return None;
            }
            SymbolLayer::Unsupported { .. } => return None,
        },
        _ => return None,
    };
    Some(LabelHalo {
        size_pt,
        color: symbol.color,
        style: Some(style),
    })
}

/// 10.1 esriDisplay.olb `esriMaskStyle`：无遮罩。
const MASK_STYLE_NONE: i32 = 0;
/// 10.1 esriDisplay.olb `esriMaskStyle`：光晕。
const MASK_STYLE_HALO: i32 = 1;

/// `ILineLabelPosition` 体到模型；原始 BOOL（非零即真）转为 bool。
fn project_line_label_position(body: &LineLabelPositionBody10_1) -> LineLabelPosition {
    let flag = |index: usize| body.shorts[index] != 0;
    LineLabelPosition {
        above: flag(0),
        below: flag(1),
        on_top: flag(2),
        left: flag(3),
        right: flag(4),
        in_line: flag(5),
        at_start: flag(6),
        at_end: flag(7),
        parallel: flag(8),
        perpendicular: flag(9),
        horizontal: flag(10),
        offset: body.double,
        curved: body.tail_short.map(|value| value != 0),
    }
}

fn project_font(text: &TextSymbolBody10_1, notes: &mut Vec<String>) -> Option<LabelFont> {
    let FontSlot10_1::StdFont(font) = &text.font else {
        notes.push("标注 TextSymbol 的字体槽不是 StdFont 新对象，字体未投影".to_string());
        return None;
    };
    Some(font_from_std(font))
}

/// StdFont 体到模型字体。名字是写侧系统 ANSI 代码页字节，仅当它是合法
/// UTF-8（含纯 ASCII）时才解码；GBK 等编码不猜测，保留为 `None`。
pub fn font_from_std(font: &StdFontBody10_1) -> LabelFont {
    let name = std::str::from_utf8(&font.name_bytes)
        .ok()
        .map(str::to_owned);
    LabelFont {
        name,
        charset: font.charset.map(|c| c as u8).unwrap_or(0),
        weight: font.weight as u32,
        // 字号 CY 低 32 位为点数 ×10000。
        size_pt: font.size_cy_lo as f64 / 10_000.0,
        // StdFont 标志位：bit1 斜体、bit2 下划线、bit3 删除线。
        style_bits: ((font.flags >> 1) & 0x07) as u8,
    }
}

/// 由 StdFont 字体名构造模型字体（测试与外部构造用）。
#[allow(dead_code)]
fn unused(_: ProjectionNote) {}
