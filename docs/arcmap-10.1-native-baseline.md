# ArcMap 10.1 原生文件基线

记录日期：2026-11-13。此记录是静态文件取证和入口定位，不代表运行观察或 MXD 读取规则已经验证。

## 来源与可复核方法

本机 `README.md` 所列 Desktop 介质中，`setup.msi` 的 SHA-256 为 `55813a637950acbe397b896485fc293dc71d65acf9d27a58ec393deee5b1f775`，`Setup1.cab` 为 `6833035af901b4b46fe508485cdd5d26534bc27630c512f8bf87c5db417ddfe3`。`Setup.ini` 声明产品版本 `10.1.3035`；这是安装配置，不是下表 DLL 自身的版本证据。下表记录 CAB 取证；另见后续的 MSI 表映射。

使用 `cabextract -l Desktop/Setup1.cab` 列出以下条目；同样检查 `Setup2.cab` 的目标名称未命中。对 `Setup1.cab` 使用 `cabextract -F '*Core*.dll.*'` 和 `cabextract -F 'PageLayout.dll.*'` 分别提取到两个独立临时目录；逐文件 SHA-256 均一致，文件大小均与 CAB 列表一致。使用 Python pefile 2024.8.26 读取 PE 标头和版本资源：五个文件均为 PE x86（Machine `0x14c`），固定文件版本为 `10.1.0.3035`；版本字符串中的 FileVersion 和 ProductVersion 也为 `10.1.0.3035`，CompanyName 为 Esri、ProductName 为 ArcGIS。各文件的 InternalName 与下表模块名一致，OriginalFilename 为对应模块的 DLL 文件名。这是资源内的身份声明及字节身份，并非签名真实性验证。

| 模块 | Setup1.cab 条目后缀 | 大小（字节） | 解压文件 SHA-256 |
| --- | --- | ---: | --- |
| AfCore.dll | `017F52BF_20D0_487A_A583_436DA6406CFF` | 2594304 | `031858c414c0105b3b978c754f3d0f31ba1d98f15d44ff15b1589c9adcc47c17` |
| SystemCore.dll | `017F52BF_20D0_487A_A583_436DA6406CFF` | 1134080 | `f63cf9494acc155df7fa6ffcfc388f867b76ed005eac074f67161b3f7de3ad1a` |
| PageLayout.dll | `6BF03936_8AC4_4632_8FB2_A6A34A19655A` | 715264 | `ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f` |
| MappingCore.dll | `93A93CDE_D64F_4B7A_A2BA_829DB1A9C7E4` | 2586112 | `ac6f99a6345bab8834bcd8824e50bf93c5ab153de1ce2889fe9e613f080921e7` |
| MappingCoreLib.dll | `93A93CDE_D64F_4B7A_A2BA_829DB1A9C7E4` | 1375744 | `c2bf81dcfcb65473ce35b953c4f4b76392a594085460c299326cc20bed59986a` |

完整 CAB 条目名为模块名加 `.` 和表中后缀。原文件和安装介质未纳入仓库；本机临时提取位置为 `/tmp/mxd-arcgis101` 和 `/tmp/mxd-arcgis101-recheck`，可能被系统清理。

### MSI 组件和默认安装目录（2026-11-18）

重新核对上述 Desktop MSI 的摘要。使用 libgsf 1.14.60 只读提取 OLE 流：由 `_Columns` 复核表列顺序，以 `_StringPool` 和 `_StringData` 解码字符串引用。用 `File.Component_` 连接 `Component.Component`，再沿 `Component.Directory_` 和 `Directory.Directory_Parent` 解析 `DefaultDir` 的目标名称。按 `File.Sequence` 落入的 `Media.LastSequence` 区间确定 CAB：1–11179 为 `setup1.cab`，11180–12821 为 `setup2.cab`。

| 基线模块 | ComponentId | File.Sequence |
| --- | --- | ---: |
| AfCore.dll | `{23D48AA3-3602-45C8-9B00-0CAD480C86A0}` | 673 |
| SystemCore.dll | `{8FFAAF82-584D-4544-9304-1214DC578A1B}` | 681 |
| PageLayout.dll | `{48F0F19F-D07B-48B2-9AD5-3E6E1146A78E}` | 7574 |
| MappingCore.dll | `{6A872562-5DFA-471C-B03A-98829FCAC0AB}` | 8710 |
| MappingCoreLib.dll | `{20BF5736-9AEC-49BD-AEBB-B56DA591D093}` | 8711 |

五项 `File` 主键与上表的完整 CAB 条目名相同，且都是相应组件的 `KeyPath`。同法复核本机研究目录清单中的另外十个模块，合计十五项的 CAB 成员名、MSI 声明大小和本机原生文件摘要均与清单吻合。去掉 `DefaultDir` 为 `.` 的节点后，默认目标目录为 `ProgramFilesFolder\ArcGIS\Desktop10.1\bin`（ArcMap.exe、MxTools.dll 的末级大小写为 `Bin`）。这是 MSI 声明的默认目录，未安装软件，没有观察到目标主机上的实际路径或组件注册。原始取证记录和脚本位于忽略目录 `temp/luna-20261118/`。

## Ghidra 桥接工具 入口与证据

Ghidra 桥接工具 6.8.0 的 `inspect_native_exports` 对上述五个已核对文件的 PE 导出表覆盖均为 complete，依表格顺序证据 ID 为 `ev_f4c633d630f11595222bc5b5740eb493a0518c3f5a8ae101a8ac076fcb659f6e`、`ev_f217002ad0a532cebdf52a50a64ed4b54d099458dc028405f6ae2c710d0096a4`、`ev_698bbaf2463e636c2a63ccba64b4a1c5b8bd110683a74751f0d7d6de39fd78bc`、`ev_6933687f93119067692ae6e9aa50aa2411f54f76dd7dfc025aea9bf367060069`、`ev_a2d4f52f4c26296aa31ee1bbd989e70bc373240a40e4457959632a981f2c92ca`。地址是各 PE 的静态映像虚拟地址，绑定上述文件摘要，不是运行时地址。

- PageLayout `DllGetClassObject` 在 `0x7b698800`，SystemCore 在 `0x800413b0`，MappingCore 在 `0x799fdf80`；这些是后续查找 COM 类工厂的入口，不证明具体类的实现归属。
- AfCore 导出 `AfStreamGetDocumentVersion`（`0x68a84760`）、`AfStreamGetSaveVersion`（`0x68a847f0`）、`CreateMemoryStream`（`0x68a7bad0`）以及 VariantStream 的 `get_DocumentVersion`（`0x68a7bd00`）和 `put_DocumentVersion`（`0x68a7bc90`）。名称和签名提供版本与对象流调查入口，尚未关联 OLE `/Version`。
- MappingCoreLib 导出一个以 `IMapDocument` 为参数的 `CMSDCreator` 构造函数（`0x79ba5c30`），仅说明导出签名中的接口候选，不证明 MXD 打开路径。
- Ghidra 12.1.4 对 PageLayout 的字符串清单中有 `MapDocument`、`ClassFactory<MapDocument>`、`IMapDocument` 等名称（`ev_5957d65dc4cef64677352bb634946a8588e7bdd5f4c38d9382696ccddf2d9e2d`），以及 `Version`、`Mx Document Version Info` 和 `IDocumentVersion` 等名称（`ev_d2dedda45f9fd98b62bf6c1000af959ac256f1c2ab868eb285fb4a215283b87c`）。这些是候选线索，不单独证明调用关系。
- 静态引用把 `Version` 字符串 `0x7b721234` 指向函数 `0x7b70a8e0` 内的 `0x7b70aaa0`（`ev_78ec5a5525050cb275475bd13672d2c099fba79e7a871ec3a94cc966278256d1`、`ev_9f14cb274251c77b6c7612b8ffb600afbd0a2ff644f5bbea85774e8c163559ba`）；`Mx Document Version Info` 的 `0x7b71dc38` 被函数 `0x7b6a53e0` 和 `0x7b708650` 引用（`ev_8701839e4854bd95c0191dd66a4871d30e71ad9636c5106921c79e2e451d73ff`）。后续须检查具体代码和调用上下文，不能仅凭字符串断言读写行为。

证据包在本机忽略目录 `temp/arcgis/arcmap101-baseline-evidence.json`，包含本机路径，分享前应检查脱敏；Ghidra 桥接工具 已关闭会话。Ghidra 只覆盖已定义的字符串及已恢复的函数，间接调用可能遗漏，PDB 加载状态未知。这些观察不代表执行过目标软件。

## 未解决事项

基线建立时没有比较函数实现，也没有验证任何 10.1 的对象头、字符串、Version 或 `/Maps` 规则；随后开展的局部对照见下节。10.8 研究结论和读取器仍只标注 10.8。文档打开链主干、ObjectStream 写出器、String 短读边界与 Version 流对象身份已局部闭合（见 2026-11-14 各节），但类描述表的运行时消费者、对象错误恢复、Version 写入路径的流归属及各 GUID 语义仍待确认。ArcMap 10.1 与 QGIS 的人工打开和视觉核对均未进行。

## 10.1 Version 局部读取和构建号（2026-11-13）

再次核对 PageLayout.dll 的 SHA-256 与上表一致。以下为 Ghidra 桥接工具 6.8.0、Ghidra 12.1.4 静态反编译，分析配置摘要为 `e763201e522a4b123fb330eede09834c44ddf2bb90702e50eea219801be95539`；地址绑定上述文件，不是运行时地址。证据包保存在忽略目录 `temp/arcgis/arcmap101-version-local-evidence.json`，含本机路径，分享前需脱敏。PDB 加载状态未知，虚函数类型和原始名称可能不完整。

- `0x7b70a8e0`（`ev_7ff48670ca2f323b29dd5a989d0667c687994ef8d4d95e9f3fd73a00f8769566`）在状态允许时将输出初始化为 `5`，获得已有存储或调用 `StgOpenStorage`。取得相关接口后，通过存储虚表 `+0x10` 打开 `Version`，连接一个流对象，调用 `String::Read`，随后从底层流调用 `AfStreamRead` 读取 2 字节到初始化为零的 short。该有符号 short 小于 `0x12` 时输出变为 `3`；之后调用接口 `+0x28(0x12)`。两个读取调用的返回值在此处未被检查。未打开 Version 或未取得接口时不能据此推断其内容。
- 静态直接调用者 `0x7b69f6b0`（调用关系 `ev_57a7348949d6962ee9bd1dc996cfa1939921e96137f010b4c74a9b1786288a7a`、伪代码 `ev_ddbfede90d4badb17f0f9688fef19cd6b550b1c3a35d3228072824d7f03da5e6`）在一个分支调用 `0x7b7098b0` 成功后，按另一虚调用的结果条件性调用该读取函数，并据其输出是否小于 4 决定后续虚调用。它没有检查此读取函数的返回值；该调用者的完整类身份和文档打开入口尚未闭合。静态调用者列表不覆盖未解析的间接调用。
- `0x7b6a53e0`（`ev_04c4d415fbbd9e11e915ee2de58e71b826106f8db74b7ad527b0596543655fdf`）操作另一条名为 `Mx Document Version Info` 的流，写 4 字节并构造 `Build Number = 10.1.0.3035` 属性。其反编译带有重启次数超限警告，后续序列须结合汇编复核。它与 `Version` 的局部读取不是同一条流，不能把构建号当作 `Version` 的字符串或 short。

与 Git 历史 `c17b324:docs/mapdocument-native.md` 记录的 10.8 `0x10076ef0` 比较，两者局部顺序均为打开 `Version`、`String::Read`、读 2 字节、以有符号 short 比较 `0x12`，且小于阈值时输出 3；**默认输出不同**：10.1 为 5，10.8 为 `0xb`。这只是局部静态行为对照，不证明字符串的 10.1 字节布局、字段语义或两版本文件兼容。10.8 亦有单独的 `Mx Document Version Info` 构建号写入分支，写入 `10.8.0.12790`。

此时尚未确认 10.1 的 `String::Read` 实现（后续复核见下节）、`Version` 写入者、short 和尾部来源、完整错误及短读行为、实际版本映射或接口归属；不得据此把已有 10.8 读取器应用于 10.1。未在 ArcMap 10.1 或 QGIS 中人工验证。

## 10.1 AfCore 字符串函数（2026-11-13）

后续复核 AfCore.dll 的 SHA-256 与上表一致；Ghidra 桥接工具 6.8.0 / Ghidra 12.1.4。导出表 `ev_f4c633d630f11595222bc5b5740eb493a0518c3f5a8ae101a8ac076fcb659f6e` 将 `String::Read` 和 `String::Write` 分别定位到 `0x68ab46f0` 和 `0x68ab4680`。证据包位于忽略目录 `temp/arcgis/arcmap101-afcore-strings-evidence.json`，包含本机路径，分享前需脱敏。

- `String::Read`（`ev_09d2a18062449c0bafef450a9fad8523558c7387560e0f26ac74ef561334f01f`）先请求 4 字节作为长度；返回值非负且读取量与长度均非零时按长度分配，再读同样字节数，返回值非负且读取量非零时赋值。它未检查两次读取是否完成请求，也未显式检查长度偶数或末尾零。PageLayout 上节的 Version 分支调用了此导出，但中间流对象的读行为仍需确认。
- `String::Write`（`ev_0fece9ecedc0df634a797a98e560cfb96cfc5a063ce911573357779071bedb1b`）计算 `cb = n * 2 + 2`，写入 4 字节 `cb & 0x7fffffff`，再写 `cb` 字节；普通输出包含两字节终止零。算术溢出及掩码不应作为安全读取规则。
- 另有独立的 `ReadString` / `WriteString` 导出（分别为 `ev_8c6838cc7ff0770ea71ca4c9b2fc323da53c2a405967a0d7fdcecc7fbf1e4222`、`ev_be0ffb257d439103a9cfe48ba6c6ca183132976c2dd2ec720f2a627f5f99cedf`），其长度处理不同；不可仅按字符串名称把两组函数当成相同格式。

