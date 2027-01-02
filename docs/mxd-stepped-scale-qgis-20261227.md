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

## 独立分划和细分刻度离屏验证（基线 `edc9b56e`）

QGIS 4.4.1 原生 `stepped` 的两个独立刻度槽可以随工程读回，但渲染器只调用主线符号，一次传入整条阶梯折线。经实测，可以在主线符号内增加两个毫米单位的 `GeometryGenerator` 线图层，分别用分划和细分的线子符号绘制刻度。工程只需一个原生 `QgsLayoutItemScaleBar`，重开保留地图绑定，并继续由 QGIS 处理分划长度和比例尺标签。[阶梯渲染器](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/scalebar/qgssteppedlinescalebarrenderer.cpp) · [几何生成器](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/symbology/qgsgeometrygeneratorsymbollayer.cpp)

### 几何和符号

- **横向**。几何生成器在无要素的渲染路径里，把收到的折线作为毫米单位的 `$geometry`。首、末点横坐标相减得到全长，除以源总分划数 `D` 即当前地图下的单段长 `L`。每个刻度的横坐标为首点横坐标加上 `L` 的相应倍数。横坐标继承阶梯的实际起点，包含 QGIS 因线宽、留白和文字度量产生的偏移。
- **纵向**。原生阶梯首顶点处于底层。已有 Map.dll 10.1.0.3035 的 `0x79467e00` 证据表明独立刻度以源页面 `y=0` 为基准，阶梯首端也从此起笔。生成器按 `0x79454540` 的区间构造有向竖线，页面向上的位移在 Qt 坐标中取负。位置 0/3 向上、1/4 向下、2 居中。各类刻度分别用自己的毫米高度。分划、细分先画，阶梯原符号层随后画，重叠处采用原生绘制顺序。[源刻度函数及模块身份](mxd-layout-surrounds-20261226.md#三scaleline--steppedscaleline--线刻度比例尺)
- **频率**。按同版本反编译 `Map/79454730.c` 的分支生成横向倍数。0 无刻度。1/2 在起点、源零点和终点画分划，重复位置可合并。3 逐主分划画刻度。4 逐主分划并加首段中点。5 逐主分划并按原始 `S` 细分首段。6 逐主分划并按原始 `S` 细分全部段。5/6 在 `S<2` 时无细分。零点前的一整个主段也遵循这些规则。[原生刻度布局](mxd-layout-surrounds-20261226.md#三scaleline--steppedscaleline--线刻度比例尺)
- **符号**。每类刻度由一个生成图层及其线子符号组成，各竖线以 WKT 段汇入 `MULTILINESTRING`。几何集合只渲染第一部分，不能用于收集这批刻度。QGS 的 `<lineSymbol>` 内含 `class="GeometryGenerator"` 层。其 `Option` 映射包含 `SymbolType=Line`、`units=MM` 和 `geometryModifier`，内嵌 `<symbol type="line" name="@@0">` 形式的独立线子符号。QGIS 原生 `stepped` 的属性面板仍按原生样式暴露参数，刻度子符号位于主线符号层树内。普通 `Line Ticks` 只细分右段，且左段末端分划、起始偏移和标签另有计算路径，不宜直接作为同位置叠放方案。[线刻度渲染器](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/scalebar/qgsticksscalebarrenderer.cpp) · [分段与标签偏移](https://github.com/qgis/QGIS/blob/final-4_4_1/src/core/scalebar/qgsscalebarrenderer.cpp)

### 离屏结果

使用 `QT_QPA_PLATFORM=offscreen /usr/bin/python3 temp/stepped-independent-20261227/probe.py`。本机 PyQGIS 报告 `4.4.1-Auckland`。合成工程的 EPSG:3857 地图项为 100 × 40 mm，范围 1000 × 400 m，固定分划 200 m。红色阶梯高度 4 mm，绿色分划高度 6 mm，蓝色细分高度 2 mm。每项通过保存、清空、重开，再检查比例尺样式、地图 UUID、生成层及离屏像素。输出 QGS、PNG 和运行日志在 `temp/stepped-independent-20261227/`。

| 条件 | 分划数 / 细分数 | 像素验证 |
| --- | --- | --- |
| 单独写原生两个刻度槽，左 3、右 2 | 0 / 0 | 阶梯和标签绘制，两套刻度颜色均未出现。 |
| 生成层，频率 0 / 1 / 2 / 3 / 4 / 5 / 6，左 3、右 2 | 依次 0/0、3/0、3/0、4/0、4/1、4/2、4/6 | 检查每条刻度横坐标。例如频率 4 的唯一细分在首段 0.5L，频率 6 含首段的 1/3L 和 2/3L。 |
| 频率 4，左 0、右 3 | 4 / 1 | 原始细分数为 0 时仍画首段中点。 |
| 频率 6，左 3、右 0 | 2 / 2 | 两端及首段两个细分均绘制，末端为一个完整主分划宽度。 |
| 位置 0–4，频率 6 | 4 / 6 | 通过相对底层基线的纵向上下端点检查。细分与红色竖边重合时用较宽刻度验证。 |
| 独立绿虚线，频率 6 | 4 / 6 | 每条绿线的 1 mm 实线 / 1 mm 间隙形成三个线段；蓝线和红线维持实线。 |

范围扩大到 2000 × 800 m 后重绘，同一布局中红色阶梯跨距约由 60.3 mm 变为 30.3 mm，刻度的所有横坐标差按比例减半。254 dpi 的红色层间像素外缘高约 4.3 mm，其中包含红线笔画。两套刻度的上下端点保持原毫米偏移。扩大范围后以 381 dpi 再次通过相同检查。15 个布局项在三个渲染条件下共通过 45 组断言。127 dpi 的探索性运行中，上向细分与红色竖边重叠时有一条未通过颜色阈值计数，未据此判定该分辨率下的视觉效果。

### 最小集成范围

1. 在 `ScaleLineTicks` 和 Stepped 投影中保留原始 `MarkFrequency` 或等价的源刻度分布。现有 `subdivisions` 已折算为普通 QGIS 刻度规则，无法区分频率 5 和 6，也无法复原频率 0、1、2、3 的分划差异。现有位置投影足以表达这三个方向，因为 Stepped 调用的源基准固定为 0。
2. 在比例尺写出层，仅对已满足原生阶梯条件的项构造几何生成器，调用现有线符号写出和图片侧车登记逻辑。构造刻度数量时检查 `D × S`，限制异常输入的开销和表达式规模。刻度参数不足时保留阶梯及相应诊断。频率 0 可直接写原生阶梯。现有普通线刻度、其他布局项及解析器可沿用。
3. 补一条写出回归，覆盖 XML 嵌套符号及工程重开后的像素、距离单位、地图联动。项在 QGIS 中手工改动左右分段时，生成器里固化的源分划倍数和总数也需更新。布局项边界应考虑超出原生阶梯高度的刻度，尤其是上伸、下伸和裁剪到内容的导出。
4. 此轮验证覆盖合成工程的实线和虚线子符号。图片线、多层线、布局裁剪、矢量导出、真实 MXD 转换和 ArcMap 10.1 / QGIS 界面目视验收仍待验证。

### 转换器集成边界与回归

阶梯写出保留源 `MarkFrequency`（支持 0–6）和已知方向（0–4），独立刻度总数限制为 4096，正刻度高度限 0.000001–1000 mm。零高不生成刻度。范围外、缺字段或符号不支持时保留原生阶梯及原有独立符号槽，并按遗漏的刻度种类诊断。原生阶梯成立条件和线刻度回退沿用已有规则。这一阶段的独立图层支持单层实线、虚线和图片线。嵌套线符号复用原有序列化和工程图片登记，按实际插入的生成层顺序分配 `@@N`。

通过合成 /PageLayout、10.1 读取器和工程写出器生成 QGS，再用 PyQGIS 4.4.1-Auckland 重开及离屏扫描。实测完整分划与细分，以及分划符号缺失时仅细分以 `@@0` 读回并正常绘制。地图范围加倍后，横向间距从每段 20 mm 缩为 10 mm，细分高度保持。图片夹具确认嵌套层和原符号槽共用两张图，且两种高度的图片刻度均有离屏像素。多层和制图线符号、超出项边界的布局裁剪、矢量导出及真实 MXD 界面目视验收仍未验证。

### 多层刻度线符号

复用 10.1 `MultiLayerLineSymbol` 的已有读取与投影。每类刻度仍由一个几何生成层负责，子符号按模型顺序写出所有实线、虚线与图片线层。包含其他符号层的刻度保留原生符号槽和阶梯，生成层中省略该类刻度并报告原因。图片层复用工程登记。

合成 `/PageLayout` 的分划由蓝色实线和绿色虚线叠加，细分由红色图片线和蓝色实线叠加。经过解析、投影及 QGS 写出，两类刻度各有两个子符号层，细分原生槽与生成层共用同一张侧车。QGIS 4.4.1-Auckland 重开后读回子符号层顺序，并以 254 dpi 离屏检查两档地图范围。主分划从 20 mm 缩至 10 mm，四个符号层都在各自刻度位置留下对应颜色的像素。

### SimpleLine 刻度线型

独立刻度的 `SimpleLine` 子层沿用通用线型映射，样式 0–4 分别写出 `solid`、
`dash`、`dot`、`dash dot` 和 `dash dot dot`。此前写出层只放行实线和虚线，
点线、点划线与双点划线会被误判为不支持的符号层。样式 5（无线）与 6
（面内边框）仍由该独立刻度入口跳过并诊断。QGS 回归核对样式 2、3、4 的
实际写出，证明多层刻度符号保留原有层序和线型名称。

### 制图线刻度

独立刻度的生成层复用制图线写出逻辑，把 `CartographicLineSymbol` 主层映射为
QGIS `SimpleLine`，将刻线模板按 `Interval × mark`、`Interval × gap` 的顺序
写入以磅为单位的自定义虚线。读取器沿用 DisplayCore.dll 10.1.0.3035 的原生证据，
包括模板逐段推进函数 `0x6eb874e0`。[模板持久化与原生推进](arcmap-10.1-display-symbols-round2.md#线型模板的实段与空段)

合成布局的分划使用蓝色实线和绿色制图线，细分继续使用红色图片线和蓝色实线。
QGIS 4.4.1-Auckland 重开后，绿色层读回 3 pt 实段和 2 pt 空段。在 254 dpi、
分划为 20 mm 及 10 mm 的两档范围下，每条绿色刻度均在预期横坐标绘制，且可
观察到刻线间隙。测试经合成 `/PageLayout`、解析、投影和 QGS 写出。

66 份 10.1 介质 MXD/MXT 与仓库参考工程均通过 CLI 转换为 QGZ，由 PyQGIS
重开得到 67 个布局。模板输出的布局标签无残留动态文本标记，介质输出中没有
`stepped` 项。参考工程读回 5 个图层，当前环境中数据源均未连通。

### 沿线装饰刻度

独立刻度生成层接入 `MarkerLine`，保留装饰在多层线符号中的顺序、嵌套点符号、
`DecorationOnTop` 对应的放置参数、旋转和图片侧车。直接加入尚未支持的线符号层时，
只跳过对应刻度通道，保留原生阶梯、`style="stepped"`、主线和原生符号槽并诊断。
子符号写出失败也附加到实际生成层所在的布局诊断。

合成 `/PageLayout` 的分划含制图线和三个位置的大图片，细分含小图片与实线。
QGS 读回确认两个生成层的层顺序、首/中/尾与中点放置、旋转、嵌套图片，以及
生成层和原生刻度槽共用同一侧车。逐字节截断、非法位置比例和零图片尺寸均有回归。
QGIS 4.4.1-Auckland 离屏重开后，在分划为 20 mm 和缩放后 10 mm 两档地图范围下，
各装饰刻度均保留嵌套图片、原生符号槽和相对位置。

布局裁剪、矢量导出、真实含装饰的阶梯比例尺 MXD 和 ArcMap 10.1 / QGIS
界面目视对比仍待验证。
