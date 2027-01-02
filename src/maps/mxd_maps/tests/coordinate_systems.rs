use super::*;

#[test]
fn map_tail_envelopes_supply_crs_to_the_session() {
    use crate::maps::map_object::{MapGeometryBody10_1, ObjectSlot10_1};
    use crate::objects::envelope::{ENVELOPE_CLASS_ID, read_envelope_10_1};

    let mut bytes = frame_body("地图", "", "PROJCS[\"Map CRS\"]");
    bytes.extend(suffix_chain());
    let mut suffix =
        read_map_suffix_10_1(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new()).unwrap();
    let make_envelope = |key: u32| {
        let mut bytes = 3_u16.to_le_bytes().to_vec();
        bytes.extend([0; 32 + 4]);
        bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
        bytes.extend(key.to_le_bytes());
        bytes.extend(pcs_body(&format!("PROJCS[\"CRS {key}\"]")));
        read_envelope_10_1(&mut Reader::new(&bytes), 1024, &mut RefTable10_1::new()).unwrap()
    };
    suffix.post_illumination_geometry = Some((
        ObjectSlot10_1 {
            offset: 0,
            entry: ObjectEntry10_1::NewObject {
                class_id: ENVELOPE_CLASS_ID,
                key: 80,
            },
        },
        Some(MapGeometryBody10_1::Envelope(make_envelope(91))),
    ));
    suffix.post_border_tail.envelope_314_parsed = Some(make_envelope(92));
    suffix.post_border_tail.scale_envelope_bodies =
        std::array::from_fn(|index| Some(make_envelope(93 + index as u32)));

    let mut coordinates = MapCoordinates::new();
    cache_map_envelope_crs(&suffix, &mut coordinates);
    assert_eq!(coordinates.len(), 6);
    for key in 91..=96 {
        assert_eq!(
            coordinates[&key].definition,
            format!("PROJCS[\"CRS {key}\"]")
        );
    }
}

#[test]
fn later_map_can_reference_crs_defined_in_earlier_map_extent() {
    use crate::objects::envelope::ENVELOPE_CLASS_ID;

    let mut first = frame_body("第一个数据框", "", "PROJCS[\"First CRS\"]");
    first[..2].copy_from_slice(&0_u16.to_le_bytes());
    let suffix = suffix_chain();
    first.extend([0; 12]);
    first.extend(&suffix[8..suffix.len() - 20]);
    first.extend(ENVELOPE_CLASS_ID);
    first.extend(75_u32.to_le_bytes());
    first.extend(3_u16.to_le_bytes());
    first.extend([0; 32 + 4]);
    first.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    first.extend(76_u32.to_le_bytes());
    first.extend(pcs_body("PROJCS[\"Extent CRS\"]"));
    first.extend([0; 4 + 18 + 32]);

    let mut second = 0_u16.to_le_bytes().to_vec();
    second.extend(encoded("第二个数据框"));
    second.extend(encoded(""));
    second.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    second.extend(76_u32.to_le_bytes());
    second.extend([0; 12]);
    second.extend(&suffix[8..]);
    second.extend([0; 18 + 32]);
    let mut stream = maps_stream(2, &first, &[]);
    stream.extend(MAP_CLASS_ID);
    stream.extend(77_u32.to_le_bytes());
    stream.extend(second);
    stream.extend(0_i32.to_le_bytes());

    let report = parse_maps_10_1(&stream).unwrap();
    let frames = &report.map.frames;
    assert_eq!(frames.len(), 2);
    assert_eq!(
        frames[0].crs.as_ref().unwrap().definition,
        "PROJCS[\"First CRS\"]"
    );
    assert_eq!(
        frames[1].crs.as_ref().unwrap().definition,
        "PROJCS[\"Extent CRS\"]"
    );
}

#[test]
fn later_map_reuses_coordinate_system_from_registered_key() {
    let mut first = frame_body("第一个数据框", "", "PROJCS[\"CGCS2000\"]");
    first[..2].copy_from_slice(&0_u16.to_le_bytes());
    let mut legacy_suffix = vec![0; 12];
    legacy_suffix.extend(&suffix_chain()[8..]);
    legacy_suffix.extend([0; 18 + 32]);
    first.extend(&legacy_suffix);

    let mut second = 0_u16.to_le_bytes().to_vec();
    second.extend(encoded("第二个数据框"));
    second.extend(encoded(""));
    second.extend(MAP_CLASS_ID);
    second.extend(SAMPLE_PCS_KEY.to_le_bytes());
    second.extend(&legacy_suffix);

    let mut stream = maps_stream(2, &first, &[]);
    stream.extend(MAP_CLASS_ID);
    stream.extend(0x2b_u32.to_le_bytes());
    stream.extend(second);
    stream.extend(0_i32.to_le_bytes());

    let report = parse_maps_10_1(&stream).unwrap();
    let frames = &report.map.frames;
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[1].name, "第二个数据框");
    assert!(frames[0].crs.is_some());
    assert_eq!(frames[1].crs, frames[0].crs);
}

