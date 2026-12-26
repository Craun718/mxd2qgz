//! 离散颜色渲染器显示参数的 XML、`to_qgs` 诊断与 QGIS 4.4.1 API 读回。

use mxd2qgz::model::*;
use mxd2qgz::output::qgis::*;
use mxd2qgz::output::qgis_raster::raster_renderer_xml_with_diagnostics;
use roxmltree::Document;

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

fn raster_layer(name: &str, renderer: RasterRenderer) -> LayerNode {
    LayerNode::Layer(Layer {
        name: name.into(),
        source_offset: None,
        visible: true,
        kind: LayerKind::Raster,
        source: Some(DataSource {
            provider: None,
            path: Some("data".into()),
            connection: Some("ramp.tif".into()),
            workspace_factory: Some(RASTER),
            unknown_fields: vec![],
        }),
        raster_band_sources: Vec::new(),
        drawing: None,
        raster_drawing: Some(RasterDrawing {
            renderer,
            notes: Vec::new(),
        }),
        labeling: None,
        crs: Some(crs()),
        extent: Some(extent()),
        unknown_fields: vec![],
    })
}

fn map(children: Vec<LayerNode>) -> Map {
    Map {
        name: Some("栅格显示参数测试".into()),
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

fn effects(
    transparency: Option<i32>,
    brightness: Option<i32>,
    contrast: Option<i32>,
) -> RasterDisplayEffects {
    RasterDisplayEffects {
        transparency,
        brightness,
        contrast,
    }
}

fn discrete(effects: RasterDisplayEffects) -> RasterRenderer {
    RasterRenderer::DiscreteColor {
        colors: vec![Color::Rgb {
            r: 0x11,
            g: 0x22,
            b: 0x33,
            alpha: 0xff,
        }],
        effects,
    }
}

/// 256 级灰度色表（像元值 i → (i,i,i)），使渲染器输出等于输入像元值，
/// 便于把亮度/对比度滤镜的结果与 10.1 原生公式逐像元比较。
fn gray_ramp(effects: RasterDisplayEffects) -> RasterRenderer {
    RasterRenderer::DiscreteColor {
        colors: (0..=255u8)
            .map(|i| Color::Rgb {
                r: i,
                g: i,
                b: i,
                alpha: 0xff,
            })
            .collect(),
        effects,
    }
}

/// `brightnesscontrast` 元素的 `(brightness, contrast)`。
fn brightness_contrast(xml: &str) -> Option<(String, String)> {
    let text = format!("<root>{xml}</root>");
    let document = Document::parse(&text).unwrap();
    document
        .descendants()
        .find(|node| node.has_tag_name("brightnesscontrast"))
        .map(|node| {
            (
                node.attribute("brightness").unwrap().to_owned(),
                node.attribute("contrast").unwrap().to_owned(),
            )
        })
}

/// 只保留 `raster-` 前缀的诊断码：`to_qgs` 还会报源文件缺失等与显示参数无关的码。
fn codes(diagnostics: &[Diagnostic]) -> Vec<&'static str> {
    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .filter(|code| code.starts_with("raster-"))
        .collect()
}

/// 没有可映射的显示参数时保持原外形：`opacity="1"`、无 `<brightnesscontrast>`，
/// 并说明透明度不在渲染器流内。
#[test]
fn discrete_effects_default_write_opacity_one_without_brightness_contrast() {
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(RasterDisplayEffects::default())).unwrap();
    assert!(output.xml.contains("opacity=\"1\""), "{}", output.xml);
    assert!(output.xml.ends_with("</rasterrenderer>"), "{}", output.xml);
    assert!(brightness_contrast(&output.xml).is_none(), "{}", output.xml);
    assert_eq!(output.diagnostics.len(), 2, "{:?}", output.diagnostics);
    assert!(
        output.diagnostics[0].starts_with("raster-discrete-index-approximate: "),
        "{:?}",
        output.diagnostics
    );
    assert!(
        output.diagnostics[1].starts_with("raster-discrete-effects-partial: 透明度"),
        "{:?}",
        output.diagnostics
    );
}

