//! ArcMap 10.1 MapSurround 与空间书签非空循环元素体的严格读取子集。
//!
//! 证据来源：`docs/arcmap-10.1-mapsurround-bookmark.md`（2026-11-14 本轮研究
//! 记录）。核心结论全部来自 Map.dll 10.1.0.3035（SHA-256 `1c0675cc…b1bb8`，
//! temp/agent-map-surround/ 本轮提取复核）与 AfCore.dll 10.1.0.3035
//! （`031858c4…7c17`，temp/arcgis101-bin 既有基线）的静态反编译，接口名称
//! 经 10.1 类型库（wine `LoadTypeLibEx` dump，esriCarto）核对。
//!
//! **重要边界：仓库参考样本 `samples/测试底图.mxd` 的 MapSurround 计数
//! （`/Maps:0x24f60`）与书签计数（`0x24f9c`）均为 0，以下全部结论无样本
//! 字节佐证**；本模块只能用合成输入测试，不得声称样本验证。循环结构本身
//! （int32 计数 + 每元素普通 `LoadObject`，20 字节对象头 + 体，无 ExtraSafe
//! 8 字节前缀）与 `map_object::read_map_suffix_10_1` 现有骨架逐条吻合，
//! 衔接点为 [`crate::maps::map_object::MapSuffixStop::MapSurroundBody`] 与
//! [`crate::maps::map_object::MapSuffixStop::BookmarkBody`] 携带的流内类标识
//! （按 CLSID 分派到本模块各读取器）。
//!
//! ## 循环结构（Map::Load `0x793ff4d0` / Map::Save `0x79401850`，确定的）
//!
//! - 第 5 步（IMapSurround，请求 IID `{FE3115E9-…}`，`DAT_79481a84`）：
//!   `AfStreamRead(4)` int32 计数 + 循环 `LoadObject`；元素经 `(this−0x40)`
//!   子接口虚表 `+0x84` 加入集合。
//! - 第 9 步（ISpatialBookmark，请求 IID `{EE53528B-…}`，`DAT_794815a0`）：
//!   int32 计数 + 循环 `LoadObject`；每元素 QI（`{3036D35F-…}`
//!   IFeatureBookmark，第五轮已闭合）后 `FUN_7941c760` 加入集合。
//! - 写侧对称：MapSurround `int32(*(this+0x130)) + 循环 SaveObject`（数组
//!   `*(this+0x12c)`）；书签 `int32(*(this+0x174)) + 循环 SaveObject`（数组
//!   `*(this+0x170)`）。两循环均无 ExtraSafe 前缀。
//!
//! ## MapSurround 族共同前缀（Load `0x794413d0` / Save `0x79441510`）
//!
//! 装饰物族各类（Legend/Scalebar/ScaleText/MarkerNorthArrow/MapTitle 等）
//! 的 `IPersistStream::Load` 先调共享基类前缀读取（`0x794413d0` 共 9 个
//! 调用者，含 Legend `0x793da2f2`、Scalebar `0x794460fd`），再读各自尾段：
//!
//! 1. int16 版本，按有符号值判断后续字段。写侧版本表 `DAT_79480d58`
//!    为 `[2,2,2,2,3]`，10.1 写 3；
//! 2. String（名称 → `this−0xa0`，AfCore String::Read 布局）；
//! 3. `LoadObject`（请求 IID `{E6BDAA75-…}` IMap）：关联地图对象。流内为
//!    对已持久化 Map 的键回引头（20 字节，无体）；空标记与回引之外的新对象
//!   属未预期形态，本读取器报不支持错误；
//! 4. 版本 ≥2：FixedAspectRatio 的 int16 位模式（`this−0x8c`）；
//! 5. 版本 ≥3：32 字节 WKSEnvelope；原生 Load 读入栈后丢弃，Save 取
//!    FitToBounds 更新的 `this−0x84`。读取器原样保留字节。
//!
//! ## AOIBookmark（空间书签，体完全闭合）
//!
//! CLSID `{BBB1AE73-41E3-11D2-AE1E-080009EC732A}`（esri.clsid 声明 Map.dll；
//! GetClassID `0x793a2600` 写出该 CLSID，虚表 `0x79481550`，adjustor 0x14）。
//! Load `0x793a2cd0`：① int16 版本（有符号比较仅拒绝 >1）→ ② `LoadObject`（请求 IID `{1B077914-…}` IEnvelope，
//! 位置包络）→ ③ String（书签名称）。Save `0x793a2d60` 恒写版本 1
//! （`DAT_79480eac`）+ `SaveObject` + `String::Write`，读写对称。
//!
//! ## FeatureBookmark（要素书签，体完全闭合）
//!
//! CLSID `{EC65B35B-4342-11D2-AE22-080009EC732A}`（GetClassID `0x793b5520`，
//! 虚表 `0x79482be8`）。Load `0x793b5c50`：① int16 版本（有符号 ≤1；本
//! 读取器仅接受 0..=1）→ ② int32
//! （`this+4`，IFeatureBookmark.FeatureId，原样保留）→ ③ `LoadObject`（请求 IID
//! `{4BA33331-…}` IName，名称对象）→ ④ String（书签名称）。Save
//! `0x793b5d70` 恒写版本 1（`DAT_79480e94`）+ int32 + `SaveObject` +
//! `String::Write`，对称。名称对象按已闭合且完整消费的实现分派，包括要素
//! 类、表类、查询表和事件源等；证据与版本门差异见
//! `docs/mxd-terra-round9-bookmark.md`。
//!
//! ## Legend（图例，已确认前缀）
//!
//! CLSID `{7A3F91E4-B9E3-11D1-8756-0000F875172A}`（GetClassID `0x793dede0`
//! → `0x793d1330` 写出，IPersistStream 虚表 `0x794859c0`，COL
//! `0x79493048` disp 0x1f4）。Load（虚表槽 `0x793ded80` → `0x793da250`）：
//!
//! 1. int16 Legend 版本：汇编 `CMP word,5; JLE` 有符号比较，>5 拒绝
//!    `0x80004005`（负值原生通过，本读取器一并拒绝，较原生更严）。写侧
//!    版本表 `DAT_79480dc4` = `[3,4,4,4,4,5]`（`AfStreamGetSaveVersion
//!    (docVer, 6, 表)`），10.1 恒写 5；
//! 2. 共同前缀（上节 5 字段）；
//! 3. `LoadObject`（请求 IID `{52AA5BC1-…}` ILegendFormat）：新对象类标识
//!    为 LegendFormat `{7A3F91E5-…}` 时分派到
//!    [`crate::maps::map_surround_family::read_legend_format_body_10_1`]；其他
//!    未闭合实现类在对象头后停止并保留剩余；
//! 4. String（`this−0xf8`，标题候选）；
//! 5. 版本 ==1：double ×2（读后丢弃的旧版遗留段，原样保留位模式；写侧
//!    无对应写出）；
//! 6. int16 ×3（`this−0xf0/−0xee/−0xec`，原样保留）；
//! 7. int16（读入临时变量，10.1 Load 未使用该值；随后调用虚表 `+0xa8`
//!    清空原有条目；写侧恒写 `0xFFFF`）；
//! 8. int32 计数 + 循环 `LoadObject`（请求 IID `{52AA5BC0-…}` ILegendItem）：
//!    空标记 / 回引条目消费后继续；新对象且类标识为 HorizontalLegendItem 时
//!    整体解析其体（接线轮接入 `legend_item` 模块，体内停止透传），其余
//!    LegendItem 实现类新对象在该条目停止并保留剩余；
//! 9. 版本 ≥3：int16（`this−0xe8`）；版本 ≥4：int16（`this−0xe6`）；
//! 10. 版本 ≥5：int16 ×3 + double（`this−0x9c..−0x94`；写侧 docVersion≥5
//!     才写，与版本 5 恒写一致）；<5 时原生写默认值（不读流）。
//!
//! Save（虚表槽 `0x793df010` → `0x793da650`）逐段对称（含 `0xFFFF` short、
//! int32 计数 + 循环 SaveObject 条目）。
//!
//! 调用约定与事务性：调用者已用 [`crate::storage::object_stream::read_header_10_1`]
//! 读取对象头、比对相应 `*_CLASS_ID` 常量确认类身份，从对象头之后的位置
//! 传入 Reader；本模块不重复读取对象头。全部字段在 trial 游标与 trial
//! 登记表上读取，完整成功（含停止点返回）才一并提交；任何错误既不推进
//! 调用者游标、也不修改登记表。`max_bytes` 约束各 String 声明长度与循环
//! 「计数 × 最小条目字节数」预检，`usize::MAX` 表示不额外设限。这是仅
//! 覆盖上述字段的严格安全子集：无样本字节佐证，未接入 `parse` 命令与
//! 中间模型，人工目视验收未做，不得声称已验证。
//!
//! 未解决问题（详见研究记录开放项）：LegendFormat、
//! LegendItem 及装饰物的若干标量字段未定性；此前被列为 ScaleLine 候选的
//! 三个共同前缀调用者分别属于 ImageInset、MapInset、Overview，其对象接口
//! 调用语义仍未闭合（见 `docs/mxd-terra-integrate-page.md`）；共同前缀版本 0/1
//! （docVersion 83..93 写 2）无门字段差异之外的真实流字节佐证。

