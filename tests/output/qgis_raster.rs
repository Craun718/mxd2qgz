//! 栅格渲染器的投影、写出与 QGIS API 读回测试。

use mxd2qgz::layers::raster_renderer::{
    DISCRETE_COLOR_RENDERER_CLASS_ID, DiscreteColorRenderer10_1, RasterRendererPrefix10_1,
    RasterRendererShared10_1, RasterRendererSharedLayout10_1, RasterRendererSlot10_1,
};
use mxd2qgz::model::*;
use mxd2qgz::objects::color_ramp::ColorRampSlot10_1;
use mxd2qgz::output::qgis::*;
use mxd2qgz::output::qgis_raster::{raster_renderer_xml, raster_renderer_xml_with_diagnostics};
use mxd2qgz::raster_style_projection::project_raster_drawing;
use mxd2qgz::storage::object_refs::ObjectEntry10_1;
use roxmltree::Document;
use std::io::Read;
use std::path::Path;

const RASTER: [u8; 16] = [
    0x63, 0xd9, 0x91, 0x4c, 0x90, 0x33, 0xd2, 0x11, 0x8d, 0x25, 0x00, 0x00, 0xf8, 0x78, 0x05, 0x35,
];

fn crs() -> CoordinateSystem {
    CoordinateSystem {
        definition: "EPSG:4326".into(),
        projected: None,
        unknown_fields: vec![],
    }
}

fn extent() -> Extent {
    Extent {
        xmin: 0.,
        ymin: 0.,
        xmax: 1.,
        ymax: 1.,
    }
}

fn raster_layer(name: &str, drawing: RasterDrawing) -> LayerNode {
    LayerNode::Layer(Layer {
        name: name.into(),
        source_offset: None,
        visible: true,
        kind: LayerKind::Raster,
        source: Some(DataSource {
            provider: None,
            path: Some("data".into()),
            connection: Some("image.tif".into()),
            workspace_factory: Some(RASTER),
            unknown_fields: vec![],
        }),
        raster_band_sources: Vec::new(),
        drawing: None,
        raster_drawing: Some(drawing),
        labeling: None,
        crs: Some(crs()),
        extent: Some(extent()),
        unknown_fields: vec![],
    })
}

fn map(children: Vec<LayerNode>) -> Map {
    Map {
        name: Some("栅格测试".into()),
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children,
            crs: Some(crs()),
            extent: Some(extent()),
            unknown_fields: vec![],
        }],
        layout: None,
        unknown_fields: vec![],
    }
}

fn render(map: &Map) -> QgsOutput {
    let options = WriteOptions::new("/tmp/source");
    to_qgs(map, &options, "/tmp/output").unwrap()
}

fn rgb(r: u8, g: u8, b: u8, alpha: u8) -> Color {
    Color::Rgb { r, g, b, alpha }
}

/// 构造拉伸渲染器；`None` 表示该字段在源中不存在。
fn stretch(stretch_type: i32, deviations: Option<f64>) -> RasterRenderer {
    RasterRenderer::Stretch {
        band: 0,
        stretch_type,
        standard_deviations: deviations,
        invert: Some(false),
        background_value: Some(f64::NAN),
        min: None,
        max: None,
    }
}

/// 构造离散颜色渲染器槽：已解析的 `Discrete` 体，供投影测试直接使用。
fn discrete_slot(colors: Vec<u32>) -> RasterRendererSlot10_1 {
    RasterRendererSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: DISCRETE_COLOR_RENDERER_CLASS_ID,
            key: 1,
        },
        body: Some(RasterRendererPrefix10_1::Discrete(Box::new(
            DiscreteColorRenderer10_1 {
                version: 1,
                colors,
                text: String::new(),
                ramp: ColorRampSlot10_1::Null,
                shared: RasterRendererShared10_1 {
                    version: 1,
                    layout: RasterRendererSharedLayout10_1::Legacy([0; 4]),
                    shared_short_a: None,
                    shared_long_a: None,
                    shared_long_b: None,
                    shared_byte: None,
                    shared_short_b: None,
                    color_ramp: None,
                },
            },
        ))),
    }
}

/// 单次写出的 `<algorithm>`、`<limits>`、`<stdDevFactor>` 与 `<minValue>`/`<maxValue>`。
#[derive(Debug)]
struct Enhancement {
    algorithm: Option<String>,
    limits: Option<String>,
    std_dev_factor: Option<String>,
    min: Option<String>,
    max: Option<String>,
}

