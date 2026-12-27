//! PageLayout.dll 10.1.0.3035 的元素列表后字段（Load 0x7b6e4e30）。
mod extensions;
mod page;
mod types;

use crate::maps::map_object::MAP_CLASS_ID;
use crate::objects::envelope::{ENVELOPE_CLASS_ID, read_envelope_10_1};
pub(crate) use extensions::read_converter_option;
use extensions::{LayoutExtensions10_1, read_extensions};
use page::{
    read_class_ids, read_guides, read_layout_map_body, read_page, read_ruler, read_snap_grid,
    read_version_11_slot,
};
pub use types::*;
#[cfg(test)]
mod tests;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

pub(super) fn invalid(reason: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, reason)
}

pub(super) fn unsupported(reason: &str) -> io::Error {
    io::Error::new(ErrorKind::Unsupported, reason)
}

pub(super) fn read_version(r: &mut Reader<'_>, max: u16, name: &str) -> io::Result<u16> {
    let value = r.read_u16_le()?;
    if value > max {
        return Err(invalid(&format!("{name} 版本 {value} 超出范围")));
    }
    Ok(value)
}

pub(super) fn count(r: &mut Reader<'_>, bytes: usize, max: usize) -> io::Result<usize> {
    let n = r.read_u32_le()?;
    if n > i32::MAX as u32 || n as usize > max.min(r.remaining()) / bytes {
        return Err(invalid("布局集合计数超过声明范围或资源限额"));
    }
    Ok(n as usize)
}

pub(super) fn doubles<const N: usize>(r: &mut Reader<'_>) -> io::Result<[f64; N]> {
    let mut items = [0.0; N];
    for item in &mut items {
        *item = r.read_f64_le()?;
    }
    Ok(items)
}

