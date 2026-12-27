"""布局图例、比例尺与指北针读回核对；这不是在 QGIS 中目视检查。"""

import math
import os
import sys

from qgis.core import (
    QgsApplication,
    QgsLayoutExporter,
    QgsLayoutItemLegend,
    QgsLayoutItemMap,
    QgsLayoutItemPicture,
    QgsLayoutItemScaleBar,
    QgsLayoutItemLabel,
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
legends = [item for item in items if isinstance(item, QgsLayoutItemLegend)]
scalebars = [item for item in items if isinstance(item, QgsLayoutItemScaleBar)]
pictures = [item for item in items if isinstance(item, QgsLayoutItemPicture)]
assert len(maps) == 1 and len(legends) == 1 and len(scalebars) == 1 and len(pictures) == 1, (
    len(maps),
    len(legends),
    len(scalebars),
    len(pictures),
)
assert not [item for item in items if isinstance(item, QgsLayoutItemLabel)]

map_item = maps[0]
assert map_item.uuid() == "{5d2a7b1c-0000-4000-8000-000000000000}", map_item.uuid()
assert [layer.name() for layer in project.mapLayers().values()] == ["points"]

legend = legends[0]
assert legend.uuid() == "{5d2a7b1c-0000-4000-8000-000000000001}", legend.uuid()
assert legend.title() == "图例标题", legend.title()
assert legend.linkedMap() is map_item, legend.linkedMap()
assert legend.syncMode() == Qgis.LegendSyncMode.AllProjectLayers, legend.syncMode()
root = legend.model().rootGroup()
assert [layer.name() for layer in root.findLayers()] == ["points"], [
    layer.name() for layer in root.findLayers()
]
assert not legend.resizeToContents()
assert (legend.positionWithUnits().x(), legend.positionWithUnits().y()) == (230.0, 20.0)
assert (legend.sizeWithUnits().width(), legend.sizeWithUnits().height()) == (50.0, 90.0)

scalebar = scalebars[0]
assert scalebar.uuid() == "{5d2a7b1c-0000-4000-8000-000000000002}", scalebar.uuid()
assert scalebar.linkedMap() is map_item
assert scalebar.units() == Qgis.DistanceUnit.Meters, scalebar.units()
assert scalebar.unitLabel() == "米", scalebar.unitLabel()
assert scalebar.numberOfSegments() == 1, scalebar.numberOfSegments()
assert scalebar.numberOfSegmentsLeft() == 1, scalebar.numberOfSegmentsLeft()
assert scalebar.numberOfSubdivisions() == 2, scalebar.numberOfSubdivisions()
assert scalebar.segmentSizeMode() == Qgis.ScaleBarSegmentSizeMode.Fixed, scalebar.segmentSizeMode()
assert abs(scalebar.unitsPerSegment() - 500.0) < 1e-6, scalebar.unitsPerSegment()
assert abs(scalebar.mapUnitsPerScaleBarUnit() - 1.0) < 1e-6, scalebar.mapUnitsPerScaleBarUnit()
assert (scalebar.positionWithUnits().x(), scalebar.positionWithUnits().y()) == (20.0, 190.0)

picture = pictures[0]
assert picture.uuid() == "{5d2a7b1c-0000-4000-8000-000000000003}", picture.uuid()
assert picture.picturePath() == ":/images/north_arrows/layout_default_north_arrow.svg"
assert picture.northMode() == QgsLayoutItemPicture.GridNorth
assert picture.northOffset() == 0.0
assert (picture.positionWithUnits().x(), picture.positionWithUnits().y()) == (270.0, 15.0)
assert (picture.sizeWithUnits().width(), picture.sizeWithUnits().height()) == (15.0, 25.0)

layout.refresh()
exporter = QgsLayoutExporter(layout)
image = exporter.renderPageToImage(0)
assert not image.isNull(), "布局渲染失败"
assert scalebar.unitsPerSegment() > 0 and math.isfinite(scalebar.unitsPerSegment()), (
    scalebar.unitsPerSegment()
)
dpi_scale = 300 / 25.4


def dark_pixels(left_mm, top_mm, width_mm, height_mm):
    left = math.floor(left_mm * dpi_scale) + 3
    top = math.floor(top_mm * dpi_scale) + 3
    right = left + math.floor(width_mm * dpi_scale) - 6
    bottom = top + math.floor(height_mm * dpi_scale) - 6
    dark = 0
    for y in range(top, bottom, 2):
        for x in range(left, right, 2):
            if image.pixelColor(x, y).lightness() < 200:
                dark += 1
    return dark


# 图例标题与图层名、比例尺刻度与标签、指北针箭头都应在渲染页上留下像素。
legend_dark = dark_pixels(230, 20, 50, 90)
scalebar_dark = dark_pixels(20, 190, 100, 10)
north_dark = dark_pixels(270, 15, 15, 25)
assert legend_dark > 20, f"图例区域没有渲染出内容，暗像素 {legend_dark}"
assert scalebar_dark > 20, f"比例尺区域没有渲染出内容，暗像素 {scalebar_dark}"
assert north_dark > 10, f"指北针区域没有渲染出内容，暗像素 {north_dark}"
print(
    "surrounds ok:",
    "legend dark",
    legend_dark,
    "scalebar dark",
    scalebar_dark,
    "unitsPerSegment",
    scalebar.unitsPerSegment(),
    "north dark",
    north_dark,
)
del image, exporter
sys.stdout.flush()
app.exitQgis()
os._exit(0)
