//! MapServerLayer.dll 10.1 的 `MapServerBasicSublayer` 四类共用对象体。
//!
//! 静态证据（MapServerLayer.dll 10.1.0.3035，ImageBase `0x79e20000`，SHA-256
//! `59957732405d0ada878e85d002cc465f271b1b25fe56fdcef97faced0f8a6d03`）：
//! - 四类 `IPersistStream` 虚表共用 `Load 0x79e6bf10` 与 `Save 0x79e6c4a0`：
//!   - Basic `2FEA41B6-D3EF-41AC-B037-622DF3C1388D`（虚表 `0x79ebf130`，`GetClassID 0x79e39bb0`）
//!   - Find `F252D55C-D9F0-4DD7-A760-7470C66BD484`（虚表 `0x79ebf638`，`GetClassID 0x79e3a560`）
//!   - Identify `4289879C-9CE3-43A4-9F13-5CE7FBA5CEB7`（虚表 `0x79ebfb1c`，`GetClassID 0x79e3b110`）
//!   - Query `FC69B23B-9959-4DC8-AE26-3BA6F6386498`（虚表 `0x79ec1150`，`GetClassID 0x79e4f290`）
//! - `Load` 版本门 `0x79e6bf5c–0x79e6bf61` 为有符号 `i16 <= 11`（超出返回 `E_FAIL`）；
//!   `Save` 版本表 `0x79ebbce0` 为 `(-1, 4, 8, 8, 11)`。
//! - 嵌套接口槽 IID：
//!   - 子图层循环（`0x79e6c083`）：`0x79ebe8c8` = `ILayer`（`34C20002-4D3C-11D0-92D8-00805F7C28B0`）；
//!   - 图例组循环（`0x79e6c147`）：`0x79ec366c` = `ILegendGroup`（`167C5E9F-AF20-11D1-8817-080009EC732A`）；
//!   - 图例项槽（`0x79e6c1b3`）：`0x79ec367c` = `ILegendItem`（`52AA5BC0-CB21-11D0-87F9-080009EC732A`）；
//!   - 两个包络槽（`0x79e6c1d6`、`0x79e6c1fe`）：`0x79ebc320` = `IEnvelope`（`1B077914-38C5-11D0-92D2-00805F7C28B0`）。
//! - v2 独有分支（`0x79e6c264–0x79e6c282`）：仅 `version == 2` 读取一个 2 字节短整并丢弃。
//! - v6 私有帮助器 `0x79e71970`：读取 `i32` 计数（`<= 0` 跳过），循环读取 `i32` 写入 `ILongArray`。
//! - v8 扩展加载（`0x79e6c3c0`）：IAT `0x79ebb450` =
//!   `LayerLib.dll!?LoadExtensions@ExtensionHelper@@YAJPAV?$BaseArray@PAUIUnknown@@@@PAUIStream@@@Z`。

use crate::layers::feature_layer_tail::{
    LEGEND_GROUP_CLASS_ID, LegendGroupPrefix10_1, read_legend_group_body_10_1,
};
use crate::layers::layer_extensions::{
    LayerExtensionEntry10_1, read_layer_extensions_preserving_unknown_10_1,
};
use crate::layers::layer_list::{LayerBodyPrefix10_1, read_complete_layer_body_10_1};
use crate::layers::legend_item::{
    HORIZONTAL_LEGEND_ITEM_CLASS_ID, HorizontalLegendItemBody10_1,
    read_horizontal_legend_item_body_10_1,
};
use crate::layers::legend_item_family::{
    HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID, HorizontalBarLegendItemBody10_1,
    NESTED_LEGEND_ITEM_CLASS_ID, NestedLegendItemBody10_1, VERTICAL_LEGEND_ITEM_CLASS_ID,
    VerticalLegendItemBody10_1, read_horizontal_bar_legend_item_body_10_1,
    read_nested_legend_item_body_10_1, read_vertical_legend_item_body_10_1,
};
use crate::maps::layer_masking::{LayerMaskingSupport10_1, known_layer_masking_support_10_1};
use crate::maps::map_object::MAP_CLASS_ID;
use crate::objects::envelope::{ENVELOPE_CLASS_ID, Envelope10_1, read_envelope_10_1};
use crate::storage::class_id_hex;
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// 防止恶意或异常流中的递归子图层导致栈溢出。
const MAX_SUBLAYER_NESTING_DEPTH: usize = 32;

