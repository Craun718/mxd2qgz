//! 多层、字体标记与图片符号的投影：从
//! [`super::style_projection::project_symbol`] 分出，只处理
//! MultiLayer{Marker,Line,Fill}Symbol、CharacterMarkerSymbol 与
//! Picture{Marker,Line,Fill}Symbol 六类。
//!
//! - 多层符号不引入独立模型变体：成员层经 `project_symbol` 递归投影后
//!   展平，保持源顺序；嵌套多层展开为多层，未支持成员保留
//!   `SymbolLayer::Unsupported`（不跳过）。
//! - CharacterMarkerSymbol 按原生 getter 对位取 CharacterIndex、Angle、
//!   Size、XOffset、YOffset 与字体，映射为 `SymbolLayer::FontMarker`；
//!   XScale/YScale 不投影。
//! - PictureMarkerSymbol 的内嵌字节块（版本 9 类型 2/3 与历史路径的
//!   blob / StdPicture 槽）按魔数识别为 PNG/JPEG/BMP 后映射为
//!   `SymbolLayer::Picture`；EMF/WMF、未识别字节与路径引用保留
//!   `Unsupported` 并诊断（不输出路径原文，不复制外部文件）。
//! - PictureLine/PictureFillSymbol 保留 `Unsupported` 并给出
//!   `picture-symbol-unconverted` 说明。
//!
//! 投影结果只在读取器契约内成立；未在 ArcMap 10.1 或 QGIS 中人工验证。

use super::style_projection::{font_from_std, project_color, project_symbol};
use crate::model::{
    FontMarker, LabelFont, PictureFormat, PictureImage, PictureSymbol, Symbol, SymbolLayer,
};
use crate::objects::display_color::ColorSlot10_1;
use crate::objects::display_symbol::{
    CHARACTER_MARKER_SYMBOL_CLASS_ID, CharacterMarkerSymbolBody10_1, PICTURE_LINE_SYMBOL_CLASS_ID,
    PICTURE_MARKER_SYMBOL_CLASS_ID, PictureImage10_1, PictureImagePayload10_1,
    PictureMarkerSymbolBody10_1, StdFontSlot10_1, StdPictureSlot10_1, SymbolSlotFull10_1,
    SymbolStop10_1,
};
use crate::objects::picture_fill_symbol::PICTURE_FILL_SYMBOL_CLASS_ID;

/// 多层、字体标记与图片符号的投影入口：`slot` 必须是
/// MultiLayer*/CharacterMarker/Picture* 六类之一。
pub(super) fn project_compound_symbol(
    slot: &SymbolSlotFull10_1,
    notes: &mut Vec<String>,
) -> Option<Symbol> {
    match slot {
        SymbolSlotFull10_1::MultiLayerMarkerSymbol(body) => Some(Symbol {
            layers: project_multi_layer_symbol(
                "MultiLayerMarkerSymbol",
                body.layer_count,
                &body.layers,
                body.stop.as_ref(),
                notes,
            ),
        }),
        SymbolSlotFull10_1::MultiLayerLineSymbol(body) => Some(Symbol {
            layers: project_multi_layer_symbol(
                "MultiLayerLineSymbol",
                body.layer_count,
                &body.layers,
                body.stop.as_ref(),
                notes,
            ),
        }),
        SymbolSlotFull10_1::MultiLayerFillSymbol(body) => Some(Symbol {
            layers: project_multi_layer_symbol(
                "MultiLayerFillSymbol",
                body.layer_count,
                &body.layers,
                body.stop.as_ref(),
                notes,
            ),
        }),
        SymbolSlotFull10_1::CharacterMarkerSymbol(body) => Some(Symbol {
            layers: vec![project_character_marker(body, notes)],
        }),
        SymbolSlotFull10_1::PictureMarkerSymbol(body) => Some(Symbol {
            layers: vec![project_picture_marker(body, notes)],
        }),
        SymbolSlotFull10_1::PictureLineSymbol(body) => {
            notes.push(format!(
                "picture-symbol-unconverted: PictureLineSymbol 未转换为 QGIS 符号层\
                 （版本 {}，内嵌 PictureFillSymbol {}）；图片线/面符号的图像写出\
                 未取证，该层在 QGIS 中缺失",
                body.version,
                match &body.picture_fill_symbol {
                    Some(slot) => picture_fill_slot_state(slot),
                    None => "槽未达（体已停止）",
                }
            ));
            Some(Symbol {
                layers: vec![SymbolLayer::Unsupported {
                    class_id: PICTURE_LINE_SYMBOL_CLASS_ID,
                }],
            })
        }
        SymbolSlotFull10_1::PictureFillSymbol(body) => {
            notes.push(format!(
                "picture-symbol-unconverted: PictureFillSymbol 未转换为 QGIS 符号层\
                 （版本 {}，图像类型 {}，{}）；图片面符号的图像写出未取证，\
                 该层在 QGIS 中缺失",
                body.version,
                body.image_type,
                match &body.legacy_bitmap {
                    Some(bytes) => format!("旧式位图块 {} 字节", bytes.len()),
                    None => "无旧式位图块".to_string(),
                }
            ));
            Some(Symbol {
                layers: vec![SymbolLayer::Unsupported {
                    class_id: PICTURE_FILL_SYMBOL_CLASS_ID,
                }],
            })
        }
        // 调用方 `project_symbol` 已按变体分派，其余变体不会到达这里。
        _ => None,
    }
}

