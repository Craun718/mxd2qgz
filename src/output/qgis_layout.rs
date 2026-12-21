//! 中间模型 [`Layout`] 到 QGIS 工程 `<Layouts>` 段。
//!
//! 结构与属性名以 QGIS 4.4.0-Auckland 的 `QgsPrintLayout::writeXml()` 实测
//! 输出为准，并用 `QgsProject.read()` 读回核对（探测脚本
//! `temp/probe_layout.py`、`temp/probe_minimal_layout.py`，未提交）：
//!
//! - `<Layouts>` 是 `<qgis>` 的子元素，位于 `<properties>` 之后；
//! - 布局元素 `<Layout name="..." printResolution="300" units="mm">`，内部
//!   先 `<PageCollection>`（页面项 `type="65638"`），再逐个 `<LayoutItem>`；
//! - 地图项 `type="65639"`，位置/大小为 `position="x,y,mm"`、
//!   `size="w,h,mm"`，范围写 `<Extent xmax xmin ymax ymin/>`，
//!   `keepLayerSet="false"` + `<LayerSet/>` 表示跟随工程图层树；
//! - 文本项 `type="65641"`，`labelText` 为文本，字体与颜色写在
//!   `<text-style>`（`fontFamily`、`fontSize`、`fontSizeUnit="Point"`、
//!   `fontWeight`、`fontItalic`、`fontUnderline`、`fontStrikeout`、
//!   `textColor="r,g,b,a"`）。文本项不裁剪文字，点锚点文本可写 0×0 尺寸。
//!
//! 坐标换算：源页面单位按厘米解释（见 [`crate::model::PageUnit`]），QGIS
//! 布局固定毫米，因此乘以 10；源坐标按左下原点、Y 向上换算为 QGIS 的左上
//! 原点：`y_qgis = page_height - (y + height)`。这两项都是样本与
//! ArcObjects 公开约定支持的推断，写出时各附一条诊断。

use crate::model::{Color, Layout, LayoutItem, MapFrameItem, PageUnit, TextItem};
use std::fmt::Write as _;

/// 布局 XML 与诊断；`xml` 为 `None` 表示模型没有可写出的布局。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutXml {
    pub xml: Option<String>,
    pub diagnostics: Vec<String>,
}

/// 生成 `<Layouts>...</Layouts>` 段。
///
/// `selected_frame` 是主画布数据框序号；地图框指向它时跟随工程图层树，
/// 指向其他框时写出空图层集（工程中没有该框的图层）并诊断。
pub fn layout_xml_with_diagnostics(
    layout: Option<&Layout>,
    selected_frame: Option<usize>,
) -> Result<LayoutXml, String> {
    let Some(layout) = layout else {
        return Ok(LayoutXml {
            xml: None,
            diagnostics: Vec::new(),
        });
    };
    let mut diagnostics = Vec::new();
    let mut xml = String::new();
    let name = layout.name.as_deref().unwrap_or("Layout");
    write!(
        xml,
        "<Layouts><Layout name=\"{}\" printResolution=\"300\" units=\"mm\">",
        escape(name)?
    )
    .unwrap();
    let page_height = match layout.page {
        Some(page) if matches!(page.unit, PageUnit::Centimeters) => {
            write!(
                xml,
                "<PageCollection><LayoutItem type=\"65638\" position=\"0,0,mm\" size=\"{},{},mm\" visibility=\"1\"/></PageCollection>",
                millimetres(page.width),
                millimetres(page.height)
            )
            .unwrap();
            diagnostics.push(
                "layout-page-unit-assumed: 页面与元素几何按源页面单位厘米换算为 QGIS 毫米；\
                 厘米解释来自参考样本（A4 横向 29.7×21.0），原生 IPage::Units 持久化字段未定位"
                    .to_owned(),
            );
            Some(page.height)
        }
        Some(_) => None,
        None => {
            diagnostics.push(
                "layout-page-unavailable: 源页面尺寸未读到，未写出页面项，QGIS 采用默认页面；\
                 元素纵向位置无法换算，按源坐标原样写出"
                    .to_owned(),
            );
            None
        }
    };
    let mut skipped = 0usize;
    for (index, item) in layout.items.iter().enumerate() {
        match item {
            LayoutItem::MapFrame(frame) => {
                write_map_frame(
                    &mut xml,
                    &mut diagnostics,
                    frame,
                    index,
                    selected_frame,
                    page_height,
                )
                .map_err(|reason| format!("layout-xml-invalid-char: {reason}"))?;
            }
            LayoutItem::Text(text) => {
                match write_text(&mut xml, &mut diagnostics, text, index, page_height) {
                    Ok(true) => {}
                    Ok(false) => skipped += 1,
                    Err(reason) => return Err(format!("layout-xml-invalid-char: {reason}")),
                }
            }
        }
    }
    xml.push_str("</Layout></Layouts>");
    if page_height.is_some() {
        diagnostics.push(
            "layout-page-origin-assumed: 源页面坐标按左下原点、Y 向上换算为 QGIS 左上原点；\
             该方向未由 10.1 原生取证确认，依据为参考样本标题位于 y≈20.5/21、\
             比例与坐标说明位于 y≈1.9 的版面布局"
                .to_owned(),
        );
    }
    if skipped != 0 {
        diagnostics.push(format!(
            "layout-item-skipped: {skipped} 个布局项无效，未写出"
        ));
    }
    Ok(LayoutXml {
        xml: Some(xml),
        diagnostics,
    })
}

