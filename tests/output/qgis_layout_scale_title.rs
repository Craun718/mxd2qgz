//! MapTitle、ScaleText、ScaleLine 与组内装饰框的投影、写出与 QGIS API 读回
//! 测试。
//!
//! 参考样本 `samples/测试底图.mxd` 的 `/PageLayout` 既没有 MapSurroundFrame
//! 也没有组元素，因此投影测试用合成流：`/Maps` 沿用样本（根 Map 键 29），
//! `/PageLayout` 含 1 个回引它的地图框、4 个根级装饰框（MapTitle、Absolute
//! ScaleText、Relative ScaleText、ScaleLine）与 1 个组，组内含 1 个经
//! IMapFrame 回引到根地图框的 Legend 装饰框。字段序依据
//! `docs/mxd-layout-surrounds-20261226.md`；合成输入只覆盖代码契约，不代表
//! 格式已在目标软件中验证。

use super::qgis_layout_surrounds::{
    ROOT_MAP_KEY, base_frame, common_prefix, crs, entry, layout, layout_xml_with_diagnostics,
    legend_body, map_frame, map_frame_element, null_slot, push_element, sample_maps, string,
    surround_element,
};
use mxd2qgz::maps::group_element::{GROUP_ELEMENT_CLASS_ID, GroupChild10_1};
use mxd2qgz::maps::map_object::MapSurroundElement10_1;
use mxd2qgz::maps::map_surround::LEGEND_CLASS_ID;
use mxd2qgz::maps::map_surround_family::{
    MAP_TITLE_CLASS_ID, SCALE_LINE_CLASS_ID, SCALE_TEXT_CLASS_ID, STEPPED_SCALE_LINE_CLASS_ID,
};
use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};
use mxd2qgz::model::*;
use mxd2qgz::objects::display_color::RGB_COLOR_CLASS_ID;
use mxd2qgz::objects::display_symbol::SIMPLE_LINE_SYMBOL_CLASS_ID;
use mxd2qgz::output::qgis::to_qgs;
use roxmltree::Document;
use std::path::Path;

/// `esriScaleTextStyleEnum`（esriCarto.olb 10.1）：Absolute=0、Relative=1。
const SCALE_TEXT_ABSOLUTE: i32 = 0;
const SCALE_TEXT_RELATIVE: i32 = 1;
/// `esriUnits::esriMeters`。
const ESRI_METERS: i32 = 9;

/// 根地图框的对象键；样本 `/Maps` 的最高对象键约 2238，取空段。
const MAP_FRAME_KEY: u32 = 31_007;

/// MapTitle 体（自身版本 1）：只有共同前缀，名称字段就是标题文本。
fn map_title_body(title: &str, map_key: u32) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(common_prefix(title, Some(map_key)));
    bytes
}

/// ScaleText 体（自身版本 3）：共同前缀 + Style / Format / PageUnits /
/// MapUnits + 空 ITextElement + PageUnitLabel / MapUnitLabel + 空
/// INumberFormat + Separator。
fn scale_text_body(map_key: Option<u32>, style: i32) -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    bytes.extend(common_prefix("比例文本", map_key));
    bytes.extend(style.to_le_bytes());
    bytes.extend(string("1:%s"));
    bytes.extend(2_i32.to_le_bytes()); // PageUnits
    bytes.extend(ESRI_METERS.to_le_bytes()); // MapUnits
    bytes.extend(null_slot()); // ITextElement
    bytes.extend(string("cm")); // PageUnitLabel
    bytes.extend(string("m")); // MapUnitLabel
    bytes.extend(null_slot()); // INumberFormat
    bytes.extend(string("/")); // Separator
    bytes
}

/// 合成 ScaleLine 体的可调字段。默认值即既有参考流：Divisions 3、零点前
/// 1 段、不细分、米、MarkPosition 0、MarkFrequency 5、刻度高度 5/2 磅、
/// 三个线符号槽为空。
#[derive(Clone)]
struct ScaleLineOptions {
    stepped: bool,
    divisions: u16,
    before_zero: u16,
    subdivisions: u16,
    units: i32,
    unit_label: &'static str,
    mark_position: i32,
    mark_frequency: i32,
    /// DivisionMarkHeight 与 SubdivisionMarkHeight（磅）。
    heights: [f64; 2],
    /// 依次为横线、分划刻度、细分刻度的 SimpleLineSymbol 颜色
    /// （`0x00BBGGRR`，线宽 0.4 磅）；`None` 为空槽。
    symbols: [Option<u32>; 3],
}

impl Default for ScaleLineOptions {
    fn default() -> Self {
        Self {
            stepped: false,
            divisions: 3,
            before_zero: 1,
            subdivisions: 0,
            units: ESRI_METERS,
            unit_label: "米",
            mark_position: 0,
            mark_frequency: 5,
            heights: [5.0, 2.0],
            symbols: [None; 3],
        }
    }
}

impl ScaleLineOptions {
    fn with(self, edit: impl FnOnce(&mut Self)) -> Self {
        let mut options = self;
        edit(&mut options);
        options
    }

    /// 对象头类标识：SteppedScaleLine 与 ScaleLine 只差尾部多出的 double。
    fn class_id(&self) -> &'static [u8; 16] {
        if self.stepped {
            &STEPPED_SCALE_LINE_CLASS_ID
        } else {
            &SCALE_LINE_CLASS_ID
        }
    }
}

