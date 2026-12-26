//! 栅格渲染器槽到中间模型（[`crate::model::RasterDrawing`]）的投影。
//!
//! 与矢量 `style_projection` 相同，本模块不新增字段解释，只搬运读取器已确认
//! 的字段（证据见 `docs/mxd-10.1-raster-renderer.md`）：
//!
//! - **色表**：原生 Load `0x7c962350` 把 ILegendGroup 数组读入渲染器 `+0x4c`，
//!   把色值 LONG 数组读入 `+0x194`（Save `0x7c962500` 对称写出）。ArcObjects
//!   的 IRasterColormapRenderer 以等长的 Values/Colors/Labels 暴露色表，投影
//!   因此按同一序号把色值与展平后的图例类配对：`entries[i] = (values[i],
//!   class[i].symbol 颜色, class[i].label)`。参考样本的 256 个色值与 256 个
//!   图例类按序一一对应（标签与色值一致）作为辅助观察；该配对未由运行取证
//!   确认，未命中或颜色不可用的条目跳过并记录说明。
//! - **RGB**：tag 1/2/3 为红、绿、蓝的零基波段索引；旧版（v1–v3）体中的
//!   三个 int32 同为波段索引，一并投影。
//! - **拉伸**：tag 1 为波段索引（对象成员 `+0x2c`）、tag 3 为
//!   `IRasterStretch::StretchType`（`+0x1b8`，`esriRasterStretchTypesEnum`）、
//!   tag 4 为 `StandardDeviationsParam`（`+0x1bc`）、tag 5 为 `Invert`
//!   （`+0x1e4`，VARIANT_BOOL）、tag 6 为 `BackgroundValues`（`+0x1dc`）。
//!   旧版 v1/v2 体中的同名三字段与 RasterIO 路径一一对应，同样投影。
//!   `CustomStretchMin/Max`（`+0x208`/`+0x218`）不进入持久化流，`min`/`max`
//!   恒为 `None`。
//! - **分级**：RasterRenderer.dll 10.1 的 `get_ClassCount`（`0x7c970ef0`）=
//!   `breaks.size() − 1`，`get_Break(i)`（`0x7c971050`）= `breaks[i]`，
//!   `get_Symbol(i)`（`0x7c9710f0`）与 `get_Label(i)`（`0x7c971290`）都取
//!   `ILegendGroup[0].Class(i)`：第 i 个区间对应第 i 个图例类，颜色取图例类
//!   符号，没有独立颜色数组。区间开闭未取证，投影只保留断点与类别，由写出层
//!   按 QGIS 离散着色的上界（含）语义写出并诊断。
//! - **唯一值**：`AddValue(heading, class, value)`（`0x7c99ec60`）以
//!   `(heading << 16) | class` 为键登记值，Load（`0x7c99f180`）把流内类别记录按
//!   同一键写入同一映射；`put_Symbol`/`get_Symbol`/`get_Label`
//!   （`0x7c99e8d0`/`0x7c99e9e0`/`0x7c99eae0`）取 `ILegendGroup[heading].Class(class)`。
//!   现代体（v3/v4）没有独立颜色数组；旧体（v1/v2）另有 UI 侧颜色枚举
//!   （`RasterUniqueValueColors`）与采样统计：10.1 旧 Load `0x7c9a3960` 读完
//!   颜色对象即释放（`0x7c9a3f47`），采样对只按索引回填 `+0x20c` 的唯一值
//!   集合，二者都不参与像元值到图例类的分派，投影只记录说明。旧体的波段
//!   字段在 `strings[0]`，现代体在 `strings[1]`。
//! - **离散颜色**：持久化 `colors` 是按像元值索引的数组，但两条原生来源的
//!   字节序不同：梯度路径（`FUN_7c968500`）逐色经 `IColor::get_RGB`
//!   （返回 `B<<16|G<<8|R`）写入 byte2/byte1/byte0、byte3 置 `0xff`，即
//!   `0xFFRRGGBB`；`IRasterColormap::RemappedColors` 路径（RasterDB.dll
//!   `0x7c09bb80`）按 `A<<24|B<<16|G<<8|R` 打包，即 `0xAABBGGRR`。流内
//!   没有区分两条路径的标记，投影按梯度路径拆成 RGB 与 alpha；后者会
//!   红蓝互换。`FUN_7c968250` 展开显示表时把 byte3 当 alpha。数组为空时
//!   原生由梯度/文本在运行时生成，未还原；数组非空时梯度与文本不参与
//!   颜色数组，不投影。
//! - **波段**：分级与唯一值渲染器只持久化波段名（ClassField/Field），投影用
//!   图层名称条目中读取器已对位的 `BandByName` 名称与索引定位；定位失败时按
//!   第 1 波段投影并诊断。
//! - **未接入**：SimpleRasterRenderer、SAIRenderer 的显示语义未闭合，保留
//!   说明，不猜测颜色。
//!
//! 投影结果只在读取器契约内成立；未在 ArcMap 10.1 或 QGIS 中人工验证。

