//! ArcMap 10.1 DisplayCore.dll 符号族对象体的严格读取子集与符号槽位分派。
//!
//! 第一轮（`docs/arcmap-10.1-display-tails.md`）闭合 SimpleMarkerSymbol/
//! SimpleLineSymbol/SimpleFillSymbol/MarkerLineSymbol/CartographicLineSymbol/
//! HashLineSymbol 六类；第二轮（`docs/arcmap-10.1-display-symbols-round2.md`）
//! 闭合 MultiLayerLine/MultiLayerMarker/MultiLayerFill/CharacterMarker/
//! PictureMarker/PictureLine/ArrowMarker/LineFill/MarkerFill/GradientFill/
//! DotDensityFill 十一类符号与 Template/LineDecoration/SimpleLineDecorationElement
//! 三个装饰 coclass。
//!
//! 证据来源：上述两份研究记录。全部字段序来自 DisplayCore.dll 10.1.0.3035
//! （SHA-256 `9b3e61f9…a926e4d2`，复用前轮提取件 temp/agent-fl-tail/）的静态
//! 反编译；类身份经 RTTI 类型描述符 → 完整对象定位符（COL，判据 `[C]==0` 且
//! `[C+0xc]==TD`）→ 虚表 → GetClassID 立即数逐类确认（虚表/实体地址见各读取
//! 器文档），读写两侧对称闭合；接口定名经 esriDisplay 类型库 dump 复核
//! （ITemplate `{7914E5F4}`、ILineDecoration `{533D88F0}`、
//! ILineDecorationElement `{533D88F2}`、IMarkerBackground `{AE41E4F0}`、
//! IColorRamp `{BEB87091}`、IFontDisp/IPicture 为 OLE 标准接口）。
//!
//! **重要边界：仓库参考样本 `samples/测试底图.mxd` 只含 SimpleMarkerSymbol
//! 与 RgbColor 实例；本模块第二轮闭合的全部类无样本字节佐证**；只能用合成
//! 输入测试，不得声称样本验证。
//!
//! ## 第一轮六类字段序（详见 docs/arcmap-10.1-display-tails.md）
//!
//! - **SimpleLineSymbol**（IPersistStream 虚表 `0x6ec15498`，Load thunk
//!   `0x6ebbda20` → 实体 `0x6ebbced0`，Save `0x6ebbd9f0` → `0x6ebbcfc0`，
//!   GetClassID `0x6ebbd090`）：
//!   ① short 版本（>1 拒绝 `0x80004005`）→ ② LoadObject（IColor
//!   `{20CD40B0-…}`，`DAT_6ec0b4f4` → `this−0x2c`）→ ③ `FUN_6eb406f0`
//!   （前轮已证不读流，返回值装入 `this−0xc`，无流内字节）→ ④ double
//!   （`this−0x24`，宽度候选）→ ⑤ int32（`this−0x28`，样式候选）→
//!   ⑥⑦ int32 ×2（`this−0x7c`/`this−0x74`，语义未定）。
//! - **SimpleFillSymbol**（虚表 `0x6ec152ac`，Load `0x6ebbc650` →
//!   `0x6ebbb4e0`，Save `0x6ebbc6c0` → `0x6ebbb5e0`，GetClassID
//!   `0x6ebbb6a0`）：
//!   ① short 版本（>1 拒绝）→ ② LoadObject（ISymbol `{F3435802-…}`
//!   `DAT_6ec0ca2c` → Save 槽 `this−0x24`，轮廓线符号候选）→ ③ LoadObject
//!   （IColor `DAT_6ec0b4f4` → Save 槽 `this−0x28`，填充色候选）→
//!   ④ `FUN_6eb406f0`（不读流）→ ⑤⑥⑦ int32 ×3（`this−0x7c` 样式候选/
//!   `this−0x74`/`this−0xc`）。
//! - **MarkerLineSymbol**（虚表 `0x6ec0eca0`，Load `0x6eb636a0` →
//!   `0x6eb62810`，Save `0x6eb63630` → `0x6eb629e0`，GetClassID
//!   `0x6eb61410`，版本常量 `DAT_6ec0b2e0`=2）：
//!   ① short 版本（>2 拒绝）→ ② byte（`this−0x20d8`）→ ③ double
//!   （`this−0x20d4`）→ ④ LoadObject（IMarkerSymbol `{E6BDAA7C-…}`
//!   `DAT_6ec0ca3c`，Save 槽 `this−0x20e0`）→ ⑤ `FUN_6eb68fc0`（本内
//!   释放/重建辅助，反编译无 AfStreamRead，无流内字节）→ ⑥ LoadObject
//!   （ITemplate，Save 槽 `this−0x20cc`；第二轮起 Template 体闭合）→
//!   ⑦ LoadObject（ILineDecoration，Save 槽 `this−0x20c8`；同上）→
//!   ⑧⑨ int32 ×2（`this−0x2134`/`this−0x212c`）→ ⑩ byte（`this−0x20ac`）→
//!   ⑪ double（`this−0x20a4`）→ ⑫ 版本 ≥2：int32 ×2（`this−0x2094`/
//!   `this−0x2090`）+ double（`this−0x208c`）。Save 恒写版本 2（含 ⑫）。
//! - **CartographicLineSymbol**（虚表 `0x6ec11ca8`，Load `0x6eb99e80` →
//!   `0x6eb99140`，Save `0x6eb99e00` → `0x6eb99330`，GetClassID
//!   `0x6eb99100`，版本常量 `DAT_6ec0b27c`=1）：
//!   ① short 版本（>1 拒绝）→ ②③ int32 ×2（`this−0x10a8`/`−0x10a4`）→
//!   ④ double（`this−0x109c`）→ ⑤ byte（`this−0x1094`）→ ⑥ double
//!   （`this−0x108c`）→ ⑦ LoadObject（IColor → Save 槽 `this−0x10ac`）→
//!   ⑧ `FUN_6eb406f0`（不读流 → bool `this−0x104c`）→ ⑨ LoadObject
//!   （ITemplate → `this−0x1084`）→ ⑩ LoadObject（ILineDecoration →
//!   `this−0x107c`）→ ⑪⑫ int32 ×2（`this−0x10fc`/`−0x10f4`）→
//!   ⑬ byte（`this−0x1060`）→ ⑭⑮ double ×2（`this−0x105c`/`−0x1054`）。
//! - **HashLineSymbol**（虚表 `0x6ec0e0b8`，Load `0x6eb56f30` →
//!   `0x6eb554a0`，Save `0x6eb56e90` → `0x6eb556d0`，GetClassID
//!   `0x6eb53c30`，版本常量 `DAT_6ec0b2f4`=1）：
//!   ① short 版本（>1 拒绝）→ ② double（`this−0x2124`）→ ③④ int32 ×2
//!   （`this−0x2118`/`−0x2114`）→ ⑤ double（`this−0x2104`）→ ⑥ byte
//!   （`this−0x20fc`）→ ⑦ double（`this−0x20f4`）→ ⑧ LoadObject（ISymbol
//!   `{F3435802-…}`，Save 槽 `this−0x20e4`）→ ⑨ LoadObject（IColor，Save
//!   槽 `this−0x211c`）→ ⑩ `FUN_6eb406f0`（不读流 → bool `this−0x2094`）→
//!   ⑪ LoadObject（ITemplate → `this−0x20ec`）→ ⑫ LoadObject
//!   （ILineDecoration → `this−0x20e8`）→ ⑬⑭ int32 ×2（`this−0x217c`/
//!   `−0x2174`）→ ⑮ byte（`this−0x20a4`）→ ⑯⑰ double ×2（`this−0x209c`/
//!   `−0x210c`）。
//!
//! ## 第二轮各类字段序（详见 docs/arcmap-10.1-display-symbols-round2.md）
//!
//! 下列「helper」指 `FUN_6eb406f0`（Simple 族共享）或 `FUN_6eb68fc0`
//! （MultiLayer/DotDensity 层数组重建辅助），反编译确认无 AfStreamRead、
//! 无流内字节。`±count` 循环长度为流内 int32，读取器以 `max_bytes` 设循环
//! 上限（读取器自身限额，非原生限制；原生按流失败自然终止）。
//!
//! - **MultiLayerLineSymbol**（虚表 `0x6ec0f410`，Load `0x6eb68280`，Save
//!   `0x6eb68610`，GetClassID `0x6eb67350`，Save 版本表 `DAT_6ec0b2c4`，
//!   10.1 写 2）：short 版本（>2 拒绝）→ int32（−0xc4）→ int32（−0xbc）→
//!   count → count × LoadObject（ILineSymbol `{E6BDAA7D}`，Save 槽 −0x74
//!   数组）→ count × int32（Save 槽 −0x60 数组）→ count × int32（Save 槽
//!   −0x4c 数组）→ 版本 <2 无串段（内存补空串）；版本 ≥2 count × String
//!   （Save 槽 −0x38 向量）。
//! - **MultiLayerMarkerSymbol**（虚表 `0x6ec0f754`，Load `0x6eb6b010`，Save
//!   `0x6eb6b3d0`，GetClassID `0x6eb691c0`，Save 版本表 `DAT_6ec0b2b8`，
//!   10.1 写 3）：short 版本（>3 拒绝）→ int32（−0x10c）→ int32（−0x104）→
//!   double ×4（−0x5c/−0x44/−0x54/−0x4c）→ LoadObject（IColor → Save 槽
//!   −0x3c）→ int32（−0x34）→ double（−0x24）→ LoadObject（ISymbol → Save
//!   槽 −0x30）→ count → count × LoadObject（IMarkerSymbol `{E6BDAA7C}`，
//!   Save 槽 −0xbc 数组）→ count × int32（−0xa8）→ count × int32（−0x94）→
//!   版本 ≥2 LoadObject（IMarkerBackground `{AE41E4F0}` → Save 槽 −0xc）→
//!   版本 <3 无串段；版本 ≥3 count × String（Save 槽 −0x80 向量）。
//! - **MultiLayerFillSymbol**（虚表 `0x6ec0f0fc`，Load `0x6eb65af0`，Save
//!   `0x6eb65e60`，GetClassID `0x6eb64d00`，Save 版本表 `DAT_6ec0b2d0`，
//!   10.1 写 2）：short 版本（>2 拒绝）→ int32（−0xb4）→ int32（−0xac）→
//!   LoadObject（IColor → Save 槽 −0xc）→ count → count × LoadObject
//!   （IFillSymbol `{E6BDAA7E}`，Save 槽 −0x64 数组）→ count × int32
//!   （−0x50）→ count × int32（−0x3c）→ 版本 <2 无串段；版本 ≥2 count ×
//!   String（−0x28 向量）。
//! - **CharacterMarkerSymbol**（虚表 `0x6ec11fa0`，Load `0x6eb9b150`，Save
//!   `0x6eb9b5b0`，GetClassID `0x6eb9b9b0`，Save 版本表 `DAT_6ec0b270`，
//!   10.1 写 4）：short 版本（>4 拒绝）→ LoadObject（IColor → 槽 −0xc4）→
//!   helper（不读流）→ int32（−0xc0）→ double ×5（−0xb4/−0xac/−0xa4/−0x9c/
//!   −0x94/−0x8c 计六，见记录）→ 版本 <3 LoadObject（IFontDisp
//!   `{BEF6E002}` → Save 槽 −0xbc）→ int32（−0x124）→ int32（−0x11c）→
//!   版本 >1 short（−0x10c；装载后内存槽被
//!   `Symbol::GetDefaultRotateWithTransformValue` 覆盖，流内值读取即弃——
//!   反汇编核实 `0x6eb3edde..0x6eb3edf0` 同型）→ 版本 ≥3 String + int32 ×4
//!   + short ×2 + int32 ×2（字体描述符，Save 由 −0xbc 字体对象取值回写）→
//!   版本 >3 再 LoadObject（IFontDisp → 同 Save 槽 −0xbc 重写）。
//! - **PictureMarkerSymbol**（虚表 `0x6ec10738`，Load `0x6eb7a650`，Save
//!   `0x6eb7ab00`，GetClassID `0x6eb77da0`，Save 版本表 `DAT_6ec0b29c`，
//!   10.1 写 9）：short 版本（>9 拒绝）。版本 ≤8 走历史路径
//!   `FUN_6eb7d750`：版本 ≤6 时（版本 <4 LoadObject（IPicture）→）LoadObject
//!   （IPicture `{7BF80980}`）；版本 ≥7 String +（串空 → LoadObject(IPicture)
//!   /串非空 → double）→ LoadObject（IColor）×3 → double ×6 → int32 ×2 →
//!   版本 >1 byte → 版本 >2 short → 版本 >4 short ×3 → 版本 ==6 String +
//!   byte + double → 版本 >7（v8）int32 N +（N≠0 时 N 字节位图数据）。
//!   版本 ==9：int32 图像类型（1/2/3，越界拒绝 `0x80004005`）→ int32 →
//!   类型 1：String + double；类型 2：int32 N +（N≠0 时 N 字节，反汇编核实
//!   `0x6eb7a7b5`/`0x6eb7a7de` 尺寸来源）→ 类型 3：LoadObject（IPicture）；
//!   之后 LoadObject（IColor）×3 → double ×6 → int32 ×2 → byte → short →
//!   short ×3。
//! - **PictureLineSymbol**（虚表 `0x6ec10344`，Load `0x6eb77250`，Save
//!   `0x6eb77300`，GetClassID `0x6eb76160`，版本常量 `DAT_6ec0b2a8`=1）：
//!   short 版本（>1 拒绝）→ byte（−0x30）→ double（−0x2c）→ double
//!   （−0x24）→ LoadObject（IPictureFillSymbol `{D842B081}` → Save 槽
//!   −0x14；实现类 PictureFillSymbol 未闭合 = 停止点）。
//! - **ArrowMarkerSymbol**（虚表 `0x6ec0c9dc`，Load `0x6eb3ec40`，Save
//!   `0x6eb3ee10`，GetClassID `0x6eb3ef60`，版本常量 `DAT_6ec0b314`=2）：
//!   short 版本（>2 拒绝）→ LoadObject（IColor → 槽 −0x40）→ helper（不读
//!   流）→ double ×3（−0x8c/−0x7c/−0x6c）→ int32 ×3（−0x64/−0xdc/−0xd4）→
//!   double ×2（−0x2c/−0x24）→ 版本 ≥2 short（−0xc4；读取即弃，同上 quirk，
//!   Save 恒写槽内默认值）。
//! - **LineFillSymbol**（虚表 `0x6ec0e72c`，Load `0x6eb5e390`，Save
//!   `0x6eb5e4e0`，GetClassID `0x6eb5caf0`，版本常量 `DAT_6ec0b2e8`=1）：
//!   short 版本（>1 拒绝）→ LoadObject（IColor → 槽 −0x6c）→ LoadObject
//!   （ISymbol → Save 槽 −0x74）→ LoadObject（ISymbol → Save 槽 −0x70）→
//!   double ×3（−0x64/−0x5c/−0x54）→ int32 ×2（−0xc4/−0xbc）。
//! - **MarkerFillSymbol**（虚表 `0x6ec0e9fc`，Load `0x6eb606c0`，Save
//!   `0x6eb60850`，GetClassID `0x6eb5f3b0`，版本常量 `DAT_6ec0b2e4`=1）：
//!   short 版本（>1 拒绝）→ int32（−0x7c）→ double ×4（−0x74/−0x6c/−0x64/
//!   −0x5c）→ LoadObject（IColor → Save 槽 −0x34）→ LoadObject（ISymbol →
//!   Save 槽 −0x80）→ LoadObject（ISymbol → Save 槽 −0x30）→ int32 ×2
//!   （−0xd4/−0xcc）→ double（−0xc）。
//! - **GradientFillSymbol**（虚表 `0x6ec0dd5c`，Load `0x6eb52710`，Save
//!   `0x6eb52870`，GetClassID `0x6eb50b90`，版本常量 `DAT_6ec0b2f8`=1）：
//!   short 版本（>1 拒绝）→ LoadObject（IColorRamp `{BEB87091}` → 槽
//!   −0x4c；实现类（RandomColorRamp 等）未闭合 = 停止点）→ LoadObject
//!   （IColor → Save 槽 −0x34）→ LoadObject（ISymbol → Save 槽 −0x30）→
//!   double（−0x44）→ int32（−0x2c）→ double（−0x24）→ int32 ×3（−0xc/
//!   −0x9c/−0x94）。
//! - **DotDensityFillSymbol**（虚表 `0x6ec0da18`，Load `0x6eb4ded0`，Save
//!   `0x6eb4e180`，GetClassID `0x6eb4de90`，版本常量 `DAT_6ec0b2fc`=1）：
//!   short 版本（>1 拒绝）→ byte（−0x34）→ double（−0x3c）→ byte（−0x28）→
//!   LoadObject（IColor → Save 槽 −0x54）→ LoadObject（ISymbol → Save 槽
//!   −0x58）→ int32 ×3（−0xd4/−0xcc/−0x1c）→ double（−0x44）→ byte
//!   （−0x27）→ count → count × LoadObject（IMarkerSymbol，Save 槽 −0x7c
//!   数组；Save 侧倒序写出，Load 顺序消费）→ count × int32（−0x68）→
//!   LoadObject（IColor → Save 槽 −0x50）。
//! - **Template**（虚表 `0x6ec1114c`，Load `0x6eb87ad0`，Save `0x6eb87bb0`，
//!   GetClassID `0x6eb87aa0`，版本常量 `DAT_6ec0b280`=1）：short 版本
//!   （>1 拒绝）→ double（−0x94，Interval）→ count → count × 16 字节
//!   （2 double/标记：实段长度、空段长度；Save 槽 −0x88 数组）。
//! - **LineDecoration**（虚表 `0x6ec0e4e4`，Load `0x6eb5c640`，Save
//!   `0x6eb5c740`，GetClassID `0x6eb5c0a0`，版本常量 `DAT_6ec0b2ec`=1）：
//!   short 版本（>1 拒绝）→ count → count × LoadObject
//!   （ILineDecorationElement `{533D88F2}` → 集合 −0x1c；实现类
//!   SimpleLineDecorationElement 闭合，其余 = 停止点）。
//! - **SimpleLineDecorationElement**（虚表 `0x6ec10d54`，Load `0x6eb84120`，
//!   Save `0x6eb84270`，GetClassID `0x6eb840e0`，版本常量 `DAT_6ec0b290`=1）：
//!   short 版本（>1 拒绝）→ byte ×3（−0x18/−0x17/−0x16）→ short（−0x14）→
//!   LoadObject（ISymbol → Save 槽 −0x24；标记符号候选）→ count → count ×
//!   double（−0x40 集合，位置候选）。
//!
//! LoadObject 槽的写入目标多数被 Ghidra 反编译隐藏（`FUN_6eb32c80` 辅助），
//! 槽归属以 Save 侧 `SaveObject(this+槽位)` 序对称印证；请求 IID 直接读自
//! 反编译引用的数据地址并经类型库 dump 定名。
//!
//! ## 槽位分派（对象层共享入口）
//!
//! 本模块有两个按类分派的符号槽入口：
//!
//! - [`read_display_symbol_slot_10_1`]（第一轮闭合集：SimpleMarkerSymbol 与
//!   SimpleLine/SimpleFill/MarkerLine/CartographicLine/HashLine 五类）——
//!   既有宿主（SimpleRenderer/LegendClass 的 ISymbol 槽、TextSymbol 的
//!   ISymbol #2 槽等）的现有入口，接口保持稳定（其返回枚举与停止归约
//!   [`slot_stop_10_1`] 不变）。
//! - [`read_symbol_slot_full_10_1`]（全部闭合类）——第二轮起的对象层入口：
//!   第二轮闭合体的全部嵌套符号槽（MultiLayer 层槽、点密度标记数组、
//!   LineDecoration 元素符号槽、LineFill/MarkerFill 双符号槽等）经它分派；
//!   停止归约 [`slot_full_stop_10_1`]。既有宿主在整合轮切换到本入口后即得
//!   第二轮符号的递归解析（未知类仍以 `Unsupported` 停止，语义不变）。
//!
//! 第一轮闭合体的内部嵌套槽仍经第一轮入口解析（其闭合集以第一轮为界——
//! 例如经本入口嵌套的 SimpleFillSymbol，其轮廓槽只识别第一轮符号类）；
//! Template/LineDecoration 槽经本模块装饰槽分派 [`read_decoration_slot_10_1`]
//! 按类闭合。IFontDisp/IPicture/IColorRamp/IMarkerBackground/IPictureFillSymbol
//! 槽的实现类未闭合，仅分类空标记与回引，新对象 = 停止点。
//!
//! 符号可嵌套符号（如 SimpleFillSymbol 轮廓槽内常见线符号、MultiLayer 层
//! 槽），分派带深度参数：超过 [`MAX_SYMBOL_NESTING_DEPTH`] 报
//! `ErrorKind::InvalidInput`（防栈溢出的读取器自身限额，非原生限制；原生对
//! 嵌套深度无静态检查）。颜色槽经 [`crate::objects::display_color::
//! read_color_slot_10_1`] 分派（五类颜色全部闭合）。
//!
//! 调用约定：调用者先用 [`crate::storage::object_stream::read_header_10_1`]
//! 读取对象头并比对类常量，从对象头之后的位置调用各 `read_*_body_10_1`；
//! 本模块不重复读取对象头。全部读取在 trial 游标与 trial 登记表副本上进行，
//! 完整成功（含停止点返回）才一并提交；任何错误既不推进游标、也不修改登记
//! 表。槽位新对象类未知时该槽位读取器内部回退到槽位起点（不保留该键），
//! 调用者以槽位 `Unsupported` 变体 / 本体 `stop` 字段识别并保留剩余字节。
//! 体内已闭合前缀的嵌套停止传播为本体停止原因（游标停在内层停止点，已
//! 闭合字段保留）。
//!
//! 未解决问题（详见两份研究记录开放项）：各标量字段的业务语义全部未定名；
//! `FUN_6eb406f0`/`FUN_6eb68fc0` 的副作用仅确认不读流；三处
//! 「装载后槽被 GetDefaultRotateWithTransformValue 覆盖」的 short（Arrow/
//! Character/PictureMarker）读侧丢弃语义为反汇编级观察（不影响流内字节）；
//! MultiLayer 各 int 数组与字符串的业务语义、字体描述符八字段与 IFontDisp
//! 接口属性的对应、Template 标记 16 字节的两 double 归属，均为候选；全部
//! 结论为静态观察，未经目标软件运行验证，样本无字节佐证。

