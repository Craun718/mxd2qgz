# ArcMap 10.1 DisplayCore.dll 简单符号与颜色族：Load 字段序闭合

记录日期：2026-11-15。对应 TODO「MXD 解析」节开放项（docs/arcmap-10.1-
featurelayer-tail.md「未解决事项」）中的「SimpleLine/FillSymbol 等同族、
CmykColor 等颜色族未闭合」——本轮闭合 DisplayCore.dll「简单符号与颜色族」
10 个 coclass 的 Load/Save 字段序（5 个目标类 + 同族 HlsColor 与三个线条
符号），并实现显式 10.1 严格读取器（今位于 `src/objects/display_symbol.rs`、
`src/objects/display_color.rs`；本轮未接入任何既有分派链，接入见下文
「接线轮（2026-11-15）」节）。全部为静态反编译观察，
未运行 ArcMap，未做人工目视验收；**仓库参考样本 `samples/测试底图.mxd`
本轮闭合的 10 类均无实例（样本只含 SimpleMarkerSymbol 与 RgbColor，前轮
已闭合），全部结论无样本字节佐证**，先例见 docs/arcmap-10.1-dataset-name.md。

## 方法与文件身份

- 本地 pyghidra（Ghidra + JDK 25，temp/agent-display-tails/ 内脚本
  dst_step1..14 与 *.c 反编译产物），复用前轮 DisplayCore.dll 工程缓存
  （temp/agent-display-tails/r7flt/ 副本）；目标件 temp/agent-fl-tail/
  DisplayCore.dll.33A02325_…（前轮提取，SHA-256 `9b3e61f9…a926e4d2`，
  pefile 复核 10.1.0.3035）。
- 定位链（对每类独立执行，证据强度：**确定**，全类一致）：
  1. RTTI 类型描述符名串（`.?AV<类名>@@`）→ TD 基址；
  2. 指向 TD 的双字 → 完整对象定位符 COL（判据 `[C]==0`（签名）且
     `[C+0xc]==TD`；**不要求 `[C+8]==0`**——x86 COL 的 cdOffset 对
     IPersistStream 子表为 4，前轮方法漏掉这一类 COL，本轮放宽）；
  3. 指向 COL 的双字 → 子虚表起点；
  4. 槽 +0x0c 函数（含一级 thunk 跟随）反编译，写出目标 CLSID 的两个
     8 字节立即数 → 确认 GetClassID 与 IPersistStream 虚表身份（同轮
     esri.clsid 声明三方互证）；
  5. 槽 +0x14/+0x18 = Load/Save（+0x10 IsDirty、+0x1c GetSizeMax 形状
     旁证）。
- GetClassID thunk 均为「`this − *(int*)(this−4)` 调整器 → 实体」形状；
  实体函数写出 CLSID 立即数（如 CmykColor `0x6eb34a70` 写
  `0x11d0d1237ee9c497` / `0xcc96b90900088383`）。
- Save 版本常量为虚表引用的只读数据（`DAT_6ec0b3xx`），逐项读字节核对。

## 一、颜色族：共享 Color 核心（RgbColor/HsvColor/HlsColor/GrayColor）

四类的 IPersistStream 子对象偏移同为 44（COL 偏移字段，cdOffset=4），Load
槽同为 thunk `0x6eb3dbf0` → **同一实体 Load `0x6eb3d8b0`** → 同一核心
`0x6eb35310`（证据强度：**确定**；流内布局对四类一致，每类对象内的虚槽
只影响字段语义不影响字节数）：

| # | 字段 | 读取原语 | 内存偏移 | 证据 |
| - | ---- | -------- | -------- | ---- |
| ① | 版本 short | 2 字节，`1 < (short)ver` 拒绝 `0xA0000005` | — | 实体 `0x6eb3d8b0` |
| ② | 核心版本 short | 2 字节，同上限 | — | 核心 `0x6eb35310` |
| ③ | 分支标志 | 1 字节 | — | 同上 |
| ④a | flag==0：3 个 double | 3×8 字节 → 虚表 +0x34 装载 | — | 同上；HsvColor `0x6eb36d30`，其余共享 `0x6eb34170`→`0x6eb35130` |
| ④b | flag!=0：4 字节 | 4 字节 → 虚表 +0x1c 装载 | — | rgb `0x6eb3d690`、`RgbToHsv 0x6eb36c10`、`RgbToGray 0x6eb35d30`、`RgbToHls 0x6eb36470` |
| ⑤ | 字节 | 1 字节 | this−8 | 同上 |
| ⑥ | 字节 | 1 字节，装载按 `0xff−b` 取补 | this−7 | 同上 |

- 虚表 +0x34 两实现均做范围校验：第一值 ∈ [−0.0001, 100.0001]、后两值 ∈
  [−120.0001, 120.0001]，越界 `0x80070057`（**确定**；分量语义为候选
  HSV/HLS）；+0x1c 实现把 4 字节当 packed RGB 解释（函数名
  RgbToHsv/RgbToGray/RgbToHls 为 Ghidra 签名，**候选**）。
- Save 对称（**确定**）：各实体 Save 恒写版本 1（HsvColor `0x6eb36f70`
  常量 `DAT_6ec0b330`、GrayColor `0x6eb35e50`/`0b338`、HlsColor
  `0x6eb365d0`/`0b334`、RgbColor `0x6eb3d8f0`/`0b318`）→ 共享核心 Save
  `0x6eb35470`（版本常量 `DAT_6ec0b33c`=1），经虚表 +0x38/+0x20 取值。
