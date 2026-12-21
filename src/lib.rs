//! Format-independent representation of a map and its unresolved input data.

pub mod layers;
mod mapping;
pub mod maps;
pub mod model;
pub mod objects;
pub mod output;
pub use mapping::raster_style_projection;
pub use mapping::style_projection;
pub mod storage;
pub mod stream;
pub mod version;

#[cfg(feature = "python")]
mod python;
