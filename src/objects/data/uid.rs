//! ArcMap 10.1 的 UID 对象及无键内嵌体。

use crate::stream::reader::Reader;
use std::io;

/// UID（SystemCore.dll，GetClassID `0x7fff8ca0` 写出
/// `{78FF7FA1-FB2F-11D1-94A2-080009EEBECB}`）体的原始字段。
///
/// 证据：SystemCore.dll 虚表 `0x80074574` 的 GetClassID、Load、Save 槽及
/// `0x7fff9320`/`0x7fff9380` 原生读写实现。字段序为 short 版本、u8
/// 标志、16 字节 GUID、int32；语义未定，均原样保留。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UidBody10_1 {
    /// 对象头键(样本 82)。
    pub key: u32,
    /// 体首 short 版本（原生 Load 未检查版本上限）。
    pub version: u16,
    /// u8 标志(样本 1/0;语义候选),原样保留。
    pub flag: u8,
    /// 16 字节 GUID(样本 = LELP CLSID / 全零),原样保留。
    pub guid: [u8; 16],
    /// GUID 后的 int32，语义未定。
    pub value_18: i32,
}

/// UID 持久化字段，用于没有 ObjectStream 键的宿主。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnkeyedUidBody10_1 {
    pub version: u16,
    pub flag: u8,
    pub guid: [u8; 16],
    pub value_18: i32,
}

/// UID 类标识(CLSID)的 16 字节内存序。
///
/// GUID `{78FF7FA1-FB2F-11D1-94A2-080009EEBECB}`。证据:SystemCore.dll
/// GetClassID `0x7fff8ca0` 立即数写出;样本 `/Maps:0x14a9` 头(键 82)等
/// 13 实例逐字节相同。
pub const UID_CLASS_ID: [u8; 16] = [
    0xa1, 0x7f, 0xff, 0x78, 0x2f, 0xfb, 0xd1, 0x11, 0x94, 0xa2, 0x08, 0x00, 0x09, 0xee, 0xbe, 0xcb,
];

/// 从对象头之后的位置读取 10.1 UID 体（原生字段序见 [`UidBody10_1`]）。
/// 失败时不推进游标、不修改登记表。
pub fn read_uid_body_10_1(reader: &mut Reader<'_>, key: u32) -> io::Result<UidBody10_1> {
    let UnkeyedUidBody10_1 {
        version,
        flag,
        guid,
        value_18,
    } = read_unkeyed_uid_body_10_1(reader)?;
    Ok(UidBody10_1 {
        key,
        version,
        flag,
        guid,
        value_18,
    })
}

pub(crate) fn read_unkeyed_uid_body_10_1(
    reader: &mut Reader<'_>,
) -> io::Result<UnkeyedUidBody10_1> {
    let mut trial = reader.clone();
    let version = trial.read_u16_le()?;
    let flag = trial.read_bytes(1)?[0];
    let mut guid = [0u8; 16];
    guid.copy_from_slice(trial.read_bytes(16)?);
    let value_18 = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    *reader = trial;
    Ok(UnkeyedUidBody10_1 {
        version,
        flag,
        guid,
        value_18,
    })
}
