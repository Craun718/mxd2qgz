//! PageLayout 尾段数据结构与类标识常量。
use crate::layers::cache_tile_reader::AgsServerConnectionName10_1;
use crate::maps::map_object::{BookmarkElement10_1, MapPrefix10_1, MapSuffix10_1};
use crate::maps::map_surround::LegendPrefix10_1;
use crate::maps::map_surround_family::{
    LegendFormatBody10_1, MapTitleBody10_1, MarkerNorthArrowBody10_1, ScaleLineBody10_1,
    ScaleTextBody10_1, ScalebarBody10_1, ScalebarSubclassBody10_1,
};
use crate::objects::display_color::ColorSlot10_1;
use crate::objects::element_decor::DecorSlot10_1;
use crate::objects::envelope::Envelope10_1;
use crate::objects::geometry::{GeometryBody10_1, PointBody10_1};
use crate::objects::property_set::PropertySetObjectStream10_1;
use crate::objects::spatial_reference::ProjectedCoordinateSystem10_1;
use crate::objects::spatial_reference_slots::{
    GeographicCoordinateSystem10_1, UnknownCoordinateSystem10_1,
};
use crate::objects::uid::UnkeyedUidBody10_1;
use crate::storage::object_refs::ObjectEntry10_1;

pub(super) const PAGE: [u8; 16] = [
    0x6f, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];
pub(super) const RULER: [u8; 16] = [
    0xac, 0x81, 0xe0, 0x31, 0x02, 0xcb, 0xd1, 0x11, 0x87, 0x6c, 0, 0, 0xf8, 0x75, 0x17, 0x20,
];
pub(super) const GRID: [u8; 16] = [
    0xad, 0x81, 0xe0, 0x31, 0x02, 0xcb, 0xd1, 0x11, 0x87, 0x6c, 0, 0, 0xf8, 0x75, 0x17, 0x20,
];
pub(super) const GUIDES: [u8; 16] = [
    0xae, 0x81, 0xe0, 0x31, 0x02, 0xcb, 0xd1, 0x11, 0x87, 0x6c, 0, 0, 0xf8, 0x75, 0x17, 0x20,
];
/// PageLayout.dll 10.1.0.3035 GraphicSnapEnvironment（GetClassID 0x7b6f9850）。
pub(super) const SNAP_ENVIRONMENT: [u8; 16] = [
    0xf7, 0x87, 0xfd, 0x56, 0xce, 0xdd, 0xd1, 0x11, 0x87, 0x78, 0, 0, 0xf8, 0x75, 0x17, 0x20,
];
pub(super) const OPTIMIZATION_EXTENSION: [u8; 16] = [
    0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba, 0x0e,
];

pub(super) const OPTIMIZATION_APP_EXTENSION: [u8; 16] = [
    0xbb, 0xd3, 0x13, 0x06, 0xfd, 0x0e, 0xc5, 0x45, 0x85, 0x1c, 0x4b, 0x25, 0xdf, 0xfa, 0x31, 0x2e,
];

