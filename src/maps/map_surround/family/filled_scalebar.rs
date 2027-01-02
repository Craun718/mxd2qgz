use super::*;

/// 比例尺子类种类（流内布局仅中段填充符号个数不同：SingleDivision 1 个，
/// 其余 2 个；对象头 CLSID 由调用者比对对应常量区分）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScalebarSubclassKind10_1 {
    /// HollowScaleBar `{6589F143}`。
    Hollow,
    /// SingleDivisionScaleBar `{6589F146}`。
    SingleDivision,
    /// AlternatingScaleBar `{6589F147}`。
    Alternating,
    /// DoubleAlternatingScaleBar `{6589F148}`。
    DoubleAlternating,
}

impl ScalebarSubclassKind10_1 {
    /// 中段 IFillSymbol 槽个数（Hollow/Alt/DblAlt 共享 Load 读 2 个，
    /// SingleDivision 读 1 个）。
    pub fn fill_slot_count(self) -> usize {
        match self {
            Self::SingleDivision => 1,
            Self::Hollow | Self::Alternating | Self::DoubleAlternating => 2,
        }
    }
}

fn read_scalebar_symbols(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
    max_bytes: usize,
    count: usize,
    kind: DisplaySlotKind10_1,
    symbols: &mut Vec<SymbolSlotFull10_1>,
) -> io::Result<Option<FamilyStop10_1>> {
    for _ in 0..count {
        let mut trial = reader.clone();
        let mut staged = table.clone();
        let symbol = read_symbol_slot_full_10_1(
            &mut trial,
            max_bytes,
            &mut staged,
            MAX_SYMBOL_NESTING_DEPTH,
        )?;
        if let Some(reason) = slot_full_stop_10_1(&symbol, kind) {
            return Ok(Some(FamilyStop10_1::ScalebarSymbol(reason)));
        }
        symbols.push(symbol);
        *reader = trial;
        *table = staged;
    }
    Ok(None)
}

/// 从对象头之后的位置读取四个比例尺子类（Hollow/SingleDivision/Alternating/
/// DoubleAlternating）的对象体。
///
/// 四类共享同一层级布局：① int16 自身版本（有符号 >1 拒绝；Save 恒写 1）
/// → ② 基类段（Load `0x79451120`）：int16 基类版本（有符号 >6 拒绝；
/// Save 版本表 `DAT_79480d28`=[3,3,3,3,4,6] → 10.1 恒写 6）→ 共同前缀 →
/// double（`−0x17c`）→ int16 ×3（`−0x174/−0x172/−0x170`）→ int32（`−0x16c`）
/// → String（`−0x168`，单位标签）→ int32（`−0x164`）→ double
/// （`−0x15c`）→ ITextSymbol 槽（`−0x154`）→ int32（`−0x150`）→ [基类
/// 版本 <2：int32 读入即丢（10.1 不可达）] int32（`−0x148`）→ double
/// （`−0x144`）→ ITextSymbol 槽（`−0x13c`）→ [≥2] INumberFormat 槽
/// （`−0x14c`）→ [≥3] int32（`−0x138`）→ [≥4] double（`−0xec`）→ [≥5]
/// int16（`−0xbc`）→ [≥6] int16（`−0xba`）→ ③ 中段：int16 中段版本
/// （有符号 >1 拒绝；Save 恒写 1）→ double（+8）→ [`kind`] 个 IFillSymbol
/// 槽（请求 IID `{E6BDAA7E-…}`）→ ④ 尾段：int16 尾段版本（有符号 >2
/// 拒绝；Save 恒写 2 `DAT_79480d10`）→ [<2] int16 标志（10.1 不可达）→
/// ILineSymbol 槽 ×2（`+4/+8`，请求 IID `{E6BDAA7D-…}`）→ double（+0x10）
/// → double（+0x18）→ int32（+0x20）→ [≥2] int32（+0x24；<2 原生按标志
/// 写内存默认 0/5，不读流）。
///
/// 填充或线符号未闭合时回退到该符号的对象头。
pub fn read_scalebar_subclass_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
    kind: ScalebarSubclassKind10_1,
) -> io::Result<ScalebarSubclassBody10_1> {
    read_scalebar_subclass_body(reader, max_bytes, table, key, kind)
}

