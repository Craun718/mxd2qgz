//! ArcMap 10.1 图例前缀及条目读取。

use super::*;

/// Legend（图例）类标识（CLSID）的 16 字节内存序。
///
/// GUID 字符串形式为 `{7A3F91E4-B9E3-11D1-8756-0000F8751720}`。证据：
/// esri.clsid.xml 声明 Map.dll；Map.dll GetClassID `0x793d1330` 写出
/// （`DAT_79485118`）。样本中无实例，无字节佐证。
pub const LEGEND_CLASS_ID: [u8; 16] = [
    0xe4, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20,
];

/// LegendFormat 类标识（CLSID）的 16 字节内存序，供诊断对照。
///
/// GUID 字符串形式为 `{7A3F91E5-B9E3-11D1-8756-0000F8751720}`（esri.clsid
/// 声明 Map.dll；Load `0x793e0c50` 及字段序见
/// `docs/arcmap-10.1-legend-family.md`）。
pub const LEGEND_FORMAT_CLASS_ID: [u8; 16] = [
    0xe5, 0x91, 0x3f, 0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20,
];

/// 共同前缀与书签循环条目的最小字节数（16 字节空标记；回引/新对象头 20 字节）。
const MIN_ENTRY_BYTES: usize = 16;

/// Legend 第 3 字段（请求 IID `{52AA5BC1-…}` ILegendFormat）的分类结果。
///
/// C 轮接线起新对象命中 LegendFormat 类时整体消费其闭合体
/// （`map_surround_family` 模块；体内停止经
/// [`LegendStop10_1::LegendFormatBodyIncomplete`] 透传），其余实现类维持
/// 停止点语义。
#[derive(Debug, Clone, PartialEq)]
pub enum LegendFormatEntry10_1 {
    /// 16 字节全零类标识：空引用标记。
    Null,
    /// 键已在本会话登记：20 字节回引条目，其后没有对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 LegendFormat 对象：已读取其闭合体（C 轮接线；IPS 虚表/9 段字段
    /// 序证据见 docs/arcmap-10.1-legend-family.md）。
    Body(Box<LegendFormatBody10_1>),
}

/// Legend 条目循环内一个对象条目（请求 IID `{52AA5BC0-…}` ILegendItem）的
/// 分类结果（接线轮起 HorizontalLegendItem 体闭合接入分派；C 轮接线起
/// HorizontalBar/Nested/Vertical 三类接入）。
#[derive(Debug, Clone, PartialEq)]
pub enum LegendItemSlot10_1 {
    /// 16 字节全零类标识：空引用标记。
    Null,
    /// 键已在本会话登记：20 字节回引条目，其后没有对象体。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 HorizontalLegendItem 对象（类标识经
    /// [`HORIZONTAL_LEGEND_ITEM_CLASS_ID`] 校验）：已读取其闭合体（Renderers
    /// 包装 + LayerLib BaseLegendItem 字段序；体内停止经
    /// [`LegendStop10_1::LegendItemBodyIncomplete`] 上抛）。
    HorizontalLegendItem(Box<HorizontalLegendItemBody10_1>),
    /// 新 HorizontalBarLegendItem 对象（C 轮接线；流内布局 = BaseLegendItem
    /// 字段序 + 尾段）。
    HorizontalBarLegendItem(Box<HorizontalBarLegendItemBody10_1>),
    /// 新 NestedLegendItem 对象（C 轮接线；BaseLegendItem 字段序 + 尾段）。
    NestedLegendItem(Box<NestedLegendItemBody10_1>),
    /// 新 VerticalLegendItem 对象（C 轮接线；与 HorizontalLegendItem 逐字节
    /// 同序，区别仅在对象头类身份）。
    VerticalLegendItem(Box<VerticalLegendItemBody10_1>),
}

