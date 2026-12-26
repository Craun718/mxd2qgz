# ArcMap 10.1 栅格分级渲染器：区间边界与 Draw 路径

本文闭合[栅格渲染器取证](mxd-10.1-raster-renderer.md#断点与图例类的绑定)
中「区间开闭未取证；Draw 未取证」的遗留，并承接
[2026-12-26 续查](mxd-10.1-raster-renderer.md#2026-12-26-续查分级区间开闭与离散颜色-draw--显示参数取证)
对 `PrepareDiapasones` / `FindIndex` 的静态结论，补上 Draw 链、类索引
构造、`RasterCoreLib` 导出的运行取证与 QGIS 4.4.1 的分类语义实测。
结论用于决定 QGIS 写出能否去掉 `raster-classify-boundary-approximate`。
另含离散颜色渲染器（`RasterDiscreteColorRenderer`）持久化颜色数组
字节序与 Draw 显示语义一节，见文末。

## 结论

- 分级区间**上界含**：类 k 为 `(b_k, b_{k+1}]`，第一类向下延伸到类型最小值
  （double 为 `−DBL_MAX`），末类向上延伸到 `+∞`。断点数组 `b_0..b_{n−1}`
  （n = ClassCount + 1）中只有 `b_1..b_{n−2}` 是真正的类边界；`b_0` 并入
  第一类，`b_{n−1}` 并入末类。
- 落在断点上的像元归**上一类**（`x == b_i` 满足类 i−1 的上界含）。
  `+∞`、NaN 归类号 255（色表背景槽）；double 的 `−∞` 归第一类，
  float 的 `−∞` 归 255。原生 Init 的背景值 / NoData 值参数在 Draw 实际
  调用中为 NULL，不参与 Draw。
- QGIS `QgsColorRampShader` 的 DISCRETE 与此一致：取第一个 `value >= v`
  的条目，即 `(−∞, v_0]`、`(v_0, v_1]`…；高于末条目不着色；`setClip` 与
  `classificationMin/Max` 对 DISCRETE 着色无影响。
- 现有写出（条目值 `b_1..b_{n−1}`）对所有有限 `x ≤ b_{n−1}` 与原生逐点
  一致，`raster-classify-boundary-approximate` 可以移除。剩余差异只有
  `x > b_{n−1}`（原生末类，QGIS 透明）与 `±∞` / NaN（原生背景，QGIS 透明）。
  建议追加 `value="1.7976931348623157e+308"` 的尾条目，或把诊断改窄。

## 对象与方法

| 模块 | 版本 | ImageBase | SHA-256 |
| --- | --- | --- | --- |
| `RasterRenderer.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A` | 10.1.0.3035 | `0x7c960000` | `cc56825cdf91d4b5aed88d0f766ee253ad30000c3079c40a21a2e9e6c6ce1390` |
| `RasterCoreLib.dll.A3061D75_63FD_44BD_A072_7658D3C43F2A` | 10.1.0.3035 | `0x7beb0000` | `6d89601832b788177aac492e7fdfb0f1b012db86e2a75e6e480e6e647508eb1f` |

两模块均取自 `temp/fl-envelope/desktop/` 的提取映像，身份与
[栅格渲染器取证](mxd-10.1-raster-renderer.md#原生取证)所用同一文件。
`/home/gxrs/文档/source/arcmap10.1/` 没有这两模块的导出
（`binaries/manifest.json` 无条目），因此不走 `functions.tsv` /
`calls.tsv`，改用 `objdump -d -M intel` 原始指令与 pyghidra 反编译交叉
核对。本文地址均为映像 VA。

接口身份（ctor `0x7c96e1b0`：`0x7c96e1e0` 先调基类 ctor `0x7c989a20`，
`0x7c96e1ea` 写 `[obj+0x1c0]=0x7c9b251c`，随后 `0x7c96e255` 写主虚表、
`0x7c96e269` 写 `[obj+0x28]`、`0x7c96e29a` 写 `[obj+0x44]`、`0x7c96e2d9`
覆写 `[obj+0x1c0]`）：

- `[obj]` = `0x7c9b261c` 主虚表：`+0x14` `0x7c972450` GetClassID（复制
  `0x7c9b229c` 处的 CLSID）、`+0x28` `0x7c970170` 准备色表、`+0x2c`
  `0x7c970600`、`+0x30` `0x7c970950` 逐像元着色。
- `[obj+0x28]` = `0x7c9b2694` IRasterRenderer：`+0x18` `0x7c98a710` Draw，
  `+0x28` `0x7c98b920` 返回色表指针 `[obj+0xe8]`。
- `[obj+0x44]` = `0x7c9b277c` IPersistStream（Load `0x7c971ac0`）。
- `[obj+0x1c0]` = `0x7c9b288c` IRasterClassifyColorRampRenderer：
  `+0x0c` `0x7c970cb0` ClassField、`+0x14` `0x7c970dd0` NormField、
  `+0x1c` `0x7c970ef0` ClassCount、`+0x24` `0x7c971050` Break、
  `+0x2c`/`+0x30` `0x7c9710f0` Symbol、`+0x38` `0x7c971290` Label。
  `get_SortClassesAscending 0x7c9714f0` 在 `0x7c971506` 读
  `[this+0x3c]`，即 `obj+0x1fc` 的 short。
- ctor 另置 `[obj+0x1fc] = 0xffff`（`0x7c96e342`，VARIANT_TRUE，即
  SortClassesAscending 默认为真）、`[obj+0x20c] = 0`（`0x7c96e35d`）、
  `[obj+0x218] = 0.0`（`0x7c96e377`）。

运行取证：wine 11.23 + zig 0.17.1 编译的 harness（`temp/raster-classify-101/`，
被 `.gitignore` 忽略）用 `LoadLibraryA("RasterCoreLib.dll")` 取装饰名导出，
`thiscall` 调 `ctor(malloc 0x78)` → `Init` → `Classify`，按对象布局
（`+0x4` 像元类型、`+0xc` 表长、`+0x10` double 数组、`+0x14` int 索引、
`+0x48/+0x4c` 背景/NoData 标志）转储区间表。**这是直接调用原生 DLL 导出，
不是在 ArcMap 中运行**；`RasterRenderer.dll` 的 Draw 链只有静态证据。
未在 ArcMap 10.1 或 QGIS 界面目视验证。

## Draw 链（RasterRenderer.dll）

### IRasterRenderer::Draw `0x7c98a710`

`this = obj+0x28`，5 个栈参（`IRaster*`、`hDC`、`tagSIZE*`、位图 `HDC`）。
仅接受输出每像元 1 或 4 字节（`0x7c98a750` / `0x7c98a755`）。经主虚表
`+0x28` 准备色表：

```asm
7c98ae72  mov eax,[ebx-0x28]        ; ebx = obj，取主虚表 0x7c9b261c
7c98ae75  mov eax,[eax+0x28]        ; → 0x7c970170
7c98ae84  lea ecx,[ebx-0x28]        ; this = obj
7c98ae90  call eax
7c98ae98  jne 0x7c98b582            ; 非 0 转失败分支
```

### 准备色表 `0x7c970170`

- `[obj+0x200] == 0` 时调 `0x7c9742a0` 构造 `ClassifyPixelRect` 并 Init。
- 表长 `max(n+1, 256)`，n 为断点数；`n+1 < 256` 时 `[obj+0xd0] = n`、
  `table[n] = [obj+0xcc]`（背景色）。随后对 i = 0..n−1 取
  `ILegendGroup[0]->Class(i)` 的符号（`+0x28 Class(i)`，符号 `+0x30/+0x38`
  取色）写 `table[i]`；但 **i == n−1 时改读 `[obj+0x254]`**
  （`0x7c9702bf`）。该指针由 ctor `0x7c96e39b..0x7c96e3af` 经帮助函数
  `0x7c9655b0` 以 CLSID `0x7c9b16d0`
  （`{167C5EA3-AF20-11D1-8817-080009EC732A}`）创建并 QI IID `0x7c9b185c`
  （`{167C5E9E-AF20-11D1-8817-080009EC732A}`，`esriCarto.tlb` 中名为
  `esriRasterTransparencyStateMask`，CLSID 名未解析）；其「符号」身份未
  证实，i == n−1 时取它的哪个属性未逐指令核对。Init 生成的类号最大为
  n−2，所以槽 n−1 在 Init 路径下不参与；`[obj+0x254]` 的后续写入点未
  追到（Load 反编译无写入，疑与 v3+ 的排除值 `ILegendClass` 有关，未证实）。
- 之后 `0x7c98f660` 逐通道做亮度 / 对比度，alpha 乘 `[obj+0x11c]/255`
  （透明度）。这两个显示参数的 Draw 内行为未单独核对。

### 逐像元例程 `0x7c970950`

主虚表 `+0x30`。参数：`[ebp+8]` 像元源、`+0xc` w、`+0x10` h、`+0x14`
pitch、`+0x18` bpp、`+0x1c` out 标志、`+0x20` out、`+0x24` m1。
调用点未在本轮定位（Draw `0x7c98a710` 内没有对 `+0x30` 槽的调用）。

```asm
7c97097c  mov edi,ecx               ; edi = obj
7c97098f  call 0x7c966f70           ; 像元源 QI IPixelBlock3
7c9709c2  mov ecx,[edx+0x2c]        ; IPixelBlock3 槽 +0x2c PixelDataByRef
7c9709c8  call ecx                  ; (0, &pixels)
7c9709f7  call [0x7c9b03c0]          ; ?ClearMask@@YAXPAEHHH@Z(m1, w, h, pitch)
...
7c970a18  mov ecx,[edi+0x200]       ; this = ClassifyPixelRect
7c970a22  call [0x7c9b05a8]          ; Classify(this, out, m1, NULL,
                                   ;   pixels, w, h, pitch, bpp)
```

装饰名 `?Classify@ClassifyPixelRect@@QAEXPAE00PAXHHHH@Z`；压栈顺序已按
原始指令核对，m2 恒为 NULL，背景值 / NoData 值不传。分类后
`0x7c970be9 call 0x7c9663c0`（4 字节 / 像元）或 `0x7c970c3f call 0x7c9665c0`
（1 字节 / 像元）做 NoData / 掩码收尾，返回非 0 时 `[outFlag] = 1`。
类号到颜色的 LUT 在 `0x7c970ae1`：`movsx edx,word [table+class*4]`、
`and edx,[obj+0xf0]`、`mov edx,[[obj+0xe8]+edx*4]`；`+0xe8` / `+0xf0`
的写入点未单独核对。

### NoData / 掩码收尾 `0x7c9663c0`

`this` = m1，栈参 `(obj, out, m2, 0, w, h, pitch)`。IPixelBlock3 槽位名按
10.1 `esriDataSourcesRaster.tlb` TypeInfo 10：`+0x3c` NoDataMaskByRef、
`+0x44` HasNoData。

- `0x7c9663de` `NoDataMaskByRef(0, &mask)`，取 `mask->[0xc]` 位缓冲。
- m1 ≠ NULL：`0x7c966408` `HasNoData(0, &h)` 成功 → `0x7c96641e call
  0x7c98f930`，把 NoData 位为 0 的像元并入 m1；m2 ≠ NULL →
  `0x7c98f800` 把 `~m2` 并入 m1；有命中 → `0x7c966469 call 0x7c961ac0`
  对 m1 置位像元写 `[obj+0xcc]`（`0x7c961ac0` 反编译为
  `out[i] = *(param_3+0xcc)`，寄存器映射按反编译）。
- m1 == NULL：`0x7c9664bf call 0x7c98f9e0` 对 NoData 位为 0 的像元写
  `[obj+0xcc]`。

即掩码位 1 = 有效、0 = NoData（按本模块处理方式；COM 文档约定未核对），
NoData 像元最终得到背景色 `[obj+0xcc]`。`[obj+0xcc]` 由 Draw 在
`0x7c98aa74..0x7c98aa7a` 从 `[obj+0xd4]` 写入（`[obj+0xd4]` / `[obj+0xd8]`
由 `0x7c98aa25 call 0x7c991200` 或 `0x7c98aa63 call 0x7c98e840` 填出，
来源接口未追），早于 `0x7c98ae90` 准备色表；`0x7c98aa89..0x7c98aaa`
同时置 `[obj+0xd0] = min(0x100, [obj+0xd8])`。

## Init 与类索引 `0x7c9742a0`

- `idx[0..n] = −1`；i = 0..n−2：
  `idx[i+1] = ([obj+0x1fc] == −1) ? i : n−i−2`；
  `idx[0] = idx[1]`，`idx[n] = idx[n−1]`。升序（`SortClassesAscending`
  为 VARIANT_TRUE `−1`）得 `{0,0,1,..,n−2,n−2}`，降序得
  `{n−2,n−2,n−3,..,0,0}`。
- `obj+0x1fc` 由 Load `0x7c971dfc` 在版本 ≥ 2 时 `IStream::Read(&field, 2)`
  直接写入，即读取器的 `short_a`；随后的 `0x7c971e5a` 读 `obj+0x20c`
  （`short_b`，语义未查），`0x7c971e7a` 读 double 到 `obj+0x218`。
- 排除值 VARIANT（`obj+0x220/0x228`、`+0x238/0x240`，v3+ 读）经
  `SafeArrayAccessData` 交 `ExcludeFromDiapasones`；`local_44 < 1` →
  6 参 `Init(breaks, n, idx, [obj+0xa8], NULL, NULL)`（`0x7c974c76 call
  [0x7c9b05b8]`），否则 8 参 `Init(..., 排除表, 计数, NULL)`
  （`0x7c974c55 call [0x7c9b05b4]`）。Draw 实际走 6 参路径。

## RasterCoreLib 10.1 的区间表

导出：ctor `0x7bed6170`、dtor `0x7bed61d0`、Classify `0x7bed5f50`、
Init 8 参 `0x7bed6400`、Init 6 参 `0x7bed6b40`、PrepareDiapasones
`0x7bed7430`、FindIndex `0x7bed7ad0`、Classify_8 `0x7bed85c0`、
Classify_32x `0x7bed9060`、Classify_64x `0x7bed9470`。

### PrepareDiapasones `0x7bed7430`

对断点数组 `b[0..n−1]` 原地处理 i = n−2..1：`ucomisd b,0` + `lahf` +
`test ah,0x44` + `jp` 把 `−0.0` 归一为 `+0.0`；`edx = sign>>31`、
`eax = 2·edx+1`，`add` 低字并 `adc` 高字（`0x7bed74bd..0x7bed74d6`），
即按位模式加 `(sign<0 ? −1 : +1)`，使值向 **+∞ 走 1 个 ULP**（负数按位
模式递增即靠近零）。`b_0` 与 `b_{n−1}` 不动。整数类型走跳表
`0x7bed7ab4` 的整数转换（`0x7bed769f call [0x7bf554b0]`，舍入函数未识别）。

### FindIndex `0x7bed7ad0`

`0x7bed7ae0..0x7bed7af6` 把 double 保序映射为有符号 64 位 key
（`sar`/`shrd`/`shr`/`xor`），`0x7bed7b46..0x7bed7b7e` 自高向低找最大 i
使 `key(x) >= key(d[i])`，返回 `idx[i]`。逐像元例程 Classify_64x / _32x
按原始位模式走前缀树、终端无符号比较；NoData 掩码 `0x7bed9ef1` /
`0x7bedcde6` 用 `ucomisd` + `jp` 跳过 NaN。

### 运行结果（wine 11.23，`harness3.log`）

harness 用 `?Init@ClassifyPixelRect@@QAEHPANHPANHPAHW4rstPixelType@@00@Z` 形
6 参 Init，像元类型按 tlb 枚举值 3=UCHAR、8=LONG、9=FLOAT、10=DOUBLE。
表布局：double / float 为 `NaN(−1) | 类型最小值(idx[0]) | b_0(idx[1]) |
nextafter(b_1)(idx[2]) | … | b_{n−1}(idx[n−1]) | +∞(−1) | NaN`；
整数为 `0 | b_0 | b_1+1 | … | b_{n−2}+1 | b_{n−1} | 最大值+1`。

DOUBLE 断点 10/20/30/40，idx `{0,0,1,2,2}`：

| 像元值 | 类 | 说明 |
| --- | --- | --- |
| `−∞` | 0 | FindIndex 模型给 −1，逐像元例程给 0（前缀树对 `−∞` 位模式的副作用，未闭合） |
| `−DBL_MAX`、`−1e300`、10、20 | 0 | 第一类向下到 `−DBL_MAX`；**20 归上一类** |
| `nextafter(20)`、30 | 1 | 上界含 |
| `nextafter(30)`、40、`nextafter(40)`、`1e300`、`DBL_MAX` | 2 | 40 不是边界，末类到 `+∞` |
| `+∞`、NaN | 255 | 背景槽 |

负断点 −30/−20/−10/0 同样上界含（−20 → 0，`nextafter(−20)` → 1）。
FLOAT：表 `−FLT_MAX | 10 | 20+ULP | 30+ULP | 40 | +∞`（float 位模式存
高 dword），**`−∞` → 255**，其余同 double。UCHAR：表
`0 | 10 | 21 | 31 | 40 | 256`，20 → 0、21 → 1、30 → 1、31 → 2、255 → 2；
非整数断点 10.5/20.5/30.5/40.5 → `11/21/31/41`。LONG 与 UCHAR 一致
（`−2^31` → 0，`2^31−1` → 2）。

倒序 idx `{2,2,1,0,0}`（降序 Init 的产物）：20 → 2、`nextafter(20)` → 1、
30 → 1、`nextafter(30)` → 0、`1e300` → 0，即区间 j 的类号为 `n−2−j`。
Init 的背景值 25 / NoData 值 200（double）：25 → 类 1 且 m1 位置 1，
200 → 类 2 且 m2 位 0；Draw 不传这两个参数，不参与 Draw。

## QGIS 4.4.1 实测

`QT_QPA_PLATFORM=offscreen /usr/bin/python3`，脚本
`temp/raster-classify-101/probe_shader.py`、`probe_shader2.py`，日志
`probe_shader.log`、`probe_shader2.log`。条目 10/20/30（A 红、B 蓝、C 绿）：

- DISCRETE 取第一个 `value >= v` 的条目：`(−DBL_MAX,10]` → A、
  `(10,20]` → B、`(20,30]` → C；`nextafter(30)`、`1e300`、`DBL_MAX`、
  `+∞`、NaN、**`−∞`** 均不着色；`−0.0` → A。
- `setClip(True)`、`setMinimumValue/MaximumValue(10/20)` 对 DISCRETE 的
  `shade()` 无任何影响；默认 `clip=False`、min/max 0/255。
- `writeXml`：`<colorrampshader classificationMode="1" clip="0"
  colorRampType="DISCRETE" …><item value="10" label="A"/>…`；
  `legendSymbologyItems()` 为 `[A,B,C]`。
- GeoTIFF（Float64，NoData −3.4e38）经 `QgsRasterLayer` + `block()` 端到端：
  ≤30 着色与 `shade()` 一致，NaN 与 `1e300` 的 argb 为 0（透明）。
- 追加尾条目 `value=DBL_MAX`：`nextafter(30)`、`1e300`、`DBL_MAX` → C；
  `+∞`、`−∞`、NaN 仍不着色；`legendSymbologyItems()` 变 `[A,B,C,C]`。
  换成 `value="inf"` 对 `+∞` 仍不着色。`.qgs` 往返（`"1.7976931348623157e+308"`
  与 `"inf"` 均能读回）着色一致。
- INTERPOLATED 对照：两端取端色，中间插值。

## 语义对照

以 n = 4、断点 10/20/30/40、类 0/1/2 为例，QGIS 条目为 20/30/40：

| 值域 | ArcMap 10.1 | QGIS DISCRETE（现有写出） | 一致 |
| --- | --- | --- | --- |
| `−DBL_MAX ≤ x ≤ 20` | 类 0 | 类 0 | 是 |
| `20 < x ≤ 30` | 类 1 | 类 1 | 是 |
| `30 < x ≤ 40` | 类 2 | 类 2 | 是 |
| `40 < x ≤ DBL_MAX` | 类 2 | 不着色 | 否（尾部） |
| `+∞`、NaN | 255 → 背景 | 不着色 | 否 |
| `−∞` | 类 0（double）/ 255（float） | 不着色 | 边缘 |

对任意 n：QGIS 条目 k（值 `b_{k+1}`，k = 0..n−2）覆盖 `(b_k, b_{k+1}]`，
条目 0 另覆盖 `(−∞, b_0]`，与原生类 k 的 `(−DBL_MAX, b_{k+1}]` 在有限值上
一致；缺的只有 `(b_{n−1}, +∞)`。

## 对写出的建议

1. 移除 `raster-classify-boundary-approximate`：现有条目对有限
   `x ≤ b_{n−1}` 与原生逐点一致，不再是「开闭近似」。码表
   `src/output/qgis/frames.rs` 与测试 `tests/output/qgis_raster_classify.rs`
   的两处断言随之调整。
2. 尾部 `(b_{n−1}, +∞)`：建议在末尾追加
   `<item value="1.7976931348623157e+308" …/>`，颜色与标签取末类
   （`entries[n−2]`），覆盖到 `DBL_MAX`；`+∞` / NaN / `−∞` 仍不着色，
   与原生背景色的差异保留说明。代价是 QGIS 图例多一条与末类同标签的
   条目，需目视检查 `useContinuousLegend` 下的显示；不可接受时保留现状，
   把诊断改窄为类似 `raster-classify-tail-clipped`（只说明末界以上透明
   而非末类）。
3. `classificationMin/Max` 保留（DISCRETE 不影响着色，QGIS 用它做图例与
   连续色带）；`clip="0"` 保留。标签沿用 `ILegendClass`，无需调整。
4. `SortClassesAscending`（读取器 `short_a`）≠ `0xffff` 时类序反转：条目 k
   应取 `entries[n−2−k]` 的颜色与标签，或至少给出诊断；当前模型
   `RasterRenderer::Classify { band, breaks, entries }` 未携带该字段。
5. 排除值非空时原生走 8 参 Init 与 `ExcludeFromDiapasones`，当前未投影。
6. 背景色 `[obj+0xcc]`（`+∞` / NaN / NoData 像元）与 QGIS `nodataColor`
   的对应未查，暂不映射。

## 实施记录

- 已从 `src/output/qgis_raster.rs` 移除 `raster-classify-boundary-approximate` 诊断（`src/output/qgis/frames.rs` 中的静态码表条目暂留，可在后续清理时一并移除）。
- `x > b_{n−1}` 尾部：暂不追加 `DBL_MAX`（`1.7976931348623157e+308`）尾条目，避免在未经 QGIS 界面目视检查 `useContinuousLegend` 表现前让图例多出重复末类条目；当前写出对所有有限 `x ≤ b_{n−1}` 与原生逐点一致，`x > b_{n−1}` 与 `±∞` / NaN 仍留透明。
- `SortClassesAscending`（读取器 `short_a`）：已在 `src/mapping/raster_style_projection.rs` 的 `project_classify` 落地——v2+ 中 `numeric_fields.short_a != 0xffff` 时按原生 Init `0x7c9742a0` 反转图例类序（`entries.reverse()`），无需修改中间模型枚举。

## 离散颜色（RasterDiscreteColorRenderer）的字节序与 Draw

本节闭合「持久化颜色数组有两条来源（梯度生成写 `0xAARRGGBB`、
`IRasterColormap::RemappedColors` 写 `0xAABBGGRR`），流内无法区分」的
遗留。证据全部为静态：`RasterRenderer.dll` 10.1.0.3035（ImageBase
`0x7c960000`，SHA 见上表）用 `/tmp/rr.asm`（`objdump -d -M intel`）；
`RasterCoreLib.dll` 10.1.0.3035（ImageBase `0x7beb0000`）用
`/tmp/rcl.asm`；`RasterDB.dll` 10.1.0.3035（ImageBase `0x7bfb0000`）的
`get_RemappedColors` 直接 `objdump -d -M intel --start-address/
--stop-address` 复核。未做 ArcMap 运行取证，未目视验收。

### 对象布局与接口

ctor `0x7c967330`：`[obj]=0x7c9b1944` 主虚表（`+0x24` 梯度生成
`0x7c968500`，`+0x28` 建显示色表 `0x7c968250`）；`[obj+0x28]`
IRasterRenderer，`+0x18` Draw=`0x7c99dbd0`（未读）；`[obj+0x44]`
IPersistStream（`this=obj+0x44`，Load `0x7c967c60`、Save `0x7c967d70`）；
`[obj+0x60]` 属性接口（按值取标签 `0x7c967a70`，`this-0x60`=obj）；
`[obj+0x1c0]=0x7c9b1bb0` 6 槽接口（`+0x0c 0x7c967660` put 计数、
`+0x10 0x7c967640` get 计数、`+0x14 0x7c9676a0` 从 `IRasterColormap`
复制颜色）；`[obj+0x1c4]=0x7c9b1bcc` 5 槽接口（紧随 IID
`{BEB87091-C0B4-11D0-8379-080009B996CC}`，槽名未定）。持久化颜色表
`[obj+0x1c8]`（指针）与 `[obj+0x1cc]`（计数 N，ctor 置 `0xff`）；
缓存显示表 `[obj+0xe8]`；背景色 `[obj+0xcc]`；透明度 `[obj+0x11c]`、
亮度 `+0x114`、对比度 `+0x118`。
（`0x7c9b1bc8` / `0x7c9b1bac` / `0x7c9b1b98` 是接口映射项指针，指向
`.rdata` 的 `{0, 偏移, 0}`，不是函数。）

### 证据 1：Load / Save 原样读写，无来源标记

- Load `0x7c967c60`（`ebx/edi=this=obj+0x44`）：`AfStreamRead`（IAT
  `0x7c9b003c`）读 N 到 `[this+0x188]`=`obj+0x1cc`；分配
  `[this+0x184]`=`obj+0x1c8`；`AfStreamRead`（IAT `0x7c9b0074`）读 N×4
  原样；`String::Read`（IAT `0x7c9b0078`）读 `[this+0x124]`=`obj+0x168`；
  最后共用体 Load `0x7c98c3b0`。
- Save `0x7c967d70`：`AfStreamGetDocumentVersion` / `SaveVersion` 写
  版本；`AfStreamWrite`（IAT `0x7c9b007c`）原样写 `[obj+0x1c8]` 的 N×4
  （`0x7c967e18..0x7c967e2f`）；`String::Write`（IAT `0x7c9b0080`）
  `obj+0x168`；`SaveObject`（IAT `0x7c9b0050`）`obj+0x16c`；共用体
  `0x7c98c6b0`。
- 两条路径都没有来源标记、版本分支或字节交换：**流内确实无法区分**。

### 证据 2：两条来源的打包

- 梯度生成 `0x7c968500`（主虚表 `+0x24`）：`[obj+0x68]==0` 返回 1；
  `[obj+0x1c8]==0` 时分配 N×4；逐 i 经调色带接口 `+0x20`/`+0x14` 取
  `IColor`，`IColor::get_RGB`（vtbl `+0x10`）后写 `byte2=rgb&0xff`（R）、
  `byte1=(rgb>>8)&0xff`（G）、`byte0=(rgb>>16)&0xff`（B）、`byte3=0xff`
  （`0x7c968634..0x7c968660`）。即 DWORD `0xFFRRGGBB`，内存字节 B,G,R,A。
- Colormap 路径 `0x7c9676a0`（`this=obj+0x1c0`，`IRasterColormap* p`）：
  NULL→`E_INVALIDARG`；`AfCore::Variant tmp; tmp.IVARIANT()`；
  `RasterCoreLib!GetRemappedColors(p,&tmp)`（IAT `0x7c9b03c4`）；成功后
  delete 旧表，N=`[tmp.parray+0x10]`（`cElements`），分配 N×4（溢出
  检查），`memcpy(dst,[parray+0xc] pvData,N*4)`（`0x7c96773c` 调
  `0x7c9aa396`）原样复制。
- `RasterCoreLib!GetRemappedColors` = 导出序号 700，RVA `0x573d0`，VA
  `0x7bf073d0`：`0x7bf12270(pCM,&pUnk)`（QI `IRasterColormap2`）成功→
  `pCM2->vtbl[+0x34](pCM2,pOut)` 即 `get_RemappedColors`
  （`0x7bf07430..0x7bf0743a`）；失败→`pCM->vtbl[+0x24](pCM,pOut)` 即
  `IRasterColormap::get_Colors`（`0x7bf07460..0x7bf0746a`）。只是转发器，
  打包由实现者决定。
- RasterDB Colormap `get_RemappedColors 0x7c09bb80`：
  `[ebp-0xc]←Red(this+0x20)`、`[ebp-0x8]←Green(+0x30)`、
  `[ebp-0x4]←Blue(+0x40)`、`[ebp-0x10]←Alpha(+0x50)`
  （`0x7c09bbe6..0x7c09bc1e`），循环
  `eax=((int)(A*255)<<8|B)<<8|G)<<8|R`（`0x7c09bc6f..0x7c09bcac`）→
  `0xAABBGGRR`。回退 `get_Colors` 的打包未核实（该对象带 IDispatch 的
  虚表 `0x7c131f74` 中 `+0x1c..+0x38` 为 Red/Green/Blue/RemappedColors
  的 get/put 对）。

### 证据 3：Draw 显示语义固定为 32bpp BGRA 内存布局（`0xAARRGGBB`）

- 建显示色表 `0x7c968250`（主虚表 `+0x28`）：N=`[obj+0x1cc]`，表长
  `max(N+1,256)`；`memcpy(table,[obj+0x1c8],N*4)` 原样（`0x7c968298`）；
  `[obj+0x11c]!=0xff` 时对前 N 项的 **byte3** 做
  `x=a*T+128; (x+(x>>8))>>8`（`0x7c9682c0..0x7c9682df`），即 byte3 是
  alpha；否则检查 byte3 是否全 `0xff`，不全则 `hasAlpha=1`
  （`0x7c9682e4..0x7c96830c`）；亮度 / 对比度非零时 byte2→byte1→byte0
  各过 `0x7c98f660`（`0x7c968330..0x7c968362`），无通道交换；N<256 时
  `[obj+0xd0]=N`、`table[N]=[obj+0xcc]`（背景色与持久化颜色混在同一表，
  `0x7c96836a..0x7c968383`）；`hasAlpha`→bpp 4，否则表长>256→4，否则 1
  （`0x7c9683af..0x7c9683c7`）；`[obj+0xcc]==0`→标志 2（背景）。
- 通用 Draw 助手 `0x7c98ae72..`（`ebx=this+0x28`）：调主虚表 `+0x28`
  建表；bpp==1 → `0x7c961260(width=[obj+0xf4],height=[obj+0xf8],&bits,
  colors=[obj+0xe8],256)`（`0x7c98aed9..0x7c98aef3`），否则
  `0x7c961300(width,height,&bits)` 建 32bpp DIB（`0x7c98aefd`）。
- `0x7c961260`：8bpp 顶朝下 `BITMAPINFOHEADER`，`rep movsd` 把颜色数组
  **原样 DWORD** 拷进 `bmiColors`（`RGBQUAD`：byte0=Blue、byte1=Green、
  byte2=Red），`CreateDIBSection`（IAT `0x7c9b01ec`）。`0x7c961300` /
  `0x7c9611f0`：32bpp BI_RGB（字节 B,G,R,X）。
- 渲染 `0x7c9683f0` → 4 字节 `0x7c9687b0` / 1 字节 `0x7c968940`。UCHAR
  4 字节输出 `0x7c968bf0`：`idx=((v%N)+N)%N`（两次 `idiv`，
  `0x7c968c2e`/`0x7c968c35`），`mov ecx,[edi+0xe8]; mov edx,[ecx+edx*4];
  mov [ebx+esi*4+4],edx`（`0x7c968c3a..0x7c968c43`）**DWORD 原样，无
  bswap**。UCHAR 1 字节输出 `0x7c969090` 只写索引（`0x7c9690db`）。
- 按值取标签 `0x7c967a70`：若 `[this+0x88]`=`obj+0xe8` 为空调 `+0x28`
  建表；`N=[this+0x16c]`=`obj+0x1cc`；`c=table[((int)value+N)%N]`；按
  格式串 `L"Color(a,r,g,b)"`（`0x7c9b126c`）与 `L"%d,%d,%d,%d"`
  （`0x7c9b11f8`）以 a=`c>>24`、r=`(c>>16)&0xff`、g=`(c>>8)&0xff`、
  b=`c&0xff` 组标签（`0x7c967b32..0x7c967bd6`）。

### 结论

- ArcMap 10.1 对 `obj+0x1c8` 的**显示**解释固定为 `0xAARRGGBB`（内存
  BGRA，小端 DWORD 视图），与来源无关。
- 梯度生成路径与其自洽（写 `0xFFRRGGBB`）；`RemappedColors` 路径若
  写入者未做转换（RasterDB 的 `0xAABBGGRR`），ArcMap 自身显示也会红蓝
  互换——这是静态推断，未在 10.1 运行取证。
- 因此当前投影按 `0xAARRGGBB` 解码与 ArcMap 显示一致，**无需改代码**。
  两条来源在流内不可区分属实，但它只关系到「写入者是否已转换」，不
  影响读出后的显示语义。

### 对写出的建议

- 保持 `0xAARRGGBB` 解码。
- `raster-discrete-index-approximate` 的说明中「`RemappedColors` 路径为
  `0xAABBGGRR`、红蓝可能互换」可移除或收窄为「两条来源已证实，显示按
  `0xAARRGGBB`」；是否保留该诊断由主代理决定（2099 的 Draw 运行取证
  未做）。

### 本节未解决问题

- `obj+0x1c0` 6 槽接口与 `obj+0x1c4` 5 槽接口的槽名与调用者未定；
  `0x7c9676a0` 的调用点未定位。
- 回退 `IRasterColormap::get_Colors` 的打包未核实。
- 1 字节路径的调色板 / `COLORREF` 组建未看；`0x7c99dbd0`
  （IRasterRenderer Draw）未读。
- Draw 链无运行取证，未在 ArcMap 10.1 / QGIS 界面目视验收。

## 未解决问题

- `Classify_64x` / `_32x` 的前缀树建树未逐指令闭合：double `−∞` 归类 0
  而 FindIndex 模型给 −1，float `−∞` 归 255；只影响 `−∞`，不影响有限值。
- `[obj+0x254]` 的写入点与用途未证实；Init 8 参的排除切分
  （`ExcludeFromDiapasones`）未追。
- Draw 内 `0x7c98f660` 的亮度 / 对比度与 `[obj+0x11c]` 透明度未核对；
  `[obj+0xe8]` 色表指针与 `[obj+0xf0]` 掩码的写入点未核对；
  `0x7c970950` 的调用点未定位。
- `[obj+0xcc]` 背景色在 Draw 期来自 `[obj+0xd4]`，`0x7c991200` /
  `0x7c98e840` 的来源接口未追；`obj+0x20c`（`short_b`）与 `obj+0x218`
  的语义未查。
- 整数类型的断点转换函数（`0x7bf554b0`）未识别，只记实测：10.5 → 11、
  20.5 → 21；负数与非 .5 情形未测。
- 参考工程与介质 `/Maps` 流中该类为 0 实例；本地 SDK Portland 工程有
  1 个实例（见[样本与待查项](mxd-10.1-raster-renderer.md#样本与待查项)），
  未在 ArcMap 10.1 / QGIS 界面目视验证。
