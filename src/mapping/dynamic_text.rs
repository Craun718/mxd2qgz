//! 解析并替换 ArcMap 10.1 布局文本中的 `<dyn .../>` 动态文本标记与 `<BOL>` 格式标记。
//!
//! 依据 `DynamicText.dll` 10.1.0.3035（SHA-256 `a1c4a981…`，ImageBase `0x6f1a0000`）：
//! - 属性比较规范化 `0x6f1a12e0`：跳过全部 ASCII 空格 `' '`，随后 `CompareNoCase`
//!   不区分大小写比较。模板中出现的 `srProperty=" pcs"`、`srProperty= "centralMeridian"`
//!   均据此合法匹配。
//! - `spatialReference` 的 5 个别名（`0xf7d4..0xf824`）：`spatialreference`、`sr`、
//!   `spref`、`spatialref`、`prj`。
//! - `srProperty` 字符串表（`0x6f1b6a70..=0x6f1b6ac8`，静态初始化 `0x6f1aef40..0x6f1af0c6`）：
//!   `name`、`pcs`、`gcs`、`datum`、`projection`、`remarks`、`central meridian`、
//!   `latitude of origin`、`longitude of origin`、`latitude of center`、`longitude of center`、
//!   `latitude of 1st`、`longitude of 1st`、`latitude of 2nd`、`longitude of 2nd`、
//!   `false easting`、`false northing`、`central parallel`、`standard parallel 1`、
//!   `standard parallel 2`、`scale factor`、`azimuth`、`units`。
//! - `units="dms"` / `"ddm"` 与 `decimalPlaces`（默认 4，`0x6f1a77f8`）。
//! - `type="document"`：按 `FUN_6f1a1d10` 的属性分派，只求值 `/Metadata`
//!   已解析字段能静态确定的文档属性，实现见
//!   [`super::dynamic_text_document`]。
//!
//! 未支持的 `type` / `property` / `srProperty`、找不到数据框或缺少 WKT 参数时保留原标签
//! 并追加说明，不猜测未取证的值。

use super::layout_projection::{FrameLookup, LayoutNote};
use crate::storage::document_metadata::DocumentMetadata10_1;

/// 转换单个文本元素中的 `<dyn .../>` 与 `<BOL>`/`</BOL>` 标记，返回转换后的文本。
pub(super) fn resolve_dynamic_text(
    input: &str,
    key: Option<u32>,
    frame_count: usize,
    focus_frame: Option<usize>,
    document: Option<&DocumentMetadata10_1>,
    frames: &mut impl FrameLookup,
    notes: &mut Vec<LayoutNote>,
) -> String {
    if !input.contains('<') {
        return input.to_owned();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    let mut stripped_bol = false;
    let mut saw_resolved_document_tag = false;
    while let Some(lt) = rest.find('<') {
        out.push_str(&rest[..lt]);
        let after_lt = &rest[lt..];
        if let Some(len) = match_bol_tag(after_lt) {
            stripped_bol = true;
            rest = &after_lt[len..];
            continue;
        }
        if is_dyn_open(after_lt)
            && let Some(end) = find_self_closing_end(after_lt)
        {
            let tag = &after_lt[..end];
            if let Some(replaced) =
                replace_dyn_tag(tag, key, frame_count, focus_frame, document, frames, notes)
            {
                if tag_is_document(tag) {
                    saw_resolved_document_tag = true;
                }
                out.push_str(&replaced);
            } else {
                out.push_str(tag);
            }
            rest = &after_lt[end..];
            continue;
        }
        out.push('<');
        rest = &after_lt[1..];
    }
    out.push_str(rest);
    if stripped_bol {
        notes.push(LayoutNote {
            key,
            reason: "已剥离 ArcMap <BOL> 格式标记，未转换局部加粗".to_owned(),
        });
    }
    // FUN_6f1a3570：全文拼接为空且不含 emptyStr（FUN_6f1a2c90 不区分大小写）时，
    // 返回 DynamicText.dll 资源 0x1af7（"[empty]"）。
    if saw_resolved_document_tag
        && out.is_empty()
        && !input.to_ascii_lowercase().contains("emptystr")
    {
        return super::dynamic_text_document::EMPTY_DOCUMENT_TEXT_PLACEHOLDER.to_owned();
    }
    out
}

fn tag_is_document(tag: &str) -> bool {
    let attrs = parse_attrs(tag);
    attr(&attrs, "type").map(normalize_key).as_deref() == Some("document")
}

/// 匹配 `<BOL>` 或 `</BOL>`（ASCII 不区分大小写），返回字节长度。
fn match_bol_tag(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    if bytes
        .get(..5)
        .is_some_and(|tag| tag.eq_ignore_ascii_case(b"<bol>"))
    {
        Some(5)
    } else if bytes
        .get(..6)
        .is_some_and(|tag| tag.eq_ignore_ascii_case(b"</bol>"))
    {
        Some(6)
    } else {
        None
    }
}

fn is_dyn_open(s: &str) -> bool {
    let bytes = s.as_bytes();
    matches!(bytes.get(4), Some(b' ' | b'\t' | b'\r' | b'\n'))
        && bytes[..4].eq_ignore_ascii_case(b"<dyn")
}

/// 查找自闭合标签 `/>` 的结束字节偏移（不含引用的属性内部 `/>`）。
fn find_self_closing_end(s: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = 4;
    while i < bytes.len() {
        let b = bytes[i];
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'<' => return None,
            None if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'>' => {
                return Some(i + 2);
            }
            None => {}
        }
        i += 1;
    }
    None
}

