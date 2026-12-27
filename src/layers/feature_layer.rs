//! ArcMap 10.1 FeatureLayer（要素图层）对象体已确认前缀的严格读取子集。
//!
//! 证据来源：`docs/arcmap-10.1-map-object.md` 的「图层树、可见性与数据源连
//! 接」「FeatureLayer::Load 请求 IID 字节表」「FeatureLayer::Load 中后段补
//! 全」「MapSurround/书签循环接口身份…第五轮」「FDOGraphicsLayer 体闭合
//! …第六轮」各节（2026-11-13/14），以及 `docs/arcmap-10.1-spatial-reference.md`
//! 的「FeatureLayer::Save（0x6f6eb1b0，写侧新证据；归因仍开放）」节。字段序
//! 来自 FeatureLayer.dll 10.1.0.3035（SHA-256 `2baf8706…98bb60`）的
//! `IPersistStream::Load`（RTTI `.?AVFeatureLayer@@` → IPersistStream 子接口
//! 虚表 `0x6f7acfb0` 槽 +0x14 = `0x6f6e9940`）静态反编译；数据源
//! FeatureClassName / WorkspaceName 体字段序来自 GdbCore.dll 10.1.0.3035
//! （SHA-256 `ba5d8f5d…39ca1c4`，`FeatureClassName::Load 0x709b5080`、
//! `WorkspaceName::Load 0x70a27950`，见研究文档第六轮）。全部证据未运行目
//! 标软件。
//!
//! 已确认字段序（Load `0x6f6e9940` 头部段；上限版本 0x22=34，样本值 34）：
//!
//! 1. int16 架构版本（>34 拒绝；比较符号性未闭合，本读取器按无符号解释，
//!    负值位模式一并拒绝，与 map_object/spatial_reference 的版本处理一致）；
//! 2. AfCore String 名称 → obj+0x120；
//! 3. AfCore String 第二名称 → obj+0x124；
//! 4. int16 ×3 → obj+0x128 可见性 VARIANT_BOOL（样本 0xFFFF=TRUE，证据
//!    「确定的」）/ obj+0x12a / obj+0x12c（后两个语义未定，原样保留）；
//! 5. 嵌套 LoadObject（数据源连接，请求 IID
//!    `{4BA33331-D55F-11D1-8882-0000F877762D}`=IName，第五轮修正）：16 零
//!    字节 → 无数据源；键已见 → 回引（无对象体）；新对象且类标识为
//!    FeatureClassName → 读取其完整已确认体（见下）；新对象且类标识非
//!    FeatureClassName → 不支持（对象体无外部长度字段，无法跳过）；
//! 6. 嵌套 LoadObject（请求 IID `{40A9E884-5533-11D0-98BE-00805F7CED21}`=
//!    IFeatureRenderer，第五轮类型库考证）：空标记/回引 → 继续；新对象且
//!    类标识为 SimpleRenderer → 读取其闭合体（feature_layer_tail 模块：含
//!    SimpleMarkerSymbol/RgbColor/LegendGroup/LegendClass 嵌套链）；其他
//!    渲染器类 → 体未闭合，读取对象头后停止；
//! 7. 渲染器槽位为空标记/回引/完整消费的 SimpleRenderer 体时：原样 16 字节
//!    GUID → obj+0x144（非对象头），随后进入后继字段段（第八轮闭合，见
//!    feature_layer_tail 模块 [`SuccessorStop10_1`]）：String → obj+0x154、
//!    double ×2 → obj+0x158/+0x160、short → obj+0x168、IHyperlink
//!    `{3036D35D}` 计数循环、IColor `{20CD40B0}` 槽、String ×2 →
//!    obj+0x1a8/+0x184、int32 → obj+0x188、FieldInfo `{A2BAAE2C}` 计数循
//!    环，在循环后的 ALPC 等未闭合槽位处停止。
//!
//! ## FeatureClassName 体（GdbCore.dll `0x709b5080`，2026-11-14 第六轮闭合）
//!
//! 类身份：CLSID `{198846D0-…}` 由 GetClassID `0x709b3a40` 写出（与 Load 同
//! 虚表 `0x70ad02dc`，this-adjustor 0x20）；10.1 的 C++ 实现类为
//! `FdbFeatureClassName`（RTTI `.?AVFdbFeatureClassName@@`，经典类名仅存于
//! CLSID）。字段序：
//!
//! 1. int16 版本：汇编 `2 < (short)ver` 为**有符号**比较，>2 拒绝（样本 2）；
//! 2. String 名称 → obj+0x1c（样本与图层名同文）；
//! 3. String 第二名称 → obj+0x20（样本为空串，长度前缀 2——勿误读为 int32）；
//! 4. String 类型描述 → obj+0x24（样本「Shapefile 要素类」）；
//! 5. String 数据集名 → obj+0x28（样本「Shape」）；
//! 6. int32 → obj+0x30（样本 1）；int32 → obj+0x34（样本 1）；
//! 7. int16 选择子：==0 → LoadObject（请求 IID
//!    `{FADD975C-E36F-11D1-AA81-00C04FA33A15}`=IWorkspaceName）；!=0 →
//!    LoadObject（`{89E75917-C287-11D1-AA77-00C04FA33A15}`=IDatasetName）
//!    并对 obj+0x3c 做虚调用；
//! 8. 版本 >1：int16 第二选择子：!=0 → LoadObject（
//!    `{505B6FDD-9E6E-42F9-B705-53355B2F1DEF}`=ITopologyName）。
//!
//! 样本对位（`/Maps:0x30a..0x3ed`，辅助观察）：版本 2 @`0x30a`、名称
//! @`0x30c`、空串 @`0x330`、类型描述 @`0x336`、数据集名 @`0x356`、
//! int32 1 @`0x366`、int32 1 @`0x36a`、选择子 0 @`0x36e`、WorkspaceName
//! 对象头 @`0x370`、版本 >1 选择子 0 @`0x3eb`——恰终结于 SimpleRenderer
//! 对象头 @`0x3ed`（FeatureLayer::Load 第 6 步的渲染器槽位）。
//!
//! ## WorkspaceName 体
//!
//! WorkspaceName（GdbCore.dll `0x70a27950`，第六轮闭合）的字段序、类身份与
//! 样本对位见 [`crate::objects::workspace_name`] 模块文档（接线轮自本文件移
//! 入 objects 层，消除 objects→layers 依赖倒置；下方 `pub use` 保留原名重导
//! 出，外部调用与测试不受影响）。
//!
//! 调用约定：调用者先用 [`crate::storage::object_stream::read_header_10_1`] 读取对象
//! 头并比对 [`FEATURE_LAYER_CLASS_ID`]，从对象头之后的位置调用
//! [`read_feature_layer_prefix_10_1`]；本模块不重复读取对象头。嵌套条目用
//! [`crate::storage::object_refs::read_object_entry_10_1`] 分类：登记先于对象体解析
//! 是原生语义；为满足「失败不修改登记表」，分类与登记先发生在调用者登记表
//! 的副本上，全部成功后才整体提交。
//!
//! 样本核对（辅助观察，不作测试依赖）：`samples/测试底图.mxd` /Maps 流内首
//! 个 FeatureLayer——对象头 @`0x296` 类标识与本模块常量逐字节相同（键
//! 32）；体 @`0x2aa` 起与上述字段序逐字段吻合，数据源链
//! FCN(33)→WorkspaceName(34) 全部闭合到 `/Maps:0x3eb`，渲染器槽位
//! SimpleRenderer(35) @`0x3ed` 闭合到 `0x5b0`，后继字段段 `0x5b0..0xafe`
//! 逐字节吻合（第八轮）。样本吻合为辅助观察。
//!
//! 未解决问题（详见证据文档「未解决事项」）：
//! - FeatureLayer 的 +0x144 原样 16 字节 GUID 语义未定性（样本恒 16 零，
//!   非零形态未见过）；「样本与 RTM 3035 不可调和」的旧提法已由归因取证轮
//!   撤销（系 WorkspaceName 体边界与渲染器槽位的双层误读），其后字段段已
//!   闭合至 FieldInfo 计数循环；
//! - FCN 体内 int32 ×2、WorkspaceName 体内 int32、各 String 的业务语义未
//!   定性（类型描述/数据集名为按内容候选），原样保留；
//! - IDatasetName / ITopologyName 槽的 FeatureDatasetName / TopologyName
//!   体已由 `dataset_name` 模块闭合并接入选择子分派（样本两选择子全 0，
//!   布局无字节佐证）；其他 IDatasetName 实现类（UnknownDatasetName 等）
//!   在对象头处停止；
//! - 可见性之外两个 short（obj+0x12a/+0x12c）语义未定，原样保留；
//! - FeatureLayer 版本比较的符号性未闭合（本读取器按无符号解释，较可能的
//!   有符号原生更严）；
//! - 回引条目不校验类标识：样本证据（如 `/Maps:0x2d2c` 对键 32 的回引头）
//!   表明回引头会重复被引对象的类标识，类标识原样保留、由调用者比对。