/// RgbColor 槽（版本 1/1，flag≠0 的 packed 分支；packed 为 0x00BBGGRR）。
fn rgb_color_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = entry(&RGB_COLOR_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.push(1);
    bytes.extend(packed.to_le_bytes());
    bytes.push(0);
    bytes.push(0);
    bytes
}

/// SimpleLineSymbol 槽（版本 1）：颜色、宽（磅）、样式、ROP2、MapLevel。
fn simple_line_slot(key: u32, packed: u32) -> Vec<u8> {
    let mut bytes = entry(&SIMPLE_LINE_SYMBOL_CLASS_ID, key);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(rgb_color_slot(key + 1000, packed));
    bytes.extend(0.4_f64.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes
}

fn line_slot(key: u32, packed: Option<u32>) -> Vec<u8> {
    packed.map_or_else(null_slot, |packed| simple_line_slot(key, packed))
}

/// ScaleLine / SteppedScaleLine 体（自身 1、基类 6、中段 1、尾段 2）。
///
/// 基类段与填充比例尺子类同构：`base_double_a` 是 Division，
/// `base_shorts` 依次是 Divisions、DivisionsBeforeZero、Subdivisions，
/// `base_int_a` 是 Units，`base_string` 是 UnitLabel。基类 ≥4 时 Division 由
/// `base_tail_double` 覆盖，0 表示回退到 `base_double_a`。中段是横线
/// ILineSymbol；尾段依次是 DivisionMarkSymbol、SubdivisionMarkSymbol、两个
/// 刻度高度、MarkPosition、MarkFrequency；SteppedScaleLine 另有 BarHeight。
/// 文字符号与数字格式槽为空。
fn scale_line_body(map_key: u32, symbol_key: u32, options: &ScaleLineOptions) -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(6_u16.to_le_bytes()); // 基类版本
    bytes.extend(common_prefix("比例线", Some(map_key)));
    bytes.extend(500.0_f64.to_le_bytes()); // base_double_a
    bytes.extend(options.divisions.to_le_bytes()); // Divisions
    bytes.extend(options.before_zero.to_le_bytes()); // DivisionsBeforeZero
    bytes.extend(options.subdivisions.to_le_bytes()); // Subdivisions
    bytes.extend(options.units.to_le_bytes()); // base_int_a
    bytes.extend(string(options.unit_label)); // base_string
    bytes.extend(0_i32.to_le_bytes()); // base_int_b
    bytes.extend(0.0_f64.to_le_bytes()); // base_double_b
    bytes.extend(null_slot()); // label_symbol
    bytes.extend(3_i32.to_le_bytes()); // base_int_c
    bytes.extend(0_i32.to_le_bytes()); // base_int_d
    bytes.extend(3.0_f64.to_le_bytes()); // base_double_c
    bytes.extend(null_slot()); // second_symbol
    bytes.extend(null_slot()); // number_format
    bytes.extend(0_i32.to_le_bytes()); // base_tail_int
    bytes.extend(0.0_f64.to_le_bytes()); // base_tail_double：不覆盖 Division
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_a
    bytes.extend(0_u16.to_le_bytes()); // base_tail_short_b
    bytes.extend(1_u16.to_le_bytes()); // 中段版本
    bytes.extend(line_slot(symbol_key, options.symbols[0])); // LineSymbol
    bytes.extend(2_u16.to_le_bytes()); // 尾段版本
    bytes.extend(line_slot(symbol_key + 1, options.symbols[1])); // tail_symbol_a
    bytes.extend(line_slot(symbol_key + 2, options.symbols[2])); // tail_symbol_b
    bytes.extend(options.heights[0].to_le_bytes()); // DivisionMarkHeight
    bytes.extend(options.heights[1].to_le_bytes()); // SubdivisionMarkHeight
    bytes.extend(options.mark_position.to_le_bytes()); // MarkPosition
    bytes.extend(options.mark_frequency.to_le_bytes()); // MarkFrequency
    if options.stepped {
        bytes.extend(7.0_f64.to_le_bytes()); // IScaleBar.BarHeight
    }
    bytes
}

/// 组元素（版本 2，无几何槽）：ElementProperties v0 + 子元素 + BaseFrameElement。
fn group_element(key: u32, children: &[Vec<u8>]) -> Vec<u8> {
    let mut bytes = entry(&GROUP_ELEMENT_CLASS_ID, key);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes()); // ElementProperties v0
    for _ in 0..2 {
        bytes.extend(2_u32.to_le_bytes());
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0; 4 + 16]);
    bytes.extend((children.len() as u32).to_le_bytes());
    for child in children {
        bytes.extend(child);
    }
    bytes.extend(base_frame());
    bytes
}

