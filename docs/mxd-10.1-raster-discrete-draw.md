# ArcMap 10.1 `RasterDiscreteColorRenderer` Draw 的像元索引、越界与背景色语义

> 2026-12-27 静态分析记录。承接 `docs/mxd-10.1-raster-renderer.md` 的离散颜色节与
> `docs/mxd-10.1-raster-classify-boundary.md` 的离散颜色节，沿 `RasterRenderer.dll` 10.1
> 的 Draw 调用链逐函数复核。全部结论来自 `objdump` 静态反汇编与类型库直读；未做
> ArcMap 10.1 运行取证，也未做 ArcMap / QGIS 目视验证。
> 所引用的两份文档由 dev `ae392533` 引入，本分支基线 `48a1a57a` 尚未包含。

## 0. 结论

1. **像元值到色表索引**：整型路径一律按欧几里得取模 `((v mod N) + N) mod N`
   （x86 `idiv` 向零截断后归一），负值与 `v >= N` 都回绕到 `0..N-1`，不截断，
   也不映射到背景槽。`PT_ULONG` 用无符号 `div`。浮点路径为
   `(trunc(fmod(v, N)) + N) mod N`，对有限值与整型公式等价。
2. **NaN / ±Inf**（未被标记为 NoData 时）：`fmod` 得 NaN，`_ftol2` 产出 `0x80000000`，
   `+N` 后仍为负，`idiv` 得负余数。4 字节路径以负索引读色表（静态推定越界读），
   1 字节路径把负余数低字节写入 DIB。未做运行取证。
3. **背景槽**：显示色表容量 `max(256, N + 1)`；仅当 `N < 256` 时
   `table[N] = [this+0xcc]` 且 `BYTE [this+0xd0] = N`。`N >= 256` 时没有背景槽，
   且 1 字节路径不会被选用。
4. **NoData / 掩码**：1bpp 掩码位为 1 的像元在像元转换之后被背景色（4 字节路径）
   或背景索引（1 字节路径）覆写；位为 0 保留像元值。Draw 的 NoData 标志非零时
   强制 32bpp。
5. **1 字节路径**：输出字节就是色表索引；8bpp DIB 的 `biClrUsed = count & 0xff`
   （256 → 0，即满 256 色调色板）。
6. 既有记录两处需修正：IRasterRenderer `Draw` 实为 `0x7c98a710`
   （`0x7c99dbd0` 是 QueryInterface）；`0x7c9683f0` 是块级转换例程，不是 Draw 入口。

## 1. 证据来源与方法

| 项目 | 值 |
| --- | --- |
| 映像 | `temp/fl-envelope/desktop/RasterRenderer.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A` |
| 版本 | ArcGIS Desktop 10.1.0.3035（x86），文件时间 2012-04-20 |
| ImageBase | `0x7c960000` |
| SHA-256 | `cc56825cdf91d4b5aed88d0f766ee253ad30000c3079c40a21a2e9e6c6ce1390` |
| 类型库 | `esriGeoDatabase.tlb` TypeInfo 230 `rstPixelType`，只读脚本直读 |

方法：

- `objdump -d -M intel` 全量反汇编后按地址区间抽取；`objdump -s` 读 `.rdata`
  原始字节复核虚表与跳表（线性反汇编会把跳表字节误解码，跳表必须看原始字节）。
- `objdump -p` 核对 IAT：`0x7c9b01e4 SelectObject`、`0x7c9b01e8 CreateCompatibleDC`、
  `0x7c9b01ec CreateDIBSection`、`0x7c9b02dc _CIfmod`、
  `0x7c9b03b4 PixelBlockCursorImpl::SetScanMode`、
  `0x7c9b03c0 ?ClearMask@@YAXPAEHHH@Z`（`bool ClearMask(unsigned char*, int, int, int)`）、
  `0x7c9b03d4 PixelBlockCursorImpl::GetNext`、`0x7c9b03d8 PixelBlockCursorImpl::Create`、
  `0x7c9b03e0 PixelBlockCursorImpl::ctor`。
- wine 在沙箱内无法启动 wineserver，本轮未运行任何 Windows 代码；`winedump`
  没有 typelib 模式。无原生片段动态验证，全部为静态证据。

## 2. 调用链与对象布局

### 2.1 调用链

