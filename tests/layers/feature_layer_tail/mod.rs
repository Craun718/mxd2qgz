//! `feature_layer_tail`（FeatureLayer 尾段链第一环）严格读取器的合成输入测试。
//!
//! 原生证据见 `docs/arcmap-10.1-featurelayer-tail.md`：五个类（SimpleRenderer
//! /SimpleMarkerSymbol/RgbColor/LegendGroup/LegendClass）的字段序来自 10.1
//! 原生 DLL 反编译，样本 `0x3ed..0x602` 对位为辅助观察。本文件全部使用合成
//! 输入，仅验证读取器自身契约（正常/异常/截断/事务性），不代表 MXD 格式已
//! 验证，未在目标软件中核对。

mod common;
mod part01;
mod part02;
mod tail_continuation;
