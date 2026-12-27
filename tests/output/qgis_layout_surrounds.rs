//! 布局图例、比例尺、指北针的投影、写出与 QGIS API 读回测试。
//!
//! 参考样本 `samples/测试底图.mxd` 的 `/PageLayout` 没有 MapSurroundFrame
//! 元素（7 个根元素为 1 个地图框、5 个文本与 1 个占位），因此投影测试用
//! 合成流：`/Maps` 含一个根 Map（键 42），`/PageLayout` 含一个回引它的
//! 地图框与三个装饰框（图例、填充比例尺子类、指北针）。字段序依据
//! `docs/mxd-page-layout-surround-20261118.md` 与
//! `docs/mxd-10.1-legend-family.md`；合成输入只覆盖代码契约，不代表格式
//! 已在目标软件中验证。

use mxd2qgz::maps::map_object::MAP_CLASS_ID;
use mxd2qgz::maps::map_surround::LEGEND_CLASS_ID;
use mxd2qgz::maps::map_surround_family::{
    ALTERNATING_SCALEBAR_CLASS_ID, MARKER_NORTH_ARROW_CLASS_ID,
};
use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};
use mxd2qgz::maps::surround_frame::MAP_SURROUND_FRAME_CLASS_ID;
use mxd2qgz::model::*;
use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
use mxd2qgz::output::qgis::to_qgs;
use roxmltree::Document;
use std::io::Read;
use std::path::Path;

/// 本文件不含图片项；用空登记表调用四参数入口。
pub(crate) fn layout_xml_with_diagnostics(
    layout: Option<&Layout>,
    selected_frame: Option<usize>,
    frame_layers: &[Vec<mxd2qgz::output::qgis_frames::FrameLayerRef>],
) -> Result<mxd2qgz::output::qgis_layout::LayoutXml, String> {
    mxd2qgz::output::qgis_layout::layout_xml_with_diagnostics(
        layout,
        selected_frame,
        frame_layers,
        &mut mxd2qgz::output::qgis_symbols::ImageRegistry::default(),
    )
}

/// AfCore String：u32 字节长度（含终止零）+ UTF-16LE + 终止零。
pub(crate) fn string(text: &str) -> Vec<u8> {
    let payload: Vec<u8> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

pub(crate) fn null_slot() -> Vec<u8> {
    vec![0; 16]
}

pub(crate) fn entry(class_id: &[u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

/// 最小 Envelope 体：版本 3 + 4 个坐标 + int32 + 空空间参考。
pub(crate) fn envelope(coords: [f64; 4]) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    for value in coords {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(null_slot());
    bytes
}

/// MapSurround 族共同前缀（版本 3：名称 + IMap + short + 32 字节包络）。
pub(crate) fn common_prefix(name: &str, map_key: Option<u32>) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    bytes.extend(string(name));
    match map_key {
        Some(key) => bytes.extend(entry(&MAP_CLASS_ID, key)),
        None => bytes.extend(null_slot()),
    }
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend([0; 32]);
    bytes
}

/// Legend 体（版本 5，无条目）：共同前缀 + 空 ILegendFormat + 标题 + 尾段。
pub(crate) fn legend_body(name: &str, map_key: Option<u32>, title: &str) -> Vec<u8> {
    let mut bytes = 5_u16.to_le_bytes().to_vec();
    bytes.extend(common_prefix(name, map_key));
    bytes.extend(null_slot());
    bytes.extend(string(title));
    bytes.extend([0; 6]); // AutoAdd / AutoReorder / AutoVisibility
    bytes.extend(0xffff_u16.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes()); // 条目计数
    bytes.extend(0_u16.to_le_bytes()); // 版本 ≥3
    bytes.extend(0_u16.to_le_bytes()); // 版本 ≥4
    bytes.extend([0; 6]); // 版本 ≥5 的三个 short
    bytes.extend(4.0_f64.to_le_bytes());
    bytes
}

/// AlternatingScaleBar 体（自身 1、基类 1、中段 1、尾段 2；无符号对象）。
fn scalebar_body(
    name: &str,
    map_key: Option<u32>,
    divisions: u16,
    units: i32,
    unit_label: &str,
    division: f64,
) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes()); // 基类段版本
    bytes.extend(common_prefix(name, map_key));
    bytes.extend(division.to_le_bytes());
    bytes.extend(divisions.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes()); // DivisionsBeforeZero
    bytes.extend(2_u16.to_le_bytes()); // Subdivisions
    bytes.extend(units.to_le_bytes());
    bytes.extend(string(unit_label));
    bytes.extend(0_i32.to_le_bytes()); // UnitLabelPosition
    bytes.extend(3.0_f64.to_le_bytes()); // UnitLabelGap
    bytes.extend(null_slot()); // 标签符号
    bytes.extend(0_i32.to_le_bytes()); // LabelFrequency
    bytes.extend(0_i32.to_le_bytes()); // 基类版本 <2 读入即丢
    bytes.extend(0_i32.to_le_bytes()); // LabelPosition
    bytes.extend(2.0_f64.to_le_bytes()); // LabelGap
    bytes.extend(null_slot()); // 第二文本符号
    bytes.extend(1_u16.to_le_bytes()); // 中段版本
    bytes.extend(5.0_f64.to_le_bytes()); // BarHeight
    bytes.extend(null_slot()); // 填充符号 ×2
    bytes.extend(null_slot());
    bytes.extend(2_u16.to_le_bytes()); // 尾段版本
    bytes.extend(null_slot()); // 刻度符号 ×2
    bytes.extend(null_slot());
    bytes.extend(6.0_f64.to_le_bytes()); // DivisionMarkHeight
    bytes.extend(3.0_f64.to_le_bytes()); // SubdivisionMarkHeight
    bytes.extend(0_i32.to_le_bytes()); // MarkPosition
    bytes.extend(5_i32.to_le_bytes()); // MarkFrequency
    bytes
}

