//! Basemap 投影与组图层子层递归：可见性、正式子层顺序、准备结果内嵌 Map 的
//! 图层体复用，以及底图正式子层 / 组图层子条目回引共享引用表中已构造节点。

use super::map_legacy_version_dispatch::{map_v28_masking_suffix, map_with_version};
use mxd2qgz::maps::mxd_maps::parse_maps_10_1;

#[test]
fn projects_basemap_visibility_and_formal_sublayer_order() {
    use mxd2qgz::layers::basemap_layer::BASEMAP_LAYER_CLASS_ID;
    use mxd2qgz::layers::group_layer::GROUP_LAYER_CLASS_ID;
    use mxd2qgz::model::LayerNode;

    for visibility in [0_u16, 1, 0xffff] {
        let mut basemap = BASEMAP_LAYER_CLASS_ID.to_vec();
        basemap.extend(91_u32.to_le_bytes());
        basemap.extend(1_u16.to_le_bytes());
        basemap.extend(2_u32.to_le_bytes());
        basemap.extend(0_u16.to_le_bytes());
        basemap.extend(visibility.to_le_bytes());
        basemap.extend([0; 4 + 18]);
        basemap.extend(4_u32.to_le_bytes());
        for (key, name) in [(92_u32, b'Z'), (93, b'A')] {
            let mut group = GROUP_LAYER_CLASS_ID.to_vec();
            group.extend(key.to_le_bytes());
            group.extend(1_u16.to_le_bytes());
            group.extend(4_u32.to_le_bytes());
            group.extend(u16::from(name).to_le_bytes());
            group.extend([0; 2 + 6 + 16 + 4]);
            basemap.extend((group.len() as u32).to_le_bytes());
            basemap.extend(0_u32.to_le_bytes());
            basemap.extend(group);
        }
        basemap.extend([0; 8]); // 空的正式子图层条目。
        basemap.extend(20_u32.to_le_bytes());
        basemap.extend(0_u32.to_le_bytes());
        basemap.extend(GROUP_LAYER_CLASS_ID);
        basemap.extend(92_u32.to_le_bytes());

        let mut suffix = map_v28_masking_suffix(&[&basemap]);
        suffix.extend(0_u32.to_le_bytes());
        let (bytes, _) = map_with_version(28, &suffix);
        let report = parse_maps_10_1(&bytes).unwrap();
        assert!(report.confirmed_tail.is_some(), "{:?}", report.diagnostics);
        let [LayerNode::Group(group)] = report.map.frames[0].children.as_slice() else {
            panic!("底图应投影为单个图层组");
        };
        assert_eq!(group.visible, visibility != 0);
        let [
            LayerNode::Group(first),
            LayerNode::Group(second),
            LayerNode::Group(repeated),
        ] = group.children.as_slice()
        else {
            panic!("应保留两个正式子图层及回引");
        };
        assert_eq!(
            [
                first.name.as_str(),
                second.name.as_str(),
                repeated.name.as_str()
            ],
            ["Z", "A", "Z"]
        );
    }
}

#[test]
fn basemap_formal_reference_reuses_layer_from_prepare_map() {
    use mxd2qgz::layers::basemap_layer::BASEMAP_LAYER_CLASS_ID;
    use mxd2qgz::layers::group_layer::GROUP_LAYER_CLASS_ID;
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::model::LayerNode;

    let mut body = 6_u16.to_le_bytes().to_vec();
    body.extend(2_u32.to_le_bytes());
    body.extend([0; 2 + 6 + 18 + 16 + 16 + 16 + 2]);
    body.extend(1_i32.to_le_bytes());
    body.extend(2_u16.to_le_bytes());
    body.extend([0; 8 + 16]);
    body.extend(1_i32.to_le_bytes());
    body.extend(MAP_CLASS_ID);
    body.extend(73_u32.to_le_bytes());
    body.extend(18_u16.to_le_bytes());
    body.extend([2, 0, 0, 0, 0, 0].repeat(2));
    body.extend([0; 16 + 4]);
    body.extend(1_i32.to_le_bytes());
    body.extend(GROUP_LAYER_CLASS_ID);
    body.extend(74_u32.to_le_bytes());
    body.extend(1_u16.to_le_bytes());
    body.extend([2, 0, 0, 0, 0, 0]);
    body.extend([0; 6 + 16 + 4]);
    body.extend((-1_i32).to_le_bytes());
    body.extend([0; 16 + 4 + 32 + 8 + 16 + 4]);
    body.extend(0xffff_u16.to_le_bytes());
    body.extend([0; 2 + 8 + 2 + 4 + 16 + 12 + 32]);
    body.extend([0; 2 + 16 + 2 + 16 + 2 + 2 + 8]);
    body.extend([0; 4 + 4 + 2 + 8 + 4 + 8 + 2 + 16]);
    body.extend(1_i32.to_le_bytes());
    body.extend(20_u32.to_le_bytes());
    body.extend(0_u32.to_le_bytes());
    body.extend(GROUP_LAYER_CLASS_ID);
    body.extend(74_u32.to_le_bytes());

    let mut object = BASEMAP_LAYER_CLASS_ID.to_vec();
    object.extend(90_u32.to_le_bytes());
    object.extend(body);
    let mut suffix = map_v28_masking_suffix(&[&object]);
    suffix.extend(0_u32.to_le_bytes());
    let (bytes, _) = map_with_version(28, &suffix);
    let report = parse_maps_10_1(&bytes).unwrap();

    let [LayerNode::Group(basemap)] = report.map.frames[0].children.as_slice() else {
        panic!("应投影 Basemap 组");
    };
    let [LayerNode::Group(prepared)] = basemap.children.as_slice() else {
        panic!("正式列表应复用准备结果内嵌 Map 的图层体");
    };
    assert!(prepared.children.is_empty());
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|note| note.contains("无可投影的图层体"))
    );
}

