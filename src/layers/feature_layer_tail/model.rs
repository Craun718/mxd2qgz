//! 要素图层后继段的字段、槽位与停止原因。

use super::*;
use crate::layers::annotate_props::{
    AnnotatePropsBody10_1, AnnotatePropsStop10_1, DisplayExpressionPropsPrefix10_1,
    EditTemplateManagerBody10_1, EditTemplateManagerStop10_1, EnvelopeSlot10_1,
    HotLinkExpressionPropsBody10_1,
};
use crate::layers::feature_id_set::FeatureIdSetBody10_1;
use crate::layers::globe_layer_properties::GlobeLayerProperties10_1;
use crate::layers::hatch_layer_extension::HatchLayerExtension10_1;
use crate::layers::layer_extensions::{
    DynamicTiledLayerProperties10_1, E2LayerExtensionValues10_1,
    FeatureServiceLayerEditExtension10_1, ServerLayerExtension10_1,
};
use crate::layers::route_layer_extension::RouteLayerExtension10_1;
use crate::layers::scene_layer_properties::SceneLayerProperties10_1;
use crate::layers::time_layer_track_extension::TimeLayerTrackExtension10_1;
use crate::layers::tracking_filter_layer_extension::TrackingFilterLayerExtension10_1;
use crate::objects::display_color::ColorSlot10_1;
use crate::objects::display_symbol::SymbolStop10_1;
use crate::objects::hyperlink::HyperlinkBody10_1;
use crate::objects::property_set::PropertySetObjectStream10_1;

/// IHyperlink 计数循环（请求 IID `{3036D35D-…}`）条目的分类结果。
///
/// Hyperlink 体已由 D 轮闭合（`objects::hyperlink`），接线轮起循环条目按
/// 类标识分派整体解析（携带体类型故不再 `Copy`/`Eq`，仅 `Clone`/
/// `PartialEq`）；其余 IHyperlink 实现类（样本外）维持停止回退。
#[derive(Debug, Clone, PartialEq)]
pub enum HyperlinkSlot10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。类标识原样保留、不校验。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 Hyperlink 对象（接线轮起类标识经 [`HYPERLINK_CLASS_ID`] 校验时整
    /// 体解析其体；体内无停止点，失败路径只有整体报错，键已由条目分类登
    /// 记。证据：docs/arcmap-10.1-hyperlink.md「接线建议」；样本计数恒 0，
    /// 接线后样本行为不变，仅合成输入覆盖）。
    Hyperlink(Box<HyperlinkBody10_1>),
}

