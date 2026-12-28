//! egui panels: menu bar, library browser (left), view tools (right),
//! dialogs and labels drawn over the 3D view.

use crate::app::{Action, App, MoveDialog, RenameDialog, TagRenameDialog};
use crate::library::{format_age, format_size, Format, SortKey};
use crate::theme::{self, look, tag_color};
use crate::thumbs::{Thumb, THUMB_PX};
use crate::view::{is_shown, RenderMode, ViewPreset, Visibility};
use std::collections::BTreeSet;
use std::path::PathBuf;
use three_d::egui;
use three_d::egui::{Color32, RichText};
use three_d::{vec3, InnerSpace, Vec3, Viewport};

const ROW_H: f32 = 20.0;
const ROW_H_THUMB: f32 = 58.0;

pub fn draw(ctx: &egui::Context, app: &mut App) {
    app.thumbs.poll(ctx);
    top_bar(ctx, app);
    if app.show_catalog {
        if let Some(cat) = &mut app.catalog {
            cat.draw(ctx);
            cat.draw_windows(ctx);
        }
        dialogs(ctx, app);
        app.splash.draw(ctx);
        return;
    }
    if app.show_library {
        library_panel(ctx, app);
    }
    if app.show_view_panel {
        view_panel(ctx, app);
    }

    // Whatever is left is the 3D view.
    let r = ctx.available_rect();
    let dpr = app.dpr;
    let w = (r.width() * dpr).round().max(1.0) as u32;
    let h = (r.height() * dpr).round().max(1.0) as u32;
    let x = (r.min.x * dpr).round() as i32;
    let y = app.window_h as i32 - (r.max.y * dpr).round() as i32;
    app.viewport3d = Viewport { x, y, width: w, height: h };

    viewport_overlay(ctx, app, r);
    if let Some(cat) = &mut app.catalog {
        cat.draw_windows(ctx);
    }
    dialogs(ctx, app);
    app.splash.draw(ctx);
}

// ---------------------------------------------------------------------------
// Top bar
// ---------------------------------------------------------------------------

fn top_bar(ctx: &egui::Context, app: &mut App) {
    egui::TopBottomPanel::top("top").show(ctx, |ui| {
        egui::menu::bar(ui, |ui| {
            ui.label(theme::section("Mesh Viewer"));
            ui.separator();
            ui.menu_button("File", |ui| {
                if ui.button("Open folder…   ⌘O").clicked() {
                    app.actions.push(Action::OpenFolderDialog);
                    ui.close_menu();
                }
                if ui.button("Open file…       O").clicked() {
                    app.actions.push(Action::OpenFileDialog);
                    ui.close_menu();
                }
                if ui.button("Open D&D catalog file…").on_hover_text("A catalog.sqlite made by tools/import_dnd.sh").clicked() {
                    app.actions.push(Action::ChooseCatalog);
                    ui.close_menu();
                }
                let idle = app.importing.is_none();
                let hint = "Figures, heroes, buildings and maps with their tags in the file. They are added to your catalog; the rest of it stays.";
                if ui.add_enabled(idle, egui::Button::new("Import D&D files…")).on_hover_text(hint).clicked() {
                    app.actions.push(Action::ImportFiles);
                    ui.close_menu();
                }
                let hint = "Every D&D source file in a folder. To import all, choose the folder that holds dnd-minis and dnd-maps.";
                if ui.add_enabled(idle, egui::Button::new("Import D&D folder…")).on_hover_text(hint).clicked() {
                    app.actions.push(Action::ImportFolder);
                    ui.close_menu();
                }
                let recent: Vec<PathBuf> = app.config.recent_libraries.clone();
                if !recent.is_empty() {
                    ui.menu_button("Recent folders", |ui| {
                        for p in recent {
                            if ui.button(p.display().to_string()).clicked() {
                                app.actions.push(Action::OpenLibrary(p));
                                ui.close_menu();
                            }
                        }
                    });
                }
                ui.separator();
                if ui
                    .add_enabled(app.library.is_some(), egui::Button::new("Rescan folder"))
                    .clicked()
                {
                    app.actions.push(Action::Refresh);
                    ui.close_menu();
                }
                if ui.button("Clear cache").on_hover_text("Thumbnails, drawn catalog pictures, and the catalog items shown in 3D").clicked() {
                    app.actions.push(Action::ClearCache);
                    ui.close_menu();
                }
            });
            ui.menu_button("View", |ui| {
                if ui.checkbox(&mut app.show_catalog, "D&D catalog   D").changed() && app.show_catalog {
                    app.actions.push(Action::OpenCatalog);
                }
                let mut animate = !app.config.no_animations;
                if ui.checkbox(&mut animate, "Animations").on_hover_text("At start-up and while 3D files are created").changed() {
                    app.config.no_animations = !animate;
                    app.config.save();
                }
                ui.menu_button("Theme", |ui| {
                    for l in &theme::LOOKS {
                        if ui.radio(l.key == look().key, l.name).on_hover_text(l.hint).clicked() {
                            theme::install(ui.ctx(), l.key);
                            app.config.theme = l.key.to_string();
                            app.config.save();
                            ui.close_menu();
                        }
                    }
                });
                ui.separator();
                ui.checkbox(&mut app.show_library, "Library panel   L");
                ui.checkbox(&mut app.show_view_panel, "View tools panel   V");
                ui.separator();
                for preset in ViewPreset::ALL {
                    if ui.button(format!("{}   {}", preset.label(), preset.key())).clicked() {
                        app.actions.push(Action::Preset(preset));
                        ui.close_menu();
                    }
                }
                if ui.button("Fit to view   F").clicked() {
                    app.actions.push(Action::Fit);
                    ui.close_menu();
                }
            });
            if ui.button("Help").clicked() {
                app.show_help = !app.show_help;
            }

            ui.separator();
            ui.selectable_value(&mut app.show_catalog, false, "3D viewer").on_hover_text("Esc or D returns from the catalog");
            if ui.selectable_value(&mut app.show_catalog, true, "🎲 D&D catalog").on_hover_text("D").changed() {
                app.actions.push(Action::OpenCatalog);
            }
            if !app.show_catalog {
                ui.separator();
                ui.toggle_value(&mut app.show_library, "📂 Library");
                ui.toggle_value(&mut app.show_view_panel, "👁 View tools");
            }
            if let Some(cat) = &mut app.catalog {
                if let Some(text) = cat.export_status() {
                    ui.spinner();
                    if ui.link(text).clicked() {
                        cat.show_export();
                    }
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // The right-hand texts are truncated to the free width (the full text shows on hover)
                // so that in a narrow window they are not drawn over the buttons on the left (#4).
                // The status message takes at most half of it while a model name is shown beside it.
                let model_text = app.loader.pending.is_some() || app.model.is_some();
                if let Some(s) = &app.status {
                    let color = if s.error { theme::BAD } else { ui.visuals().weak_text_color() };
                    let max_width = (ui.available_width() * if model_text { 0.5 } else { 1.0 }).max(0.0);
                    ui.scope(|ui| {
                        ui.set_max_width(max_width);
                        ui.add(egui::Label::new(RichText::new(&s.text).color(color)).truncate(true));
                    });
                }
                if let Some(p) = &app.loader.pending {
                    ui.spinner();
                    ui.add(
                        egui::Label::new(format!(
                            "Loading {}…",
                            app.model_name(p)
                        ))
                        .truncate(true),
                    );
                } else if let Some(m) = &app.model {
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{}  ·  {} part{}  ·  {} triangles",
                                app.model_name(&m.path),
                                m.parts.len(),
                                if m.parts.len() == 1 { "" } else { "s" },
                                group_digits(m.triangles)
                            ))
                            .strong(),
                        )
                        .truncate(true),
                    );
                }
            });
        });
    });
}

