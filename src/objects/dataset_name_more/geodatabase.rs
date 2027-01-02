use super::*;

/// GeometricNetworkName 类标识（CLSID）的 16 字节内存序（Data1-3 小端、
/// Data4 原序）。
///
/// GUID 字符串形式 `{F452B4D2-9A95-11D2-AACF-00C04FA37B82}`。证据：
/// esri.clsid.ecfg 声明（模块 GdbCore.dll）；GdbCore.dll GetClassID
/// `0x709b8560` 以立即数对 `0x11d29a95f452b4d2`/`0x827ba34fc000cfaa` 写出
/// 同一 CLSID（IPersistStream 虚表 `0x70ad0648` 槽 +0x0c）；该虚表 [-1]
/// COL `0x70af54c4` 的 TD `0x70b34b48` 名 `.?AVFdbGeometricNetworkName@@`。
/// 仓库参考样本全文件扫描 0 命中（无样本字节佐证）。
pub const GEOMETRIC_NETWORK_NAME_CLASS_ID: [u8; 16] = [
    0xd2, 0xb4, 0x52, 0xf4, 0x95, 0x9a, 0xd2, 0x11, 0xaa, 0xcf, 0x00, 0xc0, 0x4f, 0xa3, 0x7b, 0x82,
];

/// RelationshipClassName 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{311C2EE1-DA65-11D2-8A54-000000000000}`。证据：
/// esri.clsid.ecfg 声明（模块 GdbCore.dll）；GetClassID `0x70a3ab30` 以立即
/// 数对 `0x11d2da65311c2ee1`/`0x548a` 写出（虚表 `0x70adba24` 槽 +0x0c）；
/// [-1] COL `0x70afdf00` 的 TD `0x70b36a2c` 名 `.?AVFdbRelationshipClassName@@`。
/// 样本 0 命中。
pub const RELATIONSHIP_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0xe1, 0x2e, 0x1c, 0x31, 0x65, 0xda, 0xd2, 0x11, 0x8a, 0x54, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
];

/// MemoryRelationshipClassName 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{6DBA211B-EBDB-11D3-9F84-00C04F6BC886}`。证据：
/// esri.clsid.ecfg 声明（模块 GdbCore.dll）；GetClassID `0x70a402a0` 立即数
/// 对 `0x11d3ebdb6dba211b`/`0x86c86b4fc000849f`（虚表 `0x70adbe8c` 槽
/// +0x0c）；[-1] COL `0x70afe4d0` 的 TD `0x70b36bd4` 名
/// `.?AVMemoryRelationshipClassName@@`。样本 0 命中。
pub const MEMORY_RELATIONSHIP_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0x1b, 0x21, 0xba, 0x6d, 0xdb, 0xeb, 0xd3, 0x11, 0x9f, 0x84, 0x00, 0xc0, 0x4f, 0x6b, 0xc8, 0x86,
];

/// QueryTableName 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{793873DE-C0BB-48F4-A6BF-F6F83FA3C1BC}`。证据：
/// esri.clsid.ecfg 声明（模块 GdbCore.dll）；GetClassID `0x709329d0` 立即数
/// 对 `0x48f4c0bb793873de`/`0xbcc1a33ff8f6bfa6`（虚表 `0x70ac5128` 槽
/// +0x0c）；[-1] COL `0x70aeb9d8` 的 TD `0x70b32138` 名 `.?AVQueryTableName@@`。
/// 样本 0 命中。
pub const QUERY_TABLE_NAME_CLASS_ID: [u8; 16] = [
    0xde, 0x73, 0x38, 0x79, 0xbb, 0xc0, 0xf4, 0x48, 0xa6, 0xbf, 0xf6, 0xf8, 0x3f, 0xa3, 0xc1, 0xbc,
];

