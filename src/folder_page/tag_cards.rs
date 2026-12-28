//! Virtual child-tag cards used by the folder page. The ids and counts are pure data helpers so
//! this view layer can recognise tag cards without depending back on `app::session`.
use crate::entries::Entries;
use crate::store::Entry;

/// The id prefix of a virtual child-tag card. Real entries never use it.
pub(crate) fn tag_card_id(path: &str) -> String { format!("tag:{path}") }

pub(crate) fn is_tag_card(id: &str) -> Option<&str> { id.strip_prefix("tag:") }

/// How many notes the virtual child-tag card holds (the tree's count, once each).
pub(crate) fn tag_card_count(entries: &Entries, id: &str) -> usize {
    is_tag_card(id).map_or(0, |path| matched_entries(entries, path).len())
}

/// Every page carrying `tag` itself or a deeper `tag/…`, each once (the count the tree shows).
pub(crate) fn matched_entries<'a>(entries: &'a [Entry], tag: &str) -> Vec<&'a Entry> {
    let prefix = format!("{tag}/");
    entries
        .iter()
        .filter(|e| e.meta.folder.is_none())
        .filter(|e| e.tags.iter().any(|t| t == tag || t.starts_with(&prefix)))
        .collect()
}