mod bookmark;
mod legend;

pub use bookmark::*;
pub use legend::*;

// 保留书签名称及地理处理对象原有的公开路径。
pub use crate::objects::gp::*;

use crate::layers::legend_item::{
    HORIZONTAL_LEGEND_ITEM_CLASS_ID, HorizontalLegendItemBody10_1, HorizontalLegendItemStop10_1,
    read_horizontal_legend_item_body_10_1,
};
use crate::layers::legend_item_family::{
    HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID, HorizontalBarLegendItemBody10_1,
    NESTED_LEGEND_ITEM_CLASS_ID, NestedLegendItemBody10_1, VERTICAL_LEGEND_ITEM_CLASS_ID,
    VerticalLegendItemBody10_1, read_horizontal_bar_legend_item_body_10_1,
    read_nested_legend_item_body_10_1, read_vertical_legend_item_body_10_1,
};
use crate::maps::map_surround_family::{
    FamilyStop10_1, LEGEND_FORMAT_CLASS_ID as FAMILY_LEGEND_FORMAT_CLASS_ID, LegendFormatBody10_1,
    read_legend_format_body_10_1,
};

use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// 类标识的十六进制描述（诊断用，与 layer_list 的 class_id_hex 同构）。
fn class_id_hex(class_id: &[u8; 16]) -> String {
    class_id.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// MapSurround 族共同前缀第 3 段（关联地图）的分类结果。
///
/// 真实流中该槽为对已持久化 Map 对象的键回引（登记先于持久化，Map 恒先
/// 于其装饰物写出）；空标记表示无关联地图。新对象（整棵 Map 对象体）未
/// 预期，读取时直接报不支持错误，不产生本枚举值。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MapBackReference10_1 {
    /// 回引条目头携带的类标识（原样保留；应为 Map 的 CLSID，但不强校验）。
    pub class_id: [u8; 16],
    /// 回引目标键（应为本会话已登记的 Map 对象键）。
    pub key: u32,
}