fn enhancement(xml: &str) -> Enhancement {
    let wrapped = format!("<root>{xml}</root>");
    let document = Document::parse(&wrapped).unwrap();
    fn text(document: &Document<'_>, tag: &str) -> Option<String> {
        document
            .descendants()
            .find(|n| n.has_tag_name(tag))
            .and_then(|n| n.text())
            .map(str::to_owned)
    }
    Enhancement {
        algorithm: text(&document, "algorithm"),
        limits: text(&document, "limits"),
        std_dev_factor: text(&document, "stdDevFactor"),
        min: text(&document, "minValue"),
        max: text(&document, "maxValue"),
    }
}

#[test]
fn paletted_xml_writes_values_colors_and_alpha() {
    let drawing = RasterDrawing {
        renderer: RasterRenderer::Colormap {
            entries: vec![
                RasterColorEntry {
                    value: 0,
                    color: rgb(0, 0, 0, 0),
                    label: "透明 <零>".into(),
                },
                RasterColorEntry {
                    value: 15,
                    color: rgb(0x12, 0xab, 0x34, 128),
                    label: String::new(),
                },
                RasterColorEntry {
                    value: 255,
                    color: rgb(255, 255, 255, 255),
                    label: "255".into(),
                },
            ],
        },
        notes: Vec::new(),
    };
    let xml = raster_renderer_xml(&drawing.renderer).unwrap();
    assert!(xml.starts_with("<rasterrenderer "), "{xml}");
    assert!(xml.contains("type=\"paletted\""), "{xml}");
    assert!(xml.contains("<colorPalette>"), "{xml}");
    let wrapped = format!("<root>{xml}</root>");
    let document = Document::parse(&wrapped).unwrap();
    let entries: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("paletteEntry"))
        .map(|n| {
            (
                n.attribute("value").unwrap().to_owned(),
                n.attribute("color").unwrap().to_owned(),
                n.attribute("alpha").unwrap().to_owned(),
                n.attribute("label").unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        entries,
        [
            ("0".into(), "#000000".into(), "0".into(), "透明 <零>".into()),
            ("15".into(), "#12ab34".into(), "128".into(), String::new()),
            ("255".into(), "#ffffff".into(), "255".into(), "255".into()),
        ]
    );
}

/// 离散颜色持久化元素按 `0xAARRGGBB` 解码；投影拆成 RGB 与 alpha，
/// 数组为空时投影为 `None` 并保留诊断。
#[test]
fn discrete_projection_decodes_argb_and_skips_empty_colors() {
    let (drawing, notes) = project_raster_drawing(&discrete_slot(vec![0xff11_2233, 0x8044_5566]));
    assert!(notes.is_empty(), "{notes:?}");
    let renderer = drawing.expect("应投影为离散颜色渲染器").renderer;
    assert_eq!(
        renderer,
        RasterRenderer::DiscreteColor {
            colors: vec![rgb(0x11, 0x22, 0x33, 0xff), rgb(0x44, 0x55, 0x66, 0x80)],
            effects: RasterDisplayEffects::default(),
        }
    );

    let (drawing, notes) = project_raster_drawing(&discrete_slot(Vec::new()));
    assert!(drawing.is_none());
    assert!(
        notes
            .first()
            .is_some_and(|note| note.starts_with("raster-discrete-partial:")),
        "{notes:?}"
    );
}

/// 离散颜色写出为 `paletted`：像元值取数组序号，颜色/alpha 取投影值，
/// 并始终输出索引近似诊断；空数组为致命错误。
#[test]
fn discrete_xml_is_paletted_with_index_values() {
    let renderer = RasterRenderer::DiscreteColor {
        colors: vec![rgb(0x11, 0x22, 0x33, 0xff), rgb(0x44, 0x55, 0x66, 0x80)],
        effects: RasterDisplayEffects::default(),
    };
    let output = raster_renderer_xml_with_diagnostics(&renderer).unwrap();
    assert!(output.xml.starts_with("<rasterrenderer "), "{}", output.xml);
    assert!(output.xml.contains("type=\"paletted\""), "{}", output.xml);
    assert!(output.xml.contains("band=\"1\""), "{}", output.xml);
    let wrapped = format!("<root>{}</root>", output.xml);
    let document = Document::parse(&wrapped).unwrap();
    let entries: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("paletteEntry"))
        .map(|n| {
            (
                n.attribute("value").unwrap().to_owned(),
                n.attribute("color").unwrap().to_owned(),
                n.attribute("alpha").unwrap().to_owned(),
                n.attribute("label").unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(
        entries,
        [
            ("0".into(), "#112233".into(), "255".into(), "0".into()),
            ("1".into(), "#445566".into(), "128".into(), "1".into()),
        ]
    );
    let diagnostic = output.diagnostics.first().expect("应有离散颜色诊断");
    assert!(
        diagnostic.starts_with("raster-discrete-index-approximate:"),
        "{diagnostic}"
    );
    // 诊断反映 10.1 Draw 静态语义：固定 0xAARRGGBB、不再提示红蓝互换，
    // 并说明取模回绕、NaN/±Inf 边界及 N < 256 背景槽条件。
    assert!(diagnostic.contains("0xAARRGGBB"), "{diagnostic}");
    assert!(!diagnostic.contains("红蓝"), "{diagnostic}");
    assert!(!diagnostic.contains("0xAABBGGRR"), "{diagnostic}");
    assert!(diagnostic.contains("欧几里得取模"), "{diagnostic}");
    assert!(diagnostic.contains("NaN/±Inf"), "{diagnostic}");
    assert!(diagnostic.contains("N=2 < 256"), "{diagnostic}");
    assert!(diagnostic.contains("table[2]"), "{diagnostic}");
    assert!(diagnostic.contains("掩码位为 1"), "{diagnostic}");

    // N >= 256 时诊断应说明无背景槽且走 32bpp。
    let colors_256 = (0..256)
        .map(|i| rgb(i as u8, 0, 0, 0xff))
        .collect::<Vec<_>>();
    let output_256 = raster_renderer_xml_with_diagnostics(&RasterRenderer::DiscreteColor {
        colors: colors_256,
        effects: RasterDisplayEffects::default(),
    })
    .unwrap();
    let diag_256 = output_256.diagnostics.first().expect("应有离散颜色诊断");
    assert!(diag_256.contains("N=256 >= 256"), "{diag_256}");
    assert!(diag_256.contains("无背景槽"), "{diag_256}");
    assert!(diag_256.contains("32bpp"), "{diag_256}");

    let error = raster_renderer_xml_with_diagnostics(&RasterRenderer::DiscreteColor {
        colors: Vec::new(),
        effects: RasterDisplayEffects::default(),
    })
    .unwrap_err();
    assert!(
        error.first().is_some_and(|e| e.starts_with("no-entries:")),
        "{error:?}"
    );
}

#[test]
fn rgb_xml_uses_one_based_bands() {
    let xml = raster_renderer_xml(&RasterRenderer::Rgb {
        red_band: 0,
        green_band: 1,
        blue_band: 2,
    })
    .unwrap();
    assert_eq!(
        xml,
        "<rasterrenderer alphaBand=\"-1\" blueBand=\"3\" greenBand=\"2\" opacity=\"1\" redBand=\"1\" type=\"multibandcolor\"/>"
    );
}

#[test]
fn stretch_xml_maps_each_enumerated_stretch_type() {
    // esriRasterStretchTypesEnum：0 NONE、1 DefaultFromSource、2 Custom、
    // 3 StandardDeviations、4 HistogramEqualize、5 MinimumMaximum、
    // 6 HistogramSpecification、7 PercentMinimumMaximum、8 ESRI、9 Count。
    let cases: [(i32, &str); 10] = [
        (0, "NoEnhancement"),
        (1, "NoEnhancement"),
        (2, "StretchToMinimumMaximum"),
        (3, "StretchToMinimumMaximum"),
        (4, "NoEnhancement"),
        (5, "StretchToMinimumMaximum"),
        (6, "NoEnhancement"),
        (7, "StretchToMinimumMaximum"),
        (8, "NoEnhancement"),
        (9, "NoEnhancement"),
    ];
    for (stretch_type, algorithm) in cases {
        let written =
            raster_renderer_xml_with_diagnostics(&stretch(stretch_type, Some(2.5))).unwrap();
        assert!(
            written
                .xml
                .contains("grayBand=\"1\" opacity=\"1\" type=\"singlebandgray\""),
            "{stretch_type}: {}",
            written.xml
        );
        assert_eq!(
            enhancement(&written.xml).algorithm.as_deref(),
            Some(algorithm),
            "{stretch_type}"
        );
        let unconverted = written
            .diagnostics
            .iter()
            .filter(|d| d.starts_with("raster-stretch-unconverted:"))
            .count();
        // Custom 在没有自定义 min/max 时也只留诊断（min/max 不在持久化流中）。
        let expects_diagnostic = matches!(stretch_type, 0 | 1 | 2 | 4 | 6 | 7 | 8 | 9);
        assert_eq!(
            unconverted,
            usize::from(expects_diagnostic),
            "{stretch_type}"
        );
        if expects_diagnostic {
            assert!(
                written.diagnostics[0].contains(&format!("（{stretch_type}）")),
                "{stretch_type}: {:?}",
                written.diagnostics
            );
        }
    }
}

#[test]
fn stretch_xml_writes_stddev_minmax_and_cumulative_cut_origins() {
    let written = raster_renderer_xml_with_diagnostics(&stretch(3, Some(2.5))).unwrap();
    let parsed = enhancement(&written.xml);
    assert_eq!(parsed.limits.as_deref(), Some("StdDev"));
    assert_eq!(parsed.std_dev_factor.as_deref(), Some("2.5"));
    assert_eq!((parsed.min.as_deref(), parsed.max.as_deref()), (None, None));
    assert!(written.diagnostics.is_empty(), "{:?}", written.diagnostics);

    let written = raster_renderer_xml_with_diagnostics(&stretch(5, None)).unwrap();
    let parsed = enhancement(&written.xml);
    assert_eq!(parsed.limits.as_deref(), Some("MinMax"));
    assert_eq!(parsed.std_dev_factor.as_deref(), Some("2"));
    assert!(written.diagnostics.is_empty(), "{:?}", written.diagnostics);

    let written = raster_renderer_xml_with_diagnostics(&stretch(7, None)).unwrap();
    assert_eq!(
        enhancement(&written.xml).limits.as_deref(),
        Some("CumulativeCut")
    );
    assert_eq!(written.diagnostics.len(), 1, "{:?}", written.diagnostics);
    assert!(
        written.diagnostics[0].contains("PercentMinimumMaximum（7）"),
        "{:?}",
        written.diagnostics
    );
}

#[test]
fn stretch_xml_writes_custom_min_max_when_model_has_them() {
    // CustomStretchMin/Max 不在持久化流中，投影层不会给出 min/max；写出层仍按
    // 模型契约处理外部构造的值。
    let renderer = RasterRenderer::Stretch {
        band: 2,
        stretch_type: 2,
        standard_deviations: None,
        invert: Some(false),
        background_value: None,
        min: Some(12.5),
        max: Some(77.5),
    };
    let written = raster_renderer_xml_with_diagnostics(&renderer).unwrap();
    let parsed = enhancement(&written.xml);
    assert_eq!(parsed.algorithm.as_deref(), Some("StretchToMinimumMaximum"));
    assert_eq!(parsed.limits.as_deref(), Some("None"));
    assert_eq!(
        (parsed.min.as_deref(), parsed.max.as_deref()),
        (Some("12.5"), Some("77.5"))
    );
    assert!(written.diagnostics.is_empty(), "{:?}", written.diagnostics);

    // 只有单侧、或含非有限值时不写 minValue/maxValue 并诊断。
    for (min, max) in [(Some(1.0), None), (Some(f64::NAN), Some(5.0))] {
        let renderer = RasterRenderer::Stretch {
            band: 2,
            stretch_type: 2,
            standard_deviations: None,
            invert: Some(false),
            background_value: None,
            min,
            max,
        };
        let written = raster_renderer_xml_with_diagnostics(&renderer).unwrap();
        let parsed = enhancement(&written.xml);
        assert!(
            parsed.min.is_none() && parsed.max.is_none(),
            "{min:?} {max:?}"
        );
        assert_eq!(parsed.limits.as_deref(), Some("MinMax"), "{min:?} {max:?}");
        assert_eq!(written.diagnostics.len(), 1, "{min:?} {max:?}");
    }
}

#[test]
fn stretch_xml_reports_invalid_standard_deviation() {
    let written = raster_renderer_xml_with_diagnostics(&stretch(3, Some(0.0))).unwrap();
    assert_eq!(
        enhancement(&written.xml).std_dev_factor.as_deref(),
        Some("2")
    );
    assert_eq!(written.diagnostics.len(), 1);
    assert!(
        written.diagnostics[0].contains("标准差参数 0"),
        "{:?}",
        written.diagnostics
    );

    let written = raster_renderer_xml_with_diagnostics(&stretch(3, None)).unwrap();
    assert_eq!(
        enhancement(&written.xml).std_dev_factor.as_deref(),
        Some("2")
    );
    assert!(
        written.diagnostics[0].contains("没有标准差参数"),
        "{:?}",
        written.diagnostics
    );
}

#[test]
fn stretch_xml_maps_invert_to_white_to_black_gradient() {
    let renderer = RasterRenderer::Stretch {
        band: 0,
        stretch_type: 5,
        standard_deviations: None,
        invert: Some(true),
        background_value: None,
        min: None,
        max: None,
    };
    let written = raster_renderer_xml_with_diagnostics(&renderer).unwrap();
    assert!(
        written.xml.contains("gradient=\"WhiteToBlack\""),
        "{}",
        written.xml
    );

    let written = raster_renderer_xml_with_diagnostics(&stretch(5, None)).unwrap();
    assert!(
        written.xml.contains("gradient=\"BlackToWhite\""),
        "{}",
        written.xml
    );
}

#[test]
fn unsupported_color_and_negative_band_are_rejected() {
    let unsupported = RasterRenderer::Colormap {
        entries: vec![RasterColorEntry {
            value: 1,
            color: Color::Unsupported {
                description: "CmykColor 的 CMYK 字节序未闭合，未换算为 RGB",
            },
            label: String::new(),
        }],
    };
    let error = raster_renderer_xml(&unsupported).unwrap_err();
    assert_eq!(error.len(), 1);
    assert!(error[0].starts_with("unsupported-color:"), "{error:?}");

    let negative = RasterRenderer::Rgb {
        red_band: -1,
        green_band: 0,
        blue_band: 2,
    };
    let error = raster_renderer_xml(&negative).unwrap_err();
    assert_eq!(error.len(), 1);
    assert!(error[0].starts_with("invalid-band:"), "{error:?}");
}

#[test]
fn maplayer_embeds_rasterrenderer_and_skips_default_style() {
    let output = render(&map(vec![raster_layer(
        "色表",
        RasterDrawing {
            renderer: RasterRenderer::Rgb {
                red_band: 0,
                green_band: 1,
                blue_band: 2,
            },
            notes: Vec::new(),
        },
    )]));
    let document = Document::parse(&output.xml).unwrap();
    let rasterrenderer: Vec<_> = document
        .descendants()
        .filter(|n| n.has_tag_name("rasterrenderer"))
        .collect();
    assert_eq!(rasterrenderer.len(), 1);
    assert_eq!(rasterrenderer[0].attribute("type"), Some("multibandcolor"));
    assert_eq!(rasterrenderer[0].attribute("redBand"), Some("1"));
    assert_eq!(rasterrenderer[0].attribute("greenBand"), Some("2"));
    assert_eq!(rasterrenderer[0].attribute("blueBand"), Some("3"));
    let maplayer = document
        .descendants()
        .find(|n| n.has_tag_name("maplayer"))
        .unwrap();
    // `<rasterrenderer>` 必须是 `<maplayer>` 的直接子元素。
    assert!(
        maplayer
            .children()
            .any(|n| n.has_tag_name("rasterrenderer")),
        "rasterrenderer 应为 maplayer 的直接子元素"
    );
    assert!(
        !output.diagnostics.iter().any(|d| d.code == "default-style"),
        "{:?}",
        output.diagnostics
    );
    assert!(
        !output
            .diagnostics
            .iter()
            .any(|d| d.code == "raster-renderer-unconverted"),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn raster_layer_without_drawing_reports_unconverted() {
    let mut layer = raster_layer(
        "无渲染器",
        RasterDrawing {
            renderer: stretch(5, None),
            notes: Vec::new(),
        },
    );
    if let LayerNode::Layer(layer) = &mut layer {
        layer.raster_drawing = None;
    }
    let output = render(&map(vec![layer]));
    assert!(
        output
            .diagnostics
            .iter()
            .any(|d| d.code == "raster-renderer-unconverted"),
        "{:?}",
        output.diagnostics
    );
    assert!(
        !output.xml.contains("<rasterrenderer"),
        "没有栅格渲染描述时不应写出 rasterrenderer"
    );
}

fn sample() -> Option<std::path::PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    path.exists().then_some(path)
}

/// 参考样本的两个栅格层分别是色表与 RGB，没有拉伸渲染器；这里用合成的
/// RasterStretchRenderer v9 流经真实解析器与投影，确认 tag 3/4/5/6 分别落到
/// `stretch_type`/`standard_deviations`/`invert`/`background_value`，
/// 且 `min`/`max` 恒为 `None`（CustomStretchMin/Max 不在持久化流中）。
#[test]
fn synthetic_v9_stretch_projects_typed_fields_through_real_parser() {
    use mxd2qgz::layers::feature_layer_tail::{LEGEND_CLASS_CLASS_ID, LEGEND_GROUP_CLASS_ID};
    use mxd2qgz::layers::raster_renderer::{
        RasterRendererPrefix10_1, read_raster_renderer_slot_prefix_10_1,
    };
    use mxd2qgz::layers::raster_stretch_renderer::RASTER_STRETCH_RENDERER_CLASS_ID;
    use mxd2qgz::objects::color_ramp::RANDOM_COLOR_RAMP_CLASS_ID;
    use mxd2qgz::objects::display_color::GRAY_COLOR_CLASS_ID;
    use mxd2qgz::storage::object_refs::RefTable10_1;
    use mxd2qgz::stream::reader::Reader;

    let mut bytes = RASTER_STRETCH_RENDERER_CLASS_ID.to_vec();
    bytes.extend(400_u32.to_le_bytes()); // 对象键。
    bytes.extend(9_i32.to_le_bytes()); // 版本。
    bytes.extend(4_u32.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes()); // "s"
    bytes.extend(0_u16.to_le_bytes());
    let record = |bytes: &mut Vec<u8>, tag: i32, value: &[u8]| {
        bytes.extend(tag.to_le_bytes());
        bytes.extend((value.len() as i32).to_le_bytes());
        bytes.extend(value);
    };
    let text = |bytes: &mut Vec<u8>, c: u16| {
        bytes.extend(4_u32.to_le_bytes());
        bytes.extend(c.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    };
    let obj = |bytes: &mut Vec<u8>, tag: i32, class_id: [u8; 16]| {
        bytes.extend(tag.to_le_bytes());
        bytes.extend((-1_i32).to_le_bytes());
        bytes.extend(class_id);
    };
    let pair: Vec<_> = [7.5_f64, 8.5]
        .into_iter()
        .flat_map(f64::to_le_bytes)
        .collect();
    record(&mut bytes, 0xff00ff, &[]);
    record(&mut bytes, 1, &2_i32.to_le_bytes());
    record(&mut bytes, 2, &[0; 0x930]);
    record(&mut bytes, 3, &3_i32.to_le_bytes()); // StandardDeviations。
    record(&mut bytes, 4, &2.25_f64.to_le_bytes());
    record(&mut bytes, 5, &1_i32.to_le_bytes()); // Invert = VARIANT_TRUE。
    record(&mut bytes, 6, &f64::NAN.to_le_bytes());
    obj(&mut bytes, 7, RANDOM_COLOR_RAMP_CLASS_ID);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(0_u32.to_le_bytes());
    bytes.extend([0; 22]);
    obj(&mut bytes, 8, GRAY_COLOR_CLASS_ID);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([1, 1, 2, 3, 4, 0x11, 0xee]);
    obj(&mut bytes, 9, LEGEND_GROUP_CLASS_ID);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_u16.to_le_bytes());
    text(&mut bytes, b'g'.into());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(LEGEND_CLASS_CLASS_ID);
    bytes.extend(92_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 16]); // ISymbol。
    text(&mut bytes, b'c'.into());
    text(&mut bytes, b'd'.into());
    bytes.extend([0; 16]); // ILegendClassFormat。
    record(&mut bytes, 10, &53_i32.to_le_bytes());
    record(&mut bytes, 11, &71_i32.to_le_bytes());
    record(&mut bytes, 12, &72_u16.to_le_bytes());
    record(&mut bytes, 13, &pair);
    obj(
        &mut bytes,
        17,
        [
            0xc1, 0x27, 0x30, 0xba, 0xca, 0x49, 0x88, 0x47, 0x8b, 0x5a, 0x3a, 0x6b, 0x38, 0x7d,
            0xe7, 0x8c,
        ],
    );
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend([0; 6 * 8]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(10.0_f64.to_le_bytes());
    bytes.extend(11.0_f64.to_le_bytes());
    // v5 起：tag 18–22（含一个带名称的采样）。
    record(&mut bytes, 18, &81_i32.to_le_bytes());
    record(&mut bytes, 19, &3.5_f64.to_le_bytes());
    record(&mut bytes, 20, &83_i32.to_le_bytes());
    record(&mut bytes, 21, &1_i32.to_le_bytes());
    record(&mut bytes, 22, &1_i32.to_le_bytes());
    bytes.extend(9.5_f64.to_le_bytes());
    text(&mut bytes, '色' as u16);
    // v6 两个 double，v7 一个 int32，v9 两个 double。
    bytes.extend(&pair);
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend(&pair);
    bytes.extend([0xff; 8]); // RasterIO 结束对。
    bytes.extend(1_i32.to_le_bytes()); // 共用体 v1。
    for value in [15_i32, 5, 17, 18] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.push(0x52);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 64 * 1024, &mut refs)
        .expect("读取合成拉伸渲染器");
    let (drawing, notes) = project_raster_drawing(&slot);
    assert!(notes.is_empty(), "{notes:?}");
    let Some(RasterRenderer::Stretch {
        band,
        stretch_type,
        standard_deviations,
        invert,
        background_value,
        min,
        max,
    }) = drawing.map(|d| d.renderer)
    else {
        panic!("应投影为拉伸渲染器");
    };
    assert_eq!(band, 2);
    assert_eq!(stretch_type, 3);
    assert_eq!(standard_deviations, Some(2.25));
    assert_eq!(invert, Some(true));
    assert!(background_value.unwrap().is_nan());
    assert_eq!((min, max), (None, None));
    let body = slot.body.unwrap();
    assert!(matches!(body, RasterRendererPrefix10_1::Stretch(_)));
    assert_eq!(reader.read_bytes(1).unwrap(), [0x52]);
}

#[test]
fn sample_raster_layers_project_to_colormap_and_rgb() {
    let Some(path) = sample() else {
        return;
    };
    let mut maps = Vec::new();
    cfb::open(&path)
        .expect("打开 OLE 复合文档")
        .open_stream("/Maps")
        .expect("打开 /Maps 流")
        .read_to_end(&mut maps)
        .expect("读取 /Maps");
    let report = mxd2qgz::maps::mxd_maps::parse_maps_10_1_with_limits(&maps, 64, 16 * 1024 * 1024)
        .expect("解析 /Maps");
    let mut seen = Vec::new();
    for frame in &report.map.frames {
        for node in &frame.children {
            if let LayerNode::Layer(layer) = node {
                if layer.kind == LayerKind::Raster {
                    if let Some(drawing) = &layer.raster_drawing {
                        seen.push((layer.name.clone(), drawing.renderer.clone()));
                    }
                }
            }
        }
    }
    println!("raster layers with drawing: {seen:?}");
    assert_eq!(seen.len(), 2, "{seen:?}");
    let mut has_colormap = false;
    let mut has_rgb = false;
    for (_, renderer) in &seen {
        match renderer {
            RasterRenderer::Colormap { entries } => {
                has_colormap = true;
                println!("colormap entries: {}", entries.len());
                for entry in entries.iter().take(5) {
                    println!(
                        "  value={} color={:?} label={:?}",
                        entry.value, entry.color, entry.label
                    );
                }
                assert_eq!(entries.len(), 256, "样本色表应有 256 个条目");
                assert_eq!(entries[0].value, 0);
                assert_eq!(entries[255].value, 255);
            }
            RasterRenderer::Rgb {
                red_band,
                green_band,
                blue_band,
            } => {
                has_rgb = true;
                assert_eq!((*red_band, *green_band, *blue_band), (0, 1, 2));
            }
            RasterRenderer::Stretch { .. } => panic!("样本没有拉伸渲染器"),
            RasterRenderer::Classify { .. } => panic!("样本没有分级渲染器"),
            RasterRenderer::UniqueValue { .. } => panic!("样本没有唯一值渲染器"),
            RasterRenderer::DiscreteColor { .. } => panic!("样本没有离散颜色渲染器"),
        }
    }
    assert!(has_colormap && has_rgb, "{seen:?}");
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_raster_renderers() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let output = render(&map(vec![
        raster_layer(
            "色表",
            RasterDrawing {
                renderer: RasterRenderer::Colormap {
                    entries: vec![
                        RasterColorEntry {
                            value: 0,
                            color: rgb(0, 0, 0, 0),
                            label: "zero".into(),
                        },
                        RasterColorEntry {
                            value: 15,
                            color: rgb(0x12, 0xab, 0x34, 128),
                            label: String::new(),
                        },
                    ],
                },
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "RGB",
            RasterDrawing {
                renderer: RasterRenderer::Rgb {
                    red_band: 0,
                    green_band: 1,
                    blue_band: 2,
                },
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "拉伸最值",
            RasterDrawing {
                renderer: stretch(5, None),
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "拉伸标准差",
            RasterDrawing {
                renderer: stretch(3, Some(2.5)),
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "拉伸直方图",
            RasterDrawing {
                renderer: stretch(4, None),
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "拉伸自定义",
            RasterDrawing {
                renderer: RasterRenderer::Stretch {
                    band: 1,
                    stretch_type: 2,
                    standard_deviations: None,
                    invert: Some(false),
                    background_value: None,
                    min: Some(10.0),
                    max: Some(25.0),
                },
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "拉伸反转",
            RasterDrawing {
                renderer: RasterRenderer::Stretch {
                    band: 0,
                    stretch_type: 5,
                    standard_deviations: None,
                    invert: Some(true),
                    background_value: None,
                    min: None,
                    max: None,
                },
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "离散颜色",
            RasterDrawing {
                renderer: RasterRenderer::DiscreteColor {
                    colors: vec![rgb(0x11, 0x22, 0x33, 0xff), rgb(0x44, 0x55, 0x66, 0x80)],
                    effects: RasterDisplayEffects::default(),
                },
                notes: Vec::new(),
            },
        ),
    ]));
    let temp = tempfile::tempdir().unwrap();
    let project_path = temp.path().join("raster_probe.qgs");
    std::fs::write(&project_path, &output.xml).unwrap();
    let script = r##"
import sys
from qgis.core import QgsApplication, QgsProject
app = QgsApplication([], False)
app.initQgis()
project = QgsProject.instance()
if not project.read(sys.argv[1]):
    raise SystemExit("read failed")
layers = sorted(project.mapLayers().values(), key=lambda l: l.name())
print("layers:", [(l.name(), l.isValid(), None if l.renderer() is None else l.renderer().type()) for l in layers])
for layer in layers:
    r = layer.renderer()
    if r is None:
        raise SystemExit("renderer is None: " + layer.name())
    if layer.name() == "色表":
        if r.type() != "paletted":
            raise SystemExit("paletted expected: " + r.type())
        classes = r.classes()
        print("paletted classes:", [(c.value, c.color.name(), c.color.alpha(), c.label) for c in classes])
        if len(classes) != 2:
            raise SystemExit("paletted class count")
        if classes[0].value != 0 or classes[0].color.alpha() != 0:
            raise SystemExit("paletted entry 0")
        if classes[1].value != 15 or classes[1].color.name() != "#12ab34" or classes[1].color.alpha() != 128:
            raise SystemExit("paletted entry 1")
    elif layer.name() == "RGB":
        if r.type() != "multibandcolor":
            raise SystemExit("multibandcolor expected: " + r.type())
        print("rgb bands:", r.redBand(), r.greenBand(), r.blueBand())
        if (r.redBand(), r.greenBand(), r.blueBand()) != (1, 2, 3):
            raise SystemExit("rgb band numbers")
    elif layer.name() == "离散颜色":
        if r.type() != "paletted":
            raise SystemExit("paletted expected for discrete: " + r.type())
        classes = [(c.value, c.color.name(), c.color.alpha(), c.label) for c in r.classes()]
        print("discrete classes:", classes)
        if r.band() != 1:
            raise SystemExit("discrete band")
        if classes != [(0.0, "#112233", 255, "0"), (1.0, "#445566", 128, "1")]:
            raise SystemExit("discrete classes mismatch")
    elif layer.name() in ("拉伸最值", "拉伸标准差", "拉伸直方图", "拉伸自定义", "拉伸反转"):
        if r.type() != "singlebandgray":
            raise SystemExit("singlebandgray expected: " + r.type())
        ce = r.contrastEnhancement()
        if ce is None:
            raise SystemExit("contrastEnhancement is None: " + layer.name())
        algo = int(ce.contrastEnhancementAlgorithm())
        origin = r.minMaxOrigin()
        print(layer.name(), "gray band:", r.grayBand(), "algo:", algo,
              "min:", ce.minimumValue(), "max:", ce.maximumValue(),
              "limits:", int(origin.limits()), "stdDev:", origin.stdDevFactor(),
              "gradient:", int(r.gradient()))
        if layer.name() == "拉伸最值":
            if r.grayBand() != 1 or algo != 1 or int(origin.limits()) != 1:
                raise SystemExit("minmax stretch")
        elif layer.name() == "拉伸标准差":
            if algo != 1 or int(origin.limits()) != 2 or abs(origin.stdDevFactor() - 2.5) > 1e-9:
                raise SystemExit("stddev stretch")
        elif layer.name() == "拉伸直方图":
            if algo != 0:
                raise SystemExit("unmapped stretch should be NoEnhancement")
        elif layer.name() == "拉伸自定义":
            if (algo, int(origin.limits())) != (1, 0):
                raise SystemExit("custom stretch algorithm/limits")
            if abs(ce.minimumValue() - 10.0) > 1e-9 or abs(ce.maximumValue() - 25.0) > 1e-9:
                raise SystemExit("custom stretch min/max")
        elif layer.name() == "拉伸反转":
            if int(r.gradient()) != 1:
                raise SystemExit("inverted stretch should use WhiteToBlack gradient")
print("QGIS_API_OK")
"##;
    let script_path = temp.path().join("raster_probe.py");
    std::fs::write(&script_path, script).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script_path)
        .arg(&project_path)
        .env("QT_QPA_PLATFORM", "offscreen")
        // 并行运行的其他 QGIS API 测试会争用全局配置；给本进程独立目录。
        .env("QGIS_CUSTOM_CONFIG_PATH", temp.path().join("qgis-config"))
        .output()
        .expect("运行 QGIS Python");
    let stdout = String::from_utf8_lossy(&result.stdout);
    let stderr = String::from_utf8_lossy(&result.stderr);
    println!("stdout:\n{stdout}\nstderr:\n{stderr}");
    assert!(
        result.status.success(),
        "QGIS API 读回失败\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(stdout.contains("QGIS_API_OK"), "stdout: {stdout}");
}
