//! 地图坐标变换记录和 NADCON 入口。

use super::*;
use crate::stream::reader::Reader;

/// 坐标变换循环的一项，v12/v13 直接从对象头开始。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapTransformation10_1 {
    pub offset: usize,
    /// v14 起保存的 esriTransformDirection 原始位模式。
    pub prefix: Option<u32>,
    pub object: Option<ObjectSlot10_1>,
    pub body: Option<GeoTransformationBody10_1>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapTransformationDirection10_1 {
    Forward,
    Reverse,
    Unknown(u32),
}

impl MapTransformation10_1 {
    /// 返回存盘方向。v12/v13 无方向字段，原生装载时传正向给操作集。
    pub fn direction_on_disk(&self) -> Option<MapTransformationDirection10_1> {
        self.prefix.map(|value| match value {
            0 => MapTransformationDirection10_1::Forward,
            1 => MapTransformationDirection10_1::Reverse,
            _ => MapTransformationDirection10_1::Unknown(value),
        })
    }
}

/// 原专用读取入口保留，底层与 GeoTransformation 共用实现。
pub use crate::objects::geo_transformation::{
    GeoTransformationBody10_1 as NadconTransformation10_1, NADCON_TRANSFORMATION_CLASS_ID,
};
use crate::objects::geo_transformation::{
    GeoTransformationBody10_1, read_geo_transformation_body_10_1,
};

pub fn read_nadcon_transformation_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
) -> io::Result<NadconTransformation10_1> {
    read_geo_transformation_body_10_1(reader, NADCON_TRANSFORMATION_CLASS_ID, max_bytes)
}
