use super::*;

#[test]
fn shared_variant_object_dispatch_covers_domain_and_raster_value_classes() {
    use crate::layers::dep_tail::{TIME_CLASS_ID, TIME_EXTENT_CLASS_ID, TIME_REFERENCE_CLASS_ID};
    use crate::layers::feature_id_set::{FEATURE_ID_SET_CLASS_ID, FID_SET_CLASS_ID};
    use crate::layers::raster_classify_renderer::RASTER_CLASSIFY_RENDERER_CLASS_ID;
    use crate::layers::raster_dataset_name::LONG_ARRAY_CLASS_ID;
    use crate::layers::raster_renderer::{
        DOUBLE_ARRAY_CLASS_ID, RASTER_COLORMAP_RENDERER_CLASS_ID, RASTER_RGB_RENDERER_CLASS_ID,
        SIMPLE_RASTER_RENDERER_CLASS_ID, STATS_HISTOGRAM_CLASS_ID,
    };
    use crate::layers::raster_stretch_renderer::RASTER_STRETCH_RENDERER_CLASS_ID;
    use crate::layers::raster_unique_value::{
        RASTER_UNIQUE_VALUE_COLORS_CLASS_ID, RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID,
        UNIQUE_VALUES_CLASS_ID,
    };
    use crate::layers::time_layer_track_extension::TIME_WINDOW_CLASS_ID;
    use crate::objects::display_color::{
        CMYK_COLOR_CLASS_ID, GRAY_COLOR_CLASS_ID, HLS_COLOR_CLASS_ID, HSV_COLOR_CLASS_ID,
        RGB_COLOR_CLASS_ID,
    };
    use crate::objects::domain::{
        BIT_MASK_CODED_VALUE_DOMAIN_CLASS_ID, CODED_VALUE_DOMAIN_CLASS_ID, RANGE_DOMAIN_CLASS_ID,
    };
    use crate::objects::envelope::ENVELOPE_CLASS_ID;
    use crate::objects::field_defs::{GEOMETRY_DEF_CLASS_ID, RASTER_DEF_CLASS_ID};
    use crate::objects::fields::{FIELD_CLASS_ID, FIELDS_CLASS_ID};
    use crate::objects::geodata_xform::{
        ADJUST_XFORM_CLASS_ID, COMPOSITE_XFORM_CLASS_ID, COORDINATE_XFORM_CLASS_ID,
        CSM_XFORM_CLASS_ID, FORMOSAT2_XFORM_CLASS_ID, FRAME_XFORM_CLASS_ID,
        GCS_SHIFT_XFORM_CLASS_ID, GEOMETRIC_XFORM_CLASS_ID, IDENTITY_XFORM_CLASS_ID,
        LSR_XFORM_CLASS_ID, PICTOMETRY_XFORM_CLASS_ID, POLYNOMIAL_XFORM_CLASS_ID,
        PROJECTIVE_XFORM_CLASS_ID, RPC_XFORM_CLASS_ID, SPLINE_XFORM_CLASS_ID, SPOT5_XFORM_CLASS_ID,
    };
    use crate::objects::geometry::{
        GEOMETRY_BAG_CLASS_ID, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID, POINT_CLASS_ID,
        POLYGON_CLASS_ID, POLYLINE_CLASS_ID,
    };
    use crate::objects::number_format::{
        ANGLE_FORMAT_CLASS_ID, CURRENCY_FORMAT_CLASS_ID, CUSTOM_NUMBER_FORMAT_CLASS_ID,
        FRACTION_FORMAT_CLASS_ID, LATLON_FORMAT_CLASS_ID, NUMERIC_FORMAT_CLASS_ID,
        PERCENTAGE_FORMAT_CLASS_ID, RATE_FORMAT_CLASS_ID, SCIENTIFIC_FORMAT_CLASS_ID,
    };
    use crate::objects::query_filter::{
        FILTER_DEFS_CLASS_ID, QUERY_FILTER_CLASS_ID, SPATIAL_FILTER_CLASS_ID,
        XML_FILTER_DEF_CLASS_ID,
    };
    use crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID;
    use crate::objects::spatial_reference_slots::{
        GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID, UNKNOWN_COORDINATE_SYSTEM_CLASS_ID,
    };

    let classes = [
        RASTER_UNIQUE_VALUE_COLORS_CLASS_ID,
        UNIQUE_VALUES_CLASS_ID,
        RANGE_DOMAIN_CLASS_ID,
        CODED_VALUE_DOMAIN_CLASS_ID,
        BIT_MASK_CODED_VALUE_DOMAIN_CLASS_ID,
        FIELD_CLASS_ID,
        FIELDS_CLASS_ID,
        GEOMETRY_DEF_CLASS_ID,
        RASTER_DEF_CLASS_ID,
        FEATURE_ID_SET_CLASS_ID,
        FID_SET_CLASS_ID,
        QUERY_FILTER_CLASS_ID,
        SPATIAL_FILTER_CLASS_ID,
        FILTER_DEFS_CLASS_ID,
        XML_FILTER_DEF_CLASS_ID,
        PROPERTY_SET_CLASS_ID,
        UID_CLASS_ID,
        RASTER_SCALAR_CLASS_ID,
        RASTER_ARGUMENT_ARRAY_CLASS_ID,
        crate::layers::image_server_rules::RASTER_INFO_CLASS_ID,
        crate::layers::image_server_rules::RASTER_INFOS_CLASS_ID,
        crate::layers::image_server_rules::RASTER_STATISTICS,
        crate::layers::image_server_rules::RASTER_HISTOGRAM,
        crate::layers::image_server_rules::RASTER_COLORMAP,
        STATS_HISTOGRAM_CLASS_ID,
        TIME_CLASS_ID,
        TIME_REFERENCE_CLASS_ID,
        TIME_EXTENT_CLASS_ID,
        TIME_WINDOW_CLASS_ID,
        POINT_CLASS_ID,
        MULTIPOINT_CLASS_ID,
        POLYLINE_CLASS_ID,
        POLYGON_CLASS_ID,
        ENVELOPE_CLASS_ID,
        GEOMETRY_BAG_CLASS_ID,
        MULTIPATCH_CLASS_ID,
        crate::objects::color_ramp::RANDOM_COLOR_RAMP_CLASS_ID,
        crate::objects::color_ramp::MULTI_PART_COLOR_RAMP_CLASS_ID,
        crate::objects::color_ramp::PRESET_COLOR_RAMP_CLASS_ID,
        crate::objects::color_ramp::ALGORITHMIC_COLOR_RAMP_CLASS_ID,
        STR_ARRAY_CLASS_ID,
        LONG_ARRAY_CLASS_ID,
        DOUBLE_ARRAY_CLASS_ID,
        VAR_ARRAY_CLASS_ID,
        VAR_STR_ARRAY_CLASS_ID,
        PROPERTY_SET_ARRAY_CLASS_ID,
        VALUE_ARRAY_CLASS_ID,
        NUMERIC_FORMAT_CLASS_ID,
        PERCENTAGE_FORMAT_CLASS_ID,
        FRACTION_FORMAT_CLASS_ID,
        RATE_FORMAT_CLASS_ID,
        CURRENCY_FORMAT_CLASS_ID,
        LATLON_FORMAT_CLASS_ID,
        ANGLE_FORMAT_CLASS_ID,
        SCIENTIFIC_FORMAT_CLASS_ID,
        CUSTOM_NUMBER_FORMAT_CLASS_ID,
        RGB_COLOR_CLASS_ID,
        CMYK_COLOR_CLASS_ID,
        HSV_COLOR_CLASS_ID,
        GRAY_COLOR_CLASS_ID,
        HLS_COLOR_CLASS_ID,
        PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
        GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID,
        UNKNOWN_COORDINATE_SYSTEM_CLASS_ID,
        IDENTITY_XFORM_CLASS_ID,
        POLYNOMIAL_XFORM_CLASS_ID,
        COMPOSITE_XFORM_CLASS_ID,
        ADJUST_XFORM_CLASS_ID,
        crate::objects::geodata_xform::APPROXIMATION_XFORM_CLASS_ID,
        GCS_SHIFT_XFORM_CLASS_ID,
        COORDINATE_XFORM_CLASS_ID,
        RPC_XFORM_CLASS_ID,
        GEOMETRIC_XFORM_CLASS_ID,
        LSR_XFORM_CLASS_ID,
        PICTOMETRY_XFORM_CLASS_ID,
        SPLINE_XFORM_CLASS_ID,
        FRAME_XFORM_CLASS_ID,
        FORMOSAT2_XFORM_CLASS_ID,
        SPOT5_XFORM_CLASS_ID,
        CSM_XFORM_CLASS_ID,
        PROJECTIVE_XFORM_CLASS_ID,
        RASTER_COLORMAP_RENDERER_CLASS_ID,
        RASTER_RGB_RENDERER_CLASS_ID,
        SIMPLE_RASTER_RENDERER_CLASS_ID,
        RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID,
        RASTER_CLASSIFY_RENDERER_CLASS_ID,
        RASTER_STRETCH_RENDERER_CLASS_ID,
        crate::layers::raster_renderer::DISCRETE_COLOR_RENDERER_CLASS_ID,
        crate::layers::raster_renderer::SAI_RENDERER_CLASS_ID,
    ];

    for class_id in classes {
        let entry = ObjectEntry10_1::NewObject { class_id, key: 1 };
        let result = read_variant_object_body_10_1(
            &mut Reader::new(&[]),
            64,
            &mut RefTable10_1::new(),
            0,
            entry,
        );
        if let Err(error) = result {
            assert!(
                !error.to_string().contains("无已证对象体分派"),
                "Variant 类 {} 未进入专属分派：{error}",
                crate::storage::class_id_hex(&class_id),
            );
        }
    }
}

