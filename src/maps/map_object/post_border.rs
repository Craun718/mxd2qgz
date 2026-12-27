//! 地图边框后的版本分支，未确认字段保留在试读起点。

use super::*;
use crate::layers::layer_list::{LayerBodyPrefix10_1, LayerList10_1};
use crate::maps::layer_masking::{
    LayerMasking10_1, LayerMaskingSupport10_1, MaskEntry10_1, known_layer_masking_support_10_1,
    read_entries_10_1, read_masking_count_10_1, read_masking_version_10_1,
};
use crate::maps::map_decor::read_map_decor_slot_10_1;
use crate::maps::map_late_tail::{LateMapTail10_1, read_map_late_tail_10_1};
use crate::maps::map_persist_collections::{
    MapPersistCollections10_1, read_map_persist_collections_before_v34_10_1,
};
use crate::maps::maplex::{
    MAPLEX_OVERPOSTER_PROPERTIES_CLASS_ID, MaplexOverposterProperties10_1,
    read_overposter_properties as read_maplex_overposter_properties,
};
use crate::objects::element_decor::{DecorKind10_1, DecorSlot10_1};
use crate::objects::envelope::{ENVELOPE_CLASS_ID, Envelope10_1, read_keyed_envelope_body_10_1};
use crate::objects::geo_transformation::{
    read_geo_transformation_body_10_1, supports_geo_transformation_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};

/// Map 边框后字段；未到达或截断的字段为 None。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PostBorderTail10_1 {
    pub short_308: Option<(usize, u16)>,
    pub layer_30c: Option<ObjectSlot10_1>,
    pub layer_30c_parsed: Option<Box<LayerBodyPrefix10_1>>,
    pub short_310: Option<(usize, u16)>,
    pub envelope_314: Option<ObjectSlot10_1>,
    pub envelope_314_parsed: Option<Envelope10_1>,
    pub short_318: Option<(usize, u16)>,
    pub short_31a: Option<(usize, u16)>,
    /// 保留流中 double 的原始位模式，未模拟原生值修正。
    pub double_bits: Option<(usize, u64)>,
    /// 以下成员及临时值的业务语义尚未确定，保留原始位。
    pub int_1a4: Option<(usize, u32)>,
    pub int_1a8: Option<(usize, u32)>,
    pub temporary_short: Option<(usize, u16)>,
    pub temporary_double_bits: Option<(usize, u64)>,
    /// 后续 IGeoTransformation 集合计数。
    pub transformation_count: Option<(usize, i32)>,
    /// 首条方向字段的原值及偏移，完整条目见 `transformations`。
    pub first_transformation_prefix: Option<(usize, u32)>,
    /// 已读取的条目；末项对象为 None 时停在该对象头前。
    pub transformations: Vec<MapTransformation10_1>,
    /// 变换循环后的 double、short 原始位，业务语义尚未确定。
    pub post_transform_double_bits: Option<(usize, u64)>,
    pub post_transform_short: Option<(usize, u16)>,
    /// IBackground 空引用；非空结果见 `post_transform_background`。
    pub post_transform_null_background: Option<ObjectSlot10_1>,
    /// 已完整读取的背景槽（含空槽）。
    pub post_transform_background: Option<(usize, DecorSlot10_1)>,
    /// 版本 19–22 的 IAnnotateMap 槽及新对象体。
    pub legacy_annotate_map: Option<(ObjectSlot10_1, Option<LegacyAnnotateMapBody10_1>)>,
    /// 版本大于 22 的对象槽仅在空引用时消费。
    pub post_transform_null_object: Option<ObjectSlot10_1>,
    pub post_transform_overposter_reference: Option<ObjectSlot10_1>,
    /// 已完整消费的非空 BasicOverposterProperties 对象。
    pub post_transform_overposter: Option<(ObjectSlot10_1, BasicOverposterProperties10_1)>,
    pub post_transform_maplex: Option<(ObjectSlot10_1, Box<MaplexOverposterProperties10_1>)>,
    /// 版本 24 起的三个原始字段（short、double、short）。
    pub short_32a: Option<(usize, u16)>,
    pub double_320_bits: Option<(usize, u64)>,
    pub short_328: Option<(usize, u16)>,
    /// 版本 26 起的四个 IEnvelope 槽和已消费的新对象体。
    pub scale_envelopes: [Option<ObjectSlot10_1>; 4],
    pub scale_envelope_bodies: [Option<Envelope10_1>; 4],
    pub scale_double_2b8_bits: Option<(usize, u64)>,
    pub scale_double_2d8_bits: Option<(usize, u64)>,
    /// 版本 27 起的八个 4 字节原始成员。
    pub scale_ints: [Option<(usize, u32)>; 8],
    /// Map 自身 LayerMasking 的版本和外层计数。
    pub masking_version: Option<(usize, u16)>,
    pub masking_count: Option<(usize, i32)>,
    /// 已完整消费的集合条目；未知新对象使条目整体回退。
    pub masking_entries: Option<Vec<MaskEntry10_1>>,
    /// Map 自身 ILayerMasking::UseMasking 的流内偏移及原始位模式。
    pub masking_empty_short: Option<(usize, u16)>,
    /// 逐图层遮罩记录，顺序与原生图层遍历一致；无接口的条目不产生记录。
    pub layer_masking: Vec<(u32, LayerMasking10_1)>,
    /// 逐图层循环回退前遇到的首个障碍。
    pub layer_masking_stop: Option<String>,
    /// 逐图层遮罩循环完整消费后读取的 Map 字段。
    pub post_masking: Option<PostMaskingMapFields10_1>,
    /// Map 版本 33 起的 IUnknown 集合、LONG 和对象槽。
    pub persist_collections: Option<MapPersistCollections10_1>,
    /// 版本 34 起的已确认字段及未读原因。
    pub late_tail: Option<LateMapTail10_1>,
}

