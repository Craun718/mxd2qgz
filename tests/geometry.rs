//! `objects::geometry` 的单元测试：Polyline 对象体（`IPersistStream::Load`
//! 版本 2 布局）的合成输入与仓库参考样本形态镜像。全部为合成或样本字节
//! 形态镜像，不依赖外部文件；样本吻合为辅助观察，不构成对读取器正确性的
//! 验证（见 `docs/arcmap-10.1-geometry.md`）。

use mxd2qgz::objects::envelope::SpatialReferenceEntry10_1;
use mxd2qgz::objects::geometry::{
    GeometryBody10_1, MULTIPOINT_CLASS_ID, MultipointBody10_1, MultipointRecord10_1,
    POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID, PointBody10_1, PointRecord10_1,
    PolylineBody10_1, read_geometry_body_10_1, read_geometry_body_of_class_10_1,
    read_multipoint_body_10_1, read_point_body_10_1, read_polygon_body_10_1,
    read_polyline_body_10_1,
};
use mxd2qgz::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;
use mxd2qgz::storage::object_refs::RefTable10_1;
use mxd2qgz::stream::reader::Reader;
use std::io::ErrorKind;

/// 样本键 1618（/Maps:0x18724）记录块的 80 字节字节形态：类型 3、包络
/// (37398133.4893, 2528216.1470, 37398162.2060, 2528216.1470)、路径数 1、
/// 点数 2、路径起始 `[0]`、2 个二维点（辅助观察镜像）。
const SAMPLE_RECORD_KEY_1618: [u8; 80] = [
    0x03, 0x00, 0x00, 0x00, 0x07, 0x2a, 0xea, 0xab, 0x33, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12,
    0xec, 0x49, 0x43, 0x41, 0x40, 0xf1, 0xa5, 0x91, 0x34, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12,
    0xec, 0x49, 0x43, 0x41, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x07, 0x2a, 0xea, 0xab, 0x33, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12, 0xec, 0x49, 0x43, 0x41,
    0x40, 0xf1, 0xa5, 0x91, 0x34, 0xd5, 0x81, 0x41, 0x70, 0x4a, 0xd2, 0x12, 0xec, 0x49, 0x43, 0x41,
];

/// 版本 short + 声明长度 + 记录字节块 + 16 字节全零空标记（版本 2 的
/// LoadObject ISpatialReference 空引用，样本 16/16 形态）。
fn sample_shaped_body() -> Vec<u8> {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend((SAMPLE_RECORD_KEY_1618.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&SAMPLE_RECORD_KEY_1618);
    bytes.extend_from_slice(&[0_u8; 16]);
    bytes
}

/// 记录布局常量（44 + 路径数×4 + 点数×16）下的合成记录。
fn record_bytes(kind: u32, envelope: &[f64; 4], starts: &[u32], points: &[[f64; 2]]) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    for value in envelope {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend((starts.len() as u32).to_le_bytes());
    bytes.extend((points.len() as u32).to_le_bytes());
    for start in starts {
        bytes.extend(start.to_le_bytes());
    }
    for [x, y] in points {
        bytes.extend(x.to_le_bytes());
        bytes.extend(y.to_le_bytes());
    }
    bytes
}

/// 版本 short + 声明长度 + 记录 + 附加尾段的完整对象体。
fn body_with(version: u16, record: &[u8], tail: &[u8]) -> Vec<u8> {
    let mut bytes = version.to_le_bytes().to_vec();
    bytes.extend((record.len() as u32).to_le_bytes());
    bytes.extend_from_slice(record);
    bytes.extend_from_slice(tail);
    bytes
}

/// 合成包络坐标（次序关系与样本一致：d0 ≤ d2、d1 ≤ d3）。
const COORDS: [f64; 4] = [10.0, 20.0, 30.0, 40.0];
/// 两个合成点（落在包络角上，与样本「包络即点的包络」形态一致）。
const POINTS: [[f64; 2]; 2] = [[10.0, 20.0], [30.0, 40.0]];

/// 追加嵌套对象条目头（16 字节类标识 + 4 字节键；回引与新对象同构）。
fn push_entry_header(bytes: &mut Vec<u8>, class_id: &[u8; 16], key: u32) {
    bytes.extend_from_slice(class_id);
    bytes.extend(key.to_le_bytes());
}

/// 版本 1 布局的最小合法 PCS 对象体（与 tests/envelope.rs 同形）。
fn minimal_pcs_body(wkt: &str) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend((wkt.len() as u32).to_le_bytes());
    bytes.extend(wkt.as_bytes());
    bytes
}

fn register_pcs(table: &mut RefTable10_1, key: u32) {
    let mut header = Vec::new();
    push_entry_header(&mut header, &PROJECTED_COORDINATE_SYSTEM_CLASS_ID, key);
    mxd2qgz::storage::object_refs::read_object_entry_10_1(&mut Reader::new(&header), table)
        .unwrap();
}

