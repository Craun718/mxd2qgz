use super::*;
use crate::layers::layer_list::LayerBodyPrefix10_1;
use crate::mapping::{envelope_reference_to_model, feature_layer_source, raster_node};
use crate::model::{CoordinateSystem, LayerNode};
use crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;
use std::io::ErrorKind;

/// 样本首个 PCS 对象键（`/Maps:0x30` 键 30）；键值原样保留，不参与分派。
const SAMPLE_PCS_KEY: u32 = 0x1e;
/// 样本记载的 Map 架构版本（`/Maps:0x18`）。
const SAMPLE_VERSION: u16 = 51;
/// 样本记载的 7 个域 double（语义未确认，按证据文档原样引用）。
const SAMPLE_SEVEN_DOUBLES: [f64; 7] = [
    31876800.0,
    -10002100.0,
    450265407.00157917,
    -100000.0,
    10000.0,
    -100000.0,
    10000.0,
];
/// 样本记载的 3 个尾随 double。
const SAMPLE_THREE_DOUBLES: [f64; 3] = [0.001, 0.001, 0.001];

/// AfCore String::Write 布局的合法输入：u32 字节长度前缀 + 含终止零的 UTF-16LE。
fn encoded(text: &str) -> Vec<u8> {
    let payload: Vec<_> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

/// 版本 6 布局的 PCS 对象体：4 个空域字符串、垂向标志 0、标志 0x0001、
/// 样本记载的 7+3 个 double（与 tests/map_object.rs 的合成体一致；
/// 集成测试与单元测试无法互相引用，按同一证据独立构造）。
fn pcs_body(wkt: &str) -> Vec<u8> {
    let mut bytes = (6_u16).to_le_bytes().to_vec();
    bytes.extend((wkt.len() as u32).to_le_bytes());
    bytes.extend(wkt.as_bytes());
    for _ in 0..4 {
        bytes.extend(0_u32.to_le_bytes()); // 4 个空域字符串
    }
    bytes.push(0x00);
    bytes.extend(0x0001_u16.to_le_bytes());
    for value in SAMPLE_SEVEN_DOUBLES {
        bytes.extend(value.to_le_bytes());
    }
    for value in SAMPLE_THREE_DOUBLES {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

/// Map 对象体的已确认前缀：版本 51 + 双名称 + 嵌套 PCS（对象头 + 体）。
fn frame_body(name: &str, secondary: &str, wkt: &str) -> Vec<u8> {
    let mut bytes = SAMPLE_VERSION.to_le_bytes().to_vec();
    bytes.extend(encoded(name));
    bytes.extend(encoded(secondary));
    bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(SAMPLE_PCS_KEY.to_le_bytes());
    bytes.extend(pcs_body(wkt));
    bytes
}

/// 后缀链（与样本同构的最小完整链）：图层列表计数 0 + 活动索引 -1 +
/// 16 零空标记基本图形层 + MapSurround 计数 0 + WKSEnvelope（样本同值的
/// 写方向取证见空间参考文档）+ 两个 int32（样本值 9、9）+ 16 零空标记
/// IEnvelope + 书签计数 0。
fn suffix_chain() -> Vec<u8> {
    let mut bytes = 0_i32.to_le_bytes().to_vec(); // 图层列表计数
    bytes.extend((-1_i32).to_le_bytes()); // 活动图层索引（样本 -1）
    bytes.extend([0_u8; 16]); // 基本图形层：空标记
    bytes.extend(0_i32.to_le_bytes()); // MapSurround 计数（样本 0）
    for value in [37392944.284_f64, 2520083.2851, 37394230.529, 2520951.8351] {
        bytes.extend(value.to_le_bytes()); // WKSEnvelope（样本值）
    }
    bytes.extend(9_i32.to_le_bytes()); // 两个 int32（样本 9、9）
    bytes.extend(9_i32.to_le_bytes());
    bytes.extend([0_u8; 16]); // IEnvelope：空标记
    bytes.extend(0_i32.to_le_bytes()); // 书签计数（样本 0）
    bytes
}

/// 可闭合 Legend 对象体，用于核对解析诊断直连流内主体版本。
fn suffix_chain_with_legend(legend_version: u16) -> Vec<u8> {
    let mut bytes = 0_i32.to_le_bytes().to_vec(); // 图层列表计数
    bytes.extend((-1_i32).to_le_bytes()); // 活动图层索引
    bytes.extend([0_u8; 16]); // 基本图形层空标记
    bytes.extend(1_i32.to_le_bytes()); // 一个 MapSurround
    bytes.extend(crate::maps::map_surround::LEGEND_CLASS_ID);
    bytes.extend(0x2b_u32.to_le_bytes()); // Legend 对象键

    bytes.extend(legend_version.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes()); // 共同前缀版本
    bytes.extend(encoded("图例"));
    bytes.extend([0_u8; 16]); // 关联地图空槽
    bytes.extend(0_u16.to_le_bytes()); // 共同前缀 short
    bytes.extend([0_u8; 32]); // 共同前缀原始块
    bytes.extend([0_u8; 16]); // LegendFormat 空槽
    bytes.extend(encoded("标题"));
    if legend_version == 1 {
        bytes.extend(1.0_f64.to_le_bytes());
        bytes.extend(2.0_f64.to_le_bytes());
    }
    bytes.extend([0_u16.to_le_bytes(); 3].concat()); // 三个 short
    bytes.extend(0xffff_u16.to_le_bytes()); // 集合前 short
    bytes.extend(0_i32.to_le_bytes()); // LegendItem 计数
    if legend_version >= 3 {
        bytes.extend(0_u16.to_le_bytes());
    }
    if legend_version >= 4 {
        bytes.extend(0_u16.to_le_bytes());
    }
    if legend_version >= 5 {
        bytes.extend([0_u16.to_le_bytes(); 3].concat());
        bytes.extend(0.0_f64.to_le_bytes());
    }

    for value in [0.0_f64; 4] {
        bytes.extend(value.to_le_bytes()); // WKSEnvelope
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend([0_u8; 16]); // IEnvelope 空槽
    bytes.extend(0_i32.to_le_bytes()); // 书签计数
    bytes
}

fn suffix_chain_with_aoi_bookmark() -> Vec<u8> {
    let mut bytes = 0_i32.to_le_bytes().to_vec(); // 图层列表计数
    bytes.extend((-1_i32).to_le_bytes()); // 活动图层索引
    bytes.extend([0_u8; 16]); // 基本图形层空标记
    bytes.extend(0_i32.to_le_bytes()); // MapSurround 计数
    for value in [0.0_f64; 4] {
        bytes.extend(value.to_le_bytes()); // WKSEnvelope
    }
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend([0_u8; 16]); // IEnvelope 空槽
    bytes.extend(1_i32.to_le_bytes()); // 一个 AOIBookmark
    bytes.extend(crate::maps::map_surround::AOI_BOOKMARK_CLASS_ID);
    bytes.extend(0x2b_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes()); // AOIBookmark 版本
    bytes.extend([0_u8; 16]); // 位置 Envelope 空槽
    bytes.extend(encoded("样例书签"));
    bytes
}

/// 完整 `/Maps` 合成流：数量 + 首对象头（Map 类 + 键）+ 对象体（前缀 +
/// 后缀链）+ 未知尾部。
fn maps_stream(count: i32, body: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut bytes = count.to_le_bytes().to_vec();
    bytes.extend(MAP_CLASS_ID);
    bytes.extend(0x2a_u32.to_le_bytes());
    bytes.extend(body);
    bytes.extend(tail);
    bytes
}

/// 单数据框参考流：与仓库样本布局对齐（「新建数据框」、空第二名称、PCS、
/// 完整后缀链）+ 调用者提供的未知尾部。
fn sample_stream(tail: &[u8]) -> Vec<u8> {
    let mut body = frame_body("新建数据框", "", "PROJCS[\"CGCS2000\"]");
    body.extend(suffix_chain());
    maps_stream(1, &body, tail)
}

#[test]
fn map_tail_envelopes_supply_crs_to_the_session() {
    use crate::maps::map_object::{MapGeometryBody10_1, ObjectSlot10_1};
    use crate::objects::envelope::{ENVELOPE_CLASS_ID, read_envelope_10_1};

    let mut bytes = frame_body("地图", "", "PROJCS[\"Map CRS\"]");
    bytes.extend(suffix_chain());
    let mut suffix =
        read_map_suffix_10_1(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new()).unwrap();
    let make_envelope = |key: u32| {
        let mut bytes = 3_u16.to_le_bytes().to_vec();
        bytes.extend([0; 32 + 4]);
        bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
        bytes.extend(key.to_le_bytes());
        bytes.extend(pcs_body(&format!("PROJCS[\"CRS {key}\"]")));
        read_envelope_10_1(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new()).unwrap()
    };
    suffix.post_illumination_geometry = Some((
        ObjectSlot10_1 {
            offset: 0,
            entry: ObjectEntry10_1::NewObject {
                class_id: ENVELOPE_CLASS_ID,
                key: 80,
            },
        },
        Some(MapGeometryBody10_1::Envelope(make_envelope(91))),
    ));
    suffix.post_border_tail.envelope_314_parsed = Some(make_envelope(92));
    suffix.post_border_tail.scale_envelope_bodies =
        std::array::from_fn(|index| Some(make_envelope(93 + index as u32)));

    let mut coordinates = MapCoordinates::new();
    cache_map_envelope_crs(&suffix, &mut coordinates);
    assert_eq!(coordinates.len(), 6);
    for key in 91..=96 {
        assert_eq!(
            coordinates[&key].definition,
            format!("PROJCS[\"CRS {key}\"]")
        );
    }
}

#[test]
fn later_map_can_reference_crs_defined_in_earlier_map_extent() {
    use crate::objects::envelope::ENVELOPE_CLASS_ID;

    let mut first = frame_body("第一个数据框", "", "PROJCS[\"First CRS\"]");
    first[..2].copy_from_slice(&0_u16.to_le_bytes());
    let suffix = suffix_chain();
    first.extend([0; 12]);
    first.extend(&suffix[8..suffix.len() - 20]);
    first.extend(ENVELOPE_CLASS_ID);
    first.extend(75_u32.to_le_bytes());
    first.extend(3_u16.to_le_bytes());
    first.extend([0; 32 + 4]);
    first.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    first.extend(76_u32.to_le_bytes());
    first.extend(pcs_body("PROJCS[\"Extent CRS\"]"));
    first.extend([0; 4 + 18 + 32]);

    let mut second = 0_u16.to_le_bytes().to_vec();
    second.extend(encoded("第二个数据框"));
    second.extend(encoded(""));
    second.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    second.extend(76_u32.to_le_bytes());
    second.extend([0; 12]);
    second.extend(&suffix[8..]);
    second.extend([0; 18 + 32]);
    let mut stream = maps_stream(2, &first, &[]);
    stream.extend(MAP_CLASS_ID);
    stream.extend(77_u32.to_le_bytes());
    stream.extend(second);
    stream.extend(0_i32.to_le_bytes());

    let report = parse_maps_10_1(&stream).unwrap();
    let frames = &report.map.frames;
    assert_eq!(frames.len(), 2);
    assert_eq!(
        frames[0].crs.as_ref().unwrap().definition,
        "PROJCS[\"First CRS\"]"
    );
    assert_eq!(
        frames[1].crs.as_ref().unwrap().definition,
        "PROJCS[\"Extent CRS\"]"
    );
}

#[test]
fn later_map_reuses_coordinate_system_from_registered_key() {
    let mut first = frame_body("第一个数据框", "", "PROJCS[\"CGCS2000\"]");
    first[..2].copy_from_slice(&0_u16.to_le_bytes());
    let mut legacy_suffix = vec![0; 12];
    legacy_suffix.extend(&suffix_chain()[8..]);
    legacy_suffix.extend([0; 18 + 32]);
    first.extend(&legacy_suffix);

    let mut second = 0_u16.to_le_bytes().to_vec();
    second.extend(encoded("第二个数据框"));
    second.extend(encoded(""));
    second.extend(MAP_CLASS_ID);
    second.extend(SAMPLE_PCS_KEY.to_le_bytes());
    second.extend(&legacy_suffix);

    let mut stream = maps_stream(2, &first, &[]);
    stream.extend(MAP_CLASS_ID);
    stream.extend(0x2b_u32.to_le_bytes());
    stream.extend(second);
    stream.extend(0_i32.to_le_bytes());

    let report = parse_maps_10_1(&stream).unwrap();
    let frames = &report.map.frames;
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[1].name, "第二个数据框");
    assert!(frames[0].crs.is_some());
    assert_eq!(frames[1].crs, frames[0].crs);
}

#[test]
fn fills_names_wkt_extent_and_preserves_unknown_tail() {
    let tail = [0xaa, 0xbb, 0xcc];
    let stream = sample_stream(&tail);
    let report = parse_maps_10_1(&stream).unwrap();

    assert_eq!(report.count, 1);
    assert_eq!(report.map.frames.len(), 1);
    let frame = &report.map.frames[0];
    assert_eq!(frame.name, "新建数据框");
    assert_eq!(frame.secondary_name.as_deref(), Some(""));
    // 图层列表计数 0：无可解析条目，children 保持空，不伪造节点。
    assert_eq!(frame.children, []);
    // WKSEnvelope 到达：extent 按写方向确定的 [XMin,YMin,XMax,YMax] 填充。
    let extent = frame.extent.expect("完整后缀链应到达 WKSEnvelope");
    assert_eq!(extent.xmin, 37392944.284);
    assert_eq!(extent.ymin, 2520083.2851);
    assert_eq!(extent.xmax, 37394230.529);
    assert_eq!(extent.ymax, 2520951.8351);
    let crs = frame.crs.as_ref().unwrap();
    assert_eq!(crs.definition, "PROJCS[\"CGCS2000\"]");
    let projected = crs.projected.as_ref().expect("PCS 体字段应进入模型");
    assert_eq!(projected.save_version, 6);
    assert_eq!(projected.domains, Some([vec![], vec![], vec![], vec![]]));
    assert_eq!(projected.vertical_flag, Some(0));
    assert_eq!(projected.precision_flags, Some(1));
    assert_eq!(projected.precision_doubles, Some(SAMPLE_SEVEN_DOUBLES));
    assert_eq!(projected.trailing_doubles, Some(SAMPLE_THREE_DOUBLES));
    assert_eq!(crs.unknown_fields, []);
    // 图层列表为空（计数 0）：除尾部外没有其他未知体；尾部起点是书签
    // 计数之后的停止点。
    assert_eq!(frame.unknown_fields.len(), 1);
    let unknown = &frame.unknown_fields[0];
    assert_eq!(unknown.stream, "/Maps");
    assert_eq!(unknown.offset as usize, stream.len() - tail.len());
    assert_eq!(unknown.bytes, tail);
    // 报告携带图层列表（活动索引放报告不放模型）。
    let list = report.layer_list.as_ref().unwrap();
    assert_eq!(list.count, 0);
    assert_eq!(list.entries, []);
    assert_eq!(list.active_index, Some(-1));
    assert_eq!(list.stop, None);
    assert_eq!(report.version_candidates, Vec::<String>::new());
    // 工程名称与根级未知字段均未确认。
    assert_eq!(report.map.name, None);
    assert_eq!(report.map.unknown_fields, []);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("图层列表候选"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("活动图层索引原始值 -1"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("显示范围"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("书签计数 0"))
    );
}

#[test]
fn envelope_crs_back_reference_requires_matching_key_and_class() {
    let map_crs = CoordinateSystem {
        definition: "GEOGCS[\"Map CRS\"]".to_string(),
        projected: None,
        unknown_fields: Vec::new(),
    };
    let reference = crate::objects::envelope::SpatialReferenceEntry10_1::BackReference {
        class_id: crate::objects::spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID,
        key: SAMPLE_PCS_KEY,
    };
    let mut map_coordinates = MapCoordinates::from([(SAMPLE_PCS_KEY, map_crs.clone())]);
    let mut diagnostics = Vec::new();
    let matched =
        envelope_reference_to_model(Some(&reference), &mut map_coordinates, 0, &mut diagnostics);
    assert_eq!(matched, Some(map_crs.clone()));

    let mismatched = envelope_reference_to_model(
        Some(&reference),
        &mut MapCoordinates::from([(SAMPLE_PCS_KEY + 1, map_crs.clone())]),
        0,
        &mut diagnostics,
    );
    assert_eq!(mismatched, None);
    assert!(diagnostics.iter().any(|note| note.contains("不匹配")));

    // 同键但不同类也不能复用 Map CRS。
    let wrong_class = crate::objects::envelope::SpatialReferenceEntry10_1::BackReference {
        class_id: crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
        key: SAMPLE_PCS_KEY,
    };
    assert_eq!(
        envelope_reference_to_model(
            Some(&wrong_class),
            &mut map_coordinates,
            0,
            &mut diagnostics,
        ),
        None
    );
}

#[test]
fn envelope_inline_crs_is_available_to_later_references() {
    use crate::objects::envelope::SpatialReferenceEntry10_1;

    let bytes = pcs_body("PROJCS[\"Layer CRS\"]");
    let body = crate::objects::spatial_reference::read_projected_coordinate_system_10_1(
        &mut Reader::new(&bytes),
        MAX_FIELD_BYTES,
    )
    .unwrap();
    let reference = SpatialReferenceEntry10_1::Projected {
        key: 81,
        body: body.clone(),
    };
    let mut coordinates = MapCoordinates::new();
    let mut diagnostics = Vec::new();
    let crs = envelope_reference_to_model(Some(&reference), &mut coordinates, 0, &mut diagnostics)
        .unwrap();
    assert_eq!(crs.definition, body.wkt);
    assert_eq!(
        crs.projected.as_ref().unwrap().precision_doubles,
        body.precision.map(|p| p.doubles)
    );
    let reference = SpatialReferenceEntry10_1::BackReference {
        class_id: PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
        key: 81,
    };
    assert_eq!(
        envelope_reference_to_model(Some(&reference), &mut coordinates, 1, &mut diagnostics),
        Some(crs)
    );
    assert!(diagnostics.is_empty());
    let map_crs = CoordinateSystem {
        definition: "GEOGCS[\"Map CRS\"]".to_string(),
        projected: None,
        unknown_fields: Vec::new(),
    };
    assert_eq!(
        envelope_reference_to_model(
            Some(&SpatialReferenceEntry10_1::Null),
            &mut MapCoordinates::from([(SAMPLE_PCS_KEY, map_crs)]),
            0,
            &mut diagnostics,
        ),
        None
    );
}

#[test]
fn map_extent_envelope_is_cached_only_after_its_body_is_complete() {
    use crate::objects::envelope::{ENVELOPE_CLASS_ID, SpatialReferenceEntry10_1};

    let mut bytes = frame_body("地图", "", "PROJCS[\"Map CRS\"]");
    let suffix = suffix_chain();
    bytes.extend(&suffix[..suffix.len() - 20]);
    bytes.extend(ENVELOPE_CLASS_ID);
    let key = 75_u32;
    bytes.extend(key.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend([0; 32 + 4]);
    bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(SAMPLE_PCS_KEY.to_le_bytes());
    let body_end = bytes.len();
    bytes.extend(0_i32.to_le_bytes());

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..body_end - 1]);
    read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(refs.cached_envelope(key).is_none());
    assert!(!refs.contains(key));
    assert!(refs.contains(SAMPLE_PCS_KEY));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    let cached = refs.cached_envelope(key).unwrap();
    assert_eq!(
        suffix.envelope_object_parsed.as_ref(),
        Some(cached.as_ref())
    );
    assert!(matches!(
        cached.spatial_reference,
        Some(SpatialReferenceEntry10_1::BackReference {
            key: SAMPLE_PCS_KEY,
            ..
        })
    ));
}

#[test]
fn feature_layer_crs_is_restored_from_an_earlier_envelope() {
    use crate::objects::envelope::{ENVELOPE_CLASS_ID, read_envelope_10_1};

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut document.open_stream("/Maps").unwrap(), &mut bytes).unwrap();
    let slot = 0x122b;
    assert_eq!(&bytes[slot..slot + 16], &ENVELOPE_CLASS_ID);
    let mut reader = Reader::new(&bytes).reposition_to(slot + 20);
    read_envelope_10_1(&mut reader, 1 << 20, &mut RefTable10_1::new()).unwrap();
    let end = reader.position();

    // 将 FeatureLayer 的范围槽改为回引先前 LELP 的包络（键 74）。
    bytes[slot..slot + 16].copy_from_slice(&MAP_CLASS_ID);
    bytes[slot + 16..slot + 20].copy_from_slice(&74_u32.to_le_bytes());
    bytes.drain(slot + 20..end);
    let report = parse_maps_10_1(&bytes).unwrap();
    let frame = &report.map.frames[0];
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("首节点应为 FDO 关联要素图层");
    };
    assert!(layer.crs.is_some());
    assert_eq!(layer.crs, frame.crs);

    // 同一位置回引 Map 空间参考实例，即使头部声称为 Envelope，也须停在该槽。
    bytes[slot..slot + 16].copy_from_slice(&ENVELOPE_CLASS_ID);
    bytes[slot + 16..slot + 20].copy_from_slice(&30_u32.to_le_bytes());
    let report = parse_maps_10_1(&bytes).unwrap();
    let frame = &report.map.frames[0];
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("首节点应保留 FDO 关联要素图层前缀");
    };
    assert!(layer.crs.is_none());
}

