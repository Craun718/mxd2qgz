//! 组元素的投影：子元素使用自身几何；回引子元素与根级回引槽只在目标不是
//! 本布局已投影的元素时说明。
//!
//! 参考样本 `samples/测试底图.mxd` 没有组元素，合成 `/PageLayout`（`/Maps`
//! 沿用样本，根 Map 键 29）只覆盖代码契约，不代表格式已在目标软件中验证。

use mxd2qgz::maps::group_element::{GROUP_ELEMENT_CLASS_ID, GroupChild10_1};
use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1;
use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};
use mxd2qgz::model::LayoutItem;
use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
use mxd2qgz::objects::geometry::GeometryBody10_1;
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
}