/// `MapServerBasicSublayer`：`2FEA41B6-D3EF-41AC-B037-622DF3C1388D`。
pub const MAP_SERVER_BASIC_SUBLAYER_CLASS_ID: [u8; 16] = [
    0xb6, 0x41, 0xea, 0x2f, 0xef, 0xd3, 0xac, 0x41, 0xb0, 0x37, 0x62, 0x2d, 0xf3, 0xc1, 0x38, 0x8d,
];

/// `MapServerFindSublayer`：`F252D55C-D9F0-4DD7-A760-7470C66BD484`。
pub const MAP_SERVER_FIND_SUBLAYER_CLASS_ID: [u8; 16] = [
    0x5c, 0xd5, 0x52, 0xf2, 0xf0, 0xd9, 0xd7, 0x4d, 0xa7, 0x60, 0x74, 0x70, 0xc6, 0x6b, 0xd4, 0x84,
];

/// `MapServerIdentifySublayer`：`4289879C-9CE3-43A4-9F13-5CE7FBA5CEB7`。
pub const MAP_SERVER_IDENTIFY_SUBLAYER_CLASS_ID: [u8; 16] = [
    0x9c, 0x87, 0x89, 0x42, 0xe3, 0x9c, 0xa4, 0x43, 0x9f, 0x13, 0x5c, 0xe7, 0xfb, 0xa5, 0xce, 0xb7,
];

/// `MapServerQuerySublayer`：`FC69B23B-9959-4DC8-AE26-3BA6F6386498`。
pub const MAP_SERVER_QUERY_SUBLAYER_CLASS_ID: [u8; 16] = [
    0x3b, 0xb2, 0x69, 0xfc, 0x59, 0x99, 0xc8, 0x4d, 0xae, 0x26, 0x3b, 0xa6, 0xf6, 0x38, 0x64, 0x98,
];

/// 判断 CLSID 是否属于共用 `Load 0x79e6bf10` 的四个 `MapServerBasicSublayer` 类。
pub fn is_map_server_basic_sublayer(class_id: &[u8; 16]) -> bool {
    matches!(
        *class_id,
        MAP_SERVER_BASIC_SUBLAYER_CLASS_ID
            | MAP_SERVER_FIND_SUBLAYER_CLASS_ID
            | MAP_SERVER_IDENTIFY_SUBLAYER_CLASS_ID
            | MAP_SERVER_QUERY_SUBLAYER_CLASS_ID
    )
}

/// 普通对象槽的结果（区分空槽、同键回引与新对象体）。
#[derive(Debug, Clone, PartialEq)]
pub struct MapServerSublayerObject10_1<T> {
    pub entry: ObjectEntry10_1,
    pub body: Option<Box<T>>,
}

/// 子 `ILayer` 槽中的新对象体。
#[derive(Debug, Clone, PartialEq)]
pub enum MapServerSublayerChildBody10_1 {
    MapServerSublayer(Box<MapServerBasicSublayer10_1>),
    OtherLayer(Box<LayerBodyPrefix10_1>),
}

/// `ILegendItem` 槽（IID `52AA5BC0-CB21-11D0-87F9-080009EC732A`）中的新对象体。
#[derive(Debug, Clone, PartialEq)]
pub enum MapServerSublayerLegendItemBody10_1 {
    Horizontal(Box<HorizontalLegendItemBody10_1>),
    HorizontalBar(Box<HorizontalBarLegendItemBody10_1>),
    Nested(Box<NestedLegendItemBody10_1>),
    Vertical(Box<VerticalLegendItemBody10_1>),
}

