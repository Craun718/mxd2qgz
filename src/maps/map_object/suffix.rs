//! 地图后缀的读取结果及停止原因。

use super::*;
use crate::layers::composite_graphics::CompositeGraphicsLayerPrefix10_1;
use crate::layers::layer_list::{LayerList10_1, class_id_hex};
use crate::maps::map_surround_family::{FamilyStop10_1, ScaleLineStop10_1};
use crate::maps::standalone_table::StandaloneTablePrefix10_1;
use crate::objects::dataset_name_more::DatasetNameMoreSlot10_1;
use crate::objects::element_decor::DecorSlot10_1;
use crate::objects::envelope::Envelope10_1;
use crate::storage::object_refs::ObjectEntry10_1;

/// WKSEnvelope 32 字节原始读取结果（非对象；AfCore 写方向确定的字段序）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WksEnvelope10_1 {
    /// 第 1 个 double（AfCore `?XMin@WKSEnvelope` 读结构 +0x00，写方向确定）。
    pub xmin: f64,
    /// 第 2 个 double（结构 +0x08）。
    pub ymin: f64,
    /// 第 3 个 double（结构 +0x10）。
    pub xmax: f64,
    /// 第 4 个 double（结构 +0x18）。
    pub ymax: f64,
}

/// 后缀中一个对象槽位（基本图形层 / MapSurround 条目 / IEnvelope / 书签条目）
/// 的分类结果与流内偏移。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObjectSlot10_1 {
    /// 对象头起点偏移（相对传入 Reader 的底层字节）。
    pub offset: usize,
    /// 经 [`crate::storage::object_refs`] 分类的对象条目（空标记 / 回引 / 新对象）。
    pub entry: ObjectEntry10_1,
}

impl ObjectSlot10_1 {
    /// 单行诊断描述：分类、类标识十六进制与键。
    pub fn describe(&self) -> String {
        match &self.entry {
            ObjectEntry10_1::Null => "空标记（16 零类标识）".to_string(),
            ObjectEntry10_1::BackReference { class_id, key } => {
                format!("回引 类={} 键 {key}", class_id_hex(class_id))
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                format!("新对象 类={} 键 {key}", class_id_hex(class_id))
            }
        }
    }
}

