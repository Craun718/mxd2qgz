//! 图层遮罩遍历和遮罩后的地图字段。

use super::*;
use crate::layers::layer_list::{
    LayerBodyPrefix10_1, LayerEntryObject, LayerList10_1, class_id_hex,
};
use crate::maps::layer_masking::{
    LayerMasking10_1, LayerMaskingSupport10_1, known_layer_masking_support_10_1,
    read_layer_masking_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;

// 只在已确认主接口及其子图层遮罩行为时消费记录。
pub(super) fn read_map_layer_masking_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    layer_list: &LayerList10_1,
    map_version: u16,
) -> Result<Vec<(u32, LayerMasking10_1)>, String> {
    use crate::maps::layer_masking::{
        LayerMaskingProbe10_1, is_unparsed_layer_without_masking_10_1, layer_masking_probe_10_1,
    };
    if layer_list.stop.is_some()
        || layer_list.active_index.is_none()
        || usize::try_from(layer_list.count) != Ok(layer_list.entries.len())
    {
        return Err("图层列表未完整读取".into());
    }
    let mut traversal = LayerMaskingTraversal {
        reader,
        refs,
        max_bytes,
        skip_top_level_basemap: layer_masking_probe_10_1(map_version as i16, true)
            == LayerMaskingProbe10_1::SkipLegacyBasemapLayer,
        known: Default::default(),
        records: Vec::new(),
    };
    for entry in &layer_list.entries {
        if let LayerEntryObject::Entry(object) = entry.object {
            // 只有已确认 QI 结果且图层列表已定位到有界体末尾，才可登记该层。
            if entry.parsed.is_none()
                && entry.body.is_some()
                && let ObjectEntry10_1::NewObject { class_id, key } = object
                && is_unparsed_layer_without_masking_10_1(class_id)
            {
                traversal.known.insert(key, (class_id, None));
                continue;
            }
            traversal.visit(object, entry.parsed.as_ref(), 0)?;
        }
    }
    Ok(traversal.records)
}

struct LayerMaskingTraversal<'a, 'data, 'body> {
    reader: &'a mut Reader<'data>,
    refs: &'a mut RefTable10_1,
    max_bytes: usize,
    skip_top_level_basemap: bool,
    // FDO、WCS 等专门读取器已经确认身份的嵌入图层可以只登记类。
    known: std::collections::HashMap<u32, ([u8; 16], Option<&'body LayerBodyPrefix10_1>)>,
    records: Vec<(u32, LayerMasking10_1)>,
}

