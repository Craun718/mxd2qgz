use super::*;
use crate::layers::annotate_props::{
    DISPLAY_EXPRESSION_PROPS_CLASS_ID, EnvelopeSlot10_1, ExpressionEngineSlot10_1,
    read_display_expression_props_prefix_10_1, read_stream_string_10_1,
};
use crate::objects::display_symbol::{
    MAX_SYMBOL_NESTING_DEPTH, SymbolStop10_1, is_supported_symbol_class,
    read_symbol_slot_full_10_1, slot_full_stop_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};
use crate::storage::object_stream::{ObjectHeader, read_header_10_1};
use crate::stream::native_string::read_string_10_1;

impl SuccessorReader<'_, '_> {
    pub(super) fn read_display_and_expressions(
        &mut self,
        result: &mut FeatureLayerSuccessor10_1,
    ) -> io::Result<()> {
        // ㉕ double +0x1e8（版本 ≥0xd）。
        if self.stop.is_none() && (self.fl_version as i16) >= 0xd {
            result.double_1e8 = Some(self.trial.read_f64_le()?);
        }

        // ㉖ ISymbol 槽（请求 IID {F3435802-…}，版本 >0xd）：符号全闭合集
        //    分派（第十轮切换；样本该槽 = SimpleMarkerSymbol 新对象键 77，
        //    体含嵌套 RgbColor ×2 整体解析）。未知类为停止点（分派内部已
        //    回退）；闭合符号体内嵌套停止经 SymbolNested 透传。
        if self.stop.is_none() && (self.fl_version as i16) > 0xd {
            let header = read_header_10_1(&mut self.trial.clone())?;
            let slot = match header {
                ObjectHeader::Object { class_id, key } => {
                    // 原生按键查询登记实例；新对象则以流中的 CLSID 创建实例。
                    let actual_class = self
                        .staged_table
                        .registered_class(key)
                        .or_else(|| (!self.staged_table.contains(key)).then_some(class_id));
                    if let Some(actual_class) = actual_class
                        && !is_supported_symbol_class(actual_class)
                    {
                        SymbolSlotFull10_1::Unsupported {
                            class_id: actual_class,
                            key,
                        }
                    } else if self.staged_table.contains(key) {
                        read_object_entry_10_1(&mut self.trial, &mut self.staged_table)?;
                        SymbolSlotFull10_1::BackReference {
                            class_id: actual_class.unwrap_or(class_id),
                            key,
                        }
                    } else {
                        read_symbol_slot_full_10_1(
                            &mut self.trial,
                            self.max_bytes,
                            &mut self.staged_table,
                            MAX_SYMBOL_NESTING_DEPTH,
                        )?
                    }
                }
                ObjectHeader::Null => {
                    read_object_entry_10_1(&mut self.trial, &mut self.staged_table)?;
                    SymbolSlotFull10_1::Null
                }
            };
            match slot {
                SymbolSlotFull10_1::Unsupported { class_id, key } => {
                    self.stop = Some(SuccessorStop10_1::SymbolSlotUnsupported { class_id, key });
                    result.symbol = Some(SymbolSlotFull10_1::Null);
                }
                SymbolSlotFull10_1::SimpleMarkerSymbol(sms) => {
                    if sms.stop.is_some() {
                        self.stop = Some(SuccessorStop10_1::SymbolNested(
                            SymbolStop10_1::NestedIncomplete {
                                class_id: SIMPLE_MARKER_SYMBOL_CLASS_ID,
                                key: sms.key,
                            },
                        ));
                    }
                    result.symbol = Some(SymbolSlotFull10_1::SimpleMarkerSymbol(sms));
                }
                other => {
                    if let Some(inner) = slot_full_stop_10_1(
                        &other,
                        crate::objects::display_symbol::DisplaySlotKind10_1::Symbol,
                    ) {
                        self.stop = Some(SuccessorStop10_1::SymbolNested(inner));
                    }
                    result.symbol = Some(other);
                }
            }
        }

        // ㉗-㉙ 版本 >0xe：short +0x12e、int32 +0x1f0、IEnvelope 槽 2（第十
        //    轮起 Envelope 新对象经对象层读取器整体解析——样本该槽 = Envelope
        //    新对象键 80,体内嵌套投影坐标系键 81 整体消费;嵌套非投影坐标系
        //    为硬错误向上传播）。
        if self.stop.is_none() && (self.fl_version as i16) > 0xe {
            result.short_12e = Some(self.trial.read_u16_le()? as i16);
            result.int32_1f0 = Some(i32::from_le_bytes(
                self.trial.read_bytes(4)?.try_into().unwrap(),
            ));
            let slot_offset = self.trial.position();
            let pre_slot_table = self.staged_table.clone();
            match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                ObjectEntry10_1::Null => result.envelope_2 = Some(EnvelopeSlot10_1::Null),
                ObjectEntry10_1::BackReference { class_id, key }
                    if self.staged_table.registered_class(key)
                        == Some(crate::objects::envelope::ENVELOPE_CLASS_ID) =>
                {
                    result.envelope_2_referenced_body = self.staged_table.cached_envelope(key);
                    result.envelope_2 = Some(EnvelopeSlot10_1::BackReference { class_id, key });
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == crate::objects::envelope::ENVELOPE_CLASS_ID =>
                {
                    let body = crate::objects::envelope::read_keyed_envelope_body_10_1(
                        &mut self.trial,
                        self.max_bytes,
                        &mut self.staged_table,
                        key,
                    )?;

                    result.envelope_2 = Some(EnvelopeSlot10_1::Envelope(Box::new(body)));
                }
                ObjectEntry10_1::NewObject { class_id, key }
                | ObjectEntry10_1::BackReference { class_id, key } => {
                    self.stop = Some(SuccessorStop10_1::EnvelopeUnsupported {
                        class_id,
                        key,
                        which: 1,
                    });
                    self.trial = reposition_to(self.origin, slot_offset);
                    self.staged_table = pre_slot_table;
                    result.envelope_2 = Some(EnvelopeSlot10_1::Null);
                }
            }
        }

        // ㉙ IUID 槽（请求 IID {1714D59B-…}，版本 >0x10；第十轮起 UID 新
        // 对象整体解析——样本该槽 = UID 新对象键 82,体 [int16 版本][u8]
        // [GUID 16],值指向所在 LELP 的 CLSID;零值实例 ver=2、flag=0、全零
        // GUID)。
        if self.stop.is_none() && (self.fl_version as i16) > 0x10 {
            let slot_offset = self.trial.position();
            let pre_slot_table = self.staged_table.clone();
            match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                ObjectEntry10_1::Null => result.uid = Some(UidSlot10_1::Null),
                ObjectEntry10_1::BackReference { class_id, key } => {
                    result.uid = Some(UidSlot10_1::BackReference { class_id, key });
                }
                ObjectEntry10_1::NewObject { class_id, key } if class_id == UID_CLASS_ID => {
                    let body = read_uid_body_10_1(&mut self.trial, key)?;
                    result.uid = Some(UidSlot10_1::Uid(Box::new(body)));
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    self.stop = Some(SuccessorStop10_1::UidUnsupported { class_id, key });
                    self.trial = reposition_to(self.origin, slot_offset);
                    self.staged_table = pre_slot_table;
                    result.uid = Some(UidSlot10_1::Null);
                }
            }
        }