/// 去掉所有 ASCII 空格并转小写，匹配 `DynamicText.dll` `0x6f1a12e0` + `CompareNoCase`。
fn normalize_key(value: &str) -> String {
    value
        .chars()
        .filter(|&ch| ch != ' ')
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

/// 仅去掉 ASCII 空格并保留大小写，供原生区分大小写的 `String::Find` 子串匹配使用。
fn strip_ascii_spaces(value: &str) -> String {
    value.chars().filter(|&ch| ch != ' ').collect()
}

/// 解析 `<dyn attr="val" .../>` 内的属性列表（键统一转小写去空格，值保留原样）。
fn parse_attrs(tag: &str) -> Vec<(String, String)> {
    let inner = tag
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix("/>"))
        .unwrap_or("");
    // 跳过 "dyn"
    let mut s = inner.get(3..).unwrap_or("").trim_start();
    let mut attrs = Vec::new();
    while !s.is_empty() {
        let eq = match s.find('=') {
            Some(pos) => pos,
            None => break,
        };
        let name = normalize_key(s[..eq].trim());
        s = s[eq + 1..].trim_start();
        let Some(first) = s.as_bytes().first().copied() else {
            break;
        };
        if first == b'"' || first == b'\'' {
            let after = &s[1..];
            let Some(close) = after.find(first as char) else {
                break;
            };
            attrs.push((name, unescape_xml_basic(&after[..close])));
            s = after[close + 1..].trim_start();
        } else {
            let end = s.find(char::is_whitespace).unwrap_or(s.len());
            attrs.push((name, unescape_xml_basic(&s[..end])));
            s = s[end..].trim_start();
        }
    }
    attrs
}

fn unescape_xml_basic(value: &str) -> String {
    if !value.contains('&') {
        return value.to_owned();
    }
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn attr<'a>(attrs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    attrs
        .iter()
        .find(|(k, _)| k == name)
        .map(|(_, v)| v.as_str())
}

