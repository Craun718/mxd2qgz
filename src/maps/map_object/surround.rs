//! 地图装饰物循环与对象体分派。

use super::*;
use crate::layers::layer_list::class_id_hex;
use crate::maps::map_surround::{
    LEGEND_CLASS_ID, LegendPrefix10_1, LegendStop10_1, read_legend_prefix_10_1,
};
use crate::maps::map_surround_family::{
    ALTERNATING_SCALEBAR_CLASS_ID, DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID, FamilyStop10_1,
    HOLLOW_SCALEBAR_CLASS_ID, MAP_TITLE_CLASS_ID, MARKER_NORTH_ARROW_CLASS_ID, MapTitleBody10_1,
    MarkerNorthArrowBody10_1, SCALE_LINE_CLASS_ID, SCALE_TEXT_CLASS_ID, SCALEBAR_CLASS_ID,
    SINGLE_DIVISION_SCALEBAR_CLASS_ID, STEPPED_SCALE_LINE_CLASS_ID, ScaleLineBody10_1,
    ScaleLineStop10_1, ScaleTextBody10_1, ScalebarBody10_1, ScalebarSubclassBody10_1,
    ScalebarSubclassKind10_1, read_map_title_body_10_1, read_marker_north_arrow_body_10_1,
    read_scale_line_10_1, read_scale_text_body_10_1, read_scalebar_body_10_1,
    read_scalebar_subclass_body_10_1, read_stepped_scale_line_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1};
use crate::storage::object_stream::read_header_10_1;
use crate::stream::reader::Reader;

/// MapSurround 循环条目中已整体消费的元素体。
///
/// C 轮接线起 MapSurround 装饰物族（MapTitle/Scalebar/ScaleText/
/// MarkerNorthArrow + 四个比例尺子类）经 map_surround_family 读取器整体
/// 消费；体内停止经 [`MapSuffixStop::MapSurroundFamilyBody`] 透传。
#[derive(Debug, Clone, PartialEq)]
pub enum MapSurroundElement10_1 {
    /// Legend 已确认前缀（Legend 前缀读取器在 ILegendFormat / ILegendItem
    /// 新对象等体内停止点停止时 `stop` 携带原因；此时后缀循环不继续）。
    Legend(Box<LegendPrefix10_1>),
    /// MapTitle（体完全闭合：自身版本 + 共同前缀）。
    MapTitle(Box<MapTitleBody10_1>),
    /// Scalebar（体内停止经其 `stop` 字段携带）。
    Scalebar(Box<ScalebarBody10_1>),
    /// ScaleText（体内停止经其 `stop` 字段携带）。
    ScaleText(Box<ScaleTextBody10_1>),
    /// MarkerNorthArrow（体内停止经其 `stop` 字段携带）。
    MarkerNorthArrow(Box<MarkerNorthArrowBody10_1>),
    /// 四个比例尺子类之一（Hollow/SingleDivision/Alternating/
    /// DoubleAlternating；体内停止经 `body.stop` 携带）。
    ScalebarSubclass(ScalebarSubclassElement10_1),
    /// ScaleLine 或 SteppedScaleLine。
    ScaleLine(Box<ScaleLineBody10_1>),
}

/// 比例尺子类条目的体与类身份（四类共享同一读取器，按流内类标识区分）。
#[derive(Debug, Clone, PartialEq)]
pub struct ScalebarSubclassElement10_1 {
    /// 子类种类（按对象头类标识映射）。
    pub kind: ScalebarSubclassKind10_1,
    /// 已读取体。
    pub body: ScalebarSubclassBody10_1,
}