/// Legend 条目循环中一个已消费的对象条目（含触发停止的新对象头）。
#[derive(Debug, Clone, PartialEq)]
pub struct LegendItemEntry10_1 {
    /// 条目头起点偏移（相对传入 Reader 的底层字节）。
    pub offset: usize,
    /// 条目分类；未知 LegendItem 实现类的新对象不出现在本枚举（触发停止）。
    pub entry: LegendItemSlot10_1,
}

/// Legend 版本 ≥5 尾组的 4 个原样标量（`this−0x9c..−0x94`）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LegendTailGroup10_1 {
    /// FixedFrame、AutoColumns、AutoFit 的 int16 原样位模式。
    pub shorts: [u16; 3],
    /// MinFontSize（<5 时原生写默认 4.0，不读流）。
    pub value: f64,
}

/// Legend 前缀读取的停止原因（非错误：已消费内容有效，其后保留为剩余）。
#[derive(Debug, Clone, PartialEq)]
pub enum LegendStop10_1 {
    /// ILegendFormat 槽位为新对象：类体无读取器，已消费 20 字节对象头，
    /// 游标停在头之后。
    LegendFormatBody {
        /// 对象头起点偏移。
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    /// ILegendItem 条目为新对象且类标识非 HorizontalLegendItem：实现类体无
    /// 读取器，已消费该条目 20 字节对象头，游标停在头之后。
    LegendItemBody {
        /// 条目序号（0 起，含触发停止的条目）。
        index: usize,
        /// 条目对象头起点偏移。
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    /// 接线轮新增：ILegendItem 条目为 HorizontalLegendItem 且其体内出现停
    /// 止（原因透传）。游标停在其内层停止点；该条目对象键已登记，条目以
    /// 部分消费状态记录。
    LegendItemBodyIncomplete {
        /// 条目序号（0 起）。
        index: usize,
        /// HorizontalLegendItem 体内的停止原因。
        reason: HorizontalLegendItemStop10_1,
    },
    /// NestedLegendItem 的装饰符号未读完。
    LegendItemSymbol {
        index: usize,
        reason: crate::objects::display_symbol::SymbolStop10_1,
    },
    /// C 轮接线新增：ILegendFormat 槽为 LegendFormat 新对象且其体内出现
    /// 停止（原因透传）。游标停在其内层停止点。
    LegendFormatBodyIncomplete {
        /// LegendFormat 体内的停止原因。
        reason: FamilyStop10_1,
    },
    /// 版本门尾段读毕（Load `0x793da250` 自然返回点）。
    Completed,
}

impl LegendStop10_1 {
    /// 停止原因的固定说明（供诊断直接输出）。
    pub fn describe(self) -> String {
        match self {
            Self::LegendFormatBody {
                offset,
                class_id,
                key,
            } => format!(
                "Legend 的 ILegendFormat 槽位（offset 0x{offset:x}）为新对象（类 {}，键 \
                 {key}）：该类无闭合读取器，停止并保留剩余",
                class_id_hex(&class_id)
            ),
            Self::LegendFormatBodyIncomplete { reason } => format!(
                "Legend 的 ILegendFormat 槽位（LegendFormat 体）在停止点停止：{reason:?}；\
                 游标停在内层停止点，其后字段不可达"
            ),
            Self::LegendItemBody {
                index,
                offset,
                class_id,
                key,
            } => format!(
                "Legend 条目 {index}（offset 0x{offset:x}）为新对象（类 {}，键 {key}）：\
                 ILegendItem 实现类体未闭合，停止并保留剩余",
                class_id_hex(&class_id)
            ),
            Self::LegendItemSymbol { index, reason } => {
                format!("图例项 {index} 的符号未读完：{reason:?}")
            }
            Self::LegendItemBodyIncomplete { index, reason } => format!(
                "Legend 条目 {index}（HorizontalLegendItem）体在停止点停止：{reason:?}；\
                 游标停在内层停止点，其后条目不可达"
            ),
            Self::Completed => {
                "Legend 已确认前缀读毕（版本门尾段之后为该对象体自然终点)".to_string()
            }
        }
    }
}

/// Legend 对象体已确认前缀（Load `0x793da250`，至版本门尾段止）。
#[derive(Debug, Clone, PartialEq)]
pub struct LegendPrefix10_1 {
    /// 原始版本位模式，读取时按有符号值判断。
    pub version: u16,
    /// MapSurround 族共同前缀（第 2 字段起）。
    pub common: MapSurroundCommonPrefix10_1,
    /// ILegendFormat 槽位条目（第 3 字段；到达即有值）。
    pub legend_format: LegendFormatEntry10_1,
    /// 标题候选字符串（第 4 字段，`this−0xf8`）。
    pub title: String,
    /// 版本 ==1 的两个 double 原样位模式（读后丢弃的旧版遗留段；写侧无
    /// 对应写出，仅旧文档出现）。
    pub legacy_doubles: Option<[f64; 2]>,
    /// AutoAdd、AutoReorder、AutoVisibility 的 int16 原样位模式（第 6 字段）。
    pub shorts: [u16; 3],
    /// 第 7 字段 int16 原样位模式；10.1 Load 不使用该值，Save 恒写 `0xFFFF`。
    pub selection_short: u16,
    /// 条目循环的 int32 计数原始值。非正值不读取条目。
    pub item_count: i32,
    /// 已消费的条目（按流内顺序；末位可能是触发停止的新对象头）。
    pub items: Vec<LegendItemEntry10_1>,
    /// 版本 ≥3 的流向内部标志原样位模式（`this−0xe8`）；FlowRight getter 取反。
    pub tail_short_1: Option<u16>,
    /// 版本 ≥4 的 ScaleSymbols int16 原样位模式（`this−0xe6`）。
    pub tail_short_2: Option<u16>,
    /// 版本 ≥5 的尾组（int16 ×3 + double）；<5 时原生写默认值不读流。
    pub tail_group: Option<LegendTailGroup10_1>,
    /// 停止原因。
    pub stop: LegendStop10_1,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}

/// 从对象头之后的位置读取 Legend 对象体的已确认前缀，失败时不推进游标、
/// 不修改共享登记表；停止点为成功返回（已消费部分 + 剩余字节 + 原因）。
///
/// 起点约定：调用者已读取对象头并比对 [`LEGEND_CLASS_ID`]。字段序与停止
/// 规则见模块文档（Load `0x793da250`）：ILegendFormat 槽与 ILegendItem 条目
/// 的新对象体无读取器，消费 20 字节对象头后停止；版本门尾段读毕为
/// [`LegendStop10_1::Completed`]。`max_bytes` 约束两个字符串与条目计数
/// 预检（计数 × 16 最小条目字节数）。
pub fn read_legend_prefix_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<LegendPrefix10_1> {
    let start = reader.position();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("Legend 对象体 offset 0x{start:x}: {reason}"),
        )
    };
    let mut trial = reader.clone();
    let mut trial_table = table.clone();

