//! The D&D catalog screen: tag filters (left), picture grid (middle), details
//! and the basket (right), the campaign tools and the export windows.

use crate::anim;
use crate::catalog::{challenge_text, Catalog, Filter, Item, SortBy, ANY, USER_FACET};
use crate::engine::{self, Event, Job, Outcome, Running, Task};
use crate::figure_view::{self, Answer, FigureView};
use crate::map_view::MapView;
use crate::previews::{Kind, Previews};
use crate::view::ViewPreset;
use crate::theme::{self, chip, display_font, look, BAD};
use crate::ui::group_digits;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::time::Instant;
use three_d::egui;
use three_d::egui::{Color32, RichText};

const CARD_W: f32 = 148.0;
const CARD_H: f32 = 186.0;
const BASKET_ROW_H: f32 = 40.0;
const MAX_COPIES: u32 = 99;

/// (facet, heading, open at first)
const FACETS: [(&str, &str, bool); 17] = [
    ("environment", "Environment", true),
    ("kind", "Kind", true),
    ("theme", "Theme", true),
    ("creature_type", "Creature type", true),
    (USER_FACET, "Your tags", true),
    ("role", "Role / class", false),
    ("race", "Race", false),
    ("origin", "Folklore origin", false),
    ("set", "Building set", false),
    ("size", "Size", false),
    ("armor", "Armor", false),
    ("weapons", "Weapons", false),
    ("gear", "Gear", false),
    // from the SRD stat block (build_index.py)
    ("damage", "Damage dealt", false),
    ("resistance", "Resists", false),
    ("immunity", "Immune to", false),
    ("vulnerability", "Vulnerable to", false),
];
/// Longer lists are cut to their most common values; the search box finds the rest.
const MAX_CHIPS: usize = 60;

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Basket,
    Selection,
    Campaign,
}

struct ExportDialog {
    scope: Scope,
    folder: String,
    print_quality: bool,
    fdm: bool,
    engrave: Engrave,
    workers: usize,
}

/// Stats to engrave under the bases, besides the name.
#[derive(Clone, Copy)]
struct Engrave {
    hit_points: bool,
    armor_class: bool,
    challenge: bool,
}

impl Default for Engrave {
    fn default() -> Self {
        Engrave { hit_points: true, armor_class: false, challenge: false }
    }
}

#[derive(Clone, PartialEq)]
enum State {
    Waiting,
    Working(Instant),
    Done(Outcome),
}

struct Export {
    /// None after it ended.
    running: Option<Running>,
    tasks: Vec<Task>,
    states: Vec<State>,
    files: Vec<Vec<PathBuf>>,
    quantities: Vec<u32>,
    out: PathBuf,
    label: String,
    log: Vec<String>,
    begun: Instant,
    ended: Option<(Instant, Result<(), String>)>,
    visible: bool,
}

impl Export {
    fn done(&self) -> usize {
        self.states.iter().filter(|s| matches!(s, State::Done(_))).count()
    }
}

struct Setup {
    running: Option<Running>,
    log: Vec<String>,
    result: Option<Result<(), String>>,
}

/// What the screen asks the application to do.
pub enum Request {
    Info(String),
    Error(String),
    /// Show an export folder in the viewer, with catalog tags for its files.
    OpenExport { folder: PathBuf, tags: Vec<(PathBuf, Vec<String>)> },
    Reveal(PathBuf),
    /// Leave the catalog for the 3D view.
    ShowViewer,
    /// Open a built item; `switch`: also leave the catalog. `replaces`: only in place of this draft.
    ShowModel { path: PathBuf, name: String, switch: bool, draft: bool, replaces: Option<PathBuf> },
}

pub struct CatalogUi {
    pub catalog: Catalog,
    previews: Previews,
    filter: Filter,
    campaign: Option<i64>,
    shown: Vec<usize>,
    shown_key: Option<(u64, Filter, Option<i64>, SortBy, bool)>,
    counts: Vec<Vec<(String, usize)>>,
    selected: BTreeSet<usize>,
    focus: Option<usize>,
    new_campaign: String,
    confirm_delete: bool,
    confirm_empty: bool,
    tag_input: String,
    dialog: Option<ExportDialog>,
    export: Option<Export>,
    setup: Option<Setup>,
    /// The item being built for the 3D view.
    figure: Option<FigureView>,
    /// The battle map in the map window.
    map: Option<MapView>,
    /// The item opened last in the 3D view.
    viewed: Option<usize>,
    /// Result of looking for Python, filled by a background thread. Only items without a Rust model need it.
    python: Option<Result<String, String>>,
    /// Whether it was looked for with the packages for battle maps.
    python_maps: bool,
    python_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub animate: bool,
    requests: Vec<Request>,
    /// Source file shown in its own window: (path in the index, text).
    source_view: Option<(String, String)>,
    sort_by: SortBy,
    sort_desc: bool,
}

impl CatalogUi {
    pub fn new(catalog: Catalog) -> CatalogUi {
        let campaign = catalog.campaigns.first().map(|c| c.id);
        let previews = Previews::new(&catalog.index);
        CatalogUi {
            catalog,
            previews,
            filter: Filter::default(),
            campaign,
            shown: Vec::new(),
            shown_key: None,
            counts: Vec::new(),
            selected: BTreeSet::new(),
            focus: None,
            new_campaign: String::new(),
            confirm_delete: false,
            confirm_empty: false,
            tag_input: String::new(),
            dialog: None,
            export: None,
            setup: None,
            figure: None,
            map: None,
            viewed: None,
            python: None,
            python_maps: false,
            python_rx: None,
            animate: true,
            requests: Vec::new(),
            source_view: None,
            sort_by: SortBy::Name,
            sort_desc: false,
        }
    }

    /// True while something changes without input.
    pub fn busy(&self) -> bool {
        let export = self.export.as_ref().is_some_and(|e| {
            e.running.is_some() || (e.visible && self.animate && e.ended.as_ref().is_some_and(|(t, _)| t.elapsed().as_secs() < 20))
        });
        export
            || self.setup.as_ref().is_some_and(|s| s.running.is_some())
            || self.figure.as_ref().is_some_and(|f| f.busy())
            || self.map.as_ref().is_some_and(|m| m.busy())
            || self.python_rx.is_some()
            || self.previews.busy()
    }

    /// True while an export, a draft or the Python set-up runs.
    pub fn working(&self) -> bool {
        self.export.as_ref().is_some_and(|e| e.running.is_some())
            || self.setup.as_ref().is_some_and(|s| s.running.is_some())
            || self.figure.as_ref().is_some_and(|f| f.busy() && !f.refining())
    }

    /// "3 / 12" while an export runs, for the top bar.
    pub fn export_status(&self) -> Option<String> {
        let e = self.export.as_ref().filter(|e| e.running.is_some())?;
        Some(format!("Exporting {} / {}", e.done(), e.tasks.len()))
    }

    pub fn show_export(&mut self) {
        if let Some(e) = &mut self.export {
            e.visible = true;
        }
    }