mod chart;
mod decoration;
mod dispatch;
mod fill;
mod line;
mod marker;
mod marker_3d;
mod multilayer;
mod picture;
mod raster;
mod representation;
mod texture;
mod url_picture;

pub use marker_3d::{
    CHARACTER_MARKER_3D_SYMBOL_CLASS_ID, CharacterMarker3dSymbolBody10_1,
    MARKER_3D_SYMBOL_CLASS_ID, Marker3dSymbolBody10_1, SIMPLE_MARKER_3D_SYMBOL_CLASS_ID,
    SimpleMarker3dSymbolBody10_1,
};
pub use texture::{
    GEOMETRY_MATERIAL_CLASS_ID, GeometryMaterialBody10_1, TEXTURE_FILL_SYMBOL_CLASS_ID,
    TextureFillSymbolBody10_1,
};

use chart::read_chart_symbol_body_10_1;
pub use chart::{
    BAR_CHART_SYMBOL_CLASS_ID, ChartSymbolBody10_1, ChartSymbolFields10_1,
    PIE_CHART_SYMBOL_CLASS_ID, STACKED_CHART_SYMBOL_CLASS_ID,
};

pub use raster::{
    COLOR_RAMP_SYMBOL_CLASS_ID, COLOR_SYMBOL_CLASS_ID, ColorRampSymbolBody10_1,
    ColorRampSymbolTail10_1, ColorSymbolBody10_1, RASTER_RGB_SYMBOL_CLASS_ID,
};
use raster::{read_color_ramp_symbol_body_10_1, read_color_symbol_body_10_1};

