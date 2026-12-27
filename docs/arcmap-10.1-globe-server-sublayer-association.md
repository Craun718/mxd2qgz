# ArcMap 10.1 三维容器的 GlobeServerSubLayer 关联回引

使用 Desktop 10.1 安装介质的提取文件。已有批量反编译未包含以下两
个模块，本轮用 `winedump dump -j resource` 核对版本及原始模块名，
用 PE 节表、RTTI 及 `objdump -d -Mintel` 对位静态地址。两个模块
均为 PE32 x86，文件和产品版本均为 `10.1.0.3035`。

| 模块 | SHA-256 |
| --- | --- |
| GlobeServerLayer.dll | `1db569657621da08d5eb31c5c1f08de5eda6ce0f81d56620a423e9daa241a15f` |
| GlobeServer.dll | `2990dad4d97a982cb1235d4cbd55d9b2a11dd6eba8206f177934104c715627f0` |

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

## 新对象体的取证边界

QueryInterface 在 `0x73020f0f–0x73020f2d` 接受 IPersistStream
和 IPersist，返回 `+0x20` 的虚表 `0x73027aa8`。Load
`0x73021390` 依次读取版本 short、String、short 和一个普通
IGlobeLegendInfo 槽。版本比较 `0x730213be–0x730213c3`
为有符号的 `<= 1`。String 读取调用在 `0x730213d8`，子槽
LoadObject 在 `0x73021405`。该调用使用 `0x730273c8` 的
IID `3EBD0D70-7821-4770-8EEF-DBEDA194AB88`，与 10.1
`esriGlobeCore.olb` 的 IGlobeLegendInfo 对应。Save
`0x730212f0` 写同序字段，版本表 `0x730263bc` 含三个 `1`
及两个 `-1` 条目。

GlobeServer.dll 的 GlobeLegendInfo QueryInterface `0x72fa6a30`
也使用该 IID，GetClassID `0x72fa62c0` 从 `0x72fd0c88`
复制 `5E09EE98-0FE2-4B66-9F92-A00FE376DABE`。其 Load
`0x72fa6580` 读取 short、四字节整数、String，最后在
`0x72fa662c` 读取 IID `5115C4F3-E87B-45F3-9E11-0CDE2AEF2BEF`
的普通对象槽。该末槽的持久化实现类及边界待确认。首次出现的
GlobeServerSubLayer 键仍按未支持的新对象报错并回滚。

## 验证范围

构造用例覆盖 Scene、Globe 宿主中已登记类与头部类不一致的同键回引、
只登记键的回引、非 ILayer 登记类、首次出现的键和父容器截断。检查
后继字节位置和引用表回滚。真实宿主、运行期接口查询以及 ArcMap、
ArcScene、ArcGlobe 和 QGIS 界面验收待验证。
