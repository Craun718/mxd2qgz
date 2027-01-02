use super::*;

/// FeatureClassName::Load 接受的最大版本：汇编 `2 < (short)ver` 有符号比
/// 较，>2 拒绝；样本值 2。
const MAX_FCN_VERSION: i16 = 2;

/// FeatureClassName 类标识（CLSID）的 16 字节内存序（Data1-3 小端、Data4
/// 原序）。
///
/// GUID 字符串形式为 `{198846D0-CA42-11D1-AA7C-00C04FA33A15}`（Data1=
/// 0x198846D0 → `d0 46 88 19`，Data2=0xCA42 → `42 ca`，Data3=0x11D1 →
/// `d1 11`，Data4 原序 `aa 7c 00 c0 4f a3 3a 15`）。证据：安装配置
/// `esri.clsid.ecfg` 声明（模块 GdbCore.dll）；GdbCore.dll GetClassID
/// `0x709b3a40` 写出同一 CLSID（与 Load `0x709b5080` 同虚表，第六轮）；
/// 仓库参考样本 `/Maps:0x2f6`（FeatureLayer 体内嵌数据源对象头，键 33）
/// 与本常量逐字节相同。
pub const FEATURE_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0xd0, 0x46, 0x88, 0x19, 0x42, 0xca, 0xd1, 0x11, 0xaa, 0x7c, 0x00, 0xc0, 0x4f, 0xa3, 0x3a, 0x15,
];

/// FileGDB.dll `FgdbFeatureClassName` 外层对象的 CLSID 磁盘字节序。
///
/// `{75E10086-4226-42AC-AFEC-CBB9B748F847}`。FileGDB.dll 10.1.0.3035 中
/// IPersistStream 子表 `0x6fafe0c4` 的 GetClassID 槽 `+0x0c` 指向
/// `0x6fa31600`，该函数写出此 CLSID；RTTI 名为
/// `.?AVFgdbFeatureClassName@@`。完整表与 Load/Save 证据见
/// `docs/mxd-open-dataset-20261116.md`。
pub const FGDB_FEATURE_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0x86, 0x00, 0xe1, 0x75, 0x26, 0x42, 0xac, 0x42, 0xaf, 0xec, 0xcb, 0xb9, 0xb7, 0x48, 0xf8, 0x47,
];

/// CoverageFDB.dll 0x6e0e5990 返回的 CoverageFeatureClassName CLSID。
pub const COVERAGE_FEATURE_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0xe8, 0x7d, 0xf7, 0x72, 0x2a, 0x12, 0xd3, 0x11, 0x9f, 0x31, 0, 0xc0, 0x4f, 0x79, 0x92, 0x7c,
];

/// FeatureClassName 体内 IDatasetName 槽位（选择子 !=0，请求 IID
/// `{89E75917-…}`）的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum DatasetNameEntry10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 IDatasetName 实现类对象（B 轮起七类统一分派，见
    /// [`crate::objects::dataset_name_more::read_dataset_name_slot_10_1`]：
    /// FeatureDatasetName 与 B 轮六类均整体消费其闭合体；体内停止经
    /// [`FeatureClassNameStop10_1::DatasetNameBodyStopped`] 携带原因）。
    NewObject(Box<crate::objects::dataset_name_more::DatasetNameMoreBody10_1>),
    /// 新对象但类标识无已闭合读取器（TableName / UnknownDatasetName /
    /// FeatureClassName 自身等）：停止点，游标回退到该对象头起点。
    Unsupported { class_id: [u8; 16], key: u32 },
}

/// FeatureClassName 体版本 >1 第二选择子非 0 的 ITopologyName 槽位（请求
/// IID `{505B6FDD-…}`）分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum TopologyNameEntry10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 TopologyName 对象（类标识经 [`TOPOLOGY_NAME_CLASS_ID`] 校验）：
    /// 已读取其闭合体；体内停止时经
    /// [`FeatureClassNameStop10_1::TopologyNameBodyStopped`] 携带原因。
    NewObject(Box<TopologyNameBody10_1>),
    /// 新对象但类标识不是 TopologyName：停止点，游标回退到该对象头起点。
    Unsupported { class_id: [u8; 16], key: u32 },
}