/// FeatureLayer 后继字段段（渲染器槽 +0x144 GUID 之后）读取的停止原因。
///
/// 全部为「成功停止」：游标停在最深可闭合点，剩余字节原样保留。接线轮起
/// 标注环体内 TextSymbol 体停止透传携带体类型（`AnnotatePropsBody` 变体不
/// 再 `Copy`/`Eq`，仅 `Clone`/`PartialEq`）。
#[derive(Debug, Clone, PartialEq)]
pub enum SuccessorStop10_1 {
    /// 后继段完整消费（读取器当前位置即 FeatureLayer 对象体语义终点）。
    /// 10.1 写侧对称序列的最后一个字段为 `short(+0x2ca)`（读侧版本 >0x21
    /// 门），其后无流内字段。
    TailCompleted,
    /// FieldInfo 计数循环后的延续段因流耗尽无法开始（ALPC 槽对象头 16 字
    /// 节都读不满），或 ALPC 槽头类标识不是
    /// AnnotateLayerPropertiesCollection（游标均回退/停在循环终点；后者与
    /// 既有调用方断言兼容，停止原因不再细分）。
    FieldInfoLoopCompleted,
    /// ALPC 体内的停止（游标停在其停止点）。
    AnnotatePropsBody(AnnotatePropsStop10_1),
    /// FeatureIDSet 槽的新对象类标识不是 FeatureIDSet：游标回退到该槽位
    /// 起点。
    FeatureIdSetUnsupported { class_id: [u8; 16], key: u32 },
    /// IDisplayFilter 槽（`{19F85377-…}`，版本 ≥2）的新对象类标识未闭合
    /// （样本空标记）：游标回退到该槽位起点，其后的 3 short 段不可达。
    /// 此前「该槽为 EditTemplate 宿主」的假设已撤销（宿主 = 图层扩展段的
    /// EditTemplateManager）。
    DisplayFilterUnsupported { class_id: [u8; 16], key: u32 },
    /// IName 槽（`{4BA33331-…}`，版本 ≥4）的新对象类标识未闭合。
    NameUnsupported { class_id: [u8; 16], key: u32 },
    /// 关系类循环第 `index` 条（`{311C2EE2-…}`，版本 >6）的新对象类标识
    /// 未闭合。
    RelationshipClassUnsupported {
        class_id: [u8; 16],
        key: u32,
        index: usize,
    },
    /// IEnvelope 槽（`{1B077914-…}`）的新对象类标识未闭合；`which` 为槽位
    /// 序（0 = 版本 >8 槽，1 = 版本 >0xe 槽）。Envelope 体本身未在 src/
    /// 闭合（样本两槽均空标记）。
    EnvelopeUnsupported {
        class_id: [u8; 16],
        key: u32,
        which: u8,
    },
    /// 图层扩展段（版本 ≥0xb）某条目的类标识未闭合：游标回退到该条目
    /// `[int64 尺寸]` 字段起点（该条目整体不消费），其后的 double +0x1e8
    /// 等不可达。
    LayerExtensionUnsupported { class_id: [u8; 16], size: i64 },
    /// 扩展条目为 EditTemplateManager 但体内停止（游标停在其停止点）。
    EditTemplateManagerBody(EditTemplateManagerStop10_1),
    /// ISymbol 槽（`{F3435802-…}`，版本 >0xd）经符号族分派后的未闭合类。
    SymbolSlotUnsupported { class_id: [u8; 16], key: u32 },
    /// IUID 槽（`{1714D59B-…}`，版本 >0x10）的新对象类标识未闭合。
    UidUnsupported { class_id: [u8; 16], key: u32 },
    /// 显示或热链接表达式属性槽的新对象类，或其内部的引擎类尚未支持。
    ExpressionPropsUnsupported { class_id: [u8; 16], key: u32 },
    /// 版本 0x1c..0x1f 分支（10.1 不写）的槽位新对象类标识未闭合；`which`
    /// 为槽序（0 = `{F6CBA4A3-…}`，1 = `{BD724B95-…}`）。
    LegacyTimeSlotUnsupported {
        class_id: [u8; 16],
        key: u32,
        which: u8,
    },
    /// TimeData 族（版本 ≥0x20）槽位的新对象类标识未闭合；`which` 为槽序
    /// （0 = TimeData，1 = TimeTable）。
    TimeSlotUnsupported {
        class_id: [u8; 16],
        key: u32,
        which: u8,
    },
    /// IHyperlink 循环第 `index` 条（0 起）为新对象（Hyperlink 族 coclass
    /// 体未闭合）：游标回退到该条目对象头起点，其后条目不可达。
    HyperlinkNewObject {
        class_id: [u8; 16],
        key: u32,
        index: usize,
    },
    /// IColor 槽（请求 IID `{20CD40B0-…}`）的新对象类标识不是 RgbColor：
    /// 游标回退到该槽位起点，其后的字符串段不可达。
    ColorUnsupported { class_id: [u8; 16], key: u32 },
    /// FieldInfo 循环第 `index` 条（0 起）的新对象类标识不是 FieldInfo：
    /// 游标回退到该条目对象头起点，其后条目不可达。
    FieldInfoEntryUnsupported {
        class_id: [u8; 16],
        key: u32,
        index: usize,
    },
    /// 某 FieldInfo 体内的停止（游标停在其 INumberFormat 槽位起点）。
    FieldInfoBody(FieldInfoStop10_1),
    /// ㉖ ISymbol 槽为全闭合符号族成员且其体内出现嵌套停止（原因透传，
    /// 游标停在其停止点）。
    SymbolNested(SymbolStop10_1),
}

