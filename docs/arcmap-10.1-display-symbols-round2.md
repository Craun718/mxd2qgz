# ArcMap 10.1 DisplayCore.dll 符号族第二轮：11 类符号 + Template/LineDecoration
# 族闭合与 TextSymbol 虚表归属复核

记录日期：2026-11-15。对应上一轮记录（docs/arcmap-10.1-display-tails.md）的
「未解决事项」：同族未闭合符号 10 类、ITemplate `{7914E5F4}` /
ILineDecoration `{533D88F0}` 未定名与 Template `{41093A71}` /
LineDecoration `{533D88F5}` 对象体未闭合；以及
docs/arcmap-10.1-element-bodies.md「未解决事项 1」（TextSymbol
IPersistStream 虚表归属）。

本轮闭合：MultiLayerLineSymbol/MultiLayerMarkerSymbol/MultiLayerFillSymbol/
CharacterMarkerSymbol/PictureMarkerSymbol/PictureLineSymbol/ArrowMarkerSymbol/
LineFillSymbol/MarkerFillSymbol/GradientFillSymbol/DotDensityFillSymbol 共
**11 个符号 coclass**（上一轮「11 类」口径含 SimpleTextPath 之外的全部同族
成员）与 **Template/LineDecoration/SimpleLineDecorationElement 三个装饰
coclass**；接口名经 esriDisplay 类型库 dump 定名复核；MarkerLine/
CartographicLine/HashLine 三类的 ITemplate/ILineDecoration 槽停止点改为按
类分派（类匹配 → 解析体，未知实现类维持停止）；TextSymbol 真虚表定位闭合，
**既有结论 Load 实体 `0x6ebd0a60` 获虚表槽位级互证**（element_body.rs 的
读取器无需改动——虚表归属是证据修正而非代码变更）。

## 方法与文件身份

