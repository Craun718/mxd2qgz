//! 输出层集成测试：QGIS 工程写出、样式投影与 QGIS API 读回。

mod labels;
mod qgis;
mod qgis_frames;
mod qgis_hash_line;
mod qgis_layout;
mod qgis_layout_graphics;
mod qgis_layout_picture_shape;
mod qgis_layout_scale_title;
mod qgis_layout_surrounds;
mod qgis_line_decorations;
mod qgis_line_symbols;
mod qgis_pattern_fills;
mod qgis_picture_fills;
mod qgis_pictures;
mod qgis_raster;
mod qgis_raster_classify;
mod qgis_renderers;
mod qgis_sources;
mod qgis_symbols;
mod qgis_template_dash;
// `tests/output` 的直接子项已达 25 个上限，新增布局测试放在平级目录。
#[path = "../output_layout/mod.rs"]
mod layout_extra;
// `tests/output` 的直接子项已达 25 个上限，栅格显示参数测试放在平级目录。
#[path = "../output_raster/mod.rs"]
mod raster;
mod style_projection;
mod style_projection_color;
mod style_projection_sample;
mod symbol_layer_projection;

/// 串行化 QGIS Python API 子进程：并行的多个 QGIS 进程会争用内存与全局
/// 配置，导致进程在初始化阶段被杀（stdout/stderr 全空）。
pub(crate) static QGIS_API_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
