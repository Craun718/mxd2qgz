//! ArcMap 10.1 GraphicsLayer3D 与 GlobeGraphicsLayer 对象体。
//! 字段序与版本门见 docs/arcmap-10.1-dep-tail.md「三维图形容器的对象体」。

pub use crate::layers::cache_tile_reader::{
    MAP_SERVER_BASIC_SUBLAYER_CLASS_ID, MAP_SERVER_FIND_SUBLAYER_CLASS_ID,
    MAP_SERVER_IDENTIFY_SUBLAYER_CLASS_ID, MAP_SERVER_QUERY_SUBLAYER_CLASS_ID,
    MapServerBasicSublayer10_1, REST_IMAGE_SERVICE_LAYER_CLASS_ID, RESTImageServiceLayer10_1,
};
use crate::layers::cache_tile_reader::{
    is_map_server_basic_sublayer, read_map_server_basic_sublayer_10_1,
    read_rest_image_service_layer_10_1,
};
use crate::layers::feature_layer_tail::{
    LEGEND_GROUP_CLASS_ID, LegendGroupSlot10_1, read_legend_group_body_10_1,
};
pub use crate::layers::globe_layer_properties::{
    GLOBE_LAYER_INFO_CLASS_ID, GLOBE_SERVER_GROUP_LAYER_CLASS_ID, GLOBE_SERVER_LAYER_CLASS_ID,
    GlobeLayer10_1, GlobeLayerInfo10_1, GlobeServerGroupLayer10_1, GlobeServerLayer10_1,
};
use crate::layers::globe_layer_properties::{
    read_globe_layer, read_globe_server_group_layer_10_1, read_globe_server_layer_10_1,
};
pub use crate::layers::layer_extensions::LayerExtensionEntry10_1 as Graphics3dExtension10_1;
use crate::layers::layer_extensions::{
    LayerExtensionEntry10_1, read_layer_extensions_preserving_unknown_10_1,
};
use crate::layers::layer_list::{LayerBodyPrefix10_1, read_complete_layer_body_10_1};
use crate::layers::patch::{
    AREA_PATCH_CLASS_ID, LINE_PATCH_CLASS_ID, PatchBody10_1, read_patch_body_10_1,
};
use crate::maps::group_element::{
    GROUP_ELEMENT_CLASS_ID, GroupElement10_1, read_group_element_10_1,
};
use crate::maps::layer_masking::{LayerMaskingSupport10_1, known_layer_masking_support_10_1};
use crate::maps::map_frame::MapFrame10_1;
use crate::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, read_map_frame};
use crate::maps::rectangle_element::{
    CIRCLE_ELEMENT_CLASS_ID, ELLIPSE_ELEMENT_CLASS_ID, RECTANGLE_ELEMENT_CLASS_ID,
    RectShapeElement10_1, RectangleElement10_1, read_rect_shape_element_10_1,
    read_rectangle_element_10_1,
};
use crate::maps::surround_frame::{
    MAP_SURROUND_FRAME_CLASS_ID, MapSurroundFrame10_1, read_surround_frame_10_1,
};
use crate::objects::display_symbol::{
    MAX_SYMBOL_NESTING_DEPTH, SymbolSlotFull10_1, read_symbol_slot_full_10_1,
};
use crate::objects::element_body::{
    ElementBody10_1, is_known_element_class_10_1, read_element_body_of_class_10_1,
};
use crate::objects::envelope::{
    ENVELOPE_CLASS_ID, Envelope10_1, SpatialReferenceEntry10_1, read_envelope_10_1,
    read_spatial_reference_entry_10_1,
};
use crate::objects::geometry::{
    GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID,
    POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID, read_keyed_geometry_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::storage::object_stream::{ObjectHeader, read_header_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

// Geometry.dll 的 Line 类提供 IGeometry，但没有普通对象流持久化接口。
const LINE_CLASS_ID: [u8; 16] = [
    0xe0, 0x63, 0x4e, 0x6f, 0xb4, 0x5a, 0xd0, 0x11, 0xa8, 0xf6, 0x00, 0x60, 0x8c, 0x85, 0xed, 0xe5,
];

pub const GRAPHICS_LAYER_3D_CLASS_ID: [u8; 16] = [
    0xf0, 0xa8, 0x87, 0x4c, 0xe3, 0x01, 0xd4, 0x11, 0xab, 0x69, 0x00, 0x08, 0xc7, 0x3f, 0xd5, 0x0c,
];
pub const GLOBE_GRAPHICS_LAYER_CLASS_ID: [u8; 16] = [
    0x73, 0xa0, 0x15, 0xa4, 0x06, 0xcf, 0xdc, 0x4c, 0x86, 0x64, 0x43, 0x9d, 0x0d, 0x5e, 0x71, 0x69,
];
pub const GLOBE_LAYER_CLASS_ID: [u8; 16] = [
    0xdd, 0x11, 0x2e, 0xeb, 0x9d, 0x26, 0x07, 0x4e, 0xb6, 0x1a, 0x31, 0xc7, 0x66, 0x7f, 0x01, 0x67,
];
// GlobeServerLayer.dll 的 GlobeServerSubLayer::QueryInterface (0x73020e40) 提供 ILayer。
pub const GLOBE_SERVER_SUB_LAYER_CLASS_ID: [u8; 16] = [
    0x22, 0x2c, 0x3f, 0x7d, 0x65, 0x27, 0x65, 0x43, 0xad, 0x68, 0x41, 0xb7, 0xb1, 0xe6, 0x0e, 0x2c,
];
// GlobeServer.dll 的 GlobeLegendInfo::GetClassID (0x72fa62c0) 写出 5E09EE98-0FE2-4B66-9F92-A00FE376DABE。
pub const GLOBE_LEGEND_INFO_CLASS_ID: [u8; 16] = [
    0x98, 0xee, 0x09, 0x5e, 0xe2, 0x0f, 0x66, 0x4b, 0x9f, 0x92, 0xa0, 0x0f, 0xe3, 0x76, 0xda, 0xbe,
];
// Layer.dll 的 LegendGroups::GetClassID (0x7865ecc0) 写出 93942EB3-2CD2-4BFE-9937-380EC7D06E1F。
pub const LEGEND_GROUPS_CLASS_ID: [u8; 16] = [
    0xb3, 0x2e, 0x94, 0x93, 0xd2, 0x2c, 0xfe, 0x4b, 0x99, 0x37, 0x38, 0x0e, 0xc7, 0xd0, 0x6e, 0x1f,
];
// CartoXProvider.dll 的 MapServerLegendGroups::GetClassID (0x6ce8f810)。
pub const MAP_SERVER_LEGEND_GROUPS_CLASS_ID: [u8; 16] = [
    0x07, 0xce, 0x28, 0x6e, 0x2e, 0xea, 0xd4, 0x41, 0x91, 0x61, 0x06, 0x22, 0x70, 0x8d, 0x62, 0xad,
];
// CartoXProvider.dll 的 MapServerLegendGroup::GetClassID (0x6ce474d0)。
pub const MAP_SERVER_LEGEND_GROUP_CLASS_ID: [u8; 16] = [
    0xe5, 0x91, 0x4c, 0x2c, 0x4e, 0xfa, 0x04, 0x4d, 0x8e, 0x30, 0xe5, 0xbe, 0x24, 0x74, 0x97, 0x00,
];
// CartoXProvider.dll 的 MapServerLegendClasses::GetClassID (0x6ce8f250)。
pub const MAP_SERVER_LEGEND_CLASSES_CLASS_ID: [u8; 16] = [
    0x53, 0xef, 0x31, 0xc3, 0x91, 0x0b, 0x49, 0x42, 0x98, 0xde, 0x79, 0x27, 0xab, 0x20, 0x0b, 0xc2,
];
// CartoXProvider.dll 的 MapServerLegendClass::GetClassID (0x6ce46620)。
pub const MAP_SERVER_LEGEND_CLASS_CLASS_ID: [u8; 16] = [
    0x5f, 0xfc, 0x51, 0x36, 0xc0, 0x0e, 0x80, 0x43, 0x92, 0x91, 0x8a, 0x0e, 0x5c, 0xe3, 0xea, 0xa6,
];
// CartoXProvider.dll 的 MapServerLegendPatch::GetClassID (0x6ce4a530)。
pub const MAP_SERVER_LEGEND_PATCH_CLASS_ID: [u8; 16] = [
    0x58, 0x8b, 0xdb, 0x5c, 0x2b, 0xb8, 0x64, 0x43, 0x97, 0x5a, 0x67, 0x67, 0xf9, 0x98, 0x59, 0xe1,
];

#[derive(Debug, Clone, PartialEq)]
pub struct Graphics3dObject10_1<T> {
    pub entry: ObjectEntry10_1,
    pub body: Option<Box<T>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Graphics3dElement10_1 {
    pub element: Graphics3dObject10_1<ElementBody10_1>,
    /// 矩形的新对象体；对象头仍保存在 element.entry。
    pub rectangle: Option<Box<RectangleElement10_1>>,
    /// 圆或椭圆的新对象体，类由 element.entry 区分。
    pub circle_or_ellipse: Option<Box<RectShapeElement10_1>>,
    /// 组的新对象体；对象头仍保存在 element.entry。
    pub group: Option<Box<GroupElement10_1>>,
    /// 地图框的新对象体；对象头仍保存在 element.entry。
    pub map_frame: Option<Box<MapFrame10_1>>,
    /// 装饰框的新对象体；对象头仍保存在 element.entry。
    pub surround_frame: Option<Box<MapSurroundFrame10_1>>,
    pub globe_properties: Option<GlobeElementProperties10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobeElementProperties10_1 {
    /// 定宽属性的原始字节，按流中先后顺序保存。字节数由对象版本决定。
    pub raw: Vec<u8>,
    /// 版本 6 有一个几何槽，版本 7 有两个。
    pub geometries: Vec<Graphics3dObject10_1<GeometryBody10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Graphics3dTail10_1 {
    Scene {
        version_2_short: Option<i16>,
        spatial_reference: Option<SpatialReferenceEntry10_1>,
        extensions: Option<Vec<LayerExtensionEntry10_1>>,
        version_5_short: Option<i16>,
    },
    Globe {
        extensions: Vec<LayerExtensionEntry10_1>,
        shorts: [i16; 2],
        envelopes: Option<[Graphics3dObject10_1<Envelope10_1>; 2]>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Graphics3dLayer10_1 {
    pub version: u16,
    pub name: String,
    pub shorts: Vec<i16>,
    pub associated_layer: ObjectEntry10_1,
    pub associated_layer_body: Option<Box<LayerBodyPrefix10_1>>,
    /// GlobeLayers.dll 的 GlobeLayer 新对象体，头部保存在 associated_layer。
    pub associated_globe_layer: Option<Box<GlobeLayer10_1>>,
    /// GlobeServerLayer.dll 的 GlobeServerSubLayer 新对象体，头部保存在 associated_layer。
    pub associated_globe_server_sub_layer: Option<Box<GlobeServerSubLayer10_1>>,
    /// GlobeServerLayer.dll 的 GlobeServerGroupLayer 新对象体，头部保存在 associated_layer。
    pub associated_globe_server_group_layer: Option<Box<GlobeServerGroupLayer10_1>>,
    /// GlobeServerLayer.dll 的 GlobeServerLayer 新对象体，头部保存在 associated_layer。
    pub associated_globe_server_layer: Option<Box<GlobeServerLayer10_1>>,
    /// MapServerLayer.dll 的 RESTImageServiceLayer 新对象体，头部保存在 associated_layer。
    pub associated_rest_image_service_layer: Option<Box<RESTImageServiceLayer10_1>>,
    /// MapServerLayer.dll 的 MapServerBasicSublayer 四类共用对象体，头部保存在 associated_layer。
    pub associated_map_server_sublayer: Option<Box<MapServerBasicSublayer10_1>>,
    pub envelope: Graphics3dObject10_1<Envelope10_1>,
    pub element_count: i32,
    pub elements: Vec<Graphics3dElement10_1>,
    pub tail: Graphics3dTail10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LegendGroups10_1 {
    pub version: i16,
    pub count: i32,
    pub groups: Vec<LegendGroupSlot10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapServerLegendPatch10_1 {
    pub version: i16,
    pub values: [f64; 3],
    pub line_patch: Graphics3dObject10_1<PatchBody10_1>,
    pub area_patch: Graphics3dObject10_1<PatchBody10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapServerLegendClass10_1 {
    pub version: i16,
    pub label: String,
    pub description: String,
    pub legend_patch: Graphics3dObject10_1<MapServerLegendPatch10_1>,
    pub symbol: SymbolSlotFull10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapServerLegendClasses10_1 {
    pub version: i16,
    pub count: i32,
    pub classes: Vec<Graphics3dObject10_1<MapServerLegendClass10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapServerLegendGroup10_1 {
    pub version: i16,
    pub heading: String,
    pub legend_classes: Graphics3dObject10_1<MapServerLegendClasses10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapServerLegendGroups10_1 {
    pub version: i16,
    pub count: i32,
    pub groups: Vec<Graphics3dObject10_1<MapServerLegendGroup10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobeLegendInfo10_1 {
    pub version: i16,
    pub layer_id: i32,
    pub layer_name: String,
    pub legend_groups: Graphics3dObject10_1<LegendGroups10_1>,
    /// CartoXProvider.dll 的 MapServerLegendGroups 新对象体，头部保存在 legend_groups.entry。
    pub map_server_legend_groups: Option<Box<MapServerLegendGroups10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GlobeServerSubLayer10_1 {
    pub version: i16,
    pub name: String,
    pub short_field: i16,
    pub legend_info: Graphics3dObject10_1<GlobeLegendInfo10_1>,
}

fn validate_back_ref_class(
    entry: &mut ObjectEntry10_1,
    refs: &RefTable10_1,
    expected: [u8; 16],
    what: &str,
) -> io::Result<()> {
    if let ObjectEntry10_1::BackReference { class_id, key } = entry {
        if refs.contains_map(*key) {
            return Err(unsupported(&crate::maps::map_object::MAP_CLASS_ID, what));
        }
        let candidate = refs.registered_class(*key).unwrap_or(*class_id);
        if candidate != expected {
            return Err(unsupported(&candidate, what));
        }
        *class_id = candidate;
    }
    Ok(())
}

fn read_map_server_legend_patch(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapServerLegendPatch10_1> {
    // MapServerLegendPatch::Load (0x6ce4a570) 对版本做有符号 <= 1 检查。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("MapServerLegendPatch 版本 {version} 超出 <= 1"),
        ));
    }
    let values = [r.read_f64_le()?, r.read_f64_le()?, r.read_f64_le()?];
    let mut line_patch = read_object(r, refs, |cls, key, r, refs| {
        if *cls != LINE_PATCH_CLASS_ID {
            return Err(unsupported(cls, "MapServerLegendPatch 的 ILinePatch 槽"));
        }
        let body = read_patch_body_10_1(r, max, refs, key)?;
        if body.stop.is_some() {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "MapServerLegendPatch 的 LinePatch 体包含未支持子对象",
            ));
        }
        Ok(body)
    })?;
    validate_back_ref_class(
        &mut line_patch.entry,
        refs,
        LINE_PATCH_CLASS_ID,
        "MapServerLegendPatch 的 ILinePatch 回引",
    )?;
    let mut area_patch = read_object(r, refs, |cls, key, r, refs| {
        if *cls != AREA_PATCH_CLASS_ID {
            return Err(unsupported(cls, "MapServerLegendPatch 的 IAreaPatch 槽"));
        }
        let body = read_patch_body_10_1(r, max, refs, key)?;
        if body.stop.is_some() {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "MapServerLegendPatch 的 AreaPatch 体包含未支持子对象",
            ));
        }
        Ok(body)
    })?;
    validate_back_ref_class(
        &mut area_patch.entry,
        refs,
        AREA_PATCH_CLASS_ID,
        "MapServerLegendPatch 的 IAreaPatch 回引",
    )?;
    Ok(MapServerLegendPatch10_1 {
        version,
        values,
        line_patch,
        area_patch,
    })
}

fn read_map_server_legend_class(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapServerLegendClass10_1> {
    // MapServerLegendClass::Load (0x6ce46660) 对版本做有符号 <= 1 检查。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("MapServerLegendClass 版本 {version} 超出 <= 1"),
        ));
    }
    let label = read_string_10_1(r, max)?;
    let description = read_string_10_1(r, max)?;
    let mut legend_patch = read_object(r, refs, |cls, _, r, refs| {
        if *cls != MAP_SERVER_LEGEND_PATCH_CLASS_ID {
            return Err(unsupported(
                cls,
                "MapServerLegendClass 的 IMapServerLegendPatch 槽",
            ));
        }
        read_map_server_legend_patch(r, max, refs)
    })?;
    validate_back_ref_class(
        &mut legend_patch.entry,
        refs,
        MAP_SERVER_LEGEND_PATCH_CLASS_ID,
        "MapServerLegendClass 的 IMapServerLegendPatch 回引",
    )?;
    let symbol = read_symbol_slot_full_10_1(r, max, refs, MAX_SYMBOL_NESTING_DEPTH)?;
    if let SymbolSlotFull10_1::Unsupported { class_id, .. } = &symbol {
        return Err(unsupported(class_id, "MapServerLegendClass 的 ISymbol 槽"));
    }
    Ok(MapServerLegendClass10_1 {
        version,
        label,
        description,
        legend_patch,
        symbol,
    })
}

fn read_map_server_legend_classes(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapServerLegendClasses10_1> {
    // MapServerLegendClasses 共用 Load (0x6ce8d700)，对版本做有符号 <= 1 检查。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("MapServerLegendClasses 版本 {version} 超出 <= 1"),
        ));
    }
    let (count, iterations) = read_count(r, 16)?;
    let mut classes = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let mut slot = read_object(r, refs, |cls, _, r, refs| {
            if *cls != MAP_SERVER_LEGEND_CLASS_CLASS_ID {
                return Err(unsupported(
                    cls,
                    "MapServerLegendClasses 的 IMapServerLegendClass 槽",
                ));
            }
            read_map_server_legend_class(r, max, refs)
        })?;
        validate_back_ref_class(
            &mut slot.entry,
            refs,
            MAP_SERVER_LEGEND_CLASS_CLASS_ID,
            "MapServerLegendClasses 的 IMapServerLegendClass 回引",
        )?;
        classes.push(slot);
    }
    Ok(MapServerLegendClasses10_1 {
        version,
        count,
        classes,
    })
}

fn read_map_server_legend_group(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapServerLegendGroup10_1> {
    // MapServerLegendGroup::Load (0x6ce47510) 对版本做有符号 <= 1 检查。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("MapServerLegendGroup 版本 {version} 超出 <= 1"),
        ));
    }
    let heading = read_string_10_1(r, max)?;
    let mut legend_classes = read_object(r, refs, |cls, _, r, refs| {
        if *cls != MAP_SERVER_LEGEND_CLASSES_CLASS_ID {
            return Err(unsupported(
                cls,
                "MapServerLegendGroup 的 IMapServerLegendClasses 槽",
            ));
        }
        read_map_server_legend_classes(r, max, refs)
    })?;
    validate_back_ref_class(
        &mut legend_classes.entry,
        refs,
        MAP_SERVER_LEGEND_CLASSES_CLASS_ID,
        "MapServerLegendGroup 的 IMapServerLegendClasses 回引",
    )?;
    Ok(MapServerLegendGroup10_1 {
        version,
        heading,
        legend_classes,
    })
}

fn read_map_server_legend_groups(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapServerLegendGroups10_1> {
    // MapServerLegendGroups::Load (0x6ce8d700) 对版本做有符号 <= 1 检查。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("MapServerLegendGroups 版本 {version} 超出 <= 1"),
        ));
    }
    let (count, iterations) = read_count(r, 16)?;
    let mut groups = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let mut slot = read_object(r, refs, |cls, _, r, refs| {
            if *cls != MAP_SERVER_LEGEND_GROUP_CLASS_ID {
                return Err(unsupported(
                    cls,
                    "MapServerLegendGroups 的 IMapServerLegendGroup 槽",
                ));
            }
            read_map_server_legend_group(r, max, refs)
        })?;
        validate_back_ref_class(
            &mut slot.entry,
            refs,
            MAP_SERVER_LEGEND_GROUP_CLASS_ID,
            "MapServerLegendGroups 的 IMapServerLegendGroup 回引",
        )?;
        groups.push(slot);
    }
    Ok(MapServerLegendGroups10_1 {
        version,
        count,
        groups,
    })
}

