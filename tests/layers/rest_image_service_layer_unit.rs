//! RESTImageServiceLayer（MapServerLayer.dll 10.1.0.3035）单元测试。

use super::*;
use crate::objects::property_set::PROPERTY_SET_CLASS_ID;
use crate::objects::spatial_reference_slots::UNKNOWN_COORDINATE_SYSTEM_CLASS_ID;

fn write_utf16_string(out: &mut Vec<u8>, s: &str) {
    let units: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    out.extend(((units.len() * 2) as u32).to_le_bytes());
    for u in units {
        out.extend(u.to_le_bytes());
    }
}

fn write_null(out: &mut Vec<u8>) {
    out.extend([0u8; 16]);
}

fn write_envelope(out: &mut Vec<u8>, key: u32) {
    out.extend(ENVELOPE_CLASS_ID);
    out.extend(key.to_le_bytes());
    out.extend(1_u16.to_le_bytes()); // version = 1（无属性标志与 SR 槽）
    out.extend(1.0_f64.to_le_bytes()); // xmin
    out.extend(2.0_f64.to_le_bytes()); // ymin
    out.extend(3.0_f64.to_le_bytes()); // xmax
    out.extend(4.0_f64.to_le_bytes()); // ymax
}

fn write_property_set(out: &mut Vec<u8>, key: u32, prop_key: &str, prop_val: &str) {
    out.extend(PROPERTY_SET_CLASS_ID);
    out.extend(key.to_le_bytes());
    out.extend(1_u16.to_le_bytes()); // version = 1
    out.extend(1_i32.to_le_bytes()); // count = 1
    write_utf16_string(out, prop_key);
    out.extend(8_u16.to_le_bytes()); // VT_BSTR
    write_utf16_string(out, prop_val);
}

fn container_fixture(
    container_class: [u8; 16],
    layer_version: i16,
    with_envelope: bool,
    with_sr_backref: Option<u32>,
    with_props: Option<(u32, &str, &str)>,
) -> (Vec<u8>, usize, usize) {
    let globe = container_class == GLOBE_GRAPHICS_LAYER_CLASS_ID;
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "G3D");
    bytes.resize(bytes.len() + if globe { 4 } else { 8 }, 0);

    // RESTImageServiceLayer 新对象头 + 体
    bytes.extend(REST_IMAGE_SERVICE_LAYER_CLASS_ID);
    bytes.extend(301_u32.to_le_bytes());
    let ver_off = bytes.len();
    bytes.extend(layer_version.to_le_bytes());
    write_utf16_string(&mut bytes, "ImageSvc"); // ebx+0x08
    write_utf16_string(&mut bytes, "Desc"); // ebx+0xec
    bytes.extend(5_i16.to_le_bytes()); // ebx+0x0c
    bytes.extend(10.5_f64.to_le_bytes()); // ebx+0x18
    bytes.extend(20.5_f64.to_le_bytes()); // ebx+0x20
    for v in [1_i16, 2, 3, 4] {
        bytes.extend(v.to_le_bytes()); // ebx+0x44..0x4a
    }
    bytes.extend(30.25_f64.to_le_bytes()); // ebx+0x50
    bytes.extend(40.75_f64.to_le_bytes()); // ebx+0x58
    bytes.extend(99_i32.to_le_bytes()); // ebx+0xf8
    bytes.extend(7_i16.to_le_bytes()); // ebx+0xb8
    if with_envelope {
        write_envelope(&mut bytes, 302);
    } else {
        write_null(&mut bytes);
    }
    if let Some(sr_key) = with_sr_backref {
        bytes.extend(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
        bytes.extend(sr_key.to_le_bytes());
    } else {
        write_null(&mut bytes);
    }
    write_utf16_string(&mut bytes, "TailStr"); // ebx+0xf0
    if layer_version >= 2 {
        if let Some((key, k, v)) = with_props {
            write_property_set(&mut bytes, key, k, v);
        } else {
            write_null(&mut bytes);
        }
    }

    let tail_off = bytes.len();
    // 容器其余字段：空包络、0 元素、Globe 尾
    write_null(&mut bytes);
    bytes.extend(0_i32.to_le_bytes());
    if globe {
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend([0; 4]);
    }
    (bytes, ver_off, tail_off)
}

