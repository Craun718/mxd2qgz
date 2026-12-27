//! 图片标记符号的写出：`RasterMarker` XML、侧车图片登记、`write_project`
//! 的原子落盘与失败清理，以及 QGIS 4.4 API 读回渲染。

use mxd2qgz::model::*;
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::output::qgis_symbols::{
    ImageRegistry, SymbolDimension, single_symbol_renderer_xml_with_images, symbol_dimension,
    symbol_xml_with_images,
};
use roxmltree::Document;
use std::path::{Path, PathBuf};
use std::{fs, io::Read};

/// 1×1 不透明红色 PNG（69 字节），QGIS 4.4 实测可渲染。
const PNG: [u8; 69] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92, 0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/qgis")
}

fn options() -> WriteOptions {
    WriteOptions::new(fixtures().to_str().unwrap())
}

fn picture(bytes: &[u8], format: PictureFormat, size: f64) -> SymbolLayer {
    SymbolLayer::Picture(PictureSymbol {
        image: PictureImage::Bytes {
            format,
            data: bytes.to_vec(),
        },
        size,
        angle: 30.0,
        x_offset: 1.0,
        y_offset: -2.0,
    })
}

fn png_picture(size: f64) -> SymbolLayer {
    picture(&PNG, PictureFormat::Png, size)
}

fn symbol(layer: SymbolLayer) -> Symbol {
    Symbol {
        layers: vec![layer],
    }
}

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
        xmax: 10.,
        ymax: 10.,
    }
}

/// 一个要素图层，其单一符号渲染器只含一个图片标记层。
fn picture_map(bytes: &[u8], format: PictureFormat, size: f64) -> Map {
    Map {
        name: Some("pictures".to_owned()),
        frames: vec![DataFrame {
            name: "主框".to_owned(),
            secondary_name: None,
            children: vec![LayerNode::Layer(Layer {
                name: "points".to_owned(),
                source_offset: None,
                visible: true,
                kind: LayerKind::Vector,
                source: Some(DataSource {
                    provider: Some("Shapefile".to_owned()),
                    path: Some("data/points.shp".to_owned()),
                    connection: None,
                    workspace_factory: None,
                    unknown_fields: vec![],
                }),
                raster_band_sources: vec![],
                drawing: Some(Drawing {
                    renderer: Renderer::SingleSymbol {
                        symbol: symbol(picture(bytes, format, size)),
                    },
                    notes: vec![],
                }),
                raster_drawing: None,
                labeling: None,
                crs: Some(crs()),
                extent: Some(extent()),
                unknown_fields: vec![],
            })],
            crs: Some(crs()),
            extent: Some(extent()),
            unknown_fields: vec![],
        }],
        layout: None,
        unknown_fields: vec![],
    }
}

fn properties<'a>(doc: &'a Document, class: &str) -> Vec<(&'a str, &'a str)> {
    let layer = doc
        .descendants()
        .find(|n| n.has_tag_name("layer") && n.attribute("class") == Some(class))
        .unwrap_or_else(|| panic!("没有 {class} 层"));
    let mut result: Vec<(&str, &str)> = layer
        .children()
        .find(|n| n.has_tag_name("Option") && n.attribute("type") == Some("Map"))
        .expect("层内没有 Option Map")
        .children()
        .filter(|n| n.has_tag_name("Option"))
        .map(|n| {
            (
                n.attribute("name").unwrap(),
                n.attribute("value").unwrap_or_default(),
            )
        })
        .collect();
    result.sort_by(|a, b| a.0.cmp(b.0));
    result
}

fn value<'a>(props: &[(&'a str, &'a str)], key: &str) -> &'a str {
    props
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or_else(|| panic!("缺少属性 {key}"))
}

fn assert_mm(actual: &str, expected: f64) {
    let actual: f64 = actual.parse().unwrap();
    assert!(
        (actual - expected).abs() < 1e-5,
        "{actual} 与 {expected} 相差超过 1e-5"
    );
}

