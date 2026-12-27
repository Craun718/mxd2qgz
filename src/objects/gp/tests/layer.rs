use super::*;

#[test]
fn gp_feature_record_set_layer_reads_drawing_and_templates() {
    use crate::layers::annotate_props::EDIT_TEMPLATE_MANAGER_CLASS_ID;

    for version in 0_u16..=3 {
        let mut bytes = GP_FEATURE_RECORD_SET_LAYER_CLASS_ID.to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 9, 0]);
        bytes.extend([0; 16]);
        let empty_text = [2, 0, 0, 0, 0, 0];
        if version >= 2 {
            bytes.extend(empty_text);
            bytes.extend(7_u16.to_le_bytes());
        }
        bytes.extend(empty_text);
        bytes.extend(empty_text);
        bytes.extend(FEATURE_LAYER_DRAWING_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend([0; 16]);
        if version == 3 {
            bytes.extend(EDIT_TEMPLATE_MANAGER_CLASS_ID);
            bytes.extend(3_u32.to_le_bytes());
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
        }
        let read = |reader: &mut Reader<'_>| {
            read_gp_coded_value_slot(reader, 1024, &mut RefTable10_1::new(), 0)
        };
        for cut in 0..bytes.len() {
            assert!(read(&mut Reader::new(&bytes[..cut])).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let coded = read(&mut reader).unwrap().body.unwrap();
        let GpCodedValue10_1::FeatureRecordSetLayer(layer) = coded.value else {
            panic!("应读取 GPFeatureRecordSetLayer");
        };
        assert!(matches!(
            layer.drawing.body.as_deref(),
            Some(LayerDrawingDescription10_1::Feature(_))
        ));
        assert_eq!(
            layer.record_set.v2,
            (version >= 2).then_some((String::new(), 7))
        );
        assert_eq!(
            layer
                .templates
                .and_then(|slot| slot.body)
                .map(|body| body.version),
            (version == 3).then_some(1)
        );
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn gp_record_set_reads_inline_rows_and_byte_arrays() {
    use crate::objects::property_set::PropertyValue10_1;
    use crate::stream::variant_array::ClassVariantArray10_1;

    for version in 0_u16..=2 {
        let mut bytes = GP_RECORD_SET_CLASS_ID.to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 9, 0]);
        bytes.extend(RECORD_SET_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(FIELDS_CLASS_ID);
        bytes.extend(3_u32.to_le_bytes());
        bytes.extend([1, 0, 0, 0, 0, 0]);
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(0x2011_u16.to_le_bytes());
        bytes.extend([0; 14]);
        bytes.extend(3_i32.to_le_bytes());
        bytes.extend([0x12, 0x34, 0x56]);
        bytes.extend(0_i16.to_le_bytes());
        bytes.extend(0_i32.to_le_bytes());
        let empty_text = [2, 0, 0, 0, 0, 0];
        if version == 2 {
            bytes.extend(empty_text);
            bytes.extend(7_u16.to_le_bytes());
        }
        bytes.extend(empty_text);
        let read = |reader: &mut Reader<'_>| {
            read_gp_coded_value_slot(reader, 1024, &mut RefTable10_1::new(), 0)
        };
        for cut in 0..bytes.len() {
            assert!(read(&mut Reader::new(&bytes[..cut])).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let body = read(&mut reader).unwrap().body.unwrap();
        let GpCodedValue10_1::RecordSet(value) = body.value else {
            panic!("应读取 GPRecordSet");
        };
        let records = value.records.body.unwrap();
        assert_eq!(records.raw_count, 2);
        assert_eq!(
            records.rows[0].values,
            [PropertyValueObjectStream10_1::Inline(
                PropertyValue10_1::Array(ClassVariantArray10_1::Fixed {
                    vartype: 17,
                    element_bytes: 1,
                    raw: vec![0x12, 0x34, 0x56],
                })
            )]
        );
        assert!(records.rows[1].values.is_empty());
        assert_eq!(value.v2, (version == 2).then_some((String::new(), 7)));
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn gp_table_view_reads_versioned_slots() {
    for version in 0_u16..=2 {
        let mut bytes = GP_TABLE_VIEW_CLASS_ID.to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 9, 0]);
        let empty_text = [2, 0, 0, 0, 0, 0];
        bytes.extend(empty_text);
        bytes.extend(DE_TEXT_FILE_CLASS_ID);
        bytes.extend(3_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend([0; 6]);
        bytes.extend(empty_text.repeat(3));
        bytes.extend([0; 10]);
        bytes.extend(empty_text);
        bytes.extend([0; 16]);
        if version == 2 {
            bytes.extend(DE_TEXT_FILE_CLASS_ID);
            bytes.extend(3_u32.to_le_bytes());
            bytes.extend(GP_FIELD_INFO_CLASS_ID);
            bytes.extend(2_u32.to_le_bytes());
            bytes.extend([1, 0, 1, 0, 7, 0]);
            bytes.extend(0_i32.to_le_bytes());
        }
        let read = |reader: &mut Reader<'_>| {
            read_gp_coded_value_slot(reader, 1024, &mut RefTable10_1::new(), 0)
        };
        for cut in 0..bytes.len() {
            assert!(read(&mut Reader::new(&bytes[..cut])).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let coded = read(&mut reader).unwrap().body.unwrap();
        let GpCodedValue10_1::TableView(view) = coded.value else {
            panic!("应读取 GPTableView");
        };
        assert_eq!((coded.version, coded.base_short), (version, 9));
        assert!(matches!(
            view.table.body.as_deref(),
            Some(DeChild10_1::TextFile { version: 1, .. })
        ));
        if let Some(tail) = &view.tail {
            assert!(matches!(
                tail.table.entry,
                ObjectEntry10_1::BackReference {
                    class_id: DE_TEXT_FILE_CLASS_ID,
                    key: 3
                }
            ));
            assert!(tail.table.body.is_none());
        }
        assert_eq!(view.fid_set.entry, ObjectEntry10_1::Null);
        assert_eq!(
            view.tail
                .and_then(|tail| tail.field_info.body)
                .map(|body| body.base_short),
            (version == 2).then_some(7)
        );
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn gp_raster_layer_reads_text_and_field_reference() {
    for version in 0_u16..=1 {
        let mut bytes = GP_RASTER_LAYER_CLASS_ID.to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([2, 0, 1, 0, 9, 0]);
        let empty_text = [2, 0, 0, 0, 0, 0];
        bytes.extend(empty_text);
        bytes.extend([0; 32]);
        bytes.extend(empty_text);
        bytes.extend(FIELD_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());

        let mut refs = RefTable10_1::new();
        let mut field_header = FIELD_CLASS_ID.to_vec();
        field_header.extend(2_u32.to_le_bytes());
        read_object_entry_10_1(&mut Reader::new(&field_header), &mut refs).unwrap();
        for cut in 0..bytes.len() {
            assert!(
                read_gp_layer_slot(&mut Reader::new(&bytes[..cut]), 1024, &mut refs.clone(), 0)
                    .is_err()
            );
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let coded = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        let GpCodedValue10_1::RasterLayer(layer) = coded.value else {
            panic!("应读取 GPRasterLayer");
        };
        assert_eq!((coded.version, layer.version), (version, 2));
        let raster = layer.raster.unwrap();
        assert!(raster.text.is_empty());
        assert!(matches!(
            raster.field.entry,
            ObjectEntry10_1::BackReference { key: 2, .. }
        ));
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn gp_layers_read_derived_version_and_base() {
    for class_id in [
        GP_TIN_LAYER_CLASS_ID,
        GP_TERRAIN_LAYER_CLASS_ID,
        GP_TOPOLOGY_LAYER_CLASS_ID,
        GP_NETWORK_DATASET_LAYER_CLASS_ID,
        GP_LAS_DATASET_LAYER_CLASS_ID,
    ] {
        for version in 0_u16..=1 {
            let mut bytes = class_id.to_vec();
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend([2, 0, 1, 0, 9, 0]);
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([0; 32]);
            for cut in 0..bytes.len() {
                assert!(
                    read_gp_layer_slot(
                        &mut Reader::new(&bytes[..cut]),
                        1024,
                        &mut RefTable10_1::new(),
                        0
                    )
                    .is_err()
                );
            }
            if class_id == GP_LAS_DATASET_LAYER_CLASS_ID && version == 0 {
                assert_eq!(
                    read_gp_layer_slot(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new(), 0)
                        .unwrap_err()
                        .kind(),
                    ErrorKind::InvalidData
                );
                continue;
            }
            let end = bytes.len();
            bytes.push(0xa5);
            let mut reader = Reader::new(&bytes);
            let coded = read_gp_coded_value_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0)
                .unwrap()
                .body
                .unwrap();
            let layer = match (class_id, coded.value) {
                (GP_TIN_LAYER_CLASS_ID, GpCodedValue10_1::TinLayer(layer))
                | (GP_TERRAIN_LAYER_CLASS_ID, GpCodedValue10_1::TerrainLayer(layer))
                | (GP_TOPOLOGY_LAYER_CLASS_ID, GpCodedValue10_1::TopologyLayer(layer))
                | (
                    GP_NETWORK_DATASET_LAYER_CLASS_ID,
                    GpCodedValue10_1::NetworkDatasetLayer(layer),
                )
                | (GP_LAS_DATASET_LAYER_CLASS_ID, GpCodedValue10_1::LasDatasetLayer(layer)) => {
                    layer
                }
                _ => panic!("应读取对应的 GP 图层"),
            };
            assert_eq!(
                (coded.version, coded.base_version, coded.base_short),
                (version, 1, 9)
            );
            assert_eq!(layer.derived_version, Some(version));
            assert_eq!(layer.version, 2);
            assert_eq!(reader.position(), end);

            let mut reader = Reader::new(&bytes);
            let slot = read_gp_layer_slot(&mut reader, 1024, &mut RefTable10_1::new(), 0).unwrap();
            assert_eq!(slot.body.unwrap(), layer);
            assert_eq!(reader.position(), end);
            bytes[20] = 2;
            assert_eq!(
                read_gp_layer_slot(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new(), 0)
                    .unwrap_err()
                    .kind(),
                ErrorKind::InvalidData
            );
        }
    }
}

#[test]
fn gp_feature_layers_read_versioned_feature_tail() {
    for class_id in [GP_FEATURE_LAYER_CLASS_ID, GP_RASTER_CATALOG_LAYER_CLASS_ID] {
        for version in 0_u16..=2 {
            let mut bytes = class_id.to_vec();
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend([2, 0, 1, 0, 9, 0]);
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([0; 32]);
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.extend([0; 16]);
            if version == 2 {
                bytes.extend([0; 16]);
                bytes.extend(GP_FIELD_INFO_CLASS_ID);
                bytes.extend(2_u32.to_le_bytes());
                bytes.extend([1, 0, 1, 0, 7, 0]);
                bytes.extend(0_i32.to_le_bytes());
            }
            let read = |reader: &mut Reader<'_>| {
                read_gp_coded_value_slot(reader, 1024, &mut RefTable10_1::new(), 0)
            };
            for cut in 0..bytes.len() {
                assert!(read(&mut Reader::new(&bytes[..cut])).is_err());
            }
            let end = bytes.len();
            bytes.push(0x5a);
            let mut reader = Reader::new(&bytes);
            let coded = read(&mut reader).unwrap().body.unwrap();
            assert_eq!(
                (coded.version, coded.base_version, coded.base_short),
                (version, 1, 9)
            );
            let layer = match (class_id, coded.value) {
                (GP_FEATURE_LAYER_CLASS_ID, GpCodedValue10_1::FeatureLayer(layer))
                | (GP_RASTER_CATALOG_LAYER_CLASS_ID, GpCodedValue10_1::RasterCatalogLayer(layer)) => {
                    layer
                }
                _ => panic!("应读取对应的 GP 要素图层"),
            };
            let fields = layer.feature_layer.unwrap();
            assert_eq!(fields.fid_set.entry, ObjectEntry10_1::Null);
            assert_eq!(fields.table.is_some(), version == 2);
            assert_eq!(
                fields
                    .field_info
                    .and_then(|slot| slot.body)
                    .map(|body| body.base_short),
                (version == 2).then_some(7)
            );
            assert_eq!(reader.position(), end);
        }
    }
}

#[test]
fn gp_na_layer_reads_versioned_tail() {
    use crate::layers::na_class::NA_CLASS_DEFINITION_CLASS_ID;
    use crate::layers::na_layer::{
        NA_ATTRIBUTE_PARAMETER_VALUE_ARRAY_CLASS_ID, NA_ATTRIBUTE_PARAMETER_VALUE_CLASS_ID,
        NA_LOCATOR_FEATURE_AGENT_CLASS_ID,
    };

    for version in [-1_i16, 0, 1, 2, 3] {
        let mut bytes = GP_NA_LAYER_CLASS_ID.to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 2, 0, 1, 0, 9, 0]);
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 32]);
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(NA_CLASS_DEFINITION_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend([0; 54]);
        bytes.extend([0; 16]);
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(NA_LOCATOR_FEATURE_AGENT_CLASS_ID);
        bytes.extend(3_u32.to_le_bytes());
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(4_i32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
        bytes.extend((-1_i32).to_le_bytes());
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([b'X', 0, 0, 0]);
        bytes.extend(0_u32.to_le_bytes());
        bytes.extend(NA_LOCATOR_FEATURE_AGENT_CLASS_ID);
        bytes.extend(3_u32.to_le_bytes());
        bytes.extend(17_u16.to_le_bytes());
        bytes.extend([0; 32]);
        if version >= 1 {
            bytes.extend(NA_ATTRIBUTE_PARAMETER_VALUE_ARRAY_CLASS_ID);
            bytes.extend(4_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend(NA_ATTRIBUTE_PARAMETER_VALUE_CLASS_ID);
            bytes.extend(5_u32.to_le_bytes());
            bytes.extend([0; 2 + 8 + 4 + 16]);
            bytes.extend([0x42; 16]);
            bytes.extend(5_u32.to_le_bytes());
        }
        if version >= 2 {
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend([0; 16]);
        }
        if version >= 3 {
            bytes.extend(18_u16.to_le_bytes());
        }
        let parse = |reader: &mut Reader<'_>| {
            read_gp_coded_value_slot(reader, 1024, &mut RefTable10_1::new(), 0)
        };
        for cut in 0..bytes.len() {
            assert!(
                parse(&mut Reader::new(&bytes[..cut])).is_err(),
                "截断于 {cut}"
            );
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let coded = parse(&mut reader).unwrap().body.unwrap();
        let GpCodedValue10_1::NaLayer(layer) = coded.value else {
            panic!("应读取 GPNALayer");
        };
        assert_eq!(coded.version as i16, version);
        let na = layer.na.unwrap();
        assert!(na.definitions[0].body.is_some());
        assert_eq!(na.agents[0].body.as_ref().unwrap().source, "X");
        assert!(matches!(
            na.agents[1].entry,
            ObjectEntry10_1::BackReference { key: 3, .. }
        ));
        assert_eq!(na.raw_short, 17);
        assert_eq!(na.parameters.is_some(), version >= 1);
        if let Some(parameters) = na.parameters {
            let body = parameters.body.unwrap();
            assert!(body.items[0].1.is_some());
            assert!(matches!(
                body.items[1].0,
                ObjectEntry10_1::BackReference { key: 5, .. }
            ));
        }
        assert_eq!(
            na.tables.map(|tables| tables.len()),
            (version >= 2).then_some(1)
        );
        assert_eq!(na.tail_short, (version == 3).then_some(18));
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn gp_composite_derivatives_read_as_coded_values_and_layer_references() {
    for class_id in [
        GP_COMPOSITE_LAYER_CLASS_ID,
        GP_MOSAIC_LAYER_CLASS_ID,
        GP_CADASTRAL_FABRIC_LAYER_CLASS_ID,
        GP_GROUP_LAYER_CLASS_ID,
    ] {
        let mut bytes = class_id.to_vec();
        bytes.extend(1_u32.to_le_bytes());
        let version_offset = bytes.len();
        bytes.extend([1, 0, 0, 0, 2, 0, 1, 0, 9, 0]);
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 32]);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err()
            );
        }
        let mut invalid = bytes.clone();
        invalid[version_offset] = 2;
        assert_eq!(
            read_gp_coded_value_slot(
                &mut Reader::new(&invalid),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .unwrap_err()
            .kind(),
            ErrorKind::InvalidData
        );

        let end = bytes.len();
        bytes.extend(class_id);
        bytes.extend(1_u32.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let coded = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0)
            .unwrap()
            .body
            .unwrap();
        assert_eq!(
            (coded.version, coded.base_version, coded.base_short),
            (1, 1, 9)
        );
        let layer = match (class_id, coded.value) {
            (GP_COMPOSITE_LAYER_CLASS_ID, GpCodedValue10_1::CompositeLayer(layer))
            | (GP_MOSAIC_LAYER_CLASS_ID, GpCodedValue10_1::MosaicLayer(layer))
            | (GP_CADASTRAL_FABRIC_LAYER_CLASS_ID, GpCodedValue10_1::CadastralFabricLayer(layer))
            | (GP_GROUP_LAYER_CLASS_ID, GpCodedValue10_1::GroupLayer(layer)) => layer,
            _ => panic!("应读取对应的 GP 组合图层"),
        };
        let members = layer.composite.unwrap();
        assert_eq!((members.base_version, members.raw_count), (0, 1));
        assert!(matches!(
            members.layers[0].entry,
            ObjectEntry10_1::BackReference { key: 1, .. }
        ));
        assert_eq!(reader.position(), end);
        let slot = read_gp_layer_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 1, .. }
        ));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn gp_composite_layer_reads_members_and_back_reference() {
    let mut bytes = GP_COMPOSITE_LAYER_CLASS_ID.to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 2, 0, 1, 0, 9, 0]);
    bytes.extend([2, 0, 0, 0, 0, 0]);
    bytes.extend([0; 32]);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(GP_COMPOSITE_LAYER_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    for cut in 0..bytes.len() {
        assert!(
            read_gp_layer_slot(
                &mut Reader::new(&bytes[..cut]),
                1024,
                &mut RefTable10_1::new(),
                0,
            )
            .is_err()
        );
    }
    let end = bytes.len();
    bytes.push(0xa5);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let outer = read_gp_layer_slot(&mut reader, 1024, &mut refs, 0).unwrap();
    let members = outer.body.unwrap().composite.unwrap();
    assert_eq!(
        (members.version, members.base_version, members.raw_count),
        (1, 0, 2)
    );
    assert_eq!(members.layers[0].entry, ObjectEntry10_1::Null);
    assert!(matches!(
        members.layers[1].entry,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    assert_eq!(reader.position(), end);
}

#[test]
fn gp_base_layer_reads_as_a_coded_value_and_back_reference() {
    for version in 0_u16..=2 {
        let mut bytes = GP_LAYER_CLASS_ID.to_vec();
        bytes.extend(56_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 9, 0, 4, 0, 0, 0, b'L', 0, 0, 0]);
        bytes.extend([0; 32]);
        if version < 2 {
            bytes.extend([0; 16]);
        }
        for cut in 0..bytes.len() {
            assert!(
                read_gp_coded_value_slot(
                    &mut Reader::new(&bytes[..cut]),
                    1024,
                    &mut RefTable10_1::new(),
                    0,
                )
                .is_err(),
                "版本 {version} 截断于 {cut}/{}",
                bytes.len()
            );
        }
        let end = bytes.len();
        bytes.extend(GP_LAYER_CLASS_ID);
        bytes.extend(56_u32.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert_eq!(
            (
                value.body.as_ref().map(|body| body.version),
                value.body.as_ref().map(|body| body.base_version),
                value.body.as_ref().map(|body| body.base_short),
            ),
            (Some(version), Some(1), Some(9))
        );
        let Some(body) = value.body else {
            panic!("应读取 GPLayer");
        };
        let GpCodedValue10_1::Layer(layer) = body.value else {
            panic!("应保留 GPLayer 类身份");
        };
        assert_eq!(layer.version, version);
        assert_eq!(layer.name, "L");
        assert_eq!(layer.element.entry, ObjectEntry10_1::Null);
        assert_eq!(reader.position(), end);

        let reference = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            reference.entry,
            ObjectEntry10_1::BackReference { class_id: GP_LAYER_CLASS_ID, key: 56 }
                if reference.body.is_none()
        ));
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn de_layer_reads_gp_layer_and_legacy_slot() {
    for version in 0_u16..=2 {
        let mut bytes = DE_LAYER_CLASS_ID.to_vec();
        bytes.extend(56_u32.to_le_bytes());
        bytes.extend([1, 0, 0, 0, 1, 0, 7, 0]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 10]);
        bytes.extend(GP_LAYER_CLASS_ID);
        bytes.extend(57_u32.to_le_bytes());
        let version_offset = bytes.len();
        bytes.extend(version.to_le_bytes());
        bytes.extend([1, 0, 9, 0, 4, 0, 0, 0, b'L', 0, 0, 0]);
        bytes.extend([0; 32]);
        if version < 2 {
            bytes.extend([0; 16]);
        }
        for cut in 0..bytes.len() {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).is_err());
        }
        let end = bytes.len();
        bytes.push(0xa5);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let object = read_gp_data_element_child(&mut reader, 1024, &mut refs, 0).unwrap();
        let Some(DeChild10_1::Layer { layer, .. }) = object.body.as_deref() else {
            panic!("应读取 DELayer");
        };
        let layer = layer.body.as_deref().unwrap();
        assert_eq!(layer.version, version);
        assert_eq!(layer.gp_value_short, 9);
        assert_eq!(layer.name, "L");
        assert_eq!(layer.element.entry, ObjectEntry10_1::Null);
        assert_eq!(
            layer.legacy_layer.as_ref().map(|slot| slot.entry),
            (version < 2).then_some(ObjectEntry10_1::Null),
        );
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            value.body.unwrap().value,
            GpCodedValue10_1::LayerDataElement(body)
                if Some(body.as_ref()) == object.body.as_deref()
        ));
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let value = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            value.entry,
            ObjectEntry10_1::BackReference { key: 56, .. }
        ));
        assert_eq!(reader.remaining(), 0);

        bytes[version_offset] = 3;
        let err =
            read_gp_data_element_child(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new(), 0)
                .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidData);
    }
}