/// MarkerNorthArrow 体（自身 2、基类 1；无标记元素）。
fn north_arrow_body(name: &str, map_key: Option<u32>) -> Vec<u8> {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes()); // 基类版本
    bytes.extend(common_prefix(name, map_key));
    bytes.extend(12.0_f64.to_le_bytes()); // Size
    bytes.extend(0.0_f64.to_le_bytes()); // Angle
    bytes.extend(null_slot()); // IMarkerElement
    bytes
}

/// BaseFrameElement 最小体：几何空槽 + 属性 v0 + 边框/背景 + DraftMode。
pub(crate) fn base_frame() -> Vec<u8> {
    let mut bytes = 0_u16.to_le_bytes().to_vec(); // BaseFrameElement
    bytes.extend(0_u16.to_le_bytes()); // 几何基类
    bytes.extend(null_slot());
    bytes.extend(0_u16.to_le_bytes()); // ElementProperties
    for _ in 0..2 {
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0; 4 + 16 + 16 + 16 + 2]);
    bytes
}

/// MapSurroundFrame 元素（版本 2：bounds 为 IEnvelope）。
pub(crate) fn surround_element(
    key: u32,
    surround: &[u8],
    map_frame: &[u8],
    coords: [f64; 4],
) -> Vec<u8> {
    let mut bytes = entry(&MAP_SURROUND_FRAME_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(surround);
    bytes.extend(map_frame);
    let mut bound = entry(&ENVELOPE_CLASS_ID, key + 100);
    bound.extend(envelope(coords));
    bytes.extend(bound);
    bytes.extend(base_frame());
    bytes
}

/// MapFrame 元素（版本 2）回引根 Map。
///
/// 字段序与 `tests/maps/map_frame` 的 `frame_body(2)` 一致：IMap 槽 →
/// 范围设置（版本 <4）→ 两个空集合 → BaseFrameElement（几何版本 3 带
/// long/short）→ 属性 v0 → 边框/背景 → DraftMode → 阴影。
pub(crate) fn map_frame_element(key: u32, map_key: u32) -> Vec<u8> {
    let mut bytes = entry(&MAP_FRAME_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(entry(&MAP_CLASS_ID, map_key));
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(500_f64.to_le_bytes());
    bytes.extend(null_slot());
    bytes.extend([0; 8]); // 两个空集合
    bytes.extend(2_u16.to_le_bytes()); // BaseFrameElement
    bytes.extend(3_u16.to_le_bytes()); // 几何基类版本
    // 几何槽：Envelope 新对象（与样本地图框的矩形几何同义）。
    bytes.extend(entry(&ENVELOPE_CLASS_ID, key + 100));
    bytes.extend(envelope([2.0, 2.0, 22.0, 17.0]));
    bytes.extend(0x1020_3040_u32.to_le_bytes());
    bytes.extend(0x5060_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes()); // ElementProperties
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

pub(crate) fn push_element(page: &mut Vec<u8>, element: &[u8]) {
    page.extend((element.len() as u32).to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(element);
}

/// 样本 `/Maps` 的根 Map 键 29 对应数据框 0（见样本冒烟测试）。
pub(crate) const ROOT_MAP_KEY: u32 = 29;

/// 合成 `/PageLayout`：1 个回引根 Map 的地图框 + 3 个装饰框。
fn page_stream() -> Vec<u8> {
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(4_u32.to_le_bytes());
    // 对象键与样本 /Maps 共享登记表，取样本最高键（约 2238）之上的空段。
    push_element(&mut page, &map_frame_element(30_007, ROOT_MAP_KEY));
    push_element(
        &mut page,
        &surround_element(
            30_008,
            &{
                let mut legend = entry(&LEGEND_CLASS_ID, 30_009);
                legend.extend(legend_body("图例", Some(ROOT_MAP_KEY), "图例标题 <&>"));
                legend
            },
            &null_slot(),
            [23.0, 10.0, 28.0, 19.0],
        ),
    );
    push_element(
        &mut page,
        &surround_element(
            30_010,
            &{
                let mut scalebar = entry(&ALTERNATING_SCALEBAR_CLASS_ID, 30_011);
                scalebar.extend(scalebar_body("比例尺", None, 2, 9, "米", 500.0));
                scalebar
            },
            &entry(&MAP_FRAME_CLASS_ID, 30_007),
            [2.0, 1.0, 12.0, 2.0],
        ),
    );
    push_element(
        &mut page,
        &surround_element(
            30_012,
            &{
                let mut arrow = entry(&MARKER_NORTH_ARROW_CLASS_ID, 30_013);
                arrow.extend(north_arrow_body("指北针", Some(ROOT_MAP_KEY)));
                arrow
            },
            &null_slot(),
            [27.0, 17.0, 28.5, 19.5],
        ),
    );
    page
}

pub(crate) fn sample_maps() -> Vec<u8> {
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

fn parse_synthetic() -> mxd2qgz::maps::mxd_maps::MapsParseReport10_1 {
    mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&sample_maps(), Some(&page_stream()))
        .expect("解析样本 /Maps 与合成 /PageLayout")
}

fn legend(item: &LayoutItem) -> &LegendItem {
    match item {
        LayoutItem::Legend(item) => item,
        _ => panic!("应为图例，得到 {item:?}"),
    }
}

fn scalebar(item: &LayoutItem) -> &ScaleBarItem {
    match item {
        LayoutItem::ScaleBar(item) => item,
        _ => panic!("应为比例尺，得到 {item:?}"),
    }
}

fn north_arrow(item: &LayoutItem) -> &NorthArrowItem {
    match item {
        LayoutItem::NorthArrow(item) => item,
        _ => panic!("应为指北针，得到 {item:?}"),
    }
}

pub(crate) fn code_of(diagnostic: &str) -> &str {
    diagnostic
        .split_once(": ")
        .map_or(diagnostic, |(code, _)| code)
}

pub(crate) fn crs() -> CoordinateSystem {
    CoordinateSystem {
        definition: "EPSG:4326".into(),
        projected: None,
        unknown_fields: vec![],
    }
}

pub(crate) fn page() -> Option<PageSize> {
    Some(PageSize {
        width: 29.7,
        height: 21.0,
        unit: PageUnit::Centimeters,
    })
}

pub(crate) fn map_frame() -> MapFrameItem {
    MapFrameItem {
        name: "主图".into(),
        map_frame_index: Some(0),
        x: 2.0,
        y: 2.0,
        width: 20.0,
        height: 15.0,
        extent: Some(Extent {
            xmin: 0.,
            ymin: 0.,
            xmax: 10.,
            ymax: 7.5,
        }),
        crs: Some(crs()),
    }
}

fn legend_item() -> LegendItem {
    LegendItem {
        name: "图例".into(),
        x: 23.0,
        y: 10.0,
        width: 5.0,
        height: 9.0,
        map_frame_index: Some(0),
        title: Some("图例标题".into()),
        show_title: None,
        spacing: None,
    }
}

fn scalebar_item() -> ScaleBarItem {
    ScaleBarItem {
        name: "比例尺".into(),
        x: 2.0,
        y: 1.0,
        width: 10.0,
        height: 1.0,
        map_frame_index: Some(0),
        style: ScaleBarStyle::Bar(ScaleBarSegments {
            divisions_before_zero: Some(1),
            subdivisions: Some(2),
        }),
        divisions: Some(2),
        units: Some("esriMeters".into()),
        resolved_map_units: None,
        unit_label: Some("米".into()),
        division: Some(500.0),
        labels: None,
    }
}

fn north_arrow_item() -> NorthArrowItem {
    NorthArrowItem {
        name: "指北针".into(),
        x: 27.0,
        y: 17.0,
        width: 1.5,
        height: 2.5,
    }
}

pub(crate) fn layout(items: Vec<LayoutItem>) -> Layout {
    Layout {
        name: Some("布局".into()),
        page: page(),
        items,
    }
}

/// 投影：装饰框按 IMapSurround 体分派为三类元素；图例经装饰物自身的
/// IMap 回引、比例尺经 IMapFrame 回引 → 地图框 → IMap 槽解析到数据框 0。
#[test]
fn synthetic_surround_frames_project_to_layout_items() {
    let report = parse_synthetic();
    let layout = report
        .map
        .layout
        .as_ref()
        .unwrap_or_else(|| panic!("布局应投影：{:?}", report.diagnostics));
    let layout = layout;
    let parsed = report.page_layout.expect("页面布局应解析");
    assert_eq!(
        parsed.surround_frames.len(),
        3,
        "stop={:?} diagnostics={:?}",
        parsed.stop,
        report.diagnostics
    );
    let map_frames: Vec<_> = layout
        .items
        .iter()
        .filter(|item| matches!(item, LayoutItem::MapFrame(_)))
        .collect();
    assert_eq!(map_frames.len(), 1);
    let items: Vec<_> = layout
        .items
        .iter()
        .filter(|item| !matches!(item, LayoutItem::MapFrame(_)))
        .collect();
    assert_eq!(items.len(), 3);
    let item = legend(items[0]);
    assert_eq!(item.name, "图例");
    assert_eq!(item.map_frame_index, Some(0));
    assert_eq!(item.title.as_deref(), Some("图例标题 <&>"));
    assert_eq!(
        (item.x, item.y, item.width, item.height),
        (23.0, 10.0, 5.0, 9.0)
    );
    let item = scalebar(items[1]);
    assert_eq!(item.name, "比例尺");
    assert_eq!(
        item.map_frame_index,
        Some(0),
        "IMapFrame 回引 → 地图框 30007 → IMap 键 29 → 数据框 0"
    );
    assert_eq!(item.divisions, Some(2));
    assert_eq!(
        item.style,
        ScaleBarStyle::Bar(ScaleBarSegments {
            divisions_before_zero: Some(1),
            subdivisions: Some(2),
        })
    );
    assert_eq!(item.units.as_deref(), Some("esriMeters"));
    assert_eq!(item.unit_label.as_deref(), Some("米"));
    assert_eq!(item.division, Some(500.0));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("布局元素键 30010")
                && diagnostic.contains("零点左侧 1 段")
                && diagnostic.contains("MarkFrequency 5")),
        "{:?}",
        report.diagnostics
    );
    let item = north_arrow(items[2]);
    assert_eq!(item.name, "指北针");
    assert_eq!(
        (item.x, item.y, item.width, item.height),
        (27.0, 17.0, 1.5, 2.5)
    );
    let diagnostics = report
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.contains("布局"))
        .cloned()
        .collect::<Vec<_>>();
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("图例 1，比例尺 1，指北针 1")),
        "{diagnostics:?}"
    );
}

