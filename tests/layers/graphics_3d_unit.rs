//! 三维图形容器单元测试，由 `graphics_3d.rs` 引入以检查内部对象登记表。

use super::*;
use crate::layers::fdo_legacy::FDO_GRAPHICS_SUBLAYER_CLASS_ID;
use crate::maps::group_element::GroupChild10_1;
use crate::maps::layer_masking::{
    DUMMY_GRADUATED_MARKER_LAYER_CLASS_ID, DUMMY_LAYER_CLASS_ID, GRAPHICS_SUB_LAYER_CLASS_ID,
};
use crate::maps::map_object::MAP_CLASS_ID;

fn globe_association_fixture(class: [u8; 16], version: u16) -> (Vec<u8>, usize, usize) {
    let globe = class == GLOBE_GRAPHICS_LAYER_CLASS_ID;
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend([2, 0, 0, 0, 0, 0]);
    bytes.resize(bytes.len() + if globe { 4 } else { 8 }, 0);
    bytes.extend(GLOBE_LAYER_CLASS_ID);
    bytes.extend(41_u32.to_le_bytes());
    let version_offset = bytes.len();
    bytes.extend(version.to_le_bytes());
    bytes.extend([4, 0, 0, 0, b'G', 0, 0, 0]);
    bytes.extend((-1_i16).to_le_bytes());
    bytes.extend(1.25_f64.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(3_i16.to_le_bytes());
    bytes.extend(4_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(3_u64.to_le_bytes());
    bytes.extend([0xe1; 16]);
    bytes.extend([1, 2, 3]);
    if version >= 2 {
        bytes.extend([4, 0, 0, 0, b'V', 0, 0, 0]);
        bytes.extend(5.25_f64.to_le_bytes());
        bytes.extend(6.5_f64.to_le_bytes());
    }
    let envelope_offset = bytes.len();
    if version >= 3 {
        bytes.extend(ENVELOPE_CLASS_ID);
        bytes.extend(42_u32.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        for coord in [1.0_f64, 2.0, 3.0, 4.0] {
            bytes.extend(coord.to_le_bytes());
        }
        bytes.extend(ENVELOPE_CLASS_ID);
        bytes.extend(42_u32.to_le_bytes());
    } else {
        bytes.extend([0; 16]);
    }
    bytes.extend(0_i32.to_le_bytes());
    if globe {
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend(7_i16.to_le_bytes());
        bytes.extend(8_i16.to_le_bytes());
    }
    (bytes, version_offset, envelope_offset)
}

#[test]
fn graphics_3d_reads_associated_globe_layer_versions_and_following_fields() {
    for class in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        for version in 1..=3 {
            let (mut bytes, _, _) = globe_association_fixture(class, version);
            let end = bytes.len();
            bytes.push(0xa5);
            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(&bytes);
            let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            assert_eq!(refs.registered_class(41), Some(GLOBE_LAYER_CLASS_ID));
            assert!(layer.associated_layer_body.is_none());
            let body = layer.associated_globe_layer.unwrap();
            assert_eq!(body.version, version);
            assert_eq!(body.name, "G");
            assert_eq!(body.shorts, [-1, 3, 4]);
            assert_eq!(body.doubles, [1.25, 2.5]);
            assert_eq!(
                body.extensions[0].unknown_body.as_deref(),
                Some([1, 2, 3].as_slice())
            );
            assert_eq!(
                body.fields_v2,
                (version >= 2).then(|| ("V".into(), [5.25, 6.5]))
            );
            if version == 3 {
                let envelope = body.envelope_v3.unwrap().body.unwrap();
                assert_eq!(envelope.coords, [1.0, 2.0, 3.0, 4.0]);
                assert_eq!(refs.registered_class(42), Some(ENVELOPE_CLASS_ID));
                assert_eq!(
                    layer.envelope.entry,
                    ObjectEntry10_1::BackReference {
                        class_id: ENVELOPE_CLASS_ID,
                        key: 42
                    }
                );
            } else {
                assert!(body.envelope_v3.is_none());
            }
            if class == GLOBE_GRAPHICS_LAYER_CLASS_ID {
                assert!(matches!(
                    layer.tail,
                    Graphics3dTail10_1::Globe { shorts: [7, 8], .. }
                ));
            }
            assert_eq!(reader.position(), end);
            assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

            let (mut reference, version_offset, envelope_offset) =
                globe_association_fixture(class, 1);
            reference.drain(version_offset..envelope_offset);
            reference[version_offset - 20..version_offset - 4].copy_from_slice(&MAP_CLASS_ID);
            let mut reader = Reader::new(&reference);
            let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            assert_eq!(
                layer.associated_layer,
                ObjectEntry10_1::BackReference {
                    class_id: GLOBE_LAYER_CLASS_ID,
                    key: 41
                }
            );
            assert!(layer.associated_globe_layer.is_none());
            assert_eq!(reader.remaining(), 0);
        }
    }
}

#[test]
fn graphics_3d_rejects_incomplete_or_invalid_associated_globe_layer() {
    for class in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        let (bytes, version_offset, envelope_offset) = globe_association_fixture(class, 3);
        let mut refs = RefTable10_1::new();
        refs.register(9);
        let before = refs.clone();
        for end in version_offset..bytes.len() {
            let mut reader = Reader::new(&bytes[..end]);
            assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0, "截断位置 {end}");
            assert_eq!(refs, before);
        }
        for invalid in [0_u16, 4, u16::MAX] {
            let mut bytes = bytes.clone();
            bytes[version_offset..version_offset + 2].copy_from_slice(&invalid.to_le_bytes());
            let mut reader = Reader::new(&bytes);
            let error =
                read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::InvalidData);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
        let mut bytes = bytes;
        bytes[envelope_offset..envelope_offset + 16].copy_from_slice(&GLOBE_LAYER_CLASS_ID);
        let mut reader = Reader::new(&bytes);
        let error = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, before);
    }
}