use crate::layers::feature_layer_tail::{
    SIMPLE_RENDERER_CLASS_ID, SimpleRendererPrefix10_1, SimpleRendererStop10_1, SuccessorStop10_1,
    read_feature_layer_successor_10_1, read_simple_renderer_body_10_1,
};
use crate::objects::dataset_name::{
    TOPOLOGY_NAME_CLASS_ID, TopologyNameBody10_1, TopologyNameStop10_1,
    read_topology_name_body_10_1,
};
use crate::objects::dataset_name_more::{
    DatasetNameMoreStop10_1, NETCDF_FEATURE_CLASS_NAME_CLASS_ID, NetCdfFeatureClassNameBody10_1,
    XY_EVENT_SOURCE_NAME_CLASS_ID, XyEventSourceNameBody10_1,
    read_netcdf_feature_class_name_body_10_1, read_xy_event_source_name_body_10_1,
};
use crate::objects::route_event_name::{
    ROUTE_EVENT_SOURCE_NAME_CLASS_ID, RouteEventSourceNameBody10_1,
    read_route_event_source_name_body_10_1,
};
pub use crate::objects::workspace_name::{
    PropertySetSlot10_1, WORKSPACE_NAME_CLASS_ID, WorkspaceNameEntry10_1, WorkspaceNamePrefix10_1,
    WorkspaceNameStop10_1, read_workspace_name_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// FeatureLayer::Load 接受的最大架构版本：>0x22（34）直接拒绝；样本值 34。
const MAX_ARCHITECTURE_VERSION: u16 = 34;

#[path = "feature_layer_tail/feature_class_name.rs"]
mod feature_class_name;
pub use feature_class_name::*;

#[cfg(test)]
#[path = "feature_layer_tail/feature_class_name_tests.rs"]
mod fgdb_feature_class_name_tests;

/// FeatureLayer 类标识（CLSID）的 16 字节内存序（Data1-3 小端、Data4 原序）。
///
/// GUID 字符串形式为 `{E663A651-8AAD-11D0-BEC7-00805F7C4268}`（Data1=
/// 0xE663A651 → `51 a6 63 e6`，Data2=0x8AAD → `ad 8a`，Data3=0x11D0 →
/// `d0 11`，Data4 原序 `be c7 00 80 5f 7c 42 68`）。三重印证：安装配置
/// `esri.clsid.ecfg` 声明该 CLSID → 类名 FeatureLayer（模块
/// FeatureLayer.dll）；FeatureLayer.dll RTTI 存在 `.?AVFeatureLayer@@`（TD
/// `0x6f7d2a34`）；GetClassID（IPersistStream 虚表 `0x6f7acfb0` 槽 3 =
/// `0x6f6ec450`）写出同一 CLSID。仓库参考样本 `/Maps:0x296` 首个
/// FeatureLayer 对象头的类标识与本常量逐字节相同（键 32）。
pub const FEATURE_LAYER_CLASS_ID: [u8; 16] = [
    0x51, 0xa6, 0x63, 0xe6, 0xad, 0x8a, 0xd0, 0x11, 0xbe, 0xc7, 0x00, 0x80, 0x5f, 0x7c, 0x42, 0x68,
];

/// 可见性字段（obj+0x128）的 VARIANT_BOOL 解释辅助。
///
/// VARIANT_BOOL 的规范取值只有 VARIANT_TRUE（0xFFFF）与 VARIANT_FALSE
/// （0x0000）；规范之外的位模式不做「非零即真」假设（COM 惯例如此，但原生
/// 比较语义未取证），按非规范原样保留。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Visibility10_1 {
    /// 0xFFFF = VARIANT_TRUE（样本值 @`/Maps:0x2f0`）。
    True,
    /// 0x0000 = VARIANT_FALSE。
    False,
    /// 规范取值之外的位模式，原样保留。
    NonCanonical(u16),
}

