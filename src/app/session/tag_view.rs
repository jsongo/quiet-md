//! A tag's notes in the content pane. The sidebar holds only the tag tree; picking a tag opens
//! this page, which reuses the folder page's grid/list cards. Child tags are virtual folder-like
//! cards (`tag:<path>` ids) that navigate deeper instead of opening a document.
use crate::app::Workspace;
use crate::l10n::tr;
use crate::store::{Entry, Meta};
use crate::theme::Theme;
use crate::ui::{TipExt, TitleBarExt};
use gpui::{prelude::FluentBuilder, *};
use std::rc::Rc;

/// The id prefix of a virtual child-tag card. Real entries never use it.
pub(crate) fn tag_card_id(path: &str) -> String { format!("tag:{path}") }

pub(crate) fn is_tag_card(id: &str) -> Option<&str> { id.strip_prefix("tag:") }

/// How many notes the virtual child-tag card holds (the tree's count, once each).
pub(crate) fn tag_card_count(entries: &crate::entries::Entries, id: &str) -> usize {
    is_tag_card(id).map_or(0, |path| matched_entries(entries, path).len())
}

/// Every page carrying `tag` itself or a deeper `tag/…`, each once (the count the tree shows).
fn matched_entries<'a>(entries: &'a [Entry], tag: &str) -> Vec<&'a Entry> {
    let prefix = format!("{tag}/");
    entries
        .iter()
        .filter(|e| e.meta.folder.is_none())
        .filter(|e| e.tags.iter().any(|t| t == tag || t.starts_with(&prefix)))
        .collect()
}

/// Find the tree node for a path, following the same hierarchy the sidebar renders.
fn tree_node<'a>(nodes: &'a [fdl_core::tags::TagNode], path: &str) -> Option<&'a fdl_core::tags::TagNode> {
    let mut parts = path.split('/').filter(|p| !p.is_empty());
    let first = parts.next()?;
    let node = nodes.iter().find(|n| n.name == first)?;
    let rest: Vec<&str> = parts.collect();
    if rest.is_empty() { Some(node) } else { tree_node(&node.children, &rest.join("/")) }
}

/// Immediate child tag paths of `tag` (or the top level when empty), in tree order.
///
/// Reuses `build_tag_tree`, so a page carrying only a deep leaf (`work/rust/async`) still
/// creates the ancestor nodes shown in the sidebar; the content page gets the same children.
fn child_tags(entries: &[Entry], tag: Option<&str>) -> Vec<String> {
    let doc_tags: Vec<Vec<String>> = entries
        .iter()
        .filter(|e| e.meta.folder.is_none())
        .map(|e| e.tags.clone())
        .collect();
    let tree = fdl_core::tags::build_tag_tree(doc_tags.iter().map(Vec::as_slice));
    let children = match tag {
        None => tree.as_slice(),
        Some(path) => tree_node(&tree, path).map_or(&[][..], |n| n.children.as_slice()),
    };
    children.iter().map(|n| n.full_path.clone()).collect()
}

impl Workspace {
    /// Open a tag's content page (the same action as picking a tree row).
    pub(crate) fn open_tag_scope(&mut self, tag: &str, cx: &mut Context<Self>) {
        if self.selected_tag.as_deref() != Some(tag) { self.selected_tag = Some(tag.to_string()); }
        self.tag_path = Some(tag.to_string());
        self.view = crate::shell::View::Tag;
        self.batch.update(cx, |b, _| b.tree_focus = false);
        cx.notify();
    }

    /// Navigate into a child tag card.
    pub(crate) fn open_tag_card(&mut self, path: &str, cx: &mut Context<Self>) {
        self.open_tag_scope(path, cx);
    }

    /// The entries for the current tag page: child tags first (as virtual folder cards),
    /// then the notes carrying this tag or a deeper path.
    fn tag_entries(&self, tag: &str) -> Rc<Vec<Entry>> {
        let mut rows: Vec<Entry> = Vec::new();
        for child in child_tags(&self.entries, Some(tag)) {
            let name = child.rsplit('/').next().unwrap_or(&child).to_string();
            rows.push(Entry {
                id: tag_card_id(&child),
                meta: Meta { folder: Some(child.clone()), ..Default::default() },
                title: format!("#{name}"),
                icon: None,
                body: Default::default(),
                props: None,
                reminders: vec![],
                links: vec![],
                note: None,
                top: String::new(),
                tags: vec![],
                aliases: vec![],
            });
        }
        for e in matched_entries(&self.entries, tag) {
            rows.push(e.clone());
        }
        Rc::new(rows)
    }