fn write_map_frame(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    frame: &MapFrameItem,
    index: usize,
    selected_frame: Option<usize>,
    page_height: Option<f64>,
) -> Result<(), String> {
    let Some((x, y, width, height)) =
        positioned(frame.x, frame.y, frame.width, frame.height, page_height)
    else {
        diagnostics.push(format!(
            "layout-item-skipped: 地图框 {index} 的位置或大小不是有限数，未写出"
        ));
        return Ok(());
    };
    if width == "0" || height == "0" {
        diagnostics.push(format!(
            "layout-item-skipped: 地图框 {index} 的宽或高为零，未写出"
        ));
        return Ok(());
    }
    let selected = frame.map_frame_index.is_some() && frame.map_frame_index == selected_frame;
    write!(
        xml,
        "<LayoutItem type=\"65639\" position=\"{x},{y},mm\" size=\"{width},{height},mm\" \
         visibility=\"1\" keepLayerSet=\"{}\" frame=\"true\">",
        if selected { "false" } else { "true" }
    )
    .unwrap();
    match frame.extent {
        Some(extent) if extent.xmin < extent.xmax && extent.ymin < extent.ymax => {
            write!(
                xml,
                "<Extent xmax=\"{}\" xmin=\"{}\" ymax=\"{}\" ymin=\"{}\"/>",
                number(extent.xmax),
                number(extent.xmin),
                number(extent.ymax),
                number(extent.ymin)
            )
            .unwrap();
            if frame.crs.is_none() {
                diagnostics.push(format!(
                    "layout-map-frame-crs-unavailable: 地图框 {index} 没有坐标系，范围写出后由 \
                     QGIS 按工程坐标系解释"
                ));
            }
        }
        _ => diagnostics.push(format!(
            "layout-map-frame-extent-unavailable: 地图框 {index} 没有可用范围，由 QGIS \
             使用工程默认视图"
        )),
    }
    xml.push_str("<LayerSet/></LayoutItem>");
    if frame.map_frame_index.is_none() {
        diagnostics.push(format!(
            "layout-map-frame-index-unavailable: 地图框 {index} 引用内嵌 Map，工程图层树中\
             没有对应数据框，地图项按空图层集写出"
        ));
    } else if !selected {
        diagnostics.push(format!(
            "layout-map-frame-not-selected: 地图框 {index} 指向的数据框不是主画布，工程中\
             没有它的图层，地图项按空图层集写出"
        ));
    }
    Ok(())
}

