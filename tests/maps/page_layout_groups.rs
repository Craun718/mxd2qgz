//! 组元素的投影：子元素使用自身几何；回引子元素与根级回引槽只在目标不是
//! 本布局已投影的元素时说明；没有 QGIS 对应项的元素体逐个说明。
//!
//! 参考样本 `samples/测试底图.mxd` 没有组元素与三维、墨迹元素，合成
//! `/PageLayout`（`/Maps` 沿用样本，根 Map 键 29）只覆盖代码契约，不代表
//! 格式已在目标软件中验证。

use mxd2qgz::maps::group_element::{GROUP_ELEMENT_CLASS_ID, GroupChild10_1};
use mxd2qgz::maps::ink_graphic::INK_GRAPHIC_CLASS_ID;
use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};
use mxd2qgz::model::LayoutItem;
use mxd2qgz::objects::element_body::{
    ElementBody10_1, MULTIPATCH_ELEMENT_CLASS_ID, TEXT_3D_ELEMENT_CLASS_ID,
};
use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
use mxd2qgz::objects::geometry::{GeometryBody10_1, POINT_CLASS_ID};
use mxd2qgz::storage::class_id_hex;
use mxd2qgz::storage::object_refs::ObjectEntry10_1;
use std::io::Read;
use std::path::Path;

/// 样本 `/Maps` 的根 Map 键 29 对应数据框 0（见样本冒烟测试）。
const ROOT_MAP_KEY: u32 = 29;

