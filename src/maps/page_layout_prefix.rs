//! ArcMap 10.1 PageLayout 对象体的元素循环前缀。
//!
//! PageLayout.dll 10.1.0.3035 的 Load `0x7b6e4e30` 读取无符号版本、
//! 4 字节成员和有符号元素数；版本小于 7 使用普通对象读取，否则使用
//! ExtraSafeReadObject。调用者须先从对象流消费 PageLayout 对象头并保留
//! 跨流引用表。此处不跳过元素体，也不猜测未知成员的业务含义。

use crate::maps::map_object::MAP_CLASS_ID;
use crate::maps::rectangle_element::{
    CIRCLE_ELEMENT_CLASS_ID, ELLIPSE_ELEMENT_CLASS_ID, RectShapeElement10_1,
    read_rect_shape_element_10_1,
};
use crate::objects::element_body::{
    ElementBody10_1, ParagraphTextElement10_1, TextElementBody10_1, read_element_body_of_class_10_1,
};
use crate::storage::object_refs::{ObjectEntry10_1, RefTable10_1, read_object_entry_10_1};
use crate::storage::object_stream::{ObjectHeader, read_header_10_1};
use crate::stream::reader::Reader;
use std::io::{self, ErrorKind};

/// PageLayout 类标识（Windows 字节序）。
pub const PAGE_LAYOUT_CLASS_ID: [u8; 16] = [
    0x6e, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];

/// Layer.dll 10.1 FrameElement（直接委派 BaseFrameElement Load）。
pub const FRAME_ELEMENT_CLASS_ID: [u8; 16] = [
    0xc5, 0xa2, 0x1b, 0xe0, 0xb2, 0x24, 0xd3, 0x11, 0xb8, 0xaa, 0, 0x60, 0x08, 0x02, 0xe6, 0x03,
];

/// MapFrame 类标识；MapElements.dll 10.1.0.3035 的 GetClassID 0x795709f0。
pub const MAP_FRAME_CLASS_ID: [u8; 16] = [
    0x70, 0xd7, 0x94, 0xdd, 0x6d, 0x83, 0xd0, 0x11, 0x87, 0xec, 0x08, 0x00, 0x09, 0xec, 0x73, 0x2a,
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageLayoutMapFramePrefix10_1<K = u32> {
    pub frame_key: K,
    pub version: u16,
    /// 第一处 IMap 槽在 /PageLayout 内的绝对偏移。
    pub map_offset: usize,
    pub map: ObjectEntry10_1,
    /// 读取窗口中 IMap 槽之后的剩余字节数；嵌套地图框的窗口还包含宿主后段。
    pub remaining_in_element: usize,
}

/// 读取有界 MapFrame 元素的版本与 IMap 槽；已有 Map 必须来自共享对象流会话。
/// 成功将游标推进至 IMap 槽之后，失败不提交游标或登记表。
pub fn read_page_layout_map_frame_prefix_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<PageLayoutMapFramePrefix10_1> {
    let (mut prefix, mut region) = read_extra_safe_element_region(reader, max_bytes)?;
    let mut header = region.clone();
    let frame = read_map_frame_prefix(&mut region, prefix.position(), table)?;
    prefix.read_bytes(region.position())?;
    *reader = prefix;
    read_object_entry_10_1(&mut header, table)?;
    Ok(frame)
}

/// 完整读取一个有界 MapFrame。任何内嵌体未闭合，均不提交游标或键表。
pub fn read_page_layout_map_frame_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<super::map_frame::MapFrame10_1> {
    let (prefix, mut region) = read_extra_safe_element_region(reader, max_bytes)?;
    let mut prefix = prefix;
    let mut refs = table.clone();
    let body = read_map_frame(
        &mut region,
        prefix.position(),
        max_bytes,
        &mut refs,
        &|_| true,
    )?;
    if region.remaining() != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "MapFrame 未完整消费声明范围",
        ));
    }
    prefix.read_bytes(region.position())?;
    *reader = prefix;
    *table = refs;
    Ok(body)
}

pub(super) fn read_map_frame_prefix(
    region: &mut Reader<'_>,
    region_offset: usize,
    table: &RefTable10_1,
) -> io::Result<PageLayoutMapFramePrefix10_1> {
    read_map_frame_prefix_inner(region, region_offset, table, false)
}

