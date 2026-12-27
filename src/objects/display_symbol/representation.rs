//! ArcMap 10.1 制图表达规则、图形属性和几何效果。

use super::*;
use crate::objects::property_set::{
    PropertyValueObjectStream10_1, read_padded_variant_object_stream_nested_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// DisplayRepresentation.dll 的 RepresentationRule。
pub const REPRESENTATION_RULE_CLASS_ID: [u8; 16] = [
    0x0a, 0xe4, 0x79, 0x10, 0xc1, 0x83, 0x7b, 0x46, 0xb8, 0x28, 0xe5, 0xc0, 0x6e, 0xf5, 0xf6, 0xb7,
];

pub const BASIC_FILL_SYMBOL_CLASS_ID: [u8; 16] = [
    0x64, 0xc4, 0x38, 0xbc, 0x02, 0x8b, 0x0c, 0x4b, 0x81, 0xd5, 0x82, 0x37, 0x84, 0x7a, 0x46, 0xce,
];

pub const SOLID_COLOR_PATTERN_CLASS_ID: [u8; 16] = [
    0x05, 0x2a, 0x74, 0x29, 0x99, 0x59, 0xe7, 0x43, 0x9f, 0xa1, 0x53, 0x70, 0xc6, 0x84, 0xf4, 0x9e,
];

pub const LINE_PATTERN_CLASS_ID: [u8; 16] = [
    0x52, 0x0f, 0x4f, 0x44, 0xbf, 0xda, 0x39, 0x46, 0xb2, 0x39, 0x9a, 0x88, 0xb3, 0xc3, 0xf8, 0x30,
];

pub const GRADIENT_PATTERN_CLASS_ID: [u8; 16] = [
    0x2d, 0x1c, 0xf1, 0x00, 0xbb, 0xfc, 0x7f, 0x4b, 0x81, 0x35, 0xe7, 0xaf, 0x48, 0x1c, 0xe5, 0x92,
];

pub const BASIC_LINE_SYMBOL_CLASS_ID: [u8; 16] = [
    0x23, 0xb8, 0x8f, 0xed, 0xfa, 0x10, 0x8b, 0x46, 0x8d, 0xcd, 0x43, 0x27, 0xc0, 0xdf, 0x0b, 0x22,
];

pub const LINE_STROKE_CLASS_ID: [u8; 16] = [
    0x5c, 0x7f, 0x2a, 0xbd, 0x8b, 0x1d, 0x21, 0x42, 0xb3, 0xb0, 0x7f, 0x40, 0xb0, 0x30, 0x55, 0x03,
];

pub const BASIC_MARKER_SYMBOL_CLASS_ID: [u8; 16] = [
    0xa0, 0x73, 0xff, 0x1b, 0x34, 0xd1, 0x88, 0x4e, 0x8b, 0xc5, 0x78, 0x8b, 0xd3, 0x51, 0xb1, 0x2d,
];

pub const MARKER_PLACEMENT_ON_POINT_CLASS_ID: [u8; 16] = [
    0xff, 0x7b, 0x0c, 0x16, 0x37, 0x22, 0x67, 0x4a, 0xb1, 0x63, 0x89, 0xc2, 0x23, 0xdb, 0x0a, 0x1d,
];

/// 10.1 中使用 GraphicAttributeList 持久化的标记布置类。
pub const MARKER_PLACEMENT_CLASSES_10_1: [[u8; 16]; 11] = [
    MARKER_PLACEMENT_ON_POINT_CLASS_ID,
    // MarkerPlacementAlongLine
    [
        0x42, 0xe6, 0x55, 0x59, 0x3b, 0x62, 0x55, 0x4d, 0x86, 0xe9, 0x04, 0x42, 0xc6, 0x27, 0x29,
        0x42,
    ],
    // MarkerPlacementInsidePolygon
    [
        0x64, 0x67, 0x4f, 0xd9, 0x28, 0x5d, 0x6c, 0x4a, 0x90, 0xb6, 0x3f, 0x36, 0x5b, 0x6b, 0x05,
        0x39,
    ],
    // MarkerPlacementAtExtremities
    [
        0x56, 0x1d, 0xb8, 0x34, 0x7d, 0x88, 0x8f, 0x44, 0x9e, 0xe8, 0x4c, 0x3f, 0x52, 0x65, 0x6a,
        0x14,
    ],
    // MarkerPlacementPolygonCenter
    [
        0xf9, 0x7e, 0xda, 0xc2, 0xe1, 0x5a, 0x6b, 0x4d, 0x95, 0xbc, 0xad, 0x78, 0x77, 0x19, 0x62,
        0xe4,
    ],
    // MarkerPlacementDecoration
    [
        0xfe, 0x0f, 0xc2, 0xb6, 0x22, 0x88, 0xf7, 0x4c, 0xbc, 0x0d, 0x2c, 0xe7, 0xb2, 0x35, 0x3f,
        0x7b,
    ],
    // MarkerPlacementOnLine
    [
        0x1d, 0x5f, 0x3f, 0x7c, 0x9a, 0xcc, 0xb5, 0x45, 0x88, 0x84, 0xee, 0x3a, 0xea, 0xd9, 0xe7,
        0x4e,
    ],
    // MarkerPlacementVariableAlongLine
    [
        0x5c, 0x59, 0x83, 0xa0, 0xdd, 0x15, 0xd2, 0x4a, 0xa3, 0x0c, 0x90, 0xb7, 0x08, 0x7e, 0x5d,
        0xb6,
    ],
    // MarkerPlacementRandomAlongLine
    [
        0x96, 0x44, 0xdc, 0x2f, 0x2b, 0xed, 0xcc, 0x4e, 0xb5, 0x57, 0x05, 0x38, 0x73, 0xfd, 0x0c,
        0x03,
    ],
    // MarkerPlacementRandomInPolygon
    [
        0x2f, 0x68, 0x20, 0x6d, 0x9b, 0x1a, 0x87, 0x40, 0xbc, 0xc3, 0x0c, 0x9a, 0xa6, 0x62, 0xd5,
        0x2d,
    ],
    // MarkerPlacementOnVertices
    [
        0xce, 0xf9, 0x40, 0x09, 0x95, 0x4a, 0xd1, 0x46, 0xb3, 0xfa, 0xd3, 0xa1, 0x97, 0xee, 0xb1,
        0x9f,
    ],
];

/// 10.1 中使用 GraphicAttributeList 持久化的几何效果类。
pub const GEOMETRIC_EFFECT_CLASSES_10_1: [[u8; 16]; 22] = [
    // GeometricEffectRadial
    [
        0x0a, 0x4c, 0xd0, 0x18, 0xbf, 0x69, 0x0a, 0x49, 0x8d, 0x47, 0x37, 0xa7, 0x85, 0x48, 0x50,
        0x7a,
    ],
    // GeometricEffectDash
    [
        0x33, 0x52, 0x0e, 0x76, 0xe3, 0x1b, 0x73, 0x4c, 0x8c, 0x2d, 0x7c, 0x2d, 0xbf, 0xc0, 0x48,
        0x8a,
    ],
    // GeometricEffectAddControlPoints
    [
        0xb6, 0x6f, 0xf8, 0xf3, 0x32, 0xf7, 0x80, 0x45, 0x8e, 0xd9, 0xe9, 0x91, 0x12, 0x80, 0x7b,
        0x1b,
    ],
    // GeometricEffectOffset
    [
        0x99, 0x6d, 0x5e, 0x8d, 0x5f, 0x74, 0x4e, 0x42, 0x81, 0xab, 0xa2, 0xc3, 0xbf, 0xef, 0xbe,
        0xb7,
    ],
    // GeometricEffectBuffer
    [
        0xb7, 0x7a, 0x46, 0x8f, 0x02, 0x8c, 0xed, 0x42, 0x9e, 0x3b, 0x15, 0x21, 0x77, 0x30, 0x40,
        0x5a,
    ],
    // GeometricEffectReverse
    [
        0x7b, 0x91, 0xbc, 0x10, 0xa5, 0x1f, 0x20, 0x45, 0xa4, 0xfa, 0xd9, 0x79, 0xae, 0xd1, 0x53,
        0x06,
    ],
    // GeometricEffectCut
    [
        0xb9, 0x49, 0x18, 0xba, 0x40, 0x46, 0xb2, 0x42, 0xab, 0xcf, 0xd7, 0xf4, 0xcb, 0xf2, 0xf3,
        0xd1,
    ],
    // GeometricEffectArrow
    [
        0x47, 0x51, 0x19, 0x2b, 0xed, 0x95, 0x63, 0x48, 0xae, 0xbc, 0xb8, 0x76, 0xe1, 0xa4, 0x76,
        0x6c,
    ],
    // GeometricEffectJog
    [
        0xe5, 0xbc, 0x21, 0x95, 0xf1, 0xb2, 0x3a, 0x47, 0xa5, 0x33, 0xd8, 0xe9, 0x4f, 0x0b, 0x8b,
        0xed,
    ],
    // GeometricEffectDonut
    [
        0x37, 0x6e, 0x42, 0xa2, 0x61, 0xfb, 0x39, 0x43, 0x83, 0xf5, 0x70, 0xd3, 0xf8, 0x86, 0xec,
        0x3a,
    ],
    // GeometricEffectEnclosingPolygon
    [
        0xb3, 0x9f, 0x3b, 0xde, 0x10, 0xc7, 0x43, 0x4f, 0xbc, 0x7e, 0x35, 0xb5, 0xb3, 0xad, 0xac,
        0xb7,
    ],
    // GeometricEffectSimplify
    [
        0x84, 0xd1, 0x19, 0x3d, 0x20, 0xb8, 0xfb, 0x49, 0x95, 0x3e, 0x8f, 0xf9, 0x6c, 0xad, 0x5d,
        0x11,
    ],
    // GeometricEffectSmooth
    [
        0x3d, 0x65, 0x7d, 0xca, 0x35, 0xf0, 0x1d, 0x46, 0x93, 0xaa, 0xfb, 0xb2, 0xec, 0xa5, 0x65,
        0xef,
    ],
    // GeometricEffectRegularPolygon
    [
        0xee, 0x3a, 0x6a, 0xe1, 0x5c, 0xa3, 0x1f, 0x46, 0x9a, 0x2a, 0xbb, 0xb4, 0x1c, 0x0b, 0x77,
        0x7f,
    ],
    // GeometricEffectWave
    [
        0x97, 0x2a, 0x35, 0x74, 0xc6, 0x64, 0x5d, 0x47, 0x88, 0xa2, 0xa8, 0xe0, 0x52, 0x36, 0xba,
        0x07,
    ],
    // GeometricEffectTaperedPolygon
    [
        0x56, 0xbd, 0xa7, 0xb8, 0x56, 0xbb, 0xb7, 0x4b, 0x81, 0x55, 0x56, 0x74, 0x1d, 0x01, 0xd8,
        0xb5,
    ],
    // GeometricEffectMove
    [
        0x6e, 0xd7, 0x00, 0x8e, 0x54, 0x5a, 0x2d, 0x4c, 0x92, 0x18, 0xf7, 0xf5, 0xfc, 0x06, 0x9e,
        0xce,
    ],
    // GeometricEffectRotate
    [
        0xcf, 0xf3, 0xa1, 0xab, 0x07, 0x32, 0x89, 0x4c, 0x8c, 0xe3, 0x7a, 0x2a, 0x8f, 0xd8, 0xd2,
        0x21,
    ],
    // GeometricEffectScale
    [
        0x91, 0x3e, 0x79, 0xe9, 0x8a, 0x69, 0x45, 0x4c, 0x8f, 0x09, 0xb4, 0x36, 0x83, 0xe4, 0x9b,
        0x93,
    ],
    // GeometricEffectExtension
    [
        0x78, 0x74, 0xac, 0xf1, 0xeb, 0x67, 0x77, 0x4c, 0xad, 0xc4, 0x54, 0x91, 0xbb, 0x44, 0xf1,
        0x40,
    ],
    // GeometricEffectOffsetTangent
    [
        0xa2, 0x2e, 0x2e, 0xdc, 0xca, 0x2b, 0x4b, 0x4d, 0x95, 0xee, 0x51, 0xcf, 0x72, 0x43, 0x80,
        0xe8,
    ],
    // GeometricEffectSuppress
    [
        0xd7, 0x52, 0xa1, 0xb6, 0x82, 0xa8, 0x14, 0x40, 0x93, 0x80, 0xc9, 0x60, 0xe5, 0x24, 0x42,
        0x7e,
    ],
];

#[derive(Debug, Clone, PartialEq)]
pub struct GeometricEffectEntry10_1 {
    pub name: Option<String>,
    pub entry: ObjectEntry10_1,
    pub body: Option<GraphicAttributeList10_1>,
    pub rule: Option<Box<RepresentationRuleBody10_1>>,
    pub layer: Option<Box<RepresentationRuleLayer10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BasicMarkerSymbol10_1 {
    pub version: u16,
    pub effect_list_version: u16,
    pub effect_count: i32,
    pub effects: Vec<GeometricEffectEntry10_1>,
    pub attributes: GraphicAttributeList10_1,
    pub placement_name: Option<String>,
    pub placement: ObjectEntry10_1,
    pub placement_body: Option<GraphicAttributeList10_1>,
    pub trailing_value: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BasicLineSymbol10_1 {
    pub version: u16,
    pub effect_list_version: u16,
    pub effect_count: i32,
    pub effects: Vec<GeometricEffectEntry10_1>,
    pub stroke: ObjectEntry10_1,
    pub stroke_body: Option<GraphicAttributeList10_1>,
    pub trailing_value: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BasicFillSymbol10_1 {
    pub version: u16,
    pub effect_list_version: u16,
    pub effect_count: i32,
    pub effects: Vec<GeometricEffectEntry10_1>,
    pub pattern: ObjectEntry10_1,
    pub pattern_body: Option<GraphicAttributeList10_1>,
    pub trailing_value: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphicAttributeList10_1 {
    pub version: u16,
    pub declared_count: i32,
    pub attributes: Vec<(i32, PropertyValueObjectStream10_1)>,
}

pub type SolidColorPattern10_1 = GraphicAttributeList10_1;

pub(crate) fn is_graphic_attribute_object(class_id: [u8; 16]) -> bool {
    matches!(
        class_id,
        SOLID_COLOR_PATTERN_CLASS_ID
            | LINE_PATTERN_CLASS_ID
            | GRADIENT_PATTERN_CLASS_ID
            | LINE_STROKE_CLASS_ID
    ) || MARKER_PLACEMENT_CLASSES_10_1.contains(&class_id)
        || GEOMETRIC_EFFECT_CLASSES_10_1.contains(&class_id)
}

pub(crate) fn read_graphic_attribute_list_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    variant_depth: usize,
) -> io::Result<Option<GraphicAttributeList10_1>> {
    let version = read_signed_symbol_version(reader, 1, "GraphicAttributeList", reader.position())?;
    let declared_count = read_i32_le(reader)?;
    let count = declared_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 20 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GraphicAttributeList 属性计数超出剩余字节或限额",
        ));
    }
    let mut attributes = Vec::new();
    for _ in 0..count {
        let id = read_i32_le(reader)?;
        let value = match read_padded_variant_object_stream_nested_10_1(
            reader,
            max_bytes,
            refs,
            variant_depth,
        ) {
            Ok(value) => value,
            Err(error) if error.kind() == ErrorKind::Unsupported => return Ok(None),
            Err(error) => return Err(error),
        };
        attributes.push((id, value));
    }
    Ok(Some(GraphicAttributeList10_1 {
        version,
        declared_count,
        attributes,
    }))
}

#[derive(Debug, Clone, PartialEq)]
pub struct RepresentationRuleLayer10_1 {
    pub entry: ObjectEntry10_1,
    pub fill: Option<BasicFillSymbol10_1>,
    pub line: Option<BasicLineSymbol10_1>,
    pub marker: Option<BasicMarkerSymbol10_1>,
}

fn read_extra_safe_symbol_entry_10_1<'a>(
    reader: &mut Reader<'a>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<(Reader<'a>, ObjectEntry10_1)> {
    let (a, b) = (reader.read_u32_le()?, reader.read_u32_le()?);
    let size = if b == 0 { a } else { b } as usize;
    if size > max_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "ExtraSafe 属性对象长度超过限额",
        ));
    }
    let mut region = reader.read_region(size)?;
    let entry = if size == 0 {
        ObjectEntry10_1::Null
    } else {
        read_object_entry_10_1(&mut region, refs)?
    };
    Ok((region, entry))
}

