//! ArcMap 10.1 PropertySet（esriSystem 属性集 coclass）对象体的严格读取器。
//!
//! 证据来源：`docs/arcmap-10.1-property-set.md`（本轮研究记录）。原生实现为
//! **SystemCore.dll 10.1.0.3035**（`temp/arcgis101-bin/` 既有基线，SHA-256
//! `f63cf949…e3ad1a`，pefile FileVersion/ProductVersion 10.1.0.3035；安装配
//! 置 `esri.clsid.xml` 声明 `{588E5A11-D09B-11D1-AA7C-00C04FA33A15}` progID
//! `PropertySet` 模块 SystemCore.dll）。
//!
//! ## 定位链（10.1 静态映像 VA，ImageBase `0x7ffb0000`）
//!
//! CLSID 字节常量 `0x8007190c` → GetClassID `0x7ffd3040`（把 `0x8007190c`
//! 常量原样写出 16 字节，esri.clsid 声明、GetClassID 写出与样本对象头三方
//! 互证）→ GetClassID 数据引用 `0x8007184c`（adjustor thunk）→ IPersistStream
//! 虚表 **`0x80071840`**（8 槽：+0x00/04/08 为 QI/AddRef/Release 的 adjustor
//! thunk，+0x0c = GetClassID thunk `0x7ffd5570`，+0x10 = IsDirty `0x80053770`
//! （读 this+4 字节标志），**+0x14 = Load thunk `0x7ffd5560` → 实体
//! `0x7ffd3080`**，+0x18 = Save thunk `0x7ffd55c0` → 实体 `0x7ffd3280`，
//! +0x1c = GetSizeMax thunk `0x7ffd5550` → `0x80056620`）。同族虚表复核：
//! PropertySet 的 RTTI `.?AVPropertySet@@`（TypeDescriptor `0x800a69a8`）派
//! 出 7 个子接口 COL，本虚表 [-1] = COL `0x8008381c`。
//!
//! ## Load `0x7ffd3080` 字段序（证据：确定的）
//!
//! 1. int16 版本：汇编 `cmp word [esp+0x14],1; jle ok; mov eax,0x80004005`
//!    ——**有符号**比较，>1 拒绝 `0x80004005`；负值位模式原生通过，本读取
//!    器一并拒绝（较原生更严，写侧 Save 恒写 1，负值无写侧来源）；
//! 2. int32 属性计数：原生 `0 < 计数` 才进循环（≤0 直接成功返回，负数按空
//!    集合），本读取器对负计数显式拒绝（较原生更严，同 element_collection
//!    的处理）；
//! 3. 循环计数次，每条目 = [键名 + 值 Variant]：
//!    - 键名：`String::Read`（AfCore String 布局：4 字节 cb 含 UTF-16LE 终
//!      止零 + 载荷，经 [`crate::stream::native_string::read_string_10_1`]）；
//!    - 值：`Variant::Read(stream, true)`（SystemCore 本地编译副本，签名
//!      `?Read@Variant@@QAEJPAUIStream@@_N@Z` 与 AfCore 导出 `0x68a7c6a0`
//!      同名同参；AfCore 副本 VARTYPE 表见下）。值存入条目对象 +0x8 槽。
//!    任一读取失败即中止返回，无尾随字段。
//!
//! ## Variant::Read（AfCore `0x68a7c6a0`，非数组分支）的 VARTYPE 表
//!
//! 2 字节小端 VARTYPE 前缀；`true` 实参跳过版本读后的定位调用。分支：
//! VT_EMPTY(0)/VT_NULL(1) 无载荷；VT_I2(2)/VT_BOOL(11) 2 字节；VT_I4(3)/
//! VT_ERROR(10) 4 字节；VT_R4(4) 4 字节；VT_R8(5)/VT_DATE(7) 8 字节；
//! VT_CY(6) 8 字节；VT_BSTR(8) 走 AfCore `String::Read`（cb 含终止零布局，
//! **不是** VariantStream `ReadString` 的 `n*2+2` 码元布局）；VT_I1(0x10)/
//! VT_UI1(0x11) 1 字节；VT_UI2(0x12) 2 字节；VT_UI4(0x13) 4 字节；其余
//! VARTYPE 返回 `0x80004005`。VT_DISPATCH(9)/VT_UNKNOWN(13) 走 AfCore
//! 普通 IStream 下 `LoadObject` 读取 16 字节类 GUID、无键；类 GUID 全零的
//! 空对象子集映射为 `PropertyValue10_1::NullObject`，非零类 GUID 显式不支持。
//! 若调用上下文已确认 ObjectStream，应使用独立 API
//! [`read_property_set_object_stream_10_1`]：它读取 GUID 和共享键，分派
//! PropertySet 及已确认的 SystemCore 数组对象。一维定宽和 BSTR Variant
//! 数组使用独立的内联布局。
//!
//! ## Save `0x7ffd3280`（写方向互证，证据：确定的）
//!
//! 版本 short 写静态常量 `DAT_8006d0e4`（内存字节 `01 00`，**恒写 1**）→
//! int32 计数（成员 this-0x10）→ 循环 [键 `String::Write` + 值
//! `Variant::Write(variant, stream, true)`]，与 Load 逐字段对称。
//!
//! ## 样本对位（辅助观察）
//!
//! 仓库参考样本 /Maps 流内 2 个 PropertySet 实例（均为 WorkspaceName 体
//! IPropertySet 槽的新对象），体逐字节吻合：
//! - 键 1547 @`0x147e5`：版本 1 + 计数 1 + 键 `"DATABASE"` + VT_BSTR 路径
//!   值（42 字节 cb）——体恰终结于外层 WorkspaceName 的工厂标志字节
//!   `01` @`0x14845`（工厂 CLSID = `{4C91D963-…}` RasterWorkspaceFactory）；
//! - 键 2027 @`0x219a0`：同构（路径 cb 62），终结于工厂标志 `01`
//!   @`0x21a14`（`{A06ADB96-…}` ShapefileWorkspaceFactory）。
//! 样本仅覆盖版本 1、计数 1、VT_BSTR 值；其余分支无样本字节佐证。
//!
//! ## 建议接入点（不在本轮改动）
//!
//! - `feature_layer::read_workspace_name_body_10_1` 的 IPropertySet 槽
//!   （`WorkspaceNameStop10_1::PropertySetNewObject` 停止点）：类标识命中本
//!   常量时改调 [`read_property_set_10_1`];
//! - `dataset_name` / `feature_layer` 的同名停止点传播链;
//! - 其他 WorkspaceName/连接属性宿主。
//!
//! 调用约定与事务性：调用者已用 [`crate::storage::object_stream::read_header_10_1`]
//! 读取对象头、比对 [`PROPERTY_SET_CLASS_ID`] 确认类身份，从对象头之后的位
//! 置传入 Reader；本函数不重复读取对象头。全部字段在 trial 游标上读取，成
//! 功返回才提交；任何失败（截断、版本超限、负计数、限额、未知 VARTYPE、
//! 对象/数组分支）都不推进调用者游标。`max_bytes` 约束键名与 BSTR 值的声
//! 明长度，并在任何条目读取之前预检「计数 × 每条目最小 6 字节」。
//! 旧入口 `table` 参数仅为与同类读取器签名一致，登记表不被读取或修改；
//! ObjectStream 解析使用新 API。这是仅覆盖上述分支的严格安全子集，
//! 不代表完整原生 Load 行为，通过也不代表 MXD 格式已验证。
//!
//! 未解决问题（详见证据文档「开放项」）：SystemCore 本地 `Variant::Read`
//! 编译副本与 AfCore 副本的逐 VARTYPE 对照仅覆盖签名与样本 VT_BSTR 分支；
//! 各值的业务语义（DATABASE/连接属性候选）未定性；版本 0 无样本佐证；
//! 全部结论为静态观察，未经目标软件运行验证。

