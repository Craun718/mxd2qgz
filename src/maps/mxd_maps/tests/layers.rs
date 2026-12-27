use super::*;

#[test]
fn layer_entries_are_reported_and_bodies_kept_as_unknown() {
    // 条目 1：标志 2 前缀 [A=26][B=0]，未知类新对象，体 6 字节 → 有界跳过
    //（A 观察推定：体 = A - 20）；条目 2：标志 2 前缀 [20][0] 对条目 1 键的
    // 回引（无体）；条目 3：标志 3 前缀 [0][0] 空条目；条目 4：标志 1 新对象
    //（样本条目 1 同款 FDOGraphicsLayer 类标识）→ 体无外部长度，停止。
    let mut suffix = 4_i32.to_le_bytes().to_vec();
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend(26_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend([0x99_u8; 16]);
    suffix.extend(51_u32.to_le_bytes());
    suffix.extend([0xee_u8; 6]);
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend(20_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend([0x99_u8; 16]);
    suffix.extend(51_u32.to_le_bytes());
    suffix.extend(3_u16.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(1_u16.to_le_bytes());
    suffix.extend([
        0x83, 0xef, 0xb2, 0x34, 0xac, 0xf4, 0xd1, 0x11, 0xa2, 0x45, 0x08, 0x00, 0x09, 0xb6, 0xf2,
        0x2b,
    ]);
    suffix.extend(31_u32.to_le_bytes());
    let tail = [0x11, 0x22, 0x33];
    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &tail);
    let report = parse_maps_10_1(&stream).unwrap();

    let list = report.layer_list.as_ref().unwrap();
    assert_eq!(list.count, 4);
    assert_eq!(list.entries.len(), 4);
    assert_eq!(list.active_index, None, "中途停止不得读取活动索引");
    // 条目 1：有界未知体（A 推定）。
    let body_range = list.entries[0].body.expect("未知类新对象应有有界体");
    assert_eq!(body_range.len, 6);
    // 条目 2：回引（同键命中登记表）。
    assert!(matches!(
        list.entries[1].object,
        crate::layers::layer_list::LayerEntryObject::Entry(
            crate::storage::object_refs::ObjectEntry10_1::BackReference { key: 51, .. }
        )
    ));
    assert_eq!(list.entries[1].body, None);
    // 条目 3：空条目。
    assert!(matches!(
        list.entries[2].object,
        crate::layers::layer_list::LayerEntryObject::Empty
    ));
    // 条目 4：标志 1 新对象 → 列表停止。
    assert_eq!(list.entries[3].flag, 1);
    assert_eq!(list.entries[3].body, None);

    let frame = &report.map.frames[0];
    // 有界未知体按条目保留为数据框未知字段，其后是停止点起的未知尾部；
    // 不为未解析体构造 LayerNode。
    assert_eq!(frame.children, []);
    assert_eq!(frame.unknown_fields.len(), 2);
    assert_eq!(frame.unknown_fields[0].bytes, vec![0xee; 6]);
    assert_eq!(
        frame.unknown_fields[1].offset as usize,
        stream.len() - tail.len()
    );
    assert_eq!(frame.unknown_fields[1].bytes, tail);
    // 显示范围未到达（在图层列表条目 4 停止），诊断必须说明原因。
    assert_eq!(frame.extent, None);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("显示范围未到达"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("图层条目 1/4"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("条目 1 的体剩余 6 字节未解析"))
    );
}

#[test]
fn suffix_stops_when_base_graphics_cgl_body_fails_to_parse() {
    // 图层列表计数 0 + 活动索引 -1 之后：基本图形层为 CompositeGraphicsLayer
    // 新对象（样本 0x16fba 同款类标识）。体首 short=0x5555 超出版本上限，
    // CGL 前缀解析失败按无前缀结果降级，后缀在该槽位停止；MapSurround
    // 计数不读取，体保留为未知尾部。
    let mut suffix = 0_i32.to_le_bytes().to_vec();
    suffix.extend((-1_i32).to_le_bytes());
    suffix.extend(crate::layers::layer_list::COMPOSITE_GRAPHICS_LAYER_CLASS_ID);
    suffix.extend(1553_u32.to_le_bytes());
    suffix.extend([0x55; 8]);
    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &[]);
    let report = parse_maps_10_1(&stream).unwrap();

    assert_eq!(report.map.frames[0].extent, None);
    assert_eq!(report.map.frames[0].children, []);
    let list = report.layer_list.as_ref().unwrap();
    assert_eq!(list.active_index, Some(-1));
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("基本图形层对象") && note.contains("新对象"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("后缀读取停止"))
    );
    // 前缀解析失败：不出现「基本图形层体前缀」诊断。
    assert!(
        !report
            .diagnostics
            .iter()
            .any(|note| note.contains("基本图形层体前缀"))
    );
    // 未知尾部从基本图形层对象头之后开始（体起点）。
    let unknown = &report.map.frames[0].unknown_fields[0];
    assert_eq!(unknown.bytes, vec![0x55; 8]);
}

