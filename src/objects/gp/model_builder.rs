//! ArcMap 10.1 模型变量、参数与进程。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::string_array::{StringArraySlot10_1, read_string_array_slot_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub const MD_VARIABLE_CLASS_ID: [u8; 16] = [
    0x87, 0xf3, 0x65, 0x3a, 0x32, 0x1e, 0x2e, 0x45, 0x92, 0x01, 0xa3, 0xd1, 0x04, 0x86, 0x8d, 0x06,
];

#[derive(Debug, Clone, PartialEq)]
pub struct MdVariable10_1 {
    pub base_long: i32,
    pub name: String,
    pub base_flags: [i16; 3],
    pub messages: Option<RuleSlot10_1<GpMessages10_1>>,
    pub base_v3_short: Option<i16>,
    pub value: RuleSlot10_1<GpCodedValueBody10_1>,
    pub value_name: BookmarkNameEntry10_1,
    pub v2_short: Option<i16>,
    pub v3_short: Option<i16>,
    pub compatibility: Option<i32>,
    pub v4_long: Option<i32>,
    pub values: Option<(i32, Vec<RuleSlot10_1<GpCodedValueBody10_1>>)>,
    pub variable: Option<RuleSlot10_1<GpCodedValueBody10_1>>,
    pub v6_long: Option<i32>,
    pub layer: Option<RuleSlot10_1<crate::layers::layer_list::LayerBodyPrefix10_1>>,
    pub v9_short: Option<i16>,
    pub indices: Option<crate::layers::raster_dataset_name::RasterLongArraySlot10_1>,
    pub v10_string: Option<String>,
}

pub const MD_PARAMETER_CLASS_ID: [u8; 16] = [
    0x49, 0x74, 0xbf, 0x9a, 0xef, 0x72, 0x12, 0x4f, 0xa5, 0x47, 0x5e, 0xda, 0x61, 0x61, 0xb5, 0x2d,
];

#[derive(Debug, Clone, PartialEq)]
pub struct MdParameter10_1 {
    pub version: i16,
    pub base_version: i16,
    pub names: [String; 2],
    /// IGPParameter.Direction 原始枚举值，0 为输入，1 为输出。
    pub first_long: i32,
    pub data_type: BookmarkNameEntry10_1,
    /// IGPParameter.ParameterType 原始枚举值。
    pub second_long: i32,
    pub raw_dependency_count: i32,
    pub dependencies: Vec<String>,
    pub domain: RuleSlot10_1<GpTopoDomain10_1>,
    pub raw_short: i16,
    pub value: RuleSlot10_1<GpCodedValueBody10_1>,
    pub guid: [u8; 16],
    pub description: String,
    pub v2_long: Option<i32>,
    pub v3_short: Option<i16>,
    pub v4_short: Option<i16>,
    pub v5_string: Option<String>,
    pub choice_list: Option<RuleSlot10_1<i16>>,
    pub v6_short: Option<i16>,
    pub schema: Option<RuleSlot10_1<GpParameterSchema10_1>>,
    pub trailing_byte: u8,
}

pub const MD_PROCESS_CLASS_ID: [u8; 16] = [
    0x8c, 0x67, 0xda, 0x3a, 0x4d, 0x03, 0x7c, 0x49, 0xb8, 0x93, 0x7e, 0xd9, 0xe4, 0x0c, 0xa9, 0xd0,
];

#[derive(Debug, Clone, PartialEq)]
pub struct MdProcess10_1 {
    pub version: i16,
    pub base_version: i16,
    pub base_long: i32,
    pub base_name: String,
    pub base_shorts: [i16; 3],
    pub messages: Option<RuleSlot10_1<GpMessages10_1>>,
    pub base_v3_short: Option<i16>,
    pub tool_name: BookmarkNameEntry10_1,
    pub raw_parameter_count: i32,
    pub parameters: Vec<RuleSlot10_1<MdParameter10_1>>,
    pub environment: Option<RuleSlot10_1<GpEnvironmentManager10_1>>,
    pub raw_value_count: Option<i32>,
    pub values: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
}