#[test]
fn raster_marker_writes_relative_image_file_size_angle_and_offset() {
    let mut images = ImageRegistry::new("");
    let result = symbol_xml_with_images(&symbol(png_picture(12.0)), "0", &mut images).unwrap();
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(doc.root_element().attribute("type"), Some("marker"));
    let props = properties(&doc, "RasterMarker");
    // 无目录前缀：图片与工程文件同目录。
    assert_eq!(value(&props, "imageFile"), "picture_0.png");
    assert_eq!(value(&props, "size_unit"), "MM");
    assert_mm(value(&props, "size"), 12.0 * 25.4 / 72.0);
    assert_eq!(value(&props, "angle"), "30");
    let offset: Vec<&str> = value(&props, "offset").split(',').collect();
    assert_mm(offset[0], 25.4 / 72.0);
    assert_mm(offset[1], -2.0 * 25.4 / 72.0);
    assert_eq!(value(&props, "offset_unit"), "MM");
    assert_eq!(value(&props, "alpha"), "1");
    assert_eq!(value(&props, "fixedAspectRatio"), "0");
    assert_eq!(images.len(), 1);
    assert_eq!(
        images.into_images(),
        vec![("picture_0.png".to_owned(), PNG.to_vec())]
    );
}

#[test]
fn raster_marker_dedups_identical_bytes_and_numbers_distinct_images() {
    let mut images = ImageRegistry::new("demo_images");
    let marker = MarkerSymbol {
        color: Color::Rgb {
            r: 1,
            g: 2,
            b: 3,
            alpha: 255,
        },
        size: 6.0,
        style: 0,
        angle: 0.0,
        x_offset: 0.0,
        y_offset: 0.0,
        outline_width: None,
        outline_color: None,
    };
    let multi = Symbol {
        layers: vec![
            png_picture(8.0),
            SymbolLayer::Marker(marker),
            png_picture(9.0),
            picture(&[0xff, 0xd8, 0xff, 0xe0], PictureFormat::Jpeg, 7.0),
        ],
    };
    assert_eq!(symbol_dimension(&multi), Some(SymbolDimension::Marker));
    let result = symbol_xml_with_images(&multi, "0", &mut images).unwrap();
    let doc = Document::parse(&result.xml).unwrap();
    let classes: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("layer"))
        .filter_map(|n| n.attribute("class"))
        .collect();
    assert_eq!(
        classes,
        vec![
            "RasterMarker",
            "SimpleMarker",
            "RasterMarker",
            "RasterMarker"
        ]
    );
    let files: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name("Option") && n.attribute("name") == Some("imageFile"))
        .filter_map(|n| n.attribute("value"))
        .collect();
    assert_eq!(
        files,
        vec![
            "demo_images/picture_0.png",
            "demo_images/picture_0.png",
            "demo_images/picture_1.jpg"
        ]
    );
    assert_eq!(images.len(), 2);
    assert!(result.diagnostics.is_empty(), "{:?}", result.diagnostics);
}

#[test]
fn raster_marker_diagnoses_non_positive_size_and_non_finite_numbers() {
    let mut images = ImageRegistry::default();
    let variant = PictureSymbol {
        size: 0.0,
        angle: f64::NAN,
        ..match png_picture(1.0) {
            SymbolLayer::Picture(picture) => picture,
            _ => unreachable!(),
        }
    };
    let result =
        symbol_xml_with_images(&symbol(SymbolLayer::Picture(variant)), "0", &mut images).unwrap();
    assert_eq!(
        result.diagnostics,
        vec!["picture-symbol-size-invalid", "invalid-number"]
    );
    let doc = Document::parse(&result.xml).unwrap();
    assert_eq!(value(&properties(&doc, "RasterMarker"), "size"), "0");
    assert_eq!(value(&properties(&doc, "RasterMarker"), "angle"), "0");
}

