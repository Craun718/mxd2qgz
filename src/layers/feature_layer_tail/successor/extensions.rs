use super::*;
use crate::layers::annotate_props::{
    EDIT_TEMPLATE_MANAGER_CLASS_ID, read_edit_template_manager_body_10_1,
};
use crate::layers::globe_layer_properties::{
    GLOBE_LAYER_PROPERTIES_CLASS_ID, read_bounded_globe_layer_properties,
};
use crate::layers::hatch_layer_extension::read_bounded_hatch_layer_extension;
use crate::layers::layer_extensions::{
    DYNAMIC_TILED_LAYER_PROPERTIES_CLASS_ID, SERVER_LAYER_EXTENSION_CLASS_ID,
    read_bounded_dynamic_tiled_layer_properties, read_bounded_e2_layer_extension_values,
    read_bounded_extension_property_set, read_bounded_feature_service_layer_edit_extension,
    read_bounded_representation_layer_extension, read_bounded_server_layer_extension,
};
use crate::layers::route_layer_extension::read_bounded_route_layer_extension;
use crate::layers::scene_layer_properties::{
    is_scene_layer_properties, read_bounded_scene_layer_properties,
};
use crate::layers::time_layer_track_extension::read_bounded_time_layer_track_extension;
use crate::layers::tracking_filter_layer_extension::read_bounded_tracking_filter_layer_extension;
use crate::objects::property_set::PROPERTY_SET_CLASS_ID;

