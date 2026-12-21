# 10.1 esriDisplay 样式枚举与 UniqueValueRenderer 值绑定

记录日期：2026-12-19。本轮用 10.1 安装介质的 esriDisplay / esriCarto
类型库确定三个简单符号 Style 枚举的成员与数值，并用 FeatureLayer.dll
反编译闭合 UniqueValueRenderer 的值到图例类绑定。所有地址为静态映像
VA，只绑定下表摘要；全部为静态观察与类型库解析，未运行 ArcMap，未做
人工目视验收。

## 一、原生文件与工具

| 模块 / 文件 | 版本 | SHA-256 |
| --- | --- | --- |
| DisplayCore.dll.33A02325_2485_4623_B2CE_71B5736B51DF | 10.1.0.3035 | `9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2` |
| FeatureLayer.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A | 10.1.0.3035 | `2baf870615bb75b6f30ccea173ba4303fdd0b1a6571e11b9197c5fcf7298bb60` |
| esriDisplay.olb.392FE3A8_65C9_4463_A15B_89F00F8F3FE8（Setup1.cab 提取） | 版本资源 10.1.0.3035 | `5f64ecc7511ca3a8174bab83a57f550d3703a5c96131262771ad1a2e78ad3660` |
| esriCarto.olb.392FE3A8_65C9_4463_A15B_89F00F8F3FE8（Setup1.cab 提取） | 10.1.0.3035（与[基线](arcmap-10.1-native-baseline.md)登记摘要一致） | `b95e4a043c5776c41cee5601be0400a77a61cb1f4475b8bd2a5c43f4893cc51c` |

LayerLib.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A 在
`temp/agent-fl-tail/` 有副本，但不在 `binaries/manifest.json` 清单中，
本轮未使用。

解析方法：

- 伪代码取自 `/home/gxrs/文档/source/arcmap10.1/` 的既有 Ghidra 导出，
  虚表槽位用 pefile 2024.8.26 直接读取 PE 的 `.rdata`。
- 类型库经 wine 11.23 `LoadTypeLibEx` + 自写 `enumdump.c` /
  `infodump.c`（`winegcc -m32 -b i386-windows`）枚举，工具与输出在
  `/tmp/esridisplay101/`（含本机路径，分享前须脱敏）。沿用
  [基线](arcmap-10.1-native-baseline.md)的偏离记录：这是 wine OLE
  实现的确定性解析，未在 Windows 原生 `LoadTypeLibEx` 下复核；不手工
  解析 MSFT 结构。
- 实档交叉验证用 HEAD 提交的 `parse` 读取器（加临时 dump 钩子的
  `/tmp` 副本），扫描 10.1 Desktop 介质的 66 份 MXD/MXT。

## 二、三个样式枚举

### 2.1 原生证据

三个 Style setter 均只做「值变化才写入并置脏」，**没有范围校验**，
所以「setter 上界」这一路证据不存在；setter 越界值会被原样接受。

| 符号 | 接口（类型库 oVft） | getter / setter（DisplayCore） | 成员偏移 |
| --- | --- | --- | --- |
| SimpleMarkerSymbol | ISimpleMarkerSymbol `+0x34/+0x38`（oVft 13/14） | `0x6eb38ad0` / `0x6ebbe0c0`，虚表 `0x6ec15654` | getter 读接口 `+0x1c` |
| SimpleLineSymbol | ISimpleLineSymbol `+0x1c/+0x20`（oVft 7/8） | `0x6ebbcb80` / `0x6ebbcb50`，虚表 `0x6ec15424` | 持久化视图 `+0x14`（即 Save 的 `this-0x28`） |
| SimpleFillSymbol | ISimpleFillSymbol `+0x1c/+0x20`（oVft 7/8） | `0x6ebbafc0` / `0x6ebbaf90`，虚表 `0x6ec15224` | 持久化视图 `+0x30`（即 Save `0x6ebbb5e0` 的末项 `-0xc`） |

虚表槽位与类型库 `oVft` 逐一吻合（marker 槽 13/14，line 与 fill 槽
7/8），确认 getter/setter 身份。marker 的 `0x6eb38ab0`（写 `+0xc`）
不在该虚表，是另一接口的成员，不可当 Style setter。

渲染侧 switch 的静态交叉验证**未完成**：DisplayCore 中含 switch 且
case 数为 5/7/9 的候选均无法证明按 Style 分派（`0x6eb59790` 的
`param_1[0x14]` 是另一对象的 `+0x50` 成员；`0x6eb43b60` 的 8 案例是
成对分组；`0x6eba7a50` 返回 BString）。枚举上界因此只由类型库给出。

### 2.2 成员表

以下三表均为 esriDisplay 10.1 类型库的 `TKIND_ENUM` 常量，证据
「类型库」= `LoadTypeLibEx` 枚举结果。