#[test]
fn variant_reads_raster_function_and_limits_recursive_parameters() {
    use crate::layers::image_server_rules::{
        CACHED_RASTER_FUNCTION_ARGUMENTS_CLASS_ID, IDENTITY_FUNCTION_CLASS_ID,
    };

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, IDENTITY_FUNCTION_CLASS_ID, 42);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let PropertyValueObjectStream10_1::RasterArgumentInput(value) =
        read_padded_variant_object_stream_10_1(&mut reader, 4096, &mut table).unwrap()
    else {
        panic!("应读取 Variant 中的栅格函数");
    };
    assert!(matches!(value.body(), RasterTemplateInput10_1::Function(body) if body.base_long == 7));
    assert!(table.contains(42));
    assert_eq!(reader.remaining(), 0);

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    for key in 0..=MAX_NESTED_VARIANT_OBJECTS as u32 {
        object(
            &mut bytes,
            CACHED_RASTER_FUNCTION_ARGUMENTS_CLASS_ID,
            key * 2,
        );
        bytes.extend(1_u16.to_le_bytes());
        object(&mut bytes, PROPERTY_SET_CLASS_ID, key * 2 + 1);
        bytes.extend(1_u16.to_le_bytes());
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend([2, 0, 0, 0, 0, 0]); // 空属性名。
        bytes.extend(13_u16.to_le_bytes()); // 紧凑 Variant 对象值。
    }
    bytes.extend([0; 16]);
    let mut reader = Reader::new(&bytes);
    let mut table = RefTable10_1::new();
    let error = read_padded_variant_object_stream_10_1(&mut reader, 4096, &mut table).unwrap_err();
    assert!(error.to_string().contains("嵌套深度"));
    assert_eq!(reader.position(), 0);
    assert!(table.is_empty());
}

