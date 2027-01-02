//! GlobeServerSubLayer、GlobeLegendInfo 与 LegendGroups 首次出现对象体的单元测试。

use super::*;
use crate::maps::map_object::MAP_CLASS_ID;

fn write_utf16_string(out: &mut Vec<u8>, s: &str) {
    let units: Vec<u16> = s.encode_utf16().chain(std::iter::once(0)).collect();
    out.extend(((units.len() * 2) as u32).to_le_bytes());
    for u in units {
        out.extend(u.to_le_bytes());
    }
}

fn write_legend_group_empty(out: &mut Vec<u8>, key: u32, heading: &str) {
    out.extend(LEGEND_GROUP_CLASS_ID);
    out.extend(key.to_le_bytes());
    out.extend(3_u16.to_le_bytes()); // version = 3
    out.extend((-1_i16).to_le_bytes()); // heading_short
    out.extend((-1_i16).to_le_bytes()); // editable_short (v >= 2)
    write_utf16_string(out, heading);
    out.extend(0_i32.to_le_bytes()); // class_count = 0
    out.extend(0_i16.to_le_bytes()); // trailing_short (v > 2)
}

/// 构造包含完整 GlobeServerSubLayer -> GlobeLegendInfo -> LegendGroups -> LegendGroup 的容器字节。
fn full_sublayer_fixture(
    class: [u8; 16],
    sub_ver: i16,
    info_ver: i16,
    groups_ver: i16,
    group_count: i32,
) -> (Vec<u8>, usize, usize, usize, usize) {
    let globe = class == GLOBE_GRAPHICS_LAYER_CLASS_ID;
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "");
    bytes.resize(bytes.len() + if globe { 4 } else { 8 }, 0);

    // GlobeServerSubLayer 新对象头 + 体
    bytes.extend(GLOBE_SERVER_SUB_LAYER_CLASS_ID);
    bytes.extend(101_u32.to_le_bytes());
    let sub_ver_off = bytes.len();
    bytes.extend(sub_ver.to_le_bytes());
    write_utf16_string(&mut bytes, "Sub");
    bytes.extend(7_i16.to_le_bytes());

    // GlobeLegendInfo 新对象头 + 体
    let info_off = bytes.len();
    bytes.extend(GLOBE_LEGEND_INFO_CLASS_ID);
    bytes.extend(102_u32.to_le_bytes());
    let info_ver_off = bytes.len();
    bytes.extend(info_ver.to_le_bytes());
    bytes.extend(42_i32.to_le_bytes());
    write_utf16_string(&mut bytes, "Layer");

    // LegendGroups 新对象头 + 体
    let groups_off = bytes.len();
    bytes.extend(LEGEND_GROUPS_CLASS_ID);
    bytes.extend(103_u32.to_le_bytes());
    let groups_ver_off = bytes.len();
    bytes.extend(groups_ver.to_le_bytes());
    bytes.extend(group_count.to_le_bytes());
    for i in 0..group_count.max(0) as usize {
        write_legend_group_empty(&mut bytes, 110 + i as u32, "Grp");
    }

    // 容器其余字段：空包络、0 元素、Globe 尾
    let tail_off = bytes.len();
    bytes.extend([0; 16]);
    bytes.extend(0_i32.to_le_bytes());
    if globe {
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend([0; 4]);
    }
    let _ = (info_off, groups_off, tail_off);
    (bytes, sub_ver_off, info_ver_off, groups_ver_off, tail_off)
}

#[test]
fn reads_first_occurrence_globe_server_sub_layer_full_chain() {
    for class in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        let (mut bytes, _, _, _, _) = full_sublayer_fixture(class, 1, 1, 1, 1);
        let end = bytes.len();
        bytes.push(0x5a);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();

        assert!(layer.associated_layer_body.is_none());
        assert!(layer.associated_globe_layer.is_none());
        let sub = layer.associated_globe_server_sub_layer.unwrap();
        assert_eq!(sub.version, 1);
        assert_eq!(sub.name, "Sub");
        assert_eq!(sub.short_field, 7);

        let info = sub.legend_info.body.unwrap();
        assert_eq!(info.version, 1);
        assert_eq!(info.layer_id, 42);
        assert_eq!(info.layer_name, "Layer");

        let groups = info.legend_groups.body.unwrap();
        assert_eq!(groups.version, 1);
        assert_eq!(groups.count, 1);
        assert_eq!(groups.groups.len(), 1);
        match &groups.groups[0] {
            LegendGroupSlot10_1::LegendGroup(g) => {
                assert_eq!(g.key, 110);
                assert_eq!(g.heading, "Grp");
                assert!(g.classes.is_empty());
            }
            other => panic!("预期 LegendGroup 新对象，实际 {other:?}"),
        }

        assert_eq!(
            refs.registered_class(101),
            Some(GLOBE_SERVER_SUB_LAYER_CLASS_ID)
        );
        assert_eq!(refs.registered_class(102), Some(GLOBE_LEGEND_INFO_CLASS_ID));
        assert_eq!(refs.registered_class(103), Some(LEGEND_GROUPS_CLASS_ID));
        assert_eq!(refs.registered_class(110), Some(LEGEND_GROUP_CLASS_ID));
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0x5a]);
    }
}

