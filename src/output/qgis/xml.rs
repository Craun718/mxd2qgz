//! XML 文本工具：转义、范围与原始属性片段、WKT 根节点 EPSG 授权提取、
//! 图层树勾选状态。不含任何模型语义。

use super::invalid;
use crate::model::{CoordinateSystem, Extent};
use std::fmt::Write as _;
use std::io;

/// 从 ESRI WKT 根节点提取 `AUTHORITY["EPSG",<code>]`。
///
/// 只接受深度 1（根节点的直接子节点）的 EPSG 授权，忽略 GEOGCS、SPHEROID 等
/// 嵌套节点中的同名授权。WKT 语法按括号深度扫描，字符串内的括号不计数。
pub(super) fn wkt_root_epsg(wkt: &str) -> Option<u32> {
    let bytes = wkt.as_bytes();
    let mut depth: usize = 0;
    let mut in_string = false;
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => in_string = !in_string,
            b'[' if !in_string => depth += 1,
            b']' if !in_string => depth = depth.saturating_sub(1),
            b'A' if !in_string && depth == 1 => {
                let rest = &wkt[index..];
                if rest.starts_with("AUTHORITY") {
                    let mut cursor = index + "AUTHORITY".len();
                    while bytes.get(cursor).is_some_and(|b| b.is_ascii_whitespace()) {
                        cursor += 1;
                    }
                    if bytes.get(cursor) == Some(&b'[') {
                        let start = cursor + 1;
                        let mut end = start;
                        let mut inner_depth = 0usize;
                        while end < bytes.len() {
                            match bytes[end] {
                                b'[' => inner_depth += 1,
                                b']' => {
                                    if inner_depth == 0 {
                                        break;
                                    }
                                    inner_depth -= 1;
                                }
                                _ => {}
                            }
                            end += 1;
                        }
                        let args = &wkt[start..end];
                        let mut parts = args.split(',');
                        let key = parts.next()?.trim().trim_matches('"');
                        if key.eq_ignore_ascii_case("EPSG") {
                            let code =
                                parts.next()?.trim().trim_matches('"').parse::<u32>().ok()?;
                            return Some(code);
                        }
                    }
                }
                index += 1;
                continue;
            }
            _ => {}
        }
        index += 1;
    }
    None
}

/// 同时用于文本和属性，拒绝 XML 1.0 不允许的控制字符；属性空白不被规范化。
pub(super) fn xml(value: &str) -> io::Result<String> {
    let mut result = String::new();
    for c in value.chars() {
        match c {
            '&' => result.push_str("&amp;"),
            '<' => result.push_str("&lt;"),
            '>' => result.push_str("&gt;"),
            '"' => result.push_str("&quot;"),
            '\'' => result.push_str("&apos;"),
            '\n' => result.push_str("&#10;"),
            '\r' => result.push_str("&#13;"),
            '\t' => result.push_str("&#9;"),
            c if ('\u{20}'..='\u{d7ff}').contains(&c)
                || ('\u{e000}'..='\u{fffd}').contains(&c)
                || c >= '\u{10000}' =>
            {
                result.push(c)
            }
            _ => return Err(invalid("字符串含 XML 1.0 不允许的字符")),
        }
    }
    Ok(result)
}

pub(super) fn checked(visible: bool) -> &'static str {
    if visible {
        "Qt::Checked"
    } else {
        "Qt::Unchecked"
    }
}

pub(super) fn write_extent(out: &mut String, e: Extent) {
    write!(
        out,
        "<extent><xmin>{}</xmin><ymin>{}</ymin><xmax>{}</xmax><ymax>{}</ymax></extent>",
        e.xmin, e.ymin, e.xmax, e.ymax
    )
    .unwrap();
}

pub(super) fn original_properties(
    crs: Option<&CoordinateSystem>,
    extent: Option<Extent>,
) -> io::Result<String> {
    let mut out = String::new();
    if let Some(crs) = crs {
        write!(
            out,
            "<Option name=\"mxd2qgz/sourceCrs\" type=\"QString\" value=\"{}\"/>",
            xml(&crs.definition)?
        )
        .unwrap();
    }
    if let Some(e) = extent {
        write!(
            out,
            "<Option name=\"mxd2qgz/sourceExtent\" type=\"QString\" value=\"{},{},{},{}\"/>",
            e.xmin, e.ymin, e.xmax, e.ymax
        )
        .unwrap();
    }
    Ok(out)
}