fn replace_dyn_tag(
    tag: &str,
    key: Option<u32>,
    frame_count: usize,
    focus_frame: Option<usize>,
    document: Option<&DocumentMetadata10_1>,
    frames: &mut impl FrameLookup,
    notes: &mut Vec<LayoutNote>,
) -> Option<String> {
    let attrs = parse_attrs(tag);
    let ty = attr(&attrs, "type").map(normalize_key);
    if ty.as_deref() == Some("document") {
        // 原生对 hyperlink 用 String::Find 区分大小写，需保留原大小写；其余属性
        // 仍用去空格转小写的键匹配。
        let raw_property = attr(&attrs, "property").map(strip_ascii_spaces);
        let property = raw_property.as_deref().map(normalize_key);
        let empty_str = attr(&attrs, "emptystr");
        return super::dynamic_text_document::replace_document_tag(
            tag,
            key,
            property.as_deref(),
            raw_property.as_deref(),
            empty_str,
            document,
            notes,
        );
    }
    if ty.as_deref() != Some("dataframe") {
        notes.push(LayoutNote {
            key,
            reason: format!("未转换动态文本标记 {tag}（暂不支持 type={:?}）", ty),
        });
        return None;
    }
    let frame_name = attr(&attrs, "name");
    let frame_index = find_frame_index(frame_name, frame_count, focus_frame, frames);
    let Some(frame_index) = frame_index else {
        notes.push(LayoutNote {
            key,
            reason: format!("未转换动态文本标记 {tag}（找不到对应的数据框）"),
        });
        return None;
    };
    if let Some(target) = frame_name
        && frames.name(frame_index) != Some(target)
    {
        let fallback = if focus_frame == Some(frame_index) {
            "焦点数据框"
        } else {
            "唯一数据框"
        };
        notes.push(LayoutNote {
            key,
            reason: format!("动态文本标记 {tag} 未精确匹配数据框名称，已改用{fallback}"),
        });
    }
    let prop = attr(&attrs, "property").map(normalize_key);
    match prop.as_deref() {
        Some("name") => frames.name(frame_index).map(str::to_owned),
        Some("spatialreference" | "sr" | "spref" | "spatialref" | "prj") => {
            let sr_prop = attr(&attrs, "srproperty").map(normalize_key);
            let units = attr(&attrs, "units").map(normalize_key);
            let decimals = attr(&attrs, "decimalplaces")
                .and_then(|s| s.trim().parse::<usize>().ok())
                .unwrap_or(4)
                .min(10);
            let Some(wkt) = frames.crs(frame_index).map(|crs| crs.definition) else {
                notes.push(LayoutNote {
                    key,
                    reason: format!("未转换动态文本标记 {tag}（目标数据框没有 WKT 坐标系）"),
                });
                return None;
            };
            match sr_prop
                .as_deref()
                .and_then(|p| eval_sr_property(&wkt, p, units.as_deref(), decimals))
            {
                Some(value) => Some(value),
                None => {
                    notes.push(LayoutNote {
                        key,
                        reason: format!(
                            "未转换动态文本标记 {tag}（坐标系 WKT 中缺少或不支持 srProperty={sr_prop:?}）"
                        ),
                    });
                    None
                }
            }
        }
        _ => {
            notes.push(LayoutNote {
                key,
                reason: format!("未转换动态文本标记 {tag}（暂不支持 property={prop:?}）"),
            });
            None
        }
    }
}

fn find_frame_index(
    name: Option<&str>,
    frame_count: usize,
    focus_frame: Option<usize>,
    frames: &impl FrameLookup,
) -> Option<usize> {
    if let Some(target) = name {
        for i in 0..frame_count {
            if frames.name(i) == Some(target) {
                return Some(i);
            }
        }
    }
    // 10.1 名称查找失败后取 IActiveView::FocusMap（0x6f1a8842–0x6f1a8888）。
    focus_frame
        .filter(|&index| index < frame_count && frames.name(index).is_some())
        .or_else(|| (frame_count == 1 && frames.name(0).is_some()).then_some(0))
}