/// 透明度写 `opacity`；亮度/对比度按原生公式换算，元素紧随 `</rasterrenderer>`。
#[test]
fn discrete_effects_write_opacity_brightness_and_contrast() {
    // L=25、K=25：k=4/3，C=100(√k−1)≈15.47→15，B=0.5+2.55·25·k=85.5 恰在半数
    // 边界，f64 下略小于 85.5，round 得 85；取 85 或 86 与原生的差都不超过 1 级。
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(Some(33), Some(25), Some(25))))
            .unwrap();
    assert!(output.xml.contains("opacity=\"0.67\""), "{}", output.xml);
    assert!(
        output.xml.ends_with(
            "</rasterrenderer><brightnesscontrast brightness=\"85\" contrast=\"15\" gamma=\"1\"/>"
        ),
        "{}",
        output.xml
    );
    assert_eq!(
        codes_of(&output.diagnostics),
        ["raster-discrete-index-approximate"]
    );

    // K=−13：k=0.87，C≈−6.75→−7，B=0.5+2.55·25·0.87≈55.96→56。
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(None, Some(25), Some(-13))))
            .unwrap();
    assert_eq!(
        brightness_contrast(&output.xml),
        Some(("56".into(), "-7".into())),
        "{}",
        output.xml
    );
    // 只有亮度：k=1，C=0，B=round(0.5−127.5)=−127。
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(None, Some(-50), None))).unwrap();
    assert_eq!(
        brightness_contrast(&output.xml),
        Some(("-127".into(), "0".into())),
        "{}",
        output.xml
    );
    // 只有对比度 K=50：k=2，C=100(√2−1)≈41.42→41，B=round(0.5)=1。
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(None, None, Some(50)))).unwrap();
    assert_eq!(
        brightness_contrast(&output.xml),
        Some(("1".into(), "41".into())),
        "{}",
        output.xml
    );
    // 透明度 100 → 0，0 → 1。
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(Some(100), None, None))).unwrap();
    assert!(output.xml.contains("opacity=\"0\""), "{}", output.xml);
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(Some(0), None, None))).unwrap();
    assert!(output.xml.contains("opacity=\"1\""), "{}", output.xml);
}

fn codes_of(diagnostics: &[String]) -> Vec<&str> {
    diagnostics
        .iter()
        .map(|diagnostic| diagnostic.split_once(": ").unwrap().0)
        .collect()
}

/// 越界值在写出前钳制（QGIS 读回 XML 不钳制），并逐项诊断。
#[test]
fn discrete_effects_clamp_and_diagnose_out_of_range() {
    // K=99：原生斜率 100 超出 QGIS 的 4 倍上限，C 钳到 100；L=−100 的 B 钳到 −255。
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(Some(150), Some(-100), Some(99))))
            .unwrap();
    assert!(output.xml.contains("opacity=\"0\""), "{}", output.xml);
    assert_eq!(
        brightness_contrast(&output.xml),
        Some(("-255".into(), "100".into())),
        "{}",
        output.xml
    );
    assert_eq!(
        codes_of(&output.diagnostics),
        [
            "raster-discrete-index-approximate",
            "raster-discrete-effects-out-of-range",
            "raster-discrete-effects-out-of-range",
            "raster-discrete-effects-out-of-range",
        ]
    );
    assert!(
        output.diagnostics[1].starts_with("raster-discrete-effects-out-of-range: 透明度 150"),
        "{:?}",
        output.diagnostics
    );
    assert!(
        output.diagnostics[2].starts_with("raster-discrete-effects-out-of-range: 对比度 99")
            && output.diagnostics[2].contains("4 倍上限"),
        "{:?}",
        output.diagnostics
    );
    assert!(
        output.diagnostics[3].starts_with("raster-discrete-effects-out-of-range: 亮度 -100"),
        "{:?}",
        output.diagnostics
    );

    // K=100 原生硬阈值、K>100 除以负数的异常分支，都按 contrast=100 近似。
    for contrast in [100, 120] {
        let output =
            raster_renderer_xml_with_diagnostics(&discrete(effects(None, None, Some(contrast))))
                .unwrap();
        assert_eq!(
            brightness_contrast(&output.xml),
            Some(("1".into(), "100".into())),
            "K={contrast}: {}",
            output.xml
        );
        let note = &output.diagnostics[1];
        assert!(
            note.starts_with(&format!(
                "raster-discrete-effects-out-of-range: 对比度 {contrast} 超出 QGIS 的 ±100"
            )) && note.contains(if contrast == 100 {
                "硬阈值"
            } else {
                "除以负数"
            }),
            "K={contrast}: {note}"
        );
    }
    // K≤−100 原生斜率不为正，按 contrast=-100 近似。
    for contrast in [-100, -120] {
        let output =
            raster_renderer_xml_with_diagnostics(&discrete(effects(None, None, Some(contrast))))
                .unwrap();
        assert_eq!(
            brightness_contrast(&output.xml),
            Some(("1".into(), "-100".into())),
            "K={contrast}: {}",
            output.xml
        );
        assert!(
            output.diagnostics[1].contains("不大于 0"),
            "K={contrast}: {:?}",
            output.diagnostics
        );
    }
    // 负透明度同样钳到 0..100。
    let output =
        raster_renderer_xml_with_diagnostics(&discrete(effects(Some(-5), None, None))).unwrap();
    assert!(output.xml.contains("opacity=\"1\""), "{}", output.xml);
    assert!(
        output.diagnostics[1].starts_with("raster-discrete-effects-out-of-range: 透明度 -5"),
        "{:?}",
        output.diagnostics
    );
}