pub(in crate::maps) fn read_scalebar_subclass_body<K>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: K,
    kind: ScalebarSubclassKind10_1,
) -> io::Result<ScalebarSubclassBody10_1<K>> {
    let mut staged = table.clone();
    let start = reader.position();
    let mut trial = reader.clone();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("比例尺子类对象体 offset 0x{start:x}: {reason}"),
        )
    };

    let version = read_scale_version(&mut trial, MAX_OWN_VERSION_1, "填充比例尺")? as u16;

    // 2. 基类段。
    let base_version = trial.read_u16_le()? as i16;
    if base_version > MAX_SCALEBAR_BASE_VERSION {
        return Err(invalid(format!("不支持的比例尺基类版本 {base_version}")));
    }
    let common = read_map_surround_common_prefix_10_1(&mut trial, max_bytes, &mut staged)?;
    let base_double_a = trial.read_f64_le()?;
    let mut base_shorts = [0_u16; 3];
    for slot in &mut base_shorts {
        *slot = trial.read_u16_le()?;
    }
    let base_int32_a = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let base_number_string = read_string_10_1(&mut trial, max_bytes)?;
    let base_int32_b = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let base_double_b = trial.read_f64_le()?;
    let (label_symbol, mut stop) = read_family_text_slot(
        &mut trial,
        max_bytes,
        &mut staged,
        "label_symbol(ITextSymbol)",
    )?;
    let mut base_int32_c = None;
    let mut legacy_discard = None;
    let mut base_int32_d = None;
    let mut base_double_c = None;
    let mut second_symbol: SlotEntry10_1<TextSymbolBody10_1> = SlotEntry10_1::Null;
    let mut number_format = SlotEntry10_1::Null;
    let mut other_number_format = None;
    let mut tail_int32 = None;
    let mut tail_double = None;
    let mut tail_short_a = None;
    let mut tail_short_b = None;
    if stop.is_none() {
        base_int32_c = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        if base_version < 2 {
            legacy_discard = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        }
        base_int32_d = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        base_double_c = Some(trial.read_f64_le()?);
        let (slot, reason) = read_family_text_slot(
            &mut trial,
            max_bytes,
            &mut staged,
            "second_symbol(ITextSymbol)",
        )?;
        second_symbol = slot;
        stop = reason;
    }
    if stop.is_none() && base_version >= 2 {
        let (slot, other, reason) = read_family_number_format(&mut trial, max_bytes, &mut staged)?;
        number_format = slot;
        other_number_format = other;
        stop = reason;
    }
    if stop.is_none() {
        if base_version >= 3 {
            tail_int32 = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        }
        if base_version >= 4 {
            tail_double = Some(trial.read_f64_le()?);
        }
        if base_version >= 5 {
            tail_short_a = Some(trial.read_u16_le()?);
        }
        if base_version >= 6 {
            tail_short_b = Some(trial.read_u16_le()?);
        }
    }

    // 3. 中段：short + double + IFillSymbol 槽 ×N。
    let mut mid_version = None;
    let mut mid_double = None;
    let mut fill_symbols: Vec<SymbolSlotFull10_1> = Vec::new();
    if stop.is_none() {
        let mid = read_scale_version(&mut trial, MAX_SCALEBAR_MID_VERSION, "填充比例尺中段")?;
        mid_version = Some(mid as u16);
        mid_double = Some(trial.read_f64_le()?);
        stop = read_scalebar_symbols(
            &mut trial,
            &mut staged,
            max_bytes,
            kind.fill_slot_count(),
            DisplaySlotKind10_1::FillSymbol,
            &mut fill_symbols,
        )?;
    }

    // 4. 尾段：short + [<2] 标志 + ILineSymbol 槽 ×2 + double ×2 + int32 ×2。
    let mut tail_version = None;
    let mut legacy_flag = None;
    let mut line_symbols: Vec<SymbolSlotFull10_1> = Vec::new();
    let mut tail_doubles: Option<[f64; 2]> = None;
    let mut tail_ints: Option<[i32; 2]> = None;
    if stop.is_none() {
        let tail = read_scale_version(&mut trial, MAX_SCALEBAR_TAIL_VERSION, "填充比例尺尾段")?;
        tail_version = Some(tail as u16);
        if tail < 2 {
            legacy_flag = Some(trial.read_u16_le()?);
        }
        stop = read_scalebar_symbols(
            &mut trial,
            &mut staged,
            max_bytes,
            2,
            DisplaySlotKind10_1::LineSymbol,
            &mut line_symbols,
        )?;
    }
    if stop.is_none() {
        let a = trial.read_f64_le()?;
        let b = trial.read_f64_le()?;
        tail_doubles = Some([a, b]);
        let c = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
        let d = match legacy_flag {
            Some(0) => 0,
            Some(_) => 5,
            None => i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()),
        };
        tail_ints = Some([c, d]);
    }

    let remaining = trial.remaining();
    *reader = trial;
    *table = staged;
    Ok(ScalebarSubclassBody10_1 {
        key,
        kind,
        version,
        base_version: base_version as u16,
        common,
        base_double_a,
        base_shorts,
        base_int32_a,
        base_number_string,
        base_int32_b,
        base_double_b,
        label_symbol,
        base_int32_c,
        legacy_discard,
        base_int32_d,
        base_double_c,
        second_symbol,
        number_format,
        other_number_format,
        tail_int32,
        tail_double,
        tail_short_a,
        tail_short_b,
        mid_version,
        mid_double,
        fill_symbols,
        tail_version,
        legacy_flag,
        line_symbols,
        tail_doubles,
        tail_ints,
        stop,
        remaining_bytes: remaining,
    })
}

