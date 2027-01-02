//! PageLayout 页面、标尺、网格、参考线与 PageIndex 读取器。
use super::types::*;
use super::{count, doubles, invalid, read_slot, read_version, unsupported};
use crate::layers::feature_layer::FEATURE_LAYER_CLASS_ID;
use crate::layers::layer_list::read_complete_layer_body_10_1;
use crate::maps::map_decor::read_map_decor_slot_10_1;
use crate::maps::map_object::{
    MapPrefix10_1, MapSuffix10_1, MapSuffixStop, read_map_with_suffix_10_1,
};
use crate::objects::display_color::{ColorSlot10_1, read_color_slot_10_1};
use crate::objects::element_decor::DecorKind10_1;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::{native_string::read_string_10_1, reader::Reader};
use std::io::{self};

pub(super) fn read_page(
    r: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    max: usize,
) -> io::Result<Page10_1> {
    let version = read_version(r, 1, "Page")?;
    let paper_id = r.read_u32_le()?;
    let raw_8c = r.read_u32_le()?;
    let orientation = r.read_u16_le()?;
    let units = r.read_u32_le()?;
    let size = doubles(r)?;
    let stored_printable_extent = doubles(r)?;
    let raw_shorts = [r.read_u16_le()?, r.read_u16_le()?];
    let color = read_color_slot_10_1(r, max, refs)?;
    if matches!(color, ColorSlot10_1::Unsupported { .. }) {
        return Err(unsupported("Page 颜色的实现类尚未支持"));
    }
    let border = read_map_decor_slot_10_1(r, refs, max, DecorKind10_1::Border)?
        .ok_or_else(|| unsupported("Page 边框的实现类尚未支持"))?;
    let background = read_map_decor_slot_10_1(r, refs, max, DecorKind10_1::Background)?
        .ok_or_else(|| unsupported("Page 背景的实现类尚未支持"))?;
    Ok(Page10_1 {
        version,
        paper_id,
        raw_8c,
        orientation,
        units,
        size,
        stored_printable_extent,
        raw_shorts,
        color,
        border,
        background,
    })
}

pub(super) fn read_ruler(r: &mut Reader<'_>) -> io::Result<RulerSettings10_1> {
    Ok(RulerSettings10_1 {
        version: read_version(r, 1, "RulerSettings")?,
        interval: r.read_f64_le()?,
    })
}

pub(super) fn read_snap_grid(r: &mut Reader<'_>) -> io::Result<SnapGrid10_1> {
    Ok(SnapGrid10_1 {
        version: read_version(r, 1, "SnapGrid")?,
        raw_short: r.read_u16_le()?,
        spacing: doubles(r)?,
    })
}

pub(super) fn read_guides(r: &mut Reader<'_>, max: usize) -> io::Result<SnapGuides10_1> {
    let version = read_version(r, 1, "SnapGuides")?;
    let n = count(r, 8, max)?;
    let mut positions = Vec::with_capacity(n);
    for _ in 0..n {
        positions.push(r.read_f64_le()?);
    }
    Ok(SnapGuides10_1 {
        version,
        positions,
        raw_short: r.read_u16_le()?,
        raw_long: r.read_u32_le()?,
    })
}

pub(super) fn read_class_ids(r: &mut Reader<'_>, max: usize) -> io::Result<Vec<[u8; 16]>> {
    let n = count(r, 16, max)?;
    Ok(r.read_bytes(n * 16)?
        .chunks_exact(16)
        .map(|bytes| bytes.try_into().unwrap())
        .collect())
}

/// PageLayout.dll 10.1.0.3035 GraphicSnapEnvironment::Load（0x7b6f9880）。
pub(super) fn read_snap_environment(
    r: &mut Reader<'_>,
    max: usize,
) -> io::Result<GraphicSnapEnvironment10_1> {
    Ok(GraphicSnapEnvironment10_1 {
        version: read_version(r, 1, "GraphicSnapEnvironment")?,
        tolerance: r.read_f64_le()?,
        agent_classes: read_class_ids(r, max)?,
        extra_class_ids: read_class_ids(r, max)?,
    })
}

pub(super) fn read_layout_map_body(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    key: Option<u32>,
) -> io::Result<(MapPrefix10_1, MapSuffix10_1)> {
    refs.with_nested_graphics(|refs| {
        if let Some(key) = key {
            refs.mark_map(key);
        }
        let body = read_map_with_suffix_10_1(r, max, refs)?;
        if body.1.stop != MapSuffixStop::Complete {
            return Err(unsupported(&body.1.stop.describe()));
        }
        Ok(body)
    })
}

