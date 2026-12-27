//! ArcMap 10.1 参数模式与容器子对象。

use super::*;
use crate::layers::dep_tail::{
    TIME_CLASS_ID, TIME_EXTENT_CLASS_ID, TIME_REFERENCE_CLASS_ID, TIME_ZONE_INFO_CLASS_ID,
    TimeBody10_1, TimeExtentBody10_1, TimeReferenceBody10_1, TimeZoneInfoBody10_1,
    TimeZoneInfoSlot10_1, read_time_body_10_1, read_time_extent_body_10_1,
    read_time_reference_body_10_1, read_time_zone_info_body_10_1,
};
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::layers::raster_dataset_name::{LONG_ARRAY_CLASS_ID, read_long_array_body};
use crate::layers::raster_renderer::{DOUBLE_ARRAY_CLASS_ID, read_double_array_body};
use crate::objects::display_color::{
    CMYK_COLOR_CLASS_ID, ColorBody10_1, GRAY_COLOR_CLASS_ID, HLS_COLOR_CLASS_ID,
    HSV_COLOR_CLASS_ID, RGB_COLOR_CLASS_ID, RgbColorBody10_1, read_color_body_for_class_10_1,
    read_rgb_color_body_10_1,
};
use crate::objects::envelope::{
    ENVELOPE_CLASS_ID, Envelope10_1, SpatialReferenceEntry10_1, read_envelope_10_1,
    read_spatial_reference_body_10_1,
};
use crate::objects::fields::FieldsBody10_1;
use crate::objects::geometry::{
    GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID,
    MultipointBody10_1, POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID, PointBody10_1,
    PolygonBody10_1, PolylineBody10_1, read_keyed_geometry_body_10_1, read_multipoint_body_10_1,
    read_point_body_10_1, read_polygon_body_10_1, read_polyline_body_10_1,
};
use crate::objects::number_format::{
    FRACTION_FORMAT_CLASS_ID, FractionFormatBody10_1, NUMERIC_FORMAT_CLASS_ID,
    NumericFormatBody10_1, PERCENTAGE_FORMAT_CLASS_ID, PercentageFormatBody10_1,
    RATE_FORMAT_CLASS_ID, RateFormatBody10_1, read_fraction_format_body_10_1,
    read_numeric_format_body_10_1, read_percentage_format_body_10_1, read_rate_format_body_10_1,
};
use crate::objects::number_format::{
    NumberFormatSlot10_1, read_number_format_body_for_class_10_1, supports_number_format_class,
};
use crate::objects::property_set::{
    PROPERTY_SET_ARRAY_CLASS_ID, PROPERTY_SET_CLASS_ID, PropertySetObjectStream10_1,
    PropertyValueObjectStream10_1, VAR_ARRAY_CLASS_ID, VAR_STR_ARRAY_CLASS_ID,
    read_property_set_object_stream_10_1, read_variant_object_body_10_1,
};
use crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;
use crate::objects::spatial_reference_slots::{
    GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID, UNKNOWN_COORDINATE_SYSTEM_CLASS_ID,
};
use crate::objects::string_array::{STR_ARRAY_CLASS_ID, read_string_array_body_10_1};
use crate::objects::uid::{UID_CLASS_ID, UidBody10_1, read_uid_body_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub const GP_ARC_INFO_ITEM_CHOICE_LIST_CLASS_ID: [u8; 16] = [
    0x60, 0x43, 0x02, 0x90, 0x8f, 0x65, 0x04, 0x46, 0x8a, 0x7c, 0x1f, 0x98, 0xb8, 0x0d, 0x94, 0xee,
];

pub const GP_FIELD_CHOICE_LIST_CLASS_ID: [u8; 16] = [
    0x03, 0x30, 0x10, 0x3e, 0x7a, 0x9a, 0xef, 0x4c, 0x9e, 0x86, 0x2f, 0x76, 0xfc, 0x3e, 0x58, 0xfa,
];

pub const GP_CONTAINER_SCHEMA_CLASS_ID: [u8; 16] = [
    0x6a, 0xe0, 0x3e, 0x31, 0x6b, 0xe2, 0x72, 0x4f, 0xad, 0x95, 0x9e, 0xc0, 0x65, 0xa7, 0xc9, 0x05,
];

pub const GP_RASTER_SCHEMA_CLASS_ID: [u8; 16] = [
    0xeb, 0xe9, 0xfb, 0xbf, 0x7b, 0x49, 0x2d, 0x4a, 0xa1, 0x74, 0x86, 0xf0, 0x4a, 0xea, 0xd7, 0x74,
];

pub const GP_FEATURE_SCHEMA_CLASS_ID: [u8; 16] = [
    0x6e, 0x3e, 0xea, 0x81, 0xab, 0x11, 0x7e, 0x47, 0x8d, 0xe6, 0x44, 0x69, 0x8e, 0xdf, 0x5d, 0xac,
];

#[derive(Debug, Clone, PartialEq)]
pub enum GpContainerChild10_1 {
    DataElement(Box<DeChild10_1>),
    Uid(UidBody10_1),
    NumericFormat(NumericFormatBody10_1),
    PercentageFormat(PercentageFormatBody10_1),
    FractionFormat(FractionFormatBody10_1),
    RateFormat(RateFormatBody10_1),
    NumberFormat(NumberFormatSlot10_1),
    RgbColor(RgbColorBody10_1),
    Color(ColorBody10_1),
    VariantArray(Box<PropertyValueObjectStream10_1>),
    PropertySetArray(Box<PropertyValueObjectStream10_1>),
    PropertySet(Box<PropertySetObjectStream10_1>),
    Schema(Box<GpParameterSchema10_1>),
    Multipoint(Box<MultipointBody10_1>),
    TimeExtent(Box<TimeExtentBody10_1>),
    TimeZoneInfo(Box<TimeZoneInfoBody10_1>),
    TimeReference(Box<TimeReferenceBody10_1>),
    Time(TimeBody10_1),
    SpatialReference(Box<SpatialReferenceEntry10_1>),
    Geometry(Box<GeometryBody10_1>),
    Polyline(Box<PolylineBody10_1>),
    Polygon(Box<PolygonBody10_1>),
    Point(Box<PointBody10_1>),
    Envelope(Box<Envelope10_1>),
    LongArray { version: u16, values: Vec<i32> },
    DoubleArray { version: u16, values: Vec<f64> },
    StringArray { version: u16, values: Vec<String> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpParameterSchema10_1 {
    Container {
        version: i16,
        base_version: i16,
        base_shorts: [i16; 2],
        raw_child_count: i32,
        children: Vec<RuleSlot10_1<GpContainerChild10_1>>,
    },
    Raster {
        version: i16,
        base_version: i16,
        base_shorts: [i16; 2],
        first_long: i32,
        raw_eight_bytes: [u8; 8],
        trailing_longs: [i32; 3],
        envelope: BookmarkEnvelopeEntry10_1,
    },
    Table(GpTableSchema10_1),
    Feature {
        version: i16,
        base_version: i16,
        base_shorts: [i16; 2],
        raw_longs: [i32; 5],
        fields: RuleSlot10_1<FieldsBody10_1>,
        trailing_long: i32,
        envelope: BookmarkEnvelopeEntry10_1,
    },
}

pub const GP_TABLE_SCHEMA_CLASS_ID: [u8; 16] = [
    0x71, 0x3a, 0xb0, 0x43, 0xc2, 0x40, 0xd5, 0x48, 0x8d, 0xcd, 0x81, 0x7d, 0xed, 0x2b, 0xaa, 0xeb,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpTableSchema10_1 {
    pub version: i16,
    pub base_version: i16,
    pub base_shorts: [i16; 2],
    pub raw_long: i32,
    pub fields: RuleSlot10_1<FieldsBody10_1>,
}

pub(super) fn read_gp_parameter_choice_list_10_1(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<i16>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                table.registered_class(key).unwrap_or(class_id),
                GP_ARC_INFO_ITEM_CHOICE_LIST_CLASS_ID | GP_FIELD_CHOICE_LIST_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_ARC_INFO_ITEM_CHOICE_LIST_CLASS_ID | GP_FIELD_CHOICE_LIST_CLASS_ID,
            ..
        } => Some(Box::new(read_gp_name_version(reader, 1, "GPChoiceList")?)),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPParameterBase 选择列表类尚未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_gp_container_child(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpContainerChild10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (HSV_COLOR_CLASS_ID | HLS_COLOR_CLASS_ID | GRAY_COLOR_CLASS_ID
                | CMYK_COLOR_CLASS_ID),
            key,
        } => read_color_body_for_class_10_1(class_id, reader, max_bytes, table, key)?
            .map(|body| Box::new(GpContainerChild10_1::Color(body))),
        ObjectEntry10_1::NewObject {
            class_id: RGB_COLOR_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::RgbColor(
            read_rgb_color_body_10_1(reader, table, key)?,
        ))),
        ObjectEntry10_1::NewObject {
            class_id: RATE_FORMAT_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::RateFormat(
            read_rate_format_body_10_1(reader, max_bytes, table, key)?,
        ))),
        ObjectEntry10_1::NewObject {
            class_id: FRACTION_FORMAT_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::FractionFormat(
            read_fraction_format_body_10_1(reader, table, key)?,
        ))),
        ObjectEntry10_1::NewObject {
            class_id: PERCENTAGE_FORMAT_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::PercentageFormat(
            read_percentage_format_body_10_1(reader, table, key)?,
        ))),
        ObjectEntry10_1::NewObject {
            class_id: NUMERIC_FORMAT_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::NumericFormat(
            read_numeric_format_body_10_1(reader, table, key)?,
        ))),
        ObjectEntry10_1::NewObject { class_id, key } if supports_number_format_class(class_id) => {
            read_number_format_body_for_class_10_1(reader, max_bytes, table, class_id, key)?
                .map(|body| Box::new(GpContainerChild10_1::NumberFormat(body)))
        }
        ObjectEntry10_1::NewObject {
            class_id: VAR_ARRAY_CLASS_ID | VAR_STR_ARRAY_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::VariantArray(Box::new(
            read_variant_object_body_10_1(reader, max_bytes, table, depth, entry)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: PROPERTY_SET_ARRAY_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::PropertySetArray(Box::new(
            read_variant_object_body_10_1(reader, max_bytes, table, depth, entry)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: TIME_ZONE_INFO_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::TimeZoneInfo(Box::new(
            read_time_zone_info_body_10_1(reader, max_bytes, table, key)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: TIME_REFERENCE_CLASS_ID,
            key,
        } => {
            let body = read_time_reference_body_10_1(reader, max_bytes, table, key)?;
            if matches!(body.zone_info, TimeZoneInfoSlot10_1::Unsupported { .. }) {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "容器 TimeReference 时区槽未读完",
                ));
            }
            Some(Box::new(GpContainerChild10_1::TimeReference(Box::new(
                body,
            ))))
        }
        ObjectEntry10_1::NewObject {
            class_id: TIME_EXTENT_CLASS_ID,
            key,
        } => {
            let body = read_time_extent_body_10_1(reader, max_bytes, table, key)?;
            if body.stop.is_some() {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "容器 TimeExtent 对象体未读完",
                ));
            }
            Some(Box::new(GpContainerChild10_1::TimeExtent(Box::new(body))))
        }
        ObjectEntry10_1::NewObject {
            class_id: TIME_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::Time(read_time_body_10_1(
            reader, max_bytes, table, key,
        )?))),
        ObjectEntry10_1::NewObject {
            class_id:
                UNKNOWN_COORDINATE_SYSTEM_CLASS_ID
                | GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID
                | PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
            ..
        } => read_spatial_reference_body_10_1(reader, max_bytes, &entry)?
            .map(|body| Box::new(GpContainerChild10_1::SpatialReference(Box::new(body)))),
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (GEOMETRY_BAG_CLASS_ID | MULTIPATCH_CLASS_ID),
            key,
        } => Some(Box::new(GpContainerChild10_1::Geometry(Box::new(
            read_keyed_geometry_body_10_1(&class_id, key, reader, max_bytes, table)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: POLYLINE_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::Polyline(Box::new(
            read_polyline_body_10_1(reader, max_bytes, table)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: POLYGON_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::Polygon(Box::new(
            read_polygon_body_10_1(reader, max_bytes, table)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: MULTIPOINT_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::Multipoint(Box::new(
            read_multipoint_body_10_1(reader, max_bytes, table)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: POINT_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::Point(Box::new(
            read_point_body_10_1(reader, max_bytes, table)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: ENVELOPE_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::Envelope(Box::new(
            read_envelope_10_1(reader, max_bytes, table)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id: DOUBLE_ARRAY_CLASS_ID,
            ..
        } => {
            let (version, values) = read_double_array_body(reader)?;
            Some(Box::new(GpContainerChild10_1::DoubleArray {
                version,
                values,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: LONG_ARRAY_CLASS_ID,
            ..
        } => {
            let (version, values) = read_long_array_body(reader, max_bytes)?;
            Some(Box::new(GpContainerChild10_1::LongArray {
                version,
                values,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: UID_CLASS_ID,
            key,
        } => Some(Box::new(GpContainerChild10_1::Uid(read_uid_body_10_1(
            reader, key,
        )?))),
        ObjectEntry10_1::NewObject {
            class_id: STR_ARRAY_CLASS_ID,
            key,
        } => {
            let start = reader.position();
            let (version, values) = read_string_array_body_10_1(reader, max_bytes)?;
            table.mark_string_array(key, version, reader.position() - start, &values);
            Some(Box::new(GpContainerChild10_1::StringArray {
                version,
                values,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: PROPERTY_SET_CLASS_ID,
            ..
        } => Some(Box::new(GpContainerChild10_1::PropertySet(Box::new(
            read_property_set_object_stream_10_1(reader, max_bytes, table)?,
        )))),
        ObjectEntry10_1::NewObject {
            class_id:
                GP_CONTAINER_SCHEMA_CLASS_ID
                | GP_TABLE_SCHEMA_CLASS_ID
                | GP_FEATURE_SCHEMA_CLASS_ID
                | GP_RASTER_SCHEMA_CLASS_ID,
            ..
        } => read_gp_parameter_schema_entry(reader, max_bytes, table, depth + 1, entry)?
            .body
            .map(|body| Box::new(GpContainerChild10_1::Schema(body))),
        ObjectEntry10_1::BackReference { class_id, key }
            if supports_number_format_class(table.registered_class(key).unwrap_or(class_id)) =>
        {
            None
        }
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                table.registered_class(key).unwrap_or(class_id),
                UID_CLASS_ID
                    | RGB_COLOR_CLASS_ID
                    | HSV_COLOR_CLASS_ID
                    | HLS_COLOR_CLASS_ID
                    | GRAY_COLOR_CLASS_ID
                    | CMYK_COLOR_CLASS_ID
                    | VAR_ARRAY_CLASS_ID
                    | VAR_STR_ARRAY_CLASS_ID
                    | PROPERTY_SET_ARRAY_CLASS_ID
                    | PROPERTY_SET_CLASS_ID
                    | STR_ARRAY_CLASS_ID
                    | LONG_ARRAY_CLASS_ID
                    | GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID
                    | PROJECTED_COORDINATE_SYSTEM_CLASS_ID
                    | TIME_ZONE_INFO_CLASS_ID
                    | TIME_REFERENCE_CLASS_ID
                    | TIME_EXTENT_CLASS_ID
                    | TIME_CLASS_ID
                    | UNKNOWN_COORDINATE_SYSTEM_CLASS_ID
                    | MULTIPATCH_CLASS_ID
                    | GEOMETRY_BAG_CLASS_ID
                    | POLYGON_CLASS_ID
                    | POLYLINE_CLASS_ID
                    | MULTIPOINT_CLASS_ID
                    | POINT_CLASS_ID
                    | ENVELOPE_CLASS_ID
                    | DOUBLE_ARRAY_CLASS_ID
                    | GP_CONTAINER_SCHEMA_CLASS_ID
                    | GP_TABLE_SCHEMA_CLASS_ID
                    | GP_FEATURE_SCHEMA_CLASS_ID
                    | GP_RASTER_SCHEMA_CLASS_ID
            ) =>
        {
            None
        }
        _ => read_gp_data_element_child_entry(reader, max_bytes, table, depth, entry)
            .map_err(|error| match entry {
                ObjectEntry10_1::NewObject { class_id, key }
                | ObjectEntry10_1::BackReference { class_id, key } => io::Error::new(
                    error.kind(),
                    format!(
                        "类 {}，键 {key}: {error}",
                        crate::storage::class_id_hex(&class_id)
                    ),
                ),
                ObjectEntry10_1::Null => error,
            })?
            .body
            .map(|body| Box::new(GpContainerChild10_1::DataElement(body))),
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_parameter_schema_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpParameterSchema10_1>> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let entry = read_object_entry_10_1(&mut trial, &mut staged)?;
    let schema = read_gp_parameter_schema_entry(&mut trial, max_bytes, &mut staged, depth, entry)?;
    *reader = trial;
    *table = staged;
    Ok(schema)
}

fn read_gp_parameter_schema_entry(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    entry: ObjectEntry10_1,
) -> io::Result<RuleSlot10_1<GpParameterSchema10_1>> {
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                table.registered_class(key).unwrap_or(class_id),
                GP_TABLE_SCHEMA_CLASS_ID
                    | GP_FEATURE_SCHEMA_CLASS_ID
                    | GP_RASTER_SCHEMA_CLASS_ID
                    | GP_CONTAINER_SCHEMA_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (GP_TABLE_SCHEMA_CLASS_ID
                | GP_FEATURE_SCHEMA_CLASS_ID
                | GP_RASTER_SCHEMA_CLASS_ID
                | GP_CONTAINER_SCHEMA_CLASS_ID),
            ..
        } => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GP 模式嵌套层数超限",
                ));
            }
            let version = read_gp_name_version(reader, 1, "GP 模式")?;
            let base_version = read_gp_name_version(reader, 1, "GPSchemaBase")?;
            let base_shorts = [reader.read_u16_le()? as i16, reader.read_u16_le()? as i16];
            let schema = if class_id == GP_TABLE_SCHEMA_CLASS_ID {
                GpParameterSchema10_1::Table(GpTableSchema10_1 {
                    version,
                    base_version,
                    base_shorts,
                    raw_long: reader.read_u32_le()? as i32,
                    fields: read_gp_fields_slot(reader, max_bytes, table, depth)?,
                })
            } else if class_id == GP_CONTAINER_SCHEMA_CLASS_ID {
                let raw_child_count = reader.read_u32_le()? as i32;
                if raw_child_count.max(0) as usize > reader.remaining().min(max_bytes) / 16 {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "GPContainerSchema 子对象数量超限",
                    ));
                }
                let mut children = Vec::new();
                for index in 0..raw_child_count {
                    let offset = reader.position();
                    let child = read_gp_container_child(reader, max_bytes, table, depth).map_err(
                        |error| {
                            io::Error::new(
                                error.kind(),
                                format!(
                                    "GPContainerSchema 子项[{index}] offset 0x{offset:x}: {error}"
                                ),
                            )
                        },
                    )?;
                    children.push(child);
                }
                GpParameterSchema10_1::Container {
                    version,
                    base_version,
                    base_shorts,
                    raw_child_count,
                    children,
                }
            } else if class_id == GP_RASTER_SCHEMA_CLASS_ID {
                GpParameterSchema10_1::Raster {
                    version,
                    base_version,
                    base_shorts,
                    first_long: reader.read_u32_le()? as i32,
                    raw_eight_bytes: reader.read_bytes(8)?.try_into().unwrap(),
                    trailing_longs: [
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                    ],
                    envelope: read_surround_envelope_slot(
                        reader,
                        max_bytes,
                        table,
                        "GPRasterSchema IEnvelope 槽",
                    )?,
                }
            } else {
                let mut raw_longs = [0; 5];
                for value in &mut raw_longs {
                    *value = reader.read_u32_le()? as i32;
                }
                GpParameterSchema10_1::Feature {
                    version,
                    base_version,
                    base_shorts,
                    raw_longs,
                    fields: read_gp_fields_slot(reader, max_bytes, table, depth)?,
                    trailing_long: reader.read_u32_le()? as i32,
                    envelope: read_surround_envelope_slot(
                        reader,
                        max_bytes,
                        table,
                        "GPFeatureSchema IEnvelope 槽",
                    )?,
                }
            };
            Some(Box::new(schema))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPParameterBase 的 IGPSchema 类尚未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}
