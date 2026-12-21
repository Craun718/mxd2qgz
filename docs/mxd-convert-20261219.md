# MXD → QGIS 工程端到端接线（2026-12-19）

对应 TODO「QGZ 生成」节的 `convert` 命令与模型映射项。本轮把既有
`parse` 解析链和 `output::qgis` 写出层接成端到端命令，并扩展写出层以
承接 MXD 解析结果中的数据源、图层类型和坐标系。ArcMap 10.1 与 QGIS
人工目视验收尚未进行。

> 2026-12-19 起 `tests/` 按主题分组（`tests/output/`、`tests/cli/` 等），
> 本文早期段落中的 `tests/qgis.rs`、`tests/cli.rs` 现位于对应子目录。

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
   （样式与标注已由下节闭合；布局仍未映射。）
4. 解析器未构造节点的图层（`CompositeGraphicsLayer`、注记图层、
   `BasemapLayer` 等）不进入工程，原因由 `parse` 诊断给出。
5. 全部结论基于静态取证、合成测试与 QGIS API 读取；ArcMap 10.1 源工程
   对照和 QGIS 目视验收未进行。

## 样式、标注与多数据框（2026-12-19 续）

### 中间模型

`model.rs` 新增 `Drawing { renderer, notes }`、`Renderer`（`SingleSymbol` /
`UniqueValues` / `ClassBreaks`）、`Symbol` / `SymbolLayer`（`Marker` / `Line` /
`Fill` / `Unsupported`）、`Color`（`Rgb` / `Unsupported`）与 `Labeling` /
`LabelClass` / `LabelFont`；`Layer` 增加 `drawing` 与 `labeling` 字段。
`mapping/style_projection` 只搬运读取器已确认字段：

- 颜色：`IColor.RGB` 分支直接取低三字节；CIELAB 分支按标准 D65 公式换算
  为 sRGB（`lab_to_srgb`，是 IEC 标准公式而非原生取证）；CMYK 字节序未
  闭合，保留 `Unsupported`。不透明度方向由 DisplayCore 构造（`+0x19`
  初值 `0xff`）与 Load（`0xff − wire`）对位确定，`alpha = 255 − wire`；
  参考样本点符号（wire 0 → alpha 255，可见）与面符号（wire `0xff` →
  alpha 0，无填充）互证该方向。
- 唯一值：按值记录的 `(group_index, class_index, alias)` 定位图例类，别名
  值复用目标值图例类并写成独立分类；不按展平顺序配对（见
  [样式枚举与值绑定](mxd-10.1-display-style-enums.md)）。
- 标注：图层开关（`short_168`）、类开关、表达式原文、`WhereClause`、类名
  与 StdFont 字体字段。`WhereClause` 不映射为 QGIS 过滤器（SQL 方言未取证）。

### 写出层

`output/qgis_symbols`、`qgis_renderers`、`qgis_labels`、`qgis_frames` 以
QGIS 4.4.0-Auckland 的 API 实测 XML 为准：

- `SimpleMarker` / `SimpleLine` / `SimpleFill` 的属性键、合法样式名与
  pt→mm 换算；样式枚举按 10.1 `esriDisplay.olb` 与 DisplayCore `0x6ebbbd80`
  映射。
- `singleSymbol` / `categorizedSymbol`（多字段用 `concat` 表达式）/
  `graduatedSymbol`（`lower` 取上一级上界、首级 `-inf`）。
- `<labeling type="simple|rule-based">`：仅 `[字段]` 形式映射为表达式，
  其余保留原文并诊断；字体写 `text-style`。
- 多数据框：`--frame first|index:N|name:...` 选主画布，其余框以未勾选组
  保留层级并产生 `frame-not-selected` 诊断。

### 验证

- `tests/output`：QGIS API 读回验证单一符号（颜色 `#0080ff`、尺寸 6 pt →
  2.116667 mm）、唯一值/分级渲染器、simple/rule-based 标注与字体、多框
  未勾选组。
- 参考样本经 `convert` 生成含 3 个 `singleSymbol` 渲染器与 1 个标注的
  QGZ；点符号 Lab(96.68, −20.42, 87.37) → RGB(254, 253, 50)，与样本可见
  黄色一致（辅助观察）。
- 测试目录按主题重组为 10 个集成测试二进制（原 101 个）。

### 未解决问题

1. 标记符号旋转方向按 ArcObjects 与 QGIS 公开文档均为顺时针的假设直通，
   未由 10.1 原生取证确认。
