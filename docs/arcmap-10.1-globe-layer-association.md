# ArcMap 10.1 三维容器的 GlobeLayer 关联对象

## 模块与接口

复用 Desktop 安装介质的提取文件，使用 `winedump` 核对 PE32 x86
及版本资源，使用 SHA-256 与[既有三维容器取证](arcmap-10.1-dep-tail.md#三维图形容器的对象体)
核对字节身份。两个模块的 FileVersion、ProductVersion 均为 `10.1.0.3035`，
资源内的模块名称与提取条目一致。

| 模块 | SHA-256 |
| --- | --- |
| Scene.dll | `b41f37424a13b0257ce3c5c3258038a3640876aba48b33e05b332f7af3594006` |
| GlobeLayers.dll | `79346fc1fa0d25c01ac41ae2a7b0ee3014847c38f1661ff7d23cce75fe6fd1b8` |

`objdump` 复核了 Scene.dll 的 `0x7d2a4af4` 与 GlobeLayers.dll 的
`0x72f60131`。两处各自传入的 16 字节常量均解码为 ILayer
`34C20002-4D3C-11D0-92D8-00805F7C28B0`。这些是普通 LoadObject 槽，
沿用 [SystemCore 的键表与对象体规则](arcmap-10.1-object-body.md#持久化分支的两个接口查询)。

GlobeLayers.dll 中 `GlobeLayer` 的 RTTI TypeDescriptor 在 `0x72f85054`。
主 QI `0x72f3c7e0` 在 `0x72f3c819` 比较 ILayer 并返回完整对象
`+0x2c`。它在 `0x72f3c8d3` 比较 IPersistStream 并通过
`0x72f3ca1e` 返回 `+0x44`。该接口的虚表在 `0x72f75e7c`。
GetClassID `0x72f3d210` 从 `0x72f75f28` 复制
`EB2E11DD-269D-4E07-B61A-31C7667F0167`，与介质 `esri.clsid.xml`
中 GlobeLayers.dll 的 GlobeLayer 条目一致。

## 普通对象体边界

按虚表对位 Load `0x72f3d0c0` 与 Save `0x72f3cf60`，再用原始指令
及 IAT 导入签名核对字段宽度和子槽。ILayer 名称访问器 `0x72f3ca60`
调用 `String::MakeBSTR` 的成员与第一条持久化字符串相同。

| Load 版本 | 流内字段顺序 | 原生 Load 证据 |
| --- | --- | --- |
| v1–v3 | 版本 short，名称 String，short，double×2，short×2，LayerLib 扩展列表 | `0x72f3d0e5–0x72f3d18d`，版本门在 `0x72f3d0f5–0x72f3d0fa`；`0x72f74230` 是 `ExtensionHelper::LoadExtensions` 导入 |
| v2–v3 | 追加 String、double×2 | `0x72f3d19a–0x72f3d1d0` |
| v3 | 追加普通 IEnvelope 槽 | `0x72f3d1d9–0x72f3d1f1`；`0x72f750d4` 是 IEnvelope IID `1B077914-38C5-11D0-92D2-00805F7C28B0` |

Save 的扩展列表调用在 `0x72f3d052`，对应 `SaveExtensions`。写侧按文档版本映射，
原始 short 与文档版本索引分开判断。读取器按 Load 的 v1–v3 接受范围分派，
其余对象版本报错。扩展列表复用 LayerLib 已确认的长度边界，未知扩展保留原始体。
关联图层及 v3 包络共用容器的引用表。游标和引用变更在整个容器读完后提交。

## 验证范围

构造测试覆盖 GraphicsLayer3D 与 GlobeGraphicsLayer 各自关联的新 GlobeLayer
v1–v3、不同头部类标识的同键回引、v3 非空包络与父容器对该包络的回引，
并检查后继字段的读出位置。异常用例覆盖非法版本、错误包络类及关联版本字段起
逐字节截断，检查游标和已经存在的对象键均回滚到调用前状态。

第二条字符串及其余标量的业务含义待确认。真实三维工程中的关联宿主、非空原生扩展组合
以及 ArcScene、ArcGlobe、ArcMap 和 QGIS 的人工验收待验证。
