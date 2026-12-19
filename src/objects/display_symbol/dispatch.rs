//! ArcMap 10.1 符号槽分派、符号类型检查和嵌套停止点传播。

use super::*;
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::objects::element_body::{
    TEXT_SYMBOL_CLASS_ID, TextSymbolBody10_1, read_text_symbol_body_10_1,
};
use crate::objects::picture_fill_symbol::{
    PICTURE_FILL_SYMBOL_CLASS_ID, PictureFillSymbolBody10_1, read_picture_fill_symbol_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::storage::object_stream::{ObjectHeader, read_header_10_1};
use crate::stream::native_string::read_atl_bstr_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub(crate) const MARKER_SYMBOL_CLASSES: &[[u8; 16]] = &[
    SIMPLE_MARKER_SYMBOL_CLASS_ID,
    MULTI_LAYER_MARKER_SYMBOL_CLASS_ID,
    CHARACTER_MARKER_SYMBOL_CLASS_ID,
    PICTURE_MARKER_SYMBOL_CLASS_ID,
    ARROW_MARKER_SYMBOL_CLASS_ID,
    URL_PICTURE_MARKER_SYMBOL_CLASS_ID,
    SIMPLE_MARKER_3D_SYMBOL_CLASS_ID,
    CHARACTER_MARKER_3D_SYMBOL_CLASS_ID,
    MARKER_3D_SYMBOL_CLASS_ID,
];

pub(crate) const LINE_SYMBOL_CLASSES: &[[u8; 16]] = &[
    SIMPLE_LINE_SYMBOL_CLASS_ID,
    MARKER_LINE_SYMBOL_CLASS_ID,
    CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
    HASH_LINE_SYMBOL_CLASS_ID,
    MULTI_LAYER_LINE_SYMBOL_CLASS_ID,
    PICTURE_LINE_SYMBOL_CLASS_ID,
    SIMPLE_LINE_3D_SYMBOL_CLASS_ID,
    TEXTURE_LINE_SYMBOL_CLASS_ID,
];

pub(crate) const FILL_SYMBOL_CLASSES: &[[u8; 16]] = &[
    SIMPLE_FILL_SYMBOL_CLASS_ID,
    MULTI_LAYER_FILL_SYMBOL_CLASS_ID,
    PICTURE_FILL_SYMBOL_CLASS_ID,
    COLOR_SYMBOL_CLASS_ID,
    COLOR_RAMP_SYMBOL_CLASS_ID,
    RASTER_RGB_SYMBOL_CLASS_ID,
    LINE_FILL_SYMBOL_CLASS_ID,
    MARKER_FILL_SYMBOL_CLASS_ID,
    GRADIENT_FILL_SYMBOL_CLASS_ID,
    DOT_DENSITY_FILL_SYMBOL_CLASS_ID,
    TEXTURE_FILL_SYMBOL_CLASS_ID,
];

/// 读取器已确认实现 ISymbol 的类。
pub(crate) fn is_supported_symbol_class(class_id: [u8; 16]) -> bool {
    MARKER_SYMBOL_CLASSES.contains(&class_id)
        || LINE_SYMBOL_CLASSES.contains(&class_id)
        || FILL_SYMBOL_CLASSES.contains(&class_id)
        || matches!(
            class_id,
            TEXT_SYMBOL_CLASS_ID
                | CO_TEXT_MARKER_SYMBOL_CLASS_ID
                | SYMBOL_MIMIC_CLASS_ID
                | BAR_CHART_SYMBOL_CLASS_ID
                | PIE_CHART_SYMBOL_CLASS_ID
                | STACKED_CHART_SYMBOL_CLASS_ID
        )
}

/// 槽位在体字段序中的类别（停止原因与诊断用）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplaySlotKind10_1 {
    /// ISymbol 槽（SimpleFillSymbol 轮廓、HashLineSymbol 首槽、
    /// SimpleLineDecorationElement 符号槽等）。
    Symbol,
    /// IMarkerSymbol 槽（MarkerLineSymbol 首槽、DotDensityFillSymbol 点数组）。
    MarkerSymbol,
    /// IColor 槽（各符号的颜色槽）。
    Color,
    /// ITemplate 槽（MarkerLine/CartographicLine/HashLine）。
    Template,
    /// ILineDecoration 槽（同上三类）。
    LineDecoration,
    /// ILineSymbol 槽（MultiLayerLineSymbol 层数组）。
    LineSymbol,
    /// IFillSymbol 槽（MultiLayerFillSymbol 层数组）。
    FillSymbol,
    /// IColorRamp 槽（GradientFillSymbol；实现类未闭合，新对象 = 停止）。
    ColorRamp,
    /// IFontDisp 槽（CharacterMarkerSymbol 字体槽；实现类未闭合 = 停止）。
    Font,
    /// IMarkerBackground 槽（MultiLayerMarkerSymbol 版本 ≥2；实现类未闭合）。
    MarkerBackground,
    /// ITextBackground 槽（TextSymbol 的文字背景）。
    TextBackground,
    /// IPicture 槽（PictureMarkerSymbol 图像类型 3 / 历史路径；实现类未闭合）。
    Picture,
    /// IPictureFillSymbol 槽（PictureLineSymbol；实现类未闭合 = 停止）。
    PictureFillSymbol,
    /// ILineDecorationElement 槽（LineDecoration 元素数组）。
    LineDecorationElement,
}

