//! The window's side of a folder's page: its view and sort order (kept in `folder_page::FolderPage`,
//! remembered in settings.json), the level a page lists, a card picked in 批量管理.
use crate::app::Workspace;
use crate::app::session::tag_view::counter_tag;
use crate::folder_page::{fetch_card_grids, Order, PageSort, SortSpec, held_generation, hold};
use crate::store::{Entry, Meta};
use crate::l10n::tr;
use crate::ui::{TipExt, TitleBarExt};
use gpui::prelude::FluentBuilder;
use gpui::*;
use std::rc::Rc;

impl Workspace {
    /// In 批量管理 a click checks or unchecks; otherwise it opens.
    pub(crate) fn card_click(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.batch.read(cx).on() {
            if !self.in_batch_scope(id, cx) { return }
            self.batch.update(cx, |b, _| b.tree_focus = false);
            self.toggle_check(id, cx);
            cx.notify();
            return;
        }
        if self.view == crate::shell::View::Tag
            && let Some(path) = crate::folder_page::tag_cards::is_tag_card(id)
        {
            return self.open_tag_card(path, cx);
        }
        self.open(id, window, cx);
    }

    /// One level of the tree as a folder's page shows it.
    /// Cards show no body, links or reminders: the entries come without them (`tree::face`).
    pub(crate) fn level_entries(&self, parent: Option<&str>, cx: &App) -> Rc<Vec<Entry>> { self.folder_page.read(cx).level_entries(&self.entries, parent) }

    /// The order the rows under `parent` show in: the nearest folder set on its own
    /// (文件夹级排序) wins, else the global one — the sidebar's tree and the folder
    /// page both sort through this, so the two lists agree.
    pub(crate) fn level_order(&self, parent: Option<&str>, cx: &App) -> Order {
        self.folder_page.read(cx).effective_order(parent, &self.entries)
    }

    /// Numbers the pages not yet placed by hand. `record`: as an undo step of its own (picking
    /// 手动排序); opening a folder (`open_folder`) writes it into whatever is being recorded, so
    /// ⌘Z never first undoes a renumbering nobody sees.
    pub(crate) fn prepare_manual_order(&mut self, record: bool, cx: &mut Context<Self>) -> bool {
        if self.tree_writes_pending() { return false; }
        let previous = self.store.track_file_changes();
        match self.store.initialize_manual_order() {
            Err(e) => { self.show_toast_kind(crate::ui::ToastKind::Error, &e.to_string(), cx); return false; }
            // Already in order: nothing written, the rows stand.
            Ok(false) => return true,
            Ok(true) => self.entries.set(self.store.list()),
        }
        if record { self.remember_files(previous, crate::l10n::tr("初始化手动排序", "Initialize manual order")); }
        true
    }

    pub(crate) fn manual_page_sort(&self, cx: &App) -> bool { self.folder_page.read(cx).manual() }

    /// What the lists' cached orders depend on: the entries and the visits held (`HELD`).
    pub(crate) fn list_key(&self) -> (u64, u64) { (self.entries.generation(), held_generation()) }

    /// Before `store.touch(id)`: under 最近访问时间 the item keeps sorting by its visit until now.
    /// The order that matters is the one of the level the row is shown in — a folder the
    /// entry sits in may sort by visits on its own while the global setting does not.
    pub(crate) fn hold_visit(&self, id: &str, cx: &App) {
        let Some(e) = self.entries.iter().find(|e| e.id == id) else { return };
        if self.level_order(e.meta.parent.as_deref(), cx).field != PageSort::Visited { return }
        hold(e)
    }

    /// A column header on the open folder's page edits the order the page shows, where it is
    /// set: the folder's own sort, or the ancestor's it follows; otherwise (手动排序 too) the
    /// global order, as the header always did. A header never gives a folder a sort of its own.
    pub(crate) fn sort_open_folder(&mut self, field: PageSort, cx: &mut Context<Self>) {
        let owner = self.folder_page.read(cx).sort_owner(self.folder_current.as_deref(), &self.entries).map(str::to_string);
        let Some((owner, own)) = owner.and_then(|o| Some((o.clone(), self.folder_page.read(cx).own_sort(&o)?))) else { return self.sort_by(field, cx) };
        let dir = if own.field == field { own.dir.flip() } else { field.default_dir() };
        self.set_folder_sort(&owner, Some(SortSpec { field, dir }), cx);
    }

    /// Pick or clear (`None`: 跟随全局) a folder's own sort (文件夹级排序).
    pub(crate) fn set_folder_sort(&mut self, folder: &str, spec: Option<SortSpec>, cx: &mut Context<Self>) {
        self.folder_page.update(cx, |p, _| p.pick_folder_sort(folder, spec));
        self.save_page_view(cx);
        // a radio row: the menu stays (Base UI's `closeOnClick` off), the order shows behind it
        cx.notify();
    }