/// 从 ESRI WKT 求值 `srProperty`（键已去空格转小写）。
fn eval_sr_property(
    wkt: &str,
    sr_prop: &str,
    units: Option<&str>,
    decimals: usize,
) -> Option<String> {
    match sr_prop {
        "name" => wkt_top_name(wkt, "PROJCS").or_else(|| wkt_top_name(wkt, "GEOGCS")),
        "pcs" => wkt_top_name(wkt, "PROJCS"),
        "gcs" => wkt_named_node(wkt, "GEOGCS"),
        "datum" => wkt_named_node(wkt, "DATUM"),
        "projection" => wkt_named_node(wkt, "PROJECTION"),
        "units" => wkt_top_unit_name(wkt),
        "centralmeridian" => format_angle_param(wkt, "central_meridian", true, units, decimals),
        "longitudeoforigin" => {
            format_angle_param(wkt, "longitude_of_origin", true, units, decimals)
        }
        "longitudeofcenter" => {
            format_angle_param(wkt, "longitude_of_center", true, units, decimals)
        }
        "longitudeof1st" => format_angle_param(wkt, "longitude_of_1st", true, units, decimals),
        "longitudeof2nd" => format_angle_param(wkt, "longitude_of_2nd", true, units, decimals),
        "latitudeoforigin" => format_angle_param(wkt, "latitude_of_origin", false, units, decimals),
        "latitudeofcenter" => format_angle_param(wkt, "latitude_of_center", false, units, decimals),
        "latitudeof1st" => format_angle_param(wkt, "latitude_of_1st", false, units, decimals),
        "latitudeof2nd" => format_angle_param(wkt, "latitude_of_2nd", false, units, decimals),
        "centralparallel" => format_angle_param(wkt, "central_parallel", false, units, decimals),
        "standardparallel1" => {
            format_angle_param(wkt, "standard_parallel_1", false, units, decimals)
        }
        "standardparallel2" => {
            format_angle_param(wkt, "standard_parallel_2", false, units, decimals)
        }
        "falseeasting" => format_numeric_param(wkt, "false_easting", decimals),
        "falsenorthing" => format_numeric_param(wkt, "false_northing", decimals),
        "scalefactor" => format_numeric_param(wkt, "scale_factor", decimals),
        "azimuth" => format_numeric_param(wkt, "azimuth", decimals),
        _ => None,
    }
}

fn format_numeric_param(wkt: &str, param_name: &str, decimals: usize) -> Option<String> {
    let val = wkt_parameter_value(wkt, param_name)?;
    if !val.is_finite() {
        return None;
    }
    Some(format!("{val:.decimals$}"))
}

fn format_angle_param(
    wkt: &str,
    param_name: &str,
    is_lon: bool,
    units: Option<&str>,
    decimals: usize,
) -> Option<String> {
    let val = wkt_parameter_value(wkt, param_name)?;
    if !val.is_finite() {
        return None;
    }
    Some(match units {
        Some("dms") => format_dms(val, is_lon, decimals),
        Some("ddm") => format_ddm(val, is_lon, decimals),
        _ => format!("{val:.decimals$}"),
    })
}

fn direction_char(val: f64, is_lon: bool) -> &'static str {
    if val < 0.0 {
        if is_lon { "W" } else { "S" }
    } else if is_lon {
        "E"
    } else {
        "N"
    }
}

fn format_dms(val: f64, is_lon: bool, decimals: usize) -> String {
    let dir = direction_char(val, is_lon);
    let abs = val.abs();
    let total_seconds = abs * 3600.0;
    let scale = 10_f64.powi(decimals.min(10) as i32);
    let rounded_units = (total_seconds * scale).round() as u64;
    let sec_units = (60.0 * scale).round() as u64;
    let total_minutes = rounded_units / sec_units;
    let rem_sec_units = rounded_units % sec_units;
    let deg = total_minutes / 60;
    let min = total_minutes % 60;
    let sec = rem_sec_units as f64 / scale;
    let dir_suffix = if rounded_units == 0 { "" } else { dir };
    format!("{deg}°{min}'{sec:.decimals$}\"{dir_suffix}")
}

fn format_ddm(val: f64, is_lon: bool, decimals: usize) -> String {
    let dir = direction_char(val, is_lon);
    let abs = val.abs();
    let total_minutes = abs * 60.0;
    let scale = 10_f64.powi(decimals.min(10) as i32);
    let rounded_units = (total_minutes * scale).round() as u64;
    let min_units = (60.0 * scale).round() as u64;
    let deg = rounded_units / min_units;
    let rem_min_units = rounded_units % min_units;
    let min = rem_min_units as f64 / scale;
    let dir_suffix = if rounded_units == 0 { "" } else { dir };
    format!("{deg}°{min:.decimals$}'{dir_suffix}")
}

