//! 多数据框写出与诊断码登记：所有数据框都生成真实图层，未选框包进未勾选
//! 组；子模块的 `code: 说明` 形式诊断在此映射为静态诊断码。

use super::{Builder, Diagnostic, invalid};
use crate::model::{DataFrame, Map};
use std::io;

/// 按模型计算数据框全部叶图层的工程 id，规则与写出层一致。
pub fn frame_layer_ids(frame: &DataFrame, index: usize) -> Vec<String> {
    crate::output::qgis_frames::frame_layer_ids(frame, index)
}

/// 写出全部数据框的图层：选中框的树直接进入根图层树，未选框的树各自包进
/// 未勾选组并产生 `frame-not-selected` 诊断。返回根图层树 XML 与每个数据框
/// 的真实图层引用（按数据框序号；占位条目不计入，供布局地图项绑定）。
pub(super) fn write_frames(
    b: &mut Builder<'_>,
    map: &Map,
    selected_index: usize,
) -> io::Result<(String, Vec<Vec<crate::output::qgis_frames::FrameLayerRef>>)> {
    let mut tree = String::new();
    let mut frames = Vec::with_capacity(map.frames.len());
    for (index, frame) in map.frames.iter().enumerate() {
        b.layer_refs.clear();
        let diagnostic_start = b.diagnostics.len();
        let (frame_tree, degraded) = b.nodes(
            &frame.children,
            &crate::output::qgis_frames::frame_layer_prefix(index),
            0,
            index != selected_index,
        )?;
        let refs = std::mem::take(&mut b.layer_refs);
        if index == selected_index {
            tree.push_str(&frame_tree);
        } else {
            let (group, diagnostic) = crate::output::qgis_frames::unselected_frame_group_xml(
                frame,
                index,
                &frame_tree,
                degraded,
            )
            .map_err(invalid)?;
            tree.push_str(&group);
            let (code, message) = split_diagnostic(&diagnostic);
            // 框级汇总排在该框的图层诊断之前。
            b.diagnostics.insert(
                diagnostic_start,
                Diagnostic {
                    code,
                    location: "map".into(),
                    message,
                },
            );
        }
        frames.push(refs);
    }
    Ok((tree, frames))
}

/// 子模块的诊断形如 `code: 说明`；没有前缀时归入 `style-diagnostic`。
pub(super) fn split_diagnostic(diagnostic: &str) -> (&'static str, String) {
    match diagnostic.split_once(": ") {
        Some((code, message)) => {
            // 子模块的码必须在此登记，以保持 `code` 为静态字符串。
            let known = SUBMODULE_DIAGNOSTIC_CODES
                .iter()
                .position(|candidate| *candidate == code);
            match known {
                Some(index) => (SUBMODULE_DIAGNOSTIC_CODES[index], message.to_owned()),
                None => ("style-diagnostic", diagnostic.to_owned()),
            }
        }
        None => match SUBMODULE_DIAGNOSTIC_CODES
            .iter()
            .position(|candidate| *candidate == diagnostic)
        {
            // 符号写出层只给出码（如 `unknown-style`），没有说明文字；按
            // 登记的码归类，说明沿用码本身。
            Some(index) => (SUBMODULE_DIAGNOSTIC_CODES[index], diagnostic.to_owned()),
            None => ("style-diagnostic", diagnostic.to_owned()),
        },
    }
}