// ---------------------------------------------------------------------------
// Library panel
// ---------------------------------------------------------------------------

fn tag_chip(ui: &mut egui::Ui, tag: &str, selected: bool, suffix: &str) -> egui::Response {
    theme::chip(ui, &format!("{tag}{suffix}"), tag, selected)
}

fn library_panel(ctx: &egui::Context, app: &mut App) {
    egui::SidePanel::left("library")
        .resizable(true)
        .default_width(330.0)
        .width_range(220.0..=700.0)
        .show(ctx, |ui| {
            if app.library.is_none() {
                ui.add_space(8.0);
                ui.heading("Library");
                ui.label("Open a folder to browse every STL and 3MF file in it and its subfolders.");
                ui.add_space(6.0);
                if ui.button("📂  Open folder…").clicked() {
                    app.actions.push(Action::OpenFolderDialog);
                }
                if !app.config.recent_libraries.is_empty() {
                    ui.add_space(10.0);
                    ui.label(theme::section("Recent"));
                    for p in app.config.recent_libraries.clone() {
                        if ui.link(p.display().to_string()).clicked() {
                            app.actions.push(Action::OpenLibrary(p));
                        }
                    }
                }
                return;
            }

            library_header(ui, app);
            ui.separator();

            egui::TopBottomPanel::bottom("details")
                .resizable(true)
                .default_height(210.0)
                .height_range(120.0..=500.0)
                .show_inside(ui, |ui| {
                    egui::ScrollArea::vertical().id_source("details_scroll").show(ui, |ui| details(ui, app));
                });

            file_list(ui, app);
        });
}

fn library_header(ui: &mut egui::Ui, app: &mut App) {
    let lib = app.library.as_ref().unwrap();
    let (name, root) = (lib.display_name(), lib.root.display().to_string());
    let folders = lib.folders.clone();
    let tag_counts = lib.tag_counts();
    let total = lib.entries.len();

    ui.horizontal(|ui| {
        ui.label(theme::section(name)).on_hover_text(root);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("🔄").on_hover_text("Rescan folder").clicked() {
                app.actions.push(Action::Refresh);
            }
            if ui.small_button("Open…").on_hover_text("Open another folder (⌘O)").clicked() {
                app.actions.push(Action::OpenFolderDialog);
            }
        });
    });

    // Search box.
    ui.horizontal(|ui| {
        let edit = egui::TextEdit::singleline(&mut app.filter.text)
            .hint_text("🔍 Filter by name, folder or tag   (#tag = tags only)")
            .desired_width(ui.available_width() - 48.0);
        let resp = ui.add(edit);
        if app.focus_filter {
            resp.request_focus();
            app.focus_filter = false;
        }
        if resp.has_focus() {
            // Keep focus in the box when ↑/↓ are pressed (they step through the list instead).
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    resp.id,
                    egui::EventFilter { tab: false, horizontal_arrows: true, vertical_arrows: true, escape: false },
                )
            });
            ui.input(|i| {
                if i.key_pressed(egui::Key::ArrowDown) {
                    app.actions.push(Action::Navigate(1));
                }
                if i.key_pressed(egui::Key::ArrowUp) {
                    app.actions.push(Action::Navigate(-1));
                }
            });
        }
        if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) && app.cursor.is_none() {
            app.actions.push(Action::Navigate(1));
        }
        if ui.add_enabled(!app.filter.text.is_empty(), egui::Button::new("✖").small()).clicked() {
            app.filter.text.clear();
        }
    });

    ui.horizontal(|ui| {
        ui.label("Folder");
        let current = app.filter.folder.clone().unwrap_or_else(|| "All folders".to_string());
        egui::ComboBox::from_id_source("folder_filter")
            .selected_text(current)
            .width(ui.available_width() - 28.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.filter.folder, None, "All folders");
                for f in folders.iter().filter(|f| !f.is_empty()) {
                    ui.selectable_value(&mut app.filter.folder, Some(f.clone()), f);
                }
            });
    });

    ui.horizontal(|ui| {
        ui.toggle_value(&mut app.filter.show_stl, "STL");
        ui.toggle_value(&mut app.filter.show_3mf, "3MF");
        ui.separator();
        ui.label("Sort");
        egui::ComboBox::from_id_source("sort")
            .selected_text(app.filter.sort.label())
            .width(80.0)
            .show_ui(ui, |ui| {
                for k in SortKey::ALL {
                    ui.selectable_value(&mut app.filter.sort, k, k.label());
                }
            });
        let arrow = if app.filter.descending { "⬇" } else { "⬆" };
        if ui.small_button(arrow).on_hover_text("Reverse order").clicked() {
            app.filter.descending = !app.filter.descending;
        }
        ui.separator();
        let mut thumbs = !app.config.hide_thumbnails;
        if ui.toggle_value(&mut thumbs, "🖼").on_hover_text("Show thumbnails").changed() {
            app.config.hide_thumbnails = !thumbs;
            app.config.save();
        }
    });

    // Tag filter chips.
    if !tag_counts.is_empty() {
        egui::CollapsingHeader::new(theme::section(format!("Tags ({})", tag_counts.len())))
            .id_source("tag_filter")
            .default_open(true)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().id_source("tag_chips").max_height(90.0).show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
                        let untagged = app.filter.untagged_only;
                        if ui
                            .selectable_label(untagged, RichText::new("untagged").small().italics())
                            .clicked()
                        {
                            app.filter.untagged_only = !untagged;
                        }
                        for (tag, n) in &tag_counts {
                            let on = app.filter.tags.contains(tag);
                            let resp = tag_chip(ui, tag, on, &format!(" {n}"))
                                .on_hover_text("Click to filter. Right-click to rename or delete.");
                            if resp.clicked() {
                                if on {
                                    app.filter.tags.remove(tag);
                                } else {
                                    app.filter.tags.insert(tag.clone());
                                }
                            }
                            let tag = tag.clone();
                            resp.context_menu(|ui| {
                                if ui.button("Rename tag…").clicked() {
                                    app.tag_rename_dialog = Some(TagRenameDialog { old: tag.clone(), new: tag.clone() });
                                    ui.close_menu();
                                }
                                if ui.button("Delete tag from all models").clicked() {
                                    app.actions.push(Action::DeleteTag(tag.clone()));
                                    ui.close_menu();
                                }
                            });
                        }
                    });
                });
            });
    }

    app.refresh_filtered();
    ui.horizontal(|ui| {
        let shown = app.filtered.len();
        let text = if shown == total { format!("{total} model{}", if total == 1 { "" } else { "s" }) } else { format!("{shown} of {total} models") };
        ui.label(RichText::new(text).weak());
        let active = app.filter.tags.len() + app.filter.untagged_only as usize + app.filter.folder.is_some() as usize
            + (!app.filter.text.is_empty()) as usize
            + (!app.filter.show_stl || !app.filter.show_3mf) as usize;
        if active > 0 && ui.small_button("Clear filters").clicked() {
            let sort = (app.filter.sort, app.filter.descending);
            app.filter = Default::default();
            (app.filter.sort, app.filter.descending) = sort;
        }
        if app.selection.len() > 1 {
            ui.label(RichText::new(format!("· {} selected", app.selection.len())).weak());
        }
    });
}