fn finish_extra_safe_symbol_entry_10_1(region: &Reader<'_>) -> io::Result<()> {
    if region.remaining() != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "对象体与 ExtraSafe 边界不符",
        ));
    }
    Ok(())
}

fn read_extra_safe_attributes_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    classes: &[[u8; 16]],
) -> io::Result<Option<(ObjectEntry10_1, Option<GraphicAttributeList10_1>)>> {
    let (mut region, entry) = read_extra_safe_symbol_entry_10_1(reader, max_bytes, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, .. } if classes.contains(&class_id) => None,
        ObjectEntry10_1::NewObject { class_id, .. } if depth > 1 && classes.contains(&class_id) => {
            let Some(body) = read_graphic_attribute_list_10_1(&mut region, max_bytes, refs, 0)?
            else {
                return Ok(None);
            };
            Some(body)
        }
        _ => return Ok(None),
    };
    finish_extra_safe_symbol_entry_10_1(&region)?;
    Ok(Some((entry, body)))
}

fn read_geometric_effects_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    version: u16,
    declared_count: i32,
) -> io::Result<Option<Vec<GeometricEffectEntry10_1>>> {
    let count = declared_count.max(0) as usize;
    let has_name = (version as i16) >= 2;
    let minimum_size = if has_name { 14 } else { 8 };
    if count > reader.remaining().min(max_bytes) / minimum_size {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "几何效果计数超出剩余字节或限额",
        ));
    }
    let mut effects = Vec::new();
    for _ in 0..count {
        let name = has_name
            .then(|| read_string_10_1(reader, max_bytes))
            .transpose()?;
        let (mut region, entry) = read_extra_safe_symbol_entry_10_1(reader, max_bytes, refs)?;
        let mut effect = GeometricEffectEntry10_1 {
            name,
            entry,
            body: None,
            rule: None,
            layer: None,
        };
        match entry {
            ObjectEntry10_1::Null => {}
            ObjectEntry10_1::BackReference { class_id, .. }
                if GEOMETRIC_EFFECT_CLASSES_10_1.contains(&class_id)
                    || class_id == REPRESENTATION_RULE_CLASS_ID
                    || is_representation_layer(class_id) => {}
            ObjectEntry10_1::NewObject { class_id, .. }
                if depth > 1 && GEOMETRIC_EFFECT_CLASSES_10_1.contains(&class_id) =>
            {
                let Some(body) = read_graphic_attribute_list_10_1(&mut region, max_bytes, refs, 0)?
                else {
                    return Ok(None);
                };
                effect.body = Some(body);
            }
            ObjectEntry10_1::NewObject {
                class_id: REPRESENTATION_RULE_CLASS_ID,
                ..
            } if depth > 1 => {
                let Some(rule) =
                    read_representation_rule_body_10_1(&mut region, max_bytes, refs, depth - 1)?
                else {
                    return Ok(None);
                };
                effect.rule = Some(Box::new(rule));
            }
            ObjectEntry10_1::NewObject { class_id, .. }
                if depth > 1 && is_representation_layer(class_id) =>
            {
                let Some(layer) = read_representation_layer_body_10_1(
                    &mut region,
                    max_bytes,
                    refs,
                    depth - 1,
                    entry,
                )?
                else {
                    return Ok(None);
                };
                effect.layer = Some(Box::new(layer));
            }
            _ => return Ok(None),
        }
        finish_extra_safe_symbol_entry_10_1(&region)?;
        effects.push(effect);
    }
    Ok(Some(effects))
}