use crate::layers::feature_layer_tail::{
    LegendClassEntry10_1, LegendClassPrefix10_1, LegendGroupSlot10_1,
};
use crate::layers::raster_classify_renderer::RasterClassifyRenderer10_1;
use crate::layers::raster_renderer::{
    DiscreteColorRenderer10_1, RasterRendererPrefix10_1, RasterRendererSlot10_1,
};
use crate::layers::raster_unique_value::{
    RasterUniqueValueLayout10_1, RasterUniqueValueRenderer10_1,
};
use crate::mapping::style_projection::{flatten_legend_classes, project_color, project_symbol};
use crate::model::{
    ArrowMarkerSymbol, CartographicLineSymbol, Color, FillSymbol, FontMarker, HashLineStroke,
    HashLineSymbol, LineSymbol, MarkerSymbol, RasterClassEntry, RasterColorEntry, RasterDrawing,
    RasterRenderer, RasterUniqueEntry, Symbol, SymbolLayer,
};
use crate::objects::display_symbol::SymbolSlotFull10_1;
use crate::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};

/// 图层已保存的 `(BandByName 名称, 零基波段索引)`，供渲染器的波段字段定位。
pub type RasterBandLookup<'a> = (&'a str, i32);

/// 从符号层序列取第一个可用的颜色；没有可用颜色时返回 `None`。
fn symbol_color(symbol: &Symbol) -> Option<Color> {
    symbol.layers.iter().find_map(|layer| match layer {
        SymbolLayer::Marker(MarkerSymbol { color, .. })
        | SymbolLayer::FontMarker(FontMarker { color, .. })
        | SymbolLayer::Line(LineSymbol { color, .. })
        | SymbolLayer::CartographicLine(CartographicLineSymbol { color, .. })
        | SymbolLayer::ArrowMarker(ArrowMarkerSymbol { color, .. })
        | SymbolLayer::Fill(FillSymbol { color, .. }) => match color {
            Color::Rgb { .. } => Some(*color),
            Color::Unsupported { .. } => None,
        },
        // 图片标记没有单一颜色：色表项不取色。
        SymbolLayer::Picture(_) => None,
        SymbolLayer::PictureFill(_) | SymbolLayer::PictureLine(_) => None,
        // 哈希线取首条刻线描边的颜色。
        SymbolLayer::HashLine(HashLineSymbol { strokes, .. }) => match strokes.first() {
            Some(HashLineStroke {
                color: color @ Color::Rgb { .. },
                ..
            }) => Some(*color),
            _ => None,
        },
        // 渐变与图案填充没有单一颜色：色表项不取色。
        SymbolLayer::GradientFill(_)
        | SymbolLayer::LinePatternFill(_)
        | SymbolLayer::PointPatternFill(_)
        | SymbolLayer::MarkerLine(_)
        | SymbolLayer::DotDensityFill(_) => None,
        SymbolLayer::Unsupported { .. } => None,
    })
}

/// 说明文本为空时的占位。
fn notes_or_default(notes: &[String]) -> String {
    if notes.is_empty() {
        "符号没有单一可用颜色".to_string()
    } else {
        notes.join("；")
    }
}

/// 图例类符号的单一颜色。
///
/// 栅格渲染器的图例类直接使用 RasterLayer.dll 的 ColorSymbol（与 RasterRgbSymbol
/// 共用持久化布局），其 IColor 就是类颜色；矢量符号投影不支持这两类，在此单独
/// 取色。其余符号沿用矢量投影。
fn legend_class_color(class: &LegendClassPrefix10_1, notes: &mut Vec<String>) -> Option<Color> {
    match &class.symbol {
        SymbolSlotFull10_1::ColorSymbol(body) | SymbolSlotFull10_1::RasterRgbSymbol(body) => {
            project_color(&body.color, notes)
        }
        SymbolSlotFull10_1::Null => {
            notes.push("图例类符号槽为空".to_string());
            None
        }
        symbol => project_symbol(symbol, notes)
            .as_ref()
            .and_then(symbol_color),
    }
}