struct RowInfo {
    path: PathBuf,
    name: String,
    folder: String,
    format: Format,
    size: u64,
    tags: Vec<String>,
}

/// Rows above and below the visible ones whose thumbnails are drawn ahead of time.
const THUMB_PREFETCH: usize = 12;

fn file_list(ui: &mut egui::Ui, app: &mut App) {
    let n = app.filtered.len();
    if n == 0 {
        ui.add_space(12.0);
        ui.label(RichText::new("No models match.").weak());
        return;
    }
    let show_thumbs = !app.config.hide_thumbnails;
    let row_h = if show_thumbs { ROW_H_THUMB } else { ROW_H };
    let pitch = row_h + ui.spacing().item_spacing.y;

    let mut scroll = egui::ScrollArea::vertical().id_source("file_list").auto_shrink([false, false]);
    if app.scroll_to_cursor {
        app.scroll_to_cursor = false;
        if let Some(idx) = app.cursor_index() {
            let top = idx as f32 * pitch;
            let bottom = top + pitch;
            let (off, view_h) = app.list_scroll;
            let new_off = if top < off {
                Some(top)
            } else if bottom > off + view_h {
                Some(bottom - view_h)
            } else {
                None
            };
            if let Some(o) = new_off {
                scroll = scroll.vertical_scroll_offset(o.max(0.0));
            }
        }
    }

    let modifiers = ui.input(|i| i.modifiers);
    let all_tags: Vec<String> = app.library.as_ref().unwrap().tag_counts().into_iter().map(|(t, _)| t).collect();
    let mut visible = 0..0;

    let out = scroll.show_rows(ui, row_h, n, |ui, range| {
        visible = range.clone();
        let rows: Vec<RowInfo> = {
            let lib = app.library.as_ref().unwrap();
            range
                .clone()
                .map(|i| {
                    let e = &lib.entries[app.filtered[i]];
                    RowInfo {
                        path: e.path.clone(),
                        name: e.name.clone(),
                        folder: e.folder.clone(),
                        format: e.format,
                        size: e.size,
                        tags: lib.tags_of(e).map(|t| t.iter().cloned().collect()).unwrap_or_default(),
                    }
                })
                .collect()
        };
        for row in rows {
            let selected = app.selection.contains(&row.path);
            let is_current = app.model.as_ref().map(|m| m.path == row.path).unwrap_or(false)
                || app.loader.pending.as_ref() == Some(&row.path);
            let thumb = if show_thumbs { Some(app.thumbs.get(&row.path)) } else { None };
            let resp = list_row(ui, &row, row_h, selected, is_current, thumb);
            let tip = format!(
                "{}\n{} · {}",
                if row.folder.is_empty() { row.name.clone() } else { format!("{}/{}", row.folder, row.name) },
                row.format.label(),
                format_size(row.size)
            );
            let big = match app.thumbs.get(&row.path) {
                Some(Thumb::Ready(t)) if show_thumbs => Some(t.id()),
                _ => None,
            };
            let resp = resp.on_hover_ui(|ui| {
                if let Some(id) = big {
                    ui.image((id, egui::vec2(THUMB_PX as f32, THUMB_PX as f32)));
                }
                ui.label(tip);
            });
            if resp.clicked() {
                if modifiers.command {
                    app.toggle_select(&row.path);
                } else if modifiers.shift {
                    app.select_range_to(&row.path);
                } else {
                    app.select_single(&row.path);
                    app.actions.push(Action::Load(row.path.clone()));
                }
            }
            if resp.secondary_clicked() && !selected {
                app.select_single(&row.path);
            }
            let path = row.path.clone();
            resp.context_menu(|ui| row_menu(ui, app, &path, &all_tags));
        }
    });
    app.list_scroll = (out.state.offset.y, out.inner_rect.height());

    // Ask for thumbnails: visible rows first, then a few rows either side.
    if show_thumbs {
        let lib = app.library.as_ref().unwrap();
        let lo = visible.start.saturating_sub(THUMB_PREFETCH);
        let hi = (visible.end + THUMB_PREFETCH).min(n);
        let order = visible.clone().chain(visible.end..hi).chain((lo..visible.start).rev());
        let wanted: Vec<_> = order
            .map(|i| {
                let e = &lib.entries[app.filtered[i]];
                (e.path.clone(), e.size, e.modified)
            })
            .collect();
        app.thumbs.want(&wanted);
    }
}