fn read_map_frame_prefix_inner(
    region: &mut Reader<'_>,
    region_offset: usize,
    table: &RefTable10_1,
    allow_new_map: bool,
) -> io::Result<PageLayoutMapFramePrefix10_1> {
    let ObjectHeader::Object {
        class_id,
        key: frame_key,
    } = read_header_10_1(region)?
    else {
        return Err(io::Error::new(ErrorKind::InvalidData, "MapFrame 元素为空"));
    };
    if class_id != MAP_FRAME_CLASS_ID || table.contains(frame_key) {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "此槽不是新 MapFrame 对象",
        ));
    }
    read_map_frame_body_prefix(region, region_offset, table, allow_new_map, frame_key)
}

fn read_map_frame_body_prefix<K>(
    region: &mut Reader<'_>,
    region_offset: usize,
    table: &RefTable10_1,
    allow_new_map: bool,
    frame_key: K,
) -> io::Result<PageLayoutMapFramePrefix10_1<K>> {
    let version = region.read_u16_le()?;
    if version as i16 > 4 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "不支持的 MapFrame 版本",
        ));
    }
    let map_offset = region_offset + region.position();
    let map = match read_header_10_1(region)? {
        ObjectHeader::Null => ObjectEntry10_1::Null,
        ObjectHeader::Object { class_id, key }
            if table.contains(key)
                && table.registered_class(key).unwrap_or_else(|| {
                    if table.contains_map(key) {
                        MAP_CLASS_ID
                    } else {
                        class_id
                    }
                }) == MAP_CLASS_ID =>
        {
            ObjectEntry10_1::BackReference {
                class_id: MAP_CLASS_ID,
                key,
            }
        }
        ObjectHeader::Object {
            class_id: MAP_CLASS_ID,
            key,
        } if allow_new_map && !table.contains(key) => ObjectEntry10_1::NewObject {
            class_id: MAP_CLASS_ID,
            key,
        },
        ObjectHeader::Object { key, .. } => {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                format!("未支持的 MapFrame IMap 槽：/PageLayout:0x{map_offset:x}，键 {key}"),
            ));
        }
    };
    Ok(PageLayoutMapFramePrefix10_1 {
        frame_key,
        version,
        map_offset,
        map,
        remaining_in_element: region.remaining(),
    })
}

fn read_extra_safe_element_region<'a>(
    reader: &Reader<'a>,
    max_bytes: usize,
) -> io::Result<(Reader<'a>, Reader<'a>)> {
    let mut prefix = reader.clone();
    let size = u64::from_le_bytes(prefix.read_bytes(8)?.try_into().unwrap());
    if (1..16).contains(&size) || size > max_bytes as u64 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "不支持的页面元素范围",
        ));
    }
    let region = prefix.clone().read_region(size as usize)?;
    Ok((prefix, region))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageLayoutPrefix10_1 {
    pub version: u16,
    pub raw_member: u32,
    pub element_count_raw: i32,
    pub element_count: u32,
    pub extra_safe: bool,
}

/// 读取元素循环之前的固定前缀；错误时不推进游标。
pub fn read_page_layout_prefix_10_1(
    reader: &mut Reader<'_>,
    max_elements: u32,
) -> io::Result<PageLayoutPrefix10_1> {
    let mut trial = reader.clone();
    let version = u16::from_le_bytes(trial.read_bytes(2)?.try_into().unwrap());
    if version >= 16 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "PageLayout 版本不受支持",
        ));
    }
    let raw_member = u32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let count = i32::from_le_bytes(trial.read_bytes(4)?.try_into().unwrap());
    let element_count = count.max(0) as u32;
    if element_count > max_elements {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "PageLayout 元素数量无效或超过限额",
        ));
    }
    let prefix = PageLayoutPrefix10_1 {
        version,
        raw_member,
        element_count_raw: count,
        element_count,
        extra_safe: version >= 7,
    };
    *reader = trial;
    Ok(prefix)
}

/// 读取一个页面元素的 ExtraSafe 包装和已支持的元素体。
///
/// 此入口需要包装内存在一个新对象。遇到不支持的类、内层停止或范围
/// 不匹配时整体回滚。调用者负责按原文档的跨流顺序提供引用表。
pub fn read_page_layout_element_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    table: &mut RefTable10_1,
) -> io::Result<(ObjectEntry10_1, ElementBody10_1)> {
    let (mut trial, mut region) = read_extra_safe_element_region(reader, max_bytes)?;
    let mut refs = table.clone();
    let (entry, body) = read_complete_element_body(&mut region, max_bytes, &mut refs)?;
    if region.remaining() != 0 {
        return Err(io::Error::new(
            ErrorKind::InvalidData,
            "页面元素未完整消费声明范围",
        ));
    }
    trial.read_bytes(region.position())?;
    *reader = trial;
    *table = refs;
    Ok((entry, body))
}

