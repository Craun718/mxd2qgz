//! 尚未支持的 MXD 数据源类：连接/路径提取到模型，以及输出层拒绝时的诊断。
//!
//! 合成 `/Maps` 字节只用于验证「读取器已确认字段 → 模型 → 诊断」的接线；
//! 不证明 ArcMap 10.1 的真实写法，ArcMap/QGIS 人工验收未进行。

use mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID;
use mxd2qgz::layers::layer_list::class_id_hex;
use mxd2qgz::layers::raster_dataset_name::{
    INTERNET_TILED_LAYER_NAME_CLASS_ID, RASTER_DATASET_NAME_CLASS_ID,
};
use mxd2qgz::layers::wcs_name::{
    WCS_CONNECTION_NAME_CLASS_ID, WMS_CONNECTION_NAME_CLASS_ID, WMTS_CONNECTION_NAME_CLASS_ID,
};
use mxd2qgz::maps::map_object::MAP_CLASS_ID;
use mxd2qgz::maps::mxd_maps::parse_maps_10_1_with_limits;
use mxd2qgz::maps::standalone_table::TABLE_NAME_CLASS_ID;
use mxd2qgz::model::*;
use mxd2qgz::objects::dataset_name_more::{
    NETCDF_FEATURE_CLASS_NAME_CLASS_ID, XY_EVENT_SOURCE_NAME_CLASS_ID,
};
use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;
use mxd2qgz::objects::route_event_name::ROUTE_EVENT_SOURCE_NAME_CLASS_ID;
use mxd2qgz::objects::workspace_name::WORKSPACE_NAME_CLASS_ID;
use mxd2qgz::output::qgis::*;

/// 合成的 NetCDF 工作空间工厂 CLSID；只验证原样透传，不代表真实类标识。
const NETCDF_FACTORY: [u8; 16] = [0x11; 16];
/// RasterLayer 类标识 `{D02371C9-35F7-11D2-B1F2-00C04F8EDEFF}`（库内常量
/// 为 crate 私有，按 `layer_list.rs` 的同一字节数组在测试中重复声明）。
const RASTER_LAYER_CLASS_ID: [u8; 16] = [
    0xc9, 0x71, 0x23, 0xd0, 0xf7, 0x35, 0xd2, 0x11, 0xb1, 0xf2, 0x00, 0xc0, 0x4f, 0x8e, 0xde, 0xff,
];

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

fn header(class_id: [u8; 16], key: u32) -> Vec<u8> {
    let mut bytes = class_id.to_vec();
    bytes.extend(key.to_le_bytes());
    bytes
}