/// 数据源嵌套条目（请求 IID `{4BA33331-…}`=IName）的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum DataSource10_1 {
    /// 16 字节全零类标识：空引用标记，无键、无对象体。
    Null,
    /// 新 FeatureClassName 对象：已确认体（可为 GdbCore 直接对象，或带
    /// [`FeatureClassNamePrefix10_1::fgdb_wrapper`] 的 FileGDB 外层包装）。
    FeatureClassName(Box<FeatureClassNamePrefix10_1>),
    NetCdfFeatureClassName(Box<NetCdfFeatureClassNameBody10_1>),
    XyEventSourceName(Box<XyEventSourceNameBody10_1>),
    RouteEventSourceName(Box<RouteEventSourceNameBody10_1>),
    /// 键已在本会话登记过的回引条目：其后没有对象体。
    ///
    /// 类标识原样保留、不校验是否为
    /// [`FEATURE_CLASS_NAME_CLASS_ID`]：回引头会重复被引对象的类标识（样本
    /// 证据见模块文档），调用者可自行比对；回引无体、不影响后续字段对位，
    /// 本读取器不据此拒绝。
    BackReference {
        class_id: [u8; 16],
        key: u32,
    },
}

/// FeatureLayer 体渲染器槽位（请求 IID `{40A9E884-…}`=IFeatureRenderer）
/// 的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum RendererSlot10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。
    BackReference {
        class_id: [u8; 16],
        key: u32,
    },
    /// 新 SimpleRenderer 对象（类标识经 [`SIMPLE_RENDERER_CLASS_ID`] 校验）：
    /// 已读取其闭合体（feature_layer_tail 模块：SimpleMarkerSymbol、
    /// RgbColor、LegendGroup、LegendClass 嵌套链）；体内停止时经
    /// [`FeatureLayerStop10_1::RendererBody`] 携带原因。
    SimpleRenderer(Box<SimpleRendererPrefix10_1>),
    ClassBreaksRenderer(Box<super::class_breaks_renderer::ClassBreaksRenderer10_1>),
    NaStopRenderer(Box<super::na_stop_renderer::NaStopRenderer10_1>),
    UniqueValueRenderer(Box<crate::layers::unique_value_renderer::UniqueValueRenderer10_1>),
    /// 不支持的新渲染器类：停止点，
    /// 游标回退到该对象头起点。
    Unsupported {
        class_id: [u8; 16],
        key: u32,
    },
}

