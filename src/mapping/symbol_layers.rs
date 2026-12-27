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
//! - PictureFillSymbol 的内嵌图像（v8 类型 2 位图块、类型 3 与旧路径的
//!   StdPicture 槽、版本 7 附加位图块）同样按魔数识别后映射为
//!   `SymbolLayer::PictureFill`，图块几何取流内七个 double（Angle、
//!   XScale、YScale、XOffset、YOffset、XSeparation、YSeparation），图片原始
//!   尺寸取 Save 写入流、Load 读后即弃的两个 double；轮廓符号槽投影为
//!   紧随其后的线层。颜色槽、前景背景交换与透明度/亮度/对比度未映射。
//! - PictureLineSymbol 沿用内嵌 PictureFillSymbol 的图像与几何，映射为
//!   `SymbolLayer::PictureLine`（独立的线维度变体，不展开为填充层）。
//!
//! 投影结果只在读取器契约内成立；未在 ArcMap 10.1 或 QGIS 中人工验证。

use super::style_projection::{font_from_std, project_color, project_symbol};
use crate::model::{
    FontMarker, LabelFont, PictureFillSymbol, PictureFormat, PictureImage, PictureLineSymbol,
    PictureSymbol, Symbol, SymbolLayer,
};
use crate::objects::display_color::ColorSlot10_1;
use crate::objects::display_symbol::{
    CHARACTER_MARKER_SYMBOL_CLASS_ID, CharacterMarkerSymbolBody10_1, PICTURE_LINE_SYMBOL_CLASS_ID,
    PICTURE_MARKER_SYMBOL_CLASS_ID, PictureImage10_1, PictureImagePayload10_1,
    PictureLineSymbolBody10_1, PictureMarkerSymbolBody10_1, StdFontSlot10_1, StdPictureSlot10_1,
    SymbolSlotFull10_1, SymbolStop10_1,
};
use crate::objects::picture_fill_symbol::{
    PICTURE_FILL_SYMBOL_CLASS_ID, PictureFillImage10_1, PictureFillSymbolBody10_1,
    PictureFillSymbolSlot10_1, PictureObjectSlot10_1,
};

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
        SymbolSlotFull10_1::PictureLineSymbol(body) => Some(Symbol {
            layers: vec![project_picture_line(body, notes)],
        }),
        SymbolSlotFull10_1::PictureFillSymbol(body) => Some(Symbol {
            layers: project_picture_fill(body, notes),
        }),
        // 调用方 `project_symbol` 已按变体分派，其余变体不会到达这里。
        _ => None,
    }
}