use crate::layers::dep_tail::{
    TIME_CLASS_ID, TIME_EXTENT_CLASS_ID, TIME_REFERENCE_CLASS_ID, TimeBody10_1, TimeExtentBody10_1,
    TimeReferenceBody10_1, TimeZoneInfoSlot10_1, read_time_body_10_1, read_time_extent_body_10_1,
    read_time_reference_body_10_1,
};
use crate::layers::image_server_rules::{
    RASTER_COLORMAP, RASTER_HISTOGRAM, RASTER_INFO_CLASS_ID, RASTER_INFOS_CLASS_ID,
    RASTER_STATISTICS, RasterInfoVariantBody10_1, RasterTemplateInput10_1, RasterVariantBody10_1,
    function_max_version, read_input_body, read_raster_info_variant_body_10_1,
    read_raster_variant_body_10_1, supports_function_arguments,
};
use crate::layers::raster_dataset_name::{LONG_ARRAY_CLASS_ID, read_long_array_body};
use crate::layers::raster_renderer::{
    DOUBLE_ARRAY_CLASS_ID, STATS_HISTOGRAM_CLASS_ID, read_double_array_body,
};
use crate::layers::time_layer_track_extension::{
    TIME_WINDOW_CLASS_ID, TimeWindow10_1, read_time_window,
};
use crate::objects::color_ramp::{
    ALGORITHMIC_COLOR_RAMP_CLASS_ID, ColorRampSlot10_1, MULTI_PART_COLOR_RAMP_CLASS_ID,
    PRESET_COLOR_RAMP_CLASS_ID, RANDOM_COLOR_RAMP_CLASS_ID, nested_ramp_stop,
    read_color_ramp_body_for_class_10_1,
};
use crate::objects::display_color::{ColorBody10_1, read_color_body_for_class_10_1};
use crate::objects::display_symbol::{
    GraphicAttributeList10_1, is_graphic_attribute_object, read_graphic_attribute_list_10_1,
};
use crate::objects::envelope::{
    ENVELOPE_CLASS_ID, SpatialReferenceEntry10_1, read_spatial_reference_body_10_1,
};
use crate::objects::geometry::{
    GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID,
    POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID, read_keyed_geometry_body_10_1,
};
use crate::objects::number_format::{NumberFormatSlot10_1, read_number_format_body_for_class_10_1};
use crate::objects::string_array::{STR_ARRAY_CLASS_ID, read_string_array_body_10_1};
use crate::objects::uid::{UID_CLASS_ID, UidBody10_1, read_uid_body_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use crate::stream::variant_array::{ClassVariantArray10_1, read_class_variant_array_10_1};
use std::io::{self, ErrorKind};
use std::sync::Arc;

/// PropertySet::Load 接受的最大版本：汇编 `cmp word,1; jle` 有符号比较，>1
/// 拒绝；Save 恒写 1；样本两实例均为 1。
const MAX_BODY_VERSION: i16 = 1;

/// 每个属性条目的最小流内字节数：键名 String 最小 4 字节（cb=0 空串）+
/// 值 Variant 最小 2 字节（无载荷 VARTYPE）。用于计数 ×最小条目的限额预检。
const MIN_ENTRY_BYTES: usize = 6;
/// 递归 PropertySet 与数组共用一个深度限额。
const MAX_NESTED_VARIANT_OBJECTS: usize = 64;
pub(crate) const RASTER_SCALAR_CLASS_ID: [u8; 16] = [
    0x59, 0xbf, 0xb2, 0xa5, 0x76, 0x78, 0xac, 0x4b, 0xab, 0x34, 0x7c, 0x2f, 0x36, 0x84, 0xb9, 0x5f,
];
pub(crate) const RASTER_ARGUMENT_ARRAY_CLASS_ID: [u8; 16] = [
    0x90, 0xcb, 0x6d, 0x92, 0x33, 0xda, 0xa2, 0x45, 0x8a, 0x24, 0x90, 0x7b, 0x66, 0x36, 0x7a, 0xa9,
];
pub(crate) const VAR_ARRAY_CLASS_ID: [u8; 16] = [
    0x74, 0x04, 0x2f, 0x76, 0xa2, 0xec, 0x5b, 0x47, 0x99, 0xf4, 0x26, 0x67, 0x8d, 0x79, 0x43, 0x6e,
];
pub(crate) const VAR_STR_ARRAY_CLASS_ID: [u8; 16] = [
    0xe7, 0x08, 0x57, 0x48, 0xbd, 0x6e, 0x5f, 0x41, 0xaa, 0x56, 0x7c, 0xd1, 0x78, 0x2a, 0xec, 0xd1,
];
pub(crate) const PROPERTY_SET_ARRAY_CLASS_ID: [u8; 16] = [
    0x8a, 0xbd, 0x4b, 0xc9, 0x33, 0xec, 0x21, 0x49, 0x8e, 0xc3, 0x6a, 0xd4, 0xb3, 0x32, 0x32, 0xc3,
];
const VALUE_ARRAY_CLASS_ID: [u8; 16] = [
    0xb6, 0xbb, 0x78, 0x0d, 0x8b, 0xad, 0x25, 0x4f, 0xa9, 0xf5, 0x44, 0x36, 0xed, 0xf9, 0xd2, 0x17,
];

/// PropertySet 类标识（CLSID）的 16 字节内存序（Data1-3 小端、Data4 原序）。
///
/// GUID 字符串形式为 `{588E5A11-D09B-11D1-AA7C-00C04FA33A15}`。证据：
/// esri.clsid.xml 声明（模块 SystemCore.dll，progID `PropertySet`）；
/// SystemCore.dll GetClassID `0x7ffd3040` 写出 `.rdata` 常量 `0x8007190c`
/// 的同一 CLSID；仓库参考样本 /Maps 流 `0x147e5`/`0x219a0` 两处对象头的类
/// 标识与本常量逐字节相同（辅助观察）。
pub const PROPERTY_SET_CLASS_ID: [u8; 16] = [
    0x11, 0x5a, 0x8e, 0x58, 0x9b, 0xd0, 0xd1, 0x11, 0xaa, 0x7c, 0x00, 0xc0, 0x4f, 0xa3, 0x3a, 0x15,
];

/// PropertySetProperty 类标识（CLSID）的 16 字节内存序，供诊断对照。
///
/// GUID 字符串形式为 `{5B6D2B14-F64A-4457-84E0-617AE2130FF9}`（esri.clsid
/// 声明 SystemCore.dll）。esriSystem 的键值对 coclass；本模块不读取其对象
/// 体（样本未见实例，属性集流内编码为键名+值内联，未出现该类对象头）。
pub const PROPERTY_SET_PROPERTY_CLASS_ID: [u8; 16] = [
    0x14, 0x2b, 0x6d, 0x5b, 0x4a, 0xf6, 0x57, 0x44, 0x84, 0xe0, 0x61, 0x7a, 0xe2, 0x13, 0x0f, 0xf9,
];

/// PropertySet 值 Variant 的已确认分支（`Variant::Read`）。
///
/// 固定宽度值不转换成有符号数、浮点数或布尔语义，仅原样保留位模式；
/// 字符串经 AfCore String 布局解码。对象（9/13）分支接入已闭合的「类
/// GUID 全零 → 空对象」子集（`NullObject`，经
/// [`crate::objects::variant_object_branch`]），非零类 GUID 显式不支持。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyValue10_1 {
    /// VT_EMPTY(0)：无载荷。
    Empty,
    /// VT_NULL(1)：无载荷。
    Null,
    /// VT_DISPATCH(9) / VT_UNKNOWN(13)：类 GUID 全零的空对象（原生
    /// `LoadObject` 返回 S_OK 且出参保持 NULL，流内恰 16 字节零）。
    NullObject,
    /// VT_I2(2) / VT_BOOL(11)：2 字节原样位模式。
    Raw2([u8; 2]),
    /// VT_I4(3) / VT_ERROR(10) / VT_R4(4)：4 字节原样位模式。
    Raw4([u8; 4]),
    /// VT_R8(5) / VT_DATE(7) / VT_CY(6)：8 字节原样位模式。
    Raw8([u8; 8]),
    /// VT_BSTR(8)：AfCore String 布局（4 字节 cb 含 UTF-16LE 终止零）。
    String(String),
    /// VT_I1(0x10) / VT_UI1(0x11)：1 字节原样位模式。
    Raw1([u8; 1]),
    /// VT_UI2(0x12)：2 字节原样位模式。
    Ui2([u8; 2]),
    /// VT_UI4(0x13)：4 字节原样位模式。
    Ui4([u8; 4]),
    /// 已确认元素类型的一维数组。
    Array(ClassVariantArray10_1),
}