- 本机 pyghidra（Ghidra + JDK 25，temp/agent-display2/ 内脚本 d2_step1..5
  与 *.c/*.asm 反编译产物），复用前轮 DisplayCore.dll 工程缓存副本（把主
  检出的 temp/agent-display-tails/r7flt/dc 复制到本机临时目录打开，独立
  锁，活工程路径不入库）；目标件与前轮同一提取：DisplayCore.dll 10.1.0.3035
  （SHA-256 `9b3e61f9…a926e4d2`）。- 接口定名：esriDisplay 类型库 dump（dump2_esriDisplay.olb…big.tlb.txt），
  逐 IID 比对；esri.clsid 全表复核 coclass 归属（**Template
  `{41093A71-CCE1-11D0-BFAA-0080C7E24280}`、LineDecoration
  `{533D88F5-0A1A-11D2-B27F-0000F878229E}`、SimpleLineDecorationElement
  `{533D88F3-…}` 均在 DisplayCore.dll**，无需另提取 DLL）。
- 定位链（对每类独立执行，证据强度：**确定**，全类一致）：RTTI 类型描述符
  名串（`.?AV<类名>@@`）→ TD 基址 → 指向 TD 的双字 → COL（判据 `[C]==0`
  且 `[C+0xc]==TD`，放宽判据沿上一轮）→ 指向 COL 的双字 → IPersistStream
  子虚表 → 槽 +0x0c GetClassID（一级 thunk 跟随）反编译 → **CLSID 立即数
  互证**（两个 8 字节/四个 4 字节立即数模式任二命中；esri.clsid 声明三方
  互证）→ 槽 +0x14/+0x18 = Load/Save（+0x10 IsDirty、+0x1c GetSizeMax 形
  状旁证）。本轮 15 类全部经该链唯一确认。
- Save 版本常量：直接常量逐字节读核（Template `DAT_6ec0b280`=1、PicLine
  `0b2a8`=1、LineFill `0b2e8`=1、MarkerFill `0b2e4`=1、GradientFill
  `0b2f8`=1、DotDensity `0b2fc`=1、ArrowMarker `0b314`=2、LineDecoration
  `0b2ec`=1、SimpleLineDecorationElement `0b290`=1）；`AfStreamGetSaveVersion(
  docVer, N, table)` 版本表按短整表逐项读核（MultiLayerLine `DAT_6ec0b2c4`
  docVer 0..4 → 1,1,1,1,2；MultiLayerMarker `0b2b8` → 2,2,2,2,3；
  MultiLayerFill `0b2d0` → 1,1,1,1,2；PictureMarker `0b29c` → 4,4,4,5,8,9；
  CharacterMarker `0b270` → …,4）。**表索引语义在 AfCore（未提取），表内
  各项为直接读数；10.1 写侧取值按 Load 侧上限与表尾项推断为候选**。读取器
  仅实现 Load 侧，不受此影响。
- 样本对位：**本轮全部 15 类在仓库参考样本 `samples/测试底图.mxd` 中 0 实
  例（无字节佐证）**；读取器仅以合成输入验证，不得声称样本验证。先例见
  docs/arcmap-10.1-dataset-name.md 与上一轮。

## 一、TextSymbol IPersistStream 虚表归属复核（确定；闭合上一轮开放项）

上一轮经「GetClassID 的 .rdata 数据引用 = 虚表 GetClassID 槽」定位到
`0x6ec16334`，其 Load 槽值 `0x6ec22e60` 实为下一 COL 地址（5 槽形状误读）。
本轮以放宽 COL 判据反查：TextSymbol TD（`0x6ec3e5e0`）名串
`.?AVTextSymbol@@` 名 `0x6ec3e5e8`；指向 TD 的双字共 24 处满足
`[C]==0 且 [C+0xc]==TD`（COL `0x6ec22cbc`…`0x6ec22e60`、`0x6ec23168`），
逐 COL 反查虚表候选 23 处；其中 **`0x6ec166e8`**（COL `0x6ec22e60`）的
GetClassID 槽 `0x6ebe5bf0`（thunk）→ 实体 `0x6ebd08e0` **写出 TextSymbol
CLSID `{B65A3E74-2993-11D1-9A43-0080C7EC5C96}` 立即数**
（`0x965cecc7`/`0x965cecc78000439a`），Load 槽 `0x6ebe5bd0`（thunk）→
**`0x6ebd0a60`**（thunk 体 ≤0x10 字节单转发，实体即上一轮由字段序-样本
互证确认的实现），Save 槽 `0x6ebe5db0` → `0x6ebd0330`。三方（COL 判据、
GetClassID 立即数、Load 实体与样本对位）互证闭环。

- **结论**：TextSymbol 真 IPersistStream 子虚表为 `0x6ec166e8`；上一轮的
  `0x6ec16334` 区域为同区七槽主虚表族/两槽空桩族的成员（其 GetClassID 槽
  读常量 `0x6ec167a8` 的实现 `0x6ebc9540` 面向外部查询，不承担持久化），
  其「Load 槽」实为相邻 COL 指针——5 槽形状误读按本轮判据排除。
- **element_body.rs 的 TextSymbol 读取器（Load 实体 `0x6ebd0a60`）无需改
  动**：本轮为证据形态补全（虚表槽位级互证），非代码变更。
- **版本门尾段（字段 15/16）反编译证据成型**（`0x6ebd0a60` 重反编译 +
  常量核对；样本不可达无字节佐证，证据强度：**确定（反编译）/无样本**）：
  - 版本 >1：short（2 字节，→ this−0x4e4）；
  - 版本 ≥3：16 字节原样 GUID，与零 GUID（常量 `DAT_6ec0b0cc`）比较，
    默认路径取内置 `{D7099B91-E298-499E-9757-72BB39E55CF3}`（常量
    `DAT_6ec15a94`，逐字节核对一致）；
  - 版本 ≥4：short（2 字节，→ this−0x384）。
  IFontDisp 槽（请求 IID `{BEF6E002-A874-101A-8BBA-00AA00300CAB}`，常量
  `DAT_6ec0b07c`）位于 ISymbol #2 之后、版本门尾段之前，与本轮反编译一致。

## 二、装饰三件：Template / LineDecoration / SimpleLineDecorationElement
（证据强度：确定；样本 0 实例）

| 类 | CLSID | 虚表 | GetClassID | Load | Save | Save 版本 |
| --- | --- | --- | --- | --- | --- | --- |
| Template | `{41093A71-CCE1-11D0-BFAA-0080C7E24280}` | `0x6ec1114c` | `0x6eb87aa0` | `0x6eb87ad0` | `0x6eb87bb0` | 恒 1（`DAT_6ec0b280`） |
| LineDecoration | `{533D88F5-0A1A-11D2-B27F-0000F878229E}` | `0x6ec0e4e4` | `0x6eb5c0a0` | `0x6eb5c640` | `0x6eb5c740` | 恒 1（`DAT_6ec0b2ec`） |
| SimpleLineDecorationElement | `{533D88F3-0A1A-11D2-B27F-0000F878229E}` | `0x6ec10d54` | `0x6eb840e0` | `0x6eb84120` | `0x6eb84270` | 恒 1（`DAT_6ec0b290`） |

- **Template**：short 版本（`1 < ver` 拒绝 `0x80004005`）→ double（→
  this−0x94，Interval）→ int32 count → count × 16 字节（每标记 2 个
  double：实段长度 mark、空段长度 Gap；Save 槽 this−0x88 数组，逐项 16 字节对称写）。
  Save 侧 `if (param_3 != 0)` 写链与上一轮同型（写 `this−0x9c` 链一字节，
  不影响流内字节，目标未解析）。
- **LineDecoration**：short 版本（`1 < ver` 拒绝）→ int32 count →
  count × LoadObject（请求 IID `DAT_6ec0e50c` =
  **ILineDecorationElement `{533D88F2-0A1A-11D2-B27F-0000F878229E}`**，经
  类型库定名 → 集合 this−0x1c；元素接口 +0xc Add/+0x14 Clear/+0x1c 取/
  +0x20 Count 与 Save 对称）。实现类族中仅 SimpleLineDecorationElement
  体本轮闭合；其余 ILineDecorationElement 实现类 = 停止点。
- **SimpleLineDecorationElement**：short 版本（`1 < ver` 拒绝）→ byte ×3
  （→ this−0x18/−0x17/−0x16，语义未定）→ short（→ this−0x14，语义未定）→
  LoadObject（请求 IID `DAT_6ec0ca2c` = ISymbol `{F3435802-…}` → Save 槽
  this−0x24；标记符号候选）→ int32 count → count × double（→ this−0x40
  集合 +0xc Add/+0x14 Clear/+0x20 Count/+0x24 取，位置候选）。
- **槽接线**：MarkerLine/CartographicLine/HashLine 三类的
  ITemplate/ILineDecoration 槽由「未闭合停止」改为 `read_decoration_slot_
  10_1` 按类分派：空标记与回引照旧消费；新对象类标识为 Template/
  LineDecoration 时解析其体（Template 体无嵌套；LineDecoration → 元素 →
  符号槽逐层下钻，嵌套深度限额同符号槽）；其余新实现类维持停止（游标回
  退槽位起点、键不保留）。

## 三、11 个符号 coclass 字段序（证据强度：确定；样本 0 实例）

「helper」= `FUN_6eb406f0`（Simple 族共享）或 `FUN_6eb68fc0`（层/标记数
组重建），反编译确认无 AfStreamRead、无流内字节。槽归属多数被 Ghidra 遮
蔽（`FUN_6eb32c80`），以 Save 侧 `SaveObject(槽)` 序对称印证；count 为流
内 int32，读取器以 max_bytes 设循环上限（读取器自身限额，非原生限制）。

### 1. MultiLayerLineSymbol `{7914E5FA-C892-11D0-8BB6-080009EE4E41}`

虚表 `0x6ec0f410`；Load `0x6eb68280`；Save `0x6eb68610`；GetClassID
`0x6eb67350`。

| # | 字段 | 原语 | 内存偏移/去向 | 版本门 | 证据 |
| - | ---- | ---- | ------------ | ------ | ---- |
| ① | 版本 short | 2 字节，`2 < ver` 拒绝 | — | — | Load `0x6eb68280` |
| ②③ | int32 ×2 | 4×2 字节 | this−0xc4 / −0xbc | — | 同上 |
| ④ | int32 count | 4 字节 | — | — | 同上 |
| ⑤ | count × LoadObject（ILineSymbol `{E6BDAA7D-…}`，`DAT_6ec0d334`） | 20 字节头 + 体 | Save 槽 this−0x74 数组 | — | 同上（Save 倒序写出） |
| ⑥⑦ | count × int32 ×2 组 | 4 字节 ×2 组 | Save 槽 this−0x60 / −0x4c 数组 | — | 同上 |
| ⑧ | count × String | AfCore String::Read | Save 向量 this−0x38 | ≥2；版本 <2 无流内串（内存补空串） | 同上 |

### 2. MultiLayerMarkerSymbol `{7914E5FF-…}`

虚表 `0x6ec0f754`；Load `0x6eb6b010`；Save `0x6eb6b3d0`；GetClassID
`0x6eb691c0`。

| # | 字段 | 原语 | 内存偏移/去向 | 版本门 | 证据 |
| - | ---- | ---- | ------------ | ------ | ---- |
| ① | 版本 short | 2 字节，`3 < ver` 拒绝 | — | — | Load `0x6eb6b010` |
| ②③ | int32 ×2 | 4×2 字节 | this−0x10c / −0x104 | — | 同上 |
| ④-⑦ | double ×4 | 8×4 字节 | this−0x5c / −0x44 / −0x54 / −0x4c | — | 同上 |
| ⑧ | LoadObject（IColor `DAT_6ec0b4f4`） | 20 头 + 体 | Save 槽 this−0x3c | — | 同上 |
| ⑨⑩ | int32 + double | 4+8 字节 | this−0x34 / −0x24 | — | 同上 |
| ⑪ | LoadObject（ISymbol `DAT_6ec0ca2c`） | 20 头 + 体 | Save 槽 this−0x30 | — | 同上 |
| ⑫ | int32 count | 4 字节 | this−0xb8 | — | 同上 |
| ⑬ | count × LoadObject（IMarkerSymbol `DAT_6ec0ca3c`） | 20 头 + 体 | Save 槽 this−0xbc 数组 | — | 同上（Save 倒序） |
| ⑭⑮ | count × int32 ×2 组 | 4×count ×2 | Save 槽 this−0xa8 / −0x94 数组 | — | 同上 |
| ⑯ | LoadObject（**IMarkerBackground `{AE41E4F0-DDE7-11D3-8216-0080C79F0371}`**，`DAT_6ec0d6d4`，类型库定名） | 20 头 + 体 | Save 槽 this−0xc | ≥2 | 同上 |
| ⑰ | count × String | String::Read | Save 向量 this−0x7c | ≥3；版本 <3 无流内串 | 同上 |

### 3. MultiLayerFillSymbol `{7914E604-…}`

虚表 `0x6ec0f0fc`；Load `0x6eb65af0`；Save `0x6eb65e60`；GetClassID
`0x6eb64d00`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`2 < ver` 拒绝 | — | — | Load `0x6eb65af0` |
| ②③ | int32 ×2 | 4×2 字节 | this−0xb4 / −0xac | — | 同上 |
| ④ | LoadObject（IColor） | 20 头 + 体 | Save 槽 this−0xc | — | 同上 |
| ⑤ | int32 count | 4 字节 | this−0x60 | — | 同上 |
| ⑥ | count × LoadObject（IFillSymbol `{E6BDAA7E-…}`，`DAT_6ec0ce8c`） | 20 头 + 体 | Save 槽 this−0x64 数组 | — | 同上（Save 倒序） |
| ⑦⑧ | count × int32 ×2 组 | — | Save 槽 this−0x50 / −0x3c 数组 | — | 同上 |
| ⑨ | count × String | String::Read | Save 向量 this−0x24 | ≥2；版本 <2 无流内串 | 同上 |

### 4. CharacterMarkerSymbol `{7914E600-…}`

虚表 `0x6ec11fa0`；Load `0x6eb9b150`；Save `0x6eb9b5b0`；GetClassID
`0x6eb9b9b0`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`4 < ver` 拒绝 | — | — | Load `0x6eb9b150` |
| ② | LoadObject（IColor） | 20 头 + 体 | this−0xc4 | — | 同上 |
| ③ | `FUN_6eb406f0` | 不读流 | bool this−0x54 | — | 同上 |
| ④ | int32 | 4 字节 | this−0xc0 | — | 同上 |
| ⑤-⑩ | double ×6 | 8×6 字节 | this−0xb4 / −0xac / −0xa4 / −0x9c / −0x94 / −0x8c | — | 同上（⑤ 装载后虚表 +0x10 回调） |
| ⑪ | LoadObject（**IFont `{BEF6E002-A874-101A-8BBA-00AA00300CAB}`**，`DAT_6ec0b07c`，OLE 标准接口） | 20 头 + 体 | Save 槽 this−0xbc | <3 | 同上（Save 在 docVer<3 分支写同槽） |
| ⑫⑬ | int32 ×2 | 4×2 字节 | this−0x124 / −0x11c | — | 同上 |
| ⑭ | short | 2 字节 | this−0x10c | >1 | 同上；**读取后内存槽被 `Symbol::GetDefaultRotateWithTransformValue` 覆盖，流内值读取即弃**（Save 写槽内默认值；反汇编 `0x6eb9b…` 与 ArrowMarker `0x6eb3edde..0x6eb3edf0` 同型核实） |
| ⑮ | String + int32 ×4 + short ×2 + int32 ×2 | String::Read + 4×4 + 2×2 + 2×4 字节 | 字体描述符（Save 由 this−0xbc 字体对象逐属性回写：名 BSTR + vt+0x1c/0x24/0x2c/0x34 四 int32 + vt+0x3c/0x44 两 short + vt+0x14 两 int32） | ≥3 | 同上 |
| ⑯ | LoadObject（IFont 同上常量） | 20 头 + 体 | Save 恒写同槽 this−0xbc 重写 | >3 | 同上 |

### 5. PictureMarkerSymbol `{7914E602-…}`

虚表 `0x6ec10738`；Load `0x6eb7a650`；Save `0x6eb7ab00`；GetClassID
`0x6eb77da0`。版本 ≤8 历史路径 `FUN_6eb7d750`（Save `FUN_6eb7d3c0`）。

**版本 ==9**：

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`9 < ver` 拒绝 | — | — | Load `0x6eb7a650` |
| ② | int32 图像类型 | 4 字节 | this−0xc | ==9；越界（非 1/2/3）拒绝 `0x80004005` | 同上 |
| ③ | int32 | 4 字节 | this−0x10 | ==9 | 同上 |
| ④ | 类型分支 | — | — | ==9 | 同上 |
| ④a | 类型 1：String + double | String::Read + 8 字节 | 路径候选 this−0x18 + this−0xac | — | 同上 |
| ④b | 类型 2：int32 N +（N≠0 时 N 字节） | AfStreamRead ×2 | 全局内存块（Save `Ordinal_23` 取尺寸对称写） | — | 同上；**反汇编核实尺寸来源**：`0x6eb7a7af` 读入 N、`0x6eb7a7b5` 判零跳过、`0x6eb7a7de` 以 N 为长度读块 |
| ④c | 类型 3：LoadObject（**IPicture `{7BF80980-BF32-101A-8BBB-00AA00300CAB}`**，`DAT_6ec0b08c`，OLE 标准接口） | 20 头 + 体 | this−0x88 | — | 同上 |
| ⑤ | LoadObject（IColor）×3 | 20 头 + 体 ×3 | Save 三连 SaveObject | — | 同上 |
| ⑥ | double ×6 | 8×6 字节 | this−0xdc / −0xc4 / −0xbc / −0xb4 / −0xd4 / −0xcc | — | 同上 |
| ⑦ | int32 ×2 | 4×2 字节 | this−0x14c / −0x144 | — | 同上 |
| ⑧⑨⑩ | byte + short + short ×3 | 1+2+2×3 字节 | this−0x48 / −0x134（读取即弃，同上 quirk）/ −0x20 / −0x1e / −0x1c | ==9 恒有 | 同上 |

**版本 ≤8（历史路径 `FUN_6eb7d750`，obj 基址 = this−0x1a4）**：版本 ≤6 时
（版本 <4 LoadObject（IPicture）→ 槽 +0x118）LoadObject（IPicture）→ 槽
+0x11c；版本 ≥7 String → 槽 +0x18c（串空 → LoadObject（IPicture）/ 串非
空 → double → +0xf8）→ LoadObject（IColor）×3（+0x120 / +0x124 / 遮蔽）→
double ×6（+0xc8 / +0xe0 / +0xe8 / +0xf0 / +0xd0 / +0xd8）→ int32 ×2
（+0x58 / +0x60）→ 版本 >1 byte（+0x15c）→ 版本 >2 short（+0x70，读取即弃
同上 quirk）→ 版本 ≥4 且 ≤8 图像类型内存修正（+0x198=3，无流内字节）→ 版
本 >4 short ×3（+0x184 / +0x186 / +0x188）→ 版本 ==6 String + byte +
double（+0x18c / 局部 / +0xf8）→ 版本 >7（v8）int32 N +（N≠0 时 N 字节，
`AfStreamRead(流, 锁定指针, N, 0)` 反编译直读）→ 尾段同上 quirk 覆盖。

### 6. PictureLineSymbol `{22C8C5A1-84FC-11D4-834D-0080C79F0371}`

虚表 `0x6ec10344`；Load `0x6eb77250`；Save `0x6eb77300`；GetClassID
`0x6eb76160`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | — | Load `0x6eb77250` |
| ② | byte | 1 字节 | this−0x30 | — | 同上 |
| ③④ | double ×2 | 8×2 字节 | this−0x2c / −0x24 | — | 同上 |
| ⑤ | LoadObject（**IPictureFillSymbol `{D842B081-330C-11D2-9168-0000F87808EE}`**，`DAT_6ec0ffa4`，类型库定名） | 20 头 + 体 | Save 槽 this−0x14 | — | 同上；已支持 PictureFillSymbol 体，未知实现停止 |

### 7. ArrowMarkerSymbol `{88539431-E06E-11D1-B277-0000F878229E}`

虚表 `0x6ec0c9dc`；Load `0x6eb3ec40`；Save `0x6eb3ee10`；GetClassID
`0x6eb3ef60`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`2 < ver` 拒绝 | — | — | Load `0x6eb3ec40` |
| ② | LoadObject（IColor） | 20 头 + 体 | this−0x40 | — | 同上 |
| ③ | `FUN_6eb406f0` | 不读流 | bool this−8 | — | 同上 |
| ④-⑥ | double ×3 | 8×3 字节 | this−0x8c / −0x7c / −0x6c（装载后 ×0.5 存 −0x84 / −0x74） | — | 同上 |
| ⑦⑧⑨ | int32 ×3 | 4×3 字节 | this−0x64 / −0xdc / −0xd4 | — | 同上 |
| ⑩⑪ | double ×2 | 8×2 字节 | this−0x2c / −0x24 | — | 同上 |
| ⑫ | short | 2 字节 | this−0xc4 | ≥2；**读取后内存槽被 `Symbol::GetDefaultRotateWithTransformValue` 覆盖（反汇编 `0x6eb3edde..0x6eb3edf0`：`CMP AX,ver` 门控读入 → 无条件 `MOV [槽],AX` 覆写）**，Save 恒写槽内默认值 | 同上 |

### 8. LineFillSymbol `{7914E606-…}`

虚表 `0x6ec0e72c`；Load `0x6eb5e390`；Save `0x6eb5e4e0`；GetClassID
`0x6eb5caf0`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | — | Load `0x6eb5e390` |
| ② | LoadObject（IColor） | 20 头 + 体 | this−0x6c（目标可见） | — | 同上 |
| ③ | LoadObject（ISymbol `DAT_6ec0ca2c`） | 20 头 + 体 | Save 槽 this−0x74（填充线符号候选） | — | 同上 |
| ④ | LoadObject（ISymbol 同上） | 20 头 + 体 | Save 槽 this−0x70（轮廓符号候选） | — | 同上 |
| ⑤-⑦ | double ×3 | 8×3 字节 | this−0x64 / −0x5c / −0x54 | — | 同上 |
| ⑧⑨ | int32 ×2 | 4×2 字节 | this−0xc4 / −0xbc | — | 同上 |

### 9. MarkerFillSymbol `{7914E608-…}`

虚表 `0x6ec0e9fc`；Load `0x6eb606c0`；Save `0x6eb60850`；GetClassID
`0x6eb5f3b0`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | — | Load `0x6eb606c0` |
| ② | int32 | 4 字节 | this−0x7c（样式候选） | — | 同上 |
| ③-⑥ | double ×4 | 8×4 字节 | this−0x74 / −0x6c / −0x64 / −0x5c | — | 同上 |
| ⑦ | LoadObject（IColor） | 20 头 + 体 | Save 槽 this−0x34 | — | 同上 |
| ⑧ | LoadObject（ISymbol） | 20 头 + 体 | Save 槽 this−0x80（标记符号候选） | — | 同上 |
| ⑨ | LoadObject（ISymbol） | 20 头 + 体 | Save 槽 this−0x30（轮廓符号候选） | — | 同上 |
| ⑩⑪ | int32 ×2 | 4×2 字节 | this−0xd4 / −0xcc | — | 同上 |
| ⑫ | double | 8 字节 | this−0xc（网格角候选） | — | 同上 |

### 10. GradientFillSymbol `{7914E609-…}`

虚表 `0x6ec0dd5c`；Load `0x6eb52710`；Save `0x6eb52870`；GetClassID
`0x6eb50b90`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | — | Load `0x6eb52710` |
| ② | LoadObject（**IColorRamp `{BEB87091-C0B4-11D0-8379-080009B996CC}`**，`DAT_6ec0b524`，类型库定名） | 20 头 + 体 | this−0x4c（目标可见） | — | 同上；实现类（RandomColorRamp 等）未闭合 = 停止点 |
| ③ | LoadObject（IColor） | 20 头 + 体 | Save 槽 this−0x34 | — | 同上 |
| ④ | LoadObject（ISymbol） | 20 头 + 体 | Save 槽 this−0x30 | — | 同上 |
| ⑤ | double | 8 字节 | this−0x44（角度候选） | — | 同上 |
| ⑥ | int32 | 4 字节 | this−0x2c（样式候选） | — | 同上 |
| ⑦ | double | 8 字节 | this−0x24（间隔候选） | — | 同上 |
| ⑧⑨⑩ | int32 ×3 | 4×3 字节 | this−0xc / −0x9c / −0x94 | — | 同上 |

### 11. DotDensityFillSymbol `{9A1EBA10-CDF9-11D3-81EB-0080C79F0371}`

虚表 `0x6ec0da18`；Load `0x6eb4ded0`；Save `0x6eb4e180`；GetClassID
`0x6eb4de90`。

| # | 字段 | 原语 | 去向 | 版本门 | 证据 |
| - | ---- | ---- | ---- | ------ | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | — | Load `0x6eb4ded0` |
| ② | byte | 1 字节 | this−0x34 | — | 同上 |
| ③ | double | 8 字节 | this−0x3c（点尺寸候选） | — | 同上 |
| ④ | byte | 1 字节 | this−0x28 | — | 同上 |
| ⑤ | LoadObject（IColor） | 20 头 + 体 | Save 槽 this−0x54 | — | 同上 |
| ⑥ | LoadObject（ISymbol） | 20 头 + 体 | Save 槽 this−0x58（轮廓候选） | — | 同上 |
| ⑦-⑨ | int32 ×3 | 4×3 字节 | this−0xd4 / −0xcc / −0x1c | — | 同上 |
| ⑩ | double | 8 字节 | this−0x44 | — | 同上 |
| ⑪ | byte | 1 字节 | this−0x27 | — | 同上 |
| ⑫ | int32 count | 4 字节 | this−0x78 | — | 同上 |
| ⑬ | count × LoadObject（IMarkerSymbol `DAT_6ec0ca3c`） | 20 头 + 体 | Save 槽 this−0x7c 数组 | — | 同上（**Save 倒序写出**，Load 顺序消费） |
| ⑭ | count × int32 | 4×count 字节 | Save 槽 this−0x68 数组（点值候选） | — | 同上（Save 倒序） |
| ⑮ | LoadObject（IColor） | 20 头 + 体 | Save 槽 this−0x50 | — | 同上 |

## 四、实现与测试

- `src/objects/display_symbol.rs`：新增 14 个类常量（CLSID 以 esri.clsid 表
  复核 + GetClassID 立即数互证）、14 个体读取器
  （`read_multi_layer_line_symbol_body_10_1` 等 ×11 +
  `read_template_body_10_1` / `read_line_decoration_body_10_1` /
  `read_simple_line_decoration_element_body_10_1`）、新槽入口
  `read_symbol_slot_full_10_1`（全闭合类分派，停止归约
  `slot_full_stop_10_1`）、装饰槽分派 `read_decoration_slot_10_1`
  （Template/LineDecoration 类匹配 → 解析体，未知实现类维持停止）、未闭
  合槽分类 `read_unclosed_slot_10_1`（IFontDisp/IPicture/IColorRamp/
  IMarkerBackground/IPictureFillSymbol 槽：空标记与回引可消费，新对象 = 停
  止）、循环长度限额 `read_loop_count_10_1` 与位图块限额
  `read_blob_size`（均 max_bytes 上限，读取器自身限额，非原生限制）。
  既有入口 `read_display_symbol_slot_10_1` 与其返回枚举
  `DisplaySymbolSlot10_1` 保持第一轮闭合集不变（SimpleRenderer/LegendClass/
  TextSymbol 等既有宿主的匹配无需改动）；第二轮闭合体的全部嵌套符号槽经
  新入口分派，**整合轮将既有宿主的 ISymbol 槽调用切换到
  `read_symbol_slot_full_10_1` 即获得第二轮符号递归解析**（未知类仍
  `Unsupported` 停止，语义不变）。第一轮闭合体的内部嵌套槽仍走第一轮入口
  （其闭合集以第一轮为界，集成切换时一并解决）。
- 版本 short 一律按原生有符号比较设上限并拒绝负值位模式（较原生更严，与
  既有读取器一致）；未知字节原样保留（含三处「读取即弃」short 的流内位模
  式、位图 blob 的原始字节）；截断与非法长度明确报错；循环长度负值位模式
  拒绝；失败游标与登记表不推进（trial 副本整体提交）。
- 测试：tests/display_symbol.rs 27 项（新增 15 项），覆盖各类合成输入的
  完整消费、版本门拒绝、截断事务性、未知类停止点回退、嵌套解析
  （MultiLayer 层、点密度标记、LineDecoration 元素）与 Template/装饰槽按
  类分派。`cargo fmt --check` 与 `cargo test` 全过。
- **本轮未改** `tests/robustness.rs`、`src/layers/`、`src/maps/`、
  `src/objects/element_body.rs`、`TODO.md`、`README.md`。

## 五、给整合轮的新读取器入口清单（建议加 robustness 集中清单）

直读入口（合成输入即可）：`read_template_body_10_1`、
`read_line_decoration_body_10_1`、
`read_simple_line_decoration_element_body_10_1`、
`read_multi_layer_line_symbol_body_10_1`、
`read_multi_layer_marker_symbol_body_10_1`、
`read_multi_layer_fill_symbol_body_10_1`、
`read_character_marker_symbol_body_10_1`、
`read_picture_marker_symbol_body_10_1`（版本 1..9 全分支）、
`read_picture_line_symbol_body_10_1`、`read_arrow_marker_symbol_body_10_1`、
`read_line_fill_symbol_body_10_1`、`read_marker_fill_symbol_body_10_1`、
`read_gradient_fill_symbol_body_10_1`、
`read_dot_density_fill_symbol_body_10_1`；分派入口
`read_symbol_slot_full_10_1`（全闭合类 + 未知类回退）。
既有宿主切换：SimpleRenderer/LegendClass/TextSymbol 的 ISymbol 槽调用
`read_display_symbol_slot_10_1` → `read_symbol_slot_full_10_1`（停止语义
不变）。

## 六、未解决事项（开放项）

- **无字节佐证**：本轮 15 类全部无样本实例；读取器仅以合成输入验证，不得
  声称样本验证。
- Save 版本表（`AfStreamGetSaveVersion(docVer, N, table)`）的表索引语义在
  AfCore（未提取）：表内各项为本轮直接读数，10.1 写侧取值为候选。
- 三处「装载后内存槽被 `Symbol::GetDefaultRotateWithTransformValue` 覆盖」
  的 short（ArrowMarker ⑫ / CharacterMarker ⑭ / PictureMarker v9 ⑨ 与历
  史路径 +0x70）：流内字节布局确定（版本门 + 2 字节），但读侧「读取即弃」
  语义为反汇编级观察——原生读入后写侧恒写默认值，意味着 v≥2 文件中该
  short 的值恒为写时默认（候选验证点，样本可达时核对）。
- 槽实现类未闭合（新对象维持停止）：IMarkerBackground（MultiLayerMarker
  v≥2）、IColorRamp 族（GradientFill）、IPicture（PictureMarker v9 类型
  3 / 历史 v<4、v≤6、v≥7 空串分支）、IPictureFillSymbol（PictureLine —
  实现类 PictureFillSymbol `{D842B082}` 与 OLE StdFont `{0BE35203}`/
  StdPicture（IFontDisp/IPicture 槽常见实现）均在 DisplayCore 之外或未闭
  合）。
- 同族仍未闭合：TextSymbol（体已由 element-bodies 轮闭合；本轮仅补虚表归
  属与尾段证据）、SimpleTextPath、Callout/背景族等 esri.clsid DisplayCore
  其余条目。
- 语义候选：MultiLayer 两级 int 数组与字符串的业务语义；各类 int32/double/byte 的业务命名（按符号学惯例
  推断）；三个 Save 的 `if (param_3 != 0)` 写链目标未解析（不影响流内字
  节）。
- 全部结论为静态反编译观察，未经 ArcMap 10.1 运行验证；样本对位无从谈起
  （无实例），人工目视验收未做。

## 接线轮落位（2026-11-15）

第五节建议的宿主切换已落位：`feature_layer_tail` 的 SimpleRenderer 与
LegendClass、`element_body` 的 TextSymbol ISymbol 槽 #2 三处调用由
`read_display_symbol_slot_10_1` 切至 `read_symbol_slot_full_10_1`
（SimpleRenderer/LegendClass 槽字段类型随切为 `SymbolSlotFull10_1` 并自
`feature_layer_tail` 重导出；FL 后继段 ㉖ ISymbol 槽维持第一轮入口，本轮范
围外）。第一轮闭合类停止语义逐值不变（SimpleMarkerSymbol 体停止仍归约宿主
`SymbolBody` 变体，其余经 `slot_full_stop_10_1` 归约 `SymbolNested`）；第二
轮闭合符号在宿主槽获得递归解析。样本三类 ISymbol 槽当前仅含第一轮闭合类，
样本行为不变（停止点仍 0xd6c）。第五节 14 直读入口与本轮 `read_symbol_
slot_full_10_1` 已入 tests/robustness.rs 集中清单（74 入口）。

### 三种填充符号的标量属性

将 ArcMap 10.1.0.3035 的 esriDisplay.olb 接口顺序与 DisplayCore.dll 的虚表、属性读取函数及持久化成员地址交叉核对，得到以下线序。这里的地址均为静态分析地址。

| 类与读取入口 | 接口证据 | 持久化属性 |
| --- | --- | --- |
| LineFillSymbol 0x6eb5e390 | ILineFillSymbol 虚表 0x6ec0e6a4，getter 0x6eb76df0、0x6eb5d280、0x6eb5d310 | 三个连续 double 为 Angle、Offset、Separation |
| MarkerFillSymbol 0x6eb606c0 | IFillProperties 虚表 0x6ec0e984，getter 0x6eb5fe40、0x6eb5fea0、0x6eb54600、0x6eb5ff90 | 四个连续 double 为 XOffset、YOffset、XSeparation、YSeparation。IMarkerFillSymbol 的 0x6eb5fa90 对应末尾 GridAngle |
| GradientFillSymbol 0x6eb52710 | IGradientFillSymbol 虚表 0x6ec0dccc，getter 0x6ebbcc30、0x6eb514d0、0x6ebbe3f0、0x6eb51310 | 依次为 GradientPercentage、IntervalCount、GradientAngle、Style；随后为公共 ROP2、MapLevel |

以上映射尚未经 ArcMap 或 QGIS 目视检查。

### 点密度填充属性

DisplayCore.dll 10.1.0.3035 的 RTTI 将持久化接口定位到完整对象 +0x12c，将虚表 0x6ec0d96c 定位到 +0x9c。按 esriDisplay.olb 的 IDotDensityFillSymbol / IDotDensityFillSymbol2 槽序核对读取函数后，可以将接口成员偏移减去 0x90，与 Load 的字段逐个对位。

| 读取函数 | 接口成员 | 持久化字段 |
| --- | --- | --- |
| 0x6eb9a980 DotSize | +0x4c | −0x44，后段 double |
| 0x6eb4c020 DotSpacing | +0x54 | −0x3c，首个 double |
| 0x6eb4c080 FixedPlacement | +0x5c | −0x34，首个 byte |
| 0x6eb4bf70 DotCount | +0x28 数组 | −0x68，各标记对应的整数 |
| 0x6eb4c0f0 BackgroundColor | +0x40 | −0x50，末尾颜色槽 |
| 0x6eb4c150 RandomSeed | +0x74 | −0x1c，第三个 int32 |

IDotDensityMasking 虚表 0x6ec0d9bc 位于完整对象 +0xa0。UseMasking 的 getter/setter（0x6eb4c260 / 0x6eb4c230）访问接口 +0x64，对应持久化 −0x28。ExcludeMask 的 getter/setter（0x6eb4c2c0 / 0x6eb4c290）访问接口 +0x65，对应持久化 −0x27。以上为静态对位，尚未经目标软件目视验证。

### 填充符号的轮廓与颜色槽

在同一 10.1.0.3035 模块中，esriDisplay.olb 的 IFillSymbol::Outline 读取槽为 +0x14。结合 RTTI 的接口偏移，将四个实现的 getter 对回持久化槽如下。

| 类 | getter 地址 | 接口成员 | 持久化成员 |
| --- | --- | --- | --- |
| LineFillSymbol | 0x6eb5d5c0 | +0x14 | −0x70 |
| MarkerFillSymbol | 0x6eb5fd40 | +0x64 | −0x30 |
| GradientFillSymbol | 0x6eb51740 | +0x2c | −0x30 |
| DotDensityFillSymbol | 0x6eb4c5a0 | +0x38 | −0x58 |

GradientFillSymbol 的 Color getter 0x6eb51540 直接取接口 +0x28，即持久化 −0x34。LineFillSymbol 与 MarkerFillSymbol 的 Color getter 0x6eb5d390、0x6eb5fb10 分别取接口 +0x10 的线符号和 +0x14 的标记符号，再通过接口调用取色。DotDensityFillSymbol 的 0x6eb4c370 先检查标记数量，再取标记数组。后面三类的公开取色操作均不足以给各自单独序列化的第一个颜色槽命名。

### 简单线装饰元素的属性

DisplayCore.dll 10.1.0.3035 的 RTTI 将持久化接口（虚表 0x6ec10d54）定位到对象 +0x58，将 ISimpleLineDecorationElement（0x6ec10cec）定位到 +0x18。按 esriDisplay.olb 的属性方法顺序检查，Rotate、FlipFirst、FlipAll 的 getter 0x6eb837e0、0x6eb83830、0x6eb83880 分别读取接口 +0x28、+0x29、+0x2a，正好对应 Save 0x6eb84270 写出的前三个字节。继承的 PositionAsRatio getter 0x6eb835d0 读取 +0x2c 的 short，对应持久化 −0x14。MarkerSymbol getter 0x6eb83650 读取 +0x1c，对应持久化 −0x24。PositionCount 0x6eb3bec0 和 Position 0x6eb83600 分别读取数目与索引位置。位置值由解析器保留为原始 double。尚未进行原生目视验证。

### 简单线装饰元素的绘制与翻转（2026-12-26）

继续复核同一 DisplayCore.dll 10.1.0.3035（SHA-256
`9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`）。
`ISimpleLineDecorationElement` 虚表 `0x6ec10cec` 的 Draw 入口为
`0x6eb839e0`，它在 `0x6eb83ad8` 调用实际绘制函数 `0x6eb83b10`。
后者在 `0x6eb83bf3` 起按 `PositionCount` 逐项读取位置数组，并把位置交给
`0x6eb83db0`。`0x6eb83db0` 在对象 `+0x44`（接口 `+0x2c`，
`PositionAsRatio`）非零时把位置乘以线长，否则直接按位置值使用。

翻转在 `0x6eb83b10` 内完成。`0x6eb83c3f` 把当前位置值与
`.rdata:0x6ec18a10` 的 `0.0` 比较；相等且对象 `+0x41`（`FlipFirst`）非零
时，按 `.rdata:0x6ec18c18` 的 `180.0` 加减半周。随后 `0x6eb83c87` 检查
对象 `+0x42`（`FlipAll`），非零时再对每个位置加减半周。因此 FlipFirst
匹配的是数值位置 `0`，不是数组首项；两个开关同时为真时位置 0 被翻转两次
而抵消。对象 `+0x40`（`Rotate`）决定标记是否随线方向旋转。

这些指令只闭合了位置、旋转与翻转的相对语义。绝对距离与线长在显示变换
中的具体物理单位未由该路径进一步定名；转换层暂按 ArcObjects 符号磅值
折算为 QGIS 毫米并输出 `line-decoration-distance-unit-assumed`。比例 0、
0.5、1 映射为 QGIS 静态 `FirstVertex`/`CentralPoint`/`LastVertex`；其余
0..1 比例写为 `FirstVertex`，并用 QGIS `MarkerLine` 的数据定义
`offsetAlongLine = length($geometry) * ratio`、单位 `MapUnit` 计算。该
表达式在 QGIS 4.4 的直线要素上实测落在准确比例位置；多段几何的逐段语义
仍未验证。绝对距离逐个写为 `FirstVertex + offset_along_line`。仍未在
ArcMap 10.1 中目视核对。

**2026-12-26 绝对位置单位与逐段语义补充**：复核 `0x6eb83b10` /
`0x6eb83db0` 及两个调用者（`0x6eb83915` 传 flag 1 走
`this+0x48/+0x4c/+0x50`；`0x6eb83a0b` 传 flag 0 走
`this+0x34->vtable[+0x14]`）：

- `0x6eb83db0` 在 `WORD [edi+0x44]`（`PositionAsRatio`）非 0 时计算
  `dist = pos * curveLen`，为 0 时直接令 `dist = pos`，**内部不做
  pt/像素/地图单位换算**。`0x6eb83b10` 先经 `0x6eb83fd0` 取标记长度并
  乘 `0.5`（常量 `0x6ec18a00`）作为 `halfSize`（来自
  `this+0x4c->vtable[+0x3c]`），若 `2.0 * halfSize >= curveLen` 则跳过
  绘制；`0x6eb83db0` 对 `dist < halfSize` 与 `dist + halfSize > curveLen`
  分别钳位到 `halfSize` 与 `curveLen - halfSize`（`asRatio=0` 调
  `ICurve::QueryPoint` `vtable[+0x58]`，旋转时用 `FromPoint→outPoint` /
  `outPoint→ToPoint` 方向乘 `180/π`）；其余以原始 `(pos, PositionAsRatio)`
  调 `QueryPoint` 与 `QueryTangent`（`vtable[+0x60]`）。因此严格从静态代码看，
  绝对 `pos` 的物理单位就是传入 `0x6eb83b10` 的 `ICurve*` 自身的坐标单位。
- `0x6eb83b10` 及其两个调用者均**不遍历** `ISegmentCollection` /
  `IGeometryCollection` 的子段或 part，直接对传入的单个 `ICurve*` 调
  `get_Length`、`QueryPoint`、`QueryTangent`；逐 part / 逐段还是整条曲线
  的语义由该层级之外的调用方决定。

### 线型模板的实段与空段

DisplayCore.dll 10.1.0.3035 的 Template 持久化接口位于对象 +0xb4，ITemplate 位于 +0x18（虚表 0x6ec11104）。esriDisplay.olb 的 GetPatternElement 参数依次命名为 index、mark、Gap。实现 0x6eb86fa0 以 index × 16 寻址，将元素 +0 的 double 写入 mark，+8 的 double 写入 Gap。Save 0x6eb87bb0 从同一数组逐项写出 16 字节。Interval getter 0x6eba9f50 读取接口 +8，对应 Save 的 −0x94。PatternElementCount getter 0x6ebead30 读取接口 +0x18，对应 Save 的 −0x84。解析器保留原始数值；尚未目视验证线型在目标软件中的显示。

#### 刻线模板的绘制路径：Interval 的单位与元素循环（2026-12-26）

继续复核同一 DisplayCore.dll 10.1.0.3035（SHA-256
`9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`，
`binaries/DisplayCore.dll.33A02325_2485_4623_B2CE_71B5736B51DF`）。
旧草稿曾把 `Draw 0x6eb839e0 → 0x6eb83b10 → 0x6eb83db0` 当作模板路径，
这是误判：`0x6eb839e0` 是 4 参数（`ret 0x10`）的
ISimpleLineDecorationElement::Draw，已在「简单线装饰元素的绘制与翻转」
一节记录。模板真正的消费方是 ITemplate 虚表 `0x6ec11104` 的后几个槽，
按 esriDisplay.olb 的 ITemplate 成员顺序与 objdump 读出的虚表内容对位
如下（下列地址在 `functions.tsv` 均为 `ok`）。紧随其后的 `0x6ec1114c`
是 Template 的 IPersistStream 虚表（8 槽）：QI/AddRef/Release 为调整
`this` 的跳板 `0x6eb88050`/`0x6eb88020`/`0x6eb87ff0`；槽 3 GetClassID
经跳板 `0x6eb88040` 进入 `0x6eb87aa0`，返回 `0x6ec0e148` 处的 GUID
`{41093A71-CCE1-11D0-BFAA-0080C7E24280}`，与读取器的
`TEMPLATE_CLASS_ID` 一致；槽 5 Load `0x6eb88010` → `0x6eb87ad0`
（版本 ≤ 1、Interval、计数、逐元素 16 字节）；槽 6 Save `0x6eb87fe0`
→ `0x6eb87bb0`；槽 4 IsDirty `0x6ebf6170`、槽 7 GetSizeMax
`0x6eb32af0`。跳板的 `sub [esp+4],[this-4]` 把 +0xb4 的接口指针
折回对象基址，所以 Save 以 −0x94/−0x88/−0x84 访问 Interval、数组与
计数，与 ITemplate +8/+0x14/+0x18 吻合。

| 槽 | 地址 | 成员 | 读取/行为 |
| --- | --- | --- | --- |
| 4 | 0x6ebead30 | PatternElementCount | 接口 +0x18 |
| 5 | 0x6eb86fa0 | GetPatternElement | index × 16，数组 +0x14；mark +0、gap +8 |
| 6–9 | 0x6eb87000 / 0x6eb87050 / 0x6eb870a0 / 0x6eb87170 | Add / Remove / Move / Clear | 维护元素数组并置脏 |
| 10 | 0x6eba9f50 | get_Interval | 接口 +8 |
| 11 | 0x6eb86f50 | put_Interval | 新旧相等直接 S_OK；等于 0.0 返回 `E_INVALIDARG`；其余（含负值与 NaN）写入 +8 并置脏 |
| 13 | 0x6eb87210 | 几何准备 | 未展开 |
| 14 | 0x6eb87410 | 取下一段并带方向角 | 未展开 |
| 15 | 0x6eb874e0 | 逐段推进（QueryNextLine） | 见下 |
| 16 | 0x6eb87780 | Reset | 清 +0x50 索引、+0x58 位置、+0x68 余量与 +0x70 |

**设备空间重算 `0x6eb877b0`（Interval 单位为磅）。** QueryNextLine 的
`this`（ebx）是 ITemplate 接口指针，对象基址 = this − 0x18；下文「接口 +」
与「对象 +」分别指这两个基准。`0x6eb87505` 检查接口 +0x84（对象 +0x9c）
的脏标志，非零时 `0x6eb8750e lea edi,[ebx-0x18]` 取对象基址调用本函数。
它读取对象 +0x2c 的元素数组与 +0x30 的计数，把每个元素的 mark、gap 各乘
`scale` 后追加到对象 +0x3c 的集合（数据 +0x40、计数 +0x44），末尾清对象
+0x9c 的脏标志。`scale` 在 `0x6eb8784c` 调 `FUN_6eb75f30` 取得：
优先使用显示变换接口（vtbl+0x58）给出的非零 double，否则
`cvtsi2sd FUN_6eb46140`；随后 `0x6eb87854 divsd xmm0,[0x6ec18c10]`，
常量为 `0x4052000000000000` = 72.0。`FUN_6eb46140` 先取 `GetDeviceCaps(
VERTRES=10)` ÷ 注册表 `Software\ESRI\ArcMap\Settings\Monitor\Height`
（`ConvertUnits(…, 7, 1)`，字符串 `0x6ec0cf30`/`0x6ec0cf7c`），否则
`GetDeviceCaps(LOGPIXELSY=0x5a)`，为 0 时取 300，即纵向 DPI。可选的接口
vtbl+0x74 与 +0x6c 两个 double 均大于 0 时再除以其比值
（`0x6eb878a2`/`0x6eb878c3`，接口身份未定名）。因此
`scale = DPI / 72` = 每磅像素数，重算后的 mark、gap 是设备空间的像素长度，
即流中 Interval 的单位是磅，mark/gap 是 Interval 的倍数。

**逐段推进 `0x6eb874e0`（所有元素按序循环）。** 该函数为 stdcall
（`ret 8`），`this` 为 ITemplate 接口指针，以下偏移均为接口相对。
`0x6eb874f0` 读 +8 的 Interval，与 0 比较：相等则跳到 `0x6eb8774d`
直接返回 1（NaN 按非零继续）。长度 +0x60 为 0 或位置 +0x58 已到末端时
`0x6eb87748` 清位置与长度并返回 1。设备空间计数 +0x2c（对象 +0x44）为
0 返回 1；索引 +0x50 不小于计数时（比较在 `0x6eb87566`）于 `0x6eb8756b`
归零并清余量 +0x68。`0x6eb87576–0x6eb8759d` 以索引 × 16 取设备空间数组
+0x28（对象 +0x40）的当前元素：实段 = Interval × mark、空段 =
Interval × gap；两者皆为 0 返回 1。余量 +0x68 为 0 时：
整段放得下则 `0x6eb8762b` 索引 +1、位置 += 实段 + 空段；空段放不下则
记余量并裁到末端；实段放不下则余量 = 剩余、位置 = 末端。余量非零时
`0x6eb8765c` 起按已画长度续接；几何各段之间索引与余量延续。
`0x6eb87639` 实段非零时 `0x6eb8770f call [drawer(+0x4c)->vtbl+0x3c]`
（DrawSegment(this, 起点, 终点, 0, int)），起点 `[esp+0x38]` 为位置、
终点 `[esp+0x30]` 为位置 + 实段，仅起点 < 终点时绘制；`param_2` 非空时
`0x6eb876e9 call FUN_6eb49d00(&int)` 填入第 5 参数（用途未查）。实段为
0 且空段非零时经自身 vtbl+0x3c 取下一元素，不绘制。负长度使位置回退：
`0x6eb876d4 comisd 旧位置, 新位置; jae 0x6eb8774d` 返回 1，不调用
DrawSegment。

**结论。** 10.1 的刻线模板沿几何以「Interval × mark 实段、Interval × gap
空段」逐段推进，图案元素按索引顺序全部循环使用，并非只取第一个元素；
Interval 以磅计，mark/gap 为其倍数。Interval 为 0 时原生直接返回、不画
实段，`put_Interval` 拒绝 0 但接受负值与 NaN；负值在推进中使位置回退
而终止。转换层据此把每个元素展开为 `Interval × mark; Interval × gap`
（磅）写入 QGIS `SimpleLine.customdash`，`customdash_unit="Point"`。

**未解决。** 符号层 Draw 对 QueryNextLine 的调用为虚调用，`calls.tsv` 中
`0x6eb874e0` 只有被调方而没有调用方，未定位；Interval ≤ 0 时符号层是否
回退为实线未知，转换层保持实线属性并诊断。接口 vtbl+0x74/+0x6c 的两个
double 与 `FUN_6eb49d00` 的第 5 参数用途未定名。未在 ArcMap 10.1 中目视
核对。

### 字符标记的几何属性与字体大小

DisplayCore.dll 10.1.0.3035 的持久化接口位于完整对象 +0x17c。按 esriDisplay.olb 核对 +0x98 的标记接口，CharacterIndex getter 0x6eb9a710 读取接口 +0x24。Angle、Size、XOffset、YOffset 的 getter 分别为 0x6eb5d310、0x6ebc4ae0、0x6ebbe200、0x6eb79960。+0x9c 的制图标记接口读取 XScale、YScale（0x6eb9a980、0x6eb4c020）。六个 double 在流中按上述顺序排列。

版本 3 起的字体描述符使用 IFont（IID 末组前的首 DWORD 为 BEF6E002）。将 Save 0x6eb9b5b0 的调用与 ocidl.idl 的 IFont 方法顺序核对，名称之后依次为 Bold、Italic、Underline、Strikethrough（四个 BOOL），再写 Weight、Charset（两个 SHORT）。0x6eb9b8f5 调用 +0x14 取得 CY，0x6eb9b900 和 0x6eb9b91a 先后取其高、低 DWORD 写出。每个 DWORD 各自按小端编码。尚未在目标软件中目视验证。

### 箭头标记的标量属性

复核 DisplayCore.dll 10.1.0.3035（SHA-256
`9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`）。
RTTI 将 ArrowMarkerSymbol 的持久化虚表 `0x6ec0c9dc` 和箭头接口虚表
`0x6ec0c944` 分别定位到完整对象 +0x134 和 +0x98。
esriDisplay.olb 的 IArrowMarkerSymbol 继承 IMarkerSymbol。逐个核对
类型库槽与 objdump 确认的 getter 成员，得到以下对应关系。

| 属性 | getter | 持久化成员 |
| --- | --- | --- |
| Length | 0x6eb3e490 | −0x8c |
| Width | 0x6eb76df0 | −0x7c |
| Angle | 0x6eb5d310 | −0x6c |
| Style | 0x6eb3e430 | −0x64 |
| XOffset | 0x6eb3e370 | −0x2c |
| YOffset | 0x6eb3e3d0 | −0x24 |
| ROP2 | 0x6eb3dc70 | −0xdc |
| MapLevel | 0x6eb61450 | −0xd4 |

最后两项分别由 +0x18 和 +0x24 接口转发至 DisplayLib 的同名导出，
取完整对象 +0x58 和 +0x60。Size 的 getter `0x6eb3e230` 比较原始
Length 和 Width，通常取较大值，并无独立持久化字段。各 getter 的
计算或换算不改变流中数值的解释，Rust 继续保留原值和既有字段名。
ArcMap/QGIS 目视验证待补。

### 图片线的标量属性

复核同一 DisplayCore.dll 10.1.0.3035 的 RTTI 和 esriDisplay.olb。
PictureLineSymbol 的持久化接口（虚表 `0x6ec10344`）在完整对象
+0xe4，IPictureLineSymbol（虚表 `0x6ec1023c`）在 +0x98。
按类型库的 IPictureLineSymbol 及其 ILineSymbol 基接口成员槽对位，
objdump 显示以下取数指令。

| 属性 | getter 槽及地址 | 接口成员 | 持久化成员 |
| --- | --- | --- | --- |
| Rotate | +0x34，0x6eb76d10 | +0x1c，byte | −0x30 |
| Offset | +0x4c，0x6eb76df0 | +0x20，double | −0x2c |
| Width | +0x14，0x6eb5d280 | +0x28，double | −0x24 |

XScale 和 YScale 的读取方法 `0x6eb76d60/0x6eb76da0` 从接口 +0x38
取得图片填充对象后委派。+0x98 +0x38 对应持久化接口 −0x14，即
图像填充槽，两个缩放值不在外层标量段。Rust 注释按以上对位，仍保存
流内位模式。ArcMap/QGIS 目视验证待补。

### 图片标记的颜色与几何属性

以同一 DisplayCore.dll 10.1.0.3035 和 esriDisplay.olb 核对
PictureMarkerSymbol。RTTI 将持久化虚表 `0x6ec10738` 定在完整对象
+0x1a4，IPictureMarkerSymbol 虚表 `0x6ec105c4` 在 +0x98，
ICartographicMarkerSymbol 虚表 `0x6ec10648` 在 +0xa0。

| 流内属性 | getter | 接口成员 | 持久化成员 |
| --- | --- | --- | --- |
| Color | 0x6eb79890 | +0x88 | −0x84 |
| BackgroundColor | 0x6eb79420 | +0x8c | −0x80 |
| BitmapTransparencyColor | 0x6eb79570 | +0x90 | −0x7c |
| Angle | 0x6eb5d310 | +0x30 | −0xdc |
| Size | 0x6eb79960 | +0x48 | −0xc4 |
| XOffset | 0x6eb799c0 | +0x50 | −0xbc |
| YOffset | 0x6eb70510 | +0x58 | −0xb4 |
| XScale | 0x6eb79a50 | +0x30（制图标记接口） | −0xd4 |
| YScale | 0x6eb79ab0 | +0x38（制图标记接口） | −0xcc |
| SwapForeGroundBackGroundColor | 0x6eb79660 | +0xc4 | −0x48 |

Save 的三次颜色对象读取在 `0x6eb7acb4/0x6eb7acd1/0x6eb7aceb`
按上表顺序取成员。ROP2 和 MapLevel 由 +0x18 和 +0x24 的公共
接口转发到 DisplayLib，分别取完整对象 +0x58 和 +0x60，对应
持久化 −0x14c 和 −0x144。字段注释保留线序，单位换算与颜色 getter
的运行期分支仍由软件处理。ArcMap/QGIS 目视验证待补。

### 图片标记的图像效果

同版 DisplayCore.dll 的绘制入口 `0x6eb7b4f0` 在 `0x6eb7b7c7`
至 `0x6eb7b7d5` 取完整对象 +0x188、+0x186、+0x184 并按
x86 调用约定反序压栈，调用 IColor 版 ApplyEffects。三项对应
持久化视图 −0x20、−0x1e、−0x1c 的读取顺序。

在 DisplayLib.dll 10.1.0.3035（SHA-256
`e16c4c2610f20896005cf7ae56965dd60a61530b27daa3d566682f6ac11982c6`），
导出 ApplyEffects `0x6ed775a0` 将第一项传给 ApplyTransparency
`0x6ed77390`，后两项传给 ApplyBrightnessContrast `0x6ed774e0`。
逐通道计算 `0x6ed77420` 用第二项调整通道值的加性偏移，用第三项
改变对比度曲线的斜率和分支。因此流中三个 short 依次是透明度、亮度
和对比度。读取器保留有符号原值，ArcMap/QGIS 显示效果待目视验证。

### 图片填充的几何属性

在同一 DisplayCore.dll 10.1.0.3035 映像中，PictureFillSymbol 的
持久化虚表 `0x6ec0febc` 对应完整对象 +0x16c。esriDisplay.olb 的
IPictureFillSymbol 和 IFillProperties 分别对位 +0x98 的虚表
`0x6ec0fd24` 及 +0xa0 的虚表 `0x6ec0fda8`。
用类型库的 getter 槽和原生取数指令确定流内顺序。

| 属性 | getter | 持久化成员 |
| --- | --- | --- |
| Angle | 0x6eb79960 | −0x8c |
| XScale | 0x6eb799c0 | −0x84 |
| YScale | 0x6eb70510 | −0x7c |
| XOffset | 0x6eb70f80 | −0x74 |
| YOffset | 0x6eb70fe0 | −0x6c |
| XSeparation | 0x6eb71040 | −0x64 |
| YSeparation | 0x6eb710a0 | −0x5c |
| SwapForeGroundBackGroundColor | 0x6eb70680 | −0x38 |

公共 ROP2、MapLevel 读取器位于 +0x18 和 +0x24 的接口视图，
分别取完整对象 +0x58 和 +0x60（对应持久化 −0x114 和 −0x10c）。
IFillSymbol::Outline `0x6eb70b90` 取其接口 +0x40，确认该槽位
为持久化 −0x94。读取器照旧保留原始位模式。
ArcMap/QGIS 目视验收待补。

### 图片填充的图像效果

用同版 DisplayCore.dll 原始指令补核绘制调用。PictureFillSymbol 在
`0x6eb71eff–0x6eb71f22` 将完整对象 +0x146、+0x148、+0x14a 的
三个 short 传给 +0x130 的图块供给器虚表 +8 槽。位图供给器表
`0x6ec0ff18` 和增强图元文件供给器表 `0x6ec0ff40` 的该槽均指向
`0x6eb6e520`。该函数按实参顺序保存至供给器 +0x2c/+0x2e/+0x30。
位图绘制分支 `0x6eb6ed60 → 0x6eb6ef20 → 0x6eb6f040` 再将三项
按相同顺序传给 DisplayLib 的 IColor 版 ApplyEffects。第一项也在
`0x6eb6e990` 的像素路径单独传给 ApplyTransparency。

因此持久化视图 −0x26/−0x24/−0x22 依次为透明度、亮度、对比度。
旧式读写 `0x6eb74aa0/0x6eb74740` 使用完整对象上的同三个成员，
从对象版本 4 起有此字段组。Rust 保留原始位模式。
ArcMap/QGIS 的显示效果尚待目视验证。

### 图片填充的颜色槽

同版 DisplayCore.dll 的 Save `0x6eb71580` 依次写持久化成员
−0xa0、−0x9c、−0x98，即完整对象 +0xcc、+0xd0、+0xd4。
在 +0x98 的 IPictureFillSymbol 视图中，Color getter `0x6eb708d0`
常规调用主虚表 `0x6ec0fc04` 的 +0x2c（`0x6eb734e0`），取
+0xd0 的前景色。BackgroundColor getter `0x6eb702f0` 常规调用
+0x24（`0x6eb73350`），取 +0xcc。二者均在交换标志置位、
图块供给器存在且其 +0x14 调用返回非零时交换这两个入口。

BitmapTransparencyColor getter `0x6eb70360` 访问接口 +0x3c，
即完整对象 +0xd4。它在内部图像类型为 2、3 时提前返回，
其余分支从该成员复制或初始化颜色。解析器保留三个持久化槽，
将图像运行期取色行为记录在此。ArcMap/QGIS 目视验证待补。

### 图片填充的旧版本比较

同版 DisplayCore.dll 的 PictureFillSymbol Load 在 `0x6eb71150`
比较 16 位版本与 8，并于 `0x6eb71154` 以有符号 JG 拒绝超上限值；
小于 8 的值委派 `0x6eb74aa0`。旧入口在 `0x6eb74ae8`
按有符号比较选择 IPicture 或路径分支，尾段的版本门同样使用有符号值。
解析器现按这一规则保留原始版本位模式。构造测试覆盖负版本的旧式
IPicture 槽及后继边界，真实负版本的写出来源仍待取证。

路径分支的两个 double 在 v8 Load/Save `0x6eb71110/0x6eb71580`
分别对位完整对象 +0x120/+0x128，旧式读写同样访问这两处。
构造器 `0x6eb6f600` 为两者置零，Load 在分派前也置零。
业务含义尚无已确认的访问器或绘制证据，读取器保留原始值。
ArcMap/QGIS 实档目视验证待补。

### 图片标记的旧版本比较

同版 DisplayCore.dll 的主 Load 在 `0x6eb7a697` 比较 short 版本与 9，
`0x6eb7a69b` 以有符号 JG 拒绝超上限，`0x6eb7a6ac` 将较小值交给
旧读取器 `0x6eb7d750`。旧读取器以有符号版本选择图片槽和效果字段。
负版本经过两个 IPicture 槽及共同标量段，跳过随后按正版本启用的字段。
Rust 保留原始版本位模式。构造测试核对负版本和 v0/v1 的后继哨兵位置。
负版本真实写出来源和 ArcMap/QGIS 目视验证待补。

### 图片符号的图像编码标记

同版 DisplayCore.dll 的图片标记 v9 从持久化 −0x10 读写辅助 int32，
即完整对象 +0x194。图片填充 v8 对应 −0x14，即 +0x158。
这两个成员由各自 +0x9c 的路径加载入口 `0x6eb7cc50/0x6eb74180`
在处理 data URI 时赋值。已导出的反编译给出 MIME 串比较，
objdump 复核了写标记的三条指令。

| 标记 | 该写入路径接受的 MIME | 标记 / 填充赋值指令 |
| --- | --- | --- |
| 1 | image/gif、image/bmp | 0x6eb7cd76 / 0x6eb7429b |
| 2 | image/png | 0x6eb7cd04 / 0x6eb74229 |
| 3 | image/jpeg、image/jpe | 0x6eb7cd82 / 0x6eb742a7 |

此成员与选择路径、内嵌块或 IPicture 槽的图像类型字段各自独立。
标记 1 在上述两个入口共用于 GIF 和 BMP。解析器保留完整整数，
其他赋值来源、路径分支附带的 double 语义和 ArcMap/QGIS 目视验证待补。

### 图片线与箭头标记的有符号版本门

同版 DisplayCore.dll 的 PictureLineSymbol Load 在 `0x6eb77285`
比较 short 与 1，随后用 JG 拒绝超上限，读完共同体。
ArrowMarkerSymbol 在 `0x6eb3ec7a` 以同类比较拒绝大于 2 的值，
`0x6eb3edc2` 的尾 short 读取门也按有符号比较处理。
两类沿用图片标记的有符号读取辅助函数并保留原始版本位模式。
构造测试覆盖负值与 v0/v1、空子槽和后继边界；负版本真实写出来源
及 ArcMap/QGIS 目视验证仍待补。

### 哈希线的刻线几何（2026-12-26）

继续复核同一 DisplayCore.dll 10.1.0.3035（ImageBase `0x6eb30000`，SHA-256
`9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`）。
下文地址在 `DisplayCore/functions.tsv` 中均为 `ok`，关键指令以 objdump
对 `binaries/` 二进制的反汇编核对。对象基址记为 B，ISymbol 接口的 this
= B+0x18（Draw 内的 `ebx`）。

**默认值与字段。** 构造 `0x6eb53c70` 把 `.rdata:0x6ec18a80`（90.0）写到
B+0xb0（Angle），`0x6ec18c50`（10.0）写到 B+0xc8（MiterLimit），
`0x6ec18998`（1.0）写到 B+0xd0（Width），`xorps` 清零 B+0xe0（Offset），
调用 `0x6eb56820` 创建 Template（B+0xe8）、`0x6eb44930` 创建
SimpleLineSymbol（B+0xf0，HashSymbol）。读取器已定名的流字段与此对位：
double_2124 → Angle、double_2104 → Width、byte_20fc → Flip、double_20f4 →
Offset、symbol → HashSymbol、template → Template、line_decoration → B+0xec、
double_209c → LineStartOffset、double_210c → MiterLimit。GetClassID
`0x6eb53c30`；`get_HashSymbol` `0x6eb54500` 对 B+0x58 处的接口按 IID
`0x6ec0d334` 查询后返回。

**PrepareDC `0x6eb549a0`。** 把 HashSymbol 按 ILineSymbol 查询，用 `Width`
经 `0x6eb46240`（Symbol::PointsToDevice，`GetDeviceCaps` LOGPIXELSX 88，
回退 300）÷72 换算成设备单位存到 B+0x128（刻线总长），HashSymbol 的线宽
换算后存到 B+0x118；随后调用模板 vt+0x0c（Setup）与 vt+0x40（Reset
`0x6eb87780`）。

**Draw `0x6eb54ba0`。** `0x6eb54c28` 调 `0x6eb553b0`，要求模板非空、
`Interval≠0` 且 `PatternElementCount≠0`，否则整层不画；`0x6eb54c38`、
`0x6eb54c46` 的 `comisd` 要求 HashSymbol 线宽与刻线总长都 >0。`0x6eb54c84`
读取 Offset，经 PointsToDevice 后取反（`xorpd 0x6ec18a40`，−0.0）存入
`[ebx+0x21a0]`；Offset 为 0 时走直线快速路径 `0x6eb55010`。主循环
`0x6eb54df0` 调用模板 vt+0x38（QueryNextPoint，基准点 B+0xfc，输出切线
角），累加器非零时调 `0x6eb552a0` 应用偏移。`0x6eb54e53` 读取 Angle
（`ebx+0x98`）加上切线角，`0x6eb54e73` 调 `0x6eb55110` 画一条刻线。
全部刻线之后 `0x6eb54fc5` 才调用线装饰 vt+0x28。

**刻线 `0x6eb55110`。** 以模板点为基准，用 (切线角 + Angle) × π/180 与
总长 × 0.5（`0x6ec18a00`）做 ConstructAngleDistance 得到一端，再用 × −0.5
（`0x6ec189f8`）得到另一端，分别写入 B+0x100 处的几何线（vt+0x44、
vt+0x50），最后 `0x6eb55272` 调 HashSymbol 的 ISymbol vt+0x14（Draw）
画出这条线。因此刻线以模板点为中心对称，总长等于 Width，方向角 = 切线角
+ Angle（度，逆时针；默认 90 即垂直于线）。HashSymbol 的 Cap/Join 与
颜色随这条线绘制；HashLineSymbol 自身的 Color、Cap、Join 在
PrepareDC/Draw 中未见消费。

**偏移 `0x6eb552a0`。** `0x6eb55303` 用 `xorpd −0.0` 取回 Offset 的正值，
`0x6eb55327` 加 `0x6ec18a80`（90°）后乘 π/180 做 ConstructAngleDistance：
正 Offset 沿切线逆时针 90°，即线的左侧。

**模板推进（ITemplate 虚表 `0x6ec11104`）。** +0x0c Setup `0x6eb86e90`、
+0x28 get_Interval `0x6eba9f50`、+0x2c put_Interval `0x6eb86f50`（0 →
E_INVALIDARG）、+0x38 QueryNextPoint `0x6eb87410`、+0x3c QueryNextLine
`0x6eb874e0`、+0x40 Reset `0x6eb87780`。QueryNextLine 取当前元素
（index × 16，mark 在 +0、gap 在 +8），`0x6eb87587`–`0x6eb8759d` 计算
markLen = Interval × mark、gapLen = Interval × gap；mark 与 gap 都为 0 时经
`0x6eb875ae` 转到 `0x6eb8774d` 返回 1（S_FALSE，无实段，其后元素不再产生
刻线）；mark 为 0 而 gap 非 0 时不返回实段，起点推进 gapLen 后递归继续
（`0x6eb87639`–`0x6eb87651`）。实段为子曲线 [from, from + markLen]，
超出当前部分末尾时截断并把剩余量存到模板接口 this+0x68 结转到下一部分；
返回实段后 from 推进 markLen + gapLen。QueryNextPoint 对该实段调用 vt+0x58
（QueryPoint，extension 5、比例 0.5、asRatio=−1）取中点，再用 QueryTangent
取切线，乘 `0x6ec18a50`（180/π）输出角度。

结论：刻线在每个实段的中点，相邻刻线间距 = (mark + gap) × Interval，
首刻线距线起点 mark × Interval / 2。

**未解决。** Flip 在 Draw 中未见消费；B+0xfc 与 QueryNextPoint 所用 ICurve
槽位的身份未逐一定名；`0x6eb877b0`（QueryNextLine 在 T+0x84 非零时调用）
中存在 `call 0x6eb75f30` 后 `divsd 0x6ec18c10`（72.0）的磅→设备换算，
但与持久化数组的数据流未追完，Interval 与 mark/gap 的单位仍按磅处理。
以上均为静态分析，未在 ArcMap 10.1 中目视验证。

## MultiLayer 符号类标量字段定性（2026-12-27）

基于 `DisplayCore.dll`（`10.1.0.3035`，SHA-256 `9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`）与 `DisplayLib.dll`（SHA-256 `e16c4c2610f20896005cf7ae56965dd60a61530b27daa3d566682f6ac11982c6`）的 RTTI、虚表槽、导出符号及 `objdump` 核对，`src/objects/display_symbol/multilayer.rs` 中三类多层符号的未定名标量字段均已静态定性（均无内嵌 TypeLib；运行期/实档未验）：

- **`MultiLayerFillSymbol`**（`this_off=0x10c`，`Load 0x6eb65af0` / `Save 0x6eb65e60`）
- **`MultiLayerLineSymbol`**（`this_off=0x11c`，`Load 0x6eb68280` / `Save 0x6eb68610`）
- **`MultiLayerMarkerSymbol`**（`this_off=0x164`，`Load 0x6eb6b010` / `Save 0x6eb6b3d0`）

公共基类字段（三类一致）：
- `obj+0x58`（`int32`）：`ISymbol::ROP2`（`DisplayLib` `0x6ed95300` / `0x6ed952d0`）。
- `obj+0x60`（`int32`）：`IMapLevel::MapLevel`（`DisplayLib` `0x6ed954b0` / `0x6ed95480`）。
- `obj+0xbc`（`int32[count]`）：按层可见性 `LayerVisible`（`Draw 0x6eb65a30` 门控；IID `{D7301B50-E92E-11D2-98CE-0080C7E04196}`，精确 COM 名称未取 TypeLib）。
- `obj+0xd0`（`int32[count]`）：按层颜色锁定 `ColorLock`（`get_Color`/`put_Color` 门控，仅值为 0 时同步；IID `{D7301B51-E92E-11D2-98CE-0080C7E04196}`）。
- `obj+0xe4`（`String[count]`）：按层字符串属性（`BSTR` 读写，IID `{6322D37E-6B0E-4838-A146-EE463024976E}`，业务名推断）。`Save` 均倒序写出上述数组，`Load` 前插恢复顺序。

`MultiLayerMarkerSymbol` 专属字段：
- `double_5c` / `double_44` / `double_54` / `double_4c` = `Size` / `Angle` / `XOffset` / `YOffset`（`obj+0x108/+0x120/+0x110/+0x118`）。
- `int32_34` / `double_24` / `symbol` = `IMask::MaskStyle` / `MaskSize` / `MaskSymbol`（`obj+0x130/+0x140/+0x134`）。
- `marker_background` = `IMarkerBackground`（`obj+0x158`，IID `{AE41E4F0-DDE7-11D3-8216-0080C79F0371}`；`Load` 门控 `version >= 2`，`Save` 无门控）。
