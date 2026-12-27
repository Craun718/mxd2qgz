use super::*;

/// 解析已登记的对象条目。调用者负责在失败时回滚对象头与子槽。
pub(crate) fn read_variant_object_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    entry: ObjectEntry10_1,
) -> io::Result<PropertyValueObjectStream10_1> {
    let depth = depth.max(table.raster_info_variant_depth());
    use crate::layers::feature_id_set::{
        FEATURE_ID_SET_CLASS_ID, FID_SET_CLASS_ID, read_feature_id_set_body_10_1,
        read_fid_set_body_10_1,
    };
    use crate::objects::domain::{
        BIT_MASK_CODED_VALUE_DOMAIN_CLASS_ID, CODED_VALUE_DOMAIN_CLASS_ID, RANGE_DOMAIN_CLASS_ID,
        read_domain_body_10_1,
    };
    use crate::objects::field_defs::{GEOMETRY_DEF_CLASS_ID, RASTER_DEF_CLASS_ID};
    use crate::objects::fields::{FIELD_CLASS_ID, FIELDS_CLASS_ID};
    use crate::objects::geodata_xform::{
        read_geodata_xform_body_10_1, supports_geodata_xform_body_10_1,
    };
    use crate::objects::network_source_directions::{
        TURN_DELAY_CATEGORIES_CLASS_ID, TURN_DELAY_CATEGORY_CLASS_ID, read_turn_delay_categories,
        read_turn_delay_category,
    };
    use crate::objects::query_filter::{
        FILTER_DEFS_CLASS_ID, QUERY_FILTER_CLASS_ID, SPATIAL_FILTER_CLASS_ID,
        XML_FILTER_DEF_CLASS_ID,
    };
    Ok(match entry {
        ObjectEntry10_1::Null => {
            PropertyValueObjectStream10_1::Inline(PropertyValue10_1::NullObject)
        }
        ObjectEntry10_1::BackReference { class_id, key } => {
            PropertyValueObjectStream10_1::BackReference {
                class_id: table.registered_class(key).unwrap_or(class_id),
                key,
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ TURN_DELAY_CATEGORIES_CLASS_ID,
            key,
        } => {
            check_variant_object_depth(depth)?;
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body = read_turn_delay_categories(&mut wire, max_bytes, table)?;
            let bytes = Arc::from(reader.read_bytes(wire.position())?);
            PropertyValueObjectStream10_1::TurnDelayCategories(Box::new(EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ TURN_DELAY_CATEGORY_CLASS_ID,
            key,
        } => {
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body = read_turn_delay_category(&mut wire)?;
            let bytes = Arc::from(reader.read_bytes(wire.position())?);
            PropertyValueObjectStream10_1::TurnDelayCategory(Box::new(EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject { class_id, key }
            if crate::layers::raster_renderer::supports_raster_renderer_body_10_1(class_id) =>
        {
            return read_variant_raster_renderer(reader, max_bytes, table, depth, class_id, key);
        }
        ObjectEntry10_1::NewObject { class_id, key }
            if supports_geodata_xform_body_10_1(class_id) =>
        {
            check_variant_object_depth(depth)?;
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body = table.with_raster_info_variant_depth(depth + 1, |table| {
                read_geodata_xform_body_10_1(&mut wire, max_bytes, table, class_id)
            })?;
            let bytes = Arc::from(reader.read_bytes(wire.position())?);
            PropertyValueObjectStream10_1::GeodataXform(Box::new(EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ crate::layers::raster_unique_value::RASTER_UNIQUE_VALUE_COLORS_CLASS_ID,
            key,
        } => return read_variant_raster_unique_colors(reader, max_bytes, class_id, key),
        ObjectEntry10_1::NewObject {
            class_id: class_id @ crate::layers::raster_unique_value::UNIQUE_VALUES_CLASS_ID,
            key,
        } => return read_variant_unique_values(reader, max_bytes, table, depth, class_id, key),
        ObjectEntry10_1::NewObject {
            class_id:
                class_id
                @ crate::layers::time_layer_track_extension::TIME_LAYER_TRACK_EXTENSION_CLASS_ID,
            key,
        } => return read_variant_time_layer_track(reader, max_bytes, table, class_id, key),
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (RANGE_DOMAIN_CLASS_ID
                | CODED_VALUE_DOMAIN_CLASS_ID
                | BIT_MASK_CODED_VALUE_DOMAIN_CLASS_ID),
            key,
        } => {
            check_variant_object_depth(depth)?;
            PropertyValueObjectStream10_1::Domain {
                class_id,
                key,
                body: Box::new(read_domain_body_10_1(
                    reader,
                    max_bytes,
                    table,
                    class_id,
                    depth + 1,
                )?),
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (FIELD_CLASS_ID | FIELDS_CLASS_ID),
            key,
        } => return read_variant_field_object(reader, max_bytes, table, depth, class_id, key),
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (GEOMETRY_DEF_CLASS_ID | RASTER_DEF_CLASS_ID),
            key,
        } => return read_variant_field_definition(reader, max_bytes, table, class_id, key),
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (FEATURE_ID_SET_CLASS_ID | FID_SET_CLASS_ID),
            key,
        } => {
            let mut wire = reader
                .clone()
                .read_region(reader.remaining().min(max_bytes))?;
            let body = if class_id == FID_SET_CLASS_ID {
                read_fid_set_body_10_1(&mut wire, table, key)?
            } else {
                read_feature_id_set_body_10_1(&mut wire, table, key)?
            };
            reader.read_bytes(wire.position())?;
            PropertyValueObjectStream10_1::FeatureIdSet {
                class_id,
                body: Box::new(body),
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (QUERY_FILTER_CLASS_ID | SPATIAL_FILTER_CLASS_ID),
            key,
        } => return read_variant_query_filter(reader, max_bytes, table, class_id, key),
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (FILTER_DEFS_CLASS_ID | XML_FILTER_DEF_CLASS_ID),
            key,
        } => return read_variant_filter_definition(reader, max_bytes, table, class_id, key),
        ObjectEntry10_1::NewObject { class_id, key } if class_id == PROPERTY_SET_CLASS_ID => {
            check_variant_object_depth(depth)?;
            let body =
                read_property_set_object_stream_nested_10_1(reader, max_bytes, table, depth + 1)?;
            PropertyValueObjectStream10_1::Object {
                class_id,
                key,
                body: Box::new(body),
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: UID_CLASS_ID,
            key,
        } => PropertyValueObjectStream10_1::Uid(read_uid_body_10_1(reader, key)?),
        ObjectEntry10_1::NewObject {
            class_id: RASTER_SCALAR_CLASS_ID,
            key,
        } => {
            check_variant_object_depth(depth)?;
            let version = read_raster_argument_version(reader, "Scalar")?;
            let value =
                read_padded_variant_object_stream_nested_10_1(reader, max_bytes, table, depth + 1)?;
            PropertyValueObjectStream10_1::RasterScalar {
                key,
                version,
                value: Box::new(value),
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: RASTER_ARGUMENT_ARRAY_CLASS_ID,
            key,
        } => {
            check_variant_object_depth(depth)?;
            let mut body = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let version = read_raster_argument_version(&mut body, "ArgumentArray")?;
            let strings = [
                read_string_10_1(&mut body, max_bytes)?,
                read_string_10_1(&mut body, max_bytes)?,
            ];
            let declared_count = body.read_u32_le()? as i32;
            let count = declared_count.max(0) as usize;
            if count > body.remaining() / 16 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "ArgumentArray 对象数超过剩余字节",
                ));
            }
            let mut objects = Vec::new();
            for _ in 0..count {
                let entry = read_object_entry_10_1(&mut body, table)?;
                objects.push(read_argument_array_item(
                    &mut body,
                    max_bytes,
                    table,
                    depth + 1,
                    entry,
                )?);
            }
            reader.read_bytes(body.position())?;
            PropertyValueObjectStream10_1::RasterArgumentArray(Box::new(RasterArgumentArray10_1 {
                key,
                version,
                strings,
                declared_count,
                objects,
            }))
        }
        ObjectEntry10_1::NewObject { class_id, key }
            if function_max_version(class_id).is_some()
                || supports_function_arguments(class_id) =>
        {
            read_variant_raster_input(reader, max_bytes, table, depth, class_id, key)?
        }
        ObjectEntry10_1::NewObject {
            class_id: class_id @ (RASTER_INFO_CLASS_ID | RASTER_INFOS_CLASS_ID),
            key,
        } => {
            check_variant_object_depth(depth)?;
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body = table.with_raster_info_variant_depth(depth + 1, |table| {
                read_raster_info_variant_body_10_1(class_id, &mut wire, max_bytes, table)
            })?;
            let bytes = Arc::from(reader.read_bytes(wire.position())?);
            PropertyValueObjectStream10_1::RasterInfo(Box::new(EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (RASTER_STATISTICS
                | RASTER_HISTOGRAM
                | RASTER_COLORMAP
                | STATS_HISTOGRAM_CLASS_ID),
            key,
        } => {
            check_variant_object_depth(depth)?;
            let mut raster = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body =
                read_raster_variant_body_10_1(class_id, &mut raster, max_bytes, table, depth + 1)?;
            reader.read_bytes(raster.position())?;
            PropertyValueObjectStream10_1::Raster {
                class_id,
                key,
                body: Box::new(body),
            }
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (TIME_CLASS_ID
                | TIME_REFERENCE_CLASS_ID
                | TIME_EXTENT_CLASS_ID
                | TIME_WINDOW_CLASS_ID),
            key,
        } => {
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body = match class_id {
                TIME_CLASS_ID => VariantTimeBody10_1::Time(read_time_body_10_1(
                    &mut wire, max_bytes, table, key,
                )?),
                TIME_REFERENCE_CLASS_ID => {
                    let body = read_time_reference_body_10_1(&mut wire, max_bytes, table, key)?;
                    if matches!(body.zone_info, TimeZoneInfoSlot10_1::Unsupported { .. }) {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            "TimeReference 时区槽未闭合",
                        ));
                    }
                    VariantTimeBody10_1::Reference(body)
                }
                TIME_WINDOW_CLASS_ID => {
                    VariantTimeBody10_1::Window(read_time_window(&mut wire, max_bytes)?)
                }
                _ => {
                    let body = read_time_extent_body_10_1(&mut wire, max_bytes, table, key)?;
                    if body.stop.is_some() {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            "TimeExtent 子槽未闭合",
                        ));
                    }
                    VariantTimeBody10_1::Extent(body)
                }
            };
            let bytes = Arc::from(reader.read_bytes(wire.position())?);
            PropertyValueObjectStream10_1::Time(Box::new(EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (POINT_CLASS_ID
                | MULTIPOINT_CLASS_ID
                | POLYLINE_CLASS_ID
                | POLYGON_CLASS_ID
                | ENVELOPE_CLASS_ID
                | GEOMETRY_BAG_CLASS_ID
                | MULTIPATCH_CLASS_ID),
            key,
        } => {
            let mut geometry = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body =
                read_keyed_geometry_body_10_1(&class_id, key, &mut geometry, max_bytes, table)?;
            let bytes = Arc::from(reader.read_bytes(geometry.position())?);
            PropertyValueObjectStream10_1::Geometry(Box::new(VariantGeometry10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (RANDOM_COLOR_RAMP_CLASS_ID
                | MULTI_PART_COLOR_RAMP_CLASS_ID
                | PRESET_COLOR_RAMP_CLASS_ID
                | ALGORITHMIC_COLOR_RAMP_CLASS_ID),
            key,
        } => {
            check_variant_object_depth(depth)?;
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body = read_color_ramp_body_for_class_10_1(
                &mut wire,
                max_bytes,
                table,
                (MAX_NESTED_VARIANT_OBJECTS - depth).min(16),
                class_id,
                key,
            )?
            .filter(|body| nested_ramp_stop(body).is_none())
            .ok_or_else(|| {
                io::Error::new(ErrorKind::Unsupported, "Variant 颜色梯度对象体未读完")
            })?;
            let bytes = Arc::from(reader.read_bytes(wire.position())?);
            PropertyValueObjectStream10_1::ColorRamp(Box::new(EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject { class_id, key } if is_graphic_attribute_object(class_id) => {
            check_variant_object_depth(depth)?;
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            let body = read_graphic_attribute_list_10_1(&mut wire, max_bytes, table, depth + 1)?
                .ok_or_else(|| {
                    io::Error::new(ErrorKind::Unsupported, "Variant 图形属性对象体未读完")
                })?;
            let bytes = Arc::from(reader.read_bytes(wire.position())?);
            PropertyValueObjectStream10_1::GraphicAttributes(Box::new(EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            }))
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            let mut wire = reader
                .clone()
                .read_region(max_bytes.min(reader.remaining()))?;
            if let Some(body) =
                read_color_body_for_class_10_1(class_id, &mut wire, max_bytes, table, key)?
            {
                let bytes = Arc::from(reader.read_bytes(wire.position())?);
                return Ok(PropertyValueObjectStream10_1::Color(Box::new(
                    EncodedVariantObject10_1 {
                        class_id,
                        key,
                        bytes,
                        body,
                    },
                )));
            }
            if let Some(body) = read_spatial_reference_body_10_1(&mut wire, max_bytes, &entry)? {
                let bytes = Arc::from(reader.read_bytes(wire.position())?);
                return Ok(PropertyValueObjectStream10_1::SpatialReference(Box::new(
                    EncodedVariantObject10_1 {
                        class_id,
                        key,
                        bytes,
                        body,
                    },
                )));
            }
            use VariantArrayObjectValues10_1::{DoubleBits, Longs, Strings};
            let (version, values) = match class_id {
                STR_ARRAY_CLASS_ID | VAR_STR_ARRAY_CLASS_ID => {
                    let start = reader.position();
                    let (version, values) = read_string_array_body_10_1(reader, max_bytes)?;
                    if class_id == STR_ARRAY_CLASS_ID {
                        table.mark_string_array(key, version, reader.position() - start, &values);
                    }
                    (version, Strings(values))
                }
                LONG_ARRAY_CLASS_ID => {
                    let (version, values) = read_long_array_body(reader, max_bytes)?;
                    table.mark_long_array(key, version, &values);
                    (version, Longs(values))
                }
                DOUBLE_ARRAY_CLASS_ID => {
                    let mut body = reader
                        .clone()
                        .read_region(reader.remaining().min(max_bytes))?;
                    let (version, values) = read_double_array_body(&mut body)?;
                    reader.read_bytes(body.position())?;
                    (
                        version,
                        DoubleBits(values.into_iter().map(f64::to_bits).collect()),
                    )
                }
                VAR_ARRAY_CLASS_ID | PROPERTY_SET_ARRAY_CLASS_ID => {
                    check_variant_object_depth(depth)?;
                    read_nested_array_body_10_1(reader, max_bytes, table, depth + 1, class_id)?
                }
                VALUE_ARRAY_CLASS_ID => {
                    // GdbCore 的具体 ValueArray 逐元素读写槽均返回 E_NOTIMPL。
                    let version = reader.read_u16_le()?;
                    if version > 1 {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!("未支持的 ValueArray 版本 {version}"),
                        ));
                    }
                    if reader.read_u32_le()? != 0 {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            "GdbCore ValueArray 仅有空体的读写证据",
                        ));
                    }
                    (version, VariantArrayObjectValues10_1::Variants(Vec::new()))
                }
                _ => {
                    let mut wire = reader
                        .clone()
                        .read_region(reader.remaining().min(max_bytes))?;
                    if let Some(body) = read_number_format_body_for_class_10_1(
                        &mut wire, max_bytes, table, class_id, key,
                    )? {
                        let bytes = Arc::from(reader.read_bytes(wire.position())?);
                        return Ok(PropertyValueObjectStream10_1::NumberFormat(Box::new(
                            EncodedVariantObject10_1 {
                                class_id,
                                key,
                                bytes,
                                body,
                            },
                        )));
                    }
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        format!(
                            "Variant ObjectStream 类 GUID {class_id:02x?}、键 {key} 无已证对象体分派；边界由类决定"
                        ),
                    ));
                }
            };
            PropertyValueObjectStream10_1::ArrayObject {
                class_id,
                key,
                version,
                values,
            }
        }
    })
}
