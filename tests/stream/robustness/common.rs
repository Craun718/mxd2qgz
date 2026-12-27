//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::layers::annotate_props::{
    read_annotate_props_collection_body_10_1, read_annotation_vbscript_engine_body_10_1,
    read_bolp_body_10_1, read_display_expression_props_prefix_10_1,
    read_edit_template_manager_body_10_1, read_hot_link_expression_props_body_10_1,
    read_label_engine_props_body_10_1, read_line_label_placement_priorities_body_10_1,
    read_line_label_position_body_10_1, read_point_placement_priorities_body_10_1,
};

pub(super) use mxd2qgz::layers::composite_graphics::read_composite_graphics_layer_prefix_10_1;

pub(super) use mxd2qgz::layers::dep_tail::{
    read_time_body_10_1, read_time_data_family_10_1, read_time_extent_body_10_1,
    read_time_reference_body_10_1, read_time_zone_info_body_10_1,
};

pub(super) use mxd2qgz::layers::fdo_legacy::read_fdo_graphics_layer_legacy_prefix_10_1;

pub(super) use mxd2qgz::layers::feature_id_set::read_feature_id_set_body_10_1;

pub(super) use mxd2qgz::layers::feature_layer::{
    read_feature_layer_prefix_10_1, read_fgdb_feature_class_name_body_10_1,
};

pub(super) use mxd2qgz::layers::feature_layer_tail::read_uid_body_10_1;

pub(super) use mxd2qgz::layers::group_layer::read_group_layer_prefix_10_1;

pub(super) use mxd2qgz::layers::layer_list::read_layer_list_10_1;

pub(super) use mxd2qgz::layers::legend_item::read_base_legend_item_fields_10_1;

pub(super) use mxd2qgz::layers::legend_item_family::{
    read_horizontal_bar_legend_item_body_10_1, read_nested_legend_item_body_10_1,
    read_vertical_legend_item_body_10_1,
};

pub(super) use mxd2qgz::layers::patch::read_patch_body_10_1;

pub(super) use mxd2qgz::maps::map_object::{read_map_prefix_10_1, read_map_suffix_10_1};

pub(super) use mxd2qgz::maps::map_surround::{
    read_aoi_bookmark_10_1, read_feature_bookmark_10_1, read_legend_prefix_10_1,
};

pub(super) use mxd2qgz::maps::map_surround_family::{
    read_legend_format_body_10_1, read_map_title_body_10_1, read_marker_north_arrow_body_10_1,
    read_scale_text_body_10_1, read_scalebar_body_10_1, read_scalebar_subclass_body_10_1,
};

pub(super) use mxd2qgz::maps::maps_stream::{read_root_prefix_10_1, read_root_prefix_10_8};

pub(super) use mxd2qgz::objects::callout_background::{
    read_balloon_callout_body_10_1, read_line_callout_body_10_1, read_marker_background_slot_10_1,
    read_marker_text_background_body_10_1, read_simple_line_callout_body_10_1,
};

pub(super) use mxd2qgz::objects::color_ramp::{
    read_algorithmic_color_ramp_body_10_1, read_color_ramp_slot_10_1,
    read_multi_part_color_ramp_body_10_1, read_preset_color_ramp_body_10_1,
    read_random_color_ramp_body_10_1,
};

pub(super) use mxd2qgz::objects::dataset_name::{
    read_feature_dataset_name_body_10_1, read_topology_name_body_10_1,
};

pub(super) use mxd2qgz::objects::dataset_name_more::{
    read_dataset_name_slot_10_1, read_db_table_name_body_10_1,
    read_geometric_network_name_body_10_1, read_memory_relationship_class_name_body_10_1,
    read_query_table_name_body_10_1, read_rel_query_table_name_body_10_1,
    read_relationship_class_name_body_10_1,
};

pub(super) use mxd2qgz::objects::display_color::{RGB_COLOR_CLASS_ID, read_rgb_color_body_10_1};

pub(super) use mxd2qgz::objects::display_symbol::{
    SIMPLE_MARKER_SYMBOL_CLASS_ID, read_simple_marker_symbol_body_10_1, read_symbol_slot_full_10_1,
};

pub(super) use mxd2qgz::objects::element_body::{
    LINE_ELEMENT_CLASS_ID, MARKER_ELEMENT_CLASS_ID, TEXT_ELEMENT_CLASS_ID, TEXT_SYMBOL_CLASS_ID,
    read_element_body_of_class_10_1,
};