/// 样本 `/PageLayout` 没有 MapSurroundFrame：三类元素均不出现，计数为 0。
#[test]
fn sample_layout_has_no_surround_items() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(&path).expect("打开 OLE 复合文档");
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    let mut page = Vec::new();
    document
        .open_stream("/PageLayout")
        .unwrap()
        .read_to_end(&mut page)
        .unwrap();
    let report = mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&maps, Some(&page)).unwrap();
    let layout = report.map.layout.expect("布局应投影");
    assert!(layout.items.iter().all(|item| !matches!(
        item,
        LayoutItem::Legend(_) | LayoutItem::ScaleBar(_) | LayoutItem::NorthArrow(_)
    )));
    assert!(report.page_layout.unwrap().surround_frames.is_empty());
}

/// 写出：三类元素的 XML 类型、绑定 uuid、单位与分划数；地图项带 uuid。
#[test]
fn surround_items_write_xml_bound_to_map_item() {
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![
            LayoutItem::MapFrame(map_frame()),
            LayoutItem::Legend(legend_item()),
            LayoutItem::ScaleBar(scalebar_item()),
            LayoutItem::NorthArrow(north_arrow_item()),
        ])),
        Some(0),
        &[],
    )
    .unwrap();
    let wrapped = format!("<root>{}</root>", rendered.xml.unwrap());
    let document = Document::parse(&wrapped).unwrap();
    let items: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem"))
        .collect();
    let map = &items
        .iter()
        .find(|node| node.attribute("type") == Some("65639"))
        .unwrap();
    let map_uuid = map.attribute("uuid").expect("地图项应写出 uuid");
    assert!(map_uuid.starts_with("{5d2a7b1c-0000-4000-8000-"));
    let legend = items
        .iter()
        .find(|node| node.attribute("type") == Some("65642"))
        .unwrap();
    assert_eq!(legend.attribute("map_uuid"), Some(map_uuid));
    assert_eq!(legend.attribute("syncMode"), Some("AllProjectLayers"));
    assert_eq!(legend.attribute("title"), Some("图例标题"));
    assert_eq!(legend.attribute("resizeToContents"), Some("0"));
    // 23 cm → 230 mm；顶边 21 − (10 + 9) = 2 cm → 20 mm。
    assert_eq!(legend.attribute("position"), Some("230,20,mm"));
    assert_eq!(legend.attribute("size"), Some("50,90,mm"));
    let scalebar = items
        .iter()
        .find(|node| node.attribute("type") == Some("65646"))
        .unwrap();
    assert_eq!(scalebar.attribute("mapUuid"), Some(map_uuid));
    assert_eq!(scalebar.attribute("unitType"), Some("meters"));
    assert_eq!(scalebar.attribute("unitLabelString"), Some("米"));
    assert_eq!(scalebar.attribute("numSegments"), Some("1"));
    assert_eq!(scalebar.attribute("numSegmentsLeft"), Some("1"));
    assert_eq!(scalebar.attribute("numSubdivisions"), Some("2"));
    assert_eq!(scalebar.attribute("segmentSizeMode"), Some("0"));
    assert_eq!(scalebar.attribute("numUnitsPerSegment"), Some("500"));
    assert_eq!(scalebar.attribute("numMapUnitsPerScaleBarUnit"), Some("1"));
    assert_eq!(scalebar.attribute("position"), Some("20,190,mm"));
    let arrow = items
        .iter()
        .find(|node| node.attribute("type") == Some("65640"))
        .unwrap();
    assert_eq!(
        arrow.attribute("file"),
        Some(":/images/north_arrows/layout_default_north_arrow.svg")
    );
    assert_eq!(arrow.attribute("mode"), Some("2"));
    assert_eq!(arrow.attribute("northMode"), Some("0"));
    assert_eq!(arrow.attribute("position"), Some("270,15,mm"));
    assert_eq!(arrow.attribute("size"), Some("15,25,mm"));
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|diagnostic| code_of(diagnostic))
        .collect();
    assert!(
        !codes.contains(&"layout-surround-partial"),
        "固定分划完整写出时不应再报部分写出：{codes:?}"
    );
    assert!(
        !codes.contains(&"layout-item-outside-page"),
        "页面内的元素不应报越界：{codes:?}"
    );
}

