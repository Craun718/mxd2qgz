//! `type="document"` 动态文本的静态文档属性求值。
//!
//! 证据为 `DynamicText.dll` `10.1.0.3035`（SHA-256
//! `a1c4a981…`，ImageBase `0x6f1a0000`）的 `FUN_6f1a1d10`：它读取必填的
//! `property`，用 `FUN_6f1a2970`（去掉全部 ASCII 空格后 `CompareNoCase`）依次
//! 比较 `title`、`summary`、`author`、`category`、`description`、`tags`、
//! `hyperlink`（`String::Find` 子串匹配，标签模板写作 `hyperlink base`）、
//! `credits`、`name`、`path`、`folder`、`datesaved`…`servicelayercredits`，
//! 得到 0..=0x11 的分派索引，经跳转表 `0x6f1a24b0` 调用 `IDocumentInfo2`
//! 的 getter 槽（`+0xc` 起每属性 8 字节，get/put 成对）。
//!
//! 只求值 `/Metadata` 已解析字段能静态确定的属性：`title`、`summary`
//! （`subject`）、`author`、`category`、`description`（`comments`）、`tags`
//! （`keywords`）、`hyperlink`（`hyperlink_base`）、`credits`、`name`（`path`
//! 文件名去扩展名）、`path`、`folder`（`path` 驱动器加目录）。保存、打印、导出
//! 时刻与当前时间没有静态来源，`servicelayercredits`/`attribution` 在 MXD 中
//! 没有已解析字段，保留标签并说明。
//!
//! 10.1 类型库与 `PageLayout.dll` 交叉确认的 `IDocumentInfo2` getter 槽：
//! - 来源：`esriCarto.tlb`（MSFT `10.1`=`0x1000a`，SHA-256 `8a70f409…`）的
//!   `IDocumentInfo2`（`{d3e5c54f-2a84-11d4-9ff2-00c04f6bc78e}`）与
//!   `PageLayout.dll` `10.1.0.3035` `DocumentInfo` 虚表 `0x7b71cb24`。
//! - `+0x14` `get_Subject` → `FUN_7b693730`/`FUN_7b692390`（`this+0x1c`）→ `summary`
//! - `+0x2c` `get_Comments` → `FUN_7b6936b0`/`FUN_7b692480`（`this+0x18`）→ `description`
//! - `+0x5c` `get_Name` → `FUN_7b692660`：`path` 为空返回 `NULL`，否则
//!   `AfCore!FileSystemPath::GetBaseName`（`0x68a816c0`）调 `_wsplitpath` 取 `fname`
//! - `+0x64` `get_Folder` → `FUN_7b692730`：`path` 为空返回 `NULL`，否则
//!   `GetDrive`（`0x68a81540`）+ `GetDirectory`（`0x68a815a0`）调 `_wsplitpath` 取 `drive+dir`
//!
//! 空值与 `emptyStr` 行为（`DynamicText.dll` `10.1.0.3035`）：
//! - 单标签 `FUN_6f1a37a0`（`0x6f1a38b7..0x6f1a3a50`）：provider `get_Text` 返回
//!   `NULL` 或空串（`SysStringLen == 0`）时，若标签含 `emptyStr`（`FUN_6f1a2c90`
//!   不区分大小写子串检查）则直接返回 `emptyStr` 属性值，不加 `newLine`/`preStr`/
//!   `postStr`；否则返回空串 `""`（`0x6f1b04dc`）。
//! - 整段文本 `FUN_6f1a3570`（`0x6f1a3600..0x6f1a36bc`）：拼接结果为空且全文不含
//!   `emptyStr`（且非编辑模式 2）时，加载 `DynamicText.dll` 字符串资源 `0x1af7`
//!   （lang 1033）`"[empty]"` 作为默认占位。

use super::layout_projection::LayoutNote;
use crate::storage::document_metadata::DocumentMetadata10_1;
use std::borrow::Cow;

/// `DynamicText.dll` `10.1.0.3035` 资源 `0x1af7`（lang 1033）空文本默认占位。
pub(super) const EMPTY_DOCUMENT_TEXT_PLACEHOLDER: &str = "[empty]";

