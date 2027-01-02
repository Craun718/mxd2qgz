# 第九轮：FeatureBookmark 的 IName 与 TableName

日期：2026-11-17。此处为静态原生证据和合成测试，不是目标软件运行记录；ArcMap 10.1 暂不可用，QGIS 也未做目视检查。仓库参考样本书签计数为 0；没有声称在书签中实际观察到 TableName 或证明名称对象的分布。

## 身份与方法

本轮重算 Map.dll（`temp/agent-map-surround/Map.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A`）SHA-256 `1c0675cc3a99692686a2e9dd8aaa92a68a94b48e9419d8477e33bb57634b1bb8`，以及 GdbCore.dll（`temp/agent-dataset-name/GdbCore.dll.FA783766_EB8B_462D_8D00_E07AC33230EA`）SHA-256 `ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`；两者 PE32 x86，文件/产品版本均声明 `10.1.0.3035`，原始文件名分别 Map.DLL、GdbCore.DLL，与前轮一致。这些是静态身份和自述版本，不是签名认证。`third_party/ForestRight/vendor/ESRI.ArcGIS.System.dll` 的 SHA-256 为 `657c2072703fa9904a9f25bc56c4a46425b86ba2af89f9e7c3faddd6a307a766`，文件和产品版本资源均为 10.1.0.3035。GdbCoreLib 的同版身份及持久化链见 [第八轮](mxd-terra-round8-tablename.md)，本轮未重新计算其哈希。

独立 Ghidra 桥接工具 6.9.0 CLI、JDK 25、`/opt/ghidra`、仓库内专用 TMPDIR 分析 Map.dll Load；run `d4dda94a-5c97-4f39-b047-a2736cc97f45` 的 Ghidra 桥接 Unix socket 报 `Operation not permitted`，未产生函数 Evidence。按预定回退使用复制的独立 Map/GdbCore 工程、pyghidra/Ghidra 12.2 和 JDK 25，隔离项目、缓存及临时目录，重新反编译目标及辅助函数；另用 PE 原始虚表、objdump 指令和既有类型库转储核查。未连接或切换共享 Ghidra 桥接工具 目标。`temp/terra-round9-bookmark/` 为忽略的临时证据，分享前应检查敏感路径。反编译不是原始源码。

## 构造、虚表、读写与语义

1. Map `0x793b5560` 构造完整对象，在 +0x10 安装 `0x79482bac`、+0x14 安装 `0x79482be8`；后者虚表 +0x14/+0x18 分别指向 Load `0x793b5c50` / Save `0x793b5d70`，+0x0c 的 `0x793b5520` 写出 FeatureBookmark CLSID。构造初始化完整对象 +0x18/+0x1c 为零，+0x20 初始化字符串；Load 的 this 是 +0x14 视图，因此 Load this+4/+8/+0xc 正好对应完整对象 +0x18/+0x1c/+0x20。
2. Load 依次读 short、int32、请求 IName `{4BA33331-D55F-11D1-8882-0000F877762D}` 的 LoadObject 和字符串。Save 写版本 1、int32、名称对象和字符串。`0x793b5c8c..91` 是有符号 `cmp 1; jg`：**负值也通过原生版本门**；旧文档称负值拒绝是错误的。读取器按同样的有符号上限比较，并保留原始位模式。构造用例覆盖负值、版本 2 拒绝及后继字段边界。负值版本尚无真实旧档验证。
3. +0x10 视图虚表 `0x79482bac` 的 +0x1c/+0x20 指向 `0x793b5ba0`/`0x793b5bd0`；两者分别读取/写入该视图 +8，即完整对象 +0x18，与持久化 int32 同一成员。尚未把访问器与类型库成员名可靠对位，因此不把它命名为特定业务属性。
4. Load `0x793b5d13..2a` 对加载的 IName 指针调用其 +0x14 槽，传入输出指针；结果经 `0x793acdc0` / `0x793ad1c0` 对返回对象查询 IFeatureClass `{D4803EE6-79F4-11D0-97FC-0080C7F79481}`，成功保存该接口，失败或空值使目标引用为空。该调用的 HRESULT 未被此处用于终止读取。旧 [Legend 记录](arcmap-10.1-legend-family.md)声称 IName 只有 get_NameString、该槽越过接口的方法数，这一判断不成立；QI 是针对调用所得对象，而非直接对 IName 本身。
5. GdbCore `0x709b9330` 构造 FdbTableName：完整对象 +0x10 安装 `0x70ad071c`；QI `0x709b9647..64` 将 IName 映射到该视图。该虚表 +0x0c/+0x10 为跳板 `0x70a63626`/`0x70a6362c`，导入符号分别为 `FdbDatasetName::put_NameString` 和 `get_NameString`；+0x14 为 `0x709b9910`。新反编译显示后者检查工作空间引用、对名称对象再调用 +0x14 并在得到的对象上按字符串访问，最后向输出参数查询接口；主审提供的 CLR COM 元数据提取经本轮复核：`dotnet temp/terra-round9-iid/probe.dll third_party/ForestRight/vendor/ESRI.ArcGIS.System.dll 4ba33331-d55f-11d1-8882-0000f877762d` 输出 IName 的 GuidAttribute 与方法顺序 `set_NameString`、`get_NameString`、`Open`；结合 IUnknown 三槽和 x86 虚表，+0x14 确认为 IName::Open。不保证该路径返回 IFeatureClass；TableName 可持久化为 IName 这一事实不证明其能形成有效要素书签。
6. TableName 的 CLSID、IPersistStream 视图、经 GdbCoreLib `FdbDatasetName::Load/Save` 的版本、三字符串及 IWorkspaceName 体见 [第八轮](mxd-terra-round8-tablename.md)。本次重新核对构造和 IName 虚表，使其与书签的请求接口相连；未以其他 IName 实现的名称推断其可用性。

## 实现与验证

`map_surround` 中书签名称槽一次读取对象头并按空值、回引、FeatureClassName、TableName 分派；TableName 复用 `standalone_table::read_table_name_body_10_1`，该函数仅扩大为模块内可见。TableName 嵌套工作空间或其子对象未读完时书签返回 Unsupported，整个书签游标和引用表回滚；不模拟原生实例创建、Open、QI 或数据源访问。由于限定修改范围，原先 `dataset_name_more` 的独立书签槽助手没有扩展；此新能力属于 FeatureBookmark 入口。TableName 版本门见[独立表名称取证](mxd-terra-round8-tablename.md#tablename-版本门复核)。

`tests/terra_round9_bookmark.rs` 的合成测试覆盖 TableName 空工作空间、回引、新 WorkspaceName、嵌套未知对象停止、截断、版本及字符串限额，核对成功位置和失败事务回滚。专门测试 3 项通过；`cargo fmt --check` 通过；`cargo test --offline` 全量通过（794 项通过、16 项默认忽略）。

可单独落账：FeatureBookmark 10.1 的 IName 请求、构造/虚表定位、名称对象调用后对结果 QI 的静态路径；TableName 的 IName 视图和此宿主下可完整读取子集的分派。仍不可将「FeatureBookmark 全部 IName 具体实现及实际分布」「非空书签真实读取」「int32 业务属性」「ArcMap/QGIS 人工验收」整体勾选。其他实现、真实打开结果及软失败行为仍需目标运行取证。

## 栅格目录与关系查询名称

复核 Desktop 10.1.0.3035 x86 的 RasterCatalog.dll（SHA-256
`0b6ac9b5e0c3e8efb715d68c5a55de89275def9ec7f666ffae91f0ff7972c585`）
及 GdbCore.dll（SHA-256
`ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`）。
以 objdump、PE 虚表原字节和 esriGeoDatabase 类型库交叉核对。

- RasterCatalogName 的构造在 `0x7be36002` 创建 FeatureClassName，
  `0x7be36237..0x7be3623f` 将 IName 查询转发给该成员。其持久化
  Load `0x7be36460` 直接委派同一流，内部名称没有第二个对象头。
  GdbCore 的 FeatureClassName IName 虚表 `0x70ad01bc` 的 Open
  槽指向 `0x709b42c0`。10.1 esriGeoDatabase 把 RasterCatalog
  （`55E13E7E-52BD-4145-9ADF-9CF8B776C346`）列为 IFeatureClass 实现。
- RelQueryTableName 的 IName 虚表 `0x70add028` 的 Open 槽指向
  `0x70a5a0d0`。调用打开源关系，并依方向在关系对象虚表
  `+0x20/+0x24` 取表，再在 `0x70a5a389` 附近查询返回对象的
  IUnknown。类型库把 RelQueryTable
  （`365F6148-1D24-11D3-9F5C-00C04F6BC886`）列为可提供
  IFeatureClass 的类。该接口能否取得取决于关系查询及其底层表。
  名称的 Load/Save `0x70a5a530/0x70a5a6f0` 已有
  [对象体证据](arcmap-10.1-dataset-name-slots.md#relquerytablename-的非空关系类名称)。

FeatureBookmark 和 CustomOverlayGrid 两处复用已有名称体读取器，
保留外层身份及关系名称回引。合成书签覆盖栅格目录委派体、关系查询
v3 尾字段、后续书签名、未知关系类与截断回滚。合成 MapFrame 覆盖
栅格目录格网来源及其后续字段。135 份仓库参考及 10.1/10.8 介质工程的
`/Maps` 和 `/PageLayout` 均读至结束，两类 CLSID 字节均未命中。
原生关系查询实际返回的接口、实档对象体以及 ArcMap/QGIS 人工验收仍待核对。

## FileGDB 与查询名称的后续接线

再次核对 Desktop 10.1.0.3035 的 FileGDB.dll 和 GdbCore.dll，摘要分别为
`73cef6bac97b0bdba8e4b26e2052cefab0b55a32e3a4141c01701d7cbc5f1230` 与
`ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`。

- FgdbFeatureClassName（`75E10086-4226-42AC-AFEC-CBB9B748F847`）构造器
  在 `0x6fa31731..0x6fa31745` 以外层对象为聚合者，创建 GdbCore
  FeatureClassName 并保存其非委派 IUnknown。外层 IPersistStream 仍使用独立的 `0x6fafe0c4` 虚表和
  `0x6fa33290` Load，因此书签直接复用读取 FileGDB 包装和内嵌名称体的入口。
- TableQueryName 的 QI `0x708f4960` 在 `0x708f4967` 比对
  `0x70ab84e4` 的 IName IID，返回对象 +0x10；该视图的 Open 槽
  指向 `0x708f4ab0`。FeatureQueryName 的 QI `0x708f5700` 对
  该请求转入同一基类入口。两类的 IPersistStream 读写顺序已由
  [查询名称取证](mxd-terra-integrate-query.md)核对，按流内 CLSID 复用。

合成书签覆盖三个非空名称、书签字符串的后继边界及未知工作空间和截断时
的事务回滚。参考工程和 199 个介质流里有 FileGDB 名称的类标识命中，
尚未通过结构遍历确认它在书签槽内出现，两种查询名称也没有类标识命中。
其余 IName 实现仍需核对，软件实际打开和人工验收待补。

## ObjectClassName 与 QueryTableName 的后续接线

2026-11-21 继续按书签宿主核对两类已闭合名称体。证据仍为 Desktop
10.1.0.3035 的静态反编译和合成流，没有在 ArcMap/QGIS 中打开，也没有在
真实书签中观察到这两类新对象。

- ObjectClassName `{905CEC64-0B2C-11D4-A060-00C04F6BDD84}` 的 GdbCore
  注册工厂初始化位于 `0x70a808c5`，写入的类名是 `ObjectClassName`；
  工厂实际创建实例的 RTTI 为 `.?AVFdbTableName@@`。其持久化因此复用
  TableName/FdbTableName 的 GdbCoreLib `FdbDatasetName::Load/Save` 跳板
  `0x70a63662/0x70a63668`，对应导出 `0x70d4e980/0x70d4ea10`：有符号版本
  门（本读取器保守拒绝负值）、三条字符串和 IWorkspaceName 槽。书签读取器
  复用 `read_table_name_body_10_1`，但保留
  `BookmarkNameEntry10_1::ObjectClassName`，避免把流内身份折叠为
  `TableName`。参考样本和已遍历介质对象中没有该类书签实例。
- QueryTableName `{793873DE-C0BB-48F4-A6BF-F6F83FA3C1BC}` 由 GdbCore
  GetClassID `0x709329d0`、Load `0x70932a10`、Save `0x70932ae0` 定名。
  Load 的无符号版本门仅接受 1/2；体依次为三条字符串、IWorkspaceName
  槽和 IQueryDescription 槽。工作空间只接入空值、回引和已闭合
  WorkspaceName；查询描述只保留空值与回引，新对象没有已确认体，作为停止点
  返回 `Unsupported`。

`tests/terra_round9_bookmark.rs` 新增 ObjectClassName 的空工作空间、回引、
新 WorkspaceName 和逐前缀截断测试，以及 QueryTableName v1/v2、查询槽
空值/回引、未知查询描述和逐前缀截断测试。所有失败均断言书签游标停在 0、
引用表不变。定向测试 13 项通过，`cargo fmt --check` 通过。

原生 FeatureBookmark 在 `LoadObject` 后调用 IName::Open，再对返回对象查询
IFeatureClass；本次仍只校验 IPersistStream 对象体，不模拟打开数据源、对象
替换、Open 或 QI。因此能够完整读取名称体不等于该名称在 10.1 中一定能返回
IFeatureClass。其余已注册 IName 实现和真实书签运行结果仍作独立开放项。

## TrackingWorkspace 的 AMSDatasetName

Desktop 介质中的 `TrackingWorkspace.dll` 为 PE32 x86，版本资源的文件版本和产品
版本均为 10.1.0.3035，原始名 `trackingworkspace.DLL`，SHA-256
`892c7b52d27d0f0c3d2f4ee8954273cc603e744d1ee79292183a4517eea21e8e`。
在既有反编译导出之外，用 PE RTTI、原始虚表、导入表和 objdump 核对本模块。
`esri.clsid.xml` 在该 DLL 下注册 AMSDatasetName
`{A677AB67-2FB8-11D5-B7E2-00010265ADC5}`。同值由
`0x80ad158c` 虚表的 GetClassID `0x80a61290` 写出，Load/Save 位分别指向
`0x80a612d0`/`0x80a61450`。RTTI 将对象的 +0x8 视图
`0x80ad151c` 对位为 IName。其 Open `0x80a60d70` 在
`0x80a60de8` 依据数据集类型值 5 分派到 IAMSWorkspace 的 +0x14 槽，
对应虚表 `0x80ad1d44` 的 `0x80a63bd0`。后者可在
`0x80a63cf9..0x80a63cff` 对工作空间内取得的对象查询 IFeatureClass。
书签能否成功打开要素仍取决于工作空间和数据。

Load 与 Save 无对象体版本字段，顺序相同。字段偏移相对于 IPersistStream 视图。

| 流内顺序 | 原生证据 |
| --- | --- |
| ATL BSTR ×4 | Load `0x80a61ee0`，Save `0x80a61b00`。依次对应 +0x2c、+0x28、+0x40、+0x48。u32 字节长度 0 表示空指针，非零长度包含两个终止字节。Load 接受 2 至 0x100000，可装载奇数长度的原始 BSTR 载荷。 |
| int32 ×3 | +0x3c、+0x38、+0x44，读写均走 AfCore 整数重载。 |
| IWorkspaceName | `0x80a61ce0` 读 ATL Variant，AMSDatasetName 要求 VT_UNKNOWN（13）及非空值。下游 `0x80a61b70` 经 ReadClassStm 读 16 字节 CLSID，激活类、查询 IPersistStream，并以同一 IStream 调 Load。Save `0x80a61840` 经 `0x80acd4c8` 导入的 OleSaveToStream 写对象。 |
| int16 | +0x30，位于内嵌 WorkspaceName 完整体之后。 |

TrackingWorkspace 在 `0x80a655fa`、`0x80a6f78e` 和 `0x80a712e5`
直接请求 IID `{FADD975C-E36F-11D1-AA81-00C04FA33A15}`，用
`0x80ad16e0` 的 `{5A350011-71E3-11D1-AA82-00C04FA33A15}` 创建
GdbCore WorkspaceName。书签分派复用其 Load 读取器。OLE 头只有 CLSID，
内联工作空间自身无 ObjectStream 键。工作空间体内部用 AfCore LoadObject
读 IPropertySet，原流仍带会话接口，因此继续共享外层登记表。
原生 Load 可接受其他实现 IPersistStream 和 IWorkspaceName 的类。Rust 当前在
未知 CLSID 处返回 Unsupported，字符串和未对位标量保留原始值。

合成书签检查了内嵌工作空间与共享属性集键，并覆盖逐前缀截断、BSTR 限额、
错误 Variant 类型、空和未知工作空间的事务回滚。参考工程与 134 份安装介质
工程的 /Maps 和 /PageLayout 均读取到流尾，两流均未扫描到 AMSDatasetName
的 CLSID。仍待真实书签宿主字节和 ArcMap 10.1/QGIS 人工验证。

## 关系类名称的后续接线

继续在 FeatureBookmark 的 IName 槽接入 GdbCore.dll 10.1.0.3035 的
RelationshipClassName `{311C2EE1-DA65-11D2-8A54-000000000000}` 与
MemoryRelationshipClassName `{6DBA211B-EBDB-11D3-9F84-00C04F6BC886}`。
对象体字段序、Load/Save 地址及版本门沿用
[IDatasetName 槽实现记录](arcmap-10.1-dataset-name-slots.md#字段序load-反编译save-逐字段对称互证)：

- RelationshipClassName Load `0x70a3b330`：版本、AfCore String 三条、
  int32 两条、int16 两条、int16 选择子。选择子为零时保存
  IWorkspaceName，非零时保存 IDatasetName；两个分支分别对应
  WorkspaceNameSlot10_1 和 DatasetNameMoreSlot10_1。
- MemoryRelationshipClassName Load `0x70a402e0`：版本、AfCore String
  三条、int32 两条、int16 两条、两个请求 IName 的 LoadObject 槽，以及
  正向路径标签、反向路径标签、OriginPrimaryKey、OriginForeignKey 四条
  AfCore String。端点槽复用表、要素类和查询名称读取器，并共享外层书签
  的引用表。

书签分派保留两个独立枚举变体，不把类别折叠成查询表名称。两个读取器在
嵌套槽返回停止点时，外层 FeatureBookmark 返回 `Unsupported`，候选游标和
引用表均不提交。`tests/terra_round9_bookmark.rs` 覆盖关系类的零/非零
选择子，空值、回引和新建 WorkspaceName，内存关系类的新 FeatureClassName
端点、表名称回引及四条尾串；未知嵌套类和每个截断前缀均断言整个书签回滚
到偏移 0 且引用表不变。定向测试 15 项通过。

10.1 类型库确认两个类都实现 IName、IPersist、IPersistStream 和
IDatasetName，但没有直接实现 IFeatureClass。FeatureBookmark Load 的
后续仍会调用 IName::Open，再对打开结果查询 IFeatureClass。因此本次只证明
持久化对象体可完整读取并完成宿主接线，不证明 Open 成功、返回对象提供
IFeatureClass，也不证明真实书签中一定出现这两类名称。仓库参考样本没有
提供这两类的非空书签实例，ArcMap 10.1 和 QGIS 中也未做运行或目视验证。

## IName 回引与 FileGDB 接口复核

Map.dll 10.1.0.3035 的书签 Load `0x793b5c50` 使用普通 IName 槽。
同版 SystemCore 在 `0x7ffd0063` 按对象键查询登记实例的接口。
合成测试以 FgdbFeatureClassName 登记键，使用不同类标识的回引头，
验证书签保留登记类并正确读取后继名称。该测试未执行 IName::Open。

复查上述摘要的 FileGDB.dll 时，发现 `0x6fa3317d..0x6fa3318d`
所属函数是 FgdbTableName 主虚表 `0x6fafeca4` 的 QI
`0x6fa33080`。该分支比较的 `0x6fafe10c` 字节对应
`{9F9650F1-5F49-4041-BA0F-D10BAFF1D7BC}`。此前把这段指令
归为 FgdbFeatureClassName 的 IName 分支有误。FgdbFeatureClassName
的持久化虚表及 Load 由其自身类体证据确认。FgdbTableName 的 IName
路径以及两类名称在书签里的真实宿主仍待核对。

后续接线将 FgdbTableName `{846C88C5-6CC5-49C7-A6FE-8FA03D79BD07}`
直接加入书签名称分派。FileGDB.dll Load `0x6fa33290` 先读包装版本和
一个 short，再把同一流交给内联 TableName；`read_fgdb_table_name_body_10_1`
沿用该已闭合布局。合成书签验证包装字段、空工作空间、后继书签名、
版本越界和每个截断前缀的整书签回滚。真实书签实例、IName::Open 的
返回对象及 IFeatureClass 查询仍未运行验证。

同一轮把共享表名分派中已闭合、但书签入口漏掉的
RasterBandName `{9F9650F1-5F49-4041-BA0F-D10BAFF1D7BC}`、
SchematicDiagramClassName 与 SchematicElementClassName 接入书签。
RasterBandName 沿用版本标记、三串、选择子及工作空间/父名称槽；
两个 Schematic 类沿用版本、三串及 SchematicDatasetName 槽，并由
`read_schematic_class_name_body_10_1` 保持嵌套读取的事务边界。
合成书签覆盖两类 Schematic、栅格波段名称、共享键和逐前缀截断回滚。
仍未执行这些名称的 IName::Open、IFeatureClass 查询或目标软件验收。

### 公开 IName 实现全集审计

在同一套 10.1 Desktop 的 79 份 OLB 中枚举全部 MSFT 类型库，按
`IName {4BA33331-D55F-11D1-8882-0000F877762D}` 的接口继承筛选，
共得到 65 个公开 coclass。书签现有实现已经覆盖其中所有有证据可
产生要素类或表的名称：FeatureClassName、FgdbFeatureClassName、
CoverageFeatureClassName、RasterCatalogName、RasterBandName、
TableName、FgdbTableName、ObjectClassName、QueryTableName、
TableQueryName、FeatureQueryName、RelQueryTableName、
DBTableName、NetCDFTableName、NetCDFFeatureClassName、
XYEventSourceName、RouteEventSourceName、AMSDatasetName、
SchematicDiagramClassName、SchematicElementClassName、
CadDrawingName、GeometricNetworkName、RelationshipClassName 与
MemoryRelationshipClassName。

其余 41 个公开类由既有对象流研究归入以下非 IFeatureClass 来源：
WorkspaceName / CoverageName / FeatureDatasetName / TopologyName、
RasterDatasetName 系与 NetCDFRasterDatasetName、TinName /
TerrainName / LasDatasetName / CadastralFabricName /
NetworkDatasetName、AGS/IMS/WMS/WMTS/WCS 连接名、GP 名称、
LocatorName 系、SchematicWorkspaceName / FolderName /
DatasetName / DiagramName、RepresentationClassName、
UnknownDatasetName、FileName、ShortcutName 等。它们不代表书签
能打开要素；名称体若未接入时仍按未知新对象停在对象头，不跨对象推断。
该分类闭合的是公开实现清点，不替代原生 IName::Open、返回对象 QI
及真实非空书签的运行验证。

## NetCDF 表名称

NetCDFDB.dll 10.1.0.3035（SHA-256
`e78ea582fdd66f45dfa717eb22346e9f691e1bb4e26587a1d09f72b0d1bc5ebd`）
的 NetCDFTableName QI `0x7ae2eff0` 首先比较 `0x7ae5ffac` 的
IName IID，命中后在 `0x7ae2f015` 返回完整对象的 `+0x10`。
书签复用 Load `0x7ae2fdc0` 对应的已知表名读取器。
构造测试覆盖对象键、五个空子槽、后继书签字符串和截断回滚。
真实书签宿主和 Open 结果仍待 ArcMap 10.1 验证。

## 数据库表名称

GdbCore.dll 10.1.0.3035（摘要见 FileGDB 与查询名称段）的
DBTableName QI `0x708d7cc0` 在 `0x708d7d0b` 比较
`0x70ab84e4` 的 IName IID，命中后由 `0x708d7d25` 返回
完整对象的 `+0x10`。书签复用 Load `0x708d7a40` 对应的读取器。
构造测试从无版本字段的首串读到书签名称，并检查截断后游标和键回滚。
DBTableName 的实际书签宿主、Open 结果及 ArcMap 10.1 人工验证尚待补充。

## CAD 图纸名称

CadFDB.dll 10.1.0.3035（摘要及持久化入口见
[旧表名称取证](mxd-terra-round9-old.md#caddrawingname)）的
CadDrawingName 主虚表 `0x6cad93d4` 指向 QI `0x6cab6b60`。
该函数在 `0x6cab6b67` 取 `0x6cad911c` 的 IName IID，
命中后在 `0x6cab6b85` 返回对象 `+0x10`。
书签复用 Load `0x6cab7030` 对应的名称读取器。构造测试验证
三串、名称键、后继书签名及逐前缀截断的回滚。
原生 Open 的结果和实际书签工程仍待 ArcMap 10.1 验证。

## ReferencedTableName

MosaicDB.dll 10.1.0.3035 的 QI `0x7a59a9eb..0x7a59aa05`
返回 IName，书签复用 Load `0x7a59b300` 对应的包装体读取器。
同版 objdump 在 `0x7a59b32b / 0x7a59b330` 确认其版本上限
为有符号 short 1，共享读取器据此接受所有非正版本。
详见[模块摘要及子槽取证](mxd-terra-round9-old.md#referencedtablename)。
构造书签验证负版本、子表键、后继字符串及失败回滚。
实际书签宿主和原生 Open 结果仍待验证。

## 几何网络名称

GdbCore.dll 10.1.0.3035（摘要同数据库表名称）的
GeometricNetworkName 构造路径 `0x709b8633` 安装主虚表
`0x70ad05b8`。QI `0x709b87d0` 比较 `0x70ab84e4` 的 IName
IID，命中后在 `0x709b87f5` 返回对象 `+0x10`。书签复用 Load
`0x709b8ca0` 对应的读取器。构造测试覆盖名称键、空数据集槽、后继
书签字符串及截断回滚。实际书签工程和原生 Open 结果仍待验证。

## TopologyName

GdbCore.dll 10.1.0.3035（摘要同数据库表名称）的 TopologyName
RTTI 给出主虚表 `0x70aca364`，其 QI `0x7095e160` 在
`0x7095e167` 比较 IName IID，命中后在 `0x7095e185`
返回对象 +0x10。Load `0x7095e5c0` 的
`0x7095e5e7–0x7095e5ec` 采用有符号版本上限 1。
书签复用现有名称体读取器，并与其他宿主共用有符号版本门。
构造测试覆盖负版本、两个名称串、空 IDatasetName、后继书签
字符串和截断回滚。真实书签宿主、Open 返回对象和 ArcMap
人工验证仍待补充。

## FeatureDatasetName

GdbCore.dll 10.1.0.3035（摘要同 TopologyName）的
FeatureDatasetName 主虚表 `0x70ad03e8` 指向 QI `0x709b6560`，
命中 IName 时在 `0x709b6581` 返回对象 +0x10。
Load `0x709b7c90` 在 `0x709b7cc2–0x709b7cc7` 使用有符号
上限 1，接受负版本。书签复用原有名称体，包括四串、标志、
WorkspaceName 槽及子槽停止语义。构造测试覆盖负版本、空工作
空间、后继书签字符串以及逐字节截断回滚。实际书签宿主、
Open 返回对象和 ArcMap 人工验证仍待补充。

## CoverageName

CoverageFDB.dll 10.1.0.3035 的 CoverageName 主虚表
`0x6e181324` 指向 QI `0x6e0c2f30`。IName IID 不命中
外层专用分支，`0x6e0c2ff7–0x6e0c3007` 转交完整对象
+0x1c 的聚合接口。该成员连接由 `0x6e0c2e2b` 创建的
GdbCore FeatureDatasetName，后者已确认支持 IName。
外层 Load `0x6e0c3360` 在 `0x6e0c338e/0x6e0c3393`
使用有符号上限 1。详见[模块摘要及委派 Load](mxd-terra-round9-old.md#coveragefeatureclassname-与-coveragename)。

书签复用 CoverageName 读取器。构造测试覆盖负外层版本、原始 LONG、
委派的名称体、后继书签名和逐字节截断回滚。只登记外层实际对象键。
真实书签宿主和原生 Open 结果仍待 ArcMap 10.1 验证。

## WorkspaceName

同版 GdbCore.dll 的 WorkspaceName 主虚表 `0x70ada828`
指向 QI `0x70a26e30`。`0x70a26e37` 比较 IName IID，
`0x70a26e55` 返回对象 +0x10。Load `0x70a27950` 在
`0x70a2799d/0x70a279a2` 通过有符号 short 判断上限 1。
书签复用现有 WorkspaceName 读取器，包括路径缓存及子槽停止。
构造测试覆盖负版本、空属性集、后继书签字段及截断回滚。
真实书签宿主、原生 Open 结果和 ArcMap 人工验证仍待补充。

## RasterDatasetName

用 RasterDB.dll 10.1.0.3035 原始 PE 复核
`0x7c1335b8` 的 IName 虚表。类的主 QI 返回完整对象 +0x10，
持久化 Load `0x7c0ba5b0` 对应已确认的共享栅格名称体。
模块摘要、类标识及[原生字段顺序](mxd-luna-followup-rasterdatasetname-20261118.md)
与栅格图层分派相同。书签复用该体读取器及工作空间子槽处理。
构造测试覆盖控制值 4、四串、空工作空间、两个后继 LONG、
书签名及每个截断前缀的回滚。真实书签宿主和原生 Open
结果仍待 ArcMap 10.1 验证。

## RasterDatasetName83

同一 RasterDB.dll 10.1.0.3035 的 RasterDatasetName83 主虚表
`0x7c133858` 指向 QI `0x7c0bc8f0`。普通接口查询在
`0x7c0bc974` 委派给 `0x7c0b9af0`，IName 返回完整对象 +0x10。
书签复用 [Load 及可选 RasterIO 记录读取器](mxd-10.1-raster-layer-tail.md#rasterdatasetname83)。
构造测试覆盖有无记录、记录后的书签文本与对象边界、逐字节截断回滚。
真实书签宿主和原生 Open 返回对象仍待 ArcMap 10.1 验证。

## RasterBandCollectionName

复用同版 RasterDB.dll 的 IName 与 IPersistStream 取证，见
[波段名称与集合](mxd-10.1-raster-layer-tail.md#波段名称与集合)。
Load `0x7c052da0` 的共用读取器已接入 FeatureBookmark。
构造书签读取集合版本 2、内联 RasterDatasetName 和 LongArray，
确认波段索引按顺序保留重复项，三个键在同一对象表登记；
后继书签字符串及逐字节截断回滚均纳入测试。
真实书签宿主及原生 Open 结果仍待 ArcMap 10.1 验证。

## NetCDFRasterDatasetName

NetCDFDB.dll 10.1.0.3035（摘要同 NetCDF 表名称）中，
主 QI `0x7ae28bf0` 在 `0x7ae28bf7` 比较 IName IID，
命中后在 `0x7ae28c15` 返回对象 +0x10。Load
`0x7ae29e30` 在 `0x7ae29e74/0x7ae29e78` 按有符号 LONG
判断上限 2。书签复用[共享名称体](mxd-10.1-raster-layer-tail.md)，
该读取器据此允许负版本通过版本门。构造书签覆盖变量名、v1
特有字符串与包络槽、维度标签对象键、后继书签名及逐字节回滚。
真实书签宿主和原生 Open 返回值仍待 ArcMap 10.1 验证。

## CacheRasterDatasetName

MapServerLayer.dll 10.1.0.3035 的 CacheRasterDatasetName
主 QI `0x79e21ec0` 接受 IName，Load `0x79e22a40`
对应[共享栅格名称体](mxd-10.1-raster-layer-tail.md)。书签复用
该读取器。构造测试覆盖原始版本字、两串、空工作空间和瓦片读取器、
非空包络与后继书签字段，以及逐字节截断回滚。真实书签宿主和
原生 Open 结果仍待 ArcMap 10.1 验证。

## MosaicDatasetName

同版 MosaicDB.dll 的主虚表 `0x7a6026ac` 指向 QI
`0x7a3f4ab0`。`0x7a3f4af1` 引用 `0x7a5ff008` 的
IName IID，命中后在 `0x7a3f4b0c` 返回对象 +0x10。
书签复用 [Load `0x7a3f5b30` 对应的共享名称体](mxd-10.1-raster-layer-tail.md#mosaicdatasetname)。
构造测试覆盖负版本、v4 标量与字符串数组子键、后继书签名和逐字节截断。
真实宿主及原生 Open 结果仍待 ArcMap 10.1 验证。

## FgdbRasterDatasetName

FgdbRasterDB.dll 10.1.0.3035 的构造指令 `0x6f933a5a`
安装主虚表 `0x6f9474d0`。其 QI `0x6f933c50` 在委派名称
已经建立时，于 `0x6f933c84` 比较 IName IID，命中后
在 `0x6f933c94` 返回完整对象 +0x10。书签复用 Load
`0x6f934910` 对应的委派名称和 RasterIO 读取器。
见[模块摘要、记录边界和样本来源](mxd-luna-deep-fgdb-raster-20261118.md)。

回归测试将参考工程 /Maps 中 `0x500a..0x51d9` 的真实名称对象
装入构造书签，验证委派名称键、工作空间键、RasterIO 结束对、
后继书签名以及每个截断前缀的回滚。真实书签宿主及原生
Open 结果仍待 ArcMap 10.1 验证。

## FunctionRasterDatasetName

FunctionRasterDB.dll 10.1.0.3035 的主虚表 `0x6fd45750` 指向
QI `0x6fc9d8a0`，在 `0x6fc9d8b9` 比较 `0x6fd4422c`
的 IName IID，命中后在 `0x6fc9d8d4` 返回对象 +0x10。
书签复用 [Load `0x6fc9dcf0` 对应的名称体](mxd-10.1-raster-layer-tail.md#函数栅格名称)。
构造测试覆盖 IdentityFunction 新键及 v7 后置字符串，验证
后继书签文本和逐字节截断回滚。真实宿主和原生 Open
结果仍待 ArcMap 10.1 验证。

## ISRasterDatasetName

ImageServerLayer.dll 10.1.0.3035 的 ISRasterDatasetName RTTI
对应主虚表 `0x78031cb4`。QI `0x780123b0` 在
`0x780123c9` 比较 `0x78030630` 的 IName IID，命中后
于 `0x780123e4` 返回对象 +0x10。书签复用
[Load `0x78012bb0` 对应的共享读取器](mxd-10.1-raster-layer-tail.md)。
构造用例验证 v4 名称中的后置字符串、IdentityXform 新键、
后继书签名及逐字节截断回滚。真实书签宿主和原生 Open
结果仍待 ArcMap 10.1 验证。

## ImageServerName

同版 ImageServer.dll 的主 QI `0x77f4f4e0` 在
`0x77f4f529` 比较 IName IID，命中后于
`0x77f4f544` 返回完整对象 +0x14。书签复用
[Load `0x77f4f7f0` 的共享读取器](mxd-10.1-image-server-layer-tail.md#imageservername-对象体)。
构造测试覆盖普通属性集新键、书签名和逐字节截断回滚。
真实书签宿主和原生 Open 结果仍待 ArcMap 10.1 验证。

## AccessRasterDatasetName 与 SdeRasterDatasetName

同版 RasterJET.dll 的主虚表 `0x7c6fce38` 指向 QI
`0x7c6f5ac0`，在 `0x7c6f5b09` 比较 IName IID。
SdeRasterDB.dll 的主虚表 `0x7f62fce8` 指向 QI
`0x7f61d890`，委派成员建立后在 `0x7f61d8c4` 比较
`0x7f62e918` 的同一 IID。两类均返回完整对象 +0x10。
书签复用[各自的委派名称和可选 RasterIO 读取器](mxd-10.1-raster-layer-tail.md#access-与-sde-栅格名称)。
构造测试覆盖各类有无记录、Access 有 tag 7、SDE 直接结束、
后继书签名以及逐字节截断回滚。真实书签宿主及原生 Open
结果仍待 ArcMap 10.1 验证。

## InternetTiledLayerName 与 AISImageServiceName

MapServerLayer.dll 10.1.0.3035 的 InternetTiledLayerName QI
`0x79e36b30` 与同版 ImageServer.dll 的 AISImageServiceName QI
`0x77f011f0` 均把 IName 映到完整对象 +0x14。
[模块摘要、Load 与接口证据](mxd-10.1-raster-layer-tail.md#瓦片图层与-ais-影像服务名称)
已用于栅格名称读取器，FeatureBookmark 复用同一分派。
构造测试验证瓦片名称的 short、LONG 和空 ITileReader 及 AIS
名称的 LONG 和三串，检查后继书签文本、边界和逐字节截断回滚。
真实书签宿主及 Open 结果仍待 ArcMap 10.1 验证。

## WCSCoverageName

OGCClient.dll 10.1.0.3035 的 WCSCoverageName 主 QI
`0x7b424610` 将 IName 映到完整对象 +0x14。书签复用
[Load `0x7b424bd0` 的覆盖名称及连接槽读取器](mxd-10.1-raster-layer-tail.md)。
构造书签验证 BSTR 覆盖标识、v3 连接名称、属性集回引、书签文本和
逐字节截断回滚。真实书签宿主及原生 Open 结果仍待 ArcMap 10.1 验证。

## WMSConnectionName 与 WMTSConnectionName

同一 OGCClient.dll 10.1.0.3035 的 RTTI 和 esriGISClient 类型库
确认两类的 IName 视图均位于完整对象 +0x18，IPersistStream 位于
+0x1c 并委派给共用 Load `0x7b420ee0`。FeatureBookmark 复用
[现有 OGC 连接名称分派](mxd-10.1-raster-layer-tail.md)，保留原类标识。
构造两类 v3 连接，验证属性集新键和回引、后续书签名及逐字节截断回滚。
真实宿主、原生 Open 结果和 ArcMap 人工验证仍待补充。

## WCSConnectionName

OGCClient.dll 10.1.0.3035 的 WCSConnectionName RTTI 对应
主虚表 `0x7b44fb50`。QI `0x7b420a40` 的通用分支在
`0x7b420c1e` 委派给 `0x7b414c90`，后者在 `0x7b414d03`
比较 `0x7b453460` 的 IName IID，命中后于 `0x7b414d38`
返回完整对象 +0x18。直接书签槽沿用共用连接名 Load
`0x7b420ee0` 的读取规则。构造 v3 连接验证原 CLSID、
属性集新键与回引、后继字段和逐字节截断回滚。真实书签
宿主和 Open 结果仍待 ArcMap 10.1 验证。

## RasterTypeName

MosaicDB.dll 10.1.0.3035 的 QueryInterface `0x7a45b890` 将
RasterTypeName 的 IName 映到完整对象 +0x18。FeatureBookmark
复用[已确认的 Load `0x7a45c590` 读取规则](mxd-10.1-raster-layer-tail.md#rastertypename)。
构造书签验证两个字符串、有符号 InstanceID、内嵌 MosaicDatasetName、
后继书签文本和逐字节截断回滚。真实书签宿主、原生 Open 结果和
QGIS 人工检查待验证。

## NetworkDatasetName

ArcMap 10.1.0.3035 的 NALayer 通过同一 IName IID 读取真实
NetworkDatasetName 对象。GdbNetwork.dll 的 GetClassID `0x71044240`
和 Load `0x71044ff0` 已由[原生取证](mxd-luna-deep-layer-masking-20261118.md)
确认。书签复用 NALayer 已使用的对象体读取器，保留 IDatasetName
和 IWorkspaceName 槽。构造测试验证字段、后继书签文本和逐字节
截断回滚。真实书签宿主、原生 Open 结果和 QGIS 人工检查待验证。

## TinName 与 TerrainName

ArcMap 10.1.0.3035 的 3D 图层属性和 TerrainLayer 都通过
IName 装载地表名称。书签复用 [TinDB.dll Load `0x803540e0`](mxd-10.1-raster-layer-tail.md)
及 [Terrain.dll Load `0x80170130`](mxd-luna-deep-layer-masking-20261118.md#terrainname)
的读取规则。两类都读版本和三条字符串，TinName 的尾槽是
IWorkspaceName，TerrainName 的尾槽是 IDatasetName。构造测试覆盖
两类分派、空子槽、后继书签文本和逐字节截断回滚。真实书签宿主、
原生 Open 结果和 QGIS 人工检查待验证。

## LasDatasetName

使用 objdump 补查 10.1.0.3035 的 LasDataset.dll PE32，SHA-256 为
`2f116940021eb5264dcc578f0e42385b0e4f4fa6e0acfac62ced4cced4ca1f3d`。
RTTI `0x78604720` 指向 LasDatasetName。QI `0x785adc20` 比较
`0x785f4650` 的 IName IID，匹配后在 `0x785adc45` 返回完整对象
+0x10。IPersistStream 视图位于 +0x18，虚表 `0x785f45d4` 的
GetClassID `0x785ad990` 从 `0x785f38c0` 复制
`2029A994-9BC0-4094-A1C7-E5381869E4E3`，与类型库一致。

Load `0x785ae120` 读取 short，并在 `0x785ae14b` 以有符号上限 1
校验。在 `0x785ae16b / 0x785ae175 / 0x785ae17f` 读取三个 AfCore
String，再在 `0x785ae196` 调用 LoadObject，所请求 IID 为
`FADD975C-E36F-11D1-AA81-00C04FA33A15`（IWorkspaceName）。
Save `0x785ae080` 对称写出上述字段。构造测试覆盖负版本、
超上限版本、新建工作空间、后继书签文本与逐字节截断回滚。
三个字符串的业务含义、真实书签宿主、原生 Open 与 QGIS
人工检查待验证。

## CadastralFabricName

核对 CadastralFabric.dll PE32 10.1.0.3035，SHA-256 为
`ccaff2b3cd3379b7a7630ea6f2a41c06c75ef6f68969e8ec8f51f2f05133bfd6`。
objdump 与 PE RTTI 共同定位类描述符 `0x6c2d12e0`。
QI `0x6c1fa440` 在 `0x6c1fa4f7` 比较 IName IID，匹配时
于 `0x6c1fa515` 返回完整对象 +0x18。持久化虚表 `0x6c29d63c`
的 GetClassID `0x6c1fae00` 写出 `0x6c296400` 的
`5C947220-FFB5-4E71-A059-AF201AE081A6`，与同版类型库一致。

Load `0x6c1fae40` 依次读取有符号上限为 1 的 short、两个
AfCore String，再由 `0x6c1faed4` 和 `0x6c1faefe` 读取
IDatasetName（`89E75917-C287-11D1-AA77-00C04FA33A15`）和
IWorkspaceName（`FADD975C-E36F-11D1-AA81-00C04FA33A15`）。
Save `0x6c1faf20` 确认字段顺序。构造测试覆盖空数据集槽、
新建工作空间、后继书签文本、未知数据集类与逐字节截断回滚。
字符串业务含义、真实书签宿主、原生 Open 和 QGIS 人工验收待查。

## AGSServerObjectName 与 AGSServerConnectionName

ArcMap 10.1 的 esriGISClient 类型库列出两个 AGS 名称类的 IName，
CLSID 分别为 `6C22971C-D450-4B4D-9422-EE96A40FACC5` 和
`CBA35C3F-EDEF-408F-8B51-510784C78EB9`。书签复用
[AGSClient.dll 10.1.0.3035 的持久化布局](mxd-10.1-raster-layer-tail.md)
和瓦片读取器使用的对象体分派。objdump 核对对象名的 `0x697e85be`
与连接名的 `0x697e5335` 都比较 `0x698e8174` 的 IName IID，
分别在 `0x697e85f3` 和 `0x697e536a` 返回完整对象 +0x18。对象名 Load `0x697e9b30` 读取 BSTR
字段与连接名称槽，连接名 Load `0x697e6070` 读取属性集及 v2 的
AfCore 成员 String。构造测试覆盖直接连接、嵌入连接、对象键、
后继书签文本及逐字节截断回滚。真实书签宿主、原生 Open 和
QGIS 人工验收待验证。

## FileName

在[已核对身份的 SystemCore.dll 10.1.0.3035](mxd-terra-round9-old.md#filename-与-shortcutname-的旧表槽判定)
中，PE RTTI `0x800a62e4` 指向 FileName，持久化虚表
`0x8006f8dc` 关联 Load `0x7ffc3730` 和 Save `0x7ffc37b0`。
objdump 显示 Load 在 `0x7ffc376a` 比较有符号 short 上限 1，
再在 `0x7ffc3783` 调用 AfCore 自由函数 ReadString
（导入槽 `0x8006b228`，输出 BSTR）。Save 在 `0x7ffc37f7`
调用对应的 WriteString。构造测试覆盖负版本、超上限版本、
UTF-16 BSTR、后继书签字段及逐字节截断回滚。静态证据显示
FileName 的 Open 写空输出并返回 S_FALSE，真实书签出现情况
与 ArcMap/QGIS 人工检查待验证。

## ShortcutName

同版 SystemCore.dll 的 RTTI `0x800a6b78` 和持久化虚表
`0x800727fc` 将 ShortcutName 的 Load、Save 定位到
`0x7ffdc250`、`0x7ffdc310`。Load 对 short 使用有符号上限 1，
在 `0x7ffdc2a4` 读取 BSTR，在 `0x7ffdc2e4` 以
`0x8006f8fc` 的 IName IID 调用 LoadObject。Save 在
`0x7ffdc359` 写字符串，并于 `0x7ffdc387` 写出子对象。
GetClassID `0x7ffdbe50` 从 `0x8007282c` 复制
`3BEB09E4-3941-4A07-9D1A-EC2B43BA7D50`。

子槽沿用书签 IName 分派和同一引用表。为限制解析栈，Rust
对连续的新建 ShortcutName 设置 16 层上限。构造测试覆盖
FileName 子对象、登记类回引、书签文本边界和事务回滚。
静态证据显示 ShortcutName 的 Open 返回 S_FALSE 且输出为空。
真实书签出现情况及 ArcMap/QGIS 人工验收待验证。

## RepresentationClassName

objdump 补查 [RepresentationDB.dll 10.1.0.3035](mxd-terra-round9-old.md#representationclassname-在旧表槽中的-open)。
GetClassID `0x7cb284d0` 返回 `4E74AA22-A1B6-47D4-9914-20F8C6C2B699`。
持久化虚表 `0x7cb425e4` 的 Load `0x7cb29260` 在 `0x7cb2928b`
校验 short 的有符号上限 1，在 `0x7cb292ab / 0x7cb292b5 /
0x7cb292bf` 读取三个 AfCore String。LoadObject 调用
`0x7cb292ec` 使用 `0x7cb4262c` 的 IWorkspaceName IID。
Save `0x7cb29310` 同序写出。构造测试覆盖负版本、三条字符串、
空工作空间槽、后继书签字段和逐字节截断回滚。
真实书签宿主及 ArcMap/QGIS 人工验收待验证。

## SchematicDatasetName

ArcMap 10.1 的 esriSchematic 类型库将
`333DAE77-1AEB-447D-8E83-FE043E84A671` 列为 IName 实现。SchematicDB.dll 的 QI `0x7d6947b0` 比较
`0x7d7092f0` 的 IName IID，匹配时于 `0x7d6947d1` 返回对象 +0x10。
书签复用[由 SchematicDB.dll 10.1.0.3035 Load `0x7d695340` 确认的布局](mxd-terra-round9-table.md)，
读取有符号版本、三条 AfCore String 和 IWorkspaceName 槽。
构造测试覆盖后继书签名称、未知工作空间类和逐字节截断回滚。
真实书签宿主、原生 Open 和 QGIS 人工验收待验证。

## RouteMeasureLocatorName

ArcMap 10.1 的 esriLocation 类型库将
`8CC373A6-2121-11D4-9FC2-00C04F6BDF06` 列为 IName 实现。
书签复用[路线事件名称取证](mxd-terra-round9-old.md)所确认的
Load `0x7cc7cad0` 和基类 Load `0x7cc52540` 布局。基类的路线名称
沿用既有分派，遇未闭合子体时回滚整个书签。构造测试覆盖 v2
基类特有尾段、后继书签字段和逐字节截断。真实书签宿主、
原生 Open 和 QGIS 人工验收待验证。

## UnknownDatasetName

按 [GdbCore.dll 10.1.0.3035 镜像身份及既有 Open 取证](mxd-terra-round9-old.md#unknowndatasetname-在旧表槽中的-open)
复核 PE RTTI 和 objdump。类描述符 `0x70b34bd0` 属于
FdbUnknownDatasetName，注册 CLSID `06783DB1-E5EE-11D1-B0A2-0000F878082E`
位于 `0x70ac322c`。QI `0x709ba910` 的局部分支比较 IName 和
IDatasetName。回退 `0x70a60800` 比较的三个 IID 常量位于
`0x70a8841c`、`0x70a8846c`、`0x70ac8cd0`，均与
ObjectStream 普通对象请求的 IPersistStream IID `00000109-0000-0000-C000-000000000046`
不同。未匹配分支在 `0x70a608ec` 清空输出并返回 E_NOINTERFACE。
因此该内置实现的新对象没有可供普通书签对象流调用的 Load。

构造用例使用注册 CLSID 并紧接可解码的书签字符串，确认读取仍返回
Unsupported，回滚书签游标和新键，保留先前登记的键。
结论限于该镜像的内置实现。ArcMap/QGIS 人工验收未进行。

## SchematicFolderName

在已核对 SHA-256 的 SchematicDB.dll 10.1.0.3035 中，PE RTTI
`0x7d72a128` 关联持久化虚表 `0x7d70d574`。GetClassID
`0x7d6e7fd0` 返回 `9DAB0502-6139-4310-9FA0-1A0EDCB91C7B`，
与 esriSchematic 类型库一致。QI `0x7d6e7250` 比较
`0x7d7092f0` 的 IName IID，匹配时返回对象 +0x10。Load `0x7d6e80c0`
检查有符号 short 上限 1，于 `0x7d6e810b / 0x7d6e8115 /
0x7d6e811f / 0x7d6e8129` 读取四条 AfCore String，
在 `0x7d6e8140` 请求 `0x7d709370` 的 ISchematicDatasetName。
Save `0x7d6e8030` 的字段顺序与之对应。

书签复用已有的示意图数据集名称槽读取器。构造测试覆盖内嵌数据集、
两级对象键、后继书签字段边界和逐字节截断回滚。
字段业务语义、真实书签宿主、原生 Open 和 QGIS 人工验收待验证。

## SchematicDiagramName

同版 SchematicDB.dll 的 RTTI `0x7d729ba8` 对应
SchematicDiagramName，持久化虚表为 `0x7d70c2c0`。
GetClassID `0x7d6d7e00` 对应 CLSID
`E6B54966-9B84-42EE-B456-2E0DEB8159BC`，主 QI
`0x7d6d80f0` 对 IName 返回完整对象 +0x10。
Load `0x7d6d88c0` 检查有符号 short 上限 1，读取三个
AfCore String。随后调用 String::Empty 清空运行时字段，
并于 `0x7d6d8944` 以 `0x7d709380` 的 IID
`4560DEDE-1591-4699-BF88-D856FD46F194` 调用 LoadObject。
同版 SchematicDiagramClassName 的接口查询在 `0x7d6d6091`
引用该 IID。Save `0x7d6d8840` 写出三串和子对象。

构造用例覆盖三串、嵌套图表类名、后继书签字段以及错类和逐字节截断
回滚。真实书签宿主、原生 Open 和 QGIS 人工验收待验证。

## SchematicWorkspaceName

同版 SchematicDB.dll 的 RTTI `0x7d72a5f4` 关联持久化虚表
`0x7d70ebe4`。GetClassID `0x7d6f5ba0` 对应
`AF54E472-0A8A-4CDA-A9ED-B350A0BA9EBB`。QI `0x7d6f5520`
比较 `0x7d7092f0` 的 IName IID，在 `0x7d6f5545` 返回对象 +0x10。
Load `0x7d6f5c00` 检查有符号 short 上限 1，在
`0x7d6f5c4b / 0x7d6f5c55 / 0x7d6f5c5f` 读取三个 AfCore String，
然后在 `0x7d6f5c76` 用 `0x7d709350` 指向的 IWorkspaceName IID
调用 LoadObject。Save `0x7d6f5ca0` 对称写出三串和子对象。
书签复用与 SchematicDatasetName 相同的字段布局，保留类身份。
构造测试覆盖有符号版本、工作空间新键、后继书签字段及逐字节
截断回滚。真实书签宿主、原生 Open 和 QGIS 人工验收待验证。

## LocatorWorkspaceName

Geocoding.dll 10.1.0.3035 的 SHA-256 为
`e5dc7d6cf515b7c7e9fd9e0342780818d261c2762ebbd348c5c2fc318c71819c`。
PE RTTI `0x71550e98` 关联持久化虚表 `0x714fa8a0`，
注册 CLSID 为 `9685CAF0-BF13-4283-B388-A5730352C778`。
QI `0x71367150` 比较 `0x714f6454` 的 IName IID，匹配时返回
对象 +0x10。Load `0x71367ac0` 检查有符号 short 上限 2，
在 `0x71367b4f / 0x71367b5d` 读取两个 AfCore String。
v1 在 `0x71367b97` 通过 IName IID 读取普通对象，其余版本
在 `0x71367bcf` 请求 IUnknown。后续接口转换使用已读取的对象。

书签共用现有名称分派，消费空槽、回引或已支持名称的新对象。
LocatorWorkspaceName 与 ShortcutName 共用 16 层嵌套限制。
构造测试覆盖有符号版本、v1 内嵌 FileName、其余版本空槽、
后继书签字段边界和截断回滚。v2 IUnknown 槽的其他持久化类、
真实书签宿主、原生 Open 和 QGIS 人工验收待验证。

### IUnknown 子槽的接口复核

沿 Geocoding.dll 10.1.0.3035 的 Load `0x71367ac0` 跟踪
IUnknown 子对象的后续 QueryInterface。以同版 72 个 Desktop
类型库核对帮助函数的 IID 名称。

| QI 帮助函数 | 请求接口 |
| --- | --- |
| `0x71368170` | IWorkspaceName |
| `0x71368220` | IName |
| `0x713682d0` | IAGSServerConnectionName |
| `0x71368380` | IAGSServerConnection |
| `0x71368430` | IAGSServerObjectName |

后三个接口的公开内置类分别为 AGSServerConnectionName、
AGSServerConnection、AGSServerObjectName。前后两个名称类已有
持久化读取器。AGSClient.dll 10.1.0.3035（SHA-256
`3bebe94f58b3aed1dca1294aecaf8e080f235a92b9c6aa51376e16ae7cbe351c`）
中的 AGSServerConnection（CLSID `B49DEFD0-85C0-46F4-918B-1FB7E02A8C70`）
由 RTTI `0x6990d3d4` 定位。QI `0x697c83c0` 及其回退
`0x697c1230` 均无 IPersistStream 分支。普通对象流要求此接口，
所以读取器保持该类的新对象停止点。

构造 v2 书签验证可持久化的 AGSServerConnectionName 能读到
后继书签文本，将同一子槽改为 AGSServerConnection 则回滚。
原生转换路径、其他注册实现和真实书签中的子类仍待运行取证。

Geocoding.dll 10.1.0.3035 的 `0x71367bcf` 先读取 IUnknown，
接口转换完成后由 `0x71367d93` 返回成功，转换不再读流。
Rust 在该入口复用 SystemCore PropertySet 持久化读取器。
构造输入验证 v2 的对象结束位置及引用键，v1 的 IName 新对象
路径遇同一类时回滚。尚无该组合的实档或人工验证。

SystemCore 10.1.0.3035 在 `0x7ffd0063` 按键定位原实例，再查询
宿主请求的接口。构造回引以 TableName 类标识指向已登记的
PropertySet。v2 保留登记类并读完书签，v1 退回书签起点并保留
此前登记的键。该组合尚无实档或人工验证。

同一 IUnknown 入口也复用 [UID 对象体读取器](arcmap-10.1-featurelayer-tail.md)。
构造 v2 书签验证 UID 字段、后继书签文本及 UID 截断时的回滚。
v1 的 IName 槽拒绝已登记的 UID 回引。尚无该组合的实档或人工验证。

### LocatorWorkspaceName 的保存成员

同摘要 Geocoding.dll 的持久化表 `0x714fa8a0` 指向 Save
`0x71367db0`。在 `0x71367dda` 以 `0x714f6244` 的
short 表 `[1, 2]` 选择写出版本。两条 String 之后，
`0x71367e1b` 先取持久化接口 `+0x10` 的名称成员。
该成员非空，或文档版本为 0 时，走 `0x71367e4f`
的普通 SaveObject。其他可写版本在该成员为空时，取
`+0x14` 的连接名称成员，并在 `0x71367e35` 写出。
Load 在 `0x71367c5d` 查询 IName 回填前者，在
`0x71367c73` 查询 IAGSServerConnectionName 回填后者。
静态取证将常规写侧候选约束到这两个成员；其他注册类
仍可通过 IUnknown 读取入口出现，需实档或运行证据确定实例。

###### IUnknown 槽的公开实现闭合

Geocoding.dll 的 v2 IUnknown 入口只继续查询 IWorkspaceName、IName、
IAGSServerConnectionName、IAGSServerConnection 和 IAGSServerObjectName。
10.1 Desktop 类型库中，前三者与 IAGSServerObjectName 的可持久化实现已有
读取器：WorkspaceName/FileName 走共享 IName 分派，PropertySet 与 UID 是
通用 IUnknown 实现，AGSClient 的 AGSServerConnectionName 和
AGSServerObjectName 各有独立读取体。AGSServerConnection 的 QI 回退链没有
IPersistStream，证实不能作为普通新对象出现，读取器保留停止点。

构造书签已覆盖 PropertySet、UID、AGSConnectionName、对应同键回引以及
AGSServerConnection 的负例。Save 只从名称成员或连接名称成员写对象，二者
均在上述清单内。由此，内置可持久化实现已闭合；运行期注册的其他
IUnknown 实现仍无法由类型库清单证明，本地 246 份文件也未检出
LocatorWorkspaceName 实档，ArcMap/QGIS 人工验收待补。

在同一批 246 份文件、3,447 条流中搜索完整 CLSID，
未命中 LocatorWorkspaceName。该结果只覆盖本地明文标识。
ArcMap/QGIS 人工验收尚未执行。

## LocatorName

同版 Geocoding.dll 的 PE RTTI `0x71550d68` 对应持久化虚表
`0x714f8978` 与注册类 `C24FFE64-88BE-11D3-9F66-00C04F6BDF06`。
GetClassID `0x7135d870` 从 `0x714f8a88` 复制该 CLSID。
QI `0x7135dbd0` 比较 `0x714f6454` 的 IName IID，在 `0x7135dbf1`
返回对象 +0x10。Load `0x7135e1e0` 检查有符号版本上限 1，
读取四条 AfCore String 后在 `0x7135e260` 以同一 IName IID
调用 LoadObject。Save `0x7135e280` 写出对应字段。

书签子槽复用已有名称分派及其 16 层深度上限。构造测试覆盖新建
LocatorWorkspaceName 子对象、后续书签文本、超上限版本和逐字节
截断回滚。四条字符串的业务含义、真实书签宿主、原生 Open
及 ArcMap/QGIS 人工验收待验证。

## GPDataTypeName

objdump 与 PE RTTI 复核使用 10.1.0.3035 的 FeatureDataElements.dll
（SHA-256 `7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`）
及 DECoreLib.dll（SHA-256
`a57d35741decebe0765e8942268a934990763f52813b55eadf126de7d3042c2f`）。
RTTI `0x6f680704` 对应持久化虚表 `0x6f66102c`，CLSID
`960CB02A-8CAF-442B-ACF7-6B6256FC19F9` 由 GetClassID `0x6f6226c0`
从 `0x6f6595a4` 复制。QI `0x6f6228b0`
匹配 `0x6f65b8ec` 的 IName IID，返回对象 +0x10。

外层 Load `0x6f622b90` 读取有符号上限为 2 的 short，再委派
DECoreLib 的 GPName::Load `0x6e954a00`。外层版本小于 2
时，在基类之后于 `0x6f622c03` 额外读取 IUID 槽。
GPName::Load 检查有符号上限 3，读取四个 AfCore 自由函数
ReadString 的 BSTR。基类版本 3 于 `0x6e954ad8` 读取 IUID 槽，
版本小于 2 于 `0x6e954b34` 读取第五个 BSTR。两个 UID 槽
均请求 `1714D59B-FB22-11D1-94A2-080009EEBECB`。
Save `0x6f622c60` 和 GPName::Save `0x6e954c00` 对应新版布局。

构造测试覆盖版本组合、UID 新键和回引、后继书签字段和截断回滚。
字段业务含义、真实书签宿主、原生 Open 和 QGIS 人工验收待验证。

## GPMultiValueTypeName

GpObjects.dll 10.1.0.3035 的 SHA-256 为
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896`。
PE RTTI `0x74800b5c` 关联持久化虚表 `0x747b25a4`，
GetClassID `0x746f0ca0` 对应
`35DE3370-678E-40FB-9B7E-FFAF08224B99`。QI `0x746f0810`
于 `0x746f0817` 比较 IName IID，于 `0x746f0835` 返回 +0x10。
Load `0x746f0d00` 读取有符号上限为 1 的 short，
再于 `0x746f0d68` 以 `0x747ab0ec` 的 IGPName IID
`17A47938-E1ED-4D82-A1D1-D274465FCBC4` 调用 LoadObject。
Save `0x746f0d90` 写出版本和同一个子槽。

书签共用名称读取和深度预算，并按 IGPName 类型约束接受已支持的
GPDataTypeName 和 GPMultiValueTypeName。构造测试覆盖内嵌 GP
数据类型、后继书签字段、错类及逐字节截断回滚。
其余 IGPName 实现、真实书签宿主、原生 Open 和 QGIS 人工验收待查。

## GPFunctionName

同版 GpObjects.dll 的 RTTI `0x7480046c` 对应持久化虚表
`0x747b01f4`，GetClassID `0x746e0ee0` 对应
`9A332F42-377F-4213-954B-B68CC8B9CE46`。esriGeoprocessing 类型库
声明该类实现 IName 与 IGPName。

Load `0x746e0f20` 读取有符号上限为 4 的 short，通过导入槽
`0x747a3650` 调用 DECoreLib 的 GPName::Load。外层版本小于 2 时在
`0x746e0f99` 读取 IUID。v3 起在 `0x746e101d / 0x746e1051`
读取两个 32 位值，中间在 `0x746e1039` 调用 ReadString 读取 BSTR。v4 在 `0x746e1080` 再读一个 32 位值。
Save `0x746e10e0` 对应新版布局。截断时回滚整个书签及引用表。

构造测试覆盖外层 v1–v4、共享 GPName 基类和 GPMultiValueTypeName
中的嵌套 v4 对象。数值业务含义、真实书签宿主、原生 Open
和 ArcMap/QGIS 人工验收待验证。

## GPSATopoFeaturesTypeName

GPSACore.dll PE32 10.1.0.3035 的 SHA-256 为
`0aa35b1be22c61742f36a651679e3028c363c40eebe859cda285fa6c6c2a5292`。
PE RTTI `0x74946cd8` 对应持久化虚表 `0x749319a8`。
GetClassID `0x748f9960` 对应
`AA10557F-0B72-4335-90AD-00655B0D8BBE`。QI `0x748f9600`
对 IName、IGPName、IGPDataTypeName 分别返回 +0x10、+0x14、+0x18。

Load `0x748f99c0` 的有符号版本上限为 4，v4 仅消费版本。
较早版本读取有符号记录数，非正数跳过循环。每条在
`0x748f9a43` 请求 IGPDataTypeName，版本小于 2 在
`0x748f9a6d` 另请求 IGPDomain，随后读 AfCore 成员 String
与 LONG。v3 在 `0x748f9ad3` 追加 IUID。Save `0x748f9b70`
写 v4。当前 v2–v3 分派支持已确认的数据类型和 UID，
更早版本已支持空域以及下述 GPNumericDomain、GPFileDomain、GPRangeDomain 与 GPWorkspaceDomain 的已确认布局，遇其余未确认类时回滚。

构造书签验证多值名称中的 v2–v4 子对象、旧记录、后继字段边界
和逐字节截断回滚。旧域子体、真实书签宿主、原生 Open 及
ArcMap/QGIS 人工验收仍待验证。

同版 72 个 Desktop 类型库共列出四个公开 IGPName 类，
GPMultiValueTypeName 子槽已接入这四类。GPSATopoFeaturesTypeName
内部旧 IGPDomain 槽作为独立缺口继续跟踪。

### GPNumericDomain

同版 GpObjects.dll 的 RTTI `0x74800ecc` 对应持久化虚表
`0x747b296c`，类标识为 `ADDDE180-3922-48F7-87C8-342FFAE41161`。
QI `0x746f2390` 在 `0x746f23c9` 比较 IGPDomain IID，匹配时
返回完整对象 +0x10。Load `0x746f2800` 接受有符号版本 <=1，
随后按 short、double、short、short、double 读取，
两个 double 的导入槽为 `0x747a31b0`。Save `0x746f28c0` 同序写出。

书签旧记录读取空、新建 GPNumericDomain 或登记类匹配的回引，
保留 double 的磁盘位。构造测试覆盖三种槽值、后继字段边界及
逐字节截断回滚。其余域类以及 ArcMap/QGIS 人工验收待查。

### GPFileDomain

同版 GpObjects.dll 的 PE RTTI `0x7480041c` 对应持久化虚表
`0x747b0068`，类型库 CLSID 为 `3EDC8E3A-FF87-47E1-AF34-09BB4CB22DA9`。
QI `0x746df850` 于 `0x746df889` 比较 IGPDomain IID，
匹配时返回 +0x10。Load `0x746e0490` 检查有符号 short 上限 1，
于 `0x746e04dc` 读取有符号 int32 字符串计数，非正数跳过循环。
循环在 `0x746e0516` 调用 AfCore 成员 String::Read。
Save `0x746e0560` 对应同一字段顺序。

构造旧版拓扑记录验证有符号计数、多个字符串、后继字段边界及
截断和超量计数回滚。真实 ArcMap 书签及 QGIS 人工验收待验证。

### GPRangeDomain

同版 GpObjects.dll 的 RTTI `0x74800ecc` 对应持久化虚表
`0x747b3e20`，类型库 CLSID 为 `5B2241C0-A61C-11D5-931D-0080C71A3226`。
Load `0x746f7020` 检查有符号 short 上限 1，随后读取一个
LONG，再于 `0x746f70fb` 和 `0x746f711e` 调用 AfCore 全局
Variant Read（IAT `0x747a32bc`）。Save `0x746f71e0` 同序写出。
端点复用[紧凑 VariantStream 布局](arcmap-10.1-variant-stream.md)；
非空对象端点的宿主行为见下段。构造旧版拓扑记录验证 LONG、两个
紧凑数值端点、后继字段边界及逐字节截断时的回滚。
真实 ArcMap 书签及 QGIS 人工验收待验证。

GPRangeDomain 的两个全局 Read 调用直接传入宿主 IStream。
AfCore 全局 Read `0x68a7b9a0` 对 VT_DISPATCH、VT_UNKNOWN
转发 LoadObject，使用宿主 ObjectStream 键表。Rust 共用现有
Variant 对象体分派。构造测试以 PropertySet 验证新键、第二端点
回引、未知类停止和逐字节截断回滚。真实工程中非空端点的类分布
及其在 ArcMap 中的语义待验证。

#### 端点的原生赋值

GpObjects.dll 10.1.0.3035 的 `0x746f7820` 在
`0x746f784b` 创建 `F84C6C1A-47FF-11D2-9933-0000F80372B4`，
并在 `0x746f7878` 查询 `FCB6BF32-475D-11D2-9932-0000F80372B4`。
esriGeoDatabase.olb 将两者定名为 RangeDomain 和 IRangeDomain。
GPRangeDomain 把两个已读出的 Variant 分别交给该接口
+0x10、+0x18（`0x746f7186`、`0x746f71ab`）。
这两次调用发生在流中的两个 Variant 已经读取之后。

同版 GdbCore.dll（SHA-256
`ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`）
在 `0x709345bb` 比对 IRangeDomain IID，命中时返回对象 +0x60。
其 `0x70ac5764` 表中上面两槽指向 `0x709348e0`、
`0x709349d0`。两入口调用 OleAut32 ordinal 12
VariantChangeType，目标 VARTYPE 为 5（VT_R8）。
转换成功才将临时 Variant 复制到端点成员，失败直接返回 S_FALSE。
因此流上允许读到对象值，赋值阶段却要求能转换为数字。
此证据解释了为何不能从 GPRangeDomain 的端点语义枚举流中
对象类；未知类仍需以具体流或可复现写方取得证据。
尚未进行 ArcMap 人工验证。

#### 端点的原生保存

GPRangeDomain::Save `0x746f71e0` 初始化两个临时 Variant，
从内部 IRangeDomain 的 +0x0c 与 +0x14 取值
（`0x746f72a6`、`0x746f72e4`），再分别调用 AfCore 全局 Write
（`0x746f72b4`、`0x746f72f2`）。它从内部范围对象取得
端点值，因此上一节的 Load 即使曾看到对象，也没有将原始输入
Variant 直接转交给 Save。

对 GdbCore 10.1.0.3035 的内部 RangeDomain，两个槽进入
`0x70934870`、`0x70934960`。字段类别为 0–3 时，从各自成员
调用 OleAut32 ordinal 11（VariantCopy），包括通过 setter
存入的 VT_R8。类别为 5 时通过 ordinal 12 转成 VT_DATE，
失败返回 S_FALSE。这个静态链覆盖默认持有的 RangeDomain 和
正常 setter 路径。读取器继续保留合法输入中的原始 Variant，
其他来源的对象值仍需实际流或写方证据。
未在 ArcMap 中验证。

#### 对象端点的原生读入与重存

隔离 32 位 Wine 配置同版 GpObjects.dll、GdbCore.dll 和
SystemCore.dll 的原生工厂。向新的 ObjectStream 送入构造的
GPRangeDomain v1，两个端点分别是 VT_UNKNOWN 的空 PropertySet
对象（键 1）和 VT_R8 的 11.5。Load 返回 S_OK，准确停在
哨兵 `0xa5` 前。使用独立原生 ObjectStream 重存也返回 S_OK，
输出 40 字节，端点分别变成 VT_I2 的 0 和 VT_R8 的 11.5。
这与 Load 先读对象而后由内部范围域做数值转换的静态路径相符。

Rust 回归按原输入保留 PropertySet 端点和键，并核对第二端点
与流位置。探针输入为构造记录，真实 MXD 中的对象端点类分布及
ArcMap/QGIS 人工验收仍待验证。

同一原生探针将第二端点替换成首个 PropertySet 的同键回引，
两次 Variant 仍按 VT_UNKNOWN 表示。Load 返回 S_OK，消费 76
字节，下一字节为哨兵。重存得到 34 字节，两个端点均为 VT_I2
的 0。Rust 回归确认首端点定义对象键，第二端点只消费对象头并
保留回引，后继字节保持对齐。

#### UID 对象端点

沿用 GpObjects.dll 10.1.0.3035（SHA-256
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896`）
及上述同版 GdbCore、SystemCore 原生探针。构造 GPRangeDomain v1，
依次写入 VT_UNKNOWN 的默认 UID（键 1）与该 UID 的同键回引。
原生 Load `0x746f7020` 返回 S_OK，后继哨兵为 `0xa5`。
Save `0x746f71e0` 经新 ObjectStream 写出 34 字节，两个端点
均为 VT_I2 的 0。Rust 回归按输入保留 UID 和回引，并核对
子对象登记及流尾。真实宿主、其余 Variant 类与 ArcMap/QGIS
人工验收仍待验证。

#### Point 对象端点

沿用上述 GpObjects、GdbCore、SystemCore 10.1.0.3035 原生探针，
加入同版 Geometry.dll（SHA-256
`c57d154f207ee249adc69136574cf274771370ff93a15eb0be5682ce828f0d47`）
写出的默认 Point v2。第一个 VT_UNKNOWN 端点定义 Point 键 1，
第二个 VT_UNKNOWN 端点引用同一键。Load `0x746f7020` 返回
S_OK，后继哨兵为 `0xa5`。Save `0x746f71e0` 通过新的
ObjectStream 写出 34 字节，两个端点均为 VT_I2 的 0。
Rust 回归保留原始 Point 类型、子对象键及第二端点回引。
真实 MXD 宿主及 ArcMap/QGIS 人工打开尚未验证。

#### 对象端点共享分派审计

同版 GpObjects.dll 的 Load `0x746f7020` 在 `0x746f70fb`、
`0x746f711e` 调 AfCore Variant Read，经 IAT `0x747a32bc`
进入 `0x68a7b9a0`。Save `0x746f71e0` 在 `0x746f72b4`、
`0x746f72f2` 写出两个端点。默认 GdbCore RangeDomain 的
`0x709348e0`、`0x709349d0` 把 setter 值转成 `VT_R8`。按这条静态路径推断，
经这些 setter 写入的对象端点在重存时会成为数值零；本轮未对该分支做原生重存
探针，前文 PropertySet、UID、Point 探针只覆盖直接载入并保存对象端点的路径。

`read_variant_object_body_10_1` 的 Rust 可读集合不是原生
Variant 完整类清单。普通 ObjectStream 也无法完成 GPRangeDomain2、
GPCodedValueDomain2、GPHistoricalMarker 的私有接口体往返，不能把
残留对象头当空体。FeatureDataElements.dll 的同版 SHA-256 为
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`。

新增四项构造回归，覆盖 UID、Point 新键和回引、键 19 已存在时的
同键回引、所有逐字节截断前缀在空表和预置表下的游标及引用表回滚、
未知类回滚、Point 正文 42 字节精确成功和 41 字节失败，以及记录
长度 81 的 `InvalidData`。这些结果仅验证 Rust 读取边界。真实
MXD 中的其他 Variant 类、外部 COM 和私有宿主仍需分别取证，
ArcMap/QGIS 人工验收未执行。

##### 端点返回值与无类白名单复核（2027-01-02）

复核 GpObjects.dll 10.1.0.3035（SHA-256
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896`）
的 `GPRangeDomain::Load` `0x746f70ef–0x746f71d6` 与
GdbCore.dll 10.1.0.3035（SHA-256
`ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`）
的 `RangeDomain::put_MinValue` `0x709348e0`、
`put_MaxValue` `0x709349d0` 反汇编：

- `GPRangeDomain::Load` 仅检查两次 AfCore 全局 `Variant::Read`
  （`0x746f70fb`、`0x746f711e`）的返回值；随后在
  `0x746f7186`、`0x746f71ab` 调用 `IRangeDomain` `+0x10` 与 `+0x18`
  后**不检查返回 HRESULT**，直接清除脏标志（`[edi+0x14]=0`）并于
  `0x746f71d0` 返回 `S_OK`。
- `RangeDomain` 的两个 setter 仅以 `VariantChangeType(..., VT_R8)`
  （`0x70934910`、`0x70934a00`）作为唯一类型门，失败时返回
  `S_FALSE`（`1`）且不修改内部端点。
- 两者均无 CLSID 白名单或黑名单。静态层面除已验证的 PropertySet、
  UID、Point 外，任何可被 `ObjectStream::LoadObject` 构造且支持
  `IPersistStream` 的 COM 类都能通过 `Load` 并静默忽略数值转换失败；
  不存在可由静态分析穷举的有限类集合。其余实际出现的类仍需真实
  MXD 流或可复现写方证据。未做 ArcMap/QGIS 人工验收。

#### GPRangeDomain 的有符号版本门

同摘要 GpObjects.dll 10.1.0.3035 在 Load 的
`0x746f70b0/0x746f70b6` 对 short 执行有符号 CMP 1 / JLE。
在同一 Point 端点探针中，将版本分别改成 `0x8000`、0 和 2。
前两者仍读取 Point 及后继同键回引，Load 返回 S_OK，哨兵
保持可读，重存仍为 34 字节。版本 2 返回 `0x80004005`。
Rust 回归覆盖这三个额外值，确认保留输入版本、旧版本端点
边界及超限时未登记端点。真实旧档及人工打开仍待验证。

#### 端点保存的接收者

复核上述 GpObjects.dll 10.1.0.3035 的构造入口 `0x746f6820`。
`0x746f68bc` 在完整对象 +0x1c 安装 IPersistStream 表
`0x747b3e20`，`0x746f6898` 把完整对象 +0x38 的地址送入 EDI。
`0x746f68ca` 清空该槽，随后 `0x746f68d0` 调用
`0x746f7820`。后者于 `0x746f7878` 将该槽作为
IRangeDomain 接口查询的输出地址。Save 在
`0x746f7290` 与 `0x746f72ce` 读取持久化接口相对 +0x1c，
换算成完整对象偏移均为 +0x38。构造和默认保存由此落在同一个
RangeDomain 成员上。

源域复制入口 `0x746f7560` 取源端点值，再调用当前成员的
setter。该路径复制端点值，当前成员保留构造器取得的接口。
因此不能用外部来源的 IRangeDomain getter 能返回对象，
来证明默认 GPRangeDomain 的 Save 能写出对象端点。
待核对的对象类仍需来自具体宿主记录或能产生该记录的写入路径。
本节为静态反汇编取证，尚未进行 ArcMap/QGIS 人工验收。

#### 复制路径与介质筛查

GPRangeDomain 的 +0x18 接口表 `0x747b3e00` 中，
`0x746f7560` 先在 `0x746f75cf`、`0x746f75e4` 从源
IRangeDomain 取两个端点，再在 `0x746f760d`、`0x746f762f`
送入目标持有的 IRangeDomain +0x10、+0x18。该复制入口
继续经过目标对象的数值转换。按 AfCore 10.1 的跳表
`0x68a7bab0` 复核，Rust 的 GPRangeDomain 紧凑 Variant
分派与原生支持的类型集合一致。

读取已提取的 10.1 介质 132 条和 10.8 介质 136 条
`/Maps`、`/PageLayout` 流，按 Windows 字节序搜索
GPRangeDomain 和底层 RangeDomain 的完整 CLSID，两组均
无命中。该筛查只覆盖这些流中的明文标识，无法据此排除
其他宿主的对象型端点。真实宿主和 ArcMap 人工验证仍开放。

#### 工具箱流中的旧 GPRangeDomain 端点

用 CLI inspect/extract 搜索参考样本及本地 10.1/10.8 提取
资料中的 MXD、MXT、LYR、SXD、3DD 和 TBX。按整文件
SHA-256 去重后有 246 份文件，读出 3,447 条至少 16 字节的流。
搜到 25 处旧 GPRangeDomain CLSID，全部来自 Desktop 10.8
工具箱。Data Management Tools（摘要前缀 `abb371cd2070`）
的 /Tool324 有一处，Spatial Statistics Tools（`8ece4121efe9`）
有 24 处。GdbCore RangeDomain CLSID 无匹配。

按 10.1 Load 布局逐处对位。22 处在 CLSID 后紧接 short 1
及 LONG 3，/Tool27、/Tool28、/Tool30 各有一处在两者之间
多一个四字节值，符合带键前缀。所有候选的两个端点标签都是
VT_R8，每项随八字节数值。这是局部字节对位，尚未逐个走通
工具箱父记录的分派。结果为 10.8 介质交叉证据，其他对象端点
与 ArcMap 10.1 人工验收待验证。

#### 参数记录中的工具箱范围域

以 Desktop 10.1 的 MSFT 类型库 GUID 表和名称表匹配
上节 10.8 Spatial Statistics Tools 的两个范围域宿主。
GeoprocessingLib.dll 10.1.0.3035 的 GPParameterBase::Load
在 `0x71d749ac` 读依赖计数，在 `0x71d74a23` 读域对象。
两份记录在 UID 之后都有两个定宽 LONG，第二个为零，
与该顺序一致。

| 流 | 参数入口 | 范围对象 | 端点与后继 |
| --- | --- | --- | --- |
| /Tool8 | `0x658` 为 GPParameter CLSID，紧随 short 7 | `0x773` 为 GPRangeDomain CLSID，`0x783` 为体 | VT_R8 的 1 与 100，`0x79d` 为后继 short，`0x79f` 为 GPLong CLSID |
| /Tool27 | `0x3990` 为 MdParameter CLSID，键 143，随后 short 1、short 8 | `0x3ae1` 为 GPRangeDomain CLSID，键 146，`0x3af5` 为体 | VT_R8 的 0 与 999999999999999，`0x3b0f` 为后继 short，`0x3b11` 为 MdVariable CLSID，键 147 |

这两个局部对位连接了参数域槽、范围体和后继值槽。
/Tool27 的 48 字节片段（对象头、对象体和后继 short）已用于共享
域槽的 Rust 回归，验证键 146、两个端点的原始值及 46 字节边界。
/Tool27 的基类版本 8 超过 10.1 入口上限 7，完整参数体仍需
额外的版本证据。工具箱顶层分派和 ArcMap 10.1 人工验收尚待核对。

#### GPRangeDomain2 的持久化流要求

FeatureDataElements.dll 10.1.0.3035（SHA-256
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`）
中，GPRangeDomain2 的 RTTI 对应对象 +0x18 的持久化表
`0x6f6612e0`。Load `0x6f625320` 在 `0x6f625369`
先从对象的 +0x1c 接口取得类标识，再经 `0x6f5f2860`
对输入流查询 IPersist（IID 常量 `0x6f658614`）。
它在 `0x6f625391` 读取流的 GetClassID，在
`0x6f62539b` 比较两份标识。查询失败或标识不匹配时，
`0x6f6253ac` 返回 E_FAIL，尚未读取对象体。

匹配后，`0x6f6272c0` 对流查询 IID
`3F16827A-04F1-11D4-A059-00C04F6BDD84`，
`0x6f627330` 从内部对象查询 IID
`DF18FE0A-84BA-11D2-AB61-000000000000`。
`0x6f6253fd` 将前者传给后者的 +0x14。Save
`0x6f625440` 的前段执行同样的类标识比较。
因此旧 GPRangeDomain 的 short、LONG 和端点布局
不能直接用于这个类。匹配流的实现、实际字节边界和真实
ArcMap 宿主仍待核对。

#### GPCodedValueDomain2 的持久化流要求

同一 FeatureDataElements.dll 的 GPCodedValueDomain2 持久化表
为 `0x6f66143c`，Load 为 `0x6f6264d0`。
`0x6f62651d` 调用对象 +0x1c 表的 `0x6f623b20`，
后者复制 `0x6f6616bc` 的类标识
`83B0AAE8-01AC-4C74-949C-DCB8C2BBD629`。
Load 经 `0x6f5f2860` 查询输入流的 IPersist，比较其
GetClassID 输出，查询失败或比较失败时在 `0x6f626562`
返回 E_FAIL。匹配时 `0x6f627410` 再查询专用接口，
并在 `0x6f6265b1` 调其 +0x0c。与之对应，
GPRangeDomain2 的类标识比较所用常量位于
`0x6f6616ac`，值为 `2BFAEDBF-D251-452F-B39D-5C7A9D318478`。

先前核对的 SystemCore.dll 10.1.0.3035 非聚合 ObjectStream
（主 QI `0x7ffcf3f0`，回退 `0x800533e0`）没有 IPersist
分支，两个类在该宿主中都无法通过读取前的接口检查。
专用流的产生路径及其真实 MXD 宿主仍待验证，
未进行 ArcMap 人工验证。

#### 二代值域在普通流上的保存结果

复核同版 FeatureDataElements.dll 的 Save 完整分支，
GPRangeDomain2 在 `0x6f62549c` 遇到空 IPersist 指针
会跳到 `0x6f6254c4` 返回 S_FALSE；类标识不匹配也在
释放临时接口后到达同一出口。GPCodedValueDomain2 在
`0x6f626643` 与 `0x6f626661` 执行等价检查，
失败时在 `0x6f62666b` 返回 S_FALSE。两条失败路径均
没有写对象体。匹配时后者在 `0x6f626692` 查询专用接口，
随后在 `0x6f6266ab` 委派写出。读侧 `0x6f627410`
所用专用 IID 位于 `0x6f66174c`，值为
`2FDA4582-1973-430C-916E-C732A6AD45EB`。

普通键控 ObjectStream 会在委派 Save 前写对象头和新键，
因此不能仅凭这两个返回分支把文件中见到的对应对象认定为
可跳过的空体。Rust 继续在这两类处保留未解析边界。
专用流的具体布局、宿主对 S_FALSE 的处理和真实工程
仍待运行取证，未进行 ArcMap 人工验证。

#### 普通 ObjectStream 对 S_FALSE 的处理

同摘要 SystemCore.dll 10.1.0.3035 的 ObjectStream 写入口
`0x7ffcf7e0`，在常规新对象路径 `0x7ffcfd34` 写出
16 字节 CLSID，登记键后在 `0x7ffcfe05` 写四字节键。
普通 IPersistStream 分支在 `0x7ffcff16` 调对象虚表 +0x18
的 Save，并跳回 `0x7ffcfd90`。该处对返回值做有符号检查，
非负值进入 `0x7ffcfebc` 的清理路径，最终在 `0x7ffcfee7`
返回 S_OK。该路径不撤销已写出的头或键。

因此，如果二代值域进入这一普通新对象分支，并因缺少匹配
IPersist 而返回 S_FALSE，写调用可成功结束并留下已登记的
对象头，之后没有该类写出的体字节。此结论只覆盖所述条件，
现有解析仍保留停止位置。真实 MXD 中是否由上层阻止写出、
是否存在其他可读取包装，以及 ArcMap/QGIS 人工验收仍待核对。

#### GPCodedValueDomain 成员保存的边界

同摘要 GpObjects.dll 10.1.0.3035 的 GPCodedValueDomain::Save
在 `0x7469b99e` 写成员数，随后在
`0x7469b9b5..0x7469b9c3` 从持久化接口相对 +0x30
的数组逐项取指针，直接交给 AfCore SaveObject。循环没有按
CLSID 或按成员接口筛除对象，只在 `0x7469b9cc..0x7469b9ce`
对返回值作负值检查。因此，若二代值域或历史标记已经进入
该成员数组，且 SaveObject 走上述普通新对象分支，该循环可在
留下无体对象头后接着写下一项。

反向的 `0x7469b751` 对所有成员请求 IGPValue，
`0x7469b75c` 遇负值即在 `0x7469b788` 返回 E_FAIL；
成员必须先通过子对象读取才会追加到数组。

10.1 Geodatabase 互操作元数据的 IGPCodedValueDomain 方法顺序
将 AddCode 对位到 +0x1c。GpObjects.dll 主 QI `0x7469a800`
在 `0x7469a807` 比较该接口 IID，在 `0x7469a825`
返回完整对象 +0x34。PE 虚表 `0x747aacac` 的 +0x1c
指向 `0x7469af10`。该方法首先拒绝空值指针，然后在
`0x7469af47` 对传入的 IGPValue 调 AddRef，并在
`0x7469af55` 用 `0x7469cb80` 追加至值数组。到达追加点前
未按 CLSID 筛选。其数组地址相对接口为 +0x14，换算到
IPersistStream +0x1c 视图为 +0x2c，与 Load 追加目标一致。
该证据确认初次追加前的条件，后续索引维护及真实工程中成员的
使用仍需核对。
以上为静态对位，未进行 ArcMap/QGIS 人工验收。

#### 二代值域的委派接口接收者

同摘要 GdbCore.dll 10.1.0.3035 中，常量 `0x70ab80e0`
与 GPRangeDomain2 请求的 `3F16827A-04F1-11D4-A059-00C04F6BDD84`
相同。PE RTTI 将主表 `0x70ac564c`、`0x70ab7e20`
分别绑定 RangeDomain、CodedValueDomain。两张主表的 QI
`0x70934550 / 0x708d3770` 均比较该 IID，命中时在
`0x709345a7 / 0x708d37c7` 返回完整对象 +0x14。
这是已核对的接口实现。两类的 QI 分别经
`0x70934651..0x709346ea`、`0x708d3881..0x708d391a`
将 IPersistStream 和 IPersist 返回到 +0x24。该接口 +0x0c
分别指向 `0x70934d80 / 0x708d4820`，从
`0x70ac323c / 0x70ab80a0` 复制 CLSID
`F84C6C1A-47FF-11D2-9933-0000F80372B4` 和
`F84C6C1B-47FF-11D2-9933-0000F80372B4`。
两者均与 GPRangeDomain2 在 `0x6f62539b` 比较的
`2BFAEDBF-D251-452F-B39D-5C7A9D318478` 不同，因此以这两个
具体对象充当流会在前置检查失败。实际提供匹配类标识的宿主仍待查。

FeatureDataElements.dll 的 `0x6f6253fd` 在上述接口的
+0x14 槽传入内部对象查询得到的 IDomain。
GPCodedValueDomain2 则在 `0x6f626586` 从持久化接口
相对 +0x30 计算实参地址，在 `0x6f6265b1` 交给专用流接口
+0x0c。对已提取的 Desktop DLL 文件扫描完整 IID 字节，
后者的 `2FDA4582-1973-430C-916E-C732A6AD45EB` 仅命中
FeatureDataElements 的查询常量。该扫描覆盖已提取文件中的
字面 IID，仍需核对间接生成或其他宿主。未进行 ArcMap/QGIS 人工验收。

### GPWorkspaceDomain

同版 GpObjects.dll 的 RTTI `0x74801e84` 对应持久化虚表
`0x747b9c94`，类标识为 `0238381E-083F-4D29-933D-09B46ECCCF73`。
QI `0x7475a090` 在 `0x7475a0fb` 比较 IGPDomain IID，
匹配时返回 +0x10。Load `0x7475a7c0` 接受有符号 short 版本
<=1，然后在 `0x7475a80c` 读有符号 int32 计数。正计数逐项
由 `0x7475a839` 读取 LONG。Save `0x7475a880` 对称写出。

构造旧记录覆盖负计数、有符号列表值、后继字段边界以及截断和
超量计数回滚。列表值的业务含义、真实 ArcMap 书签和 QGIS
人工验收待验证。

### GPDatasetDomain

同版 GpObjects.dll 的 RTTI `0x747ff86c` 对应持久化虚表
`0x747ac768`，类标识为 `507CDA98-CEFD-4BFC-BF14-21A41B773E2D`。
QI `0x746ab560` 在 `0x746ab5cb` 比较 IGPDomain IID，匹配时
返回 +0x10。Load `0x746abec0` 检查有符号 short 上限 1，
在 `0x746abf0c` 读取有符号 int32 计数，正计数逐项读取 LONG。
随后无条件读取四个 short（`0x746abf6d / 0x746abf7f /
0x746abf91 / 0x746abfa3`）。Save `0x746abfd0` 同序写出。

构造测试覆盖正计数、负计数时仍读取四个 short、后继书签文本
及逐字节截断回滚。字段含义、真实书签及 ArcMap/QGIS 人工验收待验证。

### GPFeatureClassDomain

同版 GpObjects.dll 的 RTTI `0x747ffb38` 对应持久化虚表
`0x747adeb8`，CLSID 为 `652EC5FF-1772-49AB-B7C7-439143D44D56`。
QI `0x746c63f0` 在 `0x746c645b` 比较 IGPDomain IID，匹配时返回 +0x10。
Load `0x746c71e0` 检查有符号 short 上限 3，读取带有符号
计数的 LONG 列表和两个 short。v2 起在 `0x746c72d6` 至
`0x746c7314` 读取四个附加 short。v3 在 `0x746c7335` 起
读取第二个带有符号计数的 LONG 列表。Save `0x746c73a0`
对应 v3 布局。构造测试覆盖 v1–v3、后续书签字段和截断回滚。
字段业务含义、真实书签及 ArcMap/QGIS 人工验收待验证。

### GPArcInfoItemDomain

GpObjects.dll 10.1.0.3035 的 RTTI `0x747feeb4` 对应持久化虚表
`0x747a9618`，CLSID 为 `01C5FF8C-E01B-4A6D-A965-E7E30249E641`。
QI `0x74692c00` 在 `0x74692c39` 比较 IGPDomain IID，匹配时
返回 +0x10。Load `0x746935c0` 检查有符号 short 上限 1，
随后读取有符号计数与 LONG 列表。计数为非正时跳过列表，
仍在 `0x74693667` 读取一个 LONG，再在 `0x74693683` 至
`0x746936b9` 读取四个 short。Save 入口为 `0x746936e0`。

构造测试覆盖正负计数、尾部字段、后续书签文本和逐字节截断回滚。
字段含义、真实书签及 ArcMap/QGIS 人工验收待验证。

### GPFieldDomain

同版 GpObjects.dll 的 RTTI `0x7480011c` 对应持久化虚表
`0x747af028`，注册 CLSID 为 `D7FFAFF1-5990-4828-8263-AA93C1C0BD6A`。
Load `0x746d15b0` 使用有符号版本上限 4，先读有符号计数、
LONG 列表和两个 short。v2、v3 分别在 `0x746d1694`、
`0x746d1702` 起追加带有符号计数的 AfCore 成员 String 列表，
v4 在 `0x746d176c` 再读一个 short。Save 入口为 `0x746d17a0`。

构造测试覆盖 v1–v4、负计数字符串列表、后续书签字段和逐字节截断
回滚。字段业务含义、真实书签及 ArcMap/QGIS 人工验收待验证。

### GPMeasureFieldsDomain

GpObjects.dll 10.1.0.3035 的 RTTI `0x74804a08` 对应持久化虚表
`0x747bc378`，类标识为 `C06E2425-30D9-4C9D-8CD3-7FE243B3AFCB`。
QI `0x747792a0` 于 `0x7477930b` 比较 IGPDomain IID，匹配时
返回 +0x10。Load `0x74779a00` 只读取有符号 short，拒绝大于 1
的版本，并清除运行时脏标记。Save `0x74779a50` 只写版本。
构造测试覆盖负版本、超限版本、后继字段及逐字节截断回滚。
真实 ArcMap 书签和 QGIS 人工验收待验证。

### GPRouteIDFieldsDomain

同版 GpObjects.dll 的 RTTI `0x74804a2c` 对应独立 CLSID
`4A4F70B0-913C-4A82-A33F-E190FFA409EA` 和持久化虚表
`0x747bc278`。主 QI `0x74778990` 在 `0x747789fb`
比较 IGPDomain IID，匹配时返回 +0x10。该虚表与
GPMeasureFieldsDomain 共用 Load `0x74779a00`，
Save `0x74778fb0` 同样只写一个 short。

构造测试分别核对两种类的身份、负版本、超限版本、后继字段及
逐字节截断回滚。真实 ArcMap 书签和 QGIS 人工验收待验证。

### GPQueryTableIDsDomain 与 GPQueryTableFieldsDomain

GpObjects.dll 10.1.0.3035 的 PE RTTI 和持久化虚表对应关系如下。

| 类 | CLSID | RTTI | 持久化虚表 | Save |
| --- | --- | --- | --- | --- |
| GPQueryTableIDsDomain | `74F6B060-5EB6-4851-8FFD-8B188A845F37` | `0x74804a74` | `0x747bc0c8` | `0x74777eb0` |
| GPQueryTableFieldsDomain | `9CC43668-43D8-4182-9820-B2D620305BED` | `0x74804a98` | `0x747bbfc4` | `0x747772d0` |

两个虚表共用 Load `0x74779a00`，只读取有符号版本 short，
上限为 1。各自 Save 也只写一个 short。
构造测试核对各自的类身份、负版本、超限版本、后继字段边界
和逐字节截断回滚。真实 ArcMap 书签及 QGIS 人工验收待验证。

### GPVirtualTableDomain

同版 GpObjects.dll 的 RTTI `0x74804a50` 对应持久化虚表
`0x747bc1c8` 和 CLSID `BE355340-B5A9-4432-B2F4-497A50E05115`。
该虚表复用 Load `0x74779a00`，只读有符号 short，版本上限为 1。
Save `0x74778650` 在 `0x7477866d` 写出两个字节。构造测试
核对类身份、负版本、超限版本、后继书签字段和截断回滚。
真实 ArcMap 书签及 QGIS 人工验收待验证。

### GPRouteDomain 与 GPRouteMeasureEventDomain

同版 GpObjects.dll 中，两类的 IPersistStream 虚表共用 Load
`0x74779a00`，只读取有符号 short，版本上限为 1。

| 类 | CLSID | 持久化虚表 | Save |
| --- | --- | --- | --- |
| GPRouteDomain | `193FFF2F-C923-430B-879F-50BF65F61703` | `0x747bbe34` | `0x74775df0` |
| GPRouteMeasureEventDomain | `5B7D4CF9-95E0-4990-AD6E-D25EF89BAEA8` | `0x747bbefc` | `0x74776630` |

各 Save 只写两个字节。构造测试覆盖两类身份、负版本、超限版本、
后续书签字段及逐字节截断回滚。真实 ArcMap 书签和 QGIS 人工验收待验证。

### GPTablesDomain 与 GPLayersAndTablesDomain

GpCoreFunctions.dll 10.1.0.3035 的 SHA-256 为
`7048e718213b98fceae3f57267fcaa52d000287bcd94de42a5d32c27a0dee381`。
PE RTTI 和原生虚表对应如下。

| 类 | CLSID | RTTI | 持久化虚表 | Save |
| --- | --- | --- | --- | --- |
| GPTablesDomain | `5BDA0002-2574-492E-A397-8255FDFF2D58` | `0x7411074c` | `0x73feb6c0` | `0x7382b530` |
| GPLayersAndTablesDomain | `ECE7A40D-C09C-4DA1-BE5D-1A6D17FE6A82` | `0x74110608` | `0x73feaab0` | `0x7381e6e0` |

共用 Load `0x7381e690` 只读有符号 short，版本上限为 1。
两个 Save 均只写 short。构造测试覆盖两类身份、负版本、超限、
后继书签字段与逐字节截断回滚。真实书签及 ArcMap/QGIS 人工验收待验证。

### GPSAGeoDataDomain

GpRasterFunctions.dll 10.1.0.3035 的 SHA-256 为
`2922bd518dedfb15444de5a57fffb22f21c38432cea9b323e4ba931f12eed964`。
RTTI `0x748ba028` 对应持久化虚表 `0x748a9e78` 和 CLSID
`616F905F-756D-46C1-A5E9-A77076C8C740`。Load `0x74894920`
检查有符号 short 上限 1。首个有符号计数控制普通 IName 对象循环，
`0x748949c2` 请求 `0x748a614c` 的 IName IID。随后是两个各带
有符号计数的 LONG 列表，末尾依次为 short 和 AfCore String
（`0x74894b1d / 0x74894b2e`）。Save `0x74894b80` 对应同一顺序。

名称槽复用书签名称分派及现有嵌套上限。构造用例覆盖名称新对象与
回引、负计数、尾部字段及逐字节截断回滚。字段语义、真实书签及
ArcMap/QGIS 人工验收待验证。

### GPSANameDomain 与 GPSATextTableNameDomain

取证来自前述 GPSACore.dll 10.1.0.3035 的 PE RTTI 与 objdump。

| 类 | CLSID | 持久化虚表 | Load | Save |
| --- | --- | --- | --- | --- |
| GPSANameDomain | `C6A78F4E-A1F5-421A-AD8C-C4C9EC854A40` | `0x7492fa74` | `0x748e22f0` | `0x748e2380` |
| GPSATextTableNameDomain | `A51B925A-781E-4A3B-9920-B76FC2C432DA` | `0x749311a4` | `0x748f52b0` | `0x748f5310` |

两类检查有符号 short 上限 1。GPSANameDomain 随后在
`0x748e233d / 0x748e2353` 读取 LONG、short。
GPSATextTableNameDomain 在 `0x748f52f3` 读取 AfCore 成员 String。
构造测试覆盖两类独立身份、尾部字段、后继书签边界和截断回滚。
字段业务含义、真实 ArcMap 书签及 QGIS 人工验收待验证。

### GPSARemapDomain

同版 GPSACore.dll 的 RTTI `0x749469bc` 对应持久化虚表
`0x74930aa4`，CLSID 为 `ACA8516D-30D9-4002-8744-6241350E6F73`。
QI `0x748efb40` 在 `0x748efb79` 比较 IGPDomain IID，匹配时返回 +0x10。
Load `0x748eff50` 检查有符号 short 上限 1，于 `0x748effa8`
读取有符号 LONG 计数，正计数逐项在 `0x748effd9` 读取 LONG。
Save `0x748f0030` 同序写出。构造测试覆盖正负计数、数值、
后继书签边界及逐字节截断回滚。字段业务含义和真实 ArcMap/QGIS
人工验收待验证。

### GPSANeighborhoodDomain

GPSACore.dll 10.1.0.3035 的 RTTI `0x749467c4` 对应虚表
`0x7492ffb0` 与 CLSID `254C70FC-F9F5-4BAF-A039-0C5CD3733805`。
Load `0x748e72b0` 接受有符号版本 <=1，在 `0x748e7308`
读取有符号 LONG 计数，正计数在 `0x748e7339` 逐项读取 LONG。
Save `0x748e7380` 同序写出。构造测试验证正负计数、类身份、
后继书签字段及逐字节截断回滚。列表业务含义及 ArcMap/QGIS
人工验收待验证。

### GPRAFieldDomain

同版 GpRasterFunctions.dll 的 RTTI `0x748b98d0` 对应持久化虚表
`0x748a609c`，CLSID 为 `4B6CA858-5716-4AC3-A2EE-70EE2D29C1BD`。
Load `0x7486a200` 检查有符号 short 上限 1，先读带有符号计数的
LONG 列表，再在 `0x7486a2ab / 0x7486a2c1` 读取两个 short。
随后依次读取两组有符号计数和 AfCore 成员 String 列表，
字符串调用点为 `0x7486a30d / 0x7486a370`。Save 入口为
`0x7486a3e0`。构造测试覆盖负计数、后继字段和逐字节截断回滚。
字段含义及 ArcMap/QGIS 人工验收待验证。

### GPRepresentationLayerDomain

GPCartography.dll 10.1.0.3035 的 SHA-256 为
`325443ba4efaafb9b9e308f8a0aeda90fd2791fdf2353eb17619b8511897bbba`。
RTTI `0x7328236c` 对应持久化虚表 `0x7325e634` 和 CLSID
`821ACB85-5063-48A3-B2D5-3A95F1C8C73D`。Load `0x731f5860`
检查有符号版本上限 2，版本不大于 1 时只消费 short。
v2 在 `0x731f58b7` 读取有符号计数，正计数在 `0x731f58df`
逐项读取 LONG。Save `0x731f5920` 对应 v2 布局。
构造测试覆盖两个版本、正负计数、后续字段和截断回滚。
列表业务含义、真实书签及 ArcMap/QGIS 人工验收待验证。

### GP 注记域

GpObjects.dll 10.1.0.3035 的 PE RTTI 给出三类各自的持久化虚表。

| 类 | CLSID | RTTI | 持久化虚表 |
| --- | --- | --- | --- |
| GPGdbAnnoDomain | `07DB9832-C818-41D3-86D7-138F84B0A33F` | `0x747fee34` | `0x747a9038` |
| GPCovAnnoDomain | `B5C0DBCB-9953-4E01-A753-88C7EC07AF4F` | `0x747fedf8` | `0x747a9100` |
| GPCadAnnoDomain | `C78F0CD6-A4C2-4EAE-A1A9-BC805D135C62` | `0x747fedd8` | `0x747a91c8` |

三类共用 Load `0x74691130` 和 Save `0x74691180`。
Load 只消费一个有符号 short，`0x74691162` 的版本上限为 0。
Save 只写这个 short。构造测试覆盖类身份、负版本、拒绝 v1、
后续书签字段及逐字节截断回滚。真实书签及 ArcMap/QGIS 人工验收待验证。

### GP Coverage 域

同版 GpObjects.dll 的 PE RTTI 定位如下。

| 类 | CLSID | 持久化虚表 | Load | Save |
| --- | --- | --- | --- | --- |
| GPCoverageDomain | `56781190-D49B-11D5-9341-0080C71A3226` | `0x747ac09c` | `0x746a5fd0` | `0x746a6090` |
| GPCoverageFeatureClassDomain | `3FE7B260-CE52-11D5-933A-0080C71A3226` | `0x747ac238` | `0x746a6db0` | `0x746a6ea0` |

前者检查有符号 short 上限 1，在 `0x746a6018` 调用 LoadObject，
请求 `197512A0-CD81-11D5-9339-0080C71A3226`
（类型库中的 IGPCoverageFeatureClassDomain）。后者检查版本上限 2，
读取带有符号计数的 LONG 列表，v2 在 `0x746a6e58 / 0x746a6e6e`
追加 short、LONG。构造测试覆盖直接与嵌套子域、两个版本、
后继字段边界和截断回滚。字段语义及 ArcMap/QGIS 人工验收待查。

### DataElementDomain 与 GPCompositeDomain

同版 GpObjects.dll 的 PE RTTI 分别关联持久化虚表
`0x747a7824` 和 `0x747ab1f8`。类标识为
`B6F39D28-C6F6-45B4-A60C-2601A11BE4BD` 和
`F9AE1125-48EF-412D-AB8C-AD917F3D5F8E`。
两类 Load（`0x7467a150`、`0x746a1490`）都检查有符号
short 上限 1，后读有符号 LONG 计数，非正数跳过列表。
DataElementDomain 在 `0x7467a1d6` 读取 AfCore 成员 String。
GPCompositeDomain 在 `0x746a151f` 以 IGPDomain IID 调用 LoadObject。
对应 Save 入口为 `0x7467a220`、`0x746a1560`。

组合域复用域分派和书签嵌套预算。构造测试覆盖数据元素子域、
回引、后续书签字段及逐字节截断回滚。字段含义、真实书签和
ArcMap/QGIS 人工验收待验证。

### GPFieldInfoDomain 与 GPCodedValueDomain

GpObjects.dll 10.1.0.3035 的持久化虚表、Load 和 Save 分别为
GPFieldInfoDomain 的 `0x747af810 / 0x746d6e00 / 0x746d6ec0`，
以及 GPCodedValueDomain 的 `0x747aac88 / 0x7469b660 / 0x7469b900`。
两类检查有符号 short 上限 1。前者在 `0x746d6e48` 请求
IGPCodedValueDomain（`41DC44A0-D2EB-11D5-933F-0080C71A3226`）。
后者先读取有符号计数与 AfCore String 标签列表，再读有符号值计数，
在 `0x7469b751` 逐项请求 IGPValue。两个计数独立。

GPString Load `0x74703c90` 和 GPLong Load `0x74708ef0`
各读无符号版本（上限 1），再调用 DECoreLib 同版 GPValue::Load
`0x6e955770` 消费两个 short（基类无符号版本上限 1），最后分别读取
AfCore String 和 LONG。合成测试覆盖直接及内嵌编码值域、
两个值类、回引、后继字段和逐字节截断回滚。其余 IGPValue 类、
字段语义及 ArcMap/QGIS 人工验收待验证。

对照 72 个同版 Desktop 类型库，33 个公开 IGPDomain 类均已有分派。
另从 10.1 Desktop 互操作程序集提取直接列出 IGPDomain 的 COM 类
GUID，逐项与 Rust 新对象分派对比。两边各有 33 个 CLSID，集合完全一致，
且新对象与回引均支持这些类。此范围闭合了旧记录的公开域类型分派。
编码值域中的其余 IGPValue 实现及范围域中其余未确认的 Variant 对象类
仍是各自的子槽缺口。

#### 实档首个编码值的类分布

在本篇范围域全流筛查的同一批 246 份文件、3,447 条流中，
找到 575 处 GPCodedValueDomain CLSID。逐处按原生 v1
布局检查标签数、每个字符串的字节长度与终止零、值计数。
515 处可从 CLSID 末尾对位该前缀，60 处需再越过四字节。
局部复核中标签数和值数相等。21 处值列表为空，其余首项
为 GPString 423 处、GPBoolean 129 处、GPLong 2 处，
三类均已支持。GPLong 的 CLSID 为
`30ED7F47-12D9-4C9B-BE8B-7A0AE386E574`。

这轮只核对首项类标识，后续值成员和各自的完整宿主边界
仍待逐项读取。ArcMap 10.1 与 QGIS 人工验收尚未执行。

#### 实档编码值列表的逐项读取

按上述前缀定位 575 处值列表后，逐项读取值对象 CLSID、
可选键、派生与基类版本以及 GPString、GPBoolean、GPLong 的
对象体。该局部读取在全部 575 处走完声明的值数量。
共读取 GPString 35,010 项、GPBoolean 258 项、GPLong 12 项。
例如参考 MXD 的 /Esri ArcToolbox 中，`0x2fcb` 的域
有两个值，读到 `0x3059`。这批记录没有出现其他值类。
完整工具箱父记录及其他实档中的 IGPValue 实现仍待核对，
ArcMap 10.1 与 QGIS 人工验收尚未执行。

#### GPDouble、GPBoolean、GPDate

同版 GpObjects.dll 的持久化虚表和原生读写入口如下。

| 类 | CLSID | 虚表 | Load | Save |
| --- | --- | --- | --- | --- |
| GPDouble | `374C4574-5D6E-4D77-9A67-5489C6BBE932` | `0x747b5900` | `0x74705930` | `0x747059b0` |
| GPBoolean | `66E9D559-5E0E-45B4-ADA8-D7C207BA6B49` | `0x747b530c` | `0x74702c70` | `0x74702cf0` |
| GPDate | `BED6F22B-AD8E-440E-8DD5-B416396B6FD4` | `0x747b56e8` | `0x74704c30` | `0x74704cb0` |

三类均检查无符号版本上限 1，再调用 GPValue::Load。随后
分别读取 8 字节 double、2 字节 short，以及 AfCore
Variant::Read(false)（`0x74704c82`，导入槽 `0x747a32e8`）。
GPDate 复用带 14 字节保留区的 Variant 读取器。构造测试覆盖
负零位模式、布尔 short、VT_DATE、后续书签字段和截断回滚。
真实书签及 ArcMap/QGIS 人工验收待验证。

#### GPLinearUnit 与 GPVariant

GpObjects.dll 10.1.0.3035 的 PE RTTI、持久化虚表和读写入口如下。

| 类 | CLSID | RTTI | 持久化虚表 | Load | Save |
| --- | --- | --- | --- | --- | --- |
| GPLinearUnit | `842DE5C7-80FB-4C41-8621-69DEAD3CC024` | `0x748008c0` | `0x747b1a94` | `0x746ea8b0` | `0x746ea940` |
| GPVariant | `5B82FF5E-3115-40E4-BAC8-E62105CA2811` | `0x74801e2c` | `0x747b9a00` | `0x74758980` | `0x74758a00` |

构造路径分别从 `0x747b1b34` 和 `0x747b9ae0` 复制 CLSID。
QI 在 `0x746ea07b` 和 `0x74758173` 使用编码域请求的同一
IGPValue IID。Load 均先检查无符号 short 版本上限 1，再调用
GPValue::Load。GPLinearUnit 在 `0x746ea905` 和 `0x746ea91b`
按顺序读 double 和有符号 LONG。GPVariant 在 `0x747589d2`
调用与 GPDate 相同的 AfCore Variant::Read(false)，复用带 14 字节
保留区的 Variant 读取器。

构造书签覆盖线性单位数值与有符号单位码、VT_I4、GPVariant 回引、
后续字段和逐字节截断回滚。单位码映射、真实书签及 ArcMap/QGIS
人工验收待验证。

#### GPArealUnit

同版 GpObjects.dll 的 RTTI `0x747fef48` 对应持久化虚表
`0x747a9ca8`。构造函数在 `0x74694aa5` 和 `0x74694ab2`
从 `0x747a9dac` 复制 CLSID `62C28A96-B84E-49F8-ACF5-0B1B5A87EF08`。
QI 在 `0x74694bf9` 使用编码域请求的 IGPValue IID。
GPArealUnit 复用 GPLinearUnit 的 Load `0x746ea8b0`，先读版本和
GPValue 基类，再读 double 和有符号 LONG。独立 Save `0x74695450`
在 `0x746954a4` 和 `0x746954ba` 按相同顺序写值。

构造书签核对面积数值、原始单位码、对象回引、后续字段边界和
逐字节截断回滚。单位码映射、真实书签及 ArcMap/QGIS 人工验收待验证。

#### GPEncryptedString

GpObjects.dll 10.1.0.3035 的 RTTI `0x747ff9c8` 对应持久化虚表
`0x747ad728`。构造函数从 `0x747ad7f4` 复制类标识
`B76CD4DB-843B-4723-B174-A0833095F866`，QI 在 `0x746bf1cb`
使用编码域请求的 IGPValue IID。Load `0x746bf650` 以无符号 short
检查类版本上限 2，调用 GPValue::Load 后，在 `0x746bf6a0` 调用
AfCore 成员 String::Read。Save `0x746bf6d0` 的版本分支最后均
调用成员 String::Write。解析器保留磁盘中的字符串内容。

构造书签覆盖 v2、对象回引、后续字段、超限版本和逐字节截断回滚。
真实书签和 ArcMap/QGIS 人工验收待验证。

#### GPRandomNumberGenerator

GpObjects.dll 10.1.0.3035 的 RTTI `0x74800e24` 对应持久化虚表
`0x747b3c6c`，构造函数从 `0x747b3d38` 复制类标识
`A5C6674B-BCA6-46C8-8205-B5B958EEAEB9`。QI 在 `0x746f4c5b`
使用编码域请求的 IGPValue IID。Load `0x746f5970` 检查无符号
short 版本上限 1，读取 GPValue 基类后在 `0x746f59eb` 和
`0x746f59f6` 依次读取种子和生成器选择码两个 LONG。原生将
0、1、2 之外的选择码回退为 1，再用两个参数初始化内嵌生成器。
Save `0x746f5a40` 按相同顺序写两个 LONG。解析器保留原始选择码。

构造书签验证两个有符号字段、未知选择码、对象回引、后续字段和
逐字节截断回滚。真实书签及 ArcMap/QGIS 人工验收待验证。

#### GPMultiValue

GpObjects.dll 10.1.0.3035 的 RTTI `0x74800aa8` 对应持久化虚表
`0x747b2294`。构造函数从 `0x747b241c` 复制类标识
`6A34BC94-06B2-481B-B104-6663C4A344EF`。QI 在 `0x746ede9b`
接受 IGPValue。Load `0x746ef3b0` 检查无符号 short 版本上限 1，
读取 GPValue 基类后在 `0x746ef429` 读取类型名称对象（请求 IName IID
`4BA33331-D55F-11D1-8882-0000F877762D`）。类型对象为空时跳过
其虚调用，随后在 `0x746ef480` 读取有符号成员计数，仅在计数
为正时于 `0x746ef4ac` 逐项读取 IGPValue。Save 入口是
`0x746ef520`。

空类型槽和递归成员复用编码域的值读取器和对象表。构造书签覆盖
跨列表回引、负计数、后续字段及逐字节截断回滚。真实书签和 ArcMap/QGIS 人工验收待验证。

非空名称在 `0x746ef45f` 调用 IName 虚表 +0x14（Open）。
Save 在 `0x746ef5ac` 调用内嵌数据类型接口的 +0x18 取名称，
并在 `0x746ef5bb` 保存该对象。GpObjects 对应数据类型虚表的
+0x18 导入 DECoreLib::GPDataType::get_FullName，后者返回 IName。
解析复用已有 GP 数据类型名称分派并保留对象回引。构造书签
覆盖非空 GPDataTypeName、嵌套名称回引和逐字节截断回滚。
构造书签还覆盖类型槽内的 GPMultiValueTypeName v1。外层名称
读取内嵌 GPDataTypeName，并由后续 GPMultiValue 和 GPValueTable
通过同一对象键回引。同一用例还验证 GPValueTableTypeName v3
空列定义和 GPSATopoFeaturesTypeName v4 短体，覆盖两个对象之后的
成员计数及同键回引。这些组合基于上文分别核对的 10.1 Load 布局。
构造测试分别从该槽进入当前四种已支持的数据类型名称，并读取
后续成员和回引。同版 GpObjects.dll 的 `0x746ef463` 会传播 Open 失败。
Open 成功后，`0x746ef472` 调用 `0x746a09a0 → 0x746a09d0`，
在 `0x746a0a11` 向返回对象查询 IID
`172A93A9-AFC1-432D-8F04-54B7309BA432`。查询失败时赋空成员，
调用者随后直接在 `0x746ef480` 读取成员计数。解析器按 IName
读取已确认的名称体，构造 GPFunctionName v2 验证后继成员和回引。
该用例只覆盖字节读取，ArcMap 中的 Open 结果和其他候选名称仍待验证。

GpObjects.dll 10.1.0.3035 的多值对象 QI（`0x746ede30`）及其
基类分派（`0x74786fe0`）均无 IName 分支。类型槽按登记类拒绝回引
GPMultiValue。构造输入以 GPDataTypeName 类标识回引宿主多值键，
验证书签游标和引用表整体回滚。尚无原生运行或实档验证。

##### 类型名称的工厂来源

DECoreLib.dll 10.1.0.3035（SHA-256
`a57d35741decebe0765e8942268a934990763f52813b55eadf126de7d3042c2f`）
的 GPDataType::get_FullName 导出为 `0x6e953080`。
`0x6e9530a3` 取实例 +0x2c 的工厂 CLSID，辅助函数
`0x6e953d50` 在 `0x6e953d79` 请求 IUnknown 实例，
在 `0x6e953da6` 查询
`1AFF0D88-E9B8-4571-8DF1-217DCAF48A50`（IGPDataTypeFactory）。
`0x6e9530e9` 将数据类型名传给工厂虚表 +0x14，随后
`0x6e95310b` 对返回对象查询 IName。磁盘上的非空类型名称
因此取决于工厂产物，不能直接把 IGPDataType 的类标识当作 IName。

本机 72 个 10.1 Desktop 类型库公开的 IGPDataTypeFactory
coclass 包括 esriDataInterop 的 FMEDatasetTypeFactory
（`038ADFFD-264F-46B9-A051-FC31E29FB1FB`）和 esriLocation 的
GPGeocodingDataTypeFactory（`ACEEF5EE-F5F0-4824-9E7E-DD6FF465EDAB`）。
仍需在各模块定位工厂 +0x14 返回的实际类，并核对未列在类型库中的
内部工厂及其他 get_FullName 实现。暂无真实 MXD 或 ArcMap 验证。

地理编码工厂的产物已核对。Geocoding.dll 10.1.0.3035
的 SHA-256 为
`e5dc7d6cf515b7c7e9fd9e0342780818d261c2762ebbd348c5c2fc318c71819c`。
主 QI `0x7137ccb0` 比对 `0x714fc670` 的
IGPDataTypeFactory IID，返回对象 +0x10。表 `0x714fc5e0`
的 +0x14 为 `0x7137ce60`。它先按数据类型名选取表项，
再依次调用 `0x7137c9d0` 与 `0x7137d420`，后者在
`0x7137d44b` 以 `0x714fc660` 的
`960CB02A-8CAF-442B-ACF7-6B6256FC19F9` 创建 GPDataTypeName。
配置名称后，`0x7137cb01` 查询 IGPName 返回。现有多值类型
槽已支持该产物。

DataInterop.dll 同版 SHA-256 为
`4757e1b0dae6c9f6132e866246a3960f6b6b39dc0a3814c5ef64af52810592a4`。
磁盘中命中 FME 工厂 CLSID 与工厂 IID，但缺少该 IID 地址的
直接指令引用，仍需核对虚表和实际返回类。对同目录 DLL 的
工厂 IID 筛查还命中 GpObjects、GPSACore、GdbNetwork 等模块。
这些静态常量包含接口请求与声明，尚不能直接计为内部工厂。
真实宿主仍未验证。

FME 的外层工厂是转发对象。DataInterop.dll 的 ATL 包装
`0x6e8d6700` 使用 COM 映射 `0x6e8e4064`；工厂 IID
条目 `0x6e8e4070` 通过 `0x6e8db360` 转发给成员 +0x8。
`0x6e8d127a` 用 CoCreateInstance 初始化该成员，目标 CLSID
为 `D9D29505-58DE-4EBC-A78F-D7F1FB29179D`。

从同一 10.1 安装介质的可选 DataInterop 载荷提取 479 个 DLL，
上述 CLSID 和工厂 IID 的完整字节都命中 DIToolbox.dll。
该文件版本资源为 2012.0.0.12229，SHA-256 为
`b80bdc7bc9f14ad839754d6671999db89685c5ede87dd22c71d112c71ff0287a`。
CFMEDatasetTypeFactory 的 COM 映射 `0x100f4624`
把 IGPDataTypeFactory 映射到 +0x8，ATL 包装表
`0x100f45c8` 的 +0x14 指向 `0x10027e40`。
该方法选择对象后在 `0x10027f93` 调用虚表 +0x0c，
下文进一步核对该调用的参数和用途。另在 DIToolbox 的
`0x10025c7f` 找到创建 GPDataTypeName 的路径，其 CLSID
常量位于 `0x100f5fa8`。尚待对位 `0x10027f93` 各分支的
实际接收者，确认它们是否共用这个创建路径。
真实 MXD 和 ArcMap 验证仍待补充。

复核 `0x10027f93` 时，接收者来自 `0x10028680`
查询的 IGPDataType（IID 常量 `0x100f4000`）。传入的是
栈上输入参数的暂存地址 `[ebp+0xc]`；该函数的这条路径
未访问调用方在 `[ebp+0x10]` 提供的输出地址。源和目标类型
的 IGPDataType +0x0c 指向 `0x10024a40`，该入口形成
BSTR。故前文发现的 +0x0c 调用只证实类型字符串读取，
尚无将此字符串或名称对象返回给外层工厂调用方的证据。

独立的 IGPDataType::get_FullName 槽 +0x18 则已有明确证据。
通过 RTTI 的完整对象定位符确认 CFMESourceDatasetType 的表
`0x100f4188`、CFMEDestDatasetType 的表 `0x100f3f84`
均在 +0x18 指向 `0x10025c60`。该入口创建 GPDataTypeName，
随后查询其 IGPName（`0x1003054e`）。所以这两类自身的
FullName 路径产物已由现有读取器覆盖。外层 FME 工厂直接调用、
通用 FMEDatasetType 的返回路径与真实宿主仍待验证。

通用 FMEDatasetType 的 Desktop CLSID
`510336D4-C78C-412F-B4B3-4B928A9F6E37` 位于
DataInterop.dll 的 `0x6e8e33c8`。RTTI 将它的 ATL 对象主表
对位到 `0x6e8e40fc`。QI `0x6e8d6aa0` 使用
`0x6e8e4110` 的 COM 映射。IGPDataType IID 条目
`0x6e8e411c` 与工厂包装使用同一转发函数 `0x6e8db360`，
也转发给对象 +0x8。但创建目标不同，`0x6e8d11ea`
请求 CLSID `016007F5-E9B4-4D5B-85EA-484BD4A7A2C7`。
这个内部 CLSID 在已提取的 Desktop 文件中只命中包装 DLL，
在上述可选载荷的 479 个 DLL 中无明文命中。源、目标类型
各自转发给 DIToolbox 中的
`8375A743-832F-497C-83A0-0CB56FED6AFF` 和
`34C3CF55-8C16-42FA-B8B6-7B856A0B4454`，与通用类型
的目标不同。不能把源和目标类型的 FullName 布局套到通用类型。

DIToolbox 的三个工厂名称常量也已通过
`0x100a54db`、`0x100a550b`、`0x100a553b` 对位，
依次为 FMEDatasetType、FMESourceDatasetType、FMEDestDatasetType。
工厂 +0x14 对前两者取同一成员 +0x08，对目标类型取成员 +0x0c，
随后查询 IGPDataType 并读取类型字符串。通用类型实际转发目标的
实现及运行期名称输出仍待取证，未在 ArcMap 中验证。

复核 DIToolbox.dll 同一构建的完整名称槽
`0x10027e40..0x10028045` 后，可以静态确认外层工厂的
直接调用结果。方法仅访问栈上的 this 和名称参数
（`[ebp+0x8]`、`[ebp+0xc]`），没有读取或转发第三个参数
`[ebp+0x10]`。`0x10027f93` 的类型字符串调用成功后跳到
`0x10028028` 释放临时接口及输入名称，并于 `0x1002803c`
置 EAX 为零，`0x10028042` 以 `ret 0xc` 返回。因此即使此
分支报告 S_OK，也未填入调用方的 IGPName 输出地址。失败出口
`0x10027f4b` 和 `0x10028025` 同样不写输出。这条工厂路径
没有可接入的非空类体。通用 FMEDatasetType 自身的
get_FullName 和其他构建的结果仍需运行取证。

进一步核对同介质 Data Interoperability 的 Setup.msi。
`Setup.ini` 声明产品版本 10.1.3035，Setup.msi 的 SHA-256 为
`69fd4ac1172328deed035d1feeb44c296a264772cfe4eb99713f69db85d07b56`。
用 7-Zip 导出 OLE 表流，从 `SelfReg` 的四个文件键经
`_StringPool` 和 `_StringData` 解得 DIToolboxUI.dll、
DIDatasource.dll、DIDatasourceUI.dll 与 DIToolbox.dll。
这四个自注册模块均在前述 479 个 DLL 的筛查范围内。
再次检查提取的 MSI 表流（含 Registry、SelfReg、
CustomAction 和字符串表）及 479 个 DLL，内部 CLSID
`016007F5-E9B4-4D5B-85EA-484BD4A7A2C7` 的原序字节、
COM 字节序及大小写 ASCII／UTF-16LE 文本均未命中。
该结果限于直接字面量，静态表无法确定实际 COM 服务器。
需要在启用 Data Interoperability 的环境中核对
32 位 COM 注册和创建结果，再定位通用类型的名称输出。

四个自注册 PE 的版本资源均为 2012.0.0.12229。
反汇编 `DllGetClassObject` 导出显示，它们先遍历
ATL 模块对象 +0x2c 的类表，对输入 CLSID 逐个比较四个 DWORD，
再在结果为空且 HRESULT 为零时进入第二张表。入口如下：

| 模块 | 导出 | 首张表查找 | 第二张表查找 |
| --- | --- | --- | --- |
| DIToolboxUI | `0x10004330` | `0x10004240` | `0x10003260` |
| DIDatasource | `0x10004e60` | `0x10004d70` | `0x10003900` |
| DIDatasourceUI | `0x1000edc0` | `0x1000ecd0` | `0x1000e8b0` |
| DIToolbox | `0x10007820` | `0x100074d0` | `0x10004cd0` |

DIToolbox 的第二张表由 `0x1012a0d0` 描述，
`0x10004d34` 取表项的 CLSID 指针供 `0x10004d3b`
比较，遍历未命中时在 `0x10004d4f` 返回
`CLASS_E_CLASSNOTAVAILABLE`。结合上面的字面量检查，尚无
证据把通用 FME 类指向任一自注册模块。未确认运行时类表或
已注册的进程内服务器，也未在 ArcMap 中人工验证。

##### FMEDataset 值对象的持久化入口

Desktop 10.1.0.3035 的 DataInterop.dll 中，公开的 IGPValue
类 FMEDataset（`B0AF2727-118C-4F9F-ABD1-C44CF8E548BB`）
使用 ATL 主表 `0x6e8e4098`。QI `0x6e8d6920` 使用
COM 映射 `0x6e8e40b0`，将 IGPValue 和 IPersistStream
转发到对象的 +0x8 成员。初始化函数 `0x6e8d10c0`
在 `0x6e8d10ea` 请求内部类
`D63AD8B8-AB46-4903-B158-26C3240DE0D9`。

同介质 DIToolbox.dll 2012.0.0.12229 的
`0x100f3904` 存放该内部 CLSID，CFMEDataset 的
IPersistStream 表 `0x100f4b50` 的 GetClassID
`0x10021430` 从这里复制类标识。同表的 Load 和 Save
分别位于 `0x10022d20` 与 `0x10022ea0`。
两份 PE 的摘要与上文相同。此链定位了 IGPValue 值类的原生
读取入口，其 CLSID 与前述通用数据类型的转发目标不同。
对象体布局、实际对象流登记类以及真实宿主仍待核对。

##### FMEDataset 值对象体边界

DIToolbox.dll 同一构建的 Load `0x10022d20` 在 `0x10022d35`
调用字符串读取器 `0x10021550`，它在 `0x1002158e`
先以 IStream::Read 读取一个 4 字节长度。长度 0 表示空指针，
1 或大于 `0x100000` 被拒绝。正长度用 OleAut32 ordinal 150
分配长度减 2 的 BSTR，再于 `0x100215ce` 按原始长度读入
字符串缓冲区。Load 随后在 `0x10022df3` 调用 IGPValue
表 `0x100f4b98` 的 +0x10 赋值方法，输入为已读字符串，
未传入流。

Save `0x10022ea0` 从 IGPValue +0x18 取字符串，
于 `0x10022f77` 调用 `0x10021650`。该辅助函数用
OleAut32 ordinal 149 取得 BSTR 的字节长度，非空指针时加 2
计入末尾的宽字符零，空指针时写 0。`0x10021697` 写入
4 字节长度，`0x100216b2` 写入正长度的数据。值对象体因此
只有长度与字符串字节。现有通用 IGPValue 读取入口默认消费的
两个版本和基类标记在此体中均不存在。真实宿主、两层 CLSID
写入 ObjectStream 的实际选择及 ArcMap 人工验证仍开放。

Rust 按原生 GetClassID 返回的内部 CLSID 接入 IGPValue 槽，
复用 ATL 字节 BSTR 读取，区分空指针和空字符串并保留原始载荷。
公共体模型的版本字段填零，读游标不消费版本字节。公开包装 CLSID
的磁盘分派仍待真实流验证。构造测试覆盖空值、非空值、回引、
逐字节截断及长度越界。

##### FMEDataset 的对象流类标识

GpObjects.dll 10.1.0.3035 的 GPCodedValueDomain::Save
`0x7469b900` 在 `0x7469b9c3` 经 IAT `0x747a31c8`
逐项调用 AfCore SaveObject。对键控流，该调用进入 SystemCore
写出器 `0x7ffcf7e0`，从持久化接口获取类标识并写入 16 字节
对象头。见[对象流写出器](arcmap-10.1-object-body.md#objectstream-写出器虚表-0x40--0x7ffcf7e0逐分支闭合证据确定的)。

DataInterop.dll 的 FMEDataset 包装在 COM 映射 `0x6e8e40c8`
把 IPersistStream 请求委派给 `0x6e8db360`；该函数在
`0x6e8db391` 调用 +0x8 内部对象的 QueryInterface。DIToolbox
的 `0x100f4be0` 映射在 `0x100f4c04` 返回内部对象 +0xc
的 IPersistStream，且两张类映射均无 IPersistVariant。
内部 GetClassID `0x10021430` 返回 D63AD8B8-AB46-4903-B158-26C3240DE0D9，
因此这条正常保存路径写入现有解析器支持的内部标识。
公开包装标识仍需实际流证据方可作为另一条读取分派。
目前证据来自本地 PE 和已有对象流反编译，未在 ArcMap 中人工验证。

GpObjects.dll 内部 GPDataTypeFactory 的 GetClassID
`0x746ac930` 从 `0x747a74dc` 复制
`E41CFD44-5741-4F2B-8ACE-1A49E146D329`。QI
`0x746acd40` 比对 `0x747acb18` 的工厂 IID，
对应 +0x10 表 `0x747ac9c0`。表 +0x14 的
`0x746acf20` 用 `0x746ac970` 按名称查表，
`0x746acf7f` 以 28 字节步长选择 `0x747fe430`
起的记录，再于 `0x746acf86` 调用 `0x746aca20`。
该方法使用记录 +0x0c 的 CLSID 指针，
`0x746ba169` 调 AfCreateInstance，配置后
`0x746acb59` 请求 IGPName 返回。

按查询从 `0x747fe434` 到排他上界 `0x747fea1c` 的
步长核对 54 条 PE 记录。所有记录的 +0x0c 均指向
`0x747acad8`，即已支持的 GPDataTypeName。该结论覆盖
GpObjects 的静态名称表。其他模块工厂、运行期工厂替换
与真实 MXD 宿主仍待核对。本轮未在 ArcMap 中验证。

另核对两个扩展工厂的名称创建路径，DLL 身份与前文
GPSACore、GdbNetwork 的 10.1.0.3035 摘要一致。

- GPSADataTypeFactory 的 CLSID 为
  `26F24DDD-E11A-4E0F-B2DF-F55B5298E2C5`。工厂虚表
  `0x7492e9ac` 的 +0x14 指向 `0x748d8ed0`，按名称
  在 `0x74945eb0..0x74945fdc` 查 15 条、每条 20 字节
  的记录。选中记录后，`0x748d8a32` 调
  `0x748d9400`，其 `0x748d942b` 固定以
  `0x7492ea4c` 的 GPDataTypeName CLSID 创建对象。
  各记录的数据类型类标识不影响这个名称类的选择。
- DENetworkDatasetDataTypeFactory 的 CLSID 为
  `4932017A-81ED-49C9-81A9-736EFE4CD8EE`。工厂虚表
  `0x7119067c` 的 +0x14 指向 `0x70fc8910`，
  读取一条 24 字节记录后，经 `0x70fc8480` 和
  `0x70fc8f00` 进入 `0x70fc8f2b`。该创建点同样
  固定使用 GPDataTypeName CLSID（`0x7119070c`），
  配置后在 `0x70fc85b1` 返回 IGPName。

现有 GPMultiValue 读取器已支持这两个工厂的已知产物。
继承或重写 get_FullName 的其他类型仍需逐类核对。
本轮未在 ArcMap 中人工验证。

FileDataElements.dll 10.1.0.3035（SHA-256
`5c4703596f243daf7025cc1d0e435cf6522dbcb4a02b77529d0694aef4ef5f3c`）
的四个工厂在 +0x10 接口视图的 +0x14 槽分别选择下表记录。
记录数按各自名称查找的 20 字节步长及排他上界核对。

| 工厂 | 接口表 | 名称槽入口 | 名称表范围 | 记录数 |
| --- | --- | --- | --- | --- |
| DEArcInfoDataTypeFactory | `0x6f9d7974` | `0x6f9b1470` | `0x6f9ee2e8..0x6f9ee338` | 4 |
| DECadDataTypeFactory | `0x6f9d8938` | `0x6f9b5680` | `0x6f9ee270..0x6f9ee284` | 1 |
| DEGxDataTypeFactory | `0x6f9da924` | `0x6f9bd610` | `0x6f9ee100..0x6f9ee218` | 14 |
| DEVPFDataTypeFactory | `0x6f9dcce0` | `0x6f9c7460` | `0x6f9ee0c8..0x6f9ee0f0` | 2 |

四个入口选中记录后都调用 `0x6f9bd190`，它在
`0x6f9bd1c2` 委派到 `0x6f9b1b50`。后者固定
使用 `0x6f9d7a14` 的 GPDataTypeName CLSID，
配置数据类型名后返回名称接口。因此 21 条名称记录均落在
已有的 GPMultiValue 名称分派范围。其他 IName 产物及真实
MXD 宿主仍待核对，未在 ArcMap 中人工验证。

FeatureDataElements.dll 与 NetworkAnalyst.dll 的版本资源
均为 10.1.0.3035，SHA-256 分别为
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`、
`8c4ebaee71aad63c25616aa806674018479829d97bc01c7ed3b8845813698532`。
PE RTTI 和名称查找循环给出以下分派。表范围采用排他上界，
步长均为 20 字节。

| 工厂 | 接口表 | 名称槽入口 | 名称表范围 | 记录数 |
| --- | --- | --- | --- | --- |
| DEFeatureDataTypeFactory | `0x6f6594b4` | `0x6f5f4cd0` | `0x6f67f6c8..0x6f67f790` | 10 |
| DEServerDataTypeFactory | `0x6f65e9d8` | `0x6f61d310` | `0x6f67f790..0x6f67f7f4` | 5 |
| NADataTypeFactory | `0x7af9e9d8` | `0x7af17760` | `0x7afcada0..0x7afcadb4` | 1 |

前两个入口都进入 `0x6f61cea0 → 0x6f5f51a0`，
`0x6f5f51c6` 使用常量 `0x6f6595a4` 创建
GPDataTypeName。NA 的名称槽进入
`0x7af171b0 → 0x7af17f70`，`0x7af17f96` 传入
同一 CLSID（`0x7af9ea58`）。现有读取器覆盖此三工厂的
16 条名称记录。该结论限于静态表和创建路径，真实 MXD 与
ArcMap 人工验证仍待补充。

##### 栅格数据类型名称工厂

RasterDB.dll 10.1.0.3035 的 SHA-256 为
`97207d5cc5307bfe126e030792b5e92c085668953a736a6875d35e72d7e86400`。
PE RTTI 标识 DERasterDataTypeFactory 的接口表 `0x7c1266f0`。
名称槽（表内偏移 `0x14`）进入 `0x7bfca5c0`，调用
`0x7bfca080` 查找 `0x7c16e130..0x7c16e1a8` 内的六条记录，
步长 20 字节，上界排他。入口于 `0x7bfca606` 选中记录，
在 `0x7bfca60d` 调用 `0x7bfca130`，随后委派至 `0x7bfcac40`。
该构造路径在 `0x7bfcac6b` 通过 `0x7c1211cc` 创建对象，
使用 `0x7c126790` 的 GPDataTypeName CLSID
`960cb02a-8caf-442b-acf7-6b6256fc19f9`。六条栅格类型记录均由
现有名称读取器覆盖。结论来自本地 PE 静态反汇编，真实 MXD
与 ArcMap 人工验证仍待补充。

##### GP 网络分析数据类型名称工厂

GpNaFunctionFactories.dll 10.1.0.3035 的 SHA-256 为
`79c35fbf6e39ae990f2a6b9ee8c6bf434c64befa05f9609aaf830d0b9cb142f7`。
本地 PE 的 RTTI 将 GPNADataTypeFactory 的 +0x10 接口表定位为
`0x744cd800`，主 QI `0x744c14c0` 引用 `0x744cd8f8` 的
IGPDataTypeFactory IID。表内名称槽 +0x14 进入 `0x744c16a0`，
调用 `0x744c1050` 查找名称。选中 32 字节记录后在
`0x744c1701` 调用 `0x744c1120`，后者以 `0x744cd270` 的
GPDataTypeName CLSID 调用创建辅助函数 `0x744c6760`。
名称枚举循环在 `0x744c17b0` 至 `0x744c17b9` 遍历
`0x744d1478..0x744d14b8` 内的两条记录，复用同一辅助函数。
现有 GPMultiValue 读取器覆盖该名称类。尚未在真实 MXD
中验证此工厂产物。

##### GP 三维分析数据类型名称工厂

GpTinFunctionFactories.dll 10.1.0.3035 的 SHA-256 为
`cdc16c48dce011e51d69e134ccd68c780b7d5a26113f72b0be4309efc3576bf4`。
本地 PE 的 RTTI 将 GP3DADataTypeFactory 的 +0x10 接口表定位为
`0x74d282f8`，主 QI `0x74d21300` 引用 `0x74d283b8` 的
IGPDataTypeFactory IID。表内名称槽 +0x14 指向 `0x74d21510`，
调用 `0x74d21050` 从 `0x74d2d448..0x74d2d45c` 查找名称。
该表只有一条 20 字节记录，`0x74d21569` 按相同步长计算地址。
`0x74d21570` 调用 `0x74d21100`，后者在 `0x74d2112c`
传入 `0x74d28398` 的 GPDataTypeName CLSID，由 `0x74d21b90`
创建名称对象。现有 GPMultiValue 读取器覆盖该类。
尚未在真实 MXD 中验证此工厂产物。

##### 示意图、GP 栅格与宗地类型名称工厂

本地 Desktop PE 的版本资源均为 10.1.0.3035。SHA-256：

- SchematicGPFactories.dll：`8feff5406f2ced889eaad71722f379f8e40e24079cbb2c6d03334f3d0f0ec8c8`
- GpCoreFunctionFactories.dll：`332353cf413d13fe1a9c37f6b1ae91f422dd0590ab8f34a6690ca430ca3e75d6`
- CadastralFabric.dll：`ccaff2b3cd3379b7a7630ea6f2a41c06c75ef6f68969e8ec8f51f2f05133bfd6`

PE RTTI 将三个工厂的 IGPDataTypeFactory 表定位到对象 +0x10。
各表的 +0x14 名称槽按名称查找固定记录，步长 20 字节，表上界排他。

| 工厂 | 接口表 | 名称槽入口 | 名称表范围 | 记录数 |
| --- | --- | --- | --- | --- |
| SchematicGPDataTypeFactory | `0x7d7784b4` | `0x7d7727e0` | `0x7d77b3b0..0x7d77b400` | 4 |
| GPRasterDataTypeFactory | `0x733ed858` | `0x733d5f90` | `0x7340c6f0..0x7340c768` | 6 |
| DECadastralFabricDataTypeFactory | `0x6c2a07c4` | `0x6c256640` | `0x6c2d0744..0x6c2d0758` | 1 |

示意图和 GP 栅格槽分别进入 `0x7d772290` 与 `0x733d5c20`，
把 `0x7d77856c` 与 `0x733ed874` 的 GPDataTypeName CLSID
传给 `0x7d773a60` 与 `0x733d21b0`。宗地槽经
`0x6c2561b0` 调用 `0x6c256ae0`，后者在 `0x6c256b06`
传入 `0x6c2a0844` 的同一 CLSID 并在 `0x6c256b0b` 调用创建入口。
现有 GPMultiValue 读取器覆盖这 11 条记录的名称类。
该结论来自静态反汇编，尚无真实 MXD 或 ArcMap 人工验证。

##### 地统计数据类型名称工厂

GPGACore.dll 的 PE 版本资源为 10.1.0.3035，SHA-256 为
`40611a8224229dfb77529ba0954508932e8f90c142e729a33e63ebf6d15a31e1`。
主 QI `0x74241bf0` 匹配 `0x7425e7a0` 的 IGPDataTypeFactory IID，
返回对象 +0x10。构造指令 `0x74241b8a` 在该视图安装虚表
`0x7425e6d0`，其 +0x14 名称槽为 `0x74241d90`。

查找例程 `0x74241940` 遍历 `0x742663dc..0x74266418` 的
三条 20 字节记录。选中后名称槽在 `0x74241df1` 调用
`0x742419f0`，后者经 `0x74242d60` 创建名称对象。
创建点 `0x74242d8b` 固定传入 `0x7425e780` 的
GPDataTypeName CLSID `960CB02A-8CAF-442B-ACF7-6B6256FC19F9`。
因此这三条记录均由现有 GPMultiValue 类型槽读取器覆盖。
证据来自该 PE 的数据表和 objdump 指令。真实 MXD 宿主、
其他 FullName 实现及 ArcMap/QGIS 人工验收仍待核实。

##### AIS 模块的工厂 IID 来源

在同批 10.1 Desktop 提取目录的 1,115 个 DLL 中查找
IGPDataTypeFactory IID `1AFF0D88-E9B8-4571-8DF1-217DCAF48A50`
的 COM 字节序，24 个 DLL 命中。与栅格相关的三个 AIS 模块
各自仅命中英语 MSFT 类型库资源 TYPELIB/1/1033 内偏移
`0x1cd34`。三个文件的 PE 版本资源均为 10.1.0.3035。

| 模块 | IID 地址 | SHA-256 |
| --- | --- | --- |
| AISClient | `0x6a9c2e74` | `6bd2f54015f34e9e22700527d6a37eccc533a0b9f8913a916cbce2e5d7265147` |
| AISGlobalLib | `0x6aae2e74` | `67509c9669ba8e80957e72e6630cd0d7e34b1c561f3c9ff1dd7a0cf9730eafb4` |
| AISServerManager | `0x6abdfe74` | `23dc614aee0d4fdc13f32226f95cd0991d780d35b10fc82d5baaa10f70425d05` |

三个模块的代码未发现对对应 IID 地址的直接引用。地统计模块的
第二处 IID `0x742602c8` 则有代码引用，`0x74255dd8` 对
`0x74255dab` 创建的实例调用 QueryInterface。它是接口请求处，
已知名称生产者仍由上节的工厂虚表定位。上述结果排除了把 AIS
类型库中的常量当作新增持久化类的依据。间接注册、外部实现、
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待核对。

##### Desktop 工厂类注册与运行时枚举入口

解析同介质 `esri.clsid.ecfg` 解包后的 XML（SHA-256
`71179ed661d9baa9366d603eb561141711ab0520b10c3c3a506a3f9003803e01`），
按 Class 节点的 progID 筛出 18 个名称包含 DataTypeFactory 的类。
它们分布在 CadastralFabric、FeatureDataElements、FileDataElements、
GPGACore、GPSACore、GdbNetwork、Geocoding、GpCoreFunctionFactories、
GpNaFunctionFactories、GpObjects、GpTinFunctionFactories、NetworkAnalyst、
RasterDB 和 SchematicGPFactories，均已在上文核对名称创建路径。
其中 GPGADataTypeFactory 的注册 CLSID
`32DDD54C-156B-4117-9E3B-73CB2112D9A6` 与 GPGACore 代码传入
`0x74255dab` 的 `0x7425e850` 常量一致。

GeoProcessor.dll 10.1.0.3035（SHA-256
`ec315d4eeddb93d18c9238af39eca758a9a1c8f7a19e7bdff40751ade9e5f24d`）
在 `0x71f1adce` 构造 CategoryMgr，使用 `0x71f79830` 的类别
`CDA62C78-1221-4246-A622-61C354091657`。随后在
`0x71f1ae04` 调 CreateNext，传入 `0x71f7b648` 的
IGPDataTypeFactory IID。在另一路径也于 `0x71f287fc` 调用同一
CreateNext 导入。类注册 XML 的名称筛选覆盖这批已知类。
从同版 Desktop `Setup1.cab` 提取 `esri.catid.ecfg`（SHA-256
`f208eee75f988f36228dc679b790727d23e67d2a79c4013350815600adfed370`），
解包得到 `esri.catid.xml`（SHA-256
`7b0d40146c6cb290a7c02434b3516bc5f01a3517689310a2edf219c68b505d0b`）。
按 CATID 精确定位单个 Category 节点，再按 CLSID 与上面的
类表比较。该类别有 19 个成员，完整包含名称筛出的 18 个工厂，
唯一额外成员是 `038ADFFD-264F-46B9-A051-FC31E29FB1FB`，
对应已核对的 FMEDatasetTypeFactory 转发入口。其可选载荷中的
该工厂方法在同介质构建中不填充名称输出，详见本节前文。
这闭合了 Desktop 基线介质声明的类别成员清单。实际安装的动态注册、
其他 FullName 实现、真实 MXD 和 ArcMap/QGIS 人工验收仍待核对。

#### GPValueTable

GpObjects.dll 10.1.0.3035 的 RTTI `0x74801cd4` 对应持久化虚表
`0x747b9334`，构造函数从 `0x747b9580` 复制类标识
`98A7A0CD-3282-44CD-90B7-4F39CDB85B84`。QI 在 `0x747554c9`
匹配 IGPValue。虚表 Load/Save 跳板 `0x7478b69c / 0x7478b6a2`
转到 GeoprocessingLib.dll 10.1.0.3035 的 GPValueTableBase
`0x71de7e50 / 0x71de8090`。该 DLL 的 SHA-256 为
`8626273d18ff3f166f26e6aba61a4dfcdc9ad633206b9004ba05437f3352b3d6`。

Load 检查无符号 short 版本上限 1，调用 GPValue::Load 后在
`0x71de7ebf` 读取有符号列数，在 `0x71de7eee` 为每列读取 IName。
随后于 `0x71de7f7f` 读取有符号行数，按行、列顺序于
`0x71de7fc0` 读取每个 IGPValue 对象。非正计数跳过相应循环。
解析共用引用表，并检查行列乘积和最小对象头所需字节。

构造书签覆盖两行两列、列名和单元格引用、空槽、超限计数、
后续字段及逐字节截断回滚。尚待验证真实书签、其他列类型名称及
ArcMap/QGIS 人工验收。

#### GPValueTableTypeName

GpObjects.dll 10.1.0.3035 的 RTTI `0x74801d60` 对应持久化虚表
`0x747b96c4`。GetClassID `0x74755730` 从 `0x747b9778` 复制
`65521A5F-7DA6-4893-AE58-F70FD3CD1DEE`。QI 分别在
`0x747559f7 / 0x74755a29 / 0x74755a5b` 匹配 IName、IGPName
和 IGPDataTypeName。Load `0x74756190` 检查有符号版本上限 3，
随后读取有符号列数，非正计数跳过列循环。每列按以下顺序读取。

1. `0x7475621e` 读取 IGPDataTypeName。
2. 版本小于 2 时，`0x74756245` 读取 IGPDomain，IID 地址与
   GPCompositeDomain 的域槽相同。
3. `0x7475626e / 0x74756285` 读取成员 String 和有符号 LONG。
4. 版本大于 2 时，`0x747562b5` 读取 IUID。

构造书签覆盖 v1–v3、旧域、UID、后续字段及逐字节截断回滚。
LONG 的业务含义、真实书签和 ArcMap/QGIS 人工验收待验证。

#### GPPoint

在 10.1 Desktop 互操作程序集的 IGPValue 元数据中定位候选，
再以 GpObjects.dll 10.1.0.3035 的 PE RTTI 和 objdump 复核。
RTTI `0x74801504` 对应持久化虚表 `0x747b6184`，构造函数
从 `0x747b5dd8` 复制 CLSID `A1E93082-BABE-4D44-8CE3-4637748EDDDD`。
Load `0x74709d50` 用无符号 short 上限 1 检查版本，调用
DECoreLib::GPValue::Load 后，在 `0x74709db7 / 0x74709dc9` 通过
AfCore 的 double 重载依次读取两个坐标。Save `0x74709df0` 在
`0x74709e55 / 0x74709e67` 对称写入。解析保留两个浮点位模式。

构造书签覆盖坐标、回引、后继字段、超限版本及逐字节截断回滚。
真实书签和 ArcMap/QGIS 人工验收待验证。

#### GPSQLExpression 与 GPINFOExpression

10.1 Desktop 互操作程序集的两类 CLSID 与 GpObjects.dll
10.1.0.3035 的构造路径一致。原始指令和虚表复核如下。

| 类 | CLSID | RTTI / 持久化虚表 | Save |
| --- | --- | --- | --- |
| GPSQLExpression | `F966FB74-EA71-41C7-A848-8D26A71DB91A` | `0x748016ec / 0x747b6940` | `0x7470f3d0` |
| GPINFOExpression | `32A265A6-78D2-49A5-A65B-572973A7B6A0` | `0x74800724 / 0x747b10f8` | `0x746e7a80` |

QI 分别在 `0x7470ed7e` 和 `0x746e75fe` 引用编码域请求的 IGPValue IID。
共同 Load `0x7470f350` 检查无符号 short 版本上限 1，读取 GPValue
基类，然后于 `0x7470f3a0` 读取 AfCore 成员 String。两类 Save
均按此顺序写入。解析保留表达式文本及其具体类型。

构造书签覆盖两个类的字符串、回引、后继字段、超限版本和逐字节截断回滚。
真实书签和 ArcMap/QGIS 人工验收待验证。

#### GP 空间参考值

10.1 Desktop 互操作程序集将下列五类列为 IGPValue 实现。
用 GpObjects.dll 10.1.0.3035 的 RTTI、虚表和 objdump 复核
持久化入口。类标识也在同版 PE 的构造数据中核对。

| 类 | CLSID | 持久化虚表 | Load / Save |
| --- | --- | --- | --- |
| GPSpatialReference | `503307EA-4131-456B-9B9A-15989534BE4D` | `0x747b6668` | `0x7470e1d0 / 0x7470e270` |
| GPCoordinateSystem | `B3E1D7ED-A8D6-44A7-A911-817C361B574C` | `0x747abeac` | `0x746a50c0 / 0x746a5150` |
| GPXYDomain | `9776287B-3D47-4DB7-801C-D679D7AA6872` | `0x747b9e6c` | `0x746ebdb0 / 0x7475c240` |
| GPZDomain | `44F4FE86-8870-4375-A9C2-96AEBB9DE3BC` | `0x747ba01c` | `0x746ebdb0 / 0x7475d230` |
| GPMDomain | `84259B9E-73C9-462A-BEB1-3BB3051E593A` | `0x747b1cd4` | `0x746ebdb0 / 0x746ebe40` |

Load 首先读取无符号 short 版本，GPSpatialReference 上限为 3，
其余上限为 1。接着读 GPValue 基类，在
`0x7470e22e / 0x746a511d / 0x746ebe0d` 请求同一个
ISpatialReference IID `4434D680-F4DA-11D1-BCA6-0000F875BCCE`。
GPSpatialReference 仅在版本恰为 2 时于 `0x7470e24c` 读一个
short 至局部栈变量。Save 写 v3，省略此 short。解析复用已有
ISpatialReference 对象槽，并保留 v2 的原始值。

构造书签覆盖五个类、空空间参考、GPSpatialReference v1–v3、
值对象回引、后继字段、超限版本和逐字节截断回滚。真实书签
及 ArcMap/QGIS 人工验收待验证。

#### GPEnvelope 与 GPExtent

在 ArcMap 10.1 Desktop 互操作程序集定位两类，并用 GpObjects.dll
10.1.0.3035 的 PE RTTI、虚表及 objdump 复核流边界。

| 类 | CLSID | RTTI / 持久化虚表 | Load / Save |
| --- | --- | --- | --- |
| GPEnvelope | `01A9676B-E251-4A40-8544-5E5B65E2983C` | `0x748013bc / 0x747b5b38` | `0x74706c00 / 0x74706c90` |
| GPExtent | `754F9CDC-EE51-412A-97EA-E573077C559F` | `0x747ffad0 / 0x747adc80` | `0x746c54c0 / 0x746c5570` |

两类 Load 都检查无符号 short 上限 1，调用 GPValue 基类，
再于 `0x74706c5d / 0x746c553b` 请求同一个 IEnvelope
IID `1B077914-38C5-11D0-92D2-00805F7C28B0`。GPExtent 在
该对象槽前于 `0x746c5517` 额外读取一个 LONG，Save 在
`0x746c55ca` 对称写出。解析保留原始模式值，共用 AOIBookmark
包络槽的对象边界和回引类校验。

构造书签覆盖非空 Envelope、空槽、有符号模式值、值对象回引、
后继字段、超限版本和逐字节截断回滚。模式枚举、真实书签及
ArcMap/QGIS 人工验收待验证。

#### GPCellSizeXY

GpObjects.dll 10.1.0.3035 的 PE RTTI `0x747ff310` 对应持久化
虚表 `0x747aa9c4`。PE 类标识常量 `0x747aaa64` 与 Desktop
互操作程序集的 `4EB9896A-27B8-4CC2-A0C2-55E40D2E928C` 相符。
该类复用 GPPoint 的 Load `0x74709d50`，按序读取类版本、
GPValue 基类及两个 double。objdump 复核独立 Save `0x74699ca0`
在 `0x74699d05 / 0x74699d17` 写入两个 double。

构造书签覆盖两轴像元大小、对象回引、后继字段、超限版本和
逐字节截断回滚。真实书签和 ArcMap/QGIS 人工验收待验证。

#### GPCalculatorExpression

GpObjects.dll 10.1.0.3035 的 PE RTTI `0x747ff218` 对应持久化
虚表 `0x747aa6f0`。PE 类标识常量 `0x747aa7e0` 与 Desktop
互操作程序集的 `952C38A0-4CEF-488A-8C99-7D19B6F74F91` 相符。
Load `0x74698b60` 以无符号 short 检查类版本上限 1，调用
GPValue::Load 后，于 `0x74698bb0` 读取 AfCore 成员 String。
Save `0x74698be0` 在 `0x74698c2f` 对称写入该字符串。
解析保留表达式文本。

构造书签覆盖文本、对象回引、后继字段、超限版本和逐字节截断
回滚。真实书签和 ArcMap/QGIS 人工验收待验证。

#### GPRouteMeasureEventProperties

GpObjects.dll 10.1.0.3035 的 PE RTTI `0x74804b04` 对应持久化
虚表 `0x747bbd4c`。类标识常量 `0x747bba68` 与 Desktop
互操作程序集的 `35527F95-BB45-4BCE-A813-EA1369E735BC` 相符。
QI 在 `0x7477468a` 引用编码域请求的 IGPValue IID。
Load `0x74774d50` 检查无符号 short 版本上限 1，调用 GPValue
基类后，于 `0x74774dae / 0x74774de2 / 0x74774df9 / 0x74774e10`
连续调用 AfCore String::Read。Save `0x74774e90` 对称写四个字符串。
保留流中字段顺序及原值。

构造书签覆盖字符串顺序、回引、后继字段、超限版本和逐字节截断
回滚。四字段的业务名、真实书签以及 ArcMap/QGIS 人工验收待验证。

#### 其余 IGPValue 候选与 GPLine、GPPolygon 的对象边界

从本地 ArcMap 10.1 Desktop 互操作程序集的 .NET 元数据枚举 COM 类，
筛选直接列出 IGPValue 接口的类型并以 CLSID 去重。首轮得到 138 个候选，
其中当时 25 个已在编码值槽实现，113 个待进一步核对。后续各轮按接口、
持久化入口和宿主写出条件逐项处理；最终状态见
[IGPValue 候选清单闭合](#igpvalue-候选清单闭合)。接口清单只用于定位实现。

同版 GpObjects.dll 的两个优先候选如下。虚表和读写顺序由 PE RTTI
与 objdump 核对。

| 类 | CLSID | RTTI / 持久化虚表 | Load / Save |
| --- | --- | --- | --- |
| GPLine | `435F80E4-6DB2-476B-B977-B06BFF52F978` | `0x74801434 / 0x747b5d4c` | `0x7470ae60 / 0x74707f90` |
| GPPolygon | `EC1B8F0B-DF38-4444-BE03-0116E09537DF` | `0x7480156c / 0x747b635c` | `0x7470ae60 / 0x7470af60` |

共享 Load 以无符号 short 上限 1 检查版本，在 `0x7470aea7`
先读 GPValue 基类，`0x7470aeba` 再读有符号 LONG 计数，
`0x7470aefb` 循环读取 IID
`A3CD267B-86A1-4ED6-A8DD-5AE09B84F00E` 的点对象。
两个 Save 都先写版本，再写计数和点对象，最后调用 GPValue::Save
（`0x7470800f / 0x7470afdf`）。同版 DECoreLib 的 GPValue::Save
在 `0x6e9557ff / 0x6e955823` 写入两个 short。两种字段顺序使用
相同的类和版本，且普通 ObjectStream 无对象长度。
最初因此保留了这两类的停止边界。后续运行取证和读取器接入见下文。
尚未在 ArcMap/QGIS 人工验证。

复核 GpObjects.dll（SHA-256
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896`）
的跳转及导入表，GPLine 与 GPPolygon 在正计数时分别进入
`0x7470809a`、`0x7470b06a` 的 SaveObject 循环。
末次迭代通过 `0x747080ad`、`0x7470b07d` 回跳到
GPValue::Save；非正计数直接走同一基类写出点。因此字段顺序
差异同时存在于空集合和非空集合。GPPoint 主 QI `0x74709810`
在 `0x74709817` 使用同一 IID 常量 `0x747b5db8`，
命中返回对象 +0x48。已支持的 GPPoint 对象体可用于这个子槽，
仍需可复现的宿主写出记录来决定外层边界。

按 Windows 字节序搜索两类完整 CLSID，10.1 介质的
132 条、10.8 介质的 136 条以及仓库参考工程的 2 条
`/Maps` 与 `/PageLayout` 流均无命中。参考工程以
`mxd2qgz extract` 重新提取。此筛查仅覆盖流中的明文
标识，无法验证写出顺序、其他流或间接表示。后续需要受控
保存或不同来源的实档。

以 32 位 Wine 探针直接调用同版 GpObjects.dll 的
`DllGetClassObject` 和 IPersistStream。临时前缀缺少能成功
激活的 ESRI Array 注册，故由同版 SystemCore.dll 的类工厂
创建原生 IArray，将指针放入两个对象的空持久化接口 +0x30
数组成员。探针使用 HGLOBAL IStream，未运行 ArcMap。
两类空对象的 Save 均返回 S_OK，并写出同一 10 字节：

```text
01 00 | 00 00 00 00 | 01 00 FF FF
```

实际保存顺序为版本 1、零点计数、GPValue 基类版本 1 和
标记 0xFFFF。将原样字节交回两类 Load，均返回 S_OK。
据原生读序，这串字节也可被解释为基类版本 0、标记 0
以及负计数 0xFFFF0001。因此仅凭成功返回、体长或已知版本
无法消除空对象的解释歧义。非空点集合、真实 MXD 宿主及
ArcMap 人工验证仍未完成。

在同一 32 位探针中，通过 GpObjects 类工厂创建一个默认
GPPoint，调用原生 IArray +0x14 添加到各对象。两次 Save
均返回 S_OK，并写出相同的 48 字节：

```text
01 00 | 01 00 00 00
82 30 E9 A1 BE BA 44 4D 8C E3 46 37 74 8E DD DD
01 00 01 00 FF FF | 00 00 00 00 00 00 00 00 | 00 00 00 00 00 00 00 00
01 00 FF FF
```

即外层版本、点数 1、无键的 GPPoint 类标识与 22 字节点体，
最后是外层基类字段。对同一对象回读后，原生 Load 返回 S_OK，
但经 IArray +0x0c 读出的点数由 1 降到 0。普通内存流实验
确认非空输出也不能按 Load 的字段顺序往返。带键的 MXD
宿主及 ArcMap 人工验证仍待完成。

同一探针再从 SystemCore.dll 类工厂创建 IObjectStream
（CLSID `043731D0-A7CF-11D1-8BD1-080009EE4E41`），
以 +0x38 连接 HGLOBAL 底流，并从 +0x40 两次保存同一个
线或面对象。两次均返回 S_OK，每类输出 92 字节。
前 72 字节是一条完整新对象，后 20 字节是外层回引：

| 偏移范围 | 字段 |
| --- | --- |
| `0x00..0x14` | 外层 CLSID 和键 0 |
| `0x14..0x1a` | 版本 1 和点计数 1 |
| `0x1a..0x44` | GPPoint CLSID、键 1 和 22 字节点体 |
| `0x44..0x48` | 外层基类版本 1、标记 0xFFFF |
| `0x48..0x5c` | 外层 CLSID 和键 0，无对象体 |

带键的原生写出与普通流的字段顺序一致，为解析器选择
Save 顺序提供直接依据。实验由 Wine 探针创建对象流，
尚未经过实际 ArcMap 文档保存和人工检查。

Rust 的 IGPValue 槽按带键 Save 顺序读取两类对象。
读取器在点子槽核对登记类，再复用 GPPoint 读取器，最后读取
外层基类字段。构造测试基于原生带键输出布局，增加同点回引，
检查外层回引、后继边界和逐字节截断。尚无真实 MXD
证明其他写方采用哪种顺序。

#### GPSACellSize

GPSACore.dll 10.1.0.3035 的 SHA-256 为
`0aa35b1be22c61742f36a651679e3028c363c40eebe859cda285fa6c6c2a5292`。
RTTI `0x749461d4` 对应持久化虚表 `0x7492d69c`，类标识常量
`0x7492d71c` 与 10.1 Desktop 互操作程序集声明的
`0882F404-551D-4DAC-9842-3DC2F27F5B53` 一致。用 objdump 核对，
Load `0x748d6a70` 检查无符号 short 版本上限 1，读取 GPValue
基类后在 `0x748d6aca / 0x748d6afa / 0x748d6b0c` 依次读取
LONG、double、double。Save `0x748d6b40` 按相同顺序写入。
解析保留模式值和两个 double 的原始位模式。

构造书签覆盖字段、对象回引、超限版本、后继字符串和逐字节截断回滚。
模式枚举、真实书签和 ArcMap/QGIS 人工验收待验证。

#### 空间分析值的旧 IName 槽

对照 ArcMap 10.1 Desktop 互操作程序集的 CLSID，用同版
GPSACore.dll 的 PE RTTI、虚表和 objdump 查证三种 IGPValue。

| 类 | CLSID | 持久化虚表 | Load / Save |
| --- | --- | --- | --- |
| GPSARadius | `2B3FC07F-103B-41C4-AA42-34A243FD7B87` | `0x749305b0` | `0x748ec1c0 / 0x748ec2e0` |
| GPEvaluationScale | `C81671B5-B23C-4AAE-BFA8-B8A66FC173B7` | `0x7492cdac` | `0x748d2130 / 0x748d2260` |
| GPSAMapAlgebraExp | `ACEABE44-324C-455B-B635-C8764FDB0029` | `0x7492f8f8` | `0x748e18b0 / 0x748e19d0` |

三个 Load 均用无符号 short 拒绝大于 2 的版本，随后读 GPValue
基类。只有版本恰为 1 时分别在 `0x748ec240 / 0x748d21b0 /
0x748e192e` 请求 `0x7492ce50` 的 IName IID
`4BA33331-D55F-11D1-8882-0000F877762D` 并释放返回对象。
该槽复用书签名称的共享键表和嵌套预算。

随后 GPSARadius 在 `0x748ec274 / 0x748ec28c / 0x748ec29e` 读
两个 LONG 和一个 double。GPEvaluationScale 在 `0x748d21e4 /
0x748d21f6 / 0x748d2208` 连读三个 LONG。GPSAMapAlgebraExp 在
`0x748e1965` 调自由函数 AfCore ReadString，Save 在 `0x748e1a29`
调配对 WriteString，采用 UTF-16 码元数量前缀。三个 Save 均省略
旧名称对象槽。构造测试涵盖 v1 的空名称槽、v2、省略与空槽的区分、
共享值回引、后继字段和逐字节截断回滚。其余名称实现、数值属性的
具体含义与 ArcMap/QGIS 实档验收待验证。

#### GPSAFuzzyFunction

GPSACore.dll 10.1.0.3035 的 RTTI `0x74946474` 对应持久化虚表
`0x7492f278`，类标识常量 `0x7492f440` 与 Desktop 互操作程序集的
`F31DFC96-01E0-4F01-962B-064D48D5C246` 一致。
Load `0x748dda10` 检查无符号 short 版本上限 1，读 GPValue
基类后在 `0x748dda82 / 0x748ddaa0 / 0x748ddabe` 请求
`0x7492ce70` 的 IGPValue IID `92EE08B6-C757-4178-803C-67CD665AC801`。
随后在 `0x748ddaea / 0x748ddb0a` 各读一个字节，转换为 VARIANT_BOOL。
Save `0x748ddb50` 的版本表为 `[-1,-1,-1,-1,1]`，写出时顺序一致。
解析使用共享对象键、值分派和嵌套预算，保留两个标志的原始字节。

构造书签涵盖新值、回引、空值、非规范非零标志、后继字段、
超限版本和逐字节截断回滚。三个参数与两个开关的业务名、
真实书签和 ArcMap/QGIS 人工验收待验证。

#### GPSANumberRemap 与 GPSAStringRemap

GPSACore.dll 10.1.0.3035 的 RTTI 和持久化虚表按 PE 字节定位，
使用 objdump 核对调用顺序和导入函数，类标识对照 Desktop 互操作程序集。

| 类 | CLSID | RTTI / 持久化虚表 | Load / Save |
| --- | --- | --- | --- |
| GPSANumberRemap | `3156C3FF-80CE-498F-B16F-F3A81A45908F` | `0x74946830 / 0x7493024c` | `0x748e8cb0 / 0x748e8fb0` |
| GPSAStringRemap | `D0532089-344D-4D23-A67C-5DFCD14D6694` | `0x74946ab0 / 0x74930ff8` | `0x748f3750 / 0x748f3aa0` |

两者接受无符号 short 版本上限 4，顺序读取 GPValue 基类、仅
v1 的 IName、一个 LONG、有符号 LONG 行数。v3 起在行循环之前
增加 short 和 LONG。数值行在 `0x748e8e02 / 0x748e8e19 /
0x748e8e30` 读取 double、double、LONG，再于 `0x748e8e47 /
0x748e8e65` 读取 DWORD 字节数和相应窄字节文本。
字符串行在 `0x748f38b2 / 0x748f38d0 / 0x748f390c /
0x748f3929 / 0x748f3944` 读取带 DWORD 字节数的窄字节文本、
LONG、另一段带 DWORD 字节数的窄字节文本。两类 Save 都以
DWORD 计数写出文本字节。原生读取后在临时缓冲区追加终止零。
解析原样保留文本字节，避免按未知代码页转码，并检查行数、
文本长度与输入范围。

构造书签覆盖 v1–v4、两类重分类行、非 UTF-8 文本字节、空文本、
值回引、后继字段、超限版本和逐字节截断回滚。文本代码页、
LONG 业务含义、真实书签和 ArcMap/QGIS 人工验收待验证。

#### GPSANeighborhood

同版 GPSACore.dll 的 RTTI `0x74946718` 对应持久化虚表
`0x7492fd10`，CLSID `6FA435F7-9046-482B-86CC-089E1682EA3F`
由 PE 字节和 10.1 Desktop 互操作程序集交叉核对。Load `0x748e58e0`
接受无符号 short 上限 2，读取 GPValue 基类、仅 v1 的 IName，
再于 `0x748e59a6 / 0x748e59c0 / 0x748e59da` 读三个 LONG。
按第二个 LONG 减 1 索引 `0x748e5ce8` 跳表，越界直接进入收尾。

| 形状选择码 | 对象体后继数据 |
| --- | --- |
| 1、2、3、4 | 分别是 2、1、2、3 个 double |
| 5、6 且第一个 LONG 为 1 | 两个 LONG、AfCore Variant::Read(false)，调用 `0x748e5bfe` |
| 5、6 的其余情况 | 一个 AfCore 成员 String，调用 `0x748e5c77` |
| 其余值 | 无后继字段 |

Save `0x748e5d00` 的尺寸分派、内嵌 Variant 和成员 String
路径按 objdump 与上述读侧对位。解析保留原始选择码和 double 位模式，
沿用 Variant 与名称槽的共享对象键，不打开字符串所指向的文件。

构造书签覆盖 v1/v2、各选择码、内嵌 Variant、路径、未知选择码、
对象回引、后继字段及逐字节截断回滚。内嵌数组的真实取值与
ArcMap/QGIS 实档验收待查。

#### GPRasterDataLayer

GpObjects.dll 10.1.0.3035 的 RTTI 对应 GPRasterDataLayer
（`FF917E83-04F9-4328-A336-2CFD3C12D889`）的 +0x1c
持久化表 `0x747b47d0`，Load/Save 分别为
`0x746fb770`、`0x746fb830`。Load 检查无符号版本上限 1，
在 `0x746fb7b2` 读 GPValue 基类，随后在
`0x746fb7d9`、`0x746fb7ea`、`0x746fb805`
依次读取 IName、AfCore String 和带键对象。
最后的 IID `C9E309F7-7B98-4836-BE20-D20F4868BAC4`
由同版 Carto 互操作程序集核实为 ILayerDrawingDescription。
Save 在 `0x746fb8a6` 按文档版本选择实际描述对象
（版本索引 >2）或空对象（≤2），均写出槽头。

同一互操作程序集公开 RasterLayerDrawingDescription
（`426F6A04-908C-4749-9AD8-AFF17221C581`）与
FeatureLayerDrawingDescription（`AA66C2BA-55BF-4EAA-80AF-648B80228103`）。
在 CartoXProvider.dll 10.1.0.3035（SHA-256
`1c4a6d3681e7527ca21e1b9afeb3b5a83922ad12f6c8a0e5c19dec33dd6f3cf5`）
找到前者 RTTI。IPersistStream 表 `0x6cee4b9c` 的
Load `0x6ce5a1e0` 检查有符号版本上限 2，在 `0x6ce5a24c`
以 IID `6F5322D1-3790-11D2-8D26-0000F8780535`
请求 IRasterRenderer，v2 再读取三个 short
（`0x6ce5a26f`、`0x6ce5a281`、`0x6ce5a293`）。
Save `0x6ce5a2b0` 同序写出。Rust 复用栅格渲染器读体，
要求其完整消费后才读取三个 short。构造测试覆盖 v0–v2
描述对象、空渲染器槽、后继位置和截断。
其他描述实现、真实 MXD 和 ArcMap 人工验证仍待补充。

#### FeatureLayerDrawingDescription

同版 CartoXProvider.dll 的 FeatureLayerDrawingDescription
由主 QI `0x6ce222e0` 将 IPersistStream 映射到 +0x20，
RTTI 表为 `0x6cedac04`，Load/Save 为
`0x6ce224f0 / 0x6ce22690`。Load 检查有符号 short 上限 5，
在 `0x6ce225ad` 始终读取 IFeatureRenderer。v2 起读
一个 short，v3 起再读三个 short，v4 起在 `0x6ce2264a`
读 ILabelingDescription，v5 起在 `0x6ce22667` 读
4 字节值。两个对象 IID 分别在 `0x6cedac88` 和
`0x6cedaca8`，后者由同版 Carto 互操作程序集核实。

同模块 LabelingDescription 的公开 CLSID 为
`9D5143D0-9737-40EB-9C9B-AC134831C6E0`，
持久化表 `0x6cedb9c8`，Load/Save 为
`0x6ce28ba0 / 0x6ce28c40`。Load 检查版本上限 1，
`0x6ce28c1e` 读取 IID `5F177B9E-0D5E-4502-AE3D-A393895DC1F5`
的对象槽。同版 Carto 互操作程序集将该接口定名为
ILabelClassDescriptions。CartoXProvider 的集合主 QI
`0x6ce93ea0` 把 IPersistStream 映射到 +0x10，
对应表 `0x6ceea4a8` 的 Load `0x6ce8d700`
读取有符号 short（上限 1）和有符号 int32 计数。
正计数时 `0x6ce8d79c` 调用集合主表 +0x2c，
进入 `0x6ce93c70`，其 `0x6ce93ccb` 调用 LoadObject。
因此集合成员使用对象头及共享键。集合表的 GetClassID
`0x6ce93e60` 从 `0x6ceeebf4` 复制类标识
`F0552A97-F4C8-4765-AB22-2FA4BFAD4B3E`。

LabelClassDescription 的 GetClassID `0x6ce27930` 从
`0x6cedb8d8` 复制 CLSID `602631A1-C111-4AA1-8063-7699C003792C`。
该类的 IPersistStream 表
`0x6cedb83c` 对应 Load `0x6ce27d80` 和 Save
`0x6ce27f10`。Load 检查有符号版本上限 3，然后依次读：

| 读取点 | 字段 |
| --- | --- |
| `0x6ce27e4f` | ILabelPlacementDescription 对象槽 |
| `0x6ce27e64` | AfCore String |
| `0x6ce27e83` | ITextSymbol 对象槽 |
| `0x6ce27e9f`、`0x6ce27eb1` | 两个 double |
| `0x6ce27eca` | v2 起的 short |
| `0x6ce27ee7`、`0x6ce27ef8` | v3 的 LONG 与 AfCore String |

同版 Carto 互操作程序集将首槽的 IID
`F5B9D652-BA0D-4E30-961F-C9B3D07478EC` 定名为
ILabelPlacementDescription，并公开三个直接实现的类。
PointLabelPlacementDescription 为
`6A458B37-055D-48DA-B3A5-856D9DC9525F`，
LineLabelPlacementDescription 为
`17729200-D19F-437F-8607-4A7995BC0928`，
PolygonLabelPlacementDescription 为
`425D9BB2-BD95-4DB9-B9F2-2C7B4D44EC58`。
三类在同版 CartoXProvider 的持久化入口如下：

| 实现 | 持久化表 | Load | Save |
| --- | --- | --- | --- |
| Point | `0x6cee419c` | `0x6ce2dd70` | `0x6ce2dde0` |
| Line | `0x6cedc6a4` | `0x6ce2dd70` | `0x6ce2dde0` |
| Polygon | `0x6cee42a8` | `0x6ce57100` | `0x6ce57170` |

Load 先读有符号 short，比较点 `0x6ce2dda9`、
`0x6ce57139` 使用有符号分支，拒绝大于 1 的版本。
通过检查后均以 `AfStreamRead(long*)` 读取一个 4 字节 LONG
到接口指针 +0x0c，调用点为 `0x6ce2ddc2` 和
`0x6ce57152`。Save 分别在 `0x6ce2de19`、
`0x6ce571a9` 写 short，在 `0x6ce2de32`、
`0x6ce571c2` 写该 LONG。两个 Load 收尾清零的内存字节
没有独立流字段。LONG 的业务位定义及真实宿主仍待核对，
未进行 ArcMap 人工验证。

Rust 在 GPRasterDataLayer 的 ILayerDrawingDescription 槽分派
矢量绘制描述，在同一引用表中读取标注描述、标注类集合、
标注类及放置描述，保留尚未定性的标量。构造测试检查绘制
描述 v0–v5、三种放置类、集合成员回引、截断和后继位置。
测试使用 SimpleRenderer 和空文本符号槽。非空类复用项目现有
读取器，无法完整消费的类返回错误。真实 MXD 宿主和
ArcMap 人工验证仍待补充。

#### GPRasterBuilder

GpObjects.dll 10.1.0.3035 的 RTTI 对应 GPRasterBuilder
（`2FCC620C-1C8C-4A96-A0F9-465B4AA3EA7A`）的 +0x1c
持久化表 `0x747b401c`，Load/Save 分别为
`0x746f8880`、`0x746f8920`。Load 在 `0x746f88b5`
检查无符号 short 上限 1，之后于 `0x746f88c2`
读 GPValue 基类，在 `0x746f88de` 读带键对象槽。
其中 `0x747b4084` 的 IID
`E5EEA64C-91C9-4DCA-B16A-516AF8A0CA0B`
经同版 ESRI.ArcGIS.DataSourcesRaster 互操作元数据
定名为 IRasterType。后续 `0x746f88ec` 检查版本 2
再读一个 short，该分支受前述版本上限阻挡。
Save 依次在 `0x746f893f`、`0x746f8961`、
`0x746f8971` 写版本、基类和对象槽。
本类不使用 GPRasterFormulated 的栅格基类布局。
RasterType 的公开 CLSID 为 `C7EE2957-E230-4BE0-AE55-A459B9647E21`。
同版 MosaicDB.dll（SHA-256
`424814c3eceb88871df221bb42cb420b61c79c110a1e46a0e05af744db0a39ed`）
的 RasterType Load `0x7a431610` 已在栅格函数参数读取器中实现。
Rust 复用该读体，回引按登记类校验。构造测试覆盖非空类型对象、
逐字节截断和外层 v2 拒绝。真实 MXD 宿主及其他 IRasterType 实现
仍待核对，未进行 ArcMap 人工验证。

#### GPRasterFormulated

GpRasterFunctions.dll 10.1.0.3035（SHA-256
`2922bd518dedfb15444de5a57fffb22f21c38432cea9b323e4ba931f12eed964`）
的 RTTI 对应 GPRasterFormulated（`FFA58E93-059A-435F-AF2B-5A348A882C29`）
的持久化表 `0x748a7534`。Load `0x74872010` 检查无符号
版本上限 2，于 `0x7487205c` 调用栅格基类读取器
`0x74891090`。该读取器检查自身版本上限 1，
再委派 GPValue::Load（`0x748910d2`），接着读取
4 字节量、AfCore String，以及采用 IID 常量
`0x748a91d4`、`0x748a9b7c` 的两个带键对象槽。

外层在 `0x7487206e` 读取 LONG。v0/v1 在
`0x748720b6` 向 Variant 缓冲区读取原始 24 字节。
v2 在 `0x7487208d` 改用 Variant::Read(stream, true)。
Save `0x748720e0` 写出栅格基类、LONG 和 Variant::Write
(stream, true)。两槽的 IID 分别对应 IEnvelope 和 ISpatialReference。
Rust 复用这两个槽及紧凑 Variant 的已有读取器。旧分支保留
完整 24 字节，不推断其中的数据结构。构造测试覆盖三种版本、
两个空对象槽、尾段与逐字节截断。真实 MXD 的非空子槽和
ArcMap 人工验证仍待补充。

#### GPRasterData

GpObjects.dll 10.1.0.3035 的 RTTI 将 GPRasterData
（`A4D40FBD-CFD8-4D8D-94D1-3726C6FF792F`）的 +0x1c
持久化表定位为 `0x747b45a8`，Load 和 Save 分别为
`0x746fa5b0`、`0x746fa650`。Load 检查无符号版本
上限 1，在 `0x746fa5f2` 读 GPValue 基类，
`0x746fa60e` 以 `0x747ac61c` 的 IName IID 读取
带键对象槽，再在 `0x746fa620` 调用 AfCore String::Read。
Save 在 `0x746fa691`、`0x746fa6a1`、`0x746fa6b2`
按相同顺序写出。

Rust 复用 IName 与普通 AfCore 字符串读取器。构造测试覆盖
v0/v1、栅格数据集名称回引、尾部字符串和逐字节截断。
真实 MXD 中的名称类分布和 ArcMap 人工验证仍待补充。

#### GPFieldMapping

GpObjects.dll 10.1.0.3035（SHA-256
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896`）
的 RTTI 对位 GPFieldMapping 的 +0x1c 持久化表
`0x747afca8`。Load 和 Save 分别为 `0x746dd0d0`、
`0x746dd360`。Load 检查无符号 short 上限 2，并于
`0x746dd12e` 读取 GPValue 基类。

第一有符号 LONG 计数为正时，`0x746dd1b2` 逐项向
LoadObject 请求 IUnknown，并经 `0x746df500` 查询
`64DC7625-BB93-4CAD-BBCA-C4BF5E9F6807`。无论第一
计数是否为正，随后都在 `0x746dd16c` 读第二计数。
第二循环在 `0x746dd25d` 读取对象，经 `0x74678120`
查询 `D7FCBB04-8E59-4FFB-9EE5-EC670AA892E0`。
版本 2 还在 `0x746dd2ed` 读取一个 IUnknown 槽。
Save 的两个计数在 `0x746dd3d9`、`0x746dd42e` 写出，
两循环和版本 2 尾槽分别调用 `0x746dd3ff`、
`0x746dd4aa`、`0x746dd4eb` 的 SaveObject。
三个槽的实际实现类及其对象体仍待取证，未进行 ArcMap 人工验证。

本地 10.1 .NET 互操作程序集将前两个集合的接口
分别定名为 IGPFieldMap 和 IDETable。`0x746dd32d`
调用 `0x746bab60`，后者在 `0x746bab7d` 复用
第二集合的查询辅助函数 `0x74678120`，因此版本 2
尾槽也以 IDETable 为目标。

GPFieldMap 主 QI `0x746dd810` 将 IPersistStream 映射到
+0x18，RTTI 表为 `0x747afddc`。GetClassID
`0x746debb0` 复制 `0x747aff14` 的
`DECF43A7-578A-48CA-BCA2-4B11148E2009`。
其 Load `0x746debf0` 检查无符号版本上限 2。
`0x746dec54` 读取 LONG，`0x746dec70` 以 AfCore
String::Read 读取字符串，`0x746dec8e` 读目标字段对象槽。
包装 `0x746df1e0` 委派至 `0x746d2690`，后者在
`0x746d26d1` 对返回对象查询 IField（`0x747aede0`）。
`0x746decc3` 随后读有符号 LONG 行数。

每行依次为字段对象、表对象和两个 LONG。第一对象通过
`0x746ded09` 读取，包装 `0x746df1b0` 复用 IField 查询。
第二对象在 `0x746ded38` 读取，经 `0x746df150` 复用
IDETable 查询。两个 LONG 分别由 `0x746ded5e` 和
`0x746ded7a` 读取。Save 在 `0x746deeb1`、
`0x746def29`、`0x746def46` 写相应的对象槽。
已有 Field 与 DETable 读体可作为已确认实现的分派依据。
尚未核对其他 IField 和 IDETable 实现的宿主分布。

Rust 基于上述边界读取 GPFieldMapping v0–v2 和 GPFieldMap
v0–v2，复用 Field 读取器和共享 IDETable 类分派。
`0x74678159` 传入 `0x747a7118` 的 IDETable IID。
构造测试覆盖映射行内的 DETextFile、表集合和 v2 尾槽对同一
对象的回引、映射回引、逐字节截断，以及尾槽对不符合接口的
已登记对象回引的拒绝。真实 MXD 宿主
及 ArcMap 人工验证仍待补充。

#### GPReplicaDataset

FeatureDataElements.dll 10.1.0.3035（SHA-256
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`）
的主 QI `0x6f632760` 比对 IGPValue 和 IPersistStream。
RTTI 对应 +0x1c 持久化表 `0x6f662ca0`，GetClassID
`0x6f6333e0` 写出 `72477E3C-85CE-49DE-AA3E-5D55909C22EA`。
Load `0x6f633440` 检查无符号 short 上限 3，然后读
BSTR、两个 LONG、两个 short、第二个 BSTR。第一 LONG
为 11 时读一个额外 LONG，版本大于 1 时再读两个 BSTR
（`0x6f633523..0x6f63357a`）。随后 `0x6f6335a1`
按 ILongArray IID 读取共享对象槽。版本 3 继续读
BSTR、LONG、两个 BSTR 和 LONG（`0x6f6335ae..0x6f633616`）。
Save 从 `0x6f633630` 写出对应字段，版本表
`0x6f658048` 的有效值为 2、3。

解析保留原始标量，并复用 ILongArray 读取器。公共值模型
的两个基类字段填零，流中无 GPValue 基类头。构造测试覆盖
v0 至 v3、类型 11、后继位置和逐字节截断。真实 MXD
和 ArcMap 人工验证仍待补充。

#### GPReplicaDescription 与 GPReplicaDatasets

同版 FeatureDataElements.dll 的 GPReplicaDescription
（`F163839A-58B8-45B9-93AD-88803E0FA50F`）持久化表为
`0x6f663104`，Load/Save 为 `0x6f634660 / 0x6f634770`。
Load 检查无符号 short 上限 1，随后依次读 LONG、
short、LONG、IGeometry 槽、IGPReplicaDatasets 槽和 short。
两个对象槽分别在 `0x6f6346fe`、`0x6f634732`。
后者的 IID `871E789A-BB4D-4CF6-822E-6B6BEFA4E76E`
由同版 ESRI.ArcGIS.Geodatabase 互操作程序集核实名为
IGPReplicaDatasets。

GPReplicaDatasets 的主 QI `0x6f63bea0` 对 IPersistStream
返回 +0x10，其表 `0x6f663db0` 的 GetClassID
`0x6f63bd50` 从 `0x6f6650e4` 复制
`FC68EC62-CDA0-4497-9977-B45820268A43`。
Load `0x6f63c480` 读取 short 和 int32 计数，正计数时
在 `0x6f63c51c` 委派到 `0x6f63ba80`，
后者在 `0x6f63badb` 调用 AfCore LoadObject。
集合的 `0x6f63c4bc` 使用有符号 jle，版本上限 1。
逐项读取先请求 IUnknown，再在 `0x6f63bafb` 对返回对象
查询 `0x6f665184` 的 IGPReplicaDataset IID。该 IID 也在
GPReplicaDataset 的主 QI `0x6f632760` 中匹配。
Save `0x6f63c550` 写版本 1 与计数，循环经集合主表
+0x28 的 `0x6f63b310` 在 `0x6f63b377` 调用 SaveObject。

Rust 在复制描述的 IGPValue 分派中复用带键几何及
GPReplicaDataset 读取器。集合和元素回引按登记类核对。
构造测试覆盖集合中的新对象和回引、描述尾字段与逐字节
截断。真实 MXD 宿主、其他接口实现及 ArcMap 人工验证仍待补充。

#### GPReplica

同版 FeatureDataElements.dll 的 GPReplica
（`E5524DFC-66E0-49B0-88E7-094040C98F74`）持久化表
`0x6f6628c4` 的 GetClassID、Load、Save 分别为
`0x6f6317f0`、`0x6f631850`、`0x6f631ad0`。

Load 检查无符号 short 上限 2。随后读 LONG、四个
AfCore BSTR、一个紧凑 Variant、LONG，再于 `0x6f63197f`
读普通带键对象槽。常量 `0x6f662a08` 的 IID
`E4C1358F-56CF-4C9B-99CD-1BF58D45F1BB` 经本地
ESRI.ArcGIS.Geodatabase 互操作元数据核实为
IGPReplicaDescription。槽后 `0x6f631999..0x6f631a07`
读取六个 LONG，`0x6f631a23` 读取 short。版本 2 再
读三个紧凑 Variant 和三个 short。Variant 调用经 IAT
`0x6f6571d4` 进入 AfCore 自由函数 Read。
Save 在 `0x6f631bce` 写对应的描述对象槽，并在
`0x6f631c7f` 依文档版本决定扩展段。没有 GPValue
基类头。Rust 在 IGPValue 槽复用紧凑 Variant 与复制描述读取器，
保留标量和描述对象键。构造测试覆盖 v0 至 v2、描述对象体、
外层回引、尾段边界与逐字节截断。真实 MXD 及 ArcMap 人工验证
仍待补充。

#### Field 作为 IGPValue

GdbCore.dll 10.1.0.3035 的 Field 主 QI `0x709df370`
在 `0x709df4b7` 比对 `0x70ac9fb0` 的 IGPValue IID，
命中时在 `0x709df4d5` 返回对象 +0x10。RTTI 对位
IPersistStream 表 `0x70ad5d28`，其 GetClassID
`0x709dfd80` 与 Load `0x709e1730` 和
[字段集合内的 Field](mxd-10.1-fields.md) 一致。编码值槽因此
复用已有字段读取器与对象引用表。构造测试覆盖 v0/v1/v2、
字段标志、后继位置、回引及逐字节截断。尚无真实 MXD
将 Field 用作编码值的例子，未进行 ArcMap 人工验证。

#### Index 作为 IGPValue

同版 GdbCore.dll 的 Index 主 QI `0x709ef8a0` 在
`0x709ef96d..0x709ef998` 比对 IGPValue IID
`92EE08B6-C757-4178-803C-67CD665AC801`（常量
`0x70ac9fb0`），命中后返回对象 +0x10；IPersistStream 仍由
对象 +0x1c 提供。持久化表的 GetClassID `0x709efc90` 返回
`826E2701-4DA6-11D1-8824-0000F877762D`，Load `0x709f04d0`
和 Save `0x709f05a0` 与 IIndexes 中的 Index 元素相同。

Rust 在共享编码值分派中接收 Index 新对象，并以登记类校验
同键回引。读取器复用 Index 的外层版本、GPValue 基类、
名称、三个标志字节和 IFields 槽，构造书签对 v0/v1 比较
两种入口，核对嵌套 Fields、回引、后继字段、非法版本及
逐字节截断回滚。真实编码值域宿主及 ArcMap/QGIS 人工验收
仍待验证。

#### IGPValue 候选清单闭合

重新用 10.1 Desktop 互操作程序集元数据枚举直接实现 IGPValue 的
类，并按 CLSID 去重，仍得到 138 个候选。将候选 CLSID 与 Rust
全部 16 字节类标识常量及 `read_gp_coded_value_entry` 的共享分派
逐项对照，结果如下。

- 134 个候选的 CLSID 在共享编码值分派中有对应读取入口。此计数
  包含本轮补接的 GPLayer 与 GPCompositeLayer；两类分别保留
  GPLayerBase 和 GPCompositeLayerBase 的版本位置、类身份及同键回引。
- FMEDataset 的公开候选 CLSID 为
  `B0AF2727-118C-4F9F-ABD1-C44CF8E548BB`，编码值写出使用内部持久化
  CLSID `D63AD8B8-AB46-4903-B158-26C3240DE0D9`。共享分派已按后者
  读取其无版本头 BSTR，因此该候选也已覆盖。
- GPHistoricalMarker 的 Load 和 Save 要求普通 ObjectStream 未提供的
  私有流接口；普通键控编码值槽不能完成其对象体往返，因此不增加伪读取器。
- GPRangeDomain2 和 GPCodedValueDomain2 在读取对象体前比较持久化流的
  IPersist 类标识，并继续查询专用接口。普通 ObjectStream 缺少这些接口，
  Save 走 S_FALSE 且不写对象体；这种残缺对象头不能成为可回读的
  GPCodedValueDomain 成员，因此保留为不支持边界，不把其后字节猜测为空体。

`gp_base_layer_reads_as_a_coded_value_and_back_reference` 对
GPLayer v0–v2 的全部截断位置、外层字段和同键回引做回归；
`gp_composite_derivatives_read_as_coded_values_and_layer_references`
覆盖 GPCompositeLayer 的版本、成员列表、回引和对象终点。两类证据来自
前述 GpObjects.dll 与 GeoprocessingLib.dll 的 Load/Save 对位。此次清单
闭合是静态分派与构造字节审计，不代表真实编码值域中存在全部候选，也未进行
ArcMap/QGIS 人工验收。

#### XMLIndexTag

GdbCore.dll 10.1.0.3035 的 SHA-256 为
`ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`。
类型库 CLSID `C83EC191-D234-4353-9522-722329D2BCBF` 在
本地 PE 中位于 `0x70ac303c`。主 QI `0x70963db0` 对
IGPValue 返回对象 +0x10，对 IPersistStream 返回 +0x1c。
RTTI 对位持久化表 `0x70acab5c`，Load 为 `0x709645c0`，
Save 为 `0x70964680`。

Load 检查无符号 short 版本不大于 1，随后依次读 GPValue
基类、AfCore BSTR、两个 4 字节量和另一条 AfCore BSTR。
对应调用位于 `0x70964606`、`0x7096461b`、
`0x70964638`、`0x7096464a`、`0x7096465e`。
Rust 通过 IGPValue 槽接入这两个版本，原样保留标量。
构造的拓扑书签覆盖值域回引、后继字段、版本拒绝和逐字节
截断回滚。真实 MXD 宿主与 ArcMap 人工验证仍待补充。

#### XMLIndexTags

同版 GdbCore.dll 的 XMLIndexTags CLSID 为
`78D0F170-0F98-41CF-8768-D7C8887C1935`。主 QI
`0x70964bf0` 将 IPersistStream 映射到对象 +0x1c，
RTTI 对应虚表 `0x70acacb0`。Load `0x709657c0`
检查无符号 short 版本不大于 1，于 `0x7096580c` 读
GPValue 基类，在 `0x70965823` 读有符号 LONG 计数。
正计数逐项在 `0x70965858` 调用 AfCore LoadObject，
以 `0x70ac8f70` 的 IXMLIndexTag IID 请求对象。Save
`0x709658c0` 对应写出计数和对象槽（`0x7096592c`、
`0x7096594f`）。

Rust 保留原始计数、对象槽顺序和回引，回引按登记类
检查是否为已确认的 XMLIndexTag 实现。构造拓扑书签测试
验证两个作用域的回引、后继字段、非法版本和逐字节截断回滚。
其他 IXMLIndexTag 实现及真实 ArcMap 工程仍待验证。

#### XMLIndex

同版 GdbCore.dll 的 XMLIndex（`18EC559B-07BE-4F98-8960-206636BA259A`）
持久化接口表为 `0x70aca980`。Load `0x70963510` 检查
无符号 short 版本不大于 1，然后读 GPValue 基类、AfCore BSTR、
IFields 槽、原始 4 字节量、两个 IXMLIndexTags 槽和尾部 BSTR。
三个对象槽的调用点为 `0x70963592`、`0x709635c6`、
`0x709635e4`，IID 常量分别位于 `0x70ac8e70` 与
`0x70ac8f80`。Save `0x70963620` 对应写出各字段。
Rust 复用字段集合和标签集合的读体，按登记类检查标签回引。
构造书签覆盖集合复用、后继字段、非法版本和截断回滚。
真实 MXD 和 ArcMap 人工验证仍待补充。

#### GPHistoricalMarker 的流接口要求

FeatureDataElements.dll 10.1.0.3035 的 SHA-256 为
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`。
主 QI `0x6f629a40` 分别核对 IGPValue 和 IPersistStream IID。
RTTI 将持久化接口定位到对象 +0x18、虚表 `0x6f661ba4`。
GetClassID `0x6f629c40` 传入 `0x6f661c44` 的
`177BAF01-FF42-4E08-B1E9-866C4E61CD1E`。

Load `0x6f629cb0` 与 Save `0x6f629d50` 都经
`0x6f62a080` 对流查询私有 IID
`AC0CAC11-2109-4F21-B98F-237B26DA9802`。缺少该接口时，
Load 在 `0x6f629cde` 返回 E_INVALIDARG；Save 走
`0x6f629e21` 返回 S_OK 且没有写入对象体。
查询成功时，Load 经该接口的 +0x0c 和 +0x14 分别读取
BSTR 与 Variant。Save 从 `0x6f629db3` 开始写入通过
该接口表达的数据，后续有条件分支。普通 IStream 的读取行为
无法用于推导此类的对象体。尚待定位私有接口的持久化实现，
确认 MXD 宿主是否提供该接口，并在 ArcMap 中验证。

SystemCore.dll 10.1.0.3035（SHA-256
`f63cf9494acc155df7fa6ffcfc388f867b76ed005eac074f67161b3f7de3ad1a`）
的已有 Ghidra 导出显示，ObjectStream 读写入口分别在
`0x7ffcff70` 与 `0x7ffcf7e0` 将自身流接口传给
IPersistStream::Load 和 Save。对象流接口表 `0x800710dc`
的 QI thunk `0x7ffcdb00` 委派给控制 IUnknown。对非聚合
实例，构造器 `0x7ffcf030` 将其设为对象本身，主表
`0x800710b0` 的 QI 为 `0x7ffcf3f0`。复核本地 PE，
该方法的七项 IID 比对及回退 `0x800533e0` 的三项比对均
不含历史标记请求的 IID，未命中返回 E_NOINTERFACE，
也不向底流继续查询。因此该普通 ObjectStream 路径会触发
上述无对象体写出与读入失败行为。现有解析器保留未支持对象的
停止边界，未把此标识视为可读取的空体。聚合宿主、提供私有
接口的其他流及真实 ArcMap 工程仍未验证。

#### 历史标记私有 IID 的其他调用方

对 Desktop 10.1 介质已提取 DLL 扫描 IID
`AC0CAC11-2109-4F21-B98F-237B26DA9802` 的完整磁盘字节，
命中 FeatureDataElements、GdbCore 和 SdeFDB。复核两处创建路径：
GdbCore.dll 10.1.0.3035（摘要见 RecordSet 小节）在
`0x70998d0b` 创建 `0x70ac9480` 指向的类；
SdeFDB.dll 10.1.0.3035（SHA-256
`6b56d69e3e32736f08716c11f402bb90e9f67c74ed4e7cc017de1f9f3e6aeed0`）
在 `0x7e83662b` 创建 `0x7e8939c8` 指向的类。
两者的 CLSID 均为 GPHistoricalMarker，分别在
`0x70998d38`、`0x7e836658` 向创建结果请求该私有 IID。
FeatureDataElements 的类 QI 在 `0x6f629a79` 比较同一 IID，
确认该接口确实由标记对象本身提供。

GdbCore 的调用方 `0x7098f1db` 创建标记后，分别在
`0x7098f1ef`、`0x7098f21b` 传入值调用私有接口
+0x10 和 +0x18。这些调用证实 IID 可用于持有标记值的对象，
尚未发现把该对象作为持久化流交给 Load 或 Save 的调用点。
普通 ObjectStream 的排除结论保持适用。专用流宿主和
ArcMap/QGIS 人工验收仍待验证。

#### 二代值域及历史标记的实档筛查

从仓库样本及本地研究目录筛选 OLE 签名匹配的 MXD/MXT，
按整档 SHA-256 去重后得到 142 份。用 `mxd2qgz inspect`
枚举流，随后用 `extract` 提取所有长度至少 16 字节的流，
共成功提取 3077 条，无提取失败。按 Windows 磁盘字节序搜索
GPRangeDomain2、GPCodedValueDomain2 和 GPHistoricalMarker
的完整 CLSID，三者均为零命中。已提取的 10.1 介质
132 条和 10.8 介质 136 条 Maps/PageLayout 流也无命中，
这两组与上述档案可能重叠。

该结果只排除所检流中的明文 CLSID 作为当前实档证据，
压缩、间接表示和其他工程仍需另查。未观察到普通 ObjectStream
留下无体头的实档，也未进行 ArcMap/QGIS 人工验收。
保留解析器的既有停止边界。

### GPSAHorizontalFactor 与 GPSAVerticalFactor

两类来自 ArcMap 10.1.0.3035 的 `GPSACore.dll`。沿 RTTI 确认持久化接口
`+0x1c` 后，水平 Load/Save 为 `0x748e00f0/0x748e01b0`，垂直为
`0x748fead0/0x748feb90`。两者读版本 0 或 1、共有 GPValue 基类体及
一个 LoadObject 槽，写侧固定写版本 1。对象槽分别请求 IID
`{6FD6F6E0-EFB0-42BC-8BA2-843FFDFE77CE}` 与
`{42AA082B-2FC2-4939-AD2E-92F563E4356F}`。同模块的构造引用和 10.1
安装介质的类注册清单将槽的常规实现对应到 PathDistanceHorizontalFactor
`{9FDAFBBC-A491-43D7-9D41-D288BBA568E1}` 与 PathDistanceVerticalFactor
`{1D4EFECC-B85C-4EB9-B09B-CEF8C225B5A3}`。

内层证据为 `RasterDistanceOp.dll` 10.1.0.3035（SHA-256
`338c4149bcc91d2b503544270c72e80aaf89c7bec54b95a8a28154d455eccaae`）。
持久化接口虚表 `0x7c1d9070/0x7c1d9850` 的 Load/Save 分别为
`0x7c1cf6c0/0x7c1cfb00`、`0x7c1d30d0/0x7c1d3ba0`。GetClassID 写入
的常量位于 `0x7c1d8cac/0x7c1d8cbc`。两类接受版本 0 或 1，均先读
u16 版本和 LONG 选择子。按 Load 跳转表 `0x7c1cfae0/0x7c1d3b78` 与
AfCore 的读写调用复核其余段：

| 内层类 | 选择子 | 顺序消费 |
| --- | --- | --- |
| 水平 | 1、2 | 2 个 double |
| 水平 | 3、4 | 3 个 double |
| 水平 | 5 | `String::Read` 路径 |
| 垂直 | 1、7、8 | 3 个 double |
| 垂直 | 2、3、5、6、9、10 | 4 个 double |
| 垂直 | 4 | `String::Read` 路径 |
| 两类 | 其他值 | 无后继字段 |

解析保留选择子、原始 double 位模式和路径，支持空对象、同类回引及完整对象体。
遇到不同对象类无法确定边界，沿用外层 FeatureBookmark 的事务回退。
合成工程覆盖各选择子、版本和截断。路径读出后 ArcMap 尝试加载外部因子表，
本解析器仅保留路径文本。实际工具参数及 ArcMap 工程读写待实档验证。

### GPSASemiVariogram

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946a20` 对应持久化
虚表 `0x74930d60`，CLSID `{7A732377-B6B8-41AB-AD2D-C2051E82A494}`
位于 `0x74930e3c`，与安装介质类注册清单一致。用 objdump 检查 Load
`0x748f2030` 和 Save `0x748f2290`。Load 读版本 0 至 3、GPValue
基类体、仅 v1 存在的 IName 槽（IID 常量 `0x7492ce50`）及 LONG
变异函数类型。v0 至 v2 的 Lag 以 LONG 字节数加原始窄字符存储，
读取后将文本 `#` 视作缺省标记。v3 的 Lag 改为 double。其后依次读取
Range、PartialSill、Nugget 三个 double，Save 固定写 v3。

字段名与安装介质 `esriSpatialAnalyst.olb` 的 IGPSASemiVariogram
类型库条目 88 对照。Save 经 `+0x14`、`+0x28`、`+0x18`、
`+0x20`、`+0x1c` 取值，分别对应 VariogramType、Lag、Range、
PartialSill、Nugget。读取器保留原始枚举和 double 位模式，旧 Lag
保留窄字符字节。合成测试覆盖 0 至 3 版、回引和逐字节截断回滚。
旧值的实际代码页及 ArcMap 工程内对象待实档验证。

### GPRasterCalculatorExpression

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946094` 对应持久化
虚表 `0x7492d1fc`，CLSID `{F745D0A1-22A2-4AEE-893E-01EAB8603BB8}`
在 `0x7492d364`。用 objdump 核对 Load `0x748d4670`、Save
`0x748d47e0`。Load 接受版本 0 或 1，读 GPValue 基类、AfCore
`String::Read` 表达式、带符号的 LONG 参数数量。数量大于零时，每行
经 `0x748d4727` 读取一个请求 IID
`{92EE08B6-C757-4178-803C-67CD665AC801}` 的 IGPValue。
Save 固定写 1，按同一顺序写表达式、数量和对象槽。

分派复用编码值域的 IGPValue 列表、登记表和嵌套限制。合成书签覆盖
表达式、负数量、对象及回引、空槽和截断后的事务回滚。
实际 ArcMap 工具参数工程待验证。

### GPSAExtractValues

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946378` 对应持久化
虚表 `0x7492ed60`，CLSID `{C079D387-7473-41D7-BA10-AC9A92F81A0C}`
位于 `0x7492ef90`。用 objdump 核对 Load `0x748da550` 与 Save
`0x748da720`。Load 接受版本 0 或 1，读 GPValue 基类体和四字节有符号
行数。行数大于零时，每行在 `0x748da5fd/0x748da618` 顺序读取两个
请求 IGPValue IID 的对象。Save 依据 `0x7492cb98` 的版本映射，生成对象
体时写版本 1，其后仍是基类、行数、两列对象。

读取器保持行边界和原始行数。每行至少需要两个空对象头的总长度，
实际对象和回引共用宿主登记表。合成书签覆盖非正行数、两列配对、
跨行回引和截断回滚。真实 ArcMap 工具参数记录待验证。

### GPSATimeConfiguration

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946bb0` 对应持久化
虚表 `0x749313a4`，CLSID `{24733FD0-2CDE-4446-B65E-8F239D77DE7E}`
位于 `0x749314bc`。Load `0x748f6ca0` 读取版本 0 或 1、GPValue
基类体和请求 IID `{85811371-0D46-4593-BB58-649B2E58E2EC}` 的对象槽。
同模块的构造类标识和安装介质类注册清单将其对位到 TimeConfiguration
`{0AA31980-3D44-439A-A8BF-C7D4C9D8F30B}`。

内层来自 `RasterSolarOp.dll` 10.1.0.3035（SHA-256
`ec8a6b3569fbc555d3a48ee5d25957574ee926fd2c863a9a193fefe80cd0ea31`），
RTTI `0x7ca3261c` 对应持久化虚表 `0x7ca2bc10`。用 objdump 核对
Load `0x7ca23c00` 和 Save `0x7ca23d40`。Load 接受版本 0 或 1，
读取 LONG 选择子。值 2 后接一个 LONG 和两个 double，值 3 后接
三个 LONG，值 4 后接一个 LONG。其余选择子在该版本无后继字段。
写侧采用相同分支和顺序。GetClassID 在 `0x7ca23bb3` 取类标识常量
`0x7ca2a8c0`，与外层构造匹配。

解析保留选择子、各整数和 double 的原始位模式。合成书签验证三类
参数、默认分支及截断回滚。选择子的具体日照参数语义和真实工程仍待验证。

### GPSAWeightedSum

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946f28` 对应持久化
虚表 `0x74932ed8`，CLSID `{1F1DB699-D05C-4C50-B951-B7969E0397E3}`
位于 `0x74933038`。用 objdump 核对 Load `0x7490d070`、Save
`0x7490d2a0`。Load 接受版本 0 或 1，先读 GPValue 基类体和有符号
四字节行数，正数时每行在 `0x7490d12c/0x7490d14c/0x7490d171` 连读
三个 IGPValue 对象槽。Save 在 `0x7490d3a8/0x7490d426/0x7490d47f`
按相同顺序写三列。

读取器同 GPSAExtractValues 一样保留原始行数和行边界，各列共用宿主
登记表。合成书签覆盖负行数、三列记录、第三列的跨行回引及逐字节截断回滚。
实际 ArcMap 参数工程中的各列对象类型待实档验证。

### GPSARemap

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946968` 对应持久化
虚表 `0x74930820`。安装介质注册为
`{F402D0A9-F032-476A-BCBB-D48CF041C24E}`。用 objdump 核对
Load `0x748ee2d0`、Save `0x748ee750`。Load 接受版本 0 至 5，
依次读取 GPValue 基类、仅 v1 的 IName、LONG 模式、LONG 行数。
v3 及以后在行列表之前增加 short 和 LONG。模式值 1 走数值范围行，
其余走窄字符来源值行，两类都包含 LONG 目标值和带字节数的窄字符说明。
v4 及以后在列表之后再读一个 short 和两个 LONG，读取点为
`0x748ee6ca/0x748ee6f5/0x748ee70e`。Save 对应的尾段从 `0x748eebc0`
开始。

现有两个固定模式类继续按各自类标识确定行布局。合成书签覆盖通用类
的六个版本、两类行、后继字符串和截断回滚。旧文本的实际代码页及
通用对象在加权叠加表中的真实工程记录待验证。

### GPSAWeightedOverlayTable

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946e80` 对应持久化
虚表 `0x74932a34`，CLSID `{96017C94-F471-42A7-86EF-633B40650F8C}`
位于 `0x74932c30`。用 objdump 核对 Load `0x74902bf0`、Save
`0x74903160`。Load 接受版本 0 至 2，先读 GPValue 基类，再读下面两种
结构。Save 写 v2，键与其他同流对象共用 ObjectStream。

| 版本 | 行计数前 | 每行的三个 IGPValue 槽之后 |
| --- | --- | --- |
| 1 | IName、两个 double、一个 LONG | 带符号 LONG 重分类行数，以及每行的窄字符来源值、LONG 目标值、窄字符说明 |
| 0、2 | IGPEvaluationScale 对象槽 | IGPSARemap 对象槽 |

v1 数值读取点为 `0x74902d0d/0x74902d20/0x74902d33`，旧行数据由
`0x74902f04` 起的循环读取。普通 IGPValue 三列的读取点为
`0x74902e80/0x74902ea7/0x74902ece`。新版槽分别请求
`{B465C093-81F8-4DEA-A133-F2231D1D1DBC}` 和
`{B60AF0D2-4C41-4B41-BB28-C37728BA1FBB}`。根据同版
`esriSpatialAnalyst.olb` 条目 78、81 的接口和 coclass 关联，以及
GPSACore 的类型实现，比例尺度槽接入 GPEvaluationScale，重分类槽复用
GPSARemap、GPSANumberRemap、GPSAStringRemap。

读取器保留旧行原字节、表行边界和回引，沿用 FeatureBookmark 的事务回退。
合成测试覆盖三种版本、旧行空计数、新对象、跨行回引和逐字节截断。
实际 ArcMap 加权叠加表中的三列对象及旧 IName 的打开结果待实档验证。

### GPSATopoFeatures

ArcMap 10.1.0.3035 的 `GPSACore.dll` RTTI `0x74946c50` 对应持久化
虚表 `0x749316f8`，CLSID `{8371765F-0F0B-4868-B786-015B2E2C1C10}`
位于 `0x74931830`。用 objdump 将 Load/Save 的跳板
`0x749215b4/0x749215ba` 对到导入表 `0x7492c248/0x7492c244`，
目标是 GeoprocessingLib.dll 的 GPValueTableBase
`0x71de7e50/0x71de8090`，与 [GPValueTable](#gpvaluetable) 共用流布局。

读取器沿用列 IName、行列计数和 IGPValue 单元格解析。合成书签
验证列名和单元格的回引、后继字段及逐字节截断回滚。
拓扑工具生成的真实工程和其他列 IName 的类覆盖仍待验证。

### 栅格环境的压缩、金字塔与分块大小

证据来自 ArcMap 10.1.0.3035 的 `GpRasterFunctions.dll`（SHA-256
`2922bd518dedfb15444de5a57fffb22f21c38432cea9b323e4ba931f12eed964`）。
用 RTTI 对位完整对象的 `+0x1c` 持久化接口，按 objdump 和导入表核对
Load/Save。类标识与安装介质的注册清单及 PE 内 GUID 一致。

| 对象 | RTTI／持久化虚表 | Load／Save | Load 版本与参数 |
| --- | --- | --- | --- |
| GPRasterGDBEnvCompression | `0x748b9b28 / 0x748a7de0` | `0x74873930 / 0x74873a30` | v0–v2，两个 LONG |
| GPRasterGDBEnvPyramid | `0x748b9bd8 / 0x748a812c` | `0x748752c0 / 0x74875460` | v0–v4，short 和两个 LONG；v3 起再加两个 LONG，v4 再加 short |
| GPRasterGDBEnvTileSize | `0x748b9d98 / 0x748a8698` | `0x74877c50 / 0x74877d50` | v0–v2，两个 LONG |

三类均先读自身版本和 GPValue 基类。仅 v1 在表中参数之前读取一个
IName 槽，IID 常量位于 `0x748a614c`。复用现有名称分派，参数保留原始位模式。
合成书签测试覆盖各版本、回引、后继数据及截断回滚。枚举语义以及真实
ArcMap 书签中的参数值待验证。

### GPRasterGDBEnvStatistics

同版 `GpRasterFunctions.dll` 的 RTTI `0x748b9cf0` 对应持久化虚表
`0x748a844c`，CLSID `{94F81626-002E-4C51-8829-A04C6CB5E8EA}` 位于
`0x748a84e4`。Load `0x748769d0` 接受版本 0 至 3，读 GPValue 基类后
仅 v2 消费 IName。接着读一个 short、两个 LONG 和版本化忽略值。
同版 `esriGeoprocessing.olb` 中的 IGPRasterGDBEnvStatistics 声明依次为
CalculateStatistics、XSkipFactor、YSkipFactor、IgnoreValue。

v0/v1 的 `0x74876ae4` 将固定长度 4 传给 AfCore
`AfStreamRead(IStream*, wchar_t*, …)`。同版 AfCore 入口 `0x68a84830`
原样将长度传给 IStream::Read。这四字节读入随后释放的临时槽，
解析器保留原字节。v2/v3 的 `0x74876ab8` 改用自由函数 ReadString，
保存侧 `0x74876b70` 固定写 v3 和 BSTR。合成测试覆盖四版、旧字段后继
边界、BSTR 结束符和截断回滚。四字节的历史用途与实档仍待验证。

### GPAnalysisCellSize

同版 `GpRasterFunctions.dll` 的 RTTI `0x748b8134` 对应持久化虚表
`0x748a4cf4`，CLSID `{D042DFF8-EAA2-4706-B3DE-6E62CFEDA76A}` 位于
`0x748a4e5c`。Load `0x748621c0` 接受 0 或 1，读取 GPValue 基类，
在 `0x74862223` 读取 double，随后 `0x74862235` 调 AfCore 成员函数
String::Read。Save `0x748622b0` 写固定版本 1，然后写基类、double 和
成员 String。合成书签覆盖两种版本、数值位模式、空和非空文本、回引和截断。
文本后续用途及真实 ArcMap 参数工程仍待验证。

### GPArcInfoItem

证据来自 ArcMap 10.1.0.3035 的 `FileDataElements.dll`（SHA-256
`5c4703596f243daf7025cc1d0e435cf6522dbcb4a02b77529d0694aef4ef5f3c`）。
RTTI `0x6f9efeb4` 对应持久化虚表 `0x6f9dd350`，CLSID
`{6DDDBBB2-41DC-4F12-913E-803196EB33FA}` 位于 `0x6f9d86a4`。
用 objdump 对位 Load `0x6f9c90c0` 和 Save `0x6f9c9200`。
Load 接受 v0/v1，GPValue 基类后依次读两个 AfCore 成员 String、
五个 LONG、三个 short。Save 对称写入。读取器按流序保留标量。
合成书签覆盖两种版本、非空名称、后继字段、回引、超限版本和逐字节
截断回滚。成员语义及原生书签待实档验证。

### GPDataFile 和 GDSData

ArcMap 10.1.0.3035 的 `GpObjects.dll` RTTI `0x747ff7f4` 对应持久化
虚表 `0x747ac59c`，CLSID `{763035E4-E5C9-4AAF-A60C-65C38ADDB5EF}`
位于 `0x747ac65c`。Load `0x746aac00` 接受版本 0 或 1，先读 GPValue，
再于 `0x746aac69` 读取请求 IID
`{BDFD716D-E902-4907-9C97-65DA73F02AE9}` 的对象，最后连续读取三个
AfCore 成员 String。Save `0x746aacc0` 顺序相同。同版
`esriGeoDatabaseDistributed.olb` 条目 85 将该 IID 定名为 IGDSData。

内层证据来自 `GeoDataServer.dll` 10.1.0.3035（SHA-256
`2c89c12ffc1097e2fe4ebf769683ca5940f40ba1933f4edf18aebbd25742bc17`）。
GDSData 的持久化虚表 `0x71718994` 经 RTTI `0x717240c0` 对位，
CLSID `{8B77E69C-2A95-42E3-88E3-22A612B69752}` 位于 `0x71718a70`。
Load `0x716f1a20` 读取有符号 short 版本（上限 3），随后顺序读取
LONG 长度、该长度的原字节、成员 String、LONG、short。v2 增加
IPropertySet 槽（`0x716f1b34`），v3 追加成员 String
（`0x716f1b4c`）。Save 入口 `0x716f1b70` 按文档版本选择布局。
用 objdump 和 PE 导入表核对读写调用。

读取器保留原字节，限制长度，且复用 PropertySet 及共享引用表。
合成书签覆盖 v0 至 v3、有符号版本比较、非空数据和属性对象、
父对象后继字符串及逐字节截断回滚。负数据长度作为无效输入拒绝。
嵌入数据的内部编码和真实 ArcMap 工程待查。

### GPWorkspaceExtension

ArcMap 10.1.0.3035 的 `FeatureDataElements.dll`（SHA-256
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`）
RTTI `0x6f680da0` 对应持久化虚表 `0x6f663a80`，CLSID
`{8B233DBE-0591-459B-BFD1-468D2DB5267D}` 位于 `0x6f663b00`。
用 objdump 核对 Load `0x6f63a730`、Save `0x6f63a7b0`。
Load 接受 v0/v1，读 GPValue 基类，随后于 `0x6f63a780` 调用
AfCore String::Read，再于 `0x6f63a793` 读 16 字节 GUID。
Save 以相同顺序写出这两个字段。读取器保留名称及 GUID 原字节。
合成书签覆盖两种版本、后继字段和截断回滚。真实 ArcMap 参数工程待验证。

### GPFieldInfo

ArcMap 10.1.0.3035 的 `GpObjects.dll` RTTI `0x748001b8` 对应持久化
虚表 `0x747af44c`，类标识为 `{2ECE5CD7-8567-44C7-A6A3-C86FAF2B5550}`。
依据安装介质类注册清单、objdump 和 PE 导入表核对 Load `0x746d4f30`、
Save `0x746d51f0`。Load 接受 v0 至 v2，读 GPValue 基类和有符号 LONG
计数。正数时每行依次读 LONG、两个自由函数 ReadString 的 BSTR、LONG、
short。v2 每行随后追加 BSTR、LONG、BSTR、两个 LONG，读取点为
`0x746d50aa/0x746d50c4/0x746d50e0/0x746d50fa/0x746d5114`。
Save 根据文档版本选择是否写行扩展。

解析保留各行及原始标量，依据最小行宽检查计数。合成书签覆盖三种
版本、空及非空文本、多行、非正计数、后继数据和截断回滚。
实际 ArcMap GP 参数工程与各标量业务语义待验证。

## LocatorWorkspaceName 回引的接口检查

SystemCore 10.1.0.3035 的 `0x7ffd0063` 在登记实例上查询宿主请求
的接口。通用名称读取器据此使用登记类检查 IName 回引，对已确认
缺少该接口的 PropertySet、UID 和 GPMultiValue 返回错误。
LocatorWorkspaceName 的 IUnknown 入口按登记键保留回引。

构造测试以 TableName 类标识指向这三个已登记类，确认 FeatureBookmark
退回起点并保留引用表。其余实现仍需核对接口，尚无该组合的实档或
ArcMap 10.1 人工验证。

### NAClassFieldMap

NetworkAnalyst.dll PE32 10.1.0.3035 的 SHA-256 为
`8c4ebaee71aad63c25616aa806674018479829d97bc01c7ed3b8845813698532`。
RTTI 主表 `0x7af9de24` 的 QI `0x7af05f30` 比较 IGPValue
（IID 常量 `0x7af9dffc`）及 IPersistStream。持久化表
`0x7af9dea8` 的 GetClassID `0x7af07510` 返回
`{E61C9FF8-06BF-42E5-AD66-849364B48549}`。Load
`0x7af07570` 读有符号版本（上限 1），在 `0x7af07604`
调用 DECoreLib GPValue::Load，再读有符号行数。非正值跳过循环。
每行 `0x7af07671`、`0x7af07690` 调用 AfCore ReadString
读取 BSTR，`0x7af076a9` 调 Variant::Read(false)，全程沿用
宿主对象流。Save `0x7af077e0` 写同样的字段序。

构造书签覆盖非空行、Variant、同键回引、负版本、负计数和截断回滚。
尚无该类在实际编码值域中的实档或 ArcMap/QGIS 人工验收。

### GPNAHierarchySettings

GPNAFunctions.dll PE32 10.1.0.3035 的 SHA-256 为
`3c6f3dc1d5bfd9d848035bbd5b9c599859330759f29b26b2654838e91ce9178c`。
安装介质文件以 objdump 复核。RTTI 对应的 QI `0x74555ff0`
在 `0x74556029` 比较 IGPValue IID。持久化表 `0x745e1d38`
的 GetClassID `0x74556230` 返回
`{07F27D22-A56C-419B-9931-DD38C60897F1}`。

Load `0x74556320` 读取无符号版本，拒绝 0，随后调用
GPValue::Load（导入槽 `0x745dc29c`），再读取两个有符号
32 位值，分别写入持久化接口指针的 `+0x34` 和 `+0x38`。
Save `0x74556290` 写版本 0，再调用 GPValue::Save 并写回两个
值。解析按 Load 的接受条件处理，保留原始标量。构造书签覆盖
版本 1 和 65535、拒绝版本 0、同键回引和截断回滚。
实际编码值域宿主、标量语义及 ArcMap/QGIS 人工验收仍待确认。

### GP3DADecimate 与 GP3DAInterpolate

GpTinFunctions.dll PE32 10.1.0.3035 的 SHA-256 为
`c474482ba93c5d3a5baa110a7341df950bff2804fbd880f7895ce931737283cd`。
安装介质文件以 objdump 复核。RTTI 将持久化表 `0x74ef9344`
和 `0x74ef97c4` 分别对应到 GP3DADecimate 与 GP3DAInterpolate。
两表的 GetClassID 通过 `0x74edbf98` 调 DECoreLib GPValue::GetClassID
（`0x6e955720`），从接口指针 `+8` 返回构造函数写入的 GUID。
两类持久化接口位于完整对象 `+0x1c`，构造函数在
`0x74d41498` 和 `0x74d42f36` 分别向完整对象 `+0x24` 写入
`{1C8379B1-158A-49C2-979C-E948E07BA303}` 与
`{41850EFE-51DE-43A4-8147-B88CCA19CF3C}`。QI 共用的 IGPValue
IID 常量位于 `0x74ef93e4`。

Load `0x74d41fb0` 和 `0x74d44240` 都接受无符号版本 0、1，
然后调用 GPValue::Load。前者再依次读 long、double、long，
后者再读六个 long 和一个 double。导入槽 `0x74ef8050` 和
`0x74ef8054` 分别为 AfStreamRead 的 long 与 double 重载。
Save `0x74d42080` 和 `0x74d44360` 按相同字段顺序写出。
构造书签覆盖两个读取版本、拒绝超限版本、同键回引和截断回滚。
字段语义、实际编码值域宿主及 ArcMap/QGIS 人工验收仍待确认。

### GPFieldInfoEx

FeatureDataElements.dll PE32 10.1.0.3035 的 SHA-256 为
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`。
安装介质文件以 objdump 复核。QI 在 `0x6f627897` 比较 IGPValue IID
（常量 `0x6f658604`）。RTTI 对应的持久化表 `0x6f661888` 的
GetClassID `0x6f628440` 返回 `{4BC6F3FB-4666-425D-BBB5-F09BE77A4E5E}`。

Load `0x6f6284a0` 接受无符号版本 0 和 1，在 `0x6f6284e2`
调用 GPValue::Load，再在 `0x6f6284f0` 调用 AfCore 的 String::Read。
Save `0x6f628510` 写版本 1，按相同顺序保存基类和字符串。
构造书签覆盖两个可读版本、超限版本、同键回引和截断回滚。
实际编码值域宿主及 ArcMap/QGIS 人工验收仍待确认。

### GPAddressLocatorStyle

Geocoding.dll PE32 10.1.0.3035 的 SHA-256 为
`e5dc7d6cf515b7c7e9fd9e0342780818d261c2762ebbd348c5c2fc318c71819c`。
安装介质文件以 objdump 复核。RTTI 对应持久化表 `0x714fbf94`
位于对象 `+0x1c`。构造函数 `0x71377b1b` 向对象 `+0x24`
写入 `{C0B10685-71F8-4CD2-B33A-8C9190B8E807}`。GetClassID
经 `0x714cd5a2` 调 GPValue::GetClassID，复制接口指针 `+8` 的 GUID。

Load `0x71379020` 接受无符号版本 0 至 4，调用 GPValue::Load，
随后调用两次 String::Read 并读一个 short。该 short 为零时，
`0x713790c8` 直接跳到成功返回，没有版本尾段。构造书签覆盖
五个版本的空配置、超限版本、回引和截断回滚。

非零时，Load 依次读取三个 IID `{6B2072E3-23F7-11D1-89D8-006097AFF44E}`
的接口槽、一个有符号行数及按版本读取的行（`0x7137b2e0`）。
版本 1 再读一个字节，版本 2 至 4 再读 IPropertySet，版本 3 至 4
再读一个 short。最后一个 short 非零时读取 Variant::Read(false)
和 IID `{D7FCBB04-8E59-4FFB-9EE5-EC670AA892E0}` 的接口槽。
解析器已支持三个前导槽为空或为已知 Fields 的配置，保留版本 1 的字节、
已知 PropertySet 槽及版本 3、4 的尾段标志和 Variant。

参考数据行 Load `0x7137b2e0` 读 String，版本 4 再读 short，
接着读第一个 long。版本 2 至 4 按第一个 long 的正值循环加载
IID `{1714D59B-FB22-11D1-94A2-080009EEBECB}` 对象
（`0x7137b403`）。所有版本随后读第二个 long 及接口槽
（`0x7137b4ce`）。按第二个 long 读取值时，版本 0、1 每值
包含字符串计数及 String 列表（`0x7137b550`、`0x7137b59a`），
版本 2 至 4 每值为 Variant::Read(false)（`0x7137b50e`）。
末尾读取另一接口槽（`0x7137b690`）。构造书签覆盖两类值、
版本 4 的附加 short、宿主回引及截断。esriSystem 10.1 类型库将该列表的 IID 对应到 IUID，SystemCore 的 UID
对象体见 [原生读写记录](mxd-boundary-luna.md)。解析沿用同一对象表，
构造书签覆盖列表中的 UID 新对象和同键回引。其余未核对的非空接口
对象仍返回明确错误，实际宿主及人工验收仍待确认。

从 10.1 esriGeoDatabase.olb 的 MSFT 类型库资源按本地类型定义解析，
`{6B2072E3-23F7-11D1-89D8-006097AFF44E}` 对应 IFields，
`{D7FCBB04-8E59-4FFB-9EE5-EC670AA892E0}` 对应 IDETable。
配置的三个 IFields 槽与参考数据行的 IFields 槽接入了同一个
[GdbCore Fields 读取器](mxd-10.1-fields.md)。构造书签覆盖从行槽回引到
配置槽内的新 Fields。Geocoding.dll 中配置尾槽和行末槽的调用点
`0x7137926b`、`0x7137b684` 都取 `0x714fba3c` 的 IDETable IID。
两槽复用 DEMosaicDataset 的 IDETable 类分派。构造书签在行末覆盖
标准 DETable，在 v4 配置尾槽覆盖 DETextFile。其他 IFields 或
IDETable 实现的最终核对见下节；真实 MXD 宿主仍待核对。

#### GPAddressLocatorStyle 接口实现清单闭合

对安装介质中的 60 个 10.1 Desktop 互操作程序集使用
`System.Reflection.Metadata` 枚举全部 COM 类及其 GUID，并分别筛选
直接实现 `IFields` 和 `IDETable` 的类。接口定义与接口别名不计入
COM 类清单。

- `IFields` 只有 FieldsClass
  `F94F7535-9FDF-11D0-BEC7-00805F7C4268`。该 CLSID
  正是共享 `FIELDS_CLASS_ID` 读取器覆盖的对象。
- `IDETable` 有 DEShapeFile、DEDbaseTable、DEArcInfoTable、
  DEVPFTable、DETextFile、DETable、DEFeatureClass、
  DERelationshipClass、DERasterCatalog、DERasterBand 和
  DECoverageFeatureClass 共 11 个类，均已在
  `read_de_table_interface_slot` 的允许类中。
- 该分派还列入原生 QI 已证明实现 IDETable、但互操作类型声明未直接
  列出的 DETableInfo、DEFeatureClassInfo、DERasterCatalogInfo 和
  DERelationshipClassInfo。四类使用各自的紧凑表读取器。

因此 GPAddressLocatorStyle 的三个 IFields 槽、参考数据行 IFields
槽、配置尾槽和行末 IDETable 槽已覆盖 10.1 Desktop 基线声明的接口
实现。该结论来自元数据枚举和已有原生 QI/Load 证据；真实
GPAddressLocatorStyle MXD 宿主及 ArcMap/QGIS 人工验收仍未完成。

### DETable

10.1 esriGeoDatabase 类型库将 DETable 对应到
`{9C8405DB-BB87-4BD6-932D-7FFB35B04BA0}`。FeatureDataElements.dll
10.1.0.3035 的 DETable 构造函数将持久化虚表 `0x6f65eb84` 装到
对象 `+0x1c`，从 `0x6f65b9ac` 复制该 CLSID 到对象 `+0x24`。
该表的 Load 和 Save 分别经 `0x6f64a4ce`、`0x6f64a4d4` 转发到
DECoreLib.dll 10.1.0.3035。后者的 SHA-256 为
`a57d35741decebe0765e8942268a934990763f52813b55eadf126de7d3042c2f`。
以下偏移相对于持久化接口指针，以 objdump 复核。

| Load | 读取顺序 |
| --- | --- |
| DataElement `0x6e942b50` | 无符号版本（上限 2）、GPValue、三个 String、三个 short。v2 且第三个 short 为 `0xffff` 时先调 `0x6e943ac0`。随后读有符号计数，逐项按 IDataElement IID 调 LoadObject。 |
| DEDataset `0x6e9453b0` | 无符号版本（上限 2）、DataElement、long、两个 short、long，v2 再读一个 String。 |
| DETableBase `0x6e94e540` | 无符号版本（上限 4）、DEDataset、short、一个 String。内部字节 `+0xa4` 非零时再读五个 String、long、IStringArray、IPropertySet、有符号计数及 IGPSubtype 槽、有符号计数及 IGPControllerMembership 槽。该分支在 v2+ 再读 short 和两个 String，v3+ 再读 short 和四个 String，v4 再读 short。所有路径末尾读取 IFields 和 IIndexes。 |

DETable 构造函数在 `0x6f61daa2` 将对象 `+0xc0`（相当于持久化
接口 `+0xa4`）置 1。Load 在 `0x6e94e5cf` 直接测试内存中的该字节，
此前未从流读取它。Save `0x6e94e890` 在 `0x6e94e929` 也测试
该内存字节。对标准 DETable 构造路径，读取器应按非零路径取字段，
无需在流中读额外标志。请求的子槽接口由各 LoadObject 的 IID 和
10.1 esriGeoDatabase、esriSystem 类型库核对。已在两个 IDETable 槽接入标准 DETable 对象体及 StrArray、PropertySet、
Fields。构造测试覆盖版本 0 至 4、嵌套 Fields 回引及截断回滚。
DataElement 的其他递归子元素，以及
IGPSubtype、IGPControllerMembership 的合法实现边界仍需核对。

#### Indexes 与 Index

GdbCore.dll 10.1.0.3035（SHA-256
`ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`）
的 RTTI 将持久化表 `0x70ad70d8`、`0x70ad6c80` 分别对应到
IndexSet 和 Index。GetClassID `0x709f2600`、`0x709efc90`
返回 `{03859813-4DA5-11D1-8824-0000F877762D}` 和
`{826E2701-4DA6-11D1-8824-0000F877762D}`，与类型库的
Indexes、Index coclass 对应。

Indexes 的 Load `0x709f2b20` 读无符号版本（上限 1）和有符号计数，
按正计数加载 IIndex（IID 常量 `0x70ab9e0c`）。Index 的 Load
`0x709f04d0` 同样接受版本 0、1，接着调用 GPValue::Load，
读取 String、三个单字节字段和 IFields 槽。Save 入口分别为
`0x709f2c30` 和 `0x709f05a0`。构造书签覆盖 DETable 到 Indexes、
Index 的连续读取和 Index 回引先前 Fields 的边界，并覆盖截断回滚。
其他接口实现和实际 MXD 宿主仍待核对。

#### GPSubtype

FeatureDataElements.dll 10.1.0.3035 的 GPSubtype 持久化表
`0x6f663534` 的 GetClassID `0x6f637350` 返回
`{741B5302-2917-4AAB-952A-DF5F0E019EB6}`，与类型库一致。
Load `0x6f637390` 接受无符号版本 0、1，读取 String、long，
随后委派 `0x6f6376e0` 读取有符号行数及逐行两个 String、
Variant::Read(true)（`0x6f6377a1`）。紧随 Variant 的辅助调用
`0x6f638500` 创建内存对象，无流参数。Save `0x6f637420`
对应写入 String、long 和字段行。构造书签覆盖非空子类型和字段行的
紧凑 Variant，实际 MXD 宿主及人工验收仍待确认。

#### 控制器成员

FeatureDataElements.dll 10.1.0.3035 的持久化表
`0x6f663778` 和 `0x6f661aa4` 分别对应 GPTopologyMembership
和 GPGeometricNetworkMembership。GetClassID `0x6f638ac0` 和
`0x6f628bd0` 返回 `{5DA78FF6-546B-4AF0-84B8-50B68484D9D5}`
和 `{7EE891D6-6ACD-4687-9BF4-FCE49FC47157}`。Load
`0x6f638b20` 和 `0x6f629040` 均接受无符号版本 0、1。
拓扑成员读取 String、double、两个 long、short，几何网络成员读取
三个 String 和 long。读取器保留原始标量及浮点位模式。构造书签覆盖
同一 DETable 的两类非空成员和截断回滚。其他实现类及实际宿主仍待核对。

#### DataElement 子对象

DataElement 的正子对象计数经 `0x6e942c94` 调 LoadObject，
请求 IDataElement，并沿用传入的流。读取器已接入该列表中的 DETable，
按同一引用表读取新对象和回引。新对象受书签嵌套上限约束，
回引只消耗对象头。构造书签覆盖内嵌 DETable、同键回引及截断回滚。
其余 IDataElement 实现及真实宿主仍待核对。

#### DataElement 旧兼容 XML

DataElement v2 的第三个 short 为 `0xffff` 时，Load `0x6e942c54`
转入 `0x6e943ac0`。辅助函数先创建内存对象，随后在 `0x6e943b3e`
调用 AfCore ReadString(BSTR*, IStream*)，并在 `0x6e943b92`
把结果传给内存对象的方法。接口 IID
`{01700025-EF62-47E3-BD1E-7A47D0696541}` 对应类型库的 IXmlPropertySet2。Save 侧 `0x6e942d9f` 调
`0x6e943c30`，后者在 `0x6e943cc2` 调 WriteString(BSTR, IStream*)。
因此此分支在子对象计数前额外消耗一个 BSTR。构造书签覆盖非空
UTF-16 XML、随后递归对象和截断回滚。实际宿主仍待确认。

#### DEFeatureClass

FeatureDataElements.dll 10.1.0.3035 的持久化表 `0x6f658858`
对应 DEFeatureClass，构造函数从 `0x6f658eb0` 复制类 GUID
`{00BB7F40-3E51-4864-A66C-7F0C8EE9A842}`。Load 入口
`0x6f64a28e` 转发到 DECoreLib 的 `0x6e949720`。它接受版本
0、1，调用 DETableBase::Load，随后读两个 long、一个 String、
三个 short、IEnvelope 与 ISpatialReference 槽。标准构造函数
在 `0x6f5f31a2` 启用扩展标志，因此尾部还读两个 String。
构造书签覆盖子对象的新对象、同键回引和截断回滚，实际 MXD 宿主仍待验证。

#### IGPValue 槽中的 DEFeatureClass

同摘要 FeatureDataElements.dll 的 DEFeatureClass 主表
`0x6f6587cc` 指向 QI `0x6f5f32e0`，在 `0x6f5f34a9`
比较 IGPValue IID，并在 `0x6f5f34c7` 返回对象 `+0x10`。
构造器 `0x6f5f3100` 安装上述同一持久化表。
共享 IGPValue 槽复用原有 DEFeatureClass 对象体及引用表，
保留 DataElement 内已有的 GPValue 版本和 short。
合成回归验证了完整对象体、后继同键回引及边界。
真实 MdVariable 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### DEFeatureDataset

FeatureDataElements.dll 10.1.0.3035 的 DEFeatureDataset 持久化表
`0x6f659284` 将 Load 经 `0x6f64a462` 转发到 DECoreLib
`0x6e94b280`。类型库标明类 GUID
`{6AC619FE-191F-432D-B1A3-28CE85A591AF}`。该入口读取无符号版本
（上限 1），然后调用 DEGeoDataset::Load `0x6e94b860`。后者读取
自身版本（上限 1），调用 DEDataset::Load，再加载 IEnvelope
和 ISpatialReference。结构化书签覆盖两个版本字段、空范围与空间
参考槽、后续字段定位及截断回滚。实际 MXD 宿主仍待验证。

#### DETopology

FeatureDataElements.dll 10.1.0.3035 的 DETopology 持久化表
`0x6f65f1dc` 对应类型库类 `{ACC4637D-D5E0-47D5-ABCD-9F25AB326E6F}`。
Load `0x6f61f6f0` 接受无符号版本 0 至 2，调用 DEGeoDataset::Load
后读两个 double、一个 long 和 IStringArray。v2 从 `0x6f61f7d2`
再读有符号规则计数，按正值在 `0x6f61f803` 加载
IID `{A53B59A5-2EFC-41C4-9769-C0FAA13E62E9}` 对象。
构造书签验证作为 IDataElement 子对象的字段边界及截断回滚。
实际 MXD 宿主仍待核对。

#### TopologyRule

esriGeoDatabase 10.1 类型库确认 DETopology 请求 ITopologyRule。
GdbTopo.dll 10.1.0.3035（SHA-256
`cbaa77c4de34be8d8ff4f95cfc833709d2ac0db54c68075aa917a717c8de1c42`）
的 TopologyRule 持久化表 `0x7129cff8` 中 GetClassID `0x71284160`
返回 `{8AD43889-F2A4-43B2-83DC-6D1D38DDBCC8}`。Load
`0x712841c0` 接受无符号版本 0、1，调用 GdbCoreLib Rule::Load
`0x70d36110` 后读取两个 String、四个 long、五个 short 和一个 long。
Rule::Load 接受版本 0、1，读一个 String 和两个 long。
构造书签覆盖非空规则列表、新对象、同键回引及截断回滚。
其他可能的接口实现和实际 MXD 宿主仍待核对。

#### DEGeometricNetwork

FeatureDataElements.dll 10.1.0.3035 的持久化表 `0x6f65acb8`
由构造函数在 `0x6f5f8415` 写入，RTTI 对应 DEGeometricNetwork，
类型库类 GUID 为 `{FE68BA8C-935D-4F6F-80D5-7957F8DBEFDF}`。
Load `0x6f5f9c10` 接受无符号版本 0 至 6，先调用
DEGeoDataset::Load。下表为累积版本门。

| 版本 | 新增字段，按流顺序 |
| --- | --- |
| 2 | long、String、IStringArray 槽（LoadObject `0x6f5f9cb9`）。 |
| 3 | 三组有符号计数和对象列表。按顺序请求 IConnectivityRule（`0x6f5f9d13`）、INetWeight（`0x6f5f9d7c`）、INetWeightAssociation（`0x6f5f9de0`）。每组非正计数跳过循环。 |
| 4 | short、两个 double。 |
| 5 | 两个 long。 |
| 6 | short。 |

三个列表的 IID 分别为 `{F366A3FA-5362-11D2-AB1B-000000000000}`、
`{027E7415-981B-11D1-B264-0000F878229E}`、
`{19BDC490-6201-11D1-B255-0000F878229E}`，已与安装介质
esriGeoDatabase.olb 的本地接口定义对位。主体已接入，构造书签覆盖版本 2 至 6 的字段门及截断回滚。尚需核对各列表的具体持久化
对象体，并接入解析。实际 MXD 宿主尚未验证。

#### NetWeight 与 NetWeightAssociation

GdbNetwork.dll 10.1.0.3035 安装介质 SHA-256 为
`36b1fcd7ea5951aea6c53e03855993a2fcbb2b78c3e8b068642a890c44a0995c`。
RTTI 持久化表 `0x7118ca94`、`0x7118cc74` 的 GetClassID
分别返回 `{3EBBE031-557D-11D1-B254-0000F878229E}` 和
`{19BDC491-6201-11D1-B255-0000F878229E}`。
Load `0x70f9d230` 和 `0x70f9dee0` 均接受无符号版本 0、1，
读取 long 后以 AfCore ReadString 取 BSTR。NetWeight 的 BSTR 后
是两个 long，NetWeightAssociation 则再读一个 BSTR。构造书签
覆盖两个非空列表及其后的版本字段和截断回滚。连接规则列表及实档待查。

#### 网络连接规则

GdbNetwork.dll 10.1.0.3035 的持久化表 `0x7119dcd0`、
`0x711a1760` 对应 EdgeConnectivityRule、JunctionConnectivityRule。
类型库 CLSID 分别为 `{F290D9E0-58E5-11D2-AB26-000000000000}`、
`{F290D9E1-58E5-11D2-AB26-000000000000}`。Load
`0x710d6330`、`0x71144aa0` 均接受版本 0、1，先读 String。
边规则随后读八个 long 和有符号计数，逐项在 `0x710d647f`、
`0x710d6491` 读两个 long。两段原生数组相隔 256 字节，
解析器将正计数限制为 64。交汇点规则读十个 long 和一个 short。
构造书签覆盖两类规则及后续权重列表、版本尾段和截断回滚。
实际 MXD 宿主仍待验证。

#### DERelationshipClass

FeatureDataElements.dll 10.1.0.3035 的 RTTI 对应持久化表
`0x6f65da14`，构造函数在 `0x6f617bdd` 写入该表。类型库的
DERelationshipClass CLSID 为 `{D41F5487-6B16-42FD-AB61-63A55B519B71}`。
Load `0x6f619e90` 接受无符号版本 0 至 6。v0–4 在 `0x6f619ee6`
调用 DEDataset::Load，v5–6 则在 `0x6f619ef8` 调用 DETableBase::Load。

v2 起，依次读取两个 IStringArray 槽、两个 long、两个 String、
两个 long、三个 short，以及两组关系键列表。第二个 short 存到
持久化接口 `+0x13a`，参与下方的旧版字段门。两组列表都调用
`0x6f61ba10`，该函数读有符号计数，逐项请求
`{7C2C531E-4882-40F5-BACE-323EF546D33C}`（IGPRelationshipClassKey）。
v3 起，再读一个有符号计数和 IRelationshipRule 槽列表，IID 为
`{EB3B2F82-7E5C-11D2-AAB5-00C04FA37B82}`。

随后，v0–3 在接口 `+0x13a` 的 short 非零时加载 IFields，
v4 无条件加载 IFields，v5–6 的 Fields 由 DETableBase 读取。
v6 在 `0x6f61a14c` 最后追加一个 short。实际 MXD 宿主仍待验证。

构造函数 `0x6f617cca` 将完整对象 `+0x156`（持久化接口
`+0x13a`）初始化为零，因此 v0–1 不消耗尾部 IFields 槽。
在 `0x6f617c3c` 设置完整对象 `+0xc0` 的扩展字段开关，
v5–6 走 DETableBase 的完整路径。主体已接入，构造书签验证
v0–4、旧版字段槽回引和截断回滚。
专项构造测试另覆盖 v5–6 的 DETableBase 切换、Indexes 对象、
跳过旧版 IFields 槽、v6 尾字段及每处截断。

#### GPRelationshipClassKey

FeatureDataElements.dll 10.1.0.3035 的 GPRelationshipClassKey
持久化表 `0x6f6623fc` 中 GetClassID `0x6f62fb00` 返回
`{5DCA4E1F-81A4-41C3-B160-818D22FC50B0}`，与类型库一致。
Load `0x6f62fb40` 接受无符号版本 0、1，再读一个 long 和两个
AfCore String。Save 入口为 `0x6f62fbc0`。构造书签覆盖两组非空
关系键列表及跨列表同键回引、后续字段边界和截断回滚。
其他接口实现及实际 MXD 宿主仍待核对。

#### RelationshipRule

GdbCore.dll 10.1.0.3035 的 RelationshipRule 持久化表
`0x70adc420` 中 GetClassID `0x70a45270` 返回
`{F84C6C1E-47FF-11D2-9933-0000F80372B4}`。Load `0x70a452d0`
接受无符号版本 0、1，直接读取一个 AfCore String 和十个 long，
Save 入口为 `0x70a45400`。构造书签覆盖非空列表、回引及截断回滚，
并验证随后 IFields 槽的读取边界。其他实现及实际 MXD 宿主仍待核对。

#### DECatalogDataset

FeatureDataElements.dll 10.1.0.3035 的持久化表 `0x6f658404`
对应 RTTI DECatalogDataset。GetClassID `0x6f5f1a90` 返回
`{74549FCD-9FEA-480F-A974-AE003684564D}`。Load `0x6f5f2020`
在 `0x6f5f2052` 按有符号短整数比较版本，`0x6f67e878` 的
上限为 1。随后调用 DEGeoDataset::Load，最后读两个 long。
构造测试覆盖版本 1、负版本、尾部标量、回引和截断。
实际 MXD 宿主仍待验证。

#### DEServerConnection

FeatureDataElements.dll 10.1.0.3035 的构造函数在 `0x6f61c284`
写入 RTTI 对应的持久化表 `0x6f65e830`。类型库 CLSID 为
`{887D4940-9343-42A3-8C8F-5C41D4DCFAFD}`。Load `0x6f61c7d0`
接受无符号版本 0、1，经导入槽 `0x6f657584` 调 DataElement::Load，
随后在 `0x6f61c827`、`0x6f61c831` 读取两个 AfCore String。
构造测试覆盖基类、双字符串、对象边界和逐字节截断。
实际 MXD 宿主仍待验证。

#### DEWorkspace

FeatureDataElements.dll 10.1.0.3035 的 DEWorkspace 持久化表
`0x6f65f778` 对应类型库 CLSID `{2127AF36-CAE1-427E-B1A8-BF0F1AD19F6E}`。
Load `0x6f621300` 接受无符号版本 0 至 5，先调用 DataElement::Load。
v3 起在 `0x6f621378` 读工厂 BSTR，再在成功的工厂解析路径读取两个
AfCore String。其后所有版本读取 IPropertySet 和有符号 IDomain 计数，
正计数在 `0x6f62146c` 请求 IID `{DF18FE0A-84BA-11D2-AB61-000000000000}`。
v1 另读一个四字节值，v4 起读三个 long，v5 再读 String。
解析器保留工厂标识字符串，沿用现有属性集与域读取器。
构造测试覆盖全部版本、非正域计数和截断。实际 MXD 宿主仍待验证。

#### IGPValue 槽中的 DEWorkspace

同摘要 FeatureDataElements.dll 的 DEWorkspace 主表
`0x6f65f6ec` 指向 QI `0x6f620830`。在 `0x6f62091f`
比较 IGPValue IID，匹配后在 `0x6f62093d` 返回对象
`+0x10`。构造器 `0x6f6205c5` 安装该对象的
IPersistStream 表 `0x6f65f778`，因此 IGPValue 槽复用
原有 DEWorkspace 体与引用表。合成回归对照 v0–v5
从 IDataElement 和 IGPValue 两条分派读出的结果及终点，
并覆盖同键回引。实际 MdVariable 宿主与 ArcMap/QGIS 人工验收
仍待验证。

#### DERasterCatalog

FeatureDataElements.dll 10.1.0.3035 的构造函数在 `0x6f61492a`
写入持久化表 `0x6f65ccc0`，在 `0x6f6149a2` 复制 CLSID
`{80207192-7CE8-4D06-9542-763E78518FFB}`，并在 `0x6f6149e0`
启用扩展字段。Load `0x6f615610` 读取无符号版本 0、1，
经导入槽 `0x6f65735c` 调 DEFeatureClassBase::Load 后返回。
解析沿用 DEFeatureClassBase 读取逻辑并保留独立的目录版本字段。
构造书签覆盖两类对象、同键回引和截断。实际 MXD 宿主仍待验证。

#### DERasterDataset

FeatureDataElements.dll 10.1.0.3035 的持久化表 `0x6f65d634`
对应类型库 CLSID `{8295BB68-F200-4CA6-803F-979952D732BD}`。
Load `0x6f616870` 接受无符号版本 0–2，调用 DEGeoDataset::Load，
再读取三个 AfCore String、long 和 short。v2 在 `0x6f61694e`
经 LoadObject 请求 `{30B9828A-85A6-4228-A7A4-7AFB8A9842CC}`，
类型库对应 IRasterStorageDef。构造测试覆盖所有版本、空存储槽和
截断。实际 MXD 宿主仍待核对。

#### RasterStorageDef

RasterCatalog.dll 10.1.0.3035 的安装介质 SHA-256 为
`0b6ac9b5e0c3e8efb715d68c5a55de89275def9ec7f666ffae91f0ff7972c585`。
持久化表 `0x7be40ae4` 的 GetClassID `0x7be37950`
返回 `{82ABC602-67F9-4042-BEE1-645B0139FD70}`。
Load `0x7be397e0` 接受版本 0–4，先读六个 long。v2 起读
一字节标志，非零时读两个 double，之后读取 IPoint 槽
（IID `{1B077915-38C5-11D0-92D2-00805F7C28B0}`），
v3 起读 short，v4 再读 String。解析保留坐标位模式和点对象槽。
构造测试覆盖 v4、非空 Point、后续字段边界、存储定义回引和逐字节截断。

#### DERasterBand

FeatureDataElements.dll 10.1.0.3035 的持久化表 `0x6f65c898`
对应 CLSID `{37C63B33-C7D6-4311-91D5-9E98A2A0E39A}`。
Load `0x6f613350` 接受版本 0–3，先加载 DETableBase。
构造函数在 `0x6f6121f4` 调基类构造函数，后者在
`0x6e94cbc8` 清零扩展标志，DERasterBand 构造路径保留该值。
因此基类在前导 short 和 String 后直接读 IFields、IIndexes。
其后读取 short、两个 double、两个 long，v3 再读一个 long。
v0–1 保留 `0x6f61348d` 读取的 24 字节，v2–3 读取紧凑 Variant。
末尾为两个 long、IEnvelope 和 ISpatialReference。构造测试覆盖各版本
分支及截断。实际 MXD 宿主仍待验证。

#### DEServerObjectBase

FeatureDataElements.dll 10.1.0.3035 的 RTTI 持久化表和
esriGeoDatabase.olb 类型库对应如下。

| 类 | 持久化表 | CLSID |
| --- | --- | --- |
| DEGeoDataServer | `0x6f65a86c` | `{D6E941E4-9EF4-438D-AE31-2FB082A2814D}` |
| DEMapServer | `0x6f65c14c` | `{69D74387-7684-458E-84A3-BD9E013669C0}` |
| DEGlobeServer | `0x6f65b1b4` | `{9ADF8E53-B3FC-4348-B0C1-27BF1A5F5F39}` |
| DEGPServer | `0x6f65b4a0` | `{A8177ADA-390D-420C-A433-EE67DD2E8638}` |

四表的 Load 槽均经 `0x6f64a492` 转发 DECoreLib
DEServerObjectBase::Load `0x6e94c430`。该函数接受无符号版本
0、1，调用 DataElement::Load，再读两个 AfCore String。
布局与 DEServerConnection 相同，解析复用该路径，类标识由对象头保留。
构造测试验证五类对象体和截断，实际 MXD 宿主仍待核对。

RasterDB.dll 10.1.0.3035（SHA-256
`97207d5cc5307bfe126e030792b5e92c085668953a736a6875d35e72d7e86400`）
的以下三个类也实现 IDataElement，CLSID 由同版 DataSourcesRaster
互操作元数据核对，虚表由 PE RTTI 对位。

| 类 | 持久化表 | CLSID |
| --- | --- | --- |
| DEImageServer | `0x7c125994` | `2DA8815F-1C55-4791-BA69-7856AF60F995` |
| DEWCSCoverage | `0x7c126c04` | `54E1883E-3F44-4FC7-B588-A299B68CA9D4` |
| DEWMSMap | `0x7c126f14` | `0957B24F-209D-4372-B29B-61A708249CA7` |

三表 Load/Save 共用 `0x7c10d472 / 0x7c10d478`，
分别直接跳到 DEServerObjectBase::Load/Save 导入槽。
Rust 复用已有的服务数据元素读取器。构造测试覆盖三类的
两个非空字符串、对象终点和逐字节截断。真实 MXD 宿主和
ArcMap/QGIS 人工验收仍待核对。

#### 文件数据元素

FileDataElements.dll 10.1.0.3035 的 SHA-256 为
`5c4703596f243daf7025cc1d0e435cf6522dbcb4a02b77529d0694aef4ef5f3c`。
RTTI 与 esriDataSourcesFile 类型库对位如下。

| 类 | 持久化表 | CLSID |
| --- | --- | --- |
| DEFile | `0x6f9da29c` | `{175CF2C5-12BF-413A-8FDF-3DA30CC09BEE}` |
| DEFolder | `0x6f9da5fc` | `{273CCEBC-1AA2-4429-BBD5-4CB7C6E20465}` |
| DEMapDocument | `0x6f9db2b8` | `{C0BED5D9-13E2-469B-A7D8-22704B0C8630}` |
| DEDiskConnection | `0x6f9d9f80` | `{8E5E855A-7D60-4CE1-AFD0-45929C9F492C}` |

四类共用 Load `0x6f9c3b90`，接受无符号版本 0、1，
随后经 `0x6f9d7454` 调 DataElement::Load，基类之后无新增流字段。
构造测试覆盖四类对象、结束位置及逐字节截断。实际 MXD 宿主仍待验证。

#### IGPValue 槽中的 DEFile

同摘要 FileDataElements.dll 的 DEFile 主表 `0x6f9da210`
以 `0x6f9bc040` 为 QueryInterface。该函数在 `0x6f9bc0dd`
比较 IGPValue IID，匹配后在 `0x6f9bc0fb` 返回完整对象
`+0x10`。构造器在 `0x6f9bbed7` 安装同一对象的
IPersistStream 表 `0x6f9da29c`，所以可复用上节
版本 short 加 DataElement 的对象体，无额外的 GPValue 前缀。
共享 IGPValue 分派已接入新对象和回引。合成回归比较两种入口
得到的数据元素和后继边界。实档 MdVariable 候选的完整宿主和
ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DEFolder

同摘要 FileDataElements.dll 的 DEFolder 主表 `0x6f9da570`
指向 QI `0x6f9bcb60`。在 `0x6f9bcc2f` 匹配 IGPValue，
在 `0x6f9bcc4d` 返回对象 `+0x10`。构造器
`0x6f9bc9f1` 安装持久化表 `0x6f9da5fc`，Load 与
DEFile 共用 `0x6f9c3b90`。共享 IGPValue 槽据此复用
文件系统对象体。合成回归核对 IDataElement 与 IGPValue 入口
的对象内容、同键回引和后继边界。真实 MdVariable 宿主及
ArcMap/QGIS 人工验收尚待验证。

#### DEPrjFile

FileDataElements.dll 10.1.0.3035 的 DEPrjFile 持久化表
`0x6f9db56c` 对应类型库 CLSID `{7E704BB0-CFBE-11D5-933D-0080C71A3226}`。
Load `0x6f9c17c0` 接受无符号版本 0、1，读 DataElement 后
在 `0x6f9c181d` 加载 IID `{4434D680-F4DA-11D1-BCA6-0000F875BCCE}`
的 ISpatialReference。解析复用空间参考读取器，构造测试覆盖空槽和
后续字节边界。非空实档和 ArcMap/QGIS 人工验收仍待验证。

#### DETextFile

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9dc14c`
对应 CLSID `{E98D0766-C13E-45CA-BA78-1DEF8B60CAB2}`。
Load `0x6f9c4890` 接受无符号版本 0–2，v1 调 DataElement::Load，
v0 和 v2 调 DETableBase::Load，各版本均在基类后结束。
构造函数在 `0x6f9c42c5` 调 DETableBase 构造函数，
保留基类默认的零扩展标志，和 DERasterBand 共用简短表布局。
构造测试覆盖三个版本、基类选择、结束位置和逐字节截断。
实际 MXD 宿主仍待核对。

#### DELayer 与 GPLayer

FileDataElements.dll 10.1.0.3035 的 DELayer（CLSID
`BDD71708-3463-4787-A491-B9363B937DBE`）持久化表为
`0x6f9dafac`。Load `0x6f9bf970` 检查无符号版本上限 1，
调用 DataElement::Load 后，以 `0x6f9db0a4` 的
`EA30B18D-2D75-4593-BF44-B3620F41D8DB` 请求 IGPLayer，
接口名称由 esriDataSourcesFile 类型库核对。

esriGeoprocessing 类型库将 `6A47591E-AA16-443E-B50D-D8926659A4E1`
标为 GPLayer。GpObjects.dll 10.1.0.3035 的持久化表
`0x747b164c` 的 Load 跳板 `0x7478b37e` 转入 GeoprocessingLib.dll
10.1.0.3035 的 GPLayerBase::Load `0x71d72200`。该函数读取
无符号版本（上限 2）、GPValue、AfCore String、IEnvelope 和
IDataElement。版本 0、1 还读取并释放 ILayer。三个接口 IID
分别来自 `0x71e349b4`、`0x71e34a04`、`0x71e34c64`，均经 10.1
类型库核对。旧版 ILayer 复用已有的完整图层体读取器。

构造测试覆盖 GPLayerBase 三个版本、逐字节截断、超限版本和
结束位置。真实 MXD 宿主和旧版非空 ILayer 仍待验证。


#### IGPValue 槽中的 DELayer

同摘要 FileDataElements.dll 的 DELayer 主表 `0x6f9daf20`
指向 QI `0x6f9bf450`。该函数在 `0x6f9bf553`
匹配 IGPValue，在 `0x6f9bf571` 返回对象 `+0x10`；
构造器 `0x6f9bf297` 安装同一对象的持久化表
`0x6f9dafac`。共享 IGPValue 槽复用已确认的 DELayer
对象体，合成回归对比两种入口的 GPValue 基类和内嵌 GPLayer，
覆盖 GPLayer v0–v2 的后继边界和 DELayer 同键回引。
真实 MdVariable 宿主与 ArcMap/QGIS 人工验收仍待验证。

#### GPCompositeLayer

esriGeoprocessing 类型库将 `22994B51-C6BA-41FF-ABE6-549615441E3F`
标为 GPCompositeLayer。GpObjects.dll 10.1.0.3035 的持久化表
`0x747ab418` 指向 Load `0x746ecce0`，读取无符号版本（上限 1）
后经跳板 `0x7478afe8` 调入 GeoprocessingLib.dll 10.1.0.3035
的 GPCompositeLayerBase::Load `0x71d0c040`。基类另读无符号
版本（上限 1），调用 GPLayerBase::Load，随后读取有符号
32 位数量。正数逐项以 `0x71e39b80` 的 IGPLayer IID 调用
LoadObject，非正数跳过循环。空项仍占流内位置。
构造测试覆盖成员循环、空项、回引、逐字节截断和结束位置。
真实 MXD 宿主仍待验证。

#### GPMosaicLayer

10.1 Desktop 互操作元数据将 GPMosaicLayer 登记为
`BF2DB6EA-4517-44CB-A7C4-ADF9F63D4E35`，实现 IGPValue 和
IGPLayer。GpObjects.dll 10.1.0.3035（SHA-256
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896`）
中可见该 CLSID 于 `0x747ace38`。用 PE RTTI 和 objdump 核对
完整对象 +0x1c 的表 `0x747b1f34`，Load/Save 与
GPCompositeLayer 共用 `0x746ecce0 / 0x746ecd40`。两者分别
在 `0x746eccfe / 0x746ecd5f` 读写 short，再经导入跳板
`0x7478afe8 / 0x7478afee` 调用 GPCompositeLayerBase 的
Load/Save，后续没有流字段。

Rust 在编码值和 IGPLayer 槽复用同一组合层对象体读取器。
构造测试验证计数、共享键回引、精确终点、非法版本和逐字节截断。
真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

#### GPCadastralFabricLayer

10.1 Desktop 互操作元数据将 CLSID
`6F5D8DFB-A04B-4741-8823-90EF1C56FDF1` 定名为
GPCadastralFabricLayer，并列出 IGPValue、IGPLayer、IPersistStream。
同摘要 GpObjects.dll 10.1.0.3035 的 RTTI `0x747ff0c8`
关联持久化表 `0x747aa118`，共用 Load `0x746ecce0`。
独立 Save `0x74697890` 在 `0x746978af` 写 short，
再在 `0x746978d0` 经 `0x7478afee` 调用
GPCompositeLayerBase::Save，随后结束流写入。

Rust 在编码值和 IGPLayer 槽复用组合层读取器并保留类身份。
构造测试覆盖成员回引、超限版本、截断和对象终点。
真实 MXD 宿主与 ArcMap/QGIS 人工验收仍待验证。

#### GPGroupLayer

ArcMap 10.1 Desktop 互操作元数据将
`10957268-803E-4CB4-BD9C-C2B660B98BDF` 定名为 GPGroupLayer，
并列出 IGPValue、IGPLayer、IPersistStream。用同摘要
GpObjects.dll 10.1.0.3035 的 PE RTTI `0x748006ac` 定位
持久化表 `0x747b0e58`。Load 共用 `0x746ecce0`。
Save `0x746e6bb0` 在 `0x746e6bcf` 写 short，再经
`0x746e6bf0` 调用 GPCompositeLayerBase::Save，之后无附加流字段。

Rust 在编码值和 IGPLayer 槽复用组合层读取器，保留 GPGroupLayer
类身份。构造测试覆盖成员回引、超限版本、截断和对象终点。
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### GPRasterCatalogLayer

10.1 Desktop 互操作元数据将 CLSID
`608F0FF1-DFEC-4881-A651-2BC5CE5ACD73` 绑定到 GPRasterCatalogLayer，
列出 IGPLayer、IGPValue 和 IPersistStream。用同摘要的
GpObjects.dll 10.1.0.3035 的 PE RTTI 和 objdump 核对，
+0x1c 持久化表 `0x747b42cc` 的 Load/Save 经
`0x7478b186 / 0x7478b18c` 进入 GPFeatureLayerBase。
GeoprocessingLib.dll 10.1.0.3035 的 SHA-256 为
`8626273d18ff3f166f26e6aba61a4dfcdc9ad633206b9004ba05437f3352b3d6`，
相应导出为 `0x71d2cfa0 / 0x71d2d080`。

Load 读无符号 short（上限 2），在 `0x71d2cfe2` 读 GPLayerBase，
接着读 AfCore String 和 IFIDSet（`0x71d2cfef / 0x71d2d016`）。
v2 增读 IDataElement 和 IGPFieldInfo（`0x71d2d03b / 0x71d2d059`）。
最后一个 IID `B4893C59-ECE5-4B2D-AB4A-540ABC813789`
由 esriGeoprocessing 类型库 TypeInfo 63 定名。Save 按相同顺序
写出基类、字符串和三个对象槽。

Rust 共用 GPLayerBase、FIDSet、IDataElement 和 GPFieldInfo
读取器。构造测试覆盖 v0–v2、非空 GPFieldInfo、逐字节截断和对象终点。
真实 MXD 宿主、其他非空接口实现及 ArcMap/QGIS 人工验收仍待验证。

#### GPFeatureLayer

同版 Desktop 互操作元数据将
`0E3D6DF3-8D43-4A0E-8290-8AB86297AB17` 定名为 GPFeatureLayer，
并列出 IGPValue、IGPLayer、IPersistStream。对同摘要 GpObjects.dll
的 PE RTTI 和虚表复核，`0x747ffc00` 的 GPFeatureLayer 类型描述
对应 +0x1c 持久化表 `0x747ae114`。该表与
GPRasterCatalogLayer 一样，Load/Save 指向
`0x7478b186 / 0x7478b18c`，直接转入 GPFeatureLayerBase，
无派生层的附加字节。Rust 共用该基类的读取器，构造测试检查
两类各自的分派、v0–v2、非空 GPFieldInfo、终点与截断。
真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

#### GPTinLayer

10.1 Desktop 互操作元数据将
`1FF73FB6-1D74-4722-A785-DFA1F8327AB5` 定名为 GPTinLayer，
并列出 IGPValue、IGPLayer、IPersistStream。同摘要 GpObjects.dll
10.1.0.3035 的 PE RTTI `0x748018e8` 关联持久化表
`0x747b72ac`，Load/Save 为 `0x747138c0 / 0x74713920`。
objdump 确认 Load 在 `0x747138de` 读 short，
`0x747138fa` 按无符号比较拒绝大于 1 的版本，
随后在 `0x74713901` 调用 GPLayerBase::Load。Save 在
`0x7471393f` 写 short，再在 `0x74713960` 调用
GPLayerBase::Save。派生层没有后继流字段。

Rust 在编码值和 IGPLayer 槽复用 GPLayerBase 读取器。
构造测试覆盖派生层 v0/v1、超限版本、截断和对象终点。
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### GPTerrainLayer

ArcMap 10.1 Desktop 互操作元数据将
`ADEFCF2A-9695-4422-82FC-906F44FC49F6` 定名为 GPTerrainLayer，
并列出 IGPValue、IGPLayer、IPersistStream。用同摘要的
GpObjects.dll 10.1.0.3035 PE RTTI `0x74801830` 和 objdump
核对持久化表 `0x747b6f3c`。Load 与 GPTinLayer 共用
`0x747138c0`。独立 Save `0x747123a0` 在 `0x747123bf`
写派生层 short，再在 `0x747123e0` 调 GPLayerBase::Save，
随后结束流写入。

Rust 在编码值和 IGPLayer 槽复用 GPTinLayer 的对象体读取逻辑，
按 CLSID 保留类别。构造测试覆盖两个入口、v0/v1、超限版本、
逐字节截断及对象终点。真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### GPTopologyLayer 与 GPNetworkDatasetLayer

ArcMap 10.1 Desktop 互操作元数据确认下列 CLSID 均公开
IGPLayer、IGPValue 和 IPersistStream。用同摘要的
GpObjects.dll 10.1.0.3035 的 PE RTTI、持久化表和 objdump
核对两个类的读写路径。

| 类 | CLSID | 持久化表 | Save |
| --- | --- | --- | --- |
| GPTopologyLayer | `C17D7148-66E8-498D-855B-6C5D352EF69A` | `0x747b7568` | `0x74714970` |
| GPNetworkDatasetLayer | `C9C873DC-BA4E-47DB-AE78-75ADB28FA99E` | `0x747b277c` | `0x746f1dc0` |

两类与 GPTinLayer 共用 Load `0x747138c0`，先读上限 1 的
无符号 short，再调用 GPLayerBase::Load。两个 Save 分别在
`0x7471498f / 0x746f1ddf` 写 short，随后在
`0x747149b0 / 0x746f1e00` 调 GPLayerBase::Save，无其他流字段。

Rust 在编码值和 IGPLayer 槽支持两个类，并按 CLSID 保留类别。
构造测试覆盖双槽、v0/v1、超限版本、截断和对象终点。
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### GPLasDatasetLayer

ArcMap 10.1 Desktop 互操作元数据将
`F83945EE-CB37-4AC7-98EC-F25446A90A5D` 定名为 GPLasDatasetLayer，
并列出 IGPValue、IGPLayer 和 IPersistStream。用同摘要的
GpObjects.dll 10.1.0.3035 PE RTTI 和 objdump 核对，
持久化表 `0x747b1394` 的 Load/Save 为
`0x746e8900 / 0x746e8960`。

Load 在 `0x746e891e` 读 short，`0x746e892e..0x746e8932`
只允许 1，再在 `0x746e8939` 调 GPLayerBase::Load。
Save 在 `0x746e8984` 使用 `0x747a5730` 的版本表
`[-1, -1, -1, -1, -1, 1]`。结果为 -1 时该 Save 本体直接
返回成功，具体宿主是否省略对象头需另查。可写版本在
`0x746e89a9` 写 short 后调用 GPLayerBase::Save。

Rust 在编码值和 IGPLayer 槽复用 GPLayerBase，按原生 Load
拒绝 0 和超限版本。构造测试覆盖两个槽、截断和对象终点。
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### GPRasterLayer

ArcMap 10.1 Desktop 互操作元数据将
`89312279-B7E6-4787-BE93-9B25CD94D768` 定名为 GPRasterLayer，
并列出 IGPValue、IGPLayer 和 IPersistStream。同摘要 GpObjects.dll
10.1.0.3035 的 PE RTTI `0x7480112c` 对应持久化表
`0x747b4a7c`，Load/Save 分别为 `0x746fd810 / 0x746fd8b0`。

Load 检查无符号版本上限 1，随后在 `0x746fd852` 读 GPLayerBase，
在 `0x746fd860` 读 AfCore String，在 `0x746fd87b` 读
IID `FCB01CB3-9F0B-11D0-BEC7-00805F7C4268` 的 IField 槽。
Save 在 `0x746fd8f1 / 0x746fd8ff / 0x746fd90f` 各按同序写出。

Rust 在 IGPValue 和 IGPLayer 槽复用基类与 Field 读取器。
构造测试覆盖 v0/v1、IField 回引、截断和对象终点。
字符串业务含义、真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待确认。

#### GPTableView

ArcMap 10.1 Desktop 互操作元数据将
`CF0816ED-A6A0-4AC1-B8F1-192B3291A853` 定名为 GPTableView，
列出 IGPValue 和 IPersistStream。GpObjects.dll 10.1.0.3035
的 RTTI `0x748017d0` 关联表 `0x747b6cbc`，Load/Save
经跳板 `0x7478b54c / 0x7478b552` 进入同版
GeoprocessingLib.dll 的 GPTableViewBase 导出
`0x71de3540 / 0x71de3650`。两模块摘要见上文。

Load 在 `0x71de3575` 检查无符号 short 上限 2，随后读
GPValue、AfCore String、IDETable、AfCore String、IFIDSet。
读点依次为 `0x71de3582 / 0x71de3590 / 0x71de35b7 /
0x71de35c8 / 0x71de35e3`。v2 增读 IDETable 和 IGPFieldInfo
（`0x71de3608 / 0x71de3626`）。Save 写 v2，字段顺序相同。

两处表槽均传入 `0x71e44a0c` 的 IDETable IID
（`D7FCBB04-8E59-4FFB-9EE5-EC670AA892E0`）。
Rust 复用 DEMosaicDataset 的 IDETable 类分派、FIDSet 和 GPFieldInfo
读取器。构造测试覆盖 v0–v2 的非空 DETextFile、v2 尾槽回引到首槽、
非空 GPFieldInfo、对象终点和逐字节截断。其余 IDETable 实现、
真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待核对。

#### GPRecordSet 与内嵌 RecordSet

ArcMap 10.1 Desktop 互操作元数据将
`38DB67C2-EBC1-461A-8729-011BB7DBAF0C` 定名为 GPRecordSet。
同摘要 GpObjects.dll 10.1.0.3035 的 RTTI `0x748011ec`
对应持久化表 `0x747b4ed8`，Load/Save 为
`0x747010b0 / 0x747011b0`。objdump 复核 Load 检查无符号
short 上限 2，接着读取 GPValue（`0x74701100`）及 IID
`4510A65B-ACD1-4046-B8B0-10F9D0DA673F` 的对象槽
（`0x7470111e`）。v2 增读 AfCore String 和 short
（`0x74701150 / 0x74701162`），各版本最后都读 AfCore String
（`0x74701191`）。Save 写版本 2，并按相同顺序写出这些字段。

GdbCore.dll 10.1.0.3035（SHA-256
`ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`）
含该 IID 常量 `0x70ac9c80`，以及 RecordSet 的 RTTI
`0x70b36010`。+0x20 持久化表 `0x70ad87c4` 的
GetClassID `0x70a03210` 写
`B517E8C7-6EC0-46E0-80BB-D61ED691C5CE`。Load
`0x70a08dd0` 读版本 short（有符号上限 1），随后在
`0x70a08e22` 读取 IFields，在 `0x70a08e56` 读取有符号
LONG 行数。正计数循环在 `0x70a08ef6` 创建行对象，
经 `0x70a08f1f` 查询持久化接口，在 `0x70a08f2e`
将当前流直接传给该接口的 Load。这里由代码构造行对象并读取
其内联体，未从外层流为每行读取类标识与对象键。

同摘要 GdbCore 的行工厂 `0x70a15920` 在 `0x70a1594b`
以 CLSID `6C2DE02A-1B28-4680-B65F-5F2F58BF1FFA`
调用 AfCreateInstance。该 CLSID 与 Record 的 GetClassID
`0x70a03280` 写出的值一致。Record 的 RTTI `0x70b35f94`
关联 +0x14 持久化表 `0x70ad889c`，Load/Save 为
`0x70a11ce0 / 0x70a11ec0`。行循环的 `0x70a16a70`
查询 IPersistStream，再调用这个表的 Load 槽。

Record::Load 在 `0x70a11d19` 检查有符号版本上限 1，
`0x70a11d3c` 读取有符号 LONG 值数，正计数逐项在
`0x70a11d8d` 调用 AfCore Variant::Read，布尔参数为 false。
`0x70a11da2` 检查读出的 VARTYPE 是否为 0x2011
（VT_ARRAY | VT_UI1），命中时走对象创建和字节数组转换分支。
该分支由 `0x70a15ff0` 在 `0x70a1601b` 创建
CLSID `BC929960-E736-11D0-9A93-080009EC734B`，并于
`0x70a16048` 查询 IID `68F0AB65-E2B7-40D8-AA3B-3B7764607DD3`。
10.1 esriSystem 类型库分别定名为 MemoryBlobStream 和
IMemoryBlobStreamVariant。接口 +0x10 是 ImportFromVariant，
与 `0x70a11de2` 的调用对位。对应 Save 的对象转换路径仍待完整核对。

RecordSet 的行循环结束后，`0x70a08faf` 只从已加载的
IFields 获取字段数，`0x70a08fba` 把字段和行容器交给
`0x70a0f640`。该调用点没有流参数，随后释放本地接口并返回。
正计数循环及零行路径汇合后没有额外的流读取点。
真实 MXD 宿主仍待核对，未在 ArcMap 或 QGIS 中人工验收。

Rust 接入 GPRecordSet v0–v2 及带键 RecordSet 对象槽，复用
IFields 和 Variant::Read(false) 的读取器。内联 Record 的字节数组
按流中原值保留。构造测试覆盖非空 IFields、两行、VT_UI1 数组、
版本尾段、对象终点和逐字节截断。真实 MXD 及人工验收仍待补充。

#### GPFeatureRecordSetLayer

ArcMap 10.1 Desktop 互操作元数据将
`1CE6115F-A472-49A1-A228-88F601B3134E` 定名为
GPFeatureRecordSetLayer。同摘要 GpObjects.dll 的 RTTI
`0x747ffee0` 对应 +0x1c 持久化表 `0x747ae570`，
Load/Save 为 `0x746ca9b0 / 0x746cab20`。

Load 检查无符号版本上限 3，再按 GPRecordSet 的字段顺序读取
GPValue、IRecordSet、v2 起的 String 与 short、以及各版本的
末串（`0x746caa00..0x746caa8f`）。之后在 `0x746caa9c`
读一个 String，在 `0x746caab6` 读 ILayerDrawingDescription。
v3 在 `0x746caade` 再读 IEditTemplateManager。Save 按同序写出；
`0x747a5788` 的六项保存版本是 `[2, 2, 2, 2, 2, 3]`。

Rust 编码值读取器复用 GPRecordSet、图层绘制描述和编辑模板管理器。
构造测试覆盖 v0–v3、非空矢量绘制描述、非空编辑模板管理器、
截断及对象终点。真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### GPNALayer

ArcMap 10.1 Desktop 互操作元数据将
`F142DE90-B941-4492-8511-4412B51C2F43` 定名为 GPNALayer。
GPNAFunctions.dll PE32 10.1.0.3035（SHA-256
`3c6f3dc1d5bfd9d848035bbd5b9c599859330759f29b26b2654838e91ce9178c`）
的 RTTI `0x74602084` 对应 +0x1c 持久化表
`0x745e4f18`，Load/Save 为 `0x745984b0 / 0x74597cd0`。
objdump 显示 Load 在 `0x745984e9` 检查有符号 short 上限 3，
随后经明确命名的导入槽 `0x745dc3e8` 调 GPCompositeLayerBase::Load。

基类之后，`0x7459852a` 先读 IID
`71E4AA21-1957-4224-B505-984C189AA520` 的对象槽。
`0x74598544 / 0x74598602` 分别读取两个有符号 LONG 计数，
相应循环在 `0x745985a8 / 0x745987c6` 调 LoadObject。
两循环之间在 `0x745985e8` 读 IID
`0EE02101-1597-473C-B77D-1EDFD547ACE5` 的对象。
循环之后在 `0x74598665` 读 short，并在
`0x74598687 / 0x745986a9` 读两个 IPropertySet。
后续可见版本大于 0 的对象槽、版本大于等于 2 的计数循环和
`0x7459883d` 的 short 读取点。分支失败及早返回路径、
各接口的实际持久化实现、写侧及真实宿主仍待核对。
以上为静态取证，未在 ArcMap 或 QGIS 中人工验收。

同一 DLL 的 Save `0x74597cd0` 在 `0x74597cf5` 以
`0x745dd2dc` 的表 `[-1, 0, 1, 2, 3]` 调 AfStreamGetSaveVersion。
返回 -1 时跳过写入。其余路径先在 `0x74597d16` 写 short，
再在 `0x74597d30` 调 GPCompositeLayerBase::Save，
并于 `0x74597d47` 写第一个对象槽。两个有符号计数的写点
分别为 `0x74597d77` 和 `0x74598010`，第二个计数的成员项
在 `0x7459807a` 调 SaveObject。读侧的第二个成员循环通过
`0x74598653` 跳到 `0x745987b3`，循环结束后回到
`0x7459865c`，因此反汇编中较靠后的循环地址仍属于两个
IPropertySet 之前的字段。

esriGeoprocessing 类型库将 `0EE02101-1597-473C-B77D-1EDFD547ACE5`
定名为 IGPLinearUnit，将 `54B87A95-1BD1-42B6-ADDF-6DAB68BA8F56`
定名为 IGPTableView。后者是 v2 起的计数循环在 `0x74598748`
请求的接口。Rust 已有 GPLinearUnit 和 GPTableView 的编码值体，
可作为这两个槽的候选实现。其余槽的具体类及失败路径仍待核对。
此次为静态对位，未进行 ArcMap/QGIS 人工验收。

10.1 Desktop 的 Geodatabase 和 NetworkAnalyst 互操作程序集
GuidAttribute 将剩余三个槽与公开接口对位：

| LoadObject 调用 | 接口 | 已确认的实现候选 |
| --- | --- | --- |
| `0x7459852a` | IDENetworkDataset | DENetworkDataset |
| `0x745985a8` | INAClassDefinition | NAClassDefinition，`61E2058E-F104-47AA-8C62-33D5BF43EBE8` |
| `0x745987c6` | INALocatorFeatureAgent | NALocatorFeatureAgent，`22B4C9AB-32FA-4686-8F5E-8A2A370B3350` |

INAClassDefinition 候选在 NetworkAnalyst.dll 10.1.0.3035
（SHA-256 `8c4ebaee71aad63c25616aa806674018479829d97bc01c7ed3b8845813698532`）
的 RTTI `0x7afcc324` 下，+0x1c 持久化表为
`0x7af9d9d4`，Load/Save 为 `0x7af022f0 / 0x7af02650`。
该 Load 已由 NAClass 宿主读取器支持。复核 `0x7af0238b`
的有符号版本上限 0 后，依次为 BSTR（`0x7af023d5`）、
IUID（`0x7af02443`）、IFields（`0x7af024a4`）、两个
LONG、两个 short 和一个 LONG 计数（`0x7af02549`）。
正计数的每项依次读 BSTR、LONG、IStringArray
（`0x7af02581 / 0x7af025a0 / 0x7af025c4`）。
三个 IID 由同版互操作程序集及现有 IFields、IStringArray
取证对位。Rust 将已有带键定义读取提取成可复用入口，
按登记类校验定义及字符串数组的回引。构造测试验证定义终点、
有效回引及错类回引的游标回滚。GPNALayer 调用接入和真实宿主
验证仍待完成。

对 v1 起的私有 IID `5E6515AE-C622-4D67-BD74-9C4BB2BCD1EC`，
在 NetworkAnalystSolvers.dll 10.1.0.3035（SHA-256
`a88f590573b8115a05921d624258214f9ea73baa7eaa720d182b7b5c2798234c`）
找到同值常量 `0x7b1fee94`。NAAttributeParameterValueArray
完整对象虚表 `0x7b1fe6ac` 的 QI `0x7b09f4d0`
在 `0x7b09f4d7` 比对该常量，命中时于 `0x7b09f4f5`
返回对象 +0x18。这为复用现有参数值数组读取器提供了具体类证据。
本次未观察实际宿主选中的动态类，亦未进行 ArcMap/QGIS 人工验收。

### GPNALayer 尾段的版本门

同摘要 GPNAFunctions.dll 10.1.0.3035 的 objdump 指令确认，
读侧 `0x745986e6..0x745986eb` 的有符号比较在版本小于 2
时跳过表视图列表。因此 v2 和 v3 均在 `0x745986fa` 读
有符号 LONG 计数，并对正计数在 `0x74598748` 循环读取
IGPTableView。计数为零或负数时从 `0x7459872e` 直接到
`0x74598780`。表视图列表的运行时安装调用
`0x7459878e` 不接收流参数，其返回负值时提前结束加载。
版本 3 在安装成功后经 `0x7459883d` 读末尾 short。
版本 0、1 均跳过列表与末尾 short。

写侧 `0x7459835d..0x74598362` 同样以版本 2 为门，
在 `0x74598393` 写 LONG，并于 `0x745983ee` 写循环成员。
`0x7459841b..0x74598420` 单独以版本 3 为门，在
`0x7459842b` 写末尾 short。这个顺序修正了初步记录把
表视图列表仅归入 v3 的判断。此前两个计数列表的保存对象
选择仍须完整核对，ArcMap/QGIS 人工验收未进行。

Rust 在 GP 编码值和 IGPLayer 槽接入 GPNALayer，复用组合层、
网络数据集、类定义、线性单位、定位代理、属性集、参数值数组和
表视图读取器。定位代理使用带键普通对象头，其对象体与已有
ExtraSafe 宿主共用。构造测试覆盖读侧负版本及 v0–v3、
非空类定义、版本尾段、对象终点和逐字节截断。非空定位代理和带参数项的数组已通过构造流验证，包含两类回引。
参数项回引按登记类校验。真实宿主及保存时可能替换的对象仍待取证，
ArcMap/QGIS 人工验收未进行。

#### 目录数据元素

FileDataElements.dll 10.1.0.3035 的 PE RTTI 持久化表及
esriDataSourcesFile 类型库的 CLSID 如下。

| 类 | 持久化表 | CLSID |
| --- | --- | --- |
| DECatalogRoot | `0x6f9d8f34` | `01D6EBDD-DE9A-4217-8BFE-327265855FA2` |
| DERemoteDatabaseFolder | `0x6f9db84c` | `DB3E6FDF-D5F8-4C94-B743-47AB4DE79A05` |
| DESpatialReferencesFolder | `0x6f9dbf8c` | `3189F8FC-A9C8-4B8E-8C47-43C758A7A8BD` |

三个持久化表共享 Load `0x6f9c3b90`。它检查无符号版本上限 1，
经导入槽 `0x6f9d7454` 调用 DataElement::Load 后结束。
构造测试覆盖三个 CLSID、基类结束位置和逐字节截断。
真实 MXD 宿主仍待验证。

#### DEDbaseTable 与 DEVPFTable

FileDataElements.dll 10.1.0.3035 的 PE RTTI 持久化表与
esriDataSourcesFile 类型库对应关系如下。

| 类 | 持久化表 | CLSID |
| --- | --- | --- |
| DEDbaseTable | `0x6f9d9ae4` | `69E84176-FB98-4036-A8FF-E69C8E82F013` |
| DEVPFTable | `0x6f9dceac` | `48AAB232-6F1F-4261-9DAC-CBA55D183649` |

两类共享 Load `0x6f9badf0`，读取无符号版本（上限 1），
经导入槽 `0x6f9d7438` 调用 DETableBase::Load 后结束。
构造路径分别于 `0x6f9ba955`、`0x6f9c7be5` 调用基类构造函数，
保留扩展标志默认值，复用简短表体读取布局。
构造测试检查两类对象的表字段、结束位置和逐字节截断。
真实 MXD 宿主仍待验证。

#### DECadDrawingDataset

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9d8b8c`
对应 esriDataSourcesFile 类型库的 CLSID
`F786332D-20B2-4607-BF34-0A53E4D0B413`。
Load `0x6f9b6540` 接受无符号版本 0、1，经导入槽
`0x6f9d71e4` 调 DEGeoDataset::Load，随后从
`0x6f9b659e` 起读取四个 short，依次写入 +0x90、+0x92、
+0x94、+0x96。构造测试覆盖四个字段、截断与结束位置。
字段语义和真实 MXD 宿主仍待核对。

#### IGPValue 槽中的 DECadDrawingDataset

同摘要 FileDataElements.dll 的主表 `0x6f9d8b00` 指向
QI `0x6f9b6060`，在 `0x6f9b6199` 匹配 IGPValue，
在 `0x6f9b61b7` 返回对象 `+0x10`。构造器在
`0x6f9b5e97` 安装同一对象的持久化表 `0x6f9d8b8c`。
因此共享 IGPValue 槽可按上述 IDataElement 布局读取，
保留末尾四个 short 和基类 GPValue 字段。合成回归对照两条
入口的对象内容、后继边界与同键回引。真实 MdVariable 宿主
及 ArcMap/QGIS 人工验收仍待验证。

#### DETin

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9dc720`
对应 esriDataSourcesFile 类型库中的 `5EDC32F1-C1B2-4808-88E0-2ED68E77269D`。
Load `0x6f9c5900` 检查无符号版本上限 1，调用
DEGeoDataset::Load，再依次读取 double、四个 short 和 IFields 槽。
`0x6f9c59df` 的 LoadObject 使用 `0x6f9dc880` 的 IID
`6B2072E3-23F7-11D1-89D8-006097AFF44E`，由 esriGeoDatabase
类型库确认为 IFields。构造测试验证原始位模式、字段回引、结束位置
与逐字节截断。标量字段语义及真实 MXD 宿主仍待核对。

#### DECoverage

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9d920c`
对应 esriDataSourcesFile 类型库中的 `96B70C47-2C7F-405F-B9FD-DEAA3CDC084C`。
Load `0x6f9b8020` 检查无符号版本上限 1，经导入槽
`0x6f9d71e4` 调用 DEGeoDataset::Load，随后在 `0x6f9b8080`
以 `0x6f9d8674` 的 IID `F0BA6ABC-8E9F-11D0-B4AB-0000F8037368`
调用 LoadObject。esriSystem 类型库确认该 IID 为 IPropertySet，
读完该槽即完成对象体。构造测试覆盖新 PropertySet 对象、登记键、
逐字节截断和结束位置。真实 MXD 宿主仍待验证。

#### DELasDataset

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9dabf8`
对应 esriDataSourcesFile 类型库中的 `EA006709-CD03-439D-80A1-9254E25412E3`。
Load `0x6f9be580` 检查无符号版本上限 2，且经
`0x6f9d71e4` 调用 DEGeoDataset::Load。版本 0、1
从 `0x6f9be5d9` 跳至结束处。版本 2 依次读取三个 long
和三个 short，存于 +0x90、+0x94、+0x98、+0x9c、+0x9e、+0xa0。
构造测试覆盖三个版本、超限版本、尾字段、逐字节截断与结束位置。
标量字段含义和真实 MXD 宿主仍待核对。

#### DEVPFCoverage

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9dcae8`
对应 esriDataSourcesFile 类型库中的 `CA4FF80D-85A9-445C-ADB2-A5C7811B3C36`。
Load `0x6f9c6e50` 检查无符号版本上限 1，经导入槽
`0x6f9d7300` 调用 DECoreLib.dll 10.1.0.3035 的
DEFeatureDatasetBase::Load `0x6e94b280` 后结束。基类另读
一个无符号版本（上限 1），在 `0x6e94b2c1` 调用
DEGeoDataset::Load `0x6e94b860`。构造测试覆盖三层版本、
超限基类版本、逐字节截断和结束位置。真实 MXD 宿主仍待验证。

#### DEShapeFile

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9dbb1c`
对应 esriDataSourcesFile 类型库中的 `03E6FB47-AA38-476C-934B-1DF5765C76EB`。
Load `0x6f9c3160` 检查无符号版本上限 1，经导入槽
`0x6f9d725c` 调用 DECoreLib.dll 10.1.0.3035 的
DEFeatureClassBase::Load `0x6e949720` 后结束。
构造路径 `0x6f9c2c15` 调用 DEFeatureClassBase 构造函数
`0x6e948b80`，沿用 DETableBase 构造函数 `0x6e94cac0`
在 `0x6e94cbc8` 初始化的零扩展标志。该标志使
`0x6e94e5d6` 跳过表扩展，同时使 `0x6e949857` 跳过
要素类尾部的两个 String。构造测试覆盖简短表体、要素类字段、
逐字节截断和结束位置。真实 MXD 宿主仍待验证。

#### IGPValue 槽中的 DEShapeFile

同摘要 FileDataElements.dll 的主表 `0x6f9dba90` 指向
QI `0x6f9c2e60`。在 `0x6f9c3035` 比较 IGPValue IID，
在 `0x6f9c3053` 返回完整对象 `+0x10`。构造器
`0x6f9c2c54` 安装同一对象的持久化表 `0x6f9dbb1c`。
共享 IGPValue 槽沿用紧凑表布局，保留派生类、要素类基类和
GPValue 的版本。合成回归让派生版本为 1、要素类基类版本为 0，
核对两个入口、同键回引和后继边界。真实 MdVariable 宿主
及 ArcMap/QGIS 人工验收仍待验证。

#### DECoverageFeatureClass

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9d9610`
对应 esriDataSourcesFile 类型库中的 `B7EC3865-805B-41A4-804C-8B4A30AA4128`。
Load `0x6f9b9640` 检查无符号版本上限 1，然后在
`0x6f9b9689` 调用 DEFeatureClassBase::Load。构造路径
`0x6f9b8c15` 调用基类构造函数并保留零扩展标志，采用与
DEShapeFile 相同的简短基类布局。
派生尾段从 `0x6f9b96a7` 起读取 long、short、long 和有符号
32 位数量。非正数跳过循环，正数逐项从 `0x6f9b972c` 调用
LoadObject，使用 `0x6f9d8048` 的 IID
`C95B22E0-A3C3-11D5-931C-0080C71A3226`，由类型库确认为
IGPArcInfoItem。构造测试覆盖 GPArcInfoItem 新对象、同键回引、
逐字节截断和结束位置。标量含义及真实 MXD 宿主仍待验证。

#### DEArcInfoTable

FileDataElements.dll 10.1.0.3035 的持久化表 `0x6f9d7d10`
对应 esriDataSourcesFile 类型库的 CLSID
`1CC786EC-5EFE-493C-8A25-B546844665D7`。Load `0x6f9b2bf0`
检查无符号版本上限 1，经 `0x6f9d7438` 调用 DETableBase::Load。
构造路径 `0x6f9b24d5` 调用 DETableBase 构造函数并沿用零扩展标志。
基类后从 `0x6f9b2c4c` 读取有符号 32 位数量，非正数跳过循环，
正数逐项从 `0x6f9b2c8c` 以 `0x6f9d8048` 的 IGPArcInfoItem IID
调用 LoadObject。构造测试覆盖简短表体、非空列表、逐字节截断
和结束位置。真实 MXD 宿主仍待验证。

#### DETableInfo 与 DEFeatureClassInfo

FeatureDataElements.dll 10.1.0.3035 的 PE RTTI 与默认构造路径
给出两类的持久化表、CLSID 来源和 Load 跳板。

| 类 | 持久化表 | CLSID 常量地址 | CLSID | Load 跳板 |
| --- | --- | --- | --- | --- |
| DETableInfo | `0x6f65ee30` | `0x6f65f048` | `3D44C434-B67C-4FD0-A7C9-A20685AB6795` | `0x6f64a4ce` |
| DEFeatureClassInfo | `0x6f658b58` | `0x6f658ed0` | `A735FC17-D50D-4D63-AA98-45E7C598CEC3` | `0x6f64a28e` |

构造路径分别在 `0x6f61dce7` 和 `0x6f5f36f7` 调用
DETableBase、DEFeatureClassBase 的默认构造函数，沿用零扩展标志。
Load 分别直接转入这两个基类的 Load，没有额外派生版本。
两类的 QI 分别在 `0x6f61dfdd` 和 `0x6f5f3a85` 比对
`0x6f658574` 中的 IDataElement IID。构造测试覆盖紧凑体、
逐字节截断和结束位置。真实 MXD 宿主仍待验证。

#### DERasterCatalogInfo

FeatureDataElements.dll 10.1.0.3035 的 PE RTTI 持久化表
`0x6f65d0d8` 对应 DERasterCatalogInfo。构造函数从
`0x6f65d398` 复制 CLSID `6B445CE3-EB63-4296-9A11-E6E1D1C05200`，
QI 在 `0x6f615369` 比对 `0x6f658574` 的 IDataElement IID。
Load `0x6f615610` 读取无符号版本（上限 1），再经
`0x6f65735c` 调用 DEFeatureClassBase::Load。
构造路径在 `0x6f614f77` 调用 DEFeatureClassBase 构造函数，
在 `0x6f615075` 将扩展标志设为零，因此使用简短表体和
无扩展尾串的要素类布局。构造测试覆盖派生版本、简短体、
逐字节截断和结束位置。真实 MXD 宿主仍待核对。

同 DLL 的 QI 入口 `0x6f6151d0` 在 `0x6f6151d7` 比对
`0x6f65d378` 的 IDERasterCatalog IID，命中后返回对象 +0x158。
`0x6f615283` 比对 `0x6f658de0` 的 IDETable IID，命中后跳到
`0x6f61554c` 并返回对象 +0x98。解析器据此在 DEMosaicDataset
目录槽和共享 IDETable 分派接受此类。构造测试覆盖目录槽新对象、
v4 表槽对该目录的回引及逐字节截断。

#### DERelationshipClassInfo

FeatureDataElements.dll 10.1.0.3035 的 PE RTTI 持久化表
`0x6f65dd48` 对应 DERelationshipClassInfo。构造函数从
`0x6f65e018` 复制 CLSID `3128F0B6-517E-4AA3-A222-20441F2CB302`，
QI 在 `0x6f61855b` 比对 IDataElement IID。
该类与 DERelationshipClass 共用 Load `0x6f619e90`。
Info 默认构造在 `0x6f61829e` 清零完整对象 +0xc0 的扩展标志，
因此 v5–6 经 `0x6f619ef8` 读取简短 DETableBase。
`0x6f618337` 将 +0x156 的旧版 IFields 标志初始化为零，
与 DERelationshipClass 的 v0–1 路径一致。
构造测试覆盖两类 v5–6 对象、各自的表布局、新 Indexes 对象、
v6 尾字段、截断及结束位置。真实 MXD 宿主仍待核对。

#### 紧凑 Info 类的 IDETable 接口

在同一份 FeatureDataElements.dll 10.1.0.3035 中，
DEFeatureClassInfo、DETableInfo、DERelationshipClassInfo
的 QI 分别在 `0x6f5f399f`、`0x6f61def7`、`0x6f6184eb`
比对 `0x6f658de0` 的 IDETable IID。命中分别跳到
`0x6f5f3c68`、`0x6f61e1c0`、`0x6f618780`，
均返回对象 +0x98 并调用 AddRef。
共享 IDETable 槽据此接收这三个 CLSID，沿用各自的紧凑体读取器。
构造测试验证已登记的三类回引及其结束位置。真实 MXD 宿主和
ArcMap/QGIS 人工验收仍待核对。

#### DEBrowseOptions 的 IDataElement 接口核对

FeatureDataElements.dll 10.1.0.3035 的 SHA-256 为
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`。
DEBrowseOptions 主虚表 `0x6f658190` 的 QI `0x6f5f13d0`
比对六个 IID，未命中时调用 `0x6f648030`。后者再比对
`0x6f657e6c`、`0x6f657e9c`、`0x6f6653c8` 的 IID，
未命中时于 `0x6f648122` 返回 E_NOINTERFACE。
九个 IID 均不同于 IDataElement
`E2C87DF0-33D9-4A47-9B67-FA54B2FD7966`。
该类的 IPersist/IPersistStream 接口不足以使其进入 IDataElement 列表。
其他候选类见下节的清单核对。

#### 其余数据元素候选类的接口核对

ArcMap 10.1.0.3035 中以下 QI 路径均拒绝 IDataElement IID
`E2C87DF0-33D9-4A47-9B67-FA54B2FD7966`。

| 模块与类 | QI 入口 | 类专用 IID 常量地址 | 未命中路径 |
| --- | --- | --- | --- |
| FeatureDataElements.dll DEGdbUtilities | `0x6f5f54e0` | `0x6f65a6a4`、`0x6f65a6b4` | `0x6f648030` |
| FeatureDataElements.dll DEMapper | `0x6f5fd240` | `0x6f65ba9c`、`0x6f65baac` | `0x6f648030` |
| FeatureDataElements.dll DEQualifier | `0x6f60ddf0` | `0x6f65c36c` | `0x6f648030` |
| FileDataElements.dll DEArcInfoUtilities | `0x6f9b3be0` | `0x6f9d8694` | `0x6f9d02c0` |

FileDataElements.dll 的共用路径依次比对
`0x6f9d775c`、`0x6f9d777c`、`0x6f9ddab8` 的 IID。
这三项与 FeatureDataElements.dll 的共用路径相同，均不同于
IDataElement IID。未命中时分别在 `0x6f9d03b2` 和
`0x6f648122` 返回 E_NOINTERFACE。跨模块实现的最终核对见下节。

#### IDataElement 实现清单闭合

对安装介质中的 60 个 10.1 Desktop 互操作程序集使用
`System.Reflection.Metadata` 枚举全部 COM 类及其 GUID，筛选直接实现
IDataElement `E2C87DF0-33D9-4A47-9B67-FA54B2FD7966` 的类型。
排除接口定义和接口别名后，共得到 47 个唯一 CLSID。

将 47 个 CLSID 与 Rust 的 16 字节类标识常量及
`read_gp_data_element_child_entry` 的共享分派逐项比对，47 个均有
对应入口。覆盖文件数据元素、工作空间与文件夹、要素类、TIN/LAS、
拓扑、几何网络和网络数据集、栅格目录与波段、镶嵌数据集、制图表达、
地址定位器、工具与工具箱、逻辑示意图，以及 8 种服务对象等已分批
接入的类。

清单之外还有两类补充证据。DEGdbUtilities、DEMapper、DEQualifier
和 DEArcInfoUtilities 的原生 QI 明确拒绝 IDataElement，不从接口
声明反推为可列表化对象。DETableInfo、DEFeatureClassInfo、
DERasterCatalogInfo 和 DERelationshipClassInfo 的互操作元数据未直接
列出 IDataElement，但原生 QI 已确认该接口，因此保留在共享分派中。

至此 10.1 Desktop 基线声明的 IDataElement COM 类没有未接入项。
该结论是元数据清单、原生 QI 和现有构造字节测试的合并结果；各类真实
MXD 宿主分布及 ArcMap/QGIS 人工验收仍分别记录在各对象体条目。

#### DESchematicDataset 与 DESchematicFolder

SchematicDB.dll 10.1.0.3035（SHA-256
`f8d9cc41cbb29b278f95a691b5b96b90184c8d1e636dd29c3ebc8eff5c2b7fca`）
的 PE RTTI 将两类关联到 +0x1c 持久化表
`0x7d705b2c / 0x7d7063a4`。同版互操作元数据列出 IDataElement，
CLSID 分别为 `06D38C3F-47E0-4A98-9CB0-A44043B4E5FF` 和
`162B8EFD-1FC8-4D0C-98C7-1967897F1937`。

共享 Load `0x7d683db0` 在 `0x7d683dce` 读 short，
`0x7d683dde..0x7d683de2` 只接受 1。随后经
`0x7d683de9` 调 DEDataset::Load，之后无流字段。
两类 Save 在 `0x7d681c35 / 0x7d683d95` 调
DEDataset::Save。Rust 在 IDataElement 列表中复用基类读取器，
保留对象头类别。构造测试覆盖两类、截断和对象终点。
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

#### DESchematicDiagram

同摘要 SchematicDB.dll 10.1.0.3035 的 RTTI `0x7d727418`
对应 +0x1c 持久化表 `0x7d705ffc`。同版互操作元数据
登记 CLSID `0158AF3F-7610-4226-9F88-B34B62A2E97B`
并列出 IDataElement。Load `0x7d682c50` 在
`0x7d682c6e` 读 short，减一后比较，只有 1 进入基类。
`0x7d682c8a` 调 DEGeoDataset::Load，
`0x7d682c9b` 调 AfCore String::Read。Save
`0x7d682bf0` 分别在 `0x7d682c0f / 0x7d682c26 /
0x7d682c37` 写出版本、基类和字符串。

Rust 复用 DEDataset、范围和空间参考槽读取，保留末尾原始字符串。
构造测试覆盖非空末串、对象终点和逐字节截断。
真实 MXD 宿主、字符串语义与 ArcMap/QGIS 人工验收仍待核对。

#### DEMosaicDataset

同摘要 RasterDB.dll 10.1.0.3035 的 PE RTTI `0x7c16e65c`
关联持久化表 `0x7c126118`，Load/Save 为
`0x7bfc87f0 / 0x7bfc8950`。同版互操作元数据将
`F5B0862D-3E81-45F7-9C79-52236743C95D` 定名为
DEMosaicDataset，并列出 IDataElement。

Load 在 `0x7bfc881f` 检查有符号版本上限 4，然后读
DEGeoDataset、Variant::Read(false) 和 short。v3 起读
LONG（`0x7bfc889f`），v2 起读 IDERasterCatalog
（`0x7bfc88cb`），之后各版本均读 IStringArray
（`0x7bfc88ec`），v4 起再读 IDETable（`0x7bfc8914`）。
IDERasterCatalog 的 IID 由 Geodatabase 互操作元数据核实。
Save 同序写出当前布局，末表由版本 4 门控制。

Rust 复用地理数据集、Variant 和已确认的对象槽读取器，
保留流中的原始 short，即使原生加载器会在 v2 及以下规范化
该成员。构造测试覆盖负版本、v0–v4、终点和截断。
同版 Geodatabase 和 DataSourcesFile 互操作程序集将 DETable、
DEFeatureClass、DERelationshipClass、DERasterCatalog、DERasterBand、
DEShapeFile、DEDbaseTable、DETextFile、DECoverageFeatureClass、
DEArcInfoTable 和 DEVPFTable 声明为 IDETable 实现。v4 末表槽按这些
CLSID 分派到现有 IDataElement 读取器，构造测试覆盖非空 DERasterBand。
非空子槽的真实组合及 ArcMap/QGIS 人工验收仍待核对。

#### DEAddressLocator

Geocoding.dll PE32 10.1.0.3035，SHA-256
`e5dc7d6cf515b7c7e9fd9e0342780818d261c2762ebbd348c5c2fc318c71819c`。
既有导出未覆盖该模块的持久化实现，本轮用 objdump 核对 PE RTTI、
虚表、构造和读写指令。RTTI `0x71551080` 对应持久化表
`0x714fb8f4`，构造函数在 `0x71375224` 向对象 +0x1c 写入此表，
在 `0x71375283..0x71375298` 从 `0x714f7b28` 复制 CLSID
`69175164-88EB-446D-8291-AAF0ACA3E9D8`。
表的 GetClassID 槽经 `0x714cd5a2` 委派到 GPValue，
QI 在 `0x71375479` 核对 IDataElement IID，命中后在
`0x71375497` 返回对象 +0x48。

Load `0x71375ae0` 在 `0x71375b26` 检查无符号版本上限 2，
随后读取 DataElement 基类（`0x71375b33`）、short
（`0x71375b4a`）、两个 IFields 槽（`0x71375b6c`、
`0x71375b8e`）和一个有符号 LONG（`0x71375ba9`）。
v0/v1 把这个 LONG 当成旧配置的外层数目。每组读 AfCore String、
有符号 LONG、该数量的 AfCore String（`0x71375c51..0x71375ccc`）。
v2 保留前面的 LONG，但用 IPropertySet 槽
（`0x71375bdc`）代替内联配置。两条分支最终都读 IDETable
槽（`0x71375d42`）。Save `0x713759b0` 对应 v2 顺序。

Rust 接入 IDataElement 分派，复用 IFields、IPropertySet 和 IDETable
槽读取器。构造测试覆盖 v0/v1 的非空字符串列表、v2 的非空属性集、
截断、末表槽的错误类回引和外层回引。真实 MXD 中的非空组合、
未识别的接口实现和 ArcMap/QGIS 人工验收仍待核对。

#### 跨模块 IDataElement 候选与 DETerrain 加载入口

在 10.1 桌面介质提取的 DLL 中，按 IDataElement IID 字节和
PE RTTI 交叉检索，得到 Terrain 的 DETerrain、CadastralFabric
的 DECadastralFabric、GpToolbox 的 DETool 和 DEToolbox、
SchematicDB 的 DESchematicDataset、DESchematicDiagram 和
DESchematicFolder、RasterDB 的 DEImageServer、DEMosaicDataset、
DEWCSCoverage 和 DEWMSMap、Geocoding 的 DEAddressLocator、
GdbNetwork 的 DENetworkDataset、RepresentationDB 的
DERepresentationClass 等候选。仅凭同模块出现的 IID 和 RTTI
不能确认类的接口或流结构。

Terrain.dll 的文件版本尾号为 3035，SHA-256 为
`f1fe54301fe60fab17efbc40ad0a6fcb5308fc1da274800f988dcbe82cd41fc5`。
DETerrain 的 PE RTTI 对应 +0x1c 持久化表 `0x801bbc14`。
GetClassID `0x800f4850` 从 `0x801bc2e0` 复制
`546543B6-327A-4D3C-AC15-8122C8B6680A`。
Load `0x800f4e60` 先读取四字节，再向当前位置回退四字节。
`0x800f4eaa` 对前探值做有符号比较，值小于等于 8 时直接
返回对象 +0x88 虚表 +0xec 的调用结果，其余值调用 +0xf0
并继续读取。两个虚表目标、具体对象边界及宿主仍待核对。

DETerrain 的 QI 在 `0x800f247b` 比对 `0x801bc190` 的
IDataElement IID，命中后于 `0x800f2499` 返回完整对象 +0x48。
构造路径在 `0x800f17bd` 写入 +0x1c 持久化表，在
`0x800f17f4` 写入 +0xa4 虚表 `0x801bbd3c`。
因此 Load 中相对持久化接口的 +0x88 指向完整对象 +0xa4。
该虚表的 +0xec 指向 `0x800f5790`，读取 int32 版本并接受
1–8。v1–4 转入 `0x800f6170`，v5–8 经导入槽
`0x801bb2cc` 调用 DEGeoDataset::Load 后继续读取。
虚表 +0xf0 指向 `0x800f5150`，接受 int32 版本 1–13，
实际外层派发只会将 9 及以上版本送入该入口。v9–13 同样
调用 DEGeoDataset::Load，返回后由外层 Load 继续消费。
各版本的完整尾段和宿主仍待核对。

DETerrain v1–4 的 `0x800f6170` 在版本字段之后先读
long、double、long、long，调用点依次为 `0x800f61ac`、
`0x800f61ce`、`0x800f61eb`、`0x800f6204`。
随后在 `0x800f6240` 和 `0x800f633b` 读取两组有符号计数，
各自以非正数跳过元素循环。两组元素的完整长度仍待确认。

在列表之后，`0x800f644c` 控制 v2 起读取 String、long 和
五个 short。v3 起在 `0x800f658f` 再读取一个 String。
v4 在 `0x800f65c1` 和 `0x800f65e9` 各调用一次
LoadObject，分别请求 IID
`1B077914-38C5-11D0-92D2-00805F7C28B0` 和
`4434D680-F4DA-11D1-BCA6-0000F875BCCE`。
两个槽的非空类体和真实 MXD 宿主仍待核对。

旧版第一组列表直接构造元素，经过 `0x801601d0` 写入
+0x20 虚表 `0x801c15fc`，然后从 `0x800f62aa` 调用其
+0x54 的 `0x80160f00`。该入口读取无符号上限为 3 的
32 位版本，再读五个 long、三个 short、两个八字节值及
三个 AfCore String。随后在 `0x80161054` 按元素版本
分支，仍需核对 `0x801610e0` 和版本 2 的附加读取条件。

第二组列表在 `0x800f6360` 使用对象 +0xdc 的值选构造器。
值 0 调用 `0x801629b0`，值 1 调用 `0x80162b30`。
两者在 +0x14 分别设置虚表 `0x801c16dc` 和
`0x801c1764`，其 +0x24 共同指向 `0x80162780`。
该读取器的版本 1 路径消费一个 32 位版本、三个 long 和
一个 double，共 24 字节。其他元素版本进入 `0x8016281b`，
仍需核对该路径的消费范围。

第二组列表的 `0x80162780` 在版本不等于 1 时进入
`0x8016281b`，将错误码 `0x80044013` 传入错误构造函数，
随后返回。该分支只消费四字节版本字段。

第一组列表的元素版本 2 在 `0x80161075` 无条件多读一个
long。所有已接受版本随后在 `0x8016108b` 调用
`0x801610e0`，该函数先于 `0x8016113f` 读一个 long，
再于 `0x8016117e` 根据元素内部 +0x50 选择路径。
`0x80161094` 的有符号比较使其后的 short 在已接受版本
0–3 中均不消费。第一组列表的嵌套读取仍需闭合。

第一组列表的 `0x801610e0` 在负计数时提前返回（`0x80161150`）。
其分支标志来自元素固定部分的第四个 long（版本字段之后
计数），由 `0x80160f93` 读入，再在 `0x80161061`
写入读取接口 +0x30，即完整对象 +0x50。标志不等于 1
时，正计数对应逐项读取的 AfCore String，读流点为
`0x801615b7`，零计数直接跳过循环。标志等于 1 时，
`0x801611a0` 使用元素读取调用的第三个参数获取对象，
该参数由 Terrain 父对象在 `0x800f62a4` 传入。
`0x80161261` 及 `0x80161317` 调用从该对象获得的
接口，后者覆写计数。该分支仍需继续核对外部数据集依赖
及原始流的最终消费范围。

对 `0x801610e0` 的标志 1 分支继续追踪参数可确认，
在 `0x80161261` 调用时传入的是从第三个参数取得的接口、
元素 +0x24 的成员和输出对象槽。成功后 `0x801612e4`
将原始 IStream 参数的栈槽清零，并把它作为循环内对象
的临时存储。循环从 `0x80161317` 获得的集合取项，
`0x80161360` 检查条目类型，类型 8 走 BString 提取。
共用收尾 `0x80161610` 只接收元素对象。对这个标志，
嵌套段在流上只消费最初的四字节计数，列表名称由父对象
上下文提供。离线解析可保留计数和标志，然后继续读取
后继字段。外部集合的接口名称及真实宿主仍待复核。

旧版读取器已接入 IDataElement 新对象及回引分派。首个标量
在 `0x800f61c8` 写入 +0xdc，因此解析器只在非空层级列表
中接受已核对的选择值 0、1。内部名称负计数在
`0x80161150` 跳至收尾，该路径的 HRESULT 未显式设为失败，
解析器将该计数作为无效输入拒绝。
v4 尾部复用 IEnvelope 和 ISpatialReference 读取器。
构造测试覆盖 v1–4、非空两组列表、外部名称计数、逐字节截断
和后继字节边界。真实 MXD、v4 非空对象及 v5–13 仍待验证。

#### DETerrain v5–8

Terrain.dll 10.1.0.3035 的 `0x800f5790` 路径在
`0x800f5807` 加载 DEGeoDataset。接着读层级类型 long，
v6 起加一个 long，v7 起再加一个 double，v8 加一个 long。
共用尾部从 `0x800f58a7` 起读 double、两个 long 和 String。
`0x800f591b` 和 `0x800f5941` 分别读取源与层级列表计数。
源元素在 `0x800f59ce` 经构造虚表进入 `0x80160f00`。
层级元素按类型 0、1 构造，在 `0x800f5a97` 进入共用
读取器 `0x80162780`。两组列表复用已经接入的旧版元素布局。
构造测试覆盖 v5–8 的版本门、两组非空列表、逐字节截断和
后继字节边界。真实 MXD 宿主及 v9–13 仍待核对。

#### DETerrain v9–13

Terrain.dll 10.1.0.3035 的 `0x800f5150` 在 DEGeoDataset 之后
读取与 v8 相同顺序的标量段和 String。v11 起 `0x800f52a4`
读一个 short，v13 在 `0x800f52e1` 再读一个 long。
`0x800f52fa` 和 `0x800f5313` 读取两个共用 long。
`0x800f535d` 连续读取两组 48 字节，每组包含六个 double，
分别为随后传给 Envelope 对象的四个坐标和两个附加值。
内部读取完成后，外层 `0x800f4e60` 在 `0x800f4f5e` 和
`0x800f5099` 使用与旧版一致的源和层级元素读取器。
构造测试覆盖 v9–13、版本门、两组非空列表和逐字节截断。
真实 MXD 宿主仍待验证。

#### DECadastralFabric

CadastralFabric.dll 10.1.0.3035 的 SHA-256 为
`ccaff2b3cd3379b7a7630ea6f2a41c06c75ef6f68969e8ec8f51f2f05133bfd6`。
PE RTTI 对应持久化虚表 `0x6c2a0174`，GetClassID
`0x6c251650` 从 `0x6c29d3a4` 复制
`B0F868C0-BFBC-4669-B263-CD348D65D7AE`。
Load `0x6c251690` 读取 short，以有符号比较检查上限 3，
经 `0x6c28f30c` 调用 DEGeoDataset::Load，接着读取
long、AfCore String、long，并在 `0x6c25174b` 调用内部
虚表目标。随后 `0x6c251767` 读有符号计数，正数在
`0x6c2517be` 逐项以 IID `3327D58A-2994-4FD9-A2FB-1F3A993F27AE`
调用 LoadObject。计数循环后在 `0x6c2517fd` 另读 short，并据此
控制后续布局。值至少为 3 时包含多个 IPropertySet 槽，
IID 位于 `0x6c296060`。内部虚表读取、列表元素类和版本尾部
仍待核对。

QI `0x6c2505e0` 比对 `0x6c2961d0` 的 IDataElement IID，
命中后返回完整对象 +0x48。持久化接口位于完整对象 +0x1c，
因此 Load 的 +0xac 成员对应完整对象 +0xc8。
构造路径 `0x6c250174`、`0x6c250300` 将该成员交给
`0x6c126c80`，从 CLSID `8F2B6061-AB00-11D2-87F4-0000F8751720`
创建对象，再查询 `AAFB54D9-AAF8-11D2-87F3-0000F8751720`。
Load 在 `0x6c25174b` 和 `0x6c251844` 调用该接口
+0x20，两处都只传入接口指针，未传入 IStream。
第二次调用仅在尾部版本至少为 2，且刚读出的 long 至少
为 2 时执行。接口方法语义及列表元素类仍待核对。

列表 IID `3327D58A-2994-4FD9-A2FB-1F3A993F27AE` 在
`0x6c23ee57` 被 CadastralTableFieldEdits 的 QI 比对。
PE RTTI 将 QI 与主虚表 `0x6c29f260` 关联，并给出
+0x18 的持久化虚表 `0x6c29f2c8`。GetClassID
`0x6c23ec50` 从 `0x6c29e7ac` 复制
`DEE35DFB-81A2-468E-ABA8-2414E757A0D9`。
Load `0x6c23f340` 读取 short，与 `0x6c2d0148`
的版本上限比较，之后在 `0x6c23f3bb` 请求 IFields
（IID `6B2072E3-23F7-11D1-89D8-006097AFF44E`），
在 `0x6c23f3d5` 读取 AfCore String。
版本上限的初始化和子对象接入仍待核对。

PE 映射中的 `0x6c2d0148` 初值为 1，`0x6c23f381`
对字段编辑对象版本使用有符号上限比较。地籍尾段版本至少
为 2 时，`0x6c25182a` 至 `0x6c2518f9` 依次读
long、long、double、long、String、double、long 和五个
short。尾段版本至少为 3 时，`0x6c25191e`、
`0x6c25195d`、`0x6c25198f`、`0x6c2519c1`、
`0x6c251a3f` 依次读取五个 IPropertySet 槽。
`0x6c2519ef` 构造布尔 Variant，为第四个槽的默认值处理，
不读取流。构造测试覆盖四种尾段版本、字段编辑对象及
回引、空属性集槽、逐字节截断和对象结束位置。
真实 MXD 宿主和非空尾部属性集仍待验证。

#### DETool

GpToolbox.dll 10.1.0.3035 的 PE RTTI 对应持久化表
`0x74ff3b08`。构造函数在 `0x74f61683` 从
`0x74ff3e3c` 复制 CLSID `8CD1029A-0B56-436B-B4A6-8F9360CD63D9`。
QI 在 `0x74f6184d` 比对 `0x74ff3d7c` 的 IDataElement IID。
Load `0x74f61ba0` 读取无符号版本（上限 1），在
`0x74f61be1` 经导入槽 `0x74ff3408` 调用 DEDataset::Load
后结束。构造测试覆盖基类、逐字节截断和结束位置。
真实 MXD 宿主仍待验证。

同模块 DEToolbox 持久化表 `0x74ff3f9c` 的 Load 为
`0x74f63330`。它先保存流位置并读取 short，分支涉及
回退和成员读取，完整布局仍待核对。

#### DEToolbox

GpToolbox.dll 10.1.0.3035 的持久化表为 `0x74ff3f9c`。
构造路径 `0x74f62924` 从 `0x74ff41e4` 复制 CLSID
`FEC66B23-E62A-466F-B11B-A8A8F2C2504C`，QI 在
`0x74f62b2d` 比对 IDataElement IID。
Load `0x74f63330` 保存当前位置，读取无符号版本（上限 2），
在 `0x74f6339a` 调用 DEDataset::Load。基类读取失败时
在 `0x74f633b7` 回到初始位置，直接重读 DEDataset 后返回。
基类成功时读取一个自由函数 ReadString 形式的 BSTR，
版本 2 再读两个 BSTR 和一个 long。
解析器在尝试基类时保留游标和引用表快照。构造测试覆盖
两个入口、三种派生版本、BSTR 和结束位置。
真实 MXD 宿主及原生回退触发样本仍待核对。

#### DERepresentationClass

RepresentationDB.dll 10.1.0.3035 的 SHA-256 为
`e9595cf4febf06df301eb0c1e3eeedf28f694e2d0b16526f61779d0932fe32af`。
PE RTTI 给出主虚表 `0x7cb40afc`，QI `0x7cb141f0` 在
`0x7cb1425b` 比对 `0x7cb412fc` 的 IDataElement IID。
QI 对 IPersistStream IID `00000109-0000-0000-C000-000000000046`
使用 `0x7cb4059c`，流读取入口为 +0x20 虚表
`0x7cb40bcc` 的 `0x7cb14930`。
该入口读取 short，并与 `0x7cb4e2b0` 的版本上限 5 比较，
随后经 `0x7cb3beba` 调用 DEDataset::Load。
尾段两处 LoadObject 分别于 `0x7cb14a1c` 和
`0x7cb14a3d` 请求 IID `84E3B47A-B26D-41F3-8D1B-F4D9E300D454`
和 `7200F877-D9F9-4B54-940E-1E3A68363E2D`。
CLSID 的间接取值、尾字段的完整版本条件和子对象类仍待核对。

构造路径 `0x7cb1402d` 从 `0x7cb4138c` 复制类标识
`ABA829A6-9C55-41EE-8C15-2DAA3821D565`。Load 对版本上限
采用有符号比较。以下顺序以 DEDataset::Load 返回后为起点。

| 调用点 | 条件 | 字段 |
| --- | --- | --- |
| `0x7cb14999` | 版本 ≤ 2 | 弃读 long |
| `0x7cb149bf` | 版本 ≠ 4 | AfCore String |
| `0x7cb149d0`、`0x7cb149e1` | 共用 | 两个 AfCore String |
| `0x7cb149fb` | 版本 ≤ 2 | 弃读 long |
| `0x7cb14a1c`、`0x7cb14a3d` | 共用 | 两个 LoadObject 槽 |
| `0x7cb14a6f` | 版本 > 1 | short |

第一槽 IID 在 `0x7cb37b47` 被 RepresentationRules 的
QI 比对，主虚表为 `0x7cb434b4)。第二槽 IID 在
`0x7cb112b9` 被 ClassAttributes 的 QI 比对，主虚表为
`0x7cb4071c`。两个子类的流对象体仍待解析。

RepresentationRules 的 +0x1c 持久化表为 `0x7cb4355c`，
GetClassID `0x7cb38ad0` 对应
`FA485356-8FF1-4515-ADBD-1655BEB500C1`。
Load `0x7cb38b30` 从 `0x7cb4e248` 取版本上限 2，
随后读取两个 long。规则循环在 `0x7cb38be3` 读 long，
在 `0x7cb38bfb` 读 String，版本条件下于
`0x7cb38c1d` 另读 long，随后在 `0x7cb38c46`
请求 IID `2B7BE3AB-BB72-49D0-A6EE-63ACD1F9068C`。
循环的版本条件和规则子类还需核对。

ClassAttributes 的 QI 在 `0x7cb11323` 比对 IPersistStream，
相关虚表为 `0x7cb407cc`。GetClassID `0x7cb11010`
对应 `02386401-0223-43A6-9AB2-BE7F92D6F81A`。
Load `0x7cb11ba0` 检查版本后，在 `0x7cb11c28`
经导入槽调用 GraphicAttributeList::Load，再在
`0x7cb11c40` 读 long 并进入后续循环。基类和循环仍待核对。

`0x7cb38b96` 读入集合标量，`0x7cb38ba9` 读入
有符号项数，`0x7cb38bb2` 对非正项数跳过循环。
每项的附加 long 仅在集合版本等于 1 时读取
（`0x7cb38c0b`、`0x7cb38c11`）。
同版 esriDisplay.olb 将 `0x7cb41dec` 的 IID 定名为
IRepresentationRule。其已知实现
`1079E40A-83C1-467B-B828-E5C06EF5F6B7`
已有共享读取器 `read_representation_rule_body_10_1`，
现用于 SymbolMimic 等流入口。集合可以复用该读取器，
仍需按无外层长度的规则处理其返回的未知对象边界。

ClassAttributes 的版本常量 `0x7cb4e2b8` 为 1，
`0x7cb11c14` 使用有符号上限比较。基类 GraphicAttributeList
由 DisplayLib.dll 导入，复用现有属性列表读取器。其后是
有符号计数，非正数跳过循环。每项在 `0x7cb11c6a`
读 long，在 `0x7cb11c86` 读 AfCore String，后续调用
将该配对存入内存，`0x7cb11cdd` 完成读取。

IDataElement 分派已接入 DERepresentationClass，已知规则类
复用共享读取器。未知子对象体使整个读取返回错误。
构造测试覆盖版本 0–5、集合中的规则子对象、属性名称列表、
逐字节截断与结束位置。真实 MXD 宿主仍待核对。

#### DENetworkDataset

GdbNetwork.dll 10.1.0.3035 的 SHA-256 为
`36b1fcd7ea5951aea6c53e03855993a2fcbb2b78c3e8b068642a890c44a0995c`。
PE RTTI 给出持久化表 `0x7118f740`。GetClassID
`0x70fba2e0` 从 `0x711902ec` 复制
`FF8808B7-E50C-45FE-84EA-1C061D7431F6`。
主 QI 在 `0x70fbabc1` 比对 `0x7119022c` 的 IDataElement IID。
Load `0x70fbc000` 对 short 先减 1 再按无符号上限 3
比较，因此接受版本 1–4，经
`0x7116785e` 和导入槽 `0x71189540` 调用 DEGeoDataset::Load。
基类返回后先调用 `0x71189128`，接着从
`0x70fbc0a7` 至 `0x70fbc147` 顺序读取六个 long。
最后一个 long 非零时，`0x70fbc16f` 用 `0x711902ac`
的 IID 加载对象。随后两处调用 `0x70fbc194`、
`0x70fbc1b9` 均使用 `0x7118bfa8` 的 IID。
后续集合、版本尾段与非空槽布局待核对。

导入槽 `0x71189128` 是 AfCore String::Read。
esriGeoDatabase.olb 将 `0x711902ac` 的
`ACDA7B59-B41F-48B8-A1CE-582FE481053F` 定名为
INetworkDirections。`0x7118bfa8` 的
`F0BA6ABC-8E9F-11D0-B4AB-0000F8037368` 为 IPropertySet，
对应接下来两个对象槽。

`0x70fbc1da` 读有符号源计数，循环在 `0x70fbc222`
以 `0x7119029c` 的 `10F8D75C-1D54-4F2A-8CE8-FB7D50A0DF1D`
请求 INetworkSource。`0x70fbc269` 读有符号属性计数，
循环在 `0x70fbc2d2` 以 `0x7119028c` 的
`AE92A9B6-9C80-41B1-B84D-765F18B43625`
请求 INetworkAttribute。两个接口名称均经 esriGeoDatabase.olb
核对，计数非正时跳过对应循环。具体子类和后续流布局仍待核对。

网络属性集合后在 `0x70fbc322` 读第三个有符号计数。
非正数在 `0x70fbc35d` 跳到 `0x70fbc5a4`。
正数时每项先由 `0x70fbc373`、`0x70fbc38c`、
`0x70fbc3a5`、`0x70fbc3be` 读四个 long，随后于
`0x70fbc3df` 加载 IUID（`0x711901ec` 内的
`1714D59B-FB22-11D1-94A2-080009EEBECB`），在
`0x70fbc404` 加载 IPropertySet。两槽后会调用所加载对象
的接口，具体类及兼容行为仍待核对。

循环结束在 `0x70fbc5a8` 读 AfCore String，再于
`0x70fbc5c0` 读一个 long。值非零时在
`0x70fbc5f3` 请求额外 INetworkAttribute 槽，零值跳至
`0x70fbc8c7`。该跳转之后的版本条件和边界仍待核对。

在 `0x70fbc8d3` 读取有符号计数，存入持久化接口 +0xf0。
正数时从 `0x70fbc91d` 逐项读取 long，非正数跳过循环。
版本 2–4 在 `0x70fbc95e` 加读一个 long。版本 1
调用 `0x70fbe7d0`，该调用只接收完整对象指针。
版本 3–4 从 `0x70fbc9a8` 起读取三个 long，第三个非零时
在 `0x70fbca14` 加载 IID
`EB382BCD-C05E-45E7-A625-3C0B55525775` 的对象。
随后 `0x70fbca36` 读取 AfCore String。
`0x70fbca44` 后的第二个 String 读取要求版本大于 3，
因此版本 4 还在 `0x70fbca53` 读取第二个 String。
版本 1–2 跳过这组字段。
子对象类、非空复杂列表及真实 MXD 宿主仍待核对。

网络源类的 RTTI 显示 +0x1c 表共享多处方法。以
EdgeFeatureSource 的 QI `0x70fd1a00` 核对，
`0x70fd1a07` 比对 INetworkSource，而 IPersistStream
匹配路径 `0x70fd1b3d`、`0x70fd1b29` 返回完整对象 +0x10。
PE RTTI 的 +0x10 虚表给出以下不同的流读取入口。

| 类 | 虚表 | Load |
| --- | --- | --- |
| NetworkSource | `0x7119ab78` | `0x7109bc30` |
| EdgeFeatureSource | `0x71191eb4` | `0x70fd2980` |
| JunctionFeatureSource | `0x71192aec` | `0x70fe0010` |
| SystemJunctionSource | `0x7119b924` | `0x710a59f0` |
| TurnFeatureSource | `0x7119c81c` | `0x710af840` |

EdgeFeatureSource 在 `0x70fd29a0` 调用 NetworkSource::Load
后检查派生版本上限 1。派生体包含条件方向对象槽、两个各由 long 标志控制的
AfCore String 槽和 IPropertySet 槽。两个标志分别在
`0x70fd2a29`、`0x70fd2a58` 读取。

NetworkSource::Load `0x7109bc30` 读取 short，按
`0x711e04d0` 的有符号上限 1 比较。随后依次读取两个 long、
AfCore String、一个 long 和 IPropertySet。
四个派生入口先调用该基类。TurnFeatureSource 随即结束。
SystemJunctionSource 经 `0x710a5a1d` 读取派生版本，
上限 1，再在 `0x710a5a45` 读 long，非零时追加 String。
JunctionFeatureSource 同样检查派生版本上限 1，随后读取
条件对象槽标志、可选对象及一个由 long 标志控制的
AfCore String，最后加载 IPropertySet。标志读取点
`0x70fe00b8` 只有一次条件 String 调用 `0x70fe00ce`。其条件对象槽与 EdgeFeatureSource
使用同一地址 `0x71192018` 的 IID
`DFE6C801-152D-4D0F-B3AA-54331384D777`。
该槽的具体类体见下文。

NetworkSourceDirections 的主虚表为 `0x7119ae14`。QI 在
`0x7109cf07` 比对上述 IID，命中时返回对象 +0x10。
IPersistStream 位于 +0x18，虚表为 `0x7119aea4`。
GetClassID `0x7109f4d0` 从 `0x7119af48` 复制
CLSID `29E5825C-6BCD-4063-A6DA-F943E8B262BD`。

Load `0x7109f510` 使用无符号比较拒绝大于 2 的版本。
各支持版本在 `0x7109f55a` 读取 AfCore String，在
`0x7109f571` 读取 long。该 long 非零时，
`0x7109f59a` 以 IID `9E82750B-BDDC-40A1-9A63-FF699FFC55E1`
读取条件对象。`0x7109f5b4` 读取有符号计数，
对应的循环在 `0x7109f612` 以 IID
`A69522DA-5C7E-439D-BB91-60CC70FF7FC0` 读取对象。
版本 2 在 `0x7109f67a` 追加一个计数，循环在
`0x7109f6c2` 以 IID `83A34C32-8230-4F0E-A647-E63765CE7AF4`
读取对象。使用 IID `A85044B3-A490-49B6-B37B-91210E2E9375`
的版本 3 分支受入口版本上限限制，在 10.1.0.3035 中不可达。
这些调用点给出方向对象的字段顺序。三个可达子对象槽的具体
持久化类、非空体边界和实际 MXD 宿主仍待确认。

10.1 的 `esriGeoDatabase.olb` 类型和 coclass 引用表将三个
可达槽连接到以下实现。用同一 GdbNetwork.dll 的 x86 RTTI
与虚表复核了读取入口。

| 接口 | 类型库中的实现 | CLSID |
| --- | --- | --- |
| IShields | Shields | `F2D646B4-F0D6-40B5-A798-823C1BFA4E99` |
| IStreetNameFields | StreetNameFields | `FE4B2823-407B-418E-AB25-40D85767EA24` |
| IDirectionsFieldMapping | DirectionsFieldMapping | `1AAADF55-7530-4CA5-9D41-90FF94C91C5A` |

Shields 的 +0x18 表 `0x7119b360` 给出 Load `0x710a25b0`。
它读取 short，按有符号上限 1 比较，随后读取三个 AfCore
String 和一个 long 标志。读取点 `0x710a266c`、
`0x710a26d5` 各读一个有符号 long 计数，正数时分别
从 `0x710a2694`、`0x710a2704` 循环读取 String。

StreetNameFields 的 +0x18 表 `0x7119b844` 给出 Load
`0x710a4cb0`。入口对 short 减 1 后按无符号上限 2
比较，接受版本 1–3。各版本依次读取五个 String 和一个
long。版本 2 起在 `0x710a4d47` 追加一个 String，
版本 3 在 `0x710a4d61`、`0x710a4d6b` 再追加两个。

DirectionsFieldMapping 的主 GetClassID `0x70fcb540` 从
`0x7119143c` 复制的 CLSID 与类型库一致。QI `0x70fcb787`
比对 IDirectionsFieldMapping IID，匹配时返回 +0x18。
构造路径 `0x70fcb62c` 按虚基表将持久化表 `0x71191404`
装入 +0x3c。Load 槽 +0x14 经 `0x70fcbdb0` 跳至
`0x70fcb960`，仅接受 short 版本 1，随后读取四个 AfCore
String。+0x10 表 `0x71191380` 的 `0x711642d0` 为比较路径，
调用 SaveObject 将两个对象分别序列化到内存流并比较长度。

DirectionsAttributeMapping 使用不同的虚基表。此前归给
DirectionsFieldMapping 的两串路径来自它的构造过程，
`0x70fcaecc` 安装 +0x34 表 `0x711911ec`，Load 槽经
`0x70fcb4a0` 转到 `0x70fcb170`，只接受版本 1 并读两个 String。
三种子对象仍待实际 MXD 宿主验证。

Rust 对象体读取器已覆盖 NetworkSourceDirections 及上表三类。
构造测试检查方向对象版本 0–2、三个非空子对象槽、回引、
计数限额、未知类和逐字节截断。读取器已接入 EdgeFeatureSource 和 JunctionFeatureSource 的
方向对象槽。INetworkSource 读取器识别 GdbNetwork.dll 的
五个类型库类，构造测试覆盖各派生边界及逐字节截断。
DENetworkDataset 集合接线及真实 MXD 仍待验证。

DENetworkDataset 的 INetworkDirections 槽对应 NetworkDirections
（CLSID `F921BD59-A8AD-4425-B5A0-75BCE88D22FE`）。
+0x1c 表 `0x711983cc` 的 GetClassID `0x7107bd20`
复制 `0x71198470`，Load `0x7107bd60` 接受 short 版本
1–3。共同体为三个 AfCore String 和一个 long。版本 2 起追加
两个 String。版本 3 在 `0x7107be47` 读取有符号计数，正数时
在 `0x7107be82` 加载 IDirectionsAttributeMapping。类型库的
唯一已知实现为 DirectionsAttributeMapping，CLSID
`D8366160-0E1F-4109-A765-FAC6D37C2EF2`。

TrafficData 的 +0x20 表 `0x7119bf50` 给出 GetClassID
`0x710a7900`、Load `0x710a7940`。CLSID
`E7A1CD66-C6EF-440B-91CA-D6B8DB9C01F9` 与类型库一致。
入口接受版本 1–3，后段在 `0x710a7d41` 按标志加载
ITrafficFeedLocation。该接口的两个类型库实现是
TrafficFeedDirectory 和 TrafficFeedGPService。

TrafficData 的共同体由 String（`0x710a7990`）、long
（`0x710a79cb`）、8 字节 double（`0x710a79ea`）、四个
String（`0x710a7a26` 至 `0x710a7ac5`）、long
（`0x710a7af9`）和固定七个 String（循环
`0x710a7b50` 至 `0x710a7ba9`）组成。版本 2–3 追加
两个 String、一个 long、两个 String，读取点从
`0x710a7bc3` 至 `0x710a7cb3`。版本 3 再读
`0x710a7ce1` 的 long 标志并按需加载供给位置。

TrafficFeedDirectory（`2C4B45D8-7288-4BD9-9F7E-4167DECE6D34`）
的 +0x18 表 `0x7119c2e8` 指向 Load `0x710aaba0`，
只接受 short 版本 1，随后读取一个 String。
TrafficFeedGPService（`C8A68870-3769-4271-B480-E95E806B72DF`）
的 +0x18 表 `0x7119c3d4` 指向 Load `0x710ab770`，
也只接受版本 1，再直接加载 IPropertySet
（`0x710ab7ba`）和两个 String。Rust 读取器接入两类，
构造测试包括所有 TrafficData 版本、两个非空类、
无供给位置以及逐字节截断。真实 MXD 宿主仍未验证。

NetworkAttribute（`A86F7CE3-37E0-4BEF-B66C-72B41796CF03`）
的持久化表为 `0x71192f74`，EvaluatedNetworkAttribute
（`CF8D7B2F-628B-4F9D-B149-D5DB3CD32A35`）为
`0x7119254c`。两表共用 Load `0x70fd8500`，
接受 short 版本 1–3。共同体依次是 long、AfCore String、
三个 long、IPropertySet（`0x70fd861f`）。版本 2 起在
`0x70fd8662` 追加 long。版本 3 在 `0x70fd8693`
追加有符号计数，正数循环在 `0x70fd86d1` 请求
INetworkAttributeParameter（`51E6E103-27B3-472F-9502-001C631064B3`）。
类型库中另一个 INetworkAttribute 实现 SDCNetworkAttribute
位于 DataSourcesFile，尚未核对。

NetworkAttributeParameter（`BA43AB15-045D-4EB1-8526-EA65C4548D4A`）
的 +0x74 表 `0x711931cc` 经 `0x70fe8d50` 跳到
Load `0x70fe74b0`。入口接受 short 版本 1–2。
共同体为 String、long、两个 Variant::Read(false)
（`0x70fe7550`、`0x70fe7562`），版本 2 再读一个 long。
Rust 复用 ObjectStream 的 Variant 读取器。构造测试覆盖
两种属性类、三种版本、非空参数和逐字节截断。仍待验证
真实 MXD 宿主与属性集中的求值器实现。


DENetworkDataset 已接入 IDataElement 对象列表的新增对象和回引分派。
构造测试覆盖版本 1–4、非空方向/源/属性/求值器记录、额外属性回引、
列表边界和逐字节截断。求值器集合按原生流读取四个 long、IUID 和
IPropertySet，并保留原始字段。SDC 网络类和非空属性集中的未知求值器
仍需另行取证。真实 MXD 宿主与 ArcMap 人工检查尚未验证。

SDCNetworkSource 由安装介质中的 SDCPlugIn.dll 10.1.0.3035
实现，SHA-256 为
`b19c897cb0abc45f60664266dea6be09f54207aa0e0d6c7480b89aad42fb1a12`。
`esriDataSourcesFile.olb` 的 CLSID
`5BE00C09-A03F-4A69-B678-985108A500D3` 位于 DLL 的
`0x7dd93564`。RTTI 的 +0x18 表 `0x7dd97134` 给出
Load `0x7dc2cbb0`，只接受 short 版本 1。
随后依次读取两个 long（`0x7dc2cc09`、`0x7dc2cc1f`）、
short（`0x7dc2cc3b`）、long（`0x7dc2cc51`）和
AfCore String（`0x7dc2cc64`）。末尾两个 LoadObject 无标志，
依次请求 INetworkSourceDirections（`0x7dc2cc7f`）和
IPropertySet（`0x7dc2cc9d`）。已在 INetworkSource 分派
接入该类。构造测试覆盖非空方向、非法版本及逐字节截断，
真实 SDC MXD 宿主尚未验证。

SDCNetworkAttribute（`A2AB1FBA-AA5F-485E-97FE-79D0F5FF9984`）
也由上述 SDCPlugIn.dll 实现。RTTI 的 +0x18 表
`0x7dd94eb0` 给出 Load `0x7dc07f50`；入口将 short
减 1 后按无符号上限 3 比较，接受版本 1–4。
共同体依次读 long（`0x7dc07fa4`）、AfCore String
（`0x7dc07fb5`）、三个 long（`0x7dc07fcc`、
`0x7dc07fe8`、`0x7dc08004`）。版本 2 起在
`0x7dc0803d` 读有符号 long，只有值严格大于零才在
`0x7dc08061` 通过 LoadObject 读取一个 IArray 槽。
版本 3 起在 `0x7dc0808b` 再读 long，版本 4 在
`0x7dc080af` 追加最后一个 long。

IArray IID `AAFB54D9-AAF8-11D2-87F3-0000F8751720`
位于 `0x7dd95080`，由 esriSystem.olb 核对。
写侧在 `0x7dc07eb7` 写入存在标志，并在
`0x7dc07ec9` 将对象交给 SaveObject。SDC 内部还存在
SDCNetworkAttributeParameterArray，但其 RTTI 与 IArray
查询调用本身无法证明实际写入的类标识。SystemCore 的
通用 SystemCore Array 的 IPersistStream 查询结果见[容器探针](#容器模式写入通用-array-时的空槽)。

同模块 SDCNetworkAttributeParameter 的 CLSID
`86A33BB7-BC66-4DCD-84DE-CC4731307002` 由 GetClassID
`0x7dc048e0` 从 `0x7dd92b34` 复制。+0x18 表
`0x7dd94f84` 的 Load `0x7dc058c0` 接受版本 1–2，
读 String、long 和两个 AfCore 自由函数 Read(tagVARIANT*, IStream*)，
版本 2 再读 long。该类与 IArray 中实际持久化元素的关系、
数组的具体类标识和真实 SDC MXD 样本仍待确认。

Rust 的 INetworkAttribute 分派已接入 SDCNetworkAttribute
版本 1–4。非正参数标志跳过槽。正标志按原生顺序读对象头，
可消费空引用及下述 SDC 参数数组，遇未知类返回 Unsupported，以免把未知体
误当成版本尾段。构造测试覆盖四个版本、带符号标志、空引用、
未知类与逐字节截断。非空数组的取证和构造验证见下。

SDC 内部参数数组的 +0x18 表虽有 `0x7dbeb560`，
该入口通过内部虚表 +0x38、+0x3c 初始化迭代游标，未调用
流读取接口。其 QI 的 `0x7dbebb73` 至 `0x7dbebb99`
命中 IPersistStream 或 IPersist 时返回对象 +0x10。
+0x10 表 `0x7dd92eb0` 的 GetClassID `0x7dbeb690`
从 `0x7dd932dc` 复制 `4FD7EF29-4842-41E2-8B24-04467A89221A`。
Load `0x7dbeb6f0` 读取有符号 short，拒绝大于 1 的值，
再在 `0x7dbeb746` 读有符号 long 计数。循环只在正数时
执行，每项经完整对象主虚表 +0x2c 调用读取方法
（`0x7dbeb78c`）。完整对象主表 `0x7dd92e5c` 的 +0x2c 指向
`0x7dbeb2b0`。它在 `0x7dbeb30b` 调用 LoadObject
请求 IUnknown，再由 `0x7dbeb32b` 查询 IUnknown 存入数组。
数组 QI `0x7dc06540` 经 `0x7dbebad0` 的
`0x7dbebad7` 比对 IArray，并在 `0x7dbebaf7` 返回
+0x18，确认它满足外层对象槽。

SDCNetworkAttributeParameter 的两个 Variant 使用 AfCore
导出 `0x68a7b9a0`。该入口直接读两字节 VARTYPE，
由 `0x68a7bab0` 分派，无 14 字节保留区。VT_BSTR
走 `0x68a7ba63` 的 BSTR 读取器，以 UTF-16 码元数为前缀。
VT_DISPATCH 和 VT_UNKNOWN 通过 `0x68a7ba7a` 调用
LoadObject，请求 IUnknown。Rust 已接入这个数组及已知参数类，
构造测试包括非空数组、BSTR、标量 Variant、对象回引、版本尾部
和逐字节截断。IArray 和 IUnknown 槽使用严格类分派，未知非空
对象会返回错误。仍未验证真实 SDC MXD 宿主。

#### 网络求值器记录的持久化边界

DENetworkDataset::Load `0x70fbc000` 中，
`0x70fbc3df`、`0x70fbc404` 是求值器记录的两个
LoadObject 调用，分别请求 IUID 和 IPropertySet。随后通过
IUID 虚表在 `0x70fbc478` 取得用于创建的 GUID。
`0x70fbc495` 调用辅助函数 `0x70fc6ca0`；该函数
在 `0x70fc6cc9` 调 AfCreateInstance，请求 IUnknown，
在 `0x70fc6cdc` 调 OleRun，再在 `0x70fc6cf6`
查询 `BD8ECCEF-092D-43DD-80DC-04684BA60D60`。
esriGeoDatabase.olb 将该 IID 定名为 INetworkEvaluatorSetup。
整个创建辅助函数无 IStream 参数。返回后 `0x70fbc4b1`
把刚读取的 IPropertySet 交给该接口 +0x10。
求值器由 GUID 实例化，记录的流边界止于属性集对象。

Save `0x70fbcb10` 对称地在 `0x70fbd172` 至
`0x70fbd1bd` 写四个 long，随后在 `0x70fbd1da`、
`0x70fbd1f1` 分别写 IUID 和 IPropertySet。类型库枚举的
INetworkEvaluatorSetup 实现包括 NetworkConstantEvaluator、
NetworkFieldEvaluator、NetworkScriptEvaluator、
NetworkGlobalTurnDelayEvaluator、NetworkFunctionEvaluator 和
NetworkEdgeTrafficEvaluator。这些类标识在该记录中由
IUID 表示。已有读取器保留 IUID 与属性集，属性集中的
Variant 继续走通用分派。仍需样本核对六种求值器的配置值
和其中实际出现的非空 Variant 对象类。

配置写侧可从六个类的主 QI 对照 IID 常量 `0x711945d8`，
定位实际 INetworkEvaluatorSetup 表。Load 在上文调用表
+0x10 导入配置。表 +0x14 的导出入口构造 IPropertySet，
以下列出已在原生指令及 PE UTF-16 常量复核的部分字段。

| 求值器 | 接口表 | 配置导出 | 已核对的部分键 |
| --- | --- | --- | --- |
| Constant | `0x71194524` | `0x71004210` | Version、ConstantValue |
| Field | `0x71198de4` | `0x71081950` | VBScript、Version、Expression |
| Script | `0x7119a7bc` | `0x710971a0` | VBScript、Version、Expression |
| GlobalTurnDelay | `0x71199f28` | `0x710915e0` | Version、MaxStraightTurnDeflectionAngle、MaxReverseTurnDeflectionAngle |
| Function | `0x711998e0` | `0x7108e5b0` | Version、Arg1AttributeNameOrConstantValue、Operator |
| EdgeTraffic | `0x71198a34` | `0x7107fea0` | Version、WeekdayFallbackAttributeName、WeekendFallbackAttributeName |

前五类 QI 返回对象 +0x14；EdgeTraffic 的 QI
`0x7107ea30` 返回 +0x20。Version 调用点可见 Variant
short 赋值，例如 Constant 的 `0x71004255`。Field 与 Script
构造 Expression 属性时均调用导入槽 `0x71189cc0` 分配 BSTR。
EdgeTraffic 的两个 FallbackAttributeName 也走该槽。
Constant 的配置导出包含从对象成员取值的路径，仍需复核
该 Variant 的全部初始化来源。Function 的混合属性名/常量
分支及其余配置键仍待追踪。上表只证明列出的入口和键，
非空对象值的覆盖仍待取证，暂无实际 MXD 宿主验证。

Constant 的配置导入 `0x71004350` 在 `0x710043d8`
要求 Version 值为 1，在 `0x7100442d` 直接从属性集读取
ConstantValue 到 Setup 接口指针 +0x14 的 Variant。
配置导出 `0x710042ba`、`0x710042c9` 复制该 Variant，
在 `0x71004302` 传给 IPropertySet 的设置槽。这条往返
路径未检查 ConstantValue 的 VARTYPE。另一个 Setup 方法
`0x71003ed0` 读取网络属性类型，并在 `0x71003f34` 至
`0x71003f6e` 按类型转为 VT_I4、VT_R4、VT_R8 或
VT_BOOL。该类型归一化的调用顺序尚不能推广到所有保存路径。

Function 的配置导入 `0x7108e7e0` 同样要求 Version 1。
`0x7108e8b4` 读取 Arg1AttributeNameOrConstantValue，
`0x7108e900` 读取 Operator，随后 `0x7108e94e`
检查 Operator 的 VARTYPE 为 VT_BSTR，再在 `0x7108e98b`
读取第二个操作数。两个操作数沿属性集接口直接传入和传出，
导出写点分别为 `0x7108e6a0`、`0x7108e793`。
Operator 导出在 `0x7108e6c7` 显式设置 VT_BSTR。
因此通用属性集解析须保留操作数的原始 Variant 类型。
以上往返路径允许保留 Variant 本身，但没有给出某个对象
CLSID 实际进入配置的证据。仍需样本或运行取证。

##### Constant 和 Function 的操作数类型门

复核 `GdbNetwork.dll` 10.1.0.3035 的接口表及 OLEAUT32
导入表。Constant 的配置接口表 `0x71194524` 在 +0x0c
指向 `0x71003ed0`，其转换分支在 `0x71003f6e` 调
VariantChangeType（OLEAUT32 序号 12）。Constant 还有独立的
值设置槽，表 `0x7119455c` 的 +0x0c 指向 `0x71004490`，
在 `0x710044ab` 直接调用 VariantCopy（序号 10）复制
传入值，中间没有 VARTYPE 或 CLSID 检查。配置导出可以
直接复制该成员，因此标量归一化不能作为流格式的限制。

Function 的两个操作数设置函数 `0x7108e9f0` 和
`0x7108ead0` 均只接受 VARTYPE 2–5 和 8（I2、I4、R4、
R8、BSTR），通过检查后于 `0x7108ea1e` 和
`0x7108eafe` 调 VariantCopy。配置导入则绕过这些设置
函数，分别于 `0x7108e8b4` 和 `0x7108e98b` 直接将
属性集的值读入 Setup 接口指针 +0x14 和 +0x34。
两种入口的类型门不同，共享 Variant 解析仍需保留
原值和对象键。这里确认的是原生入口的约束，尚无证据
确定真实 MXD 中通过这些路径保存的对象实例。

##### GlobalTurnDelay 的类别对象值

对介质中的 `GdbNetwork.dll` 用 `winedump` 校验 PE 版本资源
（FileVersion 与 ProductVersion 均为 10.1.0.3035，映像基址
`0x70f80000`），再用 `objdump` 对照指令、导入表和 UTF-16 常量。
GlobalTurnDelay 导出方法在 `0x7109192d` 取得 Setup 接口指针
+0x64 的类别对象成员，随后在 `0x71091966` 调 `0x71094900`
做内存流往返。成功分支在 `0x710919ce` 调 AfCore
`Variant::Variant(IUnknown*)`，并以
`NetworkGlobalTurnDelayCategories` 为键传入属性集。这是可进入
配置的非空 `VT_UNKNOWN` 写入路径。

往返辅助函数先查询 IPersistStream，失败时尝试 IID
`67a4d651-69e0-11d2-8500-0000f875b9c6`，两个接口皆不可用时
返回 `E_INVALIDARG`。成功时在 `0x710949ed` 创建内存
ObjectStream，在 `0x71094a30` 调 SaveObject，复位后在
`0x71094a8b` 调 LoadObject 请求 IUnknown。属性集中保存的是
该往返产生的对象。

导入侧在 `0x71091f85` 读取同名属性，`0x71091fbc` 要求
`VT_UNKNOWN`，`0x71092026` 再走内存流往返。随后
`0x710920bd` 调 `0x71094680`，查询
`d8bbd13a-5865-4414-9729-7624ef09cd1e` 并更新 Setup 接口
+0x64 的成员。该 IID 在 RTTI 标识为
`NetworkGlobalTurnDelayCategories` 的主 QI `0x7115ad40`
中匹配。该类的 IPersistStream 表为 `0x711a3b30`，
GetClassID `0x7115a900` 返回
`776aecf6-277b-4e25-9cca-45edf7cc9dc7`。

| 对象 | Load / Save | 流布局 |
| --- | --- | --- |
| NetworkGlobalTurnDelayCategories | `0x7115a960` / `0x7115aa30` | 有符号 i16 版本（Load 接受 ≤1，Save 写 1）、有符号 i32 数量、正数时逐条读子对象 |
| NetworkGlobalTurnDelayCategory | `0x710907b0` / `0x71090870` | i16 版本 1、f64、四个 i32（通过 AfStreamRead 的 long 重载） |

子项的 XML 写入 `0x71090430` 使用完整对象 +0x1c 的
接口视图。对照初始化指令 `0x71184930–0x711849ba` 为
五个键分配的字符串，以及二进制 Load 的成员地址，可定名
五个标量。类别值的枚举范围仍保留原始有符号整数。

| 流内顺序 | 完整对象偏移 | XML 键 | 二进制读取 |
| --- | --- | --- | --- |
| 1 | +0x38 | Seconds | `0x710907f1` |
| 2 | +0x28 | AngleCategory | `0x7109080e` |
| 3 | +0x2c | FromRoadCategory | `0x71090820` |
| 4 | +0x30 | ToRoadCategory | `0x71090832` |
| 5 | +0x34 | CrossRoadCategory | `0x71090844` |

用 `winedump` 核对同介质的
`ESRI.ArcGIS.Geodatabase.dll` 版本资源为 10.1.0.3035。
`ilspycmd` 导出的 `INetworkGlobalTurnDelayCategory` IID
与原生类别接口一致。其参数类型与枚举值如下。

| 类型 | 枚举值 |
| --- | --- |
| `esriNetworkTurnAngleCategory` | 0 Straight、1 Reverse、2 Right、3 Left |
| `esriNetworkRoadCategory` | 0 None、1 Local、2 Secondary、4 Primary、6 Major、7 Any |

原生 Initialize `0x710902b0` 限制转角为 0–3，
驶入与驶出道路均只允许 1、2、4。交叉道路通过
`0x710903b8` 跳转表和 `0x710903c0` 索引表允许
0、1、2、4、6、7。相比之下，二进制 Load
`0x710907b0` 通过版本门后直接读取四个 LONG，仅检查
各次读取的 HRESULT。共享 Variant 读取器保留这些位置的
任意 i32，和原生二进制 Load 一致。

集合在 `0x7115a9fc` 和 `0x7115aaa8` 调主表的读写子项
方法。子项分别经 `0x7115a53b` 的 LoadObject 和 `0x7115a4a7`
的 SaveObject 读写。LoadObject 请求 IUnknown，然后
`0x7115a55b` 查询子项 IID
`a67bf724-a607-4820-b8e4-7017a398066c`。此 IID 命中 RTTI
标识为 `NetworkGlobalTurnDelayCategory` 的主 QI
`0x710901c0`。其 IPersistStream 表 `0x71199ac4` 的
GetClassID 转到 `0x71090770`，返回
`615c84ce-a6c5-4ada-ad2e-a478350c009b`。共享 Variant 分派已接入这两个类。构造 PropertySet 复用
同一对象表，验证子项同键回引及集合边界。对逐字节截断、空子项、
未知子项类及子项未来版本，Variant 读取回滚游标和引用表。
尚未在真实 MXD 中验证，也未进行 ArcMap / QGIS 人工检查。
Constant 和 Function 操作数中的实际对象实例仍待宿主取证。

DENetworkDataset v1–v4 的构造回归也将这个非空 VT_UNKNOWN
放入求值器记录的配置 IPropertySet。测试走 IDataElement 和
IGPValue 两条入口，核对属性名、集合子项、键登记、对象终点与
截断错误。字节布局沿用上述 GdbNetwork.dll 10.1.0.3035 写侧
证据，目前仍缺真实求值器宿主。


同一轮补齐下列配置键的常量地址。表中的地址为导出方法引用
键名的指令地址。

| 求值器 | 补充配置键 |
| --- | --- |
| Field | PreLogic `0x71081b09`、Language `0x71081b9c` |
| Script | PreLogic `0x71097359`、Language `0x710973ec` |
| GlobalTurnDelay | UseCustomRoadCategoryRanges `0x7109178f`、CustomPrimaryRoadCategoryMaxValue `0x71091804`、CustomSecondaryRoadCategoryMaxValue `0x71091877`、DefaultSeconds `0x710918e3` |
| Function | Arg2ParameterNameOrConstantValue `0x7108e75f` |
| EdgeTraffic | TimeNeutralAttributeName `0x71080096` |

##### 配置导出的标量分支

对介质 PE 的 GdbNetwork.dll 用 `winedump` 复核文件与产品版本
10.1.0.3035，SHA-256 为
`36b1fcd7ea5951aea6c53e03855993a2fcbb2b78c3e8b068642a890c44a0995c`。
以下调用点和 Variant 标签来自 `objdump`，构造参数类型用 PE
导入表校验。

| 求值器 | 写入配置属性的类型 | 指令锚点 |
| --- | --- | --- |
| Field | Version 为 VT_I2（1 或 2），Expression、PreLogic、Language 为 VT_BSTR | `0x710819b1`、`0x710819e8`；三处字符串分配为 `0x71081a61`、`0x71081ae9`、`0x71081b7c` |
| Script | 同 Field | Version 分支汇合于 `0x7109723d`；三处字符串分配为 `0x710972b1`、`0x71097339`、`0x710973cc` |
| EdgeTraffic | Version 为 short 1，其余三个属性名均为 VT_BSTR | `0x7107fee3`；字符串分配为 `0x7107ff66`、`0x7107ffee`、`0x71080076` |
| GlobalTurnDelay | Version 为 short 1，自定义开关为 VT_BOOL，四项角度及范围为 long 构造，默认秒数为 double 构造 | `0x71091623`、`0x71091771`；long 构造为 `0x71091692`、`0x710916ff`、`0x710917eb`、`0x71091858`，double 构造为 `0x710918ca` |

Field 与 Script 在配置版本小于 2 时跳过 Language。
这三种纯标量导出入口中没有对象值构造；GlobalTurnDelay 的
非空对象构造已由上节的类别集合路径覆盖。Constant 与 Function
继续保留未限定的 Variant 路径，实际对象 CLSID 和真实 MXD 宿主
仍待取证。

##### 全六类导入/导出与 IID 穷举复核（2027-01-02）

复核 GdbNetwork.dll 10.1.0.3035（SHA-256
`36b1fcd7ea5951aea6c53e03855993a2fcbb2b78c3e8b068642a890c44a0995c`）
中 `INetworkEvaluatorSetup` IID
`BD8ECCEF-092D-43DD-80DC-04684BA60D60` 的全部引用：
`GdbNetwork.dll` 在 `0x711945d8` 处有 20 处引用，全部归属于已知六类
（Constant、Field、Script、GlobalTurnDelay、Function、EdgeTraffic）
及错误报告辅助函数 `0x7101a7a8`（压入错误码 `0x80042270`）；
同版 `GdbCore.dll` 与 `GpObjects.dll` 均无此 IID 引用。

对六类的导入（`+0x10`）与导出（`+0x14`）槽位逐一反汇编复核：

| 求值器 | 导入 (`+0x10`) | 导出 (`+0x14`) | 非空 `VT_UNKNOWN` / `VT_DISPATCH` |
| --- | --- | --- | --- |
| Field | `0x71081c30`（与 Script 共用） | `0x71081950` | 无。仅 `Version`（`VT_I2` ≤ 2）、`Language`（`VT_BSTR`，`VBScript`/`Python`）、`Expression` 与 `PreLogic`（直接传入 `+0x0c` 的 `BSTR` 槽） |
| Script | `0x71081c30` | `0x710971a0` | 同 Field |
| EdgeTraffic | `0x71080120` | `0x7107fea0` | 无。仅 `Version`（`VT_I2` == 1）及三个回退属性名（均在 `0x71080255`/`0x710802ef`/`0x71080361` 检查 `VT_BSTR`） |
| GlobalTurnDelay | `0x71091aa0` | `0x710915e0` | 仅 `NetworkGlobalTurnDelayCategories`（`0x71091fbc` 检查 `VT_UNKNOWN` `0x0d`），对应集合与子项均已接入 `object_dispatch.rs` |
| Constant | `0x71004350` | `0x71004210` | `ConstantValue` 无 `VARTYPE`/CLSID 检查，静态不可穷举 |
| Function | `0x7108e7e0` | `0x7108e5b0` | `Arg1AttributeNameOrConstantValue`、`Arg2ParameterNameOrConstantValue` 导入无 `VARTYPE`/CLSID 检查（`Operator` 限 `VT_BSTR`）；独立 setter 限 `VARTYPE` 2–5、8 |

结论：共享 Variant 分派 `read_variant_object_body_10_1` 不缺任何
`GdbNetwork.dll` 硬编码的网络求值器配置对象类，本轮无需改动 Rust
解析代码。`Constant` 与 `Function` 的实际非空对象实例仍待真实
MXD 宿主或运行取证。未做 ArcMap/QGIS 人工验收。

本地宿主筛查按 Windows 磁盘字节序查找 DENetworkDataset、
SDCNetworkAttribute、SDCNetworkAttributeParameterArray、
NetworkConstantEvaluator 和 NetworkFunctionEvaluator 的完整
16 字节类标识。ArcMap 10.1 介质已提取的 132 条流、
10.8 介质的 136 条流，以及本地 71 个 MXD/MXT 中用
`mxd2qgz extract` 成功读取的 138 条流均无命中。
范围为 `/Maps` 和 `/PageLayout`，三组输入可能重叠。
该结果只用于排除这些流作为明文类标识的取证来源，
不覆盖其他流、间接表示或包裹数据，也没有进行 ArcMap 人工检查。

##### 标量 GPValue 回引的 IName 校验

同版 GpObjects.dll 的 GPLong、GPBoolean、GPString 和 GPDouble
主 QI 分别位于 `0x74708a90`、`0x74702720`、`0x747034d0`
和 `0x74705370`。按 RTTI 主表与各入口比较的 IID 核对，
均无 IName，未命中时交给基类分派 `0x74786fe0`。共享名称
槽按已登记原对象拒绝这四类。构造回归通过伪装成 GPDataTypeName
的回引头引用字符串和整数对象，验证多值类型槽与宿主引用表
回滚。其他 IName 实现及实档人工验收仍待核对。

同摘要 GpObjects.dll 的 GPDate、GPLinearUnit、GPVariant、
GPEncryptedString、GPRandomNumberGenerator 和 GPValueTable
主 QI 依次为 `0x74704370`、`0x746ea010`、`0x74758040`、
`0x746bf160`、`0x746f4bf0`、`0x74755490`。六个入口
均未比较 IName IID，最终落到相同 GPValue 基类分派。
共享 IName 槽因此按登记类拒绝这些回引。构造用例覆盖书签
名称槽和 GPMultiValue 类型槽，核对失败后的游标及引用表。
未核对的 IName 实现及实档人工验收仍待补充。

10.1.0.3035 的 GPArealUnit 主表 `0x747a9c20` 指向
GpObjects.dll 的 QI `0x74694bc0`，未匹配时交给
`0x74786fe0`。GPSATopoFeatures 主表 `0x74931670` 指向
GPSACore.dll 的 QI `0x748f7db0`，未匹配时进入 `0x7491fa40`，
该分派未匹配时在 `0x7491fb32` 返回 E_NOINTERFACE。
以 objdump 核对两条路径的 IID 比较，均无 GPMultiValue 请求的
IName `4BA33331-D55F-11D1-8882-0000F877762D`。共享名称槽
按登记类拒绝这两类回引，构造测试核对游标和引用表回滚。
ArcMap/QGIS 人工验收仍待验证。

#### GPCompositeDataTypeName

同摘要的 GpObjects.dll 10.1.0.3035 中，RTTI 定位的主表
`0x747ab000` 指向 QI `0x7469fed0`，依次识别 IName、IGPName
及 IGPDataTypeName。+0x24 持久化表 `0x747ab0cc` 的 GetClassID
`0x746a03e0` 从 `0x747aaee8` 返回
`409F1684-A968-43ED-9C7A-747B6E66CADD`。对象创建点
`0x7469fb4b` 复用同一 CLSID。

Load `0x746a04a0` 读取 16 位版本但未比较该值，随后读取
有符号 32 位计数，非正数跳过循环。每个成员在 `0x746a051c`
按 IGPDataTypeName `DF228952-8E0A-408E-9873-CE8341EF7D57`
读取对象。Save `0x746a0560` 对称写出版本 1、计数和成员。
Rust 在共享名称槽中保留版本、原始计数、成员类型及回引。
构造书签经 GPMultiValue 实际类型槽覆盖内嵌成员、回引、
后继记录和截断回滚。真实 MXD 宿主与 ArcMap/QGIS 人工验收待查。

#### GPMultiValue 实档中的类型名称

在同一批 246 份文件的 3,447 条流中，以 GPMultiValue
CLSID 检出 60 个候选。各处均能在 CLSID 后或再过四字节的位置
对位两个版本 short 1 和 GPValue 的第三个 short。按 10.1 Load
顺序检查紧邻的类型名称 CLSID，59 处为 GPDataTypeName，
1 处为 GPCompositeDataTypeName，两类均已接入。

后者在 10.8 Spatial Analyst Tools.tbx（摘要前缀
`3ce5bd0fb962`）的 /Tool165。多值对象头位于 `0x436`，
类型名称位于 `0x44c`，其体版本为 1、成员计数为 2，
首个成员为 GPDataTypeName。这里是无键前缀的局部对位，
还需完整工具箱宿主确认边界。其他名称实现与
ArcMap/QGIS 人工验收仍待核对。

以当前 Rust 共享值读取器从 15 处带键前缀分别起读。
8 处使用空引用表即可完整消费，其中 5 处无成员、3 处各一项。
其余 7 处均已读过 GPDataTypeName，随后在 MdVariable 成员期间
出现异常版本字。将这七个起点与上文确认的外层 MdVariable
回引案例对位，分别位于这些外层变量的多值槽。外层探针在补读对应前置定义后均读过该列表。
样本里的这批带键候选未发现额外类型名称类。
无键工具箱父记录及 ArcMap/QGIS 人工验收仍待核对。

##### 非空 IName 清单闭合边界

GPMultiValue::Load 在类型槽请求 IName，随后调用 `IName::Open` 并只保留
DataType 接口查询成功的成员；Save 则从内部 DataType 取 FullName 并保存。
因此该槽可出现的磁盘类由 DataType 工厂的 FullName 产物决定。已核对的
19 个 Desktop 类型库公开工厂均返回现有分派中的 GPDataTypeName 或其已接入
派生类；10.1 原生 `GPDataType::get_FullName` 使用实例 `+0x2c` 的工厂
CLSID 经 `IGPDataTypeFactory` 取 IName，未发现另一组公开 IName 持久化类。

对 246 份本地文件的 3,447 条流扫描得到 60 个 GPMultiValue 候选，类型槽
只有 59 个 GPDataTypeName 和 1 个 GPCompositeDataTypeName，均已有读取器；
15 个带键起点的完整试读也未出现额外类。第三方或运行期注册的工厂仍可能
返回未公开名称，这不是静态清单可覆盖的范围。由此，公开可确认的非空
IName 实现已闭合，ArcMap 运行取证与人工验收仍待补。

#### GPGraphDataTableTypeName

同摘要的 GpObjects.dll 10.1.0.3035 中，RTTI 主表
`0x747b065c` 的 QI `0x746e32d0` 接受 IName、IGPName
及 IGPDataTypeName。持久化表 `0x747b0714` 经导入跳板
转到同版 GeoprocessingLib.dll 的 GPDataTableTypeNameBase。
GetClassID 从 `0x71d1b330` 经内部接口转到主表 +0x14
的 `0x746e2f70`，返回 `0x747b0c30` 的
`6B4F4815-00B3-4B5F-BA22-E763952273E5`。传到基类构造器
的 `0x747ad008` GUID 属于工厂字段。

基类 Load `0x71d1b3b0` 检查有符号 short 版本上限 1，
再通过 AfCore String::Read 连读四个字符串，最后在
`0x71d1b442` 按 IUID 读对象。Save `0x71d1b4a0` 写出
相同的字段顺序。构造用例覆盖多值类型槽内嵌对象、非空
IUID、后续记录、回引和截断回滚。真实 MXD 宿主和
ArcMap/QGIS 人工验收待查。

#### GPSAGeoDataTypeName

同摘要的 GpRasterFunctions.dll 10.1.0.3035 中，RTTI 主表
`0x748aa22c` 的 QI `0x748974c0` 分别返回 IName、IGPName
与 IGPDataTypeName。持久化表 `0x748aa2ec` 的 GetClassID
`0x748972f0` 返回 `49AF74E6-6A05-4974-BC0B-D44FE8C35FDF`，
`0x7488fb7b` 使用同一 CLSID 创建实例。

Load `0x74897860` 检查有符号 short 上限 2。v2 在
`0x748978da` 请求 `C20FA807-C504-446C-8279-39A9170C8FFE`，
10.1 esriGeoprocessing 类型库将其定名为 IGPSAGeoDataDomain。
旧版读取有符号 LONG 计数，非正数跳过循环，在 `0x74897924`
逐项请求 IGPDataTypeName，原生读取后不保留旧成员数组。
Save `0x74897940` 写 v2 和域对象。读取器保留旧成员原始计数
和对象回引，v2 复用 GPSAGeoDataDomain 的读取器。
构造书签覆盖 v0–v2、回引、错误域类及截断回滚。
真实宿主和 ArcMap/QGIS 人工验收待查。

#### GPInMemoryToolboxName

GpToolbox.dll 10.1.0.3035 的 SHA-256 为
`5b4d72153eb8757a910c1aae3428389ad5c26c036fd0fb1d672fef76b5010225`。
RTTI 主表 `0x74ff5720` 的 QI `0x74f723a0` 接受 IName，
在 `0x74f724fe` 返回 +0x20 的 IPersistStream 视图。
其虚表 `0x74ff57cc` 中 GetClassID `0x74f72870`
返回 `DA1E6FE3-78FA-4960-A8F4-E3120DFF9DFB`。
Load `0x74f728b0` 检查有符号 short 上限 1，再经
`0x74f728fa` 调用 AfCore ReadString 读取一个 BSTR。
Save `0x74f72920` 对称写出版本和名称。构造书签验证
GPMultiValue 的共享 IName 槽、回引及截断回滚。
该类在真实 MXD 中的出现位置与 ArcMap/QGIS 人工验收待查。

另在 GpCoreFunctions.dll 10.1.0.3035（SHA-256
`7048e718213b98fceae3f57267fcaa52d000287bcd94de42a5d32c27a0dee381`）
核对 GPBuildCoverageFeatureClassName。RTTI 主表 `0x73fc7b14`
的 QI `0x73506750` 仅匹配 `0x73fc7bfc` 与 `0x73fc7c0c`
的类专用 IID，未匹配交给 `0x7390f310`。基类也无 IName
与 IPersistStream，未匹配时返回 E_NOINTERFACE。

#### GPToolName

同摘要的 GpToolbox.dll 10.1.0.3035 中，RTTI 主表
`0x74ffa6c4` 的 QI `0x74fcdfe0` 返回 IName 与 IPersistStream
视图。持久化表 `0x74ffa7bc` 的 GetClassID `0x74fcdab0`
返回 `17E32382-8D63-4438-BBAF-D3C3A66918B0`。

Load `0x74fcefc0` 检查有符号 short 上限 3，随后读取四个
AfCore BSTR、LONG、IName 和 IUID。版本小于 2 时在
`0x74fcf137 / 0x74fcf1a0` 另读两个 IUID，原生装载后释放。
之后读取 LONG，v3 在 `0x74fcf21d` 读取 AfCore String。
Rust 保留旧 IUID 槽、标量与名称。构造书签覆盖 v0–v3、
嵌套工具箱、IUID 回引和截断回滚。标量业务语义及真实 MXD
宿主与 ArcMap/QGIS 人工验收待查。

#### GPToolboxName

同摘要的 GpToolbox.dll 10.1.0.3035 中，RTTI 主表
`0x74ff9e90` 的 QI `0x74fc8350` 接受 IName，IPersistStream
视图在 +0x24。表 `0x74ff9f58` 的 GetClassID `0x74fc8160`
返回 `FDF8DEB2-EB91-479D-A410-854BA8EF6349`。
Load `0x74fc8b40` 检查有符号 short 上限 3，然后读取 BSTR，
v2 起在 `0x74fc8bc1` 读 LONG，v3 之前在 `0x74fc8bec`
另读 BSTR，最后在 `0x74fc8c14` 请求 IWorkspaceName。
其后是路径解析和工作空间恢复逻辑。Save `0x74fc9160`
写出 v3 的 BSTR、LONG 和工作空间对象。

构造书签覆盖 v0–v3、非空 WorkspaceName、错误接口类和
逐字节截断回滚。其余 IWorkspaceName 类的宿主、真实 MXD
及 ArcMap/QGIS 人工验收待查。

#### GPPythonToolboxName

同摘要的 GpToolbox.dll 10.1.0.3035 中，RTTI 主表
`0x74ff6a48` 的 QI `0x74f866f0` 接受 IName，IPersistStream
视图在 +0x24。持久化表 `0x74ff6b0c` 的 GetClassID
`0x74f86dd0` 返回 `FD545954-8CE2-4BE0-875B-12E84B80B252`。
Load `0x74f86e30` 检查有符号 short 上限 1，在
`0x74f86e7e` 读取 BSTR，随后于 `0x74f86e9c`
以 `FADD975C-E36F-11D1-AA81-00C04FA33A15` 请求
IWorkspaceName。后续虚调用使用读取后的名称对象。
Save `0x74f86ed0` 按相同顺序写出版本、BSTR 和对象。

读取器复用工具箱的 IWorkspaceName 槽。构造书签验证已登记
工作空间回引、错误接口回引及截断回滚。真实 MXD 宿主及
ArcMap/QGIS 人工验收待查。

#### GPServerToolboxName

同摘要的 GpToolbox.dll 10.1.0.3035 中，RTTI 主表
`0x74ff8394` 的 QI `0x74fab490` 接受 IName，IPersistStream
视图在 +0x24。表 `0x74ff8478` 中 GetClassID `0x74fab110`
返回 `8FEE5E91-D687-41BF-8599-6C9B363E934F`。
Load `0x74fabad0` 检查有符号 short 上限 3，随后读取 BSTR。
v2 起从 `0x74fabb7d` 到 `0x74fabbbe` 连读四个 AfCore String，
在 `0x74fabc6b` 读第五个。v3 在第四个字符串之后调用
Encrypt::FromString 和 DecryptString 处理内存中的文本，
这些调用不消费 IStream。Save `0x74fabcb0` 对应这两处版本门。
Rust 保留原始字符串，不处理连接凭据。构造书签验证 v0–v3、
后继字段及截断回滚。真实 MXD 宿主与 ArcMap/QGIS 人工验收待查。

#### GPServerToolName

同摘要的 GpToolbox.dll 10.1.0.3035 中，RTTI 主表
`0x74ff85bc` 的 QI `0x74fac570` 接受 IName 与 IPersistStream。
+0x1c 持久化表 `0x74ff8658` 的 GetClassID `0x74facd00`
返回 `4FE00B96-9FEF-41AF-9ED6-9CCD470085D3`。
Load `0x74facd40` 检查有符号 short 上限 2。流内顺序为
四个 AfCore BSTR、LONG、IName（`0x74face6d`）、
IUID（`0x74face97`）、LONG、五个 BSTR、short、末尾 BSTR。
`0x74fad047` 的 v2 分支处理第四个连接 BSTR 的内存值，
不再读取流。末尾两次读调用位于 `0x74fad0f8` 和
`0x74fad15f`。构造书签覆盖 v0–v2、非空服务器工具箱名称、
后继字段边界及截断回滚。真实 MXD 宿主与 ArcMap/QGIS 人工验收待查。

#### GPDragDropObjectName

ToolboxExt.dll 10.1.0.3035 的 SHA-256 为
`c9ea023ba870ad570a60007ee1e7e6b7be8d79bdfd4082d1d07f001ce1cdaaa9`。
RTTI 主表 `0x1016f02c` 的 QI `0x10115e30` 接受 IName，
并将 IPersistStream 查询映射至 +0x18。持久化表 `0x1016efc8`
的 GetClassID `0x101160b0` 返回
`D79A613B-87F6-4326-A4CF-6463CCEC34CA`。构造初始化在
`0x10115dcb` 设置版本上限 1。Load `0x10116100` 读有符号
short 并比较该上限，随后在 `0x10116193` 以 IUnknown IID
读取对象。Save `0x101161c0` 对称写出版本和对象。

读取器复用 LocatorWorkspaceName 已支持的持久化 IUnknown 子集。
构造书签覆盖 UID 子对象、后继字段及截断回滚。真实拖放生成的
子类分布、MXD 宿主和 ArcMap/QGIS 人工验收待查。

##### 拖放名称的模型进程来源

同版 ToolboxExt.dll 的一条创建路径在 `0x100e6943` 调用
`0x100f2710` 取得对象，随后在 `0x100e695b` 创建
GPDragDropObjectName，并于 `0x100e699e` 通过 +0x10 的
接口槽传入取得的对象。该槽对应 `0x10116050`，替换对象
+0x20 的成员。Save `0x1011620c` 写出该成员。
取对象的辅助函数在 `0x100f27be` 传入
`890D0DD1-0F70-4235-9D01-09DE87EC949C` 执行 QI，
10.1 esriGeoprocessing 类型库将其定名为 IMdProcess。
这是模型进程分支的静态证据，函数还有回退路径。

MdObjects.dll 10.1.0.3035 的 SHA-256 为
`4184aa3908adf816e82c33b76d5835516c84c0393c01a8e06b1cfe3b9dce3099`。
MdProcess 的 QI `0x7a139ac0` 首先比较该 IID。其持久化表
`0x7a15ca20` 的 GetClassID `0x7a1396a0` 返回
`3ADA678C-034D-497C-B893-7ED9E40CA9D0`。Load
`0x7a13bf90` 检查有符号 short 上限 4，先调用
`0x7a1285f0`，随后于 `0x7a13c023` 读取 IName。
拖放名称的流内子对象没有外层体长，需要继续追踪 MdProcess
基类和后继字段，才能确定下一个对象边界。现有有界进程载荷
的保留逻辑见 [GPGroupLayer 取证](mxd-luna-deep-layer-masking-20261118.md)。
真实拖放载荷、回退分支对应的具体类和 ArcMap 人工检查待验证。

MdProcess 的内联流布局续查如下。地址仍为同摘要 MdObjects.dll。
其中接口名称由 10.1 类型库及前文 IGPValue 取证核对。

| 顺序 | 原生读取边界 |
| --- | --- |
| 外层版本 | `0x7a13bfe1` 读有符号 short，上限 4。 |
| 基类 | `0x7a1285f0` 读取独立的有符号版本 short，上限 3，然后读取 LONG、AfCore BSTR、三个 short。基类 v2 起于 `0x7a1286b4` 请求 IID `0696AA9D-C26B-4A3E-89B7-3763EA11F16C`，v3 起于 `0x7a1286d7` 另读 short。 |
| 工具名称 | `0x7a13c023` 请求 IName。之后至参数计数前的虚调用涉及名称对象和路径解析，未见额外 IStream 参数。 |
| 参数 | `0x7a13c22e` 读有符号 int32 计数，`0x7a13c26a` 每项请求 IMdParameter `9411CD59-50B7-4852-8DFF-A0C33F622216`。 |
| 环境 | 外层 v2 起于 `0x7a13c303` 请求 IGPEnvironmentManager `91C2EDF4-6E2C-43F5-B526-E1A94F6615AA`。 |
| 值 | 外层 v3 于 `0x7a13c358` 读取单个 IGPValue。v4 于 `0x7a13c49a` 读取有符号 LONG 计数，非正数跳过循环，正数逐项在 `0x7a13c4f6` 请求 IGPValue。 |

还须核实基类 v2 子槽、参数和环境管理器的具体持久化类与边界，
以及值数组后的辅助调用是否继续读取原流。以上布局尚未接入
读取器，未用 ArcMap 验证。

复核 `0x7a13c56e` 至成功返回的调用参数，两处主体辅助调用
`0x7a13f080 / 0x7a1405f0` 接收进程成员及对象视图，
后续为引用释放。Rust 已接入空基类子槽、非正参数计数、空环境槽
的对象，并复用 IName、IGPValue 读取。构造书签覆盖外层 v0–v4、
基类 v3、整数值、后继字段和截断回滚。非空基类、参数及环境对象
仍待接入。在同版 PE 中已定位 MdParameter 的持久化读取候选
`0x7a137cc0`，以及 GeoProcessor.dll 的 GPEnvironmentManager
主表 `0x71f7d0f0`。真实 MXD 与 ArcMap/QGIS 验收待查。

##### 模型进程参数列表的双接口检查

同版 MdObjects.dll 的参数循环在 `0x7a13c26a` 请求
IMdParameter。即使 LoadObject 返回成功，也在
`0x7a13c287 → 0x7a144eb3 → 0x7a1452d1` 对非空结果
查询 `IGPParameter`（IID `40EF6D06-4E62-4B3D-98E6-85F7A0607730`）。
MdParameter 的主 QI 在 `0x7a1379e7` 比对同一个 IID。
两个指针中任一为空时，Load 都在 `0x7a13c3df`
进入清理并返回 E_FAIL。现有读取器仅接受已确认的
MdParameter 新对象及其登记类回引。拖放书签回归另外
验证正数列表中的空对象会使外层游标与引用表回滚，
以及原生有符号版本门接受 -1 且不读取后增槽。
其他持久化实现及真实 MXD 仍待验证。

接口名由同介质 `ESRI.ArcGIS.Geoprocessing.dll` 10.1.0.3035
的 COM 互操作元数据确认。MdProcess 将参数交给
`0x7a13dcd0` 后，在 `0x7a13dd3a → 0x7a135ef8`
再次查询 IGPParameter，`0x7a13dd53` 调该接口的
+0x14，即 Direction getter。方向为 1 时，参数还会追加
到进程 +0x84 的数组，否则追加到 +0x70 的数组。
这些调用不接收原流，属于参数读取后的分类。

MdParameter 的 IGPParameter 表 `0x7a15c2b4` 的 +0x14
与 +0x1c 跳到 GeoprocessingLib.dll 10.1.0.3035 导出的
`GPParameterBase::get_Direction`（`0x71d73350`）与
`get_ParameterType`（`0x71d733b0`）。两者读取 getter
接收者 +0x20 与 +0x28。基类 Load 的持久化视图相差
0x0c，在 `0x71d74917` 与 `0x71d74992` 分别写入
+0x14、+0x1c，正对应两个 LONG。互操作程序集的
esriGPParameterDirection 枚举定义 0 为 Input、1 为 Output。
Rust 保留原有字段名和原始整数，回归用非枚举值验证读取后
仍保留原值。ArcMap/QGIS 人工验收尚未进行。

复查此前介质中同时显式包含两个 IID 的 DLL，仍为
MdObjects、ModelBuilder 和 MdDialog。参见下文的请求与实现
对照，其他运行期实现仍需独立证据。

##### 模型进程的工具名称槽

对同摘要 MdObjects.dll 10.1.0.3035 的 Load 使用 objdump 复核。
`0x7a13c023` 从输入流加载 IName，之后通过
`0x7a144ef0 → 0x7a1455c0` 查询
IGPToolName（`3CABEAAF-91A8-4C02-AA2F-95C9E01D1682`，
类型库 hreftype `0x5dc`）。查询成功时 `0x7a13c06d`
从该接口取对象，再经 `0x7a144f20 → 0x7a145670` 查询
IDatasetName，`0x7a13c0a8` 从其 +0x20 槽取工作空间名称。
该支路通过 CRT `_wfullpath`（`0x7a13c101`）处理路径。

无论 IGPToolName 查询结果如何，原 IName 非空时
`0x7a13c1b7` 都调用 Open，再由
`0x7a144f50 → 0x7a145720` 查询 IGPTool
（`252C58FD-4042-4628-A9D0-DE54C158BA55`，类型库
hreftype `0x708`）。这些运行期调用未收到原输入流。
参数计数的流读取从 `0x7a13c22e` 恢复。Save 在
`0x7a13c891` 通过 AfCore SaveObject 写出名称对象。
因此磁盘槽继续按 IName 分派，IGPToolName 用于路径处理，
不能把查询失败当成磁盘名称无效。

构造回归经拖放名称进入 MdProcess v4 的非空 GPToolName，
检查后继参数计数、值列表、书签标题及逐字节截断回滚。
其他 IName 类在该槽的原生写出、真实宿主及 ArcMap/QGIS
人工验收仍待验证。

进一步核对原生汇合点。`0x7a13c1b7` 调用 Open 后未检查
HRESULT，直接尝试将输出查询为 IGPTool。其后 `0x7a13c1dd`
的安装调用失败，或 +0x3c 未取得工具时，`0x7a13c206 →
0x7a144f80 → 0x7a1455c0` 再对原始名称查询 IGPToolName。
随后仍读取参数计数。构造回归使用 GPDataTypeName 验证 MdProcess
v3 的共享 IName 分派、后继参数计数和单值槽。该组合缺原生写出
实档，目标软件的 Open 输出仍未验证。

##### 模型进程的消息列表

FeatureDataElements.dll 10.1.0.3035 的 SHA-256 为
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`。
GPMessages 主 QI `0x6f62d760` 在 `0x6f62d799` 比较
MdProcess 基类请求的 IID，返回 +0x28。其 GetClassID
`0x6f62cb00` 返回 `6D59957C-EAD2-491B-963C-2C41FEB79C2F`。
Load `0x6f62eaa0` 检查有符号 short 上限 3，v0–v2 及负版本
先读旧 LONG，然后读取有符号计数，正数逐项请求 IGPMessage
`93D8ACCB-3A6E-4FA2-B283-197EE5D0E334`（`0x6f62eb54`）。

GPMessage GetClassID `0x6f62ca70` 返回
`FD0BB2D3-6C4E-43AF-B084-A806A6C8E66E`。Load
`0x6f62d2f0` 依次读取有符号版本 short（上限 3）、两个
LONG 和一个 AfCore BSTR。原生仅在 v1 将类型值 51 映射为
200，读取器保留流中值。构造拖放书签覆盖非空列表、版本化旧
字段、消息回引与截断回滚。非空模型参数、环境管理器及真实
MXD 和 ArcMap/QGIS 验收仍待验证。

###### 消息列表接口的 10.1 介质筛查

对同批 1,077 个 DLL 搜索 IGPMessages IID
`0696AA9D-C26B-4A3E-89B7-3763EA11F16C`，46 个模块命中。
用 PE 节地址和 objdump 复核直接引用。唯一确认的实现分支是
FeatureDataElements.dll 的 GPMessages QI `0x6f62d799`，
匹配后返回对象 +0x28。该类已接入 MdProcess 基类读取器。

除 MdObjects 的基类 Load `0x7a1286b4` 外，还确认两个
读取方。GpServerFunctions.dll 的 `0x74bf5aa9` 将
`0x74c80374` 处的 IID 传给 LoadObject（导入槽 `0x74c7f0ec`），
模块 SHA-256 `7e8e7aa6062ac6fb175f3fcdafaf5976a57e2f6fd84929d909a7e86d90e89fc5`。
NetworkAnalystClient.dll 的 `0x7b01fb84` 同样调用 LoadObject
（`0x7b03e100`），使用 `0x7b0444f8` 处的 IID，
模块 SHA-256 `d5ead46a198c7b78b107ae50da26004729c4156afa8a7dca436d5f97e8c15d79`。
上述两处将 IID 用作读侧约束。

此次证据覆盖直接 IID 引用。间接接口表、第三方类以及消息列表内
IGPMessage 的其他实现仍需独立核查。真实宿主和 ArcMap/QGIS
人工验收尚未执行。

###### 消息列表中的嵌套 GPMessages

对同批 1,077 个 DLL 检索 IGPMessage IID，40 个模块命中。
其中同摘要 10.1.0.3035 FeatureDataElements.dll 在
GPMessage QI `0x6f62ccd7` 和 GPMessages QI `0x6f62d767`
都比较该 IID（常量 `0x6f661e60`）。后者匹配后返回对象 +0x24；
它同时在下一分支提供 IGPMessages。列表的 Load 在
`0x6f62eb54` 按 IGPMessage 加载每个成员，Save 在
`0x6f62ec78` 调 AfCore SaveObject 写出成员。

读取器现支持该成员槽中的 GPMessages 新对象和同键回引。
嵌套列表复用宿主对象键表，且受既有深度上限约束。构造回归经
MdProcess v4 验证新列表、跨层消息回引、列表回引、后继字段及
逐字节截断回滚。真实 MXD 及 ArcMap/QGIS 人工验收仍待验证。

在 32 位 Wine 中调用上述 10.1.0.3035 FeatureDataElements.dll
的类工厂创建两份 GPMessages，外层取 IPersistStream，内层取
IGPMessage，并通过 QI 取得其 IPersistStream。隔离环境中两份
对象的数组成员均为空。按 Load `0x6f62eb60` 确认的偏移，
用同版 SystemCore.dll 工厂创建原生 IArray 并填入两份
IPersistStream 视图的 +0x10。用 IArray 的 +0x14 槽将同一个
内层接口追加两次，再调用原生 ObjectStream 保存。创建、追加和
保存均返回 S_OK。

输出 72 字节。外层键 0、v3、计数 2，首个子项以键 1 写出
v3 和零计数，第二个子项以同键回引。原生字节回归验证两个列表
的版本、计数、回引与精确流尾。探针直接初始化了内部数组，
真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

###### 消息列表中的空成员

复用同摘要 FeatureDataElements.dll 10.1.0.3035 和上述隔离
32 位 Wine 探针。用原生 SystemCore IArray 初始化持久化视图
+0x10；将 v3、计数 1、16 字节空对象标记的 22 字节体传给
GPMessages Load `0x6f62eaa0`。Load 返回 S_OK，IArray 的
计数仍为 1。反汇编中，`0x6f62eb6d` 将 LoadObject 输出直接
传给数组追加槽，`0x6f62eb74` 的空指针判断仅控制 Release。

原生 ObjectStream 重存得到 42 字节，包含对象头、键 0、
v3、计数 1 和原样空标记。回归核对 Rust 保留一个空成员及其后继
字节。探针直接初始化内部数组，真实 MXD 宿主和 ArcMap/QGIS
人工验收仍待验证。

###### 消息列表的负版本读取

同摘要 FeatureDataElements.dll 10.1.0.3035 的 Load 在
`0x6f62eaf3` 按有符号 short 拒绝大于 3 的值，
`0x6f62eb00` 在版本 ≤2 时读取旧 LONG。复用上述隔离探针，
加载版本 -1、旧 LONG -7、计数 1、空成员及后继字节 `0xa5`。
Load 返回 S_OK，读后立即取得 `0xa5`，数组计数为 1。
重存写出 v3 和空成员，旧 LONG 不再输出。Rust 回归验证
原始版本、旧 LONG 及后继字节。真实旧 MXD 和人工验收待验证。

##### MdParameter 的内联读取入口

同摘要 MdObjects.dll 中，MdParameter 主表 `0x7a15c284` 的
QI `0x7a1379e0` 为 IMdParameter 返回 +0x88。在
`0x7a137b94` 构造 +0x1c 的 IPersistStream 视图，其表
`0x7a15c388` 的 GetClassID `0x7a137770` 返回
`9ABF7449-72EF-4F12-A547-5EDA6161B52D`。
该表的 Load 是 `0x7a138bb0`，前文候选 `0x7a137cc0`
属于跨对象赋值路径。Load 读取有符号 short（上限 1），于
`0x7a138c09` 调 GeoprocessingLib.dll 的 GPParameterBase::Load，
再于 `0x7a138c1b` 读一个 byte，之后的调用操作已读成员。

同摘要 GeoprocessingLib.dll 的 GPParameterBase::Load
`0x71d74890` 接受有符号版本 short（上限 7）。
下表为按指令顺序核实的流字段，LONG 和计数均占四字节。

| 版本 | 字段及读取位置 |
| --- | --- |
| 所有版本 | 两个 AfCore BSTR、LONG、IName、LONG，分别结束于 `0x71d748e9`、`0x71d74901`、`0x71d74917`、`0x71d74940`、`0x71d74992`。 |
| 所有版本 | `0x71d749ac` 读有符号计数，正数逐项在 `0x71d749e2` 读 AfCore BSTR。 |
| 所有版本 | IID `0948F56F-9A99-4672-959E-3519F5676ADD` 对象（`0x71d74a23`）、short、IGPValue（`0x71d74a5f`）、16 字节 GUID、BSTR（`0x71d74b11`）。 |
| v2 起 | LONG（`0x71d74b2e`）。 |
| v3 起 | short（`0x71d74b65`）。 |
| v4 起 | short（`0x71d74b8d`）。 |
| v5 起 | BSTR、IID `1A4B7A52-E1D9-4AB8-A741-70467CBF9F5F` 对象（`0x71d74bd1`）。 |
| v6 起 | short（`0x71d74bee`）。 |
| v7 | IGPSchema（`0x71d74c1b`，以 10.1 类型库核对 IID）。 |

IGPEnvironmentManager 请求的 IID 在 GeoProcessor.dll
`0x71f7b6c8`。GPEnvironmentManager 的 QI `0x71f52180`
对该 IID 返回 +0x28，IPersistStream 则在 `0x71f52422`
返回 +0x14。需要以 +0x14 表继续追踪持久化调用。
GeoProcessor.dll 10.1.0.3035 的 SHA-256 为
`ec315d4eeddb93d18c9238af39eca758a9a1c8f7a19e7bdff40751ade9e5f24d`。

MdParameter 的接口对象仍需逐个定名和核对持久化边界。
本节仅完成静态取证，尚未接入解析器，也未进行 ArcMap 人工验证。

##### 模型进程参数接口的 10.1 介质筛查

从已有 10.1 原生探针目录中解析 DLL 链接，对 1,077 个不同文件
检索 IMdParameter IID `9411CD59-50B7-4852-8DFF-A0C33F622216`
的小端字节，再用 PE 节地址和 objdump 区分接口请求与实现。

| 10.1.0.3035 模块 | 命中及用途 |
| --- | --- |
| ModelBuilder.dll | `0x100704f8` 由 `0x1005d733` 作为参数传给 `0x1005d743` 的外部对象 QI。SHA-256 `773816b0a1a55a9014b500065d71dcb013e4c7210d15efae52ab896b75b4e1a9`。 |
| MdDialog.dll | `0x10033a2c` 由 `0x10026f23` 传给 `0x10026f33` 的外部对象 QI。SHA-256 `abea55a88d2832061916945fd280f33cd31d614a5f2de5ef1d0472ec56bbefe6`。 |
| MdObjects.dll | `0x7a15ba7c` 的直接引用均用于查询其他对象。`0x7a15c430` 用于 MdProcess Load 的参数槽请求、其他对象查询，以及 MdParameter QI 在 `0x7a137a8f` 起的实现分支。模块摘要见上文。 |

本批介质直接 IID 引用中，只确认了已接入的 MdParameter 持久化实现。
扫描对间接接口表、外部注册类和未纳入的模块没有覆盖保证。
该证据用于收窄参数槽候选，未扩大到同一进程内的其他接口槽。
真实 MXD 与 ArcMap/QGIS 人工验收仍待验证。

##### MdVariable 的持久化入口

Desktop MdObjects.dll 10.1.0.3035（SHA-256
`4184aa3908adf816e82c33b76d5835516c84c0393c01a8e06b1cfe3b9dce3099`）
在 `0x7a14c96f` 安装对象 `+0x18` 的 IPersistStream 表
`0x7a15d208`。GetClassID `0x7a14eda0` 从
`0x7a15a814` 返回 MdVariable
`3A65F387-1E32-452E-9201-A3D104868D06`，与 10.1
esriGeoprocessing 类型库和前述 /Tool27 值槽一致。
Load / Save 为 `0x7a14ee50` / `0x7a14f270`。
Load 用有符号 short 检查上限 10，在 `0x7a14ee9d`
先调用内联读取器 `0x7a1285f0`，该入口检查有符号 short
上限 3。外层随后于 `0x7a14eeb3` 读 short，并于
`0x7a14eed1` 按 `0x7a15b854` 指向的 IGPValue IID
调用普通 LoadObject。v8 起另有 `0x7a14f188` 的
ExtraSafeReadObject 槽，v10 在 `0x7a14f238` 追加
AfCore String。完整内联记录与版本分支仍需对位后接入。
尚未进行 ArcMap/QGIS 人工验收。

##### MdVariable 的定宽字段及版本门

同摘要 MdObjects.dll 的内联读取器 `0x7a1285f0` 先读版本
short，再在 `0x7a12863d` 读 LONG、在 `0x7a128659`
通过 AfCore ReadString 读 BSTR，并在
`0x7a12866f/0x7a128681/0x7a128693` 读三个 short。
内联 v2 起在 `0x7a1286b4` 读 IGPMessages
（IID `0696AA9D-C26B-4A3E-89B7-3763EA11F16C`），
内联 v3 起在 `0x7a1286d7` 再读 short。

外层 Load 在内联体后读 short、IGPValue、普通对象槽。
普通对象槽的请求 IID 位于 `0x7a15bd64`，
LoadObject 调用位于 `0x7a14eefa`。之后的版本门如下，
按实际读序列出，版本比较沿用指令的有符号门。

| 外层版本 | 新增读取 |
| --- | --- |
| v2 起 | short，`0x7a14efbe` |
| v3 起 | short，`0x7a14efdf` |
| v4–v6 | 兼容 short，`0x7a14f005` |
| v7 起 | 取代兼容 short 的 LONG，`0x7a14f034` |
| v4 起 | LONG、计数 LONG，正计数逐项加载 IGPValue，`0x7a14f09f/0x7a14f0b5/0x7a14f0e8` |
| v5 起 | IGPVariable，`0x7a14f13a` |
| v6 起 | LONG，`0x7a14f15e` |
| v8 起 | ExtraSafe ILayer，`0x7a14f188` |
| v9 起 | short、ILongArray，`0x7a14f1c9/0x7a14f1ea` |
| v10 | AfCore String，`0x7a14f238` |

对象槽名称按 10.1 类型库 IID 表复核。
普通对象槽 IID 为 `4BA33331-D55F-11D1-8882-0000F877762D`，
即 IName。Load 在 `0x7a14ef36` 调用已读 IName 的
`+0x14` 槽，在 `0x7a14ef45` 起按打开结果处理成员；
该调用未收到原输入流。兼容标量非零时，`0x7a14f055`
调 `0x7a126590`，后者在 `0x7a1265bb` 创建 Array
（`8F2B6061-AB00-11D2-87F4-0000F8751720`），经
`0x7a1265ce` 调 OleRun，再在 `0x7a1265e8` 查询
IArray（`AAFB54D9-AAF8-11D2-87F3-0000F8751720`）。
该辅助例程只接收对象输出地址，没有原输入流或内联数组体。
原生读取随后按版本进入普通 IGPValue 列表。IName 对象的
各具体实现和 Save 的选择次序仍需核查，真实 10.1 MXD 与
ArcMap/QGIS 人工验收尚未验证。

##### MdVariable 的保存版本与名称来源

同摘要 MdObjects.dll 的 Save 在 `0x7a14f292` 取文档版本，
`0x7a14f2a4` 调 AfStreamGetSaveVersion，传入数量 4 和
`0x7a15a8e4` 的 short 表 `[3, 3, 9, 10]`。结果在
`0x7a14f2bb` 写入，内联体经 `0x7a128710` 写出，
随后在 `0x7a14f2e3` 写 short。

版本 ≤3 且保存接收者 `+0x68` 标量非零时，
`0x7a14f324` 从另一个成员取得首槽对象，`0x7a14f330`
调用同一个 AfCore SaveObject。其余路径由
`0x7a14f35d` 写出首槽。第二槽的来源依赖运行态对象接口，
但汇合到 `0x7a14f566` 的 SaveObject，Load 仍固定请求
IName。分支间的 Variant 临时值用于取得候选对象，
未直接传给流写助手。之后 `0x7a14f586/0x7a14f59c`
写两个 short，与 Save 表最早选择 v3 一致；
`0x7a14f5d6` 的 v4–v6 兼容 short 和
`0x7a14f5fa` 的 v7 起 LONG 与 Load 的门对应。
还需验证实际 IName 实现和非空子体。真实 10.1 MXD
与 ArcMap/QGIS 人工验收尚未执行。

##### MdVariable 读取器

共享 IGPValue 分派现识别 MdVariable 新对象和回引，
因此 MdParameter 的值槽也经过该读取器。内联消息、IName、
IGPValue 列表与 ILongArray 共用既有分派，IGPVariable
允许同类递归并沿用深度限制。ExtraSafe 图层尊重对象区间，
已支持的类须读到边界才继续。合成回归覆盖写出版本 3、9、10，
兼容 short 的 v6、非空布尔值、列表键回引和截断。
其他子槽实现及真实 ArcMap 10.1/QGIS 人工验收仍待补充。

##### 工具箱实档中的 MdVariable v10

以上节 Spatial Statistics Tools.tbx 的 /Tool27 为输入，
从 `0x3b11` 直接调用共享 IGPValue 读取器。实际 Rust 探针
读出键 147 的 MdVariable v10 和内联 v3，停在
`0x3c56`，共消费 325 字节。首值槽为 `0x3b4b` 的 GPDouble
（键 148），IName 槽为 GPDataTypeName v2，其内 UID 位于
`0x3bd7`（键 150）。内联消息、变量、图层和索引数组均为空，
值列表计数为零。该局部读取实证覆盖了非空 IName 和嵌套值，
工具箱顶层及外层 GPParameterBase v8 仍待验证。
样本来自 Desktop 10.8，ArcMap 10.1 与 QGIS 人工验收未执行。

同一条记录可用按需回归复核。令环境变量
`MXD2QGZ_SPATIAL_STATISTICS_TBX` 指向本地提取文件，然后运行
`cargo test --lib toolbox_spatial_statistics_md_variable_name_reaches_its_body_end -- --ignored`。
用例检查变量版本、IName 类型、UID 登记和正文终点。


##### MdVariable v10 实档分派筛查

在范围域筛查的同一批 246 份本地文档、3,447 条流中，
找到 669 处 MdVariable CLSID。以 CLSID 后四字节键及
`0a 00 03 00` 版本前缀选出 374 处候选。对每项从局部对象头
调用 Rust 读取器。212 处读完，其中 IName 为 GPDataTypeName
的有 207 处，为 GPMultiValueTypeName 的有 5 处。
其余 138 处返回 Unsupported、24 处返回 InvalidData。

对不支持的 IGPValue 停点附近的类标识查 10.1 类型库，
最常见的是 DEFile（67 处）、DEFeatureClass（23 处）、DEWorkspace
（9 处）。这些探针从单个 CLSID 开始，引用表没有先前的宿主对象，
因此停点可能包含无法还原的回引或错位候选。接线前仍需用原生
QI、持久化体及宿主边界核实。ArcMap/QGIS 人工验收尚未执行。

##### 新增数据元素分派后的实档复核

在接入七类 IDataElement 值后，以同样的 374 处前缀候选
和空引用表重跑 Rust 读取器，完整消费的候选由 212 处增至
297 处，77 处仍报错。其中 37 处在 IStringArray 槽遇到
`E141C7AF-1C30-4B67-99A1-2DDD2FF2C04D`。Desktop 10.1
esriGeoDatabase 类型库将该类定名为 Names，并明确列出
IStringArray（`206216C9-7253-4A4D-92DD-60329FD9D792`）。
该类的原生 Load 布局是下一处可核实的分派缺口。
其余停止点包括 Field v3、值版本及无上下文回引候选。
这里的完成计数只指 Rust 局部读取；完整宿主分派和
ArcMap/QGIS 人工验收尚未验证。

##### IStringArray 槽中的 Names

同摘要 FeatureDataElements.dll 10.1.0.3035 的主 QI
`0x6f6464e0` 比较 `0x6f65af00` 的 IStringArray IID。
RTTI 将 Names 的持久化表定位到 `0x6f6652b4`。
GetClassID `0x6f646320` 返回 `E141C7AF-1C30-4B67-99A1-2DDD2FF2C04D`。
Load `0x6f646a40` 在 `0x6f646a73` 以无符号比较限制
short 版本 ≤1，随后于 `0x6f646aa2` 读有符号 LONG 计数，
正计数逐项经 `0x6f646adc` 调 AfCore String::Read。
Save `0x6f646b10` 以 `0x6f658014` 的版本 1 写出同序字段。

共享 IStringArray 读取器现支持 Names 与 StrArray 的新对象和
按登记类判断的回引，并分别使用原生版本比较方式。合成回归覆盖
非空字符串、后继边界、回引、截断及超限版本。
完整工具箱宿主与 ArcMap/QGIS 人工验收尚待验证。

##### Names 接入后的实档复核

用同一批 374 处 MdVariable v10 候选与空引用表重跑。
完成局部读取的候选由 297 增至 332。此前在 Names 停止的
37 处均越过该槽，其中 35 处读完整体。其余两处分别停在
Field v3 和坐标系对象体，后者报 AfCore 字符串长度超限。
共余 42 处候选报错，最常见的是 GPValue 版本超限（16 处）
及 Field v3（13 处）。探针从候选对象头起读，未恢复先前的
宿主引用，版本报错需区分真实较晚版本和回引错位。
完整工具箱入口与 ArcMap/QGIS 人工验收尚待验证。

##### GPValue 版本报错中的宿主回引

上述 16 处 GPValue 版本超限停点都在一个 20 字节对象头之后
误读了 `2a b0 0c 96`。这四字节是后继 GPDataTypeName
CLSID 的开头。逐项在同一条工具流向前查找相同类和键，
每处均找到一条可由 Rust 完整读取的新定义。
其中 7 处引用 GPFieldInfo，9 处引用 GPString。
例如摘要前缀 `6997efcaeb5f` 的一条工具流在
`0xf8b1` 定义 GPString 键 693，再由三条 MdVariable 分别引用。

先用共享值读取器读取对应的新定义，再持同一引用表从
MdVariable 入口重读，16 处均越过原停点并读完整体。
这证明这批版本报错来自局部探针缺少宿主键表。
探针只恢复了已定位的一项前驱定义，完整工具箱入口和
ArcMap/QGIS 人工验收仍待验证。

##### MdVariable 和 DEFile 的前置对象键

另有九处版本报错停在 MdVariable 或 DEFile 头之后。
同一工具流内均可找到更早的同类同键对象。用 Rust 读取
更早的新定义后重读候选，两处 DEFile 回引均可越过并读完
宿主。七处 MdVariable 回引候选中有六处读完整体，其中
两处还需先读取第二个 MdVariable 定义。剩下一处也越过
了前两个回引，但在下一条 MdVariable 记录处仍缺引用上下文。
因此累计有 356 处候选可以由空表或以确认的新定义补足后
完整读取。工具箱入口、剩余候选和 ArcMap/QGIS 人工验收待验证。

##### 模型变量、坐标系和范围的剩余回引

上节未读完的一处从 `0x120fd` 开始，后继列表连续回引
MdVariable 键 29、44、39、85。按原顺序补读
`0x930/0xc5c/0xdf7/0x196d/0x1a8e` 的前置定义
（其中 `0x196d` 为 DEFile 键 82），共享值读取器即读至
`0x12349`。另外，坐标系字符串长度超限一处和 Envelope
版本超限两处也由缺少引用导致。在各自的工具流补读
`0x658` 的坐标系键 10 或 `0x1110` 的 Envelope 键 46 后，
三个变量分别读至 `0x1c88`、`0x2b13`、`0x2e92`。

累计 360/374 处候选通过局部读取。其余包括十三处 10.8 的
Field v3 以及一处 IName 停点。完整工具箱入口与
ArcMap/QGIS 人工验收仍待验证。

##### IName 停点前的模型变量回引

最后一处非 Field v3 停点位于工具流 `0xa3cd` 的
MdVariable（键 436）。其列表在 `0xa4e2` 回引 MdVariable
键 115。局部空表把回引后的零字段误作新对象体，并在
`0xa52a` 错位进入名称槽。先读取 `0x1110` 的 Envelope
和 `0x284e` 的 MdVariable 定义，再以同一引用表重读键 436，
Rust 读完对象并停在 `0xa55a`。

同一轮的 374 处候选中，361 处已完成局部读取（部分需按上文补读
前置定义），其余 13 处均为 10.8 工具箱的 Field v3，
超出 10.1 原生上限。该结论覆盖本轮样本，完整工具箱入口、
其他名称实现和 ArcMap/QGIS 人工验收仍待核对。

##### MdVariable 的 IName 写侧与样本边界

复核同版 MdObjects.dll 10.1.0.3035 的 MdVariable::Save
`0x7a14f270` 原始指令。低版本的 `+0x34` 兼容路径和
`+0x54` 直接路径均用于第一 IGPValue 槽。第二槽从
`+0x58` 成员选取名称，并在 `0x7a14f566` 调用 AfCore SaveObject。

`0x7a152090` 和 `0x7a152140` 分别向该成员查询
IDocumentVersionSupport（`0x7a15d45c`）和
IDocumentVersionSupportGEN（`0x7a15d44c`）。
`0x7a14f43d` 和 `0x7a14f3f3` 调相应接口的 `+0x0c`，
随后 `0x7a14f3f5` 比较输出 WORD。非零时，
`0x7a14f422` 直接调用原成员的 `+0x18` 取名称。
转换路径分别在 `0x7a14f477` 和 `0x7a14f4a9` 调用
`+0x10`。GEN 的输出为 VARIANT，`0x7a14f4ab`
检查类型 13（VT_UNKNOWN），`0x7a126560` 保存中间指针。
两条转换路径汇合后，`0x7a151fe0` 请求
`172A93A9-AFC1-432D-8F04-54B7309BA432`（常量地址
`0x7a15d47c`），`0x7a14f528` 调查询结果的 `+0x18`
取得最终名称。

前文 374 处工具箱 MdVariable v10 候选中，361 处可由空表或补读
前置定义完成。已识别的非空名称为 GPDataTypeName 和
GPMultiValueTypeName。另有 13 处遇到 10.8 Field v3，
属于已标注的跨版本边界。当前证据覆盖写侧分支和样本中的名称类。
替代对象来源、完整工具箱宿主派发及其他运行时名称类仍待核实。
读取器遇到未知类时继续停在对象头并回滚。ArcMap/QGIS 人工验收待验证。

构造回归在 MdVariable v3、v6、v9 和 v10 的 IName 槽中
放入实档已见的 GPMultiValueTypeName，并按同版 GpObjects.dll
Load `0x746f0d00` 的 IGPName 子槽布局嵌入 GPDataTypeName。
测试经共用 IGPValue 入口核对两层名称键、后继版本字段和截短错误。
该测试覆盖读取，其他运行时名称类仍待取证。

MdVariable 正文读取事务从对象头之后开始。后继字段截断时，
回滚正文游标及读入的两层名称键，保留调用者此前登记的宿主键。
外层对象头仍由 IGPValue 槽的调用者处理。

###### MdVariable 名称打开后的类型回退

对同摘要 MdObjects.dll 的 10.1.0.3035 指令及导入表复核。
`0x7a14ef40` 通过 `0x7a151d40 → 0x7a151fe0` 对
IName::Open 的输出查询 `172A93A9-AFC1-432D-8F04-54B7309BA432`
并更新 +0x58。成员为空且第一 IGPValue 非空时，`0x7a14ef6d`
调用该值的 +0x0c，仍以 +0x58 为输出。若成员仍空，
`0x7a14ef76` 调用 `0x7a151c40`，后者以
`33292DAC-A6C4-40E3-89FA-F20FC4EC6EB9` 创建对象，调用
ole32 OleRun（导入槽 `0x7a15a354`），再查询同一 IID。
10.1 的 esri.clsid.xml 将该 CLSID 标为 GPStringType。
这条回退发生在名称槽读取之后，且这几个调用均未收到原流。
GPStringType 是运行期补入的类型对象，不能据此把它加入磁盘 IName 分派。

构造回归经 MdVariable v2 名称槽检验已支持的 GPCompositeDataTypeName
正文、同键回引和后继 short 的边界。尚无该类在 MdVariable 槽中的
原生写出或真实宿主证据，其他名称实现与 ArcMap/QGIS 人工验收待查。

###### MdVariable 对名称打开错误的处理

以 `winedump` 和 `objdump` 复核 MdObjects.dll 10.1.0.3035，
SHA-256 `4184aa3908adf816e82c33b76d5835516c84c0393c01a8e06b1cfe3b9dce3099`。
`0x7a14eefa` 的 LoadObject 在 `0x7a14ef05` 检查负 HRESULT。
成功读取名称后，`0x7a14ef36` 调用 IName::Open，其后直接用
输出指针进入 `0x7a14ef40` 的类型查询，未检查 Open 的返回码。
输出为空且两次回退也未提供类型时，`0x7a14ef81` 跳到
`0x7a14efae`，仍按版本门读取后继 short。

同版 GpObjects.dll 的 GPMultiValue 在 `0x746ef45f` 调用 Open 后，
于 `0x746ef463` 把负 HRESULT 送到退出路径。这一区别把
MdVariable 的磁盘名称加载错误与名称所指对象的运行时打开失败
区分开。Rust 的 MdVariable 名称槽继续按磁盘对象体和后继版本字段
定界。实际 Open 输出、其他名称类及目标软件运行仍待验证。

###### GPStringType 回退后的保存名称

对 GpObjects.dll 10.1.0.3035（SHA-256
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896`）
用 RTTI 和 objdump 定位 GPStringType。主 QI `0x747031f0`
在 `0x7470323d` 查询与 MdVariable 回退相同的数据类型 IID，
并在 `0x74703257` 返回完整对象 +0x10。该表
`0x747b5418` 的 +0x18 经 `0x7478abf2` 跳到
DECoreLib 的 GPDataType::get_FullName。

构造指令 `0x74703047` 读字符串指针 `0x747fbb14`，
`0x74703094–0x747030a9` 将工厂 CLSID
`E41CFD44-5741-4F2B-8ACE-1A49E146D329` 写入完整对象
+0x3c（类型接口 +0x2c）。10.1 esri.clsid.xml 将该类
标为 GPDataTypeFactory。该工厂的 IGPDataTypeFactory 表
`0x747ac9c0` 在 +0x14 进入 `0x746acf20`，根据输入
类型名在 `0x747fe430` 的 28 字节条目表中查找。
与构造器共用字符串指针的条目 `0x747fe4a0` 在 +0x0c
引用 `0x747acad8`，即 GPDataTypeName CLSID
`960CB02A-8CAF-442B-ACF7-6B6256FC19F9`。
`0x746acf86 → 0x746aca56 → 0x746ba169` 将此条目中的
CLSID 传给 AfCreateInstance。

继续核对该类型是否进入兼容转换。GPStringType 主 QI
`0x747031f0` 比对的四个 IID 常量分别位于
`0x747aa780`、`0x747a74bc`、`0x747b5384`、
`0x747a745c`。未命中时在 `0x747032d6` 委派给
`0x74786fe0`，它只比对 `0x747a422c`、`0x747a42cc`、
`0x747bd098`，其余返回 E_NOINTERFACE。七个 IID
均非 IDocumentVersionSupport 或 IDocumentVersionSupportGEN。
MdVariable Save `0x7a14f37f` 将支持标记初始化为 -1，
两项 QI 均返回空时跳过 `0x7a14f3f3` 与
`0x7a14f43d`，保留该标记，故 `0x7a14f422` 直接
调用 GPStringType 的 FullName。对于通过工厂成功创建名称的
这一路径，写侧名称类为现有读取器支持的 GPDataTypeName。
能提供兼容接口的其他类型及真实 MXD 宿主仍待验证。

###### MdVariable 的名称槽拒绝回引自身

MdObjects.dll 10.1.0.3035 的 RTTI 主表 `0x7a15d15c`
指向 QI `0x7a14cc40`。未匹配时经 `0x7a14ce1c`
委派到 `0x7a127de0`，最后在 `0x7a127f02` 进入
`0x7a152b90`。这些分支比对的 IID 均不匹配
Load 在 `0x7a14eefa` 使用的 IName 常量 `0x7a15bd64`，
最终分支在 `0x7a152c82` 返回 E_NOINTERFACE。
共享名称槽按登记的对象类拒绝 MdVariable 回引。
构造用例对调回引头和登记类，确认名称对象仍可回引，
而伪装成名称的 MdVariable 会返回错误。实际 MXD 宿主
及 ArcMap/QGIS 人工验收仍待验证。

同版 MdProcess 的工具槽于 `0x7a13c017` 请求同一个
IName IID。RTTI 主表 `0x7a15c978` 指向 QI
`0x7a139ac0`，比对 `0x7a15cbdc`、`0x7a15cbfc`、
`0x7a15cbec` 后，未命中分支在 `0x7a139b70`
接到同一基类查询。MdParameter 的主表 `0x7a15c284`
指向 `0x7a1379e0`，其显式比较的 12 个 IID 也不含
IName，尾部在 `0x7a137b80` 接到 `0x7a152b90`。
共享名称槽同样拒绝回引这两个登记类。构造回归覆盖
伪装成数据类型名称的两种模型对象回引。

###### MdVariable 的递归变量回引

同版 MdObjects.dll 的 Load 在 `0x7a14f122` 检查版本
至少为 5，随后在 `0x7a14f12c` 压入 IGPVariable IID
`91290e84-b518-43e3-8e7a-9ee8e0cef5c9`，于
`0x7a14f13a` 调 LoadObject。MdVariable 主 QI 在
`0x7a14ccb9` 比对同一常量，匹配时返回完整对象 +0x4c。
SystemCore 对回引按键取得原实例，再在该实例上查询接口。
Rust 对递归槽回引优先校验登记的类。构造 v6、v9、v10
验证错写回引头时仍能读取实际 MdVariable 键，且外层能接续
读取后继字段。回引实际 GPBoolean 键或缺少登记类的键时，
读取器返回错误，正文游标及暂存键回滚。
真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

###### MdVariable 的 XML 类型来源

用 objdump 核对同摘要 MdObjects.dll 10.1.0.3035。构造指令
`0x7a14c97d` 在对象 +0x20 安装表 `0x7a15d240`；该表 +0x0c、
+0x10 指向 `0x7a14fc30`、`0x7a14ff30`。序列化入口在
`0x7a14fc51` 使用导入的 `c_xml_ns_esri`，并用 `0x7a15a4a0`
处的 UTF-16 字符串 `MdVariable` 设置 XML 类型名。

XML 写侧在 `0x7a14fd13` 调当前类型接口 +0x18 获取名称，
`0x7a152231` 查询 IGPDataTypeName
`DF228952-8E0A-408E-9873-CE8341EF7D57`。只有查询得到非空接口，
才在 `0x7a14fd53` 调字段写入助手。XML 读侧先释放旧类型引用，
在 `0x7a14ffd7` 以同一字段描述地址 `0x7a167868` 取对象，
再通过 `0x7a144fb0 → 0x7a1457d0` 查询 IName。非空时
`0x7a150008` 调用 Open，`0x7a15000f` 复用 MXD Load 的
类型查询助手 `0x7a151d40` 更新成员。该成员相对 XML 接收者
为 +0x50，相对持久化接收者（完整对象 +0x18）为 +0x58，
两者均为完整对象 +0x70。

这条路径表明 XML 导入也能设置随后被二进制 Save 使用的类型。
IGPDataTypeName 查询发生在 XML 写侧。MXD Load 仍请求 IName，
因此没有据此收紧 Rust 分派。XML 导入后实档中的名称类及
ArcMap/QGIS 人工验收仍待验证。

##### GPEnvironmentManager

同摘要 GeoProcessor.dll 中，+0x14 表 `0x71f7d13c` 的
GetClassID `0x71f55d40` 返回
`2AAF2B97-8381-469B-A2A7-FBD19AE43688`。Load
`0x71f55da0` 检查无符号 short 上限 9。v2 起读取四个
short，v3 起再读一个。随后读有符号 LONG 计数及 IUnknown
对象列表（`0x71f55e95 / 0x71f55ec6`）。v4 起再读一组
同结构列表（`0x71f55f46 / 0x71f55f77`）。

v5 起读无符号 LONG，v6 起读两个 AfCore BSTR。
v7 起读两个 short，仅 v7 另读一个 short，接着 v7 及
后续版本都读 LONG（`0x71f560e4`）。v9 在
`0x71f56105` 再读 short。构造拖放书签覆盖 v0–v9 的
边界和截断回滚。列表使用已支持的 IUnknown 子集，
尚未接入 GPEnvironment 专用类体，也未做真实 MXD 或
ArcMap/QGIS 人工验收。

###### 环境管理器接口的 10.1 介质筛查

沿用参数接口的 1,077 个 DLL 候选集，检索
`91C2EDF4-6E2C-43F5-B526-E1A94F6615AA` 的小端字节，
在 15 个模块中命中。按 PE 地址用 objdump 核对直接引用。
GeoProcessor.dll 的 `0x71f52187–0x71f521b6` 是实现分支，
匹配后返回 GPEnvironmentManager 对象 +0x28。MdObjects.dll
在 `0x7a12ca22` 和 `0x7a13c303` 把 IID 传给 AfCore LoadObject；
这两处是读取方。GridManager、TitusUI 和 ToolboxExt 请求同一
CLSID `2AAF2B97-8381-469B-A2A7-FBD19AE43688`，三个常量地址
分别为 `0x752b0214`、`0x10108b90`、`0x1014d64c`。
创建包装的调用点分别是 `0x751dc282`、`0x10067573`、
`0x10005291`。其余十个命中模块的直接引用把 IID 传给对象 QI。

在本批直接引用中仅确认已有读取器支持的 GPEnvironmentManager
持久化实现。间接接口表、外部注册模块和真实 MXD 的实际类分布
仍待核实，ArcMap/QGIS 人工验收未执行。

MdProcess 的构造回归用已登记的 GPEnvironmentManager 键和
GPEnvironment 头读取回引，再读到外层书签标题。将登记类和
头部类对调后，环境槽报告不支持，外层游标与引用表一并回滚。
这与上文原生请求 IGPEnvironmentManager 的接口约束一致。
真实工程中的环境管理器回引仍待验证。

##### GPEnvironment

同摘要 GpObjects.dll 的 GPEnvironment 主表为 `0x747ad8c4`。
IPersistStream 表 `0x747ad9ac` 的 GetClassID `0x746bfb60`
返回 `A422768B-9961-47C5-B42B-D6CC69A805C9`。
Load `0x746c1920` 读取无符号 short（上限 8）、两个 BSTR、
IGPValue、IGPDomain。v0–v2 另读旧 BSTR，v2 起读另一个
BSTR，v4 起于 `0x746c1a8a` 请求 IName。v5 起读 LONG，
v6 起读 GUID 和有符号计数的 BSTR 列表，v7 起读 BSTR，
v8 起读 short。环境管理器的 IUnknown 列表现可读取该对象。
构造书签覆盖 v0–v8、回引、后继字段和截断回滚。
真实 MXD 及 ArcMap/QGIS 人工验收待查。

参数列表的已知 MdParameter 类体已接入。GPParameterBase 的
`0948F56F-9A99-4672-959E-3519F5676ADD` 与 GPEnvironment
请求的 IGPDomain IID 一致，复用已有分派。构造书签覆盖基类
v0–v7、依赖列表、回引、后继字段和截断回滚。v5 附加接口
及 v7 IGPSchema 当前支持空槽，非空类体仍待核对。
真实 MXD 和 ArcMap/QGIS 人工验收待查。

##### 参数选择列表

同摘要 GpObjects.dll 中，GPArcInfoItemChoiceList 和
GPFieldChoiceList 的主表 `0x747a93f8 / 0x747aee68` 共用
QI `0x74691b90`。它对参数 v5 子槽请求的
`1A4B7A52-E1D9-4AB8-A741-70467CBF9F5F` 返回 +0x1c，
对 IPersistStream 返回 +0x18。对应 GetClassID
`0x74692300 / 0x746cff10` 分别返回
`90024360-658F-4604-8A7C-1F98B80D94EE` 与
`3E103003-9A7A-4CEF-9E86-2F76FC3E58FA`。
两类共用 Load `0x746d0410`，读取一个有符号 short，
上限 1，无后续字段。构造模型参数覆盖两类非空对象、
后继字段与截断回滚。其他实现类和真实宿主待查。

对同版本介质中附加接口的另两条 QI 命中做了复核。
FileDataElements.dll 的 GPArcInfoItemType 主表 `0x6f9dd224`
在 `0x6f9c8569` 返回 +0xa4，GdbCore.dll 的 FieldType 主表
`0x70ad5ec4` 在 `0x709e24e9` 也返回 +0xa4。
这两个类的 GetClassID 分别可返回
`5356DADD-53E4-4E70-99C9-996CDD224E25` 和
`B44EF553-FA9F-4987-804C-FCAA537024ED`，但其 QI
`0x6f9c84c0 / 0x709e2440` 及各自的回退
`0x6f9d02c0 / 0x70a60800` 均未接受 IPersistStream。
+0x14 表里相似的三个跳板实际导入 DECoreLib 的
GPDataType Clone、Assign 和 IsEqual。当前依据只支持这两类
提供选择列表接口，未找到可写进该槽的独立持久化体。

FileDataElements.dll 和 GdbCore.dll 的介质 SHA-256 分别为
`5c4703596f243daf7025cc1d0e435cf6522dbcb4a02b77529d0694aef4ef5f3c`
和 `ba5d8f5d2a729a414bc11735a90454aca04cfda980538c96d9d69301c39ca1c4`。
尚未观察原生 Save 对这两类实例的处理结果。

##### GPTableSchema

同摘要 GpObjects.dll 的 GPTableSchema 主表 `0x747b6a48`
与持久化表 `0x747b6ab8` 对应 GetClassID `0x74710000)，
类标识为 `43B03A71-40C2-48D5-8DCD-817DED2BAAEB`。
Load `0x74710040` 读有符号 short（上限 1），经
`0x7478b0fc` 调 GeoprocessingLib.dll 的 GPSchemaBase::Load
`0x71db2250`。基类读取有符号版本 short（上限 1）和两个
short。派生类随后在 `0x74710094` 读取 LONG，在
`0x747100b2` 按 IFields IID 读取对象，复用现有 Fields
解析。构造参数测试覆盖非空表模式、后继字段和截断回滚。
其他模式类、真实 MXD 及 ArcMap/QGIS 人工验收待查。

##### GPFeatureSchema

同摘要 GpObjects.dll 的主表 `0x747aec7c` 和持久化表
`0x747aecec` 对应 GetClassID `0x746ce030`，类标识
`81EA3E6E-11AB-477E-8DE6-44698EDF5DAC`。Load
`0x746ce070` 读有符号版本 short（上限 1），复用
GPSchemaBase，再读五个 LONG、IFields、一个 LONG 和
IEnvelope。对象调用分别在 `0x746ce140 / 0x746ce174`，
IEnvelope 请求 IID 为 `1B077914-38C5-11D0-92D2-00805F7C28B0`。
构造参数验证模式体、后继字段及截断回滚。真实 MXD
与 ArcMap/QGIS 人工验收待查。

##### GPRasterSchema

同摘要 GpObjects.dll 的 GPRasterSchema 主表 `0x747b4bfc`
与持久化表 `0x747b4c6c` 对应 GetClassID `0x746fec00`，
返回 `BFFBE9EB-497B-4A2D-A174-86F04AEAD774`。Load
`0x746fec40` 检查有符号 short 上限 1，调用 GPSchemaBase::Load，
然后按 4、8、4、4、4 字节读取标量，于 `0x746fed08`
请求 IEnvelope。读取器保留 8 字节字段的原始位模式。
构造模型参数覆盖字段顺序、后继边界及截断回滚。
标量业务含义、真实 MXD 和 ArcMap/QGIS 人工验收待查。

##### GPContainerSchema

同摘要 GpObjects.dll 的主表 `0x747abb64` 和持久化表
`0x747abbd4` 对应 GetClassID `0x746a3600`，返回
`313EE06A-E26B-4F72-AD95-9EC065A7C905`。
Load `0x746a3640` 读有符号版本 short（上限 1），调用
GPSchemaBase::Load，再于 `0x746a36a2` 读有符号 LONG
计数。正数逐项在 `0x746a36e5` 请求 IPersistStream，
再把对象加入 AdditionalChildren 数组。读取器接入空对象和
现有 DataElement 类及回引。其他持久化实现仍需真实宿主
或原生写侧证据。构造参数验证列表、后继字段和截断回滚。
ArcMap/QGIS 人工验收待查。

构造模型参数进一步覆盖 AdditionalChildren 中空项、非空
DEFeatureDataset 及同键回引，逐字节截断检查保持启用。

###### 容器模式保存边界

同摘要 GpObjects.dll 的 GPContainerSchema Save
`0x746a3750` 在 `0x746a37d3` 读取 AdditionalChildren 数组
计数并写出，通过数组虚表 +0x10 逐项取对象
（`0x746a3815`），直接传给 AfCore SaveObject
（`0x746a3820`）。该循环不查询 IDataElement 或按 CLSID
过滤。setter `0x746a3120` 替换数组引用，也不枚举其中的对象。

对 10.1 介质的 IGPContainerSchema IID
`20E9E803-8FB6-426C-B5A9-798897AD3D06` 检索只在
GpObjects.dll 找到直接常量及引用。已确认的读取器处理空项、
DataElement 和登记回引。静态保存循环不能给出实际调用者传入的
子类分布，且未发现足以确定其他子类格式的直接写侧证据。
MdProcess 主体、消息、环境、参数及四种模式已接入。
其他持久化类覆盖和真实宿主验证单列于 TODO。

###### 容器模式的全流筛查

在同一批 246 份文件、3,447 条重组流中搜索
GPContainerSchema 的完整 CLSID，未找到匹配。筛查覆盖
参考 MXD、两版介质、SDK 和本地工具箱的明文流。现有实档
不能提供 AdditionalChildren 的非 IDataElement 类候选。
10.1 保存循环允许任意可持久化对象进入，因此仍保留其他类
的读取待办，待有具体宿主或受控写出记录再核对。
ArcMap 和 QGIS 人工验收尚未执行。

###### 容器模式写入 UID 子项的原生探针

用 32 位 Wine 直接调用同版 GpObjects.dll 和 SystemCore.dll
的 DllGetClassObject。通过 IGPContainerSchema 虚表 `+0x10`
的 `0x746a3120` 设置 AdditionalChildren。数组包含同一个
原生 UID 实例两次，随后从原生 ObjectStream 保存模式。
setter 和保存均返回 S_OK。写出的 95 字节记录中，
外层模式为键 0、版本 1，子项计数为 2。首项以键 1 写 UID
对象体，第二项只写入同类同键的普通对象头。

Rust 通过容器模式实际子槽分派读取 UID 新对象和回引，
并复用原有 IDataElement 读取路径。回归使用探针写出的
字节验证对象边界。此证据来自 DLL 运行，真实 MXD 宿主、
其余 IPersistStream 类和 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式回读 UID 回引

用同版 32 位 GpObjects.dll、SystemCore.dll 在 Wine 中回读上述
95 字节。进程内登记 GPContainerSchema、Array 和 UID 的类工厂，
将内存流移回起点，以独立的 ObjectStream 实例读取。
SystemCore 的 LoadObject 实现 `0x7ffcff70` 返回 S_OK，
容器 getter 返回含两项的数组，两项取得同一个非空接口指针，
流位置为 `0x5f`。这是原生 DLL 对该记录的加载与回引证据。
真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式的 StrArray 子项

沿用 UID 原生探针，通过 10.1 SystemCore.dll 的类工厂创建
StrArray（`A7F92065-36CE-47B6-A463-4763DA947CC2`），
将同一实例两次加入 AdditionalChildren。原生 setter 和 Save
均返回 S_OK。写出的 78 字节中，键 1 的新对象体为版本 1、
计数 0，第二项为同键普通对象头。Rust 复用 StrArray 对象体
读取器，登记可供后继字符串数组槽使用的键与内容，回归覆盖
原生对象边界、回引和截断。真实 MXD 宿主仍待验证。

###### 容器模式写入 PropertySet 子项

沿用 UID 的 10.1 DLL 探针，改由 SystemCore 类工厂创建
空 PropertySet。将同一实例加入 AdditionalChildren 两次。
setter 和原生 ObjectStream 保存均返回 S_OK。78 字节记录中，
首项为键 1 的 PropertySet v1，计数 0，第二项为同键回引。
共享容器子槽复用 PropertySet 对象流读取器和键表，
回归覆盖原生字节、后继边界和截断。真实 MXD 已知宿主、
其他子类与 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式的嵌套子项

沿用同版 DLL 探针，通过 GpObjects 类工厂创建一个独立的
空 GPContainerSchema，将它两次加入外层的 AdditionalChildren。
原生 setter 和 ObjectStream 保存均返回 S_OK，写出 84 字节。
外层键 0、计数 2，首项为键 1 的完整容器体且子计数为零，
随后只写入该对象的同键回引。

Rust 在子槽复用参数模式读取器，并应用深度限制。
回归以原生字节验证嵌套对象、同键回引、后继边界和超深拒绝。
其他非空子类及真实 MXD 的 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式的表、要素和栅格子项

以同一套 ArcMap 10.1 DLL 和 IGPContainerSchema setter，
分别把 GPTableSchema、GPFeatureSchema、GPRasterSchema
的默认实例两次放入 AdditionalChildren。原生 ObjectStream
均返回 S_OK，写出 100、136、120 字节。各记录首项为
完整模式体，第二项以相同类和键 1 回引。

Rust 共用已有参数模式读取器，回归以三份原生输出验证实例
类型、同键回引及后继边界。真实 MXD 宿主和 ArcMap/QGIS
人工验收尚未验证。

## FeatureBookmark 保存时的名称来源

复算 Map.dll 10.1.0.3035 的摘要与开篇一致。已有
`Map/793b5d70.c` 将 SaveObject 的实参还原成常量空值，
并标为不可达的清理分支。对照 x86 汇编，`0x793b5dd4`
实际把书签完整对象 +0x1c 的要素类传给
`0x79466510 → 0x79466ad0`。后者在 `0x79466b09`
以 `0x79481fd0` 中的 IID 查询 IDataset。

`0x793b5dfb` 通过 IDataset +0x10 调用 get_FullName，
输出地址为 `[ebp+0xc]`。随后 `0x793b5e06` 从同一位置
取结果，`0x793b5e0c` 将它传给 SaveObject。要素类为空、
QI 失败或未得到名称时，初始化的空输出走同一保存调用。
因此筛选标准书签保存时可用的名称类，可以沿要素类的
IDataset::get_FullName 跟踪。已查的 Shapefile 与 FileGDB
分支见 [数据源名称取证](mxd-page-layout-grid-20261118.md#filegdb-数据源的名称创建分支)。
其他要素类实现及真实非空书签的 ArcMap/QGIS 验收仍待核对。

### CAD 要素类的名称创建

复算 CadFDB.dll 10.1.0.3035（SHA-256
`bce09ad55072092626021a77c6fee857112f9ab3b850eb2aa675de30471f52a4`）。
CadFeatureClass 的 RTTI 将 +0x10 接口视图定位到
`0x6cada2fc`，其 +0x10 指向 `0x6cac0950`。
`0x6cac0985–0x6cac0990` 以 `0x6cada60c` 的
CLSID 创建 FeatureClassName，原字节解码为
`{198846D0-CA42-11D1-AA7C-00C04FA33A15}`。

同一入口在 `0x6cac0a52–0x6cac0a5b` 通过
`0x6cad918c` 查询关联对象的 IDataset，在
`0x6cac0a8f` 调该接口 +0x10 取得其完整名称，
并经 `0x6cac0aa1 → 0x6cac3a20 → 0x6cac3c30`
用 `0x6cad927c` 查询 IDatasetName。外层 FeatureClassName
已有书签读取器覆盖。关联对象的具体运行类型以及真实 CAD
书签中写出的嵌套名称，仍待原生保存验证。

#### CAD 要素类的嵌套数据集名称

同版 CadFDB.dll 的 `0x6cac4380` 在 `0x6cac4421`
给完整对象安装 CadFeatureDataset 主表 `0x6cada8b4`。
两个构造调用点 `0x6cac4506 / 0x6cac464d` 将该对象作为
第二个参数传给 CadFeatureClass 构造器 `0x6cabfe00`；
`0x6cabff80–0x6cabff83` 将参数存入完整要素类 +0x60。
这与 `0x6cac0a35` 从 IDataset 视图 +0x50 读取的位置一致。

CadFeatureDataset 的主 QI `0x6cac6000` 在
`0x6cac6021` 为 IDataset 返回完整对象 +0x1c，其表
`0x6cada944` 的 get_FullName 为 `0x6cac4970`。
`0x6cac498d–0x6cac499c` 以 `0x6cada9f8` 的
CLSID 创建 FeatureDatasetName
（`{198846CF-CA42-11D1-AA7C-00C04FA33A15}`）。
上述构造路径下，书签的 FeatureClassName 因此使用这一
已支持的嵌套名称类。仍缺 ArcMap 10.1 实际保存的非空 CAD
书签，尚未执行 ArcMap/QGIS 人工验收。

#### CAD 数据集的工作空间名称分派

在同版 CadFDB.dll 中，CadFeatureDataset 构造器
`0x6cac4380` 用 `0x6cab6530` 从传入对象查询
`0x6cad924c` 所指接口，将结果存入完整对象 +0x38。
`0x6cac4970` 的关联名称路径在 `0x6cac4a4f` 取的
正是这一成员（IDataset 视图 +0x1c）。它于
`0x6cac4a67` 查询关联对象的 IDataset，在
`0x6cac4a92` 调用 get_FullName。接着
`0x6cac4a9d → 0x6cab6500 → 0x6cab65a0` 使用
`0x6cad925c` 中的 IWorkspaceName IID
`{FADD975C-E36F-11D1-AA81-00C04FA33A15}` 查询结果，
`0x6cac4ae6` 将成功取得的接口传给
FeatureDatasetName 的 WorkspaceName setter。

调用链确认了工作空间槽所请求的接口。具体持久化子类取决于
构造器接收的关联对象。真实 CAD 书签及 ArcMap/QGIS 人工验收
仍待验证。

#### CAD 工作空间打开路径所用的名称类

同版 CadFDB.dll 的 CadWorkspace RTTI 将 `+0x30`
视图对位到 `0x6cadb5f0`，表中 `+0x1c` 指向
`0x6caca130`。该入口在 `0x6caca203–0x6caca20b`
减去该视图偏移，把完整 CadWorkspace 作为第二个参数传给
CadFeatureDataset 构造器。构造器查询的 IID 与
CadWorkspace 主 QI `0x6cacc2f7` 所用常量逐字节一致，
命中返回对象 +0x28。

随后 CadFeatureDataset 查询关联对象 IDataset 时，
CadWorkspace 在 `0x6cacc40f` 返回 +0x40 视图。
其表 `0x6cadb6bc` 的 get_FullName 是 `0x6caca6a0`。
该入口经 `0x6caca6c8 → 0x6caccd30` 创建标准
WorkspaceName（`0x6cadb8ac`，
`{5A350011-E371-11D1-AA82-00C04FA33A15}`）。
这条工作空间打开路径的三层名称都已有读取器覆盖。
真实 CAD 书签的对象字节及 ArcMap/QGIS 人工验收仍待验证。

构造回归 `feature_bookmark_reads_cad_dataset_and_workspace_chain`
从书签宿主入口读取三层新对象，检查各对象键、FeatureClassName 的
第二选择子、书签名称和宿主后继字节。逐字节截断用例验证游标及引用
登记均回滚。该回归使用按原生结构构造的字节。

### ArcSDE 要素类的名称创建

核对 SdeFDB.dll x86 固定版本资源 10.1.0.3035，映像基址
`0x7e770000`，SHA-256
`6b56d69e3e32736f08716c11f402bb90e9f67c74ed4e7cc017de1f9f3e6aeed0`。
SdeClass RTTI 绑定 +0x28 视图至 `0x7e888414`；IDataset
查询 `0x7e781317–0x7e781337` 从 +0x10 视图计算该地址。
表的 +0x10 指向 get_FullName `0x7e7852d0`。

该入口在普通要素分支依 `+0x1e8` 选择 FeatureQueryName 或
FeatureClassName（`0x7e8893b0 / 0x7e889390`），表分支选择
TableQueryName 或 TableName（`0x7e8893a0 / 0x7e889380`）。
当对象 `+0x3c1 / +0x3c0` 标志任一非零时，
`0x7e785419 → 0x7e7b3cb0` 使用 `0x7e8893c0` 创建
RasterCatalogName。五类均已有书签名称读取器。仍需实档或
运行证据确定书签绑定的 SdeClass 实例实际触发的分支。

### OleFDB 要素类的名称创建

核对 OleFDB.dll x86 文件版本 10.1.0.3035，映像基址
`0x7b490000`，SHA-256
`1123c3547b5bcd3b7385d87a9d30568a695d89b27ff6a820fabffd9a125453c2`。
OleDBClass RTTI 将 +0x28 视图绑定到 `0x7b4f25cc`。
IDataset 查询 `0x7b4960c7–0x7b4960e7` 从 +0x10
视图计算该地址。表的 +0x10 指向 `0x7b499f50`。

普通要素分支在 `0x7b499fad / 0x7b499fb4` 传入
`0x7b4f30b4 / 0x7b4f3094`，分别创建 FeatureQueryName
和 FeatureClassName。表分支在 `0x7b49a06c / 0x7b49a073`
传入 `0x7b4f30a4 / 0x7b4f1218`，分别创建
TableQueryName 和 TableName。栅格目录分支
`0x7b49a0a6 → 0x7b4a1380` 从 `0x7b4f30c4`
取 RasterCatalogName CLSID。这五种名称都已有书签读取器。
真实个人地理数据库书签及 ArcMap/QGIS 人工验收仍待验证。

### SQL 查询要素类的名称创建

复算 SqlFDB.dll x86 文件版本 10.1.0.3035，SHA-256
`fb440a01e9435947892f0ad9cbb76aaf1cd7ca40c09e5cea0cdba11c23294b8b`。
SqlClass 主 QI `0x7fee16a0` 在 `0x7fee17fb` 比较
IDataset IID，并在 `0x7fee1819` 返回完整对象 +0x18。
该 RTTI 视图的表 `0x7ff2eff4` 的 get_FullName 为
`0x7fedd890`。另一个 +0x28 视图的同偏移槽指向
错误辅助入口 `0x7fee02d0`，不能用来判断 SqlClass 的名称类。

get_FullName 在 `0x7fedd8b5` 判断接口相对 +0x76 字节，
非零使用 `0x7ff2df60` 的 DBTableName CLSID，零使用
`0x7ff2f5dc` 的 QueryTableName CLSID。两条路径均在
`0x7fedd8cd` 创建对象，两类都已接入书签读取器。
实际 SQL 要素书签的保存字节和 ArcMap/QGIS 人工验收仍待核对。

### Coverage 要素类的名称创建

核对 CoverageFDB.dll x86 固定文件版本 10.1.0.3035，SHA-256
`d467ccf6733ab083b3cd5fdd783965c25968290285e23f98dc264508527a7270`。
FeatureClass 的 +0x10 视图在 `0x6e0d6138` 比较
`0x6e180e84` 的 IDataset IID，并于 `0x6e0d6152` 返回
完整对象 +0x28。RTTI 对位显示 FeatureClass、ArcFeatureClass、
AnnotationFeatureClass、FileFeatureClass 的 +0x28 表分别为
`0x6e1825ac / 0x6e17e6ec / 0x6e150ea4 / 0x6e18387c`。
它们的 get_FullName 槽均指向 `0x6e0d6e60`。

该入口在 `0x6e0d6e80–0x6e0d6e8d` 用 `0x6e1820bc`
的 CLSID `{72F77DE8-122A-11D3-9F31-00C04F79927C}`
创建 CoverageFeatureClassName，已有书签读取器覆盖。
真实 Coverage 书签的保存字节及 ArcMap/QGIS 人工验收仍待验证。

### PC Coverage 要素类的名称创建

核对 PCCoverageFDB.dll x86 固定文件版本 10.1.0.3035，SHA-256
`bdf1209e6d49166eaedf7f08ea348d8dadaceda70b7ccec657a4ebe38381ede6`。
`0x7b77bf97` 比较 IDataset IID，命中后在 `0x7b77bfb5`
返回完整对象 +0x10。PE RTTI 对位 FeatureClass、
ArcFeatureClass、AnnotationFeatureClass、PointFeatureClass、
PolygonFeatureClass、TicFeatureClass 的该接口视图；六表的
+0x10 都指向 `0x7b77e9d0`。

该入口在 `0x7b77e9ed–0x7b77e9fa` 使用 `0x7b78db4c`
的 CLSID `{198846D0-CA42-11D1-AA7C-00C04FA33A15}`
创建通用 FeatureClassName，已有书签读取器覆盖。
普通 Coverage 模块的外层名称类见上一节。PC Coverage 的
实际书签字节及 ArcMap/QGIS 人工验收仍待验证。

### VPF 要素类的名称创建

核对 VpfFDB.dll x86 固定文件版本 10.1.0.3035，SHA-256
`ea437aef9f0ab9e5610715025e79bbefa19c8ea7b41eae6f5922e2746b081324`。
VpfFeatureClass 主 QI 在 `0x80c1f917` 比较 IDataset IID，
命中后由 `0x80c1f931` 返回完整对象 +0x10。RTTI 对位该视图
的表为 `0x80c3def4`，get_FullName 槽指向 `0x80c1e5e0`。

该入口在 `0x80c1e615–0x80c1e620` 使用
`0x80c3c9e8` 的 CLSID `{198846D0-CA42-11D1-AA7C-00C04FA33A15}`
创建标准 FeatureClassName，已有书签读取器覆盖。随后
`0x80c1e6eb` 查询关联对象的 IDataset，`0x80c1e71f`
取得其完整名称。仍需核对关联对象的嵌套名称类型及真实
VPF 书签的保存结果。

#### VPF 书签的嵌套数据集名称

同版 VpfFDB.dll 中，VpfCoverage 构造器 `0x80c165d0`
在 `0x80c16688` 安装 +0x10 虚表 `0x80c3d898`，
随后在 `0x80c168d8 / 0x80c169fb` 将完整 VpfCoverage
作为第二个参数传给 VpfFeatureClass 构造器 `0x80c1e070`。
后者在 `0x80c1e1a6` 把该指针存到完整对象 +0x4c，
与前述书签名称路径读取的接口相对 +0x3c 相符。

VpfCoverage 的主 QI 在 `0x80c18317` 比较 IDataset IID，
并于 `0x80c18331` 返回完整对象 +0x18。其表
`0x80c3d8cc` 的 get_FullName 为 `0x80c16d10`，
在 `0x80c16d2e–0x80c16d39` 使用 `0x80c3c830`
的 CLSID `{198846CF-CA42-11D1-AA7C-00C04FA33A15}`
创建 FeatureDatasetName。书签读取器已覆盖这一嵌套类型。
真实 VPF 书签的保存字节及 ArcMap/QGIS 人工验收仍待验证。

#### VPF 数据集的工作空间名称槽

同版 VpfFDB.dll 的 VpfWorkspace 打开路径在
`0x80c32352–0x80c32359` 将接口指针减去 0x18，
把完整工作空间传给 VpfCoverage 构造器。该构造器经
`0x80c166e0–0x80c166f3 → 0x80c15630` 查询传入对象，
将接口保存在 VpfCoverage 完整对象 +0x3c。
FeatureDatasetName 生成路径 `0x80c16ddd` 从
IDataset 视图 +0x24 取该成员，于 `0x80c16df1`
查询 IDataset，再在 `0x80c16e18` 调用 get_FullName。

`0x80c16e23 → 0x80c15600 → 0x80c11a50` 用
`0x80c3c8a0` 查询所得名称的 IWorkspaceName 接口。
成功后 `0x80c16e70` 调用 FeatureDatasetName 的
WorkspaceName setter。

进一步核对 VpfWorkspace 主 QI `0x80c33c30`，IDataset
匹配点 `0x80c33cff` 在 `0x80c33d1d` 返回完整对象
+0x20。该视图的 RTTI 虚表 `0x80c3ecac` 在 +0x10
指向 `0x80c326d0`。此入口经 `0x80c326f8 → 0x80c34650`
用 `0x80c3cda8` 的 CLSID
`{5A350011-E371-11D1-AA82-00C04FA33A15}` 创建标准
WorkspaceName。先前引用的 `0x80c31890` 属于 +0x10
视图，读取缓存的行为不适用于这里的 IDataset 派发。
因此这条 VPF 路径使用的三层名称均已有读取器覆盖。
真实 VPF 书签的保存字节及 ArcMap/QGIS 人工验收仍待验证。

#### PC Coverage 的嵌套数据集名称

同版 PCCoverageFDB.dll 在 `0x7b77e505` 将
要素类构造器的第二参数存入完整对象 +0x44。
`0x7b77ea9c` 从 IDataset 视图 +0x34 读取该成员，
在 `0x7b77eac2` 查询关联对象的 IDataset，然后于
`0x7b77eaef` 调用其 +0x10 槽。

当关联对象为 Coverage 时，主 QI `0x7b773db0`
在 `0x7b773dd1` 返回 +0x14 的 IDataset 视图。
该视图表 `0x7b78cdac` 的 get_FullName 为
`0x7b772b70`，在 `0x7b772b8e–0x7b772ba3`
用 `0x7b78cf00` 的 CLSID
`{198846CF-CA42-11D1-AA7C-00C04FA33A15}`
创建标准 FeatureDatasetName。书签读取器已覆盖这一嵌套类型。
其他构造参数来源、工作空间子槽与实际书签仍待核对。

#### PC Coverage 工作空间打开路径

同版 PCCoverageFDB.dll 的打开路径在
`0x7b7853af–0x7b7853b4` 将工作空间接口减去 0x18，
把完整 Workspace 对象传给 Coverage 构造器 `0x7b7727c0`。
构造器将其存到 +0x44（`0x7b7728a1`）。Coverage 的
get_FullName 从 IDataset 视图 +0x30 取该指针，经
`0x7b772c66 → 0x7b775440` 查询 IDataset，在
`0x7b772c8e` 调用其 get_FullName。

Workspace 对 IDataset 的 QI 在 `0x7b78458d`
返回 +0x20 视图。表 `0x7b7bbb4c` 的 get_FullName
`0x7b785a90` 经 `0x7b787520` 以 `0x7b78e72c` 的
CLSID 创建标准 WorkspaceName。Coverage 于
`0x7b772c99` 查询 IWorkspaceName，在 `0x7b772ce2`
写入 FeatureDatasetName。该打开路径的三层名称均已有读取器
覆盖。真实书签的保存字节及 ArcMap/QGIS 人工验收仍待验证。

### 本地 MXD/MXT 书签实档筛查

从仓库样本及本地已提取文件按 SHA-256 去重，使用
cfb 0.7.3 打开 155 份 CFB 格式 MXD/MXT 候选。
扫描全部 5664 条逻辑流，未检出 FeatureBookmark 的
CLSID `{EC65B35B-4342-11D2-AE22-080009EC732A}`。
另有 263 份同扩展名或带扩展名后缀的文件无 CFB 签名。
哈希清单用 NUL 分隔，覆盖文件名含转义字符的样本。
筛查范围为可打开的本地 CFB 及其未解码的流字节，
仍缺真实非空 FeatureBookmark 宿主。

### 默认书签的原生 DLL 保存探针

在独立 Wine 前缀用 x86 PE 探针装载同摘要 Map.dll
10.1.0.3035。通过 DllGetClassObject 创建默认
FeatureBookmark 的 IPersistStream 视图，再调用 +0x18 的
Save，将结果写入 CreateStreamOnHGlobal 的内存流。
探针退出码为 0，输出 28 字节。前 2 字节为版本 1，
接着是 4 字节零 FeatureId、16 字节空对象标记和
6 字节空字符串编码（长度 2，随后 UTF-16 零字符）。

该结果确认默认书签的空名称写侧行为，并验证同版 Map.dll
可在隔离前缀用于后续非空名称探针。尚未绑定要素类，
也未执行 ArcMap 工程保存或 QGIS 验收。

### 非空书签的原生保存探针

沿用隔离 Wine 前缀和同版 Map.dll、GdbCore.dll、SystemCore.dll。
受控要素类接口仅实现这条保存链所需的 IDataset 查询和
get_FullName，返回由 GdbCore 类工厂创建的真实 FeatureClassName。
通过 IFeatureBookmark 设置要素类与 FeatureId 42 后，原生 Save
恰调用一次 get_FullName。使用 SystemCore ObjectStream 时
写出 86 字节，名称对象键为 0，名称体为 v2。直接用普通 IStream
时写出 82 字节，省略对象键，因此只把带键版本用于 MXD 读取回归。

新增测试直接使用带键探针输出，核对书签入口读取到名称对象及
后继字节边界。要素类接口是探针替身，真实数据源打开及 ArcMap
工程保存仍待验证。

将同一探针的返回对象换成 GdbCore 10.1.0.3035 类工厂
创建的默认 FeatureQueryName。Save 仍只调用一次
get_FullName，带键对象流写出 108 字节，外层 FeatureId
为 42，名称对象为键 0 的 v2 体。Rust 回归直接读该输出，
验证名称类型、引用登记和后继字节边界。

FileGDB.dll 专用 FgdbFeatureClassName 探针在 Wine 中
发生空地址读取并超时，未取得该类的原生字节。上述结果只
覆盖默认 FeatureQueryName 的书签保存路径，仍缺真实数据源
及 ArcMap 工程保存验证。

重试 FileGDB 探针时，通过 GdbCore 的 DllGetClassObject
取得通用 FeatureClassName 工厂，并以 CoRegisterClassObject
在探针进程内登记。这样 FileGDB 构造器可创建其委派实例。
同一书签替身绑定路径随后由 Map.dll 及 SystemCore ObjectStream
成功保存 90 字节。名称键为 0，FileGDB 外层 v1，内联通用
名称体 v2。Rust 回归直接读取该输出，验证外层版本、对象键和
后继边界。该证据覆盖两个名称体的原生委派，实际 FileGDB
要素类打开和 ArcMap 工程保存仍待核对。

同一原生探针另测 GdbCore 类工厂创建的默认 QueryTableName。
书签调用一次 get_FullName 后 Save 返回成功，但带键对象流
仅写出 28 字节，FeatureId 为 42，名称槽为 16 字节空标记。
因此这个默认实例不能提供非空 SQL 查询名称的回归字节。
带工作空间及查询描述的已配置实例仍待运行验证。

CoverageFeatureClassName 探针在隔离 Wine 前缀中两次超时。
第二次的阶段标记已到 CoverageFDB LoadLibraryA 返回点，
尚未到类工厂取得成功后的标记。未取得该类的保存输出。

### 默认 QueryTableName 为何写出空槽

同版 GdbCore.dll 探针确认，默认 QueryTableName 可以查询
IPersistStream，直接向 SystemCore ObjectStream 保存时输出
52 字节的 v2 对象体。它也实现 IDocumentVersionSupportGEN，
QI 在 `0x709331d1` 匹配该 IID，返回完整对象 +0x24。
RTTI 表 `0x70ac5110` 的 +0x0c 为 `0x70932690`。
版本索引 0–3 的查询成功并报告不支持，4–5 返回 E_FAIL。
对后两者，汇编 `0x709326bc–0x709326c2` 在接口相对
+0x20 的指针为空时直接返回 E_FAIL。

这解释了直接 Save 与完整书签保存的差别。默认实例可以产生
对象体，但在带文档版本的书签对象流中未通过版本支持查询，
最终只出现空槽。已配置实例的支持判断及真实 SQL 书签仍待验证。

版本检查中的 +0x20 指针按 IDocumentVersionSupportGEN
视图换算为完整对象 +0x44，与 QueryTableName 的
WorkspaceName 成员一致。`0x709326e4` 调
IWorkspaceName +0x2c。10.1 Geodatabase 互操作元数据
的成员序将该槽定名为 get_ConnectionProperties。
`0x7093270e` 随后向属性集查询 `0x70ac4fe8` 的
UTF-16 字符串 DBCLIENT。该查询成功时标记支持，
失败时版本索引至少为 5 的分支仍标记支持。
这说明空工作空间指针与缺少 DBCLIENT 属性属于两个不同分支。

用原生 WorkspaceName 和空 PropertySet 配置探针时，
Wine 发生空地址读取，未得到完整书签字节。上述条件已静态
对位，尚缺已配置对象的成功运行和真实 SQL 书签验收。

重试时在探针进程内注册 SystemCore PropertySet 工厂。
通过 ConnectionProperties setter 的路径在 setter 返回前
触发空地址读取。改用 WorkspaceName 的 IPersistStream::Load
装入带空 PropertySet 的构造体后，Load 返回成功，但随后
调用 get_ConnectionProperties 时仍触发空地址读取，尚未进入
书签 Save。阶段标记将这两次失败定位到工作空间属性配置和
读取，不能据此判断已配置 SQL 书签的持久化行为。

静态核对 IWorkspaceName 的 QI `0x70a26e69` 与
+0x20 表 `0x70ada8cc`，ConnectionProperties 的 setter
和 getter 分别为 `0x70a275f0`、`0x70a276b0`。
setter 在 `0x70a2762b` 调用取得的克隆接口；getter 在
`0x70a27748–0x70a27761` 也取克隆接口并调用。
两条路径都涉及克隆，故类工厂登记成功不足以确认
工作空间属性已正确初始化。

受控 IWorkspaceName 接口将 ConnectionProperties getter 指向原生空
PropertySet，其余 QI 转交给原生 WorkspaceName。探针由此通过配置并进入
FeatureBookmark Save。Wine 中的空地址读取映射至同版 GdbCore
WorkspaceName Save 的 `0x70a27f02`。指令在 `0x70a27efb` 请求
持久化视图 +0x30 所指对象的接口，紧接着解引用空接口指针。
在构造输入中补入 ShapefileWorkspaceFactory CLSID 并在进程内注册
该工厂后，WorkspaceName Load 阶段抛出 C++ 异常 `0xe06d7363`，
未再次到达 Save。仍缺有效工作空间配置和非空原生书签字节，
该结果未验证 ArcMap 工程中的 SQL 书签。

#### IGPValue 槽中的 DEMapDocument 和 DEDiskConnection

在 32 位 Wine 中，使用上文同摘要的 FileDataElements.dll
10.1.0.3035。分别由原生类工厂取得 DEMapDocument
`{C0BED5D9-13E2-469B-A7D8-22704B0C8630}` 与
DEDiskConnection `{8E5E855A-7D60-4CE1-AFD0-45929C9F492C}`
的 IPersistStream，再查询 IGPValue
`{92EE08B6-C757-4178-803C-67CD665AC801}`。两类均返回
S_OK 和非空指针。复核其持久化表 `0x6f9db2b8`、
`0x6f9d9f80`，Load 槽均是 `0x6f9c3b90`，
复用文件数据元素的版本字段和内联 DataElement。

共享 IGPValue 分派现读取这两类的新对象和回引。
构造回归比较 IDataElement 与 IGPValue 的读出结果，
检查后继字节、有效回引和截断错误。真实编码值域宿主及
ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的目录数据元素

沿用同摘要 FileDataElements.dll 10.1.0.3035 的 32 位 Wine
类工厂探针。DECatalogRoot、DERemoteDatabaseFolder 和
DESpatialReferencesFolder 的 IPersistStream 实例均对 IGPValue
`{92EE08B6-C757-4178-803C-67CD665AC801}` 返回 S_OK 和非空指针。
它们的持久化表 `0x6f9d8f34`、`0x6f9db84c`、`0x6f9dbf8c`
共用 Load `0x6f9c3b90`，因此共享 IGPValue 槽复用现有
文件数据元素读取器。回归覆盖新对象、同键回引、截短和后继字节。

同批探针确认 DEPrjFile 和 DETextFile 也返回 IGPValue，
两类有不同持久化路径，其专有字段分派仍待接入。
真实编码值域宿主与 ArcMap/QGIS 人工验收尚待验证。

#### IGPValue 槽中的 DEPrjFile

同批原生接口探针对 FileDataElements.dll 10.1.0.3035
的 DEPrjFile 返回 IGPValue S_OK。持久化表 `0x6f9db56c`
的 Load `0x6f9c17c0` 在文件数据元素基类后通过
`0x6f9c181d` 读 ISpatialReference。共享 IGPValue 槽复用
文件体和空间参考读取器，并在投影文件值中保留空间参考对象。
构造回归比较 IDataElement 与 IGPValue 的非空空间参考、
对象键、回引、后继字节及截短错误。真实编码值域宿主及
ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DETextFile

同批 FileDataElements.dll 10.1.0.3035 探针由原生类工厂取得
DETextFile 的 IPersistStream，再查询 IGPValue 返回 S_OK。
持久化 Load `0x6f9c4890` 的 v1 使用 DataElement，
v0 和 v2 使用紧凑 DETableBase。IDataElement 与 IGPValue
入口共用同一个版本化读取器，结构化保留对应的基类。
构造回归比较三个版本在两种槽中的结果，覆盖回引、
逐字节截断和后继边界。真实编码值域工程及 ArcMap/QGIS
人工验收仍待验证。

#### IGPValue 槽中的 DbaseTable 和 VPFTable

32 位 Wine 中，同摘要 FileDataElements.dll 10.1.0.3035
的 DEDbaseTable 和 DEVPFTable 原生类工厂均提供 IPersistStream，
由该视图查询 IGPValue 均返回 S_OK 及非空接口。
两类持久化表 `0x6f9d9ae4` 和 `0x6f9dceac` 共用 Load
`0x6f9badf0`，正文为无符号版本 short 加紧凑 DETableBase。
IDataElement 与 IGPValue 入口复用文件表正文读取器。回归比较
两种入口的对象体，覆盖回引、截断和后继字节。
真实编码值域宿主及 ArcMap/QGIS 人工验收尚待验证。

#### IGPValue 槽中的 DEArcInfoTable

FileDataElements.dll 10.1.0.3035 的原生 DEArcInfoTable
IPersistStream 实例在 32 位 Wine 中查询 IGPValue 返回 S_OK。
持久化表 `0x6f9d7d10` 的 Load `0x6f9b2bf0` 在紧凑表体后
从 `0x6f9b2c4c` 读出有符号项目数，再加载 IGPArcInfoItem。
共享 IGPValue 槽复用文件表和项目列表读取器，保留原始计数和键。
构造回归覆盖非空列表、列表内回引、表对象回引、后继字节及截短。
真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DETableInfo

32 位 Wine 中由同版 FeatureDataElements.dll 原生类工厂创建
DETableInfo 的 IPersistStream 实例，查询 IGPValue 返回 S_OK 及
非空指针。持久化表 `0x6f65ee30` 的 Load 跳板 `0x6f64a4ce`
直接委派紧凑 DETableBase。共享 IGPValue 槽据此读取基类版本，
无需额外派生版本字段。回归比较 IDataElement 和 IGPValue
结果，并验证回引、截短和后继字节。
同批探针也确认 DEFeatureClassInfo 和 DERasterCatalogInfo
提供 IGPValue，其专有分派仍待接入。真实工程人工验收仍待验证。

#### IGPValue 槽中的要素类和栅格目录信息

同批 32 位 Wine 探针通过 FeatureDataElements.dll 10.1.0.3035
原生工厂分别创建 DEFeatureClassInfo 和 DERasterCatalogInfo，
两类从 IPersistStream 查询 IGPValue 均返回 S_OK 及非空指针。
前者持久化表 `0x6f658b58` 经 `0x6f64a28e` 直接委派基类，
后者表 `0x6f65d0d8` 经 `0x6f615610` 先读派生版本再委派。
共享 IGPValue 槽复用 IDataElement 已支持的紧凑要素类体。
构造回归比较两种入口，验证各自版本、回引、截短和后继边界。
真实编码值域宿主和 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DECoverageFeatureClass

在 32 位 Wine 中由同摘要 FileDataElements.dll 10.1.0.3035
原生工厂取得 DECoverageFeatureClass 的 IPersistStream，然后查询
IGPValue，返回 S_OK 和非空接口。持久化表 `0x6f9d9610`
的 Load `0x6f9b9640` 在紧凑要素类基类之后读取 Coverage
专有标量和 IGPArcInfoItem 列表。共享 IGPValue 槽复用
IDataElement 的完整对象体分派。构造回归覆盖非空项目、项目
回引及其键、要素类回引、截短和后继边界。真实编码值域宿主与
ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的关系类数据元素

32 位 Wine 中分别从 FeatureDataElements.dll 10.1.0.3035
类工厂取得 DERelationshipClass 与 DERelationshipClassInfo 的
IPersistStream，两者查询 IGPValue 均返回 S_OK 及非空接口。
两类共用 Load `0x6f619e90`，v5–6 的完整表或紧凑表选择
由具体类决定。共享 IGPValue 槽复用该关系类读取器，保留
表、元数据及后续字段。构造回归比较 v5–6 两类经 IDataElement
与 IGPValue 的结果，并核对新 Indexes 键、关系类回引、后继
字节和截短错误。真实 MXD 宿主及 ArcMap/QGIS 人工验收待验证。

#### IGPValue 槽中的 DEVPFCoverage

32 位 Wine 中，由同摘要 FileDataElements.dll 10.1.0.3035
原生类工厂取得 DEVPFCoverage 的 IPersistStream，再查询
IGPValue，返回 S_OK 与非空接口。持久化表 `0x6f9dcae8`
指向 Load `0x6f9c6e50`，依次进入 DEFeatureDatasetBase
和 DEGeoDataset 的持久化体。共享 IGPValue 分派复用
IDataElement 的读取结果，保留派生版本和两层基类版本，
以及数据集正文。构造回归覆盖两个入口、同键回引、截断和
后继字节。真实编码值域宿主及 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的要素数据集和 Coverage

在 32 位 Wine 中，使用原生类工厂创建 FeatureDataElements.dll
的 DEFeatureDataset 与 FileDataElements.dll 的 DECoverage
（均为 10.1.0.3035）。从两类 IPersistStream 查询 IGPValue
均返回 S_OK 及非空接口。DEFeatureDataset 的
`0x6f64a462 → 0x6e94b280` 委派基类。DECoverage
的 Load `0x6f9b8020` 在地理数据集体之后读取 PropertySet。

共享 IGPValue 槽复用 IDataElement 分派，保留 Coverage 的属性集
及键，并按各自结构保留数据集版本。构造回归核对新对象、
回引和对象后的字节。真实编码值域工程及 ArcMap/QGIS 人工验收
仍待验证。

#### IGPValue 槽中的 TIN 和 LAS

同摘要 FileDataElements.dll 10.1.0.3035 的 DETin、DELasDataset
原生 IPersistStream 实例在 32 位 Wine 中查询 IGPValue，均返回
S_OK 和非空接口。持久化表分别为 `0x6f9dc720`、`0x6f9dabf8`。
TIN 的 `0x6f9c5900` 读地理数据集基类、标量和 IFields 槽；
LAS 的 `0x6f9be580` 只在 v2 读取额外的三个 long 和三个 short。
共享 IGPValue 槽复用已有 IDataElement 读取器。回归比较两种入口
的字段和后继边界，核对 TIN 的字段回引、LAS 的版本分支和两个
数据集的回引。真实编码值域宿主与 ArcMap/QGIS 人工验收尚未验证。

#### IGPValue 槽中的服务数据元素

在 32 位 Wine 中，从 FeatureDataElements.dll、RasterDB.dll
10.1.0.3035 的原生类工厂分别取得 DEServerConnection、
DEGeoDataServer、DEMapServer、DEGlobeServer、DEGPServer、
DEImageServer、DEWCSCoverage、DEWMSMap 的 IPersistStream。
八类查询 IGPValue `{92EE08B6-C757-4178-803C-67CD665AC801}`
均返回 S_OK 和非空接口。

这些类的正文遵循 DEServerObjectBase::Load `0x6e94c430` 的字段
布局。共享 IDataElement 与 IGPValue 读取器解析无符号版本、
DataElement 基类和两个 AfCore String。构造回归覆盖八类各自
的新对象、同键回引、两个非空字符串、后继字节和截断。
真实编码值域宿主及 ArcMap/QGIS 人工验收尚待验证。

#### IGPValue 槽中的拓扑和栅格数据集

FeatureDataElements.dll 10.1.0.3035 的 DETopology 和
DERasterDataset 原生工厂在 32 位 Wine 中提供 IPersistStream，
从该视图查询 IGPValue 均返回 S_OK 与非空指针。
其 Load 入口 `0x6f61f6f0`、`0x6f616870` 分别读取
拓扑规则和栅格存储槽的版本化尾段。共享 IGPValue 槽复用
IDataElement 分派，保留两类各自的尾段。构造回归核对拓扑 v2
规则列表、栅格 v0–2 的存储槽版本门、回引及后继字节。
真实编码值域工程和 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DERasterCatalog

从 FeatureDataElements.dll 10.1.0.3035 的原生类工厂取得
DERasterCatalog 的 IPersistStream，32 位 Wine 中查询 IGPValue
返回 S_OK 与非空接口。持久化表 `0x6f65ccc0` 的 Load
`0x6f615610` 先读目录版本再委派基类。该类构造路径在
`0x6f6149e0` 启用扩展字段，读取完整表和附加尾串。
共享 IGPValue 槽复用 IDataElement 的按类分派。回归覆盖目录
v0–1、对象回引和截断。真实编码值域宿主及 ArcMap/QGIS 人工
验收仍待验证。

#### IGPValue 槽中的 DERasterBand

32 位 Wine 中，由 FeatureDataElements.dll 10.1.0.3035 的
原生类工厂创建 DERasterBand 的 IPersistStream，查询 IGPValue
返回 S_OK 与非空接口。持久化表 `0x6f65c898` 的 Load
`0x6f613350` 读取紧凑表、版本化 NoData、范围和空间参考。
共享 IGPValue 分派复用该正文读取器。回归覆盖 v0–3、
两种入口的完整结果、同键回引、后继字节及截断。
真实编码值域宿主与 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DEGeometricNetwork

在 32 位 Wine 中，从 FeatureDataElements.dll 10.1.0.3035 的
原生类工厂取得 DEGeometricNetwork 的 IPersistStream，查询
IGPValue 返回 S_OK 和非空接口。持久化表 `0x6f65acb8`
指向 Load `0x6f5f9c10`，沿用完整地理数据集和网络尾段。
共享 IGPValue 槽复用 IDataElement 分派，保留三组对象列表
和 v4–6 尾字段。构造回归覆盖 v6、非空权重、权重键、
数据集回引、后继字节及截断。真实编码值域宿主与 ArcMap/QGIS
人工验收仍待验证。

#### IGPValue 槽中的目录数据集和逻辑示意图

32 位 Wine 中，分别用 FeatureDataElements.dll 和 SchematicDB.dll
10.1.0.3035 的原生类工厂取得 DECatalogDataset
`{74549FCD-9FEA-480F-A974-AE003684564D}` 与 DESchematicDiagram
`{0158AF3F-7610-4226-9F88-B34B62A2E97B}` 的 IPersistStream。
两类查询 IGPValue 均返回 S_OK 和非空接口。

共享 IGPValue 分派复用已核实的 IDataElement 正文。目录数据集
保留有符号版本位模式及两个尾部 LONG，逻辑示意图保留 v1
地理数据集之后的文本。回归比较两种入口，验证同键回引、截断
和对象末端。真实编码值域工程和 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的示意数据集和文件夹

在 32 位 Wine 中，由同版 SchematicDB.dll 10.1.0.3035
原生工厂取得 DESchematicDataset 和 DESchematicFolder 的
IPersistStream。两类查询 IGPValue 返回 S_OK 和非空接口。
按前述原生读写证据，两类在版本 1 后委派 DEDataset，正文
到此结束。共享 IGPValue 和 IDataElement 入口复用版本门和
数据集读取器。构造回归覆盖两类的新对象、回引、截短和
后继字节。真实编码值域工程与 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DEMosaicDataset

32 位 Wine 中，由同摘要 RasterDB.dll 10.1.0.3035 原生工厂
取得 DEMosaicDataset 的 IPersistStream，查询 IGPValue 返回
S_OK 和非空接口。持久化表 `0x7c126118` 的 Load
`0x7bfc87f0` 是两种宿主共有的正文入口。编码值分派复用原有
读取器，保留 Variant、名称、目录以及 v4 表槽。
构造回归比较负版本及 v0–4 在 IDataElement 与 IGPValue
中的结果，验证新目录键、表槽回引、数据集回引、截短和后继字节。
实际编码值域工程与 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的工具和工具箱

32 位 Wine 中，GpToolbox.dll 10.1.0.3035 的 DETool 和
DEToolbox 原生工厂均提供 IPersistStream，从该视图查询
IGPValue 返回 S_OK 和非空指针。Load 入口分别为
`0x74f61ba0`、`0x74f63330`。共享 IGPValue 槽复用 IDataElement
的对象读取器，保留工具箱旧基类回退以及新体的 BSTR 尾段。
旧体没有派生版本时，编码值的版本字段取实际读取的 DEDataset
版本。构造回归覆盖两个入口、旧体与三个工具箱派生版本、
回引和后继边界。真实 MXD 宿主及 ArcMap/QGIS 人工验收待验证。

#### IGPValue 槽中的 DECadastralFabric

在 32 位 Wine 中，从同摘要 CadastralFabric.dll 10.1.0.3035
原生工厂取得 DECadastralFabric 的 IPersistStream，查询
IGPValue 返回 S_OK 与非空指针。持久化表 `0x6c2a0174`
的 Load `0x6c251690` 同时适用于两个宿主，编码值分派复用
已核实的完整地籍对象体。构造回归比较 IDataElement 与
IGPValue 读出的字段编辑、编辑键回引、版本化尾段和属性集槽，
并核对地籍对象回引、截断以及后继边界。
真实编码值域宿主及 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DENetworkDataset

32 位 Wine 中，由同摘要 GdbNetwork.dll 10.1.0.3035 原生
工厂取得 DENetworkDataset 的 IPersistStream，查询 IGPValue
返回 S_OK 和非空接口。持久化表 `0x7118f740` 的 Load
`0x70fbc000` 读 v1–4 的网络数据集正文。共享编码值分派复用
现有读取器。构造回归对照 IDataElement 与 IGPValue，覆盖
方向、源、属性、求值器行、属性回引、数据集回引、后继边界与截断。
真实编码值域宿主和 ArcMap/QGIS 人工验收尚待验证。

#### IGPValue 槽中的 DETerrain

在 32 位 Wine 中，Terrain.dll 10.1.0.3035 的原生类工厂
创建 DETerrain `{546543B6-327A-4D3C-AC15-8122C8B6680A}`
的 IPersistStream，查询 IGPValue 返回 S_OK 与非空接口。
共享编码值槽复用已有的 32 位版本分派及正文读取器，结构化
保留 v1–4 旧体和 v5–13 地理数据集体。旧体没有 GPValue
基类字段，编码值的通用基类字段填零，原始版本及旧体字段
保存在对象体中。构造回归比较两种宿主的结果，核对源和层级
列表、版本化尾段、回引和后继字节。
真实编码值域工程及 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DEAddressLocator

32 位 Wine 中，从同摘要 Geocoding.dll 10.1.0.3035 的原生
类工厂取得 DEAddressLocator 的 IPersistStream，查询 IGPValue
返回 S_OK 与非空指针。持久化表 `0x714fb8f4` 的 Load
`0x71375ae0` 读取 v0–2 的版本化配置。共享编码值槽复用既有
读取器，保留旧键值列表、v2 属性集、字段和末尾表槽。构造回归
比较两个入口，检查回引、截断和对象末端。真实编码值域宿主及
ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DERepresentationClass

同版本 RepresentationDB.dll（SHA-256
`e9595cf4febf06df301eb0c1e3eeedf28f694e2d0b16526f61779d0932fe32af`）
的主 QI `0x7cb141f0` 在 `0x7cb142bf..0x7cb142e8`
比对 IGPValue IID `92EE08B6-C757-4178-803C-67CD665AC801`
（常量 `0x7cb413ec`），命中后返回对象 `+0x14` 并 AddRef。
该类的 IPersistStream 仍位于对象 `+0x20`，Load 入口
`0x7cb14930` 与 IDataElement 入口相同，因此共享 IGPValue
槽可直接复用已闭合的 v0–5 对象体读取器。

Rust 在共享编码值分派中接收 DERepresentationClass 新对象，
并按登记类接受同键回引。回归测试对 v0–5 同时比较 IDataElement
和 IGPValue 两种入口，核对规则/属性子对象、对象末端及回引。
真实编码值域宿主及 ArcMap/QGIS 人工验收仍待验证。

#### IGPValue 槽中的 DETable

FeatureDataElements.dll 10.1.0.3035（SHA-256
`7cd1153712d8af23f6c2263b6444c1a77e16b818fb5fb946d0c3d9106be5f429`）
的 DETable 主 QI `0x6f61def0` 在 `0x6f61e041..0x6f61e06a`
比对 IGPValue IID `92EE08B6-C757-4178-803C-67CD665AC801`
（常量 `0x6f658604`），命中后返回对象 `+0x10` 并 AddRef。
DETable 的 IPersistStream 仍位于对象 `+0x1c`，Load 经
`0x6f64a4ce` 转发到 DECoreLib `0x6e94e540`，与 IDataElement
入口读取同一 v0–4 正文和嵌套子槽。

Rust 在共享编码值分派中接收 DETable 新对象，并以登记类校验
同键回引。回归测试从关系类的内联 DETable 正文构造独立对象，
分别经 IDataElement 和 IGPValue 读取，核对版本、`DETableBase`
尾部、Indexes 子槽及回引。真实编码值域宿主及 ArcMap/QGIS
人工验收仍待验证。

## FeatureBookmark 的 IMS 服务名称

前轮 IName 类型库审计去重得到 59 个实现类。55 类已由现有
名称体分派覆盖；`UnknownDatasetName` 与 `SdeRasterTableName`
已有原生证据证明没有可用 IPersistStream；剩余可直接回读的
两类是 `IMSServiceNameClass`
`{630F3DE8-E213-4A5E-AC01-2BD5BCD646B6}` 与
`IMSMetadataServiceNameClass`
`{D2B6FCE3-3F56-478B-8125-177B3373A634}`。本轮据此闭合
FeatureBookmark 的 IName 实现清单，同时保留前两类明确停止边界。

核对 `ImsWorkspaceFactory.dll` 固定文件版本 10.1.0.3035，
SHA-256
`61853a7f308299a4e13d5dd65a8b6ca47bd569805f4afa6c2975d5494f76581b`。
`IMSServiceName` 的主 QI 为 `0x78145f10`，IName 返回完整
对象 `+0x24`，IPersistStream 返回 `+0x2c`；持久化虚表
`0x78151244`，GetClassID `0x78147f10`，Load `0x78148170`，
Save `0x78147f50`。`IMSMetadataServiceName` 的主 QI 为
`0x781429f0`，IName 返回 `+0x14`，IPersistStream 返回
`+0x18`；持久化虚表 `0x78150be0`，GetClassID
`0x78142380`，Load `0x78143400`，Save `0x78142db0`。

两个 Load 均先读有符号 short 版本，原生按大于上限拒绝；
本读取器同时拒绝负版本位模式，较原生更严。所有字符串调用
AfCore 自由函数 `ReadString 0x68a7b7a0`，布局是
`[UTF-16 码元数:4]`；非零时随后写该数量的 UTF-16 码元和
一个终止零。这与 `String::Read` 的“包含终止零的字节数”
布局不同。带对象值的槽调用 `Variant::Read(false)`；AfCore
`0x68a7c6fd` 明确在 VARTYPE 后跳过 14 字节保留区，故 Rust
接入已有的带保留区 ObjectStream Variant 读取器。

`IMSServiceName` Load 的版本段为：

1. 版本 short，上限 7；
2. 两个 `ReadString`；
3. int32；
4. 版本 ≥2：`ReadString`；
5. 版本 ≥2：`Variant::Read(false)`；
6. 版本 ≥3：int32；
7. 版本 ≥4：short；
8. 版本 ≥5：short；
9. 版本 ≥6：int32。

`IMSMetadataServiceName` 的版本 short 上限 15。两个版本共用前
三段，版本 ≥2 至 ≥5 与上类相同；之后依次为版本 ≥6 的三个
`ReadString`、版本 ≥7 的三个只读废弃字符串、版本 ≥8 的三个
字符串、版本 ≥9 的六个字符串和 `short ×2 + int32`。版本 ≥10
通过 `LoadObject` 请求 IEnvelope（GUID 常量 `0x78150d88`
解码为 `{1B077914-C538-11D0-92D2-00805F7C28B0}`），读取器只
接受空标记、Envelope 回引或已闭合的 Envelope 新对象。版本 ≥11
读 1 字节，版本 ≥12 读 int32，版本 ≥13 读字符串，版本 ≥14 读
int32；版本 15 没有额外字段。

Rust 在 `BookmarkNameEntry10_1` 中增加两类名称体，复用
ObjectStream 引用表、带保留区 Variant 和 Envelope 读取器。回归
覆盖 `IMSServiceName` v0–7、`IMSMetadataServiceName` v0–15、
空字符串、v10 Envelope 新对象和同键回引、未知 Envelope 类停止、
后继字节以及每个版本的逐字节截断回滚。测试字节按本轮原生
读写布局构造，不等同真实 MXD 宿主验证；本地历史候选仍未检出
FeatureBookmark，ArcMap 10.1 与 QGIS 人工验收尚未执行。

###### 容器模式写入 LongArray

沿用 10.1.0.3035 GpObjects.dll 的 GPContainerSchema Save
`0x746a3750`、AdditionalChildren setter `0x746a3120` 和
SystemCore 原生 ObjectStream。32 位 Wine 中，从 SystemCore
工厂创建 LongArray `{98BFB808-E91F-11D2-9F81-00C04F8ECE27}`，
用其 IPersistStream 加载构造的 v1 数组 `[42, -7]`，
再把同一实例两次追加到 AdditionalChildren。Load、setter
和 Save 均返回 S_OK。原生输出 86 字节，模式键为 0，
第一个子项以键 1 写出 14 字节数组正文，第二项为同键回引。

Rust 复用 LongArray 正文读取器。回归使用原生输出检查两个
有符号值、回引、后继字节及截断。真实 MXD 宿主、其他子类和
ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 DoubleArray

沿用 10.1.0.3035 GpObjects.dll 的 GPContainerSchema Save
`0x746a3750`、AdditionalChildren setter `0x746a3120` 和
SystemCore 原生 ObjectStream。在 32 位 Wine 中从 SystemCore
工厂创建 DoubleArray `{60C06CA7-E09E-11D2-9F7B-00C04F8ECE27}`，
通过 IPersistStream 加载构造的 v1 数组 `[1.25, -2.5]`，再将同一
实例追加两次。Load、setter 和 Save 均返回 S_OK。原生输出为
94 字节，容器键为 0，第一个子项以键 1 写出 22 字节正文，第二个
子项使用同键回引。

Rust 复用 DoubleArray 正文读取器。回归按原生输出重建字节，核对
数组值、回引、后继字节和截断。其他子类、真实 MXD 宿主以及
ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 Envelope

沿用 10.1.0.3035 GpObjects.dll 的 GPContainerSchema Save
`0x746a3750`、AdditionalChildren setter `0x746a3120` 和
SystemCore 原生 ObjectStream。在 32 位 Wine 中从同版 Geometry.dll
（SHA-256 `c57d154f207ee249adc69136574cf274771370ff93a15eb0be5682ce828f0d47`）
工厂创建 Envelope `{30707212-52D5-11D0-A8F2-00608C85EDE5}`，
用 Load `0x71869b60` 读取 v1 四坐标 `[1, 2, 7, 9]`，再将同一实例
加入 AdditionalChildren 两次。Load、setter 和 Save 均返回 S_OK。

原生输出为 126 字节。Envelope Save `0x71869da0` 以键 1 写出 v3
的 54 字节正文，属性标志为 0，空间参考为空。第二项复用同一对象键。
Rust 复用 Envelope 正文读取器及宿主键表。回归覆盖坐标、回引、后继
字节和逐字节截断。容器中其余持久化类和真实 MXD 宿主仍待验证，
ArcMap/QGIS 人工验收尚未执行。

###### 容器模式写入 Point

复用同版 GpObjects.dll 的 AdditionalChildren setter
`0x746a3120`、Save `0x746a3750` 和 SystemCore ObjectStream。
在 32 位 Wine 中从上述同摘要 Geometry.dll 10.1.0.3035
的类工厂创建默认 Point `00A5CB41-52DA-11D0-A8F2-00608C85EDE5`，
同一实例加入数组两次。工厂、setter 和 Save 均返回 S_OK。

输出共 114 字节，第一项为键 1 的 Point v2，含长度 20 的
点记录和空空间参考，第二项仅写同键对象头。Rust 复用
Point 对象体读取器和宿主引用表。回归使用原生输出的字节，
核对后继字节和逐字节截断。真实 MXD 宿主与 ArcMap/QGIS
人工验收仍待验证。

使用同一探针的保存输出做原生回读。进程内登记 GPContainerSchema、
Array 和 Point 的类工厂，在 114 字节记录后追加 `0xa5`，
以新建的 SystemCore ObjectStream 从起点请求 IGPContainerSchema。
原生 Load 和 AdditionalChildren getter `0x746a30e0` 均返回
S_OK。数组计数为 2，两项返回相同的非空接口指针，底层流
下一字节为 `0xa5`。这验证了 Point 的原生读取边界和回引。

GpObjects 在 `0x746a36e5` 调 LoadObject，请求
`0x747a426c` 的 IPersistStream IID，随后在
`0x746a3700` 追加所得接口，无额外的 IDataElement 查询。
因此 Point 可以通过实际子槽回读。其余 IPersistStream 类
和实际文档中的子项分布仍需验证。

###### 容器模式写入 Multipoint

沿用 Point 的同版 DLL 和 32 位 Wine 内存流探针，把子项换为
Geometry.dll 的 Multipoint `00A5CB40-52DA-11D0-A8F2-00608C85EDE5`。
同一实例加入两次，原生保存共 134 字节。键 1 的第一项为
v2，含长度 40 的形状记录、零点计数和空空间参考；第二项
仅写同键对象头。换用新的 ObjectStream 回读返回 S_OK，
AdditionalChildren 返回两个相同的非空接口指针，底层流
下一字节为 `0xa5`。

Rust 复用 Multipoint 正文读取器及宿主引用表，回归覆盖原生
输出、同键回引、后继字节和逐字节截断。真实 MXD 宿主与
ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 Polyline 和 Polygon

同一 32 位 Wine 探针改用 Geometry.dll 10.1.0.3035 的
Polyline `30707210-52D5-11D0-A8F2-00608C85EDE5` 和
Polygon `00A5CB42-52DA-11D0-A8F2-00608C85EDE5`。
每次均把同一个默认实例加入 AdditionalChildren 两次。
原生分别写出 138 字节，首项为键 1 的 v2 对象，形状记录
长 44 字节，部件和点计数均为零，空间参考为空。次项写同键
对象头。新建 ObjectStream 回读均返回 S_OK，两个数组项
指向同一对象，底层流后继字节仍为 `0xa5`。

Rust 复用对应几何体读取器。回归覆盖两类原生对象的边界、
同键回引及逐字节截断。真实 MXD 宿主与 ArcMap/QGIS 人工
验收仍待验证。

###### 容器模式写入 GeometryBag

用同版 Geometry.dll 10.1.0.3035 与 32 位 Wine 创建默认
GeometryBag `10B5F5C0-3781-11D2-BCC5-0000F875BCCE`，
将同一实例加入 AdditionalChildren 两次。原生写出 111 字节。
首项为键 1 的 v1 对象，成员计数为零，缓存几何和空间参考均为空，
末尾标志为 0。次项复用同一键。独立 ObjectStream 回读返回
S_OK，两个数组项得到同一非空接口，后继字节仍为 `0xa5`。

Rust 通过带键几何体读取器接入；测试覆盖原生输出、回引和
逐字节截断。真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式回读 MultiPatch

在同一 32 位 Wine 探针中，构造 234 字节记录：容器键 0、
MultiPatch 键 1 的 v2 三角带（140 字节形状记录、三个 XYZ 点、
空空间参考），及同类同键回引。注册容器、Array 与 Geometry.dll
10.1.0.3035 的 MultiPatch 工厂。原生 ObjectStream Load 与
AdditionalChildren getter 均返回 S_OK，数组两项指向同一
非空接口，后继字节为 `0xa5`。

Rust 复用带键几何读取器，测试覆盖这份构造记录的原生读取
边界、回引与逐字节截断。默认 MultiPatch 的原生 Save 探针
在 Geometry.dll 模块偏移 `+0x10078a` 触发空地址读取，
与[布局保存探针](mxd-page-layout-tail-20261118.md#multipatch-探针的失败位置)
一致。因此本次证据覆盖读取，原生保存记录及真实 MXD 人工验收仍待补。

MultiPatch 的两个构造路径在 `0x718fb036`、`0x718fb650`
调用 `0x718fc3f0` 初始化 +0x188。该函数在 `0x718fc41b`
创建 SystemCore 的 Compression 类
`523C0660-35CC-40FF-B0DF-AA400F598752`，启动实例后
在 `0x718fc448` 查询 `FEE4D81C-25D9-4389-A20C-16821EC90719`。
任一步失败会留下空成员。先前的回读日志也曾报告该类未注册。

在同一 Wine 探针中，于创建 MultiPatch 前从 SystemCore 原生
工厂登记 Compression。默认 MultiPatch 随后可成功保存。
完整输出 137 字节，首项为 v2，形状区间 43 字节，包含
带长度的 zlib 包装；次项仍为同键。独立 ObjectStream 回读
得到同一实例和后继字节 `0xa5`。Rust 回归同时验证构造三角带
和这份原生压缩记录。真实 MXD 宿主和人工验收仍待验证。

###### 容器模式写入 UnknownCoordinateSystem

同一 32 位 Wine 探针使用 Geometry.dll 10.1.0.3035 的
UnknownCoordinateSystem `B286C06B-0879-11D2-AACA-00C04FA33C20`，
把默认实例加入 AdditionalChildren 两次。原生保存 194 字节，
首项为键 1 的 v3，含四个字符串、精度标志和十个 double；
次项只写同键头。独立 ObjectStream 回读返回 S_OK，数组
两项指向同一非空接口，底层流保留后继字节 `0xa5`。

Rust 复用空间参考的正文读取器。回归覆盖原生记录、后继字节、
同键回引和逐字节截断。投影和地理坐标系在此宿主中的取证、
真实 MXD 以及 ArcMap/QGIS 人工验收仍待补充。

###### 容器模式写入地理与投影坐标系

沿用同版 Geometry.dll 与 32 位 Wine 内存流探针，分别把默认
GeographicCoordinateSystem 和 ProjectedCoordinateSystem 实例
加入 AdditionalChildren 两次。原生 Save 和独立 ObjectStream
Load 均返回 S_OK，记录长分别为 193 和 177 字节。每条记录的
首个子项为键 1，第二个子项仅写回引头。回读得到同一非空对象，
并保留后继字节 `0xa5`。

Rust 复用已有空间参考对象体读取器，回归覆盖两条原生记录、
同键回引和逐字节截断。探针使用默认实例，真实 MXD 中携带
实际坐标系定义的容器及 ArcMap/QGIS 人工验收仍待核对。

###### 容器模式的跨子项坐标系回引

用同版原生输出的 UnknownCoordinateSystem 作首项（键 1），
插入 Envelope v3（键 2），其空间参考槽回引键 1；
最后再以同一个键作为第三个容器子项。对这份 272 字节的
构造记录运行 32 位 Wine 原生 ObjectStream Load。
返回 S_OK，AdditionalChildren 计数为 3，首尾项返回同一
非空接口，底层流下一字节为 `0xa5`。Rust 回归核对
Envelope 的范围和嵌套坐标系回引、最后一个子项的回引及
精确终点。真实 MXD 宿主和人工验收仍待验证。

###### 容器模式写入 Time

用 SystemCore.dll 10.1.0.3035 的工厂创建默认 Time
`E1721810-8210-45B1-8590-FC4C911FBA20`，在同一 32 位
Wine 探针中把该实例加入 AdditionalChildren 两次。原生
ObjectStream 写出 94 字节，首项为键 1 的 Time v1、类型 2，
次项仅写同键头。重新建立 ObjectStream 回读，返回 S_OK，
数组两项为同一非空接口，下一字节为 `0xa5`。

Rust 复用 Time 对象体读取器，回归覆盖原生输出、同键回引和
逐字节截断。真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 TimeExtent

在同一 32 位 Wine 探针中用 SystemCore.dll 10.1.0.3035 的
工厂创建默认 TimeExtent `5DC783DE-283A-4963-AB53-25A05C5D76CC`，
将同一实例加入 AdditionalChildren 两次。原生写出 123 字节，
首项为键 1、版本 2、三个空对象槽及尾字节 1，次项为同键头。
独立 ObjectStream 回读返回 S_OK，两项返回同一接口指针，
后继字节为 `0xa5`。

Rust 复用共用 TimeExtent 对象体读取器，检测到未完成的内嵌槽
时返回错误，避免把未知体当作下一子项。回归核对原生默认记录、
同键回引和逐字节截断。非空时间端点的容器原生记录及真实 MXD
人工验收仍待验证。

###### 容器模式的跨子项时间回引

用同版原生 Time 输出构造 173 字节容器记录。首项为 Time
键 1，第二项为 TimeExtent v2 键 2，其起点和终点均回引
键 1，第三项再复用同一个 Time 键。SystemCore.dll
10.1.0.3035 的原生 ObjectStream Load 返回 S_OK，
AdditionalChildren 计数为 3，首尾对象同一，流的后继
字节为 `0xa5`。Rust 回归核对两个端点回引、第三项与
对象体终点。真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 TimeReference

同版 SystemCore.dll 10.1.0.3035 的 TimeReference
`EFB2E7DB-78F4-4E24-B01F-4F9C7AB800C5` 默认实例在
AdditionalChildren 中出现两次。32 位 Wine 中的原生保存
与独立 ObjectStream 回读均返回 S_OK。94 字节记录的首项为
键 1、版本 1、空时区槽、两个值为 -1 的 short；次项为同键头。
回读所得两项为同一非空接口，底层流保留后继字节 `0xa5`。

Rust 接入共用 TimeReference 读取器，遇未知时区时拒绝继续
读取容器。回归验证原生记录、回引、后继边界、逐字节截断
及未知时区。真实 MXD 宿主与 ArcMap/QGIS 人工验收仍待查。

###### 容器模式写入 TimeZoneInfo

同版 SystemCore.dll 10.1.0.3035 的 TimeZoneInfo
`78FAD5F1-60FA-458A-8D93-630DA920448D` 默认实例在
AdditionalChildren 中出现两次。32 位 Wine 原生保存
得到 270 字节，首项为键 1、版本 2，正文长 198 字节，
包含三个空字符串及全零后续字段。第二项仅写同键头。
独立 ObjectStream 回读返回 S_OK，两项指向同一非空接口，
保留后继字节 `0xa5`。

Rust 复用 TimeZoneInfo 正文读取器，回归验证原生记录、
同键回引、后继边界与逐字节截断。真实 MXD 和人工验收仍待验证。

###### 容器模式的跨子项时区回引

用同版原生 TimeZoneInfo 输出构造 316 字节记录。首项为时区
键 1，第二项为 TimeReference v1 键 2，其时区槽回引键 1，
最后一项再次回引键 1。SystemCore.dll 10.1.0.3035 的
原生 ObjectStream Load 返回 S_OK，AdditionalChildren
计数为 3，首尾项返回同一非空接口，后继字节为 `0xa5`。
Rust 回归验证 TimeReference 的内嵌回引、第三项和精确边界。
真实 MXD 与 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入通用 Array 时的空槽

在同版 32 位 Wine 探针中，从 SystemCore.dll 10.1.0.3035
实例化通用 Array `8F2B6061-AB00-11D2-87F4-00F8751720`。
用 IArray 加入一个空成员，再将同一 Array 实例两次传入
外层 GPContainerSchema 的 AdditionalChildren。对该实例
查询 IPersistStream 返回 E_NOINTERFACE。原生容器保存返回
S_OK，64 字节记录保留计数 2，两个子项均为 16 字节空对象头。
重新用 ObjectStream 回读，原生返回 S_OK，数组保留两个
空槽，底层后继字节仍为 `0xa5`。Rust 回归验证两项均为空、
不登记子项键、保留后继字节，并拒绝截断的第二个空槽。

该证据覆盖通用 Array 类经容器保存的路径。其他实现 IArray
的可持久化类仍须按其自身 CLSID 与正文核对。

###### 容器模式写入 PropertySetArray

在同版 32 位 Wine 探针中，从 SystemCore.dll 10.1.0.3035
工厂创建 PropertySetArray `C94BBD8A-EC33-4921-8EC3-6AD4B33232C3`。
同一默认实例两次加入 AdditionalChildren。原生保存得到
78 字节，首项为键 1、版本 1、元素计数为零，第二项为同键头。
从独立 ObjectStream 回读返回 S_OK，两项取得同一对象，
底层后继字节为 `0xa5`。

Rust 复用已确认的共享对象体分派和同一引用表，回归验证原生
记录、回引及逐字节截断。非空数组的容器原生记录与真实 MXD
人工验收仍待验证。

###### 容器模式的跨子项属性集回引

在同一 32 位 Wine 环境构造 124 字节记录。首项为键 1 的
PropertySet v1，第二项为键 2 的 PropertySetArray v1，
其唯一成员回引键 1，第三项再次复用键 1。用
SystemCore.dll 10.1.0.3035 的 ObjectStream 原生回读，
得到 S_OK、三个容器子项、相同的首尾接口及后继字节 `0xa5`。
Rust 回归确认属性集数组成员与第三项回引同一个键，并核对
容器终点。

在同一探针中，把原生回读所得的容器实例交给新建的
ObjectStream 保存，输出流独立且引用表从空开始。Save
返回 S_OK，写出 124 字节，与构造输入逐字节一致。
两处回引头均保留键 1，说明原生写侧也在外层容器和内嵌
属性集数组之间共享引用表。真实 MXD 人工验收仍待验证。

###### 容器模式写入 VarArray 和 VarStrArray

用同版 SystemCore.dll 10.1.0.3035 工厂分别创建 VarArray
`762F0474-ECA2-475B-99F4-26678D79436E` 与 VarStrArray
`485708E7-6EBD-415F-AA56-7CD1782AECD1`。在各自的原生
容器探针中加入同一默认实例两次。两个输出均为 78 字节，
首项键 1、版本 1、计数 0，次项仅写同键头。独立 ObjectStream
均成功回读，两项返回同一接口并保留后继字节 `0xa5`。

Rust 沿用共享对象体分派。回归覆盖两类原生输出、同键回引和
逐字节截断。非空数组的容器原生输出和真实 MXD 人工验收仍待验证。

###### 容器模式的非空 VarArray

沿用同版 SystemCore.dll 10.1.0.3035 的原生探针，构造
160 字节记录。首项是键 1 的 PropertySet，第二项是键 2 的
VarArray v1，数组成员依次为带 14 字节保留区的 VT_I4（42）
和 VT_UNKNOWN（回引键 1）。第三项也回引键 1。
原生 ObjectStream 读入返回 S_OK，首尾接口相同，底层
后继字节为 `0xa5`。由新的独立 ObjectStream 重存，
返回 S_OK 并逐字节复现输入的 160 字节。

Rust 回归核对两个 Variant 值、第三项回引与精确边界。
非空 VarStrArray 和真实 MXD 人工验收仍待核对。

###### 容器模式的非空 VarStrArray

在同版 SystemCore.dll 10.1.0.3035 原生探针中，构造
88 字节记录，首项为键 1 的 VarStrArray v1。唯一字符串
为「中文」，长度 6 字节并计入 UTF-16 终止零。第二项
回引键 1。原生 Load 返回 S_OK，两个子项返回同一接口，
底层流保留 `0xa5`。把所得对象交给新的 ObjectStream
保存，返回 S_OK，88 字节与输入逐字节一致。Rust 回归核对
UTF-16 字符串、同键回引和精确终点。真实 MXD 人工验收待查。

###### 容器模式写入 NumericFormat

用 `winedump` 核对 GpObjects.dll 和 SystemCore.dll 均为
10.1.0.3035。SHA-256 分别为
`c9da22687b40e070d7178538846f707c04d26474d2fa835acb01ceaa46d2f896` 和
`f63cf9494acc155df7fa6ffcfc388f867b76ed005eac074f67161b3f7de3ad1a`。
沿用 UID 内存流探针，通过 SystemCore 类工厂取得 NumericFormat
的持久化接口，将同一实例两次加入 AdditionalChildren。GpObjects
setter `0x746a3120` 和原生 ObjectStream 保存均成功。

输出 96 字节。容器键 0 后为两个子项，首项键 1 携带 NumericFormat
v1 的 24 字节正文（四个 LONG 为 0、6、1、12，三个 short 均为 0），
次项仅含同类同键的回引头。Rust 的容器子槽复用 SystemCore
Load `0x7ffce4b0` 对应的现有读取器，回归覆盖正文、回引、
尾部哨兵和截断错误。该记录来自 DLL 内存流，真实 MXD 宿主、
原生读取及 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 PercentageFormat

沿用上述同摘要 10.1.0.3035 DLL 和内存流探针，将同一个
PercentageFormat（`7E4F471B-8E54-11D2-AAD8-000000000000`）
实例两次加入 AdditionalChildren。setter 与保存均返回 S_OK。
原生输出 100 字节，首个子项键 1 的正文从 v2 和零值
AdjustPercentage 开始，随后复用 24 字节的 NumericFormat 核心；
第二项是同键回引。SystemCore Load `0x7ffd11b0` 和 Save
`0x7ffd1230` 对应这段布局。

Rust 复用 PercentageFormat 读取器，回归以原生字节验证内嵌
核心、回引、后继哨兵和截断。原生回读、真实 MXD 宿主及
ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 FractionFormat

沿用上述同摘要 GpObjects.dll 和 SystemCore.dll 10.1.0.3035
探针，将同一个 FractionFormat 实例两次加入 AdditionalChildren。
setter 和原生 ObjectStream 保存均返回 S_OK。写出 82 字节，
首个子项为键 1、v1、FractionOption 0、FractionFactor 1，
第二项为同键回引。正文 10 字节，与 SystemCore Load
`0x7ffc68a0` 和 Save `0x7ffc6920` 对应。

Rust 复用 FractionFormat 读取器，回归检查字段、回引、后继字节
和截断。原生回读、真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式写入 RateFormat

沿用同摘要 GpObjects.dll 和 SystemCore.dll 10.1.0.3035
在 Wine 中把同一 RateFormat 实例两次加入 AdditionalChildren。
setter 和保存均返回 S_OK。原生输出 112 字节，首项键 1 的
v2 正文为 40 字节，含 RateFactor 1000、空 RateString
及内嵌 NumericFormat v1。第二项为同键回引。它符合 SystemCore
Load `0x7ffd6a10` 和 Save `0x7ffd6a90` 的对象布局。

Rust 复用 RateFormat 读取器，回归覆盖核心字段、后继哨兵和
截断错误。原生回读、真实 MXD 宿主及 ArcMap/QGIS 人工验收
仍待验证。

###### 容器模式写入其余五种数字格式

使用上文同摘要的 GpObjects.dll 与 SystemCore.dll 10.1.0.3035，
通过同一个 Wine 内存流探针分别将各格式的默认实例两次加入容器。
五次 setter 和 Save 均返回 S_OK，首项均登记键 1，次项均为
同类同键回引。格式体长度与 SystemCore 的对应入口如下。

| 格式 | Load / Save | 正文版本 / 字节 |
| --- | --- | --- |
| CurrencyFormat | `0x7ffbbbc0 / 0x7ffbbc00` | 1 / 2 |
| LatLonFormat | `0x7ffca1e0 / 0x7ffca2c0` | 4 / 36 |
| AngleFormat | `0x7ffb33a0 / 0x7ffb3430` | 3 / 30 |
| ScientificFormat | `0x7ffda430 / 0x7ffda4a0` | 2 / 6 |
| CustomNumberFormat | `0x7ffbc4d0 / 0x7ffbc520` | 1 / 8 |

容器分派复用已有数字格式类表和对象体读取器。回归以原生字节
核对各格式的分派、回引、后继边界和截断。至此九类已知数字格式
均可从该容器槽读取。原生回读、真实 MXD 与 ArcMap/QGIS 人工
验收仍待验证。

###### 容器模式回读九种数字格式

在 32 位 Wine 中，用同摘要的 10.1.0.3035 GpObjects.dll 和
SystemCore.dll，沿用 UID 回读探针。每次仅更换数字格式 CLSID，
进程内登记容器、Array 和当前格式的类工厂。保存完成后将底流复位，
创建独立 ObjectStream，通过读取槽请求 IGPContainerSchema，再用
容器 getter 取回 AdditionalChildren。

九次原生 Save 和 Load 均返回 S_OK。每个数组均含两项，两次取项
得到相同的非空 IUnknown 接口指针。读取终点与上一轮保存长度相同。

| 格式 | 消费字节 |
| --- | ---: |
| NumericFormat | 96 |
| CurrencyFormat | 74 |
| PercentageFormat | 100 |
| FractionFormat | 82 |
| LatLonFormat | 108 |
| AngleFormat | 102 |
| ScientificFormat | 78 |
| RateFormat | 112 |
| CustomNumberFormat | 80 |

这九类的容器边界与同键回引已获得原生保存和回读证据。探针限于
默认实例和内存流，真实 MXD 宿主及 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式回读 RgbColor

用 32 位 Wine 和上述 10.1.0.3035 GpObjects.dll、SystemCore.dll，
另从同版 DisplayCore.dll 的工厂取得 RgbColor，模块 SHA-256
为 `9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`。
默认实例与经 IPersistStream::Load 初始化的实例均可加入容器，
两次探针的 ObjectStream Save 均返回 E_FAIL，失败原因未定位。

独立的读取探针构造 83 字节容器，首项键 1 为 RgbColor，其
11 字节正文含双版本 1、packed RGB 分支和两个尾字节，
次项为同键回引。DisplayCore Load 主链为 `0x6eb3d8b0 →
0x6eb35310`。原生 Load 返回 S_OK，两个数组子项取得同一非空
接口，读取终点为 83，后继字节为 `0xa5`。Rust 复用现有颜色体
读取器并回归验证正文、回引、终点和截断。真实 MXD 宿主与
ArcMap/QGIS 人工验收仍待验证。

###### 容器模式回读 HSV、HLS 和灰度颜色

沿用上述 DisplayCore.dll、GpObjects.dll 和 SystemCore.dll
10.1.0.3035 的 Wine 加载探针。分别用 HsvColor、HlsColor、
GrayColor 的 CLSID 替换 RgbColor，并保留 11 字节正文和同键
回引布局。三种类均经 DisplayCore `0x6eb3d8b0 → 0x6eb35310`
读取 packed RGB 分支。原生 Load 均返回 S_OK，数组各有两项，
两次取项得到同一非空接口，流均消费 83 字节并保留后继 `0xa5`。

Rust 复用共享颜色读取器并核对实际类、原始 RGB 值、回引、
边界和截断错误。探针使用构造输入，这三类的容器原生写出、
真实 MXD 宿主和 ArcMap/QGIS 人工验收仍待验证。

###### 容器模式回读 CmykColor

在同版 10.1.0.3035 DisplayCore、GpObjects 和 SystemCore 的
Wine 探针中，构造首项为 CmykColor v4、次项为同键回引的
容器。十字节颜色正文采用无字符串分支，并包含 packed CMYK
与两个尾字节。原生加载返回 S_OK，数组两项返回同一非空接口，
流消费 82 字节并保留后继哨兵 `0xa5`。

Rust 复用共享颜色读取器，回归检查颜色值、回引及截断。至此
容器支持五种已确认的 DisplayCore 颜色类。本次使用构造输入，
原生写出、真实 MXD 宿主与人工验收仍待验证。

###### 容器模式未知子项的诊断

原生 Load 在 AdditionalChildren 循环中读取普通对象，无独立子体
长度。Rust 遇到未知类时报告子项零基索引、偏移、类标识和对象键。
从模式槽开始的试读统一回滚。构造回归首先读入 NumericFormat，
随后遇到未知子项，核对先前登记的宿主键仍可用且本次试读键未提交。

### Map 书签列表回引校验

Map.dll 10.1.0.3035 的 Map::Load（`0x793ff4d0`）在书签循环
请求 ISpatialBookmark。同版 SystemCore 在 `0x7ffd0063` 依据对象键
取得实例并查询接口。读取器以已登记书签类校验回引。合成测试
验证合法回引续读，错类回引停在条目起点。ArcMap/QGIS 人工验收待进行。

### Map 书签条目键提交边界

沿用 Map.dll 10.1.0.3035 的书签循环与 ObjectStream 键规则。Rust
在新对象体试读前暂存登记，正文完整后提交。回归用完整 AOIBookmark
后接未知书签，验证保留前一条的键、回滚失败条目键并保留停止位置。
ArcMap/QGIS 人工验收待进行。

##### MdVariable 名称槽的无类回引

MdObjects.dll 10.1.0.3035 的 Load 在 `0x7a14eefa` 请求 IName。
同版 SystemCore 的 `0x7ffd0063` 根据对象键找到实例后查询接口。
共用读取器要求键表提供实例类。构造 MdVariable v2 回归验证仅登记键
时回滚正文游标和键表。其他运行时名称实现与 ArcMap/QGIS 人工验收
仍待验证。

##### 模型进程参数的回引登记类

MdObjects.dll 10.1.0.3035 在 `0x7a13c26a` 请求 IMdParameter；
MdParameter 的主 QI `0x7a1379e0` 返回相应接口。SystemCore 同版
按键取得实例并查询接口。参数槽回归覆盖异类磁盘头的有效回引、
错类及仅登记键。其他持久化实现及 ArcMap/QGIS 人工验收待进行。

##### MdProcess / GPParameterBase 其余接口槽的持久化类全集复核（2027-01-02）

针对 `GPParameterBase::Load`（`GeoprocessingLib.dll` 10.1.0.3035，
SHA-256 `8626273d18ff3f166f26e6aba61a4dfcdc9ad633206b9004ba05437f3352b3d6`，
`0x71d74890`）除 `IName` 与 `IGPValue` 外的三个对象槽，枚举全部 72 份
Desktop 10.1 OLB（10,392 个类型）、`esri.clsid.xml` 及全部 1,115 个
Desktop 10.1 DLL 的小端 IID 字节引用，并用 `objdump` / PE RTTI 核对
所有 `mov ecx, guid_va` 型 QI 分支。

| 槽位与读取点 | 接口名与 IID | 类型库 coclass 数 | DLL 命中数与 QI 实现模块 | 覆盖结论 |
| --- | --- | --- | --- | --- |
| 全版本 `0x71d74a23` | `IGPDomain` (`0948F56F-9A99-4672-959E-3519F5676ADD`) | 33（`esriGeoprocessing` 29、`esriSpatialAnalyst` 4） | 40 个 DLL 命中；仅 6 个含 QI 实现：`GpObjects.dll`（22 处）、`GPSACore.dll`（4 处）、`GPCartography.dll`（`GPRepresentationLayerDomain`）、`GpCoreFunctions.dll`（`GPLayersAndTablesDomain`、`GPTablesDomain`）、`GpRasterFunctions.dll`（`GPRAFieldDomain`、`GPSAGeoDataDomain`）及 **`GPGACore.dll`（1 处）** | 33 个公开 coclass 全部已在 `src/objects/gp/domain.rs` 分派；额外检出未入类型库的 `GPGASearchNeighborhoodDomain`，本轮已逆向并接入。 |
| v5 起 `0x71d74bd1` | `IGPChoiceList` (`1A4B7A52-E1D9-4AB8-A741-70467CBF9F5F`) | 4 | 6 个 DLL 命中：`GpObjects.dll`（`0x74691b98`）、`FileDataElements.dll`（`0x6f9c856a`，`GPArcInfoItemType` 无 `IPersistStream`）、`GdbCore.dll`（`0x709e24ea`，`FieldType` 无 `IPersistStream`）；`GeoProcessor.dll`、`GeoprocessingLib.dll`、`GpToolboxUI.dll` 均为调用方 | 2 个可持久化类（`GPArcInfoItemChoiceList`、`GPFieldChoiceList`）均已接入 `src/objects/gp/parameter.rs`。 |
| v7 `0x71d74c1b`（常量 `0x71e46980`） | `IGPSchema` (`5E78CE61-0B9F-43E8-84E3-C3F0C9DCE34F`) | 4 | 7 个 DLL 命中：`GpObjects.dll`（`0x747abcf4` 恰好 4 处 QI：`0x746a2b78` / `0x746cd4e8` / `0x746fe258` / `0x7470f7d8`，对应 4 个公开 schema）；其余 6 个 DLL（`GPCartography`、`GPSAFunctions`、`GeoProcessor`、`GeoprocessingLib`、`GpCoreFunctions`、`GpTinFunctions`）均为调用方 | 4 个公开 coclass 全部已接入 `src/objects/gp/parameter.rs`。 |

###### GPGASearchNeighborhoodDomain（未入类型库）

- 模块身份：`GPGACore.dll`（PE32 x86，文件/产品版本 `10.1.0.3035`，
  原始名 `GPGACore.DLL`，SHA-256
  `40611a8224229dfb77529ba0954508932e8f90c142e729a33e63ebf6d15a31e1`）。
- 注册与虚表：`esri.clsid.xml` 登记
  `CLSID="C429CDA0-FB26-47E9-AD79-DD232AEFFBEC"`、
  `progID="GPGASearchNeighborhoodDomain"`；72 份 OLB 均未收录。
  构造函数 `0x7424bc1f..0x7424bc38` 将 `0x7425f780` 处该 CLSID 写入
  完整对象 `+0x20`。主 QI `0x7424bda0` 对 `IGPDomain`
  （`0x7425f750`）返回 `+0x10`，对 `IPersistStream`
  （`0x7425e380`）返回 `+0x1c`（虚表 `0x7425f6fc`）。
  `GetClassID` 跳板 `0x7425a7c1` 延迟导入
  `GeoprocessingLib.dll!?GetClassID@GPDomain@@UAGJPAU_GUID@@@Z`。
- `Load` `0x7424c2e0` / `Save` `0x7424c3b0` 布局：
  1. 有符号 `short` 版本（`cmpw $0x1, 0xc(%ebp); jg 0x7424c310`，接受 `<= 1` 含负值；`Save` 写 `0x7425e5a4` 处的 `1`）。
  2. 有符号 `LONG` 计数（`AfStreamRead/Write` 导入槽 `0x7425e088` / `0x7425e090`）。
  3. 正计数逐项读写 `LONG`，非正计数读取零项，无尾字段。
- 实现与边界：`src/objects/gp/class_ids.rs` 新增
  `GP_GA_SEARCH_NEIGHBORHOOD_DOMAIN_CLASS_ID`；`src/objects/gp/domain.rs`
  新增 `GpTopoDomain10_1::GaSearchNeighborhood` 并支持新对象与同键回引。
  `src/objects/gp/tests/model_builder.rs` 的合成测试覆盖 v1、负版本、
  负计数、版本 2 拒绝、同键回引及截断报错。在 405 份仓库样本与
  10.1/10.8 介质流中扫描该 CLSID 命中 0 次。

本轮静态审计闭合了 10.1 内置桌面模块中 `IGPDomain`、`IGPChoiceList`、
`IGPSchema` 三个接口槽的持久化类清点。仍未覆盖：外部第三方扩展、
间接 COM 表、`GPContainerSchema` 子列表及其他 `IName`/`IGPValue` 实现；
未在 ArcMap 10.1 或 QGIS 中运行或目视验收。

###### 容器模式调用方 10.1 全量筛查（2027-01-02）

对本地提取的 ArcMap 10.1 全部 1,205 份文件复核
`IGPContainerSchema` IID `20E9E803-8FB6-426C-B5A9-798897AD3D06` 与
`GPContainerSchema` CLSID `313EE06A-E26B-4F72-AD95-9EC065A7C905`。

- `IGPContainerSchema` IID 仅在 `GpObjects.dll`（`0x746a2baa` QI、
  `0x746a3e41` 克隆辅助、`0x746a4041` 复制辅助）及各 `.olb` /
  `ESRI.ArcGIS.Geoprocessing.dll` 类型库中出现。
- `GPContainerSchema` CLSID 除 `GpObjects.dll` 外，仅在
  `GPCartography.dll` `0x7317b17a` 出现；该处通过辅助函数
  `0x73162b20` 查询 `IGPSchema` 后调用虚表 `+0x10` 并传入
  `VARIANT_TRUE`（`-1`），并未查询 `IGPContainerSchema` 或调用
  `put_AdditionalChildren`。
- `GpObjects.dll` 内 `put_AdditionalChildren`（`0x746a3120`）无直接
  调用者，且 `Save`（`0x746a3750`）仍对任意 `IPersistStream` 调用
  `AfCore!SaveObject`。

结论：随附的 10.1 二进制未规定更多 `AdditionalChildren` 具体类，
无法通过静态分析继续闭合，剩余边界仍取决于第三方调用方、运行取证
或真实 MXD 样本。ArcMap/QGIS 人工验收未执行。

##### 接入 GPGACore 的 GPGAValueTableTypeName（2027-01-02）

对 ArcMap 10.1 全部 1,205 份文件筛查 `IGPDataTypeName` IID
`DF228952-8E0A-408E-9873-CE8341EF7D57`，共命中 9 份非 `.olb` DLL：
`FeatureDataElements.dll`（`GPDataTypeName`）、`GPSACore.dll`
（`GPSATopoFeaturesTypeName`）、`GpObjects.dll`
（`GPCompositeDataTypeName`、`GPGraphDataTableTypeName`、
`GPMultiValueTypeName`、`GPValueTableTypeName`）、
`GpRasterFunctions.dll`（`GPSAGeoDataTypeName`）、
`GeoprocessingLib.dll`（仅基类 `GPDataTableTypeNameBase`）、
`GeoProcessor.dll` / `MdObjects.dll` / `ModelBuilder.dll`（无新增
`*TypeName` 具体类），以及此前遗漏的 `GPGACore.dll`
（sha256 `40611a8224229dfb77529ba0954508932e8f90c142e729a33e63ebf6d15a31e1`）
中的 **`GPGAValueTableTypeName`**。

`GPGACore.dll` 静态证据：

- `GetClassID` `0x74254ce0` 返回 `580FB2D2-6FD7-4C25-8266-204623CC2522`。
- `QueryInterface` `0x742545c0` 同时暴露 `IName`（`0x742545c8` ->
  `4BA33331-D55F-11D1-8882-0000F877762D`）与 `IGPDataTypeName`
  （`0x7425462c` -> `DF228952-8E0A-408E-9873-CE8341EF7D57`）。
- `Load` `0x74254d40` / `Save` `0x74254f00` 布局：版本 `short`
  （`Save` 写 `0x7425e56c` = `1`，`Load` 上限 `1`）、列计数 `LONG`，
  正数逐列读写 `IGPDataTypeName`、`AfCore` 字符串、`LONG` 与 `IUID`
  （`1714D59B-FB22-11D1-94A2-080009EEBECB`）。

Rust 已在共享 `IName` 分派、`is_gp_data_type_name` 与
`GPMultiValueTypeName` 元素约束中接入 `GPGAValueTableTypeName`，并新增
构造回归覆盖正常读写、同键回引登记类保留、版本超限与截断回滚。
其余运行期/第三方 `IName` 实现与 ArcMap/QGIS 人工验收仍待验证。

##### 接入 MdObjects 的 MdModelName（2027-01-02）

在 ArcMap 10.1 的 `esri.clsid.xml` 中复核全部 GP/MD/SA/GA 模块的
`*Name*` 类（`MdObjects.dll`、`ModelBuilder.dll`、`GpObjects.dll`、
`GeoprocessingLib.dll`、`GPGACore.dll`、`GPSACore.dll`、
`GpRasterFunctions.dll`、`GpCoreFunctions.dll`、`GpToolbox.dll`、
`FeatureDataElements.dll`、`GPCartography.dll`、`GpTinFunctions.dll`、
`GPGAFunctions.dll`、`GPNAFunctions.dll`、`GPCadastralFunctions.dll`），
并在 1,205 份 Desktop 文件中复扫 `IGPDataTypeName`（仍仅命中前述
9 份 DLL）、`IGPContainerSchema`（仅 `GpObjects.dll`）与
`GPContainerSchema`（仅 `GpObjects.dll`、`GPCartography.dll` 与探针）。
除已接入类外，检出尚未接入的 `IName` + `IPersistStream` 类
**`MdModelName`**（仅见于 `MdObjects.dll` 与 `ModelBuilder.dll`）。

`MdObjects.dll`（10.1.0.3035，SHA-256
`4184aa3908adf816e82c33b76d5835516c84c0393c01a8e06b1cfe3b9dce3099`）
静态证据：

- `GetClassID` `0x7a1368e0` 返回 `007295CD-5AFD-4A53-B402-B0748613A0A1`。
- 主 `QueryInterface` `0x7a1364e0` 暴露 `IName`（`4BA33331-…`，`+0x10`）、
  `7E6E2861-2C8A-4576-9A66-57078496E101`（`+0x14`）及 `IPersistStream`
  （`+0x18`，虚表 `0x7a15bd14`）。
- `Load` `0x7a136940` / `Save` `0x7a136ba0` 布局：
  1. 经 `0x7a133cb0` 创建独立 `ObjectStream`（`043731D0-…`）并绑定外层流。
  2. 有符号 `short` 版本（`cmpw $0x3; jle`，接受 `<= 3` 含负值）。
     `Save` 经 `0x7a15a8f4` 处的 6 项版本表映射，映射结果为 `0xffff`
     时不写字节并返回 `S_OK`。
  3. 有符号 `LONG` 元素计数；正数逐项在内层 `ObjectStream` 上调用
     `AfCore!LoadObject`（请求 `BF5ADCDD-A477-4CD5-936A-62C939C6D46A`，
     由 `MdElement` QI `0x7a127de0` 暴露）。
  4. 版本 `>= 2` 起，在外层流连续读取两组与正计数等长的 `LONG` 数组。
  5. 版本 `>= 3` 起，在外层流调用 `AfCore!LoadObject` 读取
     `IStringArray`（`206216C9-7253-4A4D-92DD-60329FD9D792`）。

Rust 已在 `src/objects/gp/model_builder.rs` 新增 `MD_MODEL_NAME_CLASS_ID`、
`MdModelName10_1` 与 `read_md_model_name_body_10_1`，在共享 `IName` 分派
接入 `BookmarkNameEntry10_1::MdModelName`。内层元素槽使用独立
`RefTable10_1`，外层 `IStringArray` 槽共享调用方引用表；构造回归覆盖
v3/v2/v1/负版本、负计数、同键回引保留登记类、版本 4 拒绝及逐字节截断回滚。
未解决边界：内层 `BF5ADCDD-…` 元素槽除已接入 `MdVariable`/`MdProcess`
外仍按未知对象停止；第三方/运行期 `IName` 与 `IGPDataType::get_Name`
实现、`GPContainerSchema` 第三方 `AdditionalChildren` 及真实 MXD /
ArcMap / QGIS 人工验收仍待验证。