fn read_basic_fill_symbol_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<Option<BasicFillSymbol10_1>> {
    let version = read_signed_symbol_version(reader, 1, "BasicFillSymbol", reader.position())?;
    let effect_list_version =
        read_signed_symbol_version(reader, 2, "BasicFillSymbol 效果列表", reader.position())?;
    let effect_count = read_i32_le(reader)?;
    let Some(effects) = read_geometric_effects_10_1(
        reader,
        max_bytes,
        refs,
        depth,
        effect_list_version,
        effect_count,
    )?
    else {
        return Ok(None);
    };
    let pattern = read_object_entry_10_1(reader, refs)?;
    let pattern_body = match pattern {
        ObjectEntry10_1::NewObject {
            class_id:
                SOLID_COLOR_PATTERN_CLASS_ID | LINE_PATTERN_CLASS_ID | GRADIENT_PATTERN_CLASS_ID,
            ..
        } if depth > 1 => {
            let Some(body) = read_graphic_attribute_list_10_1(reader, max_bytes, refs, 0)? else {
                return Ok(None);
            };
            Some(body)
        }
        ObjectEntry10_1::BackReference {
            class_id:
                SOLID_COLOR_PATTERN_CLASS_ID | LINE_PATTERN_CLASS_ID | GRADIENT_PATTERN_CLASS_ID,
            ..
        } => None,
        _ => return Ok(None),
    };
    Ok(Some(BasicFillSymbol10_1 {
        version,
        effect_list_version,
        effect_count,
        effects,
        pattern,
        pattern_body,
        trailing_value: read_i32_le(reader)?,
    }))
}