/// 缺字段：无关联数据框或指向不存在的地图项时不写绑定并诊断；源单位
/// 无 QGIS 对应时不写 unitType；标题为空时不写 title。
#[test]
fn missing_binding_units_and_title_report_partial() {
    let mut orphan = legend_item();
    orphan.map_frame_index = Some(3);
    let mut unbound = scalebar_item();
    unbound.map_frame_index = None;
    unbound.units = Some("esriYards".into());
    unbound.unit_label = None;
    let mut untitled = legend_item();
    untitled.map_frame_index = None;
    untitled.title = Some(String::new());
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![
            LayoutItem::Legend(orphan),
            LayoutItem::ScaleBar(unbound),
            LayoutItem::Legend(untitled),
        ])),
        Some(0),
        &[],
    )
    .unwrap();
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|diagnostic| code_of(diagnostic))
        .collect();
    // 图例 0（指向不存在的地图项）、比例尺 1（无关联、单位无对应、分划未换算）、
    // 图例 2（无关联）。
    assert_eq!(
        codes
            .iter()
            .filter(|code| **code == "layout-surround-partial")
            .count(),
        5
    );
    let xml = rendered.xml.unwrap();
    assert!(!xml.contains("map_uuid=") && !xml.contains("mapUuid="));
    assert!(!xml.contains("unitType="));
    // 第 2 项（序号 2）是空标题图例；第 0 项仍有标题。
    let mut legends = xml.split("type=\"65642\"");
    legends.next();
    let titled = legends.next().expect("图例 0");
    let untitled = legends.next().expect("图例 2");
    assert!(titled.contains("title="));
    assert!(!untitled.contains("title="));
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("指向数据框 3"))
    );
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("没有关联数据框"))
    );
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("esriYards"))
    );
}

