use super::*;
use crate::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;

impl SuccessorReader<'_, '_> {
    pub(super) fn read_selection_and_relationships(
        &mut self,
        result: &mut FeatureLayerSuccessor10_1,
    ) -> io::Result<()> {
        // ⑭ 选择集 ID：int32 计数 + count × int32（原生单次整块读；
        //    负计数原生跳过，原样保留）。
        let count = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
        result.selection_id_count = Some(count);
        if count > 0 {
            let total = usize::try_from(count)
                .ok()
                .and_then(|c| c.checked_mul(4))
                .ok_or_else(|| {
                    io::Error::new(
                        ErrorKind::InvalidData,
                        format!(
                            "选择集 ID 计数 {count} × 4 溢出（offset 0x{:x}）",
                            self.trial.position()
                        ),
                    )
                })?;
            let raw = self.trial.read_bytes(total)?;
            for chunk in raw.chunks_exact(4) {
                result
                    .selection_ids
                    .push(i32::from_le_bytes(chunk.try_into().unwrap()));
            }
        }

        // ⑮ short +0x1fe。
        result.short_1fe = Some(self.trial.read_u16_le()? as i16);

        // ⑯ IDisplayFilter 槽（请求 IID {19F85377-…}，版本 ≥2）。
        //    Portland 实档使用 TransparencyDisplayFilter，其他新实现类保留。
        if (self.fl_version as i16) >= 2 {
            let slot_offset = self.trial.position();
            let pre_slot_table = self.staged_table.clone();
            match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                ObjectEntry10_1::Null => {
                    result.display_filter =
                        Some(DisplayFilterSlot10_1::Reference(RefSlot10_1::Null));
                }
                ObjectEntry10_1::BackReference { class_id, key } => {
                    result.display_filter = Some(DisplayFilterSlot10_1::Reference(
                        RefSlot10_1::BackReference { class_id, key },
                    ));
                }
                ObjectEntry10_1::NewObject {
                    class_id: TRANSPARENCY_DISPLAY_FILTER_CLASS_ID,
                    key,
                } => {
                    result.display_filter =
                        Some(read_transparency_display_filter_10_1(&mut self.trial, key)?);
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    self.stop = Some(SuccessorStop10_1::DisplayFilterUnsupported { class_id, key });
                    self.trial = reposition_to(self.origin, slot_offset);
                    self.staged_table = pre_slot_table;
                    result.display_filter =
                        Some(DisplayFilterSlot10_1::Reference(RefSlot10_1::Null));
                }
            }
        }

        // ⑰-⑲ 版本门标量段与 IName 槽。
        if self.stop.is_none() && (self.fl_version as i16) >= 3 {
            let a = self.trial.read_u16_le()? as i16;
            let b = self.trial.read_u16_le()? as i16;
            let c = self.trial.read_u16_le()? as i16;
            result.shorts_21c_220_21e = Some([a, b, c]);
        }
        if self.stop.is_none() && (self.fl_version as i16) >= 0xc {
            result.int32_22c = Some(i32::from_le_bytes(
                self.trial.read_bytes(4)?.try_into().unwrap(),
            ));
        }
        if self.stop.is_none() && (self.fl_version as i16) >= 4 {
            let slot_offset = self.trial.position();
            let pre_slot_table = self.staged_table.clone();
            match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                ObjectEntry10_1::Null => result.name = Some(RefSlot10_1::Null),
                ObjectEntry10_1::BackReference { class_id, key } => {
                    result.name = Some(RefSlot10_1::BackReference { class_id, key });
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    self.stop = Some(SuccessorStop10_1::NameUnsupported { class_id, key });
                    self.trial = reposition_to(self.origin, slot_offset);
                    self.staged_table = pre_slot_table;
                    result.name = Some(RefSlot10_1::Null);
                }
            }
        }

        // ⑳ 关系类计数 + 循环（版本 >6；新对象 = 停止点）。
        if self.stop.is_none() && (self.fl_version as i16) > 6 {
            let count = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
            result.relationship_class_count = Some(count);
            for index in 0..count.max(0) as usize {
                let slot_offset = self.trial.position();
                let pre_slot_table = self.staged_table.clone();
                match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                    ObjectEntry10_1::Null => result.relationship_classes.push(RefSlot10_1::Null),
                    ObjectEntry10_1::BackReference { class_id, key } => {
                        result
                            .relationship_classes
                            .push(RefSlot10_1::BackReference { class_id, key });
                    }
                    ObjectEntry10_1::NewObject { class_id, key } => {
                        self.stop = Some(SuccessorStop10_1::RelationshipClassUnsupported {
                            class_id,
                            key,
                            index,
                        });
                        self.trial = reposition_to(self.origin, slot_offset);
                        self.staged_table = pre_slot_table;
                        break;
                    }
                }
                if self.stop.is_some() {
                    break;
                }
            }
        }

        // ㉑ String +0x18c（版本 ≥8；写侧恒写，10.1 与读侧门一致）。
        if self.stop.is_none() && (self.fl_version as i16) >= 8 {
            result.string_18c = Some(read_string_10_1(&mut self.trial, self.max_bytes)?);
        }

        // ㉒ 显式 AOI 的 IEnvelope 槽（版本 >8）。
        if self.stop.is_none() && (self.fl_version as i16) > 8 {
            let slot_offset = self.trial.position();
            let pre_slot_table = self.staged_table.clone();
            match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                ObjectEntry10_1::Null => result.envelope_1 = Some(RefSlot10_1::Null),
                ObjectEntry10_1::BackReference { class_id, key } => {
                    result.envelope_1 = Some(RefSlot10_1::BackReference { class_id, key });
                }
                ObjectEntry10_1::NewObject { class_id, .. }
                    if class_id == crate::objects::envelope::ENVELOPE_CLASS_ID =>
                {
                    result.explicit_area_of_interest =
                        Some(Box::new(crate::objects::envelope::read_envelope_10_1(
                            &mut self.trial,
                            self.max_bytes,
                            &mut self.staged_table,
                        )?));
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    self.stop = Some(SuccessorStop10_1::EnvelopeUnsupported {
                        class_id,
                        key,
                        which: 0,
                    });
                    self.trial = reposition_to(self.origin, slot_offset);
                    self.staged_table = pre_slot_table;
                    result.envelope_1 = Some(RefSlot10_1::Null);
                }
            }
        }

        // ㉓ 范围计数 + 逐元素 int32（版本 >9；负计数原生跳过）。
        if self.stop.is_none() && (self.fl_version as i16) > 9 {
            let count = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
            result.range_count = Some(count);
            for _ in 0..count.max(0) as usize {
                result.range_ids.push(i32::from_le_bytes(
                    self.trial.read_bytes(4)?.try_into().unwrap(),
                ));
            }
        }

        Ok(())
    }
}