#[test]
fn suffix_parses_cgl_base_graphics_prefix_before_stopping() {
    // 基本图形层为合法 CompositeGraphicsLayer 前缀体：版本 6、元素组计数 0、
    // 名称、short ×3、double ×2、int32 ×3、嵌套空标记、版本 >1 的
    // double+int32、子图层计数 0，然后尾段遇未知新对象。该槽位对象体无
    // 外部长度，后缀保留未知头及其后数据，但已读部分进入诊断。
    let mut cgl_body = (6_u16).to_le_bytes().to_vec();
    cgl_body.extend(0_i32.to_le_bytes()); // 元素组计数 0
    cgl_body.extend(encoded("G")); // 名称
    cgl_body.extend([0xff_u8; 6]); // short ×3（原样保留）
    cgl_body.extend([0_u8; 16]); // double ×2
    cgl_body.extend(
        [
            3_u32.to_le_bytes(),
            1_u32.to_le_bytes(),
            1_u32.to_le_bytes(),
        ]
        .concat(),
    );
    cgl_body.extend([0_u8; 16]); // 嵌套对象：空标记
    cgl_body.extend(0_f64.to_le_bytes()); // 版本 >1：double
    cgl_body.extend(0_i32.to_le_bytes()); // 版本 >1：int32
    cgl_body.extend(0_i32.to_le_bytes()); // 子图层计数 0
    cgl_body.extend(1_u32.to_le_bytes()); // 循环后 int32
    let unknown_entry = [0x77; 20]; // 未知类标识 + 未登记对象键
    let mut suffix = 0_i32.to_le_bytes().to_vec();
    suffix.extend((-1_i32).to_le_bytes());
    suffix.extend(crate::layers::layer_list::COMPOSITE_GRAPHICS_LAYER_CLASS_ID);
    suffix.extend(1553_u32.to_le_bytes());
    suffix.extend(&cgl_body);
    suffix.extend(unknown_entry);
    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &[]);
    let report = parse_maps_10_1(&stream).unwrap();

    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("基本图形层体前缀") && note.contains("\"G\""))
    );
    // MapSurround 计数仍未读取（槽位体无外部长度，后缀停止）。
    assert_eq!(report.map.frames[0].extent, None);
    // 未知尾部从新对象头起保留。
    let unknown = &report.map.frames[0].unknown_fields[0];
    assert_eq!(unknown.bytes, unknown_entry);
}

