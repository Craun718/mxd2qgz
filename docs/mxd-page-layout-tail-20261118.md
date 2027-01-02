# PageLayout 对象尾段与 GroupElement（ArcMap 10.1）

本轮使用 PE32 x86、版本资源 10.1.0.3035 的 PageLayout.dll、GraphicElements.dll 和 CartoConverter.dll。PageLayout.dll 采用已有 Ghidra 导出并用 `objdump` 复核（SHA-256 `ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f`）；GraphicElements.dll（`f24451c8bf25cce7c1906ea67e5fa3ce351b8f9918c6ddcd2a40083151f77ae9`）和本轮从 Desktop/Setup1.cab 补提取的 CartoConverter.dll（`5982306cbe6564505a3c37b240e0ea75d5255c13b10865880938c2e051c1f264`）用注册表、RTTI、虚表、导入和原始指令交叉核对。下列地址是静态映像 VA。

| 顺序 | 10.1 原生依据 | 已接入 |
| --- | --- | --- |
| PageLayout 元素循环之后的五个对象 | PageLayout Load `0x7b6e4e30`（虚表 `0x7b71fa34`），Save `0x7b6e6a00`：按顺序请求 IPage、IRulerSettings、ISnapGrid、两次辅助线接口 | Page、RulerSettings、SnapGrid、SnapGuides 两槽，继续用当前引用表 |
| Page | CLSID `{DD94D76F-836D-11D0-87EC-080009EC732A}`；GetClassID `0x7b6aaea0`；Load thunk `0x7b6b11a0` 到 `0x7b6aaee0`，Save `0x7b6ab2f0` | v0..1 的纸张编号、方向、两个尺寸 double、范围、原始标量、颜色、边框和背景；仅保留存盘值，不模拟打印机环境导致的原生重算 |
| 标尺与捕捉 | RulerSettings Load `0x7b6f7530`，SnapGrid `0x7b6fac00`，SnapGuides `0x7b6fb590`；PageLayout 通过 `0x7b6ce300/0x7b6ce050` 获取 GraphicSnapEnvironment，再经 IPersistStream +0x14 直读 `0x7b6f9880` | 标尺间距、网格间距、辅助线、捕捉容差和两个 GUID 集合。直接委派无对象头；两个集合是裸 GUID，不能登记 ObjectStream 键 |
| 关联地图及视图标量 | PageLayout Load 后续 IMap 槽、short×4、一个 WKSEnvelope、四个 double；后者经 XMin/YMin/Width/Height 设置器写入布局范围；版本门依次为 2、3、4、5、6、8、9 | IMap 空槽、已确认的 Map 回引或已完整读出的新 Map；视图范围、版面位置及宽高、版本标量按流内值保留 |
| 版本 ≥10 布局扩展 | PageLayout 调 ExtensionHelper；条目为 int64 体长、CLSID、体，无 ObjectStream 对象键。CartoConverter 的 MapOptimizationLayoutExtension GetClassID `0x6ccc0760`，虚表 `0x6cd77b34` 的 Load `0x6ccc0de0` 调 MappingCoreLib::LoadResults，再按 v2..6 读字符串、标量及对象槽 | 读取已核实的准备结果和连接名，核对声明体长；未知扩展保留有界原始体 |
| 版本 ≥11 摘要、12/13 旧分支、13/15 元素数组 | Load `0x7b6e4e30` 后半段：ExtraSafe 槽、仅 v12/v13 的两个 double、v13 起的 LONG 和逐元素 LONG 列表，v15 继续用同一计数读取 IEnvelope 槽与 double | ExtraSafe 支持空槽和已核实的 PageIndex 对象体及回引；两个数组按原生顺序且计数必须与元素列表相合 |
| 布局对象之外的流尾 | 文档读函数 `0x7b708d00` 在 ObjectStream +0x44 返回后用当前 IStream +0x0c 再读 2 字节。非零走辅助 `0x7b70e800`、IPaper 和 IID `{2AB49820-9406-11D0-87EF-080009EC732A}` 的 IPrinter | 读取打印设置标记及非零分支，支持范围见下文。独立于 PageLayout 对象体 |

GraphicElements.dll 的 GroupElement CLSID `{803577D2-F8A3-11D0-83AF-080009B996CC}` 由 GetClassID `0x75035e80` 与持久化虚表 `0x7506f770` 对位。Load `0x75035ef0` 先读 v0..3、委派 ElementProperties Load、读取计数及普通 IElement 对象列表；v3 还读取 IGeometry（IID 地址 `0x7506fae4`），最后无条件委派 BaseFrameElement Load（IAT `0x7506e260`）。已支持当前布局宿主中的嵌套组、矩形和通用元素，设递归上限并在有界体失败时回退整个组，避免登记未确认的子键。

66 份 10.1 安装介质工程均从 `/Maps` 顺序读到 `/PageLayout` 并完全消费其流：布局架构版本为 v9 三份、v10 三十四份、v14 十一份、v15 十八份，亦与保存版本表 `0x7b71c840` 的 `[7,9,9,10,14,15]` 相符。所有 66 份的对象体之后均是零打印标记。SDK LinearRef 的对象体在 `/PageLayout:0x48c` 结束；仓库参考工程在 `0xb15` 的 ExtraSafe 包装内读出 GroupElement 键 2208、两个子元素及 Polygon 几何，七个布局元素之后继续读取 PageLayout 对象尾部至 `0x1c62`，打印标记至 `0x1c64`。参考工程的其他未解数据（如 `/Maps` 中的有界栅格素材）仍按原样保留。

合成测试覆盖 v0..15 的尾部版本门、逐字节截断回退、计数不一致、引用表一致性和无法解析的非零打印设置内容保留。未遇到的扩展类、非空摘要槽和其他文档流仍待研究。旧版普通元素列表见下节。未在 ArcMap 10.1 或 QGIS 中人工打开验证。

## 非空打印设置

复用 PageLayout.dll `0x7b708d00` 的现有伪代码，检查其 PE 常量，并用 objdump、PyGhidra 补导 PrintOut.dll 和 ArcPressPlugin.dll 持久化入口。三文件 PE 均为 x86，资源中的 FileVersion 和 ProductVersion 均为 `10.1.0.3035`。

| 模块 | SHA-256 |
| --- | --- |
| PageLayout.dll | `ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f` |
| PrintOut.dll | `ff9bdbf31a6d4c06573fa37e2da529217a93fec44c9715458bbaf1b4ac9a5bde` |
| ArcPressPlugin.dll | `547cbef6e256f78af2ed3518f534848039a6212600071cc11b3ea662226ca9a3` |

分流 `/PageLayout` 的标记非零时，`0x7b709518` 创建 `Paper`。`0x7b7207ec` 的原始字节 `63 4e 8c e2 55 3f d1 11 88 5e 00 00 f8 78 08 ee` 对应 CLSID `{E28C4E63-3F55-11D1-885E-0000F87808EE}`，`0x7b721678` 的 IPaper IID 为 `{387BC1D1-3F54-11D1-885E-0000F87808EE}`，两者与类型库及 PrintOut.dll 一致。`0x7b709526` 经 `0x7b70ea90 → 0x7b70ed00` 查询标准 IPersistStream，`0x7b709549` 直接调用 `+0x14` Load，纸张前无 CLSID 或键。`0x7b7095af` 才通过同一 ObjectStream 的 `+0x44` 读取带头的 IPrinter 槽。单流 `Mx Document` 的 `0x7b709105` 分支改走有对象头的 IPaper，属于另一宿主。

| 类 | 虚表及入口 | 持久化字段 |
| --- | --- | --- |
| Paper | IPersistStream `0x7bce0e20`；GetClassID `0x7bcd63f0`；Load `0x7bcd6c00`；Save `0x7bcd7070` | u16 版本 ≤3。v2 起有语言标识及 AfCore String 打印机描述。随后是 u32 长度加 DEVNAMES 字节，再是 u32 DEVMODE 分配大小和可选正文。v3 非空由 `0x7bcd6720` 读取 220 个固定成员字节，加 `dmDriverExtra`（`+0x46` 的 u16）个驱动字节，写侧 `0x7bcd71ce → 0x7bcd6430` 对位。 |
| EmfPrinter `{AE064D01-D6CE-11D0-867A-0000F8751720}` | IPersistStream `0x7bce073c`；GetClassID `0x7bcd1ce0`；Load `0x7bcd1d20`；Save `0x7bcd1d60` | 一个 u16 版本，最大 1。 |
| PsPrinter `{E28C4E61-3F55-11D1-885E-0000F87808EE}` | IPersistStream `0x7bce14ec`；GetClassID `0x7bcd7910`；Load 同 EmfPrinter；Save `0x7bcd8f30` | 一个 u16 版本，最大 1。 |
| ArcPressPrinter `{9E1B5153-1CA8-42B6-A7E0-4B215DAEA956}` | IPersistStream `0x1000e878`；GetClassID `0x10002130`；Load `0x10002180`；Save `0x100024f0` | u16 版本 ≤2、AfCore String、short、一个字节、AfCore BSTR 形式的驱动类字符串。v2 在 `0x100023a6` 读取 LONG 长度和驱动数据，三个版本均以五个 LONG 和一个字节收尾。 |

### 旧版 Paper 的分流读取

复用现有 PageLayout 和 SystemCore 反编译，补核对 PrintOut 原始指令及 Ghidra 函数 `0x7bcd6720`。SystemCore.dll 为 x86 `10.1.0.3035`，SHA-256 `f63cf9494acc155df7fa6ffcfc388f867b76ed005eac074f67161b3f7de3ad1a`。

- PageLayout 在 `0x7b708d99` 用 CLSID `{043731D0-A7CF-11D1-8BD1-080009EE4E41}` 新建 ObjectStream。SystemCore 构造函数 `0x7ffcf030` 将版本文本初始化为空字符串，切换底流的 `0x7ffcf7a0` 只替换底流引用。分流打开链将该对象连接到 DrawingDefaults、Maps 与 PageLayout，并于 `0x7b709549` 将其作为 IStream 传给 Paper。该分流链未从 `/Version` 设置此实例的版本文本。
- PrintOut `0x7bcd675e` 查询 IObjectStream，`0x7bcd6782` 调用 `+0x50` 取版本文本（SystemCore `0x7ffd0500`）。在空文本下，Paper v0–v3 均读 220 字节的连续固定成员，再读 `dmDriverExtra` 字节。原生写入内存的驱动数据起点为 `dmSize`（`0x7bcd6bb2..0x7bcd6bc1`）。声明值是分配大小，须容纳固定成员和 `dmSize + dmDriverExtra`；流中的数据固定紧接在 220 字节后，两种长度分别核对。
- 若其他宿主显式将 IObjectStream 版本文本设为 `9.0`，v0–v2 省读内存偏移 `+0xb0` 的 DWORD（`0x7bcd6a1f`），v2 又多读一个 DWORD 到 `+0xc4`（`0x7bcd6b05`）。因此该宿主 v0/v1 固定体为 216 字节，v2 长度仍为 220 字节但字段对位不同。此分支的实档宿主尚未核实。写侧 `Paper::Save` 对文档索引 0（对象版本表 `[2, 3]`）直接写整块内存（`0x7bcd71c3`）。该写法接线见下节。
- 72 份安装介质类型库公开的 IPrinter 类为 EmfPrinter、PsPrinter、ArcPressPrinter，均已接入表中的 Load 布局。ArcPress `0x100024f0` 写固定类版本 2，却只在文档索引 >1 时写驱动段。旧写侧接线见下节。

构造测试验证三类打印机、Paper v0–v3 的空及非空 DEVMODE、空/非空打印机、两种字符串编码、驱动数据与后继对象对位，以及短读和长度异常时保留原始打印设置尾段。既有 66 份 10.1 介质工程和参考工程的打印标记均为零，尚未取得非空设置的实档验证，也未在 ArcMap 或 QGIS 中人工检查这些变体。

### 旧保存索引的纸张及 ArcPressPrinter

复用 ArcMap.exe 的保存入口 `0x466fb0` 反编译，对原始指令补查。映像为 x86
`10.1.0.3035`，SHA-256 `1fb79eee6b442bd61c44dd3d0864ddfff06b1df882ddc59fb87380bb3ec5af97`。

- ArcMap `0x467428` 取文档保存索引，`0x46743d` 查询同一个 ObjectStream 的
  IDocumentVersion，`0x467474` 写入索引。SystemCore 的 `0x7ffd0610 / 0x7ffd0630`
  写读同一内存字段。ArcMap `0x467508..` 按此索引选择 `/Version` 文本资源，
  又在 `0x467664` 以相同索引选择 short 映射表 `0x54bfb4`。
- ArcMap `0x469b3c` 创建 `/PageLayout`，切换同一 ObjectStream 并在
  `0x469c9c` 保存布局。布局对象读写版本表的索引 0、1 分别为 v7、v9。
  `0x469e32..0x469e66` 写 0 或 1 打印标记，非零时 `0x46a055` 直接委派
  Paper 的 Save，`0x46a0fd` 再保存带键的打印机对象。成功后 `0x46a26a`
  已开始创建下一条 `/View` 流。AfCore `0x68a7b640` 将打印机保存委派给
  SystemCore `0x7ffcf7e0`，后者把同一 ObjectStream 传入标准持久化 Save。
- 因此 ArcMap 10.1 按 8.3 保存时，Paper v2 的非空 DEVMODE 以声明的分配长度
  原样写盘，包含可能存在的尾部填充。按 8.3 或 9.0 保存时，ArcPress v2 依
  `0x10002528` 取得的文档索引省略整个驱动段，BSTR 后立即写五个 LONG 和
  一个字节。该形式符合保存端证据。10.1 的 ArcPress Load 仍按类版本读取驱动段。