/// MapServerLayer.dll 10.1 的 `MapServerBasicSublayer` 家族对象体。
#[derive(Debug, Clone, PartialEq)]
pub struct MapServerBasicSublayer10_1 {
    /// 有符号版本 `i16`（原生 `Load 0x79e6bf10` 接受 `<= 11`）。
    pub version: i16,
    /// `edi+0x60` 4 字节标量。
    pub long_60: i32,
    /// `edi+0x64` 字符串。
    pub string_64: String,
    /// `edi+0x68` 短整。
    pub short_68: i16,
    /// `edi+0x70` 8 字节原值。
    pub double_70: [u8; 8],
    /// `edi+0x78` 8 字节原值。
    pub double_78: [u8; 8],
    /// `edi+0x80`、`0x82`、`0x84`、`0x86` 四个短整。
    pub shorts_80_86: [i16; 4],
    /// 子 `ILayer` 计数（`<= 0` 时跳过循环）。
    pub sublayer_count: i32,
    /// 子 `ILayer` 列表。
    pub sublayers: Vec<MapServerSublayerObject10_1<MapServerSublayerChildBody10_1>>,
    /// `ILegendGroup` 计数（`<= 0` 时跳过循环）。
    pub legend_group_count: i32,
    /// `ILegendGroup` 列表。
    pub legend_groups: Vec<MapServerSublayerObject10_1<LegendGroupPrefix10_1>>,
    /// `edi+0xa8` 普通 `ILegendItem` 槽。
    pub legend_item: MapServerSublayerObject10_1<MapServerSublayerLegendItemBody10_1>,
    /// `edi+0xac` 普通 `IEnvelope` 槽。
    pub envelope_ac: MapServerSublayerObject10_1<Envelope10_1>,
    /// `edi+0xb0` 普通 `IEnvelope` 槽。
    pub envelope_b0: MapServerSublayerObject10_1<Envelope10_1>,
    /// `edi+0xb4` 短整。
    pub short_b4: i16,
    /// `version >= 2` 时的 `edi+0xec` 字符串。
    pub string_ec: Option<String>,
    /// 仅 `version == 2` 时读取并丢弃的短整（`0x79e6c264–0x79e6c282`）。
    pub v2_only_short: Option<i16>,
    /// `version >= 3` 时的 `edi+0xf8` 8 字节原值。
    pub double_f8: Option<[u8; 8]>,
    /// `version >= 3` 时的 `edi+0x100` 8 字节原值。
    pub double_100: Option<[u8; 8]>,
    /// `version >= 4` 时的 `edi+0xf0` 字符串。
    pub string_f0: Option<String>,
    /// `version >= 4` 时的 `edi+0xf4` 字符串。
    pub string_f4: Option<String>,
    /// `version >= 5` 时的 `edi+0x110` 字符串。
    pub string_110: Option<String>,
    /// `version >= 6` 时的 `edi+0xe0` `ILongArray`（含原始有符号计数）。
    pub long_array_e0: Option<(i32, Vec<i32>)>,
    /// `version >= 7` 时的 `edi+0x114` 短整。
    pub short_114: Option<i16>,
    /// `version >= 8` 时的 `edi+0x11c` 扩展集合。
    pub extensions: Option<Vec<LayerExtensionEntry10_1>>,
    /// `version >= 9` 时的 `edi+0x134`、`0x136` 两个短整。
    pub shorts_134_136: Option<[i16; 2]>,
    /// `version >= 10` 时的 `edi+0xe8` 短整。
    pub short_e8: Option<i16>,
    /// `version >= 11` 时的 `edi+0x138` 8 字节原值。
    pub double_138: Option<[u8; 8]>,
    /// `version >= 11` 时的 `edi+0x140` 4 字节标量。
    pub long_140: Option<i32>,
}

fn read_bytes_8(r: &mut Reader<'_>) -> io::Result<[u8; 8]> {
    Ok(r.read_bytes(8)?
        .try_into()
        .expect("read_bytes(8) 应恰好返回 8 字节"))
}

fn unsupported(class_id: &[u8; 16], context: &str) -> io::Error {
    io::Error::new(
        ErrorKind::Unsupported,
        format!("{context}: 不支持的类 {}", class_id_hex(class_id)),
    )
}

fn read_checked_count(
    r: &mut Reader<'_>,
    min_entry_bytes: usize,
    what: &str,
) -> io::Result<(i32, usize)> {
    let count = r.read_u32_le()? as i32;
    let iterations = count.max(0) as usize;
    if iterations > r.remaining() / min_entry_bytes {
        return Err(io::Error::new(
            ErrorKind::UnexpectedEof,
            format!("{what}计数 {count} 超出剩余字节"),
        ));
    }
    Ok((count, iterations))
}