/// PictureLine 内嵌的 PictureFill 槽状态（不含图像数据）。
pub(super) fn picture_fill_slot_state(
    slot: &crate::objects::picture_fill_symbol::PictureFillSymbolSlot10_1,
) -> &'static str {
    use crate::objects::picture_fill_symbol::PictureFillSymbolSlot10_1 as S;
    match slot {
        S::Null => "空标记",
        S::BackReference { .. } => "回引",
        S::PictureFill(_) => "已解析",
    }
}

/// MultiLayer*Symbol 的成员层按源顺序投影并展平。
///
/// 成员槽经 [`project_symbol`] 递归投影：嵌套多层展开为多层，未支持的成员
/// 保留为 `SymbolLayer::Unsupported`（不跳过，层序可见）；空槽不产生层并
/// 记录说明。体在某个成员处停止时其后成员未解析，记录声明层数与已解析
/// 层数的差别。
pub(super) fn project_multi_layer_symbol(
    what: &str,
    declared_count: u32,
    slots: &[SymbolSlotFull10_1],
    stop: Option<&SymbolStop10_1>,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let mut layers = Vec::with_capacity(slots.len());
    for (index, slot) in slots.iter().enumerate() {
        match project_symbol(slot, notes) {
            Some(symbol) => layers.extend(symbol.layers),
            None if matches!(slot, SymbolSlotFull10_1::Null) => {
                notes.push(format!("{what} 第 {} 层为空槽，未产生符号层", index + 1));
            }
            None => {}
        }
    }
    if let Some(reason) = stop {
        notes.push(format!(
            "{what} 声明 {declared_count} 层，体在第 {} 层处停止（{reason:?}），\
             其后成员层未解析",
            slots.len() + 1
        ));
    } else if declared_count != slots.len() as u32 {
        notes.push(format!(
            "{what} 声明 {declared_count} 层但已解析 {} 层",
            slots.len()
        ));
    }
    layers
}

