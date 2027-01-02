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

fn write_empty_patch(out: &mut Vec<u8>, class_id: [u8; 16], key: u32, name: &str) {
    out.extend(class_id);
    out.extend(key.to_le_bytes());
    out.extend(3_u16.to_le_bytes()); // Patch v3
    out.extend([0; 16]); // Null geometry
    write_utf16_string(out, name);
    out.extend(1_u16.to_le_bytes()); // PreserveAspectRatio
}

/// 构造包含完整 MapServerLegendGroups -> MapServerLegendGroup -> MapServerLegendClasses ->
/// MapServerLegendClass -> MapServerLegendPatch (LinePatch + AreaPatch) 的容器字节。
fn full_map_server_legend_fixture(
    class: [u8; 16],
    groups_ver: i16,
    group_ver: i16,
    classes_ver: i16,
    class_ver: i16,
    patch_ver: i16,
    count: i32,
) -> (Vec<u8>, usize, Vec<usize>) {
    let globe = class == GLOBE_GRAPHICS_LAYER_CLASS_ID;
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "");
    bytes.resize(bytes.len() + if globe { 4 } else { 8 }, 0);

    bytes.extend(GLOBE_SERVER_SUB_LAYER_CLASS_ID);
    bytes.extend(401_u32.to_le_bytes());
    let sub_ver_off = bytes.len();
    bytes.extend(1_i16.to_le_bytes());
    write_utf16_string(&mut bytes, "SubMS");
    bytes.extend(3_i16.to_le_bytes());

    bytes.extend(GLOBE_LEGEND_INFO_CLASS_ID);
    bytes.extend(402_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(99_i32.to_le_bytes());
    write_utf16_string(&mut bytes, "LayerMS");

    let mut ver_offsets = Vec::new();
    bytes.extend(MAP_SERVER_LEGEND_GROUPS_CLASS_ID);
    bytes.extend(403_u32.to_le_bytes());
    ver_offsets.push(bytes.len());
    bytes.extend(groups_ver.to_le_bytes());
    bytes.extend(count.to_le_bytes());

    for i in 0..count.max(0) as u32 {
        let base = 500 + i * 10;
        bytes.extend(MAP_SERVER_LEGEND_GROUP_CLASS_ID);
        bytes.extend(base.to_le_bytes());
        ver_offsets.push(bytes.len());
        bytes.extend(group_ver.to_le_bytes());
        write_utf16_string(&mut bytes, "GroupMS");

        bytes.extend(MAP_SERVER_LEGEND_CLASSES_CLASS_ID);
        bytes.extend((base + 1).to_le_bytes());
        ver_offsets.push(bytes.len());
        bytes.extend(classes_ver.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());

        bytes.extend(MAP_SERVER_LEGEND_CLASS_CLASS_ID);
        bytes.extend((base + 2).to_le_bytes());
        ver_offsets.push(bytes.len());
        bytes.extend(class_ver.to_le_bytes());
        write_utf16_string(&mut bytes, "Lbl");
        write_utf16_string(&mut bytes, "Desc");

        bytes.extend(MAP_SERVER_LEGEND_PATCH_CLASS_ID);
        bytes.extend((base + 3).to_le_bytes());
        ver_offsets.push(bytes.len());
        bytes.extend(patch_ver.to_le_bytes());
        bytes.extend(1.5_f64.to_le_bytes());
        bytes.extend(2.5_f64.to_le_bytes());
        bytes.extend(3.5_f64.to_le_bytes());
        write_empty_patch(&mut bytes, LINE_PATCH_CLASS_ID, base + 4, "LP");
        write_empty_patch(&mut bytes, AREA_PATCH_CLASS_ID, base + 5, "AP");

        bytes.extend([0; 16]); // Null ISymbol
    }

    bytes.extend([0; 16]); // 空包络
    bytes.extend(0_i32.to_le_bytes()); // 0 元素
    if globe {
        bytes.extend(0_i32.to_le_bytes());
        bytes.extend([0; 4]);
    }
    (bytes, sub_ver_off, ver_offsets)
}