/// WorkspaceName 体：版本 1、路径、空第二路径、类型描述、空属性集、
/// 工厂标志 1、工厂 CLSID、尾随 int32。
fn workspace(key: u32, path: &str, factory: [u8; 16]) -> Vec<u8> {
    let mut bytes = header(WORKSPACE_NAME_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(encoded(path));
    bytes.extend(encoded(""));
    bytes.extend(encoded("类型描述"));
    bytes.extend([0; 16]);
    bytes.push(1);
    bytes.extend(factory);
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

/// TableName 体（事件表来源）：版本 1、三条字符串、WorkspaceName 槽。
fn table_name(key: u32, name: &str, workspace_key: u32, path: &str) -> Vec<u8> {
    let mut bytes = header(TABLE_NAME_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(encoded(name));
    bytes.extend(encoded(""));
    bytes.extend(encoded(""));
    bytes.extend(workspace(
        workspace_key,
        path,
        SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID,
    ));
    bytes
}

/// FeatureLayer 条目（标志 1）：数据源之后放一个未知类渲染器对象，读取器
/// 在该对象头处成功停止，条目仍携带已解析前缀。
fn feature_layer(key: u32, data_source: &[u8]) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(header(FEATURE_LAYER_CLASS_ID, key));
    bytes.extend(34_u16.to_le_bytes());
    bytes.extend(encoded("来源图层"));
    bytes.extend(encoded(""));
    bytes.extend(0xFFFF_u16.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(data_source);
    bytes.extend([0x55; 16]);
    bytes.extend((key + 100).to_le_bytes());
    bytes
}

/// RasterLayer v17 条目（标志 2，ExtraSafe 有界）：名称列表后为合成读取器
/// 已验证的空槽与版本门字段（与 `raster_layer.rs` 的测试布局一致）。
fn raster_layer(key: u32, names: &[u8]) -> Vec<u8> {
    let mut body = 17_i32.to_le_bytes().to_vec();
    body.extend(encoded("栅格图层"));
    body.extend(encoded(""));
    body.extend([0; 6]);
    body.extend(1_i32.to_le_bytes());
    body.extend(names);
    body.extend(encoded(""));
    body.extend([0; 16]);
    body.extend([0; 22]);
    for size in [4, 4, 8, 32, 8, 16] {
        body.resize(body.len() + size, 0);
    }
    body.extend(encoded("尾段"));
    body.extend([0; 16]);
    body.extend([0; 32]);
    body.extend([0; 20]);
    body.extend(2_u16.to_le_bytes());
    body.extend([0; 20]);
    body.extend(1_u16.to_le_bytes());
    body.extend([0; 26]);
    body.extend(1_u16.to_le_bytes());
    body.extend(encoded(""));
    body.extend(encoded(""));
    body.extend([0; 16]);
    body.extend(0_u32.to_le_bytes());
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend((20 + body.len() as u32).to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend(header(RASTER_LAYER_CLASS_ID, key));
    bytes.extend(body);
    bytes
}

/// 合成 /Maps：根数量 1、Map 对象（版本 51、空空间参考）、图层列表。
/// 列表之后的 Map 后缀字段以零填充：各循环计数读到 0 即结束，活动图层
/// 索引与根尾值同样为 0；后缀停止点不影响已构造的图层节点。
fn maps_with(entry: Vec<u8>) -> Vec<u8> {
    let mut bytes = 1_u32.to_le_bytes().to_vec();
    bytes.extend(header(MAP_CLASS_ID, 1));
    bytes.extend(51_u16.to_le_bytes());
    bytes.extend(encoded("合成框"));
    bytes.extend(encoded(""));
    bytes.extend([0; 16]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(entry);
    bytes.extend([0; 4096]);
    bytes
}

fn source_of(maps: &[u8]) -> Option<DataSource> {
    let report = parse_maps_10_1_with_limits(maps, 4, 1 << 20).expect("合成 /Maps 应可解析");
    let frame = &report.map.frames[0];
    let [LayerNode::Layer(layer)] = frame.children.as_slice() else {
        panic!("应恰好构造一个图层节点：{:?}", frame.children);
    };
    layer.source.clone()
}

fn netcdf_feature_class(path: Option<(&str, [u8; 16])>) -> Vec<u8> {
    let mut bytes = header(NETCDF_FEATURE_CLASS_NAME_CLASS_ID, 3);
    bytes.extend(1_u16.to_le_bytes());
    for text in ["变量", "", "", ""] {
        bytes.extend(encoded(text));
    }
    bytes.extend([0; 8]);
    match path {
        Some((path, factory)) => bytes.extend(workspace(4, path, factory)),
        None => bytes.extend([0; 16]),
    }
    bytes.extend([0; 16 * 4]);
    bytes
}

fn xy_event_source(workspace_path: Option<&str>) -> Vec<u8> {
    let mut bytes = header(XY_EVENT_SOURCE_NAME_CLASS_ID, 5);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(encoded("事件源"));
    bytes.extend(encoded(""));
    match workspace_path {
        Some(path) => bytes.extend(table_name(6, "events", 7, path)),
        None => bytes.extend([0; 16]),
    }
    bytes.extend([0; 16]);
    bytes.extend([0; 16]);
    bytes
}

fn route_event_source(workspace_path: Option<&str>) -> Vec<u8> {
    let mut bytes = header(ROUTE_EVENT_SOURCE_NAME_CLASS_ID, 8);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(encoded(""));
    bytes.extend(encoded(""));
    bytes.extend([0; 16]);
    match workspace_path {
        Some(path) => bytes.extend(table_name(9, "events", 10, path)),
        None => bytes.extend([0; 16]),
    }
    bytes.extend([0; 16]);
    bytes
}

fn tiled_layer_name() -> Vec<u8> {
    let mut bytes = header(INTERNET_TILED_LAYER_NAME_CLASS_ID, 31);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(encoded("http://tiles.example/service"));
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes
}

/// 合成属性值：只覆盖 URL 提取所需的 VT_BSTR 与非字符串 VT_I4。
enum Property<'a> {
    Str(&'a str),
    Int(i32),
}

/// PropertySet 体：版本 1、计数、键值对。键为 AfCore String，值为 Variant。
fn property_set(key: u32, entries: &[(&str, Property<'_>)]) -> Vec<u8> {
    let mut bytes = header(PROPERTY_SET_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend((entries.len() as u32).to_le_bytes());
    for (name, value) in entries {
        bytes.extend(encoded(name));
        match value {
            Property::Str(text) => {
                bytes.extend(8_u16.to_le_bytes());
                bytes.extend(encoded(text));
            }
            Property::Int(number) => {
                bytes.extend(3_u16.to_le_bytes());
                bytes.extend(number.to_le_bytes());
            }
        }
    }
    bytes
}

/// WMS/WMTS/WCS 连接名体：版本后跟首个 IPropertySet 槽。
fn ogc_connection_name(
    class_id: [u8; 16],
    key: u32,
    property_key: u32,
    entries: &[(&str, Property<'_>)],
) -> Vec<u8> {
    let mut bytes = header(class_id, key);
    bytes.extend(1_i16.to_le_bytes());
    bytes.extend(property_set(property_key, entries));
    bytes
}

fn raster_dataset_name() -> Vec<u8> {
    let mut bytes = header(RASTER_DATASET_NAME_CLASS_ID, 32);
    bytes.extend(4_i32.to_le_bytes());
    for text in ["data", "", "", ""] {
        bytes.extend(encoded(text));
    }
    bytes.extend([0; 16]);
    bytes.extend([0; 8]);
    bytes
}

fn crs() -> CoordinateSystem {
    CoordinateSystem {
        definition: "EPSG:4326".into(),
        projected: None,
        unknown_fields: vec![],
    }
}

fn layer(name: &str, kind: LayerKind, source: Option<DataSource>) -> LayerNode {
    LayerNode::Layer(Layer {
        name: name.into(),
        source_offset: None,
        visible: true,
        kind,
        source,
        raster_band_sources: Vec::new(),
        drawing: None,
        raster_drawing: None,
        labeling: None,
        crs: Some(crs()),
        extent: None,
        unknown_fields: vec![],
    })
}

fn map(children: Vec<LayerNode>) -> Map {
    Map {
        name: Some("来源测试".into()),
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children,
            crs: Some(crs()),
            extent: None,
            unknown_fields: vec![],
        }],
        layout: None,
        unknown_fields: vec![],
    }
}

fn render(model: &Map) -> Result<QgsOutput, std::io::Error> {
    let options = WriteOptions::new("/tmp/source");
    to_qgs(model, &options, "/tmp/output")
}

fn sole_layer(model: &Map) -> DataSource {
    let [LayerNode::Layer(layer)] = model.frames[0].children.as_slice() else {
        panic!("模型应恰好有一个图层");
    };
    layer.source.clone().expect("图层应有数据源")
}

#[test]
fn netcdf_feature_class_projects_workspace_path_and_factory() {
    let source = source_of(&maps_with(feature_layer(
        2,
        &netcdf_feature_class(Some(("D:/data/netcdf", NETCDF_FACTORY))),
    )))
    .expect("NetCDF 要素类应构造数据源");
    assert_eq!(
        source,
        DataSource {
            provider: None,
            path: Some("D:/data/netcdf".into()),
            connection: None,
            workspace_factory: Some(NETCDF_FACTORY),
            unknown_fields: vec![],
        }
    );
}

#[test]
fn netcdf_feature_class_without_workspace_stays_none() {
    assert!(source_of(&maps_with(feature_layer(2, &netcdf_feature_class(None),))).is_none());
}

#[test]
fn xy_and_route_event_sources_project_event_table_workspace() {
    let xy = sole_layer(&model_of(&xy_event_source(Some("C:/events"))));
    assert_eq!(
        (
            xy.path.as_deref(),
            xy.connection.as_deref(),
            xy.workspace_factory
        ),
        (
            Some("C:/events"),
            None,
            Some(SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID)
        )
    );
    let route = sole_layer(&model_of(&route_event_source(Some("C:/routes"))));
    assert_eq!(
        (route.path.as_deref(), route.connection.as_deref()),
        (Some("C:/routes"), None)
    );
}

fn model_of(data_source: &[u8]) -> Map {
    let maps = maps_with(feature_layer(2, data_source));
    let report = parse_maps_10_1_with_limits(&maps, 4, 1 << 20).unwrap();
    report.map
}

#[test]
fn event_sources_without_event_table_stay_none() {
    assert!(source_of(&maps_with(feature_layer(2, &xy_event_source(None),))).is_none());
    assert!(source_of(&maps_with(feature_layer(2, &route_event_source(None),))).is_none());
}

#[test]
fn internet_tiled_layer_name_projects_service_name_only() {
    let source = source_of(&maps_with(raster_layer(30, &tiled_layer_name())))
        .expect("瓦片图层名称应构造数据源");
    assert_eq!(
        (source.path.as_deref(), source.connection.as_deref()),
        (None, Some("http://tiles.example/service"))
    );
    assert!(source.workspace_factory.is_none());
}

#[test]
fn plain_raster_dataset_name_keeps_existing_projection() {
    let source = source_of(&maps_with(raster_layer(30, &raster_dataset_name())))
        .expect("普通栅格名称应构造数据源");
    // 工作空间为空槽：只保留数据集名，与既有投影一致。
    assert_eq!(
        (source.path.as_deref(), source.connection.as_deref()),
        (None, Some("data"))
    );
}

/// 三类 OGC 连接名经合成 `/Maps` 读取后，URL 原文进入 `connection`。
#[test]
fn ogc_connection_names_project_url_into_connection() {
    for class_id in [
        WMS_CONNECTION_NAME_CLASS_ID,
        WMTS_CONNECTION_NAME_CLASS_ID,
        WCS_CONNECTION_NAME_CLASS_ID,
    ] {
        let name = ogc_connection_name(
            class_id,
            33,
            81,
            &[
                ("URL", Property::Str("https://ogc.example/wms")),
                ("VERSION", Property::Str("1.3.0")),
                ("USER", Property::Str("reader")),
            ],
        );
        let maps = maps_with(raster_layer(30, &name));
        let report = parse_maps_10_1_with_limits(&maps, 4, 1 << 20).expect("合成 /Maps 应可解析");
        let [LayerNode::Layer(layer)] = report.map.frames[0].children.as_slice() else {
            panic!("应恰好构造一个图层节点");
        };
        let source = layer.source.clone().expect("URL 键应构造数据源");
        assert_eq!(
            source.connection.as_deref(),
            Some("https://ogc.example/wms")
        );
        assert!(source.path.is_none() && source.workspace_factory.is_none());
        // 诊断说明来源与版本，但不输出 URL 或凭据值。
        let notes: Vec<_> = report
            .diagnostics
            .iter()
            .filter(|line| line.contains("OGC 连接"))
            .collect();
        assert!(
            notes
                .iter()
                .any(|line| line.contains("已按键 URL 提取连接地址")),
            "{notes:?}"
        );
        assert!(
            notes.iter().any(|line| line.contains("VERSION=\"1.3.0\"")),
            "{notes:?}"
        );
        assert!(
            notes
                .iter()
                .any(|line| line.contains("USER") && line.contains("值未输出")),
            "{notes:?}"
        );
        assert!(
            !report
                .diagnostics
                .iter()
                .any(|line| line.contains("ogc.example")),
            "诊断不应输出 URL 值"
        );
    }
}

/// 缺键、非字符串值、空串时不构造数据源，诊断说明原因。
#[test]
fn ogc_connection_names_without_usable_url_stay_none() {
    let cases: [(&str, Vec<(&str, Property)>); 3] = [
        ("缺少 URL 键", vec![("VERSION", Property::Str("1.1.1"))]),
        ("URL 键的值不是字符串", vec![("URL", Property::Int(7))]),
        ("未提取连接地址", vec![("URL", Property::Str(""))]),
    ];
    for (reason, entries) in cases {
        let name = ogc_connection_name(WMS_CONNECTION_NAME_CLASS_ID, 33, 81, &entries);
        let maps = maps_with(raster_layer(30, &name));
        let report = parse_maps_10_1_with_limits(&maps, 4, 1 << 20).expect("合成 /Maps 应可解析");
        let [LayerNode::Layer(layer)] = report.map.frames[0].children.as_slice() else {
            panic!("应恰好构造一个图层节点");
        };
        assert!(layer.source.is_none(), "{reason}");
        assert!(
            report
                .diagnostics
                .iter()
                .any(|line| line.contains("OGC 连接") && line.contains(reason)),
            "{reason}：{:?}",
            report.diagnostics
        );
    }
}

#[test]
fn unknown_factory_error_reports_availability_without_values() {
    let mut model = map(vec![layer(
        "SDE",
        LayerKind::Vector,
        Some(DataSource {
            provider: Some("ogr".into()),
            path: Some("C:/secret/server.sde".into()),
            connection: Some("机密要素类".into()),
            workspace_factory: Some([0xab; 16]),
            unknown_fields: vec![],
        }),
    )]);
    let error = render(&model).expect_err("未知工厂必须拒绝整个写出");
    let message = error.to_string();
    assert!(message.contains(&class_id_hex(&[0xab; 16])), "{message}");
    assert!(message.contains("已提取连接名或服务名"), "{message}");
    assert!(message.contains("已提取路径"), "{message}");
    assert!(message.contains("模型 provider 为 \"ogr\""), "{message}");
    assert!(!message.contains("secret"), "{message}");
    assert!(!message.contains("机密"), "{message}");

    model.frames[0].children = vec![layer(
        "无路径",
        LayerKind::Vector,
        Some(DataSource {
            provider: None,
            path: None,
            connection: Some("http://tiles.example/service".into()),
            workspace_factory: None,
            unknown_fields: vec![],
        }),
    )];
    let message = render(&model).expect_err("缺少路径必须拒绝").to_string();
    assert!(message.contains("已提取连接名或服务名"), "{message}");
    assert!(message.contains("未提取路径"), "{message}");
    assert!(message.contains("模型未给出 provider"), "{message}");
    assert!(!message.contains("tiles.example"), "{message}");

    model.frames[0].children = vec![layer(
        "无工厂",
        LayerKind::Vector,
        Some(DataSource {
            provider: None,
            path: Some("data".into()),
            connection: Some("表".into()),
            workspace_factory: None,
            unknown_fields: vec![],
        }),
    )];
    let message = render(&model)
        .expect_err("有数据集名但无工厂必须拒绝")
        .to_string();
    assert!(message.contains("已提取连接名或服务名"), "{message}");
    assert!(message.contains("已提取路径"), "{message}");
}

#[test]
fn shapefile_and_file_gdb_regressions_are_unchanged() {
    let mut gdb = layer("FileGDB", LayerKind::Vector, None);
    if let LayerNode::Layer(l) = &mut gdb {
        l.source = Some(DataSource {
            provider: None,
            path: Some("data/example.gdb".into()),
            connection: Some("权籍调查".into()),
            workspace_factory: Some(FILE_GDB_WORKSPACE_FACTORY_CLASS_ID),
            unknown_fields: vec![],
        });
    }
    let mut shp = layer("Shapefile", LayerKind::Vector, None);
    if let LayerNode::Layer(l) = &mut shp {
        l.source = Some(DataSource {
            provider: None,
            path: Some("data".into()),
            connection: Some("parcels".into()),
            workspace_factory: Some(SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID),
            unknown_fields: vec![],
        });
    }
    let output = render(&map(vec![gdb, shp])).unwrap();
    let sources: Vec<_> = roxmltree::Document::parse(&output.xml)
        .unwrap()
        .descendants()
        .filter(|n| n.has_tag_name("datasource"))
        .map(|n| n.text().unwrap().to_owned())
        .collect();
    assert_eq!(sources.len(), 2, "{sources:?}");
    assert!(
        sources[0].ends_with("data/example.gdb|layername=权籍调查"),
        "{sources:?}"
    );
    assert!(sources[1].ends_with("data/parcels.shp"), "{sources:?}");
    assert!(
        output
            .diagnostics
            .iter()
            .all(|d| d.code != "unsupported-workspace-factory")
    );
}

#[test]
fn netcdf_model_is_rejected_with_factory_identity_and_availability() {
    // NetCDF 工作空间工厂未映射：整层失败，错误携带工厂类标识与提取情况。
    let model = model_of(&netcdf_feature_class(Some((
        "D:/data/netcdf",
        NETCDF_FACTORY,
    ))));
    let message = render(&model).expect_err("未知工厂必须拒绝").to_string();
    assert!(message.contains("没有数据集名"), "{message}");
    assert!(
        message.contains(&class_id_hex(&NETCDF_FACTORY)),
        "{message}"
    );
    assert!(message.contains("未提取连接名或服务名"), "{message}");
    assert!(message.contains("已提取路径"), "{message}");
    assert!(!message.contains("netcdf"), "{message}");
}
