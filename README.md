# mxd2qgz

面向 ArcMap MXD 到 QGIS 工程（`.qgs` / `.qgz`）转换的 Rust 实验工具。

本项目采用**零样本逆向工程**路线：不以已有 MXD 对照样本为前提，而是以目标版本原生实现（静态反编译、汇编指令与类型库）作为格式解析规则的主要依据，可控样本仅作辅助核对。遇到尚未闭合的对象或异常分支时返回明确错误，或按流内偏移原样保留未知字节并输出诊断。

`convert` 命令已把 `parse` 解析链与 `output::qgis` 写出层接成端到端转换：可从 MXD 生成含图层树、可见性、Shapefile/FileGDB/栅格数据源、ESRI WKT 坐标系、主画布范围与布局（地图框、文本、图例、比例尺、指北针、内嵌位图图片、矩形、圆/椭圆及标记/线/面图形元素）的 QGIS 工程。常用矢量符号（简单点/线/面、字体标记、内嵌 PNG/JPEG/BMP 图片标记、图片填充与图片线、渐变填充、线填充、点状填充、制图线及模板、线装饰、哈希线、标记线、箭头标记、点密度网格近似）、单一符号/唯一值/分级渲染器、栅格色表/RGB/灰度拉伸、栅格分级/唯一值/离散颜色渲染器及其透明度/亮度/对比度、标注表达式/字体/文字颜色/光晕/背景与引线/放置及标注查询条件、多数据框已接入映射；图片符号与布局图片的内嵌图像写到 `{输出文件主干}_images/`，工程内以相对路径引用。布局比例尺已映射分段、细分、刻度符号、单位标签、标签位置与数字格式，ScaleText Relative/Custom 写出动态表达式文本。更复杂的符号（随机色带渐变、按字段值的点密度等）、图片填充的图块间距与颜色/透明效果、部分标注放置细节以及布局中的图例项间距、SteppedScaleLine 与含图片线层的比例尺刻度符号尚未映射，转换结果也尚未在 ArcMap 与 QGIS 中完成人工目视验收。
`convert` 命令已把 `parse` 解析链与 `output::qgis` 写出层接成端到端转换：可从 MXD 生成含图层树、可见性、Shapefile/FileGDB/栅格数据源、ESRI WKT 坐标系、主画布范围与布局（地图框、文本、图例、比例尺、指北针、内嵌位图图片、矩形、圆/椭圆及标记/线/面图形元素）的 QGIS 工程。常用矢量符号（简单点/线/面、字体标记、内嵌 PNG/JPEG/BMP 图片标记、图片填充与图片线、渐变填充、线填充、点状填充、制图线及模板、线装饰、哈希线、标记线、箭头标记、点密度网格近似）、单一符号/唯一值/分级渲染器、栅格色表/RGB/灰度拉伸、栅格分级/唯一值/离散颜色渲染器及其透明度/亮度/对比度、标注表达式/字体/文字颜色/光晕/背景与引线/放置及标注查询条件、多数据框已接入映射；图片符号与布局图片的内嵌图像写到 `{输出文件主干}_images/`，工程内以相对路径引用。布局比例尺已映射分段、细分、刻度符号、单位标签、标签位置与数字格式，ScaleText Relative/Custom 写出动态表达式文本。更复杂的符号（随机色带渐变、按字段值的点密度等）、图片填充的图块间距与颜色/透明效果、部分标注放置细节以及布局中的图例项间距尚未映射；标注类 WHERE 条件只支持保守子集翻译，未支持的方言保留诊断。转换结果也尚未在 ArcMap 与 QGIS 中完成人工目视验收。

## 适配目标

