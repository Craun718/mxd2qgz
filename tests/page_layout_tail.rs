use mxd2qgz::{
    maps::{mxd_maps::parse_mxd_streams_10_1, page_layout_tail::read_page_layout_tail_10_1},
    storage::object_refs::{ObjectEntry10_1, RefTable10_1},
    stream::reader::Reader,
};
use std::io::Read;

fn layout_tail(version: u16, n: u32) -> Vec<u8> {
    let page_class = [
        0x6f, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73,
        0x2a,
    ];
    let mut bytes = page_class.to_vec();
    bytes.extend(9u32.to_le_bytes());
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(12u32.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(1u16.to_le_bytes());
    bytes.extend([0; 4]);
    bytes.extend(8.5f64.to_le_bytes());
    bytes.extend(11.0f64.to_le_bytes());
    bytes.extend([0; 32 + 4 + 3 * 16]); // 可打印范围、两个 short 和 Page 的三个对象槽。
    bytes.extend([0; 4 * 16]); // 标尺、网格和两组辅助线。
    bytes.extend(1u16.to_le_bytes());
    bytes.extend(0.2f64.to_le_bytes());
    bytes.extend([0; 8]); // 两组 GUID 数量。
    bytes.extend([0; 16 + 8 + 64]); // Map、short×4、视图和版面范围。
    for (first, size) in [
        (2, 8),
        (3, 2),
        (4, 8),
        (5, 2),
        (6, 4),
        (8, 2),
        (9, 4),
        (10, 4),
        (11, 8),
    ] {
        if version >= first {
            bytes.resize(bytes.len() + size, 0);
        }
    }
    if matches!(version, 12 | 13) {
        bytes.extend([0; 16]);
    }
    if version >= 13 {
        bytes.extend([0; 4]);
        bytes.extend(n.to_le_bytes());
        for value in 0..n {
            bytes.extend(value.to_le_bytes());
        }
    }
    if version >= 15 {
        for _ in 0..n {
            bytes.extend([0; 16]); // 空锚定范围。
            bytes.extend(1.0f64.to_le_bytes());
        }
    }
    bytes
}

#[test]
fn page_layout_tail_version_gates_leave_outer_flag_unread() {
    for version in 0..=15 {
        let mut bytes = layout_tail(version, 2);
        let end = bytes.len();
        bytes.extend(0x1234u16.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, version, 2, 8192, |_| false)
            .unwrap();
        let page = tail.page.body.unwrap();
        assert_eq!(
            (page.paper_id, page.orientation, page.size),
            (12, 1, [8.5, 11.0])
        );
        assert_eq!(tail.version_9_shorts.is_some(), version >= 9);
        assert_eq!(
            tail.version_11_slot,
            (version >= 11).then_some(ObjectEntry10_1::Null)
        );
        assert_eq!(
            tail.legacy_version_12_or_13_doubles.is_some(),
            matches!(version, 12 | 13)
        );
        assert_eq!(tail.element_values.len(), if version >= 13 { 2 } else { 0 });
        assert_eq!(tail.anchors.len(), if version >= 15 { 2 } else { 0 });
        assert_eq!(tail.end_offset, end);
        assert_eq!(reader.read_u16_le().unwrap(), 0x1234);
        assert!(refs.contains(9));
    }
}

#[test]
fn truncated_or_inconsistent_layout_tail_rolls_back_page_registration() {
    let bytes = layout_tail(15, 2);
    let mut refs = RefTable10_1::new();
    refs.register(23);
    let saved = refs.clone();
    for end in 0..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 15, 2, 8192, |_| false).is_err(),
            "位置 {end}"
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs, saved);
    }
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 15, 1, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs, saved);
}

#[test]
fn reference_document_reads_group_and_leaves_nonempty_print_record_at_exact_boundary() {
    use mxd2qgz::maps::group_element::GroupChild10_1;
    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut read = |name: &str| {
        let mut bytes = Vec::new();
        document
            .open_stream(name)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    };
    let maps = read("/Maps");
    let mut page = read("/PageLayout");
    let report = parse_mxd_streams_10_1(&maps, Some(&page)).unwrap();
    let layout = report.page_layout.unwrap();
    assert_eq!(layout.consumed_elements, 7, "{:?}", layout.stop);
    let group = layout
        .groups
        .iter()
        .find(|group| group.key == 2208)
        .unwrap();
    assert_eq!(group.version, 3);
    assert_eq!(group.children.len(), 2);
    assert!(matches!(group.children[0], GroupChild10_1::Rectangle(_)));
    assert!(group.geometry.as_ref().unwrap().1.is_some());
    assert_eq!(layout.tail.as_ref().unwrap().end_offset, 0x1c62);
    assert_eq!(layout.print_settings_flag, Some(0));
    assert_eq!(layout.consumed_end_offset(), page.len());
    assert!(
        !report
            .map
            .unknown_fields
            .iter()
            .any(|field| field.stream == "/PageLayout")
    );

    page[0x1c62..0x1c64].copy_from_slice(&1u16.to_le_bytes());
    page.extend([0x30, 0x4f, 0x25]);
    let report = parse_mxd_streams_10_1(&maps, Some(&page)).unwrap();
    let layout = report.page_layout.unwrap();
    assert_eq!(layout.print_settings_flag, Some(1));
    assert!(layout.tail_error.as_deref().unwrap().contains("IPaper"));
    let unknown = report
        .map
        .unknown_fields
        .iter()
        .find(|field| field.stream == "/PageLayout")
        .unwrap();
    assert_eq!(unknown.offset, 0x1c64);
    assert_eq!(unknown.bytes, [0x30, 0x4f, 0x25]);
}

#[test]
fn nonempty_print_settings_handle_paper_and_each_printer_body() {
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
    use mxd2qgz::maps::print_settings::{
        ARC_PRESS_PRINTER_CLASS_ID, EMF_PRINTER_CLASS_ID, PS_PRINTER_CLASS_ID, PrinterBody10_1,
    };

    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(15_u16.to_le_bytes());
    page.extend([0; 8]);
    page.extend(layout_tail(15, 0));
    page.extend(1_u16.to_le_bytes());
    let settings_start = page.len();
    page.extend(3_u16.to_le_bytes());
    page.extend(0x804_u16.to_le_bytes());
    page.extend(4_u32.to_le_bytes());
    page.extend("纸\0".encode_utf16().flat_map(u16::to_le_bytes));
    page.extend(8_u32.to_le_bytes());
    page.extend([0; 8]);
    let mode_size_offset = page.len();
    page.extend(223_u32.to_le_bytes());
    let mut dev_mode = [0; 223];
    dev_mode[0x44..0x46].copy_from_slice(&220_u16.to_le_bytes());
    dev_mode[0x46..0x48].copy_from_slice(&3_u16.to_le_bytes());
    dev_mode[220..].copy_from_slice(&[1, 2, 3]);
    page.extend(dev_mode);
    let paper_end = page.len();

    for class in [
        EMF_PRINTER_CLASS_ID,
        PS_PRINTER_CLASS_ID,
        ARC_PRESS_PRINTER_CLASS_ID,
    ] {
        page.truncate(paper_end);
        page.extend(class);
        page.extend(7_u32.to_le_bytes());
        if class == ARC_PRESS_PRINTER_CLASS_ID {
            page.extend(2_u16.to_le_bytes());
            page.extend(4_u32.to_le_bytes());
            page.extend("甲\0".encode_utf16().flat_map(u16::to_le_bytes));
            page.extend(8_u16.to_le_bytes());
            page.push(1);
            page.extend(1_u32.to_le_bytes()); // BSTR 的长度以码元计。
            page.extend("X\0".encode_utf16().flat_map(u16::to_le_bytes));
            page.extend(3_u32.to_le_bytes());
            page.extend([1, 5, 9]);
            for value in [-10_i32, 20, 30, 40, 50] {
                page.extend(value.to_le_bytes());
            }
            page.push(0);
        } else {
            page.extend(1_u16.to_le_bytes());
        }
        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(layout.consumed_end_offset(), page.len());
        assert!(layout.tail_error.is_none());
        let settings = layout.print_settings.unwrap();
        assert_eq!(settings.paper.version, 3);
        assert_eq!(settings.paper.system_language, Some(0x804));
        assert_eq!(settings.paper.printer_description.as_deref(), Some("纸"));
        assert_eq!(settings.paper.dev_names, [0; 8]);
        assert_eq!(settings.paper.dev_mode, dev_mode);
        assert_eq!(
            settings.printer,
            ObjectEntry10_1::NewObject {
                class_id: class,
                key: 7
            }
        );
        match (class, settings.printer_body.unwrap()) {
            (EMF_PRINTER_CLASS_ID, PrinterBody10_1::Emf { version: 1 })
            | (PS_PRINTER_CLASS_ID, PrinterBody10_1::PostScript { version: 1 }) => {}
            (ARC_PRESS_PRINTER_CLASS_ID, PrinterBody10_1::ArcPress(printer)) => {
                assert_eq!(printer.name, "甲");
                assert_eq!(printer.short, 8);
                assert_eq!(printer.first_flag, 1);
                assert_eq!(printer.driver_class, "X");
                assert_eq!(printer.driver_data.as_deref(), Some([1, 5, 9].as_slice()));
                assert_eq!(printer.longs, [-10, 20, 30, 40, 50]);
                assert_eq!(printer.last_flag, 0);
            }
            other => panic!("未读出预期的打印机：{other:?}"),
        }
    }

    for end in settings_start..page.len() {
        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page[..end])).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(layout.consumed_end_offset(), settings_start, "位置 {end}");
        assert!(layout.tail_error.is_some());
    }
    page[mode_size_offset..mode_size_offset + 4].copy_from_slice(&219_u32.to_le_bytes());
    let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
    let layout = report.page_layout.unwrap();
    assert_eq!(layout.consumed_end_offset(), settings_start);
    assert!(layout.tail_error.unwrap().contains("DEVMODE"));
    assert_eq!(report.map.unknown_fields[0].bytes, page[settings_start..]);
}

#[test]
fn print_settings_legacy_paper_accepts_empty_and_populated_dev_mode() {
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
    use mxd2qgz::maps::print_settings::{EMF_PRINTER_CLASS_ID, PrinterBody10_1};

    let mut prefix = PAGE_LAYOUT_CLASS_ID.to_vec();
    prefix.extend(1_u32.to_le_bytes());
    prefix.extend(15_u16.to_le_bytes());
    prefix.extend([0; 8]);
    prefix.extend(layout_tail(15, 0));
    prefix.extend(0xffff_u16.to_le_bytes());
    for version in 0..=3_u16 {
        let mut page = prefix.clone();
        page.extend(version.to_le_bytes());
        if version >= 2 {
            page.extend(0x409_u16.to_le_bytes());
            page.extend(2_u32.to_le_bytes());
            page.extend([0; 2]);
        }
        page.extend(0_u32.to_le_bytes());
        let mode_size_offset = page.len();
        page.extend(0_u32.to_le_bytes());
        page.extend([0; 16]);
        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert!(layout.tail_error.is_none());
        assert_eq!(layout.consumed_end_offset(), page.len());
        let settings = layout.print_settings.unwrap();
        assert_eq!(settings.paper.version, version);
        assert_eq!(settings.printer, ObjectEntry10_1::Null);
        assert!(settings.paper.dev_mode.is_empty());
        assert_eq!(
            settings.paper.system_language,
            (version >= 2).then_some(0x409)
        );

        page.truncate(mode_size_offset);
        page.extend(220_u32.to_le_bytes());
        let mut mode = [0; 223];
        mode[0x44..0x46].copy_from_slice(&188_u16.to_le_bytes());
        mode[0x46..0x48].copy_from_slice(&3_u16.to_le_bytes());
        mode[220..].copy_from_slice(&[1, 2, 3]);
        page.extend(mode);
        page.extend(EMF_PRINTER_CLASS_ID);
        page.extend(7_u32.to_le_bytes());
        page.extend(1_u16.to_le_bytes());

        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(layout.consumed_end_offset(), page.len());
        assert!(layout.tail_error.is_none());
        let settings = layout.print_settings.unwrap();
        assert_eq!(settings.paper.version, version);
        assert_eq!(settings.paper.declared_dev_mode_size, 220);
        assert_eq!(settings.paper.dev_mode, mode);
        assert_eq!(
            settings.printer_body,
            Some(PrinterBody10_1::Emf { version: 1 })
        );

        let mode_start = mode_size_offset + 4;
        for end in [mode_start + 219, mode_start + 222] {
            let report = parse_mxd_streams_10_1(&[0; 8], Some(&page[..end])).unwrap();
            let layout = report.page_layout.unwrap();
            assert_eq!(layout.consumed_end_offset(), prefix.len());
            assert!(layout.tail_error.unwrap().contains("IPaper"));
            assert_eq!(report.map.unknown_fields[0].bytes, page[prefix.len()..end]);
        }

        page[mode_start + 0x44..mode_start + 0x46].copy_from_slice(&220_u16.to_le_bytes());
        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(layout.consumed_end_offset(), prefix.len());
        assert!(layout.tail_error.unwrap().contains("DEVMODE"));
        assert_eq!(report.map.unknown_fields[0].bytes, page[prefix.len()..]);
    }
}

#[test]
fn arcmap_83_layout_reuses_map_v22_key_across_streams() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};
    use mxd2qgz::version::{
        mxd_version::identify_version, version_stream::write_arcmap_header_10_1,
    };

    let mut maps = 1_u32.to_le_bytes().to_vec();
    maps.extend(MAP_CLASS_ID);
    maps.extend(7_u32.to_le_bytes());
    maps.extend(22_u16.to_le_bytes());
    for _ in 0..2 {
        maps.extend([2, 0, 0, 0, 0, 0]); // 两个空字符串。
    }
    maps.extend([0; 16 + 8]); // 空空间参考和两组空图层。
    maps.extend((-1_i32).to_le_bytes());
    maps.extend([0; 16 + 4 + 2]); // 基本图形层和遮罩字段。
    maps.extend([0; 4 + 32 + 8 + 16 + 4]);
    maps.extend(0xffff_u16.to_le_bytes());
    maps.extend([0; 2 + 8 + 2 + 4 + 16 + 12]);
    maps.extend([0; 32]);
    maps.extend([0; 2 + 16 + 2 + 16 + 2 + 2 + 8]);
    maps.extend([0; 4 + 4 + 2 + 8 + 4]);
    maps.extend([0; 8 + 2 + 16 + 16]); // 含末尾空 AnnotateMap。
    maps.extend(1_u32.to_le_bytes()); // /Maps 尾标志。

    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(7_u16.to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(1_u32.to_le_bytes());

    let mut frame = MAP_FRAME_CLASS_ID.to_vec();
    frame.extend(8_u32.to_le_bytes());
    frame.extend(2_u16.to_le_bytes());
    frame.extend(MAP_CLASS_ID);
    frame.extend(7_u32.to_le_bytes());
    frame.extend(3_u32.to_le_bytes());
    frame.extend(500_f64.to_le_bytes());
    frame.extend([0; 16]); // 空范围对象。
    frame.extend([0; 8]); // 两个空集合。
    frame.extend([0; 2 + 2 + 16]); // BaseFrameElement、RectShapeElement、空几何。
    frame.extend(0_u16.to_le_bytes()); // ElementProperties v0。
    for _ in 0..2 {
        frame.extend([2, 0, 0, 0, 0, 0]);
    }
    frame.extend([0; 4 + 16 + 16 + 16 + 2]); // 旧属性及框体装饰。
    page.extend((frame.len() as u64).to_le_bytes());
    page.extend(frame);

    let mut tail = layout_tail(7, 0);
    let map_offset = tail.len() - (24 + 88);
    tail[map_offset..map_offset + 16].copy_from_slice(&MAP_CLASS_ID);
    tail.splice(map_offset + 16..map_offset + 16, 7_u32.to_le_bytes());
    page.extend(tail);
    page.extend(0_u16.to_le_bytes());

    let version = identify_version(&write_arcmap_header_10_1(0, "8.3", None).unwrap()).unwrap();
    let report = parse_mxd_streams_10_1_with_version(&maps, Some(&page), Some(&version)).unwrap();
    assert_eq!(report.confirmed_tail, Some((maps.len() - 4, 1)));
    let layout = report.page_layout.unwrap();
    assert!(layout.tail_error.is_none(), "{:?}", layout.tail_error);
    assert_eq!(layout.consumed_end_offset(), page.len());
    assert!(layout.prefix.extra_safe);
    assert_eq!(layout.consumed_elements, 1);
    let [frame] = layout.map_frames.as_slice() else {
        panic!("应从 8.3 布局读取一个地图框");
    };
    assert_eq!(frame.prefix.version, 2);
    assert_eq!(frame.prefix.frame_key, 8);
    let extent = frame.extent_settings.as_ref().unwrap();
    assert_eq!(extent.mode_bits, 3);
    assert_eq!(f64::from_bits(extent.scale_bits), 500.0);
    let layout_tail = layout.tail.unwrap();
    assert_eq!(
        layout_tail.map,
        ObjectEntry10_1::BackReference {
            class_id: MAP_CLASS_ID,
            key: 7,
        }
    );
    assert_eq!(frame.prefix.map, layout_tail.map);
    assert!(layout_tail.map_body.is_none());
}

