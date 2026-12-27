//! ArcMap 10.1 Map（数据框）对象体已确认前缀与后缀序列的严格读取子集。
//!
//! 证据来源：`docs/arcmap-10.1-map-object.md`（2026-11-13/14 各轮）。字段序来自
//! Map.dll 10.1.0.3035 的 `IPersistStream::Load`（RTTI `.?AVMap@@` →
//! IPersistStream 子接口虚表 `0x794874a4` 槽 +0x14 = `0x793ff4d0`）与对称的
//! Save 主体 `0x79401850`，并与仓库参考样本 `samples/测试底图.mxd` 的 `/Maps`
//! 导出逐字节对照吻合：`/Maps:0x18` 版本 short=51、`0x1a` 名称「新建数据框」、
//! `0x2a` 空名称（`02 00 00 00 00 00`）、`0x30` CRS 对象头（键 30/0x1e）、
//! `0x44` CRS 体版本 6 与 455 字节 WKT。
//!
//! ## 已确认前缀（`read_map_prefix_10_1`；Load 第 1-4 步）
//!
//! 1. int16 架构版本（>0x33/51 直接拒绝；样本值 51）；
//! 2. 字符串 → obj+0x160（数据框名称）；
//! 3. 字符串 → obj+0x164（第二名称，样本为空串）；
//! 4. 嵌套对象 ×1（空间参考，类身份由流内 16 字节对象头决定）：样本为
//!    ProjectedCoordinateSystem；16 零字节的空头按"无空间参考"处理；其他
//!    类标识显式拒绝（对象体无外部长度字段，无法跳过未知类）。
//!
//! 字符串布局已由样本字节闭合：AfCore String::Write 普通输出，4 字节长度
//! 前缀 = 含 UTF-16LE 终止零的字节数 n*2+2。样本「新建数据框」前缀 12
//! （5 字 ×2 + 终止零 2），空名称前缀 2（仅终止零，即文档强调的 6 字节
//! `02 00 00 00 00 00` 模式，勿误读为 int32 计数）。与
//! [`crate::stream::native_string::read_string_10_1`] 的布局一致，名称读取据此
//! 接入该严格读取器。
//!
//! ## 后缀序列（`read_map_suffix_10_1`；Save `0x79401850` 与 Load 对称段）
//!
//! 前缀之后依次：**图层列表**（读侧 `FUN_794035f0` ver≥0x17，见
//! [`crate::layers::layer_list`]）→ 基本图形层对象（SaveObject(+0xf8)，请求 IID
//! `{34B2EF81-…}`；样本为 CompositeGraphicsLayer 键 1553 @/Maps:0x16fba）→
//! int32 计数 + 循环（MapSurround，请求 IID `{FE3115E9-…}`；样本计数 0
//! @/Maps:0x24f60）→ **WKSEnvelope 32 字节**（`[XMin,YMin,XMax,YMax]`，写方向
//! 确定；样本 @0x24f64）→ int32、int32（用途未定性；样本 9、9 @0x24f84）→
//! IEnvelope 对象（请求 IID `{1B077914-…}`；样本为空标记）→ int32 计数 + 循环
//! （书签，请求 IID `{EE53528B-…}`；参考样本计数 0 @/Maps:0x24f9c）→
//! 可确认的 18 字节属性前导：一个 `0xffff` short、两个原始成员 short 与
//! 其间的 double，最后为独立表计数。独立表集合为空时还可读取照明属性槽
//! 和随后的定长成员；坐标变换循环位于更后面。
//!
//! 调用约定：调用者先用 [`crate::storage::object_stream::read_header_10_1`] 读取
//! Map 对象头并比对 [`MAP_CLASS_ID`]，从对象头之后的位置调用
//! [`read_map_prefix_10_1`]；本模块不重复读取对象头。后缀读取器同样从对象体
//! 起点接收 Reader（内部重读前缀以登记嵌套空间参考键并定位图层列表），
//! 并要求调用者提供跨流共享的键登记表（Map 对象自身的键由调用者在读取
//! Map 对象头时登记）。
//!
//! 样本核对（2026-11-17）：参考文件从图层列表继续读完基本图形层，读到
//! 0x24f64 处的 WKSEnvelope、其后 int32 对 (9, 9)、IEnvelope 空标记和
//! 书签计数 0；属性前导从 0x24fa0 开始，照明属性槽从 0x24fb2 开始。
//! IEnvelope 空标记消费 16 字节，与书签计数
//! 和下一字段的偏移互证。尚未在 ArcMap 中运行验证。
//!
//! 这是仅覆盖上述已确认字段的严格安全子集：要求完整输入、任何失败不推进
//! 调用者游标、不修改共享登记表。停止点（如标志 1 新对象体、未接入读取器的
//! 新对象体）是成功返回：已闭合部分 + 剩余字节 + 停止原因，与错误区分。
//! 因此不代表完整 Map 体行为，未接入完整 MXD 解析，人工目视验收未做。
//!
//! 未解决问题（详见证据文档「未解决事项」）：WKSEnvelope 之后两个 int32 的
//! 用途未定性；MapSurround/书签循环元素的 coclass 语义开放（样本计数均为 0，
//! 非空循环未验证）；版本 short 比较的符号性未在文档闭合（本读取器按无符号
//! 解释，负值位模式一并拒绝，较有符号原生更严，与 spatial_reference 的版本
//! 处理一致）；IEnvelope 槽位空标记的消费长度见
//! [`read_map_suffix_10_1`] 内注释（样本 16 字节 + 紧随计数 0 与文档计数偏移
//! 0x24f9c 互证；任务摘要曾按 20 字节解读，与样本 0x24fa0=0xffff 矛盾）。

