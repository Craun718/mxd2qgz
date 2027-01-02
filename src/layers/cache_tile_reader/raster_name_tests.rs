use super::raster_name_bodies::read_band_collection_name;
use super::*;

fn encoded_string(text: &str) -> Vec<u8> {
    let payload: Vec<_> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

fn body_with_null_workspace(gate: i32) -> Vec<u8> {
    let mut bytes = gate.to_le_bytes().to_vec();
    for value in ["one", "two", "three", ""] {
        bytes.extend(encoded_string(value));
    }
    bytes.extend([0; 16]);
    if gate >= 3 {
        bytes.extend(0x1122_3344_i32.to_le_bytes());
    }
    if gate >= 4 {
        bytes.extend(0x5566_7788_i32.to_le_bytes());
    }
    bytes
}

#[test]
fn system_core_arrays_use_signed_version_gate() {
    let mut longs = vec![0xff, 0xff, 1, 0, 0, 0];
    longs.extend_from_slice(&42i32.to_le_bytes());
    longs.push(0xaa);
    let mut reader = Reader::new(&longs);
    assert_eq!(
        read_long_array_body(&mut reader, 1024).unwrap(),
        (0xffff, vec![42])
    );
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xaa]);

    let strings = [0, 0x80, 0, 0, 0, 0, 0xaa];
    let mut reader = Reader::new(&strings);
    use crate::objects::string_array::read_string_array_body_10_1;
    assert_eq!(
        read_string_array_body_10_1(&mut reader, 1024).unwrap(),
        (0x8000, vec![])
    );
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xaa]);

    assert_eq!(
        read_long_array_body(&mut Reader::new(&[2, 0]), 1024)
            .unwrap_err()
            .kind(),
        io::ErrorKind::Unsupported
    );
    assert_eq!(
        read_string_array_body_10_1(&mut Reader::new(&[2, 0]), 1024)
            .unwrap_err()
            .kind(),
        io::ErrorKind::Unsupported
    );
}

