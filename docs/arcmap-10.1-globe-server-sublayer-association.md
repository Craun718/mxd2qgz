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
| CartoXProvider.dll | `1c4a6d3681e7527ca21e1b9afeb3b5a83922ad12f6c8a0e5c19dec33dd6f3cf5` |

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
  实实现位于 `CartoXProvider.dll` 10.1.0.3035（ImageBase `0x6ce00000`）。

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

### MapServerLegendGroups 家族（CartoXProvider.dll）

`CartoXProvider.dll` 10.1.0.3035 包含完整 `MapServerLegend*` 实现族
（主 QI 接受 `IPersistStream` `00000109-…` 与 `IPersist` `0000010C-…`）：

| 类名 | CLSID | GetClassID | Load | Save | 字段序（所有版本门均为有符号 `<= 1`，Save 均写 `short(1)`） |
| --- | --- | --- | --- | --- | --- |
| `MapServerLegendGroups` | `6E28CE07-EA2E-41D4-9161-0622708D62AD` | `0x6ce8f810` | `0x6ce8d700`（`+0x10`） | `0x6ce8d080` | `short` 版本，`int32` 计数（`<=0` 跳过），循环元素槽（`0x6ce8f600`：`LoadObject(IUnknown)` 后 QI `57A9D75C-5EE5-4701-BC4C-57A71B0B4C97`） |
| `MapServerLegendGroup` | `2C4C91E5-FA4E-4D04-8E30-E5BE24749700` | `0x6ce474d0` | `0x6ce47510`（`+0x1c`） | `0x6ce475c0` | `short` 版本，`String`（heading），普通槽 IID `1707D0E5-60C5-494C-A283-9B7DE5D9E6EC`（`MapServerLegendClasses`） |
| `MapServerLegendClasses` | `C331EF53-0B91-4249-98DE-7927AB200BC2` | `0x6ce8f250` | `0x6ce8d700`（共用） | `0x6ce8d080`（共用） | `short` 版本，`int32` 计数（`<=0` 跳过），循环元素槽（`0x6ce8f0b0`：`LoadObject(IUnknown)` 后 QI `0AB95E54-7EBF-4DE8-81EB-F383F21CC9B0`） |
| `MapServerLegendClass` | `3651FC5F-0EC0-4380-9291-8A0E5CE3EAA6` | `0x6ce46620` | `0x6ce46660`（`+0x18`） | `0x6ce46780` | `short` 版本，`String`（label），`String`（description），普通槽 IID `BE47D208-D27A-4048-A118-C9167662DB74`（`MapServerLegendPatch`），普通槽 IID `20CD40B0-8F3D-11D0-8590-0800091A2A72`（`ISymbol`） |
| `MapServerLegendPatch` | `5CDB8B58-B82B-4364-975A-6767F99859E1` | `0x6ce4a530` | `0x6ce4a570`（`+0x14`） | `0x6ce4a640` | `short` 版本，`double×3`，普通槽 IID `BEB4EDB6-E3B4-11D2-B868-00600802E603`（`ILinePatch`），普通槽 IID `BEB4EDB7-E3B4-11D2-B868-00600802E603`（`IAreaPatch`） |

`MapServerLegendGroups`、`MapServerLegendGroup`、`MapServerLegendClasses`、
`MapServerLegendClass`、`MapServerLegendPatch` 的 Save 版本常量分别位于
内联 `1`、`0x6ced7ff0`、`1`、`0x6ced7ff4`、`0x6ced7fe8`（均为 `short(1)`）。

Rust 读取器已在 `src/layers/graphics_3d.rs` 接入两类 3D 容器关联槽的
`GlobeServerSubLayer` -> `GlobeLegendInfo` -> `LegendGroups`（`LegendGroup`）
及 `MapServerLegendGroups`（`MapServerLegendGroup` -> `MapServerLegendClasses`
-> `MapServerLegendClass` -> `MapServerLegendPatch` / `LinePatch` / `AreaPatch` /
`ISymbol`）首次出现对象体链路；任何版本越界、未支持子类、子停止或截断均回滚游标
与引用表。

