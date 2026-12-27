use super::dispatch::read_name_slot_with_depth_10_1;
use super::*;

pub const CAD_DRAWING_NAME_CLASS_ID: [u8; 16] = [
    0x09, 0x43, 0x22, 0xd4, 0xcb, 0xa5, 0xd2, 0x11, 0x9b, 0x10, 0, 0xc0, 0x4f, 0xa3, 0x32, 0x99,
];

#[derive(Debug, Clone, PartialEq)]
pub struct CadDrawingNameBody10_1 {
    pub key: u32,
    pub version: u16,
    pub strings: [String; 3],
    pub workspace: WorkspaceNameSlot10_1,
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// CadFDB.dll 0x6cab7030 在三条字符串后读取 IWorkspaceName。
pub const CADASTRAL_FABRIC_NAME_CLASS_ID: [u8; 16] = [
    0x20, 0x72, 0x94, 0x5c, 0xb5, 0xff, 0x71, 0x4e, 0xa0, 0x59, 0xaf, 0x20, 0x1a, 0xe0, 0x81, 0xa6,
];

#[derive(Debug, Clone, PartialEq)]
pub struct CadastralFabricName10_1 {
    pub version: i16,
    pub strings: [String; 2],
    pub dataset: DatasetNameMoreSlot10_1,
    pub workspace: RasterDatasetWorkspaceSlot10_1,
}

pub(crate) fn read_cadastral_fabric_name_body_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<CadastralFabricName10_1> {
    let version = reader.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("CadastralFabricName 版本 {version} 超出 10.1 上限"),
        ));
    }
    let strings = [
        read_string_10_1(reader, max)?,
        read_string_10_1(reader, max)?,
    ];
    let mut stop = None;
    let dataset = read_dataset_name_slot_10_1(reader, max, refs, &mut stop)?;
    if let Some(stop) = stop {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            format!("CadastralFabricName 数据集名称槽未读完（{stop:?}）"),
        ));
    }
    let workspace = read_surface_workspace_name_10_1(reader, max, refs, "CadastralFabricName")?;
    Ok(CadastralFabricName10_1 {
        version,
        strings,
        dataset,
        workspace,
    })
}

pub(crate) fn read_cad_drawing_name_body_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<CadDrawingNameBody10_1> {
    let mut r = reader.clone();
    let mut staged = table.clone();
    let version = r.read_u16_le()?;
    if version != 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("CadDrawingName 不支持版本 {version}"),
        ));
    }
    let strings = [
        read_string_10_1(&mut r, max)?,
        read_string_10_1(&mut r, max)?,
        read_string_10_1(&mut r, max)?,
    ];
    let mut stop = None;
    let workspace = read_workspace_slot_10_1(&mut r, max, &mut staged, &mut stop)?;
    *reader = r;
    *table = staged;
    Ok(CadDrawingNameBody10_1 {
        key,
        version,
        strings,
        workspace,
        stop,
    })
}

pub const SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0xbc, 0x39, 0x9c, 0x35, 0xb6, 0xfd, 0xb6, 0x49, 0x8a, 0x1c, 0x23, 0x97, 0xb3, 0xea, 0x92, 0x61,
];
pub const SCHEMATIC_ELEMENT_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0x86, 0xeb, 0x87, 0x67, 0xb7, 0x1e, 0x18, 0x4b, 0xbb, 0x61, 0x13, 0xa5, 0xd8, 0x47, 0xdc, 0xdb,
];
pub const SCHEMATIC_DATASET_NAME_CLASS_ID: [u8; 16] = [
    0x77, 0xae, 0x3d, 0x33, 0xeb, 0x1a, 0x7d, 0x44, 0x8e, 0x83, 0xfe, 0x04, 0x3e, 0x84, 0xa6, 0x71,
];

