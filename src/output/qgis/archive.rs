//! `.qgz` 归档：把 `project.qgs` 以 Deflate 压缩写入 zip 容器。

use std::io::{self, Seek, Write};
use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

pub(super) fn archive<W: Write + Seek>(sink: W, xml: &str) -> io::Result<()> {
    let mut zip = ZipWriter::new(sink);
    zip.start_file(
        "project.qgs",
        SimpleFileOptions::default().compression_method(CompressionMethod::Deflated),
    )
    .map_err(io::Error::other)?;
    zip.write_all(xml.as_bytes())?;
    zip.finish().map_err(io::Error::other)?;
    Ok(())
}