#[test]
fn layer_envelope_can_reference_a_different_data_frame_crs() {
    let mut first = frame_body("", "", "PROJCS[\"Earlier CRS\"]");
    first[..2].copy_from_slice(&0_u16.to_le_bytes());
    let header = 2 + 2 * encoded("").len();
    let earlier_key = 50_000_u32;
    first[header + 16..header + 20].copy_from_slice(&earlier_key.to_le_bytes());
    first.extend([0; 12]);
    first.extend(&suffix_chain()[8..]);
    first.extend([0; 18 + 32]);
    let mut stream = maps_stream(2, &first, &[]);
    stream[20..24].copy_from_slice(&50_001_u32.to_le_bytes());

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut sample = Vec::new();
    std::io::Read::read_to_end(&mut document.open_stream("/Maps").unwrap(), &mut sample).unwrap();
    let slot = 0x122b + 20 + 2 + 32 + 4;
    assert_eq!(
        u16::from_le_bytes(sample[0x123f..0x1241].try_into().unwrap()),
        3
    );
    assert_eq!(
        &sample[slot..slot + 16],
        &PROJECTED_COORDINATE_SYSTEM_CLASS_ID
    );
    let mut reader = Reader::new(&sample).reposition_to(slot + 20);
    crate::objects::spatial_reference::read_projected_coordinate_system_10_1(
        &mut reader,
        MAX_FIELD_BYTES,
    )
    .unwrap();
    let end = reader.position();
    sample[slot + 16..slot + 20].copy_from_slice(&earlier_key.to_le_bytes());
    sample.drain(slot + 20..end);
    stream.extend(&sample[4..]);

    let report = parse_maps_10_1(&stream).unwrap();
    let frames = &report.map.frames;
    assert_eq!(frames.len(), 2);
    let LayerNode::Layer(layer) = &frames[1].children[0] else {
        panic!("首节点应为 FDO 关联要素图层");
    };
    assert!(frames[0].crs.is_some());
    assert_ne!(frames[0].crs, frames[1].crs);
    assert_eq!(layer.crs, frames[0].crs, "{:#?}", report.diagnostics);
}