use url_picture::read_url_picture_marker_symbol_body_10_1;
pub use url_picture::{URL_PICTURE_MARKER_SYMBOL_CLASS_ID, UrlPictureMarkerSymbolBody10_1};

pub use decoration::*;
pub use dispatch::*;
pub use fill::*;
pub use line::*;
pub use marker::*;
pub use multilayer::*;
pub use picture::*;
pub use representation::*;

use crate::objects::ole_font::{STDFONT_CLASS_ID, StdFontBody10_1, read_std_font_body_10_1};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::stream::native_string::read_string_10_1;
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// 线条/填充符号实体版本上限：`1 < ver` 有符号拒绝（四类共用；样本无实例）。
const MAX_SYMBOL_VERSION: i16 = 1;

/// 符号槽位分派的最大嵌套深度（防栈溢出的读取器自身限额，非原生限制）。
pub const MAX_SYMBOL_NESTING_DEPTH: usize = 16;

/// 读取 int16 版本并按原生有符号比较校验上限；负值位模式一并拒绝。
fn read_version_short(
    trial: &mut Reader<'_>,
    max: i16,
    what: &str,
    entry_offset: usize,
) -> io::Result<u16> {
    let version = read_signed_symbol_version(trial, max, what, entry_offset)?;
    if (version as i16) < 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{what} 对象体 offset 0x{entry_offset:x}: 未确认的负版本位模式 {version}"),
        ));
    }
    Ok(version)
}