#[test]
fn fills_names_wkt_extent_and_preserves_unknown_tail() {
    let tail = [0xaa, 0xbb, 0xcc];
    let stream = sample_stream(&tail);
    let report = parse_maps_10_1(&stream).unwrap();

    assert_eq!(report.count, 1);
    assert_eq!(report.map.frames.len(), 1);
    let frame = &report.map.frames[0];
    assert_eq!(frame.name, "新建数据框");
    assert_eq!(frame.secondary_name.as_deref(), Some(""));
    // 图层列表计数 0：无可解析条目，children 保持空，不伪造节点。
    assert_eq!(frame.children, []);
    // WKSEnvelope 到达：extent 按写方向确定的 [XMin,YMin,XMax,YMax] 填充。
    let extent = frame.extent.expect("完整后缀链应到达 WKSEnvelope");
    assert_eq!(extent.xmin, 37392944.284);
    assert_eq!(extent.ymin, 2520083.2851);
    assert_eq!(extent.xmax, 37394230.529);
    assert_eq!(extent.ymax, 2520951.8351);
    let crs = frame.crs.as_ref().unwrap();
    assert_eq!(crs.definition, "PROJCS[\"CGCS2000\"]");
    let projected = crs.projected.as_ref().expect("PCS 体字段应进入模型");
    assert_eq!(projected.save_version, 6);
    assert_eq!(projected.domains, Some([vec![], vec![], vec![], vec![]]));
    assert_eq!(projected.vertical_flag, Some(0));
    assert_eq!(projected.precision_flags, Some(1));
    assert_eq!(projected.precision_doubles, Some(SAMPLE_SEVEN_DOUBLES));
    assert_eq!(projected.trailing_doubles, Some(SAMPLE_THREE_DOUBLES));
    assert_eq!(crs.unknown_fields, []);
    // 图层列表为空（计数 0）：除尾部外没有其他未知体；尾部起点是书签
    // 计数之后的停止点。
    assert_eq!(frame.unknown_fields.len(), 1);
    let unknown = &frame.unknown_fields[0];
    assert_eq!(unknown.stream, "/Maps");
    assert_eq!(unknown.offset as usize, stream.len() - tail.len());
    assert_eq!(unknown.bytes, tail);
    // 报告携带图层列表（活动索引放报告不放模型）。
    let list = report.layer_list.as_ref().unwrap();
    assert_eq!(list.count, 0);
    assert_eq!(list.entries, []);
    assert_eq!(list.active_index, Some(-1));
    assert_eq!(list.stop, None);
    assert_eq!(report.version_candidates, Vec::<String>::new());
    // 工程名称与根级未知字段均未确认。
    assert_eq!(report.map.name, None);
    assert_eq!(report.map.unknown_fields, []);
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("图层列表候选"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("活动图层索引原始值 -1"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("显示范围"))
    );
    assert!(
        report
            .diagnostics
            .iter()
            .any(|note| note.contains("书签计数 0"))
    );
}

#[test]
fn envelope_crs_back_reference_requires_matching_key_and_class() {
    let map_crs = CoordinateSystem {
        definition: "GEOGCS[\"Map CRS\"]".to_string(),
        projected: None,
        unknown_fields: Vec::new(),
    };
    let reference = crate::objects::envelope::SpatialReferenceEntry10_1::BackReference {
        class_id: crate::objects::spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID,
        key: SAMPLE_PCS_KEY,
    };
    let mut map_coordinates = MapCoordinates::from([(SAMPLE_PCS_KEY, map_crs.clone())]);
    let mut diagnostics = Vec::new();
    let matched =
        envelope_reference_to_model(Some(&reference), &mut map_coordinates, 0, &mut diagnostics);
    assert_eq!(matched, Some(map_crs.clone()));

    let mismatched = envelope_reference_to_model(
        Some(&reference),
        &mut MapCoordinates::from([(SAMPLE_PCS_KEY + 1, map_crs.clone())]),
        0,
        &mut diagnostics,
    );
    assert_eq!(mismatched, None);
    assert!(diagnostics.iter().any(|note| note.contains("不匹配")));

    // 同键但不同类也不能复用 Map CRS。
    let wrong_class = crate::objects::envelope::SpatialReferenceEntry10_1::BackReference {
        class_id: crate::objects::spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
        key: SAMPLE_PCS_KEY,
    };
    assert_eq!(
        envelope_reference_to_model(
            Some(&wrong_class),
            &mut map_coordinates,
            0,
            &mut diagnostics,
        ),
        None
    );
}