fn read_basic_line_symbol_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<Option<BasicLineSymbol10_1>> {
    let version = read_signed_symbol_version(reader, 1, "BasicLineSymbol", reader.position())?;
    let effect_list_version =
        read_signed_symbol_version(reader, 2, "BasicLineSymbol 效果列表", reader.position())?;
    let effect_count = read_i32_le(reader)?;
    let Some(effects) = read_geometric_effects_10_1(
        reader,
        max_bytes,
        refs,
        depth,
        effect_list_version,
        effect_count,
    )?
    else {
        return Ok(None);
    };
    let stroke = read_object_entry_10_1(reader, refs)?;
    let stroke_body = match stroke {
        ObjectEntry10_1::NewObject {
            class_id: LINE_STROKE_CLASS_ID,
            ..
        } if depth > 1 => {
            let Some(body) = read_graphic_attribute_list_10_1(reader, max_bytes, refs, 0)? else {
                return Ok(None);
            };
            Some(body)
        }
        ObjectEntry10_1::BackReference {
            class_id: LINE_STROKE_CLASS_ID,
            ..
        } => None,
        _ => return Ok(None),
    };
    Ok(Some(BasicLineSymbol10_1 {
        version,
        effect_list_version,
        effect_count,
        effects,
        stroke,
        stroke_body,
        trailing_value: read_i32_le(reader)?,
    }))
}

