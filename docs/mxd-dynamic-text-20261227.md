# ArcMap 10.1 布局动态文本标记（`<dyn .../>`）取证与转换

日期：2026-12-27。对应 TODO 开放项「转换布局文本中的 ArcMap 动态文本标记，避免 Africa.mxd 的标题显示原始 `<dyn …>`」。

## 原生证据

模块：`DynamicText.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A`（PE32 x86，来自本机 10.1 安装介质提取目录 `temp/fl-envelope/desktop/`）。

- 版本资源：`FileVersion` / `ProductVersion` = `10.1.0.3035`，`CompanyName` = `Esri`，`FileDescription` = `DynamicText DLL`。
- SHA-256：`a1c4a981558e6ec5a716f72501addf7986d2bf87ed195fc2b472c39335e82a7c`
- `ImageBase`：`0x6f1a0000`（`.text` VMA `0x6f1a1000` / file `0x400`；`.rdata` VMA `0x6f1b0000` / file `0xe600`）。

用 `objdump -d -Mintel` 复核的关键函数与表：

| 地址 | 作用 |
| --- | --- |
| `0x6f1a12e0` | 属性规范化：逐 UTF-16 码元跳过全部 ASCII 空格 `0x20`，随后配合 `0x6f1b0094` 做不区分大小写比较。模板中 `srProperty=" pcs"` 与 `srProperty= "centralMeridian"` 均据此合法匹配。 |
| `0x6f1a7710..0x6f1a7970` | 读取 `srProperty`（`0x6f1b1304`）、`units`（`0x6f1b0e20`）、`decimalPlaces`（`0x6f1b122c`，空值默认 `4`）；遍历 `0x6f1b6a70..=0x6f1b6ac8` 的 23 项指针表；`units` 为 `dms` 或 `ddm` 时走 `ILatLonFormat`，否则走 `INumericFormat`（`0x6f1a8ec0`）。 |
| `0x6f1aef40..0x6f1af0c6` | 静态初始化 `0x6f1b6a70..=0x6f1b6ac8` 的 23 项 `srProperty` 字符串：`name`、`pcs`、`gcs`、`datum`、`projection`、`remarks`、`central meridian`、`latitude of origin`、`longitude of origin`、`latitude of center`、`longitude of center`、`latitude of 1st`、`longitude of 1st`、`latitude of 2nd`、`longitude of 2nd`、`false easting`、`false northing`、`central parallel`、`standard parallel 1`、`standard parallel 2`、`scale factor`、`azimuth`、`units`。 |
| `.rdata 0xf7d4..0xf824` | `spatialReference` 的 5 个属性别名：`spatialreference`、`sr`、`spref`、`spatialref`、`prj`。 |

## 初始介质样本统计

扫描 `temp/arcmap101-media-streams/*PageLayout*`：共发现 60 种 `<dyn type="dataFrame" .../>` 标签和 36 处 `<BOL>` / `</BOL>` 格式标记，覆盖 `property="name"` 与 `property="spatialReference"`（`pcs`、`projection`、`centralMeridian`、`latitudeOfOrigin`、`standardParallel1`、`standardParallel2`）。

## 实现与边界

新增 `src/mapping/dynamic_text.rs`，在 `mapping::layout_projection::project_text` 与 `layout_groups` 中对 `TextElement` 文本做保守转换：

- `type="dataFrame"`：先按 `name` 精确匹配数据框，未命中或未提供名称时按下文解析布局保存的焦点地图。
  - `property="name"` → 数据框名称。
  - `property="spatialReference" | "sr" | "spref" | "spatialref" | "prj"` → 按规范化 `srProperty` 从目标数据框的 ESRI WKT 读取 `name`、`pcs`、`gcs`、`datum`、`projection`、`units` 及常用角度/数值 `PARAMETER`。
  - `units="dms"` / `"ddm"`：按 `decimalPlaces`（默认 4，上限 10）格式化度分秒/度分并处理 60 进位与 E/W/N/S 方向后缀。
- `<BOL>` / `</BOL>`：剥离标记并记录 `LayoutNote`，未转换为局部加粗。
- 未支持的 `type` / `property` / `srProperty`、找不到数据框或缺少 WKT 参数：保留原标签原文并记录 `LayoutNote`。

## 初始实现验证