pub(super) fn read_md_variable_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<GpCodedValueBody10_1> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let body = read_md_variable_body(&mut trial, max_bytes, &mut staged, depth)?;
    *reader = trial;
    *table = staged;
    Ok(body)
}

fn read_md_variable_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<GpCodedValueBody10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "MdVariable 嵌套层数超限",
        ));
    }
    let version = read_gp_name_version(reader, 10, "MdVariable")?;
    let base_version = read_gp_name_version(reader, 3, "MdVariable 内联体")?;
    let base_long = reader.read_u32_le()? as i32;
    let name = read_bstr_string_10_1(reader, max_bytes)?;
    let base_flags = [
        reader.read_u16_le()? as i16,
        reader.read_u16_le()? as i16,
        reader.read_u16_le()? as i16,
    ];
    let messages = (base_version >= 2)
        .then(|| read_gp_messages_slot_10_1(reader, max_bytes, table))
        .transpose()?;
    let base_v3_short = (base_version >= 3)
        .then(|| reader.read_u16_le().map(|v| v as i16))
        .transpose()?;
    let base_short = reader.read_u16_le()?;
    let value = read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?;
    let value_name = read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1)?;
    let v2_short = (version >= 2)
        .then(|| reader.read_u16_le().map(|v| v as i16))
        .transpose()?;
    let v3_short = (version >= 3)
        .then(|| reader.read_u16_le().map(|v| v as i16))
        .transpose()?;
    let compatibility = match version {
        4..=6 => Some(i32::from(reader.read_u16_le()? as i16)),
        7.. => Some(reader.read_u32_le()? as i32),
        _ => None,
    };
    let v4_long = (version >= 4)
        .then(|| reader.read_u32_le().map(|v| v as i32))
        .transpose()?;
    let values = (version >= 4)
        .then(|| read_gp_coded_value_list(reader, max_bytes, table, depth + 1))
        .transpose()?;
    let variable = (version >= 5)
        .then(|| {
            let entry = read_object_entry_10_1(reader, table)?;
            let supported = match entry {
                ObjectEntry10_1::Null => true,
                ObjectEntry10_1::NewObject { class_id, .. } => class_id == MD_VARIABLE_CLASS_ID,
                ObjectEntry10_1::BackReference { key, .. } => {
                    table.registered_class(key) == Some(MD_VARIABLE_CLASS_ID)
                }
            };
            if !supported {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "MdVariable 的 IGPVariable 类尚未支持",
                ));
            }
            read_gp_coded_value_entry(reader, max_bytes, table, depth + 1, entry)
        })
        .transpose()?;
    let v6_long = (version >= 6)
        .then(|| reader.read_u32_le().map(|v| v as i32))
        .transpose()?;
    let layer = (version >= 8)
        .then(|| read_md_variable_layer(reader, max_bytes, table))
        .transpose()?;
    let v9_short = (version >= 9)
        .then(|| reader.read_u16_le().map(|v| v as i16))
        .transpose()?;
    let indices = (version >= 9)
        .then(|| crate::layers::raster_dataset_name::read_long_array_slot(reader, max_bytes, table))
        .transpose()?;
    let v10_string = (version >= 10)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;
    Ok(GpCodedValueBody10_1 {
        version: version as u16,
        base_version: base_version as u16,
        base_short,
        value: GpCodedValue10_1::MdVariable(Box::new(MdVariable10_1 {
            base_long,
            name,
            base_flags,
            messages,
            base_v3_short,
            value,
            value_name,
            v2_short,
            v3_short,
            compatibility,
            v4_long,
            values,
            variable,
            v6_long,
            layer,
            v9_short,
            indices,
            v10_string,
        })),
    })
}

