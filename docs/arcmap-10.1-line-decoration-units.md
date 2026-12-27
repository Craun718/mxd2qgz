# ArcMap 10.1 线装饰绝对位置的坐标单位

在 DisplayCore.dll 10.1.0.3035 中，`PositionAsRatio=false` 的位置 double
以传入 `ICurve` 的坐标单位解释。制图线、标记线和刻线的 Draw 都将原几何或
由它构造的平行偏移几何交给线装饰。元素在该曲线上直接消费位置值。转换时保留
该数值，写为 QGIS `MarkerLine` 的 `FirstVertex` 沿线偏移，单位为 `MapUnit`。

## 文件身份与取证来源

核对本机 10.1 研究目录的 `binaries/manifest.json`、提取件 SHA-256 和 PE
版本资源。DisplayCore.dll 和 Geometry.DLL 的 `OriginalFilename` 与模块名称
一致，均为 x86 PE32，`FileVersion` 和 `ProductVersion` 均为 `10.1.0.3035`。

| 提取模块 | SHA-256 |
| --- | --- |
| DisplayCore.dll | `9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2` |
| Geometry.DLL | `c57d154f207ee249adc69136574cf274771370ff93a15eb0be5682ce828f0d47` |

使用 DisplayCore 的 Ghidra 导出定位函数，以 `objdump` 核对虚表、栈实参及
浮点运算。DisplayCore 导出日志有 `EXPORT_DONE`，记录 7297 成功、2 失败，
下述函数均可核对原始指令。接口身份和槽序以本机 10.1 `esriDisplay.olb`、
`esriGeometry.olb` 转储对照。下文地址均为 DisplayCore 静态映像虚拟地址。

## 从线符号 Draw 到曲线定位

下表按符号构造器写入的子虚表及其中的 Draw 跳板定名。槽偏移以该 Draw
实现第一个参数所指的子对象为基准，可用对应符号的持久化成员再核对。

| 符号 | Draw 虚表 → 跳板 → 实现 | 装饰成员及虚调用 | 零横向偏移时的原几何转发 |
| --- | --- | --- | --- |
| CartographicLineSymbol | `0x6ec11b94` → `0x6eb99ed0` → `0x6eb98a50` | `+0xc0`，`0x6eb98d6a` 调槽 `+0x28` | `0x6eb98c35–0x6eb98c40` |
| MarkerLineSymbol | `0x6ec0eb64` → `0x6eb63710` → `0x6eb62090` | `+0xac`，`0x6eb624a1` 调槽 `+0x28` | `0x6eb6247c–0x6eb62485` |
| HashLineSymbol | `0x6ec0df74` → `0x6eb56f80` → `0x6eb54ba0` | `+0xd4`，`0x6eb54fc5` 调槽 `+0x28` | `0x6eb54fa0–0x6eb54fa9` |

1. 三条零偏移分支均调用 `0x6eb46380`。它将进入符号 Draw 的几何指针
   复制到局部 COM 引用并管理引用计数。调用装饰时分别压入几何、显示变换、
   HDC 与装饰接口。非零横向偏移分支先以 `0x6eb56fb0` 查询
   `IPolycurve`（IID 字节在 `0x6ec0e158`），必要时将几何转为多边形，
   再调用 `IConstructCurve4::ConstructOffset`（IID 字节在 `0x6ec11cd8`，
   虚槽 `+0x0c`），最后用 `0x6eb63540 → 0x6eb63570` 取得偏移结果
   的 `IGeometry`。以制图线为例，构造和取得结果分别在 `0x6eb98c0d`
   与 `0x6eb98c25`。偏移路径中 `0x6eb46240` 对**横向**偏移做显示
   换算，DPI 回退分支在 `0x6eb462b4` 除以 72；此调用的实参来自线符号，
   沿线的位置数组在后续元素 Draw 才读取。