#[test]
fn reference_sample_associated_layer_crs_reaches_model() {
    // 仅检查仓库样本的解析接线，不代表 ArcMap/QGIS 软件验收。
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(path).unwrap();
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut document.open_stream("/Maps").unwrap(), &mut bytes).unwrap();
    let report = parse_maps_10_1(&bytes).unwrap();
    let list = report.layer_list.as_ref().expect("应解析图层列表");
    assert_eq!(list.entries.len(), 6, "FDO 完整消费后应继续读取后续图层");
    assert_eq!(list.entries[1].offset, 0x2d22);
    assert_eq!(list.active_index, Some(-1));
    let Some(LayerBodyPrefix10_1::FdoGraphicsLayer(fdo)) = &list.entries[0].parsed else {
        panic!("首个图层应为已解析的 FDO 对象");
    };
    assert!(fdo.completion().is_some());
    assert_eq!(
        fdo.fdo_tail
            .as_ref()
            .unwrap()
            .sublayers
            .as_ref()
            .unwrap()
            .len(),
        1
    );
    let frame = &report.map.frames[0];
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("参考样本首节点应为 FDO 关联要素图层");
    };
    let crs = layer.crs.as_ref().expect("已解析 Envelope 应提供图层 CRS");
    assert!(!crs.definition.is_empty());
    assert!(crs.projected.is_some());
    let model_rasters = &frame.children[frame.children.len() - 2..];
    for ((index, expected_visible), model_node) in
        [(4, false), (5, true)].into_iter().zip(model_rasters)
    {
        let Some(LayerBodyPrefix10_1::RasterLayer(raster)) = &list.entries[index].parsed else {
            panic!("参考样本应读取栅格图层前缀");
        };
        let LayerNode::Layer(node) = model_node else {
            panic!("栅格应成为叶节点");
        };
        assert!(!node.name.is_empty());
        assert_eq!(node.name, raster.first_string);
        assert_eq!(node.visible, expected_visible);
        let mut with_empty_slots = raster.clone();
        let empty = crate::layers::raster_layer::RasterLayerName10_1 {
            entry: ObjectEntry10_1::Null,
            body: None,
            source_reference: None,
            suffix: Some(String::new()),
            legacy: None,
        };
        with_empty_slots.names.insert(0, empty.clone());
        with_empty_slots.names.push(empty);
        assert_eq!(
            raster_node(
                &with_empty_slots,
                index,
                Some(list.entries[index].offset as u64),
                &mut Vec::new()
            ),
            Some(model_node.clone()),
        );
        let mut second_name = with_empty_slots.names[1].clone();
        let ObjectEntry10_1::NewObject { class_id, key } = second_name.entry else {
            panic!("参考工程应首次定义栅格名称");
        };
        second_name.entry = ObjectEntry10_1::BackReference {
            class_id,
            key: key + 100,
        };
        second_name.body = None;
        second_name.source_reference = None;
        with_empty_slots.names.push(second_name);
        let mut multi_diagnostics = Vec::new();
        let Some(LayerNode::Layer(multi)) = raster_node(
            &with_empty_slots,
            index,
            Some(list.entries[index].offset as u64),
            &mut multi_diagnostics,
        ) else {
            panic!("多名称栅格应保留图层节点");
        };
        assert!(multi.source.is_none());
        assert_eq!(multi.raster_band_sources.len(), 2);
        assert_eq!(multi.raster_band_sources[0].object_key, key);
        assert_eq!(multi.raster_band_sources[0].source, node.source);
        assert_eq!(multi.raster_band_sources[1].object_key, key + 100);
        assert_eq!(multi.raster_band_sources[1].source, None);
        assert!(
            multi_diagnostics
                .iter()
                .any(|note| note.contains("逐项打开并追加波段"))
        );
        use crate::layers::raster_dataset_name::{
            RASTER_BAND_COLLECTION_NAME_CLASS_ID, RasterBandCollectionName10_1,
            RasterDatasetNameEntryBody10_1, RasterNameSlot10_1,
        };
        let mut with_legacy_band = raster.clone();
        with_legacy_band.version = 8;
        with_legacy_band.names[0].legacy = Some((1, Some(2)));
        let Some(LayerNode::Layer(legacy_band)) = raster_node(
            &with_legacy_band,
            index,
            Some(list.entries[index].offset as u64),
            &mut Vec::new(),
        ) else {
            panic!("旧版波段选择应保留图层节点");
        };
        assert!(legacy_band.source.is_none());
        assert_eq!(legacy_band.raster_band_sources.len(), 1);
        assert_eq!(
            legacy_band.raster_band_sources[0].band_indices.as_deref(),
            Some(&[2][..])
        );
        assert_eq!(legacy_band.raster_band_sources[0].source, node.source);

        let mut with_band_reference = raster.clone();
        let band = &mut with_band_reference.names[0];
        band.entry = ObjectEntry10_1::BackReference {
            class_id: crate::layers::raster_dataset_name::RASTER_BAND_NAME_CLASS_ID,
            key: key + 100,
        };
        band.body = None;
        band.source_reference.as_mut().unwrap().band_name = Some("Band_2".into());
        let Some(LayerNode::Layer(single_band)) = raster_node(
            &with_band_reference,
            index,
            Some(list.entries[index].offset as u64),
            &mut Vec::new(),
        ) else {
            panic!("波段名称回引应保留图层节点");
        };
        assert!(single_band.source.is_none());
        assert_eq!(single_band.raster_band_sources.len(), 1);
        assert_eq!(
            single_band.raster_band_sources[0].band_name.as_deref(),
            Some("Band_2")
        );
        assert_eq!(single_band.raster_band_sources[0].source, node.source);

        let mut with_collection = raster.clone();
        let name = &mut with_collection.names[0];
        name.body = Some(RasterDatasetNameEntryBody10_1::BandCollection(Box::new(
            RasterBandCollectionName10_1 {
                version: 1,
                text: String::new(),
                name: RasterNameSlot10_1 {
                    entry: name.entry,
                    body: name.body.take(),
                },
                array_entry: ObjectEntry10_1::Null,
                array: Some((1, vec![2, 0, 2])),
            },
        )));
        name.entry = ObjectEntry10_1::NewObject {
            class_id: RASTER_BAND_COLLECTION_NAME_CLASS_ID,
            key: key + 100,
        };
        let Some(LayerNode::Layer(collection)) = raster_node(
            &with_collection,
            index,
            Some(list.entries[index].offset as u64),
            &mut Vec::new(),
        ) else {
            panic!("波段集合应保留图层节点");
        };
        assert!(collection.source.is_none());
        assert_eq!(collection.raster_band_sources.len(), 1);
        assert_eq!(
            collection.raster_band_sources[0].band_indices.as_deref(),
            Some(&[2, 0, 2][..])
        );
        assert_eq!(collection.raster_band_sources[0].source, node.source);
        let source = node.source.as_ref().expect("栅格名称应提供工作空间路径");
        assert!(source.path.as_deref().is_some_and(|path| !path.is_empty()));
        let name = match &raster.names[0].body {
            Some(crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1::Dataset(name)) => name.as_ref(),
            Some(crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1::FileGeodatabase { name, .. }) => &name.delegated_name,
            other => panic!("参考样本栅格名称体类型异常：{other:?}"),
        };
        assert_eq!(
            source.connection.as_deref(),
            name.strings.as_ref().map(|strings| strings[0].as_str())
        );
        assert!(
            source
                .connection
                .as_deref()
                .is_some_and(|name| !name.is_empty())
        );
        let tail = raster.tail.as_ref().expect("参考样本栅格图层应读到体末尾");
        assert_eq!(list.entries[index].body.unwrap().len, 0);
        assert_eq!(tail.raster_io.as_ref().unwrap().shorts_35_to_37, [0, 0, 0]);
        assert!(f64::from_bits(tail.wks_bits.unwrap()[0]).is_nan());
        let time = tail.time.as_ref().unwrap();
        assert_eq!(
            (
                time.data.version,
                time.display.version,
                time.dimension.version
            ),
            (2, 1, 1)
        );
        assert_eq!((time.display.int_a, time.display.int_b), (4, 8));
    }
    let Some(LayerBodyPrefix10_1::RasterLayer(raster)) = &list.entries[5].parsed else {
        unreachable!();
    };
    use crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1;
    let Some(RasterDatasetNameEntryBody10_1::Dataset(name)) = &raster.names[0].body else {
        panic!("普通栅格名称体应已消费");
    };
    assert_eq!(name.key, 1545);
    assert!(name.stop.is_none());
    use crate::layers::raster_renderer::RasterRendererPrefix10_1::{Colormap, Rgb};
    use crate::layers::raster_renderer::{PansharpeningSlot10_1, RasterHistogramSlot10_1};
    assert!(matches!(
        raster.renderer.as_ref().and_then(|slot| slot.body.as_ref()),
        Some(Rgb { version: 9, bands: [0, 1, 2], tail: Some(tail), stop: None, .. })
            if tail.double_arrays.len() == 4 && tail.shared.version == 9
                && tail.pansharpening == Some(PansharpeningSlot10_1::Null)
                && tail.histograms.iter().all(|slot| matches!(slot,
                    Some(RasterHistogramSlot10_1::Histogram(histogram))
                        if histogram.bins.len() == 256
                            && histogram.additional_bins.as_ref().is_some_and(|bins| bins.len() == 4)
                ))
    ));
    assert_eq!(list.entries[5].body.unwrap().offset, 0x16fb6);
    let Some(LayerBodyPrefix10_1::RasterLayer(raster)) = &list.entries[4].parsed else {
        unreachable!();
    };
    assert!(matches!(
        raster.renderer.as_ref().and_then(|slot| slot.body.as_ref()),
        Some(Colormap { version: 3, palette_values, tail: Some(tail), stop: None, .. })
            if palette_values.iter().copied().eq(0..256) && tail.shared.version == 9
    ));
    assert_eq!(list.entries[4].body.unwrap().offset, 0x145a3);
}

