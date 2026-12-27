use mxd2qgz::{
    layers::{
        basemap_layer::BASEMAP_LAYER_CLASS_ID,
        composite_graphics::{
            COMPOSITE_GRAPHICS_LAYER_CLASS_ID, read_composite_graphics_layer_prefix_10_1,
        },
        layer_list::read_layer_list_10_1,
    },
    maps::map_object::MAP_CLASS_ID,
    objects::spatial_reference::{
        PROJECTED_COORDINATE_SYSTEM_CLASS_ID, read_projected_coordinate_system_10_1,
    },
    storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1},
    stream::{native_string::read_string_10_1, reader::Reader},
};
use std::io::Read;

#[test]
#[ignore = "需要本地 10.1 安装介质 Africa.mxd"]
fn basemap_embedded_map_uses_shared_reference_table() {
    let mut doc = cfb::open("temp/arcmap101-media-mxd/Africa.mxd").unwrap();
    let mut bytes = Vec::new();
    doc.open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    let mut r = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert_eq!(r.read_u32_le().unwrap(), 1);
    assert!(matches!(
        read_object_entry_10_1(&mut r, &mut refs).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: MAP_CLASS_ID,
            ..
        }
    ));
    r.read_u16_le().unwrap();
    read_string_10_1(&mut r, 1_000_000).unwrap();
    read_string_10_1(&mut r, 1_000_000).unwrap();
    assert!(matches!(
        read_object_entry_10_1(&mut r, &mut refs).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
            key: 39
        }
    ));
    read_projected_coordinate_system_10_1(&mut r, 1_000_000).unwrap();
    assert_eq!(r.read_u32_le().unwrap(), 1);
    assert_eq!(r.read_u16_le().unwrap(), 3);
    r.read_bytes(8).unwrap();
    assert!(matches!(
        read_object_entry_10_1(&mut r, &mut refs).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: BASEMAP_LAYER_CLASS_ID,
            key: 40
        }
    ));
    let mut p = r.clone();
    let mut t = refs.clone();
    assert_eq!(p.read_u16_le().unwrap(), 11);
    read_string_10_1(&mut p, 1_000_000).unwrap();
    p.read_bytes(4 + 18 + 16).unwrap();
    assert!(matches!(
        read_object_entry_10_1(&mut p, &mut t).unwrap(),
        ObjectEntry10_1::BackReference { key: 39, .. }
    ));
    assert!(matches!(
        read_object_entry_10_1(&mut p, &mut t).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: mxd2qgz::layers::basemap_layer::ARRAY_OF_I_SHADER_CLASS_ID,
            key: 41
        }
    ));
    assert_eq!(p.read_u16_le().unwrap(), 1);
    assert_eq!(p.read_u32_le().unwrap(), 0);
    p.read_bytes(2).unwrap();
    assert_eq!(p.read_u32_le().unwrap(), 6);
    assert_eq!(p.read_u16_le().unwrap(), 2);
    p.read_bytes(8).unwrap();
    assert_eq!(
        read_object_entry_10_1(&mut p, &mut t).unwrap(),
        ObjectEntry10_1::Null
    );
    assert_eq!(p.read_u32_le().unwrap(), 2);
    assert_eq!(p.position(), 0x2ae);
    assert!(matches!(
        read_object_entry_10_1(&mut p, &mut t).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID,
            key: 42
        }
    ));
    let f =
        mxd2qgz::layers::feature_layer::read_feature_layer_prefix_10_1(&mut p, 1_000_000, &mut t)
            .unwrap();
    assert!(matches!(
        f.stop,
        mxd2qgz::layers::feature_layer::FeatureLayerStop10_1::Successor(
            mxd2qgz::layers::feature_layer_tail::SuccessorStop10_1::TailCompleted
        )
    ));
    assert_eq!(p.position(), 0x145d);
    let successor = f.successor.unwrap();
    assert_eq!(successor.field_info_count, 6);
    let fields: Vec<_> = successor
        .field_infos
        .iter()
        .map(|item| match &item.slot {
            mxd2qgz::layers::feature_layer_tail::FieldInfoEntry10_1::FieldInfo(body)
                if body.stop.is_none() =>
            {
                (body.key, body.version)
            }
            _ => panic!("FieldInfo 体未完整读取"),
        })
        .collect();
    assert_eq!(
        fields,
        [(61, 4), (62, 4), (63, 4), (65, 4), (66, 4), (68, 4)]
    );
    assert!(
        matches!(successor.envelope_2, Some(mxd2qgz::layers::annotate_props::EnvelopeSlot10_1::Envelope(ref body)) if body.version == 3)
    );
    let (mut r, mut refs) = (p, t);
    assert!(matches!(
        read_object_entry_10_1(&mut r, &mut refs).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: MAP_CLASS_ID,
            key: 91
        }
    ));
    assert_eq!(r.read_u16_le().unwrap(), 51);
    read_string_10_1(&mut r, 1_000_000).unwrap();
    read_string_10_1(&mut r, 1_000_000).unwrap();
    assert!(matches!(
        read_object_entry_10_1(&mut r, &mut refs).unwrap(),
        ObjectEntry10_1::BackReference {
            class_id: PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
            key: 39
        }
    ));
    assert_eq!(r.position(), 0x14b9);
    let list = read_layer_list_10_1(&mut r, 1_000_000, &mut refs).unwrap();
    assert_eq!(list.count, 0);
    assert!(list.entries.is_empty());
    assert_eq!(list.active_index, Some(-1));
    assert_eq!(r.position(), 0x14c1);
    assert!(matches!(
        read_object_entry_10_1(&mut r, &mut refs).unwrap(),
        ObjectEntry10_1::NewObject {
            class_id: COMPOSITE_GRAPHICS_LAYER_CLASS_ID,
            key: 92
        }
    ));
    let body = read_composite_graphics_layer_prefix_10_1(&mut r, 1_000_000, &mut refs).unwrap();
    assert_eq!(
        body.stop,
        mxd2qgz::layers::composite_graphics::CompositeGraphicsLayerStop10_1::Completed
    );
    assert_eq!(r.position(), 0x1581);
    assert_eq!(r.read_u32_le().unwrap(), 0);
    r.read_bytes(32 + 8).unwrap();
    assert_eq!(r.position(), 0x15ad);
    assert_eq!(
        read_object_entry_10_1(&mut r, &mut refs).unwrap(),
        ObjectEntry10_1::Null
    );
    assert_eq!(r.position(), 0x15bd);
}

