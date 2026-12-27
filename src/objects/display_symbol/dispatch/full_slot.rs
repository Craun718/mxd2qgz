use super::*;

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
