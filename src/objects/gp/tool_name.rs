//! ArcMap 10.1 地理处理工具箱、工具与数据类型名称。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::uid::{UID_CLASS_ID, UidBody10_1, read_uid_body_10_1};
use crate::objects::workspace_name::{
    WORKSPACE_NAME_CLASS_ID, WorkspaceNamePrefix10_1, read_workspace_name_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub const GP_FUNCTION_NAME_CLASS_ID: [u8; 16] = [
    0x42, 0x2f, 0x33, 0x9a, 0x7f, 0x37, 0x13, 0x42, 0x95, 0x4b, 0xb6, 0x8c, 0xc8, 0xb9, 0xce, 0x46,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpNameBase10_1 {
    pub version: i16,
    pub strings: [String; 4],
    pub legacy_string: Option<String>,
    pub uid: Option<RuleSlot10_1<UidBody10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpFunctionName10_1 {
    pub version: i16,
    pub base: GpNameBase10_1,
    pub legacy_uid: Option<RuleSlot10_1<UidBody10_1>>,
    pub v3_fields: Option<(i32, String, i32)>,
    pub v4_value: Option<i32>,
}

/// ArcMap 10.1 GPGACore.dll `GPGAValueTableTypeName`（CLSID `{580FB2D2-6FD7-4C25-8266-204623CC2522}`）。
pub const GP_GA_VALUE_TABLE_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0xd2, 0xb2, 0x0f, 0x58, 0xd7, 0x6f, 0x25, 0x4c, 0x82, 0x66, 0x20, 0x46, 0x23, 0xcc, 0x25, 0x22,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpGaValueTableColumnType10_1 {
    pub data_type: BookmarkNameEntry10_1,
    pub name: String,
    pub raw_long: i32,
    pub uid: RuleSlot10_1<UidBody10_1>,
}

pub const GP_MULTI_VALUE_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0x70, 0x33, 0xde, 0x35, 0x8e, 0x67, 0xfb, 0x40, 0x9b, 0x7e, 0xff, 0xaf, 0x08, 0x22, 0x4b, 0x99,
];

pub const GP_DRAG_DROP_OBJECT_NAME_CLASS_ID: [u8; 16] = [
    0x3b, 0x61, 0x9a, 0xd7, 0xf6, 0x87, 0x26, 0x43, 0xa4, 0xcf, 0x64, 0x63, 0xcc, 0xec, 0x34, 0xca,
];

pub const GP_SERVER_TOOL_NAME_CLASS_ID: [u8; 16] = [
    0x96, 0x0b, 0xe0, 0x4f, 0xef, 0x9f, 0xaf, 0x41, 0x9e, 0xd6, 0x9c, 0xcd, 0x47, 0x00, 0x85, 0xd3,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpServerToolName10_1 {
    pub version: i16,
    pub strings: [String; 4],
    pub raw_long: i32,
    pub source: BookmarkNameEntry10_1,
    pub uid: RuleSlot10_1<UidBody10_1>,
    pub trailing_long: i32,
    pub connection_strings: [String; 5],
    pub trailing_short: i16,
    pub trailing_string: String,
}

pub const GP_SERVER_TOOLBOX_NAME_CLASS_ID: [u8; 16] = [
    0x91, 0x5e, 0xee, 0x8f, 0x87, 0xd6, 0xbf, 0x41, 0x85, 0x99, 0x6c, 0x9b, 0x36, 0x3e, 0x93, 0x4f,
];

pub const GP_PYTHON_TOOLBOX_NAME_CLASS_ID: [u8; 16] = [
    0x54, 0x59, 0x54, 0xfd, 0xe2, 0x8c, 0xe0, 0x4b, 0x87, 0x5b, 0x12, 0xe8, 0x4b, 0x80, 0xb2, 0x52,
];

pub const GP_TOOLBOX_NAME_CLASS_ID: [u8; 16] = [
    0xb2, 0xde, 0xf8, 0xfd, 0x91, 0xeb, 0x9d, 0x47, 0xa4, 0x10, 0x85, 0x4b, 0xa8, 0xef, 0x63, 0x49,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpToolboxName10_1 {
    pub version: i16,
    pub name: String,
    pub raw_kind: Option<i32>,
    pub legacy_path: Option<String>,
    pub workspace: RuleSlot10_1<WorkspaceNamePrefix10_1>,
}

pub const GP_TOOL_NAME_CLASS_ID: [u8; 16] = [
    0x82, 0x23, 0xe3, 0x17, 0x63, 0x8d, 0x38, 0x44, 0xbb, 0xaf, 0xd3, 0xc3, 0xa6, 0x69, 0x18, 0xb0,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpToolName10_1 {
    pub version: i16,
    pub strings: [String; 4],
    pub raw_long: i32,
    pub source: BookmarkNameEntry10_1,
    pub uid: RuleSlot10_1<UidBody10_1>,
    pub legacy_uids: Option<[RuleSlot10_1<UidBody10_1>; 2]>,
    pub trailing_long: i32,
    pub trailing_string: Option<String>,
}

pub const GP_IN_MEMORY_TOOLBOX_NAME_CLASS_ID: [u8; 16] = [
    0xe3, 0x6f, 0x1e, 0xda, 0xfa, 0x78, 0x60, 0x49, 0xa8, 0xf4, 0xe3, 0x12, 0x0d, 0xff, 0x9d, 0xfb,
];

pub const GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0xe6, 0x74, 0xaf, 0x49, 0x05, 0x6a, 0x74, 0x49, 0xbc, 0x0b, 0xd4, 0x4f, 0xe8, 0xc3, 0x5f, 0xdf,
];

#[derive(Debug, Clone, PartialEq)]
pub enum GpSaGeoDataTypeName10_1 {
    Domain(RuleSlot10_1<GpTopoDomain10_1>),
    LegacyMembers {
        raw_count: i32,
        members: Vec<BookmarkNameEntry10_1>,
    },
}

pub const GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0x15, 0x48, 0x4f, 0x6b, 0xb3, 0x00, 0x5f, 0x4b, 0xba, 0x22, 0xe7, 0x63, 0x95, 0x22, 0x73, 0xe5,
];

pub const GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0x84, 0x16, 0x9f, 0x40, 0x68, 0xa9, 0xed, 0x43, 0x9c, 0x7a, 0x74, 0x7b, 0x6e, 0x66, 0xca, 0xdd,
];

pub const GP_VALUE_TABLE_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0x5f, 0x1a, 0x52, 0x65, 0xa6, 0x7d, 0x93, 0x48, 0xae, 0x58, 0xf7, 0x0f, 0xd3, 0xcd, 0x1d, 0xee,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpValueTableColumnType10_1 {
    pub data_type: BookmarkNameEntry10_1,
    pub legacy_domain: Option<RuleSlot10_1<GpTopoDomain10_1>>,
    pub name: String,
    pub raw_long: i32,
    pub uid: Option<RuleSlot10_1<UidBody10_1>>,
}

pub const GP_DATA_TYPE_NAME_CLASS_ID: [u8; 16] = [
    0x2a, 0xb0, 0x0c, 0x96, 0xaf, 0x8c, 0x2b, 0x44, 0xac, 0xf7, 0x6b, 0x62, 0x56, 0xfc, 0x19, 0xf9,
];

#[derive(Debug, Clone, PartialEq)]
pub struct GpDataTypeName10_1 {
    pub version: i16,
    pub base_version: i16,
    pub strings: [String; 4],
    pub legacy_string: Option<String>,
    pub base_uid: Option<RuleSlot10_1<UidBody10_1>>,
    pub legacy_uid: Option<RuleSlot10_1<UidBody10_1>>,
}

pub(super) fn read_gp_uid_slot(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<UidBody10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::NewObject {
            class_id: UID_CLASS_ID,
            key,
        } => Some(Box::new(read_uid_body_10_1(reader, key)?)),
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == UID_CLASS_ID =>
        {
            None
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GP 对象的 IUID 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

fn read_gp_name_base_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<GpNameBase10_1> {
    let base_version = read_gp_name_version(reader, 3, "GPName")?;
    let strings = [
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
    ];
    let base_uid = (base_version >= 3)
        .then(|| read_gp_uid_slot(reader, table))
        .transpose()?;
    let legacy_string = (base_version < 2)
        .then(|| read_bstr_string_10_1(reader, max_bytes))
        .transpose()?;
    Ok(GpNameBase10_1 {
        version: base_version,
        strings,
        legacy_string,
        uid: base_uid,
    })
}

pub(super) fn read_gp_name_version(
    reader: &mut Reader<'_>,
    max: i16,
    class: &str,
) -> io::Result<i16> {
    let version = reader.read_u16_le()? as i16;
    if version > max {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{class} 版本 {version} 超出 10.1 上限"),
        ));
    }
    Ok(version)
}

pub(crate) fn read_gp_data_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<GpDataTypeName10_1> {
    let version = read_gp_name_version(reader, 2, "GPDataTypeName")?;
    let base = read_gp_name_base_10_1(reader, max_bytes, table)?;
    let legacy_uid = (version < 2)
        .then(|| read_gp_uid_slot(reader, table))
        .transpose()?;
    Ok(GpDataTypeName10_1 {
        version,
        base_version: base.version,
        strings: base.strings,
        legacy_string: base.legacy_string,
        base_uid: base.uid,
        legacy_uid,
    })
}

pub(crate) fn read_gp_function_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<GpFunctionName10_1> {
    let version = read_gp_name_version(reader, 4, "GPFunctionName")?;
    let base = read_gp_name_base_10_1(reader, max_bytes, table)?;
    let legacy_uid = (version < 2)
        .then(|| read_gp_uid_slot(reader, table))
        .transpose()?;
    let v3_fields = (version >= 3)
        .then(|| -> io::Result<_> {
            Ok((
                reader.read_u32_le()? as i32,
                read_bstr_string_10_1(reader, max_bytes)?,
                reader.read_u32_le()? as i32,
            ))
        })
        .transpose()?;
    let v4_value = (version >= 4)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    Ok(GpFunctionName10_1 {
        version,
        base,
        legacy_uid,
        v3_fields,
        v4_value,
    })
}

pub(crate) fn read_gp_value_table_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    let version = read_gp_name_version(reader, 3, "GPValueTableTypeName")?;
    let raw_column_count = reader.read_u32_le()? as i32;
    let count = raw_column_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 26
        || (count > 0 && name_depth >= MAX_BOOKMARK_NAME_NESTING)
    {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPValueTableTypeName 列数或嵌套层数超限",
        ));
    }
    let mut columns = Vec::new();
    for _ in 0..count {
        let data_type = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
        if !is_gp_data_type_name(&data_type) {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPValueTableTypeName 的列类型名称类未支持",
            ));
        }
        let legacy_domain = (version < 2)
            .then(|| read_gp_topo_domain_slot_10_1(reader, max_bytes, table, name_depth + 1))
            .transpose()?;
        let name = read_string_10_1(reader, max_bytes)?;
        let raw_long = reader.read_u32_le()? as i32;
        let uid = (version > 2)
            .then(|| read_gp_uid_slot(reader, table))
            .transpose()?;
        columns.push(GpValueTableColumnType10_1 {
            data_type,
            legacy_domain,
            name,
            raw_long,
            uid,
        });
    }
    Ok(BookmarkNameEntry10_1::GpValueTableTypeName {
        version,
        raw_column_count,
        columns,
    })
}

