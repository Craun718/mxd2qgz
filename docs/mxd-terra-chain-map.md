# Map 后缀至坐标变换首条对象（10.1 静态取证）

2026-11-17。接续 [Map 边框后字段](mxd-terra-depth-maptail.md)，不修改 TODO。此处是静态分析与辅助样本对位，非 ArcMap 运行证据。

## 身份与新增核对

重新计算 `temp/arcgis101-bin/mapdll/Map.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A` SHA-256：`1c0675cc3a99692686a2e9dd8aaa92a68a94b48e9419d8477e33bb57634b1bb8`。本轮 pefile 读取 machine `0x14c`、FileVersion/ProductVersion `10.1.0.3035`、InternalName `Map`、OriginalFilename `Map.DLL`；文件声明和摘要不构成签名认证。

利用前轮隔离 pyghidra/Ghidra 反编译的 Load `0x793ff4d0`、Save `0x79401850` 作为起点，本轮直接对该 DLL 新反汇编 Load `0x79400188..0x794002c3`，并重新从 PE 读取 `0x79487e40` 的 IID 字节；另与前轮 Load 反汇编中的 `0x79400416..0x79400492`、Save 伪代码对位。没有连接或切换共享 Ghidra 桥接工具 会话，未启动目标软件。

## 顺序与边界

当前读取器支持 Map 版本 23..=51，均进入下列版本分支；成员偏移以持久化子接口 this 为基址：

| 顺序 | Load 指令及版本条件 | 流内容 |
| --- | --- | --- |
| 1–2 | `0x79400188..0x794001cf`，版本 >7 | `+0x1a4`、`+0x1a8`，各 4 字节，Save 对应顺序写出 |
| 3 | `0x794001d5..0x7940021a`，版本 >8 | 2 字节临时值，随后传给接口调用 |
| 4 | `0x7940022e..0x7940026a`，版本 >9 | 8 字节 double 临时值，随后传给接口调用 |
| 5 | `0x7940027a..0x794002bd`，版本 >=14 | 4 字节计数；正数进入循环 |
| 6 | `0x79400416..0x7940044d`，版本 >=14 的循环每项 | 先读 4 字节临时值，再用 `LoadObject` 请求 IID `{9273BB60-C611-11D2-BD08-0000F875BCCE}`；此前类型库对位为 `IGeoTransformation` |

Save 侧也依次写出两成员、short、double、集合计数以及每条的 4 字节前导和对象。此处不将临时值或成员命名为业务属性，亦不模拟接口调用。此前书签后另一个计数对应独立表，不能与这里的坐标变换计数混同。负数在原生代码中不进入循环，但其语义未确定；本读取器拒绝负数及超过资源限额的计数并停在计数起点。

参考样本从根和引用表连续到 `/Maps:0x25044`：两成员为零，short 为 `0x0020`，double 原始位为零；`0x25056` 的计数为 2，首条 4 字节前导位于 `0x2505a`，首个非空对象从 `0x2505e` 开始。样本只辅助验证这一条路径，不能推论其他文件的值或对象体边界。以下续查推进了本节原先停在对象头的实现。

## 可闭合范围与验证

可独立勾选的研究范围：**确认 10.1 Map 边框后两 int32、short、double 与坐标变换计数及版本 >=14 的首条前导/对象请求的原生顺序**。实现成果可单独记录为：对支持版本保留这些原始值、验证计数并推进到首个坐标变换对象前。若 TODO 条目还包括非空变换体、独立表体、业务含义或整个 Map 尾部，则该条不能整体勾选。

构造测试覆盖每个字段截断、原始位、零与非零计数、负数和超限计数；参考样本覆盖根到首个非空对象前的连续解析。这些均不能替代 ArcMap 10.1 运行取证或 QGIS 打开后的目视验收；本轮均未进行。

本轮 `cargo fmt --check`、`cargo test --offline`、相关 Map 测试及 `git diff --check` 通过；完整测试中依赖本地介质等被忽略的测试未额外执行。按 README 用法运行 `cargo run --offline -- parse 'samples/测试底图.mxd'`，报告从 `0x2505e` 保留 1295 字节。

## 续查：NADCONTransformation 与两条循环记录

重新计算介质提取的 `Geometry.dll.F84366F9_C0B7_4267_A16E_D48D9E6DD261` SHA-256 为 `c57d154f207ee249adc69136574cf274771370ff93a15eb0be5682ce828f0d47`；本轮读取 PE machine `0x14c`、ImageBase `0x717e0000`、FileVersion/ProductVersion `10.1.0.3035`、InternalName `Geometry`、OriginalFilename `Geometry.DLL`，与已有 10.1 基线一致。这是字节身份及版本资源声明，不是签名或运行证明。

按约定使用 Ghidra 桥接工具 6.9.0 独立 CLI、JDK 25 和仓库内专用 TMPDIR；run `e2071b90-88eb-41b9-b98b-1b1648f82099` 的 Ghidra 12.2 Unix socket 绑定报 `Operation not permitted`，未产生可用反编译证据。随后复制现有 Geometry 工程到 `temp/terra-chain-map-native/`，以独立用户、配置、缓存和 Java 临时目录运行 pyghidra/Ghidra 12.2/JDK 25，定点读取虚表与反编译，再对原 DLL 新反汇编。未使用或切换共享 Ghidra 桥接工具 会话；临时产物可能含本机路径，分享前需脱敏。