#[test]
fn variant_number_format_preserves_body_and_session_key() {
    use crate::objects::number_format::NUMERIC_FORMAT_CLASS_ID;

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, NUMERIC_FORMAT_CLASS_ID, 12);
    let header_end = bytes.len();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 22]);
    let body_end = bytes.len();
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, NUMERIC_FORMAT_CLASS_ID, 12);

    let mut table = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let parsed = read_padded_variant_object_stream_10_1(&mut reader, 4096, &mut table).unwrap();
    let PropertyValueObjectStream10_1::NumberFormat(value) = parsed else {
        panic!("应读取数字格式对象");
    };
    assert_eq!(&*value.bytes, &bytes[header_end..body_end]);
    assert!(matches!(value.body, NumberFormatSlot10_1::NumericFormat(_)));
    assert_eq!(reader.position(), body_end);
    assert_eq!(
        read_padded_variant_object_stream_10_1(&mut reader, 4096, &mut table).unwrap(),
        PropertyValueObjectStream10_1::BackReference {
            class_id: NUMERIC_FORMAT_CLASS_ID,
            key: 12,
        }
    );
    assert_eq!(reader.remaining(), 0);

    for end in header_end..body_end {
        let mut reader = Reader::new(&bytes[..end]);
        let mut table = RefTable10_1::new();
        assert!(read_padded_variant_object_stream_10_1(&mut reader, 4096, &mut table).is_err());
        assert_eq!(reader.position(), 0);
        assert!(!table.contains(12));
    }
}
#[test]
fn property_set_raster_infos_mixes_new_members_and_backreferences() {
    const EMPTY_STRING: [u8; 6] = [2, 0, 0, 0, 0, 0];
    let mut bytes = 1_u16.to_le_bytes().to_vec();
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(EMPTY_STRING);
    bytes.extend(13_u16.to_le_bytes());
    object(&mut bytes, RASTER_ARGUMENT_ARRAY_CLASS_ID, 10);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(EMPTY_STRING.repeat(2));
    bytes.extend(2_i32.to_le_bytes());
    object(&mut bytes, RASTER_INFOS_CLASS_ID, 11);
    let collection_start = bytes.len();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    object(&mut bytes, RASTER_INFO_CLASS_ID, 12);
    raster_info_prefix(&mut bytes);
    bytes.extend([0; 16 + 4 * 4]); // 空 Variant 及后继 LONG。
    bytes.extend(7_u16.to_le_bytes());
    object(&mut bytes, RASTER_INFO_CLASS_ID, 12);
    let collection_end = bytes.len();
    object(&mut bytes, RASTER_INFO_CLASS_ID, 13);
    raster_info_prefix(&mut bytes);
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, RASTER_INFOS_CLASS_ID, 11);
    bytes.extend([0; 4 * 4 + 2]);
    bytes.extend(EMPTY_STRING);
    bytes.extend(9_u16.to_le_bytes());
    object(&mut bytes, RASTER_INFO_CLASS_ID, 13);
    let end = bytes.len();
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let parsed = read_property_set_object_stream_10_1(&mut reader, 4096, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::RasterArgumentArray(array) = &parsed.entries[0].value else {
        panic!("应读取参数数组");
    };
    let PropertyValueObjectStream10_1::RasterInfo(collection) = &array.objects[0] else {
        panic!("应读取栅格信息集合");
    };
    let RasterInfoVariantBody10_1::Infos(infos) = collection.body() else {
        panic!("应读取 RasterInfos");
    };
    assert_eq!(collection.bytes(), &bytes[collection_start..collection_end]);
    assert_eq!(infos.entries[0].body.as_ref().unwrap().flags, 7);
    assert!(matches!(
        infos.entries[1].entry,
        ObjectEntry10_1::BackReference { key: 12, .. }
    ));
    let PropertyValueObjectStream10_1::RasterInfo(second) = &array.objects[1] else {
        panic!("应读取独立栅格信息");
    };
    let RasterInfoVariantBody10_1::Info(info) = second.body() else {
        panic!("应读取 RasterInfo");
    };
    assert_eq!(
        info.value,
        PropertyValueObjectStream10_1::BackReference {
            class_id: RASTER_INFOS_CLASS_ID,
            key: 11
        }
    );
    assert_eq!(
        parsed.entries[1].value,
        PropertyValueObjectStream10_1::BackReference {
            class_id: RASTER_INFO_CLASS_ID,
            key: 13
        }
    );
    assert_eq!(reader.position(), end);
    assert!((10..=13).all(|key| refs.contains(key)));

    for cut in 0..end {
        let mut reader = Reader::new(&bytes[..cut]);
        let mut refs = RefTable10_1::new();
        assert!(read_property_set_object_stream_10_1(&mut reader, 4096, &mut refs).is_err());
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn raster_info_reentry_inherits_variant_depth_and_preserves_rollback() {
    let mut bytes = Vec::new();
    for key in 0..(MAX_NESTED_VARIANT_OBJECTS - 1) as u32 {
        variant_array(&mut bytes, key, 1);
    }
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, RASTER_INFO_CLASS_ID, 100);
    raster_info_prefix(&mut bytes);
    let value_offset = bytes.len();
    variant_array(&mut bytes, 101, 0);
    bytes.extend([0; 4 * 4 + 2]);

    let mut refs = RefTable10_1::new();
    refs.register(102);
    let original = refs.clone();
    let mut reader = Reader::new(&bytes);
    let error = read_padded_variant_object_stream_10_1(&mut reader, 8192, &mut refs).unwrap_err();
    assert!(error.to_string().contains("嵌套深度"));
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, original);

    bytes.truncate(value_offset);
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, VAR_ARRAY_CLASS_ID, 0);
    bytes.extend([0; 4 * 4 + 2]);
    let mut reader = Reader::new(&bytes);
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 8192, &mut refs).is_ok());
    assert_eq!(reader.remaining(), 0);
    assert!(refs.contains(100));
    assert!(!refs.contains(101));
}