上述 `String` 局部逻辑与 Git 历史 `7326c98:docs/native-strings.md` 所记 10.8 分支相似，支持进一步核对严格读取子集，但不证明全部字段、全部版本或异常输入兼容。`Version` 写入调用者、ObjectStream 转发、short 和尾部依然未知；不能据此识别 MXD 版本。未运行 ArcMap，未做人工验收。

`native_string::read_string_10_1` 为明确调用点提供普通写出布局的严格安全子集：限制资源、检查完整长度、UTF-16 和终止零，失败时保持游标。它拒绝原生函数可能接受的短读及提前零；合成测试不证明任何 MXD 字段或软件兼容性。〔补记 2026-11-15：本段末「也未接入 Version 流」已过时——`version_stream::read_arcmap_header_10_1` 的头部文本即经本读取器族（`read_string_10_1`）读取，10.8 布局读取器（`read_layout_10_8`）经 `read_string_10_8` 同源；`version` 命令经其接入 `/Version`，Map 数据框名称读取接入见「MXD 解析」相关条目。〕

## 10.1 SystemCore 接口候选（2026-11-13）

复核 SystemCore.dll 的 SHA-256 与上表一致。Ghidra 桥接工具 6.8.0 / Ghidra 12.1.4 搜索 10.8 研究记录中的接口 GUID `18a45ba7-1266-11d1-86ad-0000f8751720` 的内存字节，在已加载块找到 `0x80070fb0` 和 `0x8007123c` 两处（`ev_712f93100d5351914d87edbed5ae74d2b31b3dee650382be3b65875b4cd0e22c`）。静态引用分别指向 `0x7ffcef90` 和 `0x7ffcf3f7`（`ev_9a6535d653026afef9108d944ad6981796d5706292b49f3888a8b7e6c9307fab`、`ev_2ae2363dfa066dc275fe3a1384eb403b281f37d1f890f3ada28d64259564ab3b`）。

反编译 `ev_9f7b307745651c16e84d3acce94d1db216033768f5e8bf496b45d2999c3e2e28` 显示前者所在函数创建实例并用该 GUID 查询接口；`ev_6c3bc7a592db323f0f4a39001ab7e65f95f1d2871297c61897bb3e36c5556fc5` 显示后者所在函数对该 GUID 的匹配分支返回对象基址 `+0x10` 的指针。仅凭这两处尚不能确定对象身份、构造后的实际虚表、SetStream、读取转发或持久化规则；还需追踪类工厂和构造过程。静态引用可能遗漏间接访问。证据包在忽略目录 `temp/arcgis/arcmap101-systemcore-guid-evidence.json`，包含本机路径，分享前需脱敏。

## 10.1 ObjectStream 构造、转发和局部对象头（2026-11-13）

再次核对五个文件 SHA-256 均与上表一致。以下为 Ghidra 桥接工具 6.8.0 / Ghidra 静态分析，地址和结论仅绑定上表 10.1.0.3035 文件；证据包为忽略目录 `temp/arcgis/arcmap101-systemcore-followup.json` 和 `temp/arcgis/arcmap101-pagelayout-followup.json`，含本机路径。无目标软件运行观察，PDB 加载状态未知。

- SystemCore `0x80047930` 分配对象并调用 `0x7ffcf030` 构造（`ev_9bc60c6f4ec67af8bb83aa60f0c84497fc7c9d972d26646171497ee9711e1d93`、`ev_1c033973c9ad90c7195b2bfcb5c9b3e5c7ec2271ae350ed0f452e7f96d68d972`）。构造函数在基址 `+0x10` 写入虚表 `0x800710dc`，在 `+0x14` 写入 `0x80071140`，并把基址 `+0x54` 初始化为 5。此前 GUID 匹配分支返回基址 `+0x10`。`DllGetClassObject` 跳至 `0x80054220`，后者遍历类表并间接调用工厂；尚未把该类表项与构造入口完全闭合。
- 静态映像中 `0x800710dc + 0x0c` 指向 `0x7ffcf520`：该函数对接口指针 `+0x10` 的底层流调用 `AfStreamRead`，流为空时返回错误（`ev_c92caa49d5ae7b26e9b882b07f09ee7343cef079bbbfb9136bf30a2f8ad24084`）。`0x80071140` 的 `+0x0c` 和 `+0x10` 分别指向 `0x7ffd0610`、`0x7ffd0630`，写入和读取接口指针 `+0x40`，即基址 `+0x54`；这只是内存属性，不证明磁盘版本映射（`ev_9bdf4e90472f1cab336dd2150f277f949c61b3a9df84b37aba2848585c22d2f6`、`ev_2d3a8eb592c8597a227bfe3e74c588d52da6a754ee6c7d649de00977fa09e059`）。
- 接口虚表 `+0x44` 指向 `0x7ffcff70`（`ev_9de2daa6a8b5b655f72ff271eb5264acc7ae71b76a574db85f3567e44c6d0162`）：从底层流请求 16 字节 GUID，与零 GUID 比较；非零时请求 4 字节键，查询对象表，未命中时创建实例、登记并进入普通或 VariantStream 持久化分支。局部结构与既有 10.8 对象头研究一致；读取量未严格检查，具体失败恢复、替换分支及对象体边界尚未知。析构 `0x7ffcf200` 遍历两张表并释放对象（`ev_ec7a972576ac3aeacffee0a2c5915759a49608f1bde254b83d9f6056f0d1a7f1`）。
- PageLayout `0x7b70a8e0` 使用类 GUID `043731d0-a7cf-11d1-8bd1-080009ee4e41` 创建流对象、调用接口 `+0x38` 连接 Version 流，再经该对象调用 String::Read，直接从底层流读取 short（`ev_1e02d5298f0482880a788a40d804effcee0ea0bcd35375ce75bd60c9bec5d13c`）。同一 GUID 也出现在 SystemCore `0x7ffcef40` 的创建调用；但类表映射、连接槽位及实例身份仍须闭合，不能据此认定 Version 流全部字节规则。`0x7b7098b0` 在打开存储后调用 `0x7b708d00`；后者大型反编译的值流被截断，完整文档打开和写入路径仍待逐分支复核。

`object_stream::read_header_10_1` 仅对调用者已确认的对象起点提供严格完整读取：零 GUID 消耗 16 字节，否则保留原始 GUID 与 4 字节键；未知对象体不读取，失败不推进游标。与原生可能接受的短读不同；固定宽度没有外部长度字段，偏移溢出由 `Reader` 的检查保护。它不接入 `/Maps`，不识别未知类或引用，更不证明转换能力。ArcMap 10.1 和 QGIS 的源工程/转换结果目视对照仍未进行。

## 10.1 版本 IID 和写入候选（2026-11-13）

再次核对 AfCore、SystemCore、PageLayout 三个 DLL 的 SHA-256 与基线一致。以下是 Ghidra 桥接工具 6.8.0 / Ghidra 12.1.4 的静态观察，地址只适用于上表 10.1.0.3035 文件。三个证据包分别保存在忽略目录 `temp/arcgis/arcmap101-version-iid-afcore.json`、`arcmap101-version-iid-systemcore.json` 和 `arcmap101-version-write-candidates.json`；含本机路径，分享前须脱敏。PDB 加载状态未知，间接调用和实际运行情况未覆盖。

- AfCore `AfStreamGetDocumentVersion`（`0x68a84760`）先将结果初始化为 5，对非空输入调用 `0x68a7c1d0`；取得接口后调用其虚表 `+0x10`，最后返回结果。汇编显示 `0x68a7c1d0` 用 `0x68c6dcb8` 处的 IID 查询输入接口（`ev_ab79989d80acf259ea479e4f00b6b62b5c87ebc7eda573976e3e5d343ef1d909`、`ev_2a16cd07d8b4514456cf763585d21960a60d01ac86c9dc8df1fd36e36c87cf4e`）。该处 16 字节为 `55 3c c4 ec 48 01 c1 4e bf 87 b9 a1 83 c5 dc 98`，即 `ecc43c55-0148-4ec1-bf87-b9a183c5dc98`（`ev_ae3a6b672b96a8b912de6ceb924a6782b515f4ae3afc49a98e39c125008f23cb`）。
- SystemCore 对同一字节的加载块搜索命中 `0x8006db38` 和 `0x80074b58`（`ev_4d910cf97bc32c6b91e2be2b5a67c832a32c5f33fdef4461488d037251e9050f`）。前者的四个静态引用均在 GUID 比较分支中：`0x7ffcf3f0` 匹配后返回对象基址 `+0x14`，与上节 ObjectStream 构造后的 `0x80071140` 属性虚表相连（`ev_823f560dec0dda3aba675063d6346d30dc5f5799e30dafcb1edc7c6d97a49b71`）；`0x7ffc5a90`、`0x7ffcbb50`、`0x7fff9ee0` 均返回各自对象基址 `+0x18`（`ev_12f86a8317173f4f4591575e033c1a6d97217fd5ba5c6b56cd0cda978d8983f9`、`ev_6d11a5edfe85f142b68b6b9d8bf9c316d6c47269ce99dc4059886b359b722345`、`ev_e663ad7bc7fb9e5f802185bcd2c18a96806af44b592959a863fb38d42c6de1b2`）。后三者的类名、构造后虚表和实际实例尚未闭合，不能认为只有 ObjectStream 实现此接口。第二处引用 `0x7fffb920` 是接口查询，不是实现证据（`ev_528986a60a4753e48cc01803d4367d878a080e57785cc9185296bc0c92149fbb`）。静态引用不构成全安装包实现者清单。
- PageLayout 中对 `String::Write` 导入的已解析直接调用者为 `0x7b691b50`、`0x7b692ce0`、`0x7b692e00`、`0x7b6be580`（`ev_d50028d7601beda089756d254d84cc0f91ad3b7ec38ba47b141f4770f7bc9eb7`）。前三者属于以 `Metadata` 为名创建流的路径及其分支（`ev_10a4bc2d2655aa770b1cf2192c699231922a0fc8a6914026133936f8c3f33411`、`ev_50db9824972419e6d338bf0a36926fdd757bdd266d415247a8999c05a2bb66f2`、`ev_b95185c5df4a85eec7ce1ceb22f89bc3eb5dd749133be47a98933e1d7656caa8`）；第四者在对象保存序列中循环写字符串和其他字段（`ev_b950132320e3cd511970f807385233a69e6568ac92a663ca6d6201b7232a7aea`）。这些观察未将任何调用闭合到 `Version` 写入；直接调用者清单也不能排除其他模块或间接调用。

本节调查时尚未找到 `Version` 写入者；后续追踪 ArcMap.exe 的结果见下节。目标软件运行行为和 ArcMap/QGIS 人工目视检查均未验证。

## 10.1 ArcMap Version 头部读取与写入（2026-11-13）

从 README 所列 Desktop `Setup1.cab` 提取 `ArcMap.exe.E97001B0_1E76_4BE8_B51F_269775FE0A80`。PE 机器类型为 x86，版本资源声明 FileVersion/ProductVersion `10.1.0.3035`、InternalName `ArcMap`、OriginalFilename `ArcMap.exe`、CompanyName `Esri`；SHA-256 为 `1fb79eee6b442bd61c44dd3d0864ddfff06b1df882ddc59fb87380bb3ec5af97`。这是文件身份声明和摘要，不是签名真实性或运行验证。Ghidra 桥接工具 6.8.0 / Ghidra 12.1.4，地址为该静态映像虚拟地址；证据包 `temp/arcgis/arcmap101-arcmap-version.json`、`arcmap101-arcmap-version-followup.json`、`arcmap101-save-version-table.json`、`arcmap101-objectstream-count.json` 位于忽略目录，包含本机路径，分享前须脱敏。

