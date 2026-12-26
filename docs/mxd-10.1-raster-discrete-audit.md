# ArcMap 10.1 栅格离散颜色渲染器与图层透明度审计

> **2026-12-26 复核修正**：初版 §1.1–1.2 漏计了 `ILayerEffects` 的 `SupportsInteractive` 槽 6/7，导致虚表偏移错位 2 槽；本文已按 `esriCarto.tlb` TypeInfo `[96]`（`ILayerEffects`）与 TypeInfo `[31]`（`IRasterDisplayProps`）复核修正。

## 证据来源与映像身份

本次审计直接针对已核验的 Desktop 10.1.0.3035（x86）提取映像，使用 `objdump -d -M intel` 与 Python 只读脚本完成，未做 ArcMap 10.1 运行取证。

| 文件 | ImageBase | SHA-256 |
| --- | --- | --- |
| `temp/fl-envelope/desktop/RasterLayer.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A` | `0x7c710000` | `9262bc1a05d4ca4cf65613682d3ade93b70c0112cf1caf3e21ea1b168f359de6` |
| `temp/fl-envelope/desktop/RasterRenderer.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A` | `0x7c960000` | `cc56825cdf91d4b5aed88d0f766ee253ad30000c3079c40a21a2e9e6c6ce1390` |
| `temp/raster-renderer-101/esriCarto.tlb` | — | MSFT TLB（TypeInfo 20/31/51/74/96/747/929） |

## 1. 栅格图层全局透明度、对比度与亮度（`ILayerEffects` → `IRasterDisplayProps`）持久化位置

### 1.1 `esriCarto.tlb` 与 `RasterLayer.dll` 接口对位

关键 IID：
- `ILayerEffects`（TypeInfo `[96]`，11 个方法）：`{09998199-1FB8-11D3-AB4E-000000000000}`，位于 `RasterLayer.dll` `.rdata` 文件偏移 `0x57f10`（VA `0x7c769110`）。
- `IRasterDisplayProps`（TypeInfo `[31]`，8 个方法）：`{A6A46058-92F3-11D3-ABA5-0008C73FCA1C}`，位于 `RasterLayer.dll` VA `0x7c769470`（`.rdata` 文件偏移 `0x58270`）；`RasterRenderer.dll` 文件偏移 `0x51c00` 亦包含此 IID。
  - `+0x0c` / `+0x10`（slot 3/4）：`put_ContrastValue` / `get_ContrastValue`（`int`）
  - `+0x14` / `+0x18`（slot 5/6）：`put_BrightnessValue` / `get_BrightnessValue`（`int`）
  - `+0x1c` / `+0x20`（slot 7/8）：`put_TransparencyValue` / `get_TransparencyValue`（`int`）
  - `+0x24` / `+0x28`（slot 9/10）：`get_NoDataColor` / `put_NoDataColor`
- （排除：`IRasterShader` `{9F65C176-D25C-4E7D-90C7-53ABE7910BA6}` TypeInfo `[747]` 含 `Brightness/Contrast/Gamma`，并非 `RasterLayer::Load` `0x7c73cdfc` 查询的接口。）

在 `RasterLayer` 主 `QueryInterface` `0x7c73aaa0` 中，`0x7c73acb3` 对 `ILayerEffects` 返回完整对象 `+0xb0`。构造函数 `0x7c736a68` 在 `[obj+0xb0]` 安装虚表 `0x7c76c360`。设 `IPersistStream` 子对象为 `ebx = obj + 0x9c`，则 `ILayerEffects = ebx + 0x14`。

