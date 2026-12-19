//! ArcMap 10.1 栅格数据元素与存储定义。

use super::*;
use crate::layers::image_server_rules::RuleSlot10_1;
use crate::objects::envelope::{SpatialReferenceEntry10_1, read_spatial_reference_entry_10_1};
use crate::objects::geometry::{POINT_CLASS_ID, PointBody10_1, read_point_body_10_1};
use crate::objects::property_set::{
    PropertyValueObjectStream10_1, read_padded_variant_object_stream_nested_10_1,
    read_variant_object_stream_value_10_1,
};
use crate::objects::string_array::{StringArraySlot10_1, read_string_array_slot_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

#[derive(Debug, Clone, PartialEq)]
pub struct DeMosaicDataset10_1 {
    pub version: i16,
    pub geo_dataset_version: u16,
    pub dataset: DeDataset10_1,
    pub extent: BookmarkEnvelopeEntry10_1,
    pub spatial_reference: SpatialReferenceEntry10_1,
    pub value: PropertyValueObjectStream10_1,
    pub raw_short: u16,
    pub raw_long: Option<i32>,
    pub catalog: Option<RuleSlot10_1<DeChild10_1>>,
    pub names: StringArraySlot10_1,
    pub table: Option<RuleSlot10_1<DeChild10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct DeRasterBand10_1 {
    pub version: u16,
    pub table: DeCompactTable10_1,
    pub raw_short: u16,
    pub double_bits: [u64; 2],
    pub longs: [i32; 2],
    pub v3: Option<i32>,
    pub no_data: RasterBandNoData10_1,
    pub trailing_longs: [i32; 2],
    pub extent: BookmarkEnvelopeEntry10_1,
    pub spatial_reference: SpatialReferenceEntry10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RasterBandNoData10_1 {
    Legacy([u8; 24]),
    Variant(PropertyValueObjectStream10_1),
}

#[derive(Debug, Clone, PartialEq)]
pub struct RasterStorageDef10_1 {
    pub version: u16,
    pub longs: [i32; 6],
    pub point_flag: Option<u8>,
    pub xy_bits: Option<[u64; 2]>,
    pub point: Option<RuleSlot10_1<PointBody10_1>>,
    pub short: Option<u16>,
    pub text: Option<String>,
}

pub(super) fn read_de_raster_band(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeRasterBand10_1> {
    let version = reader.read_u16_le()?;
    if version > 3 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DERasterBand 版本超限",
        ));
    }
    let table = read_de_compact_table(reader, max_bytes, refs, depth)?;
    let raw_short = reader.read_u16_le()?;
    let double_bits = [
        reader.read_f64_le()?.to_bits(),
        reader.read_f64_le()?.to_bits(),
    ];
    let longs = [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32];
    let v3 = (version == 3)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let no_data = if version >= 2 {
        RasterBandNoData10_1::Variant(read_variant_object_stream_value_10_1(
            reader, max_bytes, refs, depth,
        )?)
    } else {
        RasterBandNoData10_1::Legacy(reader.read_bytes(24)?.try_into().unwrap())
    };
    let trailing_longs = [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32];
    let extent = read_surround_envelope_slot(reader, max_bytes, refs, "DERasterBand 范围")?;
    let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, refs)?;
    Ok(DeRasterBand10_1 {
        version,
        table,
        raw_short,
        double_bits,
        longs,
        v3,
        no_data,
        trailing_longs,
        extent,
        spatial_reference,
    })
}

pub(super) fn read_raster_storage_def_slot(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<RuleSlot10_1<RasterStorageDef10_1>> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key }
            if refs.registered_class(key).unwrap_or(class_id) == RASTER_STORAGE_DEF_CLASS_ID =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: RASTER_STORAGE_DEF_CLASS_ID,
            ..
        } => {
            let version = reader.read_u16_le()?;
            if version > 4 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "RasterStorageDef 版本超限",
                ));
            }
            let mut longs = [0; 6];
            for value in &mut longs {
                *value = reader.read_u32_le()? as i32;
            }
            let point_flag = (version >= 2)
                .then(|| reader.read_bytes(1).map(|bytes| bytes[0]))
                .transpose()?;
            let xy_bits = if point_flag.is_some_and(|flag| flag != 0) {
                Some([
                    reader.read_f64_le()?.to_bits(),
                    reader.read_f64_le()?.to_bits(),
                ])
            } else {
                None
            };
            let point = if version >= 2 {
                let entry = read_object_entry_10_1(reader, refs)?;
                let body = match entry {
                    ObjectEntry10_1::Null => None,
                    ObjectEntry10_1::BackReference { class_id, key }
                        if refs.registered_class(key).unwrap_or(class_id) == POINT_CLASS_ID =>
                    {
                        None
                    }
                    ObjectEntry10_1::NewObject {
                        class_id: POINT_CLASS_ID,
                        ..
                    } => Some(Box::new(read_point_body_10_1(reader, max_bytes, refs)?)),
                    _ => {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            "RasterStorageDef 的 IPoint 槽包含不支持的类",
                        ));
                    }
                };
                Some(RuleSlot10_1 { entry, body })
            } else {
                None
            };
            let short = (version >= 3).then(|| reader.read_u16_le()).transpose()?;
            let text = (version >= 4)
                .then(|| read_string_10_1(reader, max_bytes))
                .transpose()?;
            Some(Box::new(RasterStorageDef10_1 {
                version,
                longs,
                point_flag,
                xy_bits,
                point,
                short,
                text,
            }))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "IRasterStorageDef 槽包含不支持的类",
            ));
        }
    };
    Ok(RuleSlot10_1 { entry, body })
}

pub(super) fn read_de_mosaic_dataset(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<DeMosaicDataset10_1> {
    let version = reader.read_u16_le()? as i16;
    if version > 4 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "DEMosaicDataset 版本超限",
        ));
    }
    let geo_dataset_version = read_de_layer_version(reader, 1, "DEGeoDataset")?;
    let dataset = read_gp_de_dataset(reader, max_bytes, refs, depth)?;
    let extent = read_surround_envelope_slot(reader, max_bytes, refs, "DEMosaicDataset 范围")?;
    let spatial_reference = read_spatial_reference_entry_10_1(reader, max_bytes, refs)?;
    let value = read_padded_variant_object_stream_nested_10_1(reader, max_bytes, refs, depth)?;
    let raw_short = reader.read_u16_le()?;
    let raw_long = (version >= 3)
        .then(|| reader.read_u32_le().map(|value| value as i32))
        .transpose()?;
    let catalog = if version >= 2 {
        Some(read_typed_data_element_slot(
            reader,
            max_bytes,
            refs,
            depth,
            "IDERasterCatalog",
            &[DE_RASTER_CATALOG_CLASS_ID, DE_RASTER_CATALOG_INFO_CLASS_ID],
        )?)
    } else {
        None
    };
    let names = read_string_array_slot_10_1(reader, max_bytes, refs)?;
    let table = (version >= 4)
        .then(|| read_de_table_interface_slot(reader, max_bytes, refs, depth))
        .transpose()?;
    Ok(DeMosaicDataset10_1 {
        version,
        geo_dataset_version,
        dataset,
        extent,
        spatial_reference,
        value,
        raw_short,
        raw_long,
        catalog,
        names,
        table,
    })
}
