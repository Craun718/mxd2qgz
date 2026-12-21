//! 栅格渲染器的投影、写出与 QGIS API 读回测试。

use mxd2qgz::model::*;
use mxd2qgz::output::qgis::*;
use mxd2qgz::output::qgis_raster::{raster_renderer_xml, raster_renderer_xml_with_diagnostics};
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
fn stretch_xml_keeps_band_and_reports_unconverted_stretch() {
    let written = raster_renderer_xml_with_diagnostics(&RasterRenderer::Stretch {
        band: 3,
        stretch_type: 4,
    })
    .unwrap();
    assert_eq!(
        written.xml,
        "<rasterrenderer alphaBand=\"-1\" grayBand=\"4\" opacity=\"1\" type=\"singlebandgray\"/>"
    );
    assert_eq!(written.diagnostics.len(), 1);
    assert!(
        written.diagnostics[0].starts_with("stretch-unconverted:"),
        "{:?}",
        written.diagnostics
    );
    assert!(
        written.diagnostics[0].contains('4'),
        "{:?}",
        written.diagnostics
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
            renderer: RasterRenderer::Stretch {
                band: 0,
                stretch_type: 0,
            },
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
            "拉伸",
            RasterDrawing {
                renderer: RasterRenderer::Stretch {
                    band: 2,
                    stretch_type: 4,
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
    elif layer.name() == "拉伸":
        if r.type() != "singlebandgray":
            raise SystemExit("singlebandgray expected: " + r.type())
        print("gray band:", r.grayBand())
        if r.grayBand() != 3:
            raise SystemExit("gray band number")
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