- 从 DLL `.rdata:0x71a1e330` 直接读取 CLSID `{D661941C-DA8A-11D3-9F60-00C04F6BDD7F}`；注册构造 `0x71a09a70` 将该地址与 `NADCONTransformation` 及其类工厂并列。`0x719c4480` 将同一 CLSID 写至调用者，位于 NADCON 的持久化虚表 `0x71a2894c` 的 GetClassID 槽，进一步绑定类与持久化实现。
- 该虚表 Load 槽 `0x719c5d40`：`0x719c5df1` 读取 2 字节版本，`0x719c5e0c` 对 2 做有符号比较，大于 2 则失败；`0x719c5e4a` 读 4 字节长度，`0x719c5e61..0x719c5e99` 按该长度读原始字节、补 NUL 后调用 `pe_geogtran_from_string`。Save `0x719c5ef0` 选择保存版本，调用 `pe_geogtran_to_string` 或 `_ext`，依次写 short、4 字节长度和不含 C 终止符的字节。此处没有实现 pe.dll 文本语义或坐标计算，也未将文本视作有效变换的证明。
- 读取器保留文本原始字节，版本只接受无符号 0..=2，较原生有符号比较更严格；长度同时受调用者限额及原生 3072 字节局部缓冲区约束，最多 3071，原生是否自行检查长度未获证据。短读、未知版本、超限或未知新对象回退到对象头且不登记键。循环逐项保留前导，支持空引用、已知 NADCON 新对象和相同类标识的已见键回引；其余类停在对象头。引用表只保存键而非类身份，无法独立核对回引所指对象类型，属于既有模型限制。
- 参考样本第一项头 `0x2505e`、键 2179，体 `0x25072` 版本 1、长度 447，结束于 `0x25237`；第二项前导 `0x25237` 值 1，`0x2523b` 起为相同 CLSID/键的回引，结束 `0x2524f`。引用表从 Map 根连续构建，故第二项按已见键解释；之后 798 字节保留。上述是样本辅助对位，不能推广为所有变换类或所有文档均具相同布局。

可独立勾选：**10.1 NADCONTransformation 的 CLSID、持久化槽及版本/长度/文本字节布局的静态对位**；**Map 版本 23..=51 的坐标变换循环在空引用、NADCON 新对象及该类已见键回引范围内逐项消费**。不能据此勾选所有坐标变换类型、变换语义、独立表体、循环后续字段或完整 Map 尾部。空集合只推进到计数之后，不宣称后缀已结束。

本轮构造测试覆盖版本和长度边界、所有对象体短读、循环空引用/新对象/回引，以及未知类或截断时游标和键表回退；参考样本从根读取两项。`cargo fmt --check`、定向测试及完整 `cargo test --offline` 通过（默认忽略项未运行）；README 的 parse 命令报告未知尾部从 `0x2524f` 起 798 字节。仍未在 ArcMap 10.1 运行或在 QGIS 中目视验收。

## Map 变换条目的存盘方向

对上文同一 SHA-256 的 Map.dll 10.1.0.3035 x86 补做原始指令核对。`0x79417a67` 使用 `0x79487e50` 的 GeoTransformationOperationSet CLSID 创建操作集，并在 `0x79417a90` 请求 `0x79488608` 的 IID `{0049530E-E3EC-11D3-9F62-00C04F6BDD7F}`。该接口在同介质 esriGeometry.olb 的 TypeInfo 37 为 `IGeoTransformationOperationSet`。类型库 SHA-256 为 `d45fb2105c869cda034fa80101cf2d0b932e08ea6f31eca8d4322fe7f7cd3e8e`。

TypeInfo 37 的 `Set`（`+0x0c`）与 `Next`（`+0x20`）分别以方向为第一个输入和输出参数，参数类型为 TypeInfo 36 的 `esriTransformDirection`。类型库常量值为 `esriTransformForward=0`、`esriTransformReverse=1`。Map Save `0x794020e0..0x79402145` 将 `Next` 返回的方向原样写成 LONG，随后写对应变换对象。Load v14 起在 `0x79400416..0x79400492` 读取 LONG 并传给 `Set`。v12/v13 在 `0x79400500` 起直接读取对象，调用 `Set` 时传 `0`，磁盘上无方向字段。

Rust 保留每条存盘原值并提供方向枚举，CLI 显示方向计数。参考样本从根顺序读取两个 NADCON 条目，第一项 `0x2505a` 为正向，第二项 `0x25237` 为反向，后者回引同一变换对象。构造测试覆盖未知方向位和 v12/v13 字段缺省。ArcMap/QGIS 人工核验未做。

### Map 坐标变换回引的登记类

Map.dll 10.1.0.3035 的 `0x79400416–0x7940044d` 循环请求
IGeoTransformation。Rust 对该接口的回引使用首次登记的类校验，
并保留流内回引头。构造回归覆盖未知头回引已登记 NADCON 的成功
路径，以及以 NADCON 头回引根 Map 时停在对象头。真实错配头和
目标软件人工验收仍待验证。