fn read_complete_element_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<(ObjectEntry10_1, ElementBody10_1)> {
    let entry = read_object_entry_10_1(reader, refs)?;
    let ObjectEntry10_1::NewObject { class_id, .. } = entry else {
        return Err(io::Error::new(ErrorKind::Unsupported, "页面元素并非新对象"));
    };
    let body = read_element_body_of_class_10_1(&class_id, reader, max_bytes, refs)?;
    if let Some(stop) = body.stop() {
        return Err(io::Error::new(ErrorKind::Unsupported, stop.describe()));
    }
    Ok((entry, body))
}

/// 已顺序读出的布局元素集合及可识别的尾段。
#[derive(Debug, Clone, PartialEq)]
pub struct PageLayoutElements10_1 {
    pub prefix: PageLayoutPrefix10_1,
    pub map_frames: Vec<super::map_frame::MapFrame10_1>,
    pub surround_frames: Vec<super::surround_frame::MapSurroundFrame10_1>,
    /// 不带对象体的元素槽，保存其序号、槽起点和条目。
    pub indirect_elements: Vec<(u32, usize, ObjectEntry10_1)>,
    /// 普通元素槽查询 IElement 后得到空输出，保留序号、偏移和原回引。
    pub unresolved_element_references: Vec<(u32, usize, ObjectEntry10_1)>,
    /// 已确认走占位恢复的元素，保留序号、包装起点及完整包装字节。
    pub placeholder_elements: Vec<(u32, usize, Vec<u8>)>,
    /// ExtraSafe 回引头之后的原始字节，保存序号与流偏移。
    pub element_reference_suffixes: Vec<(u32, usize, Vec<u8>)>,
    pub rectangles: Vec<super::rectangle_element::RectangleElement10_1>,
    /// 圆和椭圆元素，保留各自的类标识。
    pub circles_and_ellipses: Vec<([u8; 16], RectShapeElement10_1)>,
    pub frame_elements: Vec<(u32, super::map_frame::BaseFrameElement10_1)>,
    pub paragraphs: Vec<(u32, ParagraphTextElement10_1)>,
    /// 普通 TextElement 与 PmfTitleTextElement 的元素键与已解析体；与
    /// `paragraphs` 分列，后者的段落体自带装饰块。
    pub text_elements: Vec<(u32, TextElementBody10_1)>,
    pub pictures: Vec<(u32, super::picture_element::PictureElement10_1)>,
    /// 已解析但尚无投影路径的根级元素体（Marker、Line、Polygon、
    /// MultiPatch、Text3d、InkGraphic）的元素键与体。没有 QGIS 对应项的
    /// 三类由投影层逐个说明，其余等待映射，不在读取层丢弃。
    pub other_elements: Vec<(u32, ElementBody10_1)>,
    pub groups: Vec<super::group_element::GroupElement10_1>,
    pub consumed_elements: u32,
    /// 元素列表末端；元素未读完时为首个未解析元素的位置。
    pub end_offset: usize,
    pub stop: Option<String>,
    pub tail: Option<super::page_layout_tail::PageLayoutTail10_1>,
    pub tail_error: Option<String>,
    /// 文档加载器在 PageLayout 对象体之后读取；非零时后接打印纸张及打印机。
    pub print_settings_flag: Option<u16>,
    pub print_settings: Option<super::print_settings::PrintSettings10_1>,
}

impl PageLayoutElements10_1 {
    pub fn consumed_end_offset(&self) -> usize {
        if let Some(settings) = self.print_settings.as_ref() {
            return settings.end_offset;
        }
        self.tail.as_ref().map_or(self.end_offset, |tail| {
            tail.end_offset + usize::from(self.print_settings_flag.is_some()) * 2
        })
    }
}

