//! ArcMap 10.1 RasterBasemapLayer 的对象体。
use super::basemap_layer::{ARRAY_OF_I_SHADER_CLASS_ID, ShaderEntry10_1, read_shader_entries};
use super::dep_tail::{
    TimeDataSegment10_1, TimeDisplaySegment10_1, TimeTableSegment10_1, read_time_data_segment_10_1,
    read_time_display_segment_10_1, read_time_table_segment_10_1,
};
use super::group_layer::{GROUP_LAYER_CLASS_ID, GroupLayerPrefix10_1};
use super::layer_list::{
    LayerBodyPrefix10_1, RASTER_LAYER_CLASS_ID, read_complete_layer_body_10_1,
};
use super::raster_dataset_name::{
    MOSAIC_DATASET_NAME_CLASS_ID, MosaicDatasetName10_1, RasterDatasetNameEntryBody10_1,
    read_supported_raster_name_entry_10_1,
};
use super::raster_layer::read_bounded_raster_body_10_1;
use super::wcs_layer::{WCS_LAYER_CLASS_ID, read_wcs_layer_body_10_1};
use crate::objects::envelope::{SpatialReferenceEntry10_1, read_spatial_reference_entry_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::{native_string::read_string_10_1, reader::Reader};
use std::io::{self, ErrorKind};

pub(crate) const RASTER_BASEMAP_LAYER_CLASS_ID: [u8; 16] = [
    0x61, 0x02, 0x52, 0x57, 0x08, 0x26, 0x0b, 0x43, 0x90, 0x4e, 0x7b, 0x0d, 0x48, 0xc5, 0x78, 0xd5,
];
pub(crate) const MOSAIC_LAYER_CLASS_ID: [u8; 16] = [
    0xb8, 0xfc, 0x52, 0x34, 0x0c, 0xd1, 0xe4, 0x44, 0xb9, 0x71, 0x8c, 0x53, 0xdb, 0x39, 0xd5, 0x17,
];

#[derive(Debug, Clone, PartialEq)]
pub struct MosaicLayerTime10_1 {
    pub data: TimeDataSegment10_1,
    pub display: TimeDisplaySegment10_1,
    pub table: TimeTableSegment10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MosaicLayerPrefix10_1 {
    pub version: u16,
    pub dataset_name: ObjectEntry10_1,
    pub dataset_name_body: Option<Box<MosaicDatasetName10_1>>,
    pub stored_string: String,
    pub short: i16,
    /// 委派 GroupLayer 从这里开始。
    pub delegated_offset: usize,
    pub group: Option<Box<GroupLayerPrefix10_1>>,
    /// GroupLayer 完整读取后的位置，v2 的时间段从此开始。
    pub group_end: Option<usize>,
    pub time: Option<Box<MosaicLayerTime10_1>>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RasterBasemapLayer10_1 {
    pub version: u16,
    pub short: i16,
    pub guid: [u8; 16],
    pub spatial_reference: SpatialReferenceEntry10_1,
    pub shaders: ObjectEntry10_1,
    pub shader_array_version: Option<u16>,
    pub shader_entries: Vec<ShaderEntry10_1>,
    pub shorts: [Option<i16>; 2],
    pub raster: ObjectEntry10_1,
    pub raster_body: Option<Box<LayerBodyPrefix10_1>>,
    pub name: Option<String>,
    pub mosaic: Option<ObjectEntry10_1>,
    pub mosaic_body: Option<Vec<u8>>,
    pub mosaic_prefix: Option<MosaicLayerPrefix10_1>,
}

pub(crate) fn read_raster_basemap_layer_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
) -> io::Result<RasterBasemapLayer10_1> {
    let mut r = reader.clone();
    let mut refs = table.clone();
    let version = r.read_u16_le()? as i16;
    if version > 5 {
        return Err(invalid("RasterBasemapLayer 版本超过原生上限 5"));
    }
    let short = r.read_u16_le()? as i16;
    let guid = r.read_bytes(16)?.try_into().unwrap();
    let spatial_reference = read_spatial_reference_entry_10_1(&mut r, max, &mut refs)?;
    let shaders = read_slot(&mut r, &mut refs, &[ARRAY_OF_I_SHADER_CLASS_ID])?;
    let (shader_array_version, shader_entries) =
        if matches!(shaders, ObjectEntry10_1::NewObject { .. }) {
            let version = r.read_u16_le()?;
            if version > 1 {
                return Err(invalid("RasterBasemapLayer 着色器数组版本超限"));
            }
            let count = (r.read_u32_le()? as i32).max(0) as u32;
            (
                Some(version),
                read_shader_entries(&mut r, &mut refs, count, max)?,
            )
        } else {
            (None, Vec::new())
        };
    let shorts = [
        (version != 2)
            .then(|| r.read_u16_le().map(|value| value as i16))
            .transpose()?,
        (version > 2)
            .then(|| r.read_u16_le().map(|value| value as i16))
            .transpose()?,
    ];
    let mut region = read_region(&mut r, max)?;
    let raster = if region.remaining() == 0 {
        ObjectEntry10_1::Null
    } else {
        use super::image_server_layer::IMAGE_SERVER_LAYER_CLASS_ID;
        read_slot(
            &mut region,
            &mut refs,
            &[
                RASTER_LAYER_CLASS_ID,
                WCS_LAYER_CLASS_ID,
                IMAGE_SERVER_LAYER_CLASS_ID,
            ],
        )?
    };
    let raster_body = match raster {
        ObjectEntry10_1::NewObject {
            class_id: RASTER_LAYER_CLASS_ID,
            ..
        } => {
            let body = read_bounded_raster_body_10_1(&mut region, max, &mut refs)?;
            if body.tail.is_none() {
                return Err(unsupported("RasterBasemapLayer 的 RasterLayer 体未读完"));
            }
            Some(Box::new(LayerBodyPrefix10_1::RasterLayer(body)))
        }
        ObjectEntry10_1::NewObject {
            class_id: WCS_LAYER_CLASS_ID,
            ..
        } => {
            let body = read_wcs_layer_body_10_1(&mut region, max, &mut refs, true)?;
            Some(Box::new(LayerBodyPrefix10_1::WcsLayer(Box::new(body))))
        }
        ObjectEntry10_1::NewObject { class_id, .. } => Some(Box::new(
            read_complete_layer_body_10_1(&mut region, class_id, max, &mut refs)?,
        )),
        _ => None,
    };
    if region.remaining() != 0 {
        return Err(invalid("RasterBasemapLayer 的栅格条目消费与声明长度不一致"));
    }
    let name = (version >= 4)
        .then(|| read_string_10_1(&mut r, max))
        .transpose()?;
    let (mosaic, mosaic_body, mosaic_prefix) = if version >= 5 {
        let mut region = read_region(&mut r, max)?;
        let entry = if region.remaining() == 0 {
            ObjectEntry10_1::Null
        } else {
            read_slot(&mut region, &mut refs, &[MOSAIC_LAYER_CLASS_ID])?
        };
        let body = if matches!(entry, ObjectEntry10_1::NewObject { .. }) {
            Some(region.read_bytes(region.remaining())?.to_vec())
        } else {
            if region.remaining() != 0 {
                return Err(invalid("RasterBasemapLayer 的镶嵌图层空槽或回引有多余字节"));
            }
            None
        };
        let prefix = body.as_deref().and_then(|body| {
            let mut candidate = refs.clone();
            let prefix =
                read_mosaic_prefix(&mut Reader::new(body), max, &mut candidate, true).ok()?;
            refs = candidate;
            Some(prefix)
        });
        (Some(entry), body, prefix)
    } else {
        (None, None, None)
    };
    *reader = r;
    *table = refs;
    Ok(RasterBasemapLayer10_1 {
        version: version as u16,
        short,
        guid,
        spatial_reference,
        shaders,
        shader_array_version,
        shader_entries,
        shorts,
        raster,
        raster_body,
        name,
        mosaic,
        mosaic_body,
        mosaic_prefix,
    })
}

pub(super) fn read_mosaic_layer_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MosaicLayerPrefix10_1> {
    let mut trial = reader.clone();
    let mut candidate = refs.clone();
    let body = read_mosaic_prefix(&mut trial, max, &mut candidate, false)?;
    if body.group.is_none() || (body.version == 2 && body.time.is_none()) {
        return Err(unsupported("普通 MosaicLayer 对象体未读完"));
    }
    *reader = trial;
    *refs = candidate;
    Ok(body)
}

fn read_mosaic_prefix(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    bounded: bool,
) -> io::Result<MosaicLayerPrefix10_1> {
    let start = r.position();
    let version = r.read_u16_le()?;
    if !(1..=2).contains(&version) {
        return Err(unsupported("MosaicLayer 版本超出 1–2"));
    }
    // 已确认的名称类使用普通 ObjectStream 键，未核实的名称保持原始体。
    let (dataset_name, body) = read_supported_raster_name_entry_10_1(r, max, refs)?;
    let dataset_name_body = match (dataset_name, body) {
        (ObjectEntry10_1::Null, None)
        | (
            ObjectEntry10_1::BackReference {
                class_id: MOSAIC_DATASET_NAME_CLASS_ID,
                ..
            },
            None,
        ) => None,
        (_, Some(RasterDatasetNameEntryBody10_1::Mosaic(body))) => Some(body),
        _ => return Err(unsupported("MosaicLayer 名称类未支持")),
    };
    let stored_string = read_string_10_1(r, max)?;
    let short = r.read_u16_le()? as i16;
    let delegated_offset = r.position() - start;
    let mut group_reader = r.clone();
    let mut group_refs = refs.clone();
    let (group, group_end) = match read_complete_layer_body_10_1(
        &mut group_reader,
        GROUP_LAYER_CLASS_ID,
        max,
        &mut group_refs,
    ) {
        Ok(LayerBodyPrefix10_1::GroupLayer(group))
            if !bounded || version == 2 || group_reader.remaining() == 0 =>
        {
            *refs = group_refs;
            *r = group_reader.clone();
            (Some(group), Some(group_reader.position() - start))
        }
        _ => (None, None),
    };
    let time = if version == 2 && group_end.is_some() {
        let mut time_refs = refs.clone();
        read_mosaic_time(&mut group_reader, max, &mut time_refs)
            .ok()
            .filter(|_| !bounded || group_reader.remaining() == 0)
            .map(|time| {
                *refs = time_refs;
                *r = group_reader;
                Box::new(time)
            })
    } else {
        None
    };
    Ok(MosaicLayerPrefix10_1 {
        version,
        dataset_name,
        dataset_name_body,
        stored_string,
        short,
        delegated_offset,
        group,
        group_end,
        time,
    })
}

fn read_mosaic_time(
    reader: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MosaicLayerTime10_1> {
    let data = read_time_data_segment_10_1(reader, max, refs)?;
    let display = read_time_display_segment_10_1(reader)?;
    let table = read_time_table_segment_10_1(reader, max, refs)?
        .map_err(|_| unsupported("MosaicLayer 的 TimeTableDefinition 对象槽未闭合"))?;
    Ok(MosaicLayerTime10_1 {
        data,
        display,
        table,
    })
}

fn read_region<'a>(reader: &mut Reader<'a>, max: usize) -> io::Result<Reader<'a>> {
    let a = reader.read_u32_le()?;
    let b = reader.read_u32_le()?;
    let length = if b == 0 { a } else { b } as usize;
    if length > max {
        return Err(invalid("RasterBasemapLayer 的 ExtraSafe 条目超过限额"));
    }
    reader.read_region(length)
}

fn read_slot(
    reader: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    classes: &[[u8; 16]],
) -> io::Result<ObjectEntry10_1> {
    let mut entry = read_object_entry_10_1(reader, refs)?;
    match &mut entry {
        ObjectEntry10_1::BackReference { class_id, key } => {
            if let Some(registered) = refs.registered_class(*key) {
                *class_id = registered;
            }
            if !classes.contains(class_id) {
                return Err(unsupported("RasterBasemapLayer 回引的登记类未支持"));
            }
        }
        ObjectEntry10_1::NewObject { class_id, .. } if !classes.contains(class_id) => {
            return Err(unsupported("RasterBasemapLayer 对象类未支持"));
        }
        _ => {}
    }
    Ok(entry)
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(ErrorKind::InvalidData, message)
}

fn unsupported(message: &str) -> io::Error {
    io::Error::new(ErrorKind::Unsupported, message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layers::basemap_layer::{
        RASTER_DRA_SHADER_CLASS_ID, RASTER_SHADER_CLASS_ID, ShaderBody10_1,
    };
    use crate::layers::graphics_3d::{GRAPHICS_LAYER_3D_CLASS_ID, read_graphics_3d_layer_10_1};

    #[test]
    fn scene_reads_raster_basemap_versions_with_bounded_slots() {
        for version in -1_i16..=5 {
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([0; 8]);
            bytes.extend(RASTER_BASEMAP_LAYER_CLASS_ID);
            bytes.extend(40_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend(17_u16.to_le_bytes());
            bytes.extend([0x45; 16]);
            bytes.extend([0; 16]); // 空空间参考。
            bytes.extend(ARRAY_OF_I_SHADER_CLASS_ID);
            bytes.extend(41_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(3_u32.to_le_bytes());
            bytes.extend(RASTER_DRA_SHADER_CLASS_ID);
            bytes.extend(43_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(7_i32.to_le_bytes());
            for v in [1.0_f32, 2.0, 3.0] {
                bytes.extend(v.to_le_bytes());
            }
            bytes.extend(RASTER_SHADER_CLASS_ID);
            bytes.extend(44_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(8_i32.to_le_bytes());
            bytes.extend(9_i32.to_le_bytes());
            bytes.extend(10.0_f64.to_le_bytes());
            bytes.extend(RASTER_SHADER_CLASS_ID); // 回引头与登记类不同。
            bytes.extend(43_u32.to_le_bytes());
            let shaders_end = bytes.len();
            if version != 2 {
                bytes.extend(7_i16.to_le_bytes());
            }
            if version > 2 {
                bytes.extend(8_i16.to_le_bytes());
            }
            bytes.extend(20_u32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes.extend(RASTER_LAYER_CLASS_ID);
            bytes.extend(11_u32.to_le_bytes());
            if version >= 4 {
                bytes.extend([4, 0, 0, 0, b'R', 0, 0, 0]);
            }
            let mut mosaic_body = 2_u16.to_le_bytes().to_vec();
            mosaic_body.extend(MOSAIC_DATASET_NAME_CLASS_ID);
            mosaic_body.extend(45_u32.to_le_bytes());
            mosaic_body.extend(1_u16.to_le_bytes());
            mosaic_body.extend([2, 0, 0, 0, 0, 0].repeat(2));
            mosaic_body.extend([0; 16]);
            mosaic_body.extend([4, 0, 0, 0, b'M', 0, 0, 0]);
            mosaic_body.extend(23_u16.to_le_bytes());
            let delegated = mosaic_body.len();
            mosaic_body.extend(1_u16.to_le_bytes()); // 直接委派 GroupLayer，无独立对象头。
            mosaic_body.extend([4, 0, 0, 0, b'G', 0, 0, 0]);
            mosaic_body.extend([0; 6 + 16 + 4]);
            let group_end = mosaic_body.len();
            mosaic_body.extend(2_u16.to_le_bytes()); // TimeData。
            mosaic_body.extend(5_i16.to_le_bytes());
            mosaic_body.extend([0; 16]); // ITimeReference。
            mosaic_body.extend(6_i16.to_le_bytes());
            mosaic_body.extend(1_u16.to_le_bytes()); // TimeDataDisplay。
            mosaic_body.extend(7_i16.to_le_bytes());
            mosaic_body.extend(1.5_f64.to_le_bytes());
            mosaic_body.extend(8_i32.to_le_bytes());
            mosaic_body.extend(2.5_f64.to_le_bytes());
            mosaic_body.extend(9_i32.to_le_bytes());
            mosaic_body.extend(1_u16.to_le_bytes()); // TimeTableDefinition。
            mosaic_body.extend([4, 0, 0, 0, b'T', 0, 0, 0]);
            mosaic_body.extend([2, 0, 0, 0, 0, 0].repeat(3));
            mosaic_body.extend([0; 16]); // ITimeExtent。
            if version >= 5 {
                bytes.extend((20 + mosaic_body.len() as u32).to_le_bytes());
                bytes.extend(0_u32.to_le_bytes());
                bytes.extend(MOSAIC_LAYER_CLASS_ID);
                bytes.extend(42_u32.to_le_bytes());
                bytes.extend_from_slice(&mosaic_body);
            }
            let layer_end = bytes.len();
            bytes.extend([0; 16 + 4]); // 容器的空包络和元素计数。
            let end = bytes.len();
            bytes.extend([0xa5; 16]);
            let mut previous = RASTER_LAYER_CLASS_ID.to_vec();
            previous.extend(11_u32.to_le_bytes());
            let mut refs = RefTable10_1::new();
            read_object_entry_10_1(&mut Reader::new(&previous), &mut refs).unwrap();
            let before = refs.clone();
            let mut reader = Reader::new(&bytes);
            let scene = read_graphics_3d_layer_10_1(
                &GRAPHICS_LAYER_3D_CLASS_ID,
                &mut reader,
                4096,
                &mut refs,
            )
            .unwrap();
            let Some(LayerBodyPrefix10_1::RasterBasemapLayer(layer)) =
                scene.associated_layer_body.as_deref()
            else {
                panic!("缺少栅格底图关联体");
            };
            assert_eq!(layer.version, version as u16);
            assert_eq!(layer.shader_array_version, Some(1));
            assert_eq!(
                layer.shader_entries[0].body,
                Some(ShaderBody10_1::RasterDra {
                    version: 1,
                    integer: 7,
                    values: [1.0, 2.0, 3.0]
                })
            );
            assert_eq!(
                layer.shader_entries[1].body,
                Some(ShaderBody10_1::Raster {
                    version: 1,
                    integers: [8, 9],
                    value: 10.0
                })
            );
            assert_eq!(
                layer.shader_entries[2].entry,
                ObjectEntry10_1::BackReference {
                    class_id: RASTER_DRA_SHADER_CLASS_ID,
                    key: 43
                }
            );
            assert_eq!(
                layer.shorts,
                [(version != 2).then_some(7), (version > 2).then_some(8)]
            );
            assert_eq!(layer.name.as_deref(), (version >= 4).then_some("R"));
            assert_eq!(
                layer.mosaic_body.as_deref(),
                (version >= 5).then_some(mosaic_body.as_slice())
            );
            if version >= 5 {
                let prefix = layer.mosaic_prefix.as_ref().unwrap();
                assert_eq!(prefix.version, 2);
                assert_eq!(prefix.stored_string, "M");
                assert_eq!(prefix.short, 23);
                assert_eq!(prefix.delegated_offset, delegated);
                assert_eq!(prefix.group.as_ref().unwrap().name, "G");
                assert_eq!(prefix.group_end, Some(group_end));
                let time = prefix.time.as_ref().unwrap();
                assert_eq!(time.data.tail_short, Some(6));
                assert_eq!(time.display.double_b, 2.5);
                assert_eq!(time.table.strings[0], "T");
                assert!(prefix.dataset_name_body.is_some());
                assert_eq!(
                    refs.registered_class(45),
                    Some(MOSAIC_DATASET_NAME_CLASS_ID)
                );
            }
            assert!(matches!(
                layer.raster,
                ObjectEntry10_1::BackReference { key: 11, .. }
            ));
            assert_eq!(reader.position(), end);

            if version >= 5 {
                for mosaic_version in [1_u16, 2] {
                    let mut ordinary = bytes[..16].to_vec();
                    ordinary.extend(MOSAIC_LAYER_CLASS_ID);
                    ordinary.extend(42_u32.to_le_bytes());
                    ordinary.extend(mosaic_version.to_le_bytes());
                    let body_end = if mosaic_version == 1 {
                        group_end
                    } else {
                        mosaic_body.len()
                    };
                    ordinary.extend_from_slice(&mosaic_body[2..body_end]);
                    let layer_end = ordinary.len();
                    ordinary.extend([0; 16 + 4]);
                    let end = ordinary.len();
                    ordinary.extend([0xa5; 16]);
                    let mut reader = Reader::new(&ordinary);
                    let mut refs = RefTable10_1::new();
                    let scene = read_graphics_3d_layer_10_1(
                        &GRAPHICS_LAYER_3D_CLASS_ID,
                        &mut reader,
                        4096,
                        &mut refs,
                    )
                    .unwrap();
                    let Some(LayerBodyPrefix10_1::MosaicLayer(layer)) =
                        scene.associated_layer_body.as_deref()
                    else {
                        panic!("缺少普通 MosaicLayer");
                    };
                    assert_eq!(layer.group_end, Some(group_end));
                    assert_eq!(layer.time.is_some(), mosaic_version == 2);
                    assert_eq!(reader.position(), end);
                    assert_eq!(refs.len(), 2);

                    let mut reader = Reader::new(&ordinary[..layer_end - 1]);
                    let mut refs = RefTable10_1::new();
                    assert!(
                        read_graphics_3d_layer_10_1(
                            &GRAPHICS_LAYER_3D_CLASS_ID,
                            &mut reader,
                            4096,
                            &mut refs
                        )
                        .is_err()
                    );
                    assert_eq!(reader.position(), 0);
                    assert!(refs.is_empty());
                }
            }

            if version >= 5 {
                // 名称体已登记后，坏字符串长度仍须撤销试读加入的名称键。
                let mut bytes = bytes.clone();
                let body_at = layer_end - mosaic_body.len();
                let string_length_at = body_at + delegated - 2 - 8;
                bytes[string_length_at..string_length_at + 4]
                    .copy_from_slice(&u32::MAX.to_le_bytes());
                let mut reader = Reader::new(&bytes);
                let mut refs = before.clone();
                let scene = read_graphics_3d_layer_10_1(
                    &GRAPHICS_LAYER_3D_CLASS_ID,
                    &mut reader,
                    4096,
                    &mut refs,
                )
                .unwrap();
                let Some(LayerBodyPrefix10_1::RasterBasemapLayer(layer)) =
                    scene.associated_layer_body.as_deref()
                else {
                    panic!("缺少栅格底图关联体");
                };
                assert!(layer.mosaic_prefix.is_none());
                assert_eq!(
                    layer.mosaic_body.as_deref(),
                    Some(&bytes[body_at..layer_end])
                );
                assert_eq!(refs.registered_class(42), Some(MOSAIC_LAYER_CLASS_ID));
                assert!(!refs.contains(45));
                assert_eq!(reader.position(), end);
            }

            for cut in [shaders_end - 1, layer_end - 1] {
                let mut refs = before.clone();
                let mut reader = Reader::new(&bytes[..cut]);
                assert!(
                    read_graphics_3d_layer_10_1(
                        &GRAPHICS_LAYER_3D_CLASS_ID,
                        &mut reader,
                        4096,
                        &mut refs
                    )
                    .is_err()
                );
                assert_eq!(refs, before);
                assert_eq!(reader.position(), 0);
            }
        }
    }
}
