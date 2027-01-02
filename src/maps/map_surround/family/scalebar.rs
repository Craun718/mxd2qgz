use super::*;

/// 从对象头之后的位置读取 Scalebar（比例尺）对象体，失败时不推进游标、
/// 不修改登记表。
///
/// 字段序（Load `0x794460b0` / Save `0x79446550`，逐段对称）：① int16
/// 自身版本（有符号 >1 拒绝 `0x80004005`；Save 恒写 1 `DAT_79480d40`）
/// → ② 共同前缀 → ③ 3×int32、double、3×int16、20×4 字节原样标量 →
/// ④ IFont 槽（`this−0x6c`）→ ⑤ uint32+int32 → ⑥ IFont 槽（`−0x54`）→
/// ⑦ uint32 → ⑧ String（数字格式串候选）→ ⑨ 4×int32 → ⑩ IFont 槽
/// （`−0x2c`）→ ⑪ uint32。三个 IFont 槽（请求 IID
/// `{BEF6E002-A874-101A-8BBA-00AA00300CAB}`，OLE 标准 IFont）流内预期
/// 为 OLE StdFont（`{0BE35203-…}`），新对象命中时整体消费；其余类停止。
pub fn read_scalebar_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<ScalebarBody10_1> {
    read_scalebar_body(reader, max_bytes, table, key)
}