fn read_basic_marker_symbol_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<Option<BasicMarkerSymbol10_1>> {
    let version = read_signed_symbol_version(reader, 2, "BasicMarkerSymbol", reader.position())?;
    let effect_list_version =
        read_signed_symbol_version(reader, 2, "BasicMarkerSymbol 效果列表", reader.position())?;
    let effect_count = read_i32_le(reader)?;
    let Some(effects) = read_geometric_effects_10_1(
        reader,
        max_bytes,
        refs,
        depth,
        effect_list_version,
        effect_count,
    )?
    else {
        return Ok(None);
    };
    let Some(attributes) = read_graphic_attribute_list_10_1(reader, max_bytes, refs, 0)? else {
        return Ok(None);
    };
    let placement_name = ((version as i16) >= 2)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;

    let Some((placement, placement_body)) = read_extra_safe_attributes_10_1(
        reader,
        max_bytes,
        refs,
        depth,
        &MARKER_PLACEMENT_CLASSES_10_1,
    )?
    else {
        return Ok(None);
    };
    Ok(Some(BasicMarkerSymbol10_1 {
        version,
        effect_list_version,
        effect_count,
        effects,
        attributes,
        placement_name,
        placement,
        placement_body,
        trailing_value: read_i32_le(reader)?,
    }))
}

