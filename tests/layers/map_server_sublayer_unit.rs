//! MapServerBasicSublayer 家族（MapServerLayer.dll 10.1.0.3035）单元测试。

use super::*;
use crate::layers::cache_tile_reader::MapServerSublayerChildBody10_1;
use crate::layers::feature_layer_tail::LEGEND_GROUP_CLASS_ID;
use crate::layers::legend_item::HORIZONTAL_LEGEND_ITEM_CLASS_ID;
use crate::layers::legend_item_family::{
    HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID, NESTED_LEGEND_ITEM_CLASS_ID, VERTICAL_LEGEND_ITEM_CLASS_ID,
};

const ALL_SUBLAYER_CLSIDS: [[u8; 16]; 4] = [
    MAP_SERVER_BASIC_SUBLAYER_CLASS_ID,
    MAP_SERVER_FIND_SUBLAYER_CLASS_ID,
    MAP_SERVER_IDENTIFY_SUBLAYER_CLASS_ID,
    MAP_SERVER_QUERY_SUBLAYER_CLASS_ID,
];

const UNKNOWN_CLASS_ID: [u8; 16] = [
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x99, 0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x01,
];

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
    out.extend(1_u16.to_le_bytes()); // version = 1
    out.extend(1.0_f64.to_le_bytes());
    out.extend(2.0_f64.to_le_bytes());
    out.extend(3.0_f64.to_le_bytes());
    out.extend(4.0_f64.to_le_bytes());
}

fn write_backref(out: &mut Vec<u8>, header_class: [u8; 16], key: u32) {
    out.extend(header_class);
    out.extend(key.to_le_bytes());
}

/// 写出一个最小合法 `LegendGroup`（v3，0 个 LegendClass）。
fn write_empty_legend_group(out: &mut Vec<u8>, key: u32, heading: &str) {
    out.extend(LEGEND_GROUP_CLASS_ID);
    out.extend(key.to_le_bytes());
    out.extend(3_u16.to_le_bytes()); // version = 3
    out.extend((-1_i16).to_le_bytes()); // heading_short
    out.extend((-1_i16).to_le_bytes()); // editable_short (v >= 2)
    write_utf16_string(out, heading);
    out.extend(0_i32.to_le_bytes()); // class_count = 0
    out.extend(0_i16.to_le_bytes()); // trailing_short (v > 2)
}

#[derive(Default)]
struct SublayerOptions {
    sublayer_count: i32,
    sublayer_bytes: Vec<u8>,
    legend_group_count: i32,
    legend_group_bytes: Vec<u8>,
    legend_item_bytes: Option<Vec<u8>>,
    env_ac_bytes: Option<Vec<u8>>,
    env_b0_bytes: Option<Vec<u8>>,
    long_array_count: i32,
    long_array_vals: Vec<i32>,
    ext_bytes: Option<Vec<u8>>,
}

fn write_sublayer_body(out: &mut Vec<u8>, version: i16, name: &str, opts: &SublayerOptions) {
    out.extend(version.to_le_bytes());
    out.extend(42_i32.to_le_bytes()); // edi+0x60
    write_utf16_string(out, name); // edi+0x64
    out.extend(3_i16.to_le_bytes()); // edi+0x68
    out.extend(1.5_f64.to_le_bytes()); // edi+0x70
    out.extend(2.5_f64.to_le_bytes()); // edi+0x78
    for v in [10_i16, 11, 12, 13] {
        out.extend(v.to_le_bytes()); // edi+0x80..0x86
    }
    out.extend(opts.sublayer_count.to_le_bytes());
    if opts.sublayer_count > 0 {
        out.extend(&opts.sublayer_bytes);
    }
    out.extend(opts.legend_group_count.to_le_bytes());
    if opts.legend_group_count > 0 {
        out.extend(&opts.legend_group_bytes);
    }
    if let Some(b) = &opts.legend_item_bytes {
        out.extend(b);
    } else {
        write_null(out);
    }
    if let Some(b) = &opts.env_ac_bytes {
        out.extend(b);
    } else {
        write_null(out);
    }
    if let Some(b) = &opts.env_b0_bytes {
        out.extend(b);
    } else {
        write_null(out);
    }
    out.extend(7_i16.to_le_bytes()); // edi+0xb4
    if version >= 2 {
        write_utf16_string(out, "ec-str"); // edi+0xec
        if version == 2 {
            out.extend(0x55AA_u16.to_le_bytes()); // 仅 v2 读取并丢弃
        }
    }
    if version >= 3 {
        out.extend(3.5_f64.to_le_bytes()); // edi+0xf8
        out.extend(4.5_f64.to_le_bytes()); // edi+0x100
    }
    if version >= 4 {
        write_utf16_string(out, "f0-str"); // edi+0xf0
        write_utf16_string(out, "f4-str"); // edi+0xf4
    }
    if version >= 5 {
        write_utf16_string(out, "110-str"); // edi+0x110
    }
    if version >= 6 {
        out.extend(opts.long_array_count.to_le_bytes());
        if opts.long_array_count > 0 {
            for v in &opts.long_array_vals {
                out.extend(v.to_le_bytes());
            }
        }
    }
    if version >= 7 {
        out.extend(77_i16.to_le_bytes()); // edi+0x114
    }
    if version >= 8 {
        if let Some(b) = &opts.ext_bytes {
            out.extend(b);
        } else {
            out.extend(0_i32.to_le_bytes()); // 0 extensions
        }
    }
    if version >= 9 {
        out.extend(91_i16.to_le_bytes()); // edi+0x134
        out.extend(92_i16.to_le_bytes()); // edi+0x136
    }
    if version >= 10 {
        out.extend(100_i16.to_le_bytes()); // edi+0xe8
    }
    if version >= 11 {
        out.extend(11.25_f64.to_le_bytes()); // edi+0x138
        out.extend(1111_i32.to_le_bytes()); // edi+0x140
    }
}

