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
//! - **未接入**：SimpleRasterRenderer、SAIRenderer、RasterDiscreteColorRenderer、
//!   唯一值与分级渲染器的类别/断点绑定未闭合，保留说明，不猜测颜色。
//!
//! 投影结果只在读取器契约内成立；未在 ArcMap 10.1 或 QGIS 中人工验证。

use crate::layers::feature_layer_tail::LegendGroupSlot10_1;
use crate::layers::raster_renderer::{RasterRendererPrefix10_1, RasterRendererSlot10_1};
use crate::model::{
    ArrowMarkerSymbol, CartographicLineSymbol, Color, FillSymbol, FontMarker, LineSymbol,
    MarkerSymbol, RasterColorEntry, RasterDrawing, RasterRenderer, Symbol, SymbolLayer,
};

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
        // 渐变与图案填充没有单一颜色：色表项不取色。
        SymbolLayer::GradientFill(_)
        | SymbolLayer::LinePatternFill(_)
        | SymbolLayer::PointPatternFill(_)
        | SymbolLayer::MarkerLine(_)
        | SymbolLayer::DotDensityFill(_) => None,
        SymbolLayer::Unsupported { .. } => None,
    })
}

/// 色表渲染器：色值数组与展平图例类按序号配对。
fn project_colormap(
    legend_groups: &[LegendGroupSlot10_1],
    palette_values: &[i32],
    notes: &mut Vec<String>,
) -> Option<RasterRenderer> {
    let classes = crate::mapping::style_projection::flatten_legend_classes(legend_groups);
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
        let mut symbol_notes = Vec::new();
        let Some(symbol) =
            crate::mapping::style_projection::project_symbol(&class.symbol, &mut symbol_notes)
        else {
            notes.push(format!(
                "色表色值 {value} 的图例类符号不可用（{}），跳过该条",
                symbol_notes.join("；")
            ));
            continue;
        };
        let Some(color) = symbol_color(&symbol) else {
            notes.push(format!(
                "色表色值 {value} 的图例类符号没有可用颜色，跳过该条"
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

/// 把渲染器槽投影为栅格绘制描述；返回 `(投影, 说明)`。
///
/// 槽为空或回引时投影为 `None`；可识别的类按已确认字段投影，其余类保留
/// 说明。`body` 不完整（读取器在体内停止）时仍投影已确认前缀，并追加说明。
pub fn project_raster_drawing(
    slot: &RasterRendererSlot10_1,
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
        RasterRendererPrefix10_1::Discrete(_) => {
            notes.push("RasterDiscreteColorRenderer 的颜色值语义未闭合，未投影".to_string());
            return (None, notes);
        }
        RasterRendererPrefix10_1::UniqueValue(_) => {
            notes.push("RasterUniqueValueRenderer 的类别键与图例类绑定未闭合，未投影".to_string());
            return (None, notes);
        }
        RasterRendererPrefix10_1::Classify(_) => {
            notes.push("RasterClassifyRenderer 的断点与图例类绑定未闭合，未投影".to_string());
            return (None, notes);
        }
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