fn read_envelope_slot(
    r: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    what: &str,
) -> io::Result<MapServerSublayerObject10_1<Envelope10_1>> {
    let mut entry = read_object_entry_10_1(r, refs)?;
    let body = match &mut entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            if refs.contains_map(*key) {
                return Err(unsupported(&MAP_CLASS_ID, what));
            }
            let candidate = refs.registered_class(*key).unwrap_or(*class_id);
            if candidate != ENVELOPE_CLASS_ID {
                return Err(unsupported(&candidate, what));
            }
            *class_id = candidate;
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } => {
            if *class_id != ENVELOPE_CLASS_ID {
                return Err(unsupported(class_id, what));
            }
            Some(Box::new(read_envelope_10_1(r, max_bytes, refs)?))
        }
    };
    Ok(MapServerSublayerObject10_1 { entry, body })
}

fn read_sublayer_slot(
    r: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    depth: usize,
) -> io::Result<MapServerSublayerObject10_1<MapServerSublayerChildBody10_1>> {
    let mut entry = read_object_entry_10_1(r, refs)?;
    let body = match &mut entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            if refs.contains_map(*key) {
                return Err(unsupported(
                    &MAP_CLASS_ID,
                    "MapServerBasicSublayer 子 ILayer 回引",
                ));
            }
            let candidate = refs.registered_class(*key).unwrap_or(*class_id);
            if !is_map_server_basic_sublayer(&candidate)
                && known_layer_masking_support_10_1(&candidate)
                    == LayerMaskingSupport10_1::Unresolved
            {
                return Err(unsupported(
                    &candidate,
                    "MapServerBasicSublayer 子 ILayer 回引",
                ));
            }
            *class_id = candidate;
            None
        }
        ObjectEntry10_1::NewObject { class_id, .. } => {
            if is_map_server_basic_sublayer(class_id) {
                Some(Box::new(MapServerSublayerChildBody10_1::MapServerSublayer(
                    Box::new(read_map_server_basic_sublayer_depth(
                        r,
                        max_bytes,
                        refs,
                        depth + 1,
                    )?),
                )))
            } else {
                Some(Box::new(MapServerSublayerChildBody10_1::OtherLayer(
                    Box::new(read_complete_layer_body_10_1(
                        r, *class_id, max_bytes, refs,
                    )?),
                )))
            }
        }
    };
    Ok(MapServerSublayerObject10_1 { entry, body })
}

fn read_legend_group_slot(
    r: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapServerSublayerObject10_1<LegendGroupPrefix10_1>> {
    let mut entry = read_object_entry_10_1(r, refs)?;
    let body = match &mut entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            if refs.contains_map(*key) {
                return Err(unsupported(
                    &MAP_CLASS_ID,
                    "MapServerBasicSublayer 的 ILegendGroup 回引",
                ));
            }
            let candidate = refs.registered_class(*key).unwrap_or(*class_id);
            if candidate != LEGEND_GROUP_CLASS_ID {
                return Err(unsupported(
                    &candidate,
                    "MapServerBasicSublayer 的 ILegendGroup 回引",
                ));
            }
            *class_id = candidate;
            None
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            if *class_id != LEGEND_GROUP_CLASS_ID {
                return Err(unsupported(
                    class_id,
                    "MapServerBasicSublayer 的 ILegendGroup 槽",
                ));
            }
            let group = read_legend_group_body_10_1(r, max_bytes, refs, *key)?;
            if let Some(stop) = &group.stop {
                return Err(io::Error::new(
                    ErrorKind::Unsupported,
                    format!("MapServerBasicSublayer 的 LegendGroup 未闭合：{stop:?}"),
                ));
            }
            Some(Box::new(group))
        }
    };
    Ok(MapServerSublayerObject10_1 { entry, body })
}