- **基准版本**：**ArcMap 10.1**（与旧版软件保持一致）。原生研究、MXD 解析实现及源工程人工验收均以 10.1 为准；仓库内已有的 10.8 研究与显式 `10.8` 读取器保留原版本标记，须经 10.1 原生实现复核后方可用于目标版本。
- **本机安装介质与版本信息**：本地研究介质目录包含安装入口 `Desktop/setup.msi` 及配套载荷 `Desktop/Setup1.cab`、`Desktop/Setup2.cab`（仅作本地研究来源，不纳入仓库）。`Desktop/Setup.ini` 声明 `ProductName=ArcGIS 10.1 for Desktop`、`ProductVersion=10.1.3035`、`ProductLanguage=English`；从 `Setup1.cab` 提取核对的原生可执行文件与核心 DLL（如 `ArcMap.exe`、`AfCore.dll`、`SystemCore.dll`、`PageLayout.dll`、`Geometry.dll` 等）自身版本资源为 `10.1.0.3035`。文件摘要、身份核对与 MSI 组件映射见 [10.1 原生文件基线](docs/arcmap-10.1-native-baseline.md)。
- **反编译研究来源**：10.1 逆向研究优先使用本机 `/home/gxrs/文档/source/arcmap10.1/` 的既有 Ghidra 反编译伪代码与索引（非原始源码，导出可能不完整），按需结合 Ghidra、pyghidra、objdump 及原生片段运行取证补充分析。模块导航、检索方法与证据限制见 [10.1 研究成果使用指南](docs/arcmap-10.1-research-source.md)。

## 当前能力概览

### 1. 容器、基础流与版本识别（`storage` / `stream` / `version`）

- 读取 OLE/CFB 复合文档数据流，内置带长度、偏移与算术溢出检查的受限二进制读取器。
- 提供 10.1 `AfCore` 字符串读取器，以及相互独立的 `VariantStream` 与 `Variant::Read` 属性集值读取器。
- 支持 `ObjectStream` 局部对象头解析与跨对象、跨流共享引用键登记表（按首次登记的类标识校验回引）。
- 支持 `/Version` 的 ArcMap 10.1 与显式 10.8 头部读写及 `esriArcGISVersion` 保存索引候选识别；支持 `/Metadata` 布局判定与相对路径标志检测。

### 2. 地图、图层与页面布局解析（`maps` / `layers` / `objects`）

- **`/Maps` 与数据框**：解析根对象循环与 `Map` 对象体（覆盖 v0–v51 版本门），提取数据框名称、空间参考（`ProjectedCoordinateSystem`、`GeographicCoordinateSystem`、`UnknownCoordinateSystem`）、图层列表（普通列表、ExtraSafe `[A][B]` 有界列表及旧版双列表）、基本图形层、地图装饰物（图例、比例尺、指北针等）、显示范围（`WKSEnvelope`）、空间书签、独立表集合、照明/边框/背景、地理坐标变换、标注引擎属性（标准引擎与 Maplex）及逐图层遮罩。
- **图层与数据源**：覆盖 `FeatureLayer`（含 `SimpleRenderer`、`UniqueValueRenderer`、`ClassBreaksRenderer`、符号/色带/数字格式、字段定义与标注类）、`RasterLayer`（含文件/FileGDB/SDE/Access/镶嵌/波段/缓存瓦片/OGC/影像服务等名称体、栅格渲染器、像素过滤器与两代图层扩展）、`GroupLayer`、`BasemapLayer`、`CompositeGraphicsLayer`、`FDOGraphicsLayer`、`CadLayer` / `CadFeatureLayer` / 注记层、`TIN` / `Terrain` / `NALayer` / `NetworkLayer` / `WCSLayer` / `ImageServerLayer` 及多类时态图层。
- **`/PageLayout` 页面布局**：复用 `/Maps` 同一会话引用表继续解析页面元素与编组、地图框（`MapFrame` 跨流回引根 `Map`）及格网（`MapGrid` 族）、装饰框、几何图形与内嵌图片元素、纸张与打印机设置（`Paper` / `DEVMODE` / `IPrinter`）、标尺/捕捉及布局扩展。
- **未知数据保留**：对未闭合对象体或停止点之后的字节，不作无证据跳过，统一记录流名、偏移和原始字节至 `UnknownField` 并附带诊断说明。仓库参考样本 `samples/测试底图.mxd` 与本地 10.1 介质模板仅作回归与辅助观察，不替代目标软件验证。

### 3. 中间模型与 QGIS 工程写出（`model` / `output::qgis`）