- `src/mapping/dynamic_text.rs` 内联单元测试：覆盖全部支持属性、空格/大小写规范化、XML 实体、属性内 `/>`、DMS/DDM 进位与负值、`<BOL>` 剥离以及未知/缺失保留诊断。
- `tests/maps/dynamic_text.rs`：`Africa.mxd` 标题替换为 `"Africa & Madagascar"`，坐标系说明替换为 `"Coordinate System: World_Robinson"` 与 `"Central Meridian: 30°0'0\"E"`，不含 `<dyn` 或 `<BOL>`。
- 批量转换 `temp/arcmap101-media-mxd/` 全部 63 份 MXD：60 份完全清除 `<dyn` / `<BOL>`；剩余 3 份为 Esri 模板自身拼写或悬空引用（`WorldRobinson.mxd` 误写 `name="Woeld"`，`SouthwesternUSA.mxd` 与 `USA.mxd` 引用不存在的 `"Central United States"`），按设计保留原文并诊断。
- 未在 ArcMap 10.1 或 QGIS 界面中进行人工目视验收。

## 2026-12-27 文本边界回归

标签匹配先比较 ASCII 字节，避免把 `<中文>` 一类的普通文本切在 UTF-8 字符中间。
未闭合的动态文本标记在遇到下一个标签起点时保留原文，继续解析后续标签。
五种基本 XML 实体只解一层，数据框名可含字面上的 `&lt;`。
单元测试覆盖这三种情况。63 份 10.1 介质工程和参考工程均通过 CLI 转换，
生成的 QGZ 内部 QGS XML 均可解析；三个介质工程仍保留上节已记录的标签。

## 数据框名称未命中时回退到唯一数据框

复核 10.1 安装介质提取的 `DynamicText.dll` 版本资源和 SHA-256，与本篇开头及
`arcmap10.1/binaries/manifest.json` 一致。使用既有反编译 `DynamicText/6f1a5a10.c`、
`6f1a52e0.c`、`6f1a86a0.c`，并用原始 PE 指令复核间接调用。

- `0x6f1a5a10` 从动态文本标签读取 `name`，调用 `0x6f1a86a0` 取得数据框，再根据
  `property` 分派。布局中的名称查找 `0x6f1a52e0` 使用 `String::CompareNoCase`。
- `0x6f1a86a0` 在查找及缓存检查后，如果仍未得到数据框，
  `0x6f1a8842–0x6f1a8888` 会经 `0x6f1a9de0` 查询接口，再调用该接口的
  `+0x24` 槽。`0x6f1a9df0` 引用的 IID 常量 `0x6f1b1bac` 为
  `dd94d76b-836d-11d0-87ec-080009ec732a`，对应同介质 `esriCarto.olb` 10.1
  类型库的 `IActiveView`，`+0x24` 为 `FocusMap` getter。

从介质的 63 份 MXD 和 3 份 MXT 所提取的 `/PageLayout` 中，按字节两种对齐扫描
UTF-16LE 自闭合标记，得到 80 处候选，均为 `dataFrame` 的 `name` 或
`spatialReference`。以下三份实际模板的 `/Maps` 和 `/PageLayout` 由解析器交叉检查。

| 模板 | 标记中的数据框名 | `/Maps` 数据框 | 转换结果 |
| --- | --- | --- | --- |
| `WorldRobinson.mxd` | `Woeld` | `World` | 坐标系 `World_Robinson`，中央经线为零度 |
| `SouthwesternUSA.mxd` | `Central United States` | `Southwestern United States` | 投影 `Albers`，中央经线为西经 96°，其余三个纬度字段亦可求值 |
| `USA.mxd` | `Central United States` | `Conterminous United States`、`Hawaii`、`Alaska` | 保留无法定位数据框的标签，正常求值有匹配名称的标签 |

本轮仅实现显式名称未精确命中且只有一个已解析数据框时的回退，并记录布局诊断。
布局投影接口未提供 ArcMap 的活动数据框或重命名缓存，也未复刻 Windows 的
`CompareNoCase`。多数据框时无法仅从数据框顺序确定 `FocusMap`。

定向测试通过 6 项单元测试和 2 项介质模板测试。使用 CLI 分别转换表中三份工程为
QGZ，提取内部 QGS 并检查标签文本，结果与表中所列一致。未运行 ArcMap 10.1
验证动态渲染，也未在 QGIS 中目视检查转换结果。