impl SuccessorReader<'_, '_> {
    pub(super) fn read_extensions(
        &mut self,
        result: &mut FeatureLayerSuccessor10_1,
    ) -> io::Result<()> {
        // ㉔ 图层扩展段（版本 ≥0xb；LayerLib.dll ExtensionHelper::
        //    LoadExtensions 格式，第十轮按样本 `0xfcb..0x116a` 修正：每条 =
        //    [int64 尺寸][16 字节 CLSID][体]，**无对象键**（ExtensionHelper
        //    直接按 CLSID 实例化，不经对象流登记；尺寸 = 体字节数，不含
        //    CLSID 与尺寸字段本身——样本声明 387、体 0xfe7..0x116a 恰 387）。
        //    第九轮「[CLSID][键][体]、尺寸覆盖三者」的记录撤销。已知类
        //    已确认的扩展体（EditTemplateManager 键参数恒 0）；其余类
        //    为停止点（回退到该条目 [int64 尺寸] 字段起点，该条目整体不
        //    消费）。
        if self.stop.is_none() && (self.fl_version as i16) >= 0xb {
            let count = i32::from_le_bytes(self.trial.read_bytes(4)?.try_into().unwrap());
            result.extension_count = Some(count);
            for _ in 0..count.max(0) as usize {
                let entry_offset = self.trial.position();
                let pre_entry_table = self.staged_table.clone();
                let size = i64::from_le_bytes(self.trial.read_bytes(8)?.try_into().unwrap());
                // 16 字节 CLSID（无键；全零类标识按未闭合停止，防静默错位）。
                let mut class_id = [0u8; 16];
                class_id.copy_from_slice(self.trial.read_bytes(16)?);
                if class_id == EDIT_TEMPLATE_MANAGER_CLASS_ID {
                    // 体长 = 声明尺寸（不含 CLSID）。object_start 从 CLSID
                    // 之后起算；ETM 体读取键参数恒 0（扩展段无 ObjectStream
                    // 键）。
                    let object_start = self.trial.position();
                    let body = read_edit_template_manager_body_10_1(
                        &mut self.trial,
                        self.max_bytes,
                        &mut self.staged_table,
                        0,
                    )?;
                    let consumed = self.trial.position() - object_start;
                    if consumed != usize::try_from(size).unwrap_or(usize::MAX) {
                        // 尺寸字段与实际消费不一致：原生不校验（已
                        // 知类不使用尺寸），显式报错较严（防静默
                        // 错位）；错误整体回退。
                        return Err(io::Error::new(
                            ErrorKind::InvalidData,
                            format!(
                                "EditTemplateManager 扩展条目 offset 0x{entry_offset:x}: \
                                 声明尺寸 {size} 与实际消费 {consumed} 不一致（原生不校验，\
                                 本读取器显式拒绝）"
                            ),
                        ));
                    }
                    result
                        .extensions
                        .push(LayerExtension10_1::EditTemplateManager(Box::new(body)));
                } else if matches!(
                    class_id,
                    PROPERTY_SET_CLASS_ID
                        | SERVER_LAYER_EXTENSION_CLASS_ID
                        | REPRESENTATION_LAYER_EXTENSION_CLASS_ID
                        | ROUTE_LAYER_EXTENSION_CLASS_ID
                        | HATCH_LAYER_EXTENSION_CLASS_ID
                        | TRACKING_FILTER_LAYER_EXTENSION_CLASS_ID
                        | E2_LAYER_EXTENSION_VALUES_CLASS_ID
                        | FEATURE_SERVICE_LAYER_EDIT_EXTENSION_CLASS_ID
                        | GLOBE_LAYER_PROPERTIES_CLASS_ID
                        | TIME_LAYER_TRACK_EXTENSION_CLASS_ID
                        | DYNAMIC_TILED_LAYER_PROPERTIES_CLASS_ID
                ) || is_scene_layer_properties(class_id)
                {
                    let size = usize::try_from(size)
                        .ok()
                        .filter(|&size| size <= self.max_bytes)
                        .ok_or_else(|| {
                            io::Error::new(ErrorKind::InvalidData, "图层扩展体长度超过限额")
                        })?;
                    let bytes = (size != 0)
                        .then(|| self.trial.read_bytes(size))
                        .transpose()?;
                    let extension = match class_id {
                        PROPERTY_SET_CLASS_ID => LayerExtension10_1::PropertySet(
                            bytes
                                .map(|bytes| {
                                    read_bounded_extension_property_set(
                                        bytes,
                                        self.max_bytes,
                                        &mut self.staged_table,
                                    )
                                })
                                .transpose()?,
                        ),
                        SERVER_LAYER_EXTENSION_CLASS_ID => {
                            LayerExtension10_1::ServerLayerExtension(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_server_layer_extension(
                                            bytes,
                                            self.max_bytes,
                                            &mut self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        class if is_scene_layer_properties(class) => {
                            LayerExtension10_1::SceneLayerProperties(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_scene_layer_properties(
                                            bytes,
                                            self.max_bytes,
                                            &mut self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        DYNAMIC_TILED_LAYER_PROPERTIES_CLASS_ID => {
                            LayerExtension10_1::DynamicTiledLayerProperties(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_dynamic_tiled_layer_properties(
                                            bytes,
                                            self.max_bytes,
                                            &mut self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        GLOBE_LAYER_PROPERTIES_CLASS_ID => {
                            LayerExtension10_1::GlobeLayerProperties(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_globe_layer_properties(
                                            bytes,
                                            self.max_bytes,
                                            &mut self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        TIME_LAYER_TRACK_EXTENSION_CLASS_ID => {
                            LayerExtension10_1::TimeLayerTrackExtension(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_time_layer_track_extension(
                                            bytes,
                                            self.max_bytes,
                                            &mut self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        FEATURE_SERVICE_LAYER_EDIT_EXTENSION_CLASS_ID => {
                            LayerExtension10_1::FeatureServiceLayerEditExtension(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_feature_service_layer_edit_extension(
                                            bytes,
                                            self.max_bytes,
                                            &mut self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        E2_LAYER_EXTENSION_VALUES_CLASS_ID => {
                            LayerExtension10_1::E2LayerExtensionValues(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_e2_layer_extension_values(
                                            bytes,
                                            &self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        TRACKING_FILTER_LAYER_EXTENSION_CLASS_ID => {
                            LayerExtension10_1::TrackingFilterLayerExtension(
                                bytes
                                    .map(|bytes| {
                                        read_bounded_tracking_filter_layer_extension(
                                            bytes,
                                            self.max_bytes,
                                            &mut self.staged_table,
                                        )
                                    })
                                    .transpose()?,
                            )
                        }
                        ROUTE_LAYER_EXTENSION_CLASS_ID => LayerExtension10_1::RouteLayerExtension(
                            bytes
                                .map(|bytes| {
                                    read_bounded_route_layer_extension(
                                        bytes,
                                        self.max_bytes,
                                        &mut self.staged_table,
                                    )
                                })
                                .transpose()?,
                        ),
                        HATCH_LAYER_EXTENSION_CLASS_ID => LayerExtension10_1::HatchLayerExtension(
                            bytes
                                .map(|bytes| {
                                    read_bounded_hatch_layer_extension(
                                        bytes,
                                        self.max_bytes,
                                        &mut self.staged_table,
                                    )
                                })
                                .transpose()?,
                        ),
                        _ => LayerExtension10_1::RepresentationLayerExtension(
                            bytes
                                .map(read_bounded_representation_layer_extension)
                                .transpose()?,
                        ),
                    };
                    result.extensions.push(extension);
                } else {
                    self.stop =
                        Some(SuccessorStop10_1::LayerExtensionUnsupported { class_id, size });
                    self.trial = reposition_to(self.origin, entry_offset);
                    self.staged_table = pre_entry_table;
                }
                if self.stop.is_some() {
                    break;
                }
            }
        }

        Ok(())
    }
}