#[test]
fn graphics_3d_reads_associated_wms_layer_v5_before_parent_fields() {
    use crate::maps::layer_masking::WMS_LAYER_CLASS_ID;

    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        let empty = [2, 0, 0, 0, 0, 0];
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(empty);
        bytes.resize(bytes.len() + short_bytes, 0);
        bytes.extend(WMS_LAYER_CLASS_ID);
        bytes.extend(41_u32.to_le_bytes());
        bytes.extend(5_i16.to_le_bytes());
        bytes.extend(empty.repeat(2));
        bytes.extend([0; 6]);
        bytes.extend(empty);
        bytes.extend(7_i16.to_le_bytes());
        bytes.extend(empty);
        bytes.extend(8_i16.to_le_bytes());
        bytes.extend(9_f64.to_le_bytes());
        bytes.extend(10_i32.to_le_bytes());
        let layer_end = bytes.len();
        bytes.resize(layer_end + 20 + tail_bytes, 0);
        let end = bytes.len();
        bytes.push(0xa5);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
        let Some(LayerBodyPrefix10_1::WmsLayer(wms)) = layer.associated_layer_body.as_deref()
        else {
            panic!("应读取关联 WMSLayer");
        };
        assert_eq!(wms.version, 5);
        assert_eq!(wms.short_v3, Some(7));
        assert_eq!(wms.tail_v5, Some((8, 9.0, 10)));
        assert_eq!(refs.registered_class(41), Some(WMS_LAYER_CLASS_ID));
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes[..layer_end - 1]);
        assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn graphics_3d_associated_references_check_registered_class() {
    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for registered in [
            GRAPHICS_LAYER_3D_CLASS_ID,
            DUMMY_LAYER_CLASS_ID,
            DUMMY_GRADUATED_MARKER_LAYER_CLASS_ID,
            GRAPHICS_SUB_LAYER_CLASS_ID,
            FDO_GRAPHICS_SUBLAYER_CLASS_ID,
            MAP_CLASS_ID,
        ] {
            let mut prior = registered.to_vec();
            prior.extend(1_u32.to_le_bytes());
            let mut refs = RefTable10_1::new();
            read_object_entry_10_1(&mut Reader::new(&prior), &mut refs).unwrap();
            let before = refs.clone();
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.resize(bytes.len() + short_bytes, 0);
            bytes.extend(MAP_CLASS_ID);
            bytes.extend(1_u32.to_le_bytes());
            bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);
            let end = bytes.len();
            bytes.extend([0xa5; 16]);
            let mut reader = Reader::new(&bytes);
            let result = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs);
            if registered != MAP_CLASS_ID {
                let layer = result.unwrap();
                assert_eq!(
                    layer.associated_layer,
                    ObjectEntry10_1::BackReference {
                        class_id: registered,
                        key: 1
                    }
                );
                assert!(layer.associated_layer_body.is_none());
                assert_eq!(reader.position(), end);
            } else {
                assert_eq!(result.unwrap_err().kind(), ErrorKind::Unsupported);
                assert_eq!(reader.position(), 0);
            }
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn graphics_3d_resolves_globe_server_sub_layer_only_as_a_reference() {
    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for (registered, header_class, expected) in [
            (Some(GLOBE_SERVER_SUB_LAYER_CLASS_ID), MAP_CLASS_ID, true),
            (None, GLOBE_SERVER_SUB_LAYER_CLASS_ID, true),
            (Some(MAP_CLASS_ID), GLOBE_SERVER_SUB_LAYER_CLASS_ID, false),
        ] {
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.resize(bytes.len() + short_bytes, 0);
            bytes.extend(header_class);
            bytes.extend(41_u32.to_le_bytes());
            bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);
            let end = bytes.len();
            bytes.push(0xa5);

            let mut refs = RefTable10_1::new();
            if let Some(registered) = registered {
                refs.register_new_class(41, registered);
            } else {
                refs.register(41);
            }
            let before = refs.clone();
            let mut reader = Reader::new(&bytes);
            let result = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs);
            if expected {
                let parsed = result.unwrap();
                assert_eq!(
                    parsed.associated_layer,
                    ObjectEntry10_1::BackReference {
                        class_id: GLOBE_SERVER_SUB_LAYER_CLASS_ID,
                        key: 41,
                    }
                );
                assert!(parsed.associated_layer_body.is_none());
                assert_eq!(reader.position(), end);
                assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
            } else {
                assert_eq!(result.unwrap_err().kind(), ErrorKind::Unsupported);
                assert_eq!(reader.position(), 0);
            }
            assert_eq!(refs, before);

            let mut reader = Reader::new(&bytes[..end - 1]);
            assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }

        // 新键后若缺少 GlobeServerSubLayer 对象体，应按截断/无效数据报错并回滚。
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.resize(bytes.len() + short_bytes, 0);
        bytes.extend(GLOBE_SERVER_SUB_LAYER_CLASS_ID);
        bytes.extend(41_u32.to_le_bytes());
        bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let error = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
        assert!(matches!(
            error.kind(),
            ErrorKind::InvalidData | ErrorKind::UnexpectedEof
        ));
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn graphics_3d_rejects_map_key_with_layer_header() {
    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        let mut refs = RefTable10_1::new();
        refs.register(1);
        refs.mark_map(1);
        assert_eq!(refs.registered_class(1), None);
        let before = refs.clone();
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.resize(bytes.len() + short_bytes, 0);
        bytes.extend(GRAPHICS_LAYER_3D_CLASS_ID);
        bytes.extend(1_u32.to_le_bytes());
        bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);

        let mut reader = Reader::new(&bytes);
        let error = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Unsupported);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, before);
    }
}