        // ㉚-㊱ 版本门标量段（≥0x12 / ==0x12||0x13 / ≥0x13 / ≥0x14 / ≥0x15 /
        //    ≥0x16 / ≥0x17）。String +0x28c 经 BSTR 空语义（样本 cb=0，第十轮
        //    修正：read_string_10_1 拒绝 cb<2 会在此误停）。
        if self.stop.is_none() && (self.fl_version as i16) >= 0x12 {
            result.string_28c = Some(read_stream_string_10_1(&mut self.trial, self.max_bytes)?);
            if (self.fl_version as i16) == 0x12 || (self.fl_version as i16) == 0x13 {
                // 原生读 2 字节入临时（丢弃）。
                let _ = self.trial.read_u16_le()?;
            }
            if (self.fl_version as i16) >= 0x13 {
                result.short_1d8 = Some(self.trial.read_u16_le()? as i16);
            }
            if (self.fl_version as i16) >= 0x14 {
                result.double_290 = Some(self.trial.read_f64_le()?);
                result.double_298 = Some(self.trial.read_f64_le()?);
            }
            if (self.fl_version as i16) >= 0x15 {
                result.short_1da = Some(self.trial.read_u16_le()? as i16);
            }
            if (self.fl_version as i16) >= 0x16 {
                result.int32_244 = Some(i32::from_le_bytes(
                    self.trial.read_bytes(4)?.try_into().unwrap(),
                ));
            }
            if (self.fl_version as i16) >= 0x17 {
                result.short_1be = Some(self.trial.read_u16_le()? as i16);
            }
        }