/// 复刻 `MSVCR90!_wsplitpath` 的 `(drive, dir, fname)` 拆分，用于 `get_Name` 与 `get_Folder`。
fn split_path_drive_dir_stem(path: &str) -> (&str, &str, &str) {
    let bytes = path.as_bytes();
    let (drive, rest) = if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        (&path[..2], &path[2..])
    } else {
        ("", path)
    };
    let (dir, filename) = match rest.rfind(['\\', '/']) {
        Some(pos) => (&rest[..=pos], &rest[pos + 1..]),
        None => ("", rest),
    };
    let stem = match filename.rfind('.') {
        Some(dot) => &filename[..dot],
        None => filename,
    };
    (drive, dir, stem)
}

/// 求值单个 `type="document"` 标签；无法确定静态值时保留原标签并说明。
///
/// `property` 已由调用方去空格转小写，用于除 `hyperlink` 外的键精确匹配；
/// `raw_property` 仅去掉 ASCII 空格并保留大小写，用于原生 `String::Find` 的
/// 区分大小写子串匹配；`empty_str` 是标签的 `emptyStr` 原值。
pub(super) fn replace_document_tag(
    tag: &str,
    key: Option<u32>,
    property: Option<&str>,
    raw_property: Option<&str>,
    empty_str: Option<&str>,
    metadata: Option<&DocumentMetadata10_1>,
    notes: &mut Vec<LayoutNote>,
) -> Option<String> {
    let (Some(property), Some(raw_property)) = (property, raw_property) else {
        notes.push(LayoutNote {
            key,
            reason: format!("未转换动态文本标记 {tag}（document 缺少 property 属性）"),
        });
        return None;
    };
    let Some(metadata) = metadata else {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "未转换动态文本标记 {tag}（/Metadata 未解析或不可用，\
                 property={raw_property:?} 没有静态来源）"
            ),
        });
        return None;
    };
    // 原生对 hyperlink 用 String::Find 做子串匹配且区分大小写；其余属性在去掉
    // ASCII 空格后 CompareNoCase 精确匹配。
    let value: Option<Cow<'_, str>> = if raw_property.contains("hyperlink") {
        Some(Cow::Borrowed(metadata.hyperlink_base.as_str()))
    } else {
        match property {
            "title" => Some(Cow::Borrowed(metadata.title.as_str())),
            "summary" => Some(Cow::Borrowed(metadata.subject.as_str())),
            "author" => Some(Cow::Borrowed(metadata.author.as_str())),
            "category" => Some(Cow::Borrowed(metadata.category.as_str())),
            "description" => Some(Cow::Borrowed(metadata.comments.as_str())),
            "tags" => Some(Cow::Borrowed(metadata.keywords.as_str())),
            "credits" => metadata.credits.as_deref().map(Cow::Borrowed),
            "path" => metadata.path.as_deref().map(Cow::Borrowed),
            "name" => metadata.path.as_deref().map(|path| {
                if path.is_empty() {
                    Cow::Borrowed("")
                } else {
                    let (_, _, stem) = split_path_drive_dir_stem(path);
                    Cow::Borrowed(stem)
                }
            }),
            "folder" => metadata.path.as_deref().map(|path| {
                if path.is_empty() {
                    Cow::Borrowed("")
                } else {
                    let (drive, dir, _) = split_path_drive_dir_stem(path);
                    if drive.is_empty() {
                        Cow::Borrowed(dir)
                    } else if dir.is_empty() {
                        Cow::Borrowed(drive)
                    } else {
                        Cow::Owned(format!("{drive}{dir}"))
                    }
                }
            }),
            "datesaved" | "timesaved" | "dateprinted" | "timeprinted" | "dateexported"
            | "timeexported" => {
                notes.push(LayoutNote {
                    key,
                    reason: format!(
                        "未转换动态文本标记 {tag}（property={raw_property:?} 是保存、打印、\
                         导出时刻或当前时间，没有静态来源）"
                    ),
                });
                return None;
            }
            "servicelayercredits" | "attribution" => {
                notes.push(LayoutNote {
                    key,
                    reason: format!(
                        "未转换动态文本标记 {tag}（property={raw_property:?} 为服务图层 credits，\
                         MXD 中没有已解析的静态来源）"
                    ),
                });
                return None;
            }
            _ => {
                notes.push(LayoutNote {
                    key,
                    reason: format!(
                        "未转换动态文本标记 {tag}（暂不支持 document property={raw_property:?}）"
                    ),
                });
                return None;
            }
        }
    };
    let Some(value) = value else {
        notes.push(LayoutNote {
            key,
            reason: format!(
                "未转换动态文本标记 {tag}（property={raw_property:?} 的字段在 /Metadata 布局中不存在，保留标签）"
            ),
        });
        return None;
    };
    if value.is_empty() {
        // FUN_6f1a37a0: 为空时若带 emptyStr 则返回其属性值；否则返回空串，
        // 若整个文本元素最终为空且全文不含 emptyStr，由调用方填入 "[empty]"。
        return Some(empty_str.unwrap_or("").to_owned());
    }
    Some(value.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn metadata() -> DocumentMetadata10_1 {
        DocumentMetadata10_1 {
            version: Some(4),
            title: "规划图".to_owned(),
            author: "张三".to_owned(),
            comments: "备注".to_owned(),
            subject: "主题".to_owned(),
            category: "规划".to_owned(),
            keywords: "土地,规划".to_owned(),
            hyperlink_base: r"C:\links".to_owned(),
            credits: Some("制作单位".to_owned()),
            path: Some(r"C:\maps\规划.mxd".to_owned()),
            relative_paths: Some(false),
            access_constraints: Some(String::new()),
            unknown_strings: Vec::new(),
            unknown_words: Vec::new(),
            date_bits: None,
        }
    }

    #[test]
    fn resolves_saved_document_properties() {
        let metadata = metadata();
        let mut notes = Vec::new();
        for (property, expected) in [
            ("title", "规划图"),
            ("summary", "主题"),
            ("author", "张三"),
            ("category", "规划"),
            ("description", "备注"),
            ("tags", "土地,规划"),
            ("hyperlink", r"C:\links"),
            // 标签模板写作 hyperlink base，去空格后按原生子串规则命中。
            ("hyperlinkbase", r"C:\links"),
            ("credits", "制作单位"),
            ("name", "规划"),
            ("path", r"C:\maps\规划.mxd"),
            ("folder", r"C:\maps\"),
        ] {
            notes.clear();
            let tag = format!(r#"<dyn type="document" property="{property}"/>"#);
            let out = replace_document_tag(
                &tag,
                Some(1),
                Some(property),
                Some(property),
                None,
                Some(&metadata),
                &mut notes,
            );
            assert_eq!(out.as_deref(), Some(expected), "{property}");
            assert!(notes.is_empty(), "{property}: {notes:?}");
        }
    }

    #[test]
    fn hyperlink_substring_match_keeps_native_case_sensitivity() {
        let metadata = metadata();
        let mut notes = Vec::new();
        // 标签模板写作 hyperlink base，去空格后仍按原大小写包含 hyperlink，命中。
        for (tag_property, property, raw_property) in [
            ("hyperlink", "hyperlink", "hyperlink"),
            ("hyperlinkbase", "hyperlinkbase", "hyperlinkbase"),
            ("hyperlink base", "hyperlinkbase", "hyperlinkbase"),
        ] {
            notes.clear();
            let tag = format!(r#"<dyn type="document" property="{tag_property}"/>"#);
            let out = replace_document_tag(
                &tag,
                Some(1),
                Some(property),
                Some(raw_property),
                None,
                Some(&metadata),
                &mut notes,
            );
            assert_eq!(out.as_deref(), Some(r"C:\links"), "{tag_property}");
            assert!(notes.is_empty(), "{tag_property}: {notes:?}");
        }

        // 原生 String::Find 区分大小写，HyperLink Base 不能当成 hyperlink。
        notes.clear();
        let tag = r#"<dyn type="document" property="HyperLink Base"/>"#;
        let out = replace_document_tag(
            tag,
            Some(1),
            Some("hyperlinkbase"),
            Some("HyperLinkBase"),
            None,
            Some(&metadata),
            &mut notes,
        );
        assert!(out.is_none());
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("暂不支持"), "{}", notes[0].reason);
    }

    #[test]
    fn splits_path_like_wsplitpath_for_name_and_folder() {
        assert_eq!(
            split_path_drive_dir_stem(r"C:\maps\plan.mxd"),
            ("C:", r"\maps\", "plan")
        );
        assert_eq!(
            split_path_drive_dir_stem(r"C:\plan.mxd"),
            ("C:", r"\", "plan")
        );
        assert_eq!(
            split_path_drive_dir_stem(r"\\server\share\dir\plan.mxd"),
            ("", r"\\server\share\dir\", "plan")
        );
        assert_eq!(split_path_drive_dir_stem("plan.mxd"), ("", "", "plan"));
        assert_eq!(split_path_drive_dir_stem("C:plan.mxd"), ("C:", "", "plan"));
        assert_eq!(
            split_path_drive_dir_stem(r"C:\dir.v1\plan"),
            ("C:", r"\dir.v1\", "plan")
        );
        assert_eq!(
            split_path_drive_dir_stem(r"C:\dir\archive.tar.gz"),
            ("C:", r"\dir\", "archive.tar")
        );
    }

    #[test]
    fn resolves_empty_values_with_empty_str_or_empty_string_and_keeps_missing_fields() {
        let mut metadata = metadata();
        metadata.author.clear();
        metadata.credits = None;
        let mut notes = Vec::new();

        // 带 emptyStr 时按 FUN_6f1a37a0 直接返回 emptyStr 值。
        let tag = r#"<dyn type="document" property="author" emptyStr = " "/>"#;
        assert_eq!(
            replace_document_tag(
                tag,
                Some(2),
                Some("author"),
                Some("author"),
                Some(" "),
                Some(&metadata),
                &mut notes
            )
            .as_deref(),
            Some(" ")
        );
        assert!(notes.is_empty(), "{notes:?}");

        // 不带 emptyStr 时单标签返回空串（整段为空的 "[empty]" 占位由上层处理）。
        let tag = r#"<dyn type="document" property="author"/>"#;
        assert_eq!(
            replace_document_tag(
                tag,
                Some(2),
                Some("author"),
                Some("author"),
                None,
                Some(&metadata),
                &mut notes
            )
            .as_deref(),
            Some("")
        );
        assert!(notes.is_empty(), "{notes:?}");

        // /Metadata 布局中不存在该字段时仍保留标签并说明。
        notes.clear();
        let tag = r#"<dyn type="document" property="credits"/>"#;
        assert!(
            replace_document_tag(
                tag,
                Some(2),
                Some("credits"),
                Some("credits"),
                None,
                Some(&metadata),
                &mut notes
            )
            .is_none()
        );
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("字段在 /Metadata 布局中不存在"));
    }

    #[test]
    fn preserves_unsupported_properties_and_missing_metadata() {
        let metadata = metadata();
        let mut notes = Vec::new();
        for property in [
            "datesaved",
            "timesaved",
            "servicelayercredits",
            "attribution",
            "unknown",
        ] {
            notes.clear();
            let tag = format!(r#"<dyn type="document" property="{property}"/>"#);
            assert!(
                replace_document_tag(
                    &tag,
                    Some(3),
                    Some(property),
                    Some(property),
                    None,
                    Some(&metadata),
                    &mut notes
                )
                .is_none(),
                "{property}"
            );
            assert_eq!(notes.len(), 1, "{property}");
            assert!(notes[0].reason.contains("未转换"), "{property}");
        }

        notes.clear();
        let tag = r#"<dyn type="document" property="title"/>"#;
        assert!(
            replace_document_tag(
                tag,
                Some(3),
                Some("title"),
                Some("title"),
                None,
                None,
                &mut notes
            )
            .is_none()
        );
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("/Metadata"));

        notes.clear();
        let tag = r#"<dyn type="document"/>"#;
        assert!(
            replace_document_tag(tag, Some(3), None, None, None, Some(&metadata), &mut notes)
                .is_none()
        );
        assert!(notes[0].reason.contains("缺少 property"));
    }
}
