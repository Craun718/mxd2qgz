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
    QgsMarkerLineSymbolLayer,
    QgsProject,
    QgsRasterMarkerSymbolLayer,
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


def assert_picture_layer(layer, root, filename, folder="stepped_images"):
    assert isinstance(layer, QgsRasterLineSymbolLayer), type(layer)
    path = Path(layer.path())
    if not path.is_absolute():
        path = root / path
    assert path.read_bytes() == (root / folder / filename).read_bytes(), path


def assert_raster_marker(layer, root, filename):
    assert isinstance(layer, QgsRasterMarkerSymbolLayer), type(layer)
    path = Path(layer.path())
    if not path.is_absolute():
        path = root / path
    assert path.read_bytes() == (root / "decorations_images" / filename).read_bytes(), path


def marker_line(symbol, index):
    layer = symbol.symbolLayer(index)
    assert isinstance(layer, QgsMarkerLineSymbolLayer), type(layer)
    return layer


def black_columns(image, bar):
    pos = bar.positionWithUnits()
    columns = {}
    for y in range(round((pos.y() - 2) * PX_PER_MM), round((pos.y() + 21) * PX_PER_MM)):
        for x in range(round(pos.x() * PX_PER_MM), round((pos.x() + 85) * PX_PER_MM)):
            color = image.pixelColor(x, y)
            if max(color.red(), color.green(), color.blue()) < 90:
                columns.setdefault(x, []).append(y)
    return columns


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


def verify_multilayer_ticks(project, root):
    layout, (bar,) = read_bars(project, root / "multilayer.qgs")
    symbol = bar.lineSymbol()
    assert symbol.symbolLayerCount() == 3
    major = symbol.symbolLayer(0).subSymbol()
    minor = symbol.symbolLayer(1).subSymbol()
    assert major.symbolLayerCount() == minor.symbolLayerCount() == 2
    assert major.symbolLayer(0).penStyle() == Qt.PenStyle.SolidLine
    template_layer = major.symbolLayer(1)
    assert template_layer.useCustomDashPattern()
    assert list(template_layer.customDashVector()) == [3, 2]
    assert template_layer.customDashPatternUnit() == Qgis.RenderUnit.Points
    assert_picture_layer(minor.symbolLayer(0), root, "picture_0.png", "multilayer_images")

    for step in (20, 10):
        image = QgsLayoutExporter(layout).renderPageToImage(0, dpi=DPI)
        red, green, blue = color_columns(image, bar)
        rows = Counter(y for ys in red.values() for y in ys)
        base = max(y for y, count in rows.items() if count > 100)
        start = min(x for x, ys in red.items() if base in ys)
        majors = [0, 1, 2, 3]
        minors = [1/3, 2/3, 4/3, 5/3, 7/3, 8/3]
        assert_positions(green, start, majors, step)
        for x in centers(green):
            assert any(b - a > 3 for a, b in zip(green[x], green[x][1:])), green[x]
        deep_row = base + round(4 * PX_PER_MM)
        major_blue = [x for x, ys in blue.items() if deep_row in ys]
        for mark in majors:
            center = start + mark * step * PX_PER_MM
            assert any(abs(x - center) < 12 for x in major_blue), (center, major_blue)
        near_row = base + round(1 * PX_PER_MM)
        assert_positions(
            [x for x, ys in blue.items() if near_row in ys
             and all(abs(x - start - m * step * PX_PER_MM) > 10 for m in majors)],
            start, minors, step,
        )
        minor_red = [x for x, ys in red.items() if near_row in ys]
        for mark in minors:
            center = start + mark * step * PX_PER_MM
            assert any(abs(x - center) < 8 for x in minor_red), (center, minor_red)
        bar.linkedMap().zoomToExtent(QgsRectangle(0, 0, 10000, 7500))
    print("Multilayer marks render simple, cartographic template and picture layers before and after zoom")