use crate::layers::layer_list::{
    LayerListStop, read_layer_list_10_1, read_legacy_layer_lists_10_1,
};
use crate::storage::object_refs::RefTable10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

mod bookmarks;
mod graphics;
mod illumination;
mod legacy;
mod masking;
mod overposter;
mod post_border;
mod prefix;
mod suffix;
mod surround;
mod transformation;

pub use bookmarks::*;
pub use illumination::*;
pub use legacy::*;
pub use masking::*;
pub use overposter::*;
pub use post_border::*;
pub use prefix::*;
pub use suffix::*;
pub use surround::*;
pub use transformation::*;

// 各阶段共用一份试读游标和登记表。遇到已知停止点时提交有效前缀，
// 返回错误时由入口丢弃全部试读结果。
struct SuffixReader<'data> {
    trial: Reader<'data>,
    trial_table: RefTable10_1,
    max_bytes: usize,
    version: u16,
    stop: Option<MapSuffixStop>,
}

/// 后缀中 MapSurround / 书签循环单个条目的最小字节数（16 零空标记）。
const MIN_LOOP_ENTRY_BYTES: usize = 16;

/// 从 Map 对象体起点重读前缀，再从图层列表开始读取后缀，失败时不推进
/// 游标、不修改共享登记表。
///
/// 起点约定：调用者已读取 Map 对象头并把 Reader 定位在对象体起点（2 字节
/// 架构版本处）——与 [`read_map_prefix_10_1`] 的起点相同；本函数先按同一
/// 规则重读已确认前缀（用于把嵌套空间参考对象的键登记进共享表并定位图层
/// 列表起点，前缀字段不再重复报告），再继续读取后缀序列。`table` 是跨流
/// 共享的会话键登记表：本函数在 trial 副本上登记（含前缀嵌套 PCS 键与后缀
/// 全部新对象键），仅在成功返回（含停止点）时提交；任何错误路径不推进游标、
/// 不改动调用者的登记表。Map 对象自身的键由调用者在读取 Map 对象头时登记，
/// 本函数从对象体起点开始、看不到对象头。
///
/// 各阶段停止规则（均为成功返回 + [`MapSuffixStop`]，剩余字节保留）：
///
/// - 图层列表标志 1 新对象体（无外部长度；集成点）；
/// - 基本图形层、MapSurround 条目、IEnvelope 槽位、书签条目的**新对象**体
///   （普通 `LoadObject` 槽位无 ExtraSafe 前缀，体无外部长度；基本图形层与
///   图层体同样预留集成点）。空标记与回引条目只消耗对象头，继续；
/// - 书签循环后读取定长属性前导；无独立表时读取已确认的
///   照明属性槽。无法确认前导、表条目或照明槽时从相应边界保留。
///
/// IEnvelope 槽位的空标记消费 **16 字节**（沿用 [`crate::storage::object_stream`]
/// S_FALSE 约定）。注意与任务摘要的 20 字节解读不同：样本 `/Maps:0x24f8c` 起
/// 有 20 个零字节，其后 `0x24fa0` 为 `ff ff`；若空标记消费 20 字节，书签计数
/// 将位于 0x24fa0 且读出 0xffff（65535 个书签），与样本无书签及证据文档
/// 「`0x24f9c` int32=0（书签计数）」矛盾。故按 16 字节 + 计数位于 0x24f9c
/// 消费；「SaveObject 空标记是否写 4 字节键 0」仍列为开放问题（前缀嵌套
/// 空头的同项开放问题见模块文档）。
///
/// `max_bytes` 语义与前缀相同（名称字符串与嵌套 PCS 体），并预检图层列表、
/// MapSurround、书签三个循环的「声明计数 × 最小条目字节数」。所有偏移相对
/// 传入 Reader 的底层字节。这是严格安全子集，不代表完整原生 Load 行为。
pub fn read_map_suffix_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<MapSuffix10_1> {
    read_map_with_suffix_10_1(reader, max_bytes, table).map(|(_, suffix)| suffix)
}

