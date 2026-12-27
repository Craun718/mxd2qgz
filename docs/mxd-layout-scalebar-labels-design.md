# 比例尺剩余标签属性与 ScaleText Relative/Custom 映射设计

本文为两个布局开放项提供基于本仓库现有代码、`docs/mxd-layout-surrounds-20261226.md`（及既有 10.1 取证记录）与本机 PyQGIS `4.4.1-Auckland` 只读 API 实测的可执行设计方案。

> **证据边界说明**：仓库内未做 ArcMap 10.1 / QGIS 界面人工目视验收；QGIS 侧属性名、枚举值、默认值与 XML 形态均由本机 PyQGIS `4.4.1-Auckland`（`/usr/bin/python3` offscreen）实测获得；ArcMap 10.1 中尚未在本仓库文档或反编译里直接核实的枚举数值与单位换算已逐项标为「待复核」。

---

## 一、比例尺剩余标签属性（`IScaleBar` + `INumberFormat`）

### 1.1 本仓库已读取字段盘点

相关结构位于 `src/maps/map_surround_family.rs`（`ScalebarSubclassBody10_1` 与 `ScaleLineBody10_1`）及 `src/objects/number_format.rs`。

#### A. `IScaleBar` 标签相关字段（两类读取器同构）

依据 `docs/mxd-terra-nextpass-scale.md` 的 IScaleBar getter 对位表（Map.dll 10.1.0.3035）：

| 10.1 `IScaleBar` 属性 | oVft | getter 地址 | 基类 Save 偏移 | `ScalebarSubclassBody10_1` 字段与类型 | `ScaleLineBody10_1`（`ScaleLineField10_1`）键名与类型 | 当前是否投影/写出 |
| --- | ---: | ---: | ---: | --- | --- | --- |
| `UnitLabelPosition` | `0x64` | `0x793b8800` | `−0x164` | `base_int32_b: i32` | `Raw { name: "base_int_b", bytes }`（4 字节 i32 LE） | 否 |
| `UnitLabelGap` | `0x6c` | `0x7944fc40` | `−0x15c` | `base_double_b: f64` | `Raw { name: "base_double_b", bytes }`（8 字节 f64 LE） | 否 |
| `LabelFrequency` | `0x7c` | `0x7944fe30` | `−0x150` | `base_int32_c: Option<i32>` | `Raw { name: "base_int_c", bytes }`（4 字节 i32 LE） | 否 |
| `LabelPosition` | `0x8c` | `0x79450080` | `−0x148` | `base_int32_d: Option<i32>` | `Raw { name: "base_int_d", bytes }`（4 字节 i32 LE） | 否 |
| `LabelGap` | `0x94` | `0x794500f0` | `−0x144` | `base_double_c: Option<f64>` | `Raw { name: "base_double_c", bytes }`（8 字节 f64 LE） | 否 |
| `NumberFormat` | — | — | `−0x14c` | `number_format: SlotEntry10_1<NumericFormatBody10_1>` + `other_number_format: Option<Box<NumberFormatSlot10_1>>` | `NumberFormat(...)` / `OtherNumberFormat(...)`（基类版本 ≥2） | 否 |

补充说明：
- `ScalebarSubclassBody10_1` 的 `label_symbol`（`−0x154`）与 `second_symbol`（`−0x13c`）及 `ScaleLineBody10_1` 的同名 `TextSymbol` 字段也已读出，但不在本节五项+数字格式范围内；后续如需同步投影字体/颜色可单独处理。
- `IScaleBar` 五个标量字段目前均已在 `src/maps/map_surround_family.rs` 中被完整读出，**无需改动解析器**，只需在 `ScaleLineBody10_1` / `ScalebarSubclassBody10_1` 上按需补充便捷读取方法（或复用 `raw_field` / `text_field` 模式）。

#### B. `INumberFormat` 已读取字段（`src/objects/number_format.rs`）

全部 9 个子类均已支持分派（`NumberFormatSlot10_1`：`NumericFormat`、`PercentageFormat`、`FractionFormat`、`RateFormat`、`CurrencyFormat`、`LatLonFormat`、`AngleFormat`、`ScientificFormat`、`CustomNumberFormat`）。核心类型 `NumericFormatBody10_1`（证据见 `docs/mxd-terra-follow-display.md`）：