pub(in crate::maps) fn read_scalebar_body<K>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: K,
) -> io::Result<ScalebarBody10_1<K>> {
    let start = reader.position();
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("Scalebar 对象体 offset 0x{start:x}: {reason}"),
        )
    };

    // 原生仅按有符号上限比较，后续字段不再使用自身版本。
    let version = trial.read_u16_le()?;
    if (version as i16) > MAX_OWN_VERSION_1 {
        return Err(invalid(format!(
            "版本位模式 {version}（0x{version:04x}）超出 Scalebar::Load 接受范围（有符号 \
             >1 拒绝 0x80004005；Save 恒写 1）"
        )));
    }

    // 2. MapSurround 族共同前缀。
    let common = read_map_surround_common_prefix_10_1(&mut trial, max_bytes, &mut staged)?;

    // 3. 标量段：3×int32 + double + 3×int16 + 20×4 字节原样（含符号差异，
    //    原样保留位模式）。
    let mut head_ints = [0_u32; 3];
    for slot in &mut head_ints {
        *slot = u32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    }
    let bar_double = trial.read_f64_le()?;
    let mut bar_shorts = [0_u16; 3];
    for slot in &mut bar_shorts {
        *slot = trial.read_u16_le()?;
    }
    let mut raw_before_tail = [0_u32; 4];
    for slot in &mut raw_before_tail {
        *slot = trial.read_u32_le()?;
    }
    let mut raw_tail = [0_u32; 16];
    for slot in &mut raw_tail {
        *slot = u32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    }

    // 4. IFont 槽（−0x6c）。
    let (font_a, mut stop) =
        read_scalebar_font_slot(&mut trial, max_bytes, &mut staged, "font_a(IFont)")?;

    // 5. uint32 + int32（−0x5c/−0x58）。
    let mut mid_pair = [0_u32; 2];
    if stop.is_none() {
        for slot in &mut mid_pair {
            *slot = u32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
        }
    }

    // 6. IFont 槽（−0x54）。
    let mut font_b = SlotEntry10_1::Null;
    if stop.is_none() {
        let (slot, reason) =
            read_scalebar_font_slot(&mut trial, max_bytes, &mut staged, "font_b(IFont)")?;
        font_b = slot;
        stop = reason;
    }

    // 7..11. uint32（−0x44）+ String（−0x40）+ 4×int32 + IFont 槽 +
    //         uint32（−0x1c）。
    let mut tail_uint = None;
    let mut tail_string = String::new();
    let mut tail_ints = [0_u32; 4];
    let mut font_c = SlotEntry10_1::Null;
    let mut last_uint = None;
    if stop.is_none() {
        tail_uint = Some(u32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        tail_string = read_string_10_1(&mut trial, max_bytes)?;
        for slot in &mut tail_ints {
            *slot = u32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
        }
        let (slot, reason) =
            read_scalebar_font_slot(&mut trial, max_bytes, &mut staged, "font_c(IFont)")?;
        font_c = slot;
        if reason.is_none() {
            last_uint = Some(u32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        }
        stop = reason;
    }

    let remaining = trial.remaining();
    *reader = trial;
    *table = staged;
    Ok(ScalebarBody10_1 {
        key,
        version,
        common,
        head_ints,
        bar_double,
        bar_shorts,
        raw_before_tail,
        raw_tail,
        font_a,
        mid_pair,
        font_b,
        tail_uint,
        tail_string,
        tail_ints,
        font_c,
        last_uint,
        stop,
        remaining_bytes: remaining,
    })
}

/// Scalebar 标量段 −0xac..−0x70 的 16 个 4 字节原样值的偏移对照。
///
/// 索引 n 对应 `this + (−0xac + 4n)`；原生 `AfStreamRead` / `AfStreamWrite`
/// 使用独立的 `long*` 与 `ulong*` IAT 重载（混合分布），读取器统一按位模式保留。
pub const SCALEBAR_RAW_TAIL_OFFSETS: [i32; 16] = [
    -0xac, -0xa8, -0xa4, -0xa0, -0x9c, -0x98, -0x94, -0x90, -0x8c, -0x88, -0x84, -0x80, -0x7c,
    -0x78, -0x74, -0x70,
];

/// Scalebar 对象体（Load `0x794460b0` 全部字段，体完全闭合）。
///
/// 10.1 `Map.dll` 仅在构造器（`0x79445b60`）、Load、Save（`0x79446550`）
/// 与析构（`0x79445dc0`）中访问 `+0xd8..+0x1a0`，未实现 `IScaleBar` /
/// `IScaleBar2`；全部 36 次标量 `AfStreamRead`/`AfStreamWrite` 的 IAT 重载
/// 类型（`long`/`ulong`/`short`/`double`）逐项对称，但无消费方可读业务名，
/// 故以下标量均按原始位模式保留，不做业务语义猜测。
#[derive(Debug, Clone, PartialEq)]
pub struct ScalebarBody10_1<K = u32> {
    /// 普通对象头键；布局扩展无键，使用 `()`。
    pub key: K,
    /// int16 自身版本的原始位模式（有符号 >1 拒绝，Save 恒写 1）。
    pub version: u16,
    /// MapSurround 族共同前缀。
    pub common: MapSurroundCommonPrefix10_1,
    /// 3×int32（`−0xdc/−0xd8/−0xd4`，位模式原样；构造初值 `[3, 4, 5]`）。
    pub head_ints: [u32; 3],
    /// double（`−0xcc`，位模式；构造初值 `100.0`）。
    pub bar_double: f64,
    /// 3×int16（`−0xc4/−0xc2/−0xc0`，位模式；构造初值 `[1, 1, 2]`）。
    pub bar_shorts: [u16; 3],
    /// 偏移 −0xbc、−0xb8、−0xb4、−0xb0 的四项原始位模式
    /// （IAT 重载类型 `long, long, ulong, ulong`；构造初值 `[10, 0, 0, 0]`）。
    pub raw_before_tail: [u32; 4],
    /// 16×4 字节原样标量（偏移见 [`SCALEBAR_RAW_TAIL_OFFSETS`]；
    /// 构造初值 `[1, 0, 3, 0, 0, 0, 10, 0, 0, 10, 0, 0, 4, -2, 4, 0]`）。
    pub raw_tail: [u32; 16],
    /// IFont 槽（`−0x6c`；内存后随 4B 对齐填充与未持久化 `double(0.0)`）。
    pub font_a: SlotEntry10_1<StdFontBody10_1>,
    /// uint32 + int32（`−0x5c/−0x58`，位模式；构造初值 `[0, 0]`）。
    pub mid_pair: [u32; 2],
    /// IFont 槽（`−0x54`；内存后随 4B 对齐填充与未持久化 `double(0.0)`）。
    pub font_b: SlotEntry10_1<StdFontBody10_1>,
    /// uint32（`−0x44`，位模式；构造初值 `0`）。
    pub tail_uint: Option<u32>,
    /// String（`−0x40`；数字格式串候选）。
    pub tail_string: String,
    /// 4×int32（`−0x3c/−0x38/−0x34/−0x30`，位模式；构造初值 `[2, 0, 4, 3]`）。
    pub tail_ints: [u32; 4],
    /// IFont 槽（`−0x2c`；内存后随 4B 对齐填充与未持久化 `double(0.0)`）。
    pub font_c: SlotEntry10_1<StdFontBody10_1>,
    /// 尾随 uint32（`−0x1c`，位模式；构造初值 `0`）。
    pub last_uint: Option<u32>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<FamilyStop10_1>,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}
