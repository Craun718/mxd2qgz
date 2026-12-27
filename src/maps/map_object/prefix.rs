//! 地图前缀及空间参考登记信息。

use super::*;
use crate::layers::layer_list::class_id_hex;
use crate::objects::spatial_reference::{
    PROJECTED_COORDINATE_SYSTEM_CLASS_ID, ProjectedCoordinateSystem10_1,
    read_projected_coordinate_system_10_1,
};
use crate::storage::object_refs::RefTable10_1;
use crate::storage::object_stream::{ObjectHeader, read_header_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;

/// Map::Load 接受的最大架构版本：>0x33（51）直接拒绝；样本值 51。
const MAX_ARCHITECTURE_VERSION: u16 = 51;

/// Map 类标识（CLSID）的 16 字节内存序（Data1-3 小端、Data4 原序）。
///
/// GUID 字符串形式为 `{E6BDAA76-4D35-11D0-98BE-00805F7CED21}`。三重印证：
/// 安装配置 `esri.clsid.ecfg` 声明该 CLSID → 类名 Map（模块 Map.dll）；
/// 该 CLSID 的字节宿主在 Map.dll `0x79482adc`（GetClassID 引用）；Map.dll
/// RTTI 存在 `.?AVMap@@`。仓库参考样本 `/Maps:0x04..0x13` 首对象头的类
/// 标识与本常量逐字节相同。
pub const MAP_CLASS_ID: [u8; 16] = [
    0x76, 0xaa, 0xbd, 0xe6, 0x35, 0x4d, 0xd0, 0x11, 0x98, 0xbe, 0x00, 0x80, 0x5f, 0x7c, 0xed, 0x21,
];

/// Map 前缀第 4 步嵌套空间参考的三分派结果（F 轮接线；类身份由流内对象
/// 头决定，证据 docs/arcmap-10.1-pcs-geometry-slots.md「接线建议」）。
#[derive(Debug, Clone, PartialEq)]
pub enum MapSpatialReference10_1 {
    /// ProjectedCoordinateSystem（既有读取器）。
    Projected(ProjectedCoordinateSystem10_1),
    /// GeographicCoordinateSystem（F 轮；`spatial_reference_slots` 读取器）。
    Geographic(crate::objects::spatial_reference_slots::GeographicCoordinateSystem10_1),
    /// UnknownCoordinateSystem（F 轮；同上）。
    UnknownCoordinateSystem(crate::objects::spatial_reference_slots::UnknownCoordinateSystem10_1),
}

/// 10.1 Map::Load（`0x793ff4d0`）已确认前缀的解析结果。
#[derive(Debug, Clone, PartialEq)]
pub struct MapPrefix10_1 {
    /// 2 字节架构版本 short 的无符号位模式，>51 的位模式一律拒绝。
    ///
    /// 证据：Load `0x793ff4d0` 开头 `AfStreamRead(2)` 后对 >0x33（51）直接
    /// 拒绝，样本值 51。反编译比较的符号性未闭合：按无符号解释接受 0..=51；
    /// 若原生为有符号比较，负值位模式（0x8000..）可能通过原生检查，此处
    /// 一并拒绝（较原生更严，与 spatial_reference 的版本处理一致）。
    pub version: u16,
    /// 数据框名称（Load 第 2 步，写入 obj+0x160；样本「新建数据框」）。
    pub name: String,
    /// 第二名称字段（Load 第 3 步，写入 obj+0x164；样本为空串）。
    pub secondary_name: String,
    /// Load 第 4 步的嵌套空间参考对象体。
    ///
    /// 16 零字节空头 → `None`（沿用对象头的 S_FALSE 约定，仅消耗 16 字节、
    /// 不读键）；类标识命中 F 轮三分派（投影/地理/未知坐标系）→ 已解析
    /// 对象体；其他新对象类标识 → [`read_map_prefix_10_1`] 直接报错。
    pub spatial_reference: Option<MapSpatialReference10_1>,
    /// 第 4 步空间参考对象键；供后续严格解析对该对象的回引。
    /// 空标记时为 `None`。
    pub spatial_reference_key: Option<u32>,
    /// 同一 ObjectStream 已登记键的空间参考回引；不在此处重复读对象体。
    pub spatial_reference_back_reference: Option<[u8; 16]>,
    /// 已确认前缀之后剩余的字节数。
    ///
    /// 对应 Load 第 5 步起的字段：其中「图层列表 → … → 书签循环」一段可由
    /// [`read_map_suffix_10_1`] 继续读取，其余（书签循环之后）仍为未闭合字段。
    /// 本前缀读取器不读取、不解释。
    pub remaining_bytes: usize,
}

/// 从对象头之后的位置读取 10.1 Map 对象体的已确认前缀，失败时不推进游标。
///
/// 起点约定：调用者已用 [`crate::storage::object_stream::read_header_10_1`] 读取
/// Map 对象头、比对 [`MAP_CLASS_ID`] 确认类身份，并从对象头之后的位置传
/// 入 Reader；本函数不重复读取对象头。字段序与证据见模块文档。
///
/// `max_bytes` 是资源限额：应用于两个名称字符串的声明长度（含终止零、
/// 不含 4 字节前缀），并原样转发给嵌套投影坐标系对象体（约束 WKT 与域字
/// 符串长度）；限额在任何读取与分配之前检查，`usize::MAX` 表示不额外设
/// 限，此时超长流按缺短读失败。
///
/// 嵌套空间参考对象的类身份由流内对象头决定：全零 16 字节为空头
/// （`spatial_reference = None`），类标识命中 F 轮三分派（投影/地理/未知
/// 坐标系）时用对应读取器读取对象体；其他类标识返回
/// [`ErrorKind::Unsupported`]——嵌套对象体没有外部长度字段，本读取器无法
/// 跳过未知类继续解析，调用者不能把该流继续当作 Map 前缀消费。
///
/// 全部字段在 trial 游标上读取，完整成功才提交；任何失败路径都不推进调用
/// 者游标。错误位置相对于传入 Reader，调用方需另外记录流和对象身份。这是
/// 严格安全子集，不代表完整原生 Load 行为，通过也不代表 MXD 格式已验证。
pub fn read_map_prefix_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<MapPrefix10_1> {
    // 全部字段在 trial 游标上读取，完整成功才提交；任何失败路径都不推进原游标。
    let mut trial = reader.clone();
    let (result, _spatial_reference_key) = read_map_prefix_inner(&mut trial, max_bytes, None)?;
    *reader = trial;
    Ok(result)
}

/// 在已有 ObjectStream 会话中读取 Map 前缀。已登记的空间参考对象仅消费
/// 对象头；本入口不登记新键，完整后缀读取器负责登记并提交。
pub fn read_map_prefix_object_stream_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &RefTable10_1,
) -> io::Result<MapPrefix10_1> {
    let mut trial = reader.clone();
    let (result, _) = read_map_prefix_inner(&mut trial, max_bytes, Some(table))?;
    *reader = trial;
    Ok(result)
}