#[test]
fn graphics_3d_reads_wms_map_layer_with_connection_and_versioned_tail() {
    use crate::layers::cache_tile_reader::INTERNET_TILED_LAYER_CLASS_ID;
    use crate::layers::wcs_name::WMS_CONNECTION_NAME_CLASS_ID;
    use crate::maps::layer_masking::WMS_MAP_LAYER_CLASS_ID;

    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        let empty = [2, 0, 0, 0, 0, 0];
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(empty);
        bytes.resize(bytes.len() + short_bytes, 0);
        bytes.extend(WMS_MAP_LAYER_CLASS_ID);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(6_i16.to_le_bytes());
        bytes.extend(WMS_CONNECTION_NAME_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(empty);
        bytes.extend([0; 8 + 16 + 8 + 8 + 4 + 2]);
        bytes.extend(empty);
        bytes.extend([0; 32 + 4]);
        let tile_offset = bytes.len();
        bytes.extend([0; 16]);
        bytes.extend(7_i32.to_le_bytes());
        bytes.extend(8_i16.to_le_bytes());
        bytes.extend(9.0_f64.to_le_bytes());
        bytes.extend(10_i32.to_le_bytes());
        bytes.extend(11.0_f64.to_le_bytes());
        bytes.extend(12_i32.to_le_bytes());
        let map_end = bytes.len();
        bytes.resize(map_end + 20 + tail_bytes, 0);
        let end = bytes.len();
        bytes.push(0xa5);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let parsed = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
        let Some(LayerBodyPrefix10_1::WmsMapLayer(layer)) = parsed.associated_layer_body.as_deref()
        else {
            panic!("应读取 WMSMapLayer");
        };
        assert_eq!(layer.connection.as_ref().unwrap().version, 1);
        assert_eq!(layer.integer_v4, Some(7));
        assert_eq!(layer.tail_v5, Some((8, 9.0, 10)));
        assert_eq!(layer.tail_v6, Some((11.0, 12)));
        assert!(refs.contains(1) && refs.contains(2));
        assert_eq!(reader.position(), end);

        let mut header = INTERNET_TILED_LAYER_CLASS_ID.to_vec();
        header.extend(3_u32.to_le_bytes());
        let mut new_tile = header.clone();
        new_tile.extend(1_i16.to_le_bytes());
        new_tile.extend(empty.repeat(2));
        new_tile.extend([0; 6 + 16 + 8 + 16 + 2 + 4 + 4 + 16 + 8 + 16 + 4 + 16]);
        for (is_new, slot) in [(true, new_tile), (false, header.clone())] {
            let mut variant = bytes.clone();
            let variant_end = end + slot.len() - 16;
            variant.splice(tile_offset..tile_offset + 16, slot);
            let mut refs = RefTable10_1::new();
            if !is_new {
                read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
            }
            let mut reader = Reader::new(&variant);
            let parsed = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            let Some(LayerBodyPrefix10_1::WmsMapLayer(layer)) =
                parsed.associated_layer_body.as_deref()
            else {
                panic!("应读取 WMSMapLayer");
            };
            let (entry, body) = layer.tile_layer.as_ref().unwrap();
            if is_new {
                assert!(matches!(entry, ObjectEntry10_1::NewObject { key: 3, .. }));
                assert!(matches!(body, Some(LayerBodyPrefix10_1::TiledLayer(_))));
            } else {
                assert!(matches!(
                    entry,
                    ObjectEntry10_1::BackReference { key: 3, .. }
                ));
                assert!(body.is_none());
            }
            assert!(refs.contains(3));
            assert_eq!(layer.integer_v4, Some(7));
            assert_eq!(layer.tail_v6, Some((11.0, 12)));
            assert_eq!(reader.position(), variant_end);
        }

        let mut reader = Reader::new(&bytes[..map_end - 1]);
        let mut refs = RefTable10_1::new();
        assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn graphics_3d_reads_wms_group_with_child_and_reference() {
    use crate::maps::layer_masking::{WMS_GROUP_LAYER_CLASS_ID, WMS_LAYER_CLASS_ID};

    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        let empty = [2, 0, 0, 0, 0, 0];
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(empty);
        bytes.resize(bytes.len() + short_bytes, 0);
        bytes.extend(WMS_GROUP_LAYER_CLASS_ID);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(empty);
        bytes.extend([0; 6 + 16]);
        bytes.extend(2_i32.to_le_bytes());
        bytes.extend(WMS_LAYER_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(empty);
        bytes.extend(empty);
        bytes.extend([0; 6]);
        bytes.extend(WMS_LAYER_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend([0; 2 + 16 + 8]);
        bytes.extend(empty);
        bytes.extend([0; 16]);
        let group_end = bytes.len();
        bytes.resize(group_end + 20 + tail_bytes, 0);
        let end = bytes.len();
        bytes.push(0xa5);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let parsed = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
        let Some(LayerBodyPrefix10_1::WmsGroupLayer(group)) =
            parsed.associated_layer_body.as_deref()
        else {
            panic!("应读取 WMSGroupLayer");
        };
        assert!(matches!(
            group.children[0].1.as_ref(),
            Some(LayerBodyPrefix10_1::WmsLayer(_))
        ));
        assert!(matches!(
            group.children[1].0,
            ObjectEntry10_1::BackReference { key: 2, .. }
        ));
        assert!(refs.contains(1) && refs.contains(2));
        assert_eq!(reader.position(), end);

        let mut reader = Reader::new(&bytes[..group_end - 1]);
        let mut refs = RefTable10_1::new();
        assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn graphics_3d_reads_versioned_wms_layer_and_following_fields() {
    use crate::maps::layer_masking::WMS_LAYER_CLASS_ID;

    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for version in 1_i16..=5 {
            let empty = [2, 0, 0, 0, 0, 0];
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(empty);
            bytes.resize(bytes.len() + short_bytes, 0);
            bytes.extend(WMS_LAYER_CLASS_ID);
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend([4, 0, 0, 0, b'W', 0, 0, 0]);
            bytes.extend(empty);
            bytes.extend([0; 6]);
            if version >= 2 {
                bytes.extend(empty);
            }
            if version >= 3 {
                bytes.extend([0; 2]);
            }
            if version >= 4 {
                bytes.extend(empty);
            }
            if version >= 5 {
                bytes.extend(2_i16.to_le_bytes());
                bytes.extend(1.5_f64.to_le_bytes());
                bytes.extend(7_i32.to_le_bytes());
            }
            let layer_end = bytes.len();
            bytes.resize(layer_end + 20 + tail_bytes, 0);
            let end = bytes.len();
            bytes.push(0xa5);

            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(&bytes);
            let parsed = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            let Some(LayerBodyPrefix10_1::WmsLayer(layer)) =
                parsed.associated_layer_body.as_deref()
            else {
                panic!("应读取 WMSLayer");
            };
            assert_eq!(layer.name, "W");
            assert_eq!(layer.tail_v5, (version == 5).then_some((2, 1.5, 7)));
            assert!(refs.contains(1));
            assert_eq!(reader.position(), end);

            let mut reader = Reader::new(&bytes[..layer_end - 1]);
            let mut refs = RefTable10_1::new();
            assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn graphics_3d_reads_topology_layer_versions_and_successors() {
    use crate::maps::layer_masking::TOPOLOGY_LAYER_CLASS_ID;

    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for version in [-1_i16, 0, 1, 2, 3, 4, 5] {
            let empty_string = [2, 0, 0, 0, 0, 0];
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(empty_string);
            bytes.resize(bytes.len() + short_bytes, 0);
            bytes.extend(TOPOLOGY_LAYER_CLASS_ID);
            bytes.extend(41_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend(empty_string);
            bytes.extend([0; 6 + 16 + 16]);
            let mut renderer_ref_class_at = None;
            if version != 1 {
                use crate::layers::feature_layer_tail::SIMPLE_RENDERER_CLASS_ID;
                use crate::objects::display_symbol::{
                    SIMPLE_FILL_SYMBOL_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID,
                    SIMPLE_MARKER_SYMBOL_CLASS_ID,
                };

                for (key, symbol, body_len) in [
                    (42_u32, SIMPLE_FILL_SYMBOL_CLASS_ID, 44),
                    (46, SIMPLE_LINE_SYMBOL_CLASS_ID, 36),
                    (48, SIMPLE_MARKER_SYMBOL_CLASS_ID, 85),
                    (44, SIMPLE_FILL_SYMBOL_CLASS_ID, 44),
                ] {
                    if key == 44 {
                        renderer_ref_class_at = Some(bytes.len());
                        bytes.extend(MAP_CLASS_ID);
                        bytes.extend(42_u32.to_le_bytes());
                        bytes.extend([0; 2 * 16]);
                    }
                    bytes.extend(SIMPLE_RENDERER_CLASS_ID);
                    bytes.extend(key.to_le_bytes());
                    bytes.extend(1_u16.to_le_bytes());
                    bytes.extend(symbol);
                    bytes.extend((key + 1).to_le_bytes());
                    bytes.extend(1_u16.to_le_bytes());
                    bytes.resize(bytes.len() + body_len, 0);
                    bytes.extend([0; 16 + 16 + 2]);
                    bytes.extend(empty_string);
                    bytes.extend([0; 4]);
                    bytes.extend(empty_string);
                }
            }
            if !matches!(version, 1 | 2) {
                bytes.extend([0; 16]);
            }
            if !matches!(version, 1..=3) {
                bytes.extend(9_i16.to_le_bytes());
            }
            if !matches!(version, 1..=4) {
                bytes.extend([0; 4]);
                bytes.extend(1_i32.to_le_bytes());
                bytes.extend(123_u32.to_le_bytes());
                bytes.extend((-4_i16).to_le_bytes());
            }
            bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);
            let end = bytes.len();
            bytes.extend([0xa5; 8]);

            let mut refs = RefTable10_1::new();
            for cut in 0..end {
                let mut reader = Reader::new(&bytes[..cut]);
                assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
                assert_eq!(reader.position(), 0);
                assert!(refs.is_empty());
            }
            let mut reader = Reader::new(&bytes);
            let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            let Some(LayerBodyPrefix10_1::TopologyLayer(body)) =
                layer.associated_layer_body.as_deref()
            else {
                panic!("应读取 TopologyLayer");
            };
            if version != 1 {
                use crate::layers::feature_layer::RendererSlot10_1;
                use crate::objects::display_symbol::{
                    SIMPLE_FILL_SYMBOL_CLASS_ID, SIMPLE_LINE_SYMBOL_CLASS_ID,
                    SIMPLE_MARKER_SYMBOL_CLASS_ID,
                };
                for (index, key, symbol) in [
                    (0, 42, SIMPLE_FILL_SYMBOL_CLASS_ID),
                    (1, 46, SIMPLE_LINE_SYMBOL_CLASS_ID),
                    (2, 48, SIMPLE_MARKER_SYMBOL_CLASS_ID),
                    (6, 44, SIMPLE_FILL_SYMBOL_CLASS_ID),
                ] {
                    assert!(
                        matches!(&body.renderers[index], RendererSlot10_1::SimpleRenderer(renderer) if renderer.key == key && renderer.stop.is_none())
                    );
                    assert_eq!(refs.registered_class(key + 1), Some(symbol));
                }
            }
            if let Some(offset) = renderer_ref_class_at {
                use crate::layers::feature_layer::RendererSlot10_1;
                use crate::layers::feature_layer_tail::SIMPLE_RENDERER_CLASS_ID;

                assert_eq!(
                    body.renderers[3],
                    RendererSlot10_1::BackReference {
                        class_id: SIMPLE_RENDERER_CLASS_ID,
                        key: 42,
                    }
                );
                let mut bytes = bytes.clone();
                bytes[offset..offset + 16].copy_from_slice(&SIMPLE_RENDERER_CLASS_ID);
                bytes[offset + 16..offset + 20].copy_from_slice(&41_u32.to_le_bytes());
                let mut reader = Reader::new(&bytes);
                let mut refs = RefTable10_1::new();
                let error =
                    read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
                assert_eq!(error.kind(), ErrorKind::Unsupported);
                assert_eq!(reader.position(), 0);
                assert!(refs.is_empty());
            }
            assert_eq!(body.version, version);
            assert_eq!(body.renderers.len(), if version != 1 { 7 } else { 0 });
            assert_eq!(
                body.legacy_object,
                (!matches!(version, 1 | 2)).then_some(ObjectEntry10_1::Null)
            );
            assert_eq!(body.raw_count, (!matches!(version, 1..=4)).then_some(1));
            if !matches!(version, 1..=4) {
                assert_eq!(body.tail_shorts, [9, 0, 0]);
                assert_eq!(body.rows, [(123, -4)]);
            }
            assert_eq!(refs.registered_class(41), Some(TOPOLOGY_LAYER_CLASS_ID));
            assert_eq!(reader.position(), end);
        }
    }
}

#[test]
fn graphics_3d_reads_dimension_layer_and_preserves_container_boundary() {
    use crate::maps::layer_masking::DIMENSION_LAYER_CLASS_ID;

    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for version in 1_i16..=4 {
            let empty_string = [2, 0, 0, 0, 0, 0];
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(empty_string);
            bytes.extend(vec![0; short_bytes]);
            bytes.extend(DIMENSION_LAYER_CLASS_ID);
            bytes.extend(41_u32.to_le_bytes());
            bytes.extend(version.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(empty_string.repeat(2));
            bytes.extend([0; 6 + 16 + 16 + 16]);
            bytes.extend(empty_string);
            bytes.extend([0; 16 + 2 + 4 + 16]);
            bytes.extend(empty_string.repeat(2));
            bytes.extend([0; 8 + 16 + 2 + 16 + 4 + 2]);
            if version == 2 {
                bytes.extend(empty_string);
                bytes.extend((-7_i16).to_le_bytes());
            }
            if version == 4 {
                bytes.extend((-11_i32).to_le_bytes());
            }
            bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);
            let end = bytes.len();
            bytes.extend([0xa5; 8]);

            let mut refs = RefTable10_1::new();
            for cut in 0..end {
                let mut reader = Reader::new(&bytes[..cut]);
                assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
                assert_eq!(reader.position(), 0);
                assert!(refs.is_empty());
            }
            let mut reader = Reader::new(&bytes);
            let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            let Some(LayerBodyPrefix10_1::DimensionLayer(body)) =
                layer.associated_layer_body.as_deref()
            else {
                panic!("应读取 DimensionLayer");
            };
            assert_eq!(body.version, version);
            assert_eq!(body.legacy, (version == 2).then(|| (String::new(), -7)));
            assert_eq!(body.tail_long, (version == 4).then_some(-11));
            assert_eq!(refs.registered_class(41), Some(DIMENSION_LAYER_CLASS_ID));
            assert_eq!(refs.len(), 1);
            assert_eq!(reader.position(), end);
        }
    }
}

#[test]
fn graphics_3d_rejects_new_layers_without_standalone_loading() {
    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for unsupported_layer in [
            DUMMY_LAYER_CLASS_ID,
            DUMMY_GRADUATED_MARKER_LAYER_CLASS_ID,
            GRAPHICS_SUB_LAYER_CLASS_ID,
            FDO_GRAPHICS_SUBLAYER_CLASS_ID,
        ] {
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.resize(bytes.len() + short_bytes, 0);
            bytes.extend(unsupported_layer);
            bytes.extend(1_u32.to_le_bytes());
            bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);

            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let error =
                read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
        }
    }
}

#[test]
fn graphics_3d_preserves_unknown_extensions_and_reads_successors() {
    for (class, version, short_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 5_u16, 8),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4_u16, 4),
    ] {
        let globe = class == GLOBE_GRAPHICS_LAYER_CLASS_ID;
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.resize(bytes.len() + short_bytes + 16 + 16 + 4, 0);
        if !globe {
            bytes.extend([0; 2 + 16]);
        }
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(3_u64.to_le_bytes());
        bytes.extend([0xe1; 16]);
        bytes.extend([1, 2, 3]);
        let extension_end = bytes.len();
        bytes.extend(42_u16.to_le_bytes());
        if globe {
            bytes.extend([0; 2 + 32]);
        }
        let end = bytes.len();
        bytes.extend([0xa5; 16]);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
        let extensions = match layer.tail {
            Graphics3dTail10_1::Globe {
                extensions,
                shorts: [42, 0],
                ..
            }
            | Graphics3dTail10_1::Scene {
                extensions: Some(extensions),
                version_5_short: Some(42),
                ..
            } => extensions,
            tail => panic!("尾段不匹配：{tail:?}"),
        };
        assert_eq!(extensions[0].class_id, [0xe1; 16]);
        assert_eq!(
            extensions[0].unknown_body.as_deref(),
            Some([1, 2, 3].as_slice())
        );
        assert_eq!(reader.position(), end);
        assert!(refs.is_empty());

        let mut reader = Reader::new(&bytes[..extension_end - 1]);
        assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn graphics_3d_element_references_check_registered_class() {
    use crate::objects::element_body::MARKER_ELEMENT_CLASS_ID;

    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend([2, 0, 0, 0, 0, 0]);
        bytes.resize(bytes.len() + short_bytes + 32, 0);
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(MARKER_ELEMENT_CLASS_ID);
        bytes.extend(2_u32.to_le_bytes());
        bytes.resize(bytes.len() + tail_bytes, 0);
        let end = bytes.len();
        bytes.push(0xa5);

        for registered in [Some(MARKER_ELEMENT_CLASS_ID), Some(MAP_CLASS_ID), None] {
            let mut refs = RefTable10_1::new();
            if let Some(class_id) = registered {
                let mut header = class_id.to_vec();
                header.extend(2_u32.to_le_bytes());
                read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
            } else {
                refs.register(2);
                refs.mark_map(2);
            }
            let before = refs.clone();
            let mut reader = Reader::new(&bytes);
            let result = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs);
            if registered != Some(MARKER_ELEMENT_CLASS_ID) {
                assert_eq!(result.unwrap_err().kind(), ErrorKind::Unsupported);
                assert_eq!(reader.position(), 0);
            } else {
                assert!(matches!(
                    result.unwrap().elements[0].element.entry,
                    ObjectEntry10_1::BackReference { key: 2, .. }
                ));
                assert_eq!(reader.position(), end);
            }
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn globe_geometry_slots_read_new_envelope_and_same_key_reference() {
    let mut bytes = 7_u16.to_le_bytes().to_vec();
    bytes.extend([2, 0, 0, 0, 0, 0]);
    bytes.extend([0; 4 + 16 + 16]);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 16 + 258]);
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    for coord in [1.0_f64, 2.0, 3.0, 4.0] {
        bytes.extend(coord.to_le_bytes());
    }
    bytes.extend([0; 4 + 16]); // 属性标记和空空间参考。
    let first_end = bytes.len();
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 8 + 32]);
    let end = bytes.len();
    bytes.push(0xa5);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let layer =
        read_graphics_3d_layer_10_1(&GLOBE_GRAPHICS_LAYER_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    let geometries = &layer.elements[0]
        .globe_properties
        .as_ref()
        .unwrap()
        .geometries;
    assert!(
        matches!(geometries[0].body.as_deref(), Some(GeometryBody10_1::Envelope(body)) if body.coords == [1.0, 2.0, 3.0, 4.0])
    );
    assert!(matches!(
        geometries[1].entry,
        ObjectEntry10_1::BackReference {
            class_id: ENVELOPE_CLASS_ID,
            key: 1
        }
    ));
    assert!(geometries[1].body.is_none());
    assert_eq!(refs.registered_class(1), Some(ENVELOPE_CLASS_ID));
    assert_eq!(reader.position(), end);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..first_end - 1]);
    assert!(
        read_graphics_3d_layer_10_1(&GLOBE_GRAPHICS_LAYER_CLASS_ID, &mut reader, 4096, &mut refs)
            .is_err()
    );
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn globe_element_geometry_references_check_registered_class() {
    let mut bytes = 6_u16.to_le_bytes().to_vec();
    bytes.extend([2, 0, 0, 0, 0, 0]);
    bytes.extend([0; 4 + 16 + 16]);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 16 + 258]);
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 8 + 32]);
    let end = bytes.len();
    bytes.extend([0xa5; 16]);
    for registered in [POINT_CLASS_ID, LINE_CLASS_ID, MAP_CLASS_ID] {
        let mut prior = registered.to_vec();
        prior.extend(1_u32.to_le_bytes());
        let mut refs = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&prior), &mut refs).unwrap();
        let before = refs.clone();
        let mut reader = Reader::new(&bytes);
        let result = read_graphics_3d_layer_10_1(
            &GLOBE_GRAPHICS_LAYER_CLASS_ID,
            &mut reader,
            4096,
            &mut refs,
        );
        if registered != MAP_CLASS_ID {
            let layer = result.unwrap();
            let props = layer.elements[0].globe_properties.as_ref().unwrap();
            assert_eq!(
                props.geometries[0].entry,
                ObjectEntry10_1::BackReference {
                    class_id: registered,
                    key: 1
                }
            );
            assert!(props.geometries[0].body.is_none());
            assert_eq!(reader.position(), end);
        } else {
            assert_eq!(result.unwrap_err().kind(), ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
        }
        assert_eq!(refs, before);
    }
}

