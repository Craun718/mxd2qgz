use super::*;

#[test]
fn overlay_raster_type_name_preserves_instance_id_and_boundary() {
    let mut bytes = entry(&RASTER_TYPE_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(str_bytes("type"));
    bytes.extend(str_bytes("name"));
    bytes.extend((-7_i32).to_le_bytes());
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot else {
        panic!("应读取栅格类型名称");
    };
    assert!(
        matches!(body.as_ref(), RasterDatasetNameEntryBody10_1::RasterType(name)
        if name.instance_id == -7)
    );
    assert_eq!(refs.registered_class(90), Some(RASTER_TYPE_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_function_raster_name_preserves_version_seven_tail() {
    let mut bytes = entry(&FUNCTION_RASTER_DATASET_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(7_i16.to_le_bytes());
    for value in ["function", "", ""] {
        bytes.extend(str_bytes(value));
    }
    bytes.extend([0; 16]);
    bytes.extend(str_bytes("raster"));
    bytes.extend([0; 16]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 32]);
    bytes.extend(str_bytes("first"));
    bytes.extend(str_bytes("second"));
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot else {
        panic!("应读取函数栅格名称");
    };
    assert!(
        matches!(body.as_ref(), RasterDatasetNameEntryBody10_1::Function(name)
        if name.version == 7 && name.string_40.as_deref() == Some("first")
            && name.string_48.as_deref() == Some("second"))
    );
    assert_eq!(
        refs.registered_class(90),
        Some(FUNCTION_RASTER_DATASET_NAME_CLASS_ID)
    );
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_tile_names_preserve_the_following_field() {
    for class in [
        CACHE_RASTER_DATASET_NAME_CLASS_ID,
        INTERNET_TILED_LAYER_NAME_CLASS_ID,
    ] {
        let mut bytes = entry(&class, 90).to_vec();
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(str_bytes("tiles"));
        if class == CACHE_RASTER_DATASET_NAME_CLASS_ID {
            bytes.extend(str_bytes(""));
            bytes.extend([0; 48]);
        } else {
            bytes.extend(7_i32.to_le_bytes());
            bytes.extend([0; 16]);
        }
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            let mut refs = RefTable10_1::new();
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot
        else {
            panic!("应读取瓦片名称");
        };
        match body.as_ref() {
            RasterDatasetNameEntryBody10_1::Cache(name) => {
                assert_eq!(class, CACHE_RASTER_DATASET_NAME_CLASS_ID);
                assert_eq!(name.strings[0], "tiles");
            }
            RasterDatasetNameEntryBody10_1::InternetTiledLayer(name) => {
                assert_eq!(class, INTERNET_TILED_LAYER_NAME_CLASS_ID);
                assert_eq!(name.integer, 7);
            }
            _ => panic!("瓦片名称类型错误"),
        }
        assert_eq!(refs.registered_class(90), Some(class));
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_ags_names_read_inline_connection_and_shared_reference() {
    let mut bytes = entry(&AGS_SERVER_OBJECT_NAME, 90).to_vec();
    bytes.extend(3_i16.to_le_bytes());
    bytes.extend([0; 12]); // 三个空 BSTR。
    bytes.extend(entry(&AGS_SERVER_CONNECTION_NAME, 91));
    bytes.extend(2_i16.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(str_bytes("server"));
    bytes.extend([0; 12]); // v2–v3 的三个空 BSTR。
    let end = bytes.len();
    bytes.extend(entry(&TABLE_NAME_CLASS_ID, 91));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    assert!(
        matches!(slot, DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::AgsServerObject(body))
        if body.version == 3 && body.connection.body.as_ref().is_some_and(|connection|
            connection.extra_string.as_deref() == Some("server")))
    );
    assert_eq!(refs.registered_class(90), Some(AGS_SERVER_OBJECT_NAME));
    assert_eq!(reader.position(), end);
    assert!(matches!(
        read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap(),
        DatasetNameMoreSlot10_1::BackReference {
            class_id: AGS_SERVER_CONNECTION_NAME,
            key: 91
        }
    ));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn overlay_file_name_preserves_bstr_and_following_string() {
    let mut bytes = entry(&FILE_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_i16.to_le_bytes());
    let filename = "格网.shp";
    let units: Vec<_> = filename.encode_utf16().collect();
    bytes.extend((units.len() as u32).to_le_bytes());
    bytes.extend(units.into_iter().chain([0]).flat_map(u16::to_le_bytes));
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::File(body)) = slot else {
        panic!("应读取 FileName");
    };
    assert!(
        matches!(body.as_ref(), BookmarkNameEntry10_1::FileName { version: 1, name_string }
        if name_string == filename)
    );
    assert_eq!(refs.registered_class(90), Some(FILE_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_shortcut_reads_nested_target_and_following_string() {
    let mut bytes = Vec::new();
    for key in [90, 91] {
        bytes.extend(entry(&SHORTCUT_NAME_CLASS_ID, key));
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(0_u32.to_le_bytes()); // 空 BSTR。
    }
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::Shortcut(body)) = slot else {
        panic!("应读取 ShortcutName");
    };
    assert!(
        matches!(body.as_ref(), BookmarkNameEntry10_1::ShortcutName { target, .. }
        if matches!(target.as_ref(), BookmarkNameEntry10_1::ShortcutName { .. }))
    );
    assert_eq!(refs.registered_class(90), Some(SHORTCUT_NAME_CLASS_ID));
    assert_eq!(refs.registered_class(91), Some(SHORTCUT_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_stops_at_builtin_names_without_loadable_bodies() {
    // GdbCore 的 UnknownDatasetName 无 IPersistStream，RasterSDE8x 的
    // SdeRasterTableName::Load 直接返回 E_FAIL。
    let classes = [
        [
            0xb1, 0x3d, 0x78, 0x06, 0xee, 0xe5, 0xd1, 0x11, 0xb0, 0xa2, 0, 0, 0xf8, 0x78, 0x08,
            0x2e,
        ],
        [
            0xc0, 0xc1, 0x2a, 0x94, 0xc4, 0xfe, 0xd3, 0x11, 0x8d, 0x6f, 0, 0xc0, 0x4f, 0x5b, 0x87,
            0xb2,
        ],
    ];
    for class_id in classes {
        let mut bytes = entry(&class_id, 90);
        bytes.extend(str_bytes("格网编号"));
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let mut stop = None;
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
        assert_eq!(
            slot,
            DatasetNameMoreSlot10_1::Unsupported { class_id, key: 90 }
        );
        assert_eq!(
            stop,
            Some(DatasetNameMoreStop10_1::SlotUnsupported { class_id, key: 90 })
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}
#[test]
fn overlay_locator_workspace_reads_versioned_child_and_following_field() {
    for version in [1_i16, 2] {
        let mut bytes = entry(&LOCATOR_WORKSPACE_NAME_CLASS_ID, 90).to_vec();
        bytes.extend(version.to_le_bytes());
        bytes.extend(str_bytes("locator"));
        bytes.extend(str_bytes(""));
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));
        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        let mut reader = Reader::new(&bytes);
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::LocatorWorkspace(body)) = slot
        else {
            panic!("应读取 LocatorWorkspaceName");
        };
        assert!(matches!(body.as_ref(),
            BookmarkNameEntry10_1::LocatorWorkspaceName { version: got, strings, source }
                if *got == version && strings[0] == "locator"
                    && matches!(source.as_ref(), BookmarkNameEntry10_1::Null)));
        assert_eq!(
            refs.registered_class(90),
            Some(LOCATOR_WORKSPACE_NAME_CLASS_ID)
        );
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_schematic_workspace_name_reads_nested_workspace() {
    let mut bytes = entry(&SCHEMATIC_WORKSPACE_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_i16.to_le_bytes());
    for _ in 0..3 {
        bytes.extend(str_bytes(""));
    }
    bytes.extend(entry(&WORKSPACE_NAME_CLASS_ID, 91));
    bytes.extend(workspace_body());
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
    assert!(
        matches!(slot, DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicDataset(body))
        if matches!(&body.workspace, WorkspaceNameSlot10_1::WorkspaceName(workspace) if workspace.key == 91))
    );
    assert!(stop.is_none());
    assert_eq!(
        refs.registered_class(90),
        Some(SCHEMATIC_WORKSPACE_NAME_CLASS_ID)
    );
    assert_eq!(refs.registered_class(91), Some(WORKSPACE_NAME_CLASS_ID));
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_schematic_names_read_nested_name_and_following_field() {
    for (class_id, child_class, strings) in [
        (
            SCHEMATIC_DIAGRAM_NAME_CLASS_ID,
            SCHEMATIC_DIAGRAM_CLASS_NAME_CLASS_ID,
            3,
        ),
        (
            SCHEMATIC_FOLDER_NAME_CLASS_ID,
            SCHEMATIC_DATASET_NAME_CLASS_ID,
            4,
        ),
    ] {
        let mut bytes = entry(&class_id, 90).to_vec();
        bytes.extend(1_i16.to_le_bytes());
        for _ in 0..strings {
            bytes.extend(str_bytes(""));
        }
        bytes.extend(entry(&child_class, 91));
        bytes.extend(1_i16.to_le_bytes());
        for _ in 0..3 {
            bytes.extend(str_bytes(""));
        }
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));
        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        let mut reader = Reader::new(&bytes);
        let mut stop = None;
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap();
        match slot {
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicDiagram(body)) => {
                assert_eq!(class_id, SCHEMATIC_DIAGRAM_NAME_CLASS_ID);
                assert!(matches!(
                    body.diagram_class,
                    DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicClass(_))
                ));
            }
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicFolder(body)) => {
                assert_eq!(class_id, SCHEMATIC_FOLDER_NAME_CLASS_ID);
                assert!(matches!(
                    body.dataset,
                    DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::SchematicDataset(_))
                ));
            }
            _ => panic!("应读取示意图名称"),
        }
        assert!(stop.is_none());
        assert_eq!(refs.registered_class(90), Some(class_id));
        assert_eq!(refs.registered_class(91), Some(child_class));
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_representation_name_preserves_following_string() {
    let mut bytes = entry(&REPRESENTATION_CLASS_NAME_CLASS_ID, 90).to_vec();
    bytes.extend((-1_i16).to_le_bytes());
    for text in ["representation", "", ""] {
        bytes.extend(str_bytes(text));
    }
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    assert!(
        matches!(slot, DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RepresentationClass(name))
        if name.version == -1 && name.strings[0] == "representation")
    );
    assert_eq!(
        refs.registered_class(90),
        Some(REPRESENTATION_CLASS_NAME_CLASS_ID)
    );
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_surface_names_preserve_following_string() {
    for class_id in [
        TIN_NAME_CLASS_ID,
        TERRAIN_NAME_CLASS_ID,
        LAS_DATASET_NAME_CLASS_ID,
    ] {
        let mut bytes = entry(&class_id, 90).to_vec();
        bytes.extend(1_i16.to_le_bytes());
        for value in ["surface", "", ""] {
            bytes.extend(str_bytes(value));
        }
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.extend(str_bytes("格网编号"));
        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        let mut reader = Reader::new(&bytes);
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        match slot {
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::Tin(name)) => {
                assert_eq!(class_id, TIN_NAME_CLASS_ID);
                assert_eq!(name.strings[0], "surface");
            }
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::Terrain(name)) => {
                assert_eq!(class_id, TERRAIN_NAME_CLASS_ID);
                assert_eq!(name.strings[0], "surface");
            }
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::LasDataset(name)) => {
                assert_eq!(class_id, LAS_DATASET_NAME_CLASS_ID);
                assert_eq!(name.strings[0], "surface");
            }
            _ => panic!("地表名称类型错误"),
        }
        assert_eq!(refs.registered_class(90), Some(class_id));
        assert_eq!(reader.position(), end);
        assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
    }
}

#[test]
fn overlay_network_dataset_name_preserves_following_string() {
    let mut bytes = entry(&NETWORK_DATASET_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(str_bytes("network"));
    bytes.extend(str_bytes(""));
    bytes.extend([0; 32]);
    let end = bytes.len();
    bytes.extend(str_bytes("格网编号"));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    assert!(
        matches!(slot, DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::NetworkDataset(name))
        if name.name == "network")
    );
    assert_eq!(
        refs.registered_class(90),
        Some(NETWORK_DATASET_NAME_CLASS_ID)
    );
    assert_eq!(reader.position(), end);
    assert_eq!(read_string_10_1(&mut reader, 256).unwrap(), "格网编号");
}

#[test]
fn overlay_image_server_reference_reads_inline_and_back_reference() {
    let mut bytes = entry(&IMAGE_SERVER_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(str_bytes("server"));
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(entry(&TABLE_NAME_CLASS_ID, 90));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot else {
        panic!("应读取 ImageServerName");
    };
    assert!(
        matches!(body.as_ref(), RasterDatasetNameEntryBody10_1::ImageServerReference(name)
        if name.text == "server" && name.properties == ObjectEntry10_1::Null)
    );
    assert_eq!(reader.position(), end);
    assert!(matches!(
        read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap(),
        DatasetNameMoreSlot10_1::BackReference {
            class_id: IMAGE_SERVER_NAME_CLASS_ID,
            key: 90
        }
    ));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn overlay_image_service_names_share_the_reference_table() {
    let mut bytes = entry(&IS_RASTER_DATASET_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_i16.to_le_bytes());
    for _ in 0..6 {
        bytes.extend(str_bytes(""));
    }
    bytes.extend([0; 4 + 16]);
    bytes.extend(entry(&AIS_IMAGE_SERVICE_NAME_CLASS_ID, 91));
    bytes.extend(1_i32.to_le_bytes());
    for value in ["service", "", ""] {
        bytes.extend(str_bytes(value));
    }
    let end = bytes.len();
    bytes.extend(entry(&TABLE_NAME_CLASS_ID, 91));

    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot else {
        panic!("应读取影像服务栅格名称");
    };
    assert!(
        matches!(body.as_ref(), RasterDatasetNameEntryBody10_1::ImageService(name)
        if matches!(name.name.body.as_ref(), Some(RasterDatasetNameEntryBody10_1::AisImageService(inner))
            if inner.strings[0] == "service"))
    );
    assert_eq!(reader.position(), end);
    assert!(matches!(
        read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap(),
        DatasetNameMoreSlot10_1::BackReference {
            class_id: AIS_IMAGE_SERVICE_NAME_CLASS_ID,
            key: 91
        }
    ));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn overlay_netcdf_raster_name_consumes_both_version_layouts() {
    for version in [1_i32, 2] {
        let mut bytes = entry(&NETCDF_RASTER_DATASET_NAME_CLASS_ID, 90).to_vec();
        bytes.extend(version.to_le_bytes());
        for value in ["grid.nc", "", "", "", "temperature", "", "", ""] {
            bytes.extend(str_bytes(value));
        }
        if version == 1 {
            bytes.extend(str_bytes("legacy"));
            bytes.extend([0; 16]);
        }
        bytes.extend([0; 48]);
        let end = bytes.len();
        bytes.extend(entry(&TABLE_NAME_CLASS_ID, 90));
        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        let mut reader = Reader::new(&bytes);
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot
        else {
            panic!("应读取 NetCDF 栅格名称");
        };
        assert!(matches!(body.as_ref(),
            RasterDatasetNameEntryBody10_1::NetCdf(name) if name.version == version
                && name.strings[4] == "temperature" && name.legacy.is_some() == (version == 1)));
        assert_eq!(reader.position(), end);
        assert!(matches!(
            read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap(),
            DatasetNameMoreSlot10_1::BackReference {
                class_id: NETCDF_RASTER_DATASET_NAME_CLASS_ID,
                key: 90
            }
        ));
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn overlay_ogc_names_keep_object_boundaries() {
    for class_id in [
        WCS_COVERAGE_NAME_CLASS_ID,
        WCS_CONNECTION_NAME_CLASS_ID,
        WMS_CONNECTION_NAME_CLASS_ID,
        WMTS_CONNECTION_NAME_CLASS_ID,
    ] {
        let mut bytes = entry(&class_id, 90).to_vec();
        bytes.extend(1_i16.to_le_bytes());
        if class_id == WCS_COVERAGE_NAME_CLASS_ID {
            bytes.extend(0_u32.to_le_bytes()); // 空 BSTR 覆盖标识。
        }
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.push(0xa5);
        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
        let mut reader = Reader::new(&bytes);
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        assert!(matches!(
            slot,
            DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(_))
        ));
        assert_eq!(refs.registered_class(90), Some(class_id));
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn overlay_raster_collection_reads_mosaic_child() {
    let mut bytes = entry(&RASTER_BAND_COLLECTION_NAME_CLASS_ID, 90).to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(str_bytes("collection"));
    bytes.extend(entry(&MOSAIC_DATASET_NAME_CLASS_ID, 91));
    bytes.extend(4_i16.to_le_bytes());
    bytes.extend(str_bytes("mosaic"));
    bytes.extend(str_bytes(""));
    bytes.extend([0; 16 + 2 + 4 + 16]);
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.push(0xa5);
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    let mut reader = Reader::new(&bytes);
    let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
    let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot else {
        panic!("应读取波段集合名称");
    };
    let RasterDatasetNameEntryBody10_1::BandCollection(collection) = body.as_ref() else {
        panic!("栅格名称类型错误");
    };
    assert!(
        matches!(collection.name.body.as_ref(), Some(RasterDatasetNameEntryBody10_1::Mosaic(name)) if name.version == 4)
    );
    assert_eq!(
        refs.registered_class(91),
        Some(MOSAIC_DATASET_NAME_CLASS_ID)
    );
    assert_eq!(reader.position(), end);
}

#[test]
fn overlay_raster_name_reads_dataset_and_legacy_delegate() {
    for class_id in [
        RASTER_DATASET_NAME_CLASS_ID,
        RASTER_DATASET_NAME83_CLASS_ID,
        ACCESS_RASTER_DATASET_NAME_CLASS_ID,
        SDE_RASTER_DATASET_NAME_CLASS_ID,
    ] {
        let mut bytes = entry(&class_id, 91).to_vec();
        bytes.extend(2_i32.to_le_bytes());
        for value in ["raster", "", "", ""] {
            bytes.extend(str_bytes(value));
        }
        bytes.extend([0; 16]);
        let end = bytes.len();
        bytes.extend([0xa5; 4]);
        let mut refs = RefTable10_1::new();
        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
            assert_eq!(reader.position(), 0);
            assert!(!refs.contains(91));
        }
        let mut reader = Reader::new(&bytes);
        let slot = read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).unwrap();
        let DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::RasterDataset(body)) = slot
        else {
            panic!("应读取栅格数据集名称");
        };
        match body.as_ref() {
            RasterDatasetNameEntryBody10_1::Dataset(_) => {
                assert_eq!(class_id, RASTER_DATASET_NAME_CLASS_ID)
            }
            RasterDatasetNameEntryBody10_1::Dataset83 { records: None, .. } => {
                assert_eq!(class_id, RASTER_DATASET_NAME83_CLASS_ID)
            }
            RasterDatasetNameEntryBody10_1::Database(name) => {
                assert!(matches!(
                    class_id,
                    ACCESS_RASTER_DATASET_NAME_CLASS_ID | SDE_RASTER_DATASET_NAME_CLASS_ID
                ));
                assert_eq!(name.class_id, class_id);
                assert!(name.records.is_none());
            }
            _ => panic!("栅格名称类型错误"),
        }
        assert_eq!(refs.registered_class(91), Some(class_id));
        assert_eq!(reader.position(), end);
    }
}

#[test]
fn overlay_workspace_name_reads_inline_body_and_reference() {
    let mut bytes = entry(&WORKSPACE_NAME_CLASS_ID, 91).to_vec();
    bytes.extend(workspace_body());
    let end = bytes.len();
    bytes.extend(entry(&TABLE_NAME_CLASS_ID, 91));
    let mut refs = RefTable10_1::new();
    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        assert!(read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut None).is_err());
        assert_eq!(reader.position(), 0);
        assert!(!refs.contains(91));
    }
    let mut reader = Reader::new(&bytes);
    let mut stop = None;
    assert!(matches!(
        read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap(),
        DatasetNameMoreSlot10_1::Body(DatasetNameMoreBody10_1::Workspace(body)) if body.key == 91
    ));
    assert_eq!(reader.position(), end);
    assert!(matches!(
        read_overlay_name_slot_10_1(&mut reader, 256, &mut refs, &mut stop).unwrap(),
        DatasetNameMoreSlot10_1::BackReference {
            class_id: WORKSPACE_NAME_CLASS_ID,
            key: 91
        }
    ));
    assert!(stop.is_none());
    assert_eq!(reader.remaining(), 0);
}
