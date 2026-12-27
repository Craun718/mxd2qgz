//! ArcMap 10.1 图层绘制及标注描述。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub enum LayerDrawingDescription10_1 {
    Raster(RasterLayerDrawingDescription10_1),
    Feature(FeatureLayerDrawingDescription10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FeatureLayerDrawingDescription10_1 {
    pub version: i16,
    pub renderer: crate::layers::feature_layer::RendererSlot10_1,
    pub raw_short: Option<u16>,
    pub raw_shorts: Option<[u16; 3]>,
    pub labeling: Option<RuleSlot10_1<LabelingDescription10_1>>,
    pub raw_long: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabelingDescription10_1 {
    pub version: i16,
    pub classes: RuleSlot10_1<LabelClassDescriptions10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabelClassDescriptions10_1 {
    pub version: i16,
    pub raw_count: i32,
    pub classes: Vec<RuleSlot10_1<LabelClassDescription10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabelClassDescription10_1 {
    pub version: i16,
    pub placement: RuleSlot10_1<LabelPlacementDescription10_1>,
    pub text: String,
    pub symbol: crate::objects::display_symbol::SymbolSlotFull10_1,
    pub raw_doubles: [f64; 2],
    pub raw_short: Option<u16>,
    pub tail: Option<(i32, String)>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LabelPlacementDescription10_1 {
    pub version: i16,
    pub raw_long: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RasterLayerDrawingDescription10_1 {
    pub version: i16,
    pub renderer: crate::layers::raster_renderer::RasterRendererSlot10_1,
    pub raw_shorts: Option<[u16; 3]>,
}

pub(super) fn read_layer_drawing_description_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<LayerDrawingDescription10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                refs.registered_class(key).unwrap_or(class_id),
                RASTER_LAYER_DRAWING_DESCRIPTION_CLASS_ID | FEATURE_LAYER_DRAWING_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: RASTER_LAYER_DRAWING_DESCRIPTION_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()? as i16;
            if version > 2 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "RasterLayerDrawingDescription 版本超限",
                ));
            }
            let renderer = crate::layers::raster_renderer::read_raster_renderer_slot_prefix_10_1(
                reader, max_bytes, refs,
            )?;
            if renderer
                .body
                .as_ref()
                .is_some_and(|body| !body.is_complete())
            {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "绘制描述中的栅格渲染器尚未读完",
                ));
            }
            let raw_shorts = if version == 2 {
                Some([
                    reader.read_u16_le()?,
                    reader.read_u16_le()?,
                    reader.read_u16_le()?,
                ])
            } else {
                None
            };
            Some(Box::new(LayerDrawingDescription10_1::Raster(
                RasterLayerDrawingDescription10_1 {
                    version,
                    renderer,
                    raw_shorts,
                },
            )))
        }
        ObjectEntry10_1::NewObject {
            class_id: FEATURE_LAYER_DRAWING_CLASS_ID,
            ..
        } => Some(Box::new(LayerDrawingDescription10_1::Feature(
            read_feature_layer_drawing_description(reader, max_bytes, refs)?,
        ))),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "不支持的 ILayerDrawingDescription 类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_feature_layer_drawing_description(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<FeatureLayerDrawingDescription10_1> {
    let version = read_drawing_version(reader, 5)?;
    let renderer =
        crate::layers::feature_layer::read_drawing_feature_renderer(reader, max_bytes, refs)?;
    let raw_short = (version >= 2).then(|| reader.read_u16_le()).transpose()?;
    let raw_shorts = if version >= 3 {
        Some([
            reader.read_u16_le()?,
            reader.read_u16_le()?,
            reader.read_u16_le()?,
        ])
    } else {
        None
    };
    let labeling = if version >= 4 {
        Some(read_typed_rule_slot(
            reader,
            refs,
            &[LABELING_CLASS_ID],
            |reader, refs| {
                let version = read_drawing_version(reader, 1)?;
                let classes = read_typed_rule_slot(
                    reader,
                    refs,
                    &[LABEL_CLASSES_CLASS_ID],
                    |reader, refs| read_label_class_descriptions(reader, max_bytes, refs),
                )?;
                Ok(LabelingDescription10_1 { version, classes })
            },
        )?)
    } else {
        None
    };
    let raw_long = (version >= 5)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    Ok(FeatureLayerDrawingDescription10_1 {
        version,
        renderer,
        raw_short,
        raw_shorts,
        labeling,
        raw_long,
    })
}

