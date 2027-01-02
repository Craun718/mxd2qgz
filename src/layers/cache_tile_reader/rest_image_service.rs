//! MapServerLayer.dll 10.1 的 RESTImageServiceLayer 对象体。
//!
//! 静态证据（MapServerLayer.dll 10.1.0.3035，SHA-256
//! `59957732405d0ada878e85d002cc465f271b1b25fe56fdcef97faced0f8a6d03`）：
//! - `GetClassID`（`0x79e7ec00`）从 `0x79ebde64` 复制
//!   `7BE192EF-8889-43B5-BFAC-499523C9C41D`。
//! - `IPersistStream` 虚表 `0x79ec4dc4`：`Load 0x79e7eea0`、`Save 0x79e7ec60`
//!   （QI thunk `0x79e7f410` 减去 `0x38` 后经 `0x79e24670` 委派至外层对象）。
//! - `Load` 版本门 `0x79e7eed3–0x79e7eed8` 为有符号 `i16 <= 2`，超出返回 `E_FAIL`。
//! - `Load` 的三个普通 `LoadObject` 槽依次请求：
//!   1. `IEnvelope`（`0x79ebc320` = `1B077914-38C5-11D0-92D2-00805F7C28B0`）；
//!   2. `ISpatialReference`（`0x79ec0b78` = `4434D680-F4DA-11D1-BCA6-0000F875BCCE`）；
//!   3. `version >= 2`（有符号）时 `IPropertySet`（`0x79ec0b18` =
//!      `F0BA6ABC-8E9F-11D0-B4AB-0000F8037368`），并传递给 `[ebx-0x20]+0x10`。
//! - 注：`Save 0x79e7ec60` 的版本表 `0x79ebbca4` 为 `[-1, -1, -1, -1, -1, 1]`，
//!   但在 `0x79e7ee3e` 无条件写出 `IPropertySet` 槽；本读取器严格以 `Load` 为准。

use crate::objects::envelope::{
    ENVELOPE_CLASS_ID, Envelope10_1, SpatialReferenceEntry10_1, read_envelope_10_1,
    read_spatial_reference_entry_10_1,
};
use crate::objects::property_set::{
    PROPERTY_SET_CLASS_ID, PropertySetObjectStream10_1, read_property_set_object_stream_10_1,
};
use crate::storage::class_id_hex;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// MapServerLayer.dll `RESTImageServiceLayer` 的 CLSID：
/// `7BE192EF-8889-43B5-BFAC-499523C9C41D`。
pub const REST_IMAGE_SERVICE_LAYER_CLASS_ID: [u8; 16] = [
    0xef, 0x92, 0xe1, 0x7b, 0x89, 0x88, 0xb5, 0x43, 0xbf, 0xac, 0x49, 0x95, 0x23, 0xc9, 0xc4, 0x1d,
];

/// 普通 `IEnvelope` 槽的结果（区分空槽、同键回引与新对象体）。
#[derive(Debug, Clone, PartialEq)]
pub struct RestImageEnvelopeSlot10_1 {
    pub entry: ObjectEntry10_1,
    pub body: Option<Box<Envelope10_1>>,
}

/// 普通 `IPropertySet` 槽的结果（区分空槽、同键回引与新对象体）。
#[derive(Debug, Clone, PartialEq)]
pub struct RestImagePropertySetSlot10_1 {
    pub entry: ObjectEntry10_1,
    pub body: Option<Box<PropertySetObjectStream10_1>>,
}

/// MapServerLayer.dll 10.1 的 `RESTImageServiceLayer` 对象体。
#[derive(Debug, Clone, PartialEq)]
pub struct RESTImageServiceLayer10_1 {
    /// 有符号版本 `i16`（原生 `Load 0x79e7eea0` 接受 `<= 2`）。
    pub version: i16,
    /// `ebx+0x08` 字符串。
    pub string_08: String,
    /// `ebx+0xec` 字符串。
    pub string_ec: String,
    /// `ebx+0x0c` 短整。
    pub short_0c: i16,
    /// `ebx+0x18` 8 字节浮点/标量原值。
    pub double_18: [u8; 8],
    /// `ebx+0x20` 8 字节浮点/标量原值。
    pub double_20: [u8; 8],
    /// `ebx+0x44`、`0x46`、`0x48`、`0x4a` 四个短整。
    pub shorts_44_4a: [i16; 4],
    /// `ebx+0x50` 8 字节浮点/标量原值。
    pub double_50: [u8; 8],
    /// `ebx+0x58` 8 字节浮点/标量原值。
    pub double_58: [u8; 8],
    /// `ebx+0xf8` 4 字节标量。
    pub long_f8: i32,
    /// `ebx+0xb8` 短整。
    pub short_b8: i16,
    /// `ebx+0x100` 普通 `IEnvelope` 槽。
    pub envelope: RestImageEnvelopeSlot10_1,
    /// `ebx+0x2c` 普通 `ISpatialReference` 槽。
    pub spatial_reference: SpatialReferenceEntry10_1,
    /// `ebx+0xf0` 字符串。
    pub string_f0: String,
    /// 有符号 `version >= 2` 时读取的普通 `IPropertySet` 槽。
    pub properties: Option<RestImagePropertySetSlot10_1>,
}

