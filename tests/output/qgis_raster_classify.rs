//! 栅格分级与唯一值渲染器的投影、写出和 QGIS API 读回测试。

use mxd2qgz::layers::feature_layer_tail::{
    LegendClassEntry10_1, LegendClassFormatSlot10_1, LegendClassPrefix10_1, LegendGroupPrefix10_1,
    LegendGroupSlot10_1,
};
use mxd2qgz::layers::raster_classify_renderer::{
    ClassificationMethod10_1, ClassificationNumericFields10_1, RASTER_CLASSIFY_RENDERER_CLASS_ID,
    RasterClassifyRenderer10_1,
};
use mxd2qgz::layers::raster_renderer::{
    RasterRendererPrefix10_1, RasterRendererShared10_1, RasterRendererSharedLayout10_1,
    RasterRendererSlot10_1,
};
use mxd2qgz::layers::raster_unique_value::{
    RASTER_UNIQUE_VALUE_COLORS_CLASS_ID, RasterUniqueClass10_1, RasterUniqueValueColorEntry10_1,
    RasterUniqueValueColorKey10_1, RasterUniqueValueColors10_1, RasterUniqueValueColorsSlot10_1,
    RasterUniqueValueLayout10_1, RasterUniqueValueRenderer10_1, UniqueValuesSlot10_1,
};
use mxd2qgz::maps::map_surround::LegendItemSlot10_1;
use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::{
    ColorBody10_1, ColorSlot10_1, RGB_COLOR_CLASS_ID, RgbColorBody10_1,
};
use mxd2qgz::objects::display_symbol::{ColorSymbolBody10_1, SymbolSlotFull10_1};
use mxd2qgz::objects::number_format::NumberFormatSlot10_1;
use mxd2qgz::objects::property_set::{PropertyValue10_1, PropertyValueObjectStream10_1};
use mxd2qgz::output::qgis::{WriteOptions, to_qgs};
use mxd2qgz::output::qgis_raster::{raster_renderer_xml, raster_renderer_xml_with_diagnostics};
use mxd2qgz::raster_style_projection::{RasterBandLookup, project_raster_drawing_with_bands};
use mxd2qgz::storage::object_refs::ObjectEntry10_1;
use roxmltree::Document;

const RASTER: [u8; 16] = [
    0x63, 0xd9, 0x91, 0x4c, 0x90, 0x33, 0xd2, 0x11, 0x8d, 0x25, 0x00, 0x00, 0xf8, 0x78, 0x05, 0x35,
];

fn shared() -> RasterRendererShared10_1 {
    RasterRendererShared10_1 {
        version: 1,
        layout: RasterRendererSharedLayout10_1::Legacy([0; 4]),
        shared_short_a: None,
        shared_long_a: None,
        shared_long_b: None,
        shared_byte: None,
        shared_short_b: None,
        color_ramp: None,
    }
}

fn rgb(r: u8, g: u8, b: u8, alpha: u8) -> Color {
    Color::Rgb { r, g, b, alpha }
}

fn color_symbol(r: u8, g: u8, b: u8) -> SymbolSlotFull10_1 {
    SymbolSlotFull10_1::ColorSymbol(Box::new(ColorSymbolBody10_1 {
        key: 0,
        version: 1,
        color: ColorSlot10_1::Color {
            class_id: RGB_COLOR_CLASS_ID,
            body: ColorBody10_1::Rgb(Box::new(RgbColorBody10_1 {
                key: 0,
                version_outer: 1,
                version_inner: 1,
                branch_flag: 1,
                doubles: None,
                cmyk_raw: Some(r as u32 | ((g as u32) << 8) | ((b as u32) << 16)),
                trailing_byte: 0,
                complement_byte_raw: 0,
            })),
        },
        integers: Some([0; 3]),
        stop: None,
    }))
}

fn legend_class(label: &str, symbol: SymbolSlotFull10_1) -> LegendClassPrefix10_1 {
    LegendClassPrefix10_1 {
        key: 0,
        version: 2,
        symbol,
        label: label.into(),
        description: String::new(),
        format: LegendClassFormatSlot10_1::Null,
        int32_1c: None,
        stop: None,
    }
}

fn legend_group(classes: Vec<LegendClassEntry10_1>) -> LegendGroupSlot10_1 {
    LegendGroupSlot10_1::LegendGroup(Box::new(LegendGroupPrefix10_1 {
        key: 1,
        version: 3,
        heading_short: -1,
        editable_short: Some(-1),
        heading: String::new(),
        class_count: classes.len() as i32,
        classes,
        trailing_short: Some(0),
        stop: None,
    }))
}

fn new_class(label: &str, r: u8, g: u8, b: u8) -> LegendClassEntry10_1 {
    LegendClassEntry10_1::NewObject(Box::new(legend_class(label, color_symbol(r, g, b))))
}