/// 单个属性条目：键名（AfCore String）+ 值 Variant。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyEntry10_1 {
    /// 键名（流内 String::Read → 条目对象 +0x0 槽；业务语义按内容候选，
    /// 样本键名 `"DATABASE"` 为工作空间连接属性）。
    pub key: String,
    /// 值 Variant（流内 Variant::Read → 条目对象 +0x8 槽）。
    pub value: PropertyValue10_1,
}

/// 10.1 PropertySet::Load（`0x7ffd3080`）可读取的对象体。
#[derive(Debug, Clone, PartialEq)]
pub struct PropertySet10_1 {
    /// 2 字节版本 short 的无符号位模式。
    ///
    /// 原生有符号比较 >1 拒绝（`0x80004005`）、负值位模式原生通过；本报
    /// 取器接受 0..=1 并拒绝负值（较原生更严：写侧 Save 恒写 1，负值无写
    /// 侧来源）。版本 0 与 1 的字段序相同（Load 无版本分支，仅上限拒绝）。
    pub version: u16,
    /// int32 属性计数的无符号值。原生对 ≤0 计数不进循环直接成功；本读取
    /// 器对负计数显式拒绝（较原生更严），0 表示空属性集。
    pub count: u32,
    /// 已消费的属性条目（完整消费时长度 == 计数）。
    pub entries: Vec<PropertyEntry10_1>,
    /// 体之后的剩余字节数（体无外部长度；正常输入中该体恰在宿主对象的下
    /// 一字段处终结）。
    pub remaining_bytes: usize,
}