impl<'body> LayerMaskingTraversal<'_, '_, 'body> {
    fn visit(
        &mut self,
        entry: ObjectEntry10_1,
        parsed: Option<&'body LayerBodyPrefix10_1>,
        depth: u32,
    ) -> Result<(), String> {
        use crate::layers::basemap_layer::BasemapStop10_1;
        use crate::layers::composite_graphics::CompositeGraphicsLayerStop10_1;
        use crate::layers::feature_layer::FEATURE_LAYER_CLASS_ID;
        use crate::layers::group_layer::{GROUP_LAYER_CLASS_ID, GroupLayerStop10_1};

        // 防止异常回引造成无限递归，复用 GroupLayer 读取器的深度限制。
        if depth > crate::layers::group_layer::MAX_RECURSION_DEPTH {
            return Err(format!("遮罩遍历超过深度上限：{entry:?}"));
        }
        let (class_id, key, body) = match entry {
            ObjectEntry10_1::Null => return Ok(()),
            ObjectEntry10_1::NewObject { class_id, key } => {
                let body = parsed.ok_or_else(|| {
                    format!(
                        "图层键 {key} 的类 {} 缺少可用对象体",
                        class_id_hex(&class_id)
                    )
                })?;
                self.known.insert(key, (class_id, Some(body)));
                (class_id, key, Some(body))
            }
            ObjectEntry10_1::BackReference { class_id, key } => {
                let (known_class, body) = self.known.get(&key).copied().ok_or_else(|| {
                    format!(
                        "遮罩图层回引键 {key} 未登记，类 {}",
                        class_id_hex(&class_id)
                    )
                })?;
                if class_id != known_class {
                    return Err(format!(
                        "图层回引键 {key} 与登记类不匹配，请求类 {}",
                        class_id_hex(&class_id)
                    ));
                }
                (class_id, key, body)
            }
        };
        let group = match body {
            Some(LayerBodyPrefix10_1::GroupLayer(group)) => Some(group.as_ref()),
            Some(LayerBodyPrefix10_1::ProcessLayer(process)) => Some(&process.group),
            Some(LayerBodyPrefix10_1::MosaicLayer(mosaic)) => mosaic.group.as_deref(),
            _ => None,
        };
        if let Some(group) = group {
            if group.stop != GroupLayerStop10_1::Complete
                || usize::try_from(group.child_count) != Ok(group.children.len())
            {
                return Err(format!(
                    "组图层键 {key} 的子层未完整读取，类 {}",
                    class_id_hex(&class_id)
                ));
            }
            self.read_record(key)?;
            // 聚合组通过外层键读取遮罩，再按 ICompositeLayer 顺序访问子层。
            for child in &group.children {
                self.visit_group_child(child, depth + 1)?;
            }
            return Ok(());
        }
        match body {
            Some(LayerBodyPrefix10_1::MosaicLayer(_)) => {
                return Err(format!("镶嵌图层键 {key} 缺少完整聚合组"));
            }
            Some(LayerBodyPrefix10_1::BasemapLayer(basemap))
                if basemap.stop == BasemapStop10_1::Complete =>
            {
                for &key in &basemap.feature_keys {
                    self.known
                        .entry(key)
                        .or_insert((FEATURE_LAYER_CLASS_ID, None));
                }
                if depth != 0 || !self.skip_top_level_basemap {
                    // 底图枚举的是集合中的包装层；其 QI 不转发 ILayerMasking。
                    let confirmed = basemap.sublayers.iter().all(|slot| match slot {
                        ObjectEntry10_1::NewObject { class_id, key } => {
                            matches!(*class_id, GROUP_LAYER_CLASS_ID | FEATURE_LAYER_CLASS_ID)
                                && basemap
                                    .sublayer_bodies
                                    .iter()
                                    .any(|(body_key, _)| body_key == key)
                        }
                        ObjectEntry10_1::BackReference {
                            class_id: FEATURE_LAYER_CLASS_ID,
                            key,
                        } => {
                            basemap.feature_keys.contains(key)
                                || basemap.sublayer_bodies.iter().any(|(body_key, body)| {
                                    body_key == key
                                        && matches!(
                                            body.as_ref(),
                                            LayerBodyPrefix10_1::FeatureLayer(_)
                                        )
                                })
                        }
                        ObjectEntry10_1::BackReference {
                            class_id: GROUP_LAYER_CLASS_ID,
                            key,
                        } => basemap.sublayer_bodies.iter().any(|(body_key, body)| {
                            body_key == key
                                && matches!(body.as_ref(), LayerBodyPrefix10_1::GroupLayer(_))
                        }),
                        ObjectEntry10_1::Null => true,
                        _ => false,
                    });
                    if !confirmed {
                        return Err(format!("底图图层键 {key} 的正式子层未全部确认"));
                    }
                    self.read_record(key)?;
                }
            }
            _ if known_layer_masking_support_10_1(&class_id)
                == LayerMaskingSupport10_1::Unsupported =>
            {
                match body {
                    None
                    | Some(
                        LayerBodyPrefix10_1::FeatureLayer(_)
                        | LayerBodyPrefix10_1::CadLayer(_)
                        | LayerBodyPrefix10_1::CadFeatureLayer(_)
                        | LayerBodyPrefix10_1::CadAnnotationLayer(_)
                        | LayerBodyPrefix10_1::CoverageAnnotationLayer(_)
                        | LayerBodyPrefix10_1::RasterLayer(_)
                        | LayerBodyPrefix10_1::TiledLayer(_)
                        | LayerBodyPrefix10_1::SchematicLayer(_)
                        | LayerBodyPrefix10_1::TemporalFeatureLayer(_)
                        | LayerBodyPrefix10_1::TopologyLayer(_)
                        | LayerBodyPrefix10_1::DimensionLayer(_)
                        | LayerBodyPrefix10_1::RasterCatalogLayer(_)
                        | LayerBodyPrefix10_1::RasterBasemapLayer(_)
                        | LayerBodyPrefix10_1::Graphics3d(_)
                        | LayerBodyPrefix10_1::NaLayer(_)
                        | LayerBodyPrefix10_1::WmsMapLayer(_)
                        | LayerBodyPrefix10_1::WmsGroupLayer(_)
                        | LayerBodyPrefix10_1::WmsLayer(_)
                        | LayerBodyPrefix10_1::TerrainLayer(_)
                        | LayerBodyPrefix10_1::TinLayer(_)
                        | LayerBodyPrefix10_1::NetworkLayer(_),
                    ) => {}
                    Some(LayerBodyPrefix10_1::CompositeGraphicsLayer(layer))
                        if layer.stop == CompositeGraphicsLayerStop10_1::Completed => {}
                    Some(LayerBodyPrefix10_1::ImageServerLayer(layer)) if layer.stop.is_none() => {}
                    Some(LayerBodyPrefix10_1::WcsLayer(wcs)) => {
                        if let ObjectEntry10_1::NewObject { key, class_id } = wcs.raster.entry {
                            self.known.entry(key).or_insert((class_id, None));
                        }
                    }
                    Some(LayerBodyPrefix10_1::FdoGraphicsLayer(fdo))
                        if fdo.completion().is_some() =>
                    {
                        if let Some(key) = fdo.associated_feature_layer_key {
                            self.known
                                .entry(key)
                                .or_insert((FEATURE_LAYER_CLASS_ID, None));
                        }
                    }
                    _ => {
                        return Err(format!(
                            "图层键 {key} 的对象体未完整读取，类 {}",
                            class_id_hex(&class_id)
                        ));
                    }
                }
            }
            _ => {
                return Err(format!(
                    "图层键 {key} 的遮罩分派未确认，类 {}",
                    class_id_hex(&class_id)
                ));
            }
        }
        Ok(())
    }

