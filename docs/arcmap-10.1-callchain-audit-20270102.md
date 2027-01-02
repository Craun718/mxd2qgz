# ArcMap 10.1 调用链与工厂写入静态审计（2027-01-02）

本文汇总六条静态调用链 TODO 的复核结果。所有地址均为 PE x86 静态映像虚拟地址，基于 `/home/gxrs/文档/source/arcmap10.1/` 的 10.1.0.3035 研究文件与反编译导出，使用 `pefile 2024.8.26` 与 `objdump -d -Mintel` 交叉核对。静态分析不替代目标软件运行验证，未在 ArcMap 10.1 或 QGIS 中人工打开或目视检查。

## 目标文件身份

| 模块 | 大小（字节） | SHA-256（与基线一致） |
| --- | ---: | --- |
| `SystemCore.dll.017F52BF_20D0_487A_A583_436DA6406CFF` | 1134080 | `f63cf9494acc155df7fa6ffcfc388f867b76ed005eac074f67161b3f7de3ad1a` |
| `PageLayout.dll.6BF03936_8AC4_4632_8FB2_A6A34A19655A` | 715264 | `ba9e71f42e00d06a2311a1492fc3d1aeca544c96d9ebd3926140a11b8de9d69f` |
| `ArcMap.exe.E97001B0_1E76_4BE8_B51F_269775FE0A80` | 2495880 | `1fb79eee6b442bd61c44dd3d0864ddfff06b1df882ddc59fb87380bb3ec5af97` |

基线记录见 [arcmap-10.1-native-baseline.md](arcmap-10.1-native-baseline.md)。

## 1. SystemCore 激活表工厂指针写入者（已静态闭合）

此前基线认为 `SystemCore.dll` `0x800a4280` 激活表的工厂槽全零、且 `ObjectStream` 不在该表中。本次静态追踪确认该表在 DLL 加载期由 CRT 动态初始化函数完整填充：

- **初始化函数**：`0x80066910`，其函数指针位于 `.rdata:0x8006bd70`（与相邻初始化指针 `0x80066850..0x80069db0` 组成 `.CRT$XCU` 初始化表段）。
- **清理登记**：`0x8006a4f0`（被 `0x80069cf3` 调用）经 `0x8005b4ce` 为 `0x800a4280` 注册元素析构 `0x80053240`，数量 `0x68`（104）、步长 `0x34`。
- **填充机制**：`0x80066910` 逐项（共 **104** 项，工厂槽 `0x800a4288..0x800a5774`）调用 `operator new(0xc)`（`IAT 0x8006b944`），写入工厂虚表、引用计数 `+0x04 = 1`、锁计数 `+0x08 = 0`，再将指针写入 `entry + 0x08`，并清零其余槽位。
- **ObjectStream 表项勘误**：表项 **19**（`0x13`，地址 `0x800a465c`）正是 `ObjectStream`：
  - `0x800672d6`：`[0x800a465c] = 0x80070f80`（CLSID `043731d0-a7cf-11d1-8bd1-080009ee4e41`）
  - `0x800672e0`：`[0x800a4660] = 0x80070fc0`（UTF-16LE `L"ObjectStream"`）
  - `0x80067304..0x80067310`：分配工厂并安装虚表 `0x8007d7ac`，写入 `0x800a4664`
  - 虚表 `0x8007d7ac` 的 `CreateInstance` 槽 `+0x0c` = **`0x80047930`**（即基线已定位的 `ObjectStream` 构造入口）。
- **表项 0 校验**：`0x800a4280` CLSID `0x8006df54` = `d9b58742-322d-11d2-a29a-080009b6f22b`，工厂槽 `0x800a4288` 由 `0x8006696d` 写入，虚表 `0x8007d568`。
- `DllCanUnloadNow` 探测例程 `0x80054600` 遍历同一张表（`0x80054607..0x80054657`），经工厂槽 `+0x08` 查询并检查引用/锁计数。

结论：`SystemCore.dll` 激活表工厂指针的运行时写入者已闭合为 CRT 动态初始化器 `0x80066910`，并纠正了 `ObjectStream` 不在该表中的旧注记。

## 2. PageLayout Version 静态调用链（闭合至 COM 虚表入口）

基于 `PageLayout/calls.tsv`、全段指针引用扫描与 PE RTTI：

- `0x7b70a8e0`（Version 局部读取器）：无数据/虚表指针引用；唯一直接调用者 `0x7b69f6b0`。
- `0x7b69f6b0`：无数据/虚表指针引用；`calls.tsv` 列出 **9** 个直接调用者，全部为 `.?AVMapDocument@@` 的 COM 接口虚表槽，且在 `PageLayout.dll` 内均无直接调用者：
  - `IMapDocument` 子对象 `+0x10`（虚表 `0x7b71dd7c`，COL `0x7b72327c`）的 8 个槽：`+0x38`（`0x7b6a05e0`）、`+0x3c`（`0x7b6a0680`）、`+0x44`（`0x7b6a07d0`）、`+0x48`（`0x7b6a0940`）、`+0x4c`（`0x7b6a0b60`）、`+0x60`（`0x7b6a3b60`）、`+0x64`（`0x7b6a5c50`）、`+0x68`（`0x7b6a6240`）。
  - 子对象 `+0x24`（虚表 `0x7b71df00`，COL `0x7b723218`，即 `IDocumentPreview` 槽）的 1 个槽：`+0x0c`（`0x7b6a6ac0`，调用 `0x7b69f6b0(this - 0x24)`）。