#[test]
fn envelope_inline_crs_is_available_to_later_references() {
    use crate::objects::envelope::SpatialReferenceEntry10_1;

    let bytes = pcs_body("PROJCS[\"Layer CRS\"]");
    let body = crate::objects::spatial_reference::read_projected_coordinate_system_10_1(
        &mut Reader::new(&bytes),
        MAX_FIELD_BYTES,
    )
    .unwrap();
    let reference = SpatialReferenceEntry10_1::Projected {
        key: 81,
        body: body.clone(),
    };
    let mut coordinates = MapCoordinates::new();
    let mut diagnostics = Vec::new();
    let crs = envelope_reference_to_model(Some(&reference), &mut coordinates, 0, &mut diagnostics)
        .unwrap();
    assert_eq!(crs.definition, body.wkt);
    assert_eq!(
        crs.projected.as_ref().unwrap().precision_doubles,
        body.precision.map(|p| p.doubles)
    );
    let reference = SpatialReferenceEntry10_1::BackReference {
        class_id: PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
        key: 81,
    };
    assert_eq!(
        envelope_reference_to_model(Some(&reference), &mut coordinates, 1, &mut diagnostics),
        Some(crs)
    );
    assert!(diagnostics.is_empty());
    let map_crs = CoordinateSystem {
        definition: "GEOGCS[\"Map CRS\"]".to_string(),
        projected: None,
        unknown_fields: Vec::new(),
    };
    assert_eq!(
        envelope_reference_to_model(
            Some(&SpatialReferenceEntry10_1::Null),
            &mut MapCoordinates::from([(SAMPLE_PCS_KEY, map_crs)]),
            0,
            &mut diagnostics,
        ),
        None
    );
}

#[test]
fn map_extent_envelope_is_cached_only_after_its_body_is_complete() {
    use crate::objects::envelope::{ENVELOPE_CLASS_ID, SpatialReferenceEntry10_1};

    let mut bytes = frame_body("地图", "", "PROJCS[\"Map CRS\"]");
    let suffix = suffix_chain();
    bytes.extend(&suffix[..suffix.len() - 20]);
    bytes.extend(ENVELOPE_CLASS_ID);
    let key = 75_u32;
    bytes.extend(key.to_le_bytes());
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend([0; 32 + 4]);
    bytes.extend(PROJECTED_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(SAMPLE_PCS_KEY.to_le_bytes());
    let body_end = bytes.len();
    bytes.extend(0_i32.to_le_bytes());

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..body_end - 1]);
    read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    assert!(refs.cached_envelope(key).is_none());
    assert!(!refs.contains(key));
    assert!(refs.contains(SAMPLE_PCS_KEY));

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let suffix = read_map_suffix_10_1(&mut reader, 1024, &mut refs).unwrap();
    let cached = refs.cached_envelope(key).unwrap();
    assert_eq!(
        suffix.envelope_object_parsed.as_ref(),
        Some(cached.as_ref())
    );
    assert!(matches!(
        cached.spatial_reference,
        Some(SpatialReferenceEntry10_1::BackReference {
            key: SAMPLE_PCS_KEY,
            ..
        })
    ));
}