fn read_signed_symbol_version(
    trial: &mut Reader<'_>,
    max: i16,
    what: &str,
    entry_offset: usize,
) -> io::Result<u16> {
    let version = trial.read_u16_le()?;
    if (version as i16) > max {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{what} 对象体 offset 0x{entry_offset:x}: 版本 {version} 超过有符号上限 {max}"),
        ));
    }
    Ok(version)
}

/// 读取 4 字节小端 int32。
fn read_i32_le(trial: &mut Reader<'_>) -> io::Result<i32> {
    Ok(i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap()))
}

/// TrackingRenderer.dll 10.1 的 CoTextMarkerSymbol 类。
pub const CO_TEXT_MARKER_SYMBOL_CLASS_ID: [u8; 16] = [
    0x5d, 0x12, 0x74, 0x2b, 0x1b, 0x5c, 0xbd, 0x4d, 0x96, 0x7a, 0x74, 0x12, 0xdf, 0xff, 0x1f, 0x09,
];

/// DisplayRepresentation.dll 的 SymbolMimic。
pub const SYMBOL_MIMIC_CLASS_ID: [u8; 16] = [
    0x86, 0x47, 0x28, 0xec, 0x94, 0xa3, 0xe9, 0x44, 0x94, 0xaa, 0xaa, 0x05, 0x83, 0x07, 0x47, 0xe2,
];