fn read_legend_groups(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<LegendGroups10_1> {
    // LegendGroups::Load (0x7865e430) 对版本做有符号 <= 1 检查，超出则返回 E_FAIL。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("LegendGroups 版本 {version} 超出 <= 1"),
        ));
    }
    let (count, iterations) = read_count(r, 16)?;
    let mut groups = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        let entry = read_object_entry_10_1(r, refs)?;
        let slot = match entry {
            ObjectEntry10_1::Null => LegendGroupSlot10_1::Null,
            ObjectEntry10_1::BackReference { class_id, key } => {
                if refs.contains_map(key) {
                    return Err(unsupported(
                        &crate::maps::map_object::MAP_CLASS_ID,
                        "LegendGroups 的 ILegendGroup 回引",
                    ));
                }
                let candidate = refs.registered_class(key).unwrap_or(class_id);
                if candidate != LEGEND_GROUP_CLASS_ID {
                    return Err(unsupported(&candidate, "LegendGroups 的 ILegendGroup 回引"));
                }
                LegendGroupSlot10_1::BackReference {
                    class_id: candidate,
                    key,
                }
            }
            ObjectEntry10_1::NewObject { class_id, key } => {
                if class_id != LEGEND_GROUP_CLASS_ID {
                    return Err(unsupported(&class_id, "LegendGroups 的 ILegendGroup 槽"));
                }
                let group = read_legend_group_body_10_1(r, max, refs, key)?;
                if group.stop.is_some() {
                    return Err(io::Error::new(
                        ErrorKind::Unsupported,
                        "LegendGroups 的 LegendGroup 体包含未支持的子对象",
                    ));
                }
                LegendGroupSlot10_1::LegendGroup(Box::new(group))
            }
        };
        groups.push(slot);
    }
    Ok(LegendGroups10_1 {
        version,
        count,
        groups,
    })
}

