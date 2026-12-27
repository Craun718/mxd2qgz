//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn old_map_frame_tail_reads_a_new_map_frame_before_its_scalars() {
    let mut outer = frame_body(3);
    let slot = outer.len() - (16 + 4 + 8 + 4 + 16);
    let mut inner = MAP_FRAME_CLASS_ID.to_vec();
    inner.extend(51_u32.to_le_bytes());
    inner.extend(frame_body(4));
    outer.splice(slot..slot + 16, inner);
    let bytes = wrap(&outer);
    let mut refs = RefTable10_1::new();
    refs.register(42);
    let mut reader = Reader::new(&bytes);
    let frame = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs).unwrap();
    let tail = frame.version_three_tail.unwrap();
    assert_eq!(tail.map_frame_body.unwrap().prefix.frame_key, 51);
    assert_eq!(tail.mode_bits, 0xffff_0001);
    assert_eq!(tail.scale_bits, 1000_f64.to_bits());
    assert!(refs.contains(51));
    assert_eq!(reader.remaining(), 0);

    outer.splice(slot..slot + 20 + frame_body(4).len(), {
        let mut wrong = MAP_FRAME_CLASS_ID.to_vec();
        wrong.extend(42_u32.to_le_bytes());
        wrong
    });
    let mut refs = RefTable10_1::new();
    let mut map = MAP_CLASS_ID.to_vec();
    map.extend(42_u32.to_le_bytes());
    mxd2qgz::storage::object_refs::read_object_entry_10_1(&mut Reader::new(&map), &mut refs)
        .unwrap();
    let saved = refs.clone();
    let bytes = wrap(&outer);
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, saved);
}

#[test]
fn old_map_frame_reads_a_complete_inline_feature_layer() {
    use mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID;

    let mut body = frame_body(3);
    let slot = body.len() - 16;
    body.truncate(slot);
    body.extend(FEATURE_LAYER_CLASS_ID);
    body.extend(51_u32.to_le_bytes());
    body.extend(1_u16.to_le_bytes());
    for _ in 0..2 {
        body.extend([2, 0, 0, 0, 0, 0]);
    }
    body.extend([0; 6 + 16 * 3]); // 三个 short、名称、渲染器及 GUID。
    body.extend([2, 0, 0, 0, 0, 0]);
    body.extend([0; 16 + 2 + 4 + 16]); // 比例值、short、空超链接循环和颜色。
    for _ in 0..2 {
        body.extend([2, 0, 0, 0, 0, 0]);
    }
    body.extend([0; 4 + 4 + 16 + 2 + 16 + 4 + 2]);
    let bytes = wrap(&body);
    let mut refs = RefTable10_1::new();
    refs.register(42);
    let mut reader = Reader::new(&bytes);
    let frame = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs).unwrap();
    let layer = frame.version_three_tail.unwrap();
    assert_eq!(layer.layer_body.unwrap().version, 1);
    assert!(refs.contains(51));
    assert_eq!(reader.remaining(), 0);

    body.pop();
    let truncated = wrap(&body);
    let mut refs = RefTable10_1::new();
    refs.register(42);
    let saved = refs.clone();
    let mut reader = Reader::new(&truncated);
    assert!(read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, saved);
}

#[test]
fn map_frame_resolves_root_map_by_registered_class() {
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut body = frame_body(4);
    for (registered, header) in [(MAP_CLASS_ID, [0x42; 16]), ([0x42; 16], MAP_CLASS_ID)] {
        body[2..18].copy_from_slice(&header);
        let bytes = wrap(&body);
        let mut definition = registered.to_vec();
        definition.extend(42_u32.to_le_bytes());
        let mut refs = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&definition), &mut refs).unwrap();
        let saved = refs.clone();
        let mut reader = Reader::new(&bytes);
        let result = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs);
        if registered == MAP_CLASS_ID {
            assert_eq!(
                result.unwrap().prefix.map,
                ObjectEntry10_1::BackReference {
                    class_id: MAP_CLASS_ID,
                    key: 42,
                }
            );
            assert_eq!(reader.remaining(), 0);
        } else {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, saved);
        }
    }
}