/// 用 /Maps 的同一键表解析 /PageLayout 根与元素集合。
/// 按原生顺序遍历；未知类或嵌套对象会停止，避免遗漏其可能登记的键。
pub(super) fn read_page_layout_elements_10_1(
    page: &[u8],
    max_bytes: usize,
    refs: &mut RefTable10_1,
    document_version: Option<&crate::version::mxd_version::MxdVersionReport>,
    is_root_map: impl Fn(u32) -> bool,
) -> io::Result<PageLayoutElements10_1> {
    let mut reader = Reader::new(page);
    match read_header_10_1(&mut reader)? {
        ObjectHeader::Object { class_id, key }
            if class_id == PAGE_LAYOUT_CLASS_ID && !refs.contains(key) =>
        {
            let prefix = read_page_layout_prefix_10_1(&mut reader, 65_536)?;
            refs.register(key);
            let mut result =
                read_page_layout_body(&mut reader, max_bytes, refs, &is_root_map, prefix)?;
            if result.tail.is_some() {
                // 0x7b708d00 在 PageLayout::Load 之后读取文档级打印设置标记。
                match reader.read_u16_le() {
                    Ok(flag) => {
                        result.print_settings_flag = Some(flag);
                        if flag != 0 {
                            use super::print_settings::PrintSaveFormat10_1;
                            // 写侧版本表 0x7b71c840：8.3 存 v7，9.0 存 v9。
                            let save_index =
                                document_version.and_then(|version| version.candidate_save_index);
                            let format = match (save_index, result.prefix.version, flag) {
                                (Some(0), 7, 1) => PrintSaveFormat10_1::ArcGis83,
                                (Some(1), 9, 1) => PrintSaveFormat10_1::ArcGis90,
                                _ => PrintSaveFormat10_1::Default,
                            };
                            let settings = super::print_settings::read_print_settings_10_1(
                                &mut reader,
                                max_bytes,
                                refs,
                                format,
                            );
                            let settings = settings.or_else(|error| {
                                if result.prefix.version == 7
                                    && flag == 1
                                    && document_version.is_some_and(|version| {
                                        version.text == "9.0" && version.compatibility_short == 10
                                    })
                                {
                                    super::print_settings::read_print_settings_10_1(
                                        &mut reader,
                                        max_bytes,
                                        refs,
                                        PrintSaveFormat10_1::LegacyShortDevMode,
                                    )
                                    .map_err(|_| error)
                                } else {
                                    Err(error)
                                }
                            });
                            match settings {
                                Ok(settings) => result.print_settings = Some(settings),
                                Err(error) => {
                                    result.tail_error = Some(format!("打印设置：{error}"))
                                }
                            }
                        }
                    }
                    Err(error) => {
                        result.tail_error = Some(format!("打印设置标记截断：{error}"));
                    }
                }
            }
            Ok(result)
        }
        _ => Err(io::Error::new(
            ErrorKind::Unsupported,
            "未识别的新 PageLayout 根对象",
        )),
    }
}

/// 在普通 LoadObject 槽中读取布局体，完整消费后提交，留出外层后继字段。
pub(crate) fn read_page_layout_object_10_1(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
) -> io::Result<PageLayoutElements10_1> {
    let mut trial = reader.clone();
    let mut staged = refs.clone();
    let prefix = read_page_layout_prefix_10_1(&mut trial, 65_536)?;
    let result = read_page_layout_body(
        &mut trial,
        max_bytes,
        &mut staged,
        &|key| refs.contains_map(key),
        prefix,
    )?;
    if let Some(reason) = result.stop.as_ref().or(result.tail_error.as_ref()) {
        return Err(io::Error::new(ErrorKind::Unsupported, reason.clone()));
    }
    *reader = trial;
    *refs = staged;
    Ok(result)
}

