//! OGCClient.dll 10.1 的 WCS 覆盖名称及 OGC 连接名称。

use super::image_server_rules::{RuleSlot10_1, slot, unsupported, unsupported_class};
use crate::objects::property_set::{
    PROPERTY_SET_CLASS_ID, PropertySetObjectStream10_1, PropertyValue10_1,
    PropertyValueObjectStream10_1, read_property_set_object_stream_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1};
use crate::stream::{native_string::read_bstr_string_10_1, reader::Reader};
use std::io;

pub const WCS_COVERAGE_NAME_CLASS_ID: [u8; 16] = [
    0xcf, 0x67, 0xa4, 0xc6, 0x2d, 0x26, 0xf0, 0x47, 0xbf, 0x56, 0xdd, 0x3a, 0x29, 0xc5, 0x6b, 0x5f,
];

pub const WCS_CONNECTION_NAME_CLASS_ID: [u8; 16] = [
    0x9e, 0xfe, 0x6c, 0xb9, 0xc7, 0x44, 0x16, 0x46, 0x8a, 0x2a, 0xf1, 0xfb, 0xa8, 0x64, 0x2a, 0xf6,
];

pub const WMS_CONNECTION_NAME_CLASS_ID: [u8; 16] = [
    0x97, 0xe9, 0xb0, 0x98, 0x1d, 0xf2, 0x95, 0x41, 0x8e, 0x06, 0xf9, 0xcd, 0x2a, 0xd9, 0x71, 0x65,
];

pub const WMTS_CONNECTION_NAME_CLASS_ID: [u8; 16] = [
    0xbb, 0x61, 0xb0, 0x93, 0x92, 0xdb, 0x90, 0x4e, 0x99, 0x27, 0x48, 0xc0, 0x31, 0xb3, 0x3f, 0xe8,
];

#[derive(Debug, Clone, PartialEq)]
pub struct WcsCoverageName10_1 {
    pub version: i16,
    pub identifier: String,
    pub connection: RuleSlot10_1<WcsConnectionName10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WcsConnectionName10_1 {
    pub version: i16,
    pub properties: RuleSlot10_1<PropertySetObjectStream10_1>,
    pub extra_properties: Option<RuleSlot10_1<PropertySetObjectStream10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OgcConnectionName10_1 {
    pub class_id: [u8; 16],
    pub version: i16,
    pub properties: RuleSlot10_1<PropertySetObjectStream10_1>,
    pub extra_properties: Option<RuleSlot10_1<PropertySetObjectStream10_1>>,
}

/// OGCClient.dll 10.1 `FUN_7b414fb0` 从首个 IPropertySet 读取的连接 URL 键名。
///
/// 证据：`DAT_7b46268c`（静态初始化 `FUN_7b44b900` 写入 `L"URL"`）在
/// WMS/WMTS Load `0x7b416090` 与 WCS Load `0x7b420ee0` 共用的属性读取
/// 函数 `0x7b414fb0` 里经 `IPropertySet::GetProperty` 取值，命中后把
/// Variant 转成 String 存入成员 `+0x68`；写方向 `0x7b415620` 以同一常量
/// 调 `SetProperty`。详见 `docs/mxd-10.1-unsupported-sources.md`。
pub const OGC_CONNECTION_URL_KEY: &str = "URL";

/// 已证实的连接属性集键名，供诊断列出（不含值）。
pub const OGC_CONNECTION_KNOWN_KEYS: [&str; 7] = [
    "URL",
    "VERSION",
    "USER",
    "PASSWORD",
    "LAYERNAME",
    "HIDEUSERPROPERTY",
    "CONNECTIONPATH",
];

/// 连接名类标识对应的显示名。
pub fn ogc_connection_kind(class_id: &[u8; 16]) -> &'static str {
    match class_id {
        &WMS_CONNECTION_NAME_CLASS_ID => "WMS",
        &WMTS_CONNECTION_NAME_CLASS_ID => "WMTS",
        &WCS_CONNECTION_NAME_CLASS_ID => "WCS",
        _ => "OGC",
    }
}

/// 从连接名的首个 IPropertySet 槽读取 `URL` 原文。
///
/// 只接受新对象体里的 VT_BSTR 值；回引、空槽、缺键或非字符串值返回
/// `None`，由调用方按诊断码区分。原文不经规范化，也不拼装 QGIS URI。
pub fn ogc_connection_url<'a>(name: &'a OgcConnectionName10_1) -> Option<&'a str> {
    property_set_string(name.properties.body.as_deref()?, OGC_CONNECTION_URL_KEY)
}

/// 从 WCSCoverageName 内嵌的 IWCSConnectionName 读取 `URL` 原文。
///
/// `WcsConnectionName10_1` 与 [`OgcConnectionName10_1`] 的首槽都是
/// OGCClient.dll `0x7b414fb0` 读取的同一 IPropertySet，键名相同。
pub fn wcs_connection_url<'a>(name: &'a WcsConnectionName10_1) -> Option<&'a str> {
    property_set_string(name.properties.body.as_deref()?, OGC_CONNECTION_URL_KEY)
}

