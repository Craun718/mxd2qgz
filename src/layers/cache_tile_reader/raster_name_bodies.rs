use super::*;

/// 读取已知 CLSID 的名称对象体。无键宿主传 0，嵌套对象仍使用宿主表。
pub(crate) fn read_supported_raster_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
) -> io::Result<RasterDatasetNameEntryBody10_1> {
    read_name_body(reader, max_bytes, table, class_id, key, MAX_NAME_NESTING)
}

pub(in crate::layers) fn read_name_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    class_id: [u8; 16],
    key: u32,
    depth: usize,
) -> io::Result<RasterDatasetNameEntryBody10_1> {
    if depth == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "栅格名称嵌套超过限额",
        ));
    }
    let incomplete = |reason: String| io::Error::new(io::ErrorKind::Unsupported, reason);
    match class_id {
        CACHE_RASTER_DATASET_NAME_CLASS_ID => Ok(RasterDatasetNameEntryBody10_1::Cache(Box::new(
            read_cache_raster_name(reader, max_bytes, table, depth - 1)?,
        ))),
        INTERNET_TILED_LAYER_NAME_CLASS_ID => {
            let version = reader.read_u16_le()? as i16;
            if version > 1 {
                return Err(incomplete(format!(
                    "InternetTiledLayerName 未支持版本 {version}"
                )));
            }
            let name_string = read_string_10_1(reader, max_bytes)?;
            let integer = reader.read_u32_le()? as i32;
            let tile_reader = slot(reader, table, |r, refs, class, _| {
                read_tile_reader(r, max_bytes, refs, class, depth - 1)
            })?;
            Ok(RasterDatasetNameEntryBody10_1::InternetTiledLayer(
                Box::new(InternetTiledLayerName10_1 {
                    version,
                    name_string,
                    integer,
                    tile_reader,
                }),
            ))
        }
        AIS_IMAGE_SERVICE_NAME_CLASS_ID => {
            let version = reader.read_u32_le()? as i32;
            if version > 1 {
                return Err(incomplete(format!(
                    "AISImageServiceName 未支持版本 {version}"
                )));
            }
            Ok(RasterDatasetNameEntryBody10_1::AisImageService(
                AisImageServiceName10_1 {
                    version,
                    strings: [
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                        read_string_10_1(reader, max_bytes)?,
                    ],
                },
            ))
        }
        WCS_COVERAGE_NAME_CLASS_ID => Ok(RasterDatasetNameEntryBody10_1::WcsCoverage(Box::new(
            read_wcs_coverage_name(reader, max_bytes, table)?,
        ))),
        WCS_CONNECTION_NAME_CLASS_ID
        | WMS_CONNECTION_NAME_CLASS_ID
        | WMTS_CONNECTION_NAME_CLASS_ID => {
            Ok(RasterDatasetNameEntryBody10_1::OgcConnection(Box::new(
                read_ogc_connection_name(reader, max_bytes, table, class_id)?,
            )))
        }
        RASTER_TYPE_NAME_CLASS_ID => {
            let version = reader.read_u16_le()?;
            if version != 1 {
                return Err(incomplete(format!("RasterTypeName 未支持版本 {version}")));
            }
            let name_string = read_string_10_1(reader, max_bytes)?;
            let name = read_string_10_1(reader, max_bytes)?;
            let instance_id = reader.read_u32_le()? as i32;
            let mosaic_dataset = slot(reader, table, |r, refs, class, _| {
                if class != MOSAIC_DATASET_NAME_CLASS_ID {
                    return Err(unsupported_raster_name_class(&class));
                }
                read_mosaic_dataset_name(r, max_bytes, refs)
            })?;
            if let ObjectEntry10_1::BackReference { class_id, .. } = mosaic_dataset.entry
                && class_id != MOSAIC_DATASET_NAME_CLASS_ID
            {
                return Err(unsupported_raster_name_class(&class_id));
            }
            Ok(RasterDatasetNameEntryBody10_1::RasterType(Box::new(
                RasterTypeName10_1 {
                    version,
                    name_string,
                    name,
                    instance_id,
                    mosaic_dataset,
                },
            )))
        }
        RASTER_DATASET_NAME_CLASS_ID | RASTER_DATASET_NAME83_CLASS_ID => {
            let name = read_raster_dataset_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = name.stop {
                return Err(incomplete(format!("RasterDatasetName 未读完：{stop:?}")));
            }
            let name = Box::new(name);
            if class_id == RASTER_DATASET_NAME_CLASS_ID {
                return Ok(RasterDatasetNameEntryBody10_1::Dataset(name));
            }
            // RasterDatasetName83::Load 的 InitCheck 在无 magic 时恢复流位置。
            let has_records =
                reader.remaining() >= 4 && reader.clone().read_u32_le()? == 0x00ff_00fa;
            let records = has_records
                .then(|| -> io::Result<_> {
                    raster_io_record(reader, 0x00ff_00fa, 0)?;
                    let first_long =
                        i32::from_le_bytes(raster_io_record(reader, 1, 4)?.try_into().unwrap());
                    if reader.read_u32_le()? != 2 {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "RasterDatasetName83 缺少 RasterIO tag 2 字符串",
                        ));
                    }
                    let text = read_string_10_1(reader, max_bytes)?;
                    read_raster_io_end(reader)?;
                    Ok(RasterDatasetName83Records10_1 { first_long, text })
                })
                .transpose()?;
            Ok(RasterDatasetNameEntryBody10_1::Dataset83 { name, records })
        }
        FGDB_RASTER_DATASET_NAME_CLASS_ID => {
            let name = read_fgdb_raster_dataset_name_prefix_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = name.delegated_name.stop {
                return Err(incomplete(format!("FileGDB 委派名称未读完：{stop:?}")));
            }
            let records = read_fgdb_raster_io_prefix_10_1(reader, max_bytes)?;
            if let Some(stop) = records.stop {
                return Err(incomplete(format!("FileGDB 名称记录未读完：{stop:?}")));
            }
            Ok(RasterDatasetNameEntryBody10_1::FileGeodatabase {
                name: Box::new(name),
                records: Box::new(records),
            })
        }
        RASTER_BAND_NAME_CLASS_ID => Ok(RasterDatasetNameEntryBody10_1::Band(Box::new(
            read_band_name(reader, max_bytes, table, depth - 1)?,
        ))),
        RASTER_BAND_COLLECTION_NAME_CLASS_ID => {
            Ok(RasterDatasetNameEntryBody10_1::BandCollection(Box::new(
                read_band_collection_name(reader, max_bytes, table, depth - 1)?,
            )))
        }
        RASTER_CATALOG_NAME_CLASS_ID => {
            // 构造器内建 FeatureClassName，直接委派同一流的 Load。
            let name = read_feature_class_name_payload(reader, max_bytes, table, key, 0)?;
            if let Some(stop) = &name.stop {
                return Err(incomplete(format!(
                    "RasterCatalogName 委派体未读完：{stop:?}"
                )));
            }
            Ok(RasterDatasetNameEntryBody10_1::Catalog(Box::new(name)))
        }
        MOSAIC_DATASET_NAME_CLASS_ID => Ok(RasterDatasetNameEntryBody10_1::Mosaic(Box::new(
            read_mosaic_dataset_name(reader, max_bytes, table)?,
        ))),
        NETCDF_RASTER_DATASET_NAME_CLASS_ID => Ok(RasterDatasetNameEntryBody10_1::NetCdf(
            Box::new(read_netcdf_dataset_name(reader, max_bytes, table)?),
        )),
        IS_RASTER_DATASET_NAME_CLASS_ID => {
            Ok(RasterDatasetNameEntryBody10_1::ImageService(Box::new(
                read_is_raster_dataset_name(reader, max_bytes, table, depth - 1)?,
            )))
        }
        IMAGE_SERVER_NAME_CLASS_ID => Ok(RasterDatasetNameEntryBody10_1::ImageServerReference(
            Box::new(read_image_server_name(reader, max_bytes, table)?),
        )),
        FUNCTION_RASTER_DATASET_NAME_CLASS_ID => {
            Ok(RasterDatasetNameEntryBody10_1::Function(Box::new(
                read_function_raster_dataset_name(reader, max_bytes, table, depth - 1)?,
            )))
        }
        ACCESS_RASTER_DATASET_NAME_CLASS_ID | SDE_RASTER_DATASET_NAME_CLASS_ID => {
            let name = read_raster_dataset_name_body_10_1(reader, max_bytes, table, key)?;
            if let Some(stop) = name.stop {
                return Err(incomplete(format!("数据库栅格委派名称未读完：{stop:?}")));
            }
            let records = if reader.remaining() >= 4 && reader.clone().read_u32_le()? == 0x00ff_00fa
            {
                Some(read_database_raster_records(
                    reader,
                    max_bytes,
                    table,
                    class_id,
                    depth - 1,
                )?)
            } else {
                None
            };
            Ok(RasterDatasetNameEntryBody10_1::Database(Box::new(
                DatabaseRasterDatasetName10_1 {
                    class_id,
                    delegated_name: name,
                    records,
                },
            )))
        }
        _ => Err(unsupported_raster_name_class(&class_id)),
    }
}