pub(crate) fn read_gp_ga_value_table_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    // GPGACore.dll 10.1 Load 0x74254d40 / Save 0x74254f00：版本 short（上限 1）、
    // 列计数 LONG，正数逐列读 IGPDataTypeName、AfCore 字符串、LONG 和 IUID。
    let version = read_gp_name_version(reader, 1, "GPGAValueTableTypeName")?;
    let raw_column_count = reader.read_u32_le()? as i32;
    let count = raw_column_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 36
        || (count > 0 && name_depth >= MAX_BOOKMARK_NAME_NESTING)
    {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPGAValueTableTypeName 列数或嵌套层数超限",
        ));
    }
    let mut columns = Vec::new();
    for _ in 0..count {
        let data_type = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
        if !is_gp_data_type_name(&data_type) {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPGAValueTableTypeName 的列类型名称类未支持",
            ));
        }
        let name = read_string_10_1(reader, max_bytes)?;
        let raw_long = reader.read_u32_le()? as i32;
        let uid = read_gp_uid_slot(reader, table)?;
        columns.push(GpGaValueTableColumnType10_1 {
            data_type,
            name,
            raw_long,
            uid,
        });
    }
    Ok(BookmarkNameEntry10_1::GpGaValueTableTypeName {
        version,
        raw_column_count,
        columns,
    })
}