/// MapSurround 族共同前缀（Load `0x794413d0`）的解析结果。
#[derive(Debug, Clone, PartialEq)]
pub struct MapSurroundCommonPrefix10_1 {
    /// int16 版本的无符号位模式。
    ///
    /// 原生按有符号值判断，≥2 追加 short，≥3 再追加 32 字节。
    pub version: u16,
    /// 装饰物名称（String::Read → `this−0xa0`）。
    pub name: String,
    /// 关联地图条目（请求 esriCarto `IMap`，IID
    /// `{E6BDAA75-4D35-11D0-98BE-00805F7CED21}`）：`None` = 16 字节空标记；
    /// `Some` = 20 字节回引。该成员语义由 Map.dll 10.1 Load 的接口 IID、
    /// 接口 setter 调用及 Save 对应对象指针的写出共同确认；回引目标类标识
    /// 仍原样保留。
    pub map_entry: Option<MapBackReference10_1>,
    /// 本槽新建并完整读取的 Map，包括其原始对象键。
    pub embedded_map: Option<(
        u32,
        Box<(
            super::map_object::MapPrefix10_1,
            super::map_object::MapSuffix10_1,
        )>,
    )>,
    /// 版本 ≥2 的 FixedAspectRatio 原始 int16 位模式（持久化接口 `this−0x8c`）。
    pub extra_short: Option<u16>,
    /// 版本 ≥3 的 WKSEnvelope 原始字节。Save 取 FitToBounds 更新的 `this−0x84`，Load 读入
    /// 局部 WKSEnvelope 后丢弃；不作为装饰物的当前范围。
    pub raw_envelope: Option<[u8; 32]>,
}