fn read_function_raster_dataset_name(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    child_depth: usize,
) -> io::Result<FunctionRasterDatasetName10_1> {
    let version = reader.read_u16_le()? as i16;
    if version > 7 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("未支持的 FunctionRasterDatasetName 版本 {version}"),
        ));
    }
    let strings = [
        read_string_10_1(reader, max)?,
        read_string_10_1(reader, max)?,
        read_string_10_1(reader, max)?,
    ];
    let workspace = read_complete_workspace_slot(reader, max, table, "FunctionRasterDatasetName")?;
    let legacy_string = (version < 4)
        .then(|| read_string_10_1(reader, max))
        .transpose()?;
    let path = read_string_10_1(reader, max)?;
    let legacy = legacy_string
        .map(|text| -> io::Result<_> {
            Ok(FunctionRasterLegacyName10_1 {
                text,
                long: reader.read_u32_le()? as i32,
                name: read_name_slot(reader, max, table, child_depth)?,
            })
        })
        .transpose()?;
    let mut function = slot(reader, table, |r, refs, class_id, _| {
        read_function(r, max, refs, class_id, child_depth)
    })?;
    check_rule_reference(&mut function.entry, table, "IRasterFunction", |id| {
        function_max_version(id).is_some()
    })?;
    let input_count = (version >= 2)
        .then(|| reader.read_u32_le().map(|n| n as i32))
        .transpose()?;
    // 旧版本和非正计数均读取一个 IUnknown；正计数逐项读取。
    let count = input_count.unwrap_or(0).max(1) as usize;
    if count > reader.remaining().min(max) / 16 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "函数栅格名称输入数量超限",
        ));
    }
    let inputs = (0..count)
        .map(|_| {
            slot(reader, table, |r, refs, class_id, key| {
                Ok(
                    match read_input_body(r, max, refs, class_id, key, child_depth)? {
                        RasterTemplateInput10_1::Arguments(body) => {
                            FunctionRasterInput10_1::Arguments(body)
                        }
                        RasterTemplateInput10_1::RasterName(body) => {
                            FunctionRasterInput10_1::Name(body)
                        }
                        other => FunctionRasterInput10_1::Other(Box::new(other)),
                    },
                )
            })
        })
        .collect::<io::Result<_>>()?;
    let properties = (version >= 3)
        .then(|| {
            slot(reader, table, |r, refs, class_id, _| {
                if class_id != PROPERTY_SET_CLASS_ID {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "函数栅格名称未支持的 IPropertySet 类",
                    ));
                }
                read_property_set_object_stream_10_1(r, max, refs)
            })
        })
        .transpose()?;
    let geometry = (3..=4)
        .contains(&version)
        .then(|| {
            slot(reader, table, |r, refs, class_id, key| {
                read_keyed_geometry_body_10_1(&class_id, key, r, max, refs)
            })
        })
        .transpose()?;
    Ok(FunctionRasterDatasetName10_1 {
        version: version as u16,
        strings,
        workspace,
        path,
        legacy,
        function,
        input_count,
        inputs,
        properties,
        geometry,
        string_40: (version >= 6)
            .then(|| read_string_10_1(reader, max))
            .transpose()?,
        string_48: (version >= 7)
            .then(|| read_string_10_1(reader, max))
            .transpose()?,
    })
}

