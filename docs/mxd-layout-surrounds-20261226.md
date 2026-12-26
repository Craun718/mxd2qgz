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
| ScaleLine / SteppedScaleLine | `ScaleBarItem{style: LineTicksMiddle}` | `style="Line Ticks Middle"` + 单位、分划数、单位标签 | Divisions、Units、UnitLabel、Division | DivisionsBeforeZero、Subdivisions、刻度符号与位置、BarHeight、数字格式、Stepped 附加值 |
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
线段尾段 `0x79454ee0`，Stepped 末尾 8 字节 `0x79468340`。基类段与四个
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

映射：`project_scale_line` 生成 `ScaleBarItem { style:
LineTicksMiddle, divisions: base_shorts 首 u16, units:
esri_units_name(base_int_a), unit_label: base_string, division:
line.division() }`。Units 不在 10.1 `esriUnits` 枚举时 `units` 为
`None` 并输出诊断。两类不区分（`kind` 不进入模型），均按
`Line Ticks Middle` 写出；其余 IScaleBar/IScaleMarks 字段（见结论表）
未写出。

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
- `QgsLayoutItemLabel` 为 `type="65641"` + `labelText` +
  `<text-style>`，现有 `write_text` 已覆盖。

## 六、实现与测试

| 文件 | 改动 |
| --- | --- |
| `src/model/layout.rs` | `ScaleBarItem` 新增 `style: ScaleBarStyle`；枚举 `Bar`/`Numeric`/`LineTicksMiddle` 与 `qgis_style()` |
| `src/mapping/layout_surrounds.rs`（新） | MapTitle/ScaleText/ScaleLine 投影；`esri_units_name` 自 `layout_projection.rs` 迁入 |
| `src/mapping/layout_projection.rs` | 三类元素改调新模块；`group()` 迁入 `layout_groups`；填充比例尺标 `Bar` |
| `src/mapping/layout_groups.rs`（新） | 组遍历、回引子元素与根级回引槽的说明（第八节） |
| `src/mapping.rs` | 登记 `layout_groups` 模块 |
| `src/output/qgis_layout_surrounds.rs`（新） | `write_scalebar`（自 `qgis_layout.rs` 迁入）写 `style`，Numeric 自闭合；`esri_units_to_qgis` |
| `src/output/qgis_layout.rs` | 删除迁出的两个函数，分派到新模块 |
| `src/maps/mxd_maps.rs` | 布局汇总诊断文案更新 |
| `tests/output/qgis_layout_scale_title.rs`（新）、`tests/fixtures/qgis/verify_layout_scale_title.py`（新） | 投影、写出与 QGIS API 读回 |
| `tests/output/qgis_layout_surrounds.rs` | 助手改 `pub(crate)`，`scalebar_item()` 补 `style: Bar` |
| `tests/maps/page_layout_groups.rs`（新） | 组子元素几何、回引说明与参考样本冒烟（第八节） |

测试（`tests/output/qgis_layout_scale_title.rs`）：

- 参考样本 `samples/测试底图.mxd` 的 `/PageLayout` 没有装饰框与组元素，
  投影测试用合成 `/PageLayout`（`/Maps` 沿用样本，根 Map 键 29）：
  1 个回引根地图框、MapTitle、Absolute/Relative 两个 ScaleText、
  ScaleLine 与 1 个组，组内含经 IMapFrame 回引到根地图框的 Legend
  装饰框。断言 items 顺序、几何、绑定、`style` 与诊断文本。
- 写出测试断言 `style="Numeric"` 无单位/分划属性，
  `Line Ticks Middle` 写 `unitType="meters"`、`numSegments="3"`、
  `unitLabelString="米"`，MapTitle 写 `labelText`；`to_qgs` 诊断码
  全部登记。
- `qgis_api_reads_back_title_and_scale_items`（`#[ignore]`）经
  `write_project` 与 `verify_layout_scale_title.py` 读回：样式字符串、
  `linkedMap`、3 段、Meters/「米」、FitWidth、标题文本与位置，并在
  300 dpi 渲染页上检查三块区域有暗像素。

## 七、未解决问题

1. ScaleText Relative/Custom 的 Format 占位符与 PageUnits/MapUnits/
   单位标签/Separator 的组合语义未取证；Absolute 显示 1:N 依据
   ArcObjects 公开约定与默认 Separator 旁证，未由 10.1 运行取证确认。
2. ScaleLine 的 DivisionsBeforeZero、Subdivisions、刻度符号
   （ILineSymbol ×3）、刻度高度、MarkPosition/MarkFrequency、
   UnitLabelPosition/Gap、LabelFrequency/Position/Gap、BarHeight、数字
   格式与 SteppedScaleLine 附加值未写出；SteppedScaleLine 未与
   ScaleLine 区分。
3. MapTitle 没有字体与颜色字段；ArcMap 渲染它时使用的字体来源未取证，
   当前按无字体文本写出。
4. 根级 `other_elements` 与组内 `GroupChild10_1::Element` 中的
   MarkerElement、LineElement、PolygonElement 已保留元素体，但仍未投影
   为带符号的布局项；没有 QGIS 对应项的三类已逐元素说明（见
   [第九节](#九没有-qgis-对应项的元素)）。
5. 无子类的 Scalebar 仍未进入模型，只保留诊断。
6. `esriUnknownUnits`「按地图单位显示」的约定未经原生确认；具体单位下
   Division 以地图单位保存，写出层无法换算，仍按适应宽度由 QGIS 取整。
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
