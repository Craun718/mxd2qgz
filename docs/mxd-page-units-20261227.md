# 布局页面单位的持久化字段与换算

基线 `dev` `610a8f26`。此前布局页面与元素几何一律按厘米解释，Africa.mxd 的 8.5 × 11 页面因此被写成 85 × 110 mm。本轮定位了 ArcMap 10.1 `IPage::Units` 的持久化字段，并按源单位统一换算为 QGIS 布局使用的毫米。

## 原生证据

模块为 PageLayout.dll 10.1.0.3035，PE32 x86。地址均为首选虚拟地址。

| 函数 | 作用 |
| --- | --- |
| `0x7b6aaee0` | `IPage::Load`。依次读取版本（u16）、paper_id（i32）、raw_8c（i32）、orientation（u16）、units（i32）、宽与高（f64）、包络、两个 short 和三个对象槽。 |
| `0x7b6ab2f0` | `IPage::Save`。按相同顺序写回上述字段。 |
| `0x7b6abca0` | `IPage::get_Units`。读接口 `+0x20`，即完整 Page 对象 `+0x38`。 |
| `0x7b6abd90` | `IPage::put_Units`。调用 `0x7b6abcd0`，用 `ConvertUnits` 换算宽、高与包络后改写单位字段。 |

`put_Units` 的换算证明 `IPage::Width`、`IPage::Height` 与页面元素几何都以该单位保存。Load 在 orientation 之后读取的 4 字节因此就是 `esriUnits`，不是未知的 `raw_84`。

线性单位取 10.1 `esriSystem.olb` 的 `esriUnits` 枚举：`esriInches=1`、`esriPoints=2`、`esriFeet=3`、`esriYards=4`、`esriMiles=5`、`esriNauticalMiles=6`、`esriMillimeters=7`、`esriCentimeters=8`、`esriMeters=9`、`esriKilometers=10`、`esriDecimeters=12`。`esriUnknownUnits=0`、`esriDecimalDegrees=11`、`esriUnitsLast=13` 与枚举外值不是页面长度单位。

## 样本字节

| 样本 | `/PageLayout` 流内 Page 正文 | units 字段 | 页面 | orientation |
| --- | --- | --- | --- | --- |
| `temp/arcmap101-media-mxd/Africa.mxd` | `0x300f1` | `0x300fd = 01 00 00 00`（英寸） | 8.5 × 11 | 1 |
| `samples/测试底图.mxd` | `0x34989` | `01 00 00 00` 之后的值 8（厘米） | 29.7 × 21 | 1 |

Africa.mxd 的 MD5 为 `4fed34c437706387a18b3e4a3e596e93`，与 10.1 安装介质 `Desktop/MapTemplates/Traditional Layouts/World/Africa.mxd` 相同。旧记录中的 `0x1cf1` 是引用表位置，不是 Page 正文；正文从 `0x300f1` 开始，units 位于 `0x300fd`。

## 转换

- `Page10_1.raw_84` 更名为 `units`，读取器与投影使用同一字段。
- `PageUnit` 覆盖上述 11 个线性单位，提供 `from_esri_units` 与毫米换算。非线性值或枚举外值推入 `LayoutNote`，页面与元素几何按厘米回退。
- `Layout::rescaled_to` 返回几何换算副本：页面尺寸、地图框、文本、图例、比例尺、指北针、图片、形状、标记、折线与多边形坐标统一换算；地图框显示范围、比例尺参数等地图单位量保持不变。
- `layout_xml_with_diagnostics` 先换算为厘米，再按 QGIS 左上原点换算并乘 10 写出毫米。旧的 `layout-page-unit-assumed` 诊断已删除，`layout-page-origin-assumed` 保留。

## 验证

- `tests/output/qgis_layout.rs::inch_page_scales_page_and_element_geometry_to_millimetres`：8.5 × 11 英寸页面写出 `215.9,279.4,mm`；地图项 `12.7,12.7,mm` / `190.5,254,mm`；地图范围不变。
- `tests/research/rounds/round3_line_page_layout.rs::africa_page_persists_inch_units_with_letter_size`（ignored，需本地 10.1 介质）：原始 units 为 1、页面为 8.5 × 11，投影为 `PageUnit::Inches`。
- `cargo test --test maps`：187 passed、8 ignored。
- `cargo test --test output`：313 passed、28 ignored。
- 实际转换 `Africa.mxd` 成功，QGS 页面为 `215.9,279.4,mm`，地图项位置与尺寸按英寸换算。

## 边界

`esriInches`（1）与 `esriCentimeters`（8）有样本字节实证，其余线性值沿用 10.1 `esriSystem.olb` 枚举表。源坐标左下原点、Y 向上仍是由 ArcObjects 公开约定与样本支持的推断，已由 `layout-page-origin-assumed` 标注。未做 ArcMap 10.1 源工程与 QGIS 界面的人工目视验收。
