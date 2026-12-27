# 非主数据框的 QGIS 布局地图坐标系与范围

## ArcMap 10.1 源字段

沿用 ArcMap 10.1.0.3035 的已有静态证据。MapElements.dll 的
`MapFrame::Load 0x79570a20` 在 `0x79570a9b..0x79570ab0` 读取
`IMap` 对象槽。跨流回引经已确认的对象键指向 `/Maps` 中的 Map。
[MapFrame 对象体与跨流验证](mxd-map-frame-body-20261118.md)

本轮核对了 Map.dll 的 x86 10.1.0.3035 安装介质提取件，SHA-256 为
`1c0675cc3a99692686a2e9dd8aaa92a68a94b48e9419d8477e33bb57634b1bb8`，
与既有文件身份记录一致。已有 Ghidra 导出 `Map/793ff4d0.c` 的函数
`0x793ff4d0` 先加载 `ISpatialReference`，后读取 32 字节的
`WKSEnvelope` 并提交给显示相关子接口。现有投影逻辑对每个地图框
从它引用的 Map 获取 CRS 与范围。[Map 坐标系与显示范围](arcmap-10.1-map-object.md#坐标系与显示范围字段闭合2026-11-14-第三轮)

## QGIS 4.4.1-Auckland 实测

用本机 PyQGIS 创建 EPSG:4326 工程及 100 × 75 mm 布局地图项。通过
`setCrs()` 设定 EPSG:3857，再通过 `setExtent()` 设定矩形
`(1000000, 2000000, 1400000, 2300000)`。布局导出的关键 XML 如下，
示意中的 WKT 及其余空间参考元数据已省略。

```xml
<Extent xmin="1000000" ymin="2000000" xmax="1400000" ymax="2300000"/>
<crs>
  <spatialrefsys nativeFormat="Wkt">
    <wkt>…</wkt>
    <authid>EPSG:3857</authid>
  </spatialrefsys>
</crs>
```

| 读回的地图项 XML | `presetCrs()` | `crs()` | `extent()` |
| --- | --- | --- | --- |
| QGIS 原生写出 | EPSG:3857 | EPSG:3857 | 四个边界值保持原样 |
| 删除 `<crs>` 或将它改为大写 `<Crs>` | 无效 | EPSG:4326 | 四个边界值保持原样 |
| `<spatialrefsys>` 仅含 `<authid>EPSG:3857</authid>` | 无效 | EPSG:4326 | 四个边界值保持原样 |
| `<spatialrefsys nativeFormat="Wkt">` 仅含可解析的 ESRI WKT1 | EPSG:3857 | EPSG:3857 | 四个边界值保持原样 |
| 删除 `<Extent>` | EPSG:3857 | EPSG:3857 | 空矩形 |

非主数据框地图项在 `<Extent>` 后写出独立 CRS。布局、工程和图层共用
已有的空间参考写出规则，包括 EPSG:4326、EPSG:3857 与 ESRI WKT。
主数据框地图项继承工程 CRS。布局范围继续沿用原有的边界顺序检查、
最多六位小数格式和源坐标值。
无可写出的 CRS 时沿用工程 CRS 解释已有范围，并产生诊断。写出端
无法判定 QGIS 是否接受每个 WKT 定义。

## 回归

- `cargo test --locked --test output -- qgis:: qgis_layout:: qgis_frames:: --include-ignored --nocapture`
  通过 41 项。既有工程测试覆盖 WKT 顶层 EPSG 标识、缺失及不支持的 CRS、
  非法范围，以及 QGS 和 QGZ 的主画布 CRS 与范围读回。布局测试覆盖
  非主地图项的 EPSG XML、原有范围格式、图层绑定、不支持的 CRS 和退化范围。
- 混合 CRS 项目中，主地图项有效 CRS 为 EPSG:4326；
  非主地图项的 ESRI WKT1 读回为 EPSG:3857，米制边界保持原样。
  EPSG:4326 图层位于未勾选组，布局导出仍绘出该图层。按测试采样，
  主地图项有 392 个红像素且无蓝像素，非主地图项有 394 个蓝像素且无红像素。
- 以上包含 PyQGIS 离屏渲染。混合 CRS 的真实 MXD 与 ArcMap 10.1、
  QGIS 界面的人工目视比对仍待验证。