/// FeatureLayer::Load（`0x6f6e9940`）渲染器槽 +0x144 GUID 之后的后继字段段
/// 已确认前缀。
///
/// 字段序（全部来自 10.1.0.3035 FeatureLayer.dll 反编译，样本
/// `0x5b0..0xb8e` 逐字节吻合；对象内存偏移为反编译槽位）：
/// ① String → obj+0x154 → ② double → obj+0x158 → ③ double → obj+0x160 →
/// ④ short → obj+0x168 → ⑤ int32 计数 + 循环 LoadObject(IHyperlink
/// `{3036D35D-…}`)（每项仅 LoadObject + 数组入集辅助 `0x6f701ad0`，无其他
/// 流读取）→ ⑥ LoadObject(IColor `{20CD40B0-…}`) → ⑦ String → obj+0x1a8 →
/// ⑧ String → obj+0x184 → ⑨ int32 → obj+0x188 → ⑩ int32 FieldInfo 计数 +
/// 循环 [（版本 >5）String 条目名 + LoadObject(IFieldInfo
/// `{A2BAAE2C-…}`)] → ⑪ LoadObject(ALPC `{1D5849F2-…}`，第九轮闭合体) →
/// ⑫ short → obj+0x1bc → ⑬ LoadObject(FeatureIDSet `{D5BB4B87-…}`) →
/// ⑭ int32 选择集计数 + count × int32（原生单次整块读）→ ⑮ short →
/// obj+0x1fe → ⑯ LoadObject(IDisplayFilter `{19F85377-…}`，版本 ≥2) →
/// ⑰ short ×3 → obj+0x21c/+0x220/+0x21e（版本 ≥3）→ ⑱ int32 → obj+0x22c
/// （版本 ≥0xc）→ ⑲ LoadObject(IName `{4BA33331-…}`，版本 ≥4) → ⑳ int32
/// 关系类计数 + 循环 LoadObject({311C2EE2-…})（版本 >6）→ ㉑ String →
/// obj+0x18c（版本 ≥8）→ ㉒ LoadObject(IEnvelope `{1B077914-…}`，版本 >8)
/// → ㉓ int32 范围计数 + count × int32（版本 >9，逐元素读）→ ㉔ 图层扩展段
/// （版本 ≥0xb；LayerLib.dll `ExtensionHelper::LoadExtensions` 格式：
/// [int32 计数][每条 int64 尺寸 + 16 字节 CLSID + 体]；EditTemplateManager
/// 体在本轮闭合，EditTemplate 宿主即此）→ ㉕ double → obj+0x1e8（版本
/// ≥0xd）→ ㉖ LoadObject(ISymbol `{F3435802-…}`，版本 >0xd) → ㉗ short →
/// obj+0x12e + int32 → obj+0x1f0（版本 >0xe）→ ㉘ LoadObject(IEnvelope，
/// 版本 >0xe) → ㉙ LoadObject(IUID `{1714D59B-…}`，版本 >0x10) → ㉚ String
/// → obj+0x28c（版本 ≥0x12）→ ㉛ short → obj+0x1d8（版本 ≥0x13）→ ㉜
/// double ×2 → obj+0x290/+0x298（版本 ≥0x14）→ ㉝ short → obj+0x1da（版本
/// ≥0x15）→ ㉞ int32 → obj+0x244（版本 ≥0x16）→ ㉟ short → obj+0x1be（版本
/// ≥0x17）→ ㊱ CInternalLayerBase::ReadPreJoinDefExpressions（LayerLib.dll
/// `0x786c5d30`：int32 计数 + count × [String + String]，版本 >0x17）→
/// ㊲ int32 → obj+0x2c0 + short ×3（版本 ≥0x19）→ ㊳ String ×4 →
/// obj+0x2cc/+0x2d0/+0x2d4/+0x2d8（版本 ≥0x19）→ ㊴ LoadObject({A62B9EC2-…}
/// ，版本 >0x19) → ㊵ short → obj+0x300 + String ×3（版本 >0x1a）→ ㊶
/// TimeData 族四段（版本 ≥0x20；LayerLib.dll `0x7870d8b0`/`0x7870df80`/
/// `0x7870e250`/`0x7870f6c0`，本轮闭合）→ ㊷ LoadObject({E720618B-…}，版本
/// >0x20) → ㊸ short → obj+0x2ca（版本 >0x21）。
/// 中间的 `FUN_6f6e0c00`（+0x144 GUID 后）、`FUN_6f6c8100`、`FUN_6f6acc10`、
/// `FUN_6f701ad0`、`FUN_6f6dd210`、`FUN_6f6fd550`、`FUN_6f7025b0`（选择集
/// 刷新路径）经反编译核对均不读流，无流内字节。
///
/// 版本 0x1c..0x1f 先读取旧标量块，0x1d 起读取 ITimeReference，
/// 0x1e 起读取 ITimeExtent。0x1f 的热链接属性与 0x21 起使用同一读取器。
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureLayerSuccessor10_1 {
    /// String → obj+0x154（样本「BSM」；语义未定，字段名样字符串候选）。
    pub string_154: String,
    /// double → obj+0x158（样本 0.0），语义未定。
    pub double_158: f64,
    /// double → obj+0x160（样本 0.0），语义未定。
    pub double_160: f64,
    /// IGeoFeatureLayer::DisplayAnnotation 原始 BOOL，持久化接口 +0x168。
    pub short_168: i16,
    /// IHyperlink 循环声明计数（样本 0）。负数原生不进循环，原样保留。
    pub hyperlink_count: i32,
    /// IHyperlink 循环已消费条目（按流内顺序）。
    pub hyperlinks: Vec<HyperlinkSlot10_1>,
    /// IColor 槽（请求 IID `{20CD40B0-…}`）分类；新对象仅支持 RgbColor。
    pub color: ColorSlot10_1,
    /// String → obj+0x1a8（样本空串），语义未定。
    pub string_1a8: String,
    /// String → obj+0x184（样本空串），语义未定。
    pub string_184: String,
    /// int32 → obj+0x188（样本 0），语义未定。
    pub int32_188: i32,
    /// FieldInfo 循环声明计数（样本 14）。负数原生不进循环，原样保留。
    pub field_info_count: i32,
    /// FieldInfo 循环已消费条目（按流内顺序）。
    pub field_infos: Vec<FieldInfoLoopEntry10_1>,
    /// ⑪ ALPC 槽（请求 IID `{1D5849F2-…}`）分类；新对象仅支持
    /// AnnotateLayerPropertiesCollection。前置停止时 `None`。
    pub annotate_props: Option<AnnotatePropsSlot10_1>,
    /// ⑫ short → obj+0x1bc（样本 0xFFFF），语义未定。前置停止时 `None`。
    pub short_1bc: Option<i16>,
    /// ⑬ FeatureIDSet 槽分类。前置停止时 `None`。
    pub feature_id_set: Option<FeatureIdSetSlot10_1>,
    /// ⑭ 选择集 ID 计数（样本 0）。负数原生不进循环，原样保留。前置停止
    /// 时 `None`。
    pub selection_id_count: Option<i32>,
    /// ⑭ 已消费的选择集 ID（原生单次整块读 count × int32）。
    pub selection_ids: Vec<i32>,
    /// ⑮ short → obj+0x1fe（样本 -1），语义未定。前置停止时 `None`。
    pub short_1fe: Option<i16>,
    /// ⑯ IDisplayFilter 槽分类（版本 ≥2）。前置停止/版本不足时 `None`。
    pub display_filter: Option<DisplayFilterSlot10_1>,
    /// ⑰ short ×3 → obj+0x21c/+0x220/+0x21e（版本 ≥3；样本 0/0/0），语义
    /// 未定。前置停止/版本不足时 `None`。
    pub shorts_21c_220_21e: Option<[i16; 3]>,
    /// ⑱ int32 → obj+0x22c（版本 ≥0xc；样本 0），语义未定。
    pub int32_22c: Option<i32>,
    /// ⑲ IName 槽分类（版本 ≥4）。前置停止/版本不足时 `None`。
    pub name: Option<RefSlot10_1>,
    /// ⑳ 关系类循环声明计数（版本 >6；样本 0）。负数原生不进循环。
    pub relationship_class_count: Option<i32>,
    /// ⑳ 已消费的关系类槽位条目。
    pub relationship_classes: Vec<RefSlot10_1>,
    /// ㉑ String → obj+0x18c（版本 ≥8；样本 cb=2 空串），语义未定。
    pub string_18c: Option<String>,
    /// ㉒ 显式 AOI 的空引用或回引（版本 >8）。
    pub envelope_1: Option<RefSlot10_1>,
    /// ㉒ 内联的显式 AOI 包络。缺失时原生范围回退由图层运行环境决定。
    pub explicit_area_of_interest: Option<Box<crate::objects::envelope::Envelope10_1>>,
    /// ㉓ 范围计数（版本 >9；样本 0）。负数原生不进循环。
    pub range_count: Option<i32>,
    /// ㉓ 已消费的范围 int32（逐元素读）。
    pub range_ids: Vec<i32>,
    /// ㉔ 图层扩展段声明计数（版本 ≥0xb；样本 1）。负数原生不进循环。
    pub extension_count: Option<i32>,
    /// ㉔ 已消费的扩展条目（按流内顺序）。
    pub extensions: Vec<LayerExtension10_1>,
    /// ㉕ double → obj+0x1e8（版本 ≥0xd；样本未达），语义未定。
    pub double_1e8: Option<f64>,
    /// ㉖ ISymbol 槽（请求 IID `{F3435802-…}`）分类（版本 >0xd；第十轮起
    /// 全闭合符号集，嵌套停止经 `stop` 的 `SymbolNested` 透传）。
    pub symbol: Option<SymbolSlotFull10_1>,
    /// ㉗ short → obj+0x12e（版本 >0xe），语义未定。
    pub short_12e: Option<i16>,
    /// ㉗ int32 → obj+0x1f0（版本 >0xe），语义未定。
    pub int32_1f0: Option<i32>,
    /// ㉘ 持久化的数据集范围缓存（版本 >0xe）；SQL 查询图层加载时也用它恢复数据源范围。
    pub envelope_2: Option<EnvelopeSlot10_1>,
    /// 该槽回引的已解析包络体。
    pub envelope_2_referenced_body: Option<std::sync::Arc<crate::objects::envelope::Envelope10_1>>,
    /// ㉙ IUID 槽分类（版本 >0x10；第十轮起 UID 新对象整体解析）。
    pub uid: Option<UidSlot10_1>,
    /// ㉚ String → obj+0x28c（版本 ≥0x12），语义未定。
    pub string_28c: Option<String>,
    /// ㉛ short → obj+0x1d8（版本 ≥0x13），语义未定。
    pub short_1d8: Option<i16>,
    /// ㉜ double → obj+0x290（版本 ≥0x14），语义未定。
    pub double_290: Option<f64>,
    /// ㉜ double → obj+0x298（版本 ≥0x14），语义未定。
    pub double_298: Option<f64>,
    /// ㉝ short → obj+0x1da（版本 ≥0x15），语义未定。
    pub short_1da: Option<i16>,
    /// ㉞ int32 → obj+0x244（版本 ≥0x16），语义未定。
    pub int32_244: Option<i32>,
    /// ㉟ short → obj+0x1be（版本 ≥0x17；样本未达），语义未定。
    pub short_1be: Option<i16>,
    /// ㊱ PreJoinDefExpressions 块（版本 >0x17；计数后直接为 String 对，
    /// 前置停止时 `None`）。
    pub pre_join: Option<PreJoinBlock10_1>,
    /// ㊲ int32 → obj+0x2c0（版本 ≥0x19），语义未定。
    pub int32_2c0: Option<i32>,
    /// ㊲ short ×3 → obj+0x2c4/+0x2c6/+0x2c8（版本 ≥0x19），语义未定。
    pub shorts_2c4_2c6_2c8: Option<[i16; 3]>,
    /// ㊳ String ×4 → obj+0x2cc/+0x2d0/+0x2d4/+0x2d8（版本 ≥0x19），语义
    /// 未定。
    pub strings_2cc_2d0_2d4_2d8: Option<[String; 4]>,
    /// ㊴ {A62B9EC2} 槽分类（版本 >0x19；A 轮起 DisplayExpressionProperties
    /// 完整体解析——体在表达式引擎槽处完结，无尾段，证据
    /// docs/arcmap-10.1-dep-tail.md 第一节；其余类维持停止回退）。
    pub expression_props: Option<ExpressionPropsSlot10_1>,
    /// ㊵ short → obj+0x300（版本 >0x1a），语义未定。
    pub short_300: Option<i16>,
    /// ㊵ String ×3 → obj+0x304/+0x308/+0x30c（版本 >0x1a），语义未定。
    pub strings_304_308_30c: Option<[String; 3]>,
    /// ㊶ 版本 0x1c..0x1f 分支标量块（short + String ×4 + short + double +
    /// int32；10.1 不写，无样本佐证；本轮静态闭合）。仅该版本区间读取。
    pub legacy_scalars: Option<LegacyTailScalars10_1>,
    /// ㊶ TimeData 段（版本 ≥0x20；A 轮起接 dep_tail 族读取器，槽位新对象
    /// 为 TimeReference 时整体解析）。
    pub time_data: Option<crate::layers::dep_tail::TimeDataSegment10_1>,
    /// ㊶ TimeTableDefinition 段（版本 ≥0x20；ITimeExtent 槽接 dep_tail）。
    pub time_table_definition: Option<crate::layers::dep_tail::TimeTableSegment10_1>,
    /// ㊶ TimeDimensionDefinition 段（版本 ≥0x20）。
    pub time_dimension_definition: Option<crate::layers::dep_tail::TimeDimensionSegment10_1>,
    /// ㊶ TimeDataDisplay 段（版本 ≥0x20）。
    pub time_data_display: Option<crate::layers::dep_tail::TimeDisplaySegment10_1>,
    /// ㊶ 版本 0x1c..0x1f 分支的时间族槽（A 轮起 ITimeReference/ITimeExtent
    /// 槽接 dep_tail 体读取器；10.1 docVersion 不写该分支，无样本佐证）。
    /// 仅该版本区间读取。
    pub legacy_time_slots: Option<LegacyTimeSlots10_1>,
    /// ㊷ IHotLinkExpressionProperties 槽（版本 0x1f 或 >0x20）。
    pub hot_link_expression_props: Option<HotLinkSlot10_1>,
    /// ㊸ short → obj+0x2ca（版本 >0x21；样本未达），语义未定。
    pub short_2ca: Option<i16>,
    /// 停止原因（恒有：本读取器始终在最深可闭合点停止）。
    pub stop: SuccessorStop10_1,
    /// 停止点之后剩余的字节数（相对传入 Reader 窗口）。
    pub remaining_bytes: usize,
}