impl MapSurroundCommonPrefix10_1 {
    /// 返回流中写入的固定纵横比标志。旧版本未存该属性时返回 `None`。
    pub fn fixed_aspect_ratio(&self) -> Option<bool> {
        self.extra_short.map(|raw| raw != 0)
    }
}

/// 从对象头之后的位置读取 MapSurround 族共同前缀，失败时不推进游标。
///
/// 起点约定：调用者已确认这是某个 MapSurround 族对象体的共同前缀起点
/// （各类 Load 先调 `0x794413d0`；独立暴露供研究性读取与测试）。字段序、
/// 版本门与证据见模块文档。`max_bytes` 约束名称字符串；`table` 为跨流共享
/// 键登记表。内联 Map 及后续前缀字段完整读取后才提交。
pub fn read_map_surround_common_prefix_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<MapSurroundCommonPrefix10_1> {
    let mut trial = reader.clone();
    let mut trial_table = table.clone();

    // 原生用有符号 short 进行两处版本比较。
    let version = trial.read_u16_le()?;
    let signed_version = version as i16;

    // 2. 名称字符串（String::Read 布局 → this−0xa0）。
    let name = read_string_10_1(&mut trial, max_bytes)?;

    // 3. LoadObject(IMap {E6BDAA75-4D35-11D0-98BE-00805F7CED21})：关联地图。
    //    Load 通过关联 MapSurround 接口子对象的 +0x10 虚函数设置该 IMap；
    //    Save（Map.dll 0x79441510）从其对象指针成员调用 SaveObject。两侧
    //    的 this 调整方式不同，不把伪代码参数偏移误当成相同绝对偏移。
    //    新对象递归读取；其体没有外部长度，只有完整消费才继续。
    let map_offset = trial.position();
    let mut embedded_map = None;
    let map_entry = match read_object_entry_10_1(&mut trial, &mut trial_table)? {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if trial_table.contains_map(key)
                || trial_table.registered_class(key) == Some(super::map_object::MAP_CLASS_ID) =>
        {
            Some(MapBackReference10_1 { class_id, key })
        }
        ObjectEntry10_1::NewObject {
            class_id: super::map_object::MAP_CLASS_ID,
            key,
        } => {
            let body = trial_table
                .with_nested_graphics(|refs| {
                    refs.mark_map(key);
                    super::map_object::read_map_with_suffix_10_1(&mut trial, max_bytes, refs)
                })
                .map_err(|error| {
                    io::Error::new(
                        ErrorKind::Unsupported,
                        format!("内联 Map 键 {key} 未能读取：{error}"),
                    )
                })?;
            if body.1.stop != super::map_object::MapSuffixStop::Complete {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    body.1.stop.describe(),
                ));
            }
            embedded_map = Some((key, Box::new(body)));
            None
        }
        ObjectEntry10_1::BackReference { key, .. } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "MapSurround 关联地图槽 offset 0x{map_offset:x}: 回引键 {key} 未登记为 Map"
                ),
            ));
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!(
                    "MapSurround 共同前缀关联地图槽 offset 0x{map_offset:x}: 类标识 {}（键 \
                     {key}）为新对象；该新对象类不受支持，且无外部长度字段，无法读取或跳过",
                    class_id_hex(&class_id)
                ),
            ));
        }
    };

    // 4. 版本 ≥2：保留 FixedAspectRatio 的 int16 位模式（this−0x8c）。
    let extra_short = if signed_version >= 2 {
        Some(trial.read_u16_le()?)
    } else {
        None
    };

    // 5. 版本 ≥3：WKSEnvelope 原样（原生读入后丢弃，写侧取
    //    this−0x84 恒写）。
    let raw_envelope = if signed_version >= 3 {
        let bytes = trial.read_bytes(32)?;
        Some(bytes.try_into().expect("固定 32 字节"))
    } else {
        None
    };

    let result = MapSurroundCommonPrefix10_1 {
        version,
        name,
        map_entry,
        embedded_map,
        extra_short,
        raw_envelope,
    };
    *reader = trial;
    *table = trial_table;
    Ok(result)
}