#[test]
fn feature_dataset_workspace_path_reaches_the_layer_source() {
    use crate::layers::feature_layer::{
        FEATURE_CLASS_NAME_CLASS_ID, WORKSPACE_NAME_CLASS_ID, read_feature_layer_prefix_10_1,
    };
    use crate::objects::dataset_name::FEATURE_DATASET_NAME_CLASS_ID;

    let mut body = 34_u16.to_le_bytes().to_vec();
    body.extend(encoded("道路层"));
    body.extend(encoded(""));
    body.extend([0; 6]); // 可见性等三个 short
    let source_offset = body.len();
    body.extend(FEATURE_CLASS_NAME_CLASS_ID);
    body.extend(10_u32.to_le_bytes());
    body.extend(2_u16.to_le_bytes());
    for value in ["道路", "", "要素类", "交通"] {
        body.extend(encoded(value));
    }
    body.extend([0; 8]); // 两个 int32
    let selector_offset = body.len();
    body.extend(1_u16.to_le_bytes()); // 选择 IDatasetName
    let dataset_offset = body.len();
    body.extend(FEATURE_DATASET_NAME_CLASS_ID);
    body.extend(11_u32.to_le_bytes());
    body.extend(1_u16.to_le_bytes());
    for value in ["交通", "", "要素数据集", ""] {
        body.extend(encoded(value));
    }
    body.push(0);
    let workspace_offset = body.len();
    body.extend(WORKSPACE_NAME_CLASS_ID);
    body.extend(12_u32.to_le_bytes());
    let workspace_body = body.len();
    body.extend(1_u16.to_le_bytes());
    for value in ["..\\data.gdb", "", "File Geodatabase"] {
        body.extend(encoded(value));
    }
    body.extend([0; 16 + 1 + 4]); // 空 PropertySet、工厂标志 0、尾 int32
    let after_workspace = body.len();
    body.extend(0_u16.to_le_bytes()); // 不含 TopologyName
    body.extend([0xa5; 20]); // 未知渲染器，读取器在该槽停止

    let mut reader = Reader::new(&body);
    let mut refs = RefTable10_1::new();
    let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs).unwrap();
    let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
    assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
    assert_eq!(source.connection.as_deref(), Some("道路"));

    let mut source_reference = body.clone();
    source_reference.drain(source_offset + 20..after_workspace + 2);
    for (class_id, resolved) in [
        (FEATURE_CLASS_NAME_CLASS_ID, true),
        (WORKSPACE_NAME_CLASS_ID, false),
    ] {
        source_reference[source_offset..source_offset + 16].copy_from_slice(&class_id);
        let mut reader = Reader::new(&source_reference);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs.clone()).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new());
        if resolved {
            let source = source.unwrap();
            assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
            assert_eq!(source.connection.as_deref(), Some("道路"));
        } else {
            assert!(source.is_none());
        }
    }

    let mut dataset_reference = body.clone();
    dataset_reference[source_offset + 16..source_offset + 20]
        .copy_from_slice(&30_u32.to_le_bytes());
    dataset_reference.drain(dataset_offset + 20..after_workspace);
    // 数据集名称回引按已登记对象的类解析，忽略回引头的类标识。
    for class_id in [FEATURE_DATASET_NAME_CLASS_ID, WORKSPACE_NAME_CLASS_ID] {
        dataset_reference[dataset_offset..dataset_offset + 16].copy_from_slice(&class_id);
        let mut reader = Reader::new(&dataset_reference);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs.clone()).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
        assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
    }

    body[source_offset + 16..source_offset + 20].copy_from_slice(&20_u32.to_le_bytes());
    body[dataset_offset + 16..dataset_offset + 20].copy_from_slice(&21_u32.to_le_bytes());
    body.drain(workspace_body..after_workspace);

    for direct in [false, true] {
        let mut bytes = body.clone();
        let mut staged = refs.clone();
        let slot = if direct {
            bytes[selector_offset..dataset_offset].copy_from_slice(&0_u16.to_le_bytes());
            bytes.drain(dataset_offset..workspace_offset);
            dataset_offset
        } else {
            workspace_offset
        };
        let mut reader = Reader::new(&bytes);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut staged).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
        assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));

        bytes[slot..slot + 16].fill(0x45);
        let mut reader = Reader::new(&bytes);
        let prefix = read_feature_layer_prefix_10_1(&mut reader, 1024, &mut refs.clone()).unwrap();
        let source = feature_layer_source(&prefix, 0, &mut Vec::new()).unwrap();
        assert_eq!(source.path.as_deref(), Some("..\\data.gdb"));
    }
}

