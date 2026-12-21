# 10.1 尚未支持的 MXD 数据源类：连接与路径的提取审计

记录日期：2026-12-19。对应 TODO「QGZ 生成」节的「从尚未支持的 MXD 数据
源类提取连接或路径」。本轮只做模型投影与输出诊断的接线，没有新增原生
取证：各类的字段序、访问器对位与模块版本均引用既有记录（见文末
「证据来源」）。ArcMap 10.1 与 QGIS 的人工验收均未进行。

## 结论

解析器已闭合但此前未进入 `model::DataSource` 的数据源类共 17 个，本轮
接线 13 个；其余 4 个因字段语义未经原生访问器对位而保持 `None`。
输出层对未知工作空间工厂、缺少路径、有数据集名但无工厂三种拒绝情形，
错误中新增「工厂类标识、是否提取到连接名/路径、模型 provider」，不输出
路径或连接内容。整层失败的行为不变。

| 数据源类 | 所在槽 | 读取器取出的字符串 | 本轮去向 |
| --- | --- | --- | --- |
| NetCDFFeatureClassName `EE5EF168-7B62-4ED5-89BB-FF73D390AF93` | FeatureLayer 数据源 | 四条 String、两个 LONG、IWorkspaceName | `path`=工作空间路径，`workspace_factory`=工厂；String 不投影 |
| XYEventSourceName `309AA920-EAEC-11D3-9F8A-00C04F6BDF06` | FeatureLayer 数据源 | 两条 String、IName 事件表、X/Y/Z 字段名 | `path`/`workspace_factory` 取自事件表名称体的工作空间；String 与字段名不投影 |
| RouteEventSourceName `63BE9174-B8C7-11D3-9F7C-00C04F6BDF06` | FeatureLayer 数据源 | 两条 String、IRouteLocatorName、IName 事件表 | 同上，取事件表名称体的工作空间 |
| TableName / FgdbTableName / ObjectClassName | FCN 的 IDatasetName 槽、事件表的 IName 槽 | 三条 String、IWorkspaceName | `path`、`workspace_factory`；FCN 自身仍以要素类名填 `connection` |
| FeatureDatasetName（经 FCN 的 IDatasetName 槽） | 同上 | 四条 String、IWorkspaceName | 同上（此前仅该类被投影，本轮起与其他类共用入口） |
| QueryTableName / TableQueryName / FeatureQueryName / DBTableName / NetCDFTableName / CadDrawingName / SchematicDatasetName | 同上 | 三至七条 String、IWorkspaceName | `path`、`workspace_factory`；String 不投影 |
| TopologyName / GeometricNetworkName / RelationshipClassName 等 | 同上 | String、IDatasetName 槽 | 无 IWorkspaceName 槽，保持 `None`，诊断注明类名 |
| CacheRasterDatasetName `343EB024-5F47-4813-8D4C-66AA8A6D2F19` | RasterLayer 名称列表 | 两条 String、IWorkspaceName | `path`、`workspace_factory`、`connection`=首串（BasicRasterName::get_Name） |
| NetCDFRasterDatasetName | 同上 | 八条 String、IWorkspaceName | `path`、`workspace_factory`、`connection`=第五串（IMDRasterDatasetView::Variable） |
| MosaicDatasetName `5CD5BB6D-6549-429E-80F4-0DD4731198D1` | 同上 | 两条 String、IWorkspaceName | `path`、`workspace_factory`、`connection`=首串 |
| FunctionRasterDatasetName `EB07E8CC-EE78-438A-A2C1-BA80455ACB02` | 同上 | 三条 String、IWorkspaceName、路径 String | `path`=路径 String，`workspace_factory`；前三条 String 不投影 |
| RasterCatalogName（包装 FeatureClassName） | 同上 | 内层 FCN | `path`、`workspace_factory` 取内层 FCN，`connection`=FCN 名称 |
| WCSCoverageName `C6A467CF-262D-47F0-BF56-DD3A29C56B5F` | 同上 | 覆盖标识 String、IWCSConnectionName 槽 | `connection`=覆盖标识（IName `0x7b4248e0`）；连接属性集的键名未取证，不投影 |
| InternetTiledLayerName `A723A563-0E3C-4484-BBD1-68B81929B5FF` | 同上 | NameString、int32、ITileReader | `connection`=NameString（IName getter `0x79e26c10`）；瓦片读取器的 URL/缓存路径语义未对位，不投影 |
| AISImageServiceName `B842169E-3485-458E-9522-2D69DDEA8B6C` | 同上 | 三条 String | `connection`=首串（IName getter `0x77f01340`）；后两串不投影 |
| ImageServerName（RasterLayer 名称列表中的引用） | 同上 | 文本、IPropertySet | `connection`=文本；属性集不投影 |
| WMSConnectionName / WMTSConnectionName / WCSConnectionName | 同上 | 版本、一至两个 IPropertySet | **保持 `None`**：连接 URL 的属性键名未取证 |
| ISRasterDatasetName `2D2A48DD-FFA1-4B6E-9691-BFE8EDBA8761` | 同上 | 六条 String、IWorkspaceName | **保持 `None`**：六条 String 无访问器对位 |
| RasterTypeName | 同上 | 两条 String、int32、MosaicDatasetName 槽 | **保持 `None`**：为镶嵌数据集类型名，不是图层数据源 |
| SDE / Access 栅格名称、AGSServerObjectName、IMSServiceName、TIN/Terrain/LAS/Network 名称 | 多处 | 各类 String 与工作空间槽 | **保持 `None`**：读取器未把它们作为图层源输出，字符串语义未对位 |