| 字段 | Rust 类型 | `INumericFormat` 属性序 |
| --- | --- | --- |
| `int32s[0]` | `i32` | `RoundingOption`（偏移 `+0x2c`，getter `0x7ffd3320`） |
| `int32s[1]` | `i32` | `RoundingValue` |
| `int32s[2]` | `i32` | `AlignmentOption` |
| `int32s[3]` | `i32` | `AlignmentWidth` |
| `shorts[0]` | `i16` | `UseSeparator` |
| `shorts[1]` | `i16` | `ZeroPad` |
| `shorts[2]` | `i16` | `ShowPlusSign` |

### 1.2 QGIS 4.4.1 `<LayoutItem type="65646">` API 与 XML 实测

本机 PyQGIS `4.4.1-Auckland`（offscreen）实测 `QgsLayoutItemScaleBar`：

| 概念 | PyQGIS API | XML 位置/属性名 | 默认值 | 枚举/类型 |
| --- | --- | --- | --- | --- |
| 单位标签位置 | `unitLabelPlacements()` / `setUnitLabelPlacements(...)` | 属性 `unitLabelPlacement`（**单数**，`|` 分隔标志名，如 `"AfterBar|CenteredAbove"`） | `AfterLastDistanceLabel`（`1024`） | `Qgis.ScaleBarUnitLabelPlacement`（flag）：`BeforeBar=2`、`AfterBar=4`、`LeftAbove=8`、`CenteredAbove=16`、`RightAbove=32`、`LeftBelow=64`、`CenteredBelow=128`、`RightBelow=256`、`BeforeFirstDistanceLabel=512`、`AfterLastDistanceLabel=1024`、`OnBarAfterFirstDivision=2048`、`BeforeEveryDistanceLabel=4096`、`AfterEveryDistanceLabel=8192` |
| 距离标签水平位置 | `labelHorizontalPlacement()` / `setLabelHorizontalPlacement(...)` | 属性 `labelHorizontalPlacement` | `0`（`CenteredEdge`） | `Qgis.ScaleBarDistanceLabelHorizontalPlacement`：`CenteredEdge=0`、`CenteredSegment=1` |
| 距离标签垂直位置 | `labelVerticalPlacement()` / `setLabelVerticalPlacement(...)` | 属性 `labelVerticalPlacement` | `0`（`AboveSegment`） | `Qgis.ScaleBarDistanceLabelVerticalPlacement`：`AboveSegment=0`、`BelowSegment=1` |
| 标签与比例尺间距 | `labelBarSpace()` / `setLabelBarSpace(float)` | 属性 `labelBarSpace` | `3.0`（mm） | `f64`（毫米） |
| 数字格式 | `numericFormat()` / `setNumericFormat(...)` | 子元素 `<numericFormat id="basic">`（下挂 `<Option name=... type=... value=.../>`） | `id="basic"`，`decimals=6`，`rounding_type=0`，`show_plus=false`，`show_thousand_separator=true`，`show_trailing_zeros=false`，`decimal_separator=invalid`，`thousand_separator=invalid` | `QgsBasicNumericFormat.RoundingType`：`DecimalPlaces=0`、`SignificantFigures=1` |
| **标签频率（无对应）** | 无 | 无 | — | QGIS 4.4.1 没有 `LabelFrequency` 对应属性（始终标注主分划边界/段） |

`QgsApplication.numericFormatRegistry().formats()` 实测支持 `id` 及默认配置键：
- `basic`：`decimal_separator`, `decimals`(6), `rounding_type`(0), `show_plus`(False), `show_thousand_separator`(True), `show_trailing_zeros`(False), `thousand_separator`
- `scientific`：同 `basic`
- `percentage`：同 `basic` + `input_values`(0)
- `fraction`：`show_plus`(False), `show_thousand_separator`(True), `thousand_separator`, `use_dedicated_unicode`(False), `use_unicode_supersubscript`(True)
- `currency`：同 `basic` + `prefix`('$'), `suffix`(None)
- 另有 `default`、`expression`、`bearing`、`geographiccoordinate`

### 1.3 10.1 → QGIS 字段映射表与边界/近似说明