## GlobeServerGroupLayer 与 GlobeLayerInfo（10.1.0.3035）

同一 `GlobeServerLayer.dll`（ImageBase `0x73010000`）的 `GlobeServerGroupLayer`
（RTTI `0x7302d0c0`）在构造器 `0x730110c9` 聚合 `CLSID_GroupLayer`
（`EDAD6647-1810-11D1-86AE-0000F8751720`），其主 QI `0x730111f0` 对 `IID_IUnknown`
（`0x730262cc`）及未知接口通过 `0x73022240` 委派至聚合内层，从而提供 `ILayer`。
`this+0x18` 的 `IPersistStream` 虚表（`0x7302651c`）：

- `GetClassID`（`0x73011600`）：复制 `0x730265b4` 的
  `94C51115-42F6-4C50-BD88-B24D5531BB42`；
- `Load`（`0x73011650`）：无符号 `u16` 版本门（`0x730116ae–0x730116b5`：
  `dec eax; test ax, ax; ja E_FAIL`，仅接受 `1`）、内层聚合 `GroupLayer`
  `IPersistStream::Load`、普通 `LoadObject` 槽 `IAGSServerObjectName`
  （`436BD37C-FE61-4A2E-9D74-1AE6FC8D654D`）、普通 `LoadObject` 槽
  `IGlobeLayerInfo`（`6A04B829-32CA-4BC0-BF6D-DD655FD80306`）、两个 `i16`
  （`+0x1a`、`+0x18`）；
- `Save`（`0x730117a0`）：版本表 `0x730263d4` 为 `(-1, -1, 1, 1, 1)`，同序写出。

同一 `GlobeServer.dll`（ImageBase `0x72fa0000`）的 `GlobeLayerInfo`
（`this+0x18` `IPersistStream` 虚表 `0x72fd0848`）：

- `GetClassID`（`0x72fa1010`）：复制 `0x72fd09b4` 的
  `FFF647EA-61F9-460B-B65A-293AF8C35D21`；
- `Load`（`0x72fa1f00`）：有符号 `i16` 版本门（`0x72fa1f2f–0x72fa1f34`：`<= 8`，
  超出返回 `E_FAIL`）、`i32`（`+0x18`）、3 个 `String`（`+0x1c/+0x20/+0x24`）、
  `i16`（`+0x28`）、`IEnvelope` 槽（`+0x2c`）、`IFields` 槽（`+0x30`）、
  `String`（`+0x34`）、102 字节固定标量区（含重复读写的 `+0x78` double）、
  `String`（`+0xa8`）、24 字节固定标量区、`String`（`+0xc8`）；
  - `version > 1`：`i16×2`、`u32`；
  - `version > 2`：`i16`；
  - `version > 3`：`i16` 标志，非零时接普通 `IGlobeGraphicsLayer` 槽
    （`5AE75603-DD33-4D19-8116-4E6169B2EB9F`）；
  - `version > 4`：`String`；
  - `version > 5`：`u32×4`；
  - `version > 6`：`f64`、`u32`；
  - `version > 7`：`u32`；
- `Save`（`0x72fa2520`）：版本表 `0x72fd057c` 为 `(-1, -1, 5, 8, 8)`，同序写出
  （含两次写出 `edi+0x78` double：`0x72fa27b7` 与 `0x72fa28ad`）。

Rust 实现位于 `src/layers/globe_layer_properties.rs`（并从该文件迁入同属
`GlobeLayers.dll` 的 `GlobeLayer10_1` 以控制 `graphics_3d.rs` 行数），
在 `src/layers/graphics_3d.rs` 接入两类 3D 容器的首次出现对象体与登记类回引校验。

## GlobeServerLayer（10.1.0.3035）

