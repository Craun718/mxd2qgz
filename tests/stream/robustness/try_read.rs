//! `try_read` 读取器分派（由超限测试文件机械拆分而来，内容未改）。

use super::common::*;

/// 以统一限额调用目标读取器，只保留成败与游标行为，供跨读取器断言复用。
pub(super) fn try_read(kind: ReaderKind, reader: &mut Reader<'_>) -> io::Result<()> {
    match kind {
        ReaderKind::NativeString10_1 => read_string_10_1(reader, 1024).map(|_| ()),
        ReaderKind::NativeString10_8 => read_string_10_8(reader, 1024).map(|_| ()),
        ReaderKind::Layout10_1 => read_layout_10_1(reader, 1024).map(|_| ()),
        ReaderKind::ArcMapHeader10_1 => read_arcmap_header_10_1(reader, 1024).map(|_| ()),
        ReaderKind::Layout10_8 => read_layout_10_8(reader, 1024).map(|_| ()),
        ReaderKind::MapsRoot10_8 => read_root_prefix_10_8(reader, 16).map(|_| ()),
        ReaderKind::MapsRoot10_1 => read_root_prefix_10_1(reader, 16).map(|_| ()),
        ReaderKind::MapPrefix10_1 => read_map_prefix_10_1(reader, 1024).map(|_| ()),
        ReaderKind::MapSuffix10_1 => {
            read_map_suffix_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::LayerList10_1 => {
            read_layer_list_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::FeatureLayerPrefix10_1 => {
            read_feature_layer_prefix_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::FgdbFeatureClassNameBody10_1 => {
            read_fgdb_feature_class_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 42)
                .map(|_| ())
        }
        ReaderKind::FdoGraphicsLayerPrefix10_1 => {
            mxd2qgz::layers::fdo_graphics_layer::read_fdo_graphics_layer_prefix_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
            )
            .map(|_| ())
        }
        ReaderKind::GroupLayerPrefix10_1 => {
            read_group_layer_prefix_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::CompositeGraphicsPrefix10_1 => {
            read_composite_graphics_layer_prefix_10_1(reader, 1024, &mut RefTable10_1::new())
                .map(|_| ())
        }
        ReaderKind::Envelope10_1 => {
            read_envelope_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::ObjectHeader10_1 => read_header_10_1(reader).map(|_| ()),
        ReaderKind::ObjectHeader10_8 => read_header_10_8(reader).map(|_| ()),
        // 条目分类在空表上进行：完整输入（新键）会被登记，截断前缀的失败
        // 路径不得修改登记表（该性质由 object_refs 单元测试单独断言）。
        ReaderKind::ObjectEntry10_1 => {
            read_object_entry_10_1(reader, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::SimpleRendererBody10_1 => {
            mxd2qgz::layers::feature_layer_tail::read_simple_renderer_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                35,
            )
            .map(|_| ())
        }
        ReaderKind::ElementCollectionBody10_1 => {
            mxd2qgz::objects::element_collection::read_element_collection_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
            )
            .map(|_| ())
        }
        ReaderKind::FeatureDatasetNameBody10_1 => {
            read_feature_dataset_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 59)
                .map(|_| ())
        }
        ReaderKind::TopologyNameBody10_1 => {
            read_topology_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 60).map(|_| ())
        }
        ReaderKind::FdoLegacyPrefix10_1 => {
            read_fdo_graphics_layer_legacy_prefix_10_1(reader, 1024, &mut RefTable10_1::new())
                .map(|_| ())
        }
        ReaderKind::AoiBookmark10_1 => {
            read_aoi_bookmark_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::FeatureBookmark10_1 => {
            read_feature_bookmark_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::LegendPrefix10_1 => {
            read_legend_prefix_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::CoreColorBody10_1 => {
            mxd2qgz::objects::display_color::read_core_color_body_10_1(
                reader,
                &mut RefTable10_1::new(),
                91,
                "X",
            )
            .map(|_| ())
        }
        ReaderKind::CmykColorBody10_1 => {
            mxd2qgz::objects::display_color::read_cmyk_color_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                92,
            )
            .map(|_| ())
        }
        ReaderKind::ColorSlot10_1 => mxd2qgz::objects::display_color::read_color_slot_10_1(
            reader,
            1024,
            &mut RefTable10_1::new(),
        )
        .map(|_| ()),
        ReaderKind::SimpleLineSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_simple_line_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                21,
            )
            .map(|_| ())
        }
        ReaderKind::SimpleFillSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_simple_fill_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                22,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::MarkerLineSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_marker_line_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                23,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::CartographicLineSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_cartographic_line_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                24,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::HashLineSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_hash_line_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                25,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::DisplaySymbolSlot10_1 => {
            mxd2qgz::objects::display_symbol::read_display_symbol_slot_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::LegendClassFormatBody10_1 => {
            mxd2qgz::layers::legend_format::read_legend_class_format_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                61,
            )
            .map(|_| ())
        }
        ReaderKind::HorizontalLegendItemBody10_1 => {
            mxd2qgz::layers::legend_item::read_horizontal_legend_item_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                62,
            )
            .map(|_| ())
        }
        ReaderKind::EditTemplateBody10_1 => {
            mxd2qgz::layers::edit_template::read_edit_template_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                63,
            )
            .map(|_| ())
        }
        ReaderKind::VariantString10_8 | ReaderKind::VariantFixed10_8 => {
            read_value_10_8(reader, u32::MAX).map(|_| ())
        }
        ReaderKind::FeatureLayerSuccessor10_1 => {
            mxd2qgz::layers::feature_layer_tail::read_feature_layer_successor_10_1(
                reader,
                34,
                1024,
                &mut RefTable10_1::new(),
            )
            .map(|_| ())
        }
        ReaderKind::PropertySetBody10_1 => {
            read_property_set_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::TextElementBody10_1 => read_element_body_of_class_10_1(
            &TEXT_ELEMENT_CLASS_ID,
            reader,
            1024,
            &mut RefTable10_1::new(),
        )
        .map(|_| ()),
        ReaderKind::MarkerElementBody10_1 => read_element_body_of_class_10_1(
            &MARKER_ELEMENT_CLASS_ID,
            reader,
            1024,
            &mut RefTable10_1::new(),
        )
        .map(|_| ()),
        ReaderKind::LineElementBody10_1 => read_element_body_of_class_10_1(
            &LINE_ELEMENT_CLASS_ID,
            reader,
            1024,
            &mut RefTable10_1::new(),
        )
        .map(|_| ()),
        ReaderKind::RgbColorBody10_1 => {
            read_rgb_color_body_10_1(reader, &mut RefTable10_1::new(), 93).map(|_| ())
        }
        ReaderKind::SimpleMarkerSymbolBody10_1 => {
            read_simple_marker_symbol_body_10_1(reader, 1024, &mut RefTable10_1::new(), 94)
                .map(|_| ())
        }
        ReaderKind::TextSymbolBody10_1 => {
            mxd2qgz::objects::element_body::read_text_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
            )
            .map(|_| ())
        }
        // —— 接线轮扩充读取器 ——
        ReaderKind::AnnotatePropsBody10_1 => {
            read_annotate_props_collection_body_10_1(reader, 1024, &mut RefTable10_1::new(), 59)
                .map(|_| ())
        }
        ReaderKind::LabelEnginePropsBody10_1 => {
            read_label_engine_props_body_10_1(reader, 1024, &mut RefTable10_1::new(), 60)
                .map(|_| ())
        }
        ReaderKind::EditTemplateManagerBody10_1 => {
            read_edit_template_manager_body_10_1(reader, 1024, &mut RefTable10_1::new(), 76)
                .map(|_| ())
        }
        ReaderKind::FeatureIdSetBody10_1 => {
            read_feature_id_set_body_10_1(reader, &mut RefTable10_1::new(), 75).map(|_| ())
        }
        ReaderKind::TemplateBody10_1 => mxd2qgz::objects::display_symbol::read_template_body_10_1(
            reader,
            1024,
            &mut RefTable10_1::new(),
            71,
        )
        .map(|_| ()),
        ReaderKind::LineDecorationBody10_1 => {
            mxd2qgz::objects::display_symbol::read_line_decoration_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                80,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::SimpleLineDecorationElementBody10_1 => {
            mxd2qgz::objects::display_symbol::read_simple_line_decoration_element_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                81,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::MultiLayerLineSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_multi_layer_line_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                60,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::MultiLayerMarkerSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_multi_layer_marker_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                70,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::MultiLayerFillSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_multi_layer_fill_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                72,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::CharacterMarkerSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_character_marker_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                75,
            )
            .map(|_| ())
        }
        ReaderKind::PictureMarkerSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_picture_marker_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                90,
            )
            .map(|_| ())
        }
        ReaderKind::PictureLineSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_picture_line_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                100,
            )
            .map(|_| ())
        }
        ReaderKind::ArrowMarkerSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_arrow_marker_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                110,
            )
            .map(|_| ())
        }
        ReaderKind::LineFillSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_line_fill_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                102,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::MarkerFillSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_marker_fill_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                103,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::GradientFillSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_gradient_fill_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                104,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::DotDensityFillSymbolBody10_1 => {
            mxd2qgz::objects::display_symbol::read_dot_density_fill_symbol_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                120,
                mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
            )
            .map(|_| ())
        }
        ReaderKind::SymbolSlotFull10_1 => read_symbol_slot_full_10_1(
            reader,
            1024,
            &mut RefTable10_1::new(),
            mxd2qgz::objects::display_symbol::MAX_SYMBOL_NESTING_DEPTH,
        )
        .map(|_| ()),
        ReaderKind::PolylineBody10_1 => {
            read_polyline_body_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::GeometryBodyOfClass10_1 => read_geometry_body_of_class_10_1(
            &POLYLINE_CLASS_ID,
            reader,
            1024,
            &mut RefTable10_1::new(),
        )
        .map(|_| ()),
        ReaderKind::NumericFormatBody10_1 => {
            read_numeric_format_body_10_1(reader, &mut RefTable10_1::new(), 42).map(|_| ())
        }
        ReaderKind::PercentageFormatBody10_1 => {
            read_percentage_format_body_10_1(reader, &mut RefTable10_1::new(), 43).map(|_| ())
        }
        ReaderKind::FractionFormatBody10_1 => {
            read_fraction_format_body_10_1(reader, &mut RefTable10_1::new(), 44).map(|_| ())
        }
        ReaderKind::RateFormatBody10_1 => {
            read_rate_format_body_10_1(reader, 1024, &mut RefTable10_1::new(), 45).map(|_| ())
        }
        ReaderKind::HyperlinkBody10_1 => {
            read_hyperlink_body_10_1(reader, 1024, &mut RefTable10_1::new(), 80).map(|_| ())
        }
        // —— 整合接线轮：E 轮 StdFont/StdPicture 体 ——
        ReaderKind::StdFontBody10_1 => read_std_font_body_10_1(reader, 1024).map(|_| ()),
        ReaderKind::StdPictureBody10_1 => read_std_picture_body_10_1(reader, 1024).map(|_| ()),
        // —— 整合接线轮：F 轮 BOLP 族 / 引擎 / UID / HLEP / DEP 前缀 ——
        ReaderKind::BolpBody10_1 => {
            read_bolp_body_10_1(reader, 1024, &mut RefTable10_1::new(), 46).map(|_| ())
        }
        ReaderKind::LineLabelPositionBody10_1 => {
            read_line_label_position_body_10_1(reader, 1024, &mut RefTable10_1::new(), 47)
                .map(|_| ())
        }
        ReaderKind::LineLabelPlacementPrioritiesBody10_1 => {
            read_line_label_placement_priorities_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                48,
            )
            .map(|_| ())
        }
        ReaderKind::PointPlacementPrioritiesBody10_1 => {
            read_point_placement_priorities_body_10_1(reader, 1024, &mut RefTable10_1::new(), 49)
                .map(|_| ())
        }
        ReaderKind::VbscriptEngineBody10_1 => {
            read_annotation_vbscript_engine_body_10_1(reader, 1024, &mut RefTable10_1::new(), 50)
                .map(|_| ())
        }
        ReaderKind::UidBody10_1 => read_uid_body_10_1(reader, 51).map(|_| ()),
        ReaderKind::HotLinkExpressionPropsBody10_1 => {
            read_hot_link_expression_props_body_10_1(reader, 1024, &mut RefTable10_1::new(), 52)
                .map(|_| ())
        }
        ReaderKind::DisplayExpressionPropsPrefix10_1 => {
            read_display_expression_props_prefix_10_1(reader, 1024, &mut RefTable10_1::new(), 53)
                .map(|_| ())
        }
        // —— 整合接线轮：G 轮 Polygon/Point/Multipoint 体 + 类型化分派 ——
        ReaderKind::PolygonBody10_1 => {
            read_polygon_body_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::PointBody10_1 => {
            read_point_body_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::MultipointBody10_1 => {
            read_multipoint_body_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::GeometryBody10_1 => {
            read_geometry_body_10_1(&POLYLINE_CLASS_ID, reader, 1024, &mut RefTable10_1::new())
                .map(|_| ())
        }
        // —— 整合接线轮：H 轮数值格式同族五类 ——
        ReaderKind::CurrencyFormatBody10_1 => {
            read_currency_format_body_10_1(reader, &mut RefTable10_1::new(), 54).map(|_| ())
        }
        ReaderKind::LatLonFormatBody10_1 => {
            read_latlon_format_body_10_1(reader, &mut RefTable10_1::new(), 55).map(|_| ())
        }
        ReaderKind::AngleFormatBody10_1 => {
            read_angle_format_body_10_1(reader, &mut RefTable10_1::new(), 56).map(|_| ())
        }
        ReaderKind::ScientificFormatBody10_1 => {
            read_scientific_format_body_10_1(reader, &mut RefTable10_1::new(), 57).map(|_| ())
        }
        ReaderKind::CustomNumberFormatBody10_1 => {
            read_custom_number_format_body_10_1(reader, 1024, &mut RefTable10_1::new(), 58)
                .map(|_| ())
        }
        // —— 本轮整合接线：A 轮 dep_tail TimeData 族 ——
        ReaderKind::TimeBody10_1 => {
            read_time_body_10_1(reader, 1024, &mut RefTable10_1::new(), 60).map(|_| ())
        }
        ReaderKind::TimeZoneInfoBody10_1 => {
            read_time_zone_info_body_10_1(reader, 1024, &mut RefTable10_1::new(), 61).map(|_| ())
        }
        ReaderKind::TimeReferenceBody10_1 => {
            read_time_reference_body_10_1(reader, 1024, &mut RefTable10_1::new(), 62).map(|_| ())
        }
        ReaderKind::TimeExtentBody10_1 => {
            read_time_extent_body_10_1(reader, 1024, &mut RefTable10_1::new(), 63).map(|_| ())
        }
        ReaderKind::TimeDataFamily10_1 => {
            read_time_data_family_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        // —— B 轮 IDatasetName 槽族六类 + 分派 ——
        ReaderKind::GeometricNetworkNameBody10_1 => {
            read_geometric_network_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 63)
                .map(|_| ())
        }
        ReaderKind::RelationshipClassNameBody10_1 => {
            read_relationship_class_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 64)
                .map(|_| ())
        }
        ReaderKind::MemoryRelationshipClassNameBody10_1 => {
            read_memory_relationship_class_name_body_10_1(
                reader,
                1024,
                &mut RefTable10_1::new(),
                65,
            )
            .map(|_| ())
        }
        ReaderKind::QueryTableNameBody10_1 => {
            read_query_table_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 66).map(|_| ())
        }
        ReaderKind::RelQueryTableNameBody10_1 => {
            read_rel_query_table_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 67)
                .map(|_| ())
        }
        ReaderKind::DbTableNameBody10_1 => {
            read_db_table_name_body_10_1(reader, 1024, &mut RefTable10_1::new(), 68).map(|_| ())
        }
        ReaderKind::DatasetNameSlot10_1 => {
            read_dataset_name_slot_10_1(reader, 1024, &mut RefTable10_1::new(), &mut None)
                .map(|_| ())
        }
        // —— C 轮 patch + LegendItem 族 + MapSurround 族 ——
        ReaderKind::PatchBody10_1 => {
            read_patch_body_10_1(reader, 1024, &mut RefTable10_1::new(), 69).map(|_| ())
        }
        ReaderKind::HorizontalBarLegendItemBody10_1 => {
            read_horizontal_bar_legend_item_body_10_1(reader, 1024, &mut RefTable10_1::new(), 70)
                .map(|_| ())
        }
        ReaderKind::NestedLegendItemBody10_1 => {
            read_nested_legend_item_body_10_1(reader, 1024, &mut RefTable10_1::new(), 71)
                .map(|_| ())
        }
        ReaderKind::VerticalLegendItemBody10_1 => {
            read_vertical_legend_item_body_10_1(reader, 1024, &mut RefTable10_1::new(), 72)
                .map(|_| ())
        }
        ReaderKind::BaseLegendItemFields10_1 => {
            read_base_legend_item_fields_10_1(reader, 1024, &mut RefTable10_1::new()).map(|_| ())
        }
        ReaderKind::MapTitleBody10_1 => {
            read_map_title_body_10_1(reader, 1024, &mut RefTable10_1::new(), 73).map(|_| ())
        }
        ReaderKind::ScalebarBody10_1 => {
            read_scalebar_body_10_1(reader, 1024, &mut RefTable10_1::new(), 74).map(|_| ())
        }
        ReaderKind::ScaleTextBody10_1 => {
            read_scale_text_body_10_1(reader, 1024, &mut RefTable10_1::new(), 75).map(|_| ())
        }
        ReaderKind::MarkerNorthArrowBody10_1 => {
            read_marker_north_arrow_body_10_1(reader, 1024, &mut RefTable10_1::new(), 76)
                .map(|_| ())
        }
        ReaderKind::LegendFormatBody10_1 => {
            read_legend_format_body_10_1(reader, 1024, &mut RefTable10_1::new(), 77).map(|_| ())
        }
        ReaderKind::ScalebarSubclassBody10_1 => read_scalebar_subclass_body_10_1(
            reader,
            1024,
            &mut RefTable10_1::new(),
            78,
            mxd2qgz::maps::map_surround_family::ScalebarSubclassKind10_1::SingleDivision,
        )
        .map(|_| ()),
        // —— D 轮 Variant 对象分支 + F 轮 GCS/Unknown 坐标系 ——
        ReaderKind::VariantObjectBranch10_1 => read_variant_object_branch_10_1(reader).map(|_| ()),
        ReaderKind::GeographicCoordinateSystem10_1 => {
            read_geographic_coordinate_system_10_1(reader, 1024).map(|_| ())
        }
        ReaderKind::UnknownCoordinateSystem10_1 => {
            read_unknown_coordinate_system_10_1(reader, 1024).map(|_| ())
        }
        // —— G 轮 ColorRamp/Callout/PictureFill/元素装饰 ——
        ReaderKind::RandomColorRampBody10_1 => {
            read_random_color_ramp_body_10_1(reader, 1024, &mut RefTable10_1::new(), 79).map(|_| ())
        }
        ReaderKind::MultiPartColorRampBody10_1 => {
            read_multi_part_color_ramp_body_10_1(reader, 1024, &mut RefTable10_1::new(), 80, 8)
                .map(|_| ())
        }
        ReaderKind::PresetColorRampBody10_1 => {
            read_preset_color_ramp_body_10_1(reader, 1024, &mut RefTable10_1::new(), 81).map(|_| ())
        }
        ReaderKind::AlgorithmicColorRampBody10_1 => {
            read_algorithmic_color_ramp_body_10_1(reader, 1024, &mut RefTable10_1::new(), 82)
                .map(|_| ())
        }
        ReaderKind::ColorRampSlot10_1 => {
            read_color_ramp_slot_10_1(reader, 1024, &mut RefTable10_1::new(), 8, 0).map(|_| ())
        }
        ReaderKind::BalloonCalloutBody10_1 => {
            read_balloon_callout_body_10_1(reader, 1024, &mut RefTable10_1::new(), 83, 8)
                .map(|_| ())
        }
        ReaderKind::LineCalloutBody10_1 => {
            read_line_callout_body_10_1(reader, 1024, &mut RefTable10_1::new(), 84, 8).map(|_| ())
        }
        ReaderKind::SimpleLineCalloutBody10_1 => {
            read_simple_line_callout_body_10_1(reader, 1024, &mut RefTable10_1::new(), 85, 8)
                .map(|_| ())
        }
        ReaderKind::MarkerTextBackgroundBody10_1 => {
            read_marker_text_background_body_10_1(reader, 1024, &mut RefTable10_1::new(), 86, 8)
                .map(|_| ())
        }
        ReaderKind::MarkerBackgroundSlot10_1 => {
            read_marker_background_slot_10_1(reader, 1024, &mut RefTable10_1::new(), 8).map(|_| ())
        }
        ReaderKind::PictureFillSymbolBody10_1 => {
            read_picture_fill_symbol_body_10_1(reader, 1024, &mut RefTable10_1::new(), 87, 8)
                .map(|_| ())
        }
        ReaderKind::PictureFillSymbolSlot10_1 => {
            read_picture_fill_symbol_slot_10_1(reader, 1024, &mut RefTable10_1::new(), 8)
                .map(|_| ())
        }
        ReaderKind::SymbolBorderBody10_1 => {
            read_symbol_border_body_10_1(reader, 1024, &mut RefTable10_1::new(), 88, 8).map(|_| ())
        }
        ReaderKind::SymbolBackgroundBody10_1 => {
            read_symbol_background_body_10_1(reader, 1024, &mut RefTable10_1::new(), 89, 8)
                .map(|_| ())
        }
        ReaderKind::SymbolShadowBody10_1 => {
            read_symbol_shadow_body_10_1(reader, 1024, &mut RefTable10_1::new(), 90, 8).map(|_| ())
        }
        ReaderKind::BorderSlot10_1 => {
            read_border_slot_10_1(reader, 1024, &mut RefTable10_1::new(), 8).map(|_| ())
        }
        ReaderKind::BackgroundSlot10_1 => {
            read_background_slot_10_1(reader, 1024, &mut RefTable10_1::new(), 8).map(|_| ())
        }
        ReaderKind::ShadowSlot10_1 => {
            read_shadow_slot_10_1(reader, 1024, &mut RefTable10_1::new(), 8).map(|_| ())
        }
    }
}
