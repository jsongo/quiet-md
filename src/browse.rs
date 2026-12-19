//! Optional sidebar browser: its state (the browse tree, search, note list and the index built from
//! the library). The view is drawn in `app::session::sidebar_view`; the file tree, its selection
//! and its scroll handle stay untouched.
use crate::browse_index::{BrowseIndex, BrowseRow};
use gpui::{Entity, Subscription, UniformListScrollHandle};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Browse {
    pub(crate) search_open: bool,
    pub(crate) properties_only: bool,
    pub(crate) tags: Pane,
    pub(crate) search: Option<(Entity<crate::input::TextField>, Subscription)>,
    pub(crate) generation: Option<u64>,
    pub(crate) index: BrowseIndex,
    pub(crate) positions: HashMap<String, usize>,
}

#[derive(Default)]
pub(crate) struct Pane {
    pub(crate) expanded: HashSet<String>,
    pub(crate) rows: Option<Vec<BrowseRow>>,
    pub(crate) selected: Option<String>,
    pub(crate) summary: bool,
    pub(crate) tree: UniformListScrollHandle,
    pub(crate) results: UniformListScrollHandle,
    pub(crate) notes: UniformListScrollHandle,
}

impl Browse {
    pub(crate) fn show_tree(&mut self) { self.tags.selected = None; }

    pub(crate) fn refresh(&mut self, entries: &crate::entries::Entries) {
        if self.generation == Some(entries.generation()) { return }
        self.generation = Some(entries.generation());
        self.index = BrowseIndex::new(entries, self.properties_only);
        self.positions.clear();
        for (i, e) in entries.iter().enumerate().filter(|(_, e)| !e.meta.local()) {
            self.positions.entry(e.id.clone()).or_insert(i);
        }
        self.tags.rows = None;
    }
}