- `model::Map` 以格式无关结构保存数据框、图层树（组/叶层级、顺序、可见性、图层类别）、数据源路径/连接/工作空间工厂、组合栅格波段来源、坐标系定义与显示范围，并在各层级保留 `UnknownField`；`Drawing`/`RasterDrawing` 保存矢量渲染器、符号与栅格渲染器，`Labeling` 保存标注类（表达式、查询条件、字体、放置属性），`Layout` 保存页面尺寸与布局中的地图框、文本、图例、比例尺、指北针、图片与矩形项。
- `output::qgis::to_qgs` 与 `output::qgis::write_project` 可从 `model::Map` 生成 `.qgs` XML 或 `.qgz` 压缩工程（基准版本 `4.2.3-Belém do Pará`），支持多数据框（所有框都生成真实图层，未选框在未勾选组）、图层组、按工作空间工厂 CLSID 构造 Shapefile / FileGDB / 栅格数据源 URI、Windows 盘符/UNC/POSIX 词法路径重定位、`EPSG:4326` / `EPSG:3857` 简写与 ESRI WKT 坐标系（根节点 EPSG 授权映射为 `authid`）、主画布范围、同目录临时文件原子发布与默认防覆盖，对断链数据源、未知工厂或未解释字段返回结构化诊断。
- `output::qgis_symbols` / `qgis_renderers` / `qgis_raster` / `qgis_labels` / `qgis_frames` / `qgis_layout` 以 QGIS 4.4 原生 XML 写出简单点/线/面符号、单一符号/唯一值/分级渲染器、栅格色表/RGB/灰度拉伸（最值、标准差、百分比截取与反转）、栅格分级/唯一值/离散颜色渲染器（含透明度与亮度/对比度）、标注（simple/rule-based，含查询条件、背景与引线、放置与比例范围）、多数据框与布局（地图项按数据框绑定图层集、图片项与形状项、图例、比例尺与指北针、ScaleText 动态文本）；未映射部分保留诊断，不猜测颜色、SQL、放置或拉伸语义。

## 命令行用法

需要 Rust 工具链（Edition 2024）。

```sh
# 列出 OLE 容器中的所有数据流及其字节数
cargo run -- inspect 'map.mxd'

# 读取 /Version 并识别头部规则分支、兼容 short、对象计数与候选保存索引
cargo run -- version 'map.mxd'

# 按显式 10.1 规则解析 /Maps、/PageLayout 与 /Metadata，输出模型摘要与诊断
cargo run -- parse 'map.mxd'
cargo run -- parse 'map.mxd' --max-field-bytes 16777216

# 扫描 /Maps 中两种字节对齐的 UTF-16LE 可打印字符串候选
cargo run -- strings 'map.mxd'

# 导出指定 OLE 数据流到文件（默认不覆盖已有文件）
cargo run -- extract 'map.mxd' /Maps maps.bin

# 查看指定流的十六进制与 ASCII 切片（偏移与长度支持十进制或 0x 十六进制）
cargo run -- hex 'map.mxd' /Maps 0x860 96

# 比较两个 MXD 同名数据流在相同偏移处的字节差异（输出半开区间）
cargo run -- compare 'before.mxd' 'after.mxd' /Maps

# 把 MXD 转换为 QGIS 工程（默认禁止覆盖；--overwrite 才替换）
cargo run -- convert 'map.mxd' 'map.qgz'
cargo run -- convert 'map.mxd' 'map.qgz' --overwrite
# 多数据框时选择主画布（默认第一个；其余框的图层在未勾选组中，勾选即可显示）
cargo run -- convert 'map.mxd' 'map.qgz' --frame index:0
cargo run -- convert 'map.mxd' 'map.qgz' --frame 'name:概览'
```

### 命令说明与注意事项

- **`parse`**：默认单字段及有界对象解析限额为 `1 MiB`，可通过 `--max-field-bytes <bytes>` 显式调整。完整消费当前 `Map` 体后才继续下一数据框；`/Version`、`/PageLayout` 或 `/Metadata` 缺失时输出诊断而不中断 `/Maps` 解析。输出结果未经 ArcMap 10.1 或 QGIS 人工验证。
- **`version`**：优先按 ArcMap 10.1 头部规则匹配已知文本与 `short` 集合，不满足时回退尝试完整的 10.8 头部；仅当文本与 `short` 精确配对时输出 `esriArcGISVersion` 候选保存索引。
- **`strings`**：仅按偶/奇两种字节对齐扫描连续 UTF-16LE 字符（保留合法代理对），不解析对象边界，可能存在误报或截断，不能据此直接推断图层数量、完整路径或坐标系。
- **`compare`**：按相同流内偏移逐字节对比并输出差异半开区间；流内插入或删除字节会导致后续数据整体错位，差异区间不代表对象边界。
- **`convert`**：复用 `parse` 的 `/Maps`、`/PageLayout`、`/Version` 读取路径，解析失败即失败且不输出部分工程。相对数据路径以 MXD 所在目录为基准解析；Shapefile 与 FileGDB 工作空间按数据集名构造 QGIS 数据源 URI，其余工作空间工厂（SDE、NetCDF 等）返回明确错误，错误中给出工厂类标识以及是否已从 MXD 提取到连接名或路径，不回显路径原文；NetCDF 要素类、XY/路径事件源、缓存/NetCDF/镶嵌栅格、WCS 覆盖、瓦片与影像服务名称的连接或路径已进入中间模型，但尚不能转换为 QGIS 数据源。多数据框用 `--frame first|index:N|name:...` 选择主画布，所有框的图层都生成为真实图层，其余框整体位于未勾选组并产生 `frame-not-selected` 诊断；布局地图项按数据框绑定图层集。已映射的符号、渲染器与标注写出为 QGIS 原生 XML；未映射部分保留诊断，不猜测颜色、SQL 或放置语义。
- **`extract` / `hex`**：`extract` 在目标文件已存在时报错退出；`hex` 在切片超出流长度或数值溢出时返回明确错误。