    fn visit_group_child(
        &mut self,
        child: &'body crate::layers::group_layer::GroupChildEntry10_1,
        depth: u32,
    ) -> Result<(), String> {
        use crate::layers::group_layer::GroupChildEntry10_1;

        match child {
            GroupChildEntry10_1::Empty | GroupChildEntry10_1::Null => Ok(()),
            GroupChildEntry10_1::BackReference { class_id, key } => self.visit(
                ObjectEntry10_1::BackReference {
                    class_id: *class_id,
                    key: *key,
                },
                None,
                depth,
            ),
            GroupChildEntry10_1::ParsedNewObject {
                class_id,
                key,
                parsed,
            }
            | GroupChildEntry10_1::SkippedNewObject {
                class_id,
                key,
                body_length: 0,
                parsed: Some(parsed),
                ..
            } => self.visit(
                ObjectEntry10_1::NewObject {
                    class_id: *class_id,
                    key: *key,
                },
                Some(parsed),
                depth,
            ),
            GroupChildEntry10_1::SkippedNewObject {
                class_id,
                key,
                parsed: None,
                ..
            } if crate::maps::layer_masking::is_unparsed_layer_without_masking_10_1(*class_id) => {
                // ExtraSafe 已同步到下一条目，此类的子层查询不消费遮罩。
                self.known.insert(*key, (*class_id, None));
                Ok(())
            }
            GroupChildEntry10_1::SkippedNewObject { class_id, key, .. } => Err(format!(
                "组图层子层键 {key} 的对象体未完整读取，类 {}",
                class_id_hex(class_id)
            )),
        }
    }

    fn read_record(&mut self, key: u32) -> Result<(), String> {
        let record = read_layer_masking_10_1(self.reader, self.max_bytes, self.refs)
            .map_err(|error| format!("图层键 {key} 的遮罩记录读取失败：{error}"))?;
        self.records.push((key, record));
        Ok(())
    }
}

/// Map 版本 29..=51 中 LayerMasking 之后的已确认字段。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PostMaskingMapFields10_1 {
    /// IScreenDisplay.IsFramed 的 16 位 VARIANT_BOOL 原始位。
    pub is_framed_bits: (usize, u16),
    /// Map 成员 +0x398 的字符串；仅版本大于 29 时存在。
    pub string_398: Option<(usize, String)>,
    /// Map 成员 +0x3a0 的 short；仅版本至少为 31 时存在。
    pub short_3a0: Option<(usize, u16)>,
    /// Map 成员 +0x15d 的单字节原值；仅版本至少为 32 时存在。
    pub byte_15d: Option<(usize, u8)>,
}

