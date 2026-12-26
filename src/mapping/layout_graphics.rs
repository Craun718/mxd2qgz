//! 布局图形元素（MarkerElement、LineElement、PolygonElement）的投影。
//!
//! 几何保留源页面单位、左下原点、Y 向上，由写出层统一换算为 QGIS 毫米与
//! 左上原点。三类元素均复用 [`super::style_projection::project_symbol`]，并按
//! 目标布局项维度校验符号层；维度不匹配或符号不可投影时降级为无符号并输出
//! 诊断，不静默丢弃元素。

use super::layout_projection::{LayoutNote, describe_symbol_layers, is_fill_symbol, point_xy};
use super::style_projection::project_symbol;
use crate::model::{LayoutItem, MarkerItem, PolygonItem, PolylineItem, Symbol, SymbolLayer};
use crate::objects::element_body::{
    GeometrySlot10_1, LineOrPolygonElementBody10_1, MarkerElementBody10_1, PointSlot10_1,
};
use crate::objects::geometry::ShapeRecord10_1;

/// 标记元素投影为 [`LayoutItem::Marker`]。
pub(super) fn project_marker(
    key: Option<u32>,
    body: &MarkerElementBody10_1,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let (x, y) = match &body.geometry {
        PointSlot10_1::Point(point) => match point_xy(point) {
            Some(coords) => coords,
            None => {
                notes.push(LayoutNote {
                    key,
                    reason: "标记元素 Point 几何没有有限坐标，未投影".to_owned(),
                });
                return;
            }
        },
        PointSlot10_1::Null => {
            notes.push(LayoutNote {
                key,
                reason: "标记元素几何槽为空，未投影".to_owned(),
            });
            return;
        }
        PointSlot10_1::BackReference { key: ref_key, .. } => {
            notes.push(LayoutNote {
                key,
                reason: format!("标记元素几何槽为回引（键 {ref_key}），体不在本槽，未投影"),
            });
            return;
        }
    };
    let symbol = project_typed_symbol(
        key,
        &body.symbol,
        is_marker_symbol,
        "标记",
        "点",
        "layout-marker-symbol-partial",
        "layout-marker-symbol-unavailable",
        notes,
    );
    let name = body
        .properties
        .as_ref()
        .map(|properties| properties.name.clone())
        .unwrap_or_default();
    items.push(LayoutItem::Marker(MarkerItem { name, x, y, symbol }));
}

/// 折线元素投影为 [`LayoutItem::Polyline`]。
pub(super) fn project_line(
    key: Option<u32>,
    body: &LineOrPolygonElementBody10_1,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let record = match &body.geometry {
        GeometrySlot10_1::Polyline(polyline) => &polyline.record,
        GeometrySlot10_1::Null => {
            notes.push(LayoutNote {
                key,
                reason: "折线元素几何槽为空，未投影".to_owned(),
            });
            return;
        }
        GeometrySlot10_1::BackReference { key: ref_key, .. } => {
            notes.push(LayoutNote {
                key,
                reason: format!("折线元素几何槽为回引（键 {ref_key}），体不在本槽，未投影"),
            });
            return;
        }
        _ => {
            notes.push(LayoutNote {
                key,
                reason: "折线元素几何槽不是 Polyline，未投影".to_owned(),
            });
            return;
        }
    };
    let (points, multi_path) = first_part_points(record);
    if multi_path {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "折线元素含 {} 条路径，QGIS QgsLayoutItemPolyline 只支持单路径，仅保留首条",
                record.path_starts.len()
            ),
        });
    }
    if points.len() < 2 {
        notes.push(LayoutNote {
            key,
            reason: "折线元素首条路径的有效有限节点少于 2 个，未投影".to_owned(),
        });
        return;
    }
    let symbol = project_typed_symbol(
        key,
        &body.symbol,
        is_line_symbol,
        "折线",
        "线",
        "layout-polyline-symbol-partial",
        "layout-polyline-symbol-unavailable",
        notes,
    );
    let name = body
        .properties
        .as_ref()
        .map(|properties| properties.name.clone())
        .unwrap_or_default();
    items.push(LayoutItem::Polyline(PolylineItem {
        name,
        points,
        symbol,
    }));
}

/// 多边形元素投影为 [`LayoutItem::Polygon`]。
pub(super) fn project_polygon(
    key: Option<u32>,
    body: &LineOrPolygonElementBody10_1,
    items: &mut Vec<LayoutItem>,
    notes: &mut Vec<LayoutNote>,
) {
    let record = match &body.geometry {
        GeometrySlot10_1::Polygon(polygon) => &polygon.record,
        GeometrySlot10_1::Null => {
            notes.push(LayoutNote {
                key,
                reason: "多边形元素几何槽为空，未投影".to_owned(),
            });
            return;
        }
        GeometrySlot10_1::BackReference { key: ref_key, .. } => {
            notes.push(LayoutNote {
                key,
                reason: format!("多边形元素几何槽为回引（键 {ref_key}），体不在本槽，未投影"),
            });
            return;
        }
        _ => {
            notes.push(LayoutNote {
                key,
                reason: "多边形元素几何槽不是 Polygon，未投影".to_owned(),
            });
            return;
        }
    };
    let (mut points, multi_ring) = first_part_points(record);
    if multi_ring {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "多边形元素含 {} 个环，QGIS QgsLayoutItemPolygon 只支持单环，仅保留首环",
                record.path_starts.len()
            ),
        });
    }
    // QGIS 多边形项自动闭合首尾节点，去掉与首点完全重合的闭合末点。
    if points.len() > 3 && points.first() == points.last() {
        points.pop();
    }
    if points.len() < 3 {
        notes.push(LayoutNote {
            key,
            reason: "多边形元素首环的有效有限节点少于 3 个，未投影".to_owned(),
        });
        return;
    }
    let symbol = project_typed_symbol(
        key,
        &body.symbol,
        is_fill_symbol,
        "多边形",
        "填充",
        "layout-polygon-symbol-partial",
        "layout-polygon-symbol-unavailable",
        notes,
    );
    let name = body
        .properties
        .as_ref()
        .map(|properties| properties.name.clone())
        .unwrap_or_default();
    items.push(LayoutItem::Polygon(PolygonItem {
        name,
        points,
        symbol,
    }));
}

