# ArcMap 10.1 标注 StdFont 字体名的代码页

2026-12-27 静态复核。标注 StdFont 体中的 `charset` 是字体属性。MXD 内的现有证据未给出写入端 ANSI 代码页。写入端代码页已知时可显式指定。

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
- `StdFontBody10_1` 保留原始 `Option<u16>` 字符集及 `name_bytes`，标注解析诊断也保留二者。`font_from_std` 的输入只有该对象体，`LabelFont.name` 是 `Option<String>`，`LabelFont.charset` 是字形字符集字段。未提供代码页时，投影只接受字节通过 UTF-8 校验的名称，非法 UTF-8 取 `None`，标注输出报 `font-name-unavailable` 并省略 `fontFamily`。通过 UTF-8 校验本身也无法证明写入端代码页是 UTF-8。
- 要闭合通用解码，需要有对应工程的可信写入端代码页，例如明确的保存端记录，或经 10.1 原生读写证明的工程级代码页字段。还需核对 ArcMap 10.1 实际使用的系统 `oleaut32`，并在已知代码页的条件下按该 Windows 代码页严格解码，对非法序列保留原始字节和诊断。本轮使用调用方提供的代码页。字体属性及样本名称只用于观察。

本轮证据为静态反编译、原始指令核对和字节对照。ArcMap 10.1 与 QGIS 中的人工验收未执行。

## 显式指定保存端代码页

`mxd2qgz convert <file.mxd> <output.qgs|qgz> --std-font-code-page <936|1252|65001>` 接收调用方掌握的保存端 Windows ANSI 代码页编号。库端对应 `parse_mxd_streams_10_1_with_std_font_code_page`。默认沿用原先的 UTF-8 字节校验，显式指定后每个 StdFont 名称直接按指定编码读取，即使名字节同时也是合法 UTF-8。选项只影响可投影的标注 TextSymbol 和布局文本 TextSymbol，含标题、段落和组内文本。字符集、原始名字节及读取器边界与此前一致。解码失败时继续投影已有的字体属性，在 QGIS 输出中诊断并省略 `fontFamily`。

- CP936 和 CP1252 由 Unicode 站点发布的 Microsoft 2.01 映射给出。只接受表中有定义的码位，不采用 Windows 运行时可能提供的额外私用区映射。CP936 的 `80 → U+20AC` 属于这张表，未定义双字节和截断序列失败。CP1252 的五个未定义单字节失败。65001 使用标准 UTF-8 严格校验。CLI 拒绝其他编号及编码别名。[Microsoft 代码页编号](https://learn.microsoft.com/en-us/windows/win32/intl/code-page-identifiers) · [CP936](https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP936.TXT) · [CP1252](https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT)
- CP936 源 SHA-256 为 `b86f601c575e9ab457380b6f7abef03c75499cc6075bdc8b4b27f3f2de74bf6a`。CP1252 源 SHA-256 为 `f607ae328b4dff5e9bfef725f5fff0ae23f38797f8a5b95998a0d2735c0e8fad`。生成时以源表的第一个十六进制列作下标，第二列作小端 `u16` 值。CP936 取含端点的 `0x8140..0xFEFF`，转换为从零起算的连续下标，CP1252 取 `0x80..0x9F`。缺项或未定义项填零。生成文件分别含 21,791 和 27 条定义。直映单字节区段及 CP936 欧元符号由代码处理。[映射表许可](../third_party/ole-font-code-pages/UNICODE-LICENSE.txt)

调用方必须从对应工程的保存端记录确认代码页。一个编号应用于工程中上述 StdFont 名称，工程内混用编码及保存时已被替换的字符仍缺少恢复依据。ArcMap 10.1 实际宿主的系统 DLL、ArcMap 源工程及 QGIS 目视验收仍待核对。

### 许可和可复现生成

Unicode 的映射目录将文件纳入站点条款。条款第 2.2 节把 `/Public/` 中的计算机数据文件列为 Unicode Data Files，第 3.3 节指定 Unicode License v3，除非文件另有声明。这两份 Microsoft 文件的文件头均无附加条款。二进制只包含变换后的码位映射，同目录保留完整版权和许可声明。[映射目录](https://www.unicode.org/Public/MAPPINGS/VENDORS/) · [站点条款](https://www.unicode.org/copyright.html) · [Unicode License v3](https://www.unicode.org/license.txt)

在仓库根目录执行以下命令。生成脚本核对下载文件的 SHA-256 及有效条目数。随后用 `cmp` 确认结果和仓库文件逐字节相同。

```sh
mkdir -p /tmp/mxd-font-source /tmp/mxd-font-rebuilt
curl -fL https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP936.TXT -o /tmp/mxd-font-source/CP936.TXT
curl -fL https://www.unicode.org/Public/MAPPINGS/VENDORS/MICSFT/WINDOWS/CP1252.TXT -o /tmp/mxd-font-source/CP1252.TXT
python3 third_party/ole-font-code-pages/generate.py /tmp/mxd-font-source /tmp/mxd-font-rebuilt
cmp /tmp/mxd-font-rebuilt/cp936.bin third_party/ole-font-code-pages/cp936.bin
cmp /tmp/mxd-font-rebuilt/cp1252.bin third_party/ole-font-code-pages/cp1252.bin
```

生成后的 `cp936.bin` SHA-256 为 `b0d4f2283ef76dd089fb599ff6dc4102523a7ca6ad2e124e12ef7fac758cd532`，`cp1252.bin` 为 `17825a6e5da6cb9da8d015a98f4d48a6114894d782a9cb1d73ec1229e294c33c`。

### 与 encoding_rs 对照

本地用缓存的 `encoding_rs 0.8.35` 比较 `GBK.decode_without_bom_handling_and_without_replacement` 与 Microsoft 2.01 映射。该库的 GBK 解码遵循 WHATWG 的 GB18030 解码规则。[encoding_rs 0.8.35 的 GBK 说明](https://docs.rs/encoding_rs/0.8.35/encoding_rs/static.GBK.html) · [WHATWG 的 GBK 解码规则](https://encoding.spec.whatwg.org/#gbk-decoder)

| 输入字节 | encoding_rs GBK 严格解码 | 原字节往返 | Microsoft 2.01 |
| --- | --- | --- | --- |
| `CB CE CC E5` | `宋体` | 是 | 同 |
| `A1 40` | `U+E4C6` | 是 | 无定义 |
| `81 30 81 30` | `U+0080` | 否 | 不支持四字节 |
| `A3 A0` | `U+3000` | 否 | 无定义 |

往返校验仍会放行 `A1 40`。固定二进制表直接落实“只接受发布表中有明确定义的编码”，编译时随程序嵌入，无须增加 Cargo 依赖、调用系统转码工具或联网。参考样本的 CLI 回归覆盖默认省略字体名、显式 936 输出 `宋体`／`等线`、显式 1252 按同一原始字节输出不同名称，并分别断言标签及布局 XML。

PyQGIS 4.4.1 读回参考工程的布局文本时保留了字体请求 `宋体` 和 `等线`。`QFontDatabase` 在本机只列出英文名称 `SimSun`，两个中文名称的 `fontFound()` 均为假，显示字体回退为 `Sans Serif`。离屏读回只验证字体名称传递，字形效果仍待目视核对。