/// 若 `wkt` 顶层以 `keyword["...` 开头，返回其名称。
fn wkt_top_name(wkt: &str, keyword: &str) -> Option<String> {
    let trimmed = wkt.trim_start();
    let after_kw = trimmed
        .strip_prefix(keyword)
        .or_else(|| {
            trimmed
                .get(..keyword.len())
                .filter(|p| p.eq_ignore_ascii_case(keyword))
                .and_then(|_| trimmed.get(keyword.len()..))
        })?
        .trim_start();
    let inner = after_kw.strip_prefix('[')?.trim_start();
    parse_wkt_quoted_string(inner).map(|(s, _)| s)
}

/// 在 `wkt` 中查找 `keyword["name", ...]`（任意层级）并返回第一个匹配的 `name`。
fn wkt_named_node(wkt: &str, keyword: &str) -> Option<String> {
    let bytes = wkt.as_bytes();
    let mut in_quote = false;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            in_quote = !in_quote;
            i += 1;
            continue;
        }
        if !in_quote
            && i + keyword.len() < bytes.len()
            && wkt.is_char_boundary(i)
            && wkt.is_char_boundary(i + keyword.len())
            && wkt[i..i + keyword.len()].eq_ignore_ascii_case(keyword)
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_')
        {
            let rest = wkt[i + keyword.len()..].trim_start();
            if let Some(inner) = rest.strip_prefix('[')
                && let Some((name, _)) = parse_wkt_quoted_string(inner.trim_start())
            {
                return Some(name);
            }
        }
        i += 1;
    }
    None
}

/// 返回顶层坐标系节点（depth == 1）下的 `UNIT["name", ...]` 名称。
fn wkt_top_unit_name(wkt: &str) -> Option<String> {
    let bytes = wkt.as_bytes();
    let mut depth = 0usize;
    let mut in_quote = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'"' {
            in_quote = !in_quote;
            i += 1;
            continue;
        }
        if !in_quote {
            if b == b'[' {
                depth += 1;
            } else if b == b']' {
                depth = depth.saturating_sub(1);
            } else if depth == 1
                && i + 4 < bytes.len()
                && wkt.is_char_boundary(i)
                && wkt.is_char_boundary(i + 4)
                && wkt[i..i + 4].eq_ignore_ascii_case("UNIT")
                && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_')
            {
                let rest = wkt[i + 4..].trim_start();
                if let Some(inner) = rest.strip_prefix('[')
                    && let Some((name, _)) = parse_wkt_quoted_string(inner.trim_start())
                {
                    return Some(name);
                }
            }
        }
        i += 1;
    }
    None
}

/// 查找 `PARAMETER["name", value]`（忽略大小写），返回数值。
fn wkt_parameter_value(wkt: &str, param_name: &str) -> Option<f64> {
    let bytes = wkt.as_bytes();
    let mut in_quote = false;
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            in_quote = !in_quote;
            i += 1;
            continue;
        }
        if !in_quote
            && i + 9 < bytes.len()
            && wkt.is_char_boundary(i)
            && wkt.is_char_boundary(i + 9)
            && wkt[i..i + 9].eq_ignore_ascii_case("PARAMETER")
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'_')
        {
            let rest = wkt[i + 9..].trim_start();
            if let Some(inner) = rest.strip_prefix('[')
                && let Some((name, after_name)) = parse_wkt_quoted_string(inner.trim_start())
                && name.eq_ignore_ascii_case(param_name)
                && let Some(after_comma) = after_name.trim_start().strip_prefix(',')
            {
                let num_text = after_comma.trim_start();
                let end = num_text
                    .find([',', ']', ' ', '\t'])
                    .unwrap_or(num_text.len());
                return num_text[..end].parse::<f64>().ok();
            }
        }
        i += 1;
    }
    None
}

