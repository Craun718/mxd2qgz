use mxd2qgz::maps::mxd_maps;
use mxd2qgz::objects::ole_font::StdFontCodePage;
use mxd2qgz::output::qgis::{self, WriteOptions};
use mxd2qgz::storage::document_metadata::{DocumentMetadata10_1, detect_document_metadata_10_1};
use mxd2qgz::version::mxd_version;

mod input;

use std::{
    env, io,
    io::{Read, Seek, Write},
    path::Path,
};

fn main() {
    if let Err(error) = run() {
        if error.kind() == io::ErrorKind::BrokenPipe {
            return;
        }
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let mut args = env::args_os().skip(1);
    let command = args.next();
    let path = args.next();
    if command.as_deref() == Some(std::ffi::OsStr::new("compare")) {
        let other = args.next();
        let stream = args.next();
        if let (Some(path), Some(other), Some(stream), None) = (path, other, stream, args.next()) {
            let mut first = cfb::open(path)?;
            let mut second = cfb::open(other)?;
            let left = input::read_stream(&mut first, Path::new(&stream))?;
            let right = input::read_stream(&mut second, Path::new(&stream))?;
            let mut output = io::BufWriter::new(io::stdout().lock());
            writeln!(
                output,
                "Stream {}: {} vs {} bytes",
                Path::new(&stream).display(),
                left.len(),
                right.len()
            )?;
            for (start, end) in differing_ranges(&left, &right) {
                writeln!(output, "0x{start:08x}..0x{end:08x}")?;
            }
            return output.flush();
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: mxd2qgz compare <first.mxd> <second.mxd> <stream>",
        ));
    }
    if command.as_deref() == Some(std::ffi::OsStr::new("hex")) {
        let stream = args.next();
        let offset = args.next();
        let length = args.next();
        if let (Some(path), Some(stream), Some(offset), Some(length), None) =
            (path, stream, offset, length, args.next())
        {
            let offset = parse_number(&offset)?;
            let length = parse_number(&length)?;
            let mut document = cfb::open(path)?;
            let bytes = input::read_stream(&mut document, Path::new(&stream))?;
            let selected = input::range(&bytes, offset, length)?;
            let mut output = io::BufWriter::new(io::stdout().lock());
            for (line, chunk) in selected.chunks(16).enumerate() {
                write!(output, "0x{:08x}  ", offset + line * 16)?;
                for i in 0..16 {
                    if let Some(byte) = chunk.get(i) {
                        write!(output, "{byte:02x} ")?;
                    } else {
                        write!(output, "   ")?;
                    }
                }
                write!(output, " |")?;
                for &byte in chunk {
                    write!(
                        output,
                        "{}",
                        if byte.is_ascii_graphic() || byte == b' ' {
                            byte as char
                        } else {
                            '.'
                        }
                    )?;
                }
                writeln!(output, "|")?;
            }
            return output.flush();
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: mxd2qgz hex <file.mxd> <stream> <offset> <length>",
        ));
    }
    if command.as_deref() == Some(std::ffi::OsStr::new("extract")) {
        let stream = args.next();
        let output = args.next();
        if let (Some(path), Some(stream), Some(output), None) = (path, stream, output, args.next())
        {
            let mut document = cfb::open(path)?;
            let mut source = document.open_stream(Path::new(&stream))?;
            let mut destination = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)?;
            io::copy(&mut source, &mut destination)?;
            return Ok(());
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: mxd2qgz extract <file.mxd> <stream> <output>",
        ));
    }
    if command.as_deref() == Some(std::ffi::OsStr::new("version")) {
        if let (Some(path), None) = (path, args.next()) {
            let mut document = cfb::open(&path)?;
            let bytes = input::read_stream(&mut document, "/Version").map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "无法读取 {} 的 /Version 数据流：{error}",
                        Path::new(&path).display()
                    ),
                )
            })?;
            let report = mxd_version::identify_version(&bytes)?;
            let mut output = io::BufWriter::new(io::stdout().lock());
            writeln!(output, "Stream /Version: {} bytes", bytes.len())?;
            writeln!(output, "Branch: {}", report.branch.description())?;
            writeln!(output, "Text: {:?}", report.text)?;
            writeln!(
                output,
                "Compatibility short: {}",
                report.compatibility_short
            )?;
            match report.object_count {
                Some(count) => writeln!(output, "Object count: {count}")?,
                None => writeln!(output, "Object count: none")?,
            }
            // 候选保存索引即 esriArcGISVersion 枚举值；静态映射候选，未经目标软件验证。
            match report.candidate_save_index {
                Some(index) => writeln!(output, "Save index candidate: {index}")?,
                None => writeln!(output, "Save index candidate: none")?,
            }
            writeln!(output, "Remaining bytes: {}", report.remaining_bytes)?;
            writeln!(output, "Note: {}", report.note)?;
            return output.flush();
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: mxd2qgz version <file.mxd>",
        ));
    }
    if command.as_deref() == Some(std::ffi::OsStr::new("convert")) {
        let destination = args.next();
        let convert_usage = "usage: mxd2qgz convert <file.mxd> <output.qgs|qgz> [--overwrite] [--frame <first|index:N|name:...>] [--std-font-code-page <936|1252|65001>]";
        let mut overwrite = false;
        let mut frame_selection = None;
        let mut code_page = None;
        while let Some(option) = args.next() {
            match option.to_str() {
                Some("--overwrite") if !overwrite => overwrite = true,
                Some("--frame") if frame_selection.is_none() => {
                    let Some(value) = args.next() else {
                        return Err(io::Error::new(io::ErrorKind::InvalidInput, convert_usage));
                    };
                    let Some(value) = value.to_str() else {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidInput,
                            "--frame 的值不是 UTF-8",
                        ));
                    };
                    frame_selection = Some(
                        mxd2qgz::output::qgis_frames::parse_frame_selection(value).ok_or_else(
                            || {
                        io::Error::new(
                            io::ErrorKind::InvalidInput,
                            format!("{convert_usage}；--frame 的值须为 first、index:N 或 name:...，实际 {value:?}"),
                        )
                    },
                        )?,
                    );
                }
                Some("--std-font-code-page") if code_page.is_none() => {
                    code_page = Some(
                        args.next()
                            .and_then(|value| value.to_str()?.parse().ok())
                            .and_then(StdFontCodePage::from_number)
                            .ok_or_else(|| io::Error::new(
                                io::ErrorKind::InvalidInput,
                                "--std-font-code-page 须指定已确认的保存端代码页（936、1252 或 65001）",
                            ))?,
                    );
                }
                _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, convert_usage)),
            }
        }
        if let (Some(path), Some(destination)) = (path, destination) {
            let mut document = cfb::open(&path)?;
            let maps = input::read_stream(&mut document, "/Maps").map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "无法读取 {} 的 /Maps 数据流：{error}",
                        Path::new(&path).display()
                    ),
                )
            })?;
            let (page_layout, page_layout_error) =
                match input::read_stream(&mut document, "/PageLayout") {
                    Ok(bytes) => (Some(bytes), None),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => (None, None),
                    Err(error) => (None, Some(error)),
                };
            let (version, _version_lines) = read_version_candidate(&mut document, &path);
            // /Metadata 只供 document 动态文本求值；缺失或损坏不阻断转换。
            let (metadata, metadata_error) = match read_document_metadata(&mut document) {
                Ok(metadata) => (metadata, None),
                Err(error) => (None, Some(error)),
            };
            let mut report = mxd_maps::parse_mxd_streams_10_1_with_std_font_code_page_and_metadata(
                &maps,
                page_layout.as_deref(),
                version.as_ref(),
                code_page,
                metadata.as_ref(),
            )?;
            let metadata_note =
                metadata_error.map(|error| format!("{error}；document 动态文本保留原标签"));
            if let Some(note) = &metadata_note {
                report.diagnostics.push(note.clone());
            }
            if let Some(error) = page_layout_error {
                report
                    .diagnostics
                    .push(format!("无法读取 /PageLayout：{error}"));
            }
            let source_directory = std::path::absolute(&path)?
                .parent()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "MXD 缺少父目录"))?
                .to_str()
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "MXD 目录不是 UTF-8"))?
                .to_string();
            let mut options = WriteOptions::new(source_directory);
            options.overwrite = overwrite;
            if let Some(selection) = frame_selection {
                options.frame_selection = selection;
            }
            let diagnostics = qgis::write_project(&report.map, Path::new(&destination), &options)?;
            let mut output = io::BufWriter::new(io::stdout().lock());
            writeln!(
                output,
                "Wrote {} ({} diagnostic{})",
                Path::new(&destination).display(),
                diagnostics.len(),
                if diagnostics.len() == 1 { "" } else { "s" }
            )?;
            for diagnostic in &diagnostics {
                writeln!(
                    output,
                    "Note: [{}] {}：{}",
                    diagnostic.code, diagnostic.location, diagnostic.message
                )?;
            }
            // convert 不输出完整解析报告，单独提示 /Metadata 失败，
            // 让调用方知道 document 动态文本因何保留原标签。
            if let Some(note) = metadata_note {
                writeln!(output, "Note: {note}")?;
            }
            return output.flush();
        }
        return Err(io::Error::new(io::ErrorKind::InvalidInput, convert_usage));
    }
    if command.as_deref() == Some(std::ffi::OsStr::new("parse")) {
        if let Some(path) = path {
            let max_field_bytes = match args.next().as_deref() {
                None => mxd_maps::MAX_FIELD_BYTES,
                Some(option) if option == "--max-field-bytes" => {
                    let limit = args
                        .next()
                        .and_then(|value| value.to_str()?.parse::<usize>().ok());
                    match (limit, args.next()) {
                        (Some(limit), None) if limit > 0 => limit,
                        _ => {
                            return Err(io::Error::new(
                                io::ErrorKind::InvalidInput,
                                "--max-field-bytes 需要一个大于零的字节数",
                            ));
                        }
                    }
                }
                Some(_) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "usage: mxd2qgz parse <file.mxd> [--max-field-bytes <bytes>]",
                    ));
                }
            };
            let mut document = cfb::open(&path)?;
            let maps = input::read_stream(&mut document, "/Maps").map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "无法读取 {} 的 /Maps 数据流：{error}",
                        Path::new(&path).display()
                    ),
                )
            })?;
            let (page_layout, page_layout_error) =
                match input::read_stream(&mut document, "/PageLayout") {
                    Ok(bytes) => (Some(bytes), None),
                    Err(error) if error.kind() == io::ErrorKind::NotFound => (None, None),
                    Err(error) => (None, Some(error)),
                };
            let (version, version_lines) = read_version_candidate(&mut document, &path);
            let mut report = mxd_maps::parse_mxd_streams_10_1_with_limits(
                &maps,
                page_layout.as_deref(),
                version.as_ref(),
                mxd_maps::MAX_MAP_COUNT,
                max_field_bytes,
            )?;
            if let Some(error) = page_layout_error {
                report
                    .diagnostics
                    .push(format!("无法读取 /PageLayout：{error}"));
            }
            match read_document_metadata(&mut document) {
                Ok(Some(metadata)) => report.diagnostics.push(format!(
                    "/Metadata：{}；相对路径标志 {}",
                    metadata.version.map_or_else(
                        || "旧式无版本头".to_string(),
                        |version| format!("对象版本 {version}")
                    ),
                    metadata.relative_paths.map_or("缺省", |value| {
                        if value { "启用" } else { "禁用" }
                    })
                )),
                Ok(None) => {}
                Err(error) => report.diagnostics.push(format!("{error}")),
            }
            // /Version 识别候选并入报告与输出：复用 version 命令的识别逻辑；
            // /Version 缺失或识别失败按同样诊断输出，不使 parse 失败。
            report.version_candidates = version_lines;
            let mut output = io::BufWriter::new(io::stdout().lock());
            writeln!(output, "Document: {}", Path::new(&path).display())?;
            writeln!(output, "Stream /Maps: {} bytes", maps.len())?;
            for line in &report.version_candidates {
                writeln!(output, "{line}")?;
            }
            writeln!(output, "Frame count candidate: {}", report.count)?;
            if let Some(list) = &report.layer_list {
                writeln!(output, "Layer count candidate: {}", list.count)?;
                for entry in &list.entries {
                    writeln!(
                        output,
                        "Layer entry {}/{}: {}",
                        entry.index + 1,
                        list.count,
                        entry.describe()
                    )?;
                }
                // 活动图层索引放报告不放模型；候选观察，未经目标软件验证。
                match list.active_index {
                    Some(index) => writeln!(output, "Active layer index: {index}")?,
                    None => writeln!(
                        output,
                        "Active layer index: none（图层列表中途停止，见诊断）"
                    )?,
                }
            }
            for frame in &report.map.frames {
                write!(
                    output,
                    "Frame: name={:?} secondary_name={:?} crs=",
                    frame.name, frame.secondary_name
                )?;
                match &frame.crs {
                    Some(crs) => writeln!(output, "WKT {} bytes", crs.definition.len())?,
                    None => writeln!(output, "none")?,
                }
                if let Some(crs) = &frame.crs {
                    writeln!(output, "CRS definition: {}", crs.definition)?;
                }
                match &frame.extent {
                    Some(extent) => writeln!(
                        output,
                        "Extent: xmin={} ymin={} xmax={} ymax={}",
                        extent.xmin, extent.ymin, extent.xmax, extent.ymax
                    )?,
                    None => writeln!(output, "Extent: none（后缀未到达 WKSEnvelope，见诊断）")?,
                }
                for unknown in &frame.unknown_fields {
                    writeln!(
                        output,
                        "Unknown: stream={} offset=0x{:x} bytes={}",
                        unknown.stream,
                        unknown.offset,
                        unknown.bytes.len()
                    )?;
                }
            }
            for unknown in &report.map.unknown_fields {
                writeln!(
                    output,
                    "Unknown: stream={} offset=0x{:x} bytes={}",
                    unknown.stream,
                    unknown.offset,
                    unknown.bytes.len()
                )?;
            }
            for note in &report.diagnostics {
                writeln!(output, "Note: {note}")?;
            }
            return output.flush();
        }
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: mxd2qgz parse <file.mxd> [--max-field-bytes <bytes>]",
        ));
    }
    if !matches!(
        command.as_deref().and_then(|s| s.to_str()),
        Some("inspect" | "strings")
    ) || path.is_none()
        || args.next().is_some()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: mxd2qgz <inspect|strings> <file.mxd> | version <file.mxd> | parse <file.mxd> [--max-field-bytes <bytes>] | convert <file.mxd> <output.qgs|qgz> | compare <first.mxd> <second.mxd> <stream> | extract <file.mxd> <stream> <output> | hex <file.mxd> <stream> <offset> <length>",
        ));
    }
    let path = Path::new(path.as_ref().unwrap());
    let mut document = cfb::open(path)?;
    let mut output = io::BufWriter::new(io::stdout().lock());
    if command.as_deref() == Some(std::ffi::OsStr::new("strings")) {
        let bytes = input::read_stream(&mut document, "/Maps")?;
        writeln!(
            output,
            "UTF-16LE candidates in /Maps (offsets are relative to the stream):"
        )?;
        for (offset, value) in utf16_candidates(&bytes) {
            writeln!(output, "0x{offset:08x}  {value}")?;
        }
        return output.flush();
    }
    writeln!(output, "Document: {}", path.display())?;
    for entry in document.walk().filter(|entry| entry.is_stream()) {
        writeln!(output, "{:>10}  {}", entry.len(), entry.path().display())?;
    }
    output.flush()
}