fn classify_slot(
    breaks: Vec<f64>,
    classes: Vec<LegendClassEntry10_1>,
    field: &str,
) -> RasterRendererSlot10_1 {
    RasterRendererSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: RASTER_CLASSIFY_RENDERER_CLASS_ID,
            key: 1,
        },
        body: Some(RasterRendererPrefix10_1::Classify(Box::new(
            RasterClassifyRenderer10_1 {
                version: 3,
                legacy_long: None,
                strings: [field.into(), String::new(), String::new()],
                classification_method: ClassificationMethod10_1::LegacyString(String::new()),
                legend_groups: vec![legend_group(classes)],
                legend_item: LegendItemSlot10_1::Null,
                legacy_values: None,
                breaks,
                numeric_fields: None,
                value_bounds: None,
                unique_values: None,
                records: None,
                trailing_short: None,
                shared: shared(),
            },
        ))),
    }
}

fn unique_slot(
    version: i32,
    strings: Vec<String>,
    groups: Vec<LegendGroupSlot10_1>,
    classes: Vec<RasterUniqueClass10_1>,
) -> RasterRendererSlot10_1 {
    let layout = if version < 3 {
        RasterUniqueValueLayout10_1::Legacy {
            before_groups: 0,
            legend_item: LegendItemSlot10_1::Null,
            colors: RasterUniqueValueColorsSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            samples: Vec::new(),
        }
    } else {
        RasterUniqueValueLayout10_1::Modern {
            unique_values: UniqueValuesSlot10_1 {
                entry: ObjectEntry10_1::Null,
                body: None,
            },
            ramp: None,
        }
    };
    RasterRendererSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: [
                0xbe, 0x98, 0x04, 0xd1, 0x16, 0x66, 0xd2, 0x11, 0xaa, 0xbc, 0x00, 0xc0, 0x4f, 0xa3,
                0x34, 0x16,
            ],
            key: 1,
        },
        body: Some(RasterRendererPrefix10_1::UniqueValue(Box::new(
            RasterUniqueValueRenderer10_1 {
                version,
                strings,
                first_short: 0,
                symbol: SymbolSlotFull10_1::Null,
                label: String::new(),
                legend_groups: groups,
                classes,
                second_short: 0,
                layout,
                shared: shared(),
            },
        ))),
    }
}

fn i4(value: i32) -> (PropertyValueObjectStream10_1, u16) {
    (
        PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw4(value.to_le_bytes())),
        0x03,
    )
}

fn r8(value: f64) -> (PropertyValueObjectStream10_1, u16) {
    (
        PropertyValueObjectStream10_1::Inline(PropertyValue10_1::Raw8(value.to_le_bytes())),
        0x05,
    )
}

fn unique_class(
    key: u32,
    values: Vec<(PropertyValueObjectStream10_1, u16)>,
) -> RasterUniqueClass10_1 {
    let (values, value_types): (Vec<_>, Vec<_>) = values.into_iter().unzip();
    RasterUniqueClass10_1 {
        raw_key: key,
        key,
        values,
        value_types,
    }
}

fn bands() -> Vec<RasterBandLookup<'static>> {
    vec![("Band_1", 0), ("Band_2", 1)]
}

fn project(slot: &RasterRendererSlot10_1) -> (Option<RasterDrawing>, Vec<String>) {
    project_raster_drawing_with_bands(slot, &bands())
}

fn classify_renderer() -> RasterRenderer {
    RasterRenderer::Classify {
        band: 1,
        breaks: vec![0.0, 10.0, 20.0],
        entries: vec![
            RasterClassEntry {
                color: rgb(255, 0, 0, 255),
                label: "低".into(),
            },
            RasterClassEntry {
                color: rgb(0, 0, 255, 255),
                label: "高".into(),
            },
        ],
    }
}

fn unique_renderer() -> RasterRenderer {
    RasterRenderer::UniqueValue {
        band: 1,
        entries: vec![
            RasterUniqueEntry {
                values: vec![1.0, 2.5],
                color: rgb(255, 0, 0, 255),
                label: "低".into(),
            },
            RasterUniqueEntry {
                values: vec![3.0],
                color: rgb(0, 0, 255, 255),
                label: "高".into(),
            },
        ],
    }
}

#[test]
fn classify_projection_pairs_breaks_with_legend_classes_and_resolves_band() {
    let slot = classify_slot(
        vec![0.0, 10.0, 20.0],
        vec![new_class("低", 255, 0, 0), new_class("高", 0, 0, 255)],
        "Band_2",
    );
    let (drawing, notes) = project(&slot);
    assert!(notes.is_empty(), "{notes:?}");
    let Some(RasterRenderer::Classify {
        band,
        breaks,
        entries,
    }) = drawing.map(|d| d.renderer)
    else {
        panic!("应投影为分级渲染器");
    };
    assert_eq!(band, 1);
    assert_eq!(breaks, [0.0, 10.0, 20.0]);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].label, "低");
    assert_eq!(entries[0].color, rgb(255, 0, 0, 255));
    assert_eq!(entries[1].label, "高");
    assert_eq!(entries[1].color, rgb(0, 0, 255, 255));
}