fn read_is_raster_dataset_name(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    child_depth: usize,
) -> io::Result<IsRasterDatasetName10_1> {
    let version = reader.read_u16_le()? as i16;
    if version > 4 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("未支持的 ISRasterDatasetName 版本 {version}"),
        ));
    }
    let mut strings: [String; 6] = Default::default();
    for string in &mut strings {
        *string = read_string_10_1(reader, max)?;
    }
    Ok(IsRasterDatasetName10_1 {
        version: version as u16,
        strings,
        long_44: reader.read_u32_le()? as i32,
        workspace: read_complete_workspace_slot(reader, max, table, "ISRasterDatasetName")?,
        name: read_name_slot(reader, max, table, child_depth)?,
        string_50: (version >= 2)
            .then(|| read_string_10_1(reader, max))
            .transpose()?,
        string_54: (version >= 3)
            .then(|| read_string_10_1(reader, max))
            .transpose()?,
        transform: (version >= 4)
            .then(|| read_geodata_xform_slot_with_depth(reader, max, table, child_depth))
            .transpose()?,
    })
}

fn read_netcdf_dataset_name(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
) -> io::Result<NetCdfRasterDatasetName10_1> {
    let version = reader.read_u32_le()? as i32;
    if version > 2 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("未支持的 NetCDFRasterDatasetName 版本 {version}"),
        ));
    }
    let mut strings: [String; 8] = Default::default();
    for string in &mut strings {
        *string = read_string_10_1(reader, max)?;
    }
    let legacy = if version == 1 {
        Some((
            read_string_10_1(reader, max)?,
            read_envelope_slot(reader, max, table)?,
        ))
    } else {
        None
    };
    let labels = read_string_array_slot_10_1(reader, max, table)?;
    Ok(NetCdfRasterDatasetName10_1 {
        version,
        strings,
        legacy,
        labels,
        values: read_long_array_slot(reader, max, table)?,
        workspace: read_complete_workspace_slot(reader, max, table, "NetCDFRasterDatasetName")?,
    })
}

