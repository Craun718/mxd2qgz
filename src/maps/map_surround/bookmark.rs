//! ArcMap 10.1 空间书签对象体。

use super::*;

/// AOIBookmark（空间书签）类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{BBB1AE73-41E3-11D2-AE1E-080009EC732A}`。证据：
/// esri.clsid.xml 声明 Map.dll 模块类名 `AOIBookmark`；Map.dll 10.1.0.3035
/// GetClassID `0x793a2600` 写出该 CLSID（`DAT_79481590`）。样本中无实例
/// （书签计数 0），无字节佐证。
pub const AOI_BOOKMARK_CLASS_ID: [u8; 16] = [
    0x73, 0xae, 0xb1, 0xbb, 0xe3, 0x41, 0xd2, 0x11, 0xae, 0x1e, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];

/// FeatureBookmark（要素书签）类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{EC65B35B-4342-11D2-AE22-080009EC732A}`。证据：
/// esri.clsid.xml 声明 Map.dll；Map.dll GetClassID `0x793b5520` 写出
/// （`DAT_79482c18`）。样本中无实例，无字节佐证。
pub const FEATURE_BOOKMARK_CLASS_ID: [u8; 16] = [
    0x5b, 0xb3, 0x65, 0xec, 0x42, 0x43, 0xd2, 0x11, 0xae, 0x22, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];

/// AOIBookmark 对象体（Load `0x793a2cd0` 全部字段，体完全闭合）。
#[derive(Debug, Clone, PartialEq)]
pub struct AoiBookmark10_1 {
    /// int16 版本位模式（按有符号上限 1 读取，Save 恒写 1）。
    pub version: u16,
    /// IAOIBookmark.Location 位置包络（第 2 字段）。
    pub envelope: BookmarkEnvelopeEntry10_1,
    /// 书签名称（第 3 字段，String::Read → `this+8`）。
    pub name: String,
    /// 体之后的剩余字节数（体无外部长度；正常输入应为 0）。
    pub remaining_bytes: usize,
}

/// FeatureBookmark 对象体（Load `0x793b5c50` 全部字段，体完全闭合）。
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureBookmark10_1 {
    /// int16 版本位模式（按有符号上限 1 读取）。
    pub version: u16,
    /// 第 2 字段原值（`this+4`，IFeatureBookmark.FeatureId）；不检查要素是否存在。
    pub raw_int32: i32,
    /// 名称对象条目（第 3 字段）。
    pub name_object: BookmarkNameEntry10_1,
    /// 书签名称（第 4 字段，String::Read → `this+0xc`）。
    pub name: String,
    /// 体之后的剩余字节数（正常输入应为 0）。
    pub remaining_bytes: usize,
}

/// 从对象头之后的位置读取 AOIBookmark（空间书签）对象体，失败时不推进
/// 游标、不修改共享登记表。
///
/// 起点约定：调用者已读取对象头并比对 [`AOI_BOOKMARK_CLASS_ID`]。字段序
/// 与证据见模块文档（Load `0x793a2cd0` / Save `0x793a2d60`）。嵌套包络为
/// 新对象且类标识是 Envelope 时用其读取器整体消费；其他新对象类报
/// [`ErrorKind::Unsupported`]（体无外部长度字段，无法跳过）。
pub fn read_aoi_bookmark_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<AoiBookmark10_1> {
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("AOIBookmark 对象体 offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();
    let mut trial_table = table.clone();

    let version = trial.read_u16_le()?;
    if version as i16 > 1 {
        return Err(invalid(format!("不支持的版本 {version}")));
    }

    // 2. LoadObject(IEnvelope {1B077914-…})：位置包络。
    let envelope = read_surround_envelope_slot(
        &mut trial,
        max_bytes,
        &mut trial_table,
        "AOIBookmark 位置包络槽",
    )?;

    // 3. 书签名称（String::Read → this+8）。
    let name = read_string_10_1(&mut trial, max_bytes)?;

    let result = AoiBookmark10_1 {
        version,
        envelope,
        name,
        remaining_bytes: trial.remaining(),
    };
    *reader = trial;
    *table = trial_table;
    Ok(result)
}

/// 从对象头之后读取 FeatureBookmark；错误时游标及登记表不变。
///
/// 调用者已读取对象头并比对 [`FEATURE_BOOKMARK_CLASS_ID`]。名称槽支持空值、
/// 回引及 [`BookmarkNameEntry10_1`] 中可完整读取的名称体；未知类或体内停止返回
/// [`ErrorKind::Unsupported`]，避免错读随后的书签名称。
pub fn read_feature_bookmark_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<FeatureBookmark10_1> {
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("FeatureBookmark 对象体 offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();
    let mut trial_table = table.clone();

    // 原生按有符号 short 比较，保留流内版本位模式。
    let version = trial.read_u16_le()?;
    if version as i16 > 1 {
        return Err(invalid(format!("不支持的版本 {version}")));
    }

    // 2. IFeatureBookmark.FeatureId（this+4）。
    let raw_int32 = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());

    // 3. LoadObject(IName {4BA33331-…})。
    let name_object = read_bookmark_name_slot_10_1(&mut trial, max_bytes, &mut trial_table, 0)?;

    // 4. 书签名称（String::Read → this+0xc）。
    let name = read_string_10_1(&mut trial, max_bytes)?;

    let result = FeatureBookmark10_1 {
        version,
        raw_int32,
        name_object,
        name,
        remaining_bytes: trial.remaining(),
    };
    *reader = trial;
    *table = trial_table;
    Ok(result)
}