fn entry(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

fn null_slot() -> Vec<u8> {
    vec![0; 16]
}

fn push_element(page: &mut Vec<u8>, element: &[u8]) {
    page.extend((element.len() as u32).to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(element);
}

/// 最小 Envelope 体：版本 3 + 4 个坐标 + int32 + 空空间参考。
fn envelope(coords: [f64; 4]) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    for value in coords {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(null_slot());
    bytes
}

fn base_frame() -> Vec<u8> {
    let mut bytes = 0_u16.to_le_bytes().to_vec();
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(null_slot());
    bytes.extend(0_u16.to_le_bytes());
    for _ in 0..2 {
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0; 4 + 16 + 16 + 16 + 2]);
    bytes
}

/// AfCore String 的空串：字节长度 2，只含终止零。
fn empty_string(bytes: &mut Vec<u8>) {
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend([0; 2]);
}

/// ElementProperties 共同前缀的空实例：版本 0、两个空串、旧 int32 与空
/// CustomProperty 槽（与三维容器研究测试的字节模式一致）。
fn empty_element_properties() -> Vec<u8> {
    let mut bytes = 0_u16.to_le_bytes().to_vec();
    for _ in 0..2 {
        empty_string(&mut bytes);
    }
    bytes.extend([0; 4 + 16]);
    bytes
}

/// MultiPatchElement：空属性、空填充符号、空几何槽与两个尾标量。
fn multi_patch_element(key: u32) -> Vec<u8> {
    let mut bytes = entry(&MULTIPATCH_ELEMENT_CLASS_ID, key);
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(empty_element_properties());
    bytes.extend(null_slot());
    bytes.extend(null_slot());
    bytes.extend((-17_i32).to_le_bytes());
    bytes.extend(7_u16.to_le_bytes());
    bytes
}

/// Text3DElement：与 MultiPatch 相同的前缀，几何为 Point 新对象，锚点回引
/// 该 Point；字符串、锚点短整型与首尾标量取任意位模式。
fn text_3d_element(key: u32) -> Vec<u8> {
    let mut bytes = entry(&TEXT_3D_ELEMENT_CLASS_ID, key);
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(empty_element_properties());
    bytes.extend(null_slot());
    bytes.extend(entry(&POINT_CLASS_ID, key + 100));
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(3.5_f64.to_le_bytes());
    bytes.extend(null_slot());
    bytes.extend((-8_i32).to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    for _ in 0..2 {
        empty_string(&mut bytes);
    }
    bytes.extend([4_u16, 5].into_iter().flat_map(u16::to_le_bytes));
    bytes.extend(entry(&POINT_CLASS_ID, key + 100));
    bytes.extend([0_u64, 10].into_iter().flat_map(u64::to_le_bytes));
    bytes.extend([-6_i32, 7, 8, 9].into_iter().flat_map(i32::to_le_bytes));
    bytes.extend([20_u64, 21].into_iter().flat_map(u64::to_le_bytes));
    bytes
}

/// InkGraphic 版本 0：内联点与折线体、标量、两个空串、空 SafeArray 与
/// 颜色、宽度、两个标志字节。内联几何体不带对象头也没有键，记录以
/// 几何类型字开头（点 1、折线 3）；点体声明长度 20，折线体 80。
fn ink_graphic_element(key: u32) -> Vec<u8> {
    let mut bytes = entry(&INK_GRAPHIC_CLASS_ID, key);
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(3.5_f64.to_le_bytes());
    bytes.extend(null_slot());
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(80_u32.to_le_bytes());
    bytes.extend(3_u32.to_le_bytes());
    for value in [2.0_f64, 3.0, 4.0, 5.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    for value in [2.0_f64, 3.0, 4.0, 5.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(null_slot());
    bytes.extend(7.25_f64.to_le_bytes());
    for _ in 0..2 {
        empty_string(&mut bytes);
    }
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend(0x1020_3040_u32.to_le_bytes());
    bytes.extend(0x5060_7080_u32.to_le_bytes());
    bytes.extend([0xaa, 0xbb]);
    bytes
}

/// 回引根 Map 的地图框，几何槽为给定范围的 Envelope 新对象。
fn map_frame_element(key: u32, coords: [f64; 4]) -> Vec<u8> {
    let mut bytes = entry(&MAP_FRAME_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(entry(
        &mxd2qgz::maps::map_object::MAP_CLASS_ID,
        ROOT_MAP_KEY,
    ));
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(500_f64.to_le_bytes());
    bytes.extend(null_slot());
    bytes.extend([0; 8]);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend(entry(&ENVELOPE_CLASS_ID, key + 100));
    bytes.extend(envelope(coords));
    bytes.extend(0x1020_3040_u32.to_le_bytes());
    bytes.extend(0x5060_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    for _ in 0..2 {
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0; 4 + 16]);
    bytes.extend([0; 32]);
    bytes.extend(0xffff_u16.to_le_bytes());
    bytes.extend(null_slot());
    bytes
}

/// 组元素：版本 >=3 时带 IGeometry 槽（空槽或 Envelope 新对象）。
fn group_element(
    key: u32,
    version: u16,
    children: &[Vec<u8>],
    geometry: Option<[f64; 4]>,
) -> Vec<u8> {
    let mut bytes = entry(&GROUP_ELEMENT_CLASS_ID, key);
    bytes.extend(version.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    for _ in 0..2 {
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0; 4 + 16]);
    bytes.extend((children.len() as u32).to_le_bytes());
    for child in children {
        bytes.extend(child);
    }
    if version >= 3 {
        match geometry {
            Some(coords) => {
                bytes.extend(entry(&ENVELOPE_CLASS_ID, key + 100));
                bytes.extend(envelope(coords));
            }
            None => bytes.extend(null_slot()),
        }
    }
    bytes.extend(base_frame());
    bytes
}

fn page_stream(elements: &[Vec<u8>]) -> Vec<u8> {
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend((elements.len() as u32).to_le_bytes());
    for element in elements {
        push_element(&mut page, element);
    }
    page
}

fn sample_maps() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(&path).expect("打开 OLE 复合文档");
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    maps
}

/// 合成流只有元素段、没有尾段；元素段须被完整消费且无停止。
fn parse(elements: &[Vec<u8>]) -> mxd2qgz::maps::mxd_maps::MapsParseReport10_1 {
    let page = page_stream(elements);
    let report = parse_mxd_streams_10_1(&sample_maps(), Some(&page))
        .expect("解析样本 /Maps 与合成 /PageLayout");
    let layout = report.page_layout.as_ref().expect("布局已解析");
    assert!(layout.stop.is_none(), "{:?}", layout.stop);
    assert_eq!(layout.consumed_elements as usize, elements.len());
    assert_eq!(layout.end_offset, page.len(), "{:?}", report.diagnostics);
    report
}

fn map_frames(report: &mxd2qgz::maps::mxd_maps::MapsParseReport10_1) -> Vec<(f64, f64, f64, f64)> {
    report
        .map
        .layout
        .as_ref()
        .expect("布局已投影")
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::MapFrame(frame) => Some((frame.x, frame.y, frame.width, frame.height)),
            _ => None,
        })
        .collect()
}

fn back_reference_notes(report: &mxd2qgz::maps::mxd_maps::MapsParseReport10_1) -> Vec<&str> {
    report
        .diagnostics
        .iter()
        .filter(|note| note.contains("回引键"))
        .map(String::as_str)
        .collect()
}

/// 没有 QGIS 布局对应项的元素说明。
fn counterpart_notes(report: &mxd2qgz::maps::mxd_maps::MapsParseReport10_1) -> Vec<&str> {
    report
        .diagnostics
        .iter()
        .filter(|note| note.contains("没有对应项"))
        .map(String::as_str)
        .collect()
}

#[test]
fn group_children_keep_their_own_geometry_and_projected_back_references_stay_silent() {
    let elements = vec![
        map_frame_element(31_101, [2.0, 2.0, 22.0, 17.0]),
        group_element(
            31_102,
            3,
            &[
                map_frame_element(31_103, [3.0, 3.0, 10.0, 10.0]),
                entry(&MAP_FRAME_CLASS_ID, 31_101),
                null_slot(),
            ],
            Some([0.0, 0.0, 1.0, 1.0]),
        ),
        entry(&MAP_FRAME_CLASS_ID, 31_103),
    ];
    let report = parse(&elements);
    let layout = report.page_layout.as_ref().expect("布局已解析");

    // 回引已读入的地图框得到同一实例，空槽保留为 Indirect(Null)。
    let [group] = layout.groups.as_slice() else {
        panic!("应有一个组：{:?}", layout.groups)
    };
    assert!(matches!(
        group.children.as_slice(),
        [
            GroupChild10_1::MapFrame(_),
            GroupChild10_1::Indirect(ObjectEntry10_1::BackReference { key: 31_101, .. }),
            GroupChild10_1::Indirect(ObjectEntry10_1::Null)
        ]
    ));
    let Some((_, Some(GeometryBody10_1::Envelope(bounds)))) = &group.geometry else {
        panic!("版本 3 的组应带几何槽：{:?}", group.geometry)
    };
    assert_eq!(bounds.coords, [0.0, 0.0, 1.0, 1.0]);

    let [(index, _, ObjectEntry10_1::BackReference { class_id, key })] =
        layout.indirect_elements.as_slice()
    else {
        panic!("根级回引条目不符：{:?}", layout.indirect_elements)
    };
    assert_eq!((*index, *class_id, *key), (2, MAP_FRAME_CLASS_ID, 31_103));

    // 子元素按自身几何投影，组几何 [0,0,1,1] 只是缓存，不参与。
    assert_eq!(
        map_frames(&report),
        [(2.0, 2.0, 20.0, 15.0), (3.0, 3.0, 7.0, 7.0)]
    );
    assert_eq!(report.map.layout.as_ref().unwrap().items.len(), 2);
    assert!(
        back_reference_notes(&report).is_empty(),
        "{:?}",
        report.diagnostics
    );
}

#[test]
fn back_references_to_objects_outside_the_projected_elements_are_reported() {
    // 键 1 是 /PageLayout 根：已登记但不是布局元素，IElement 查询得到空。
    let elements = vec![
        map_frame_element(31_101, [2.0, 2.0, 22.0, 17.0]),
        group_element(
            31_102,
            2,
            &[null_slot(), entry(&MAP_FRAME_CLASS_ID, 1)],
            None,
        ),
        entry(&MAP_FRAME_CLASS_ID, 1),
    ];
    let report = parse(&elements);
    let class = class_id_hex(&MAP_FRAME_CLASS_ID);
    assert_eq!(
        back_reference_notes(&report),
        [
            format!(
                "布局元素键 31102 未完整投影：组子元素槽回引键 1（类 {class}）\
                 不是本布局已投影的元素，未投影"
            ),
            format!(
                "布局：/PageLayout 元素 2 槽回引键 1（类 {class}）\
                 不是本布局已投影的元素，未投影"
            )
        ],
    );
    assert_eq!(map_frames(&report), [(2.0, 2.0, 20.0, 15.0)]);
}

#[test]
fn root_elements_without_a_qgis_counterpart_keep_their_bodies_and_are_reported() {
    // 地图框的包络新对象占用键 31_101 + 100，元素键取 31_3xx 以免被当成回引。
    let elements = vec![
        map_frame_element(31_101, [2.0, 2.0, 22.0, 17.0]),
        multi_patch_element(31_301),
        text_3d_element(31_302),
        ink_graphic_element(31_303),
        // 回引已说明的 MultiPatch：同一实例，不再重复说明。
        entry(&MULTIPATCH_ELEMENT_CLASS_ID, 31_301),
    ];
    let report = parse(&elements);
    let layout = report.page_layout.as_ref().expect("布局已解析");

    let [(first, multi_patch), (second, text_3d), (third, ink)] = layout.other_elements.as_slice()
    else {
        panic!("应保留三个元素体：{:?}", layout.other_elements)
    };
    assert_eq!((*first, *second, *third), (31_301, 31_302, 31_303));
    assert!(matches!(
        (multi_patch, text_3d, ink),
        (
            ElementBody10_1::MultiPatchElement(_),
            ElementBody10_1::Text3dElement(_),
            ElementBody10_1::InkGraphic(_)
        )
    ));
    assert!(matches!(
        layout.indirect_elements.as_slice(),
        [(4, _, ObjectEntry10_1::BackReference { key: 31_301, .. })]
    ));

    assert_eq!(map_frames(&report), [(2.0, 2.0, 20.0, 15.0)]);
    assert_eq!(report.map.layout.as_ref().unwrap().items.len(), 1);
    assert_eq!(
        counterpart_notes(&report),
        [
            "布局元素键 31301 未完整投影：MultiPatchElement 是三维图形容器的元素，QGIS 布局没有对应项",
            "布局元素键 31302 未完整投影：Text3DElement 是三维图形容器的文字元素，QGIS 布局没有对应项",
            "布局元素键 31303 未完整投影：InkGraphic 是墨迹元素，QGIS 布局没有对应项",
        ]
    );
    assert!(back_reference_notes(&report).is_empty());
}

#[test]
fn group_children_without_a_qgis_counterpart_are_reported_on_their_own_key() {
    let elements = vec![group_element(
        31_102,
        3,
        &[
            ink_graphic_element(31_303),
            // 组内回引同一墨迹元素：已说明，不再重复。
            entry(&INK_GRAPHIC_CLASS_ID, 31_303),
        ],
        None,
    )];
    let report = parse(&elements);
    let layout = report.page_layout.as_ref().expect("布局已解析");
    let [group] = layout.groups.as_slice() else {
        panic!("应有一个组：{:?}", layout.groups)
    };
    assert!(matches!(
        group.children.as_slice(),
        [
            GroupChild10_1::Element(31_303, _),
            GroupChild10_1::Indirect(ObjectEntry10_1::BackReference { key: 31_303, .. })
        ]
    ));
    assert!(report.map.layout.as_ref().unwrap().items.is_empty());
    assert_eq!(
        counterpart_notes(&report),
        ["布局元素键 31303 未完整投影：InkGraphic 是墨迹元素，QGIS 布局没有对应项"]
    );
}

#[test]
fn sample_layout_has_no_back_reference_notes() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(&path).expect("打开 OLE 复合文档");
    let mut read_stream = |name: &str| {
        let mut bytes = Vec::new();
        document
            .open_stream(name)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    };
    let maps = read_stream("/Maps");
    let page = read_stream("/PageLayout");
    let report = parse_mxd_streams_10_1(&maps, Some(&page)).expect("解析参考样本");
    let layout = report.page_layout.as_ref().expect("样本布局已解析");
    assert!(layout.stop.is_none(), "{:?}", layout.stop);
    assert!(
        back_reference_notes(&report).is_empty(),
        "{:?}",
        report.diagnostics
    );
    assert!(
        counterpart_notes(&report).is_empty(),
        "{:?}",
        report.diagnostics
    );
}
