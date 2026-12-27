# 栅格分级末类的 QGIS 写出

## ArcMap 10.1 依据

沿用[栅格分级区间边界取证](mxd-10.1-raster-classify-boundary.md)，
本轮未重新提取或运行 ArcMap 模块。取证使用 10.1.0.3035 的
`RasterRenderer.dll` 和 `RasterCoreLib.dll`，文件身份和哈希见该文。
`RasterRenderer.dll` Draw（`0x7c98a710`）经准备色表（`0x7c970170`）
和虚表分派（`0x7c970950`）调用 `RasterCoreLib` 的像元分级。
`PrepareDiapasones`（`0x7bed7430`）与 `FindIndex`（`0x7bed7ad0`）
只在内部断点换类，断点本身归低值侧。此前在 Wine 中直接调用
`RasterCoreLib.dll` 的导出，确认末断点及其以上的有限值都取末类，
包括 Float64 的最大有限值。

## QGIS 4.4.1-Auckland 本地实测

用本机 `/usr/bin/python3` 和 `QT_QPA_PLATFORM=offscreen`，
将 Float64 GeoTIFF 载入 `QgsRasterLayer`，应用
`singlebandpseudocolor` 渲染器并保存、读回 `.qgs`。断点为
0 / 10 / 20 / 30，图例类为低（红）、中（绿）、高（蓝）。对照读回后
`QgsColorRampShader.shade()`、渲染器 `block()` 和
`QgsLayerTreeModel.layerLegendNodes()`。

| 写法 | 末断点以上有限值 | 图层树中的类别标签 |
| --- | --- | --- |
| 条目上界 10 / 20 / 30 | 透明 | 低、中、高 |
| 保留原条目，再追加同色的最大有限值条目 | 高 | 低、中、高、高 |
| 将最后一个条目的上界改为最大有限值 | 高 | 低、中、高 |
| 将最后一个条目的上界改为 `inf` | 高 | 低、中、高 |

表中只计类别标签。该测试的图层树还显示波段标题 `Band 1 (Gray)`。
`inf` 方案下，10 和 20 恰好落在断点时仍分别取低和中，向上相邻的
浮点数分别取中和高。30、向上相邻的浮点数、`1e300` 和最大有限值均取高。
`±inf`、NaN 和 GeoTIFF 声明的 NoData 像元在渲染块中透明。
另以单类和内部断点为 `-1.5e308`、`-1.3e308` 的多类配置复核，
两种替换末项的写法均保留所测边界的类别归属。

QGIS 自身用 `QgsColorRampShader.classifyColorRamp(3)` 生成范围
0–30 的三类等距离散色带时，`writeXml()` 输出 `maximumValue="30"`
和条目上界 `10`、`20`、`inf`。用该原生写法替换末项的上界，
范围字段 `classificationMin/Max` 和 `minimumValue/maximumValue`
仍取源断点，颜色及图例标签取源类别。

## 回归与证据边界

`tests/output/qgis_raster_classify.rs` 检查写出的 XML、QGIS 工程读回、
内部断点及其向上相邻浮点数的着色、末断点以上至最大有限值的着色，以及
实际栅格渲染块和图层树的类别标签。本轮未在 ArcMap 10.1 或 QGIS 界面
人工目视验收。ArcMap 的非有限值类别和背景槽行为仍见原取证，QGIS
栅格着色器在实测中对非有限值保持透明。