pub(super) fn read_globe_legend_info(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<GlobeLegendInfo10_1> {
    // GlobeLegendInfo::Load (0x72fa6580) 对版本做有符号 <= 1 检查，超出则返回 E_FAIL。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("GlobeLegendInfo 版本 {version} 超出 <= 1"),
        ));
    }
    let layer_id = r.read_u32_le()? as i32;
    let layer_name = read_string_10_1(r, max)?;
    let mut entry = read_object_entry_10_1(r, refs)?;
    let mut body = None;
    let mut map_server_legend_groups = None;
    if let ObjectEntry10_1::NewObject { class_id, .. } = entry {
        if class_id == LEGEND_GROUPS_CLASS_ID {
            body = Some(Box::new(read_legend_groups(r, max, refs)?));
        } else if class_id == MAP_SERVER_LEGEND_GROUPS_CLASS_ID {
            map_server_legend_groups = Some(Box::new(read_map_server_legend_groups(r, max, refs)?));
        } else {
            return Err(unsupported(
                &class_id,
                "GlobeLegendInfo 的 ILegendGroups 槽",
            ));
        }
    }
    if let ObjectEntry10_1::BackReference { class_id, key } = &mut entry {
        if refs.contains_map(*key) {
            return Err(unsupported(
                &crate::maps::map_object::MAP_CLASS_ID,
                "GlobeLegendInfo 的 ILegendGroups 回引",
            ));
        }
        let candidate = refs.registered_class(*key).unwrap_or(*class_id);
        if !matches!(
            candidate,
            LEGEND_GROUPS_CLASS_ID | MAP_SERVER_LEGEND_GROUPS_CLASS_ID
        ) {
            return Err(unsupported(
                &candidate,
                "GlobeLegendInfo 的 ILegendGroups 回引",
            ));
        }
        *class_id = candidate;
    }
    Ok(GlobeLegendInfo10_1 {
        version,
        layer_id,
        layer_name,
        legend_groups: Graphics3dObject10_1 { entry, body },
        map_server_legend_groups,
    })
}