impl FeatureLayerSuccessor10_1 {
    /// 返回原始范围缓存槽；保留缺省、空引用、回引与已解析包络的区别。
    pub fn cached_dataset_extent(&self) -> Option<&EnvelopeSlot10_1> {
        self.envelope_2.as_ref()
    }
}

/// 通用「仅空标记/回引可消费」槽位的分类结果（第九轮延续段的标量段之间的
/// LoadObject 槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefSlot10_1 {
    /// 16 字节全零类标识：空引用，无键、无对象体。
    Null,
    /// 键已见：回引条目，无对象体。类标识原样保留、不校验。
    BackReference { class_id: [u8; 16], key: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DisplayFilterSlot10_1 {
    Reference(RefSlot10_1),
    Transparency {
        key: u32,
        version: u16,
        filter_short: u16,
        base_version: u16,
        base_values: [u32; 2],
    },
}

// DisplayCore 0x6ebe7fc0 读取本类字段，再委派 0x6eb9f4c0 读基类。
/// ⑪ ALPC 槽（请求 IID `{1D5849F2-…}`）的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum AnnotatePropsSlot10_1 {
    /// 空标记（原生 LoadObject 对空引用返回空集合候选）。
    Null,
    /// 回引条目。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 AnnotateLayerPropertiesCollection 对象：已解析体（体内停止经
    /// `body.stop` 传播为 [`SuccessorStop10_1::AnnotatePropsBody`]）。
    Collection(Box<AnnotatePropsBody10_1>),
}

