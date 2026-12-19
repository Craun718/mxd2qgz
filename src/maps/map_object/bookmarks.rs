//! 书签循环、书签后前导和独立表。

use super::*;
use crate::maps::map_surround::{
    AOI_BOOKMARK_CLASS_ID, AoiBookmark10_1, FEATURE_BOOKMARK_CLASS_ID, FeatureBookmark10_1,
    read_aoi_bookmark_10_1, read_feature_bookmark_10_1,
};
use crate::maps::standalone_table::{
    STANDALONE_TABLE_CLASS_ID, StandaloneTableStop10_1, read_standalone_table_prefix_10_1,
};
use crate::objects::dataset_name_more::{DatasetNameMoreSlot10_1, read_tabular_name_slot_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, read_object_entry_10_1};
use crate::storage::object_stream::{ObjectHeader, read_header_10_1};
use crate::stream::reader::Reader;

/// 书签循环条目中已整体消费的元素体（两类书签体字段序完全闭合）。
#[derive(Debug, Clone, PartialEq)]
pub enum BookmarkElement10_1 {
    /// AOIBookmark 体（位置包络 + 名称）。
    AoiBookmark(Box<AoiBookmark10_1>),
    /// FeatureBookmark 体（int32 + IName 条目 + 名称）。
    FeatureBookmark(Box<FeatureBookmark10_1>),
}

/// 普通保存路径中的书签后前导（`Map::Save 0x79401850`）。成员偏移沿用
/// 持久化子接口指针，字段保留原始存盘值。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PostBookmarkPrefix10_1 {
    pub offset: usize,
    /// Load 读入临时位置的首个 short。10.1 普通 Save 写 0xffff。
    pub leading_short: u16,
    /// IViewManager.VerboseEvents 的 short 原值。
    pub short_19c: u16,
    /// IMap.ReferenceScale。
    pub double_200: f64,
    /// IMap.UseSymbolLevels 的 short 原值。
    pub short_264: u16,
    /// IStandaloneTable 条目计数。
    pub standalone_table_count: i32,
}