## 接入布局保存的焦点地图

复用 PageLayout.dll x86 `10.1.0.3035` 的既有导出。所用 PE 的 SHA-256 为
`ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f`，
与本机研究清单和[安装介质版本基线](arcmap-10.1-native-baseline.md)一致。
用 `objdump -d -Mintel` 和 `objdump -s` 核对以下地址。

| 地址 | 确认结果 |
| --- | --- |
| `0x7b6ccda8` | 构造函数把 IActiveView 虚表 `0x7b71f78c` 写到 PageLayout 对象基址 +0x38。 |
| `0x7b71f7b0` / `0x7b71f7b4` | IActiveView 的 +0x24/+0x28 指向 `0x7b6d3fe0`/`0x7b6d4030`，分别读取和更新接口指针 +0x78 的 IMap，也就是布局对象基址 +0xb0。 |
| `0x7b6e5539–0x7b6e5594` | Load 用 IID_IMap 读取布局尾段的对象槽，成功后通过 IActiveView +0x28 写入焦点地图。 |
| `0x7b6e70ec` | Save 从其持久化接口指针 +0x50（对象基址 +0xb0）取出同一地图，交给 SaveObject。 |

布局投影沿现有引用表解析这一槽。槽回引 `/Maps` 根 Map 时，动态文本先尝试精确名称，
名称未命中或未提供时使用该回引指向的数据框。未能取得根回引时保留单数据框回退，
多数据框且目标不明时保留标签。内嵌焦点 Map、运行时重命名缓存及 Windows
`CompareNoCase` 仍未接入。

单元测试用第二个数据框作为焦点，覆盖精确名称优先、过期名称、无名称和无效焦点序号。
`cargo fmt --check` 与 `cargo test -j 1` 通过，另以 `--include-ignored`
运行 2 项动态文本介质测试通过。
介质模板 `USA.mxd` 的五个过期名称标记经保存的焦点地图求值，输出投影 `Albers`、
中央经线西经 96°、两条标准纬线北纬 20° 和 60°、起始纬度北纬 40°。
63 份介质模板及仓库参考工程均通过 CLI 转换并由 PyQGIS 4.4.1 读回，
共 64 个布局，模板布局文字内无残留 `<dyn>` 标记。参考工程的五个图层均已读回，
数据源在当前环境未连通。ArcMap 10.1 运行取证和两套软件的界面目视验收仍未执行。

## document 动态文本的静态文档属性

`type="document"` 的分派逻辑取自 `DynamicText.dll` x86 `10.1.0.3035`。
所用 PE 为 `binaries/DynamicText.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A`，
SHA-256 为 `a1c4a981558e6ec5a716f72501addf7986d2bf87ed195fc2b472c39335e82a7c`，
ImageBase `0x6f1a0000`。以下地址均为该模块的虚拟地址，证据为既有 Ghidra 反编译。

| 地址 | 确认结果 |
| --- | --- |
| `FUN_6f1a1d10` | 读取必填的 `property`，用 `FUN_6f1a2970` 去掉全部 ASCII 空格后 `CompareNoCase`，依次比较 `title`、`summary`、`author`、`category`、`description`、`tags`、`credits`、`name`、`path`、`folder`、`datesaved`…`servicelayercredits`；`hyperlink` 单独用 `String::Find` 做子串匹配且区分大小写，模板文本写作 `hyperlink base`。 |
| `FUN_6f1a2500` | 按索引序列化标签名：0 `title`、1 `summary`、2 `author`、3 `category`、4 `description`、5 `tags`、6 hyperlink base、7 `credits`、8 `name`、9 `path`、10 `folder`、0xb–0x10 日期时间、0x11 service layer credits。 |
| `0x6f1a206c` / `0x6f1a24b0` | 分派开关与 18 项跳转表，目标依次为 `0x6f1a2073`、`0x6f1a2093`、`0x6f1a20b3`、`0x6f1a20d3`、`0x6f1a20f3`、`0x6f1a2113`、`0x6f1a2133`、`0x6f1a2153`、`0x6f1a2173`、`0x6f1a2193`、`0x6f1a21b3`、`0x6f1a21d3`、`0x6f1a221b`、`0x6f1a2263`、`0x6f1a22ab`、`0x6f1a22f3`、`0x6f1a233b`、`0x6f1a2383`。 |
| getter 槽 | `IDocumentInfo2` 接口按 get/put 成对排列：`title` +0xc、`summary` +0x14、`author` +0x1c、`category` +0x24、`description` +0x2c、`tags` +0x34、`hyperlink` +0x3c、`credits` +0x4c、`name` +0x5c、`path` +0x60、`folder` +0x64、日期时间 +0x68/+0x6c/+0x70；`+0x44` 未使用。槽名未逐项由类型库确认。 |
| `FUN_6f1a3570` | `emptyStr` 边界：结果非空或标签带 `emptyStr` 时直接返回；结果为空且无 `emptyStr` 才走默认占位分支（`DAT_6f1b6a34` / 接口 +0x30）。带 `emptyStr` 时的实际替换位于被 Ghidra 删除的分派目标块内，未逐指令确认。 |
| `FUN_6f1a37a0` | 序列化 `preStr`、`postStr`、`emptyStr`。 |

