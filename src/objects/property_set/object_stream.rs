use super::*;

/// 显式按 ObjectStream 会话读取 PropertySet 体，并共享调用者的引用表。
///
/// 本 API 不探测普通 IStream 是否实现 IObjectStream：调用者必须已由外层
/// 上下文确认 ObjectStream。新对象按 CLSID 分派到已证的 PropertySet 和
/// SystemCore 数组体。游标和引用表均事务性提交。
pub fn read_property_set_object_stream_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<PropertySetObjectStream10_1> {
    read_property_set_object_stream_nested_10_1(reader, max_bytes, table, 0)
}

#[derive(Debug)]
pub(crate) struct UnsupportedPropertySetValue(String);

impl std::fmt::Display for UnsupportedPropertySetValue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for UnsupportedPropertySetValue {}

pub(super) fn read_property_set_object_stream_nested_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<PropertySetObjectStream10_1> {
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("PropertySet ObjectStream 体 offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();
    let mut trial_table = table.clone();
    let version = trial.read_u16_le()?;
    if (version as i16) > MAX_BODY_VERSION || (version as i16) < 0 {
        return Err(invalid(format!(
            "版本位模式 {version}（0x{version:04x}）超出接受范围 0..=1"
        )));
    }
    let count_offset = trial.position();
    let count_raw = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    if count_raw < 0 {
        return Err(invalid(format!(
            "属性计数 offset 0x{count_offset:x} 为负数（{count_raw}）"
        )));
    }
    let count = count_raw as usize;
    let min_total = count
        .checked_mul(MIN_ENTRY_BYTES)
        .ok_or_else(|| invalid("计数乘最小条目长度溢出".into()))?;
    if min_total > max_bytes {
        return Err(invalid(format!(
            "计数 {count} 的最小条目长度超过资源限额 {max_bytes}"
        )));
    }
    let mut entries = Vec::new();
    for index in 0..count {
        let key = read_string_10_1(&mut trial, max_bytes)
            .map_err(|error| invalid(format!("条目 {index} 键名读取失败：{error}")))?;
        let value =
            read_variant_object_stream_value_10_1(&mut trial, max_bytes, &mut trial_table, depth)
                .map_err(|error| {
                let message = format!("条目 {index}（键 {key:?}）值读取失败：{error}");
                if error.kind() == ErrorKind::Unsupported
                    || error
                        .get_ref()
                        .is_some_and(|cause| cause.is::<UnsupportedPropertySetValue>())
                {
                    io::Error::new(
                        ErrorKind::InvalidData,
                        UnsupportedPropertySetValue(format!(
                            "PropertySet ObjectStream 体 offset 0x{start:x}: {message}"
                        )),
                    )
                } else {
                    invalid(message)
                }
            })?;
        entries.push(PropertyEntryObjectStream10_1 { key, value });
    }
    let result = PropertySetObjectStream10_1 {
        version,
        count: count_raw as u32,
        entries,
        remaining_bytes: trial.remaining(),
    };
    *reader = trial;
    *table = trial_table;
    Ok(result)
}

/// 在已确认的 ObjectStream 宿主中读取一个 AfCore Variant::Read(true) 值。
pub(crate) fn read_variant_object_stream_value_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<PropertyValueObjectStream10_1> {
    read_variant_object_stream_layout_10_1(reader, max_bytes, table, depth, false)
}

/// 已确认的 ObjectStream 宿主中的 Variant::Read(false)，保留空对象、回引和已知对象体。
pub(crate) fn read_padded_variant_object_stream_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<PropertyValueObjectStream10_1> {
    read_padded_variant_object_stream_nested_10_1(reader, max_bytes, table, 0)
}

pub(crate) fn read_padded_variant_object_stream_nested_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<PropertyValueObjectStream10_1> {
    read_variant_object_stream_layout_10_1(reader, max_bytes, table, depth, true)
}

pub(super) fn read_variant_object_stream_layout_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    padded: bool,
) -> io::Result<PropertyValueObjectStream10_1> {
    let mut trial = reader.clone();
    let value_type = trial.read_u16_le()?;
    if value_type != 9 && value_type != 13 {
        return read_variant_layout_10_1(reader, max_bytes, padded)
            .map(PropertyValueObjectStream10_1::Inline);
    }
    if padded {
        // AfCore 先跨过保留区，再把原流直接传给 LoadObject。
        trial.read_bytes(14)?;
    }
    let mut trial_table = table.clone();
    let entry = read_object_entry_10_1(&mut trial, &mut trial_table)?;
    let value =
        read_variant_object_body_10_1(&mut trial, max_bytes, &mut trial_table, depth, entry)?;
    *reader = trial;
    *table = trial_table;
    Ok(value)
}
pub(super) fn check_variant_object_depth(depth: usize) -> io::Result<()> {
    if depth >= MAX_NESTED_VARIANT_OBJECTS {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("Variant ObjectStream 对象嵌套深度超过 {MAX_NESTED_VARIANT_OBJECTS}"),
        ));
    }
    Ok(())
}

pub(super) fn read_nested_array_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    class_id: [u8; 16],
) -> io::Result<(u16, VariantArrayObjectValues10_1)> {
    let mut body = reader
        .clone()
        .read_region(reader.remaining().min(max_bytes))?;
    let version = body.read_u16_le()?;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            format!("未支持的 Variant 数组对象版本 {version}"),
        ));
    }
    let count = (body.read_u32_le()? as i32).max(0) as usize;
    let min_item_bytes = if class_id == VAR_ARRAY_CLASS_ID {
        16
    } else {
        20
    };
    if count > body.remaining() / min_item_bytes {
        return Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            "Variant 数组对象计数超出可读范围",
        ));
    }
    let values = if class_id == VAR_ARRAY_CLASS_ID {
        // VarArray 的逐项委派固定调用 Variant::Read(false)。
        let values = (0..count)
            .map(|_| {
                read_variant_object_stream_layout_10_1(&mut body, max_bytes, table, depth, true)
            })
            .collect::<io::Result<_>>()?;
        VariantArrayObjectValues10_1::Variants(values)
    } else {
        let mut values = Vec::new();
        for _ in 0..count {
            let entry = read_object_entry_10_1(&mut body, table)?;
            let item = match entry {
                ObjectEntry10_1::NewObject {
                    class_id: PROPERTY_SET_CLASS_ID,
                    ..
                } => {
                    check_variant_object_depth(depth)?;
                    Some(read_property_set_object_stream_nested_10_1(
                        &mut body,
                        max_bytes,
                        table,
                        depth + 1,
                    )?)
                }
                ObjectEntry10_1::BackReference {
                    class_id: PROPERTY_SET_CLASS_ID,
                    ..
                } => None,
                _ => {
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "PropertySetArray 元素必须是可读取的非空 PropertySet",
                    ));
                }
            };
            values.push(PropertySetArrayEntry10_1 { entry, body: item });
        }
        VariantArrayObjectValues10_1::PropertySets(values)
    };
    reader.read_bytes(body.position())?;
    Ok((version, values))
}
