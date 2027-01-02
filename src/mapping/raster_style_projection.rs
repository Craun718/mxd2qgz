//! 栅格渲染器槽到中间模型（[`crate::model::RasterDrawing`]）的投影。
//!
//! 与矢量 `style_projection` 相同，本模块不新增字段解释，只搬运读取器已确认
//! 的字段（证据见 `docs/mxd-10.1-raster-renderer.md`）：
//!
//! - **色表**：原生 Load `0x7c962350` 把 ILegendGroup 数组读入渲染器 `+0x4c`，
//!   把色值 LONG 数组读入 `+0x194`（Save `0x7c962500` 对称写出）。ArcObjects
//!   的 IRasterColormapRenderer 以等长的 Values/Colors/Labels 暴露色表，投影
//!   因此按图例类原始槽位取同序号的色值，空类或回引类仍占一个槽位。
//!   参考样本的 256 个色值与 256 个图例类按序一一对应（标签与色值一致），
//!   仅作辅助观察。该配对未由运行取证确认，未命中或颜色不可用的条目跳过
//!   并记录说明。整组回引的类数未知时停止后续配对。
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
//!   符号，没有独立颜色数组。10.1 原生取证（见
//!   `docs/mxd-10.1-raster-classify-boundary.md`）确认区间为上界含：第 i 个区间
//!   `breaks[i]..=breaks[i+1]`（首类向下延伸，末类向上延伸），与 QGIS DISCRETE
//!   在有限值 `x ≤ breaks.last()` 上逐点一致。v2+ 的 `numeric_fields.short_a`
//!   为 `SortClassesAscending`（`VARIANT_TRUE = 0xffff` 为升序，其它值在 Init
//!   `0x7c9742a0` 反转类序为 `n−2−j`）。
//! - **唯一值**：`AddValue(heading, class, value)`（`0x7c99ec60`）以
//!   `(heading << 16) | class` 为键登记值，Load（`0x7c99f180`）把流内类别记录按
//!   同一键写入同一映射；`put_Symbol`/`get_Symbol`/`get_Label`
//!   （`0x7c99e8d0`/`0x7c99e9e0`/`0x7c99eae0`）取 `ILegendGroup[heading].Class(class)`。
//!   现代体（v3/v4）没有独立颜色数组；旧体（v1/v2）另有 UI 侧颜色枚举
//!   （`RasterUniqueValueColors`）与采样统计：10.1 旧 Load `0x7c9a3960` 读完
//!   颜色对象即释放（`0x7c9a3f47`），采样对只按索引回填 `+0x20c` 的唯一值
//!   集合，二者都不参与像元值到图例类的分派，投影只记录说明。旧体的波段
//!   字段在 `strings[0]`，现代体在 `strings[1]`。
//! - **离散颜色**：持久化 `colors` 是按像元值索引的数组。虽然存在两种写入来源
//!   （梯度路径 `FUN_7c968500` 写 `0xFFRRGGBB`，`IRasterColormap::RemappedColors`
//!   路径 RasterDB.dll `0x7c09bb80` 按 `0xAABBGGRR` 打包），但 10.1 静态分析
//!   （见 `docs/mxd-10.1-raster-classify-boundary.md` 证据 3 与
//!   `docs/mxd-10.1-raster-discrete-draw.md`）表明 `FUN_7c968250` 与 Draw 显示
//!   路径固定按 `0xAARRGGBB`（内存 BGRA，byte3 为 alpha）解释，与来源无关。
//!   投影按 `0xAARRGGBB` 拆成 RGB 与 alpha。数组为空时原生由梯度/文本在运行时
//!   生成，未还原；数组非空时梯度与文本不参与颜色数组，不投影。
//! - **离散颜色的显示参数**：透明度由图层侧 `RasterLayer` 的无版本门
//!   `int32` 字段 `long_f4`（`ILayerEffects::Transparency`）持久化；对比度
//!   与亮度由 `RasterLayer` 的 RasterIO `tag 35`（`shorts_35_to_37[0]`，
//!   `ILayerEffects::Contrast`）与 `tag 36`（`shorts_35_to_37[1]`，
//!   `ILayerEffects::Brightness`）持久化（`tag 37` 是 `SupportsInteractive`，
//!   不是透明度）。`tail.raster_io` 存在时按原生覆盖关系用 `tag 35`/`tag 36`
//!   覆盖渲染器共用体 v1 的 `Legacy[1..=2]`；`tail.raster_io` 缺失时保留
//!   `Legacy[1..=2]`。上述字段经 [`project_raster_drawing_with_tail`] 注入，
//!   `0` 归一为 `None`（见 `docs/mxd-10.1-raster-discrete-audit.md` §1）。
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
use crate::layers::raster_layer_tail::RasterLayerTail10_1;
use crate::layers::raster_renderer::{
    DiscreteColorRenderer10_1, RasterRendererPrefix10_1, RasterRendererSharedLayout10_1,
    RasterRendererSlot10_1,
};
use crate::layers::raster_unique_value::{
    RasterUniqueValueLayout10_1, RasterUniqueValueRenderer10_1,
};
use crate::mapping::style_projection::{project_color, project_symbol};
use crate::model::{
    ArrowMarkerSymbol, CartographicLineSymbol, Color, FillSymbol, FontMarker, HashLineStroke,
    HashLineSymbol, LineSymbol, MarkerSymbol, RasterClassEntry, RasterColorEntry,
    RasterDisplayEffects, RasterDrawing, RasterRenderer, RasterUniqueEntry, Symbol, SymbolLayer,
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
/// 查找。10.1 `RasterCoreLib.dll` 的 `RasterBandCollection::get_BandIndex`
/// （`0x7bf13240`）与 `get_BandByName`（`0x7bf13310`）逐项比较 UTF-16 码元
/// （区分大小写、首个命中即返回、未命中返回 `-1` / `E_FAIL`，不回退第 1 波段）。
/// 此处与图层已保存的波段名完全一致时返回其零基索引；否则按第 1 波段投影并诊断。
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

/// 色表渲染器：跨组累加原始槽位，缺失的图例类不能让后续色值前移。
fn project_colormap(
    legend_groups: &[LegendGroupSlot10_1],
    palette_values: &[i32],
    notes: &mut Vec<String>,
) -> Option<RasterRenderer> {
    if palette_values.is_empty() {
        notes.push("色表渲染器没有色值，未投影".to_string());
        return None;
    }
    let mut entries = Vec::new();
    let mut group_sizes = std::collections::HashMap::new();
    let mut slots = 0usize;
    let mut count_known = true;
    for group in legend_groups {
        let group = match group {
            LegendGroupSlot10_1::Null => continue,
            LegendGroupSlot10_1::LegendGroup(group) => group,
            LegendGroupSlot10_1::BackReference { key, .. } => {
                // 回引本身不带类数，只能从本色表中已出现的同键组恢复。
                let Some(&count) = group_sizes.get(key) else {
                    notes.push(format!(
                        "色表图例组回引键 {key} 的类数未知，从序号 {slots} 起停止配对"
                    ));
                    count_known = false;
                    break;
                };
                notes.push(format!("色表图例组回引键 {key}，跳过对应的 {count} 个槽位"));
                slots = slots.saturating_add(count);
                continue;
            }
        };
        group_sizes.insert(group.key, group.classes.len());
        for (index, class) in (slots..palette_values.len()).zip(&group.classes) {
            let value = palette_values[index];
            let LegendClassEntry10_1::NewObject(class) = class else {
                notes.push(format!(
                    "色表色值 {value}（序号 {index}）的图例类为空或回引，跳过该条"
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
                value,
                color,
                label: class.label.clone(),
            });
        }
        slots = slots.saturating_add(group.classes.len());
    }
    if count_known && slots != palette_values.len() {
        notes.push(format!(
            "色表渲染器的色值 {} 个与图例类槽位 {slots} 个数量不一致，按较小数量配对",
            palette_values.len()
        ));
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
    // 10.1 Init 0x7c9742a0：`obj+0x1fc`（v2+ 读取器 short_a）为 SortClassesAscending；
    // ctor 默认 0xffff（VARIANT_TRUE，升序），非 0xffff 时类索引反转为 n−2−j。
    if body
        .numeric_fields
        .as_ref()
        .is_some_and(|fields| fields.short_a != 0xffff)
    {
        entries.reverse();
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

/// 从 `RasterLayerTail10_1` 提取图层级显示参数（`ILayerEffects`）。
///
/// 按 `docs/mxd-10.1-raster-discrete-audit.md` §1 复核结果：
/// - `long_f4`（无版本门 `int32`）是 `ILayerEffects::Transparency`（`0` 归一为 `None`）；
/// - `raster_io.shorts_35_to_37[0]`（tag 35）是 `ILayerEffects::Contrast`；
/// - `raster_io.shorts_35_to_37[1]`（tag 36）是 `ILayerEffects::Brightness`；
/// - `raster_io.shorts_35_to_37[2]`（tag 37）是 `SupportsInteractive`，不是透明度。
fn layer_effects(
    tail: Option<&RasterLayerTail10_1>,
) -> (Option<i32>, Option<(Option<i32>, Option<i32>)>) {
    let Some(tail) = tail else {
        return (None, None);
    };
    let transparency = (tail.long_f4 != 0).then_some(tail.long_f4);
    let contrast_brightness = tail.raster_io.as_ref().map(|io| {
        let contrast = io.shorts_35_to_37[0] as i16;
        let brightness = io.shorts_35_to_37[1] as i16;
        (
            (contrast != 0).then_some(i32::from(contrast)),
            (brightness != 0).then_some(i32::from(brightness)),
        )
    });
    (transparency, contrast_brightness)
}

/// 10.1 显示参数 → 模型。
///
/// 透明度来自图层尾段 `long_f4`（`ILayerEffects::Transparency`）；若图层尾段含
/// `raster_io`，则按 `docs/mxd-10.1-raster-discrete-audit.md` §1.2 的覆盖关系
/// 用 tag 35（`Contrast`）/ tag 36（`Brightness`）覆盖渲染器共用体值。
/// 若 `tail.raster_io` 缺失，则保留旧共用体 v1 的 `Legacy[1]`/`Legacy[2]`；
/// v2–v9 的 RasterIO 分支把 tag 2/3 写到 `+0xd0`/`+0xd4`（色表类字段），不写
/// `+0x114`/`+0x118`。原生 0 即恒等，归一为 `None`。超出 ±100 的值没有从 10.1
/// 外部 API 核对取值范围，仍按原生公式投影并诊断，由写出层钳制。
fn project_discrete_effects(
    layout: &RasterRendererSharedLayout10_1,
    transparency: Option<i32>,
    layer_contrast_brightness: Option<(Option<i32>, Option<i32>)>,
    notes: &mut Vec<String>,
) -> RasterDisplayEffects {
    let effects = if let Some((contrast, brightness)) = layer_contrast_brightness {
        RasterDisplayEffects {
            transparency,
            brightness,
            contrast,
        }
    } else {
        match layout {
            RasterRendererSharedLayout10_1::Legacy(values) => RasterDisplayEffects {
                transparency,
                brightness: (values[1] != 0).then_some(values[1]),
                contrast: (values[2] != 0).then_some(values[2]),
            },
            _ => {
                notes.push(
                    "raster-discrete-effects-partial: 共用体 RasterIO（v2–v9）不持久化亮度/对比度\
                     （tag 2/3 写入 obj+0xd0/+0xd4 的色表类字段），且缺少图层侧 RasterIO tag 35/36，未映射"
                        .to_string(),
                );
                RasterDisplayEffects {
                    transparency,
                    brightness: None,
                    contrast: None,
                }
            }
        }
    };
    for (name, value) in [("亮度", effects.brightness), ("对比度", effects.contrast)] {
        if let Some(value) = value.filter(|value| value.unsigned_abs() > 100) {
            notes.push(format!(
                "raster-discrete-effects-out-of-range: 离散颜色渲染器的{name} {value} 超出 \
                 −100..100（10.1 外部 API 的取值范围未从证据核对），仍按原生公式映射，QGIS 侧钳制"
            ));
        }
    }
    effects
}

/// 离散颜色渲染器：持久化颜色数组按像元值索引，元素按 `0xAARRGGBB` 解码。
///
/// 10.1 Draw 显示固定按 `0xAARRGGBB`（内存 BGRA，byte3 为 alpha）解释，
/// 与写入来源无关（见 `docs/mxd-10.1-raster-classify-boundary.md` 证据 3）。
/// 数组为空时原生在运行时由梯度/文本生成，该路径未还原；数组非空时梯度与
/// 文本不参与颜色数组，因此不投影。显示参数见 [`project_discrete_effects`]。
fn project_discrete_color(
    body: &DiscreteColorRenderer10_1,
    transparency: Option<i32>,
    layer_contrast_brightness: Option<(Option<i32>, Option<i32>)>,
    notes: &mut Vec<String>,
) -> Option<RasterRenderer> {
    if body.colors.is_empty() {
        notes.push(
            "raster-discrete-partial: 离散颜色渲染器没有持久化颜色，原生在运行时按梯度/文本生成，未投影"
                .to_string(),
        );
        return None;
    }
    let effects = project_discrete_effects(
        &body.shared.layout,
        transparency,
        layer_contrast_brightness,
        notes,
    );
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
        effects,
    })
}

/// 把渲染器槽投影为栅格绘制描述；返回 `(投影, 说明)`。
///
/// 槽为空或回引时投影为 `None`；可识别的类按已确认字段投影，其余类保留
/// 说明。`body` 不完整（读取器在体内停止）时仍投影已确认前缀，并追加说明。
/// 没有图层波段信息与尾段时等价于 `bands` 为空、`tail` 为 `None`。
pub fn project_raster_drawing(
    slot: &RasterRendererSlot10_1,
) -> (Option<RasterDrawing>, Vec<String>) {
    project_raster_drawing_with_tail(slot, &[], None)
}

/// 同 [`project_raster_drawing`]，`bands` 为图层已保存的 `(BandByName 名称, 零基索引)`，
/// 供分级与唯一值渲染器的波段字段定位。
pub fn project_raster_drawing_with_bands(
    slot: &RasterRendererSlot10_1,
    bands: &[RasterBandLookup<'_>],
) -> (Option<RasterDrawing>, Vec<String>) {
    project_raster_drawing_with_tail(slot, bands, None)
}

/// 同 [`project_raster_drawing_with_bands`]，`tail` 为图层尾段；从中提取
/// `long_f4`（`ILayerEffects::Transparency`），并在存在 `raster_io` 时用
/// tag 35/36（`Contrast`/`Brightness`）覆盖离散颜色渲染器的显示参数。
pub fn project_raster_drawing_with_tail(
    slot: &RasterRendererSlot10_1,
    bands: &[RasterBandLookup<'_>],
    tail: Option<&RasterLayerTail10_1>,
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
        RasterRendererPrefix10_1::Discrete(body) => {
            let (transparency, layer_contrast_brightness) = layer_effects(tail);
            project_discrete_color(body, transparency, layer_contrast_brightness, &mut notes)
        }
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
