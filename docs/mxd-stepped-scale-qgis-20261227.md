# SteppedScaleLine 的 QGIS 4.4.1 输出验证

基线 `dev` `610a8f26`。QGIS 4.4.1 自带阶梯比例尺。布局 XML 的样式 ID 是 `style="stepped"`，界面显示名是 `Stepped Line`。前者经过工程重开和渲染验证，可保留阶梯轮廓及地图联动。独立分划与细分刻度仍需单独处理。

## 独立工作树核对

`temp/wt/scalebar-stepped` 位于 `b1c04a6e`，无已跟踪文件改动。`git range-diff b1c04a6e^..b1c04a6e 9c1bd679^..9c1bd679` 报告补丁等价，两提交的 `src/`、`tests/` 树相同，`9c1bd679` 已进入基线。高度取最大值的线刻度近似、图片线侧车和原有读回测试均已合入。此轮新增证据是阶梯样式的真实 ID、实际渲染及段长映射。

## ArcMap 10.1 的阶梯轮廓

复核 Map.dll 10.1.0.3035（PE32 x86，原文件 SHA-256 `1c0675cc3a99692686a2e9dd8aaa92a68a94b48e9419d8477e33bb57634b1bb8` 与本机反编译清单和既有版本记录一致）。先读 `Map/79467e00.c`、`Map/7944bea0.c`，再用 `objdump -d -Mintel` 核对绘图指令中的坐标入参、循环计数与翻转标志。[模块身份和访问器对位](mxd-terra-nextpass-scale.md#iscalebar-属性与旧尾段边界)

- `0x79467e71` 调用 `0x79454730`，传入段长 `L`（对象 `+0x248`）、细分步长（`+0x250`）和 `y=0`。`0x79467eb5` 先派发这组独立刻度图形。后续阶梯折线使用自己的符号。`0x7944bea0` 用英寸除以地图比例分母后乘 `72.0` 得到 `L`（复核常量 `0x7948eda8`），再以原始 `Subdivisions` 除 `L` 得细分步长。折线顶点的横、纵坐标进入相同的点坐标调用，这也支持以页面磅解释 `BarHeight`。[原生段长换算](mxd-layout-surrounds-20261226.md)
- `0x79467ef9–0x79467f26` 从 `(0,0)` 起笔，`0x79467f38` 把翻转标志置 1。每个区间先在当前横坐标落到选定高度，再前进到区间终点并维持该高度。下一区间复用该终点横坐标、翻转高度，形成竖直连接。最后 `0x794680ed–0x7946813c` 在末端横坐标补一次翻转。正 `BarHeight` 时，首条横段位于高层。这里的 `BarHeight` 取完整对象 `+0x2a8`。
- `0x79467f28–0x7946801a` 直接用原始有符号 `Subdivisions`（`+0xfc`）控制首段。对有效的正值 `S`，首段由 `S` 条 `L/S` 横段构成，后续长段从分划索引 1 开始，共 `Divisions - 1` 条，跨分组继续翻转。对 `S=0`，长段从索引 0 开始，共 `Divisions` 条。阶梯循环独立于 `MarkFrequency` 和 `DivisionsBeforeZero`。它们仍可影响独立刻度和标签。

## QGIS 工程写出与渲染

`QgsScaleBarRendererRegistry` 注册了 `QgsSteppedLineScaleBarRenderer`。其 `id()` 返回 `stepped`。比例尺读入时把 XML 的 `style` 原样交给注册表。已有实验中 `Stepped Line` 落到新建项默认的 `Single Box`，本轮在同次实验中用真实 ID 成功读回。[注册表](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/scalebar/qgsscalebarrendererregistry.cpp) · [布局项](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/layout/qgslayoutitemscalebar.cpp)

阶梯渲染器用 `height`（mm）确定两层间距，沿顶层和底层交替连接，在首尾及每个分段端点画竖直线。整条折线使用 `lineSymbol`，同时调用 QGIS 的默认比例尺标签路径。每个左分段宽 `L/numSegmentsLeft`，所有左分段合计占一个主分划宽度。右分段各宽 `L`。普通线刻度渲染器则在同一条基线布置分划和细分刻度。[阶梯渲染器](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/scalebar/qgssteppedlinescalebarrenderer.cpp) · [分段算法](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/scalebar/qgsscalebarrenderer.cpp) · [线刻度渲染器](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/scalebar/qgsticksscalebarrenderer.cpp)

本机 PyQGIS 4.4.1-Auckland 离屏验证。用 EPSG:3857 的 100 × 40 mm 地图项绑定比例尺，地图范围 1000 × 400 m，固定分划 200 m，`height=4` mm、`subdivisionsHeight=2` mm、`numSubdivisions=3`。主线、分划和细分符号分别用红、绿、蓝色。用 `QgsProject.write()` 生成 QGS，在对照项 XML 中换入界面名称，清除工程后用 `QgsProject.read()` 重开。用 `QgsLayoutExporter.renderPageToImage(0, dpi=254)` 对各项扫描颜色和水平、竖直线段。

| XML 配置 | 读回与像素结果 |
| --- | --- |
| `stepped`，左 3、右 2 | 读回 `stepped` 及原地图 UUID。水平两层间距 40 px。竖线起始列为 171、237、304、371、571、771，对应前三段各约 6.67 mm、后两段各 20 mm。两套刻度参数和符号可读回，渲染区只有红色阶梯。 |
| `stepped`，左 0 右 3；左 3 右 0 | 两个边界组合均读回 `stepped`，各有三条横段和四条竖线。 |
| `Line Ticks Up`，左 3、右 2 | 红色主线只有一层，绿、蓝两套独立刻度可见。 |
| `Stepped Line`，左 3、右 2 | 新建布局项读回 `Single Box`。 |

重开后将地图范围扩至 2000 × 800 m，左 3、右 2 的阶梯首尾相距由 600 px 变为 300 px，层间距仍为 40 px。可由此回归固定分划与地图联动。

## 可落地方案及边界

1. 给有效的 SteppedScaleLine 写出 `style="stepped"`、`height=BarHeight × 25.4 / 72` 及现有的 `lineSymbol`、`mapUuid` 和固定分划单位参数。有效的 `Divisions=D>0` 且原始 `Subdivisions=S>0` 时，写 `numSegmentsLeft=S`、`numSegments=D−1`。原始 `S=0` 时写左 0、右 `D`。源布局投影现同时保留由 `MarkFrequency` 裁过的细分数与原始有符号 `S`，写出层按后者裁决阶梯分段。以至少一个有效区间和有限、正的 `BarHeight` 作为首版写出条件。零高、负值、非有限值、缺字段及零分段继续走线刻度回退。官方实现的最后一个端点分支会索引前一段，避免给 `stepped` 生成左、右均为零的布局项。
2. 阶梯样式的零点由是否存在 QGIS 左分段决定。可优先转换 `S>0` 且 `DivisionsBeforeZero=1` 或 `S=0` 且 `DivisionsBeforeZero=0` 的已知组合；遇到其他组合时，可保留现有回退，或明确记录阶梯几何优先时的标签零点差异。没有针对其他 `DivisionsBeforeZero` 组合做真实 MXD 验收。
3. 对需要独立刻度的源项继续提示近似。`stepped` 绘图只消费主线符号。分划刻度高度、细分刻度高度、两个独立符号及 `MarkPosition/MarkFrequency` 在此样式中没有对应绘制路径。多个普通比例尺叠放还要解决标签、原点和刻度位置同步；静态布局折线需额外处理地图范围变化。这个缺口与阶梯轮廓可以分别验证。

本轮验证使用合成 QGS 和 QGIS 4.4.1 离屏渲染。ArcMap 10.1 源工程运行、真实 MXD 转换、阶梯上的图片线视觉效果和双软件界面人工验收仍待验证。

## 2026-12-27 实现与验证

- `ScaleLineTicks` 新增 `stepped_subdivisions` 保存原始有符号 `Subdivisions`。投影在 `MarkFrequency` 裁剪前保留该值，只在 `SteppedScaleLine` 上写入。
- `write_scalebar` 在 `Divisions` 为正、原始 `Subdivisions` 非负、`BarHeight` 为有限正数、地图与距离单位可用且源零点与 QGIS 左右分段一致时写出 `style="stepped"`，`numSegmentsLeft = S`、`numSegments = D − (S > 0)`、`height = BarHeight × 25.4 / 72`；其余组合回退 `Line Ticks …` 并输出 `layout-surround-partial`。
- `stepped` 样式不消费独立分划与细分刻度，相关高度与符号参数保留在模型中但不写出。
- `tests/output_layout/stepped_scale_line.rs` 新增 `stepped_xml_uses_raw_subdivisions_and_matches_the_source_zero`，覆盖左 3/右 2、左 0/右 3、左 3/右 0，以及零点不匹配、负细分数、零分段、零阶高五类回退。
- `cargo test --test output stepped`：5 passed、1 ignored。`qgis_api_reads_back_step_height_and_picture_line_symbols` 在 PyQGIS 4.4.1-Auckland 离屏环境读回 `style="stepped"`、左 3 右 3、`height=1.234722 mm`、地图绑定、固定分划 500 m 与三个 RasterLine 侧车。
- ArcMap 10.1 源工程运行、真实 MXD 阶梯项、阶梯上的图片线视觉效果和双软件界面人工验收仍未验证。