/// RelQueryTableName 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{DAB3EE10-0F92-455D-8AA2-3D4ADE5B2F7D}`。证据：
/// esri.clsid.ecfg 声明（模块 GdbCore.dll）；GetClassID `0x70a5a4f0` 立即数
/// 对 `0x455d0f92dab3ee10`/`0x7d2f5bde4a3da28a`（虚表 `0x70add10c` 槽
/// +0x0c）；[-1] COL `0x70affc5c` 的 TD `0x70b3717c` 名 `.?AVRelQueryTableName@@`。
/// 样本 0 命中。
pub const REL_QUERY_TABLE_NAME_CLASS_ID: [u8; 16] = [
    0x10, 0xee, 0xb3, 0xda, 0x92, 0x0f, 0x5d, 0x45, 0x8a, 0xa2, 0x3d, 0x4a, 0xde, 0x5b, 0x2f, 0x7d,
];

/// DBTableName 类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式 `{4C9307B2-C125-4497-BA95-AAE875553B06}`。证据：
/// esri.clsid.ecfg 声明（模块 GdbCore.dll）；GetClassID `0x708d7a00` 从
/// .rdata `0x70ab8544`/`0x70ab854c` 以 MOVQ 写出 16 字节（虚表 `0x70ab8480`
/// 槽 +0x0c）；[-1] COL `0x70adec24` 的 TD `0x70b2d2b0` 名 `.?AVDBTableName@@`。
/// 样本 0 命中。
pub const DB_TABLE_NAME_CLASS_ID: [u8; 16] = [
    0xb2, 0x07, 0x93, 0x4c, 0x25, 0xc1, 0x97, 0x44, 0xba, 0x95, 0xaa, 0xe8, 0x75, 0x55, 0x3b, 0x06,
];

/// 请求 IID `{4BA33331-D55F-11D1-8882-0000F877762D}` 的 16 字节内存序
/// （MemoryRelationshipClassName 两槽与 RelQueryTableName 第一槽的
/// LoadObject 请求 IID 为 IName，字节读自 `0x70ab84e4`）。
pub const IID_4BA33331: [u8; 16] = [
    0x31, 0x33, 0xa3, 0x4b, 0x5f, 0xd5, 0xd1, 0x11, 0x88, 0x82, 0x00, 0x00, 0xf8, 0x77, 0x76, 0x2d,
];

/// 请求 IID `{2E060684-E14C-44D3-858A-442AB6A0A863}` 的 16 字节内存序
/// （QueryTableName 第二槽的 LoadObject 请求 IID 为 IQueryDescription，字节读自
/// `0x70ac5158`）。
pub const IID_2E060684: [u8; 16] = [
    0x84, 0x06, 0x06, 0x2e, 0x4c, 0xe1, 0xd3, 0x44, 0x85, 0x8a, 0x44, 0x2a, 0xb6, 0xa0, 0xa8, 0x63,
];

/// 请求 IID `{FDFEBD93-ED75-11D0-9A95-080009EC734B}` 的 16 字节内存序
/// （RelQueryTableName 第二槽的 LoadObject 请求 IID 为 IQueryFilter，字节读自
/// `0x70ac4f28`）。
pub const IID_FDFEBD93: [u8; 16] = [
    0x93, 0xbd, 0xfe, 0xfd, 0x75, 0xed, 0xd0, 0x11, 0x9a, 0x95, 0x08, 0x00, 0x09, 0xec, 0x73, 0x4b,
];

/// 请求 IID `{F7AD47D1-D55E-11D1-8882-0000F877762D}` 的 16 字节内存序
/// （RelQueryTableName 第三槽的 LoadObject 请求 IID 为 ISelectionSet，字节读自
/// `0x70ac4d88`）。
pub const IID_F7AD47D1: [u8; 16] = [
    0xd1, 0x47, 0xad, 0xf7, 0x5e, 0xd5, 0xd1, 0x11, 0x88, 0x82, 0x00, 0x00, 0xf8, 0x77, 0x76, 0x2d,
];