- 每类 IPersistStream 虚表：HsvColor `0x6ec0be5c`、GrayColor `0x6ec0bb1c`、
  HlsColor `0x6ec0bcbc`（RgbColor `0x6ec0c70c` 前轮已记）；GetClassID 实体
  HsvColor `0x6eb36fb0`、GrayColor `0x6eb35e90`、HlsColor `0x6eb36610`。
- CLSID：HsvColor `{7EE9C492-D123-11D0-8383-080009B996CC}`、HlsColor
  `{7EE9C493-…}`、GrayColor `{7EE9C495-…}`（esri.clsid 声明 + GetClassID
  立即数互证）。

## 二、CmykColor（版本分支与四类不同）

IPersistStream 虚表 `0x6ec0b82c`（COL 偏移 60，cdOffset=4）；Load thunk
`0x6eb34ee0` → 实体 `0x6eb34850`；Save thunk `0x6eb34f90` → 实体
`0x6eb34970`。CLSID `{7EE9C497-D123-11D0-8383-080009B996CC}`
（GetClassID `0x6eb34a70`）。

| # | 字段 | 原语 | 内存偏移 | 版本门 | 证据 |
| - | ---- | ---- | -------- | ------ | ---- |
| ① | 版本 short | 2 字节，`4 < (short)ver` 拒绝 | — | — | 实体 `0x6eb34850` |
| ② | 字节 | 1 字节 | this−0x10 | ≥2 | 同上 |
| ③ | 标志字节 | 1 字节 | this−0xf | ≥2 | 同上 |
| ④ | String | AfCore String::Read | this−0xc | ≥2 且 ③≠0 | 同上（默认重置为空串证明字段归属） |
| ⑤ | short | 2 字节 | this−0x8 | ≥2 且 ③≠0 | 同上 |
| ⑥ | 4 字节 CMYK | 4 字节 | this−0x14 | ≥3 | 同上 |
| ⑦ | 字节 | 1 字节 | this−0x24 | ≥4（`3 < ver`） | 同上 |
| ⑧ | 字节 | 1 字节，装载取补 `0xff−b` | this−0x23 | ≥4 | 同上 |
| ⑨ | 共享核心段 | 上表 ②–⑥（核心在 `this−0x1c`） | — | ≤2（含 ≤1 直入） | 同上 `FUN_6eb35310(this−0x1c)` |

- Save 恒写版本 **4**（`DAT_6ec0b340`），与版本 4 读分支逐字段对称（含
  ⑧ 取补写）；版本 ≤3 分支在本二进制无写侧来源（**确定**，历史兼容分支）。
- ⑦⑧ 与核心段 ⑤⑥ 同落在 this−0x24/−0x23（版本 4 读侧独立读入同槽），
  字段语义未定（候选：核心标志与补码字节的版本 4 重复表达）。

## 五类颜色的原生读写与 CMYK 旧版核心

2026-11-19。重新核对 DisplayCore.dll x86 10.1.0.3035，SHA-256
`9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`。
采用既有反编译、objdump 指令、PE 导入表及原始虚表。通过 pefile 按
PE 地址提取 IPersistStream 表、GetClassID/Load/Save 入口、thunk、核心
及常量，在 `qemu-i386` 运行。读写通过真实 AfCore.dll 10.1.0.3035
的流转发和字符串例程完成（SHA-256
`031858c414c0105b3b978c754f3d0f31ba1d98f15d44ff15b1589c9adcc47c17`）。
探针提供内存 IStream、BSTR 分配和颜色分量转换槽，验证颜色持久化
字节和游标。转换槽记录收到的分量或 packed 值。

| 类和版本 | 输入依据 | 原生完整消费 |
| --- | --- | ---: |
| Rgb、Hsv、Hls、Gray v1 | 四类分别经原生 Save 写三 double，再读回 | 各 31 字节 |
| Rgb、Hsv、Hls、Gray v1 | 受控 packed 分支，Load 经类的原生入口 | 各 11 字节 |
| Cmyk v0、v1 | 受控三 double / packed 共享核心，各版两组 | 各 31 / 11 字节 |
| Cmyk v2 | 无字符串的三 double 核心、含字符串的 packed 核心 | 33 / 23 字节 |
| Cmyk v3 | 无字符串、含字符串 | 8 / 18 字节 |
| Cmyk v4 | 原生 Save 写含字符串的对象体，再读回 | 20 字节 |

旧版 Cmyk Load `0x6eb34850` 已读外层版本，v2 读完可选字符串和
short 后，于 `0x6eb3490b` 直接调用 `0x6eb35310`。共享核心先读
自己的版本，然后读分支字节。旧 Rust 入口把独立颜色类的外层版本也
计入内嵌核心，经原生探针构造的六份 v0–v2 体均解析失败。修正后只读
核心自身版本，`CoreColorBody10_1.version_outer` 沿用外层 Cmyk 版本。
独立颜色类仍读取各自外层版本及核心版本。Rust 对 17 组数据经 IColor
分派均完整消费并保留紧随其后的哨兵字节，回归用例另检验紧接空对象
和截断时的游标、键回滚。

探针代码和结果位于忽略目录 `temp/mxd-display-color-native/`，
`result.bin` SHA-256 为
`5bb67931d3a50db33d19970a7bb53f99a31b368a6acd3101ab4aa45d945e3c3f`。
受控运行验证了颜色类和持久化格式，未验证颜色转换数值、
带这些分支的 ArcMap 工程及 QGIS 渲染效果。

## 三、SimpleLineSymbol