/// 渲染器持久化的波段字段是波段名（ClassField/Field），图层侧以 `BandByName`
/// 查找。与图层已保存的波段名完全一致时返回其零基索引；否则按第 1 波段投影并诊断。
fn resolve_band(
    field: &str,
    bands: &[RasterBandLookup<'_>],
    what: &str,
    notes: &mut Vec<String>,
) -> i32 {
    if let Some((_, index)) = bands.iter().find(|(name, _)| *name == field) {
        return *index;
    }
    notes.push(format!(
        "raster-band-field-unresolved: {what}的波段字段 {field:?} 未能在图层已保存的波段名中定位，按第 1 波段写出"
    ));
    0
}

/// 按原生键 `(heading << 16) | class` 取新建的图例类；图例组或类为空、回引、
/// 越界时返回 `None`。
fn legend_class_at(
    groups: &[LegendGroupSlot10_1],
    heading: usize,
    class: usize,
) -> Option<&LegendClassPrefix10_1> {
    let group = match groups.get(heading)? {
        LegendGroupSlot10_1::LegendGroup(group) => group,
        LegendGroupSlot10_1::Null | LegendGroupSlot10_1::BackReference { .. } => return None,
    };
    match group.classes.get(class)? {
        LegendClassEntry10_1::NewObject(body) => Some(body),
        LegendClassEntry10_1::Null | LegendClassEntry10_1::BackReference { .. } => None,
    }
}

/// 色表渲染器：色值数组与展平图例类按序号配对。
fn project_colormap(
    legend_groups: &[LegendGroupSlot10_1],
    palette_values: &[i32],
    notes: &mut Vec<String>,
) -> Option<RasterRenderer> {
    let classes = flatten_legend_classes(legend_groups);
    if palette_values.is_empty() {
        notes.push("色表渲染器没有色值，未投影".to_string());
        return None;
    }
    if classes.len() != palette_values.len() {
        notes.push(format!(
            "色表渲染器的色值 {} 个与图例类 {} 个数量不一致，按较小数量配对",
            palette_values.len(),
            classes.len()
        ));
    }
    let mut entries = Vec::new();
    for (index, value) in palette_values.iter().enumerate() {
        let Some(class) = classes.get(index) else {
            notes.push(format!(
                "色表色值 {value}（序号 {index}）没有对应的图例类，跳过该条"
            ));
            continue;
        };
        let mut color_notes = Vec::new();
        let Some(color) = legend_class_color(class, &mut color_notes) else {
            notes.push(format!(
                "色表色值 {value} 的图例类没有可用颜色（{}），跳过该条",
                notes_or_default(&color_notes)
            ));
            continue;
        };
        entries.push(RasterColorEntry {
            value: *value,
            color,
            label: class.label.clone(),
        });
    }
    if entries.is_empty() {
        notes.push("色表渲染器没有可投影的色表条目".to_string());
        return None;
    }
    Some(RasterRenderer::Colormap { entries })
}

/// 分级渲染器：第 i 个断点区间对应 `ILegendGroup[0].Class(i)`。
///
/// 断点含 `ClassCount + 1` 个值；数量与图例类不一致时按较小数量配对并诊断。类别
/// 颜色不可用或图例类为空/回引时区间无法连续表达，整个渲染器不投影。
fn project_classify(
    body: &RasterClassifyRenderer10_1,
    bands: &[RasterBandLookup<'_>],
    notes: &mut Vec<String>,
) -> Option<RasterRenderer> {
    let band = resolve_band(&body.strings[0], bands, "分级渲染器", notes);
    if body.breaks.len() < 2 {
        notes.push(format!(
            "raster-classify-partial: 分级渲染器只有 {} 个断点，不足一个区间，未投影",
            body.breaks.len()
        ));
        return None;
    }
    let class_count = body.breaks.len() - 1;
    let Some(LegendGroupSlot10_1::LegendGroup(group)) = body.legend_groups.first() else {
        notes.push(
            "raster-classify-partial: 分级渲染器没有第 1 个图例组，类别颜色与标签不可得，未投影"
                .to_string(),
        );
        return None;
    };
    let count = class_count.min(group.classes.len());
    if class_count != group.classes.len() {
        notes.push(format!(
            "raster-classify-partial: 分级渲染器断点 {} 个（{class_count} 类）与图例类 {} 个数量不一致，按较小数量配对",
            body.breaks.len(),
            group.classes.len()
        ));
    }
    let breaks = &body.breaks[..=count];
    if breaks.iter().any(|value| !value.is_finite())
        || breaks.windows(2).any(|pair| pair[0] >= pair[1])
    {
        notes.push(format!(
            "raster-classify-partial: 分级渲染器前 {} 个断点含非有限值或未严格递增，未投影",
            breaks.len()
        ));
        return None;
    }
    let mut entries = Vec::with_capacity(count);
    for (index, class) in group.classes.iter().enumerate().take(count) {
        let legend = match class {
            LegendClassEntry10_1::NewObject(body) => body,
            LegendClassEntry10_1::Null | LegendClassEntry10_1::BackReference { .. } => {
                notes.push(format!(
                    "raster-classify-partial: 第 {} 个图例类为空或回引，体不在本槽；分级区间连续，未投影",
                    index + 1
                ));
                return None;
            }
        };
        let mut color_notes = Vec::new();
        let Some(color) = legend_class_color(legend, &mut color_notes) else {
            notes.push(format!(
                "raster-classify-partial: 第 {} 个图例类（标签 {:?}）没有可用颜色（{}），分级区间连续，未投影",
                index + 1,
                legend.label,
                notes_or_default(&color_notes)
            ));
            return None;
        };
        entries.push(RasterClassEntry {
            color,
            label: legend.label.clone(),
        });
    }
    Some(RasterRenderer::Classify {
        band,
        breaks: breaks.to_vec(),
        entries,
    })
}

/// Variant 标量 → 有限数值。
///
/// 只接受数值 VARTYPE（VT_I1/UI1/I2/UI2/I4/UI4/R4/R8）；VT_DATE/VT_CY 虽与 R8
/// 共用载荷、VT_BOOL/VT_ERROR 与 I4 共用载荷，但语义不是像元值，不换算。
fn variant_number(value: &PropertyValueObjectStream10_1, value_type: u16) -> Option<f64> {
    let PropertyValueObjectStream10_1::Inline(value) = value else {
        return None;
    };
    let number = match (value_type, value) {
        (0x10, PropertyValue10_1::Raw1(bytes)) => i8::from_le_bytes(*bytes) as f64,
        (0x11, PropertyValue10_1::Raw1(bytes)) => bytes[0] as f64,
        (0x02, PropertyValue10_1::Raw2(bytes)) => i16::from_le_bytes(*bytes) as f64,
        (0x12, PropertyValue10_1::Ui2(bytes)) => u16::from_le_bytes(*bytes) as f64,
        (0x03, PropertyValue10_1::Raw4(bytes)) => i32::from_le_bytes(*bytes) as f64,
        (0x13, PropertyValue10_1::Ui4(bytes)) => u32::from_le_bytes(*bytes) as f64,
        (0x04, PropertyValue10_1::Raw4(bytes)) => f32::from_le_bytes(*bytes) as f64,
        (0x05, PropertyValue10_1::Raw8(bytes)) => f64::from_le_bytes(*bytes),
        _ => return None,
    };
    number.is_finite().then_some(number)
}

/// 旧体（v1/v2）的 UI 侧颜色枚举与采样统计只记录说明，不进入投影。
///
/// 10.1 旧 Load `0x7c9a3960` 把 `RasterUniqueValueColors` 对象读入局部变量后
/// 在 `0x7c9a3f47..0x7c9a3f4d` 直接释放，没有存入渲染器，也没有其它可执行
/// 模块引用该接口 IID；因此枚举中的 4 字节色值没有消费方，字节序（OLE_COLOR
/// 还是 `0xAARRGGBB`）无从判定，保守不作为颜色来源。采样对
/// `(double 值, int32 集合索引)` 在 `0x7c9a3dd0..0x7c9a3dda` 按索引回填临时表，
/// 再在 `0x7c9a3df4..0x7c9a3e0f` 逐项加入 `obj+0x20c` 的唯一值集合；该集合
/// 只用于 `get_UniqueValues` 一侧，像元值到图例类的分派仍由分组值记录决定。
fn legacy_layout_notes(layout: &RasterUniqueValueLayout10_1, notes: &mut Vec<String>) {
    let RasterUniqueValueLayout10_1::Legacy {
        colors, samples, ..
    } = layout
    else {
        return;
    };
    if let Some(body) = &colors.body {
        let color_count: usize = body.entries.iter().map(|entry| entry.colors.len()).sum();
        notes.push(format!(
            "raster-unique-value-legacy: 旧体颜色枚举 {} 类 {} 个色值未参与投影（10.1 旧 Load 读取后即释放该对象，颜色取图例类符号）",
            body.entries.len(),
            color_count
        ));
    }
    if !samples.is_empty() {
        notes.push(format!(
            "raster-unique-value-legacy: 旧体采样统计 {} 对（值与唯一值集合索引）未参与投影（Load 仅按索引回填唯一值集合，类别以分组值记录为准）",
            samples.len()
        ));
    }
}

/// 唯一值渲染器：类别键指向图例类，像元值列表在类别记录中。
fn project_unique_value(
    body: &RasterUniqueValueRenderer10_1,
    bands: &[RasterBandLookup<'_>],
    notes: &mut Vec<String>,
) -> Option<RasterRenderer> {
    legacy_layout_notes(&body.layout, notes);
    // 旧体 Load `0x7c9a3960`：strings[0] → Field；现代体 Load `0x7c99f180`：strings[1]。
    let field_index = usize::from(body.version >= 3);
    let Some(field) = body.strings.get(field_index) else {
        notes.push(format!(
            "raster-unique-value-partial: 唯一值渲染器 v{} 只有 {} 个表头字符串，取不到波段字段，未投影",
            body.version,
            body.strings.len()
        ));
        return None;
    };
    let band = resolve_band(field, bands, "唯一值渲染器", notes);
    let mut entries = Vec::new();
    for (position, class) in body.classes.iter().enumerate() {
        let heading = (class.key >> 16) as usize;
        let index = (class.key & 0xFFFF) as usize;
        let Some(legend) = legend_class_at(&body.legend_groups, heading, index) else {
            notes.push(format!(
                "raster-unique-value-partial: 第 {} 个类别（键 {:#010x}，图例组 {heading}，类 {index}）没有对应的新建图例类，跳过该类",
                position + 1,
                class.key
            ));
            continue;
        };
        if class.values.len() != class.value_types.len() {
            notes.push(format!(
                "raster-unique-value-partial: 第 {} 个类别的值 {} 个与类型 {} 个数量不一致，跳过该类",
                position + 1,
                class.values.len(),
                class.value_types.len()
            ));
            continue;
        }
        let mut values = Vec::with_capacity(class.values.len());
        for (value_index, (value, value_type)) in
            class.values.iter().zip(&class.value_types).enumerate()
        {
            let Some(value) = variant_number(value, *value_type) else {
                notes.push(format!(
                    "raster-unique-value-partial: 第 {} 个类别的第 {} 个值（VARTYPE {:#06x}）不是可写出的数值，跳过该值",
                    position + 1,
                    value_index + 1,
                    value_type
                ));
                continue;
            };
            values.push(value);
        }
        if values.is_empty() {
            notes.push(format!(
                "raster-unique-value-partial: 第 {} 个类别没有可写出的像元值，跳过该类",
                position + 1
            ));
            continue;
        }
        let mut color_notes = Vec::new();
        let Some(color) = legend_class_color(legend, &mut color_notes) else {
            notes.push(format!(
                "raster-unique-value-partial: 第 {} 个类别（标签 {:?}）没有可用颜色（{}），跳过该类",
                position + 1,
                legend.label,
                notes_or_default(&color_notes)
            ));
            continue;
        };
        entries.push(RasterUniqueEntry {
            values,
            color,
            label: legend.label.clone(),
        });
    }
    if entries.is_empty() {
        notes.push("raster-unique-value-partial: 唯一值渲染器没有可投影的类别".to_string());
        return None;
    }
    Some(RasterRenderer::UniqueValue { band, entries })
}

/// 离散颜色渲染器：持久化颜色数组按像元值索引，元素按 `0xAARRGGBB` 解码。
///
/// 梯度路径写 `0xFFRRGGBB`，`IRasterColormap::RemappedColors` 路径写
/// `0xAABBGGRR`；流内无法区分，这里按梯度路径解码（后者会红蓝互换）。
/// 数组为空时原生在运行时由梯度/文本生成，该路径未还原；数组非空时梯度与
/// 文本不参与颜色数组，因此不投影。
fn project_discrete_color(
    body: &DiscreteColorRenderer10_1,
    notes: &mut Vec<String>,
) -> Option<RasterRenderer> {
    if body.colors.is_empty() {
        notes.push(
            "raster-discrete-partial: 离散颜色渲染器没有持久化颜色，原生在运行时按梯度/文本生成，未投影"
                .to_string(),
        );
        return None;
    }
    Some(RasterRenderer::DiscreteColor {
        colors: body
            .colors
            .iter()
            .map(|value| Color::Rgb {
                r: (value >> 16) as u8,
                g: (value >> 8) as u8,
                b: *value as u8,
                alpha: (value >> 24) as u8,
            })
            .collect(),
    })
}

/// 把渲染器槽投影为栅格绘制描述；返回 `(投影, 说明)`。
///
/// 槽为空或回引时投影为 `None`；可识别的类按已确认字段投影，其余类保留
/// 说明。`body` 不完整（读取器在体内停止）时仍投影已确认前缀，并追加说明。
/// 没有图层波段信息时等价于 `bands` 为空。
pub fn project_raster_drawing(
    slot: &RasterRendererSlot10_1,
) -> (Option<RasterDrawing>, Vec<String>) {
    project_raster_drawing_with_bands(slot, &[])
}

/// 同 [`project_raster_drawing`]，`bands` 为图层已保存的 `(BandByName 名称, 零基索引)`，
/// 供分级与唯一值渲染器的波段字段定位。
pub fn project_raster_drawing_with_bands(
    slot: &RasterRendererSlot10_1,
    bands: &[RasterBandLookup<'_>],
) -> (Option<RasterDrawing>, Vec<String>) {
    let mut notes = Vec::new();
    let Some(body) = &slot.body else {
        notes.push("栅格渲染器槽为空或回引，未投影".to_string());
        return (None, notes);
    };
    let renderer = match body {
        RasterRendererPrefix10_1::Colormap {
            legend_groups,
            palette_values,
            tail,
            stop,
            ..
        } => {
            if tail.is_none() {
                notes.push(format!(
                    "色表渲染器体未完整消费（{}），只投影已确认的色值与图例类",
                    stop.clone().unwrap_or_else(|| "原因未记录".to_string())
                ));
            }
            project_colormap(legend_groups, palette_values, &mut notes)
        }
        RasterRendererPrefix10_1::Rgb { bands, tail, .. } => {
            if tail.is_none() {
                notes.push("RGB 渲染器体未完整消费，只投影已确认的波段".to_string());
            }
            Some(RasterRenderer::Rgb {
                red_band: bands[0],
                green_band: bands[1],
                blue_band: bands[2],
            })
        }
        RasterRendererPrefix10_1::LegacyRgb(legacy) => Some(RasterRenderer::Rgb {
            red_band: legacy.bands[0],
            green_band: legacy.bands[1],
            blue_band: legacy.bands[2],
        }),
        RasterRendererPrefix10_1::Stretch(stretch) => Some(RasterRenderer::Stretch {
            band: stretch.band,
            stretch_type: stretch.stretch_type,
            standard_deviations: Some(stretch.double_a),
            invert: Some(stretch.long_a != 0),
            background_value: Some(stretch.double_b),
            min: None,
            max: None,
        }),
        RasterRendererPrefix10_1::Simple { .. } => {
            notes.push("SimpleRasterRenderer 的显示语义未闭合，未投影".to_string());
            return (None, notes);
        }
        RasterRendererPrefix10_1::Sai { .. } => {
            notes.push("SAIRenderer 的显示语义未闭合，未投影".to_string());
            return (None, notes);
        }
        RasterRendererPrefix10_1::Discrete(body) => project_discrete_color(body, &mut notes),
        RasterRendererPrefix10_1::UniqueValue(body) => {
            project_unique_value(body, bands, &mut notes)
        }
        RasterRendererPrefix10_1::Classify(body) => project_classify(body, bands, &mut notes),
    };
    let Some(renderer) = renderer else {
        return (None, notes);
    };
    (
        Some(RasterDrawing {
            renderer,
            notes: notes.clone(),
        }),
        notes,
    )
}