/// 合成 `/PageLayout`：地图框 + MapTitle + 两个 ScaleText + ScaleLine + 组。
fn page_stream() -> Vec<u8> {
    let frame = map_frame_element(MAP_FRAME_KEY, ROOT_MAP_KEY);
    let mut surround = entry(&MAP_TITLE_CLASS_ID, 31_021);
    surround.extend(map_title_body("测试地图标题", ROOT_MAP_KEY));
    let title = surround_element(31_020, &surround, &null_slot(), [20.0, 18.0, 27.0, 19.5]);
    let mut surround = entry(&SCALE_TEXT_CLASS_ID, 31_023);
    surround.extend(scale_text_body(None, SCALE_TEXT_ABSOLUTE));
    let absolute = surround_element(
        31_022,
        &surround,
        &entry(&MAP_FRAME_CLASS_ID, MAP_FRAME_KEY),
        [2.0, 1.0, 7.0, 2.0],
    );
    let mut surround = entry(&SCALE_TEXT_CLASS_ID, 31_025);
    surround.extend(scale_text_body(Some(ROOT_MAP_KEY), SCALE_TEXT_RELATIVE));
    let relative = surround_element(31_024, &surround, &null_slot(), [8.0, 1.0, 13.0, 2.0]);
    let mut surround = entry(&SCALE_LINE_CLASS_ID, 31_027);
    surround.extend(scale_line_body(
        ROOT_MAP_KEY,
        31_527,
        &ScaleLineOptions::default(),
    ));
    let line = surround_element(31_026, &surround, &null_slot(), [14.0, 1.0, 19.0, 2.0]);
    let mut legend = entry(&LEGEND_CLASS_ID, 31_031);
    legend.extend(legend_body("组内图例", None, "组内图例标题"));
    let inner = surround_element(
        31_030,
        &legend,
        &entry(&MAP_FRAME_CLASS_ID, MAP_FRAME_KEY),
        [23.0, 10.0, 28.0, 19.0],
    );
    let group = group_element(31_029, &[inner]);

    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(6_u32.to_le_bytes());
    push_element(&mut page, &frame);
    push_element(&mut page, &title);
    push_element(&mut page, &absolute);
    push_element(&mut page, &relative);
    push_element(&mut page, &line);
    push_element(&mut page, &group);
    page
}

/// 投影：MapTitle、ScaleText（Absolute/Relative）、ScaleLine 与组内装饰框。
#[test]
fn title_scale_text_scale_line_and_group_surround_project() {
    let report =
        mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(&sample_maps(), Some(&page_stream()))
            .expect("解析样本 /Maps 与合成 /PageLayout");
    let parsed = report.page_layout.expect("页面布局应解析");
    assert_eq!(
        parsed.surround_frames.len(),
        4,
        "stop={:?} diagnostics={:?}",
        parsed.stop,
        report.diagnostics
    );
    assert_eq!(parsed.groups.len(), 1);
    assert!(matches!(
        &parsed.groups[0].children[..],
        [GroupChild10_1::SurroundFrame(_)]
    ));

    let layout = report
        .map
        .layout
        .as_ref()
        .unwrap_or_else(|| panic!("布局应投影：{:?}", report.diagnostics));
    assert_eq!(layout.items.len(), 6, "{:?}", layout.items);
    assert!(matches!(layout.items[0], LayoutItem::MapFrame(_)));

    let LayoutItem::Legend(legend) = &layout.items[1] else {
        panic!("组内装饰框应投影为图例，得到 {:?}", layout.items[1]);
    };
    assert_eq!(legend.name, "组内图例");
    assert_eq!(
        legend.map_frame_index,
        Some(0),
        "组内 IMapFrame 回引 → 根地图框 31007 → IMap 键 29 → 数据框 0"
    );
    assert_eq!(legend.title.as_deref(), Some("组内图例标题"));
    assert_eq!(
        (legend.x, legend.y, legend.width, legend.height),
        (23.0, 10.0, 5.0, 9.0)
    );

    let LayoutItem::Text(text) = &layout.items[2] else {
        panic!("MapTitle 应投影为文本，得到 {:?}", layout.items[2]);
    };
    assert_eq!(text.name, "测试地图标题");
    assert_eq!(text.text, "测试地图标题", "共同前缀的名称字段就是标题文本");
    assert_eq!(
        (text.x, text.y, text.width, text.height),
        (20.0, 18.0, 7.0, 1.5)
    );
    assert_eq!(text.font, None);
    assert_eq!(text.color, None);

    let LayoutItem::ScaleBar(numeric) = &layout.items[3] else {
        panic!(
            "Absolute ScaleText 应投影为比例尺，得到 {:?}",
            layout.items[3]
        );
    };
    assert_eq!(numeric.name, "比例文本");
    assert_eq!(numeric.style, ScaleBarStyle::Numeric);
    assert_eq!(
        numeric.map_frame_index,
        Some(0),
        "IMapFrame 回引 → 根地图框 → 数据框 0"
    );
    assert_eq!(
        (numeric.x, numeric.y, numeric.width, numeric.height),
        (2.0, 1.0, 5.0, 1.0)
    );
    assert_eq!(numeric.divisions, None);
    assert_eq!(numeric.units, None);
    assert_eq!(numeric.unit_label, None);
    assert_eq!(numeric.division, None);

    let LayoutItem::Text(relative_text) = &layout.items[4] else {
        panic!(
            "Relative ScaleText 应投影为动态文本，得到 {:?}",
            layout.items[4]
        );
    };
    assert!(relative_text.dynamic_scale.is_some());
    let LayoutItem::ScaleBar(line) = &layout.items[5] else {
        panic!("ScaleLine 应投影为比例尺，得到 {:?}", layout.items[5]);
    };
    assert_eq!(line.name, "比例线");
    assert_eq!(
        line.style,
        ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Up, 1, 0))
    );
    assert_eq!(line.map_frame_index, Some(0));
    assert_eq!(
        (line.x, line.y, line.width, line.height),
        (14.0, 1.0, 5.0, 1.0)
    );
    assert_eq!(line.divisions, Some(3));
    assert_eq!(line.units.as_deref(), Some("esriMeters"));
    assert_eq!(line.unit_label.as_deref(), Some("米"));
    assert_eq!(line.division, Some(500.0));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("布局元素键 31026")
                && diagnostic.contains("零点左侧 1 段")),
        "{:?}",
        report.diagnostics
    );

    // Absolute 附带未写出字段的说明；Relative 已投影为动态文本。
    let notes: Vec<&str> = report
        .diagnostics
        .iter()
        .map(String::as_str)
        .filter(|diagnostic| diagnostic.contains("布局元素键 3102"))
        .collect();
    assert!(
        notes
            .iter()
            .any(|note| note.contains("ScaleText 为 Absolute 样式") && note.contains("Separator")),
        "{notes:?}"
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("文本 2，图例 1，比例尺 2")),
        "{:?}",
        report.diagnostics
    );
}