/// 按 `path_starts` 提取首条路径/首环的有限坐标，并返回是否还有后续路径/环。
fn first_part_points(record: &ShapeRecord10_1) -> (Vec<[f64; 2]>, bool) {
    let total = record.points.len();
    let multi = record.path_starts.len() > 1;
    let (start, end) = match record.path_starts.as_slice() {
        [] => (0, total),
        [first] => ((*first as usize).min(total), total),
        [first, second, ..] => ((*first as usize).min(total), (*second as usize).min(total)),
    };
    let slice = if start <= end {
        &record.points[start..end]
    } else {
        &[]
    };
    let points = slice
        .iter()
        .copied()
        .filter(|[x, y]| x.is_finite() && y.is_finite())
        .collect();
    (points, multi)
}

#[allow(clippy::too_many_arguments)]
fn project_typed_symbol(
    key: Option<u32>,
    slot: &crate::objects::display_symbol::SymbolSlotFull10_1,
    dimension_ok: fn(&Symbol) -> bool,
    element_label: &str,
    expected_label: &str,
    partial_code: &str,
    unavailable_code: &str,
    notes: &mut Vec<LayoutNote>,
) -> Option<Symbol> {
    let mut symbol_notes = Vec::new();
    let symbol = project_symbol(slot, &mut symbol_notes);
    for reason in symbol_notes {
        notes.push(LayoutNote {
            key,
            reason: format!("{partial_code}: {element_label}符号未完整投影：{reason}"),
        });
    }
    match symbol {
        Some(symbol) if dimension_ok(&symbol) => Some(symbol),
        Some(symbol) => {
            notes.push(LayoutNote {
                key,
                reason: format!(
                    "{unavailable_code}: {element_label}符号槽投影为非{expected_label}符号（{}），\
                     写出时使用默认回退符号",
                    describe_symbol_layers(&symbol)
                ),
            });
            None
        }
        None => {
            notes.push(LayoutNote {
                key,
                reason: format!(
                    "{unavailable_code}: {element_label}符号槽为空或体不可投影，写出时使用默认回退符号"
                ),
            });
            None
        }
    }
}

/// 符号是否只含点标记层（允许跳过 `Unsupported`，但至少含一个可写出层）。
fn is_marker_symbol(symbol: &Symbol) -> bool {
    let mut supported = false;
    for layer in &symbol.layers {
        match layer {
            SymbolLayer::Marker(_)
            | SymbolLayer::FontMarker(_)
            | SymbolLayer::Picture(_)
            | SymbolLayer::ArrowMarker(_) => supported = true,
            SymbolLayer::Unsupported { .. } => {}
            _ => return false,
        }
    }
    supported
}

/// 符号是否只含线层（允许跳过 `Unsupported`，但至少含一个可写出层）。
fn is_line_symbol(symbol: &Symbol) -> bool {
    let mut supported = false;
    for layer in &symbol.layers {
        match layer {
            SymbolLayer::Line(_)
            | SymbolLayer::PictureLine(_)
            | SymbolLayer::CartographicLine(_)
            | SymbolLayer::MarkerLine(_)
            | SymbolLayer::HashLine(_) => supported = true,
            SymbolLayer::Unsupported { .. } => {}
            _ => return false,
        }
    }
    supported
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Color, FillSymbol, LineSymbol, MarkerSymbol};

    fn red() -> Color {
        Color::Rgb {
            r: 255,
            g: 0,
            b: 0,
            alpha: 255,
        }
    }

    fn marker_sym() -> Symbol {
        Symbol {
            layers: vec![SymbolLayer::Marker(MarkerSymbol {
                color: red(),
                size: 4.0,
                style: 0,
                angle: 0.0,
                x_offset: 0.0,
                y_offset: 0.0,
                outline_width: None,
                outline_color: None,
            })],
        }
    }

    fn line_sym() -> Symbol {
        Symbol {
            layers: vec![SymbolLayer::Line(LineSymbol {
                color: red(),
                width: 1.0,
                style: 0,
            })],
        }
    }

    fn fill_sym() -> Symbol {
        Symbol {
            layers: vec![SymbolLayer::Fill(FillSymbol {
                color: red(),
                style: 0,
                outline: None,
            })],
        }
    }

    #[test]
    fn symbol_dimension_predicates_reject_mismatched_layers() {
        assert!(is_marker_symbol(&marker_sym()));
        assert!(!is_marker_symbol(&line_sym()));
        assert!(!is_marker_symbol(&fill_sym()));

        assert!(is_line_symbol(&line_sym()));
        assert!(!is_line_symbol(&marker_sym()));
        assert!(!is_line_symbol(&fill_sym()));

        assert!(is_fill_symbol(&fill_sym()));
        assert!(!is_fill_symbol(&marker_sym()));
        assert!(!is_fill_symbol(&line_sym()));
    }
}