#[test]
fn graphics_3d_envelope_references_check_registered_class() {
    for (class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for registered in [ENVELOPE_CLASS_ID, MAP_CLASS_ID] {
            let mut previous = registered.to_vec();
            previous.extend(1_u32.to_le_bytes());
            let mut refs = RefTable10_1::new();
            read_object_entry_10_1(&mut Reader::new(&previous), &mut refs).unwrap();
            let before = refs.clone();
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([2, 0, 0, 0, 0, 0]);
            bytes.resize(bytes.len() + short_bytes + 16, 0);
            bytes.extend(MAP_CLASS_ID);
            bytes.extend(1_u32.to_le_bytes());
            bytes.resize(bytes.len() + 4 + tail_bytes, 0);
            let end = bytes.len();
            bytes.extend([0xa5; 16]);
            let mut reader = Reader::new(&bytes);
            let result = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs);
            if registered == ENVELOPE_CLASS_ID {
                let layer = result.unwrap();
                assert_eq!(
                    layer.envelope.entry,
                    ObjectEntry10_1::BackReference {
                        class_id: ENVELOPE_CLASS_ID,
                        key: 1
                    }
                );
                assert!(layer.envelope.body.is_none());
                assert_eq!(reader.position(), end);
            } else {
                assert_eq!(result.unwrap_err().kind(), ErrorKind::Unsupported);
                assert_eq!(reader.position(), 0);
            }
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn scene_group_resolves_only_confirmed_map_keys() {
    let properties = |bytes: &mut Vec<u8>| {
        bytes.extend(0_u16.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0].repeat(2)); // 两条空字符串。
        bytes.extend([0; 4 + 16]); // 旧标量和空自定义属性。
    };
    let base_frame = |bytes: &mut Vec<u8>| {
        bytes.extend([0; 2 + 2 + 16]); // 两段版本和空几何。
        properties(bytes);
        bytes.extend([0; 16 + 16 + 2]); // 空边框、背景和草稿模式。
    };
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend([2, 0, 0, 0, 0, 0]); // 容器名称。
    bytes.extend([0; 8 + 16 + 16]); // 定宽头、关联图层、包络。
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(GROUP_ELEMENT_CLASS_ID);
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    properties(&mut bytes);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(MAP_FRAME_CLASS_ID);
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes());
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 8]); // 地图框的两个空集合。
    base_frame(&mut bytes);
    base_frame(&mut bytes);

    bytes.extend(MAP_FRAME_CLASS_ID);
    bytes.extend(4_u32.to_le_bytes());
    bytes.extend(4_u16.to_le_bytes());
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend([0; 8]);
    base_frame(&mut bytes);

    let mut refs = RefTable10_1::new();
    refs.register(1);
    let mut reader = Reader::new(&bytes);
    let error =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 1);

    refs.mark_map(1);
    let layer =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    let [GroupChild10_1::MapFrame(frame)] = layer.elements[0]
        .group
        .as_ref()
        .unwrap()
        .children
        .as_slice()
    else {
        panic!("预期组内地图框");
    };
    assert!(matches!(
        frame.prefix.map,
        ObjectEntry10_1::BackReference { key: 1, .. }
    ));
    let direct = layer.elements[1].map_frame.as_ref().unwrap();
    assert_eq!(direct.prefix.frame_key, 4);
    assert_eq!(direct.prefix.map, frame.prefix.map);
    assert!(refs.contains(2) && refs.contains(3) && refs.contains(4));
    assert_eq!(reader.remaining(), 0);
}