#[test]
fn index_three_english_resource_preserves_unknown_version_with_layout_v10() {
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
    use mxd2qgz::maps::print_settings::{EMF_PRINTER_CLASS_ID, PrinterBody10_1};
    use mxd2qgz::version::{
        mxd_version::identify_version, version_stream::write_arcmap_header_10_1,
    };

    // ArcMap.exe 10.1 保存索引 3 的英文回退资源 0x11a。
    let text = "An unexpected error occured while printing the document.";
    let version = identify_version(&write_arcmap_header_10_1(3, text, Some(2)).unwrap()).unwrap();
    assert_eq!(version.text, text);
    assert_eq!(version.compatibility_short, 16);
    assert_eq!(version.object_count, Some(2));
    assert_eq!(version.candidate_save_index, None);

    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(10_u16.to_le_bytes());
    page.extend([0; 8]);
    page.extend(layout_tail(10, 0));
    page.extend(0_u16.to_le_bytes());

    let report = parse_mxd_streams_10_1_with_version(&[0; 8], Some(&page), Some(&version)).unwrap();
    let layout = report.page_layout.unwrap();
    assert_eq!(layout.prefix.version, 10);
    assert!(layout.tail_error.is_none(), "{:?}", layout.tail_error);
    assert_eq!(layout.print_settings_flag, Some(0));
    assert_eq!(layout.consumed_end_offset(), page.len());

    page.truncate(page.len() - 2);
    page.extend(1_u16.to_le_bytes());
    page.extend(3_u16.to_le_bytes());
    page.extend(0x409_u16.to_le_bytes());
    page.extend(2_u32.to_le_bytes());
    page.extend([0; 2]);
    page.extend(0_u32.to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(EMF_PRINTER_CLASS_ID);
    page.extend(7_u32.to_le_bytes());
    page.extend(1_u16.to_le_bytes());

    let known = identify_version(&write_arcmap_header_10_1(3, "9.3", Some(2)).unwrap()).unwrap();
    assert_eq!(known.candidate_save_index, Some(3));
    for header in [&version, &known] {
        let report =
            parse_mxd_streams_10_1_with_version(&[0; 8], Some(&page), Some(header)).unwrap();
        let layout = report.page_layout.unwrap();
        assert!(layout.tail_error.is_none(), "{:?}", layout.tail_error);
        assert_eq!(layout.consumed_end_offset(), page.len());
        let settings = layout.print_settings.unwrap();
        assert_eq!(settings.paper.version, 3);
        assert_eq!(
            settings.printer_body,
            Some(PrinterBody10_1::Emf { version: 1 })
        );
    }
}

#[test]
fn legacy_split_print_layouts_follow_the_save_version() {
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
    use mxd2qgz::maps::print_settings::{ARC_PRESS_PRINTER_CLASS_ID, PrinterBody10_1};
    use mxd2qgz::version::{
        mxd_version::identify_version, version_stream::write_arcmap_header_10_1,
    };
    use std::io::Write;

    for (index, text, layout_version) in [(0, "8.3", 7_u16), (1, "9.0", 9)] {
        let version_bytes =
            write_arcmap_header_10_1(index, text, (index != 0).then_some(12)).unwrap();
        let version = identify_version(&version_bytes).unwrap();

        let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
        page.extend(1_u32.to_le_bytes());
        page.extend(layout_version.to_le_bytes());
        page.extend([0; 8]);
        page.extend(layout_tail(layout_version, 0));
        page.extend(1_u16.to_le_bytes());
        let settings_start = page.len();

        let paper_version = if index == 0 { 2_u16 } else { 3_u16 };
        page.extend(paper_version.to_le_bytes());
        page.extend(0x409_u16.to_le_bytes());
        page.extend(2_u32.to_le_bytes());
        page.extend([0; 2]);
        page.extend(0_u32.to_le_bytes());
        let dev_mode = if index == 0 {
            // 原样写盘的分配块保留固定成员之后的额外字节。
            let mut mode = vec![0; 240];
            mode[0x44..0x46].copy_from_slice(&220_u16.to_le_bytes());
            mode[220..].fill(0xa5);
            mode
        } else {
            Vec::new()
        };
        page.extend((dev_mode.len() as u32).to_le_bytes());
        page.extend(&dev_mode);
        page.extend(ARC_PRESS_PRINTER_CLASS_ID);
        page.extend(7_u32.to_le_bytes());
        page.extend(2_u16.to_le_bytes());
        page.extend(4_u32.to_le_bytes());
        page.extend("甲\0".encode_utf16().flat_map(u16::to_le_bytes));
        page.extend(8_u16.to_le_bytes());
        page.push(1);
        page.extend(1_u32.to_le_bytes());
        page.extend("X\0".encode_utf16().flat_map(u16::to_le_bytes));
        for value in [100_i32, -20, 30, 40, 50] {
            page.extend(value.to_le_bytes());
        }
        page.push(0);

        let report =
            parse_mxd_streams_10_1_with_version(&[0; 8], Some(&page), Some(&version)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(layout.consumed_end_offset(), page.len());
        assert!(layout.tail_error.is_none());
        let settings = layout.print_settings.unwrap();
        assert_eq!(settings.paper.version, paper_version);
        assert_eq!(settings.paper.dev_mode, dev_mode);
        let Some(PrinterBody10_1::ArcPress(printer)) = settings.printer_body else {
            panic!("未读出 ArcPress");
        };
        assert_eq!(printer.version, 2);
        assert_eq!(printer.driver_data, None);
        assert_eq!(printer.longs, [100, -20, 30, 40, 50]);

        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert!(layout.print_settings.is_none());
        assert_eq!(layout.consumed_end_offset(), settings_start);

        let truncated = &page[..page.len() - 1];
        let report =
            parse_mxd_streams_10_1_with_version(&[0; 8], Some(truncated), Some(&version)).unwrap();
        let layout = report.page_layout.unwrap();
        assert!(layout.print_settings.is_none());
        assert_eq!(layout.consumed_end_offset(), settings_start);
        assert_eq!(
            report.map.unknown_fields[0].bytes,
            truncated[settings_start..]
        );

        let wrong_version =
            identify_version(&write_arcmap_header_10_1(2, "9.2", Some(12)).unwrap()).unwrap();
        let report =
            parse_mxd_streams_10_1_with_version(&[0; 8], Some(&page), Some(&wrong_version))
                .unwrap();
        assert!(report.page_layout.unwrap().print_settings.is_none());

        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("旧版打印.mxd");
        let mut document = cfb::create(&path).unwrap();
        for (name, bytes) in [
            ("/Maps", &[0; 8][..]),
            ("/PageLayout", page.as_slice()),
            ("/Version", version_bytes.as_slice()),
        ] {
            document
                .create_stream(name)
                .unwrap()
                .write_all(bytes)
                .unwrap();
        }
        drop(document);
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_mxd2qgz"))
            .arg("parse")
            .arg(&path)
            .output()
            .unwrap();
        assert!(output.status.success(), "{:?}", output.stderr);
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            stdout.contains(&format!(
                "已读 Paper v{paper_version} 及打印机槽至 0x{:x}",
                page.len()
            )),
            "{stdout}"
        );
    }
}

#[test]
fn ordinary_layout_elements_keep_cross_stream_references_and_body_boundaries() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();

    let v = 6_u16;
    let frame_key = 10_000_u32;
    let map_key = 29_u32;
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(9_999_u32.to_le_bytes());
    page.extend(v.to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(3_u32.to_le_bytes());

    let mut frame_header = MAP_FRAME_CLASS_ID.to_vec();
    frame_header.extend(frame_key.to_le_bytes());
    page.extend(&frame_header);
    page.extend(4_u16.to_le_bytes()); // MapFrame 无旧范围段及旧版框体。
    let map_offset = page.len();
    page.extend(MAP_CLASS_ID);
    page.extend(map_key.to_le_bytes());
    page.extend([0; 8]); // 两个空集合。
    page.extend([0; 2 + 2 + 16]); // BaseFrameElement、RectShapeElement、空几何。
    page.extend(0_u16.to_le_bytes()); // ElementProperties v0。
    for _ in 0..2 {
        page.extend(2_u32.to_le_bytes());
        page.extend(0_u16.to_le_bytes());
    }
    page.extend([0; 4 + 16 + 16 + 16 + 2]); // 旧属性及框体装饰。
    let backref_offset = page.len();
    page.extend(&frame_header);
    let null_offset = page.len();
    page.extend([0; 16]);
    let tail_offset = page.len();
    page.extend(layout_tail(v, 3));
    page.extend(0_u16.to_le_bytes());

    let report = parse_mxd_streams_10_1(&maps, Some(&page)).unwrap();
    let layout = report.page_layout.unwrap();
    assert!(!layout.prefix.extra_safe);
    assert_eq!(layout.consumed_elements, 3, "{:?}", layout.stop);
    assert_eq!(layout.end_offset, tail_offset);
    assert_eq!(layout.consumed_end_offset(), page.len());
    let frame = &layout.map_frames[0].prefix;
    assert_eq!(frame.map_offset, map_offset);
    assert_eq!(
        frame.map,
        ObjectEntry10_1::BackReference {
            class_id: MAP_CLASS_ID,
            key: map_key
        }
    );
    assert_eq!(
        layout.indirect_elements,
        [
            (
                1,
                backref_offset,
                ObjectEntry10_1::BackReference {
                    class_id: MAP_FRAME_CLASS_ID,
                    key: frame_key
                }
            ),
            (2, null_offset, ObjectEntry10_1::Null)
        ]
    );

    // 回引头仍写 MapFrame 的 CLSID，但键实际指向 /Maps 的 Map。
    let mut wrong_target = page.clone();
    wrong_target[backref_offset + 16..backref_offset + 20].copy_from_slice(&map_key.to_le_bytes());
    let report = parse_mxd_streams_10_1(&maps, Some(&wrong_target)).unwrap();
    let layout = report.page_layout.unwrap();
    assert_eq!(layout.consumed_elements, 3);
    assert_eq!(layout.consumed_end_offset(), wrong_target.len());
    assert!(layout.stop.is_none());
    assert_eq!(
        layout.unresolved_element_references,
        [(
            1,
            backref_offset,
            ObjectEntry10_1::BackReference {
                class_id: MAP_FRAME_CLASS_ID,
                key: map_key,
            }
        )]
    );
    assert_eq!(
        layout.indirect_elements,
        [(2, null_offset, ObjectEntry10_1::Null)]
    );

    // 第一个已完成的体仍然可用，未知体及其后的字节一并保留。
    page[backref_offset..backref_offset + 16].fill(0xa5);
    page[backref_offset + 16..backref_offset + 20].copy_from_slice(&(frame_key + 1).to_le_bytes());
    for bytes in [&page[..backref_offset + 19], page.as_slice()] {
        let report = parse_mxd_streams_10_1(&maps, Some(bytes)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(layout.consumed_elements, 1);
        assert_eq!(layout.consumed_end_offset(), backref_offset);
        assert!(layout.stop.is_some());
        let unknown = report
            .map
            .unknown_fields
            .iter()
            .find(|field| field.stream == "/PageLayout")
            .unwrap();
        assert_eq!(unknown.bytes, bytes[backref_offset..]);
    }
}

#[test]
fn reads_short_devmode_only_with_matching_version_and_complete_emf() {
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
    use mxd2qgz::maps::print_settings::{EMF_PRINTER_CLASS_ID, PrinterBody10_1};
    use mxd2qgz::version::mxd_version::identify_version;

    let version = identify_version(&[8, 0, 0, 0, 57, 0, 46, 0, 48, 0, 0, 0, 10, 0]).unwrap();
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(7_u16.to_le_bytes());
    page.extend([0; 8]);
    page.extend(layout_tail(7, 0));
    page.extend(1_u16.to_le_bytes());
    let paper_start = page.len();
    page.extend(2_u16.to_le_bytes());
    page.extend(0x409_u16.to_le_bytes());
    page.extend(2_u32.to_le_bytes());
    page.extend([0; 2]);
    page.extend(0_u32.to_le_bytes());
    page.extend(240_u32.to_le_bytes());
    let mut mode = [0; 232];
    mode[0x44..0x46].copy_from_slice(&220_u16.to_le_bytes());
    mode[0x46..0x48].copy_from_slice(&20_u16.to_le_bytes());
    mode[212..].fill(0x5a);
    page.extend(mode);
    page.extend(EMF_PRINTER_CLASS_ID);
    page.extend(7_u32.to_le_bytes());
    page.extend(1_u16.to_le_bytes());

    let parse = |page: &[u8], version| {
        parse_mxd_streams_10_1_with_version(&[0; 8], Some(page), version)
            .unwrap()
            .page_layout
            .unwrap()
    };
    let layout = parse(&page, Some(&version));
    assert_eq!(layout.consumed_end_offset(), page.len());
    let settings = layout.print_settings.unwrap();
    assert_eq!(settings.paper.dev_mode, mode);
    assert_eq!(
        settings.printer_body,
        Some(PrinterBody10_1::Emf { version: 1 })
    );

    assert!(parse(&page, None).print_settings.is_none());
    for end in paper_start..page.len() {
        let layout = parse(&page[..end], Some(&version));
        assert!(layout.print_settings.is_none());
        assert_eq!(layout.consumed_end_offset(), paper_start);
    }
    page.push(0);
    assert!(parse(&page, Some(&version)).print_settings.is_none());
}

#[test]
#[ignore = "需要本地提取的 ArcGIS 10.1 Java SDK 工程"]
fn reads_print_settings_and_map_references_from_java_sdk_documents() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::maps::print_settings::{EMF_PRINTER_CLASS_ID, PrinterBody10_1};
    use mxd2qgz::version::mxd_version::identify_version;

    for (file_name, paper_version, layout_end, cross_stream) in [
        ("Yellowstone.mxd", 2, 0x960, Some((10, 24_u16, 7, 153))),
        ("YellowstoneGDB.mxd", 3, 0x1296, None),
        ("portland_shp.mxd", 3, 0xaf0, Some((13, 29_u16, 9, 133))),
    ] {
        let path = format!(
            "temp/terra-round8-old/sdk-java/{file_name}.4896861F_D89C_46BA_ABEC_17591162B2B1"
        );
        let mut document = cfb::open(path).unwrap();
        let mut read = |name: &str| {
            let mut bytes = Vec::new();
            document
                .open_stream(name)
                .unwrap()
                .read_to_end(&mut bytes)
                .unwrap();
            bytes
        };
        let version = identify_version(&read("/Version")).unwrap();
        let maps = read("/Maps");
        let page = read("/PageLayout");
        let parsed =
            parse_mxd_streams_10_1_with_version(&maps, Some(&page), Some(&version)).unwrap();
        assert!(
            parsed
                .map
                .unknown_fields
                .iter()
                .all(|field| field.stream != "/PageLayout")
        );
        let layout = parsed.page_layout.unwrap();
        assert_eq!(page.len(), layout_end);
        assert_eq!(layout.consumed_end_offset(), layout_end);
        if let Some((short, map_version, layout_version, frame_key)) = cross_stream {
            assert_eq!(
                (version.text.as_str(), version.compatibility_short),
                ("9.0", short)
            );
            assert_eq!(&maps[24..26], &map_version.to_le_bytes());
            assert_eq!(parsed.confirmed_tail.unwrap().0 + 4, maps.len());
            assert_eq!(layout.prefix.version, layout_version);
            let frame = &layout.map_frames[0].prefix;
            assert_eq!(frame.version, 2);
            assert_eq!(frame.frame_key, frame_key);
            assert_eq!(
                frame.map,
                ObjectEntry10_1::BackReference {
                    class_id: MAP_CLASS_ID,
                    key: 31,
                }
            );
        }
        let settings = layout.print_settings.unwrap();
        assert_eq!(settings.paper.version, paper_version);
        assert_eq!(settings.end_offset, layout_end);
        if paper_version == 2 {
            assert_eq!(settings.paper.declared_dev_mode_size, 1172);
            assert_eq!(settings.paper.dev_mode, page[0x4be..0x94a]);
            assert_eq!(
                settings.printer,
                ObjectEntry10_1::NewObject {
                    class_id: EMF_PRINTER_CLASS_ID,
                    key: 164,
                }
            );
            assert_eq!(
                settings.printer_body,
                Some(PrinterBody10_1::Emf { version: 1 })
            );
        }
    }
}

#[test]
#[ignore = "需要本地提取的 ArcGIS 10.1 SDK 工程"]
fn reads_cross_stream_map_references_with_unmapped_version_headers() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::version::mxd_version::identify_version;

    for (path, text, short, layout_version, frame_version, frame_key, map_key) in [
        (
            "sdk-dotnet/GISForXMLSample.mxd.89833ED7_0681_4032_BE76_9AB6C721CEB2",
            "9.4",
            18,
            14,
            4,
            236,
            29,
        ),
        (
            "sdk-java/World.mxd.4896861F_D89C_46BA_ABEC_17591162B2B1",
            "9.3",
            15,
            9,
            2,
            332,
            31,
        ),
    ] {
        let mut document = cfb::open(format!("temp/terra-round8-old/{path}")).unwrap();
        let mut read = |name: &str| {
            let mut bytes = Vec::new();
            document
                .open_stream(name)
                .unwrap()
                .read_to_end(&mut bytes)
                .unwrap();
            bytes
        };
        let version = identify_version(&read("/Version")).unwrap();
        assert_eq!(
            (version.text.as_str(), version.compatibility_short),
            (text, short)
        );
        assert_eq!(version.candidate_save_index, None);
        let maps = read("/Maps");
        let page = read("/PageLayout");
        let parsed =
            parse_mxd_streams_10_1_with_version(&maps, Some(&page), Some(&version)).unwrap();
        assert_eq!(parsed.confirmed_tail.unwrap().0 + 4, maps.len());
        let mut root = Reader::new(&maps);
        let mut refs = RefTable10_1::new();
        assert_eq!(root.read_u32_le().unwrap(), 1);
        assert_eq!(
            mxd2qgz::storage::object_refs::read_object_entry_10_1(&mut root, &mut refs).unwrap(),
            ObjectEntry10_1::NewObject {
                class_id: MAP_CLASS_ID,
                key: map_key
            }
        );
        let layout = parsed.page_layout.unwrap();
        assert_eq!(layout.prefix.version, layout_version);
        assert_eq!(layout.consumed_end_offset(), page.len());
        let [frame] = layout.map_frames.as_slice() else {
            panic!("预期一个 MapFrame");
        };
        assert_eq!(frame.prefix.version, frame_version);
        assert_eq!(frame.prefix.frame_key, frame_key);
        assert_eq!(frame.prefix.map_offset, 0x3c);
        assert_eq!(
            frame.prefix.map,
            ObjectEntry10_1::BackReference {
                class_id: MAP_CLASS_ID,
                key: map_key,
            }
        );
    }
}