/// 子模块诊断码登记表；新增子模块诊断码时同步维护。
const SUBMODULE_DIAGNOSTIC_CODES: &[&str] = &[
    "unsupported-color",
    "unknown-style",
    "invalid-number",
    "font-marker-character-unavailable",
    "font-marker-font-unavailable",
    "font-marker-style-partial",
    "picture-symbol-unconverted",
    "picture-symbol-format-unsupported",
    "picture-symbol-path-unconverted",
    "picture-symbol-path-ignored",
    "picture-symbol-effect-unconverted",
    "picture-symbol-size-invalid",
    "picture-fill-size-assumed",
    "picture-fill-size-unavailable",
    "picture-fill-geometry-invalid",
    "picture-fill-effect-unconverted",
    "picture-fill-size-invalid",
    "picture-fill-separation-unconverted",
    "picture-line-width-invalid",
    "picture-line-fill-partial",
    "gradient-fill-unconverted",
    "gradient-ramp-unconverted",
    "gradient-ramp-weight-assumed",
    "gradient-type-partial",
    "gradient-percentage-unconverted",
    "line-pattern-unconverted",
    "line-pattern-distance-invalid",
    "point-pattern-unconverted",
    "point-pattern-distance-invalid",
    "point-pattern-random-unconverted",
    "invalid-band",
    "invalid-breaks",
    "raster-stretch-unconverted",
    "raster-band-field-unresolved",
    "raster-classify-partial",
    "raster-unique-value-partial",
    "raster-unique-value-legacy",
    "raster-discrete-partial",
    "raster-discrete-index-approximate",
    "raster-discrete-effects-partial",
    "raster-discrete-effects-out-of-range",
    "mixed-symbol-dimensions",
    "labeling-disabled",
    "labeling-partial",
    "labeling-halo",
    "label-background-partial",
    "label-background-approximate",
    "label-callout-partial",
    "label-class-hidden",
    "font-unavailable",
    "font-name-unavailable",
    "font-size-invalid",
    "font-weight-unspecified",
    "font-weight-clamped",
    "font-charset",
    "expression-engine-unknown",
    "where-clause-unconverted",
    "labeling-placement-approximate",
    "labeling-scale-approximate",
    "labeling-placement-partial",
    "labeling-placement-units-unknown",
    "labeling-placement-clamped",
    "frame-not-selected",
    "frame-layer-degraded",
    "layout-page-unit-assumed",
    "layout-page-origin-assumed",
    "layout-page-unavailable",
    "layout-item-skipped",
    "layout-map-frame-crs-unavailable",
    "layout-map-frame-extent-unavailable",
    "layout-map-frame-index-unavailable",
    "layout-map-frame-not-selected",
    "layout-text-font-unavailable",
    "layout-text-font-name-unavailable",
    "layout-text-color-unavailable",
    "layout-item-outside-page",
    "layout-surround-partial",
    "layout-xml-invalid-char",
    "layout-picture-image-unavailable",
    "layout-rectangle-fill-partial",
    "layout-rectangle-fill-unavailable",
    "layout-ellipse-fill-partial",
    "layout-ellipse-fill-unavailable",
    "layout-marker-symbol-partial",
    "layout-marker-symbol-unavailable",
    "layout-polyline-symbol-partial",
    "layout-polyline-symbol-unavailable",
    "layout-polygon-symbol-partial",
    "layout-polygon-symbol-unavailable",
    "layout-item-rotation-assumed",
    "cartographic-line-unconverted",
    "cartographic-line-partial",
    "cartographic-line-style-invalid",
    "cartographic-line-template-unconverted",
    "cartographic-line-decoration-unconverted",
    "line-decoration-unconverted",
    "line-decoration-partial",
    "line-decoration-position-unconverted",
    "line-decoration-distance-unit-assumed",
    "marker-line-unconverted",
    "marker-line-partial",
    "marker-line-interval-invalid",
    "marker-line-pattern-unconverted",
    "marker-line-rotation-unconfirmed",
    "marker-line-placement-invalid",
    "marker-line-offset-invalid",
    "hash-line-unconverted",
    "hash-line-partial",
    "hash-line-stroke-partial",
    "hash-line-pattern-unconverted",
    "hash-line-interval-invalid",
    "hash-line-size-invalid",
    "arrow-marker-unconverted",
    "arrow-marker-partial",
    "arrow-marker-size-invalid",
    "arrow-marker-style-invalid",
    "dot-density-unconverted",
    "dot-density-partial",
    "dot-density-spacing-invalid",
    "dot-density-approximate",
    "dot-density-background-unavailable",
];