| 虚表槽（`0x7c76c360`） | `ILayerEffects` 方法 | 函数 VA | 字段（相对 `ebx`） | 对应持久化位置 | 转发到 `IRasterDisplayProps` |
| --- | --- | --- | --- | --- | --- |
| 3–5 (`+0x0c..+0x14`) | `SupportsTransparency/Brightness/Contrast` | `0x7c73fb70` | — | — | — |
| 6/7 (`+0x18/+0x1c`) | `put/get_SupportsInteractive` | `0x7c73eb40`/`0x7c73eb10` | `WORD [ebx+0xfc]` | RasterIO **`tag 37`**（`0x25`） | —（**不是透明度**） |
| 8/9 (`+0x20/+0x24`) | `get/put_Transparency` | `0x7c73eb70`/`0x7c73eba0` | `DWORD [ebx+0xf4]` | **`long_f4`**（无版本门 `int32`） | `+0x1c` `put_TransparencyValue` |
| 10/11 (`+0x28/+0x2c`) | `get/put_Contrast` | `0x7c73ec20`/`0x7c73ec50` | `WORD [ebx+0xf8]` | RasterIO **`tag 35`**（`0x23`） | `+0x0c` `put_ContrastValue` |
| 12/13 (`+0x30/+0x34`) | `get/put_Brightness` | `0x7c73ecd0`/`0x7c73ed00` | `WORD [ebx+0xfa]` | RasterIO **`tag 36`**（`0x24`） | `+0x14` `put_BrightnessValue` |

### 1.2 `RasterLayer::Load` / `Save` 持久化位置与覆盖关系

| 字段 | 类型 | 位置 / 版本门 | `Load` (`0x7c73bd40`) | `Save` (`0x7c73d0a0`) | 缺省回退 |
| --- | --- | --- | --- | --- | --- |
| `ILayerEffects::Transparency` | `int32` | 渲染器 + `double×2` 之后，无版本门 | `0x7c73bf2b..0x7c73bf35` (`[ebx+0xf4]`) | `0x7c73d234..0x7c73d23c` | 无（始终覆盖渲染器值） |
| `ILayerEffects::Contrast` | `short` | RasterIO tag `35` (`0x23`) | `0x7c73c5bb..0x7c73c5c8` (`[ebx+0xf8]`) | `0x7c73d7b4..0x7c73d7c2` | 缺失时 `get_ContrastValue` (`+0x10`) 回填 |
| `ILayerEffects::Brightness` | `short` | RasterIO tag `36` (`0x24`) | `0x7c73c5fd..0x7c73c606` (`[ebx+0xfa]`) | `0x7c73d7cf..0x7c73d7d9` | 缺失时 `get_BrightnessValue` (`+0x18`) 回填 |
| `ILayerEffects::SupportsInteractive` | `short` | RasterIO tag `37` (`0x25`) | `0x7c73c63b..0x7c73c648` (`[ebx+0xfc]`) | `0x7c73d7e6..0x7c73d7f0` | 无 |

与渲染器共用体（v1 `Legacy[1..=3]` / v2+ tag 2/3/4）为**覆盖关系，不是叠加**：
- 渲染器共用体先加载（`0x7c98c3b0` v1 分支顺序读 4 个 int32）：`Legacy[1]` → `[esi+0x114]`（Brightness，`FUN_7c98f660` 中每单位 +2.55 级的加性平移）、`Legacy[2]` → `[esi+0x118]`（Contrast，控制斜率）、`Legacy[3]` → `[esi+0x110]`（传给 `[obj+0x68]` 虚表 `+0x1c`，不是透明度）。
- `RasterLayer::Load` 随后读取 `tag 35`/`tag 36`（缺失时从 `IRasterDisplayProps` 回填），最后在 `0x7c73ce09..0x7c73ce36` 无条件把 `[ebx+0xf4]`（`Transparency`）、`[ebx+0xfa]`（`Brightness`）、`[ebx+0xf8]`（`Contrast`）写回渲染器。

### 1.3 与仓库代码对位

`src/layers/raster_layer_tail.rs` **已读取全部四个字段**：
- `RasterLayerTail10_1::long_f4: i32` = `ILayerEffects::Transparency`
- `RasterLayerTail10_1::raster_io.shorts_35_to_37: [u16; 3]`：`[0]` = `Contrast`（tag 35）、`[1]` = `Brightness`（tag 36）、`[2]` = `SupportsInteractive`（tag 37）

## 2. 离散颜色渲染器字节序与 Draw 行为

### 2.1 持久化格式与字节序判定

