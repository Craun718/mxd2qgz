//! 坐标系与范围写出：ESRI WKT 原样放入 `<wkt>`，EPSG 简写用内置工程片段，
//! 其余定义保留为自定义属性并诊断；范围只在坐标系已知时应用。

use super::Builder;
use super::invalid;
use super::xml::{wkt_root_epsg, xml};
use crate::model::{CoordinateSystem, Extent};
use std::io;

impl Builder<'_> {
    pub(super) fn crs(
        &mut self,
        crs: Option<&CoordinateSystem>,
        location: &str,
    ) -> io::Result<(String, bool)> {
        self.crs_with_fallback(crs, location, None)
    }

    /// 把坐标系写入 QGIS 工程。MXD 的 ESRI WKT 原样放入 `<wkt>`，由 QGIS 的
    /// 坐标系数据库解析；`fallback_authid` 仅为调用方明确给出的候选。
    fn crs_with_fallback(
        &mut self,
        crs: Option<&CoordinateSystem>,
        location: &str,
        fallback_authid: Option<&str>,
    ) -> io::Result<(String, bool)> {
        let Some(crs) = crs else {
            self.warn(
                "missing-crs",
                location,
                "未提供坐标系；不指定默认 EPSG，图层可能采用数据提供者的坐标系",
            );
            return Ok(("<spatialrefsys/>".to_string(), false));
        };
        self.unknown(&crs.unknown_fields, location);
        if let Some(srs) = spatial_ref_sys_xml(&crs.definition, fallback_authid)? {
            return Ok((srs, true));
        }
        self.warn(
            "unsupported-crs",
            location,
            "坐标系定义不是受支持的 EPSG 简写或 ESRI WKT；原定义保留为自定义属性，不猜测坐标系",
        );
        Ok(("<spatialrefsys/>".to_string(), false))
    }

    pub(super) fn extent(
        &mut self,
        extent: Option<Extent>,
        known_crs: bool,
        location: &str,
    ) -> io::Result<Option<Extent>> {
        let Some(e) = extent else {
            return Ok(None);
        };
        if ![e.xmin, e.ymin, e.xmax, e.ymax]
            .iter()
            .all(|v| v.is_finite())
            || e.xmin >= e.xmax
            || e.ymin >= e.ymax
            || !(e.xmax - e.xmin).is_finite()
            || !(e.ymax - e.ymin).is_finite()
        {
            return Err(invalid(format!(
                "{location}: 范围必须有限且 xmin<xmax、ymin<ymax"
            )));
        }
        if !known_crs {
            self.warn(
                "extent-without-crs",
                location,
                "范围未应用：没有受支持的所属坐标系；原值保留为自定义属性",
            );
            return Ok(None);
        }
        Ok(Some(e))
    }
}

/// 工程、图层和布局地图项共用的空间参考 XML；无法写出的定义返回 `None`。
/// `fallback_authid` 仅使用调用方明确给出的候选。
pub(in crate::output) fn spatial_ref_sys_xml(
    raw_definition: &str,
    fallback_authid: Option<&str>,
) -> io::Result<Option<String>> {
    let definition = raw_definition.trim();
    let supported = if definition.eq_ignore_ascii_case("EPSG:4326") {
        Some(include_str!("../../../tests/fixtures/qgis/epsg4326.xml"))
    } else if definition.eq_ignore_ascii_case("EPSG:3857") {
        Some(include_str!("../../../tests/fixtures/qgis/epsg3857.xml"))
    } else {
        None
    };
    // 即使定义未被采用，也验证其能否安全保留为 XML 文本。
    let escaped = xml(raw_definition)?;
    if let Some(srs) = supported {
        return Ok(Some(srs.to_string()));
    }
    // ESRI WKT（`PROJCS[` / `GEOGCS[` 开头）：QGIS 的 CRS 数据库可以直接解析
    // 该 WKT。把原文写入 <wkt>，srid/authid 用候选值（没有候选时留空），
    // 让 QGIS 自行匹配坐标系。
    let geographic = definition.starts_with("GEOGCS[");
    if geographic || definition.starts_with("PROJCS[") {
        let code = fallback_authid
            .and_then(|id| id.strip_prefix("EPSG:"))
            .and_then(|id| id.parse::<u32>().ok())
            .or_else(|| wkt_root_epsg(definition));
        let (authid, srid) = match code {
            Some(code) => (format!("EPSG:{code}"), code),
            None => (String::new(), 0),
        };
        return Ok(Some(format!(
            "<spatialrefsys nativeFormat=\"Wkt\"><wkt>{escaped}</wkt>\
                 <proj4/><srsid>{}</srsid><srid>{}</srid><authid>{authid}</authid>\
                 <description/><projectionacronym/><ellipsoidacronym/>\
                 <geographicflag>{geographic}</geographicflag></spatialrefsys>",
            srid, srid,
        )));
    }
    Ok(None)
}