    /// Takes in progress reports. Runs every frame, also while the catalog is hidden.
    pub fn poll(&mut self) -> Vec<Request> {
        if let Some(rx) = &self.python_rx {
            if let Ok(r) = rx.try_recv() {
                self.python = Some(r);
                self.python_rx = None;
            }
        }
        if let Some(s) = &mut self.setup {
            let mut end = None;
            for ev in s.running.iter().flat_map(|r| r.events.try_iter()) {
                match ev {
                    Event::Log(l) => s.log.push(l),
                    Event::Finished(r) => end = Some(r),
                    _ => {}
                }
            }
            if let Some(r) = end {
                s.running = None;
                let ready = r.is_ok();
                s.result = Some(r);
                self.python = None; // look again
                if let Some(i) = self.figure.as_ref().filter(|f| ready && f.needs_python()).map(|f| f.item) {
                    self.figure = Some(FigureView::start(&self.catalog, i));
                }
                if let Some(i) = self.map.as_ref().filter(|m| ready && m.needs_python()).map(|m| m.item) {
                    self.map = Some(MapView::start(&self.catalog, i));
                }
            }
        }
        if let Some(m) = &mut self.map {
            m.poll();
        }
        if let Some(f) = &mut self.figure {
            if let Some(r) = f.poll() {
                self.requests.push(Request::ShowModel { path: r.path, name: f.name.clone(), switch: false, draft: r.draft, replaces: r.replaces });
            }
            if f.finished() {
                self.figure = None;
            }
        }
        self.poll_export();
        std::mem::take(&mut self.requests)
    }

    fn poll_export(&mut self) {
        let Some(e) = &mut self.export else { return };
        let mut end = None;
        for ev in e.running.iter().flat_map(|r| r.events.try_iter()) {
            match ev {
                Event::Log(l) => e.log.push(l),
                Event::Started(i) => e.states[i] = State::Working(Instant::now()),
                Event::Done(i, outcome, files) => {
                    e.states[i] = State::Done(outcome);
                    e.files[i] = files;
                }
                Event::Finished(r) => end = Some(r),
            }
        }
        if let Some(result) = end {
            e.running = None;
            e.ended = Some((Instant::now(), result));
            e.visible = true;
            if e.files.iter().any(|f| !f.is_empty()) {
                if let Err(err) = write_print_list(e) {
                    self.requests.push(Request::Error(format!("could not write the print list: {err}")));
                }
            }
        }
    }

    fn check(&mut self, r: anyhow::Result<()>) {
        if let Err(e) = r {
            self.requests.push(Request::Error(format!("{e:#}")));
        }
    }

    fn refresh(&mut self) {
        let key = (self.catalog.generation, self.filter.clone(), self.campaign, self.sort_by, self.sort_desc);
        if self.shown_key.as_ref() != Some(&key) {
            self.shown = self.catalog.filtered(&self.filter, self.campaign);
            self.catalog.sort(&mut self.shown, self.sort_by, self.sort_desc);
            self.counts =
                FACETS.iter().map(|(f, _, _)| self.catalog.facet_counts(f, &self.filter, self.campaign)).collect();
            self.shown_key = Some(key);
        }
    }

    fn ids(&self, items: impl IntoIterator<Item = usize>) -> Vec<String> {
        items.into_iter().map(|i| self.catalog.items[i].id.clone()).collect()
    }

    // ----- layout ---------------------------------------------------------

    pub fn draw(&mut self, ctx: &egui::Context) {
        self.refresh();
        // Narrow side panels in a narrow window, or nothing is left for the pictures.
        let width = ctx.screen_rect().width();
        egui::SidePanel::left("dnd_filters").default_width((width * 0.22).clamp(220.0, 310.0)).width_range(220.0..=480.0).show(ctx, |ui| {
            self.campaign_box(ui);
            ui.separator();
            egui::ScrollArea::vertical().id_source("dnd_filter_scroll").auto_shrink([false, false]).show(ui, |ui| self.filters(ui));
        });
        egui::SidePanel::right("dnd_details").default_width((width * 0.26).clamp(240.0, 360.0)).width_range(240.0..=700.0).show(ctx, |ui| {
            self.basket(ui);
            egui::ScrollArea::vertical().id_source("dnd_detail_scroll").auto_shrink([false, false]).show(ui, |ui| self.details(ui));
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            self.toolbar(ui);
            ui.separator();
            self.grid(ui);
        });
        self.map_window(ctx);
    }

    /// Windows that may also be open above the 3D view. Call every frame, after `draw`.
    pub fn draw_windows(&mut self, ctx: &egui::Context) {
        self.figure_window(ctx);
        self.export_dialog(ctx);
        self.setup_window(ctx);
        self.export_window(ctx);
        self.source_window(ctx);
        self.previews.end_frame(ctx);
    }