实现只求值 `/Metadata` 已解析字段能静态确定的属性，放在
`src/mapping/dynamic_text_document.rs`：

- 支持 `title`、`author`、`category`、`tags`（`keywords`）、`hyperlink`（`hyperlink_base`）、
  `credits`（`credits(Some)`）、`path`（`path(Some)`）。
- `summary`/`description`/`name`/`folder` 的 getter 槽名未由类型库逐项确认
  （`summary`↔`Subject`、`description`↔`Comments` 只是按属性顺序的推断），保留标签并诊断。
- 保存、打印、导出时刻与当前时间没有静态来源；`servicelayercredits`/`attribution`
  在 MXD 中没有已解析字段，同样保留。
- 空值边界：`emptyStr` 只在“结果非空时原生直接返回”的已证范围内处理；值为空时
  无论是否带 `emptyStr` 都保留标签，并分别说明默认占位或替换行为未确认。
- `hyperlink` 的原生匹配为区分大小写的 `String::Find` 子串匹配；实现在仅去掉
  ASCII 空格、保留大小写的属性值上判定，`HyperLink Base` 不命中，`hyperlink base`
  与 `hyperlinkbase` 命中。

接线方式：`resolve_dynamic_text`/`replace_dyn_tag` 在 `focus_frame` 之后增加
`document: Option<&DocumentMetadata10_1>`；`project_layout` 增加 `document` 参数并写入
`Context`；`mxd_maps` 新增
`parse_mxd_streams_10_1_with_std_font_code_page_and_metadata`，旧公开入口传 `None`，
行为不变。CLI `convert` 读取 `/Metadata` 并传入投影，读取或解析失败只追加诊断，
不使转换失败；`--std-font-code-page` 保持不变。

介质统计：10.1 介质的 66 份 `/PageLayout` 没有 document 标签；10.8 介质
`temp/arcmap108-media-mxd/*.033E6C7A...` 的 8 份 ExportWebMapTemplates 各有 4 个
document 标签，共 32 个（8 `author`、8 `credits`、8 service layer credits、8 `title`）。
此前按 MXD 原始字节单字节对齐扫描得到的“15 处”估计漏掉了奇数偏移的 UTF-16LE
字符串，与解析后的布局统计不符；按两种对齐扫描并解析后为 32 处。这些模板的
`/Metadata` v4 中 `author`/`title`/`category`/`keywords`/`hyperlink_base`/`credits`
全为空，`path` 非空且指向 `...\ArcGIS\Desktop10.1\Templates\ExportWebMapTemplates\...`。
版本边界：目录属于 10.8 介质，`/Version` 识别为 10.1 候选，不是 10.1 原生运行取证。

验证：主树 `cargo fmt --check` 与 `git diff --check` 通过；
`cargo test -j 1 --lib dynamic_text` 13 项通过；
`cargo test -j 1 --test maps dynamic_text -- --include-ignored` 6 项通过，其中原 5 项
介质测试由 `--include-ignored` 显式运行，覆盖八份模板的空值保留、A3_Landscape
非空值替换和缺 `/Metadata` 保留；另 1 项合成回归覆盖多数据框布局的焦点地图回退。
CLI `convert` 转换
A3_Landscape 成功，输出 QGS 中 4 个 document 标签以 XML 转义形式保留。另用
`cfb::open_rw` 把一份 A3_Landscape 的 `/Metadata` 全部改写为 `0xff`，`convert` 仍
成功并输出 `Note: 无法读取 /Metadata：…；document 动态文本保留原标签`，QGS 中同样
保留 4 个标签。`cargo test -j 1 --test cli cli` 10 项通过、1 项默认忽略。
未在 ArcMap 10.1 或 QGIS 中目视验收转换结果。