/// 符号体读取的停止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolStop10_1 {
    /// 本体内某槽位出现未闭合的新对象类（游标已由槽位读取器回退到该槽位
    /// 起点，槽位及其后的本体字段未消费）。
    Slot {
        kind: DisplaySlotKind10_1,
        class_id: [u8; 16],
        key: u32,
    },
    /// 嵌套符号体内出现停止（游标停在内层停止点；内层停止原因见嵌套体
    /// 自身的 `stop` 字段，逐层可查）。
    NestedIncomplete { class_id: [u8; 16], key: u32 },
}

/// IFontDisp 类槽位条目（StdFont 分派形态；CharacterMarkerSymbol 字体槽 v≤3
/// / v>3 重写门共用）。
///
/// 接线轮起 StdFont 新对象（`{0BE35203-…}`，OLE oleaut32 系统类）经
/// [`read_std_font_body_10_1`] 整体解析（体不含嵌套对象条目、无停止点；体
/// 自身错误上抛即宿主符号体整体失败，与 TextSymbol 字体槽语义一致）；其余
/// 实现类新对象维持停止回退（游标停在槽位起点、键不登记）。证据：
/// docs/arcmap-10.1-ole-stdfont.md「接线建议」2（样本 16 处「ESRI Default
/// Marker」StdFont 位于本槽语境）。
#[derive(Debug, Clone, PartialEq)]
pub enum StdFontSlot10_1 {
    /// 16 字节全零类标识：空引用。
    Null,
    /// 键已见：回引条目，无对象体。类标识原样保留、不校验。
    BackReference { class_id: [u8; 16], key: u32 },
    /// 新 StdFont 对象（类标识经 [`STDFONT_CLASS_ID`] 校验）：已解析体。
    StdFont(Box<StdFontBody10_1>),
}

