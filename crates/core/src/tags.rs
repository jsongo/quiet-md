//! Multi-level Obsidian tag tree: pages' tags (`Document::tags`, properties and
//! `#tag` in its text, as `props::body_tags` reads them) as a tree of `a/b` paths.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagNode {
    pub name: String,
    pub full_path: String,
    pub direct_count: usize,
    pub total_count: usize,
    pub children: Vec<TagNode>,
}

#[derive(Default)]
struct BuilderNode {
    direct: BTreeSet<usize>,
    pages: BTreeSet<usize>,
    children: BTreeMap<String, BuilderNode>,
}

impl BuilderNode {
    fn insert(&mut self, page: usize, parts: &[&str]) {
        if let Some((first, rest)) = parts.split_first() {
            let child = self.children.entry((*first).to_string()).or_default();
            child.pages.insert(page);
            if rest.is_empty() {
                child.direct.insert(page);
            } else {
                child.insert(page, rest);
            }
        }
    }

    fn into_nodes(self, prefix: &str) -> Vec<TagNode> {
        self.children
            .into_iter()
            .map(|(name, node)| {
                let full_path = if prefix.is_empty() { name.clone() } else { format!("{prefix}/{name}") };
                let direct_count = node.direct.len();
                let total_count = node.pages.len();
                let children = node.into_nodes(&full_path);
                TagNode { name, full_path, direct_count, total_count, children }
            })
            .collect()
    }
}

/// Every page's tags as a tree: `work/a` and `work/b` are `work`'s children with a
/// count each; a page with both `work` and `work/a` counts under both, once each.
pub fn build_tag_tree<'a, I>(doc_tags: I) -> Vec<TagNode>
where
    I: IntoIterator<Item = &'a [String]>,
{
    let mut root = BuilderNode::default();
    for (page, tags) in doc_tags.into_iter().enumerate() {
        let mut unique = BTreeSet::new();
        for t in tags {
            let clean = t.trim().trim_start_matches('#').trim_matches('/');
            if !clean.is_empty() {
                unique.insert(clean);
            }
        }
        for t in unique {
            let parts: Vec<&str> = t.split('/').filter(|p| !p.is_empty()).collect();
            if !parts.is_empty() {
                root.insert(page, &parts);
            }
        }
    }
    root.into_nodes("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_hierarchy_with_counts() {
        let a = vec!["work/a".to_string(), "work/b".to_string()];
        let b = vec!["work".to_string(), "life/health".to_string()];
        let tree = build_tag_tree([a.as_slice(), b.as_slice()]);
        assert_eq!(tree.len(), 2);
        assert_eq!(tree[0].name, "life");
        assert_eq!(tree[0].total_count, 1);
        assert_eq!(tree[1].name, "work");
        assert_eq!(tree[1].direct_count, 1);
        assert_eq!(tree[1].total_count, 2);
        assert_eq!(tree[1].children.len(), 2);
        assert_eq!(tree[1].children[0].full_path, "work/a");
    }

    #[test]
    fn a_parent_counts_each_page_once() {
        let a = vec!["work".to_string(), "work/a".to_string()];
        let b = vec!["work/a".to_string(), "work/b".to_string()];
        let tree = build_tag_tree([a.as_slice(), b.as_slice()]);
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].direct_count, 1);
        assert_eq!(tree[0].total_count, 2);
        assert_eq!(tree[0].children[0].total_count, 2);
        assert_eq!(tree[0].children[1].total_count, 1);
    }

    #[test]
    fn a_leading_hash_and_trailing_slash_are_ignored() {
        let a = vec!["#read".to_string(), "life/".to_string()];
        let tree = build_tag_tree([a.as_slice()]);
        assert_eq!(tree.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(), vec!["life", "read"]);
    }
}
