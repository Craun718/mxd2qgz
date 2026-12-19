use super::*;
use crate::layers::annotate_props::{
    ExpressionEngineSlot10_1, HOT_LINK_EXPRESSION_PROPS_CLASS_ID,
    read_hot_link_expression_props_body_10_1,
};
use crate::layers::dep_tail::{
    TIME_EXTENT_CLASS_ID, TIME_REFERENCE_CLASS_ID, TimeExtentSlot10_1, TimeReferenceSlot10_1,
    read_time_data_family_10_1, read_time_extent_body_10_1, read_time_reference_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;

impl SuccessorReader<'_, '_> {
    pub(super) fn read_time_and_hot_link(
        &mut self,
        result: &mut FeatureLayerSuccessor10_1,
    ) -> io::Result<()> {
        // ㊶ 旧版时间字段，见 FeatureLayer.dll 0x6f6eacc7..0x6f6eae73。
        if self.stop.is_none()
            && (self.fl_version as i16) >= 0x1c
            && (self.fl_version as i16) < 0x20
        {
            let legacy_short = self.trial.read_u16_le()? as i16;
            let l1 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let l2 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let l3 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let l4 = read_string_10_1(&mut self.trial, self.max_bytes)?;
            let legacy_short2 = self.trial.read_u16_le()? as i16;
            let legacy_double = self.trial.read_f64_le()?;
            let legacy_int = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
            result.legacy_scalars = Some(LegacyTailScalars10_1 {
                short_62: legacy_short,
                strings: [l1, l2, l3, l4],
                short_44: legacy_short2,
                double_40: legacy_double,
                int32_38: legacy_int,
            });
            let mut legacy_time_slots = LegacyTimeSlots10_1 {
                time_reference: None,
                time_extent: None,
            };
            // 槽 0：0x1d 起读取 ITimeReference。
            if self.fl_version >= 0x1d {
                let slot_offset = self.trial.position();
                let pre_slot_table = self.staged_table.clone();
                match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                    ObjectEntry10_1::Null => {}
                    ObjectEntry10_1::BackReference { class_id, key }
                        if self
                            .staged_table
                            .registered_class(key)
                            .is_none_or(|id| id == TIME_REFERENCE_CLASS_ID) =>
                    {
                        legacy_time_slots.time_reference =
                            Some(TimeReferenceSlot10_1::BackReference {
                                class_id: self
                                    .staged_table
                                    .registered_class(key)
                                    .unwrap_or(class_id),
                                key,
                            });
                    }
                    ObjectEntry10_1::NewObject { class_id, key }
                        if class_id == TIME_REFERENCE_CLASS_ID =>
                    {
                        let body = read_time_reference_body_10_1(
                            &mut self.trial,
                            self.max_bytes,
                            &mut self.staged_table,
                            key,
                        )?;
                        // ITimeZoneInfo 槽的未知类：游标停在该内层槽位
                        // 起点，后续字段不可达（dep_tail 体读取器语义）。
                        // 停止原因携带内层未知类标识。
                        if let crate::layers::dep_tail::TimeZoneInfoSlot10_1::Unsupported {
                            class_id: inner_class,
                            key: inner_key,
                        } = body.zone_info
                        {
                            self.stop = Some(SuccessorStop10_1::LegacyTimeSlotUnsupported {
                                class_id: inner_class,
                                key: inner_key,
                                which: 0,
                            });
                        }
                        legacy_time_slots.time_reference =
                            Some(TimeReferenceSlot10_1::Body(Box::new(body)));
                    }
                    ObjectEntry10_1::BackReference { class_id, key }
                    | ObjectEntry10_1::NewObject { class_id, key } => {
                        self.stop = Some(SuccessorStop10_1::LegacyTimeSlotUnsupported {
                            class_id,
                            key,
                            which: 0,
                        });
                        self.trial = reposition_to(self.origin, slot_offset);
                        self.staged_table = pre_slot_table;
                    }
                }
            }
            // 槽 1：0x1e 起读取 ITimeExtent。
            if self.stop.is_none() && self.fl_version >= 0x1e {
                let slot_offset = self.trial.position();
                let pre_slot_table = self.staged_table.clone();
                match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                    ObjectEntry10_1::Null => {}
                    ObjectEntry10_1::BackReference { class_id, key }
                        if self
                            .staged_table
                            .registered_class(key)
                            .is_none_or(|id| id == TIME_EXTENT_CLASS_ID) =>
                    {
                        legacy_time_slots.time_extent = Some(TimeExtentSlot10_1::BackReference {
                            class_id: self.staged_table.registered_class(key).unwrap_or(class_id),
                            key,
                        });
                    }
                    ObjectEntry10_1::NewObject { class_id, key }
                        if class_id == TIME_EXTENT_CLASS_ID =>
                    {
                        let body = read_time_extent_body_10_1(
                            &mut self.trial,
                            self.max_bytes,
                            &mut self.staged_table,
                            key,
                        )?;
                        // 体内子槽（ITime/ITimeReference）的未知类：游标
                        // 停在该内层槽位起点（dep_tail 体读取器语义）；停止
                        // 原因携带内层未知类标识与键。
                        if let Some(inner) = body.stop.clone() {
                            let (class_id, key) = match inner {
                                crate::layers::dep_tail::TimeExtentStop10_1::TimeSlot {
                                    class_id,
                                    key,
                                    ..
                                } => (class_id, key),
                                crate::layers::dep_tail::TimeExtentStop10_1::ReferenceSlot {
                                    class_id,
                                    key,
                                } => (class_id, key),
                            };
                            self.stop = Some(SuccessorStop10_1::LegacyTimeSlotUnsupported {
                                class_id,
                                key,
                                which: 1,
                            });
                        }
                        legacy_time_slots.time_extent =
                            Some(TimeExtentSlot10_1::Body(Box::new(body)));
                    }
                    ObjectEntry10_1::BackReference { class_id, key }
                    | ObjectEntry10_1::NewObject { class_id, key } => {
                        self.stop = Some(SuccessorStop10_1::LegacyTimeSlotUnsupported {
                            class_id,
                            key,
                            which: 1,
                        });
                        self.trial = reposition_to(self.origin, slot_offset);
                        self.staged_table = pre_slot_table;
                    }
                }
            }
            result.legacy_time_slots = Some(legacy_time_slots);
        }

        // ㊶ TimeData 族四段（版本 ≥0x20；LayerLib.dll `0x7870d8b0` 等）。
        //    A 轮起整段接 dep_tail 族读取器：TimeData 槽新对象为
        //    TimeReference、TimeTable 槽新对象为 TimeExtent 时整体解析其体，
        //    未知类映射回既有 `TimeSlotUnsupported` 停止（which 0/1）。
        if self.stop.is_none() && (self.fl_version as i16) >= 0x20 {
            let family = read_time_data_family_10_1(
                &mut self.trial,
                self.max_bytes,
                &mut self.staged_table,
            )?;
            match family.stop {
                Some(crate::layers::dep_tail::TimeFamilyStop10_1::TimeDataSlot {
                    class_id,
                    key,
                }) => {
                    self.stop = Some(SuccessorStop10_1::TimeSlotUnsupported {
                        class_id,
                        key,
                        which: 0,
                    });
                }
                Some(crate::layers::dep_tail::TimeFamilyStop10_1::TimeTableSlot {
                    class_id,
                    key,
                }) => {
                    self.stop = Some(SuccessorStop10_1::TimeSlotUnsupported {
                        class_id,
                        key,
                        which: 1,
                    });
                }
                None => {}
            }
            result.time_data = family.time_data;
            result.time_table_definition = family.time_table;
            result.time_dimension_definition = family.time_dimension;
            result.time_data_display = family.time_display;
        }

        // ㊷ 两条路径均读入同一热链接属性成员。
        if self.stop.is_none() && (self.fl_version == 0x1f || (self.fl_version as i16) > 0x20) {
            let slot_offset = self.trial.position();
            let pre_slot_table = self.staged_table.clone();
            match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                ObjectEntry10_1::Null => {
                    result.hot_link_expression_props = Some(HotLinkSlot10_1::Null);
                }
                ObjectEntry10_1::BackReference { class_id, key } => {
                    result.hot_link_expression_props =
                        Some(HotLinkSlot10_1::BackReference { class_id, key });
                }
                ObjectEntry10_1::NewObject { class_id, key }
                    if class_id == HOT_LINK_EXPRESSION_PROPS_CLASS_ID =>
                {
                    let body = read_hot_link_expression_props_body_10_1(
                        &mut self.trial,
                        self.max_bytes,
                        &mut self.staged_table,
                        key,
                    )?;
                    if let ExpressionEngineSlot10_1::Unsupported { class_id, key } = body.engine {
                        self.stop =
                            Some(SuccessorStop10_1::ExpressionPropsUnsupported { class_id, key });
                    }
                    result.hot_link_expression_props = Some(HotLinkSlot10_1::Body(Box::new(body)));
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    self.stop =
                        Some(SuccessorStop10_1::ExpressionPropsUnsupported { class_id, key });
                    self.trial = reposition_to(self.origin, slot_offset);
                    self.staged_table = pre_slot_table;
                    result.hot_link_expression_props = Some(HotLinkSlot10_1::Null);
                }
            }
        }

        // ㊸ short +0x2ca（版本 >0x21；样本 34 → 不达）。
        if self.stop.is_none() && (self.fl_version as i16) > 0x21 {
            result.short_2ca = Some(self.trial.read_u16_le()? as i16);
        }

        Ok(())
    }
}