/// 请求 IID `{4434D680-F4DA-11D1-BCA6-0000F875BCCE}` 的 16 字节内存序
/// （DBTableName 尾槽的 LoadObject 请求 IID 为 ISpatialReference，字节读自
/// `0x70ab8504`）。
pub const IID_4434D680: [u8; 16] = [
    0x80, 0xd6, 0x34, 0x44, 0xda, 0xf4, 0xd1, 0x11, 0xbc, 0xa6, 0x00, 0x00, 0xf8, 0x75, 0xbc, 0xce,
];
/// GeometricNetworkName（GdbCore.dll Load `0x709b8ca0`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct GeometricNetworkNameBody10_1 {
    /// 对象头键。
    pub key: u32,
    /// 体首 int16 版本（有符号 >1 拒绝；Save 恒写 1）。
    pub version: u16,
    /// IDatasetName.Name。
    pub string_a: String,
    /// IName.NameString。
    pub string_b: String,
    /// IDatasetName.Category。
    pub string_c: String,
    /// FeatureDatasetName 槽（持久化接口 +0x1c）；原生装载后从中获取 WorkspaceName。
    pub dataset: DatasetNameMoreSlot10_1,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// RelationshipClassName（GdbCore.dll Load `0x70a3b330`）选择子之后槽位的
/// 分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum RelationshipClassTail10_1 {
    /// 选择子 ==0：IWorkspaceName 槽（obj+0x30）。
    Workspace(WorkspaceNameSlot10_1),
    /// 选择子非零：FeatureDatasetName 槽（持久化接口 +0x2c），原生从中获取 WorkspaceName。
    Dataset(DatasetNameMoreSlot10_1),
}

/// RelationshipClassName（GdbCore.dll Load `0x70a3b330`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct RelationshipClassNameBody10_1 {
    /// 对象头键。
    pub key: u32,
    /// 体首 int16 版本（有符号 >1 拒绝；Save 恒写 1）。
    pub version: u16,
    /// IDatasetName.Name。
    pub string_a: String,
    /// IName.NameString。
    pub string_b: String,
    /// IDatasetName.Category。
    pub string_c: String,
    /// Cardinality，保留磁盘原值。
    pub int_a: i32,
    /// Notification，保留磁盘原值。
    pub int_b: i32,
    /// IsComposite，保留磁盘原值。
    pub short_a: u16,
    /// IsAttributed，保留磁盘原值。
    pub short_b: u16,
    /// 流内 int16 选择子（原生只区分零与非零，原样保留）。
    pub selector: u16,
    /// 选择子之后按分支读取的槽位。
    pub tail: RelationshipClassTail10_1,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// MemoryRelationshipClassName（GdbCore.dll Load `0x70a402e0`）体的已确认