fn container_with_sublayer(
    container_class: [u8; 16],
    sublayer_clsid: [u8; 16],
    key: u32,
    version: i16,
    opts: &SublayerOptions,
) -> Vec<u8> {
    let globe = container_class == GLOBE_GRAPHICS_LAYER_CLASS_ID;
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "G3D");
    bytes.resize(bytes.len() + if globe { 4 } else { 8 }, 0);
    bytes.extend(sublayer_clsid);
    bytes.extend(key.to_le_bytes());
    write_sublayer_body(&mut bytes, version, "SubA", opts);
    // 容器其余字段：空包络、0 元素、Globe 尾
    write_null(&mut bytes);
    bytes.extend(0_i32.to_le_bytes());
    if globe {
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend([0; 4]);
    }
    bytes
}

#[test]
fn reads_all_four_clsids_in_scene_and_globe() {
    for container in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        for (i, clsid) in ALL_SUBLAYER_CLSIDS.iter().enumerate() {
            let opts = SublayerOptions::default();
            let bytes = container_with_sublayer(container, *clsid, 500 + i as u32, 1, &opts);
            let mut r = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let layer = read_graphics_3d_layer_10_1(&container, &mut r, 1024, &mut refs).unwrap();
            assert_eq!(r.position(), bytes.len());
            assert_eq!(
                layer.associated_layer,
                ObjectEntry10_1::NewObject {
                    class_id: *clsid,
                    key: 500 + i as u32,
                }
            );
            let sub = layer.associated_map_server_sublayer.unwrap();
            assert_eq!(sub.version, 1);
            assert_eq!(sub.long_60, 42);
            assert_eq!(sub.string_64, "SubA");
            assert_eq!(sub.short_68, 3);
            assert_eq!(sub.double_70, 1.5_f64.to_le_bytes());
            assert_eq!(sub.double_78, 2.5_f64.to_le_bytes());
            assert_eq!(sub.shorts_80_86, [10, 11, 12, 13]);
            assert_eq!(sub.short_b4, 7);
            assert!(sub.string_ec.is_none());
            assert!(sub.v2_only_short.is_none());
            assert!(sub.double_138.is_none());
        }
    }
}

#[test]
fn signed_version_gates_and_v2_only_short() {
    for ver in [-1_i16, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11] {
        let mut opts = SublayerOptions::default();
        if ver >= 6 {
            opts.long_array_count = 2;
            opts.long_array_vals = vec![101, -202];
        }
        let bytes = container_with_sublayer(
            GRAPHICS_LAYER_3D_CLASS_ID,
            MAP_SERVER_BASIC_SUBLAYER_CLASS_ID,
            600,
            ver,
            &opts,
        );
        let mut r = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs)
                .unwrap();
        assert_eq!(r.position(), bytes.len(), "version {ver} 未消费完整流");
        let sub = layer.associated_map_server_sublayer.unwrap();
        assert_eq!(sub.version, ver);
        assert_eq!(sub.string_ec.is_some(), ver >= 2);
        assert_eq!(sub.v2_only_short, (ver == 2).then_some(0x55AA_u16 as i16));
        assert_eq!(sub.double_f8.is_some(), ver >= 3);
        assert_eq!(sub.double_100.is_some(), ver >= 3);
        assert_eq!(sub.string_f0.is_some(), ver >= 4);
        assert_eq!(sub.string_f4.is_some(), ver >= 4);
        assert_eq!(sub.string_110.is_some(), ver >= 5);
        assert_eq!(
            sub.long_array_e0,
            (ver >= 6).then_some((2, vec![101, -202]))
        );
        assert_eq!(sub.short_114, (ver >= 7).then_some(77));
        assert_eq!(sub.extensions.is_some(), ver >= 8);
        assert_eq!(sub.shorts_134_136, (ver >= 9).then_some([91, 92]));
        assert_eq!(sub.short_e8, (ver >= 10).then_some(100));
        assert_eq!(
            sub.double_138,
            (ver >= 11).then_some(11.25_f64.to_le_bytes())
        );
        assert_eq!(sub.long_140, (ver >= 11).then_some(1111));
    }

    // 有符号 > 11 拒绝并回滚游标与引用表。
    let bytes = container_with_sublayer(
        GLOBE_GRAPHICS_LAYER_CLASS_ID,
        MAP_SERVER_QUERY_SUBLAYER_CLASS_ID,
        601,
        12,
        &SublayerOptions::default(),
    );
    let mut r = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let err = read_graphics_3d_layer_10_1(&GLOBE_GRAPHICS_LAYER_CLASS_ID, &mut r, 1024, &mut refs)
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::InvalidData);
    assert_eq!(r.position(), 0);
    assert!(!refs.contains(601));
}