pub(super) use mxd2qgz::objects::element_decor::{
    read_background_slot_10_1, read_border_slot_10_1, read_shadow_slot_10_1,
    read_symbol_background_body_10_1, read_symbol_border_body_10_1, read_symbol_shadow_body_10_1,
};

pub(super) use mxd2qgz::objects::envelope::read_envelope_10_1;

pub(super) use mxd2qgz::objects::geometry::{
    POLYLINE_CLASS_ID, read_geometry_body_10_1, read_geometry_body_of_class_10_1,
    read_multipoint_body_10_1, read_point_body_10_1, read_polygon_body_10_1,
    read_polyline_body_10_1,
};

pub(super) use mxd2qgz::objects::hyperlink::read_hyperlink_body_10_1;

pub(super) use mxd2qgz::objects::number_format::{
    read_angle_format_body_10_1, read_currency_format_body_10_1,
    read_custom_number_format_body_10_1, read_fraction_format_body_10_1,
    read_latlon_format_body_10_1, read_numeric_format_body_10_1, read_percentage_format_body_10_1,
    read_rate_format_body_10_1, read_scientific_format_body_10_1,
};

pub(super) use mxd2qgz::objects::ole_font::{read_std_font_body_10_1, read_std_picture_body_10_1};

pub(super) use mxd2qgz::objects::picture_fill_symbol::{
    read_picture_fill_symbol_body_10_1, read_picture_fill_symbol_slot_10_1,
};

pub(super) use mxd2qgz::objects::property_set::read_property_set_10_1;

pub(super) use mxd2qgz::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;

pub(super) use mxd2qgz::objects::spatial_reference_slots::{
    read_geographic_coordinate_system_10_1, read_unknown_coordinate_system_10_1,
};

pub(super) use mxd2qgz::objects::variant_object_branch::read_variant_object_branch_10_1;

pub(super) use mxd2qgz::storage::object_refs::{RefTable10_1, read_object_entry_10_1};

pub(super) use mxd2qgz::storage::object_stream::{
    ObjectHeader, read_header_10_1, read_header_10_8,
};

pub(super) use mxd2qgz::stream::native_string::{read_string_10_1, read_string_10_8};

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) use mxd2qgz::stream::variant_stream::{VariantValue10_8, read_value_10_8};

pub(super) use mxd2qgz::version::version_stream::{
    read_arcmap_header_10_1, read_layout_10_1, read_layout_10_8,
};

pub(super) use std::io::{self, ErrorKind};

/// 构造 AfCore String::Write 布局的合法输入：u32 字节长度前缀 + 含终止零的 UTF-16LE。
pub(super) fn encoded(text: &str) -> Vec<u8> {
    let payload: Vec<_> = text
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    let mut bytes = (payload.len() as u32).to_le_bytes().to_vec();
    bytes.extend(payload);
    bytes
}

/// 构造 VariantStream VT_BSTR 型载荷：u32 码元数 + UTF-16LE + 两个终止零字节。
pub(super) fn bstr_payload_bytes(value: &str) -> Vec<u8> {
    let units: Vec<u16> = value.encode_utf16().collect();
    let mut bytes = Vec::with_capacity(4 + units.len() * 2 + 2);
    bytes.extend_from_slice(&(units.len() as u32).to_le_bytes());
    for unit in units {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    bytes.extend_from_slice(&[0, 0]);
    bytes
}

/// 构造 VariantStream 值：u16 VARTYPE + 载荷。
pub(super) fn value_bytes(value_type: u16, payload: &[u8]) -> Vec<u8> {
    value_type
        .to_le_bytes()
        .into_iter()
        .chain(payload.iter().copied())
        .collect()
}

/// BaseLegendItem 字段序（基类版本 3、全部槽空标记）——本轮 LegendItem 族
/// 三个读取器与统一字段序入口共用。
pub(super) fn base_legend_item_v3_bytes() -> Vec<u8> {
    let mut bytes = 3_u16.to_le_bytes().to_vec();
    bytes.extend([0_u8; 16]); // ILayer 槽
    for _ in 0..4 {
        bytes.extend(0_u16.to_le_bytes());
    }
    bytes.extend([0_u8; 16]); // ITextSymbol 槽
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend([0_u8; 16]); // 第二 ITextSymbol 槽
    bytes.extend([0_u8; 16]); // ILegendClassFormat 槽
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    // v2 ≥2 组。
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(0_u16.to_le_bytes());
    bytes.extend(encoded(" ("));
    bytes.extend(encoded(")"));
    bytes.extend(0xFFFF_u16.to_le_bytes());
    // v2 >2 的 INumberFormat 槽。
    bytes.extend([0_u8; 16]);
    bytes
}

/// 最小 RgbColor 体（版本 1，flag==0）。
pub(super) fn rgb_color_body_bytes() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0x01, 0x11, 0x22, 0x33, 0x00]);
    bytes.extend([0xff, 0x00]);
    bytes
}