/// 字段。
#[derive(Debug, Clone, PartialEq)]
pub struct MemoryRelationshipClassNameBody10_1 {
    /// 对象头键。
    pub key: u32,
    /// 体首 int16 版本（有符号 >1 拒绝；Save 恒写 1）。
    pub version: u16,
    /// 依次为 IDatasetName.Name、IName.NameString、IDatasetName.Category。
    pub strings_a: [String; 3],
    /// Cardinality，保留磁盘原值。
    pub int_a: i32,
    /// Notification，保留磁盘原值。
    pub int_b: i32,
    /// IsComposite，保留磁盘原值。
    pub short_a: u16,
    /// IsAttributed，保留磁盘原值。
    pub short_b: u16,
    /// OriginName（IName，持久化接口 +0x1c）。
    pub slot_a: DatasetNameMoreSlot10_1,
    /// DestinationName（IName，持久化接口 +0x20）。
    pub slot_b: DatasetNameMoreSlot10_1,
    /// 依次为 ForwardPathLabel、BackwardPathLabel、OriginPrimaryKey、OriginForeignKey。
    pub strings_b: [String; 4],
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// QueryTableName（GdbCore.dll Load `0x70932a10`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct QueryTableNameBody10_1 {
    /// 对象头键。
    pub key: u32,
    /// 体首 int16 版本；原生无符号 `(ver-1) ≤ 1`，仅 1/2 通过（0 拒绝，
    /// 与同族其他类的有符号门不同）。
    pub version: u16,
    /// IDatasetName.Name。
    pub string_a: String,
    /// IName.NameString。
    pub string_b: String,
    /// IDatasetName.Category。
    pub string_c: String,
    /// IWorkspaceName 槽（obj+0x1c；Save 先写本槽，再写 IQueryDescription 槽）。
    pub workspace: WorkspaceNameSlot10_1,
    /// QueryDescription（IQueryDescription，持久化接口 +0x18）；原生装载后调用 IsSpatialQuery。
    pub query_slot: UnknownSlot10_1,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// RelQueryTableName（GdbCore.dll Load `0x70a5a530`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct RelQueryTableNameBody10_1 {
    /// 对象头键。
    pub key: u32,
    /// 体首 int16 版本（有符号 >3 拒绝；Save 表 (2,3) 恒写 2/3）。
    pub version: u16,
    /// IDatasetName.Name。
    pub string_a: String,
    /// IName.NameString。
    pub string_b: String,
    /// 关系类名称（IName，持久化接口 +0x10）。支持普通和内存关系类名称。
    pub source_slot: DatasetNameMoreSlot10_1,
    /// ForwardDirection，保留磁盘 short 原值。
    pub short_a: u16,
    /// SrcQueryFilter（IQueryFilter，持久化接口 +0x18）。
    pub left_slot: Option<QueryFilterObject10_1<QueryFilterBody10_1>>,
    /// SrcSelectionSet（ISelectionSet，持久化接口 +0x1c）。
    pub right_slot: UnknownSlot10_1,
    /// TargetColumns。
    pub string_c: String,
    /// LeftOuterJoin，保留磁盘 short 原值。
    pub short_b: u16,
    /// DoNotPushJoinToDB，v2 起保存。较早版本没有此字段，原生默认置 0。
    pub short_c: Option<u16>,
    /// FireRowChangedEvents，v3 起保存。
    pub short_d: Option<u16>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// DBTableName 尾部的 ISpatialReference 槽。
#[derive(Debug, Clone, PartialEq)]
pub enum DbTableSpatialReference10_1 {
    Parsed(SpatialReferenceEntry10_1),
    /// 未知新类。游标停在对象头之前。
    Unsupported {
        class_id: [u8; 16],
        key: u32,
    },
}

/// DBTableName（GdbCore.dll Load `0x708d7a40`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct DbTableNameBody10_1 {
    /// 对象头键。
    pub key: u32,
    /// 依次为 IDatasetName.Name、IName.NameString、IDatasetName.Category（体首无版本字段）。
    pub strings_a: [String; 3],
    /// IWorkspaceName 槽（obj+0x1c）。
    pub workspace: WorkspaceNameSlot10_1,
    /// 几何列名称，来自 SqlClass 的几何字段 IField.Name。
    pub string_d: String,
    /// esriGeometryType 原值。原生加载时与 esriGeometryAny（7）比较。
    pub int_a: i32,
    /// 尾槽（请求 ISpatialReference，obj+0x20）。工作空间处停止时为 `None`。
    pub tail_slot: Option<DbTableSpatialReference10_1>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<DatasetNameMoreStop10_1>,
}
/// 从对象头之后的位置读取 10.1 GeometricNetworkName 对象体，失败时不推进
/// 游标、不修改登记表。
///
/// 起点约定与限额口径见模块文档。IDatasetName 槽的新对象命中支持的类时分派；
/// 其余类为停止点（游标回退到槽位起点）。
pub fn read_geometric_network_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<GeometricNetworkNameBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    let version = trial.read_u16_le()?;
    check_signed_version(version, 1, "GeometricNetworkName", entry_offset)?;

    let string_a = read_string_10_1(&mut trial, max_bytes)?;
    let string_b = read_string_10_1(&mut trial, max_bytes)?;
    let string_c = read_string_10_1(&mut trial, max_bytes)?;

    let mut staged_table = table.clone();
    let mut stop = None;
    let dataset = read_dataset_name_slot_10_1(&mut trial, max_bytes, &mut staged_table, &mut stop)?;

    let result = GeometricNetworkNameBody10_1 {
        key,
        version,
        string_a,
        string_b,
        string_c,
        dataset,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 从对象头之后的位置读取 10.1 RelationshipClassName 对象体，失败时不推进
/// 游标、不修改登记表。选择子 ==0 走 IWorkspaceName 槽、!=0 走 IDatasetName
/// 槽（原生对 !=0 槽装载成功后做虚表 +0x20 通知，不读流）。
pub fn read_relationship_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<RelationshipClassNameBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    let version = trial.read_u16_le()?;
    check_signed_version(version, 1, "RelationshipClassName", entry_offset)?;

    let string_a = read_string_10_1(&mut trial, max_bytes)?;
    let string_b = read_string_10_1(&mut trial, max_bytes)?;
    let string_c = read_string_10_1(&mut trial, max_bytes)?;

    let int_a = i32::from_le_bytes(trial.read_bytes(4)?.try_into().expect("4 字节"));
    let int_b = i32::from_le_bytes(trial.read_bytes(4)?.try_into().expect("4 字节"));
    let short_a = u16::from_le_bytes(trial.read_bytes(2)?.try_into().expect("2 字节"));
    let short_b = u16::from_le_bytes(trial.read_bytes(2)?.try_into().expect("2 字节"));

    // int16 选择子：原生检查读出长度为 2 后按零/非零分支。
    let selector = u16::from_le_bytes(trial.read_bytes(2)?.try_into().expect("2 字节"));

    let mut staged_table = table.clone();
    let mut stop = None;
    let tail = if selector == 0 {
        let workspace =
            read_workspace_slot_10_1(&mut trial, max_bytes, &mut staged_table, &mut stop)?;
        RelationshipClassTail10_1::Workspace(workspace)
    } else {
        let dataset =
            read_dataset_name_slot_10_1(&mut trial, max_bytes, &mut staged_table, &mut stop)?;
        RelationshipClassTail10_1::Dataset(dataset)
    };

    let result = RelationshipClassNameBody10_1 {
        key,
        version,
        string_a,
        string_b,
        string_c,
        int_a,
        int_b,
        short_a,
        short_b,
        selector,
        tail,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 从对象头之后的位置读取 10.1 MemoryRelationshipClassName 对象体，失败时
/// 不推进游标、不修改登记表。两个 LoadObject 槽的请求 IID
/// `{4BA33331-…}` 为 IName，新对象体未知时停止。
pub fn read_memory_relationship_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<MemoryRelationshipClassNameBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    let version = trial.read_u16_le()?;
    check_signed_version(version, 1, "MemoryRelationshipClassName", entry_offset)?;

    let strings_a = [
        read_string_10_1(&mut trial, max_bytes)?,
        read_string_10_1(&mut trial, max_bytes)?,
        read_string_10_1(&mut trial, max_bytes)?,
    ];

    let int_a = i32::from_le_bytes(trial.read_bytes(4)?.try_into().expect("4 字节"));
    let int_b = i32::from_le_bytes(trial.read_bytes(4)?.try_into().expect("4 字节"));
    let short_a = u16::from_le_bytes(trial.read_bytes(2)?.try_into().expect("2 字节"));
    let short_b = u16::from_le_bytes(trial.read_bytes(2)?.try_into().expect("2 字节"));

    let mut staged_table = table.clone();
    let mut stop = None;
    let slot_a =
        read_relationship_endpoint_slot_10_1(&mut trial, max_bytes, &mut staged_table, &mut stop)?;
    // 槽位停止后其体不可达（未知对象无外部长度），后续字段按占位填充。
    let (slot_b, strings_b) = if stop.is_some() {
        (
            DatasetNameMoreSlot10_1::Null,
            [String::new(), String::new(), String::new(), String::new()],
        )
    } else {
        let slot_b = read_relationship_endpoint_slot_10_1(
            &mut trial,
            max_bytes,
            &mut staged_table,
            &mut stop,
        )?;
        let strings_b = if stop.is_some() {
            [String::new(), String::new(), String::new(), String::new()]
        } else {
            [
                read_string_10_1(&mut trial, max_bytes)?,
                read_string_10_1(&mut trial, max_bytes)?,
                read_string_10_1(&mut trial, max_bytes)?,
                read_string_10_1(&mut trial, max_bytes)?,
            ]
        };
        (slot_b, strings_b)
    };

    let result = MemoryRelationshipClassNameBody10_1 {
        key,
        version,
        strings_a,
        int_a,
        int_b,
        short_a,
        short_b,
        slot_a,
        slot_b,
        strings_b,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 从对象头之后的位置读取 10.1 QueryTableName 对象体，失败时不推进游标、
/// 不修改登记表。版本门为原生无符号 `(ver-1) ≤ 1`：仅 1/2 通过，0 被原生
/// 拒绝（读取器同拒），负值位模式按无符号解释可能通过大值分支、此处一并
/// 拒绝（较原生更严，与仓库口径一致）。
pub fn read_query_table_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<QueryTableNameBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    let version = trial.read_u16_le()?;
    // 原生汇编：`mov ecx,[ver]; dec ecx; cmp cx,1; ja fail`（无符号）。
    let minus_one = version.wrapping_sub(1);
    if minus_one > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "QueryTableName 对象体 offset 0x{entry_offset:x}: 架构版本 {version} 超出 Load 接受范围（原生无符号 (ver-1)≤1，仅 1/2 通过）"
            ),
        ));
    }

    let string_a = read_string_10_1(&mut trial, max_bytes)?;
    let string_b = read_string_10_1(&mut trial, max_bytes)?;
    let string_c = read_string_10_1(&mut trial, max_bytes)?;

    let mut staged_table = table.clone();
    let mut stop = None;
    let workspace = read_workspace_slot_10_1(&mut trial, max_bytes, &mut staged_table, &mut stop)?;
    let query_slot = if stop.is_none() {
        read_unknown_slot_10_1(&mut trial, &mut staged_table, &mut stop)?
    } else {
        // 工作空间槽已停止：其后的第二槽不可达，体到此为止。
        UnknownSlot10_1::Null
    };

    let result = QueryTableNameBody10_1 {
        key,
        version,
        string_a,
        string_b,
        string_c,
        workspace,
        query_slot,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 从对象头之后的位置读取 10.1 RelQueryTableName 对象体，失败时不推进游标、
/// 不修改登记表。三个槽请求 IName、IQueryFilter、ISelectionSet，新对象体
/// 未闭合时停止。
pub fn read_rel_query_table_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<RelQueryTableNameBody10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    let version = trial.read_u16_le()?;
    check_signed_version(version, 3, "RelQueryTableName", entry_offset)?;

    let string_a = read_string_10_1(&mut trial, max_bytes)?;
    let string_b = read_string_10_1(&mut trial, max_bytes)?;

    let mut staged_table = table.clone();
    let mut stop = None;
    let source_slot =
        read_relationship_name_slot_10_1(&mut trial, max_bytes, &mut staged_table, &mut stop)?;
    // 槽位停止后其体不可达（未知对象无外部长度），后续字段按占位填充。
    let (short_a, left_slot, right_slot, string_c, short_b, short_c, short_d) = if stop.is_some() {
        (0, None, UnknownSlot10_1::Null, String::new(), 0, None, None)
    } else {
        let short_a = u16::from_le_bytes(trial.read_bytes(2)?.try_into().expect("2 字节"));
        let left_slot = Some(read_query_filter_slot_10_1(
            &mut trial,
            max_bytes,
            &mut staged_table,
            &mut stop,
        )?);
        let right_slot = if stop.is_some() {
            UnknownSlot10_1::Null
        } else {
            read_unknown_slot_10_1(&mut trial, &mut staged_table, &mut stop)?
        };
        let string_c = if stop.is_some() {
            String::new()
        } else {
            read_string_10_1(&mut trial, max_bytes)?
        };
        let short_b = if stop.is_some() {
            0
        } else {
            u16::from_le_bytes(trial.read_bytes(2)?.try_into().expect("2 字节"))
        };
        // 版本 ≥2：short（obj+0x26）；短体原生置内存 0（流内无字段）。
        // 槽位停止后流不可达，均为 None（占位）。
        let short_c = if version >= 2 && stop.is_none() {
            Some(u16::from_le_bytes(
                trial.read_bytes(2)?.try_into().expect("2 字节"),
            ))
        } else {
            None
        };
        // 版本 ≥3：short（obj+0x28）。
        let short_d = if version >= 3 && stop.is_none() {
            Some(u16::from_le_bytes(
                trial.read_bytes(2)?.try_into().expect("2 字节"),
            ))
        } else {
            None
        };
        (
            short_a, left_slot, right_slot, string_c, short_b, short_c, short_d,
        )
    };

    let result = RelQueryTableNameBody10_1 {
        key,
        version,
        string_a,
        string_b,
        source_slot,
        short_a,
        left_slot,
        right_slot,
        string_c,
        short_b,
        short_c,
        short_d,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 从对象头之后的位置读取 10.1 DBTableName 对象体，失败时不推进游标、不
/// 修改登记表。**本类体无版本字段**（Load/Save 反编译逐字段对称证实）。
pub fn read_db_table_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<DbTableNameBody10_1> {
    let mut trial = reader.clone();

    let strings_a = [
        read_string_10_1(&mut trial, max_bytes)?,
        read_string_10_1(&mut trial, max_bytes)?,
        read_string_10_1(&mut trial, max_bytes)?,
    ];

    let mut staged_table = table.clone();
    let mut stop = None;
    let workspace = read_workspace_slot_10_1(&mut trial, max_bytes, &mut staged_table, &mut stop)?;
    let string_d = if stop.is_none() {
        read_string_10_1(&mut trial, max_bytes)?
    } else {
        String::new()
    };
    let int_a = if stop.is_none() {
        i32::from_le_bytes(trial.read_bytes(4)?.try_into().expect("4 字节"))
    } else {
        0
    };
    let tail_slot = if stop.is_none() {
        let mut tail_reader = trial.clone();
        let mut tail_table = staged_table.clone();
        let entry = read_object_entry_10_1(&mut tail_reader, &mut tail_table)?;
        let reference = read_spatial_reference_body_10_1(&mut tail_reader, max_bytes, &entry)?;
        Some(match (reference, entry) {
            (Some(reference), _) => {
                trial = tail_reader;
                staged_table = tail_table;
                DbTableSpatialReference10_1::Parsed(reference)
            }
            (None, ObjectEntry10_1::NewObject { class_id, key }) => {
                stop = Some(DatasetNameMoreStop10_1::SlotUnsupported { class_id, key });
                DbTableSpatialReference10_1::Unsupported { class_id, key }
            }
            _ => unreachable!("仅未知新类没有对象体读取器"),
        })
    } else {
        None
    };

    let result = DbTableNameBody10_1 {
        key,
        strings_a,
        workspace,
        string_d,
        int_a,
        tail_slot,
        stop,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}