/// 比例尺子类对象体（Hollow/SingleDivision/Alternating/DoubleAlternating
/// 共享层级布局）。
#[derive(Debug, Clone, PartialEq)]
pub struct ScalebarSubclassBody10_1<K = u32> {
    /// 普通对象头键；布局扩展无键。
    pub key: K,
    /// 子类种类（决定中段填充符号槽个数；CLSID 由调用者比对）。
    pub kind: ScalebarSubclassKind10_1,
    /// int16 自身版本的无符号位模式（有符号 >1 拒绝；Save 恒写 1）。
    pub version: u16,
    /// 基类段版本的无符号位模式（有符号 >6 拒绝；10.1 恒写 6）。
    pub base_version: u16,
    /// MapSurround 族共同前缀。
    pub common: MapSurroundCommonPrefix10_1,
    /// 基类 double（`−0x17c`，位模式）。
    pub base_double_a: f64,
    /// 依次为 Divisions、DivisionsBeforeZero、Subdivisions 的 short 位模式。
    pub base_shorts: [u16; 3],
    /// IScaleBar.Units 枚举值。
    pub base_int32_a: i32,
    /// IScaleBar.UnitLabel（`−0x168`）。
    pub base_number_string: String,
    /// IScaleBar.UnitLabelPosition 枚举值。
    pub base_int32_b: i32,
    /// IScaleBar.UnitLabelGap。
    pub base_double_b: f64,
    /// 基类 ITextSymbol 槽（`−0x154`；标签符号候选）。
    pub label_symbol: SlotEntry10_1<TextSymbolBody10_1>,
    /// IScaleBar.LabelFrequency 枚举值。
    pub base_int32_c: Option<i32>,
    /// 基类版本 <2 读入即丢的 int32（10.1 不可达）。
    pub legacy_discard: Option<i32>,
    /// IScaleBar.LabelPosition 枚举值。
    pub base_int32_d: Option<i32>,
    /// IScaleBar.LabelGap。
    pub base_double_c: Option<f64>,
    /// 基类第二 ITextSymbol 槽（`−0x13c`）。
    pub second_symbol: SlotEntry10_1<TextSymbolBody10_1>,
    /// 基类版本 ≥2 的 INumberFormat 槽（`−0x14c`）。
    pub number_format: SlotEntry10_1<NumericFormatBody10_1>,
    /// 同一槽中的其他已确认数字格式，存在时 number_format 保留为空。
    pub other_number_format: Option<Box<NumberFormatSlot10_1>>,
    /// 基类版本 ≥3 的 IScaleBar.ResizeHint。
    pub tail_int32: Option<i32>,
    /// 基类版本 ≥4 的 double（`−0xec`，位模式）。
    pub tail_double: Option<f64>,
    /// 基类版本 ≥5 的 int16（`−0xbc`，位模式）。
    pub tail_short_a: Option<u16>,
    /// 基类版本 ≥6 的 int16（`−0xba`，位模式）。
    pub tail_short_b: Option<u16>,
    /// 中段版本的无符号位模式（有符号 >1 拒绝；Save 恒写 1）。
    pub mid_version: Option<u16>,
    /// 中段 double（+8，位模式）。
    pub mid_double: Option<f64>,
    /// 中段 IFillSymbol 槽（`+0x10`、`+0x14`；个数见
    /// [`ScalebarSubclassKind10_1::fill_slot_count`]）。
    pub fill_symbols: Vec<SymbolSlotFull10_1>,
    /// 尾段版本的无符号位模式（有符号 >2 拒绝；Save 恒写 2）。
    pub tail_version: Option<u16>,
    /// 尾段版本 <2 的 int16 标志，原生据其计算 +0x24 的值。
    pub legacy_flag: Option<u16>,
    /// 依次为 IScaleMarks.DivisionMarkSymbol 和 SubdivisionMarkSymbol。
    pub line_symbols: Vec<SymbolSlotFull10_1>,
    /// 依次为 DivisionMarkHeight 和 SubdivisionMarkHeight。
    pub tail_doubles: Option<[f64; 2]>,
    /// MarkPosition 和 MarkFrequency。版本 <2 时第二项由标志计算，版本 2 从流读取。
    pub tail_ints: Option<[i32; 2]>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<FamilyStop10_1>,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}
