use super::*;

/// 两个具体类共享的读取入口类别；由调用者核对对象头 CLSID 后选择。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleLineKind10_1 {
    ScaleLine,
    SteppedScaleLine,
}

/// 已消费的字段；未定名标量以原始小端字节保留，顺序与原生流一致。
#[derive(Debug, Clone, PartialEq)]
pub enum ScaleLineField10_1 {
    Raw { name: &'static str, bytes: Vec<u8> },
    Text { name: &'static str, value: String },
    TextSymbol(SlotEntry10_1<TextSymbolBody10_1>),
    NumberFormat(SlotEntry10_1<NumericFormatBody10_1>),
    OtherNumberFormat(Box<NumberFormatSlot10_1>),
    LineSymbol(SymbolSlotFull10_1),
}

/// 未闭合对象槽：整个槽及其新增登记均回滚，偏移指向槽头。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleLineStop10_1 {
    Object {
        slot: &'static str,
        offset: usize,
        class_id: [u8; 16],
        key: u32,
    },
    Symbol {
        slot: &'static str,
        offset: usize,
        reason: SymbolStop10_1,
    },
}

/// 已确认的比例尺线对象体；`stop == None` 才表示完整消费。
#[derive(Debug, Clone, PartialEq)]
pub struct ScaleLineBody10_1<K = u32> {
    /// 普通对象头键；布局扩展无键。
    pub key: K,
    pub kind: ScaleLineKind10_1,
    pub version: u16,
    pub base_version: u16,
    pub common: MapSurroundCommonPrefix10_1,
    pub fields: Vec<ScaleLineField10_1>,
    pub stop: Option<ScaleLineStop10_1>,
    pub remaining_bytes: usize,
}

/// Map.dll 的 IScaleMarks 持久化标量。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaleMarkProperties10_1 {
    pub division_mark_height: f64,
    pub subdivision_mark_height: f64,
    pub mark_position: i32,
    pub mark_frequency: i32,
}

// 基类 v4 起优先使用非零覆盖值。原生只在恰等于零时回退。
pub(super) fn scale_bar_division(
    version: u16,
    base: f64,
    override_value: Option<f64>,
) -> Option<f64> {
    if (version as i16) < 4 {
        return Some(base);
    }
    let value = override_value?;
    Some(if value == 0.0 { base } else { value })
}

impl<K> ScalebarSubclassBody10_1<K> {
    /// 当前持久化字段对应的 IScaleBar.Division。
    pub fn division(&self) -> Option<f64> {
        scale_bar_division(self.base_version, self.base_double_a, self.tail_double)
    }

    /// 派生中段保存的 IScaleBar.BarHeight。
    pub fn bar_height(&self) -> Option<f64> {
        self.mid_double
    }

    /// 基类 v5 起保存的自定义锚点偏移开关。
    pub fn uses_custom_anchor_offset(&self) -> Option<bool> {
        self.tail_short_a.map(|value| value != 0)
    }

    /// 基类 v6 写出的 IScaleBar2.UseFractionCharacters。
    pub fn use_fraction_characters(&self) -> Option<bool> {
        self.tail_short_b.map(|value| value != 0)
    }

    /// 两个刻度符号及其后继标量读完后可用。
    pub fn scale_mark_properties(&self) -> Option<ScaleMarkProperties10_1> {
        let [division_mark_height, subdivision_mark_height] = self.tail_doubles?;
        let [mark_position, mark_frequency] = self.tail_ints?;
        Some(ScaleMarkProperties10_1 {
            division_mark_height,
            subdivision_mark_height,
            mark_position,
            mark_frequency,
        })
    }
}

impl<K> ScaleLineBody10_1<K> {
    pub(super) fn raw_field<const N: usize>(&self, key: &str) -> Option<[u8; N]> {
        self.fields.iter().find_map(|field| match field {
            ScaleLineField10_1::Raw { name, bytes } if *name == key => {
                bytes.as_slice().try_into().ok()
            }
            _ => None,
        })
    }