impl SuffixReader<'_> {
    pub(super) fn read_bookmarks(&mut self, result: &mut MapSuffix10_1) -> io::Result<()> {
        let max_bytes = self.max_bytes;
        if self.stop.is_none() {
            // 7. 书签计数 + 循环（请求 IID {EE53528B-…}；样本计数 0）。AOI 与
            //    Feature 书签的新对象体字段序完全闭合，读取成功即循环继续；其余
            //    类或解析失败在该条目处停止。
            let count = read_loop_count(&mut self.trial, "书签", max_bytes)?;
            result.bookmark_count = Some(count);
            for index in 0..usize::try_from(count).expect("计数已确认为非负") {
                let before_slot = self.trial.clone();
                let offset = self.trial.position();
                let mut staged = None;
                let entry = match read_header_10_1(&mut self.trial)? {
                    ObjectHeader::Null => ObjectEntry10_1::Null,
                    ObjectHeader::Object { class_id, key } if self.trial_table.contains(key) => {
                        ObjectEntry10_1::BackReference { class_id, key }
                    }
                    ObjectHeader::Object { class_id, key } => {
                        let mut refs = self.trial_table.clone();
                        refs.register_new_class(key, class_id);
                        staged = Some(refs);
                        ObjectEntry10_1::NewObject { class_id, key }
                    }
                };
                let parsed_element = if let Some(refs) = staged.as_mut() {
                    match entry {
                        ObjectEntry10_1::NewObject {
                            class_id: AOI_BOOKMARK_CLASS_ID,
                            ..
                        } => read_aoi_bookmark_10_1(&mut self.trial, max_bytes, refs)
                            .ok()
                            .map(|body| BookmarkElement10_1::AoiBookmark(Box::new(body))),
                        ObjectEntry10_1::NewObject {
                            class_id: FEATURE_BOOKMARK_CLASS_ID,
                            ..
                        } => read_feature_bookmark_10_1(&mut self.trial, max_bytes, refs)
                            .ok()
                            .map(|body| BookmarkElement10_1::FeatureBookmark(Box::new(body))),
                        _ => None,
                    }
                } else {
                    None
                };
                if parsed_element.is_some()
                    && let Some(refs) = staged
                {
                    self.trial_table = refs;
                }
                let unresolved = match &entry {
                    ObjectEntry10_1::NewObject { class_id, key } => Some((*class_id, *key)),
                    ObjectEntry10_1::BackReference { class_id, key }
                        if !matches!(
                            self.trial_table.registered_class(*key),
                            Some(AOI_BOOKMARK_CLASS_ID | FEATURE_BOOKMARK_CLASS_ID)
                        ) =>
                    {
                        self.trial = before_slot;
                        Some((*class_id, *key))
                    }
                    _ => None,
                };
                let consumed = parsed_element.is_some();
                result.bookmark_parsed.push(parsed_element);
                result.bookmarks.push(ObjectSlot10_1 { offset, entry });
                if !consumed {
                    if let Some((class_id, key)) = unresolved {
                        self.stop = Some(MapSuffixStop::BookmarkBody {
                            index,
                            offset,
                            class_id,
                            key,
                        });
                        break;
                    }
                }
            }
        }

        Ok(())
    }

    pub(super) fn read_tables(&mut self, result: &mut MapSuffix10_1) {
        let version = self.version;
        let max_bytes = self.max_bytes;
        // 8. Load 在书签后读取临时 short、三个成员和表计数。普通 Save 的临时值为 0xffff。
        if self.stop.is_none() {
            let mut candidate = self.trial.clone();
            if let Ok(prefix) = read_post_bookmark_prefix(&mut candidate, max_bytes) {
                self.trial = candidate;
                self.stop = Some(MapSuffixStop::AfterPostBookmarkPrefix {
                    standalone_table_count: prefix.standalone_table_count,
                });
                result.post_bookmark = Some(prefix);
            }
        }
        if let Some(prefix) = result
            .post_bookmark
            .filter(|p| p.standalone_table_count > 0)
            && self.version >= 11
        {
            for _ in 0..prefix.standalone_table_count {
                let mut candidate = self.trial.clone();
                let mut staged = self.trial_table.clone();
                let offset = candidate.position();
                self.stop = Some(MapSuffixStop::StandaloneTableBody { offset });
                let Ok(entry) = read_object_entry_10_1(&mut candidate, &mut staged) else {
                    break;
                };
                let body = match entry {
                    ObjectEntry10_1::Null => None,
                    ObjectEntry10_1::BackReference { key, .. }
                        if staged.registered_class(key) == Some(STANDALONE_TABLE_CLASS_ID) =>
                    {
                        None
                    }
                    ObjectEntry10_1::NewObject {
                        class_id: STANDALONE_TABLE_CLASS_ID,
                        ..
                    } => {
                        let Ok(body) = read_standalone_table_prefix_10_1(
                            &mut candidate,
                            &mut staged,
                            max_bytes,
                            max_bytes,
                        ) else {
                            break;
                        };
                        Some(body)
                    }
                    _ => break,
                };
                let partial = body
                    .as_ref()
                    .is_some_and(|body| body.stop != StandaloneTableStop10_1::Complete);
                result
                    .standalone_tables
                    .push((ObjectSlot10_1 { offset, entry }, body));
                self.trial = candidate;
                self.trial_table = staged;
                if partial {
                    self.stop = Some(MapSuffixStop::StandaloneTableBody {
                        offset: self.trial.position(),
                    });
                    break;
                }
                if result.standalone_tables.len() == prefix.standalone_table_count as usize {
                    self.stop = Some(MapSuffixStop::AfterStandaloneTables);
                }
            }
        }
        if let Some(post) = result
            .post_bookmark
            .filter(|post| version < 11 && post.standalone_table_count > 0)
        {
            for _ in 0..post.standalone_table_count {
                let offset = self.trial.position();
                self.stop = Some(MapSuffixStop::LegacyTableName { offset });
                let mut candidate = self.trial.clone();
                let mut staged = self.trial_table.clone();
                let mut name_stop = None;
                let Ok(name) = read_tabular_name_slot_10_1(
                    &mut candidate,
                    max_bytes,
                    &mut staged,
                    &mut name_stop,
                ) else {
                    break;
                };
                if name_stop.is_some() || matches!(name, DatasetNameMoreSlot10_1::Null) {
                    break;
                }
                result.legacy_table_names.push((offset, name));
                self.trial = candidate;
                self.trial_table = staged;
            }
            if result.legacy_table_names.len() == post.standalone_table_count as usize {
                self.stop = Some(MapSuffixStop::AfterStandaloneTables);
            }
        }
    }
}

fn read_post_bookmark_prefix(
    trial: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<PostBookmarkPrefix10_1> {
    let offset = trial.position();
    let leading_short = trial.read_u16_le()?;
    let short_19c = trial.read_u16_le()?;
    let double_200 = trial.read_f64_le()?;
    let short_264 = trial.read_u16_le()?;
    let standalone_table_count = read_loop_count(trial, "独立表", max_bytes)?;
    Ok(PostBookmarkPrefix10_1 {
        offset,
        leading_short,
        short_19c,
        double_200,
        short_264,
        standalone_table_count,
    })
}
