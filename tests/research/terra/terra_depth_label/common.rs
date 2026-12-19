//! 共享辅助函数、常量与导入（由超限测试文件拆分而来）。

pub(super) use mxd2qgz::layers::annotate_props::{
    ANNOTATION_JSCRIPT_ENGINE_CLASS_ID, ANNOTATION_PYTHON_ENGINE_CLASS_ID,
    ANNOTATION_VBSCRIPT_ENGINE_CLASS_ID, AnnotationExpressionEngineKind10_1,
    ExpressionEngineSlot10_1, HATCH_JSCRIPT_ENGINE_CLASS_ID, HATCH_PYTHON_ENGINE_CLASS_ID,
    HATCH_VBSCRIPT_ENGINE_CLASS_ID, HOT_LINK_JSCRIPT_ENGINE_CLASS_ID,
    HOT_LINK_PYTHON_ENGINE_CLASS_ID, HOT_LINK_VBSCRIPT_ENGINE_CLASS_ID, LelpStop10_1,
    read_annotation_expression_engine_body_10_1, read_display_expression_props_prefix_10_1,
    read_label_engine_props_body_10_1,
};

pub(super) use mxd2qgz::storage::object_refs::RefTable10_1;

pub(super) use mxd2qgz::stream::reader::Reader;

pub(super) fn empty_string(data: &mut Vec<u8>) {
    data.extend(2_u32.to_le_bytes());
    data.extend([0; 2]);
}

pub(super) fn lelp_before_engine() -> Vec<u8> {
    let mut data = 7_u16.to_le_bytes().to_vec();
    empty_string(&mut data);
    data.extend([0; 2 + 8 + 4 + 2 * 3 + 4 + 8 * 2 + 2]);
    empty_string(&mut data);
    empty_string(&mut data);
    data.extend([0; 32]);
    data
}

pub(super) fn engine_entry(data: &mut Vec<u8>, class_id: [u8; 16], body: &[u8]) {
    data.extend(class_id);
    data.extend(71_u32.to_le_bytes());
    data.extend(body);
}

pub(super) fn graphics_3d_extensions(data: &mut Vec<u8>) {
    use mxd2qgz::layers::annotate_props::EDIT_TEMPLATE_MANAGER_CLASS_ID;

    data.extend(2_u32.to_le_bytes());
    data.extend(0_u64.to_le_bytes());
    data.extend([0x78; 16]);
    data.extend(7_u64.to_le_bytes());
    data.extend(EDIT_TEMPLATE_MANAGER_CLASS_ID);
    data.extend([2, 0, 0, 0, 0, 0, 1]);
}

pub(super) fn graphics_3d_body(
    version: u16,
    globe: bool,
    associated_layer: Option<([u8; 16], &[u8])>,
) -> Vec<u8> {
    use mxd2qgz::layers::graphics_3d::{GLOBE_GRAPHICS_LAYER_CLASS_ID, GRAPHICS_LAYER_3D_CLASS_ID};
    use mxd2qgz::objects::element_body::MARKER_ELEMENT_CLASS_ID;
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::geometry::POINT_CLASS_ID;

    let mut data = version.to_le_bytes().to_vec();
    empty_string(&mut data);
    data.extend([1, 0, 2, 0]);
    if !globe {
        data.extend([3, 0, 4, 0]);
    }
    if let Some((class_id, body)) = associated_layer {
        data.extend(class_id);
        data.extend(72_u32.to_le_bytes());
        data.extend(body);
    } else {
        data.extend(if globe {
            GLOBE_GRAPHICS_LAYER_CLASS_ID
        } else {
            GRAPHICS_LAYER_3D_CLASS_ID
        });
        data.extend(71_u32.to_le_bytes());
    }

    data.extend(ENVELOPE_CLASS_ID);
    data.extend(73_u32.to_le_bytes());
    data.extend(1_u16.to_le_bytes());
    for value in [1.0_f64, 2.0, 3.0, 4.0] {
        data.extend(value.to_le_bytes());
    }
    data.extend(2_u32.to_le_bytes());
    data.extend(MARKER_ELEMENT_CLASS_ID);
    data.extend(74_u32.to_le_bytes());
    data.extend(0_u16.to_le_bytes());
    data.extend(4_u16.to_le_bytes());
    empty_string(&mut data);
    empty_string(&mut data);
    data.extend([0; 4 + 32]);

    for index in 0..2 {
        if index == 1 {
            // 第二个元素回引第一个，仍有独立的属性体。
            data.extend(MARKER_ELEMENT_CLASS_ID);
            data.extend(74_u32.to_le_bytes());
        }
        if globe && version >= 2 {
            let size = match version {
                2 => 215,
                3 | 4 => 216,
                _ => 258,
            };
            data.extend(vec![0x55 + 0x11 * index; size]);
            for geometry_version in 6..=version {
                if geometry_version == 6 {
                    data.extend(POINT_CLASS_ID);
                    data.extend(75_u32.to_le_bytes());
                    if index == 0 {
                        data.extend(1_u16.to_le_bytes());
                        data.extend(4_u32.to_le_bytes());
                        data.extend(0_u32.to_le_bytes());
                    }
                } else {
                    data.extend([0; 16]);
                }
            }
        }
    }

    if globe {
        graphics_3d_extensions(&mut data);
        data.extend([11, 0, 12, 0]);
        if version >= 4 {
            data.extend(ENVELOPE_CLASS_ID);
            data.extend(73_u32.to_le_bytes());
            data.extend([0; 16]);
        }
    } else {
        if version >= 2 {
            data.extend(11_u16.to_le_bytes());
        }
        if version >= 3 {
            data.extend([0; 16]);
        }
        if version >= 4 {
            graphics_3d_extensions(&mut data);
        }
        if version >= 5 {
            data.extend(12_u16.to_le_bytes());
        }
    }
    data
}

pub(super) fn lelp_before_container() -> Vec<u8> {
    let mut data = lelp_before_engine();
    data.extend([0; 32 + 8 * 2 + 4 * 2]);
    data
}

pub(super) fn composite_body(nested: &[u8], key: u32) -> Vec<u8> {
    use mxd2qgz::layers::composite_graphics::COMPOSITE_GRAPHICS_LAYER_CLASS_ID;

    let mut data = vec![0; 2 + 4];
    empty_string(&mut data);
    data.extend([0; 6 + 16 + 12]);
    data.extend(nested);
    data.extend([0; 4 + 4]);
    data.extend(COMPOSITE_GRAPHICS_LAYER_CLASS_ID);
    data.extend(key.to_le_bytes());
    data
}

pub(super) fn scene_version_one(associated_entry: &[u8]) -> Vec<u8> {
    let mut data = 1_u16.to_le_bytes().to_vec();
    empty_string(&mut data);
    data.extend([0; 8]);
    data.extend(associated_entry);
    data.extend([0; 16 + 4]);
    data
}
