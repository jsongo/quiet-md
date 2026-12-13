//! Optional sidebar browser. The file tree, its selection and its scroll handle stay untouched.
use crate::app::{View, Workspace};
use crate::browse_index::{BrowseIndex, BrowseRow};
use crate::design::{Button, ButtonSize, Checkbox, Field, FieldSize, Pointer, Segment, Segmented, color, icon, scroll};
use crate::input::{TextField, TextFieldEvent};
use crate::settings::{display_title, tr};
use crate::sidebar::{ROW_GAP, ROW_H, ROW_ICON, ROW_R, SB_X};
use crate::theme::Theme;
use crate::ui::{TipExt, ui_text};
use gpui::{prelude::FluentBuilder, *};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub(crate) struct Browse {
    folders: bool,
    properties_only: bool,
    tags: Pane,
    dirs: Pane,
    search: Option<(Entity<TextField>, Subscription)>,
    generation: Option<u64>,
    index: BrowseIndex,
    positions: HashMap<String, usize>,
}

#[derive(Default)]
struct Pane {
    expanded: HashSet<String>,
    rows: Option<Vec<BrowseRow>>,
    selected: Option<String>,
    summary: bool,
    tree: UniformListScrollHandle,
    results: UniformListScrollHandle,
    notes: UniformListScrollHandle,
}

impl Browse {
    fn pane(&mut self, tags: bool) -> &mut Pane { if tags { &mut self.tags } else { &mut self.dirs } }

    fn refresh(&mut self, entries: &crate::entries::Entries) {
        if self.generation == Some(entries.generation()) { return }
        self.generation = Some(entries.generation());
        self.index = BrowseIndex::new(entries, self.properties_only);
        self.positions.clear();
        for (i, e) in entries.iter().enumerate().filter(|(_, e)| !e.meta.local()) {
            self.positions.entry(e.id.clone()).or_insert(i);
        }
        self.tags.rows = None;
        self.dirs.rows = None;
    }
}