    /// A phone: `folder`'s own sort, in a sheet.
    pub(crate) fn open_folder_sort(&mut self, folder: &str, cx: &mut Context<Self>) {
        self.row_menu = None;
        self.folder_page.update(cx, |p, _| { p.view_menu = false; p.sort_sheet = Some(folder.to_string()); });
        cx.notify();
    }

    /// Whether the rows under `parent` keep the order they were dragged into; if not, a toast says
    /// why and what lets them: 手动排序 in 显示, or — under a folder sorted on its own — 跟随全局 there.
    pub(crate) fn placed_by_hand(&mut self, parent: Option<&str>, cx: &mut Context<Self>) -> bool {
        if self.level_order(parent, cx).field == PageSort::Manual { return true }
        let own = self.folder_page.read(cx).sort_owner(parent, &self.entries).is_some();
        let how = if own { crate::l10n::tr("所在文件夹设了自己的排序，在它的「排序」里选「跟随全局」后可以拖动", "Its folder sorts on its own. Choose Follow global in that folder's Sort menu to drag them") }
            else { crate::l10n::tr("在文件夹页的「显示」里选「手动排序」后可以拖动", "Choose Manual order in a folder's View menu to drag them") };
        self.show_toast_with(crate::design::Toast::new(crate::ui::ToastKind::Info, crate::l10n::tr("当前按自动顺序排列", "Pages are sorted automatically")).description(how), cx);
        false
    }

    /// Pick a sort field. Picking the current one flips 升序 / 降序; picking
    /// 手动排序 freezes the order shown right now, so later edits cannot
    /// reshuffle it.
    pub(crate) fn sort_by(&mut self, field: PageSort, cx: &mut Context<Self>) {
        if field == PageSort::Manual && !self.folder_page.read(cx).manual() && !self.prepare_manual_order(true, cx) { return; }
        self.folder_page.update(cx, |p, _| p.pick_sort(field));
        self.save_page_view(cx);
        cx.notify();
    }

    /// The grid's scroll position (a carried card scrolls it).
    pub(crate) fn page_grid_scroll(&self, cx: &App) -> ScrollHandle { self.folder_page.read(cx).folder_grid_scroll.0.borrow().base_handle.clone() }

    /// A newly opened folder page starts at its top.
    pub(crate) fn reset_folder_scroll(&self, cx: &App) { self.folder_page.read(cx).reset_scroll() }

    /// The folder pages' view and sort order are remembered (`settings.json`).
    pub(crate) fn load_page_view(&mut self, cx: &mut App) {
        let s = self.store.settings();
        self.folder_page.update(cx, |p, _| p.load_view(s));
        let fp = self.folder_page.read(cx);
        self.store.set_new_order(fp.manual(), fp.new_first, fp.overrides().clone());
    }

    pub(crate) fn save_page_view(&mut self, cx: &App) {
        let mut s = self.store.settings();
        let fp = self.folder_page.read(cx);
        fp.save_view(&mut s);
        self.store.set_new_order(fp.manual(), fp.new_first, fp.overrides().clone());
        if let Err(e) = self.store.save_settings(&s) { eprintln!("无法保存文件夹视图：{e}"); }
    }

    /// How folder page `folder` shows what it lists (`FolderPage::page_view`); `None` while that
    /// depends on a listing still being read.
    pub(crate) fn page_view(&self, folder: &str, entries: &[Entry], cx: &mut Context<Self>) -> Option<crate::masonry::PageView> {
        let store = &self.store;
        self.folder_page.update(cx, |p, cx| p.page_view(folder, entries, store, cx))
    }

    /// A phone's page as a list (`FolderPage::phone_list`), for the open folder.
    pub(crate) fn phone_list(&self, cx: &App) -> bool { self.folder_page.read(cx).phone_list(self.folder_current.as_deref()) }

    /// The view picked in 显示 for folder page `folder`.
    pub(crate) fn set_page_view(&mut self, folder: &str, v: crate::masonry::PageView, cx: &mut App) {
        if self.folder_page.update(cx, |p, _| p.set_page_view(folder, v)) { self.save_page_view(cx); }
    }

    /// Page `e`'s first page in miniature, as its card shows it (`FolderPage::thumb`).
    pub(crate) fn thumb(&self, e: &Entry, cx: &App) -> crate::folder_page::Thumb { self.folder_page.read(cx).thumb(e, &self.store, &self.entries) }

    /// A document's first page in miniature (`FolderPage::thumb_page`). `pad`: its margin.
    pub(crate) fn thumb_page(&self, e: &Entry, pad: f32, cx: &App) -> gpui::Div {
        let thumb = self.thumb(e, cx);
        crate::folder_page::thumb_page_with(e, &thumb, pad, 0., crate::folder_page::GRID_ROOM)
    }