- ArcMap 保存入口 `0x466fb0` 创建 `Version` 流，向连接的对象流调用 `String::Write`，再向底层流写 2 字节 short。版本索引由虚调用提供，初值为 5；文本由资源 ID 根据索引选择：0、1、2、3、4、其他分别为 `0x14d`、`0x173`、`0x186`、`0x11a`、`0xe804`、`0x193`（`ev_0eed88af68bd8247c1b0dd3ff7b9746c42b71db0706a30785bed8d3b3b7af7b3`）。资源句柄由 `ESRILocale::LoadLocalizedRes` 获取，失败时使用传入模块句柄（`ev_b02d3d1104e69ced5a723bf7805378401b5ef0b5ddb831d9f49dec8bae88b944`）；不能仅根据一个文件的资源表假定所有运行环境的具体文本。输入索引大于 0 时，保存代码记住当前位置并先写 4 字节零，后续回到该位置，用对象流 `+0x5c(0, &value)` 的结果回填。反编译把长函数的跳转拆成多个函数，回填汇编位于 `0x46bfe4..0x46c07c`；原保存函数和后续片段分别见 `ev_0eed88af68bd8247c1b0dd3ff7b9746c42b71db0706a30785bed8d3b3b7af7b3`、`ev_9c07a62fc7e28a0869a85e543734a3d5277d7dfe49a6962bc8a07fa4600d0a15`。
- short 来自 `AfStreamGetSaveVersion(index, 6, table)`；ArcMap 静态表 `0x54bfb4` 的六个小端 short 为 `[10, 13, 14, 16, 18, 19]`。10.1 AfCore `0x68a847f0` 在表非空且长度非零时，对超过末项的索引使用最后一项，否则索引表；空表或零长度返回 -1（`ev_abca4692ee1d98e672132f9cf11684cb698e485cbb2b938f5559ffc66a2b4b0c`）。原生分支没有检查负索引；Rust 写入器支持非负 i32 索引并按原生规则截到最后一项，拒绝可能导致越界访问的负索引。索引大于 5 时的回退行为不表明它是已知版本。
- ArcMap 读取入口 `0x4764d0` 打开 Version，尝试读取字符串，读取成功时将文本传给对象流相应槽位；随后读取有符号 short，读取返回值为负时退出，short 大于 `0x13` 时拒绝。short 大于 `0x0b` 时再请求 4 字节，并将值传给对象流 `+0x54(-1, value)`；该 4 字节读取返回值在此处未检查（`ev_1d35977adeea827f978a8bf7905268b79aea75c99d491dc10b23f69c2fdaf67a`）。原生短读未严格检查，Rust 则要求完整输入并保留失败游标。PageLayout 的另一个读取分支输出 3 或 5，不能与此处 short 支持上限混为一谈。
- SystemCore ObjectStream 虚表 `0x800710dc` 的 `+0x5c` 为 `0x7ffd05d0`，根据布尔参数返回两张表之一的计数字段；`+0x54` 为 `0x7ffd0550`，把传入计数除以 10 并调用表重分配函数，后者至少分配 17 个桶（`ev_e903330ad760224fa227a17c39f77e94ccd4a5e4ea49446c797787529c96a67f`、汇编 `ev_ef70c36c1dde1a1ca58ab444267ad14885c584b4694ecd33afd88e60f09effb2`、`ev_7f110c62e3c4a18763c4f9b771d79160cc3bed7e9845d0e319573d3cf7c1b66e`）。写入取参数 0 的表，读取传 -1 选择另一张表；这是一项容量预估信息，不能解释为图层数。
- `MxTools.dll` 10.1.0.3035（SHA-256 `d29677c8514e705c6585b1b5a27d4e5cf32f7326891ccfe6ed7beeb70ca51347`）`0x100e6630` 将读过 Version 前缀的对象流传入 `DocumentInfo`（`ev_307b5b91ea44cc7b987db49ff39314f5250632eb772757c204df4d3d95db7e4d`）。PageLayout 的类表将 CLSID `5012efc9-6d2c-4f0e-8513-5349010cbce3` 关联到 DocumentInfo（`ev_956968fff9a3b39fd0bc53425996c0f3d123b8edc1db293cee388ea74d3d4618`）；其读取函数 `0x7b691650` 先把该对象流重新连接 `Metadata`，因此后续读的是 Metadata，不是 Version 尾部（`ev_014bceef23ed5ff296690dd48adc003fc0e7b56c1bdcc92379b5542b38d30c8b`）。

Rust 的 `read_arcmap_header_10_1` 和 `write_arcmap_header_10_1` 实现上述正常头部的严格读写：保留任意剩余数据，要求完整计数字节，拒绝过大 short、无效 UTF-16、缺失终止符及不匹配的保存参数。它们不声称替代完整保存过程，文本由调用者提供，对象计数须由实际对象序列化获得。合成测试覆盖六项映射、条件边界、截断和失败游标。仓库参考样本辅助观察为文本 `10.1`、short 19、计数 2267、无剩余字节；该样本不是独立的目标软件执行验证。

SystemCore 其他 IID 匹配分支的构造与虚表复核见下节。保存版本索引 3 的运行时资源解析、Version 在所有旧版分支及失败情况下的流边界和目标软件运行行为仍需进一步验证。ArcMap 10.1 与 QGIS 的人工目视检查未进行。

### 10.1 Version 写入结束位置

以基线表中的 ArcMap.exe 和 PageLayout.dll 10.1.0.3035 为输入，用 `objdump -d` 复核保存例程与跨模块的流切换。下列地址均为对应 PE 的静态虚拟地址。

| 模块和调用地址 | 流生命周期 |
| --- | --- |
| ArcMap.exe `0x4674bb`、`0x4674cf`、`0x4674f6` | 以 `0x55506c` 的 UTF-16LE 名称创建 `Version`，另存一份 IStream 引用到 `[ebp-0x15c]`，并用 ObjectStream `+0x38` 绑定该流。 |
| ArcMap.exe `0x4675ec`、`0x46769d`、`0x46776b`、`0x467788` | 依次写字符串和 short。索引至少为 1 时先记下当前位置，再写四字节计数占位。随后 AfDoc 的保存调用接收 IStorage。 |
| ArcMap.exe `0x467b3d`、PageLayout.dll `0x7b691bc1`、`0x7b691bf6` | ArcMap 把同一个 ObjectStream 交给 DocumentInfo 保存槽。PageLayout 创建 `Metadata`（UTF-16LE 字符串位于 `0x7b71c878`），并在分流旧版与新版格式前绑定它。创建失败则经负 HRESULT 返回，ArcMap 退出保存。后续 ArcMap 可再切到 `Templates`，因此 `0x467e59` 对当前对象流的四字节写入发生在离开 `Version` 之后。 |
| ArcMap.exe `0x46c039`、`0x46c062`、`0x46c076` | 索引至少为 1 时，使用保留的 IStream 引用寻回占位位置，读取对象流写表计数并覆盖原四字节。其余对保留引用的访问用于释放。 |

因此该 10.1 原生保存路径的 `/Version` 在 short 后结束（索引 0），或在四字节对象键计数后结束（索引至少为 1）。反汇编确定了写入边界。对两套安装介质提取的 134 个流再按字符串字节数和有符号 short 独立核对，全部在已知字段处结束，去重后有 56 份不同的 `/Version` 字节序列。将来如果输入中确有剩余字节，解析器继续将其保留为未知。ArcMap 10.1 中的实际保存和回读仍待人工验证。

## 10.1 版本接口实现及保存分支复核（2026-11-13）

以下继续使用上文 SystemCore 和 ArcMap 可执行文件的摘要；Ghidra 桥接工具 6.8.0 / Ghidra 12.1.4，静态证据包为忽略目录 `temp/arcgis/arcmap101-version-iid-constructors.json` 与 `arcmap101-version-followup-2.json`，含本机路径。类名取自 Ghidra 的类型信息，构造后的具体虚表和访问方法另以地址复核；不表示已运行这些对象。

- 四个构造函数将 `IDocumentVersion` 子对象放在对象基址 `+0x18`，最终虚表依次为：`BufferedFileStream` `0x8006db14`、`FileStream` `0x8006fb1c`、`MemoryBlobStream` `0x800709ac`、`VariantStreamIO` `0x80074708`（`ev_ee2865fbaf435c709273fb7349c590dfa454b763949541c0d1a78678be0742e8`、`ev_68052f8df22606836258cb02bfabde30358aac22ffd9af74b7193560ac52b69a`、`ev_ce0e6f3a9865cdda7140735305b96e7f090e49c89fbf0c557a094e8c13c76758`、`ev_d2211dca6de4067c3ae228deff3d6879e306241c8eb7d525637623d1d4e7a718`；汇编 `ev_ac354ed65929904eeba0b1fb1ed200bcad6ccc6c7c244813576a57655ad36717`、`ev_7771a6828258c43acb786d5ecc8af66579b0b2e0bcb188aa0067f987001cc59c`、`ev_615ae2f39a8488a1de0cbdddfdd17ef08ca79a04d2b33958a4eb4488495cc750`、`ev_e09a1e01853e1d272eb34323fe7865a7e17472be57768d825244f0c5c4dde9d4`）。前两类共享查询分支 `0x7ffc5a90`，另两类分别使用 `0x7ffcbb50` 和 `0x7fff9ee0`；这些分支都将该 IID 映射到 `+0x18`。连同上文 ObjectStream，这是本次在 SystemCore 中确认的五个类，并非整个安装包的穷举。
- 前两类的虚表 `+0x0c/+0x10` 分别指向 `0x7ffb7ae0/0x7ffc1e10`，读写接口指针 `+0x14`（对象基址 `+0x2c`）；MemoryBlobStream 指向 `0x7ffcc460/0x7ffcc480`，读写接口指针 `+0x1c`（对象基址 `+0x34`）。三个构造函数均将对应字段初始化为 5；getter 的空输出指针返回 `0x80004003`。VariantStreamIO 的 `0x7fffa060/0x7fffa090` 在内部对象为空时返回 `0x80004005`，否则分别转发到内部接口的 `+0x0c/+0x10`（函数证据依次为 `ev_6bd88102d0f40d3b26e78cc9e75e7365a309016d72a0e63ba2a6bf11c69bb85c`、`ev_bec5abff7e42b02ef4d1a026e7554847e30c89a064e1b82e2a1d043e6647ed9a`、`ev_9b8aa90e5ca10ebbd7f979cf8d0dc83d7a32ef81c6fc317097df544089c72f26`、`ev_1d58fabfbf88ab57ce009b0c6c59854c1daf07a9932e801ef0639c4cb9ca0f7b`、`ev_859624aef0f636f9e2d93cd4795ace60dbcf6d42129139a67935ecc9d907bb9c`、`ev_c816ca7c8111acbf5fbb1d4ab5cae63b65ae27949684de3ff60c95d7f19e8b42`）。这些方法操作内存属性或转发，不是 Version 磁盘字段的读写方法。
- ArcMap 的 `0x472ac0` 打开 `Templates` 并在成功时将对象流重新连接该流，再读取模板数量和条目（`ev_199ef1d55356a5eececc4f036ec0268efa7bdcd1506c82ce8bc8815c06797db6`）；对应写入函数 `0x472e30` 创建并连接 `Templates`（`ev_3c2977eb36ade34db171f1ca33042628f703b668c36ab49edf5e500111f00fc7`）。另有 `0x46cde0` 在取得存储参数时创建并连接 `DrawingDefaults`，然后写入一组对象及两个 8 字节值（`ev_1903b11affe928cf82713eafc8b4e5258e90f33907cde0ada96bae6567b293be`）。这些写入不能只因复用对象流而认定属于 Version；失败或替代路径仍须按实际连接状态判断。
- `0x47a3f0` 的输出初值为 5；获取构建号属性成功时还会解析构建号并有条件地输出 3，否则在相应分支按 short 小于 `0x12` 输出 3（`ev_a74bbb9c6bea13321e4037134ac0e56150d621e72aeacd06cf85b48654666599`）。该条件涉及独立的 Build Number 属性，不能仅凭 Version short 建立完整版本映射。
- 独立使用 pefile 检查 ArcMap.exe 自身英文字符串资源：ID `0x14d/0x173/0x186/0xe804/0x193` 分别是 `8.3/9.0/9.2/10.0/10.1`；`0x11a` 却是打印错误文本。由于保存代码使用的句柄可能指向本地化资源模块，不能把 exe 表中的 `0x11a` 文本当成所有运行环境的实际输出，也不能猜测为某个版本号。资源候选仅为静态信息，资源句柄在目标运行环境中尚未确认。
- AfCore `ESRILocale::LoadLocalizedRes` 将传入模块的 `.exe` 或 `.ocx` 扩展名改为 `.dll`，取文件名并加 `Res` 前缀，再交给 `LoadLocalizedResFromFile`（`ev_a6659937223baa1554cbad185f9e04ccc46546738ac2ca7361796c1b1f02978d`）。后者在组合后的语言标识为 `0x409` 时直接返回空句柄，否则按配置目录查找并加载文件（`ev_0eed7e47f87c4c4d5d5a0f1857e7238a9a485ea71bc538abe41ee911fa27a54a`、汇编 `ev_b3119126fa317cb4bdcac528256891bdaeda8813c4e74e49b0241554b50f5afc`）。调用方随后在空句柄时回退到传入模块；但尚未在运行时确认该模块句柄、语言标识和 ID 3 的写出文本。证据包 `temp/arcgis/arcmap101-version-localization.json` 含本机路径。

## 10.1 SystemCore 类工厂与虚表闭合（2026-11-14）

复核 SystemCore.dll 的 SHA-256 与基线一致；Ghidra 桥接工具 / Ghidra 12.2 静态分析，证据包为忽略目录 `temp/arcgis/arcmap101-systemcore-factory-followup.json`，含本机路径，分享前须脱敏。会话期间出现分析实例切换到其他 DLL 的情况，以下仅引用 subject 与摘要核对为本文件的证据；未运行目标软件。

