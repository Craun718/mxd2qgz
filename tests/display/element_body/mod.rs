//! 10.1 元素类对象体（TextElement/MarkerElement/LineElement/TextSymbol）与
//! ElementProperties 共同前缀读取器的单元测试。
//!
//! 合成输入的字段序按 `docs/arcmap-10.1-element-bodies.md` 的反编译证据构造；
//! TextElement 全链（含 TextSymbol 到 ISymbol #2 停止点）另经仓库参考样本
//! /Maps 流首例（键 1613 @`0x18551`）逐字节对位复核（研究文档「样本对位」
//! 节，手工复核，非测试依赖）。仅验证读取器自身契约，不代表 MXD 格式规则已
//! 验证，未经目标软件人工检查。

mod common;
mod part01;
mod part02;