#[test]
fn layer_entries_are_reported_and_bodies_kept_as_unknown() {
    // 条目 1：标志 2 前缀 [A=26][B=0]，未知类新对象，体 6 字节 → 有界跳过
    //（A 观察推定：体 = A - 20）；条目 2：标志 2 前缀 [20][0] 对条目 1 键的
    // 回引（无体）；条目 3：标志 3 前缀 [0][0] 空条目；条目 4：标志 1 新对象
    //（样本条目 1 同款 FDOGraphicsLayer 类标识）→ 体无外部长度，停止。
    let mut suffix = 4_i32.to_le_bytes().to_vec();
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend(26_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend([0x99_u8; 16]);
    suffix.extend(51_u32.to_le_bytes());
    suffix.extend([0xee_u8; 6]);
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend(20_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend([0x99_u8; 16]);
    suffix.extend(51_u32.to_le_bytes());
    suffix.extend(3_u16.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(1_u16.to_le_bytes());
    suffix.extend([
        0x83, 0xef, 0xb2, 0x34, 0xac, 0xf4, 0xd1, 0x11, 0xa2, 0x45, 0x08, 0x00, 0x09, 0xb6, 0xf2,
        0x2b,
    ]);
    suffix.extend(31_u32.to_le_bytes());
    let tail = [0x11, 0x22, 0x33];
    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &tail);
    let report = parse_maps_10_1(&stream).unwrap();

    let list = report.layer_list.as_ref().unwrap();
    assert_eq!(list.count, 4);
    assert_eq!(list.entries.len(), 4);
    assert_eq!(list.active_index, None, "中途停止不得读取活动索引");
    // 条目 1：有界未知体（A 推定）。
    let body_range = list.entries[0].body.expect("未知类新对象应有有界体");
    assert_eq!(body_range.len, 6);
    // 条目 2：回引（同键命中登记表）。
    assert!(matches!(
        list.entries[1].object,
        crate::layers::layer_list::LayerEntryObject::Entry(
            crate::storage::object_refs::ObjectEntry10_1::BackReference { key: 51, .. }
        )
    ));
    assert_eq!(list.entries[1].body, None);
    // 条目 3：空条目。
    assert!(matches!(
        list.entries[2].object,
        crate::layers::layer_list::LayerEntryObject::Empty
    ));
    // 条目 4：标志 1 新对象 → 列表停止。
    assert_eq!(list.entries[3].flag, 1);
    assert_eq!(list.entries[3].body, None);

    let frame = &report.map.frames[0];
    // 有界未知体按条目保留为数据框未知字段，其后是停止点起的未知尾部；
    // 不为未解析体构造 LayerNode。
    assert_eq!(frame.children, []);
    assert_eq!(frame.unknown_fields.len(), 2);
    assert_eq!(frame.unknown_fields[0].bytes, vec![0xee; 6]);
    assert_eq!(
        frame.unknown_fields[1].offset as usize,
        stream.len() - tail.len()
    );
    assert_eq!(frame.unknown_fields[1].bytes, tail);
    // 显示范围未到达（在图层列表条目 4 停止），诊断必须说明原因。
    assert_eq!(frame.extent, None);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("显示范围未到达"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("图层条目 1/4"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("条目 1 的体剩余 6 字节未解析"))
    );
}

#[test]
fn suffix_stops_when_base_graphics_cgl_body_fails_to_parse() {
    // 图层列表计数 0 + 活动索引 -1 之后：基本图形层为 CompositeGraphicsLayer
    // 新对象（样本 0x16fba 同款类标识）。体首 short=0x5555 超出版本上限，
    // CGL 前缀解析失败按无前缀结果降级，后缀在该槽位停止；MapSurround
    // 计数不读取，体保留为未知尾部。
    let mut suffix = 0_i32.to_le_bytes().to_vec();
    suffix.extend((-1_i32).to_le_bytes());
    suffix.extend(crate::layers::layer_list::COMPOSITE_GRAPHICS_LAYER_CLASS_ID);
    suffix.extend(1553_u32.to_le_bytes());
    suffix.extend([0x55; 8]);
    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &[]);
    let report = parse_maps_10_1(&stream).unwrap();

    assert_eq!(report.map.frames[0].extent, None);
    assert_eq!(report.map.frames[0].children, []);
    let list = report.layer_list.as_ref().unwrap();
    assert_eq!(list.active_index, Some(-1));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("基本图形层对象") && note.contains("新对象"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("后缀读取停止"))
    );
    // 前缀解析失败：不出现「基本图形层体前缀」诊断。
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|note| note.contains("基本图形层体前缀"))
    );
    // 未知尾部从基本图形层对象头之后开始（体起点）。
    let unknown = &report.map.frames[0].unknown_fields[0];
    assert_eq!(unknown.bytes, vec![0x55; 8]);
}

