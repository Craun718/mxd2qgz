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
//! 只求值 `/Metadata` 已解析字段能静态确定的属性：`title`、`author`、
//! `category`、`tags`（对应 `keywords`）、`hyperlink`（对应 `hyperlink_base`）、
//! `credits`、`path`。`summary`/`description`/`name`/`folder` 的 getter 槽名
//! 未由类型库逐项确认（`summary`↔`Subject`、`description`↔`Comments` 只是按
//! `IDocumentInfo` 属性顺序的推断），保留标签；保存、打印、导出时刻与当前
//! 时间没有静态来源，`servicelayercredits`/`attribution` 在 MXD 中没有已解析
//! 字段，同样保留。
//!
//! `emptyStr` 只在“结果非空时原生直接返回”这一已证边界内处理：`FUN_6f1a3570`
//! 在结果非空或标签带 `emptyStr` 时直接返回，结果为空且无 `emptyStr` 才走默认
//! 占位分支；带 `emptyStr` 时的实际替换发生在被 Ghidra 删除的分派目标块内，
//! 尚未逐指令确认。因此空值一律保留标签并说明，不猜测替换文本。

use super::layout_projection::LayoutNote;
use crate::storage::document_metadata::DocumentMetadata10_1;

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
    let value = if raw_property.contains("hyperlink") {
        Some(metadata.hyperlink_base.as_str())
    } else {
        match property {
            "title" => Some(metadata.title.as_str()),
            "author" => Some(metadata.author.as_str()),
            "category" => Some(metadata.category.as_str()),
            "tags" => Some(metadata.keywords.as_str()),
            "credits" => metadata.credits.as_deref(),
            "path" => metadata.path.as_deref(),
            "summary" | "description" | "name" | "folder" => {
                notes.push(LayoutNote {
                    key,
                    reason: format!(
                        "未转换动态文本标记 {tag}（property={raw_property:?} 对应的 \
                         IDocumentInfo2 getter 槽名未由类型库确认，未求值）"
                    ),
                });
                return None;
            }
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
    let Some(non_empty) = value.filter(|value| !value.is_empty()) else {
        let boundary = if value.is_none() {
            format!("property={raw_property:?} 的字段在 /Metadata 布局中不存在")
        } else if empty_str.is_some() {
            format!("property={raw_property:?} 属性值为空且带 emptyStr，原生对空值的替换行为未确认")
        } else {
            format!("property={raw_property:?} 属性值为空，原生对空值的默认占位未确认")
        };
        notes.push(LayoutNote {
            key,
            reason: format!("未转换动态文本标记 {tag}（{boundary}，保留标签）"),
        });
        return None;
    };
    Some(non_empty.to_owned())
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
            ("author", "张三"),
            ("category", "规划"),
            ("tags", "土地,规划"),
            ("hyperlink", r"C:\links"),
            // 标签模板写作 hyperlink base，去空格后按原生子串规则命中。
            ("hyperlinkbase", r"C:\links"),
            ("credits", "制作单位"),
            ("path", r"C:\maps\规划.mxd"),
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
    fn preserves_empty_values_and_notes_the_unconfirmed_boundary() {
        let mut metadata = metadata();
        metadata.author.clear();
        metadata.credits = None;
        let mut notes = Vec::new();

        let tag = r#"<dyn type="document" property="author" emptyStr = " "/>"#;
        assert!(
            replace_document_tag(
                tag,
                Some(2),
                Some("author"),
                Some("author"),
                Some(" "),
                Some(&metadata),
                &mut notes
            )
            .is_none()
        );
        assert_eq!(notes.len(), 1);
        assert!(notes[0].reason.contains("emptyStr"), "{}", notes[0].reason);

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
            "summary",
            "description",
            "name",
            "folder",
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