pub(crate) fn read_gp_multi_value_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    if name_depth == MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPMultiValueTypeName 嵌套层数超限",
        ));
    }
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("GPMultiValueTypeName 版本 {version} 超出 10.1 上限"),
        ));
    }
    let element_type = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
    if !matches!(
        element_type,
        BookmarkNameEntry10_1::Null
            | BookmarkNameEntry10_1::GpDataTypeName(_)
            | BookmarkNameEntry10_1::GpFunctionName(_)
            | BookmarkNameEntry10_1::GpSaTopoFeaturesTypeName(_)
            | BookmarkNameEntry10_1::GpMultiValueTypeName { .. }
            | BookmarkNameEntry10_1::GpCompositeDataTypeName { .. }
            | BookmarkNameEntry10_1::GpGraphDataTableTypeName { .. }
            | BookmarkNameEntry10_1::GpSaGeoDataTypeName { .. }
            | BookmarkNameEntry10_1::GpValueTableTypeName { .. }
            | BookmarkNameEntry10_1::GpGaValueTableTypeName { .. }
            | BookmarkNameEntry10_1::BackReference {
                class_id: GP_DATA_TYPE_NAME_CLASS_ID
                    | GP_MULTI_VALUE_TYPE_NAME_CLASS_ID
                    | GP_COMPOSITE_DATA_TYPE_NAME_CLASS_ID
                    | GP_GRAPH_DATA_TABLE_TYPE_NAME_CLASS_ID
                    | GP_SA_GEO_DATA_TYPE_NAME_CLASS_ID
                    | GP_VALUE_TABLE_TYPE_NAME_CLASS_ID
                    | GP_GA_VALUE_TABLE_TYPE_NAME_CLASS_ID
                    | GP_FUNCTION_NAME_CLASS_ID
                    | GP_SA_TOPO_FEATURES_TYPE_NAME_CLASS_ID,
                ..
            }
    ) {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "GPMultiValueTypeName 的 IGPName 类未支持",
        ));
    }
    Ok(BookmarkNameEntry10_1::GpMultiValueTypeName {
        version,
        element_type: Box::new(element_type),
    })
}