| 10.1 属性 | QGIS 4.4.1 目标 | 映射规则 | 边界 / 近似 / 待复核 |
| --- | --- | --- | --- |
| `UnitLabelPosition` | `unitLabelPlacement` | 按 10.1 `esriScaleBarPos`（`carto.tlb` TypeInfo `[675]`，0..13，`Map.dll` 跳转表 `0x7944f050`）映射为 `Qgis.ScaleBarUnitLabelPlacement` 标志名：`0=Above`→`CenteredAbove`、`1=BeforeLabels`→`BeforeFirstDistanceLabel`、`2=AfterLabels`→`AfterLastDistanceLabel`、`3=BeforeBar`→`BeforeBar`、`4=AfterBar`→`AfterBar`、`5=Below`→`CenteredBelow`、`6=AboveLeft`→`LeftAbove`、`7=AboveRight`→`RightAbove`、`8=AboveEnds`→`LeftAbove|RightAbove`、`9=BeforeAndAfterLabels`→`BeforeFirstDistanceLabel|AfterLastDistanceLabel`、`10=BeforeAndAfterBar`→`BeforeBar|AfterBar`、`11=BelowLeft`→`LeftBelow`、`12=BelowRight`→`RightBelow`、`13=BelowEnds`→`LeftBelow|RightBelow` | **已静态核实**（默认 `2=AfterLabels`）；枚举外不写并诊断 |
| `UnitLabelGap` | **无独立属性** | 不单独写出 | QGIS 4.4.1 没有独立的单位标签间距（与距离标签共用布局间距）；保留诊断 |
| `LabelFrequency` | **无对应属性** | 不写出 | QGIS 4.4.1 没有对应开关，始终按段边界/段中心标注；非默认（`esriScaleBarFrequency` 0..6）时输出诊断 |
| `LabelPosition` | `labelVerticalPlacement` | 按 10.1 **`esriVertPosEnum`**（`carto.tlb` TypeInfo `[623]`，0..4，`Map.dll` 跳转表 `0x7944f4b4`——**不是** `esriScaleBarPos`）：`0=esriAbove`/`1=esriTop`→`0`（`AboveSegment`，原生 `fadd [edi+0x128]`）、`3=esriBottom`/`4=esriBelow`→`1`（`BelowSegment`，原生 `fsub [edi+0x128]`） | **已静态核实**（默认 `0=esriAbove`）；`2=esriOn` 无 QGIS 垂直对应，回退并诊断；枚举外不写并诊断 |
| `LabelGap` | `labelBarSpace` | 按 `pt → mm`（`× 25.4 / 72.0`）写出；仅有限非负值写出 | **已静态核实为单位磅 `pt`**（`carto.tlb` 参数名 `points`、默认 `3.0`、`get/put` 直接读写无换算）；负值/NaN 不写出并诊断 |
| `NumberFormat`（`NumericFormat`） | `<numericFormat id="basic">` | `RoundingOption`（**`esriRoundingOptionEnum`**：`0=esriRoundNumberOfDecimals`、`1=esriRoundNumberOfSignificantDigits`）→ `rounding_type`（`DecimalPlaces=0` / `SignificantFigures=1`）；`RoundingValue` → `decimals`（非负钳制）；`UseSeparator != 0` → `show_thousand_separator`；`ZeroPad != 0` → `show_trailing_zeros`（近似）；`ShowPlusSign != 0` → `show_plus` | **已静态核实 `RoundingOption`**（`sys.tlb` TypeInfo `[197]`）；`AlignmentOption`（`esriNumericAlignmentEnum`: 0=Right, 1=Left）/`AlignmentWidth` 在 QGIS 无对应，忽略并诊断；`ZeroPad` 与 `show_trailing_zeros` 语义近似；一期仅支持 `NumericFormat` |

### 1.4 推荐的 Rust 改动点

1. **`src/model/layout.rs`**：新增 `ScaleBarLabels`（或直接挂在 `ScaleBarItem` 上的 `Option<ScaleBarLabelOptions>`，建议新结构避免 `ScaleBarItem` 膨胀），承载：
   - `unit_label_placement: Option<UnitLabelPlacement>`（映射后的 QGIS 标志名枚举）
   - `label_vertical_placement: Option<ScaleLabelVerticalPlacement>`（`Above` / `Below`）
   - `label_bar_space_pt: Option<f64>`（保留源单位磅，写出层统一 `× 25.4 / 72.0`）
   - `numeric_format: Option<BasicNumberFormat>`（`decimals`、`rounding_type`、`show_thousand_separator`、`show_trailing_zeros`、`show_plus`）
   - 注意：`ScaleBarStyle::Bar` 与 `ScaleBarStyle::LineTicks` 均可复用此字段；`Numeric` 不写。