#[test]
fn feature_layer_crs_is_restored_from_an_earlier_envelope() {
    use crate::objects::envelope::{ENVELOPE_CLASS_ID, read_envelope_10_1};

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut document.open_stream("/Maps").unwrap(), &mut bytes).unwrap();
    let slot = 0x122b;
    assert_eq!(&bytes[slot..slot + 16], &ENVELOPE_CLASS_ID);
    let mut reader = Reader::new(&bytes).reposition_to(slot + 20);
    read_envelope_10_1(&mut reader, 1 << 20, &mut RefTable10_1::new()).unwrap();
    let end = reader.position();

    // 将 FeatureLayer 的范围槽改为回引先前 LELP 的包络（键 74）。
    bytes[slot..slot + 16].copy_from_slice(&MAP_CLASS_ID);
    bytes[slot + 16..slot + 20].copy_from_slice(&74_u32.to_le_bytes());
    bytes.drain(slot + 20..end);
    let report = parse_maps_10_1(&bytes).unwrap();
    let frame = &report.map.frames[0];
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("首节点应为 FDO 关联要素图层");
    };
    assert!(layer.crs.is_some());
    assert_eq!(layer.crs, frame.crs);

    // 同一位置回引 Map 空间参考实例，即使头部声称为 Envelope，也须停在该槽。
    bytes[slot..slot + 16].copy_from_slice(&ENVELOPE_CLASS_ID);
    bytes[slot + 16..slot + 20].copy_from_slice(&30_u32.to_le_bytes());
    let report = parse_maps_10_1(&bytes).unwrap();
    let frame = &report.map.frames[0];
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("首节点应保留 FDO 关联要素图层前缀");
    };
    assert!(layer.crs.is_none());
}

#[test]
fn layer_envelope_can_reference_a_different_data_frame_crs() {
    let mut first = frame_body("", "", "PROJCS[\"Earlier CRS\"]");
    first[..2].copy_from_slice(&0_u16.to_le_bytes());
    let header = 2 + 2 * encoded("").len();
    let earlier_key = 50_000_u32;
    first[header + 16..header + 20].copy_from_slice(&earlier_key.to_le_bytes());
    first.extend([0; 12]);
    first.extend(&suffix_chain()[8..]);
    first.extend([0; 18 + 32]);
    let mut stream = maps_stream(2, &first, &[]);
    stream[20..24].copy_from_slice(&50_001_u32.to_le_bytes());

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut sample = Vec::new();
    std::io::Read::read_to_end(&mut document.open_stream("/Maps").unwrap(), &mut sample).unwrap();
    let slot = 0x122b + 20 + 2 + 32 + 4;
    assert_eq!(
        u16::from_le_bytes(sample[0x123f..0x1241].try_into().unwrap()),
        3
    );
    assert_eq!(
        &sample[slot..slot + 16],
        &PROJECTED_COORDINATE_SYSTEM_CLASS_ID
    );
    let mut reader = Reader::new(&sample).reposition_to(slot + 20);
    crate::objects::spatial_reference::read_projected_coordinate_system_10_1(
        &mut reader,
        MAX_FIELD_BYTES,
    )
    .unwrap();
    let end = reader.position();
    sample[slot + 16..slot + 20].copy_from_slice(&earlier_key.to_le_bytes());
    sample.drain(slot + 20..end);
    stream.extend(&sample[4..]);

    let report = parse_maps_10_1(&stream).unwrap();
    let frames = &report.map.frames;
    assert_eq!(frames.len(), 2);
    let LayerNode::Layer(layer) = &frames[1].children[0] else {
        panic!("首节点应为 FDO 关联要素图层");
    };
    assert!(frames[0].crs.is_some());
    assert_ne!(frames[0].crs, frames[1].crs);
    assert_eq!(layer.crs, frames[0].crs, "{:#?}", report.diagnostics);
}