结论：`PageLayout.dll` 内部调用图已穷举至上述 9 个 COM 虚表入口；模块外 COM 调用方与运行期派发仍待运行取证。

## 3. MFC 命令层上游分发（闭合至 `mfc90u.dll` 边界）

在 `ArcMap.exe` 消息映射与 `CMxDoc` 虚表 `0x54c294` 中：

- `0xe103`（`ID_FILE_SAVE`，映射表 `0x54c190..0x54c19c`）→ `0x465c10`：对 `this+0x24` 调 `mfc90u.dll!3185`（`IAT 0x542fac`）判断路径是否为空；为空则调用 `0x47cea0`（`ID_FILE_SAVE_AS`），否则调用 `0x52ace8` → `IAT 0x5434a0`（`mfc90u.dll!4898`，`CDocument::OnFileSave`）。
- `0xe104`（`ID_FILE_SAVE_AS`，映射表 `0x54c178..0x54c184`）→ `0x47cea0`：压入 `0` 调用 `0x47cec0(0)`。
- `CMxDoc` 虚表 `0x54c294`：`+0x08` = `0x47a740`（`CMxDoc::Serialize`，直接调用保存器 `0x466fb0` / 加载器 `0x4764d0`），`+0x9c` = `0x47dcd0`，`+0xa0` = `0x52abec`，`+0xa4` = `0x52abf2`。

结论：`ArcMap.exe` 内部的命令分发边界已定位完毕；`mfc90u.dll!4898`（`OnFileSave`）经 `DoSave`/`OnSaveDocument` 到达虚槽 `+0x08`（`0x47a740`）的内部实现位于外部系统 DLL `mfc90u.dll`。

## 4. `AfDoc +0x14c` 版本索引写点全扫与旧档加载复核

对 `ArcMap.exe` 全 `.text` 扫描 `CALL rel32`、指针引用与 `disp32 = 0x148 / 0x14c` 的访存指令：

- **`0x42b120`**（`AfDoc +0x124` 虚表 `0x545e40` 槽 `+0x0c`，即 `mov [eax+0x28], ecx` → 写 `AfDoc +0x14c`）：全映像**无直接 `CALL rel32`**，仅虚表槽 `0x545e4c` 引用。
- **`0x47f530` / `0x47f580`**（`CMxDoc` 虚表 `0x54c294` 槽 `+0x148` / `+0x14c`）：全映像**无直接 `CALL rel32`**，仅虚表槽 `0x54c3dc` / `0x54c3e0` 引用。
- **全映像 `MOV [reg+0x14c], imm` 仅 3 处**：
  - `0x424006`：`AfDoc::AfDoc`（`0x423bd0`）初始化 `AfDoc +0x14c = 5`（`Current`）。
  - `0x466112`：`AfApp::GetDocCount() > 2` 分支将 **`CMxDoc +0x14c`** 置 `1`（非 `AfDoc`）。
  - `0x46705c`：保存入口将 **`CMxDoc +0x14c`** 清零（非 `AfDoc`）。
- **全映像 `MOV reg, [reg+0x148]`（15 处）与 `MOV reg, [reg+0x14c]`（17 处）**：
  - 与保存版本相关：`0x47cec0` 对话框（`0x47d265` 读 `+0x14c`，`0x47d2ac..0x47d33f` 写 `+0x148`，`0x47d370` / `0x47d65c` / `0x47db7d` 恢复 `+0x148`）、校验助手 `0x485690`（`0x4856de` 读 `+0x14c`）、保存器 `0x466fb0`（`0x467428` 读 `+0x14c`）。
  - 其余命中（`0x4308f3`、`0x4431fb`、`0x443235`、`0x4941f6`、`0x494225`、`0x4942bb`、`0x4942dc`、`0x4baa79`、`0x4bcd36`、`0x4bcdd5`、`0x4d05a4`、`0x4d0fa7`、`0x50f7d0`、`0x528e8a`）均指向其他对象/虚表或无关成员偏移。
- **Save A Copy 上游调用限定**：`0x414f60`（`IApplication +0x48` 虚表槽 `0x54406c`）无直接 `CALL rel32`；`0x465c40` 仅被 `0x414ed8`、`0x414ee9`（`SaveDoc_v44` `0x414cd0`）与 `0x4150ef`（`SaveAsDoc_v48` `0x414f60`）直接调用；`0x47cec0` 仅被 `0x465d67`（`0x465c40` 内）、`0x47ceac`（`0x47cea0` 传 `0`）与 `0x47d5e1`（`0x47cec0` 内）直接调用。

结论：在 `ArcMap.exe` 静态范围中，未发现任何旧文档加载路径直接或经 `CMxDoc +0x148` 改写 `AfDoc +0x14c`；外部 COM 调用方对 `AfDoc +0x124` 的间接写入及运行期实际派发（含 UI Save A Copy 实际执行）仍需 ArcMap 10.1 运行取证闭合。