#[test]
fn variant_unique_renderer_propagates_depth_and_child_keys() {
    use crate::layers::raster_renderer::RasterRendererPrefix10_1;
    use crate::layers::raster_unique_value::RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID;
    use crate::objects::geodata_xform::IDENTITY_XFORM_CLASS_ID;

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, RASTER_UNIQUE_VALUE_RENDERER_CLASS_ID, 11);
    bytes.extend(3_i32.to_le_bytes());
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend([0; 2 + 16]); // short 及空符号。
    bytes.extend([2, 0, 0, 0, 0, 0]); // 空标签。
    bytes.extend(0_i32.to_le_bytes()); // 空图例组。
    for field in [1_i32, 77, 2] {
        bytes.extend(field.to_le_bytes());
    }
    for new in [true, false] {
        bytes.extend(13_u16.to_le_bytes());
        bytes.extend([0; 14]);
        object(&mut bytes, IDENTITY_XFORM_CLASS_ID, 12);
        if new {
            bytes.extend(1_i32.to_le_bytes());
        }
    }
    bytes.extend([0; 2 + 16]); // short 及空 IUniqueValues。
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.push(0xaa);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_nested_10_1(
        &mut reader,
        4096,
        &mut refs,
        MAX_NESTED_VARIANT_OBJECTS - 2,
    )
    .unwrap();
    let PropertyValueObjectStream10_1::RasterRenderer(renderer) = value else {
        panic!("缺少栅格渲染器");
    };
    let RasterRendererPrefix10_1::UniqueValue(body) = renderer.body() else {
        panic!("缺少唯一值渲染器");
    };
    assert!(matches!(
        &body.classes[0].values[..],
        [PropertyValueObjectStream10_1::GeodataXform(value),
         PropertyValueObjectStream10_1::BackReference {
            class_id: IDENTITY_XFORM_CLASS_ID, key: 12
         }] if value.key == 12
    ));
    assert_eq!(reader.position(), end);
    assert_eq!(refs.raster_info_variant_depth(), 0);
    assert!(refs.contains(11) && refs.contains(12));

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let error = read_padded_variant_object_stream_nested_10_1(
        &mut reader,
        4096,
        &mut refs,
        MAX_NESTED_VARIANT_OBJECTS - 1,
    )
    .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(error.to_string().contains("深度"));
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn variant_raster_renderer_rejects_partial_colormap_bodies() {
    use crate::layers::raster_renderer::{
        RASTER_COLORMAP_RENDERER_CLASS_ID, RasterRendererPrefix10_1,
    };

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, RASTER_COLORMAP_RENDERER_CLASS_ID, 11);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 8]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(29_i32.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xaa);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    assert!(matches!(
        value,
        PropertyValueObjectStream10_1::RasterRenderer(value)
            if matches!(value.body(), RasterRendererPrefix10_1::Colormap { tail: Some(tail), .. }
                if tail.colormap_values == [29])
    ));
    assert_eq!(reader.position(), end);
    assert_eq!(
        refs.registered_class(11),
        Some(RASTER_COLORMAP_RENDERER_CLASS_ID)
    );

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn variant_adjust_transform_reuses_geodata_dispatch() {
    use crate::objects::geodata_xform::{
        ADJUST_XFORM_CLASS_ID, GeodataXformBody10_1, IDENTITY_XFORM_CLASS_ID,
    };

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, ADJUST_XFORM_CLASS_ID, 11);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(7_u16.to_le_bytes());
    bytes.extend(23_i32.to_le_bytes());
    bytes.extend([0; 16]);
    object(&mut bytes, IDENTITY_XFORM_CLASS_ID, 12);
    bytes.extend(1_i32.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xaa);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    assert!(matches!(
        value,
        PropertyValueObjectStream10_1::GeodataXform(value) if matches!(value.body(),
            GeodataXformBody10_1::Adjust { short_c8: 7, long_a8: 23, inner, .. }
                if inner.body.is_some())
    ));
    assert_eq!(reader.position(), end);
    assert_eq!(refs.registered_class(12), Some(IDENTITY_XFORM_CLASS_ID));

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn variant_composite_transform_shares_child_keys() {
    use crate::objects::geodata_xform::{
        COMPOSITE_XFORM_CLASS_ID, GeodataXformBody10_1, IDENTITY_XFORM_CLASS_ID,
    };

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, COMPOSITE_XFORM_CLASS_ID, 11);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(2_i32.to_le_bytes());
    object(&mut bytes, IDENTITY_XFORM_CLASS_ID, 12);
    bytes.extend(1_i32.to_le_bytes());
    object(&mut bytes, IDENTITY_XFORM_CLASS_ID, 12);
    bytes.extend(7_u16.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xaa);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::GeodataXform(value) = value else {
        panic!("缺少地理变换对象");
    };
    let GeodataXformBody10_1::Composite {
        children, short_34, ..
    } = value.body()
    else {
        panic!("缺少组合变换");
    };
    assert!(children[0].body.is_some());
    assert_eq!(
        children[1].entry,
        ObjectEntry10_1::BackReference {
            class_id: IDENTITY_XFORM_CLASS_ID,
            key: 12
        }
    );
    assert_eq!(*short_34, Some(7));
    assert_eq!(reader.position(), end);
    assert!(refs.contains(11) && refs.contains(12));

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn variant_polynomial_transform_reads_coefficients_before_next_field() {
    use crate::objects::geodata_xform::{GeodataXformBody10_1, POLYNOMIAL_XFORM_CLASS_ID};

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, POLYNOMIAL_XFORM_CLASS_ID, 11);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend([0; 16]);
    for field in [7_i32, 1, 0] {
        bytes.extend(field.to_le_bytes());
    }
    bytes.extend([0; 16]);
    for flag in [1_i32, 0, 0] {
        bytes.extend(flag.to_le_bytes());
    }
    bytes.extend(2.5_f64.to_le_bytes());
    bytes.extend(3.5_f64.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xaa);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::GeodataXform(value) = value else {
        panic!("缺少地理变换对象");
    };
    let GeodataXformBody10_1::Polynomial(body) = value.body() else {
        panic!("缺少多项式变换");
    };
    assert_eq!(
        body.coefficients_e4.as_ref().unwrap(),
        &[vec![2.5], vec![3.5]]
    );
    assert_eq!(reader.position(), end);
    assert_eq!(refs.registered_class(11), Some(POLYNOMIAL_XFORM_CLASS_ID));

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn variant_identity_transform_keeps_its_body_boundary() {
    use crate::objects::geodata_xform::{GeodataXformBody10_1, IDENTITY_XFORM_CLASS_ID};

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, IDENTITY_XFORM_CLASS_ID, 11);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend([0; 16]); // 空空间参考。
    let end = bytes.len();
    bytes.push(0xaa);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    assert!(matches!(
        value,
        PropertyValueObjectStream10_1::GeodataXform(value)
            if value.key == 11 && matches!(value.body(),
                GeodataXformBody10_1::Identity { version: 2, reference: Some(_) })
    ));
    assert_eq!(reader.position(), end);
    assert_eq!(refs.registered_class(11), Some(IDENTITY_XFORM_CLASS_ID));

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn variant_stats_histogram_legacy_versions_end_after_fixed_buckets() {
    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, STATS_HISTOGRAM_CLASS_ID, 11);
    let version_offset = bytes.len();
    bytes.extend([0; 4 + 48 + 256 * 8]);
    let end = bytes.len();
    bytes.push(0xaa);

    for version in [i32::MIN, -1, 0, 1] {
        bytes[version_offset..version_offset + 4].copy_from_slice(&version.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let value = read_padded_variant_object_stream_10_1(&mut reader, 4096, &mut refs).unwrap();
        assert!(matches!(
            value,
            PropertyValueObjectStream10_1::Raster { body, .. }
                if matches!(body.as_ref(), RasterVariantBody10_1::StatsHistogram(histogram)
                    if histogram.version == version && histogram.bins.len() == 256
                        && histogram.double_a.is_none())
        ));
        assert_eq!(reader.position(), end);
        assert!(refs.contains(11));
    }

    bytes[version_offset..version_offset + 4].copy_from_slice(&6_i32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 4096, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn variant_stats_histogram_commits_only_complete_body() {
    use crate::layers::raster_renderer::STATS_HISTOGRAM_CLASS_ID;

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, STATS_HISTOGRAM_CLASS_ID, 11);
    bytes.extend(3_i32.to_le_bytes());
    bytes.extend([0; 48]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(5.0_f64.to_le_bytes());
    bytes.extend(2.0_f64.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xaa);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::Raster {
        class_id,
        key,
        body,
    } = value
    else {
        panic!("缺少栅格 Variant 对象");
    };
    assert_eq!(class_id, STATS_HISTOGRAM_CLASS_ID);
    assert_eq!(key, 11);
    let RasterVariantBody10_1::StatsHistogram(histogram) = *body else {
        panic!("缺少统计直方图");
    };
    assert_eq!(histogram.bins, [5.0]);
    assert_eq!(histogram.double_a, Some(2.0));
    assert_eq!(reader.position(), end);
    assert_eq!(refs.registered_class(11), Some(STATS_HISTOGRAM_CLASS_ID));

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).is_err());
    assert_eq!(reader.position(), 0);
    assert!(!refs.contains(11));
}