#[test]
fn base_frame_and_rect_shape_use_signed_version_gates() {
    let mut body = frame_body(4);
    let base = 30;
    body[base..base + 2].copy_from_slice(&i16::MIN.to_le_bytes());
    body[base + 2..base + 4].copy_from_slice(&(-1_i16).to_le_bytes());
    body.truncate(body.len() - 16); // 旧 BaseFrameElement 无 IShadow。
    body.drain(base + 20..base + 26); // 旧 RectShapeElement 无 LONG 和 short。
    let bytes = wrap(&body);
    let mut refs = RefTable10_1::new();
    refs.register(42);
    let mut reader = Reader::new(&bytes);
    let frame = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert_eq!(frame.base.version, 0x8000);
    assert_eq!(frame.base.geometry_version, 0xffff);
    assert_eq!(frame.base.geometry_long, None);
    assert_eq!(frame.base.geometry_short, None);
    assert_eq!(frame.base.draft_mode_bits, 0xffff);
    assert!(frame.base.shadow.is_none());
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn map_frame_extent_uses_registered_envelope_class() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    for registered in [ENVELOPE_CLASS_ID, MAP_CLASS_ID] {
        let mut refs = RefTable10_1::new();
        refs.register(42);
        let mut definition = registered.to_vec();
        definition.extend(51_u32.to_le_bytes());
        read_object_entry_10_1(&mut Reader::new(&definition), &mut refs).unwrap();
        let saved = refs.clone();

        let mut body = frame_body(2);
        let mut reference = MAP_CLASS_ID.to_vec();
        reference.extend(51_u32.to_le_bytes());
        body.splice(34..50, reference);
        let bytes = wrap(&body);
        let mut reader = Reader::new(&bytes);
        let result = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs);
        if registered == ENVELOPE_CLASS_ID {
            let extent = result.unwrap().extent_settings.unwrap();
            assert_eq!(
                extent.envelope,
                ObjectEntry10_1::BackReference {
                    class_id: ENVELOPE_CLASS_ID,
                    key: 51,
                }
            );
            assert_eq!(reader.remaining(), 0);
        } else {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, saved);
        }
    }
}

#[test]
fn rect_shape_geometry_reference_retains_registered_class() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut refs = RefTable10_1::new();
    refs.register(42);
    let mut definition = ENVELOPE_CLASS_ID.to_vec();
    definition.extend(51_u32.to_le_bytes());
    read_object_entry_10_1(&mut Reader::new(&definition), &mut refs).unwrap();

    let mut body = frame_body(4);
    let mut reference = [0x42; 16].to_vec();
    reference.extend(51_u32.to_le_bytes());
    body.splice(34..50, reference);
    let bytes = wrap(&body);
    let mut reader = Reader::new(&bytes);
    let frame = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert_eq!(
        frame.base.geometry.entry,
        ObjectEntry10_1::BackReference {
            class_id: ENVELOPE_CLASS_ID,
            key: 51,
        }
    );
    assert!(frame.base.geometry.body.is_none());
    assert_eq!(frame.base.geometry_long, Some(0x1020_3040));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn map_frame_nonpositive_collection_counts_preserve_the_base_frame() {
    let mut body = frame_body(4);
    body[22..26].copy_from_slice(&i32::MIN.to_le_bytes());
    body[26..30].copy_from_slice(&(-1_i32).to_le_bytes());
    let bytes = wrap(&body);
    let mut refs = RefTable10_1::new();
    refs.register(42);
    let mut reader = Reader::new(&bytes);
    let frame = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert_eq!(frame.grid_count_raw, i32::MIN);
    assert_eq!(frame.locator_count_raw, -1);
    assert!(frame.grids.is_empty());
    assert!(frame.locator_rectangles.is_empty());
    assert_eq!(frame.base.draft_mode_bits, 0xffff);
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn map_frame_collections_use_registered_grid_and_locator_classes() {
    use mxd2qgz::maps::map_frame::LOCATOR_RECTANGLE_CLASS_ID;
    use mxd2qgz::maps::map_grid::GRATICULE_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut body = frame_body(4);
    let mut collections = Vec::new();
    for key in [50_u32, 51] {
        collections.extend(1_i32.to_le_bytes());
        collections.extend([0x42; 16]);
        collections.extend(key.to_le_bytes());
    }
    body.splice(22..30, collections);
    let bytes = wrap(&body);
    for (grid, locator) in [
        (GRATICULE_CLASS_ID, LOCATOR_RECTANGLE_CLASS_ID),
        (MAP_CLASS_ID, LOCATOR_RECTANGLE_CLASS_ID),
        (GRATICULE_CLASS_ID, MAP_CLASS_ID),
    ] {
        let mut refs = RefTable10_1::new();
        refs.register(42);
        for (class_id, key) in [(grid, 50_u32), (locator, 51)] {
            let mut header = class_id.to_vec();
            header.extend(key.to_le_bytes());
            read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
        }
        let saved = refs.clone();
        let mut reader = Reader::new(&bytes);
        let result = read_page_layout_map_frame_10_1(&mut reader, 4096, &mut refs);
        if grid == MAP_CLASS_ID || locator == MAP_CLASS_ID {
            assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, saved);
        } else {
            let frame = result.unwrap();
            assert_eq!(
                frame.grids[0].entry,
                ObjectEntry10_1::BackReference {
                    class_id: grid,
                    key: 50
                }
            );
            assert_eq!(
                frame.locator_rectangles[0].entry,
                ObjectEntry10_1::BackReference {
                    class_id: locator,
                    key: 51
                }
            );
            assert_eq!(reader.remaining(), 0);
        }
    }
}
