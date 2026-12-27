//! 基础图形层、旧版遮罩与地图范围。

use super::*;
use crate::layers::composite_graphics::{
    COMPOSITE_GRAPHICS_LAYER_CLASS_ID, CompositeGraphicsLayerStop10_1,
    read_composite_graphics_layer_prefix_10_1,
};
use crate::layers::layer_list::LayerBodyPrefix10_1;
use crate::objects::envelope::{ENVELOPE_CLASS_ID, read_keyed_envelope_body_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};

impl SuffixReader<'_> {
    pub(super) fn read_base_graphics(&mut self, result: &mut MapSuffix10_1) -> io::Result<()> {
        let version = self.version;
        let max_bytes = self.max_bytes;
        if self.stop.is_none() {
            // 2. 基本图形层对象（SaveObject(+0xf8)，请求 IID {34B2EF81-…}）。
            //    CompositeGraphicsLayer 对象体完整消费后才继续。该槽位没有外部
            //    长度；未知类或体内停止时将余下字节保留为未知尾部。
            use crate::layers::fdo_graphics_layer::FDO_GRAPHICS_LAYER_CLASS_ID;
            use crate::layers::layer_list::read_complete_layer_body_10_1;

            let before_slot = self.trial.clone();
            let offset = self.trial.position();
            let mut staged = self.trial_table.clone();
            let entry = read_object_entry_10_1(&mut self.trial, &mut staged)?;
            if let ObjectEntry10_1::NewObject { class_id, .. } = entry {
                if class_id == COMPOSITE_GRAPHICS_LAYER_CLASS_ID {
                    result.base_graphics_layer_parsed = read_composite_graphics_layer_prefix_10_1(
                        &mut self.trial,
                        max_bytes,
                        &mut staged,
                    )
                    .ok();
                }
            }
            if let ObjectEntry10_1::NewObject {
                class_id: FDO_GRAPHICS_LAYER_CLASS_ID,
                ..
            } = entry
                && let Ok(LayerBodyPrefix10_1::FdoGraphicsLayer(body)) =
                    read_complete_layer_body_10_1(
                        &mut self.trial,
                        FDO_GRAPHICS_LAYER_CLASS_ID,
                        max_bytes,
                        &mut staged,
                    )
            {
                result.base_fdo_graphics_layer = Some(body);
            }
            result.base_graphics_layer = Some(ObjectSlot10_1 { offset, entry });
            let rejected =
                match entry {
                    ObjectEntry10_1::NewObject { class_id, key }
                        if result.base_fdo_graphics_layer.is_none()
                            && !result.base_graphics_layer_parsed.as_ref().is_some_and(
                                |body| body.stop == CompositeGraphicsLayerStop10_1::Completed,
                            ) =>
                    {
                        Some((class_id, key))
                    }
                    ObjectEntry10_1::BackReference { class_id, key }
                        if !matches!(
                            self.trial_table.registered_class(key),
                            Some(
                                COMPOSITE_GRAPHICS_LAYER_CLASS_ID
                                    | FDO_GRAPHICS_LAYER_CLASS_ID
                                    | crate::maps::layer_masking::GRAPHICS_SUB_LAYER_CLASS_ID
                            )
                        ) =>
                    {
                        self.trial = before_slot;
                        Some((class_id, key))
                    }
                    _ => None,
                };
            if let Some((class_id, key)) = rejected {
                self.stop = Some(MapSuffixStop::BaseGraphicsLayerBody {
                    offset,
                    class_id,
                    key,
                });
            } else {
                self.trial_table = staged;
            }
        }

        if self.stop.is_none() && (22..=27).contains(&version) {
            result.legacy_masking_short = read_legacy_masking(&mut self.trial, version)?;
        }

        Ok(())
    }

    pub(super) fn read_extent(&mut self, result: &mut MapSuffix10_1) -> io::Result<()> {
        let max_bytes = self.max_bytes;
        if self.stop.is_none() {
            // 4. WKSEnvelope 32 字节（非对象；[XMin,YMin,XMax,YMax]，写方向确定）。
            let offset = self.trial.position();
            let mut coords = [0_f64; 4];
            for slot in &mut coords {
                *slot = self.trial.read_f64_le()?;
            }
            result.extent_offset = Some(offset);
            result.extent = Some(WksEnvelope10_1 {
                xmin: coords[0],
                ymin: coords[1],
                xmax: coords[2],
                ymax: coords[3],
            });

            // 5. 两个 int32 原样（Load 第 7 步写入子接口 +0x38/+0x40，用途未定性）。
            let first = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
            let second = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
            result.raw_int32_pair = Some((first, second));
        }

        if self.stop.is_none() {
            // 6. IEnvelope 槽：新对象按流内类分派，回引按已登记实例类校验。
            let before_slot = self.trial.clone();
            let offset = self.trial.position();
            let mut staged = self.trial_table.clone();
            let entry = read_object_entry_10_1(&mut self.trial, &mut staged)?;
            result.envelope_object = Some(ObjectSlot10_1 { offset, entry });
            match entry {
                ObjectEntry10_1::Null => {}
                ObjectEntry10_1::BackReference { key, .. }
                    if self.trial_table.registered_class(key) == Some(ENVELOPE_CLASS_ID) => {}
                ObjectEntry10_1::BackReference { class_id, key } => {
                    self.trial = before_slot;
                    self.stop = Some(MapSuffixStop::EnvelopeObjectBody {
                        offset,
                        class_id,
                        key,
                    });
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    if class_id == ENVELOPE_CLASS_ID {
                        result.envelope_object_parsed = read_keyed_envelope_body_10_1(
                            &mut self.trial,
                            max_bytes,
                            &mut staged,
                            key,
                        )
                        .ok();
                    }
                    if result.envelope_object_parsed.is_none() {
                        self.stop = Some(MapSuffixStop::EnvelopeObjectBody {
                            offset,
                            class_id,
                            key,
                        });
                    }
                }
            }
            if self.stop.is_none() {
                self.trial_table = staged;
            }
        }

        Ok(())
    }
}