    fn campaign_box(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(theme::section("Campaign"));
            let current = self.catalog.campaign(self.campaign).map_or("none".to_string(), |c| c.name.clone());
            let before = self.campaign;
            egui::ComboBox::from_id_source("campaign").selected_text(current).width(ui.available_width() - 64.0).show_ui(ui, |ui| {
                for c in &self.catalog.campaigns {
                    ui.selectable_value(&mut self.campaign, Some(c.id), format!("{} ({})", c.name, c.items.len()));
                }
            });
            if self.campaign != before {
                self.confirm_delete = false;
            }
            if ui.add_enabled(self.campaign.is_some(), egui::Button::new("🗑").small()).on_hover_text("Delete this campaign list").clicked() {
                self.confirm_delete = true;
            }
        });
        if self.confirm_delete {
            if let Some(id) = self.campaign {
                ui.horizontal(|ui| {
                    ui.label("Delete this list?");
                    if ui.button("Delete").clicked() {
                        let r = self.catalog.delete_campaign(id);
                        self.check(r);
                        self.campaign = self.catalog.campaigns.first().map(|c| c.id);
                        self.filter.campaign_only = false;
                        self.confirm_delete = false;
                    }
                    if ui.button("Keep").clicked() {
                        self.confirm_delete = false;
                    }
                });
            }
        }
        ui.horizontal(|ui| {
            let edit = egui::TextEdit::singleline(&mut self.new_campaign).hint_text("New campaign name").desired_width(ui.available_width() - 80.0);
            let resp = ui.add(edit);
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if ui.add_enabled(!self.new_campaign.trim().is_empty(), egui::Button::new("Create")).clicked() || enter {
                match self.catalog.create_campaign(&self.new_campaign) {
                    Ok(id) => {
                        self.campaign = Some(id);
                        self.new_campaign.clear();
                    }
                    Err(e) => self.requests.push(Request::Error(format!("{e:#}"))),
                }
            }
        });
        let n = self.catalog.campaign(self.campaign).map_or(0, |c| c.items.len());
        ui.add_enabled(self.campaign.is_some(), egui::Checkbox::new(&mut self.filter.campaign_only, format!("Show only this campaign ({n})")));
        if n > 0 {
            ui.horizontal(|ui| {
                self.create_button(ui, Scope::Campaign, egui::Button::new("⚒ Create 3D files…"));
                if ui.button("🎒 To basket").on_hover_text("Put everything in this campaign into the basket").clicked() {
                    let items = self.catalog.campaign(self.campaign).map_or(Vec::new(), |c| c.items.clone().into_iter().collect());
                    self.put_in_basket(items);
                }
            });
        }
    }

    fn filters(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.filter.text)
                    .hint_text("🔍 Name or any tag, e.g. wolf arctic")
                    .desired_width(ui.available_width() - 48.0),
            );
            if ui.add_enabled(!self.filter.text.is_empty(), egui::Button::new("✖").small()).clicked() {
                self.filter.text.clear();
            }
        });
        ui.horizontal(|ui| {
            ui.label("Tags in a group:");
            ui.selectable_value(&mut self.filter.match_all, false, "any of").on_hover_text("arctic or forest");
            ui.selectable_value(&mut self.filter.match_all, true, "all of").on_hover_text("arctic and forest");
        });
        ui.checkbox(&mut self.filter.include_any, "Include items that fit everywhere")
            .on_hover_text("Heroes and most props have the environment \"any\".");
        ui.checkbox(&mut self.filter.show_baseline, "Show baseline versions")
            .on_hover_text("Older, simpler figures that have a detailed version.");

        // Filters chosen from the details pane may belong to a facet without its own section.
        let extra: Vec<(String, String)> = self
            .filter
            .facets
            .iter()
            .filter(|(f, _)| !FACETS.iter().any(|(k, _, _)| k == f))
            .flat_map(|(f, vs)| vs.iter().map(move |v| (f.clone(), v.clone())))
            .collect();
        if !extra.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for (f, v) in extra {
                    if chip(ui, &format!("{}: {v}  ✖", f.replace('_', " ")), &v, true).clicked() {
                        self.filter.toggle(&f, &v);
                    }
                }
            });
        }

        for (i, (facet, title, open)) in FACETS.iter().enumerate() {
            let mut list = self.counts[i].clone();
            if list.is_empty() {
                continue;
            }
            let on = self.filter.facets.get(*facet).map_or(0, |s| s.len());
            let heading = if on > 0 { format!("{title}  ({on} on)") } else { title.to_string() };
            egui::CollapsingHeader::new(theme::section(heading)).id_source(facet).default_open(*open).show(ui, |ui| {
                let total = list.len();
                if total > MAX_CHIPS {
                    list.sort_by_key(|(v, n)| (!self.filter.is_on(facet, v), std::cmp::Reverse(*n)));
                    list.truncate(MAX_CHIPS);
                    list.sort();
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                    for (v, n) in &list {
                        if chip(ui, &format!("{v} {n}"), v, self.filter.is_on(facet, v)).clicked() {
                            self.filter.toggle(facet, v);
                        }
                    }
                });
                if total > MAX_CHIPS {
                    ui.label(RichText::new(format!("{} more: use the search box", total - MAX_CHIPS)).weak().small());
                }
            });
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            let total = self.catalog.items.len();
            ui.label(RichText::new(format!("{} of {}", group_digits(self.shown.len()), group_digits(total))).strong());
            let filtered = !self.filter.facets.is_empty() || !self.filter.text.is_empty();
            if ui.add_enabled(filtered, egui::Button::new("Clear filters")).clicked() {
                self.filter.facets.clear();
                self.filter.text.clear();
            }
            ui.separator();
            egui::ComboBox::from_id_source("dnd_sort")
                .selected_text(format!("Sort: {}", self.sort_by.label()))
                .show_ui(ui, |ui| {
                    for by in SortBy::ALL {
                        // Numbers read best largest first; names A to Z.
                        if ui.selectable_value(&mut self.sort_by, by, by.label()).clicked() {
                            self.sort_desc = by != SortBy::Name;
                        }
                    }
                })
                .response
                .on_hover_text("Items without the value (folklore figures, heroes, buildings) come last");
            let arrow = if self.sort_desc { "⬇" } else { "⬆" };
            if ui.button(arrow).on_hover_text(if self.sort_desc { "Descending" } else { "Ascending" }).clicked() {
                self.sort_desc = !self.sort_desc;
            }
            if self.export.as_ref().is_some_and(|e| !e.visible) && ui.button("Show export").clicked() {
                self.show_export();
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} selected", group_digits(self.selected.len())));
            if ui.button("Select all shown").clicked() {
                self.selected = self.shown.iter().copied().collect();
            }
            if ui.add_enabled(!self.selected.is_empty(), egui::Button::new("Select none")).clicked() {
                self.selected.clear();
            }
            ui.separator();
            if ui
                .add_enabled(!self.selected.is_empty(), egui::Button::new("🎒 Add to basket"))
                .on_hover_text("The basket keeps its items while you change filters and select others.")
                .on_disabled_hover_text("Select items first, or press + on a picture.")
                .clicked()
            {
                let items = self.ids(self.selected.iter().copied()).into_iter().map(|id| (id, 1)).collect();
                self.put_in_basket(items);
            }
            let can_add = self.campaign.is_some() && !self.selected.is_empty();
            if ui
                .add_enabled(can_add, egui::Button::new("📜 Add to campaign"))
                .on_hover_text("A battle map also adds the figures and buildings it uses.")
                .on_disabled_hover_text("Create a campaign on the left and select items first.")
                .clicked()
            {
                let ids = self.ids(self.selected.iter().copied());
                match self.catalog.add_to_campaign(self.campaign.unwrap(), &ids) {
                    Ok(n) => self.requests.push(Request::Info(format!("{n} item(s) added"))),
                    Err(e) => self.requests.push(Request::Error(format!("{e:#}"))),
                }
            }
        });
    }

    /// Opens the export window for `scope`.
    fn create_button(&mut self, ui: &mut egui::Ui, scope: Scope, button: egui::Button) {
        let idle = self.export.as_ref().map_or(true, |e| e.running.is_none());
        if ui.add_enabled(idle, button).on_disabled_hover_text("An export is running.").clicked() {
            self.open_dialog(scope);
        }
    }

    // ----- basket ---------------------------------------------------------

    fn put_in_basket(&mut self, items: Vec<(String, u32)>) {
        match self.catalog.add_to_basket(items) {
            Ok(0) => self.requests.push(Request::Info("Already in the basket".into())),
            Ok(n) => self.requests.push(Request::Info(format!("{n} item(s) put into the basket"))),
            Err(e) => self.requests.push(Request::Error(format!("{e:#}"))),
        }
    }

    /// Lower part of the right panel.
    fn basket(&mut self, ui: &mut egui::Ui) {
        let list = self.catalog.basket_items();
        let height = ui.available_height();
        egui::TopBottomPanel::bottom("dnd_basket")
            .resizable(true)
            .default_height(height * 0.38)
            .height_range(110.0..=(height * 0.75).max(120.0))
            .show_inside(ui, |ui| {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(theme::section("🎒 Basket"));
                    if list.is_empty() {
                        return;
                    }
                    let copies: u32 = list.iter().map(|(_, n)| n).sum();
                    ui.label(RichText::new(format!("{} · {}", count(list.len(), "item", "items"), count(copies as usize, "copy", "copies"))).weak());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.confirm_empty {
                            if ui.small_button("Keep").clicked() {
                                self.confirm_empty = false;
                            }
                            if ui.small_button("Empty it").clicked() {
                                self.confirm_empty = false;
                                let r = self.catalog.clear_basket();
                                self.check(r);
                            }
                        } else if ui.small_button("🗑").on_hover_text("Empty the basket").clicked() {
                            self.confirm_empty = true;
                        }
                    });
                });
                if list.is_empty() {
                    self.confirm_empty = false;
                    ui.label("Collect figures, heroes, buildings, props and maps here, then create all their 3D files at once.");
                    ui.label(RichText::new("Press + on a picture, or select several and choose \"Add to basket\". Filters and searches do not change the basket.").weak());
                    ui.allocate_space(ui.available_size()); // keep the height
                    return;
                }
                egui::TopBottomPanel::bottom("dnd_basket_buttons").show_separator_line(false).show_inside(ui, |ui| {
                    ui.add_space(2.0);
                    let text = format!("⚒ Create 3D files ({})…", group_digits(list.len()));
                    ui.vertical_centered_justified(|ui| {
                        self.create_button(ui, Scope::Basket, theme::primary(text).min_size(egui::vec2(0.0, 30.0)));
                    });
                    if let Some(c) = self.campaign {
                        let name = self.catalog.campaign(self.campaign).map_or(String::new(), |c| c.name.clone());
                        let add = ui.vertical_centered_justified(|ui| ui.button(format!("📜 Add all to {name}"))).inner;
                        if add.clicked() {
                            match self.catalog.basket_to_campaign(c) {
                                Ok(n) => self.requests.push(Request::Info(format!("{n} item(s) added to {name}"))),
                                Err(e) => self.requests.push(Request::Error(format!("{e:#}"))),
                            }
                        }
                    }
                });
                egui::ScrollArea::vertical().id_source("dnd_basket_list").auto_shrink([false, false]).show_rows(ui, BASKET_ROW_H, list.len(), |ui, range| {
                    for &(i, n) in &list[range] {
                        self.basket_row(ui, i, n);
                    }
                });
            });
    }

    fn basket_row(&mut self, ui: &mut egui::Ui, i: usize, n: u32) {
        let item = &self.catalog.items[i];
        let (id, name, kind) = (item.id.clone(), item.name.clone(), item.kind.clone());
        let picture = item.picture().and_then(|p| self.previews.get(p, Kind::Card));
        let mut copies = n;
        let row = egui::vec2(ui.available_width(), BASKET_ROW_H);
        ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.set_min_height(BASKET_ROW_H);
            if ui.small_button("✖").on_hover_text("Take out of the basket").clicked() {
                copies = 0;
            }
            stepper(ui, &mut copies, 1);
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let (pic, _) = ui.allocate_exact_size(egui::Vec2::splat(BASKET_ROW_H - 4.0), egui::Sense::hover());
                ui.painter().rect_filled(pic, 3.0, look().page);
                if let Some(t) = picture {
                    egui::Image::new((t.id(), pic.size())).tint(look().page).paint_at(ui, pic);
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add_space(1.0);
                    let label = egui::Label::new(RichText::new(name).color(look().bright)).truncate(true).sense(egui::Sense::click());
                    if ui.add(label).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        self.focus = Some(i);
                        self.selected = BTreeSet::from([i]);
                    }
                    ui.label(RichText::new(kind).weak().small());
                });
            });
        });
        if copies != n {
            let r = self.catalog.set_basket(&[(id, copies)]);
            self.check(r);
        }
    }

    // ----- 3D view --------------------------------------------------------

    /// Shows an item in the 3D view; the first time, a draft of it is built. A battle map opens in the map window.
    fn view_item(&mut self, i: usize) {
        let item = &self.catalog.items[i];
        if item.script == "maps" {
            if self.map.as_ref().map(|m| m.item) != Some(i) {
                self.map = Some(MapView::start(&self.catalog, i));
            }
            return;
        }
        self.viewed = Some(i);
        if let Some(r) = figure_view::cached(&self.catalog.index, item) {
            self.figure = None;
            self.requests.push(Request::ShowModel { path: r.path, name: item.name.clone(), switch: true, draft: r.draft, replaces: None });
            return;
        }
        if let Some(path) = self.figure.as_ref().filter(|f| f.item == i).and_then(|f| f.shown_draft()) {
            self.requests.push(Request::ShowModel { path, name: item.name.clone(), switch: true, draft: true, replaces: None });
            return;
        }
        // A click while the same item is being built must not start it again.
        if !self.figure.as_ref().is_some_and(|f| f.item == i && f.busy()) {
            self.figure = Some(FigureView::start(&self.catalog, i));
        }
        self.requests.push(Request::ShowViewer);
    }

    /// The four views of the item `name`, beside its model in the 3D view. Returns the view that was clicked.
    pub fn viewed_sheet(&mut self, ui: &mut egui::Ui, name: &str) -> Option<ViewPreset> {
        let item = &self.catalog.items[self.viewed?];
        if item.name != name {
            return None;
        }
        let picture = self.previews.get(item.picture()?, Kind::Sheet)?;
        let resp = sheet(ui, item, &picture);
        let [w, h] = picture.size_vec2().into();
        let views_2x2 = h >= w && h - w < w / 8.0; // below a title line in a stored picture
        if !views_2x2 {
            return None;
        }
        let resp = resp.on_hover_text("Click a view to turn the model to it");
        let at = resp.interact_pointer_pos().filter(|_| resp.clicked())? - resp.rect.min;
        let views = resp.rect.width();
        let (right, low) = (at.x > views / 2.0, at.y > resp.rect.height() - views / 2.0);
        Some([ViewPreset::Front, ViewPreset::Iso, ViewPreset::Right, ViewPreset::Back][low as usize * 2 + right as usize])
    }

    fn figure_window(&mut self, ctx: &egui::Context) {
        let Some(f) = self.figure.as_ref().filter(|f| !f.refining()) else { return };
        let picture = self.catalog.items[f.item].picture().and_then(|p| self.previews.get(p, Kind::Card));
        match f.window(ctx, picture) {
            Answer::Nothing => {}
            Answer::Close => self.figure = None,
            Answer::SetUpPython if self.setup.is_none() => self.start_setup(),
            Answer::SetUpPython => {}
        }
    }

    fn map_window(&mut self, ctx: &egui::Context) {
        let Some(m) = &mut self.map else { return };
        let picture = self.catalog.items[m.item].picture().and_then(|p| self.previews.get(p, Kind::Sheet));
        match m.window(ctx, picture) {
            Answer::Nothing => {}
            Answer::Close => self.map = None,
            Answer::SetUpPython if self.setup.is_none() => self.start_setup(),
            Answer::SetUpPython => {}
        }
    }

    /// Returns true if the map window was open.
    pub fn close_map(&mut self) -> bool {
        self.map.take().is_some()
    }

    fn start_setup(&mut self) {
        self.setup = Some(Setup { running: Some(engine::start_python_setup()), log: Vec::new(), result: None });
    }

    fn grid(&mut self, ui: &mut egui::Ui) {
        if self.shown.is_empty() {
            ui.add_space(20.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Nothing matches these filters.").weak()));
            return;
        }
        let gap = 8.0;
        ui.spacing_mut().item_spacing = egui::vec2(gap, gap);
        let bar = ui.spacing().scroll.bar_width + 8.0;
        let columns = (((ui.available_width() - bar + gap) / (CARD_W + gap)) as usize).max(1);
        let rows = self.shown.len().div_ceil(columns);
        let modifiers = ui.input(|i| i.modifiers);
        egui::ScrollArea::vertical().id_source("dnd_grid").auto_shrink([false, false]).show_rows(ui, CARD_H, rows, |ui, range| {
            for row in range {
                ui.horizontal(|ui| {
                    for pos in row * columns..((row + 1) * columns).min(self.shown.len()) {
                        let i = self.shown[pos];
                        let resp = self.card(ui, i);
                        let on_plus = ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| plus_rect(resp.rect).contains(p));
                        if on_plus && resp.clicked() {
                            let id = self.catalog.items[i].id.clone();
                            let n = self.catalog.basket.get(&id).copied().unwrap_or(0);
                            let r = self.catalog.set_basket(&[(id, (n + 1).min(MAX_COPIES))]);
                            self.check(r);
                        } else if resp.double_clicked() && !modifiers.any() {
                            self.view_item(i);
                        } else if resp.clicked() {
                            if modifiers.command {
                                if !self.selected.remove(&i) {
                                    self.selected.insert(i);
                                }
                            } else if modifiers.shift {
                                let from = self.focus.and_then(|f| self.shown.iter().position(|&s| s == f)).unwrap_or(pos);
                                self.selected.extend(self.shown[from.min(pos)..=from.max(pos)].iter().copied());
                            } else {
                                self.selected = BTreeSet::from([i]);
                            }
                            if !modifiers.shift {
                                self.focus = Some(i);
                            }
                        }
                    }
                });
            }
        });
    }

    fn card(&mut self, ui: &mut egui::Ui, i: usize) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(CARD_W, CARD_H), egui::Sense::click());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let item = &self.catalog.items[i];
        let texture = item.picture().and_then(|p| self.previews.get(p, Kind::Card));
        let selected = self.selected.contains(&i);
        let p = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        p.rect_filled(rect, 4.0, look().page);
        let pic = egui::Rect::from_min_size(rect.min + egui::vec2(4.0, 4.0), egui::vec2(CARD_W - 8.0, CARD_W - 8.0));
        match texture {
            Some(t) => {
                let [w, h] = t.size();
                let scale = pic.width() / w.max(h) as f32;
                let r = egui::Rect::from_center_size(pic.center(), egui::vec2(w as f32, h as f32) * scale);
                p.image(t.id(), r, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), look().page);
            }
            None => {
                let (text, px) = if item.picture().is_some_and(|p| !self.previews.failed(p)) { ("…", 20.0) } else { ("no picture", 13.0) };
                p.text(pic.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(px), look().quill_weak);
            }
        }
        p.hline(pic.x_range(), pic.bottom() + 1.0, egui::Stroke::new(1.0_f32, look().heading));
        let font = egui::FontId::proportional(15.0);
        let mut job = egui::text::LayoutJob::simple_singleline(item.name.clone(), font, look().heading);
        job.wrap = egui::text::TextWrapping::truncate_at_width(CARD_W - 12.0);
        let name = p.layout_job(job);
        p.galley(egui::pos2(rect.left() + 6.0, pic.bottom() + 3.0), name, look().heading);
        let sub = item.values("creature_type").next().or(item.values("set").next()).map_or(item.kind.clone(), |t| format!("{} · {t}", item.kind));
        let stat = match self.sort_by {
            SortBy::Challenge => item.challenge.map(|c| format!("CR {}", challenge_text(c))),
            SortBy::ArmorClass => item.armor_class.map(|a| format!("AC {a}")),
            SortBy::Name | SortBy::HitPoints => item.hp.map(|h| format!("HP {h}")),
        };
        let stat_w = stat.as_ref().map_or(0.0, |t| {
            let g = p.layout_no_wrap(t.clone(), egui::FontId::proportional(12.5), look().quill);
            let w = g.size().x;
            p.galley(egui::pos2(rect.right() - 6.0 - w, pic.bottom() + 21.0), g, look().quill);
            w + 6.0
        });
        let mut sub_job = egui::text::LayoutJob::simple_singleline(sub, egui::FontId::proportional(12.5), look().quill_weak);
        sub_job.wrap = egui::text::TextWrapping::truncate_at_width(CARD_W - 12.0 - stat_w);
        let sub = p.layout_job(sub_job);
        p.galley(egui::pos2(rect.left() + 6.0, pic.bottom() + 21.0), sub, look().quill_weak);
        if let Some(n) = self.catalog.campaign(self.campaign).and_then(|c| c.items.get(&item.id)) {
            let badge = egui::Rect::from_min_size(egui::pos2(pic.right() - 32.0, pic.top() + 4.0), egui::vec2(28.0, 18.0));
            p.rect(badge, 4.0, look().gold, egui::Stroke::new(1.0_f32, look().heading));
            p.text(badge.center(), egui::Align2::CENTER_CENTER, format!("×{n}"), egui::FontId::proportional(12.0), Color32::BLACK);
        }
        // Top left: into the basket, or how many are in it.
        let plus = plus_rect(rect);
        let over = resp.hovered() && ui.input(|i| i.pointer.hover_pos()).is_some_and(|pos| plus.contains(pos));
        let copies = self.catalog.basket.get(&item.id);
        let (fill, ink) = match (over, copies) {
            (true, _) | (_, Some(_)) => (look().accent, look().bright),
            _ => (look().page_edge, look().quill),
        };
        p.rect(plus, 4.0, fill, egui::Stroke::new(1.0_f32, if over { look().gold } else { fill }));
        let text = copies.map_or("+".to_string(), |n| format!("🎒{n}"));
        p.text(plus.center(), egui::Align2::CENTER_CENTER, text, egui::FontId::proportional(if copies.is_some() { 13.0 } else { 18.0 }), ink);
        if selected {
            p.rect_stroke(rect.shrink(1.5), 4.0, egui::Stroke::new(3.0_f32, look().accent));
            p.rect_stroke(rect.shrink(0.5), 4.0, egui::Stroke::new(1.0_f32, look().gold));
        } else if resp.hovered() {
            p.rect_stroke(rect.shrink(1.0), 4.0, egui::Stroke::new(2.0_f32, look().gold));
        }
        if over {
            return resp.on_hover_text("Put one into the basket");
        }
        resp
    }

    fn details(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        if self.selected.len() > 1 {
            ui.heading(format!("{} selected", self.selected.len()));
            ui.label("Tags typed below go to every selected item.");
            self.tag_box(ui);
            return;
        }
        let Some(i) = self.focus.filter(|i| self.selected.is_empty() || self.selected.contains(i)) else {
            ui.heading("D&D catalog");
            theme::rule(ui, look().gold);
            ui.label("Click a picture for details, double-click it for the 3D view, or to zoom into a map. ⌘/Ctrl-click and Shift-click select several.");
            ui.add_space(6.0);
            ui.label("Press + to put an item into the basket below. A campaign, on the left, is a list to keep: use one for each adventure.");
            return;
        };
        let item = &self.catalog.items[i];
        let id = item.id.clone();
        let picture = item.picture().and_then(|p| self.previews.get(p, Kind::Sheet));
        theme::parchment(ui, |ui| stat_block(ui, item, picture));
        ui.add_space(2.0);
        let label = if item.script == "maps" { "🔍 View map" } else { "👁 View in 3D" };
        if ui.button(label).on_hover_text("Or double-click the picture").clicked() {
            self.view_item(i);
        }

        let in_basket = self.catalog.basket.get(&id).copied().unwrap_or(0);
        let campaign = self.catalog.campaign(self.campaign).map(|c| (c.id, c.name.clone(), c.items.get(&id).copied().unwrap_or(0)));
        let mut basket_n = in_basket;
        let mut campaign_n = campaign.as_ref().map_or(0, |c| c.2);
        egui::Grid::new("dnd_copies").num_columns(2).show(ui, |ui| {
            ui.label("Copies in the basket");
            ui.horizontal(|ui| stepper(ui, &mut basket_n, 0));
            ui.end_row();
            if let Some((_, name, _)) = &campaign {
                ui.label(format!("Copies in {name}"));
                ui.horizontal(|ui| stepper(ui, &mut campaign_n, 0));
                ui.end_row();
            }
        });
        if basket_n != in_basket {
            let r = self.catalog.set_basket(&[(id.clone(), basket_n)]);
            self.check(r);
        }
        if let Some((c, _, _)) = campaign.filter(|c| c.2 != campaign_n) {
            let r = self.catalog.set_quantities(c, &[(id.clone(), campaign_n)]);
            self.check(r);
        }

        ui.add_space(4.0);
        ui.label(theme::section("Tags"));
        ui.label(RichText::new("Click: filter. Right-click: remove.").weak().small());
        let tags: Vec<(String, String)> = self.catalog.items[i].tags.iter().cloned().collect();
        let mut remove = None;
        let mut start = 0;
        while start < tags.len() {
            let facet = &tags[start].0;
            let end = start + tags[start..].iter().take_while(|t| &t.0 == facet).count();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(4.0, 3.0);
                ui.label(RichText::new(facet.replace('_', " ")).small().weak());
                for (f, v) in &tags[start..end] {
                    let resp = chip(ui, v, v, self.filter.is_on(f, v));
                    if resp.clicked() {
                        self.filter.toggle(f, v);
                    }
                    if f != "kind" && f != "size" {
                        resp.context_menu(|ui| {
                            if ui.button(format!("Remove \"{v}\" from this item")).clicked() {
                                remove = Some((f.clone(), v.clone()));
                                ui.close_menu();
                            }
                        });
                    }
                }
            });
            start = end;
        }
        if let Some((f, v)) = remove {
            let r = self.catalog.remove_tag(&[id.clone()], &f, &v);
            self.check(r);
        }
        self.tag_box(ui);

        // Cross references between maps and what stands on them.
        let mut go = None;
        let maps = self.catalog.maps_using(&id);
        if !maps.is_empty() {
            ui.add_space(4.0);
            ui.label(theme::section("Used on maps"));
            for m in maps {
                if ui.link(&self.catalog.items[m].name).clicked() {
                    go = Some(m);
                }
            }
        }
        let mut all = false;
        if let Some(list) = self.catalog.map_items.get(&id) {
            ui.add_space(4.0);
            ui.label(theme::section("On this map"));
            all = ui.button("🎒 Put the map and all of these into the basket").clicked();
            for (other, n) in list {
                if let Some(o) = self.catalog.index_of(other) {
                    if ui.link(format!("{n} × {}", self.catalog.items[o].name)).clicked() {
                        go = Some(o);
                    }
                }
            }
        }
        if all {
            let items = self.catalog.with_map_items(&id);
            self.put_in_basket(items);
        }
        if let Some(o) = go {
            self.focus = Some(o);
            self.selected = BTreeSet::from([o]);
        }

        let item = &self.catalog.items[i];
        ui.add_space(4.0);
        egui::CollapsingHeader::new(theme::section("Description")).default_open(false).show(ui, |ui| ui.label(&item.description));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&item.source).small().weak());
            if ui.small_button("Show source").clicked() {
                let path = item.source.clone();
                match crate::catalog::open_index(&self.catalog.index).and_then(|db| crate::catalog::read_file(&db, &path)) {
                    Ok(bytes) => self.source_view = Some((path, String::from_utf8_lossy(&bytes).into_owned())),
                    Err(e) => self.requests.push(Request::Error(format!("{e:#}"))),
                }
            }
        });
    }

    fn tag_box(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let resp = ui.add(
                egui::TextEdit::singleline(&mut self.tag_input)
                    .hint_text("boss   or   environment:arctic")
                    .desired_width(ui.available_width() - 84.0),
            );
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("Add tag").clicked() || enter) && !self.tag_input.trim().is_empty() {
                let ids = self.ids(self.selected.iter().copied().chain(self.focus.filter(|_| self.selected.is_empty())));
                let r = self.catalog.add_tag(&ids, &self.tag_input);
                if r.is_ok() {
                    self.tag_input.clear();
                }
                self.check(r);
            }
        });
    }

    // ----- export ---------------------------------------------------------

    fn open_dialog(&mut self, scope: Scope) {
        let (print_quality, fdm, engrave, workers) = self
            .dialog
            .as_ref()
            .map_or((true, false, Engrave::default(), default_workers()), |d| (d.print_quality, d.fdm, d.engrave, d.workers));
        self.dialog = Some(ExportDialog { scope, folder: self.default_folder(scope), print_quality, fdm, engrave, workers });
    }

    fn default_folder(&self, scope: Scope) -> String {
        let name = match (scope, self.catalog.campaign(self.campaign)) {
            (Scope::Campaign, Some(c)) => safe_name(&c.name),
            (Scope::Basket, _) => "Basket".into(),
            _ => "Selection".into(),
        };
        engine::home().join("DnD exports").join(name).display().to_string()
    }

    /// (item index, copies) of what the dialog would build.
    fn scope_items(&self, scope: Scope) -> Vec<(usize, u32)> {
        let campaign = self.catalog.campaign(self.campaign);
        match scope {
            Scope::Basket => self.catalog.basket_items(),
            Scope::Selection => {
                let copies = |i: usize| campaign.and_then(|c| c.items.get(&self.catalog.items[i].id)).copied().unwrap_or(1);
                self.selected.iter().map(|&i| (i, copies(i))).collect()
            }
            Scope::Campaign => campaign
                .map(|c| c.items.iter().filter_map(|(id, n)| Some((self.catalog.index_of(id)?, *n))).collect())
                .unwrap_or_default(),
        }
    }

    fn export_dialog(&mut self, ctx: &egui::Context) {
        let Some(mut dlg) = self.dialog.take() else { return };
        let items = self.scope_items(dlg.scope);
        let needs_python = items.iter().any(|&(i, _)| self.catalog.items[i].model.is_none());
        // One map without its packages would stop the whole batch.
        let maps = items.iter().any(|&(i, _)| self.catalog.items[i].script == "maps");
        if maps != self.python_maps {
            self.python_maps = maps;
            self.python = None;
            self.python_rx = None;
        }
        if needs_python && self.python.is_none() && self.python_rx.is_none() {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(engine::find_python(maps));
            });
            self.python_rx = Some(rx);
        }
        let scopes = [(Scope::Basket, "basket"), (Scope::Selection, "selected"), (Scope::Campaign, "whole campaign")];
        let counts = scopes.map(|(s, _)| self.scope_items(s).len());
        let (mut open, mut start, mut close, mut setup) = (true, false, false, false);
        egui::Window::new("Create 3D files")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(460.0);
                egui::Grid::new("export_grid").num_columns(2).spacing([12.0, 8.0]).show(ui, |ui| {
                    ui.label("Build");
                    ui.horizontal(|ui| {
                        let before = dlg.scope;
                        for ((scope, label), n) in scopes.into_iter().zip(counts) {
                            ui.add_enabled_ui(n > 0, |ui| ui.radio_value(&mut dlg.scope, scope, format!("{label} ({n})")));
                        }
                        if dlg.scope != before && dlg.folder == self.default_folder(before) {
                            dlg.folder = self.default_folder(dlg.scope);
                        }
                    });
                    ui.end_row();
                    ui.label("Quality");
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut dlg.print_quality, false, "Draft (quick preview)");
                        ui.radio_value(&mut dlg.print_quality, true, "Print (full detail, slow)");
                    });
                    ui.end_row();
                    ui.label("Printer");
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut dlg.fdm, false, "Resin");
                        ui.radio_value(&mut dlg.fdm, true, "Filament (FDM)")
                            .on_hover_text("Thin parts are thickened to at least 1.0 mm.");
                    });
                    ui.end_row();
                    ui.label("Under the base");
                    ui.horizontal(|ui| {
                        ui.add_enabled(false, egui::Checkbox::new(&mut true, "Name"))
                            .on_disabled_hover_text("Always engraved under a figure.");
                        ui.checkbox(&mut dlg.engrave.hit_points, "Hit points");
                        let room = "Engraved where the figure has a stat block and its base has room. The log names what was left out.";
                        ui.checkbox(&mut dlg.engrave.armor_class, "Armor class").on_hover_text(room);
                        ui.checkbox(&mut dlg.engrave.challenge, "Challenge").on_hover_text(room);
                    });
                    ui.end_row();
                    ui.label("At the same time");
                    ui.add(egui::Slider::new(&mut dlg.workers, 1..=8).text("items"))
                        .on_hover_text("More is faster but needs more memory.");
                    ui.end_row();
                    ui.label("Folder");
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut dlg.folder).desired_width(260.0));
                        if ui.button("Browse…").clicked() {
                            if let Some(p) = rfd::FileDialog::new().set_title("Folder for the 3D files").pick_folder() {
                                dlg.folder = p.display().to_string();
                            }
                        }
                    });
                    ui.end_row();
                });
                ui.label(RichText::new("Files of the same name in that folder are replaced. Battle maps are written as PDF.").weak().small());
                ui.add_space(6.0);
                let ready = match &self.python {
                    _ if !needs_python => true,
                    None => {
                        ui.horizontal(|ui| {
                            ui.spinner();
                            ui.label("Looking for Python…");
                        });
                        false
                    }
                    Some(Ok(p)) => {
                        ui.label(RichText::new(format!("Python: {p}")).weak().small());
                        true
                    }
                    Some(Err(e)) => {
                        let what = if maps { "Battle maps need Python" } else { "Some of these items need Python" };
                        ui.label(RichText::new(format!("{what}, which is not ready: {e}")).color(BAD));
                        if ui.button("Set up Python").on_hover_text("Downloads the 3D packages into their own folder (a few minutes, once).").clicked() {
                            setup = true;
                        }
                        false
                    }
                };
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let n = scopes.iter().position(|(s, _)| *s == dlg.scope).map_or(0, |i| counts[i]);
                    let go = ready && n > 0 && !dlg.folder.trim().is_empty();
                    if ui.add_enabled(go, theme::primary(format!("⚒ Create {n} item(s)"))).clicked() {
                        start = true;
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
            });
        if setup {
            self.start_setup();
        }
        if start {
            self.start(&dlg);
        } else if open && !close {
            self.dialog = Some(dlg);
        }
    }

    fn start(&mut self, dlg: &ExportDialog) {
        let items = self.scope_items(dlg.scope);
        let tasks: Vec<Task> = items
            .iter()
            .map(|&(i, _)| {
                let it = &self.catalog.items[i];
                let ac = it.armor_class.filter(|_| dlg.engrave.armor_class).map(|v| format!("AC {v}"));
                let cr = it.challenge.filter(|_| dlg.engrave.challenge).map(|v| format!("CR {}", challenge_text(v)));
                let stats = ac.into_iter().chain(cr).collect();
                Task { item_id: it.id.clone(), script: it.script.clone(), key: it.key.clone(), name: it.name.clone(), model: it.model.as_ref().map(|(key, _)| key.clone()), stats }
            })
            .collect();
        let label = match (dlg.scope, self.catalog.campaign(self.campaign)) {
            (Scope::Campaign, Some(c)) => c.name.clone(),
            (Scope::Basket, _) => "Basket".into(),
            _ => "Selection".into(),
        };
        let out = expand_home(&dlg.folder);
        let job = Job {
            index: self.catalog.index.clone(),
            out: out.clone(),
            print_quality: dlg.print_quality,
            fdm: dlg.fdm,
            hit_points: dlg.engrave.hit_points,
            workers: dlg.workers,
            tasks: tasks.clone(),
        };
        let n = tasks.len();
        self.export = Some(Export {
            running: Some(engine::start_export(job)),
            tasks,
            states: vec![State::Waiting; n],
            files: vec![Vec::new(); n],
            quantities: items.iter().map(|&(_, q)| q).collect(),
            out,
            label,
            log: Vec::new(),
            begun: Instant::now(),
            ended: None,
            visible: true,
        });
    }

    fn setup_window(&mut self, ctx: &egui::Context) {
        let Some(s) = &mut self.setup else { return };
        let mut close = false;
        egui::Window::new("Setting up Python").collapsible(false).default_width(520.0).show(ctx, |ui| {
            match &s.result {
                None => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Downloading and installing the 3D packages…");
                    });
                }
                Some(Ok(())) => {
                    ui.label("Python is ready.");
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(BAD));
                }
            }
            log_view(ui, &s.log);
            if ui.button(if s.running.is_some() { "Cancel" } else { "Close" }).clicked() {
                close = true; // dropping the handle stops the work
            }
        });
        if close {
            self.setup = None;
        }
    }

    /// Read-only view of a source file packed into the index.
    fn source_window(&mut self, ctx: &egui::Context) {
        let Some((path, text)) = &self.source_view else { return };
        let mut open = true;
        egui::Window::new(path.rsplit('/').next().unwrap_or(path))
            .id(egui::Id::new("dnd_source_view"))
            .open(&mut open)
            .default_size([720.0, 560.0])
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(path).small().weak());
                    if ui.small_button("Copy").clicked() {
                        ui.output_mut(|o| o.copied_text = text.clone());
                    }
                });
                egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut text.as_str()).code_editor().desired_width(f32::INFINITY));
                });
            });
        if !open {
            self.source_view = None;
        }
    }

    fn export_window(&mut self, ctx: &egui::Context) {
        let Some(e) = self.export.as_mut().filter(|e| e.visible) else { return };
        let (total, done) = (e.tasks.len(), e.done());
        let count = |o: fn(&Outcome) -> bool| e.states.iter().filter(|s| matches!(s, State::Done(x) if o(x))).count();
        let failed = count(|o| matches!(o, Outcome::Failed(_)));
        let flagged = count(|o| *o == Outcome::Flagged);
        let (mut hide, mut cancel, mut open_export, mut reveal) = (false, false, false, false);
        egui::Window::new(format!("Creating 3D files: {}", e.label))
            .id(egui::Id::new("export_window"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_width(560.0);
                let good = matches!(&e.ended, Some((_, Ok(())))) && failed < total;
                if self.animate && (e.running.is_some() || good) {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(560.0, 260.0), egui::Sense::hover());
                    let finished = e.ended.as_ref().map(|(t, _)| t.elapsed().as_secs_f32());
                    anim::draw_printer(ui.painter(), rect, e.begun.elapsed().as_secs_f32(), finished);
                }
                ui.add(egui::ProgressBar::new(done as f32 / total.max(1) as f32).text(format!("{done} of {total}")).fill(look().accent));
                match &e.ended {
                    None => {
                        let secs = e.begun.elapsed().as_secs();
                        let mut text = format!("{} elapsed", clock(secs));
                        if done > 0 {
                            let left = secs as f64 / done as f64 * (total - done) as f64;
                            text += &format!(", about {} left", clock(left as u64));
                        }
                        ui.label(text);
                    }
                    Some((_, Err(err))) => {
                        ui.label(RichText::new(format!("Stopped: {err}. {} item(s) were finished.", done - failed)).color(BAD));
                    }
                    Some((_, Ok(()))) => {
                        let files: usize = e.files.iter().map(Vec::len).sum();
                        ui.label(RichText::new(format!("{} of {total} built, {files} file(s).", total - failed)).strong());
                    }
                }
                if flagged > 0 {
                    ui.label(format!("{flagged} built, but did not pass the printability check: inspect before printing."));
                }

                egui::ScrollArea::vertical().id_source("export_items").max_height(130.0).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Working first, then problems, then waiting, then finished.
                    let mut order: Vec<usize> = (0..total).collect();
                    order.sort_by_key(|&i| match &e.states[i] {
                        State::Working(_) => 0,
                        State::Done(Outcome::Failed(_)) => 1,
                        State::Done(Outcome::Flagged) => 2,
                        State::Waiting => 3,
                        State::Done(Outcome::Built) => 4,
                    });
                    for i in order {
                        let (mark, text, color) = match &e.states[i] {
                            State::Waiting => ("·", "waiting".to_string(), ui.visuals().weak_text_color()),
                            State::Working(t) if e.running.is_some() => ("⚒", clock(t.elapsed().as_secs()), look().gold),
                            State::Working(_) => ("·", "not finished".into(), ui.visuals().weak_text_color()),
                            State::Done(Outcome::Built) => ("✔", format!("{} file(s)", e.files[i].len()), theme::GOOD),
                            State::Done(Outcome::Flagged) => ("⚠", "check before printing".into(), theme::WARN),
                            State::Done(Outcome::Failed(why)) => ("✖", why.clone(), BAD),
                        };
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(mark).color(color));
                            ui.label(&e.tasks[i].name);
                            ui.add(egui::Label::new(RichText::new(text).color(color).small()).truncate(true));
                        });
                    }
                });
                egui::CollapsingHeader::new("Log").id_source("export_log").show(ui, |ui| log_view(ui, &e.log));
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if e.running.is_some() {
                        if ui.button("Hide (keeps working)").clicked() {
                            hide = true;
                        }
                        if ui.button("Cancel").clicked() {
                            cancel = true;
                        }
                    } else {
                        let any_stl = e.files.iter().flatten().any(|f| f.extension().is_some_and(|x| x == "stl"));
                        if ui.add_enabled(any_stl, theme::primary("Open in viewer")).clicked() {
                            open_export = true;
                        }
                        if ui.add_enabled(e.out.is_dir(), egui::Button::new("Show folder")).clicked() {
                            reveal = true;
                        }
                        if ui.button("Close").clicked() {
                            hide = true;
                        }
                    }
                });
            });
        if cancel {
            if let Some(r) = &e.running {
                r.cancel.store(true, std::sync::atomic::Ordering::Relaxed);
            }
        }
        if reveal {
            self.requests.push(Request::Reveal(e.out.clone()));
        }
        if open_export {
            let mut tags = Vec::new();
            for (task, files) in e.tasks.iter().zip(&e.files) {
                let Some(i) = self.catalog.index_of(&task.item_id) else { continue };
                let list = library_tags(&self.catalog.items[i]);
                tags.extend(files.iter().map(|f| (f.clone(), list.clone())));
            }
            self.requests.push(Request::OpenExport { folder: e.out.clone(), tags });
            hide = true;
        }
        if hide {
            e.visible = false;
        }
    }
}