#[test]
fn classify_projection_reports_partial_for_count_mismatch_and_missing_color() {
    let slot = classify_slot(
        vec![0.0, 10.0, 20.0, 30.0],
        vec![new_class("低", 255, 0, 0), new_class("高", 0, 0, 255)],
        "Band_1",
    );
    let (drawing, notes) = project(&slot);
    let Some(RasterRenderer::Classify {
        breaks, entries, ..
    }) = drawing.map(|d| d.renderer)
    else {
        panic!("数量不一致时仍应按较小数量投影");
    };
    assert_eq!(breaks.len(), 3);
    assert_eq!(entries.len(), 2);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("raster-classify-partial:") && note.contains("数量不一致")),
        "{notes:?}"
    );

    let slot = classify_slot(
        vec![0.0, 10.0, 20.0],
        vec![new_class("低", 255, 0, 0), LegendClassEntry10_1::Null],
        "Band_1",
    );
    let (drawing, notes) = project(&slot);
    assert!(drawing.is_none());
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("raster-classify-partial:") && note.contains("为空或回引")),
        "{notes:?}"
    );

    let no_color =
        LegendClassEntry10_1::NewObject(Box::new(legend_class("无色", SymbolSlotFull10_1::Null)));
    let slot = classify_slot(
        vec![0.0, 10.0, 20.0],
        vec![new_class("低", 255, 0, 0), no_color],
        "Band_1",
    );
    let (drawing, notes) = project(&slot);
    assert!(drawing.is_none());
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("raster-classify-partial:")
                && note.contains("没有可用颜色")),
        "{notes:?}"
    );
}

#[test]
fn classify_projection_rejects_non_monotonic_or_short_breaks() {
    for breaks in [vec![10.0], vec![0.0, 10.0, 10.0], vec![0.0, f64::NAN, 20.0]] {
        let slot = classify_slot(
            breaks,
            vec![new_class("低", 255, 0, 0), new_class("高", 0, 0, 255)],
            "Band_1",
        );
        let (drawing, notes) = project(&slot);
        assert!(drawing.is_none(), "{notes:?}");
        assert!(
            notes
                .iter()
                .any(|note| note.starts_with("raster-classify-partial:")),
            "{notes:?}"
        );
    }
}

#[test]
fn classify_band_field_fallback_is_diagnosed() {
    let slot = classify_slot(
        vec![0.0, 10.0, 20.0],
        vec![new_class("低", 255, 0, 0), new_class("高", 0, 0, 255)],
        "不存在的波段",
    );
    let (drawing, notes) = project(&slot);
    let Some(RasterRenderer::Classify { band, .. }) = drawing.map(|d| d.renderer) else {
        panic!("波段定位失败时仍应投影");
    };
    assert_eq!(band, 0);
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("raster-band-field-unresolved:")),
        "{notes:?}"
    );
}

#[test]
fn unique_value_projection_uses_heading_and_class_keys() {
    let classes = vec![
        unique_class(0x0000_0000, vec![i4(1), r8(2.5)]),
        unique_class(0x0001_0000, vec![i4(3)]),
    ];
    let slot = unique_slot(
        3,
        vec![String::new(), "Band_2".into(), String::new()],
        vec![
            legend_group(vec![new_class("低", 255, 0, 0)]),
            legend_group(vec![new_class("高", 0, 0, 255)]),
        ],
        classes,
    );
    let (drawing, notes) = project(&slot);
    assert!(notes.is_empty(), "{notes:?}");
    let Some(RasterRenderer::UniqueValue { band, entries }) = drawing.map(|d| d.renderer) else {
        panic!("应投影为唯一值渲染器");
    };
    assert_eq!(band, 1);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].values, [1.0, 2.5]);
    assert_eq!(entries[0].label, "低");
    assert_eq!(entries[1].values, [3.0]);
    assert_eq!(entries[1].label, "高");
}

#[test]
fn unique_value_v1_reads_band_field_from_first_header_string() {
    let slot = unique_slot(
        1,
        vec!["Band_2".into(), String::new()],
        vec![legend_group(vec![new_class("低", 255, 0, 0)])],
        vec![unique_class(0, vec![i4(1)])],
    );
    let (drawing, notes) = project(&slot);
    assert!(notes.is_empty(), "{notes:?}");
    let Some(RasterRenderer::UniqueValue { band, entries }) = drawing.map(|d| d.renderer) else {
        panic!("应投影为唯一值渲染器");
    };
    assert_eq!(band, 1);
    assert_eq!(entries[0].values, [1.0]);
}