#[derive(Debug, Clone, PartialEq)]
pub struct SchematicClassNameBody10_1 {
    pub key: u32,
    pub version: i16,
    pub strings: [String; 3],
    pub dataset: DatasetNameMoreSlot10_1,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SchematicDatasetNameBody10_1 {
    pub key: u32,
    pub version: i16,
    pub strings: [String; 3],
    pub workspace: WorkspaceNameSlot10_1,
}

pub(crate) fn read_schematic_dataset_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<(
    SchematicDatasetNameBody10_1,
    Option<DatasetNameMoreStop10_1>,
)> {
    let (version, strings) = read_schematic_name_prefix(reader, max_bytes)?;
    let mut stop = None;
    let workspace = read_workspace_slot_10_1(reader, max_bytes, table, &mut stop)?;
    Ok((
        SchematicDatasetNameBody10_1 {
            key,
            version,
            strings,
            workspace,
        },
        stop,
    ))
}

pub const SCHEMATIC_DIAGRAM_NAME_CLASS_ID: [u8; 16] = [
    0x66, 0x49, 0xb5, 0xe6, 0x84, 0x9b, 0xee, 0x42, 0xb4, 0x56, 0x2e, 0x0d, 0xeb, 0x81, 0x59, 0xbc,
];

#[derive(Debug, Clone, PartialEq)]
pub struct SchematicDiagramNameBody10_1 {
    pub version: i16,
    pub strings: [String; 3],
    pub diagram_class: DatasetNameMoreSlot10_1,
}

pub(crate) fn read_schematic_diagram_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<SchematicDiagramNameBody10_1> {
    let (version, strings) = read_schematic_name_prefix(reader, max_bytes)?;
    let diagram_class =
        read_name_slot_with_depth_10_1(reader, max_bytes, table, stop, 0, |class_id| {
            class_id == SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID
        })?;
    Ok(SchematicDiagramNameBody10_1 {
        version,
        strings,
        diagram_class,
    })
}

pub const SCHEMATIC_FOLDER_NAME_CLASS_ID: [u8; 16] = [
    0x02, 0x05, 0xab, 0x9d, 0x39, 0x61, 0x10, 0x43, 0x9f, 0xa0, 0x1a, 0x0e, 0xdc, 0xb9, 0x1c, 0x7b,
];

#[derive(Debug, Clone, PartialEq)]
pub struct SchematicFolderNameBody10_1 {
    pub version: i16,
    pub strings: [String; 4],
    pub dataset: DatasetNameMoreSlot10_1,
}

pub(crate) fn read_schematic_folder_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<SchematicFolderNameBody10_1> {
    let (version, [a, b, c]) = read_schematic_name_prefix(reader, max_bytes)?;
    let strings = [a, b, c, read_string_10_1(reader, max_bytes)?];
    let dataset = read_schematic_dataset_slot_10_1(reader, max_bytes, table, stop)?;
    Ok(SchematicFolderNameBody10_1 {
        version,
        strings,
        dataset,
    })
}

fn read_schematic_dataset_slot_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    stop: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<DatasetNameMoreSlot10_1> {
    read_name_slot_with_depth_10_1(reader, max_bytes, table, stop, 0, |class_id| {
        class_id == SCHEMATIC_DATASET_NAME_CLASS_ID
    })
}

fn read_schematic_name_prefix(r: &mut Reader<'_>, max: usize) -> io::Result<(i16, [String; 3])> {
    let version = r.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            format!("Schematic 名称未支持版本 {version}"),
        ));
    }
    let strings = [
        read_string_10_1(r, max)?,
        read_string_10_1(r, max)?,
        read_string_10_1(r, max)?,
    ];
    Ok((version, strings))
}

pub(crate) fn read_schematic_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<(SchematicClassNameBody10_1, Option<DatasetNameMoreStop10_1>)> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let (version, strings) = read_schematic_name_prefix(&mut trial, max_bytes)?;
    let mut stop = None;
    let dataset = read_schematic_dataset_slot_10_1(&mut trial, max_bytes, &mut staged, &mut stop)?;
    *reader = trial;
    *table = staged;
    Ok((
        SchematicClassNameBody10_1 {
            key,
            version,
            strings,
            dataset,
        },
        stop,
    ))
}

pub const REFERENCED_TABLE_NAME_CLASS_ID: [u8; 16] = [
    0x5e, 0x4e, 0x14, 0xab, 0x75, 0x94, 0x3e, 0x47, 0xb0, 0x78, 0x4e, 0x95, 0x44, 0x0c, 0x52, 0xfe,
];

#[derive(Debug, Clone, PartialEq)]
pub struct ReferencedTableNameBody10_1 {
    pub key: u32,
    /// MosaicDB 兼容版本表可写出 -1，后面仍有 IName 槽。
    pub version: i16,
    pub source: DatasetNameMoreSlot10_1,
}

/// MosaicDB.dll 0x7a59b300：有符号版本上限及一个普通 IName 槽。
pub(crate) fn read_referenced_table_name_body_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    key: u32,
    stop: &mut Option<DatasetNameMoreStop10_1>,
) -> io::Result<ReferencedTableNameBody10_1> {
    let mut trial = reader.clone();
    let version = trial.read_u16_le()? as i16;
    if version > 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("ReferencedTableName 未支持架构版本 {version}"),
        ));
    }
    let source = read_tabular_name_slot_10_1(&mut trial, max, table, stop)?;
    *reader = trial;
    Ok(ReferencedTableNameBody10_1 {
        key,
        version,
        source,
    })
}

