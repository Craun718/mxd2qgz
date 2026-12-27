# ArcMap 10.1 标注 StdFont 字体名的代码页

2026-12-27 静态复核。标注 StdFont 体中的 `charset` 是字体属性。现有证据未给出写入端 ANSI 代码页，非 UTF-8 字体名的通用解码仍开放。

## 原生读写路径

- **10.1 宿主**。安装介质的 `DisplayCore.dll` 版本资源为 `10.1.0.3035`，SHA-256 `9b3e61f9ca553f14a442338dfc1c24ac51c1eea6dd9a4509282466a6a926e4d2`，与本地 10.1 研究目录 `binaries/manifest.json` 匹配。其 Ghidra 导出 `DisplayCore/6ebd0330.c`、`DisplayCore/6ebd0a60.c` 分别对应 TextSymbol 的 Save、Load，虚表归属见[既有复核](arcmap-10.1-display-symbols-round2.md#一textsymbol-ipersiststream-虚表归属复核确定闭合上一轮开放项)。Save 通过 `SaveObject` 写字体槽（相对接口指针 `-0x47c`），Load 通过 `LoadObject` 请求 `DAT_6ec0b07c` 中的 IFont IID `{BEF6E002-A874-101A-8BBA-00AA00300CAB}`。字体槽调用没有代码页参数，宿主紧邻该槽的读写也没有代码页字段。
- **介质 OLE 实现**。以 `objdump -d -Mintel` 和 `objdump -p` 核对安装介质 `Desktop/Setup1.cab` 提取的 Microsoft `OLEAUT32.DLL` 2.40.4275（固定文件版本 2.40.4275.1，SHA-256 `baeb2f7c1b8be56738d34e1d1ddf8e0eebd3a633215dc1575e14656be38b939d`）。以下为 ImageBase `0x65340000` 下的地址。该 DLL 是介质为旧系统分发的版本，ArcMap 10.1 实际宿主的 Windows 系统 DLL 尚未取得。[介质来源与已有双向持久化实验](arcmap-10.1-ole-stdfont.md)

| 路径 | 指令证据 |
| --- | --- |
| `IPersistStream::Save` `0x65399626` | `0x6539964d` 取接口指针 `+0x48` 的 `charset`，`0x65399654` 写入流头。字体名输入来自 `+0x4e` 的宽字符缓冲，经 `0x65399680` 调用 `0x6539b434`。该辅助函数的 `0x6539b44d`、`0x6539b44f` 分别压入 `dwFlags=0`、`CodePage=0`，`0x6539b451` 经导入表 `0x653412dc` 调用 `WideCharToMultiByte`。辅助函数接收名字、长度和输出缓冲。Save 写出 11 字节头和名字节，无代码页编号。 |
| `IPersistStream::Load` `0x65399520` | v1 经 `0x6539958b` 至 `0x65399592` 把两字节 `charset` 读入接口指针 `+0x48`。读取名字节后，`0x653995f3`、`0x653995f5` 分别压入 `dwFlags=0`、`CodePage=0`，`0x653995f7` 经导入表 `0x653412b4` 调用 `MultiByteToWideChar`，输出到 `+0x4e`。该调用未取用 `charset`。 |

`CodePage=0` 对应 `CP_ACP`，即调用所在系统的默认 Windows ANSI 代码页。Save 使用写入端设置，Load 使用读取端设置。`FONTDESC.sCharset` 则描述字体的字符集，和宽字符字体名是两个成员。[WideCharToMultiByte](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-widechartomultibyte) · [MultiByteToWideChar](https://learn.microsoft.com/en-us/windows/win32/api/stringapiset/nf-stringapiset-multibytetowidechar) · [FONTDESC](https://learn.microsoft.com/en-us/windows/win32/api/olectl/ns-olectl-fontdesc)

## 样本与投影边界

- 参考样本的 `/Maps` 首个 StdFont 位于 `0xd6c`，对象键 68，v1 `charset=134`（`GB2312_CHARSET`），名字节为 `cb ce cc e5`。这组字节按 CP936 严格解码为 `宋体`，按 CP1252 严格解码为 `ËÎÌå`，两者都能逐字节往返。这是编码歧义的对照，样本显示中文字体的上下文支持 CP936，无法据此建立 `134 → CP936` 的通用规则。[样本对象体对位](arcmap-10.1-ole-stdfont.md#样本对位辅助观察)
- `StdFontBody10_1` 保留原始 `Option<u16>` 字符集及 `name_bytes`，标注解析诊断也保留二者。`font_from_std` 的输入只有该对象体，`LabelFont.name` 是 `Option<String>`，`LabelFont.charset` 是字形字符集字段。现有投影只接受字节通过 UTF-8 校验的名称，非法 UTF-8 取 `None`，标注输出报 `font-name-unavailable` 并省略 `fontFamily`。通过 UTF-8 校验本身也无法证明写入端代码页是 UTF-8。
- 要闭合通用解码，需要有对应工程的可信写入端代码页，例如明确的保存端记录，或经 10.1 原生读写证明的工程级代码页字段。还需核对 ArcMap 10.1 实际使用的系统 `oleaut32`，并在已知代码页的条件下按该 Windows 代码页严格解码，对非法序列保留原始字节和诊断。当前范围内只有字体属性及原始名称可用，未引入基于字符集或样本名称的回退规则。

本轮证据为静态反编译、原始指令核对和字节对照。ArcMap 10.1 与 QGIS 中的人工验收未执行。
