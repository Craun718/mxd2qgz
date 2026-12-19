//! 图层后继字段、标注配置和地图对象槽位的诊断。

use crate::maps::map_object::ObjectSlot10_1;

/// 追加 FeatureLayer 后继字段段（+0x144 GUID 之后，第八轮闭合至 FieldInfo
/// 计数循环）的消费诊断；仅记录停止点与 FieldInfo 条目数，不解释语义。
pub(super) fn feature_layer_successor_note(
    prefix: &crate::layers::feature_layer::FeatureLayerPrefix10_1,
    entry_index: usize,
    diagnostics: &mut Vec<String>,
) {
    let Some(successor) = &prefix.successor else {
        return;
    };
    diagnostics.push(format!(
        "条目 {}：图层标注开关（IGeoFeatureLayer::DisplayAnnotation 原始值 {}）",
        entry_index + 1,
        successor.short_168,
    ));
    diagnostics.push(format!(
        "条目 {}：渲染器槽后的后继字段段已消费至 {:?} 停止（FieldInfo 循环声明 {} 条、\
         已消费 {} 条；IHyperlink 循环声明 {} 条、已消费 {} 条；+0x154 字符串 {:?} 不解释\
         语义），其后字节保留未知",
        entry_index + 1,
        successor.stop,
        successor.field_info_count,
        successor.field_infos.len(),
        successor.hyperlink_count,
        successor.hyperlinks.len(),
        successor.string_154,
    ));
    // ㊴ DisplayExpressionProperties 完整体（A 轮接线起样本可达）：透传体
    //   内容摘要，字段风格循既有诊断。DEP::Load 读流序列仅四项（版本/
    //   表达式/int16/引擎槽），体在引擎槽处完结、无尾段
    //   （docs/arcmap-10.1-dep-tail.md 第一节）。
    if let Some(crate::layers::feature_layer_tail::ExpressionPropsSlot10_1::Display(prefix)) =
        &successor.expression_props
    {
        let engine_note = match &prefix.engine {
            crate::layers::annotate_props::ExpressionEngineSlot10_1::VbscriptEngine(engine) => {
                format!("AnnotationVBScriptEngine（键 {}）", engine.key)
            }
            crate::layers::annotate_props::ExpressionEngineSlot10_1::OtherEngine(engine) => {
                format!("{}（键 {}）", engine.kind.class_name(), engine.body.key)
            }
            crate::layers::annotate_props::ExpressionEngineSlot10_1::BackReference {
                key, ..
            } => {
                format!("回引（键 {key}）")
            }
            crate::layers::annotate_props::ExpressionEngineSlot10_1::Null => "空标记".to_string(),
            crate::layers::annotate_props::ExpressionEngineSlot10_1::Unsupported {
                key, ..
            } => {
                format!("未知类（键 {key}，槽前停止）")
            }
        };
        diagnostics.push(format!(
            "条目 {}：㊴ DisplayExpressionProperties（esri.clsid 声明）体完整消费\
             （版本 {}、表达式 {:?}、int16 {}、引擎槽 {}；A 轮裁决无尾段）",
            entry_index + 1,
            prefix.version,
            prefix.string,
            prefix.short,
            engine_note,
        ));
    }
    // 标注环（ALPC/LELP/TextSymbol 链）的已解析内容与停止点（接线轮起
    // TextSymbol 体解析推进，停止点深入其体内；字段风格循既有诊断）。
    annotate_chain_note(successor, entry_index, diagnostics);
}