/// 前缀读取的内部实现：额外返回新空间参考对象的键和类。
///
/// 键不参与前缀的公开行为（保持 [`read_map_prefix_10_1`] 的签名与语义不变），
/// 仅供 [`read_map_suffix_10_1`] 登记进共享键表——流内后续对象对 Map 空间
/// 参考的引用（如 Envelope 内的回引）按键命中，样本中 Map 的 PCS 键 30 被
/// 多个 Envelope 回引（证据文档「Envelope 对象」节）。
pub(super) fn read_map_prefix_inner(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    table: Option<&RefTable10_1>,
) -> io::Result<(MapPrefix10_1, Option<(u32, [u8; 16])>)> {
    let entry_offset = trial.position();

    // 1. 2 字节架构版本：无符号解释，>51 直接拒绝（原生 >0x33 拒绝）。
    let version = trial.read_u16_le()?;
    if version > MAX_ARCHITECTURE_VERSION {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "Map 对象体 offset 0x{entry_offset:x}: 架构版本 {version} 超出 \
                 Map::Load 接受范围（>0x33/51 直接拒绝）"
            ),
        ));
    }

    // 2/3. 两个名称字符串：AfCore String 布局（样本字节闭合，见模块文档），
    // 各自受 max_bytes 限额约束。
    let name = read_string_10_1(trial, max_bytes)?;
    let secondary_name = read_string_10_1(trial, max_bytes)?;

    // 4. 嵌套空间参考对象：新对象由流内类标识分派，回引按已登记类校验。
    let nested_offset = trial.position();
    let mut spatial_reference_key = None;
    let mut spatial_reference_back_reference = None;
    let mut new_spatial_reference = None;
    let spatial_reference = match read_header_10_1(trial)? {
        // 全零 16 字节：沿用对象头读取器的 S_FALSE 约定，仅消耗对象头本身、
        // 不读键；语义上表示该 Map 没有空间参考对象。
        ObjectHeader::Null => None,
        ObjectHeader::Object { class_id, key } if table.is_some_and(|table| table.contains(key)) => {
            spatial_reference_key = Some(key);
            let registered_class = table.and_then(|table| table.registered_class(key));
            if !matches!(
                registered_class,
                Some(PROJECTED_COORDINATE_SYSTEM_CLASS_ID
                    | crate::objects::spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID
                    | crate::objects::spatial_reference_slots::UNKNOWN_COORDINATE_SYSTEM_CLASS_ID)
            ) {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!("Map 空间参考回引 offset 0x{nested_offset:x}: 键 {key} 未登记为已知空间参考类"),
                ));
            }
            spatial_reference_back_reference = Some(class_id);
            None
        }
        ObjectHeader::Object { class_id, key }
            if class_id == PROJECTED_COORDINATE_SYSTEM_CLASS_ID =>
        {
            // PCS 对象体由专门读取器解析，max_bytes 原样转发；键原样返回
            // 供调用者登记（本函数不修改登记表）。
            spatial_reference_key = Some(key);
            new_spatial_reference = Some((key, class_id));
            Some(MapSpatialReference10_1::Projected(
                read_projected_coordinate_system_10_1(trial, max_bytes)?,
            ))
        }
        ObjectHeader::Object { class_id, key }
            if class_id
                == crate::objects::spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID =>
        {
            // 地理坐标系（F 轮接线三分派）。
            spatial_reference_key = Some(key);
            new_spatial_reference = Some((key, class_id));
            Some(MapSpatialReference10_1::Geographic(
                crate::objects::spatial_reference_slots::read_geographic_coordinate_system_10_1(
                    trial,
                    max_bytes,
                )?,
            ))
        }
        ObjectHeader::Object { class_id, key }
            if class_id
                == crate::objects::spatial_reference_slots::UNKNOWN_COORDINATE_SYSTEM_CLASS_ID =>
        {
            // 未知坐标系（F 轮接线三分派）。
            spatial_reference_key = Some(key);
            new_spatial_reference = Some((key, class_id));
            Some(MapSpatialReference10_1::UnknownCoordinateSystem(
                crate::objects::spatial_reference_slots::read_unknown_coordinate_system_10_1(
                    trial,
                    max_bytes,
                )?,
            ))
        }
        ObjectHeader::Object { class_id, key } => {
            // 严格子集只认 F 轮三分派的三个坐标系类。嵌套对象体无外部长度
            // 字段，无法跳过未知类继续读取；显式报错，原游标不推进。
            let id = class_id_hex(&class_id);
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "Map 对象体嵌套对象 offset 0x{nested_offset:x}: 类标识 {id}（键 \
                     {key}）不是已闭合的空间参考类；本读取器仅支持投影/地理/未知坐标系 \
                     嵌套（F 轮三分派），且对象体无外部长度字段，无法跳过未知类继续读取"
                ),
            ));
        }
    };

    Ok((
        MapPrefix10_1 {
            version,
            name,
            secondary_name,
            spatial_reference,
            spatial_reference_key,
            spatial_reference_back_reference,
            remaining_bytes: trial.remaining(),
        },
        new_spatial_reference,
    ))
}