#[test]
fn basemap_formal_reference_reuses_layer_defined_earlier_in_the_map() {
    use mxd2qgz::layers::basemap_layer::BASEMAP_LAYER_CLASS_ID;
    use mxd2qgz::layers::group_layer::GROUP_LAYER_CLASS_ID;
    use mxd2qgz::model::LayerNode;

    // 正式子层列表回引到同一图层列表中更早登记的 GroupLayer（键 80），
    // 该键不在底图局部的新对象体或准备结果里，只在共享引用表中。
    let mut top = GROUP_LAYER_CLASS_ID.to_vec();
    top.extend(80_u32.to_le_bytes());
    top.extend(1_u16.to_le_bytes());
    top.extend(4_u32.to_le_bytes());
    top.extend(u16::from(b'T').to_le_bytes());
    top.extend([0; 2 + 6 + 16 + 4]);

    let mut basemap = BASEMAP_LAYER_CLASS_ID.to_vec();
    basemap.extend(81_u32.to_le_bytes());
    basemap.extend(1_u16.to_le_bytes());
    basemap.extend(2_u32.to_le_bytes());
    basemap.extend(0_u16.to_le_bytes());
    basemap.extend(1_u16.to_le_bytes());
    basemap.extend([0; 4 + 18]);
    basemap.extend(1_u32.to_le_bytes());
    basemap.extend(20_u32.to_le_bytes());
    basemap.extend(0_u32.to_le_bytes());
    basemap.extend(GROUP_LAYER_CLASS_ID);
    basemap.extend(80_u32.to_le_bytes());

    let mut suffix = map_v28_masking_suffix(&[&top, &basemap]);
    suffix.extend(0_u32.to_le_bytes());
    let (bytes, _) = map_with_version(28, &suffix);
    let report = parse_maps_10_1(&bytes).unwrap();

    let [LayerNode::Group(top), LayerNode::Group(basemap)] =
        report.map.frames[0].children.as_slice()
    else {
        panic!(
            "应投影顶层图层与 Basemap 组：{:?}",
            report.map.frames[0].children
        );
    };
    assert_eq!(top.name, "T");
    let [LayerNode::Group(reused)] = basemap.children.as_slice() else {
        panic!("正式列表的回引应复用共享引用表中键 80 的图层节点");
    };
    assert_eq!(reused.name, "T");
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|note| note.contains("无可投影的图层体")),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn group_layer_back_reference_children_reuse_local_and_shared_nodes() {
    use mxd2qgz::layers::group_layer::GROUP_LAYER_CLASS_ID;
    use mxd2qgz::model::LayerNode;

    fn group(key: u32, name: u8, children: &[&[u8]]) -> Vec<u8> {
        let mut bytes = GROUP_LAYER_CLASS_ID.to_vec();
        bytes.extend(key.to_le_bytes());
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(4_u32.to_le_bytes());
        bytes.extend(u16::from(name).to_le_bytes());
        bytes.extend([0; 2 + 6 + 16]);
        bytes.extend((children.len() as u32).to_le_bytes());
        for child in children {
            bytes.extend(*child);
        }
        bytes
    }

    fn reference(key: u32) -> Vec<u8> {
        let mut bytes = GROUP_LAYER_CLASS_ID.to_vec();
        bytes.extend(key.to_le_bytes());
        bytes
    }

    // 版本 <11 的普通子条目：新对象后跟同键回引，再回引图层列表中更早
    // 登记的顶层图层（键 80，只在共享引用表中）。
    let inner = group(71, b'I', &[]);
    let outer = group(70, b'O', &[&inner, &reference(71), &reference(80)]);
    let top = group(80, b'T', &[]);

    let mut suffix = map_v28_masking_suffix(&[&top, &outer]);
    suffix.extend(0_u32.to_le_bytes());
    let (bytes, _) = map_with_version(28, &suffix);
    let report = parse_maps_10_1(&bytes).unwrap();

    let [LayerNode::Group(top), LayerNode::Group(outer)] = report.map.frames[0].children.as_slice()
    else {
        panic!("应投影两个顶层图层组：{:?}", report.map.frames[0].children);
    };
    assert_eq!(top.name, "T");
    assert!(top.children.is_empty());
    let names: Vec<&str> = outer
        .children
        .iter()
        .map(|child| match child {
            LayerNode::Group(group) => group.name.as_str(),
            LayerNode::Layer(_) => panic!("子节点应全为图层组"),
        })
        .collect();
    assert_eq!(names, ["I", "I", "T"]);
    for key in [71, 80] {
        assert!(
            report
                .diagnostics
                .iter()
                .any(|note| note.contains(&format!("组图层回引子图层（键 {key}）命中"))),
            "键 {key} 的回引应记录复用诊断：{:?}",
            report.diagnostics
        );
    }
}