#[test]
fn reads_map_server_legend_groups_full_chain() {
    for class in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        let (mut bytes, _, _) = full_map_server_legend_fixture(class, 1, 1, 1, 1, 1, 1);
        let end = bytes.len();
        bytes.push(0x7e);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();

        let info = layer
            .associated_globe_server_sub_layer
            .unwrap()
            .legend_info
            .body
            .unwrap();
        assert!(info.legend_groups.body.is_none());
        let ms_groups = info.map_server_legend_groups.unwrap();
        assert_eq!(ms_groups.version, 1);
        assert_eq!(ms_groups.count, 1);
        let grp = ms_groups.groups[0].body.as_ref().unwrap();
        assert_eq!(grp.heading, "GroupMS");
        let classes = grp.legend_classes.body.as_ref().unwrap();
        assert_eq!(classes.classes.len(), 1);
        let cls = classes.classes[0].body.as_ref().unwrap();
        assert_eq!(cls.label, "Lbl");
        assert_eq!(cls.description, "Desc");
        assert_eq!(cls.symbol, SymbolSlotFull10_1::Null);
        let patch = cls.legend_patch.body.as_ref().unwrap();
        assert_eq!(patch.values, [1.5, 2.5, 3.5]);
        assert_eq!(patch.line_patch.body.as_ref().unwrap().name, "LP");
        assert_eq!(patch.area_patch.body.as_ref().unwrap().name, "AP");

        assert_eq!(
            refs.registered_class(403),
            Some(MAP_SERVER_LEGEND_GROUPS_CLASS_ID)
        );
        assert_eq!(
            refs.registered_class(500),
            Some(MAP_SERVER_LEGEND_GROUP_CLASS_ID)
        );
        assert_eq!(
            refs.registered_class(501),
            Some(MAP_SERVER_LEGEND_CLASSES_CLASS_ID)
        );
        assert_eq!(
            refs.registered_class(502),
            Some(MAP_SERVER_LEGEND_CLASS_CLASS_ID)
        );
        assert_eq!(
            refs.registered_class(503),
            Some(MAP_SERVER_LEGEND_PATCH_CLASS_ID)
        );
        assert_eq!(reader.position(), end);
        assert_eq!(reader.read_bytes(1).unwrap(), &[0x7e]);
    }
}

#[test]
fn map_server_legend_version_bounds_and_rollback() {
    for class in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        // 负计数跳过循环，有符号版本 -1/0/1 全部通过。
        for ver in [-1_i16, 0, 1] {
            let (bytes, _, _) = full_map_server_legend_fixture(class, ver, ver, ver, ver, ver, -2);
            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(&bytes);
            let layer = read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap();
            let ms = layer
                .associated_globe_server_sub_layer
                .unwrap()
                .legend_info
                .body
                .unwrap()
                .map_server_legend_groups
                .unwrap();
            assert_eq!(ms.version, ver);
            assert_eq!(ms.count, -2);
            assert!(ms.groups.is_empty());
            assert_eq!(reader.remaining(), 0);
        }

        // 任一层版本 = 2 均拒绝并回滚。
        let (base, sub_v, ver_offsets) = full_map_server_legend_fixture(class, 1, 1, 1, 1, 1, 1);
        for off in ver_offsets {
            let mut bytes = base.clone();
            bytes[off..off + 2].copy_from_slice(&2_i16.to_le_bytes());
            let mut refs = RefTable10_1::new();
            refs.register(12);
            let before = refs.clone();
            let mut reader = Reader::new(&bytes);
            let err =
                read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).unwrap_err();
            assert_eq!(err.kind(), ErrorKind::InvalidData);
            assert_eq!(reader.position(), 0);
            assert_eq!(refs, before);
        }

        // 逐字节截断回滚。
        let mut refs = RefTable10_1::new();
        refs.register(12);
        let before = refs.clone();
        for end in sub_v..base.len() {
            let mut reader = Reader::new(&base[..end]);
            assert!(read_graphics_3d_layer_10_1(&class, &mut reader, 4096, &mut refs).is_err());
            assert_eq!(reader.position(), 0, "截断位置 {end}");
            assert_eq!(refs, before);
        }
    }
}