fn read_legend_item_slot(
    r: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<MapServerSublayerObject10_1<MapServerSublayerLegendItemBody10_1>> {
    let mut entry = read_object_entry_10_1(r, refs)?;
    let body = match &mut entry {
        ObjectEntry10_1::Null => None,
        ObjectEntry10_1::BackReference { class_id, key } => {
            if refs.contains_map(*key) {
                return Err(unsupported(
                    &MAP_CLASS_ID,
                    "MapServerBasicSublayer 的 ILegendItem 回引",
                ));
            }
            let candidate = refs.registered_class(*key).unwrap_or(*class_id);
            if !matches!(
                candidate,
                HORIZONTAL_LEGEND_ITEM_CLASS_ID
                    | HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID
                    | NESTED_LEGEND_ITEM_CLASS_ID
                    | VERTICAL_LEGEND_ITEM_CLASS_ID
            ) {
                return Err(unsupported(
                    &candidate,
                    "MapServerBasicSublayer 的 ILegendItem 回引",
                ));
            }
            *class_id = candidate;
            None
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            let item = match *class_id {
                HORIZONTAL_LEGEND_ITEM_CLASS_ID => {
                    let body = read_horizontal_legend_item_body_10_1(r, max_bytes, refs, *key)?;
                    if let Some(stop) = &body.stop {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!(
                                "MapServerBasicSublayer 的 HorizontalLegendItem 未闭合：{stop:?}"
                            ),
                        ));
                    }
                    MapServerSublayerLegendItemBody10_1::Horizontal(Box::new(body))
                }
                HORIZONTAL_BAR_LEGEND_ITEM_CLASS_ID => {
                    let body = read_horizontal_bar_legend_item_body_10_1(r, max_bytes, refs, *key)?;
                    if let Some(stop) = &body.base.stop {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!(
                                "MapServerBasicSublayer 的 HorizontalBarLegendItem 未闭合：{stop:?}"
                            ),
                        ));
                    }
                    MapServerSublayerLegendItemBody10_1::HorizontalBar(Box::new(body))
                }
                NESTED_LEGEND_ITEM_CLASS_ID => {
                    let body = read_nested_legend_item_body_10_1(r, max_bytes, refs, *key)?;
                    if let Some(stop) = &body.base.stop {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!("MapServerBasicSublayer 的 NestedLegendItem 未闭合：{stop:?}"),
                        ));
                    }
                    if let Some(stop) = &body.symbol_stop {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!(
                                "MapServerBasicSublayer 的 NestedLegendItem 符号未闭合：{stop:?}"
                            ),
                        ));
                    }
                    MapServerSublayerLegendItemBody10_1::Nested(Box::new(body))
                }
                VERTICAL_LEGEND_ITEM_CLASS_ID => {
                    let body = read_vertical_legend_item_body_10_1(r, max_bytes, refs, *key)?;
                    if let Some(stop) = &body.base.stop {
                        return Err(io::Error::new(
                            ErrorKind::Unsupported,
                            format!(
                                "MapServerBasicSublayer 的 VerticalLegendItem 未闭合：{stop:?}"
                            ),
                        ));
                    }
                    MapServerSublayerLegendItemBody10_1::Vertical(Box::new(body))
                }
                _ => {
                    return Err(unsupported(
                        class_id,
                        "MapServerBasicSublayer 的 ILegendItem 槽",
                    ));
                }
            };
            Some(Box::new(item))
        }
    };
    Ok(MapServerSublayerObject10_1 { entry, body })
}

fn read_long_array_e0(r: &mut Reader<'_>) -> io::Result<(i32, Vec<i32>)> {
    let (count, iterations) = read_checked_count(r, 4, "MapServerBasicSublayer 的 ILongArray ")?;
    let mut values = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        values.push(r.read_u32_le()? as i32);
    }
    Ok((count, values))
}

