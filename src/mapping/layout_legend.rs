//! 布局图例（`Legend` 与 `LegendFormat`）到中间模型的投影。
//!
//! 字段顺序与单位依据 ArcMap 10.1 `Map.dll` 10.1.0.3035：
//! - `LegendFormat::Load` `0x793e0c50` 与属性 getter 对位见
//!   `docs/arcmap-10.1-legend-family.md`。
//! - 构造函数 `0x793dfe62..0x793dfeb7` 初始化 `TitleGap=8.0`、其余 8 个间距均为
//!   `5.0`、`DefaultPatchWidth=24.0`、`DefaultPatchHeight=12.0`，单位均为磅（pt）；
//!   `ShowTitle` 初值 `0xFFFF`（VARIANT_TRUE）。

use super::layout_projection::{LayoutNote, Placement};
use crate::maps::map_surround::{LegendFormatEntry10_1, LegendPrefix10_1};
use crate::model::{LayoutItem, LegendItem, LegendSpacing};

/// 过滤出有限且非负的间距值（磅 pt）。
fn non_negative_pt(value: f64) -> Option<f64> {
    (value.is_finite() && value >= 0.0).then_some(value)
}

/// 过滤出有限且严格为正的色块尺寸（磅 pt）。
fn positive_pt(value: f64) -> Option<f64> {
    (value.is_finite() && value > 0.0).then_some(value)
}

/// 将 `LegendPrefix10_1` 投影为 [`LegendItem`]。
pub(super) fn project_legend(
    key: u32,
    legend: &LegendPrefix10_1,
    name: String,
    placement: Placement,
    map_frame_index: Option<usize>,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let (show_title, spacing) = match &legend.legend_format {
        LegendFormatEntry10_1::Body(format) => {
            let show_title = Some(format.extra_short != 0);
            let d = &format.doubles;
            let spacing = LegendSpacing {
                title_gap_pt: non_negative_pt(d[0]),
                vertical_item_gap_pt: non_negative_pt(d[1]),
                horizontal_item_gap_pt: non_negative_pt(d[2]),
                layer_name_gap_pt: non_negative_pt(d[3]),
                group_gap_pt: non_negative_pt(d[4]),
                horizontal_patch_gap_pt: non_negative_pt(d[8]),
                default_patch_width_pt: positive_pt(d[9]),
                default_patch_height_pt: positive_pt(d[10]),
            };
            if format.extra_short != 0 && format.extra_short != 0xFFFF {
                notes.push(LayoutNote {
                    key: Some(key),
                    reason: format!(
                        "LegendFormat.ShowTitle 为非规范 VARIANT_BOOL 位模式 0x{:04x}，按非零=真处理",
                        format.extra_short
                    ),
                });
            }
            (show_title, Some(spacing))
        }
        LegendFormatEntry10_1::Null | LegendFormatEntry10_1::BackReference { .. } => (None, None),
    };
    items.push(LayoutItem::Legend(LegendItem {
        name,
        x: placement.x,
        y: placement.y,
        width: placement.width,
        height: placement.height,
        map_frame_index,
        title: Some(legend.title.clone()),
        show_title,
        spacing,
    }));
}
