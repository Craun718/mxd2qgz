# 布局装饰项补齐：组内装饰框、MapTitle、ScaleText、ScaleLine（2026-12-26）

本轮把 `/PageLayout` 中尚未进入中间模型的三类装饰物与组内装饰框接入
投影和写出：MapTitle → 文本项，ScaleText（仅 Absolute 样式）与
ScaleLine/SteppedScaleLine → 带 `ScaleBarStyle` 的比例尺项，组内
`MapSurroundFrame` 走根级同一分派。投影逻辑在
`src/mapping/layout_surrounds.rs`，比例尺写出在
`src/output/qgis_layout_surrounds.rs`；`layout_projection.rs` 与
`qgis_layout.rs` 接近行数上限，本轮没有向两者追加逻辑，只把比例尺
写出与 `esriUnits` 名称表迁出。
既有字段序与类身份沿用 [Legend/MapSurround 族记录](arcmap-10.1-legend-family.md)、
[ScaleLine 续查](mxd-terra-nextpass-scale.md) 与
[共同前缀记录](arcmap-10.1-mapsurround-bookmark.md)，本轮只补充
MapTitle 名称字段的取证、ScaleText 样式枚举与 QGIS 4.4 的结构实测。
所有测试均为合成流经真实解析器或 QGIS API 读回，**未在 ArcMap 10.1
或 QGIS 界面中人工目视验证**。

## 结论一览

| 源元素 | 中间模型 | QGIS 写出 | 只写已确认字段 | 未写出 / 未闭合 |
| --- | --- | --- | --- | --- |
| MapTitle | `TextItem`，`text` = 共同前缀名称 | `type="65641"`，`labelText` | 文本、元素名、几何 | 字体、颜色（源体没有这些字段） |
| ScaleText，Style = Absolute（0） | `ScaleBarItem{style: Numeric}` | `type="65646" style="Numeric"` + `mapUuid` | 绑定、几何 | Format、PageUnits、MapUnits、单位标签、Separator、ITextElement、INumberFormat |
| ScaleText，Style = Relative（1）/ Custom（2） | 不进入模型 | 无 | — | 格式语义未闭合，只保留诊断 |
| ScaleLine / SteppedScaleLine | `ScaleBarItem{style: LineTicks(ScaleLineTicks)}`，`stepped` 区分 Stepped | `style="Line Ticks Up/Down/Middle"` + `numSegments`/`numSegmentsLeft`/`numSubdivisions`/`height`/`subdivisionsHeight` + 三个刻度线符号（图片线层落侧车）+ 单位、分划数、单位标签 | Divisions、DivisionsBeforeZero、Subdivisions（按 MarkFrequency 裁决）、MarkPosition、两个刻度高度、BarHeight、三个 ILineSymbol、Units、UnitLabel、Division | UnitLabelPosition/Gap、LabelFrequency/Position/Gap、数字格式；Stepped 的交替阶梯几何不还原（QGIS 4.4 无阶梯样式） |
| 组内 `MapSurroundFrame` | 与根级同类元素一致 | 与根级一致 | 同根级 | —（回引子元素与组几何见第八节） |

## 一、MapTitle：名称字段就是标题文本

研究对象为 `binaries/Map.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A`，
PE32 x86，ImageBase `0x793a0000`，版本资源 10.1.0.3035，本轮重算
SHA-256 `1c0675cc3a99692686a2e9dd8aaa92a68a94b48e9419d8477e33bb57634b1bb8`。
伪代码取自研究目录 `Map/79442410.c`、`794427b0.c`、`794426f0.c`、
`794413d0.c`、`794425c0.c`，地址以 `objdump -d -Mintel` 与
`objdump -s` 复核：

- 构造函数 `0x79442410`：`0x7944243a` 把位移表 `DAT_7948a78c` 存到
  `this+0x14`；`0x794424aa` 在 `*(table+4)+0x14+this` 即
  `this+0xdc` 装入 IPersistStream 虚表 `0x7948a76c`；`0x794424c5`
  在 `this+0xd8` 写入 `table[1] − 0xc8 = 0`；`0x794424c9`/`0x794424ce`
  把字符串资源 `0x1549` 装到 `this+0x3c`。
- `.rdata` 位移表 `0x7948a78c` 实读为 `ec ff ff ff c8 00 00 00`，
  即 `[−0x14, 0xc8]`；虚表 `0x7948a76c` 的 `+0x18` 槽为 `0x794427b0`，
  `+0x1c` 槽为 `0x794427c0`（Save 跳板）。
- Load 跳板 `0x794427b0` 为 `sub ecx,[ecx-4]; jmp 0x794426f0`，IPS
  子对象前 `+0xd8` 处的调整值为 0，`0x794426f0` 收到的仍是
  `this+0xdc`。
- `0x794426f0`：空流返回 `0x80004003`；读 int16 自身版本，失败返回
  `0x80004005`；随后调用共同前缀 `0x794413d0(this)`。
- `0x794413d0` 把 String 读到 `this−0xa0`，即完整对象 `+0x3c`——
  与构造函数装入默认标题的位置相同；然后以 `DAT_79488460`（IMap）
  LoadObject 放到 `this−0xc4` 接口的 `+0x10` 槽，版本 ≥2 读 short
  到 `−0x8c`，版本 ≥3 读 32 字节包络。
- QueryBounds `0x794425c0` 以 `*(this+0x3c)−4`（AfCore String 长度）
  乘常量得到宽度，高度为常量：边界按该字符串计算。

