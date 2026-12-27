//! 旧版遮罩标量与标注对象。

use super::*;
use crate::maps::maplex::{
    MAPLEX_ANNOTATE_MAP_CLASS_ID, MaplexAnnotateMap10_1,
    read_annotate_map as read_maplex_annotate_map,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::reader::Reader;

#[derive(Debug, Clone, PartialEq)]
pub enum LegacyAnnotateMapBody10_1 {
    AnnotateMap { version: i16 },
    Maplex(Box<MaplexAnnotateMap10_1>),
}

// 0x79403ec0 对 v20–v27 先读零 LONG，v21 起读 short，v25–v27 再读零 LONG。
pub(super) fn read_legacy_masking(
    reader: &mut Reader<'_>,
    version: u16,
) -> io::Result<Option<u16>> {
    if reader.read_u32_le()? != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "旧 Map 遮罩 LONG 非零",
        ));
    }
    let short = (version >= 21).then(|| reader.read_u16_le()).transpose()?;
    if (25..=27).contains(&version) && reader.read_u32_le()? != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "旧 Map 遮罩第二个 LONG 非零",
        ));
    }
    Ok(short)
}

pub(super) fn read_legacy_annotate_map(
    reader: &mut Reader<'_>,
    limit: usize,
    refs: &mut RefTable10_1,
) -> io::Result<(ObjectSlot10_1, Option<LegacyAnnotateMapBody10_1>)> {
    const ANNOTATE_MAP: [u8; 16] = [
        0x02, 0x90, 0x43, 0x8c, 0xec, 0x14, 0xd2, 0x11, 0xa2, 0x7e, 8, 0, 9, 0xb6, 0xf2, 0x2b,
    ];
    let offset = reader.position();
    let entry = read_object_entry_10_1(reader, refs)?;
    let body = match entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { key, .. }
            if matches!(
                refs.registered_class(key),
                Some(ANNOTATE_MAP | MAPLEX_ANNOTATE_MAP_CLASS_ID)
            ) =>
        {
            None
        }
        ObjectEntry10_1::NewObject {
            class_id: ANNOTATE_MAP,
            ..
        } => {
            // Annotation.dll 0x6b1c6910 只读有符号的类版本。
            let version = reader.read_u16_le()? as i16;
            if version > 1 {
                return Err(io::Error::new(
                    ErrorKind::InvalidData,
                    "AnnotateMap 版本超过 1",
                ));
            }
            Some(LegacyAnnotateMapBody10_1::AnnotateMap { version })
        }
        ObjectEntry10_1::NewObject {
            class_id: MAPLEX_ANNOTATE_MAP_CLASS_ID,
            ..
        } => {
            let body = read_maplex_annotate_map(reader, limit, refs)?;
            Some(LegacyAnnotateMapBody10_1::Maplex(Box::new(body)))
        }
        _ => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "不支持的 IAnnotateMap 类",
            ));
        }
    };
    Ok((ObjectSlot10_1 { offset, entry }, body))
}