#[test]
fn variant_unique_values_preserves_nonpositive_counts() {
    use crate::layers::raster_unique_value::UNIQUE_VALUES_CLASS_ID;

    for count in [i32::MIN, -1, 0] {
        let mut bytes = 13_u16.to_le_bytes().to_vec();
        bytes.extend([0; 14]);
        object(&mut bytes, UNIQUE_VALUES_CLASS_ID, 11);
        bytes.extend(1_i32.to_le_bytes());
        bytes.extend(count.to_le_bytes());
        bytes.push(0xaa);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let result = read_padded_variant_object_stream_10_1(&mut reader, 128, &mut refs).unwrap();
        assert!(
            matches!(result, PropertyValueObjectStream10_1::UniqueValues(value)
            if value.body().declared_count == count && value.body().values.is_empty())
        );
        assert_eq!(reader.read_bytes(1).unwrap(), &[0xaa]);
        assert!(refs.contains(11));
    }
}

#[test]
fn variant_unique_values_reads_members_and_keeps_depth_budget() {
    use crate::layers::raster_unique_value::UNIQUE_VALUES_CLASS_ID;

    let mut bytes = 13_u16.to_le_bytes().to_vec();
    bytes.extend([0; 14]);
    object(&mut bytes, UNIQUE_VALUES_CLASS_ID, 11);
    bytes.extend(2_i32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(13_u16.to_le_bytes());
    bytes.extend([0; 14]);
    object(&mut bytes, UNIQUE_VALUES_CLASS_ID, 12);
    bytes.extend((-1_i32).to_le_bytes());
    bytes.extend(0_i32.to_le_bytes());
    bytes.extend(17_i32.to_le_bytes());
    let end = bytes.len();
    bytes.push(0xaa);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let value = read_padded_variant_object_stream_10_1(&mut reader, 256, &mut refs).unwrap();
    let PropertyValueObjectStream10_1::UniqueValues(value) = value else {
        panic!("缺少唯一值集合");
    };
    assert!(matches!(value.body().values.as_slice(),
        [(PropertyValueObjectStream10_1::UniqueValues(child), 17)] if child.key == 12 && child.body().version == -1));
    assert_eq!(value.body().version, 2);
    assert!(refs.contains(11) && refs.contains(12));
    assert_eq!(reader.position(), end);
    for (bytes, depth) in [
        (&bytes[..end - 1], 0),
        (&bytes[..], MAX_NESTED_VARIANT_OBJECTS - 1),
    ] {
        let mut reader = Reader::new(bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_padded_variant_object_stream_nested_10_1(&mut reader, 256, &mut refs, depth)
                .is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}
