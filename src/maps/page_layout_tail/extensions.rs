//! PageLayout 扩展列表与优化/转换选项读取器。
use super::page::{
    read_guides, read_layout_map_body, read_page, read_page_index, read_ruler,
    read_snap_environment, read_snap_grid,
};
use super::types::*;
use super::{invalid, read_slot, unsupported};
use crate::layers::cache_tile_reader::{
    AGS_SERVER_CONNECTION_NAME, AgsServerConnectionName10_1, read_ags_server_connection_name_body,
};
use crate::layers::layer_list::{
    read_complete_bounded_layer_body_10_1, read_complete_layer_body_10_1,
};
use crate::maps::map_object::{BookmarkElement10_1, MAP_CLASS_ID, scalebar_subclass_kind};
use crate::maps::map_surround::{
    AOI_BOOKMARK_CLASS_ID, FEATURE_BOOKMARK_CLASS_ID, LEGEND_CLASS_ID, LegendStop10_1,
    read_aoi_bookmark_10_1, read_feature_bookmark_10_1, read_legend_prefix_10_1,
};
use crate::maps::map_surround_family::{
    ALTERNATING_SCALEBAR_CLASS_ID, DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID, HOLLOW_SCALEBAR_CLASS_ID,
    LEGEND_FORMAT_CLASS_ID, MAP_TITLE_CLASS_ID, MARKER_NORTH_ARROW_CLASS_ID, SCALE_LINE_CLASS_ID,
    SCALE_TEXT_CLASS_ID, SCALEBAR_CLASS_ID, SINGLE_DIVISION_SCALEBAR_CLASS_ID,
    STEPPED_SCALE_LINE_CLASS_ID, ScaleLineKind10_1, read_legend_format_body, read_map_title_body,
    read_marker_north_arrow_body, read_scale_line_body, read_scale_text_body, read_scalebar_body,
    read_scalebar_subclass_body,
};
use crate::objects::envelope::{ENVELOPE_CLASS_ID, read_envelope_10_1};
use crate::objects::geometry::{
    GEOMETRY_BAG_CLASS_ID, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID, POINT_CLASS_ID,
    POLYGON_CLASS_ID, POLYLINE_CLASS_ID, read_geometry_body_10_1, read_point_body_10_1,
};
use crate::objects::property_set::{
    PROPERTY_SET_CLASS_ID, UnsupportedPropertySetValue, read_property_set_object_stream_10_1,
};
use crate::objects::spatial_reference::{
    PROJECTED_COORDINATE_SYSTEM_CLASS_ID, read_projected_coordinate_system_10_1,
};
use crate::objects::spatial_reference_slots::{
    GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID, UNKNOWN_COORDINATE_SYSTEM_CLASS_ID,
    read_geographic_coordinate_system_10_1, read_unknown_coordinate_system_10_1,
};
use crate::objects::uid::{UID_CLASS_ID, read_unkeyed_uid_body_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::{native_string::read_string_10_1, reader::Reader};
use std::io::{self, ErrorKind};

fn read_converter_properties(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<LayoutSlot10_1<ConverterProperties10_1>> {
    use crate::layers::image_server_rules::{RASTER_FUNCTION_TEMPLATE_ARGUMENTS, read_arguments};

    let entry = read_object_entry_10_1(r, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { key, .. }
            if matches!(
                refs.registered_class(key),
                Some(PROPERTY_SET_CLASS_ID | RASTER_FUNCTION_TEMPLATE_ARGUMENTS)
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: PROPERTY_SET_CLASS_ID,
            ..
        } => Some(ConverterProperties10_1::PropertySet(Box::new(
            read_property_set_object_stream_10_1(r, max, refs)?,
        ))),
        ObjectEntry10_1::NewObject {
            class_id: RASTER_FUNCTION_TEMPLATE_ARGUMENTS,
            ..
        } => Some(ConverterProperties10_1::RasterTemplate(Box::new(
            read_arguments(r, max, refs, RASTER_FUNCTION_TEMPLATE_ARGUMENTS, 0)?,
        ))),
        ObjectEntry10_1::NewObject { class_id, .. } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                UnknownOptimizationChildClass(class_id),
            ));
        }
        _ => return Err(unsupported("ConverterOption IPropertySet 的实现类尚未支持")),
    };
    Ok(LayoutSlot10_1 { entry, body })
}