#[test]
fn map_server_legend_handles_backref_and_rejects_unsupported_symbol() {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "");
    bytes.resize(bytes.len() + 8, 0); // Scene
    bytes.extend(GLOBE_SERVER_SUB_LAYER_CLASS_ID);
    bytes.extend(601_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    write_utf16_string(&mut bytes, "S");
    bytes.extend(0_i16.to_le_bytes());
    bytes.extend(GLOBE_LEGEND_INFO_CLASS_ID);
    bytes.extend(602_u32.to_le_bytes());
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    write_utf16_string(&mut bytes, "L");
    // 头部类伪装，实际登记为 MapServerLegendGroups
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(77_u32.to_le_bytes());
    bytes.extend([0; 16]); // 空包络
    bytes.extend(0_i32.to_le_bytes()); // 0 元素

    let mut refs = RefTable10_1::new();
    refs.register_new_class(77, MAP_SERVER_LEGEND_GROUPS_CLASS_ID);
    let mut reader = Reader::new(&bytes);
    let layer =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    let entry = layer
        .associated_globe_server_sub_layer
        .unwrap()
        .legend_info
        .body
        .unwrap()
        .legend_groups
        .entry;
    assert_eq!(
        entry,
        ObjectEntry10_1::BackReference {
            class_id: MAP_SERVER_LEGEND_GROUPS_CLASS_ID,
            key: 77
        }
    );
    assert_eq!(reader.remaining(), 0);

    // MapServerLegendClass 的 ISymbol 槽遇到未支持类时必须报错并回滚。
    let (mut bad, _, _) =
        full_map_server_legend_fixture(GRAPHICS_LAYER_3D_CLASS_ID, 1, 1, 1, 1, 1, 1);
    // 替换尾部空包络前最后一个 Null ISymbol (16B) 为新对象头 (MAP_CLASS_ID + key=999)
    let sym_off = bad.len() - 16 - 4 - 16;
    bad.splice(
        sym_off..sym_off + 16,
        MAP_CLASS_ID.into_iter().chain(999_u32.to_le_bytes()),
    );
    let mut refs = RefTable10_1::new();
    refs.register(5);
    let before = refs.clone();
    let mut reader = Reader::new(&bad);
    let err =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap_err();
    assert_eq!(err.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, before);
}

fn write_empty_string(out: &mut Vec<u8>) {
    out.extend([2, 0, 0, 0, 0, 0]);
}

fn write_empty_group_layer_v11(out: &mut Vec<u8>) {
    out.extend(11_u16.to_le_bytes());
    write_empty_string(out);
    out.extend([0; 6 + 16]);
    out.extend(0_u32.to_le_bytes()); // 0 子图层
    out.extend([0; 2 + 16 + 8 + 4]);
    write_empty_string(out);
    out.extend([0; 2 + 16 + 2 + 6]);
}

fn write_minimal_ags_server_object_name(out: &mut Vec<u8>, key: u32, conn_key: u32, ps_key: u32) {
    let bstr = [1, 0, 0, 0, b'x', 0, 0, 0];
    out.extend(crate::layers::cache_tile_reader::AGS_SERVER_OBJECT_NAME);
    out.extend(key.to_le_bytes());
    out.extend(3_i16.to_le_bytes());
    out.extend(bstr.repeat(3));
    out.extend(crate::layers::cache_tile_reader::AGS_SERVER_CONNECTION_NAME);
    out.extend(conn_key.to_le_bytes());
    out.extend(2_i16.to_le_bytes());
    out.extend(crate::objects::property_set::PROPERTY_SET_CLASS_ID);
    out.extend(ps_key.to_le_bytes());
    out.extend(1_u16.to_le_bytes());
    out.extend(0_u32.to_le_bytes());
    write_empty_string(out);
    out.extend(bstr.repeat(3));
}

