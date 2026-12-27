//! 数据源 URI 构造：按模型携带的工作空间工厂 CLSID 把「工作空间路径 +
//! 数据集名」组合为 QGIS 数据源 URI；工厂不识别时拒绝，不猜测。

use crate::model::*;
use crate::output::qgis::xml::xml;
use crate::output::qgis::{Builder, invalid};
use crate::output::source_path;
use std::io;
use std::path::Path;

/// ShapefileWorkspaceFactory `{A06ADB96-D95C-11D1-AA81-00C04FA33A15}` 的
/// 16 字节内存序；证据见 `docs/arcmap-10.1-map-object.md` 第六轮。
pub const SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID: [u8; 16] = [
    0x96, 0xdb, 0x6a, 0xa0, 0x5c, 0xd9, 0xd1, 0x11, 0xaa, 0x81, 0x00, 0xc0, 0x4f, 0xa3, 0x3a, 0x15,
];
/// FileGDBWorkspaceFactory `{71FE75F0-EA0C-4406-873E-B7D53748AE7E}` 的
/// 16 字节内存序；类名来自 10.1 `esri.clsid.xml` 声明。
pub const FILE_GDB_WORKSPACE_FACTORY_CLASS_ID: [u8; 16] = [
    0xf0, 0x75, 0xfe, 0x71, 0x0c, 0xea, 0x06, 0x44, 0x87, 0x3e, 0xb7, 0xd5, 0x37, 0x48, 0xae, 0x7e,
];
/// RasterWorkspaceFactory `{4C91D963-3390-11D2-8D25-0000F8780535}` 的
/// 16 字节内存序；类名来自 10.1 `esri.clsid.xml` 声明。
pub const RASTER_WORKSPACE_FACTORY_CLASS_ID: [u8; 16] = [
    0x63, 0xd9, 0x91, 0x4c, 0x90, 0x33, 0xd2, 0x11, 0x8d, 0x25, 0x00, 0x00, 0xf8, 0x78, 0x05, 0x35,
];

/// 拒绝构造数据源 URI 时，说明模型中已提取到的数据源要素。
///
/// 只报告连接名/路径是否存在以及模型给出的 provider，不输出路径或连接
/// 内容本身，避免把敏感信息写进错误与诊断。
pub(super) fn source_availability(source: &DataSource) -> String {
    let connection = if source
        .connection
        .as_deref()
        .is_some_and(|value| !value.is_empty())
    {
        "已提取连接名或服务名"
    } else {
        "未提取连接名或服务名"
    };
    let path = if source
        .path
        .as_deref()
        .is_some_and(|value| !value.is_empty())
    {
        "已提取路径"
    } else {
        "未提取路径"
    };
    let provider = match source.provider.as_deref() {
        Some(provider) if !provider.is_empty() => format!("模型 provider 为 {provider:?}"),
        _ => "模型未给出 provider".to_owned(),
    };
    format!("{connection}；{path}；{provider}")
}

impl Builder<'_> {
    /// 按工作空间工厂把「工作空间路径 + 数据集名」组合为 QGIS 数据源 URI。
    ///
    /// FileGDB 以 OGR 的 `|layername=` 语法指定要素类；Shapefile 工作空间以
    /// 「目录 + 数据集名 + .shp」定位主文件。工厂不识别时返回错误，不猜测。
    pub(super) fn workspace_uri(
        &mut self,
        path: &str,
        dataset_name: Option<&str>,
        factory: [u8; 16],
        id: &str,
        availability: &str,
    ) -> io::Result<String> {
        let Some(name) = dataset_name else {
            return Err(invalid(format!(
                "{id}: 工作空间路径没有数据集名，无法构造数据源 URI（工厂 {}；\
                 {availability}）",
                crate::storage::class_id_hex(&factory)
            )));
        };
        let resolved =
            source_path::resolve(path, &self.options.source_directory, self.output_directory)?;
        if resolved.foreign {
            self.warn(
                "foreign-path",
                id,
                "保留异平台绝对路径，无法在本机验证或承诺可加载；需在目标平台检查或重定位",
            );
        } else if !Path::new(&resolved.absolute).is_dir() {
            self.warn(
                "missing-source",
                id,
                "工作空间目录不存在，仍保留图层与断链路径",
            );
        }
        if factory == FILE_GDB_WORKSPACE_FACTORY_CLASS_ID {
            // FileGDB 经 OGR 打开时用 |layername= 指定要素类。
            return Ok(format!("{}|layername={}", xml(&resolved.qgis)?, xml(name)?));
        }
        if factory == SHAPEFILE_WORKSPACE_FACTORY_CLASS_ID {
            let main = source_path::resolve(
                &format!("{path}\\{name}.shp"),
                &self.options.source_directory,
                self.output_directory,
            )?;
            if !main.foreign && !Path::new(&main.absolute).is_file() {
                self.warn(
                    "missing-source",
                    id,
                    "Shapefile 主文件不存在，仍保留图层与断链路径",
                );
            }
            return Ok(main.qgis);
        }
        if factory == RASTER_WORKSPACE_FACTORY_CLASS_ID {
            // RasterWorkspace：数据集名就是目录中的文件名，经 GDAL 打开。
            let file = source_path::resolve(
                &format!("{path}\\{name}"),
                &self.options.source_directory,
                self.output_directory,
            )?;
            if !file.foreign && !Path::new(&file.absolute).is_file() {
                self.warn("missing-source", id, "栅格文件不存在，仍保留图层与断链路径");
            }
            return Ok(file.qgis);
        }
        Err(invalid(format!(
            "{id}: 不支持的工作空间工厂 {}（{availability}），未构造数据源 URI",
            crate::storage::class_id_hex(&factory)
        )))
    }
}