同一 `GlobeServerLayer.dll`（ImageBase `0x73010000`，SHA-256
`1db569657621da08d5eb31c5c1f08de5eda6ce0f81d56620a423e9daa241a15f`）的
`GlobeServerLayer`（RTTI `0x7302d29c`）：

- 主虚表 `0x73026e70`，`QueryInterface`（`0x73015350`）：
  - `0x730272a8` 为 `ILayer`（`34C20002-4D3C-11D0-92D8-00805F7C28B0`），返回 `this+0x10`；
  - `0x730262fc`（`IPersistStream`）与 `0x730262ec`（`IPersist`）跳至 `0x73015893`，返回 `this+0x28`（虚表 `0x73026fb0`）。
- `GetClassID`（`0x73016cc0`）：复制 `0x730273f8` 的
  `9E981B62-B007-41C1-B187-782618361655`。
- `Load`（`0x73017020`）：
  - 有符号 `i16` 版本门（`0x7301707f–0x73017084`：`cmp word ptr [ebp+0xc], 6; jg E_FAIL`，接受 `<= 6`）；
  - `String`（`+0x70`）、`String`（`+0x58`）、`i32`（`+0x54`）；
  - 普通 `LoadObject` 槽 `IAGSServerObjectName`（`0x73026564`，`436BD37C-FE61-4A2E-9D74-1AE6FC8D654D`）；
  - 38 字节固定标量区：`+0x74/+0x78/+0x7a`（`u16×3`）、`+0x80/+0x88/+0x98`（`f64×3`）、`+0xa8/+0xac/+0xaa/+0xae`（`u16×4`，注意 `+0xac` 在 `+0xaa` 前）；
  - `String`（`+0xb0`）、`f64×2`（`+0xb8/+0xc0`）；
  - 扩展集合（`0x73017261` -> `0x73019410`，`i32` 计数 + `u64` 长度 + 16 字节 CLSID + 体）；
  - `version > 1`：`String`（`+0xf8`）；
  - `version > 2`：`i16`（`+0xdc`）、`i32` 计数（`<= 0` 跳过），循环读取子 `ILayer`（`0x730272a8`）：
    - `version <= 3`：普通 `LoadObject`（`0x730260e0`）；
    - `version > 3`（v4..=6）：`ExtraSafeReadObject`（`0x73026080`，8 字节 `[A][B]` 前缀）；
  - `version >= 5`：普通 `LoadObject` 槽 `IEnvelope`（`0x73027268`，`1B077914-38C5-11D0-92D2-00805F7C28B0`）；
  - `version >= 6`：普通 `LoadObject` 槽 `IGlobeLayerInfo`（`0x73026584`，`6A04B829-32CA-4BC0-BF6D-DD655FD80306`）与普通 `LoadObject` 槽 `IGlobeLegendInfo`（`0x730273c8`，`3EBD0D70-7821-4770-8EEF-DBEDA194AB88`）。
- `Save`（`0x73016d20`）：版本表 `0x730263c8` 为 `(-1, -1, 6, 6, 6)`，同序写出（v4..=6 子图层循环经 `0x73026070` 写出）。

Rust 实现位于 `src/layers/globe_layer_properties.rs`（复用 `read_ags_server_object_name_body`、`read_layer_extensions_preserving_unknown_10_1`、`read_height_layer`、`read_envelope_10_1`、`read_globe_layer_info_10_1` 与 `read_globe_legend_info`），在 `src/layers/graphics_3d.rs` 接入两类 3D 容器的首次出现对象体与登记类回引校验。
### RESTImageServiceLayer（MapServerLayer.dll 10.1.0.3035）

`MapServerLayer.dll` 10.1.0.3035（PE32 x86，SHA-256
`59957732405d0ada878e85d002cc465f271b1b25fe56fdcef97faced0f8a6d03`）中的
`RESTImageServiceLayer`：

- `GetClassID`（`0x79e7ec00`）：从 `0x79ebde64` 复制
  `7BE192EF-8889-43B5-BFAC-499523C9C41D`；