fn read_map_server_basic_sublayer_depth(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
    depth: usize,
) -> io::Result<MapServerBasicSublayer10_1> {
    if depth > MAX_SUBLAYER_NESTING_DEPTH {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("MapServerBasicSublayer 嵌套深度超出 {MAX_SUBLAYER_NESTING_DEPTH}"),
        ));
    }
    let mut r = reader.clone();
    let mut refs = table.clone();
    let version = r.read_u16_le()? as i16;
    if version > 11 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("MapServerBasicSublayer 版本 {version} 超出 <= 11"),
        ));
    }
    let long_60 = r.read_u32_le()? as i32;
    let string_64 = read_string_10_1(&mut r, max_bytes)?;
    let short_68 = r.read_u16_le()? as i16;
    let double_70 = read_bytes_8(&mut r)?;
    let double_78 = read_bytes_8(&mut r)?;
    let shorts_80_86 = [
        r.read_u16_le()? as i16,
        r.read_u16_le()? as i16,
        r.read_u16_le()? as i16,
        r.read_u16_le()? as i16,
    ];
    let (sublayer_count, sublayer_iters) =
        read_checked_count(&mut r, 16, "MapServerBasicSublayer 子图层")?;
    let mut sublayers = Vec::with_capacity(sublayer_iters);
    for _ in 0..sublayer_iters {
        sublayers.push(read_sublayer_slot(&mut r, max_bytes, &mut refs, depth)?);
    }
    let (legend_group_count, group_iters) =
        read_checked_count(&mut r, 16, "MapServerBasicSublayer 图例组")?;
    let mut legend_groups = Vec::with_capacity(group_iters);
    for _ in 0..group_iters {
        legend_groups.push(read_legend_group_slot(&mut r, max_bytes, &mut refs)?);
    }
    let legend_item = read_legend_item_slot(&mut r, max_bytes, &mut refs)?;
    let envelope_ac = read_envelope_slot(
        &mut r,
        max_bytes,
        &mut refs,
        "MapServerBasicSublayer 的首个 IEnvelope 槽",
    )?;
    let envelope_b0 = read_envelope_slot(
        &mut r,
        max_bytes,
        &mut refs,
        "MapServerBasicSublayer 的第二个 IEnvelope 槽",
    )?;
    let short_b4 = r.read_u16_le()? as i16;
    let (string_ec, v2_only_short) = if version >= 2 {
        let s = read_string_10_1(&mut r, max_bytes)?;
        let only_v2 = if version == 2 {
            Some(r.read_u16_le()? as i16)
        } else {
            None
        };
        (Some(s), only_v2)
    } else {
        (None, None)
    };
    let (double_f8, double_100) = if version >= 3 {
        (Some(read_bytes_8(&mut r)?), Some(read_bytes_8(&mut r)?))
    } else {
        (None, None)
    };
    let (string_f0, string_f4) = if version >= 4 {
        (
            Some(read_string_10_1(&mut r, max_bytes)?),
            Some(read_string_10_1(&mut r, max_bytes)?),
        )
    } else {
        (None, None)
    };
    let string_110 = if version >= 5 {
        Some(read_string_10_1(&mut r, max_bytes)?)
    } else {
        None
    };
    let long_array_e0 = if version >= 6 {
        Some(read_long_array_e0(&mut r)?)
    } else {
        None
    };
    let short_114 = if version >= 7 {
        Some(r.read_u16_le()? as i16)
    } else {
        None
    };
    let extensions = if version >= 8 {
        Some(read_layer_extensions_preserving_unknown_10_1(
            &mut r, max_bytes, &mut refs,
        )?)
    } else {
        None
    };
    let shorts_134_136 = if version >= 9 {
        Some([r.read_u16_le()? as i16, r.read_u16_le()? as i16])
    } else {
        None
    };
    let short_e8 = if version >= 10 {
        Some(r.read_u16_le()? as i16)
    } else {
        None
    };
    let (double_138, long_140) = if version >= 11 {
        (Some(read_bytes_8(&mut r)?), Some(r.read_u32_le()? as i32))
    } else {
        (None, None)
    };
    *reader = r;
    *table = refs;
    Ok(MapServerBasicSublayer10_1 {
        version,
        long_60,
        string_64,
        short_68,
        double_70,
        double_78,
        shorts_80_86,
        sublayer_count,
        sublayers,
        legend_group_count,
        legend_groups,
        legend_item,
        envelope_ac,
        envelope_b0,
        short_b4,
        string_ec,
        v2_only_short,
        double_f8,
        double_100,
        string_f0,
        string_f4,
        string_110,
        long_array_e0,
        short_114,
        extensions,
        shorts_134_136,
        short_e8,
        double_138,
        long_140,
    })
}

/// 读取 `MapServerBasicSublayer` 家族对象体（从对象头之后开始）。
///
/// 失败时完整回滚游标与引用登记表。
pub(crate) fn read_map_server_basic_sublayer_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<MapServerBasicSublayer10_1> {
    read_map_server_basic_sublayer_depth(reader, max_bytes, table, 0)
}