### 回引

`DatasetSource10_1` 回引缓存（`storage::object_refs`）此前已为 WCSCoverage、
InternetTiledLayer、AIS、NetCDF、Mosaic、Cache 登记 `name`（无路径）。本轮
没有改登记表；新对象体与回引同值，`raster_name_source` 以体优先、回引
其次，两者结论一致。矢量侧的工作空间回引路径仍由 `FeatureClassNamePrefix10_1`
的 `workspace_back_reference_path` 字段提供，本轮沿用。

### 模型约定

- `connection` 只放经原生 IName/IDatasetName 访问器对位的名称串；其余
  String 留在解析结果并进 `parse` 诊断。
- `path` 只放 WorkspaceName 体的路径字段或 FunctionRasterDatasetName 的
  路径 String。
- `workspace_factory` 只在 WorkspaceName 体读到工厂 CLSID 时填写。
- 读不到字符串或工作空间的类保持 `None`，不猜测。

## 输出层诊断

`output::qgis::Builder::layer` 的四条拒绝路径均附 `source_availability`：

```text
{id}: 不支持的工作空间工厂 {CLSID}（已提取连接名或服务名；已提取路径；模型未给出 provider），未构造数据源 URI
{id}: 工作空间路径没有数据集名，无法构造数据源 URI（工厂 {CLSID}；未提取连接名或服务名；已提取路径；模型未给出 provider）
{id}: 缺少路径（已提取连接名或服务名；未提取路径；模型未给出 provider），无法构造数据源 URI
{id}: 有数据集名但没有已知工作空间工厂，无法确定数据源 URI（已提取连接名或服务名；已提取路径；模型未给出 provider）
```

`provider` 只在模型给出时输出其值；当前解析链从不填写 `provider`，只有
手写模型的测试会给出。可用提供者固定为 `ogr`（矢量）与 `gdal`（栅格），
由图层类别决定，不在错误中枚举。

## 验证

- `cargo fmt --check` 通过；`cargo test` 全量 1880 通过、0 失败、57 忽略。
  `cargo test --test output -- --ignored qgis_api` 另有 8 项 QGIS 4.4 API
  读回通过；参考样本 `convert` 端到端冒烟通过，5 个图层与 dev 一致。
- `tests/output/qgis_sources.rs`（9 项）：合成 `/Maps` 经 `parse_maps_10_1_with_limits`
  验证 NetCDF（有/无工作空间）、XY 事件、路径事件、InternetTiledLayerName 与
  普通 RasterDatasetName 的模型投影；构造模型验证未知工厂、缺少路径、
  有数据集名无工厂三种拒绝的错误文本，并断言不含路径与连接原文；
  Shapefile/FileGDB 回归。