#[test]
fn signed_version_bounds_and_negative_legend_groups_count() {
    for class in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        // 原生均为有符号 <= 1，因此 -1/0/1 应通过；LegendGroups 负计数跳过循环。
        for ver in [-1_i16, 0, 1] {
            let (bytes, _, _, _, _) = full_sublayer_fixture(class, ver, ver, ver, -1);
            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(&bytes);
            let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            let sub = layer.associated_globe_server_sub_layer.unwrap();
            assert_eq!(sub.version, ver);
            let info = sub.legend_info.body.unwrap();
            assert_eq!(info.version, ver);
            let groups = info.legend_groups.body.unwrap();
            assert_eq!(groups.version, ver);
            assert_eq!(groups.count, -1);
            assert!(groups.groups.is_empty());
            assert_eq!(reader.remaining(), 0);
        }

        // 版本 2 在任一层都必须拒绝并回滚游标与引用表。
        let (base, sub_v, info_v, groups_v, _) = full_sublayer_fixture(class, 1, 1, 1, 0);
        for off in [sub_v, info_v, groups_v] {
            let mut bytes = base.clone();
            bytes[off..off + 2].copy_from_slice(&2_i16.to_le_bytes());
            let mut refs = RefTable10_1::new();
            refs.register(9);
            let before = refs.clone();
            let mut reader = Reader::new(&bytes);
            let err =
                read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::InvalidData);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn handles_null_and_backref_nested_slots() {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "");
    bytes.resize(bytes.len() + 8, 0); // Scene shorts
    bytes.extend(GLOBE_SERVER_SUB_LAYER_CLASS_ID);
    bytes.extend(201_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    write_utf16_string(&mut bytes, "S");
    bytes.extend(0_i16.to_le_bytes());
    bytes.extend(GLOBE_LEGEND_INFO_CLASS_ID);
    bytes.extend(202_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    write_utf16_string(&mut bytes, "L");
    bytes.extend(LEGEND_GROUPS_CLASS_ID);
    bytes.extend(203_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 16]); // Null LegendGroup
    bytes.extend(MAP_CLASS_ID); // 头部类伪装，由登记类决定
    bytes.extend(55_u32.to_le_bytes());
    bytes.extend([0; 16]); // 空包络
    bytes.extend(0_i32.to_le_bytes()); // 0 元素

    let mut refs = RefTable10_1::new();
    refs.register_new_class(55, LEGEND_GROUP_CLASS_ID);
    let mut reader = Reader::new(&bytes);
    let layer =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    let groups = layer
        .associated_globe_server_sub_layer
        .unwrap()
        .legend_info
        .body
        .unwrap()
        .legend_groups
        .body
        .unwrap();
    assert_eq!(groups.groups[0], LegendGroupSlot10_1::Null);
    assert_eq!(
        groups.groups[1],
        LegendGroupSlot10_1::BackReference {
            class_id: LEGEND_GROUP_CLASS_ID,
            key: 55
        }
    );
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn rolls_back_on_truncation_and_unsupported_nested_classes() {
    for class in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        let (bytes, sub_v, _, _, _) = full_sublayer_fixture(class, 1, 1, 1, 1);
        let mut refs = RefTable10_1::new();
        refs.register(7);
        let before = refs.clone();
        for end in sub_v..bytes.len() {
            let mut reader = Reader::new(&bytes[..end]);
            assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0, "截断位置 {end}");
            assert_eq!(refs, before);
        }

        // 在 LegendGroups 的 ILegendGroup 槽内放入未支持的新类
        let globe = class == GLOBE_GRAPHICS_LAYER_CLASS_ID;
        let mut bad = 1_u16.to_le_bytes().to_vec();
        write_utf16_string(&mut bad, "");
        bad.resize(bad.len() + if globe { 4 } else { 8 }, 0);
        bad.extend(GLOBE_SERVER_SUB_LAYER_CLASS_ID);
        bad.extend(301_u32.to_le_bytes());
        bad.extend(1_i16.to_le_bytes());
        write_utf16_string(&mut bad, "");
        bad.extend(0_i16.to_le_bytes());
        bad.extend(GLOBE_LEGEND_INFO_CLASS_ID);
        bad.extend(302_u32.to_le_bytes());
        bad.extend(1_i16.to_le_bytes());
        bad.extend(0_i32.to_le_bytes());
        write_utf16_string(&mut bad, "");
        bad.extend(LEGEND_GROUPS_CLASS_ID);
        bad.extend(303_u32.to_le_bytes());
        bad.extend(1_i16.to_le_bytes());
        bad.extend(1_i32.to_le_bytes());
        bad.extend(MAP_CLASS_ID);
        bad.extend(304_u32.to_le_bytes());
        let mut reader = Reader::new(&bad);
        let err = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
        assert_eq!(err.kind(), ErrorKind::Unsupported);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, before);
    }
}