fn list_row(
    ui: &mut egui::Ui,
    row: &RowInfo,
    row_h: f32,
    selected: bool,
    is_current: bool,
    thumb: Option<Option<&Thumb>>,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), row_h), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return resp;
    }
    let visuals = ui.visuals();
    let painter = ui.painter();
    if selected {
        painter.rect_filled(rect, 3.0, visuals.selection.bg_fill);
    } else if resp.hovered() {
        painter.rect_filled(rect, 3.0, visuals.widgets.hovered.weak_bg_fill);
    }
    let text_color = if selected { visuals.selection.stroke.color } else { visuals.text_color() };
    let weak = visuals.weak_text_color();
    let font = egui::FontId::proportional(15.0);
    let small = egui::FontId::proportional(12.5);
    let current_color = look().gold;

    let Some(thumb) = thumb else {
        // Compact row: name, dim folder, tag pills on the right.
        let mut right = rect.right() - 4.0;
        for tag in row.tags.iter().rev() {
            let galley = painter.layout_no_wrap(tag.clone(), small.clone(), look().bright);
            let w = galley.size().x + 10.0;
            if right - w < rect.left() + 90.0 {
                let more = painter.layout_no_wrap("…".into(), small.clone(), weak);
                painter.galley(egui::pos2(right - more.size().x, rect.center().y - more.size().y / 2.0), more, weak);
                right -= 14.0;
                break;
            }
            let pill = egui::Rect::from_min_size(egui::pos2(right - w, rect.center().y - 7.5), egui::vec2(w, 15.0));
            painter.rect_filled(pill, 7.5, tag_color(tag));
            painter.galley(egui::pos2(pill.left() + 5.0, pill.center().y - galley.size().y / 2.0), galley, look().bright);
            right = pill.left() - 3.0;
        }
        let mut x = rect.left() + 4.0;
        if is_current {
            painter.circle_filled(egui::pos2(x + 3.0, rect.center().y), 3.0, current_color);
        }
        x += 11.0;
        let clip = egui::Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(right - 2.0, rect.bottom()));
        let painter = painter.with_clip_rect(clip);
        let name = painter.layout_no_wrap(row.name.clone(), font, text_color);
        let name_w = name.size().x;
        painter.galley(egui::pos2(x, rect.center().y - name.size().y / 2.0), name, text_color);
        if !row.folder.is_empty() {
            let folder = painter.layout_no_wrap(format!("  {}", row.folder), small, weak);
            painter.galley(egui::pos2(x + name_w, rect.center().y - folder.size().y / 2.0), folder, weak);
        }
        return resp;
    };

    // Tall row: thumbnail, then name / folder and size / tags on three lines.
    if is_current {
        let bar = egui::Rect::from_min_size(rect.left_top() + egui::vec2(0.0, 3.0), egui::vec2(3.0, rect.height() - 6.0));
        painter.rect_filled(bar, 1.5, current_color);
    }
    let side = rect.height() - 6.0;
    let tr = egui::Rect::from_min_size(egui::pos2(rect.left() + 6.0, rect.top() + 3.0), egui::vec2(side, side));
    painter.rect_filled(tr, 4.0, theme::look().tile);
    match thumb {
        Some(Thumb::Ready(tex)) => {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            painter.image(tex.id(), tr.shrink(1.0), uv, Color32::WHITE);
        }
        Some(Thumb::Failed) => {
            painter.text(tr.center(), egui::Align2::CENTER_CENTER, "⚠", egui::FontId::proportional(18.0), weak);
        }
        None => {
            painter.text(tr.center(), egui::Align2::CENTER_CENTER, row.format.label(), small.clone(), weak);
        }
    }

    let x = tr.right() + 8.0;
    let clip = egui::Rect::from_min_max(egui::pos2(x, rect.top()), egui::pos2(rect.right() - 4.0, rect.bottom()));
    let painter = painter.with_clip_rect(clip);
    let top = rect.top();
    painter.text(egui::pos2(x, top + 13.0), egui::Align2::LEFT_CENTER, &row.name, font, text_color);
    let info = if row.folder.is_empty() {
        format!("{} · {}", row.format.label(), format_size(row.size))
    } else {
        format!("{} · {} · {}", row.folder, row.format.label(), format_size(row.size))
    };
    painter.text(egui::pos2(x, top + 29.0), egui::Align2::LEFT_CENTER, info, small.clone(), weak);
    let mut px = x;
    let cy = top + 45.0;
    for tag in &row.tags {
        let galley = painter.layout_no_wrap(tag.clone(), small.clone(), look().bright);
        let w = galley.size().x + 10.0;
        if px + w > clip.right() {
            painter.text(egui::pos2(px, cy), egui::Align2::LEFT_CENTER, "…", small.clone(), weak);
            break;
        }
        let pill = egui::Rect::from_min_size(egui::pos2(px, cy - 7.5), egui::vec2(w, 15.0));
        painter.rect_filled(pill, 7.5, tag_color(tag));
        painter.galley(egui::pos2(pill.left() + 5.0, pill.center().y - galley.size().y / 2.0), galley, look().bright);
        px = pill.right() + 3.0;
    }
    resp
}

fn row_menu(ui: &mut egui::Ui, app: &mut App, path: &PathBuf, all_tags: &[String]) {
    let paths: Vec<PathBuf> = app.selection.iter().cloned().collect();
    let n = paths.len();
    if n == 1 && ui.button("Open").clicked() {
        app.actions.push(Action::Load(path.clone()));
        ui.close_menu();
    }
    if ui.button(if n > 1 { format!("Move {n} files to…") } else { "Move to…".into() }).clicked() {
        app.move_dialog = Some(MoveDialog::new(paths.clone()));
        ui.close_menu();
    }
    if n == 1 && ui.button("Rename…").clicked() {
        app.rename_dialog = Some(RenameDialog::new(path));
        ui.close_menu();
    }
    ui.separator();
    ui.menu_button("Add tag", |ui| {
        ui.horizontal(|ui| {
            let resp = ui.add(egui::TextEdit::singleline(&mut app.tag_input).hint_text("new tag").desired_width(120.0));
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            if (ui.button("Add").clicked() || enter) && !app.tag_input.trim().is_empty() {
                app.actions.push(Action::AddTag(paths.clone(), std::mem::take(&mut app.tag_input)));
                ui.close_menu();
            }
        });
        if !all_tags.is_empty() {
            ui.separator();
            for t in all_tags {
                if ui.button(t).clicked() {
                    app.actions.push(Action::AddTag(paths.clone(), t.clone()));
                    ui.close_menu();
                }
            }
        }
    });
    let current: BTreeSet<String> = {
        let lib = app.library.as_ref().unwrap();
        paths
            .iter()
            .filter_map(|p| lib.entry(p))
            .filter_map(|e| lib.tags_of(e))
            .flat_map(|t| t.iter().cloned())
            .collect()
    };
    ui.add_enabled_ui(!current.is_empty(), |ui| {
        ui.menu_button("Remove tag", |ui| {
            for t in &current {
                if ui.button(t).clicked() {
                    app.actions.push(Action::RemoveTag(paths.clone(), t.clone()));
                    ui.close_menu();
                }
            }
        });
    });
    ui.separator();
    if ui.button(reveal_label()).clicked() {
        app.actions.push(Action::Reveal(path.clone()));
        ui.close_menu();
    }
    if ui.button("Copy path").clicked() {
        let text = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n");
        app.actions.push(Action::CopyText(text));
        ui.close_menu();
    }
}