/// 读取普通对象槽中的 Map，并保留前缀字段和后缀解析结果。
pub(crate) fn read_map_with_suffix_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<(MapPrefix10_1, MapSuffix10_1)> {
    let mut trial = reader.clone();
    let mut trial_table = table.clone();

    // 0. 重读已确认前缀：登记嵌套 PCS 键（新键，样本键 30 首现于此），
    //    前缀字段本身不重复报告。
    let (map_prefix, spatial_reference_key) =
        read_map_prefix_inner(&mut trial, max_bytes, Some(&trial_table))?;
    if let Some((key, class_id)) = spatial_reference_key {
        trial_table.register_new_class(key, class_id);
    }

    let version = map_prefix.version;
    let layer_list = if version < 23 {
        read_legacy_layer_lists_10_1(&mut trial, max_bytes, &mut trial_table, version)?
    } else {
        read_layer_list_10_1(&mut trial, max_bytes, &mut trial_table)?
    };
    let stop = layer_list.stop.map(|stop| match stop {
        LayerListStop::Flag1NewObjectBody {
            index,
            offset,
            class_id,
            key,
        } => MapSuffixStop::LayerListFlag1Body {
            index,
            offset,
            class_id,
            key,
        },
        LayerListStop::LegacyObjectBody { index, offset, .. } => {
            MapSuffixStop::LegacyLayerBody { index, offset }
        }
    });
    let legacy_masking_short = if stop.is_none() && matches!(version, 20 | 21) {
        read_legacy_masking(&mut trial, version)?
    } else {
        None
    };

    let mut result = MapSuffix10_1 {
        legacy_masking_short,
        layer_list,
        base_graphics_layer: None,
        base_graphics_layer_parsed: None,
        base_fdo_graphics_layer: None,
        map_surround_count: None,
        map_surrounds: Vec::new(),
        map_surround_parsed: Vec::new(),
        extent: None,
        extent_offset: None,
        raw_int32_pair: None,
        envelope_object: None,
        envelope_object_parsed: None,
        bookmark_count: None,
        bookmarks: Vec::new(),
        bookmark_parsed: Vec::new(),
        post_bookmark: None,
        standalone_tables: Vec::new(),
        legacy_table_names: Vec::new(),
        illumination: None,
        legacy_illumination: None,
        legacy_illumination_fields: None,
        post_illumination: None,
        post_illumination_geometry: None,
        post_illumination_null_geometry: None,
        post_illumination_null_border: None,
        post_illumination_border: None,
        post_border_tail: PostBorderTail10_1::default(),
        stop: MapSuffixStop::AfterBookmarks,
        remaining_bytes: 0,
    };
    let mut state = SuffixReader {
        trial,
        trial_table,
        version,
        max_bytes,
        stop,
    };
    state.read_base_graphics(&mut result)?;
    state.read_surrounds(&mut result)?;
    state.read_extent(&mut result)?;
    state.read_bookmarks(&mut result)?;
    // 书签之后，停止原因也标记已读到的阶段，后续读取器据此判断是否继续。
    state.read_tables(&mut result);
    state.read_illumination(&mut result);
    state.read_post_border(&mut result);
    result.stop = state.stop.unwrap_or(MapSuffixStop::AfterBookmarks);
    result.remaining_bytes = state.trial.remaining();
    *reader = state.trial;
    *table = state.trial_table;
    Ok((map_prefix, result))
}

/// 读取后缀循环（MapSurround / 书签）的 int32 计数：拒绝负数并预检限额。
///
/// 原生读取仅按有符号比较决定是否进入循环（写侧计数非负）；负数语义未知，
/// 这里显式拒绝，与 maps_stream 的数量处理保持同一严格程度。
fn read_loop_count(trial: &mut Reader<'_>, label: &str, max_bytes: usize) -> io::Result<i32> {
    let offset = trial.position();
    let count = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    if count < 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "Map 后缀 {label} 计数 offset 0x{offset:x}: 计数为负数（{count}）；原生 \
                 读取仅正数进入循环，负数语义未知，本读取器拒绝"
            ),
        ));
    }
    let count_usize = usize::try_from(count).expect("计数已确认为非负");
    let min_total = count_usize
        .checked_mul(MIN_LOOP_ENTRY_BYTES)
        .ok_or_else(|| {
            io::Error::new(
                ErrorKind::InvalidData,
                format!("Map 后缀 {label} 计数 offset 0x{offset:x}: 计数 × 最小条目字节数溢出"),
            )
        })?;
    if min_total > max_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "Map 后缀 {label} 计数 offset 0x{offset:x}: 声明计数 {count} × 最小条目 \
                 字节数 {MIN_LOOP_ENTRY_BYTES} 超过资源限额 {max_bytes}，在条目读取之前拒绝"
            ),
        ));
    }
    Ok(count)
}