/// ⑬ FeatureIDSet 槽（请求 IID `{D5BB4B87-…}`）的分类结果。
#[derive(Debug, Clone, PartialEq)]
pub enum FeatureIdSetSlot10_1 {
    /// 空标记。
    Null,
    /// 回引条目。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 FeatureIDSet 对象：已解析体（无停止点）。
    FeatureIdSet(Box<FeatureIdSetBody10_1>),
}

/// ㉙ IUID 槽条目分类。
#[derive(Debug, Clone, PartialEq)]
pub enum UidSlot10_1 {
    /// 空引用。
    Null,
    /// 回引条目。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 UID 对象：已解析体（无停止点）。
    Uid(Box<UidBody10_1>),
}

/// ㊴ {A62B9EC2}=IDisplayExpressionProperties 槽条目分类。
#[derive(Debug, Clone, PartialEq)]
pub enum ExpressionPropsSlot10_1 {
    /// 空引用。
    Null,
    /// 回引条目。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 DisplayExpressionProperties 对象：完整体（版本/表达式串/int16/
    /// 引擎槽——A 轮裁决 DEP::Load 读流序列仅此四项，体在引擎槽处完结，
    /// 见 docs/arcmap-10.1-dep-tail.md 第一节；不再产生体内停止）。
    Display(Box<DisplayExpressionPropsPrefix10_1>),
}