fn reveal_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "Show in Finder"
    } else if cfg!(target_os = "windows") {
        "Show in Explorer"
    } else {
        "Show in file manager"
    }
}

fn details(ui: &mut egui::Ui, app: &mut App) {
    let paths: Vec<PathBuf> = app.selection.iter().cloned().collect();
    if paths.is_empty() {
        ui.label(RichText::new("Select a model to see its details and tags.").weak());
        ui.add_space(4.0);
        ui.label(
            RichText::new("↑/↓ step through the list · ⌘/Ctrl-click, Shift-click select several · right-click for actions · ⌘F filter")
                .weak()
                .small(),
        );
        return;
    }
    let lib = app.library.as_ref().unwrap();

    if paths.len() == 1 {
        let Some(e) = lib.entry(&paths[0]) else { return };
        if let Some(Thumb::Ready(t)) = app.thumbs.get(&e.path) {
            ui.image((t.id(), egui::vec2(112.0, 112.0)));
        }
        ui.label(RichText::new(&e.name).strong().size(15.0));
        ui.label(
            RichText::new(format!(
                "{} · {} · {} · modified {}",
                if e.folder.is_empty() { "(top level)" } else { &e.folder },
                e.format.label(),
                format_size(e.size),
                format_age(e.modified)
            ))
            .weak(),
        );
        if let Some(m) = app.model.as_ref().filter(|m| m.path == e.path) {
            let s = m.size();
            ui.label(format!(
                "{} parts ({} transparent) · {} triangles",
                m.parts.len(),
                m.transparent_count(),
                group_digits(m.triangles)
            ));
            ui.label(format!("Size: {} × {} × {} mm", fmt_len(s.x), fmt_len(s.y), fmt_len(s.z)));
        }
    } else {
        ui.label(RichText::new(format!("{} models selected", paths.len())).strong().size(15.0));
        let total: u64 = paths.iter().filter_map(|p| lib.entry(p)).map(|e| e.size).sum();
        ui.label(RichText::new(format!("{} in total", format_size(total))).weak());
    }

    // Tags across the selection: (tag, how many selected files carry it).
    let mut tag_n: Vec<(String, usize)> = Vec::new();
    for p in &paths {
        if let Some(tags) = lib.entry(p).and_then(|e| lib.tags_of(e)) {
            for t in tags {
                match tag_n.iter_mut().find(|(x, _)| x == t) {
                    Some((_, n)) => *n += 1,
                    None => tag_n.push((t.clone(), 1)),
                }
            }
        }
    }
    tag_n.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    let all_tags: Vec<String> = lib.tag_counts().into_iter().map(|(t, _)| t).collect();

    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
        ui.label("🏷");
        if tag_n.is_empty() {
            ui.label(RichText::new("no tags").weak().italics());
        }
        for (t, n) in &tag_n {
            let suffix = if paths.len() > 1 { format!(" {n}/{}  ✖", paths.len()) } else { "  ✖".into() };
            if tag_chip(ui, t, true, &suffix).on_hover_text("Remove this tag").clicked() {
                app.actions.push(Action::RemoveTag(paths.clone(), t.clone()));
            }
        }
    });

    ui.horizontal(|ui| {
        let resp = ui.add(
            egui::TextEdit::singleline(&mut app.tag_input)
                .hint_text("add tag…")
                .desired_width(ui.available_width() - 50.0),
        );
        let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if (ui.button("Add").clicked() || enter) && !app.tag_input.trim().is_empty() {
            app.actions.push(Action::AddTag(paths.clone(), std::mem::take(&mut app.tag_input)));
            if enter {
                resp.request_focus();
            }
        }
    });
    // Suggestions: existing tags that match what is typed and are not on every selected file.
    let typed = app.tag_input.trim().to_lowercase();
    let suggestions: Vec<&String> = all_tags
        .iter()
        .filter(|t| typed.is_empty() || t.to_lowercase().contains(&typed))
        .filter(|t| !tag_n.iter().any(|(x, n)| x == *t && *n == paths.len()))
        .take(12)
        .collect();
    if !suggestions.is_empty() {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 4.0);
            for t in suggestions {
                if tag_chip(ui, t, false, " +").on_hover_text("Add this tag").clicked() {
                    app.actions.push(Action::AddTag(paths.clone(), t.clone()));
                    app.tag_input.clear();
                }
            }
        });
    }

    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button("Move to…").clicked() {
            app.move_dialog = Some(MoveDialog::new(paths.clone()));
        }
        if paths.len() == 1 {
            if ui.button("Rename…").clicked() {
                app.rename_dialog = Some(RenameDialog::new(&paths[0]));
            }
            if ui.button(reveal_label()).clicked() {
                app.actions.push(Action::Reveal(paths[0].clone()));
            }
        }
        if ui.button("Copy path").clicked() {
            let text = paths.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join("\n");
            app.actions.push(Action::CopyText(text));
        }
    });
}

// ---------------------------------------------------------------------------
// View tools panel
// ---------------------------------------------------------------------------

fn view_panel(ctx: &egui::Context, app: &mut App) {
    egui::SidePanel::right("view_tools")
        .resizable(true)
        .default_width(280.0)
        .width_range(220.0..=500.0)
        .show(ctx, |ui| {
            egui::ScrollArea::vertical().id_source("view_scroll").show(ui, |ui| {
                if let (Some((path, name, _)), Some(cat), Some(model)) = (&app.figure, &mut app.catalog, &app.model) {
                    if *path == model.path {
                        if let Some(preset) = cat.viewed_sheet(ui, name) {
                            app.actions.push(Action::Preset(preset));
                        }
                    }
                }
                camera_section(ui, app);
                display_section(ui, app);
                transparency_section(ui, app);
                parts_section(ui, app);
            });
        });
}