/// Tags an exported file gets in the viewer's own library.
fn library_tags(item: &Item) -> Vec<String> {
    ["environment", "kind", "creature_type", "race", "theme", "set", USER_FACET]
        .iter()
        .flat_map(|f| item.values(f))
        .filter(|v| *v != ANY)
        .map(String::from)
        .collect()
}

fn write_print_list(e: &Export) -> std::io::Result<()> {
    let quote = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut text = String::from("name,copies,status,files\n");
    for i in 0..e.tasks.len() {
        let status = match &e.states[i] {
            State::Done(Outcome::Built) => "built",
            State::Done(Outcome::Flagged) => "check before printing",
            State::Done(Outcome::Failed(_)) => "failed",
            _ => "not built",
        };
        let files: Vec<String> =
            e.files[i].iter().map(|f| f.strip_prefix(&e.out).unwrap_or(f).display().to_string()).collect();
        text += &format!("{},{},{status},{}\n", quote(&e.tasks[i].name), e.quantities[i], quote(&files.join("; ")));
    }
    std::fs::write(e.out.join("print_list.csv"), text)
}

/// The button at the top left of a card that puts it into the basket.
fn plus_rect(card: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_size(card.min + egui::vec2(6.0, 6.0), egui::vec2(38.0, 24.0))
}

