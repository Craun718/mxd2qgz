//! ArcMap 10.1 FeatureLayer 尾段链第一环（渲染器 SimpleRenderer 及其直接
//! 后继）对象体的严格读取子集。
//!
//! 证据来源：`docs/arcmap-10.1-featurelayer-tail.md`（2026-11-14 第七轮，
//! 本轮新研究记录）。链头是 `feature_layer` 渲染器槽（FeatureLayer::Load
//! `0x6f6e9940` 第 6 步，请求 IID `{40A9E884-…}`=IFeatureRenderer）处出现的
//! SimpleRenderer 新对象（样本 `temp/r6-maps.bin` 流内偏移 `0x3ed`，键 35）。
//! 本模块闭合以下五类体（字段序全部来自 10.1.0.3035 原生 DLL 反编译）：
//!
//! 1. **SimpleRenderer**（FeatureLayer.dll，IPersistStream 虚表 `0x6f7b0dfc`
//!    槽 +0x14 = 调整器 thunk `0x6f724cf0` → 实体 Load `0x6f722b70`，
//!    Save `0x6f722cf0`；GetClassID `0x6f722e00` 写出 CLSID
//!    `{F3435801-5779-11D0-98BF-00805F7CED21}`，与 esri.clsid 声明、样本
//!    `/Maps:0x3ed` 头三方互证）：
//!    ① int16 版本（`3 < (short)ver` 有符号比较，>3 拒绝；样本 3）→
//!    ② LoadObject(ISymbol `{F3435802-…}`)（样本 SimpleMarkerSymbol 键 36）→
//!    ③ LoadObject(ILegendGroup `{167C5E9F-…}`)（样本 LegendGroup 键 39）→
//!    ④ LoadObject(ILegendItem `{52AA5BC0-…}`)（样本 16 零空标记）→
//!    ⑤ int16 → obj+0x128（样本 0）→
//!    ⑥ LoadLegacyRotationFieldAndType(LayerLib.dll `0x786f93d0`，本类调用
//!    不带版本 short)：String 旋转字段 + int32 旋转类型（样本空串 + 0）→
//!    ⑦ String → obj+0x12c 标签（样本空串）→
//!    ⑧ 版本 >2：RotationRenderer::Load（LayerLib.dll `0x786f7e40`：short
//!    版本 ≤1 + int32 ×2 + String ×3 + double ×6）+ SizeRenderer::Load
//!    （LayerLib.dll `0x7870bbc0`：short 版本 ≤1 + int32 + String +
//!    double ×2）。
//!    Save `0x6f722cf0` 对称（写版本表 docVersion→3，样本 3）；docVersion<4
//!    时省略 ⑧（读侧按版本 >2 门，二者在 10.1 一致）。
//! 2. **SimpleMarkerSymbol**（DisplayCore.dll 10.1.0.3035，SHA-256
//!    `9b3e61f9…a926e4d2`，Setup1.cab 新提取；IPersistStream 虚表
//!    `0x6ec15724` 槽 +0x14 = thunk `0x6ebc0460` → 实体 Load `0x6ebbefa0`，
//!    Save `0x6ebbf190`；GetClassID `0x6ebbf310` 写出
//!    `{7914E5FE-C892-11D0-8BB6-080009EE4E41}`）：
//!    ① short 版本（>2 拒绝；样本 2）→ ② LoadObject(IColor
//!    `{20CD40B0-…}`) → ③ double（样本 6.0）→ ④ int32 ×3（样本 0/13/0，
//!    13 为 marker 样式候选）→ ⑤ double ×3（样本 0）→ ⑥ 1 字节（样本 1）→
//!    ⑦ double（样本 1.0）→ ⑧ LoadObject(IColor)（轮廓色）→
//!    ⑨ 版本 >1：short（样本 0xFFFF）。构造中的 `FUN_6eb406f0` 两处调用
//!    不读流（虚调用返回值），无流内字节。
//! 3. **RgbColor**（DisplayCore.dll，IPersistStream 虚表 `0x6ec0c70c` 槽
//!    +0x14 = thunk `0x6eb3dbf0` → 实体 Load `0x6eb3d8b0` → Color 核心
//!    `0x6eb35310`；Save `0x6eb3d8f0`/`0x6eb35470`；GetClassID `0x6eb3d930`
//!    写出 `{7EE9C496-D123-11D0-8383-080009B996CC}`）：
//!    ① short 版本 ≤1 → ② 第二个 short 版本 ≤1（Color 核心）→ ③ 1 字节
//!    分支标志：==0 → 3 个 double（经 Color 虚表 +0x34 装载，样本三实例
//!    flag 均 0）；!=0 → 4 字节 CMYK（虚表 +0x1c）→ ④ 1 字节 → ⑤ 1 字节
//!    （内存值按 `0xff - 流内字节` 取补）。flag==0 分支体长 31 字节，与样本
//!    三实例（键 37/38/154）逐字节吻合。实现（[`RGB_COLOR_CLASS_ID`]、体
//!    读取器）接线轮移入 [`crate::objects::display_color`]，此处仅重导出。
//! 4. **LegendGroup**（Layer.dll 10.1.0.3035，SHA-256 与既有基线一致，
//!    IPersistStream 虚表 `0x7866fa3c` 槽 +0x14 = Load `0x78665cc0`，Save
//!    `0x78665e20`；GetClassID `0x78665c80` 写出
//!    `{167C5EA2-AF20-11D1-8817-080009EC732A}`）：
//!    ① short 版本（>3 拒绝；样本 3）→ ② short → obj+0xc（样本 -1）→
//!    ③ 版本 ≥2：short → obj+0xe（<2 时内存默认 -1；样本 -1）→
//!    ④ String → obj+0x14（样本空串）→ ⑤ int32 计数 + 循环
//!    LoadObject(ILegendClass `{167C5E9E-…}`)（样本 1 → LegendClass 键 40）→
//!    ⑥ 版本 >2：short → obj+0x12（样本 0）。Save 写版本表 docVersion→3；
//!    docVersion>4 时才写 ⑥（读侧按版本 >2 门）。
//! 5. **LegendClass**（Layer.dll，IPersistStream 虚表 `0x7866f728` 槽 +0x14 =
//!    Load `0x78663560`，Save `0x78663640`；GetClassID `0x78662fe0` 写出
//!    `{167C5EA3-AF20-11D1-8817-080009EC732A}`）：
//!    ① short 版本（**反编译未见上限拒绝**，样本 2；本读取器仅按 ver>1 门
//!    分支，不设额外上限）→ ② LoadObject(ISymbol)（样本为对 SimpleMarker
//!    Symbol 键 36 的回引头，无体）→ ③ String 标签（样本空串）→
//!    ④ String 描述（样本空串）→ ⑤ LoadObject(ILegendClassFormat
//!    `{52AA5BC2-…}`)（样本 16 零空标记；新对象体未闭合 = 停止点）→
//!    ⑥ 版本 >1：int32 → obj+0x1c（样本 -1）。
//!
//! 样本对位（辅助观察，不作测试依赖）：`temp/r6-maps.bin` `0x3ed..0x602`
//! 逐字段吻合（见研究记录字段序表）；SimpleRenderer 体终结于 `0x5b0`，其
//! 后 FeatureLayer 的后继字段段（本模块 [`read_feature_layer_successor_10_1`]）
//! 经第八轮闭合至 FieldInfo 计数循环，样本 `0x5b0..0xafe` 逐字节吻合。
//!
//! 调用约定：调用者先用 [`crate::storage::object_stream::read_header_10_1`] 读取对象
//! 头并比对类常量，从对象头之后的位置调用各 `read_*_body_10_1`；本模块不
//! 重复读取对象头。嵌套条目用 [`crate::storage::object_refs::read_object_entry_10_1`]
//! 分类并登记（登记先于对象体解析是原生语义；为满足「失败不修改登记表」，
//! 全部登记发生在调用者登记表的副本上，成功后整体提交）。槽位新对象类标识
//! 未知时读取器在该槽位起点停止并回退（不保留该键，与 feature_layer 渲染
//! 器槽语义一致）；体内已闭合前缀的停止（如 SMS 的第二个 IColor 槽）传播
//! 为外层停止原因，游标停在内层停止点（与 feature_layer 的
//! `DataSource` 停止传播语义一致）。
//!
//! 未解决问题（详见研究记录「未解决事项」；接线轮更新）：
//! - ILegendItem 槽（`{52AA5BC0-…}`）的 coclass 体未闭合（样本为空标记，
//! 无字节佐证），新对象即停止；
//! - ILegendClassFormat 槽（`{52AA5BC2-…}`）：LegendClassFormat 体已闭合
//! （`legend_format` 模块，接线轮接入），其余 ILegendClassFormat 实现类新
//! 对象维持停止；样本该槽为空标记；
//! - ISymbol 槽：SimpleMarkerSymbol 与本轮闭合的 DisplayCore 同族
//! （SimpleLineSymbol/Fill、MarkerLine/CartographicLine/HashLine，接线轮
//! 经 [`crate::objects::display_symbol`] 分派）整体解析；MultiLayer 等
//! 其余符号类新对象维持停止；
//! - IColor 槽：五类闭合颜色（RgbColor/HsvColor/HlsColor/GrayColor/
//! CmykColor）经 [`crate::objects::display_color`] 分派整体解析（接线轮
//! 接入）；其余颜色类新对象维持停止；
//! - RotationRenderer/SizeRenderer 的「3D 随机旋转上下限」double ×6 中前
//!   3 个样本为 0、后 3 个为 360.0，语义为候选（对称写侧 getter 未逐个定
//!   名）；各 int32/String 的业务命名（style 候选等）按内容推断；
//! - 第三轮研究文档 IID 表中 `{F3435802-…}` 的 Data2 误记为 5799，经本轮
//!   二进制字节与类型库双重复核应为 **5779**（与 SimpleRenderer CLSID 同
//!   Data2），研究记录已更正。
//!
//! 后继字段段（第八轮闭合，见文末 [`read_feature_layer_successor_10_1`]）
//! 的未解决问题（接线轮更新）：
//! - IHyperlink 循环（请求 IID `{3036D35D-…}`，第五轮类型库定名）：Hyperlink
//!   体已由 D 轮闭合（`objects::hyperlink`），接线轮起循环条目按类标识分派
//!   整体解析；其余 IHyperlink 实现类维持停止（样本计数恒 0，接线后样本行
//!   为不变）；
//! - INumberFormat 槽（`{7E4F470D-…}`）接线轮起为四类分派（NumericFormat
//!   既有 + Percentage/Fraction/Rate，`objects::number_format` 重导出消除双
//!   份副本）；esriSystem 同族其余类未研究（新对象即停止）；
//! - 后继段各标量的业务语义未定性：+0x154 字符串（样本「BSM」，字段名样
//!   候选）、+0x158/+0x160 double（样本 0.0）、+0x168 short、+0x1a8/+0x184
//!   字符串（样本空串）、+0x188 int32 均原样保留；FieldInfo 的 -0x16
//!   （可见性 VARIANT_BOOL 候选，样本 OBJECTID 0xFFFF/BSM 0x0000）、-0x14、
//!   -0x18/-0x1c（样本 -1/-1）、-0x8/-0x6（样本 0/-1 或 0/0）与
//!   NumericFormat 的 int32 ×4/short ×3（样本 0/0/0/12 与 0/6/0/12 +
//!   0/0/0）同样未定性；
//! - FieldInfo 循环条目名「样本恒与别名同文」为观察，二者分歧场景未见样
//!   本；
//! - FieldInfo 循环之后的 ALPC 环（第九轮闭合：ALPC/LELP/ETM 体与
//!   FeatureIDSet 体，`annotate_props`/`feature_id_set` 模块）、short
//!   +0x1bc、FeatureIDSet 槽、选择集 ID 数组、图层扩展段（EditTemplate
//!   宿主）与更深的版本门字段已按本轮字段序接入：未闭合槽位为成功停止
//!   （样本停止点 = LELP ⑯ ITextSymbol 槽的 TextSymbol 新对象，键 61，
//!   游标停在其体起点）。样本 0xafe..0xb8e 逐字节吻合；
//! - LELP ⑰ BOLP 族与 ⑱ 引擎体已闭合（annotate_props 第十轮）；后继段
//!   ㉖ ISymbol/㉘ Envelope/㉙ UID/㊴ DEP 完整体/㊷ HLEP 槽第十轮接入整体
//!   解析；扩展段格式按样本修正（[尺寸][CLSID][体]，无键）；TimeData 族
//!   槽位 A 轮起接 dep_tail 族读取器（TimeReference/TimeExtent 新对象整
//!   体解析，未知类停止）；LELP ⑯ TextSymbol 体已接线（样本停止点在
//!   TextSymbol 体内 IFontDisp 槽，OLE StdFont 体未闭合）。