fn write_minimal_globe_layer_info(
    out: &mut Vec<u8>,
    key: u32,
    version: i16,
    nested_globe_graphics: Option<u32>,
) {
    out.extend(GLOBE_LAYER_INFO_CLASS_ID);
    out.extend(key.to_le_bytes());
    out.extend(version.to_le_bytes());
    out.extend(42_i32.to_le_bytes()); // layer_id
    write_utf16_string(out, "a");
    write_utf16_string(out, "b");
    write_utf16_string(out, "c");
    out.extend(1_i16.to_le_bytes()); // flag_28
    out.extend([0; 16]); // Null IEnvelope
    out.extend([0; 16]); // Null IFields
    write_utf16_string(out, "n34");
    out.extend([0; 102]); // scalars_a（含重复 +0x78 double）
    write_utf16_string(out, "a8");
    out.extend([0; 24]); // scalars_b
    write_utf16_string(out, "c8");
    if version > 1 {
        out.extend([1, 0, 2, 0, 3, 0, 0, 0]);
    }
    if version > 2 {
        out.extend(4_i16.to_le_bytes());
    }
    if version > 3 {
        if let Some(gl_key) = nested_globe_graphics {
            out.extend(1_i16.to_le_bytes());
            out.extend(GLOBE_GRAPHICS_LAYER_CLASS_ID);
            out.extend(gl_key.to_le_bytes());
            // 最小 GlobeGraphicsLayer v1
            out.extend(1_u16.to_le_bytes());
            write_utf16_string(out, "nested");
            out.extend([0; 4]); // short×2
            out.extend([0; 16]); // Null ILayer
            out.extend([0; 16]); // Null IEnvelope
            out.extend(0_i32.to_le_bytes()); // 0 元素
            out.extend(0_u32.to_le_bytes()); // 0 扩展
            out.extend([0; 4]); // 尾 short×2
        } else {
            out.extend(0_i16.to_le_bytes());
        }
    }
    if version > 4 {
        write_utf16_string(out, "v5");
    }
    if version > 5 {
        out.extend([5, 0, 0, 0, 6, 0, 0, 0, 7, 0, 0, 0, 8, 0, 0, 0]);
    }
    if version > 6 {
        out.extend(1.5_f64.to_le_bytes());
        out.extend(9_u32.to_le_bytes());
    }
    if version > 7 {
        out.extend(10_u32.to_le_bytes());
    }
}

fn full_globe_server_group_fixture(
    host_class: [u8; 16],
    group_ver: u16,
    info_ver: i16,
    nested_globe_graphics: Option<u32>,
) -> (Vec<u8>, usize, usize) {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "Host");
    if host_class == GRAPHICS_LAYER_3D_CLASS_ID {
        bytes.resize(bytes.len() + 8, 0);
    } else {
        bytes.resize(bytes.len() + 4, 0);
    }
    bytes.extend(GLOBE_SERVER_GROUP_LAYER_CLASS_ID);
    bytes.extend(801_u32.to_le_bytes());
    let group_ver_off = bytes.len();
    bytes.extend(group_ver.to_le_bytes());
    write_empty_group_layer_v11(&mut bytes);
    write_minimal_ags_server_object_name(&mut bytes, 802, 803, 804);
    let info_ver_off = bytes.len() + 20;
    write_minimal_globe_layer_info(&mut bytes, 805, info_ver, nested_globe_graphics);
    bytes.extend(11_i16.to_le_bytes());
    bytes.extend((-12_i16).to_le_bytes());
    // 父容器尾部
    bytes.extend([0; 16]); // Null IEnvelope
    bytes.extend(0_i32.to_le_bytes()); // 0 元素
    if host_class == GLOBE_GRAPHICS_LAYER_CLASS_ID {
        bytes.extend(0_u32.to_le_bytes()); // 0 扩展
        bytes.extend([0; 4]); // 尾 short×2
    }
    (bytes, group_ver_off, info_ver_off)
}