def verify_decorations(project, root):
    layout, (bar,) = read_bars(project, root / "decorations.qgs")
    symbol = bar.lineSymbol()
    assert symbol.symbolLayerCount() == 3
    for index in range(2):
        assert isinstance(symbol.symbolLayer(index), QgsGeometryGeneratorSymbolLayer)
    major = symbol.symbolLayer(0).subSymbol()
    minor = symbol.symbolLayer(1).subSymbol()
    assert major.symbolLayerCount() == minor.symbolLayerCount() == 2
    assert major.symbolLayer(0).penStyle() == minor.symbolLayer(1).penStyle() == Qt.PenStyle.SolidLine
    major_marker = marker_line(major, 1)
    minor_marker = marker_line(minor, 0)
    first, central, last = (
        Qgis.MarkerLinePlacement.FirstVertex,
        Qgis.MarkerLinePlacement.CentralPoint,
        Qgis.MarkerLinePlacement.LastVertex,
    )
    assert major_marker.placements() == first | central | last
    assert minor_marker.placements() == central
    assert major_marker.rotateSymbols() and not minor_marker.rotateSymbols()

    major_image = major_marker.subSymbol().symbolLayer(0)
    minor_image = minor_marker.subSymbol().symbolLayer(0)
    assert_raster_marker(major_image, root, "picture_0.png")
    assert_raster_marker(minor_image, root, "picture_1.png")
    # 原生刻度槽与两个生成层必须共用相同侧车，避免重复图片或断链。
    native_major = marker_line(bar.divisionLineSymbol(), 1).subSymbol().symbolLayer(0)
    native_minor = marker_line(bar.subdivisionLineSymbol(), 0).subSymbol().symbolLayer(0)
    assert native_major.path() == major_image.path()
    assert native_minor.path() == minor_image.path()
    assert_raster_marker(native_major, root, "picture_0.png")
    assert_raster_marker(native_minor, root, "picture_1.png")

    majors = [0, 1, 2, 3]
    # 该源样式的细分只落在首段；QGIS 原生阶梯和生成层都应保留这两个位置。
    minors = [1/3, 2/3]
    for step in (20, 10):
        image = QgsLayoutExporter(layout).renderPageToImage(0, dpi=DPI)
        red, _, blue = color_columns(image, bar)
        rows = Counter(y for ys in blue.values() for y in ys)
        base = max(y for y, count in rows.items() if count > 150)
        start = min(blue)
        # 距底部 4 mm 的行只穿过大图片的中部标记，避开主线和小图片。
        deep_row = base + round(4 * PX_PER_MM)
        assert_positions({x: ys for x, ys in red.items() if deep_row in ys}, start, majors, step)
        # 小图片右半为黑色，在顶部条带检查两个细分位置，不受红色大图片影响。
        black = black_columns(image, bar)
        top_blue = min(y for ys in blue.values() for y in ys)
        minor_band_end = top_blue + round(4 * PX_PER_MM)
        minor_band = {
            x: [y for y in ys if top_blue <= y <= minor_band_end]
            for x, ys in black.items()
        }
        actual = [(x - start) / PX_PER_MM for x in centers(
            x for x, ys in minor_band.items() if ys)]
        expected = [value * step for value in minors]
        assert len(actual) == len(expected), (step, actual, expected)
        assert all(abs(a - b) < 2.0 for a, b in zip(actual, expected)), (step, actual, expected)
        assert bar.linkedMap() is not None
        bar.linkedMap().zoomToExtent(QgsRectangle(0, 0, 10000, 7500))
    print("Decorated marks retain nested pictures, native sidecars and positions before and after zoom")


app = QgsApplication([], False)
app.initQgis()
project = QgsProject.instance()
root = Path(sys.argv[1])
if len(sys.argv) > 2 and sys.argv[2] == "decorations":
    verify_decorations(project, root)
else:
    assert len(sys.argv) == 2, sys.argv
    verify_pictures(project, root)
    verify_lines(project, root)
    verify_multilayer_ticks(project, root)
print(f"QGIS {Qgis.QGIS_VERSION}")
sys.stdout.flush()
app.exitQgis()
os._exit(0)