/// 归约符号类槽位的停止：`Unsupported` → 本体槽位停止；嵌套体含 `stop` →
/// 嵌套未完整停止；其余无停止。`kind` 为调用者槽位的类别（进入停止原因）。
/// 公开给宿主（渲染器/图例类/元素体）在分派后透传停止原因。
pub fn slot_stop_10_1(
    slot: &DisplaySymbolSlot10_1,
    kind: DisplaySlotKind10_1,
) -> Option<SymbolStop10_1> {
    match slot {
        DisplaySymbolSlot10_1::Unsupported { class_id, key } => Some(SymbolStop10_1::Slot {
            kind,
            class_id: *class_id,
            key: *key,
        }),
        DisplaySymbolSlot10_1::SimpleMarkerSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_MARKER_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        DisplaySymbolSlot10_1::SimpleLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        DisplaySymbolSlot10_1::SimpleFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        DisplaySymbolSlot10_1::MarkerLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: MARKER_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        DisplaySymbolSlot10_1::CartographicLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        DisplaySymbolSlot10_1::HashLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: HASH_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        _ => None,
    }
}

/// 归约颜色槽位的停止：`Unsupported` → 本体槽位停止；其余无停止。
pub(super) fn color_slot_stop(color: &ColorSlot10_1) -> Option<SymbolStop10_1> {
    match color {
        ColorSlot10_1::Unsupported { class_id, key } => Some(SymbolStop10_1::Slot {
            kind: DisplaySlotKind10_1::Color,
            class_id: *class_id,
            key: *key,
        }),
        _ => None,
    }
}

/// ISymbol/IMarkerSymbol 类槽位条目的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum DisplaySymbolSlot10_1 {
    /// 16 字节全零类标识：空引用。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 SimpleMarkerSymbol 对象（前轮闭合；体内停止经其 `stop` 传播）。
    SimpleMarkerSymbol(Box<SimpleMarkerSymbolPrefix10_1>),
    /// 新 SimpleLineSymbol 对象。
    SimpleLineSymbol(Box<SimpleLineSymbolBody10_1>),
    /// 新 SimpleFillSymbol 对象。
    SimpleFillSymbol(Box<SimpleFillSymbolBody10_1>),
    /// 新 MarkerLineSymbol 对象。
    MarkerLineSymbol(Box<MarkerLineSymbolBody10_1>),
    /// 新 CartographicLineSymbol 对象。
    CartographicLineSymbol(Box<CartographicLineSymbolBody10_1>),
    /// 新 HashLineSymbol 对象。
    HashLineSymbol(Box<HashLineSymbolBody10_1>),
    /// 新对象但类标识不在闭合集合：游标已回退到该槽位起点、登记表未保留
    /// 该键（本读取器内部完成回退，调用者据此停止）。
    Unsupported { class_id: [u8; 16], key: u32 },
}