```
IRasterRenderer::Draw 0x7c98a710
  ├─ [A+0x20] 0x7c968500  BuildColorTable（源色表 N×4，A=0xff）
  ├─ [A+0x28] 0x7c968250  显示色表（容量、透明度、亮度/对比度、背景槽、bpp）
  ├─ 0x7c961260 / 0x7c961300  8bpp / 32bpp DIB
  ├─ PixelBlockCursorImpl::Create / GetNext  分块
  └─ [A+0x30] 0x7c9683f0  块级转换（9 参，ret 0x24）
       ├─ 0x7c9687b0  4 字节分派器 → 跳表 0x7c968910 → 助手
       │    └─ 0x7c9663c0 掩码分派 → 0x7c961ac0 背景色覆写
       └─ 0x7c968940  1 字节分派器 → 跳表 0x7c968a98 → 助手
            └─ 0x7c9665c0 掩码分派 → 0x7c961b30 背景索引覆写
```

### 2.2 虚表（构造函数 `0x7c967330` 安装，`objdump -s` 复核）

`this` 指接口 A；`ebx = this + 0x28` 为接口 B（IRasterRenderer），Draw 内以
`[ebx-0x28]` 取回 `this`。

| 接口 | 虚表 | 槽 → 函数 |
| --- | --- | --- |
| A `[this]` | `0x7c9b1944` | `+0x14 0x7c9672f0` GetClassID；`+0x20 0x7c9a02c0`（thunk）；`+0x24 0x7c968500`；`+0x28 0x7c968250`；`+0x2c 0x7c98e420`；`+0x30 0x7c9683f0`；`+0x34 0x7c98f700`；`+0x38 0x7c98b9f0`；`+0x3c 0x7c98ba50` |
| B `[this+0x28]` | `0x7c9b19bc` | `+0x00 0x7c99dbd0` QueryInterface；`+0x04 0x7c9694e0` AddRef；`+0x08 0x7c99db10` Release；`+0x0c 0x7c967760`；`+0x10 0x7c98a630`；`+0x14 0x7c98a590`；**`+0x18 0x7c98a710` Draw** |
| `[this+0x44]` | `0x7c9b1aa4` | IPersistStream |
| `[this+0x1c0]` / `[this+0x1c4]` | `0x7c9b1928` / `0x7c9b12ac` | 子对象 |

其它构造初值：`[this+0x1c8] = 0`（源色表指针）、`[this+0x110] = 0`。

### 2.3 字段（相对 `this`）

| 偏移 | 含义 | 证据 |
| --- | --- | --- |
| `+0x68` | 色图 / 栅格对象；为空时 `0x7c968500` 返回 1 | `0x7c968500` 入口判空 |
| `+0xcc` | 背景色 DWORD | `0x7c968374`、`0x7c961b08` |
| `+0xd0` | 背景调色板索引 BYTE | `0x7c96837a`、`0x7c961b30` |
| `+0xe8` | 显示色表指针（`0x7c968250` 每次经 `0x7c98dea0` 重新分配） | `0x7c96827b`、`0x7c9683ca` |
| `+0xf4` / `+0xf8` | 块宽 / 块高（`0x100` 或 `[+0x100]`，受 `[+0x198]` 约束） | Draw `0x7c98aa74` |
| `+0xfc` / `+0x100` | 宽 / 高 | Draw |
| `+0x114` / `+0x118` / `+0x11c` | 亮度 / 对比度 / 透明度（透明度默认 `0xff`） | `0x7c9682a2`、`0x7c96830e` |
| `+0x15c` / `+0x184` | NoData 色启用标志 / NoData 色 | Draw 分块循环 |
| `+0x1c8` / `+0x1cc` | 源色表（N×4）/ N（构造默认 `0xff`） | `0x7c968500`、`0x7c968259` |

### 2.4 对既有记录的修正

- `docs/mxd-10.1-raster-classify-boundary.md` 称 `[obj+0x28]` 的 `+0x18 Draw =
  0x7c99dbd0`。虚表原始字节显示 `0x7c99dbd0` 是接口 B 的 `+0x00` QueryInterface，
  Draw 是 `0x7c98a710`。
- `docs/mxd-10.1-raster-discrete-audit.md` §2.2 把 `0x7c9683f0` 写作 Draw；它是
  `[A+0x30]` 的块级转换例程。该节“背景色乘 `obj+0x11c / 255`”也不准确：透明度
  缩放循环在背景槽写入之前执行，`table[N]` 最终保存的是原始 `[this+0xcc]`。
- 浮点公式应写为 `(trunc(fmod(v, N)) + N) mod N`（单次 `idiv`），不是两次取模。

## 3. 显示色表 `0x7c968250(this; bool* isBgZero, int* flag, int* bpp)`