/// 标注环诊断：逐条列出已读到的标注类 ID、名称、表达式和 TextSymbol 信息。
fn annotate_chain_note(
    successor: &crate::layers::feature_layer_tail::FeatureLayerSuccessor10_1,
    entry_index: usize,
    diagnostics: &mut Vec<String>,
) {
    let Some(crate::layers::feature_layer_tail::AnnotatePropsSlot10_1::Collection(alpc)) =
        &successor.annotate_props
    else {
        return;
    };
    for entry in &alpc.entries {
        use crate::layers::annotate_props::AlpcEntrySlot10_1;
        let (lelp, kind) = match &entry.slot {
            AlpcEntrySlot10_1::LabelEngineProps(body) => (body, "LELP"),
            AlpcEntrySlot10_1::MaplexLabelEngineProps(body) => (body, "MaplexLELP"),
            _ => continue,
        };
        annotate_placement_note(lelp, kind, entry_index, diagnostics);
        let text_symbol_note = match &lelp.text_symbol {
            crate::layers::annotate_props::LelpTextSymbolSlot10_1::TextSymbol(body) => format!(
                "ITextSymbol 槽 TextSymbol 体（版本 {}）已解析{}",
                body.version,
                match &body.stop {
                    Some(reason) => format!("，体内停止：{reason:?}"),
                    None => "（体完整消费）".to_string(),
                }
            ),
            crate::layers::annotate_props::LelpTextSymbolSlot10_1::Null => {
                "ITextSymbol 槽为空标记".to_string()
            }
            crate::layers::annotate_props::LelpTextSymbolSlot10_1::BackReference {
                key, ..
            } => {
                format!("ITextSymbol 槽为回引（键 {key}）")
            }
        };
        if let crate::layers::annotate_props::LelpTextSymbolSlot10_1::TextSymbol(body) =
            &lelp.text_symbol
            && let crate::objects::element_body::FontSlot10_1::StdFont(font) = &body.font
        {
            diagnostics.push(format!(
                "条目 {}：标注类 LELP（键 {}）字体 StdFont（名称字节 {:02x?}，字符集 {:?}，字重 {}，字号 CY {}，样式位 0x{:02x}）",
                entry_index + 1,
                lelp.key,
                font.name_bytes,
                font.charset,
                font.weight,
                font.size_cy_lo,
                font.flags,
            ));
        }
        // LELP 体内的停止（接线轮起 typed 槽链可达 ⑰ BOLP 体等，停止原因
        // 透传；风格循 TextSymbol 体内停止的 {:?} 透传）。
        let lelp_stop_note = match &lelp.stop {
            Some(reason) => format!("；LELP 体内停止：{reason:?}"),
            None => String::new(),
        };
        let annotation_class_id_note = lelp
            .annotation_class_id
            .map(|id| format!("（标注类 ID {id}）"))
            .unwrap_or_default();
        diagnostics.push(format!(
            "条目 {}：标注属性集合（键 {}）条目 {kind}（键 {}，版本 {}）：表达式 {:?}、\
             标注类名 {:?}{}；标注类开关（DisplayAnnotation 原始值 {}）；{}{}；条目键 {}",
            entry_index + 1,
            alpc.key,
            lelp.key,
            lelp.version,
            lelp.expression,
            lelp.name,
            annotation_class_id_note,
            lelp.short_48,
            text_symbol_note,
            lelp_stop_note,
            match entry.entry_key {
                Some(k) => format!("{k}"),
                None => "未读（LELP 体内停止）".to_string(),
            }
        ));
    }
}