/// − [n] + for a number of copies.
fn stepper(ui: &mut egui::Ui, n: &mut u32, min: u32) {
    let value = egui::DragValue::new(n).clamp_range(min..=MAX_COPIES);
    let minus_first = ui.layout().main_dir() == egui::Direction::LeftToRight;
    let (first, last) = if minus_first { ("−", "+") } else { ("+", "−") };
    let a = ui.small_button(first).clicked();
    ui.add(value);
    let b = ui.small_button(last).clicked();
    let (less, more) = if minus_first { (a, b) } else { (b, a) };
    if less {
        *n = n.saturating_sub(1).max(min);
    }
    if more {
        *n = (*n + 1).min(MAX_COPIES);
    }
}

/// Name, facts, picture and the numbers, laid out as in a rule book.
fn stat_block(ui: &mut egui::Ui, item: &Item, picture: Option<egui::TextureHandle>) {
    ui.spacing_mut().item_spacing.y = 3.0;
    ui.label(RichText::new(&item.name).font(display_font(20.0)).color(look().heading));
    ui.label(RichText::new(facts(item)).italics());
    theme::rule(ui, look().heading);
    let mut line = |name: &str, value: String| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(RichText::new(name).font(display_font(13.0)).color(look().heading));
            ui.label(value);
        });
    };
    if let Some(ac) = item.armor_class {
        line("Armor Class", ac.to_string());
    }
    if let Some(hp) = item.hp {
        line("Hit Points", hp.to_string());
    }
    if let Some(cr) = item.challenge {
        line("Challenge", challenge_text(cr));
    }
    match (item.hp, &item.stat_block, &item.hp_note) {
        (Some(_), Some(source), _) => line("Stat block", source.clone()),
        (Some(_), None, _) => line("Stat block", "none in the SRD".into()),
        (None, _, Some(note)) => line("Stat block", format!("none ({note})")),
        (None, _, None) => {}
    }
    if item.hp.is_some() || item.hp_note.is_some() {
        theme::rule(ui, look().heading);
    }
    if let Some(t) = picture {
        sheet(ui, item, &t);
    }
}

