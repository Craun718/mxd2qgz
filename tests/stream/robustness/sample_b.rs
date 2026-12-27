//! `sample` 的后半分支（由超限测试文件机械拆分而来，分支体未改）。

use super::common::*;

pub(super) fn sample_b(kind: ReaderKind) -> Option<Vec<u8>> {
    if !matches!(
        kind,
        ReaderKind::LineFillSymbolBody10_1
            | ReaderKind::MarkerFillSymbolBody10_1
            | ReaderKind::GradientFillSymbolBody10_1
            | ReaderKind::DotDensityFillSymbolBody10_1
            | ReaderKind::SymbolSlotFull10_1
            | ReaderKind::PolylineBody10_1
            | ReaderKind::GeometryBodyOfClass10_1
            | ReaderKind::NumericFormatBody10_1
            | ReaderKind::PercentageFormatBody10_1
            | ReaderKind::FractionFormatBody10_1
            | ReaderKind::RateFormatBody10_1
            | ReaderKind::HyperlinkBody10_1
            | ReaderKind::StdFontBody10_1
            | ReaderKind::StdPictureBody10_1
            | ReaderKind::BolpBody10_1
            | ReaderKind::LineLabelPositionBody10_1
            | ReaderKind::LineLabelPlacementPrioritiesBody10_1
            | ReaderKind::PointPlacementPrioritiesBody10_1
            | ReaderKind::VbscriptEngineBody10_1
            | ReaderKind::UidBody10_1
            | ReaderKind::HotLinkExpressionPropsBody10_1
            | ReaderKind::DisplayExpressionPropsPrefix10_1
            | ReaderKind::PolygonBody10_1
            | ReaderKind::PointBody10_1
            | ReaderKind::MultipointBody10_1
            | ReaderKind::GeometryBody10_1
            | ReaderKind::CurrencyFormatBody10_1
            | ReaderKind::LatLonFormatBody10_1
            | ReaderKind::AngleFormatBody10_1
            | ReaderKind::ScientificFormatBody10_1
            | ReaderKind::CustomNumberFormatBody10_1
            | ReaderKind::TimeBody10_1
            | ReaderKind::TimeZoneInfoBody10_1
            | ReaderKind::TimeReferenceBody10_1
            | ReaderKind::TimeExtentBody10_1
            | ReaderKind::TimeDataFamily10_1
            | ReaderKind::GeometricNetworkNameBody10_1
            | ReaderKind::RelationshipClassNameBody10_1
            | ReaderKind::MemoryRelationshipClassNameBody10_1
            | ReaderKind::QueryTableNameBody10_1
            | ReaderKind::RelQueryTableNameBody10_1
            | ReaderKind::DbTableNameBody10_1
            | ReaderKind::DatasetNameSlot10_1
            | ReaderKind::PatchBody10_1
            | ReaderKind::HorizontalBarLegendItemBody10_1
            | ReaderKind::NestedLegendItemBody10_1
            | ReaderKind::VerticalLegendItemBody10_1
            | ReaderKind::BaseLegendItemFields10_1
            | ReaderKind::MapTitleBody10_1
            | ReaderKind::ScalebarBody10_1
            | ReaderKind::ScaleTextBody10_1
            | ReaderKind::MarkerNorthArrowBody10_1
            | ReaderKind::LegendFormatBody10_1
            | ReaderKind::ScalebarSubclassBody10_1
            | ReaderKind::VariantObjectBranch10_1
            | ReaderKind::GeographicCoordinateSystem10_1
            | ReaderKind::UnknownCoordinateSystem10_1
            | ReaderKind::RandomColorRampBody10_1
            | ReaderKind::MultiPartColorRampBody10_1
            | ReaderKind::PresetColorRampBody10_1
            | ReaderKind::AlgorithmicColorRampBody10_1
            | ReaderKind::ColorRampSlot10_1
            | ReaderKind::BalloonCalloutBody10_1
            | ReaderKind::LineCalloutBody10_1
            | ReaderKind::SimpleLineCalloutBody10_1
            | ReaderKind::MarkerTextBackgroundBody10_1
            | ReaderKind::MarkerBackgroundSlot10_1
            | ReaderKind::PictureFillSymbolBody10_1
            | ReaderKind::PictureFillSymbolSlot10_1
            | ReaderKind::SymbolBorderBody10_1
            | ReaderKind::SymbolBackgroundBody10_1
            | ReaderKind::SymbolShadowBody10_1
            | ReaderKind::BorderSlot10_1
            | ReaderKind::BackgroundSlot10_1
            | ReaderKind::ShadowSlot10_1
    ) {
        return None;
    }
    Some(match kind {
        ReaderKind::LineFillSymbolBody10_1 => {
            // 版本 1：颜色空标记 + 双 ISymbol 槽空标记 + 标量段。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            for _ in 0..3 {
                bytes.extend(0_f64.to_le_bytes());
            }
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::MarkerFillSymbolBody10_1 => {
            // 版本 1：int32 + double ×4 + 颜色/双 ISymbol 空标记 + 标量。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            for _ in 0..4 {
                bytes.extend(0_f64.to_le_bytes());
            }
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(45.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::GradientFillSymbolBody10_1 => {
            // 版本 1：色带/颜色/符号空标记 + 标量段。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(30.0_f64.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(0.5_f64.to_le_bytes());
            for _ in 0..3 {
                bytes.extend(0_i32.to_le_bytes());
            }
            bytes
        }
        ReaderKind::DotDensityFillSymbolBody10_1 => {
            // 版本 1：颜色 + 符号空标记 + 标量 + 标记计数 0 + 值计数 0 + 尾颜色。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.push(1);
            bytes.extend(2.0_f64.to_le_bytes());
            bytes.push(0);
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            for _ in 0..3 {
                bytes.extend(0_i32.to_le_bytes());
            }
            bytes.extend(4.0_f64.to_le_bytes());
            bytes.push(1);
            // 标记计数 0（无独立计数字段）：值为空数组，随后尾颜色空标记。
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::SymbolSlotFull10_1 => {
            // 全闭合槽位：SimpleMarkerSymbol 新对象（头 + 版本 1 最小体）。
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
        // —— C 轮：几何体 + 类分派 ——
        ReaderKind::PolylineBody10_1 => {
            // 版本 1（无空间参考段）+ 类型 0 空几何记录（4 字节）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(4_u32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes
        }
        ReaderKind::GeometryBodyOfClass10_1 => {
            // 类分派入口：同一 Polyline 最小体（类标识为 Polyline 常量）。
            sample(ReaderKind::PolylineBody10_1)
        }
        // —— D 轮：数值格式 + Hyperlink 体 ——
        ReaderKind::NumericFormatBody10_1 => {
            // 版本 1 + int32 ×4 + short ×3。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            for value in [0_i32; 4] {
                bytes.extend(value.to_le_bytes());
            }
            for value in [0_i16; 3] {
                bytes.extend(value.to_le_bytes());
            }
            bytes
        }
        ReaderKind::PercentageFormatBody10_1 => {
            // 版本 2 满形态：short + 内嵌 NumericFormat 核心（同键无对象头）。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(3_i16.to_le_bytes());
            bytes.extend(&sample(ReaderKind::NumericFormatBody10_1));
            bytes
        }
        ReaderKind::FractionFormatBody10_1 => {
            // 版本 1 + int32 ×2（恒 10 字节体）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(7_i32.to_le_bytes());
            bytes.extend((-2_i32).to_le_bytes());
            bytes
        }
        ReaderKind::RateFormatBody10_1 => {
            // 版本 2 满形态：double + String + 内嵌核心。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(1.5_f64.to_le_bytes());
            bytes.extend(encoded("米每秒"));
            bytes.extend(&sample(ReaderKind::NumericFormatBody10_1));
            bytes
        }
        ReaderKind::HyperlinkBody10_1 => {
            // 版本 1 满体：int32 + String + int32。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(encoded("链接"));
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        // —— 整合接线轮：E 轮 StdFont/StdPicture 体 ——
        ReaderKind::StdFontBody10_1 => {
            // 样本首例形态（键 68 @0xd6c）：版本 1 + charset 134 + flags 0 +
            // weight 400 + 字号 CY.lo 120000 + 名字 4 字节（GBK「宋体」）。
            [
                0x01_u8, 0x86, 0x00, 0x00, 0x90, 0x01, 0xc0, 0xd4, 0x01, 0x00, 0x04, 0xcb, 0xce,
                0xcc, 0xe5,
            ]
            .to_vec()
        }
        ReaderKind::StdPictureBody10_1 => {
            // 头形态：魔数 0x746c + 第二字 0 + 声明 0（空图合法形态）。
            let mut bytes = 0x746c_u16.to_le_bytes().to_vec();
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes
        }
        // —— 整合接线轮：F 轮 BOLP 族 / 引擎 / UID / HLEP / DEP 前缀 ——
        ReaderKind::BolpBody10_1 => {
            // 三个空对象槽和完整 v6 尾段。
            let mut bytes = 6_i16.to_le_bytes().to_vec();
            for _ in 0..3 {
                bytes.extend(0_i16.to_le_bytes());
            }
            for _ in 0..3 {
                bytes.extend(0_i32.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // 槽 1 LLP 空标记
            bytes.extend([0_u8; 16]); // 槽 2 LLPP 空标记
            bytes.extend(0_i16.to_le_bytes()); // 槽间块
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend([0_u8; 16]); // 槽 3 PPP 空标记
            bytes.extend(0_i32.to_le_bytes()); // 尾段 count 0
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend([2, 0, 0, 0, 0, 0]); // 空 AfCore String。
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend((-1_i16).to_le_bytes());
            bytes
        }
        ReaderKind::LineLabelPositionBody10_1 => {
            // 版本 2 满形态：short ×11 + double + 尾 short。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            for _ in 0..11 {
                bytes.extend(0_i16.to_le_bytes());
            }
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes
        }
        ReaderKind::LineLabelPlacementPrioritiesBody10_1 => {
            // 版本 1 + int32 ×15。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            for _ in 0..15 {
                bytes.extend(0_i32.to_le_bytes());
            }
            bytes
        }
        ReaderKind::PointPlacementPrioritiesBody10_1 => {
            // 版本 1 + int32 ×8。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            for _ in 0..8 {
                bytes.extend(0_i32.to_le_bytes());
            }
            bytes
        }
        ReaderKind::VbscriptEngineBody10_1 => {
            // 版本 2 满形态：short。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend((-1_i16).to_le_bytes());
            bytes
        }
        ReaderKind::UidBody10_1 => {
            // 样本形态 A：版本 1 + 标志 1 + GUID + int32。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.push(1);
            bytes.extend([0xa5_u8; 16]);
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::HotLinkExpressionPropsBody10_1 => {
            // 样本形态：版本 1 + String cb=2（空串）+ short + 16B 零块。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(2_u32.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend((-1_i16).to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::DisplayExpressionPropsPrefix10_1 => {
            // 样本形态前缀：版本 1 + String "[x]" + short + 引擎槽空标记
            //（前缀读取器读到引擎槽后即成功返回）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("[x]"));
            bytes.extend((-1_i16).to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        // —— 整合接线轮：G 轮 Polygon/Point/Multipoint 体 + 类型化分派 ——
        ReaderKind::PolygonBody10_1 => {
            // 与 Polyline 同构：版本 1（无空间参考段）+ 类型 0 空几何记录。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(4_u32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes
        }
        ReaderKind::PointBody10_1 => {
            // 版本 1 + 声明 4 + 类型字 0（空点恰 4 字节）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(4_u32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes
        }
        ReaderKind::MultipointBody10_1 => {
            // 版本 1 + 声明 4 + 类型字低字节 0（空点集恰 4 字节）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(4_u32.to_le_bytes());
            bytes.extend(0_u32.to_le_bytes());
            bytes
        }
        ReaderKind::GeometryBody10_1 => {
            // 类型化分派入口：同一 Polyline 最小体。
            sample(ReaderKind::PolylineBody10_1)
        }
        // —— 整合接线轮：H 轮数值格式同族五类 ——
        ReaderKind::CurrencyFormatBody10_1 => {
            // 恒 2 字节体（short 版本）。
            1_u16.to_le_bytes().to_vec()
        }
        ReaderKind::LatLonFormatBody10_1 => {
            // 版本 4 满形态：short ×4 + 内嵌 NumericFormat 核心 + short。
            let mut bytes = 4_u16.to_le_bytes().to_vec();
            for _ in 0..4 {
                bytes.extend(0_i16.to_le_bytes());
            }
            bytes.extend(&sample(ReaderKind::NumericFormatBody10_1));
            bytes.extend(0_i16.to_le_bytes());
            bytes
        }
        ReaderKind::AngleFormatBody10_1 => {
            // 版本 3 满形态：short + 内嵌核心 + short。
            let mut bytes = 3_u16.to_le_bytes().to_vec();
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(&sample(ReaderKind::NumericFormatBody10_1));
            bytes.extend(0_i16.to_le_bytes());
            bytes
        }
        ReaderKind::ScientificFormatBody10_1 => {
            // 版本 2 满形态：int32。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(6_i32.to_le_bytes());
            bytes
        }
        ReaderKind::CustomNumberFormatBody10_1 => {
            // 版本 1 + String 格式串。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("0.000"));
            bytes
        }
        // —— 本轮整合接线：A 轮 dep_tail TimeData 族 ——
        ReaderKind::TimeBody10_1 => {
            // 版本 0（判别 1：OA 日期 8 字节）。
            let mut bytes = 0_u16.to_le_bytes().to_vec();
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend((-1_i64).to_le_bytes());
            bytes
        }
        ReaderKind::TimeZoneInfoBody10_1 => {
            // 版本 2：3 串、int32、基本规则及一条年度规则。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("中国标准时间"));
            bytes.extend(encoded("中国夏令时间"));
            bytes.extend(encoded("(UTC+08:00)"));
            bytes.extend(480_i32.to_le_bytes());
            bytes.extend([0; 172]);
            bytes.extend(1_i16.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend([0; 172]);
            bytes
        }
        ReaderKind::TimeReferenceBody10_1 => {
            // 版本 1 + ITimeZoneInfo 槽空标记 + short ×2。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes.extend((-1_i16).to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes
        }
        ReaderKind::TimeExtentBody10_1 => {
            // 版本 2：起点/终点 Time 新对象（判别 2 WKSDateTime）+
            // ITimeReference 槽空标记 + 尾字节。
            let mut time_body = 1_u16.to_le_bytes().to_vec();
            time_body.extend(2_i32.to_le_bytes());
            time_body.extend([0x42_u8; 16]);
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(mxd2qgz::layers::dep_tail::TIME_CLASS_ID);
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend(&time_body);
            bytes.extend(mxd2qgz::layers::dep_tail::TIME_CLASS_ID);
            bytes.extend(2_u32.to_le_bytes());
            bytes.extend(&time_body);
            bytes.extend([0_u8; 16]);
            bytes.push(0x01);
            bytes
        }
        ReaderKind::TimeDataFamily10_1 => {
            // 四段全空槽形态：TimeData(v2) + TimeTable(v1) + TimeDimension(v1)
            // + TimeDisplay(v1)。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            for _ in 0..4 {
                bytes.extend(encoded(""));
            }
            bytes.extend([0_u8; 16]);
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(encoded(""));
            bytes.extend(encoded(""));
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(0_i16.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(0_f64.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        // —— B 轮 IDatasetName 槽族六类 + 分派 ——
        ReaderKind::GeometricNetworkNameBody10_1 => {
            // 版本 1 + 3 串 + IDatasetName 槽空标记。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("管网"));
            bytes.extend(encoded(""));
            bytes.extend(encoded("几何网络"));
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::RelationshipClassNameBody10_1 => {
            // 版本 1 + 3 串 + 2×int32 + 2×short + 选择子 0（工作空间槽空标记）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("源类"));
            bytes.extend(encoded("目标类"));
            bytes.extend(encoded(""));
            bytes.extend(7_i32.to_le_bytes());
            bytes.extend((-9_i32).to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::MemoryRelationshipClassNameBody10_1 => {
            // 版本 1 + 3 串 + 2×int32 + 2×short + 双槽空标记 + 4 串。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("内存关系"));
            bytes.extend(encoded(""));
            bytes.extend(encoded("类"));
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(4_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            for _ in 0..4 {
                bytes.extend(encoded(""));
            }
            bytes
        }
        ReaderKind::QueryTableNameBody10_1 => {
            // 版本 1（无符号门内）+ 3 串 + 工作空间槽/查询槽空标记。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded("查询表"));
            bytes.extend(encoded(""));
            bytes.extend(encoded(""));
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::RelQueryTableNameBody10_1 => {
            // 版本 2 满形态（读 0x26、不读 0x28）。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(encoded(""));
            bytes.extend(encoded(""));
            bytes.extend([0_u8; 16]);
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded(""));
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(7_u16.to_le_bytes());
            bytes
        }
        ReaderKind::DbTableNameBody10_1 => {
            // 无版本字段：3 串 + 工作空间槽空标记 + 第 4 串 + int32 + 尾槽空标记。
            let mut bytes = encoded("目录");
            bytes.extend(encoded("表名"));
            bytes.extend(encoded("类别"));
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded("第四串"));
            bytes.extend(7_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::DatasetNameSlot10_1 => {
            // 分派入口：GeometricNetworkName 新对象（头 + 版本 1 体，尾槽空标记）。
            let mut bytes =
                mxd2qgz::objects::dataset_name_more::GEOMETRIC_NETWORK_NAME_CLASS_ID.to_vec();
            bytes.extend(21_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(encoded("管网"));
            bytes.extend(encoded(""));
            bytes.extend(encoded("几何网络"));
            bytes.extend([0_u8; 16]);
            bytes
        }
        // —— C 轮 patch + LegendItem 族 + MapSurround 族 ——
        ReaderKind::PatchBody10_1 => {
            // 版本 1（无 ≥2 的尾 short）+ 几何槽空标记 + 补丁名。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded("补丁"));
            bytes
        }
        ReaderKind::HorizontalBarLegendItemBody10_1 => {
            // 条目版本 1 + BaseLegendItem 字段序（基类版本 3 全空槽）+ 尾段
            // int32（−0x1c）+ double ×2（−0x14/−0xc）。注意 int32 在基类字段
            // 序之后（与 VerticalLegendItem 的「版本 → int32 → 基类」不同）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(base_legend_item_v3_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::NestedLegendItemBody10_1 => {
            // 条目版本 1 + 基类字段序 + 尾段 int32（−0x2c）+ double（−0x24）
            // + 两个符号槽 + 3 short + int32（−0xc）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(base_legend_item_v3_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend(0_i32.to_le_bytes());
            bytes
        }
        ReaderKind::VerticalLegendItemBody10_1 => {
            // 条目版本 1 + int32 + 基类字段序（与 HorizontalLegendItem 同序）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(base_legend_item_v3_bytes());
            bytes
        }
        ReaderKind::BaseLegendItemFields10_1 => {
            // 统一基类字段序入口：基类版本 3 全空槽形态。
            base_legend_item_v3_bytes()
        }
        ReaderKind::MapTitleBody10_1 => {
            // 自身版本 1 + 共同前缀版本 3（名称 + 关联地图空标记 + short +
            // 32 字节）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(encoded("标题"));
            bytes.extend([0_u8; 16]);
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 32]);
            bytes
        }
        ReaderKind::ScalebarBody10_1 => {
            // 版本 1 满形态（字体槽全部空标记，避免嵌套类头）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(encoded("比例尺"));
            bytes.extend([0_u8; 16]);
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 32]);
            for _ in 0..3 {
                bytes.extend(7_i32.to_le_bytes());
            }
            bytes.extend(2.5_f64.to_le_bytes());
            for _ in 0..3 {
                bytes.extend(1_u16.to_le_bytes());
            }
            for _ in 0..20 {
                bytes.extend(0x1111_1111_u32.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // IFont 槽 A
            bytes.extend(0x2222_2222_u32.to_le_bytes());
            bytes.extend(8_i32.to_le_bytes());
            bytes.extend([0_u8; 16]); // IFont 槽 B
            bytes.extend(0x3333_3333_u32.to_le_bytes());
            bytes.extend(encoded("0.1"));
            for _ in 0..4 {
                bytes.extend(9_i32.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // IFont 槽 C
            bytes.extend(0x4444_4444_u32.to_le_bytes());
            bytes
        }
        ReaderKind::ScaleTextBody10_1 => {
            // 版本 3 满形态（TextElement/NumericFormat 槽空标记）。
            let mut bytes = 3_u16.to_le_bytes().to_vec();
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(encoded("比例尺文本"));
            bytes.extend([0_u8; 16]);
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 32]);
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(encoded("1:1000"));
            bytes.extend(2_i32.to_le_bytes());
            bytes.extend(3_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded("%"));
            bytes.extend(encoded("m"));
            bytes.extend([0_u8; 16]);
            bytes.extend(encoded("1:%s"));
            bytes
        }
        ReaderKind::MarkerNorthArrowBody10_1 => {
            // 自身版本 2 + 基类版本 4 + 前缀 + 基类字段 + MarkerElement 槽
            // 空标记。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(4_u16.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(encoded("指北针"));
            bytes.extend([0_u8; 16]);
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 32]);
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(4_i32.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::LegendFormatBody10_1 => {
            // 版本 2 满形态（TextSymbol/补丁槽空标记）。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(5_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(1_i32.to_le_bytes());
            for _ in 0..11 {
                bytes.extend(1.5_f64.to_le_bytes());
            }
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::ScalebarSubclassBody10_1 => {
            // SingleDivision 满形态（基类版本 6、中段 1 个填充槽、尾段版本 2，
            // 全部符号槽空标记）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(6_u16.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend(encoded("子类"));
            bytes.extend([0_u8; 16]);
            bytes.extend(0_u16.to_le_bytes());
            bytes.extend([0_u8; 32]);
            bytes.extend(1.0_f64.to_le_bytes());
            for _ in 0..3 {
                bytes.extend(2_u16.to_le_bytes());
            }
            bytes.extend(3_i32.to_le_bytes());
            bytes.extend(encoded("#,##0"));
            bytes.extend(4_i32.to_le_bytes());
            bytes.extend(5.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(6_i32.to_le_bytes());
            bytes.extend(7_i32.to_le_bytes());
            bytes.extend(8.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(9_i32.to_le_bytes());
            bytes.extend(10.0_f64.to_le_bytes());
            bytes.extend(11_u16.to_le_bytes());
            bytes.extend(12_u16.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(13.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes.extend(14.0_f64.to_le_bytes());
            bytes.extend(15.0_f64.to_le_bytes());
            bytes.extend(16_i32.to_le_bytes());
            bytes.extend(17_i32.to_le_bytes());
            bytes
        }
        // —— D 轮 Variant 对象分支 + F 轮 GCS/Unknown ——
        ReaderKind::VariantObjectBranch10_1 => {
            // 零 GUID 空对象编码（18 字节）。
            let mut bytes = 9_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::GeographicCoordinateSystem10_1 => {
            // 保存版本 1（仅 WKT 块）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend((b"GEOGCS[x]".len() as u32).to_le_bytes());
            bytes.extend_from_slice(b"GEOGCS[x]");
            bytes
        }
        ReaderKind::UnknownCoordinateSystem10_1 => {
            // 保存版本 0：4 个字符串，无精度/容差段。
            let mut bytes = 0_u16.to_le_bytes().to_vec();
            for _ in 0..4 {
                bytes.extend(encoded(""));
            }
            bytes
        }
        // —— G 轮 ColorRamp/Callout/PictureFill/元素装饰 ——
        ReaderKind::RandomColorRampBody10_1 => random_color_ramp_body_bytes(),
        ReaderKind::MultiPartColorRampBody10_1 => {
            // 版本 2 + 1 个 Random 子色带 + 尾段 1 个 double。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(encoded_bstr("mp"));
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(mxd2qgz::objects::color_ramp::RANDOM_COLOR_RAMP_CLASS_ID);
            bytes.extend(5_u32.to_le_bytes());
            bytes.extend(&random_color_ramp_body_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::PresetColorRampBody10_1 => {
            // 版本 1 + 1 个 RgbColor 颜色（raw_int32=0、color_count=1）。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded_bstr("preset"));
            bytes.extend(0_i32.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(RGB_COLOR_CLASS_ID);
            bytes.extend(7_u32.to_le_bytes());
            bytes.extend(&rgb_color_body_bytes());
            bytes
        }
        ReaderKind::AlgorithmicColorRampBody10_1 => {
            // 版本 1 + 起止两个 RgbColor。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(encoded_bstr("algo"));
            bytes.extend(3_i32.to_le_bytes());
            bytes.extend(RGB_COLOR_CLASS_ID);
            bytes.extend(10_u32.to_le_bytes());
            bytes.extend(&rgb_color_body_bytes());
            bytes.extend(RGB_COLOR_CLASS_ID);
            bytes.extend(11_u32.to_le_bytes());
            bytes.extend(&rgb_color_body_bytes());
            bytes
        }
        ReaderKind::ColorRampSlot10_1 => {
            // 槽分派入口：RandomColorRamp 新对象（头 + 体）。
            let mut bytes = mxd2qgz::objects::color_ramp::RANDOM_COLOR_RAMP_CLASS_ID.to_vec();
            bytes.extend(6_u32.to_le_bytes());
            bytes.extend(&random_color_ramp_body_bytes());
            bytes
        }
        ReaderKind::BalloonCalloutBody10_1 => {
            // 版本 1 + 样式 + 4 double + 填充符号槽空标记 + Point 锚点 +
            // 圆角 double。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(2_i32.to_le_bytes());
            for value in [1.0_f64, 2.0, 3.0, 4.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend([0_u8; 16]);
            bytes.extend(mxd2qgz::objects::geometry::POINT_CLASS_ID);
            bytes.extend(21_u32.to_le_bytes());
            bytes.extend(&point_body_bytes());
            bytes.extend(0.5_f64.to_le_bytes());
            bytes
        }
        ReaderKind::LineCalloutBody10_1 => {
            // 版本 1 + 3 个符号槽空标记 + 锚点空标记 + 风格 + 5 边距。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            for _ in 0..3 {
                bytes.extend([0_u8; 16]);
            }
            bytes.extend([0_u8; 16]);
            bytes.extend(9.0_f64.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            for value in [1.0_f64, 2.0, 3.0, 4.0, 5.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes
        }
        ReaderKind::SimpleLineCalloutBody10_1 => {
            // 版本 1 + double + 几何槽 Point 新对象 + 引线/锚点槽空标记。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(mxd2qgz::objects::geometry::POINT_CLASS_ID);
            bytes.extend(41_u32.to_le_bytes());
            bytes.extend(&point_body_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::MarkerTextBackgroundBody10_1 => {
            // 版本 1 + short + 符号槽空标记。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend(3_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes
        }
        ReaderKind::MarkerBackgroundSlot10_1 => {
            // IMarkerBackground 槽中的 LineCallout 新对象。
            let mut bytes = mxd2qgz::objects::callout_background::LINE_CALLOUT_CLASS_ID.to_vec();
            bytes.extend(55_u32.to_le_bytes());
            bytes.extend(sample(ReaderKind::LineCalloutBody10_1));
            bytes
        }
        ReaderKind::PictureFillSymbolBody10_1 => {
            // 版本 8 主路径（图像路径 + 3 色 + 空轮廓槽 + 标量组）。
            let mut bytes = 8_u16.to_le_bytes().to_vec();
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(5_i32.to_le_bytes());
            bytes.extend(encoded("C:/pic.png"));
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            for key in [3_u32, 4, 5] {
                bytes.extend(RGB_COLOR_CLASS_ID);
                bytes.extend(key.to_le_bytes());
                bytes.extend(&rgb_color_body_bytes());
            }
            bytes.extend([0_u8; 16]);
            for value in [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // 读后即弃 double ×2
            bytes.extend(11_i32.to_le_bytes());
            bytes.extend(12_i32.to_le_bytes());
            bytes.extend([0x01_u8]);
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes
        }
        ReaderKind::PictureFillSymbolSlot10_1 => {
            // 槽分派入口：PictureFillSymbol 新对象（头 + 版本 8 体）。
            let mut bytes =
                mxd2qgz::objects::picture_fill_symbol::PICTURE_FILL_SYMBOL_CLASS_ID.to_vec();
            bytes.extend(61_u32.to_le_bytes());
            bytes.extend(8_u16.to_le_bytes());
            bytes.extend(1_i32.to_le_bytes());
            bytes.extend(5_i32.to_le_bytes());
            bytes.extend(encoded("C:/pic.png"));
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            for key in [3_u32, 4, 5] {
                bytes.extend(RGB_COLOR_CLASS_ID);
                bytes.extend(key.to_le_bytes());
                bytes.extend(&rgb_color_body_bytes());
            }
            bytes.extend([0_u8; 16]);
            for value in [1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0] {
                bytes.extend(value.to_le_bytes());
            }
            bytes.extend([0_u8; 16]); // 读后即弃 double ×2
            bytes.extend(11_i32.to_le_bytes());
            bytes.extend(12_i32.to_le_bytes());
            bytes.extend([0x01_u8]);
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(3_u16.to_le_bytes());
            bytes
        }
        ReaderKind::SymbolBorderBody10_1 => {
            // 版本 2 满形态：double + 符号槽空标记 + short + double。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::SymbolBackgroundBody10_1 => {
            // 同 Border 布局。
            let mut bytes = 2_u16.to_le_bytes().to_vec();
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::SymbolShadowBody10_1 => {
            // 版本 1：符号槽空标记 + short + double ×2。
            let mut bytes = 1_u16.to_le_bytes().to_vec();
            bytes.extend([0_u8; 16]);
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::BorderSlot10_1 => {
            // 槽分派入口：SymbolBorder 新对象（头 + 版本 2 体）。
            let mut bytes = mxd2qgz::objects::element_decor::SYMBOL_BORDER_CLASS_ID.to_vec();
            bytes.extend(70_u32.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::BackgroundSlot10_1 => {
            // 槽分派入口：SymbolBackground 新对象（头 + 版本 2 体）。
            let mut bytes = mxd2qgz::objects::element_decor::SYMBOL_BACKGROUND_CLASS_ID.to_vec();
            bytes.extend(71_u32.to_le_bytes());
            bytes.extend(2_u16.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(3.0_f64.to_le_bytes());
            bytes
        }
        ReaderKind::ShadowSlot10_1 => {
            // 槽分派入口：SymbolShadow 新对象（头 + 版本 1 体）。
            let mut bytes = mxd2qgz::objects::element_decor::SYMBOL_SHADOW_CLASS_ID.to_vec();
            bytes.extend(72_u32.to_le_bytes());
            bytes.extend(1_u16.to_le_bytes());
            bytes.extend([0_u8; 16]);
            bytes.extend(7_u16.to_le_bytes());
            bytes.extend(1.0_f64.to_le_bytes());
            bytes.extend(2.0_f64.to_le_bytes());
            bytes
        }
        _ => unreachable!("分支守卫与模式列表不一致"),
    })
}
