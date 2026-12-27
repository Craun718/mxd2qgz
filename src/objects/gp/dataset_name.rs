//! ArcMap 10.1 定位器、文件和服务等名称对象。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::layers::raster_dataset_name::RasterDatasetWorkspaceSlot10_1;
use crate::layers::scene_layer_properties::read_surface_workspace_name_10_1;
use crate::objects::envelope::{ENVELOPE_CLASS_ID, Envelope10_1, read_envelope_10_1};
use crate::objects::property_set::{
    PropertyValueObjectStream10_1, read_padded_variant_object_stream_10_1,
};
use crate::storage::class_id_hex;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub const LOCATOR_NAME_CLASS_ID: [u8; 16] = [
    0x64, 0xfe, 0x4f, 0xc2, 0xbe, 0x88, 0xd3, 0x11, 0x9f, 0x66, 0x00, 0xc0, 0x4f, 0x6b, 0xdf, 0x06,
];

pub const LOCATOR_WORKSPACE_NAME_CLASS_ID: [u8; 16] = [
    0xf0, 0xca, 0x85, 0x96, 0x13, 0xbf, 0x83, 0x42, 0xb3, 0x88, 0xa5, 0x73, 0x03, 0x52, 0xc7, 0x78,
];

pub const SHORTCUT_NAME_CLASS_ID: [u8; 16] = [
    0xe4, 0x09, 0xeb, 0x3b, 0x41, 0x39, 0x07, 0x4a, 0x9d, 0x1a, 0xec, 0x2b, 0x43, 0xba, 0x7d, 0x50,
];

pub const SCHEMATIC_WORKSPACE_NAME_CLASS_ID: [u8; 16] = [
    0x72, 0xe4, 0x54, 0xaf, 0x8a, 0x0a, 0xda, 0x4c, 0xa9, 0xed, 0xb3, 0x50, 0xa0, 0xba, 0x9e, 0xbb,
];

pub const FILE_NAME_CLASS_ID: [u8; 16] = [
    0xdf, 0x75, 0xda, 0x53, 0x1a, 0xd0, 0xd2, 0x11, 0x9f, 0x27, 0x00, 0xc0, 0x4f, 0x6b, 0xc6, 0x9e,
];

pub const IMS_SERVICE_NAME_CLASS_ID: [u8; 16] = [
    0xe8, 0x3d, 0x0f, 0x63, 0x13, 0xe2, 0x5e, 0x4a, 0xac, 0x01, 0x2b, 0xd5, 0xbc, 0xd6, 0x46, 0xb6,
];

pub const IMS_METADATA_SERVICE_NAME_CLASS_ID: [u8; 16] = [
    0xe3, 0xfc, 0xb6, 0xd2, 0x56, 0x3f, 0x8b, 0x47, 0x81, 0x25, 0x17, 0x7b, 0x33, 0x73, 0xa6, 0x34,
];

#[derive(Debug, Clone, PartialEq)]
pub struct ImsServiceName10_1 {
    pub version: i16,
    pub strings: [String; 2],
    pub raw_long: i32,
    pub version_two_string: Option<String>,
    pub version_two_variant: Option<PropertyValueObjectStream10_1>,
    pub version_three_long: Option<i32>,
    pub version_four_short: Option<u16>,
    pub version_five_short: Option<u16>,
    pub version_six_long: Option<i32>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImsMetadataServiceName10_1 {
    pub version: i16,
    pub strings: [String; 2],
    pub raw_long: i32,
    pub version_two_string: Option<String>,
    pub version_two_variant: Option<PropertyValueObjectStream10_1>,
    pub version_three_long: Option<i32>,
    pub version_four_short: Option<u16>,
    pub version_five_short: Option<u16>,
    pub version_six_strings: Option<[String; 3]>,
    pub version_seven_obsolete_strings: Option<[String; 3]>,
    pub version_eight_strings: Option<[String; 3]>,
    pub version_nine_strings: Option<[String; 6]>,
    pub version_nine_shorts: Option<[u16; 2]>,
    pub version_nine_long: Option<i32>,
    pub version_ten_envelope: Option<RuleSlot10_1<Envelope10_1>>,
    pub version_eleven_flag: Option<u8>,
    pub version_twelve_long: Option<i32>,
    pub version_thirteen_string: Option<String>,
    pub version_fourteen_long: Option<i32>,
}

pub const REPRESENTATION_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0x22, 0xaa, 0x74, 0x4e, 0xb6, 0xa1, 0xd4, 0x47, 0x99, 0x14, 0x20, 0xf8, 0xc6, 0xc2, 0xb6, 0x99,
];