fn camera_section(ui: &mut egui::Ui, app: &mut App) {
    egui::CollapsingHeader::new(theme::section("Camera")).default_open(true).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for preset in ViewPreset::ALL {
                if ui.button(preset.label()).on_hover_text(format!("Key {}", preset.key())).clicked() {
                    app.actions.push(Action::Preset(preset));
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.button("⛶ Fit").on_hover_text("Frame the visible parts (F)").clicked() {
                app.actions.push(Action::Fit);
            }
            ui.checkbox(&mut app.orbit.ortho, "Orthographic").on_hover_text("P");
        });
        ui.add_enabled(
            !app.orbit.ortho,
            egui::Slider::new(&mut app.orbit.fov_deg, 10.0..=90.0).text("Field of view").suffix("°"),
        );
        ui.checkbox(&mut app.settings.keep_orientation, "Keep view direction when switching models");
        ui.label(
            RichText::new("Left drag: rotate · Right/middle or Shift+drag: pan · Scroll: zoom at cursor")
                .weak()
                .small(),
        );
    });
}

fn display_section(ui: &mut egui::Ui, app: &mut App) {
    egui::CollapsingHeader::new(theme::section("Display")).default_open(true).show(ui, |ui| {
        ui.horizontal(|ui| {
            for mode in [RenderMode::Shaded, RenderMode::ShadedEdges, RenderMode::Wireframe] {
                ui.selectable_value(&mut app.settings.render_mode, mode, mode.label());
            }
        })
        .response
        .on_hover_text("W cycles through these");
        ui.horizontal(|ui| {
            let step = app.overlays.as_ref().map(|o| format!(" ({} mm)", fmt_len(o.grid_step))).unwrap_or_default();
            ui.checkbox(&mut app.settings.show_grid, format!("Grid{step}")).on_hover_text("G");
            ui.checkbox(&mut app.settings.show_axes, "Axes").on_hover_text("A");
            ui.checkbox(&mut app.settings.show_bbox, "Size box").on_hover_text("X");
        });
        ui.horizontal(|ui| {
            ui.label("Background");
            let [r, g, b] = app.settings.background;
            let mut c = Color32::from_rgb(r, g, b);
            if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::Opaque).changed() {
                app.settings.background = [c.r(), c.g(), c.b()];
                app.overlays_dirty = true;
            }
            for (label, rgb) in [("Dark", crate::view::DARK_BACKGROUND), ("Gray", [110, 113, 120]), ("Light", [217, 219, 224]), ("White", [255, 255, 255])] {
                if ui.small_button(label).clicked() {
                    app.settings.background = rgb;
                    app.overlays_dirty = true;
                }
            }
        });
        ui.add(egui::Slider::new(&mut app.settings.light, 0.0..=5.0).text("Light"));
        ui.add(egui::Slider::new(&mut app.settings.ambient, 0.0..=1.5).text("Ambient"));
    });
}

fn transparency_section(ui: &mut egui::Ui, app: &mut App) {
    egui::CollapsingHeader::new(theme::section("Transparency & layout")).default_open(true).show(ui, |ui| {
        let mut dirty = false;
        ui.horizontal(|ui| {
            dirty |= ui.checkbox(&mut app.settings.xray, "X-ray").on_hover_text("See through every part (T)").changed();
            dirty |= ui
                .add(
                    egui::Slider::new(&mut app.settings.xray_alpha, 0.02..=1.0)
                        .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                        .text("opacity"),
                )
                .changed();
        });
        if dirty {
            if !app.settings.xray && ui.ctx().input(|i| i.pointer.any_down()) {
                // Dragging the slider turns X-ray on: that is what the user wants to see.
                app.settings.xray = true;
            }
            if let Some(m) = &mut app.model {
                m.materials_dirty = true;
            }
        }
        ui.horizontal(|ui| {
            ui.label("Show");
            let before = app.settings.visibility;
            for v in [Visibility::All, Visibility::TransparentOnly, Visibility::OpaqueOnly] {
                ui.selectable_value(&mut app.settings.visibility, v, v.label());
            }
            if before != app.settings.visibility {
                app.overlays_dirty = true;
            }
        });
        let resp = ui.add(
            egui::Slider::new(&mut app.settings.explode, 0.0..=3.0)
                .text("Explode")
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
        )
        .on_hover_text("Push parts away from the model center");
        if resp.changed() {
            app.transforms_dirty = true;
        }
    });
}