    /// The header: a back control when drilled into a child tag, the tag name and count.
    fn tag_header(&self, tag: &str, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let parent = tag.rsplit_once('/').map(|(p, _)| p.to_string());
        let left = div().relative().min_w_0().flex().items_center().gap(px(6.))
            .when_some(parent, |d, parent| {
                d.child(
                    crate::design::Button::ghost("tag-back")
                        .no_drag()
                        .icon("arrow-left")
                        .h(px(crate::design::HEADER_ACTIONS_H))
                        .tip(tr("返回上一级标签", "Back to parent tag"), None)
                        .on_click(cx.listener(move |w, _, _, cx| w.open_tag_scope(&parent, cx))),
                )
            })
            .child(
                div().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis()
                    .text_size(px(17.)).line_height(px(24.)).font_weight(FontWeight::SEMIBOLD).child(format!("#{}", tag)),
            )
            .child(counter_tag(count));
        let head = crate::app::regions::page_header_with(self, left, 18., cx);
        if let Some(expand) = self.sidebar_expand(cx) {
            return head.child(div().flex_none().child(expand)).into_any_element();
        }
        head.into_any_element()
    }

    pub(crate) fn render_tag(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(tag) = self.tag_path.clone() else {
            return crate::trash::empty_state("illus/empty-list.svg", tr("选择一个标签", "Pick a tag")).into_any_element();
        };
        let entries = self.tag_entries(&tag);
        let count = matched_entries(&self.entries, &tag).len();
        let header = self.tag_header(&tag, count, cx);
        if entries.is_empty() {
            return div().size_full().flex().flex_col().child(header)
                .child(crate::trash::empty_state("illus/empty-list.svg", tr("这个标签下没有笔记", "No notes under this tag")).into_any_element())
                .into_any_element();
        }
        // Reuse the folder page's grid/list presentation and card interaction. The tag scope has
        // no folder on disk, so it follows the global 宫格/列表 preference rather than a per-folder
        // 瀑布流/表格 choice.
        let children = entries.clone();
        let grid = self.shows_grid(window, cx) && !children.is_empty();
        let body = if grid {
            self.render_page_grid(&children, window, cx)
        } else {
            self.render_page_list(&children, cx)
        };
        let ids = entries.iter().map(|e| e.id.clone()).collect();
        let body = self.page_keys(body, ids, window, cx);
        div().size_full().flex().flex_col().child(header).child(div().h(px(8.)).flex_none()).child(body).into_any_element()
    }
}

fn counter_tag(n: usize) -> Div {
    div().flex_none().text_size(px(12.)).text_color(Theme::text_caption())
        .child(crate::localized_format!("{} 篇", "{} notes", n))
}

#[cfg(test)]
mod tests {
    use super::child_tags;
    use crate::store::{Entry, Meta};

    fn page(id: &str, tags: &[&str]) -> Entry {
        Entry {
            id: id.to_string(),
            meta: Meta {
                folder: None,
                ..Default::default()
            },
            title: id.to_string(),
            icon: None,
            body: std::sync::Arc::from(""),
            props: None,
            reminders: vec![],
            links: vec![],
            note: None,
            top: String::new(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            aliases: vec![],
        }
    }

    #[test]
    fn deep_only_tag_paths_still_have_every_ancestor_as_a_child() {
        // The page carries only the leaf path; the tree synthesises `work` and `work/rust`,
        // and the content pane must offer the intermediate cards too.
        let entries = [page("a", &["work/rust/async"])];

        assert_eq!(child_tags(&entries, None), vec!["work".to_string()]);
        assert_eq!(
            child_tags(&entries, Some("work")),
            vec!["work/rust".to_string()]
        );
        assert_eq!(
            child_tags(&entries, Some("work/rust")),
            vec!["work/rust/async".to_string()]
        );
        assert_eq!(
            child_tags(&entries, Some("work/rust/async")),
            Vec::<String>::new()
        );
    }

    #[test]
    fn sibling_deep_paths_share_one_child_and_are_deduped() {
        let entries = [
            page("a", &["work/rust/async"]),
            page("b", &["work/rust/tokio"]),
            // The same hierarchy on another page, with hash and slash normalization.
            page("c", &["#work/rust/async", "work/rust/"]),
        ];

        assert_eq!(child_tags(&entries, None), vec!["work".to_string()]);
        assert_eq!(
            child_tags(&entries, Some("work")),
            vec!["work/rust".to_string()]
        );
        assert_eq!(
            child_tags(&entries, Some("work/rust")),
            vec!["work/rust/async".to_string(), "work/rust/tokio".to_string()]
        );
    }

    #[test]
    fn unrelated_prefixes_and_folder_rows_are_ignored() {
        let mut folder = page("folder", &["work/rust/async"]);
        folder.meta.folder = Some("work".to_string());
        let entries = [
            folder,
            page("life", &["life"]),
            page("work", &["work/rust"]),
            page("other", &["workspace/x"]),
        ];

        // `workspace/x` is its own top-level tag, not a child of `work` (no prefix match).
        assert_eq!(
            child_tags(&entries, None),
            vec![
                "life".to_string(),
                "work".to_string(),
                "workspace".to_string()
            ]
        );
        assert_eq!(
            child_tags(&entries, Some("work")),
            vec!["work/rust".to_string()]
        );
        assert_eq!(
            child_tags(&entries, Some("workspace")),
            vec!["workspace/x".to_string()]
        );
    }
}