/// 越界诊断：源几何超出页面时报 `layout-item-outside-page`，位置按源值
/// 写出；页面未知时不检查。
#[test]
fn outside_page_is_reported_without_changing_position() {
    let mut below = map_frame();
    below.y = 29.786;
    let mut beyond = north_arrow_item();
    beyond.x = -0.5;
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![
            LayoutItem::MapFrame(below),
            LayoutItem::NorthArrow(beyond),
            LayoutItem::Legend(legend_item()),
        ])),
        Some(0),
        &[],
    )
    .unwrap();
    let outside: Vec<_> = rendered
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.starts_with("layout-item-outside-page"))
        .collect();
    assert_eq!(outside.len(), 2, "{:?}", rendered.diagnostics);
    assert!(outside[0].contains("布局项 0 "));
    assert!(outside[1].contains("布局项 1 "));
    let xml = rendered.xml.unwrap();
    // 21 − (29.786 + 15) = −23.786 cm → −237.86 mm，位置不改写。
    let map_positions: Vec<_> = xml
        .match_indices("type=\"65639\"")
        .map(|(at, _)| xml[at..].split('"').nth(1).unwrap_or("").to_owned())
        .collect();
    assert!(
        xml.contains("position=\"20,-237.86,mm\""),
        "地图项位置应保留源值：{map_positions:?} / {xml}"
    );
    let unknown_page = layout_xml_with_diagnostics(
        Some(&Layout {
            name: None,
            page: None,
            items: vec![LayoutItem::NorthArrow(north_arrow_item())],
        }),
        Some(0),
        &[],
    )
    .unwrap();
    assert!(
        !unknown_page
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.starts_with("layout-item-outside-page"))
    );
}

