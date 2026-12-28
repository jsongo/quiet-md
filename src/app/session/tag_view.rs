//! A tag's notes in the content pane. The sidebar holds only the tag tree; picking a tag opens
//! this page, which reuses the folder page's grid/list cards. Child tags are virtual folder-like
//! cards (`tag:<path>` ids) that navigate deeper instead of opening a document.
use crate::store::Entry;
use crate::theme::Theme;
use gpui::*;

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
pub(crate) fn child_tags(entries: &[Entry], tag: Option<&str>) -> Vec<String> {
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

pub(crate) fn counter_tag(n: usize) -> Div {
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