/// ㊷ {E720618B}=IHotLinkExpressionProperties 槽条目分类。
#[derive(Debug, Clone, PartialEq)]
pub enum HotLinkSlot10_1 {
    /// 空引用。
    Null,
    /// 回引条目。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 HotLinkExpressionProperties 对象:已解析体(样本结构)。
    Body(Box<HotLinkExpressionPropsBody10_1>),
}

/// ㉔ 图层扩展段（LayerLib.dll `ExtensionHelper::LoadExtensions`）的条目。
#[derive(Debug, Clone, PartialEq)]
pub enum LayerExtension10_1 {
    /// EditTemplateManager（`{A0162E85-…}`）：已解析体（EditTemplate 宿主；
    /// 体内停止经 `body.stop` 以
    /// [`SuccessorStop10_1::EditTemplateManagerBody`] 传播）。
    EditTemplateManager(Box<EditTemplateManagerBody10_1>),
    PropertySet(Option<Box<PropertySetObjectStream10_1>>),
    ServerLayerExtension(Option<Box<ServerLayerExtension10_1>>),
    /// 零长度旧式扩展由原生加载器跳过。
    RepresentationLayerExtension(Option<i16>),
    RouteLayerExtension(Option<Box<RouteLayerExtension10_1>>),
    HatchLayerExtension(Option<Box<HatchLayerExtension10_1>>),
    TrackingFilterLayerExtension(Option<Box<TrackingFilterLayerExtension10_1>>),
    E2LayerExtensionValues(Option<E2LayerExtensionValues10_1>),
    FeatureServiceLayerEditExtension(Option<Box<FeatureServiceLayerEditExtension10_1>>),
    GlobeLayerProperties(Option<Box<GlobeLayerProperties10_1>>),
    SceneLayerProperties(Option<Box<SceneLayerProperties10_1>>),
    TimeLayerTrackExtension(Option<Box<TimeLayerTrackExtension10_1>>),
    DynamicTiledLayerProperties(Option<Box<DynamicTiledLayerProperties10_1>>),
}