pub(crate) fn read_converter_option(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<LayoutSlot10_1<ConverterOption10_1>> {
    let entry = read_object_entry_10_1(r, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { key, .. }
            if refs.registered_class(key) == Some(CONVERTER_OPTION) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: CONVERTER_OPTION,
            ..
        } => {
            let version = r.read_u16_le()? as i16;
            if version > 1 {
                return Err(invalid("ConverterOption 版本超限"));
            }
            Some(ConverterOption10_1 {
                version,
                raw_long: r.read_u32_le()?,
                properties: read_converter_properties(r, max, refs)?,
            })
        }
        ObjectEntry10_1::NewObject { class_id, .. } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                UnknownOptimizationChildClass(class_id),
            ));
        }
        _ => return Err(unsupported("转换选项回引的实现类尚未支持")),
    };
    Ok(LayoutSlot10_1 { entry, body })
}

#[derive(Debug)]
struct UnknownOptimizationChildClass([u8; 16]);

impl std::fmt::Display for UnknownOptimizationChildClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "布局优化扩展子对象类尚未支持：{:02x?}", self.0)
    }
}

impl std::error::Error for UnknownOptimizationChildClass {}

fn read_prepare_results(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    ends_at_extension_boundary: bool,
) -> io::Result<Vec<LayoutPrepareResult10_1>> {
    // 最短记录包含版本、两个 LONG、空转换选项和零对象数。
    let n = (r.read_u32_le()? as i32).max(0) as usize;
    if n > max.min(r.remaining()) / 30 {
        return Err(invalid("布局准备结果计数超过剩余字节或资源限额"));
    }
    (0..n)
        .map(|result_index| {
            let version = r.read_u16_le()? as i16;
            if version > 2 {
                return Err(invalid("布局准备结果版本超限"));
            }
            let raw_longs = [r.read_u32_le()?, r.read_u32_le()?];
            let converter = read_converter_option(r, max, refs)?;
            let count = if version == 1 {
                1
            } else {
                let n = (r.read_u32_le()? as i32).max(0) as usize;
                if n > max.min(r.remaining()) / 16 {
                    return Err(invalid("布局准备结果对象计数超过剩余字节或资源限额"));
                }
                n
            };
            let last_result_reaches_boundary =
                ends_at_extension_boundary && result_index + 1 == n && version != 1;
            let objects = (0..count)
                .map(|object_index| {
                    let entry = read_object_entry_10_1(r, refs)?;
                    if let ObjectEntry10_1::NewObject { class_id, key } = entry {
                        match class_id {
                            MAP_CLASS_ID => {
                                read_layout_map_body(r, max, refs, Some(key))?;
                            }
                            _ => {
                                let body = if last_result_reaches_boundary
                                    && object_index + 1 == count
                                {
                                    read_complete_bounded_layer_body_10_1(r, class_id, max, refs)
                                } else {
                                    read_complete_layer_body_10_1(r, class_id, max, refs)
                                };
                                match body {
                                    Ok(_) => {}
                                    Err(err) if err.kind() == ErrorKind::Unsupported => {
                                        return Err(io::Error::new(
                                            ErrorKind::Unsupported,
                                            UnknownOptimizationChildClass(class_id),
                                        ));
                                    }
                                    Err(err) => return Err(err),
                                }
                            }
                        }
                    }
                    Ok(entry)
                })
                .collect::<io::Result<_>>()?;
            let legacy_map = (version == 1)
                .then(|| {
                    let entry = read_object_entry_10_1(r, refs)?;
                    let body = match entry {
                        ObjectEntry10_1::Null => None,
                        ObjectEntry10_1::BackReference { key, .. }
                            if refs.contains_map(key)
                                || refs.registered_class(key) == Some(MAP_CLASS_ID) =>
                        {
                            None
                        }
                        ObjectEntry10_1::NewObject {
                            class_id: MAP_CLASS_ID,
                            key,
                        } => Some(Box::new(read_layout_map_body(r, max, refs, Some(key))?)),
                        _ => return Err(unsupported(&format!("布局准备结果 IMap 槽：{entry:?}"))),
                    };
                    Ok(LayoutSlot10_1 { entry, body })
                })
                .transpose()?;
            Ok(LayoutPrepareResult10_1 {
                version,
                raw_longs,
                converter,
                objects,
                legacy_map,
            })
        })
        .collect()
}