/// 返回 `(槽状态, URL 键的值类型)`，供诊断说明 URL 缺失的原因。
pub fn ogc_connection_url_state<'a>(name: &'a OgcConnectionName10_1) -> OgcUrlState10_1<'a> {
    let Some(body) = name.properties.body.as_deref() else {
        return match name.properties.entry {
            ObjectEntry10_1::Null => OgcUrlState10_1::EmptySlot,
            ObjectEntry10_1::BackReference { key, .. } => OgcUrlState10_1::BackReference { key },
            ObjectEntry10_1::NewObject { .. } => OgcUrlState10_1::BodyUnavailable,
        };
    };
    match body
        .entries
        .iter()
        .find(|entry| entry.key == OGC_CONNECTION_URL_KEY)
    {
        None => OgcUrlState10_1::MissingKey,
        Some(entry) => match &entry.value {
            PropertyValueObjectStream10_1::Inline(PropertyValue10_1::String(value)) => {
                OgcUrlState10_1::Ok(value)
            }
            _ => OgcUrlState10_1::NonString,
        },
    }
}

/// 连接 URL 的读取状态。
#[derive(Debug, Clone, PartialEq)]
pub enum OgcUrlState10_1<'a> {
    /// 首个属性集为空槽。
    EmptySlot,
    /// 首个属性集是回引，体不在本对象内。
    BackReference { key: u32 },
    /// 槽已登记但未读取体（解析停止或未知类）。
    BodyUnavailable,
    /// 属性集可读但没有 `URL` 键。
    MissingKey,
    /// `URL` 键存在但值不是 VT_BSTR。
    NonString,
    /// 读到字符串原文。
    Ok(&'a str),
}

fn property_set_string<'a>(body: &'a PropertySetObjectStream10_1, key: &str) -> Option<&'a str> {
    body.entries
        .iter()
        .find(|entry| entry.key == key)
        .and_then(|entry| match &entry.value {
            PropertyValueObjectStream10_1::Inline(PropertyValue10_1::String(value)) => {
                Some(value.as_str())
            }
            _ => None,
        })
}
/// 原生从 IName 读短版本、覆盖标识及连接槽。调用者暂存宿主游标和对象表。
pub(super) fn read_wcs_coverage_name(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<WcsCoverageName10_1> {
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(unsupported(format!("WCSCoverageName 未支持版本 {version}")));
    }
    let identifier = read_bstr_string_10_1(r, max)?;
    let connection = slot(r, refs, |r, refs, class_id, _| {
        if class_id != WCS_CONNECTION_NAME_CLASS_ID {
            return Err(unsupported_class("IWCSConnectionName", &class_id));
        }
        read_wcs_connection_name(r, max, refs)
    })?;
    Ok(WcsCoverageName10_1 {
        version,
        identifier,
        connection,
    })
}

fn read_wcs_connection_name(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<WcsConnectionName10_1> {
    let (version, properties, extra_properties) =
        read_connection_name_body(r, max, refs, "WCSConnectionName")?;
    Ok(WcsConnectionName10_1 {
        version,
        properties,
        extra_properties,
    })
}

/// WCS、WMS 与 WMTS 连接名共用 OGCClient.dll `0x7b420ee0`。宿主根据对象头
/// 类标识选择端类型，连接体本身只保存版本及一个或两个 IPropertySet 槽。
pub(super) fn read_ogc_connection_name(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    class_id: [u8; 16],
) -> io::Result<OgcConnectionName10_1> {
    let label = match class_id {
        WCS_CONNECTION_NAME_CLASS_ID => "WCSConnectionName",
        WMS_CONNECTION_NAME_CLASS_ID => "WMSConnectionName",
        WMTS_CONNECTION_NAME_CLASS_ID => "WMTSConnectionName",
        _ => {
            return Err(unsupported_class("OGC 连接名称", &class_id));
        }
    };
    let (version, properties, extra_properties) = read_connection_name_body(r, max, refs, label)?;
    Ok(OgcConnectionName10_1 {
        class_id,
        version,
        properties,
        extra_properties,
    })
}

fn read_connection_name_body(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    label: &str,
) -> io::Result<(
    i16,
    RuleSlot10_1<PropertySetObjectStream10_1>,
    Option<RuleSlot10_1<PropertySetObjectStream10_1>>,
)> {
    let version = r.read_u16_le()? as i16;
    if version > 3 {
        return Err(unsupported(format!("{label} 未支持版本 {version}")));
    }
    let mut read_properties = || {
        slot(r, refs, |r, refs, class_id, _| {
            if class_id != PROPERTY_SET_CLASS_ID {
                return Err(unsupported_class(
                    &format!("{label} IPropertySet"),
                    &class_id,
                ));
            }
            read_property_set_object_stream_10_1(r, max, refs)
        })
    };
    let properties = read_properties()?;
    let extra_properties = (version >= 2).then(read_properties).transpose()?;
    Ok((version, properties, extra_properties))
}