/// 无效位置的装饰项被跳过并计入 `layout-item-skipped`。
#[test]
fn invalid_surround_position_is_skipped() {
    let mut item = scalebar_item();
    item.width = f64::NAN;
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![LayoutItem::ScaleBar(item)])),
        Some(0),
        &[],
    )
    .unwrap();
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.starts_with("layout-item-skipped: 比例尺 0"))
    );
    assert!(!rendered.xml.as_ref().unwrap().contains("type=\"65646\""));
}

/// 源单位为「地图单位」时 Division 直接写为固定分划，不附分划诊断；
/// 分划无效时退回适应宽度并诊断。
#[test]
fn map_unit_scalebar_writes_fixed_division() {
    let mut item = scalebar_item();
    item.units = Some("esriUnknownUnits".into());
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![LayoutItem::ScaleBar(item)])),
        Some(0),
        &[],
    )
    .unwrap();
    let xml = rendered.xml.unwrap();
    assert!(xml.contains("unitType=\"unknown\""));
    assert!(xml.contains("segmentSizeMode=\"0\""));
    assert!(xml.contains("numUnitsPerSegment=\"500\""));
    assert!(xml.contains("numMapUnitsPerScaleBarUnit=\"1\""));
    assert!(
        !rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("分划")),
        "{:?}",
        rendered.diagnostics
    );

    let mut item = scalebar_item();
    item.units = Some("esriUnknownUnits".into());
    item.division = Some(0.0);
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![LayoutItem::ScaleBar(item)])),
        Some(0),
        &[],
    )
    .unwrap();
    assert!(
        rendered
            .xml
            .as_ref()
            .unwrap()
            .contains("segmentSizeMode=\"1\"")
    );
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("分划长度未读到"))
    );
}

/// 标题含 XML 1.0 非法字符时跳过标题并诊断，其余属性照常写出。
#[test]
fn invalid_legend_title_is_reported() {
    let mut item = legend_item();
    item.title = Some("\u{1}".into());
    let rendered =
        layout_xml_with_diagnostics(Some(&layout(vec![LayoutItem::Legend(item)])), Some(0), &[])
            .unwrap();
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.starts_with("layout-xml-invalid-char"))
    );
    assert!(!rendered.xml.as_ref().unwrap().contains("title="));
}