/// 从当前位置读取一个符号类槽位对象条目并按类标识分派。
///
/// 支持的闭合类：SimpleMarkerSymbol（前轮）、SimpleLineSymbol/
/// SimpleFillSymbol/MarkerLineSymbol/CartographicLineSymbol/HashLineSymbol
/// （第一轮）与 Template/LineDecoration/MultiLayer 三族/CharacterMarker/
/// PictureMarker/PictureLine/ArrowMarker/LineFill/MarkerFill/GradientFill/
/// DotDensityFill（第二轮）。新对象类未知时回退到槽位起点并返回
/// [`DisplaySymbolSlot10_1::Unsupported`]。`depth` 为剩余允许嵌套层数：为 0
/// 时报 `ErrorKind::InvalidInput`（防栈溢出的读取器自身限额，非原生限制）。
/// 全部过程在 trial 游标与 trial 登记表上进行，任何失败不推进调用者游标、
/// 不修改登记表。
pub fn read_display_symbol_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DisplaySymbolSlot10_1> {
    let origin = reader.clone();
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let entry = read_object_entry_10_1(&mut trial, &mut staged)?;
    let result = match entry {
        ObjectEntry10_1::Null => DisplaySymbolSlot10_1::Null,
        ObjectEntry10_1::BackReference { class_id, key } => {
            DisplaySymbolSlot10_1::BackReference { class_id, key }
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            // 深度限额在需要解析新对象体时才生效（空标记与回引不消耗深度）。
            if depth == 0 {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "符号槽位 offset 0x{:x}: 嵌套深度超过读取器限额 \
                         {MAX_SYMBOL_NESTING_DEPTH}（防栈溢出，非原生限制）",
                        origin.position()
                    ),
                ));
            }
            let slot = if class_id == SIMPLE_MARKER_SYMBOL_CLASS_ID {
                DisplaySymbolSlot10_1::SimpleMarkerSymbol(Box::new(
                    read_simple_marker_symbol_body_10_1(&mut trial, max_bytes, &mut staged, key)?,
                ))
            } else if class_id == SIMPLE_LINE_SYMBOL_CLASS_ID {
                DisplaySymbolSlot10_1::SimpleLineSymbol(Box::new(
                    read_simple_line_symbol_body_10_1(&mut trial, max_bytes, &mut staged, key)?,
                ))
            } else if class_id == SIMPLE_FILL_SYMBOL_CLASS_ID {
                DisplaySymbolSlot10_1::SimpleFillSymbol(Box::new(
                    read_simple_fill_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == MARKER_LINE_SYMBOL_CLASS_ID {
                DisplaySymbolSlot10_1::MarkerLineSymbol(Box::new(
                    read_marker_line_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID {
                DisplaySymbolSlot10_1::CartographicLineSymbol(Box::new(
                    read_cartographic_line_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == HASH_LINE_SYMBOL_CLASS_ID {
                DisplaySymbolSlot10_1::HashLineSymbol(Box::new(read_hash_line_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth,
                )?))
            } else {
                // 未知符号类：回退到槽位起点，不保留该键。
                *reader = origin;
                return Ok(DisplaySymbolSlot10_1::Unsupported { class_id, key });
            };
            slot
        }
    };
    *reader = trial;
    *table = staged;
    Ok(result)
}

/// 全闭合符号类槽位条目（第二轮起的对象层共享入口）。
///
/// 相比 [`DisplaySymbolSlot10_1`]（第一轮闭合集，供 SimpleRenderer/
/// LegendClass/TextSymbol 等既有宿主保持接口稳定）扩展第二轮闭合类：嵌套
/// 的新类符号（MultiLayer 层槽、点密度标记数组、装饰元素符号槽等）在本
/// 入口下整体解析。未知符号类回退到槽位起点并返回
/// [`SymbolSlotFull10_1::Unsupported`]。既有宿主在整合轮切换到本入口即可
/// 获得第二轮符号的递归解析。
#[derive(Debug, Clone, PartialEq)]
pub enum SymbolSlotFull10_1 {
    /// 16 字节全零类标识：空引用。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference {
        class_id: [u8; 16],
        key: u32,
    },
    /// 新 SimpleMarkerSymbol 对象（第一轮）。
    SimpleMarkerSymbol(Box<SimpleMarkerSymbolPrefix10_1>),
    /// 新 SimpleLineSymbol 对象（第一轮）。
    SimpleLineSymbol(Box<SimpleLineSymbolBody10_1>),
    /// 新 SimpleFillSymbol 对象（第一轮；轮廓槽经第一轮入口解析）。
    SimpleFillSymbol(Box<SimpleFillSymbolBody10_1>),
    /// 新 MarkerLineSymbol 对象（第一轮）。
    MarkerLineSymbol(Box<MarkerLineSymbolBody10_1>),
    /// 新 CartographicLineSymbol 对象（第一轮）。
    CartographicLineSymbol(Box<CartographicLineSymbolBody10_1>),
    /// 新 HashLineSymbol 对象（第一轮）。
    HashLineSymbol(Box<HashLineSymbolBody10_1>),
    /// 新 Template 对象（第二轮）。
    Template(Box<TemplateBody10_1>),
    /// 新 LineDecoration 对象（第二轮）。
    LineDecoration(Box<LineDecorationBody10_1>),
    /// 新 MultiLayerLineSymbol 对象。
    MultiLayerLineSymbol(Box<MultiLayerLineSymbolBody10_1>),
    /// 新 MultiLayerMarkerSymbol 对象。
    MultiLayerMarkerSymbol(Box<MultiLayerMarkerSymbolBody10_1>),
    /// 新 MultiLayerFillSymbol 对象。
    MultiLayerFillSymbol(Box<MultiLayerFillSymbolBody10_1>),
    /// 新 CharacterMarkerSymbol 对象。
    CharacterMarkerSymbol(Box<CharacterMarkerSymbolBody10_1>),
    /// 新 PictureMarkerSymbol 对象。
    PictureMarkerSymbol(Box<PictureMarkerSymbolBody10_1>),
    /// WMSLayer.dll 的 URL 图像标记符号。
    UrlPictureMarkerSymbol(Box<UrlPictureMarkerSymbolBody10_1>),
    /// SymbolMimic 及其表示规则槽。
    SymbolMimic {
        key: u32,
        version: u16,
        leading_value: i32,
        rule: ObjectEntry10_1,
        rule_body: Option<RepresentationRuleBody10_1>,
        trailing_value: i32,
    },
    /// 新 PictureLineSymbol 对象。
    PictureLineSymbol(Box<PictureLineSymbolBody10_1>),
    /// 新 PictureFillSymbol 对象。
    PictureFillSymbol(Box<PictureFillSymbolBody10_1>),
    /// 新 ArrowMarkerSymbol 对象。
    ArrowMarkerSymbol(Box<ArrowMarkerSymbolBody10_1>),
    /// 新 LineFillSymbol 对象。
    LineFillSymbol(Box<LineFillSymbolBody10_1>),
    /// 新 MarkerFillSymbol 对象。
    MarkerFillSymbol(Box<MarkerFillSymbolBody10_1>),
    /// 新 GradientFillSymbol 对象。
    GradientFillSymbol(Box<GradientFillSymbolBody10_1>),
    /// 新 DotDensityFillSymbol 对象。
    DotDensityFillSymbol(Box<DotDensityFillSymbolBody10_1>),
    /// RasterLayer.dll 的颜色、渐变和 RGB 符号。
    SimpleLine3dSymbol(Box<SimpleLine3dSymbolBody10_1>),
    SimpleMarker3dSymbol(Box<SimpleMarker3dSymbolBody10_1>),
    CharacterMarker3dSymbol(Box<CharacterMarker3dSymbolBody10_1>),
    Marker3dSymbol(Box<Marker3dSymbolBody10_1>),
    TextureLineSymbol(Box<TextureLineSymbolBody10_1>),
    TextureFillSymbol(Box<TextureFillSymbolBody10_1>),
    ColorSymbol(Box<ColorSymbolBody10_1>),
    ColorRampSymbol(Box<ColorRampSymbolBody10_1>),
    RasterRgbSymbol(Box<ColorSymbolBody10_1>),
    /// 统计图符号及其完整嵌套对象。
    ChartSymbol(Box<ChartSymbolBody10_1>),
    /// 时态标记的字节文本和无键内联 TextSymbol。
    CoTextMarkerSymbol {
        key: u32,
        text: Option<Vec<u8>>,
        body: Box<TextSymbolBody10_1>,
    },
    /// 新 TextSymbol 对象（A 轮接线补齐：LELP ⑯ 槽分派已含 TextSymbol，
    /// 本入口与该清单对齐；证据 docs/arcmap-10.1-dep-tail.md 第五节——
    /// ㉖ 槽出现 TextSymbol 新对象时不再按未知类停止回退）。TextSymbol 体
    /// 本身不带键，`key` 为槽位对象头键（嵌套停止归约用）。
    TextSymbol {
        body: Box<TextSymbolBody10_1>,
        key: u32,
    },
    /// 新对象但类标识不在闭合集合：游标已回退到该槽位起点、登记表未保留
    /// 该键（读取器内部完成回退，调用者据此停止）。
    Unsupported {
        class_id: [u8; 16],
        key: u32,
    },
}

/// 归约全闭合符号类槽位的停止（语义同 [`slot_stop_10_1`]，覆盖第二轮闭合
/// 类）：`Unsupported` → 本体槽位停止；嵌套体含 `stop` → 嵌套未完整停止；
/// 其余无停止。`kind` 为调用者槽位的类别。
pub fn slot_full_stop_10_1(
    slot: &SymbolSlotFull10_1,
    kind: DisplaySlotKind10_1,
) -> Option<SymbolStop10_1> {
    match slot {
        SymbolSlotFull10_1::Unsupported { class_id, key } => Some(SymbolStop10_1::Slot {
            kind,
            class_id: *class_id,
            key: *key,
        }),
        SymbolSlotFull10_1::SimpleMarkerSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_MARKER_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::SimpleLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::SimpleFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::MarkerLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: MARKER_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::CartographicLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::HashLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: HASH_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::Template(_) => None,
        SymbolSlotFull10_1::LineDecoration(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: LINE_DECORATION_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::MultiLayerLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: MULTI_LAYER_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::MultiLayerMarkerSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: MULTI_LAYER_MARKER_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::MultiLayerFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: MULTI_LAYER_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::CharacterMarkerSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: CHARACTER_MARKER_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::PictureMarkerSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: PICTURE_MARKER_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::UrlPictureMarkerSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: URL_PICTURE_MARKER_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::PictureLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: PICTURE_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::PictureFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: PICTURE_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::ArrowMarkerSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: ARROW_MARKER_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::LineFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: LINE_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::MarkerFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: MARKER_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::GradientFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: GRADIENT_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::DotDensityFillSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: DOT_DENSITY_FILL_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::TextureLineSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: TEXTURE_LINE_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::SimpleLine3dSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: SIMPLE_LINE_3D_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::ColorSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: COLOR_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::ColorRampSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: COLOR_RAMP_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::RasterRgbSymbol(body) => {
            body.stop.map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: RASTER_RGB_SYMBOL_CLASS_ID,
                key: body.key,
            })
        }
        SymbolSlotFull10_1::ChartSymbol(_)
        | SymbolSlotFull10_1::SymbolMimic { .. }
        | SymbolSlotFull10_1::TextureFillSymbol(_)
        | SymbolSlotFull10_1::SimpleMarker3dSymbol(_)
        | SymbolSlotFull10_1::CharacterMarker3dSymbol(_)
        | SymbolSlotFull10_1::Marker3dSymbol(_) => None,
        SymbolSlotFull10_1::CoTextMarkerSymbol { body, key, .. } => {
            body.stop
                .as_ref()
                .map(|_| SymbolStop10_1::NestedIncomplete {
                    class_id: CO_TEXT_MARKER_SYMBOL_CLASS_ID,
                    key: *key,
                })
        }
        SymbolSlotFull10_1::TextSymbol { body, key } => {
            body.stop.clone().map(|_| SymbolStop10_1::NestedIncomplete {
                class_id: TEXT_SYMBOL_CLASS_ID,
                key: *key,
            })
        }
        SymbolSlotFull10_1::Null | SymbolSlotFull10_1::BackReference { .. } => None,
    }
}

/// 从当前位置读取一个符号类槽位对象条目并按类标识分派到全部闭合类
/// （第一轮六类 + SimpleMarkerSymbol + 第二轮十四类）。
///
/// 调用约定与事务性同 [`read_display_symbol_slot_10_1`]：空标记与回引原样
/// 返回；新对象类未知时回退到槽位起点并返回
/// [`SymbolSlotFull10_1::Unsupported`]；`depth` 为剩余允许嵌套层数（0 时报
/// `ErrorKind::InvalidInput`，防栈溢出的读取器自身限额，非原生限制）。
/// 全部过程在 trial 游标与 trial 登记表上进行，任何失败不推进调用者游标、
/// 不修改登记表。
///
/// 第一轮闭合体（SimpleFillSymbol/MarkerLine/CartographicLine/HashLine）的
/// 内部嵌套槽仍经第一轮入口 [`read_display_symbol_slot_10_1`] 解析（其闭
/// 合集以第一轮为界）；第二轮闭合体的嵌套槽经本入口解析。
pub fn read_symbol_slot_full_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<SymbolSlotFull10_1> {
    read_symbol_slot(reader, max_bytes, table, depth, false)
}

/// Variant 对象头只有 CLSID，内部对象槽继续使用原引用表。
pub(crate) fn read_unkeyed_symbol_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<SymbolSlotFull10_1> {
    read_symbol_slot(reader, max_bytes, table, MAX_SYMBOL_NESTING_DEPTH, true)
}

fn read_symbol_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    unkeyed: bool,
) -> io::Result<SymbolSlotFull10_1> {
    let origin = reader.clone();
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let entry = if unkeyed {
        let class_id = trial.read_bytes(16)?.try_into().unwrap();
        if class_id == [0; 16] {
            ObjectEntry10_1::Null
        } else {
            // 体读取器用键作为诊断元数据。此处不登记占位值。
            ObjectEntry10_1::NewObject { class_id, key: 0 }
        }
    } else {
        read_object_entry_10_1(&mut trial, &mut staged)?
    };
    let result = match entry {
        ObjectEntry10_1::Null => SymbolSlotFull10_1::Null,
        ObjectEntry10_1::BackReference { class_id, key } => {
            SymbolSlotFull10_1::BackReference { class_id, key }
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            if depth == 0 {
                return Err(io::Error::new(
                    ErrorKind::InvalidInput,
                    format!(
                        "符号槽位 offset 0x{:x}: 嵌套深度超过读取器限额 \
                         {MAX_SYMBOL_NESTING_DEPTH}（防栈溢出，非原生限制）",
                        origin.position()
                    ),
                ));
            }
            let slot = if class_id == SIMPLE_MARKER_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::SimpleMarkerSymbol(Box::new(
                    read_simple_marker_symbol_body_10_1(&mut trial, max_bytes, &mut staged, key)?,
                ))
            } else if class_id == SIMPLE_LINE_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::SimpleLineSymbol(Box::new(read_simple_line_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                )?))
            } else if class_id == SIMPLE_FILL_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::SimpleFillSymbol(Box::new(read_simple_fill_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth,
                )?))
            } else if class_id == MARKER_LINE_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::MarkerLineSymbol(Box::new(read_marker_line_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth,
                )?))
            } else if class_id == CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::CartographicLineSymbol(Box::new(
                    read_cartographic_line_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == HASH_LINE_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::HashLineSymbol(Box::new(read_hash_line_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth,
                )?))
            } else if class_id == TEMPLATE_CLASS_ID {
                SymbolSlotFull10_1::Template(Box::new(read_template_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                )?))
            } else if class_id == LINE_DECORATION_CLASS_ID {
                SymbolSlotFull10_1::LineDecoration(Box::new(read_line_decoration_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth - 1,
                )?))
            } else if class_id == MULTI_LAYER_LINE_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::MultiLayerLineSymbol(Box::new(
                    read_multi_layer_line_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == MULTI_LAYER_MARKER_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::MultiLayerMarkerSymbol(Box::new(
                    read_multi_layer_marker_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == MULTI_LAYER_FILL_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::MultiLayerFillSymbol(Box::new(
                    read_multi_layer_fill_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == CHARACTER_MARKER_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::CharacterMarkerSymbol(Box::new(
                    read_character_marker_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                    )?,
                ))
            } else if class_id == PICTURE_MARKER_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::PictureMarkerSymbol(Box::new(
                    read_picture_marker_symbol_body_10_1(&mut trial, max_bytes, &mut staged, key)?,
                ))
            } else if class_id == URL_PICTURE_MARKER_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::UrlPictureMarkerSymbol(Box::new(
                    read_url_picture_marker_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth - 1,
                    )?,
                ))
            } else if class_id == PICTURE_LINE_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::PictureLineSymbol(Box::new(
                    read_picture_line_symbol_body_with_depth(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth - 1,
                    )?,
                ))
            } else if class_id == PICTURE_FILL_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::PictureFillSymbol(Box::new(read_picture_fill_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth - 1,
                )?))
            } else if class_id == ARROW_MARKER_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::ArrowMarkerSymbol(Box::new(read_arrow_marker_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                )?))
            } else if class_id == LINE_FILL_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::LineFillSymbol(Box::new(read_line_fill_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth,
                )?))
            } else if class_id == MARKER_FILL_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::MarkerFillSymbol(Box::new(read_marker_fill_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth,
                )?))
            } else if class_id == GRADIENT_FILL_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::GradientFillSymbol(Box::new(
                    read_gradient_fill_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == DOT_DENSITY_FILL_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::DotDensityFillSymbol(Box::new(
                    read_dot_density_fill_symbol_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged,
                        key,
                        depth,
                    )?,
                ))
            } else if class_id == TEXTURE_FILL_SYMBOL_CLASS_ID {
                let Some(body) = texture::read_texture_fill_body(
                    &mut trial,
                    &mut staged,
                    max_bytes,
                    key,
                    depth - 1,
                )?
                else {
                    return Ok(SymbolSlotFull10_1::Unsupported { class_id, key });
                };
                SymbolSlotFull10_1::TextureFillSymbol(Box::new(body))
            } else if class_id == TEXTURE_LINE_SYMBOL_CLASS_ID {
                let version = read_signed_symbol_version(
                    &mut trial,
                    2,
                    "TextureLineSymbol",
                    origin.position(),
                )?;
                let first_double = trial.read_f64_le()?;
                let fill = match read_header_10_1(&mut trial.clone())? {
                    ObjectHeader::Null => {
                        read_object_entry_10_1(&mut trial, &mut staged)?;
                        SymbolSlotFull10_1::Null
                    }
                    ObjectHeader::Object { class_id, key } => {
                        let class_id = staged.registered_class(key).unwrap_or(class_id);
                        if class_id == TEXTURE_FILL_SYMBOL_CLASS_ID && staged.contains(key) {
                            read_object_entry_10_1(&mut trial, &mut staged)?;
                            SymbolSlotFull10_1::BackReference { class_id, key }
                        } else if class_id == TEXTURE_FILL_SYMBOL_CLASS_ID {
                            read_symbol_slot_full_10_1(
                                &mut trial,
                                max_bytes,
                                &mut staged,
                                depth - 1,
                            )?
                        } else {
                            SymbolSlotFull10_1::Unsupported { class_id, key }
                        }
                    }
                };
                let stop = slot_full_stop_10_1(&fill, DisplaySlotKind10_1::FillSymbol);
                let trailing_byte = (stop.is_none() && version as i16 > 1)
                    .then(|| trial.read_bytes(1).map(|bytes| bytes[0]))
                    .transpose()?;
                SymbolSlotFull10_1::TextureLineSymbol(Box::new(TextureLineSymbolBody10_1 {
                    key,
                    version,
                    first_double,
                    fill,
                    trailing_byte,
                    stop,
                }))
            } else if class_id == MARKER_3D_SYMBOL_CLASS_ID {
                let Some(body) =
                    marker_3d::read_marker_3d_symbol(&mut trial, &mut staged, max_bytes, key)?
                else {
                    return Ok(SymbolSlotFull10_1::Unsupported { class_id, key });
                };
                SymbolSlotFull10_1::Marker3dSymbol(Box::new(body))
            } else if class_id == CHARACTER_MARKER_3D_SYMBOL_CLASS_ID {
                let Some(body) = marker_3d::read_character_marker_3d_symbol(
                    &mut trial,
                    &mut staged,
                    max_bytes,
                    key,
                    depth - 1,
                )?
                else {
                    return Ok(SymbolSlotFull10_1::Unsupported { class_id, key });
                };
                SymbolSlotFull10_1::CharacterMarker3dSymbol(Box::new(body))
            } else if class_id == SIMPLE_MARKER_3D_SYMBOL_CLASS_ID {
                let Some(body) = marker_3d::read_simple_marker_3d_symbol(
                    &mut trial,
                    &mut staged,
                    max_bytes,
                    key,
                )?
                else {
                    return Ok(SymbolSlotFull10_1::Unsupported { class_id, key });
                };
                SymbolSlotFull10_1::SimpleMarker3dSymbol(Box::new(body))
            } else if class_id == SIMPLE_LINE_3D_SYMBOL_CLASS_ID {
                let version = read_signed_symbol_version(
                    &mut trial,
                    1,
                    "SimpleLine3DSymbol",
                    origin.position(),
                )?;
                let color = read_color_slot_10_1(&mut trial, max_bytes, &mut staged)?;
                let stop = color_slot_stop(&color);
                let fields = if stop.is_none() {
                    Some(SimpleLine3dSymbolFields10_1 {
                        first_double: trial.read_f64_le()?,
                        first_integer: read_i32_le(&mut trial)?,
                        second_double: trial.read_f64_le()?,
                        second_integer: read_i32_le(&mut trial)?,
                        third_integer: read_i32_le(&mut trial)?,
                    })
                } else {
                    None
                };
                SymbolSlotFull10_1::SimpleLine3dSymbol(Box::new(SimpleLine3dSymbolBody10_1 {
                    key,
                    version,
                    color,
                    fields,
                    stop,
                }))
            } else if class_id == COLOR_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::ColorSymbol(Box::new(read_color_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                )?))
            } else if class_id == SYMBOL_MIMIC_CLASS_ID {
                let version =
                    read_signed_symbol_version(&mut trial, 1, "SymbolMimic", origin.position())?;
                let leading_value = read_i32_le(&mut trial)?;
                let rule = read_object_entry_10_1(&mut trial, &mut staged)?;
                let rule_body = match rule {
                    ObjectEntry10_1::Null
                    | ObjectEntry10_1::BackReference {
                        class_id: REPRESENTATION_RULE_CLASS_ID,
                        ..
                    } => None,
                    ObjectEntry10_1::NewObject {
                        class_id: REPRESENTATION_RULE_CLASS_ID,
                        ..
                    } if depth > 1 => {
                        let Some(body) = read_representation_rule_body_10_1(
                            &mut trial,
                            max_bytes,
                            &mut staged,
                            depth - 1,
                        )?
                        else {
                            return Ok(SymbolSlotFull10_1::Unsupported { class_id, key });
                        };
                        Some(body)
                    }
                    _ => return Ok(SymbolSlotFull10_1::Unsupported { class_id, key }),
                };
                SymbolSlotFull10_1::SymbolMimic {
                    key,
                    version,
                    leading_value,
                    rule,
                    rule_body,
                    trailing_value: read_i32_le(&mut trial)?,
                }
            } else if class_id == COLOR_RAMP_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::ColorRampSymbol(Box::new(read_color_ramp_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                    depth - 1,
                )?))
            } else if class_id == RASTER_RGB_SYMBOL_CLASS_ID {
                SymbolSlotFull10_1::RasterRgbSymbol(Box::new(read_color_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    key,
                )?))
            } else if matches!(
                class_id,
                BAR_CHART_SYMBOL_CLASS_ID
                    | PIE_CHART_SYMBOL_CLASS_ID
                    | STACKED_CHART_SYMBOL_CLASS_ID
            ) {
                match read_chart_symbol_body_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged,
                    depth - 1,
                    class_id,
                    key,
                ) {
                    Ok(body) => SymbolSlotFull10_1::ChartSymbol(Box::new(body)),
                    Err(error) if error.kind() == ErrorKind::Unsupported => {
                        return Ok(SymbolSlotFull10_1::Unsupported { class_id, key });
                    }
                    Err(error) => return Err(error),
                }
            } else if class_id == CO_TEXT_MARKER_SYMBOL_CLASS_ID {
                let version = trial.read_f64_le()?;
                if version != 9.0 {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        format!("CoTextMarkerSymbol 版本 {version} 不等于 9.0"),
                    ));
                }
                let text = read_atl_bstr_10_1(&mut trial, max_bytes)?;
                let body = read_text_symbol_body_10_1(&mut trial, max_bytes, &mut staged)?;
                SymbolSlotFull10_1::CoTextMarkerSymbol {
                    key,
                    text,
                    body: Box::new(body),
                }
            } else if class_id == TEXT_SYMBOL_CLASS_ID {
                // A 轮接线补齐：TextSymbol 体闭合（element_body 模块，LELP ⑯
                // 槽分派同款），本入口不再按未知类停止回退。键随槽位携带
                // （TextSymbol 体自身无键字段）。
                let body = read_text_symbol_body_10_1(&mut trial, max_bytes, &mut staged)?;
                SymbolSlotFull10_1::TextSymbol {
                    body: Box::new(body),
                    key,
                }
            } else {
                // 未知符号类：回退到槽位起点，不保留该键。
                *reader = origin;
                return Ok(SymbolSlotFull10_1::Unsupported { class_id, key });
            };
            slot
        }
    };
    *reader = trial;
    *table = staged;
    Ok(result)
}

/// 读取一个符号槽并按调用者槽位的类别归约停止原因（`Unsupported` → 本类
/// 槽位停止；嵌套体停止 → 嵌套未完整）。供 MultiLayer 层数组、LineFill/
/// MarkerFill 的多符号槽等循环使用，经全闭合类入口
/// [`read_symbol_slot_full_10_1`] 分派。
pub(super) fn read_symbol_slot_with_kind_10_1(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    staged: &mut RefTable10_1,
    depth: usize,
    kind: DisplaySlotKind10_1,
) -> io::Result<(SymbolSlotFull10_1, Option<SymbolStop10_1>)> {
    let slot = read_symbol_slot_full_10_1(trial, max_bytes, staged, depth)?;
    let stop = slot_full_stop_10_1(&slot, kind);
    Ok((slot, stop))
}