`esriSimpleMarkerStyle`，GUID `{7D73B932-E45A-11D1-B278-0000F878229E}`，
ISimpleMarkerSymbol::Style 的类型：

| 名称 | 值 | 证据 |
| --- | ---: | --- |
| esriSMSCircle | 0 | 类型库 |
| esriSMSSquare | 1 | 类型库 |
| esriSMSCross | 2 | 类型库 |
| esriSMSX | 3 | 类型库 |
| esriSMSDiamond | 4 | 类型库 |

`esriSimpleLineStyle`，GUID `{5107CA90-6CED-11D1-9A9B-0080C7EC5C96}`：

| 名称 | 值 | 证据 |
| --- | ---: | --- |
| esriSLSSolid | 0 | 类型库 |
| esriSLSDash | 1 | 类型库 |
| esriSLSDot | 2 | 类型库 |
| esriSLSDashDot | 3 | 类型库 |
| esriSLSDashDotDot | 4 | 类型库 |
| esriSLSNull | 5 | 类型库 |
| esriSLSInsideFrame | 6 | 类型库 |

`esriSimpleFillStyle`，GUID `{5107CA91-6CED-11D1-9A9B-0080C7EC5C96}`：

| 名称 | 值 | 证据 |
| --- | ---: | --- |
| esriSFSSolid | 0 | 类型库 |
| esriSFSNull | 1 | 类型库 |
| esriSFSHollow | 1 | 类型库（与 Null 同值别名） |
| esriSFSHorizontal | 2 | 类型库 |
| esriSFSVertical | 3 | 类型库 |
| esriSFSForwardDiagonal | 4 | 类型库 |
| esriSFSBackwardDiagonal | 5 | 类型库 |
| esriSFSCross | 6 | 类型库 |
| esriSFSDiagonalCross | 7 | 类型库 |

### 2.3 QGIS 映射建议

**本节是映射建议，不是源语义**：它描述把 ArcMap 枚举翻译成 QGIS 渲染
的可行方式，不描述 ArcMap 如何绘制，也未在 ArcMap 10.1 或 QGIS 中目视
核对。

| 枚举 | 值 | QGIS 建议 |
| --- | ---: | --- |
| esriSMSCircle | 0 | `simpleMarker`，name `circle` |
| esriSMSSquare | 1 | `simpleMarker`，name `square` |
| esriSMSCross | 2 | `simpleMarker`，name `cross` |
| esriSMSX | 3 | `simpleMarker`，name `x` |
| esriSMSDiamond | 4 | `simpleMarker`，name `diamond` |
| esriSLSSolid | 0 | `simpleLine`，`lineStyle solid` |
| esriSLSDash | 1 | `simpleLine`，自定义 `dashPattern`（或预设 `Dash Line`） |
| esriSLSDot | 2 | 自定义 `dashPattern`（或预设 `Dot Line`） |
| esriSLSDashDot | 3 | 自定义 `dashPattern`（或预设 `Dash Dot Line`） |
| esriSLSDashDotDot | 4 | 自定义 `dashPattern`（或预设 `Dash Dot Dot Line`） |
| esriSLSNull | 5 | `noSymbol` / 不生成线图层（源语义为「不绘制」） |
| esriSLSInsideFrame | 6 | 待定：仅对有参照框的对象有意义，建议先按 `solid` 并附诊断 |
| esriSFSSolid | 0 | `simpleFill`，`solid` |
| esriSFSNull / Hollow | 1 | `simpleFill`，`noBrush`（源语义为「不填充」，轮廓线另行映射） |
| esriSFSHorizontal | 2 | `lineFill`，`angle 0` |
| esriSFSVertical | 3 | `lineFill`，`angle 90` |
| esriSFSForwardDiagonal | 4 | `lineFill`，`angle 45` |
| esriSFSBackwardDiagonal | 5 | `lineFill`，`angle 135`（方向角约定待 QGIS 目视确认） |
| esriSFSCross | 6 | `SVGFill` / 叠加两层 `lineFill`（0 与 90） |
| esriSFSDiagonalCross | 7 | `SVGFill` / 叠加两层 `lineFill`（45 与 135） |

未知枚举值（setter 不校验，文件中可能出现）应保留原始 int32 并输出诊断，
不要静默落入某个已知样式。

### 2.4 IMask 的 MaskStyle 枚举（标注光晕）

同一份 esriDisplay.olb（10.1.0.3035，解析方法同上）中 `IMask`
（`ITextSymbol` 的遮罩接口，TypeInfo 210）的 `MaskStyle` 参数类型为
`esriMaskStyle`（TypeInfo 211），枚举只有两个成员：

| 名称 | 值 | 证据 |
| --- | ---: | --- |
| esriMSNone | 0 | 类型库 |
| esriMSHalo | 1 | 类型库 |

