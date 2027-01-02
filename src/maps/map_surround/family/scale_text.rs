use super::*;

/// 从对象头之后的位置读取 ScaleText（比例尺文本）对象体。
///
/// 字段序（Load `0x79457410` / Save `0x794576a0`）：① int16 自身版本
/// （有符号 >3 拒绝；Save 版本表 `DAT_79480d08`=[2,2,2,3] → 10.1 恒写 3）
/// → ② 共同前缀 → ③ 版本 <2（10.1 不可达）：String + ITextSymbol 槽
/// （经 +0x18/+0x10 虚表 setter 装入 `−0x38` 槽）→ ④ int32（`−0x34`）、
/// String（`−0x30`）、int32（`−0x2c`）、int32（`−0x28`）→ ⑤ 版本 <2：
/// int32 读入即丢；版本 ≥2：ITextElement 槽（`−0x38`，请求 IID
/// `{204034D2-…}`）、String（`−0x24`）、String（`−0x20`）、INumberFormat
/// 槽（`−0x18`，请求 IID `{7E4F470D-…}`）→ ⑥ 版本 ≥3：String（`−0x1c`，
/// 格式串候选；<3 时原生写内存默认，不读流）。
pub fn read_scale_text_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<ScaleTextBody10_1> {
    read_scale_text_body(reader, max_bytes, table, key)
}

pub(in crate::maps) fn read_scale_text_body<K>(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: K,
) -> io::Result<ScaleTextBody10_1<K>> {
    let start = reader.position();
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let invalid = |reason: String| {
        io::Error::new(
            ErrorKind::InvalidData,
            format!("ScaleText 对象体 offset 0x{start:x}: {reason}"),
        )
    };

    // 1. 自身版本 short：有符号 `3 < v` 拒绝。
    let version = trial.read_u16_le()?;
    let signed_version = version as i16;
    if signed_version > 3 {
        return Err(invalid(format!(
            "版本位模式 {version}（0x{version:04x}）超出 ScaleText::Load 接受范围（有符号 \
             >3 拒绝 0x80004005；Save 版本表 DAT_79480d08 = [2,2,2,3]，10.1 恒写 3）"
        )));
    }

    // 2. 共同前缀。
    let common = read_map_surround_common_prefix_10_1(&mut trial, max_bytes, &mut staged)?;

    // 3. 版本 <2 旧段（10.1 写侧恒写 3，不可达；实现保留分支）。
    let mut legacy_text = None;
    let mut legacy_symbol = SlotEntry10_1::Null;
    let mut stop = None;
    if signed_version < 2 {
        legacy_text = Some(read_string_10_1(&mut trial, max_bytes)?);
        let (slot, reason) = read_family_text_slot(
            &mut trial,
            max_bytes,
            &mut staged,
            "legacy_symbol(ITextSymbol)",
        )?;
        legacy_symbol = slot;
        stop = reason;
    }

    // 4. 恒有标量段。
    let mut raw_int32_a = None;
    let mut label = String::new();
    let mut raw_int32_b = None;
    let mut raw_int32_c = None;
    if stop.is_none() {
        raw_int32_a = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        label = read_string_10_1(&mut trial, max_bytes)?;
        raw_int32_b = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        raw_int32_c = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
    }

    // 5. 版本分支。
    let mut legacy_discard = None;
    let mut text_element = SlotEntry10_1::Null;
    let mut format_prefix = String::new();
    let mut format_suffix = String::new();
    let mut number_format = SlotEntry10_1::Null;
    let mut other_number_format = None;
    if stop.is_none() {
        if signed_version < 2 {
            legacy_discard = Some(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()));
        } else {
            let (slot, reason) = read_checked_family_slot(
                &mut trial,
                &mut staged,
                "text_element(ITextElement)",
                &TEXT_ELEMENT_CLASS_ID,
                |reader, table, _key| {
                    let body = read_text_element_body_10_1(reader, max_bytes, table)?;
                    Ok(body.stop.is_none().then_some(body))
                },
            )?;
            text_element = slot;
            stop = reason;
            if stop.is_none() {
                format_prefix = read_string_10_1(&mut trial, max_bytes)?;
                format_suffix = read_string_10_1(&mut trial, max_bytes)?;
                let (slot, other, reason) =
                    read_family_number_format(&mut trial, max_bytes, &mut staged)?;
                number_format = slot;
                other_number_format = other;
                stop = reason;
            }
        }
    }

    // 6. 版本 ≥3 格式串（<3 原生写内存默认，不读流）。
    let mut scale_format = None;
    if stop.is_none() && signed_version >= 3 {
        scale_format = Some(read_string_10_1(&mut trial, max_bytes)?);
    }

    let remaining = trial.remaining();
    *reader = trial;
    *table = staged;
    Ok(ScaleTextBody10_1 {
        key,
        version,
        common,
        legacy_text,
        legacy_symbol,
        raw_int32_a,
        label,
        raw_int32_b,
        raw_int32_c,
        legacy_discard,
        text_element,
        format_prefix,
        format_suffix,
        number_format,
        other_number_format,
        scale_format,
        stop,
        remaining_bytes: remaining,
    })
}