#[test]
fn band_collection_back_reference_retains_source_and_indices() {
    for parent_class in [
        RASTER_DATASET_NAME_CLASS_ID,
        NETCDF_RASTER_DATASET_NAME_CLASS_ID,
    ] {
        let mut refs = RefTable10_1::new();
        refs.register(21);
        refs.mark_dataset_source(parent_class, 21, "raster", Some("data.gdb"), None, None);

        let mut bytes = RASTER_BAND_COLLECTION_NAME_CLASS_ID.to_vec();
        bytes.extend(22_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(encoded_string("集合"));
        bytes.extend(parent_class);
        bytes.extend(21_u32.to_le_bytes());
        bytes.extend(LONG_ARRAY_CLASS_ID);
        bytes.extend(23_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(3_i32.to_le_bytes());
        for index in [2_i32, 0, 2] {
            bytes.extend(index.to_le_bytes());
        }
        let first_end = bytes.len();
        bytes.extend(RASTER_BAND_COLLECTION_NAME_CLASS_ID);
        bytes.extend(22_u32.to_le_bytes());

        let mut reader = Reader::new(&bytes);
        read_name_slot(&mut reader, 1024, &mut refs, 16).unwrap();
        assert_eq!(reader.position(), first_end);
        let reference = read_name_slot(&mut reader, 1024, &mut refs, 16).unwrap();
        assert!(matches!(
            reference.entry,
            ObjectEntry10_1::BackReference { key: 22, .. }
        ));
        let source = refs
            .dataset_source(RASTER_BAND_COLLECTION_NAME_CLASS_ID, 22)
            .unwrap();
        assert_eq!(source.name.as_ref(), "raster");
        assert_eq!(source.path.as_deref(), Some("data.gdb"));
        assert_eq!(source.band_indices.as_deref(), Some(&[2, 0, 2][..]));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn band_collection_resolves_ordered_long_array_back_reference() {
    let mut definition = LONG_ARRAY_CLASS_ID.to_vec();
    definition.extend(27_u32.to_le_bytes());
    definition.extend(1_u16.to_le_bytes());
    definition.extend(3_i32.to_le_bytes());
    for index in [2_i32, 0, 2] {
        definition.extend(index.to_le_bytes());
    }
    let mut refs = RefTable10_1::new();
    read_long_array_slot(&mut Reader::new(&definition), 1024, &mut refs).unwrap();

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(encoded_string("组合"));
    bytes.extend([0; 16]);
    let array_offset = bytes.len();
    bytes.extend(LONG_ARRAY_CLASS_ID);
    bytes.extend(27_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let body = read_band_collection_name(&mut reader, 1024, &mut refs, 16).unwrap();
    assert!(matches!(
        body.array_entry,
        ObjectEntry10_1::BackReference { key: 27, .. }
    ));
    assert_eq!(body.array, Some((1, vec![2, 0, 2])));
    assert_eq!(reader.position(), bytes.len());

    for version in [0_u16, 2, i16::MAX as u16] {
        bytes[..2].copy_from_slice(&version.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let body = read_band_collection_name(&mut reader, 1024, &mut refs, 16).unwrap();
        assert_eq!(body.version, version);
        assert_eq!(body.array, Some((1, vec![2, 0, 2])));
        assert_eq!(reader.remaining(), 0);
    }

    bytes[..2].copy_from_slice(&(-1_i16).to_le_bytes());
    let err = read_band_collection_name(&mut Reader::new(&bytes), 1024, &mut refs, 16).unwrap_err();
    assert_eq!(err.kind(), io::ErrorKind::Unsupported);

    bytes[..2].copy_from_slice(&1_u16.to_le_bytes());
    bytes[array_offset..array_offset + 16].fill(0x42);
    let body = read_band_collection_name(&mut Reader::new(&bytes), 1024, &mut refs, 16).unwrap();
    assert_eq!(body.array, Some((1, vec![2, 0, 2])));
}

#[test]
fn band_name_back_reference_resolves_its_parent_dataset_fields() {
    let mut refs = RefTable10_1::new();
    refs.register(12);
    refs.mark_dataset_source(
        RASTER_DATASET_NAME_CLASS_ID,
        12,
        "image",
        Some("rasters.gdb"),
        None,
        None,
    );

    let mut bytes = RASTER_BAND_NAME_CLASS_ID.to_vec();
    bytes.extend(13_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    for text in ["image\\Band_2", "", ""] {
        bytes.extend(encoded_string(text));
    }
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(RASTER_DATASET_NAME_CLASS_ID);
    bytes.extend(12_u32.to_le_bytes());
    let first_end = bytes.len();
    bytes.extend(RASTER_BAND_NAME_CLASS_ID);
    bytes.extend(13_u32.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    read_name_slot(&mut reader, 1024, &mut refs, 16).unwrap();
    assert_eq!(reader.position(), first_end);
    let slot = read_name_slot(&mut reader, 1024, &mut refs, 16).unwrap();
    assert!(matches!(
        slot.entry,
        ObjectEntry10_1::BackReference { key: 13, .. }
    ));
    let source = refs.dataset_source(RASTER_BAND_NAME_CLASS_ID, 13).unwrap();
    assert_eq!(source.name.as_ref(), "image");
    assert_eq!(source.path.as_deref(), Some("rasters.gdb"));
    assert_eq!(source.band_name.as_deref(), Some("Band_2"));
    assert!(
        refs.dataset_source(RASTER_DATASET_NAME_CLASS_ID, 13)
            .is_none()
    );
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn workspace_back_reference_requires_the_matching_class() {
    let mut bytes = body_with_null_workspace(4);
    let offset = bytes.len() - 24;
    bytes.splice(
        offset..offset + 16,
        WORKSPACE_NAME_CLASS_ID
            .into_iter()
            .chain(12_u32.to_le_bytes()),
    );
    let mut refs = RefTable10_1::new();
    refs.register(12);
    refs.mark_workspace_path(12, "raster.gdb");

    for (class, expected) in [
        (WORKSPACE_NAME_CLASS_ID, Some("raster.gdb")),
        ([0x42; 16], None),
    ] {
        bytes[offset..offset + 16].copy_from_slice(&class);
        let mut reader = Reader::new(&bytes);
        let body = read_raster_dataset_name_body_10_1(&mut reader, 1024, &mut refs, 9).unwrap();
        assert_eq!(body.workspace_path(), expected);
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn workspace_back_reference_uses_the_registered_class() {
    for registered in [WORKSPACE_NAME_CLASS_ID, [0x42; 16]] {
        let mut refs = RefTable10_1::new();
        let mut header = registered.to_vec();
        header.extend(12_u32.to_le_bytes());
        read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
        refs.mark_workspace_path(12, "raster.gdb");
        let before = refs.clone();

        let mut bytes = body_with_null_workspace(4);
        let offset = bytes.len() - 24;
        let claimed = if registered == WORKSPACE_NAME_CLASS_ID {
            [0x42; 16]
        } else {
            WORKSPACE_NAME_CLASS_ID
        };
        bytes.splice(
            offset..offset + 16,
            claimed.into_iter().chain(12_u32.to_le_bytes()),
        );
        let mut reader = Reader::new(&bytes);
        let body = read_raster_dataset_name_body_10_1(&mut reader, 1024, &mut refs, 9).unwrap();
        assert_eq!(refs, before);
        if registered == WORKSPACE_NAME_CLASS_ID {
            assert_eq!(body.workspace_path(), Some("raster.gdb"));
            assert_eq!(reader.position(), bytes.len());
        } else {
            assert!(
                matches!(body.stop, Some(RasterDatasetNameStop10_1::UnsupportedWorkspaceClass {
                class_id, key: 12,
            }) if class_id == registered)
            );
            assert_eq!(reader.position(), offset);
        }
    }
}

#[test]
fn parses_modern_gate_strings_null_slot_and_versioned_tail() {
    let bytes = body_with_null_workspace(4);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();

    let parsed = read_raster_dataset_name_body_10_1(&mut reader, 0x1000, &mut table, 1545).unwrap();

    assert_eq!(parsed.version_gate, 4);
    assert_eq!(
        parsed.strings.as_ref().unwrap(),
        &["one", "two", "three", ""]
    );
    assert!(matches!(
        parsed.workspace,
        Some(RasterDatasetWorkspaceSlot10_1::Null)
    ));
    assert_eq!(parsed.tail_at_6c, Some(0x1122_3344));
    assert_eq!(parsed.tail_at_70, Some(0x5566_7788));
    assert_eq!(reader.position(), bytes.len());
    assert!(table.is_empty());
}

#[test]
fn gate_three_reads_only_the_first_trailing_integer() {
    let mut bytes = body_with_null_workspace(3);
    bytes.extend([0xaa; 4]);
    let expected_end = bytes.len() - 4;
    let mut reader = Reader::new(&bytes);

    let parsed =
        read_raster_dataset_name_body_10_1(&mut reader, 0x1000, &mut RefTable10_1::new(), 9)
            .unwrap();

    assert_eq!(parsed.tail_at_6c, Some(0x1122_3344));
    assert_eq!(parsed.tail_at_70, None);
    assert_eq!(reader.position(), expected_end);
}

#[test]
fn zero_gate_rejects_zero_length_first_string_and_rolls_back() {
    let bytes = body_with_null_workspace(0);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();

    let error = read_raster_dataset_name_body_10_1(&mut reader, 0x1000, &mut table, 9).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

#[test]
fn truncation_rolls_back_cursor_and_reference_table() {
    let bytes = body_with_null_workspace(4);
    for end in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        let mut table = RefTable10_1::new();
        assert!(read_raster_dataset_name_body_10_1(&mut reader, 0x1000, &mut table, 9).is_err());
        assert_eq!(reader.position(), 0, "截断位置 {end} 应回滚");
        assert!(table.is_empty());
    }
}

#[test]
fn band_collection_wrapping_band_name_propagates_band_name_only_for_zero_index() {
    for (collection_key, array_key, indices, expected_band_name) in [
        (41_u32, 42_u32, vec![0_i32], Some("Band_A")),
        (43_u32, 44_u32, vec![1_i32], None),
        (45_u32, 46_u32, vec![0_i32, 1], None),
    ] {
        let mut refs = RefTable10_1::new();
        refs.register(40);
        refs.mark_dataset_source(
            RASTER_BAND_NAME_CLASS_ID,
            40,
            "raster",
            Some("data.gdb"),
            Some("Band_A"),
            None,
        );

        let mut bytes = RASTER_BAND_COLLECTION_NAME_CLASS_ID.to_vec();
        bytes.extend(collection_key.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(encoded_string("集合"));
        bytes.extend(RASTER_BAND_NAME_CLASS_ID);
        bytes.extend(40_u32.to_le_bytes());
        bytes.extend(LONG_ARRAY_CLASS_ID);
        bytes.extend(array_key.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend((indices.len() as i32).to_le_bytes());
        for index in &indices {
            bytes.extend(index.to_le_bytes());
        }
        bytes.extend(RASTER_BAND_COLLECTION_NAME_CLASS_ID);
        bytes.extend(collection_key.to_le_bytes());

        let mut reader = Reader::new(&bytes);
        read_name_slot(&mut reader, 1024, &mut refs, 16).unwrap();
        let reference = read_name_slot(&mut reader, 1024, &mut refs, 16).unwrap();
        assert!(matches!(
            reference.entry,
            ObjectEntry10_1::BackReference { key, .. } if key == collection_key
        ));
        let source = refs
            .dataset_source(RASTER_BAND_COLLECTION_NAME_CLASS_ID, collection_key)
            .unwrap();
        assert_eq!(source.name.as_ref(), "raster");
        assert_eq!(source.path.as_deref(), Some("data.gdb"));
        assert_eq!(source.band_name.as_deref(), expected_band_name);
        assert_eq!(source.band_indices.as_deref(), Some(indices.as_slice()));
        assert_eq!(reader.position(), bytes.len());
    }
}