/// FeatureClassName 体第 7 步选择子的两个分支。
#[derive(Debug, Clone, PartialEq)]
pub enum FeatureClassNameNested10_1 {
    /// 选择子 ==0：IWorkspaceName 槽（样本分支）。
    WorkspaceName(WorkspaceNameEntry10_1),
    /// 选择子 !=0：IDatasetName 槽（请求 IID `{89E75917-…}`）。
    DatasetName(DatasetNameEntry10_1),
}

/// FeatureClassName 体读取的停止原因。
///
/// B 轮起携带 B 轮六类体的透传停止（含 `Box` 字段），不再 `Copy`/`Eq`。
#[derive(Debug, Clone, PartialEq)]
pub enum FeatureClassNameStop10_1 {
    /// 选择子 !=0 分支的 IDatasetName 槽新对象类标识不是
    /// FeatureDatasetName：其后 的版本 >1 选择子不可达。
    DatasetNameNewObject { class_id: [u8; 16], key: u32 },
    /// 选择子 !=0 分支的 IDatasetName 槽内对象体自身的停止点（B 轮起七类
    /// 统一透传，见
    /// [`crate::objects::dataset_name_more::DatasetNameMoreStop10_1`]）。
    DatasetNameBodyStopped(crate::objects::dataset_name_more::DatasetNameMoreStop10_1),
    /// IWorkspaceName 槽的新对象类标识不是 WorkspaceName（体未知）。
    WorkspaceNameUnsupported { class_id: [u8; 16], key: u32 },
    /// WorkspaceName 体内 IPropertySet 槽的新对象体（见
    /// [`WorkspaceNameStop10_1`]）。
    WorkspacePropertySetNewObject { class_id: [u8; 16], key: u32 },
    /// 版本 >1 且第二选择子非 0：ITopologyName 槽（请求 IID
    /// `{505B6FDD-…}`）的新对象类标识不是 TopologyName。
    TopologyNameNewObject { class_id: [u8; 16], key: u32 },
    /// 已登记对象的类无法用于 ITopologyName 槽。
    TopologyNameBackReference { class_id: [u8; 16], key: u32 },
    /// 版本 >1 且第二选择子非 0：ITopologyName 槽的 TopologyName 体自身的
    /// 停止点（原因透传，见 [`TopologyNameStop10_1`]）。
    TopologyNameBodyStopped(TopologyNameStop10_1),
}

/// FeatureClassName（GdbCore.dll `0x709b5080`）体的已确认字段。
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureClassNamePrefix10_1 {
    /// 对象头键（样本 33 @`/Maps:0x306`）。
    ///
    /// 解析成功时该键已按原生语义登记进调用者的登记表。
    pub key: u32,
    /// 体首 int16 版本（样本 2）；原生有符号比较 >2 拒绝（汇编证实）。
    pub version: u16,
    /// 要素类名（→ obj+0x1c；样本与图层名「龙安镇人民政府工作底图用界址
    /// 点」同文）。
    pub name: String,
    /// 第二名称（→ obj+0x20；样本为空串——长度前缀 2 的 6 字节模式，勿误
    /// 读为 int32 计数）。
    pub secondary_name: String,
    /// 类型描述（→ obj+0x24；样本「Shapefile 要素类」，语义按内容候选）。
    pub type_description: String,
    /// 数据集名（→ obj+0x28；样本「Shape」，语义按内容候选）。
    pub dataset_name: String,
    /// int32 → obj+0x30（样本 1），语义未定，原样保留。
    pub int32_a: i32,
    /// int32 → obj+0x34（样本 1），语义未定，原样保留。
    pub int32_b: i32,
    /// 第 7 步选择子（样本 0）。
    pub selector: u16,
    /// 选择子分支的嵌套槽位结果。
    pub nested: FeatureClassNameNested10_1,
    /// 工作空间回引在当前对象流中已确认的路径。
    pub workspace_back_reference_path: Option<String>,
    /// 工作空间回引在当前对象流中已确认的工作空间工厂 CLSID。
    pub workspace_back_reference_factory: Option<[u8; 16]>,
    /// 版本 >1 的第二选择子。`None` = 版本 <=1，或因前置停止未读取。
    pub version1_selector: Option<u16>,
    /// 第二选择子非 0 时的 ITopologyName 槽分类；新对象非 TopologyName 类
    /// 或 TopologyName 体内停止 = 停止点。`None` = 未读取（版本 <=1、前置
    /// 停止或选择子为 0）。
    pub topology_slot: Option<TopologyNameEntry10_1>,
    /// 停止原因；`None` = 体已完整消费（样本形态：两选择子均为 0）。
    pub stop: Option<FeatureClassNameStop10_1>,
    /// Some 表示本体由 FileGDB `FgdbFeatureClassName` 包装，保存其外层字段。
    /// 内嵌 FeatureClassName 没有独立 ObjectStream 头或引用键。
    pub fgdb_wrapper: Option<FgdbFeatureClassNameHeader10_1>,
    pub coverage_wrapper: Option<CoverageFeatureClassNameHeader10_1>,
}