#[test]
fn reads_first_occurrence_globe_server_group_layer_in_both_hosts() {
    for host in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        let (bytes, _, _) = full_globe_server_group_fixture(host, 1, 8, Some(806));
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer = read_graphics_3d_layer_10_1(&host, &mut reader, 4096, &mut refs).unwrap();
        let grp = layer.associated_globe_server_group_layer.unwrap();
        assert_eq!(grp.version, 1);
        assert_eq!(grp.shorts, [11, -12]);
        assert!(grp.server_object_name.body.is_some());
        let info = grp.layer_info.body.unwrap();
        assert_eq!(info.version, 8);
        assert_eq!(info.layer_id, 42);
        assert_eq!(info.strings, ["a", "b", "c"]);
        assert_eq!(info.name_34, "n34");
        assert_eq!(info.string_a8, "a8");
        assert_eq!(info.string_c8, "c8");
        assert_eq!(info.v2_fields, Some((1, 2, 3)));
        assert_eq!(info.v3_short, Some(4));
        assert!(info.v4_graphics_layer.unwrap().body.is_some());
        assert_eq!(info.v5_string.as_deref(), Some("v5"));
        assert_eq!(info.v6_words, Some([5, 6, 7, 8]));
        assert_eq!(info.v7_fields, Some((1.5, 9)));
        assert_eq!(info.v8_word, Some(10));
        for k in 801..=806 {
            assert!(refs.contains(k), "对象键 {k} 应已登记");
        }
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn globe_server_group_layer_version_gates_and_truncation_rollback() {
    // 无符号版本门：仅接受 1，0/2/0xFFFF 均拒绝并回滚。
    for bad_ver in [0_u16, 2, 0xFFFF] {
        let (bytes, _, _) =
            full_globe_server_group_fixture(GRAPHICS_LAYER_3D_CLASS_ID, bad_ver, 1, None);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        refs.register(7);
        let before = refs.clone();
        let err =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
                .unwrap_err();
        assert_eq!(err.kind(), ErrorKind::InvalidData);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, before);
    }

    // GlobeLayerInfo 有符号版本门：-1/0/1/4(present=0) 通过，9 拒绝并回滚。
    for good_ver in [-1_i16, 0, 1, 4] {
        let (bytes, _, _) =
            full_globe_server_group_fixture(GRAPHICS_LAYER_3D_CLASS_ID, 1, good_ver, None);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
                .unwrap();
        let info = layer
            .associated_globe_server_group_layer
            .unwrap()
            .layer_info
            .body
            .unwrap();
        assert_eq!(info.version, good_ver);
        assert!(info.v4_graphics_layer.is_none());
        assert_eq!(reader.remaining(), 0);
    }
    let (bad_info, _, _) = full_globe_server_group_fixture(GRAPHICS_LAYER_3D_CLASS_ID, 1, 9, None);
    let mut reader = Reader::new(&bad_info);
    let mut refs = RefTable10_1::new();
    refs.register(7);
    let before = refs.clone();
    assert_eq!(
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, before);

    // 逐字节截断回滚。
    let (base, group_ver_off, _) =
        full_globe_server_group_fixture(GLOBE_GRAPHICS_LAYER_CLASS_ID, 1, 8, Some(806));
    let mut refs = RefTable10_1::new();
    refs.register(9);
    let before = refs.clone();
    for end in group_ver_off..base.len() {
        let mut reader = Reader::new(&base[..end]);
        assert!(
            read_graphics_3d_layer_10_1(
                &GLOBE_GRAPHICS_LAYER_CLASS_ID,
                &mut reader,
                4096,
                &mut refs
            )
            .is_err(),
            "截断位置 {end} 应失败"
        );
        assert_eq!(reader.position(), 0, "截断位置 {end}");
        assert_eq!(refs, before);
    }
}

#[test]
fn globe_server_group_layer_backref_and_unsupported_rollback() {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "");
    bytes.resize(bytes.len() + 8, 0); // Scene
    // 头部类伪装，实际登记为 GlobeServerGroupLayer
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(88_u32.to_le_bytes());
    bytes.extend([0; 16]); // 空包络
    bytes.extend(0_i32.to_le_bytes()); // 0 元素

    let mut refs = RefTable10_1::new();
    refs.register_new_class(88, GLOBE_SERVER_GROUP_LAYER_CLASS_ID);
    let mut reader = Reader::new(&bytes);
    let layer =
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap();
    assert_eq!(
        layer.associated_layer,
        ObjectEntry10_1::BackReference {
            class_id: GLOBE_SERVER_GROUP_LAYER_CLASS_ID,
            key: 88
        }
    );
    assert_eq!(reader.remaining(), 0);
}

fn write_empty_envelope_v1(out: &mut Vec<u8>, key: u32) {
    out.extend(ENVELOPE_CLASS_ID);
    out.extend(key.to_le_bytes());
    out.extend(1_u16.to_le_bytes()); // version = 1（仅 32 字节坐标，无 int32 与空间参考）
    out.extend([0; 32]); // xmin/ymin/xmax/ymax
}