#[derive(Debug, Clone, PartialEq)]
pub struct RepresentationRuleBody10_1 {
    pub version: u16,
    pub effect_list_version: u16,
    pub effect_count: i32,
    pub effects: Vec<GeometricEffectEntry10_1>,
    pub leading_value: i32,
    pub layer_count: i32,
    pub layers: Vec<RepresentationRuleLayer10_1>,
    pub override_count: i32,
    pub overrides: Vec<RepresentationRuleOverride10_1>,
    pub order_count: i32,
    pub order_ids: Vec<i32>,
    pub trailing_value: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RepresentationRuleOverride10_1 {
    pub ids: [i32; 2],
    pub value: String,
}

fn is_representation_layer(class_id: [u8; 16]) -> bool {
    matches!(
        class_id,
        BASIC_FILL_SYMBOL_CLASS_ID | BASIC_LINE_SYMBOL_CLASS_ID | BASIC_MARKER_SYMBOL_CLASS_ID
    )
}

fn read_representation_layer_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
    entry: ObjectEntry10_1,
) -> io::Result<Option<RepresentationRuleLayer10_1>> {
    let (fill, line, marker) = match entry {
        ObjectEntry10_1::NewObject {
            class_id: BASIC_FILL_SYMBOL_CLASS_ID,
            ..
        } => {
            let Some(body) = read_basic_fill_symbol_10_1(reader, max_bytes, refs, depth)? else {
                return Ok(None);
            };
            (Some(body), None, None)
        }
        ObjectEntry10_1::NewObject {
            class_id: BASIC_LINE_SYMBOL_CLASS_ID,
            ..
        } => {
            let Some(body) = read_basic_line_symbol_10_1(reader, max_bytes, refs, depth)? else {
                return Ok(None);
            };
            (None, Some(body), None)
        }
        ObjectEntry10_1::NewObject {
            class_id: BASIC_MARKER_SYMBOL_CLASS_ID,
            ..
        } => {
            let Some(body) = read_basic_marker_symbol_10_1(reader, max_bytes, refs, depth)? else {
                return Ok(None);
            };
            (None, None, Some(body))
        }
        ObjectEntry10_1::BackReference {
            class_id:
                BASIC_FILL_SYMBOL_CLASS_ID | BASIC_LINE_SYMBOL_CLASS_ID | BASIC_MARKER_SYMBOL_CLASS_ID,
            ..
        } => (None, None, None),
        _ => return Ok(None),
    };
    Ok(Some(RepresentationRuleLayer10_1 {
        entry,
        fill,
        line,
        marker,
    }))
}