/// FileGDB `FgdbFeatureClassName` 外层包装字段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FgdbFeatureClassNameHeader10_1 {
    /// 外层版本 short；原生有符号比较拒绝大于 1 的值。
    pub version: u16,
    /// 外层 `this+0x28` 的 short，原样保留，语义未定。
    pub unknown_short: u16,
}

/// CoverageFeatureClassName 外层的版本及原始标量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverageFeatureClassNameHeader10_1 {
    pub version: u16,
    pub longs: [i32; 2],
    pub flag: u8,
}

/// 从对象头之后的位置读取 10.1 FeatureClassName 对象体，失败时不推进游
/// 标、不修改登记表。
///
/// 起点约定：调用者已读取对象头、比对 [`FEATURE_CLASS_NAME_CLASS_ID`] 并取
/// 得键 `key`。选择子分支中 IDatasetName/ITopologyName 槽的新对象、
/// WorkspaceName 体内的停止均为成功返回（停止原因
/// [`FeatureClassNameStop10_1`]，其中 WorkspaceName 停止时游标停在其停止
/// 点）；`stop == None` 表示体已完整消费（样本形态）。
pub fn read_feature_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<FeatureClassNamePrefix10_1> {
    read_feature_class_name_body_with_depth_10_1(reader, max_bytes, table, key, 0)
}

pub(crate) fn read_feature_class_name_body_with_depth_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<FeatureClassNamePrefix10_1> {
    let body = read_feature_class_name_payload(reader, max_bytes, table, key, depth)?;
    mark_feature_class_source(table, FEATURE_CLASS_NAME_CLASS_ID, &body);
    Ok(body)
}

fn mark_feature_class_source(
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    body: &FeatureClassNamePrefix10_1,
) {
    use crate::objects::dataset_name_more::DatasetNameMoreBody10_1;

    if body.stop.is_some() {
        return;
    }
    let (path, workspace_factory) = match &body.nested {
        FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::NewObject(ws)) => {
            (Some(ws.path.as_str()), ws.factory_class_id)
        }
        FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::NewObject(dataset)) => {
            let path = match dataset.as_ref() {
                DatasetNameMoreBody10_1::FeatureDataset(dataset) => dataset.workspace_path(),
                _ => None,
            };
            let factory = match dataset.as_ref() {
                DatasetNameMoreBody10_1::FeatureDataset(dataset) => {
                    dataset.workspace.factory_class_id()
                }
                _ => None,
            };
            (path, factory)
        }
        _ => (
            body.workspace_back_reference_path.as_deref(),
            body.workspace_back_reference_factory,
        ),
    };
    table.mark_dataset_source(
        class_id,
        body.key,
        &body.name,
        path,
        None,
        workspace_factory,
    );
}

