use super::*;

#[inline(never)]
pub(super) fn read_variant_raster_renderer(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    check_variant_object_depth(depth)?;
    let mut wire = reader
        .clone()
        .read_region(max_bytes.min(reader.remaining()))?;
    let body = table.with_raster_info_variant_depth(depth + 1, |table| {
        crate::layers::raster_renderer::read_raster_renderer_body_10_1(
            &mut wire, max_bytes, table, class_id,
        )
    })?;
    if !body.is_complete() {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "Variant 栅格渲染器对象体未闭合",
        ));
    }
    let bytes = Arc::from(reader.read_bytes(wire.position())?);
    Ok(PropertyValueObjectStream10_1::RasterRenderer(Box::new(
        EncodedVariantObject10_1 {
            class_id,
            key,
            bytes,
            body,
        },
    )))
}

pub(super) fn read_variant_raster_input(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    check_variant_object_depth(depth)?;
    let mut wire = reader
        .clone()
        .read_region(max_bytes.min(reader.remaining()))?;
    let body = table.with_raster_info_variant_depth(depth + 1, |refs| {
        read_input_body(
            &mut wire,
            max_bytes,
            refs,
            class_id,
            key,
            (MAX_NESTED_VARIANT_OBJECTS - depth).min(16),
        )
    })?;
    let bytes = Arc::from(reader.read_bytes(wire.position())?);
    Ok(PropertyValueObjectStream10_1::RasterArgumentInput(
        Box::new(EncodedVariantObject10_1 {
            class_id,
            key,
            bytes,
            body,
        }),
    ))
}

#[inline(never)]
pub(super) fn read_variant_raster_unique_colors(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    let mut wire = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    let body = crate::layers::raster_unique_value::read_legacy_colors_body(&mut wire, max_bytes)?;
    let bytes = Arc::from(reader.read_bytes(wire.position())?);
    Ok(PropertyValueObjectStream10_1::RasterUniqueValueColors(
        Box::new(EncodedVariantObject10_1 {
            class_id,
            key,
            bytes,
            body,
        }),
    ))
}

#[inline(never)]
pub(super) fn read_variant_unique_values(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<PropertyValueObjectStream10_1> {
    check_variant_object_depth(depth)?;
    let mut wire = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    let body = crate::layers::raster_unique_value::read_unique_values_body(
        &mut wire,
        max_bytes,
        table,
        depth + 1,
    )?;
    let bytes = Arc::from(reader.read_bytes(wire.position())?);
    Ok(PropertyValueObjectStream10_1::UniqueValues(Box::new(
        EncodedVariantObject10_1 {
            class_id,
            key,
            bytes,
            body,
        },
    )))
}
pub(super) fn read_argument_array_item(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    entry: ObjectEntry10_1,
) -> io::Result<PropertyValueObjectStream10_1> {
    let ObjectEntry10_1::NewObject { class_id, key } = entry else {
        return read_variant_object_body_10_1(reader, max_bytes, table, depth, entry);
    };
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let value =
        match read_variant_object_body_10_1(&mut trial, max_bytes, &mut staged, depth, entry) {
            Ok(value) => value,
            Err(error) if error.kind() == ErrorKind::Unsupported => {
                trial = reader.clone();
                staged = table.clone();
                read_variant_raster_input(&mut trial, max_bytes, &mut staged, depth, class_id, key)?
            }
            Err(error) => return Err(error),
        };
    *reader = trial;
    *table = staged;
    Ok(value)
}

pub(super) fn read_raster_argument_version(reader: &mut Reader<'_>, name: &str) -> io::Result<u16> {
    let version = reader.read_u16_le()?;
    if version as i16 > 1 {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            format!("{name} 未支持版本 {version}"),
        ));
    }
    Ok(version)
}