`RasterRenderer.dll` 中 `DiscreteColorRenderer::Load`（`0x7c967c60`）与 `Save`（`0x7c967d70`）全部流字段如下：
1. `int32` 版本：Save 版本表 `0x7c9b1180` = `[-1,-1,-1,1]`；Load 在 `0x7c967ca2` 仅以有符号 `jg` 拒绝 `> 1`。
2. `int32` 颜色数量 `N`：`[ebx+0x188]` = `obj+0x1cc`。
3. `N × 4` 原始字节数组：`[ebx+0x184]` = `obj+0x1c8`，经 AfCore `0x7c9b0074`（Load）/ `0x7c9b007c`（Save）直接读写。
4. `AfCore String`：`[ebx+0x124]` = `obj+0x168`。
5. 带键 `IColorRamp`（`{BEB87091-C0B4-11D0-8379-080009B996CC}`）：`[ebx+0x128]` = `obj+0x16c`。
6. 共用体：`0x7c98c3b0` / `0x7c98c6b0`。

结论：**渲染器自身流内没有任何标志、版本分支或附加字段可以区分 `0xFFRRGGBB`（梯度路径）与 `0xAABBGGRR`（`IRasterColormap::RemappedColors` 路径）。** 仓库按梯度路径解码并诊断的做法是当前静态证据下的唯一保守解。

### 2.2 `Draw` 全像元类型索引、负值、浮点与 NoData 行为

`Draw`（`0x7c9683f0`）按输出字节数进入 4 字节路径（`0x7c9687b0` + `0x7c9663c0`）或 1 字节路径（`0x7c968940` + `0x7c9665c0`）。4 字节路径跳表 `0x7c968910` 覆盖 `rstPixelType` 0..10：

| 索引（0 基） | 4 字节路径入口 | 助手函数 | 读取指令 | 取模公式（`N = obj+0x1cc`） |
| --- | --- | --- | --- | --- |
| 0–3 | `0x7c9687f2` | `0x7c968bf0` | `movzx eax, BYTE PTR [src]` | `((v % N) + N) % N`（`idiv`） |
| 4 | `0x7c968814` | `0x7c968c70` | `movsx eax, BYTE PTR [src]` | `((v % N) + N) % N`（`idiv`） |
| 5 | `0x7c968858` | `0x7c968d80` | `movzx eax, WORD PTR [src]` | `((v % N) + N) % N`（`idiv`） |
| 6 | `0x7c968836` | `0x7c968cf0` | `movsx eax, WORD PTR [src]` | `((v % N) + N) % N`（`idiv`） |
| 7 | `0x7c96889d` | `0x7c968ea0` | `mov eax, DWORD PTR [src]` | `(u32 % N)`（无符号 `div`） |
| 8 | `0x7c96887a` | `0x7c968e10` | `mov eax, DWORD PTR [src]` | `((i32 % N) + N) % N`（`idiv`） |
| 9（float） | `0x7c9688c0` | `0x7c968f40` | `fld DWORD PTR [src]` | `fmod(v, N)` → `_ftol2_sse` → `((r % N) + N) % N` |
| 10（double） | `0x7c9688e3` | `0x7c968ff0` | `fld QWORD PTR [src]` | `fmod(v, N)` → `_ftol2_sse` → `((r % N) + N) % N` |

关键行为：
- **负值与超范围值**：全部整型与有限浮点都经欧几里得取模回绕至 `0..=N-1`，**既不截断也不映射到背景色槽 `N`**。
- **浮点 NaN / ±Inf**：`0x7c968f40` 与 `0x7c968ff0` **没有显式 `ucomisd`/`jp` 检查**，直接调用 `fmod`（`0x7c9aa45c`）和 `_ftol2_sse`（`0x7c9aa3b0`）。
- **背景色槽 `N` 与 NoData/掩码**：`0x7c968250` 在 `0x7c96836d..0x7c968383` 仅当 `N < 256` 时把背景色 `obj+0xcc`（乘 `obj+0x11c / 255`）写入 `lut[N]`，并将 `BYTE [obj+0xd0]` 设为 `N`。`0x7c9663c0` 在掩码/NoData 命中（`0x7c98f930` / `0x7c98f800`）时调 `0x7c961ac0` 用背景色覆写。正常有限像元不会落入槽 `N`。

## 3. 未解决问题

1. float/double 的 NaN/±Inf 像元（未标记为 NoData 时）在 `fmod` + `_ftol2_sse` 下的实际索引结果未做运行取证。
2. 全文为静态反汇编分析，未在 ArcMap 10.1 或 QGIS 界面做人工目视验证。
