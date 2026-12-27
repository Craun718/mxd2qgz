# 布局图例间距与默认色块尺寸映射（2026-12-27）

基线：`dev` `d6929e6`。

## 原生证据

模块：`temp/agent-map-surround/Map.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A`（PE32 x86，10.1.0.3035，`ImageBase 0x793a0000`）。

`LegendFormat` 构造函数（由 IPS 虚表 `0x794860a0` 引用定位在 `0x793dfe33`）于 `0x793dfe47..0x793dfede` 写入默认初值，与 `LegendFormat::Load` `0x793e0c50` 及 [属性 getter 表](arcmap-10.1-legend-family.md) 一一对应：

| 偏移 | 字段 | 构造初值 | 单位与语义 |
| --- | --- | --- | --- |
| `+0x28` | `ShowTitle` | `0xFFFF` | `VARIANT_BOOL`（非零为显示） |
| `+0x30` | `TitlePosition` | `1` | 枚举值 |
| `+0x38` | `TitleGap` | `8.0` | 磅（pt） |
| `+0x40` | `VerticalItemGap` | `5.0` | 磅（pt） |
| `+0x48` | `HorizontalItemGap` | `5.0` | 磅（pt） |
| `+0x50` | `LayerNameGap` | `5.0` | 磅（pt） |
| `+0x58` | `GroupGap` | `5.0` | 磅（pt） |
| `+0x60` | `HeadingGap` | `5.0` | 磅（pt） |
| `+0x68` | `TextGap` | `5.0` | 磅（pt） |
| `+0x70` | `VerticalPatchGap` | `5.0` | 磅（pt） |
| `+0x78` | `HorizontalPatchGap` | `5.0` | 磅（pt） |
| `+0x80` | `DefaultPatchWidth` | `24.0` | 磅（pt，≈8.47 mm） |
| `+0x88` | `DefaultPatchHeight` | `12.0` | 磅（pt，≈4.23 mm） |
| `+0x90` | `LabelWidth`（v2+） | `0.0` | 磅（pt） |
| `+0x98` | `DescriptionWidth`（v2+） | `0.0` | 磅（pt） |

## QGIS 4.4.1 映射与验证

所有已映射值按 `pt × 25.4 / 72.0` 换算为毫米（mm）写出到 `QgsLayoutItemLegend`（`type="65642"`）：

- `DefaultPatchWidth` → `symbolWidth`（仅有限且 > 0）
- `DefaultPatchHeight` → `symbolHeight`（仅有限且 > 0）
- `HorizontalItemGap` → `columnSpace`（仅有限且 ≥ 0）
- `TitleGap` → `<styles><style name="title" marginBottom="…"/></styles>`
- `GroupGap` → `<style name="group" marginTop="…"/>`
- `LayerNameGap` → `<style name="subgroup" marginTop="…"/>`
- `VerticalItemGap` → `<style name="symbol" marginTop="…"/>`
- `HorizontalPatchGap` → `<style name="symbolLabel" marginLeft="…"/>`
- `ShowTitle == 0` 时省略 `title` 属性。

PyQGIS 4.4.1-Auckland 实测精简 `<style>` 子元素（不含 `<text-style>`）可正确读回各项 margin 并保留默认字体（`Sans Serif 9`）。

未映射字段：`HeadingGap`、`TextGap`、`VerticalPatchGap`、`TitlePosition`、`ScaleGraphicsOnResize`、`LabelWidth`、`DescriptionWidth`（QGIS 布局图例无直接对应字段）。

## 验证与边界

- 实现：`src/model/layout.rs`（`LegendSpacing`）、`src/mapping/layout_legend.rs`、`src/output/qgis_layout_legend.rs`。
- 测试：`tests/output_layout/legend_spacing.rs` 3 项单测 + 1 项 PyQGIS 4.4.1 API 读回测试通过。
- 未在 ArcMap 10.1 或 QGIS 界面中进行人工目视验收。
