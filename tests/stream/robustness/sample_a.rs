//! `sample` 的前半分支（由超限测试文件机械拆分而来，分支体未改）。

use super::common::*;

pub(super) fn sample_a(kind: ReaderKind) -> Option<Vec<u8>> {
    if !matches!(
        kind,
        ReaderKind::NativeString10_1
            | ReaderKind::NativeString10_8
            | ReaderKind::Layout10_1
            | ReaderKind::Layout10_8
            | ReaderKind::ArcMapHeader10_1
            | ReaderKind::MapsRoot10_8
            | ReaderKind::MapsRoot10_1
            | ReaderKind::MapPrefix10_1
            | ReaderKind::MapSuffix10_1
            | ReaderKind::LayerList10_1
            | ReaderKind::FgdbFeatureClassNameBody10_1
            | ReaderKind::FeatureLayerPrefix10_1
            | ReaderKind::FdoGraphicsLayerPrefix10_1
            | ReaderKind::GroupLayerPrefix10_1
            | ReaderKind::CompositeGraphicsPrefix10_1
            | ReaderKind::Envelope10_1
            | ReaderKind::ObjectHeader10_1
            | ReaderKind::ObjectHeader10_8
            | ReaderKind::ObjectEntry10_1
            | ReaderKind::SimpleRendererBody10_1
            | ReaderKind::ElementCollectionBody10_1
            | ReaderKind::FeatureDatasetNameBody10_1
            | ReaderKind::TopologyNameBody10_1
            | ReaderKind::FdoLegacyPrefix10_1
            | ReaderKind::AoiBookmark10_1
            | ReaderKind::FeatureBookmark10_1
            | ReaderKind::LegendPrefix10_1
            | ReaderKind::CoreColorBody10_1
            | ReaderKind::CmykColorBody10_1
            | ReaderKind::ColorSlot10_1
            | ReaderKind::SimpleLineSymbolBody10_1
            | ReaderKind::SimpleFillSymbolBody10_1
            | ReaderKind::MarkerLineSymbolBody10_1
            | ReaderKind::CartographicLineSymbolBody10_1
            | ReaderKind::HashLineSymbolBody10_1
            | ReaderKind::DisplaySymbolSlot10_1
            | ReaderKind::LegendClassFormatBody10_1
            | ReaderKind::HorizontalLegendItemBody10_1
            | ReaderKind::EditTemplateBody10_1
            | ReaderKind::VariantString10_8
            | ReaderKind::VariantFixed10_8
            | ReaderKind::FeatureLayerSuccessor10_1
            | ReaderKind::PropertySetBody10_1
            | ReaderKind::TextElementBody10_1
            | ReaderKind::MarkerElementBody10_1
            | ReaderKind::LineElementBody10_1
            | ReaderKind::RgbColorBody10_1
            | ReaderKind::SimpleMarkerSymbolBody10_1
            | ReaderKind::TextSymbolBody10_1
            | ReaderKind::AnnotatePropsBody10_1
            | ReaderKind::LabelEnginePropsBody10_1
            | ReaderKind::EditTemplateManagerBody10_1
            | ReaderKind::FeatureIdSetBody10_1
            | ReaderKind::TemplateBody10_1
            | ReaderKind::LineDecorationBody10_1
            | ReaderKind::SimpleLineDecorationElementBody10_1
            | ReaderKind::MultiLayerLineSymbolBody10_1
            | ReaderKind::MultiLayerMarkerSymbolBody10_1
            | ReaderKind::MultiLayerFillSymbolBody10_1
            | ReaderKind::CharacterMarkerSymbolBody10_1
            | ReaderKind::PictureMarkerSymbolBody10_1
            | ReaderKind::PictureLineSymbolBody10_1
            | ReaderKind::ArrowMarkerSymbolBody10_1
    ) {
        return None;
    }
    Some(match kind {
        ReaderKind::NativeString10_1 | ReaderKind::NativeString10_8 => encoded("地图😀"),
        ReaderKind::Layout10_1 | ReaderKind::Layout10_8 => {
            let mut bytes = encoded("10.1");
            bytes.extend(0x13_i16.to_le_bytes());
            bytes
        }
        ReaderKind::ArcMapHeader10_1 => {
            let mut bytes = encoded("10.1");
            bytes.extend(0x13_i16.to_le_bytes());
            bytes.extend(7_i32.to_le_bytes());
            bytes
        }
        ReaderKind::MapsRoot10_8 => {
            let mut bytes = 1_i32.to_le_bytes().to_vec();
            bytes.extend([0xa5_u8; 16]);
            bytes.extend(7_u32.to_le_bytes());
            bytes
        }
        ReaderKind::MapsRoot10_1 => {
            // 10.1 读侧在对象循环结束后还须读取 4 字节尾部值，合法样本必须
            // 包含它才能被完整消费。
            let mut bytes = 1_i32.to_le_bytes().to_vec();
            bytes.extend([0xa5_u8; 16]);
            bytes.extend(7_u32.to_le_bytes());
            bytes.extend(1_u32.to_le_bytes());
            bytes
        }
        ReaderKind::MapPrefix10_1 => {
            // 版本 51 + 两个名称 + 嵌套 PCS 头 + 保存版本 0 的最小 PCS 体
            // （仅版本 + WKT 分支），全部被读取器完整消费。
            let mut bytes = 51_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("新建数据框"));
            bytes.extend(encoded(""));
            bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
            bytes.extend(0x1e_u32.to_le_bytes());
            let wkt = b"PROJCS[\"x\"]";
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend((wkt.len() as u32).to_le_bytes());
            bytes.extend(wkt);
            bytes
        }
        ReaderKind::MapSuffix10_1 => {
            // 版本 51 + 双名称 + 空间参考空标记 + 图层列表（计数 0 + 活动索引
            // -1）+ 空标记基本图形层 + MapSurround 计数 0 + WKSEnvelope + 两个
            // int32 + 空标记 IEnvelope + 书签计数 0：后缀在 AfterBookmarks
            // 停止且无剩余字节。
            let mut bytes = 51_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("框"));
            bytes.extend(encoded(""));
            bytes.extend([0_u8; 16]); // 空间参考：空标记
            bytes.extend(0_i32.to_le_bytes()); // 图层列表计数 0
            bytes.extend((-1_i32).to_le_bytes()); // 活动图层索引
            bytes.extend([0_u8; 16]); // 基本图形层：空标记
            bytes.extend(0_i32.to_le_bytes()); // MapSurround 计数
            for value in [1.0_f64, 2.0, 3.0, 4.0] {
                bytes.extend(value.to_le_bytes()); // WKSEnvelope
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend([0_u8; 16]); // IEnvelope：空标记
            bytes.extend(0_i32.to_le_bytes()); // 书签计数
            bytes
        }
        ReaderKind::LayerList10_1 => {
            // 计数 1 + 标志 2 前缀 [A=20][B=0] + 新对象头（未知类，A 推定跳过
            // 0 字节）+ 活动索引：无停止点，完整消费。
            let mut bytes = 1_i32.to_le_bytes().to_vec();
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(20_u32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes.extend([0xa5_u8; 16]);
            bytes.extend(7_u32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes()); // 活动图层索引
            bytes
        }
        ReaderKind::FgdbFeatureClassNameBody10_1 => {
            // 包装版本、原样 short，再直接跟内嵌 FeatureClassName 体，无第二对象头。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0x1234_u16.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            for _ in 0..4 {
                bytes.extend(encoded(""));
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::FeatureLayerPrefix10_1 => {
            // 版本 34 + 双名称 + 可见性 0xFFFF + 两个未知 short + 空标记数据源
            // + 空标记渲染器 + +0x144 原样 GUID + 最小后继段（IHyperlink 计数
            // 0 + IColor 空标记 + 空串 ×2 + int32 + FieldInfo 计数 0）：
            // Successor(FieldInfoLoopCompleted) 停止且无剩余字节。
            let mut bytes = 34_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("层"));
            bytes.extend(encoded(""));
            bytes.extend(0xFFFF_u16.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 16]); // 数据源：空标记
            bytes.extend([0_u8; 16]); // 渲染器：空标记
            bytes.extend([0x5A; 16]); // +0x144 GUID
            bytes.extend(encoded("")); // +0x154 空串（语义未定）
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes()); // IHyperlink 计数 0
            bytes.extend([0_u8; 16]); // IColor：空标记
            bytes.extend(encoded(""));
            bytes.extend(encoded(""));
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes()); // FieldInfo 计数 0
            bytes
        }
        ReaderKind::FdoGraphicsLayerPrefix10_1 => {
            // 版本 11 + int32 + short + 关联 FeatureLayer（头 + 前缀体，其数据
            // 源与渲染器均为空标记、含 GUID）：AssociatedLayerBodyStopped 停止
            // 且无剩余字节。
            let mut layer = 34_u16.to_le_bytes().to_vec();
            layer.extend(encoded("注记"));
            layer.extend(encoded(""));
            layer.extend(0xFFFF_u16.to_le_bytes());
            layer.extend(0_u16.to_le_bytes());
            layer.extend(0_u16.to_le_bytes());
            layer.extend([0_u8; 16]); // 数据源：空标记
            layer.extend([0_u8; 16]); // 渲染器：空标记
            layer.extend([0x5A; 16]); // GUID
            layer.extend(encoded("")); // +0x154 空串（语义未定）
            layer.extend(0_f64.to_le_bytes());
            layer.extend(0_f64.to_le_bytes());
            layer.extend(0_i16.to_le_bytes());
            layer.extend(0_i32.to_le_bytes()); // IHyperlink 计数 0
            layer.extend([0_u8; 16]); // IColor：空标记
            layer.extend(encoded(""));
            layer.extend(encoded(""));
            layer.extend(0_i32.to_le_bytes());
            layer.extend(0_i32.to_le_bytes()); // FieldInfo 计数 0
            let mut bytes = 11_u16.to_le_bytes().to_vec();
            bytes.extend(3_i32.to_le_bytes());
            bytes.extend(0xFFFF_u16.to_le_bytes());
            bytes.extend(mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID);
            bytes.extend(32_u32.to_le_bytes());
            bytes.extend(&layer);
            bytes
        }
        ReaderKind::GroupLayerPrefix10_1 => {
            // 版本 4：名称 + short ×3 + double ×2 + 子图层计数 0 + 可见性
            // 0xFFFF + 空标记嵌套对象（版本 >2）+ >=4 的 double → 版本 <5 无
            // ExtensionHelper，尾段停止点恰在样本末尾。
            let mut bytes = 4_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("组"));
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes()); // 子图层计数 0
            bytes.extend(0xFFFF_u16.to_le_bytes()); // 可见性 VARIANT_TRUE
            bytes.extend([0_u8; 16]); // 嵌套对象：空标记
            bytes.extend(9.0_f64.to_le_bytes()); // >=4 的 double
            bytes
        }
        ReaderKind::CompositeGraphicsPrefix10_1 => {
            // 版本 6：元素组计数 0 + 名称 + short ×3 + double ×2 + int32 ×3 +
            // 空标记嵌套对象 + 版本 >1 的 double+int32 + 子图层计数 0 +
            // 循环后尾段（int32、两个空对象槽、空字符串、两个 double）。
            let mut bytes = 6_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes()); // 元素组计数 0
            bytes.extend(encoded("G"));
            bytes.extend(0xffff_u16.to_le_bytes());
            bytes.extend(0xffff_u16.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(3_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend([0_u8; 16]); // 嵌套对象：空标记
            bytes.extend(0_f64.to_le_bytes()); // 版本 >1：double
            bytes.extend(0_i32.to_le_bytes()); // 版本 >1：int32
            bytes.extend(0_i32.to_le_bytes()); // 子图层计数 0
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend([0_u8; 32]);
            bytes.extend(encoded(""));
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::Envelope10_1 => {
            // 版本 3：4 double + int32 0（无 Z/M 追加段）+ 空标记空间参考。
            let mut bytes = 3_u16.to_le_bytes().to_vec();
            for value in [1.0_f64, 2.0, 3.0, 4.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend(0_u32.to_le_bytes());
            bytes.extend([0_u8; 16]); // 空间参考：空标记
            bytes
        }
        ReaderKind::ObjectHeader10_1 | ReaderKind::ObjectHeader10_8 => {
            let mut bytes = vec![0xa5_u8; 16];
            bytes.extend(7_u32.to_le_bytes());
            bytes
        }
        ReaderKind::ObjectEntry10_1 => {
            let mut bytes = vec![0xa5_u8; 16];
            bytes.extend(7_u32.to_le_bytes());
            bytes
        }
        ReaderKind::SimpleRendererBody10_1 => {
            // 版本 1 最小体：三槽位空标记 + short + 双空串 + int32（版本 ≤2
            // 无 RotationRenderer/SizeRenderer 尾段）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]); // ISymbol 槽：空标记
            bytes.extend([0_u8; 16]); // ILegendGroup 槽：空标记
            bytes.extend([0_u8; 16]); // ILegendItem 槽：空标记
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(encoded(""));
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(encoded(""));
            bytes
        }
        ReaderKind::ElementCollectionBody10_1 => {
            // 版本 4 + 计数 0（样本 FDO 槽位键 86 的 6 字节形态）。
            let mut bytes = 4_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::FeatureDatasetNameBody10_1 => {
            // 版本 1 + 四空串 + 标志 0 + IWorkspaceName 槽的 WorkspaceName 新
            // 对象（头 + 版本 1 体：三空串 + 空 IPropertySet + 标志 0 + int32）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            for _ in 0..4 {
                bytes.extend(encoded(""));
            }
            bytes.push(0); // 标志 0：无工厂 CLSID 段
            bytes.extend(mxd2qgz::layers::feature_layer::WORKSPACE_NAME_CLASS_ID);
            bytes.extend(60_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes()); // WS 版本
            for _ in 0..3 {
                bytes.extend(encoded(""));
            }
            bytes.extend([0_u8; 16]); // IPropertySet：空标记
            bytes.push(0); // 工厂标志 0
            bytes.extend(0_i32.to_le_bytes()); // 尾随 int32
            bytes
        }
        ReaderKind::TopologyNameBody10_1 => {
            // 版本 1 + 两空串 + IDatasetName 槽空标记。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded(""));
            bytes.extend(encoded(""));
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::FdoLegacyPrefix10_1 => {
            // 版本 0：旧加载器字段 1-11（版本 ≥2/≥3 的字段无门），四个接口槽
            // 均空标记，收尾即旧体完整终结。
            let mut bytes = 0_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("")); // String
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            for _ in 0..4 {
                bytes.extend([0_u8; 16]); // ILayer/ISR/IEC2/IName 槽：空标记
            }
            bytes
        }
        ReaderKind::AoiBookmark10_1 => {
            // 版本 1 + 空 IEnvelope + 空名称。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded(""));
            bytes
        }
        ReaderKind::FeatureBookmark10_1 => {
            // 版本 1 + int32 + 空 IName + 名称。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded(""));
            bytes
        }
        ReaderKind::LegendPrefix10_1 => {
            // Legend 版本 1 + 共同前缀版本 1（版本 short + 空名称 + 关联地图
            // 空标记）：ILegendFormat 空标记 + 空标题 + 版本 1 旧遗留 double
            // ×2 + short ×4 + ILegendItem 计数 0；版本 <3/4/5 的尾段无门。
            let mut bytes = 1_u16.to_le_bytes().to_vec(); // Legend 版本
            bytes.extend(1_u16.to_le_bytes()); // 共同前缀版本
            bytes.extend(encoded("")); // 名称
            bytes.extend([0_u8; 16]); // 关联地图：空标记
            bytes.extend([0_u8; 16]); // ILegendFormat：空标记
            bytes.extend(encoded("")); // 标题
            bytes.extend(0_f64.to_le_bytes()); // 版本 1 旧遗留段
            bytes.extend(0_f64.to_le_bytes());
            for _ in 0..4 {
                bytes.extend(0_u16.to_le_bytes()); // short ×3 + 集合接口 short
            }
            bytes.extend(0_i32.to_le_bytes()); // ILegendItem 计数 0
            bytes
        }
        ReaderKind::CoreColorBody10_1 => {
            // 共享 Color 核心（版本 1/1，flag==0）：short ×2 + byte +
            // double ×3 + byte ×2。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(1_u16.to_le_bytes());
            bytes.push(0);
            for value in [1.0_f64, 2.0, 3.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(0);
            bytes.push(0xFF);
            bytes
        }
        ReaderKind::CmykColorBody10_1 => {
            // CmykColor 版本 4（无串分支）：short + byte ×2 + int32 + byte ×2。
            let mut bytes = 4_u16.to_le_bytes().to_vec();
            bytes.push(0);
            bytes.push(0);
            bytes.extend(0x1234_5678_u32.to_le_bytes());
            bytes.push(0x21);
            bytes.push(0x43);
            bytes
        }
        ReaderKind::ColorSlot10_1 => {
            // 颜色槽位：RgbColor 新对象（头 + 版本 1 体，flag==0）。
            let mut bytes = RGB_COLOR_CLASS_ID.to_vec();
            bytes.extend(37_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.push(0);
            for value in [1.0_f64, 2.0, 3.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(0);
            bytes.push(0xFF);
            bytes
        }
        ReaderKind::SimpleLineSymbolBody10_1 => {
            // SimpleLineSymbol 版本 1：空颜色槽 + double + int32 ×3。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]); // IColor：空标记
            bytes.extend(2.0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::SimpleFillSymbolBody10_1 => {
            // SimpleFillSymbol 版本 1：轮廓与填充色槽空标记 + int32 ×3。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]); // ISymbol：空标记
            bytes.extend([0_u8; 16]); // IColor：空标记
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::MarkerLineSymbolBody10_1 => {
            // MarkerLineSymbol 版本 2：byte + double + 三槽空标记 + int32 ×2
            // + byte + double + 尾段 int32 ×2 + double。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.push(0);
            bytes.extend(1.0_f64.to_le_bytes());
            for _ in 0..3 {
                bytes.extend([0_u8; 16]); // IMarkerSymbol/ITemplate/ILineDecoration：空标记
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.push(0);
            bytes.extend(0.0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::CartographicLineSymbolBody10_1 => {
            // CartographicLineSymbol 版本 1：int32 ×2 + double + byte +
            // double + 颜色槽与两候选槽空标记 + int32 ×2 + byte + double ×2。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.push(0);
            bytes.extend(2.0_f64.to_le_bytes());
            for _ in 0..3 {
                bytes.extend([0_u8; 16]); // IColor/ITemplate/ILineDecoration：空标记
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.push(0);
            bytes.extend(0.0_f64.to_le_bytes());
            bytes.extend(0.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::HashLineSymbolBody10_1 => {
            // HashLineSymbol 版本 1：double + int32 ×2 + double + byte +
            // double + 四槽空标记 + int32 ×2 + byte + double ×2。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes.push(0);
            bytes.extend(3.0_f64.to_le_bytes());
            for _ in 0..4 {
                bytes.extend([0_u8; 16]); // ISymbol/IColor/ITemplate/ILineDecoration：空标记
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.push(0);
            bytes.extend(0.0_f64.to_le_bytes());
            bytes.extend(0.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::DisplaySymbolSlot10_1 => {
            // 符号槽位：SimpleMarkerSymbol 新对象（头 + 版本 1 最小体：双
            // 颜色槽空标记 + 标量段）。
            let mut bytes = SIMPLE_MARKER_SYMBOL_CLASS_ID.to_vec();
            bytes.extend(36_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend([0_u8; 16]); // 主色：空标记
            bytes.extend(6.0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(13_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            for value in [0.0_f64; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(1);
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]); // 轮廓色：空标记
            bytes
        }
        ReaderKind::LegendClassFormatBody10_1 => {
            // 版本 2 + 四个对象槽全空标记 + double ×2（版本 >1 段）。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            for _ in 0..4 {
                bytes.extend([0_u8; 16]);
            }
            bytes.extend(1.5_f64.to_le_bytes());
            bytes.extend((-2.5_f64).to_le_bytes());
            bytes
        }
        ReaderKind::HorizontalLegendItemBody10_1 => {
            // 条目版本 1 + int32 + 基类版本 3 + ILayer 空标记 + short ×4 +
            // ITextSymbol 空标记 + int32 + short + ITextSymbol 空标记 +
            // ILegendClassFormat 空标记 + short ×2 + ≥2 组（short、short、
            // String、String、short）+ INumberFormat 空标记（对象槽全空标记，
            // 与集中清单的空登记表相容）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0x0102_0304_u32.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend([0_u8; 16]); // ILayer
            for value in [1_u16, 2, 3, 4] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // ITextSymbol
            bytes.extend(7_i32.to_le_bytes());
            bytes.extend(8_u16.to_le_bytes());
            bytes.extend([0_u8; 16]); // ITextSymbol
            bytes.extend([0_u8; 16]); // ILegendClassFormat
            bytes.extend(9_u16.to_le_bytes());
            bytes.extend(10_u16.to_le_bytes());
            bytes.extend(11_u16.to_le_bytes());
            bytes.extend(12_u16.to_le_bytes());
            bytes.extend(encoded(" ("));
            bytes.extend(encoded(")"));
            bytes.extend(13_u16.to_le_bytes());
            bytes.extend([0_u8; 16]); // INumberFormat
            bytes
        }
        ReaderKind::EditTemplateBody10_1 => {
            // 版本 2 + 双名称 + 16 字节 GUID + 计数 1 的 [String 键][Variant
            // BSTR 值] + 版本 ≥2 的第三 String。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("模板"));
            bytes.extend(encoded(""));
            bytes.extend([0x5A; 16]);
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(encoded("字段"));
            bytes.extend(8_u16.to_le_bytes());
            bytes.extend(encoded("默认"));
            bytes.extend(encoded("点"));
            bytes
        }
        ReaderKind::VariantString10_8 => value_bytes(8, &bstr_payload_bytes("地图")),
        ReaderKind::VariantFixed10_8 => value_bytes(5, &[0; 8]),
        ReaderKind::FeatureLayerSuccessor10_1 => {
            // 样本形态的最小后继段：标量段 + IHyperlink 计数 0 + IColor 空标
            // 记 + 空串 ×2 + int32 + FieldInfo 计数 1（条目名 + FieldInfo 新
            // 对象：版本 4 体含 NumericFormat 新对象嵌套）；循环完整消费。
            let mut bytes = encoded("BSM"); // +0x154
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes()); // IHyperlink 计数 0
            bytes.extend([0_u8; 16]); // IColor：空标记
            bytes.extend(encoded(""));
            bytes.extend(encoded(""));
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes()); // FieldInfo 计数 1
            bytes.extend(encoded("OBJECTID")); // 条目名（版本 34 > 5）
            bytes.extend(mxd2qgz::layers::feature_layer_tail::FIELD_INFO_CLASS_ID);
            bytes.extend(41_u32.to_le_bytes());
            bytes.extend(4_u16.to_le_bytes()); // FI 版本
            bytes.extend(0xFFFF_u16.to_le_bytes()); // -0x16
            bytes.extend(0_u16.to_le_bytes()); // -0x14（版本 >1）
            bytes.extend(encoded("OBJECTID")); // 别名
            bytes.extend(mxd2qgz::layers::feature_layer_tail::NUMERIC_FORMAT_CLASS_ID);
            bytes.extend(42_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes()); // NF 版本
            for value in [0_i32, 0, 0, 12] {
                bytes.extend(value.to_le_bytes()); // NF int32 ×4
            }
            for value in [0_i16; 3] {
                bytes.extend(value.to_le_bytes()); // NF short ×3
            }
            bytes.extend((-1_i16).to_le_bytes()); // -0x18（版本 >2）
            bytes.extend((-1_i32).to_le_bytes()); // -0x1c
            bytes.extend(0_i16.to_le_bytes()); // -0x8（版本 >3）
            bytes.extend(0_i16.to_le_bytes()); // -0x6
            bytes
        }
        ReaderKind::PropertySetBody10_1 => {
            // 样本实例 1 的体形态（键 1547 @/Maps 0x147f9）：版本 1 + 计数 1
            // + 键 "DATABASE" + VT_BSTR 路径值。样本对位见研究文档。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(encoded("DATABASE"));
            bytes.extend(value_bytes(8, &encoded("D:\\g")));
            bytes
        }
        ReaderKind::TextElementBody10_1 => {
            // 样本 TextElement 体形态（键 1613 @/Maps 0x18551）：版本 8 + EP
            // 前缀（版本 6）+ 文本 + 布尔 + TextSymbol 新对象（版本 4，双
            // RgbColor）+ ……到 ISymbol #2 空标记为止（后续槽位留空标记使读取
            // 完整消费，见 element_body 测试的停止点形态）。
            let mut bytes = 8_u16.to_le_bytes().to_vec();
            bytes.extend(6_u16.to_le_bytes());
            bytes.extend(encoded(""));
            bytes.extend(encoded("文本"));
            bytes.extend(value_bytes(0, &[]));
            bytes.extend(0xffff_u16.to_le_bytes());
            bytes.extend(5393_f64.to_le_bytes());
            bytes.extend(6_i32.to_le_bytes());
            bytes.extend(encoded("T35"));
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(TEXT_SYMBOL_CLASS_ID);
            bytes.extend(1614_u32.to_le_bytes());
            bytes.extend(4_u16.to_le_bytes());
            bytes.extend(RGB_COLOR_CLASS_ID);
            bytes.extend(1615_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.push(0);
            for value in [1.0_f64; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(0);
            bytes.push(0);
            bytes.extend((-1_i32).to_le_bytes());
            bytes.extend(3_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.push(0);
            bytes.push(0);
            for value in [0.0_f64; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend(13_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(RGB_COLOR_CLASS_ID);
            bytes.extend(1616_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.push(0);
            for value in [0.0_f64; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(0);
            bytes.push(0);
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(100_f64.to_le_bytes());
            bytes.extend(100_f64.to_le_bytes());
            bytes.push(1);
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(90_f64.to_le_bytes());
            bytes.push(1);
            bytes.extend(TEXT_SYMBOL_CLASS_ID);
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded("T35"));
            bytes.extend(8_f64.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(1.5_f64.to_le_bytes());
            bytes.extend([0_u8; 16]); // ISymbol #2 空标记
            bytes.extend([0_u8; 16]); // IFontDisp 空标记
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(TEXT_SYMBOL_CLASS_ID);
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend([0_u8; 16]); // IGeometry 空标记
            bytes.extend((-1_i32).to_le_bytes());
            bytes.extend((-1_i32).to_le_bytes());
            bytes
        }
        ReaderKind::MarkerElementBody10_1 => {
            // 版本 3：EP 前缀 + 符号/几何空标记 + int32 + 32 字节。
            let mut bytes = 3_u16.to_le_bytes().to_vec();
            bytes.extend(6_u16.to_le_bytes());
            bytes.extend(encoded(""));
            bytes.extend(encoded("文本"));
            bytes.extend(value_bytes(0, &[]));
            bytes.extend(0xffff_u16.to_le_bytes());
            bytes.extend(5393_f64.to_le_bytes());
            bytes.extend(6_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(5_i32.to_le_bytes());
            bytes.extend([0xa5_u8; 32]);
            bytes
        }
        ReaderKind::LineElementBody10_1 => {
            // 版本 3：EP 前缀 + 符号/几何空标记 + int32 + int16。
            let mut bytes = 3_u16.to_le_bytes().to_vec();
            bytes.extend(6_u16.to_le_bytes());
            bytes.extend(encoded(""));
            bytes.extend(encoded("文本"));
            bytes.extend(value_bytes(0, &[]));
            bytes.extend(0xffff_u16.to_le_bytes());
            bytes.extend(5393_f64.to_le_bytes());
            bytes.extend(6_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(5_i32.to_le_bytes());
            bytes.extend(7_u16.to_le_bytes());
            bytes
        }
        ReaderKind::RgbColorBody10_1 => {
            // RgbColor 版本 1/1（flag==0，样本三实例同构）：short ×2 + byte +
            // double ×3 + byte ×2。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(1_u16.to_le_bytes());
            bytes.push(0);
            for value in [1.0_f64, 2.0, 3.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(0);
            bytes.push(0xFF);
            bytes
        }
        ReaderKind::SimpleMarkerSymbolBody10_1 => {
            // SMS 版本 1 最小体（接线轮移入 display_symbol）：双 IColor 空标
            // 记 + 标量段（颜色槽经五类颜色分派，空标记不消耗深度）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]); // 主色：空标记
            bytes.extend(6.0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(13_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            for value in [0.0_f64; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(1);
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]); // 轮廓色：空标记
            bytes
        }
        ReaderKind::TextSymbolBody10_1 => {
            // TextSymbol 版本 4（样本 TextElement 符号槽的流内类，接线轮符号
            // 槽 #2 经对象层符号分派）：双 RgbColor 新对象 + 全部标量组 +
            // 原样 GUID + 双空标记 + 串 + 标量组 + SimpleFillSymbol 新对象
            // （#2 分派）+ IFontDisp 空标记 + 版本门尾段。
            let rgb = |key: u32| {
                let mut bytes = RGB_COLOR_CLASS_ID.to_vec();
                bytes.extend(key.to_le_bytes());
                bytes.extend(1_u16.to_le_bytes());
                bytes.extend(1_u16.to_le_bytes());
                bytes.push(0);
                for value in [0.0_f64; 3] {
                    bytes.extend(value.to_le_bytes());
                }
                bytes.push(0);
                bytes.push(0);
                bytes
            };
            let mut bytes = 4_u16.to_le_bytes().to_vec();
            bytes.extend(&rgb(1615)); // IColor #1
            bytes.extend((-1_i32).to_le_bytes());
            bytes.extend(3_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.push(0);
            bytes.push(0);
            for value in [0.0_f64; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend(13_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(&rgb(1616)); // IColor #2
            for value in [0.0_f64; 2] {
                bytes.extend(value.to_le_bytes());
            }
            for value in [0_i32; 2] {
                bytes.extend(value.to_le_bytes());
            }
            for value in [0.0_f64; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.push(1);
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(90_f64.to_le_bytes());
            bytes.push(1);
            bytes.extend(TEXT_SYMBOL_CLASS_ID); // 原样 GUID
            bytes.extend([0_u8; 16]); // ITextPath
            bytes.extend([0_u8; 16]); // ISymbol #1
            bytes.extend(encoded("T35"));
            bytes.extend(8_f64.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(1.5_f64.to_le_bytes());
            // ISymbol #2：SimpleFillSymbol 新对象（体：轮廓空标记 + 填充色
            // 空标记 + int32 ×3）。
            bytes.extend(mxd2qgz::objects::display_symbol::SIMPLE_FILL_SYMBOL_CLASS_ID);
            bytes.extend(1593_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            for value in [0_i32; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // IFontDisp
            bytes.extend(1_u16.to_le_bytes()); // 版本 >1
            bytes.extend(TEXT_SYMBOL_CLASS_ID); // 版本 ≥3 GUID
            bytes.extend(1_u16.to_le_bytes()); // 版本 ≥4
            bytes
        }
        // —— A 轮：标注环三体 + FeatureIDSet 体（计数 0 最小合法形态）——
        ReaderKind::AnnotatePropsBody10_1 => {
            // 版本 2 + 计数 0 + 尾 int32。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::LabelEnginePropsBody10_1 => lelp_body_v7_sample(),
        ReaderKind::EditTemplateManagerBody10_1 => {
            // 版本 2 + 计数 0 + 版本 ≥2 尾字节。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.push(0);
            bytes
        }
        ReaderKind::FeatureIdSetBody10_1 => {
            // 版本 1 + 计数 0。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        // —— B 轮：符号族第二轮直读入口（最小合法形态，全部完整消费）——
        ReaderKind::TemplateBody10_1 => {
            // 版本 1 + double 间隔 + 计数 0。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(2.5_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::LineDecorationBody10_1 => {
            // 版本 1 + 元素计数 0。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::SimpleLineDecorationElementBody10_1 => {
            // 版本 1 + byte ×3 + short + ISymbol 空标记 + 位置计数 0。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([1_u8, 0, 1]);
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::MultiLayerLineSymbolBody10_1 => {
            // 版本 1：标量 + 层计数 0 + 数组计数 0 ×2；版本 <2 无串段。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::MultiLayerMarkerSymbolBody10_1 => {
            // 版本 1：标量 + 颜色/符号空标记 + 层计数 0 + 数组 0 ×2；无背景
            // 槽（v≥2）与串段（v≥3）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            for _ in 0..4 {
                bytes.extend(0_f64.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // IColor
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]); // ISymbol
            // 层计数 0：同时界定 ⑭⑮ 两个 int32 数组（无独立计数）。
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::MultiLayerFillSymbolBody10_1 => {
            // 版本 1：标量 + 颜色空标记 + 层计数 0 + 数组 0 ×2；版本 <2 无串。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            // 层计数 0：同时界定 ⑦⑧ 两个 int32 数组（无独立计数）。
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::CharacterMarkerSymbolBody10_1 => {
            // 版本 1：颜色空标记 + 标量 + v<3 的 IFontDisp 对象槽（空标记）；
            // v>1 的 short 与 v≥3 描述符、v>3 第二槽均不出现。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes.extend(0_i32.to_le_bytes());
            for _ in 0..6 {
                bytes.extend(0_f64.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // v<3 IFontDisp 槽
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::PictureMarkerSymbolBody10_1 => {
            // 版本 9 类型 2 且 N=0（无流内位图字节）+ 共享尾段。
            let mut bytes = 9_u16.to_le_bytes().to_vec();
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes()); // N=0
            for _ in 0..3 {
                bytes.extend([0_u8; 16]); // IColor ×3
            }
            for _ in 0..6 {
                bytes.extend(0_f64.to_le_bytes());
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.push(1);
            bytes.extend(0_i16.to_le_bytes());
            for _ in 0..3 {
                bytes.extend(0_i16.to_le_bytes());
            }
            bytes
        }
        ReaderKind::PictureLineSymbolBody10_1 => {
            // 版本 1 + byte + double ×2 + IPictureFillSymbol 空标记。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.push(1);
            bytes.extend(2.0_f64.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::ArrowMarkerSymbolBody10_1 => {
            // 版本 1：颜色空标记 + 标量（v>1 无尾 short）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            for _ in 0..3 {
                bytes.extend(0_f64.to_le_bytes());
            }
            for _ in 0..3 {
                bytes.extend(0_i32.to_le_bytes());
            }
            for _ in 0..2 {
                bytes.extend(0_f64.to_le_bytes());
            }
            bytes
        }
        _ => unreachable!("分支守卫与模式列表不一致"),
    })
}
