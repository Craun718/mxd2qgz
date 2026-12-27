# 10.1 中间模型静态核对

本文把中间模型（`src/model.rs`）的字段与 10.1 原生实现逐项对位，核对
解析器到模型的搬运是否符合原生语义。证据全部来自静态反编译与流内字节
对照，未在 ArcMap 10.1 中运行验证，也不代替 QGIS 目视验收。

适用版本：10.1.0.3035。Map.dll `6BF03936…`、FeatureLayer.dll
`6BF03936…`、AfCore.dll `017F52BF…`、GdbCore.dll `FA783766…`。

## 一、图层树

### 1.1 `DataFrame.children` 的顺序

**模型**：`frame.children: Vec<LayerNode>` 按图层列表的流内顺序构造，
组图层保留 `children` 层级；模型注释明确「不假定渲染顺序」。

**原生证据**：

- Map::Load 的图层列表读取 `Map.dll 0x794035f0`：循环读取 2 字节条目标志
  （1 = `LoadObject`，2/3 = `ExtraSafeReadObject`），每条调用
  `0x79410040(this, layer)`。
- `0x79410040` 先枚举该图层的子图层（`ILayer*[]`：`+0x10` 槽取计数、
  `+0x0c` 槽按下标 `0..count-1` 取指针），对每个子图层递归调用自身；
  随后经 `0x7940fe80` 取 `ILayer`，再由 `0x79410140` 加入 `this+0x454`
  的图层集合。
- Map::Save 的图层列表写出 `0x794033a0`：按 `+0x154` 图层数组顺序逐条
  写出，循环内记录活动图层序号（`0x79419150` 判定）。

**结论**：原生内部图层集合是「流内顺序的深度优先展平」（子图层先于
组图层本身加入集合），流内条目序号不是 `IMap::get_Layer(i)` 的索引。
模型用树形 `children` 保留层级，没有把流内顺序冒充渲染顺序，注释与
原生一致。**一致（静态）**。

### 1.2 `GroupLayer.children` 的递归

`0x79410040` 对子图层数组按 `0..count-1` 枚举并递归，与模型
`LayerGroup.children` 的递归构造同构。回引条目复用同一对象节点（解析器
按键表复用），与原生按指针共享同一 `ILayer*` 一致。**一致（静态）**。

### 1.3 `Layer.visible`

FeatureLayer::Load `0x6f6e9940` 在名称与第二名称之后把 2 字节读入
`obj+0x128`；可见性 getter `0x6f6dd420` 返回
`-(short)(*(int *)(this + 0x128) != 0)`，即把该成员归一化为
VARIANT_BOOL。模型按 VARIANT_BOOL 解释（0xFFFF/0x0000 为规范值，其余
位模式原样保留）。**一致（静态）**。

### 1.4 `Layer.name`

Load `0x6f6e9940` 用 `String::Read` 把名称写入 `obj+0x120`；Save
`0x6f6eb1b0` 用 `String::Write` 从同一成员写出，读写对称。样本首
FeatureLayer 的名称「龙安镇人民政府工作底图用界址点」与该位置逐字节
吻合。`ILayer::get_Name` 的具体虚表槽未在 FeatureLayer.dll 的导出中
定位，名称访问器的身份由 Load/Save 对称与样本值推断。**一致但依赖推断**。

## 二、属性

### 2.1 `DataSource.path`

工作空间路径来自 `WorkspaceName` 体中的路径字符串（GdbCore.dll
`0x709b7c90` Load / `0x709b7d50` Save 逐字段对称；见
[数据集名称取证](arcmap-10.1-dataset-name.md)）。模型保留原文、不规范化。
**一致（静态）**。

### 2.2 `DataSource.connection`

要素类名来自 `FeatureClassName` 体中的名称字符串（同上文档）。模型把
它作为工作空间内的数据集名，不解释为路径。**一致（静态）**。

### 2.3 `CoordinateSystem.definition`

ProjectedCoordinateSystem 体（读 `0x719d3230`、写 `0x719d3690`）的 WKT
由 pe.dll 的 `pe_projcs_to_string` / `pe_coordsys_clone` 等导出按保存版本
生成，流内为「4 字节长度 + ASCII 字节、无终止零」（见
[空间参考取证](arcmap-10.1-spatial-reference.md)）。模型保存原文。
**一致（静态）**。

### 2.4 `Extent`

WKSEnvelope 的 32 字节字段序为 `[XMin, YMin, XMax, YMax]`：AfCore 导出
`?XMin@WKSEnvelope` `0x68abe9d0` 读 `+0x00`、YMin `0x68abea70` 读
`+0x08`、XMax `0x68abea20` 读 `+0x10`、YMax `0x68abeac0` 读 `+0x18`，
`WKSEnvelope::QueryCoords` `0x68abf530` 的四个出参同序；Envelope::Save
按该序连续写出。**一致（静态）**。

## 三、未解决问题

1. `IMap::get_Layer(i)` 的虚表槽与索引语义未直接反编译；「集合为深度优先
   展平」由 Load 的递归加入与 Save 的数组写出推得。
2. `ILayer::get_Name` 的访问器地址未定位，名称成员身份依赖 Load/Save 对称。
3. 全部结论为静态取证；未在 ArcMap 10.1 中打开工程核对，也未在 QGIS
   中目视比对。