fn read_globe_server_sub_layer(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<GlobeServerSubLayer10_1> {
    // GlobeServerSubLayer::Load (0x73021390) 对版本做有符号 <= 1 检查，超出则返回 E_FAIL。
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("GlobeServerSubLayer 版本 {version} 超出 <= 1"),
        ));
    }
    let name = read_string_10_1(r, max)?;
    let short_field = r.read_u16_le()? as i16;
    let mut legend_info = read_object(r, refs, |cls, _, r, refs| {
        if *cls != GLOBE_LEGEND_INFO_CLASS_ID {
            return Err(unsupported(
                cls,
                "GlobeServerSubLayer 的 IGlobeLegendInfo 槽",
            ));
        }
        read_globe_legend_info(r, max, refs)
    })?;
    if let ObjectEntry10_1::BackReference { class_id, key } = &mut legend_info.entry {
        if refs.contains_map(*key) {
            return Err(unsupported(
                &crate::maps::map_object::MAP_CLASS_ID,
                "GlobeServerSubLayer 的 IGlobeLegendInfo 回引",
            ));
        }
        let candidate = refs.registered_class(*key).unwrap_or(*class_id);
        if candidate != GLOBE_LEGEND_INFO_CLASS_ID {
            return Err(unsupported(
                &candidate,
                "GlobeServerSubLayer 的 IGlobeLegendInfo 回引",
            ));
        }
        *class_id = candidate;
    }
    Ok(GlobeServerSubLayer10_1 {
        version,
        name,
        short_field,
        legend_info,
    })
}