    /// Only one file in flight per window. Keep it in the queue until it lands, so a
    /// hover frame cannot request it a second time while the background thread reads it.
    pub(crate) fn pump_thumbs(&mut self, cx: &mut Context<Self>) {
        if self.folder_page.read(cx).thumb_task.is_some() || self.folder_page.read(cx).thumb_queue.borrow().is_empty() { return }
        let task = cx.spawn(async move |this: WeakEntity<Workspace>, cx: &mut AsyncApp| {
            loop {
                let Ok(Some((e, generation, load))) = this.update(cx, |w, cx| {
                    let mut q = w.folder_page.read(cx).thumb_queue.borrow_mut();
                    q.retain(|(_, g)| *g == w.entries.generation());
                    let (e, generation) = q.last()?.clone();
                    let load = w.store.preview_load(e.note.as_deref().unwrap_or(&e.id));
                    Some((e, generation, load))
                }) else { break };
                let read = match load {
                    Some(job) => Some(cx.background_executor().spawn(async move { job.run() }).await),
                    None => None,
                };
                let built = this.update(cx, |w, cx| {
                    let page = w.folder_page.read(cx);
                    page.thumb_queue.borrow_mut().retain(|(card, g)| card.id != e.id || *g != generation);
                    if generation != w.entries.generation() { cx.notify(); return }
                    let id = e.note.as_deref().unwrap_or(&e.id);
                    let doc = match read { Some(r) => r.and_then(|r| w.store.finish_preview(id, r)), None => w.store.load(id) };
                    if let Ok(doc) = doc {
                        page.thumb_with(&e, &w.store, &w.entries, Some(doc));
                        page.thumb_failed.borrow_mut().remove(&e.id);
                        fetch_card_grids(cx);
                    } else {
                        page.thumb_failed.borrow_mut().insert(e.id.clone(), web_time::Instant::now());
                    }
                    cx.notify();
                });
                if built.is_err() { break }
                cx.background_executor().timer(std::time::Duration::from_millis(1)).await;
            }
            let _ = this.update(cx, |w, cx| w.folder_page.update(cx, |p, _| p.thumb_task = None));
        });
        self.folder_page.update(cx, |p, _| p.thumb_task = Some(task));
    }

    /// Folder pages as cards: the desktop's choice, or on a phone the folder's view as near as
    /// a phone shows it (`phone_list`; 批量管理 there keeps the cards it had).
    pub(crate) fn shows_grid(&self, window: &Window, cx: &App) -> bool {
        if crate::theme::compact(f32::from(window.viewport_size().width)) { !self.phone_list(cx) || self.batch.read(cx).on() } else { self.folder_page.read(cx).grid }
    }

    pub(crate) fn open_tag_scope(&mut self, tag: &str, cx: &mut Context<Self>) {
        if self.selected_tag.as_deref() != Some(tag) { self.selected_tag = Some(tag.to_string()); }
        self.tag_path = Some(tag.to_string());
        self.view = crate::shell::View::Tag;
        self.batch.update(cx, |b, _| b.tree_focus = false);
        cx.notify();
    }

    pub(crate) fn open_tag_card(&mut self, path: &str, cx: &mut Context<Self>) {
        self.open_tag_scope(path, cx);
    }

    fn tag_entries(&self, tag: &str) -> Rc<Vec<Entry>> {
        let mut rows: Vec<Entry> = Vec::new();
        for child in crate::app::session::tag_view::child_tags(&self.entries, Some(tag)) {
            let name = child.rsplit('/').next().unwrap_or(&child).to_string();
            rows.push(Entry {
                id: crate::folder_page::tag_cards::tag_card_id(&child),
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
        for e in crate::folder_page::tag_cards::matched_entries(&self.entries, tag) {
            rows.push(e.clone());
        }
        Rc::new(rows)
    }

    fn tag_header(&self, tag: &str, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let parent = tag.rsplit_once('/').map(|(p, _)| p.to_string());
        let left = div().relative().min_w_0().flex().items_center().gap(px(6.))
            .when_some(parent, |d, parent| {
                d.child(
                    crate::design::Button::ghost("tag-back")
                        .no_drag()
                        .icon("arrow-left")
                        .h(px(crate::design::HEADER_ACTIONS_H))
                        .tip(crate::l10n::tr("返回上一级标签", "Back to parent tag"), None)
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
        let count = crate::folder_page::tag_cards::matched_entries(&self.entries, &tag).len();
        let header = self.tag_header(&tag, count, cx);
        if entries.is_empty() {
            return div().size_full().flex().flex_col().child(header)
                .child(crate::trash::empty_state("illus/empty-list.svg", tr("这个标签下没有笔记", "No notes under this tag")).into_any_element())
                .into_any_element();
        }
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