pub use crate::layers::hatch_layer_extension::HATCH_LAYER_EXTENSION_CLASS_ID;
pub use crate::layers::layer_extensions::{
    E2_LAYER_EXTENSION_VALUES_CLASS_ID, FEATURE_SERVICE_LAYER_EDIT_EXTENSION_CLASS_ID,
    REPRESENTATION_LAYER_EXTENSION_CLASS_ID,
};
pub use crate::layers::route_layer_extension::ROUTE_LAYER_EXTENSION_CLASS_ID;
pub use crate::layers::time_layer_track_extension::TIME_LAYER_TRACK_EXTENSION_CLASS_ID;
pub use crate::layers::tracking_filter_layer_extension::TRACKING_FILTER_LAYER_EXTENSION_CLASS_ID;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// ISymbol 类槽位（请求 IID `{F3435802-…}`）条目的分类结果。
///
/// 接线轮起为对象层 [`crate::objects::display_symbol::DisplaySymbolSlot10_1`]
/// 的等价重导出：SimpleMarkerSymbol（第七轮）与 SimpleLineSymbol/Fill、
/// MarkerLine/CartographicLine/HashLine（本轮闭合的 DisplayCore 同族）新对
/// 象均解析为对应体变体；未知符号类为 `Unsupported` 变体（分派内部回退到
/// 槽位起点、登记表不保留该键），由宿主映射为各自的停止原因。
pub use crate::objects::display_symbol::DisplaySymbolSlot10_1 as SymbolSlot10_1;