pub(crate) fn read_feature_class_name_payload(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    depth: usize,
) -> io::Result<FeatureClassNamePrefix10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("FeatureClassName 对象体 offset 0x{entry_offset:x}: {reason}"),
        )
    };

    // 1. 版本 short:原生有符号比较(汇编 `2 < (short)ver`)。负值位模式一并
    //    拒绝(负值版本无业务意义,较原生更严)。
    let version = trial.read_u16_le()?;
    if (version as i16) > MAX_FCN_VERSION || (version as i16) < 0 {
        return Err(invalid(format!(
            "架构版本 {version} 超出 FeatureClassName::Load 接受范围（>2 拒绝；负值位模式一并拒绝）"
        )));
    }

    // 2-5. 四个字符串:名称、第二名称、类型描述、数据集名。
    let name = read_string_10_1(&mut trial, max_bytes)?;
    let secondary_name = read_string_10_1(&mut trial, max_bytes)?;
    let type_description = read_string_10_1(&mut trial, max_bytes)?;
    let dataset_name = read_string_10_1(&mut trial, max_bytes)?;

    // 6-7. int32 ×2 与选择子。
    let int32_a = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let int32_b = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let selector = trial.read_u16_le()?;

    // 选择子分支。
    let slot_offset = trial.position();
    let saved_table = table.clone();
    let mut staged_table = table.clone();
    let mut stop = None;
    let nested = if selector == 0 {
        // IWorkspaceName 槽(样本分支)。
        let mut entry = read_object_entry_10_1(&mut trial, &mut staged_table)?;
        if let ObjectEntry10_1::BackReference { class_id, key } = &mut entry
            && let Some(registered) = staged_table.registered_class(*key)
        {
            *class_id = registered;
        }
        match entry {
            ObjectEntry10_1::NewObject { class_id, key } if class_id == WORKSPACE_NAME_CLASS_ID => {
                let ws =
                    read_workspace_name_body_10_1(&mut trial, max_bytes, &mut staged_table, key)?;
                if let Some(WorkspaceNameStop10_1::PropertySetNewObject {
                    class_id: prop_class,
                    key: prop_key,
                }) = ws.stop
                {
                    stop = Some(FeatureClassNameStop10_1::WorkspacePropertySetNewObject {
                        class_id: prop_class,
                        key: prop_key,
                    });
                }
                FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::NewObject(
                    Box::new(ws),
                ))
            }
            ObjectEntry10_1::BackReference { class_id, key }
                if staged_table.registered_class(key).is_some()
                    && class_id != WORKSPACE_NAME_CLASS_ID =>
            {
                stop = Some(FeatureClassNameStop10_1::WorkspaceNameUnsupported { class_id, key });
                trial = reader.reposition_to(slot_offset);
                FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::Unsupported {
                    class_id,
                    key,
                })
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                // 非 WorkspaceName 类的新对象:体未知且无外部长度,停止并回退
                // 到槽位起点。
                stop = Some(FeatureClassNameStop10_1::WorkspaceNameUnsupported { class_id, key });
                trial = reader.reposition_to(slot_offset);
                staged_table = saved_table.clone();
                FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::Unsupported {
                    class_id,
                    key,
                })
            }
            other => FeatureClassNameNested10_1::WorkspaceName(match other {
                ObjectEntry10_1::Null => WorkspaceNameEntry10_1::Null,
                ObjectEntry10_1::BackReference { class_id, key } => {
                    WorkspaceNameEntry10_1::BackReference { class_id, key }
                }
                ObjectEntry10_1::NewObject { .. } => unreachable!("上方已匹配新对象分支"),
            }),
        }
    } else {
        // IDatasetName 槽（B 轮接线）：接 objects 层七类统一分派
        // （dataset_name_more::read_dataset_name_slot_10_1，含第六轮
        // FeatureDatasetName 臂）；停止映射：槽位未知类 → 既有
        // `DatasetNameNewObject`（回退到槽位起点、键不保留），体内停止 →
        // `DatasetNameBodyStopped` 透传（游标停在其停止点）。
        let mut more_stop = None;
        let slot = {
            let dispatched =
                crate::objects::dataset_name_more::read_dataset_name_slot_with_depth_10_1(
                    &mut trial,
                    max_bytes,
                    &mut staged_table,
                    &mut more_stop,
                    depth,
                )?;
            match dispatched {
                crate::objects::dataset_name_more::DatasetNameMoreSlot10_1::Null => {
                    DatasetNameEntry10_1::Null
                }
                crate::objects::dataset_name_more::DatasetNameMoreSlot10_1::BackReference {
                    class_id,
                    key,
                } => DatasetNameEntry10_1::BackReference { class_id, key },
                crate::objects::dataset_name_more::DatasetNameMoreSlot10_1::Body(body) => {
                    match body {
                        crate::objects::dataset_name_more::DatasetNameMoreBody10_1::FeatureClassName(nested) => {
                            if let Some(inner) = nested.stop.clone() {
                                stop = Some(FeatureClassNameStop10_1::DatasetNameBodyStopped(
                                    crate::objects::dataset_name_more::DatasetNameMoreStop10_1::FeatureClassNameStopped {
                                        class_id: FEATURE_CLASS_NAME_CLASS_ID,
                                        key: nested.key,
                                        reason: format!("{inner:?}"),
                                    },
                                ));
                            }
                            // FCN 是 DatasetNameMoreBody 的扩展值；保留在统一枚举中。
                            DatasetNameEntry10_1::NewObject(Box::new(crate::objects::dataset_name_more::DatasetNameMoreBody10_1::FeatureClassName(nested)))
                        }
                        other => DatasetNameEntry10_1::NewObject(Box::new(other)),
                    }
                }
                crate::objects::dataset_name_more::DatasetNameMoreSlot10_1::Unsupported {
                    class_id,
                    key,
                } => {
                    // 槽位未知类：既有停止变体（B 轮映射 SlotUnsupported →
                    // DatasetNameNewObject），分派带出的 stop 一并作废。
                    more_stop = None;
                    stop = Some(FeatureClassNameStop10_1::DatasetNameNewObject { class_id, key });
                    trial = reader.reposition_to(slot_offset);
                    staged_table = saved_table.clone();
                    DatasetNameEntry10_1::Unsupported { class_id, key }
                }
            }
        };
        if let Some(inner) = more_stop {
            stop = Some(FeatureClassNameStop10_1::DatasetNameBodyStopped(inner));
        }
        FeatureClassNameNested10_1::DatasetName(slot)
    };

    // 8. 版本 >1 的第二选择子(前置停止时不读取)。
    let mut version1_selector = None;
    let mut topology_slot = None;
    if stop.is_none() && (version as i16) > 1 {
        version1_selector = Some(trial.read_u16_le()?);
        if version1_selector != Some(0) {
            let topo_offset = trial.position();
            // 此前已消费的对象(如 WorkspaceName 体)的登记不受本槽位回退影响。
            let pre_topology_table = staged_table.clone();
            let entry = read_object_entry_10_1(&mut trial, &mut staged_table)?;
            let slot = match entry {
                ObjectEntry10_1::Null => TopologyNameEntry10_1::Null,
                ObjectEntry10_1::BackReference { class_id, key } => {
                    let registered = staged_table.registered_class(key);
                    let class_id = registered.unwrap_or(class_id);
                    if registered.is_some() && class_id != TOPOLOGY_NAME_CLASS_ID {
                        stop = Some(FeatureClassNameStop10_1::TopologyNameBackReference {
                            class_id,
                            key,
                        });
                        trial = reader.reposition_to(topo_offset);
                        TopologyNameEntry10_1::Unsupported { class_id, key }
                    } else {
                        TopologyNameEntry10_1::BackReference { class_id, key }
                    }
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == TOPOLOGY_NAME_CLASS_ID =>
                {
                    let body = read_topology_name_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged_table,
                        key,
                    )?;
                    if let Some(inner) = body.stop.clone() {
                        stop = Some(FeatureClassNameStop10_1::TopologyNameBodyStopped(inner));
                    }
                    TopologyNameEntry10_1::NewObject(Box::new(body))
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    // 非 TopologyName 类：体未知且无外部长度，停止并回退。
                    stop = Some(FeatureClassNameStop10_1::TopologyNameNewObject { class_id, key });
                    trial = reader.reposition_to(topo_offset);
                    staged_table = pre_topology_table;
                    TopologyNameEntry10_1::Unsupported { class_id, key }
                }
            };
            topology_slot = Some(slot);
        }
    }

    use crate::objects::dataset_name::FEATURE_DATASET_NAME_CLASS_ID;

    let workspace_back_reference_path = match &nested {
        FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::BackReference {
            class_id,
            key,
        }) if *class_id == WORKSPACE_NAME_CLASS_ID => staged_table.workspace_path(*key),
        FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::BackReference {
            class_id,
            key,
        }) if *class_id == FEATURE_DATASET_NAME_CLASS_ID => staged_table.feature_dataset_path(*key),
        _ => None,
    }
    .map(str::to_owned);
    let workspace_back_reference_factory = match &nested {
        FeatureClassNameNested10_1::WorkspaceName(WorkspaceNameEntry10_1::BackReference {
            class_id,
            key,
        }) if *class_id == WORKSPACE_NAME_CLASS_ID => staged_table.workspace_factory(*key),
        FeatureClassNameNested10_1::DatasetName(DatasetNameEntry10_1::BackReference {
            class_id,
            key,
        }) if *class_id == FEATURE_DATASET_NAME_CLASS_ID => {
            staged_table.feature_dataset_factory(*key)
        }
        _ => None,
    };
    let result = FeatureClassNamePrefix10_1 {
        key,
        version,
        name,
        secondary_name,
        type_description,
        dataset_name,
        int32_a,
        int32_b,
        selector,
        nested,
        workspace_back_reference_path,
        workspace_back_reference_factory,
        version1_selector,
        topology_slot,
        stop,
        fgdb_wrapper: None,
        coverage_wrapper: None,
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// 从对象头之后的位置读取 FileGDB 10.1 `FgdbFeatureClassName` 外层包装体。
///
/// Load `FileGDB.dll!0x6fa33290`（IPersistStream 表 `0x6fafe0c4` 的 `+0x14`）
/// 读取版本 short、对象偏移 `+0x28` 的 short，再调用对象偏移 `+0x24` 的
/// GdbCore FeatureClassName `IPersistStream::Load`。后者直接消费同一流，故复用
/// [`read_feature_class_name_body_with_depth_10_1`]，不虚构第二个 ObjectStream
/// 头。完整消费或体内已知停止才提交游标和引用表；任何错误均回滚。
pub fn read_fgdb_feature_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<FeatureClassNamePrefix10_1> {
    let mut trial = reader.clone();
    let entry_offset = trial.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("FgdbFeatureClassName 对象体 offset 0x{entry_offset:x}: {reason}"),
        )
    };

    // Load 使用有符号 short 比较 `1 < version`；负位模式按安全子集拒绝。
    let version = trial.read_u16_le()?;
    if (version as i16) > 1 || (version as i16) < 0 {
        return Err(invalid(format!(
            "架构版本 {version} 超出 FgdbFeatureClassName::Load 接受范围（>1 拒绝；负值位模式一并拒绝）"
        )));
    }
    let unknown_short = trial.read_u16_le()?;
    let mut staged_table = table.clone();
    let feature_class =
        read_feature_class_name_payload(&mut trial, max_bytes, &mut staged_table, key, 0)?;

    let mut result = feature_class;
    result.fgdb_wrapper = Some(FgdbFeatureClassNameHeader10_1 {
        version,
        unknown_short,
    });
    mark_feature_class_source(&mut staged_table, FGDB_FEATURE_CLASS_NAME_CLASS_ID, &result);
    *table = staged_table;
    *reader = trial;
    Ok(result)
}

/// CoverageFDB.dll 0x6e0e6150 读取外层标量后委派给内联 FeatureClassName。
pub(crate) fn read_coverage_feature_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<FeatureClassNamePrefix10_1> {
    let mut trial = reader.clone();
    let version = trial.read_u16_le()?;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "CoverageFeatureClassName 版本不支持",
        ));
    }
    let longs = [trial.read_u32_le()? as i32, trial.read_u32_le()? as i32];
    let flag = trial.read_bytes(1)?[0];
    let mut body = read_feature_class_name_payload(&mut trial, max_bytes, table, key, 0)?;
    body.coverage_wrapper = Some(CoverageFeatureClassNameHeader10_1 {
        version,
        longs,
        flag,
    });
    *reader = trial;
    Ok(body)
}
