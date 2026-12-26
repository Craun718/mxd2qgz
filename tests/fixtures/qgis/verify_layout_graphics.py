"""验证 QGIS 4.4 API 能读回转换后的布局点标记、折线与多边形项。

用法：python3 verify_layout_graphics.py <project.qgz>
"""

import os
import sys

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

from qgis.core import (
    QgsApplication,
    QgsLayoutItemMarker,
    QgsLayoutItemPolygon,
    QgsLayoutItemPolyline,
    QgsProject,
)


def main(path: str) -> int:
    app = QgsApplication([], False)
    app.initQgis()
    try:
        project = QgsProject.instance()
        if not project.read(path):
            raise RuntimeError(f"QgsProject.read 失败：{path}")
        layouts = project.layoutManager().layouts()
        if not layouts:
            raise RuntimeError("工程中没有布局")
        layout = layouts[0]
        markers = []
        polylines = []
        polygons = []
        for item in layout.items():
            if isinstance(item, QgsLayoutItemMarker):
                markers.append(item)
            elif isinstance(item, QgsLayoutItemPolyline):
                polylines.append(item)
            elif isinstance(item, QgsLayoutItemPolygon):
                polygons.append(item)

        if len(markers) < 1:
            raise RuntimeError(f"预期至少 1 个 QgsLayoutItemMarker，实际 {len(markers)}")
        if len(polylines) < 1:
            raise RuntimeError(f"预期至少 1 个 QgsLayoutItemPolyline，实际 {len(polylines)}")
        if len(polygons) < 1:
            raise RuntimeError(f"预期至少 1 个 QgsLayoutItemPolygon，实际 {len(polygons)}")

        for marker in markers:
            pos = marker.positionWithUnits()
            sym = marker.symbol()
            if sym is None or sym.symbolLayerCount() == 0:
                raise RuntimeError("QgsLayoutItemMarker 缺少符号层")
            print(f"marker pos=({pos.x():.2f},{pos.y():.2f}) layers={sym.symbolLayerCount()} color={sym.color().name()}")

        for line in polylines:
            pos = line.positionWithUnits()
            sym = line.symbol()
            if sym is None or sym.symbolLayerCount() == 0:
                raise RuntimeError("QgsLayoutItemPolyline 缺少符号层")
            nodes = [(p.x(), p.y()) for p in line.nodes()]
            if len(nodes) < 2:
                raise RuntimeError(f"QgsLayoutItemPolyline 节点不足：{nodes}")
            print(f"polyline pos=({pos.x():.2f},{pos.y():.2f}) nodes={nodes} color={sym.color().name()}")

        for poly in polygons:
            pos = poly.positionWithUnits()
            sym = poly.symbol()
            if sym is None or sym.symbolLayerCount() == 0:
                raise RuntimeError("QgsLayoutItemPolygon 缺少符号层")
            nodes = [(p.x(), p.y()) for p in poly.nodes()]
            if len(nodes) < 3:
                raise RuntimeError(f"QgsLayoutItemPolygon 节点不足：{nodes}")
            print(f"polygon pos=({pos.x():.2f},{pos.y():.2f}) nodes={nodes} color={sym.color().name()}")

        return 0
    finally:
        app.exitQgis()


if __name__ == "__main__":
    if len(sys.argv) != 2:
        raise SystemExit("用法: verify_layout_graphics.py <project.qgz>")
    raise SystemExit(main(sys.argv[1]))