fn read_page_layout_body(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    is_root_map: &impl Fn(u32) -> bool,
    prefix: PageLayoutPrefix10_1,
) -> io::Result<PageLayoutElements10_1> {
    let mut result = PageLayoutElements10_1 {
        prefix,
        map_frames: Vec::new(),
        surround_frames: Vec::new(),
        indirect_elements: Vec::new(),
        unresolved_element_references: Vec::new(),
        placeholder_elements: Vec::new(),
        element_reference_suffixes: Vec::new(),
        rectangles: Vec::new(),
        circles_and_ellipses: Vec::new(),
        frame_elements: Vec::new(),
        paragraphs: Vec::new(),
        text_elements: Vec::new(),
        pictures: Vec::new(),
        other_elements: Vec::new(),
        groups: Vec::new(),
        consumed_elements: 0,
        end_offset: reader.position(),
        stop: None,
        tail: None,
        tail_error: None,
        print_settings_flag: None,
        print_settings: None,
    };
    for index in 0..result.prefix.element_count {
        let offset = reader.position();
        let mut original = reader.clone();
        match read_element_or_map_frame(
            reader,
            max_bytes,
            refs,
            is_root_map,
            result.prefix.extra_safe,
        ) {
            Ok((element, suffix)) => {
                if !suffix.is_empty() {
                    result.element_reference_suffixes.push((
                        index,
                        reader.position() - suffix.len(),
                        suffix,
                    ));
                }
                match element {
                    PageFrame::Map(frame) => result.map_frames.push(*frame),
                    PageFrame::Surround(frame) => result.surround_frames.push(*frame),
                    PageFrame::Indirect(entry) => {
                        result.indirect_elements.push((index, offset, entry))
                    }
                    PageFrame::UnresolvedReference(entry) => {
                        result
                            .unresolved_element_references
                            .push((index, offset, entry));
                    }
                    PageFrame::Placeholder => {
                        let bytes = original.read_bytes(reader.position() - offset)?;
                        result
                            .placeholder_elements
                            .push((index, offset, bytes.to_vec()));
                    }
                    PageFrame::Rectangle(rect) => result.rectangles.push(*rect),
                    PageFrame::CircleOrEllipse(class_id, body) => {
                        result.circles_and_ellipses.push((class_id, *body));
                    }
                    PageFrame::Base(key, body) => result.frame_elements.push((key, *body)),
                    PageFrame::Paragraph(key, body) => result.paragraphs.push((key, *body)),
                    PageFrame::Text(key, body) => result.text_elements.push((key, *body)),
                    PageFrame::Picture(key, body) => result.pictures.push((key, *body)),
                    PageFrame::Group(body) => result.groups.push(*body),
                    PageFrame::Other(key, body) => result.other_elements.push((key, *body)),
                }
                result.consumed_elements += 1;
                result.end_offset = reader.position();
            }
            Err(error) => {
                result.stop = Some(error.to_string());
                break;
            }
        }
    }
    if result.stop.is_none() {
        match super::page_layout_tail::read_page_layout_tail_10_1(
            reader,
            refs,
            result.prefix.version,
            result.prefix.element_count,
            max_bytes,
            is_root_map,
        ) {
            Ok(tail) => result.tail = Some(tail),
            Err(error) => result.tail_error = Some(error.to_string()),
        }
    }
    Ok(result)
}

enum PageFrame {
    Map(Box<super::map_frame::MapFrame10_1>),
    Surround(Box<super::surround_frame::MapSurroundFrame10_1>),
    Indirect(ObjectEntry10_1),
    UnresolvedReference(ObjectEntry10_1),
    Placeholder,
    Rectangle(Box<super::rectangle_element::RectangleElement10_1>),
    CircleOrEllipse([u8; 16], Box<RectShapeElement10_1>),
    Base(u32, Box<super::map_frame::BaseFrameElement10_1>),
    Paragraph(u32, Box<ParagraphTextElement10_1>),
    Text(u32, Box<TextElementBody10_1>),
    Picture(u32, Box<super::picture_element::PictureElement10_1>),
    Group(Box<super::group_element::GroupElement10_1>),
    /// 其余已解析的元素体：保留键与体，交给投影层说明或等待映射。
    Other(u32, Box<ElementBody10_1>),
}