- `DllGetClassObject` 导出（0x800413b0）为对 0x80054220 的尾跳转（`ev_72cc5e294270d5f702c819cb619a4400ec321c0cf5ec8c6fd8777ebe24ef5793`）。后者按步长 0x34 遍历 0x800a4280 类表：每项 `+0x00` 为 CLSID 指针、`+0x08` 为工厂对象指针，以 CLSID 指针为零终止，命中时调用工厂虚表槽 0，未命中返回 `0x80040111`（`ev_82318213f921ead5f6a4a34f0e960ccd2eb51a156b9188edd3ef806dcac04c51`、`ev_ed7580eb757e6973147f02cc2da794f5cc6bfdf01f5ca0c86ce43b40116a5582`）。静态映像中工厂槽全为零（`ev_1c68cada82430b3ebc0571cb7c98419461ee0c3bbab1a8d98dba4e6a3361ea5c`），故静态可见条目只有项 0（CLSID `4287b5d9-32d2-11d2-a29a-080009b6f22b`，`ev_f9223e805d39b112622311e47d9985e295d145a8a28d1cfd324b077f0150b7f3`），激活工厂由运行时登记填充；登记扫描代码 0x80054290..0x800545fb 的寄存器全局恢复不完整，写入者未闭合。
- CLSID `043731d0-a7cf-11d1-8bd1-080009ee4e41` 全库唯一命中于 0x80070f80，创建调用点 0x7ffcef40 经 AfCore 导入 `AfCreateInstance`（导入槽 0x8006b070，导入名经 PE 导入表核对）以 ctx 0x17、IID_IUnknown 创建对象，成功后 OleRun 并查询 `18a45ba7-...`（`ev_63a255855bc517caa6aca0414c58e0782b538375acf5029784cdaf7edfd56b43`）。该 CLSID 不出现在 0x800a4280 类表；构造入口 0x80047930 的唯一静态引用是 0x8007d7a0 类描述表条目 0 的 `+0x18` 槽（`ev_9b240b7855fa0f93fed236c94ab124cd27214d1c56f384d3e9b7cbe69a1f51be`、`ev_a7b9e608902d71acae08c230b7c7d88fa53ddb59c68e7a55cb7ffd25c3c7810e`）。AfCreateInstance 如何到达该表属 AfCore 内部，本轮未闭合，不能据此断言完整工厂分发链。
- ObjectStream 主虚表 0x800710dc 实读 104 字节与既有 24 槽记录一致（`ev_e3256e591cd21f77043ec3732f288089728824d491e309c4bf9004892cfa3673`）。新反编译：`+0x0c`（0x7ffcf520）在底层流为空时返回 `0x80004005`，否则对该流全参透传 AfStreamRead（`ev_a4e60f15b9a0d9399c7d1d66d983df29756fc3d4a9e178f137dd6bc64248e38f`）；`+0x20`（0x7ffcf630）与 `+0x28`（0x7ffcf690）分别转发底层流虚表 `+0x20`/`+0x28`（`ev_8f5250f64bcd9d720c065492f8bb09bb505532323138ff7ded86a935b9567179`、`ev_9202a7908527df4281fe408344ae6afbb3981eab8edf0426f4b002c12878d682`）；按标准 IStream 布局后者对应 Seek、前者对应 Commit，此命名是推断。`+0x3c`（0x7ffcf770）输出内部流指针并 AddRef（`ev_244ca166a80eae6e1cede2ca81a2ba7d2fa5ff23b7a6ff96d4bd7db17718dec9`）。
- 虚表 `+0x40`（0x7ffcf7e0）为对象写出器：向底层流写 16 字节对象 GUID，查表命中则写 4 字节既有键，未命中则 AddRef、经 0x7ffdab10 登记并写 4 字节新键（键计数位于对象 `+0x2c`），随后按 IPersistStream（`+0x18`）或 VariantStream（0x1c 字节包装，虚表 0x80071220，`+0x10`）分派对象体保存（`ev_712934fb8673085a577b9d13451ea046039ec935f94d82ac582b9fbebffdb051`）。写序与读分支 0x7ffcff70 对称；这闭合了 10.8 与 10.1 均悬置的「GUID+键由哪个槽位写出」问题（10.1 范围）。空对象参数时写 16 字节零 GUID 作为结束标记。
- 虚表 `+0x04/+0x08` 槽值的汇编核对显示 0x80003340 属无关的 libcurl HTTP 类、0x80000370 为 std::vector 式插入实现（`ev_0789d9fe745089f3c651aaef5dd13319455fb96a427c1746b5a4e5dec1120e06`、`ev_8f4bc42bab609673c72e2f7c2d911c843ca272a373c1e1972053cf5ad08d8c28`），疑为 Ghidra 函数边界误并入，不代表对象流行为。
- IDocumentVersion 虚表 0x80071140 实读与既有记录一致（`ev_7cd0c1cee1b3c1fd3c9c17d8d639370ca193e5d7d9ad16cb2f94c62537f6b2ba`）。

仍未闭合：0x8007d7a0 类描述表的运行时消费者（AfCore 内部）、类表激活写入者、虚表 `+0x10`-`+0x1c`/`+0x30`-`+0x38`/`+0x50`/`+0x58` 逐槽语义、`+0x20`/`+0x28` 的方法名推断。0x7ffcff70 的读取量与错误分支维持对象体文档的既有证据，本轮未重新取证。全部结论为静态观察，未运行 ArcMap 10.1，未做人工目视验收。

## 10.1 Version 流对象身份与文档打开链（2026-11-14）

再次核对 PageLayout.dll 与 AfCore.dll 的 SHA-256 与基线表一致。Ghidra 桥接工具 6.8.0 / Ghidra 12.2 静态分析，地址仅绑定上述 10.1.0.3035 文件；证据包为忽略目录 `temp/arcgis/arcmap101-version-stream-identity.json`，含本机路径，分享前须脱敏。PDB 加载状态未知，间接调用未覆盖，未运行目标软件。

- PageLayout `0x7b70a8e0` 使用的类 GUID `043731d0-a7cf-11d1-8bd1-080009ee4e41` 在 AfCore 中只有一处数据 0x68c6bde4，唯一静态引用来自 `0x68a7c040`：该函数执行 `AfCreateInstance(CLSID, NULL, 0x17, IID_IUnknown)`、OleRun、再以 `18a45ba7-1266-11d1-86ad-0000f8751720` 查询接口——与 PageLayout `0x7b6a7030` 请求的 IID 相同（`ev_1133e1222d4a92fd290ed66b770f5fdd2f48a2a5ea9a94c680e4e355969d2f54`、`ev_a2ef8f1e…`、`ev_8bd46eea…`）。`AfCreateInstance`（`0x68a77660`）经 FactoryCache 或 `CoCreateInstance` 取得类工厂后调用其 CreateInstance（`ev_e82e11d6…`、`ev_9f3477cc…`、`ev_e847d5ae…`）。PageLayout 侧据此可在不依赖 SystemCore 类表的情况下到达该对象；SystemCore 类表项映射仍未闭合。
- AfCore `CreateMemoryStream`（`0x68a7bad0`）在 `CreateStreamOnHGlobal` 后用同一创建函数取得该对象并以接口 +0x38 连接新 IStream，确认 +0x38 为底层流连接槽位（`ev_b7b16c04…`）；PageLayout 的 Version 读取经该对象转发到底层流并调用导出 `String::Read`。字符串 `MapDocumentPackager` 在 AfCore 中仅为 Ghidra 符号字符串候选，未建立与该 CLSID 的绑定。
- PageLayout `0x7b7098b0` 调用 `StgOpenStorage` 后进入 `0x7b708d00`。本次取得完整伪代码（`ev_8207418e…`），此前「反编译截断」的记录不再成立。主干为：打开 `Mx Document`，首个 4 字节 int 大于 1 时返回错误 `-0x7fffbffb`；第二个 4 字节写入输出参数；对象流 +0x38 连接后按 4 字节计数循环以 IID_IUnknown 调用 +0x44 加载对象；随后按 GUID `dd94d76a-6d83-11d0-87ec-080009ec732a` 重连、读字符串、按 `dd94d76b-6d83-11d0-87ec-080009ec732a` 读 2 字节 short，为 0 时结束。short 非零分支继续按 `387bc1d1-3f54-11d1-885e-0000f87808ee` 与 `2ab49820-9406-11d0-87ef-080009ec732a` 读取，并创建 CLSID `e28c4e63-3f55-11d1-885e-0000f87808ee` 查询到前者。`Maps` 存储按 map 循环加载对象，随后打开 `PageLayout` 存储，同样按 dd94d76a/b 处理，其中 2 字节计数大于 2 时拒绝。这些 GUID 的接口语义与对象身份仍未闭合，不能据 GUID 名称推断字段含义。
- AfCore `0x68a7c1d0` 以 `ecc43c55-0148-4ec1-bf87-b9a183c5dc98` 查询输入接口，与既有 IDocumentVersion 判定一致，此处为汇编复核（`ev_0f8f2ce3…`）。

上述闭合仅是静态身份与调用链，不证明 Version 全部字节规则；`Mx Document` 前两个 4 字节字段、对象错误恢复、Version 写入路径仍未闭合。ArcMap 10.1 与 QGIS 的人工目视检查未进行。

## 10.1 AfCore String 流转发与写入调用者（2026-11-14）

证据来源：Ghidra 桥接工具（Ghidra 12.2）对 ArcMap 10.1.0.3035 提取文件的静态汇编/伪代码分析；输入哈希 AfCore `031858c4…cc47c17`、PageLayout `ba9e71f4…8de9d69f` 与「适配目标」登记一致。证据包：`temp/arcgis/arcmap101-afcore-string-forwarding.json`。以下均为静态结论，未经软件内人工验证。

### String::Read / String::Write 的流转发
- `String::Read`（0x68ab46f0）与 `String::Write`（0x68ab4680）的 stream 参数即调用方传入的 IStream COM 对象：读走 vtbl+0x0c、写走 vtbl+0x10（`ev_76ae0975fe419888dda3be7cdc4c54f8a8f41712f1ef1a19adb991a755dbb9d9`、`ev_99c7d298b3dfb63012a9da350b69078b53f82ba9f4670af3bdba995f384083cf`）。二者内部不调用 AfStreamRead/AfStreamWrite；到磁盘/命名流的跳转发生在 IStream 实现对象内部。
- String::Write 的长度前缀取自数据指针前 4 字节（wchar 计数），写入 cb = len*2+2 字节；第一写失败即返回，第二写 HRESULT 仅作返回值、不分支（`ev_99c7d298…`）。复核同版 AfCore.dll（SHA-256 `031858c414c0105b3b978c754f3d0f31ba1d98f15d44ff15b1589c9adcc47c17`）的 `0x68ab4696–0x68ab46a3`：EBX 持有 32 位 cb，`lea ecx,[ebx+ebx]` 接 `shr ecx,1` 等价于 `cb & 0x7fffffff`。首个 Write 使用该前缀，第二个 Write 在 `0x68ab46cb` 仍压入原 EBX。

### 短读边界（汇编确认）
- String::Read 先读 4 字节长度并 malloc(length)；第二次 Read 后只要 pcb>0 即把整个缓冲赋给输出——不检查 pcb==length、不校验终止零；长度 0、pcb 为空或分配失败返回 `0x80004005`（`ev_76ae0975…`）。原生行为比 `read_string_10_1` 严格读取器宽松：声明长度与实际不符时原生仍接受（尾部为残留内容）。Rust 侧报错为有意收紧，不是原生等价，需保持标注。

### 两族导出格式不可混用
- `String::Read/Write`（成员函数）：长度字段 = wchar 计数；Write 缓冲 = len*2+2 字节。
- `ReadString`（0x68a7b7a0）/ `WriteString`（0x68a7b800，自由函数）：长度字段 = 字符计数；缓冲 = count*2+2 字节（含终止零）；WriteString 空串跳过缓冲写（`ev_ae657f051921b5f59b069929f99553da525d417ccce1eab2ac769a2f73bee733`、`ev_fce7373c04463df6484e33423febb5ec82c83b573cdc31de9378aa9453f61d3b`）。
- 消费面：SystemCore 导入 ReadString/WriteString（ord 0x7c/0x7d）与 AfStreamRead/AfStreamWrite；PageLayout 不导入 ReadString/WriteString，字符串 IO 全走 String::Read/Write（`ev_a5191394…`、`ev_a961ccb6…`）。

### AfCore 内部调用者
- Ghidra 已解析直接调用（关系覆盖 complete，仅限非间接）：String::Write 仅 0x68a7cb50；String::Read 仅 0x68a7c6a0（`ev_4b1628fad48828db6b7f03b25159102eed7f28c3ba172487b4c08d92604c1b0b`、`ev_a7b0d2d9110eff62928b1a78b94e032f8c5014e298303fe62eb5851e56406ab7`）。间接/计算调用不在覆盖范围内，不得据此断言「仅此二处」。

### PageLayout 0x7b6be580 保存序列复核
- 签名 (this, IStream*, int)：写 2 字节标记 → SaveObject×2 → 写 4 字节元素数并循环 `String::Write`（同一传入 IStream）→ 一串标量 IStream::Write → 一次 AfStreamWrite → 枚举器循环 SaveObject（`ev_09065cfaca07782ec295b88687f3dbda5e35cc1f91dfc16eda4f4d8a67fe5e12`）。序列不含 Version 头部字段，与 MXD Version 头无关，维持排除。
- 唯一已解析调用者 0x7b6c6be0，为 this 指针调整转发桩（`ev_492b2687915a948ff8b642d7130f27dcf9429961905900a105bd0148f6624480`、`ev_9f132fd1a0107372c05edee3311520aac57f38bb7ff5d9fa38bd27b8babca8bb`）。
- 流身份（connect slot / 命名流）静态不可判定：函数只操作传入 IStream，slot 名在其上游；12 处计算调用未解析（`ev_655fb739…`）。维持「传入 IStream，由上游决定」的结论。

### 未解决问题
- 0x7b6be580 上游的流命名/槽位归属（需运行时观察）。
- AfStreamWrite `0x68a84850–0x68a8486b` 原样传递缓冲区与字节数到 IStream +0x10，掩码在上游 String::Write。
- AfCore 内 0x68a7cb50 / 0x68a7c6a0 的所属功能未展开。

## 10.1 Version 写入路径与写入调用者（2026-11-14）

