"""布局读回核对；这不是在 QGIS 中目视检查。"""

import math
import sys

from qgis.core import (
    QgsApplication,
    QgsLayoutExporter,
    QgsLayoutItemLabel,
    QgsLayoutItemMap,
    QgsProject,
)

app = QgsApplication([], False)
app.initQgis()

project = QgsProject()
assert project.read(sys.argv[1]), project.error()
layouts = project.layoutManager().layouts()
assert [layout.name() for layout in layouts] == ["布局 <一>"], [layout.name() for layout in layouts]
layout = layouts[0]
page = layout.pageCollection().page(0)
# 厘米 → 毫米：29.7 × 21.0 → 297 × 210。
assert abs(page.pageSize().width() - 297.0) < 1e-6, page.pageSize()
assert abs(page.pageSize().height() - 210.0) < 1e-6, page.pageSize()

maps = [item for item in layout.items() if isinstance(item, QgsLayoutItemMap)]
labels = [item for item in layout.items() if isinstance(item, QgsLayoutItemLabel)]
assert len(maps) == 1 and len(labels) == 1, (len(maps), len(labels))

map_item = maps[0]
# 左下原点 (2, 2) + 高 15 cm → QGIS 左上原点顶边 21 − 17 = 4 cm。
assert (map_item.positionWithUnits().x(), map_item.positionWithUnits().y()) == (20.0, 40.0), (
    map_item.positionWithUnits().x(),
    map_item.positionWithUnits().y(),
)
assert (map_item.sizeWithUnits().width(), map_item.sizeWithUnits().height()) == (200.0, 150.0)
extent = map_item.extent()
assert (
    extent.xMinimum(),
    extent.yMinimum(),
    extent.xMaximum(),
    extent.yMaximum(),
) == (0.0, 0.0, 20.0, 15.0), extent.toString()
# keepLayerSet=false：地图项跟随工程图层树。QGIS 读回时 `layers()` 是延迟
# 解析的（读回后为空不代表不渲染），因此用实际渲染核对地图区域。
assert not map_item.keepLayerSet()
assert [layer.name() for layer in project.mapLayers().values()] == ["points"]
exporter = QgsLayoutExporter(layout)
image = exporter.renderPageToImage(0)
assert not image.isNull(), "布局渲染失败"
# 300 dpi 下 1 mm ≈ 11.81 px；地图项 (20, 40) mm，大小 (200, 150) mm。
dpi_scale = 300 / 25.4
left = math.floor(20 * dpi_scale) + 4
top = math.floor(40 * dpi_scale) + 4
width = math.floor(200 * dpi_scale) - 8
height = math.floor(150 * dpi_scale) - 8
dark = 0
for y in range(top, top + height, 2):
    for x in range(left, left + width, 2):
        if image.pixelColor(x, y).lightness() < 240:
            dark += 1
assert dark > 20, f"地图区域没有渲染出图层，暗像素 {dark}"
# 先释放渲染图像与导出器，避免 QGIS 在解释器退出时清理大图触发
# std::bad_alloc（4.4 的清理顺序问题，与读回结果无关）。
del image, exporter

label = labels[0]
assert label.text() == "布局标题 <&>", label.text()
assert (label.positionWithUnits().x(), label.positionWithUnits().y()) == (220.0, 30.0)
fmt = label.textFormat()
assert fmt.font().family() == "SimSun", fmt.font().family()
assert fmt.font().pointSize() == 12, fmt.font().pointSize()
assert fmt.font().weight() == 700, fmt.font().weight()
assert fmt.font().italic()
assert fmt.color().name() == "#ff2b06", fmt.color().name()
print(
    "layout ok:",
    layout.name(),
    "page",
    page.pageSize().width(),
    page.pageSize().height(),
    "map dark pixels",
    dark,
    "label",
    label.text(),
)
sys.stdout.flush()
app.exitQgis()
import os

# exitQgis 后不再执行 Python 对象析构，规避 QGIS 4.4 静态清理阶段的崩溃。
os._exit(0)