        // ㊱ PreJoinDefExpressions（版本 >0x17；LayerLib.dll
        //    `0x786c5d30`：int32 计数 + count × [String + String]）。样本
        //    `/Maps:0x14f4` 为计数，后续 `0x14f8` 是 `+0x2c0` int32，
        //    因此计数后不跳过额外字节。
        if self.stop.is_none() && (self.fl_version as i16) > 0x17 {
            let count = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
            let mut pairs = Vec::new();
            if count > 0 {
                for _ in 0..count as usize {
                    let first = read_string_10_1(&mut self.trial, self.max_bytes)?;
                    let second = read_string_10_1(&mut self.trial, self.max_bytes)?;
                    pairs.push((first, second));
                }
            }
            result.pre_join = Some(PreJoinBlock10_1 { count, pairs });
        }

        // ㊲㊳ 版本 ≥0x19 标量块。
        if self.stop.is_none() && (self.fl_version as i16) >= 0x19 {
            result.int32_2c0 = Some(i32::from_le_bytes(
                self.trial.read_bytes(4)?.try_into().unwrap(),
            ));
            let a = self.trial.read_u16_le()? as i16;
            let b = self.trial.read_u16_le()? as i16;
            let c = self.trial.read_u16_le()? as i16;
            result.shorts_2c4_2c6_2c8 = Some([a, b, c]);
            let s1 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let s2 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let s3 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let s4 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            result.strings_2cc_2d0_2d4_2d8 = Some([s1, s2, s3, s4]);
        }

        // ㊴ {A62B9EC2} 槽（版本 >0x19；A 轮起 DisplayExpressionProperties
        //    完整体解析：体 = 版本/表达式串/int16/引擎槽，引擎槽后即 FL ㊵
        //    字段（docs/arcmap-10.1-dep-tail.md 第一节「体在 ④ 完结，无任何
        //    后继字段」）；其余类维持停止回退）。
        if self.stop.is_none() && (self.fl_version as i16) > 0x19 {
            let slot_offset = self.trial.position();
            let pre_slot_table = self.staged_table.clone();
            match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                ObjectEntry10_1::Null => {
                    result.expression_props = Some(ExpressionPropsSlot10_1::Null)
                }
                ObjectEntry10_1::BackReference { class_id, key } => {
                    result.expression_props =
                        Some(ExpressionPropsSlot10_1::BackReference { class_id, key });
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == DISPLAY_EXPRESSION_PROPS_CLASS_ID =>
                {
                    let prefix = read_display_expression_props_prefix_10_1(
                        &mut self.trial,
                        self.max_bytes,
                        &mut self.staged_table,
                        key,
                    )?;
                    if let ExpressionEngineSlot10_1::Unsupported { class_id, key } = prefix.engine {
                        self.stop =
                            Some(SuccessorStop10_1::ExpressionPropsUnsupported { class_id, key });
                    }
                    result.expression_props =
                        Some(ExpressionPropsSlot10_1::Display(Box::new(prefix)));
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    self.stop =
                        Some(SuccessorStop10_1::ExpressionPropsUnsupported { class_id, key });
                    self.trial = reposition_to(self.origin, slot_offset);
                    self.staged_table = pre_slot_table;
                    result.expression_props = Some(ExpressionPropsSlot10_1::Null);
                }
            }
        }

        // ㊵ 版本 >0x1a：short +0x300 + String ×3。
        if self.stop.is_none() && (self.fl_version as i16) > 0x1a {
            result.short_300 = Some(self.trial.read_u16_le()? as i16);
            let s1 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let s2 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let s3 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            result.strings_304_308_30c = Some([s1, s2, s3]);
        }

        Ok(())
    }
}
