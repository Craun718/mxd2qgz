//! 参考样本的样式投影冒烟检查。
//!
//! 样本仅作辅助观察：本测试断言的是「投影不崩溃且产出结构合理」，不证明
//! ArcMap 10.1 或 QGIS 中的显示一致。

use mxd2qgz::maps::mxd_maps::parse_maps_10_1_with_limits;
use mxd2qgz::model::{Color, LayerNode, Renderer};
use std::io::Read;
use std::path::Path;

fn sample() -> Option<std::path::PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    path.exists().then_some(path)
}

#[test]
fn sample_style_projection_smoke() {
    let Some(path) = sample() else {
        return;
    };
    let mut maps = Vec::new();
    cfb::open(&path)
        .expect("打开 OLE 复合文档")
        .open_stream("/Maps")
        .expect("打开 /Maps 流")
        .read_to_end(&mut maps)
        .expect("读取 /Maps");
    let report = parse_maps_10_1_with_limits(&maps, 64, 16 * 1024 * 1024).expect("解析 /Maps");
    let mut vector_layers = 0;
    for frame in &report.map.frames {
        for node in &frame.children {
            if let LayerNode::Layer(layer) = node {
                if let Some(drawing) = &layer.drawing {
                    vector_layers += 1;
                    let layer_name = layer.name.clone();
                    match &drawing.renderer {
                        Renderer::SingleSymbol { symbol } => {
                            assert!(!symbol.layers.is_empty());
                            for (i, layer) in symbol.layers.iter().enumerate() {
                                if let mxd2qgz::model::SymbolLayer::Marker(marker) = layer {
                                    println!(
                                        "layer {:?} marker[{i}]: color={:?} size={} style={} \
                                         angle={} outline={:?}",
                                        &layer_name,
                                        marker.color,
                                        marker.size,
                                        marker.style,
                                        marker.angle,
                                        marker.outline_width
                                    );
                                }
                            }
                            if let Some(mxd2qgz::model::SymbolLayer::Marker(marker)) =
                                symbol.layers.first()
                            {
                                // 样本颜色的 alpha 必须是「不透明度」，不能把可见符号
                                // 投影成全透明。
                                match marker.color {
                                    Color::Rgb { alpha, .. } => assert!(alpha > 0),
                                    Color::Unsupported { .. } => {}
                                }
                            }
                        }
                        other => panic!("样本矢量图层应为单一符号，实际 {other:?}"),
                    }
                }
            }
        }
    }
    assert!(vector_layers >= 3, "应至少投影 3 个矢量图层");
}

#[test]
fn sample_fill_symbol_transparency_direction() {
    use mxd2qgz::layers::feature_layer::RendererSlot10_1;
    use mxd2qgz::layers::layer_list::LayerBodyPrefix10_1;
    use mxd2qgz::objects::display_color::ColorSlot10_1;
    use mxd2qgz::objects::display_symbol::SymbolSlotFull10_1;
    use std::io::Read;

    let mut maps = Vec::new();
    cfb::open("samples/测试底图.mxd")
        .unwrap()
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    let report = parse_maps_10_1_with_limits(&maps, 64, 16 * 1024 * 1024).unwrap();
    let list = report.layer_list.expect("样本应有图层列表");
    let mut fill_colors = Vec::new();
    for entry in &list.entries {
        let Some(LayerBodyPrefix10_1::FeatureLayer(prefix)) = &entry.parsed else {
            continue;
        };
        let Some(RendererSlot10_1::SimpleRenderer(renderer)) = &prefix.renderer else {
            continue;
        };
        if let SymbolSlotFull10_1::SimpleFillSymbol(fill) = &renderer.symbol
            && let Some(ColorSlot10_1::Color { body, .. }) = &fill.color
        {
            fill_colors.push(body.transparency());
        }
    }
    assert!(!fill_colors.is_empty());
    // 样本两个面符号均为「无填充 + 轮廓」：流内透明字节 0xFF → 存储值 0 →
    // alpha 0；与点符号（wire 0 → alpha 255，可见）构成方向互证。
    assert!(
        fill_colors.iter().all(|value| *value == Some(0)),
        "{fill_colors:?}"
    );
}