- `IPersistStream` 虚表 `0x79ec4dc4`（`Load 0x79e7eea0`、`Save 0x79e7ec60`，
  `QI` thunk `0x79e7f410` 减 `0x38` 后经 `0x79e24670` 委派至外层对象）；
- `Load` 字段序：有符号 `i16` 版本门（`0x79e7eed3–0x79e7eed8`，`<= 2`，
  超出返回 `E_FAIL`）、`String`（`+0x08`）、`String`（`+0xec`）、`i16`（`+0x0c`）、
  `8B×2`（`+0x18/+0x20`）、`i16×4`（`+0x44..+0x4a`）、`8B×2`（`+0x50/+0x58`）、
  `i32`（`+0xf8`）、`i16`（`+0xb8`）、普通 `IEnvelope` 槽
  （`0x79ebc320` = `1B077914-38C5-11D0-92D2-00805F7C28B0`）、普通
  `ISpatialReference` 槽（`0x79ec0b78` = `4434D680-F4DA-11D1-BCA6-0000F875BCCE`）、
  `String`（`+0xf0`）；有符号 `version >= 2` 时接普通 `IPropertySet` 槽
  （`0x79ec0b18` = `F0BA6ABC-8E9F-11D0-B4AB-0000F8037368`，传给 `[ebx-0x20]+0x10`）；
- `Save` 差异：版本表 `0x79ebbca4` 为 `[-1, -1, -1, -1, -1, 1]`，但 `0x79e7ee3e`
  无条件写出 `IPropertySet` 槽；读取器严格以 `Load` 分支为准。

Rust 实现位于 `src/layers/cache_tile_reader/rest_image_service.rs`，并在
`src/layers/graphics_3d.rs` 接入两类 3D 容器的首次出现对象体与登记类回引校验。

### MapServerBasicSublayer 族（MapServerLayer.dll 10.1.0.3035）

同一 `MapServerLayer.dll`（ImageBase `0x79e20000`，SHA-256
`59957732405d0ada878e85d002cc465f271b1b25fe56fdcef97faced0f8a6d03`）中四类子图层
共用 `IPersistStream::Load 0x79e6bf10` 与 `Save 0x79e6c4a0`（另有基类虚表
`0x79ec32a0`，`GetClassID 0x79eaccbc`）：

| 类名 | CLSID | 虚表 | `GetClassID` |
| --- | --- | --- | --- |
| `MapServerBasicSublayer` | `2FEA41B6-D3EF-41AC-B037-622DF3C1388D` | `0x79ebf130` | `0x79e39bb0`（`0x79ebdd54`） |
| `MapServerFindSublayer` | `F252D55C-D9F0-4DD7-A760-7470C66BD484` | `0x79ebf638` | `0x79e3a560`（`0x79ebdd74`） |
| `MapServerIdentifySublayer` | `4289879C-9CE3-43A4-9F13-5CE7FBA5CEB7` | `0x79ebfb1c` | `0x79e3b110`（`0x79ebdd64`） |
| `MapServerQuerySublayer` | `FC69B23B-9959-4DC8-AE26-3BA6F6386498` | `0x79ec1150` | `0x79e4f290`（`0x79ebdd84`） |

`Load 0x79e6bf10` 字段序（版本门 `0x79e6bf5c–0x79e6bf61` 为有符号 `i16 <= 11`，
超出返回 `E_FAIL`；`Save` 版本表 `0x79ebbce0` 为 `(-1, 4, 8, 8, 11)`）：

- `i16` 版本、`i32`（`+0x60`）、`String`（`+0x64`）、`i16`（`+0x68`）、
  `8B×2`（`+0x70/+0x78`）、`i16×4`（`+0x80..+0x86`）；
- `i32` 子图层计数（`<= 0` 跳过），循环普通 `LoadObject` 请求 `ILayer`
  （`0x79ebe8c8` = `34C20002-4D3C-11D0-92D8-00805F7C28B0`）；