/// PictureLine 内嵌的 PictureFill 槽状态（不含图像数据）。
fn picture_fill_slot_state(slot: &PictureFillSymbolSlot10_1) -> &'static str {
    match slot {
        PictureFillSymbolSlot10_1::Null => "空标记",
        PictureFillSymbolSlot10_1::BackReference { .. } => "回引",
        PictureFillSymbolSlot10_1::PictureFill(_) => "已解析",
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

/// PictureFillSymbol 体到图片填充层；体不完整、只有路径引用或图像不是
/// 可落盘的位图字节时保留 `Unsupported` 并说明来源形态（不含路径原文）。
///
/// 轮廓符号槽（`IFillSymbol::Outline`）存在且能投影为线层时，线层紧随
/// 图片填充层写出（QGIS 的面符号可叠加线层表达轮廓）。
pub(super) fn project_picture_fill(
    body: &PictureFillSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Vec<SymbolLayer> {
    let unsupported = || {
        vec![SymbolLayer::Unsupported {
            class_id: PICTURE_FILL_SYMBOL_CLASS_ID,
        }]
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "picture-symbol-unconverted: PictureFillSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let Some(fill) = picture_fill_symbol(body, notes) else {
        return unsupported();
    };
    let mut layers = vec![SymbolLayer::PictureFill(fill)];
    match body.outline.as_ref() {
        None | Some(SymbolSlotFull10_1::Null) => {}
        Some(slot) => match project_symbol(slot, notes) {
            Some(symbol) => {
                let mut outline_layers = 0;
                for layer in symbol.layers {
                    if matches!(layer, SymbolLayer::Line(_)) {
                        layers.push(layer);
                        outline_layers += 1;
                    } else {
                        notes.push("PictureFillSymbol 的轮廓符号不是线层，未写出轮廓".to_string());
                    }
                }
                if outline_layers == 0 {
                    notes.push("PictureFillSymbol 的轮廓符号未产生线层，未写出轮廓".to_string());
                }
            }
            None => notes.push("PictureFillSymbol 的轮廓符号槽为空或回引，未写出轮廓".to_string()),
        },
    }
    layers
}

/// PictureLineSymbol 体到图片线层：图像与图块几何取自内嵌的
/// PictureFillSymbol（构造函数 `0x6eb76500` 恒创建一个填充对象），线宽、
/// 偏移与 Rotate 取外层标量（对位见
/// `docs/arcmap-10.1-display-symbols-round2.md`「图片线的标量属性」）。
pub(super) fn project_picture_line(
    body: &PictureLineSymbolBody10_1,
    notes: &mut Vec<String>,
) -> SymbolLayer {
    let unsupported = || SymbolLayer::Unsupported {
        class_id: PICTURE_LINE_SYMBOL_CLASS_ID,
    };
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "picture-symbol-unconverted: PictureLineSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return unsupported();
    }
    let fill_body = match body.picture_fill_symbol.as_ref() {
        Some(PictureFillSymbolSlot10_1::PictureFill(fill)) => fill,
        Some(slot) => {
            notes.push(format!(
                "picture-symbol-unconverted: PictureLineSymbol 的内嵌 PictureFillSymbol 槽为{}，\
                 没有可写出的图像，该层在 QGIS 中缺失",
                picture_fill_slot_state(slot)
            ));
            return unsupported();
        }
        None => {
            notes.push(
                "picture-symbol-unconverted: PictureLineSymbol 的内嵌 PictureFillSymbol 槽未达，\
                 没有可写出的图像，该层在 QGIS 中缺失"
                    .to_string(),
            );
            return unsupported();
        }
    };
    let Some(fill) = picture_fill_symbol(fill_body, notes) else {
        return unsupported();
    };
    let [width, offset] = [body.double_24, body.double_2c];
    for (what, value) in [("Width", width), ("Offset", offset)] {
        if !value.is_finite() {
            notes.push(format!(
                "PictureLineSymbol 的 {what} 不是有限数值，未投影为图片线层"
            ));
            return unsupported();
        }
    }
    if body.byte_30 != 0 {
        notes.push(
            "PictureLineSymbol 的 Rotate 标志非零；该标志的绘制含义未由 10.1 原生取证确认，\
             写出层不映射"
                .to_string(),
        );
    }
    SymbolLayer::PictureLine(PictureLineSymbol {
        fill,
        width,
        offset,
        rotate: body.byte_30 != 0,
    })
}

/// PictureFillSymbol 体的图像字节与图块几何；来源形态不可写出时返回
/// `None` 并记录说明。
fn picture_fill_symbol(
    body: &PictureFillSymbolBody10_1,
    notes: &mut Vec<String>,
) -> Option<PictureFillSymbol> {
    if let Some(reason) = &body.stop {
        notes.push(format!(
            "picture-symbol-unconverted: PictureFillSymbol 体未完整消费（{reason:?}），未投影"
        ));
        return None;
    }
    let Some(bytes) = picture_fill_bytes(body) else {
        if picture_fill_has_path(body) {
            notes.push(
                "picture-symbol-path-unconverted: PictureFillSymbol 只引用外部图像路径；\
                 路径语义未取证，未复制外部文件，该层在 QGIS 中缺失"
                    .to_string(),
            );
        } else {
            notes.push(picture_fill_note(body));
        }
        return None;
    };
    let Some(format) = sniff_picture_format(bytes) else {
        notes.push(format!(
            "picture-symbol-format-unsupported: PictureFillSymbol 内嵌图像 {} 字节，\
             魔数识别为 {}，QGIS RasterFill 不能按该格式写出，该层在 QGIS 中缺失",
            bytes.len(),
            sniff_image_format(bytes)
        ));
        return None;
    };
    if picture_fill_has_path(body) {
        notes.push(
            "picture-symbol-path-ignored: PictureFillSymbol 同时含路径引用与内嵌图像，\
             已采用内嵌图像，未复制路径所指的外部文件"
                .to_string(),
        );
    }

    // 图片原始尺寸：优先取 Save 写入流的两个尺寸 double（DisplayCore
    // `0x6eb73580` 按 HIMETRIC 或 96 dpi 像素换算为磅）；为 0 或非法时按
    // 文件头的像素尺寸与 96 dpi 推算。
    let [saved_width, saved_height] = body.discard_doubles.map(f64::from_bits);
    let (image_width, image_height) = match (saved_width, saved_height) {
        (width, height)
            if width.is_finite() && height.is_finite() && width > 0.0 && height > 0.0 =>
        {
            (width, height)
        }
        _ => match picture_pixel_size(bytes, format) {
            Some((pixels_width, pixels_height)) => {
                let width_pt = f64::from(pixels_width) * 0.75;
                let height_pt = f64::from(pixels_height) * 0.75;
                notes.push(format!(
                    "picture-fill-size-assumed: PictureFillSymbol 流内图片尺寸 {}×{} 磅不可用，\
                     按文件头像素尺寸 {pixels_width}×{pixels_height} 与 96 dpi 推算为 \
                     {width_pt}×{height_pt} 磅",
                    finite_text(saved_width),
                    finite_text(saved_height),
                ));
                (width_pt, height_pt)
            }
            None => {
                notes.push(format!(
                    "picture-fill-size-unavailable: PictureFillSymbol 流内图片尺寸 {}×{} 磅\
                     不可用，且无法从文件头读出像素尺寸；QGIS 将把图片拉伸到面边界",
                    finite_text(saved_width),
                    finite_text(saved_height)
                ));
                (0.0, 0.0)
            }
        },
    };

    // 七个 double 依次为 Angle、XScale、YScale、XOffset、YOffset、
    // XSeparation、YSeparation（getter 对位）；缩放非正或非有限时按 1.0
    // 处理（QGIS 图块尺寸 ≤ 0 会退化为拉伸），其余非有限值按 0 处理。
    let [
        angle,
        x_scale,
        y_scale,
        x_offset,
        y_offset,
        x_separation,
        y_separation,
    ] = body.doubles.map(f64::from_bits);
    let mut invalid = Vec::new();
    for (what, value) in [
        ("Angle", angle),
        ("XOffset", x_offset),
        ("YOffset", y_offset),
        ("XSeparation", x_separation),
        ("YSeparation", y_separation),
    ] {
        if !value.is_finite() {
            invalid.push(what);
        }
    }
    let mut scale = |what: &'static str, value: f64| -> f64 {
        if value.is_finite() && value > 0.0 {
            value
        } else {
            invalid.push(what);
            1.0
        }
    };
    let x_scale = scale("XScale", x_scale);
    let y_scale = scale("YScale", y_scale);
    if !invalid.is_empty() {
        notes.push(format!(
            "picture-fill-geometry-invalid: PictureFillSymbol 的{}不是有限数值或正数，\
             角度/偏移/间距按 0、缩放按 1.0 写出",
            invalid.join("、")
        ));
    }
    let effects = picture_fill_effects(body);
    if !effects.is_empty() {
        notes.push(format!(
            "picture-fill-effect-unconverted: PictureFillSymbol 的{}未映射，\
             QGIS 按原图像平铺",
            effects.join("、")
        ));
    }
    Some(PictureFillSymbol {
        image: PictureImage::Bytes {
            format,
            data: bytes.to_vec(),
        },
        image_width,
        image_height,
        x_scale,
        y_scale,
        angle: if angle.is_finite() { angle } else { 0.0 },
        x_offset: if x_offset.is_finite() { x_offset } else { 0.0 },
        y_offset: if y_offset.is_finite() { y_offset } else { 0.0 },
        x_separation: if x_separation.is_finite() {
            x_separation
        } else {
            0.0
        },
        y_separation: if y_separation.is_finite() {
            y_separation
        } else {
            0.0
        },
    })
}