/// 构造带 UI 侧颜色枚举与采样统计的旧体槽，其余字段沿用 `unique_slot`。
fn legacy_unique_slot(
    version: i32,
    colors: Vec<u32>,
    samples: Vec<(f64, i32)>,
) -> RasterRendererSlot10_1 {
    let slot = unique_slot(
        version,
        vec!["Band_2".into(), String::new()],
        vec![legend_group(vec![new_class("低", 255, 0, 0)])],
        vec![unique_class(0, vec![i4(1)])],
    );
    let RasterRendererSlot10_1 {
        entry,
        body: Some(RasterRendererPrefix10_1::UniqueValue(mut body)),
    } = slot
    else {
        panic!("unique_slot 应构造唯一值渲染器");
    };
    body.layout = RasterUniqueValueLayout10_1::Legacy {
        before_groups: 0,
        legend_item: LegendItemSlot10_1::Null,
        colors: RasterUniqueValueColorsSlot10_1 {
            entry: ObjectEntry10_1::NewObject {
                class_id: RASTER_UNIQUE_VALUE_COLORS_CLASS_ID,
                key: 7,
            },
            body: Some(Box::new(RasterUniqueValueColors10_1 {
                version: 1,
                string_flag: 0,
                entries: vec![RasterUniqueValueColorEntry10_1 {
                    value: RasterUniqueValueColorKey10_1::Number(1.0),
                    colors,
                }],
            })),
        },
        samples,
    };
    RasterRendererSlot10_1 {
        entry,
        body: Some(RasterRendererPrefix10_1::UniqueValue(body)),
    }
}

/// 10.1 旧 Load 读完颜色对象即释放、采样只回填唯一值集合，二者都不影响
/// 类别分派；投影按图例类符号取色并记录两条说明。
#[test]
fn legacy_unique_value_projection_ignores_color_enum_and_samples() {
    for version in [1, 2] {
        let slot = legacy_unique_slot(version, vec![0x1122_3344], vec![(1.0, 0), (2.0, 1)]);
        let (drawing, notes) = project(&slot);
        let Some(RasterRenderer::UniqueValue { band, entries }) = drawing.map(|d| d.renderer)
        else {
            panic!("v{version} 旧体应投影为唯一值渲染器：{notes:?}");
        };
        assert_eq!(band, 1, "v{version} 旧体波段字段在 strings[0]");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].values, [1.0]);
        assert_eq!(entries[0].label, "低");
        // 枚举中的 0x11223344 没有消费方，不得覆盖图例类符号的红色。
        assert_eq!(entries[0].color, rgb(255, 0, 0, 255), "v{version}");
        let legacy: Vec<&String> = notes
            .iter()
            .filter(|note| note.starts_with("raster-unique-value-legacy:"))
            .collect();
        assert_eq!(legacy.len(), 2, "v{version} {notes:?}");
        assert!(
            legacy[0].contains("颜色枚举 1 类 1 个色值未参与投影"),
            "v{version} {:?}",
            legacy[0]
        );
        assert!(
            legacy[1].contains("采样统计 2 对"),
            "v{version} {:?}",
            legacy[1]
        );
    }

    // 空对象槽与零采样：没有旧体说明，仍正常投影。
    let slot = legacy_unique_slot(2, Vec::new(), Vec::new());
    let RasterRendererSlot10_1 {
        body: Some(RasterRendererPrefix10_1::UniqueValue(mut body)),
        ..
    } = slot
    else {
        panic!("应构造唯一值渲染器");
    };
    let RasterUniqueValueLayout10_1::Legacy {
        colors, samples, ..
    } = &mut body.layout
    else {
        panic!("应为旧体布局");
    };
    *colors = RasterUniqueValueColorsSlot10_1 {
        entry: ObjectEntry10_1::Null,
        body: None,
    };
    samples.clear();
    let renderer_class_id = [
        0x95, 0xb5, 0x42, 0x08, 0x2f, 0x4f, 0xd2, 0x11, 0x9f, 0x43, 0x00, 0xc0, 0x4f, 0x8e, 0xce,
        0x3d,
    ];
    let slot = RasterRendererSlot10_1 {
        entry: ObjectEntry10_1::NewObject {
            class_id: renderer_class_id,
            key: 1,
        },
        body: Some(RasterRendererPrefix10_1::UniqueValue(body)),
    };
    let (drawing, notes) = project(&slot);
    assert!(drawing.is_some(), "{notes:?}");
    assert!(
        !notes
            .iter()
            .any(|note| note.starts_with("raster-unique-value-legacy:")),
        "{notes:?}"
    );
}

