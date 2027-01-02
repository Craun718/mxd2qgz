//! `display_symbol`（DisplayCore.dll 简单线条/填充符号族）严格读取器的合成
//! 输入测试。
//!
//! 原生证据见 `docs/arcmap-10.1-display-tails.md`：五类符号的字段序来自
//! 10.1 原生 DLL 反编译，读写两侧对称闭合；仓库参考样本无这五类实例
//! （无字节佐证）。本文件全部使用合成输入，仅验证读取器自身契约（正常/
//! 异常/截断/事务性/嵌套深度），不代表 MXD 格式已验证，未在目标软件中
//! 核对。

mod common;
mod part01;
mod part02;
mod part03;
mod part04;
mod part05;