/// 经 `to_qgs` 写出完整工程：三类元素进入 `<Layouts>`，诊断码经登记表保留。
#[test]
fn project_write_includes_surround_items() {
    let map = Map {
        name: None,
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: vec![],
            crs: Some(crs()),
            extent: None,
            unknown_fields: vec![],
        }],
        layout: Some(layout(vec![
            LayoutItem::MapFrame(map_frame()),
            LayoutItem::Legend(legend_item()),
            LayoutItem::ScaleBar(scalebar_item()),
            LayoutItem::NorthArrow(north_arrow_item()),
        ])),
        unknown_fields: vec![],
    };
    let rendered = to_qgs(
        &map,
        &mxd2qgz::output::qgis::WriteOptions::new("/tmp/source"),
        "/tmp/output",
    )
    .unwrap();
    for item_type in ["65642", "65646", "65640"] {
        assert!(
            rendered.xml.contains(&format!("type=\"{item_type}\"")),
            "缺少布局项类型 {item_type}"
        );
    }
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect();
    assert!(
        !codes.contains(&"layout-surround-partial"),
        "固定分划完整写出时不应再报部分写出：{codes:?}"
    );
    assert!(
        !codes.contains(&"style-diagnostic"),
        "布局诊断码应全部登记：{codes:?}"
    );
}

/// QGIS API 实测：写出的图例、比例尺、指北针能被 `QgsProject.read()` 读回，
/// 类型、绑定、标题、单位与分划数与模型一致，并且三者在渲染页上有像素。
/// 运行 `cargo test --test output qgis_api -- --ignored --nocapture`。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_surround_items() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis");
    let map = Map {
        name: None,
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: vec![LayerNode::Layer(Layer {
                name: "points".into(),
                source_offset: None,
                visible: true,
                kind: LayerKind::Vector,
                source: Some(DataSource {
                    provider: Some("Shapefile".into()),
                    path: Some("data/points.shp".into()),
                    connection: None,
                    workspace_factory: None,
                    unknown_fields: vec![],
                }),
                raster_band_sources: vec![],
                drawing: None,
                raster_drawing: None,
                labeling: None,
                crs: Some(crs()),
                extent: Some(Extent {
                    xmin: 0.,
                    ymin: 0.,
                    xmax: 10.,
                    ymax: 10.,
                }),
                unknown_fields: vec![],
            })],
            crs: Some(crs()),
            extent: Some(Extent {
                xmin: 0.,
                ymin: 0.,
                xmax: 10.,
                ymax: 10.,
            }),
            unknown_fields: vec![],
        }],
        layout: Some(layout(vec![
            LayoutItem::MapFrame(map_frame()),
            LayoutItem::Legend(legend_item()),
            LayoutItem::ScaleBar(scalebar_item()),
            LayoutItem::NorthArrow(north_arrow_item()),
        ])),
        unknown_fields: vec![],
    };
    mxd2qgz::output::qgis::write_project(
        &map,
        &temp.path().join("surrounds.qgs"),
        &mxd2qgz::output::qgis::WriteOptions::new(fixtures.to_str().unwrap()),
    )
    .unwrap();
    let script = temp.path().join("verify_layout_surrounds.py");
    std::fs::write(
        &script,
        include_str!("../fixtures/qgis/verify_layout_surrounds.py"),
    )
    .unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(temp.path().join("surrounds.qgs"))
        .env("QT_QPA_PLATFORM", "offscreen")
        .env("QGIS_CUSTOM_CONFIG_PATH", temp.path().join("qgis-config"))
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    print!("{}", String::from_utf8_lossy(&result.stdout));
}