- Rust 的 `parse` 复用 `/Version` 识别结果。仅在版本文本及 short 成对命中
  8.3 或 9.0、同时布局版本与打印标记匹配上述写端时，启用对应旧写法。
  ArcPress 的旧短体还需恰好到达流尾。其他上下文沿用标准 Load 布局，截断时仍保留
  打印设置尾段。通过合成 OLE 文件验证了命令行接线，并测试了匹配和不匹配的版本、
  原样分配块的字节保留及后续打印机对位。旧版的真实非空打印设置及 ArcMap/QGIS
  人工核验仍缺。

## v0–v6 的普通页面元素

使用现有 PageLayout.dll x86 `10.1.0.3035` 的 Load `0x7b6e4e30` 导出，并用
objdump 核对。版本门 `0x7b6e4f02` 在 v0–v6 进入 AfCore `LoadObject`
调用 `0x7b6e4f25`，v7–v15 则走 `0x7b6e4f9e` 的 ExtraSafeReadObject。
两条路径都请求 `0x7b71fcc4` 的 IElement
`{9B001319-9ED7-11D0-859E-0800091A2A72}`，读取顺序均为声明计数次元素。
分流入口沿用此前 `/Maps` 的 ObjectStream 键表。

两个入口共用已支持的元素类分派。普通对象头直接读取，随后按该类的持久化体确定
结束位置。遇到未知、嵌套未完或截断的对象，回退到该元素头并保留后续字节。ExtraSafe
仍校验整个声明区间被消费。测试用参考工程 `/Maps` 与构造的 v6 `/PageLayout` 验证
MapFrame 的跨流回引、同流回引、空槽、布局尾段和失败时保留原始字节。

10.8 介质的 `calibrate.mxd`（SHA-256
`f883510f90d05a01c4ae152aa008a74b14cab0e8469177b98ef7e3b40fc533b4`）的 `/Version`
原文为 `8.1`。以其原始 `/PageLayout` 配合空 `/Maps` 隔离检查，v6 声明的 13 个
普通对象读完 12 个，止于末项 MapFrame 的起点 `0x22da6`。该对象内的 IMap 槽
`0x22dbc` 与真实 `/Maps` 根唯一对象的 Map 类标识及键 31 一致。CLI 的整档
读取仍先在真实 `/Maps:0x52` 的 Map v19 旧列表停下，因此尚未在真实跨流会话中
读完该布局，也未在 ArcMap 或 QGIS 中人工验证。