fn text_item() -> TextItem {
    TextItem {
        name: "测试地图标题".into(),
        text: "测试地图标题".into(),
        x: 20.0,
        y: 18.0,
        width: 7.0,
        height: 1.5,
        font: None,
        color: None,
        dynamic_scale: None,
    }
}

fn numeric_scalebar_item() -> ScaleBarItem {
    ScaleBarItem {
        name: "比例文本".into(),
        x: 2.0,
        y: 1.0,
        width: 5.0,
        height: 1.0,
        map_frame_index: Some(0),
        style: ScaleBarStyle::Numeric,
        divisions: None,
        units: None,
        resolved_map_units: None,
        unit_label: None,
        division: None,
        labels: None,
    }
}

/// 单层 SimpleLineSymbol 模型符号（实线，`style` 0）。
fn line_symbol(r: u8, g: u8, b: u8, width: f64) -> Symbol {
    Symbol {
        layers: vec![SymbolLayer::Line(LineSymbol {
            style: 0,
            color: Color::Rgb {
                r,
                g,
                b,
                alpha: 255,
            },
            width,
        })],
    }
}

/// Divisions 4、零点前 2、细分 3、居中刻度（高度 5/2 磅），线符号为红/蓝/洋红。
fn line_scalebar_item() -> ScaleBarItem {
    ScaleBarItem {
        name: "比例线".into(),
        x: 14.0,
        y: 1.0,
        width: 5.0,
        height: 1.0,
        map_frame_index: Some(0),
        style: ScaleBarStyle::LineTicks(ScaleLineTicks {
            stepped: false,
            stepped_subdivisions: None,
            stepped_mark_frequency: None,
            position: ScaleTickPosition::Middle,
            divisions_before_zero: Some(2),
            subdivisions: Some(3),
            division_mark_height: Some(5.0),
            subdivision_mark_height: Some(2.0),
            bar_height: None,
            line_symbol: Some(line_symbol(255, 0, 0, 0.4)),
            division_mark_symbol: Some(line_symbol(0, 0, 255, 0.4)),
            subdivision_mark_symbol: Some(line_symbol(255, 0, 255, 0.4)),
        }),
        divisions: Some(4),
        units: Some("esriMeters".into()),
        resolved_map_units: None,
        unit_label: Some("米".into()),
        division: Some(500.0),
        labels: None,
    }
}

