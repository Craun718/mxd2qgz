//! ArcMap 10.1 地理处理值、字段映射与副本。

use super::*;
use crate::layers::feature_layer_tail::UidBody10_1;
use crate::layers::image_server_rules::{RasterFunctionArgumentsBody10_1, RuleSlot10_1};
use crate::objects::envelope::{ENVELOPE_CLASS_ID, SpatialReferenceEntry10_1};
use crate::objects::fields::{
    FIELD_CLASS_ID, FIELDS_CLASS_ID, FieldBody10_1, FieldsBody10_1, read_fields_body_nested_10_1,
};
use crate::objects::property_set::{
    PROPERTY_SET_CLASS_ID, PropertySetObjectStream10_1, PropertyValueObjectStream10_1,
    read_padded_variant_object_stream_nested_10_1, read_property_set_object_stream_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_bstr_string_10_1;
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub enum GpCodedValue10_1 {
    MdVariable(Box<MdVariable10_1>),
    FileDataElement(Box<DataElement10_1>),
    TextFile(Box<DeTextFileBase10_1>),
    FileTable(Box<DeCompactTable10_1>),
    RasterBandDataElement(Box<DeRasterBand10_1>),
    MosaicDatasetDataElement(Box<DeMosaicDataset10_1>),
    CadastralFabricDataElement(Box<DeCadastralFabric10_1>),
    NetworkDatasetDataElement(Box<DeNetworkDataset10_1>),
    TerrainDataElement(Box<DeChild10_1>),
    AddressLocatorDataElement(Box<DeAddressLocator10_1>),
    RepresentationClassDataElement(Box<DeRepresentationClass10_1>),
    TableDataElement(Box<DeTable10_1>),
    ArcInfoTable {
        table: Box<DeCompactTable10_1>,
        raw_item_count: i32,
        items: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    },
    ProjectionFile {
        element: Box<DataElement10_1>,
        spatial_reference: Box<SpatialReferenceEntry10_1>,
    },
    FeatureClassDataElement(Box<DeChild10_1>),
    FeatureDatasetDataElement(Box<DeChild10_1>),
    CoverageDataElement(Box<DeChild10_1>),
    ServerDataElement {
        element: Box<DataElement10_1>,
        strings: [String; 2],
    },
    GeoDatasetDataElement(Box<DeChild10_1>),
    SchematicDataElement(Box<DeDataset10_1>),
    ToolDataElement(Box<DeChild10_1>),
    RelationshipClassDataElement(Box<DeRelationshipClass10_1>),
    CadDrawingDataElement(Box<DeChild10_1>),
    LayerDataElement(Box<DeChild10_1>),
    WorkspaceDataElement(Box<DeWorkspace10_1>),
    RecordSet(Box<GpRecordSet10_1>),
    FeatureRecordSetLayer(Box<GpFeatureRecordSetLayer10_1>),
    TableView(Box<GpTableView10_1>),
    Index(Box<DeTableIndex10_1>),
    Layer(Box<GpLayer10_1>),
    CompositeLayer(Box<GpLayer10_1>),
    MosaicLayer(Box<GpLayer10_1>),
    GroupLayer(Box<GpLayer10_1>),
    NaLayer(Box<GpLayer10_1>),
    CadastralFabricLayer(Box<GpLayer10_1>),
    TinLayer(Box<GpLayer10_1>),
    TerrainLayer(Box<GpLayer10_1>),
    TopologyLayer(Box<GpLayer10_1>),
    NetworkDatasetLayer(Box<GpLayer10_1>),
    LasDatasetLayer(Box<GpLayer10_1>),
    RasterLayer(Box<GpLayer10_1>),
    RasterCatalogLayer(Box<GpLayer10_1>),
    FeatureLayer(Box<GpLayer10_1>),
    RasterBuilder(RuleSlot10_1<RasterFunctionArgumentsBody10_1>),
    RasterFormulated(Box<GpRasterFormulated10_1>),
    RasterDataLayer {
        name: Box<BookmarkNameEntry10_1>,
        text: String,
        drawing: RuleSlot10_1<LayerDrawingDescription10_1>,
    },
    RasterData {
        name: Box<BookmarkNameEntry10_1>,
        text: String,
    },
    FieldMapping {
        raw_map_count: i32,
        maps: Vec<RuleSlot10_1<GpFieldMap10_1>>,
        raw_table_count: i32,
        tables: Vec<RuleSlot10_1<DeChild10_1>>,
        tail: Option<RuleSlot10_1<DeChild10_1>>,
    },
    Replica(Box<GpReplica10_1>),
    ReplicaDescription {
        raw_longs: [u32; 2],
        raw_shorts: [u16; 2],
        geometry: RuleSlot10_1<crate::objects::geometry::GeometryBody10_1>,
        datasets: RuleSlot10_1<GpReplicaDatasets10_1>,
    },
    ReplicaDataset {
        strings: [String; 2],
        raw_longs: [u32; 2],
        raw_shorts: [u16; 2],
        type_11: Option<(u32, Option<[String; 2]>)>,
        indices: crate::layers::raster_dataset_name::RasterLongArraySlot10_1,
        v3: Option<(String, u32, [String; 2], u32)>,
    },
    LineOrPolygon {
        raw_count: i32,
        points: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    },
    Field(Box<FieldBody10_1>),
    FmeDataset(Option<Vec<u8>>),
    XmlIndex {
        first: String,
        fields: RuleSlot10_1<FieldsBody10_1>,
        raw_long: u32,
        tags: Box<[RuleSlot10_1<GpCodedValueBody10_1>; 2]>,
        second: String,
    },
    XmlIndexTags {
        raw_count: i32,
        tags: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    },
    XmlIndexTag {
        first: String,
        raw_longs: [u32; 2],
        second: String,
    },
    Point {
        x_bits: u64,
        y_bits: u64,
    },
    WorkspaceExtension {
        name: String,
        extension_guid: [u8; 16],
    },
    DataFile {
        data: RuleSlot10_1<GdsData10_1>,
        strings: [String; 3],
    },
    Decimate3da {
        raw_leading_long: i32,
        value_bits: u64,
        raw_trailing_long: i32,
    },
    Interpolate3da {
        raw_longs: [i32; 6],
        value_bits: u64,
    },
    NaHierarchySettings {
        raw_longs: [i32; 2],
    },
    NaClassFieldMap {
        raw_count: i32,
        rows: Vec<NaClassFieldMapRow10_1>,
    },
    AddressLocatorStyle {
        strings: [String; 2],
        configuration: Option<Box<GpAddressLocatorStyleConfig10_1>>,
    },
    FieldInfoEx(String),
    FieldInfo {
        raw_count: i32,
        rows: Vec<GpFieldInfoRow10_1>,
    },
    ArcInfoItem {
        strings: [String; 2],
        raw_longs: [i32; 5],
        raw_shorts: [u16; 3],
    },
    AnalysisCellSize {
        size_bits: u64,
        raw_text: String,
    },
    RasterEnvironment(Box<GpRasterEnvironment10_1>),
    RasterCalculatorExpression {
        expression: String,
        raw_count: i32,
        inputs: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    },
    SaExtractValues {
        raw_count: i32,
        rows: Vec<[RuleSlot10_1<GpCodedValueBody10_1>; 2]>,
    },
    SaWeightedOverlayTable(Box<GpSaWeightedOverlayTable10_1>),
    SaWeightedSum {
        raw_count: i32,
        rows: Vec<[RuleSlot10_1<GpCodedValueBody10_1>; 3]>,
    },
    SaFuzzyFunction {
        arguments: [RuleSlot10_1<GpCodedValueBody10_1>; 3],
        raw_flags: [u8; 2],
    },
    SaDistanceFactor(RuleSlot10_1<PathDistanceFactor10_1>),
    SaNeighborhood(Box<GpSaNeighborhood10_1>),
    SaRemap(Box<GpSaRemap10_1>),
    SaSemiVariogram(Box<GpSaSemiVariogram10_1>),
    SaTimeConfiguration(RuleSlot10_1<TimeConfiguration10_1>),
    SaRadius {
        legacy_name: Option<Box<BookmarkNameEntry10_1>>,
        raw_longs: [i32; 2],
        distance_bits: u64,
    },
    EvaluationScale {
        legacy_name: Option<Box<BookmarkNameEntry10_1>>,
        raw_longs: [i32; 3],
    },
    SaMapAlgebraExpression {
        legacy_name: Option<Box<BookmarkNameEntry10_1>>,
        expression: String,
    },
    SaCellSize {
        raw_mode: i32,
        x_bits: u64,
        y_bits: u64,
    },
    CellSizeXy {
        x_bits: u64,
        y_bits: u64,
    },
    String(String),
    EncryptedString(String),
    SpatialReference {
        reference: Box<SpatialReferenceEntry10_1>,
        legacy_short: Option<u16>,
    },
    Envelope {
        envelope: Box<BookmarkEnvelopeEntry10_1>,
        raw_mode: Option<i32>,
    },
    SqlExpression(String),
    InfoExpression(String),
    CalculatorExpression(String),
    RouteMeasureEventProperties([String; 4]),
    Long(i32),
    DoubleBits(u64),
    Boolean(u16),
    Date(Box<PropertyValueObjectStream10_1>),
    LinearUnit {
        value_bits: u64,
        unit: i32,
    },
    ArealUnit {
        value_bits: u64,
        unit: i32,
    },
    Variant(Box<PropertyValueObjectStream10_1>),
    MultiValue {
        type_name: Box<BookmarkNameEntry10_1>,
        raw_count: i32,
        values: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    },
    ValueTable {
        raw_column_count: i32,
        column_types: Vec<BookmarkNameEntry10_1>,
        raw_row_count: i32,
        cells: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
    },
    RandomNumberGenerator {
        seed: i32,
        raw_generator: i32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpFieldInfoRow10_1 {
    pub leading_long: i32,
    pub strings: [String; 2],
    pub trailing_long: i32,
    pub raw_short: u16,
    pub extra: Option<GpFieldInfoRowV2Fields10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpAddressLocatorStyleConfig10_1 {
    pub raw_flag: u16,
    pub fields: [RuleSlot10_1<FieldsBody10_1>; 3],
    pub raw_row_count: i32,
    pub rows: Vec<GpAddressLocatorStyleRow10_1>,
    pub legacy_byte: Option<u8>,
    pub properties: Option<RuleSlot10_1<PropertySetObjectStream10_1>>,
    pub variant_flag: Option<u16>,
    pub variant: Option<PropertyValueObjectStream10_1>,
    pub table: Option<RuleSlot10_1<DeChild10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpAddressLocatorStyleRow10_1 {
    pub name: String,
    pub raw_short: Option<u16>,
    pub raw_object_count: i32,
    pub uids: Vec<RuleSlot10_1<UidBody10_1>>,
    pub raw_value_count: i32,
    pub fields: RuleSlot10_1<FieldsBody10_1>,
    pub values: GpAddressLocatorStyleRowValues10_1,
    pub table: RuleSlot10_1<DeChild10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpAddressLocatorStyleRowValues10_1 {
    Strings(Vec<Vec<String>>),
    Variants(Vec<PropertyValueObjectStream10_1>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpFieldInfoRowV2Fields10_1 {
    pub first_text: String,
    pub first_long: i32,
    pub second_text: String,
    pub remaining_longs: [i32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct GdsData10_1 {
    pub version: i16,
    pub bytes: Vec<u8>,
    pub name: String,
    pub raw_long: i32,
    pub raw_short: u16,
    pub properties: Option<RuleSlot10_1<PropertySetObjectStream10_1>>,
    pub extra_string: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpRasterFormulated10_1 {
    pub raster_version: u16,
    pub raster_long: u32,
    pub raster_text: String,
    pub envelope: BookmarkEnvelopeEntry10_1,
    pub spatial_reference: SpatialReferenceEntry10_1,
    pub raw_long: u32,
    pub value: GpRasterFormulatedValue10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GpRasterFormulatedValue10_1 {
    Legacy([u8; 24]),
    Variant(PropertyValueObjectStream10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpFieldMap10_1 {
    pub version: u16,
    pub raw_long: u32,
    pub delimiter: String,
    pub field: RuleSlot10_1<GpCodedValueBody10_1>,
    pub raw_count: i32,
    pub rows: Vec<GpFieldMapRow10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpFieldMapRow10_1 {
    pub field: RuleSlot10_1<GpCodedValueBody10_1>,
    pub table: RuleSlot10_1<DeChild10_1>,
    pub raw_longs: [u32; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpReplica10_1 {
    pub initial_long: u32,
    pub strings: [String; 4],
    pub variant: PropertyValueObjectStream10_1,
    pub long_before_description: u32,
    pub description: RuleSlot10_1<GpCodedValueBody10_1>,
    pub trailing_longs: [u32; 6],
    pub trailing_short: u16,
    pub v2: Option<GpReplicaV2Tail10_1>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpReplicaV2Tail10_1 {
    pub variants: [PropertyValueObjectStream10_1; 3],
    pub raw_shorts: [u16; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpReplicaDatasets10_1 {
    pub version: i16,
    pub raw_count: i32,
    pub datasets: Vec<RuleSlot10_1<GpCodedValueBody10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GpCodedValueBody10_1 {
    pub version: u16,
    pub base_version: u16,
    pub base_short: u16,
    pub value: GpCodedValue10_1,
}

pub(super) fn read_gp_replica_datasets_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpReplicaDatasets10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == GP_REPLICA_DATASETS_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_REPLICA_DATASETS_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 1, "GPReplicaDatasets")?;
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 20)?;
            let mut datasets = Vec::new();
            for _ in 0..count {
                let slot = read_gp_coded_value_slot_of_class(
                    reader,
                    max_bytes,
                    refs,
                    depth,
                    GP_REPLICA_DATASET_CLASS_ID,
                )?;
                if matches!(slot.entry, ObjectEntry10_1::Null) {
                    return Err(io::Error::new(
                        ErrorKind::InvalidData,
                        "GPReplicaDatasets 包含空元素",
                    ));
                }
                datasets.push(slot);
            }
            Some(Box::new(GpReplicaDatasets10_1 {
                version,
                raw_count,
                datasets,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "不支持的 IGPReplicaDatasets 类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_replica_geometry_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<crate::objects::geometry::GeometryBody10_1>> {
    use crate::objects::geometry::{
        GEOMETRY_BAG_CLASS_ID, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID, POINT_CLASS_ID,
        POLYGON_CLASS_ID, POLYLINE_CLASS_ID, read_keyed_geometry_body_10_1,
    };

    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if matches!(
                refs.registered_class(key).unwrap_or(class_id),
                ENVELOPE_CLASS_ID
                    | GEOMETRY_BAG_CLASS_ID
                    | MULTIPATCH_CLASS_ID
                    | MULTIPOINT_CLASS_ID
                    | POINT_CLASS_ID
                    | POLYGON_CLASS_ID
                    | POLYLINE_CLASS_ID
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject { class_id, key } => Some(Box::new(
            read_keyed_geometry_body_10_1(&class_id, key, reader, max_bytes, refs)?,
        )),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "不支持的复制描述几何回引",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_field_map_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<GpFieldMap10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == GP_FIELD_MAP_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GP_FIELD_MAP_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 2 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPFieldMap 版本超限",
                ));
            }
            let raw_long = reader.read_u32_le()?;
            let delimiter = read_string_10_1(reader, max_bytes)?;
            let field =
                read_gp_coded_value_slot_of_class(reader, max_bytes, refs, depth, FIELD_CLASS_ID)?;
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 40)?;
            let mut rows = Vec::new();
            for _ in 0..count {
                rows.push(GpFieldMapRow10_1 {
                    field: read_gp_coded_value_slot_of_class(
                        reader,
                        max_bytes,
                        refs,
                        depth,
                        FIELD_CLASS_ID,
                    )?,
                    table: read_de_table_interface_slot(reader, max_bytes, refs, depth)?,
                    raw_longs: [reader.read_u32_le()?, reader.read_u32_le()?],
                });
            }
            Some(Box::new(GpFieldMap10_1 {
                version,
                raw_long,
                delimiter,
                field,
                raw_count,
                rows,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "不支持的 IGPFieldMap 类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_coded_value_slot_of_class(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    expected_class: [u8; 16],
) -> io::Result<RuleSlot10_1<GpCodedValueBody10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let class = match entry {
        ObjectEntry10_1::Null => expected_class,
        ObjectEntry10_1::NewObject { class_id, .. } => class_id,
        ObjectEntry10_1::BackReference { class_id, key } => {
            table.registered_class(key).unwrap_or(class_id)
        }
    };
    if class != expected_class {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "IGPValue 子槽包含不支持的类",
        ));
    }
    read_gp_coded_value_entry(reader, max_bytes, table, depth, entry)
}

pub(super) fn read_gp_field_info(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    version: u16,
) -> io::Result<GpCodedValue10_1> {
    let min_row_bytes = if version >= 2 { 38 } else { 18 };
    let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, min_row_bytes)?;
    let mut rows = Vec::new();
    for _ in 0..count {
        rows.push(GpFieldInfoRow10_1 {
            leading_long: reader.read_u32_le()? as i32,
            strings: [
                read_bstr_string_10_1(reader, max_bytes)?,
                read_bstr_string_10_1(reader, max_bytes)?,
            ],
            trailing_long: reader.read_u32_le()? as i32,
            raw_short: reader.read_u16_le()?,
            extra: (version >= 2)
                .then(|| -> io::Result<_> {
                    Ok(GpFieldInfoRowV2Fields10_1 {
                        first_text: read_bstr_string_10_1(reader, max_bytes)?,
                        first_long: reader.read_u32_le()? as i32,
                        second_text: read_bstr_string_10_1(reader, max_bytes)?,
                        remaining_longs: [
                            reader.read_u32_le()? as i32,
                            reader.read_u32_le()? as i32,
                        ],
                    })
                })
                .transpose()?,
        });
    }
    Ok(GpCodedValue10_1::FieldInfo { raw_count, rows })
}

pub(super) fn read_gp_data_file_transport(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<GdsData10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == GDS_DATA_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: GDS_DATA_CLASS_ID,
            ..
        } => {
            let version = read_gp_name_version(reader, 3, "GDSData")?;
            let length = reader.read_u32_le()? as i32;
            if length < 0 || length as usize > max_bytes {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GDSData 数据长度超限",
                ));
            }
            let bytes = reader.read_bytes(length as usize)?.to_vec();
            let name = read_string_10_1(reader, max_bytes)?;
            let raw_long = reader.read_u32_le()? as i32;
            let raw_short = reader.read_u16_le()?;
            let properties = (version >= 2)
                .then(|| read_gp_property_set_slot(reader, max_bytes, table))
                .transpose()?;
            let extra_string = (version >= 3)
                .then(|| read_string_10_1(reader, max_bytes))
                .transpose()?;
            Some(Box::new(GdsData10_1 {
                version,
                bytes,
                name,
                raw_long,
                raw_short,
                properties,
                extra_string,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPDataFile 的 IGDSData 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_address_locator_style_config(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    version: u16,
    raw_flag: u16,
) -> io::Result<GpAddressLocatorStyleConfig10_1> {
    let fields = [
        read_gp_fields_slot(reader, max_bytes, table, depth)?,
        read_gp_fields_slot(reader, max_bytes, table, depth)?,
        read_gp_fields_slot(reader, max_bytes, table, depth)?,
    ];
    let (raw_row_count, count) = read_gp_coded_value_count(reader, max_bytes, 40)?;
    let mut rows = Vec::new();
    for _ in 0..count {
        rows.push(read_gp_address_locator_style_row(
            reader, max_bytes, table, depth, version,
        )?);
    }
    let legacy_byte = (version == 1)
        .then(|| reader.read_bytes(1).map(|bytes| bytes[0]))
        .transpose()?;
    let properties = (version >= 2)
        .then(|| read_gp_property_set_slot(reader, max_bytes, table))
        .transpose()?;
    let variant_flag = (version >= 3).then(|| reader.read_u16_le()).transpose()?;
    let variant_and_table = variant_flag
        .filter(|flag| *flag != 0)
        .map(|_| {
            let value =
                read_padded_variant_object_stream_nested_10_1(reader, max_bytes, table, depth)?;
            let entry = read_de_table_interface_slot(reader, max_bytes, table, depth)?;
            Ok::<_, io::Error>((value, entry))
        })
        .transpose()?;
    let (variant, de_table) = variant_and_table.unzip();
    Ok(GpAddressLocatorStyleConfig10_1 {
        raw_flag,
        fields,
        raw_row_count,
        rows,
        legacy_byte,
        properties,
        variant_flag,
        variant,
        table: de_table,
    })
}

fn read_gp_address_locator_style_row(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    version: u16,
) -> io::Result<GpAddressLocatorStyleRow10_1> {
    let name = read_string_10_1(reader, max_bytes)?;
    let raw_short = (version >= 4).then(|| reader.read_u16_le()).transpose()?;
    let mut uids = Vec::new();
    let raw_object_count = if version >= 2 {
        let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
        for _ in 0..count {
            uids.push(read_gp_uid_slot(reader, table)?);
        }
        raw_count
    } else {
        reader.read_u32_le()? as i32
    };
    let (raw_value_count, count) =
        read_gp_coded_value_count(reader, max_bytes, if version >= 2 { 16 } else { 4 })?;
    if raw_value_count < 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPAddressLocatorStyle 的参考数据行值数为负",
        ));
    }
    let fields = read_gp_fields_slot(reader, max_bytes, table, depth)?;
    let values = if version >= 2 {
        let mut values = Vec::new();
        for _ in 0..count {
            values.push(read_padded_variant_object_stream_nested_10_1(
                reader, max_bytes, table, depth,
            )?);
        }
        GpAddressLocatorStyleRowValues10_1::Variants(values)
    } else {
        let mut values = Vec::new();
        for _ in 0..count {
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 4)?;
            if raw_count < 0 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPAddressLocatorStyle 的参考数据行字符串数为负",
                ));
            }
            let mut strings = Vec::new();
            for _ in 0..count {
                strings.push(read_string_10_1(reader, max_bytes)?);
            }
            values.push(strings);
        }
        GpAddressLocatorStyleRowValues10_1::Strings(values)
    };
    let de_table = read_de_table_interface_slot(reader, max_bytes, table, depth)?;
    Ok(GpAddressLocatorStyleRow10_1 {
        name,
        raw_short,
        raw_object_count,
        uids,
        raw_value_count,
        fields,
        values,
        table: de_table,
    })
}

pub(super) fn read_gp_fields_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<RuleSlot10_1<FieldsBody10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == FIELDS_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: FIELDS_CLASS_ID,
            ..
        } => Some(Box::new(read_fields_body_nested_10_1(
            reader, max_bytes, table, depth,
        )?)),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GP 对象的 IFields 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_property_set_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<PropertySetObjectStream10_1>> {
    let entry = read_object_entry_10_1(reader, table)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if table.registered_class(key).unwrap_or(class_id) == PROPERTY_SET_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: PROPERTY_SET_CLASS_ID,
            ..
        } => Some(Box::new(read_property_set_object_stream_10_1(
            reader, max_bytes, table,
        )?)),
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GP 对象的 IPropertySet 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_gp_value_table(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<GpCodedValue10_1> {
    if depth >= MAX_BOOKMARK_NAME_NESTING {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPValueTable 嵌套层数超限",
        ));
    }
    let raw_column_count = reader.read_u32_le()? as i32;
    let columns = raw_column_count.max(0) as usize;
    if columns > reader.remaining().min(max_bytes) / 16 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GPValueTable 列数超限",
        ));
    }
    let mut column_types = Vec::new();
    for _ in 0..columns {
        let name = read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1)?;
        if !is_gp_data_type_name(&name) {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "GPValueTable 的列类型名称类未支持",
            ));
        }
        column_types.push(name);
    }
    let raw_row_count = reader.read_u32_le()? as i32;
    let rows = raw_row_count.max(0) as usize;
    let cell_count = columns
        .checked_mul(rows)
        .filter(|&count| count <= reader.remaining().min(max_bytes) / 16)
        .ok_or_else(|| io::Error::new(ErrorKind::InvalidData, "GPValueTable 单元格数量超限"))?;
    let mut cells = Vec::new();
    for _ in 0..cell_count {
        cells.push(read_gp_coded_value_slot(
            reader,
            max_bytes,
            table,
            depth + 1,
        )?);
    }
    Ok(GpCodedValue10_1::ValueTable {
        raw_column_count,
        column_types,
        raw_row_count,
        cells,
    })
}