#[test]
fn suffix_parses_cgl_base_graphics_prefix_before_stopping() {
    // 基本图形层为合法 CompositeGraphicsLayer 前缀体：版本 6、元素组计数 0、
    // 名称、short ×3、double ×2、int32 ×3、嵌套空标记、版本 >1 的
    // double+int32、子图层计数 0，然后尾段遇未知新对象。该槽位对象体无
    // 外部长度，后缀保留未知头及其后数据，但已读部分进入诊断。
    let mut cgl_body = (6_u16).to_le_bytes().to_vec();
    cgl_body.extend(0_i32.to_le_bytes()); // 元素组计数 0
    cgl_body.extend(encoded("G")); // 名称
    cgl_body.extend([0xff_u8; 6]); // short ×3（原样保留）
    cgl_body.extend([0_u8; 16]); // double ×2
    cgl_body.extend(
        [
            3_u32.to_le_bytes(),
            1_u32.to_le_bytes(),
            1_u32.to_le_bytes(),
        ]
        .concat(),
    );
    cgl_body.extend([0_u8; 16]); // 嵌套对象：空标记
    cgl_body.extend(0_f64.to_le_bytes()); // 版本 >1：double
    cgl_body.extend(0_i32.to_le_bytes()); // 版本 >1：int32
    cgl_body.extend(0_i32.to_le_bytes()); // 子图层计数 0
    cgl_body.extend(1_u32.to_le_bytes()); // 循环后 int32
    let unknown_entry = [0x77; 20]; // 未知类标识 + 未登记对象键
    let mut suffix = 0_i32.to_le_bytes().to_vec();
    suffix.extend((-1_i32).to_le_bytes());
    suffix.extend(crate::layers::layer_list::COMPOSITE_GRAPHICS_LAYER_CLASS_ID);
    suffix.extend(1553_u32.to_le_bytes());
    suffix.extend(&cgl_body);
    suffix.extend(unknown_entry);
    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &[]);
    let report = parse_maps_10_1(&stream).unwrap();

    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("基本图形层体前缀") && note.contains("\"G\""))
    );
    // MapSurround 计数仍未读取（槽位体无外部长度，后缀停止）。
    assert_eq!(report.map.frames[0].extent, None);
    // 未知尾部从新对象头起保留。
    let unknown = &report.map.frames[0].unknown_fields[0];
    assert_eq!(unknown.bytes, unknown_entry);
}

