"""MapTitle 文本与 Numeric / Line Ticks Middle 比例尺读回核对；这不是在 QGIS 中目视检查。"""

import math
import os
import sys

from qgis.core import (
    QgsApplication,
    QgsLayoutExporter,
    QgsLayoutItemLabel,
    QgsLayoutItemMap,
    QgsLayoutItemScaleBar,
    QgsProject,
    Qgis,
)

app = QgsApplication([], False)
app.initQgis()

project = QgsProject()
assert project.read(sys.argv[1]), project.error()
layouts = project.layoutManager().layouts()
assert [layout.name() for layout in layouts] == ["布局"], [layout.name() for layout in layouts]
layout = layouts[0]
page = layout.pageCollection().page(0)
assert abs(page.pageSize().width() - 297.0) < 1e-6, page.pageSize()
assert abs(page.pageSize().height() - 210.0) < 1e-6, page.pageSize()

items = layout.items()
maps = [item for item in items if isinstance(item, QgsLayoutItemMap)]
labels = [item for item in items if isinstance(item, QgsLayoutItemLabel)]
scalebars = {item.uuid(): item for item in items if isinstance(item, QgsLayoutItemScaleBar)}
assert len(maps) == 1 and len(labels) == 1, (len(maps), len(labels))
assert sorted(scalebars) == [
    "{5d2a7b1c-0000-4000-8000-000000000002}",
    "{5d2a7b1c-0000-4000-8000-000000000003}",
], sorted(scalebars)
map_item = maps[0]
assert map_item.uuid() == "{5d2a7b1c-0000-4000-8000-000000000000}", map_item.uuid()

# MapTitle：名称字段作为标题文本写出为 QgsLayoutItemLabel。
label = labels[0]
assert label.text() == "测试地图标题", label.text()
position = label.positionWithUnits()
assert (position.x(), position.y()) == (200.0, 15.0), position
size = label.sizeWithUnits()
assert (size.width(), size.height()) == (70.0, 15.0), size

# ScaleText（Absolute）→ Numeric：只显示地图比例，不读单位与分划。
numeric = scalebars["{5d2a7b1c-0000-4000-8000-000000000002}"]
assert numeric.style() == "Numeric", numeric.style()
assert numeric.linkedMap() is map_item, numeric.linkedMap()
position = numeric.positionWithUnits()
assert (position.x(), position.y()) == (20.0, 190.0), position

# ScaleLine → Line Ticks Middle：Divisions 4 拆为零点左 2 段、右 2 段；细分 3；
# 两个刻度高度源为 5 / 2 磅，QGIS 以毫米保存（1 pt = 25.4 / 72 mm）；三个
# ILineSymbol 槽按流序写入 lineSymbol / divisionLineSymbol / subdivisionLineSymbol。
line = scalebars["{5d2a7b1c-0000-4000-8000-000000000003}"]
assert line.style() == "Line Ticks Middle", line.style()
assert line.linkedMap() is map_item, line.linkedMap()
assert line.numberOfSegments() == 2, line.numberOfSegments()
assert line.numberOfSegmentsLeft() == 2, line.numberOfSegmentsLeft()
assert line.numberOfSubdivisions() == 3, line.numberOfSubdivisions()
assert abs(line.height() - 5.0 * 25.4 / 72.0) < 1e-5, line.height()
assert abs(line.subdivisionsHeight() - 2.0 * 25.4 / 72.0) < 1e-5, line.subdivisionsHeight()
for symbol, color in (
    (line.lineSymbol(), "#ff0000"),
    (line.divisionLineSymbol(), "#0000ff"),
    (line.subdivisionLineSymbol(), "#ff00ff"),
):
    assert symbol.color().name() == color, (symbol.color().name(), color)
    # 线宽同样以磅保存，读回为毫米。
    assert abs(symbol.width() - 0.4 * 25.4 / 72.0) < 1e-6, symbol.width()
assert line.units() == Qgis.DistanceUnit.Meters, line.units()
assert line.unitLabel() == "米", line.unitLabel()
assert line.segmentSizeMode() == Qgis.ScaleBarSegmentSizeMode.Fixed, line.segmentSizeMode()
assert abs(line.unitsPerSegment() - 500.0) < 1e-6, line.unitsPerSegment()
assert abs(line.mapUnitsPerScaleBarUnit() - 1.0) < 1e-6, line.mapUnitsPerScaleBarUnit()
position = line.positionWithUnits()
assert (position.x(), position.y()) == (140.0, 190.0), position
size = line.sizeWithUnits()
# Fixed 模式下 QGIS 4.4 按 unitsPerSegment 与地图比例计算实际宽度（本测试比例下约 12.8 mm）。
assert size.width() > 0.0 and size.height() >= 10.0, size

layout.refresh()
assert line.unitsPerSegment() > 0 and math.isfinite(line.unitsPerSegment()), (
    line.unitsPerSegment()
)

exporter = QgsLayoutExporter(layout)
image = exporter.renderPageToImage(0)
assert not image.isNull(), "布局渲染失败"
dpi_scale = 300 / 25.4


def dark_pixels(item):
    """按项的实际矩形（四周留 3 mm）统计渲染页上的暗像素。"""
    pos, size = item.positionWithUnits(), item.sizeWithUnits()
    left = math.floor(pos.x() * dpi_scale) + 3
    top = math.floor(pos.y() * dpi_scale) + 3
    right = left + math.floor(size.width() * dpi_scale) - 6
    bottom = top + math.floor(size.height() * dpi_scale) - 6
    dark = 0
    for y in range(top, bottom, 2):
        for x in range(left, right, 2):
            if image.pixelColor(x, y).lightness() < 200:
                dark += 1
    return dark


# 标题文字、Numeric 比例文字与线刻度都应在渲染页上留下像素。
label_dark = dark_pixels(label)
numeric_dark = dark_pixels(numeric)
line_dark = dark_pixels(line)
assert label_dark > 20, f"标题区域没有渲染出内容，暗像素 {label_dark}"
assert numeric_dark > 10, f"Numeric 比例尺区域没有渲染出内容，暗像素 {numeric_dark}"
assert line_dark > 20, f"线刻度比例尺区域没有渲染出内容，暗像素 {line_dark}"
size = numeric.sizeWithUnits()
print(
    "scale title ok:",
    "label dark",
    label_dark,
    "numeric dark",
    numeric_dark,
    "line dark",
    line_dark,
    "unitsPerSegment",
    line.unitsPerSegment(),
    "numeric size",
    size.width(),
    size.height(),
)
del image, exporter
sys.stdout.flush()
app.exitQgis()
os._exit(0)