#[test]
fn unique_value_projection_skips_missing_classes_and_non_numeric_values() {
    let mut classes = vec![
        unique_class(0x0005_0000, vec![i4(1)]),
        unique_class(
            0,
            vec![(
                PropertyValueObjectStream10_1::Inline(PropertyValue10_1::String("x".into())),
                0x08,
            )],
        ),
        unique_class(0, vec![i4(2), i4(3)]),
    ];
    // 第三类的值与类型数量不一致，第一类键越界，第二类不是数值。
    classes[2].value_types.truncate(1);
    let slot = unique_slot(
        3,
        vec![String::new(), "Band_1".into(), String::new()],
        vec![legend_group(vec![new_class("低", 255, 0, 0)])],
        classes,
    );
    let (drawing, notes) = project(&slot);
    assert!(drawing.is_none(), "三类都应被跳过");
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("raster-unique-value-partial:")
                && note.contains("没有对应的新建图例类")),
        "{notes:?}"
    );
    assert!(
        notes.iter().any(|note| note.contains("不是可写出的数值")),
        "{notes:?}"
    );
    assert!(
        notes.iter().any(|note| note.contains("数量不一致")),
        "{notes:?}"
    );
    assert!(
        notes.iter().any(|note| note.contains("没有可投影的类别")),
        "{notes:?}"
    );
}

#[test]
fn unique_value_projection_skips_empty_class_list() {
    let slot = unique_slot(
        3,
        vec![String::new(), "Band_1".into(), String::new()],
        vec![legend_group(vec![new_class("低", 255, 0, 0)])],
        Vec::new(),
    );
    let (drawing, notes) = project(&slot);
    assert!(drawing.is_none());
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("raster-unique-value-partial:")),
        "{notes:?}"
    );
}

#[test]
fn classify_projection_reverses_entries_when_sort_classes_descending() {
    let mut ascending = classify_slot(
        vec![0.0, 10.0, 20.0],
        vec![new_class("低", 255, 0, 0), new_class("高", 0, 0, 255)],
        "Band_1",
    );
    let Some(RasterRendererPrefix10_1::Classify(body)) = ascending.body.as_mut() else {
        panic!("应为分级渲染器");
    };
    body.numeric_fields = Some(ClassificationNumericFields10_1 {
        short_a: 0xffff,
        format: NumberFormatSlot10_1::Null,
        short_b: 0,
        double: 0.0,
    });
    let (drawing, notes) = project(&ascending);
    assert!(notes.is_empty(), "{notes:?}");
    let Some(RasterRenderer::Classify { entries, .. }) = drawing.map(|d| d.renderer) else {
        panic!("应投影为分级渲染器");
    };
    assert_eq!(entries[0].label, "低");
    assert_eq!(entries[1].label, "高");

    let mut descending = ascending;
    let Some(RasterRendererPrefix10_1::Classify(body)) = descending.body.as_mut() else {
        panic!("应为分级渲染器");
    };
    body.numeric_fields.as_mut().unwrap().short_a = 0;
    let (drawing, notes) = project(&descending);
    assert!(notes.is_empty(), "{notes:?}");
    let Some(RasterRenderer::Classify { entries, .. }) = drawing.map(|d| d.renderer) else {
        panic!("应投影为分级渲染器");
    };
    assert_eq!(entries[0].label, "高");
    assert_eq!(entries[0].color, rgb(0, 0, 255, 255));
    assert_eq!(entries[1].label, "低");
    assert_eq!(entries[1].color, rgb(255, 0, 0, 255));
}

#[test]
fn classify_xml_is_singleband_pseudocolor_with_upper_bounds() {
    let written = raster_renderer_xml_with_diagnostics(&classify_renderer()).unwrap();
    assert!(written.diagnostics.is_empty(), "{:?}", written.diagnostics);
    let wrapped = format!("<root>{}</root>", written.xml);
    let document = Document::parse(&wrapped).unwrap();
    let renderer = document
        .descendants()
        .find(|node| node.has_tag_name("rasterrenderer"))
        .unwrap();
    assert_eq!(renderer.attribute("type"), Some("singlebandpseudocolor"));
    assert_eq!(renderer.attribute("band"), Some("2"));
    assert_eq!(renderer.attribute("classificationMin"), Some("0"));
    assert_eq!(renderer.attribute("classificationMax"), Some("20"));
    let shader = renderer
        .descendants()
        .find(|node| node.has_tag_name("colorrampshader"))
        .unwrap();
    assert_eq!(shader.attribute("colorRampType"), Some("DISCRETE"));
    assert_eq!(shader.attribute("classificationMode"), Some("1"));
    assert_eq!(shader.attribute("maximumValue"), Some("20"));
    let items: Vec<_> = shader
        .children()
        .filter(|node| node.has_tag_name("item"))
        .collect();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].attribute("value"), Some("10"));
    assert_eq!(items[0].attribute("color"), Some("#ff0000"));
    assert_eq!(items[0].attribute("label"), Some("低"));
    assert_eq!(items[1].attribute("value"), Some("inf"));
    assert_eq!(items[1].attribute("color"), Some("#0000ff"));
    assert_eq!(items[1].attribute("label"), Some("高"));
}