逐行复核，`N = [this+0x1cc]`：

1. 容量 `= (N + 1 < 0x100) ? 0x100 : N + 1`，经 `0x7c98dea0` 分配到 `[this+0xe8]`，
   `memcpy` 源表 `N × 4`（`0x7c968259..0x7c96829d`）。
2. `flag = ([this+0x11c] != 0xff)`；若透明度非 255，对全部容量项的 byte3 做
   `(A*T + 128 + ((A*T + 128) >> 8)) >> 8`（`0x7c9682a2..0x7c9682df`）。
   否则扫 `[0, N)` 任一 A≠0xff → `flag = 1`（`0x7c9682e4..0x7c96830c`）。
3. `[this+0x118]` 或 `[this+0x114]` 非零时，对 `[0, N)` 的 byte2 / byte1 / byte0
   各过 `0x7c98f660`（亮度/对比度查表，函数语义未展开）。
4. `N < 0x100` 时（`0x7c96836a..0x7c968383`）：`BYTE [this+0xd0] = N`，
   `table[N] = [this+0xcc]`。`N >= 0x100` 不写背景槽，`[this+0xd0]` 保持旧值。
5. `flag == 0 && [this+0xcc] == 0` → `flag = 2`（`0x7c968388..0x7c96839b`）。
6. `*flag = flag`；`*bpp = (flag == 1 || 容量 > 0x100) ? 4 : 1`
   （`0x7c9683af..0x7c9683c7`）；`*isBgZero = (flag == 2)`；返回 0。

`BuildColorTable 0x7c968500`：`[this+0x68]` 为空返回 1；`[this+0x1c8]` 为空时
`new N×4`（乘 4 溢出检查）；`[this+0x16c]` 色方案经 vtbl `+0x14` 设 N、`+0x24`
须返回 `0xFFFF`，循环 `+0x20` 取 IColor → `+0x10 get_RGB`，写 byte2=R、byte1=G、
byte0=B、byte3=0xff。

## 4. 块级转换 `0x7c9683f0` 与类型分派

### 4.1 参数（相对 `ebp`，按指令用途）

| 位置 | 用途 |
| --- | --- |
| `+0x08` | 非空时 `0x7c966f70(arg, &block)` 取源像素块接口 |
| `+0x0c` | 列数 P：`ClearMask` 第 2 参；4 字节助手以它为每行列数与源步长（元素） |
| `+0x10` | 行数 h：`ClearMask` 第 3 参；助手行循环次数 |
| `+0x14` | 列数 w：`ClearMask` 第 4 参；输出步长基数（`w×4` 或 `(w+3)&~3`） |
| `+0x18` | 每像元输出字节数 4 / 1 |
| `+0x1c` | `BOOL*` 出参，先清 0；掩码分派成功后置 1 |
| `+0x20` | 输出基址 Q（DIB 位），助手逐行写入 |
| `+0x24` | 1bpp 掩码缓冲 `unsigned char*`：`ClearMask([ebp+0x24], P, h, w)` 清零，并作掩码分派器 `ecx` |

流程：`ClearMask` → `bpp == 4` 调 `0x7c9687b0(this, P, block, h; ecx=this, eax=P, esi=w)`
否则 `0x7c968940(this, P, block, h; ecx=this, eax=Q, esi=w, edi=h)` →
掩码分派 `0x7c9663c0`（7 参）/ `0x7c9665c0`（6 参）成功则 `*BOOL = 1`。
Draw 调用点 `0x7c98b233..0x7c98b26c` 的 9 次压栈因 esp 连续偏移未逐项映射，
P 与 w 在 Draw 中应同取块宽，此项**静态未闭合**。

### 4.2 `rstPixelType` 与跳表（`objdump -s` 原始字节）

`rstPixelType`：`PT_U1=0, PT_U2=1, PT_U4=2, PT_UCHAR=3, PT_CHAR=4, PT_USHORT=5,
PT_SHORT=6, PT_ULONG=7, PT_LONG=8, PT_FLOAT=9, PT_DOUBLE=10, PT_COMPLEX=11,
PT_DCOMPLEX=12, PT_CSHORT=13, PT_CLONG=14, PT_UNKNOWN=84`。

分派器先对源块调 vtbl `+0x2c(0, &var)`（经 `[var+8]→[+0]→[+0xc]` 得 pvData，
结构名静态未闭合）、vtbl `+0x18(0, &pt)` 取像素类型；`pt > 10` 直接返回 0。

