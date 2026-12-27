use super::*;

#[inline(never)]
pub(super) fn read_variant_filter_definition(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    use crate::objects::query_filter::{
        FILTER_DEFS_CLASS_ID, read_filter_defs_body_10_1, read_xml_filter_def_body_10_1,
    };

    let mut wire = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    if class_id == FILTER_DEFS_CLASS_ID {
        let mut stop = None;
        let body = read_filter_defs_body_10_1(&mut wire, max_bytes, table, &mut stop)?;
        if stop.is_some() {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Variant 过滤定义集合含未支持对象",
            ));
        }
        let bytes = Arc::from(reader.read_bytes(wire.position())?);
        Ok(PropertyValueObjectStream10_1::FilterDefinitions(Box::new(
            EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            },
        )))
    } else {
        let body = read_xml_filter_def_body_10_1(&mut wire, max_bytes)?;
        let bytes = Arc::from(reader.read_bytes(wire.position())?);
        Ok(PropertyValueObjectStream10_1::XmlFilterDef(Box::new(
            EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            },
        )))
    }
}

#[inline(never)]
pub(super) fn read_variant_time_layer_track(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    let mut wire = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    let body = crate::layers::time_layer_track_extension::read_time_layer_track_body_10_1(
        &mut wire, max_bytes, table,
    )?;
    let bytes = Arc::from(reader.read_bytes(wire.position())?);
    Ok(PropertyValueObjectStream10_1::TimeLayerTrack(Box::new(
        EncodedVariantObject10_1 {
            class_id,
            key,
            bytes,
            body,
        },
    )))
}

#[inline(never)]
pub(super) fn read_variant_query_filter(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    let mut wire = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    let mut stop = None;
    let body = crate::objects::query_filter::read_query_filter_body_10_1(
        &mut wire, max_bytes, table, class_id, &mut stop,
    )?;
    let body = body.filter(|_| stop.is_none()).ok_or_else(|| {
        io::Error::new(io::ErrorKind::Unsupported, "Variant 查询过滤器含未支持对象")
    })?;
    let bytes = Arc::from(reader.read_bytes(wire.position())?);
    Ok(PropertyValueObjectStream10_1::QueryFilter(Box::new(
        EncodedVariantObject10_1 {
            class_id,
            key,
            bytes,
            body,
        },
    )))
}

// 定义体只在对应分支分配栈空间，避免扩大共用递归分派的栈帧。
#[inline(never)]
pub(super) fn read_variant_field_definition(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    use crate::objects::field_defs::{GEOMETRY_DEF_CLASS_ID, read_geometry_def, read_raster_def};

    let mut wire = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    if class_id == GEOMETRY_DEF_CLASS_ID {
        let body = read_geometry_def(&mut wire, max_bytes, table)?;
        let bytes = Arc::from(reader.read_bytes(wire.position())?);
        Ok(PropertyValueObjectStream10_1::GeometryDef(Box::new(
            EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            },
        )))
    } else {
        let body = read_raster_def(&mut wire, max_bytes, table)?;
        let bytes = Arc::from(reader.read_bytes(wire.position())?);
        Ok(PropertyValueObjectStream10_1::RasterDef(Box::new(
            EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            },
        )))
    }
}

#[inline(never)]
pub(super) fn read_variant_field_object(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    use crate::objects::fields::{
        FIELD_CLASS_ID, read_field_body_10_1, read_fields_body_nested_10_1,
    };

    check_variant_object_depth(depth)?;
    let mut wire = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    if class_id == FIELD_CLASS_ID {
        let body = read_field_body_10_1(&mut wire, max_bytes, table, depth + 1)?;
        let bytes = Arc::from(reader.read_bytes(wire.position())?);
        Ok(PropertyValueObjectStream10_1::Field(Box::new(
            EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            },
        )))
    } else {
        let body = read_fields_body_nested_10_1(&mut wire, max_bytes, table, depth + 1)?;
        let bytes = Arc::from(reader.read_bytes(wire.position())?);
        Ok(PropertyValueObjectStream10_1::Fields(Box::new(
            EncodedVariantObject10_1 {
                class_id,
                key,
                bytes,
                body,
            },
        )))
    }
}