/// 后缀读取的停止原因（非错误：已消费内容有效，其后保留为未知尾部）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapSuffixStop {
    /// 原生版本门所需的全部对象体字段已消费，游标位于下一个根流字段。
    Complete,
    /// 图层列表在标志 1 新对象体处停止（体无外部长度、读取器未接入；集成点）。
    /// 明细见 [`LayerList10_1::stop`]。
    LayerListFlag1Body {
        /// 图层列表内的条目序号。
        index: usize,
        /// 条目起点（标志处）偏移。
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    LegacyLayerBody {
        index: usize,
        offset: usize,
    },
    LegacyTableName {
        offset: usize,
    },
    /// 基本图形层对象为新对象：该槽位对象体无外部长度，无法跳过。类标识为
    /// CompositeGraphicsLayer 时已解析已确认体前缀
    /// （[`MapSuffix10_1::base_graphics_layer_parsed`]），游标停在其停止点
    /// （嵌套新对象处已回退到该对象头起点）；其余情况停在对象头之后。
    BaseGraphicsLayerBody {
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    /// MapSurround 循环条目为新对象：体无外部长度且读取器未接入。
    MapSurroundBody {
        index: usize,
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    /// IEnvelope 槽位对象为新对象且未被 Envelope 读取器整体消费（非
    /// Envelope 类，或 Envelope 体解析失败）：体无外部长度，无法跳过。
    EnvelopeObjectBody {
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    /// MapSurround 循环条目为族内新对象（Scalebar 族/ScaleText/
    /// MarkerNorthArrow）且其体内出现停止（原因透传）：游标停在其内层
    /// 停止点。
    MapSurroundFamilyBody {
        /// 条目序号（0 起）。
        index: usize,
        /// 条目对象头起点偏移。
        offset: usize,
        class_id: [u8; 16],
        key: u32,
        /// 族读取器带出的体内停止原因。
        reason: FamilyStop10_1,
    },
    /// 比例尺线体内尚未闭合的槽。
    ScaleLineBody {
        index: usize,
        reason: ScaleLineStop10_1,
    },
    /// 书签循环条目为新对象：体无外部长度且读取器未接入。
    BookmarkBody {
        index: usize,
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    /// 书签之后未读到完整的属性前导，余下原样保留。
    AfterBookmarks,
    /// 已读属性前导，停止于独立表集合或照明属性槽之前。
    AfterPostBookmarkPrefix {
        standalone_table_count: i32,
    },
    /// 独立表集合尚未完整消费。
    StandaloneTableBody {
        offset: usize,
    },
    /// 独立表集合已消费；下一槽为照明属性。
    AfterStandaloneTables,
    /// 已读照明属性槽，后续 Map 字段仍保留为未知。
    AfterIllumination,
    /// 照明后的定长字段已读，下一段 Map 字段保留为未知。
    AfterIlluminationFields,
    /// 照明后几何槽为空，停止于 IBorder 槽之前。
    AfterNullGeometry,
    /// 照明后非空几何槽已读取，停止于 IBorder 槽之前。
    AfterGeometry,
    /// 照明后几何及边框槽已完整读取。
    AfterNullBorder,
    /// 边框后版本块中已确认字段的停止阶段。
    AfterBorderTail {
        stage: u8,
    },
}

impl MapSuffixStop {
    /// 停止原因的固定说明（供诊断直接输出）。
    pub fn describe(self) -> String {
        match self {
            Self::Complete => "Map 对象体已完整消费".into(),
            Self::LayerListFlag1Body { index, offset, .. } => format!(
                "图层列表条目 {index}（offset 0x{offset:x}）为标志 1 新对象：体无外部\
                 长度，类分派读取器只覆盖已确认前缀，停止"
            ),
            Self::LegacyLayerBody { index, offset } => {
                format!("旧图层列表条目 {index}（offset 0x{offset:x}）对象体尚未读完")
            }
            Self::LegacyTableName { offset } => {
                format!("旧表 IName 条目未读完（offset 0x{offset:x}）")
            }
            Self::BaseGraphicsLayerBody { offset, .. } => format!(
                "基本图形层对象（offset 0x{offset:x}）回引类不匹配或新对象体未完整读取，停止"
            ),
            Self::MapSurroundBody { index, offset, .. } => format!(
                "MapSurround 条目 {index}（offset 0x{offset:x}）的回引类不匹配或新对象体未完整读取，停止"
            ),
            Self::EnvelopeObjectBody { offset, .. } => format!(
                "IEnvelope 槽位对象（offset 0x{offset:x}）的回引类不匹配或新对象体未完整读取，停止"
            ),
            Self::MapSurroundFamilyBody { index, reason, .. } => format!(
                "MapSurround 条目 {index}（族装饰物）体在停止点停止：{}；游标停在其停止点",
                reason.describe()
            ),
            Self::ScaleLineBody { index, reason } => {
                format!("MapSurround 条目 {index} 的比例尺线体内停止：{reason:?}")
            }
            Self::BookmarkBody { index, offset, .. } => format!(
                "书签条目 {index}（offset 0x{offset:x}）的回引类不匹配或新对象体未完整读取，停止"
            ),
            Self::AfterIllumination => "照明属性槽已读；后续 Map 字段保留为未知".to_string(),
            Self::AfterIlluminationFields => {
                "照明后定长字段已读；后续 Map 字段保留为未知".to_string()
            }
            Self::AfterNullGeometry => "IGeometry 槽为空；从 IBorder 槽起保留未知".to_string(),
            Self::AfterGeometry => "IGeometry 槽已读；从 IBorder 槽起保留未知".to_string(),
            Self::AfterNullBorder => {
                "IGeometry 和 IBorder 槽已读取；后续 Map 字段保留为未知".to_string()
            }
            Self::AfterBorderTail { stage } => {
                format!("IBorder 后版本块已读至阶段 {stage}；后续字段保留为未知")
            }
            Self::AfterBookmarks => {
                "书签循环之后未匹配完整的保存侧属性前导，余下原样保留".to_string()
            }
            Self::AfterPostBookmarkPrefix {
                standalone_table_count: 0,
            } => "书签后的属性前导已读，独立表集合为空；从照明属性槽起保留未知".to_string(),
            Self::AfterPostBookmarkPrefix {
                standalone_table_count,
            } => {
                format!("书签后的属性前导已读；从 {standalone_table_count} 条独立表记录起保留未知")
            }
            Self::StandaloneTableBody { offset } => {
                format!("独立表未闭合；从 offset 0x{offset:x} 起保留未知")
            }
            Self::AfterStandaloneTables => "独立表集合已读；从照明槽起保留未知".to_string(),
        }
    }
}

/// Map 对象体后缀序列的解析结果。
///
/// 各阶段字段仅在读取到达时为 `Some`/非空；中途停止时其后阶段全部保持
/// `None`，停止点之后的字节保留在 [`MapSuffix10_1::remaining_bytes`]。
#[derive(Debug, Clone, PartialEq)]
pub struct MapSuffix10_1 {
    /// Map v21–v27 的旧遮罩附加值。
    pub legacy_masking_short: Option<u16>,
    /// 图层列表（含条目、活动索引与列表自身的停止信息）。
    pub layer_list: LayerList10_1,
    /// 基本图形层对象槽位（到达时）。
    pub base_graphics_layer: Option<ObjectSlot10_1>,
    /// 基本图形层为 CompositeGraphicsLayer 新对象时的已确认体前缀（读取器
    /// 在首个不可闭合字段处停止，体剩余保留在未知尾部中；解析失败时为
    /// `None`，停止原因仍为
    /// [`MapSuffixStop::BaseGraphicsLayerBody`]）。
    pub base_graphics_layer_parsed: Option<CompositeGraphicsLayerPrefix10_1>,
    /// 已完整读取的 FDO 基本图形层。
    pub base_fdo_graphics_layer:
        Option<Box<crate::layers::fdo_graphics_layer::FdoGraphicsLayerPrefix10_1>>,
    /// MapSurround 计数原始值（到达时；负数在读取时已拒绝）。
    pub map_surround_count: Option<i32>,
    /// 已消费的 MapSurround 条目（按流内顺序）。
    pub map_surrounds: Vec<ObjectSlot10_1>,
    /// MapSurround 条目中已整体消费的元素体（与 [`Self::map_surrounds`]
    /// 下标对齐；未知类或解析失败为 `None`，后缀在该条目停止）。
    pub map_surround_parsed: Vec<Option<MapSurroundElement10_1>>,
    /// WKSEnvelope 显示范围（到达时）。
    pub extent: Option<WksEnvelope10_1>,
    /// WKSEnvelope 起点偏移（诊断用）。
    pub extent_offset: Option<usize>,
    /// WKSEnvelope 之后的两个 int32 原始位模式（用途未定性，原样保留）。
    pub raw_int32_pair: Option<(i32, i32)>,
    /// IEnvelope 槽位对象（到达时）。
    pub envelope_object: Option<ObjectSlot10_1>,
    /// IEnvelope 槽位为 Envelope 新对象时的完整对象体（Envelope 读取器覆盖
    /// 全部版本分支，读取成功即整体消费，后缀可继续；解析失败时为 `None`，
    /// 停止原因仍为 [`MapSuffixStop::EnvelopeObjectBody`]）。
    pub envelope_object_parsed: Option<Envelope10_1>,
    /// 书签计数原始值（到达时；负数在读取时已拒绝）。
    pub bookmark_count: Option<i32>,
    /// 已消费的书签条目（按流内顺序）。
    pub bookmarks: Vec<ObjectSlot10_1>,
    /// 书签条目中已整体消费的元素体（与 [`Self::bookmarks`] 下标对齐；
    /// 未知类或解析失败为 `None`，后缀在该条目停止）。
    pub bookmark_parsed: Vec<Option<BookmarkElement10_1>>,
    /// 书签后与 10.1 普通写侧对位的局部属性。没有匹配完整前导时为 None。
    pub post_bookmark: Option<PostBookmarkPrefix10_1>,
    /// 已读独立表槽；最后一个体可能携带内部停止原因。
    pub standalone_tables: Vec<(ObjectSlot10_1, Option<StandaloneTablePrefix10_1>)>,
    /// v0–v10 的旧表来源名称。
    pub legacy_table_names: Vec<(usize, DatasetNameMoreSlot10_1)>,
    /// 独立表计数为零时到达的照明属性槽。
    pub illumination: Option<IlluminationSlot10_1>,
    /// v0–v3 内联照明，依次保存三维点和附加 double 的位模式。
    pub legacy_illumination: Option<(usize, [u64; 4])>,
    /// v0–v4 共用的照明后字段，原生版本门跳过的字段为空。
    pub legacy_illumination_fields: Option<LegacyPostIlluminationFields10_1>,
    /// 照明后定长字段，保留流内原始值。
    pub post_illumination: Option<PostIlluminationFields10_1>,
    /// 照明后的 IGeometry 槽；新对象携带解析体。
    pub post_illumination_geometry: Option<(ObjectSlot10_1, Option<MapGeometryBody10_1>)>,
    /// 仅保留已确认的 IGeometry 空引用；未到达、截断或非空时为 None。
    pub post_illumination_null_geometry: Option<ObjectSlot10_1>,
    /// 几何空槽之后的 IBorder 空引用；非空结果见 `post_illumination_border`。
    pub post_illumination_null_border: Option<ObjectSlot10_1>,
    /// 已完整读取的边框槽（含空槽）。
    pub post_illumination_border: Option<(usize, DecorSlot10_1)>,
    /// IBorder 后版本块，按原生顺序保留可达字段。
    pub post_border_tail: PostBorderTail10_1,
    /// 停止原因（恒有：书签循环之后也属停止点）。
    pub stop: MapSuffixStop,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}