fn read_element_or_map_frame(
    reader: &mut Reader<'_>,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    is_root_map: &impl Fn(u32) -> bool,
    extra_safe: bool,
) -> io::Result<(PageFrame, Vec<u8>)> {
    let (mut prefix, mut region) = if extra_safe {
        read_extra_safe_element_region(reader, max_bytes)?
    } else {
        // 普通对象无外部长度；各持久化体自行确定结束位置。
        (
            reader.clone(),
            reader.clone().read_region(reader.remaining())?,
        )
    };
    if extra_safe && region.remaining() == 0 {
        // ExtraSafeReadObject 对零长度返回 S_FALSE，布局用占位对象接续。
        *reader = prefix;
        return Ok((PageFrame::Placeholder, Vec::new()));
    }
    let start = prefix.position();
    let mut staged = refs.clone();
    let element = read_page_frame(
        &mut region,
        start,
        max_bytes,
        &mut staged,
        is_root_map,
        extra_safe,
    )
    .map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "页面元素 /PageLayout:0x{:x}：{error}",
                start + region.position()
            ),
        )
    })?;
    let mut suffix = Vec::new();
    if extra_safe && region.remaining() != 0 {
        if let PageFrame::Indirect(ObjectEntry10_1::BackReference { key, .. }) = &element
            && (refs.contains_page_element(*key)
                || matches!(
                    refs.registered_class(*key),
                    Some(
                        MAP_FRAME_CLASS_ID
                            | super::surround_frame::MAP_SURROUND_FRAME_CLASS_ID
                            | super::rectangle_element::RECTANGLE_ELEMENT_CLASS_ID
                            | CIRCLE_ELEMENT_CLASS_ID
                            | ELLIPSE_ELEMENT_CLASS_ID
                            | super::group_element::GROUP_ELEMENT_CLASS_ID
                    )
                ))
        {
            // 已确认的元素回引没有新对象体，ExtraSafe 按声明边界接续。
            suffix = region.read_bytes(region.remaining())?.to_vec();
        } else {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "页面元素未完整消费声明范围",
            ));
        }
    }
    prefix.read_bytes(region.position())?;
    *reader = prefix;
    *refs = staged;
    Ok((element, suffix))
}

fn read_page_frame(
    reader: &mut Reader<'_>,
    start: usize,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    is_root_map: &impl Fn(u32) -> bool,
    extra_safe: bool,
) -> io::Result<PageFrame> {
    use super::surround_frame::{MAP_SURROUND_FRAME_CLASS_ID, read_surround_frame_10_1};

    let mut probe = reader.clone();
    let header = read_header_10_1(&mut probe)?;
    let new_key = match header {
        ObjectHeader::Object { key, .. } if !refs.contains(key) && !is_root_map(key) => Some(key),
        _ => None,
    };
    let element = match header {
        ObjectHeader::Null => {
            if extra_safe {
                // 占位对象复制整个包装，并定位到声明范围末尾。
                probe.read_bytes(probe.remaining())?;
                *reader = probe;
                PageFrame::Placeholder
            } else {
                *reader = probe;
                PageFrame::Indirect(ObjectEntry10_1::Null)
            }
        }
        ObjectHeader::Object { class_id, key } if refs.contains_map(key) || is_root_map(key) => {
            // IElement 查询输出为空，普通槽仍插入空元素，新版则恢复为占位。
            *reader = probe;
            if extra_safe {
                PageFrame::Placeholder
            } else {
                PageFrame::UnresolvedReference(ObjectEntry10_1::BackReference { class_id, key })
            }
        }
        ObjectHeader::Object { class_id, key } if refs.contains(key) => {
            *reader = probe;
            PageFrame::Indirect(ObjectEntry10_1::BackReference { class_id, key })
        }
        ObjectHeader::Object {
            class_id: MAP_FRAME_CLASS_ID,
            ..
        } => {
            let frame = read_map_frame(reader, start, max_bytes, refs, is_root_map)?;
            PageFrame::Map(Box::new(frame))
        }
        ObjectHeader::Object {
            class_id: MAP_SURROUND_FRAME_CLASS_ID,
            ..
        } => {
            let frame = read_surround_frame_10_1(reader, start, max_bytes, refs, is_root_map)?;
            PageFrame::Surround(Box::new(frame))
        }
        ObjectHeader::Object {
            class_id: super::rectangle_element::RECTANGLE_ELEMENT_CLASS_ID,
            ..
        } => {
            let rect =
                super::rectangle_element::read_rectangle_element_10_1(reader, max_bytes, refs)?;
            PageFrame::Rectangle(Box::new(rect))
        }
        ObjectHeader::Object {
            class_id: class_id @ (CIRCLE_ELEMENT_CLASS_ID | ELLIPSE_ELEMENT_CLASS_ID),
            ..
        } => PageFrame::CircleOrEllipse(
            class_id,
            Box::new(read_rect_shape_element_10_1(
                reader, max_bytes, refs, class_id,
            )?),
        ),
        ObjectHeader::Object {
            class_id: super::group_element::GROUP_ELEMENT_CLASS_ID,
            ..
        } => {
            let body = super::group_element::read_group_element_10_1(
                reader,
                start,
                max_bytes,
                refs,
                is_root_map,
            )?;
            PageFrame::Group(Box::new(body))
        }
        ObjectHeader::Object { key, .. } => {
            let (_, body) = read_complete_element_body(reader, max_bytes, refs)?;
            match body {
                ElementBody10_1::FrameElement(body) => PageFrame::Base(key, body),
                ElementBody10_1::ParagraphTextElement(body) => PageFrame::Paragraph(key, body),
                // 普通文本与 PMF 标题共用 TextElement 体；两者在布局中都
                // 表现为文本元素，保留同一分派。
                ElementBody10_1::TextElement(body) | ElementBody10_1::PmfTitleTextElement(body) => {
                    PageFrame::Text(key, body)
                }
                ElementBody10_1::PictureElement(body) => PageFrame::Picture(key, body),
                // Marker、Line、Polygon 与三维、墨迹元素尚无投影路径，保留
                // 键与体交给投影层，不在读取层丢弃。
                body => PageFrame::Other(key, Box::new(body)),
            }
        }
    };
    if let Some(key) = new_key {
        refs.mark_page_element(key);
    }
    Ok(element)
}