pub(crate) fn read_gp_graph_data_table_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<BookmarkNameEntry10_1> {
    Ok(BookmarkNameEntry10_1::GpGraphDataTableTypeName {
        version: read_gp_name_version(reader, 1, "GPGraphDataTableTypeName")?,
        strings: [
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
        ],
        type_uid: read_gp_uid_slot(reader, table)?,
    })
}

pub(crate) fn read_gp_composite_data_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    // 原生只读取版本字段，未据此分支。
    let version = reader.read_u16_le()? as i16;
    let raw_member_count = reader.read_u32_le()? as i32;
    let count = raw_member_count.max(0) as usize;
    if count > reader.remaining().min(max_bytes) / 16
        || (count > 0 && name_depth >= MAX_BOOKMARK_NAME_NESTING)
    {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPCompositeDataTypeName 成员数或嵌套层数超限",
        ));
    }
    let mut members = Vec::new();
    for _ in 0..count {
        let member = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
        if !is_gp_data_type_name(&member) {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPCompositeDataTypeName 的成员类型名称类未支持",
            ));
        }
        members.push(member);
    }
    Ok(BookmarkNameEntry10_1::GpCompositeDataTypeName {
        version,
        raw_member_count,
        members,
    })
}

pub(crate) fn read_gp_sa_geo_data_type_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    let version = read_gp_name_version(reader, 2, "GPSAGeoDataTypeName")?;
    if name_depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPSAGeoDataTypeName 嵌套层数超限",
        ));
    }
    let body = if version == 2 {
        let offset = reader.position();
        use crate::storage::object_stream::{ObjectHeader, read_header_10_1};

        let supported = match read_header_10_1(&mut reader.clone())? {
            ObjectHeader::Null => true,
            ObjectHeader::Object { class_id, key } => {
                table.registered_class(key).unwrap_or(class_id) == GP_SA_GEO_DATA_DOMAIN_CLASS_ID
            }
        };
        if !supported {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!("IGPSAGeoDataDomain 槽 offset 0x{offset:x}: 类未支持"),
            ));
        }
        GpSaGeoDataTypeName10_1::Domain(read_gp_topo_domain_slot_10_1(
            reader,
            max_bytes,
            table,
            name_depth + 1,
        )?)
    } else {
        let raw_count = reader.read_u32_le()? as i32;
        let count = raw_count.max(0) as usize;
        if count > reader.remaining().min(max_bytes) / 16 {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "GPSAGeoDataTypeName 成员数超限",
            ));
        }
        let mut members = Vec::new();
        for _ in 0..count {
            let member = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
            if !is_gp_data_type_name(&member) {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "GPSAGeoDataTypeName 的旧成员类型名称类未支持",
                ));
            }
            members.push(member);
        }
        GpSaGeoDataTypeName10_1::LegacyMembers { raw_count, members }
    };
    Ok(BookmarkNameEntry10_1::GpSaGeoDataTypeName {
        version,
        body: Box::new(body),
    })
}