/// 输出标注放置对象已读取的属性，保留未定性的字段顺序和回引。
fn annotate_placement_note(
    lelp: &crate::layers::annotate_props::LelpBody10_1,
    kind: &str,
    entry_index: usize,
    diagnostics: &mut Vec<String>,
) {
    use crate::layers::annotate_props::{
        BolpSlot10_1, LineLabelPositionSlot10_1, PlacementPrioritiesSlot10_1,
    };
    use std::fmt::Write;

    let mut note = format!(
        "条目 {}：标注类 {kind}（键 {}）放置属性（Offset {}，Priority {:?}）",
        entry_index + 1,
        lelp.key,
        lelp.double_54,
        lelp.int32_2c,
    );
    match &lelp.overposter {
        BolpSlot10_1::Bolp(body) => {
            let _ = write!(note, "；BasicOverposterLayerProperties 键 {}", body.key);
            if let LineLabelPositionSlot10_1::Body(position) = &body.label_position {
                let _ = write!(note, "；LineLabelPosition（键 {}", position.key);
                for (property, value) in [
                    "Above",
                    "Below",
                    "OnTop",
                    "Left",
                    "Right",
                    "InLine",
                    "AtStart",
                    "AtEnd",
                    "Parallel",
                    "Perpendicular",
                    "Horizontal",
                ]
                .into_iter()
                .zip(position.shorts)
                {
                    let _ = write!(note, "，{property} {value}");
                }
                let _ = write!(note, "，Offset {}", position.double);
                if let Some(value) = position.tail_short {
                    let _ = write!(note, "，ProduceCurvedLabels {value}");
                }
                note.push('）');
            }
            if let PlacementPrioritiesSlot10_1::Line(line) = &body.priorities_line {
                let _ = write!(note, "；线放置优先级 {:?}", line.ints);
            }
            if let PlacementPrioritiesSlot10_1::Point(point) = &body.priorities_point {
                let _ = write!(note, "；点放置优先级 {:?}", point.ints);
            }
        }
        BolpSlot10_1::BackReference { key, .. } => {
            let _ = write!(note, "；BasicOverposterLayerProperties 回引键 {key}");
        }
        BolpSlot10_1::Null => {}
    }
    if let Some(body) = &lelp.maplex_placement {
        let _ = write!(note, "；MaplexOverposterLayerProperties v{}", body.version);
        if let Some(point) = &body.point_priorities {
            let _ = write!(note, "；点放置优先级 {:?}", point.ints);
        }
        if let Some(stacking) = &body.stacking {
            let justification = stacking.stack_justification_name().unwrap_or("未知枚举值");
            let _ = write!(
                note,
                "；StackJustification {} {justification}",
                stacking.stack_justification
            );
            for separator in &stacking.separators {
                let _ = write!(
                    note,
                    "；堆叠分隔符 {:?}（Visible {}，SplitForced {}，SplitAfter {}）",
                    separator.text,
                    separator.visible,
                    separator.split_forced,
                    separator.split_after,
                );
            }
            if let Some(limits) = &stacking.line_limits {
                let _ = write!(
                    note,
                    "；堆叠上限（MaximumNumberOfLines {}，MinimumNumberOfCharsPerLine {}，MaximumNumberOfCharsPerLine {}）",
                    limits.maximum_number_of_lines,
                    limits.minimum_number_of_chars_per_line,
                    limits.maximum_number_of_chars_per_line,
                );
            }
        }
        if let Some(offset) = &body.offset_along_line
            && let Some(fields) = &offset.fields
        {
            let method_name = fields.placement_method_name().unwrap_or("未知枚举值");
            let anchor_name = fields.label_anchor_point_name().unwrap_or("未知枚举值");
            let unit_name = fields.distance_unit_name().unwrap_or("未知枚举值");
            let _ = write!(
                note,
                "；沿线偏移（PlacementMethod {} {method_name}，LabelAnchorPoint {} {anchor_name}，Distance {}，Tolerance {}，DistanceUnit {} {unit_name}，UseLineDirection {}）",
                fields.placement_method,
                fields.label_anchor_point,
                fields.distance,
                fields.tolerance,
                fields.distance_unit,
                fields.use_line_direction,
            );
        }
        if let Some(rotation) = &body.rotation {
            let rotation_type = rotation.rotation_type_name().unwrap_or("未知枚举值");
            let _ = write!(
                note,
                "；旋转配置（Enable {}，RotationType {} {rotation_type}，RotationField {:?}，PerpendicularToAngle {}，AlignLabelToAngle {:?}）",
                rotation.enable,
                rotation.rotation_type,
                rotation.rotation_field,
                rotation.perpendicular_to_angle,
                rotation.align_label_to_angle,
            );
        }
    } else if let Some(crate::storage::object_refs::ObjectEntry10_1::BackReference {
        key, ..
    }) = &lelp.maplex_overposter_slot
    {
        let _ = write!(note, "；MaplexOverposterLayerProperties 回引键 {key}");
    }
    diagnostics.push(note);
}

/// 输出后缀对象槽位（MapSurround / 书签条目）的诊断行。
pub(super) fn push_slot_diagnostics(
    slots: &[ObjectSlot10_1],
    label: &str,
    diagnostics: &mut Vec<String>,
) {
    for (position, slot) in slots.iter().enumerate() {
        diagnostics.push(format!(
            "{label} {}/{}（offset 0x{:x}）：{}",
            position + 1,
            slots.len(),
            slot.offset,
            slot.describe()
        ));
    }
}