#[derive(Debug, Clone, PartialEq)]
pub struct RepresentationClassName10_1 {
    pub version: i16,
    pub strings: [String; 3],
    pub workspace: RasterDatasetWorkspaceSlot10_1,
}

pub(crate) fn read_representation_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RepresentationClassName10_1> {
    let class_name = "RepresentationClassName";
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{class_name} 版本 {version} 超出 10.1 上限"),
        ));
    }
    let strings = [
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
    ];
    let workspace = read_surface_workspace_name_10_1(reader, max_bytes, table, class_name)?;
    Ok(RepresentationClassName10_1 {
        version,
        strings,
        workspace,
    })
}

pub const LAS_DATASET_NAME_CLASS_ID: [u8; 16] = [
    0x94, 0xa9, 0x29, 0x20, 0xc0, 0x9b, 0x94, 0x40, 0xa1, 0xc7, 0xe5, 0x38, 0x18, 0x69, 0xe4, 0xe3,
];

#[derive(Debug, Clone, PartialEq)]
pub struct LasDatasetName10_1 {
    pub version: i16,
    pub strings: [String; 3],
    pub workspace: crate::layers::raster_dataset_name::RasterDatasetWorkspaceSlot10_1,
}

pub(crate) fn read_las_dataset_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<LasDatasetName10_1> {
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("LasDatasetName 版本 {version} 超出 10.1 上限"),
        ));
    }
    Ok(LasDatasetName10_1 {
        version,
        strings: [
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
            read_string_10_1(reader, max_bytes)?,
        ],
        workspace: read_surface_workspace_name_10_1(reader, max_bytes, table, "LasDatasetName")?,
    })
}

// 调用者负责将名称槽及其宿主的读取作为同一事务提交。
pub(crate) fn read_locator_workspace_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    if name_depth == MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "LocatorWorkspaceName 嵌套层数超限",
        ));
    }
    let version = reader.read_u16_le()? as i16;
    if version > 2 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("LocatorWorkspaceName 版本 {version} 超出 10.1 上限"),
        ));
    }
    let strings = [
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
    ];
    // v1 请求 IName，其余版本允许持久化 IUnknown。
    let source = if version == 1 {
        read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?
    } else {
        read_bookmark_unknown_slot_10_1(reader, max_bytes, table, name_depth + 1)?
    };
    Ok(BookmarkNameEntry10_1::LocatorWorkspaceName {
        version,
        strings,
        source: Box::new(source),
    })
}

pub(crate) fn read_file_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("FileName 版本 {version} 超出 10.1 上限"),
        ));
    }
    Ok(BookmarkNameEntry10_1::FileName {
        version,
        name_string: crate::stream::native_string::read_bstr_string_10_1(reader, max_bytes)?,
    })
}

fn read_ims_name_version(reader: &mut Reader<'_>, max_version: i16, name: &str) -> io::Result<i16> {
    let version = reader.read_u16_le()? as i16;
    if !(0..=max_version).contains(&version) {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{name} 版本 {version} 超出 10.1 接受范围 0..={max_version}"),
        ));
    }
    Ok(version)
}

fn read_ims_envelope_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<Envelope10_1>> {
    let offset = reader.position();
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match &entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            let registered = table.registered_class(*key);
            if registered.unwrap_or(*class_id) != ENVELOPE_CLASS_ID {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "IMSMetadataServiceName IEnvelope 槽 offset 0x{offset:x}: 回引键 \
                         {key} 的登记类不是 Envelope"
                    ),
                ));
            }
            None
        }
        ObjectEntry10_1::NewObject { class_id, key } if *class_id == ENVELOPE_CLASS_ID => {
            Some(Box::new(read_envelope_10_1(reader, max_bytes, table)?))
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "IMSMetadataServiceName IEnvelope 槽 offset 0x{offset:x}: 类标识 {}（键 \
                     {key}）不是 Envelope，无法跳过未知对象体",
                    class_id_hex(class_id)
                ),
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(crate) fn read_ims_service_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<BookmarkNameEntry10_1> {
    let version = read_ims_name_version(reader, 7, "IMSServiceName")?;
    let strings = [
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
    ];
    let raw_long = reader.read_u32_le()? as i32;
    let version_two_string = (version >= 2)
        .then(|| read_bstr_string_10_1(reader, max_bytes))
        .transpose()?;
    let version_two_variant = (version >= 2)
        .then(|| read_padded_variant_object_stream_10_1(reader, max_bytes, table))
        .transpose()?;
    let version_three_long = (version >= 3)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let version_four_short = (version >= 4).then(|| reader.read_u16_le()).transpose()?;
    let version_five_short = (version >= 5).then(|| reader.read_u16_le()).transpose()?;
    let version_six_long = (version >= 6)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    Ok(BookmarkNameEntry10_1::ImsServiceName(Box::new(
        ImsServiceName10_1 {
            version,
            strings,
            raw_long,
            version_two_string,
            version_two_variant,
            version_three_long,
            version_four_short,
            version_five_short,
            version_six_long,
        },
    )))
}

