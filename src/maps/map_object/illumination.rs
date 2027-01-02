//! 照明、几何与边框槽。

use super::*;
use crate::maps::map_decor::read_map_decor_slot_10_1;
use crate::objects::element_decor::{DecorKind10_1, DecorSlot10_1};
use crate::objects::envelope::{ENVELOPE_CLASS_ID, Envelope10_1, read_keyed_envelope_body_10_1};
use crate::objects::geometry::{
    GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, MULTIPATCH_CLASS_ID, MULTIPOINT_CLASS_ID,
    POINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID, read_keyed_geometry_body_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::reader::Reader;

#[derive(Debug, Clone, PartialEq)]
pub enum MapGeometryBody10_1 {
    Envelope(Envelope10_1),
    Geometry(GeometryBody10_1),
}

/// Map 版本 5..=51 照明槽后的定长成员（Load 0x793ff4d0）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostIlluminationFields10_1 {
    pub offset: usize,
    /// IViewManager.ConserveMemory 的 short 原值，原生 Load 在版本小于 35 时改为 0xffff。
    pub short_1a0: u16,
    /// Map::Save 写零，Load 只读到临时变量。
    pub discarded_short: u16,
    /// IViewManager.OutputBandSize 的 LONG 原始位模式。
    pub int_1b0: u32,
    /// IViewManager.DelayBackgroundDraw 的 short 原值。
    pub short_1ac: u16,
    /// IMap.Expanded 的 short 原值。
    pub short_268: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyPostIlluminationFields10_1 {
    pub offset: usize,
    pub short_1a0: Option<u16>,
    pub discarded_short: Option<u16>,
    pub int_1b0: Option<u32>,
    pub short_1ac: Option<u16>,
}

/// DisplayCore.dll IlluminationProps 的磁盘类标识（由 GetClassID 确认）。
pub const ILLUMINATION_PROPS_CLASS_ID: [u8; 16] = [
    0x40, 0x2f, 0x35, 0x1c, 0x8e, 0x29, 0xd3, 0x11, 0x9f, 0x4f, 0x00, 0xc0, 0x4f, 0x6b, 0xc6, 0x19,
];

/// Map 的照明属性槽（新对象体完整消费才登记）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IlluminationSlot10_1 {
    pub object: ObjectSlot10_1,
    pub body: Option<IlluminationProps10_1>,
}

/// 10.1 的 IlluminationProps 体（DisplayCore.dll Load 0x6ebab040）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IlluminationProps10_1 {
    pub version: u16,
    /// 原生 AfStreamRead(_WKSPointZ *) 读入的三个 double。
    pub point: [f64; 3],
    /// 尾随 double，保留原始数值。
    pub value: f64,
}

impl SuffixReader<'_> {
    pub(super) fn read_illumination(&mut self, result: &mut MapSuffix10_1) {
        let version = self.version;
        let max_bytes = self.max_bytes;
        let at_illumination = matches!(
            self.stop,
            Some(
                MapSuffixStop::AfterPostBookmarkPrefix {
                    standalone_table_count: 0
                } | MapSuffixStop::AfterStandaloneTables
            )
        );
        result.legacy_illumination = if at_illumination && version < 4 {
            let offset = self.trial.position();
            self.trial.read_bytes(32).ok().map(|bytes| {
                self.stop = Some(MapSuffixStop::AfterIllumination);
                let values = std::array::from_fn(|i| {
                    u64::from_le_bytes(bytes[i * 8..][..8].try_into().expect("固定长度"))
                });
                (offset, values)
            })
        } else {
            None
        };
        result.illumination = if at_illumination && version >= 4 {
            let slot = read_illumination_slot(&mut self.trial, &mut self.trial_table).ok();
            if slot.is_some() {
                self.stop = Some(MapSuffixStop::AfterIllumination);
            }
            slot
        } else {
            None
        };
        result.legacy_illumination_fields = if version < 5
            && (result.illumination.is_some() || result.legacy_illumination.is_some())
        {
            read_legacy_post_illumination_fields(&mut self.trial, version).ok()
        } else {
            None
        };
        result.post_illumination = if result.illumination.is_some() && version >= 5 {
            read_post_illumination_fields_10_1(&mut self.trial, version).ok()
        } else {
            None
        };
        if result.post_illumination.is_some() {
            self.stop = Some(MapSuffixStop::AfterIlluminationFields);
        }
        if result.legacy_illumination_fields.is_some()
            || (version == 5 && result.post_illumination.is_some())
        {
            self.stop = Some(MapSuffixStop::Complete);
        }
        result.post_illumination_geometry = if version >= 6 && result.post_illumination.is_some() {
            read_post_illumination_geometry_10_1(
                &mut self.trial,
                &mut self.trial_table,
                max_bytes,
                self.version,
            )
            .ok()
            .flatten()
        } else {
            None
        };
        result.post_illumination_null_geometry = result
            .post_illumination_geometry
            .as_ref()
            .and_then(|(slot, _)| (slot.entry == ObjectEntry10_1::Null).then_some(*slot));
        if result.post_illumination_geometry.is_some() {
            self.stop = Some(if result.post_illumination_null_geometry.is_some() {
                MapSuffixStop::AfterNullGeometry
            } else {
                MapSuffixStop::AfterGeometry
            });
        }
        result.post_illumination_border = if result.post_illumination_geometry.is_some() {
            let offset = self.trial.position();
            read_map_decor_slot_10_1(
                &mut self.trial,
                &mut self.trial_table,
                max_bytes,
                DecorKind10_1::Border,
            )
            .ok()
            .flatten()
            .map(|slot| (offset, slot))
        } else {
            None
        };
        result.post_illumination_null_border =
            result
                .post_illumination_border
                .as_ref()
                .and_then(|(offset, slot)| {
                    matches!(slot, DecorSlot10_1::Null).then_some(ObjectSlot10_1 {
                        offset: *offset,
                        entry: ObjectEntry10_1::Null,
                    })
                });
        if version == 6 && result.post_illumination_border.is_some() {
            self.stop = Some(MapSuffixStop::Complete);
        } else if result.post_illumination_border.is_some() {
            self.stop = Some(MapSuffixStop::AfterNullBorder);
        }
    }
}