/// 读取一个 IFontDisp 类槽位（StdFont 分派形态），返回 `(槽位, 停止)`。
///
/// StdFont 新对象整体解析；其余实现类新对象 = 停止点（回退语义与
/// [`read_unclosed_slot_10_1`] 相同）。
fn read_std_font_slot_10_1(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    staged: &mut RefTable10_1,
    kind: DisplaySlotKind10_1,
) -> io::Result<(Option<StdFontSlot10_1>, Option<SymbolStop10_1>)> {
    let origin = trial.clone();
    let saved = staged.clone();
    let mut forward = trial.clone();
    let entry = read_object_entry_10_1(&mut forward, staged)?;
    match entry {
        ObjectEntry10_1::Null => {
            *trial = forward;
            Ok((Some(StdFontSlot10_1::Null), None))
        }
        ObjectEntry10_1::BackReference { class_id, key } => {
            *trial = forward;
            Ok((Some(StdFontSlot10_1::BackReference { class_id, key }), None))
        }
        ObjectEntry10_1::NewObject { class_id, key: _ } if class_id == STDFONT_CLASS_ID => {
            // 键已由条目分类按「登记先于持久化」语义登记进 staged；体无停
            // 止点，完整成功才提交——失败上抛时本函数不回写 trial/staged，
            // 由宿主体读取器的外层 trial 语义保证整体不提交。max_bytes 约
            // 束 StdFont 名字声明长度（`read_std_font_body_10_1` 契约）。
            let body = read_std_font_body_10_1(&mut forward, max_bytes)?;
            *trial = forward;
            Ok((Some(StdFontSlot10_1::StdFont(Box::new(body))), None))
        }
        ObjectEntry10_1::NewObject { class_id, key } => {
            *trial = origin;
            *staged = saved;
            Ok((
                None,
                Some(SymbolStop10_1::Slot {
                    kind,
                    class_id,
                    key,
                }),
            ))
        }
    }
}