#[test]
fn polyline_class_id_constant_matches_documented_guid() {
    // 证据：{30707210-52D5-11D0-A8F2-00608C85EDE5}，esri.clsid.xml 声明
    // Geometry.dll 模块；Geometry.dll 10.1.0.3035 GetClassID 0x719402d0 以
    // movq 复制常量 0x71a1187c（本轮取证，证据等级「确定的」）；内存序 =
    // Data1-3 小端 + Data4 原序，与样本 /Maps:0x18724 起的对象头逐字节相同
    // （辅助观察）。
    assert_eq!(
        POLYLINE_CLASS_ID,
        [
            0x10, 0x72, 0x70, 0x30, 0xd5, 0x52, 0xd0, 0x11, 0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85,
            0xed, 0xe5,
        ]
    );
    assert_ne!(POLYLINE_CLASS_ID, PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
}

/// 从记录块内按布局读取一个小端 double（期望值与输入字节同源，保证按位相等）。
fn record_f64(record: &[u8; 80], byte_offset: usize) -> f64 {
    f64::from_le_bytes(record[byte_offset..byte_offset + 8].try_into().unwrap())
}

#[test]
fn reads_sample_shaped_version_two_body_with_null_spatial_reference() {
    // 样本 16/16 形态：版本 2 + 80 字节记录 + 16 字节全零空标记。期望值从
    // 同一 fixture 字节解码（按位相等），不引入十进制近似。
    let bytes = sample_shaped_body();
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(body.version, 2);
    assert_eq!(body.record.kind, 3);
    assert_eq!(
        body.record.envelope,
        [
            record_f64(&SAMPLE_RECORD_KEY_1618, 4),
            record_f64(&SAMPLE_RECORD_KEY_1618, 12),
            record_f64(&SAMPLE_RECORD_KEY_1618, 20),
            record_f64(&SAMPLE_RECORD_KEY_1618, 28),
        ]
    );
    assert_eq!(body.record.path_starts, [0]);
    assert_eq!(body.record.points.len(), 2);
    assert_eq!(
        body.record.points[0],
        [
            record_f64(&SAMPLE_RECORD_KEY_1618, 48),
            record_f64(&SAMPLE_RECORD_KEY_1618, 56),
        ]
    );
    assert_eq!(
        body.record.points[1],
        [
            record_f64(&SAMPLE_RECORD_KEY_1618, 64),
            record_f64(&SAMPLE_RECORD_KEY_1618, 72),
        ]
    );
    // 样本值形态辅助观察：点的包络即记录包络（水平引线，Y0 == Y1）。
    assert_eq!(body.record.envelope[0], body.record.points[0][0]);
    assert_eq!(body.record.envelope[1], body.record.points[0][1]);
    assert_eq!(body.record.envelope[2], body.record.points[1][0]);
    assert_eq!(body.record.envelope[3], body.record.points[1][1]);
    assert_eq!(
        body.spatial_reference,
        Some(SpatialReferenceEntry10_1::Null)
    );
    // 恰好消费全部字节：6 字节包装头 + 80 字节记录 + 16 字节空标记。
    assert_eq!(reader.position(), bytes.len());
    assert!(table.is_empty());
}

#[test]
fn synthetic_record_round_trips_declared_layout() {
    let record = record_bytes(3, &COORDS, &[0], &POINTS);
    let bytes = body_with(2, &record, &[0_u8; 16]);
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(body.record.kind, 3);
    assert_eq!(body.record.envelope, COORDS);
    assert_eq!(body.record.path_starts, [0]);
    assert_eq!(body.record.points, POINTS);
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn reads_empty_geometry_record_of_four_bytes() {
    // ShapePolyline::Parse 对类型 0 提前返回（*consumed = 4）：4 字节记录、
    // 无包络无计数无点。版本 1 无空间参考段。
    let bytes = body_with(1, &0_u32.to_le_bytes(), b"tail");
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(body.version, 1);
    assert_eq!(body.record.kind, 0);
    assert!(body.record.path_starts.is_empty());
    assert!(body.record.points.is_empty());
    assert_eq!(body.spatial_reference, None);
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");
}

#[test]
fn old_versions_skip_spatial_reference_segment() {
    // 版本 ≤1：记录之后直接是后续数据（原生 `jl` 跳过 LoadObject 段）。
    let record = record_bytes(3, &COORDS, &[0], &POINTS);
    for version in [0, 1] {
        let bytes = body_with(version, &record, b"next");
        let mut table = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let body = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
        assert_eq!(body.version, version);
        assert_eq!(body.spatial_reference, None);
        assert_eq!(reader.read_bytes(4).unwrap(), b"next");
    }
}

#[test]
fn back_reference_spatial_reference_keeps_registration_table() {
    // 20 字节回引条目（既有键 30 = 样本 Map 的 PCS 键形态）。
    let mut table = RefTable10_1::new();
    register_pcs(&mut table, 30);
    table.register(7);
    let record = record_bytes(3, &COORDS, &[0], &POINTS);
    let mut bytes = body_with(2, &record, &[]);
    push_entry_header(&mut bytes, &PROJECTED_COORDINATE_SYSTEM_CLASS_ID, 30);
    bytes.extend_from_slice(b"tail");
    let mut reader = Reader::new(&bytes);
    let body = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(
        body.spatial_reference,
        Some(SpatialReferenceEntry10_1::BackReference {
            class_id: PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
            key: 30,
        })
    );
    assert_eq!(table.len(), 2);
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");
}

#[test]
fn nested_spatial_reference_uses_the_class_registered_for_the_key() {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let record = record_bytes(3, &COORDS, &[0], &POINTS);
    for (registered, wire_class) in [
        (PROJECTED_COORDINATE_SYSTEM_CLASS_ID, PROPERTY_SET_CLASS_ID),
        (PROPERTY_SET_CLASS_ID, PROJECTED_COORDINATE_SYSTEM_CLASS_ID),
    ] {
        let mut header = registered.to_vec();
        header.extend(30_u32.to_le_bytes());
        let mut refs = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();

        let mut bytes = body_with(2, &record, &[]);
        push_entry_header(&mut bytes, &wire_class, 30);
        bytes.extend(b"tail");
        let mut reader = Reader::new(&bytes);
        let result = read_polyline_body_10_1(&mut reader, usize::MAX, &mut refs);
        if registered == PROJECTED_COORDINATE_SYSTEM_CLASS_ID {
            assert_eq!(
                result.unwrap().spatial_reference,
                Some(SpatialReferenceEntry10_1::BackReference {
                    class_id: registered,
                    key: 30,
                })
            );
            assert_eq!(reader.read_bytes(4).unwrap(), b"tail");
        } else {
            assert_eq!(result.unwrap_err().kind(), ErrorKind::Unsupported);
            assert_eq!(reader.position(), 0);
        }
        assert_eq!(refs.len(), 1);
        assert!(refs.contains(30));
    }
}

#[test]
fn new_projected_spatial_reference_body_is_parsed() {
    // 新键 + 投影坐标系：嵌套 PCS 体被解析并消费。
    let record = record_bytes(3, &COORDS, &[0], &POINTS);
    let mut bytes = body_with(2, &record, &[]);
    push_entry_header(&mut bytes, &PROJECTED_COORDINATE_SYSTEM_CLASS_ID, 81);
    bytes.extend(minimal_pcs_body("PROJCS[\"x\"]"));
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    match body.spatial_reference {
        Some(SpatialReferenceEntry10_1::Projected { key, .. }) => assert_eq!(key, 81),
        other => panic!("嵌套 PCS 未解析: {other:?}"),
    }
    // 新键登记先于对象体解析（登记先于持久化的读侧对偶）。
    assert!(table.contains(81));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn rejects_versions_beyond_native_gate_and_negative_bit_patterns() {
    let record = record_bytes(3, &COORDS, &[0], &POINTS);
    for version in [3_u16, 4, 0x8000, 0xFFFF] {
        let bytes = body_with(version, &record, &[]);
        let mut table = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let error = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "版本 {version}");
        // 失败不推进游标、不修改登记表。
        assert_eq!(reader.position(), 0);
        assert!(table.is_empty());
    }
}

#[test]
fn rejects_declared_length_exceeding_resource_limit() {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(0xFFFF_FFFF_u32.to_le_bytes());
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    // max_bytes = 0：声明长度 0xFFFF_FFFF 被限额拒绝（原生无上限，较原生更严）。
    let error = read_polyline_body_10_1(&mut reader, 0, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    // 限额恰好容纳完整体时成功。
    let full = sample_shaped_body();
    let mut reader = Reader::new(&full);
    let record_len = 6 + SAMPLE_RECORD_KEY_1618.len() as usize;
    read_polyline_body_10_1(&mut reader, record_len, &mut table).unwrap();
    assert_eq!(reader.position(), full.len());
}

#[test]
fn rejects_truncated_bodies_at_every_prefix() {
    let bytes = sample_shaped_body();
    let mut table = RefTable10_1::new();
    table.register(5);
    for end in 0..bytes.len() {
        let mut table = table.clone();
        let mut reader = Reader::new(&bytes[..end]);
        assert!(
            read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).is_err(),
            "前缀长度 {end} 应失败"
        );
        // 失败不推进游标、不修改登记表（既有键保留、无新键）。
        assert_eq!(reader.position(), 0, "前缀长度 {end}");
        assert_eq!(table.len(), 1);
        assert!(table.contains(5));
    }
}

#[test]
fn rejects_inconsistent_lengths_and_degenerate_counts() {
    // 声明长度与布局常量不一致：44 + 1×4 + 2×16 = 80，构造 79 与 81。
    let mut record = record_bytes(3, &COORDS, &[0], &POINTS);
    record.pop();
    let bytes = body_with(2, &record, &[]);
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let error = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 原生同样拒绝的单点折线（0x80040221）。
    let single = record_bytes(3, &COORDS, &[0], &[[10.0, 20.0]]);
    let bytes = body_with(2, &single, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 声明长度 4 但类型非 0（原生会越界继续解析，本读取器拒绝）。
    let bytes = body_with(2, &3_u32.to_le_bytes(), &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 声明长度 44（无路径无点）：布局常量恰闭合，读为空集。
    let mut record = Vec::new();
    record.extend(3_u32.to_le_bytes());
    for value in COORDS {
        record.extend(value.to_le_bytes());
    }
    record.extend(0_u32.to_le_bytes());
    record.extend(0_u32.to_le_bytes());
    // 版本 2 在记录之后还有空间参考段：附 16 字节空标记。
    let bytes = body_with(2, &record, &[0_u8; 16]);
    let mut reader = Reader::new(&bytes);
    let body = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert!(body.record.path_starts.is_empty());
    assert!(body.record.points.is_empty());
    // 声明长度 4 但类型非 0 已拒绝；声明长度 0/1..3 不足头部，同样拒绝。
    for len in [0_u32, 1, 2, 3] {
        let mut bytes = 2_u16.to_le_bytes().to_vec();
        bytes.extend(len.to_le_bytes());
        bytes.extend([0_u8; 8]);
        let mut reader = Reader::new(&bytes);
        let error = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "声明长度 {len}");
    }
}

#[test]
fn unknown_nested_spatial_reference_class_is_unsupported_and_rolled_back() {
    // 新键 + 非投影坐标系类：Unsupported，游标与登记表整体回滚。
    let record = record_bytes(3, &COORDS, &[0], &POINTS);
    let mut bytes = body_with(2, &record, &[]);
    push_entry_header(&mut bytes, &[0xa5; 16], 90);
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let error = read_polyline_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(!table.contains(90));
}

#[test]
fn dispatch_closes_polyline_and_rejects_other_geometry_classes() {
    let bytes = sample_shaped_body();
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body: PolylineBody10_1 =
        read_geometry_body_of_class_10_1(&POLYLINE_CLASS_ID, &mut reader, usize::MAX, &mut table)
            .unwrap();
    assert_eq!(body.version, 2);
    assert_eq!(reader.position(), bytes.len());

    // 非闭合类：Unsupported，游标与登记表不动（本测试用非几何 CLSID 字节；
    // Polygon/Point/Multipoint 已闭合，见类型化分派测试）。
    let mut reader = Reader::new(&bytes);
    let other = [0xa5; 16];
    let error =
        read_geometry_body_of_class_10_1(&other, &mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

// ============================================================
// 第二轮：Polygon / Point / Multipoint（样本 0 实例，全部合成输入）
// ============================================================

/// 类标识常量逐字节复核（esri.clsid 声明 + .rdata 常量独立字节扫描唯一命中，
/// 内存序 = Data1-3 小端 + Data4 原序）。
#[test]
fn polygon_point_multipoint_class_ids_match_documented_guids() {
    assert_eq!(
        POLYGON_CLASS_ID,
        [
            0x42, 0xcb, 0xa5, 0x00, 0xda, 0x52, 0xd0, 0x11, 0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85,
            0xed, 0xe5,
        ]
    );
    assert_eq!(
        POINT_CLASS_ID,
        [
            0x41, 0xcb, 0xa5, 0x00, 0xda, 0x52, 0xd0, 0x11, 0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85,
            0xed, 0xe5,
        ]
    );
    assert_eq!(
        MULTIPOINT_CLASS_ID,
        [
            0x40, 0xcb, 0xa5, 0x00, 0xda, 0x52, 0xd0, 0x11, 0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85,
            0xed, 0xe5,
        ]
    );
}

/// 构造 Polyline/Polygon 共享布局的记录字节（类型 + 包络 + 路径/环数 + 点数 +
/// 起始数组 + 点集），期望值与输入同源（按位相等）。
fn shape_record_bytes(
    kind: u32,
    envelope: &[f64; 4],
    starts: &[u32],
    points: &[[f64; 2]],
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    for value in envelope {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend((starts.len() as u32).to_le_bytes());
    bytes.extend((points.len() as u32).to_le_bytes());
    for start in starts {
        bytes.extend(start.to_le_bytes());
    }
    for [x, y] in points {
        bytes.extend(x.to_le_bytes());
        bytes.extend(y.to_le_bytes());
    }
    bytes
}

#[test]
fn polygon_multi_ring_record_round_trips() {
    // 多环 Polygon：环数 2、环起始 [0, 3]、5 个点（第二环 3 点闭合三角）。
    // 证据：ShapePolygon 与 ShapePolyline 的解析槽同为 0x7197fc50，布局一致；
    // 样本 0 实例，纯合成输入。
    let starts = [0_u32, 3];
    let points = [
        [10.0, 20.0],
        [30.0, 20.0],
        [30.0, 40.0],
        [10.0, 20.0],
        [50.0, 20.0],
    ];
    let envelope = [10.0, 20.0, 50.0, 40.0];
    let record = shape_record_bytes(5, &envelope, &starts, &points);
    let bytes = body_with(2, &record, &[0_u8; 16]);
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_polygon_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(body.version, 2);
    assert_eq!(body.record.kind, 5);
    assert_eq!(body.record.envelope, envelope);
    assert_eq!(body.record.path_starts, starts);
    assert_eq!(body.record.points, points);
    assert_eq!(
        body.spatial_reference,
        Some(SpatialReferenceEntry10_1::Null)
    );
    // 恰好消费全部字节。
    assert_eq!(reader.position(), bytes.len());
    assert!(table.is_empty());
}

#[test]
fn polygon_empty_geometry_and_shared_gates() {
    // 空几何（恰 4 字节、类型 0）+ 版本 1 无空间参考段（共享解析器对 Polygon
    // 分支回填标记 5，读取器不关心回填值）。
    let bytes = body_with(1, &0_u32.to_le_bytes(), b"tail");
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_polygon_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(body.record.kind, 0);
    assert!(body.record.points.is_empty());
    assert_eq!(body.spatial_reference, None);
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");

    // 与 Polyline 共享解析器的同型拒绝：单点（0x80040221）、长度不一致、
    // 版本门（含负位模式）。
    let single = shape_record_bytes(5, &COORDS, &[0], &[[10.0, 20.0]]);
    let bytes = body_with(2, &single, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_polygon_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    let mut record = shape_record_bytes(5, &COORDS, &[0], &POINTS);
    record.pop();
    let bytes = body_with(2, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_polygon_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    for version in [3_u16, 0x8000] {
        let record = shape_record_bytes(5, &COORDS, &[0], &POINTS);
        let bytes = body_with(version, &record, &[]);
        let mut reader = Reader::new(&bytes);
        let error = read_polygon_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "版本 {version}");
        assert_eq!(reader.position(), 0);
    }
}

#[test]
fn legacy_dispatch_entry_still_routes_only_polyline() {
    // 兼容入口契约：签名/行为不变——Polygon 返回 Unsupported 且不推进游标；
    // 切换到类型化入口属整合轮工作（element_body.rs 为共享文件，本轮不动）。
    let record = shape_record_bytes(5, &COORDS, &[0], &POINTS);
    let bytes = body_with(2, &record, &[0_u8; 16]);
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let error =
        read_geometry_body_of_class_10_1(&POLYGON_CLASS_ID, &mut reader, usize::MAX, &mut table)
            .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

/// 构造 Point 记录字节（类型字 + X + Y + 可选 Z/M/ID）。
fn point_record_bytes(
    kind: u32,
    x: f64,
    y: f64,
    z: Option<f64>,
    m: Option<f64>,
    id: Option<u32>,
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    bytes.extend(x.to_le_bytes());
    bytes.extend(y.to_le_bytes());
    // 段序：Z → M → ID（ID 仅低字节 0x34 变体的 0x10000000 位可达）。
    if let Some(value) = z {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = m {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = id {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

#[test]
fn point_kind_table_round_trips() {
    // 类型字接受清单（全字匹配 + 低字节 0x34 变体）与期望长度（反编译表，
    // 样本 0 实例）：1=20、9=28(+Z)、0xb=36(+Z+M)、0x15=28(+M)、
    // 0x34 家族 = 20 + 8·Z位 + 8·M位 + 4·ID位（0x10000000 不在 0x2f000000
    // 掩码内，ID 段可达）。
    let cases: [(u32, usize, Option<f64>, Option<f64>, Option<u32>); 8] = [
        (1, 20, None, None, None),
        (9, 28, Some(3.5), None, None),
        (0xb, 36, Some(3.5), Some(-1.25), None),
        (0x15, 28, None, Some(-1.25), None),
        (0x34, 20, None, None, None),
        (0x8000_0034, 28, Some(3.5), None, None),
        (0xC000_0034, 36, Some(3.5), Some(-1.25), None),
        (0xD000_0034, 40, Some(3.5), Some(-1.25), Some(7)),
    ];
    for (kind, len, z, m, id) in cases {
        let record = point_record_bytes(kind, 1.5, 2.5, z, m, id);
        assert_eq!(record.len(), len, "类型字 0x{kind:08x} 布局长度");
        let bytes = body_with(1, &record, b"tail");
        let mut table = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let body = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
        assert_eq!(body.record.kind, kind, "类型字 0x{kind:08x}");
        assert_eq!(body.record.x, Some(1.5));
        assert_eq!(body.record.y, Some(2.5));
        assert_eq!(body.record.z, z, "类型字 0x{kind:08x} Z");
        assert_eq!(body.record.m, m, "类型字 0x{kind:08x} M");
        assert_eq!(body.record.id, id, "类型字 0x{kind:08x} ID");
        assert_eq!(body.spatial_reference, None);
        assert_eq!(reader.read_bytes(4).unwrap(), b"tail");
    }
}

#[test]
fn point_empty_record_and_rejections() {
    // 空点：恰 4 字节、类型字恰 0（原生 `if (uVar2 == 0)`，consumed = 4）。
    let bytes = body_with(1, &0_u32.to_le_bytes(), b"tail");
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(
        body.record,
        PointRecord10_1 {
            kind: 0,
            x: None,
            y: None,
            z: None,
            m: None,
            id: None,
        }
    );
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");

    // 长度 4 但类型非 0：原生会继续读 X/Y（越界未定义行为），本读取器拒绝。
    let bytes = body_with(1, &1_u32.to_le_bytes(), &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 声明长度与布局不一致（死空间）：类型 1 恰 20，构造 21。
    let mut record = point_record_bytes(1, 1.0, 2.0, None, None, None);
    record.push(0);
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 未知类型字（原生 0x8004020a 同拒）。
    for kind in [2_u32, 0x1000_0001, 0x1234_5678] {
        let record = point_record_bytes(kind, 1.0, 2.0, None, None, None);
        let bytes = body_with(1, &record, &[]);
        let mut reader = Reader::new(&bytes);
        let error = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::InvalidData, "类型字 0x{kind:08x}");
        assert_eq!(reader.position(), 0);
    }

    // 低字节 0x34 但含 0x2f000000 掩码位（= 0x01000000/0x02000000/
    // 0x04000000/0x08000000/0x20000000，不含 0x10000000 ID 位）：原生默认
    // 分支的门同拒。
    let record = point_record_bytes(0x2000_0034, 1.0, 2.0, None, None, None);
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // ID 位可达（0x10000000 不在掩码内）：0x1000_0034 = X + Y + ID，恰 24 字节。
    let record = point_record_bytes(0x1000_0034, 1.0, 2.0, None, None, Some(5));
    assert_eq!(record.len(), 24);
    let bytes = body_with(1, &record, b"tail");
    let mut reader = Reader::new(&bytes);
    let body = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(body.record.id, Some(5));
    assert_eq!(body.record.z, None);
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");

    // wrapper 原生长度门：声明长度 > 0x50 拒 0x80004005（80 字节栈缓冲）。
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(0x51_u32.to_le_bytes());
    bytes.extend([0_u8; 0x51]);
    let mut reader = Reader::new(&bytes);
    let error = read_point_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
}

#[test]
fn point_body_truncation_is_transactional() {
    // 版本 2 + 类型 1 记录 + 16 字节空标记的全前缀截断：失败不推进游标、不
    // 修改登记表（既有键保留）。
    let record = point_record_bytes(1, 1.5, 2.5, None, None, None);
    let bytes = body_with(2, &record, &[0_u8; 16]);
    let mut table = RefTable10_1::new();
    table.register(7);
    for end in 0..bytes.len() {
        let mut table = table.clone();
        let mut reader = Reader::new(&bytes[..end]);
        assert!(
            read_point_body_10_1(&mut reader, usize::MAX, &mut table).is_err(),
            "前缀长度 {end} 应失败"
        );
        assert_eq!(reader.position(), 0, "前缀长度 {end}");
        assert_eq!(table.len(), 1);
        assert!(table.contains(7));
    }
}

/// 构造 Multipoint 单点型记录字节（类型字 + X + Y + 可选 Z/M/ID）。
fn multipoint_single_record_bytes(
    kind: u32,
    x: f64,
    y: f64,
    z: Option<f64>,
    m: Option<f64>,
    id: Option<u32>,
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    bytes.extend(x.to_le_bytes());
    bytes.extend(y.to_le_bytes());
    if let Some(value) = z {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = m {
        bytes.extend(value.to_le_bytes());
    }
    if let Some(value) = id {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

#[test]
fn multipoint_single_kinds_round_trip() {
    // 单点型（低字节 1/9/0xb/0x15/0x34）：Z/M/ID 存在性按全字判别（原生语
    // 义）。0x40000009 验证「类型字带高位后恰值 9 的 Z 不再隐含」；带 ID 位
    // 的 0x34 + ID 位验证 ID 段读取（Multipoint 无 0x2f000000 门，与 Point 的掩码门不同）。
    let cases: [(u32, usize, Option<f64>, Option<f64>, Option<u32>); 4] = [
        (1, 20, None, None, None),
        (9, 28, Some(6.0), None, None),
        (0x4000_0009, 28, None, Some(-2.0), None),
        (0x9000_0034, 32, Some(6.0), None, Some(9)),
    ];
    for (kind, len, z, m, id) in cases {
        let record = multipoint_single_record_bytes(kind, 1.25, 3.75, z, m, id);
        assert_eq!(record.len(), len, "类型字 0x{kind:08x} 布局长度");
        let bytes = body_with(1, &record, b"tail");
        let mut table = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let body: MultipointBody10_1 =
            read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
        match &body.record {
            MultipointRecord10_1::Single {
                kind: got,
                x,
                y,
                z: gz,
                m: gm,
                id: gid,
            } => {
                assert_eq!(*got, kind);
                assert_eq!((*x, *y), (1.25, 3.75));
                assert_eq!(*gz, z);
                assert_eq!(*gm, m);
                assert_eq!(*gid, id);
            }
            other => panic!("类型字 0x{kind:08x} 应解析为 Single: {other:?}"),
        }
        assert_eq!(reader.read_bytes(4).unwrap(), b"tail");
    }
}

/// 构造 Multipoint 多点型记录字节（类型字 + 包络 + 点数 + 点集 + 段序
/// Z → M → ID）。
fn multipoint_multi_record_bytes(
    kind: u32,
    envelope: &[f64; 4],
    points: &[[f64; 2]],
    z: Option<([f64; 2], &[f64])>,
    m: Option<([f64; 2], &[f64])>,
    ids: Option<&[u32]>,
) -> Vec<u8> {
    let mut bytes = kind.to_le_bytes().to_vec();
    for value in envelope {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend((points.len() as u32).to_le_bytes());
    for [x, y] in points {
        bytes.extend(x.to_le_bytes());
        bytes.extend(y.to_le_bytes());
    }
    if let Some((range, values)) = z {
        bytes.extend(range[0].to_le_bytes());
        bytes.extend(range[1].to_le_bytes());
        for value in values {
            bytes.extend(value.to_le_bytes());
        }
    }
    if let Some((range, values)) = m {
        bytes.extend(range[0].to_le_bytes());
        bytes.extend(range[1].to_le_bytes());
        for value in values {
            bytes.extend(value.to_le_bytes());
        }
    }
    if let Some(values) = ids {
        for value in values {
            bytes.extend(value.to_le_bytes());
        }
    }
    bytes
}

#[test]
fn multipoint_multi_kinds_round_trip() {
    // 多点型（低字节 8/0x12/0x14/0x1c/0x35）：期望长度 = 40 + 16N + 尾随段
    // （Z/M 各 16+8N、ID 4N），段序 Z → M → ID。
    let envelope = [10.0, 20.0, 30.0, 40.0];

    // 类型 8、3 点、无尾随段：40 + 48 = 88。
    let points = [[10.0, 20.0], [30.0, 40.0], [20.0, 30.0]];
    let record = multipoint_multi_record_bytes(8, &envelope, &points, None, None, None);
    assert_eq!(record.len(), 88);
    let bytes = body_with(2, &record, &[0_u8; 16]);
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    match &body.record {
        MultipointRecord10_1::Multi {
            kind,
            envelope: env,
            points: pts,
            z_range,
            m_range,
            point_id,
            ..
        } => {
            assert_eq!(*kind, 8);
            assert_eq!(*env, envelope);
            assert_eq!(pts, &points);
            assert_eq!(*z_range, None);
            assert_eq!(*m_range, None);
            assert!(point_id.is_empty());
        }
        other => panic!("类型 8 应解析为 Multi: {other:?}"),
    }
    assert_eq!(
        body.spatial_reference,
        Some(SpatialReferenceEntry10_1::Null)
    );
    assert_eq!(reader.position(), bytes.len());

    // 类型 0x14（Z 隐含）、2 点：40 + 32 + (16+16) = 104。
    let two = [[10.0, 20.0], [30.0, 40.0]];
    let record = multipoint_multi_record_bytes(
        0x14,
        &envelope,
        &two,
        Some(([0.0, 9.0], &[1.0, 2.0])),
        None,
        None,
    );
    assert_eq!(record.len(), 104);
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let body = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    match &body.record {
        MultipointRecord10_1::Multi {
            z_range,
            point_z,
            m_range,
            point_m,
            point_id,
            ..
        } => {
            assert_eq!(*z_range, Some([0.0, 9.0]));
            assert_eq!(point_z, &[1.0, 2.0]);
            assert_eq!(*m_range, None);
            assert!(point_m.is_empty());
            assert!(point_id.is_empty());
        }
        other => panic!("类型 0x14 应解析为 Multi: {other:?}"),
    }
    assert_eq!(reader.position(), bytes.len());

    // 类型 0x12（Z、M 皆隐含）、1 点：40 + 16 + (16+8) + (16+8) = 104。
    let one = [[7.0, 8.0]];
    let record = multipoint_multi_record_bytes(
        0x12,
        &envelope,
        &one,
        Some(([1.0, 1.0], &[2.0])),
        Some(([3.0, 3.0], &[4.0])),
        None,
    );
    assert_eq!(record.len(), 104);
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let body = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    match &body.record {
        MultipointRecord10_1::Multi {
            z_range,
            point_z,
            m_range,
            point_m,
            ..
        } => {
            assert_eq!(*z_range, Some([1.0, 1.0]));
            assert_eq!(point_z, &[2.0]);
            assert_eq!(*m_range, Some([3.0, 3.0]));
            assert_eq!(point_m, &[4.0]);
        }
        other => panic!("类型 0x12 应解析为 Multi: {other:?}"),
    }

    // 类型 8 | 0x10000000（ID 位）、1 点：40 + 16 + 4 = 60（高位标志对多点
    // 型有效；与 Point 不同，Multipoint 无 0x2f000000 门）。
    let record =
        multipoint_multi_record_bytes(0x1000_0008, &envelope, &one, None, None, Some(&[42]));
    assert_eq!(record.len(), 60);
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let body = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    match &body.record {
        MultipointRecord10_1::Multi { point_id, .. } => assert_eq!(point_id, &[42]),
        other => panic!("类型 0x10000008 应解析为 Multi: {other:?}"),
    }
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn multipoint_empty_record_and_rejections() {
    // 空点集：原生只看类型字低字节（switch(uVar1 & 0xff) case 0）且完全不读
    // 内容；读取器要求恰 4 字节（较原生更严），类型字原样保留（0x300 验证
    // 「只看低字节」语义）。
    let bytes = body_with(1, &0x300_u32.to_le_bytes(), b"tail");
    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let body = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap();
    assert_eq!(body.record, MultipointRecord10_1::Empty { kind: 0x300 });
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");

    // 低字节 0 但声明长度 > 4：原生接受（内容不读），本读取器拒绝死空间。
    let mut record = 0x300_u32.to_le_bytes().to_vec();
    record.extend([0_u8; 4]);
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 未知低字节（原生 0x8004020a 同拒）。
    let record = multipoint_single_record_bytes(2, 1.0, 2.0, None, None, None);
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 多点型负点数：原生静默跳过建点（无显式错误），本读取器拒绝（较原生更
    // 严，与折线解析器 0x80040253 对齐）。
    let mut record = 8_u32.to_le_bytes().to_vec();
    for value in COORDS {
        record.extend(value.to_le_bytes());
    }
    record.extend(0xFFFF_FFFF_u32.to_le_bytes());
    let bytes = body_with(1, &record, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);

    // 多点型长度不一致（类型 8、1 点：40 + 16 = 56，构造 55）。
    let record = multipoint_multi_record_bytes(8, &COORDS, &[[10.0, 20.0]], None, None, None);
    let mut truncated = record.clone();
    truncated.pop();
    let bytes = body_with(1, &truncated, &[]);
    let mut reader = Reader::new(&bytes);
    let error = read_multipoint_body_10_1(&mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(reader.position(), 0);
    let _ = record;
}

#[test]
fn typed_dispatch_routes_all_four_classes_and_rejects_unknown() {
    // 四类最小体经类型化入口路由到对应变体；未知类 Unsupported 且整体回滚。
    let mut table = RefTable10_1::new();

    // Polyline：样本键 1618 形态。
    let polyline = sample_shaped_body();
    let mut reader = Reader::new(&polyline);
    match read_geometry_body_10_1(&POLYLINE_CLASS_ID, &mut reader, usize::MAX, &mut table).unwrap()
    {
        GeometryBody10_1::Polyline(body) => {
            assert_eq!(body.version, 2);
            assert_eq!(body.record.kind, 3);
        }
        other => panic!("Polyline 应路由到 Polyline 变体: {other:?}"),
    }
    assert_eq!(reader.position(), polyline.len());

    // Polygon：单环 + 版本 1。
    let polygon = body_with(1, &shape_record_bytes(5, &COORDS, &[0], &POINTS), b"tail");
    let mut reader = Reader::new(&polygon);
    match read_geometry_body_10_1(&POLYGON_CLASS_ID, &mut reader, usize::MAX, &mut table).unwrap() {
        GeometryBody10_1::Polygon(body) => assert_eq!(body.record.kind, 5),
        other => panic!("Polygon 应路由到 Polygon 变体: {other:?}"),
    }
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");

    // Point：类型 1。
    let point = body_with(
        1,
        &point_record_bytes(1, 1.0, 2.0, None, None, None),
        b"tail",
    );
    let mut reader = Reader::new(&point);
    match read_geometry_body_10_1(&POINT_CLASS_ID, &mut reader, usize::MAX, &mut table).unwrap() {
        GeometryBody10_1::Point(PointBody10_1 {
            record: PointRecord10_1 { kind, .. },
            ..
        }) => assert_eq!(kind, 1),
        other => panic!("Point 应路由到 Point 变体: {other:?}"),
    }
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");

    // Multipoint：空点集。
    let multipoint = body_with(1, &0_u32.to_le_bytes(), b"tail");
    let mut reader = Reader::new(&multipoint);
    match read_geometry_body_10_1(&MULTIPOINT_CLASS_ID, &mut reader, usize::MAX, &mut table)
        .unwrap()
    {
        GeometryBody10_1::Multipoint(MultipointBody10_1 {
            record: MultipointRecord10_1::Empty { .. },
            ..
        }) => {}
        other => panic!("Multipoint 应路由到 Multipoint 变体: {other:?}"),
    }
    assert_eq!(reader.read_bytes(4).unwrap(), b"tail");

    // 未知类：Unsupported，游标与登记表不动。
    let unknown = [0xa5; 16];
    let mut reader = Reader::new(&polyline);
    let error = read_geometry_body_10_1(&unknown, &mut reader, usize::MAX, &mut table).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

#[test]
fn polygon_record_preserves_trailing_bytes_before_its_spatial_reference() {
    use mxd2qgz::objects::geometry::read_polygon_body_10_1;
    let points = [[0.0, 0.0], [5.0, 0.0], [2.0, 5.0], [0.0, 0.0]];
    let mut record = record_bytes(5, &COORDS, &[0], &points);
    let trail = [0x5a; 20];
    record.extend(trail);
    let mut bytes = body_with(2, &record, &[0; 16]);
    let stop = bytes.len();
    bytes.push(0xbc);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let parsed = read_polygon_body_10_1(&mut reader, 4096, &mut table).unwrap();
    assert_eq!(parsed.record.points, points);
    assert_eq!(parsed.record.trailing_bytes, trail);
    assert_eq!(reader.position(), stop);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xbc]);
}

#[test]
fn geometry_bag_reads_cached_geometry_nested_members_and_shared_keys() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(90_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 32]); // 缓存包络。
    bytes.extend(GEOMETRY_BAG_CLASS_ID);
    bytes.extend(91_u32.to_le_bytes());
    bytes.extend(0xffff_u16.to_le_bytes()); // 负版本的空子集合。
    bytes.extend([0; 4 + 16 + 16 + 1]);
    bytes.extend(POINT_CLASS_ID);
    bytes.extend(90_u32.to_le_bytes()); // 回引头的类与首次登记不同。
    bytes.extend([0; 16]); // 空坐标系。
    bytes.push(3);
    let end = bytes.len();
    bytes.extend(0x1234_u16.to_le_bytes());

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let GeometryBody10_1::GeometryBag(body) =
        read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs).unwrap()
    else {
        panic!("缺少 GeometryBag");
    };
    assert_eq!(body.version, 1);
    assert!(matches!(
        body.cached_geometry.body.as_deref(),
        Some(GeometryBody10_1::Envelope(_))
    ));
    assert!(
        matches!(body.members[0].body.as_deref(), Some(GeometryBody10_1::GeometryBag(bag)) if bag.version == 0xffff && bag.members.is_empty())
    );
    assert!(matches!(
        body.members[1].entry,
        ObjectEntry10_1::BackReference {
            key: 90,
            class_id: POINT_CLASS_ID
        }
    ));
    assert_eq!(body.members[1].registered_class, Some(ENVELOPE_CLASS_ID));
    assert_eq!(
        body.cached_geometry.registered_class,
        Some(ENVELOPE_CLASS_ID)
    );
    assert_eq!(body.spatial_reference, SpatialReferenceEntry10_1::Null);
    assert_eq!(body.flags_byte, 3);
    assert_eq!(reader.position(), end);
    assert_eq!(reader.read_u16_le().unwrap(), 0x1234);
    assert!(refs.contains(90) && refs.contains(91));
}

#[test]
fn geometry_bag_references_check_the_registered_geometry_class() {
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut header = PROPERTY_SET_CLASS_ID.to_vec();
    header.extend(90_u32.to_le_bytes());
    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&header), &mut refs).unwrap();
    for is_member in [false, true] {
        let mut bytes = 1_u16.to_le_bytes().to_vec();
        bytes.extend(i32::from(is_member).to_le_bytes());
        if is_member {
            bytes.extend([0; 16]);
        }
        bytes.extend(POINT_CLASS_ID);
        bytes.extend(90_u32.to_le_bytes());
        bytes.extend([0; 17]);
        let mut reader = Reader::new(&bytes);
        let error = read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs)
            .unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), 1);
        assert!(refs.contains(90));
    }
}

#[test]
fn geometry_bag_negative_count_skips_members_and_reads_the_tail() {
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;

    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend([0; 32]); // 空缓存几何及空空间参考。
    bytes.extend([3, 0xab]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let GeometryBody10_1::GeometryBag(body) =
        read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs).unwrap()
    else {
        panic!("应读取 GeometryBag");
    };
    assert_eq!(body.declared_member_count, -1);
    assert!(body.members.is_empty());
    assert_eq!(body.spatial_reference, SpatialReferenceEntry10_1::Null);
    assert_eq!(body.flags_byte, 3);
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xab]);
    assert!(refs.is_empty());
}

#[test]
fn geometry_bag_rejects_invalid_count_unknown_member_and_overdeep_bags() {
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;

    let mut invalid_version = 2_u16.to_le_bytes().to_vec();
    invalid_version.extend([0; 37]);
    let mut reader = Reader::new(&invalid_version);
    let mut refs = RefTable10_1::new();
    assert!(read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut invalid_count = vec![0, 0];
    invalid_count.extend(i32::MAX.to_le_bytes());
    let mut unknown_member = vec![0, 0, 1, 0, 0, 0];
    unknown_member.extend([0; 16]);
    unknown_member.extend([0x55; 16]);
    unknown_member.extend(12_u32.to_le_bytes());

    let mut deep = vec![0; 2 + 4 + 16 + 16 + 1];
    for key in 1_u32..=32 {
        let mut parent = vec![0, 0, 1, 0, 0, 0];
        parent.extend([0; 16]);
        parent.extend(GEOMETRY_BAG_CLASS_ID);
        parent.extend(key.to_le_bytes());
        parent.extend(deep);
        parent.extend([0; 17]);
        deep = parent;
    }
    for (bytes, kind) in [
        (invalid_count, ErrorKind::InvalidData),
        (unknown_member, ErrorKind::Unsupported),
        (deep, ErrorKind::InvalidData),
    ] {
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert_eq!(
            read_geometry_body_10_1(&GEOMETRY_BAG_CLASS_ID, &mut reader, 4096, &mut refs)
                .unwrap_err()
                .kind(),
            kind
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn multi_patch_keeps_bounded_record_and_reads_spatial_reference_in_both_versions() {
    use mxd2qgz::objects::geometry::MULTIPATCH_CLASS_ID;

    for (version, record) in [
        (
            1_u16,
            &[
                0x39, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0x31, 0x32, 0x33, 0x34,
            ][..],
        ),
        (2, &[0, 0, 0, 0][..]),
    ] {
        let mut bytes = version.to_le_bytes().to_vec();
        bytes.extend((record.len() as u32).to_le_bytes());
        bytes.extend(record);
        bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
        bytes.extend(70_u32.to_le_bytes());
        let end = bytes.len();
        bytes.extend(0x1234_u16.to_le_bytes());
        let mut refs = RefTable10_1::new();
        register_pcs(&mut refs, 70);

        for cut in 0..end {
            let mut reader = Reader::new(&bytes[..cut]);
            assert!(
                read_geometry_body_10_1(&MULTIPATCH_CLASS_ID, &mut reader, 4096, &mut refs)
                    .is_err()
            );
            assert_eq!(reader.position(), 0);
            assert_eq!(refs.len(), 1);
        }
        let mut reader = Reader::new(&bytes);
        assert!(
            read_geometry_body_10_1(
                &MULTIPATCH_CLASS_ID,
                &mut reader,
                record.len() - 1,
                &mut refs
            )
            .is_err()
        );
        assert_eq!(reader.position(), 0);
        let GeometryBody10_1::MultiPatch(body) =
            read_geometry_body_10_1(&MULTIPATCH_CLASS_ID, &mut reader, 4096, &mut refs).unwrap()
        else {
            panic!("缺少 MultiPatch");
        };
        assert_eq!(body.version, version);
        assert_eq!(body.record_bytes, record);
        assert!(matches!(
            body.spatial_reference,
            SpatialReferenceEntry10_1::BackReference { key: 70, .. }
        ));
        assert_eq!(reader.read_u16_le().unwrap(), 0x1234);
    }
}