fn parts_section(ui: &mut egui::Ui, app: &mut App) {
    let Some(model) = app.model.as_mut() else {
        return;
    };
    let mut materials = false;
    let mut transforms = false;
    let mut overlays = false;
    let unit = (model.size().magnitude() / 200.0).max(0.001);

    egui::CollapsingHeader::new(theme::section(format!("Parts ({})", model.parts.len())))
        .default_open(true)
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("Show all").clicked() {
                    model.parts.iter_mut().for_each(|p| p.visible = true);
                    overlays = true;
                }
                if ui.small_button("Hide all").clicked() {
                    model.parts.iter_mut().for_each(|p| p.visible = false);
                    overlays = true;
                }
                if ui.small_button("Reset colors").clicked() {
                    model.parts.iter_mut().for_each(|p| p.color = p.file_color);
                    materials = true;
                }
                if ui.small_button("Reset positions").clicked() {
                    model.parts.iter_mut().for_each(|p| p.offset = Vec3::new(0.0, 0.0, 0.0));
                    app.settings.explode = 0.0;
                    transforms = true;
                }
            });
            ui.label(RichText::new("Open a part for opacity, color and position").weak().small());

            let mut solo: Option<usize> = None;
            let settings = &app.settings;
            for (i, part) in model.parts.iter_mut().enumerate() {
                let id = ui.make_persistent_id(("part", i));
                egui::collapsing_header::CollapsingState::load_with_default_open(ui.ctx(), id, false)
                    .show_header(ui, |ui| {
                        overlays |= ui.checkbox(&mut part.visible, "").on_hover_text("Show / hide").changed();
                        let [r, g, b, _] = part.color;
                        let mut c = Color32::from_rgb(r, g, b);
                        if egui::color_picker::color_edit_button_srgba(ui, &mut c, egui::color_picker::Alpha::Opaque)
                            .changed()
                        {
                            part.color = [c.r(), c.g(), c.b(), part.color[3]];
                            materials = true;
                        }
                        let shown = is_shown(part, settings);
                        let mut text = RichText::new(&part.name);
                        if !shown {
                            text = text.weak();
                        }
                        let label = if part.color[3] < 255 {
                            format!("{:.0}%", part.color[3] as f32 / 2.55)
                        } else {
                            String::new()
                        };
                        ui.add(egui::Label::new(text).truncate(true)).on_hover_text(format!(
                            "{}\n{} triangles",
                            part.name,
                            group_digits(part.triangles)
                        ));
                        if !label.is_empty() {
                            ui.label(RichText::new(label).weak().small());
                        }
                    })
                    .body(|ui| {
                        let mut opacity = part.color[3] as f32 / 255.0;
                        if ui
                            .add(
                                egui::Slider::new(&mut opacity, 0.0..=1.0)
                                    .text("Opacity")
                                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                            )
                            .changed()
                        {
                            part.color[3] = (opacity * 255.0).round() as u8;
                            materials = true;
                            overlays = true;
                        }
                        ui.horizontal(|ui| {
                            ui.label("Move");
                            for (axis, v) in [("X", &mut part.offset.x), ("Y", &mut part.offset.y), ("Z", &mut part.offset.z)] {
                                transforms |= ui
                                    .add(egui::DragValue::new(v).speed(unit).prefix(format!("{axis} ")).max_decimals(2))
                                    .changed();
                            }
                        });
                        ui.horizontal(|ui| {
                            if ui.small_button("Solo").on_hover_text("Hide every other part").clicked() {
                                solo = Some(i);
                            }
                            if ui.small_button("Reset").clicked() {
                                part.color = part.file_color;
                                part.offset = Vec3::new(0.0, 0.0, 0.0);
                                materials = true;
                                transforms = true;
                            }
                        });
                    });
            }
            if let Some(i) = solo {
                for (j, p) in model.parts.iter_mut().enumerate() {
                    p.visible = i == j;
                }
                overlays = true;
            }
        });

    if materials {
        model.materials_dirty = true;
    }
    app.transforms_dirty |= transforms;
    app.overlays_dirty |= overlays | transforms;
}

// ---------------------------------------------------------------------------
// Over the 3D view
// ---------------------------------------------------------------------------

fn viewport_overlay(ctx: &egui::Context, app: &App, rect: egui::Rect) {
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("viewport_overlay")));
    let painter = painter.with_clip_rect(rect);
    let dark = app.settings.is_dark();
    let text = if dark { Color32::from_gray(200) } else { Color32::from_gray(40) };

    if app.model.is_none() {
        let msg = if let Some(err) = &app.load_error {
            format!("Could not open this file:\n{err}")
        } else if app.loader.pending.is_some() {
            "Loading…".to_string()
        } else if app.library.is_some() {
            "Pick a model in the library on the left.".to_string()
        } else {
            "Open a folder of models (⌘O) or a single file (O).".to_string()
        };
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, msg, egui::FontId::proportional(16.0), text);
        return;
    }

    let model = app.model.as_ref().unwrap();
    let cam = &app.camera;
    let to_screen = |p: Vec3| -> Option<egui::Pos2> {
        if (p - *cam.position()).dot(cam.view_direction()) <= 0.0 {
            return None;
        }
        let px = cam.pixel_at_position(p);
        let pos = egui::pos2(px.x / app.dpr, (app.window_h as f32 - px.y) / app.dpr);
        rect.contains(pos).then_some(pos)
    };

    if app.settings.show_bbox {
        let (min, max) = model.visible_bounds(&app.settings);
        let s = max - min;
        let color = if dark { Color32::from_rgb(255, 200, 60) } else { Color32::from_rgb(180, 80, 0) };
        let labels = [
            (vec3((min.x + max.x) * 0.5, min.y, min.z), format!("X {} mm", fmt_len(s.x))),
            (vec3(max.x, (min.y + max.y) * 0.5, min.z), format!("Y {} mm", fmt_len(s.y))),
            (vec3(max.x, min.y, (min.z + max.z) * 0.5), format!("Z {} mm", fmt_len(s.z))),
        ];
        for (p, t) in labels {
            if let Some(pos) = to_screen(p) {
                label_box(&painter, pos, &t, color, dark);
            }
        }
    }
    if app.settings.show_axes {
        if let Some(ov) = &app.overlays {
            let l = ov.axis_length * 1.08;
            for (p, t, c) in [
                (vec3(l, 0.0, 0.0), "X", Color32::from_rgb(230, 70, 70)),
                (vec3(0.0, l, 0.0), "Y", Color32::from_rgb(70, 200, 70)),
                (vec3(0.0, 0.0, l), "Z", Color32::from_rgb(80, 130, 255)),
            ] {
                if let Some(pos) = to_screen(p) {
                    painter.text(pos, egui::Align2::CENTER_CENTER, t, egui::FontId::proportional(14.0), c);
                }
            }
        }
    }

    // Small corner hint with the current view state.
    let mut bits = vec![app.settings.render_mode.label().to_string()];
    if app.settings.xray {
        bits.push(format!("X-ray {:.0}%", app.settings.xray_alpha * 100.0));
    }
    if app.orbit.ortho {
        bits.push("Ortho".into());
    }
    if app.settings.visibility != Visibility::All {
        bits.push(app.settings.visibility.label().into());
    }
    let hidden = model.parts.iter().filter(|p| !p.visible).count();
    if hidden > 0 {
        bits.push(format!("{hidden} hidden"));
    }
    painter.text(
        rect.left_bottom() + egui::vec2(8.0, -8.0),
        egui::Align2::LEFT_BOTTOM,
        bits.join("  ·  "),
        egui::FontId::proportional(12.0),
        text.gamma_multiply(0.7),
    );
}

fn label_box(painter: &egui::Painter, pos: egui::Pos2, text: &str, color: Color32, dark: bool) {
    let galley = painter.layout_no_wrap(text.to_string(), egui::FontId::proportional(12.0), color);
    let r = egui::Rect::from_center_size(pos, galley.size() + egui::vec2(8.0, 4.0));
    let bg = if dark { Color32::from_black_alpha(170) } else { Color32::from_white_alpha(200) };
    painter.rect_filled(r, 3.0, bg);
    painter.galley(r.min + egui::vec2(4.0, 2.0), galley, color);
}