/// 读取流内 int32 循环长度并以 `max_bytes` 设上限（读取器自身限额，非原生
/// 限制；原生按流失败自然终止，限额同时约束预分配）。负值位模式一并拒绝
/// （较原生更严，长度非负）。
fn read_loop_count_10_1(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    what: &str,
    entry_offset: usize,
) -> io::Result<u32> {
    let raw = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    if raw < 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!("{what} 对象体 offset 0x{entry_offset:x}: 循环长度 {raw} 为负值位模式"),
        ));
    }
    let count = raw as u32;
    if count as usize > max_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "{what} 对象体 offset 0x{entry_offset:x}: 循环长度 {count} 超过 \
                 读取器 max_bytes 限额 {max_bytes}（读取器自身限额，非原生限制）"
            ),
        ));
    }
    Ok(count)
}

/// 读取 count × int32（循环长度已由 [`read_loop_count_10_1`] 验证）。
fn read_i32_vec(trial: &mut Reader<'_>, count: u32) -> io::Result<Vec<i32>> {
    let mut values = Vec::with_capacity((count as usize).min(4096));
    for _ in 0..count {
        values.push(read_i32_le(trial)?);
    }
    Ok(values)
}

/// 读取 count × String（循环长度已验证；每串声明长度受 `max_bytes` 约束）。
fn read_string_vec(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    count: u32,
) -> io::Result<Vec<String>> {
    let mut values = Vec::with_capacity((count as usize).min(4096));
    for _ in 0..count {
        values.push(read_string_10_1(trial, max_bytes)?);
    }
    Ok(values)
}

/// 读取 PictureMarker 的位图块尺寸（int32；负值与超过 `max_bytes` 的尺寸
/// 拒绝——读取器自身限额，非原生限制）。
fn read_blob_size(
    trial: &mut Reader<'_>,
    max_bytes: usize,
    entry_offset: usize,
) -> io::Result<u32> {
    let raw = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    if raw < 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "PictureMarkerSymbol 对象体 offset 0x{entry_offset:x}: 位图尺寸 {raw} 为负值位模式"
            ),
        ));
    }
    let size = raw as u32;
    if size as usize > max_bytes {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            format!(
                "PictureMarkerSymbol 对象体 offset 0x{entry_offset:x}: 位图尺寸 {size} \
                 超过读取器 max_bytes 限额 {max_bytes}（读取器自身限额，非原生限制）"
            ),
        ));
    }
    Ok(size)
}

/// 读取位图块数据：size==0 时无流内字节（`None`）；size>0 时消费 size 字节
/// 原样保留（截断报错）。
fn read_blob_data(trial: &mut Reader<'_>, size: u32) -> io::Result<Option<Vec<u8>>> {
    if size == 0 {
        return Ok(None);
    }
    let data = trial.read_bytes(size as usize)?.to_vec();
    Ok(Some(data))
}