#[test]
fn feature_dataset_workspace_path_reaches_the_layer_source() {
    use crate::layers::feature_layer::{
        FEATURE_CLASS_NAME_CLASS_ID, WORKSPACE_NAME_CLASS_ID, read_feature_layer_prefix_10_1,
    };
    use crate::objects::dataset_name::FEATURE_DATASET_NAME_CLASS_ID;

    let mut body = 34_u16.to_le_bytes().to_vec();
    body.extend(encoded("道路层"));
    body.extend(encoded(""));
    body.extend([0; 6]); // 可见性等三个 short
    let source_offset = body.len();
    body.extend(FEATURE_CLASS_NAME_CLASS_ID);
    body.extend(10_u32.to_le_bytes());
    body.extend(2_u16.to_le_bytes());
    for value in ["道路", "", "要素类", "交通"] {
        body.extend(encoded(value));
    }
    body.extend([0; 8]); // 两个 int32
    let selector_offset = body.len();
    body.extend(1_u16.to_le_bytes()); // 选择 IDatasetName
    let dataset_offset = body.len();
    body.extend(FEATURE_DATASET_NAME_CLASS_ID);
    body.extend(11_u32.to_le_bytes());
    body.extend(1_u16.to_le_bytes());
    for value in ["交通", "", "要素数据集", ""] {
        body.extend(encoded(value));
    }
    body.push(0);
    let workspace_offset = body.len();
    body.extend(WORKSPACE_NAME_CLASS_ID);
    body.extend(12_u32.to_le_bytes());
    let workspace_body = body.len();
    body.extend(1_u16.to_le_bytes());
    for value in ["..\\data.gdb", "", "File Geodatabase"] {
        body.extend(encoded(value));
    }
    body.extend([0; 16 + 1 + 4]); // 空 PropertySet、工厂标志 0、尾 int32
    let after_workspace = body.len();
    body.extend(0_u16.to_le_bytes()); // 不含 TopologyName
    body.extend([0xa5; 20]); // 未知渲染器，读取器在该槽停止

    let mut reader = Reader::new(&body);
    let mut refs = RefTable10_1::new();
    let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs).unwrap();
    let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
    assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
    assert_eq!(source.connection.as_deref(), Some("道路"));

    let mut source_reference = body.clone();
    source_reference.drain(source_offset + 20..after_workspace + 2);
    for (class_id, resolved) in [
        (FEATURE_CLASS_NAME_CLASS_ID, true),
        (WORKSPACE_NAME_CLASS_ID, false),
    ] {
        source_reference[source_offset..source_offset + 16].copy_from_slice(&class_id);
        let mut reader = Reader::new(&source_reference);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs.clone()).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new());
        if resolved {
            let source = source.unwrap();
            assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
            assert_eq!(source.connection.as_deref(), Some("道路"));
        } else {
            assert!(source.is_none());
        }
    }

    let mut dataset_reference = body.clone();
    dataset_reference[source_offset + 16..source_offset + 20]
        .copy_from_slice(&30_u32.to_le_bytes());
    dataset_reference.drain(dataset_offset + 20..after_workspace);
    // 数据集名称回引按已登记对象的类解析，忽略回引头的类标识。
    for class_id in [FEATURE_DATASET_NAME_CLASS_ID, WORKSPACE_NAME_CLASS_ID] {
        dataset_reference[dataset_offset..dataset_offset + 16].copy_from_slice(&class_id);
        let mut reader = Reader::new(&dataset_reference);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs.clone()).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
        assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
    }

    body[source_offset + 16..source_offset + 20].copy_from_slice(&20_u32.to_le_bytes());
    body[dataset_offset + 16..dataset_offset + 20].copy_from_slice(&21_u32.to_le_bytes());
    body.drain(workspace_body..after_workspace);

    for direct in [false, true] {
        let mut bytes = body.clone();
        let mut staged = refs.clone();
        let slot = if direct {
            bytes[selector_offset..dataset_offset].copy_from_slice(&0_u16.to_le_bytes());
            bytes.drain(dataset_offset..workspace_offset);
            dataset_offset
        } else {
            workspace_offset
        };
        let mut reader = Reader::new(&bytes);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut staged).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
        assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));

        bytes[slot..slot + 16].fill(0x45);
        let mut reader = Reader::new(&bytes);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs.clone()).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
        assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
    }
}

