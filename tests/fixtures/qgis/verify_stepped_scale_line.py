"""读回转换器写出的阶梯比例尺及独立刻度，核对地图联动。"""

from collections import Counter
import os
import sys
from pathlib import Path

from qgis.PyQt.QtCore import Qt
from qgis.core import (
    Qgis,
    QgsApplication,
    QgsGeometryGeneratorSymbolLayer,
    QgsLayoutExporter,
    QgsLayoutItemScaleBar,
    QgsProject,
    QgsRasterLineSymbolLayer,
    QgsRectangle,
)

DPI = 254
PX_PER_MM = DPI / 25.4


def read_bars(project, path):
    project.clear()
    assert project.read(str(path)), project.readError()
    layout = project.layoutManager().layouts()[0]
    bars = [item for item in layout.items() if isinstance(item, QgsLayoutItemScaleBar)]
    for bar in bars:
        assert bar.style() == "stepped", bar.style()
        assert bar.linkedMap() is not None
        assert bar.unitsPerSegment() == 500 and bar.units() == Qgis.DistanceUnit.Meters
    return layout, sorted(bars, key=lambda bar: bar.positionWithUnits().y())


def assert_picture(symbol, root, filename):
    assert symbol.symbolLayerCount() == 1
    assert_picture_layer(symbol.symbolLayer(0), root, filename)


def assert_picture_layer(layer, root, filename):
    assert isinstance(layer, QgsRasterLineSymbolLayer), type(layer)
    path = Path(layer.path())
    if not path.is_absolute():
        path = root / path
    assert path.read_bytes() == (root / "stepped_images" / filename).read_bytes(), path


def verify_pictures(project, root):
    layout, (bar,) = read_bars(project, root / "stepped.qgs")
    assert abs(bar.height() - 3.5 * 25.4 / 72.0) < 1e-6, bar.height()
    assert bar.numberOfSegmentsLeft() == 3 and bar.numberOfSegments() == 3
    symbol = bar.lineSymbol()
    assert symbol.symbolLayerCount() == 3
    for index, filename in enumerate(("picture_0.png", "picture_1.png")):
        layer = symbol.symbolLayer(index)
        assert isinstance(layer, QgsGeometryGeneratorSymbolLayer), type(layer)
        assert layer.units() == Qgis.RenderUnit.Millimeters
        assert_picture(layer.subSymbol(), root, filename)
    assert_picture_layer(symbol.symbolLayer(2), root, "picture_0.png")
    assert_picture(bar.divisionLineSymbol(), root, "picture_0.png")
    assert_picture(bar.subdivisionLineSymbol(), root, "picture_1.png")
    image = QgsLayoutExporter(layout).renderPageToImage(0, dpi=DPI)
    red, _, _ = color_columns(image, bar)
    rows = Counter(y for ys in red.values() for y in ys)
    # 水平阶梯有大量连续红像素；其下分别抽查两种长度的图片刻度。
    base = max(y for y, count in rows.items() if count > 150)
    for offset, expected in ((1.0, 13), (3.5, 5)):
        y = base + round(offset * PX_PER_MM)
        actual = len(centers(x for x, ys in red.items() if y in ys))
        assert actual == expected, (y, offset, actual, expected)
    print("RasterLine children share the two sidecar files and render both mark heights")


def color_columns(image, bar):
    pos = bar.positionWithUnits()
    samples = [{}, {}, {}]
    for y in range(round((pos.y() - 2) * PX_PER_MM), round((pos.y() + 21) * PX_PER_MM)):
        for x in range(round(pos.x() * PX_PER_MM), round((pos.x() + 85) * PX_PER_MM)):
            color = image.pixelColor(x, y)
            rgb = color.red(), color.green(), color.blue()
            for index, columns in enumerate(samples):
                if rgb[index] > 120 and all(value < 90 for axis, value in enumerate(rgb) if axis != index):
                    columns.setdefault(x, []).append(y)
    return samples


def centers(columns):
    runs = []
    for x in sorted(columns):
        if runs and x == runs[-1][-1] + 1:
            runs[-1].append(x)
        else:
            runs.append([x])
    return [run[len(run) // 2] for run in runs]


def assert_positions(columns, start, multiples, step):
    actual = [(x - start) / PX_PER_MM for x in centers(columns)]
    expected = [value * step for value in multiples]
    assert len(actual) == len(expected), (actual, expected)
    assert all(abs(a - b) < 0.7 for a, b in zip(actual, expected)), (actual, expected)


def verify_line_render(layout, bars, step):
    image = QgsLayoutExporter(layout).renderPageToImage(0, dpi=DPI)
    assert not image.isNull()
    for index, bar in enumerate(bars):
        red, green, blue = color_columns(image, bar)
        assert red, "缺少阶梯主线"
        start = min(red)
        assert abs((max(red) - start) / PX_PER_MM - 3 * step) < 0.7
        if index == 0:
            assert_positions(green, start, [0, 1, 2, 3], step)
            assert_positions(blue, start, [1/3, 2/3, 4/3, 5/3, 7/3, 8/3], step)
            assert all(any(b - a > 2 for a, b in zip(green[x], green[x][1:])) for x in centers(green))
        else:
            assert not green
            assert_positions(blue, start, [1/3, 2/3], step)
        red_bottom = max(max(ys) for ys in red.values())
        blue_bottom = max(max(ys) for ys in blue.values())
        assert abs((blue_bottom - red_bottom) / PX_PER_MM - 7 * 25.4 / 72.0) < 0.6
    print(f"segment={step} mm: dashed/full subdivisions and minor-only fallback render")


def verify_lines(project, root):
    layout, bars = read_bars(project, root / "line-ticks.qgs")
    assert len(bars) == 2
    for bar, count in zip(bars, (2, 1)):
        symbol = bar.lineSymbol()
        assert symbol.symbolLayerCount() == count + 1
        for index in range(count):
            layer = symbol.symbolLayer(index)
            assert isinstance(layer, QgsGeometryGeneratorSymbolLayer), type(layer)
            child = layer.subSymbol().symbolLayer(0)
            expected = Qt.PenStyle.DashLine if count == 2 and index == 0 else Qt.PenStyle.SolidLine
            assert child.penStyle() == expected
    map_item = bars[0].linkedMap()
    assert bars[1].linkedMap().uuid() == map_item.uuid()
    verify_line_render(layout, bars, 20)
    map_item.zoomToExtent(QgsRectangle(0, 0, 10000, 7500))
    verify_line_render(layout, bars, 10)


app = QgsApplication([], False)
app.initQgis()
project = QgsProject.instance()
root = Path(sys.argv[1])
verify_pictures(project, root)
verify_lines(project, root)
print(f"QGIS {Qgis.QGIS_VERSION}")
sys.stdout.flush()
app.exitQgis()
os._exit(0)