## 2027-01-02 核实 IDocumentInfo2 getter 槽与 emptyStr/空值占位

### 1. `IDocumentInfo2` getter 槽（`summary`、`description`、`name`、`folder`）

证据来源：

- `temp/raster-renderer-101/esriCarto.tlb`（MSFT，库版本 `10.1`=`0x1000a`，SHA-256
  `8a70f4094c85b966ce0b0129ad7fa3d9562269c73f87e4f70cbc78c75775b578`）：
  `IDocumentInfo`（`{d3e5c54e-2a84-11d4-9ff2-00c04f6bc78e}`）、
  `IDocumentInfo2`（`{d3e5c54f-2a84-11d4-9ff2-00c04f6bc78e}`）、
  `IDocumentInfo3`（`{8bcb734e-6d92-4c17-beb3-9b0e7cf3724e}`）。
- `PageLayout.dll` `10.1.0.3035`：`DocumentInfo` 构造函数 `FUN_7b691060` 写入
  `IDocumentInfo3`（继承 `IDocumentInfo2`）虚表 `0x7b71cb24`。
- `AfCore.dll` `10.1.0.3035`：`FileSystemPath::GetBaseName`（`0x68a816c0`）、
  `GetDirectory`（`0x68a815a0`）、`GetDrive`（`0x68a81540`），均调用
  `MSVCR90.dll!_wsplitpath`（IAT `0x68c417cc`）。
- `DynamicText.dll` `10.1.0.3035`：`FUN_6f1a1d10` 跳转表 `0x6f1a24b0`。

| 槽偏移 | `IDocumentInfo2` 方法 | `PageLayout.dll` 实现 | 对应 `/Metadata` 或派生规则 | `DynamicText.dll` 分派 / 标签属性 |
| --- | --- | --- | --- | --- |
| `+0x0c` | `get_DocumentTitle` | `FUN_7b693670`→`FUN_7b692340`（`+0x10`） | `title` | 0 (`0x6f1a2073`) / `title` |
| `+0x14` | `get_Subject` | `FUN_7b693730`→`FUN_7b692390`（`+0x1c`） | `subject` | 1 (`0x6f1a2093`) / `summary` |
| `+0x1c` | `get_Author` | `FUN_7b693700`→`FUN_7b6923e0`（`+0x14`） | `author` | 2 (`0x6f1a20b3`) / `author` |
| `+0x24` | `get_Category` | `FUN_7b693630`→`FUN_7b692430`（`+0x20`） | `category` | 3 (`0x6f1a20d3`) / `category` |
| `+0x2c` | `get_Comments` | `FUN_7b6936b0`→`FUN_7b692480`（`+0x18`） | `comments` | 4 (`0x6f1a20f3`) / `description` |
| `+0x34` | `get_Keywords` | `FUN_7b693720`→`FUN_7b6924d0`（`+0x24`） | `keywords` | 5 (`0x6f1a2113`) / `tags` |
| `+0x3c` | `get_HyperlinkBase` | `FUN_7b693640`→`FUN_7b692520`（`+0x2c`） | `hyperlink_base` | 6 (`0x6f1a2133`) / `hyperlink` |
| `+0x4c` | `get_Credits` | `FUN_7b6925c0`（`+0x30`） | `credits` | 7 (`0x6f1a2153`) / `credits` |
| `+0x5c` | `get_Name` | `FUN_7b692660`（`+0x38`） | `path` 为空返回空；否则 `_wsplitpath` 的 `fname`（无扩展名） | 8 (`0x6f1a2173`) / `name` |
| `+0x60` | `get_Path` | `FUN_7b6926e0`（`+0x38`） | `path` | 9 (`0x6f1a2193`) / `path` |
| `+0x64` | `get_Folder` | `FUN_7b692730`（`+0x38`） | `path` 为空返回空；否则 `_wsplitpath` 的 `drive + dir` | 10 (`0x6f1a21b3`) / `folder` |