#[test]
fn old_layout_nonpositive_element_count_reaches_the_tail() {
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;

    for count in [i32::MIN, -1, 0] {
        let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
        page.extend(1_u32.to_le_bytes());
        page.extend(6_u16.to_le_bytes());
        page.extend(0_u32.to_le_bytes());
        page.extend(count.to_le_bytes());
        page.extend(layout_tail(6, 0));
        page.extend(0_u16.to_le_bytes());
        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(layout.prefix.element_count_raw, count);
        assert_eq!(layout.prefix.element_count, 0);
        assert_eq!(layout.consumed_elements, 0);
        assert_eq!(layout.print_settings_flag, Some(0));
        assert_eq!(layout.consumed_end_offset(), page.len());
    }
}

#[test]
fn extra_safe_layout_preserves_wrong_map_reference_and_reads_the_next_element() {
    use mxd2qgz::maps::page_layout_prefix::{MAP_FRAME_CLASS_ID, PAGE_LAYOUT_CLASS_ID};

    let mut document = cfb::open("samples/测试底图.mxd").unwrap();
    let mut maps = Vec::new();
    document
        .open_stream("/Maps")
        .unwrap()
        .read_to_end(&mut maps)
        .unwrap();
    let version = 9_u16;
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(9_999_u32.to_le_bytes());
    page.extend(version.to_le_bytes());
    page.extend(0_u32.to_le_bytes());
    page.extend(2_u32.to_le_bytes());
    let wrong_offset = page.len();
    page.extend(20_u64.to_le_bytes());
    page.extend(MAP_FRAME_CLASS_ID);
    page.extend(29_u32.to_le_bytes());
    let next_offset = page.len();
    page.extend(16_u64.to_le_bytes());
    page.extend([0; 16]);
    page.extend(layout_tail(version, 2));
    page.extend(0_u16.to_le_bytes());

    let report = parse_mxd_streams_10_1(&maps, Some(&page)).unwrap();
    let layout = report.page_layout.unwrap();
    let raw = &page[wrong_offset..next_offset];
    assert_eq!(
        layout.placeholder_elements,
        [
            (0, wrong_offset, raw.to_vec()),
            (1, next_offset, page[next_offset..next_offset + 24].to_vec())
        ]
    );
    assert!(layout.indirect_elements.is_empty());
    assert_eq!(layout.consumed_end_offset(), page.len());
    assert!(
        report
            .map
            .unknown_fields
            .iter()
            .any(|field| field.stream == "/PageLayout"
                && field.offset == wrong_offset as u64
                && field.bytes == raw)
    );

    for end in wrong_offset..next_offset {
        let report = parse_mxd_streams_10_1(&maps, Some(&page[..end])).unwrap();
        let layout = report.page_layout.unwrap();
        assert!(layout.placeholder_elements.is_empty());
        assert_eq!(layout.consumed_end_offset(), wrong_offset);
    }
}

#[test]
fn extra_safe_empty_wrapper_and_null_header_are_placeholders() {
    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;

    for version in 7_u16..=15 {
        let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
        page.extend(1_u32.to_le_bytes());
        page.extend(version.to_le_bytes());
        page.extend(0_u32.to_le_bytes());
        page.extend(2_u32.to_le_bytes());
        let empty_offset = page.len();
        page.extend(0_u64.to_le_bytes());
        let next_offset = page.len();
        // 原生占位器复制完整声明范围，空对象头后也可带未解释字节。
        let suffix = if version % 2 == 0 {
            &[0xca, 0xfe][..]
        } else {
            &[]
        };
        page.extend((16 + suffix.len() as u64).to_le_bytes());
        page.extend([0; 16]);
        page.extend(suffix);
        let tail_offset = page.len();
        page.extend(layout_tail(version, 2));
        page.extend(0_u16.to_le_bytes());

        let report = parse_mxd_streams_10_1(&[0; 8], Some(&page)).unwrap();
        let layout = report.page_layout.unwrap();
        assert_eq!(
            layout.placeholder_elements,
            [
                (0, empty_offset, vec![0; 8]),
                (1, next_offset, page[next_offset..tail_offset].to_vec())
            ]
        );
        assert!(layout.indirect_elements.is_empty());
        assert_eq!(layout.consumed_end_offset(), page.len());

        for end in next_offset..tail_offset {
            let report = parse_mxd_streams_10_1(&[0; 8], Some(&page[..end])).unwrap();
            let layout = report.page_layout.unwrap();
            assert_eq!(layout.placeholder_elements.len(), 1);
            assert_eq!(layout.consumed_end_offset(), next_offset);
        }
        for end in empty_offset..next_offset {
            let report = parse_mxd_streams_10_1(&[0; 8], Some(&page[..end])).unwrap();
            let layout = report.page_layout.unwrap();
            assert!(layout.placeholder_elements.is_empty());
            assert_eq!(layout.consumed_end_offset(), empty_offset);
        }
    }
}

#[test]
fn layout_reads_native_property_set_extension() {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    // 10.1 LayerLib 在 Wine 中写出的单条 PropertySet 扩展。
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(6_u64.to_le_bytes());
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend([1, 0, 0, 0, 0, 0]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert_eq!(tail.property_set_extensions.len(), 1);
    assert_eq!(tail.property_set_extensions[0].index, 0);
    assert_eq!(tail.property_set_extensions[0].body.version, 1);
    assert_eq!(tail.property_set_extensions[0].body.count, 0);
    assert!(tail.opaque_extensions.is_empty());
    assert!(tail.version_11_slot.is_some());
    assert_eq!(reader.remaining(), 0);
    let mut baseline_reader = Reader::new(&baseline);
    let mut baseline_refs = RefTable10_1::new();
    read_page_layout_tail_10_1(
        &mut baseline_reader,
        &mut baseline_refs,
        11,
        0,
        8192,
        |_| false,
    )
    .unwrap();
    assert_eq!(refs.len(), baseline_refs.len());

    bytes[offset + 4] = 5;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs.len());
}

#[test]
fn layout_preserves_property_set_extension_with_unsupported_variant() {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut properties = 1_u16.to_le_bytes().to_vec();
    properties.extend(2_i32.to_le_bytes());
    for (name, class_id, key) in [('A', PROPERTY_SET_CLASS_ID, 90_u32), ('B', [0x81; 16], 91)] {
        properties.extend(4_u32.to_le_bytes());
        properties.extend((name as u16).to_le_bytes());
        properties.extend(0_u16.to_le_bytes());
        properties.extend(13_u16.to_le_bytes());
        properties.extend(class_id);
        properties.extend(key.to_le_bytes());
        if key == 90 {
            properties.extend([1, 0, 0, 0, 0, 0]);
        }
    }
    let read_layout = |body: &[u8], refs: &mut RefTable10_1| {
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(PROPERTY_SET_CLASS_ID);
        bytes.extend(body);
        bytes.extend(&baseline[offset + 4..]);
        let mut reader = Reader::new(&bytes);
        let result = read_page_layout_tail_10_1(&mut reader, refs, 11, 0, 8192, |_| false);
        assert_eq!(
            reader.position(),
            if result.is_ok() { bytes.len() } else { 0 }
        );
        result
    };

    let mut refs = RefTable10_1::new();
    let layout = read_layout(&properties, &mut refs).unwrap();
    assert!(layout.property_set_extensions.is_empty());
    let [opaque] = layout.opaque_extensions.as_slice() else {
        panic!("应保留一条原始扩展");
    };
    assert_eq!(opaque.index, 0);
    assert_eq!(opaque.class_id, PROPERTY_SET_CLASS_ID);
    assert_eq!(opaque.body, properties);
    assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
    assert!(!refs.contains(90) && !refs.contains(91));

    let mut refs = RefTable10_1::new();
    assert!(read_layout(&properties[..properties.len() - 1], &mut refs).is_err());
    assert!(refs.is_empty());
}

