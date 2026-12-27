# ArcMap 10.1 MapTitle 的布局 HDC 与字体

基线为 `dev` `610a8f26`。前轮 [MapTitle 字体来源](mxd-layout-surrounds-20261226.md#2-maptitle-字体来源) 已定位 `DrawTextW`。本轮对照 `temp/wt/research-maptitle-font` 的 `48a1a57a`、本地 Ghidra 索引和伪代码，用 PE32 原始指令、导入表、RTTI 和 10.1 类型库复核。新增证据定位了布局显示对象、屏幕与缓存 HDC 的分派、装饰框转发点和绘制前的事件回调。MapTitle 绘制时的实际 `HFONT` 和字体面名仍待 10.1 运行取证，现有证据不足以指定 QGIS 字体族、字号或字重。

## 二进制身份

下文地址都是 PE 首选虚拟地址。版本来自文件自身的 PE 版本资源，SHA-256 只用于核对文件字节身份。

| 文件 | 版本 | ImageBase | 身份校验 |
| --- | --- | --- | --- |
| ArcMap.exe | 10.1.0.3035 | `0x00400000` | 本地 `binaries/manifest.json` 一致 |
| PageLayout.dll | 10.1.0.3035 | `0x7b690000` | 同上 |
| DisplayCore.dll | 10.1.0.3035 | `0x6eb30000` | 同上 |
| DisplayLib.dll | 10.1.0.3035 | `0x6ed60000` | 同上 |
| Map.dll | 10.1.0.3035 | `0x793a0000` | 同上 |
| MapElements.dll | 10.1.0.3035 | `0x79540000` | 与[比例尺研究记录](mxd-terra-nextpass-scale.md#mapsurroundframe-调用点的参数类型)所记 SHA-256 `67a6cbb2dfd1fe2626d32a8fbb1835b38e26b9543833b52628a85e7330d98768` 一致 |

前五项来自 `/home/gxrs/文档/source/arcmap10.1/binaries/`，MapElements.dll 与 `esriCarto.olb`、`esriDisplay.olb` 来自既有 `temp/fl-envelope/desktop/`。两份 OLB 的 MSFT 类型库资源均声明 `10.1`、`SYS_WIN32`。下文接口槽以该资源为准。

## 布局视图如何提供 HDC

1. PageLayout.dll 构造函数 `0x7b6ccaf0` 在完整对象 `+0x90` 构造 CLSID `{E6BDB100-4D35-11D0-98BE-00805F7CED21}` 对应的 `ScreenDisplay`。创建用的 CLSID 常量位于 `0x7b71fc84`。PageLayout 的 `+0x38` 接口虚表 `0x7b71f78c` 与 `IActiveView` 槽序相符，`+0x74 Draw` 指向 `0x7b6da510`，它将同一个显示对象和调用方传入的 HDC 转交给 `0x7b6d7dd0`。
2. `0x7b6d7dd0` 会查 `IsCacheDirty(-3)`，其中 `-3` 是 `esriScreenRecording`。走重绘分支时，它读取 `CacheMemDC(-3)`，依据 PageLayout 完整对象 `+0x160` 在传入 HDC 与录制 HDC 之间选择，再视 `+0x124`、`+0x126` 两个缓存是否需重绘，调用 `DrawCache` 回放，或重开对应缓存的 `StartDrawing`。后两缓存由 `0x7b6d5110` 连续调用 `AddCache` 分配。重绘分支在 `0x7b6d8474` 调布局图形绘制辅助函数 `0x7b6d6500`，在 `0x7b6d8629` 调后一阶段 `0x7b6d6f10`。缓存干净时可直接回放像素。仅在窗口绘制入口读取 HDC，可能读到合成目标，或遇到本帧根本未重画 MapTitle 的情况。
3. DisplayCore.dll 的 ScreenDisplay 虚表 `0x6ec147cc` 的 `StartDrawing` 槽 `+0x3c` 经 `0x6ebb9740` 到 `0x6ebadfb0`。此函数的 Ghidra 导出失败，以下根据机器码。外层开始绘制时在 `0x6ebae011` 设置 ActiveCache。传入 HDC 为零且未走替代 HDC 分支时，`0x6ebae10f` 调 `GetDC`。`0x6ebae11f` 对目标 HDC 执行 `SaveDC`，然后经主虚表 `0x6ec145d4 + 0x78` 调 `0x6ebadda0`，按活动缓存、录制状态选择绘图 HDC，得零时回退至传入或取得的 HDC。最终 `0x6ebae59e` 向 DisplayLib.dll 的 `Display::StartDrawing` `0x6ed7d980` 传有效 HDC。旁路 `0x6ebae2f5` 的 `GetCurrentObject` 参数为 `7`（`OBJ_BITMAP`），后续 `GetObjectW` 读取 24 字节位图描述。该调用没有采样字体。
4. `AddCache` 实体 `0x6ebb1680` 建立 `BackingStore`，经 `SetWindow` 配置。DisplayLib.dll 的 `BackingStore::Create` `0x6ed659b0` 用窗口 DC 创建兼容内存 DC，选入位图并可设调色板。初次创建时这个路径保留内存 DC 的初始字体槽。`Clear` `0x6ed65e10` 临时选入画笔、画刷后恢复。绘制时会复用内存 DC，初始值不能直接当成 MapTitle 最终字体。
5. `Display::StartDrawing` 把有效 HDC 写入 Display 视图 `+0x68`。`ScreenDisplay::get_hDC` 可由虚表 `0x6ec147cc + 0x40` 经 `0x6ebb9710`、`0x6ebba610` 到 `Display::get_hDC` `0x6ed7dd00`，直接读出该槽。输出路径则在 PageLayout.dll `0x7b6da6f0` 一带以 CLSID `{E6BDB101-4D35-11D0-98BE-00805F7CED21}` 创建 `SimpleDisplay`，其结果不能替代布局窗口路径的观察。

## MapTitle 取得 HDC 前的状态变化

- MapElements.dll 的 MapSurroundFrame 有 `IElement::Draw` 入口 `0x795799c0`，对应 RTTI 虚表 `0x7959cecc + 0x24`。`0x79579c7b` 先把收到的 `IDisplay*` 传给 LayerLib 的 `BaseFrameElement::DrawBackground`。随后按绘制模式分流，`0x79579cd9` 调 `DrawDraftMode`，或在 `0x79579cf6` 经 `IMapSurround + 0x30` 将**原 `IDisplay*`** 连同取消器、几何参数转交装饰物，再调 `DrawForeground`。装饰物为 MapTitle 时，此槽由 Map.dll 虚表 `0x7948a66c + 0x30` 解析为 `0x79442600`，并在 `0x79442664` 读取 `IDisplay::hDC`，在 `0x79442678` 调 `USER32!DrawTextW`。因此取证应跟踪实际经过标题绘制分支的显示对象及 HDC。
- `Display::StartDrawing` 自身没有直接选入字体，但前轮对该函数的说明漏掉了间接事件。在保存 HDC 和完成裁剪、调色板处理后，它可经 `IConnectionPointContainer`（常量 `0x6edb582c`）找到 IID `0x6edb6b58` 对应的 `IDisplayEvents` 连接点，枚举并调用 `+0x0c DisplayStarted(IDisplay*)`，机器码位于 `0x6ed7db3e–0x6ed7dc23`。PageLayout 绘制阶段还可向 `IActiveViewEvents`（`0x7b71cfc4`）发出 `+0x28 AfterDraw` 并继续后续阶段，例如 `0x7b6d7550` 的后台阶段回调后可再进图形阶段。实际订阅者与它们对同一 HDC 的操作尚未观测。
- 已找到实际选择字体的显示符号机制。ScreenDisplay 的文本符号覆写 `0x6ebb6c90` 调 DisplayLib.dll `Display::SetTextSymbol` `0x6ed7eb70`，后者用当前 HDC 调 `ISymbol::SetupDC`，已有符号时也可以先调 `ISymbol::ResetDC`。DisplayCore.dll 一组具体字体辅助函数 `0x6eb9c3d0`、`0x6eb9c590` 分别创建并选入 `HFONT`、恢复原对象。此证据表明同一个显示对象可以在会话中改变或恢复字体。尚无证据表明该组选入操作发生在 MapTitle 之前且在它绘制时仍生效。

## 运行证据缺口

检查了工作区现有 `temp/mxd101-wine/drive_c` 与 `temp/mxd101-run`，其中未发现可执行的 ArcMap 10.1 安装。现有材料包括提取的 PE 文件及较早的类工厂持久化探针。只对裸内存 DC 或类工厂构造的 MapTitle 运行 GDI 探针，无法命中本轮定位的真实布局事件、缓存生命周期及元素绘制顺序。本轮据此停在静态取证，未运行 ArcMap 10.1 或做 ArcMap、QGIS 界面目视验收。

可在已有可用的 10.1.0.3035 环境中对含真实 MapTitle 装饰框的布局取证。用模块运行基址加 RVA `Map.dll+0xa2678` 定位 `DrawTextW` 调用前指令，从 32 位调用栈顶部取得实际 HDC，对同一 HDC 采样 `GetCurrentObject(OBJ_FONT)`、`GetObjectW(HFONT, sizeof(LOGFONTW), …)`、`GetTextFaceW`。同时记录 DPI、映射模式、当前缓存号与触发的绘制阶段。用冷绘制和使缓存失效后的重绘比较同一标题，通过 `DisplayLib.dll+0x1d980` 前后及目标 HDC 的 `SelectObject`、`RestoreDC` 记录追溯变化。仍需确认各分支的实际字体、绘制顺序是否会改变结果，以及取得的结果是否足以支持稳定的 QGIS 映射。TODO 原缺口保持开放。

本地辅助脚本和反汇编摘录在 `temp/maptitle-font-20261227/`。其中 `vtables.py` 和 `vtables.txt` 用于复核地址与版本，`typelib.py` 和 `typelib.txt` 用于复核接口偏移、CLSID 及绘制枚举，`layout-draw.asm`、`screen-start.asm`、`display-start.asm`、`795799a0.asm`、`title-draw.asm` 保留上述机器码证据。