#[test]
fn legacy_entry_points_do_not_register_images() {
    // 旧签名只用临时登记器：`imageFile` 仍写出，但图片字节不会返回给调用方。
    let result = single_symbol_renderer_xml_with_images(
        &symbol(png_picture(5.0)),
        &mut ImageRegistry::default(),
    )
    .unwrap();
    assert!(result.xml.contains("class=\"RasterMarker\""));
    assert!(result.xml.contains("value=\"picture_0.png\""));
}

#[test]
fn to_qgs_collects_images_with_configured_prefix() {
    let mut configured = options();
    configured.image_prefix = Some("pics".into());
    let output = qgis::to_qgs(
        &picture_map(&PNG, PictureFormat::Png, 12.0),
        &configured,
        "/out",
    )
    .unwrap();
    assert_eq!(
        output.images,
        vec![("pics/picture_0.png".to_owned(), PNG.to_vec())]
    );
    assert!(
        output
            .xml
            .contains("<Option name=\"imageFile\" type=\"QString\" value=\"pics/picture_0.png\"/>")
    );
    assert!(
        output
            .diagnostics
            .iter()
            .all(|d| d.code != "picture-symbol-unconverted"),
        "{:?}",
        output.diagnostics
    );

    // 默认（None）：图片与工程文件同目录。
    let output = qgis::to_qgs(
        &picture_map(&PNG, PictureFormat::Png, 12.0),
        &options(),
        "/out",
    )
    .unwrap();
    assert_eq!(
        output.images,
        vec![("picture_0.png".to_owned(), PNG.to_vec())]
    );

    // 相同字节的两个图层只登记一个文件。
    let mut map = picture_map(&PNG, PictureFormat::Png, 12.0);
    let again = match &map.frames[0].children[0] {
        LayerNode::Layer(layer) => Layer {
            name: "again".to_owned(),
            ..layer.clone()
        },
        LayerNode::Group(_) => unreachable!(),
    };
    map.frames[0].children.push(LayerNode::Layer(again));
    let output = qgis::to_qgs(&map, &options(), "/out").unwrap();
    assert_eq!(output.images.len(), 1);
    assert_eq!(output.xml.matches("value=\"picture_0.png\"").count(), 2);
}

#[test]
fn to_qgs_rejects_image_prefix_that_is_not_a_single_directory_name() {
    for prefix in ["", ".", "..", "a/b", "a\\b"] {
        let mut options = options();
        options.image_prefix = Some(prefix.into());
        let error = qgis::to_qgs(
            &picture_map(&PNG, PictureFormat::Png, 12.0),
            &options,
            "/out",
        )
        .unwrap_err();
        assert!(
            error.to_string().contains("image_prefix"),
            "{prefix:?}: {error}"
        );
    }
}

#[test]
fn write_project_writes_sidecar_images_for_qgs_and_qgz() {
    let temp = tempfile::tempdir().unwrap();
    let map = picture_map(&PNG, PictureFormat::Png, 12.0);
    for name in ["pic.qgs", "packed.QGZ"] {
        let destination = temp.path().join(name);
        qgis::write_project(&map, &destination, &options()).unwrap();
        let stem = destination.file_stem().unwrap().to_str().unwrap();
        let image = temp.path().join(format!("{stem}_images/picture_0.png"));
        assert_eq!(fs::read(&image).unwrap(), PNG);
        let expected = format!("value=\"{stem}_images/picture_0.png\"");
        match destination.extension().unwrap().to_str() {
            Some("qgs") => {
                let text = fs::read_to_string(&destination).unwrap();
                assert!(text.contains(&expected), "{text}");
            }
            _ => {
                let mut archive =
                    zip::ZipArchive::new(fs::File::open(&destination).unwrap()).unwrap();
                let mut xml = String::new();
                archive
                    .by_name("project.qgs")
                    .unwrap()
                    .read_to_string(&mut xml)
                    .unwrap();
                assert!(xml.contains(&expected));
            }
        }
        // 工程目录只多出图片目录，没有临时文件。
        let entries: Vec<_> = fs::read_dir(temp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            entries.iter().all(|e| !e.starts_with(".mxd2qgz-")),
            "{entries:?}"
        );
    }
    assert_eq!(
        fs::read(temp.path().join("pic_images/picture_0.png")).unwrap(),
        fs::read(temp.path().join("packed_images/picture_0.png")).unwrap()
    );
}