impl SuffixReader<'_> {
    pub(super) fn read_surrounds(&mut self, result: &mut MapSuffix10_1) -> io::Result<()> {
        let max_bytes = self.max_bytes;
        if self.stop.is_none() {
            // 3. MapSurround 计数 + 循环（请求 IID {FE3115E9-…}；样本计数 0）。
            //    Legend 新对象经 map_surround 读取器解析其已确认前缀；体完整消费
            //    时循环继续，其余类或体内停止在该条目处停止。
            let count = read_loop_count(&mut self.trial, "MapSurround", max_bytes)?;
            result.map_surround_count = Some(count);
            for index in 0..usize::try_from(count).expect("计数已确认为非负") {
                let before_slot = self.trial.clone();
                let offset = self.trial.position();
                let entry = crate::storage::object_refs::classify_object_header_10_1(
                    read_header_10_1(&mut self.trial)?,
                    &self.trial_table,
                );
                let mut parsed_element = None;
                let mut fully_consumed = false;
                let mut family_stop = None;
                if let ObjectEntry10_1::NewObject { class_id, key } = entry
                    && supports_map_surround_class(class_id)
                {
                    let mut staged = self.trial_table.clone();
                    staged.register_new_class(key, class_id);
                    if let Ok((body, body_stop)) = read_map_surround_body_10_1(
                        class_id,
                        key,
                        &mut self.trial,
                        max_bytes,
                        &mut staged,
                    ) {
                        fully_consumed = body_stop.is_none();
                        if fully_consumed {
                            self.trial_table = staged;
                        }
                        match body_stop {
                            Some(SurroundBodyStop10_1::Family(reason)) => {
                                family_stop = Some(reason)
                            }
                            Some(SurroundBodyStop10_1::ScaleLine(reason)) => {
                                self.stop = Some(MapSuffixStop::ScaleLineBody { index, reason })
                            }
                            _ => {}
                        }
                        parsed_element = Some(body);
                    }
                }
                let unresolved = match &entry {
                    ObjectEntry10_1::NewObject { class_id, key } => Some((*class_id, *key)),
                    ObjectEntry10_1::BackReference { class_id, key }
                        if !self
                            .trial_table
                            .registered_class(*key)
                            .is_some_and(supports_map_surround_class) =>
                    {
                        self.trial = before_slot;
                        Some((*class_id, *key))
                    }
                    _ => None,
                };
                result.map_surround_parsed.push(parsed_element);
                result.map_surrounds.push(ObjectSlot10_1 { offset, entry });
                if self.stop.is_some() {
                    break;
                }
                if !fully_consumed {
                    if let Some((class_id, key)) = unresolved {
                        self.stop = Some(match family_stop {
                            // 族内读取器已定位的体内停止：透传原因（游标停在
                            // 其停止点）。
                            Some(reason) => MapSuffixStop::MapSurroundFamilyBody {
                                index,
                                offset,
                                class_id,
                                key,
                                reason,
                            },
                            None => MapSuffixStop::MapSurroundBody {
                                index,
                                offset,
                                class_id,
                                key,
                            },
                        });
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}

/// MapSurround 独立对象体的停止原因；宿主决定停止时是否提交前缀。
#[derive(Debug, Clone, PartialEq)]
pub(in crate::maps) enum SurroundBodyStop10_1 {
    Legend(LegendStop10_1),
    Family(FamilyStop10_1),
    ScaleLine(ScaleLineStop10_1),
}

pub(in crate::maps) fn supports_map_surround_class(class_id: [u8; 16]) -> bool {
    matches!(
        class_id,
        LEGEND_CLASS_ID
            | MAP_TITLE_CLASS_ID
            | SCALEBAR_CLASS_ID
            | SCALE_TEXT_CLASS_ID
            | MARKER_NORTH_ARROW_CLASS_ID
            | SCALE_LINE_CLASS_ID
            | STEPPED_SCALE_LINE_CLASS_ID
    ) || scalebar_subclass_kind(&class_id).is_some()
}

/// 允许 Map 和 PageLayout 使用同一套装饰物类读取器。
pub(in crate::maps) fn read_map_surround_body_10_1(
    class_id: [u8; 16],
    key: u32,
    reader: &mut Reader<'_>,
    limit: usize,
    refs: &mut RefTable10_1,
) -> io::Result<(MapSurroundElement10_1, Option<SurroundBodyStop10_1>)> {
    use MapSurroundElement10_1 as Element;
    use SurroundBodyStop10_1 as Stop;
    let (element, stop) = match class_id {
        LEGEND_CLASS_ID => {
            let body = read_legend_prefix_10_1(reader, limit, refs)?;
            let stop =
                (body.stop != LegendStop10_1::Completed).then(|| Stop::Legend(body.stop.clone()));
            (Element::Legend(Box::new(body)), stop)
        }
        MAP_TITLE_CLASS_ID => {
            let body = read_map_title_body_10_1(reader, limit, refs, key)?;
            (Element::MapTitle(Box::new(body)), None)
        }
        SCALEBAR_CLASS_ID => {
            let body = read_scalebar_body_10_1(reader, limit, refs, key)?;
            let stop = body.stop.map(Stop::Family);
            (Element::Scalebar(Box::new(body)), stop)
        }
        SCALE_TEXT_CLASS_ID => {
            let body = read_scale_text_body_10_1(reader, limit, refs, key)?;
            let stop = body.stop.map(Stop::Family);
            (Element::ScaleText(Box::new(body)), stop)
        }
        MARKER_NORTH_ARROW_CLASS_ID => {
            let body = read_marker_north_arrow_body_10_1(reader, limit, refs, key)?;
            let stop = body.stop.map(Stop::Family);
            (Element::MarkerNorthArrow(Box::new(body)), stop)
        }
        SCALE_LINE_CLASS_ID | STEPPED_SCALE_LINE_CLASS_ID => {
            let read = if class_id == SCALE_LINE_CLASS_ID {
                read_scale_line_10_1
            } else {
                read_stepped_scale_line_10_1
            };
            let body = read(reader, limit, refs, key)?;
            let stop = body.stop.map(Stop::ScaleLine);
            (Element::ScaleLine(Box::new(body)), stop)
        }
        _ => {
            let Some(kind) = scalebar_subclass_kind(&class_id) else {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "未支持的 IMapSurround 类 {}，键 {key}",
                        class_id_hex(&class_id)
                    ),
                ));
            };
            let body = read_scalebar_subclass_body_10_1(reader, limit, refs, key, kind)?;
            let stop = body.stop.map(Stop::Family);
            (
                Element::ScalebarSubclass(ScalebarSubclassElement10_1 { kind, body }),
                stop,
            )
        }
    };
    Ok((element, stop))
}

/// 按流内类标识映射比例尺子类种类（C 轮接线；四类常量与映射依据
/// docs/arcmap-10.1-legend-family.md）。
pub(in crate::maps) fn scalebar_subclass_kind(
    class_id: &[u8; 16],
) -> Option<ScalebarSubclassKind10_1> {
    if *class_id == HOLLOW_SCALEBAR_CLASS_ID {
        Some(ScalebarSubclassKind10_1::Hollow)
    } else if *class_id == SINGLE_DIVISION_SCALEBAR_CLASS_ID {
        Some(ScalebarSubclassKind10_1::SingleDivision)
    } else if *class_id == ALTERNATING_SCALEBAR_CLASS_ID {
        Some(ScalebarSubclassKind10_1::Alternating)
    } else if *class_id == DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID {
        Some(ScalebarSubclassKind10_1::DoubleAlternating)
    } else {
        None
    }
}