CLSID `{7914E5F9-C892-11D0-8BB6-080009EE4E41}`；IPersistStream 虚表
`0x6ec15498`（COL 偏移 212，cdOffset=4）；Load thunk `0x6ebbda20` → 实体
`0x6ebbced0`；Save `0x6ebbd9f0` → `0x6ebbcfc0`；GetClassID `0x6ebbd090`
（写 CLSID 立即数，esri.clsid 声明互证）。

| # | 字段 | 原语 | 内存偏移 | 证据 |
| - | ---- | ---- | -------- | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 `0x80004005` | — | 实体 `0x6ebbced0` |
| ② | LoadObject（IColor `{20CD40B0-…}`，`DAT_6ec0b4f4`） | 20 字节头 + 体 | this−0x2c | 同上 |
| — | `FUN_6eb406f0` 返回值 | 不读流（前轮已证） | this−0xc（bool） | 同上 |
| ③ | double（宽度候选） | 8 字节 | this−0x24 | 同上 |
| ④ | int32（Style） | 4 字节 | this−0x28 | 同上 |
| ⑤⑥ | int32 ×2 | 4×2 字节 | this−0x7c / this−0x74 | 同上 |

- Save 恒写版本 1（`DAT_6ec0b250`）+ `SaveObject(this−0x2c)` + ③④⑤⑥，
  读写对称（**确定**）。

## 四、SimpleFillSymbol

CLSID `{7914E603-C892-11D0-8BB6-080009EE4E41}`；虚表 `0x6ec152ac`（偏移
212）；Load `0x6ebbc650` → `0x6ebbb4e0`；Save `0x6ebbc6c0` → `0x6ebbb5e0`；
GetClassID `0x6ebbb6a0`。

| # | 字段 | 原语 | 内存偏移 | 证据 |
| - | ---- | ---- | -------- | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | 实体 `0x6ebbb4e0` |
| ② | LoadObject（ISymbol `{F3435802-…}`，`DAT_6ec0ca2c`；轮廓线符号候选） | 20 字节头 + 体 | this−0x24（Save 槽） | 同上；Load 目标被 `FUN_6eb32c80` 遮蔽，槽归属以 Save `SaveObject(−0x24)` 序印证 |
| ③ | LoadObject（IColor `DAT_6ec0b4f4`；填充色候选） | 20 字节头 + 体 | this−0x28（Save 槽，同上印证） | 同上 |
| — | `FUN_6eb406f0` | 不读流 | this−0x8（bool） | 同上 |
| ④ | int32（ROP2） | 4 字节 | this−0x7c | 同上 |
| ⑤⑥ | int32 ×2 | 4×2 字节 | this−0x74 / this−0xc | 同上 |

- Save 恒写版本 1（`DAT_6ec0b254`）+ SaveObject ×2 + int32 ×3，对称
  （**确定**）。

## 五、MarkerLineSymbol

CLSID `{7914E5FD-C892-11D0-8BB6-080009EE4E41}`；虚表 `0x6ec0eca0`（偏移
8588）；Load `0x6eb636a0` → `0x6eb62810`；Save `0x6eb63630` → `0x6eb629e0`；
GetClassID `0x6eb61410`。

| # | 字段 | 原语 | 内存偏移 | 版本门 | 证据 |
| - | ---- | ---- | -------- | ------ | ---- |
| ① | 版本 short | 2 字节，`2 < ver` 拒绝 | — | — | 实体 `0x6eb62810` |
| ② | byte | 1 字节 | this−0x20d8 | — | 同上 |
| ③ | double | 8 字节 | this−0x20d4 | — | 同上 |
| ④ | LoadObject（IMarkerSymbol `{E6BDAA7C-…}`，`DAT_6ec0ca3c`；接口名经 docs/arcmap-10.1-map-object.md IID 表） | 20 字节头 + 体 | this−0x20e0（Save 槽） | — | 同上 |
| — | `FUN_6eb68fc0` | 不读流（反编译无 AfStreamRead，仅释放/重建辅助） | — | — | 同上 |
| ⑤ | LoadObject（`{7914E5F4-…}`，ITemplate 候选） | 20 字节头 + 体 | this−0x20cc（Save 槽） | — | 同上 |
| ⑥ | LoadObject（`{533D88F0-…}`，ILineDecoration 候选） | 20 字节头 + 体 | this−0x20c8（Save 槽） | — | 同上 |
| ⑦⑧ | int32 ×2 | 4×2 字节 | this−0x2134 / this−0x212c | — | 同上 |
| ⑨ | byte | 1 字节 | this−0x20ac | — | 同上 |
| ⑩ | double | 8 字节 | this−0x20a4 | — | 同上 |
| ⑪⑫⑬ | int32 ×2 + double | 4+4+8 字节 | this−0x2094 / −0x2090 / −0x208c | ≥2 | 同上 |

- Save 恒写版本 **2**（`DAT_6ec0b2e0`，含 ⑪–⑬），对称（**确定**）。

## 六、CartographicLineSymbol

CLSID `{7914E5FB-C892-11D0-8BB6-080009EE4E41}`；虚表 `0x6ec11ca8`（偏移
4436）；Load `0x6eb99e80` → `0x6eb99140`；Save `0x6eb99e00` → `0x6eb99330`；
GetClassID `0x6eb99100`。

