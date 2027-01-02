# ArcMap 10.1 三维容器的 GlobeServerSubLayer 关联回引

使用 Desktop 10.1 安装介质的提取文件。已有批量反编译未包含以下两
个模块，本轮用 `winedump dump -j resource` 核对版本及原始模块名，
用 PE 节表、RTTI 及 `objdump -d -Mintel` 对位静态地址。两个模块
均为 PE32 x86，文件和产品版本均为 `10.1.0.3035`。

| 模块 | SHA-256 |
| --- | --- |
| GlobeServerLayer.dll | `1db569657621da08d5eb31c5c1f08de5eda6ce0f81d56620a423e9daa241a15f` |
| GlobeServer.dll | `2990dad4d97a982cb1235d4cbd55d9b2a11dd6eba8206f177934104c715627f0` |
| Layer.dll | `fe52bd9988b66f9d6f906b014e5684f28fc20e9b97b53c90909fa3d44e9efed8` |

## ILayer 回引分派

GlobeServerLayer.dll 的 `GlobeServerSubLayer` RTTI TypeDescriptor
位于 `0x7302d868`。主虚表 `0x730279c4` 指向 QueryInterface
`0x73020e40`。入口在 `0x73020e47` 读取位于 `0x730272a8`
的 IID `34C20002-4D3C-11D0-92D8-00805F7C28B0`，命中时
在 `0x73020e65` 返回对象的 `+0x10` 接口视图。GetClassID
`0x730212a0` 复制 `0x73027860` 的
`7D3F2C22-2765-4365-AD68-41B7B1E60E2C`，与安装介质
`esri.clsid.xml` 中的 GlobeServerSubLayer 一致。

Scene 和 Globe 两处关联槽以 ILayer 请求普通 LoadObject。按
[SystemCore 对象流取证](arcmap-10.1-object-body.md#持久化分支的两个接口查询)，
同键命中后对登记实例查询接口，随后直接继续读取父对象。两类容器
均接入 GlobeServerSubLayer 的回引分派。只登记键的上下文沿用
已确认 ILayer 类的头部后备规则。

## 首次出现对象体

QueryInterface 在 `0x73020f0f–0x73020f2d` 接受 IPersistStream
和 IPersist，返回 `+0x20` 的虚表 `0x73027aa8`。Load
`0x73021390` 依次读取版本 short、String、short 和一个普通
IGlobeLegendInfo 槽。版本比较 `0x730213be–0x730213c3`
为有符号的 `<= 1`（超出返回 `E_FAIL`）。String 读取调用在
`0x730213d8`，子槽 LoadObject 在 `0x73021405`。该调用使用
`0x730273c8` 的 IID `3EBD0D70-7821-4770-8EEF-DBEDA194AB88`，
与 10.1 `esriGlobeCore.olb` 的 IGlobeLegendInfo 对应。Save
`0x730212f0` 写同序字段，版本表 `0x730263bc` 为
`(-1, -1, 1, 1, 1)`。

GlobeServer.dll 的 GlobeLegendInfo QueryInterface `0x72fa6a30`
也使用该 IID，GetClassID `0x72fa62c0` 从 `0x72fd0c88`
复制 `5E09EE98-0FE2-4B66-9F92-A00FE376DABE`。其 Load
`0x72fa6580` 依次读取：
- 有符号 short 版本（`0x72fa65af–0x72fa65b4`，`<= 1`，超出返回 `E_FAIL`）；
- 四字节整数（`0x72fa65eb`）；
- String（`0x72fa65ff`）；
- IID `5115C4F3-E87B-45F3-9E11-0CDE2AEF2BEF`（`0x72fd0c68`）
  的普通对象槽（`0x72fa662c`）。

Save `0x72fa6650` 写同序字段，版本表 `0x72fd0570` 为
`(-1, -1, 1, 1, 1)`。

### ILegendGroups 与 LegendGroups

10.1 `esriCarto.olb` 中 `5115C4F3-E87B-45F3-9E11-0CDE2AEF2BEF`
对应 `ILegendGroups`（`esriGlobeCore.olb` 亦以导入类型引用该 IID）。
`esri.clsid.xml` 登记了两个候选类：
- `LegendGroups`（`93942EB3-2CD2-4BFE-9937-380EC7D06E1F`），位于
  `Layer.dll` 10.1.0.3035（且 `GlobeServer.dll` 也引用该 CLSID）；
- `MapServerLegendGroups`（`6E28CE07-EA2E-41D4-9161-0622708D62AD`），
  本轮在 `MapServer.dll` 中未检出 RTTI，暂不接入，遇到时按未支持类报错并回滚。

`Layer.dll` 中 `LegendGroups` 的 RTTI TypeDescriptor 位于
`0x78679f98`，`IPersistStream` 虚表位于 `0x7866e4f0`（对象 `+0x10`）。
GetClassID `0x7865ecc0` 复制 `0x7866f0c0` 的
`93942EB3-2CD2-4BFE-9937-380EC7D06E1F`。Load `0x7865e430` 依次读取：
- 有符号 short 版本（`0x7865e467–0x7865e46c`，`<= 1`，超出返回 `E_FAIL`）；
- 有符号四字节计数（`0x7865e486`，`<= 0` 时跳过循环）；
- 循环 `count` 次调用 `0x7865ea80`：以 `IID_IUnknown`
  （`0x7866d48c`）执行普通 `LoadObject`（`ds:0x7866d0fc`），再以
  `167C5E9F-AF20-11D1-8817-080009EC732A`（`0x7866f360`，`ILegendGroup`）
  做 `QueryInterface`。

Save `0x7865ed20` 依次写出 `short(1)`、`int32(count)` 及各元素的普通
`SaveObject`。

Rust 读取器已在 `src/layers/graphics_3d.rs` 接入两类 3D 容器关联槽的
`GlobeServerSubLayer` -> `GlobeLegendInfo` -> `LegendGroups` ->
`LegendGroup` 首次出现对象体链路；任何版本越界、未支持子类、
`LegendGroup` 子停止或截断均回滚游标与引用表。

## 验证范围

- `tests/layers/graphics_3d_unit.rs` 覆盖 Scene、Globe 宿主中已登记类
  与头部类不一致的同键回引、只登记键的回引、非 ILayer 登记类、无体新键报错
  回滚及父容器截断。
- `tests/layers/globe_server_sublayer_unit.rs` 覆盖首次出现完整链路
  （含 `LegendGroup`）、有符号版本边界（`-1/0/1` 通过、`2` 拒绝并回滚）、
  负计数跳过循环、空槽与嵌套回引、逐字节截断回滚及未支持子类回滚。
- 真实宿主、运行期接口查询、`MapServerLegendGroups` 实现以及 ArcMap、
  ArcScene、ArcGlobe 和 QGIS 界面验收待验证。