/// 从对象头之后的位置读取 10.1 PropertySet 对象体的严格子集，失败时不推
/// 进游标。
///
/// 字段序、VARTYPE 表与证据见模块文档。VT_BSTR 的字符串载荷与键名共用
/// AfCore String 布局，`max_bytes` 约束两者声明长度；`usize::MAX` 表示不额
/// 外设限。此入口保留普通 IStream 的保守上下文，不把 `table` 当作
/// ObjectStream 会话。需要会话引用表时使用独立的
/// [`read_property_set_object_stream_10_1`]。
pub fn read_property_set_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<PropertySet10_1> {
    let _ = table;
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("PropertySet 对象体 offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();

    // 1. int16 版本：原生有符号 `cmp word,1; jle`，>1 拒绝；负值一并拒绝。
    let version = trial.read_u16_le()?;
    if (version as i16) > MAX_BODY_VERSION || (version as i16) < 0 {
        return Err(invalid(format!(
            "版本位模式 {version}（0x{version:04x}）超出原生接受范围 0..=1（Load 0x7ffd3080 \
             有符号比较 >1 拒绝 0x80004005；Save 0x7ffd3280 恒写 1；负值位模式原生通过，\
             本读取器一并拒绝，较原生更严）"
        )));
    }

    // 2. int32 计数：原生仅正数进入循环（≤0 直接成功）；负数显式拒绝。
    let count_offset = trial.position();
    let count_raw = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    if count_raw < 0 {
        return Err(invalid(format!(
            "属性计数 offset 0x{count_offset:x} 为负数（{count_raw}）：原生按 ≤0 不进循环直\
             接成功，负数语义未知，本读取器拒绝"
        )));
    }
    let count = count_raw as usize;

    // 3. 限额预检（在任何条目读取之前）：计数 × 每条目最小 6 字节。
    let min_total = count
        .checked_mul(MIN_ENTRY_BYTES)
        .ok_or_else(|| invalid("属性计数 × 最小条目字节数在 usize 上溢出".to_string()))?;
    if min_total > max_bytes {
        return Err(invalid(format!(
            "声明计数 {count_raw} × 最小条目字节数 {MIN_ENTRY_BYTES} 超过资源限额 {max_bytes}，\
             在任何条目读取之前拒绝"
        )));
    }

    // 4. 条目循环：[键名 String + 值 Variant]。
    let mut entries = Vec::new();
    for index in 0..count {
        let key = read_string_10_1(&mut trial, max_bytes)
            .map_err(|error| invalid(format!("条目 {index} 键名读取失败：{error}")))?;
        let value = read_variant_10_1(&mut trial, max_bytes)
            .map_err(|error| invalid(format!("条目 {index}（键 {key:?}）的值读取失败：{error}")))?;
        entries.push(PropertyEntry10_1 { key, value });
    }

    let result = PropertySet10_1 {
        version,
        count: count_raw as u32,
        entries,
        remaining_bytes: trial.remaining(),
    };
    *reader = trial;
    Ok(result)
}
/// 读取一个 `Variant::Read`（AfCore `0x68a7c6a0`）值，失败时
/// 不推进游标。
///
/// VARTYPE 表见模块文档；对象分支（9/13）接入「类 GUID 全零 → 空对象」
/// 已闭合子集（非零类 GUID 仍显式拒绝），支持定宽与 BSTR 数组；
/// 未知 VARTYPE 与原生 default 分支一致返回错误。标量字符串为 AfCore String
/// 布局（`String::Read`，4 字节 cb 含 UTF-16LE 终止零）。
pub fn read_variant_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<PropertyValue10_1> {
    read_variant_layout_10_1(reader, max_bytes, false)
}

fn read_variant_layout_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    padded: bool,
) -> io::Result<PropertyValue10_1> {
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("Variant 值 offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();
    let value_type = trial.read_u16_le()?;
    if padded {
        // 0x68a7c6fd：Read(false) 从 VARTYPE 之后跳过十四字节。
        trial.read_bytes(14)?;
    }
    if value_type & 0x2000 != 0 {
        let array = read_class_variant_array_10_1(&mut trial, value_type & !0x2000, max_bytes)?;
        *reader = trial;
        return Ok(PropertyValue10_1::Array(array));
    }
    let value = match value_type {
        0 => PropertyValue10_1::Empty,
        1 => PropertyValue10_1::Null,
        2 | 11 => PropertyValue10_1::Raw2(trial.read_bytes(2)?.try_into().unwrap()),
        3 | 10 | 4 => PropertyValue10_1::Raw4(trial.read_bytes(4)?.try_into().unwrap()),
        5 | 7 | 6 => PropertyValue10_1::Raw8(trial.read_bytes(8)?.try_into().unwrap()),
        8 => PropertyValue10_1::String(read_string_10_1(&mut trial, max_bytes)?),
        9 | 13 => {
            if padded {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    "带保留区的 Variant 对象值尚未支持",
                ));
            }
            // 该公开入口保留普通 IStream 的上下文语义，不推断其实现 IObjectStream。
            let mut branch = reader.clone();
            let value =
                match crate::objects::variant_object_branch::read_variant_object_branch_10_1(
                    &mut branch,
                )? {
                    crate::objects::variant_object_branch::VariantObjectBranch10_1::Null => {
                        PropertyValue10_1::NullObject
                    }
                };
            *reader = branch;
            return Ok(value);
        }
        0x10 | 0x11 => PropertyValue10_1::Raw1(trial.read_bytes(1)?.try_into().unwrap()),
        0x12 => PropertyValue10_1::Ui2(trial.read_bytes(2)?.try_into().unwrap()),
        0x13 => PropertyValue10_1::Ui4(trial.read_bytes(4)?.try_into().unwrap()),
        _ => {
            return Err(invalid(format!(
                "VARTYPE {value_type} 超出 Variant::Read 已确认分支（原生 default 返回 \
                 0x80004005）"
            )));
        }
    };
    *reader = trial;
    Ok(value)
}

