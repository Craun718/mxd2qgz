//! ArcMap 10.1 地理处理消息与环境。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub const GP_MESSAGES_CLASS_ID: [u8; 16] = [
    0x7c, 0x95, 0x59, 0x6d, 0xd2, 0xea, 0x1b, 0x49, 0x96, 0x3c, 0x2c, 0x41, 0xfe, 0xb7, 0x9c, 0x2f,
];

pub const GP_MESSAGE_CLASS_ID: [u8; 16] = [
    0xd3, 0xb2, 0x0b, 0xfd, 0x4e, 0x6c, 0xaf, 0x43, 0xb0, 0x84, 0xa8, 0x06, 0xa6, 0xc8, 0xe6, 0x6e,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpMessages10_1 {
    pub version: i16,
    pub legacy_long: Option<i32>,
    pub raw_count: i32,
    pub messages: Vec<RuleSlot10_1<GpMessageEntry10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpMessageEntry10_1 {
    Message(GpMessage10_1),
    List(GpMessages10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpMessage10_1 {
    pub version: i16,
    pub raw_type: i32,
    pub code: i32,
    pub description: String,
}

pub const GP_ENVIRONMENT_CLASS_ID: [u8; 16] = [
    0x8b, 0x76, 0x22, 0xa4, 0x61, 0x99, 0xc5, 0x47, 0xb4, 0x2b, 0xd6, 0xcc, 0x69, 0xa8, 0x05, 0xc9,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpEnvironment10_1 {
    pub version: u16,
    pub names: [String; 2],
    pub value: RuleSlot10_1<GpCodedValueBody10_1>,
    pub domain: RuleSlot10_1<GpTopoDomain10_1>,
    pub legacy_string: Option<String>,
    pub v2_string: Option<String>,
    pub v4_name: Option<BookmarkNameEntry10_1>,
    pub v5_long: Option<i32>,
    pub v6_guid: Option<[u8; 16]>,
    pub raw_string_count: Option<i32>,
    pub strings: Vec<String>,
    pub v7_string: Option<String>,
    pub v8_short: Option<i16>,
}

pub const GP_ENVIRONMENT_MANAGER_CLASS_ID: [u8; 16] = [
    0x97, 0x2b, 0xaf, 0x2a, 0x81, 0x83, 0x9b, 0x46, 0xa2, 0xa7, 0xfb, 0xd1, 0x9a, 0xe4, 0x36, 0x88,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpEnvironmentManager10_1 {
    pub version: u16,
    pub v2_shorts: Option<[i16; 4]>,
    pub v3_short: Option<i16>,
    pub environments: (i32, Vec<BookmarkNameEntry10_1>),
    pub additional_environments: Option<(i32, Vec<BookmarkNameEntry10_1>)>,
    pub v5_long: Option<u32>,
    pub v6_strings: Option<[String; 2]>,
    pub v7_shorts: Option<[i16; 2]>,
    pub legacy_v7_short: Option<i16>,
    pub v7_long: Option<i32>,
    pub v9_short: Option<i16>,
}

pub(super) fn read_gp_messages_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<GpMessages10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == GP_MESSAGES_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_MESSAGES_CLASS_ID,
            ..
        } => Some(Box::new(read_gp_messages_body_10_1(
            reader, max_bytes, table, 0,
        )?)),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IGPMessages 槽中的类尚未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_gp_messages_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<GpMessages10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPMessages 嵌套层数超限",
        ));
    }
    let version = read_gp_name_version(reader, 3, "GPMessages")?;
    let legacy_long = (version <= 2)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let raw_count = reader.read_u32_le()? as i32;
    let count = raw_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 16 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPMessages 条目数量超限",
        ));
    }
    let mut messages = Vec::new();
    for _ in 0..count {
        let entry = read_object_entry_10_1(reader, table)?;
        let body = match entry {
            ObjectEntry10_1::Null => None,
            ObjectEntry10_1::BackReference { class_id, key }
                if matches!(
                    table.registered_class(key).unwrap_or(class_id),
                    GP_MESSAGE_CLASS_ID | GP_MESSAGES_CLASS_ID
                ) =>
            {
                None
            }
            ObjectEntry10_1::NewObject {
                class_id: GP_MESSAGE_CLASS_ID,
                ..
            } => Some(Box::new(GpMessageEntry10_1::Message(GpMessage10_1 {
                version: read_gp_name_version(reader, 3, "GPMessage")?,
                raw_type: reader.read_u32_le()? as i32,
                code: reader.read_u32_le()? as i32,
                description: read_bstr_string_10_1(reader, max_bytes)?,
            }))),
            ObjectEntry10_1::NewObject {
                class_id: GP_MESSAGES_CLASS_ID,
                ..
            } => Some(Box::new(GpMessageEntry10_1::List(
                read_gp_messages_body_10_1(reader, max_bytes, table, depth + 1)?,
            ))),
            _ => {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "IGPMessage 槽中的类尚未支持",
                ));
            }
        };
        messages.push(RuleSlot10_1 { entry, body });
    }
    Ok(GpMessages10_1 {
        version,
        legacy_long,
        raw_count,
        messages,
    })
}

