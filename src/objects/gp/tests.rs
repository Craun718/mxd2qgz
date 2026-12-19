use super::*;
use crate::layers::dep_tail::{
    TIME_CLASS_ID, TIME_EXTENT_CLASS_ID, TIME_REFERENCE_CLASS_ID, TIME_ZONE_INFO_CLASS_ID,
    TimeZoneInfoSlot10_1,
};
use crate::layers::feature_layer_tail::{NumberFormatSlot10_1, UID_CLASS_ID};
use crate::layers::raster_dataset_name::LONG_ARRAY_CLASS_ID;
use crate::layers::raster_dataset_name::RASTER_DATASET_NAME_CLASS_ID;
use crate::layers::raster_renderer::DOUBLE_ARRAY_CLASS_ID;
use crate::objects::display_color::{
    CMYK_COLOR_CLASS_ID, ColorBody10_1, GRAY_COLOR_CLASS_ID, HLS_COLOR_CLASS_ID,
    HSV_COLOR_CLASS_ID, RGB_COLOR_CLASS_ID,
};
use crate::objects::envelope::{ENVELOPE_CLASS_ID, SpatialReferenceEntry10_1};
use crate::objects::fields::{FIELD_CLASS_ID, FIELDS_CLASS_ID};
use crate::objects::geometry::{
    GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID,
    POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID,
};
use crate::objects::number_format::{
    FRACTION_FORMAT_CLASS_ID, NUMERIC_FORMAT_CLASS_ID, PERCENTAGE_FORMAT_CLASS_ID,
    RATE_FORMAT_CLASS_ID,
};
use crate::objects::property_set::{
    PROPERTY_SET_ARRAY_CLASS_ID, PROPERTY_SET_CLASS_ID, PropertyValueObjectStream10_1,
    VAR_ARRAY_CLASS_ID, VAR_STR_ARRAY_CLASS_ID,
};
use crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;
use crate::objects::spatial_reference_slots::{
    GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID, UNKNOWN_COORDINATE_SYSTEM_CLASS_ID,
};
use crate::objects::string_array::STR_ARRAY_CLASS_ID;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::reader::Reader;
use crate::stream::variant_stream::VariantValue10_1;
use std::io::{self, ErrorKind};

mod container;
mod data_element;
mod dataset;
mod layer;
mod model_builder;
mod value;