| # | 字段 | 原语 | 内存偏移 | 证据 |
| - | ---- | ---- | -------- | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | 实体 `0x6eb99140` |
| ②③ | int32 ×2 | 4×2 字节 | this−0x10a8 / −0x10a4 | 同上 |
| ④ | double | 8 字节 | this−0x109c | 同上 |
| ⑤ | byte | 1 字节 | this−0x1094 | 同上 |
| ⑥ | double | 8 字节 | this−0x108c | 同上 |
| ⑦ | LoadObject（IColor） | 20 字节头 + 体 | this−0x10ac（Save 槽） | 同上 |
| — | `FUN_6eb406f0` | 不读流 | this−0x104c（bool） | 同上 |
| ⑧⑨ | LoadObject（ITemplate 候选 / ILineDecoration 候选） | 20 字节头 + 体 | this−0x1084 / −0x107c（Save 槽） | 同上 |
| ⑩⑪ | int32 ×2 | 4×2 字节 | this−0x10fc / −0x10f4 | 同上 |
| ⑫ | byte | 1 字节 | this−0x1060 | 同上 |
| ⑬⑭ | double ×2 | 8×2 字节 | this−0x105c / −0x1054 | 同上 |

- Save 恒写版本 1（`DAT_6ec0b27c`），对称（**确定**）。

## 七、HashLineSymbol

CLSID `{7914E5FC-C892-11D0-8BB6-080009EE4E41}`；虚表 `0x6ec0e0b8`（偏移
8660）；Load `0x6eb56f30` → `0x6eb554a0`；Save `0x6eb56e90` → `0x6eb556d0`；
GetClassID `0x6eb53c30`。

| # | 字段 | 原语 | 内存偏移 | 证据 |
| - | ---- | ---- | -------- | ---- |
| ① | 版本 short | 2 字节，`1 < ver` 拒绝 | — | 实体 `0x6eb554a0` |
| ② | double | 8 字节 | this−0x2124 | 同上 |
| ③④ | int32 ×2 | 4×2 字节 | this−0x2118 / −0x2114 | 同上 |
| ⑤ | double | 8 字节 | this−0x2104 | 同上 |
| ⑥ | byte | 1 字节 | this−0x20fc | 同上 |
| ⑦ | double | 8 字节 | this−0x20f4 | 同上 |
| ⑧ | LoadObject（ISymbol `{F3435802-…}`，`DAT_6ec0ca2c`） | 20 字节头 + 体 | this−0x20e4（Save 槽） | 同上 |
| ⑨ | LoadObject（IColor） | 20 字节头 + 体 | this−0x211c（Save 槽） | 同上 |
| — | `FUN_6eb406f0` | 不读流 | this−0x2094（bool） | 同上 |
| ⑩⑪ | LoadObject（ITemplate 候选 / ILineDecoration 候选） | 20 字节头 + 体 | this−0x20ec / −0x20e8（Save 槽） | 同上 |
| ⑫⑬ | int32 ×2 | 4×2 字节 | this−0x217c / −0x2174 | 同上 |
| ⑭ | byte | 1 字节 | this−0x20a4 | 同上 |
| ⑮⑯ | double ×2 | 8×2 字节 | this−0x209c / −0x210c | 同上 |

- Save 恒写版本 1（`DAT_6ec0b2f4`），SaveObject 序（−0x20e4/−0x211c/
  −0x20ec/−0x20e8）与 Load 四条目对位（**确定**）。

## 实现与测试

- `src/objects/display_color.rs`（接线轮自 src 根级移入）：共享核心读取器
  `read_core_color_body_10_1`、`read_cmyk_color_body_10_1`（版本 0..=4 全
  分支如实覆盖）与五类颜色槽位分派 `read_color_slot_10_1`；RgbColor 体读
  取器 `read_rgb_color_body_10_1` 接线轮自 `feature_layer_tail` 移入本模块
  （消除 objects→layers 依赖倒置）。
- `src/objects/display_symbol.rs`（接线轮自 src 根级移入）：五类符号体读
  取器与符号槽位分派 `read_display_symbol_slot_10_1`（嵌套深度限额 16 为
  防栈溢出的读取器自身限额，非原生限制）；SimpleMarkerSymbol 体读取器接
  线轮自 `feature_layer_tail` 移入本模块。ITemplate/ILineDecoration 候选槽
  新对象（coclass 体未闭合）为停止点并回退到槽位起点。
- 版本 short 一律按原生有符号比较设上限并拒绝负值位模式（较原生更严，
  与既有读取器一致）；未知字节原样保留（含取补字节的流内位模式）、截断
  与非法长度明确报错、失败游标与登记表不推进（trial 副本整体提交）。
- 测试：tests/display_color.rs 8 项、tests/display_symbol.rs 12 项；集中
  健壮性清单 tests/robustness.rs 增至 **37 个入口**（新增 9 个：共享颜色
  体、CmykColor 体、颜色槽位、五个符号体、符号槽位），覆盖逐字节截断、
  失败游标不变与重读一致、限额与版本拒绝。`cargo fmt --check` 与
  `cargo test` 全过（27 个测试目标，338 项 + 1 项默认忽略）。
- **本轮未接入** `parse` 命令、中间模型与任何既有分派链；`feature_layer_tail.rs`
  本轮未改动（接线轮状态见下节）。

## 接线轮（2026-11-15）

研究结论无改动；本节只记录接入点落位与目录修正。