#[test]
fn layer_entries_with_parsed_prefixes_fill_children_in_order() {
    // 条目 1：标志 2 的 FeatureLayer 新对象（A 界）：体前缀（版本 34、双名
    // 称、可见性 0xFFFF、FCN 数据源全链——含 WorkspaceName 体与版本 >1
    // 选择子）解析后，剩余 2 字节按 A 界跳过；
    // 条目 2：对同一键的回引 → 复用条目 1 的节点（原生同一对象的再现）。
    // 两个节点按条目顺序进入 children（绘制顺序候选）。
    let mut fl_body = (34_u16).to_le_bytes().to_vec();
    fl_body.extend(encoded("路"));
    fl_body.extend(encoded("要素"));
    fl_body.extend(0xFFFF_u16.to_le_bytes()); // 可见性 VARIANT_TRUE
    fl_body.extend(0_u16.to_le_bytes());
    fl_body.extend(0_u16.to_le_bytes());
    fl_body.extend(crate::layers::feature_layer::FEATURE_CLASS_NAME_CLASS_ID);
    fl_body.extend(78_u32.to_le_bytes()); // FCN 键
    fl_body.extend(2_u16.to_le_bytes()); // FCN 版本（样本 02）
    fl_body.extend(encoded("JZD")); // 要素类名
    fl_body.extend(encoded("")); // 空第二名称
    fl_body.extend(encoded("Shapefile 要素类")); // 类型描述
    fl_body.extend(encoded("Shape")); // 数据集名
    fl_body.extend(1_i32.to_le_bytes());
    fl_body.extend(1_i32.to_le_bytes());
    fl_body.extend(0_u16.to_le_bytes()); // 选择子 0 → WS 槽
    fl_body.extend(crate::layers::feature_layer::WORKSPACE_NAME_CLASS_ID);
    fl_body.extend(79_u32.to_le_bytes()); // WS 键
    fl_body.extend(1_u16.to_le_bytes()); // WS 版本
    fl_body.extend(encoded("..\\data")); // 路径
    fl_body.extend(encoded("")); // 空第二路径
    fl_body.extend(encoded("Shapefile Data")); // 类型描述
    fl_body.extend([0_u8; 16]); // IPropertySet 槽：空标记
    fl_body.push(1); // 工厂标志
    fl_body.extend([0x96; 16]); // 工厂 CLSID（原样）
    fl_body.extend(0_i32.to_le_bytes()); // 尾随 int32
    fl_body.extend(0_u16.to_le_bytes()); // 版本 >1 选择子 0
    fl_body.extend([0_u8; 16]); // 渲染器槽：空标记
    fl_body.extend([0x6A; 16]); // +0x144 GUID
    fl_body.extend(encoded("")); // +0x154 空串（语义未定）
    fl_body.extend(0_f64.to_le_bytes()); // +0x158
    fl_body.extend(0_f64.to_le_bytes()); // +0x160
    fl_body.extend(0_i16.to_le_bytes()); // +0x168
    fl_body.extend(0_i32.to_le_bytes()); // IHyperlink 计数 0
    fl_body.extend([0_u8; 16]); // IColor：空标记
    fl_body.extend(encoded("")); // +0x1a8
    fl_body.extend(encoded("")); // +0x184
    fl_body.extend(0_i32.to_le_bytes()); // +0x188
    fl_body.extend(0_i32.to_le_bytes()); // FieldInfo 计数 0
    fl_body.extend([0xaa, 0xaa]); // 体前缀之后的未解析剩余（A 界内）

    let mut suffix = 2_i32.to_le_bytes().to_vec(); // 图层列表计数
    // 条目 1：标志 2 + 前缀 [A=头 20+体][B=0] + FL 头（键 77）+ 体。
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend((20 + fl_body.len() as u32).to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(crate::layers::layer_list::FEATURE_LAYER_CLASS_ID);
    suffix.extend(77_u32.to_le_bytes());
    suffix.extend(&fl_body);
    // 条目 2：标志 2 + 前缀 [A=20][B=0] + FL 头（键 77 → 回引，无体）。
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend(20_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(crate::layers::layer_list::FEATURE_LAYER_CLASS_ID);
    suffix.extend(77_u32.to_le_bytes());
    suffix.extend((-1_i32).to_le_bytes()); // 活动图层索引
    suffix.extend([0_u8; 16]); // 基本图形层：空标记
    suffix.extend(0_i32.to_le_bytes()); // MapSurround 计数
    for value in [1.0_f64, 2.0, 3.0, 4.0] {
        suffix.extend(value.to_le_bytes()); // WKSEnvelope
    }
    suffix.extend(0_i32.to_le_bytes());
    suffix.extend(0_i32.to_le_bytes());
    suffix.extend([0_u8; 16]); // IEnvelope：空标记
    suffix.extend(0_i32.to_le_bytes()); // 书签计数

    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &[]);
    let report = parse_maps_10_1(&stream).unwrap();

    let frame = &report.map.frames[0];
    assert_eq!(frame.children.len(), 2);
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("条目 1 应构造 Layer 节点");
    };
    assert_eq!(layer.name, "路");
    assert!(layer.visible);
    assert_eq!(
        layer
            .source
            .as_ref()
            .and_then(|source| source.connection.as_deref()),
        Some("JZD")
    );
    // 回引条目复用同对象节点（与首个节点完全一致）。
    assert_eq!(frame.children[1], frame.children[0]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("回引（键 77）命中先前已解析对象"))
    );
    // 条目 1 体前缀之后的 2 字节保留为未知字段。
    assert!(
        frame
            .unknown_fields
            .iter()
            .any(|unknown| unknown.bytes == vec![0xaa, 0xaa])
    );
    // 显示范围与活动索引正常到达/读取。
    let extent = frame.extent.expect("后缀应到达 WKSEnvelope");
    assert_eq!(
        (extent.xmin, extent.ymin, extent.xmax, extent.ymax),
        (1.0, 2.0, 3.0, 4.0)
    );
    assert_eq!(report.layer_list.as_ref().unwrap().active_index, Some(-1));
}

#[test]
fn zero_count_reports_tail_raw_and_keeps_rest_unknown() {
    let mut stream = 0_i32.to_le_bytes().to_vec();
    stream.extend(1_u32.to_le_bytes()); // 循环尾部值原始位模式
    stream.extend_from_slice(&[0xde, 0xad]); // 尾部值之后的未知字节
    let report = parse_maps_10_1(&stream).unwrap();

    assert_eq!(report.count, 0);
    assert_eq!(report.tail_raw, 1);
    assert_eq!(report.map.frames, []);
    assert_eq!(report.map.unknown_fields.len(), 1);
    let unknown = &report.map.unknown_fields[0];
    assert_eq!(unknown.offset, 8);
    assert_eq!(unknown.bytes, [0xde, 0xad]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("0x00000001"))
    );
}

#[test]
fn null_first_header_keeps_everything_unknown_without_guessing() {
    let mut stream = 2_i32.to_le_bytes().to_vec();
    stream.extend([0_u8; 16]); // 全零对象头
    stream.extend(0_u32.to_le_bytes()); // 根前缀读取器照读的 4 字节
    stream.extend_from_slice(&[0x11, 0x22]);
    let report = parse_maps_10_1(&stream).unwrap();

    assert_eq!(report.map.frames, []);
    assert_eq!(report.map.unknown_fields.len(), 1);
    assert_eq!(report.map.unknown_fields[0].offset, 20);
    assert_eq!(report.map.unknown_fields[0].bytes, [0, 0, 0, 0, 0x11, 0x22]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("空引用标记"))
    );
}

#[test]
fn only_first_frame_is_parsed_when_count_exceeds_one() {
    let mut body = frame_body("甲框", "", "PROJCS[\"X\"]");
    body.extend(suffix_chain());
    let stream = maps_stream(3, &body, &[0x55, 0x66]);
    let report = parse_maps_10_1(&stream).unwrap();

    assert_eq!(report.map.frames.len(), 1);
    assert_eq!(report.map.frames[0].name, "甲框");
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("其余 2 个数据框对象未解析"))
    );
    // 第 2/3 个数据框对象与循环尾部都落在未知尾部中。
    let unknown = &report.map.frames[0].unknown_fields[0];
    assert_eq!(unknown.bytes.len(), stream.len() - unknown.offset as usize);
}

#[test]
fn empty_spatial_reference_yields_frame_without_crs() {
    // 嵌套空间参考为 16 零字节空引用标记（样本语义：未设置坐标系）。
    let mut body = SAMPLE_VERSION.to_le_bytes().to_vec();
    body.extend(encoded("空框"));
    body.extend(encoded(""));
    body.extend([0_u8; 16]);
    body.extend(suffix_chain());
    let stream = maps_stream(1, &body, &[]);
    let report = parse_maps_10_1(&stream).unwrap();

    let frame = &report.map.frames[0];
    assert_eq!(frame.crs, None);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("未设置坐标系"))
    );
}