pub(super) fn read_gp_environment_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<GpEnvironment10_1> {
    let version = reader.read_u16_le()?;
    if version > 8 || depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPEnvironment 版本或嵌套层数超限",
        ));
    }
    let names = [
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
    ];
    let value = read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?;
    let domain = read_gp_topo_domain_slot_10_1(reader, max_bytes, table, depth + 1)?;
    let legacy_string = (version < 3)
        .then(|| read_bstr_string_10_1(reader, max_bytes))
        .transpose()?;
    let v2_string = (version >= 2)
        .then(|| read_bstr_string_10_1(reader, max_bytes))
        .transpose()?;
    let v4_name = (version >= 4)
        .then(|| read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1))
        .transpose()?;
    let v5_long = (version >= 5)
        .then(|| reader.read_u32_le().map(|v| v as i32))
        .transpose()?;
    let mut strings = Vec::new();
    let (v6_guid, raw_string_count) = if version >= 6 {
        let guid = reader.read_bytes(16)?.try_into().unwrap();
        let count = reader.read_u32_le()? as i32;
        if count.max(0) as usize > reader.remaining().min(max_bytes) / 4 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "GPEnvironment 字符串数量超限",
            ));
        }
        for _ in 0..count {
            strings.push(read_bstr_string_10_1(reader, max_bytes)?);
        }
        (Some(guid), Some(count))
    } else {
        (None, None)
    };
    Ok(GpEnvironment10_1 {
        version,
        names,
        value,
        domain,
        legacy_string,
        v2_string,
        v4_name,
        v5_long,
        v6_guid,
        raw_string_count,
        strings,
        v7_string: (version >= 7)
            .then(|| read_bstr_string_10_1(reader, max_bytes))
            .transpose()?,
        v8_short: (version >= 8)
            .then(|| reader.read_u16_le().map(|v| v as i16))
            .transpose()?,
    })
}

fn read_gp_environment_list_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<(i32, Vec<BookmarkNameEntry10_1>)> {
    let raw_count = reader.read_u32_le()? as i32;
    let count = raw_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 16 {
        return Err(io::Error::new(ErrorKind::InvalidData, "环境对象数量超限"));
    }
    let mut entries = Vec::new();
    for _ in 0..count {
        entries.push(read_bookmark_unknown_slot_10_1(
            reader, max_bytes, table, depth,
        )?);
    }
    Ok((raw_count, entries))
}

pub(super) fn read_gp_environment_manager_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpEnvironmentManager10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id)
                == GP_ENVIRONMENT_MANAGER_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_ENVIRONMENT_MANAGER_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 9 || depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPEnvironmentManager 版本或嵌套层数超限",
                ));
            }
            Some(Box::new(GpEnvironmentManager10_1 {
                version,
                v2_shorts: (version >= 2)
                    .then(|| -> io::Result<_> {
                        Ok([
                            reader.read_u16_le()? as i16,
                            reader.read_u16_le()? as i16,
                            reader.read_u16_le()? as i16,
                            reader.read_u16_le()? as i16,
                        ])
                    })
                    .transpose()?,
                v3_short: (version >= 3)
                    .then(|| reader.read_u16_le().map(|value| value as i16))
                    .transpose()?,
                environments: read_gp_environment_list_10_1(reader, max_bytes, table, depth + 1)?,
                additional_environments: (version >= 4)
                    .then(|| read_gp_environment_list_10_1(reader, max_bytes, table, depth + 1))
                    .transpose()?,
                v5_long: (version >= 5).then(|| reader.read_u32_le()).transpose()?,
                v6_strings: (version >= 6)
                    .then(|| -> io::Result<_> {
                        Ok([
                            read_bstr_string_10_1(reader, max_bytes)?,
                            read_bstr_string_10_1(reader, max_bytes)?,
                        ])
                    })
                    .transpose()?,
                v7_shorts: (version >= 7)
                    .then(|| -> io::Result<_> {
                        Ok([reader.read_u16_le()? as i16, reader.read_u16_le()? as i16])
                    })
                    .transpose()?,
                legacy_v7_short: (version == 7)
                    .then(|| reader.read_u16_le().map(|value| value as i16))
                    .transpose()?,
                v7_long: (version >= 7)
                    .then(|| reader.read_u32_le().map(|value| value as i32))
                    .transpose()?,
                v9_short: (version >= 9)
                    .then(|| reader.read_u16_le().map(|value| value as i16))
                    .transpose()?,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IGPEnvironmentManager 槽中的类尚未支持",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}