/// 读取并识别 /Metadata，供 parse 诊断与 convert 的 document 动态文本求值。
///
/// 流缺失时返回 `Ok(None)`；超过限额或布局不唯一、无法匹配时返回错误，
/// 由调用方决定是否转为诊断，不使转换本身失败。
fn read_document_metadata<F: Read + Seek>(
    document: &mut cfb::CompoundFile<F>,
) -> io::Result<Option<DocumentMetadata10_1>> {
    let stream = match document.open_stream("/Metadata") {
        Ok(stream) => stream,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(io::Error::new(
                error.kind(),
                format!("无法打开 /Metadata：{error}"),
            ));
        }
    };
    // Versioned 布局至多 12 个字符串，另加定长字段和长度前缀；按 14 个字段留出余量。
    const MAX_METADATA_BYTES: usize = 14 * mxd_maps::MAX_FIELD_BYTES;
    let mut bytes = Vec::new();
    stream
        .take((MAX_METADATA_BYTES + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|error| io::Error::new(error.kind(), format!("无法读取 /Metadata：{error}")))?;
    if bytes.len() > MAX_METADATA_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "无法读取 /Metadata：Metadata 流超过读取限额",
        ));
    }
    detect_document_metadata_10_1(&bytes, mxd_maps::MAX_FIELD_BYTES)
        .map(Some)
        .map_err(|error| io::Error::new(error.kind(), format!("无法解析 /Metadata：{error}")))
}