/// 线刻度细节写出：段数拆分、细分数、刻度高度（pt→mm）与三个线符号子元素。
#[test]
fn line_ticks_write_segments_heights_and_symbols() {
    let mut item = line_scalebar_item();
    item.divisions = Some(5);
    item.style = ScaleBarStyle::LineTicks(ScaleLineTicks {
        stepped: true,
        stepped_subdivisions: Some(4),
        stepped_mark_frequency: None,
        position: ScaleTickPosition::Down,
        divisions_before_zero: Some(2),
        subdivisions: Some(4),
        division_mark_height: Some(7.2),
        subdivision_mark_height: Some(3.6),
        bar_height: None,
        line_symbol: Some(line_symbol(10, 0, 0, 1.0)),
        division_mark_symbol: Some(line_symbol(0, 20, 0, 0.5)),
        subdivision_mark_symbol: Some(line_symbol(0, 0, 30, 0.25)),
    });
    let layout = layout(vec![
        LayoutItem::MapFrame(map_frame()),
        LayoutItem::ScaleBar(item),
    ]);
    let rendered = layout_xml_with_diagnostics(Some(&layout), Some(0), &[]).unwrap();
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let line = document
        .descendants()
        .find(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .unwrap();
    assert_eq!(line.attribute("style"), Some("Line Ticks Down"));
    assert_eq!(line.attribute("numSegments"), Some("3"));
    assert_eq!(line.attribute("numSegmentsLeft"), Some("2"));
    assert_eq!(line.attribute("numSubdivisions"), Some("4"));
    let height: f64 = line.attribute("height").unwrap().parse().unwrap();
    let sub_height: f64 = line
        .attribute("subdivisionsHeight")
        .unwrap()
        .parse()
        .unwrap();
    assert!((height - 7.2 * 25.4 / 72.0).abs() < 1e-6, "{height}");
    assert!(
        (sub_height - 3.6 * 25.4 / 72.0).abs() < 1e-6,
        "{sub_height}"
    );
    // 子元素顺序与 QGIS 4.4 writeXml 一致，各自只含一个线符号，颜色按源顺序。
    let children: Vec<_> = line.children().collect();
    let tags: Vec<_> = children
        .iter()
        .map(|child| child.tag_name().name())
        .collect();
    assert_eq!(
        tags,
        ["lineSymbol", "divisionLineSymbol", "subdivisionLineSymbol"]
    );
    for (child, color) in children
        .iter()
        .zip(["10,0,0,255", "0,20,0,255", "0,0,30,255"])
    {
        assert_eq!(child.children().count(), 1, "{color}");
        let colors: Vec<_> = child
            .descendants()
            .filter(|n| n.has_tag_name("Option") && n.attribute("name") == Some("line_color"))
            .filter_map(|n| n.attribute("value"))
            .collect();
        assert_eq!(colors, [color]);
    }
}

/// 期望的线刻度模型：高度 5/2 磅、三个线符号槽为空。
fn ticks_struct(
    position: ScaleTickPosition,
    before_zero: u16,
    subdivisions: u16,
) -> ScaleLineTicks {
    ScaleLineTicks {
        stepped: false,
        stepped_subdivisions: None,
        stepped_mark_frequency: None,
        position,
        divisions_before_zero: Some(before_zero),
        subdivisions: Some(subdivisions),
        division_mark_height: Some(5.0),
        subdivision_mark_height: Some(2.0),
        bar_height: None,
        line_symbol: None,
        division_mark_symbol: None,
        subdivision_mark_symbol: None,
    }
}

/// 合成 `/PageLayout`：1 个回引根 Map 的地图框 + 每条比例尺线一个装饰框。
/// 第 i 条线的装饰框键为 `32_000 + i × 2000`，装饰物体键 `+1`，符号键
/// `+500..+502`（颜色 `+1500..+1502`），互不相撞。
fn scale_line_page(options: &[ScaleLineOptions]) -> Vec<u8> {
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(9_u16.to_le_bytes());
    page.extend([0; 4]);
    page.extend(((options.len() + 1) as u32).to_le_bytes());
    push_element(&mut page, &map_frame_element(MAP_FRAME_KEY, ROOT_MAP_KEY));
    for (index, options) in options.iter().enumerate() {
        let base = 32_000 + index as u32 * 2000;
        let mut surround = entry(options.class_id(), base + 1);
        surround.extend(scale_line_body(ROOT_MAP_KEY, base + 500, options));
        let y = 1.0 + index as f64 * 2.0;
        let frame = surround_element(base, &surround, &null_slot(), [14.0, y, 19.0, y + 1.0]);
        push_element(&mut page, &frame);
    }
    page
}

/// 投影合成比例尺线：断言每个体都完整消费，返回比例尺项与全部诊断。
fn project_scale_lines(options: &[ScaleLineOptions]) -> (Vec<ScaleBarItem>, Vec<String>) {
    let report = mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1(
        &sample_maps(),
        Some(&scale_line_page(options)),
    )
    .expect("解析样本 /Maps 与合成 /PageLayout");
    let parsed = report.page_layout.expect("页面布局应解析");
    assert_eq!(
        parsed.surround_frames.len(),
        options.len(),
        "stop={:?} diagnostics={:?}",
        parsed.stop,
        report.diagnostics
    );
    for frame in &parsed.surround_frames {
        assert!(
            matches!(
                frame.surround_body.as_ref(),
                Some(MapSurroundElement10_1::ScaleLine(body)) if body.stop.is_none()
            ),
            "ScaleLine 体应完整消费：{:?}",
            frame.surround_body
        );
    }
    let layout = report
        .map
        .layout
        .as_ref()
        .unwrap_or_else(|| panic!("布局应投影：{:?}", report.diagnostics));
    let items = layout
        .items
        .iter()
        .filter_map(|item| match item {
            LayoutItem::ScaleBar(bar) => Some(bar.clone()),
            _ => None,
        })
        .collect();
    (items, report.diagnostics)
}

/// 投影：DivisionsBeforeZero、Subdivisions 与 IScaleMarks 标量经真实读取器
/// 进入 `ScaleLineTicks`，裁决依据 10.1 putter 与刻度绘制（Map.dll
/// `0x7944fa80`、`0x79454730`、`0x79454540`）；每行核对该元素键的说明。
#[test]
fn scale_line_tick_details_project() {
    struct Row {
        options: ScaleLineOptions,
        style: ScaleBarStyle,
        divisions: Option<u32>,
        /// 该元素键的说明必须包含的片段；为空表示不应有任何说明。
        contains: &'static [&'static str],
        /// 不应出现的片段。
        absent: &'static [&'static str],
    }
    let rows = [
        // 基线：MarkPosition 0 → Up；零点前 1 段；MF 5 且 Subdivisions 0 不细分。
        Row {
            options: ScaleLineOptions::default(),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Up, 1, 0)),
            divisions: Some(3),
            contains: &[
                "零点左侧 1 段：QGIS 画成半段宽且不细分",
                "MarkPosition 0 按页面 +y 向上的约定映射为 QGIS Line Ticks Up",
            ],
            absent: &["MarkFrequency"],
        },
        // 零点前 0 段、细分 2、MF 6、居中：QGIS 与 10.1 在此完全一致，无说明。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.subdivisions = 2;
                o.mark_position = 2;
                o.mark_frequency = 6;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 2)),
            divisions: Some(3),
            contains: &[],
            absent: &[],
        },
        // DivisionsBeforeZero 为负：按 putter 钳为 0；零点已无左段，MF 6 不再说明。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0xffff;
                o.subdivisions = 2;
                o.mark_position = 1;
                o.mark_frequency = 6;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Down, 0, 2)),
            divisions: Some(3),
            contains: &[
                "DivisionsBeforeZero 源值 -1 为负，按 10.1 put_DivisionsBeforeZero\
                 （Map.dll 0x7944fa80）钳为 0",
                "MarkPosition 1 按页面 +y 向上的约定映射为 QGIS Line Ticks Down",
            ],
            absent: &["零点左侧", "MarkFrequency"],
        },
        // DivisionsBeforeZero 大于 Divisions；MF 3（Divisions）只画分划刻度。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 5;
                o.mark_position = 4;
                o.mark_frequency = 3;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Down, 5, 0)),
            divisions: Some(3),
            contains: &[
                "DivisionsBeforeZero 5 大于 Divisions 3，零点右侧没有段，QGIS numSegments 饱和为 0",
                "MarkPosition 4 按页面 +y 向上的约定映射为 QGIS Line Ticks Down",
            ],
            absent: &["MarkFrequency", "零点左侧 5 段"],
        },
        // MarkFrequency 0（None）：10.1 不画任何刻度；MarkPosition 3 同 0 向上。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.mark_frequency = 0;
                o.mark_position = 3;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Up, 1, 0)),
            divisions: Some(3),
            contains: &[
                "IScaleMarks.MarkFrequency 为 0（None），10.1 不画任何刻度",
                "MarkPosition 3 按页面 +y 向上的约定映射为 QGIS Line Ticks Up",
            ],
            absent: &[],
        },
        // MarkFrequency 1 / 2：只画起点、零点与终点。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.mark_frequency = 1;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 0)),
            divisions: Some(3),
            contains: &["MarkFrequency 1（One / MajorDivisions）在 10.1 只画起点、零点与终点刻度"],
            absent: &[],
        },
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.mark_frequency = 2;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 0)),
            divisions: Some(3),
            contains: &["MarkFrequency 2（One / MajorDivisions）在 10.1 只画起点、零点与终点刻度"],
            absent: &[],
        },
        // MarkFrequency 4：10.1 只在首段中点画一条；QGIS 每段一条（numSubdivisions 2）。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.mark_frequency = 4;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 2)),
            divisions: Some(3),
            contains: &[
                "MarkFrequency 4（DivisionsAndFirstMidpoint）在 10.1 只在首段中点画一条细分刻度；\
                 QGIS 零点右侧每段的中点各画一条",
            ],
            absent: &[],
        },
        // MarkFrequency 6 且细分 ≥ 2：10.1 也细分零点左侧各段，QGIS 不细分左段。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.subdivisions = 2;
                o.mark_position = 2;
                o.mark_frequency = 6;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 1, 2)),
            divisions: Some(3),
            contains: &[
                "MarkFrequency 6（DivisionsAndSubdivisions）在 10.1 对零点左侧各段也细分；\
                 QGIS 不细分左段",
                "零点左侧 1 段：QGIS 画成半段宽且不细分",
            ],
            absent: &[],
        },
        // MarkFrequency 9：不在 10.1 枚举中，只画分划刻度。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.subdivisions = 2;
                o.mark_frequency = 9;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 0)),
            divisions: Some(3),
            contains: &["MarkFrequency 9 不在 10.1 esriScaleBarMarkFrequency 枚举中"],
            absent: &[],
        },
        // Subdivisions 1：MF 5 不足 2 不细分，也不产生 MarkFrequency 说明。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.subdivisions = 1;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 0)),
            divisions: Some(3),
            contains: &[],
            absent: &["MarkFrequency"],
        },
        // Subdivisions 为负（0xFFFF）：10.1 按有符号 short 比较，同 0。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.subdivisions = 0xffff;
                o.mark_frequency = 6;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 0)),
            divisions: Some(3),
            contains: &[],
            absent: &["MarkFrequency"],
        },
        // MarkPosition 7：不在 10.1 枚举中，按 Middle 写出且无方向说明。
        Row {
            options: ScaleLineOptions::default().with(|o| o.mark_position = 7),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 1, 0)),
            divisions: Some(3),
            contains: &["IScaleMarks.MarkPosition 值 7 不在 10.1 枚举中，按 Middle 写出"],
            absent: &["按页面 +y 向上"],
        },
        // Divisions 为负（0xFFFF）：投影保留原值，写出层再按 0 段处理。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.divisions = 0xffff;
                o.before_zero = 0;
                o.mark_position = 2;
            }),
            style: ScaleBarStyle::LineTicks(ticks_struct(ScaleTickPosition::Middle, 0, 0)),
            divisions: Some(0xffff),
            contains: &[],
            absent: &[],
        },
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.stepped = true;
                o.before_zero = 0;
                o.mark_position = 2;
            }),
            style: ScaleBarStyle::LineTicks(ScaleLineTicks {
                stepped: true,
                stepped_subdivisions: Some(0),
                stepped_mark_frequency: Some(5),
                bar_height: Some(7.0),
                ..ticks_struct(ScaleTickPosition::Middle, 0, 0)
            }),
            divisions: Some(3),
            contains: &[],
            absent: &[],
        },
        // 三个线符号槽按流序（横线、分划刻度、细分刻度）进入模型；颜色
        // packed 0x00BBGGRR 依次为红、蓝、洋红。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.symbols = [Some(0x0000_00ff), Some(0x00ff_0000), Some(0x00ff_00ff)];
            }),
            style: ScaleBarStyle::LineTicks(ScaleLineTicks {
                line_symbol: Some(line_symbol(255, 0, 0, 0.4)),
                division_mark_symbol: Some(line_symbol(0, 0, 255, 0.4)),
                subdivision_mark_symbol: Some(line_symbol(255, 0, 255, 0.4)),
                ..ticks_struct(ScaleTickPosition::Middle, 0, 0)
            }),
            divisions: Some(3),
            contains: &[],
            absent: &[],
        },
        // 刻度高度为负 / NaN：没有可比的页面含义，不写出并说明。
        Row {
            options: ScaleLineOptions::default().with(|o| {
                o.before_zero = 0;
                o.mark_position = 2;
                o.heights = [-1.0, f64::NAN];
            }),
            style: ScaleBarStyle::LineTicks(ScaleLineTicks {
                division_mark_height: None,
                subdivision_mark_height: None,
                ..ticks_struct(ScaleTickPosition::Middle, 0, 0)
            }),
            divisions: Some(3),
            contains: &[
                "IScaleMarks.DivisionMarkHeight 源值 -1 不是有限非负数，未写出",
                "IScaleMarks.SubdivisionMarkHeight 源值 NaN 不是有限非负数，未写出",
            ],
            absent: &[],
        },
    ];
    let options: Vec<_> = rows.iter().map(|row| row.options.clone()).collect();
    let (items, diagnostics) = project_scale_lines(&options);
    assert_eq!(items.len(), rows.len());
    for (index, (item, row)) in items.iter().zip(&rows).enumerate() {
        let key = 32_000 + index as u32 * 2000;
        assert_eq!(item.name, "比例线", "第 {index} 行键 {key}");
        assert_eq!(item.style, row.style, "第 {index} 行键 {key}");
        assert_eq!(item.divisions, row.divisions, "第 {index} 行键 {key}");
        assert_eq!(item.map_frame_index, Some(0), "第 {index} 行键 {key}");
        assert_eq!(
            item.units.as_deref(),
            Some("esriMeters"),
            "第 {index} 行键 {key}"
        );
        assert_eq!(
            item.unit_label.as_deref(),
            Some("米"),
            "第 {index} 行键 {key}"
        );
        assert_eq!(item.division, Some(500.0), "第 {index} 行键 {key}");
        assert_eq!(
            (item.x, item.y, item.width, item.height),
            (14.0, 1.0 + index as f64 * 2.0, 5.0, 1.0),
            "第 {index} 行键 {key}"
        );
        let notes: Vec<&str> = diagnostics
            .iter()
            .map(String::as_str)
            .filter(|diagnostic| diagnostic.contains(&format!("布局元素键 {key} ")))
            .collect();
        for fragment in row.contains {
            assert!(
                notes.iter().any(|note| note.contains(fragment)),
                "第 {index} 行键 {key} 缺少说明「{fragment}」：{notes:?}"
            );
        }
        for fragment in row.absent {
            assert!(
                notes.iter().all(|note| !note.contains(fragment)),
                "第 {index} 行键 {key} 不应出现「{fragment}」：{notes:?}"
            );
        }
        if row.contains.is_empty() {
            assert!(
                notes.is_empty(),
                "第 {index} 行键 {key} 不应有说明：{notes:?}"
            );
        }
    }
}