/// 保留对象体的原字节，以其编码比较坐标、统计量和 NaN 的位模式。
#[derive(Debug, Clone)]
pub struct EncodedVariantObject10_1<T> {
    pub class_id: [u8; 16],
    pub key: u32,
    bytes: Arc<[u8]>,
    body: T,
}

impl<T> EncodedVariantObject10_1<T> {
    pub fn body(&self) -> &T {
        &self.body
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl<T> PartialEq for EncodedVariantObject10_1<T> {
    fn eq(&self, other: &Self) -> bool {
        self.class_id == other.class_id && self.key == other.key && self.bytes == other.bytes
    }
}

impl<T> Eq for EncodedVariantObject10_1<T> {}

mod object_dispatch;
mod object_stream;
mod object_values;
mod query_objects;
mod raster_objects;

pub(crate) use object_dispatch::read_variant_object_body_10_1;
pub use object_stream::*;
use object_stream::{
    check_variant_object_depth, read_nested_array_body_10_1,
    read_property_set_object_stream_nested_10_1,
};
pub use object_values::*;
use query_objects::{
    read_variant_field_definition, read_variant_field_object, read_variant_filter_definition,
    read_variant_query_filter, read_variant_time_layer_track,
};
use raster_objects::{
    read_argument_array_item, read_raster_argument_version, read_variant_raster_input,
    read_variant_raster_renderer, read_variant_raster_unique_colors, read_variant_unique_values,
};

#[cfg(test)]
mod tests;
