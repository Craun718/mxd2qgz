//! 测试分片（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

#[test]
fn scene_graphics_reads_an_ink_graphic_and_its_back_reference() {
    use mxd2qgz::layers::graphics_3d::{GRAPHICS_LAYER_3D_CLASS_ID, read_graphics_3d_layer_10_1};
    use mxd2qgz::maps::ink_graphic::INK_GRAPHIC_CLASS_ID;
    use mxd2qgz::objects::element_body::ElementBody10_1;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut data = scene_version_one(&[0; 16]);
    data.truncate(data.len() - 4);
    data.extend(2_i32.to_le_bytes());
    let header = [INK_GRAPHIC_CLASS_ID.as_slice(), &74_u32.to_le_bytes()].concat();
    data.extend(&header);
    data.extend(0_u16.to_le_bytes());

    data.extend(2_u16.to_le_bytes());
    data.extend(20_u32.to_le_bytes());
    data.extend(1_u32.to_le_bytes());
    data.extend(2.5_f64.to_le_bytes());
    data.extend(3.5_f64.to_le_bytes());
    data.extend([0; 16]);

    data.extend(2_u16.to_le_bytes());
    data.extend(80_u32.to_le_bytes());
    data.extend(3_u32.to_le_bytes());
    for value in [2.0_f64, 3.0, 4.0, 5.0] {
        data.extend(value.to_le_bytes());
    }
    data.extend(1_u32.to_le_bytes());
    data.extend(2_u32.to_le_bytes());
    data.extend(0_u32.to_le_bytes());
    for value in [2.0_f64, 3.0, 4.0, 5.0] {
        data.extend(value.to_le_bytes());
    }
    data.extend([0; 16]);

    data.extend(7.25_f64.to_le_bytes());
    empty_string(&mut data);
    empty_string(&mut data);
    data.extend((-1_i32).to_le_bytes());
    data.extend(0x1020_3040_u32.to_le_bytes());
    data.extend(0x5060_7080_u32.to_le_bytes());
    data.extend([0xaa, 0xbb]);
    data.extend(&header);
    let end = data.len();
    data.push(0xa5);

    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let result =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    let Some(ElementBody10_1::InkGraphic(body)) = result.elements[0].element.body.as_deref() else {
        panic!("应读取 InkGraphic");
    };
    assert_eq!(body.version, 0);
    assert_eq!(body.ink_upper_bound_raw, -1);
    assert!(body.ink_data.is_empty());
    assert_eq!(body.flags, [0xaa, 0xbb]);
    assert_eq!(
        result.elements[1].element.entry,
        ObjectEntry10_1::BackReference {
            class_id: INK_GRAPHIC_CLASS_ID,
            key: 74,
        }
    );
    assert_eq!(reader.position(), end);

    for cut in 0..end {
        let mut reader = Reader::new(&data[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn scene_graphics_reads_a_multipatch_element_with_a_new_geometry() {
    use mxd2qgz::layers::graphics_3d::{GRAPHICS_LAYER_3D_CLASS_ID, read_graphics_3d_layer_10_1};
    use mxd2qgz::objects::element_body::{ElementBody10_1, MULTIPATCH_ELEMENT_CLASS_ID};
    use mxd2qgz::objects::geometry::{GeometryBody10_1, MULTIPATCH_CLASS_ID};

    let mut data = scene_version_one(&[0; 16]);
    data.truncate(data.len() - 4);
    data.extend(1_i32.to_le_bytes());
    data.extend(MULTIPATCH_ELEMENT_CLASS_ID);
    data.extend(74_u32.to_le_bytes());
    data.extend((-1_i16).to_le_bytes());
    data.extend(0_u16.to_le_bytes());
    empty_string(&mut data);
    empty_string(&mut data);
    data.extend([0; 4 + 16 + 16]); // 旧标量、空属性和空填充符号。
    data.extend(MULTIPATCH_CLASS_ID);
    data.extend(75_u32.to_le_bytes());
    data.extend(2_u16.to_le_bytes());
    data.extend(4_u32.to_le_bytes());
    data.extend([0; 4 + 16]); // 空几何记录和空间参考。
    data.extend((-17_i32).to_le_bytes());
    data.extend(7_u16.to_le_bytes());
    let end = data.len();
    data.push(0xa5);

    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let result =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    let Some(ElementBody10_1::MultiPatchElement(body)) = result.elements[0].element.body.as_deref()
    else {
        panic!("应读取 MultiPatchElement");
    };
    assert_eq!(
        (body.version, body.tail_long, body.tail_short),
        (u16::MAX, -17, 7)
    );
    assert!(matches!(
        body.geometry.body.as_deref(),
        Some(GeometryBody10_1::MultiPatch(_))
    ));
    assert!(refs.contains(74) && refs.contains(75));
    assert_eq!(reader.position(), end);

    for cut in 0..end {
        let mut reader = Reader::new(&data[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn scene_graphics_reads_text_3d_strings_anchor_and_tail() {
    use mxd2qgz::layers::graphics_3d::{GRAPHICS_LAYER_3D_CLASS_ID, read_graphics_3d_layer_10_1};
    use mxd2qgz::objects::element_body::{
        ElementBody10_1, PointSlot10_1, TEXT_3D_ELEMENT_CLASS_ID,
    };
    use mxd2qgz::objects::geometry::{GeometryBody10_1, POINT_CLASS_ID};

    let mut data = scene_version_one(&[0; 16]);
    data.truncate(data.len() - 4);
    data.extend(1_i32.to_le_bytes());
    data.extend(TEXT_3D_ELEMENT_CLASS_ID);
    data.extend(74_u32.to_le_bytes());
    data.extend(1_i16.to_le_bytes());
    data.extend(0_u16.to_le_bytes());
    empty_string(&mut data);
    empty_string(&mut data);
    data.extend([0; 4 + 16 + 16]); // 旧标量、空属性和空填充符号。
    data.extend(POINT_CLASS_ID);
    data.extend(75_u32.to_le_bytes());
    data.extend(2_u16.to_le_bytes());
    data.extend(20_u32.to_le_bytes());
    data.extend(1_u32.to_le_bytes());
    data.extend(2.5_f64.to_le_bytes());
    data.extend(3.5_f64.to_le_bytes());
    data.extend([0; 16]); // 空空间参考。
    data.extend((-8_i32).to_le_bytes());
    data.extend(3_u16.to_le_bytes());
    for value in ["高程", "文本"] {
        data.extend(6_u32.to_le_bytes());
        data.extend(value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    data.extend([4_u16, 5].into_iter().flat_map(u16::to_le_bytes));
    data.extend(POINT_CLASS_ID);
    let anchor_key_offset = data.len();
    data.extend(75_u32.to_le_bytes());
    let leading = [(-0.0_f64).to_bits(), 10.0_f64.to_bits()];
    let trailing = [20.0_f64.to_bits(), 21.0_f64.to_bits()];
    data.extend(leading.into_iter().flat_map(u64::to_le_bytes));
    data.extend([-6_i32, 7, 8, 9].into_iter().flat_map(i32::to_le_bytes));
    data.extend(trailing.into_iter().flat_map(u64::to_le_bytes));
    let end = data.len();
    data.push(0xa5);

    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let result =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    let Some(ElementBody10_1::Text3dElement(body)) = result.elements[0].element.body.as_deref()
    else {
        panic!("应读取 Text3DElement");
    };
    assert!(matches!(
        body.geometry.body.as_deref(),
        Some(GeometryBody10_1::Point(_))
    ));
    assert_eq!((body.raw_int, body.leading_short), (-8, 3));
    assert_eq!(body.strings, ["高程", "文本"]);
    assert_eq!(body.anchor_shorts, [4, 5]);
    assert_eq!(
        body.anchor,
        PointSlot10_1::BackReference {
            class_id: POINT_CLASS_ID,
            key: 75
        }
    );
    assert_eq!(body.leading_double_bits, leading);
    assert_eq!(body.tail_ints, [-6, 7, 8, 9]);
    assert_eq!(body.trailing_double_bits, trailing);
    assert_eq!(reader.position(), end);

    for cut in 0..end {
        let mut reader = Reader::new(&data[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
    data[anchor_key_offset..anchor_key_offset + 4].copy_from_slice(&74_u32.to_le_bytes());
    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    assert_eq!(
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap_err()
            .kind(),
        std::io::ErrorKind::Unsupported
    );
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn scene_graphics_reads_a_pmf_title_through_the_text_element_layout() {
    use mxd2qgz::layers::graphics_3d::{GRAPHICS_LAYER_3D_CLASS_ID, read_graphics_3d_layer_10_1};
    use mxd2qgz::objects::element_body::{ElementBody10_1, PMF_TITLE_TEXT_ELEMENT_CLASS_ID};
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut data = scene_version_one(&[0; 16]);
    data.truncate(data.len() - 4);
    data.extend(2_i32.to_le_bytes());
    let header = [
        PMF_TITLE_TEXT_ELEMENT_CLASS_ID.as_slice(),
        &74_u32.to_le_bytes(),
    ]
    .concat();
    data.extend(&header);
    data.extend([0; 2 + 2]); // 内嵌 TextElement 与 ElementProperties 的版本。
    empty_string(&mut data);
    empty_string(&mut data);
    data.extend([0; 4 + 16]);
    data.extend(6_u32.to_le_bytes());
    data.extend("标题".encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    data.extend([0; 4 + 16 + 16]); // 标志、符号和几何。
    data.extend(&header);
    let end = data.len();
    data.push(0xa5);

    let mut reader = Reader::new(&data);
    let mut refs = RefTable10_1::new();
    let result =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    assert!(matches!(
        result.elements[0].element.body.as_deref(),
        Some(ElementBody10_1::PmfTitleTextElement(body)) if body.text == "标题"
    ));
    assert_eq!(
        result.elements[1].element.entry,
        ObjectEntry10_1::BackReference {
            class_id: PMF_TITLE_TEXT_ELEMENT_CLASS_ID,
            key: 74
        }
    );
    assert_eq!(reader.position(), end);

    for cut in 0..end {
        let mut reader = Reader::new(&data[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn graphics_associated_layer_checks_class_of_key_only_reference() {
    use mxd2qgz::layers::graphics_3d::{
        GLOBE_GRAPHICS_LAYER_CLASS_ID, GRAPHICS_LAYER_3D_CLASS_ID, read_graphics_3d_layer_10_1,
    };
    use mxd2qgz::layers::group_layer::GROUP_LAYER_CLASS_ID;

    for (host_class, short_bytes, tail_bytes) in [
        (GRAPHICS_LAYER_3D_CLASS_ID, 8, 0),
        (GLOBE_GRAPHICS_LAYER_CLASS_ID, 4, 8),
    ] {
        for (referenced_class, supported) in [([0x77; 16], false), (GROUP_LAYER_CLASS_ID, true)] {
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            empty_string(&mut bytes);
            bytes.resize(bytes.len() + short_bytes, 0);
            bytes.extend(referenced_class);
            bytes.extend(74_u32.to_le_bytes());
            bytes.resize(bytes.len() + 16 + 4 + tail_bytes, 0);
            let end = bytes.len();
            bytes.push(0xa5);
            let mut refs = RefTable10_1::new();
            refs.register(74);
            let before = refs.clone();
            let mut reader = Reader::new(&bytes);
            let result = read_graphics_3d_layer_10_1(&host_class, &mut reader, 4096, &mut refs);
            if supported {
                result.unwrap();
                assert_eq!(reader.position(), end);
                assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);
            } else {
                assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::Unsupported);
                assert_eq!(reader.position(), 0);
            }
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn lelp_envelope_back_reference_uses_registered_class() {
    use mxd2qgz::layers::annotate_props::EnvelopeSlot10_1;
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let other_class = [0x81; 16];
    for (registered_class, wire_class) in [
        (ENVELOPE_CLASS_ID, other_class),
        (other_class, ENVELOPE_CLASS_ID),
    ] {
        let mut header = registered_class.to_vec();
        header.extend(91_u32.to_le_bytes());
        let mut table = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&header), &mut table).unwrap();

        let mut data = lelp_before_engine();
        data.extend([0; 16]);
        let offset = data.len();
        data.extend(wire_class);
        data.extend(91_u32.to_le_bytes());
        data.extend([0; 24 + 16 + 2 + 4]);

        let mut reader = Reader::new(&data);
        let body = read_label_engine_props_body_10_1(&mut reader, 4096, &mut table, 1).unwrap();
        if registered_class == ENVELOPE_CLASS_ID {
            assert!(
                matches!(body.envelope, EnvelopeSlot10_1::BackReference { class_id, key: 91 } if class_id == other_class)
            );
            assert_eq!(reader.position(), data.len());
        } else {
            assert!(matches!(
                body.stop,
                Some(LelpStop10_1::EnvelopeSlotUnsupported { key: 91, .. })
            ));
            assert_eq!(reader.position(), offset);
        }
        assert_eq!(table.len(), 1);
    }
}