- 目录分层修正：两模块自 `src/` 根级移入 `src/objects/`；`read_rgb_color_body_10_1`
  及 `RGB_COLOR_CLASS_ID` 自 `feature_layer_tail.rs` 移入
  `src/objects/display_color.rs`，SimpleMarkerSymbol 体读取器及其类标识同
  步移入 `src/objects/display_symbol.rs`（否则移入 objects 后仍存在
  objects→layers 依赖倒置）——原「发现的既有问题」归属文件随之变为
  `src/objects/display_symbol.rs`（该 key 阴影问题已由提交 954794d 修复）。
  两常量在 `feature_layer_tail` 保留 `pub use` 重导出，调用方与测试同步更
  新到新路径。
- 按本记录「建议接入点」接线：`feature_layer_tail` 的 SimpleRenderer 与
  LegendClass 的 ISymbol 槽改调 `read_display_symbol_slot_10_1`（未知符号
  类维持停止回退语义，新增 `SymbolNested` 停止变体透传嵌套停止）；SMS 双
  IColor 槽、后继字段段 IColor 槽改调 `read_color_slot_10_1`（五类闭合颜
  色整体解析，未知类维持 `ColorUnsupported`/`ColorUnsupported` 停止）；
  TextSymbol 的 ISymbol #2 槽改调符号分派（样本 {7914E603} = SimpleFillSymbol，
  体解析后 TextSymbol 推进到 IFontDisp 槽）。SMS 体读取器签名新增
  `max_bytes` 参数（CmykColor 串分支限额转发）。
- robustness 集中清单 37 → **48 个入口**（新增 RgbColor 体、SMS 体、
  TextSymbol 体三个直读入口）。样本解析停止点不变（0xafe，见
  featurelayer-tail 接线轮）。

## 建议接入点

- `feature_layer_tail::read_simple_renderer_body_10_1` 的 ISymbol 槽
  （`SymbolUnsupported` 停止点）与 `read_legend_class_body_10_1` 的 ISymbol
  槽（`LegendClassStop10_1::SymbolUnsupported`）可改调
  `display_symbol::read_display_symbol_slot_10_1`；
- `feature_layer_tail::read_simple_marker_symbol_body_10_1` 的两个 IColor
  槽（`ColorUnsupported`/`OutlineColorUnsupported` 停止点）可改调
  `display_color::read_color_slot_10_1`；
- 渲染器体内其余符号槽/颜色槽（未来闭合的渲染器）同样经这两个分派入口。

## 发现的既有问题（归属 feature_layer_tail.rs 所有者）

- `read_simple_marker_symbol_body_10_1` 首色槽 `ColorUnsupported` 停止路径
  中，`SimpleMarkerSymbolPrefix10_1.key` 被匹配臂解构的 **颜色条目键** 阴影
  （应为 SMS 自身键）；本模块嵌套测试（tests/display_symbol.rs
  `sms_stop_propagates_as_nested_incomplete`）暴露。该文件本轮不动，修复
  建议由其所有者执行（停止路径改用独立命名的解构变量）。

## 未解决事项（开放项）

- **无字节佐证**：本轮 10 类全部无样本实例；读取器仅可用合成输入验证，
  不得声称样本验证。
- ITemplate `{7914E5F4}` / ILineDecoration `{533D88F0}` 接口名未定名（本
  机无 esriDisplay 类型库，仅按 esri.clsid 同族 coclass Template
  `{41093A71}`、LineDecoration `{533D88F5}` 与符号属性面推断）；两 coclass
  的对象体未闭合，槽内新对象一律停止。
- 颜色族语义候选：共享核心两个版本 short 的独立含义、3 个 double 的分量
  归属（HSV/HLS）、4 字节分支的 packed RGB 位序与 bit25 可见性标志、
  `this−8`/`this−7` 两字节语义、CmykColor 版本 ≥2 的 byte/String/short
  字段语义、⑦⑧ 与核心尾字节同槽的关系。
- 符号族语义候选：各 int32/double/byte 业务命名（宽度/样式按符号学惯例
  推断）；`FUN_6eb406f0`/`FUN_6eb68fc0` 副作用仅确认不读流；三个 Save 的
  `if (param_3 != 0) { *(chain) = 0 }` 写入链目标未解析（不影响流字节）。
- 同族未闭合符号（新对象仍为停止点）：MultiLayerLineSymbol
  `{7914E5FA}`、MultiLayerMarkerSymbol `{7914E5FF}`、CharacterMarkerSymbol
  `{7914E600}`、PictureMarkerSymbol `{7914E602}`、ArrowMarkerSymbol
  `{88539431}`、PictureLineSymbol `{22C8C5A1}`、LineFillSymbol
  `{7914E606}`、MarkerFillSymbol `{7914E608}`、GradientFillSymbol
  `{7914E609}`、DotDensityFillSymbol `{9A1EBA10}`、TextSymbol 及标注/
  Callout 族等（esri.clsid DisplayCore 全表 73 类中其余条目）。
- 全部结论为静态反编译观察，未经 ArcMap 10.1 运行验证；样本对位无从谈起
  （无实例），人工目视验收未做。

## 颜色属性与流字段

DisplayCore.dll 10.1.0.3035 的 RgbColor 在对象 +0x1c 安装 IRgbColor
虚表 0x6ec0c69c。esriDisplay 10.1 类型库的 IColor（20CD40B0-8F3D-11D0-8590-0800091A2A72）
将 +0x0c 命名为 RGB setter，将 +0x24 命名为 SetCIELAB。两个跳板
0x6eb3dbd0、0x6eb34fd0 分别落到 0x6eb3d690、0x6eb34170，与共享
Load 0x6eb35310 从内部虚表 +0x1c、+0x34 调用的实体一致。
零标志的三个 double 是 CIELAB 的 L*、a*、b*。非零标志的 4 字节
走 RGB setter，低三字节依次为红、绿、蓝，由 IRgbColor 三个 getter
0x6eb3d7e0、0x6eb3d830、0x6eb3d880 的地址与 setter 写入位置对位。
bit 25 取反后写到对象 +0x18，随后流尾的独立字节覆盖同一成员。