对应实现：`TextSymbolBody10_1::int_4`（`IMask::MaskStyle` 存储对位见
[`docs/mxd-terra-round9-text.md`](mxd-terra-round9-text.md)）。投影层
只在值为 1 时构造光晕；其他数值不在 10.1 枚举内，不写光晕并诊断。
`MaskSize` setter `0x6ebcc340` 原样存储、不做换算，单位按 ArcObjects
属性文档取点；光晕颜色取 `MaskSymbol` 填充符号主色，是 ArcObjects
接口约定（`MaskSymbol` 为 `IFillSymbol`），10.1 绘制路径中 IMask 的
调用均为经 QI 的间接调用，静态导出未定位到光晕绘制分支。

### 2.5 线端点、连接与箭头样式枚举

同一份 esriDisplay.olb、同一解析方法（wine `LoadTypeLibEx` +
`enumdump.c`；`GetDocumentation` 与 `GetNames` 返回的空 BSTR 必须判空，
上一版工具在此处崩溃）重新枚举，三个枚举的 `VAR_CONST` 均为 VT_I4：

| 枚举 | 成员 | 值 | 证据 |
| --- | --- | ---: | --- |
| `esriLineCapStyle` | esriLCSButt | 0 | 类型库 |
| | esriLCSRound | 1 | 类型库 |
| | esriLCSSquare | 2 | 类型库 |
| `esriLineJoinStyle` | esriLJSMitre | 0 | 类型库 |
| | esriLJSRound | 1 | 类型库 |
| | esriLJSBevel | 2 | 类型库 |
| `esriArrowMarkerStyle` | esriAMSPlain | 0 | 类型库（唯一成员） |

Cap/Join setter 原样存储、不做范围校验：`CartographicLineSymbol` 的
Cap setter/getter 为 `0x6ebbcb50`/`0x6ebbcb80`（接口 `+0x14`，与
SimpleLineSymbol 的 Style getter 是同一段「读 +0x14」代码），Join getter
`0x6ebead30`（接口 `+0x18`）；`MarkerLineSymbol` 的 Cap setter/getter 为
`0x6eb61c60`/`0x6eb61c90`（接口 `+0x5c`），Join 为 `0x6eb61cc0`/
`0x6eb61cf0`（接口 `+0x60`），都是「变化才写入并置脏」。ArrowMarker 的
`Style` setter/getter 为 `0x6eb3e460`/`0x6eb3e430`（接口 `+0x38`），同样
原样存储。所以「setter 上界」证据不存在，越界值需要保留并诊断。