/// 从已确认的照明槽末尾读取 Map 版本 5..=51 的定长成员；失败不推进游标。
/// 调用方须先按完整对象流顺序确认版本、照明槽和本段起点。
pub fn read_post_illumination_fields_10_1(
    reader: &mut Reader<'_>,
    map_version: u16,
) -> io::Result<PostIlluminationFields10_1> {
    if !(5..=51).contains(&map_version) {
        return Err(io::Error::new(ErrorKind::InvalidData, "不支持的 Map 版本"));
    }
    let mut trial = reader.clone();
    let fields = PostIlluminationFields10_1 {
        offset: trial.position(),
        short_1a0: trial.read_u16_le()?,
        discarded_short: trial.read_u16_le()?,
        int_1b0: trial.read_u32_le()?,
        short_1ac: trial.read_u16_le()?,
        short_268: trial.read_u16_le()?,
    };
    *reader = trial;
    Ok(fields)
}

fn read_legacy_post_illumination_fields(
    reader: &mut Reader<'_>,
    version: u16,
) -> io::Result<LegacyPostIlluminationFields10_1> {
    let mut trial = reader.clone();
    let fields = LegacyPostIlluminationFields10_1 {
        offset: trial.position(),
        short_1a0: (version >= 2).then(|| trial.read_u16_le()).transpose()?,
        discarded_short: (version >= 2).then(|| trial.read_u16_le()).transpose()?,
        int_1b0: (version >= 2).then(|| trial.read_u32_le()).transpose()?,
        short_1ac: (version >= 3).then(|| trial.read_u16_le()).transpose()?,
    };
    *reader = trial;
    Ok(fields)
}

/// 从照明后定长字段末尾试读 IGeometry 槽的空引用。
///
/// 仅在调用方已确认 Map 版本及本槽起点时使用；非空对象的接口兼容性和
/// 对象体尚未闭合，返回 `None` 并保持游标不变。截断同样不推进游标。
pub fn read_post_illumination_null_geometry_10_1(
    reader: &mut Reader<'_>,
    map_version: u16,
) -> io::Result<Option<ObjectSlot10_1>> {
    if !(23..=51).contains(&map_version) {
        return Err(io::Error::new(ErrorKind::InvalidData, "不支持的 Map 版本"));
    }
    read_null_object_slot_10_1(reader)
}

/// 读取 Map.dll 10.1 在 0x793fffe1 请求的 IGeometry 槽。
/// 非空未知类停在槽起点，已知类只在完整读取后提交引用。
fn read_post_illumination_geometry_10_1(
    reader: &mut Reader<'_>,
    refs: &mut RefTable10_1,
    max_bytes: usize,
    map_version: u16,
) -> io::Result<Option<(ObjectSlot10_1, Option<MapGeometryBody10_1>)>> {
    if !(6..=51).contains(&map_version) {
        return Err(io::Error::new(ErrorKind::InvalidData, "不支持的 Map 版本"));
    }
    let mut trial = reader.clone();
    let mut staged = refs.clone();
    let offset = trial.position();
    let entry = read_object_entry_10_1(&mut trial, &mut staged)?;
    let parsed = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { key, .. }
            if matches!(
                staged.registered_class(key),
                Some(
                    ENVELOPE_CLASS_ID
                        | POINT_CLASS_ID
                        | MULTIPOINT_CLASS_ID
                        | POLYLINE_CLASS_ID
                        | POLYGON_CLASS_ID
                        | GEOMETRY_BAG_CLASS_ID
                        | MULTIPATCH_CLASS_ID
                )
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: ENVELOPE_CLASS_ID,
            key,
        } => Some(MapGeometryBody10_1::Envelope(
            read_keyed_envelope_body_10_1(&mut trial, max_bytes, &mut staged, key)?,
        )),
        ObjectEntry10_1::NewObject {
            class_id:
                class_id @ (POINT_CLASS_ID
                | MULTIPOINT_CLASS_ID
                | POLYLINE_CLASS_ID
                | POLYGON_CLASS_ID
                | GEOMETRY_BAG_CLASS_ID
                | MULTIPATCH_CLASS_ID),
            key,
        } => Some(MapGeometryBody10_1::Geometry(
            read_keyed_geometry_body_10_1(&class_id, key, &mut trial, max_bytes, &mut staged)?,
        )),
        _ => return Ok(None),
    };
    *reader = trial;
    *refs = staged;
    Ok(Some((ObjectSlot10_1 { offset, entry }, parsed)))
}