IColor 的 UseWindowsDithering 和 Transparency 分别由 getter
0x6eb36960、0x6eb3d3d0 读取完整对象 +0x18、+0x19。核心 Load
0x6eb3542d、0x6eb35442 指向同两处，末字节在 0x6eb35454 取
255 减去流内字节。Rust 保留原始编码并提供 Transparency 属性值。
CMYK v3 缺少该字段，旧版核心和 v4 均可恢复。

补充（2026-12-19）：流内字节与不透明度的方向由构造函数对位确定。
HlsColor 构造 0x6eb361f0、HsvColor 构造 0x6eb36990 以及 RgbColor 构造
0x6eb3d400 均把完整对象 +0x19 初始化为 0xff；一个新建颜色（未设置过
透明度）在界面上是可见的，因此 +0x19 的 0xff 表示完全不透明，而不是
Esri 属性名所暗示的「255 = 全透明」。核心 Load 把流内字节按 0xff − wire
存入同一成员，所以流内字节是透明度（0 = 不透明），存储值 +0x19 是不
透明度。中间模型的 `alpha` 采用存储值语义：`alpha = 255 − wire`。仓库
参考样本中可见符号的流内透明字节为 0，换算 alpha = 255，与该方向一致；
这一结论仅来自静态构造/Load 对位与样本观察，未在 ArcMap 10.1 中运行验证。

CmykColor QI 0x6eb343c0 从 0x6ec0b874 比较 IPostScriptColor
（6060613E-1233-11D3-9F45-00C04F6BC709），返回完整对象 +0x20，
虚表 0x6ec0b7e4。Overprint 和 SpotColor 位于接口 +0x0c、
+0x0d（setter 0x6eb34740、0x6eb34790），SpotDescription 和
SpotPercentage 位于 +0x10、+0x14（setter 0x6eb347e0、0x6eb34800）。
这四项对应 Load 指针 −0x10、−0xf、−0xc、−8。v3 起 CMYK
四字节按 C、M、Y、K 排列；ICmykColor getter 0x6eb34620、
0x6eb34670、0x6eb346c0、0x6eb34710 读取同一段连续内存。
字节序的完整证据链、DisplayLib `CmykToRgb` 公式与旧版核心分支见下文
「CmykColor 字节序与 RGB 换算（2026-12-26）」。

实体 0x6eb3d8dc、核心 0x6eb3534a、CMYK 0x6eb3487c 的版本上限均为
有符号 jg，CMYK 的字段版本门同样使用有符号分支。合成测试覆盖负版本
和流尾边界。渲染结果尚未在 ArcMap 或 QGIS 人工对照。

## 简单点线面符号的显示属性

用 esriDisplay 10.1 类型库的成员槽对照 DisplayCore.dll 10.1.0.3035
的三个具体符号。SimpleLineSymbol、SimpleFillSymbol 和 SimpleMarkerSymbol
的专用接口均位于完整对象 +0x98，持久化视图分别位于 +0xd4、+0xd4、
+0x124。公共 ISymbol 在 +0x18，ROP2 getter 0x6eb3dc70 经过导入表
0x6ec0a640 调用 DisplayLib 的 Symbol::get_ROP2（0x6ed95300），读取
接口 +0x40。MapLevel 接口位于完整对象 +0x24，DisplayLib 导出
0x6ed954b0 读取接口 +0x3c。两属性对应完整对象 +0x58、+0x60。

| 对象 | 持久化成员与属性 | 专用访问器证据 |
|---|---|---|
| 简单线 | −0x24 Width，−0x28 Style，−0x7c ROP2，−0x74 MapLevel | 虚表 0x6ec15424；0x6ebbcc30 取 +0x18 的存储宽度并委派换算，0x6ebbcb80 取 +0x14 的样式 |
| 简单面 | 三个 int32 依次为 ROP2、MapLevel、Style | 虚表 0x6ec15224；0x6ebbafc0 取接口 +0x30，即完整对象 +0xc8，对位 Save 0x6ebbb5e0 的末项 −0xc |
| 简单点 | Size 后的三个 int32 为 Style、ROP2、MapLevel；三个 double 为 Angle、XOffset、YOffset | 虚表 0x6ec15654；Style getter 0x6eb38ad0 读 +0x1c；角度与偏移读取入口 0x6eb5d280、0x6eb5d310、0x6ebbe3f0 |
| 简单点轮廓 | Outline、OutlineSize、OutlineColor | getter 0x6ebbe1a0、0x6ebbe200、0x6ebbe160 对位 +0x48、+0x40、+0x4c |

解析器保留原始枚举、宽度和偏移。构造面符号用互异的 13、42、3
分别验证 ROP2、MapLevel、Style；地图界面中的显示效果尚未人工验证。

## 制图线、刻线与标记线的属性

DisplayCore.dll 10.1.0.3035 的 RTTI 给出下列完整对象内偏移。
用 esriDisplay 10.1 的 ICartographicLineSymbol 和 ILineProperties 成员槽
取 getter 的 this 相对地址，再对照本页各类 Save 的成员地址。
下表的偏移以十六进制表示。