impl SuffixReader<'_> {
    pub(super) fn read_post_border(&mut self, result: &mut MapSuffix10_1) {
        if self.version < 7 || result.post_illumination_border.is_none() {
            return;
        }
        let tail = &mut result.post_border_tail;
        self.read_layer_and_extent(tail);
        self.read_transformations(tail);
        self.read_overposter(tail);
        self.read_scale_fields(tail);
        self.read_masking_and_collections(tail, &result.layer_list);
    }

    // 标量按阶段依次提交。短读时不推进游标，也不进入下一阶段。
    fn read_scalar<T, const N: usize>(
        &mut self,
        stage: u8,
        field: &mut Option<(usize, T)>,
        decode: fn([u8; N]) -> T,
    ) {
        if (stage == 0 && self.stop == Some(MapSuffixStop::AfterNullBorder))
            || self.stop == Some(MapSuffixStop::AfterBorderTail { stage })
        {
            let mut candidate = self.trial.clone();
            let offset = candidate.position();
            if let Ok(bytes) = candidate.read_bytes(N) {
                *field = Some((offset, decode(bytes.try_into().expect("固定长度"))));
                self.trial = candidate;
                self.stop = Some(MapSuffixStop::AfterBorderTail { stage: stage + 1 });
            }
        }
    }

    fn read_layer_and_extent(&mut self, post_border_tail: &mut PostBorderTail10_1) {
        let version = self.version;
        let max_bytes = self.max_bytes;
        self.read_scalar(0, &mut post_border_tail.short_308, u16::from_le_bytes);
        if matches!(self.stop, Some(MapSuffixStop::AfterBorderTail { stage: 1 })) {
            use crate::layers::layer_list::read_complete_layer_body_10_1;

            let mut candidate = self.trial.clone();
            let mut refs = self.trial_table.clone();
            let offset = candidate.position();
            if let Ok(entry) = read_object_entry_10_1(&mut candidate, &mut refs)
                && let Ok(parsed) = match entry {
                    ObjectEntry10_1::Null => Ok(None),
                    ObjectEntry10_1::BackReference { key, .. }
                        if refs.registered_class(key).is_some_and(|class| {
                            known_layer_masking_support_10_1(&class)
                                != LayerMaskingSupport10_1::Unresolved
                        }) =>
                    {
                        Ok(None)
                    }
                    ObjectEntry10_1::NewObject { class_id, .. } => {
                        // Map::Load 0x79400071 请求 ILayer，普通对象头后紧接类体。
                        read_complete_layer_body_10_1(
                            &mut candidate,
                            class_id,
                            max_bytes,
                            &mut refs,
                        )
                        .map(|body| Some(Box::new(body)))
                    }
                    _ => Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Map +0x30c 图层类尚未支持",
                    )),
                }
            {
                self.trial = candidate;
                self.trial_table = refs;
                post_border_tail.layer_30c = Some(ObjectSlot10_1 { offset, entry });
                post_border_tail.layer_30c_parsed = parsed;
                self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 2 });
            }
        }
        self.read_scalar(2, &mut post_border_tail.short_310, u16::from_le_bytes);
        if matches!(self.stop, Some(MapSuffixStop::AfterBorderTail { stage: 3 })) {
            let mut candidate = self.trial.clone();
            let mut refs = self.trial_table.clone();
            let offset = candidate.position();
            if let Ok(entry) = read_object_entry_10_1(&mut candidate, &mut refs)
                && let Ok(parsed) = match entry {
                    ObjectEntry10_1::Null => Ok(None),
                    ObjectEntry10_1::BackReference { key, .. }
                        if refs.registered_class(key) == Some(ENVELOPE_CLASS_ID) =>
                    {
                        Ok(None)
                    }
                    ObjectEntry10_1::NewObject {
                        class_id: ENVELOPE_CLASS_ID,
                        key,
                    } => read_keyed_envelope_body_10_1(&mut candidate, max_bytes, &mut refs, key)
                        .map(Some),
                    _ => Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "Map 边框后的 Envelope 对象类尚未支持",
                    )),
                }
            {
                self.trial = candidate;
                self.trial_table = refs;
                post_border_tail.envelope_314 = Some(ObjectSlot10_1 { offset, entry });
                post_border_tail.envelope_314_parsed = parsed;
                self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 4 });
            }
        }
        self.read_scalar(4, &mut post_border_tail.short_318, u16::from_le_bytes);
        self.read_scalar(5, &mut post_border_tail.short_31a, u16::from_le_bytes);
        self.read_scalar(6, &mut post_border_tail.double_bits, u64::from_le_bytes);
        if version >= 8 {
            self.read_scalar(7, &mut post_border_tail.int_1a4, u32::from_le_bytes);
            self.read_scalar(8, &mut post_border_tail.int_1a8, u32::from_le_bytes);
        }
        if version >= 9 {
            self.read_scalar(9, &mut post_border_tail.temporary_short, u16::from_le_bytes);
        }
        if version >= 10 {
            self.read_scalar(
                10,
                &mut post_border_tail.temporary_double_bits,
                u64::from_le_bytes,
            );
        }
    }

    fn read_transformations(&mut self, post_border_tail: &mut PostBorderTail10_1) {
        let version = self.version;
        let max_bytes = self.max_bytes;
        if version >= 12
            && matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 11 })
            )
        {
            let mut candidate = self.trial.clone();
            let offset = candidate.position();
            if let Ok(count) = read_loop_count(&mut candidate, "坐标变换", max_bytes) {
                self.trial = candidate;
                post_border_tail.transformation_count = Some((offset, count));
                self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 12 });
            }
        }
        if let Some((_, count)) = post_border_tail.transformation_count {
            for index in 0..count {
                let mut candidate = self.trial.clone();
                let offset = candidate.position();
                let Ok(prefix) = (version >= 14).then(|| candidate.read_u32_le()).transpose()
                else {
                    break;
                };
                self.trial = candidate;
                if index == 0 {
                    post_border_tail.first_transformation_prefix =
                        prefix.map(|value| (offset, value));
                }
                post_border_tail
                    .transformations
                    .push(MapTransformation10_1 {
                        offset,
                        prefix,
                        object: None,
                        body: None,
                    });
                self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 13 });
                let mut candidate = self.trial.clone();
                let mut candidate_table = self.trial_table.clone();
                let object_offset = candidate.position();
                let Ok(entry) = read_object_entry_10_1(&mut candidate, &mut candidate_table) else {
                    break;
                };
                let body = match entry {
                    ObjectEntry10_1::Null => None,
                    ObjectEntry10_1::BackReference { key, .. }
                        if candidate_table
                            .registered_class(key)
                            .is_some_and(supports_geo_transformation_body_10_1) =>
                    {
                        None
                    }
                    ObjectEntry10_1::NewObject { class_id, .. }
                        if supports_geo_transformation_body_10_1(class_id) =>
                    {
                        let Ok(body) =
                            read_geo_transformation_body_10_1(&mut candidate, class_id, max_bytes)
                        else {
                            break;
                        };
                        Some(body)
                    }
                    _ => break,
                };
                let item = post_border_tail
                    .transformations
                    .last_mut()
                    .expect("已添加条目");
                item.object = Some(ObjectSlot10_1 {
                    offset: object_offset,
                    entry,
                });
                item.body = body;
                self.trial = candidate;
                self.trial_table = candidate_table;
            }
            if post_border_tail.transformations.len() == count as usize
                && post_border_tail
                    .transformations
                    .iter()
                    .all(|item| item.object.is_some())
            {
                self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 14 });
            }
        }
        if version >= 13 {
            self.read_scalar(
                14,
                &mut post_border_tail.post_transform_double_bits,
                u64::from_le_bytes,
            );
        }
        // 原生 0x79400301 和 0x7940032b 分别检查 short 与 IBackground 的版本门。
        if version >= 15 {
            self.read_scalar(
                15,
                &mut post_border_tail.post_transform_short,
                u16::from_le_bytes,
            );
        }
        if version >= 16
            && matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 16 })
            )
        {
            let offset = self.trial.position();
            post_border_tail.post_transform_background = read_map_decor_slot_10_1(
                &mut self.trial,
                &mut self.trial_table,
                max_bytes,
                DecorKind10_1::Background,
            )
            .ok()
            .flatten()
            .map(|slot| (offset, slot));
            post_border_tail.post_transform_null_background = post_border_tail
                .post_transform_background
                .as_ref()
                .and_then(|(offset, slot)| {
                    matches!(slot, DecorSlot10_1::Null).then_some(ObjectSlot10_1 {
                        offset: *offset,
                        entry: ObjectEntry10_1::Null,
                    })
                });
            if post_border_tail.post_transform_background.is_some() {
                self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 17 });
            }
        }
    }

    fn read_overposter(&mut self, post_border_tail: &mut PostBorderTail10_1) {
        let version = self.version;
        let max_bytes = self.max_bytes;
        if matches!(
            (version, self.stop),
            (7, Some(MapSuffixStop::AfterBorderTail { stage: 7 }))
                | (8, Some(MapSuffixStop::AfterBorderTail { stage: 9 }))
                | (9, Some(MapSuffixStop::AfterBorderTail { stage: 10 }))
                | (10 | 11, Some(MapSuffixStop::AfterBorderTail { stage: 11 }))
                | (12, Some(MapSuffixStop::AfterBorderTail { stage: 14 }))
                | (13 | 14, Some(MapSuffixStop::AfterBorderTail { stage: 15 }))
                | (15, Some(MapSuffixStop::AfterBorderTail { stage: 16 }))
                | (16 | 18, Some(MapSuffixStop::AfterBorderTail { stage: 17 }))
        ) {
            self.stop = Some(MapSuffixStop::Complete);
        }
        if (19..=22).contains(&version)
            && matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 17 })
            )
        {
            let mut candidate = self.trial.clone();
            let mut staged = self.trial_table.clone();
            if let Ok(annotate_map) =
                read_legacy_annotate_map(&mut candidate, max_bytes, &mut staged)
            {
                self.trial = candidate;
                self.trial_table = staged;
                post_border_tail.legacy_annotate_map = Some(annotate_map);
                self.stop = Some(MapSuffixStop::Complete);
            }
        }
        if matches!(
            self.stop,
            Some(MapSuffixStop::AfterBorderTail { stage: 17 })
        ) && version >= 23
        {
            let mut candidate = self.trial.clone();
            let mut candidate_table = self.trial_table.clone();
            let offset = candidate.position();
            if let Ok(entry) = read_object_entry_10_1(&mut candidate, &mut candidate_table) {
                let slot = ObjectSlot10_1 { offset, entry };
                match entry {
                    ObjectEntry10_1::Null => {
                        post_border_tail.post_transform_null_object = Some(slot);
                        self.trial = candidate;
                        self.trial_table = candidate_table;
                        self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 18 });
                    }
                    ObjectEntry10_1::BackReference { key, .. }
                        if matches!(
                            candidate_table.registered_class(key),
                            Some(
                                BASIC_OVERPOSTER_PROPERTIES_CLASS_ID
                                    | MAPLEX_OVERPOSTER_PROPERTIES_CLASS_ID
                            )
                        ) =>
                    {
                        post_border_tail.post_transform_overposter_reference = Some(slot);
                        self.trial = candidate;
                        self.trial_table = candidate_table;
                        self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 18 });
                    }
                    ObjectEntry10_1::NewObject {
                        class_id: MAPLEX_OVERPOSTER_PROPERTIES_CLASS_ID,
                        ..
                    } => {
                        if let Ok(body) = read_maplex_overposter_properties(
                            &mut candidate,
                            max_bytes,
                            &mut candidate_table,
                        ) {
                            post_border_tail.post_transform_maplex = Some((slot, Box::new(body)));
                            self.trial = candidate;
                            self.trial_table = candidate_table;
                            self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 18 });
                        }
                    }
                    ObjectEntry10_1::NewObject { class_id, .. }
                        if class_id == BASIC_OVERPOSTER_PROPERTIES_CLASS_ID =>
                    {
                        if let Ok(body) = read_basic_overposter_properties_10_1(
                            &mut candidate,
                            max_bytes,
                            &mut candidate_table,
                        ) {
                            post_border_tail.post_transform_overposter = Some((slot, body));
                            self.trial = candidate;
                            self.trial_table = candidate_table;
                            self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 18 });
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn read_scale_fields(&mut self, post_border_tail: &mut PostBorderTail10_1) {
        let version = self.version;
        let max_bytes = self.max_bytes;
        if version >= 24 {
            self.read_scalar(18, &mut post_border_tail.short_32a, u16::from_le_bytes);
            self.read_scalar(
                19,
                &mut post_border_tail.double_320_bits,
                u64::from_le_bytes,
            );
            self.read_scalar(20, &mut post_border_tail.short_328, u16::from_le_bytes);
        }
        if version >= 26 {
            for (index, stage) in [(0, 21), (1, 22), (2, 24), (3, 25)] {
                if matches!(self.stop, Some(MapSuffixStop::AfterBorderTail { stage: s }) if s == stage)
                {
                    let mut candidate = self.trial.clone();
                    let mut candidate_table = self.trial_table.clone();
                    let offset = candidate.position();
                    if let Ok(entry) = read_object_entry_10_1(&mut candidate, &mut candidate_table)
                    {
                        let body = match entry {
                            ObjectEntry10_1::Null => Some(None),
                            ObjectEntry10_1::BackReference { key, .. }
                                if candidate_table.registered_class(key)
                                    == Some(ENVELOPE_CLASS_ID) =>
                            {
                                Some(None)
                            }
                            ObjectEntry10_1::NewObject {
                                class_id: ENVELOPE_CLASS_ID,
                                key,
                            } => read_keyed_envelope_body_10_1(
                                &mut candidate,
                                max_bytes,
                                &mut candidate_table,
                                key,
                            )
                            .ok()
                            .map(Some),
                            _ => None,
                        };
                        if let Some(body) = body {
                            post_border_tail.scale_envelopes[index] =
                                Some(ObjectSlot10_1 { offset, entry });
                            post_border_tail.scale_envelope_bodies[index] = body;
                            self.trial = candidate;
                            self.trial_table = candidate_table;
                            self.stop = Some(MapSuffixStop::AfterBorderTail { stage: stage + 1 });
                        }
                    }
                }
                if index == 1 {
                    self.read_scalar(
                        23,
                        &mut post_border_tail.scale_double_2b8_bits,
                        u64::from_le_bytes,
                    );
                }
            }
            self.read_scalar(
                26,
                &mut post_border_tail.scale_double_2d8_bits,
                u64::from_le_bytes,
            );
        }
        if version >= 27 {
            for index in 0..8 {
                let stage = 27 + index as u8;
                if matches!(self.stop, Some(MapSuffixStop::AfterBorderTail { stage: s }) if s == stage)
                {
                    let mut candidate = self.trial.clone();
                    let offset = candidate.position();
                    if let Ok(value) = candidate.read_u32_le() {
                        post_border_tail.scale_ints[index] = Some((offset, value));
                        self.trial = candidate;
                        self.stop = Some(MapSuffixStop::AfterBorderTail { stage: stage + 1 });
                    }
                }
            }
        }
        // 0x7940078c 之后的持久化字段按版本启用；未进入下一版本门即读完。
        if matches!(
            (version, self.stop),
            (23, Some(MapSuffixStop::AfterBorderTail { stage: 18 }))
                | (24 | 25, Some(MapSuffixStop::AfterBorderTail { stage: 21 }))
                | (26, Some(MapSuffixStop::AfterBorderTail { stage: 27 }))
                | (27, Some(MapSuffixStop::AfterBorderTail { stage: 35 }))
        ) {
            self.stop = Some(MapSuffixStop::Complete);
        }
    }

    fn read_masking_and_collections(
        &mut self,
        post_border_tail: &mut PostBorderTail10_1,
        layer_list: &LayerList10_1,
    ) {
        let version = self.version;
        let max_bytes = self.max_bytes;
        if version >= 28 {
            if matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 35 })
            ) {
                let mut candidate = self.trial.clone();
                let offset = candidate.position();
                if let Ok(version) = read_masking_version_10_1(&mut candidate) {
                    post_border_tail.masking_version = Some((offset, version));
                    self.trial = candidate;
                    self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 36 });
                }
            }
            if matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 36 })
            ) {
                let mut candidate = self.trial.clone();
                let offset = candidate.position();
                if let Ok(count) = read_masking_count_10_1(&mut candidate, max_bytes) {
                    post_border_tail.masking_count = Some((offset, count));
                    self.trial = candidate;
                    self.stop = Some(MapSuffixStop::AfterBorderTail { stage: 37 });
                }
            }
            if matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 37 })
            ) {
                let mut candidate = self.trial.clone();
                let mut candidate_table = self.trial_table.clone();
                let version = post_border_tail.masking_version.unwrap().1;
                let count = post_border_tail.masking_count.unwrap().1.max(0) as usize;
                if let Ok(entries) = read_entries_10_1(
                    &mut candidate,
                    max_bytes,
                    &mut candidate_table,
                    version,
                    count,
                ) {
                    post_border_tail.masking_entries = Some(entries);
                    self.trial = candidate;
                    self.trial_table = candidate_table;
                }
            }
            if post_border_tail.masking_entries.is_some() {
                self.read_scalar(
                    37,
                    &mut post_border_tail.masking_empty_short,
                    u16::from_le_bytes,
                );
            }
            // 原生 Map 0x79403d50 遍历与写图层列表相同的数组。
            if matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 38 })
            ) {
                let mut candidate = self.trial.clone();
                let mut candidate_refs = self.trial_table.clone();
                let records = read_map_layer_masking_10_1(
                    &mut candidate,
                    max_bytes,
                    &mut candidate_refs,
                    layer_list,
                    version,
                );
                match records {
                    Err(reason) => post_border_tail.layer_masking_stop = Some(reason),
                    Ok(records) => {
                        let fields = (version >= 29)
                            .then(|| {
                                read_post_masking_map_fields_10_1(
                                    &mut candidate,
                                    version,
                                    max_bytes,
                                )
                            })
                            .transpose();
                        if let Ok(fields) = fields {
                            self.trial = candidate;
                            self.trial_table = candidate_refs;
                            post_border_tail.layer_masking = records;
                            post_border_tail.post_masking = fields;
                            // 版本 28..=32 的后续分支不消费持久化字段。
                            self.stop = Some(if version <= 32 {
                                MapSuffixStop::Complete
                            } else {
                                MapSuffixStop::AfterBorderTail { stage: 39 }
                            });
                        }
                    }
                }
            }
            if matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 39 })
            ) && let Ok(collections) = read_map_persist_collections_before_v34_10_1(
                &mut self.trial,
                max_bytes,
                &mut self.trial_table,
                version,
            ) {
                if collections.stop.is_none() {
                    self.stop = Some(if version == 33 {
                        MapSuffixStop::Complete
                    } else {
                        MapSuffixStop::AfterBorderTail { stage: 40 }
                    });
                }
                post_border_tail.persist_collections = Some(collections);
            }
            if matches!(
                self.stop,
                Some(MapSuffixStop::AfterBorderTail { stage: 40 })
            ) && let Ok(fields) =
                read_map_late_tail_10_1(&mut self.trial, &mut self.trial_table, max_bytes, version)
            {
                if fields.stop.is_none() {
                    self.stop = Some(MapSuffixStop::Complete);
                }
                post_border_tail.late_tail = Some(fields);
            }
        }
    }
}