#[test]
fn full_v11_with_nested_child_legend_group_envelopes_and_truncation_rollback() {
    let mut child_bytes = Vec::new();
    child_bytes.extend(MAP_SERVER_IDENTIFY_SUBLAYER_CLASS_ID);
    child_bytes.extend(702_u32.to_le_bytes());
    write_sublayer_body(
        &mut child_bytes,
        2,
        "NestedChild",
        &SublayerOptions::default(),
    );

    let mut lg_bytes = Vec::new();
    write_empty_legend_group(&mut lg_bytes, 703, "LegendHdr");

    let mut env1 = Vec::new();
    write_envelope(&mut env1, 704);
    let mut env2 = Vec::new();
    write_backref(&mut env2, ENVELOPE_CLASS_ID, 704); // 同键回引

    // v8 未知扩展按声明长度保留
    let mut ext = Vec::new();
    ext.extend(1_i32.to_le_bytes()); // count = 1
    let payload = [0xAA_u8, 0xBB, 0xCC, 0xDD];
    ext.extend((payload.len() as u64).to_le_bytes());
    ext.extend(UNKNOWN_CLASS_ID);
    ext.extend(payload);

    let opts = SublayerOptions {
        sublayer_count: 1,
        sublayer_bytes: child_bytes,
        legend_group_count: 1,
        legend_group_bytes: lg_bytes,
        legend_item_bytes: None,
        env_ac_bytes: Some(env1),
        env_b0_bytes: Some(env2),
        long_array_count: 3,
        long_array_vals: vec![1, 2, 3],
        ext_bytes: Some(ext),
    };
    let bytes = container_with_sublayer(
        GLOBE_GRAPHICS_LAYER_CLASS_ID,
        MAP_SERVER_FIND_SUBLAYER_CLASS_ID,
        701,
        11,
        &opts,
    );

    // 正常完整读取
    let mut r = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let layer =
        read_graphics_3d_layer_10_1(&GLOBE_GRAPHICS_LAYER_CLASS_ID, &mut r, 1024, &mut refs)
            .unwrap();
    assert_eq!(r.position(), bytes.len());
    let sub = layer.associated_map_server_sublayer.unwrap();
    assert_eq!(sub.sublayers.len(), 1);
    match sub.sublayers[0].body.as_deref() {
        Some(MapServerSublayerChildBody10_1::MapServerSublayer(child)) => {
            assert_eq!(child.version, 2);
            assert_eq!(child.string_64, "NestedChild");
            assert_eq!(child.v2_only_short, Some(0x55AA_u16 as i16));
        }
        other => panic!("预期嵌套 MapServerBasicSublayer，得到 {other:?}"),
    }
    assert_eq!(sub.legend_groups.len(), 1);
    assert!(sub.envelope_ac.body.is_some());
    assert_eq!(
        sub.envelope_b0.entry,
        ObjectEntry10_1::BackReference {
            class_id: ENVELOPE_CLASS_ID,
            key: 704,
        }
    );
    assert_eq!(sub.extensions.as_ref().map(Vec::len), Some(1));

    // 逐字节截断必须失败且完整回滚游标与引用表
    for cut in 0..bytes.len() {
        let mut tr = Reader::new(&bytes[..cut]);
        let mut trefs = RefTable10_1::new();
        assert!(
            read_graphics_3d_layer_10_1(&GLOBE_GRAPHICS_LAYER_CLASS_ID, &mut tr, 1024, &mut trefs)
                .is_err(),
            "截断长度 {cut} 应当失败"
        );
        assert_eq!(tr.position(), 0, "截断长度 {cut} 游标未回滚");
        assert!(!trefs.contains(701), "截断长度 {cut} 登记表未回滚");
        assert!(!trefs.contains(702), "截断长度 {cut} 子图层登记未回滚");
    }
}