2. MultiLayer、CharacterMarker、Picture* 等符号类已识别但未细化，写出时
   按未支持处理并保留诊断。
3. 标注的颜色、缓冲区、放置属性与 `WhereClause` 未映射；多标注类规则会
   各自对全部要素求值，可能重复标注。
4. 未选框图层只保留层级，不构造数据源 URI。
5. 未在 ArcMap 10.1 / QGIS 界面中目视检查。

## 栅格渲染器（2026-12-21）

### 中间模型

`model.rs` 新增 `RasterDrawing { renderer, notes }`、`RasterRenderer`
（`Colormap { entries }` / `Rgb { red_band, green_band, blue_band }` /
`Stretch { band, stretch_type }`）与 `RasterColorEntry { value, color, label }`；
`Layer` 增加 `raster_drawing`，与矢量 `drawing` 分列。波段一律保留原生
零基索引，由写出层换成一基。

`mapping/raster_style_projection` 由 `mapping/raster.rs::raster_node` 调用，
只搬运读取器已确认字段：

- 色表：原生 Load `0x7c962350` 把 ILegendGroup 数组读入渲染器 `+0x4c`、
  色值 LONG 数组读入 `+0x194`（Save `0x7c962500` 对称）。ArcObjects 的
  IRasterColormapRenderer 以等长 Values/Colors/Labels 暴露色表，投影按同一
  序号把色值与展平后的图例类配对，颜色取图例类符号的第一个可用颜色。
  参考样本 256 个色值与 256 个图例类按序一一对应（标签与色值一致）作为
  辅助观察；该配对未由运行取证确认。未命中或颜色不可用的条目跳过并记录。
- RGB：tag 1/2/3（现代体）或前三个 int32（v1–v3 旧体）为红、绿、蓝的
  零基波段索引。
- 拉伸：tag 1 为波段索引（`+0x2c`）、tag 3 为拉伸类型原值（`+0x1b8`）。
  其余 double/int32（`+0x1bc`/`+0x1e4`/`+0x1dc`）的属性语义未由访问器
  取证闭合，不投影。
- SimpleRasterRenderer、SAIRenderer、RasterDiscreteColorRenderer、唯一值与
  分级渲染器：显示语义或类别/断点绑定未闭合，保留说明，不投影。

### 写出层

`output/qgis_raster` 以 QGIS 4.4.0-Auckland 的 API 实测为准：

- 色表 → `<rasterrenderer type="paletted">`，条目为
  `<colorPalette><paletteEntry value color label alpha/></colorPalette>`。
  `singlebandpseudocolor` 也能表达离散值 → RGBA，但需要 `minimumValue` /
  `maximumValue` 并按区间插值；`paletted` 的语义与 ArcMap 色表一致，且半
  透明条目读回的 alpha 与写出值相同，因此选它。
- RGB → `type="multibandcolor"`，`redBand` / `greenBand` / `blueBand` 为
  QGIS 一基波段号（源零基 `+1`）。
- 拉伸 → `type="singlebandgray"`，`grayBand` `+1`；不写
  `<contrastEnhancement>`，诊断 `stretch-unconverted`。
- `<minMaxOrigin>`、`nodataColor` 省略后读回为 QGIS 默认值。
- `qgis.rs::write_maplayer` 在 `kind == Raster && raster_drawing.is_some()`
  时写出 `<rasterrenderer>`；`raster_drawing` 为 `None` 时诊断
  `raster-renderer-unconverted`，不再输出 `default-style`。

### 验证

- `tests/output/qgis_raster.rs`：色表条目、波段 `+1`、颜色字符串、
  未支持颜色与负波段拒绝、`maplayer` 直接子元素、无渲染描述的诊断；
  样本投影冒烟（色表 256 条、值 0–255、RGB `[0,1,2]`）。
- QGIS API 读回：`paletted`（2 条，alpha 0/128、颜色 `#000000`/`#12ab34`）、
  `multibandcolor`（1/2/3）、`singlebandgray`（grayBand 3）。

### 未解决问题

1. 色表「色值序号 → 图例类序号」的配对是按 ArcObjects 接口形状与样本观察
   推断的，未由 10.1 原生渲染路径或运行取证确认。
2. 拉伸类型枚举值的名称对应、min/max、Gamma、直方图与颜色带未映射。
3. 唯一值、分级、离散颜色、Simple 与 SAI 渲染器未投影。
4. 未在 ArcMap 10.1 / QGIS 界面中目视检查。