/// 读取 /Version 并按 version 命令的识别逻辑生成候选摘要行，供 parse 命令
/// 并入报告与输出。
///
/// /Version 缺失或识别失败按 version 命令同样的诊断措辞输出（缺失时附
/// parse 不因此失败的说明），全部结果都是候选，未经目标软件验证。
fn read_version_candidate<F: Read + Seek>(
    document: &mut cfb::CompoundFile<F>,
    path: &std::ffi::OsStr,
) -> (Option<mxd_version::MxdVersionReport>, Vec<String>) {
    let displayed = Path::new(path).display();
    match input::read_stream(document, "/Version") {
        Ok(bytes) => match mxd_version::identify_version(&bytes) {
            Ok(report) => {
                let mut lines = vec![
                    format!("Version candidate: {:?}", report.text),
                    format!("Version branch: {}", report.branch.description()),
                    format!(
                        "Version compatibility short: {}",
                        report.compatibility_short
                    ),
                ];
                match report.object_count {
                    Some(count) => lines.push(format!("Version object count: {count}")),
                    None => lines.push("Version object count: none".to_string()),
                }
                match report.candidate_save_index {
                    Some(index) => lines.push(format!("Version save index candidate: {index}")),
                    None => lines.push("Version save index candidate: none".to_string()),
                }
                lines.push(format!(
                    "Version remaining bytes: {}",
                    report.remaining_bytes
                ));
                lines.push(format!("Version note: {}", report.note));
                (Some(report), lines)
            }
            Err(error) => (
                None,
                vec![format!("Version candidate: 识别失败（{error}）")],
            ),
        },
        Err(error) => (
            None,
            vec![format!(
                "Version candidate: 无法读取 {displayed} 的 /Version 数据流：{error}\
                 （parse 不因此失败）"
            )],
        ),
    }
}