impl Workspace {
    pub(crate) fn render_browse(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let b = &mut self.browse;
        b.refresh(&self.entries);
        let tags = !b.folders;
        let mut modes = Segmented::new().named("browse-modes");
        for (is_tag, label) in [(true, tr("标签", "Tags")), (false, tr("文件夹", "Folders"))] {
            modes = modes.child(Segment::new(("browse-mode", usize::from(is_tag)), label).selected(tags == is_tag)
                .on_click(cx.listener(move |w, _, _, cx| { w.browse.folders = !is_tag; cx.notify(); })));
        }
        let mut panel = div().flex_1().min_h_0().flex().flex_col().overflow_hidden().gap(px(6.)).text_size(px(13.)).text_color(Theme::sidebar_text())
            .child(div().flex_none().mx(px(SB_X)).flex().flex_col().child(modes));
        let pane = if tags { &mut b.tags } else { &mut b.dirs };
        if let Some((id, path)) = pane.selected.as_ref().and_then(|id| b.index.path(tags, id).map(|path| (id, path))) {
            let count = b.index.notes(tags, id).len();
            let summary = pane.summary;
            let mut style = Segmented::new().named("browse-styles");
            for (show, label) in [(false, tr("紧凑", "Compact")), (true, tr("摘要", "Summary"))] {
                style = style.child(Segment::new(("browse-style", usize::from(show)), label).selected(show == summary)
                    .on_click(cx.listener(move |w, _, _, cx| {
                        let pane = w.browse.pane(tags);
                        if pane.summary == show { return }
                        let y = -f32::from(pane.notes.0.borrow().base_handle.offset().y);
                        let first = (y / (note_height(pane.summary) + ROW_GAP)) as usize;
                        pane.notes.scroll_to_item_strict(first, ScrollStrategy::Top);
                        pane.summary = show;
                        cx.notify();
                    })));
            }
            let header = div().flex_none().mx(px(SB_X)).flex().flex_col().gap(px(4.))
                .child(div().flex().items_center().gap(px(4.))
                    .child(Button::ghost("browse-back").icon("arrow-left").tip(tr("返回", "Back"), None)
                        .on_click(cx.listener(move |w, _, _, cx| { w.browse.pane(tags).selected = None; cx.notify(); })))
                    .child(div().id("browse-path").flex_1().min_w_0().truncate().font_weight(FontWeight::MEDIUM).tip(path, None).child(ui_text(path.to_owned())))
                    .child(counter(count))).child(style);
            return panel.child(header).child(list("browse-notes", count, &pane.notes, cx.processor(move |w, range: std::ops::Range<usize>, _, cx| {
                let b = &w.browse;
                let pane = if tags { &b.tags } else { &b.dirs };
                let Some(id) = &pane.selected else { return Vec::new() };
                let ids = b.index.notes(tags, id);
                range.filter_map(|i| {
                    let e = w.entries.get(*b.positions.get(ids.get(i)?)?)?;
                    let active = w.view == View::Doc && w.current.as_ref() == Some(&e.id);
                    Some(note(e, active, summary, cx))
                }).collect()
            }))).into_any_element();
        }
        pane.selected = None;
        let mut searching = false;
        let mut query = String::new();
        if tags {
            let (field, _) = b.search.get_or_insert_with(|| {
                let field = cx.new(|cx| TextField::new("搜索", cx));
                let sub = cx.subscribe_in(&field, window, |w, field, event: &TextFieldEvent, window, cx| {
                    match event {
                        TextFieldEvent::Changed => (),
                        TextFieldEvent::Cancel if field.read(cx).text.is_empty() => { window.focus(&w.focus, cx); return }
                        TextFieldEvent::Cancel => field.update(cx, |f, cx| f.set_text("", cx)),
                        _ => return,
                    }
                    w.browse.tags.rows = None;
                    w.browse.tags.results = UniformListScrollHandle::new();
                    cx.notify();
                });
                (field, sub)
            });
            query = field.read(cx).query().trim().trim_start_matches('#').to_owned();
            searching = !query.is_empty();
            let search = Field::new("browse-filter").sized(FieldSize::Sm)
                .child(icon("search", 16., color::muted_foreground()))
                .child(div().flex_1().min_w_0().flex().child(field.clone()))
                .when(!field.read(cx).text.is_empty(), |d| d.child(Button::ghost("browse-clear").sized(ButtonSize::Xs).icon("x").tip(tr("清除", "Clear"), None)
                    .on_click(cx.listener(|w, _, window, cx| {
                        if let Some((field, _)) = &w.browse.search {
                            field.update(cx, |f, cx| f.set_text("", cx));
                            window.focus(&field.focus_handle(cx), cx);
                        }
                        w.browse.tags.rows = None;
                        cx.notify();
                    }))));
            let filter = div().id("browse-properties").flex().items_center().gap(px(6.)).h(px(ROW_H)).cursor_control()
                .child(Checkbox::new(b.properties_only)).child(div().flex_1().min_w_0().truncate().child(ui_text(tr("只看属性标签", "Property tags only"))))
                .on_click(cx.listener(|w, _, _, cx| {
                    w.browse.properties_only = !w.browse.properties_only;
                    w.browse.generation = None;
                    cx.notify();
                }));
            panel = panel.child(div().flex_none().mx(px(SB_X)).flex().flex_col().child(search).child(filter));
        }
        let count = pane.rows.get_or_insert_with(|| b.index.rows(tags, &query, &pane.expanded)).len();
        let scroll = if searching { &pane.results } else { &pane.tree };
        panel.child(list("browse-tree", count, scroll, cx.processor(move |w, range: std::ops::Range<usize>, _, cx| {
            let pane = w.browse.pane(tags);
            let Some(rows) = &pane.rows else { return Vec::new() };
            range.filter_map(|i| rows.get(i)).map(|row| node(row, tags, searching, pane.expanded.contains(&row.id), cx)).collect()
        }))).into_any_element()
    }
}

fn list(key: &'static str, count: usize, handle: &UniformListScrollHandle,
    rows: impl Fn(std::ops::Range<usize>, &mut Window, &mut App) -> Vec<Div> + 'static) -> Div {
    let area = div().relative().flex_1().min_h_0().flex().flex_col();
    if count == 0 { return area.items_center().pt(px(16.)).text_color(color::muted_foreground()).child(tr("无结果", "No results")) }
    area.child(uniform_list(key, count, rows).flex_1().min_h_0().track_scroll(handle))
        .child(scroll::bar(key, &handle.0.borrow().base_handle, 0.))
}