fn read_bytes_8(r: &mut Reader<'_>) -> io::Result<[u8; 8]> {
    Ok(r.read_bytes(8)?
        .try_into()
        .expect("read_bytes(8) 应恰好返回 8 字节"))
}

fn unsupported(class_id: &[u8; 16], context: &str) -> io::Error {
    io::Error::new(
        ErrorKind::Unsupported,
        format!("{context}: 不支持的类 {}", class_id_hex(class_id)),
    )
}

fn read_envelope_slot(
    r: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RestImageEnvelopeSlot10_1> {
    let mut entry = read_object_entry_10_1(r, refs)?;
    let body = match &mut entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            if let Some(registered) = refs.registered_class(*key) {
                if registered != ENVELOPE_CLASS_ID {
                    return Err(unsupported(
                        &registered,
                        "RESTImageServiceLayer 的 IEnvelope 回引",
                    ));
                }
                *class_id = registered;
            } else if *class_id != ENVELOPE_CLASS_ID {
                return Err(unsupported(
                    class_id,
                    "RESTImageServiceLayer 的 IEnvelope 回引",
                ));
            }
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } => {
            if *class_id != ENVELOPE_CLASS_ID {
                return Err(unsupported(
                    class_id,
                    "RESTImageServiceLayer 的 IEnvelope 槽",
                ));
            }
            Some(Box::new(read_envelope_10_1(r, max_bytes, refs)?))
        }
    };
    Ok(RestImageEnvelopeSlot10_1 { entry, body })
}

fn read_property_set_slot(
    r: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RestImagePropertySetSlot10_1> {
    let mut entry = read_object_entry_10_1(r, refs)?;
    let body = match &mut entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            if let Some(registered) = refs.registered_class(*key) {
                if registered != PROPERTY_SET_CLASS_ID {
                    return Err(unsupported(
                        &registered,
                        "RESTImageServiceLayer 的 IPropertySet 回引",
                    ));
                }
                *class_id = registered;
            } else if *class_id != PROPERTY_SET_CLASS_ID {
                return Err(unsupported(
                    class_id,
                    "RESTImageServiceLayer 的 IPropertySet 回引",
                ));
            }
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } => {
            if *class_id != PROPERTY_SET_CLASS_ID {
                return Err(unsupported(
                    class_id,
                    "RESTImageServiceLayer 的 IPropertySet 槽",
                ));
            }
            Some(Box::new(read_property_set_object_stream_10_1(
                r, max_bytes, refs,
            )?))
        }
    };
    Ok(RestImagePropertySetSlot10_1 { entry, body })
}

/// 读取 `RESTImageServiceLayer` 对象体（从对象头之后开始）。
///
/// 失败时完整回滚游标与引用登记表。
pub(crate) fn read_rest_image_service_layer_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RESTImageServiceLayer10_1> {
    let mut r = reader.clone();
    let mut refs = table.clone();
    let version = r.read_u16_le()? as i16;
    if version > 2 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("RESTImageServiceLayer 版本 {version} 超出 <= 2"),
        ));
    }
    let string_08 = read_string_10_1(&mut r, max_bytes)?;
    let string_ec = read_string_10_1(&mut r, max_bytes)?;
    let short_0c = r.read_u16_le()? as i16;
    let double_18 = read_bytes_8(&mut r)?;
    let double_20 = read_bytes_8(&mut r)?;
    let shorts_44_4a = [
        r.read_u16_le()? as i16,
        r.read_u16_le()? as i16,
        r.read_u16_le()? as i16,
        r.read_u16_le()? as i16,
    ];
    let double_50 = read_bytes_8(&mut r)?;
    let double_58 = read_bytes_8(&mut r)?;
    let long_f8 = r.read_u32_le()? as i32;
    let short_b8 = r.read_u16_le()? as i16;
    let envelope = read_envelope_slot(&mut r, max_bytes, &mut refs)?;
    let spatial_reference = read_spatial_reference_entry_10_1(&mut r, max_bytes, &mut refs)?;
    let string_f0 = read_string_10_1(&mut r, max_bytes)?;
    let properties = if version >= 2 {
        Some(read_property_set_slot(&mut r, max_bytes, &mut refs)?)
    } else {
        None
    };
    *reader = r;
    *table = refs;
    Ok(RESTImageServiceLayer10_1 {
        version,
        string_08,
        string_ec,
        short_0c,
        double_18,
        double_20,
        shorts_44_4a,
        double_50,
        double_58,
        long_f8,
        short_b8,
        envelope,
        spatial_reference,
        string_f0,
        properties,
    })
}