/// CharacterMarkerSymbol 体到字体标记层；体不完整或关键字段不可用时保留
/// `Unsupported`。
///
/// 字段对位（DisplayCore.dll 10.1.0.3035，见
/// `docs/arcmap-10.1-display-symbols-round2.md`「字符标记的几何属性与字体
/// 大小」）：`int32_c0` 为 CharacterIndex（getter `0x6eb9a710`）；六个 double
/// 依次为 Angle、Size、XOffset、YOffset、XScale、YScale（getter `0x6eb5d310`、
/// `0x6ebc4ae0`、`0x6ebbe200`、`0x6eb79960`、`0x6eb9a980`、`0x6eb4c020`）。
/// XScale/YScale 不投影。字体优先取版本 >3 的重写槽（Save 恒写该槽），其次
/// 版本 <3 的字体对象，都没有时由版本 ≥3 的字体描述符重建。
pub(super) fn project_character_marker(
    body: &CharacterMarkerSymbolBody10_1,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let unsupported = || SymbolLayer::Unsupported {
        class_id: CHARACTER_MARKER_SYMBOL_CLASS_ID,
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "CharacterMarkerSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let Some(color) = body
        .color
        .as_ref()
        .and_then(|slot| project_color(slot, notes))
    else {
        notes.push("CharacterMarkerSymbol 颜色不可用，未投影".to_string());
        return unsupported();
    };
    let Ok(character_index) = u32::try_from(body.int32_c0) else {
        notes.push(format!(
            "CharacterMarkerSymbol 的 CharacterIndex {} 为负值，未投影",
            body.int32_c0
        ));
        return unsupported();
    };
    let Some(font) = project_character_marker_font(body, notes) else {
        notes.push("CharacterMarkerSymbol 字体不可用，未投影".to_string());
        return unsupported();
    };
    // QGIS 4.4 的 FontMarker 省略 `font` 时默认族是 Dingbats（符号字体），
    // 会把普通字符渲染成无关符号；字体名不可解码时不写该层。
    if font.name.as_deref().is_none_or(str::is_empty) {
        notes.push(
            "CharacterMarkerSymbol 字体名不可解码或为空，QGIS 无可靠的默认字体族，\
             未投影为字体标记层"
                .to_string(),
        );
        return unsupported();
    }
    let size_pt = body.double_ac;
    if (font.size_pt - size_pt).abs() > 0.01 {
        notes.push(format!(
            "CharacterMarkerSymbol 字体字号 {} 磅与符号 Size {} 磅不一致，\
             写出采用符号 Size",
            font.size_pt, size_pt
        ));
    }
    SymbolLayer::FontMarker(FontMarker {
        color,
        font,
        character_index,
        size_pt,
        angle: body.double_b4,
        x_offset: body.double_a4,
        y_offset: body.double_9c,
    })
}

/// 字体标记的字体来源：StdFont 槽（v>3 重写槽优先于 v<3 槽）或版本 ≥3 的
/// 字体描述符；两者都没有时返回 `None`。
pub(super) fn project_character_marker_font(
    body: &CharacterMarkerSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Option<LabelFont> {
    match body.font_slot_v5.as_ref().or(body.font_slot_v3.as_ref()) {
        Some(StdFontSlot10_1::StdFont(font)) => return Some(font_from_std(font)),
        Some(StdFontSlot10_1::BackReference { key, .. }) => {
            notes.push(format!(
                "CharacterMarkerSymbol 字体槽为回引（键 {key}），改由字体描述符重建"
            ));
        }
        Some(StdFontSlot10_1::Null) | None => {}
    }
    let (Some(name), Some(ints), Some(shorts), Some(size_cy)) = (
        body.font_name.as_deref(),
        body.font_ints_a,
        body.font_shorts,
        body.font_size_cy(),
    ) else {
        return None;
    };
    let bold = ints[0] != 0;
    let weight = u32::try_from(shorts[0]).unwrap_or_else(|_| {
        notes.push(format!(
            "CharacterMarkerSymbol 字体字重 {} 为负值，按 0 处理",
            shorts[0]
        ));
        0
    });
    if bold && weight < 700 {
        notes.push(format!(
            "CharacterMarkerSymbol 字体 Bold 标志为真但字重 {weight} < 700，\
             字重按流内值保留"
        ));
    }
    let charset = u8::try_from(shorts[1]).unwrap_or_else(|_| {
        notes.push(format!(
            "CharacterMarkerSymbol 字体字符集 {} 不在 0–255 内，按 0 处理",
            shorts[1]
        ));
        0
    });
    Some(LabelFont {
        name: (!name.is_empty()).then(|| name.to_owned()),
        charset,
        weight,
        // CY 为点数 × 10000。
        size_pt: size_cy as f64 / 10_000.0,
        // 描述符四个 int32 依次为 Bold、Italic、Underline、Strikethrough
        // （ocidl.idl 的 IFont 方法序）；Bold 不入样式位，由字重表达。
        style_bits: ((ints[1] != 0) as u8)
            | (((ints[2] != 0) as u8) << 1)
            | (((ints[3] != 0) as u8) << 2),
    })
}

/// PictureMarkerSymbol 体到图片标记层；体不完整、只有路径引用或图像不是
/// 可落盘的位图字节时保留 `Unsupported` 并说明来源形态（不含路径原文）。
///
/// 几何属性对位见 `docs/arcmap-10.1-display-symbols-round2.md`「图片标记的
/// 颜色与几何属性」：六个 double 依次为 Angle、Size、XOffset、YOffset、
/// XScale、YScale。三个颜色槽、XScale/YScale、前景背景交换与透明度/亮度/
/// 对比度没有映射，存在时给出 `picture-symbol-effect-unconverted`。
pub(super) fn project_picture_marker(
    body: &PictureMarkerSymbolBody10_1,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let unsupported = || SymbolLayer::Unsupported {
        class_id: PICTURE_MARKER_SYMBOL_CLASS_ID,
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "picture-symbol-unconverted: PictureMarkerSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let Some(bytes) = picture_marker_bytes(body) else {
        if picture_marker_has_path(body) {
            notes.push(
                "picture-symbol-path-unconverted: PictureMarkerSymbol 只引用外部图像路径；\
                 路径语义未取证，未复制外部文件，该层在 QGIS 中缺失"
                    .to_string(),
            );
        } else {
            notes.push(picture_marker_note(body));
        }
        return unsupported();
    };
    let Some(format) = sniff_picture_format(bytes) else {
        notes.push(format!(
            "picture-symbol-format-unsupported: PictureMarkerSymbol 内嵌图像 {} 字节，\
             魔数识别为 {}，QGIS RasterMarker 不能按该格式写出，该层在 QGIS 中缺失",
            bytes.len(),
            sniff_image_format(bytes)
        ));
        return unsupported();
    };
    // 历史路径 v8 可能同时带路径串与内嵌块：内嵌块自包含，优先写出；路径
    // 与内嵌块的关系未取证，只说明忽略。
    if picture_marker_has_path(body) {
        notes.push(
            "picture-symbol-path-ignored: PictureMarkerSymbol 同时含路径引用与内嵌图像，\
             已采用内嵌图像，未复制路径所指的外部文件"
                .to_string(),
        );
    }
    let Some(doubles) = body.doubles else {
        notes.push(
            "picture-symbol-unconverted: PictureMarkerSymbol 的几何属性未读到，未投影".to_string(),
        );
        return unsupported();
    };
    let effects = picture_marker_effects(body, &doubles);
    if !effects.is_empty() {
        notes.push(format!(
            "picture-symbol-effect-unconverted: PictureMarkerSymbol 的{}未映射，\
             QGIS RasterMarker 按原图像与原始尺寸绘制",
            effects.join("、")
        ));
    }
    SymbolLayer::Picture(PictureSymbol {
        image: PictureImage::Bytes {
            format,
            data: bytes.to_vec(),
        },
        size: doubles[1],
        angle: doubles[0],
        x_offset: doubles[2],
        y_offset: doubles[3],
    })
}

/// PictureMarkerSymbol 的内嵌图像字节。v9 只有一个载荷；历史路径依次取
/// v8 内嵌块、第二个与第一个 StdPicture 槽。
fn picture_marker_bytes(body: &PictureMarkerSymbolBody10_1) -> Option<&[u8]> {
    match &body.image {
        PictureImage10_1::V9 { payload, .. } => match payload.as_ref()? {
            PictureImagePayload10_1::Blob { data, .. } => data.as_deref(),
            PictureImagePayload10_1::Picture(StdPictureSlot10_1::StdPicture(picture)) => {
                (!picture.image_data.is_empty()).then_some(&picture.image_data[..])
            }
            PictureImagePayload10_1::Path { .. } | PictureImagePayload10_1::Picture(_) => None,
        },
        PictureImage10_1::Legacy(legacy) => legacy
            .blob_data
            .as_deref()
            .or_else(|| std_picture_bytes(legacy.picture_b.as_ref()))
            .or_else(|| std_picture_bytes(legacy.picture_a.as_ref())),
    }
}

/// StdPicture 槽的图像字节；空槽、回引与无数据体均为 `None`。
fn std_picture_bytes(slot: Option<&StdPictureSlot10_1>) -> Option<&[u8]> {
    match slot? {
        StdPictureSlot10_1::StdPicture(body) if !body.image_data.is_empty() => {
            Some(&body.image_data[..])
        }
        _ => None,
    }
}

/// 图像来源是否为路径引用（v9 类型 1 或历史路径的非空串）。
fn picture_marker_has_path(body: &PictureMarkerSymbolBody10_1) -> bool {
    match &body.image {
        PictureImage10_1::V9 { payload, .. } => {
            matches!(payload, Some(PictureImagePayload10_1::Path { .. }))
        }
        PictureImage10_1::Legacy(legacy) => legacy.path.as_deref().is_some_and(|p| !p.is_empty()),
    }
}

/// 未映射的图像效果与几何属性名称；全部为默认值时为空。
fn picture_marker_effects(
    body: &PictureMarkerSymbolBody10_1,
    doubles: &[f64; 6],
) -> Vec<&'static str> {
    let mut effects = Vec::new();
    let colors = body
        .colors
        .iter()
        .filter(|slot| matches!(slot, Some(ColorSlot10_1::Color { .. })))
        .count();
    if colors > 0 {
        effects.push("颜色槽");
    }
    if (doubles[4] - 1.0).abs() > 1e-9 || (doubles[5] - 1.0).abs() > 1e-9 {
        effects.push("XScale/YScale");
    }
    if body.byte_48.is_some_and(|value| value != 0) {
        effects.push("前景背景交换");
    }
    if body
        .shorts
        .is_some_and(|values| values.iter().any(|&value| value != 0))
    {
        effects.push("透明度/亮度/对比度");
    }
    effects
}

/// 没有（可识别）图像字节时的未转换说明：只描述来源形态与魔数识别结果。
fn picture_marker_note(body: &PictureMarkerSymbolBody10_1) -> String {
    let image = match &body.image {
        PictureImage10_1::V9 {
            image_type,
            payload,
            ..
        } => match payload {
            Some(PictureImagePayload10_1::Blob { size, data: None }) => {
                format!("图像类型 {image_type}（内嵌块声明 {size} 字节，无数据）")
            }
            Some(PictureImagePayload10_1::Blob {
                data: Some(bytes), ..
            }) => format!(
                "图像类型 {image_type}（内嵌块 {} 字节为空数据）",
                bytes.len()
            ),
            Some(PictureImagePayload10_1::Picture(slot)) => format!(
                "图像类型 {image_type}（IPicture 槽：{}）",
                describe_std_picture(slot)
            ),
            Some(PictureImagePayload10_1::Path { .. }) | None => {
                format!("图像类型 {image_type}（载荷在槽位处停止）")
            }
        },
        PictureImage10_1::Legacy(legacy) => format!(
            "版本 {} 历史路径：IPicture 槽 A {}、槽 B {}{}",
            body.version,
            legacy
                .picture_a
                .as_ref()
                .map_or("未达", describe_std_picture),
            legacy
                .picture_b
                .as_ref()
                .map_or("未达", describe_std_picture),
            match (&legacy.blob_size, &legacy.blob_data) {
                (Some(size), None) => format!("；内嵌块声明 {size} 字节，无数据"),
                (Some(_), Some(_)) => "；内嵌块为空数据".to_string(),
                (None, _) => String::new(),
            }
        ),
    };
    format!(
        "picture-symbol-unconverted: PictureMarkerSymbol 没有可写出的内嵌图像（{image}），\
         该层在 QGIS 中缺失"
    )
}

/// 内嵌字节按魔数识别为可落盘的位图；EMF/WMF 与未识别字节返回 `None`。
/// 这是对原始字节的保守嗅探，不代表 ArcMap 10.1 的图像编码已被取证。
pub(super) fn sniff_picture_format(bytes: &[u8]) -> Option<PictureFormat> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        Some(PictureFormat::Png)
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some(PictureFormat::Jpeg)
    } else if bytes.starts_with(b"BM") {
        Some(PictureFormat::Bmp)
    } else {
        None
    }
}

/// StdPicture 槽的形态说明（不含图像数据）。
pub(super) fn describe_std_picture(slot: &StdPictureSlot10_1) -> &'static str {
    match slot {
        StdPictureSlot10_1::Null => "空标记",
        StdPictureSlot10_1::BackReference { .. } => "回引",
        StdPictureSlot10_1::StdPicture(body) if body.image_data.is_empty() => {
            "StdPicture 无图像数据"
        }
        StdPictureSlot10_1::StdPicture(_) => "StdPicture 含图像数据",
    }
}

/// 按文件魔数识别常见图像格式；识别不出时返回「未识别」。这是对原始字节
/// 的保守嗅探，不代表 ArcMap 10.1 的图像编码已被取证。
pub(super) fn sniff_image_format(bytes: &[u8]) -> &'static str {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]) {
        "PNG"
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        "JPEG"
    } else if bytes.starts_with(b"BM") {
        "BMP 文件头"
    } else if bytes.len() >= 44 && &bytes[40..44] == b" EMF" {
        "EMF"
    } else if bytes.starts_with(&[0xd7, 0xcd, 0xc6, 0x9a]) {
        "WMF（placeable 头）"
    } else {
        "未识别"
    }
}