#[test]
fn unique_value_xml_is_paletted_and_deduplicates_values() {
    let renderer = RasterRenderer::UniqueValue {
        band: 1,
        entries: vec![
            RasterUniqueEntry {
                values: vec![1.0, 2.5],
                color: rgb(255, 0, 0, 255),
                label: "低".into(),
            },
            RasterUniqueEntry {
                values: vec![1.0, 3.0],
                color: rgb(0, 0, 255, 255),
                label: "高".into(),
            },
        ],
    };
    let written = raster_renderer_xml_with_diagnostics(&renderer).unwrap();
    assert_eq!(written.diagnostics.len(), 1, "{:?}", written.diagnostics);
    assert!(
        written.diagnostics[0].starts_with("raster-unique-value-partial:")
            && written.diagnostics[0].contains("重复"),
        "{:?}",
        written.diagnostics
    );
    let wrapped = format!("<root>{}</root>", written.xml);
    let document = Document::parse(&wrapped).unwrap();
    let palette: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("paletteEntry"))
        .collect();
    assert_eq!(palette.len(), 3);
    assert_eq!(palette[0].attribute("value"), Some("1"));
    assert_eq!(palette[0].attribute("label"), Some("低"));
    assert_eq!(palette[1].attribute("value"), Some("2.5"));
    assert_eq!(palette[2].attribute("value"), Some("3"));
    assert_eq!(palette[2].attribute("label"), Some("高"));
    assert_eq!(
        document
            .descendants()
            .find(|node| node.has_tag_name("rasterrenderer"))
            .unwrap()
            .attribute("type"),
        Some("paletted")
    );
}