2. **`src/mapping/layout_surrounds.rs`**：
   - 新增辅助函数 `project_scale_bar_labels(...)` 统一处理 `UnitLabelPosition` / `UnitLabelGap` / `LabelFrequency` / `LabelPosition` / `LabelGap` / `NumberFormat`。
   - 对 `UnitLabelGap`、`LabelFrequency`、`AlignmentOption`/`AlignmentWidth`、`OtherNumberFormat`、回引槽与枚举外值收集 `reasons`。
   - 若 `src/mapping/layout_surrounds.rs` 行数接近限制（当前 430 行，上限 1,000 行），直接在该文件扩展即可。
3. **`src/output/qgis_layout_surrounds.rs`**：
   - 当前 290 行，扩展 `write_scalebar` 在非 `Numeric` 分支写入：
     - `unitLabelPlacement="..."`、`labelVerticalPlacement="..."`、`labelBarSpace="..."`
     - 若有 `numeric_format`，在 `<LayoutItem ...>` **非自闭合**内容中写出 `<numericFormat id="basic">...</numericFormat>`（注意：与 `<lineSymbol>` 等子元素同级，**必须**把原先 `Bar` 分支的 `xml.push_str("/>")` 改为有子元素时 `>...</LayoutItem>`）。
4. **测试**：
   - 扩展 `tests/output/qgis_layout_scale_title.rs` 与 `tests/fixtures/qgis/verify_layout_scale_title.py`，覆盖：属性写回、`<numericFormat id="basic">` 子元素、`QgsLayoutItemScaleBar` 读回断言（`unitLabelPlacements()`、`labelVerticalPlacement()`、`labelBarSpace()`、`numericFormat()`）。

---

## 二、ScaleText Relative / Custom 映射设计

### 2.1 10.1 原生语义（已静态闭合）

依据 `docs/mxd-layout-surrounds-20261226.md` 第十节（`Map.dll` `10.1.0.3035` + `AfCore.dll` 静态分析）：
- `0x79456c80` 按 `Style` 分发：`0`（`esriScaleTextAbsolute`）走 `0x79456920`；`1`（`esriScaleTextRelative`）与 `2`（`esriScaleTextCustom`）共用 `0x79456a70`。
- **`Format`（`+0xf4`）从未被绘制或格式化路径读取**。
- `0x79456a70` 通过 3 次 `AfCore!ConvertUnits` 换算比例值，经 `INumberFormat` 格式化后，按模板拼装：
  ```
  1 {PageUnitLabel}{Separator}{numStr} {MapUnitLabel}
  ```
  （RTL 场景下附加 LRM；`0x79455df0` 中 `Style != 0` 的默认 `Separator` 为 `" = "`。）
- `esriUnknownUnits`（0）在 `AfCore!ConvertUnits`（`AfCore.dll` `0x68abbf60`）中恒等返回原值；绑定地图时 `ScaleText`（`0x79456830`）会用 `IMap->vtable[+0x3c]` 回写自身单位字段。

### 2.2 本仓库 `ScaleTextBody10_1` 已读出字段盘点

位于 `src/maps/map_surround_family.rs`：

| `ScaleTextBody10_1` 字段 | 便捷方法 | 10.1 属性语义 | 版本条件 |
| --- | --- | --- | --- |
| `raw_int32_a: Option<i32>` | `style()` | `IScaleText::Style`（0=Absolute, 1=Relative, 2=Custom） | 恒有 |
| `label: String` | `format()` | `IScaleText::Format`（10.1 格式化路径不读取） | 恒有 |
| `raw_int32_b: Option<i32>` | `page_units()` | `IScaleText::PageUnits`（`esriUnits`） | 恒有 |
| `raw_int32_c: Option<i32>` | `map_units()` | `IScaleText::MapUnits`（`esriUnits`） | 恒有 |
| `format_prefix: String` | `page_unit_label()` | `IScaleText::PageUnitLabel` | 版本 ≥2 |
| `format_suffix: String` | `map_unit_label()` | `IScaleText::MapUnitLabel` | 版本 ≥2 |
| `scale_format: Option<String>` | `separator()` | `IScaleText2::Separator` | 版本 ≥3（`<3` 默认 `" = "`） |
| `number_format: SlotEntry10_1<NumericFormatBody10_1>` | — | `IScaleText::NumberFormat` | 版本 ≥2 |
| `other_number_format: Option<Box<NumberFormatSlot10_1>>` | — | 同上（非 `NumericFormat` 子类） | 版本 ≥2 |
| `text_element: SlotEntry10_1<TextElementBody10_1>` | — | `ITextElement` 槽（字体/颜色载体） | 版本 ≥2 |

