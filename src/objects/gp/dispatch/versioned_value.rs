//! 带版本和 GPValue 公共头的编码值对象体。

use super::*;
use crate::layers::image_server_rules::read_raster_type_slot_10_1;
use crate::objects::property_set::read_padded_variant_object_stream_nested_10_1;

pub(super) fn has_versioned_gp_value_body(class_id: [u8; 16]) -> bool {
    matches!(
        class_id,
        GP_STRING_CLASS_ID
            | GP_TABLE_VIEW_CLASS_ID
            | GP_RECORD_SET_CLASS_ID
            | GP_FEATURE_RECORD_SET_LAYER_CLASS_ID
            | GP_FIELD_MAPPING_CLASS_ID
            | GP_RASTER_BUILDER_CLASS_ID
            | GP_RASTER_DATA_LAYER_CLASS_ID
            | GP_RASTER_DATA_CLASS_ID
            | GP_POINT_CLASS_ID
            | GP_CELL_SIZE_XY_CLASS_ID
            | GP_SA_CELL_SIZE_CLASS_ID
            | GP_WORKSPACE_EXTENSION_CLASS_ID
            | GP_DATA_FILE_CLASS_ID
            | GP_ADDRESS_LOCATOR_STYLE_CLASS_ID
            | GP_FIELD_INFO_EX_CLASS_ID
            | GP_FIELD_INFO_CLASS_ID
            | GP_3DA_DECIMATE_CLASS_ID
            | GP_3DA_INTERPOLATE_CLASS_ID
            | GP_NA_HIERARCHY_SETTINGS_CLASS_ID
            | NA_CLASS_FIELD_MAP_CLASS_ID
            | GP_ARC_INFO_ITEM_CLASS_ID
            | GP_ANALYSIS_CELL_SIZE_CLASS_ID
            | GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID
            | GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID
            | GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID
            | GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID
            | GP_RASTER_CALCULATOR_EXPRESSION_CLASS_ID
            | GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID
            | GP_SA_WEIGHTED_SUM_CLASS_ID
            | GP_SA_EXTRACT_VALUES_CLASS_ID
            | GP_SA_FUZZY_FUNCTION_CLASS_ID
            | GP_SA_REMAP_CLASS_ID
            | GP_SA_NUMBER_REMAP_CLASS_ID
            | GP_SA_HORIZONTAL_FACTOR_CLASS_ID
            | GP_SA_VERTICAL_FACTOR_CLASS_ID
            | GP_SA_NEIGHBORHOOD_CLASS_ID
            | GP_SA_TIME_CONFIGURATION_CLASS_ID
            | GP_SA_SEMI_VARIOGRAM_CLASS_ID
            | GP_SA_STRING_REMAP_CLASS_ID
            | GP_SA_RADIUS_CLASS_ID
            | GP_EVALUATION_SCALE_CLASS_ID
            | GP_SA_MAP_ALGEBRA_EXP_CLASS_ID
            | GP_ENVELOPE_CLASS_ID
            | GP_EXTENT_CLASS_ID
            | GP_SPATIAL_REFERENCE_CLASS_ID
            | GP_COORDINATE_SYSTEM_CLASS_ID
            | GP_XY_DOMAIN_CLASS_ID
            | GP_Z_DOMAIN_CLASS_ID
            | GP_M_DOMAIN_CLASS_ID
            | GP_SQL_EXPRESSION_CLASS_ID
            | GP_INFO_EXPRESSION_CLASS_ID
            | GP_CALCULATOR_EXPRESSION_CLASS_ID
            | GP_ROUTE_MEASURE_EVENT_PROPERTIES_CLASS_ID
            | GP_ENCRYPTED_STRING_CLASS_ID
            | GP_LONG_CLASS_ID
            | GP_DOUBLE_CLASS_ID
            | XML_INDEX_CLASS_ID
            | XML_INDEX_TAGS_CLASS_ID
            | XML_INDEX_TAG_CLASS_ID
            | GP_BOOLEAN_CLASS_ID
            | GP_DATE_CLASS_ID
            | GP_LINEAR_UNIT_CLASS_ID
            | GP_AREAL_UNIT_CLASS_ID
            | GP_VARIANT_CLASS_ID
            | GP_MULTI_VALUE_CLASS_ID
            | GP_SA_TOPO_FEATURES_CLASS_ID
            | GP_VALUE_TABLE_CLASS_ID
            | GP_RANDOM_NUMBER_GENERATOR_CLASS_ID
    )
}