| pt | 4 字节分派 `0x7c9687b0` | 助手 | 读取 | 1 字节分派 `0x7c968940` | 助手 |
| --- | --- | --- | --- | --- | --- |
| 0–3 | `0x7c9687f2` | `0x7c968bf0` | `movzx BYTE` | `0x7c96897f` | `0x7c969090` |
| 4 | `0x7c968814` | `0x7c968c70` | `movsx BYTE` | `0x7c9689a1` | `0x7c969110` |
| 5 | `0x7c968858` | `0x7c968d80` | `movzx WORD` | `0x7c9689e5` | `0x7c969210` |
| 6 | `0x7c968836` | `0x7c968cf0` | `movsx WORD` | `0x7c9689c3` | `0x7c969190` |
| 7 | `0x7c96889d` | `0x7c968ea0` | `mov DWORD`，`div` | `0x7c968a29` | `0x7c969310` |
| 8 | `0x7c96887a` | `0x7c968e10` | `mov DWORD`，`idiv` | `0x7c968a07` | `0x7c969290` |
| 9 | `0x7c9688c0` | `0x7c968f40` | `fld DWORD` | `0x7c968a4b` | `0x7c969390` |
| 10 | `0x7c9688e3` | `0x7c968ff0` | `fld QWORD` | `0x7c968a6d` | `0x7c969410` |

跳表：4 字节 `0x7c968910`、1 字节 `0x7c968a98`，各 11 项。`PT_U1/U2/U4` 与
`PT_UCHAR` 共用整字节读取，**没有位拆包**；位打包栅格走此渲染器的结果静态未闭合。

## 5. 索引公式与内存布局

### 5.1 公式（`N = [this+0x1cc]`，`table = [this+0xe8]`）

| 类型 | 公式 | 指令序列 |
| --- | --- | --- |
| U1/U2/U4/UCHAR、CHAR、USHORT、SHORT、LONG | `((v % N) + N) % N` | `cdq; idiv N; eax=edx; add eax,N; cdq; idiv N; eax=edx` |
| ULONG | `((v % N) + N) % N`，首次余数已非负，等价 `v % N` | `xor edx,edx; div N; eax=edx; add eax,N; xor edx,edx; div N` |
| FLOAT | `(trunc(fmod(v, N)) + N) % N` | `fld; fild N; _CIfmod; _ftol2; add eax,N; cdq; idiv N` |
| DOUBLE | `(trunc(fmod(v, N)) + N) % N` | `fild N; fld QWORD; fxch; _CIfmod; _ftol2; add eax,N; cdq; idiv N` |

4 字节助手以 `0x7c968bf0` 为代表（`0x7c968c20..0x7c968c47`）：读 `src[j]`（j 从
w−1 到 0），写 `out[j] = table[idx]` DWORD；输出步长 `w×4`，源步长 P 个元素，
行正向、列逆向（对结果无影响）。`sub esi,1` 后的 `+4` 只是寻址补偿，不是缓冲前缀。

1 字节助手以 `0x7c969090` 为代表（`0x7c9690c2..0x7c9690e0`）：同样公式，
`out[j] = (BYTE)idx`；输出步长 `(w+3)&~3`，源步长 w 字节。`0x7c969410`（DOUBLE）
列数 w、源步长 `w×8`，输出同样 `(BYTE)idx`，步长 `(w+3)&~3`（本轮补读确认）。

### 5.2 负值、索引 >= N、NaN / ±Inf

- 负值与 `v >= N`：整型全部回绕到 `[0, N)`，不会读背景槽。`N = 0` 时 `idiv`
  会触发除零异常，构造默认 `N = 0xff`，Load 路径是否允许 0 未闭合。
- 有限浮点：`|fmod| < N`，`trunc` 后 `+N` 落在 `(0, 2N)`，单次 `idiv` 即得
  `[0, N)`，与整型一致。
- NaN / ±Inf：`0x7c968f40` / `0x7c968ff0` / `0x7c969390` / `0x7c969410` 没有任何
  `ucomis*` / `jp` 检查。`_ftol2`（`0x7c9aa3b0`）对 NaN 产出 `0x80000000`，
  `+N` 后 `idiv` 得负余数 r ∈ (−N, 0]，除非 N 整除 2^31。4 字节路径读
  `table[r]` 位于色表前方（静态推定越界读）；1 字节路径把 r 的低字节（如 −1 →
  `0xff`）写入 DIB，表现为随机/背景色。实际结果未运行取证。

## 6. NoData、掩码与背景色

### 6.1 掩码分派与背景写