#[test]
fn invalid_breaks_and_non_finite_values_are_rejected() {
    let short = RasterRenderer::Classify {
        band: 0,
        breaks: vec![0.0, 10.0],
        entries: vec![
            RasterClassEntry {
                color: rgb(0, 0, 0, 255),
                label: String::new(),
            },
            RasterClassEntry {
                color: rgb(0, 0, 0, 255),
                label: String::new(),
            },
        ],
    };
    assert!(
        raster_renderer_xml(&short)
            .unwrap_err()
            .iter()
            .any(|error| error.starts_with("invalid-breaks:"))
    );

    let flat = RasterRenderer::Classify {
        band: 0,
        breaks: vec![0.0, 10.0, 10.0],
        entries: vec![
            RasterClassEntry {
                color: rgb(0, 0, 0, 255),
                label: String::new(),
            },
            RasterClassEntry {
                color: rgb(0, 0, 0, 255),
                label: String::new(),
            },
        ],
    };
    assert!(
        raster_renderer_xml(&flat)
            .unwrap_err()
            .iter()
            .any(|error| error.starts_with("invalid-breaks:"))
    );

    let non_finite = RasterRenderer::UniqueValue {
        band: 0,
        entries: vec![RasterUniqueEntry {
            values: vec![f64::NAN],
            color: rgb(0, 0, 0, 255),
            label: String::new(),
        }],
    };
    assert!(
        raster_renderer_xml(&non_finite)
            .unwrap_err()
            .iter()
            .any(|error| error.starts_with("invalid-number:"))
    );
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
        xmin: 0.0,
        ymin: 0.0,
        xmax: 1.0,
        ymax: 1.0,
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

fn render(layers: Vec<LayerNode>) -> mxd2qgz::output::qgis::QgsOutput {
    let map = Map {
        name: Some("栅格分级与唯一值".into()),
        frames: vec![DataFrame {
            name: "主框".into(),
            secondary_name: None,
            children: layers,
            crs: Some(crs()),
            extent: Some(extent()),
            unknown_fields: vec![],
        }],
        layout: None,
        unknown_fields: vec![],
    };
    to_qgs(&map, &WriteOptions::new("/tmp/source"), "/tmp/output").unwrap()
}

#[test]
fn qgs_output_keeps_raster_projection_diagnostics() {
    let output = render(vec![
        raster_layer(
            "分级",
            RasterDrawing {
                renderer: classify_renderer(),
                notes: vec!["raster-unique-value-partial: 投影说明".into()],
            },
        ),
        raster_layer(
            "唯一值",
            RasterDrawing {
                renderer: unique_renderer(),
                notes: vec!["未登记的普通说明".into()],
            },
        ),
        raster_layer(
            "旧体",
            project(&legacy_unique_slot(1, vec![0x1122_3344], vec![(1.0, 0)]))
                .0
                .unwrap(),
        ),
    ]);
    let codes: Vec<_> = output.diagnostics.iter().map(|d| d.code).collect();
    assert!(codes.contains(&"raster-unique-value-partial"), "{codes:?}");
    assert!(
        !codes.contains(&"raster-classify-boundary-approximate"),
        "{codes:?}"
    );
    assert!(codes.contains(&"drawing-incomplete"), "{codes:?}");
    // 旧体说明已登记静态码：颜色枚举与采样统计各一条。
    let legacy: Vec<_> = output
        .diagnostics
        .iter()
        .filter(|d| d.code == "raster-unique-value-legacy")
        .collect();
    assert_eq!(legacy.len(), 2, "{:?}", output.diagnostics);
    assert!(
        legacy[0]
            .message
            .contains("旧体颜色枚举 1 类 1 个色值未参与投影")
    );
    assert!(legacy[1].message.contains("旧体采样统计 1 对"));
}

#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_raster -- --ignored --nocapture"]
fn qgis_api_reads_back_classify_and_unique_value_renderers() {
    let _guard = super::QGIS_API_LOCK.lock().unwrap();
    let output = render(vec![
        raster_layer(
            "分级",
            RasterDrawing {
                renderer: classify_renderer(),
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "唯一值",
            RasterDrawing {
                renderer: unique_renderer(),
                notes: Vec::new(),
            },
        ),
        raster_layer(
            "旧体唯一值",
            project(&legacy_unique_slot(2, vec![0x1122_3344], vec![(1.0, 0)]))
                .0
                .unwrap(),
        ),
    ]);
    let temp = tempfile::tempdir().unwrap();
    let project_path = temp.path().join("raster_classify.qgs");
    std::fs::write(&project_path, &output.xml).unwrap();
    let script = r##"
import math
import struct
import sys
from pathlib import Path
from osgeo import gdal
from qgis.PyQt.QtCore import Qt
from qgis.core import QgsApplication, QgsColorRampShader, QgsLayerTreeModel, QgsProject, QgsRasterLayer

app = QgsApplication([], False)
app.initQgis()
project = QgsProject()
if not project.read(sys.argv[1]):
    raise SystemExit("read failed")
for name in ("分级", "唯一值", "旧体唯一值"):
    found = project.mapLayersByName(name)
    if len(found) != 1:
        raise SystemExit("layer count for " + name + ": " + str(len(found)))
    renderer = found[0].renderer()
    if renderer is None:
        raise SystemExit("renderer is None: " + name)
    print(name, renderer.type(), renderer.band())
    if name == "分级":
        if renderer.type() != "singlebandpseudocolor":
            raise SystemExit("classify renderer type: " + renderer.type())
        if renderer.band() != 2:
            raise SystemExit("classify band")
        shader = renderer.shader().rasterShaderFunction()
        if shader.colorRampType() != QgsColorRampShader.Discrete:
            raise SystemExit("classify ramp type")
        items = [(i.value, i.color.name(), i.label) for i in shader.colorRampItemList()]
        print("classify items:", items)
        if items != [(10.0, "#ff0000", "低"), (math.inf, "#0000ff", "高")]:
            raise SystemExit("classify items")
        if renderer.classificationMax() != 20.0 or shader.maximumValue() != 20.0:
            raise SystemExit("classify maximum")
        legend = [(label, color.name()) for label, color in shader.legendSymbologyItems()]
        if legend != [("低", "#ff0000"), ("高", "#0000ff")]:
            raise SystemExit("classify legend: " + str(legend))
        cases = [
            (-1.0, (True, 255, 0, 0, 255)),
            (0.0, (True, 255, 0, 0, 255)),
            (10.0, (True, 255, 0, 0, 255)),
            (math.nextafter(10.0, math.inf), (True, 0, 0, 255, 255)),
            (20.0, (True, 0, 0, 255, 255)),
            (math.nextafter(20.0, math.inf), (True, 0, 0, 255, 255)),
            (25.0, (True, 0, 0, 255, 255)),
            (sys.float_info.max, (True, 0, 0, 255, 255)),
            (math.inf, None),
            (-math.inf, None),
            (math.nan, None),
        ]
        for value, expected in cases:
            got = shader.shade(value)
            print("shade", value, got)
            if expected is None:
                if got[0]:
                    raise SystemExit("non-finite value should be transparent: " + str(value))
            elif got != expected:
                raise SystemExit("shade %r: %r != %r" % (value, got, expected))
        # 用有效数据源检查读回的渲染器及图层树里的实际图例。
        raster_path = str(Path(sys.argv[1]).with_name("classify.tif"))
        values = [10.0, 20.0, 25.0, 1e3, -9999.0]
        width = len(values)
        gdal.UseExceptions()
        dataset = gdal.GetDriverByName("GTiff").Create(raster_path, width, 1, 2, gdal.GDT_Float64)
        dataset.SetGeoTransform((0, 1, 0, 1, 0, -1))
        dataset.GetRasterBand(1).WriteRaster(0, 0, width, 1, struct.pack("=5d", 1, 2, 3, 4, 5))
        band = dataset.GetRasterBand(2)
        band.SetNoDataValue(-9999.0)
        band.WriteRaster(0, 0, width, 1, struct.pack(f"={width}d", *values))
        band = dataset = None
        raster = QgsRasterLayer(raster_path, "分级像元")
        if not raster.isValid():
            raise SystemExit("classify test raster is invalid")
        raster.setRenderer(renderer.clone())
        block = raster.renderer().block(1, raster.extent(), width, 1)
        colors = [block.color(0, col) for col in range(width)]
        if colors != [0xffff0000, 0xff0000ff, 0xff0000ff, 0xff0000ff, 0]:
            raise SystemExit("classify pixels: " + str(colors))
        with_raster = QgsProject()
        with_raster.addMapLayer(raster)
        root = with_raster.layerTreeRoot()
        model = QgsLayerTreeModel(root)
        nodes = model.layerLegendNodes(root.findLayer(raster.id()))
        labels = [node.data(Qt.ItemDataRole.DisplayRole) for node in nodes]
        if labels != [raster.dataProvider().displayBandName(2), "低", "高"]:
            raise SystemExit("classify layer tree legend: " + str(labels))
        del nodes, model
        with_raster.clear()
    else:
        if renderer.type() != "paletted":
            raise SystemExit("unique renderer type: " + renderer.type())
        if renderer.band() != 2:
            raise SystemExit("unique band")
        classes = [(c.value, c.color.name(), c.label) for c in renderer.classes()]
        print("unique classes:", classes)
        expected = (
            [(1.0, "#ff0000", "低"), (2.5, "#ff0000", "低"), (3.0, "#0000ff", "高")]
            if name == "唯一值"
            else [(1.0, "#ff0000", "低")]
        )
        if classes != expected:
            raise SystemExit("unique classes for " + name + ": " + str(classes))
print("QGIS_API_OK")
"##;
    let script_path = temp.path().join("raster_classify_probe.py");
    std::fs::write(&script_path, script).unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script_path)
        .arg(&project_path)
        .env("QT_QPA_PLATFORM", "offscreen")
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

/// 本地 10.1 SDK 介质中的 Portland 工程在 `/Maps` 偏移 `0x73b30` 有一个
/// RasterClassifyRenderer，图例类为五个 ColorSymbol（键 953/956/959/962/965）。
/// 该工程的 RasterLayer 名称列表在渲染器之前遇未知类，完整解析到不了渲染器，
/// 因此这里只对渲染器体做辅助验证；文件缺失时跳过。
#[test]
#[ignore = "需要本地 10.1 SDK 安装介质提取工程"]
fn sdk_sample_classify_body_projects_breaks_and_legend_classes() {
    use mxd2qgz::layers::raster_renderer::read_raster_renderer_slot_prefix_10_1;
    use mxd2qgz::storage::object_refs::RefTable10_1;
    use mxd2qgz::stream::reader::Reader;
    use std::io::Read as _;
    use std::path::Path;

    // 主仓库内为 temp/…，独立工作树内位于 ../../…（工作树在 temp/wt/ 下）。
    let relative = "terra-round8-old/sdk-java/portland.mxd.4896861F_D89C_46BA_ABEC_17591162B2B1";
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = [
        manifest.join("temp").join(relative),
        manifest.join("../..").join(relative),
    ]
    .into_iter()
    .find(|path| path.exists());
    let Some(path) = path else {
        println!("跳过：本地 SDK 样本不存在");
        return;
    };
    let Ok(mut doc) = cfb::open(&path) else {
        println!("跳过：本地 SDK 样本不存在");
        return;
    };
    let mut maps = Vec::new();
    doc.open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    let mut reader = Reader::new(&maps);
    reader.read_bytes(0x73b30).unwrap();
    let mut refs = RefTable10_1::new();
    let slot = read_raster_renderer_slot_prefix_10_1(&mut reader, 1_000_000, &mut refs)
        .expect("读取 Portland 分级渲染器");
    assert_eq!(reader.position(), 0x75da0);
    let bands: Vec<RasterBandLookup<'_>> = Vec::new();
    let (drawing, notes) = project_raster_drawing_with_bands(&slot, &bands);
    println!("notes: {notes:?}");
    let Some(drawing) = drawing else {
        panic!("分级渲染器应可投影：{notes:?}");
    };
    let RasterRenderer::Classify {
        band,
        breaks,
        entries,
    } = drawing.renderer
    else {
        panic!("应投影为分级渲染器");
    };
    assert_eq!(band, 0, "没有波段名时按第 1 波段回退");
    assert_eq!(entries.len(), 5, "{notes:?}");
    assert_eq!(breaks.len(), entries.len() + 1);
    println!(
        "breaks={breaks:?} labels={:?}",
        entries
            .iter()
            .map(|entry| entry.label.as_str())
            .collect::<Vec<_>>()
    );
    for entry in &entries {
        assert!(
            matches!(entry.color, Color::Rgb { .. }),
            "ColorSymbol 应投影为 RGB：{:?}",
            entry.color
        );
    }
    assert!(
        notes
            .iter()
            .any(|note| note.starts_with("raster-band-field-unresolved:")),
        "{notes:?}"
    );
}