/// The picture over the full width; the views of one that this program drew get their names, which a stored one has.
fn sheet(ui: &mut egui::Ui, item: &Item, picture: &egui::TextureHandle) -> egui::Response {
    let [w, h] = picture.size();
    let width = ui.available_width();
    let image = egui::Image::new((picture.id(), egui::vec2(width, width * h as f32 / w as f32)));
    let resp = ui.add(image.tint(look().page).sense(egui::Sense::click()));
    if item.preview.is_none() {
        let r = resp.rect;
        for (i, (label, _)) in crate::figures::VIEWS.iter().enumerate() {
            let at = r.min + egui::vec2((i % 2) as f32 * r.width() / 2.0 + 5.0, (i / 2) as f32 * r.height() / 2.0 + 3.0);
            ui.painter().text(at, egui::Align2::LEFT_TOP, *label, egui::FontId::proportional(11.0), look().quill_weak);
        }
    }
    resp
}

fn facts(item: &Item) -> String {
    let mut v = vec![item.kind.clone()];
    if let Some(b) = item.base_mm {
        v.push(format!("{b:.0} mm base"));
    }
    if let Some(h) = item.height_mm {
        v.push(format!("{h:.0} mm tall"));
    }
    if let Some((w, h)) = item.grid {
        v.push(format!("{w} × {h} squares"));
    }
    if item.superseded {
        v.push("baseline version".into());
    }
    v.join("  ·  ")
}