fn unsupported(cls: &[u8; 16], what: &str) -> io::Error {
    io::Error::new(
        ErrorKind::Unsupported,
        format!("{what}：未支持的类 {}", crate::storage::class_id_hex(cls)),
    )
}

fn read_object<T>(
    r: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    read_body: impl FnOnce(&[u8; 16], u32, &mut Reader<'_>, &mut RefTable10_1) -> io::Result<T>,
) -> io::Result<Graphics3dObject10_1<T>> {
    let entry = read_object_entry_10_1(r, refs)?;
    let body = match entry {
        ObjectEntry10_1::NewObject { class_id, key } => {
            Some(Box::new(read_body(&class_id, key, r, refs)?))
        }
        _ => None,
    };
    Ok(Graphics3dObject10_1 { entry, body })
}

pub(super) fn read_envelope(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<Graphics3dObject10_1<Envelope10_1>> {
    let mut envelope = read_object(r, refs, |cls, _, r, refs| {
        if *cls != ENVELOPE_CLASS_ID {
            return Err(unsupported(cls, "三维图形容器的 IEnvelope 槽"));
        }
        read_envelope_10_1(r, max, refs)
    })?;
    if let ObjectEntry10_1::BackReference { class_id, key } = &mut envelope.entry
        && let Some(registered) = refs.registered_class(*key)
    {
        if registered != ENVELOPE_CLASS_ID {
            return Err(unsupported(&registered, "三维图形容器的 IEnvelope 回引"));
        }
        *class_id = registered;
    }
    Ok(envelope)
}

fn read_count(r: &mut Reader<'_>, min_entry_bytes: usize) -> io::Result<(i32, usize)> {
    let count = r.read_u32_le()? as i32;
    let iterations = count.max(0) as usize;
    if iterations > r.remaining() / min_entry_bytes {
        return Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            format!("三维图形容器计数 {count} 超出剩余字节"),
        ));
    }
    Ok((count, iterations))
}