证据来源：Ghidra 桥接工具 6.8.0 / Ghidra 12.2 对 ArcMap 10.1.0.3035（SHA-256 `1fb79eee…c5af97`，与「适配目标」登记一致）的静态反编译/调用关系分析；会话期间多次出现分析实例切换到其他 DLL 的情况，以下仅引用 subject 核对为 ArcMap.exe 的证据。全部为静态结论，未运行 ArcMap 10.1，未做人工目视验收。地址为该静态映像虚拟地址。

### 触发时机与调用链（逐级 xrefs）
- 写入器为既有记录的保存入口 `0x466fb0`。Ghidra `procedure_callers`（关系覆盖 complete，仅限已解析直接调用）显示其唯一直接调用者为 MFC 序列化函数 `0x47a740`（`ev_bbb3c9e9572240c6a4301294c8632d3cfb190b76ac26702e48bdbc0036c60fd5`）；`xrefs` 对 `0x466fb0` 返回同一调用点 `0x47a7c9`（`ev_92d139616b6002cd01209eff8f89fb1d121a5d53cf4768e98651bbef530db428`）。
- `0x47a740` 反编译确认为 `CDocument::Serialize` 覆写（CArchive 参数、AFX_MODULE_STATE/BeginWaitCursor）：按 `CArchive` 标志位分支——存盘标志置位时先 `COleDocument::Serialize` 再调用 `0x466fb0`（失败返回 0 时报错并 `AfxThrowFileException`），随后 `AfMainFrame::SerializeDockViewState`；装载分支则调用读取入口 `0x4764d0`（`ev_d51c4bdecf63a6d8fb20e7503e68dc54ea1bd619e05925fe90b1947c8ac092df`）。因此 Save 与 SaveAs 共用同一条 MFC `CDocument::Serialize` 路径，区别只在上游 CArchive 的文件对象；该上游（MFC OnSaveDocument 及命令层）本轮未展开。
- `0x47a740` 为虚函数覆写，Ghidra 无已解析直接调用者（`ev_e3c3014a19a51c24bd3bf7f0c83faa8e17cf7db3e1a8acacba1abded3bd8c427`），实际经 MFC Serialize 虚表分发；间接分发不在静态覆盖内。

### 写入函数内部的版本头部（反编译复核）
- `0x466fb0` 在存盘分支开头将 `local_150` 置 5，经虚调用 `(*(code**)(*in_ECX + 0x14c))(in_ECX, &local_150)` 请求版本索引；随后把该索引传给文档版本追踪对象（`(*local_16c + 0xc)(local_16c, local_150)`）（`ev_f5a988ce0a6025194d77c71ddd5b8d1259af71e5412cce061b04758224917ed0`，证据经 `inspect_analysis_view` 从保留证据 `ev_f5a988ce0a6025194d77c71ddd5b8d1259af71e5412cce061b04758224917ed0` 复核；0x466fb0 完整伪代码副本在本机 `/tmp/466fb0.c`，未入库。
- 版本索引经对象流 `QueryInterface` 连接 `Version` 流（`CArchive::CreateStream(param_1, L"Version", …)`）后：`String::Write` 写按索引选择的资源文本（0/1/2/3/4/其他 → `0x14d/0x173/0x186/0x11a/0xe804/0x193`），`AfStreamGetSaveVersion(local_150, 6, &DAT_0054bfb4)` 取 short 并 `AfStreamWrite` 2 字节；索引大于 0 时在当前位置记 4 字节零占位（先前 `Seek(…,1,…)` 记录位置于 `local_10c`）。这与 2026-11-13 节的汇编记录完全一致，此处为反编译交叉复核。

### 条件计数字段回填时机
- 索引大于 0 时，保存序列末尾回到记录位置：`local_160->lpVtbl->Seek(local_160, local_10c, local_108, 0, 0)` 后向 Version 流回写 4 字节（伪代码显示回写值为 `local_f4`，其写路径中未见重新赋值，仅初始化为 0；汇编回填序列 `0x46bfe4..0x46c07c` 的实际取值来源仍以 2026-11-13 节汇编记录为准，本轮未重新取证）。索引大于 3 时，随后创建并写入 `DocumentDatabase` 流。
- 版本索引由 `+0x14c` 虚槽提供、初值 5，其运行时取值（用户在保存对话框选择的版本）未在目标软件中验证；资源句柄仍依赖 `ESRILocale::LoadLocalizedRes`（见 2026-11-13 节），本轮未复核。

### 与读路径的对称性
- 读入口 `0x4764d0` 与写入口 `0x466fb0` 均由同一 `0x47a740` 按 CArchive 方向分发，构成 Save/Load 对称对；两者均通过 `CArchive::CreateStream` 打开 `Version` 命名流，写入顺序（String 文本 → short → 条件 4 字节占位/回填）与读取顺序（String::Read → 有符号 short（上限 `0x13`）→ short 大于 `0x0b` 时读 4 字节）逐字段对应。读侧的 4 字节传给对象流 `+0x54(-1, value)`，写侧回填使用对象流 `+0x5c` 语义（2026-11-13 记录）；两个槽位的具体语义仍未闭合。

### 仍开放的问题
- `0x47a740` 上游：MFC `OnSaveDocument`/`OnOpenDocument` 及命令层到该虚函数的完整分发链未展开（间接虚调用不在静态覆盖内）。
- `+0x14c` 虚槽的运行时版本索引来源与取值（SaveAs 版本选择 UI）未验证。
- 条件 4 字节回填的实际值来源（`local_f4`）与对象流 `+0x5c`/`+0x54` 槽位语义未闭合。
- 写入路径的所有分支（错误、旧版兼容）未逐条复核；全部结论未经 ArcMap 10.1 运行验证。

## 10.1 SystemCore 类描述表运行时消费者（2026-11-14）

复核 SystemCore.dll 的 SHA-256 与基线一致（`f63cf9494acc155df7fa6ffcfc388f867b76ed005eac074f67161b3f7de3ad1a`，文件 `/tmp/mxd-arcgis101-align2/SystemCore.dll.017F52BF_20D0_487A_A583_436DA6406CFF`）；Ghidra 桥接工具 / Ghidra 12.2 静态分析。地址只绑定该文件。会话多次出现分析实例切换到其他 DLL（PageLayout、ArcMap.exe）的情况，与既往记录一致；每次调用均核对 subject 摘要，非本文件的输出不作为证据引用。未运行目标软件。

### 0x800a4280 表的全部已解析访问者（xrefs 反查）

对类描述表基址 0x800a4280 的 `xrefs` 共 13 处（`ev_3a6e707cb40b7f5238f101767962d5b087fd66b4891f7c5cba2130288ff3e940`），全部位于 SystemCore 内部；归类如下：

1. **查表消费（DllGetClassObject 链）**：0x80054223、0x800542be、0x800542e4、0x8005431a、0x80054351、0x80054388、0x800543bc、0x800543ec、0x8005447d、0x800544b3 均在 0x80054220（DllGetClassObject 实体）及其相邻函数体内，即既有记录的按 CLSID 查表分发（0x80054220 反编译复核 `ev_624e979f1ba7a85f0a0d4036d05bb2d6a6cc26bc816561253a3eb398f998afcd`，与既有记录一致）。
2. **DllCanUnloadNow**：0x80054607 位于导出 `DllCanUnloadNow`（thunk 0x800413f0）目标 0x80054600 的表遍历体内。0x80054600 反编译（`ev_624e979f…` 同批）显示：对表中每项检查 +0x24 字段非零时按工厂虚表槽 0 创建实例（GUID 参数 0x8006ca90，输出实例指针），成功后调用实例虚表 +0x0c、+0x08 两槽（按 COM 惯例推断为 Release 类调用，命名是推断），最后返回 `DAT_800aa420 > 0`——全局计数决定模块可否卸载。
3. **CRT 清理**：0x80065600 为 `Unwind_80065600`（Ghidra 命名），唯一动作是调用 0x80053240 并传表基址 0x800a4280（`ev_624e979f…` 同批）。0x80053240 将参数指向的 12 个 4 字节字段逐一清零，其中 +0x08 字段非零时先调用其虚表 +0x08 槽（推断为 Release/析构）；这是进程退出时对表头对象组的析构清理，不是查表消费。
4. **登记/注销区间**：0x8006a4f9 位于表遍历/登记代码 0x80054290..0x800545fb 一带之外的一处代码尾部（详见下），0x80054290 起的遍历本身不直接引用 0x800a4280，而是遍历 `PTR_u_ComponentCategoryManager_800a4284`（表基址前一个指针槽）指向的另一张登记表 `DAT_800a4290`。

### 关键闭合：0x800a4280 类表与 0x800a4284「ComponentCategoryManager」表的分工

- 0x800a4280 类表静态实读 64 字节：仅前两项 `+0x00` 有值（0x8006df54、0x8006ddf4，应为 CLSID 指针；对应工厂指针 +0x08 等后续字段为全零），第三项起 CLSID 指针为零、即表尾终止（`ev_a436fb3e9b312513e925fce742ad36f13f904f2c6c55c36bc3125733819a14f7`）。这与既有「静态工厂槽全零、运行时登记填充」记录一致：静态可见仅 2 个条目，工厂指针留给运行时。
- 0x800a4284 的符号名 `ComponentCategoryManager` 来自 Ghidra 的类型/符号信息（PDB SystemCore.pdb 加载状态未知，名称是候选）。以 0x800a4284 为界区分两张相邻表：0x800a4280 是 CLSID→工厂的激活表（DllGetClassObject / DllCanUnloadNow 消费），0x800a4290 起步长 0x34 的表是**注册表登记描述表**（DllRegisterServer/DllUnregisterServer 消费），两者不是同一张表。此前悬置的「登记扫描代码 0x80054290..0x800545fb 写入者」由此闭合其身份。
- 步长 0x34 的巧合解释了此前把两个区间混为一谈的可能：0x80054220 激活遍历与 0x80054290 登记遍历均按 0x34 步进，但基址不同（0x800a4280 vs 0x800a4290）。

### 登记与注销入口（导出闭环）

- `esriDllRegisterServer`（0x800413d0，thunk → 0x80054290）与 `esriDllUnregisterServer`（0x800413e0，thunk → 0x80054440）为 PE 导出（`ev_f2444d14d6946bda8809d81b61c6c2e655a5469a243f4ac658f7a7ce4158c529`）；`DllRegisterServer`（0x800413c0）是独立函数非 thunk。0x800413d0/0x80054290 反编译（`ev_06847b6cc6ba9350a38e9737c1444f5611ff83a113337f6290831d758a52e8ef`）：
  - 遍历 0x800a4290 登记表（步长 0x34，以条目 +0x28（puVar5+10）为零终止）。每项 `+0x20`（puVar5[8]）为「已注册」标志：非零时跳过注册、仅做注销辅助。
  - 注册分支：`FUN_800548d0(puVar5[-4], puVar5[-3], puVar5[7])` 写注册表（`wsprintfW(L"%s.%s", L"esriSystem")` 拼接 ProgID、RegSetValueExW 写 HKEY_CLASSES_ROOT 路径，反编译显示为 ProgID、CLSID\{...}、版本化子键等多次写；wsprintfW 部分格式参数在伪代码中被省略，具体键名以字符串候选记）；随后对 5 组描述符调用 `FUN_800540e0`——每次经 `AfCreateInstance(GUID 0x8006c37c, NULL, ctx 0x17, IID 0x8006c36c, &obj)` 创建对象并调用虚表 +0x14 槽（推断为组件类别注册，命名是推断）；`puVar5[6]` 非零时 `FUN_800550a0` 写 `CLSID\{...}\ExtendedErrors`（默认值 ProgID 或 "Error Lookup Service"）。
  - 注销（0x80054440）结构对称：`puVar5[8]` 非零（已注册）时经同一 AfCreateInstance 对象调用虚表 +0x10 槽（`(**(code**)(*obj+0x10))(obj, piVar6, uVar7)`，uVar7 = (1, uVar2)），并调用 `FUN_80054180`（同 AfCreateInstance、虚表 +0x18 槽）替代 0x800540e0 做逐项反注册；`FUN_80054db0(wchar_t*, IID*)` 经 `ProgIDFromCLSID` 取 ProgID、截断首个 `.` 前缀后调用 `FUN_80054f20`，返回值决定是否继续。
  - `puVar5[8] == 0`（未注册）分支在注销路径中调用 `FUN_80053ff0`：AfCreateInstance 同上，构造 `{locale 0x409, 字符串}` 参数调用虚表 +0x0c 槽——与注册路径 0x800540e0 的 +0x14/+0x18 槽位区分。
- **结论（证据等级：静态闭合）**：登记来源是 PE 导出 `esriDllRegisterServer` 在安装/注册时被外部调用（regsvr32 式流程或安装器，运行时调用方未验证），逐条写注册表并经 AfCore 创建组件类别管理对象做类别登记；它**不写** 0x800a4280 激活表——激活表的工厂指针填充者仍未闭合。DllGetClassObject 的激活查表与 DllRegisterServer 的注册表登记是两条独立消费链。

### 0x8006a4f9 尾部引用

0x8006a4f0 实读 32 字节：`push 0x80053240; push 0x800a4280(6a 68 6a 34 68 80 0a 42 80 对应立即数序列按小端拆解)`，随后 `call -0xf35` 与 `ret`（`ev_e2bad61614a50c77e05510b2404b2874374c4674fce7ecae5408606a074c035b`）。该片段以 0x800a4280 表基址和 0x80053240 清理函数为立即数压栈后调用某函数——与 0x80065600 的 `Unwind_80065600 → 0x80053240(&PTR_DAT_800a4280)` 结构一致，判定为 CRT atexit/初始化器注册：把「以 0x800a4280 清理」登记进退出例程表。0x8006a4f9 是 call 指令的操作数位置，不是独立查表消费。该片段所属外层函数入口与调用时机未进一步闭合（候选：CRT 全局析构注册）。