#[test]
fn ordinary_wms_layer_list_reads_reference_and_active_index() {
    use mxd2qgz::layers::layer_list::LayerBodyPrefix10_1;

    const WMS_LAYER_CLASS_ID: [u8; 16] = [
        0xf6, 0xa8, 0x0d, 0x5b, 0x43, 0x5e, 0xae, 0x40, 0x98, 0x71, 0x56, 0xba, 0x33, 0x93, 0x6f,
        0x30,
    ];

    let empty = [2, 0, 0, 0, 0, 0];
    let mut bytes = 2_i32.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(WMS_LAYER_CLASS_ID);
    bytes.extend(41_u32.to_le_bytes());
    bytes.extend(5_i16.to_le_bytes());
    bytes.extend(empty.repeat(2));
    bytes.extend([0; 6]);
    bytes.extend(empty);
    bytes.extend(7_i16.to_le_bytes());
    bytes.extend(empty);
    bytes.extend(8_i16.to_le_bytes());
    bytes.extend(9_f64.to_le_bytes());
    bytes.extend(10_i32.to_le_bytes());
    let body_end = bytes.len();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(WMS_LAYER_CLASS_ID);
    bytes.extend(41_u32.to_le_bytes());
    bytes.extend(1_i32.to_le_bytes());
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let list = read_layer_list_10_1(&mut reader, 4096, &mut refs).unwrap();
    let [definition, reference] = list.entries.as_slice() else {
        panic!("应读取图层定义和回引");
    };
    assert!(
        matches!(&definition.parsed, Some(LayerBodyPrefix10_1::WmsLayer(layer))
        if layer.tail_v5 == Some((8, 9.0, 10)))
    );
    assert_eq!(reference.offset, body_end);
    assert!(matches!(
        reference.object,
        mxd2qgz::layers::layer_list::LayerEntryObject::Entry(ObjectEntry10_1::BackReference {
            key: 41,
            ..
        })
    ));
    assert_eq!(list.active_index, Some(1));
    assert!(list.stop.is_none());
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    let mut reader = Reader::new(&bytes[..body_end - 1]);
    let mut refs = RefTable10_1::new();
    let list = read_layer_list_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert!(list.stop.is_some());
    assert!(list.active_index.is_none());
    assert_eq!(reader.position(), 4 + 2 + 20);
}