fn read_gp_toolbox_workspace_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<WorkspaceNamePrefix10_1>> {
    let offset = reader.position();
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == WORKSPACE_NAME_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: WORKSPACE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_workspace_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = &body.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "工具箱 IWorkspaceName 槽 offset 0x{offset:x}: 对象体未读完（{stop:?}）"
                    ),
                ));
            }
            Some(Box::new(body))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!("工具箱 IWorkspaceName 槽 offset 0x{offset:x}: 类未支持"),
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(crate) fn read_gp_drag_drop_object_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<(i16, Box<BookmarkNameEntry10_1>)> {
    if name_depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPDragDropObjectName 嵌套层数超限",
        ));
    }
    let version = read_gp_name_version(reader, 1, "GPDragDropObjectName")?;
    let source = read_bookmark_unknown_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
    Ok((version, Box::new(source)))
}

pub(crate) fn read_gp_server_toolbox_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    let version = read_gp_name_version(reader, 3, "GPServerToolboxName")?;
    let name = read_bstr_string_10_1(reader, max_bytes)?;
    // 保留流中的连接文本，读取结构时不解释凭据字段。
    let connection_strings = if version >= 2 {
        Some([
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
        ])
    } else {
        None
    };
    Ok(BookmarkNameEntry10_1::GpServerToolboxName {
        version,
        name,
        connection_strings,
    })
}

pub(crate) fn read_gp_python_toolbox_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<BookmarkNameEntry10_1> {
    Ok(BookmarkNameEntry10_1::GpPythonToolboxName {
        version: read_gp_name_version(reader, 1, "GPPythonToolboxName")?,
        name: read_bstr_string_10_1(reader, max_bytes)?,
        workspace: read_gp_toolbox_workspace_slot_10_1(reader, max_bytes, table)?,
    })
}

pub(crate) fn read_gp_in_memory_toolbox_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<(i16, String)> {
    let version = read_gp_name_version(reader, 1, "GPInMemoryToolboxName")?;
    let name = read_bstr_string_10_1(reader, max_bytes)?;
    Ok((version, name))
}

pub(crate) fn read_gp_toolbox_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<GpToolboxName10_1> {
    let version = read_gp_name_version(reader, 3, "GPToolboxName")?;
    Ok(GpToolboxName10_1 {
        version,
        name: read_bstr_string_10_1(reader, max_bytes)?,
        raw_kind: (version >= 2)
            .then(|| reader.read_u32_le().map(|value| value as i32))
            .transpose()?,
        legacy_path: (version < 3)
            .then(|| read_bstr_string_10_1(reader, max_bytes))
            .transpose()?,
        workspace: read_gp_toolbox_workspace_slot_10_1(reader, max_bytes, table)?,
    })
}

pub(crate) fn read_gp_server_tool_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<Box<GpServerToolName10_1>> {
    if name_depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPServerToolName 嵌套层数超限",
        ));
    }
    Ok(Box::new(GpServerToolName10_1 {
        version: read_gp_name_version(reader, 2, "GPServerToolName")?,
        strings: [
            read_bstr_string_10_1(reader, max_bytes)?,
            read_bstr_string_10_1(reader, max_bytes)?,
            read_bstr_string_10_1(reader, max_bytes)?,
            read_bstr_string_10_1(reader, max_bytes)?,
        ],
        raw_long: reader.read_u32_le()? as i32,
        source: read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?,
        uid: read_gp_uid_slot(reader, table)?,
        trailing_long: reader.read_u32_le()? as i32,
        // 保留流中的连接文本，读取结构时不解释凭据字段。
        connection_strings: [
            read_bstr_string_10_1(reader, max_bytes)?,
            read_bstr_string_10_1(reader, max_bytes)?,
            read_bstr_string_10_1(reader, max_bytes)?,
            read_bstr_string_10_1(reader, max_bytes)?,
            read_bstr_string_10_1(reader, max_bytes)?,
        ],
        trailing_short: reader.read_u16_le()? as i16,
        trailing_string: read_bstr_string_10_1(reader, max_bytes)?,
    }))
}

pub(crate) fn read_gp_tool_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<Box<GpToolName10_1>> {
    if name_depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPToolName 嵌套层数超限",
        ));
    }
    let version = read_gp_name_version(reader, 3, "GPToolName")?;
    let strings = [
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
    ];
    let raw_long = reader.read_u32_le()? as i32;
    let source = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
    let uid = read_gp_uid_slot(reader, table)?;
    let legacy_uids = if version < 2 {
        Some([
            read_gp_uid_slot(reader, table)?,
            read_gp_uid_slot(reader, table)?,
        ])
    } else {
        None
    };
    let trailing_long = reader.read_u32_le()? as i32;
    let trailing_string = (version >= 3)
        .then(|| read_string_10_1(reader, max_bytes))
        .transpose()?;
    Ok(Box::new(GpToolName10_1 {
        version,
        strings,
        raw_long,
        source,
        uid,
        legacy_uids,
        trailing_long,
        trailing_string,
    }))
}