    let version = trial.read_u16_le()? as i16;
    if version > 5 {
        return Err(invalid(format!("不支持的版本 {version}")));
    }

    // 2. MapSurround 族共同前缀（含 IMap 槽新对象的Unsupported 转发）。
    let common = read_map_surround_common_prefix_10_1(&mut trial, max_bytes, &mut trial_table)?;

    // 3. LoadObject(ILegendFormat {52AA5BC1-…})：空标记/回引消费后继续。
    //    C 轮接线：新对象命中 LegendFormat 类时经 map_surround_family 读取
    //    器整体消费其闭合体（体内停止透传）；其余实现类维持既有停止语义
    //    （消费 20 字节对象头后停止）。
    let format_offset = trial.position();
    let legend_format;
    let mut stop = match read_object_entry_10_1(&mut trial, &mut trial_table)? {
        ObjectEntry10_1::Null => {
            legend_format = LegendFormatEntry10_1::Null;
            None
        }
        ObjectEntry10_1::BackReference { class_id, key } => {
            let registered = trial_table.registered_class(key);
            if registered.is_some_and(|class| class != FAMILY_LEGEND_FORMAT_CLASS_ID) {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "Legend 格式槽 offset 0x{format_offset:x}: 回引键 {key} 的登记类不受支持"
                    ),
                ));
            }
            legend_format = LegendFormatEntry10_1::BackReference {
                class_id: registered.unwrap_or(class_id),
                key,
            };
            None
        }
        ObjectEntry10_1::NewObject { class_id, key }
            if class_id == FAMILY_LEGEND_FORMAT_CLASS_ID =>
        {
            let body = read_legend_format_body_10_1(&mut trial, max_bytes, &mut trial_table, key)?;
            let stop_reason = body
                .stop
                .clone()
                .map(|reason| LegendStop10_1::LegendFormatBodyIncomplete { reason });
            legend_format = LegendFormatEntry10_1::Body(Box::new(body));
            stop_reason
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            legend_format = LegendFormatEntry10_1::Null;
            Some(LegendStop10_1::LegendFormatBody {
                offset: format_offset,
                class_id,
                key,
            })
        }
    };

    let mut title = String::new();
    let mut legacy_doubles = None;
    let mut shorts = [0_u16; 3];
    let mut selection_short = 0;
    let mut item_count = 0;
    let mut items = Vec::new();
    let mut tail_short_1 = None;
    let mut tail_short_2 = None;
    let mut tail_group = None;

    if stop.is_none() {
        // 4. 标题候选字符串（this−0xf8）。
        title = read_string_10_1(&mut trial, max_bytes)?;

        // 5. 版本 ==1：double ×2（读后丢弃的旧版遗留段，原样保留）。
        if version == 1 {
            let mut pair = [0_f64; 2];
            for slot in &mut pair {
                *slot = trial.read_f64_le()?;
            }
            legacy_doubles = Some(pair);
        }

        // 6/7. int16 ×3 + 保留位模式的 int16（原生读后不用，写侧恒写 0xFFFF）。
        for slot in &mut shorts {
            *slot = trial.read_u16_le()?;
        }
        selection_short = trial.read_u16_le()?;
    }

    if stop.is_none() {
        // 8. int32 条目计数 + 循环 LoadObject(ILegendItem {52AA5BC0-…})。
        let count_offset = trial.position();
        let count = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
        item_count = count;
        // 原生在计数非正时直接进入版本化尾段。
        let count_usize = usize::try_from(count.max(0)).expect("计数已确认为非负");
        let min_total = count_usize
            .checked_mul(MIN_ENTRY_BYTES)
            .ok_or_else(|| invalid("条目计数 × 最小条目字节数溢出".to_string()))?;
        if min_total > max_bytes {
            return Err(invalid(format!(
                "条目计数 offset 0x{count_offset:x}: 声明计数 {count} × 最小条目字节数 \
                 {MIN_ENTRY_BYTES} 超过资源限额 {max_bytes}，在条目读取之前拒绝"
            )));
        }
        for index in 0..count_usize {
            let offset = trial.position();
            let raw = read_object_entry_10_1(&mut trial, &mut trial_table)?;
            let entry = match raw {
                ObjectEntry10_1::Null => LegendItemSlot10_1::Null,
                ObjectEntry10_1::BackReference { class_id, key } => {
                    let registered = trial_table.registered_class(key);
                    if registered.is_some_and(|class| {
                        !matches!(
                            class,
                            HORIZONTAL_LEGEND_ITEM_CLASS_ID
                                | HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID
                                | NESTED_LEGEND_ITEM_CLASS_ID
                                | VERTICAL_LEGEND_ITEM_CLASS_ID
                        )
                    }) {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!(
                                "Legend 条目槽 offset 0x{offset:x}: 回引键 {key} 的登记类不受支持"
                            ),
                        ));
                    }
                    LegendItemSlot10_1::BackReference {
                        class_id: registered.unwrap_or(class_id),
                        key,
                    }
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == HORIZONTAL_LEGEND_ITEM_CLASS_ID =>
                {
                    // 接线：HorizontalLegendItem 体闭合（Renderers + LayerLib
                    // BaseLegendItem 字段序），整体消费；体内停止透传。
                    let body = read_horizontal_legend_item_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut trial_table,
                        key,
                    )?;
                    if let Some(reason) = body.stop.clone() {
                        stop = Some(LegendStop10_1::LegendItemBodyIncomplete { index, reason });
                    }
                    LegendItemSlot10_1::HorizontalLegendItem(Box::new(body))
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID =>
                {
                    // C 轮接线：HorizontalBarLegendItem 体闭合（BaseLegendItem
                    // 字段序 + int32/double ×2 尾段），整体消费；体内停止透传。
                    let body = read_horizontal_bar_legend_item_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut trial_table,
                        key,
                    )?;
                    if let Some(reason) = body.base.stop.clone() {
                        stop = Some(LegendStop10_1::LegendItemBodyIncomplete { index, reason });
                    }
                    LegendItemSlot10_1::HorizontalBarLegendItem(Box::new(body))
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == NESTED_LEGEND_ITEM_CLASS_ID =>
                {
                    // C 轮接线：NestedLegendItem 体闭合（BaseLegendItem 字段序
                    // + 尾段），整体消费；体内停止透传。
                    let body = read_nested_legend_item_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut trial_table,
                        key,
                    )?;
                    if let Some(reason) = body.base.stop.clone() {
                        stop = Some(LegendStop10_1::LegendItemBodyIncomplete { index, reason });
                    } else if let Some(reason) = body.symbol_stop {
                        stop = Some(LegendStop10_1::LegendItemSymbol { index, reason });
                    }
                    LegendItemSlot10_1::NestedLegendItem(Box::new(body))
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == VERTICAL_LEGEND_ITEM_CLASS_ID =>
                {
                    // C 轮接线：VerticalLegendItem 体闭合（与 HorizontalLegendItem
                    // 逐字节同序），整体消费；体内停止透传。
                    let body = read_vertical_legend_item_body_10_1(
                        &mut trial,
                        max_bytes,
                        &mut trial_table,
                        key,
                    )?;
                    if let Some(reason) = body.base.stop.clone() {
                        stop = Some(LegendStop10_1::LegendItemBodyIncomplete { index, reason });
                    }
                    LegendItemSlot10_1::VerticalLegendItem(Box::new(body))
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    // 其余 LegendItem 实现类体无读取器：已消费 20 字节对象头，
                    // 游标停在头之后（键已按「登记先于持久化」登记）。
                    stop = Some(LegendStop10_1::LegendItemBody {
                        index,
                        offset,
                        class_id,
                        key,
                    });
                    LegendItemSlot10_1::Null
                }
            };
            items.push(LegendItemEntry10_1 { offset, entry });
            if stop.is_some() {
                break;
            }
        }
    }

    if stop.is_none() {
        // 9. 版本 ≥3：int16（this−0xe8）。
        if version >= 3 {
            tail_short_1 = Some(trial.read_u16_le()?);
        }
        // 10. 版本 ≥4：int16（this−0xe6）。
        if version >= 4 {
            tail_short_2 = Some(trial.read_u16_le()?);
        }
        // 11. 版本 ≥5：int16 ×3 + double（<5 时原生写默认 4.0，不读流）。
        if version >= 5 {
            let mut group = LegendTailGroup10_1 {
                shorts: [0; 3],
                value: 0.0,
            };
            for slot in &mut group.shorts {
                *slot = trial.read_u16_le()?;
            }
            group.value = trial.read_f64_le()?;
            tail_group = Some(group);
        }
    }

    let stop = stop.unwrap_or(LegendStop10_1::Completed);
    let result = LegendPrefix10_1 {
        version: version as u16,
        common,
        legend_format,
        title,
        legacy_doubles,
        shorts,
        selection_short,
        item_count,
        items,
        tail_short_1,
        tail_short_2,
        tail_group,
        stop,
        remaining_bytes: trial.remaining(),
    };
    *reader = trial;
    *table = trial_table;
    Ok(result)
}
