use super::*;

/// TableQueryName `{81CAA5D8-90C5-11D3-9F7B-00C04F6BC886}`。
pub const TABLE_QUERY_NAME_CLASS_ID: [u8; 16] = [
    0xd8, 0xa5, 0xca, 0x81, 0xc5, 0x90, 0xd3, 0x11, 0x9f, 0x7b, 0x00, 0xc0, 0x4f, 0x6b, 0xc8, 0x86,
];
/// FeatureQueryName `{81CAA5D9-90C5-11D3-9F7B-00C04F6BC886}`。
pub const FEATURE_QUERY_NAME_CLASS_ID: [u8; 16] = [
    0xd9, 0xa5, 0xca, 0x81, 0xc5, 0x90, 0xd3, 0x11, 0x9f, 0x7b, 0x00, 0xc0, 0x4f, 0x6b, 0xc8, 0x86,
];

/// 查询名称体，停止后未读取的后续字段为 None。
#[derive(Debug, Clone, PartialEq)]
pub struct TableQueryNameBody10_1 {
    pub key: u32,
    pub version: u16,
    pub strings_before_workspace: [String; 3],
    pub workspace: WorkspaceNameSlot10_1,
    pub strings_after_workspace: Option<[String; 3]>,
    pub version_two_tail: Option<(String, u16)>,
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// FeatureQueryName 追加字符串和两个原始 32 位值。
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureQueryNameBody10_1 {
    pub table: TableQueryNameBody10_1,
    pub feature_tail: Option<(String, u32, u32)>,
}

/// 读取对象头后的 TableQueryName IPersistStream 体。
/// 调用者必须先确认该流使用 ObjectStream 引用表，且已登记对象键。
pub fn read_table_query_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<TableQueryNameBody10_1> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let version = trial.read_u16_le()?;
    check_signed_version(version, 2, "TableQueryName", reader.position())?;
    let strings_before_workspace = [
        read_string_10_1(&mut trial, max_bytes)?,
        read_string_10_1(&mut trial, max_bytes)?,
        read_string_10_1(&mut trial, max_bytes)?,
    ];
    let mut stop = None;
    let workspace = read_workspace_slot_10_1(&mut trial, max_bytes, &mut staged, &mut stop)?;
    let mut strings_after_workspace = None;
    let mut version_two_tail = None;
    if stop.is_none() {
        strings_after_workspace = Some([
            read_string_10_1(&mut trial, max_bytes)?,
            read_string_10_1(&mut trial, max_bytes)?,
            read_string_10_1(&mut trial, max_bytes)?,
        ]);
        if version >= 2 {
            version_two_tail = Some((
                read_string_10_1(&mut trial, max_bytes)?,
                trial.read_u16_le()?,
            ));
        }
    }
    *reader = trial;
    *table = staged;
    Ok(TableQueryNameBody10_1 {
        key,
        version,
        strings_before_workspace,
        workspace,
        strings_after_workspace,
        version_two_tail,
        stop,
    })
}

/// 读取 FeatureQueryName；基础体停止时不读取追加段，任何错误回滚整个体。
pub fn read_feature_query_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<FeatureQueryNameBody10_1> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let body = read_table_query_name_body_10_1(&mut trial, max_bytes, &mut staged, key)?;
    let feature_tail = if body.stop.is_none() {
        Some((
            read_string_10_1(&mut trial, max_bytes)?,
            trial.read_u32_le()?,
            trial.read_u32_le()?,
        ))
    } else {
        None
    };
    *reader = trial;
    *table = staged;
    Ok(FeatureQueryNameBody10_1 {
        table: body,
        feature_tail,
    })
}