#[test]
fn parsed_legend_versions_are_reported_for_old_and_current_layouts() {
    for version in [1_u16, 5] {
        let mut body = SAMPLE_VERSION.to_le_bytes().to_vec();
        body.extend(encoded("图例测试框"));
        body.extend(encoded(""));
        body.extend([0_u8; 16]); // Map 空间参考
        body.extend(suffix_chain_with_legend(version));
        let report = parse_maps_10_1(&maps_stream(1, &body, &[])).unwrap();

        assert!(report.diagnostics.iter().any(|line| {
            line.contains(&format!("MapSurround Legend 条目 1：主体版本 {version}"))
        }));
        assert!(
            report
                .diagnostics
                .iter()
                .any(|line| line.contains("书签计数 0"))
        );
    }
}

#[test]
fn nonempty_aoi_bookmark_is_consumed() {
    let mut body = SAMPLE_VERSION.to_le_bytes().to_vec();
    body.extend(encoded("书签测试框"));
    body.extend(encoded(""));
    body.extend([0_u8; 16]); // Map 空间参考
    body.extend(suffix_chain_with_aoi_bookmark());
    let report = parse_maps_10_1(&maps_stream(1, &body, &[])).unwrap();

    assert!(
        report
            .diagnostics
            .iter()
            .any(|line| line.contains("书签计数 1"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|line| line.contains("书签条目 1/1"))
    );
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|line| line.contains("后缀读取停止：书签条目 0"))
    );
}

#[test]
fn truncated_nonempty_aoi_bookmark_stops_at_its_body_and_keeps_tail() {
    let mut body = SAMPLE_VERSION.to_le_bytes().to_vec();
    body.extend(encoded("书签测试框"));
    body.extend(encoded(""));
    body.extend([0_u8; 16]); // Map 空间参考
    let mut suffix = suffix_chain_with_aoi_bookmark();
    suffix.pop(); // 破坏名称字符串的 UTF-16LE 终止符，模拟短读
    body.extend(suffix);
    let report = parse_maps_10_1(&maps_stream(1, &body, &[])).unwrap();

    assert!(
        report
            .diagnostics
            .iter()
            .any(|line| line.contains("后缀读取停止：书签条目 0"))
    );
    assert!(!report.map.frames[0].unknown_fields.is_empty());
}

#[test]
fn negative_and_over_limit_counts_are_rejected() {
    let mut negative = (-1_i32).to_le_bytes().to_vec();
    negative.extend([0; 24]);
    let error = parse_maps_10_1(&negative).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);

    let mut over_limit = (MAX_MAP_COUNT as i32 + 1).to_le_bytes().to_vec();
    over_limit.extend([0; 24]);
    let error = parse_maps_10_1(&over_limit).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
fn non_map_first_class_is_rejected_without_skipping() {
    let mut stream = 1_i32.to_le_bytes().to_vec();
    let mut class_id = MAP_CLASS_ID;
    class_id[0] = 0x77; // 任意非 Map 类标识
    stream.extend(class_id);
    stream.extend(1_u32.to_le_bytes());
    stream.extend([0xff; 8]);
    let error = parse_maps_10_1(&stream).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert!(error.to_string().contains("不是 Map 类"));
}

#[test]
fn unknown_nested_class_fails_with_explicit_error() {
    let mut body = SAMPLE_VERSION.to_le_bytes().to_vec();
    body.extend(encoded("框"));
    body.extend(encoded(""));
    let mut nested = [0_u8; 16];
    nested[0] = 0x99; // 非 PCS、非全零的嵌套类标识
    body.extend(nested);
    body.extend(7_u32.to_le_bytes());
    let stream = maps_stream(1, &body, &[]);
    let error = parse_maps_10_1(&stream).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
}

#[test]
fn truncated_streams_fail_without_partial_model() {
    let tail = [0xaa, 0xbb];
    let stream = sample_stream(&tail);
    // 前缀 + 后缀链的终点：截断进入其内部的任何长度都必须整体失败
    //（全部严格读取器都是事务性的，后缀截断同样属于失败而非停止点）。
    let suffix_end = stream.len() - tail.len();
    assert!(suffix_end > 250, "完整输入应覆盖所有字段区域");
    for length in 0..suffix_end {
        assert!(
            parse_maps_10_1(&stream[..length]).is_err(),
            "长度 {length} 不应解析成功"
        );
    }
    // 截断落在书签计数之后的未知尾部时后缀已完整，解析成功且未知字节随之
    // 缩短；恰好截到终点时未知字节为空（unknown_fields 无条目）。
    let report = parse_maps_10_1(&stream[..suffix_end]).unwrap();
    assert_eq!(report.map.frames[0].unknown_fields, []);
    for length in (suffix_end + 1)..stream.len() {
        let report = parse_maps_10_1(&stream[..length]).unwrap();
        assert_eq!(
            report.map.frames[0].unknown_fields[0].bytes.len(),
            length - suffix_end
        );
    }
    assert!(parse_maps_10_1(&stream).is_ok());
    assert!(parse_maps_10_1(&[]).is_err());
}

#[test]
fn resource_limit_rejects_oversized_declared_name() {
    // 声明长度超过 max_bytes：在任何读取与分配之前显式拒绝。
    let mut body = SAMPLE_VERSION.to_le_bytes().to_vec();
    body.extend(u32::MAX.to_le_bytes());
    body.extend([0x41; 8]);
    let stream = maps_stream(1, &body, &[]);
    let error = parse_maps_10_1_with_limits(&stream, MAX_MAP_COUNT, 16).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    // 限额同样转发给嵌套 PCS：WKT 超限时同样拒绝（小 WKT 流不受影响）。
    let mut short = frame_body("框", "", "P");
    short.extend(suffix_chain());
    let short = maps_stream(1, &short, &[]);
    assert!(parse_maps_10_1_with_limits(&short, MAX_MAP_COUNT, 16).is_ok());
    let mut long_wkt = frame_body("框", "", "PROJCS[\"超限WKT字符串\"]");
    long_wkt.extend(suffix_chain());
    let long_wkt = maps_stream(1, &long_wkt, &[]);
    let error = parse_maps_10_1_with_limits(&long_wkt, MAX_MAP_COUNT, 16).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

#[test]
#[ignore = "需要公开 USNationalGrid 地图包的 MXD"]
fn usng_map_reads_large_group_before_layout() {
    use std::io::Read;

    let mut document =
        cfb::open(r"temp/overlay-public/bb84efb8aff54f8c9d9887a08fc269d5/v10\USNationalGrid.mxd")
            .unwrap();
    let mut read = |name| {
        let mut bytes = Vec::new();
        document
            .open_stream(name)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    };
    let maps = read("/Maps");
    let page = read("/PageLayout");
    let report = parse_mxd_streams_10_1_with_limits(
        &maps,
        Some(&page),
        None,
        MAX_MAP_COUNT,
        16 * 1024 * 1024,
    )
    .unwrap();
    assert_eq!(report.confirmed_tail, Some((maps.len() - 4, 1)));
    let layout = report.page_layout.unwrap();
    assert_eq!(layout.consumed_elements, 79);
    assert_eq!(layout.consumed_end_offset(), page.len());
    assert!(layout.tail_error.is_none());
    let grids = layout
        .map_frames
        .iter()
        .flat_map(|frame| &frame.grids)
        .filter_map(|grid| grid.mgrs_grid.as_ref())
        .collect::<Vec<_>>();
    assert_eq!(grids.len(), 1);
}