- `src/mapping/raster.rs` 单元测试（5 项）：Cache/NetCDF/Mosaic/Function 的
  路径、名称与工厂；WCS 覆盖标识、瓦片、AIS、ImageServer 的名称串；
  ISRasterDatasetName、RasterTypeName、WMS 连接名保持 `None`；
  RasterCatalogName 包装的 FCN；普通 RasterDatasetName 回归。
- `src/mapping/source.rs` 单元测试（6 项）：FCN 嵌套 TableName、
  FeatureDatasetName、TopologyName；XY 事件的四种事件表槽；路径事件；
  NetCDF 的四种工作空间槽。
- 合成字节只验证「读取器已确认字段 → 模型 → 诊断」的接线，不证明
  ArcMap 的真实写法。参考样本 `samples/测试底图.mxd` 不含上述任何类。

## 未解决问题

- **WMS/WMTS/WCS 连接 URL**：`OgcConnectionName10_1` 保留一至两个
  IPropertySet 槽，`WcsCoverageName10_1` 保留 `IWCSConnectionName`，但
  OGCClient.dll `0x7b420ee0` 只读槽不解释键；连接 URL、服务名、版本等
  属性键名未取证。需在 OGCClient.dll 中定位连接工厂读取属性集的函数。
- **InternetTiledLayerName 的瓦片源**：`CacheTileReaderBody10_1` 各变体
  保留多条 String 与缓存路径，但 MapServerLayer.dll `0x79e36ed0` 只把
  NameString 对位到 `+0x30`；URL、服务连接名、缓存目录的成员归属未对位。
- **ISRasterDatasetName**：ImageServerLayer.dll `0x78012bb0` 读六条 String，
  未定位访问器。
- **AGSServerObjectName / AGSServerConnectionName**：名称体与属性集均已读，
  但只出现在 CacheTileReader 的 MapServer 分支，未作为 RasterLayer 名称
  输出；服务 URL 的属性键名未取证。
- **SDE 连接**：`WorkspaceName` 的 IPropertySet 槽保存连接属性，样本键名
  `DATABASE` 已观察到，但 SERVER/USER 等键名与 SdeWorkspaceFactory CLSID
  未取证；SDE 工作空间的路径字段语义亦未确认。`workspace_uri` 对 SDE
  工厂仍返回「不支持的工作空间工厂」。
- **FCN 的 IDatasetName 槽回引**：`workspace_back_reference_path` 只在
  `DatasetNameSlot10_1` 命中 FeatureDatasetName 时登记；其他类的回引没有
  缓存，`feature_class_workspace` 对回引保持 `None`。
- **WmsLayer / WmsGroupLayer / WmsMapLayer、TinLayer、TerrainLayer、
  NetworkLayer、TopologyLayer、SchematicLayer**：`body_prefix_node` 仍返回
  `None`，图层不进入模型，本轮未动。
- 全部为静态结论与合成测试，未在 ArcMap 10.1 / QGIS 界面目视检查。

## 证据来源

- NetCDFFeatureClassName、XYEventSourceName、RouteEventSourceName 的
  Load/Save、CLSID 与访问器：[mxd-terra-round9-old.md](mxd-terra-round9-old.md)。
- CacheRasterDatasetName、InternetTiledLayerName、AISImageServiceName、
  WCSCoverageName、WMS/WMTS 连接名、ISRasterDatasetName、MosaicDatasetName、
  FunctionRasterDatasetName：[mxd-10.1-raster-layer-tail.md](mxd-10.1-raster-layer-tail.md)。
- WorkspaceName 体与工厂 CLSID、FeatureClassName 的选择子分支：
  [arcmap-10.1-map-object.md](arcmap-10.1-map-object.md)、
  [arcmap-10.1-dataset-name.md](arcmap-10.1-dataset-name.md)。
- TableName 与 NetCDF 名称回引：[mxd-terra-round8-tablename.md](mxd-terra-round8-tablename.md)、
  [mxd-terra-round9-bookmark.md](mxd-terra-round9-bookmark.md)。