### 2.3 QGIS `type="65641"` 动态表达式映射方案

QGIS `QgsLayoutItemScaleBar` 的 `Numeric` 样式只能输出 `1:N`，**无法**表达 `1 cm = 5 km` 或自定义单位/分隔符。因此推荐将 `Style = 1`（Relative）与 `Style = 2`（Custom）映射为 **`QgsLayoutItemLabel`（`type="65641"`）动态表达式文本项**。

#### 关键前置发现（已由 PyQGIS 4.4.1 实测）

`item_variables(...)` **只按布局项的 `id` 查找，不按 `uuid` 查找**：
- `item_variables('Map 1')` → 正常返回含 `'map_scale'` 的映射（`currentText()` 成功求值）。
- `item_variables('{8b65027f-...}')`（传 `uuid`）→ 返回空（`currentText()` 为空串）。

但当前 `src/output/qgis_layout.rs` 第 358 行写出 `<LayoutItem type="65639" uuid="{uuid}" ...>` **没有写 `id` 属性**。因此若启用动态表达式，**必须先给 `QgsLayoutItemMap` 写出稳定唯一的 `id` 属性**（例如 `id="{uuid}"` 或 `id="map-{frame_index}"`，建议 `id="map-{frame_index}"` 既可读又稳定且不破坏既有 `uuid`）。

#### 单位换算公式

对于绑定地图比例分母 `S = map_get(item_variables('<map_id>'), 'map_scale')`：
- 地图上 `1` 个 `PageUnit` 对应的实地距离（单位 `MapUnit`）为：
  ```
  num = S × meters_per(PageUnit) / meters_per(MapUnit)
  ```
- 各长度单位换算到米（精确定义，来自 SI/国际英尺）：
  - `esriInches` (1) → `0.0254`
  - `esriPoints` (2) → `0.0254 / 72.0`
  - `esriFeet` (3) → `0.3048`
  - `esriYards` (4) → `0.9144`
  - `esriMiles` (5) → `1609.344`
  - `esriNauticalMiles` (6) → `1852.0`
  - `esriMillimeters` (7) → `0.001`
  - `esriCentimeters` (8) → `0.01`
  - `esriMeters` (9) → `1.0`
  - `esriKilometers` (10) → `1000.0`
  - `esriDecimeters` (12) → `0.1`
- 不可换算单位：
  - `esriUnknownUnits` (0)：按 `0x68abbf60` 恒等返回或需绑定地图坐标系单位（当前写出层拿不到地图单位），不可精确换算时回退为诊断或 `factor = 1.0` 并明确标注近似。
  - `esriDecimalDegrees` (11)：球面/椭球弧度换算依赖纬度，无法用固定标量表达，必须输出诊断且不生成错误数值。

#### 动态表达式模板

在 `labelText` 中生成（单引号需按 QGIS 表达式规则转义为 `''`，再经 XML `escape()`）：
```text
[% concat('1 <page_unit_label><separator>', format_number(map_get(item_variables('<map_id>'), 'map_scale') * <factor>, <decimals>), ' <map_unit_label>') %]
```
示例（`PageUnits = cm`, `MapUnits = km`, `PageUnitLabel = "cm"`, `MapUnitLabel = "km"`, `Separator = " = "`, `decimals = 2`）：
```text
[% concat('1 cm = ', format_number(map_get(item_variables('map-0'), 'map_scale') * 0.00001, 2), ' km') %]
```

> 说明：`QgsLayoutItemLabel::setText` 在 QGIS 4.4.1 中默认解析 `[% ... %]` 动态表达式（已通过 `lbl.currentText()` 实测验证）。

#### 精确可表达 vs 需诊断清单