#[test]
fn write_project_without_pictures_creates_no_image_directory() {
    let temp = tempfile::tempdir().unwrap();
    let mut map = picture_map(&PNG, PictureFormat::Png, 12.0);
    let LayerNode::Layer(layer) = &mut map.frames[0].children[0] else {
        unreachable!()
    };
    layer.drawing = None;
    qgis::write_project(&map, &temp.path().join("plain.qgs"), &options()).unwrap();
    let entries: Vec<_> = fs::read_dir(temp.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(entries, vec!["plain.qgs"]);
}

#[test]
fn write_project_failure_cleans_images_and_leaves_no_project() {
    let temp = tempfile::tempdir().unwrap();
    let map = picture_map(&PNG, PictureFormat::Png, 12.0);
    let entries = |temp: &tempfile::TempDir| -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(temp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    };

    // 图片目录被同名普通文件占用：建目录失败，工程不发布，临时文件清理。
    fs::write(temp.path().join("blocked_images"), b"not a directory").unwrap();
    let error =
        qgis::write_project(&map, &temp.path().join("blocked.qgz"), &options()).unwrap_err();
    assert_eq!(entries(&temp), vec!["blocked_images"], "{error}");

    // 发布失败（目标是目录）：已写入的图片与本次新建的目录一并清理。
    let directory = temp.path().join("target.qgs");
    fs::create_dir(&directory).unwrap();
    let mut overwrite = options();
    overwrite.overwrite = true;
    assert!(qgis::write_project(&map, &directory, &overwrite).is_err());
    assert!(!temp.path().join("target_images").exists());
    assert_eq!(entries(&temp), vec!["blocked_images", "target.qgs"]);

    // 已有侧车同名时，发布失败仍须保留旧内容并清理本轮子目录。
    let existing = temp.path().join("target_images");
    fs::create_dir(&existing).unwrap();
    let previous = existing.join("picture_0.png");
    fs::write(&previous, b"previous image").unwrap();
    assert!(qgis::write_project(&map, &directory, &overwrite).is_err());
    assert_eq!(fs::read(&previous).unwrap(), b"previous image");
    assert_eq!(fs::read_dir(&existing).unwrap().count(), 1);
}

#[test]
fn same_stem_qgs_and_qgz_keep_separate_images_when_bytes_differ() {
    let temp = tempfile::tempdir().unwrap();
    let qgs = temp.path().join("pic.qgs");
    let qgz = temp.path().join("pic.qgz");
    let mut other = PNG.to_vec();
    other.push(42);
    qgis::write_project(
        &picture_map(&PNG, PictureFormat::Png, 12.0),
        &qgs,
        &options(),
    )
    .unwrap();
    qgis::write_project(
        &picture_map(&other, PictureFormat::Png, 12.0),
        &qgz,
        &options(),
    )
    .unwrap();

    let mut archive = zip::ZipArchive::new(fs::File::open(&qgz).unwrap()).unwrap();
    let mut xml = String::new();
    archive
        .by_name("project.qgs")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let relative = doc
        .descendants()
        .find(|node| node.has_tag_name("Option") && node.attribute("name") == Some("imageFile"))
        .and_then(|node| node.attribute("value"))
        .unwrap();

    assert!(relative.starts_with("pic_images/export-"), "{relative}");
    assert_eq!(fs::read(temp.path().join(relative)).unwrap(), other);
    assert!(
        fs::read_to_string(&qgs)
            .unwrap()
            .contains("value=\"pic_images/picture_0.png\"")
    );
    assert_eq!(
        fs::read(temp.path().join("pic_images/picture_0.png")).unwrap(),
        PNG,
    );
}

#[test]
fn write_project_overwrite_replaces_sidecar_images() {
    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("pic.qgs");
    let mut overwrite = options();
    overwrite.overwrite = true;
    qgis::write_project(
        &picture_map(&PNG, PictureFormat::Png, 12.0),
        &destination,
        &overwrite,
    )
    .unwrap();
    let other = [0xff, 0xd8, 0xff, 0xe0, 1, 2, 3];
    qgis::write_project(
        &picture_map(&other, PictureFormat::Jpeg, 12.0),
        &destination,
        &overwrite,
    )
    .unwrap();
    assert_eq!(
        fs::read(temp.path().join("pic_images/picture_0.jpg")).unwrap(),
        other
    );
    assert!(
        fs::read_to_string(&destination)
            .unwrap()
            .contains("value=\"pic_images/picture_0.jpg\"")
    );
}

/// QGIS API 读回：QGS 与 QGZ 都能解析相对路径 `imageFile`，文件可读且
/// 渲染出非空白像素。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_pictures -- --ignored --nocapture"]
fn qgis_api_reads_back_raster_marker_from_qgs_and_qgz() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let temp = tempfile::tempdir().unwrap();
    let map = picture_map(&PNG, PictureFormat::Png, 12.0);
    for name in ["pic.qgs", "pic.qgz"] {
        qgis::write_project(&map, &temp.path().join(name), &options()).unwrap();
    }
    std::fs::write(temp.path().join("verify_pictures.py"), VERIFY_SCRIPT).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(temp.path().join("verify_pictures.py"))
        .arg(temp.path())
        .arg(PNG.iter().map(|b| format!("{b:02x}")).collect::<String>())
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
    println!("{}", String::from_utf8_lossy(&result.stdout));
}