pub(super) fn encoded_bstr(value: &str) -> Vec<u8> {
    let mut bytes = (value.encode_utf16().count() as u32).to_le_bytes().to_vec();
    if !value.is_empty() {
        bytes.extend(value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    bytes
}

/// 最小 RandomColorRamp 体（版本 1）。
pub(super) fn random_color_ramp_body_bytes() -> Vec<u8> {
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(encoded_bstr("梯度"));
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend([0x01, 0x00]);
    bytes.extend(42_i32.to_le_bytes());
    for value in [10_u16, 200, 20, 210, 30, 220] {
        bytes.extend(value.to_le_bytes());
    }
    bytes
}

/// 最小 Point 体（版本 2：声明 20、类型 1 + X/Y + 空标记）。
pub(super) fn point_body_bytes() -> Vec<u8> {
    let mut bytes = 2_u16.to_le_bytes().to_vec();
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(1.5_f64.to_le_bytes());
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend([0_u8; 16]);
    bytes
}

/// 每个读取器一个确定合法的完整输入；完整输入必须被接受并完整消费。
/// LELP 体（版本 7）的最小完整形态：全部标量段 + 四槽与容器槽空标记 +
/// 版本门尾段，完整消费（零停止）。字节序与 `tests/feature_layer_tail.rs`
/// 的 `lelp_body_v7(None)` 同构（标量取零值）。
pub(super) fn lelp_body_v7_sample() -> Vec<u8> {
    let mut bytes = 7_u16.to_le_bytes().to_vec();
    bytes.extend(encoded(""));
    bytes.extend(0_i16.to_le_bytes()); // ③ short -0x74
    // ④ 版本 ≤1 的 short：版本 7 不写。
    bytes.extend(0_f64.to_le_bytes()); // ⑤ double -0x54
    bytes.extend(0_i32.to_le_bytes()); // ⑥ int32 -0x60
    bytes.extend(0_i16.to_le_bytes()); // ⑦ short -0x5c
    bytes.extend(0_i16.to_le_bytes()); // ⑧ short -0x4c
    bytes.extend(0_i16.to_le_bytes()); // ⑨ short -0x4a
    bytes.extend(0_i32.to_le_bytes()); // ⑩ int32 -0x80
    bytes.extend(0_f64.to_le_bytes()); // ⑪ double -0x34
    bytes.extend(0_f64.to_le_bytes()); // ⑫ double -0x3c
    bytes.extend(0_i16.to_le_bytes()); // ⑬ short -0x48
    bytes.extend(encoded("")); // ⑭ 串 2
    bytes.extend(encoded("")); // ⑮ 串 3
    bytes.extend([0_u8; 16]); // ⑯ ITextSymbol 槽（空标记）
    bytes.extend([0_u8; 16]); // ⑰ Overposter 槽
    bytes.extend([0_u8; 16]); // ⑱ 表达式引擎槽
    bytes.extend([0_u8; 16]); // ⑲ Envelope 槽
    bytes.extend(0_f64.to_le_bytes()); // ⑳ double -0x24
    bytes.extend(0_f64.to_le_bytes()); // ㉑ double -0x1c
    bytes.extend(0_i32.to_le_bytes()); // ㉒ int32 -0x14
    bytes.extend(0_i32.to_le_bytes()); // ㉓ int32 -0x2c
    bytes.extend([0_u8; 16]); // ㉔ 容器槽（版本 >2）
    bytes.extend(0_i16.to_le_bytes()); // ㉕ short -0x46（版本 ≥4）
    bytes.extend(0_i32.to_le_bytes()); // ㉖ int32 -0x7c（版本 ≥5）
    bytes
}

/// 原函数体为单个穷尽 match；因超过单文件行数上限，机械拆为
/// sample_a/sample_b 两段，分支体逐字节未改；两段的 matches! 守卫由
/// 原分支模式生成，测试会遍历 all_kinds() 逐一调用，缺分支即失败。
pub(super) fn sample(kind: ReaderKind) -> Vec<u8> {
    if let Some(bytes) = super::sample_a::sample_a(kind) {
        return bytes;
    }
    if let Some(bytes) = super::sample_b::sample_b(kind) {
        return bytes;
    }
    unreachable!("ReaderKind 样本分支已穷尽")
}

pub(super) use super::kinds::{ReaderKind, all_kinds};
pub(super) use super::try_read::try_read;