pub(super) fn read_page_index(
    r: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    max: usize,
    region_offset: usize,
    is_root_map: &impl Fn(u32) -> bool,
) -> io::Result<PageIndex10_1> {
    let version = read_version(r, 2, "PageIndex")?;
    use crate::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, read_map_frame};
    use crate::storage::object_stream::{ObjectHeader, read_header_10_1};

    let mut probe = r.clone();
    let (frame, frame_body) = match read_header_10_1(&mut probe)? {
        ObjectHeader::Null => (ObjectEntry10_1::Null, None),
        ObjectHeader::Object { class_id, key } if refs.contains(key) => {
            if refs.registered_class(key) != Some(MAP_FRAME_CLASS_ID) {
                return Err(unsupported("PageIndex 的回引未指向已确认的 MapFrame"));
            }
            (ObjectEntry10_1::BackReference { class_id, key }, None)
        }
        ObjectHeader::Object {
            class_id: MAP_FRAME_CLASS_ID,
            key,
        } => {
            let body = refs.with_nested_graphics(|refs| {
                read_map_frame(r, region_offset, max, refs, is_root_map)
            })?;
            (
                ObjectEntry10_1::NewObject {
                    class_id: MAP_FRAME_CLASS_ID,
                    key,
                },
                Some(Box::new(body)),
            )
        }
        _ => return Err(unsupported("PageIndex IMapFrame 槽的实现类尚未支持")),
    };
    if frame_body.is_none() {
        *r = probe;
    }
    let layer = read_slot(
        r,
        refs,
        FEATURE_LAYER_CLASS_ID,
        "PageIndex IFeatureLayer",
        |r, refs| read_complete_layer_body_10_1(r, FEATURE_LAYER_CLASS_ID, max, refs).map(Box::new),
    )?;
    let string_count = r.read_u32_le()? as i32;
    let n = string_count.max(0) as usize;
    if n > max.min(r.remaining()) / 4 {
        return Err(invalid("PageIndex 字符串数量超过剩余字节或限额"));
    }
    let strings = (0..n)
        .map(|_| read_string_10_1(r, max))
        .collect::<io::Result<_>>()?;
    let first_long = r.read_u32_le()?;
    let raw_fields = r.read_bytes(32)?.try_into().unwrap();
    let n = (r.read_u32_le()? as i32).max(0) as usize;
    if n > max.min(r.remaining()) / 16 {
        return Err(invalid("PageIndex 对象数量超过剩余字节或限额"));
    }
    let objects = (0..n)
        .map(|_| {
            let entry = read_object_entry_10_1(r, refs)?;
            let body = match entry {
                ObjectEntry10_1::NewObject {
                    class_id: FEATURE_LAYER_CLASS_ID,
                    ..
                } => Some(Box::new(read_complete_layer_body_10_1(
                    r,
                    FEATURE_LAYER_CLASS_ID,
                    max,
                    refs,
                )?)),
                ObjectEntry10_1::NewObject { .. } => {
                    return Err(unsupported("PageIndex 的 IUnknown 列表包含尚未核实的新类"));
                }
                _ => None,
            };
            Ok(LayoutSlot10_1 { entry, body })
        })
        .collect::<io::Result<_>>()?;
    let second_long = r.read_u32_le()?;
    let decor = [
        DecorKind10_1::Border,
        DecorKind10_1::Shadow,
        DecorKind10_1::Background,
    ]
    .map(|kind| {
        read_map_decor_slot_10_1(r, refs, max, kind)?
            .ok_or_else(|| unsupported("PageIndex 装饰对象尚未支持"))
    });
    let [border, shadow, background] = decor;
    let decor = [border?, shadow?, background?];
    let version_2_long = (version >= 2).then(|| r.read_u32_le()).transpose()?;
    Ok(PageIndex10_1 {
        version,
        frame,
        frame_body,
        layer,
        string_count,
        strings,
        first_long,
        raw_fields,
        objects,
        second_long,
        decor,
        version_2_long,
    })
}

pub(super) fn read_version_11_slot(
    r: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    max: usize,
    is_root_map: &impl Fn(u32) -> bool,
) -> io::Result<(LayoutSlot10_1<PageIndex10_1>, Vec<u8>)> {
    let size = u64::from_le_bytes(r.read_bytes(8)?.try_into().unwrap());
    if size == 0 {
        return Ok((
            LayoutSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            Vec::new(),
        ));
    }
    if size > max as u64 {
        return Err(invalid("PageIndex 声明体长超过限额"));
    }
    let region_offset = r.position();
    let mut bounded = r.read_region(size as usize)?;
    let slot = read_slot(&mut bounded, refs, PAGE_INDEX, "PageIndex", |r, refs| {
        read_page_index(r, refs, max, region_offset, is_root_map)
    })?;
    let suffix = if matches!(slot.entry, ObjectEntry10_1::BackReference { .. }) {
        bounded.read_bytes(bounded.remaining())?.to_vec()
    } else {
        Vec::new()
    };
    if bounded.remaining() != 0 {
        return Err(invalid("PageIndex 未完整读取声明范围"));
    }
    Ok((slot, suffix))
}