/// PictureFillSymbol 的内嵌图像字节：v8 类型 2 位图块、类型 3 与旧路径的
/// StdPicture 槽，其次版本 7 附加的位图块。
fn picture_fill_bytes(body: &PictureFillSymbolBody10_1) -> Option<&[u8]> {
    let primary = match &body.image {
        PictureFillImage10_1::Blob(data) => data.as_deref(),
        PictureFillImage10_1::Picture(PictureObjectSlot10_1::StdPicture(picture)) => {
            Some(&picture.image_data[..])
        }
        PictureFillImage10_1::Path { .. } | PictureFillImage10_1::Picture(_) => None,
    };
    primary.filter(|bytes| !bytes.is_empty()).or_else(|| {
        body.legacy_bitmap
            .as_deref()
            .filter(|bytes| !bytes.is_empty())
    })
}

/// 图像来源是否为路径引用（v8 类型 1 或旧路径的非空串）。
fn picture_fill_has_path(body: &PictureFillSymbolBody10_1) -> bool {
    matches!(&body.image, PictureFillImage10_1::Path { path, .. } if !path.is_empty())
}

/// 没有（可识别）图像字节时的未转换说明：只描述来源形态。
fn picture_fill_note(body: &PictureFillSymbolBody10_1) -> String {
    let image = match &body.image {
        PictureFillImage10_1::Blob(None) => "内嵌位图块无数据".to_string(),
        PictureFillImage10_1::Blob(Some(bytes)) => {
            format!("内嵌块 {} 字节为空数据", bytes.len())
        }
        PictureFillImage10_1::Picture(slot) => format!(
            "IPicture 槽：{}",
            match slot {
                PictureObjectSlot10_1::Null => "空标记",
                PictureObjectSlot10_1::BackReference { .. } => "回引",
                PictureObjectSlot10_1::StdPicture(picture) if picture.image_data.is_empty() => {
                    "StdPicture 无图像数据"
                }
                PictureObjectSlot10_1::StdPicture(_) => "StdPicture 含图像数据",
            }
        ),
        PictureFillImage10_1::Path { path, .. } if path.is_empty() => {
            "路径串为空且无内嵌图像".to_string()
        }
        PictureFillImage10_1::Path { .. } => unreachable!("路径引用已单独说明"),
    };
    format!(
        "picture-symbol-unconverted: PictureFillSymbol 没有可写出的内嵌图像（版本 {}，图像类型 {}，\
         {image}），该层在 QGIS 中缺失",
        body.version, body.image_type
    )
}

