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
   （样式与标注已由下节闭合；布局中的地图框与文本已由「布局元素」一节
   闭合，图例、比例尺、指北针仍未映射。）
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
  为 sRGB（`lab_to_srgb`，是 IEC 标准公式而非原生取证）；CMYK 见
  「CMYK 颜色（2026-12-26）」。不透明度方向由 DisplayCore 构造（`+0x19`
  初值 `0xff`）与 Load（`0xff − wire`）对位确定，`alpha = 255 − wire`；
  参考样本点符号（wire 0 → alpha 255，可见）与面符号（wire `0xff` →
  alpha 0，无填充）互证该方向。
- 唯一值：按值记录的 `(group_index, class_index, alias)` 定位图例类，别名
  值复用目标值图例类并写成独立分类；不按展平顺序配对（见
  [样式枚举与值绑定](mxd-10.1-display-style-enums.md)）。
- 标注：图层开关（`short_168`）、类开关、表达式原文、`WhereClause`、类名
  与 StdFont 字体字段。`WhereClause` 当时未映射为 QGIS 过滤器；可确定等价
  的子集已由文末「标注类 WHERE 查询条件（2026-12-26）」闭合，其余方言仍
  保留诊断。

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
  保留层级并产生 `frame-not-selected` 诊断（后续轮次已把未选框改为真实
  图层并让布局地图项按框绑定，见[多数据框真实图层与布局绑定](#多数据框真实图层与布局绑定2026-12-21)）。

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
2. MultiLayer 与 CharacterMarker 已在「多层与字体标记符号」一节细化；
   Picture*、ArrowMarker、LineFill/MarkerFill/GradientFill/DotDensityFill、
   MarkerLine/CartographicLine/HashLine 仍未细化，写出时按未支持处理并
   保留诊断。
3. 标注的颜色、缓冲区、放置属性与 `WhereClause` 当时未映射（已由后续
   样式标注、文字背景与 WHERE 条件各节逐步闭合）；多标注类规则会各自对
   要素求值，可能重复标注。
4. 未选框图层只保留层级，不构造数据源 URI（已由[多数据框真实图层与布局绑定](#多数据框真实图层与布局绑定2026-12-21)闭合）。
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

## 布局元素（2026-12-21）

### 解析侧

`/PageLayout` 元素循环此前把普通 `TextElement` 与 `PmfTitleTextElement`
读完后落入 `PageFrame::Other` 丢弃（参考样本 7 个根元素中有 5 个是
`TextElement`，类标识 `{204034D3-F6EA-11D0-83AD-080009B996CC}`）。
`PageLayoutElements10_1` 新增 `text_elements: Vec<(u32, TextElementBody10_1)>`
保存键与体，`read_page_frame` 把两类文本分派为 `PageFrame::Text`。组元素
（`GroupElement`）内的文本与地图框本就已解析，只需在投影时遍历。

### 中间模型

`model::Map` 新增 `layout: Option<Layout>`；`Layout { name, page, items }`，
`LayoutItem::MapFrame(MapFrameItem)` 与 `LayoutItem::Text(TextItem)`。
位置与大小统一保存为源页面单位下的轴对齐包围盒（`x`/`y`/`width`/
`height`），文本的点几何按锚点处理（`width` = `height` = 0）。

`mapping/layout_projection` 只搬运已确认字段：

- 地图框：`IMap` 槽回引 `/Maps` 根 Map 时按调用方的键 → 数据框序号映射
  得到 `map_frame_index`，范围与坐标系取该数据框；内嵌 Map 取内嵌体的
  显示范围与空间参考，`map_frame_index` 为 `None`。几何取
  `BaseFrameElement` 几何槽的轴对齐包围盒；样本为 5 点闭合多边形（与矩形
  元素同形），优先用点集极值、空记录才退回记录包络。几何槽为空、回引、
  体未解析或 `Multipoint`/`GeometryBag`/`MultiPatch` 时不构造元素并诊断。
- 文本：文本与名称取自 `TextElement` 体；字体经
  `style_projection::font_from_std`（StdFont），颜色经
  `style_projection::project_color` 取 TextSymbol 的第一个 IColor 槽
  （`color1`，与 `TextSymbol::Color` getter 的底层 FillSymbol 空槽回退对位）。
  几何为点、Polyline 或 Polygon 时取位置，其余不构造元素并诊断。
- 页面：尺寸取布局尾段 `Page` 扩展的 `size`（参考样本 v1、纸张编号 7
  = A4、方向 2、`[29.7, 21.0]`）；未读到或不是有限正数时为 `None`。

### 写出层

`output/qgis_layout` 以 QGIS 4.4.0-Auckland 的 `QgsPrintLayout::writeXml()`
实测输出为准，并用 `QgsProject.read()` 读回核对（`temp/probe_layout.py`、
`temp/probe_minimal_layout.py`，未提交）：

- `<Layouts>` 是 `<qgis>` 的直接子元素，位于 `<properties>` 之后、
  `</qgis>` 之前（实测顺序：`projectMetadata`、`Annotations`、`Layouts`、
  `ElevationProfiles` …）。
- `<Layout name="..." printResolution="300" units="mm">`；内部先
  `<PageCollection>`（页面项 `type="65638"`），再逐个 `<LayoutItem>`。
- 地图项 `type="65639"`：`position="x,y,mm"`、`size="w,h,mm"`、
  `<Extent xmax xmin ymax ymin/>`；`keepLayerSet="false"` + `<LayerSet/>`
  表示跟随工程图层树；`keepLayerSet="true"` 时 `<LayerSet>` 内按框写出
  `<Layer name provider source>图层id</Layer>`（空图层集为 `<LayerSet/>`，
  见[多数据框真实图层与布局绑定](#多数据框真实图层与布局绑定2026-12-21)）。
  地图框指向主画布数据框时用前者，否则用后者并诊断
  `layout-map-frame-not-selected` / `layout-map-frame-index-unavailable`。
- 文本项 `type="65641"`：`labelText`、`position`/`size`，字体与颜色写在
  `<text-style fontFamily fontSize fontSizeUnit="Point" fontWeight
  fontItalic fontUnderline fontStrikeout textColor="r,g,b,a"/>`。
  QGIS 文本项不按尺寸裁剪文字（实测 0×0 与 40×8 mm 渲染出的暗像素数相同），
  点锚点文本写 `size="0,0,mm"`。
- 读回时 QGIS 按范围保持地图项纵横比（`setExtent` 后项高随范围变化），
  因此写出前不强制框与范围同比例；源数据若两者不一致，以范围为准。
- QGIS 读回后 `QgsLayoutItemMap.layers()` 为延迟解析（`keepLayerSet=false`
  时读回即为空），不能据此判断是否渲染；测试改为渲染页面并统计地图区域
  暗像素。

坐标换算的两项推断（均输出诊断）：

- **单位**：源页面尺寸 `29.7 × 21.0` 与 A4 横向厘米一致，元素几何与页面
  尺寸同一数值尺度，按厘米 → 毫米（×10）。原生 `IPage::Units` 的持久化
  字段尚未定位，诊断 `layout-page-unit-assumed`。
- **原点**：源坐标按左下原点、Y 向上换算为 QGIS 的左上原点
  （`y_qgis = page_height − (y + height)`）。依据：参考样本标题「工作底图」
  位于 y ≈ 20.46/21（版面顶部）、比例「1:5000」与坐标系统说明位于
  y ≈ 1.9（版面底部）；未由 10.1 原生取证确认，诊断
  `layout-page-origin-assumed`。

### 样本投影结果

参考样本 `/PageLayout`（v15，7 个元素）：1 个 `MapFrame`（键 2227，
`IMap` 槽回引 `/Maps` 根 Map 键 29 → 数据框 0，几何为 5 点闭合多边形
`(2.293, 1.984)–(28.018, 19.355)` cm，范围与坐标系取数据框 0）、1 个
`GroupElement`（「ZBZ」，内含矩形与 `MarkerElement`，均未映射）、5 个
`TextElement`（点锚定；文本为图例说明、坐标系统说明、比例、标题与一个
两空格的占位项；字体 StdFont 名称为 GBK 字节 `[cb ce cc e5]` /
`[b5 c8 cf df]`，字重 400/700，字号 12/27.75 pt）。页面 29.7 × 21.0 cm。

转出工程在 QGIS 4.4 读回：页面 297 × 210 mm；地图项位置
`(22.93, 16.45)` mm、大小 `(257.249, 173.71)` mm、范围与数据框一致；5 个
文本项字体回退为 Sans Serif（字体名不可映射），字号 12/28 pt，颜色一致。
其中一个文本项「ZDSZB2」（两空格）的源 y = 29.79 cm 超出 21 cm 页高，
换算后位于页面上方 −87.9 mm；该元素在源工程中的实际位置需在 ArcMap 中
核对，未做猜测性修正。

### 验证

- `tests/output/qgis_layout.rs`：无布局时不写 `<Layouts>`；地图框与文本的
  XML 结构、厘米→毫米与 Y 轴换算、`<Extent>` 属性、字体/颜色属性；回引
  序号缺失、范围缺失、未选主画布的诊断顺序；缺页面尺寸时不换算 Y；非法
  位置、空文本、零宽地图框被跳过并诊断；字体/颜色不可用的诊断；XML 非法
  字符拒绝；参考样本冒烟（1 个地图框回引数据框 0、页面 29.7 × 21.0、文本
  点锚定）。
- QGIS API 读回（`tests/fixtures/qgis/verify_layout.py`）：布局名、页面
  297 × 210 mm、地图项位置 `(20, 40)` mm 与大小 `(200, 150)` mm、范围、
  `keepLayerSet=false`、工程图层集、地图区域实际渲染像素（暗像素 > 20）、
  文本内容与字体（SimSun 12 pt 粗体斜体）与颜色 `#ff2b06`。

### 未解决问题

1. 页面单位（厘米）与 Y 轴方向（左下原点）是样本与 ArcObjects 约定支持
   的推断，未由 10.1 原生取证确认。
2. 字体名称为 GBK 等非 UTF-8 字节时不写 `fontFamily`，QGIS 回退默认字体。
3. 文本的对齐、换行、字符间距、角度、背景与阴影未映射；地图框的边框、
   背景、格网与比例锁定未映射。
4. `ParagraphTextElement`、组内文本已接入投影，但参考样本没有实例，
   只有单元测试覆盖；`GroupElement` 的变换（位置/旋转）未应用于子元素。
5. 图例、比例尺、指北针见下一节；图片、矩形与标记元素未映射。
6. 样本中一个文本项的源坐标超出页高，其真实位置需在 ArcMap 中核对。
7. 未在 ArcMap 10.1 / QGIS 界面中目视检查。

## 布局装饰项（2026-12-21）

闭合「转换布局中的图例 / 比例尺 / 指北针」。参考样本 `/PageLayout` 没有
MapSurroundFrame 元素（7 个根元素为 1 个地图框、5 个文本与 1 个占位），
全部结论来自解析器的合成输入与 QGIS 4.4.0-Auckland API 实测，未在 ArcMap
10.1 中核对。

### 中间模型

`LayoutItem` 新增三个变体：

- `Legend(LegendItem { name, x/y/width/height, map_frame_index, title })`；
- `ScaleBar(ScaleBarItem { name, x/y/width/height, map_frame_index, divisions,
  units, unit_label, division })`；
- `NorthArrow(NorthArrowItem { name, x/y/width/height })`。

`units` 保存 `IScaleBar::Units` 的 `esriUnits` 枚举名（10.1 esriSystem.olb，
`LoadTypeLibEx` 解析：0 Unknown、1 Inches、2 Points、3 Feet、4 Yards、
5 Miles、6 NauticalMiles、7 Millimeters、8 Centimeters、9 Meters、
10 Kilometers、11 DecimalDegrees、12 Decimeters）。

### 投影

`mapping/layout_projection` 遍历 `PageLayoutElements10_1::surround_frames`，
按 IMapSurround 槽体分派：`Legend` → `LegendItem`（标题取 Legend 体的标题
字段）、四个填充比例尺子类 → `ScaleBarItem`（`base_shorts[0]` Divisions、
`base_int32_a` Units、`base_number_string` UnitLabel、`division()` 取基类
double 或 v4 起的覆盖值）、`MarkerNorthArrow` → `NorthArrowItem`。MapTitle、
ScaleText、ScaleLine 见「布局装饰项补齐（2026-12-26）」；无子类的 Scalebar
不进入模型，只保留诊断。

关联数据框按三条 10.1 已确认字段依次解析：装饰物共同前缀的 IMap 回引 →
内嵌 MapFrame 的 IMap 槽 → IMapFrame 回引所指 MapFrame 的 IMap 槽；三者
都要求目标是 `/Maps` 根循环中的 Map 键。名称取 `BaseFrameElement` 的元素
名称，为空时回退到装饰物名称；位置与大小优先取装饰框自身的 `bounds`
槽（版本 <2 几何、≥2 IEnvelope），不可用时回退 `BaseFrameElement` 几何槽。
组内装饰框（`GroupChild10_1::SurroundFrame`）的遍历见「布局装饰项补齐
（2026-12-26）」。

### 写出层

QGIS 4.4 实测结构（探测脚本未提交）：

- 图例 `type="65642"`：`map_uuid`（下划线）绑定地图项，`syncMode` 取
  `AllProjectLayers`（0，QGIS 新建图例的默认值）、`VisibleLayers`（1）或
  省略（2，Manual）；`resizeToContents="0"` 保留源框大小；`title` 为标题。
- 比例尺 `type="65646"`：`mapUuid`（驼峰）绑定地图项；`unitType` 取
  `meters`/`km`/`feet`/`mi`/`nautical`/`in`/`cm`/`mm`/`degrees`/`unknown`；
  `unitLabelString`、`numSegments`、`numSegmentsLeft`、`numSubdivisions`、
  `numUnitsPerSegment`、`numMapUnitsPerScaleBarUnit`、`segmentSizeMode`
  （0 固定、1 适应宽度）。`esriPoints`/`esriYards`/`esriDecimeters` 在 QGIS
  距离单位中没有对应项，不写 `unitType`。
- 指北针：QGIS 4.4 没有 `QgsLayoutItemMarker`，用 `QgsLayoutItemPicture`
  （`type="65640"`）加内置 `:/images/north_arrows/layout_default_north_arrow.svg`
  （`mode="2"`），`northMode="0"` 表示不随地图旋转、`"1"` 跟随真北。

地图项现在写出确定性 `uuid`（固定前缀 + 布局序号），图例与比例尺通过
`map_uuid`/`mapUuid` 引用；没有可引用的地图项时省略绑定并输出
`layout-surround-partial`。源单位为 `esriUnknownUnits`（按地图单位显示）时
`IScaleBar::Division` 直接写为固定分划（`segmentSizeMode="0"`，
`numMapUnitsPerScaleBarUnit="1"`）；其余单位下 Division 以地图单位保存，
换算为比例尺单位需要地图坐标系的单位，写出层拿不到，改按适应宽度
（`segmentSizeMode="1"`）交由 QGIS 按地图比例取整，并附诊断。

新增 `layout-item-outside-page`：任一写出项的位置或包围盒超出页面矩形
（`x<0`、`y<0`、`x+width>page_width`、`y+height>page_height`，页面尺寸未知
时跳过）即诊断，位置按源值原样写出。

### 样本投影结果

参考样本没有装饰框，三类元素均不出现。样本中源 y = 29.79 cm 的文本项写出
后位于页面之上，现在附带 `layout-item-outside-page` 诊断。

### 验证

- `tests/output/qgis_layout_surrounds.rs`：合成 `/PageLayout`（样本 `/Maps`
  + 1 个地图框 + 图例/填充比例尺/指北针三个装饰框）经真实解析器投影，核对
  两条数据框解析路径、名称、标题、分划数、单位与标签；三类元素的 XML
  类型、`uuid` 绑定、位置换算；缺绑定、无对应单位、空标题、非法标题与
  非法位置的诊断；越界诊断不改写位置；样本无装饰框的冒烟。
- QGIS API 读回（`tests/fixtures/qgis/verify_layout_surrounds.py`）：图例
  绑定地图项、标题、同步模式与图层列表；比例尺绑定、单位、分划数与适应宽度
  模式；指北针 SVG 路径与朝向模式；三者在渲染页上均有暗像素。地图项没有
  范围时 QGIS 无法计算比例，比例尺分划保持未定（`nan`），因此绑定地图项
  的范围是比例尺可用的前提。

### 未解决问题

1. 无子类 Scalebar 未映射；组内装饰框、MapTitle、ScaleText、ScaleLine 已
   由「布局装饰项补齐（2026-12-26）」接入，其未解决项见该节。
2. 图例只绑定图层集与标题，图例项、列数、字体、补丁与 LegendFormat 的
   间距/位置未映射；`syncMode` 固定为 `AllProjectLayers`。
3. 比例尺仅在源单位为「地图单位」时写出固定分划，其余单位由 QGIS 取整；
   `DivisionsBeforeZero`/`Subdivisions`、标签频率与位置、单位标签位置、
   条高与刻度符号未写出；单位为 Points/Yards/Decimeters 时无 QGIS 对应。
   `esriUnknownUnits`「按地图单位显示」的语义按 ArcObjects 约定处理，未由
   10.1 原生取证确认。
4. 指北针固定用 QGIS 内置箭头，源 MarkerNorthArrow 的标记符号、尺寸与
   角度未映射。
5. 全部为合成输入与 QGIS API 读回，未在 ArcMap 10.1 / QGIS 界面目视检查。

## 多层与字体标记符号（2026-12-21）

### 模型

- `SymbolLayer::FontMarker(FontMarker)`：`color`、`font: LabelFont`、
  `character_index`、`size_pt`、`angle`、`x_offset`、`y_offset`。
- 多层符号不引入独立变体：`MultiLayer{Marker,Line,Fill}Symbol` 的成员层
  递归投影后展平进 `Symbol.layers`，保持源顺序；嵌套多层同样展开。

### 投影

- 投影实现位于 `src/mapping/symbol_layers.rs`（`project_symbol` 对六类
  复合符号分派到 `project_compound_symbol`），`style_projection.rs` 保持
  1000 行上限内。
- 字段对位沿用解析器文档（`docs/arcmap-10.1-display-symbols-round2.md`
  「字符标记的几何属性与字体大小」）：`int32_c0` 为 CharacterIndex
  （getter `0x6eb9a710`），六个 double 依次为 Angle、Size、XOffset、
  YOffset、XScale、YScale。XScale/YScale 不投影。
- 字体优先取 v>3 的重写 StdFont 槽（Save 恒写该槽），其次 v<3 的字体
  对象，都没有时由 v≥3 的字体描述符重建：名 + Bold/Italic/Underline/
  Strikethrough 四个 BOOL + Weight/Charset + CY Size。Bold 不入样式位，
  由字重表达。
- 字号采用符号 Size；与字体字号相差超过 0.01 pt 时给出说明。
- 字体名不可解码（GBK 等非 UTF-8 字节）或为空时**不写**字体标记层：
  QGIS 4.4 的 `FontMarker` 省略 `font` 时默认族为 Dingbats（符号字体），
  会把普通字符渲染成无关符号。
- 体在成员层或颜色槽处停止、颜色不可用、CharacterIndex 为负时保留
  `Unsupported`；成员层中的未知类保留为 `Unsupported`（不跳过）。
- `PictureMarkerSymbol` 保留 `Unsupported`，说明以
  `picture-symbol-unconverted: ` 开头，只描述图像来源形态（版本、图像
  类型、内嵌块字节数、按魔数识别的 PNG/JPEG/BMP/EMF/WMF、StdPicture
  是否含数据），不输出路径原文。`PictureLineSymbol`（附内嵌
  PictureFill 槽状态）与 `PictureFillSymbol`（附图像类型与旧式位图块
  字节数）以同一码说明。

### 写出层

QGIS 4.4.0-Auckland 实测 `QgsFontMarkerSymbolLayer`：

| 属性 | 取值 |
| --- | --- |
| `font` | 字体族名（`fontFamily()`） |
| `chr` | **字面字符**（UTF-8，不是码点；代理对字符如 emoji 直接以原字符写出并读回） |
| `font_style` | 只接受 `Normal` / `Italic` / `Oblique`（`QFont::Style`） |
| `size` / `size_unit` | mm / `MM`（源 pt × 25.4 / 72） |
| `angle` | 度，直通（方向假设同 SimpleMarker） |
| `color` | `r,g,b,alpha` |
| `offset` / `offset_unit` | `"x,y"` mm / `MM` |
| `outline_*` | 源无轮廓：白色、宽度 0（不绘制） |

QGIS 的 FontMarker 没有粗体、字重、下划线或删除线属性：源字重 ≠ 400
或样式位含下划线/删除线时产生 `font-marker-style-partial`。字体名不可用
时写出层省略 `font` 并诊断 `font-marker-font-unavailable`（投影层已
拦截，正常路径不达）；孤立代理等非法标量省略 `chr` 并诊断
`font-marker-character-unavailable`。

多层符号按 `Symbol.layers` 顺序循环写出，维度以首个可支持层为准
（`FontMarker` 计为点维度）。`picture-symbol-unconverted` 经
`drawing.notes` 进入输出层诊断时按前缀分流为独立码，其余投影说明仍归
`drawing-incomplete`。

### 样本结果

参考样本 `/Maps` 只有单层 SimpleMarker/SimpleFill：三个要素图层均为
「单一符号（1 层）」，不出现 MultiLayer、CharacterMarker 或
PictureMarker。样本冒烟断言记录这一现状。

### 验证

- `tests/output/symbol_layer_projection.rs`（10 项）：合成流经真实解析器
  读出后投影，覆盖多层保持层序与层数、未知成员保留不跳过、体停止、
  CharacterMarker 的描述符字体与 v5 StdFont 槽优先、字体名不可用、
  PictureMarker 的 PNG 魔数识别、PictureLine/PictureFill 的未转换说明、
  样本冒烟。
- `tests/output/qgis_symbols.rs`：`FontMarker` 的 XML 属性、多层顺序与
  维度、三种诊断分支；`qgis_api` 读回断言 `fontFamily()`、`character()`、
  `size()`、`color()`、`angle()`、`offset()` 与多层类序。
- 未在 ArcMap 10.1 / QGIS 界面目视检查；代理对字符的实际渲染未验证。

### 未解决问题

1. 角度方向、`font_style` 的 `Oblique` 触发条件未由 10.1 原生取证确认。
2. 字重 700 的粗体在 QGIS FontMarker 中无法表达，只能诊断。
3. `PictureMarkerSymbol` 的内嵌位图已转换为 `RasterMarker` 与侧车图片，
   见下节「图片标记符号」；路径引用、EMF/WMF 与图片线/面符号仍未转换。
4. MultiLayer 各 int 数组、字符串向量的业务语义仍未定名，不参与投影。
5. 合成流的 StdFont 名字为 ASCII；参考样本不含 CharacterMarker，其 GBK
   字体名只出现在标注与布局文本，字体标记语境下非 ASCII 字体名无样本
   字节佐证。

## 图片标记符号（2026-12-21）

### 模型

- `SymbolLayer::Picture(PictureSymbol)`：`image: PictureImage::Bytes { format, data }`
  （`format` 为 `PictureFormat::{Png, Jpeg, Bmp}`）、`size`（磅）、`angle`、
  `x_offset`/`y_offset`。图片线/面符号（`PictureLineSymbol` /
  `PictureFillSymbol`）不在本节范围，仍保留 `Unsupported`。

### 投影

- `project_picture_marker` 从 `PictureMarkerSymbolBody10_1` 取内嵌字节：
  v9 类型 2 的全局内存块、v9 类型 3 与历史路径的 StdPicture 槽、v8 的
  内嵌块（历史路径依次取内嵌块、第二个、第一个 StdPicture 槽）。体在槽
  内停止或没有字节时保留 `Unsupported`。
- 字节按文件魔数识别：PNG（`89 50 4E 47`）、JPEG（`FF D8 FF`）、BMP
  （`42 4D`）投影为 `Picture`；EMF（`01 00 00 00` 头且偏移 40 处
  ` EMF`）、WMF（`D7 CD C6 9A`）与未识别字节保留 `Unsupported` 并诊断
  `picture-symbol-format-unsupported`。
- 图像类型 1 与历史路径的非空路径串：路径语义未取证，不复制外部文件，
  诊断 `picture-symbol-path-unconverted`；路径与内嵌块并存（仅 v8 可能）
  时采用内嵌块并诊断 `picture-symbol-path-ignored`。
- 几何属性按「图片标记的颜色与几何属性」对位：六个 double 依次为
  Angle、Size、XOffset、YOffset、XScale、YScale，取前四项。三个颜色槽、
  XScale/YScale、前景背景交换与透明度/亮度/对比度未映射，任一非默认值
  时诊断 `picture-symbol-effect-unconverted`。

### 写出层

QGIS 4.4.0-Auckland 实测 `QgsRasterMarkerSymbolLayer`：

| 属性 | 取值 |
| --- | --- |
| `imageFile` | 图像文件路径（不支持内嵌 base64） |
| `size` / `size_unit` | mm / `MM`（源 pt × 25.4 / 72） |
| `angle` | 度，直通（方向假设同 SimpleMarker） |
| `offset` / `offset_unit` | `"x,y"` mm / `MM` |
| 其余 | `alpha="1"`、`fixedAspectRatio="0"`、`scale_method="diameter"`、
  两个锚点为 `1` |

**相对路径**：QGIS 自己写出工程时 `imageFile` 就是相对工程目录的路径
（如 `probe_images/picture_0.png`）；写成 `目录/picture_N.ext` 后，QGS 与
QGZ 读回都按**工程文件所在目录**解析（QGZ 以 `.qgz` 所在目录为基准），
实测两者均渲染出 116 个红色像素，图片缺失时为 0。因此侧车图片放在
`{输出文件主干}_images/`，XML 写 `{主干}_images/picture_N.ext`。

- `qgis_symbols::ImageRegistry`：整个工程共用，按字节去重，同一图像只
  写一个文件，编号按首次出现顺序；`Builder.images` 在图层失败回滚时一并
  截断。`symbol_xml_with_diagnostics` 等旧入口只使用临时登记器，不返回
  图片字节；含图片层的符号须经 `*_with_images` 入口写出。
- `WriteOptions.image_prefix`（`None` = 与工程文件同目录）决定目录名；
  `write_project` 忽略调用方的值，按输出文件主干设为 `{主干}_images`，
  `to_qgs` 校验目录名只能是单个路径段。
- `write_project` 的顺序：写工程临时文件 → 每张图片先写同目录临时文件再
  重命名 → 发布工程。写图片失败或工程发布失败都清理本次写入的图片与
  本次新建的目录；目录已存在时只删文件，不动目录内其他内容。

### 样本结果

参考样本没有图片符号：`convert` 输出与 `dev` 等价（仅样本所在目录的
绝对路径不同），且不生成 `_images` 目录。

### 验证

- `tests/output/symbol_layer_projection.rs`：v9 PNG/JPEG/BMP 内嵌块、v9
  StdPicture 槽、v8 内嵌块、v3 StdPicture 槽、EMF/WMF/未识别字节、v9 路径
  引用与 v7 路径串（断言诊断不含路径原文）。
- `tests/output/qgis_pictures.rs`（10 项 + 1 项 QGIS API 读回）：
  `RasterMarker` 属性与单位换算、去重编号与多层顺序、尺寸 ≤ 0 与非有限
  数诊断、`to_qgs` 收集图片与目录名校验、QGS/QGZ 侧车图片与清理、覆盖
  替换；QGIS API 项读回 QGS 与 QGZ，断言 `layerType()=="RasterMarker"`、
  `path()` 解析到生成的图片、文件字节与源一致、渲染像素非空白。
- `cargo fmt --check` 通过；全量 `cargo test` 1941 通过、0 失败；
  `--test output -- --ignored` 11 项 QGIS API 读回通过。
- 未在 ArcMap 10.1 / QGIS 界面目视验收。

### 未解决问题

1. 魔数识别只覆盖 PNG/JPEG/BMP；GIF、TIFF 与 EMF/WMF 的写出未取证
   （QGIS RasterMarker 对 EMF/WMF 的支持未验证）。
2. 内嵌块与 StdPicture 槽内数据的 ArcMap 运行期解码（StdPicture 的
   `word2`、魔数分派）未取证，字节原样落盘。
3. 三个颜色槽、XScale/YScale、前景背景交换与透明度/亮度/对比度未映射。
4. 路径引用（图像类型 1、历史路径串）未转换：外部文件是否随 MXD 分发、
   路径基准目录均未取证。
5. 覆盖已有工程时，若某张图片在替换旧文件后、后续图片写入失败，被替换
   的旧图片不会恢复（工程文件本身未发布）。
6. `PictureLineSymbol` / `PictureFillSymbol` 见下节「图片填充与图片线符号」。

## 图片填充与图片线符号（2026-12-21）

### 模型

- `SymbolLayer::PictureFill(PictureFillSymbol)`：`image`（与图片标记共用
  `PictureImage::Bytes`）、`image_width`/`image_height`（图片原始尺寸，磅）、
  `x_scale`/`y_scale`、`angle`、`x_offset`/`y_offset`、
  `x_separation`/`y_separation`。
- `SymbolLayer::PictureLine(PictureLineSymbol)`：`fill: PictureFillSymbol`
  （内嵌 PictureFillSymbol 的图像与图块几何）、`width`（线宽，磅）、
  `offset`（线偏移，磅）、`rotate`（Rotate 原始字节是否非零）。图片线不
  展开为填充层：它是独立的线维度符号（QGIS 线符号不能包含填充层），且
  外层 Width/Offset/Rotate 没有填充语义。

### 投影

- `project_picture_fill` 从 `PictureFillSymbolBody10_1` 取图像：v8 类型 2
  位图块、类型 3 与旧路径的 StdPicture 槽、版本 7 附加位图块；魔数识别
  与图片标记共用（PNG/JPEG/BMP）。路径引用（类型 1 / 非空路径串）保留
  `Unsupported` 并诊断 `picture-symbol-path-unconverted`（不复制外部文件、
  不输出路径原文）；EMF/WMF 与未识别字节诊断
  `picture-symbol-format-unsupported`。
- 图片原始尺寸优先取 Save 写入流、Load 读后即弃的两个 double（DisplayCore
  `0x6eb73580` 按 HIMETRIC 或 96 dpi 像素换算为磅）；为 0 或非法时按文件头
  像素尺寸（PNG IHDR / BMP 信息头 / JPEG SOF）与 96 dpi 推算并诊断
  `picture-fill-size-assumed`；文件头也读不出时尺寸为 0 并诊断
  `picture-fill-size-unavailable`。
- 七个 double 按 getter 对位（见
  `docs/arcmap-10.1-display-symbols-round2.md`「图片填充的几何属性」）依次
  为 Angle、XScale、YScale、XOffset、YOffset、XSeparation、YSeparation；缩放
  非正或非有限按 1.0、其余非有限按 0 写出并诊断
  `picture-fill-geometry-invalid`。三个颜色槽、前景背景交换与透明度/亮度/
  对比度任一非默认值时诊断 `picture-fill-effect-unconverted`。
- 轮廓符号槽（`IFillSymbol::Outline`）存在且投影为线层时，线层紧随图片
  填充层写出（QGIS 面符号可叠加线层）。
- `project_picture_line` 取外层 Rotate、Offset、Width（对位见「图片线的
  标量属性」）；内嵌 PictureFillSymbol 槽为空标记/回引时保留
  `Unsupported`；Width/Offset 非有限时不投影；Rotate 非零时只记录说明，
  写出层不映射（该标志的绘制含义未由 10.1 原生取证确认）。

### 写出层

QGIS 4.4.0-Auckland 实测：

| 层 | 属性 | 行为 |
| --- | --- | --- |
| `RasterFill` | `alpha angle coordinate_mode height imageFile offset offset_map_unit_scale offset_unit width width_map_unit_scale width_unit` | 图像拉伸到 `width`×`height` 图块并在面内重复平铺；`angle` 旋转整个图案（45° 时周期变为 √2 倍）；`offset` 平移图案原点（+y 在画面上向下）；`width_unit` 写 `MM`（默认 `Pixel`）；`coordinate_mode=0`（Feature） |
| `RasterLine` | `alpha capstyle imageFile joinstyle line_width line_width_unit offset offset_map_unit_scale offset_unit width_map_unit_scale` | 图像拉伸到线宽并沿线重复（图案画刷）；`line_width=0` 不绘制 |

选型：`PointPatternFill` 嵌 `RasterMarker` 只有一个 `size`，`fixedAspectRatio`
实测不改变像素宽高比，无法表达 XScale/YScale 的独立缩放，也不支持图案
整体旋转，故选 `RasterFill`；`LinePatternFill` 是线填充，与图片无关。
映射：图块 `width = image_width × XScale`、`height = image_height ×
YScale`（磅 → 毫米）；`angle` 直通；`offset = (XOffset, YOffset)`（QGIS 的
+y 向下与 ArcObjects 的向上为正相反，方向未由原生取证确认，按原值直通）。
**图块间距无 QGIS 对应**：`RasterFill` 的图像总是填满图块，
XSeparation/YSeparation 非零时只诊断 `picture-fill-separation-unconverted`。
图片线：`line_width = Width`、`offset = Offset`；内嵌填充的缩放/间距/角度/
偏移或 Rotate 非默认值时诊断 `picture-line-fill-partial`。图块尺寸 ≤ 0
（QGIS 退化为拉伸到面边界）与线宽 ≤ 0（QGIS 不绘制）分别诊断
`picture-fill-size-invalid`、`picture-line-width-invalid`。侧车图片与图片标记
共用 `ImageRegistry`（同字节去重）。

另修正 `qgis::frames::split_diagnostic`：符号写出层只给出码（如
`unknown-style`）的诊断此前因没有 `code: 说明` 形式而全部归入
`style-diagnostic`，现按登记表识别为各自的码。

### 样本结果

参考样本 `/Maps` 不含图片填充与图片线，`convert` 输出无 `RasterFill`/
`RasterLine`，不生成 `_images` 目录。

### 验证

- `tests/output/qgis_picture_fills.rs`：合成 v8 PictureFillSymbol（类型 2
  位图块、类型 3 StdPicture 槽、版本 7 旧路径与附加位图块、类型 1 路径、
  EMF）与 PictureLineSymbol（内嵌填充、Rotate、空槽、非有限 Width）经真实
  解析器读出后投影，覆盖几何对位、尺寸回退（PNG/BMP/JPEG 文件头）、轮廓
  线层、效果/几何诊断；`to_qgs` 的 `RasterFill`/`RasterLine` 属性与单位换算、
  侧车图片去重、诊断码登记；`write_project` 的侧车图片落盘；QGIS API 读回
  `RasterFill`/`RasterLine` 并渲染（面与线均出现红色像素）。
- `tests/output/symbol_layer_projection.rs` 改为覆盖内嵌块只有魔数、读不出
  像素尺寸的情形。
- `cargo fmt --check` 通过；全量 `cargo test` 1952 通过、0 失败；
  `--test output -- --ignored` 12 项 QGIS API 读回通过。
- 未在 ArcMap 10.1 / QGIS 界面目视验收。

### 未解决问题

1. 字段单位按 ArcObjects 约定取磅，图块尺寸 = 图片尺寸 × 缩放、间距为
   图块间空隙的绘制语义未由 10.1 绘制路径（`0x6eb71ee0`）逐项确认；QGIS
   无图块间距，间距非零时平铺密度与 ArcMap 不同。
2. `Rotate` 的绘制含义、YOffset 方向、`discard_doubles` 与 HIMETRIC 尺寸在
   运行期的关系未由原生运行取证确认。
3. 三个颜色槽、前景背景交换、透明度/亮度/对比度未映射；图片线的内嵌填充
   缩放/间距/角度/偏移在 QGIS `RasterLine` 中无对应。
4. 路径引用、EMF/WMF 与未识别字节不转换；GIF/TIFF 未取证。

## 多数据框真实图层与布局绑定（2026-12-21）

### 改动

- `output/qgis::write_frames` 对每个数据框调用 `Builder::nodes`：所有框的
  叶图层都经 `Builder::layer` 生成为真实 `maplayer`（数据源 URI、渲染器、
  标注与诊断），id 前缀 `mxd2qgz_frame_{i}`。选中框的树直接进入根图层树；
  未选框的树包进 `checked="Qt::Unchecked" expanded="0"` 的组，组内条目的
  勾选状态仍按源可见性保留。`frame-not-selected` 文案改为「该框图层已
  作为真实图层写出，位于未勾选组；在 QGIS 中勾选该组即可显示」。
- 未选框中无法构造数据源的叶图层不再拖垮整个工程：回滚该图层失败前
  已写入的 `maplayer` 片段与诊断，改留 `source=""` 占位条目并产生
  `frame-layer-degraded`。主画布沿用原规则直接报错。
- `qgis_frames::FrameLayerRef { id, name, provider, source }` 记录每个框
  实际写出的图层；`qgis::frame_layer_ids` / `qgis_frames::frame_layer_ids`
  只按模型预算 id，规则与 `Builder::nodes` 一致。
- 布局地图项：选中框 `keepLayerSet="false"` 跟随工程图层树；非选中框
  `keepLayerSet="true"`，按该框的 `FrameLayerRef` 写 `<LayerSet>`。内嵌
  Map（无 `map_frame_index`）仍为空图层集与原诊断。

### QGIS 4.4.0-Auckland 实测

- **`<LayerSet>` 写法**：让 QGIS 自己 `setKeepLayerSet(True)` +
  `setLayers([...])` 后 `write()`，输出为
  `<LayerSet><Layer name="..." provider="ogr" source="...">图层id</Layer></LayerSet>`。
- **读回规则**（`QgsProject.read()` 后查 `QgsLayoutItemMap.layers()`）：
  以 `<Layer>` 文本中的图层 id 定位工程图层；`name` 不参与匹配；id 短于
  10 字符时 QGIS 会随机替换工程图层 id，此时改按 `provider` + `source`
  匹配，同源图层无法区分（探针里两个同源图层都解析到第一个）；只写
  `<Layer id="..."/>`、`<layer id="..."/>`、`<layerSetLayer id="..."/>` 或
  缺 `provider`/`source` 的写法均被**静默忽略**（不报错、`layers()` 为空、
  不渲染）。
- **未勾选组仍渲染**：图层位于 `checked="Qt::Unchecked"` 的组内时，
  `layerTreeNode.isVisible()` 为假、主画布不显示，但 `keepLayerSet="true"`
  的地图项照常渲染该图层（蓝色点 1897 像素，对照的勾选图层 0 像素）。
- **叠放顺序**：`layers()` 按写出顺序读回，首个 `<Layer>` 绘制在最上层，
  与图层树顺序一致。

### 验证

- `tests/output/qgis_frames.rs` 重写为 8 项单元测试 + 1 项 QGIS API 读回：
  双框模型的每个叶图层都有真实 `maplayer`、未选框组为 `Unchecked`、组内
  子层按源可见性、`frame_layer_ids` 与 XML 中的 id 完全一致、未选框
  条目的 `source` 与 `maplayer` 的 `datasource` 一致、诊断文案、空框保留
  组、降级回滚、单框无 frame 诊断。QGIS API 项断言两框图层均加载且
  `isValid()`、未选框 `isVisible()` 为假、绑定地图项 `layers()` 恰为该框
  图层，并渲染页面核对两个地图项分别只含本框颜色像素（红 392 / 蓝 388）。
- `tests/output/qgis_layout.rs` 新增未选框 `<LayerSet>` 结构断言（id、
  `name`、`provider`、`source` 与 maplayer 一致）与诊断文案；`qgis.rs`
  多框测试补 id 与文案断言。
- `cargo fmt --check` 通过；全量 `cargo test` 1920 通过、0 失败；
  `--test output -- --ignored` 10 项 QGIS API 读回通过。参考样本
  `convert` 输出与改动前**逐字节一致**（单框工程的 `<LayerSet/>` 写法
  保持不变）。

### 未解决问题

1. 地图项的 `<Extent>` 按工程坐标系解释；未选框 CRS 与主画布不同时，
   该地图项的范围语义未验证（QGIS 会按图层自身 CRS 重投影绘制）。
2. 未选框图层的渲染器与标注随图层写出，但主画布只显示选中框；用户
   勾选该组后两框图层叠加显示，是否符合预期需人工判断。
3. `<Layer>` 的 `provider` + `source` 匹配是 id 失效时的回退路径，未在
   真实 QGIS 工程文件（含相对路径、`|layername=` 等）上验证。
4. 未在 ArcMap 10.1 / QGIS 界面目视验收。

## 布局图片与矩形元素（2026-12-22）

### 模型

- `LayoutItem::Picture(PictureItem { name, x, y, width, height, image,
  rotation })`：`image` 复用符号图片的 `PictureImage::Bytes`；`rotation`
  当前恒为 `None`（图片元素体中没有已对位的旋转字段）。
- `LayoutItem::Rectangle(RectangleItem { name, x, y, width, height, fill })`：
  `fill: Option<Symbol>`，无填充或符号不可投影时为 `None`。该条目在
  下一节推广为 `LayoutItem::Shape(ShapeItem)`，矩形不再有独立变体。

### 投影

- **图片**（`PictureElement10_1`）：几何取 `BaseFrameElement`（版本 ≥3）或
  旧 `RectShapeElement`（版本 ≤2）几何槽的包围盒；图像字节取内嵌
  StdPicture 槽（`StdPictureBody10_1::image_data`），魔数识别复用符号层的
  `sniff_picture_format`（PNG/JPEG/BMP）。嵌入标志未置位（引用外部文件）时
  只保留诊断、不复制也不回显路径；EMF/WMF 与未识别字节按魔数名诊断。
- **矩形**（`RectangleElement10_1`）：几何取 `shape` 的包围盒；`fill` 经
  `project_symbol` 投影。投影结果只含填充层（`Fill`/`PictureFill`）时保留；
  含点/线层或只有 `Unsupported` 层时降级为无填充并诊断。矩形读取器本身
  要求 IFillSymbol 槽完整，未闭合的填充类会使整个元素被拒绝（沿用既有
  行为，本轮未改）。
- 组内（`GroupElement` 子元素）的图片与矩形同样投影。

### 写出层

- `layout_xml_with_diagnostics` 新增 `images: &mut ImageRegistry` 参数：
  布局图片与符号图片共用同一份登记表、同一去重与同一
  `{输出文件主干}_images/` 目录。
- **`QgsLayoutItemPicture`**（`type="65640"`）：`file="layout_images/picture_N.png"`
  （相对工程目录）、`resizeMode="0"`（Zoom，等比缩放到项框内居中）、
  `position="x,y,mm"`、`size="w,h,mm"`、`visibility="1"`。省略 `mode`
  （QGIS 按文件内容判定格式）、`anchorPoint`、`pictureWidth/Height`、
  `svgFillColor` 等 QGIS 自写时才带的默认值。旋转时写 `itemRotation`，
  `position` 按 QGIS `setItemRotation` 的约定写成「项中心 + 旋转后的
  (−w/2, −h/2)」，使项中心不动（实测：未旋转 (20,40) 50×30 旋转 15° →
  QGIS 自写 `24.7341,34.0406`，与本层公式一致）。
- **`QgsLayoutItemShape`**（`type="65643"`）：`shapeType="1"`（矩形）、
  `position`、`size`、`visibility="1"`；填充符号作为 `<LayoutItem>` 的直接
  子元素 `<symbol type="fill">` 写出，结构（`<data_defined_properties>` +
  `<layer class="SimpleFill">` + `<Option type="Map">`）与图层符号完全相同，
  直接复用 `qgis_symbols::symbol_xml_with_images`。无填充时写透明的
  `SimpleFill`（`color` alpha 0、`style="no"`、`outline_style="no"`），
  不遮挡下方地图；QGIS 读回为 `#ffffff` alpha 0、`NoPen`。

### 样本结果

参考样本 `/PageLayout` 的 7 个根元素中，此前记为「1 个占位」的那个实为
`RectangleElement`（解析器已把它收进 `rectangles`，只是投影层没有消费），
位于地图框右侧（QGIS 坐标 270.127,16.395 mm，10.237×19.474 mm），填充为
白色 `SimpleFill`、轮廓透明。现在写出为白色矩形项；样本不含布局图片。

### 验证

- 新增 `tests/output/qgis_layout_picture_shape.rs`：合成 `/PageLayout`
  （5 个图片元素：PNG、EMF、外部路径、空数据、同一 PNG；3 个矩形：蓝色
  `SimpleFill`、空槽、`LineFillSymbol` 未细化）经真实解析器 → 投影 →
  `to_qgs` → `write_project`。断言两张同字节图片共用 `picture_0.png`、
  位置/尺寸/`resizeMode`、蓝色填充颜色、无填充符号与三类诊断。
- QGIS 4.4.0-Auckland API 读回：2 个图片项绑定侧车 PNG、`resizeMode=Zoom`、
  `itemRotation=0`、位置与尺寸正确；3 个矩形项形状为 Rectangle、蓝色项
  颜色 `#0000ff`、其余两项 alpha 0 且 `NoPen`；渲染 108678 个红色像素与
  501736 个蓝色像素。
- `cargo fmt --check` 通过；全量 `cargo test` 无失败；
  `--test output -- --ignored` 13 项 QGIS API 读回全部通过。

### 未解决问题

1. **图片旋转未接入**：`PictureElement10_1` 的 `envelope_bits`（v6 的 32
   字节 WKSEnvelope）与三个 `source_strings` 的语义未对位，元素旋转角
   没有已确认的持久化字段；旋转的多边形几何只能推得包围盒。
2. **页面单位与原点**沿用布局已有假设（厘米、左下原点），未由 10.1 原生
   取证确认。
3. `resizeMode` 固定为 Zoom（等比）；ArcMap `IPictureElement` 的
   `MaintainAspectRatio`、`PictureSwap（前景/背景交换）`、透明度、亮度/
   对比度未读取或未映射。
4. 矩形的边框、阴影与 `BaseFrameElement` 的 DraftMode 未映射；图片元素
   的 BaseFrameElement 边框/背景同样未映射。
5. GIF/TIFF/JP2/IMG/SID 字节未纳入魔数嗅探，与图片符号一致。
6. 未在 ArcMap 10.1 / QGIS 界面目视验收；合成流只覆盖代码契约。

## 布局圆/椭圆元素（2026-12-22）

### 模型

- `LayoutItem::Shape(ShapeItem { name, x, y, width, height, kind, fill })`
  取代此前的 `LayoutItem::Rectangle(RectangleItem)`：矩形、圆与椭圆的
  持久化体在 10.1 读取器里本就是同一个 `RectShapeElement10_1`（同一
  `read_rect_shape_element_10_1`，只差类标识），几何与填充处理完全相同，
  因此不复制一份字段相同的结构体，只增加一个两值的 `ShapeKind`。
- `ShapeKind::{Rectangle, Ellipse}`：`CircleElement` 与 `EllipseElement`
  都映射为 `Ellipse`。QGIS 4.4 的 `QgsLayoutItemShape` 只有
  Ellipse=0/Rectangle=1/Triangle=2，没有独立的圆；包围盒为正方形时
  椭圆即为圆。

### 投影

- `project_shape(element, kind, …)` 由原 `project_rectangle` 泛化：
  几何取 `shape` 的包围盒，`fill` 经 `project_symbol`；只含填充层时
  保留，含点/线层或只有 `Unsupported` 层时降级为无填充并诊断。
- 根级 `circles_and_ellipses` 与组内 `GroupChild10_1::CircleOrEllipse`
  都经 `project_circle_or_ellipse` 按类标识分派；类标识不属于已确认的
  两类时只留诊断，不投影。
- 填充缺口诊断按类别派生（`ShapeKind::fill_diagnostic`，投影与写出层
  共用同一来源）：矩形沿用 `layout-rectangle-fill-partial` /
  `layout-rectangle-fill-unavailable`，圆/椭圆使用
  `layout-ellipse-fill-partial` / `layout-ellipse-fill-unavailable`。
  `layout-rectangle-fill-partial` 此前未在 `split_diagnostic` 登记、会被
  归入 `style-diagnostic`，本次一并登记。

### 写出层

- `write_shape` 按模型 `kind` 写 `shapeType`（`ShapeKind::qgis_shape_type`：
  Ellipse → `0`、Rectangle → `1`），其余与矩形一致：`type="65643"`、
  `position`/`size`、填充符号作为 `<LayoutItem>` 直接子元素，无填充时写
  透明 `SimpleFill`。

### 验证

- 扩展 `tests/output/qgis_layout_picture_shape.rs`：合成 `/PageLayout`
  追加 `CircleElement`（绿色 `SimpleFill`，5×5 cm 正方形包围盒）与
  `EllipseElement`（空填充槽，6×3 cm），经真实解析器 → 投影 →
  `to_qgs` → `write_project`。断言 `kind == Ellipse`、位置与尺寸、
  `shapeType="0"`、绿色填充与无填充符号，以及
  `layout-ellipse-fill-unavailable` 诊断。
- QGIS 4.4.0-Auckland API 读回：5 个形状项中 2 个
  `shapeType() == QgsLayoutItemShape.Ellipse`；圆项 (20, 30) mm、
  50×50 mm 中心渲染出 2304 个绿色像素，包围盒左上角 6×6 mm 区域为 0
  个绿色像素，证明按椭圆而非矩形渲染；无填充椭圆不遮挡页面背景。
- `cargo fmt --check` 通过；全量 `cargo test` 与
  `--test output -- --ignored` 见提交说明。

### 未解决问题

1. 圆元素的包围盒非正方形时按椭圆写出；ArcMap 10.1 对非正方形包围盒
   圆元素的实际绘制（取内切圆还是椭圆）未取证。
2. 参考 `/PageLayout` 样本与介质模板都没有圆/椭圆实例，只有合成流与
   QGIS API 读回覆盖；组内圆/椭圆的投影分支与根级共用同一函数，未单独
   以合成组流覆盖写出。
3. 圆/椭圆的边框、阴影、`BaseFrameElement` 的 DraftMode 与旋转未映射，
   与矩形一致。
4. 未在 ArcMap 10.1 / QGIS 界面目视验收。

## 渐变、线与点状填充符号（2026-12-22）

闭合 `GradientFillSymbol`、`LineFillSymbol`、`MarkerFillSymbol` 三类填充
符号到 QGIS 的映射。参考样本 `/Maps` 与 10.1 介质模板都没有实例，本节
结论来自合成流、类型库解析与 QGIS 4.4.0-Auckland 的 API 读回与渲染。

### 枚举证据

esriDisplay.olb 10.1.0.3035（SHA-256
`5f64ecc7511ca3a8174bab83a57f550d3703a5c96131262771ad1a2e78ad3660`，解析
方法同[样式枚举](mxd-10.1-display-style-enums.md)）经 wine `LoadTypeLibEx`
读出：

- `esriGradientFillStyle`：0 `esriGFSLinear`、1 `esriGFSRectangular`、
  2 `esriGFSCircular`、3 `esriGFSBuffered`。
- `esriMarkerFillStyle`：0 `esriMFSGrid`、1 `esriMFSRandom`。

类型库没有这两个接口的文档字符串；角度与间距的方向约定均未在类型库
或反编译成果中找到证据。

### 模型

- `SymbolLayer::GradientFill(GradientFillSymbol { stops, angle, percentage,
  interval_count, style })`：`stops` 为 `(位置 0..1, 颜色)` 升序列表。
  `percentage`/`interval_count` 只保留不写出。
- `SymbolLayer::LinePatternFill(LinePatternFillSymbol { line: Symbol,
  angle, offset, separation })`。
- `SymbolLayer::PointPatternFill(PointPatternFillSymbol { marker: Symbol,
  x_offset, y_offset, x_separation, y_separation, style, grid_angle })`。
  内嵌的线/点符号保留 `project_symbol` 的递归投影结果而不是单一
  `LineSymbol`/`MarkerSymbol`：多层线、字体标记与图片标记都能作为子符号
  写出，写出时按维度校验。

### 投影

`src/mapping/pattern_fills.rs`（`symbol_layers.rs` 已接近 1000 行上限，
新族单独成模块）：

- 色带 → 停靠点：`AlgorithmicColorRamp` 起止两色写 0.0/1.0；
  `PresetColorRamp` 的 N 色等距写 0..1（N=1 时两端同色）；
  `MultiPartColorRamp` 按子渐变权重（`loaded_weight_bits`，缺失或非法回退
  原生旧版本默认 1.0 并诊断 `gradient-ramp-weight-assumed`）把各段停靠点
  线性映射到 `weight_i/Σweight` 的区间，段界处两个停靠点位置相同；
  `RandomColorRamp` 在运行期按种子生成颜色、没有可保存的停靠点，空槽、
  回引、未闭合实现类与含不可用颜色槽的色带一并保留 `Unsupported`
  并诊断 `gradient-ramp-unconverted`（CMYK 自「CMYK 颜色（2026-12-26）」
  起可换算）。
- GradientFill 的 `double_44`/`int32_2c`/`double_24`/`int32s[0]` 依次为
  GradientPercentage、IntervalCount、GradientAngle、Style；体在标量前
  停止或角度/百分比非有限时保留 `Unsupported` 并诊断
  `gradient-fill-unconverted`。
- LineFill/MarkerFill 的填充线/填充点槽为空、没有可写出的同维度层或
  标量非有限时整层 `Unsupported`（`line-pattern-unconverted` /
  `point-pattern-unconverted`）。
- 三类的轮廓槽与图片填充一致：投影为线层的轮廓紧随填充层写出。

### 写出层

QGIS 4.4.0-Auckland 实测（工程文件写出 + 手写 XML 读回 + 像素渲染）：

| 层 | 关键属性 | 结论 |
| --- | --- | --- |
| `GradientFill` | `type`（0 Linear、1 Radial、2 Conical）、`color_type`（0 双色、1 色带）、`color1`/`color2`、`stops`、`angle`、`reference_point1/2` | `stops` 每项 `位置;r,g,b,a;rgb;ccw`、以 `:` 分隔，只含首末之间的停靠点；省略 `,rgb:…` 后缀也能读回。`reference_point1` 是首色起点，坐标为包围盒 0..1 且 y 轴向下，`angle` 围绕中心顺时针旋转参考点。Radial 以 `reference_point1` 为圆心、到 `reference_point2` 的距离为半径 |
| `LinePatternFill` | `angle`、`distance`、`offset` | 图案线的宽度与颜色只来自内嵌子符号：层属性 `line_width` 写 0.2/1.6 而子符号 0.8/0.4 时仍按子符号绘出。`angle` 的实际约定：0 水平、45 为「/」、90 竖直、135 为「\」，即自水平逆时针，与文档字符串「自北顺时针」不符 |
| `PointPatternFill` | `distance_x/y`、`offset_x/y`、`angle` | `angle` 旋转整个图案；`clip_mode` 默认 `shape` |

子符号是层元素内、`data_defined_properties` 之后的完整
`<symbol name="@0@0" type="line|marker">`，与顶层符号同构（含
`data_defined_properties` 与各层）。

映射：Linear → `type=0`，起点 `(0,0.5)`、终点 `(1,0.5)`、`angle` 直通
（按 ArcObjects 通行理解：首色在左、自北顺时针；QGIS 的 y 轴向下、角度
顺时针，两者在该假设下同向）；Circular → `type=1`，圆心 `(0.5,0.5)`、
半径点 `(1,0.5)`；Rectangular/Buffered 没有对应，按径向近似并诊断
`gradient-type-partial`；未知样式写 Linear 并诊断 `unknown-style`。
`GradientPercentage` 不等于 1.0 时诊断 `gradient-percentage-unconverted`。
线填充 `distance = Separation`、`offset = Offset`、`angle = Angle`；点状
填充 `distance_x/y = XSeparation/YSeparation`、`offset_x/y = XOffset/
YOffset`、`angle = GridAngle`；`esriMFSRandom` 没有对应的随机放置，按网格
写出并诊断 `point-pattern-random-unconverted`。间距 ≤ 0 诊断
`line-pattern-distance-invalid` / `point-pattern-distance-invalid`。

### 样本结果

参考样本 `samples/测试底图.mxd` 的 `convert` 输出与改动前逐字节一致
（QGZ SHA-256 相同，诊断数 27 不变）。

### 验证

- `tests/output/qgis_pattern_fills.rs`（13 项 + 1 项 API 读回）：四类色带
  与未知色带、线/点填充的内嵌符号与轮廓、空槽与非有限标量经真实解析器
  → 投影 → `to_qgs`，断言停靠点位置、`type`/`color_type`/`stops`、角度、
  间距与偏移的磅 → 毫米换算、内嵌子符号的类型与层、诊断码。
- QGIS API 读回：渐变 `gradientType=Linear`、`colorRamp` 的首末色与中间
  停靠点、角度 0；线填充 `lineAngle=45`、`distance`、子符号线宽；点状
  填充 `distanceX/Y`、子符号尺寸。渲染：线性渐变左缘为首色、右缘为末色；
  45° 线填充沿「/」方向的着色像素占 97%（沿「\」方向 32%，为抗锯齿）；
  点状填充出现 625 个红色像素。
- `cargo fmt --check` 通过；全量 `cargo test` 1967 通过、0 失败；
  `--test output -- --ignored` 14 项 QGIS API 读回通过。
- 未在 ArcMap 10.1 / QGIS 界面目视验收。

### 未解决问题

1. 角度方向（GradientAngle、LineFill Angle、GridAngle）与 ArcMap 的
   Separation（线心间距还是线缘间距）、XSeparation/YSeparation（中心间距
   还是边缘间距）均按 ArcObjects 通行理解直通，10.1 绘制路径未定位。
2. 渐变样式 Rectangular/Buffered 只有径向近似；`GradientPercentage`、
   `IntervalCount` 无 QGIS 对应。Radial 的半径固定为包围盒水平半径，
   ArcMap Circular 的半径语义未取证。
3. `RandomColorRamp` 与 `esriMFSRandom` 不转换；色带中不可用的颜色槽使
   整个渐变降级（CMYK 自「CMYK 颜色（2026-12-26）」起可换算）。
4. 线/点填充的独立颜色槽（公开 `Color` 从内嵌符号取值）未映射；轮廓
   只写出简单线层。
5. 全部为合成流与 API 读回，参考样本与介质无实例。

## 制图线、标记线、箭头标记与点密度填充符号（2026-12-22）

### 字段证据与枚举

四类符号的标量按 DisplayCore.dll 10.1.0.3035 的 getter 对位搬运
（见 `docs/arcmap-10.1-display-tails.md`「制图线、刻线与标记线的属性」与
`docs/arcmap-10.1-display-symbols-round2.md`「点密度填充属性」「箭头标记的
标量属性」）。枚举以 10.1 esriDisplay.olb（SHA-256 `5f64ecc7…3660`）的
`LoadTypeLibEx` 结果为准：`esriLineCapStyle` 为 Butt/Round/Square =
0/1/2，`esriLineJoinStyle` 为 Mitre/Round/Bevel = 0/1/2，
`esriArrowMarkerStyle` 只有 `esriAMSPlain = 0`。setter 均原样存储、无范围
校验，越界值保留为 `None` 并诊断 `*-style-invalid`。

### 模型

- `SymbolLayer::CartographicLine(CartographicLineSymbol)`：颜色、`Width`、
  `Cap`/`Join`、`Offset`、`Flip`、`MiterLimit`、`LineStartOffset`、
  `DecorationOnTop`、`ITemplate`（`interval` 与 `(mark, gap)` 数组）、线
  装饰槽是否含元素。
- `SymbolLayer::MarkerLine(MarkerLineSymbol)`：递归投影的点符号、模板
  `Interval`、`Offset`、`Flip`、模板是否含空段/多元素、线装饰标志。
- `SymbolLayer::ArrowMarker(ArrowMarkerSymbol)`：颜色、`Length`、`Width`、
  派生 `size = max(Length, Width)`、`Style`、`Angle`、`XOffset`、
  `YOffset`。
- `SymbolLayer::DotDensityFill(DotDensityFillSymbol)`：标记数组、
  `DotCount` 数组、`DotSize`、`DotSpacing`、`FixedPlacement`、
  `UseMasking`、`ExcludeMask`、`BackgroundColor`、是否含轮廓。

### 投影

- 制图线：颜色不可用或宽度/偏移不是有限数时 `Unsupported`；体在模板槽
  处停止时已对位字段照常投影，尾段的 `MiterLimit` 等保持 `None`。
  模板图案非全零时诊断 `cartographic-line-template-unconverted`，不写
  `customdash`：`ITemplate::Interval` 如何缩放 mark/gap 在静态导出中没有
  消费方，未闭合。
- 标记线：间隔取模板 `Interval`（「Interval 即相邻标记间距」依据
  ArcObjects 属性约定）；模板槽为空、回引或未闭合时无法得到间隔，整层
  `Unsupported` + `marker-line-unconverted`。标记槽须为点维度。
- 哈希线：`IHashLineSymbol::HashSymbol` getter `0x6eb54500` 已把首槽
  定名为被刻线的线符号，但刻线模板与该线符号的几何关系未闭合，整层
  `Unsupported` + `hash-line-unconverted`，不猜测。
- 箭头标记：`Size` 按 getter `0x6eb3e230` 的派生规则取 `max(Length,
  Width)`；`Style` 非 0 时诊断。
- 点密度：标记数组逐个投影，空数组整层 `Unsupported`；轮廓线层紧随
  填充层。第一个颜色槽在 10.1 类型库中没有定名，不投影。

### 写出层

QGIS 4.4.0-Auckland 实测（`QgsSymbolLayerUtils::saveSymbol` 与像素渲染）：

- `SimpleLine`：`capstyle` 取 `flat`/`round`/`square`、`joinstyle` 取
  `miter`/`round`/`bevel`（`encodePenCapStyle`/`encodePenJoinStyle` 的全部
  合法值）；`MiterLimit`、`Flip`、`LineStartOffset`、`DecorationOnTop` 与
  线装饰没有对应属性，诊断 `cartographic-line-partial`。
- `MarkerLine`：属性为 `interval`、`interval_unit`、`offset`、
  `offset_unit`、`rotate`、`placements`，子符号是层内 `data_defined_
  properties` 之后的 `<symbol type="marker">`。`placements` 接受 `|` 分隔
  的名字或数值，本层只写 `Interval`；`rotate` 的 QGIS 默认为沿线旋转
  （`rotateSymbols()` 默认 `True`），照此写出并诊断
  `marker-line-rotation-unconfirmed`（源流没有对位的旋转字段）。
- 箭头：`SimpleMarker` 的 `arrow` 形状。像素实测该形状朝上，而
  ArcObjects 箭头标记在角度 0 时沿 x 轴向右，因此写出角度 = 源角度
  + 90°；`size` 是箭头长度，头部宽度固定为长度的一半，按源 `Length`
  写出，源 `Width` 与 `Style` 只诊断 `arrow-marker-partial`。
  `arrowhead` 在描边宽度为 0 时几乎不绘制，`filled_arrowhead` 朝左，均不选。
- 点密度：`PointPatternFill`，`distance_x/y` 取 `DotSpacing`，第一个点
  标记作为子符号。ArcMap 按渲染器字段值随机布点，QGIS 没有对应的填充
  层，这是固定网格的视觉近似，诊断 `dot-density-approximate`；其余标记、
  `DotCount`、`UseMasking`、`ExcludeMask`、`BackgroundColor` 诊断
  `dot-density-partial`。

### 样本结果

参考样本 `samples/测试底图.mxd` 与 10.1 介质模板都没有这五类符号的实例，
`convert` 输出不变。

### 验证

- `tests/output/qgis_line_symbols.rs`（15 项 + 1 项 API 读回）：合成流经
  真实解析器 → 投影 → `to_qgs`，断言 Cap/Join/宽度/偏移、模板诊断、未知
  模板处停止时已对位字段保留、标记线间隔与子符号、无模板时
  `Unsupported`、哈希线诊断、箭头形状/角度/尺寸/偏移、点密度网格与轮廓。
- QGIS API 读回：制图线 `RoundCap`/`MiterJoin`、线宽与实线；标记线
  `interval`、`rotateSymbols=True`、`placements=Interval`、子符号为
  `SimpleMarker`，沿线 9 个红色连续段；箭头 `Arrow` 形状、角度 90、最宽列
  在右侧（朝右）；点密度 `distanceX/Y` 与 14400 个红色像素。
- `cargo fmt --check` 通过；全量 `cargo test` 无失败；`--test output --
  --ignored` 15 项 QGIS API 读回通过。
- 未在 ArcMap 10.1 / QGIS 界面目视验收。

### 未解决问题

1. `ITemplate` 的 `Interval` 与 mark/gap 的单位、缩放关系未闭合：静态
   导出中没有 `GetPatternElement`（`0x6eb86fa0`）或 `Interval` getter
   （`0x6eba9f50`）的调用方，制图线的自定义虚线与标记线的模板落点都没
   有写出。
2. 标记线是否按线方向旋转标记、`Flip` 的绘制含义、`LineStartOffset` 与
   线装饰（`ILineDecoration` / `SimpleLineDecorationElement`）未映射。
3. 哈希线的刻线模板与被刻线符号的几何关系未闭合，整层未转换。
4. 箭头的 0° 方向（向右）依据 ArcObjects 通行理解，未由 10.1 绘制路径
   确认；`Width` 比例与 `Style` 丢失。
5. 点密度只是固定网格近似：按字段值随机布点、多个点标记、`DotCount`、
   掩膜与背景色均未映射。
6. 全部为合成流与 API 读回，参考样本与介质无实例。

## 线装饰（2026-12-26）

本节闭合上一节「线装饰未映射」的缺口。10.1 DisplayCore
`SimpleLineDecorationElement` 的 Draw 指令对位见
[绘制与翻转取证](arcmap-10.1-display-symbols-round2.md#简单线装饰元素的绘制与翻转2026-12-26)。

### 模型与投影

- 新增 `LineDecorationElement`，保留装饰标记符号、原始位置数组、
  `PositionAsRatio`、`Rotate`、`FlipFirst`、`FlipAll`。制图线与标记线的
  `line_decoration` 从布尔占位改为元素列表。
- `MarkerLineSymbol` 增加 `placements`、`offset_along_line` 与
  `rotate_along_line`；主标记线仍使用 `Interval`，线装饰按位置投影为独立
  `MarkerLine` 层。
- 比例位置精确映射：0 → `FirstVertex`，0.5 → `CentralPoint`，1 →
  `LastVertex`。同一装饰元素内翻转结果相同的已知位置合并为一个放置位掩码。
  其余 0..1 比例写为独立 `FirstVertex` 层，通过数据定义
  `offsetAlongLine = length($geometry) * ratio`、单位 `MapUnit` 按当前要素
  长度计算位置。
- 绝对位置按 `FirstVertex + offset_along_line` 逐项写成独立层，避免
  `Interval` 在线的末端多放标记。ArcObjects 符号位置按磅处理并折算为
  QGIS 毫米，输出 `line-decoration-distance-unit-assumed`。
- 不在 0..1 内的比例、负的绝对位置与非有限位置跳过，并输出
  `line-decoration-position-unconverted`。
- `Rotate` 写入 `MarkerLine.rotate`。10.1 的翻转指令在数值位置为 0 时
  应用 `FlipFirst`，随后 `FlipAll` 可再次翻转；转换按该异或规则把 180°
  加到装饰标记自身的角度。
- `DecorationOnTop=false` 时把装饰层写在 `SimpleLine` 之前，否则写在主线
  之后。标记线自身的装饰层紧随主标记线。

### 写出与验证

- QGIS `MarkerLine` 的 `placements` 写 `|` 分隔名；静态 `offset_along_line`
  按磅换毫米，比例表达式使用 `MapUnit` 与层内 `data_defined_properties`。
  主层无旋转字段时仍输出 `marker-line-rotation-unconfirmed`，线装饰有明确
  `Rotate` 字段时不输出该诊断。
- 新增 `tests/output/qgis_line_decorations.rs` 8 项普通测试，覆盖比例合并
  放置、绝对位置、翻转异或、零值而非首数组项触发 FlipFirst、无效位置与
  两类宿主；QGIS 4.4 API 读回确认 `0/0.25/0.5/1` 四个比例点的渲染中心、
  绝对偏移 `0/12.7 mm`、`rotate` 与 FlipFirst 箭头角度 270°。
- `cargo fmt --check` 通过；全量 `cargo test` 为 1,990 passed、64 ignored，
  `cargo test --test output -- --ignored` 的 16 项 QGIS API 读回全部通过。

### 未解决问题

1. 比例数据定义表达式只在单段直线要素上做像素验证，多段线或曲线的
   逐段语义尚未验证。
2. 绝对位置按符号磅换算仍属单位假设，未由 10.1 显示变换运行取证确认。
3. 非 `SimpleLineDecorationElement` 的线装饰实现类仍为读取器停止点；
   线装饰回引也无法在当前投影阶段恢复。
4. 仅完成合成流与 QGIS API/像素读回，未在 ArcMap 10.1 或 QGIS 界面目视
   验收。

## 刻线模板（2026-12-26）

本节闭合 TODO「转换制图线刻线模板」。10.1 DisplayCore `ITemplate` 的绘制
路径、Interval 单位与元素循环对位见
[刻线模板的绘制路径](arcmap-10.1-display-symbols-round2.md#刻线模板的绘制路径interval-的单位与元素循环2026-12-26)。

### 原生依据

- DisplayCore.dll 10.1.0.3035 的设备空间重算 `0x6eb877b0` 把每个图案元素的
  mark、gap 乘 `DPI / 72`（常量 `0x6ec18c10` = 72.0），所以流中 `Interval`
  以磅计，mark/gap 是 `Interval` 的倍数。
- 逐段推进 `0x6eb874e0` 沿几何按「`Interval × mark` 实段、`Interval × gap`
  空段」前进，图案元素按索引顺序全部循环使用（索引到计数时归零），余量
  跨几何段延续；并非只取第一个元素。
- `Interval` 为 0 时推进直接返回、不画实段；`put_Interval` `0x6eb86f50`
  拒绝 0 但接受负值与 NaN，负值使位置回退并终止。
- 旧草稿引用的 `Draw 0x6eb839e0 → 0x6eb83b10 → 0x6eb83db0` 是
  `SimpleLineDecorationElement::Draw`，不是模板路径；符号层对 QueryNextLine
  的调用为虚调用，未定位。
- `0x6ec1114c` 的 8 槽虚表经 GetClassID `0x6eb87aa0` 返回 Template CLSID
  确认为 IPersistStream，Load `0x6eb87ad0` / Save `0x6eb87bb0` 读写版本、
  Interval、计数与逐元素 16 字节。

### 模型与投影

- `LineTemplate::segment_lengths` 按绘制顺序展开为
  `[Interval × mark, Interval × gap, …]`（磅），与 QGIS `customdash` 以实段
  开头、实段/空段交替的数组一一对应。`unconverted_reason` 给出无法逐段表达
  的原因：`Interval` 非正或非有限、没有图案元素、任一 mark/gap 非正或非有限。
- `project_cartographic_line` 在上述情形输出
  `cartographic-line-template-unconverted`；模板槽为回引或新对象类未闭合
  （读取器停止）时同样诊断；可转换的模板不诊断。
- **多图案元素按证据写出。** 任务清单曾把「多图案元素」列为无法表达，但
  原生推进按序循环所有元素，PyQGIS 4.4.1 也实测偶数长度的多元素数组正确
  重复，所以每个元素都写入 `customdash`，不输出诊断。
- 零 mark/gap 在原生被跳过继续推进，转换层按「非正即不可转换」保守处理
  并诊断，没有把零项折叠后写出。

### 写出

- `SimpleLine` 属性：`customdash="10;4;6;3"`（每个元素依次
  `Interval × mark;Interval × gap`，最多 6 位小数）、
  `customdash_unit="Point"`、`use_custom_dash="1"`；`line_style` 仍为 `solid`。
- 无法转换的模板保留 `customdash="5;2"`、`customdash_unit="MM"`、
  `use_custom_dash="0"`（实线默认属性），由投影层诊断。
- PyQGIS 4.4.1（Auckland）实测：`encodeUnit(RenderPoints)` 为 `Point`；缺少
  `use_custom_dash` 或为 0 时渲染为实线，开关必需；奇数长度数组不会自动补
  空段；零项被忽略；圆头线帽使实段两端各延长约半个线宽。

### 验证

- `src/output/qgis_symbols/lines.rs` 4 项单元测试：多元素展开、小数位数、
  不可转换模板保持默认属性、可转换模板无原因。
- `tests/output/qgis_template_dash.rs` 5 项普通测试：两元素与三元素模板写出、
  `Interval` 为 0/负/NaN、无元素与零/负/非有限 mark/gap、模板槽回引与停止
  （停止用例断言游标回退到槽起点）。
- QGIS 4.4 API 读回 `qgis_template_dash`：`customDashVector()==[10,4,6,3]`、
  单位 `RenderPoints`、`useCustomDashPattern()` 为真；480 px 渲染 14 个完整
  周期按实/空/实/空循环；`Interval=0` 层保持实线 438 px。
- `tests/output/qgis_line_symbols.rs` 的制图线用例改为断言
  `customdash="10;10"`、`Point`、开关 1；其 QGIS API 读回通过。
- `cargo fmt --check` 通过；全量 `cargo test` 为 1,999 passed、0 failed、
  66 ignored；两项 QGIS API 读回各 1 passed。

### 未解决问题

1. `Interval ≤ 0` 时符号层是否回退为实线未知，转换层保持实线并诊断。
2. 显示变换接口 vtbl+0x74/+0x6c 的两个 double 与 `FUN_6eb49d00` 的第 5
   参数用途未定名。
3. 仓库样本与 10.1 介质模板没有刻线模板实例；只有合成流与 QGIS API/像素
   读回，未在 ArcMap 10.1 / QGIS 界面目视验证。

## 标注文字背景与引线（2026-12-26）

本节闭合「标注类投影未处理 `ITextSymbol::Background`」的缺口。字段语义、
10.1 esriDisplay.olb 枚举值与 QGIS 4.4 序列化实测见
[G 轮研究记录](arcmap-10.1-display-slots-round3.md#字段语义复核枚举取证与-qgis-44-序列化实测2026-12-26)。

### 模型与投影

- `src/model/labels.rs` 新增 `LabelBackground`（形状、填充色、四边边距、
  轮廓色/宽、标记符号、原始样式值）与 `LabelCallout`（来源类、整只线
  符号、原始样式值、Gap）；`LabelClass` 增加 `background` / `callout`。
  `LabelBackgroundShape` 为矩形、圆角矩形、椭圆、标记四类。
- 新增 `src/mapping/style_projection/label_background.rs`，在
  `project_label_class` 的 TextSymbol 分支把 `TextSymbolBody10_1.background`
  投影为上述模型：
  - BalloonCallout：`style` 按 10.1 `esriBalloonCalloutStyle` 映射
    0/1/2 → 矩形/圆角矩形/椭圆；`margins` 按 getter 对位取
    [Left, Top, Right, Bottom]；填充符号槽取单层主色（渐变取首色）与
    简单线轮廓；`rounded_rate` 实为 `ICallout::LeaderTolerance`，不使用。
  - LineCallout：`symbols[0]` Border → 背景，`symbols[2]` LeaderLine →
    引线；`style` 与 `double_1`（Gap）保留在模型中。
  - SimpleLineCallout：`line_symbol` → 引线，没有背景。
  - MarkerTextBackground：`symbol` → 标记背景（QGIS
    `ShapeMarkerSymbol=5`）。
  - 槽为空或 TextSymbol 体在背景槽前停止时保持 `None` 且不诊断；回引、
    嵌套停止、样式值不在枚举内或符号不可投影时输出
    `label-background-partial` / `label-callout-partial` 并保留 `None`。

### QGIS 写出

- `src/output/qgis_labels/background.rs` 新增 `background_element` 与
  `callout_element`，`class_settings` 的元素顺序为
  `{buffer}{background}{placement}{rendering}{callout}`；有引线时
  `<settings>` 同时写 `calloutType="simple"`，否则 QGIS 读回为禁用。
- `<background>` 按 QGIS 4.4 实测属性写出：`shapeDraw="1"`、
  `shapeType`（0/2/5）、`shapeSizeType="0"`、`shapeSizeUnit="Point"`、
  `shapeSizeX/Y`、`shapeFillColor`、`shapeBorderColor`、
  `shapeBorderWidth`、`shapeBorderWidthUnit="Point"`、`shapeJoinStyle`
  （矩形 0=MiterJoin、圆角矩形 128=RoundJoin）。
  ArcMap 四边边距折算为 QGIS 水平/垂直缓冲：X=(左+右)/2、
  Y=(上+下)/2；左右或上下不等时诊断 `label-background-approximate`，
  任一边缺失、非有限或为负时不写尺寸并诊断 `label-background-partial`。
  圆角矩形按矩形加圆角连接近似，诊断 `label-background-approximate`。
  标记背景内嵌 `<symbol name="markerSymbol" type="marker">`，含图片
  （需要侧车文件）时不写背景。
- `<callout type="simple">` 写 `<Option type="Map">`，含
  `enabled`（QString "1"）与 `lineSymbol`（QString，值为转义的完整
  `<symbol type="line">` XML）；引线颜色/线宽/线型沿用图层线符号写出
  约定（线宽磅→毫米、`line_width_unit=MM`）。省略 `minLength`，
  QGIS 读回为 0 MM。引线符号非线维度或含图片时不写并诊断
  `label-callout-partial`；LineCallout 样式值无 QGIS 对应，只诊断。
- 诊断码 `label-background-partial`、`label-background-approximate`、
  `label-callout-partial` 已登记到 `src/output/qgis/frames.rs` 的
  `SUBMODULE_DIAGNOSTIC_CODES`；`labeling-partial` 文案补入「文字背景与
  引线」。

### 测试与结果

- `tests/output/qgis_label_background.rs` 新增 5 项普通测试与 1 项 QGIS API
  读回测试。合成流覆盖 Balloon 三种样式、LineCallout（边框背景 + 引线，
  含空 Border）、SimpleLineCallout、MarkerTextBackground 与填充槽停止
  情形；QGIS 读回在一个 Python 进程内校验 6 个工程的形状、尺寸、单位、
  填充/轮廓颜色、`MiterJoin`/`RoundJoin`、引线颜色/线宽与标记层颜色和
  尺寸。
- `src/mapping/style_projection/label_background.rs` 内 8 项单测、
  `src/output/qgis_labels/background.rs` 内 7 项单测覆盖投影分支、
  边距折算、连接样式、非法边距、标记符号、引线启用与不可投影情形。
- `cargo fmt --check` 通过；全量 `cargo test` 为 2,010 passed、
  0 failed、66 ignored（lib 707、bin 7、cli 7、display 266、layers 237、
  maps 180、output 226、research 306、stream 74）。
  `cargo test --test output qgis_label_background -- --ignored
  --nocapture --test-threads=1` 为 1 passed、0 failed，PyQGIS
  4.4.1-Auckland 读回 6 个用例全部通过。
- 参考样本 `samples/测试底图.mxd` 中四类 callout 为 0 实例；合成流 +
  QGIS API 读回通过，未在 ArcMap 10.1 / QGIS 界面目视验证。

### 未解决问题

1. 边距按 ArcObjects 属性惯例假定为磅，未经 10.1 运行取证；`Gap` 与
   `LeaderTolerance` 的物理单位同样未确认。
2. 圆角矩形只能按矩形加圆角连接近似；四边边距折算为水平/垂直均值，
   左右或上下不等时有损失，均输出近似诊断。
3. QGIS 没有 `esriLineCalloutStyle` 的 Base/Midpoint/ThreePoint/
   FourPoint/Underline/Custom/Circular 形态，也没有 AccentBar、
   AnchorPoint、AutoSnap、ScaleToFit 对应；样式值只保留在模型中。
4. 仅完成合成流与 QGIS API 读回，未在 ArcMap 10.1 或 QGIS 界面目视
   验收。

## CMYK 颜色（2026-12-26）

### 原生依据

DisplayCore.dll / DisplayLib.dll 10.1.0.3035（版本与哈希见
`docs/arcmap-10.1-display-tails.md`「CmykColor 字节序与 RGB 换算
（2026-12-26）」）。CmykColor 版本 ≥3 的 4 字节按 C、M、Y、K 排列：
Load `0x6eb34850` 把 4 字节读到完整对象 +0x28，QI `0x6eb343c0` 对
ICmykColor 返回 +0x1c，四个 getter `0x6eb34620`/`0x6eb34670`/
`0x6eb346c0`/`0x6eb34710` 依次读接口 +0xc..+0xf，`put_CMYK`
`0x6eb34590` 把 long 的 bit31..24 → +0x28 … bit7..0 → +0x2b。
换算 `CmykToRgb` `0x6ed7a100`：灰阶（C=M=Y=0）
`gray = 0xff − trunc(K/100·255 + 0.5)`，不 clamp、按 u32 回绕；否则每通道
`clamp(trunc((1 − (X+K)/100)·255 ± 0.5))`。朴素减色相加，无 ICC、无黑版
补偿；分量按 0–100 百分比，与类型库帮助串「0-255」不一致，以实现为准。
全部为静态证据。

### 模型与投影

`CmykColorBody10_1::cmyk_components()` 返回 `[C, M, Y, K]`（版本 ≤2 为
`None`）。`mapping/style_projection/color.rs` 的 `cmyk_to_rgb` 复现原生
公式；`project_color_body` 对版本 ≥3 直接换算，版本 ≤2 以共享 Color 核心
收尾、沿用 packed/CIELAB 路径。`project_color_body`、
`project_packed_or_lab`、`lab_to_srgb` 从 `style_projection.rs` 迁入子模块
（re-export 保持 `mxd2qgz::style_projection::lab_to_srgb` 路径不变；
`style_projection.rs` 887 → 800 行）。色带颜色槽 `ramp_color` 经
`project_color`，含 CMYK 的色带不再整体降级。

### 验证

- `tests/display/display_color.rs` 新增分量字节序测试（v3/v4 →
  `[0,1,2,3]`，v0–v2 → `None`）。
- `tests/output/style_projection_color.rs` 9 项：纯色、减色相加与 clamp、
  灰阶特例与回绕、v3 默认不透明、v4 补码透明度、v≤2 packed/CIELAB 核心、
  残缺体诊断、端到端流字节。
- 参考样本无 CmykColor 实例；未在 ArcMap 10.1 / QGIS 界面目视验证。

### 未解决问题

1. 字节序与换算只有静态证据，没有样本字节或运行取证佐证。
2. 版本 ≤2 的原生显示为 `CmykToRgb(RgbToCmyk(wire))`，与直接投影流内
   packed/CIELAB 有 ±1–2 量化差（灰 R=128 → ArcMap 127）；未模拟往返。
3. `IColor.RGB` bit25（UseWindowsDithering 相关）未投影。

## 布局装饰项补齐（2026-12-26）

### 原生依据

Map.dll 10.1.0.3035：MapTitle 构造函数 `0x79442410` 把默认标题资源
`0x1549` 装到 +0x3c，Load 跳板 `0x794427b0` 以 IPS 子对象 +0xdc 调
`0x794426f0 → 0x794413d0` 把共同前缀 String 读到同一偏移，QueryBounds
`0x794425c0` 按该字符串算宽；即共同前缀名称字段就是标题文本，体无字体与
颜色字段。ScaleText：esriCarto.olb 10.1 的 `esriScaleTextStyleEnum`
Absolute=0/Relative=1/Custom=2。ScaleLine/SteppedScaleLine 实现 IScaleBar，
基类段与四个填充比例尺子类同构。证据与未解决问题见
`docs/mxd-layout-surrounds-20261226.md`。

### 模型与投影

`model::ScaleBarStyle { Bar, Numeric, LineTicksMiddle }` + `qgis_style()`
（QGIS 4.4 实测字符串 `Single Box`/`Numeric`/`Line Ticks Middle`），
`ScaleBarItem.style` 新增字段，填充比例尺标 `Bar`。
`mapping/layout_surrounds.rs`：`project_map_title` → `TextItem`（文本取
共同前缀名称，无字体/颜色）；`project_scale_text` 仅 Absolute →
`Numeric`（Divisions/Units/UnitLabel/Division 为 `None`），其余样式只诊断；
`project_scale_line` → `LineTicksMiddle`（`base_shorts` 首项 Divisions、
`base_int_a` Units、`base_string` UnitLabel；Units 不在 10.1 `esriUnits`
枚举内时诊断）。`layout_projection.rs` 的 `group()` 携带
`frame_key_to_map_key` 递归并遍历 `SurroundFrame`；`esri_units_name` 迁出
到新模块（1002 → 981 行）。

### 写出

`output/qgis_layout_surrounds.rs`：`write_scalebar` 写 `style` 属性，
Numeric 自闭合、不写单位与分划；`qgis_layout.rs` 977 → 841 行，五个助手
改 `pub(super)`。

### 验证

- `tests/output/qgis_layout_scale_title.rs` 3 项合成流 + 1 项 `#[ignore]`
  QGIS API 读回（`tests/fixtures/qgis/verify_layout_scale_title.py`）：
  `QgsLayoutItemScaleBar type="65646"` 的 `style`、`mapUuid`、
  `unitLabelString`、`segmentSizeMode`、`numUnitsPerSegment` 读回。
- `tests/output/qgis_layout_surrounds.rs` 助手改 `pub(crate)`。
- 参考样本无 MapTitle/ScaleText/ScaleLine 实例；未在 ArcMap 10.1 / QGIS
  界面目视验收。`tests/output` 目录直接子项数已到 25 的上限。

### 未解决问题

1. ScaleText Relative/Custom 的 Format 占位符与单位字段组合语义未闭合。
2. ScaleLine 的 DivisionsBeforeZero、Subdivisions、刻度符号、BarHeight 与
   Stepped 区分未映射。
3. MapTitle 渲染字体来源未取证；组元素几何槽/变换与 `Indirect` 子元素
   未接入。
4. 四个填充比例尺子类的交替方式未逐一取证，统一写 `Single Box`。

## 栅格分级/唯一值/离散颜色渲染器（2026-12-26）

### 原生依据

RasterRenderer.dll / RasterDB.dll 10.1（取证见
`docs/mxd-10.1-raster-renderer.md`「2026-12-26 实现记录」）。分级：
`get_ClassCount`（`0x7c970ef0`）= `breaks.size() − 1`，`get_Break(i)`
（`0x7c971050`）= `breaks[i]`，`get_Symbol(i)`/`get_Label(i)` 取
`ILegendGroup[0].Class(i)`。唯一值：`AddValue(heading, class, value)`
（`0x7c99ec60`）以 `(heading << 16) | class` 为键，符号与标签取
`ILegendGroup[heading].Class(class)`；旧体（v1/v2）波段字段在
`strings[0]`，现代体（v3/v4）在 `strings[1]`。离散颜色：梯度路径
`0x7c968500` 按字节写 `[B,G,R,FF]`（即 `0xFFRRGGBB`），
`IRasterColormap::RemappedColors`（RasterDB.dll `0x7c09bb80`）按
`A<<24|B<<16|G<<8|R` 打包（即 `0xAABBGGRR`），`0x7c9676a0` 原样复制
`count×4` 字节；流内没有来源标记。

### 模型与投影

`RasterRenderer::Classify { band, breaks, entries }`、`UniqueValue { band,
entries }`、`DiscreteColor { colors }`。`mapping/raster_style_projection.rs`
只搬运已确认字段：断点非法、图例类空/回引或颜色不可用时整体不投影并诊断
`raster-classify-partial`；唯一值逐类跳过并诊断
`raster-unique-value-partial`；离散颜色数组为空（原生运行期生成）诊断
`raster-discrete-partial`，非空按 `0xAARRGGBB` 拆成 RGB 与 alpha。分级与
唯一值只持久化波段名，`resolve_band` 按图层 `BandByName` 名称定位，失败
回退第 1 波段并诊断 `raster-band-field-unresolved`。波段名/索引提取从
`mapping/raster.rs`（964 行）拆到新模块 `mapping/raster_bands.rs`。
`layers/raster_unique_value.rs` 在类别值前窥视 VARTYPE，只接受数值类型。

### 写出

`output/qgis_raster.rs`：分级 → `singlebandpseudocolor`。PyQGIS
4.4.1-Auckland 实测 `DISCRETE` 与 `INTERPOLATED` 都写
`classificationMode="1"`，离散语义靠 `colorRampType="DISCRETE"` 表达；
每个 `<item>` 的 `value` 取下一个断点（上界含）并始终诊断
`raster-classify-boundary-approximate`。唯一值与离散颜色 → `paletted`
（精确离散值，不插值）；离散颜色每次写出都诊断
`raster-discrete-index-approximate`，注明红蓝互换风险。`output/qgis/layers.rs`
把栅格绘制说明按已登记码或 `drawing-incomplete` 转成诊断。

### 验证

- `tests/output/qgis_raster_classify.rs`（新）覆盖分级/唯一值投影正反例、
  XML 结构、重复值、非法断点与 NaN、诊断码；`tests/output/qgis_raster.rs`
  扩展离散颜色；`tests/layers/raster_renderer/part02.rs` 覆盖 VARTYPE 窥视。
- QGIS API 读回：分级 `singlebandpseudocolor` band 2、`shade(-1/0/10)` 第一类、
  `10.0001/20` 第二类、`25` 不着色；唯一值 `paletted` band 2 三条；离散
  颜色 `paletted` band 1 两条含 alpha。
- 本地 SDK Portland 工程分级体辅助验证（6 断点、5 图例类，ClassField
  `<VALUE>` 回退第 1 波段并诊断）。
- 参考工程与 66 个 10.1、68 个 10.8 介质 `/Maps` 流中三类均为 0 实例；
  未在 ArcMap 10.1 / QGIS 界面目视验收。

### 未解决问题

1. 分级区间开闭与 Draw 路径未取证；QGIS 按上界（含）近似。
2. 离散颜色的 Draw 索引、越界与背景色未取证；两条来源的字节序在流内
   无法区分，`RemappedColors` 来源会红蓝互换。
3. 离散颜色的透明度、亮度、对比度未映射。
4. 唯一值旧体的 `RasterUniqueValueColors` 与采样统计未投影；现代体无实档。
5. Portland 样本的 MXD 版本未核对。

### 栅格波段名称与索引匹配缺口

`src/mapping/raster_bands.rs` 的 `band_lookups` 只接收同一条非空
`RasterLayerName10_1` 同时提供的名称和单个非负索引（`[index]`，`index >= 0`）。
名称取 `RasterBandName` 的 `band_lookup_name()` 或回引缓存中的波段名；若
`RasterBandCollectionName` 直接包装单个 `RasterBandName` 且索引数组
为 `[0]`，则按原生 `Open` 路径的唯一 `Item(0)` 取内含波段名。索引优先
取 v5–v8 非零选择子后的单个索引，否则取波段集合或回引缓存中的单元素
数组。多索引集合（`len != 1`）不再取首项，避免把集合首项误绑到单一
波段名。回引缓存注册（`read_name_slot` + `mark_band_collection_source`）
同样支持 `RasterBandCollectionName` 包装 `RasterBandName` 的情形，并仅在
索引数组为 `[0]` 时透传父 `band_name`，使内联 `NewObject` 与 `BackReference`
两种路径一致。

`src/mapping/raster_style_projection.rs` 的 `resolve_band` 用分级的
`ClassField` 或唯一值的 `Field` 与这些名称逐字匹配，取首个命中的零基索引。
没有匹配项时返回 `0`，写出为 QGIS 第 1 波段，并报告
`raster-band-field-unresolved`。多波段图层可能因此使用错误的波段着色。

ArcMap 10.1 原生语义复核（10.1.0.3035）：

- `RasterCoreLib.dll`（SHA-256 `6d89601832b78817…`）：
  `RasterBandCollection::get_BandIndex`（`0x7bf13240`）按 `0..count`
  顺序调用波段虚表 `+0x50`（`get_Bandname`），以内联逐 UTF-16 码元循环
  （`0x7bf13293..0x7bf132be`，**区分大小写**）比较，返回首个匹配的零基
  索引；未命中返回 `-1` 与 `E_FAIL`（`0x80004005`），无隐式回退。
  `get_BandByName`（`0x7bf13310`）直接转调 `get_BandIndex`（虚表 `+0x1c`）。
- `RasterRenderer.dll`（SHA-256 `cc56825cdf91d4b5…`）：
  `RasterClassifyRenderer::put_ClassField`（`0x7c970ce0`）先用
  `MSVCR90.dll!_wcsicmp`（`0x7c9b02e8`，不区分大小写）比较字符串资源
  `0x24dc`（`"<VALUE>"`）；其余情况以及
  `RasterUniqueValueRenderer::put_Field`（`0x7c99e510`）经 `0x7c98e6b0` →
  `0x7c98ffb0` 调用属性表 `IFields::FindField`（`+0x14`）。即在渲染器
  自身接口上，`ClassField`/`Field` 指向栅格属性表字段（或 `<VALUE>`），
  并不直接调用 `BandByName`。
- `RasterLayer.dll` `FUN_7c73b380`：v5–v8 的 `legacy` 选择子非零时调用
  `IRasterBandCollection::Item(index)`（`+0x28`）；v9+ 的 `suffix` 读取后
  立即清空为 `L""`，不是波段名来源。

静态不可闭合边界：单个 `RasterBandName`（无 v5–v8 `legacy`）通常只提供
名称，`RasterBandCollectionName` 包装多波段数据集时只提供索引数组，回引
缓存也分别保存这两类信息。在没有打开目标数据源的情况下，无法把每个名称
可靠映射到实际波段序号（尤其是多索引集合、组合多个来源或属性表字段名
场景）；仅凭名称条目的顺序或数组首项无法确定对应关系。

## 旧版 CmykColor 投影模拟原生往返（2026-12-26）

### 原生依据

DisplayLib.dll 10.1.0.3035 `RgbToCmyk` `0x6ed79de0`：`DAT_6edb6558` =
100/255（objdump 读出 `0x3fd9191919191919`），`DAT_6edb93c0` = 0.5，
`addsd` 后 `cvttsd2si` 向零截断，即四舍五入；灰阶（R=G=B）时
K = 100 − round(R·100/255)、C=M=Y=0，非灰时 C/M/Y =
100 − round(分量·100/255)、K=0。第二参数 `bool` 在函数体内未被引用
（只访问 `0x8(%ebp)`），已恢复调用点恒传 `true`，对结果无影响。
DisplayCore `put_RGB` `0x6eb34510` 以 `RgbToCmyk(rgb, true)` 存 +0x28，
旧版 CmykColor 显示为 `CmykToRgb(RgbToCmyk(wire))`。证据见
`docs/arcmap-10.1-display-tails.md`「旧版（版本 ≤2）核心分支」。

### 实现

`src/mapping/style_projection/color.rs` 新增 `rgb_to_cmyk(r,g,b)` 与
`legacy_cmyk_roundtrip`；`project_color_body` 的 CmykColor 版本 ≤2 分支
先按共享核心的 packed/CIELAB 得到 RGB，再模拟 `RgbToCmyk → CmykToRgb`
往返。版本 ≥3 的流内 CMYK 分量路径与 `cmyk_to_rgb` 直接调用不变。

### 验证

`tests/output/style_projection_color.rs`：灰阶 0/1/127/128/254/255（128 →
127）、纯色、混合色、v3/v4 与直接调用旁路，共 13 项通过。差值按 ±2 上限
断言（取样实测最大 1）。参考样本无 CmykColor 实例；未在 ArcMap 10.1 /
QGIS 目视验证。

## 哈希线（2026-12-26）

本节闭合前文「哈希线的刻线模板与被刻线符号的几何关系未闭合」。10.1
DisplayCore 的 PrepareDC、Draw、刻线与偏移函数以及 ITemplate 推进指令的
对位见[哈希线的刻线几何](arcmap-10.1-display-symbols-round2.md#哈希线的刻线几何2026-12-26)。

### 模型与投影

- 新增 `SymbolLayer::HashLine(HashLineSymbol)` 与 `HashLineStroke`：刻线
  描边（颜色、线宽、Cap/Join）、`length`（`Width`）、`angle`、`interval`、
  `offset`、`offset_along_line`（首刻线到线起点的距离）、
  `template_pattern`、`miter_limit`、`line_start_offset` 与 `line_decoration`。
- `project_hash_line` 的刻线外观取 HashSymbol 槽的 `SimpleLine`/
  `CartographicLine` 层（颜色、线宽、Cap/Join）；虚线模板、线型、装饰或
  非线层只诊断 `hash-line-stroke-partial`，刻线按实线写出。
- 模板按 QueryNextLine `0x6eb874e0` 对位：实段长 `mark × Interval`，刻线
  取实段中点，相邻间距 `(mark + gap) × Interval`，首刻线
  `mark × Interval / 2`；全零元素终止，mark 为 0 的元素不产生刻线。
- QGIS `MarkerLine` 只能按固定间隔放置：多元素模板在一个周期内不等距时
  按平均间距近似并诊断 `hash-line-pattern-unconverted`。
- 整层 `Unsupported` + `hash-line-unconverted`：模板槽为空、回引或未闭合
  （无法得到间距）、Interval 非正、模板没有实段、角度/长度/偏移不是有限
  数、`Width` 非正、HashSymbol 不可投影或没有可投影的线层。
  Flip、`MiterLimit≠10`、`LineStartOffset≠0` 与体停止点只诊断
  `hash-line-partial`。
- 线装饰与制图线、标记线共用 `project_line_decorations`，装饰层紧随主层
  （Draw `0x6eb54fc5` 在全部刻线之后才画线装饰）。

### 写出与验证

- QGIS 4.4.0-Auckland 实测属性（`QgsMarkerLineSymbolLayer` +
  `QgsSimpleMarkerSymbolLayerBase.Shape.Line` 写出 XML）：`MarkerLine` 的
  `interval`/`offset`/`offset_along_line`（单位 MM）、`rotate=1`、
  `placements=Interval`；子标记 `SimpleMarker name="line"`，`size` 为
  中心线长度，`outline_color`/`outline_width` 为刻线颜色与线宽，
  `cap_style`/`joinstyle` 取 HashSymbol 的 Cap/Join（简单线取 flat/bevel）。
- 角度：像素实测 `rotate=1` 时刻线方向 = 切线角 + 90° − 子标记角度，
  ArcMap 刻线方向 = 切线角 + `Angle`（Draw `0x6eb54e53`），故子标记角度
  = (90 − `Angle`) mod 180，默认 `Angle`=90 对应子标记角度 0。
- 偏移：ArcMap 正 `Offset` 沿切线逆时针 90°，即线的左侧
  （`0x6eb55327`）；QGIS 正偏移在右侧（像素实测），写出取负。
- 沿线位置：像素实测 QGIS 标记位于 `offsetAlongLine + k × interval`
  （起点之前的位置不绘制，也不取模），故 `offset_along_line` 直接写首刻线
  到线起点的距离。上一轮探针曾记为「首标记 = offset + interval」，经复核
  是扫描窗口（x ≥ 60 px）漏掉线起点（x = 40 px）附近的刻线造成的误判，
  改为 x ≥ 41 px 扫描后已纠正。
- 新增 `tests/output/qgis_hash_line.rs` 10 项普通测试 + 1 项 QGIS API 读回：
  合成流经真实解析器 → 投影 → `to_qgs`，覆盖默认角度/长度/间隔/偏移、
  Cap/Join、多层描边、不等距模板诊断、模板缺失/回引/未知类、HashSymbol
  不支持与体停止。读回确认三层（45° 刻线 + 线装饰、垂直刻线 + 左侧偏移、
  平均间距模板）的层类型、子标记形状/角度/尺寸/颜色/线宽/端点样式、
  `interval`/`offset`/`offsetAlongLine` 与渲染像素（首刻线距线起点
  12.5 px ≈ 10 磅、间距 27 px ≈ 20 磅、偏移在线北侧 4 px ≈ 3 磅）。
- `cargo fmt --check` 通过；全量 `cargo test` 2,063 passed、0 failed、
  70 ignored；`cargo test --test output qgis_hash_line -- --ignored` 1 项
  QGIS API 读回通过。

### 未解决问题

1. Flip、MiterLimit、LineStartOffset 没有 QGIS 对应，只诊断。
2. 多元素模板不等距时刻线按平均间距近似。
3. 刻线符号的虚线模板、线型、装饰或非线层没有对应，按实线写出；简单线
   刻线的端点样式未取证，取 flat。
4. Interval 与 mark/gap 的单位按磅处理，`0x6eb877b0` 的磅→设备换算数据流
   未追完。
5. 参考样本 `samples/测试底图.mxd` 不含 HashLineSymbol 实例：合成流 +
   QGIS API 读回通过，未在 ArcMap 10.1 / QGIS 界面目视验证。

## 组元素回引与几何槽（2026-12-26）

本节闭合「把组元素的几何槽与变换接入布局投影，并遍历
`GroupChild10_1::Indirect` 子元素」。原生证据（GraphicElements.dll
10.1 的 `GroupElement::Load/Draw` 与几何缓存重建函数）见
[组元素的几何槽与回引子元素](mxd-layout-surrounds-20261226.md#八组元素的几何槽与回引子元素)。

### 模型与投影

- 组本身仍不进入模型：`Draw` 对每个子元素用同一个 display 调
  `IElement::Draw`，不施加组变换；版本 ≥3 的 IGeometry 槽只是子元素
  几何合并出的缓存。因此不引入组变换，子元素继续按自身几何投影。
- 组遍历迁入 `src/mapping/layout_groups.rs`：`project_groups` 递归
  遍历，`Indirect` 子元素由静默跳过改为说明。投影前由
  `projected_element_keys` 收集本布局逐个投影过的元素键（根级各列表与
  组内递归，含投影失败但已说明的元素）；回引目标在集合内或为空槽时
  静默（与原元素是同一实例，再投影会重复），否则输出
  `布局元素键 K 未完整投影：组子元素槽回引键 …（类 …）不是本布局
  已投影的元素，未投影`。
- 根级 `indirect_elements` 用同一判定（`note_root_indirect`），说明挂
  在布局上：`布局：/PageLayout 元素 N 槽回引键 …`。
- `layout_projection.rs` 的 `Context` 与五个投影函数改为 `pub(super)`
  供新模块复用。

### 验证

- 新增 `tests/maps/page_layout_groups.rs` 3 项：合成流经真实解析器与
  投影，覆盖组内子元素按自身几何、已投影回引静默、未投影回引（组内与
  根级）两条说明，以及参考样本无回引说明。
- `cargo fmt --check` 通过；全量 `cargo test` 2,066 passed、0 failed、
  70 ignored。
- 参考样本没有组元素，也没有含回引槽的根级元素；未在 ArcMap 10.1 /
  QGIS 界面目视验证。

### 未解决问题

1. 根级 `PageFrame::Other` 与组内 `GroupChild10_1::Element` 中已解析但
   未投影的元素体（MarkerElement、LineElement、PolygonElement、
   MultiPatchElement、Text3dElement、InkGraphic，以及缺 TextElement 的
   ParagraphTextElement）仍静默丢弃，没有诊断。
2. 组的持久化几何槽不保留到模型；若后续需要组的包围盒，可由子元素
   几何合并得到，与原生缓存一致。

## 栅格唯一值渲染器旧体归一（2026-12-26）

本节闭合「投影旧体（v1/v2）的 `RasterUniqueValueColors` 与采样统计」。
原生证据见
[旧版唯一值颜色枚举的消费方核对](mxd-10.1-raster-renderer.md#旧版唯一值颜色枚举)。

### 证据

- RasterRenderer.dll 10.1.0.3035 旧 Load `0x7c9a3960`：用
  `LoadObject(&local_1058, &DAT_7c9b5ce8, …)` 请求 IID
  `{FAFDB8B5-5FE3-11D2-9F24-00C04F8ED1D7}`（`IEnumRasterUniqueValueColor`），
  把颜色对象读入局部变量；读完采样并调共用体 `0x7c98c3b0` 后，
  `0x7c9a3f47..0x7c9a3f4d` 对其调虚表 +8（Release），从未写入 `this`。
  旧 Save `0x7c9a40b0` 在该槽恒写空对象。
- 对 `temp/fl-envelope/desktop/` 全部 10.1 模块按 IID 字节序列搜索，
  可执行模块只命中 RasterRenderer.dll（LoadObject）与
  RasterRendererUI.dll（实现自身的 QI），其余均为 `.olb` 类型库描述。
  esriCarto 10.1 类型库 `IRasterUniqueValueRenderer`（TypeInfo 32）的
  26 个方法没有颜色数组入口。结论：枚举色值在 10.1 中没有消费方，
  OLE_COLOR（`0x00BBGGRR`）与 `IColor::get_RGB`（`0x00RRGGBB`）字节序
  无从判定。
- 采样对：`0x7c9a3d57..0x7c9a3d67` 判断计数为正后初始化临时表；
  `0x7c9a3dd0..0x7c9a3dda` 用 `cvttsd2si` 做 `table[index] = (int)value`
  （仅 `index < count`）；`0x7c9a3df4..0x7c9a3e0f` 逐项调 `obj+0x20c`
  虚表 +0x10，参数 `(this, table[i], 0, &out)`。采样是「值 + 唯一值
  集合索引」对，只重建 IUniqueValues 集合，不参与像元值到图例类的分派。

### 投影与写出

- 旧体 v1/v2 与现代体 v3/v4 归一到同一 `RasterRenderer::UniqueValue`：
  类别、值与图例类路径不区分版本，仅波段字段下标按 `version >= 3`
  选择（旧体 `strings[0]`，现代体 `strings[1]`）。
- `src/mapping/raster_style_projection.rs` 新增 `legacy_layout_notes`：
  颜色枚举非空时记录 `raster-unique-value-legacy: 旧体颜色枚举 N 类
  M 个色值未参与投影`，采样非空时记录 `… 旧体采样统计 N 对未参与投影`。
  颜色仍取图例类符号；采样索引越界按原值保留，不做映射。空对象槽或
  零采样不产生说明。
- `src/model/raster.rs` 的 `UniqueValue` 文档注明旧体归一。
  `src/output/qgis_raster.rs` 无需改动，`paletted` 路径直接复用。
- 两条说明以 `raster-unique-value-legacy` 登记在 `src/output/qgis/frames.rs`
  的静态诊断码表，码后保留说明全文。

### 验证

- 新增 `tests/layers/raster_renderer/part03.rs` 6 项：数值/字符串键与
  多色值往返、v1 键高低半字交换、空对象/回引不消费体、非法版本/负计数/
  未知类（`InvalidData`/`Unsupported`，游标与引用表回滚）、负采样计数
  保留颜色、逐字节截断。
- `tests/output/qgis_raster_classify.rs`：旧体 v1/v2 投影为 `UniqueValue`
  且颜色不被枚举 `0x11223344` 覆盖、两条说明进入 `to_qgs` 诊断；
  QGIS 4.4 API 读回新增「旧体唯一值」图层，`paletted`、band 2、
  `[(1.0, '#ff0000', '低')]`。
- `cargo fmt --check` 通过；`cargo test --test layers part03` 6 passed；
  `cargo test --test output qgis_raster` 27 passed、3 ignored；
  `--ignored` QGIS API 读回通过。
- 参考工程与介质 `/Maps` 流无旧体唯一值实例，现代体亦只有合成流；
  未在 ArcMap 10.1 / QGIS 界面目视验证。

### 未解决问题

1. 旧体色值字节序没有消费方可供判定；若后续发现其它版本或模块读取
   `IEnumRasterUniqueValueColor`，需重新评估。

## 布局没有 QGIS 对应项的元素（2026-12-26）

本节闭合「为 MultiPatchElement、Text3dElement、InkGraphic 输出诊断」。
原生与 QGIS 证据、读取与投影细节见
[布局装饰记录第九节](mxd-layout-surrounds-20261226.md#九没有-qgis-对应项的元素)。

### 实现

- 读取：`PageFrame::Other(u32, Box<ElementBody10_1>)` 保留键与体，
  `PageLayoutElements10_1::other_elements` 按序保存根级的 Marker、Line、
  Polygon、MultiPatch、Text3d、InkGraphic 元素体，不再读完即丢。
- 投影：`mapping/layout_groups.rs` 新增 `unprojected_body_reason`、
  `note_root_unprojected` 与组内 `Element` 兜底分支的说明；已说明的
  三类计入 `projected_element_keys`，回引它们的槽不再重复说明。
  `note_paragraph_without_text` 为防御分支（读取器已拒绝这类体）。
- 解析摘要同步为「组本身不进入模型、子元素逐个投影，无子类的 Scalebar
  与没有 QGIS 对应项的元素不进入模型，按元素说明」。

### 验证

- `cargo fmt --check`、`cargo test`：以暂存内容导出的隔离树全量 2075
  passed / 0 failed / 71 ignored；`parse samples/测试底图.mxd` 退出码 0。
- `tests/maps/page_layout_groups.rs` 新增 2 项并扩展样本断言：根级三类
  元素体保留、回引不重复说明、三条说明挂在各自键上；组内 InkGraphic
  与回引只说明一次；参考样本没有这类说明。
- QGIS 4.4.1 `QgsLayoutItemRegistry` 实测 18 种布局项类型，没有三维或
  墨迹项，故不近似。
- 参考工程与 84 份本地 MXD 没有 InkGraphic，三类均未在 ArcMap 10.1 /
  QGIS 界面目视验证。

### 未解决问题

1. MarkerElement、LineElement、PolygonElement 的元素体已保留但尚未
   投影为带符号的布局项，回引它们的槽仍按未投影报告。
2. ParagraphTextElement 缺 TextElement 体时读取器拒绝整段布局（输出
   「/PageLayout 根未解析」），其余已解析元素也随之不投影；该既有行为
   未改。

## ScaleLine/SteppedScaleLine 刻度细节（2026-12-26）

本节闭合「映射 ScaleLine/SteppedScaleLine 的 DivisionsBeforeZero、
Subdivisions、刻度符号与 IScaleMarks 标量到 QGIS 比例尺，并区分
SteppedScaleLine」。原生证据、QGIS 实测与裁决表见
[布局装饰记录第三节](mxd-layout-surrounds-20261226.md#三scaleline--steppedscaleline--线刻度比例尺)，
剩余缺口见[第七节](mxd-layout-surrounds-20261226.md#七未解决问题)。

### 实现

- 模型：`ScaleBarStyle::LineTicksMiddle` 改为 `LineTicks(ScaleLineTicks)`；
  `ScaleLineTicks` 含 `stepped`、`position: ScaleTickPosition`
  （Up / Down / Middle，`qgis_style()` 给出 `Line Ticks Up / Down /
  Middle`）、`divisions_before_zero: Option<u16>`、
  `subdivisions: Option<u16>`、两个刻度高度（磅）与三个 `Option<Symbol>`。
- 投影（`mapping/layout_surrounds.rs`）：`base_shorts` 三项按 10.1
  putter（Map.dll `0x7944fa80`）与刻度布局（`0x79454730`）裁决——
  DivisionsBeforeZero 负值钳 0、大于 Divisions 时说明；Subdivisions 按
  MarkFrequency 取 0 / 2 / 原值；MarkPosition（单刻度绘制 `0x79454540`）
  0/3 → Up、1/4 → Down、2 → Middle；高度只保留有限非负值；三个
  ILineSymbol 槽经 `project_symbol` 投影；Stepped 置 `stepped` 并说明
  BarHeight。说明合并为一条挂在装饰框键上。
- 写出（`output/qgis_layout_surrounds.rs`）：`write_line_ticks` 写
  `numSegments` / `numSegmentsLeft`（Divisions 按有符号 short 解释，负值
  写 0/0 并说明）、`numSubdivisions`、`height` / `subdivisionsHeight`
  （磅 × 25.4 / 72）；`write_line_symbols` 按 QGIS 4.4 `writeXml()` 顺序
  写三个刻度线符号，含图片线层或不是线符号时不写并说明。

### 验证

- `cargo fmt --check` 通过；`cargo test --test output scale` 9 passed /
  1 ignored，`cargo test --test output qgis_layout_surrounds` 9 passed /
  1 ignored。
- `qgis_api_reads_back_title_and_scale_items`（`--ignored`，QGIS
  4.4.1-Auckland offscreen）读回：`Line Ticks Middle`、左 2 右 2 段、
  细分 3、`height` 1.763889 / `subdivisionsHeight` 0.705556 mm、三个
  刻度符号 `#ff0000` / `#0000ff` / `#ff00ff` 且线宽 0.4 pt →
  0.141111 mm，300 dpi 渲染页三块区域有暗像素。
- 投影测试以合成 `/PageLayout`（`/Maps` 沿用样本）经真实读取器覆盖
  17 种刻度组合；参考样本没有 ScaleLine。未在 ArcMap 10.1 / QGIS 界面
  目视验证。

### 未解决问题

1. UnitLabelPosition/Gap、LabelFrequency/Position/Gap 与数字格式未写出。
2. SteppedScaleLine 没有等价的 QGIS 阶梯样式，BarHeight 未写出。
3. MarkPosition 的页面 y 方向只依据 ArcObjects 约定，未由 10.1 运行取证。
4. 含图片线层的刻度符号没有图片侧车，不写出。
5. 填充比例尺子类的 DivisionsBeforeZero/Subdivisions 尚未按同一裁决接入。

## 标注类 WHERE 查询条件（2026-12-26）

本节闭合「`LabelClass.where_clause` 非空时只输出诊断、不写过滤器」的
缺口。`where_clause` 来自 `IAnnotateLayerProperties::WhereClause` 原文；
它是 Shapefile/FileGDB 等数据源的 SQL 方言，MXD 只保存字符串，没有
10.1 原生 SQL 解析规则。本节只翻译能确定等价的子集，不把原文直接交给
QGIS。

### 翻译子集

- 标识符：`[name]`、`"name"`、裸词 `name` → `"name"`。只接受 ASCII
  字母、数字、下划线与 CJK 统一表意文字；空名、其他字符、QGIS 关键字
  冲突（含引号括起的形式）一律拒绝。
- 字符串：`'x'`，`''` 转义为单引号；写出时按 QGIS 规则转义单引号与
  反斜杠。数字字面量保留原文，拒绝非有限值、`1.`、`1e` 等不完整写法。
- 布尔与比较：`= <> != > < >= <=`、`AND`、`OR`、`NOT`、括号、
  `IS [NOT] NULL`、`LIKE`/`NOT LIKE`、`IN`/`NOT IN`。比较和 `IN`
  列表中字符串与数字字面量混用时拒绝；`NOT` 写成带括号形式。
- 拒绝：函数、`UPPER`、`CAST`、日期/时间字面量、算术、子查询、
  `BETWEEN`、`ESCAPE`、`LIKE` 模式含反斜杠、空 `IN` 列表、`NULL`
  误用、未闭合字符串、多余记号、XML 1.0 非法字符，以及解析深度超过
  128 的表达式。失败时沿用 `where-clause-unconverted` 诊断，不写过滤器，
  未新增诊断码。

### QGIS 写出

- PyQGIS 4.4.1-Auckland 实测：`QgsRuleBasedLabeling` 持久化属性是
  `<rule filter="...">`；写成 `filterExpression` 时读回为空。写出层
  使用 `filter` 并按 XML 属性转义。
- 单个可见标注类有可翻译条件时，从 simple labeling 切换为一条
  rule-based 规则；隐藏类仍写 `active="0"`，多类 rule-based 结构不变。
- 多个可见规则仍保留「可能重复标注」诊断；过滤器语法不能证明规则
  互斥，条件重叠时 QGIS 仍会对同一要素分别求值。

### 测试与结果

- `src/output/qgis_labels/where_clause.rs` 8 项单测覆盖标识符、字符串与
  数字、比较/逻辑/空值/LIKE/IN、大小写关键字、拒绝样例、XML 非法字符
  与解析深度上限。
- `tests/output/qgis_label_where.rs` 6 项普通测试覆盖 simple → 单规则
  rule-based、全部比较运算符、AND/OR/NOT、LIKE/IN/IS NULL、字符串转义、
  多类与隐藏类、拒绝样例、重复标注诊断和 `to_qgs` 后诊断保留；另有
  1 项 `#[ignore]` QGIS API 读回。
- QGIS 4.4.1-Auckland 读回与内存图层求值通过，覆盖等值、AND/OR、
  NOT、LIKE、IN、IS NULL/IS NOT NULL 的正反例。
- `cargo fmt --check` 通过；全量 `CARGO_BUILD_JOBS=4 cargo test` 为
  2,033 passed、0 failed、67 ignored（lib 719、bin 7、cli 7、display 266、
  layers 237、maps 180、output 237、research 306、stream 74）；QGIS API
  读回 `qgis_label_where` 为 1 passed、0 failed。

### 证据边界与未解决问题

1. WHERE 方言来自数据源 SQL 参考，不是 MXD 原生解析规则；ArcMap 10.1
   对同一表达式的实际求值未做运行取证。
2. 字段类型未知。字段与字符串/数字字面量比较、`IN` 列表类型是否与
   字段一致未做 schema 校验；QGIS 可能按自身规则比较或求值失败。
3. 排序规则、大小写与 `LIKE` 的 `%`/`_` 通配符语义未在 ArcMap 与
   QGIS 之间做运行对比；QGIS 内存图层的 `LIKE` 区分大小写。反斜杠在
   两侧的转义语义未确认，因此含反斜杠的 `LIKE` 模式直接拒绝。
4. 函数、`CAST`、日期/时间字面量、算术、子查询、`BETWEEN`、`ESCAPE`
   与空间谓词未翻译。
5. 多个可见规则可能重叠；仅凭语法无法判断条件是否互斥，未做标注
   去重或规则合并。
6. 仅完成合成模型、XML 单测与 PyQGIS API/内存图层验证，未在 ArcMap
10.1 或 QGIS 界面目视验证。
