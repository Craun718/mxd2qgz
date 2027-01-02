//! 图层树与单个 `maplayer` 写出：解析数据源 URI、写坐标系与范围、挂接
//! 渲染器与标注，并把未转换项归入诊断。

use super::frames::split_diagnostic;
use super::sources::source_availability;
use super::xml::{checked, original_properties, write_extent, xml};
use super::{Builder, invalid};
use crate::model::*;
use crate::output::source_path;
use std::fmt::Write as _;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LayerKind {
    Vector,
    Raster,
}

impl Builder<'_> {
    /// 写出完整图层树，仅把自身和所有父组均可见的叶图层追加到 `layer_refs`。
    ///
    /// `degrade` 为真（未选框）时，无法构造数据源的叶图层不中断整个工程：
    /// 回滚该图层失败前已写入的输出与诊断，改以 `source=""` 的占位条目保留
    /// 层级并计入返回的占位数；主画布沿用原规则直接报错。
    pub(super) fn nodes(
        &mut self,
        nodes: &[LayerNode],
        parent: &str,
        depth: usize,
        degrade: bool,
        parent_visible: bool,
    ) -> io::Result<(String, usize)> {
        if depth > 128 {
            return Err(invalid("图层树嵌套超过 128 层"));
        }
        let mut tree = String::new();
        let mut degraded = 0usize;
        for (index, node) in nodes.iter().enumerate() {
            let id = format!("{parent}_{index}");
            match node {
                LayerNode::Group(group) => {
                    self.unknown(&group.unknown_fields, &id);
                    write!(
                        tree,
                        "<layer-tree-group name=\"{}\" checked=\"{}\" expanded=\"1\">",
                        xml(&group.name)?,
                        checked(group.visible)
                    )
                    .unwrap();
                    let child_degrade = degrade || group.degrade_unwritable_children;
                    let (inner, inner_degraded) = self.nodes(
                        &group.children,
                        &id,
                        depth + 1,
                        child_degrade,
                        parent_visible && group.visible,
                    )?;
                    tree.push_str(&inner);
                    degraded += inner_degraded;
                    tree.push_str("</layer-tree-group>");
                }
                LayerNode::Layer(layer) => {
                    self.layer_count += 1;
                    if self.layer_count > 100_000 {
                        return Err(invalid("图层数超过 100000"));
                    }
                    // 失败回滚点：`layer()` 可能在中途已写入警告、半个 maplayer
                    // 或已登记的侧车图片。
                    let checkpoint = (self.layers.len(), self.diagnostics.len(), self.images.len());
                    let (path, provider) = match self.layer(layer, &id) {
                        Ok(resolved) => resolved,
                        Err(error) if degrade => {
                            self.layers.truncate(checkpoint.0);
                            self.diagnostics.truncate(checkpoint.1);
                            self.images.truncate(checkpoint.2);
                            self.layer_count -= 1;
                            degraded += 1;
                            self.warn_owned(
                                "frame-layer-degraded",
                                &layer_location(&id, layer.source_offset),
                                format!("图层无法写出，按保留策略仅保留占位条目：{error}"),
                            );
                            let provider = match layer.kind {
                                crate::model::LayerKind::Vector => "ogr",
                                crate::model::LayerKind::Raster => "gdal",
                            };
                            write!(tree, "<layer-tree-layer id=\"{id}\" name=\"{}\" checked=\"{}\" expanded=\"1\" providerKey=\"{provider}\" source=\"\"/>", xml(&layer.name)?, checked(layer.visible)).unwrap();
                            continue;
                        }
                        Err(error) => return Err(error),
                    };
                    write!(tree, "<layer-tree-layer id=\"{id}\" name=\"{}\" checked=\"{}\" expanded=\"1\" providerKey=\"{provider}\" source=\"{}\"/>", xml(&layer.name)?, checked(layer.visible), xml(&path)?).unwrap();
                    if parent_visible && layer.visible {
                        self.layer_refs
                            .push(crate::output::qgis_frames::FrameLayerRef {
                                id,
                                name: layer.name.clone(),
                                provider,
                                source: path,
                            });
                    }
                }
            }
        }
        Ok((tree, degraded))
    }

    fn layer(&mut self, layer: &Layer, id: &str) -> io::Result<(String, &'static str)> {
        let location = layer_location(id, layer.source_offset);
        self.unknown(&layer.unknown_fields, &location);
        let source = layer
            .source
            .as_ref()
            .ok_or_else(|| invalid(format!("{location}: 缺少数据源")))?;
        self.unknown(&source.unknown_fields, &location);
        let dataset_name = source.connection.as_deref().filter(|s| !s.is_empty());
        let availability = source_availability(source);
        let path = source.path.as_deref().ok_or_else(|| {
            invalid(format!(
                "{id}: 缺少路径（{availability}），无法构造数据源 URI"
            ))
        })?;
        let kind = match layer.kind {
            crate::model::LayerKind::Vector => LayerKind::Vector,
            crate::model::LayerKind::Raster => LayerKind::Raster,
        };
        // 工作空间工厂命中已知类型时，按「工作空间 + 数据集名」构造 QGIS URI。
        if let Some(factory) = source.workspace_factory {
            let uri = self.workspace_uri(path, dataset_name, factory, &location, &availability)?;
            let provider = match kind {
                LayerKind::Vector => "ogr",
                LayerKind::Raster => "gdal",
            };
            self.write_maplayer(layer, id, &uri, provider, kind)?;
            return Ok((uri, provider));
        }
        if dataset_name.is_some() {
            return Err(invalid(format!(
                "{location}: 有数据集名但没有已知工作空间工厂，无法确定数据源 URI（{availability}）"
            )));
        }
        if source.connection.as_ref().is_some_and(|s| !s.is_empty()) {
            return Err(invalid(format!(
                "{location}: 不支持连接字符串，不能将其当作 Shapefile 路径"
            )));
        }
        if source
            .provider
            .as_ref()
            .is_some_and(|p| !p.eq_ignore_ascii_case("ogr") && !p.eq_ignore_ascii_case("shapefile"))
        {
            return Err(invalid(format!("{location}: 不支持的数据提供者")));
        }
        if !path.to_ascii_lowercase().ends_with(".shp") {
            return Err(invalid(format!("{location}: 仅支持 Shapefile 路径")));
        }
        let resolved =
            source_path::resolve(path, &self.options.source_directory, self.output_directory)?;
        if resolved.foreign {
            self.warn(
                "foreign-path",
                &location,
                "保留异平台绝对路径，无法在本机验证或承诺可加载；需在目标平台检查或重定位",
            );
        } else {
            let path = Path::new(&resolved.absolute);
            if !path.is_file() {
                self.warn(
                    "missing-source",
                    &location,
                    "Shapefile 主文件不存在，仍保留图层与断链路径",
                );
            } else if !path.with_extension("shx").is_file() || !path.with_extension("dbf").is_file()
            {
                self.warn(
                    "missing-sidecar",
                    &location,
                    "未找到同名小写 shx/dbf，数据完整性需由 QGIS 检查",
                );
            }
        }
        self.write_maplayer(layer, id, &resolved.qgis, "ogr", kind)?;
        Ok((resolved.qgis, "ogr"))
    }

    fn write_maplayer(
        &mut self,
        layer: &Layer,
        id: &str,
        uri: &str,
        provider: &str,
        kind: LayerKind,
    ) -> io::Result<()> {
        // 未转换或近似转换的诊断带上源图层条目偏移，便于回到 MXD 定位对象。
        let location = layer_location(id, layer.source_offset);
        let (srs, known) = self.crs(layer.crs.as_ref(), id)?;
        let extent = self.extent(layer.extent, known, id)?;
        let kind_name = match kind {
            LayerKind::Vector => "vector",
            LayerKind::Raster => "raster",
        };
        // 标注与矢量渲染器只对矢量图层有意义；栅格渲染器另走 `raster_drawing`。
        let labeling = match (kind, &layer.labeling) {
            (LayerKind::Vector, Some(labeling)) => {
                let (xml, diagnostics) = crate::output::qgis_labels::labeling_xml(labeling)
                    .map_err(|items| {
                        invalid(format!("{id}: 标注配置无法写出：{}", items.join("；")))
                    })?;
                for diagnostic in diagnostics {
                    let (code, message) = split_diagnostic(&diagnostic);
                    self.warn_owned(code, &location, message);
                }
                xml
            }
            _ => None,
        };
        let labels_enabled = if labeling.is_some() { "1" } else { "0" };
        write!(self.layers, "<maplayer type=\"{kind_name}\" hasScaleBasedVisibilityFlag=\"0\" labelsEnabled=\"{labels_enabled}\"><id>{id}</id><datasource>{}</datasource><layername>{}</layername><srs>{srs}</srs><provider encoding=\"\">{provider}</provider>", xml(uri)?, xml(&layer.name)?).unwrap();
        if let Some(e) = extent {
            write_extent(&mut self.layers, e);
        }
        if let Some(drawing) = &layer.drawing {
            for note in &drawing.notes {
                // 投影层用「code: 说明」标出可独立归类的缺口（如图片符号
                // 未转换）；其余说明仍归入 drawing-incomplete。
                let (code, message) = split_diagnostic(&note.reason);
                if code == "style-diagnostic" {
                    self.warn_owned(
                        "drawing-incomplete",
                        &location,
                        format!("绘制描述含未闭合位置 0x{:x}：{}", note.offset, note.reason),
                    );
                } else {
                    self.warn_owned(code, &location, format!("绘制描述：{message}"));
                }
            }
            let rendered = crate::output::qgis_renderers::renderer_xml_with_images(
                &drawing.renderer,
                &mut self.images,
            )
            .map_err(|items| invalid(format!("{id}: 渲染器无法写出：{}", items.join("；"))))?;
            for diagnostic in rendered.diagnostics {
                let (code, message) = split_diagnostic(&diagnostic);
                self.warn_owned(code, &location, message);
            }
            self.layers.push_str(&rendered.xml);
        } else if let Some(raster_drawing) = &layer.raster_drawing {
            for note in &raster_drawing.notes {
                // 与矢量绘制描述相同：已登记的 `code: 说明` 归入静态码，
                // 其余说明保留原文并归入 drawing-incomplete。
                let (code, message) = split_diagnostic(note);
                if code == "style-diagnostic" {
                    self.warn_owned(
                        "drawing-incomplete",
                        &location,
                        format!("栅格绘制描述：{note}"),
                    );
                } else {
                    self.warn_owned(code, &location, format!("栅格绘制描述：{message}"));
                }
            }
            let rendered = crate::output::qgis_raster::raster_renderer_xml_with_diagnostics(
                &raster_drawing.renderer,
            )
            .map_err(|items| invalid(format!("{id}: 栅格渲染器无法写出：{}", items.join("；"))))?;
            for diagnostic in rendered.diagnostics {
                let (code, message) = split_diagnostic(&diagnostic);
                self.warn_owned(code, &location, message);
            }
            self.layers.push_str(&rendered.xml);
        } else {
            if kind == LayerKind::Raster {
                self.warn(
                    "raster-renderer-unconverted",
                    &location,
                    "模型没有该栅格图层的渲染描述（渲染器未识别、未闭合或类别绑定未映射），\
                     由 QGIS 采用默认样式；未还原源外观",
                );
            } else {
                self.warn(
                    "default-style",
                    &location,
                    "模型没有该图层的绘制描述，由 QGIS 采用默认样式；未还原源外观",
                );
            }
        }
        if let Some(labeling) = labeling {
            self.layers.push_str(&labeling);
        }
        write!(
            self.layers,
            "<customproperties><Option type=\"Map\">{}</Option></customproperties></maplayer>",
            original_properties(layer.crs.as_ref(), layer.extent)?
        )
        .unwrap();
        Ok(())
    }
}

/// 诊断位置：图层 id 加源条目偏移（已知时）。
pub(super) fn layer_location(id: &str, source_offset: Option<u64>) -> String {
    match source_offset {
        Some(offset) => format!("{id}@0x{offset:x}"),
        None => id.to_owned(),
    }
}