/// `to_qgs` 把 `<brightnesscontrast>` 放在 `<maplayer>` 内渲染器之后，诊断码为
/// 已登记的静态码。
#[test]
fn discrete_effects_to_qgs_places_element_in_maplayer_with_static_codes() {
    let output = to_qgs(
        &map(vec![raster_layer(
            "离散",
            discrete(effects(Some(33), Some(25), Some(25))),
        )]),
        &WriteOptions::new("/tmp/source"),
        "/tmp/output",
    )
    .unwrap();
    let document = Document::parse(&output.xml).unwrap();
    let maplayer = document
        .descendants()
        .find(|node| node.has_tag_name("maplayer"))
        .unwrap();
    let children: Vec<&str> = maplayer
        .children()
        .filter(|node| node.is_element())
        .map(|node| node.tag_name().name())
        .collect();
    let renderer = children
        .iter()
        .position(|tag| *tag == "rasterrenderer")
        .unwrap();
    assert_eq!(children[renderer + 1], "brightnesscontrast", "{children:?}");
    assert_eq!(
        children
            .iter()
            .filter(|tag| **tag == "brightnesscontrast")
            .count(),
        1
    );
    let element = maplayer
        .children()
        .find(|node| node.has_tag_name("rasterrenderer"))
        .unwrap();
    assert_eq!(element.attribute("opacity"), Some("0.67"));
    assert_eq!(element.attribute("type"), Some("paletted"));
    let filter = maplayer
        .children()
        .find(|node| node.has_tag_name("brightnesscontrast"))
        .unwrap();
    assert_eq!(filter.attribute("brightness"), Some("85"));
    assert_eq!(filter.attribute("contrast"), Some("15"));
    assert_eq!(filter.attribute("gamma"), Some("1"));
    assert_eq!(
        codes(&output.diagnostics),
        ["raster-discrete-index-approximate"]
    );
}

/// 手写 256×1 的 8 位灰度 GeoTIFF（像元 0..255），供 QGIS 逐像元采样。
fn ramp_tiff() -> Vec<u8> {
    fn entry(tag: u16, kind: u16, count: u32, value: u32) -> [u8; 12] {
        let mut bytes = Vec::with_capacity(12);
        bytes.extend(tag.to_le_bytes());
        bytes.extend(kind.to_le_bytes());
        bytes.extend(count.to_le_bytes());
        bytes.extend(value.to_le_bytes());
        bytes.try_into().unwrap()
    }
    let pixels: Vec<u8> = (0..=255).collect();
    let ifd_size = 2 + 12 * 10 + 4;
    let scale_offset = 8 + ifd_size;
    let tie_offset = scale_offset + 24;
    let data_offset = tie_offset + 48;
    let entries = [
        entry(256, 3, 1, 256),                    // ImageWidth
        entry(257, 3, 1, 1),                      // ImageLength
        entry(258, 3, 1, 8),                      // BitsPerSample
        entry(259, 3, 1, 1),                      // Compression = none
        entry(262, 3, 1, 1),                      // Photometric = BlackIsZero
        entry(273, 4, 1, data_offset as u32),     // StripOffsets
        entry(277, 3, 1, 1),                      // SamplesPerPixel
        entry(279, 4, 1, pixels.len() as u32),    // StripByteCounts
        entry(33550, 12, 3, scale_offset as u32), // ModelPixelScale
        entry(33922, 12, 6, tie_offset as u32),   // ModelTiepoint
    ];
    let mut bytes = Vec::new();
    bytes.extend(b"II");
    bytes.extend(42_u16.to_le_bytes());
    bytes.extend(8_u32.to_le_bytes());
    bytes.extend((entries.len() as u16).to_le_bytes());
    for item in &entries {
        bytes.extend(item);
    }
    bytes.extend(0_u32.to_le_bytes());
    for value in [1.0_f64, 1.0, 0.0] {
        bytes.extend(value.to_le_bytes());
    }
    for value in [0.0_f64; 6] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(&pixels);
    bytes
}