/// 读取 LayerMasking 后、下一对象集合之前的字段；失败不推进游标。
///
/// 调用方须先确认 Map 版本和本段起点。10.1 Load 在版本 > 0x1c 时读取
/// 通过 Map 子接口虚表 +0x60 设置 IsFramed，在版本 > 0x1d 时读取 Load 视图 +0x398 的
/// String，再按版本读 +0x3a0 short（0x79400908..14）与 +0x15d 字节
/// （0x79400939..45）。未知业务语义保留原始位模式。
pub fn read_post_masking_map_fields_10_1(
    reader: &mut Reader<'_>,
    map_version: u16,
    max_bytes: usize,
) -> io::Result<PostMaskingMapFields10_1> {
    if !(29..=51).contains(&map_version) {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "Map 版本未进入遮罩后 short 分支（需要 29..=51）",
        ));
    }
    let mut trial = reader.clone();
    let short = (trial.position(), trial.read_u16_le()?);
    let string_398 = if map_version > 29 {
        let offset = trial.position();
        Some((offset, read_string_10_1(&mut trial, max_bytes)?))
    } else {
        None
    };
    let short_3a0 = if map_version >= 31 {
        Some((trial.position(), trial.read_u16_le()?))
    } else {
        None
    };
    let byte_15d = if map_version >= 32 {
        Some((trial.position(), trial.read_bytes(1)?[0]))
    } else {
        None
    };
    *reader = trial;
    Ok(PostMaskingMapFields10_1 {
        is_framed_bits: short,
        string_398,
        short_3a0,
        byte_15d,
    })
}

#[cfg(test)]
mod masking_tests {
    use super::*;
    use crate::layers::group_layer::{
        GROUP_LAYER_CLASS_ID, GroupChildEntry10_1, GroupLayerPrefix10_1, GroupLayerStop10_1,
    };
    use crate::layers::raster_basemap_layer::{MOSAIC_LAYER_CLASS_ID, MosaicLayerPrefix10_1};

    #[test]
    fn mosaic_masking_uses_outer_key_then_child_keys() {
        let mut group = GroupLayerPrefix10_1 {
            version: 1,
            name: String::new(),
            shorts_after_name: [0; 3],
            doubles: [0.0; 2],
            child_count: 0,
            children: Vec::new(),
            visibility: None,
            nested_after_visibility: None,
            envelope: None,
            double_after_nested: None,
            tail: None,
            stop: GroupLayerStop10_1::Complete,
            remaining_bytes: 0,
        };
        let child = LayerBodyPrefix10_1::GroupLayer(Box::new(group.clone()));
        group.child_count = 1;
        group.children.push(GroupChildEntry10_1::ParsedNewObject {
            class_id: GROUP_LAYER_CLASS_ID,
            key: 42,
            parsed: Box::new(child),
        });
        let mosaic = LayerBodyPrefix10_1::MosaicLayer(Box::new(MosaicLayerPrefix10_1 {
            version: 1,
            dataset_name: ObjectEntry10_1::Null,
            dataset_name_body: None,
            stored_string: String::new(),
            short: 0,
            delegated_offset: 0,
            group: Some(Box::new(group)),
            group_end: None,
            time: None,
        }));
        let data = [1, 0, 0, 0, 0, 0, 11, 0, 1, 0, 0, 0, 0, 0, 12, 0, 99];
        let mut reader = Reader::new(&data);
        let mut refs = RefTable10_1::new();
        let mut traversal = LayerMaskingTraversal {
            reader: &mut reader,
            refs: &mut refs,
            max_bytes: 4096,
            skip_top_level_basemap: true,
            known: Default::default(),
            records: Vec::new(),
        };
        traversal
            .visit(
                ObjectEntry10_1::NewObject {
                    class_id: MOSAIC_LAYER_CLASS_ID,
                    key: 41,
                },
                Some(&mosaic),
                0,
            )
            .unwrap();
        assert_eq!(traversal.records.len(), 2);
        assert_eq!(
            (traversal.records[0].0, traversal.records[0].1.tail),
            (41, 11)
        );
        assert_eq!(
            (traversal.records[1].0, traversal.records[1].1.tail),
            (42, 12)
        );
        assert_eq!(reader.position(), 16);
    }
}