| 类型 | 持久化视图 | ICartographicLineSymbol | ILineProperties |
|---|---:|---|---|
| CartographicLineSymbol | 1154 | +98，虚表 6ec11bfc | +9c，虚表 6ec11c34 |
| HashLineSymbol | 21d4 | +9c，虚表 6ec0e00c | +a0，虚表 6ec0e044 |
| MarkerLineSymbol | 218c | +9c，虚表 6ec0ebf4 | +a0，虚表 6ec0ec2c |

| 流内字段，按 Save 顺序 | 属性顺序 |
|---|---|
| 制图线颜色之前 | Cap、Join、Width、Flip、Offset |
| 制图线装饰之后 | ROP2、MapLevel、DecorationOnTop、LineStartOffset、MiterLimit |
| 刻线符号槽之前 | Angle、Cap、Join、Width、Flip、Offset |
| 刻线装饰之后 | ROP2、MapLevel、DecorationOnTop、LineStartOffset、MiterLimit |
| 标记线标记槽之前 | Flip、Offset |
| 标记线装饰之后 | ROP2、MapLevel、DecorationOnTop、LineStartOffset；v2 追加 Cap、Join、MiterLimit |

例如制图线 Cap、Join、MiterLimit 分别由 6ebbcb80、6ebead30、6eb984e0
读取接口 +14、+18、+68。刻线的对应入口是 6eb54570、6eb545d0、
6eb54600，标记线是 6eb61c90、6eb61cf0、6eb61d50。制图线的
Flip、Offset、LineStartOffset、DecorationOnTop 由 6eb986d0、6eb54600、
6eb98760、6eb98670 读取接口 +24、+2c、+5c、+58。位置和宽度
getter 会委派单位换算，解析器保存流内的 double。公共 ROP2、MapLevel
沿用前节的 DisplayLib 导出。刻线的 HashSymbol getter 6eb54500 读取
IHashLineSymbol +58；标记线的 MarkerSymbol getter 6eb63db0 读取
IMarkerLineSymbol +14。两种符号槽都已接入完整符号分派。

构造测试将 MultiLayerLineSymbol 放在刻线槽内，核对键登记、深度耗尽时回滚
和后继标量边界。目标软件显示结果尚未人工核对。

### 简单点符号的 RotateWithTransform

