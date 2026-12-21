"""布局图片与矩形项读回核对；这不是在 QGIS 中目视检查。"""

import math
import os
import sys

from qgis.core import (
    QgsApplication,
    QgsLayoutExporter,
    QgsLayoutItemPicture,
    QgsLayoutItemShape,
    QgsProject,
)

app = QgsApplication([], False)
app.initQgis()

project_path = sys.argv[1]
project = QgsProject()
assert project.read(project_path), project.error()
layouts = project.layoutManager().layouts()
assert len(layouts) == 1, [layout.name() for layout in layouts]
layout = layouts[0]
pictures = [item for item in layout.items() if isinstance(item, QgsLayoutItemPicture)]
shapes = [item for item in layout.items() if isinstance(item, QgsLayoutItemShape)]
# 样本布局自带 1 个地图框 + 5 个文本；合成流追加 2 个图片项与 3 个矩形项。
assert len(pictures) == 2, len(pictures)
assert len(shapes) == 3, len(shapes)

for picture in pictures:
    path = picture.picturePath()
    if not os.path.isabs(path):
        path = os.path.join(os.path.dirname(os.path.abspath(project_path)), path)
    assert os.path.isfile(path), path
    assert open(path, "rb").read()[:8] == b"\x89PNG\r\n\x1a\n", path
    assert picture.resizeMode() == QgsLayoutItemPicture.Zoom, picture.resizeMode()
    assert picture.itemRotation() == 0.0
first = [
    picture
    for picture in pictures
    if picture.positionWithUnits().x() == 10.0
]
assert len(first) == 1, [picture.positionWithUnits().x() for picture in pictures]
first = first[0]
assert (first.positionWithUnits().x(), first.positionWithUnits().y()) == (10.0, 160.0), (
    first.positionWithUnits().x(),
    first.positionWithUnits().y(),
)
assert (first.sizeWithUnits().width(), first.sizeWithUnits().height()) == (50.0, 30.0)

blue = [shape for shape in shapes if shape.symbol().color().name() == "#0000ff"]
assert len(blue) == 1, [shape.symbol().color().name() for shape in shapes]
blue = blue[0]
assert blue.shapeType() == QgsLayoutItemShape.Rectangle
assert (blue.positionWithUnits().x(), blue.positionWithUnits().y()) == (20.0, 100.0)
assert (blue.sizeWithUnits().width(), blue.sizeWithUnits().height()) == (100.0, 50.0)
# 空填充槽与非填充符号都写出透明、无轮廓的符号。
for shape in shapes:
    if shape is not blue:
        assert shape.symbol().color().alpha() == 0, shape.symbol().color().alpha()
        assert shape.symbol().symbolLayer(0).strokeStyle().name == "NoPen", shape.symbol().symbolLayer(0).strokeStyle()

exporter = QgsLayoutExporter(layout)
image = exporter.renderPageToImage(0)
assert not image.isNull(), "布局渲染失败"


def count(x0, y0, x1, y1, predicate):
    total = 0
    for y in range(y0, y1):
        for x in range(x0, x1):
            if predicate(image.pixelColor(x, y)):
                total += 1
    return total


dpi = 300 / 25.4
red = lambda c: c.red() > 200 and c.green() < 80 and c.blue() < 80
blue_pixel = lambda c: c.blue() > 200 and c.red() < 80 and c.green() < 80
# 图片项 (10, 160) mm、50×30 mm：Zoom 模式下 1:1 方图缩放为 30×30 并居中。
red_in_picture = count(
    int(20 * dpi), int(162 * dpi), int(50 * dpi), int(188 * dpi), red
)
assert red_in_picture > 500, f"图片项没有渲染出红色像素：{red_in_picture}"
# 矩形项 (20, 100) mm、100×50 mm。
blue_in_shape = count(
    int(25 * dpi), int(105 * dpi), int(115 * dpi), int(145 * dpi), blue_pixel
)
assert blue_in_shape > 5000, f"矩形项没有渲染出蓝色填充：{blue_in_shape}"
# 无填充矩形不遮挡：其区域中心与同一地图区域内、矩形之外的像素一致。
empty_center = image.pixelColor(int(165 * dpi), int(125 * dpi))
outside = image.pixelColor(int(60 * dpi), int(60 * dpi))
assert empty_center == outside, (empty_center.name(), outside.name())
print(
    "layout picture/shape ok:",
    "pictures",
    len(pictures),
    "shapes",
    len(shapes),
    "red pixels",
    red_in_picture,
    "blue pixels",
    blue_in_shape,
)
del image, exporter
sys.stdout.flush()
app.exitQgis()

# exitQgis 后不再执行 Python 对象析构，规避 QGIS 4.4 静态清理阶段的崩溃。
os._exit(0)