#[test]
fn reference_sample_associated_layer_crs_reaches_model() {
    // 仅检查仓库样本的解析接线，不代表 ArcMap/QGIS 软件验收。
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/测试底图.mxd");
    let mut document = cfb::open(path).unwrap();
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut document.open_stream("/Maps").unwrap(), &mut bytes).unwrap();
    let report = parse_maps_10_1(&bytes).unwrap();
    let list = report.layer_list.as_ref().expect("应解析图层列表");
    assert_eq!(list.entries.len(), 6, "FDO 完整消费后应继续读取后续图层");
    assert_eq!(list.entries[1].offset, 0x2d22);
    assert_eq!(list.active_index, Some(-1));
    let Some(LayerBodyPrefix10_1::FdoGraphicsLayer(fdo)) = &list.entries[0].parsed else {
        panic!("首个图层应为已解析的 FDO 对象");
    };
    assert!(fdo.completion().is_some());
    assert_eq!(
        fdo.fdo_tail
            .as_ref()
            .unwrap()
            .sublayers
            .as_ref()
            .unwrap()
            .len(),
        1
    );
    let frame = &report.map.frames[0];
    let LayerNode::Layer(layer) = &frame.children[0] else {
        panic!("参考样本首节点应为 FDO 关联要素图层");
    };
    let crs = layer.crs.as_ref().expect("已解析 Envelope 应提供图层 CRS");
    assert!(!crs.definition.is_empty());
    assert!(crs.projected.is_some());
    let model_rasters = &frame.children[frame.children.len() - 2..];
    for ((index, expected_visible), model_node) in
        [(4, false), (5, true)].into_iter().zip(model_rasters)
    {
        let Some(LayerBodyPrefix10_1::RasterLayer(raster)) = &list.entries[index].parsed else {
            panic!("参考样本应读取栅格图层前缀");
        };
        let LayerNode::Layer(node) = model_node else {
            panic!("栅格应成为叶节点");
        };
        assert!(!node.name.is_empty());
        assert_eq!(node.name, raster.first_string);
        assert_eq!(node.visible, expected_visible);
        let mut with_empty_slots = raster.clone();
        let empty = crate::layers::raster_layer::RasterLayerName10_1 {
            entry: ObjectEntry10_1::Null,
            body: None,
            source_reference: None,
            suffix: Some(String::new()),
            legacy: None,
        };
        with_empty_slots.names.insert(0, empty.clone());
        with_empty_slots.names.push(empty);
        assert_eq!(
            raster_node(
                &with_empty_slots,
                index,
                Some(list.entries[index].offset as u64),
                &mut Vec::new()
            ),
            Some(model_node.clone()),
        );
        let mut second_name = with_empty_slots.names[1].clone();
        let ObjectEntry10_1::NewObject { class_id, key } = second_name.entry else {
            panic!("参考工程应首次定义栅格名称");
        };
        second_name.entry = ObjectEntry10_1::BackReference {
            class_id,
            key: key + 100,
        };
        second_name.body = None;
        second_name.source_reference = None;
        with_empty_slots.names.push(second_name);
        let mut multi_diagnostics = Vec::new();
        let Some(LayerNode::Layer(multi)) = raster_node(
            &with_empty_slots,
            index,
            Some(list.entries[index].offset as u64),
            &mut multi_diagnostics,
        ) else {
            panic!("多名称栅格应保留图层节点");
        };
        assert!(multi.source.is_none());
        assert_eq!(multi.raster_band_sources.len(), 2);
        assert_eq!(multi.raster_band_sources[0].object_key, key);
        assert_eq!(multi.raster_band_sources[0].source, node.source);
        assert_eq!(multi.raster_band_sources[1].object_key, key + 100);
        assert_eq!(multi.raster_band_sources[1].source, None);
        assert!(
            multi_diagnostics
                .iter()
                .any(|note| note.contains("逐项打开并追加波段"))
        );
        use crate::layers::raster_dataset_name::{
            RASTER_BAND_COLLECTION_NAME_CLASS_ID, RasterBandCollectionName10_1,
            RasterDatasetNameEntryBody10_1, RasterNameSlot10_1,
        };
        let mut with_legacy_band = raster.clone();
        with_legacy_band.version = 8;
        with_legacy_band.names[0].legacy = Some((1, Some(2)));
        let Some(LayerNode::Layer(legacy_band)) = raster_node(
            &with_legacy_band,
            index,
            Some(list.entries[index].offset as u64),
            &mut Vec::new(),
        ) else {
            panic!("旧版波段选择应保留图层节点");
        };
        assert!(legacy_band.source.is_none());
        assert_eq!(legacy_band.raster_band_sources.len(), 1);
        assert_eq!(
            legacy_band.raster_band_sources[0].band_indices.as_deref(),
            Some(&[2][..])
        );
        assert_eq!(legacy_band.raster_band_sources[0].source, node.source);

        let mut with_band_reference = raster.clone();
        let band = &mut with_band_reference.names[0];
        band.entry = ObjectEntry10_1::BackReference {
            class_id: crate::layers::raster_dataset_name::RASTER_BAND_NAME_CLASS_ID,
            key: key + 100,
        };
        band.body = None;
        band.source_reference.as_mut().unwrap().band_name = Some("Band_2".into());
        let Some(LayerNode::Layer(single_band)) = raster_node(
            &with_band_reference,
            index,
            Some(list.entries[index].offset as u64),
            &mut Vec::new(),
        ) else {
            panic!("波段名称回引应保留图层节点");
        };
        assert!(single_band.source.is_none());
        assert_eq!(single_band.raster_band_sources.len(), 1);
        assert_eq!(
            single_band.raster_band_sources[0].band_name.as_deref(),
            Some("Band_2")
        );
        assert_eq!(single_band.raster_band_sources[0].source, node.source);

        let mut with_collection = raster.clone();
        let name = &mut with_collection.names[0];
        name.body = Some(RasterDatasetNameEntryBody10_1::BandCollection(Box::new(
            RasterBandCollectionName10_1 {
                version: 1,
                text: String::new(),
                name: RasterNameSlot10_1 {
                    entry: name.entry,
                    body: name.body.take(),
                },
                array_entry: ObjectEntry10_1::Null,
                array: Some((1, vec![2, 0, 2])),
            },
        )));
        name.entry = ObjectEntry10_1::NewObject {
            class_id: RASTER_BAND_COLLECTION_NAME_CLASS_ID,
            key: key + 100,
        };
        let Some(LayerNode::Layer(collection)) = raster_node(
            &with_collection,
            index,
            Some(list.entries[index].offset as u64),
            &mut Vec::new(),
        ) else {
            panic!("波段集合应保留图层节点");
        };
        assert!(collection.source.is_none());
        assert_eq!(collection.raster_band_sources.len(), 1);
        assert_eq!(
            collection.raster_band_sources[0].band_indices.as_deref(),
            Some(&[2, 0, 2][..])
        );
        assert_eq!(collection.raster_band_sources[0].source, node.source);
        let source = node.source.as_ref().expect("栅格名称应提供工作空间路径");
        assert!(source.path.as_deref().is_some_and(|path| !path.is_empty()));
        let name = match &raster.names[0].body {
            Some(crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1::Dataset(name)) => name.as_ref(),
            Some(crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1::FileGeodatabase { name, .. }) => &name.delegated_name,
            other => panic!("参考样本栅格名称体类型异常：{other:?}"),
        };
        assert_eq!(
            source.connection.as_deref(),
            name.strings.as_ref().map(|strings| strings[0].as_str())
        );
        assert!(
            source
                .connection
                .as_deref()
                .is_some_and(|name| !name.is_empty())
        );
        let tail = raster.tail.as_ref().expect("参考样本栅格图层应读到体末尾");
        assert_eq!(list.entries[index].body.unwrap().len, 0);
        assert_eq!(tail.raster_io.as_ref().unwrap().shorts_35_to_37, [0, 0, 0]);
        assert!(f64::from_bits(tail.wks_bits.unwrap()[0]).is_nan());
        let time = tail.time.as_ref().unwrap();
        assert_eq!(
            (
                time.data.version,
                time.display.version,
                time.dimension.version
            ),
            (2, 1, 1)
        );
        assert_eq!((time.display.int_a, time.display.int_b), (4, 8));
    }
    let Some(LayerBodyPrefix10_1::RasterLayer(raster)) = &list.entries[5].parsed else {
        unreachable!();
    };
    use crate::layers::raster_dataset_name::RasterDatasetNameEntryBody10_1;
    let Some(RasterDatasetNameEntryBody10_1::Dataset(name)) = &raster.names[0].body else {
        panic!("普通栅格名称体应已消费");
    };
    assert_eq!(name.key, 1545);
    assert!(name.stop.is_none());
    use crate::layers::raster_renderer::RasterRendererPrefix10_1::{Colormap, Rgb};
    use crate::layers::raster_renderer::{PansharpeningSlot10_1, RasterHistogramSlot10_1};
    assert!(matches!(
        raster.renderer.as_ref().and_then(|slot| slot.body.as_ref()),
        Some(Rgb { version: 9, bands: [0, 1, 2], tail: Some(tail), stop: None, .. })
            if tail.double_arrays.len() == 4 && tail.shared.version == 9
                && tail.pansharpening == Some(PansharpeningSlot10_1::Null)
                && tail.histograms.iter().all(|slot| matches!(slot,
                    Some(RasterHistogramSlot10_1::Histogram(histogram))
                        if histogram.bins.len() == 256
                            && histogram.additional_bins.as_ref().is_some_and(|bins| bins.len() == 4)
                ))
    ));
    assert_eq!(list.entries[5].body.unwrap().offset, 0x16fb6);
    let Some(LayerBodyPrefix10_1::RasterLayer(raster)) = &list.entries[4].parsed else {
        unreachable!();
    };
    assert!(matches!(
        raster.renderer.as_ref().and_then(|slot| slot.body.as_ref()),
        Some(Colormap { version: 3, palette_values, tail: Some(tail), stop: None, .. })
            if palette_values.iter().copied().eq(0..256) && tail.shared.version == 9
    ));
    assert_eq!(list.entries[4].body.unwrap().offset, 0x145a3);
}