fn read_globe_element_properties(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    version: u16,
) -> io::Result<GlobeElementProperties10_1> {
    // 版本 2 起的七组 double×3 向量和其间的定宽标量。
    let flags_and_scales = 3 + 4 + usize::from(version >= 3) + 2 + 2 * 8;
    let vectors_and_flags = 1 + 24 + 4 + 4 + 1 + 3 * 24 + 2 + 24 + 1 + 2 * 24;
    let version_5_fields = if version >= 5 {
        2 * 8 + 4 * 4 + 3 * 2 + 4
    } else {
        0
    };
    let raw = r
        .read_bytes(flags_and_scales + vectors_and_flags + version_5_fields + 1 + 8)?
        .to_vec();
    let mut geometries = Vec::new();
    for _ in 6..=version {
        let mut geometry = read_object(r, refs, |cls, key, r, refs| {
            read_keyed_geometry_body_10_1(cls, key, r, max, refs)
        })?;
        if let ObjectEntry10_1::BackReference { class_id, key } = &mut geometry.entry
            && let Some(registered) = refs.registered_class(*key)
        {
            if !matches!(
                registered,
                ENVELOPE_CLASS_ID
                    | GEOMETRY_BAG_CLASS_ID
                    | LINE_CLASS_ID
                    | MULTIPATCH_CLASS_ID
                    | MULTIPOINT_CLASS_ID
                    | POINT_CLASS_ID
                    | POLYGON_CLASS_ID
                    | POLYLINE_CLASS_ID
            ) {
                return Err(unsupported(
                    &registered,
                    "Globe 元素附加属性的 IGeometry 回引",
                ));
            }
            *class_id = registered;
        }
        geometries.push(geometry);
    }
    Ok(GlobeElementProperties10_1 { raw, geometries })
}