// ---------------------------------------------------------------------------
// Dialogs
// ---------------------------------------------------------------------------

fn dialogs(ctx: &egui::Context, app: &mut App) {
    move_dialog(ctx, app);
    rename_dialog(ctx, app);
    tag_rename_dialog(ctx, app);
    help_window(ctx, app);
}

fn move_dialog(ctx: &egui::Context, app: &mut App) {
    let Some(dlg) = app.move_dialog.as_mut() else { return };
    let Some(lib) = app.library.as_ref() else {
        app.move_dialog = None;
        return;
    };
    let mut open = true;
    let mut close = false;
    let n = dlg.paths.len();
    let current_folders: BTreeSet<String> = dlg
        .paths
        .iter()
        .filter_map(|p| lib.entry(p))
        .map(|e| e.folder.clone())
        .collect();

    egui::Window::new(if n == 1 { "Move file".to_string() } else { format!("Move {n} files") })
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .default_width(380.0)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.label("Click a folder to move the selection there. Files are never overwritten.");
            ui.add(egui::TextEdit::singleline(&mut dlg.filter).hint_text("🔍 filter folders").desired_width(f32::INFINITY));
            let f = dlg.filter.to_lowercase();
            egui::ScrollArea::vertical().max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
                for folder in lib.folders.iter().filter(|x| f.is_empty() || x.to_lowercase().contains(&f)) {
                    let label = if folder.is_empty() { format!("{} (top level)", lib.display_name()) } else { folder.clone() };
                    let here = current_folders.len() == 1 && current_folders.contains(folder);
                    let resp = ui.add_enabled(!here, egui::SelectableLabel::new(false, format!("📁 {label}")));
                    if resp.clicked() {
                        app.actions.push(Action::MoveTo(dlg.paths.clone(), lib.abs_path(folder)));
                        close = true;
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                ui.label("New folder");
                let resp = ui.add(
                    egui::TextEdit::singleline(&mut dlg.new_folder)
                        .hint_text("name, or sub/name")
                        .desired_width(ui.available_width() - 110.0),
                );
                let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (ui.button("Create & move").clicked() || enter) && !dlg.new_folder.trim().is_empty() {
                    app.actions.push(Action::CreateFolderAndMove(dlg.paths.clone(), dlg.new_folder.trim().to_string()));
                    close = true;
                }
            });
            ui.label(RichText::new("New folders are created at the top level of the library.").weak().small());
            ui.horizontal(|ui| {
                if ui.button("Other location…").clicked() {
                    app.actions.push(Action::MoveToChosen(dlg.paths.clone()));
                    close = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
    if !open || close {
        app.move_dialog = None;
    }
}

fn rename_dialog(ctx: &egui::Context, app: &mut App) {
    let Some(dlg) = app.rename_dialog.as_mut() else { return };
    let mut open = true;
    let mut close = false;
    egui::Window::new("Rename")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.label(format!(
                "Rename {}",
                dlg.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
            ));
            let resp = ui.add(egui::TextEdit::singleline(&mut dlg.name).desired_width(300.0));
            if !dlg.focused {
                resp.request_focus();
                dlg.focused = true;
            }
            ui.label(RichText::new("The extension is kept if you leave it out.").weak().small());
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.horizontal(|ui| {
                if ui.button("Rename").clicked() || enter {
                    app.actions.push(Action::Rename(dlg.path.clone(), dlg.name.clone()));
                    close = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
    if !open || close {
        app.rename_dialog = None;
    }
}

fn tag_rename_dialog(ctx: &egui::Context, app: &mut App) {
    let Some(dlg) = app.tag_rename_dialog.as_mut() else { return };
    let mut open = true;
    let mut close = false;
    egui::Window::new("Rename tag")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .show(ctx, |ui| {
            ui.label(format!("Rename the tag \"{}\" on every model", dlg.old));
            let resp = ui.add(egui::TextEdit::singleline(&mut dlg.new).desired_width(240.0));
            let enter = resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.horizontal(|ui| {
                let valid = crate::library::clean_tag(&dlg.new).is_some();
                if ui.add_enabled(valid, egui::Button::new("Rename")).clicked() || (enter && valid) {
                    app.actions.push(Action::RenameTag(dlg.old.clone(), dlg.new.clone()));
                    close = true;
                }
                if ui.button("Cancel").clicked() {
                    close = true;
                }
            });
        });
    if !open || close {
        app.tag_rename_dialog = None;
    }
}

fn help_window(ctx: &egui::Context, app: &mut App) {
    if !app.show_help {
        return;
    }
    let mut open = true;
    egui::Window::new("Keyboard and mouse").open(&mut open).resizable(false).show(ctx, |ui| {
        egui::Grid::new("help").striped(true).show(ui, |ui| {
            for (k, v) in [
                ("Left drag", "Rotate"),
                ("Right / middle drag, Shift+drag", "Pan"),
                ("Scroll", "Zoom toward the cursor"),
                ("↑ / ↓  (or K / J)", "Previous / next model in the list"),
                ("← / →", "Turn the model 15°"),
                ("F", "Fit visible parts"),
                ("0 – 6", "Iso, front, back, left, right, top, bottom"),
                ("P", "Perspective / orthographic"),
                ("T", "X-ray on/off"),
                ("W", "Shaded / edges / wireframe"),
                ("H", "All / transparent only / opaque only"),
                ("G / A / X", "Grid / axes / size box"),
                ("B", "Dark / light background"),
                ("L / V", "Library / view tools panel"),
                ("Double-click in the catalog", "Show that item in the 3D viewer"),
                ("D", "D&D catalog / back to the 3D viewer"),
                ("Esc", "Close a dialog, or leave the catalog"),
                ("⌘O / O", "Open folder / open file"),
                ("⌘F", "Filter the library"),
                ("⌘A", "Select every listed model"),
                ("⌘/Ctrl-click, Shift-click", "Add to selection / select a range"),
            ] {
                ui.label(RichText::new(k).strong());
                ui.label(v);
                ui.end_row();
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("Tags are saved in {} inside the library folder.", crate::library::TAG_FILE))
                .weak()
                .small(),
        );
    });
    if !open {
        app.show_help = false;
    }
}

// ---------------------------------------------------------------------------

pub fn fmt_len(v: f32) -> String {
    let a = v.abs();
    if a >= 100.0 {
        format!("{v:.1}")
    } else if a >= 1.0 {
        format!("{v:.2}")
    } else {
        format!("{v:.3}")
    }
}

pub fn group_digits(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}