/// 写出边界：Divisions 为负时按 0 段写出并说明；DivisionsBeforeZero 大于
/// Divisions 时零点右侧为 0 段；没有细分数、刻度高度与符号时不写对应属性
/// 与子元素，保持自闭合。
#[test]
fn scale_line_segment_edges_write_qgis_xml() {
    let bare = ScaleLineTicks {
        subdivisions: None,
        division_mark_height: None,
        subdivision_mark_height: None,
        ..ticks_struct(ScaleTickPosition::Middle, 0, 0)
    };
    let with_ticks = |ticks: ScaleLineTicks, divisions: Option<u32>| ScaleBarItem {
        style: ScaleBarStyle::LineTicks(ticks),
        divisions,
        ..line_scalebar_item()
    };
    let layout = layout(vec![
        LayoutItem::MapFrame(map_frame()),
        LayoutItem::ScaleBar(with_ticks(bare.clone(), Some(0x8000))),
        LayoutItem::ScaleBar(with_ticks(
            ScaleLineTicks {
                divisions_before_zero: Some(5),
                ..bare.clone()
            },
            Some(3),
        )),
    ]);
    let rendered = layout_xml_with_diagnostics(Some(&layout), Some(0), &[]).unwrap();
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let scalebars: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .collect();
    assert_eq!(scalebars.len(), 2);
    for (bar, (segments, left)) in scalebars.iter().zip([("0", "0"), ("0", "3")]) {
        assert_eq!(bar.attribute("numSegments"), Some(segments));
        assert_eq!(bar.attribute("numSegmentsLeft"), Some(left));
        for attribute in ["numSubdivisions", "height", "subdivisionsHeight"] {
            assert!(bar.attribute(attribute).is_none(), "不应写 {attribute}");
        }
        assert!(bar.children().next().is_none(), "没有线符号时应保持自闭合");
    }
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("比例尺 1 的 Divisions 源值 -32768 为负")),
        "{:?}",
        rendered.diagnostics
    );
    assert!(
        !rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.contains("比例尺 2 的 Divisions")),
        "{:?}",
        rendered.diagnostics
    );
}

