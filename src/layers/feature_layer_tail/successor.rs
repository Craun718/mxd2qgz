//! 要素图层后继字段按流顺序读取，全部阶段共用一次试读与登记表提交。

use super::*;
use crate::layers::annotate_props::{
    ANNOTATE_PROPS_COLLECTION_CLASS_ID, read_annotate_props_collection_body_10_1,
};
use crate::layers::feature_id_set::{FEATURE_ID_SET_CLASS_ID, read_feature_id_set_body_10_1};
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::objects::hyperlink::{HYPERLINK_CLASS_ID, read_hyperlink_body_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;

mod display;
mod extensions;
mod selection;
mod time;

struct SuccessorReader<'a, 'data> {
    origin: &'a Reader<'data>,
    trial: Reader<'data>,
    staged_table: RefTable10_1,
    max_bytes: usize,
    fl_version: u16,
    stop: Option<SuccessorStop10_1>,
}

/// 从渲染器槽 +0x144 原样 GUID 之后的位置读取 10.1 FeatureLayer 后继字段
/// 段，失败时不推进游标、不修改登记表。
///
/// 起点约定：调用者已读取 +0x144 的 16 字节 GUID（`fl_version` 为
/// FeatureLayer 体首的架构版本，用于 FieldInfo 条目名的版本 >5 门）。
/// IHyperlink 循环与 FieldInfo 循环的新对象、IColor 槽非 RgbColor 新对象、
/// FieldInfo 体内未知 NumericFormat 族对象均为成功停止（游标回退到该条目/
/// 槽位起点，该键不保留；FieldInfo 体内停止传播为
/// [`SuccessorStop10_1::FieldInfoBody`]，游标停在内层停止点）。截断、版本
/// 超限、字符串超限为错误（游标与登记表不动）。
pub fn read_feature_layer_successor_10_1(
    reader: &mut Reader<'_>,
    fl_version: u16,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<FeatureLayerSuccessor10_1> {
    let mut trial = reader.clone();

    // ①-④ 标量段：String +0x154、double ×2、short +0x168。
    let string_154 = read_string_10_1(&mut trial, max_bytes)?;
    let double_158 = trial.read_f64_le()?;
    let double_160 = trial.read_f64_le()?;
    let short_168 = trial.read_u16_le()? as i16;

    // 登记表副本：循环与槽位登记先发生在副本上，整体成功才随外层提交。
    let mut staged_table = table.clone();

    // ⑤ IHyperlink 计数循环：已知类读对象体，空标记和回引各计一项。
    let hyperlink_count = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let mut hyperlinks = Vec::new();
    let mut stop = None;
    for index in 0..hyperlink_count.max(0) as usize {
        let item_offset = trial.position();
        let pre_item_table = staged_table.clone();
        match read_object_entry_10_1(&mut trial, &mut staged_table)? {
            ObjectEntry10_1::Null => hyperlinks.push(HyperlinkSlot10_1::Null),
            ObjectEntry10_1::BackReference { class_id, key } => {
                hyperlinks.push(HyperlinkSlot10_1::BackReference { class_id, key });
            }
            // 接线轮：Hyperlink coclass（{3036D35E-…}，C++ FeatureHyperlink）
            // 新对象整体解析其体（证据与接入方式见
            // docs/arcmap-10.1-hyperlink.md「接线建议」——与 FieldInfo 条目
            // 分派同构；体内无停止点，失败即整体报错；键已登记）。其余类维
            // 持既有停止回退。
            ObjectEntry10_1::NewObject { class_id, key } if class_id == HYPERLINK_CLASS_ID => {
                let body = read_hyperlink_body_10_1(&mut trial, max_bytes, &mut staged_table, key)?;
                hyperlinks.push(HyperlinkSlot10_1::Hyperlink(Box::new(body)));
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                stop = Some(SuccessorStop10_1::HyperlinkNewObject {
                    class_id,
                    key,
                    index,
                });
                trial = reposition_to(reader, item_offset);
                staged_table = pre_item_table;
            }
        }
        if stop.is_some() {
            break;
        }
    }

    // ⑥ IColor 槽：五类闭合颜色经对象层颜色槽位分派整体解析；未知颜色类
    //    为停止点（分派内部回退到槽位起点、登记表不保留该键）。
    let mut color = ColorSlot10_1::Null;
    if stop.is_none() {
        match read_color_slot_10_1(&mut trial, max_bytes, &mut staged_table)? {
            ColorSlot10_1::Unsupported { class_id, key } => {
                stop = Some(SuccessorStop10_1::ColorUnsupported { class_id, key });
                color = ColorSlot10_1::Null;
            }
            other => color = other,
        }
    }

    // ⑦-⑨ 字符串段与 int32 +0x188（前置停止时不读取）。
    let mut string_1a8 = String::new();
    let mut string_184 = String::new();
    let mut int32_188 = 0;
    let mut field_info_count = 0;
    let mut field_infos = Vec::new();
    if stop.is_none() {
        string_1a8 = read_string_10_1(&mut trial, max_bytes)?;
        string_184 = read_string_10_1(&mut trial, max_bytes)?;
        int32_188 = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());

        // ⑩ FieldInfo 计数循环：条目 = [（版本 >5）String 名 + FieldInfo
        //    对象]。原生架构版本 ≤5 的名字从要素类模式接口推导，流内无名字
        //    段（汇编 `0x6f6e9c91` 门）。
        field_info_count = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
        for index in 0..field_info_count.max(0) as usize {
            let name = if fl_version > 5 {
                Some(read_string_10_1(&mut trial, max_bytes)?)
            } else {
                None
            };
            let item_offset = trial.position();
            let pre_item_table = staged_table.clone();
            let slot = match read_object_entry_10_1(&mut trial, &mut staged_table)? {
                ObjectEntry10_1::Null => FieldInfoEntry10_1::Null,
                ObjectEntry10_1::BackReference { class_id, key } => {
                    FieldInfoEntry10_1::BackReference { class_id, key }
                }
                ObjectEntry10_1::NewObject { class_id, key } if class_id == FIELD_INFO_CLASS_ID => {
                    let body =
                        read_field_info_body_10_1(&mut trial, max_bytes, &mut staged_table, key)?;
                    if let Some(inner) = body.stop {
                        stop = Some(SuccessorStop10_1::FieldInfoBody(inner));
                    }
                    FieldInfoEntry10_1::FieldInfo(Box::new(body))
                }
                ObjectEntry10_1::NewObject { class_id, key } => {
                    stop = Some(SuccessorStop10_1::FieldInfoEntryUnsupported {
                        class_id,
                        key,
                        index,
                    });
                    trial = reposition_to(reader, item_offset);
                    staged_table = pre_item_table;
                    FieldInfoEntry10_1::Null
                }
            };
            field_infos.push(FieldInfoLoopEntry10_1 { name, slot });
            if stop.is_some() {
                break;
            }
        }
    }

    let mut result = FeatureLayerSuccessor10_1 {
        string_154,
        double_158,
        double_160,
        short_168,
        hyperlink_count,
        hyperlinks,
        color,
        string_1a8,
        string_184,
        int32_188,
        field_info_count,
        field_infos,
        annotate_props: None,
        short_1bc: None,
        feature_id_set: None,
        selection_id_count: None,
        selection_ids: Vec::new(),
        short_1fe: None,
        display_filter: None,
        shorts_21c_220_21e: None,
        int32_22c: None,
        name: None,
        relationship_class_count: None,
        relationship_classes: Vec::new(),
        string_18c: None,
        envelope_1: None,
        explicit_area_of_interest: None,
        range_count: None,
        range_ids: Vec::new(),
        extension_count: None,
        extensions: Vec::new(),
        double_1e8: None,
        symbol: None,
        short_12e: None,
        int32_1f0: None,
        envelope_2: None,
        envelope_2_referenced_body: None,
        uid: None,
        string_28c: None,
        short_1d8: None,
        double_290: None,
        double_298: None,
        short_1da: None,
        int32_244: None,
        short_1be: None,
        pre_join: None,
        int32_2c0: None,
        shorts_2c4_2c6_2c8: None,
        strings_2cc_2d0_2d4_2d8: None,
        expression_props: None,
        short_300: None,
        strings_304_308_30c: None,
        legacy_scalars: None,
        legacy_time_slots: None,
        time_data: None,
        time_table_definition: None,
        time_dimension_definition: None,
        time_data_display: None,
        hot_link_expression_props: None,
        short_2ca: None,
        stop: SuccessorStop10_1::TailCompleted,
        remaining_bytes: 0,
    };
    let mut state = SuccessorReader {
        origin: reader,
        trial,
        staged_table,
        max_bytes,
        fl_version,
        stop,
    };
    state.read_annotations(&mut result)?;
    // ⑭-㊸ 后续段（ALPC 槽完整消费且无前置停止时才继续；此处之后的中途
    //    截断一律报错——对象流一旦进入本段即长度确定）。
    if state.stop.is_none() && result.short_1bc.is_some() {
        state.read_selection_and_relationships(&mut result)?;
        state.read_extensions(&mut result)?;
        state.read_display_and_expressions(&mut result)?;
        state.read_time_and_hot_link(&mut result)?;
    }
    result.stop = state.stop.unwrap_or(SuccessorStop10_1::TailCompleted);
    result.remaining_bytes = state.trial.remaining();
    *table = state.staged_table;
    *reader = state.trial;
    Ok(result)
}

impl SuccessorReader<'_, '_> {
    // ⑪-㊸ FieldInfo 循环之后的延续段（第九轮闭合）。流已耗尽（ALPC 槽
    //    对象头 16 字节无法完整读取）时保留第八轮「循环完成」停止语义；
    //    对象头可读后的中途截断一律报错（整体回退，与同读取器前段语义
    //    一致）。
    fn read_annotations(&mut self, result: &mut FeatureLayerSuccessor10_1) -> io::Result<()> {
        if self.stop.is_none() {
            if self.trial.remaining() < 16 {
                // 流在此结束：ALPC 槽对象头不可读，保留「循环完成」停止。
                self.stop = Some(SuccessorStop10_1::FieldInfoLoopCompleted);
            } else {
                // ⑪ ALPC 槽（请求 IID {1D5849F2-…}）：新对象仅支持
                //    AnnotateLayerPropertiesCollection。
                let slot_offset = self.trial.position();
                let pre_slot_table = self.staged_table.clone();
                match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                    ObjectEntry10_1::Null => {
                        result.annotate_props = Some(AnnotatePropsSlot10_1::Null);
                    }
                    ObjectEntry10_1::BackReference { class_id, key } => {
                        result.annotate_props =
                            Some(AnnotatePropsSlot10_1::BackReference { class_id, key });
                    }
                    ObjectEntry10_1::NewObject { class_id, key }
                        if class_id == ANNOTATE_PROPS_COLLECTION_CLASS_ID =>
                    {
                        let body = read_annotate_props_collection_body_10_1(
                            &mut self.trial,
                            self.max_bytes,
                            &mut self.staged_table,
                            key,
                        )?;
                        if let Some(inner) = body.stop.clone() {
                            self.stop = Some(SuccessorStop10_1::AnnotatePropsBody(inner));
                        }
                        result.annotate_props =
                            Some(AnnotatePropsSlot10_1::Collection(Box::new(body)));
                    }
                    ObjectEntry10_1::NewObject { class_id, key } => {
                        // ALPC 槽头不是 AnnotateLayerPropertiesCollection：游标
                        // 回退到槽位起点（该键不保留），并按第八轮「FieldInfo
                        // 循环完成、其后对象未闭合」语义停止（停止点相同，仅
                        // 停止原因不区分「对象流后续内容」与「未知标注类」，
                        // 与既有调用方断言兼容）。
                        self.stop = Some(SuccessorStop10_1::FieldInfoLoopCompleted);
                        let _ = (class_id, key);
                        self.trial = reposition_to(self.origin, slot_offset);
                        self.staged_table = pre_slot_table;
                        result.annotate_props = Some(AnnotatePropsSlot10_1::Null);
                    }
                }

                // ⑫ short +0x1bc（前置停止时不读取）。
                if self.stop.is_none() {
                    result.short_1bc = Some(self.trial.read_u16_le()? as i16);

                    // ⑬ FeatureIDSet 槽（请求 IID {D5BB4B87-…}）。
                    let slot_offset = self.trial.position();
                    let pre_slot_table = self.staged_table.clone();
                    match read_object_entry_10_1(&mut self.trial, &mut self.staged_table)? {
                        ObjectEntry10_1::Null => {
                            result.feature_id_set = Some(FeatureIdSetSlot10_1::Null);
                        }
                        ObjectEntry10_1::BackReference { class_id, key } => {
                            result.feature_id_set =
                                Some(FeatureIdSetSlot10_1::BackReference { class_id, key });
                        }
                        ObjectEntry10_1::NewObject { class_id, key }
                            if class_id == FEATURE_ID_SET_CLASS_ID =>
                        {
                            let body = read_feature_id_set_body_10_1(
                                &mut self.trial,
                                &mut self.staged_table,
                                key,
                            )?;
                            result.feature_id_set =
                                Some(FeatureIdSetSlot10_1::FeatureIdSet(Box::new(body)));
                        }
                        ObjectEntry10_1::NewObject { class_id, key } => {
                            self.stop =
                                Some(SuccessorStop10_1::FeatureIdSetUnsupported { class_id, key });
                            self.trial = reposition_to(self.origin, slot_offset);
                            self.staged_table = pre_slot_table;
                            result.feature_id_set = Some(FeatureIdSetSlot10_1::Null);
                        }
                    }
                }
            }
        }

        Ok(())
    }
}