fn write_text(
    xml: &mut String,
    diagnostics: &mut Vec<String>,
    text: &TextItem,
    index: usize,
    page_height: Option<f64>,
) -> Result<bool, String> {
    if text.text.is_empty() {
        diagnostics.push(format!(
            "layout-item-skipped: 文本项 {index} 的文本为空，未写出"
        ));
        return Ok(false);
    }
    let Some((x, y, width, height)) =
        positioned(text.x, text.y, text.width, text.height, page_height)
    else {
        diagnostics.push(format!(
            "layout-item-skipped: 文本项 {index} 的位置不是有限数，未写出"
        ));
        return Ok(false);
    };
    write!(
        xml,
        "<LayoutItem type=\"65641\" position=\"{x},{y},mm\" size=\"{width},{height},mm\" \
         labelText=\"{}\" visibility=\"1\">",
        escape(&text.text)?
    )
    .unwrap();
    xml.push_str("<text-style");
    match &text.font {
        Some(font) => {
            match font.name.as_deref() {
                Some(name) if !name.is_empty() => {
                    write!(xml, " fontFamily=\"{}\"", escape(name)?).unwrap();
                }
                _ => diagnostics.push(format!(
                    "layout-text-font-name-unavailable: 文本项 {index} 的字体名不是合法 \
                     UTF-8（样本为 GBK 字节），未写 fontFamily"
                )),
            }
            write!(
                xml,
                " fontSize=\"{}\" fontSizeUnit=\"Point\" fontWeight=\"{}\" fontItalic=\"{}\" \
                 fontUnderline=\"{}\" fontStrikeout=\"{}\"",
                number(font.size_pt),
                font.weight,
                bool_attribute(font.style_bits & 1 != 0),
                bool_attribute(font.style_bits & 2 != 0),
                bool_attribute(font.style_bits & 4 != 0)
            )
            .unwrap();
        }
        None => diagnostics.push(format!(
            "layout-text-font-unavailable: 文本项 {index} 没有可映射的字体，未写字体属性"
        )),
    }
    match &text.color {
        Some(Color::Rgb { r, g, b, alpha }) => {
            write!(xml, " textColor=\"{r},{g},{b},{alpha}\"").unwrap();
        }
        Some(Color::Unsupported { description }) => diagnostics.push(format!(
            "layout-text-color-unavailable: 文本项 {index} 的颜色未换算（{description}），\
             未写 textColor"
        )),
        None => {}
    }
    xml.push_str("/></LayoutItem>");
    Ok(true)
}

/// 源页面单位 → 毫米，并把左下原点换成左上原点。
fn positioned(
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    page_height: Option<f64>,
) -> Option<(String, String, String, String)> {
    if ![x, y, width, height].iter().all(|value| value.is_finite()) || width < 0.0 || height < 0.0 {
        return None;
    }
    let top = page_height.map_or(y, |page_height| page_height - y - height);
    Some((
        millimetres(x),
        millimetres(top),
        millimetres(width),
        millimetres(height),
    ))
}

/// 厘米 → 毫米的数值文本。
fn millimetres(centimetres: f64) -> String {
    number(centimetres * 10.0)
}

/// 去掉尾随零的定点数值文本（最多 6 位小数）。
fn number(value: f64) -> String {
    let mut text = format!("{value:.6}");
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" {
        text = "0".to_owned();
    }
    text
}

fn bool_attribute(value: bool) -> &'static str {
    if value { "1" } else { "0" }
}

/// XML 1.0 属性值转义；拒绝不允许的控制字符。
fn escape(value: &str) -> Result<String, String> {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\t' => out.push_str("&#9;"),
            c if matches!(c, '\u{20}'..='\u{d7ff}' | '\u{e000}'..='\u{fffd}') => out.push(c),
            _ => return Err(format!("字符串含 XML 1.0 不允许的字符 U+{:04X}", c as u32)),
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_trim_trailing_zeroes() {
        assert_eq!(number(1.0), "1");
        assert_eq!(number(1.5), "1.5");
        assert_eq!(number(0.000_001), "0.000001");
        assert_eq!(number(-0.0), "0");
    }

    #[test]
    fn escape_rejects_control_characters() {
        assert_eq!(escape("a&b").unwrap(), "a&amp;b");
        assert!(escape("\u{1}").is_err());
    }
}