/// QGIS 4.4.1 读回：`opacity`、亮度/对比度取回写出值；在常规范围内，QGIS 逐像元
/// 结果与 10.1 原生公式的最大差不超过 2 级。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output raster -- --ignored --nocapture"]
fn qgis_api_reads_back_discrete_effects() {
    let _guard = crate::QGIS_API_LOCK.lock().unwrap();
    let layers = vec![
        ("效果", effects(Some(33), Some(25), Some(25))),
        // 透明度由渲染器预先乘进色块，逐像元比对改在不透明层上做。
        ("效果不透明", effects(None, Some(25), Some(25))),
        ("负对比", effects(None, Some(25), Some(-13))),
        ("仅亮度", effects(None, Some(-50), None)),
        ("钳制", effects(None, Some(-100), Some(50))),
    ];
    let temp = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(temp.path().join("data")).unwrap();
    std::fs::write(temp.path().join("data").join("ramp.tif"), ramp_tiff()).unwrap();
    let output = to_qgs(
        &map(layers
            .iter()
            .map(|(name, effects)| raster_layer(name, gray_ramp(effects.clone())))
            .collect()),
        &WriteOptions::new(temp.path().to_str().unwrap()),
        temp.path().to_str().unwrap(),
    )
    .unwrap();
    let project_path = temp.path().join("raster_effects.qgs");
    std::fs::write(&project_path, &output.xml).unwrap();
    let script = r##"
import sys
from qgis.core import QgsApplication, QgsProject
from qgis.PyQt.QtGui import qRed

app = QgsApplication([], False)
app.initQgis()
project = QgsProject.instance()
if not project.read(sys.argv[1]):
    raise SystemExit("read failed")
layers = {layer.name(): layer for layer in project.mapLayers().values()}
if set(layers) != {"效果", "效果不透明", "负对比", "仅亮度", "钳制"}:
    raise SystemExit(f"layers: {sorted(layers)}")

def native(L, K, c):
    """RasterRenderer.dll 10.1 FUN_7c98f660：亮度 L、对比度 K 对通道值 c 的结果。"""
    def trunc_div(a, b):
        q = abs(a) // abs(b)
        return q if (a >= 0) == (b >= 0) else -q
    if K >= 0:
        if K == 100:
            return 255 if 51 * L + 20 * c >= 2550 else 0
        esi = 100 - K
        r = trunc_div(510 * (L - 50) + (esi << 8) + 200 * c, 2 * esi)
    else:
        r = trunc_div((51 * (L - 50) + 20 * c) * (K + 100) + 256000, 2000)
    return min(max(r, 0), 255)

# 名称 → (opacity, 亮度, 对比度, 原生 L, 原生 K)；L 为 None 的层只核对读回值，
# 带透明度的层同样不做像素比对（色块已按 opacity 预乘）。
expect = {
    "效果": (0.67, 85, 15, None, None),
    "效果不透明": (1.0, 85, 15, 25, 25),
    "负对比": (1.0, 56, -7, 25, -13),
    "仅亮度": (1.0, -127, 0, -50, 0),
    "钳制": (1.0, -255, 41, None, None),
}
for name, (opacity, brightness, contrast, L, K) in expect.items():
    layer = layers[name]
    if not layer.isValid():
        raise SystemExit("invalid layer: " + name)
    if layer.renderer().type() != "paletted":
        raise SystemExit("paletted expected: " + name)
    brightness_filter = layer.pipe().brightnessFilter()
    print(name, "opacity:", layer.opacity(), "brightness:", brightness_filter.brightness(),
          "contrast:", brightness_filter.contrast())
    if abs(layer.opacity() - opacity) > 1e-9:
        raise SystemExit(f"opacity mismatch: {name} {layer.opacity()}")
    if brightness_filter.brightness() != brightness or brightness_filter.contrast() != contrast:
        raise SystemExit(f"effects mismatch: {name}")
    if L is None:
        continue
    block = brightness_filter.block(1, layer.extent(), 256, 1)
    out = [qRed(block.color(0, v)) for v in range(256)]
    worst = max(abs(out[v] - native(L, K, v)) for v in range(256))
    print(name, "max |qgis - native|:", worst,
          "samples (v, native, qgis):", [(v, native(L, K, v), out[v]) for v in (0, 64, 128, 200, 255)])
    if worst > 2:
        raise SystemExit(f"pixel diff too large: {name} {worst}")
print("QGIS_API_OK")
"##;
    let script_path = temp.path().join("raster_effects_probe.py");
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

fn minimal_discrete_slot() -> mxd2qgz::layers::raster_renderer::RasterRendererSlot10_1 {
    use mxd2qgz::layers::raster_renderer::{
        DISCRETE_COLOR_RENDERER_CLASS_ID, DiscreteColorRenderer10_1, RasterRendererPrefix10_1,
        RasterRendererShared10_1, RasterRendererSharedLayout10_1, RasterRendererSlot10_1,
    };
    use mxd2qgz::objects::color_ramp::ColorRampSlot10_1;
    use mxd2qgz::storage::object_refs::ObjectEntry10_1;

    RasterRendererSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: DISCRETE_COLOR_RENDERER_CLASS_ID,
            key: 1,
        },
        body: Some(RasterRendererPrefix10_1::Discrete(Box::new(
            DiscreteColorRenderer10_1 {
                version: 1,
                colors: vec![0xff11_2233],
                text: String::new(),
                ramp: ColorRampSlot10_1::Null,
                shared: RasterRendererShared10_1 {
                    version: 1,
                    layout: RasterRendererSharedLayout10_1::Legacy([0, 25, 25, 0]),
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

fn tail_with_effects(
    long_f4: i32,
    raster_io: Option<(u16, u16, u16)>,
) -> mxd2qgz::layers::raster_layer_tail::RasterLayerTail10_1 {
    use mxd2qgz::layers::raster_layer_tail::{RasterLayerIo10_1, RasterLayerTail10_1};

    RasterLayerTail10_1 {
        doubles_bc_c4: [0.0; 2],
        long_f4,
        short_94: 0,
        long_100: None,
        legacy_extensions: Vec::new(),
        extra_safe_extensions: Vec::new(),
        double_104: None,
        wks_bits: None,
        related_name: None,
        related_objects: Vec::new(),
        envelope_f0: None,
        raster_io: raster_io.map(|(tag35, tag36, tag37)| RasterLayerIo10_1 {
            tag30_is_explicit_null: false,
            tag30_name: None,
            tag31_string: None,
            shorts_35_to_37: [tag35, tag36, tag37],
        }),
        string_128: None,
        short_v10: None,
        doubles_12c_134: None,
        geodata_xform_v13: None,
        envelope_v13: None,
        color_v14: None,
        color_indices_v14: Vec::new(),
        time: None,
        pixel_filter_v16: None,
        histograms_v17: Vec::new(),
    }
}

/// 验证 `RasterLayerTail10_1` 显示参数对位（见 `docs/mxd-10.1-raster-discrete-audit.md` §1）：
/// - `long_f4` → `transparency`
/// - `tag 35`（`shorts_35_to_37[0]`）→ `contrast` 覆盖
/// - `tag 36`（`shorts_35_to_37[1]`）→ `brightness` 覆盖
/// - `tag 37`（`shorts_35_to_37[2]`，`SupportsInteractive`）不影响透明度
#[test]
fn discrete_effects_projects_layer_transparency_from_tail() {
    use mxd2qgz::raster_style_projection::project_raster_drawing_with_tail;

    let slot = minimal_discrete_slot();

    // long_f4 = 33 → opacity="0.67"；tag 35 = 40 → contrast 覆盖 25；tag 36 = -10 → brightness 覆盖 25；
    // tag 37 = 77（SupportsInteractive）不得影响透明度。
    let tail_override = tail_with_effects(33, Some((40, (-10i16) as u16, 77)));
    let (drawing, notes) = project_raster_drawing_with_tail(&slot, &[], Some(&tail_override));
    let drawing = drawing.expect("离散颜色渲染器应成功投影");
    assert!(notes.is_empty(), "{notes:?}");
    let RasterRenderer::DiscreteColor { effects, .. } = &drawing.renderer else {
        panic!("预期 DiscreteColor");
    };
    assert_eq!(effects.transparency, Some(33));
    assert_eq!(effects.contrast, Some(40));
    assert_eq!(effects.brightness, Some(-10));
    let output = raster_renderer_xml_with_diagnostics(&drawing.renderer).unwrap();
    assert!(output.xml.contains("opacity=\"0.67\""), "{}", output.xml);
    assert_eq!(
        codes_of(&output.diagnostics),
        ["raster-discrete-index-approximate"]
    );

    // long_f4 = 0 而 tag 37 非 0 时，透明度仍为 None（tag 37 不是透明度），写出 opacity="1"。
    // tag 35 = 0、tag 36 = 0 覆盖旧体 Legacy[1..=2]，归一为 None。
    let tail_0 = tail_with_effects(0, Some((0, 0, 50)));
    let (drawing, _) = project_raster_drawing_with_tail(&slot, &[], Some(&tail_0));
    let drawing = drawing.expect("离散颜色渲染器应成功投影");
    let RasterRenderer::DiscreteColor { effects, .. } = &drawing.renderer else {
        panic!("预期 DiscreteColor");
    };
    assert_eq!(effects.transparency, None);
    assert_eq!(effects.contrast, None);
    assert_eq!(effects.brightness, None);
    let output = raster_renderer_xml_with_diagnostics(&drawing.renderer).unwrap();
    assert!(output.xml.contains("opacity=\"1\""), "{}", output.xml);
    assert!(
        output
            .diagnostics
            .iter()
            .any(|d| d.starts_with("raster-discrete-effects-partial: 透明度")),
        "{:?}",
        output.diagnostics
    );

    // tail.raster_io 缺失时保留旧体 Legacy[1..=2]，但 long_f4 仍提供透明度。
    let tail_no_io = tail_with_effects(20, None);
    let (drawing, notes) = project_raster_drawing_with_tail(&slot, &[], Some(&tail_no_io));
    let drawing = drawing.expect("离散颜色渲染器应成功投影");
    assert!(notes.is_empty(), "{notes:?}");
    let RasterRenderer::DiscreteColor { effects, .. } = &drawing.renderer else {
        panic!("预期 DiscreteColor");
    };
    assert_eq!(effects.transparency, Some(20));
    assert_eq!(effects.brightness, Some(25));
    assert_eq!(effects.contrast, Some(25));

    // 缺失 tail 时透明度为 None，保留旧体 Legacy[1..=2]，写出 opacity="1"。
    let (drawing, _) = project_raster_drawing_with_tail(&slot, &[], None);
    let drawing = drawing.expect("离散颜色渲染器应成功投影");
    let RasterRenderer::DiscreteColor { effects, .. } = &drawing.renderer else {
        panic!("预期 DiscreteColor");
    };
    assert_eq!(effects.transparency, None);
    assert_eq!(effects.brightness, Some(25));
    assert_eq!(effects.contrast, Some(25));
    let output = raster_renderer_xml_with_diagnostics(&drawing.renderer).unwrap();
    assert!(output.xml.contains("opacity=\"1\""), "{}", output.xml);

    // 负透明度（long_f4 = -5）按 i32 传入，由写出层钳制到 0 并诊断。
    let tail_neg = tail_with_effects(-5, None);
    let (drawing, _) = project_raster_drawing_with_tail(&slot, &[], Some(&tail_neg));
    let drawing = drawing.expect("离散颜色渲染器应成功投影");
    let RasterRenderer::DiscreteColor { effects, .. } = &drawing.renderer else {
        panic!("预期 DiscreteColor");
    };
    assert_eq!(effects.transparency, Some(-5));
    let output = raster_renderer_xml_with_diagnostics(&drawing.renderer).unwrap();
    assert!(output.xml.contains("opacity=\"1\""), "{}", output.xml);
    assert!(
        output
            .diagnostics
            .iter()
            .any(|d| d.starts_with("raster-discrete-effects-out-of-range: 透明度 -5")),
        "{:?}",
        output.diagnostics
    );
}