fn parse_wkt_quoted_string(s: &str) -> Option<(String, &str)> {
    let after_open = s.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = after_open.char_indices();
    while let Some((idx, ch)) = chars.next() {
        if ch == '"' {
            // ESRI WKT 内双引号转义为 ""
            if after_open[idx + 1..].starts_with('"') {
                out.push('"');
                let _ = chars.next();
            } else {
                return Some((out, &after_open[idx + 1..]));
            }
        } else {
            out.push(ch);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CoordinateSystem, Extent};

    struct MockFrames(Vec<(String, Option<String>)>);

    impl FrameLookup for MockFrames {
        fn name(&self, index: usize) -> Option<&str> {
            self.0.get(index).map(|(n, _)| n.as_str())
        }

        fn extent(&mut self, _index: usize) -> Option<Extent> {
            None
        }

        fn crs(&mut self, index: usize) -> Option<CoordinateSystem> {
            self.0.get(index).and_then(|(_, wkt)| {
                wkt.as_ref().map(|definition| CoordinateSystem {
                    definition: definition.clone(),
                    projected: None,
                    unknown_fields: Vec::new(),
                })
            })
        }
    }

    const ALBERS_WKT: &str = r#"PROJCS["USA_Contiguous_Albers",GEOGCS["GCS_North_American_1983",DATUM["D_North_American_1983",SPHEROID["GRS_1980",6378137.0,298.257222101]],PRIMEM["Greenwich",0.0],UNIT["Degree",0.0174532925199433]],PROJECTION["Albers"],PARAMETER["False_Easting",100.5],PARAMETER["Central_Meridian",-96.0],PARAMETER["Standard_Parallel_1",29.5],PARAMETER["Standard_Parallel_2",45.5],PARAMETER["Latitude_Of_Origin",23.0],PARAMETER["Scale_Factor",0.9996],UNIT["Meter",1.0]]"#;

    #[test]
    fn resolves_dataframe_name_and_spatial_reference_properties() {
        let mut frames = MockFrames(vec![(
            "Africa & Madagascar".to_owned(),
            Some(ALBERS_WKT.to_owned()),
        )]);
        let mut notes = Vec::new();
        let input = r#"<BOL>Title: <dyn type="dataFrame" name="Africa &amp; Madagascar" property="name"/></BOL>
PCS: <dyn type="dataFrame" name="Africa & Madagascar" property="spatialReference" srProperty=" pcs"/>
Proj: <dyn type="dataFrame" name="Africa & Madagascar" property="sr" srProperty= "projection"/>
CM: <dyn type="dataFrame" name="Africa & Madagascar" property="spref" srProperty= "centralMeridian" units="dms" decimalPlaces="0"/>
SP1: <dyn type="dataFrame" name="Africa & Madagascar" property="prj" srProperty="standardParallel1" units="dms" decimalPlaces="0"/>
FE: <dyn type="dataFrame" name="Africa & Madagascar" property="spatialref" srProperty="falseEasting" decimalPlaces="2"/>
GCS: <dyn type="dataFrame" name="Africa & Madagascar" property="sr" srProperty="gcs"/>
Datum: <dyn type="dataFrame" name="Africa & Madagascar" property="sr" srProperty="datum"/>
Unit: <dyn type="dataFrame" name="Africa & Madagascar" property="sr" srProperty="units"/>"#;
        let out = resolve_dynamic_text(input, Some(7), 1, None, None, &mut frames, &mut notes);
        assert!(out.contains("Title: Africa & Madagascar\n"), "{out}");
        assert!(out.contains("PCS: USA_Contiguous_Albers\n"), "{out}");
        assert!(out.contains("Proj: Albers\n"), "{out}");
        assert!(out.contains("CM: 96°0'0\"W\n"), "{out}");
        assert!(out.contains("SP1: 29°30'0\"N\n"), "{out}");
        assert!(out.contains("FE: 100.50\n"), "{out}");
        assert!(out.contains("GCS: GCS_North_American_1983\n"), "{out}");
        assert!(out.contains("Datum: D_North_American_1983\n"), "{out}");
        assert!(out.contains("Unit: Meter"), "{out}");
        assert!(!out.contains("<dyn"));
        assert!(!out.contains("<BOL>"));
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("<BOL>"));
    }

    #[test]
    fn preserves_unknown_or_missing_dyn_tags_with_notes() {
        let mut frames = MockFrames(vec![
            ("Map1".to_owned(), Some(ALBERS_WKT.to_owned())),
            ("Map2".to_owned(), None),
        ]);
        let mut notes = Vec::new();
        let input = r#"A=<dyn type="document" property="title"/> B=<dyn type="dataFrame" name="Missing" property="name"/> C=<dyn type="dataFrame" name="Map1" property="sr" srProperty="unknown"/>"#;
        let out = resolve_dynamic_text(input, Some(9), 2, None, None, &mut frames, &mut notes);
        assert_eq!(out, input);
        assert_eq!(notes.len(), 3);
        assert!(notes.iter().all(|n| n.key == Some(9)));
    }

    #[test]
    fn falls_back_to_the_only_frame_for_an_unmatched_name() {
        let mut frames = MockFrames(vec![("Map1".to_owned(), Some(ALBERS_WKT.to_owned()))]);
        let mut notes = Vec::new();
        let input = r#"<dyn type="dataFrame" name="Missing" property="spatialReference" srProperty=" pcs"/>"#;
        let out = resolve_dynamic_text(input, Some(9), 1, None, None, &mut frames, &mut notes);
        assert_eq!(out, "USA_Contiguous_Albers");
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].key, Some(9));
        assert!(notes[0].reason.contains("已改用唯一数据框"));

        notes.clear();
        let out = resolve_dynamic_text(
            input,
            Some(9),
            0,
            None,
            None,
            &mut MockFrames(vec![]),
            &mut notes,
        );
        assert_eq!(out, input);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("找不到对应的数据框"));
    }

    #[test]
    fn resolves_missing_names_using_the_saved_focus_frame() {
        let mut frames = MockFrames(vec![("主图".to_owned(), None), ("插图".to_owned(), None)]);
        let mut notes = Vec::new();
        let named = r#"<dyn type="dataFrame" name="主图" property="name"/>"#;
        let stale = r#"<dyn type="dataFrame" name="旧名称" property="name"/>"#;
        let unnamed = r#"<dyn type="dataFrame" property="name"/>"#;
        let input = format!("{named}|{stale}|{unnamed}");

        let out = resolve_dynamic_text(&input, Some(7), 2, Some(1), None, &mut frames, &mut notes);
        assert_eq!(out, "主图|插图|插图");
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("已改用焦点数据框"));

        notes.clear();
        let out = resolve_dynamic_text(&input, Some(7), 2, Some(2), None, &mut frames, &mut notes);
        assert_eq!(out, format!("主图|{stale}|{unnamed}"));
        assert_eq!(notes.len(), 2);
    }

    #[test]
    fn preserves_non_tag_unicode_and_resolves_following_dynamic_text() {
        let mut frames = MockFrames(vec![("甲 &lt; 乙".to_owned(), None)]);
        let mut notes = Vec::new();
        let input = r#"<中文> </地名> <é图> <dyn type="dataFrame" <dyn type="dataFrame" name="甲 &amp;lt; 乙" property="name"/>"#;
        let out = resolve_dynamic_text(input, None, 1, None, None, &mut frames, &mut notes);
        assert_eq!(
            out,
            r#"<中文> </地名> <é图> <dyn type="dataFrame" 甲 &lt; 乙"#
        );
        assert!(notes.is_empty());
    }

    #[test]
    fn dms_and_ddm_formatting_handles_carry_and_zero() {
        assert_eq!(format_dms(0.0, true, 0), "0°0'0\"");
        assert_eq!(format_dms(30.0, true, 0), "30°0'0\"E");
        assert_eq!(format_dms(-122.4194, true, 2), "122°25'9.84\"W");
        assert_eq!(format_dms(59.99999, false, 0), "60°0'0\"N");
        assert_eq!(format_ddm(29.5, false, 1), "29°30.0'N");
    }

    #[test]
    fn self_closing_search_ignores_slash_gt_inside_quotes() {
        let tag = r#"<dyn type="dataFrame" name="a/>b" property="name"/>rest"#;
        let end = find_self_closing_end(tag).unwrap();
        assert_eq!(&tag[end..], "rest");
    }

    fn saved_document() -> DocumentMetadata10_1 {
        DocumentMetadata10_1 {
            version: Some(4),
            title: "规划图".to_owned(),
            author: "张三".to_owned(),
            comments: String::new(),
            subject: String::new(),
            category: "规划".to_owned(),
            keywords: String::new(),
            hyperlink_base: String::new(),
            credits: Some("制作单位".to_owned()),
            path: Some(r"C:\maps\规划.mxd".to_owned()),
            relative_paths: Some(false),
            access_constraints: None,
            unknown_strings: Vec::new(),
            unknown_words: Vec::new(),
            date_bits: None,
        }
    }

    #[test]
    fn routes_document_tags_to_saved_metadata() {
        let document = saved_document();
        let mut frames = MockFrames(vec![]);
        let mut notes = Vec::new();
        let input = r#"题名 <dyn type="document" property=" Title "/> 作者：<dyn type="document" property="author" emptyStr = " "/>"#;
        let out = resolve_dynamic_text(
            input,
            Some(5),
            0,
            None,
            Some(&document),
            &mut frames,
            &mut notes,
        );
        assert_eq!(out, r#"题名 规划图 作者：张三"#);
        assert!(notes.is_empty(), "{notes:?}");

        notes.clear();
        let input = r#"题名 <dyn type="document" property="title"/>"#;
        let out = resolve_dynamic_text(input, Some(5), 0, None, None, &mut frames, &mut notes);
        assert_eq!(out, input);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("/Metadata"), "{}", notes[0].reason);
    }

    #[test]
    fn document_hyperlink_match_keeps_native_case_sensitivity() {
        let mut document = saved_document();
        document.hyperlink_base = r"C:\links".to_owned();
        let mut frames = MockFrames(vec![]);
        let mut notes = Vec::new();

        // 标签模板写作 hyperlink base，去空格后仍按原大小写包含 hyperlink，命中。
        let matched = r#"<dyn type="document" property="hyperlink base"/>"#;
        let out = resolve_dynamic_text(
            matched,
            Some(5),
            0,
            None,
            Some(&document),
            &mut frames,
            &mut notes,
        );
        assert_eq!(out, r"C:\links");
        assert!(notes.is_empty(), "{notes:?}");

        // 原生 String::Find 区分大小写，HyperLink Base 不能当成 hyperlink。
        notes.clear();
        let unmatched = r#"<dyn type="document" property="HyperLink Base"/>"#;
        let out = resolve_dynamic_text(
            unmatched,
            Some(5),
            0,
            None,
            Some(&document),
            &mut frames,
            &mut notes,
        );
        assert_eq!(out, unmatched);
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("暂不支持"), "{}", notes[0].reason);
    }

    #[test]
    fn document_empty_value_applies_empty_str_or_default_placeholder() {
        let mut document = saved_document();
        document.author.clear();
        let mut frames = MockFrames(vec![]);
        let mut notes = Vec::new();

        // 无 emptyStr 且整段结果为空 → "[empty]"（DynamicText.dll 资源 0x1af7）。
        let bare = r#"<dyn type="document" property="author"/>"#;
        assert_eq!(
            resolve_dynamic_text(
                bare,
                Some(5),
                0,
                None,
                Some(&document),
                &mut frames,
                &mut notes
            ),
            "[empty]"
        );
        assert!(notes.is_empty(), "{notes:?}");

        // 带 emptyStr → 直接使用其属性值（含空格或空串），不填入 "[empty]"。
        let with_space = r#"<dyn type="document" property="author" emptyStr=" "/>"#;
        assert_eq!(
            resolve_dynamic_text(
                with_space,
                Some(5),
                0,
                None,
                Some(&document),
                &mut frames,
                &mut notes
            ),
            " "
        );
        let with_empty = r#"<dyn type="document" property="author" emptyStr=""/>"#;
        assert_eq!(
            resolve_dynamic_text(
                with_empty,
                Some(5),
                0,
                None,
                Some(&document),
                &mut frames,
                &mut notes
            ),
            ""
        );

        // 与非空静态文本拼接时，单标签返回空串，不触发 "[empty]"。
        let mixed = r#"作者：<dyn type="document" property="author"/>"#;
        assert_eq!(
            resolve_dynamic_text(
                mixed,
                Some(5),
                0,
                None,
                Some(&document),
                &mut frames,
                &mut notes
            ),
            "作者："
        );
        assert!(notes.is_empty(), "{notes:?}");
    }
}