/// 版本 0x1c..0x1f 分支的标量块（10.1 docVersion 不写；本轮静态闭合，无样
/// 本字节佐证）。
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyTailScalars10_1 {
    /// short（→ -0x62），语义未定。
    pub short_62: i16,
    /// String ×4（→ -0x78/-0x74/-0x70/-0x6c），语义未定。
    pub strings: [String; 4],
    /// short（→ -0x44），语义未定。
    pub short_44: i16,
    /// double（→ -0x40），语义未定。
    pub double_40: f64,
    /// int32（→ -0x38），语义未定。
    pub int32_38: i32,
}

/// ㊱ PreJoinDefExpressions 块（LayerLib.dll `0x786c5d30`）。
#[derive(Debug, Clone, PartialEq)]
pub struct PreJoinBlock10_1 {
    /// int32 计数(样本 0)。负数/零不进循环,原样保留。
    pub count: i32,
    /// 计数 × [String + String](样本未达)。
    pub pairs: Vec<(String, String)>,
}

/// 旧版时间族槽。0x1d 起读取 ITimeReference，0x1e 起读取 ITimeExtent。
#[derive(Debug, Clone, PartialEq)]
pub struct LegacyTimeSlots10_1 {
    /// ㊀ {F6CBA4A3}=ITimeReference 槽分类。
    pub time_reference: Option<crate::layers::dep_tail::TimeReferenceSlot10_1>,
    /// ㊁ {BD724B95}=ITimeExtent 槽分类。
    pub time_extent: Option<crate::layers::dep_tail::TimeExtentSlot10_1>,
}