pub(super) fn read_md_variable_layer(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<crate::layers::layer_list::LayerBodyPrefix10_1>> {
    let size = reader.read_u32_le()?;
    let sync = reader.read_u32_le()?;
    let size = if sync == 0 { size } else { sync } as usize;
    let mut region = reader.read_region(size)?;
    let entry = if size == 0 {
        ObjectEntry10_1::Null
    } else {
        read_object_entry_10_1(&mut region, table)?
    };
    let body = match entry {
        ObjectEntry10_1::NewObject { class_id, .. } => Some(Box::new(
            crate::layers::layer_list::read_complete_bounded_layer_body_10_1(
                &mut region,
                class_id,
                max_bytes,
                table,
            )?,
        )),
        _ => None,
    };
    if region.remaining() != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "MdVariable 图层体未读到 ExtraSafe 边界",
        ));
    }
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_md_parameter_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<MdParameter10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::BackReference { key, .. }
            if table.registered_class(key) == Some(MD_PARAMETER_CLASS_ID) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: MD_PARAMETER_CLASS_ID,
            ..
        } => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "MdParameter 嵌套层数超限",
                ));
            }
            let version = read_gp_name_version(reader, 1, "MdParameter")?;
            let base_version = read_gp_name_version(reader, 7, "GPParameterBase")?;
            let names = [
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
            ];
            let first_long = reader.read_u32_le()? as i32;
            let data_type = read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1)?;
            let second_long = reader.read_u32_le()? as i32;
            let raw_dependency_count = reader.read_u32_le()? as i32;
            if raw_dependency_count.max(0) as usize > reader.remaining().min(max_bytes) / 4 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPParameterBase 依赖数量超限",
                ));
            }
            let mut dependencies = Vec::new();
            for _ in 0..raw_dependency_count {
                dependencies.push(read_bstr_string_10_1(reader, max_bytes)?);
            }
            let domain = read_gp_topo_domain_slot_10_1(reader, max_bytes, table, depth + 1)?;
            let raw_short = reader.read_u16_le()? as i16;
            let value = read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?;
            let guid = reader.read_bytes(16)?.try_into().unwrap();
            let description = read_bstr_string_10_1(reader, max_bytes)?;
            let v2_long = (base_version >= 2)
                .then(|| reader.read_u32_le().map(|v| v as i32))
                .transpose()?;
            let v3_short = (base_version >= 3)
                .then(|| reader.read_u16_le().map(|v| v as i16))
                .transpose()?;
            let v4_short = (base_version >= 4)
                .then(|| reader.read_u16_le().map(|v| v as i16))
                .transpose()?;
            let v5_string = (base_version >= 5)
                .then(|| read_bstr_string_10_1(reader, max_bytes))
                .transpose()?;
            let choice_list = (base_version >= 5)
                .then(|| read_gp_parameter_choice_list_10_1(reader, table))
                .transpose()?;
            let v6_short = (base_version >= 6)
                .then(|| reader.read_u16_le().map(|v| v as i16))
                .transpose()?;
            let schema = (base_version >= 7)
                .then(|| read_gp_parameter_schema_slot_10_1(reader, max_bytes, table, depth + 1))
                .transpose()?;
            Some(Box::new(MdParameter10_1 {
                version,
                base_version,
                names,
                first_long,
                data_type,
                second_long,
                raw_dependency_count,
                dependencies,
                domain,
                raw_short,
                value,
                guid,
                description,
                v2_long,
                v3_short,
                v4_short,
                v5_string,
                choice_list,
                v6_short,
                schema,
                trailing_byte: reader.read_bytes(1)?[0],
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IMdParameter 槽中的类尚未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_md_process_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<MdProcess10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "MdProcess 嵌套层数超限",
        ));
    }
    let version = read_gp_name_version(reader, 4, "MdProcess")?;
    let base_version = read_gp_name_version(reader, 3, "MdProcess 基类")?;
    let base_long = reader.read_u32_le()? as i32;
    let base_name = read_bstr_string_10_1(reader, max_bytes)?;
    let base_shorts = [
        reader.read_u16_le()? as i16,
        reader.read_u16_le()? as i16,
        reader.read_u16_le()? as i16,
    ];
    let messages = (base_version >= 2)
        .then(|| read_gp_messages_slot_10_1(reader, max_bytes, table))
        .transpose()?;
    let base_v3_short = (base_version >= 3)
        .then(|| reader.read_u16_le().map(|value| value as i16))
        .transpose()?;
    let tool_name = read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1)?;
    let raw_parameter_count = reader.read_u32_le()? as i32;
    if raw_parameter_count.max(0) as usize > reader.remaining().min(max_bytes) / 16 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "MdProcess 参数数量超限",
        ));
    }
    let mut parameters = Vec::new();
    for _ in 0..raw_parameter_count {
        parameters.push(read_md_parameter_slot_10_1(
            reader,
            max_bytes,
            table,
            depth + 1,
        )?);
    }
    let environment = (version >= 2)
        .then(|| read_gp_environment_manager_slot_10_1(reader, max_bytes, table, depth + 1))
        .transpose()?;
    let (raw_value_count, values) = match version {
        3 => (
            None,
            vec![read_gp_coded_value_slot(
                reader,
                max_bytes,
                table,
                depth + 1,
            )?],
        ),
        4 => {
            let (count, values) = read_gp_coded_value_list(reader, max_bytes, table, depth + 1)?;
            (Some(count), values)
        }
        _ => (None, Vec::new()),
    };
    Ok(MdProcess10_1 {
        version,
        base_version,
        base_long,
        base_name,
        base_shorts,
        messages,
        base_v3_short,
        tool_name,
        raw_parameter_count,
        parameters,
        environment,
        raw_value_count,
        values,
    })
}