### 表生命周期小结

1. **构造**：0x800a4280 静态含 2 个 CLSID 指针与全零工厂槽；0x800a4290 登记描述表静态填充完整（否则 DllRegisterServer 无从遍历）。
2. **激活填充**：运行时某处向 0x800a4280 表项 +0x08 写工厂指针——本轮仍未见写入者；候选包括 DllMain（0x8005b7d0 附近片段含 `push 0x8008ea68` 调用，字节 `ev_f94a243caa3289e10e97fff51d6a2f1ea93245233d7f9292e61bc5dce338328e`，未反编译确证）。**开放**。
3. **激活消费**：DllGetClassObject（外部 COM 请求，含 AfCore FactoryCache 经 CoCreateInstance 的间接路径）与 DllCanUnloadNow（遍历并实例化探测 + 全局计数 DAT_800aa420）。
4. **登记消费**：esriDllRegisterServer / esriDllUnregisterServer（仅安装/卸载时被外部调用，不影响 ArcMap 运行时查表）。
5. **析构**：CRT 清理（0x80065600 Unwind、0x8006a4f0 注册片段）经 0x80053240 清零表头对象组。

### AfCreateInstance 与文档打开链的衔接（复核）

注册路径的 0x800540e0/0x80054180/0x80053ff0/0x80054440 均以 `AfCreateInstance(&DAT_8006c37c, NULL, 0x17, &DAT_8006c36c, &obj)` 创建同一辅助对象再按槽位分派——与既有文档打开链中「AfCreateInstance(ctx 0x17, IID_IUnknown) 经 FactoryCache/CoCreateInstance」的机制一致；0x8006c37c/0x8006c36c 两个 GUID 的身份未闭合（候选：组件类别管理器及其接口 IID）。

### 仍未闭合

- 0x800a4280 激活表工厂指针的运行时写入者（DllMain 为候选，未确证）。
- DAT_800aa420 全局计数的增减位置（DllCanUnloadNow 语义的另一侧）。
- 0x8006c37c / 0x8006c36c GUID 身份与该 AfCreateInstance 辅助对象的类名。
- 0x800548d0 各注册表键名的完整格式参数（反编译中 wsprintfW 参数被省略）。
- `DllRegisterServer`（0x800413c0，非 thunk）本体未反编译。
- 全部结论为静态观察，未运行 ArcMap 10.1 安装/注册流程，未做人工目视验收。

## 10.1 Version 流对象接口 GUID 语义考证（2026-11-14）

本节闭合「10.1 Version 流对象身份与文档打开链（2026-11-14）」遗留的 GUID 语义问题：主干
`0x7b708d00` 读取的四个接口 GUID、Version 流对象创建/QI 涉及的各 CLSID/IID 分别对应什么
类型。证据分两路：Ghidra 桥接工具（Ghidra 12.2）对 PageLayout.dll（SHA-256 `ba9e71f4…8de9d69f`，
与基线一致）的反编译与常量读取；以及 10.1 安装介质（Setup1.cab，SHA-256
`6833035af901b4b46fe508485cdd5d26534bc27630c512f8bf87c5db417ddfe3`）内 `.olb` 类型库
的确定性解析。适用版本仅 10.1.0.3035。

### 工具与文件身份（偏离记录）

- 类型库名称解析未走 Ghidra 桥接工具：用 wine 11.21（`winegcc -b i386-windows` 编译的自写小工具
  `tlbdump.c`，调用 `LoadTypeLibEx` 枚举类型名/GUID/typekind）解析从 `.olb` PE 资源中
  提取的 TYPELIB 数据。这属于普通工具观察，不是 Ghidra 桥接工具 证据；名称↔GUID 绑定来自文件内
  静态数据，解析是确定性的，但 wine 的 OLE 实现与 Windows 原生可能有差异。工具与
  dump 输出在 `/tmp/mxd-arcgis101-guiddocs/wine/`（含本机路径，分享前须脱敏）。
- 类型库文件 SHA-256（`.olb` 为 PE 原文件，`.big.tlb` 为提取的 TYPELIB 资源数据）：

| 文件（Setup1.cab 提取） | .olb SHA-256 | .big.tlb SHA-256 |
| --- | --- | --- |
| esriSystem.olb.392FE3A8_65C9_4463_A15B_89F00F8F3FE8 | `6e9e90b8ee3f2618e7fd5c76a0096eac9c61f634809f79f21307047d124dbb92` | `0f3bc6496f2665cd6b03fa0071c0077f3b6fdab8f96c8b80f02beec36d7ad7a8` |
| esriCarto.olb.392FE3A8_65C9_4463_A15B_89F00F8F3FE8 | `b95e4a043c5776c41cee5601be0400a77a61cb1f4475b8bd2a5c43f4893cc51c` | `8a70f4094c85b966ce0b0129ad7fa3d9562269c73f87e4f70cbc78c75775b578` |
| esriOutput.olb.392FE3A8_65C9_4463_A15B_89F00F8F3FE8 | `9bd64325b27a302846048ab41e310df8b789aaa22476ad3424ae08f4fe830c83` | `9ee7476bf1085084c78920c8f48a02ed96e2c8a8a6fef97736ccc55c84540973` |

- 方法校验记录：本轮早期对 MSFT 类型库二进制结构的手工解析曾得到两个错误候选
  （043731d0→「IVariantStreamIO」、2ab49820→「IPageLayout」），均因记录对齐/字段偏移
  误判；经 `LoadTypeLibEx` 权威解析推翻（正确绑定见下表）。手工解析 MSFT 内部表不可
  作为语义证据，仅可用于定位。

### 逐 GUID 结论

typekind：3 = TKIND_INTERFACE（接口 IID），5 = TKIND_COCLASS（组件类 CLSID）。
「主干数据地址」指 PageLayout.dll 静态映像中该 GUID 常量的位置（`read_bytes` 证据）。