同版 DisplayCore.dll 的 SimpleMarkerSymbol Load 在
`0x6ebbf145` 对 v2 起启用末尾 short；`0x6ebbf154` 将值
读入持久化视图 `−0xb4`。该视图在完整对象 `+0x124`，
因此字段对应完整对象 `+0x70`。这个偏移与 DisplayLib 的
Symbol 基类 RotateWithTransform 访问器相同，见
[公共访问器取证](mxd-terra-next-display.md#第-218-行补充rotatewithtransform-的属性和默认值2026-11-17)。
Save 在 `0x6ebbf2e5` 取得同一成员的地址并写出。

成功 Load 在 `0x6ebbf169` 调用
`Symbol::GetDefaultRotateWithTransformValue(-1)`，
再于 `0x6ebbf16f` 覆盖内存值。Rust 保留存盘 short，
通过 `stored_rotate_with_transform()` 区分字段缺省和存盘开关值。
构造用例验证 v1 缺省、v2 非零。真实目标软件中的用户配置与
旋转行为仍待人工验证。

## CmykColor 字节序与 RGB 换算（2026-12-26）

文件身份：DisplayCore.dll 与 DisplayLib.dll 均为 10.1.0.3035
（`binaries/manifest.json`；DisplayCore SHA-256
`9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`，
DisplayLib `e16c4c2610f20896005cf7ae56965dd60a61530b27daa3d566682f6ac11982c6`）。
方法：既有反编译 `DisplayCore/6eb34590.c`、`6eb34540.c`、`6eb34510.c`、
`6eb34620.c` 与 DisplayLib `6ed7a100.c`、`6ed79de0.c`，并用 objdump
复核 `.rdata` 虚表、`.text` 指令与常量；类型库名称和帮助串取自
`temp/luna-next-20261118/display-msft.txt`。全部为静态证据。

### 字节序：流内 4 字节依次为 C、M、Y、K

1. Load `0x6eb34850` 在版本 ≥3 时把 4 字节读到 `this−0x14`；`this` 是
   IPersistStream 子对象（COL 偏移 60，即完整对象 +0x3c），目标是完整
   对象 +0x28。
2. 构造函数 `0x6eb34244`：`+0x0` 虚表 `0x6ec0b704`、`+0x1c` 虚表
   `0x6ec0b784`、`+0x20` 虚表 `0x6ec0b7e4`（IPostScriptColor），并把
   `+0x19` 置 `0xff`（不透明度默认完全不透明）。
3. QI `0x6eb343c0`：`0x6ec0b864` 处的 IID `{20CD40B2-8F3D-11D0-8590-0800091A2A72}`
   （ICmykColor，类型库 Name 19）返回 `this+0x1c`，即虚表 `0x6ec0b784`；
   IColor（`0x6ec0b4f4` 处 `{20CD40B0-…}`）同样返回 +0x1c。
4. 该虚表的四个属性 put/get 对（接口基址 = 完整对象 +0x1c）：

   | 槽 | put | get | 读写接口偏移 | 类型库属性 |
   | --- | --- | --- | --- | --- |
   | +0x3c / +0x40 | 0x6eb34600 | 0x6eb34620 | +0xc | Cyan |
   | +0x44 / +0x48 | 0x6eb34650 | 0x6eb34670 | +0xd | Magenta |
   | +0x4c / +0x50 | 0x6eb346a0 | 0x6eb346c0 | +0xe | Yellow |
   | +0x54 / +0x58 | 0x6eb346f0 | 0x6eb34710 | +0xf | Black |

   即完整对象 +0x28..+0x2b 依次为 Cyan、Magenta、Yellow、Black。类型库
   Name 20–23 的顺序相同；帮助串（31008–31020 行）写「0-255」。
5. `put_CMYK` `0x6eb34590`（主虚表 `0x6ec0b704` 槽 +0x24）：long 的
   bit31..24 → +0x28、bit23..16 → +0x29、bit15..8 → +0x2a、bit7..0 →
   +0x2b，与 getter 对位一致。
6. 流内 4 字节按小端读成 u32 后，低字节即 C。Rust 的
   `CmykColorBody10_1::cmyk_components()` 据此返回 `[C, M, Y, K]`。

### 换算：DisplayLib `CmykToRgb` `0x6ed7a100`

DisplayCore 导入 `?CmykToRgb@@YAKAAUCMYKCOLOR@@@Z`；`IColor::get_RGB`
（主虚表 +0x20，`0x6eb34540`）调 `CmykToRgb(this+0x28)`，再按对象 +0x18
置位（`| 0x2000000`）或清除（`& 0xfdffffff`）bit25。投影只取低三字节。

分量均先取 `(byte)`；常量 `DAT_6edb6550`=100.0、`DAT_6edb93a0`=1.0、
`DAT_6edb93c0`=0.5、`DAT_6edb93d0`=255.0：

- C=M=Y=0（灰阶特例）：`gray = 0xff − trunc(K/100·255 + 0.5)`（负分支对
  字节输入不可达），三通道同值，**无 clamp**，按 u32 回绕后取低字节。
- 否则：对每个分量 X∈{C,M,Y}，`d = (1 − (X+K)/100)·255`；`d ≥ 0` 时
  `trunc(d+0.5)`，`d < 0` 时 `trunc(d−0.5)`；再 clamp 到 [0,255]。
- 返回 `(B|0x200)<<16 | G<<8 | R`。

结论：朴素减色相加 `(1 − (X+K)/100)`，无 ICC、无黑版补偿，不是
`(1−X)(1−K)` 乘法模型。分量按 0–100 百分比处理，与类型库帮助串的
0–255 不一致，以实现为准；字节值 >100 时灰阶分支回绕（K=255 → 117）。
参考值（`cmyk_to_rgb` 测试）：(100,0,0,0)→(0,255,255)、
(0,0,0,100)→(0,0,0)、(50,25,0,10)→(102,166,230)、
(0,0,0,10)→229（通式为 230）、(0,0,0,255)→117。

### 旧版（版本 ≤2）核心分支

版本 ≤2 的 CmykColor 以共享 Color 核心收尾。核心经主虚表 `0x6ec0b704`
槽 +0x1c 调 `put_RGB` `0x6eb34510` → `RgbToCmyk(rgb, true)`（DisplayLib
`0x6ed79de0`）存 +0x28 并置 `+0x18 = ~(rgb>>25)&1`；槽 +0x34 调
`SetCIELAB` `0x6eb34170` → `0x6eb35130` → Lab→RGB（`FUN_6eb7de60`）→
再 `put_RGB`。

`0x6ed79de0` 的机器码（objdump，DisplayLib 10.1.0.3035）确认：
`DAT_6edb6558` 读出为 `0x3fd9191919191919`（100/255），`DAT_6edb93c0` =
0.5，取整为 `addsd 0.5` 后 `cvttsd2si`（向零截断，即四舍五入）；第二参数
`bool` 在函数体内未被引用（只访问 `0x8(%ebp)`，即第一参数），已恢复调用点
恒传 `true`，对结果无影响。灰阶判定为 `R == G && R == B`；灰阶时
K = 100 − round(R·100/255)、C=M=Y=0，非灰时 C/M/Y =
100 − round(分量·100/255)、K=0。

因此 ArcMap 对旧版 CmykColor 的显示为 `CmykToRgb(RgbToCmyk(wire))`，与
直接投影流内 packed/CIELAB 可能有 ±1–2 的量化差（灰 R=128 → ArcMap
127，直接投影 128）。投影已模拟该往返：先按 packed/CIELAB 得到 RGB，再
经 `rgb_to_cmyk` → `cmyk_to_rgb`（`color.rs` 的
`legacy_cmyk_roundtrip`）；测试按 ±2 上限断言（取样实测最大 1）。未在
ArcMap 10.1 / QGIS 目视验证。

### 透明度与实现

- v3 没有透明度字段 → 构造默认 +0x19=0xff → alpha 255；v4 为
  `255 − complement_byte_raw`；v≤2 取核心补码字节
  （`ColorBody10_1::transparency()` 已有）。
- 实现：`src/objects/display_color.rs` 的
  `CmykColorBody10_1::cmyk_components`、`src/mapping/style_projection/color.rs`
  的 `cmyk_to_rgb` / `project_color_body`。测试：
  `tests/display/display_color.rs`、`tests/output/style_projection_color.rs`。

### 边界

- 仓库参考样本无 CmykColor 实例；字节序与换算只有静态证据，没有样本
  字节或运行取证佐证。
- 未在 ArcMap 10.1 / QGIS 中人工验证。
- `IColor.RGB` 的 bit25 标志与 UseWindowsDithering 的显示效果未投影。
- 字节值 >100 不在类型库 0–100 契约内，Rust 按原生回绕/clamp 处理并
  保留，不另加诊断。