fn read_null_object_slot_10_1(reader: &mut Reader<'_>) -> io::Result<Option<ObjectSlot10_1>> {
    let mut trial = reader.clone();
    let offset = trial.position();
    if trial.read_bytes(16)?.iter().any(|&byte| byte != 0) {
        return Ok(None);
    }
    *reader = trial;
    Ok(Some(ObjectSlot10_1 {
        offset,
        entry: ObjectEntry10_1::Null,
    }))
}

/// 无键读取 10.1 IlluminationProps 对象体（DisplayCore.dll 0x6ebab040，有符号版本门 <= 1）。
pub(crate) fn read_illumination_body_10_1(
    reader: &mut Reader<'_>,
) -> io::Result<IlluminationProps10_1> {
    let version = reader.read_u16_le()?;
    if version as i16 > 1 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "不支持的 IlluminationProps 版本",
        ));
    }
    let point = [
        reader.read_f64_le()?,
        reader.read_f64_le()?,
        reader.read_f64_le()?,
    ];
    let value = reader.read_f64_le()?;
    Ok(IlluminationProps10_1 {
        version,
        point,
        value,
    })
}

fn read_illumination_slot(
    reader: &mut Reader<'_>,
    table: &mut RefTable10_1,
) -> io::Result<IlluminationSlot10_1> {
    // 先读头和体，完整识别后才提交游标和新键；未知体不能安全跳过。
    let mut trial = reader.clone();
    let offset = trial.position();
    let mut staged = table.clone();
    let entry = read_object_entry_10_1(&mut trial, &mut staged)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { key, .. }
            if staged.registered_class(key) == Some(ILLUMINATION_PROPS_CLASS_ID) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: ILLUMINATION_PROPS_CLASS_ID,
            ..
        } => Some(read_illumination_body_10_1(&mut trial)?),
        _ => {
            return Err(io::Error::new(ErrorKind::InvalidData, "未知的照明属性对象"));
        }
    };
    *reader = trial;
    *table = staged;
    Ok(IlluminationSlot10_1 {
        object: ObjectSlot10_1 { offset, entry },
        body,
    })
}

#[cfg(test)]
mod illumination_tests {
    use super::*;

    #[test]
    fn illumination_back_reference_uses_registered_class() {
        let mut bytes = ILLUMINATION_PROPS_CLASS_ID.to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend([0; 34]);
        let mut table = RefTable10_1::new();
        let mut truncated = Reader::new(&bytes[..bytes.len() - 1]);
        assert!(read_illumination_slot(&mut truncated, &mut table).is_err());
        assert_eq!(truncated.position(), 0);
        assert!(!table.contains(1));

        let mut reader = Reader::new(&bytes);
        assert!(
            read_illumination_slot(&mut reader, &mut table)
                .unwrap()
                .body
                .is_some()
        );
        assert_eq!(reader.position(), bytes.len());

        let mut reference = MAP_CLASS_ID.to_vec();
        reference.extend(1_u32.to_le_bytes());
        let mut reader = Reader::new(&reference);
        let slot = read_illumination_slot(&mut reader, &mut table).unwrap();
        assert_eq!(
            slot.object.entry,
            ObjectEntry10_1::BackReference {
                class_id: MAP_CLASS_ID,
                key: 1
            }
        );
        assert!(slot.body.is_none());
        assert_eq!(reader.position(), reference.len());

        let mut table = RefTable10_1::new();
        read_object_entry_10_1(&mut Reader::new(&reference), &mut table).unwrap();
        let mut reader = Reader::new(&bytes);
        assert!(read_illumination_slot(&mut reader, &mut table).is_err());
        assert_eq!(reader.position(), 0);
        assert_eq!(table.registered_class(1), Some(MAP_CLASS_ID));
    }
}