箭头的 `Size` 不是独立字段：getter `0x6eb3e230` 比较 `Length`（持久化
`−0x8c`）与 `Width`（`−0x7c`）取较大者，详见
[`docs/arcmap-10.1-display-symbols-round2.md`](arcmap-10.1-display-symbols-round2.md#箭头标记的标量属性)。
投影层保留 `Length`、`Width` 与派生的 `size`，写出层按 QGIS 4.4 像素实测
把 `Length` 写成 `SimpleMarker.size`（QGIS 箭头的 `size` 是箭头长度，
头部宽度固定为长度的一半）。

## 三、UniqueValueRenderer 值绑定

### 3.1 结论

**`values[i]` 与 `flatten(legend_groups)[i]` 按顺序一一配对是错误的。**
ArcObjects 里 `IUniqueValueRenderer::Symbol` 的参数是 **BSTR 值**而不是
索引；每个值记录自带 `(group_index, class_index)` 二元组指向图例类，
第三个字段非空时表示该值是**另一个值的别名**（与目标值共享符号与
标签）。值记录数可以多于图例类数。

置信度：**高**。由原生 Load/Save、值/符号/标签/描述/标题五组 getter 的
反编译（`0x6f72eb30`–`0x6f72f0a0`）和 8 份 10.1 介质工程实档三方互证。

### 3.2 证据

对象布局（FeatureLayer.dll，`this` 为持久化视图；Ghidra 把 UVR 误标为
`RotationRenderer`，地址与 CLSID `{C3346D29-B2BC-11D1-8817-080009EC732A}`
互证）：

| 视图偏移 | 内容 | 证据 |
| --- | --- | --- |
| `+0x14c` | `StringArray` 值字符串，按插入顺序 | `get_Value(i)` `0x6f72ea40`（接口视图 `+0x84`） |
| `+0x150` | `int32` 值计数 | `ValueCount` `0x6f72ea10`（接口视图 `+0x88`） |
| `+0x160` | `ILegendGroup*[]` | Save `0x6f730140` 的 `this+0x160` 循环 |
| `+0x164` | `int32` 组计数 | 同上 `this+0x164` |
| `+0x178` | 值到 12 字节记录的哈希表 | `FUN_6f7359d0` / `FUN_6f735c10` |

`IUniqueValueRenderer` 接口子对象在完整对象 `+0xd8`，持久化视图在
`+0x10`；两者相差 `0xc8`，上表的「接口视图」列即由此换算。

Load `0x6f72fce0`（值记录段）与 Save `0x6f730140`（`this+0x150` 循环）
逐条对称：

```c
/* Load：每条记录 = String + 12 字节 + 可选 String */
String::Read(&v, stream);
StringArray::Insert(this + 0x14c, &v, -1);          // 按流顺序追加
AfStreamRead(stream, &rec, 0xc);
if (rec.alias) { alias = new String; String::Read(alias, stream); }
FUN_6f7359d0(this + 0x178, v, &rec);                // 哈希插入，重复值只覆盖记录
```

12 字节记录的语义由 getter 确定：

```c
/* get_Symbol(value) 0x6f72eb30；get_Label 0x6f72ec90、get_Heading
 * 0x6f72eff0 与之同形，仅最后调用的 ILegendClass 槽不同 */
if (!FUN_6f735c10(value, &rec)) return 0x80070057;  // 值不存在
if (rec.alias) {                                    // 记录第三个 int32 非零
    if (!FUN_6f735c10(rec.alias, &rec)) return 0x80004005;
}
group = this->legend_groups[rec.group_index];       // this+0x98，视图 +0x160
group->vtbl[0x28](group, rec.class_index, &cls);   // ILegendGroup::get_Class(i)
if (!rec.alias) { cls->vtbl[0x0c](cls, out); }      // get_Symbol 独有：别名返回空
```

Save 侧 `FUN_6f735c10(value, &rec)` 后写出 12 字节与可选引用串，
与 Load 逐字节对称；`FUN_6f7359d0` 对已存在的键只覆盖 12 字节记录、
不增加计数（返回 1），所以 `this+0x150` 是去重后的值数。

实档（10.1 Desktop 介质，8 份含 UVR 的工程呈现同一形态）：

```text
UVR key=117 ver=5 fields=[("TYPE", [1, 0, 0])]
  group[0] heading="" classes=2
    class[0] label="Lake; Ocean"
    class[1] label="Land"
  value[0] "Lake"  raw=[0, 0] opt=None
  value[1] "Ocean" raw=[-1, -1] opt=Some("Lake")
  value[2] "Land"  raw=[0, 1] opt=None
```

`Ocean` 的 `raw=[-1,-1]` 与引用串 `Lake` 表明它共享 `Lake` 的图例类
（标签 "Lake; Ocean" 即由此而来）。按展平顺序配对会把 `Ocean` 配到
"Land" 类、`Land` 无类可配，投影结果错误。

### 3.3 对实现的指导

1. 解析每条值记录为 `{ value, group_index, class_index, alias: Option<String> }`；
   `group_index`/`class_index` 为 `u32`，`0xFFFFFFFF` 只在 `alias`
   存在时合法。
2. 配对规则：`alias == None` 时取 `legend_groups[group_index].classes[class_index]`
   （越界则诊断并跳过）；`alias == Some(other)` 时用 `other` 的图例类
   （`other` 必须在值表中且自身 `alias == None`，否则诊断）。
3. 不再要求 `values.len() == flatten(legend_groups).len()`；数量关系
   应为「无别名的值数 ≤ 图例类数」，别名值不占独立图例类。
4. `style_projection.rs` 中「原生 `Value(i)`/`Symbol(i)` 共用同一索引」
   的注释与原生不符，需随实现一并更正。

## 四、未解决问题与证据边界

- 渲染 switch 交叉验证未完成；三个枚举的上界只有类型库一路证据。
  wine OLE 解析为确定性解析但未在 Windows 原生复核。
- `esriSLSInsideFrame` 的渲染时机与 `esriSFSBackwardDiagonal` 的
  QGIS 角度约定未在目标软件目视确认。
- 值记录 12 字节中 `group_index`/`class_index` 之外的位模式未穷举
  （实档只见 `0/1/-1`）；多字段值（`fields.len() > 1`）的拼接与
  `<all other values>` 等特殊值的记录形态未见实档。
- `get_Value(i)` 的 `StringArray` 顺序与 Save 写出顺序一致，但
  `RemoveValue` 后的空洞行为未查。
- `esriMaskStyle` 之外的非零值是否也被原生当作光晕绘制未取证；光晕
  颜色取遮罩填充色、`MaskSize` 单位为点均未经 10.1 运行取证。
- 实档只覆盖 10.1 Desktop 介质的 8 份工程（均为同一 Basemap 图层），
  不覆盖任意 MXD；全部结论未在 ArcMap 10.1 或 QGIS 中人工验收。