pub(crate) fn read_representation_rule_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<Option<RepresentationRuleBody10_1>> {
    let version = read_signed_symbol_version(reader, 1, "RepresentationRule", reader.position())?;
    let effect_list_version =
        read_signed_symbol_version(reader, 2, "RepresentationRule 效果列表", reader.position())?;
    let effect_count = read_i32_le(reader)?;
    let Some(effects) = read_geometric_effects_10_1(
        reader,
        max_bytes,
        refs,
        depth,
        effect_list_version,
        effect_count,
    )?
    else {
        return Ok(None);
    };
    let leading_value = read_i32_le(reader)?;
    let layer_count = read_i32_le(reader)?;
    let count = layer_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 16 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "RepresentationRule 符号层计数超出剩余字节或限额",
        ));
    }
    let mut layers = Vec::new();
    for _ in 0..count {
        let entry = read_object_entry_10_1(reader, refs)?;
        if depth <= 1 && matches!(entry, ObjectEntry10_1::NewObject { .. }) {
            return Ok(None);
        }
        let Some(layer) = read_representation_layer_body_10_1(
            reader,
            max_bytes,
            refs,
            depth.saturating_sub(1),
            entry,
        )?
        else {
            return Ok(None);
        };
        layers.push(layer);
    }
    let override_count = read_i32_le(reader)?;
    let overrides_len = override_count.max(0) as usize;
    if overrides_len > reader.remaining().min(max_bytes) / 14 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "RepresentationRule 覆盖值计数超出剩余字节或限额",
        ));
    }
    let mut overrides = Vec::new();
    for _ in 0..overrides_len {
        overrides.push(RepresentationRuleOverride10_1 {
            ids: [read_i32_le(reader)?, read_i32_le(reader)?],
            value: read_string_10_1(reader, max_bytes)?,
        });
    }

    let order_count = read_i32_le(reader)?;
    let order_len = order_count.max(0) as u32;
    if order_len as usize > reader.remaining().min(max_bytes) / 4 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "RepresentationRule 次序计数超出剩余字节或限额",
        ));
    }
    let order_ids = read_i32_vec(reader, order_len)?;
    Ok(Some(RepresentationRuleBody10_1 {
        version,
        effect_list_version,
        effect_count,
        effects,
        leading_value,
        layer_count,
        layers,
        override_count,
        overrides,
        order_count,
        order_ids,
        trailing_value: read_i32_le(reader)?,
    }))
}