/// 在对象头后读取三维图形容器，只有完整读出时才提交游标和登记表。
/// 关联图层的新对象须完整解析。未知元素或几何按错误回滚；未知扩展按声明长度保留。
pub fn read_graphics_3d_layer_10_1(
    class_id: &[u8; 16],
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
) -> io::Result<Graphics3dLayer10_1> {
    let (globe, max_version, short_count) = match *class_id {
        GRAPHICS_LAYER_3D_CLASS_ID => (false, 5, 4),
        GLOBE_GRAPHICS_LAYER_CLASS_ID => (true, 7, 2),
        _ => return Err(unsupported(class_id, "三维图形容器")),
    };
    let mut r = reader.clone();
    let mut refs = table.clone();
    let version = r.read_u16_le()?;
    if !(1..=max_version).contains(&version) {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("三维图形容器版本 {version} 超出 1..={max_version}"),
        ));
    }
    let name = read_string_10_1(&mut r, max)?;
    let shorts = (0..short_count)
        .map(|_| r.read_u16_le().map(|n| n as i16))
        .collect::<io::Result<_>>()?;
    let mut associated_layer = read_object_entry_10_1(&mut r, &mut refs)?;
    let mut associated_layer_body = None;
    let mut associated_globe_layer = None;
    let mut associated_globe_server_sub_layer = None;
    let mut associated_globe_server_group_layer = None;
    let mut associated_globe_server_layer = None;
    let mut associated_rest_image_service_layer = None;
    let mut associated_map_server_sublayer = None;
    if let ObjectEntry10_1::NewObject { class_id, .. } = associated_layer {
        if class_id == GLOBE_LAYER_CLASS_ID {
            associated_globe_layer =
                Some(Box::new(refs.with_nested_graphics(|refs| {
                    read_globe_layer(&mut r, max, refs)
                })?));
        } else if class_id == GLOBE_SERVER_SUB_LAYER_CLASS_ID {
            associated_globe_server_sub_layer = Some(Box::new(read_globe_server_sub_layer(
                &mut r, max, &mut refs,
            )?));
        } else if class_id == GLOBE_SERVER_GROUP_LAYER_CLASS_ID {
            associated_globe_server_group_layer =
                Some(Box::new(refs.with_nested_graphics(|refs| {
                    read_globe_server_group_layer_10_1(&mut r, max, refs)
                })?));
        } else if class_id == GLOBE_SERVER_LAYER_CLASS_ID {
            associated_globe_server_layer =
                Some(Box::new(refs.with_nested_graphics(|refs| {
                    read_globe_server_layer_10_1(&mut r, max, refs)
                })?));
        } else if class_id == REST_IMAGE_SERVICE_LAYER_CLASS_ID {
            associated_rest_image_service_layer = Some(Box::new(
                read_rest_image_service_layer_10_1(&mut r, max, &mut refs)?,
            ));
        } else if is_map_server_basic_sublayer(&class_id) {
            associated_map_server_sublayer = Some(Box::new(read_map_server_basic_sublayer_10_1(
                &mut r, max, &mut refs,
            )?));
        } else {
            associated_layer_body = Some(Box::new(read_complete_layer_body_10_1(
                &mut r, class_id, max, &mut refs,
            )?));
        }
    }
    if let ObjectEntry10_1::BackReference { class_id, key } = &mut associated_layer {
        if refs.contains_map(*key) {
            return Err(unsupported(
                &crate::maps::map_object::MAP_CLASS_ID,
                "三维图形容器的 ILayer 回引",
            ));
        }
        // 有登记类时以实际实例为准；只有键的旧上下文至少要能识别头部类。
        let candidate = refs.registered_class(*key).unwrap_or(*class_id);
        if !is_map_server_basic_sublayer(&candidate)
            && !matches!(
                candidate,
                GLOBE_LAYER_CLASS_ID
                    | GLOBE_SERVER_SUB_LAYER_CLASS_ID
                    | GLOBE_SERVER_GROUP_LAYER_CLASS_ID
                    | GLOBE_SERVER_LAYER_CLASS_ID
                    | REST_IMAGE_SERVICE_LAYER_CLASS_ID
            )
            && known_layer_masking_support_10_1(&candidate) == LayerMaskingSupport10_1::Unresolved
        {
            return Err(unsupported(&candidate, "三维图形容器的 ILayer 回引"));
        }
        *class_id = candidate;
    }
    let envelope = read_envelope(&mut r, max, &mut refs)?;
    let (element_count, iterations) = read_count(&mut r, 16)?;
    let mut elements = Vec::new();
    for _ in 0..iterations {
        let header = read_header_10_1(&mut r.clone())?;
        let mut item = Graphics3dElement10_1 {
            element: Graphics3dObject10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            rectangle: None,
            circle_or_ellipse: None,
            group: None,
            map_frame: None,
            surround_frame: None,
            globe_properties: None,
        };
        if let ObjectHeader::Object { class_id, key } = header
            && !refs.contains(key)
        {
            let is_map = |key| table.contains_map(key);
            item.element.entry = ObjectEntry10_1::NewObject { class_id, key };
            match class_id {
                RECTANGLE_ELEMENT_CLASS_ID => {
                    item.rectangle = Some(Box::new(read_rectangle_element_10_1(
                        &mut r, max, &mut refs,
                    )?));
                }
                CIRCLE_ELEMENT_CLASS_ID | ELLIPSE_ELEMENT_CLASS_ID => {
                    item.circle_or_ellipse = Some(Box::new(read_rect_shape_element_10_1(
                        &mut r, max, &mut refs, class_id,
                    )?));
                }
                GROUP_ELEMENT_CLASS_ID => {
                    item.group = Some(Box::new(read_group_element_10_1(
                        &mut r, 0, max, &mut refs, &is_map,
                    )?));
                }
                MAP_FRAME_CLASS_ID => {
                    item.map_frame = Some(Box::new(read_map_frame(
                        &mut r, 0, max, &mut refs, &is_map,
                    )?));
                }
                MAP_SURROUND_FRAME_CLASS_ID => {
                    item.surround_frame = Some(Box::new(read_surround_frame_10_1(
                        &mut r, 0, max, &mut refs, &is_map,
                    )?));
                }
                _ => {
                    read_object_entry_10_1(&mut r, &mut refs)?;
                    let body = read_element_body_of_class_10_1(&class_id, &mut r, max, &mut refs)?;
                    if let Some(stop) = body.stop() {
                        return Err(io::Error::new(ErrorKind::Unsupported, stop.describe()));
                    }
                    item.element.body = Some(Box::new(body));
                }
            }
        } else {
            item.element.entry = read_object_entry_10_1(&mut r, &mut refs)?;
        }
        if let ObjectEntry10_1::BackReference { class_id, key } = &mut item.element.entry {
            // 部分 Map 入口只记录了键和 Map 身份，没有登记磁盘 CLSID。
            if refs.contains_map(*key) {
                return Err(unsupported(
                    &crate::maps::map_object::MAP_CLASS_ID,
                    "三维图形容器的 IElement 回引",
                ));
            }
            if let Some(registered) = refs.registered_class(*key) {
                if !is_known_element_class_10_1(&registered) {
                    return Err(unsupported(&registered, "三维图形容器的 IElement 回引"));
                }
                *class_id = registered;
            }
        }
        item.globe_properties = (globe && version >= 2)
            .then(|| read_globe_element_properties(&mut r, max, &mut refs, version))
            .transpose()?;
        elements.push(item);
    }
    let tail = if globe {
        let extensions = read_layer_extensions_preserving_unknown_10_1(&mut r, max, &mut refs)?;
        let shorts = [r.read_u16_le()? as i16, r.read_u16_le()? as i16];
        let envelopes = (version >= 4)
            .then(|| {
                Ok::<_, io::Error>([
                    read_envelope(&mut r, max, &mut refs)?,
                    read_envelope(&mut r, max, &mut refs)?,
                ])
            })
            .transpose()?;
        Graphics3dTail10_1::Globe {
            extensions,
            shorts,
            envelopes,
        }
    } else {
        Graphics3dTail10_1::Scene {
            version_2_short: (version >= 2)
                .then(|| r.read_u16_le().map(|n| n as i16))
                .transpose()?,
            spatial_reference: (version >= 3)
                .then(|| read_spatial_reference_entry_10_1(&mut r, max, &mut refs))
                .transpose()?,
            extensions: (version >= 4)
                .then(|| read_layer_extensions_preserving_unknown_10_1(&mut r, max, &mut refs))
                .transpose()?,
            version_5_short: (version >= 5)
                .then(|| r.read_u16_le().map(|n| n as i16))
                .transpose()?,
        }
    };
    *reader = r;
    *table = refs;
    Ok(Graphics3dLayer10_1 {
        version,
        name,
        shorts,
        associated_layer,
        associated_layer_body,
        associated_globe_layer,
        associated_globe_server_sub_layer,
        associated_globe_server_group_layer,
        associated_globe_server_layer,
        associated_rest_image_service_layer,
        associated_map_server_sublayer,
        envelope,
        element_count,
        elements,
        tail,
    })
}

#[cfg(test)]
#[path = "../../tests/layers/graphics_3d_unit.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/layers/globe_server_sublayer_unit.rs"]
mod globe_server_sublayer_tests;

#[cfg(test)]
#[path = "../../tests/layers/rest_image_service_layer_unit.rs"]
mod rest_image_service_layer_tests;

#[cfg(test)]
#[path = "../../tests/layers/map_server_sublayer_unit.rs"]
mod map_server_sublayer_tests;