fn read_database_raster_records(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    class: [u8; 16],
    depth: usize,
) -> io::Result<DatabaseRasterDatasetRecords10_1> {
    use crate::layers::feature_layer::FEATURE_CLASS_NAME_CLASS_ID;
    use crate::layers::fgdb_raster_dataset_name::{
        read_raster_io_i32_10_1, read_raster_io_record_header_10_1, read_raster_io_string_10_1,
    };

    raster_io_record(reader, 0x00ff_00fa, 0)?;
    let first = read_raster_io_i32_10_1(reader, 1)?;
    let second = read_raster_io_string_10_1(reader, 2, max)?;
    let third = read_raster_io_string_10_1(reader, 3, max)?;
    let fourth = read_raster_io_i32_10_1(reader, 4)?;
    let fifth = read_raster_io_string_10_1(reader, 5, max)?;
    if read_raster_io_record_header_10_1(reader)? != (6, -1) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "数据库栅格名称的 RasterIO tag 6 记录头不匹配",
        ));
    }

    // RasterIO 内嵌外壳只有 CLSID，子对象沿用宿主 ObjectStream。
    let class_id: [u8; 16] = reader.read_bytes(16)?.try_into().unwrap();
    let tag6_name = match class_id {
        id if id == [0; 16] => None,
        FEATURE_CLASS_NAME_CLASS_ID => {
            let name = read_feature_class_name_payload(reader, max, table, 0, 0)?;
            if let Some(stop) = &name.stop {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    format!("RasterIO tag 6 FeatureClassName 未读完：{stop:?}"),
                ));
            }
            Some(DatabaseRasterTag6Name10_1::FeatureClass(Box::new(name)))
        }
        _ => Some(DatabaseRasterTag6Name10_1::Raster {
            class_id,
            body: read_name_body(reader, max, table, class_id, 0, depth)?,
        }),
    };
    let tag7_long = (class == ACCESS_RASTER_DATASET_NAME_CLASS_ID
        && reader.clone().read_u32_le()? == 7)
        .then(|| read_raster_io_i32_10_1(reader, 7))
        .transpose()?;
    read_raster_io_end(reader)?;
    Ok(DatabaseRasterDatasetRecords10_1 {
        longs_1_4: [first, fourth],
        strings_2_3_5: [second, third, fifth],
        tag6_name,
        tag7_long,
    })
}