/// 全闭合 ISymbol 类槽位（请求 IID `{F3435802-…}`）条目的分类结果。
///
/// 接线轮起 SimpleRenderer/LegendClass 宿主切换到
/// [`crate::objects::display_symbol::read_symbol_slot_full_10_1`]（第二轮闭
/// 合类递归解析；第一轮闭合类停止语义不变），槽位字段类型随切换重导出。
pub use crate::objects::display_symbol::SymbolSlotFull10_1;

pub use crate::objects::display_color::RGB_COLOR_CLASS_ID;
/// SimpleMarkerSymbol 与 RgbColor 两类标识（CLSID）现由对象层颜色/符号模块
/// 定义（接线轮移入 [`crate::objects::display_color`] 与
/// [`crate::objects::display_symbol`]，消除 objects→layers 依赖倒置）；此处
/// 重导出保持本模块既有引用路径（feature_layer / 测试）稳定，避免双源。
pub use crate::objects::display_symbol::SIMPLE_MARKER_SYMBOL_CLASS_ID;

/// 保留数字格式族原有的公开路径。
pub use crate::objects::number_format::{
    ANGLE_FORMAT_CLASS_ID, AngleFormatBody10_1, CURRENCY_FORMAT_CLASS_ID,
    CUSTOM_NUMBER_FORMAT_CLASS_ID, CurrencyFormatBody10_1, CustomNumberFormatBody10_1,
    FRACTION_FORMAT_CLASS_ID, FractionFormatBody10_1, LATLON_FORMAT_CLASS_ID, LatLonFormatBody10_1,
    NUMERIC_FORMAT_CLASS_ID, NumericFormatBody10_1, PERCENTAGE_FORMAT_CLASS_ID,
    PercentageFormatBody10_1, RATE_FORMAT_CLASS_ID, RateFormatBody10_1, SCIENTIFIC_FORMAT_CLASS_ID,
    ScientificFormatBody10_1, read_angle_format_body_10_1, read_currency_format_body_10_1,
    read_custom_number_format_body_10_1, read_fraction_format_body_10_1,
    read_latlon_format_body_10_1, read_numeric_format_body_10_1, read_percentage_format_body_10_1,
    read_rate_format_body_10_1, read_scientific_format_body_10_1,
};

