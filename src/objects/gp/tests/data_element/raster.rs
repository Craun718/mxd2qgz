use super::*;

#[test]
fn de_raster_dataset_reads_storage_slot_only_in_v2() {
    for version in 0_u16..=2 {
        let mut bytes = DE_RASTER_DATASET_CLASS_ID.to_vec();
        bytes.extend(40_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 54]);
        for value in [b'A', b'B', b'C'] {
            bytes.extend([4, 0, 0, 0, value, 0, 0, 0]);
        }
        bytes.extend((-4_i32).to_le_bytes());
        bytes.extend(7_u16.to_le_bytes());
        if version == 2 {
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
        let Some(DeChild10_1::RasterDataset {
            strings,
            raw_long,
            raw_short,
            storage,
            ..
        }) = object.body.as_deref()
        else {
            panic!("应读取 DERasterDataset");
        };
        assert_eq!(strings, &["A", "B", "C"]);
        assert_eq!((*raw_long, *raw_short), (-4, 7));
        assert_eq!(
            storage.as_ref().map(|slot| slot.entry),
            (version == 2).then_some(ObjectEntry10_1::Null)
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(
            matches!(slot.body.unwrap().value, GpCodedValue10_1::GeoDatasetDataElement(body)
            if Some(body.as_ref()) == object.body.as_deref())
        );
        assert_eq!(reader.position(), end);
        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 40, .. }
        ));
        assert!(slot.body.is_none());
    }
}

#[test]
fn raster_storage_def_reads_v4_and_nested_point_boundary() {
    let mut bytes = RASTER_STORAGE_DEF_CLASS_ID.to_vec();
    bytes.extend(51_u32.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes());
    for value in 1_i32..=6 {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(1);
    bytes.extend(1.25_f64.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(POINT_CLASS_ID);
    bytes.extend(52_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(3.0_f64.to_le_bytes());
    bytes.extend(4.0_f64.to_le_bytes());
    bytes.extend(8_u16.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'T', 0, 0, 0]);
    for cut in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_raster_storage_def_slot(&mut reader, 1024, &mut refs).is_err());
    }
    let end = bytes.len();
    bytes.extend(RASTER_STORAGE_DEF_CLASS_ID);
    bytes.extend(51_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let body = read_raster_storage_def_slot(&mut reader, 1024, &mut refs)
        .unwrap()
        .body
        .unwrap();
    assert_eq!(body.longs, [1, 2, 3, 4, 5, 6]);
    assert_eq!(body.xy_bits, Some([1.25_f64.to_bits(), 2.5_f64.to_bits()]));
    let point = body.point.unwrap();
    assert_eq!(
        point.entry,
        ObjectEntry10_1::NewObject {
            class_id: POINT_CLASS_ID,
            key: 52
        }
    );
    assert_eq!(point.body.unwrap().version, 1);
    assert_eq!(refs.registered_class(52), Some(POINT_CLASS_ID));
    assert_eq!(body.short, Some(8));
    assert_eq!(body.text.as_deref(), Some("T"));
    assert_eq!(reader.position(), end);
    let back_reference = read_raster_storage_def_slot(&mut reader, 1024, &mut refs).unwrap();
    assert_eq!(
        back_reference.entry,
        ObjectEntry10_1::BackReference {
            class_id: RASTER_STORAGE_DEF_CLASS_ID,
            key: 51,
        }
    );
    assert!(back_reference.body.is_none());
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn de_raster_band_reads_compact_table_and_versioned_variant() {
    for version in 0_u16..=3 {
        let mut bytes = DE_RASTER_BAND_CLASS_ID.to_vec();
        bytes.extend(53_u32.to_le_bytes());
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 10]);
        for _ in 0..3 {
            bytes.extend([2, 0, 0, 0, 0, 0]);
        }
        bytes.extend([0; 22]);
        bytes.extend(7_u16.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.extend([0; 32]);
        bytes.extend(4_u16.to_le_bytes());
        bytes.extend(1.5_f64.to_le_bytes());
        bytes.extend(2.5_f64.to_le_bytes());
        bytes.extend([0; 8]);
        if version == 3 {
            bytes.extend(9_i32.to_le_bytes());
        }
        if version >= 2 {
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(42_i32.to_le_bytes());
        } else {
            bytes.extend([0; 24]);
        }
        bytes.extend(11_i32.to_le_bytes());
        bytes.extend(12_i32.to_le_bytes());
        bytes.extend([0; 32]);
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
        let Some(DeChild10_1::RasterBand(body)) = object.body.as_deref() else {
            panic!("应读取 DERasterBand");
        };
        assert_eq!(body.table.table_short, 7);
        assert_eq!(body.raw_short, 4);
        assert_eq!(body.v3, (version == 3).then_some(9));
        assert_eq!(body.trailing_longs, [11, 12]);
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        let value = slot.body.unwrap();
        assert_eq!(value.version, version);
        assert!(
            matches!(value.value, GpCodedValue10_1::RasterBandDataElement(band) if band.as_ref() == body.as_ref())
        );
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes[..20]);
        let slot = read_gp_coded_value_slot(&mut reader, 1024, &mut refs, 0).unwrap();
        assert!(matches!(
            slot.entry,
            ObjectEntry10_1::BackReference { key: 53, .. }
        ));
        assert!(slot.body.is_none());
        assert_eq!(reader.remaining(), 0);
        assert!(
            read_gp_coded_value_slot(
                &mut Reader::new(&bytes[..end - 1]),
                1024,
                &mut RefTable10_1::new(),
                0
            )
            .is_err()
        );
    }
}