#[test]
fn ordinary_wms_group_reads_nested_layer_and_active_index() {
    use mxd2qgz::layers::layer_list::LayerBodyPrefix10_1;

    const WMS_GROUP: [u8; 16] = 0x62ba77f6_a77c_0a40_9c59_62930a282ceb_u128.to_be_bytes();
    const WMS_LAYER: [u8; 16] = [
        0xf6, 0xa8, 0x0d, 0x5b, 0x43, 0x5e, 0xae, 0x40, 0x98, 0x71, 0x56, 0xba, 0x33, 0x93, 0x6f,
        0x30,
    ];
    let empty = [2, 0, 0, 0, 0, 0];
    let mut bytes = 1_i32.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(WMS_GROUP);
    bytes.extend(41_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(empty);
    bytes.extend([0; 6 + 16]);
    bytes.extend(1_i32.to_le_bytes());
    bytes.extend(WMS_LAYER);
    bytes.extend(42_u32.to_le_bytes());
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(empty.repeat(2));
    bytes.extend([0; 6]);
    bytes.extend([0; 2 + 16 + 8]);
    bytes.extend(empty);
    bytes.extend([0; 16]);
    let end = bytes.len();
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let list = read_layer_list_10_1(&mut reader, 4096, &mut refs).unwrap();
    let Some(LayerBodyPrefix10_1::WmsGroupLayer(group)) = &list.entries[0].parsed else {
        panic!("应读取 WMSGroupLayer");
    };
    assert_eq!(group.children.len(), 1);
    assert!(matches!(
        group.children[0].1.as_ref(),
        Some(LayerBodyPrefix10_1::WmsLayer(_))
    ));
    assert!(refs.contains(41) && refs.contains(42));
    assert_eq!(list.active_index, Some(0));
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    let list = read_layer_list_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert!(list.stop.is_some());
    assert!(refs.contains(41) && !refs.contains(42));
    assert_eq!(reader.position(), 26);
}

#[test]
fn ordinary_wms_map_layer_v6_reaches_active_index() {
    use mxd2qgz::layers::layer_list::LayerBodyPrefix10_1;

    const WMS_MAP: [u8; 16] = [
        0xc0, 0x56, 0x8a, 0xe3, 0xbd, 0xd5, 0x99, 0x48, 0xb0, 0x89, 0xc8, 0xed, 0x4e, 0x38, 0xb7,
        0x7f,
    ];
    let empty = [2, 0, 0, 0, 0, 0];
    let mut bytes = 1_i32.to_le_bytes().to_vec();
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend(WMS_MAP);
    bytes.extend(41_u32.to_le_bytes());
    bytes.extend(6_u16.to_le_bytes());
    bytes.extend([0; 16]);
    bytes.extend(empty);
    bytes.extend([0; 8 + 16 + 8 + 8 + 4 + 2]);
    bytes.extend(empty);
    bytes.extend([0; 32 + 4 + 16]);
    bytes.extend(7_i32.to_le_bytes());
    bytes.extend(8_i16.to_le_bytes());
    bytes.extend(9_f64.to_le_bytes());
    bytes.extend(10_i32.to_le_bytes());
    bytes.extend(11_f64.to_le_bytes());
    bytes.extend(12_i32.to_le_bytes());
    let end = bytes.len();
    bytes.extend(0_i32.to_le_bytes());
    bytes.push(0xa5);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let list = read_layer_list_10_1(&mut reader, 4096, &mut refs).unwrap();
    let Some(LayerBodyPrefix10_1::WmsMapLayer(layer)) = &list.entries[0].parsed else {
        panic!("应读取 WMSMapLayer");
    };
    assert_eq!(layer.version, 6);
    assert_eq!(layer.tail_v5, Some((8, 9.0, 10)));
    assert_eq!(layer.tail_v6, Some((11.0, 12)));
    assert_eq!(list.active_index, Some(0));
    assert!(list.stop.is_none());
    assert_eq!(reader.read_bytes(1).unwrap(), &[0xa5]);

    let mut reader = Reader::new(&bytes[..end - 1]);
    let mut refs = RefTable10_1::new();
    let list = read_layer_list_10_1(&mut reader, 4096, &mut refs).unwrap();
    assert!(list.stop.is_some());
    assert!(list.active_index.is_none());
    assert_eq!(reader.position(), 26);
}