fn log_view(ui: &mut egui::Ui, log: &[String]) {
    let tail = &log[log.len().saturating_sub(300)..];
    egui::ScrollArea::vertical().id_source("log_scroll").max_height(140.0).stick_to_bottom(true).show(ui, |ui| {
        ui.set_width(ui.available_width());
        for l in tail {
            ui.label(RichText::new(l).monospace().small());
        }
    });
}

/// "1 item", "1,234 items"
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{} {}", group_digits(n), if n == 1 { one } else { many })
}

fn clock(secs: u64) -> String {
    if secs >= 3600 {
        format!("{} h {:02} min", secs / 3600, secs % 3600 / 60)
    } else if secs >= 60 {
        format!("{} min {:02} s", secs / 60, secs % 60)
    } else {
        format!("{secs} s")
    }
}

fn default_workers() -> usize {
    std::thread::available_parallelism().map(|n| n.get() / 2).unwrap_or(2).clamp(1, 4)
}

/// A folder name that every system accepts.
fn safe_name(s: &str) -> String {
    let s: String = s.chars().map(|c| if c.is_alphanumeric() || " -_'".contains(c) { c } else { '_' }).collect();
    let s = s.trim().to_string();
    if s.is_empty() { "Campaign".into() } else { s }
}

fn expand_home(s: &str) -> PathBuf {
    let s = s.trim();
    match s.strip_prefix("~/").or_else(|| s.strip_prefix("~\\")) {
        Some(rest) => engine::home().join(rest),
        None => Path::new(s).to_path_buf(),
    }
}