pub(crate) fn read_drawing_feature_renderer(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<crate::layers::feature_layer::RendererSlot10_1> {
    use crate::layers::{
        class_breaks_renderer::{CLASS_BREAKS_RENDERER_CLASS_ID, read_class_breaks_renderer_10_1},
        feature_layer::RendererSlot10_1,
        feature_layer_tail::{SIMPLE_RENDERER_CLASS_ID, read_simple_renderer_body_10_1},
        na_stop_renderer::{NA_STOP_RENDERER_CLASS_ID, read_na_stop_renderer},
        unique_value_renderer::{UNIQUE_VALUE_RENDERER_CLASS_ID, read_unique_value_renderer_10_1},
    };
    match read_object_entry_10_1(reader, refs)? {
        ObjectEntry10_1::Null => return Ok(RendererSlot10_1::Null),
        ObjectEntry10_1::BackReference { key, .. } => {
            if let Some(
                class_id @ (SIMPLE_RENDERER_CLASS_ID
                | CLASS_BREAKS_RENDERER_CLASS_ID
                | UNIQUE_VALUE_RENDERER_CLASS_ID
                | NA_STOP_RENDERER_CLASS_ID),
            ) = refs.registered_class(key)
            {
                return Ok(RendererSlot10_1::BackReference { class_id, key });
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: SIMPLE_RENDERER_CLASS_ID,
            key,
        } => {
            let body = read_simple_renderer_body_10_1(reader, max_bytes, refs, key)?;
            if body.stop.is_none() {
                return Ok(RendererSlot10_1::SimpleRenderer(Box::new(body)));
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: CLASS_BREAKS_RENDERER_CLASS_ID,
            key,
        } => {
            let body = read_class_breaks_renderer_10_1(reader, max_bytes, refs, key)?;
            if body.stop.is_none() {
                return Ok(RendererSlot10_1::ClassBreaksRenderer(Box::new(body)));
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: UNIQUE_VALUE_RENDERER_CLASS_ID,
            key,
        } => {
            let body = read_unique_value_renderer_10_1(reader, max_bytes, refs, key)?;
            if body.stop.is_none() {
                return Ok(RendererSlot10_1::UniqueValueRenderer(Box::new(body)));
            }
        }
        ObjectEntry10_1::NewObject {
            class_id: NA_STOP_RENDERER_CLASS_ID,
            ..
        } => {
            return Ok(RendererSlot10_1::NaStopRenderer(Box::new(
                read_na_stop_renderer(reader, max_bytes, refs)?,
            )));
        }
        _ => {}
    }
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "绘制描述中的矢量渲染器尚未读完",
    ))
}

/// FeatureLayer 体读取的停止原因（本读取器为「已确认前缀」语义：始终在最
/// 深可闭合点停止并返回成功）。接线轮起后继段停止透传携带标注环/体类型，
/// 不再 `Copy`/`Eq`（仅 `Clone`/`PartialEq`）。
#[derive(Debug, Clone, PartialEq)]
pub enum FeatureLayerStop10_1 {
    /// 数据源 FeatureClassName 体内（含 WorkspaceName 体）的停止点。
    DataSource(FeatureClassNameStop10_1),
    TabularDataSource(DatasetNameMoreStop10_1),
    /// 数据源之后的首个嵌套对象（请求 IID `{40A9E884-…}`=IFeatureRenderer）
    /// 为未知的新渲染器对象：停在对象头之前。
    RendererNewObject {
        class_id: [u8; 16],
        key: u32,
    },
    /// 渲染器槽的 SimpleRenderer 体自身的停止点（原因透传，见
    /// [`SimpleRendererStop10_1`]）：游标停在其停止点。
    RendererBody(SimpleRendererStop10_1),
    ClassBreaksRendererBody(super::class_breaks_renderer::ClassBreaksRendererStop10_1),
    UniqueValueRendererBody(crate::layers::unique_value_renderer::UniqueValueRendererStop10_1),
    /// 渲染器槽之后的后继字段段（+0x144 GUID 后的 String/double/short、
    /// IHyperlink 循环、IColor 槽、String ×2/int32、FieldInfo 计数循环）的
    /// 停止点（原因透传，见 feature_layer_tail 的 [`SuccessorStop10_1`]）：
    /// 游标停在其停止点。
    Successor(SuccessorStop10_1),
}

/// 10.1 FeatureLayer::Load（`0x6f6e9940`）已确认前缀的解析结果。
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureLayerPrefix10_1 {
    /// 2 字节架构版本 short 的无符号位模式，>34 的位模式一律拒绝。
    ///
    /// 证据：Load `0x6f6e9940` 开头读取后对 >0x22（34）直接拒绝，样本值 34
    /// （`/Maps:0x2aa`）。反编译比较的符号性未闭合：按无符号解释接受
    /// 0..=34；若原生为有符号比较，负值位模式（0x8000..）可能通过原生检
    /// 查，此处一并拒绝（较原生更严，与 map_object/spatial_reference 的版
    /// 本处理一致）。
    pub version: u16,
    /// 图层名称（Load 第 2 步，写入 obj+0x120；样本「龙安镇人民政府工作底
    /// 图用界址点」）。
    pub name: String,
    /// 第二名称（Load 第 3 步，写入 obj+0x124；样本「Shapefile 要素类」）。
    pub secondary_name: String,
    /// obj+0x128 可见性的原始 u16 位模式（VARIANT_BOOL；样本 0xFFFF=TRUE）。
    ///
    /// 可见性结论为「确定的」（代码偏移 + 样本 0xFFFF @`/Maps:0x2f0` 互
    /// 证）；解释辅助见 [`Self::visibility`] 与 [`Visibility10_1`]，规范之
    /// 外的位模式原样保留。
    pub visibility_raw: u16,
    /// obj+0x12a 的 short，语义未定，按无符号位模式原样保留（样本 0x0000）。
    pub unknown_short_a: u16,
    /// obj+0x12c 的 short，语义未定，按无符号位模式原样保留（样本 0x0000）。
    pub unknown_short_b: u16,
    /// Load 第 5 步嵌套数据源条目的分类结果（请求 IID=IName，见
    /// [`DataSource10_1`]）。
    pub data_source: DataSource10_1,
    /// 从已读要素类名称回引恢复的数据源原文。
    pub data_source_reference: Option<crate::storage::object_refs::DatasetSource10_1>,
    /// 数据源之后的首个嵌套对象槽（请求 IID `{40A9E884-…}`=
    /// IFeatureRenderer）分类。`None` = 因数据源体内停止未读取。
    pub renderer: Option<RendererSlot10_1>,
    /// 渲染器槽位为空标记/回引/完整消费的 SimpleRenderer 体时读取的
    /// +0x144 原样 16 字节 GUID。`None` = 未到达。
    pub guid_after_renderer: Option<[u8; 16]>,
    /// +0x144 GUID 之后的后继字段段（第八轮闭合至 FieldInfo 计数循环，见
    /// feature_layer_tail 模块）。`None` = 因数据源/渲染器体内停止未到达。
    pub successor: Option<crate::layers::feature_layer_tail::FeatureLayerSuccessor10_1>,
    /// 停止原因（恒有：本读取器始终在最深可闭合点停止）。
    pub stop: FeatureLayerStop10_1,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}

impl FeatureLayerPrefix10_1 {
    /// 按 VARIANT_BOOL 语义解释可见性原始位模式。
    ///
    /// 0xFFFF → [`Visibility10_1::True`]、0x0000 →
    /// [`Visibility10_1::False`]、其余位模式 → [`Visibility10_1::NonCanonical`]
    /// 原样保留（见枚举文档）。
    pub fn visibility(&self) -> Visibility10_1 {
        match self.visibility_raw {
            0xFFFF => Visibility10_1::True,
            0x0000 => Visibility10_1::False,
            other => Visibility10_1::NonCanonical(other),
        }
    }
}

/// 从对象头之后的位置读取 10.1 FeatureLayer 对象体的已确认前缀，失败时不
/// 推进游标、不修改登记表。
///
/// 起点约定：调用者已用 [`crate::storage::object_stream::read_header_10_1`] 读取对象
/// 头、比对 [`FEATURE_LAYER_CLASS_ID`] 确认类身份，并从对象头之后的位置传
/// 入 Reader；本函数不重复读取对象头。字段序与证据见模块文档。
///
/// `max_bytes` 是资源限额：应用于全部字符串（名称、FCN/WorkspaceName 体内
/// 各字符串）的声明长度（含终止零、不含 4 字节前缀），在任何读取与分配之
/// 前检查；`usize::MAX` 表示不额外设限，此时超长流按短读失败。
///
/// 数据源条目经 [`crate::storage::object_refs::read_object_entry_10_1`] 分类并登记：
/// 16 零字节为空引用，已登记的键为无体回引。新对象按类标识分派到
/// FeatureClassName、FgdbFeatureClassName、CoverageFeatureClassName、NetCDFFeatureClassName、
/// XYEventSourceName、RouteEventSourceName 的对象体读取器。名称体内的停止传播为数据源停止点。
/// 未支持的类标识返回
/// [`ErrorKind::Unsupported`]——嵌套对象体没有外部长度字段，本读取器无法
/// 跳过未知类继续解析，调用者不能把该流继续当作 FeatureLayer 前缀消费。
/// 分类依赖登记表状态：空表会把实际的回引分类为新对象（流内无法局部区分，
/// 与原生一致）。登记先于对象体解析是原生语义；为保证「失败不修改登记
/// 表」，登记先发生在调用者登记表的副本上，全部成功后才整体提交。
///
/// 全部字段在 trial 游标上读取，完整成功才提交（停止点也是成功）；任何失
/// 败路径都不推进调用者游标。错误位置相对于传入 Reader，调用方需另外记录
/// 流和对象身份。这是严格安全子集，不代表完整原生 Load 行为，通过也不代表
/// MXD 格式已验证。
pub fn read_feature_layer_prefix_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<FeatureLayerPrefix10_1> {
    // 全部字段在 trial 游标上读取，完整成功才提交；任何失败路径都不推进原游标。
    let mut trial = reader.clone();
    let entry_offset = trial.position();

    // 1. 2 字节架构版本：无符号解释，>34 直接拒绝（原生 >0x22 拒绝）。
    let version = trial.read_u16_le()?;
    if version > MAX_ARCHITECTURE_VERSION {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "FeatureLayer 对象体 offset 0x{entry_offset:x}: 架构版本 {version} 超出 \
                 FeatureLayer::Load 接受范围（>0x22/34 直接拒绝）"
            ),
        ));
    }

    // 2/3. 两个名称字符串：AfCore String 布局（证据见模块文档），各自受
    // max_bytes 限额约束。
    let name = read_string_10_1(&mut trial, max_bytes)?;
    let secondary_name = read_string_10_1(&mut trial, max_bytes)?;

    // 4. int16 ×3：+0x128 可见性（VARIANT_BOOL，解释辅助见 visibility()）、
    // +0x12a/+0x12c 语义未定，均按原始位模式保留、不校验。
    let visibility_raw = trial.read_u16_le()?;
    let unknown_short_a = trial.read_u16_le()?;
    let unknown_short_b = trial.read_u16_le()?;

    // 5. 嵌套数据源条目：object_refs 的分类状态机（Null/回引/新对象）。
    // 登记先于对象体解析是原生语义；为满足「失败不修改登记表」，分类与
    // 登记先发生在调用者登记表的副本上，全部成功后才整体提交。
    let nested_offset = trial.position();
    let mut staged_table = table.clone();
    let mut data_source_stop = None;
    let data_source = match read_object_entry_10_1(&mut trial, &mut staged_table)? {
        ObjectEntry10_1::Null => DataSource10_1::Null,
        ObjectEntry10_1::BackReference { class_id, key } => {
            DataSource10_1::BackReference { class_id, key }
        }
        ObjectEntry10_1::NewObject { class_id, key } if class_id == FEATURE_CLASS_NAME_CLASS_ID => {
            // FeatureClassName 完整已确认体(第六轮闭合)。体内停止传播为本
            // 读取器的 DataSource 停止;截断/版本超限等错误向上传播。
            let fcn =
                read_feature_class_name_body_10_1(&mut trial, max_bytes, &mut staged_table, key)?;
            data_source_stop = fcn.stop.clone().map(FeatureLayerStop10_1::DataSource);
            DataSource10_1::FeatureClassName(Box::new(fcn))
        }
        ObjectEntry10_1::NewObject { class_id, key }
            if class_id == FGDB_FEATURE_CLASS_NAME_CLASS_ID =>
        {
            let fgdb = read_fgdb_feature_class_name_body_10_1(
                &mut trial,
                max_bytes,
                &mut staged_table,
                key,
            )?;
            data_source_stop = fgdb.stop.clone().map(FeatureLayerStop10_1::DataSource);
            DataSource10_1::FeatureClassName(Box::new(fgdb))
        }
        ObjectEntry10_1::NewObject {
            class_id: COVERAGE_FEATURE_CLASS_NAME_CLASS_ID,
            key,
        } => {
            let body = read_coverage_feature_class_name_body_10_1(
                &mut trial,
                max_bytes,
                &mut staged_table,
                key,
            )?;
            data_source_stop = body.stop.clone().map(FeatureLayerStop10_1::DataSource);
            DataSource10_1::FeatureClassName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: NETCDF_FEATURE_CLASS_NAME_CLASS_ID,
            key,
        } => {
            let body = read_netcdf_feature_class_name_body_10_1(
                &mut trial,
                max_bytes,
                &mut staged_table,
                key,
            )?;
            data_source_stop = body
                .stop
                .clone()
                .map(FeatureLayerStop10_1::TabularDataSource);
            DataSource10_1::NetCdfFeatureClassName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: XY_EVENT_SOURCE_NAME_CLASS_ID,
            key,
        } => {
            let body =
                read_xy_event_source_name_body_10_1(&mut trial, max_bytes, &mut staged_table, key)?;
            data_source_stop = body
                .stop
                .clone()
                .map(FeatureLayerStop10_1::TabularDataSource);
            DataSource10_1::XyEventSourceName(Box::new(body))
        }
        ObjectEntry10_1::NewObject {
            class_id: ROUTE_EVENT_SOURCE_NAME_CLASS_ID,
            key,
        } => {
            let body = read_route_event_source_name_body_10_1(
                &mut trial,
                max_bytes,
                &mut staged_table,
                key,
            )?;
            data_source_stop = body
                .stop
                .clone()
                .map(FeatureLayerStop10_1::TabularDataSource);
            DataSource10_1::RouteEventSourceName(Box::new(body))
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            // 新对象体没有外部长度字段，未知类直接报错，原游标与登记表不动
            // （键虽已被分类状态机登记进副本，副本随失败丢弃）。
            let id: String = class_id.iter().map(|byte| format!("{byte:02x}")).collect();
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "FeatureLayer 数据源对象 offset 0x{nested_offset:x}: 类标识 {id}（键 \
                     {key}）无法按受支持的 FeatureClassName 等数据源格式读取，且对象体无外部长度字段，无法跳过"
                ),
            ));
        }
    };

    // 6. 渲染器槽位（请求 IID {40A9E884-…}=IFeatureRenderer）：仅当数据源
    //    已完整消费（含 FCN 体内无停止）时到达。分派已知渲染器，
    //    未知类在对象头处停止。
    let mut renderer = None;
    let mut guid_after_renderer = None;
    let mut successor_result = None;
    let stop = match data_source_stop {
        Some(stop) => stop,
        None => {
            let slot_offset = trial.position();
            let saved_table = staged_table.clone();
            let entry = read_object_entry_10_1(&mut trial, &mut staged_table)?;
            let mut renderer_stop = None;
            let slot = match entry {
                ObjectEntry10_1::Null => RendererSlot10_1::Null,
                ObjectEntry10_1::BackReference { class_id, key } => {
                    RendererSlot10_1::BackReference { class_id, key }
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == SIMPLE_RENDERER_CLASS_ID =>
                {
                    let body = read_simple_renderer_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged_table,
                        key,
                    )?;
                    if let Some(inner) = body.stop {
                        renderer_stop = Some(FeatureLayerStop10_1::RendererBody(inner));
                    }
                    RendererSlot10_1::SimpleRenderer(Box::new(body))
                }
                ObjectEntry10_1::NewObject {
                    class_id: crate::layers::unique_value_renderer::UNIQUE_VALUE_RENDERER_CLASS_ID,
                    key,
                } => {
                    let body =
                        crate::layers::unique_value_renderer::read_unique_value_renderer_10_1(
                            &mut trial,
                            max_bytes,
                            &mut staged_table,
                            key,
                        )?;
                    renderer_stop = body
                        .stop
                        .clone()
                        .map(FeatureLayerStop10_1::UniqueValueRendererBody);
                    RendererSlot10_1::UniqueValueRenderer(Box::new(body))
                }
                ObjectEntry10_1::NewObject {
                    class_id: super::na_stop_renderer::NA_STOP_RENDERER_CLASS_ID,
                    ..
                } => RendererSlot10_1::NaStopRenderer(Box::new(
                    super::na_stop_renderer::read_na_stop_renderer(
                        &mut trial,
                        max_bytes,
                        &mut staged_table,
                    )?,
                )),
                ObjectEntry10_1::NewObject {
                    class_id: super::class_breaks_renderer::CLASS_BREAKS_RENDERER_CLASS_ID,
                    key,
                } => {
                    let body = super::class_breaks_renderer::read_class_breaks_renderer_10_1(
                        &mut trial,
                        max_bytes,
                        &mut staged_table,
                        key,
                    )?;
                    renderer_stop = body
                        .stop
                        .clone()
                        .map(FeatureLayerStop10_1::ClassBreaksRendererBody);
                    RendererSlot10_1::ClassBreaksRenderer(Box::new(body))
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    // 其他渲染器类：体未知且无外部长度，回退到槽位起点（不
                    // 保留该键），其后字段不可达。
                    staged_table = saved_table;
                    trial = reader.reposition_to(slot_offset);
                    renderer_stop = Some(FeatureLayerStop10_1::RendererNewObject { class_id, key });
                    RendererSlot10_1::Unsupported { class_id, key }
                }
            };
            renderer = Some(slot);
            match renderer_stop {
                Some(stop) => stop,
                None => {
                    // 7. +0x144 原样 16 字节 GUID（非对象头），随后进入后继
                    //    字段段（第八轮闭合至 FieldInfo 计数循环；其后 ALPC
                    //    等槽位未闭合，读取器在后继段的停止点停止）。
                    guid_after_renderer =
                        Some(trial.read_bytes(16)?.try_into().expect("固定 16 字节"));
                    let successor = read_feature_layer_successor_10_1(
                        &mut trial,
                        version,
                        max_bytes,
                        &mut staged_table,
                    )?;
                    let stop = FeatureLayerStop10_1::Successor(successor.stop.clone());
                    successor_result = Some(successor);
                    stop
                }
            }
        }
    };

    let data_source_reference = match &data_source {
        DataSource10_1::BackReference { class_id, key }
            if matches!(
                *class_id,
                FEATURE_CLASS_NAME_CLASS_ID | FGDB_FEATURE_CLASS_NAME_CLASS_ID
            ) =>
        {
            staged_table.dataset_source(*class_id, *key).cloned()
        }
        _ => None,
    };
    let result = FeatureLayerPrefix10_1 {
        version,
        name,
        secondary_name,
        visibility_raw,
        unknown_short_a,
        unknown_short_b,
        data_source,
        data_source_reference,
        renderer,
        guid_after_renderer,
        successor: successor_result,
        stop,
        remaining_bytes: trial.remaining(),
    };
    *table = staged_table;
    *reader = trial;
    Ok(result)
}