fn write_child_group_layer_v11(out: &mut Vec<u8>, key: u32, extra_safe: bool) {
    let mut inner = Vec::new();
    inner.extend(crate::layers::group_layer::GROUP_LAYER_CLASS_ID);
    inner.extend(key.to_le_bytes());
    write_empty_group_layer_v11(&mut inner);
    if extra_safe {
        let len = inner.len() as u32;
        out.extend(len.to_le_bytes());
        out.extend(0_u32.to_le_bytes());
    }
    out.extend(inner);
}

fn full_globe_server_layer_fixture(
    host_class: [u8; 16],
    ver: i16,
    child_count: i32,
) -> (Vec<u8>, usize) {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    write_utf16_string(&mut bytes, "Host");
    bytes.resize(
        bytes.len()
            + if host_class == GRAPHICS_LAYER_3D_CLASS_ID {
                8
            } else {
                4
            },
        0,
    );
    bytes.extend(GLOBE_SERVER_LAYER_CLASS_ID);
    bytes.extend(901_u32.to_le_bytes());
    let ver_off = bytes.len();
    bytes.extend(ver.to_le_bytes());
    write_utf16_string(&mut bytes, "GlobeSvc");
    write_utf16_string(&mut bytes, "desc58");
    bytes.extend(77_i32.to_le_bytes());
    write_minimal_ags_server_object_name(&mut bytes, 902, 903, 904);
    bytes.extend([3_u8; 38]); // scalars_a
    write_utf16_string(&mut bytes, "str_b0");
    bytes.extend(1.25_f64.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // 0 extensions
    if ver > 1 {
        write_utf16_string(&mut bytes, "v2_str");
    }
    if ver > 2 {
        bytes.extend((-9_i16).to_le_bytes()); // v3_short
        bytes.extend(child_count.to_le_bytes());
        for i in 0..child_count.max(0) as u32 {
            write_child_group_layer_v11(&mut bytes, 910 + i, ver > 3);
        }
    }
    if ver >= 5 {
        write_empty_envelope_v1(&mut bytes, 905);
    }
    if ver >= 6 {
        write_minimal_globe_layer_info(&mut bytes, 906, 1, None);
        // GlobeLegendInfo v1 + 空 LegendGroups
        bytes.extend(GLOBE_LEGEND_INFO_CLASS_ID);
        bytes.extend(907_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(42_i32.to_le_bytes());
        write_utf16_string(&mut bytes, "Legend");
        bytes.extend(LEGEND_GROUPS_CLASS_ID);
        bytes.extend(908_u32.to_le_bytes());
        bytes.extend(1_i16.to_le_bytes());
        bytes.extend(0_i32.to_le_bytes());
    }
    // 父容器尾部
    bytes.extend([0; 16]); // Null IEnvelope
    bytes.extend(0_i32.to_le_bytes()); // 0 元素
    if host_class == GLOBE_GRAPHICS_LAYER_CLASS_ID {
        bytes.extend(0_u32.to_le_bytes()); // 0 扩展
        bytes.extend([0; 4]); // 尾 short×2
    }
    (bytes, ver_off)
}

#[test]
fn reads_first_occurrence_globe_server_layer_in_both_hosts() {
    for host in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        let (bytes, _) = full_globe_server_layer_fixture(host, 6, 1);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer = read_graphics_3d_layer_10_1(&host, &mut reader, 4096, &mut refs).unwrap();
        let gsl = layer.associated_globe_server_layer.unwrap();
        assert_eq!(gsl.version, 6);
        assert_eq!(gsl.name, "GlobeSvc");
        assert_eq!(gsl.string_58, "desc58");
        assert_eq!(gsl.long_54, 77);
        assert!(gsl.server_object_name.body.is_some());
        assert_eq!(gsl.scalars_a, [3_u8; 38]);
        assert_eq!(gsl.string_b0, "str_b0");
        assert_eq!(gsl.doubles_b8_c0, [1.25, 2.5]);
        assert_eq!(gsl.v2_string.as_deref(), Some("v2_str"));
        assert_eq!(gsl.v3_short, Some(-9));
        assert_eq!(gsl.v3_layer_count, Some(1));
        assert_eq!(gsl.v3_layers.len(), 1);
        assert!(gsl.v5_envelope.unwrap().body.is_some());
        assert_eq!(gsl.v6_layer_info.unwrap().body.unwrap().version, 1);
        assert_eq!(
            gsl.v6_legend_info.unwrap().body.unwrap().layer_name,
            "Legend"
        );
        for k in [901, 902, 903, 904, 905, 906, 907, 908, 910] {
            assert!(refs.contains(k), "对象键 {k} 应已登记");
        }
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn globe_server_layer_version_gates_negative_count_and_truncation_rollback() {
    // 有符号版本门：-1/0/1/2/3(普通LoadObject)/4(ExtraSafe)/5/6 通过。
    for (ver, count) in [
        (-1, 0),
        (0, 0),
        (1, 0),
        (2, 0),
        (3, 1),
        (3, -2),
        (4, 1),
        (5, 0),
    ] {
        let (bytes, _) = full_globe_server_layer_fixture(GRAPHICS_LAYER_3D_CLASS_ID, ver, count);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let layer =
            read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
                .unwrap();
        let gsl = layer.associated_globe_server_layer.unwrap();
        assert_eq!(gsl.version, ver);
        assert_eq!(gsl.v2_string.is_some(), ver > 1);
        assert_eq!(gsl.v3_short.is_some(), ver > 2);
        assert_eq!(
            gsl.v3_layers.len(),
            if ver > 2 { count.max(0) as usize } else { 0 }
        );
        assert_eq!(gsl.v5_envelope.is_some(), ver >= 5);
        assert!(gsl.v6_layer_info.is_none());
        assert!(gsl.v6_legend_info.is_none());
        assert_eq!(reader.remaining(), 0);
    }

    // 版本 7 拒绝并回滚。
    let (bad, _) = full_globe_server_layer_fixture(GRAPHICS_LAYER_3D_CLASS_ID, 7, 0);
    let mut reader = Reader::new(&bad);
    let mut refs = RefTable10_1::new();
    refs.register(5);
    let before = refs.clone();
    assert_eq!(
        read_graphics_3d_layer_10_1(&GRAPHICS_LAYER_3D_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap_err()
            .kind(),
        ErrorKind::InvalidData
    );
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, before);

    // 逐字节截断回滚。
    let (base, ver_off) = full_globe_server_layer_fixture(GLOBE_GRAPHICS_LAYER_CLASS_ID, 6, 1);
    let mut refs = RefTable10_1::new();
    refs.register(9);
    let before = refs.clone();
    for end in ver_off..base.len() {
        let mut reader = Reader::new(&base[..end]);
        assert!(
            read_graphics_3d_layer_10_1(
                &GLOBE_GRAPHICS_LAYER_CLASS_ID,
                &mut reader,
                4096,
                &mut refs
            )
            .is_err(),
            "截断位置 {end} 应失败"
        );
        assert_eq!(reader.position(), 0, "截断位置 {end}");
        assert_eq!(refs, before);
    }
}

#[test]
fn globe_server_layer_backref_in_both_hosts() {
    for host in [GRAPHICS_LAYER_3D_CLASS_ID, GLOBE_GRAPHICS_LAYER_CLASS_ID] {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        write_utf16_string(&mut bytes, "");
        bytes.resize(
            bytes.len()
                + if host == GRAPHICS_LAYER_3D_CLASS_ID {
                    8
                } else {
                    4
                },
            0,
        );
        bytes.extend(MAP_CLASS_ID); // 头部类伪装，由登记类覆盖
        bytes.extend(99_u32.to_le_bytes());
        bytes.extend([0; 16]);
        bytes.extend(0_i32.to_le_bytes());
        if host == GLOBE_GRAPHICS_LAYER_CLASS_ID {
            bytes.extend(0_u32.to_le_bytes());
            bytes.extend([0; 4]);
        }
        let mut refs = RefTable10_1::new();
        refs.register_new_class(99, GLOBE_SERVER_LAYER_CLASS_ID);
        let mut reader = Reader::new(&bytes);
        let layer = read_graphics_3d_layer_10_1(&host, &mut reader, 4096, &mut refs).unwrap();
        assert_eq!(
            layer.associated_layer,
            ObjectEntry10_1::BackReference {
                class_id: GLOBE_SERVER_LAYER_CLASS_ID,
                key: 99
            }
        );
        assert_eq!(reader.remaining(), 0);
    }
}
