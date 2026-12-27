use super::*;
use crate::layers::layer_list::LayerBodyPrefix10_1;
use crate::mapping::{envelope_reference_to_model, feature_layer_source, raster_node};
use crate::model::{CoordinateSystem, LayerNode};
use crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;
use std::io::ErrorKind;

mod coordinate_systems;
mod layers;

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