`0x7c9663c0(ecx=mask, eax=block, …)`：对块调 vtbl `+0x3c(0, &var)` 取掩码
SAFEARRAY → pvData；`0x7c98f930` / `0x7c98f800` 决定是否需要掩码 pass
（任一非零）；随后 `0x7c961ac0(this, w, h, out, mask, …)`，返回 1。
1 字节路径 `0x7c9665c0` 同构。

`0x7c961ac0`（4 字节）：对每个像元取掩码字节 `[x>>3]`，用位表 `0x7c9b1188`
测 `x&7` 位；**位为 1 → `out[x] = [this+0xcc]`**，位为 0 不动。
`0x7c961b30`（1 字节）：位为 1 → `out[x] = BYTE [this+0xd0]`。
即掩码位 1 = 背景（NoData），位 0 = 保留像元。

### 6.2 Draw 中的 bpp 与 DIB（`0x7c98ae72..0x7c98af3f`）

- `0x7c968250` 出参：`isBgZero=[esp+0xb4]`、`flag=[esp+0x88]`、`bpp=[esp+0x7c]`。
  `0x7c991200` 写入的 NoData 标志槽 `[esp+0x40]` 非零 → `bpp = 4` 强制。
- `bpp == 1`：`0x7c961260(ecx=w, edx=h, &bits, [ebx+0xc0] 色表, 0x100)` 建 8bpp
  DIB：`BITMAPINFOHEADER` 0x28，`biBitCount = 8`，`biHeight` 取负（top-down），
  **`biClrUsed = count & 0xff`**（256 → 0），复制 count 项 BGRA。
- 否则 `0x7c961300(ecx=w, eax=h, &bits)` 建 32bpp DIB。
  `flag == 1 && [esp+0x40] == 0` 时再建第二个 32bpp DIB（`0x7c98af27`），
  用途推测为透明度合成，静态未闭合。
- `isBgZero` 非零 → `0x7c9611f0(&bits, w, h)` 建 **1bpp** DIB
  （`biBitCount = 1`，`biHeight` 取负，首色白色），配合背景为 0 做掩码。
- 分块循环内 `[this+0x15c]` 非零时，NoData 色 `[this+0x184]` 经 `0x7c9835a0`
  及 vtbl `+0x10/+0x18/+0x44` 应用。

## 7. 对现有投影的含义

`raster-discrete-index-approximate` 诊断所依据的近似可按本证据收窄：负值与越界
统一取模回绕；NoData 命中写背景色（4 字节）/ 背景索引（1 字节）；只有 `N < 256`
时 8bpp 调色板才有第 N 项背景槽，`N >= 256` 一律 32bpp 且无背景槽。本轮不改实现。

## 8. 验证记录与边界

- 静态复核清单：两接口虚表（`objdump -s`）、两张跳表（原始字节）、`0x7c968250`
  全函数、`0x7c9683f0` 入口与两条分派、`0x7c968bf0/0x7c968cf0/0x7c968d80/
  0x7c968e10/0x7c968ea0/0x7c968f40/0x7c968ff0` 取模序列、`0x7c969090/0x7c969410`、
  `0x7c961ac0`、`0x7c9663c0`、`0x7c9611f0`、Draw `0x7c98ae72..0x7c98af3f`。
- 未运行取证（wine 不可用）；未在 ArcMap 10.1 / QGIS 目视；无 Rust 改动，
  `cargo fmt --check` / `cargo test` 不适用。
- 中间产物在 `temp/discrete-draw/`（gitignore）：按地址区间抽取的 `.asm` 片段、
  `extract.py`、类型库枚举脚本输出。

## 9. 静态未闭合项

1. Draw 调用点 9 参压栈到 `0x7c9683f0` 各槽的逐项映射；P 与 w 是否恒等。
2. `[esp+0x40]` NoData 标志由 `0x7c991200` 产出的具体条件；`[this+0x198]` 的含义。
3. 源块 vtbl `+0x2c` 返回的变体结构名，以及 pvData 相对变体的 `+0xc` 偏移的来源。
4. `0x7c98f660` 查表语义（亮度/对比度曲线）、`0x7c98f930` / `0x7c98f800` 的
   判定条件、`0x7c966f70` 取块逻辑。
5. `PT_U1/U2/U4` 位打包数据是否真会进入整字节读取路径（无拆包指令）。
6. 第二个 32bpp DIB 与 `isBgZero` 1bpp DIB 在合成阶段的使用方式。
7. NaN / ±Inf、`N = 0` 的实际运行结果。