pub(super) fn read_versioned_gp_value_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
    class_id: [u8; 16],
) -> io::Result<GpCodedValueBody10_1> {
    let version = reader.read_u16_le()?;
    let base_version = reader.read_u16_le()?;
    let max_version = match class_id {
        GP_FEATURE_RECORD_SET_LAYER_CLASS_ID => 3,
        GP_FIELD_MAPPING_CLASS_ID | GP_TABLE_VIEW_CLASS_ID | GP_RECORD_SET_CLASS_ID => 2,
        GP_SPATIAL_REFERENCE_CLASS_ID
        | GP_SA_SEMI_VARIOGRAM_CLASS_ID
        | GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID => 3,
        GP_SA_REMAP_CLASS_ID => 5,
        GP_SA_NUMBER_REMAP_CLASS_ID
        | GP_SA_STRING_REMAP_CLASS_ID
        | GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID
        | GP_ADDRESS_LOCATOR_STYLE_CLASS_ID => 4,
        GP_ENCRYPTED_STRING_CLASS_ID
        | GP_SA_RADIUS_CLASS_ID
        | GP_EVALUATION_SCALE_CLASS_ID
        | GP_SA_MAP_ALGEBRA_EXP_CLASS_ID
        | GP_SA_NEIGHBORHOOD_CLASS_ID
        | GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID
        | GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID
        | GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID
        | GP_FIELD_INFO_CLASS_ID => 2,
        _ => 1,
    };
    let version_unsupported = if class_id == NA_CLASS_FIELD_MAP_CLASS_ID {
        (version as i16) > 1
    } else if class_id == GP_NA_HIERARCHY_SETTINGS_CLASS_ID {
        version == 0
    } else {
        version > max_version
    };
    if version_unsupported || base_version > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "GP 编码值对象或 GPValue 版本超出 10.1 上限",
        ));
    }
    let base_short = reader.read_u16_le()?;
    let value = match class_id {
        GP_FEATURE_RECORD_SET_LAYER_CLASS_ID => GpCodedValue10_1::FeatureRecordSetLayer(Box::new(
            read_gp_feature_record_set_layer(reader, max_bytes, table, depth, version)?,
        )),
        GP_RECORD_SET_CLASS_ID => GpCodedValue10_1::RecordSet(Box::new(read_gp_record_set(
            reader, max_bytes, table, depth, version,
        )?)),
        GP_TABLE_VIEW_CLASS_ID => GpCodedValue10_1::TableView(Box::new(read_gp_table_view(
            reader, max_bytes, table, depth, version,
        )?)),
        GP_STRING_CLASS_ID => GpCodedValue10_1::String(read_string_10_1(reader, max_bytes)?),
        GP_ENCRYPTED_STRING_CLASS_ID => {
            GpCodedValue10_1::EncryptedString(read_string_10_1(reader, max_bytes)?)
        }
        GP_ENVELOPE_CLASS_ID | GP_EXTENT_CLASS_ID => {
            let raw_mode = (class_id == GP_EXTENT_CLASS_ID)
                .then(|| reader.read_u32_le().map(|mode| mode as i32))
                .transpose()?;
            let envelope =
                read_surround_envelope_slot(reader, max_bytes, table, "GP IEnvelope 槽")?;
            GpCodedValue10_1::Envelope {
                envelope: Box::new(envelope),
                raw_mode,
            }
        }
        GP_SPATIAL_REFERENCE_CLASS_ID
        | GP_COORDINATE_SYSTEM_CLASS_ID
        | GP_XY_DOMAIN_CLASS_ID
        | GP_Z_DOMAIN_CLASS_ID
        | GP_M_DOMAIN_CLASS_ID => {
            let reference = read_spatial_reference_entry_10_1(reader, max_bytes, table)?;
            let legacy_short = (class_id == GP_SPATIAL_REFERENCE_CLASS_ID && version == 2)
                .then(|| reader.read_u16_le())
                .transpose()?;
            GpCodedValue10_1::SpatialReference {
                reference: Box::new(reference),
                legacy_short,
            }
        }
        GP_SQL_EXPRESSION_CLASS_ID => {
            GpCodedValue10_1::SqlExpression(read_string_10_1(reader, max_bytes)?)
        }
        GP_INFO_EXPRESSION_CLASS_ID => {
            GpCodedValue10_1::InfoExpression(read_string_10_1(reader, max_bytes)?)
        }
        GP_CALCULATOR_EXPRESSION_CLASS_ID => {
            GpCodedValue10_1::CalculatorExpression(read_string_10_1(reader, max_bytes)?)
        }
        GP_ROUTE_MEASURE_EVENT_PROPERTIES_CLASS_ID => {
            GpCodedValue10_1::RouteMeasureEventProperties([
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ])
        }
        GP_DOUBLE_CLASS_ID => GpCodedValue10_1::DoubleBits(reader.read_f64_le()?.to_bits()),
        GP_FIELD_MAPPING_CLASS_ID => {
            let (raw_map_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
            let mut maps = Vec::new();
            for _ in 0..count {
                maps.push(read_gp_field_map_slot(reader, max_bytes, table, depth)?);
            }
            let (raw_table_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
            let mut tables = Vec::new();
            for _ in 0..count {
                tables.push(read_de_table_interface_slot(
                    reader, max_bytes, table, depth,
                )?);
            }
            let tail = (version >= 2)
                .then(|| read_de_table_interface_slot(reader, max_bytes, table, depth))
                .transpose()?;
            GpCodedValue10_1::FieldMapping {
                raw_map_count,
                maps,
                raw_table_count,
                tables,
                tail,
            }
        }
        GP_RASTER_BUILDER_CLASS_ID => GpCodedValue10_1::RasterBuilder(read_raster_type_slot_10_1(
            reader, max_bytes, table, depth,
        )?),
        GP_RASTER_DATA_LAYER_CLASS_ID => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPRasterDataLayer 名称嵌套过深",
                ));
            }
            GpCodedValue10_1::RasterDataLayer {
                name: Box::new(read_bookmark_name_slot_10_1(
                    reader,
                    max_bytes,
                    table,
                    depth + 1,
                )?),
                text: read_string_10_1(reader, max_bytes)?,
                drawing: read_layer_drawing_description_slot(reader, max_bytes, table)?,
            }
        }
        GP_RASTER_DATA_CLASS_ID => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPRasterData 名称嵌套过深",
                ));
            }
            GpCodedValue10_1::RasterData {
                name: Box::new(read_bookmark_name_slot_10_1(
                    reader,
                    max_bytes,
                    table,
                    depth + 1,
                )?),
                text: read_string_10_1(reader, max_bytes)?,
            }
        }
        GP_POINT_CLASS_ID => GpCodedValue10_1::Point {
            x_bits: reader.read_f64_le()?.to_bits(),
            y_bits: reader.read_f64_le()?.to_bits(),
        },
        GP_SA_RADIUS_CLASS_ID | GP_EVALUATION_SCALE_CLASS_ID | GP_SA_MAP_ALGEBRA_EXP_CLASS_ID => {
            let legacy_name = read_gp_legacy_name(reader, max_bytes, table, depth, version == 1)?;
            match class_id {
                GP_SA_RADIUS_CLASS_ID => GpCodedValue10_1::SaRadius {
                    legacy_name,
                    raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
                    distance_bits: reader.read_f64_le()?.to_bits(),
                },
                GP_EVALUATION_SCALE_CLASS_ID => GpCodedValue10_1::EvaluationScale {
                    legacy_name,
                    raw_longs: [
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                        reader.read_u32_le()? as i32,
                    ],
                },
                _ => GpCodedValue10_1::SaMapAlgebraExpression {
                    legacy_name,
                    expression: read_bstr_string_10_1(reader, max_bytes)?,
                },
            }
        }
        GP_SA_HORIZONTAL_FACTOR_CLASS_ID | GP_SA_VERTICAL_FACTOR_CLASS_ID => {
            GpCodedValue10_1::SaDistanceFactor(read_path_distance_factor_slot(
                reader,
                max_bytes,
                table,
                class_id == GP_SA_VERTICAL_FACTOR_CLASS_ID,
            )?)
        }
        GP_SA_TIME_CONFIGURATION_CLASS_ID => {
            GpCodedValue10_1::SaTimeConfiguration(read_gp_sa_time_configuration(reader, table)?)
        }
        GP_SA_SEMI_VARIOGRAM_CLASS_ID => GpCodedValue10_1::SaSemiVariogram(Box::new(
            read_gp_sa_semi_variogram(reader, max_bytes, table, depth, version)?,
        )),
        GP_SA_NEIGHBORHOOD_CLASS_ID => GpCodedValue10_1::SaNeighborhood(Box::new(
            read_gp_sa_neighborhood(reader, max_bytes, table, depth, version)?,
        )),
        GP_SA_REMAP_CLASS_ID | GP_SA_NUMBER_REMAP_CLASS_ID | GP_SA_STRING_REMAP_CLASS_ID => {
            GpCodedValue10_1::SaRemap(Box::new(read_gp_sa_remap(
                reader, max_bytes, table, depth, version, class_id,
            )?))
        }
        GP_WORKSPACE_EXTENSION_CLASS_ID => GpCodedValue10_1::WorkspaceExtension {
            name: read_string_10_1(reader, max_bytes)?,
            extension_guid: reader.read_bytes(16)?.try_into().unwrap(),
        },
        GP_DATA_FILE_CLASS_ID => GpCodedValue10_1::DataFile {
            data: read_gp_data_file_transport(reader, max_bytes, table)?,
            strings: [
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ],
        },
        GP_3DA_DECIMATE_CLASS_ID => GpCodedValue10_1::Decimate3da {
            raw_leading_long: reader.read_u32_le()? as i32,
            value_bits: reader.read_f64_le()?.to_bits(),
            raw_trailing_long: reader.read_u32_le()? as i32,
        },
        GP_3DA_INTERPOLATE_CLASS_ID => {
            let mut raw_longs = [0; 6];
            for value in &mut raw_longs {
                *value = reader.read_u32_le()? as i32;
            }
            GpCodedValue10_1::Interpolate3da {
                raw_longs,
                value_bits: reader.read_f64_le()?.to_bits(),
            }
        }
        GP_NA_HIERARCHY_SETTINGS_CLASS_ID => GpCodedValue10_1::NaHierarchySettings {
            raw_longs: [reader.read_u32_le()? as i32, reader.read_u32_le()? as i32],
        },
        NA_CLASS_FIELD_MAP_CLASS_ID => {
            let raw_count = reader.read_u32_le()? as i32;
            let count = raw_count.max(0) as usize;
            if count > max_bytes.min(reader.remaining()) / 24 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "NAClassFieldMap 条目数量超限",
                ));
            }
            let mut rows = Vec::new();
            for _ in 0..count {
                rows.push(NaClassFieldMapRow10_1 {
                    strings: [
                        read_bstr_string_10_1(reader, max_bytes)?,
                        read_bstr_string_10_1(reader, max_bytes)?,
                    ],
                    value: read_padded_variant_object_stream_nested_10_1(
                        reader, max_bytes, table, depth,
                    )?,
                });
            }
            GpCodedValue10_1::NaClassFieldMap { raw_count, rows }
        }
        GP_ADDRESS_LOCATOR_STYLE_CLASS_ID => {
            let strings = [
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ];
            let raw_flag = reader.read_u16_le()?;
            let configuration = (raw_flag != 0)
                .then(|| {
                    read_gp_address_locator_style_config(
                        reader, max_bytes, table, depth, version, raw_flag,
                    )
                    .map(Box::new)
                })
                .transpose()?;
            GpCodedValue10_1::AddressLocatorStyle {
                strings,
                configuration,
            }
        }
        GP_FIELD_INFO_EX_CLASS_ID => {
            GpCodedValue10_1::FieldInfoEx(read_string_10_1(reader, max_bytes)?)
        }
        GP_FIELD_INFO_CLASS_ID => read_gp_field_info(reader, max_bytes, version)?,
        GP_ARC_INFO_ITEM_CLASS_ID => GpCodedValue10_1::ArcInfoItem {
            strings: [
                read_string_10_1(reader, max_bytes)?,
                read_string_10_1(reader, max_bytes)?,
            ],
            raw_longs: [
                reader.read_u32_le()? as i32,
                reader.read_u32_le()? as i32,
                reader.read_u32_le()? as i32,
                reader.read_u32_le()? as i32,
                reader.read_u32_le()? as i32,
            ],
            raw_shorts: [
                reader.read_u16_le()?,
                reader.read_u16_le()?,
                reader.read_u16_le()?,
            ],
        },
        GP_ANALYSIS_CELL_SIZE_CLASS_ID => GpCodedValue10_1::AnalysisCellSize {
            size_bits: reader.read_f64_le()?.to_bits(),
            raw_text: read_string_10_1(reader, max_bytes)?,
        },
        GP_RASTER_GDB_ENV_COMPRESSION_CLASS_ID
        | GP_RASTER_GDB_ENV_PYRAMID_CLASS_ID
        | GP_RASTER_GDB_ENV_STATISTICS_CLASS_ID
        | GP_RASTER_GDB_ENV_TILE_SIZE_CLASS_ID => GpCodedValue10_1::RasterEnvironment(Box::new(
            read_gp_raster_environment(reader, max_bytes, table, depth, version, class_id)?,
        )),
        GP_RASTER_CALCULATOR_EXPRESSION_CLASS_ID => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPRasterCalculatorExpression 嵌套层数超限",
                ));
            }
            let expression = read_string_10_1(reader, max_bytes)?;
            let (raw_count, inputs) =
                read_gp_coded_value_list(reader, max_bytes, table, depth + 1)?;
            GpCodedValue10_1::RasterCalculatorExpression {
                expression,
                raw_count,
                inputs,
            }
        }
        GP_SA_EXTRACT_VALUES_CLASS_ID => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPSAExtractValues 嵌套层数超限",
                ));
            }
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 32)?;
            let mut rows = Vec::new();
            for _ in 0..count {
                rows.push([
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                ]);
            }
            GpCodedValue10_1::SaExtractValues { raw_count, rows }
        }
        GP_SA_WEIGHTED_OVERLAY_TABLE_CLASS_ID => {
            GpCodedValue10_1::SaWeightedOverlayTable(Box::new(read_gp_sa_weighted_overlay(
                reader, max_bytes, table, depth, version,
            )?))
        }
        GP_SA_WEIGHTED_SUM_CLASS_ID => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPSAWeightedSum 嵌套层数超限",
                ));
            }
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 48)?;
            let mut rows = Vec::new();
            for _ in 0..count {
                rows.push([
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                ]);
            }
            GpCodedValue10_1::SaWeightedSum { raw_count, rows }
        }
        GP_SA_FUZZY_FUNCTION_CLASS_ID => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPSAFuzzyFunction 嵌套层数超限",
                ));
            }
            GpCodedValue10_1::SaFuzzyFunction {
                arguments: [
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                    read_gp_coded_value_slot(reader, max_bytes, table, depth + 1)?,
                ],
                raw_flags: reader.read_bytes(2)?.try_into().unwrap(),
            }
        }
        GP_SA_CELL_SIZE_CLASS_ID => GpCodedValue10_1::SaCellSize {
            raw_mode: reader.read_u32_le()? as i32,
            x_bits: reader.read_f64_le()?.to_bits(),
            y_bits: reader.read_f64_le()?.to_bits(),
        },
        GP_CELL_SIZE_XY_CLASS_ID => GpCodedValue10_1::CellSizeXy {
            x_bits: reader.read_f64_le()?.to_bits(),
            y_bits: reader.read_f64_le()?.to_bits(),
        },
        XML_INDEX_CLASS_ID => GpCodedValue10_1::XmlIndex {
            first: read_bstr_string_10_1(reader, max_bytes)?,
            fields: read_gp_fields_slot(reader, max_bytes, table, depth)?,
            raw_long: reader.read_u32_le()?,
            tags: Box::new([
                read_gp_coded_value_slot_of_class(
                    reader,
                    max_bytes,
                    table,
                    depth,
                    XML_INDEX_TAGS_CLASS_ID,
                )?,
                read_gp_coded_value_slot_of_class(
                    reader,
                    max_bytes,
                    table,
                    depth,
                    XML_INDEX_TAGS_CLASS_ID,
                )?,
            ]),
            second: read_bstr_string_10_1(reader, max_bytes)?,
        },
        XML_INDEX_TAGS_CLASS_ID => {
            let (raw_count, count) = read_gp_coded_value_count(reader, max_bytes, 16)?;
            let mut tags = Vec::new();
            for _ in 0..count {
                tags.push(read_gp_coded_value_slot_of_class(
                    reader,
                    max_bytes,
                    table,
                    depth,
                    XML_INDEX_TAG_CLASS_ID,
                )?);
            }
            GpCodedValue10_1::XmlIndexTags { raw_count, tags }
        }
        XML_INDEX_TAG_CLASS_ID => GpCodedValue10_1::XmlIndexTag {
            first: read_bstr_string_10_1(reader, max_bytes)?,
            raw_longs: [reader.read_u32_le()?, reader.read_u32_le()?],
            second: read_bstr_string_10_1(reader, max_bytes)?,
        },
        GP_BOOLEAN_CLASS_ID => GpCodedValue10_1::Boolean(reader.read_u16_le()?),
        GP_DATE_CLASS_ID => GpCodedValue10_1::Date(Box::new(
            read_padded_variant_object_stream_nested_10_1(reader, max_bytes, table, depth)?,
        )),
        GP_LINEAR_UNIT_CLASS_ID => GpCodedValue10_1::LinearUnit {
            value_bits: reader.read_f64_le()?.to_bits(),
            unit: reader.read_u32_le()? as i32,
        },
        GP_AREAL_UNIT_CLASS_ID => GpCodedValue10_1::ArealUnit {
            value_bits: reader.read_f64_le()?.to_bits(),
            unit: reader.read_u32_le()? as i32,
        },
        GP_VARIANT_CLASS_ID => GpCodedValue10_1::Variant(Box::new(
            read_padded_variant_object_stream_nested_10_1(reader, max_bytes, table, depth)?,
        )),
        GP_RANDOM_NUMBER_GENERATOR_CLASS_ID => GpCodedValue10_1::RandomNumberGenerator {
            seed: reader.read_u32_le()? as i32,
            raw_generator: reader.read_u32_le()? as i32,
        },
        GP_MULTI_VALUE_CLASS_ID => {
            if depth >= MAX_BOOKMARK_NAME_NESTING {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "GPMultiValue 嵌套层数超限",
                ));
            }
            let type_name = read_bookmark_name_slot_10_1(reader, max_bytes, table, depth + 1)?;
            // Load 要求 IName。Open 返回对象的接口查询不影响后续流读取。
            let (raw_count, values) =
                read_gp_coded_value_list(reader, max_bytes, table, depth + 1)?;
            GpCodedValue10_1::MultiValue {
                type_name: Box::new(type_name),
                raw_count,
                values,
            }
        }
        GP_SA_TOPO_FEATURES_CLASS_ID | GP_VALUE_TABLE_CLASS_ID => {
            read_gp_value_table(reader, max_bytes, table, depth)?
        }
        _ => GpCodedValue10_1::Long(reader.read_u32_le()? as i32),
    };
    Ok(GpCodedValueBody10_1 {
        version,
        base_version,
        base_short,
        value,
    })
}