pub(super) fn read_slot<T>(
    r: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    expected: [u8; 16],
    name: &str,
    load: impl FnOnce(&mut Reader<'_>, &mut RefTable10_1) -> io::Result<T>,
) -> io::Result<LayoutSlot10_1<T>> {
    let offset = r.position();
    let entry = read_object_entry_10_1(r, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        // SystemCore 对键命中的实例查询接口，回引头中的 CLSID 不参与查询。
        ObjectEntry10_1::BackReference { key, .. }
            if refs.registered_class(key) == Some(expected) =>
        {
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } if class_id == expected => Some(load(r, refs)?),
        _ => {
            return Err(unsupported(&format!(
                "{name} @0x{offset:x} 的实现类尚未支持：{entry:?}"
            )));
        }
    };
    Ok(LayoutSlot10_1 { entry, body })
}

/// 从已确认的元素列表末端读取布局体；失败时整个尾段及其引用登记回退。
pub fn read_page_layout_tail_10_1(
    reader: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    version: u16,
    element_count: u32,
    max: usize,
    is_root_map: impl Fn(u32) -> bool,
) -> io::Result<PageLayoutTail10_1> {
    if version > 15 {
        return Err(invalid("不支持的 PageLayout 版本"));
    }
    let mut r = reader.clone();
    let mut t = refs.clone();
    let page = read_slot(&mut r, &mut t, PAGE, "Page", |r, t| read_page(r, t, max))?;
    let ruler = read_slot(&mut r, &mut t, RULER, "RulerSettings", |r, _| read_ruler(r))?;
    let grid = read_slot(&mut r, &mut t, GRID, "SnapGrid", |r, _| read_snap_grid(r))?;
    let guides = [
        read_slot(&mut r, &mut t, GUIDES, "SnapGuides", |r, _| {
            read_guides(r, max)
        })?,
        read_slot(&mut r, &mut t, GUIDES, "SnapGuides", |r, _| {
            read_guides(r, max)
        })?,
    ];
    // GraphicSnapEnvironment 的虚表 Load 直接委派，流中没有对象头。
    let snap_environment = GraphicSnapEnvironment10_1 {
        version: read_version(&mut r, 1, "GraphicSnapEnvironment")?,
        tolerance: r.read_f64_le()?,
        agent_classes: read_class_ids(&mut r, max)?,
        extra_class_ids: read_class_ids(&mut r, max)?,
    };
    let map = read_object_entry_10_1(&mut r, &mut t)?;
    let map_body = match map {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { key, .. }
            if is_root_map(key)
                || t.contains_map(key)
                || t.registered_class(key) == Some(MAP_CLASS_ID) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: MAP_CLASS_ID,
            key,
        } => Some(Box::new(read_layout_map_body(
            &mut r,
            max,
            &mut t,
            Some(key),
        )?)),
        _ => return Err(unsupported("PageLayout 的 IMap 槽没有已确认的实现类")),
    };
    let raw_shorts = [
        r.read_u16_le()?,
        r.read_u16_le()?,
        r.read_u16_le()?,
        r.read_u16_le()?,
    ];
    let view_extent = doubles(&mut r)?;
    let layout_origin_size = doubles(&mut r)?;
    let version_2 = if version >= 2 {
        Some((r.read_u16_le()?, r.read_u16_le()?, r.read_u32_le()?))
    } else {
        None
    };
    let version_3_short = (version >= 3).then(|| r.read_u16_le()).transpose()?;
    let version_4_double = (version >= 4).then(|| r.read_f64_le()).transpose()?;
    let version_5_short = (version >= 5).then(|| r.read_u16_le()).transpose()?;
    let version_6_long = (version >= 6).then(|| r.read_u32_le()).transpose()?;
    let version_8_short = (version >= 8).then(|| r.read_u16_le()).transpose()?;
    let version_9_shorts = if version >= 9 {
        Some([r.read_u16_le()?, r.read_u16_le()?])
    } else {
        None
    };
    let extensions = if version >= 10 {
        read_extensions(&mut r, max, &mut t, &is_root_map)?
    } else {
        LayoutExtensions10_1::default()
    };
    let (version_11_slot, page_index_reference_suffix) = if version >= 11 {
        let (slot, suffix) = read_version_11_slot(&mut r, &mut t, max, &is_root_map)?;
        (Some(slot), suffix)
    } else {
        (None, Vec::new())
    };
    let legacy_version_12_or_13_doubles = matches!(version, 12 | 13)
        .then(|| doubles(&mut r))
        .transpose()?;
    let mut version_13_long = None;
    let mut element_values = Vec::new();
    let mut anchors = Vec::new();
    if version >= 13 {
        version_13_long = Some(r.read_u32_le()?);
        let n = count(&mut r, if version >= 15 { 28 } else { 4 }, max)?;
        if n != element_count as usize {
            return Err(invalid("布局尾段计数与元素列表不一致"));
        }
        for _ in 0..n {
            element_values.push(r.read_u32_le()?);
        }
        if version >= 15 {
            for _ in 0..n {
                let envelope = read_slot(
                    &mut r,
                    &mut t,
                    ENVELOPE_CLASS_ID,
                    "布局锚定范围",
                    |r, t| read_envelope_10_1(r, max, t),
                )?;
                anchors.push(LayoutElementAnchor10_1 {
                    envelope,
                    raw_double: r.read_f64_le()?,
                });
            }
        }
    }
    let end_offset = r.position();
    *reader = r;
    *refs = t;
    Ok(PageLayoutTail10_1 {
        page,
        ruler,
        grid,
        guides,
        snap_environment,
        map,
        map_body,
        raw_shorts,
        view_extent,
        layout_origin_size,
        version_2,
        version_3_short,
        version_4_double,
        version_5_short,
        version_6_long,
        version_8_short,
        version_9_shorts,
        marker_north_arrow_extensions: extensions.marker_north_arrows,
        legend_format_extensions: extensions.legend_formats,
        snap_settings_extensions: extensions.snap_settings,
        page_extensions: extensions.pages,
        page_index_extensions: extensions.page_indexes,
        map_extensions: extensions.maps,
        map_frame_extensions: extensions.map_frames,
        bookmark_extensions: extensions.bookmarks,
        legend_extensions: extensions.legends,
        map_title_extensions: extensions.map_titles,
        scale_text_extensions: extensions.scale_texts,
        scale_line_extensions: extensions.scale_lines,
        scalebar_subclass_extensions: extensions.scalebar_subclasses,
        scalebar_extensions: extensions.scalebars,
        share_info_extensions: extensions.share_info,
        optimization_app_extensions: extensions.optimization_apps,
        optimization_extensions: extensions.optimization,
        property_set_extensions: extensions.property_sets,
        uid_extensions: extensions.uids,
        envelope_extensions: extensions.envelopes,
        point_extensions: extensions.points,
        geometry_extensions: extensions.geometries,
        coordinate_system_extensions: extensions.coordinate_systems,
        unknown_coordinate_system_extensions: extensions.unknown_coordinate_systems,
        opaque_extensions: extensions.opaque,
        version_11_slot: version_11_slot.as_ref().map(|slot| slot.entry),
        page_index: version_11_slot.and_then(|slot| slot.body).map(Box::new),
        page_index_reference_suffix,
        legacy_version_12_or_13_doubles,
        version_13_long,
        element_values,
        anchors,
        end_offset,
    })
}