fn read_optimization_connection(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<LayoutSlot10_1<AgsServerConnectionName10_1>> {
    let entry = read_object_entry_10_1(r, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { key, .. }
            if refs.registered_class(key) == Some(AGS_SERVER_CONNECTION_NAME) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: AGS_SERVER_CONNECTION_NAME,
            ..
        } => Some(read_ags_server_connection_name_body(r, max, refs)?),
        ObjectEntry10_1::NewObject { class_id, .. } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                UnknownOptimizationChildClass(class_id),
            ));
        }
        _ => return Err(unsupported("IAGSServerConnectionName 回引的实现类尚未支持")),
    };
    Ok(LayoutSlot10_1 { entry, body })
}

fn read_extension(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapOptimizationExtension10_1> {
    let version = r.read_u16_le()? as i16;
    if version > 6 {
        return Err(invalid("MapOptimizationLayoutExtension 版本超限"));
    }
    // CartoConverter 0x6ccc0e2a 委派 MappingCoreLib::LoadResults。
    let prepare_results = read_prepare_results(r, max, refs, version < 2)?;
    let string_2 = (version >= 2)
        .then(|| read_string_10_1(r, max))
        .transpose()?;
    let (values_3, server_connection) = if version >= 3 {
        let values = [r.read_u32_le()?, r.read_u32_le()?];
        let connection = read_optimization_connection(r, max, refs)?;
        (Some(values), Some(connection))
    } else {
        (None, None)
    };
    let flag_4 = (version >= 4)
        .then(|| r.read_bytes(1).map(|bytes| bytes[0]))
        .transpose()?;
    let flag_5 = (version >= 5)
        .then(|| r.read_bytes(1).map(|bytes| bytes[0]))
        .transpose()?;
    let (values_6, string_6) = if version >= 6 {
        (
            Some([r.read_u32_le()?, r.read_u32_le()?]),
            Some(read_string_10_1(r, max)?),
        )
    } else {
        (None, None)
    };
    Ok(MapOptimizationExtension10_1 {
        version: version as u16,
        prepare_results,
        string_2,
        values_3,
        server_connection,
        flag_4,
        flag_5,
        values_6,
        string_6,
    })
}

fn read_share_info(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<ShareInfo10_1> {
    let version = r.read_u16_le()?;
    if version as i16 > 2 {
        return Err(invalid("ShareInfo 版本超限"));
    }
    let flag = r.read_u16_le()?;
    let first_string = read_string_10_1(r, max)?;
    let server_connection = read_slot(
        r,
        refs,
        AGS_SERVER_CONNECTION_NAME,
        "IAGSServerConnectionName",
        |r, refs| read_ags_server_connection_name_body(r, max, refs),
    )?;
    let raw_value = r.read_u32_le()?;
    let second_string = (version as i16 > 1)
        .then(|| read_string_10_1(r, max))
        .transpose()?;
    Ok(ShareInfo10_1 {
        version,
        flag,
        first_string,
        server_connection,
        raw_value,
        second_string,
    })
}

fn read_optimization_app_extension(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    index: usize,
) -> io::Result<MapOptimizationAppExtension10_1> {
    let version = r.read_u16_le()? as i16;
    if version > 9 {
        return Err(invalid("MapOptimizationAppExtension 版本超限"));
    }
    let legacy_guid = (2..=5)
        .contains(&version)
        .then(|| r.read_bytes(16).map(|bytes| bytes.try_into().unwrap()))
        .transpose()?;
    let legacy_values = if (2..=4).contains(&version) {
        let mut shorts = [0; 4];
        for item in &mut shorts {
            *item = r.read_u16_le()?;
        }
        Some((shorts, r.read_u32_le()?))
    } else {
        None
    };
    let legacy_short = (3..=4)
        .contains(&version)
        .then(|| r.read_u16_le())
        .transpose()?;
    let properties = if version >= 4 {
        Some(read_slot(
            r,
            refs,
            PROPERTY_SET_CLASS_ID,
            "IPropertySet",
            |r, refs| read_property_set_object_stream_10_1(r, max, refs),
        )?)
    } else {
        None
    };
    // v7 在列表前多读一个旧 ShareInfo 槽，原生读取后释放该对象。
    let legacy_share_entry = (version == 7)
        .then(|| {
            read_slot(r, refs, SHARE_INFO, "IShareInfo", |r, refs| {
                read_share_info(r, max, refs)
            })
        })
        .transpose()?;
    let entry_count = if version >= 7 {
        let count = r.read_u32_le()? as i32;
        if count > 0 && count as usize > r.remaining() / 16 {
            return Err(invalid("地图优化应用扩展的条目计数超过声明范围"));
        }
        Some(count)
    } else {
        None
    };
    let mut share_entries = Vec::new();
    for _ in 0..entry_count.unwrap_or(0) {
        share_entries.push(read_slot(r, refs, SHARE_INFO, "IShareInfo", |r, refs| {
            read_share_info(r, max, refs)
        })?);
    }
    let server_connection = if version >= 9 {
        Some(read_slot(
            r,
            refs,
            AGS_SERVER_CONNECTION_NAME,
            "IAGSServerConnectionName",
            |r, refs| read_ags_server_connection_name_body(r, max, refs),
        )?)
    } else {
        None
    };
    Ok(MapOptimizationAppExtension10_1 {
        index,
        version: version as u16,
        legacy_guid,
        legacy_values,
        legacy_short,
        properties,
        legacy_share_entry,
        entry_count,
        share_entries,
        server_connection,
    })
}

#[derive(Default)]
pub(super) struct LayoutExtensions10_1 {
    pub(super) marker_north_arrows: Vec<LayoutMarkerNorthArrowExtension10_1>,
    pub(super) legend_formats: Vec<LayoutLegendFormatExtension10_1>,
    pub(super) snap_settings: Vec<(usize, LayoutSnapSettings10_1)>,
    pub(super) pages: Vec<(usize, Page10_1)>,
    pub(super) page_indexes: Vec<(usize, PageIndex10_1)>,
    pub(super) maps: Vec<LayoutMapExtension10_1>,
    pub(super) map_frames: Vec<(usize, crate::maps::map_frame::MapFrame10_1<()>)>,
    pub(super) bookmarks: Vec<LayoutBookmarkExtension10_1>,
    pub(super) legends: Vec<LayoutLegendExtension10_1>,
    pub(super) map_titles: Vec<LayoutMapTitleExtension10_1>,
    pub(super) scale_texts: Vec<LayoutScaleTextExtension10_1>,
    pub(super) scale_lines: Vec<LayoutScaleLineExtension10_1>,
    pub(super) scalebar_subclasses: Vec<LayoutScalebarSubclassExtension10_1>,
    pub(super) scalebars: Vec<LayoutScalebarExtension10_1>,
    pub(super) share_info: Vec<LayoutShareInfoExtension10_1>,
    pub(super) optimization_apps: Vec<MapOptimizationAppExtension10_1>,
    pub(super) optimization: Vec<MapOptimizationExtension10_1>,
    pub(super) property_sets: Vec<LayoutPropertySetExtension10_1>,
    pub(super) uids: Vec<LayoutUidExtension10_1>,
    pub(super) envelopes: Vec<LayoutEnvelopeExtension10_1>,
    pub(super) points: Vec<LayoutPointExtension10_1>,
    pub(super) geometries: Vec<LayoutGeometryExtension10_1>,
    pub(super) coordinate_systems: Vec<LayoutCoordinateSystemExtension10_1>,
    pub(super) unknown_coordinate_systems: Vec<LayoutUnknownCoordinateSystemExtension10_1>,
    pub(super) papers: Vec<LayoutPaperExtension10_1>,
    pub(super) printers: Vec<LayoutPrinterExtension10_1>,
    pub(super) illuminations: Vec<LayoutIlluminationExtension10_1>,
    pub(super) opaque: Vec<OpaqueLayoutExtension10_1>,
}

pub(super) fn read_extensions(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    is_root_map: &impl Fn(u32) -> bool,
) -> io::Result<LayoutExtensions10_1> {
    const HEADER_SIZE: usize = 24;
    let n = (r.read_u32_le()? as i32).max(0) as usize;
    if n > max.min(r.remaining()) / HEADER_SIZE {
        return Err(invalid("布局扩展计数超过剩余字节或资源限额"));
    }
    let mut budget = max - n * HEADER_SIZE;
    let mut extensions = LayoutExtensions10_1::default();
    for index in 0..n {
        let size = u64::from_le_bytes(r.read_bytes(8)?.try_into().unwrap());
        let size = usize::try_from(size)
            .ok()
            .filter(|n| *n <= budget)
            .ok_or_else(|| invalid("PageLayout 扩展体累计长度超过限额"))?;
        budget -= size;
        let class_id: [u8; 16] = r.read_bytes(16)?.try_into().unwrap();
        let body_offset = r.position();
        let mut body = r.read_region(size)?;
        match (class_id, size) {
            (MARKER_NORTH_ARROW_CLASS_ID, 1..) => {
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_marker_north_arrow_body(&mut trial_body, max, &mut trial_refs, ()) {
                    Ok(arrow) if arrow.stop.is_none() => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions
                            .marker_north_arrows
                            .push(LayoutMarkerNorthArrowExtension10_1 { index, body: arrow });
                    }
                    Err(err) if err.kind() != ErrorKind::Unsupported => return Err(err),
                    _ => extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    }),
                }
            }
            (RULER | GRID | GUIDES | SNAP_ENVIRONMENT, 1..) => {
                let settings = match class_id {
                    RULER => LayoutSnapSettings10_1::Ruler(read_ruler(&mut body)?),
                    GRID => LayoutSnapSettings10_1::Grid(read_snap_grid(&mut body)?),
                    GUIDES => LayoutSnapSettings10_1::Guides(read_guides(&mut body, max)?),
                    _ => {
                        LayoutSnapSettings10_1::Environment(read_snap_environment(&mut body, max)?)
                    }
                };
                extensions.snap_settings.push((index, settings));
            }
            (PAGE, 1..) => {
                let mut trial = body.clone();
                let mut staged = refs.clone();
                match read_page(&mut trial, &mut staged, max) {
                    Ok(page) => {
                        body = trial;
                        *refs = staged;
                        extensions.pages.push((index, page));
                    }
                    Err(error) if error.kind() == ErrorKind::Unsupported => {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(error) => return Err(error),
                }
            }
            (PAGE_INDEX, 1..) => {
                let mut trial = body.clone();
                let mut staged = refs.clone();
                match read_page_index(&mut trial, &mut staged, max, body_offset, is_root_map) {
                    Ok(page_index) => {
                        body = trial;
                        *refs = staged;
                        extensions.page_indexes.push((index, page_index));
                    }
                    Err(error) if error.kind() == ErrorKind::Unsupported => {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(error) => return Err(error),
                }
            }
            (MAP_CLASS_ID, 1..) => {
                let mut trial = body.clone();
                let mut staged = refs.clone();
                match read_layout_map_body(&mut trial, max, &mut staged, None) {
                    Ok((prefix, suffix)) => {
                        body = trial;
                        *refs = staged;
                        extensions.maps.push(LayoutMapExtension10_1 {
                            index,
                            prefix,
                            suffix,
                        });
                    }
                    Err(error) if error.kind() == ErrorKind::Unsupported => {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(error) => return Err(error),
                }
            }
            (crate::maps::page_layout_prefix::MAP_FRAME_CLASS_ID, 1..) => {
                let mut trial = body.clone();
                let mut staged = refs.clone();
                match staged.with_nested_graphics(|refs| {
                    crate::maps::page_layout_prefix::read_unkeyed_map_frame(
                        &mut trial,
                        body_offset,
                        max,
                        refs,
                        is_root_map,
                    )
                }) {
                    Ok(frame) => {
                        body = trial;
                        *refs = staged;
                        extensions.map_frames.push((index, frame));
                    }
                    Err(error) if error.kind() == ErrorKind::Unsupported => {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(error) => return Err(error),
                }
            }
            (AOI_BOOKMARK_CLASS_ID | FEATURE_BOOKMARK_CLASS_ID, 1..) => {
                let parsed = if class_id == AOI_BOOKMARK_CLASS_ID {
                    read_aoi_bookmark_10_1(&mut body, max, refs)
                        .map(|value| BookmarkElement10_1::AoiBookmark(Box::new(value)))
                } else {
                    read_feature_bookmark_10_1(&mut body, max, refs)
                        .map(|value| BookmarkElement10_1::FeatureBookmark(Box::new(value)))
                };
                match parsed {
                    Ok(bookmark) => extensions.bookmarks.push(LayoutBookmarkExtension10_1 {
                        index,
                        body: bookmark,
                    }),
                    Err(error) if error.kind() == ErrorKind::Unsupported => {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(error) => return Err(error),
                }
            }
            (LEGEND_CLASS_ID, 1..) => {
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_legend_prefix_10_1(&mut trial_body, max, &mut trial_refs) {
                    Ok(legend) if legend.stop == LegendStop10_1::Completed => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions.legends.push(LayoutLegendExtension10_1 {
                            index,
                            body: legend,
                        });
                    }
                    Err(err) if err.kind() != ErrorKind::Unsupported => return Err(err),
                    _ => extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    }),
                }
            }
            (LEGEND_FORMAT_CLASS_ID, 1..) => {
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                let format = read_legend_format_body(&mut trial_body, max, &mut trial_refs, ())?;
                if format.stop.is_some() {
                    extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    });
                } else {
                    body = trial_body;
                    *refs = trial_refs;
                    extensions
                        .legend_formats
                        .push(LayoutLegendFormatExtension10_1 {
                            index,
                            body: format,
                        });
                }
            }
            (MAP_TITLE_CLASS_ID, 1..) => match read_map_title_body(&mut body, max, refs, ()) {
                Ok(title) => extensions
                    .map_titles
                    .push(LayoutMapTitleExtension10_1 { index, body: title }),
                Err(err) if err.kind() == ErrorKind::Unsupported => {
                    // 无键扩展外层有长度，内联 Map 不支持时可保留整个扩展。
                    extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    });
                }
                Err(err) => return Err(err),
            },
            (SCALE_TEXT_CLASS_ID, 1..) => {
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_scale_text_body(&mut trial_body, max, &mut trial_refs, ()) {
                    Ok(scale_text) if scale_text.stop.is_none() => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions.scale_texts.push(LayoutScaleTextExtension10_1 {
                            index,
                            body: scale_text,
                        });
                    }
                    Err(err) if err.kind() != ErrorKind::Unsupported => return Err(err),
                    _ => extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    }),
                }
            }
            (
                HOLLOW_SCALEBAR_CLASS_ID
                | SINGLE_DIVISION_SCALEBAR_CLASS_ID
                | ALTERNATING_SCALEBAR_CLASS_ID
                | DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID,
                1..,
            ) => {
                let kind = scalebar_subclass_kind(&class_id).unwrap();
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_scalebar_subclass_body(&mut trial_body, max, &mut trial_refs, (), kind) {
                    Ok(bar) if bar.stop.is_none() => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions
                            .scalebar_subclasses
                            .push(LayoutScalebarSubclassExtension10_1 { index, body: bar });
                    }
                    Ok(_) => extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    }),
                    Err(error) if error.kind() == ErrorKind::Unsupported => {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(error) => return Err(error),
                }
            }
            (SCALE_LINE_CLASS_ID | STEPPED_SCALE_LINE_CLASS_ID, 1..) => {
                let kind = if class_id == SCALE_LINE_CLASS_ID {
                    ScaleLineKind10_1::ScaleLine
                } else {
                    ScaleLineKind10_1::SteppedScaleLine
                };
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_scale_line_body(&mut trial_body, max, &mut trial_refs, (), kind) {
                    Ok(line) if line.stop.is_none() => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions
                            .scale_lines
                            .push(LayoutScaleLineExtension10_1 { index, body: line });
                    }
                    Err(err) if err.kind() != ErrorKind::Unsupported => return Err(err),
                    _ => extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    }),
                }
            }
            (SCALEBAR_CLASS_ID, 1..) => {
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_scalebar_body(&mut trial_body, max, &mut trial_refs, ()) {
                    Ok(scalebar) if scalebar.stop.is_none() => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions.scalebars.push(LayoutScalebarExtension10_1 {
                            index,
                            body: scalebar,
                        });
                    }
                    Err(err) if err.kind() != ErrorKind::Unsupported => return Err(err),
                    _ => extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    }),
                }
            }
            (SHARE_INFO, 1..) => extensions.share_info.push(LayoutShareInfoExtension10_1 {
                index,
                body: read_share_info(&mut body, max, refs)?,
            }),
            (OPTIMIZATION_APP_EXTENSION, 1..) => {
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_optimization_app_extension(&mut trial_body, max, &mut trial_refs, index)
                {
                    Ok(extension) => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions.optimization_apps.push(extension);
                    }
                    Err(err) if err.kind() == ErrorKind::Unsupported => {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(err) => return Err(err),
                }
            }
            (OPTIMIZATION_EXTENSION, 1..) => {
                let mut trial_body = body.clone();
                let mut trial_refs = refs.clone();
                match read_extension(&mut trial_body, max, &mut trial_refs) {
                    Ok(extension) => {
                        body = trial_body;
                        *refs = trial_refs;
                        extensions.optimization.push(extension);
                    }
                    Err(err)
                        if err
                            .get_ref()
                            .is_some_and(|cause| cause.is::<UnknownOptimizationChildClass>()) =>
                    {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(err) => return Err(err),
                }
            }
            (PROPERTY_SET_CLASS_ID, 1..) => {
                match read_property_set_object_stream_10_1(&mut body, max, refs) {
                    Ok(properties) => {
                        extensions
                            .property_sets
                            .push(LayoutPropertySetExtension10_1 {
                                index,
                                body: properties,
                            })
                    }
                    Err(err)
                        if err
                            .get_ref()
                            .is_some_and(|cause| cause.is::<UnsupportedPropertySetValue>()) =>
                    {
                        extensions.opaque.push(OpaqueLayoutExtension10_1 {
                            index,
                            class_id,
                            body: body.read_bytes(size)?.to_vec(),
                        });
                    }
                    Err(err) => return Err(err),
                }
            }
            (
                GEOMETRY_BAG_CLASS_ID
                | MULTIPATCH_CLASS_ID
                | MULTIPOINT_CLASS_ID
                | POLYGON_CLASS_ID
                | POLYLINE_CLASS_ID,
                1..,
            ) => match read_geometry_body_10_1(&class_id, &mut body, max, refs) {
                Ok(geometry) => extensions.geometries.push(LayoutGeometryExtension10_1 {
                    index,
                    body: geometry,
                }),
                Err(err) if err.kind() == ErrorKind::Unsupported => {
                    extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    });
                }
                Err(err) => return Err(err),
            },
            (POINT_CLASS_ID, 1..) => match read_point_body_10_1(&mut body, max, refs) {
                Ok(point) => extensions
                    .points
                    .push(LayoutPointExtension10_1 { index, body: point }),
                Err(err) if err.kind() == ErrorKind::Unsupported => {
                    extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    });
                }
                Err(err) => return Err(err),
            },
            (ENVELOPE_CLASS_ID, 1..) => match read_envelope_10_1(&mut body, max, refs) {
                Ok(envelope) => extensions.envelopes.push(LayoutEnvelopeExtension10_1 {
                    index,
                    body: envelope,
                }),
                Err(err) if err.kind() == ErrorKind::Unsupported => {
                    extensions.opaque.push(OpaqueLayoutExtension10_1 {
                        index,
                        class_id,
                        body: body.read_bytes(size)?.to_vec(),
                    });
                }
                Err(err) => return Err(err),
            },
            (GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID, 1..) => {
                extensions
                    .coordinate_systems
                    .push(LayoutCoordinateSystemExtension10_1 {
                        index,
                        body: LayoutCoordinateSystemBody10_1::Geographic(
                            read_geographic_coordinate_system_10_1(&mut body, max)?,
                        ),
                    });
            }
            (PROJECTED_COORDINATE_SYSTEM_CLASS_ID, 1..) => {
                extensions
                    .coordinate_systems
                    .push(LayoutCoordinateSystemExtension10_1 {
                        index,
                        body: LayoutCoordinateSystemBody10_1::Projected(
                            read_projected_coordinate_system_10_1(&mut body, max)?,
                        ),
                    });
            }
            (UNKNOWN_COORDINATE_SYSTEM_CLASS_ID, 1..) => {
                extensions.unknown_coordinate_systems.push(
                    LayoutUnknownCoordinateSystemExtension10_1 {
                        index,
                        body: read_unknown_coordinate_system_10_1(&mut body, max)?,
                    },
                );
            }
            (UID_CLASS_ID, 1..) => extensions.uids.push(LayoutUidExtension10_1 {
                index,
                body: read_unkeyed_uid_body_10_1(&mut body)?,
            }),
            (crate::maps::print_settings::PAPER_CLASS_ID, 1..) => {
                extensions.papers.push(LayoutPaperExtension10_1 {
                    index,
                    body: crate::maps::print_settings::read_paper_body_10_1(&mut body, max)?,
                });
            }
            (crate::maps::print_settings::EMF_PRINTER_CLASS_ID, 1..) => {
                extensions.printers.push(LayoutPrinterExtension10_1 {
                    index,
                    body: crate::maps::print_settings::PrinterBody10_1::Emf {
                        version: crate::maps::print_settings::read_simple_printer_version_10_1(
                            &mut body,
                            "EmfPrinter",
                        )?,
                    },
                });
            }
            (crate::maps::print_settings::PS_PRINTER_CLASS_ID, 1..) => {
                extensions.printers.push(LayoutPrinterExtension10_1 {
                    index,
                    body: crate::maps::print_settings::PrinterBody10_1::PostScript {
                        version: crate::maps::print_settings::read_simple_printer_version_10_1(
                            &mut body,
                            "PsPrinter",
                        )?,
                    },
                });
            }
            (crate::maps::print_settings::ARC_PRESS_PRINTER_CLASS_ID, 1..) => {
                extensions.printers.push(LayoutPrinterExtension10_1 {
                    index,
                    body: crate::maps::print_settings::PrinterBody10_1::ArcPress(
                        crate::maps::print_settings::read_arc_press_body_10_1(&mut body, max)?,
                    ),
                });
            }
            (crate::maps::map_object::ILLUMINATION_PROPS_CLASS_ID, 1..) => {
                extensions
                    .illuminations
                    .push(LayoutIlluminationExtension10_1 {
                        index,
                        body: crate::maps::map_object::read_illumination_body_10_1(&mut body)?,
                    });
            }
            _ => {
                // LayerLib 在类不可实例化时按长度跳过，零长度也不调用 Load。
                extensions.opaque.push(OpaqueLayoutExtension10_1 {
                    index,
                    class_id,
                    body: body.read_bytes(size)?.to_vec(),
                });
            }
        }
        if body.remaining() != 0 {
            return Err(invalid("PageLayout 扩展体未完整消费声明范围"));
        }
    }
    Ok(extensions)
}