pub const XY_EVENT_SOURCE_NAME_CLASS_ID: [u8; 16] = [
    0x20, 0xa9, 0x9a, 0x30, 0xec, 0xea, 0xd3, 0x11, 0x9f, 0x8a, 0x00, 0xc0, 0x4f, 0x6b, 0xdf, 0x06,
];
pub const XY_EVENT_2_FIELDS_PROPERTIES_CLASS_ID: [u8; 16] = [
    0xa2, 0x5c, 0x04, 0x71, 0x02, 0x79, 0xd4, 0x11, 0x9f, 0xe5, 0x00, 0xc0, 0x4f, 0x6b, 0xdf, 0x06,
];

#[derive(Debug, Clone, PartialEq)]
pub struct XyEventSourceNameBody10_1 {
    pub key: u32,
    pub version: u16,
    pub strings: [String; 2],
    pub source: DatasetNameMoreSlot10_1,
    pub properties: Option<(ObjectEntry10_1, Option<XyEventFields10_1>)>,
    pub spatial_reference: Option<SpatialReferenceEntry10_1>,
    pub stop: Option<DatasetNameMoreStop10_1>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XyEventFields10_1 {
    pub version: u16,
    pub x_field: String,
    pub y_field: String,
    pub z_field: String,
}

/// XYEvents.dll 0x810365d0 使用普通 IName、IXYEventProperties 和 ISpatialReference 槽。
pub(crate) fn read_xy_event_source_name_body_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<XyEventSourceNameBody10_1> {
    let mut trial = reader.clone();
    let mut staged = table.clone();
    let version = trial.read_u16_le()?;
    check_signed_version(version, 1, "XYEventSourceName", reader.position())?;
    let strings = [
        read_string_10_1(&mut trial, max)?,
        read_string_10_1(&mut trial, max)?,
    ];
    let mut stop = None;
    let source = read_tabular_name_slot_10_1(&mut trial, max, &mut staged, &mut stop)?;
    let mut properties = None;
    let mut spatial_reference = None;
    if stop.is_none() {
        let entry = read_object_entry_10_1(&mut trial, &mut staged)?;
        let body = match entry {
            ObjectEntry10_1::NewObject {
                class_id: XY_EVENT_2_FIELDS_PROPERTIES_CLASS_ID,
                ..
            } => {
                let version = trial.read_u16_le()?;
                check_signed_version(version, 1, "XYEvent2FieldsProperties", trial.position() - 2)?;
                Some(XyEventFields10_1 {
                    version,
                    x_field: read_string_10_1(&mut trial, max)?,
                    y_field: read_string_10_1(&mut trial, max)?,
                    z_field: read_string_10_1(&mut trial, max)?,
                })
            }
            ObjectEntry10_1::Null | ObjectEntry10_1::BackReference { .. } => None,
            ObjectEntry10_1::NewObject { class_id, key } => {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!(
                        "IXYEventProperties 槽的未知类 {}（键 {key}）",
                        crate::storage::class_id_hex(&class_id)
                    ),
                ));
            }
        };
        properties = Some((entry, body));
        spatial_reference = Some(read_spatial_reference_entry_10_1(
            &mut trial,
            max,
            &mut staged,
        )?);
    }
    *reader = trial;
    *table = staged;
    Ok(XyEventSourceNameBody10_1 {
        key,
        version,
        strings,
        source,
        properties,
        spatial_reference,
        stop,
    })
}

pub const NETCDF_FEATURE_CLASS_NAME_CLASS_ID: [u8; 16] = [
    0x68, 0xf1, 0x5e, 0xee, 0x62, 0x7b, 0xd5, 0x4e, 0x89, 0xbb, 0xff, 0x73, 0xd3, 0x90, 0xaf, 0x93,
];

#[derive(Debug, Clone, PartialEq)]
pub struct NetCdfFeatureClassNameBody10_1 {
    pub key: u32,
    pub version: u16,
    /// 按持久化顺序保留四个字符串和两个 LONG。
    pub strings: [String; 4],
    pub longs: [i32; 2],
    pub workspace: WorkspaceNameSlot10_1,
    pub arrays: Option<[StringArraySlot10_1; 3]>,
    pub dimension_indices: Option<RasterLongArraySlot10_1>,
    pub strings_v2: Option<[String; 4]>,
    pub stop: Option<DatasetNameMoreStop10_1>,
}