#[test]
fn layer_entries_with_parsed_prefixes_fill_children_in_order() {
    // 条目 1：标志 2 的 FeatureLayer 新对象（A 界）：体前缀（版本 34、双名
    // 称、可见性 0xFFFF、FCN 数据源全链——含 WorkspaceName 体与版本 >1
    // 选择子）解析后，剩余 2 字节按 A 界跳过；
    // 条目 2：对同一键的回引 → 复用条目 1 的节点（原生同一对象的再现）。
    // 两个节点按条目顺序进入 children（绘制顺序候选）。
    let mut fl_body = (34_u16).to_le_bytes().to_vec();
    fl_body.extend(encoded("路"));
    fl_body.extend(encoded("要素"));
    fl_body.extend(0xFFFF_u16.to_le_bytes()); // 可见性 VARIANT_TRUE
    fl_body.extend(0_u16.to_le_bytes());
    fl_body.extend(0_u16.to_le_bytes());
    fl_body.extend(crate::layers::feature_layer::FEATURE_CLASS_NAME_CLASS_ID);
    fl_body.extend(78_u32.to_le_bytes()); // FCN 键
    fl_body.extend(2_u16.to_le_bytes()); // FCN 版本（样本 02）
    fl_body.extend(encoded("JZD")); // 要素类名
    fl_body.extend(encoded("")); // 空第二名称
    fl_body.extend(encoded("Shapefile 要素类")); // 类型描述
    fl_body.extend(encoded("Shape")); // 数据集名
    fl_body.extend(1_i32.to_le_bytes());
    fl_body.extend(1_i32.to_le_bytes());
    fl_body.extend(0_u16.to_le_bytes()); // 选择子 0 → WS 槽
    fl_body.extend(crate::layers::feature_layer::WORKSPACE_NAME_CLASS_ID);
    fl_body.extend(79_u32.to_le_bytes()); // WS 键
    fl_body.extend(1_u16.to_le_bytes()); // WS 版本
    fl_body.extend(encoded("..\\data")); // 路径
    fl_body.extend(encoded("")); // 空第二路径
    fl_body.extend(encoded("Shapefile Data")); // 类型描述
    fl_body.extend([0_u8; 16]); // IPropertySet 槽：空标记
    fl_body.push(1); // 工厂标志
    fl_body.extend([0x96; 16]); // 工厂 CLSID（原样）
    fl_body.extend(0_i32.to_le_bytes()); // 尾随 int32
    fl_body.extend(0_u16.to_le_bytes()); // 版本 >1 选择子 0
    fl_body.extend([0_u8; 16]); // 渲染器槽：空标记
    fl_body.extend([0x6A; 16]); // +0x144 GUID
    fl_body.extend(encoded("")); // +0x154 空串（语义未定）
    fl_body.extend(0_f64.to_le_bytes()); // +0x158
    fl_body.extend(0_f64.to_le_bytes()); // +0x160
    fl_body.extend(0_i16.to_le_bytes()); // +0x168
    fl_body.extend(0_i32.to_le_bytes()); // IHyperlink 计数 0
    fl_body.extend([0_u8; 16]); // IColor：空标记
    fl_body.extend(encoded("")); // +0x1a8
    fl_body.extend(encoded("")); // +0x184
    fl_body.extend(0_i32.to_le_bytes()); // +0x188
    fl_body.extend(0_i32.to_le_bytes()); // FieldInfo 计数 0
    fl_body.extend([0xaa, 0xaa]); // 体前缀之后的未解析剩余（A 界内）

    let mut suffix = 2_i32.to_le_bytes().to_vec(); // 图层列表计数
    // 条目 1：标志 2 + 前缀 [A=头 20+体][B=0] + FL 头（键 77）+ 体。
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend((20 + fl_body.len() as u32).to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(crate::layers::layer_list::FEATURE_LAYER_CLASS_ID);
    suffix.extend(77_u32.to_le_bytes());
    suffix.extend(&fl_body);
    // 条目 2：标志 2 + 前缀 [A=20][B=0] + FL 头（键 77 → 回引，无体）。
    suffix.extend(2_u16.to_le_bytes());
    suffix.extend(20_u32.to_le_bytes());
    suffix.extend(0_u32.to_le_bytes());
    suffix.extend(crate::layers::layer_list::FEATURE_LAYER_CLASS_ID);
    suffix.extend(77_u32.to_le_bytes());
    suffix.extend((-1_i32).to_le_bytes()); // 活动图层索引
    suffix.extend([0_u8; 16]); // 基本图形层：空标记
    suffix.extend(0_i32.to_le_bytes()); // MapSurround 计数
    for value in [1.0_f64, 2.0, 3.0, 4.0] {
        suffix.extend(value.to_le_bytes()); // WKSEnvelope
    }
    suffix.extend(0_i32.to_le_bytes());
    suffix.extend(0_i32.to_le_bytes());
    suffix.extend([0_u8; 16]); // IEnvelope：空标记
    suffix.extend(0_i32.to_le_bytes()); // 书签计数

    let mut body = frame_body("框", "", "PROJCS[\"X\"]");
    body.extend(&suffix);
    let stream = maps_stream(1, &body, &[]);
    let report = parse_maps_10_1(&stream).unwrap();

    let frame = &report.map.frames[0];
    assert_eq!(frame.children.len(), 2);
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("条目 1 应构造 Layer 节点");
    };
    assert_eq!(layer.name, "路");
    assert!(layer.visible);
    assert_eq!(
        layer
            .source
            .as_ref()
            .and_then(|source| source.connection.as_deref()),
        Some("JZD")
    );
    // 回引条目复用同对象节点（与首个节点完全一致）。
    assert_eq!(frame.children[1], frame.children[0]);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("回引（键 77）命中先前已解析对象"))
    );
    // 条目 1 体前缀之后的 2 字节保留为未知字段。
    assert!(
        frame
            .unknown_fields
            .iter()
            .any(|unknown| unknown.bytes == vec![0xaa, 0xaa])
    );
    // 显示范围与活动索引正常到达/读取。
    let extent = frame.extent.expect("后缀应到达 WKSEnvelope");
    assert_eq!(
        (extent.xmin, extent.ymin, extent.xmax, extent.ymax),
        (1.0, 2.0, 3.0, 4.0)
    );
    assert_eq!(report.layer_list.as_ref().unwrap().active_index, Some(-1));
}