pub use crate::objects::number_format::NumberFormatSlot10_1;
pub(crate) use crate::objects::number_format::{
    read_number_format_body_for_class_10_1, supports_number_format_class,
};
pub use crate::objects::uid::{UID_CLASS_ID, UidBody10_1, UnkeyedUidBody10_1, read_uid_body_10_1};

mod field_info;
mod legend;
mod model;
mod renderer;
mod successor;

pub use field_info::*;
pub use legend::*;
pub use model::*;
pub use renderer::*;
pub use successor::read_feature_layer_successor_10_1;

/// 把游标回退到入口窗口内的绝对偏移（Reader 无随机定位原语，用入口克隆
/// 前向读取实现；目标必在已读范围内）。
fn reposition_to<'a>(origin: &Reader<'a>, target: usize) -> Reader<'a> {
    let mut positioned = origin.clone();
    positioned
        .read_bytes(target - origin.position())
        .expect("回退目标在停止前的已读位置，必在窗口内");
    positioned
}

/// 读取 int16 并按原生有符号比较校验版本上限；负值位模式一并拒绝
/// （负值版本无业务意义，较原生更严，与 feature_layer 的版本处理一致）。
fn read_version_short(
    trial: &mut Reader<'_>,
    max: i16,
    what: &str,
    entry_offset: usize,
) -> io::Result<u16> {
    let version = trial.read_u16_le()?;
    let signed = version as i16;
    if signed > max || signed < 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "{what} 对象体 offset 0x{entry_offset:x}: 版本 {version} 超出 \
                 {what}::Load 接受范围（有符号比较 >{max} 拒绝；负值位模式一并拒绝）"
            ),
        ));
    }
    Ok(version)
}

pub(super) const TRANSPARENCY_DISPLAY_FILTER_CLASS_ID: [u8; 16] = [
    0x65, 0x4a, 0x75, 0xad, 0xb4, 0x13, 0xd3, 0x11, 0xb8, 0x9d, 0x00, 0x60, 0x08, 0x02, 0xe6, 0x03,
];
pub(super) fn read_transparency_display_filter_10_1(
    reader: &mut Reader<'_>,
    key: u32,
) -> io::Result<DisplayFilterSlot10_1> {
    let version = reader.read_u16_le()?;
    let filter_short = reader.read_u16_le()?;
    let base_version = reader.read_u16_le()?;
    if version > 1 || base_version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "不支持的透明度过滤器版本",
        ));
    }
    Ok(DisplayFilterSlot10_1::Transparency {
        key,
        version,
        filter_short,
        base_version,
        base_values: [reader.read_u32_le()?, reader.read_u32_le()?],
    })
}