pub(crate) fn read_ims_metadata_service_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<BookmarkNameEntry10_1> {
    let version = read_ims_name_version(reader, 15, "IMSMetadataServiceName")?;
    let strings = [
        read_bstr_string_10_1(reader, max_bytes)?,
        read_bstr_string_10_1(reader, max_bytes)?,
    ];
    let raw_long = reader.read_u32_le()? as i32;
    let version_two_string = (version >= 2)
        .then(|| read_bstr_string_10_1(reader, max_bytes))
        .transpose()?;
    let version_two_variant = (version >= 2)
        .then(|| read_padded_variant_object_stream_10_1(reader, max_bytes, table))
        .transpose()?;
    let version_three_long = (version >= 3)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let version_four_short = (version >= 4).then(|| reader.read_u16_le()).transpose()?;
    let version_five_short = (version >= 5).then(|| reader.read_u16_le()).transpose()?;
    let version_six_strings = (version >= 6)
        .then(|| {
            Ok::<_, io::Error>([
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
            ])
        })
        .transpose()?;
    let version_seven_obsolete_strings = (version >= 7)
        .then(|| {
            Ok::<_, io::Error>([
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
            ])
        })
        .transpose()?;
    let version_eight_strings = (version >= 8)
        .then(|| {
            Ok::<_, io::Error>([
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
            ])
        })
        .transpose()?;
    let version_nine_strings = (version >= 9)
        .then(|| {
            Ok::<_, io::Error>([
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
            ])
        })
        .transpose()?;
    let version_nine_shorts = (version >= 9)
        .then(|| Ok::<_, io::Error>([reader.read_u16_le()?, reader.read_u16_le()?]))
        .transpose()?;
    let version_nine_long = (version >= 9)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let version_ten_envelope = (version >= 10)
        .then(|| read_ims_envelope_slot_10_1(reader, max_bytes, table))
        .transpose()?;
    let version_eleven_flag = (version >= 11)
        .then(|| reader.read_bytes(1).map(|bytes| bytes[0]))
        .transpose()?;
    let version_twelve_long = (version >= 12)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let version_thirteen_string = (version >= 13)
        .then(|| read_bstr_string_10_1(reader, max_bytes))
        .transpose()?;
    let version_fourteen_long = (version >= 14)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    Ok(BookmarkNameEntry10_1::ImsMetadataServiceName(Box::new(
        ImsMetadataServiceName10_1 {
            version,
            strings,
            raw_long,
            version_two_string,
            version_two_variant,
            version_three_long,
            version_four_short,
            version_five_short,
            version_six_strings,
            version_seven_obsolete_strings,
            version_eight_strings,
            version_nine_strings,
            version_nine_shorts,
            version_nine_long,
            version_ten_envelope,
            version_eleven_flag,
            version_twelve_long,
            version_thirteen_string,
            version_fourteen_long,
        },
    )))
}

pub(crate) fn read_shortcut_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    if name_depth == MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "ShortcutName 嵌套层数超限",
        ));
    }
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("ShortcutName 版本 {version} 超出 10.1 上限"),
        ));
    }
    let name_string = crate::stream::native_string::read_bstr_string_10_1(reader, max_bytes)?;
    let target = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
    Ok(BookmarkNameEntry10_1::ShortcutName {
        version,
        name_string,
        target: Box::new(target),
    })
}

pub(crate) fn read_locator_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    name_depth: usize,
) -> io::Result<BookmarkNameEntry10_1> {
    if name_depth == MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "LocatorName 嵌套层数超限",
        ));
    }
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("LocatorName 版本 {version} 超出 10.1 上限"),
        ));
    }
    let strings = [
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
        read_string_10_1(reader, max_bytes)?,
    ];
    let source = read_bookmark_name_slot_10_1(reader, max_bytes, table, name_depth + 1)?;
    Ok(BookmarkNameEntry10_1::LocatorName {
        version,
        strings,
        source: Box::new(source),
    })
}