    /// 当前持久化字段对应的 IScaleBar.Division。
    pub fn division(&self) -> Option<f64> {
        scale_bar_division(
            self.base_version,
            f64::from_le_bytes(self.raw_field("base_double_a")?),
            self.raw_field("base_tail_double").map(f64::from_le_bytes),
        )
    }

    /// 基类 v5 起保存的自定义锚点偏移开关。
    pub fn uses_custom_anchor_offset(&self) -> Option<bool> {
        Some(u16::from_le_bytes(self.raw_field("base_tail_short_a")?) != 0)
    }

    /// 基类 v6 写出的 IScaleBar2.UseFractionCharacters。
    pub fn use_fraction_characters(&self) -> Option<bool> {
        Some(u16::from_le_bytes(self.raw_field("base_tail_short_b")?) != 0)
    }

    /// 两个刻度符号及其后继标量读完后可用。
    pub fn scale_mark_properties(&self) -> Option<ScaleMarkProperties10_1> {
        let mark_frequency = match i16::from_le_bytes(self.raw_field("tail_version")?) {
            ..=1 => {
                let flag = u16::from_le_bytes(self.raw_field("tail_legacy_flag")?);
                if flag == 0 { 0 } else { 5 }
            }
            2 => i32::from_le_bytes(self.raw_field("tail_int_b")?),
            _ => return None,
        };
        Some(ScaleMarkProperties10_1 {
            division_mark_height: f64::from_le_bytes(self.raw_field("tail_double_a")?),
            subdivision_mark_height: f64::from_le_bytes(self.raw_field("tail_double_b")?),
            mark_position: i32::from_le_bytes(self.raw_field("tail_int_a")?),
            mark_frequency,
        })
    }

    /// SteppedScaleLine 在共享刻度尾段后保存的 IScaleBar.BarHeight。
    pub fn stepped_bar_height(&self) -> Option<f64> {
        Some(f64::from_le_bytes(self.raw_field("stepped_double")?))
    }
}

fn scale_line_object<T>(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
    slot: &'static str,
    body_reader: impl FnOnce(&mut Reader<'_>, &mut RefTable10_1, [u8; 16], u32) -> io::Result<Option<T>>,
) -> io::Result<Result<SlotEntry10_1<T>, ScaleLineStop10_1>> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let entry = read_object_entry_10_1(&mut trial, &mut staged)?;
    let result = match entry {
        ObjectEntry10_1::Null => SlotEntry10_1::Null,
        ObjectEntry10_1::BackReference { class_id, key } => {
            SlotEntry10_1::BackReference { class_id, key }
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            let Some(body) = body_reader(&mut trial, &mut staged, class_id, key)? else {
                return Ok(Err(ScaleLineStop10_1::Object {
                    slot,
                    offset: reader.position(),
                    class_id,
                    key,
                }));
            };
            SlotEntry10_1::Body(Box::new(body))
        }
    };
    *reader = trial;
    *table = staged;
    Ok(Ok(result))
}