pub(super) const SHARE_INFO: [u8; 16] = [
    0x4f, 0x27, 0x02, 0x8f, 0x37, 0x29, 0x8e, 0x4e, 0xab, 0x1d, 0x0f, 0xd0, 0x1b, 0x3a, 0x20, 0x8b,
];

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutSlot10_1<T> {
    pub entry: ObjectEntry10_1,
    pub body: Option<T>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Page10_1 {
    pub version: u16,
    pub paper_id: u32,
    pub raw_8c: u32,
    pub orientation: u16,
    /// `IPage::Units` 的 `esriUnits` 持久化值，宽高与元素几何的单位。
    /// PageLayout.dll 10.1.0.3035：Load `0x7b6aaee0` 在 orientation 之后
    /// 读入完整对象 `+0x38`，Save `0x7b6ab2f0` 写回同一字段，getter
    /// `0x7b6abca0` 读接口 `+0x20`（即完整对象 `+0x38`）。
    pub units: u32,
    pub size: [f64; 2],
    pub stored_printable_extent: [f64; 4],
    pub raw_shorts: [u16; 2],
    pub color: ColorSlot10_1,
    pub border: DecorSlot10_1,
    pub background: DecorSlot10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RulerSettings10_1 {
    pub version: u16,
    pub interval: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SnapGrid10_1 {
    pub version: u16,
    pub raw_short: u16,
    pub spacing: [f64; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct SnapGuides10_1 {
    pub version: u16,
    pub positions: Vec<f64>,
    pub raw_short: u16,
    pub raw_long: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphicSnapEnvironment10_1 {
    pub version: u16,
    pub tolerance: f64,
    pub agent_classes: Vec<[u8; 16]>,
    pub extra_class_ids: Vec<[u8; 16]>,
}

pub(crate) const CONVERTER_OPTION: [u8; 16] = [
    0x24, 0x42, 0x31, 0x97, 0xa2, 0x2d, 0x39, 0x49, 0xac, 0xc5, 0xdd, 0x7c, 0x0a, 0x7b, 0xfc, 0x8b,
];

#[derive(Debug, Clone, PartialEq)]
pub struct ConverterOption10_1 {
    pub version: i16,
    pub raw_long: u32,
    pub properties: LayoutSlot10_1<ConverterProperties10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConverterProperties10_1 {
    PropertySet(Box<PropertySetObjectStream10_1>),
    RasterTemplate(Box<crate::layers::image_server_rules::RasterFunctionArgumentsBody10_1>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPrepareResult10_1 {
    pub version: i16,
    pub raw_longs: [u32; 2],
    pub converter: LayoutSlot10_1<ConverterOption10_1>,
    pub objects: Vec<ObjectEntry10_1>,
    pub legacy_map: Option<LayoutSlot10_1<Box<(MapPrefix10_1, MapSuffix10_1)>>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapOptimizationExtension10_1 {
    pub version: u16,
    pub prepare_results: Vec<LayoutPrepareResult10_1>,
    pub string_2: Option<String>,
    pub values_3: Option<[u32; 2]>,
    pub server_connection: Option<LayoutSlot10_1<AgsServerConnectionName10_1>>,
    pub flag_4: Option<u8>,
    pub flag_5: Option<u8>,
    pub values_6: Option<[u32; 2]>,
    pub string_6: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapOptimizationAppExtension10_1 {
    pub index: usize,
    pub version: u16,
    pub legacy_guid: Option<[u8; 16]>,
    pub legacy_values: Option<([u16; 4], u32)>,
    pub legacy_short: Option<u16>,
    pub properties: Option<LayoutSlot10_1<PropertySetObjectStream10_1>>,
    pub legacy_share_entry: Option<LayoutSlot10_1<ShareInfo10_1>>,
    pub entry_count: Option<i32>,
    pub share_entries: Vec<LayoutSlot10_1<ShareInfo10_1>>,
    pub server_connection: Option<LayoutSlot10_1<AgsServerConnectionName10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ShareInfo10_1 {
    pub version: u16,
    pub flag: u16,
    pub first_string: String,
    pub server_connection: LayoutSlot10_1<AgsServerConnectionName10_1>,
    pub raw_value: u32,
    pub second_string: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutMarkerNorthArrowExtension10_1 {
    pub index: usize,
    pub body: MarkerNorthArrowBody10_1<()>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutScalebarExtension10_1 {
    pub index: usize,
    pub body: ScalebarBody10_1<()>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutScalebarSubclassExtension10_1 {
    pub index: usize,
    pub body: ScalebarSubclassBody10_1<()>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutScaleLineExtension10_1 {
    pub index: usize,
    pub body: ScaleLineBody10_1<()>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutScaleTextExtension10_1 {
    pub index: usize,
    pub body: ScaleTextBody10_1<()>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutMapTitleExtension10_1 {
    pub index: usize,
    pub body: MapTitleBody10_1<()>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LayoutSnapSettings10_1 {
    Ruler(RulerSettings10_1),
    Grid(SnapGrid10_1),
    Guides(SnapGuides10_1),
    Environment(GraphicSnapEnvironment10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutMapExtension10_1 {
    pub index: usize,
    pub prefix: MapPrefix10_1,
    pub suffix: MapSuffix10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutBookmarkExtension10_1 {
    pub index: usize,
    pub body: BookmarkElement10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutLegendExtension10_1 {
    pub index: usize,
    pub body: LegendPrefix10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutLegendFormatExtension10_1 {
    pub index: usize,
    pub body: LegendFormatBody10_1<()>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutShareInfoExtension10_1 {
    pub index: usize,
    pub body: ShareInfo10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPropertySetExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub body: PropertySetObjectStream10_1,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutUidExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub body: UnkeyedUidBody10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutEnvelopeExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub body: Envelope10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutPointExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub body: PointBody10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutGeometryExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub body: GeometryBody10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LayoutCoordinateSystemBody10_1 {
    Geographic(GeographicCoordinateSystem10_1),
    Projected(ProjectedCoordinateSystem10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutCoordinateSystemExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub body: LayoutCoordinateSystemBody10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutUnknownCoordinateSystemExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub body: UnknownCoordinateSystem10_1,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutPaperExtension10_1 {
    pub index: usize,
    pub body: crate::maps::print_settings::Paper10_1,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutPrinterExtension10_1 {
    pub index: usize,
    pub body: crate::maps::print_settings::PrinterBody10_1,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayoutIlluminationExtension10_1 {
    pub index: usize,
    pub body: crate::maps::map_object::IlluminationProps10_1,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpaqueLayoutExtension10_1 {
    /// 在原扩展序列中的零基索引。
    pub index: usize,
    pub class_id: [u8; 16],
    pub body: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LayoutElementAnchor10_1 {
    pub envelope: LayoutSlot10_1<Envelope10_1>,
    pub raw_double: f64,
}

pub(super) const PAGE_INDEX: [u8; 16] = [
    0x02, 0xb3, 0x84, 0x93, 0xe4, 0x16, 0x27, 0x4f, 0xa6, 0xa8, 0x8c, 0x0c, 0x99, 0xf1, 0x25, 0x79,
];

#[derive(Debug, Clone, PartialEq)]
pub struct PageIndex10_1 {
    pub version: u16,
    pub frame: ObjectEntry10_1,
    pub frame_body: Option<Box<crate::maps::map_frame::MapFrame10_1>>,
    pub layer: LayoutSlot10_1<Box<crate::layers::layer_list::LayerBodyPrefix10_1>>,
    pub string_count: i32,
    pub strings: Vec<String>,
    pub first_long: u32,
    pub raw_fields: [u8; 32],
    pub objects: Vec<LayoutSlot10_1<Box<crate::layers::layer_list::LayerBodyPrefix10_1>>>,
    pub second_long: u32,
    pub decor: [DecorSlot10_1; 3],
    pub version_2_long: Option<u32>,
}

impl PageIndex10_1 {
    /// 按原生版本分支换算完整对象 +0x68、+0x78，缺省值按新建实例计算。
    pub fn loaded_index_modes(&self) -> [u32; 2] {
        let stored = u32::from_le_bytes(self.raw_fields[12..16].try_into().unwrap());
        match self.version_2_long {
            Some(value) => [stored, value],
            None => match stored {
                0 => [0, 2],
                1 => [0, 0],
                2 => [0, 1],
                3 => [1, 2],
                4 => [2, 2],
                other => [other, 2],
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PageLayoutTail10_1 {
    pub page: LayoutSlot10_1<Page10_1>,
    pub ruler: LayoutSlot10_1<RulerSettings10_1>,
    pub grid: LayoutSlot10_1<SnapGrid10_1>,
    pub guides: [LayoutSlot10_1<SnapGuides10_1>; 2],
    pub snap_environment: GraphicSnapEnvironment10_1,
    /// 布局 IActiveView::FocusMap 的持久化 IMap 槽。
    pub map: ObjectEntry10_1,
    pub map_body: Option<Box<(MapPrefix10_1, MapSuffix10_1)>>,
    pub raw_shorts: [u16; 4],
    /// 视图范围的四个序列化坐标。
    pub view_extent: [f64; 4],
    /// 版面范围的 XMin、YMin、Width、Height。
    pub layout_origin_size: [f64; 4],
    pub version_2: Option<(u16, u16, u32)>,
    pub version_3_short: Option<u16>,
    pub version_4_double: Option<f64>,
    pub version_5_short: Option<u16>,
    pub version_6_long: Option<u32>,
    pub version_8_short: Option<u16>,
    pub version_9_shorts: Option<[u16; 2]>,
    pub marker_north_arrow_extensions: Vec<LayoutMarkerNorthArrowExtension10_1>,
    pub legend_format_extensions: Vec<LayoutLegendFormatExtension10_1>,
    pub snap_settings_extensions: Vec<(usize, LayoutSnapSettings10_1)>,
    pub page_extensions: Vec<(usize, Page10_1)>,
    pub page_index_extensions: Vec<(usize, PageIndex10_1)>,
    pub map_extensions: Vec<LayoutMapExtension10_1>,
    pub map_frame_extensions: Vec<(usize, crate::maps::map_frame::MapFrame10_1<()>)>,
    pub bookmark_extensions: Vec<LayoutBookmarkExtension10_1>,
    pub legend_extensions: Vec<LayoutLegendExtension10_1>,
    pub map_title_extensions: Vec<LayoutMapTitleExtension10_1>,
    pub scale_text_extensions: Vec<LayoutScaleTextExtension10_1>,
    pub scale_line_extensions: Vec<LayoutScaleLineExtension10_1>,
    pub scalebar_subclass_extensions: Vec<LayoutScalebarSubclassExtension10_1>,
    pub scalebar_extensions: Vec<LayoutScalebarExtension10_1>,
    pub share_info_extensions: Vec<LayoutShareInfoExtension10_1>,
    pub optimization_app_extensions: Vec<MapOptimizationAppExtension10_1>,
    pub optimization_extensions: Vec<MapOptimizationExtension10_1>,
    pub property_set_extensions: Vec<LayoutPropertySetExtension10_1>,
    pub uid_extensions: Vec<LayoutUidExtension10_1>,
    pub envelope_extensions: Vec<LayoutEnvelopeExtension10_1>,
    pub point_extensions: Vec<LayoutPointExtension10_1>,
    pub geometry_extensions: Vec<LayoutGeometryExtension10_1>,
    pub coordinate_system_extensions: Vec<LayoutCoordinateSystemExtension10_1>,
    pub unknown_coordinate_system_extensions: Vec<LayoutUnknownCoordinateSystemExtension10_1>,
    pub paper_extensions: Vec<LayoutPaperExtension10_1>,
    pub printer_extensions: Vec<LayoutPrinterExtension10_1>,
    pub illumination_extensions: Vec<LayoutIlluminationExtension10_1>,
    pub opaque_extensions: Vec<OpaqueLayoutExtension10_1>,
    pub version_11_slot: Option<ObjectEntry10_1>,
    pub page_index: Option<Box<PageIndex10_1>>,
    /// 已登记 PageIndex 回引头之后的包装字节。
    pub page_index_reference_suffix: Vec<u8>,
    pub legacy_version_12_or_13_doubles: Option<[f64; 2]>,
    pub version_13_long: Option<u32>,
    pub element_values: Vec<u32>,
    pub anchors: Vec<LayoutElementAnchor10_1>,
    pub end_offset: usize,
}