| GUID | 类型库名称（typekind） | 语义（在 0x7b708d00 打开链中的角色） | 主干数据地址 | 置信度 |
| --- | --- | --- | --- | --- |
| `043731d0-a7cf-11d1-8bd1-080009ee4e41` | esriSystem **ObjectStream**（5） | Version 流对象的组件类 CLSID：`FUN_7b6a6ea0` 以 ctx 0x17 创建（即此前记录的「Version 流对象」），随后 +0x38 连接 `Mx Document` 流、+0x44 按 IID 加载对象 | `0x7b71cf54`（`ev_1a2982126ad6003f54d1e164cc538e68b9bd085d030d5c078e5aa9b25bff1775`）；ArcMap.exe `0x15348c` | 确认（类型库 + 既有创建链行为证据） |
| `18a45ba7-1266-11d1-86ad-0000f8751720` | esriSystem **IObjectStream**（3） | ObjectStream 组件类的主接口：AfCore `0x68a7c040` 创建 043731d0 后 QI 此 IID，PageLayout `0x7b6a7030` 请求同一 IID；即「Version 流对象」对外暴露的对象流读写接口 | SystemCore 数据 `0xbf9b0/0xbfc3c`（QI 分支，见 2026-11-13 节）；ArcMap.exe `0x153c48` | 确认（类型库 + 既有 QI 行为） |
| `ecc43c55-0148-4ec1-bf87-b9a183c5dc98` | esriSystem **IDocumentVersion**（3） | 文档版本接口：AfCore `get_DocumentVersion` 内部 QI 此 IID（既有行为证据）；与 2026-11-14 节 AfCore `0x68a7c1d0` 汇编复核一致 | ArcMap.exe `0x15349c/0x153e54` | 确认（类型库 + 行为证据双重） |
| `dd94d76a-6d83-11d0-87ec-080009ec732a` | esriCarto **IPageLayout**（3） | 布局接口：对象流 +0x44 按此 IID 加载页面对象（`Mx Document` 分支与 `PageLayout` 存储两处），随后 `FUN_7b6c4490` 读名字符串 | `0x7b71fed4`（`ev_33debe16c2b062a953e9f6400489d74616ad8247d72a8beab7f907ca4ff99219`） | 确认（类型库 + 主干反编译，`ev_2740f60e…`） |
| `dd94d76b-6d83-11d0-87ec-080009ec732a` | esriCarto **IActiveView**（3） | 活动视图接口：读 2 字节 short 后按此 IID 加载活动视图对象（`FUN_7b6a7850` 存入输出） | `0x7b71fec4`（`ev_895a36f00837edfca2a3f6877d00bf3ef17240b0c858805ec9a772862a530cc3`） | 确认（同上） |
| `387bc1d1-3f54-11d1-885e-0000f87808ee` | esriOutput **IPaper**（3） | 纸张设置接口：short 非零的打印设置分支按此 IID 加载纸张对象；`FUN_7b70e800`（0x7b70e800）创建 Paper 后 QI 的目标也是此 IID（`DAT_7b721678`） | `0x7b7207cc`（`ev_c41b61c86a1e342d216d51365351dcec6c8e69964752a70da7c9683a21d9af50`）、`0x7b721678`（`ev_9354fbde58dcce79e1d28c392f7de363d46610d5f4fdcf67834363aaf71d8f0d`） | 确认（类型库 + `FUN_7b70e800` 反编译 `ev_a4b557cf…`） |
| `2ab49820-9406-11d0-87ef-080009ec732a` | esriOutput **IPrinter**（3） | 打印机接口：同一打印设置分支按此 IID 加载打印机对象（`FUN_7b70ea70` 存入输出）。定义于 esriOutput，另被 7 个类型库引用（esriArcGlobe/ArcMapUI/ArcScene/Carto/Controls/OutputExtensions/OutputUI） | `0x7b7207dc`（`ev_b2564889019cce52c2a2b99601445564b688630f28e59922a4a3b366fd237d95`）；PageLayout.dll 数据 `0x8f3dc`、ArcMap.exe `0x153b18/0x153cd8` | 确认（类型库 + 主干反编译） |
| `e28c4e63-3f55-11d1-885e-0000f87808ee` | esriOutput **Paper**（5） | `FUN_7b70e800`：`AfCreateInstance(0x7b7207ec=Paper, NULL, 0x17, IID_IUnknown)` → `OleRun` → QI `387bc1d1`（IPaper）。 | `0x7b7207ec`；PrintOut.dll GetClassID `0x7bcd63f0` 的常量 `0x7bce0c88`。 | 确认（PE 原始字节 + 类型库 + GetClassID），见[打印设置复核](mxd-page-layout-tail-20261118.md#非空打印设置) |
| `8f2b6061-ab00-11d2-87f4-0000f8751720` | esriSystem **Array**（5） | 数组组件类 CLSID：主干开头 `FUN_7b6a6f10(&local_30, 0x7b71df1c=8f2b6061, 0, 0x17)` 创建；`Mx Document` 循环内对每个按 IID_IUnknown 加载的对象调用其虚表 +0x14（按 COM 惯例推断为 IArray::Add，槽位名是推断）。语义：加载对象的收集容器（对象引用表载体候选） | `0x7b71df1c`（`ev_bb04b4bb7acd4f32477001ac38123945ba122a290e713da2f85ca029a66df26d`） | 确认（类型库）；+0x14 槽位语义为推断 |
| `00000000-0000-0000-c000-000000000046` | （标准 IID_IUnknown） | `Mx Document`/`Maps` 对象循环中 +0x44 加载对象所用的 IID（`DAT_7b71c76c`）；`FUN_7b70e800` 的 AfCreateInstance 输出接口 | `0x7b71c76c`（`ev_c9e321bca2c23df23c84cadd42fa553b6be3ea64113b4ad3eb7e834272785ee3`）、`0x7b71d15c`（`ev_f3d25eac162952237f698fd1650c42cad852e6050158acea0f02ac4a93f5e155`） | 确认 |

主干 `0x7b708d00` 完整伪代码证据：`ev_744a97894df9c8f6499aad01f15d9b12cc21c2fe5f620713a7a1f805b93a298f`/
`ev_2740f60e148d6285bc016fafae2c0d61b39fc28a90bf52a45e19bde2f7ce63a7`；
`FUN_7b70e800`：`ev_4d9173c8f48cc45565bf7027879cd807e1dbbbfaa346a8ed6ecad2d0e734674b`/
`ev_a4b557cfa3527572bd02113abb9e580021855c2d5b476bc2ae210652bad6b6c9`。

### 纸张创建分支的 CLSID 勘误

历史提交 `04641d4` 将 `FUN_7b70e800` 的
`AfCreateInstance` 参数地址 `0x7b7207ec` 记为
`558c4e63-3f11-11d1-885e-0000f87808ee`，由此产生了内部类名待办。
复核 10.1 PageLayout.dll（SHA-256
`ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f`），
布局分支 `0x7b709518` 调用 `0x7b70e800`，该参数地址的 16 字节为
`63 4e 8c e2 55 3f d1 11 88 5e 00 00 f8 78 08 ee`，对应
esriOutput Paper 的 CLSID `E28C4E63-3F55-11D1-885E-0000F87808EE`，
与类型库和 PrintOut.dll 的 GetClassID 一致。旧待办针对的是同一
地址的误记，至此关闭。此处为静态身份复核，未在 ArcMap 中运行。

### 与既有记录的衔接

- 「Version 流对象身份」节中「创建 043731d0 后 QI 18a45ba7」现可读作：创建 esriSystem
  coclass **ObjectStream** 并取其 **IObjectStream** 接口；「Version 流对象」即 ObjectStream
  组件实例（IVariantStream 家族的 IO 封装），不再是匿名对象。
- 主干 short 非零分支读取的 387bc1d1/2ab49820 现可读作：文档级**打印设置**（IPaper/IPrinter
  两个对象的持久化），其对象体序列化格式不在本节范围。
- `Mx Document` 分支按 dd94d76a 读字符串、dd94d76b 读 short 的两步可读作：加载
  **IPageLayout** 对象（附名字符串）与 **IActiveView** 对象（2 字节标记）。

### 未解决事项

- Paper 的 ProgID 和实际注册表登记内容尚未运行验证。
- 分流文档的直接 Paper 体及三类 IPrinter 对象体已补查。旧纸张有非空 DEVMODE 时的边界仍待实档复核。[打印设置复核](mxd-page-layout-tail-20261118.md#非空打印设置)
- 本节未展开 IPageLayout/IActiveView 的持久化字段。分流宿主中已解析的布局字段见[布局尾段复核](mxd-page-layout-tail-20261118.md)。
- Array 虚表 +0x14 槽位（Add 推断）与对象引用表的运行时行为未验证。
- 类型库解析经 wine 11.21 OLE 实现完成，未在 Windows 原生 `LoadTypeLibEx` 下复核；
  名称↔GUID 绑定为文件内静态数据，风险低但非零。
- 全部为静态结论；未运行 ArcMap 10.1，未做人工目视验收。

## 10.1 磁盘版本映射、属性来源与回填取值（2026-11-14）

本节闭合此前开放的三项：六项 short 与实际版本的对应（磁盘版本映射）、保存版本索引（CMxDoc vtable `+0x14c`）的运行时来源、写入路径 4 字节回填的取值来源；并给出资源文本映射和 PageLayout 默认输出差异的静态解释。方法：Ghidra 桥接工具（MCP 会话，Ghidra 12.2）对 ArcMap.exe 与 AfCore.dll 的静态反编译、字节读取与字节模式搜索；类型库枚举解析用 wine（`LoadTypeLibEx`，自写 `enumdump.c`，winegcc `-b i386-windows` 编译）——后者是普通工具观察，不是 Ghidra 桥接工具 证据；枚举成员名与值的绑定来自文件内静态数据，wine OLE 实现与 Windows 原生可能有差异。本轮从介质重新提取 `ArcMap.exe.E97001B0_1E76_4BE8_B51F_269775FE0A80` 到本机 `temp/arcgis101-bin/arcmapexe/`，SHA-256 `1fb79eee6b442bd61c44dd3d0864ddfff06b1df882ddc59fb87380bb3ec5af97`、PE x86、版本资源 10.1.0.3035，与「适配目标」一致；AfCore.dll（`031858c4…cc47c17`）复核一致。地址为静态映像虚拟地址，只绑定上述摘要。证据包 `temp/arcgis/arcmap101-version-mapping-evidence.json`（89 条记录，含本机路径，分享前须脱敏）。全部为静态结论，未运行目标软件，未做人工目视验收。

### esriArcGISVersion 枚举与磁盘版本映射（闭合）

esriSystem 类型库中的枚举 `esriArcGISVersion`（GUID `73ABEA55-3BC9-47D4-95C1-DEFA1924DE26`，typekind=0）经 `LoadTypeLibEx` 枚举成员值。10.1 侧文件 `esriSystem.olb.392FE3A8_65C9_4463_A15B_89F00F8F3FE8` 的 `.big.tlb`（SHA-256 `0f3bc6496f2665cd6b03fa0071c0077f3b6fdab8f96c8b80f02beec36d7ad7a8`，即「Version 流对象接口 GUID 语义考证」节表格中登记的同一文件）给出 7 个成员：`83=0、90=1、92=2、93=3、10=4、101=5、Current=5`。10.8 侧对照：从 `temp/arcgis/unpacked/Desktop/SetupFiles/Data1.cab` 提取同名 `.olb`（SHA-256 `9bfe98117d3e6d5f58b608f54e0a115831725cea10c4afd66a36ac723f7804d9`，pefile 版本资源 10.8.0.12790），直接对 `.olb` 枚举得 13 个成员：`83=0、90=1、92=2、93=3、10=4、101=5、103=6、104=7、105=8、106=9、107=10、108=11(0xB)、Current=11(0xB)`（注意无 10.2 成员）。这把保存代码中的「版本索引」确认为 `esriArcGISVersion` 枚举值。

结合既有写入器记录（`0x466fb0`：索引经 `AfStreamGetSaveVersion(index, 6, &DAT_0054bfb4)` 取 short，本轮重读表 `ev_a423e3a57bef01d05e4c258e48ec026dc7282bedff9ddd7be793981fd352d1c0` 仍为 `[10,13,14,16,18,19]`），磁盘版本映射闭合为：

| 索引 = esriArcGISVersion | 英文资源文本 | 磁盘 short |
| --- | --- | --- |
| 0（83） | `8.3`（ID `0x14d`） | 10 |
| 1（90） | `9.0`（ID `0x173`） | 13 |
| 2（92） | `9.2`（ID `0x186`） | 14 |
| 3（93） | 见资源节（ID `0x11a`，英文回退为打印错误文本） | 16 |
| 4（10） | `10.0`（ID `0xe804`） | 18 |
| 5（101 = Current） | `10.1`（ID `0x193`） | 19 |

索引超过 5 时 short 回退到末项 19（AfStreamGetSaveVersion 截断，既有记录），此时文本走 default 分支仍为 `0x193`。仓库参考样本（文本 `10.1`、short 19）与索引 5 一致。10.1 只能按上表写出六档；10.8 增补的枚举 6..11 在 10.1 写入表中无对应项。读侧判定（`0x4764d0` 上限 `0x13`、`0x47a3f0`/PageLayout `0x7b70a8e0` 的 short `<0x12 → 3`）中输出的 3 与 5 即枚举 `93` 与 `101`（10.8 侧为 `93` 与 `108`），这同时解释了「PageLayout `0x7b70a8e0` 默认输出 5 与 10.8 默认 `0xb` 的差异」：两版读函数在 short ≥ `0x12` 时输出**当时的 Current 枚举值**（10.1 = 5，10.8 = 11），short `<0x12` 时输出 3（93）。

### 保存版本索引的运行时来源（闭合到内存字段；UI 侧未追踪）

- CMxDoc（MFC 文档类，Ghidra 符号 `CMxDoc::vftable` = `0x54c294`）虚表 `+0x14c` 槽实读为 `0x47f580`（`ev_2e3210162c5e5e1ee96d16a20616d3d38fcf7198e64a21de252083e6b335ccde`）；`0x47f580` 反编译（`ev_08f6962abef50ec633dc35af711b2f24d1a6241774475f9a7059be6432795a80`）在 `this+0x1a4` 为空时返回 `0x80004005`，否则对 `*(this+0x1a4)+0x124` 的虚表 `+0x10` 调用并传输出参数——即保存入口 `0x466fb0` 里 `local_150` 初值 5、经该槽取版本的调用。
- CMxDoc 构造函数 `0x462630`（`ev_84b1aad779f3d0f7e69b228d54131277e6d96b28fd28519c21051b2368a09f7c`）：`+0x1a0` 存自 `CWinApp+0x160` 的 AfApp 对象；`operator_new(0x150)` 后调用 `FUN_00423bd0(*(this+0x1a0), 2, GetControllingUnknown(this))`，返回值存入 `+0x1a4`（Ghidra 对该字段后续调用显示符号 `AfDoc::FlagAsLoadedFromCommandLine`，字段类型名为 AfDoc）。构造函数内的 `+0x1a4` 写入是全 .text 唯一一处 `mov [reg+0x1a4]`（搜索证据 `ev_b9b76fd23c2b8343f7054ab8e6dca2d29646212489d39d0a2b9d23852c428398`）。
- AfDoc 构造完成函数 `FUN_00423bd0`（伪代码 `ev_589f8fbb1f75b235649fcb1959cf73bea162cbd618f32916d2b354934071ab13`、汇编 `ev_2c0448126b7315837c916d3e75fd393663e71be10e346380e82e0373644c9a5a`）按 PDB 符号写入一整排子接口虚表（`+0xe4 IMxDocument` … `+0x10c IMapDocument`、`+0x110 IDocumentInfo`、`+0x114 IDocumentInfo2/3`、`+0x118 IDocumentPreview`、`+0x124 IDocumentVersion`、`+0x128 IStateVersion`；随后第二遍以最终虚表覆写），汇编确认最终 `+0x124 = 0x545e40`，并在 `0x424000` 执行 `MOV dword [edx+0x14c], 5`——**AfDoc 版本字段初始化为 5（esriArcGISVersion101 = Current）**。
- 接口虚表 `0x545e40`（`ev_31e5563ae7c372c7cfa7a6b73007156f5c767c20cd0043680254e907a9ae8a3e`）槽 `+0x10 = 0x42b140`：`*out = *(this+0x28)`——this 即 `AfDoc+0x124`，故读取 `AfDoc+0x14c`（`ev_3c7701856b29120332c451583757a2c3c59ec120b55190e6ccbbcc81a8ca378e`）；槽 `+0x0c = 0x42b120`：`*(this+0x28) = arg`——put 版本字段（`ev_eb80159a91e6e4f1b2eccf9a1780fc07d2f2a0659736ee1152f1928fa2be5a21`）。`procedure_callers` 对 `0x42b120` 无已解析直接调用者（`ev_ffba9722f3f615586e1e3769961eebde25e7f58f0c4b412fa12fd19a758e2137`），即版本字段随后续变化只能经虚调用（如 SaveAs 版本选择）发生；UI 到 put 的间接路径本轮未追踪。
- 静态可见结论：新建文档的保存索引恒为 5（10.1），写 `/Version` 文本 `10.1`、short 19、条件计数与 `DocumentDatabase`（索引 >3）全部生效；「打开旧版本文档后字段是否被 put 改写」未见静态写入者（读入口 `0x4764d0`/`0x47a3f0` 只做 3/5 判定，未观察对 `AfDoc+0x14c` 的写），按现有证据候选为「保持初值 5，即保存即升级为 10.1」。此候选未经目标软件验证。
- 此前 SystemCore 五个流实现类的 IDocumentVersion 内存属性同样初始化为 5，与本节「默认 = Current」模式一致；它们是流侧内存属性，不参与本节 CMxDoc/AfDoc 链。

### 写入路径 4 字节回填取值（闭合）

回填汇编 `0x46bfc0..0x46c090`（字节证据 `ev_bb455b7080a15f118db3cfbd2b69167fd7253c210cdbb4b3693aff29d4d8183e`；该地址属 `FUN_00466fb0` 主体，`ev_140456d17e339c12c52049c4e022361ea08b43b3c82619612fa6df868f288e79`）手工解码确认：恢复 Seek 位置后，`mov eax,[ebp-0x158]`（对象流，保存入口内以 CLSID `043731d0-a7cf-11d1-8bd1-080009ee4e41` 创建，数据 `0x554e8c` 读出 `ev_9fd3084698f0175593cecf3aee5f9b6c858bb3b6a1f8543ff4b32d51a8a49e4f`）→ `mov edx,[ecx+0x5c]` → `call edx`，参数 `(this, 0, lea [ebp-0xf0])`——即既有 SystemCore 记录的 `+0x5c(0, &value)`「写侧表计数字段」读取；随后 `push 0; push 4; lea eax,[ebp-0xf0]; push eax; mov ecx,[ebp-0x105c]; push ecx; call [0x541168]`——IAT `0x541168` 经既有导入转储核对为 `?AfStreamWrite@@YAJPAUIStream@@PBJKPAK@Z`（hint 637；`0x541160 = AfStreamRead`、`0x541164 = SaveObject` 与既有记录吻合）。**结论：4 字节回填 = 对象流写侧对象引用表的键计数（键计数在对象 `+0x2c`，`+0x40` 写出器每登记一个新键递增），即本次保存序列中 SaveObject 登记的不同对象个数**；读侧对称地把该值传 `+0x54(-1, value)` 作读表容量预估（既有记录）。参考样本计数字段 2267 即该语义下的对象键计数候选。伪代码中 `local_f4`「未见重新赋值」由此闭合：赋值发生在被调的 `+0x5c` 内经输出指针写入，反编译未建模。

### 资源文本映射（英文回退闭合；本地化模块未验证）

- 保存入口按索引调用 AfCore 导入 `String::LoadStringW(this, id, DAT_0058a690)`（导入清单证据 `ev_ebc2ec80da2ddfdf750a29fdf7e47798e3e3ae65aacdec45754cb86cb9fd7938`）；AfCore 侧 `String::LoadStringW`（序号 1548，`0x68ab56e0`，`ev_8787c54ae4cb15d4608638225322df71ba87da0e03c84651c1d105dac6410b90`）就是 Win32 `::LoadStringW(传入模块句柄, id, …)`（带缓冲增长重试），无语言回退逻辑。
- `DAT_0058a690` 初值为零（`ev_a172e3e8295ec19342c12cee33b590fe2ca5837fd8cebe7e194d7d068141c3bb`），全 .text 唯一写入者 `0x455c10`（`ev_f351653da2c39b81d3e2f5173c16f1a5d87f219a79d46cb4267487c8778c03d0`）：`DAT_0058a690 = ESRILocale::LoadLocalizedRes(this+0x44)`，空句柄时回退为 `this+0x44`（AfApp 的模块句柄）——与既有本地化节一致：英文（`0x409`）环境直接用 ArcMap.exe 自身资源表。
- pefile 实读 ArcMap.exe 英文字符串表：ID `0x14d/0x173/0x186/0xe804/0x193` 分别为 `8.3/9.0/9.2/10.0/10.1`，而 **ID `0x11a`（282）为 `An unexpected error occured while printing the document.`**；全字符串表中不存在任何 `9.3` 形式文本；两个 cab（Setup1/Setup2）均无 `ResArcMap.dll`。即：英文回退环境下按索引 3（esriArcGISVersion93）保存会写出该打印错误文本——这是静态证据支持的 Esri 资源表异常候选；本地化语言包模块中该 ID 的实际文本未验证。读侧版本识别若遇到该文本应按未知处理，不得映射为 9.3。

### 未解决事项

- SaveAs 版本选择 UI 到 `IDocumentVersion::put_DocumentVersion`（`0x42b120`）的间接调用路径未追踪（虚调用不在静态覆盖内）。
- 打开旧版本文档后 `AfDoc+0x14c` 是否被改写、再次保存的实际版本取值未验证（静态候选：保持初值 5）。
- 索引 3 的 `0x11a` 文本在本地化安装（含 ResArcMap.dll 语言包）中的实际值未验证；英文回退文本为打印错误文本（资源异常候选）。

### 10.1 Version 保存片段运行验证

复核 x86 10.1.0.3035 的 ArcMap.exe、AfCore.dll 和 SystemCore.dll，SHA-256 与本页 [原生运行库基线](#101-arcmap-version-头部读取与写入2026-11-13)一致。以 `pefile` 取原始机器码与只读数据，`objdump` 校核跳转和调用边界，以 32 位 ELF 按 PE 虚拟地址映射片段，在 `qemu-i386` 执行。

- 对受控 AfDoc 对象调用 put（`0x42b120`），经 CMxDoc getter（`0x47f580`）调用原虚表 `0x545e40` 的 getter（`0x42b140`）。返回值作为保存片段的索引入参。
- 执行 ArcMap.exe `0x467508..0x467802`，保留资源 ID 选择以及调用原生 AfCore `String::Write`（`0x68ab4680`）、`AfStreamGetSaveVersion`（`0x68a847f0`，原表 `0x54bfb4`）和 `AfStreamWrite`（`0x68a84850`）。资源加载替身从 ArcMap.exe 的 `RT_STRING` 语言 `0x0409` 按实际请求 ID 提供文本；BSTR 分配和 IStream 写入、定位由测试提供。
- 跳至 ArcMap.exe `0x46bfe4..0x46c07e` 执行回填。为受控 ObjectStream 读、写表计数字段设置不同值，由原生 SystemCore 虚表 `+0x5c` 实现（`0x7ffd05d0`）取数。索引 0 无定位调用或计数；索引 1～6 各有两次定位，最终计数均为写表预置值 `0x12340000 + 索引`。

| 保存入参 | 资源 ID | 文本 | short | 字节数 | Rust 候选保存索引 |
| --- | --- | --- | --- | --- | --- |
| 0 | `0x014d` | `8.3` | 10 | 14 | 0 |
| 1 | `0x0173` | `9.0` | 13 | 18 | 1 |
| 2 | `0x0186` | `9.2` | 14 | 18 | 2 |
| 3 | `0x011a` | `An unexpected error occured while printing the document.` | 16 | 124 | 无 |
| 4 | `0xe804` | `10.0` | 18 | 20 | 4 |
| 5 | `0x0193` | `10.1` | 19 | 20 | 5 |
| 6（越界对照） | `0x0193` | `10.1` | 19 | 20 | 5 |

七组字节均可由 Rust 的 `read_arcmap_header_10_1` 完整读取，与 `write_arcmap_header_10_1` 逐字节一致。脚本、探针与输出位于忽略目录 `temp/mxd-version-native/`；`result.bin` 含每组索引、资源 ID、测试计数、长度及原生输出，SHA-256 为 `d207ac8f8b6aa4bcc10577f7f51e89605a8993f5d77e7eb5103ec4dcbc7c1352`。

本次执行覆盖属性存取、头部保存和条件回填片段。ArcMap 的实际语言模块选择、完整 OLE 保存和打开、旧文档重存及 ArcMap/QGIS 人工验证仍开放。读取分类见下一节。

### 10.1 Version 读取分类运行验证

使用 `pefile` 提取并按 PE 原地址映射 x86 10.1.0.3035 指令，以 `objdump` 复核调用边界，在 `qemu-i386` 执行。ArcMap.exe 和 AfCore.dll 的摘要同上，PageLayout.dll 的 SHA-256 为 `ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f`。

- ArcMap 执行完整分类函数 `0x47a3f0`、两个内部流访问函数 `0x4052b0` 和 `0x406780`，以及 Build Number 分词和取整调用所在函数 `0x47a600`。测试提供 IStorage/IStream、对象工厂及属性读取回调，以及 OLE/CRT 字符串和数字操作所需的替身。原生代码实际请求 `Mx Document` 和 `Mx Document Version Info`；后者经一次 4 字节读取后才调用 ObjectStream 的对象读取虚槽，再访问 `Build Number` 属性。
- PageLayout 执行 `0x7b70aa96..0x7b70ab11` 的流打开、连接、文本和 short 读取及分类。在片段入口按原函数设置默认输出 5、short 初值 0；流和对象壳由测试提供。AfCore 的 `String::Read`（`0x68ab46f0`）和 `AfStreamRead`（`0x68a84830`）均运行原生指令。测试核对了文本内容和流光标。

| 输入 | ArcMap 分类 | PageLayout 分类 |
| --- | --- | --- |
| short 为 `-1、10、13、14、16、17`（ArcMap 的 `Mx Document` 打开失败） | 3 | 3 |
| short 为 `18、19`（ArcMap 的 `Mx Document` 打开失败） | 5 | 5 |
| `Mx Document` 打开成功，Build Number 为 `9.4.0.2036` | 3，short 10 和 19 相同 | — |
| `Mx Document` 打开成功，Build Number 为 `9.4.0.2037`、`10.1.0.3035`、`9.5.0.2036` 或 `10.0.0.2036` | 5，short 10 和 19 相同 | — |
| `Mx Document` 打开成功，属性读取返回错误 | 5，short 10 和 19 相同 | — |
| `Version` 打开失败 | — | 5 |
| `Version` 已读到完整文本，short 读取失败且输出缓冲保持初值 | — | 3 |

两组 short 对照分别写入 `10.1` 和 `8.3`，PageLayout 各项结果一致。ArcMap 在测试中收到空存储参数时直接返回 5。Build Number 三个独立上界对应主版本 ≤ 9、次版本 ≤ 4、构建号 < 2037，在这些路径上不会再次比较 short。整个 `Mx Document Version Info` 缺失的测试没有获得分类输出；其边界不同于成功取得属性集后查询属性失败。

Rust `read_layout_10_1` 的 16 组完整前缀分类与原生 short 分支一致，缺 short 则返回错误。该 Rust 入口只接收 `/Version` 字节，未进行 ArcMap 的独立构建号检查。复现探针和交叉检查位于忽略目录 `temp/mxd-version-classify/`，二进制结果 SHA-256 为 `321d1710d2b30c49cb1fd85b9b8b0f9f634e86285ad05332ade4ef568c70d3ac`。本次未在 ArcMap/QGIS 中人工打开工程，未验证打开旧文档后保存版本属性的变化。

### 10.1 版本文本与读取分支

使用现有 Ghidra 导出和 objdump 复核 ArcMap.exe、SystemCore.dll 10.1.0.3035。
ArcMap.exe 的 SHA-256 为 `1fb79eee6b442bd61c44dd3d0864ddfff06b1df882ddc59fb87380bb3ec5af97`，
SystemCore.dll 为 `f63cf9494acc155df7fa6ffcfc388f867b76ed005eac074f67161b3f7de3ad1a`。

- ArcMap 读取入口 `0x4764d0` 在 `0x476a62` 调 IObjectStream2 虚表 `+0x4c` 传入读到的文本。
  SystemCore 虚表 `0x800710dc` 的该槽为 `0x7ffd0530`，只赋值给接口指针 `+0x40` 的
  String 后返回成功。配对槽 `+0x50`（`0x7ffd0500`）从同一成员生成 BSTR。
- ArcMap 读取器用 short 决定上限检查和对象计数字段，随后把存储和 short 交给
  `0x47a3f0`。该分类器依据独立的 Build Number 或 short 返回 3/5。
  PageLayout `0x7b70a8e0` 同样读取文本后按 short 分类。这些局部判定不比较版本文本。
  对象流仍保留字符串，后续对象的间接使用路径未穷尽。
- 本机 `DesktopChinese_CN.msi` 提取的 `resArcMap.dll` 的 PE 固定版本为 10.8.0.12790。
  用 pefile 比较同版本 English（`0x0409`）与简中（`0x0804`）的 RT_STRING，
  六个共用 ID 里五个数字文本相同，`0x11a` 在简中对应“打印文档时发生异常错误。”。
  [完整的 10.8 资源对照](mxd-10.8-version-write-boundary.md#简体中文资源对照)。
  10.1 非英语资源和 ArcMap 内实际另存行为仍待验证。
- Rust 头部解析保留非 ASCII 文本、short、对象计数和剩余字节。对未知文本不生成候选保存索引。
  回归用例采用 10.8 简中资源字符串加合成的 10.1 布局，验证读取边界与候选逻辑。
- `AfDoc+0x150` 之后与保存无直接关系的字段、`IStateVersion`（`+0x128`）语义未展开。
- 10.8 侧结论（枚举 6..11、Current=0xB）仅绑定从 10.8 安装包提取的 esriSystem.olb（10.8.0.12790），未复核 10.8 ArcMap.exe/PageLayout 代码；类型库解析经 wine，未在 Windows 原生复核。
- 全部结论为静态观察，未运行 ArcMap 10.1/10.8，未做人工目视验收。

### 资源 0x11a 的两处调用

在同摘要 ArcMap.exe 10.1.0.3035 的 .text 中复核
`push 0x11a` 的两处命中。保存分支在
`0x467576–0x467590` 检查索引 3，传入全局资源句柄
`0x58a690`，经 IAT `0x541124` 调 AfCore
String::LoadStringW。另一处在 `0x4937af–0x4937c2`
检查此前接口调用返回的负 HRESULT。该分支加载同一资源号，
在 `0x4937de` 将字符串和 `0x30` 传给 MFC 导入跳板
`0x52a202`，与英文资源中的错误提示用途一致。

本机已提取的简体中文 resArcMap.dll 属于 10.8.0.12790，
仍缺 10.1 非英语资源的同版本证据。现有解析器保留未知版本文本，
此处的静态复核不扩大版本识别范围。ArcMap 的真实另存输出仍待验证。

#### 法语 SP1 补丁载荷复核

从 [Esri 的法语 10.1 SP1 发布页](https://support.esri.com/en-us/patches-updates/2016/arcgis-10-1-service-pack-1-for-desktop-engine-server-fr-1948)
取得 `ArcGISDesktop101SP1-French.exe`。文件共 527090560 字节，
MD5 `9dbd7322970091a870350a3c6c72a653` 与下载响应的
Content-MD5 相符，SHA-256 为
`2393e1ab879c48293ce10dfaf06d156cfddd79fc7261b6f61799aaa85b035b99`。
用 7-Zip 离线提取主补丁 `ArcGISDesktop101sp1.msp` 和
`Supplement/Desktop101sp1-French.msp`。在两个补丁的
MSI 字符串表及 `PCW_CAB_*` 成员名中搜索
`resArcMap`，均无匹配。该发布物更新既有安装，尚未从其载荷取得
可核对 `0x11a` 的资源 DLL。目标版本 10.1.0.3035 仍需
原始非英语 Desktop 介质的语言补充包。

#### 核对原始语言包的产品标识

Esri 2012 年部署白皮书第 32–33 页将 Desktop 10.1 的语言包
列为独立 MSI。法语 Desktop 产品代码为
`{311DA2E4-3B6A-464F-8987-C4AAE6B9386D}`，简体中文为
`{0EF95F56-858C-4E1B-A402-09721A944E24}`。这两个标识可用于
筛选原始安装包，再按资源 DLL 的版本和语言复核。
[Esri ArcGIS 10.1 Enterprise Deployment](https://downloads.esri.com/support/whitepapers/other_/1896J9736_ArcGIS_Enterprise_Deployment.pdf#page=38)

Esri 的 SP1 QIP 文件清单中未找到 `resArcMap.dll`。
2012 年本地化帮助补丁公开列出的五个文件为帮助入口模块，
也未列出该资源 DLL。现有法语 SP1 包之外，这两条公开补丁路线
尚未提供可复核的 `0x11a` 本地化字节，仍需原始 Desktop
语言包或同版本安装中的资源 DLL。
[SP1 QIP 文件清单](https://content.esri.com/support/downloads/other_/arcgis-101sp1qip-filelistswithlps.pdf)
[本地化帮助补丁文件清单](https://support.esri.com/en-us/patches-updates/2016/arcgis-10-1-for-desktop-loading-localized-help-from-app-1900)

#### 英文索引 3 的布局读取回归

重新核对同摘要 ArcMap.exe 10.1.0.3035 的 short 表
`0x54bfb4`，索引 3 为 16。同版 PageLayout.dll 的保存表
`0x7b71c840` 对该索引写 v10，文件 SHA-256 为
`ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f`。
用英文 `0x11a` 资源文本、short 16 和对象计数构造 /Version，
与合成的 PageLayout v10 一起送入公开解析入口。回归检查文本
原样保留、候选保存索引缺省、布局和零打印设置标记完整消费。
实际英文另存文档、非英语资源和 ArcMap/QGIS 人工检查仍待验证。