fn counter(n: usize) -> Div { div().flex_none().text_size(px(12.)).text_color(color::muted_foreground()).child(n.to_string()) }

fn slot(row: Stateful<Div>, h: f32) -> Div {
    div().w_full().h(px(h + ROW_GAP)).px(px(SB_X)).child(row.h(px(h)).w_full().flex().items_center().rounded(px(ROW_R)).pr(px(8.)))
}

fn node(row: &BrowseRow, tags: bool, searching: bool, expanded: bool, cx: &mut Context<Workspace>) -> Div {
    let id = row.id.clone();
    let mut line = div().id(SharedString::from(format!("browse-node-{id}"))).pl(px(row.depth.min(5) as f32 * 12.))
        .hover(|s| s.bg(Theme::sidebar_hover()));
    if row.has_children && !searching {
        let key = id.clone();
        line = line.child(Button::ghost("browse-expand").sized(ButtonSize::Xs).icon(if expanded { "chevron-down" } else { "chevron-right" })
            .on_click(cx.listener(move |w, _, _, cx| {
                let pane = w.browse.pane(tags);
                if !pane.expanded.remove(&key) { pane.expanded.insert(key.clone()); }
                pane.rows = None;
                cx.notify();
            })));
    } else if !searching { line = line.child(div().flex_none().w(px(24.))); }
    let name = if searching { &row.path } else { &row.title };
    let open = div().id("browse-select").flex_1().min_w_0().h_full().flex().items_center().gap(px(6.)).cursor_control().tip(&row.path, None)
        .when(tags, |d| d.child(div().flex_none().text_color(color::muted_foreground()).child("#")))
        .when(!tags, |d| d.child(icon("folder", ROW_ICON, color::muted_foreground()).flex_none()))
        .child(div().flex_1().min_w_0().truncate().child(ui_text(name.clone()))).child(counter(row.count))
        .on_click(cx.listener(move |w, _, window, cx| {
            let pane = w.browse.pane(tags);
            pane.selected = Some(id.clone());
            pane.notes = UniformListScrollHandle::new();
            window.focus(&w.focus, cx);
            cx.notify();
        }));
    slot(line.child(open), ROW_H)
}

fn note_height(summary: bool) -> f32 { ROW_H + if summary { 20. } else { 0. } }

fn note(e: &crate::store::Entry, active: bool, summary: bool, cx: &mut Context<Workspace>) -> Div {
    let id = e.id.clone();
    let middle = id.clone();
    let title = display_title(&e.title);
    let mut text = div().flex_1().min_w_0().flex().flex_col().child(div().truncate().child(ui_text(title.clone())));
    if summary {
        let prefix: String = e.body.chars().take(256).collect();
        let snippet = prefix.lines().map(str::trim).find(|s| !s.is_empty() && *s != title).unwrap_or_default();
        text = text.child(div().truncate().text_size(px(12.)).text_color(color::muted_foreground()).child(ui_text(snippet.to_owned())));
    }
    let row = div().id(SharedString::from(format!("browse-note-{id}"))).pl(px(8.)).gap(px(6.)).cursor_control().tip(&title, None)
        .when(active, |d| d.bg(Theme::sidebar_selected()).text_color(Theme::sidebar_text_on()))
        .when(!active, |d| d.hover(|s| s.bg(Theme::sidebar_hover())))
        .child(icon("doc", ROW_ICON, color::muted_foreground()).flex_none()).child(text)
        .on_mouse_up(MouseButton::Middle, cx.listener(move |w, _, window, cx| w.open_in_new_tab(&middle, false, window, cx)))
        .on_click(cx.listener(move |w, ev: &ClickEvent, window, cx| {
            if ev.modifiers().secondary(cx) { w.open_in_new_tab(&id, false, window, cx); } else { w.open(&id, window, cx); }
        }));
    slot(row, note_height(summary))
}