fn read_netcdf_arrays(
    r: &mut Reader<'_>,
    max: usize,
    refs: &mut RefTable10_1,
) -> io::Result<([StringArraySlot10_1; 3], RasterLongArraySlot10_1)> {
    let names = [
        read_string_array_slot_10_1(r, max, refs)?,
        read_string_array_slot_10_1(r, max, refs)?,
        read_string_array_slot_10_1(r, max, refs)?,
    ];
    let indices = read_long_array_slot(r, max, refs)?;
    // 原生仅对非空维度名称逐项取索引。
    if names[2]
        .body
        .as_ref()
        .is_some_and(|(_, values)| !values.is_empty())
        && matches!(indices.entry, ObjectEntry10_1::Null)
    {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "NetCDF 名称的非空维度名称缺少索引数组",
        ));
    }
    Ok((names, indices))
}

/// NetCDFDB.dll 0x7ae1fd40。额外的四个字符串只在 v2 中出现。
pub(crate) fn read_netcdf_feature_class_name_body_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
    key: u32,
) -> io::Result<NetCdfFeatureClassNameBody10_1> {
    let mut r = reader.clone();
    let mut staged = table.clone();
    let version = r.read_u16_le()?;
    check_signed_version(version, 2, "NetCDFFeatureClassName", reader.position())?;
    let strings = [
        read_string_10_1(&mut r, max)?,
        read_string_10_1(&mut r, max)?,
        read_string_10_1(&mut r, max)?,
        read_string_10_1(&mut r, max)?,
    ];
    let longs = [r.read_u32_le()? as i32, r.read_u32_le()? as i32];
    let mut stop = None;
    let workspace = read_workspace_slot_10_1(&mut r, max, &mut staged, &mut stop)?;
    let (arrays, dimension_indices, strings_v2) = if stop.is_some() {
        (None, None, None)
    } else {
        let (arrays, indices) = read_netcdf_arrays(&mut r, max, &mut staged)?;
        let strings_v2 = (version >= 2)
            .then(|| -> io::Result<_> {
                Ok([
                    read_string_10_1(&mut r, max)?,
                    read_string_10_1(&mut r, max)?,
                    read_string_10_1(&mut r, max)?,
                    read_string_10_1(&mut r, max)?,
                ])
            })
            .transpose()?;
        (Some(arrays), Some(indices), strings_v2)
    };
    *reader = r;
    *table = staged;
    Ok(NetCdfFeatureClassNameBody10_1 {
        key,
        version,
        strings,
        longs,
        workspace,
        arrays,
        dimension_indices,
        strings_v2,
        stop,
    })
}

pub const NETCDF_TABLE_NAME_CLASS_ID: [u8; 16] = [
    0x23, 0x7a, 0x59, 0x2d, 0x89, 0xa9, 0xc1, 0x43, 0x9b, 0x1b, 0x19, 0xe7, 0x5b, 0xbf, 0xb7, 0x8f,
];

#[derive(Debug, Clone, PartialEq)]
pub struct NetCdfTableNameBody10_1 {
    pub version: u16,
    pub strings: [String; 3],
    pub workspace: WorkspaceNameSlot10_1,
    /// 按流中顺序保留前两个成员数组和临时维度名称数组。
    pub arrays: Option<[StringArraySlot10_1; 3]>,
    pub dimension_indices: Option<RasterLongArraySlot10_1>,
    pub stop: Option<DatasetNameMoreStop10_1>,
}

/// NetCDFDB.dll 0x7ae2fdc0 与 0x7ae2fff0 使用宿主 ObjectStream 的五个槽。
pub(crate) fn read_netcdf_table_name_body_10_1(
    reader: &mut Reader<'_>,
    max: usize,
    table: &mut RefTable10_1,
) -> io::Result<NetCdfTableNameBody10_1> {
    let mut r = reader.clone();
    let mut staged = table.clone();
    let version = r.read_u16_le()?;
    if (version as i16) > 1 {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "NetCDFTableName 版本不支持",
        ));
    }
    let strings = [
        read_string_10_1(&mut r, max)?,
        read_string_10_1(&mut r, max)?,
        read_string_10_1(&mut r, max)?,
    ];
    let mut stop = None;
    let workspace = read_workspace_slot_10_1(&mut r, max, &mut staged, &mut stop)?;
    let (arrays, dimension_indices) = if stop.is_some() {
        (None, None)
    } else {
        let (arrays, indices) = read_netcdf_arrays(&mut r, max, &mut staged)?;
        (Some(arrays), Some(indices))
    };
    *reader = r;
    *table = staged;
    Ok(NetCdfTableNameBody10_1 {
        version,
        strings,
        workspace,
        arrays,
        dimension_indices,
        stop,
    })
}