// Compare equal stream offsets, including any unmatched tail. Ranges are half-open.
fn differing_ranges(left: &[u8], right: &[u8]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = None;
    for offset in 0..left.len().max(right.len()) {
        if left.get(offset) != right.get(offset) {
            start.get_or_insert(offset);
        } else if let Some(begin) = start.take() {
            ranges.push((begin, offset));
        }
    }
    if let Some(begin) = start {
        ranges.push((begin, left.len().max(right.len())));
    }
    ranges
}

fn parse_number(value: &std::ffi::OsStr) -> io::Result<usize> {
    let value = value
        .to_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid number"))?;
    let parsed = if let Some(hex) = value.strip_prefix("0x") {
        usize::from_str_radix(hex, 16)
    } else {
        value.parse()
    };
    parsed.map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid number"))
}

fn utf16_candidates(bytes: &[u8]) -> Vec<(usize, String)> {
    let mut result = Vec::new();
    for alignment in 0..2 {
        let mut start = alignment;
        let mut units = Vec::new();
        let mut offset = alignment;
        while offset < bytes.len().saturating_sub(1) {
            let unit = u16::from_le_bytes([bytes[offset], bytes[offset + 1]]);
            // Decode a surrogate pair as one scalar while retaining byte offsets.
            // An unpaired surrogate ends a candidate instead of inserting U+FFFD.
            let pair = if (0xd800..=0xdbff).contains(&unit) {
                bytes.get(offset + 2..).and_then(|tail| {
                    let low = u16::from_le_bytes(tail.get(..2)?.try_into().ok()?);
                    (0xdc00..=0xdfff).contains(&low).then_some(low)
                })
            } else {
                None
            };
            let scalar = pair.map_or(unit as u32, |low| {
                0x10000 + (((unit as u32 - 0xd800) << 10) | (low as u32 - 0xdc00))
            });
            let printable = char::from_u32(scalar)
                .is_some_and(|ch| (!ch.is_control() && !ch.is_whitespace()) || ch == ' ');
            if printable {
                if units.is_empty() {
                    start = offset;
                }
                units.push(unit);
                if let Some(low) = pair {
                    units.push(low);
                }
            } else {
                if units.len() >= 4 {
                    result.push((start, String::from_utf16_lossy(&units)));
                }
                units.clear();
            }
            offset += if pair.is_some() { 4 } else { 2 };
        }
        if units.len() >= 4 {
            result.push((start, String::from_utf16_lossy(&units)));
        }
    }
    result.sort_by_key(|(offset, _)| *offset);
    result
}