const VERIFY_SCRIPT: &str = r##"import os
import sys
from pathlib import Path

from qgis.core import (
    QgsApplication,
    QgsProject,
    QgsMapSettings,
    QgsMapRendererSequentialJob,
)
from qgis.PyQt.QtCore import QSize

app = QgsApplication([], False)
app.initQgis()
root = Path(sys.argv[1])
expected_png = bytes.fromhex(sys.argv[2])


def red_pixels(layer):
    settings = QgsMapSettings()
    settings.setLayers([layer])
    settings.setExtent(layer.extent())
    settings.setOutputSize(QSize(200, 200))
    settings.setOutputDpi(96)
    job = QgsMapRendererSequentialJob(settings)
    job.start()
    job.waitForFinished()
    image = job.renderedImage()
    return sum(
        1
        for y in range(200)
        for x in range(200)
        if image.pixelColor(x, y).red() > 200 and image.pixelColor(x, y).green() < 80
    )


for name in ("pic.qgs", "pic.qgz"):
    project = QgsProject.instance()
    project.clear()
    project_file = root / name
    assert project.read(str(project_file)), project.error()
    layers = project.mapLayers()
    assert len(layers) == 1, list(layers)
    layer = next(iter(layers.values()))
    assert layer.isValid() and layer.featureCount() >= 1, (layer.isValid(), layer.featureCount())
    symbol_layer = layer.renderer().symbol().symbolLayer(0)
    assert symbol_layer.layerType() == "RasterMarker", symbol_layer.layerType()
    path = symbol_layer.path()
    # 读回的 path() 可能已是绝对路径；相对路径按工程文件所在目录解析。
    if not os.path.isabs(path):
        path = os.path.join(os.path.dirname(project_file), path)
    assert os.path.isfile(path), path
    assert Path(path).read_bytes() == expected_png, path
    pixels = red_pixels(layer)
    assert pixels > 0, (name, pixels)
    print(name, symbol_layer.layerType(), path, "red pixels:", pixels)
sys.stdout.flush()
app.exitQgis()
os._exit(0)
"##;