/// 未映射的图像效果名称；全部为默认值时为空。
fn picture_fill_effects(body: &PictureFillSymbolBody10_1) -> Vec<&'static str> {
    let mut effects = Vec::new();
    if body
        .colors
        .iter()
        .any(|slot| matches!(slot, Some(ColorSlot10_1::Color { .. })))
    {
        effects.push("颜色槽");
    }
    if body.tail_byte != 0 {
        effects.push("前景背景交换");
    }
    if body.tail_shorts.iter().any(|&value| value != 0) {
        effects.push("透明度/亮度/对比度");
    }
    effects
}

/// 按文件头读取像素尺寸：PNG IHDR、BMP 信息头、JPEG 的 SOF 段。这是对
/// 原始字节的保守解析，不是 ArcMap 10.1 的图像解码取证。
fn picture_pixel_size(bytes: &[u8], format: PictureFormat) -> Option<(u32, u32)> {
    match format {
        PictureFormat::Png => {
            let size = bytes.get(16..24)?;
            let width = u32::from_be_bytes(size[..4].try_into().ok()?);
            let height = u32::from_be_bytes(size[4..].try_into().ok()?);
            (width > 0 && height > 0).then_some((width, height))
        }
        PictureFormat::Bmp => {
            let header = bytes.get(14..30)?;
            let width = i32::from_le_bytes(header[4..8].try_into().ok()?);
            let height = i32::from_le_bytes(header[8..12].try_into().ok()?);
            let (Ok(width), Ok(height)) = (u32::try_from(width), u32::try_from(height.abs()))
            else {
                return None;
            };
            (width > 0 && height > 0).then_some((width, height))
        }
        PictureFormat::Jpeg => jpeg_pixel_size(bytes),
    }
}

/// JPEG 的 SOF0–SOF15 段给出像素高宽（DHT、JPG、DAC 除外）。
fn jpeg_pixel_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut index = 2;
    while index + 4 <= bytes.len() {
        if bytes[index] != 0xff {
            return None;
        }
        let marker = bytes[index + 1];
        if marker == 0xd8 || (0xd0..=0xd7).contains(&marker) {
            index += 2;
            continue;
        }
        let length = usize::from(u16::from_be_bytes([bytes[index + 2], bytes[index + 3]]));
        if (0xc0..=0xcf).contains(&marker) && ![0xc4, 0xc8, 0xcc].contains(&marker) {
            let frame = bytes.get(index + 5..index + 9)?;
            let height = u16::from_be_bytes([frame[0], frame[1]]);
            let width = u16::from_be_bytes([frame[2], frame[3]]);
            return (width > 0 && height > 0).then_some((width as u32, height as u32));
        }
        index = index.checked_add(2)?.checked_add(length)?;
    }
    None
}

/// 诊断用的数值文本；非有限值写成其名称而不是 `NaN` 字面量。
fn finite_text(value: f64) -> String {
    if value.is_finite() {
        value.to_string()
    } else {
        "非有限".to_string()
    }
}