- `i32` 图例组计数（`<= 0` 跳过），循环普通 `LoadObject` 请求 `ILegendGroup`
  （`0x79ec366c` = `167C5E9F-AF20-11D1-8817-080009EC732A`）；
- 普通 `LoadObject` 请求 `ILegendItem`
  （`0x79ec367c` = `52AA5BC0-CB21-11D0-87F9-080009EC732A`）；
- 两个普通 `LoadObject` 请求 `IEnvelope`
  （`0x79ebc320` = `1B077914-38C5-11D0-92D2-00805F7C28B0`）；
- `i16`（`+0xb4`）；
- `version >= 2`：`String`（`+0xec`）；且仅 `version == 2` 时
  （`0x79e6c264–0x79e6c282`）再读取一个 `i16` 并丢弃；
- `version >= 3`：`8B×2`（`+0xf8/+0x100`）；
- `version >= 4`：`String×2`（`+0xf0/+0xf4`）；
- `version >= 5`：`String`（`+0x110`）；
- `version >= 6`：私有帮助器 `0x79e71970`（`i32` 计数，`<= 0` 跳过，循环读 `i32`
  写入 `ILongArray`）；
- `version >= 7`：`i16`（`+0x114`）；
- `version >= 8`：IAT `0x79ebb450` =
  `LayerLib.dll!?LoadExtensions@ExtensionHelper@@YAJPAV?$BaseArray@PAUIUnknown@@@@PAUIStream@@@Z`；
- `version >= 9`：`i16×2`（`+0x134/+0x136`）；
- `version >= 10`：`i16`（`+0xe8`）；
- `version >= 11`：`8B`（`+0x138`）、`i32`（`+0x140`）。

Rust 实现位于 `src/layers/cache_tile_reader/map_server_sublayer.rs`，并在
`src/layers/graphics_3d.rs` 接入两类 3D 容器的首次出现对象体与登记类回引校验；
嵌套子图层支持递归（带最大深度保护）与已有 `ILayer` 读取器，`ILegendGroup` 与
`ILegendItem` 分别复用 `LegendGroup` 及四类 `LegendItem` 读取器；未支持类或未闭合
子槽均报错并回滚游标与引用表。

### 其余仍未支持的 3D 容器关联 ILayer 候选

10.1 Desktop DLL 扫描中，除已接入类与已证实无独立持久化入口/不可独立激活类
（`DummyLayer`、`DummyGraduatedMarkerLayer`、`GraphicsSubLayer`、
`FDOGraphicsSublayer`）外，仍待核对并接入的 `ILayer` + `IPersistStream` 模块包括：
`GlobeLayers.dll` 的 `GeoVideoLayer`、
`ParameterLayer.dll` 的 `FeatureParameterLayer`、`KmlLayer.dll` 系列、
`MapServerLayer.dll`（`MapServerLayer`/`MapServerRESTLayer`/`WMTSLayer` 等）、
`LasDatasetLayer.dll`、`CadastralFabricLayer.dll`、`IMSLayer.dll`、
`SFLLayer.dll`、`TrackingLayer.dll`（及 `GALayer.dll`）。

## 验证范围

- `tests/layers/graphics_3d_unit.rs` 覆盖 Scene、Globe 宿主中已登记类
  与头部类不一致的同键回引、只登记键的回引、非 ILayer 登记类、无体新键报错
  回滚及父容器截断。
- `tests/layers/globe_server_sublayer_unit.rs` 覆盖 `LegendGroups` 与
  `MapServerLegendGroups` 完整首次出现链路、`GlobeServerGroupLayer` +
  `GlobeLayerInfo`（含聚合 `GroupLayer`、`AGSServerObjectName`、嵌套
  `GlobeGraphicsLayer`）、有符号/无符号版本边界、负计数跳过循环、空槽与嵌套
  回引（含头部类伪装由登记类覆盖）、逐字节截断回滚及未支持子类/符号回滚。
- 真实宿主、运行期接口查询以及 ArcMap、ArcScene、ArcGlobe 和 QGIS
  界面验收待验证。