/// 在宿主已建立的读事务中读取地图框，校验回引后使用同一张引用表。
pub(crate) fn read_map_frame(
    reader: &mut Reader<'_>,
    start: usize,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    is_root_map: &impl Fn(u32) -> bool,
) -> io::Result<super::map_frame::MapFrame10_1> {
    let mut trial = reader.clone();
    let mut staged = refs.clone();
    let prefix = read_map_frame_prefix_inner(&mut trial, start, &staged, true)?;
    read_object_entry_10_1(&mut reader.clone(), &mut staged)?;
    let frame = finish_map_frame(
        &mut trial,
        start,
        max_bytes,
        &mut staged,
        prefix,
        is_root_map,
    )?;
    *reader = trial;
    *refs = staged;
    Ok(frame)
}

pub(super) fn read_unkeyed_map_frame(
    reader: &mut Reader<'_>,
    start: usize,
    max_bytes: usize,
    refs: &mut RefTable10_1,
    is_root_map: &impl Fn(u32) -> bool,
) -> io::Result<super::map_frame::MapFrame10_1<()>> {
    let prefix = read_map_frame_body_prefix(reader, start, refs, true, ())?;
    finish_map_frame(reader, start, max_bytes, refs, prefix, is_root_map)
}

fn finish_map_frame<K>(
    trial: &mut Reader<'_>,
    start: usize,
    max_bytes: usize,
    staged: &mut RefTable10_1,
    mut prefix: PageLayoutMapFramePrefix10_1<K>,
    is_root_map: &impl Fn(u32) -> bool,
) -> io::Result<super::map_frame::MapFrame10_1<K>> {
    check_root_map_link(&prefix, &|key| is_root_map(key) || staged.contains_map(key))?;
    let embedded_map = if let ObjectEntry10_1::NewObject { key, .. } = prefix.map {
        if staged.contains(key) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "MapFrame 与内嵌 Map 的键重复",
            ));
        }
        Some(staged.with_nested_graphics(|refs| {
            refs.register_new_class(key, MAP_CLASS_ID);
            refs.mark_map(key);
            let body = super::map_object::read_map_with_suffix_10_1(trial, max_bytes, refs)?;
            if body.1.stop != super::map_object::MapSuffixStop::Complete {
                return Err(io::Error::new(
                    io::ErrorKind::Unsupported,
                    body.1.stop.describe(),
                ));
            }
            Ok(Box::new(body))
        })?)
    } else {
        None
    };
    prefix.remaining_in_element = trial.remaining();
    let mut frame = super::map_frame::read_map_frame_tail(
        trial,
        max_bytes,
        staged,
        prefix,
        start,
        is_root_map,
    )?;
    frame.embedded_map = embedded_map;
    Ok(frame)
}

pub(super) fn check_root_map_link<K>(
    frame: &PageLayoutMapFramePrefix10_1<K>,
    is_root_map: &impl Fn(u32) -> bool,
) -> io::Result<()> {
    if matches!(frame.map, ObjectEntry10_1::BackReference { key, .. } if !is_root_map(key)) {
        return Err(io::Error::new(
            ErrorKind::Unsupported,
            "MapFrame 指向尚未确认的根 Map 键",
        ));
    }
    Ok(())
}