fn scale_line_symbol(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
    max_bytes: usize,
    slot: &'static str,
) -> io::Result<Result<SymbolSlotFull10_1, ScaleLineStop10_1>> {
    use crate::objects::display_symbol::{
        CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID, HASH_LINE_SYMBOL_CLASS_ID, MARKER_LINE_SYMBOL_CLASS_ID,
        MULTI_LAYER_LINE_SYMBOL_CLASS_ID, PICTURE_LINE_SYMBOL_CLASS_ID,
        SIMPLE_LINE_SYMBOL_CLASS_ID,
    };
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let mut probe = trial.clone();
    let mut probe_table = staged.clone();
    if let ObjectEntry10_1::NewObject { class_id, key } =
        read_object_entry_10_1(&mut probe, &mut probe_table)?
    {
        if ![
            SIMPLE_LINE_SYMBOL_CLASS_ID,
            MARKER_LINE_SYMBOL_CLASS_ID,
            CARTOGRAPHIC_LINE_SYMBOL_CLASS_ID,
            HASH_LINE_SYMBOL_CLASS_ID,
            MULTI_LAYER_LINE_SYMBOL_CLASS_ID,
            PICTURE_LINE_SYMBOL_CLASS_ID,
        ]
        .contains(&class_id)
        {
            return Ok(Err(ScaleLineStop10_1::Object {
                slot,
                offset: reader.position(),
                class_id,
                key,
            }));
        }
    }
    let symbol =
        read_symbol_slot_full_10_1(&mut trial, max_bytes, &mut staged, MAX_SYMBOL_NESTING_DEPTH)?;
    if let Some(reason) = slot_full_stop_10_1(&symbol, DisplaySlotKind10_1::Symbol) {
        return Ok(Err(ScaleLineStop10_1::Symbol {
            slot,
            offset: reader.position(),
            reason,
        }));
    }
    *reader = trial;
    *table = staged;
    Ok(Ok(symbol))
}

/// 读取 ScaleLine 或 SteppedScaleLine 的对象体；对象头须由调用者读取。
///
/// 依据 Map.dll 10.1 的 `0x794537f0` / `0x794682d0`，证据及旧版分支见
/// `docs/mxd-terra-nextpass-scale.md`。错误回滚整个调用；遇到未知或未完成的
/// 嵌套体时返回停止原因，回滚整个对应槽，之前完整字段和登记保留。
pub fn read_scale_line_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    kind: ScaleLineKind10_1,
) -> io::Result<ScaleLineBody10_1> {
    read_scale_line_body(reader, max_bytes, table, key, kind)
}