## Python 接口

需要 Python 3.8+ 与 Rust 工具链。在仓库根目录安装：

```sh
python -m pip install .
```

也可通过 `maturin build --release` 构建可分发的 wheel 包。

```python
from pathlib import Path
import mxd2qgz

path = Path("map.mxd")
streams = mxd2qgz.inspect(path)            # [(流路径, 字节数), ...]
maps = mxd2qgz.read_stream(path, "/Maps")  # bytes
```

Python 扩展仅提供 OLE 数据流枚举与原始字节读取，不解析图层或生成 QGIS 工程；文件或数据流不存在时抛出 Python `OSError` 子类。

## 开发与验证

修改 Rust 代码后运行格式检查与测试套件：

```sh
cargo fmt --check
cargo test
# 需要本机 QGIS Python API 的集成项默认忽略；显式运行：
cargo test --test output -- --ignored --nocapture
```

- **测试组织**：`tests/` 按主题分组为 `cli`、`display`、`layers`、`maps`、`output`、`research/{luna,rounds,terra}`、`stream` 八个集成测试二进制，定向运行用 `cargo test --test <组名> [测试名片段]`。
- **验证边界**：单元测试与合成容器测试仅验证读取器和写出器的代码契约；转换功能与视觉一致性须在 ArcMap 10.1 与 QGIS 中人工打开并逐项核对图层、数据、坐标系、范围、样式与布局。
- **数据安全与脱敏**：MXD 通常引用外部空间数据（Shapefile、FileGDB、SDE 等），仅有 MXD 时数据源未必可访问；原始工程、提取的数据流及诊断输出可能包含敏感路径或连接信息，提交或分享前请检查并脱敏。

## 文档与路线图

- [TODO.md](TODO.md)：后续方向、已完成模块进展、未闭合缺口与人工验收清单。
- 核心逆向研究记录（`docs/`）：
  - [10.1 原生文件基线](docs/arcmap-10.1-native-baseline.md)
  - [10.1 研究成果使用指南](docs/arcmap-10.1-research-source.md)
  - [10.1 文档打开与保存调用链](docs/arcmap-10.1-document-open-save.md)
  - [10.1 对象体持久化分支与 `/Maps` 起点](docs/arcmap-10.1-object-body.md)
  - [10.1 Map 对象结构](docs/arcmap-10.1-map-object.md)
  - [10.1 空间参考持久化](docs/arcmap-10.1-spatial-reference.md)
  - [10.1 FeatureLayer 尾段与符号清单](docs/arcmap-10.1-featurelayer-tail.md)
  - [10.1 RasterLayer 尾段与名称族](docs/mxd-10.1-raster-layer-tail.md)
  - [10.1 PageLayout 尾段与打印设置](docs/mxd-page-layout-tail-20261118.md)
  - [10.1 样式枚举与 UniqueValueRenderer 值绑定](docs/mxd-10.1-display-style-enums.md)
  - [10.1 中间模型静态核对](docs/arcmap-10.1-model-audit.md)
  - [10.1 尚未支持的数据源类提取审计](docs/mxd-10.1-unsupported-sources.md)
  - [10.8 `/Version` 写入边界](docs/mxd-10.8-version-write-boundary.md)
  - [MXD → QGIS 工程端到端接线](docs/mxd-convert-20261219.md)