#[test]
fn reads_rest_image_service_layer_v1_and_v2_in_both_containers() {
    for container in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        // v1：不读 IPropertySet 槽
        let (bytes, _, _) = container_fixture(container, 1, false, None, None);
        let mut r = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer = read_graphics_3d_layer_10_1(&container, &mut r, 1024, &mut refs).unwrap();
        assert_eq!(r.position(), bytes.len());
        let body = layer.associated_rest_image_service_layer.unwrap();
        assert_eq!(body.version, 1);
        assert_eq!(body.string_08, "ImageSvc");
        assert_eq!(body.string_ec, "Desc");
        assert_eq!(body.short_0c, 5);
        assert_eq!(body.double_18, 10.5_f64.to_le_bytes());
        assert_eq!(body.double_20, 20.5_f64.to_le_bytes());
        assert_eq!(body.shorts_44_4a, [1, 2, 3, 4]);
        assert_eq!(body.double_50, 30.25_f64.to_le_bytes());
        assert_eq!(body.double_58, 40.75_f64.to_le_bytes());
        assert_eq!(body.long_f8, 99);
        assert_eq!(body.short_b8, 7);
        assert_eq!(body.envelope.entry, ObjectEntry10_1::Null);
        assert_eq!(body.string_f0, "TailStr");
        assert!(body.properties.is_none());

        // v2：含 Envelope、SR 回引与 PropertySet
        let (bytes, _, _) = container_fixture(
            container,
            2,
            true,
            Some(900),
            Some((303, "URL", "https://example.test/arcgis/rest/services")),
        );
        let mut r = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        refs.register_new_class(900, UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
        let layer = read_graphics_3d_layer_10_1(&container, &mut r, 1024, &mut refs).unwrap();
        assert_eq!(r.position(), bytes.len());
        let body = layer.associated_rest_image_service_layer.unwrap();
        assert_eq!(body.version, 2);
        assert!(body.envelope.body.is_some());
        assert!(body.properties.as_ref().unwrap().body.is_some());
        assert_eq!(
            refs.registered_class(301),
            Some(REST_IMAGE_SERVICE_LAYER_CLASS_ID)
        );
        assert_eq!(refs.registered_class(302), Some(ENVELOPE_CLASS_ID));
        assert_eq!(refs.registered_class(303), Some(PROPERTY_SET_CLASS_ID));
    }
}

#[test]
fn enforces_signed_version_gate_for_rest_image_service_layer() {
    // 原生 Load 0x79e7eed3 使用有符号 <= 2，故 -1/0 均通过，3 被拒绝。
    for ok_ver in [-1_i16, 0, 1, 2] {
        let (bytes, _, _) =
            container_fixture(GRAPHICS_LAYER_3D_CLASS_ID, ok_ver, false, None, None);
        let mut r = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs)
                .unwrap();
        let body = layer.associated_rest_image_service_layer.unwrap();
        assert_eq!(body.version, ok_ver);
        assert_eq!(body.properties.is_some(), ok_ver >= 2);
    }

    let (bytes, _, _) = container_fixture(GRAPHICS_LAYER_3D_CLASS_ID, 3, false, None, None);
    let mut r = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let before_refs = refs.clone();
    assert!(
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs).is_err()
    );
    assert_eq!(r.position(), 0);
    assert_eq!(refs, before_refs);
}

#[test]
fn supports_backref_for_rest_image_service_layer_and_rejects_mismatched_nested_refs() {
    // 关联 ILayer 槽回引已登记 RESTImageServiceLayer（即使头部类伪装）
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "");
    bytes.resize(bytes.len() + 8, 0);
    bytes.extend([0xaa; 16]); // 伪装头部类
    bytes.extend(555_u32.to_le_bytes());
    write_null(&mut bytes);
    bytes.extend(0_i32.to_le_bytes());

    let mut r = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    refs.register_new_class(555, REST_IMAGE_SERVICE_LAYER_CLASS_ID);
    let layer =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs).unwrap();
    assert_eq!(r.position(), bytes.len());
    assert_eq!(
        layer.associated_layer,
        ObjectEntry10_1::BackReference {
            class_id: REST_IMAGE_SERVICE_LAYER_CLASS_ID,
            key: 555,
        }
    );

    // 嵌套 IPropertySet 回引登记类不匹配时报错并回滚
    let (mut bad_bytes, _, _) = container_fixture(GRAPHICS_LAYER_3D_CLASS_ID, 2, false, None, None);
    // 将 v2 空 PropertySet 替换为回引键 777
    let null_pos = bad_bytes.len() - 16 - 4 - 16;
    bad_bytes.splice(
        null_pos..null_pos + 16,
        PROPERTY_SET_CLASS_ID
            .into_iter()
            .chain(777_u32.to_le_bytes()),
    );
    let mut r = Reader::new(&bad_bytes);
    let mut refs = RefTable10_1::new();
    refs.register_new_class(777, ENVELOPE_CLASS_ID);
    let before_refs = refs.clone();
    assert!(
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs).is_err()
    );
    assert_eq!(r.position(), 0);
    assert_eq!(refs, before_refs);
}

#[test]
fn rolls_back_on_byte_by_byte_truncation() {
    let (bytes, _, _) = container_fixture(
        GLOBE_GRAPHICS_LAYER_CLASS_ID,
        2,
        true,
        Some(900),
        Some((303, "URL", "https://example.test/service")),
    );
    for len in 0..bytes.len() {
        let mut r = Reader::new(&bytes[..len]);
        let mut refs = RefTable10_1::new();
        refs.register_new_class(900, UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
        let before_refs = refs.clone();
        assert!(
            read_graphics_3d_layer_10_1(&GLOBE_GRAPHICS_LAYER_CLASS_ID, &mut r, 1024, &mut refs)
                .is_err(),
            "truncated len={len} should fail"
        );
        assert_eq!(r.position(), 0, "cursor leaked at len={len}");
        assert_eq!(refs, before_refs, "refs leaked at len={len}");
    }
}
