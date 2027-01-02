use super::*;

mod dataset_slots;
mod overlay_gp;
mod overlay_names;
mod query_and_boundaries;

/// AfCore String::Write 编码：u32 字节长度（含 2 字节终止零）+ UTF-16LE。
fn str_bytes(s: &str) -> Vec<u8> {
    let mut units: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
    units.extend_from_slice(&[0, 0]);
    let mut out = (units.len() as u32).to_le_bytes().to_vec();
    out.extend_from_slice(&units);
    out
}

/// 对象条目：16 字节类标识 + u32 键。
fn entry(class: &[u8; 16], key: u32) -> Vec<u8> {
    let mut v = class.to_vec();
    v.extend_from_slice(&key.to_le_bytes());
    v
}
/// 完整 WorkspaceName 体（第六轮布局）：版本 1 + 三空串 + IPropertySet
/// 空标记 + 标志 1 + 工厂 CLSID + 尾随 int32。
fn workspace_body() -> Vec<u8> {
    let mut v = 1u16.to_le_bytes().to_vec();
    v.extend(str_bytes(""));
    v.extend(str_bytes(""));
    v.extend(str_bytes(""));
    v.extend_from_slice(&[0u8; 16]);
    v.push(1);
    v.extend_from_slice(&[0xa5; 16]);
    v.extend_from_slice(&0i32.to_le_bytes());
    v
}

/// 完整 RelationshipClassName 体（选择子分支由调用者给尾段）。
fn rcn_body(selector: u16, tail: &[u8]) -> Vec<u8> {
    let mut v = 1u16.to_le_bytes().to_vec();
    v.extend(str_bytes("源类"));
    v.extend(str_bytes("目标类"));
    v.extend(str_bytes(""));
    v.extend_from_slice(&7i32.to_le_bytes());
    v.extend_from_slice(&(-9i32).to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&selector.to_le_bytes());
    v.extend_from_slice(tail);
    v
}

/// 完整 GeometricNetworkName 体（IDatasetName 槽尾段由调用者给）。
fn fgn_body(tail: &[u8]) -> Vec<u8> {
    let mut v = 1u16.to_le_bytes().to_vec();
    v.extend(str_bytes("管网"));
    v.extend(str_bytes(""));
    v.extend(str_bytes("几何网络"));
    v.extend_from_slice(tail);
    v
}
fn fcn_body(nested: &[u8]) -> Vec<u8> {
    let mut v = 1u16.to_le_bytes().to_vec();
    for _ in 0..4 {
        v.extend(str_bytes(""));
    }
    v.extend_from_slice(&0i32.to_le_bytes());
    v.extend_from_slice(&0i32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(nested);
    v
}