2. `ILineDecoration` 的接口虚表 `0x6ec0e4b4` 由 `0x6eb5c144` 写入，
   Draw 槽 `+0x28` 指向 `0x6eb5c5f0`。后者遍历成员数组，在
   `0x6eb5c625` 调 `ILineDecorationElement` 虚槽 `+0x2c`，将 HDC、
   显示变换和几何原样传下。容器 Load `0x6eb5c640` 在 `0x6eb5c6d8`
   向 `LoadObject` 传入 `ILineDecorationElement` IID，
   `{533D88F2-0A1A-11D2-B27F-0000F878229E}`。
3. `SimpleLineDecorationElement` 的虚表 `0x6ec10cec` 中，槽 `+0x2c`
   为 Draw `0x6eb839e0`。在 `0x6eb83a3d`，它对几何实参调用
   `0x6eb49d00`，请求 `ICurve`，IID 在 `0x6ec0d4dc`
   （`{1B077916-38C5-11D0-92D2-00805F7C28B0}`）。在 `0x6eb83ad8`，
   Draw 把取得的曲线与 HDC、显示变换分别传给 `0x6eb83b10`。
   容器的 QueryBoundary 槽 `+0x24`（`0x6eb5c4a0`）也在
   `0x6eb5c4f6` 将同一几何参数传给元素的 QueryBoundary 槽 `+0x28`，
   即 `0x6eb838d0`；这条路径同样查询 `ICurve`，在 `0x6eb83984`
   调用 `0x6eb83b10`。
4. `SimpleLineDecorationElement` 的 Load `0x6eb84120` 在 `0x6eb841ce`
   将 short 标志读入持久化接口 `−0x14`，即对象 `+0x44`。在
   `0x6eb84230–0x6eb8425b` 每次读取 8 字节，以原始 double 调
   AddPosition（槽 `+0x0c`，`0x6eb83510`），数组位于对象 `+0x24`。
5. `0x6eb83b10` 在 `0x6eb83bba` 通过 `ICurve` 槽 `+0x3c` 取曲线
   长度。它在 `0x6eb83c1a` 读数组中的原始 double，于 `0x6eb83c28` 传入
   `0x6eb83db0`。后者在 `0x6eb83dd9–0x6eb83de7` 检查
   `PositionAsRatio`。仅在标志非零时，以曲线长度乘位置作距离比较。
   未触发端点钳位时，`0x6eb83f68` 把原始 `(position, PositionAsRatio)`
   交给 `ICurve::QueryPoint`（槽 `+0x58`），旋转分支在 `0x6eb83f92`
   以同样参数调用 `QueryTangent`（槽 `+0x60`）。端点分支
   `0x6eb83e1c`、`0x6eb83ec8` 则传绝对距离 `halfSize` 或
   `curveLength − halfSize`。标记半长来自 `0x6eb83fd0` 的标记包络
   长度乘 0.5。位置从读取到曲线查询未乘 DPI、点值比例或参考比例尺。

## 验证与边界

- `cargo fmt --check` 及线装饰定向测试通过。8 个非忽略用例验证模型与
  QGS 属性，包括原样写出 36 个地图单位。
- QGIS 4.4.1-Auckland API 读取 QGS 后确认 `RenderMapUnits`。在坐标
  从 0 到 10 的合成直线上，绝对位置 0、3 的红色标记中心分别为 39.5、
  159.5 像素，符合该测试的地图范围与画幅。比例与翻转检查也通过。
- 本轮只映射距离单位。ArcMap 的端点钳位和短线跳过仍需单独处理。符号 Draw
  在这里按单个 `ICurve` 工作。上游传入多部件曲线时的实际行为、重投影时
  使用的坐标系、布局页面坐标换算和横向偏移后的视觉等价性均未验证。
- 未运行 ArcMap 10.1 或在 ArcMap、QGIS 中进行人工目视核对。QGIS 的像素
  断言来自离屏合成测试。全量 Rust 测试由主工作树的集成阶段负责。