#[test]
fn negative_counts_skip_loops() {
    let mut ext = Vec::new();
    ext.extend((-1_i32).to_le_bytes());
    let opts = SublayerOptions {
        sublayer_count: -5,
        legend_group_count: -3,
        long_array_count: -2,
        ext_bytes: Some(ext),
        ..Default::default()
    };
    let bytes = container_with_sublayer(
        GRAPHICS_LAYER_3D_CLASS_ID,
        MAP_SERVER_BASIC_SUBLAYER_CLASS_ID,
        801,
        11,
        &opts,
    );
    let mut r = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let layer =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs).unwrap();
    assert_eq!(r.position(), bytes.len());
    let sub = layer.associated_map_server_sublayer.unwrap();
    assert_eq!(sub.sublayer_count, -5);
    assert!(sub.sublayers.is_empty());
    assert_eq!(sub.legend_group_count, -3);
    assert!(sub.legend_groups.is_empty());
    assert_eq!(sub.long_array_e0, Some((-2, vec![])));
    assert_eq!(sub.extensions.as_ref().map(Vec::len), Some(0));
}

#[test]
fn backref_validation_for_all_four_clsids_and_unsupported_slots_rollback() {
    // 1. 容器级回引：登记类覆盖伪造头部类
    for clsid in ALL_SUBLAYER_CLSIDS {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        write_utf16_string(&mut bytes, "G3D");
        bytes.resize(bytes.len() + 8, 0);
        write_backref(&mut bytes, UNKNOWN_CLASS_ID, 900);
        write_null(&mut bytes);
        bytes.extend(0_i32.to_le_bytes());

        let mut r = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        refs.register_new_class(900, clsid);
        let layer =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs)
                .unwrap();
        assert_eq!(
            layer.associated_layer,
            ObjectEntry10_1::BackReference {
                class_id: clsid,
                key: 900,
            }
        );

        // 只登记键时按头部类校验
        let mut key_only_bytes = 1_u16.to_le_bytes().to_vec();
        write_utf16_string(&mut key_only_bytes, "G3D");
        key_only_bytes.resize(key_only_bytes.len() + 8, 0);
        write_backref(&mut key_only_bytes, clsid, 901);
        write_null(&mut key_only_bytes);
        key_only_bytes.extend(0_i32.to_le_bytes());
        let mut kr = Reader::new(&key_only_bytes);
        let mut krefs = RefTable10_1::new();
        krefs.register(901);
        let layer2 =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut kr, 1024, &mut krefs)
                .unwrap();
        assert_eq!(
            layer2.associated_layer,
            ObjectEntry10_1::BackReference {
                class_id: clsid,
                key: 901,
            }
        );
    }

    // 2. ILegendItem 槽接受四种已支持类的回引
    for item_clsid in [
        HORIZONTAL_LEGEND_ITEM_CLASS_ID,
        HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID,
        NESTED_LEGEND_ITEM_CLASS_ID,
        VERTICAL_LEGEND_ITEM_CLASS_ID,
    ] {
        let mut li = Vec::new();
        write_backref(&mut li, UNKNOWN_CLASS_ID, 910);
        let opts = SublayerOptions {
            legend_item_bytes: Some(li),
            ..Default::default()
        };
        let bytes = container_with_sublayer(
            GRAPHICS_LAYER_3D_CLASS_ID,
            MAP_SERVER_BASIC_SUBLAYER_CLASS_ID,
            911,
            1,
            &opts,
        );
        let mut r = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        refs.register_new_class(910, item_clsid);
        let layer =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs)
                .unwrap();
        assert_eq!(
            layer
                .associated_map_server_sublayer
                .unwrap()
                .legend_item
                .entry,
            ObjectEntry10_1::BackReference {
                class_id: item_clsid,
                key: 910,
            }
        );
    }

    // 3. 未知 ILegendItem 新对象报错并完整回滚
    let mut bad_li = Vec::new();
    bad_li.extend(UNKNOWN_CLASS_ID);
    bad_li.extend(920_u32.to_le_bytes());
    let opts = SublayerOptions {
        legend_item_bytes: Some(bad_li),
        ..Default::default()
    };
    let bytes = container_with_sublayer(
        GRAPHICS_LAYER_3D_CLASS_ID,
        MAP_SERVER_BASIC_SUBLAYER_CLASS_ID,
        921,
        1,
        &opts,
    );
    let mut r = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let err = read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut r, 1024, &mut refs)
        .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Unsupported);
    assert_eq!(r.position(), 0);
    assert!(!refs.contains(921));
    assert!(!refs.contains(920));
}