pub(in crate::maps) fn read_scale_line_body<K>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: K,
    kind: ScaleLineKind10_1,
) -> io::Result<ScaleLineBody10_1<K>> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let version = read_scale_version(&mut trial, 1, "ScaleLine")?;
    let base_version = read_scale_version(&mut trial, 6, "ScaleLine 基类")?;
    let common = read_map_surround_common_prefix_10_1(&mut trial, max_bytes, &mut staged)?;
    let mut fields = Vec::new();
    let mut stop = None;
    // 闭包在首次未闭合槽停止；外层统一提交已完成前缀。
    (|| -> io::Result<()> {
        macro_rules! raw {
            ($name:expr, $len:expr) => {
                fields.push(ScaleLineField10_1::Raw {
                    name: $name,
                    bytes: trial.read_bytes($len)?.to_vec(),
                })
            };
        }
        macro_rules! object {
            ($result:expr, $variant:ident) => {
                match $result? {
                    Ok(value) => fields.push(ScaleLineField10_1::$variant(value)),
                    Err(reason) => {
                        stop = Some(reason);
                        return Ok(());
                    }
                }
            };
        }
        raw!("base_double_a", 8);
        raw!("base_shorts", 6);
        raw!("base_int_a", 4);
        fields.push(ScaleLineField10_1::Text {
            name: "base_string",
            value: read_string_10_1(&mut trial, max_bytes)?,
        });
        raw!("base_int_b", 4);
        raw!("base_double_b", 8);
        object!(
            scale_line_object(
                &mut trial,
                &mut staged,
                "label_symbol",
                |r, t, class_id, _| {
                    if class_id != TEXT_SYMBOL_CLASS_ID {
                        return Ok(None);
                    }
                    let body = read_text_symbol_body_10_1(r, max_bytes, t)?;
                    Ok(body.stop.is_none().then_some(body))
                }
            ),
            TextSymbol
        );
        raw!("base_int_c", 4);
        if base_version < 2 {
            raw!("base_legacy_discard", 4);
        }
        raw!("base_int_d", 4);
        raw!("base_double_c", 8);
        object!(
            scale_line_object(
                &mut trial,
                &mut staged,
                "second_symbol",
                |r, t, class_id, _| {
                    if class_id != TEXT_SYMBOL_CLASS_ID {
                        return Ok(None);
                    }
                    let body = read_text_symbol_body_10_1(r, max_bytes, t)?;
                    Ok(body.stop.is_none().then_some(body))
                }
            ),
            TextSymbol
        );
        if base_version >= 2 {
            let slot = scale_line_object(
                &mut trial,
                &mut staged,
                "number_format",
                |r, t, class_id, key| {
                    read_number_format_body_for_class_10_1(r, max_bytes, t, class_id, key)
                },
            )?;
            fields.push(match slot {
                Ok(SlotEntry10_1::Null) => ScaleLineField10_1::NumberFormat(SlotEntry10_1::Null),
                Ok(SlotEntry10_1::BackReference { class_id, key }) => {
                    ScaleLineField10_1::NumberFormat(SlotEntry10_1::BackReference { class_id, key })
                }
                Ok(SlotEntry10_1::Body(body)) => match *body {
                    NumberFormatSlot10_1::NumericFormat(body) => {
                        ScaleLineField10_1::NumberFormat(SlotEntry10_1::Body(body))
                    }
                    _ => ScaleLineField10_1::OtherNumberFormat(body),
                },
                Ok(SlotEntry10_1::Unsupported { .. }) => unreachable!("未支持槽由 Err 表示"),
                Err(reason) => {
                    stop = Some(reason);
                    return Ok(());
                }
            });
        }
        if base_version >= 3 {
            raw!("base_tail_int", 4);
        }
        if base_version >= 4 {
            raw!("base_tail_double", 8);
        }
        if base_version >= 5 {
            raw!("base_tail_short_a", 2);
        }
        if base_version >= 6 {
            raw!("base_tail_short_b", 2);
        }
        let mid = read_scale_version(&mut trial, 1, "ScaleLineImpl")?;
        fields.push(ScaleLineField10_1::Raw {
            name: "line_version",
            bytes: mid.to_le_bytes().to_vec(),
        });
        object!(
            scale_line_symbol(&mut trial, &mut staged, max_bytes, "line_symbol"),
            LineSymbol
        );
        let tail = read_scale_version(&mut trial, 2, "ScaleLine 尾段")?;
        fields.push(ScaleLineField10_1::Raw {
            name: "tail_version",
            bytes: tail.to_le_bytes().to_vec(),
        });
        if tail < 2 {
            raw!("tail_legacy_flag", 2);
        }
        object!(
            scale_line_symbol(&mut trial, &mut staged, max_bytes, "tail_symbol_a"),
            LineSymbol
        );
        object!(
            scale_line_symbol(&mut trial, &mut staged, max_bytes, "tail_symbol_b"),
            LineSymbol
        );
        raw!("tail_double_a", 8);
        raw!("tail_double_b", 8);
        raw!("tail_int_a", 4);
        if tail >= 2 {
            raw!("tail_int_b", 4);
        }
        if kind == ScaleLineKind10_1::SteppedScaleLine {
            // IScaleBar.BarHeight，保留对外字段名及原始位模式。
            raw!("stepped_double", 8);
        }
        Ok(())
    })()?;
    let remaining_bytes = trial.remaining();
    *reader = trial;
    *table = staged;
    Ok(ScaleLineBody10_1 {
        key,
        kind,
        version: version as u16,
        base_version: base_version as u16,
        common,
        fields,
        stop,
        remaining_bytes,
    })
}

/// ScaleLine 专用入口。
pub fn read_scale_line_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<ScaleLineBody10_1> {
    read_scale_line_body_10_1(reader, max_bytes, table, key, ScaleLineKind10_1::ScaleLine)
}

/// SteppedScaleLine 专用入口。
pub fn read_stepped_scale_line_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<ScaleLineBody10_1> {
    read_scale_line_body_10_1(
        reader,
        max_bytes,
        table,
        key,
        ScaleLineKind10_1::SteppedScaleLine,
    )
}
