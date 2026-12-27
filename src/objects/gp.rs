//! ArcMap 10.1 地理处理对象、数据元素及其名称槽。
//! 书签与数据集名称共用这些读取器，证据见 `docs/mxd-terra-round9-bookmark.md`。

mod class_ids;
mod data_element;
mod dataset_name;
mod dispatch;
mod domain;
mod drawing;
mod environment;
mod layer;
mod model_builder;
mod name_slot;
mod network;
mod parameter;
mod raster;
mod relationship;
mod spatial_analysis;
mod table;
mod terrain_cadastre;
mod tool_name;
mod value;

pub use class_ids::*;
pub use data_element::*;
pub use dataset_name::*;
use dispatch::*;
pub use domain::*;
pub use drawing::*;
pub use environment::*;
pub use layer::*;
pub use model_builder::*;
pub use name_slot::*;
pub use network::*;
pub use parameter::*;
pub use raster::*;
pub use relationship::*;
pub use spatial_analysis::*;
pub use table::*;
pub use terrain_cadastre::*;
pub use tool_name::*;
pub use value::*;

pub use crate::objects::dataset_name_more::{
    CADASTRAL_FABRIC_NAME_CLASS_ID, CadastralFabricName10_1,
};

#[cfg(test)]
mod tests;