既有原生探针（[布局扩展中的 MapTitle](mxd-page-layout-tail-20261118.md#布局扩展中的-maptitle)）
用类工厂默认构造 MapTitle 并交给 `ExtensionHelper::SaveExtensions`
原生写出，名称为 `Map Title`、IMap 槽为空，与资源 `0x1549` 的默认值
一致。据此确认共同前缀的名称字段就是标题文本；MapTitle 持久化体
只有自身版本与共同前缀，没有 TextSymbol、字体或颜色字段。

映射：`project_map_title` 生成 `TextItem { name: 元素名, text:
common.name, font: None, color: None }`。元素名沿用装饰框规则
（`BaseFrameElement` 名称，为空时回退共同前缀名称）。写出复用现有
文本项写出，字体缺省时输出 `layout-text-font-unavailable`。

## 二、ScaleText：字段语义与可闭合范围

### 类型库复核

用 `temp/round3-labels/memberdump.exe`（Wine `LoadTypeLibEx` +
`ITypeInfo::GetVarDesc/GetFuncDesc`）读取安装介质提取的
`esriCarto.olb.392FE3A8_65C9_4463_A15B_89F00F8F3FE8`，SHA-256
`b95e4a043c5776c41cee5601be0400a77a61cb1f4475b8bd2a5c43f4893cc51c`，
与 [10.1 原生文件基线](arcmap-10.1-native-baseline.md) 登记一致。
过滤 `ScaleText` 的输出保存在 `temp/probe-layout-surrounds/carto-scale-text.txt`
（`temp/` 不入库）：

| 类型 | 标识 | 本轮读到的成员 |
| --- | --- | --- |
| 686 `esriScaleTextStyleEnum` | `{47305C77-8868-11D2-87DD-0000F8751720}` | `VAR_CONST` `esriScaleTextAbsolute=0`、`esriScaleTextRelative=1`、`esriScaleTextCustom=2` |
| 687 `IScaleText` | `{7A3F91F0-B9E3-11D1-8756-0000F8751720}` | Style get oVft 136（0x88）、Format 152、PageUnits 168、MapUnits 184、PageUnitLabel 200、MapUnitLabel 216、NumberFormat 232 |
| 688 `IScaleText2` | `{A2FE2D0C-BD0E-452F-B903C6A80FFC94E6}` | 在 IScaleText 之后追加 Separator get oVft 248（0xf8） |
| 773 coclass `ScaleText` | `{7A3F91DC-B9E3-11D1-8756-0000F8751720}` | 实现 IScaleText 与 IScaleText2 |

工具打印 GUID 时只输出 Data4 的前 3 字节（`87DD00`、`875600`、
`B903C6`）；表中完整 Data4 按既有记录与 ArcObjects 公开标识补全，
枚举的后 5 字节未经工具直接输出证实。成员顺序与
[ScaleText 的公开格式属性](arcmap-10.1-legend-family.md#scaletext-的公开格式属性)
的 getter 对位一致（Style `0x79456f90`、Format `0x79457010`、
PageUnits `0x794570a0`、MapUnits `0x79457130`、PageUnitLabel
`0x79457180`、MapUnitLabel `0x794571b0`、Separator `0x794573b0`）。

### 默认初始化的旁证

默认初始化 `0x79455df0`（`Map/79455df0.c`）把 PageUnits（`+0xf8`）与
MapUnits（`+0xfc`）经 `esriUnits::AsString` 写入 PageUnitLabel
（`+0x100`）与 MapUnitLabel（`+0x104`）；Style（`+0xf0`）为 0 时把
Separator（`+0x108`）设为 `":"`，否则用资源 `0x153b` 格式化既有串。
这与「Absolute 以冒号连接 1 与比例分母」相容，但只是间接证据。

### 映射裁决

- Absolute（0）：ArcObjects 公开约定为显示地图比例 1:N，与 QGIS
  `Numeric` 样式相同，映射为 `ScaleBarItem { style: Numeric,
  divisions/units/unit_label/division: None }` 并附说明。Format、
  PageUnits、MapUnits、两个单位标签、Separator、ITextElement 与
  INumberFormat 没有 QGIS 对应字段，不写出。
- Relative（1）/Custom（2）：Format 占位符与 PageUnits/MapUnits/标签
  的组合语义未闭合，只保留诊断「ScaleText 样式 N 的格式语义未闭合」，
  不进入模型。
- `style()` 为 `None`（读取在 Style 之前停止）同样只保留诊断。

## 三、ScaleLine / SteppedScaleLine → 线刻度比例尺

类身份、Load/Save 跳板与字段序见 [ScaleLine 续查](mxd-terra-nextpass-scale.md)：
ScaleLine `{6589F140-F7F7-11D2-B872-00600802E603}`、SteppedScaleLine
`{6589F141-F7F7-11D2-B872-00600802E603}`，基类 Load `0x79451120`，
线段尾段 `0x79454ee0`；Stepped 的 Load/Save 实体为 `0x794682d0` /
`0x79468360`，其内部读写调用点 `0x79468340` / `0x794683d1` 在共享尾段
之后处理 8 字节 BarHeight（旧记录把内部调用点误写为实体地址）。基类段与四个
填充比例尺子类同构，IScaleBar（`6DFAE8E2-ECAA-11D0-8682-0000F8751720`）
getter 按 MSFT TypeInfo oVft 与 objdump 复核：

| IScaleBar 属性 | oVft | getter | 基类 Save 成员 | 读取器原始名 |
| --- | ---: | ---: | ---: | --- |
| Division | 0x34 | `0x7944f920` | `−0xec`（v4 起）/ `−0x17c` | `base_tail_double` / `base_double_a`，经 `division()` |
| Divisions | 0x3c | `0x7944f9d0` | `−0x174` | `base_shorts` 首 2 字节 |
| DivisionsBeforeZero | 0x44 | `0x7944fa50` | `−0x172` | `base_shorts` 第 2 项 |
| Subdivisions | 0x4c | `0x793a1070` | `−0x170` | `base_shorts` 第 3 项 |
| Units | 0x54 | `0x7944fb10` | `−0x16c` | `base_int_a` |
| UnitLabel | 0x5c | `0x794573b0` | `−0x168` | `base_string` |

映射（`project_scale_line`，2026-12-26 刻度细节落地）：生成
`ScaleBarItem { style: LineTicks(ScaleLineTicks { stepped, position,
divisions_before_zero, subdivisions, division_mark_height,
subdivision_mark_height, bar_height, line_symbol, division_mark_symbol,
subdivision_mark_symbol }), divisions, units, unit_label, division }`。
`divisions` 取 `base_shorts` 首 u16，`units` 取
`esri_units_name(base_int_a)`，`unit_label` 取 `base_string`，`division`
取 `line.division()`；Units 不在 10.1 `esriUnits` 枚举时 `units` 为
`None` 并输出诊断。`stepped` 由 `kind == SteppedScaleLine` 置位。

### IScaleMarks 原生证据（Map.dll 10.1.0.3035）

刻度尾段（Load `0x794537f0`）在三个 ILineSymbol 槽（横线、
DivisionMarkSymbol、SubdivisionMarkSymbol）之后依次保存两个 double
（DivisionMarkHeight、SubdivisionMarkHeight，磅）、MarkPosition（int32）
与 MarkFrequency（尾段版本 ≤ 1 时由标志生成 0 / 5，版本 2 起为 int32）。
SteppedScaleLine 在共享尾段之后再保存 IScaleBar.BarHeight（见下节）。相关函数：

| 函数 | 地址 | 机器码语义 |
| --- | ---: | --- |
| `IScaleBar::put_DivisionsBeforeZero` | `0x7944fa80` | `param_2 < 0` 钳为 0 后存 `+0x22`（完整对象 `+0xfa`）；无上限检查 |
| `get_DivisionsBeforeZero` / `get_Subdivisions` | `0x7944fa50` / `0x793a1070` | 读 `+0x22` / `+0x24`（完整对象 `+0xfa` / `+0xfc`） |
| `IScaleMarks::get_MarkPosition` / `get_MarkFrequency` | `0x794570a0` / `0x79457130` | 读 `+0x20` / `+0x24` |
| 单刻度绘制 | `0x79454540` | 按 MarkPosition 取 y 区间：0 从 y 到 y+h；1 从 y−h 到 y；2 以 y 为中心 ±h/2；3 从 0 到 h；4 从 −h 到 0 |
| 刻度布局 | `0x79454730` | 按 MarkFrequency 分支，见下；调用方 `0x79453540` 传入段长 `+0x248` 与细分步长 `+0x250`（其计算点本轮未追到） |
| 左端标签 | `0x794522a0` | 取 DivisionsBeforeZero × 段长 `+0x248`；由此 Divisions 是总段数 |

`0x79454730`（this 为 IScaleMarks 子对象，`+0x24` 为 MarkFrequency；
Divisions、Subdivisions、DivisionsBeforeZero 经 IScaleBar vtable
`+0x3c`/`+0x4c`/`+0x44` 取回）：

- 0：不画任何刻度。
- 1 / 2（One / MajorDivisions）：只画起点 0、零点 DivisionsBeforeZero × L
  （非 0 时）与终点 Divisions × L 三条分划刻度。
- 其余：先在 0..Divisions × L 逐段画 Divisions + 1 条分划刻度（要求
  `(ushort)Divisions < 0x8000`，即有符号非负；负值一条也不画），再按频率
  细分：3 只画分划刻度；4（DivisionsAndFirstMidpoint）只在首段中点
  `L × DAT_7948ede0`（0.5）画一条，不读 Subdivisions；
  5（DivisionsAndFirstSubdivisions）只在首段从步长 `+0x250` 起以同一步长
  画 `i = 1..S−1` 条；6（DivisionsAndSubdivisions）对 `0..Divisions−1`
  每段各画 `S−1` 条。5 / 6 要求 Subdivisions ≥ 2（有符号 short 比较，
  负值不画）。

### IScaleBar.BarHeight 与 Stepped 绘制语义（2026-12-27 补充）

对象布局与属性访问沿用 [ScaleLine 续查](mxd-terra-nextpass-scale.md)：
SteppedScaleLine 的 IScaleBar 子对象在完整对象 `+0xd8`，`BarHeight`
get/put（oVft `0xac`/`0xb0`）经跳板 `0x79450370`/`0x794503b0` 与主虚表
`0x7948e0b4` 的 `+0xd8/+0xdc` 进入 `0x79467a60`/`0x79467a70`，读写完整
对象 `+0x2a8` 的 double；持久化子对象在 `+0x268`，其成员 `+0x40` 即该
值。Load 实体 `0x794682d0` 在 `0x79468340` 调用 `AfStreamRead` 读 8 字节
到子对象 `+0x40`，Save 实体 `0x79468360` 在 `0x794683d1` 调用
`AfStreamWrite` 写出同一成员。put 不做校验，只写入。

绘制函数 `0x79467e00`（objdump 复核）先调用刻度布局 `0x79454730`，
随后分三段画横线：左零点段按细分步长 `+0x250` 循环（`0x79467fac`），
右主段按段长 `+0x248` 循环（`0x794680c9`），末段再读一次。三处分别在
`0x79467f58`、`0x79468030`、`0x794680f4` 读取 `[ebx+0x2a8]`；当
`0x23(%esp)` 的标志为 0 时改用 `0.0`。标志在 `0x79467fe5` 与
`0x794680bd` 由 `sete` 翻转，因此相邻阶梯横线的基线在 `0.0` 与
`BarHeight` 之间交替。单刻度绘制 `0x79454540` 使用
DivisionMarkHeight/SubdivisionMarkHeight，与 BarHeight 的语义不同：
BarHeight 是相邻阶梯横线的纵向偏移，不是刻度线自身长度。

单位边界：绘制指令只证明几何偏移，未直接证明单位。磅按 ArcObjects
`IScaleBar.BarHeight` 的约定与既有 DivisionMarkHeight 裁决取值，未由
10.1 运行取证确认。

QGIS 4.4 没有阶梯刻度样式（`Stepped Line` 读回回退 `Single Box`）。
写出层以 `max(DivisionMarkHeight, BarHeight)` 换算 `height`
（× 25.4 / 72），`subdivisionsHeight` 仍只取 SubdivisionMarkHeight；
负值、NaN、Inf 不参与近似并说明，不还原交替基线。

### QGIS 侧对照（PyQGIS 4.4.1，第五节）

- `numSegmentsLeft` 段各画成半段宽；`numSubdivisions = N` 只细分零点右侧
  各段（每段 N − 1 条），`N ≤ 1` 不画；`numSegments = numSegmentsLeft = 0`
  时整条不画；`height` / `subdivisionsHeight` 以毫米保存。
- 线刻度样式只有 `Line Ticks Up / Down / Middle` 三个方向，没有阶梯样式：
  `Stepped Line` 读回回退 `Single Box`。

### 裁决

| 10.1 字段 | 模型 / 写出 | 说明 |
| --- | --- | --- |
| DivisionsBeforeZero | `divisions_before_zero: Some(u16)`；写出 `numSegmentsLeft = min(值, Divisions)`、`numSegments = Divisions − numSegmentsLeft` | 负值按 putter 钳 0 并说明；大于 Divisions 时右侧 0 段并说明；非 0 时说明 QGIS 半段宽且不细分左段 |
| Subdivisions + MarkFrequency | `subdivisions: Option<u16>` → `numSubdivisions` | 0/1/2 → 0；3 → 0；4 → 2；5/6 且 ≥ 2 → 原值；5/6 且 < 2 → 0；枚举外 → 0。与 10.1 不一致处逐项说明 |
| MarkPosition | `position`：0/3 → Up、1/4 → Down、2 → Middle；枚举外 → Middle | 按 ArcObjects 页面 +y 向上的约定，未由 10.1 运行取证确认；非 Middle 与枚举外时说明 |
| DivisionMarkHeight / SubdivisionMarkHeight | 磅 → `height` / `subdivisionsHeight`（× 25.4 / 72） | 非有限或负值不写出并说明 |
| 三个 ILineSymbol 槽 | → `<lineSymbol>` / `<divisionLineSymbol>` / `<subdivisionLineSymbol>` | 图片线层经共享侧车写出为 `RasterLine`；非线符号在登记图片前跳过并说明 |
| BarHeight（Stepped） | `bar_height: Option<f64>`（磅）；`height = max(DivisionMarkHeight, BarHeight)` | 非有限或负值不参与并说明；QGIS 4.4 无阶梯样式，不还原交替基线 |

## 四、组内装饰框

`GroupChild10_1::SurroundFrame` 此前在 `group()` 中被跳过。本轮让
`group()` 接收根级「地图框键 → 数据框序号」表并在嵌套组中递归传递，
`SurroundFrame` 臂调用与根级相同的 `surround_frame()`：关联数据框依次
取装饰物 IMap 回引、内嵌 MapFrame 与 IMapFrame 回引所指根地图框，几何取
装饰框自身 `bounds`，名称与写出同根级。子元素直接使用自身几何，与组内
既有文本、地图框一致；组的几何槽与变换不进入模型。`Indirect` 子元素
的遍历与组几何槽的取证见第八节。

## 五、QGIS 4.4 布局项结构实测

PyQGIS `4.4.1-Auckland`（`Qgis.QGIS_VERSION`），`/usr/bin/python3`
offscreen。探针脚本 `temp/probe-layout-surrounds/probe.py`
（`temp/` 不入库）用 `QgsLayoutItemScaleBar.setStyle` 写出八种样式，
再以 `QgsProject.read()` 读回：

- `QgsLayoutItemScaleBar` 为 `<LayoutItem type="65646" …>`。`style`
  为可读字符串：`Single Box`、`Double Box`、`Line Ticks Middle`、
  `Line Ticks Down`、`Line Ticks Up`、`Numeric` 原样往返；
  `Stepped Line` 与 `Hollow` 在 4.4 读回时回退为 `Single Box`。
  PyQGIS 的 `style()` 返回字符串，4.4 没有 `Qgis.ScaleBarStyle` 枚举。
- 其余属性：`mapUuid`（驼峰）、`unitType`、`unitLabelString`、
  `numSegments`、`numSegmentsLeft`、`numSubdivisions`、
  `numUnitsPerSegment`、`segmentSizeMode`、
  `numMapUnitsPerScaleBarUnit`。`unitType` 字符串沿用既有
  `esri_units_to_qgis` 映射。
- 自闭合的 `<LayoutItem … style="Numeric"/>`（无 `<numericFormat>`
  子元素、无单位与分划属性）读回通过。
- 读入时非 Numeric 比例尺按刻度标签内容放大尺寸（本轮观察为
  120.6×14.4 mm），与既有 Single Box 夹具一致；读回测试只断言位置与
  「不小于请求尺寸」。
- 刻度细节（2026-12-26 探针 `/tmp/probe-scale-xml.py`、
  `/tmp/probe-scale-ticks.py`，经 `QgsLayoutExporter` 写出 `.qgs` 后
  检索；脚本未入库）：`writeXml()` 在 `<LayoutItem …>` 起始标签写
  `height`、`numSegments`、`numSegmentsLeft`、`numSubdivisions`、
  `style`、`subdivisionsHeight`，单位均为毫米；子元素依次为
  `<lineSymbol>`、`<divisionLineSymbol>`、`<subdivisionLineSymbol>`，
  之后才是填充样式的 `<fillSymbol1>`/`<fillSymbol2>`。
  PyQGIS 读回接口：`numberOfSegments()`、`numberOfSegmentsLeft()`、
  `numberOfSubdivisions()`、`height()`、`subdivisionsHeight()`、
  `lineSymbol()`、`divisionLineSymbol()`、`subdivisionLineSymbol()`。
- 渲染探针（300 dpi，segs=4 left=2 subs=3，三个符号各用不同颜色）：
  左段 2 段总宽等于右段 1 段（半段宽），细分刻度只出现在零点右侧
  各段（每段 2 条），左段没有；`subs ≤ 1` 不画细分刻度；
  `segs = 0 且 left = 0` 整条不画，`left = 2` 仍画左段与分划刻度；
  `Line Ticks Up / Down / Middle` 的刻度分别位于基线上方、下方与两侧。
  刻度线符号只用于 `Line Ticks *`，`Single Box`/`Double Box`/`Numeric`
  渲染时不出现三种颜色的像素。
- `QgsLayoutItemLabel` 为 `type="65641"` + `labelText` +
  `<text-style>`，现有 `write_text` 已覆盖。

## 六、实现与测试

| 文件 | 改动 |
| --- | --- |
| `src/model/layout.rs` | `ScaleBarItem` 新增 `style: ScaleBarStyle`；枚举 `Bar`/`Numeric`/`LineTicks(ScaleLineTicks)` 与 `qgis_style()`；`ScaleLineTicks` 承接 `stepped`、`position`、`divisions_before_zero`、`subdivisions`、两个刻度高度、`bar_height` 与三个线符号（2026-12-26、2026-12-27） |
| `src/mapping/layout_surrounds.rs`（新） | MapTitle/ScaleText/ScaleLine 投影；`esri_units_name` 自 `layout_projection.rs` 迁入；`project_scale_line` 按第三节的裁决填充 `ScaleLineTicks`，`project_divisions_before_zero` / `project_mark_position` / `project_subdivisions` / `project_mark_height` 逐项说明（2026-12-26） |
| `src/mapping/layout_projection.rs` | 三类元素改调新模块；`group()` 迁入 `layout_groups`；填充比例尺标 `Bar` |
| `src/mapping/layout_groups.rs`（新） | 组遍历、回引子元素与根级回引槽的说明（第八节） |
| `src/mapping.rs` | 登记 `layout_groups` 模块 |
| `src/output/qgis_layout_surrounds.rs`（新） | `write_scalebar`（自 `qgis_layout.rs` 迁入）写 `style`，Numeric 自闭合；`esri_units_to_qgis`；`write_line_ticks` 写 `numSegments`/`numSegmentsLeft`/`numSubdivisions`/`height`（`max(DivisionMarkHeight, BarHeight)`）/`subdivisionsHeight`，`write_line_symbols` 按第五节顺序写三个刻度线符号，图片线层登记到工程共享侧车（2026-12-26、2026-12-27） |
| `src/output/qgis_layout.rs` | 删除迁出的两个函数，分派到新模块 |
| `src/maps/mxd_maps.rs` | 布局汇总诊断文案更新 |
| `tests/output/qgis_layout_scale_title.rs`（新）、`tests/fixtures/qgis/verify_layout_scale_title.py`（新） | 投影、写出与 QGIS API 读回 |
| `tests/output_layout/stepped_scale_line.rs`（新） | BarHeight 的正常/非法值投影、`max` 高度近似与细分高度隔离、三个图片线层的侧车去重、非线符号在读取器与写出层的处理，以及 QGIS 4.4 API 读回（2026-12-27） |
| `tests/output/qgis_layout_surrounds.rs` | 助手改 `pub(crate)`，`scalebar_item()` 补 `style: Bar` |
| `tests/maps/page_layout_groups.rs`（新） | 组子元素几何、回引说明与参考样本冒烟（第八节） |

测试（`tests/output/qgis_layout_scale_title.rs`）：

- 参考样本 `samples/测试底图.mxd` 的 `/PageLayout` 没有装饰框与组元素，
  投影测试用合成 `/PageLayout`（`/Maps` 沿用样本，根 Map 键 29）：
  1 个回引根地图框、MapTitle、Absolute/Relative 两个 ScaleText、
  ScaleLine 与 1 个组，组内含经 IMapFrame 回引到根地图框的 Legend
  装饰框。断言 items 顺序、几何、绑定、`style` 与诊断文本。
- 写出测试断言 `style="Numeric"` 无单位/分划属性，
  `Line Ticks Middle` 写 `unitType="meters"`、`numSegments="2"`、
  `numSegmentsLeft="2"`、`numSubdivisions="3"`、`height="1.763889"`、
  `subdivisionsHeight="0.705556"`（5 / 2 磅）与三个刻度线符号子元素，
  MapTitle 写 `labelText`；`to_qgs` 诊断码全部登记。
- 刻度细节（2026-12-26）：`line_ticks_write_segments_heights_and_symbols`
  用 Stepped + Down 核对 Divisions 5 → `numSegments="3"` /
  `numSegmentsLeft="2"`、细分 4、7.2 / 3.6 磅与三个子元素的顺序和颜色；
  `scale_line_tick_details_project` 以合成 `/PageLayout`（1 个地图框 +
  17 条比例尺线，体键互不相撞）经真实读取器表驱动核对 Divisions 3、
  绑定、单位、几何、`style` 与逐项说明（基线、负 DivisionsBeforeZero、
  大于 Divisions、MarkFrequency 0/1/2/3/4/5/6/9、Subdivisions 1 与负值、
  MarkPosition 7、Divisions 负、Stepped、三个符号、高度负与 NaN）；
  `scale_line_segment_edges_write_qgis_xml` 核对 Divisions `0x8000` →
  0/0 段并说明、DivisionsBeforeZero 5 > Divisions 3 → 0/3 段，以及没有
  细分数、高度与符号时不写对应属性。
- `qgis_api_reads_back_title_and_scale_items`（`#[ignore]`）经
  `write_project` 与 `verify_layout_scale_title.py` 读回：样式字符串、
  `linkedMap`、左 2 右 2 段、细分 3、两个刻度高度（磅 → 毫米）、三个
  刻度线符号的颜色与线宽、Meters/「米」、FitWidth、标题文本与位置，
  并在 300 dpi 渲染页上检查三块区域有暗像素。
- BarHeight 与图片侧车（2026-12-27，`tests/output_layout/stepped_scale_line.rs`）：
  `stepped_bar_height_projects_valid_and_invalid_values` 用 5 条比例尺线
  （普通线、8.5 磅、−1、NaN、Inf，体键间距 300 避免与包络键 +100 相撞）
  经真实解析器核对模型值与诊断；`height_uses_larger_step_or_division_height_and_keeps_subdivision_height`
  核对 `max` 近似、仅 BarHeight、仅 DivisionMarkHeight 与
  `stepped + BarHeight 缺失` 的回退，以及细分高度不被覆盖；
  `picture_line_symbols_share_project_images_sidecar` 核对三个槽的
  `imageFile` 指向 `{主干}_images/` 且相同字节只落一个文件；
  `non_line_picture_symbol_is_not_written_or_registered` 核对读取器在
  ILineSymbol 槽遇到 PictureFillSymbol 时整体拒绝该比例尺，写出层对
  模型中的非线符号不写子元素、不登记图片；
  `qgis_api_reads_back_step_height_and_picture_line_symbols`（`#[ignore]`）
  经 PyQGIS 4.4.1 读回 `Line Ticks Up`、8.5 磅 → 2.998611 mm、2 磅细分
  高度，以及三个 `QgsRasterLineSymbolLayer` 的侧车路径。

## 七、未解决问题

1. ScaleText Relative/Custom 的格式化路径及 Absolute 分支已由静态取证
   闭合（见[第十节](#十scaletext-格式化maptitle-绘制字体与-esriunknownunits2026-12-26-静态取证补充)），
   尚未做 10.1 运行取证或人工验收，Relative/Custom 仍未接入模型/写出。
2. ScaleLine 刻度细节已按第三节裁决写出，BarHeight 与图片线层侧车已在
   2026-12-27 接入；剩余缺口：UnitLabelPosition/Gap、LabelFrequency/
   Position/Gap 与数字格式未写出；MarkPosition 的页面 y 方向只依据
   ArcObjects 约定，未由 10.1 运行取证确认；BarHeight 的单位（磅）未由
   绘制指令直接证明，且 QGIS 4.4 无阶梯样式，交替基线几何不还原；
   四个填充比例尺子类的 DivisionsBeforeZero/Subdivisions 尚未按同一
   裁决接到 `Bar` 样式。
3. MapTitle 没有字体与颜色字段；静态取证已确认其绘制直接沿用宿主
   `IDisplay::hDC` 当前字体与文本颜色（见[第十节](#十scaletext-格式化maptitle-绘制字体与-esriunknownunits2026-12-26-静态取证补充)），
   未做 10.1 运行取证；当前仍按无字体文本写出。
4. 根级 `other_elements` 与组内 `GroupChild10_1::Element` 中的
   MarkerElement、LineElement、PolygonElement 已保留元素体，但仍未投影
   为带符号的布局项；没有 QGIS 对应项的三类已逐元素说明（见
   [第九节](#九没有-qgis-对应项的元素)）。
5. 无子类的 Scalebar 仍未进入模型，只保留诊断。
6. `esriUnknownUnits`（0）在绑定地图与单位换算中的原生行为已由静态
   取证闭合（见[第十节](#十scaletext-格式化maptitle-绘制字体与-esriunknownunits2026-12-26-静态取证补充)），
   未做 10.1 运行取证；具体单位下的 `Division` 存储单位已于 2026-12-27
   由 `Map.dll` `0x7944bea0` 纠正并放开固定分划写出（见第十一节）。
7. 以上均未在 ArcMap 10.1 与 QGIS 界面人工目视验证，也没有含这些元素
   的真实 MXD 样本。

## 八、组元素的几何槽与回引子元素

研究对象为 `GraphicElements.dll`（10.1.0.3035，SHA-256
`f24451c8bf25cce7c1906ea67e5fa3ce351b8f9918c6ddcd2a40083151f77ae9`）。
伪代码取自 Ghidra 工程
`temp/goal-ink-audit/ghidra-project/GraphicElements10_1` 的反编译
（`temp/group-element-audit/*.c`）；下文 `P` 指组对象的持久化部分
（对象 `+0x24`）。

### 持久化几何槽

- `Load` `0x75035ef0`：对每个子元素执行 `LoadObject(IID_IElement)`，
  非空即加入 `P+0x130` 的数组（缓冲 `P+0x134`，计数 `P+0x138`）；
  版本 >2 时再 `LoadObject` 一个 IGeometry 到 `P+0x118`（对象
  `+0x13c`）。`Save` `0x75035ff0` 对称。
- `Draw` `0x75035560`（`this` = 对象 `+0x18`）：先
  `DisplayHelper(display, refScale = obj+0x60)` 并画背景；草稿模式走
  `DrawDraftMode`，否则遍历子元素（计数 `this+0x144`，数组
  `this+0x140`）调用 `IElement::Draw`（虚表 `+0x24`），传入同一个
  display，**不读取持久化几何槽，也不对子元素施加变换**；最后画前景。
- `FUN_75037090` 重建 `P+0x118`：先清空几何（虚表 `+0x20`）；计数 >0
  时用 `DisplayHelper`（display `obj+0x58`，refScale `obj+0x60`）建立
  显示变换，逐个子元素调用 `FUN_75034410` 收集几何并合并（虚表
  `+0x1c`），空间参考工厂码不同时投影，再以
  `RectShapeElement::GetOutputSpatialRef` 设空间参考（虚表 `+0x18`）
  并简化（虚表 `+0x30`）。触发点：`FUN_75037f50` 在 display 已设
  （`+0x58`）、保护位（`+0x168`）未置且几何为空或脏位 `+0x169` 置位
  时；`FUN_750380b0`（`get_Geometry` `0x75035320` 的 `IsEmpty` 分支 →
  `FUN_75037370`）与 `FUN_75038130`（display 变更 → `FUN_75037750`）。

结论：版本 ≥3 的 IGeometry 槽是由子元素几何合并出的包围盒缓存，只
服务 `get_Geometry`、命中测试与选择，绘制不经过它。转换器无需还原组
变换，子元素按自身几何投影即为原生绘制结果；组本身不进入模型。

### 回引子元素

- `GroupChild10_1::Indirect` 是 `LoadObject(IID_IElement)` 命中已登记
  键的结果：SystemCore 10.1.0.3035 `0x7ffd0063`–`0x7ffd007d` 对命中的
  键直接查询已登记实例的接口，流中没有对象体（见
  [布局尾段记录](mxd-page-layout-tail-20261118.md#已登记元素回引的声明边界)）。
  得到的是此前已读入的同一元素，几何与原元素相同，再投影一次会生成
  重复项。
- 投影前先收集「本布局逐个投影过的元素键」（根级各列表与组内递归，
  含投影失败但已说明的元素）。回引目标在集合内或为空槽时不输出；
  否则说明挂在所属组上（`布局元素键 K 未完整投影：组子元素槽回引键
  … 不是本布局已投影的元素，未投影`）。根级 `indirect_elements` 用
  同一判定，说明挂在布局上（`布局：/PageLayout 元素 N 槽回引键 …`）。
- 新对象出现在该槽按读取器契约不可达（`read_group` 对新对象直接读体
  并归入 `Element`），保留分支只给出「体未读取」的说明。

### 测试

- 新增 `tests/maps/page_layout_groups.rs` 3 项（后续在同一文件追加的
  2 项见第九节），合成 `/PageLayout`
  （`/Maps` 沿用样本，根 Map 键 29；只有元素段、没有尾段，尾段错误
  不在断言内）经真实解析器与投影：
  1. 根地图框、版本 3 组（内含嵌套地图框、回引根地图框、空槽，几何槽
     Envelope `[0,0,1,1]`）、根级回引嵌套地图框：子元素按自身几何得
     两个地图框 `(2,2,20,15)` 与 `(3,3,7,7)`，组几何不参与，无回引
     说明。
  2. 组内空槽与回引 `/PageLayout` 根键 1（已登记但不是元素）、根级
     回引键 1：输出组与根级两条说明，地图框仍投影。
  3. 参考样本 `/Maps` + `/PageLayout` 无回引说明。
- 参考样本没有组元素；未在 ArcMap 10.1 / QGIS 界面目视验证。

## 九、没有 QGIS 对应项的元素

此前根级 `PageFrame::Other` 不带键与体，Marker、Line、Polygon 与三维、
墨迹元素读完即丢；组内 `GroupChild10_1::Element` 的兜底分支同样静默。
本节只处理其中没有 QGIS 对应项的三类，其余三类保留元素体等待映射。

### 原生与 QGIS 证据

- 三类都是 `GraphicElements.dll` 10.1.0.3035 的 IElement 实现，读取器
  已闭合（证据见
  [依赖尾段记录](arcmap-10.1-dep-tail.md#三维图形容器中的-multipatchelement)）：
  MultiPatchElement CLSID `E91AE5C9-2C16-11D4-80E2-00C04FA0ADF8`，Load
  `0x75052f50` / Save `0x75053050`；Text3DElement CLSID
  `B9865D0B-EB37-11D4-A116-00508BD60CB9`，Load `0x75061e80` / Save
  `0x750620b0`；InkGraphic CLSID `F42249E8-6280-4CE2-A779-45691B68274A`，
  Load `0x7503b930` / Save `0x7503bdc0`。
- QGIS 4.4.1-Auckland 的 `QgsLayoutItemRegistry.populate()` 登记的布局项
  类型（`/usr/bin/python3` offscreen 实测）：65637 Group、65638 Page、
  65639 Map、65640 Picture、65641 Label、65642 Legend、65643 Shape、
  65644 Polygon、65645 Polyline、65646 Scalebar、65647 Frame、65648
  HTML、65649 Attribute Table、65650 Text Table、65652 Fixed Table、
  65653 Marker、65654 Elevation Profile、65655 Chart。没有三维图形、
  三维文字或墨迹项；用文本、形状或图片近似无法承载源语义，故不近似，
  逐元素说明。

### 读取与投影

- `PageFrame::Other(u32, Box<ElementBody10_1>)` 保留键与体，
  `PageLayoutElements10_1::other_elements` 按出现顺序保存根级的
  Marker、Line、Polygon、MultiPatch、Text3d、InkGraphic 元素体。
- `mapping/layout_groups.rs` 的 `unprojected_body_reason` 对三类各给出
  一条说明；根级由 `note_root_unprojected` 挂在元素自身的键上，组内
  `Element` 子元素挂在子元素键上（`布局元素键 K 未完整投影：…`）。
  `projected_element_keys` 把已说明的三类计入，回引它们的槽不再重复
  说明；Marker、Line、Polygon 尚未投影，其回引仍按「未投影」报告。
- ParagraphTextElement 缺 TextElement 体时读取器以 `Unsupported` 拒绝
  该体，整段布局输出「/PageLayout 根未解析」而不投影，不会静默进入
  投影层；投影层的同名说明只是防御分支。这一整段失败的既有行为本轮
  未改。

### 测试

`tests/maps/page_layout_groups.rs` 追加 2 项，合成 `/PageLayout` 沿用
样本 `/Maps`：

1. 根级 MultiPatch、Text3d、InkGraphic 与回引 MultiPatch 的槽：三个
   元素体按序保留在 `other_elements`，回引归入 `indirect_elements` 且
   不重复说明，三条说明挂在 31301–31303 上，地图框仍投影。
2. 版本 3 组内的 InkGraphic 与回引它的槽：子元素为 `Element` 与
   `Indirect(BackReference)`，只有一条说明挂在 31303 上，组内不产生
   布局项。

参考样本测试追加「没有对应项的说明为空」。合成字节沿用三维容器研究
测试的构造；InkGraphic 内联几何体不带对象头也没有键，记录以几何类型字
开头（点 1、折线 3），测试首次把键写进了声明长度位置，已改正。参考
工程与 84 份本地 MXD 没有 InkGraphic，三类均未在 ArcMap 10.1 / QGIS
界面目视验证。

## 十、ScaleText 格式化、MapTitle 绘制字体与 `esriUnknownUnits`（2026-12-26 静态取证补充）

本节记录针对 `Map.dll` 与 `AfCore.dll` 的机器码一级静态取证结果，
用于闭合第七节第 1、3、6 项的原生实现语义。**尚未执行 ArcMap 10.1
运行取证或人工目视验收。**

### 取证模块与 SHA-256

| 模块 | 文件名 | 版本 | SHA-256 |
| --- | --- | --- | --- |
| `Map.dll` | `Map.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A` | 10.1.0.3035 | `1c0675cc3a99692686a2e9dd8aaa92a68a94b48e9419d8477e33bb57634b1bb8` |
| `AfCore.dll` | `AfCore.dll.017F52BF_20D0_487A_A583_436DA6406CFF` | 10.1（同批安装介质提取） | `031858c414c0105b3b978c754f3d0f31ba1d98f15d44ff15b1589c9adcc47c17` |

### 1. ScaleText Relative/Custom 格式化

- 分发函数 `Map.dll` `0x79456c80` 按 `Style` 派发：`Style == 0`
  （`esriScaleTextAbsolute`）转入 `0x79456920`；否则（`Style == 1`
  `Relative` 与 `Style == 2` `Custom`）共用 `0x79456a70`。
- `Format (+0xf4)` 从未被绘制或格式化路径读取。
- `0x79456a70` 通过 3 次 `AfCore!ConvertUnits` 换算比例值，经
  `INumberFormat` 格式化后，按
  `1 {PageUnitLabel}{Separator}{numStr} {MapUnitLabel}` 拼装
  （RTL 场景下附加 LRM）。
- 默认初始化 `0x79455df0` 中，`Style != 0` 的默认 `Separator`
  为 `" = "`。

### 2. MapTitle 字体来源

- `MapTitle::Draw`（`Map.dll` `0x79442600`）不持有 `ITextSymbol`，
  不选择字体也不设置文本颜色，直接调用
  `USER32!DrawTextW(hdc, str, len, &rect, 1)`，使用宿主
  `IDisplay::hDC` 当前的字体与文本颜色绘制。
- `MapTitle::QueryBounds`（`Map.dll` `0x794425c0`）计算宽度 =
  `len * 72.0 * 0.75`、高度 = `72.0` pt。
- 2026-12-27 续查宿主侧，结论不变：`Map.dll` `0x79442600` 的调用序列
  是自身 IElement 视图 +0x54 → `IDisplay` +0x0c 取变换对象并调其
  +0x8c `(rect, 9)` → `IDisplay` +0x40 `get_hDC` → 导入
  `USER32!DrawTextW(hdc, str, len, &rect, 1)` → 自身 +0x58，中间没有
  `SelectObject`/`SetTextColor`/`CreateFontIndirectW`。
- `DisplayLib.dll` 10.1（ImageBase `0x6ed60000`）的
  `Display::StartDrawing 0x6ed7d980` 只把 HDC 存入 `Display+0x68`、置
  `+0x64` 标志，再初始化 `+0x34` 的变换对象与调色板；该函数的导入调用
  只有 `SelectPalette`、`GdiGetBatchLimit`/`GdiSetBatchLimit` 与
  `_fpreset`，不选字体。
- `PageLayout.dll` 10.1 不导入 `DrawTextW`/`ExtTextOut`，其
  `SelectObject` 调用点选入的是先前保存的对象、`AfBitmap` 位图、
  `CreatePatternBrush`/`CreatePen`/`DisplayLib!CreateDotPen` 的结果以及
  `GetStockObject(5/8)`（空画刷/空画笔），没有字体。
- `ArcMap.exe` 10.1 导入 `AfCore!GetI18DefaultFont(LOGFONTW&)`，全文件
  只有 `0x481f98` 一处调用，位于取 `+0x40` 接口后构造默认文本符号的
  对话框路径，未发现它与布局视图 `hDC` 关联。
- 因此 MapTitle 的字体取决于布局视图交给 `IDisplay` 的 HDC 当时选中的
  字体，MXD 不持久化该字体；10.1 静态分析不能确定视图实际选入的字体，
  需要在 ArcMap 10.1 运行取证（读取布局视图 HDC 的 `GetCurrentObject(
  OBJ_FONT)`）。

### 3. `esriUnknownUnits`（0）处理

- 绑定地图时（Scalebar `Map.dll` `0x7944ca20` / ScaleText `Map.dll`
  `0x79456830`），若 `Units == 0` 且 `IMap != null`，则调用
  `IMap->vtable[+0x3c]` 读取地图单位并回写到自身单位字段。
- `AfCore!ConvertUnits`（`AfCore.dll` `0x68abbf60`）在
  `from == to || from == 0 || to == 0` 时恒等返回原值。

### 证据边界

- 以上结论全部来自 ArcMap 10.1 二进制静态分析，未在 10.1 进程内做
  运行取证，也未在 ArcMap / QGIS 界面人工验收。
- ScaleText Relative/Custom 当前仍按未接入处理（不生成 QGIS 比例尺项），
  后续如需支持可依据 `0x79456a70` 的拼装语义另行实现。
- MapTitle 字体只确认到「宿主 HDC 当前字体、MXD 不持久化」；布局视图
  实际选入的字体未由运行取证确认，QGIS 文本项目前沿用 QGIS 默认字体。

## 十一、`IScaleBar::Division` 单位语义纠正与固定分划放开（2026-12-27）

此前写出层误认为具体单位下 `IScaleBar::Division` 以 `Map.Units` 保存，
仅对 `esriUnknownUnits` 写出固定分划。直接核对 `Map.dll` 10.1.0.3035
原生反编译后确认该假设错误：

### 10.1 原生证据（`Map.dll` 10.1.0.3035）

| 函数 | 地址 | 语义 |
| --- | --- | --- |
| `get_Division` | `0x7944f920` | 若 `full+0x180`（v4+ 序列化的 `-0xec`）`!= 0.0`，返回 `full+0x180`；否则返回 `full+0xf0`（`-0x17c` / `base_double_a`）。读取层 `scale_bar_division`（`src/maps/map_surround_family.rs`）已按此规则实现 |
| 段长与细分步长计算 | `0x7944bea0` | `dVar4 = ConvertUnits(*(double *)(obj + 0xf0), *(esriUnits *)(obj + 0x100), 1 /* esriInches */); *(double *)(obj + 0x248) = (dVar4 / map_scale) * 72.0;` —— 证明 **`Division` 以 `IScaleBar::Units` 保存，不是以 `Map.Units` 保存** |
| 绑定 / 刷新 | `0x7944ca20` | 当 `Units == 0` 且 `IMap != null` 时取 `IMap->vtable[+0x3c]` 回写 `Units`（不改 `Division`） |
| `put_Units` | `0x7944fb40` | 更新 `Units` 的同时调 `AsString(new_unit, true)` 刷新 `UnitLabel`；写出层保留 MXD 已序列化的 `unit_label` |

### PyQGIS 4.4.1 实测

在 `EPSG:3857`（米制）、比例 `1:1,000,000`（100 mm 宽、100 km 跨度）、
2 段无左段的布局上，设置 `segmentSizeMode=Fixed` 与
`numMapUnitsPerScaleBarUnit=1.0`：

| `unitType` | `numUnitsPerSegment` | 实际 `rect().width()` |
| --- | ---: | ---: |
| `km` | `5.0` | `22.350 mm` |
| `km` | `50.0` | `113.649 mm`（增加约 91.3 mm ≈ 2 × 45 km） |
| `meters` | `5.0` | `20.082 mm` |
| `meters` | `50.0` | `21.470 mm`（2 × 45 m = 0.09 mm，差值主要来自标签文字） |
| `mi` | `5.0` | `27.280 mm` |
| `mi` | `50.0` | `173.420 mm`（增加约 146.1 mm ≈ 2 × 45 mi） |

证实 QGIS 4.4.1 在 `segmentSizeMode="0"`、`numMapUnitsPerScaleBarUnit="1"`
且 `unitType` 已设置时，直接按 `unitType` 解释 `numUnitsPerSegment`。

### 本次修正

- `src/output/qgis_layout_surrounds.rs`：删除仅限 `esriUnknownUnits` 的
  `fixed_division` 门槛；只要 `effective_units` 成功映射到 QGIS
  `unitType` 且 `Division` 为有限正数，即直接写出 `segmentSizeMode="0"`、
  `numUnitsPerSegment` 与 `numMapUnitsPerScaleBarUnit="1"`。单位无法映射
  或分划无效时仍退回 `segmentSizeMode="1"` 并附诊断。
- `src/output/qgis_layout.rs`：同步模块顶部说明。
- `tests/output/qgis_layout_surrounds.rs`、`tests/output/qgis_layout_scale_title.rs`、
  `tests/output_layout/scale_unknown_units.rs` 及对应 PyQGIS 校验脚本：
  更新具体单位固定分划断言并新增 `esriKilometers`/`esriMeters`/`esriMiles`
  覆盖。