#[test]
fn layout_reads_multipatch_extension_accepted_by_native_loader() {
    use mxd2qgz::objects::geometry::{GeometryBody10_1, MULTIPATCH_CLASS_ID};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(162_u64.to_le_bytes());
    bytes.extend(MULTIPATCH_CLASS_ID);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(140_u32.to_le_bytes());
    bytes.extend(0x20_u32.to_le_bytes());
    for value in [0.0_f64, 0.0, 1.0, 1.0] {
        bytes.extend(value.to_le_bytes());
    }
    for value in [1_u32, 3, 0, 0] {
        bytes.extend(value.to_le_bytes());
    }
    for value in [0.0_f64, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend([0; 16]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.geometry_extensions.as_slice() else {
        panic!("应读取一条 MultiPatch 扩展");
    };
    let GeometryBody10_1::MultiPatch(patch) = &extension.body else {
        panic!("应读取 MultiPatch");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(patch.version, 2);
    assert_eq!(patch.record_bytes.len(), 140);
    assert!(patch.record.is_some());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 161;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_compressed_multipatch_extension() {
    use mxd2qgz::objects::geometry::GeometryBody10_1;

    // LayerLib 原生 SaveExtensions 输出，含计数、扩展头和压缩对象体。
    let extension = [
        0x01, 0x00, 0x00, 0x00, 0x42, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xc6, 0x41, 0xc0,
        0xf3, 0x4d, 0xae, 0xd2, 0x11, 0x9c, 0x93, 0x00, 0xc0, 0x4f, 0xb1, 0x78, 0x38, 0x02, 0x00,
        0x2c, 0x00, 0x00, 0x00, 0x36, 0x00, 0xf0, 0x80, 0xa0, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00,
        0x00, 0x78, 0xda, 0x33, 0x63, 0x60, 0x68, 0x60, 0xc0, 0x0a, 0x3e, 0xd8, 0xc3, 0x68, 0x46,
        0x20, 0xc9, 0xcc, 0x40, 0x08, 0xc0, 0xd4, 0x13, 0x12, 0x27, 0xc4, 0x47, 0x05, 0x00, 0xae,
        0x44, 0x07, 0xd5, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(extension);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.geometry_extensions.as_slice() else {
        panic!("应读取一条压缩 MultiPatch 扩展");
    };
    let GeometryBody10_1::MultiPatch(patch) = &extension.body else {
        panic!("应读取 MultiPatch");
    };
    assert_eq!(patch.version, 2);
    assert_eq!(patch.record_bytes.len(), 44);
    assert!(patch.record.is_some());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_native_geometry_bag_extension_without_object_key() {
    use mxd2qgz::objects::geometry::{GEOMETRY_BAG_CLASS_ID, GeometryBody10_1};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(39_u64.to_le_bytes());
    bytes.extend(GEOMETRY_BAG_CLASS_ID);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 37]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.geometry_extensions.as_slice() else {
        panic!("应读取一条 GeometryBag 扩展");
    };
    let GeometryBody10_1::GeometryBag(bag) = &extension.body else {
        panic!("应读取 GeometryBag");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(bag.version, 1);
    assert!(bag.members.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 38;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_geometry_bags_share_nested_object_keys() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::geometry::{GEOMETRY_BAG_CLASS_ID, GeometryBody10_1, POINT_CLASS_ID};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    for is_reference in [false, true] {
        let mut bag = 1_u16.to_le_bytes().to_vec();
        bag.extend(0_i32.to_le_bytes());
        bag.extend(if is_reference {
            POINT_CLASS_ID
        } else {
            ENVELOPE_CLASS_ID
        });
        bag.extend(90_u32.to_le_bytes());
        if !is_reference {
            bag.extend(1_u16.to_le_bytes());
            bag.extend([0; 32]);
        }
        bag.extend([0; 17]); // 空空间参考和尾标志。
        bytes.extend((bag.len() as u64).to_le_bytes());
        bytes.extend(GEOMETRY_BAG_CLASS_ID);
        bytes.extend(bag);
    }
    let after_extensions = bytes.len();
    bytes.extend(&baseline[offset + 4..]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes[..after_extensions - 1]);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [first, second] = tail.geometry_extensions.as_slice() else {
        panic!("应读取两个几何集合扩展");
    };
    let (GeometryBody10_1::GeometryBag(first), GeometryBody10_1::GeometryBag(second)) =
        (&first.body, &second.body)
    else {
        panic!("应读取 GeometryBag");
    };
    assert!(matches!(
        first.cached_geometry.body.as_deref(),
        Some(GeometryBody10_1::Envelope(_))
    ));
    assert_eq!(
        second.cached_geometry.entry,
        ObjectEntry10_1::BackReference {
            class_id: POINT_CLASS_ID,
            key: 90
        }
    );
    assert_eq!(
        second.cached_geometry.registered_class,
        Some(ENVELOPE_CLASS_ID)
    );
    assert!(refs.contains(90));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_preserves_geometry_bag_with_unsupported_member() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;
    use mxd2qgz::objects::geometry::GEOMETRY_BAG_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bag = 1_u16.to_le_bytes().to_vec();
    bag.extend(1_i32.to_le_bytes());
    bag.extend(ENVELOPE_CLASS_ID);
    bag.extend(90_u32.to_le_bytes());
    bag.extend(1_u16.to_le_bytes());
    bag.extend([0; 32]);
    bag.extend([0x81; 16]);
    bag.extend(91_u32.to_le_bytes());
    bag.extend([0xa5; 8]);
    bag.extend([0; 17]);

    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((bag.len() as u64).to_le_bytes());
    bytes.extend(GEOMETRY_BAG_CLASS_ID);
    bytes.extend(&bag);
    bytes.extend(&baseline[offset + 4..]);

    let mut refs = RefTable10_1::new();
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.geometry_extensions.is_empty());
    let [extension] = tail.opaque_extensions.as_slice() else {
        panic!("应保留一条原始几何集合扩展");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(extension.class_id, GEOMETRY_BAG_CLASS_ID);
    assert_eq!(extension.body, bag);
    assert!(!refs.contains(90) && !refs.contains(91));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.remaining(), 0);
}

#[test]
fn layout_reads_native_polyline_polygon_and_multipoint_extensions() {
    use mxd2qgz::objects::geometry::{
        GeometryBody10_1, MULTIPOINT_CLASS_ID, POLYGON_CLASS_ID, POLYLINE_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    for (class, kind, counts_size) in [
        (POLYLINE_CLASS_ID, 3_u32, 8_u32),
        (POLYGON_CLASS_ID, 5, 8),
        (MULTIPOINT_CLASS_ID, 8, 4),
    ] {
        let shape_size = 36 + counts_size;
        bytes.extend(u64::from(22 + shape_size).to_le_bytes());
        bytes.extend(class);
        bytes.extend(2_u16.to_le_bytes());
        bytes.extend(shape_size.to_le_bytes());
        bytes.extend(kind.to_le_bytes());
        for _ in 0..4 {
            bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
        }
        bytes.extend(vec![0; counts_size as usize]);
        bytes.extend([0; 16]);
    }
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [line, polygon, points] = tail.geometry_extensions.as_slice() else {
        panic!("应读取三条几何扩展");
    };
    assert_eq!([line.index, polygon.index, points.index], [0, 1, 2]);
    assert!(matches!(line.body, GeometryBody10_1::Polyline(_)));
    assert!(matches!(polygon.body, GeometryBody10_1::Polygon(_)));
    assert!(matches!(points.body, GeometryBody10_1::Multipoint(_)));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] -= 1;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_point_extension_without_object_key() {
    use mxd2qgz::objects::geometry::POINT_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(42_u64.to_le_bytes());
    bytes.extend(POINT_CLASS_ID);
    bytes.extend(2_u16.to_le_bytes());
    bytes.extend(20_u32.to_le_bytes());
    bytes.extend(1_u32.to_le_bytes());
    for _ in 0..2 {
        bytes.extend((-f64::MAX).to_le_bytes());
    }
    bytes.extend([0; 16]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [point] = tail.point_extensions.as_slice() else {
        panic!("应读取一条 Point 扩展");
    };
    assert_eq!(point.index, 0);
    assert_eq!(point.body.version, 2);
    assert_eq!(point.body.record.kind, 1);
    assert_eq!(point.body.record.x, Some(-f64::MAX));
    assert_eq!(point.body.record.y, Some(-f64::MAX));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 41;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_resaved_marker_north_arrow_extension() {
    use mxd2qgz::maps::map_surround_family::{MARKER_NORTH_ARROW_CLASS_ID, SlotEntry10_1};
    use mxd2qgz::objects::display_symbol::SymbolSlotFull10_1;

    // Map.dll 10.1 重保存的 377 字节 MarkerNorthArrow v2 对象体。
    let hex = concat!(
        "0200040003000200000000000000000000000000000000000000000000000100",
        "00000000f87f0000000000000000000000000000000000000000000000000000",
        "00000000f43f0000000000000440000000000000000000000000000000000000",
        "0000000000000000000012d70f530cefd01183a0080009b996cc000000000300",
        "06000200000000000e0000004d00610072006b006500720000000000ffff0000",
        "00000000000004000000fee5147992c8d0118bb6080009ee4e41010000000200",
        "0000000000000000000000000000000000000000000018400000000000000000",
        "0000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000000000000000000000ffff41cba500da52d011a8",
        "f200608c85ede502000000020014000000010000000000000000000000000000",
        "00000000000000000000000000000000000000000000000000010000000000f8",
        "7f000000000000000000000000000000000000000000000000",
    );
    let body: Vec<u8> = hex
        .as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(MARKER_NORTH_ARROW_CLASS_ID);
    bytes.extend(&body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.marker_north_arrow_extensions.as_slice() else {
        panic!("应读取一条原生指北针扩展");
    };
    let arrow = &extension.body;
    assert_eq!(extension.index, 0);
    assert_eq!(
        (arrow.version, arrow.base_version, arrow.common.version),
        (2, 4, 3)
    );
    assert_eq!((arrow.base_double_a, arrow.base_double_b), (1.25, 2.5));
    assert_eq!(arrow.legacy_marker_long, None);
    assert!(arrow.stop.is_none());
    let SlotEntry10_1::Body(element) = &arrow.marker_element else {
        panic!("应读取原生标记元素");
    };
    let SymbolSlotFull10_1::SimpleMarkerSymbol(symbol) = &element.symbol else {
        panic!("应读取旧槽迁移后的简单标记符号");
    };
    assert_eq!(symbol.size, Some(6.0));
    assert!(refs.contains(0) && refs.contains(1) && refs.contains(2));
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    bytes[offset + 4] -= 1;
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn layout_reads_native_legend_format_extension() {
    use mxd2qgz::maps::map_surround_family::LEGEND_FORMAT_CLASS_ID;

    // 10.1 原生重存的无键 LegendFormat，三个嵌套槽为空。
    let mut body = [0_u8; 162];
    body[..4].copy_from_slice(&[2, 0, 1, 0]);
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(LEGEND_FORMAT_CLASS_ID);
    let body_offset = bytes.len();
    bytes.extend(body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [format] = tail.legend_format_extensions.as_slice() else {
        panic!("应读取一条无键 LegendFormat 扩展");
    };
    assert_eq!(format.index, 0);
    assert_eq!(format.body.version, 2);
    assert_eq!(format.body.extra_short, 1);
    assert_eq!(format.body.patch_doubles, Some([0.0; 2]));
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(refs.len(), 1); // 只有 Page 键。
    assert_eq!(reader.position(), bytes.len());

    let size = offset + 4..offset + 12;
    bytes[size.clone()].copy_from_slice(&161_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    bytes[size].copy_from_slice(&166_u64.to_le_bytes());
    bytes[body_offset + 4..body_offset + 20].fill(0xab);
    bytes.splice(body_offset + 20..body_offset + 20, 22_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.legend_format_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + 166]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 1);
    assert!(!refs.contains(22));
}

#[test]
fn layout_reads_native_legend_format_with_keyed_patches() {
    use mxd2qgz::maps::map_surround_family::{LEGEND_FORMAT_CLASS_ID, SlotEntry10_1};

    use mxd2qgz::layers::patch::PatchGeometrySlot10_1;
    use mxd2qgz::objects::geometry::GeometryBody10_1;

    // 原生 ObjectStream 重存的两个图斑、子几何和 LegendFormat 尾部。
    let native_tail = [
        0x7f, 0x26, 0x66, 0x20, 0xb8, 0xe3, 0xd2, 0x11, 0xb8, 0x68, 0x00, 0x60, 0x08, 0x02, 0xe6,
        0x03, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x10, 0x72, 0x70, 0x30, 0xd5, 0x52, 0xd0, 0x11,
        0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85, 0xed, 0xe5, 0x01, 0x00, 0x00, 0x00, 0x02, 0x00, 0x2c,
        0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f,
        0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8,
        0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x4c, 0x00, 0x69, 0x00, 0x6e, 0x00, 0x65, 0x00,
        0x00, 0x00, 0x01, 0x00, 0x7e, 0x26, 0x66, 0x20, 0xb8, 0xe3, 0xd2, 0x11, 0xb8, 0x68, 0x00,
        0x60, 0x08, 0x02, 0xe6, 0x03, 0x02, 0x00, 0x00, 0x00, 0x03, 0x00, 0x42, 0xcb, 0xa5, 0x00,
        0xda, 0x52, 0xd0, 0x11, 0xa8, 0xf2, 0x00, 0x60, 0x8c, 0x85, 0xed, 0xe5, 0x03, 0x00, 0x00,
        0x00, 0x02, 0x00, 0x2c, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x00, 0xf8, 0x7f, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x41, 0x00, 0x72, 0x00,
        0x65, 0x00, 0x61, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let mut body = vec![0; 112];
    body[..4].copy_from_slice(&[2, 0, 1, 0]);
    body.extend(native_tail);

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(LEGEND_FORMAT_CLASS_ID);
    let body_offset = bytes.len();
    let body_len = body.len();
    bytes.extend(body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let format = &tail.legend_format_extensions[0].body;
    let (SlotEntry10_1::Body(line), SlotEntry10_1::Body(area)) =
        (&format.line_patch, &format.area_patch)
    else {
        panic!("应读取原生线、面图斑");
    };
    assert_eq!((line.key, line.name.as_str()), (0, "Line"));
    assert_eq!((area.key, area.name.as_str()), (2, "Area"));
    assert!(matches!(
        line.geometry,
        PatchGeometrySlot10_1::Geometry(GeometryBody10_1::Polyline(_))
    ));
    assert!(matches!(
        area.geometry,
        PatchGeometrySlot10_1::Geometry(GeometryBody10_1::Polygon(_))
    ));
    assert_eq!(refs.len(), 5);
    assert!([0, 1, 2, 3, 9].into_iter().all(|key| refs.contains(key)));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    // 流在第二个图斑的 Polygon 类头中截断。
    let polygon_offset = body_offset + 258;
    let mut truncated = bytes.clone();
    truncated.drain(polygon_offset + 8..body_offset + body_len);
    let short_len = (polygon_offset + 8 - body_offset) as u64;
    truncated[offset + 4..offset + 12].copy_from_slice(&short_len.to_le_bytes());
    let mut reader = Reader::new(&truncated);
    let mut refs = RefTable10_1::new();
    refs.register(99);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(99));

    // 第二个图斑的几何类未知时，保留扩展并撤销两个图斑及第一个几何的键。
    bytes[polygon_offset..polygon_offset + 16].fill(0xab);
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.legend_format_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + body_len]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 2);
    assert!(refs.contains(9) && refs.contains(99));
}

#[test]
fn layout_legend_format_signed_versions_use_legacy_body() {
    use mxd2qgz::maps::map_surround_family::LEGEND_FORMAT_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    // 原生 Load 对版本 -1 消费 146 字节，之后的哨兵保持可读。
    for version in [0xffff_u16, 0x8000, 0, 1] {
        let mut body = [0_u8; 146];
        body[..2].copy_from_slice(&version.to_le_bytes());
        body[2] = 1;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(LEGEND_FORMAT_CLASS_ID);
        bytes.extend(body);
        bytes.extend(&baseline[offset + 4..]);

        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        let format = &tail.legend_format_extensions[0].body;
        assert_eq!(format.version, version);
        assert_eq!(format.tail_short, Some(0));
        assert_eq!(format.patch_doubles, None);
        assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(reader.position(), bytes.len());

        bytes[offset + 4..offset + 12].copy_from_slice(&145_u64.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn layout_reads_native_map_title_extension() {
    // LayerLib 10.1 保存的扩展计数、无键头和 MapTitle 对象体。
    let extension = [
        0x01, 0x00, 0x00, 0x00, 0x4e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xdf, 0x91, 0x3f,
        0x7a, 0xe3, 0xb9, 0xd1, 0x11, 0x87, 0x56, 0x00, 0x00, 0xf8, 0x75, 0x17, 0x20, 0x01, 0x00,
        0x03, 0x00, 0x14, 0x00, 0x00, 0x00, 0x4d, 0x00, 0x61, 0x00, 0x70, 0x00, 0x20, 0x00, 0x54,
        0x00, 0x69, 0x00, 0x74, 0x00, 0x6c, 0x00, 0x65, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
        0x00, 0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(extension);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [entry] = tail.map_title_extensions.as_slice() else {
        panic!("应读取一条无键 MapTitle 扩展");
    };
    assert_eq!(entry.index, 0);
    assert_eq!(entry.body.version, 1);
    assert_eq!(entry.body.common.version, 3);
    assert_eq!(entry.body.common.name, "Map Title");
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    for size in [77_u64, 79] {
        bytes[offset + 4..offset + 12].copy_from_slice(&size.to_le_bytes());
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }

    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    let body_offset = offset + 28;
    let map_offset = body_offset + 28;
    bytes[map_offset..map_offset + 16].copy_from_slice(&MAP_CLASS_ID);
    bytes.splice(map_offset + 16..map_offset + 16, 22_u32.to_le_bytes());
    bytes[offset + 4..offset + 12].copy_from_slice(&82_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.map_title_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + 82]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));

    // Map v0，空名称、空空间参考及各空槽；末尾照明仍是内联定长字段。
    let mut map_body = 0_u16.to_le_bytes().to_vec();
    map_body.extend([2, 0, 0, 0, 0, 0].repeat(2));
    map_body.extend([0; 16 + 12 + 16 + 4 + 40 + 16 + 4 + 18 + 32]);
    bytes.splice(map_offset + 20..map_offset + 20, map_body.iter().copied());
    let size = 82 + map_body.len() as u64;
    bytes[offset + 4..offset + 12].copy_from_slice(&size.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [entry] = tail.map_title_extensions.as_slice() else {
        panic!("完整内联 Map 应保留在 MapTitle 扩展中");
    };
    let (key, map) = entry.body.common.embedded_map.as_ref().unwrap();
    assert_eq!(*key, 22);
    assert_eq!(map.0.version, 0);
    assert_eq!(
        map.1.stop,
        mxd2qgz::maps::map_object::MapSuffixStop::Complete
    );
    assert!(refs.contains(22));
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_bounded_scale_text_and_preserves_unknown_child() {
    use mxd2qgz::maps::map_surround_family::SCALE_TEXT_CLASS_ID;
    use mxd2qgz::objects::number_format::NUMERIC_FORMAT_CLASS_ID;

    fn write_string(body: &mut Vec<u8>, value: &str) {
        let units: Vec<_> = value.encode_utf16().chain([0]).collect();
        body.extend(((units.len() * 2) as u32).to_le_bytes());
        body.extend(units.into_iter().flat_map(u16::to_le_bytes));
    }

    let mut body = vec![3, 0, 3, 0];
    write_string(&mut body, "");
    body.extend([0; 50]); // 空 Map、标志和边界。
    body.extend(1_i32.to_le_bytes());
    write_string(&mut body, "1:1000");
    body.extend(2_i32.to_le_bytes());
    body.extend(3_i32.to_le_bytes());
    let text_element = body.len();
    body.extend([0; 16]);
    write_string(&mut body, "cm");
    write_string(&mut body, "m");
    body.extend(NUMERIC_FORMAT_CLASS_ID);
    body.extend(21_u32.to_le_bytes());
    body.extend(1_u16.to_le_bytes());
    body.extend([0; 22]);
    write_string(&mut body, ":");

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(SCALE_TEXT_CLASS_ID);
    let body_offset = bytes.len();
    bytes.extend(&body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [entry] = tail.scale_text_extensions.as_slice() else {
        panic!("应读取一条无键 ScaleText 扩展");
    };
    assert_eq!(entry.index, 0);
    assert_eq!(entry.body.format(), Some("1:1000"));
    assert_eq!(entry.body.separator(), Some(":"));
    assert_eq!(refs.len(), 2); // Page 键 9 和 NumericFormat 键 21。
    assert!(refs.contains(21));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let size = offset + 4..offset + 12;
    bytes[size.clone()].copy_from_slice(&((body.len() - 1) as u64).to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());

    bytes[size].copy_from_slice(&((body.len() + 4) as u64).to_le_bytes());
    let child_offset = body_offset + text_element;
    bytes[child_offset..child_offset + 16].fill(0xab);
    bytes.splice(child_offset + 16..child_offset + 16, 22_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.scale_text_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        bytes[body_offset..body_offset + body.len() + 4]
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));
}

#[test]
fn layout_preserves_surround_extensions_with_inline_map() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::map_surround_family::{
        MARKER_NORTH_ARROW_CLASS_ID, SCALE_TEXT_CLASS_ID, SCALEBAR_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    let records = [
        (MARKER_NORTH_ARROW_CLASS_ID, &[2, 0, 4, 0][..]),
        (SCALE_TEXT_CLASS_ID, &[3, 0][..]),
        (SCALEBAR_CLASS_ID, &[1, 0][..]),
    ]
    .map(|(class, version)| {
        let mut body = version.to_vec();
        body.extend([3, 0, 2, 0, 0, 0, 0, 0]); // 共用版本 3 和空名称。
        body.extend(MAP_CLASS_ID);
        body.extend(22_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class);
        bytes.extend(&body);
        (class, body)
    });
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.marker_north_arrow_extensions.is_empty());
    assert!(tail.scale_text_extensions.is_empty());
    assert!(tail.scalebar_extensions.is_empty());
    assert_eq!(tail.opaque_extensions.len(), records.len());
    for (index, (entry, (class, body))) in tail.opaque_extensions.iter().zip(records).enumerate() {
        assert_eq!(entry.index, index);
        assert_eq!(entry.class_id, class);
        assert_eq!(entry.body, body);
    }
    assert_eq!(refs.len(), 1);
    assert!(refs.contains(9));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_unkeyed_scale_line_extensions() {
    use mxd2qgz::maps::map_surround_family::{
        SCALE_LINE_CLASS_ID, STEPPED_SCALE_LINE_CLASS_ID, ScaleLineKind10_1,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    for (class, kind) in [
        (SCALE_LINE_CLASS_ID, ScaleLineKind10_1::ScaleLine),
        (
            STEPPED_SCALE_LINE_CLASS_ID,
            ScaleLineKind10_1::SteppedScaleLine,
        ),
    ] {
        let mut body = 1_u16.to_le_bytes().to_vec();
        body.extend(6_u16.to_le_bytes());
        body.extend(3_u16.to_le_bytes());
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 16 + 2 + 32]);
        body.extend([0; 8 + 6 + 4]);
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 4 + 8 + 16 + 4 + 4 + 8 + 16 + 16 + 4 + 8 + 2 + 2]);
        body.extend(1_u16.to_le_bytes());
        let symbol_offset = body.len();
        body.extend([0; 16]);
        body.extend(2_u16.to_le_bytes());
        body.extend([0; 32 + 16 + 8]);
        if kind == ScaleLineKind10_1::SteppedScaleLine {
            body.extend(13_f64.to_le_bytes());
        }

        let encode_layout = |body: &[u8]| {
            let mut bytes = baseline[..offset].to_vec();
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend((body.len() as u64).to_le_bytes());
            bytes.extend(class);
            bytes.extend(body);
            bytes.extend(&baseline[offset + 4..]);
            bytes
        };
        let bytes = encode_layout(&body);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let layout =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        let [line] = layout.scale_line_extensions.as_slice() else {
            panic!("应读取一条无键线式比例尺扩展");
        };
        assert_eq!(line.index, 0);
        assert_eq!(line.body.kind, kind);
        assert_eq!(
            line.body.stepped_bar_height(),
            (kind == ScaleLineKind10_1::SteppedScaleLine).then_some(13.0)
        );
        assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(refs.len(), 1);
        assert_eq!(reader.remaining(), 0);

        let bytes = encode_layout(&body[..body.len() - 1]);
        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert!(refs.is_empty());
        assert_eq!(reader.position(), 0);

        body[symbol_offset..symbol_offset + 16].fill(0x81);
        body.splice(symbol_offset + 16..symbol_offset + 16, 90_u32.to_le_bytes());
        let bytes = encode_layout(&body);
        let mut reader = Reader::new(&bytes);
        let layout =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        assert!(layout.scale_line_extensions.is_empty());
        assert_eq!(layout.opaque_extensions[0].body, body);
        assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
        assert!(!refs.contains(90));
        assert_eq!(reader.remaining(), 0);
    }
}

#[test]
fn layout_reads_unkeyed_fill_scalebar_subclasses() {
    use mxd2qgz::maps::map_surround_family::{
        ALTERNATING_SCALEBAR_CLASS_ID, DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID,
        HOLLOW_SCALEBAR_CLASS_ID, SINGLE_DIVISION_SCALEBAR_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    for (class, fill_count) in [
        (HOLLOW_SCALEBAR_CLASS_ID, 2),
        (ALTERNATING_SCALEBAR_CLASS_ID, 2),
        (DOUBLE_ALTERNATING_SCALEBAR_CLASS_ID, 2),
        (SINGLE_DIVISION_SCALEBAR_CLASS_ID, 1),
    ] {
        let mut body = 1_u16.to_le_bytes().to_vec();
        body.extend(6_u16.to_le_bytes());
        body.extend(3_u16.to_le_bytes());
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 16 + 2 + 32]);
        body.extend([0; 8 + 6 + 4]);
        body.extend([2, 0, 0, 0, 0, 0]);
        body.extend([0; 4 + 8 + 16 + 4 + 4 + 8 + 16 + 16 + 4 + 8 + 2 + 2]);
        body.extend(1_u16.to_le_bytes());
        body.extend(13_f64.to_le_bytes());
        body.extend(vec![0; 16 * fill_count]);
        body.extend(2_u16.to_le_bytes());
        body.extend([0; 32 + 16 + 8]);
        for cut in [0, 1] {
            let mut bytes = baseline[..offset].to_vec();
            bytes.extend(1_u32.to_le_bytes());
            bytes.extend(((body.len() - cut) as u64).to_le_bytes());
            bytes.extend(class);
            bytes.extend(&body[..body.len() - cut]);
            bytes.extend(&baseline[offset + 4..]);
            let mut refs = RefTable10_1::new();
            let mut reader = Reader::new(&bytes);
            let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false);
            if cut != 0 {
                assert!(result.is_err());
                assert!(refs.is_empty());
                assert_eq!(reader.position(), 0);
                continue;
            }
            let layout = result.unwrap();
            let [bar] = layout.scalebar_subclass_extensions.as_slice() else {
                panic!("应读取一条无键填充比例尺扩展");
            };
            assert_eq!(bar.index, 0);
            assert_eq!(bar.body.bar_height(), Some(13.0));
            assert_eq!(bar.body.fill_symbols.len(), fill_count);
            assert!(layout.opaque_extensions.is_empty());
            assert_eq!(layout.version_11_slot, Some(ObjectEntry10_1::Null));
            assert_eq!(refs.len(), 1);
            assert_eq!(reader.position(), bytes.len());
        }
    }
}

#[test]
fn layout_reads_native_default_scalebar_extension() {
    use mxd2qgz::maps::map_surround_family::SCALEBAR_CLASS_ID;

    // Map.dll 10.1 保存的 252 字节无键对象体。
    let body = [
        0x01, 0x00, 0x03, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00,
        0x00, 0x00, 0x00, 0x00, 0xf8, 0x7f, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x03, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x05, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x59, 0x40, 0x01, 0x00, 0x01, 0x00, 0x02, 0x00, 0x0a, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x0a, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x04, 0x00, 0x00, 0x00, 0xfe, 0xff, 0xff, 0xff, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x04,
        0x00, 0x00, 0x00, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(SCALEBAR_CLASS_ID);
    bytes.extend(body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [bar] = tail.scalebar_extensions.as_slice() else {
        panic!("应读取一条独立比例尺扩展");
    };
    assert_eq!(bar.index, 0);
    assert_eq!(bar.body.version, 1);
    assert_eq!(bar.body.common.version, 3);
    assert_eq!(bar.body.head_ints, [3, 4, 5]);
    assert_eq!(bar.body.bar_double, 100.0);
    assert_eq!(bar.body.bar_shorts, [1, 1, 2]);
    assert!(bar.body.stop.is_none());
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    // 原生重存保留了首组旧标量和第一个字体槽之前的 20 个 DWORD。
    let body_start = offset + 4 + 24;
    bytes[body_start + 60..body_start + 86].copy_from_slice(&[
        0xf9, 0xff, 0xff, 0xff, 0x17, 0x00, 0x00, 0x00, 0x29, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0xd0, 0x53, 0x40, 0x03, 0x00, 0x00, 0x00, 0xfe, 0xff,
    ]);
    for (index, chunk) in bytes[body_start + 86..body_start + 166]
        .chunks_exact_mut(4)
        .enumerate()
    {
        chunk.copy_from_slice(&(0xabc0_0000 + index as u32).to_le_bytes());
    }
    // 10.1 重存探针的字体槽间字段和非空字符串。
    for (index, field_offset) in [182, 186, 206, 216, 220, 224, 228, 248]
        .into_iter()
        .enumerate()
    {
        bytes[body_start + field_offset..body_start + field_offset + 4]
            .copy_from_slice(&(0xabd0_0000 + index as u32).to_le_bytes());
    }
    bytes.splice(
        body_start + 210..body_start + 216,
        [6, 0, 0, 0, b'k', 0, b'm', 0, 0, 0],
    );
    bytes[offset + 4..offset + 12].copy_from_slice(&256_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let bar = &tail.scalebar_extensions[0].body;
    assert_eq!(bar.head_ints, [(-7_i32) as u32, 23, 41]);
    assert_eq!(bar.bar_double, 79.25);
    assert_eq!(
        bar.raw_before_tail,
        [0xabc0_0000, 0xabc0_0001, 0xabc0_0002, 0xabc0_0003]
    );
    assert_eq!(
        bar.raw_tail,
        std::array::from_fn(|index| 0xabc0_0004 + index as u32)
    );
    assert!(bar.stop.is_none());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(bar.bar_shorts, [3, 0, (-2_i16) as u16]);
    assert_eq!(bar.mid_pair, [0xabd0_0000, 0xabd0_0001]);
    assert_eq!(bar.tail_uint, Some(0xabd0_0002));
    assert_eq!(bar.tail_string, "km");
    assert_eq!(
        bar.tail_ints,
        [0xabd0_0003, 0xabd0_0004, 0xabd0_0005, 0xabd0_0006]
    );
    assert_eq!(bar.last_uint, Some(0xabd0_0007));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4..offset + 12].copy_from_slice(&255_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_optimization_app_uses_native_legacy_version_boundaries() {
    let class_id = [
        0xbb, 0xd3, 0x13, 0x06, 0xfd, 0x0e, 0xc5, 0x45, 0x85, 0x1c, 0x4b, 0x25, 0xdf, 0xfa, 0x31,
        0x2e,
    ];
    // 10.1 LoadExtensions 探针中，各版本在哨兵前实际消费的体长。
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    for (version, size) in [
        (-1_i16, 2_u64),
        (0, 2),
        (1, 2),
        (2, 30),
        (3, 32),
        (4, 48),
        (5, 34),
        (6, 18),
        (10, 2),
    ] {
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(size.to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(version.to_le_bytes());
        if (2..=5).contains(&version) {
            bytes.extend([0x55; 16]);
        }
        if (2..=4).contains(&version) {
            bytes.extend([1, 0, 2, 0, 3, 0, 4, 0, 5, 0, 0, 0]);
        }
        if (3..=4).contains(&version) {
            bytes.extend([6, 0]);
        }
        if (4..=6).contains(&version) {
            bytes.extend([0; 16]);
        }
        bytes.extend(&baseline[offset + 4..]);

        let mut refs = RefTable10_1::new();
        let mut reader = Reader::new(&bytes);
        let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false);
        if version == 10 {
            assert!(result.is_err());
            assert_eq!(reader.position(), 0);
            assert!(refs.is_empty());
            continue;
        }
        let tail = result.unwrap_or_else(|err| panic!("版本 {version}: {err}"));
        let [extension] = tail.optimization_app_extensions.as_slice() else {
            panic!("版本 {version} 应读取一条地图优化应用扩展");
        };
        assert_eq!(extension.version, version as u16);
        assert_eq!(
            extension.legacy_guid,
            (2..=5).contains(&version).then_some([0x55; 16])
        );
        assert_eq!(
            extension.legacy_values,
            (2..=4).contains(&version).then_some(([1, 2, 3, 4], 5))
        );
        assert_eq!(
            extension.legacy_short,
            (3..=4).contains(&version).then_some(6)
        );
        assert_eq!(
            extension.properties.as_ref().map(|slot| &slot.entry),
            (version >= 4).then_some(&ObjectEntry10_1::Null)
        );
        assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_reads_native_share_info_and_optimization_list_back_reference() {
    let share_id = [
        0x4f, 0x27, 0x02, 0x8f, 0x37, 0x29, 0x8e, 0x4e, 0xab, 0x1d, 0x0f, 0xd0, 0x1b, 0x3a, 0x20,
        0x8b,
    ];
    let app_id = [
        0xbb, 0xd3, 0x13, 0x06, 0xfd, 0x0e, 0xc5, 0x45, 0x85, 0x1c, 0x4b, 0x25, 0xdf, 0xfa, 0x31,
        0x2e,
    ];
    let mut share = [0_u8; 36];
    share[0] = 2;
    share[4] = 2;
    share[30] = 2;
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend(36_u64.to_le_bytes());
    bytes.extend(share_id);
    bytes.extend(share);
    let app_header = bytes.len();
    bytes.extend(98_u64.to_le_bytes());
    bytes.extend(app_id);
    bytes.extend(8_u16.to_le_bytes());
    bytes.extend([0; 16]); // 空属性集。
    bytes.extend(2_u32.to_le_bytes());
    bytes.extend(share_id);
    bytes.extend(75_u32.to_le_bytes());
    bytes.extend(share);
    bytes.extend(share_id);
    bytes.extend(75_u32.to_le_bytes());
    bytes.extend(78_u64.to_le_bytes());
    bytes.extend(app_id);
    bytes.extend(7_u16.to_le_bytes());
    bytes.extend([0; 16]); // 空属性集。
    bytes.extend(share_id);
    bytes.extend(76_u32.to_le_bytes());
    bytes.extend(share);
    bytes.extend(0_u32.to_le_bytes()); // v7 单槽之后仍有列表计数。
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.share_info_extensions.as_slice() else {
        panic!("应读取一条无键 ShareInfo 扩展");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(extension.body.version, 2);
    assert_eq!(extension.body.flag, 0);
    assert_eq!(extension.body.first_string, "");
    assert_eq!(extension.body.second_string.as_deref(), Some(""));
    assert_eq!(
        extension.body.server_connection.entry,
        ObjectEntry10_1::Null
    );
    let [app, legacy] = tail.optimization_app_extensions.as_slice() else {
        panic!("应读取 v8 和 v7 地图优化应用扩展");
    };
    assert_eq!(app.entry_count, Some(2));
    let [first, second] = app.share_entries.as_slice() else {
        panic!("应读取新 ShareInfo 对象及其回引");
    };
    assert_eq!(first.body.as_ref(), Some(&extension.body));
    assert_eq!(
        second.entry,
        ObjectEntry10_1::BackReference {
            class_id: share_id,
            key: 75
        }
    );
    assert_eq!(legacy.version, 7);
    assert_eq!(legacy.entry_count, Some(0));
    assert!(legacy.share_entries.is_empty());
    assert_eq!(
        legacy.legacy_share_entry.as_ref().unwrap().body.as_ref(),
        Some(&extension.body)
    );
    assert!(refs.contains(76));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
    assert!(refs.contains(75));

    bytes[app_header] -= 1;
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert!(refs.is_empty());
}

#[test]
fn layout_reads_optimization_app_extension_and_preserves_unknown_entries() {
    use mxd2qgz::objects::property_set::PROPERTY_SET_CLASS_ID;

    let class_id = [
        0xbb, 0xd3, 0x13, 0x06, 0xfd, 0x0e, 0xc5, 0x45, 0x85, 0x1c, 0x4b, 0x25, 0xdf, 0xfa, 0x31,
        0x2e,
    ];
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());

    // 原生 v9 默认记录。
    bytes.extend(38_u64.to_le_bytes());
    bytes.extend(class_id);
    bytes.extend(9_u16.to_le_bytes());
    bytes.extend([0; 36]);

    // 构造 v4 的旧字段和已支持的非空 PropertySet。
    bytes.extend(58_u64.to_le_bytes());
    bytes.extend(class_id);
    bytes.extend(4_u16.to_le_bytes());
    bytes.extend([0x55; 16]);
    for value in [1_u16, 2, 3, 4] {
        bytes.extend(value.to_le_bytes());
    }
    bytes.extend(5_u32.to_le_bytes());
    bytes.extend(6_u16.to_le_bytes());
    bytes.extend(PROPERTY_SET_CLASS_ID);
    bytes.extend(71_u32.to_le_bytes());
    bytes.extend([1, 0, 0, 0, 0, 0]);

    // 后续对象未知时，回退整个扩展且撤销已登记的属性集。
    let mut opaque = 8_u16.to_le_bytes().to_vec();
    opaque.extend(PROPERTY_SET_CLASS_ID);
    opaque.extend(73_u32.to_le_bytes());
    opaque.extend([1, 0, 0, 0, 0, 0]);
    opaque.extend(1_u32.to_le_bytes());
    opaque.extend([0x77; 16]);
    opaque.extend(74_u32.to_le_bytes());
    bytes.extend((opaque.len() as u64).to_le_bytes());
    bytes.extend(class_id);
    bytes.extend(&opaque);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [default, legacy] = tail.optimization_app_extensions.as_slice() else {
        panic!("应读取两条地图优化应用扩展");
    };
    assert_eq!(
        (default.index, default.version, default.entry_count),
        (0, 9, Some(0))
    );
    assert_eq!(
        default.properties.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(
        default.server_connection.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(
        (legacy.index, legacy.version, legacy.legacy_guid),
        (1, 4, Some([0x55; 16]))
    );
    assert_eq!(legacy.legacy_values, Some(([1, 2, 3, 4], 5)));
    assert_eq!(legacy.legacy_short, Some(6));
    assert!(legacy.properties.as_ref().unwrap().body.is_some());
    assert!(refs.contains(71));
    assert!(!refs.contains(73));
    assert!(!refs.contains(74));
    let [unread] = tail.opaque_extensions.as_slice() else {
        panic!("应保留一条含未知对象的扩展");
    };
    assert_eq!(
        (unread.index, unread.class_id, &unread.body),
        (2, class_id, &opaque)
    );
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 37;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_geographic_and_projected_coordinate_system_extensions() {
    use mxd2qgz::maps::page_layout_tail::LayoutCoordinateSystemBody10_1;
    use mxd2qgz::objects::{
        spatial_reference::PROJECTED_COORDINATE_SYSTEM_CLASS_ID,
        spatial_reference_slots::GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID,
    };

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    let mut headers = Vec::new();
    for (class_id, size, version, double_count) in [
        (GEOGRAPHIC_COORDINATE_SYSTEM_CLASS_ID, 121_u64, 7_u16, 12),
        (PROJECTED_COORDINATE_SYSTEM_CLASS_ID, 105, 6, 10),
    ] {
        headers.push(bytes.len());
        bytes.extend(size.to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(version.to_le_bytes());
        bytes.extend([0; 21]); // 空 WKT、四个空域字符串、垂向标志。
        for index in 0..double_count {
            if index == double_count - 10 {
                bytes.extend(0_u16.to_le_bytes()); // 精度标志在范围之后。
            }
            bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
        }
    }
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [geographic, projected] = tail.coordinate_system_extensions.as_slice() else {
        panic!("应读取地理和投影坐标系扩展");
    };
    assert_eq!((geographic.index, projected.index), (0, 1));
    let LayoutCoordinateSystemBody10_1::Geographic(geographic) = &geographic.body else {
        panic!("应读取地理坐标系");
    };
    let LayoutCoordinateSystemBody10_1::Projected(projected) = &projected.body else {
        panic!("应读取投影坐标系");
    };
    assert_eq!((geographic.save_version, projected.save_version), (7, 6));
    assert!(geographic.wkt.is_empty() && projected.wkt.is_empty());
    assert_eq!(
        geographic.extent.unwrap().map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 2]
    );
    assert_eq!(
        projected.trailing_doubles.unwrap().map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 3]
    );
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    for header in headers {
        let mut truncated = bytes.clone();
        truncated[header] -= 1;
        let mut reader = Reader::new(&truncated);
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), baseline_refs);
    }
}

#[test]
fn layout_reads_native_unknown_coordinate_system_extension() {
    use mxd2qgz::objects::spatial_reference_slots::UNKNOWN_COORDINATE_SYSTEM_CLASS_ID;

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(122_u64.to_le_bytes());
    bytes.extend(UNKNOWN_COORDINATE_SYSTEM_CLASS_ID);
    bytes.extend(3_u16.to_le_bytes());
    bytes.extend(16_u32.to_le_bytes());
    for unit in "Unknown".encode_utf16().chain([0]) {
        bytes.extend(unit.to_le_bytes());
    }
    for _ in 0..3 {
        bytes.extend([2, 0, 0, 0, 0, 0]);
    }
    bytes.extend(0_u16.to_le_bytes());
    for _ in 0..10 {
        bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
    }
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [extension] = tail.unknown_coordinate_system_extensions.as_slice() else {
        panic!("应读取一条 UnknownCoordinateSystem 扩展");
    };
    assert_eq!(extension.index, 0);
    assert_eq!(extension.body.save_version, 3);
    assert_eq!(extension.body.strings, ["Unknown", "", "", ""]);
    let precision = extension.body.precision.as_ref().unwrap();
    assert_eq!(precision.flags, 0);
    assert_eq!(
        precision.doubles.map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 7]
    );
    assert_eq!(
        extension.body.tolerances.unwrap().map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 3]
    );
    assert!(tail.opaque_extensions.is_empty());
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    for size in [121, 123] {
        bytes[offset + 4] = size;
        let mut reader = Reader::new(&bytes);
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), baseline_refs);
    }
}

#[test]
fn layout_reads_native_envelope_extension_without_object_key() {
    use mxd2qgz::objects::envelope::{ENVELOPE_CLASS_ID, SpatialReferenceEntry10_1};

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(54_u64.to_le_bytes());
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(3_u16.to_le_bytes());
    for _ in 0..4 {
        bytes.extend(0x7ff8_0000_0000_0001_u64.to_le_bytes());
    }
    bytes.extend([0; 20]); // 属性标志和空空间参考对象头。
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [envelope] = tail.envelope_extensions.as_slice() else {
        panic!("应读取一条 Envelope 扩展");
    };
    assert_eq!(envelope.index, 0);
    assert_eq!(envelope.body.version, 3);
    assert_eq!(
        envelope.body.coords.map(f64::to_bits),
        [0x7ff8_0000_0000_0001; 4]
    );
    assert_eq!(envelope.body.attribute_flags, Some(0));
    assert!(matches!(
        envelope.body.spatial_reference,
        Some(SpatialReferenceEntry10_1::Null)
    ));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let baseline_refs = refs.len();
    bytes[offset + 4] = 53;
    let mut reader = Reader::new(&bytes);
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), baseline_refs);
}

#[test]
fn layout_reads_native_uid_extension_without_object_key() {
    use mxd2qgz::layers::feature_layer_tail::UID_CLASS_ID;

    // 10.1 LayerLib 写出的 UID v1，扩展头后直接是 23 字节对象体。
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend(23_u64.to_le_bytes());
    bytes.extend(UID_CLASS_ID);
    bytes.extend(1_u16.to_le_bytes());
    bytes.extend([0; 21]);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [uid] = tail.uid_extensions.as_slice() else {
        panic!("应读取一条 UID 扩展");
    };
    assert_eq!(uid.index, 0);
    assert_eq!(uid.body.version, 1);
    assert_eq!(uid.body.flag, 0);
    assert_eq!(uid.body.guid, [0; 16]);
    assert_eq!(uid.body.value_18, 0);
    assert!(tail.version_11_slot.is_some());
    assert_eq!(reader.remaining(), 0);
    let mut baseline_reader = Reader::new(&baseline);
    let mut baseline_refs = RefTable10_1::new();
    read_page_layout_tail_10_1(
        &mut baseline_reader,
        &mut baseline_refs,
        11,
        0,
        8192,
        |_| false,
    )
    .unwrap();
    assert_eq!(refs.len(), baseline_refs.len());

    for bad_size in [22, 24] {
        bytes[offset + 4] = bad_size;
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert!(refs.is_empty());
    }
}

#[test]
fn bounded_layout_extensions_preserve_unknown_and_leave_following_slot_aligned() {
    use std::io::Write;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    use mxd2qgz::maps::map_surround::{
        AOI_BOOKMARK_CLASS_ID, FEATURE_BOOKMARK_CLASS_ID, LEGEND_CLASS_ID,
    };
    use mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID;
    let empty = [2, 0, 0, 0, 0, 0];
    let mut aoi = vec![0; 2 + 16];
    aoi.extend(empty);
    let mut feature = vec![0; 2 + 4 + 16];
    feature.extend(empty);
    let mut legend = vec![2, 0, 1, 0];
    legend.extend(empty);
    legend.extend([0; 32]);
    legend.extend(empty);
    legend.extend([0; 12]);
    let mut frame = vec![4, 0];
    frame.extend([0; 16 + 8]);
    frame.extend([2, 0, 3, 0]);
    frame.extend([0; 16 + 4 + 2 + 2]);
    frame.extend(empty.repeat(2));
    frame.extend([0; 4 + 16 + 32 + 2 + 16]);
    let mut map = vec![0; 2];
    map.extend(empty.repeat(2));
    map.extend([0; 16 + 12 + 16 + 4 + 40 + 16 + 4 + 18 + 32]);
    let snap_class = |id| {
        [
            id, 0x81, 0xe0, 0x31, 0x02, 0xcb, 0xd1, 0x11, 0x87, 0x6c, 0, 0, 0xf8, 0x75, 0x17, 0x20,
        ]
    };
    let unknown_class = [0x93; 16];
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(12_u32.to_le_bytes());
    for (class_id, body) in [
        (unknown_class, &[0xaa, 0xbb, 0xcc][..]),
        (optimization_class, &[][..]),
        (optimization_class, &[1, 0, 0, 0, 0, 0][..]),
        (
            optimization_class,
            &[0xff, 0xff, 0xff, 0xff, 0xff, 0xff][..],
        ),
        (AOI_BOOKMARK_CLASS_ID, aoi.as_slice()),
        (FEATURE_BOOKMARK_CLASS_ID, feature.as_slice()),
        (LEGEND_CLASS_ID, legend.as_slice()),
        (MAP_FRAME_CLASS_ID, frame.as_slice()),
        (mxd2qgz::maps::map_object::MAP_CLASS_ID, map.as_slice()),
        (snap_class(0xac), &[0; 10]),
        (snap_class(0xad), &[0; 20]),
        (snap_class(0xae), &[0; 12]),
    ] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(body);
    }
    bytes.extend(&baseline[extensions_offset + 4..]);
    let end = bytes.len();
    bytes.extend(0x1234_u16.to_le_bytes());

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert_eq!(tail.map_extensions.len(), 1);
    assert_eq!(tail.map_extensions[0].index, 8);
    assert_eq!(tail.map_extensions[0].prefix.version, 0);
    assert_eq!(
        tail.map_extensions[0].suffix.stop,
        mxd2qgz::maps::map_object::MapSuffixStop::Complete
    );
    assert_eq!(tail.opaque_extensions.len(), 2);
    assert_eq!(tail.opaque_extensions[0].index, 0);
    assert_eq!(tail.opaque_extensions[0].class_id, unknown_class);
    assert_eq!(tail.opaque_extensions[0].body, [0xaa, 0xbb, 0xcc]);
    assert_eq!(tail.opaque_extensions[1].index, 1);
    assert!(tail.opaque_extensions[1].body.is_empty());
    assert_eq!(tail.optimization_extensions.len(), 2);
    assert_eq!(tail.optimization_extensions[0].version, 1);
    let old = &tail.optimization_extensions[1];
    assert_eq!(old.version, u16::MAX);
    assert!(old.prepare_results.is_empty());
    assert!(old.string_2.is_none());
    assert!(tail.version_11_slot.is_some());
    assert_eq!(reader.position(), end);

    use mxd2qgz::maps::page_layout_prefix::PAGE_LAYOUT_CLASS_ID;
    let mut page = PAGE_LAYOUT_CLASS_ID.to_vec();
    page.extend(1_u32.to_le_bytes());
    page.extend(11_u16.to_le_bytes());
    page.extend([0; 8]);
    page.extend(&bytes[..end]);
    page.extend(0_u16.to_le_bytes());

    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("布局扩展.mxd");
    let mut document = cfb::create(&path).unwrap();
    for (name, data) in [("/Maps", &[0; 8][..]), ("/PageLayout", page.as_slice())] {
        document
            .create_stream(name)
            .unwrap()
            .write_all(data)
            .unwrap();
    }
    drop(document);
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_mxd2qgz"))
        .arg("parse")
        .arg(&path)
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("已解析扩展 MapOptimizationLayoutExtension × 2"),
        "{stdout}"
    );
    for class in [
        "AOIBookmark",
        "FeatureBookmark",
        "Legend",
        "MapFrame",
        "Map",
        "RulerSettings",
        "SnapGrid",
        "SnapGuides",
    ] {
        assert!(
            stdout.contains(&format!("已解析扩展 {class} × 1")),
            "{stdout}"
        );
    }
    for (index, class, length) in [(0, unknown_class, 3), (1, optimization_class, 0)] {
        let class = mxd2qgz::storage::class_id_hex(&class);
        assert!(
            stdout.contains(&format!("保留扩展[{index}]，类 {class}，{length} 字节")),
            "{stdout}"
        );
    }

    bytes[extensions_offset + 4..extensions_offset + 12].copy_from_slice(&8192_u64.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn layout_optimization_extension_reads_connection_and_shared_reference() {
    use mxd2qgz::layers::cache_tile_reader::AGS_SERVER_CONNECTION_NAME;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    for is_new in [true, false] {
        let mut body = 3_u16.to_le_bytes().to_vec();
        body.extend([0; 4]); // 空准备结果。
        body.extend([2, 0, 0, 0, 0, 0]); // 空字符串。
        body.extend([0; 8]);
        body.extend(if is_new {
            AGS_SERVER_CONNECTION_NAME
        } else {
            [0x93; 16]
        });
        body.extend(73_u32.to_le_bytes());
        if is_new {
            body.extend(1_u16.to_le_bytes());
            body.extend([0; 16]); // 空 PropertySet。
        }
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(optimization_class);
        bytes.extend(body);
    }
    bytes.extend(&baseline[extensions_offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let connection = tail.optimization_extensions[0]
        .server_connection
        .as_ref()
        .unwrap();
    assert_eq!(connection.body.as_ref().unwrap().version, 1);
    let reference = tail.optimization_extensions[1]
        .server_connection
        .as_ref()
        .unwrap();
    assert!(matches!(
        reference.entry,
        ObjectEntry10_1::BackReference { key: 73, .. }
    ));
    assert!(refs.contains(73));
    assert_eq!(reader.position(), bytes.len());

    let mut reader = Reader::new(&bytes[..bytes.len() - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);

    // 未知连接名出现在第二条扩展时，第一条及其对象键仍应保留。
    let mut unknown = bytes.clone();
    let second_body_start = unknown.len() - 8 - (2 + 4 + 6 + 8 + 20);
    let second_connection = unknown.len() - 8 - 20;
    unknown[second_connection + 16..second_connection + 20].copy_from_slice(&74_u32.to_le_bytes());
    let mut reader = Reader::new(&unknown);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert_eq!(tail.optimization_extensions.len(), 1);
    let [opaque] = tail.opaque_extensions.as_slice() else {
        panic!("应保留未知连接名所在的布局扩展");
    };
    assert_eq!(opaque.index, 1);
    assert_eq!(opaque.body, unknown[second_body_start..unknown.len() - 8]);
    assert!(refs.contains(73));
    assert!(!refs.contains(74));
    assert_eq!(reader.position(), unknown.len());

    // 伪装为正确 CLSID 的回引仍不能把 Page 当作连接名。
    let reference_start = bytes.len() - 8 - 20;
    bytes[reference_start..reference_start + 16].copy_from_slice(&AGS_SERVER_CONNECTION_NAME);
    bytes[reference_start + 16..reference_start + 20].copy_from_slice(&9_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

#[test]
fn layout_optimization_extension_reads_prepare_result_versions_and_options() {
    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let converter_class = [
        0x24, 0x42, 0x31, 0x97, 0xa2, 0x2d, 0x39, 0x49, 0xac, 0xc5, 0xdd, 0x7c, 0x0a, 0x7b, 0xfc,
        0x8b,
    ];
    let mut body = 1_u16.to_le_bytes().to_vec();
    body.extend(2_i32.to_le_bytes());
    for version in [1_i16, 2] {
        body.extend(version.to_le_bytes());
        body.extend(17_u32.to_le_bytes());
        body.extend(19_u32.to_le_bytes());
        body.extend(converter_class);
        body.extend(73_u32.to_le_bytes());
        if version == 1 {
            body.extend(1_i16.to_le_bytes());
            body.extend(23_u32.to_le_bytes());
            body.extend([
                0x4f, 0xfa, 0xe9, 0xe7, 0xc6, 0xfc, 0x3d, 0x48, 0x94, 0x50, 0xff, 0x38, 0xb6, 0xa2,
                0xc3, 0x15,
            ]);
            body.extend(74_u32.to_le_bytes());
            body.extend(1_u16.to_le_bytes());
            body.extend([0; 16]); // 模板参数内的空属性集。
            body.extend([0; 32]); // 空 IUnknown 和 IMap。
        } else {
            body.extend(1_i32.to_le_bytes());
            body.extend([0; 16]);
        }
    }
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(optimization_class);
    bytes.extend(body);
    bytes.extend(&baseline[extensions_offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let results = &tail.optimization_extensions[0].prepare_results;
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].raw_longs, [17, 19]);
    assert_eq!(results[0].converter.body.as_ref().unwrap().raw_long, 23);
    assert_eq!(
        results[0].legacy_map.as_ref().unwrap().entry,
        ObjectEntry10_1::Null
    );
    assert_eq!(results[1].objects, [ObjectEntry10_1::Null]);
    assert!(matches!(
        results[1].converter.entry,
        ObjectEntry10_1::BackReference { key: 73, .. }
    ));
    assert!(matches!(
        results[0].converter.body.as_ref().unwrap().properties.body,
        Some(mxd2qgz::maps::page_layout_tail::ConverterProperties10_1::RasterTemplate(_))
    ));
    assert!(refs.contains(73) && refs.contains(74));
    assert_eq!(reader.position(), bytes.len());

    let mut reader = Reader::new(&bytes[..bytes.len() - 1]);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
    // 转换选项或其属性集类未知时仍读到布局后继字段。
    let body_start = extensions_offset + 4 + 24;
    let converter_class = body_start + 2 + 4 + 2 + 8;
    let property_class = converter_class + 20 + 2 + 4;
    for offset in [converter_class, property_class] {
        let mut bytes = bytes.clone();
        bytes[offset..offset + 16].fill(0x77);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        refs.register(91);
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        assert!(tail.optimization_extensions.is_empty());
        let [opaque] = tail.opaque_extensions.as_slice() else {
            panic!("应保留一条布局优化扩展");
        };
        assert_eq!(opaque.body, bytes[body_start..bytes.len() - 8]);
        assert_eq!(refs.len(), 2);
        assert!(refs.contains(91));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_preserves_optimization_with_unknown_prepare_result_object() {
    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let mut body = 1_u16.to_le_bytes().to_vec();
    body.extend(1_u32.to_le_bytes());
    body.extend(2_u16.to_le_bytes());
    body.extend([0; 8 + 16]); // 两个 LONG 和空转换选项。
    body.extend(1_u32.to_le_bytes());
    body.extend([0x77; 16]);
    body.extend(74_u32.to_le_bytes());
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(optimization_class);
    bytes.extend(&body);
    bytes.extend(&baseline[offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.optimization_extensions.is_empty());
    let [opaque] = tail.opaque_extensions.as_slice() else {
        panic!("应保留一条有界扩展");
    };
    assert_eq!(
        (opaque.index, opaque.class_id, &opaque.body),
        (0, optimization_class, &body)
    );
    assert!(!refs.contains(74));
    assert_eq!(reader.position(), bytes.len());

    use mxd2qgz::layers::group_layer::GROUP_LAYER_CLASS_ID;
    let body_start = offset + 4 + 24;
    let class_start = body_start + body.len() - 20;
    bytes[class_start..class_start + 16].copy_from_slice(&GROUP_LAYER_CLASS_ID);
    let mut group = 1_u16.to_le_bytes().to_vec();
    group.extend([2, 0, 0, 0, 0, 0]); // 空名称。
    group.extend([0; 6 + 16 + 4]); // 标量和空子层集合。
    let size = (body.len() + group.len()) as u64;
    bytes[offset + 4..offset + 12].copy_from_slice(&size.to_le_bytes());
    bytes.splice(body_start + body.len()..body_start + body.len(), group);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.opaque_extensions.is_empty());
    assert!(matches!(
        tail.optimization_extensions[0].prepare_results[0]
            .objects
            .as_slice(),
        [ObjectEntry10_1::NewObject {
            class_id: GROUP_LAYER_CLASS_ID,
            key: 74
        }]
    ));
    assert!(refs.contains(74));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_prepare_results_read_new_maps_and_validate_legacy_map_key() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let map = complete_layout_map_v18();

    let mut body = 1_u16.to_le_bytes().to_vec();
    body.extend(3_i32.to_le_bytes());
    for (version, key, is_new) in [(1_u16, 73_u32, true), (2, 74, true), (1, 74, false)] {
        body.extend(version.to_le_bytes());
        body.extend([0; 8 + 16]);
        if version == 1 {
            body.extend([0; 16]); // 空 IUnknown，随后是固定 IMap。
        } else {
            body.extend(1_i32.to_le_bytes());
        }
        // 回引槽按实际登记的 Map 实例查询接口。
        body.extend(if is_new { MAP_CLASS_ID } else { [0x93; 16] });
        body.extend(key.to_le_bytes());
        if is_new {
            body.extend(&map);
        }
    }
    let baseline = layout_tail(11, 0);
    let extensions_offset = baseline.len() - 12;
    let mut bytes = baseline[..extensions_offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((body.len() as u64).to_le_bytes());
    bytes.extend(optimization_class);
    bytes.extend(&body);
    bytes.extend(&baseline[extensions_offset + 4..]);

    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let results = &tail.optimization_extensions[0].prepare_results;
    let legacy_map = results[0]
        .legacy_map
        .as_ref()
        .unwrap()
        .body
        .as_ref()
        .unwrap();
    assert_eq!(legacy_map.0.version, 18);
    assert!(matches!(
        results[1].objects[0],
        ObjectEntry10_1::NewObject { key: 74, .. }
    ));
    assert!(matches!(
        results[2].legacy_map.as_ref().unwrap().entry,
        ObjectEntry10_1::BackReference { key: 74, .. }
    ));
    assert_eq!(reader.position(), bytes.len());

    let back_reference_key = bytes.len() - 8 - 4;
    bytes[back_reference_key..back_reference_key + 4].copy_from_slice(&9_u32.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    assert!(read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err());
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), 0);
}

fn complete_layout_map_v18() -> Vec<u8> {
    let mut map = 18_u16.to_le_bytes().to_vec();
    map.extend([2, 0, 0, 0, 0, 0].repeat(2));
    map.extend([0; 16 + 8]); // 空空间参考及两组图层。
    map.extend((-1_i32).to_le_bytes());
    map.extend([0; 16 + 4 + 32 + 8 + 16 + 4]);
    map.extend(0xffff_u16.to_le_bytes());
    map.extend([0; 2 + 8 + 2 + 4 + 16 + 12 + 32]);
    map.extend([0; 2 + 16 + 2 + 16 + 2 + 2 + 8]);
    map.extend([0; 4 + 4 + 2 + 8 + 4 + 8 + 2 + 16]);
    map
}

#[test]
fn page_layout_tail_reads_new_map_and_checks_registered_map_references() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;

    let baseline = layout_tail(0, 0);
    let offset = baseline.len() - (16 + 8 + 64);
    let mut new_map = MAP_CLASS_ID.to_vec();
    new_map.extend(73_u32.to_le_bytes());
    new_map.extend(complete_layout_map_v18());
    let mut bytes = baseline.clone();
    bytes.splice(offset..offset + 16, new_map);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 0, 0, 8192, |_| false).unwrap();
    assert_eq!(result.map_body.unwrap().0.version, 18);
    assert_eq!(reader.position(), bytes.len());

    let mut reference = baseline;
    reference[offset..offset + 16].copy_from_slice(&[0x93; 16]);
    reference.splice(offset + 16..offset + 16, 73_u32.to_le_bytes());
    // 第二次读取时将纸张改为前一条已读对象的回引。
    reference.drain(20..20 + (2 + 4 + 4 + 2 + 4 + 16 + 32 + 4 + 3 * 16));
    let mut reader = Reader::new(&reference);
    let result = read_page_layout_tail_10_1(&mut reader, &mut refs, 0, 0, 8192, |_| false).unwrap();
    assert!(matches!(
        result.map,
        ObjectEntry10_1::BackReference { key: 73, .. }
    ));
    assert_eq!(reader.position(), reference.len());
}

#[test]
fn page_layout_v11_reads_bounded_page_index_and_rolls_back_short_regions() {
    let class = [
        0x02, 0xb3, 0x84, 0x93, 0xe4, 0x16, 0x27, 0x4f, 0xa6, 0xa8, 0x8c, 0x0c, 0x99, 0xf1, 0x25,
        0x79,
    ];
    let mut object = class.to_vec();
    object.extend(73_u32.to_le_bytes());
    object.extend(2_u16.to_le_bytes());
    object.extend(mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID);
    object.extend(74_u32.to_le_bytes());
    object.extend(4_u16.to_le_bytes());
    object.extend(mxd2qgz::maps::map_object::MAP_CLASS_ID);
    object.extend(75_u32.to_le_bytes());
    object.extend(complete_layout_map_v18());
    object.extend([0; 8 + 2 + 2 + 16 + 2]);
    object.extend([2, 0, 0, 0, 0, 0].repeat(2));
    object.extend([0; 4 + 16 + 16 + 16 + 2]);
    object.extend([0; 16]); // 空要素图层。
    let string_count_offset = object.len();
    object.extend(1_i32.to_le_bytes());
    object.extend([2, 0, 0, 0, 0, 0]);
    object.extend(17_u32.to_le_bytes());
    let raw_offset = object.len();
    object.extend([0x93; 32]);
    let feature = mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID;
    object.extend(2_i32.to_le_bytes());
    object.extend(feature);
    object.extend(76_u32.to_le_bytes());
    object.extend(1_u16.to_le_bytes());
    object.extend([2, 0, 0, 0, 0, 0].repeat(2));
    object.extend([0; 6 + 16 + 16 + 16]);
    object.extend([2, 0, 0, 0, 0, 0]);
    object.extend([0; 16 + 2 + 4 + 16]);
    object.extend([2, 0, 0, 0, 0, 0].repeat(2));
    object.extend([0; 8 + 16 + 2 + 16 + 4 + 2]);
    object.extend(feature);
    object.extend(76_u32.to_le_bytes());
    object.extend(18_u32.to_le_bytes());
    object.extend([0; 48]);
    object.extend(19_u32.to_le_bytes());

    let baseline = layout_tail(11, 0);
    let extension_offset = baseline.len() - 12;
    let mut extension = baseline[..extension_offset].to_vec();
    extension.extend(1_u32.to_le_bytes());
    extension.extend(((object.len() - 20) as u64).to_le_bytes());
    extension.extend(class);
    extension.extend(&object[20..]);
    extension.extend(&baseline[extension_offset + 4..]);

    let mut reader = Reader::new(&extension);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [(0, index)] = tail.page_index_extensions.as_slice() else {
        panic!("应读取无键 PageIndex 扩展");
    };
    assert_eq!(index.loaded_index_modes(), [0x9393_9393, 19]);
    assert!(refs.contains(74) && refs.contains(75));
    assert!(!refs.contains(73));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), extension.len());

    // 未知列表项出现在内联地图框和 Map 之后，整条扩展的子键都应回滚。
    let body_offset = extension_offset + 28;
    let first_object = body_offset + raw_offset - 20 + 32 + 4;
    extension[first_object..first_object + 16].fill(0x81);
    let mut reader = Reader::new(&extension);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.page_index_extensions.is_empty());
    assert_eq!(
        tail.opaque_extensions[0].body,
        extension[body_offset..body_offset + object.len() - 20]
    );
    assert!(!refs.contains(74) && !refs.contains(75) && !refs.contains(76));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), extension.len());

    let mut bytes = layout_tail(11, 0);
    let offset = bytes.len() - 8;
    bytes.truncate(offset);
    bytes.extend((object.len() as u64).to_le_bytes());
    bytes.extend(object);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let index = tail.page_index.unwrap();
    assert_eq!(index.loaded_index_modes(), [0x9393_9393, 19]);
    let frame = index.frame_body.unwrap();
    assert_eq!(frame.prefix.frame_key, 74);
    assert_eq!(frame.embedded_map.unwrap().0.version, 18);
    assert!(refs.contains(74) && refs.contains(75));
    assert_eq!(index.strings, [""]);
    assert_eq!(index.raw_fields, [0x93; 32]);
    assert!(index.objects[0].body.is_some());
    assert!(matches!(
        index.objects[1].entry,
        ObjectEntry10_1::BackReference { key: 76, .. }
    ));
    assert!(refs.contains(76));
    assert_eq!(
        (index.first_long, index.second_long, index.version_2_long),
        (17, 18, Some(19))
    );
    assert!(refs.contains(73));
    assert_eq!(reader.position(), bytes.len());

    let mut reference = layout_tail(11, 0);
    reference.truncate(reference.len() - 8);
    reference.drain(20..20 + (2 + 4 + 4 + 2 + 4 + 16 + 32 + 4 + 3 * 16));
    reference.extend(23_u64.to_le_bytes());
    reference.extend([0x95; 16]);
    reference.extend(73_u32.to_le_bytes());
    reference.extend([0xaa, 0xbb, 0xcc]);
    let mut reader = Reader::new(&reference);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(matches!(
        tail.version_11_slot,
        Some(ObjectEntry10_1::BackReference { key: 73, .. })
    ));
    assert_eq!(tail.page_index_reference_suffix, [0xaa, 0xbb, 0xcc]);
    assert_eq!(reader.position(), reference.len());

    // 把同一包装改成指向已登记的 MapFrame，不能把它当作 PageIndex。
    let key_offset = reference.len() - 7;
    reference[key_offset..key_offset + 4].copy_from_slice(&74_u32.to_le_bytes());
    let original_refs = refs.len();
    let mut reader = Reader::new(&reference);
    let error =
        read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::Unsupported);
    assert_eq!(reader.position(), 0);
    assert_eq!(refs.len(), original_refs);

    for end in offset..bytes.len() {
        let mut reader = Reader::new(&bytes[..end]);
        let mut refs = RefTable10_1::new();
        assert!(
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).is_err()
        );
        assert_eq!(reader.position(), 0);
        assert_eq!(refs.len(), 0);
    }
    let count_offset = offset + 8 + string_count_offset;
    bytes[count_offset..count_offset + 4].copy_from_slice(&(-1_i32).to_le_bytes());
    bytes.drain(count_offset + 4..count_offset + 10);
    let size = (bytes.len() - offset - 8) as u64;
    bytes[offset..offset + 8].copy_from_slice(&size.to_le_bytes());
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let index = tail.page_index.unwrap();
    assert_eq!(index.string_count, -1);
    assert!(index.strings.is_empty());
    assert_eq!(index.first_long, 17);
    assert_eq!(reader.position(), bytes.len());
    let raw_position = offset + 8 + raw_offset - 6;
    bytes.truncate(bytes.len() - 4);
    let size = (bytes.len() - offset - 8) as u64;
    bytes[offset..offset + 8].copy_from_slice(&size.to_le_bytes());
    for version in [0_u16, 1] {
        bytes[offset + 28..offset + 30].copy_from_slice(&version.to_le_bytes());
        for (stored, modes) in [[0, 2], [0, 0], [0, 1], [1, 2], [2, 2], [5, 2]]
            .into_iter()
            .enumerate()
        {
            bytes[raw_position + 12..raw_position + 16]
                .copy_from_slice(&(stored as u32).to_le_bytes());
            let mut reader = Reader::new(&bytes);
            let mut refs = RefTable10_1::new();
            let tail =
                read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
            let index = tail.page_index.unwrap();
            assert_eq!(index.version, version);
            assert_eq!(index.loaded_index_modes(), modes);
            assert_eq!(reader.position(), bytes.len());
        }
    }
}

#[test]
#[ignore = "需要本地下载的 ArcGIS Online 地图册示例"]
fn map_book_data_driven_pages_reads_page_index() {
    use mxd2qgz::layers::feature_layer::FEATURE_LAYER_CLASS_ID;
    use mxd2qgz::layers::layer_list::{LayerBodyPrefix10_1, LayerEntryObject};
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::mxd_maps::parse_mxd_streams_10_1_with_version;
    use mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID;
    use mxd2qgz::version::mxd_version::identify_version;

    let mut document =
        cfb::open("temp/pageindex-public/GenerateMapBookWithIndexPages_10_v2/7_MapPages_DDP.mxd")
            .unwrap();
    let mut read = |name| {
        let mut bytes = Vec::new();
        document
            .open_stream(name)
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        bytes
    };
    let version = identify_version(&read("/Version")).unwrap();
    assert_eq!(
        (version.text.as_str(), version.compatibility_short),
        ("10.0", 18)
    );
    let maps = read("/Maps");
    let page = read("/PageLayout");
    let report = parse_mxd_streams_10_1_with_version(&maps, Some(&page), Some(&version)).unwrap();
    assert_eq!(report.confirmed_tail.unwrap().0 + 4, maps.len());
    let layers = report.layer_list.unwrap();
    let index_layer = &layers.entries[3];
    assert_eq!(index_layer.offset, 0xbda4);
    assert!(matches!(
        index_layer.parsed,
        Some(LayerBodyPrefix10_1::FeatureLayer(_))
    ));
    assert!(matches!(
        index_layer.object,
        LayerEntryObject::Entry(ObjectEntry10_1::NewObject {
            class_id: FEATURE_LAYER_CLASS_ID,
            key: 346,
        })
    ));
    let layout = report.page_layout.unwrap();
    let index_frame = &layout.map_frames[0].prefix;
    assert_eq!(index_frame.frame_key, 706);
    assert_eq!(
        index_frame.map,
        ObjectEntry10_1::BackReference {
            class_id: MAP_CLASS_ID,
            key: 29,
        }
    );
    assert_eq!(layout.consumed_end_offset(), page.len());
    let tail = layout.tail.unwrap();
    let index = tail.page_index.unwrap();
    assert_eq!(layout.prefix.version, 14);
    assert_eq!(layout.consumed_elements, 32);
    assert_eq!(index.version, 2);
    assert_eq!(
        index.frame,
        ObjectEntry10_1::BackReference {
            class_id: MAP_FRAME_CLASS_ID,
            key: 706,
        }
    );
    assert_eq!(
        index.layer.entry,
        ObjectEntry10_1::BackReference {
            class_id: FEATURE_LAYER_CLASS_ID,
            key: 346,
        }
    );
    assert_eq!(index.strings, ["PageName", "PageNumber", "", "", "", ""]);
    assert_eq!(index.loaded_index_modes(), [0, 2]);
}

#[test]
fn layout_last_prepare_result_layer_uses_extension_boundary() {
    const RASTER_LAYER_CLASS_ID: [u8; 16] = [
        0xc9, 0x71, 0x23, 0xd0, 0xf7, 0x35, 0xd2, 0x11, 0xb1, 0xf2, 0, 0xc0, 0x4f, 0x8e, 0xde, 0xff,
    ];
    use mxd2qgz::layers::raster_dataset_name::RASTER_DATASET_NAME_CLASS_ID;

    let optimization_class = [
        0x9f, 0xd8, 0x29, 0x6c, 0xba, 0xb7, 0xb0, 0x4f, 0xa8, 0x8d, 0xfe, 0xa7, 0x7a, 0x03, 0xba,
        0x0e,
    ];
    let empty_string = [2, 0, 0, 0, 0, 0];
    for (version, pair) in [(1_u16, false), (1, true), (2, false)] {
        let mut body = version.to_le_bytes().to_vec();
        body.extend(1_u32.to_le_bytes());
        body.extend(2_u16.to_le_bytes());
        body.extend([0; 8 + 16]);
        body.extend(1_u32.to_le_bytes());
        body.extend(RASTER_LAYER_CLASS_ID);
        body.extend(74_u32.to_le_bytes());
        body.extend(12_i32.to_le_bytes());
        body.extend(empty_string.repeat(2));
        body.extend([0; 6]);
        body.extend(1_i32.to_le_bytes());
        body.extend(RASTER_DATASET_NAME_CLASS_ID);
        body.extend(75_u32.to_le_bytes());
        body.extend(4_i32.to_le_bytes());
        body.extend(empty_string.repeat(4));
        body.extend([0; 16 + 8]);
        body.extend(empty_string);
        body.extend([0; 16 + 22 + 4 + 4 + 8 + 32 + 8 + 16]);
        body.extend(empty_string);
        body.extend([0; 16]);
        if pair {
            body.extend([0; 32]);
        }
        if version == 2 {
            body.extend(empty_string);
        }
        let baseline = layout_tail(11, 0);
        let offset = baseline.len() - 12;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(optimization_class);
        bytes.extend(body);
        bytes.extend(&baseline[offset + 4..]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        assert_eq!(
            tail.optimization_extensions.len(),
            usize::from(version == 1)
        );
        assert_eq!(tail.opaque_extensions.len(), usize::from(version == 2));
        assert_eq!(refs.contains(74), version == 1);
        assert_eq!(refs.contains(75), version == 1);
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_reads_legend_extension_and_rolls_back_unknown_item() {
    use mxd2qgz::maps::map_surround::LEGEND_CLASS_ID;

    let mut legend = 2_u16.to_le_bytes().to_vec();
    legend.extend(1_u16.to_le_bytes());
    let empty = [2, 0, 0, 0, 0, 0];
    legend.extend(empty);
    legend.extend([0; 32]);
    legend.extend(empty);
    legend.extend([0; 8]);
    for unknown_item in [false, true] {
        let mut body = legend.clone();
        body.extend(u32::from(unknown_item).to_le_bytes());
        if unknown_item {
            body.extend([0x81; 16]);
            body.extend(111_u32.to_le_bytes());
            body.push(0xab);
        }
        let baseline = layout_tail(11, 0);
        let offset = baseline.len() - 12;
        let mut bytes = baseline[..offset].to_vec();
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(LEGEND_CLASS_ID);
        bytes.extend(&body);
        bytes.extend(&baseline[offset + 4..]);
        let mut reader = Reader::new(&bytes);
        let mut refs = RefTable10_1::new();
        let tail =
            read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
        if unknown_item {
            assert!(tail.legend_extensions.is_empty());
            assert_eq!(tail.opaque_extensions[0].body, body);
        } else {
            assert_eq!(tail.legend_extensions[0].body.version, 2);
            assert!(tail.opaque_extensions.is_empty());
        }
        assert!(!refs.contains(111));
        assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
        assert_eq!(reader.position(), bytes.len());
    }
}

#[test]
fn layout_reads_bookmark_extensions_with_unknown_child_fallback() {
    use mxd2qgz::maps::map_object::BookmarkElement10_1;
    use mxd2qgz::maps::map_surround::{AOI_BOOKMARK_CLASS_ID, FEATURE_BOOKMARK_CLASS_ID};

    let name = [4, 0, 0, 0, b'A', 0, 0, 0];
    let mut aoi = 1_u16.to_le_bytes().to_vec();
    aoi.extend([0; 16]);
    aoi.extend(name);
    let mut feature = 1_u16.to_le_bytes().to_vec();
    feature.extend(42_i32.to_le_bytes());
    feature.extend([0; 16]);
    feature.extend(name);
    let mut unknown = feature[..6].to_vec();
    unknown.extend([0x81; 16]);
    unknown.extend(113_u32.to_le_bytes());
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    for (class_id, body) in [
        (AOI_BOOKMARK_CLASS_ID, aoi),
        (FEATURE_BOOKMARK_CLASS_ID, unknown.clone()),
        (FEATURE_BOOKMARK_CLASS_ID, feature),
    ] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(body);
    }
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [aoi, feature] = tail.bookmark_extensions.as_slice() else {
        panic!("应读取两条已知书签扩展");
    };
    assert_eq!((aoi.index, feature.index), (0, 2));
    assert!(matches!(&aoi.body, BookmarkElement10_1::AoiBookmark(value) if value.name == "A"));
    assert!(
        matches!(&feature.body, BookmarkElement10_1::FeatureBookmark(value) if value.raw_int32 == 42)
    );
    assert_eq!(tail.opaque_extensions[0].body, unknown);
    assert!(!refs.contains(113));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn unkeyed_map_frame_extension_reuses_session_map() {
    use mxd2qgz::maps::map_object::MAP_CLASS_ID;
    use mxd2qgz::maps::page_layout_prefix::MAP_FRAME_CLASS_ID;
    use mxd2qgz::storage::object_refs::read_object_entry_10_1;

    let mut root = MAP_CLASS_ID.to_vec();
    root.extend(77_u32.to_le_bytes());
    let mut frame = 4_u16.to_le_bytes().to_vec();
    frame.extend(&root);
    frame.extend([0; 8]);
    frame.extend(2_u16.to_le_bytes());
    frame.extend(3_u16.to_le_bytes());
    frame.extend([0; 16 + 4 + 2 + 2]);
    frame.extend([2, 0, 0, 0, 0, 0].repeat(2));
    frame.extend([0; 4 + 16 + 32 + 2 + 16]);

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((frame.len() as u64).to_le_bytes());
    bytes.extend(MAP_FRAME_CLASS_ID);
    let body_offset = bytes.len();
    bytes.extend(&frame);
    bytes.extend(&baseline[offset + 4..]);

    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&root), &mut refs).unwrap();
    let mut reader = Reader::new(&bytes);
    let tail =
        read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |key| key == 77).unwrap();
    let [(0, parsed)] = tail.map_frame_extensions.as_slice() else {
        panic!("应读取无键地图框");
    };
    assert_eq!(parsed.prefix.map_offset, body_offset + 2);
    assert!(matches!(
        parsed.prefix.map,
        ObjectEntry10_1::BackReference { key: 77, .. }
    ));
    assert_eq!(refs.len(), 2);
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());

    let mut refs = RefTable10_1::new();
    read_object_entry_10_1(&mut Reader::new(&root), &mut refs).unwrap();
    let mut reader = Reader::new(&bytes);
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.map_frame_extensions.is_empty());
    assert_eq!(tail.opaque_extensions[0].body, frame);
    assert_eq!(refs.len(), 2);
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_preserves_envelope_with_unknown_spatial_reference() {
    use mxd2qgz::objects::envelope::ENVELOPE_CLASS_ID;

    let mut envelope = 3_u16.to_le_bytes().to_vec();
    envelope.extend([0; 32 + 4]);
    envelope.extend([0x81; 16]);
    envelope.extend(114_u32.to_le_bytes());
    envelope.push(0x7f);

    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(1_u32.to_le_bytes());
    bytes.extend((envelope.len() as u64).to_le_bytes());
    bytes.extend(ENVELOPE_CLASS_ID);
    bytes.extend(&envelope);
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    assert!(tail.envelope_extensions.is_empty());
    assert_eq!(tail.opaque_extensions[0].body, envelope);
    assert!(!refs.contains(114));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn unkeyed_page_extension_preserves_unknown_color_and_continues() {
    let class_id = [
        0x6f, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73,
        0x2a,
    ];
    let mut page = 1_u16.to_le_bytes().to_vec();
    page.extend(55_u32.to_le_bytes());
    page.extend([0; 4 + 2 + 4 + 16 + 32 + 4]);
    let mut unknown = page.clone();
    unknown.extend([0x81; 16]);
    unknown.extend(115_u32.to_le_bytes());
    unknown.extend([0; 32]);
    page.extend([0; 48]);
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(2_u32.to_le_bytes());
    for body in [&unknown, &page] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend(class_id);
        bytes.extend(body);
    }
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [(1, page)] = tail.page_extensions.as_slice() else {
        panic!("应读取第二条页面扩展");
    };
    assert_eq!(page.paper_id, 55);
    assert_eq!(tail.opaque_extensions[0].body, unknown);
    assert!(!refs.contains(115));
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}

#[test]
fn layout_reads_unkeyed_ruler_grid_and_guides() {
    use mxd2qgz::maps::page_layout_tail::LayoutSnapSettings10_1;

    let mut ruler = vec![1, 0];
    ruler.extend(2.5_f64.to_le_bytes());
    let mut grid = vec![1, 0, 7, 0];
    grid.extend(3.0_f64.to_le_bytes());
    grid.extend(4.0_f64.to_le_bytes());
    let mut guides = vec![1, 0, 1, 0, 0, 0];
    guides.extend(5.0_f64.to_le_bytes());
    guides.extend([0; 6]);
    let baseline = layout_tail(11, 0);
    let offset = baseline.len() - 12;
    let mut bytes = baseline[..offset].to_vec();
    bytes.extend(3_u32.to_le_bytes());
    for (id, body) in [(0xac, ruler), (0xad, grid), (0xae, guides)] {
        bytes.extend((body.len() as u64).to_le_bytes());
        bytes.extend([
            id, 0x81, 0xe0, 0x31, 0x02, 0xcb, 0xd1, 0x11, 0x87, 0x6c, 0, 0, 0xf8, 0x75, 0x17, 0x20,
        ]);
        bytes.extend(body);
    }
    bytes.extend(&baseline[offset + 4..]);
    let mut reader = Reader::new(&bytes);
    let mut refs = RefTable10_1::new();
    let tail = read_page_layout_tail_10_1(&mut reader, &mut refs, 11, 0, 8192, |_| false).unwrap();
    let [
        (0, LayoutSnapSettings10_1::Ruler(ruler)),
        (1, LayoutSnapSettings10_1::Grid(grid)),
        (2, LayoutSnapSettings10_1::Guides(guides)),
    ] = tail.snap_settings_extensions.as_slice()
    else {
        panic!("应读取三条设置扩展");
    };
    assert_eq!(ruler.interval, 2.5);
    assert_eq!(grid.spacing, [3.0, 4.0]);
    assert_eq!(guides.positions, [5.0]);
    assert_eq!(tail.version_11_slot, Some(ObjectEntry10_1::Null));
    assert_eq!(reader.position(), bytes.len());
}