#[cfg(test)]
mod tests {
    use super::{differing_ranges, parse_number, utf16_candidates};

    #[test]
    fn compares_equal_offsets_and_unmatched_tails() {
        assert_eq!(differing_ranges(b"", b""), vec![]);
        assert_eq!(differing_ranges(b"abcd", b"abcd"), vec![]);
        assert_eq!(differing_ranges(b"abcd", b"axcyz"), vec![(1, 2), (3, 5)]);
        assert_eq!(differing_ranges(b"abc", b"a"), vec![(1, 3)]);
    }

    #[test]
    fn parses_decimal_and_hex_offsets() {
        assert_eq!(parse_number("0x10".as_ref()).unwrap(), 16);
        assert_eq!(parse_number("16".as_ref()).unwrap(), 16);
        assert!(parse_number("-1".as_ref()).is_err());
    }

    #[test]
    fn extracts_unicode_on_both_alignments_with_stream_offsets() {
        let mut data = vec![0];
        for c in "矢量2.gdb".encode_utf16() {
            data.extend_from_slice(&c.to_le_bytes());
        }
        data.extend_from_slice(&[0, 0]);
        assert!(utf16_candidates(&data).contains(&(1, "矢量2.gdb".into())));
    }

    #[test]
    fn candidates_preserve_surrogate_pairs_on_both_alignments() {
        for alignment in 0..2 {
            let mut data = vec![0; alignment];
            data.extend("地图😀图层".encode_utf16().flat_map(u16::to_le_bytes));
            data.extend_from_slice(&[0, 0, 0xff]);
            assert!(utf16_candidates(&data).contains(&(alignment, "地图😀图层".into())));
        }
    }

    #[test]
    fn malformed_surrogates_split_candidates_without_replacement() {
        for invalid in [vec![0xd800], vec![0xdc00], vec![0xd800, 0xd800]] {
            let units: Vec<u16> = "abcd"
                .encode_utf16()
                .chain(invalid)
                .chain("efgh".encode_utf16())
                .chain([0])
                .collect();
            let bytes: Vec<_> = units.iter().flat_map(|unit| unit.to_le_bytes()).collect();
            let candidates = utf16_candidates(&bytes);
            assert!(candidates.contains(&(0, "abcd".into())));
            assert!(candidates.contains(&((units.len() - 5) * 2, "efgh".into())));
            assert!(
                candidates
                    .iter()
                    .all(|(_, value)| !value.contains('\u{fffd}'))
            );
        }
        let mut bytes: Vec<_> = "abcd".encode_utf16().flat_map(u16::to_le_bytes).collect();
        bytes.extend_from_slice(&[0x00, 0xd8, 0xff]);
        assert!(utf16_candidates(&bytes).contains(&(0, "abcd".into())));
        assert!(utf16_candidates(&[]).is_empty());
        assert!(utf16_candidates(&[0xff]).is_empty());
    }
}
