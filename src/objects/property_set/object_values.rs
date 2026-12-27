use super::*;

/// 已确认 ObjectStream 宿主中 Variant 值的表示，含对象体与会话回引。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PropertyValueObjectStream10_1 {
    /// 内联标量或普通空对象，编码与 [`PropertyValue10_1`] 相同。
    Inline(PropertyValue10_1),
    /// 新对象且类为已证明可读取的 PropertySet。
    Object {
        class_id: [u8; 16],
        key: u32,
        body: Box<PropertySetObjectStream10_1>,
    },
    Domain {
        class_id: [u8; 16],
        key: u32,
        body: Box<crate::objects::domain::DomainBody10_1>,
    },
    GeometryDef(Box<EncodedVariantObject10_1<crate::objects::field_defs::GeometryDef10_1>>),
    RasterDef(Box<EncodedVariantObject10_1<crate::objects::field_defs::RasterDef10_1>>),
    Field(Box<EncodedVariantObject10_1<crate::objects::fields::FieldBody10_1>>),
    Fields(Box<EncodedVariantObject10_1<crate::objects::fields::FieldsBody10_1>>),
    FeatureIdSet {
        class_id: [u8; 16],
        body: Box<crate::layers::feature_id_set::FeatureIdSetBody10_1>,
    },
    QueryFilter(Box<EncodedVariantObject10_1<crate::objects::query_filter::QueryFilterBody10_1>>),
    FilterDefinitions(
        Box<EncodedVariantObject10_1<crate::objects::query_filter::FilterDefinitionsBody10_1>>,
    ),
    XmlFilterDef(Box<EncodedVariantObject10_1<crate::objects::query_filter::XmlFilterDef10_1>>),
    /// 有对象头及会话键的 SystemCore 数组。
    ArrayObject {
        class_id: [u8; 16],
        key: u32,
        version: u16,
        values: VariantArrayObjectValues10_1,
    },
    /// 已有独立 IPersistStream 对象体的 SystemCore UID。
    Uid(UidBody10_1),
    NumberFormat(Box<EncodedVariantObject10_1<NumberFormatSlot10_1>>),
    TimeLayerTrack(
        Box<
            EncodedVariantObject10_1<
                crate::layers::time_layer_track_extension::TimeLayerTrackExtension10_1,
            >,
        >,
    ),
    RasterRenderer(
        Box<EncodedVariantObject10_1<crate::layers::raster_renderer::RasterRendererPrefix10_1>>,
    ),
    GeodataXform(
        Box<EncodedVariantObject10_1<crate::objects::geodata_xform::GeodataXformBody10_1>>,
    ),
    RasterUniqueValueColors(
        Box<
            EncodedVariantObject10_1<
                crate::layers::raster_unique_value::RasterUniqueValueColors10_1,
            >,
        >,
    ),
    UniqueValues(
        Box<EncodedVariantObject10_1<crate::layers::raster_unique_value::UniqueValues10_1>>,
    ),
    Time(Box<EncodedVariantObject10_1<VariantTimeBody10_1>>),
    Geometry(Box<VariantGeometry10_1>),
    Color(Box<EncodedVariantObject10_1<ColorBody10_1>>),
    ColorRamp(Box<EncodedVariantObject10_1<ColorRampSlot10_1>>),
    TurnDelayCategories(
        Box<
            EncodedVariantObject10_1<
                crate::objects::network_source_directions::TurnDelayCategories10_1,
            >,
        >,
    ),
    TurnDelayCategory(
        Box<
            EncodedVariantObject10_1<
                crate::objects::network_source_directions::TurnDelayCategory10_1,
            >,
        >,
    ),
    GraphicAttributes(Box<EncodedVariantObject10_1<GraphicAttributeList10_1>>),
    SpatialReference(Box<EncodedVariantObject10_1<SpatialReferenceEntry10_1>>),
    RasterInfo(Box<EncodedVariantObject10_1<RasterInfoVariantBody10_1>>),
    Raster {
        class_id: [u8; 16],
        key: u32,
        body: Box<RasterVariantBody10_1>,
    },
    RasterScalar {
        key: u32,
        version: u16,
        value: Box<PropertyValueObjectStream10_1>,
    },
    RasterArgumentArray(Box<RasterArgumentArray10_1>),
    RasterArgumentInput(Box<EncodedVariantObject10_1<RasterTemplateInput10_1>>),
    /// 同一 ObjectStream 会话中已登记对象的回引，无后续对象体。
    BackReference {
        class_id: [u8; 16],
        key: u32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum VariantTimeBody10_1 {
    Time(TimeBody10_1),
    Reference(TimeReferenceBody10_1),
    Extent(TimeExtentBody10_1),
    Window(TimeWindow10_1),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterArgumentArray10_1 {
    pub key: u32,
    pub version: u16,
    pub strings: [String; 2],
    pub declared_count: i32,
    pub objects: Vec<PropertyValueObjectStream10_1>,
}

pub type VariantGeometry10_1 = EncodedVariantObject10_1<GeometryBody10_1>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantArrayObjectValues10_1 {
    Strings(Vec<String>),
    Longs(Vec<i32>),
    /// 保留 double 位模式，包括 NaN 的载荷位与有符号零。
    DoubleBits(Vec<u64>),
    Variants(Vec<PropertyValueObjectStream10_1>),
    PropertySets(Vec<PropertySetArrayEntry10_1>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertySetArrayEntry10_1 {
    pub entry: ObjectEntry10_1,
    /// 回引只有对象头。
    pub body: Option<PropertySetObjectStream10_1>,
}

/// ObjectStream 中单个 PropertySet 条目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertyEntryObjectStream10_1 {
    pub key: String,
    pub value: PropertyValueObjectStream10_1,
}

/// ObjectStream 上下文中的 PropertySet 对象体。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PropertySetObjectStream10_1 {
    pub version: u16,
    pub count: u32,
    pub entries: Vec<PropertyEntryObjectStream10_1>,
    pub remaining_bytes: usize,
}