fn read_band_name(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    child_depth: usize,
) -> io::Result<RasterBandName10_1> {
    // 旧布局没有版本字。原生回退 4 字节，再读第一条 String。
    let has_version_marker = reader.clone().read_u32_le()? == 1;
    if has_version_marker {
        reader.read_u32_le()?;
    }
    let strings = [
        read_string_10_1(reader, max)?,
        read_string_10_1(reader, max)?,
        read_string_10_1(reader, max)?,
    ];
    let selector = reader.read_u16_le()?;
    let source = if selector == 0 {
        RasterBandNameSource10_1::Workspace(read_complete_workspace_slot(
            reader,
            max,
            table,
            "RasterBandName",
        )?)
    } else {
        let dataset = read_name_slot(reader, max, table, child_depth)?;
        if dataset.entry == ObjectEntry10_1::Null {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "RasterBandName 的 IDatasetName 为空",
            ));
        }
        RasterBandNameSource10_1::Dataset(dataset)
    };
    Ok(RasterBandName10_1 {
        has_version_marker,
        strings,
        selector,
        source,
    })
}

fn read_cache_raster_name(
    reader: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
    child_depth: usize,
) -> io::Result<CacheRasterDatasetName10_1> {
    let mut trial = reader.clone();
    let mut staged = refs.clone();
    let version = trial.read_u16_le()?;
    let strings = [
        read_string_10_1(&mut trial, max)?,
        read_string_10_1(&mut trial, max)?,
    ];
    let workspace =
        read_complete_workspace_slot(&mut trial, max, &mut staged, "CacheRasterDatasetName")?;
    let tile_reader = slot(&mut trial, &mut staged, |r, refs, class, _| {
        read_tile_reader(r, max, refs, class, child_depth)
    })?;
    let envelope = read_envelope_slot(&mut trial, max, &mut staged)?;
    *reader = trial;
    *refs = staged;
    Ok(CacheRasterDatasetName10_1 {
        version,
        strings,
        workspace,
        tile_reader: tile_reader.entry,
        tile_reader_body: tile_reader.body,
        envelope,
    })
}

fn read_complete_workspace_slot(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    label: &str,
) -> io::Result<RasterDatasetWorkspaceSlot10_1> {
    let workspace = read_workspace_slot(reader, max, table)?;
    match &workspace {
        RasterDatasetWorkspaceSlot10_1::Unsupported { class_id, .. } => {
            Err(unsupported_raster_name_class(class_id))
        }
        RasterDatasetWorkspaceSlot10_1::WorkspaceName(body) if body.stop.is_some() => {
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                format!("{label} 的 WorkspaceName 体未读完"),
            ))
        }
        _ => Ok(workspace),
    }
}

fn read_mosaic_dataset_name(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
) -> io::Result<MosaicDatasetName10_1> {
    let version = reader.read_u16_le()? as i16;
    if version > 4 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("未支持的 MosaicDatasetName 版本 {version}"),
        ));
    }
    Ok(MosaicDatasetName10_1 {
        version: version as u16,
        strings: [
            read_string_10_1(reader, max)?,
            read_string_10_1(reader, max)?,
        ],
        workspace: read_complete_workspace_slot(reader, max, table, "MosaicDatasetName")?,
        short_44: (version >= 2).then(|| reader.read_u16_le()).transpose()?,
        long_48: (version >= 3)
            .then(|| reader.read_u32_le().map(|n| n as i32))
            .transpose()?,
        string_array: (version >= 4)
            .then(|| read_string_array_slot_10_1(reader, max, table))
            .transpose()?,
    })
}

pub(super) fn read_band_collection_name(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    child_depth: usize,
) -> io::Result<RasterBandCollectionName10_1> {
    let version = reader.read_u16_le()?;
    if (version as i16) < 0 {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("未支持的 RasterBandCollectionName 版本 {version}"),
        ));
    }
    let text = read_string_10_1(reader, max)?;
    let name = read_name_slot(reader, max, table, child_depth)?;
    let RasterLongArraySlot10_1 {
        entry: array_entry,
        body: array,
    } = read_long_array_slot(reader, max, table)?;
    Ok(RasterBandCollectionName10_1 {
        version,
        text,
        name,
        array_entry,
        array,
    })
}