/// 写出：`style` 按源类别写 `Numeric` / `Line Ticks Middle`；Numeric 不写
/// 单位与分划属性；线刻度比例尺写单位、分划数与单位标签；MapTitle 写为
/// `labelText`。
#[test]
fn scale_bar_styles_and_title_write_qgis_xml() {
    let layout = layout(vec![
        LayoutItem::MapFrame(map_frame()),
        LayoutItem::Text(text_item()),
        LayoutItem::ScaleBar(numeric_scalebar_item()),
        LayoutItem::ScaleBar(line_scalebar_item()),
    ]);
    let rendered = layout_xml_with_diagnostics(Some(&layout), Some(0), &[]).unwrap();
    let document = Document::parse(rendered.xml.as_ref().unwrap()).unwrap();
    let scalebars: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65646"))
        .collect();
    assert_eq!(scalebars.len(), 2);
    let numeric = scalebars[0];
    assert_eq!(numeric.attribute("style"), Some("Numeric"));
    assert_eq!(
        numeric.attribute("mapUuid"),
        Some("{5d2a7b1c-0000-4000-8000-000000000000}")
    );
    for attribute in [
        "unitType",
        "numSegments",
        "unitLabelString",
        "segmentSizeMode",
    ] {
        assert!(
            numeric.attribute(attribute).is_none(),
            "Numeric 比例尺不应写 {attribute}"
        );
    }
    let line = scalebars[1];
    assert_eq!(line.attribute("style"), Some("Line Ticks Middle"));
    assert_eq!(
        line.attribute("mapUuid"),
        Some("{5d2a7b1c-0000-4000-8000-000000000000}")
    );
    assert_eq!(line.attribute("unitType"), Some("meters"));
    // Divisions 4 是总段数：零点前 2 段 → 左 2、右 2；细分 3；5 pt / 2 pt
    // 刻度高度写为 1.763889 / 0.705556 mm；三个线符号按序各占一个子元素。
    assert_eq!(line.attribute("numSegments"), Some("2"));
    assert_eq!(line.attribute("numSegmentsLeft"), Some("2"));
    assert_eq!(line.attribute("numSubdivisions"), Some("3"));
    assert_eq!(line.attribute("height"), Some("1.763889"));
    assert_eq!(line.attribute("subdivisionsHeight"), Some("0.705556"));
    assert_eq!(line.attribute("unitLabelString"), Some("米"));
    let tags: Vec<_> = line
        .children()
        .map(|child| child.tag_name().name())
        .collect();
    assert_eq!(
        tags,
        ["lineSymbol", "divisionLineSymbol", "subdivisionLineSymbol"]
    );
    // 10.1 Map.dll 0x7944bea0 证明 Division 以 Units 保存，写出固定分划。
    assert_eq!(line.attribute("segmentSizeMode"), Some("0"));
    assert_eq!(line.attribute("numUnitsPerSegment"), Some("500"));
    assert_eq!(line.attribute("numMapUnitsPerScaleBarUnit"), Some("1"));
    let has_div_note = |d: &String| d.contains("比例尺 3") && d.contains("分划");
    assert!(!rendered.diagnostics.iter().any(has_div_note));

    let labels: Vec<_> = document
        .descendants()
        .filter(|node| node.has_tag_name("LayoutItem") && node.attribute("type") == Some("65641"))
        .collect();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].attribute("labelText"), Some("测试地图标题"));
    assert!(
        rendered
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.starts_with("layout-text-font-unavailable: 文本项 1")),
        "{:?}",
        rendered.diagnostics
    );
}