旧列表及 [Map v19 尾段](mxd-terra-round9-old.md#双列表接线与-map-v19v22-尾段)
接入后，整档从 `/Maps:0x4db` 的根尾转入 `/PageLayout`。最后一个地图框的 Polygon
在 `0x22e0c` 声明 148 字节，其中二维记录为 128 字节，余下 20 字节仍在记录区间内。
Geometry.dll `0x7192db20` 先按声明长度读完整缓冲，再调用共享二维记录解码，
下一个 ISpatialReference 槽从 `0x22ea4` 开始。Rust 的 Polyline/Polygon
读取器校验最小记录长度、保留多出的字节，并从声明边界读空间参考。
整档验证读完 13/13 个布局元素，最后一个 MapFrame 回引真实 /Maps 的键 31，
布局对象至 `0x23123`，随后读完零打印标记。

## GroupElement 内嵌 MapFrame

10.1.0.3035 的 GraphicElements.dll（SHA-256
`f24451c8bf25cce7c1906ea67e5fa3ce351b8f9918c6ddcd2a40083151f77ae9`）
在 GroupElement Load `0x75035ef0` 的 `0x75035f66..0x75035f6c`
用普通 LoadObject 读取 IElement，IID 为 `9B001319-9ED7-11D0-859E-0800091A2A72`。
MapFrame 的类与持久化链沿用 [MapFrame 对象体](mxd-map-frame-body-20261118.md)
的 MapElements.dll 证据。组内读取使用同一 MapFrame 对象体读取器和跨流键表，
地图框前无额外 ExtraSafe 包装。截断、未知对象或非根 Map 回引时回滚整组。

SDK .NET 的 PrintMultiPage（`/Version` 文本 9.4，PageLayout 架构 v14）在
`/PageLayout:0x1e` 有一个 ExtraSafe 元素。组对象头位于 `0x26`，键 51，
共七个子元素，其中 `0x1fc24` 是 MapFrame v4（键 71）。
其 IMap 槽 `0x1fc3a` 指向 `/Maps` 的根 Map 键 29，布局读取到
`0x3fc10` 流尾。替换为同会话内基本图形层的键 30 时，读取器在
组包装起点 `0x1e` 停止。构造用例还验证组内地图框可被后续页面元素回引，
及子体截断时整组不提交。ArcMap 与 QGIS 人工验收未执行。

### Yellowstone 的短 DEVMODE 体

10.1 SDK Java 的 Yellowstone 使用 `/Version` 文本 9.0、short 10，
布局 v7、打印标记 1、Paper v2。对象体从 `/PageLayout:0x406` 起，
DEVMODE 数据自 `0x4be` 起，声明分配长度 1172、dmSize 220、
dmDriverExtra 952。按 220 字节固定体计算会落到 `0x952`。按
212 字节固定体加 952 字节计算，后接 `0x94a` 的原生 EmfPrinter 类标识、
对象键 164 与版本 1，结束于流尾 `0x960`。

用 objdump 复核 10.1.0.3035 的 x86 PrintOut.dll（SHA-256
`ff9bdbf31a6d4c06573fa37e2da529217a93fec44c9715458bbaf1b4ac9a5bde`）。
`0x7bcd6720` 的版本文本比较常量 `0x7bce0ce8` 确为 9.0；
该分支对 v2 在 `0x7bcd6a24` 跳过一个 DWORD，又在 `0x7bcd6b05`
后补读一个 DWORD。样本的短体写出来源仍待定位。

读取器在标准规则失败后，仅在上述版本和标记组合下尝试已观察到的
212 字节布局。只有完整读出流尾的 EmfPrinter v1 才提交游标和对象键。
构造测试覆盖短体、缺少版本上下文、截断和流尾附加字节。通过 `parse`
命令验证 Yellowstone 的布局到达流尾。ArcMap 10.1 和 QGIS 尚未人工核验。

Java SDK 的两份实档已加入按需运行的测试。Yellowstone
（SHA-256 `05ff0f36d97048eef5f241659664a57e24b3ce822212205ad0bbdbf9a6307e73`）
校验 Paper v2 的原始 DEVMODE 区间及 EmfPrinter 键 164。
YellowstoneGDB
（SHA-256 `f758b58fbad9275bd4a9491f2d3ae424d70cb85a7df674247bfe3739fc49ee89`）
校验 Paper v3 及打印设置结束于 `0x1296`。两份工程均从
`/Version`、`/Maps`、`/PageLayout` 入口验证，布局无未解析区间。
这两份工程仍缺显式设置 ObjectStream 版本文本为 9.0 的运行期证据。

### 10.1 介质非空打印设置复核

用 `mxd2qgz parse` 复跑 10.1 Desktop 与两套 SDK 介质中本地已
提取的 110 个 MXD 路径。按路径计数，保留同内容的不同提取件。
所有命令均成功返回，108 个布局完整消费。两份 `mole_data` 在
/Maps 的逐图层遮罩阶段停止，布局保留原始字节。

对打印标记为 1 的 17 条布局，再通过
`parse_mxd_streams_10_1_with_version` 检查纸张和打印机字段。
17 条均读出 EmfPrinter，且打印设置结束偏移等于 /PageLayout
长度。Yellowstone 是唯一 Paper v2（/Version 9.0 / short 10），
其余 16 条 Paper v3 的 DEVMODE 实际字节数等于声明长度，
范围为 364–7640。Paper v3 的头部组合包括 9.0 / 13、
9.2 / 14、9.3 / 16、9.4 / 18 和 10.0 / 18。
这些头部组合反映档案内容，显式设置 ObjectStream 版本文本为
9.0 的运行期证据、PostScript/ArcPress/打印机回引实档仍待补充。
ArcMap/QGIS 人工验收未执行。

### 分流 IPrinter 回引

PageLayout.dll 10.1.0.3035 的 `0x7b7095af` 通过共享
ObjectStream 请求 IPrinter。SystemCore.dll 同版本的 `0x7ffd0063`
按键找到登记实例后查询接口。因此分流读取器用登记类校验 IPrinter
回引。构造测试覆盖引用头与登记类不同但接口匹配时的读取边界，
以及错引 Map 时的游标和对象键回滚。真实 IPrinter 回引宿主待验证。

### 打印设置对象的版本比较与实档检索

对前述 10.1.0.3035 PE32 映像补查 objdump 指令。PrintOut.dll
的 Paper 在 `0x7bcd6c34 / 0x7bcd6c39` 以 `cmpw / jbe` 接受
无符号版本 0–3；EmfPrinter 和 PsPrinter 共用入口在
`0x7bcd1d4d / 0x7bcd1d51` 以低 16 位比较的借位标志拒绝版本大于 1。
ArcPressPlugin.dll（SHA-256
`547cbef6e256f78af2ed3518f534848039a6212600071cc11b3ea662226ca9a3`）
的 `0x100021c1 / 0x100021c7` 同样以无符号比较接受 0–2，
`0x10002382 / 0x1000238e` 跳过 v0/v1 的驱动段。Rust 的原有
无符号读取规则与上述指令一致，构造测试补验高位值拒绝及打印设置回滚。

从本地 `temp/` 下按 SHA-256 去重后的 142 份 OLE MXD/MXT
提取到 140 条 `/PageLayout` 流。扫描 PsPrinter 和 ArcPressPrinter
的 CLSID 内存序，两类均无命中。此检索限于可提取的分流布局。
两类打印机的真实宿主和 ArcMap 人工验证仍待补充。

### 布局元素的非正计数

PageLayout.dll 10.1.0.3035 的 Load `0x7b6e4e30` 在
`0x7b6e4eee / 0x7b6e4ef1` 以有符号比较判断循环下标是否
达到元素计数。下标从零开始，非正计数直接进入对象尾段。
读取器保留有符号声明值并只在正值时读取元素，版本门仍按
`0x7b6e4e70` 的零扩展值判断。合成 v6 通过分流入口验证
负计数后的对象尾段和打印设置标记。真实负计数工程尚未验证。

### 旧版布局元素错引 Map

PageLayout.dll 10.1.0.3035 的 `0x7b6e4f25` 在 v0–v6
调用普通 LoadObject 请求 IElement。SystemCore.dll 同版本
`0x7ffd0063` 向登记实例查询接口后交还 S_OK。Map 的 IElement
输出为空。PageLayout 的 `0x7b6dcfd0` 跳过空元素的接口调用，
`0x7b6c9540` 构造 SuperElement 时调用 `0x7b6c9720`，该函数
允许保存空内部指针。随后 `0x7b6eead0` 插入该包装，循环继续。
因此原先在此槽停止的 Rust 处理已改为保留未解析的回引信息并接续。
测试使用参考工程的 `/Maps` 和构造布局，验证下一元素与布局尾段。
真实错引工程及 ArcMap 人工验证仍待补充。

### ExtraSafe 元素占位恢复

PageLayout.dll 10.1.0.3035 在 `0x7b6e4f9e` 加载 ExtraSafe IElement，
并在返回值非零或 IsValidElement 失败时转到 `0x7b6e4fd0`。
`0x7b71fd64` 的 CLSID 为 `{EC5114AF-4933-4629-91DE-A1C073E400C9}`，
与同版本 GraphicElements.dll 中 PlaceholderElement 的 GetClassID
`0x75053de0` 一致。占位对象接收当前流和包装起点，其虚表入口
`0x75071f0c` 指向 `0x75055050`。此函数回到包装起点，复制 8 字节
前缀及对象字节，并在 `0x75055171–0x7505518b` 将流定位到包装结束。
AfCore 对应读写器的低高字运算佐证前缀是单个 64 位长度。

当受支持的包装内只有一个指向已确认 Map 的回引头时，该键已有实例，
IElement 查询失败不会引入新对象键。读取器在 v7–v15 保存包装原始字节，
通过常规解析入口报告占位并继续读取下一个元素。测试使用参考工程
的 `/Maps` 配合构造布局，覆盖错引后读取下一元素、读完布局尾段及截断回滚。
未知新对象可能已改变原生键表，其恢复及实际占位工程仍待验证。
未做 ArcMap 人工验证。

#### 零长度包装

AfCore.dll 10.1.0.3035 在 `0x68a7be89–0x68a7be95` 对完整的零长度
前缀返回 S_FALSE，PageLayout.dll 的 `0x7b6e4fae` 据此进入占位路径。
同版本 GraphicElements.dll 的 `0x75054e9b–0x75054e9e` 对零长度
直接跳过类标识和版本探读，复制和重定位仍按前缀起点加 8 字节完成。
Rust 记录这 8 字节的占位包装并接续，不向共享键表登记空槽。
v7–v15 的构造布局验证后一元素、布局尾段和截断前缀。
真实零长度包装及 ArcMap 人工验收待补充。

#### 包装内的空对象头

SystemCore.dll 10.1.0.3035 的 `0x7ffcff70` 对全零 CLSID
返回 S_FALSE 并保留空输出。即使调用包装将空输出归一为 S_OK，
PageLayout.dll 的 `0x7b6e4fc0` 仍用 IsValidElement 检查该指针。
该导入指向 LayerLib.dll 10.1.0.3035（SHA-256
`55514f054c9e4827d773cf1a9b9a83e7c41c483f73758965244625165f330e02`）
的 `0x786bd090`，空指针在 `0x786bd173` 跳到
`0x786bd1b3` 返回 false。宿主据此进入 PlaceholderElement 恢复。
GraphicElements.dll 的 `0x75054ecd–0x75054ed4` 在全零 CLSID 时
跳过键与版本探读。构造测试覆盖 v7–v15 的完整 24 字节包装、
截断及之后的布局尾段。v0–v6 的普通空引用由原有测试覆盖。
真实实档与 ArcMap 人工验证待补充。

#### 空对象头之后的占位字节

用已对照摘要的 GraphicElements.dll 10.1.0.3035 补查 objdump。
`0x75054ed4` 在零 CLSID 时跳过键、类版本与类专用探读。
占位入口 `0x75055078–0x7505509f` 回到包装起点并重读长度，
`0x750550c3–0x75055130` 以长度加八为复制范围，
`0x75055171–0x7505518b` 将宿主流定位到包装末尾。因此即使
零 CLSID 后还有包装内字节，也可保留这些字节并接续布局。
构造输入覆盖恰好一个空头、带额外字节的空头及逐字节截断。
带此形态的实档与 ArcMap 人工验证仍待补充。

#### 已登记元素回引的声明边界

SystemCore.dll 10.1.0.3035 的 `0x7ffd0063–0x7ffd007d`
在读完键并命中登记表后查询接口，随即返回，无后续持久化体。
AfCore.dll 10.1.0.3035 的 `0x68a7bef3–0x68a7bf0f` 在
实际位置与 64 位声明长度计算出的终点不一致时按声明位置 Seek。
PageLayout.dll 主元素循环随后做 IsValidElement 检查并继续。
Rust 对登记类已经明确的地图框、装饰框、矩形及组元素回引记录额外
字节，按声明位置继续。合成装饰框测试覆盖回引、额外字节、
下一元素和截断回滚。未知登记类型、其他新对象的区间差异、
真实带尾字节的回引及 ArcMap 人工验证仍待补查。

装饰框等四类已有跨宿主登记类的证据。对已经完整从布局元素槽
读出的其他对象，Rust 也记录键，在同一 ObjectStream 会话中
沿用这一证据。新键随试读事务提交，避免声明范围校验失败时
传播元素判定。SystemCore 的 `0x7ffd0063–0x7ffd007d` 查询的是
键命中的实例，因此图片回归测试使用与首次登记不同的回引头 CLSID，
验证仍以该图片的已确认键处理尾字节。ArcMap 人工验证仍待补充。

### 布局扩展的有界续读

PageLayout.dll x86 10.1.0.3035（SHA-256
`ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f`）
在 `0x7b6e5f76` 调用 IAT `0x7b71c468` 的 LayerLib
`ExtensionHelper::LoadExtensions`。同版 LayerLib.dll（SHA-256
`55514f054c9e4827d773cf1a9b9a83e7c41c483f73758965244625165f330e02`）
的 `0x786c240f–0x786c2426` 在没有实例时将两个长度 LONG 传给
IStream::Seek，起点为当前位置。`0x786c23f4–0x786c23fe`
在有实例且长度为零时绕过 Load。`0x786c24b3–0x786c24bb`
按有符号计数迭代。

读取器保留零长度条目及未识别类的序号、CLSID 和有界原始体，再读
布局后续字段。构造测试覆盖未知类、零长度已知类、随后的优化扩展、
v11 槽和超限事务回滚。已识别优化扩展的非空准备结果和非空对象槽、
其他扩展类的字段及 ArcMap/QGIS 人工验收仍待验证。

#### 已实例化扩展的失败传播

用上述 10.1.0.3035 的 LayerLib.dll 和 PageLayout.dll 复核
objdump 指令。LayerLib `0x786c240b` 把原 IStream 交给
已实例化扩展的 IPersistStream::Load。返回值在 `0x786c2428`
保存，负 HRESULT 在 `0x786c2430` 跳到清理和返回路径。
成功后由 `0x786c247e` 将对象加入数组，再进入下一轮。
这条路径依赖扩展自行消费对象体，没有按声明长度重新定位。
按长度 Seek 的 `0x786c2426` 属于无可用实例的分支。

PageLayout 在 `0x7b6e5f76` 调 LoadExtensions 后，
`0x7b6e5f86` 仅让非负 HRESULT 继续读后续布局字段。
因此新增扩展类读取器时应保留失败传播。Rust 另以声明长度限制
读取区间并要求完整消费，使失配的体无法读入下一条扩展。
真实工程中扩展体长度失配的情况仍待验证。

### 优化扩展的 ArcGIS Server 连接名

CartoConverter.dll x86 10.1.0.3035（SHA-256
`5982306cbe6564505a3c37b240e0ea75d5255c13b10865880938c2e051c1f264`）
的 Load `0x6ccc0de0` 在 v3 起读取两个 LONG 后，将流和
`0x6cd7547c` 的 IID 传给 AfCore LoadObject（`0x6ccc0f91–0x6ccc0fa2`）。
10.1 介质 esriGISClient.olb（SHA-256
`8695beba425c46d252e43bd8469d52e2a88847acdb4cdeadc48ed838302cb067`）
将 `{298CCE6A-4D86-40EE-8F4A-BEBC419B9A4D}` 定名为
IAGSServerConnectionName，公开实现为 AGSServerConnectionName。
布局复用 [AGSClient 的连接名类体读取器](mxd-10.1-raster-layer-tail.md)，
沿用布局 ObjectStream 的引用表。构造测试覆盖新对象、第二条扩展的
回引、后续布局槽及整体截断回滚。非空准备结果、其他注册实现和
真实连接名布局宿主仍待取证。ArcMap/QGIS 人工验收未进行。

### 布局准备结果与 ConverterOption

MappingCoreLib.dll 10.1.0.3035 的反编译导出
`79b719a0.c`、`79b6fa20.c` 确认有符号结果计数、short 版本门、
两个 LONG 和转换选项槽。v1 随后读取 IUnknown 和 IMap，其他版本按
有符号个数读取 IUnknown。三处 IID 常量在 `0x79bfc284`、
`0x79bf51fc`、`0x79bfc274`。IUnknown 槽中的 FeatureLayer
曾在 [10.1 介质的 Basemap 宿主](mxd-round3-basemap-20261117.md) 实档中确认。

同版 CartoConverter.dll 在 QI `0x6ccc0029–0x6ccc0055` 将
`{0A22B09C-7BA4-4AA0-998A-48535DD07252}` 映射到类的 `+0x10`。
虚表 `0x6cd7760c` 的 RTTI `0x6cd9f02c` 定名 ConverterOption。
其持久化视图虚表 `0x6cd77634` 的 GetClassID `0x6ccbfe90` 返回
`{97314224-2DA2-4939-ACC5-DD7C0A7BFC8B}`，Load `0x6ccc01b0`
读取有符号版本（上限 1）、LONG 和 IPropertySet
（`0x6ccc021d–0x6ccc0229`，IID 在 `0x6cd74d8c`）。

布局读取器复用引用表及属性集读取器。构造测试核对 v1 固定槽、
v2 对象计数、转换选项新体和回引、后续布局槽及截断回滚。
v1 的新 Map、其他 IUnknown 实现及真实非空布局宿主仍待取证。
ArcMap/QGIS 人工验收未进行。

#### 准备结果中的 Map

MappingCoreLib::PersistedPrepareResult::Load `0x79b6fa20` 在 v1
的第二个固定对象槽请求 `0x79bfc274` 的
`{E6BDAA75-4D35-11D0-98BE-00805F7CED21}`。10.1 的
esriCarto 类型库将其定名为 IMap。v2 的 IUnknown 列表可装入
Map，10.1 介质 Africa.mxd 的 [Basemap 准备结果](mxd-basemap-continuation-20261118.md) 提供该类的宿主证据。
两个槽均复用普通 Map 读取器及图形嵌套深度限制。完成 Map 尾段后
才提交布局读事务。固定 IMap 槽的回引按登记实例类别校验。
构造输入覆盖两个槽的新 Map、跨结果回引和错误类回滚。
真实布局优化扩展中的 Map 及 ArcMap/QGIS 人工验收仍待验证。

#### 优化扩展的有符号版本门

同摘要 CartoConverter.dll 的 `0x6ccc0e0a–0x6ccc0e0f` 用
有符号 short 判断版本是否超过 6。`0x6ccc0e42–0x6ccc0e47`
用有符号比较决定是否进入 v2 字符串和后续字段。Rust 保留
原始 16 位版本值，负版本仍读取准备结果，随后结束扩展体。
构造测试用 `0xffff` 版本和负计数核对后续布局槽边界。
真实负版本扩展及 ArcMap/QGIS 人工验收仍待验证。

#### 布局类型槽的回引类判定

SystemCore.dll 10.1.0.3035 的 `0x7ffd0063–0x7ffd007d`
在键命中时直接向登记实例查询槽要求的接口。对已核实实现类的布局
类型槽，Rust 用登记类判定，并保留回引头中的原始 CLSID。
构造连接名扩展验证两种情况：回引头的 CLSID 与登记类不同但键
指向连接名时可以续读，回引头写成连接名但键指向 Page 时回滚。
真实布局中这种不一致的回引及 ArcMap/QGIS 人工验收仍待验证。

### PageLayout 尾段的新 Map 与回引

PageLayout.dll 10.1.0.3035 的 `0x7b6e5539` 将
`0x7b71feb4` 的 IMap IID `{E6BDAA75-4D35-11D0-98BE-00805F7CED21}`
交给普通 LoadObject。反编译导出 `PageLayout/7b6e4e30.c` 显示，
加载成功后先把 Map 传给布局，再继续读取 short 字段。
SystemCore 按对象键区分新体和回引。

读取器在新体处复用布局准备结果的 Map 解析入口，沿用同一引用表
及嵌套深度限制。回引用已确认的 Map 键校验，保留头中的原始类标识。
构造测试覆盖新 Map 和跨读取回引。SDK 中已核实
[尾段回引根 Map 的宿主](mxd-us-media-renderer-paragraph-20261118.md#无-mapframe-的-pagelayout-尾段回引)。
尾段首次定义 Map 的真实宿主和 ArcMap/QGIS 人工验收仍待验证。

### PageLayout v11 的 PageIndex 接口

PageLayout.dll 10.1.0.3035 在 `0x7b6e6027–0x7b6e6030`
将 `0x7b71ed78` 的私有 IID
`{61BA4639-9414-4964-9FF3-0241A5F8DC36}` 交给 ExtraSafeReadObject。
同模块 QI `0x7b6b33a0` 在 `0x7b6b33ad–0x7b6b33e5`
比较该 IID 并返回对象 +0x18。QI 所在虚表 `0x7b71ea78` 的
RTTI 描述符 `0x7b732b58` 定名 PageIndex，构造指令 `0x7b6b2ddd`
安装该表，并在 `0x7b6b2dfa` 安装 +0x18 接口表 `0x7b71ead4`。

构造指令 `0x7b6b2e2b` 同时安装持久化表 `0x7b71ec40`。
GetClassID thunk `0x7b6c6ba0` 委派 `0x7b6bdbb0`，返回
`{9384B302-16E4-4F27-A6A8-8C0C99F12579}`，与类工厂登记一致。
Load thunk `0x7b6c6b90` 跳转 `0x7b6bdbe0`。现有反编译
导出显示它读取版本、两个普通对象槽和字符串列表，随后还涉及
打开数据源、定长字段和额外对象槽。完整条件和子类体待继续对位。
当前读取器仍停在非空 v11 槽。真实 PageIndex 宿主及 ArcMap/QGIS
人工验收尚未验证。

#### PageIndex 的有界对象体

PageLayout.dll 10.1.0.3035 的 `0x7b6bdbe0` 及保存入口
`0x7b6be580` 对应版本、IMapFrame、IFeatureLayer、字符串列表、
LONG、32 字节定长字段、IUnknown 列表、LONG、IBorder、IShadow、
IBackground。v2 末尾再读一个 LONG。接口名由 10.1 类型库核对。
原生将读出的要素图层传给设置器后继续读字段，Rust 保留流内原值。

解析器在 ExtraSafe 声明范围内读取 PageIndex，沿用布局引用表。
IMapFrame 支持空和已确认回引，IFeatureLayer 支持普通 FeatureLayer，
IUnknown 列表支持空和回引，装饰槽沿用已核实类。构造输入核对
v2 尾字段及逐字节截断回滚。新建 MapFrame、其他类及真实数据驱动
页面工程仍待验证。ArcMap/QGIS 人工验收未执行。

#### PageIndex 首次定义的 MapFrame

PageIndex::Load `0x7b6bdbe0` 的首个普通对象槽请求 IMapFrame
（IID 位于 `0x7b71cfd4`）。当键首次出现时，读取器从原对象头
调用布局 MapFrame 读取器，沿用布局引用表和图形嵌套深度限制。
构造测试覆盖内联 MapFrame 及其内联 Map，核对两个键、PageIndex
后续字段和截断回滚。真实数据驱动页面工程仍待 ArcMap/QGIS 验收。

#### PageIndex 图层列表的 FeatureLayer

PageLayout.dll 10.1.0.3035 的 PageIndex Save `0x7b6be580`
枚举持久化视图相对 −0x70 的集合，经 SaveObject 写各项。
Load `0x7b6bdbe0` 按 IUnknown 读取各项。运行消费者
`0x7b6b3f30` 枚举完整对象 +0x84 的同一集合，经
`0x7b6c3d10` 调 `0x7b6c5110`。后者在 `0x7b6c5163`
请求 `0x7b71ef88` 的 IFeatureLayer IID
`{40A9E885-5533-11D0-98BE-00805F7CED21}`。上述路径由同版
反编译导出与 PE 指令共同核对。

Rust 在列表中接入新 FeatureLayer 并保留体和对象键。
构造输入验证紧随其后的回引、后续字段及截断回滚。其他类和真实
数据驱动页面宿主仍待验证，ArcMap/QGIS 人工验收未执行。

#### PageIndex 字符串计数的符号

PageLayout.dll 10.1.0.3035 的 `0x7b6bdd75–0x7b6bdd78`
以有符号比较判断从零开始的字符串索引是否达到声明计数。
非正计数直接到 `0x7b6bddee`，继续加载后续字段。
解析器保留计数原值。构造测试核对负计数、空字符串列表和紧随的
LONG 边界。真实负计数工程与原生运行结果仍待验证。

#### PageIndex 旧版模式值的换算

PageLayout.dll 10.1.0.3035 的构造指令 `0x7b6b2edc`、
`0x7b6b2ef6` 分别初始化完整对象 +0x68 为 0、+0x78 为 2。
Load `0x7b6bdbe0` 的 v0/v1 分支将流内旧枚举 0、1、2、3、4
依次换算为两字段的 `[0,2]`、`[0,0]`、`[0,1]`、`[1,2]`、
`[2,2]`，其他值保留原字段并沿用新对象默认值。v2 分别读入
两字段。解析结果保留原始字节并提供按默认实例的换算值。
构造测试覆盖 v0/v1 的所有分支和 v2 独立值。字段业务名和
真实工程中的 ArcMap/QGIS 人工验收仍待验证。

#### PageIndex 模式字段的访问与运行期回退

PageLayout.dll 10.1.0.3035 的 +0x18 私有接口表
`0x7b71ead4`，在 +0x3c/+0x40 使用 `0x7b6b5d20/0x7b6b5d00`
读写接口相对 +0x50，对应完整对象 +0x68。在 +0x4c/+0x50 使用
`0x7b6b5dc0/0x7b6b5da0` 读写接口相对 +0x60，对应完整对象
+0x78。紧邻的 `0x7b6b5e60/0x7b6b5e40` 访问接口相对
+0x68，即完整对象 +0x80。

运行方 `0x7b6b45c0` 先调用 `0x7b6b44a0` 检查六个记录字段，
再于 `0x7b6b461f–0x7b6b463c` 检查完整对象 +0x68 等于 2
且第五个字段槽为空时，将 +0x68 重置为 0。
该检查依赖运行期数据源字段。Rust 提供的换算值对应持久化分支，
两字段的正式业务名及实际工程中的运行效果仍待确认。

#### PageIndex 实档检索

用仓库 CLI 的 `extract` 对本地 `temp/` 和 `samples/` 下 142 份
按 SHA-256 去重的 OLE MXD/MXT 提取 `/PageLayout`，其中 140 份
可提取。扫描 PageIndex CLSID 的完整 16 字节磁盘序，没有命中。
该结果只覆盖本地样本中该类标识直接出现在该流的情形。仍需取得
带非空 PageIndex 的真实数据驱动页面工程，再核对对象边界、字段和
ArcMap 显示。本轮未运行 ArcMap/QGIS。

#### PageIndex 回引的包装边界

PageLayout.dll 10.1.0.3035 在 `0x7b6e6030` 通过
ExtraSafeReadObject 读取 PageIndex。沿用同版 SystemCore
`0x7ffd0063–0x7ffd007d` 的对象键查询，以及 AfCore
`0x68a7bef3–0x68a7bf0f` 的声明范围定位。对已登记的 PageIndex
回引，解析器保留回引头之后的包装字节，从声明终点续读。
构造测试覆盖头部 CLSID 与登记类不同且包装含额外字节的回引。
真实携带额外字节的 PageIndex 回引仍待取证。

错引其他已登记类时，AfCore `0x68a7beec–0x68a7bf15`
在处理声明终点后仍返回普通 LoadObject 的 HRESULT。
PageLayout 的调用分支检查负 HRESULT。构造回归将 PageIndex
包装改为指向已登记的 MapFrame，核对 Rust 拒绝该回引并回滚
布局尾段游标和引用表。


#### 连接名接口的公开实现范围

在 10.1 Desktop 介质可解析的 72 个 MSFT 类型库中，沿 coclass
接口表和接口继承链查找 `IAGSServerConnectionName`。在
esriGISClient 中确认 `IAGSServerConnectionName2` 和
`IAGSServerConnectionName3` 继承该接口，唯一声明的 coclass
为 `AGSServerConnectionName`，已由 Rust 读取器接入。
这次清点覆盖上述类型库声明。私有类或外部注册实现仍需另行取证，
真实布局内的连接名及原生运行结果仍待验证。

#### ConverterOption 的栅格模板属性集

10.1 Desktop 的 72 个 MSFT 类型库中，栅格
RasterFunctionTemplateArguments 类声明 IPropertySet；同版
FunctionRasterDB.dll 的
[持久化表与 Load thunk](mxd-10.1-image-server-rules.md) 确认其使用
BasicFunctionArguments 的对象体。ConverterOption 的属性集槽现可
读取这个类，并按登记类识别回引。构造布局覆盖新对象键及后继
准备结果。GenericLocatorStyle 的持久化分支、其他私有实现和真实
布局宿主仍待验证。XmlPropertySet 的独立持久化限制见
[原生接口查询](mxd-10.1-raster-layer-tail.md#xmlpropertyset-扩展候选)。

#### GenericLocatorStyle 的持久化接口边界

Geocoding.dll x86 10.1.0.3035（SHA-256
`e5dc7d6cf515b7c7e9fd9e0342780818d261c2762ebbd348c5c2fc318c71819c`）
中，RTTI `0x7154f570` 将主虚表 `0x714f6ffc` 对位到
GenericLocatorStyle。QI `0x713493d0` 在 `0x713494c9` 比较
IPropertySet IID，命中时返回完整对象 +0x54。局部比较表及回退
`0x714b83d0` 都没有匹配 IPersistStream 或 IPersistVariant。
回退的未命中路径在 `0x714b84bb–0x714b84c1` 清空输出并返回
E_NOINTERFACE。类的 CLSID 可由 `0x714f7348` 与工厂登记交叉核对。

因此 10.1 的普通 ObjectStream 不能通过这两个持久化接口读取
该内置类的新对象体，ConverterOption 保持现有分派。外部注册替代
实现和真实布局宿主仍待取证。

### 布局扩展的内置注册项检索

复用本页已核对身份的 PageLayout.dll 10.1.0.3035。Ghidra 导出的
Load `0x7b6e4e30` 与 `objdump` 指令一致：`0x7b6e5f4c`
取得布局对象的 `+0x1a4` 数组，`0x7b6e5f53` 清理旧值，
随后检查版本是否至少为 10，`0x7b6e5f76` 将同一数组交给
LayerLib::ExtensionHelper::LoadExtensions。Save `0x7b6e6a00`
的 Ghidra 导出也将该数组交给 SaveExtensions。这两个调用点
均不提供逐类白名单。

在 10.1 的 `esri.clsid.ecfg` 解包 XML（SHA-256
`71179ed661d9baa9366d603eb561141711ab0520b10c3c3a506a3f9003803e01`）
中，检索名称同时包含 Layout 和 Extension 的注册项，仅返回
CartoConverter 的 MapOptimizationLayoutExtension
`{6C29D89F-B7BA-4FB0-A88D-FEA77A03BA0E}`，其读取器已接入。
这个名称筛选无法排除采用其他命名的注册类或外部扩展，仍需从数组
写入路径或实际布局记录确定其他类标识。ArcMap/QGIS 人工验收未执行。

### IPageLayoutExtensions 的数组写入路径

在同一 PageLayout.dll 10.1.0.3035 中，构造函数 `0x7b6ccaf0`
于 `0x7b6cce51` 将 `IPageLayoutExtensions` 实现虚表
`0x7b71fa88` 安装在完整对象的 `+0x6c`。虚表的四个业务槽
依次是取数量 `0x7b6e9ce0`、按索引取对象 `0x7b6e9d10`、
添加 `0x7b6e9df0` 和按索引删除 `0x7b6e9d80`。

添加入口检查输入是否为空，随后在 `0x7b6e9e0f` 调用传入对象的
AddRef，并于 `0x7b6e9e20` 把该对象追加到接口基址 `+0x198`
的数组。该路径没有按 CLSID 分派，也没有查询其他接口。持久化
虚表 `0x7b71fa34` 安装在完整对象的 `+0x60`，其 Load
和 Save 的数组偏移为 `+0x1a4`。两条路径换算到完整对象均为
`+0x204`，因此外部调用可直接向序列化所用的数组添加对象。

证据来自既有 Ghidra 导出及 `objdump` 对构造指令、虚表和添加入口
的复核。其他实际写入的类及其对象体仍需逐类取证。ArcMap/QGIS
人工验收未执行。

### 布局扩展的写出接口筛选

用 `objdump` 复核本页所列 LayerLib.dll 10.1.0.3035。
`ExtensionHelper::SaveExtensions` `0x786c1cf0` 先扫描数组，
在 `0x786c1dca` 调用 `0x786ac4d0`。该帮助函数向对象请求
`0x7871fd28` 处的 IID `00000109-0000-0000-C000-000000000046`
（IPersistStream）。结果为空时从 `0x786c1de7` 跳到下一项。
因此 IPageLayoutExtensions 能添加的 IUnknown 范围大于写侧候选范围。

在写体阶段，`0x786c2133` 调用持久化虚表的 `+0x0c` 取
CLSID，`0x786c2172` 调用 `+0x18` 写对象体。此前还会按
目标流版本筛选写出实例：

- `0x786c2f70` 查询 `0x78721084` 处的 IID
  `C9E7A782-3DDC-411F-8A66-908C579F123D`（IDocumentVersionSupport）。
  `0x786c1e38` 调 `+0x0c` 查询版本支持。支持时在 `0x786c208b`
  将原对象加入待写数组，否则在 `0x786c1e66` 调 `+0x10`
  请求替代对象，并在 `0x786c1e89` 将返回对象交给持久化接口转换。
- 私有接口缺失时，`0x786c3020` 查询 `0x78721054` 处的 IID
  `BB75DA81-8DFE-4122-A9C2-86F07C539AD5`（IDocumentVersionSupportGEN）。
  GEN 缺失或报告支持时沿用原对象。不支持时在 `0x786c1f77`
  请求 VARIANT 替代对象，只接受 VT_UNKNOWN 或 VT_DISPATCH，
  且在 `0x786c1f96` 重新查询 IPersistStream。转换失败、
  类型不符或缺少持久化接口时，该分支不加入写出条目。

接口命名见 [AfCore 同版分派复核](mxd-simple-object-dispatch-20261118.md)。
实际布局中哪些扩展会返回替代类、替代体内容及 ArcMap/QGIS 人工验收仍待取证。

### 本地工程中的布局扩展类

扫描 `samples/` 和 `temp/` 中以 `.mxd` 结尾或带
MSI 文件名后缀的文件。271 个路径按 SHA-256 去重为 221 个内容，
其中 113 个有 CFB 文件头。临时探针读取 CFB 的 `/Maps`、
`/PageLayout` 和可用的 `/Version`，调用
`parse_mxd_streams_10_1_with_version`，汇总已解析的
`PageLayoutTail10_1` 扩展数组。

113 份 CFB 中，109 份返回布局尾部，两份未返回布局尾部，
两份缺少探针所需的命名流。已返回的尾部共记录 38 条
MapOptimizationLayoutExtension，未见其他类或不透明条目。
另 108 个内容不具备 CFB 文件头，未纳入此统计。结果只覆盖
解析器实际到达的布局尾部，其中没有可供识别其他扩展体的 CLSID。
未执行 ArcMap/QGIS 人工验收。

### 布局扩展的实例化与 Load 分派

在同版 LayerLib.dll 的 `ExtensionHelper::LoadExtensions`
`0x786c22e0` 中，`0x786c23e1` 将条目的 CLSID 传给
`0x786c2d70`。该函数于 `0x786c2d99` 调用 AfCreateInstance
请求 IUnknown（IID 位于 `0x7871ea38`），再于 `0x786c2dc6`
查询 IPersistStream（IID 位于 `0x7871fd28`）。未取得持久化接口
时，`0x786c2426` 按声明长度从当前位置跳过。因此即使 CLSID
可实例化，也可能走跳过分支。

取得 IPersistStream 且体长非零时，`0x786c240b` 将原 IStream
交给 Load，失败 HRESULT 由 `0x786c2430` 分派到退出路径。
该调用路径不创建受长度限制的子流。体长为零时绕过 Load，但仍可
在 `0x786c245b` 查询 IUnknown 并于 `0x786c247e` 加入布局数组。
Rust 按声明体长限制读取范围，以便检查对象体边界。尚未发现其他
实际写出的内置扩展类，ArcMap/QGIS 人工验收未执行。

### 布局扩展中的 PropertySet

在 32 位 Wine 中，通过 SystemCore 的类工厂创建空 PropertySet，
将它作为唯一元素传给 10.1.0.3035 LayerLib.dll 的
`ExtensionHelper::SaveExtensions`（`0x786c1cf0`，SHA-256
`55514f054c9e4827d773cf1a9b9a83e7c41c483f73758965244625165f330e02`）。
原生函数返回 S_OK，写出 34 字节：数量 1、体长 6、PropertySet CLSID，
以及版本 1 和计数 0。扩展头没有对象键。

Rust 在布局扩展的声明区间内复用 PropertySet 读取器，保留扩展索引，
并要求完整消费。用原生记录构造布局 v11 回归，验证后继槽、引用表和
体长截短时的回滚。

若属性值的 Variant 读取器报告尚未支持，Rust 保留整条有界扩展
的字节和索引，再继续读后继布局槽。构造回归先写一个可登记的
PropertySet 子对象，再写未知类，核对两个试读键均未泄漏。
截断在未知类对象头内时仍报错，回滚整个尾段。
真实工程中的 PropertySet 扩展和 ArcMap/QGIS
人工验收尚未验证。

### 布局扩展中的 UID

沿用 PropertySet 探针的同版 LayerLib.dll，在 32 位 Wine 中将
SystemCore 类工厂创建的 UID 交给 `ExtensionHelper::SaveExtensions`
（`0x786c1cf0`）。保存返回 S_OK 并写出 51 字节。扩展序列含一条记录，
声明体长 23，UID CLSID 后直接写入版本 1、标志、GUID 和末尾 int32。
本次探针后三个字段为空值。

Rust 与普通 UID 共用持久化字段读取器，保留扩展索引。
布局扩展头不使用 ObjectStream 键。构造回归验证原生字节、后继槽、
短体和声明范围内的多余字节。真实工程宿主及 ArcMap/QGIS 人工
验收仍待验证。

### 布局扩展中的 Envelope

沿用 32 位 Wine 保存探针，从 Geometry.dll 10.1.0.3035
（SHA-256 `c57d154f207ee249adc69136574cf274771370ff93a15eb0be5682ce828f0d47`）
类工厂创建空 Envelope，并将其作为唯一元素交给同版 LayerLib.dll
`ExtensionHelper::SaveExtensions`（`0x786c1cf0`）。保存返回 S_OK，
写出 82 字节，其中扩展计数为 1，体长为 54。Envelope CLSID 后
直接写出 v3、四个空范围的 double 位模式、零属性标志和空空间参考槽。

Rust 在声明范围内复用 Envelope 读取器并保留扩展索引。测试用探针
记录验证四个原始位模式、后继布局槽和短体回滚。真实布局中的
Envelope 扩展及 ArcMap/QGIS 人工验收仍待验证。

### 布局扩展中的 Point

同版 Geometry.dll 的 Point 类工厂
（CLSID `00A5CB41-52DA-11D0-A8F2-00608C85EDE5`）在 32 位 Wine
中返回 IPersistStream。将默认构造的 Point 单独交给同版
LayerLib.dll 的 SaveExtensions `0x786c1cf0`，返回 S_OK 并写出
70 字节。声明体长 42，CLSID 后依次为版本 2、形状长度 20、
形状类型 1、两个原始值为 `0xffefffffffffffff` 的坐标及空空间参考槽。
沿用 [Point 的持久化读取器](arcmap-10.1-geometry.md)，回归验证
原生字节、后继布局槽和短体回滚。真实 MXD 宿主及 ArcMap/QGIS
人工验收待验证。

### 布局扩展中的 Polyline、Polygon 和 Multipoint

沿用同版 Geometry.dll 与 LayerLib.dll 的 32 位 Wine 探针。
三个类工厂均提供 IPersistStream。分别作为唯一扩展调用
SaveExtensions `0x786c1cf0`，三次均返回 S_OK。CLSID 后
直接写入 v2 几何体，Polyline 和 Polygon 各 66 字节，
Multipoint 为 62 字节。三个形状记录分别为类型 3、5、8，
均含四个范围值、零计数和其后的空空间参考槽。

Rust 在声明区间内复用几何类分派，并保留原扩展索引。
回归将三份探针记录放入同一数组，核对后继布局槽及短体回滚。
真实 MXD 宿主及 ArcMap/QGIS 人工验收待验证。

### 布局扩展中的 GeometryBag

同版 Geometry.dll 与 LayerLib.dll 的 32 位 Wine 探针中，
以空 GeometryBag（CLSID `10B5F5C0-3781-11D2-BCC5-0000F875BCCE`）
调用 SaveExtensions `0x786c1cf0`，返回 S_OK 并写出 67 字节。
扩展无对象键，声明体长 39，依次为 short 版本 1、零计数、
空缓存几何、空空间参考及零标志字节。Rust 复用几何集合读取器。
回归验证探针记录、后继布局槽及短体回滚。

同一探针能从 MultiPatch 类工厂取得 IPersistStream，但保存
默认构造实例时在 Wine 中发生空地址读取异常。该类仍需有效的
几何实例或真实布局取证。GeometryBag 真实工程宿主及 ArcMap/QGIS
人工验收也待验证。

#### MultiPatch 探针的失败位置

追加一轮同版原生探针。先把构造的 v2、类型 `0x20` 记录
（一个三角带、三个 XYZ 点、空空间参考）交给 MultiPatch 的
IPersistStream::Load。Load 返回 S_OK，随后 SaveExtensions
仍在与默认实例相同的 Geometry.dll 模块偏移 `+0x10078a`
触发空地址读取。按 PE 基址 `0x717e0000` 还原到
`0x718e078a`，该指令解引用从 `[esi+0x188]` 载入的指针。
调用栈同时对位到 MultiPatch::Save 的 `0x718e4a08`，
即调用形状输出虚槽之后的位置。两次故障均发生在写出几何正文
之前，尚未得到可验证的扩展记录。该成员的初始化条件和真实布局
宿主仍待确认。

### 布局扩展中的 MultiPatch

在同一 32 位 Wine 环境注册 Geometry.dll 10.1.0.3035
的 MultiPatch 类工厂，使用 LayerLib.dll 同版
`ExtensionHelper::LoadExtensions`（`0x786c22e0`）读取
一条构造的无键扩展。对象体 162 字节，含 v2、140 字节的
`0x20` 三角带记录及空空间参考。返回 S_OK，数组新增一项，
流位置为 190，等于计数、扩展头及对象体的总字节数。

Rust 据此复用已有 MultiPatch 几何分派。构造回归核对读入的
面片记录、后继布局槽及短体回滚。

根据[容器探针定位的依赖](mxd-terra-round9-bookmark.md#容器模式回读-multipatch)，
先登记 SystemCore.dll 10.1.0.3035 的 Compression 工厂，再用
Geometry.dll Load 初始化同一三角带。原生 Load 与
LayerLib::SaveExtensions `0x786c1cf0` 均返回 S_OK。
原生输出 94 字节：计数 1、无键扩展头和 66 字节 v2 正文，
其中 44 字节形状记录带 zlib 包装，末槽为空空间参考。
Rust 布局回归验证这份原生输出能解码并读取后继 v11 对象槽。
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### Envelope 的有符号版本门

Geometry.dll 10.1.0.3035 的 Envelope::Load `0x71869b60`
在 `0x71869ba1–0x71869ba5` 用 CMP AX,3 和 JLE 实现有符号上限。
`0x71869bce` 仅对版本 1 使用短体，`0x71869d69` 仅对版本 3
读取空间参考。负版本因此保留范围和属性标志，布局与 v0/v2 一致。

同版 LayerLib 的 LoadExtensions 探针读取一条构造的版本
`0xffff` Envelope，返回 S_OK，数组新增一项并停在第 66 字节，
正好是计数、扩展头与 38 字节对象体之和。Rust 保留版本原始位模式，
回归覆盖两个负值边界、后继字节和截断回滚。真实旧档及 ArcMap/QGIS
人工验收待验证。

#### GeometryBag 的跨扩展键表

LayerLib.dll 10.1.0.3035 的 LoadExtensions 在 `0x786c240b`
把同一原流传给各扩展的 Load。GeometryBag 在 `0x71873c89`
用该流读取缓存几何。Rust 在扩展间传递共享登记表，并在布局
外层统一提交。构造回归让首条扩展定义 Envelope，第二条用
Point 类标识携带同一个键，验证原始回引头、实际登记类和后继
布局槽。第二条扩展截断时，首条新增的键也随事务回滚。
真实布局中的同类跨扩展回引及人工验收待验证。

Geometry.dll 10.1.0.3035（SHA-256
`c57d154f207ee249adc69136574cf274771370ff93a15eb0be5682ce828f0d47`）
的 `objdump` 指令确认 `0x71873d13` 从同一流装载成员。
Rust 在该有界扩展遇到未支持的几何子对象时，保留整条原始扩展。
构造回归先登记缓存 Envelope，再遇到未知成员，验证两个子键均
回滚、扩展字节可取回且后继布局槽仍可读取。未知成员的实际类体、
真实 MXD 宿主及目标软件人工验收仍待验证。

### ArcMap.exe 的另一条纸张加载路径

复核 ArcMap.exe 10.1.0.3035（SHA-256
`1fb79eee6b442bd61c44dd3d0864ddfff06b1df882ddc59fb87380bb3ec5af97`）。
在 `0x405c55` 以 `0x554e8c` 的 CLSID 创建新的 ObjectStream，
并将 `0x405c7f` 查询得到的接口留在 `[ebp-0x14]`。
其中一条分支在 `0x40631d` 连接布局底流。它先经
`0x406346` 读取 PageLayout 对象，再检查打印标记。
标记非零时，`0x4063a6` 以 `0x555528` 的 CLSID 创建
Paper，`0x40640a` 将同一局部 ObjectStream 交给
Paper 的持久化 Load，`0x406451` 再从该流读取 IPrinter。

这个局部流由该例程自行创建，与 ArcMap 文档读取入口
`0x476a62` 设置版本文本的流具有不同的创建点。
尚未取得此宿主明确设置文本 9.0 的样本或运行记录。
本轮只定位接收链，未扩展 DEVMODE 的格式判断。

同一例程 `0x405b70` 的调用点见 `0x473b75` 和
`0x48444d`。例程先尝试打开 `Mx Document`（字符串地址
`0x554f68`），在 `0x405dca` 将底流绑定到局部 ObjectStream；
随后在 `0x405f69` 和 `0x405fc6` 使用对象读取槽
`+0x44` 分别请求 IPaper 和 IPrinter。前述直接调用 Paper
持久化 Load 的分支位于尝试打开 `Maps`（字符串地址
`0x554f74`）之后。两个分支的 Paper 入口不同，定位旧
DEVMODE 时须分别核实各自的版本文本。

文档读取入口 `0x4764d0` 创建的 ObjectStream 放在
`[ebp-0x78]`，并从该槽取出同一实例在 `0x476a62` 设置
版本文本。后续在 `0x476cb0`、`0x476d46` 和
`0x47985d` 仍从该槽取流，分别供 DocumentInfo、Templates
和数据窗口对象读取。SystemCore.dll 10.1.0.3035 的
`SetStream` 反编译（`SystemCore/7ffcf7a0.c`）只替换底流
接口指针，版本文本由独立的 `0x7ffd0530` 写入。
这条传递链不能据此延伸到 `0x405b70` 内自行创建的实例。

### 介质中布局扩展的调用者

从 10.1 Desktop 的 esriCarto 类型库取得
`IPageLayoutExtensions` 的 IID
`50713BC8-4AB3-4903-9A4A-1C0FF1037019`。在介质提取目录的
1204 个 DLL、EXE 和 OLB 文件中筛查该 IID 的 little-endian
表示，随后按 PE 地址反汇编直接引用。除 PageLayout 实现外，
原生 DLL 命中 CartoConverter、GpServerFunctions 和 PublishUI；
类型库中的匹配不计作调用。三者均由 PE 版本资源确认为
10.1.0.3035。

- CartoConverter.dll 在 `0x6ccbf9e1` 查询该接口，随后在
  `0x6ccbec84`、`0x6ccbecae` 使用业务槽 `+0x0c`、
  `+0x10` 读取数量和条目，并在 `0x6ccbfa91` 对条目查询
  IID `2F704FDB-E65D-4952-A5DC-131DA91556F9`。
- GpServerFunctions.dll 在 `0x74bc8331` 查询布局扩展接口，
  在 `0x74bba200`、`0x74bba226` 枚举，并在
  `0x74bc83e1` 对条目查询同一 IID。
- PublishUI.dll 在 `0x1001afb3` 查询布局扩展接口。新增分支
  在 `0x10018c70` 以 `0x100d083c` 处的 CLSID
  `6C29D89F-B7BA-4FB0-A88D-FEA77A03BA0E` 创建
  MapOptimizationLayoutExtension，把同一返回指针交给
  `0x10018ca1` 的 `+0x14` 添加槽。

已确认的添加调用对应现有 MapOptimizationLayoutExtension 读取器。
其他扩展仍需由不同的添加路径、持久化派发或真实 MXD 确认；
IID 筛查的范围限于磁盘中显式出现的字节序列。ArcMap/QGIS
人工验收待验证。

#### SP1 的布局扩展添加入口

从本地法语 SP1 发布物的主补丁 `ArcGISDesktop101sp1.msp`
提取 `PCW_CAB_3BB5ACA4` 中的 353 个 DLL 载荷，筛查
`IPageLayoutExtensions` IID 及 `MapOptimizationLayoutExtension`
CLSID 的 Windows 字节序。IID 仍只命中 PageLayout、
CartoConverter、GpServerFunctions 与 PublishUI。四者的 PE
版本资源均为 10.1.1.3143。CLSID 命中 CartoConverter 和 PublishUI。

在 PublishUI 的映像基址 `0x10000000` 上，`0x1001b973`
引用扩展接口 IID，`0x10019548` 压入上述优化扩展 CLSID，
`0x10019550` 调创建辅助函数。随后 `0x10019581` 通过
接口表 +0x14 调用添加槽，其参数来自创建函数的输出。这条
路径与 RTM 一致，对应已接入的布局优化扩展。补丁扫描只覆盖
该 CAB 中的显式 GUID 字节及上述直接调用，其他扩展的加载宿主
和 ArcMap/QGIS 人工验收仍待取证。

SP1 PageLayout 的接口查询在 `0x1004030d` 匹配 IID，
在 `0x10040351` 返回完整对象 +0x6c。构造指令
`0x1003da81` 在此处安装虚表 `0x10090ac0`，其 +0x14
指向 `0x1005a9c0`。该入口拒绝空指针，随后在
`0x1005a9df` 调用传入对象的 AddRef，在 `0x1005a9f0`
将其追加到接口视图 +0x198 的数组。入口无 QI 和类标识检查。
持久化 Load 和 Save 在 `0x10056af6`、`0x100586d7`
分别将持久化视图 +0x1a4 交给 LayerLib 的 LoadExtensions、
SaveExtensions，与 RTM 中同一数组的接口换算一致。由此，
PublishUI 的调用点能确认一个真实添加类，而容器实现本身
没有提供可用于限制未知扩展类的清单。

#### 公开数据驱动页面工程的 PageIndex

[ArcGIS Online 的 GenerateMapBookWithIndexPages_10_v2 示例](https://www.arcgis.com/home/item.html?id=0588e23e83f245afaa8501e84e7b25e5)
由 MapAutomationTeam 发布。其中 `7_MapPages_DDP.mxd` 的 SHA-256
为 `0bf0c86e1c64a3dfe20645cadf7c21cc65019d3dbf670f2eb7cdc1dfa0cf9d8a`，
`/Version` 为 10.0 / short 18。按需回归使用原始工程，顺序读取
两条流至末尾。PageLayout v14 读取 32 个元素，PageIndex v2 回引
同一布局中的 MapFrame 键 706 和 Maps 中的 FeatureLayer 键 346。
字段字符串为 `PageName`、`PageNumber` 和四个空串，
加载后的索引模式为 `[0, 2]`。

复现时将示例内的 MXD 解压到
`temp/pageindex-public/GenerateMapBookWithIndexPages_10_v2/`，
运行 `cargo test --test page_layout_tail map_book_data_driven_pages_reads_page_index -- --ignored`。
实档证明了非空对象在布局中的边界及回引。ArcMap 10.1 与 QGIS
打开后的显示和页面切换未人工验证。

同一公开示例中的前六份 MXD 也从 Map 入口读完布局。其中前五份
的打印标记位于布局对象终点 `0x498`，打印机头在 `0x1332`，
依文件顺序为新对象键 237、371、387、449、630，均读到流末端
`0x1348`。第六份 `6_TitlePage.mxd` 的布局对象终点为
`0xcd3`，打印机头在 `0x44ad`，键 289，读到流末端 `0x44c3`。
六份均为 Paper v3，CLI 确认消费打印机槽；在上述尾段位置读取
到 EmfPrinter CLSID、对象键和 v1 体。第七份数据驱动页面工程
的打印标记为零。此批实档尚无 PostScript、ArcPress 或打印机
回引宿主，ArcMap/QGIS 人工验收待验证。

对该公开示例七份 MXD 复查布局扩展数组。均为 PageLayout v14，
顺序读取均到达布局尾段，MapOptimizationLayoutExtension、
PropertySet、UID、几何和未知扩展条目数均为零。
`7_MapPages_DDP.mxd` 的非空 PageIndex 位于独立的版本化槽，
因此这批工程提供了 PageIndex 实档证据，未提供其他布局扩展的类体。

### 布局扩展中的 UnknownCoordinateSystem

沿用 32 位 Wine 中的布局扩展探针，从 10.1.0.3035 Geometry.dll
（SHA-256 `c57d154f207ee249adc69136574cf274771370ff93a15eb0be5682ce828f0d47`）
类工厂创建 UnknownCoordinateSystem
`{B286C06B-0879-11D2-AACA-00C04FA33C20}`，
作为唯一元素交给 LayerLib 的 ExtensionHelper::SaveExtensions
`0x786c1cf0`。返回 S_OK，输出 150 字节，含一个 122 字节的无键
扩展体。体内是版本 3、名称 Unknown、三个空串、零精度标志、
七个精度 double 和三个容差 double，十个 double 均为同一 NaN
位模式 `0x7ff8000000000001`。

布局扩展分派复用 UnknownCoordinateSystem 读取器，保留扩展索引，
并检查声明长度。回归使用原生体核对后续槽，缩短和延长声明边界时
均验证游标和引用表回滚。真实 MXD 中的该扩展及 ArcMap/QGIS
人工验收尚未验证。

### 布局扩展中的地理和投影坐标系

复用 UnknownCoordinateSystem 探针及其同版 Geometry.dll、LayerLib.dll，
分别用原生类工厂创建 GeographicCoordinateSystem
`{A6A87A80-1DD1-11B2-BF51-08002022F573}` 和
ProjectedCoordinateSystem `{2A626700-1DD2-11B2-BF51-08002022F573}`。
两次 ExtensionHelper::SaveExtensions（`0x786c1cf0`）均返回 S_OK。
地理坐标系写出 v7、121 字节对象体，投影坐标系写出 v6、105 字节
对象体。两类对象体的默认 WKT 和域串皆为空，垂向标志和精度标志
均为零。地理坐标系在精度段前另有两个范围 double。范围、精度和容差
double 均为 `0x7ff8000000000001`。

Rust 复用既有坐标系读取器消费声明区间内的无键对象体。回归将
两类原生记录放入同一数组，核对顺序、后继槽和截短回滚。
实际 MXD 中的布局扩展宿主、配置过的坐标系实例和 ArcMap/QGIS
人工目视验收尚未验证。

### MapOptimizationAppExtension 的布局保存探针

追踪布局消费者查询的 IID `2F704FDB-E65D-4952-A5DC-131DA91556F9`。
CartoConverter.dll 的 `0x6ccc0a6e` 所在 QI 通过 RTTI 和主表
`0x6cd77a6c` 归于 CMapOptimizationLayoutExtension。
PublishUI.dll 10.1.0.3035（SHA-256
`101e413726c6fbc3902d40b560c68348db4be4004527f97a40970ab0d116874c`）
的主表 `0x100d0a38` 和 RTTI 则指向 CMapOptimizationAppExtension。
其 QI `0x100170c0` 在 `0x100172cb` 比较该 IID，成功返回
对象 +0x2c 的接口。`0x10017334` 和 `0x10017365` 还比较
IPersistStream 和 IPersist 的 IID，两条命中路径均返回 +0x24。
BasemapLayer.dll 同版的 `0x6b64de0b` 也对位到同 IID，
其 QI 主表 `0x6b6acf04` 属于 BMLBase，须结合具体派生类判断持久化。

在 32 位 Wine 中，从 PublishUI.dll 原生类工厂创建
`{0613D3BB-0EFD-45C5-851C-4B25DFFA312E}` 的 IPersistStream，
作为单条记录调用同版 LayerLib 的 SaveExtensions `0x786c1cf0`。
返回 S_OK，共写出 66 字节。数量 1 和声明体长 38 之后为上述 CLSID，
体从 short 9 开始，后面 36 字节全为零。本探针直接调用布局扩展
保存函数，真实布局中该类的添加路径尚待查证。

持久化虚表槽对位为 GetClassID `0x100187d0`、Load
`0x10017fc0`、Save `0x10018570`。Load 的 `0x10018003`
用有符号 short 检查上限 9，`0x10018048–0x10018054` 只在
v2–v5 读取 16 字节 GUID。`0x100182e2`、`0x100183f3`、
`0x100184f2` 调用导入的 LoadObject，`0x1001846e` 调用
`0x10019d70` 读取带 long 计数的列表。后续仍需对位各版本字段、
嵌套对象类和非空列表，当前尚未接入读取器。真实 MXD 与 ArcMap/QGIS
人工验收尚未进行。

#### 地图优化应用扩展的版本字段

同版 PublishUI Load 在 `0x100180bf–0x10018249` 仅对 v2–v4
读取四个 short 和一个 long，在 `0x10018249–0x100182a8`
仅对 v3–v4 读取附加 short。v4 起在 `0x100182e2` 请求
IPropertySet。所有版本走过的 `0x10019090` 接收内存中 GUID，
用于准备默认属性；这个调用没有流参数。v7 在 `0x100183f3`
读一个 IID `8FD10EA3-9D04-43D7-9C32-AAC5FA3B5F68` 的槽，
v7 起随后由 `0x10019d70` 读取有符号 long 计数和同 IID 对象；
`0x10019deb` 的有符号循环比较使非正计数跳过条目。
v9 在 `0x100184f2` 追加 IAGSServerConnectionName，IID 同
CartoConverter 布局优化扩展。原生 v9 默认记录的正文正好为
short 版本、16 字节空属性集头、零计数、16 字节空连接名头。

Rust 按上述版本门读字段、复用属性集和连接名读取器，并在
遇未知非空条目时保留扩展原文，撤销该条目临时注册的键。
回归覆盖原生 v9 默认字节、构造 v4 非空属性集、未识别列表条目和
短体回滚。非空列表条目的实现类、真实 MXD 宿主以及 ArcMap/QGIS
人工验收仍待验证。

#### 地图优化应用扩展中的 ShareInfo

ShareUI.dll 10.1.0.3035（SHA-256
`1769047283f3bedacc5d389e7ce0f89221b3b8052a3573d730a078009573bdb3`）
的主表 `0x100e8cbc` 经 RTTI 对位 ShareInfo。QI `0x100a4430`
对 PublishUI 列表请求的 IID 返回对象 +0x10 接口，对 IPersistStream
返回 +0x14。10.1 的 esri.clsid 注册表将 ShareInfo 对应到
`{8F02274F-2937-4E8E-AB1D-0FD01B3A208B}`。同版原生类工厂
创建默认对象后，LayerLib SaveExtensions `0x786c1cf0` 返回
S_OK，写出一条 36 字节的无键 v2 扩展体。

持久化 GetClassID、Load、Save 分别为 `0x100a5350`、
`0x100a4a10`、`0x100a4c10`。Load 在 `0x100a4a4d`
做有符号版本上限 2 检查，通用体依次为 short 标志、AfCore String、
IAGSServerConnectionName 对象槽、long；`0x100a4b8c` 在版本
大于 1 时读取第二个字符串。默认原生记录的两个字符串均为空，
连接名槽为空，标志和 long 均为零。

Rust 在直接布局扩展与地图优化应用扩展的 v7 旧单槽及 v7 起对象列表
复用 ShareInfo 读取器。回归将原生对象体分别置于直接无键扩展
和构造的 v8 列表，并核对列表回引、后继槽及整体截断回滚。
其他实现类、带实际发布设置的 MXD 和 ArcMap/QGIS 人工验收仍待验证。


#### v7 旧单槽之后的列表边界

在同一 32 位 Wine 进程中注册 PublishUI 和 ShareUI 类工厂，构造
带 SystemCore ObjectStream 键的 ShareInfo，交给 LayerLib
LoadExtensions `0x786c22e0`。v8 的新对象加回引返回 S_OK，
消费 126 字节。v9 的同形式列表及空连接名也返回 S_OK，
消费 142 字节。两者均新增一条布局扩展。

v7 若只给旧 ShareInfo 单槽，探针在消耗 102 字节后失败。
补入四字节零计数后返回 S_OK，消费 106 字节并新增一条布局扩展。
PublishUI 在 `0x10018449–0x1001845d` 释放旧单槽对象后，
继续从 `0x10018464` 调用计数列表读取器。Rust 分别保留旧槽和列表，
回归核对后继布局字段及旧槽对象键。使用真实 MXD 的人工验收仍待验证。

#### 地图优化应用扩展的旧版本边界

沿用同版 LayerLib LoadExtensions `0x786c22e0`、PublishUI
Load `0x10017fc0` 和 SystemCore ObjectStream。逐次装入单条
受控记录，记录正文后的 DWORD 哨兵 `0x12abcdef` 保留在流中。
版本 `0xffff`、0、1、2、3、4、5、6 全部返回 S_OK，各新增
一个扩展，所消费的正文长度分别为 2、2、2、30、32、48、34、
18 字节。每次成功后均可在当前位置读出哨兵。v4–v6 使用空
IPropertySet，v2–v5 的 GUID、旧整数按相应版本写入。
版本 10 在读取版本 short 后返回 `0x80004005`，数组保持为空。
结果与 `0x10018003–0x1001800c` 的有符号上限一致。

Rust 回归使用各原生消费长度，检查旧字段、后继槽及拒绝版本时的
回滚。样本为构造的持久化记录，ArcMap/QGIS 中的真实工程尚未人工验证。

### 布局优化扩展中的未知准备结果对象

CartoConverter.dll 10.1.0.3035 的 Load 在 `0x6ccc0e2a` 委派
MappingCoreLib::LoadResults。准备结果读取入口 `0x79b6fa20`
含 IUnknown 槽，外层 LayerLib 扩展头提供独立的体长。
Rust 在准备结果的 IUnknown 槽遇到未支持的新对象类时，保留整条扩展的原始体和索引，
丢弃读取该扩展时临时登记的对象键，并从声明体末尾继续。
已知布局字段的截断和长度不符仍会返回错误。

构造回归覆盖未知 IUnknown 对象、对象键回滚和后续布局字段。
其他 IUnknown 实现的类体和真实 MXD 宿主仍待取证，
ArcMap/QGIS 未做人工验收。

#### 准备结果中的其他图层

MappingCoreLib.dll 10.1.0.3035 的 PersistedPrepareResult::Load
`0x79b6fa20` 对准备结果列表请求 IUnknown。结合 Africa 的
FeatureLayer 实档，布局解析在 Map 分支之外复用普通图层完整体分派。
只有能完整消费类体的图层才提交键。图层分派报告 Unsupported 时，
保留整个有界优化扩展并撤销其临时键；截断与非法数据仍返回错误。
构造 GroupLayer 核对图层键与后继布局槽的位置。真实优化扩展中
其他图层类及 ArcMap/QGIS 人工验收尚未验证。

#### 最后一条准备结果的栅格边界

沿用上述 10.1.0.3035 CartoConverter.dll `0x6ccc0e2a`
与 MappingCoreLib.dll `0x79b6fa20` 的读取顺序。布局优化扩展
从 v2 起在准备结果列表后读取 String，准备结果自身的 v1 在
对象槽后还有 IMap。因此仅当扩展版本低于 2、准备结果是列表
最后一条且其版本不为 1 时，末个图层可继承扩展声明的终点。

构造回归将带与不带可选尾槽的 RasterLayer v12 放入该位置，
核对对象键、后继布局字段和终点。扩展 v2 的 String 仍位于
栅格之后，缺少独立子体边界时保留扩展原文并撤销临时键。
真实工程和 ArcMap/QGIS 人工验收待验证。

#### 转换选项中未知的属性集类

同摘要 CartoConverter.dll 10.1.0.3035 的 ConverterOption Load
在 `0x6ccc0229` 请求 IPropertySet。接口约束允许多个类。
Rust 已读取 PropertySet 和 RasterFunctionTemplateArguments。
在有独立体长的布局优化扩展中，若这个槽出现未知新类，则保留
整条扩展原文、撤销该扩展临时登记的键，并从声明体末尾继续。
错误回引和已知类的截断仍报告错误。

构造回归从已知模板参数替换为未知类，验证原文字节、
既有键和后继布局位置。该未知类是合成输入。真实布局宿主中的
其他属性集实现和 ArcMap/QGIS 人工验收仍待验证。

#### 准备结果中未知的转换选项类

同版 MappingCoreLib.dll 在 `0x79b6faca` 将
`0A22B09C-7BA4-4AA0-998A-48535DD07252` 传给 LoadObject。
扫描本地 1,077 个 DLL 的 IID 字节并复核直接引用，只确认
CartoConverter.dll 在 `0x6ccc0029` 实现该接口。其他命中包括
MappingCoreLib 的读取调用，以及 EnginePackager、GpServerFunctions
和 PublishUI 的接口请求。间接分派和外部扩展仍可能提供其他类。

有界布局优化扩展现在也保留含未知转换选项新对象的整条扩展，
撤销临时对象键，并继续读后继布局字段。构造回归单独替换转换
选项类头验证这一分支。真实 MXD 宿主和 ArcMap/QGIS 人工验收待查。

#### 布局优化扩展中未知的服务连接名

沿用 CartoConverter.dll 10.1.0.3035 的 Load
`0x6ccc0de0`。从 v3 起，它在 `0x6ccc0fa2` 按
IAGSServerConnectionName IID 请求对象。已知连接名继续使用
现有类体读取器，回引仍按引用表中的对象类校验。遇到未知新类时，
Rust 按扩展声明的体长保留整条扩展并撤销该条的临时键。

构造回归将第二条扩展改成含未知新连接名，验证第一条扩展及键保留、
第二条原文和后继字段位置。真实 MXD 中其他连接名实现和
ArcMap/QGIS 人工验收仍待验证。

#### 地理编码内部属性集的接口边界

对本地 1,077 个 DLL 检索 IPropertySet IID，219 个模块命中。
其中 Geocoding.dll 10.1.0.3035 除 GenericLocatorStyle 外，
还有一个直接比较点 `0x7139be59`。同摘要 PE 的 RTTI 把
使用该入口 `0x7139be40` 的虚表 `0x71503850` 和
`0x71505c74` 分别对位到 LEPropertySet 和 ParserPS。
该入口匹配 IPropertySet 时返回当前接口，其他请求委派
`0x7135d4e0`。后者只匹配 `0x714f2ebc` 的 IUnknown，
其余请求在 `0x7135d51a` 清空输出并返回 E_NOINTERFACE。
LEPropertySet 的另一视图入口 `0x7139d5a0` 调整指针后亦
跳回同一分派。

这两条属性集视图未提供普通 ObjectStream 使用的 IPersistStream
或 IPersistVariant，当前没有据此新增 ConverterOption 类体分派。
其他模块的间接实现及真实 MXD 宿主仍待核对。

#### 原生转换选项写出栅格模板属性集

在 32 位 Wine 中从 CartoConverter.dll 和 FunctionRasterDB.dll
10.1.0.3035 的原生类工厂分别创建 ConverterOption 和
RasterFunctionTemplateArguments。后者的 IPropertySet 查询由
`0x6fcf41c9` 进入返回 +0x14 的分支。转换选项接口 +0x14 的
setter `0x6ccc00f0` 保存该接口，持久化 Save
`0x6ccc0250` 在 `0x6ccc02b3` 将成员交给 AfCore SaveObject。

原生 ObjectStream 写出 64 字节，转换选项键 0、v1、LONG -1，
模板属性集键 1、基础版本 1、内层属性集为空。创建、设置和保存
均返回 S_OK。Rust 用这些字节回归类分派、键和对象终点。
带非空内层属性集的原生写出、真实 MXD 宿主及 ArcMap/QGIS
人工验收仍待验证。

#### 栅格模板属性集的设置与保存路径

对同版 FunctionRasterDB.dll 的 IPropertySet 表 `0x6fd4bda0`
复核，+0x1c 槽通过 `0x6fd2ce2c` 委派
RasterCoreLib.dll 10.1.0.3035 的 BasicFunctionArguments::SetProperty
`0x7beb6330`。该入口取属性集视图 +0x18 的内部对象，再调用
其 +0x1c 槽，传递名称和按值传入的 16 字节 VARIANT。
BasicFunctionArguments::Save `0x7beb64e0` 从持久化视图
+0x14 取出同一内部对象，在 `0x7beb655f` 交给对象保存助手。
RasterCoreLib.dll SHA-256 为
`6d89601832b788177aac492e7fdfb0f1b012db86e2a75e6e480e6e647508eb1f`。

隔离 Wine 中工厂创建的模板对象尚未初始化该成员。探针用原生
SystemCore PropertySet 填入内部槽后，SetProperty 对测试 BSTR
和 VT_I4 值 42 返回 S_OK，ConverterOption 的 setter 也返回
S_OK。随后进入 ObjectStream 保存时 WineDbg 接管，未取得保存
结果或字节。探针使用了直接成员初始化，故此次只确认调用路径，
非空属性集的完整写出、失败原因和真实宿主仍待验证。

对同一非空探针开启 Wine 异常跟踪，保存失败定位到
RasterCoreLib.dll 模块偏移 `0x7bce1`，即首选映像地址
`0x7bf2bce1`。异常为 `0xc0000005`，该指令解引用 ECX，
跟踪中 ECX 为零。它取的是准备写出的属性集副本，来源是
`0x7bf2bc15` 调用的 `0x7beb77a0`。后者用
AfCreateInstance 创建 SystemCore PropertySet
`588E5A11-D09B-11D1-AA7C-00C04FA33A15`，再调用 OleRun
并查询 IPropertySet。失败分支将输出清零。之后的属性复制循环
直接调用输出对象的虚表。

在隔离前缀中添加该 CLSID 的 InprocServer32 后，故障地址相同。
本次确认了空副本导致的失败，尚未区分创建、OleRun 和接口查询
哪一步失败。没有获得可用于 Rust 回归的非空原生字节。

#### 原生转换选项写出非空模板属性

将前述复制助手拆成三个原生调用。原隔离配置下
AfCreateInstance 返回 `0x80040154`，未进入 OleRun 或 QI。
在同一 Wine 前缀通过 32 位 HKCR 视图注册 PropertySet 的
InprocServer32 后，三步均返回 S_OK，原生 Save 随即成功。

本次工厂创建的模板已初始化属性集。通过 SetProperty 写入
BSTR 名称 `Probe` 和 VT_I4 值 42，再通过 ConverterOption
的 setter 安装模板。原生 ObjectStream 输出 96 字节，
内层键 2 的 PropertySet v1 含一项属性，声明名称长度为 12
字节（含 UTF-16 终止零）。Rust 回归核对属性和值、对象键
中的嵌套定义与流尾。带此设置的真实 MXD 布局及 ArcMap/QGIS
人工验收仍待验证。

#### 原生回读非空转换选项

在同一 32 位 Wine 前缀配置 ConverterOption、
RasterFunctionTemplateArguments 和 PropertySet 的原生类工厂。
将前述原生写出的 96 字节后接 `0xa5`，从流起点建立新的
SystemCore ObjectStream。通过 +0x44 槽的 `0x7ffcff70`
请求转换选项接口，回读结果为 S_OK。随后用转换选项 +0x18
的 getter（`0x6ccc0130`）取得模板属性集接口，并用它的
GetProperty 查询 `Probe`，返回 S_OK、VT_I4 和值 42。
直接从底层流读取下一字节得到 `0xa5`。

该回读确认原生对象边界和属性语义。探针使用内存流，
真实 MXD 布局宿主和 ArcMap/QGIS 人工验收仍待验证。

### 布局扩展中的 ScaleText

同摘要 Map.dll 10.1.0.3035 的构造器在 `0x79455af0`
安装 ScaleText 的持久化虚表 `0x7948ce04`。表中 Load、Save
分别经 `0x79457b80`、`0x79457c70` 调用既有的对象体入口
`0x79457410`、`0x794576a0`。LayerLib LoadExtensions
`0x786c240b` 对通过 CLSID 创建并取得 IPersistStream 的扩展
调用同一 Load 槽，扩展头提供长度和 CLSID。

Rust 由此在声明范围内复用 ScaleText 读取器，外层扩展不分配
ObjectStream 键，子对象沿用布局引用表。有未支持的子对象时，
保留整个扩展的原始字节并撤销试读键。合成回归覆盖完整对象、
子对象登记、短体回滚、未知子对象及后继布局槽。原生工厂探针仍
受字体初始化阻碍，尚无原生无键输出或真实布局宿主，ArcMap/QGIS
人工打开待验证。

### 布局扩展中的 MapTitle

沿用上述同摘要 Map.dll 与 LayerLib.dll 10.1.0.3035，
在 32 位 Wine 从 MapTitle 类工厂取得 IPersistStream，交给
`ExtensionHelper::SaveExtensions`（`0x786c1cf0`）。
原生返回 S_OK，并输出 106 字节，含一条声明体长为 78 字节的
无键扩展。正文从版本 1 开始，接 MapSurround 共同前缀 v3，
名称为 `Map Title`，IMap 槽为空。与 Map.dll Load
`0x794426f0` 和 Save `0x79442740` 的委派边界一致。

Rust 在声明区间内复用 MapTitle 读取器，不给扩展本身登记键。
回归将这份原生输出置于 PageLayout v11 尾段，检查名称、后继
槽和短体或超长声明触发的回滚。真实布局宿主及 ArcMap/QGIS
人工打开尚未验证。

### 布局扩展中的 LegendFormat

沿用同摘要 Map.dll 与 LayerLib.dll 10.1.0.3035。
在隔离 Wine 中，默认 LegendFormat 可取得 IPersistStream，
保存时在 DisplayCore 模块偏移 `+0xa069d` 遇到空指针。
用 Map.dll Load `0x793e0c50` 装入构造的 v2 记录，标题
符号和两个图斑槽均为空，返回 S_OK，后继哨兵 `0xa5` 可读。
随后 LayerLib SaveExtensions `0x786c1cf0` 返回 S_OK，
输出 190 字节，含 162 字节无键对象体，与装入的正文一致。

Rust 在声明范围内复用 LegendFormat 读取器，扩展自身不登记键，
嵌套对象沿用布局引用表。回归覆盖重存字节、短体回滚及未知标题
符号时保留整个扩展和后继槽。含非空标题符号的原生扩展、真实
MXD 宿主及 ArcMap/QGIS 人工打开仍待验证。

#### LegendFormat 的有符号版本门

同摘要 Map.dll 10.1.0.3035 的 Load `0x793e0c50` 在
`0x793e0c81/0x793e0c86` 用有符号 CMP 2 / JLE 实现上限，
在 `0x793e0e63/0x793e0e67` 用有符号比较将小于 2 的版本
送到两个尾部 double 的内存清零分支。

隔离 Wine 探针将 146 字节的构造 v-1 正文交给原生 Load。
返回 S_OK，后继字节为 `0xa5`。LayerLib SaveExtensions
`0x786c1cf0` 返回 S_OK，重存为 190 字节的扩展记录，
其中正文为 v2 并包含两个尾部 double。Rust 保留原始版本位模式，
在旧分支不消费两个 double。布局回归覆盖负值两端、v0/v1、
后继槽及短体回滚。真实旧档和 ArcMap/QGIS 人工打开仍待验证。

#### LegendFormat 的非空图斑槽

沿用上述 Map.dll、LayerLib.dll 和同版 Layer.dll（SHA-256
`fe52bd9988b66f9d6f906b014e5684f28fc20e9b97b53c90909fa3d44e9efed8`）。
在隔离 Wine 注册 LinePatch、AreaPatch，以及默认图斑构造依赖的
Point、Polyline、Polygon 和 Envelope。缺少 Envelope 时，
AreaPatch 构造在 Layer.dll 首选地址 `0x7865c80c` 解引用空接口。
补登记后，从 SystemCore ObjectStream 加载含两个 v3 图斑的
构造记录，LinePatch 名称为 Line，AreaPatch 为 Area，两者
几何槽为空。原生 Load 返回 S_OK，并保留哨兵 `0xa5`。

同一实例交给 SaveExtensions。使用裸 IStream 时写出
258 字节，子对象不含键。使用新的 SystemCore ObjectStream 时，
写出 266 字节，外层仍为无键扩展，238 字节正文内的两个图斑
分别登记为键 0、1。Rust 回归使用后者，核对名称、引用表及
后继布局槽。非空标题符号、实档宿主及 ArcMap/QGIS 人工打开仍待验证。

#### 图斑的有符号版本门

同摘要 Layer.dll 10.1.0.3035 的共享 Patch Load
`0x78666b70` 在 `0x78666b9f/0x78666ba4` 按有符号 16 位
比较版本上限 3，在 `0x78666bfe/0x78666c02` 对版本 ≤1
跳过比例标志。版本 ≤2 仍调用 `0x786664b0` 整理装入的几何，
这一步不读流。

沿用上节的原生 ObjectStream 探针，将 LinePatch 改为 v−1、
AreaPatch 改为 v1，两个体均去掉 2 字节比例标志。LegendFormat
原生 Load 返回 S_OK 并停在 `0xa5` 哨兵之前，重存返回 S_OK
并恢复为 266 字节记录，两个子体版本均为 3。Rust 分派保留
版本位模式，回归覆盖两个负值边界、v0/v1 及后继字节。
真实旧档与 ArcMap/QGIS 人工打开仍待验证。

#### 图斑的非空几何槽

沿用同版 Layer.dll Patch Load `0x78666b70`、
Save `0x78666c40` 和前述 LegendFormat 原生探针。
将同版 Geometry.dll 原生写出的 v2 Polyline 和 Polygon
分别作为新对象放入两个图斑，原生 Load 返回 S_OK，
后继哨兵仍为 `0xa5`。几何对象存在，形状记录的部件数为零。

LayerLib SaveExtensions `0x786c1cf0` 经独立 ObjectStream
重存得到 406 字节。正文长 378，LinePatch、Polyline、
AreaPatch、Polygon 按深度优先顺序分配键 0、1、2、3。
Rust 回归消费此正文，检查各几何类型、四个子对象键和后继布局槽。
真实 MXD 宿主、带坐标图斑与 ArcMap/QGIS 人工打开仍待验证。

同一原生记录也用于边界回归。声明体截在第二个图斑的 Polygon
对象头内时，布局读取失败，游标和引用表回到调用前的状态。
将该 Polygon 的类标识替换为未知类时，保留扩展原始字节，
撤销两个图斑及第一个几何的暂存键，继续读取后继布局槽。
独立图斑回归逐字节截断对象体，并检查已有键不受影响。

#### MapTitle 扩展中的内联地图

Map.dll 10.1.0.3035 的 MapTitle Load `0x794426f0`
委派 MapSurround 共用前缀 `0x794413d0`，其中通过 LoadObject
请求 IMap。若该槽出现此前未登记的对象键，当前共用读取器会在
对象头处返回 Unsupported。MapTitle 布局扩展外层已有声明长度，
因此保留整条扩展字节并继续读取后继槽。失败试读不会登记内联键。

回归在原生 MapTitle 的空 IMap 槽位置构造新 Map 对象头，
验证扩展保留、引用表和后继槽。该构造只测试边界处理，
完整的新 Map 对象体、真实宿主及 ArcMap/QGIS 人工打开仍待验证。

MarkerNorthArrow、ScaleText 和 Scalebar 也通过 Map.dll 10.1.0.3035
的共用前缀 Load `0x794413d0` 读取关联 IMap。它们的布局扩展
遇到共用前缀返回 Unsupported 时同样保留整个声明体，丢弃本次
暂存键。长度、版本或截断错误仍按失败传播。合成回归在同一个
布局尾部放入这三种带未登记 Map 键的扩展，检查扩展顺序、
原始字节、共享引用表和后继槽。

### 布局扩展中的填充比例尺

Map.dll 10.1.0.3035（SHA-256
`1c0675cc3a99692686a2e9dd8aaa92a68a94b48e9419d8477e33bb57634b1bb8`）
的 Ghidra 导出中，Hollow、Alternating 和 DoubleAlternating
的持久化委派入口 `0x793a2320 / 0x793b3620` 进入共用读取
`0x793a1be0`。SingleDivision 的 `0x79458c20` 进入
`0x79458830`。在 PE 只读区复核这些入口表项及各类 GetClassID，
对象体细节见[比例尺族记录](arcmap-10.1-legend-family.md)。
LayerLib 的扩展读取通过 IPersistStream 调用已实例化对象的 Load，
外层扩展只有声明长度和 CLSID。

Rust 为四类扩展复用带键对象的字段读取器，以无键形式返回正文。
构造回归核对一槽和两槽的填充符号分支、比例尺高度、后继布局槽
及截短回滚。内联子对象未支持时保留原始扩展。原生扩展写出和真实
布局宿主仍待取证，尚未执行 ArcMap/QGIS 人工验收。

### 布局扩展中的线式比例尺

在同摘要 Map.dll 10.1.0.3035 的 PE 只读区用 `objdump` 复核
ScaleLine 持久化表 `0x7948c858` 和 SteppedScaleLine 表
`0x7948e530` 的 +0x14 槽，分别为 `0x79453b80` 和
`0x794685c0`。Ghidra 导出显示两条跳板分别进入
`0x794537f0` 和 `0x794682d0`。与 LayerLib 扩展 Load 分派
结合，布局读取可复用已有线式比例尺体，保留 SteppedScaleLine
独有的末尾 double。对象版本与字段详见[线式比例尺记录](mxd-terra-nextpass-scale.md)。

构造回归检查无键扩展的完整消费、后继布局槽、截短回滚与未知
线符号的原始扩展保留。原生扩展写出、真实布局宿主及 ArcMap/QGIS
人工验收仍待验证。

### 布局装饰扩展中的完整内联 Map

Map.dll 10.1.0.3035 的共用 Load `0x794413d0` 请求 IMap，
Save `0x79441510` 写同一接口指针。该槽现可复用 Map::Load
（`0x793ff4d0`）对应的读取器，完整读完时保留对象体和键。
内联分支沿用布局图形对象的递归限额。扩展有界时，仍可保留
无法完整读取的内联对象所在扩展，随后继续读取布局槽。
MapTitle 回归在原生扩展中插入完整合成 Map；原有短体回归
继续验证原字节保留和键回滚。真实布局宿主及 ArcMap/QGIS 人工打开待验证。

### 布局装饰的 IMap 回引校验

Map.dll 10.1.0.3035 的 MapSurround 共用 Load（`0x794413d0`）
请求 IMap。同版 SystemCore 在 `0x7ffd0063` 按键找到实例，再查询
所请求的接口。共用读取器据此要求回引键属于已确认的 Map，
同时保留流内类标识。合成测试验证登记为 Map 时可接受不同的
回引头 CLSID，以及登记为其他类时拒绝并回滚。ArcMap 和 QGIS
人工验收待进行。

### 布局扩展中的图例

LayerLib.dll 10.1.0.3035 的扩展读取按 CLSID 创建实例后调用
IPersistStream::Load。Legend 复用 Map.dll 同版的 Load（`0x793da250`）
对应读取器。扩展本身无键，内部对象沿用布局键表。
合成回归验证空图例体、未知图例项导致的原字节保留与键回滚，
以及后继布局槽。真实扩展宿主和 ArcMap/QGIS 人工验收待进行。

### 布局扩展中的书签

LayerLib.dll 10.1.0.3035 的扩展读取器 `0x786c22e0` 按 CLSID 创建
实例并通过 IPersistStream 加载。AOIBookmark 和 FeatureBookmark
分别复用 Map.dll 同版的 Load `0x793a2cd0` 和 `0x793b5c50` 对应读取器。
合成布局验证两类无键书签、未知名称子对象的原字节保留及键回滚、
后继布局槽和扩展顺序。真实宿主与 ArcMap/QGIS 人工验收待进行。

### 布局扩展中的无键地图框

LayerLib.dll 10.1.0.3035 的扩展读取器 `0x786c22e0` 按 CLSID 创建实例，
再调用 IPersistStream::Load。MapFrame 复用 MapElements.dll 同版
`0x79570a20` 对应的正文读取路径，外层扩展没有对象键。地图框的
IMap 槽及子对象继续使用共享键表。构造回归检查已确认根 Map 回引、
绝对偏移、无虚构地图框键及未知根键时的原字节保留和后继槽。
真实扩展宿主及 ArcMap/QGIS 人工验收待进行。

### 布局几何扩展中的未知子对象

LayerLib.dll 10.1.0.3035 的 LoadExtensions（`0x786c22e0`）
提供声明体长。Rust 用该范围封装几何扩展；遇到尚未支持的子对象时，
保留原始记录并继续读取。截断及其他格式错误沿用失败传播。
构造 Envelope v3 含未知空间参考类，验证回滚子键和续读后继布局槽。
真实宿主与 ArcMap/QGIS 人工验收待进行。

### 布局扩展的 CLI 诊断

`parse map.mxd` 现在按类报告读取成功的 Legend、AOIBookmark、
FeatureBookmark 和 MapFrame 布局扩展。合成复合文档通过 CLI 入口
验证四类计数，同时校验有界未知扩展仍报告原索引和长度。
ArcMap 10.1 和 QGIS 人工验收待进行。

### 布局扩展中的无键 Map

LayerLib.dll 10.1.0.3035 的扩展读取器 `0x786c22e0` 按 CLSID 创建实例，
并调用 IPersistStream::Load。Map 扩展复用 Map.dll 同版
`0x793ff4d0` 对应的正文读取器。外层没有对象键，内部对象使用布局共享键表。
构造文档验证完整 Map v0 及后续布局字段，并通过 `parse` 核对扩展计数。
真实宿主与 ArcMap/QGIS 人工验收待进行。

### 布局扩展中的无键 PageIndex

LayerLib.dll 10.1.0.3035 的 LoadExtensions（`0x786c22e0`）
按 CLSID 实例化并调用 IPersistStream::Load。布局扩展可复用
PageLayout.dll 同版 PageIndex Load（`0x7b6bdbe0`）对应读取器。
构造回归将同一 PageIndex 正文作为无键扩展读取，检查内联地图框、
Map 键登记及后继布局槽。真实扩展宿主与 ArcMap/QGIS 人工验收待进行。

### 布局扩展中的无键 Page

LayerLib.dll 10.1.0.3035 的 LoadExtensions（`0x786c22e0`）按
CLSID 实例化后调用 IPersistStream::Load。Page 复用同版
PageLayout.dll 中 `0x7b6b11a0` 委派到 `0x7b6aaee0` 对应的正文读取器。
构造输入验证纸张编号、未知颜色时原字节保留、回滚子键和后继槽。
真实扩展宿主与 ArcMap/QGIS 人工验收待进行。

### 布局扩展中的标尺与捕捉设置

LayerLib.dll 10.1.0.3035 的 LoadExtensions（`0x786c22e0`）按
CLSID 实例化后调用 IPersistStream::Load。三类扩展复用同版
PageLayout.dll 的 RulerSettings（`0x7b6f7530`）、SnapGrid
（`0x7b6fac00`）和 SnapGuides（`0x7b6fb590`）对应正文读取器。
构造布局逐项核对三类设置值、原始顺序与后继槽。
真实扩展宿主与 ArcMap/QGIS 人工验收待进行。

`parse` 分别报告三类设置扩展的成功读取数量。合成复合文档的 CLI
回归同时核对三类计数及未知扩展诊断。

### 布局扩展中的无键 GraphicSnapEnvironment

复核本页已核对摘要的 PageLayout.dll x86 `10.1.0.3035` 中全部 `GetClassID`
入口：除已接入的 Page、RulerSettings、SnapGrid、SnapGuides、PageIndex
和宿主自身 PageLayout 外，四个 `fc27fab0..fab3` 类（`0x7b6952a0`、
`0x7b697340`、`0x7b6a88f0`、`0x7b6f76d0`）均未挂载 IPersistStream 的
Load/Save 虚表；仅 `GraphicSnapEnvironment`
（CLSID `{56FD87F7-DDCE-11D1-8778-0000F8751720}`，GetClassID `0x7b6f9850`
读取 `0x7b71d948`）拥有完整持久化虚表（Load `0x7b6f9880`，Save `0x7b6f9b90`）。

`objdump` 复核 `0x7b6f9880` 确认顺序为：无符号 short 版本（`movzwl` 后
`cmp $1; jle`，上限 1）、double 容差、有符号计数的 16 字节 `agent_classes`
GUID 列表，以及有符号计数的 16 字节 `extra_class_ids` GUID 列表。Save
`0x7b6f9b90` 按相同顺序写回。同版 CartoConverter.dll 的 RTTI 中也只有
`CMapOptimizationLayoutExtension` 一个布局扩展类。

Rust 抽出共用的 `read_snap_environment`，供 `PageLayout` 尾段直读与
`read_extensions` 无键扩展分派复用，纳入 `LayoutSnapSettings10_1::Environment`
并在 `parse` 报告计数。构造回归覆盖 v0/v1 正常读取（含非空 GUID 列表）、
v2 越界版本、声明体尾部多余字节及截断长度的事务回滚。真实 MXD 宿主中的
该扩展与 ArcMap/QGIS 人工验收仍待验证。

### 布局扩展中的无键打印对象与 IlluminationProps

`LayerLib::ExtensionHelper::LoadExtensions`（`0x786c22e0`）通过 CLSID 创建实例并直接调用 `IPersistStream::Load`，因此前文已核对 10.1.0.3035 持久化虚表的打印对象也可作为无键布局扩展出现：`Paper`（`{E28C4E63-3F55-11D1-885E-0000F87808EE}`，Load `0x7bcd6c00`，默认空版本文本读序）、`EmfPrinter`（`{AE064D01-D6CE-11D0-867A-0000F8751720}`，Load `0x7bcd1d20`）、`PsPrinter`（`{E28C4E61-3F55-11D1-885E-0000F87808EE}`，共用 `0x7bcd1d20`）和 `ArcPressPrinter`（`{9E1B5153-1CA8-42B6-A7E0-4B215DAEA956}`，Load `0x10002180`）。

同版 `DisplayCore.dll` 的 `IlluminationProps`（CLSID `{1C352F40-298E-11D3-9F4F-00C04F6BC619}`）持久化跳板 `0x6ebab190` 委派至 `0x6ebab040`；`objdump` 复核确认 `0x6ebab075: cmpw $0x1, 0xc(%ebp); jg 0x6ebab06b` 使用**有符号** 16 位版本比较，上限为 1，随后读取 24 字节 `_WKSPointZ` 与 8 字节 double。

Rust 从 `print_settings.rs` 导出 `PAPER_CLASS_ID` 与无键读取入口，从 `map_object/illumination.rs` 抽出 `read_illumination_body_10_1` 并修正为有符号版本门（`version as i16 > 1`），接入 `read_extensions` 并在 `parse` 诊断报告 `Paper`、`Printer` 与 `IlluminationProps` 计数。构造回归覆盖五类扩展正常读取（含 `IlluminationProps` 负版本 `0xffff`）、逐字节截断回滚、越界版本及声明体尾部多余字节拒绝。真实 MXD 宿主中的这些扩展与 ArcMap/QGIS 人工验收仍待验证。
