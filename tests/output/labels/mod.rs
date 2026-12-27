//! QGIS 标注写出的子目录模块：放置属性、文字颜色与光晕、背景与引线、
//! 查询条件。各文件之间通过 `super::qgis_labels::` 复用合成工程与 XML 助手。

mod qgis_label_background;
mod qgis_label_style;
mod qgis_label_where;
mod qgis_labels;