/// 填充比例尺子类的 DivisionsBeforeZero 与 Subdivisions 按 ScaleLine 同一裁决
/// 投影（10.1 putter 与 MarkFrequency）。
#[test]
fn bar_scalebar_segments_follow_scale_line_rules() {
    let custom_bar =
        |key: u32, divisions: u16, before_zero: u16, subdivisions: u16, mark_frequency: i32| {
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(1_u16.to_le_bytes()); // 基类段版本
            bytes.extend(common_prefix("比例尺", Some(ROOT_MAP_KEY)));
            bytes.extend(500.0_f64.to_le_bytes()); // Division
            bytes.extend(divisions.to_le_bytes());
            bytes.extend(before_zero.to_le_bytes());
            bytes.extend(subdivisions.to_le_bytes());
            bytes.extend(9_i32.to_le_bytes()); // esriMeters
            bytes.extend(string("米"));
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes.extend(null_slot());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes.extend(null_slot());
            bytes.extend(1_u16.to_le_bytes()); // 中段版本
            bytes.extend(5.0_f64.to_le_bytes()); // BarHeight
            bytes.extend(null_slot());
            bytes.extend(null_slot());
            bytes.extend(2_u16.to_le_bytes()); // 尾段版本
            bytes.extend(null_slot());
            bytes.extend(null_slot());
            bytes.extend(6.0_f64.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes()); // MarkPosition
            bytes.extend(mark_frequency.to_le_bytes());
            let mut surround = entry(&ALTERNATING_SCALEBAR_CLASS_ID, key + 1);
            surround.extend(bytes);
            surround_element(key, &surround, &null_slot(), [2.0, 1.0, 12.0, 2.0])
        };
    let rows = [
        // 负 DivisionsBeforeZero 钳 0；MF 6 且细分 3 → numSubdivisions=3。
        (
            3,
            0xffff,
            3,
            6,
            Some(0),
            Some(3),
            Some("DivisionsBeforeZero 源值 -1 为负"),
        ),
        // DivisionsBeforeZero > Divisions；MF 4 → numSubdivisions=2。
        (
            3,
            5,
            1,
            4,
            Some(5),
            Some(2),
            Some("DivisionsBeforeZero 5 大于 Divisions 3"),
        ),
        // MF 0 → 不细分。
        (3, 0, 4, 0, Some(0), Some(0), Some("MarkFrequency 为 0")),
        // 负 Subdivisions + MF 6 → 0。
        (3, 0, 0xffff, 6, Some(0), Some(0), None),
        // MF 5 且 Subdivisions 1 (< 2) → 0。
        (3, 0, 1, 5, Some(0), Some(0), None),
    ];
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(((rows.len() + 1) as u32).to_le_bytes());
    push_element(&mut page, &map_frame_element(30_007, ROOT_MAP_KEY));
    for (index, &(divisions, before_zero, subdivisions, freq, ..)) in rows.iter().enumerate() {
        let key = 30_200 + index as u32 * 200;
        push_element(
            &mut page,
            &custom_bar(key, divisions, before_zero, subdivisions, freq),
        );
    }
    let report = mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&sample_maps(), Some(&page))
        .expect("解析样本 /Maps 与合成 Bar 比例尺");
    let layout = report.map.layout.expect("布局应投影");
    let bars: Vec<_> = layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::ScaleBar(bar) => Some(bar),
            _ => None,
        })
        .collect();
    assert_eq!(bars.len(), rows.len());
    for (index, (bar, &(_, _, _, _, left, subs, note_fragment))) in
        bars.iter().zip(&rows).enumerate()
    {
        let key = 30_200 + index as u32 * 200;
        assert_eq!(
            bar.style,
            ScaleBarStyle::Bar(ScaleBarSegments {
                divisions_before_zero: left,
                subdivisions: subs,
            }),
            "第 {index} 行键 {key}"
        );
        if let Some(fragment) = note_fragment {
            assert!(
                report
                    .diagnostics
                    .iter()
                    .any(|d| d.contains(&format!("布局元素键 {key} ")) && d.contains(fragment)),
                "第 {index} 行键 {key} 缺少说明 {fragment}：{:?}",
                report.diagnostics
            );
        }
    }
}

/// 填充比例尺写出边界：负 Divisions 写 0/0 段并说明，DivisionsBeforeZero
/// 大于 Divisions 写右侧 0 段，subdivisions 为 None 时不写 numSubdivisions。
#[test]
fn bar_scalebar_segment_edges_write_qgis_xml() {
    let bare = ScaleBarItem {
        style: ScaleBarStyle::Bar(ScaleBarSegments {
            divisions_before_zero: Some(0),
            subdivisions: None,
        }),
        divisions: Some(0x8000),
        ..scalebar_item()
    };
    let overflow = ScaleBarItem {
        style: ScaleBarStyle::Bar(ScaleBarSegments {
            divisions_before_zero: Some(5),
            subdivisions: Some(3),
        }),
        divisions: Some(3),
        ..scalebar_item()
    };
    let rendered = layout_xml_with_diagnostics(
        Some(&layout(vec![
            LayoutItem::MapFrame(map_frame()),
            LayoutItem::ScaleBar(bare),
            LayoutItem::ScaleBar(overflow),
        ])),
        Some(0),
        &[],
    )
    .unwrap();
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let bars: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .collect();
    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].attribute("numSegments"), Some("0"));
    assert_eq!(bars[0].attribute("numSegmentsLeft"), Some("0"));
    assert!(bars[0].attribute("numSubdivisions").is_none());
    assert_eq!(bars[1].attribute("numSegments"), Some("0"));
    assert_eq!(bars[1].attribute("numSegmentsLeft"), Some("3"));
    assert_eq!(bars[1].attribute("numSubdivisions"), Some("3"));
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|d| d.contains("比例尺 1 的 Divisions 源值 -32768 为负")),
        "{:?}",
        rendered.diagnostics
    );
}
