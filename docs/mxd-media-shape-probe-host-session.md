# 介质点线元素探针的引用表

原探针从候选元素头直接进入对象体，并用 `RefTable10_1::register` 预填所有较早的键。该方法只记录键，缺少首次登记时的对象类。Utilities 的折线在 `/PageLayout:0x21d2` 回引键 167，触发 `ISpatialReference` 槽对登记类的严格校验，原探针因此失败。

| 介质 | 对象首次定义 | 线元素 | 折线的空间参考回引 |
| --- | --- | --- | --- |
| 10.1 介质 Utilities.mxd，`/Version` 为 10.0/18 候选 | `/PageLayout:0x120`，键 167 | `0x20cf..0x21ec`，键 254 | `0x21d2`，键 167 |
| 10.8 介质 CentralUSA.mxd，与 10.1 介质的同名文件逐流核对一致，`/Version` 为 10.1/19 候选 | `/PageLayout:0x96e`，键 743 | `0xa0c..0xb29`，键 744 | `0xb0f`，键 743 |

Utilities 的定义头后紧跟 UnknownCoordinateSystem v3 对象体，可见 UTF-16LE 字符串 `Unknown`。CentralUSA 的定义在首个 TextElement 的 Point 内，顺序读取证据见 [第三轮 PageLayout 记录](mxd-round3-line-element-20261117.md)。两处定义与各自的回引使用同一 CLSID `{B286C06B-0879-11D2-AACA-00C04FA33C20}`。该类的 10.1 原生身份依据是 Geometry.dll 10.1.0.3035 的 esriGeometry 类型库 coclass #130 和注册项 CLSID 数据 `0x71a130c8`，类体 Load 位于 `0x719ecd80`，见 [空间参考类记录](arcmap-10.1-pcs-geometry-slots.md)。跨流会话依据见 [ObjectStream 记录](arcmap-10.1-object-body.md)。

两处线元素现经 `parse_mxd_streams_10_1` 顺序读取真实 `/Maps` 和 `/PageLayout`，由前序对象登记类和键。探针核对 ExtraSafe 声明边界、线符号、折线回引的登记类与键，以及对象尾段。Utilities 原始 MXD 的 SHA-256 为 `9c439b8d6624325b6b1a2e1199a7396772b6e5249c61f1076025e35323bd0eb6`。两套介质的 CentralUSA 原始 MXD 的 SHA-256 均为 `b3b594837ab29c9435c2214793d1dcc65d2985a73d26b6619d83704f99005bac`，导出的 `/Maps` 和 `/PageLayout` 也分别逐字节相同。

点元素仍是从实际对象头开始的局部探针。10.1 介质 Africa 和 10.8 介质 Asia 的这两个候选均可在起始空引用表中完整读取。Asia 的 `/Version` 为 10.1/19 候选，保留其 10.8 介质来源标记，作为补充样本。

`cargo test --test display element_body::part02::media_shape_candidates_reach_geometry_and_tail -- --ignored --exact` 通过。当前证据来自实档字节、已有 10.1 静态研究和 Rust 读取器。尚未在 ArcMap 或 QGIS 中人工打开并检查工程。