### 2. 空值默认占位与 `emptyStr` 替换行为

证据来源：`DynamicText.dll` `10.1.0.3035` 原始机器码反汇编与 PE 资源表。

- 单标签 `FUN_6f1a37a0`（`0x6f1a38b2..0x6f1a3a50`）：
  - 调用 provider 的 `get_Text`（`vtable[+0x18]`），用 `OLEAUT32!SysStringLen`
    （IAT `0x6f1b023c`）判断返回串非空。
  - 非空时按 `newLine`（`"\r\n"`）、`preStr`、返回值、`postStr` 拼接。
  - 为空或 `NULL` 时跳转至 `0x6f1a3a02`，调用 `FUN_6f1a2c90(tag, L"emptyStr")`
    （不区分大小写子串查找）：
    - 存在 `emptyStr`：直接调用 `FUN_6f1a1370(tag, out, L"emptyStr", 0)` 返回其属性值
      （不附加 `newLine`/`preStr`/`postStr`）。
    - 不存在 `emptyStr`：用 `AfCore!String::String(const wchar_t*, ulong)`
      （IAT `0x6f1b00f0`）传入 `0x6f1b04dc`（`0x00000000`），返回空串 `""`。
- 整段文本 `FUN_6f1a3570`（`0x6f1a3600..0x6f1a36bc`）：
  - 拼接结果为空且全文不含 `emptyStr`（且 `get_EditMode` `vtable[+0x30]` 不返回 `2`）时，
    加载 `DynamicText.dll` 字符串资源 `0x1af7`（lang `1033`）：`"[empty]"`。

实现更新：`src/mapping/dynamic_text_document.rs` 接入 `summary`、`description`、
`name`、`folder` 与单标签 `emptyStr`/空串规则；`src/mapping/dynamic_text.rs`
在存在已求值的 `document` 标签且全文拼接为空、不含 `emptyStr` 时输出 `"[empty]"`。
`/Metadata` 布局本身缺失 `credits`/`path` 字段时仍保守保留标签并诊断。
`preStr`/`postStr`/`newLine` 暂未接入。未在 ArcMap 10.1 或 QGIS 界面目视验收。

### 3. `servicelayercredits` / `attribution` 来源取证

证据来源：`temp/fl-envelope/desktop/` 中经 SHA-256 与 PE 版本资源核实的 ArcMap
`10.1.0.3035` 原生 DLL：

- `DynamicText.dll`（SHA-256 `a1c4a981…`，`ImageBase = 0x6f1a0000`）：
  `0x6f1a2383..0x6f1a23da`（switch case `0x11`）识别 `"servicelayercredits"`
  （`0x6f1b0694`）和 `"attribution"`（`0x6f1b06bc`），读取 `layerNameSeparator`、
  `showLayerNames`、`separator`，经 `0x6f1a2730` 在 `0x6f1a281a` 调用
  `MapLib.dll!GetServiceLayerCredits`。
- `MapLib.dll`（SHA-256 `c5f2e3dc…`，`ImageBase = 0x797f0000`）：
  `0x79844310` 枚举布局内所有 `IMap`，按图层可见性、当前范围 `IEnvelope*` 与比例尺
  `double` 逐层调用 `LayerLib.dll!ExtensionHelper::GetCopyrightText`。
- `LayerLib.dll`（SHA-256 `55514f05…`，`ImageBase = 0x78690000`）：
  `0x786c2500` 主分支查询接口 `{79018d65-52be-4831-8245-460b1af9a169}` 的虚表
  `+0xc` 获取运行期动态版权文本；回退分支查询接口
  `{bb6a78ca-9c28-4f75-899f-dff65174082c}` 遍历图层扩展的 `IPropertySet` 查找
  `"CopyrightText"`（`0x78720fec`、`VT_BSTR`）。

结论：MXD `/Metadata` 与 `/PageLayout` 中无 `servicelayercredits` / `attribution`
的文档级静态字段（与 `/Metadata` 的 `credits` 无关）。扫描
`temp/arcmap101-media-streams/` 与 `temp/arcmap108-media-streams/` 均未命中 UTF-16LE
`"CopyrightText"`（0 命中）。继续保留原标签并输出诊断。未解决项：上述两个 IID 在
10.1 `*.olb` 中尚未查到接口名；尚未做 ArcMap 10.1 运行时取证。