| 维度 | 能否精确表达 | 说明 / 诊断策略 |
| --- | --- | --- |
| 文本拼装结构 `1 {PageUnitLabel}{Separator}{numStr} {MapUnitLabel}` | ✅ 精确 | 与 `Map.dll` `0x79456a70` 静态分析一致；`Separator` 缺省（版本 `<3`）取 `" = "` |
| 比例动态联动 | ✅ 精确（前提：地图项有 `id`） | 使用 `map_get(item_variables('<map_id>'), 'map_scale')`；若 `map_frame_index` 为 `None` 或未找到目标地图项，则无法动态求值，回退不投影并输出诊断 |
| 线型单位换算（in/pt/ft/yd/mi/nmi/mm/cm/dm/m/km） | ✅ 精确 | 固定 SI 常数比值 `meters_per(PageUnit) / meters_per(MapUnit)` |
| `esriDecimalDegrees` / `esriUnknownUnits` | ❌ 需诊断 | `DecimalDegrees` 不可用固定比例换算；`UnknownUnits` 写出层缺少地图坐标系单位信息，输出诊断 |
| `INumberFormat` 格式化 | ⚠️ 部分近似 | `format_number(x, decimals)` 支持小数位（可近似承接 `NumericFormat` 的 `RoundingValue`）；`ShowPlusSign`、`ZeroPad`、自定义千分位/小数点、`AlignmentOption`/`AlignmentWidth` 与非 `NumericFormat` 子类需输出诊断 |
| `ITextElement` 字体/颜色 | ⚠️ 视现有投影而定 | 当前 `ScaleText` 投影未提取 `text_element` 内的 `TextSymbol`；写出时沿用 `write_text` 现有 `layout-text-font-unavailable` 诊断（后续可接入） |
| `Format`（`+0xf4`） | 无需表达 | 10.1 `0x79456a70` 不读取该字段，无需诊断 |
| RTL / LRM 标记 | ⚠️ 可选诊断 | 非常见场景，如需保留可在检测到 RTL 环境或字符时说明 |

### 2.4 推荐的 Rust 改动点

1. **`src/model/layout.rs`**：
   - 在 `LayoutItem` 或 `TextItem` 上支持表达动态比例文本：可在 `TextItem` 上新增 `pub dynamic_scale: Option<DynamicScaleText>`，含：
     - `map_frame_index: Option<usize>`
     - `page_unit_label: String`
     - `map_unit_label: String`
     - `separator: String`
     - `scale_factor: f64`
     - `decimals: Option<u32>`
2. **`src/mapping/layout_surrounds.rs`**：
   - 在 `project_scale_text` 中新增 `SCALE_TEXT_STYLE_RELATIVE = 1` 与 `SCALE_TEXT_STYLE_CUSTOM = 2` 分支。
   - 检查 `map_frame_index`、`page_units()`、`map_units()`，计算 `scale_factor`；从 `number_format` 读取 `RoundingValue` 作为 `decimals`；为不支持的单位、数字格式细节与未提取的 `ITextElement` 样式附诊断。
3. **`src/output/qgis_layout.rs`**：
   - **必须改动**：为 `<LayoutItem type="65639" ...>` 增加稳定唯一的 `id="map-{frame_index}"`（或 `id="{uuid}"`），同时保持原有 `uuid` 不变。
   - `write_text`（或新函数）接收 `map_id_by_frame` 表；若为 `DynamicScaleText`，拼装 `[% concat(...) %]` 并对单引号做表达式转义。
4. **测试**：
   - 单元测试验证：Relative / Custom 拼装表达式字符串、单位换算因子、版本 `<3` 默认 `" = "` 分隔符、单引号转义、`DecimalDegrees`/`UnknownUnits`/无绑定地图的诊断。
   - PyQGIS 4.4.1 读回测试验证：`QgsLayoutItemMap.id()` 与 `QgsLayoutItemLabel.currentText()` 动态求值结果正确。

---

## 三、10.1 静态核实结果（2026-12-26 已闭合）

已直接对照 `Map.dll`（10.1.0.3035）、`carto.tlb`、`sys.tlb` 核实完成：
1. **`esriScaleBarPos`**（`carto.tlb` TypeInfo `[675]`，0..13）与 **`esriVertPosEnum`**（`carto.tlb` TypeInfo `[623]`，0..4）全部核实；纠正上文初稿：`LabelPosition` 实际使用 `esriVertPosEnum`（`0=Above/1=Top → fadd`，`3=Bottom/4=Below → fsub`，同时证实 10.1 页面 y 轴向上，顺带佐证 `IScaleMarks.MarkPosition` 的 Up/Down 约定）。
2. **`IScaleBar::LabelGap`**（及 `UnitLabelGap`）确认为 **磅（`pt`）**：`carto.tlb` 参数名 `points`，构造默认 `3.0`，`get/put` 直接读写无换算。
3. **`INumericFormat::RoundingOption`** 类型库准确名称为 **`esriRoundingOptionEnum`**（`sys.tlb` TypeInfo `[197]`：`0=esriRoundNumberOfDecimals`、`1=esriRoundNumberOfSignificantDigits`），与 QGIS 精确一一对应。
4. 仍待验证：真实 MXD 样本与 ArcMap 10.1 / QGIS 界面人工目视验收。