pub(super) fn read_typed_rule_slot<T>(
    reader: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    classes: &[[u8; 16]],
    read_body: impl FnOnce(&mut Reader<'_>, &mut RefTable10_1) -> io::Result<T>,
) -> io::Result<RuleSlot10_1<T>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if classes.contains(&refs.registered_class(key).unwrap_or(class_id)) =>
        {
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } if classes.contains(&class_id) => {
            Some(Box::new(read_body(reader, refs)?))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "对象槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_drawing_version(reader: &mut Reader<'_>, max_version: i16) -> io::Result<i16> {
    let version = reader.read_u16_le()? as i16;
    if version > max_version {
        return Err(io::Error::new(ErrorKind::InvalidData, "绘制描述版本超限"));
    }
    Ok(version)
}

fn read_label_class_descriptions(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<LabelClassDescriptions10_1> {
    let version = read_drawing_version(reader, 1)?;
    let raw_count = reader.read_u32_le()? as i32;
    // 每个成员至少包含 16 字节对象头。
    let count = raw_count.max(0) as usize;
    if count > reader.remaining() / 16 {
        return Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            "标注类描述集合截断",
        ));
    }
    let mut classes = Vec::new();
    for _ in 0..count {
        classes.push(read_typed_rule_slot(
            reader,
            refs,
            &[LABEL_CLASS_CLASS_ID],
            |reader, refs| read_label_class_description(reader, max_bytes, refs),
        )?);
    }
    Ok(LabelClassDescriptions10_1 {
        version,
        raw_count,
        classes,
    })
}

fn read_label_class_description(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<LabelClassDescription10_1> {
    use crate::objects::display_symbol::{
        DisplaySlotKind10_1, MAX_SYMBOL_NESTING_DEPTH, SymbolSlotFull10_1,
        read_symbol_slot_full_10_1, slot_full_stop_10_1,
    };
    use crate::objects::element_body::TEXT_SYMBOL_CLASS_ID;
    let version = read_drawing_version(reader, 3)?;
    let placement = read_typed_rule_slot(
        reader,
        refs,
        &[
            POINT_PLACEMENT_CLASS_ID,
            LINE_PLACEMENT_CLASS_ID,
            POLYGON_PLACEMENT_CLASS_ID,
        ],
        |reader, _| {
            Ok(LabelPlacementDescription10_1 {
                version: read_drawing_version(reader, 1)?,
                raw_long: reader.read_u32_le()? as i32,
            })
        },
    )?;
    let text = read_string_10_1(reader, max_bytes)?;
    let symbol = read_symbol_slot_full_10_1(reader, max_bytes, refs, MAX_SYMBOL_NESTING_DEPTH)?;
    let is_text_symbol = match &symbol {
        SymbolSlotFull10_1::Null | SymbolSlotFull10_1::TextSymbol { .. } => true,
        SymbolSlotFull10_1::BackReference { class_id, key } => {
            refs.registered_class(*key).unwrap_or(*class_id) == TEXT_SYMBOL_CLASS_ID
        }
        _ => false,
    };
    if !is_text_symbol || slot_full_stop_10_1(&symbol, DisplaySlotKind10_1::Symbol).is_some() {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "标注描述中的文本符号尚未读完",
        ));
    }
    let raw_doubles = [reader.read_f64_le()?, reader.read_f64_le()?];
    let raw_short = (version >= 2).then(|| reader.read_u16_le()).transpose()?;
    let tail = if version >= 3 {
        Some((
            reader.read_u32_le()? as i32,
            read_string_10_1(reader, max_bytes)?,
        ))
    } else {
        None
    };
    Ok(LabelClassDescription10_1 {
        version,
        placement,
        text,
        symbol,
        raw_doubles,
        raw_short,
        tail,
    })
}