/// ScaleText 对象体（Load `0x79457410` 全部字段，体完全闭合）。
#[derive(Debug, Clone, PartialEq)]
pub struct ScaleTextBody10_1<K = u32> {
    /// 对象头键，无键扩展使用单元类型。
    pub key: K,
    /// int16 自身版本的原始位模式（原生有符号 >3 拒绝；负值走旧分支）。
    pub version: u16,
    /// MapSurround 族共同前缀。
    pub common: MapSurroundCommonPrefix10_1,
    /// 版本 <2 旧段文本（10.1 不可达；`None` = 未读取）。
    pub legacy_text: Option<String>,
    /// 版本 <2 旧段 ITextSymbol 槽（装入 −0x38 槽；10.1 不可达）。
    pub legacy_symbol: SlotEntry10_1<TextSymbolBody10_1>,
    /// IScaleText::Style 的原始整数。
    pub raw_int32_a: Option<i32>,
    /// IScaleText::Format。
    pub label: String,
    /// IScaleText::PageUnits 的原始整数。
    pub raw_int32_b: Option<i32>,
    /// IScaleText::MapUnits 的原始整数。
    pub raw_int32_c: Option<i32>,
    /// 版本 <2 读入即丢的 int32（10.1 不可达）。
    pub legacy_discard: Option<i32>,
    /// 版本 ≥2 的 ITextElement 槽（`−0x38`；文本元素候选）。
    pub text_element: SlotEntry10_1<TextElementBody10_1>,
    /// 版本 ≥2 的 IScaleText::PageUnitLabel。
    pub format_prefix: String,
    /// 版本 ≥2 的 IScaleText::MapUnitLabel。
    pub format_suffix: String,
    /// 版本 ≥2 的 INumberFormat 槽（`−0x18`；本读取器仅分派 NumericFormat）。
    pub number_format: SlotEntry10_1<NumericFormatBody10_1>,
    /// 同一槽中的其他已确认数字格式，存在时 number_format 保留为空。
    pub other_number_format: Option<Box<NumberFormatSlot10_1>>,
    /// 版本 ≥3 的 IScaleText2::Separator（旧版本由原生实现设置内存默认值）。
    pub scale_format: Option<String>,
    /// 停止原因；`None` = 体已完整消费。
    pub stop: Option<FamilyStop10_1>,
    /// 停止点之后剩余的字节数。
    pub remaining_bytes: usize,
}

impl<K> ScaleTextBody10_1<K> {
    pub fn style(&self) -> Option<i32> {
        self.raw_int32_a
    }

    pub fn format(&self) -> Option<&str> {
        self.raw_int32_a.map(|_| self.label.as_str())
    }

    pub fn page_units(&self) -> Option<i32> {
        self.raw_int32_b
    }

    pub fn map_units(&self) -> Option<i32> {
        self.raw_int32_c
    }

    /// 页面单位标签已读出时返回原始字符串，包括显式空串。
    pub fn page_unit_label(&self) -> Option<&str> {
        let labels_read = (self.version as i16) >= 2
            && !matches!(self.text_element, SlotEntry10_1::Unsupported { .. });
        labels_read.then_some(self.format_prefix.as_str())
    }

    pub fn map_unit_label(&self) -> Option<&str> {
        self.page_unit_label().map(|_| self.format_suffix.as_str())
    }

    pub fn separator(&self) -> Option<&str> {
        self.scale_format.as_deref()
    }
}