/// MdObjects.dll 10.1.0.3035 的 MdModelName 类标识。
///
/// 主 QI `0x7a1364e0` 暴露 IName（`+0x10`）与 IMdModelName（`+0x14`）；
/// Load `0x7a136940` / Save `0x7a136ba0` 位于 `+0x18` 的 IPersistStream 视图。
pub const MD_MODEL_NAME_CLASS_ID: [u8; 16] = [
    0xcd, 0x95, 0x72, 0x00, 0xfd, 0x5a, 0x53, 0x4a, 0xb4, 0x02, 0xb0, 0x74, 0x86, 0x13, 0xa0, 0xa1,
];

/// MdModelName 版本化对象体（有符号 short 版本上限 3，含负值）。
///
/// 原生 Load 在 `0x7a133cb0` 创建独立 ObjectStream（`043731D0-…`）读取
/// 版本、元素计数及 `BF5ADCDD-…` 元素槽；v2 起从外层流读取两组等长
/// LONG 数组；v3 起从外层流读取 IStringArray。
#[derive(Debug, Clone, PartialEq)]
pub struct MdModelName10_1 {
    pub version: i16,
    pub raw_element_count: i32,
    pub elements: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    pub first_longs: Vec<i32>,
    pub second_longs: Vec<i32>,
    pub names: Option<StringArraySlot10_1>,
}

pub(super) fn read_md_model_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    outer_table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<MdModelName10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "MdModelName 嵌套层数超限",
        ));
    }
    let version = read_gp_name_version(reader, 3, "MdModelName")?;
    let raw_element_count = reader.read_u32_le()? as i32;
    let positive_count = if raw_element_count > 0 {
        raw_element_count as usize
    } else {
        0
    };
    let min_bytes_per_element = if version >= 2 { 24 } else { 16 };
    if positive_count > reader.remaining().min(max_bytes) / min_bytes_per_element {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "MdModelName 元素数量超限",
        ));
    }
    // Load 0x7a136965 经 0x7a133cb0 新建独立 ObjectStream 读取元素槽，
    // 不与外层流共享对象键表。
    let mut inner_table = RefTable10_1::new();
    let mut elements = Vec::with_capacity(positive_count);
    for _ in 0..positive_count {
        elements.push(read_gp_coded_value_slot(
            reader,
            max_bytes,
            &mut inner_table,
            depth + 1,
        )?);
    }
    let (first_longs, second_longs) = if version >= 2 {
        let mut first = Vec::with_capacity(positive_count);
        for _ in 0..positive_count {
            first.push(reader.read_u32_le()? as i32);
        }
        let mut second = Vec::with_capacity(positive_count);
        for _ in 0..positive_count {
            second.push(reader.read_u32_le()? as i32);
        }
        (first, second)
    } else {
        (Vec::new(), Vec::new())
    };
    let names = (version >= 3)
        .then(|| read_string_array_slot_10_1(reader, max_bytes, outer_table))
        .transpose()?;
    Ok(MdModelName10_1 {
        version,
        raw_element_count,
        elements,
        first_longs,
        second_longs,
        names,
    })
}
