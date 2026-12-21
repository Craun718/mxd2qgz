//! 图片标记符号的侧车图片：`imageFile` 只接受文件路径，内嵌图像字节须在
//! 发布工程前写到 `{输出文件主干}_images/`。QGIS 4.4.0 实测：相对路径在
//! QGS 与 QGZ 中都按工程文件所在目录解析。
//!
//! 每张图片先写同目录临时文件再重命名，避免半截文件；任一步失败都清理
//! 本次写入的图片与本次新建的目录，不留下引用缺失图片的工程。

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// 本次写出的侧车图片：文件与本次新建的目录，供失败时清理。
#[derive(Debug, Default)]
pub(super) struct SidecarImages {
    files: Vec<PathBuf>,
    /// 本次新建的目录（父目录→子目录顺序）；失败时逆序删除空目录。
    created_directories: Vec<PathBuf>,
}

impl SidecarImages {
    /// 清理本次写入的文件，再逆序删除本次新建且已空的目录。已存在的目录
    /// 不动：覆盖已有工程时其中可能有未被本次覆盖的其他文件。
    pub(super) fn cleanup(&self) {
        for file in &self.files {
            let _ = fs::remove_file(file);
        }
        for directory in self.created_directories.iter().rev() {
            let _ = fs::remove_dir(directory);
        }
    }
}

/// 把侧车图片写到 `parent` 下的相对路径（`目录/文件名`，分隔符为 `/`）。
pub(super) fn write_sidecar_images(
    parent: &Path,
    images: &[(String, Vec<u8>)],
) -> io::Result<SidecarImages> {
    let mut written = SidecarImages::default();
    for (relative, bytes) in images {
        if let Err(error) = write_sidecar_image(parent, relative, bytes, &mut written) {
            written.cleanup();
            return Err(error);
        }
    }
    Ok(written)
}

fn write_sidecar_image(
    parent: &Path,
    relative: &str,
    bytes: &[u8],
    written: &mut SidecarImages,
) -> io::Result<()> {
    let target = parent.join(relative);
    let directory = target
        .parent()
        .filter(|directory| !directory.as_os_str().is_empty())
        .map(Path::to_path_buf)
        .unwrap_or_else(|| parent.to_path_buf());
    // 目录已存在时沿用：清理只删本次写入的文件与本次新建的目录，不动
    // 目录内的其他内容。
    if !directory.exists() {
        // 逐级创建并记录，失败清理时只删除本次新建的那几级。
        let mut missing = Vec::new();
        let mut cursor = directory.as_path();
        while !cursor.exists() {
            missing.push(cursor.to_path_buf());
            match cursor.parent() {
                Some(parent) if !parent.as_os_str().is_empty() => cursor = parent,
                _ => break,
            }
        }
        for path in missing.iter().rev() {
            fs::create_dir(path)?;
            written.created_directories.push(path.clone());
        }
    }
    let mut temporary = tempfile::Builder::new()
        .prefix(".mxd2qgz-image-")
        .tempfile_in(&directory)?;
    temporary.write_all(bytes)?;
    temporary.as_file().sync_all()?;
    temporary.persist(&target).map_err(|error| error.error)?;
    written.files.push(target);
    Ok(())
}
