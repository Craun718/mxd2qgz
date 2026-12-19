# MXD → QGIS 工程端到端接线（2026-12-19）

对应 TODO「QGZ 生成」节的 `convert` 命令与模型映射项。本轮把既有
`parse` 解析链和 `output::qgis` 写出层接成端到端命令，并扩展写出层以
承接 MXD 解析结果中的数据源、图层类型和坐标系。ArcMap 10.1 与 QGIS
人工目视验收尚未进行。

## 命令

```sh
cargo run -- convert 'map.mxd' 'out.qgz'            # 默认禁止覆盖
cargo run -- convert 'map.mxd' 'out.qgz' --overwrite
cargo run -- convert 'map.mxd' 'out.qgs'
```

MXD 的 `/Maps`、`/PageLayout`、`/Version` 读取与 `parse` 命令共用同一路径。
解析失败时命令失败，不输出部分工程；`/PageLayout` 缺失或读取失败只记录诊断。
相对数据路径以 MXD 所在目录为基准解析，再相对输出目录改写。默认禁止
覆盖已有文件，`--overwrite` 才替换。

## 数据源映射

MXD 的要素数据源由 `FeatureClassName`（数据集名）与嵌套的
`WorkspaceName`（工作空间路径 + 工作空间工厂 CLSID）组成。工厂 CLSID 是
`WorkspaceName::Load` 第 ⑦ 步在标志非零时原样读出的 16 字节
（[第六轮取证](arcmap-10.1-map-object.md)）。本轮按工厂 CLSID 决定 QGIS
数据源 URI 的构造方式：

| 工作空间工厂 | CLSID | QGIS URI |
| --- | --- | --- |
| ShapefileWorkspaceFactory | `{A06ADB96-D95C-11D1-AA81-00C04FA33A15}` | `<工作空间>/<数据集名>.shp`，提供者 `ogr` |
| FileGDBWorkspaceFactory | `{71FE75F0-EA0C-4406-873E-B7D53748AE7E}` | `<工作空间>\|layername=<数据集名>`，提供者 `ogr` |
| RasterWorkspaceFactory | `{4C91D963-3390-11D2-8D25-0000F8780535}` | `<工作空间>/<数据集名>`，提供者 `gdal` |

类名来自 10.1 安装介质的 `esri.clsid.xml` 声明。其余工厂（SDE、WMS 等）
返回明确错误，不猜测 URI。

工厂 CLSID 随数据源进入中间模型 `DataSource::workspace_factory`。回引路径
（`FeatureClassName` 的 IWorkspaceName/IDatasetName 槽为回引时）从会话键表
恢复：`RefTable10_1` 的路径缓存记录增加工厂字段，`DatasetSource10_1` 同样
携带工厂，栅格名称的波段/集合回引由此保留数据源类型。

## 图层类型

中间模型 `Layer` 新增 `kind` 字段（`Vector` / `Raster`）。`RasterLayer`、
`ImageServerLayer` 解析为 `Raster`，其余构造节点的图层类解析为 `Vector`。
QGIS 工程中 `Raster` 图层写 `type="raster"` 并使用 `gdal` 提供者，`Vector`
写 `type="vector"` 并使用 `ogr`。

## 坐标系

`CoordinateSystem::definition` 为 ESRI WKT（`PROJCS[` / `GEOGCS[` 开头）时，
写出层把原文写入 QGIS `<spatialrefsys nativeFormat="Wkt">` 的 `<wkt>` 元素，
并从 WKT 根节点（括号深度 1）提取 `AUTHORITY["EPSG",<code>]` 写入
`<authid>` 和 `<srid>`。嵌套在 `GEOGCS`、`SPHEROID` 等子节点中的同名授权
不参与。扫描按括号深度进行，字符串内的括号不计数。

QGIS 4.2.3（`Belém do Pará`）与 4.4.0（`Auckland`）的 Python API 均能从该
WKT 解析出有效坐标系：

- 参考样本 `CGCS2000_3_Degree_GK_Zone_37` → `EPSG:4525`；
- 构造模型 `CGCS2000` → `EPSG:4490`。

`EPSG:4326` / `EPSG:3857` 简写仍使用既有固定 `<spatialrefsys>` 块。其他
定义保留原文为自定义属性并输出 `unsupported-crs` 诊断，不猜测坐标系。

## 验证

- `cargo fmt --check` 与 `cargo test` 通过。全仓 1768 项通过、50 项默认忽略
  （多为需要本地安装介质样本的项；新增两项 QGIS API 集成项显式运行亦通过）。
- `tests/qgis.rs` 覆盖工作空间工厂 → URI 映射、未知工厂拒绝、ESRI WKT
  根 EPSG 授权提取。
- `tests/cli.rs` 覆盖 `convert` 的 QGS/QGZ 写出、默认防覆盖、`--overwrite`
  与参数错误；QGIS API 集成项从合成 MXD 转出 QGZ 并核对 `EPSG:4490`。
- 参考样本 `samples/测试底图.mxd` 经 `convert` 生成 3 个 OGR 矢量层与
  2 个 GDAL 栅格层；QGIS 4.4.0 API 打开成功，工程 CRS 为 `EPSG:4525`，
  主画布范围与 MXD 一致。5 个图层均因源数据不在本机而无效，属预期。

## 未解决问题

1. 工程标题在 `/Maps` 中没有已确认字段，输出留空。
2. 图层顺序按模型顺序自上而下映射，与 ArcMap 绘制顺序的对应关系未闭合，
   输出 `source-order` 诊断。
3. 样式、标注与布局尚未映射，图层使用 QGIS 默认样式（`default-style`）。
4. 解析器未构造节点的图层（`CompositeGraphicsLayer`、注记图层、
   `BasemapLayer` 等）不进入工程，原因由 `parse` 诊断给出。
5. 全部结论基于静态取证、合成测试与 QGIS API 读取；ArcMap 10.1 源工程
   对照和 QGIS 目视验收未进行。