/// 经 `to_qgs` 写出完整工程：文本与两种样式的比例尺进入 `<Layouts>`，诊断码
/// 经登记表保留。
#[test]
fn project_write_includes_title_and_scale_items() {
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
            LayoutItem::Text(text_item()),
            LayoutItem::ScaleBar(numeric_scalebar_item()),
            LayoutItem::ScaleBar(line_scalebar_item()),
        ])),
        unknown_fields: vec![],
    };
    let rendered = to_qgs(
        &map,
        &mxd2qgz::output::qgis::WriteOptions::new("/tmp/source"),
        "/tmp/output",
    )
    .unwrap();
    for expected in [
        "style=\"Numeric\"",
        "style=\"Line Ticks Middle\"",
        "labelText=\"测试地图标题\"",
    ] {
        assert!(rendered.xml.contains(expected), "缺少 {expected}");
    }
    let codes: Vec<_> = rendered
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code)
        .collect();
    assert!(!codes.contains(&"layout-surround-partial"), "{codes:?}");
    assert!(codes.contains(&"layout-text-font-unavailable"), "{codes:?}");
    assert!(
        !codes.contains(&"style-diagnostic"),
        "布局诊断码应全部登记：{codes:?}"
    );
}

/// QGIS API 实测：写出的 MapTitle 文本与 Numeric / Line Ticks Middle 比例尺能被
/// `QgsProject.read()` 读回，样式字符串、绑定、分划数、单位、单位标签与文本
/// 一致，并且三者在渲染页上有像素。运行 `cargo test --test output qgis_api --
/// --ignored --nocapture`。
#[test]
#[ignore = "需要 /usr/bin/python3 的 QGIS API；运行 cargo test --test output qgis_api -- --ignored --nocapture"]
fn qgis_api_reads_back_title_and_scale_items() {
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
            LayoutItem::Text(text_item()),
            LayoutItem::ScaleBar(numeric_scalebar_item()),
            LayoutItem::ScaleBar(line_scalebar_item()),
        ])),
        unknown_fields: vec![],
    };
    mxd2qgz::output::qgis::write_project(
        &map,
        &temp.path().join("scale_title.qgs"),
        &mxd2qgz::output::qgis::WriteOptions::new(fixtures.to_str().unwrap()),
    )
    .unwrap();
    let script = temp.path().join("verify_layout_scale_title.py");
    std::fs::write(
        &script,
        include_str!("../fixtures/qgis/verify_layout_scale_title.py"),
    )
    .unwrap();
    let result = std::process::Command::new("/usr/bin/python3")
        .arg(&script)
        .arg(temp.path().join("scale_title.qgs"))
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
