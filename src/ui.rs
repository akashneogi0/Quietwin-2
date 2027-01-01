use crate::icons::{app_badge_color, app_monogram, load_exe_icon_rgba};
use crate::models::{BackgroundApp, SafetyTier, StateStore};
use crate::scanner::scan_background_apps;
use crate::snapshot::{load_state, restore_all, restore_app, save_state, state_file_path, suppress_app};
use chrono::Local;
use eframe::egui::{self, Align, Color32, Frame, Layout, Margin, RichText, Rounding, Stroke, Vec2};
use std::collections::{HashMap, HashSet};

#[derive(PartialEq, Eq, Clone, Copy)]
enum NavPage {
    Apps,
    Snapshots,
    Guardrails,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum FilterTab {
    All,
    Running,
    Disabled,
    Pinned,
    Protected,
}

struct Palette {
    canvas: Color32,
    surface: Color32,
    surface_alt: Color32,
    surface_hover: Color32,
    border: Color32,
    text: Color32,
    text_muted: Color32,
    text_subtle: Color32,
    accent: Color32,
    danger: Color32,
    success: Color32,
    success_bg: Color32,
    success_border: Color32,
    nav_active_bg: Color32,
    nav_active_text: Color32,
}

impl Palette {
    fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                canvas: Color32::from_rgb(13, 17, 23),         // #0D1117
                surface: Color32::from_rgb(22, 27, 34),        // #161B22
                surface_alt: Color32::from_rgb(18, 22, 29),
                surface_hover: Color32::from_rgb(30, 36, 46),
                border: Color32::from_rgb(42, 49, 60),
                text: Color32::from_rgb(241, 245, 249),        // slate-100
                text_muted: Color32::from_rgb(148, 163, 184),  // slate-400
                text_subtle: Color32::from_rgb(100, 116, 139), // slate-500
                accent: Color32::from_rgb(198, 86, 38),        // terracotta
                danger: Color32::from_rgb(220, 38, 38),        // red-600
                success: Color32::from_rgb(74, 222, 128),      // emerald-400
                success_bg: Color32::from_rgb(16, 42, 28),
                success_border: Color32::from_rgb(34, 110, 68),
                nav_active_bg: Color32::from_rgb(241, 245, 249),
                nav_active_text: Color32::from_rgb(15, 23, 42),
            }
        } else {
            Self {
                canvas: Color32::from_rgb(246, 247, 249),      // #F6F7F9
                surface: Color32::from_rgb(255, 255, 255),     // #FFFFFF
                surface_alt: Color32::from_rgb(248, 250, 252), // slate-50
                surface_hover: Color32::from_rgb(241, 245, 249),
                border: Color32::from_rgb(226, 232, 240),      // slate-200
                text: Color32::from_rgb(15, 23, 42),           // slate-900
                text_muted: Color32::from_rgb(71, 85, 105),    // slate-600
                text_subtle: Color32::from_rgb(100, 116, 139), // slate-500
                accent: Color32::from_rgb(180, 76, 30),        // #B44C1E
                danger: Color32::from_rgb(220, 38, 38),        // red-600
                success: Color32::from_rgb(21, 128, 61),       // emerald-700
                success_bg: Color32::from_rgb(236, 253, 245),
                success_border: Color32::from_rgb(167, 243, 208),
                nav_active_bg: Color32::from_rgb(15, 23, 42),
                nav_active_text: Color32::from_rgb(255, 255, 255),
            }
        }
    }
}

fn format_ram(mb: u64) -> String {
    if mb >= 1024 {
        format!("{:.2} GB", mb as f64 / 1024.0)
    } else {
        format!("{mb} MB")
    }
}

fn apply_egui_theme(ctx: &egui::Context, dark: bool) {
    let p = Palette::for_mode(dark);
    let mut visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };

    visuals.panel_fill = p.canvas;
    visuals.window_fill = p.surface;
    visuals.extreme_bg_color = p.surface;
    visuals.faint_bg_color = p.surface_alt;
    visuals.override_text_color = Some(p.text);
    visuals.window_rounding = Rounding::same(10.0);
    visuals.menu_rounding = Rounding::same(8.0);
    visuals.window_stroke = Stroke::new(1.0, p.border);

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.noninteractive.rounding = Rounding::same(6.0);

    visuals.widgets.inactive.bg_fill = p.surface;
    visuals.widgets.inactive.weak_bg_fill = p.surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.inactive.rounding = Rounding::same(6.0);

    visuals.widgets.hovered.bg_fill = p.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = p.surface_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, p.text_subtle);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.hovered.rounding = Rounding::same(6.0);

    visuals.widgets.active.bg_fill = p.surface_hover;
    visuals.widgets.active.weak_bg_fill = p.surface_hover;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.text);
    visuals.widgets.active.rounding = Rounding::same(6.0);

    visuals.selection.bg_fill = p.accent;
    visuals.selection.stroke = Stroke::new(1.0, Color32::WHITE);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(8.0, 6.0);
    style.spacing.button_padding = Vec2::new(12.0, 6.0);
    style.spacing.window_margin = Margin::same(16.0);
    style.text_styles.insert(
        egui::TextStyle::Body,
        egui::FontId::proportional(13.5),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        egui::FontId::proportional(12.5),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        egui::FontId::proportional(11.5),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        egui::FontId::proportional(20.0),
    );
    ctx.set_style(style);
}

pub struct QuietWinApp {
    apps: Vec<BackgroundApp>,
    store: StateStore,
    page: NavPage,
    filter: FilterTab,
    search: String,
    relaunch_on_restore: bool,
    expanded_ids: HashSet<String>,
    icon_cache: HashMap<String, Option<egui::TextureHandle>>,
    confirm_bulk_open: bool,
    applied_dark: Option<bool>,
    last_scan_time: String,
    status_line: String,
}

impl QuietWinApp {
    pub fn new() -> Self {
        let store = load_state().unwrap_or_default();
        let apps = scan_background_apps();
        let total_pids: usize = apps.iter().map(|a| a.processes.len()).sum();
        let now = Local::now().format("%H:%M:%S").to_string();
        Self {
            status_line: format!(
                "Scanned {} apps ({total_pids} PIDs) at {now}. Windows Core processes are locked.",
                apps.len()
            ),
            last_scan_time: now,
            apps,
            store,
            page: NavPage::Apps,
            filter: FilterTab::All,
            search: String::new(),
            relaunch_on_restore: false,
            expanded_ids: HashSet::new(),
            icon_cache: HashMap::new(),
            confirm_bulk_open: false,
            applied_dark: None,
        }
    }

    fn get_or_load_icon(
        &mut self,
        ctx: &egui::Context,
        app: &BackgroundApp,
    ) -> Option<egui::TextureHandle> {
        if let Some(cached) = self.icon_cache.get(&app.id) {
            return cached.clone();
        }

        // Try relaunch_path first, then every unique process executable path in the group
        let mut candidates: Vec<&str> = Vec::new();
        if let Some(ref rp) = app.relaunch_path {
            if !rp.is_empty() {
                candidates.push(rp.as_str());
            }
        }
        for proc_item in &app.processes {
            let p = proc_item.exe_path.as_str();
            if !p.is_empty() && !candidates.contains(&p) {
                candidates.push(p);
            }
        }

        let mut loaded = None;
        for path in candidates {
            if let Some((w, h, rgba)) = load_exe_icon_rgba(path, 32) {
                let img = egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba);
                loaded = Some(ctx.load_texture(
                    format!("icon:{}", app.id),
                    img,
                    egui::TextureOptions::LINEAR,
                ));
                break;
            }
        }

        self.icon_cache.insert(app.id.clone(), loaded.clone());
        loaded
    }

    fn scan_apps(&mut self) {
        self.apps = scan_background_apps();
        let total_pids: usize = self.apps.iter().map(|a| a.processes.len()).sum();
        let total_ram_mb: u64 = self.apps.iter().map(|a| a.total_ram_mb()).sum();
        self.last_scan_time = Local::now().format("%H:%M:%S").to_string();
        self.status_line = format!(
            "Scan complete at {} — {} apps, {} PIDs, {} active.",
            self.last_scan_time,
            self.apps.len(),
            total_pids,
            format_ram(total_ram_mb)
        );
    }

    fn toggle_theme(&mut self, ctx: &egui::Context) {
        self.store.dark_mode = !self.store.dark_mode;
        apply_egui_theme(ctx, self.store.dark_mode);
        self.applied_dark = Some(self.store.dark_mode);
        let _ = save_state(&mut self.store);
    }

    fn bulk_candidates(&self) -> Vec<BackgroundApp> {
        self.apps
            .iter()
            .filter(|a| {
                a.safety == SafetyTier::Safe
                    && !self.store.pinned_app_ids.contains(&a.id)
                    && !self.store.suppressed.contains_key(&a.id)
            })
            .cloned()
            .collect()
    }

    fn render_sidebar(&mut self, ctx: &egui::Context, p: &Palette) {
        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(216.0)
            .frame(
                Frame::none()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0, p.border))
                    .inner_margin(Margin::same(0.0)),
            )
            .show(ctx, |ui| {
                // Brand bar
                Frame::none()
                    .inner_margin(Margin::symmetric(18.0, 14.0))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new("QuietWin")
                                .size(17.5)
                                .strong()
                                .color(p.text),
                        );
                        ui.label(
                            RichText::new("Windows Process Control")
                                .size(11.0)
                                .color(p.text_subtle),
                        );
                    });

                ui.add(egui::Separator::default().spacing(1.0));

                Frame::none()
                    .inner_margin(Margin::symmetric(12.0, 12.0))
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        let suppressed_count = self.store.suppressed.len();

                        self.nav_button(ui, p, NavPage::Apps, "Background Apps", None);
                        self.nav_button(
                            ui,
                            p,
                            NavPage::Snapshots,
                            "Snapshots",
                            if suppressed_count > 0 {
                                Some(format!("{suppressed_count}"))
                            } else {
                                None
                            },
                        );
                        self.nav_button(ui, p, NavPage::Guardrails, "Core Guardrails", None);
                    });

                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    Frame::none()
                        .inner_margin(Margin::symmetric(12.0, 14.0))
                        .show(ui, |ui| {
                            let label = if self.store.dark_mode {
                                "Switch to Light Mode"
                            } else {
                                "Switch to Dark Mode"
                            };
                            let btn = egui::Button::new(
                                RichText::new(label).size(12.0).color(p.text),
                            )
                            .fill(p.surface_alt)
                            .stroke(Stroke::new(1.0, p.border))
                            .rounding(Rounding::same(7.0))
                            .min_size(Vec2::new(192.0, 32.0));
                            if ui.add(btn).clicked() {
                                self.toggle_theme(ctx);
                            }

                            ui.add_space(6.0);
                            ui.label(
                                RichText::new("Core OS processes stay locked so Windows stays stable.")
                                    .size(11.0)
                                    .color(p.text_subtle),
                            );
                        });
                });
            });
    }

    fn nav_button(
        &mut self,
        ui: &mut egui::Ui,
        p: &Palette,
        target: NavPage,
        label: &str,
        badge: Option<String>,
    ) {
        let active = self.page == target;
        let fill = if active { p.nav_active_bg } else { Color32::TRANSPARENT };
        let text_color = if active { p.nav_active_text } else { p.text_muted };

        let text = match badge {
            Some(count) => format!("{label}   ({count})"),
            None => label.to_string(),
        };

        let btn = egui::Button::new(RichText::new(text).size(13.0).color(text_color))
            .fill(fill)
            .stroke(Stroke::NONE)
            .rounding(Rounding::same(7.0))
            .min_size(Vec2::new(192.0, 34.0));

        if ui.add(btn).clicked() {
            self.page = target;
        }
    }

    fn render_topbar(&mut self, ctx: &egui::Context, p: &Palette) {
        let title = match self.page {
            NavPage::Apps => "Background Apps",
            NavPage::Snapshots => "Snapshots",
            NavPage::Guardrails => "Core Guardrails",
        };

        egui::TopBottomPanel::top("topbar")
            .frame(
                Frame::none()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0, p.border))
                    .inner_margin(Margin::symmetric(20.0, 10.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("QuietWin").size(13.0).color(p.text_subtle));
                    ui.label(RichText::new("/").size(13.0).color(p.text_subtle));
                    ui.label(RichText::new(title).size(13.5).strong().color(p.text));

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let safe_count = self.bulk_candidates().len();
                        let shutdown_btn = egui::Button::new(
                            RichText::new("Shutdown All Safe")
                                .size(12.5)
                                .color(Color32::WHITE),
                        )
                        .fill(if safe_count > 0 { p.accent } else { p.text_subtle })
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(7.0));
                        if ui
                            .add_enabled(safe_count > 0, shutdown_btn)
                            .clicked()
                        {
                            self.confirm_bulk_open = true;
                        }

                        let has_disabled = !self.store.suppressed.is_empty();
                        let restore_btn = egui::Button::new(
                            RichText::new("Restore All").size(12.5).color(p.text),
                        )
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0, p.border))
                        .rounding(Rounding::same(7.0));
                        if ui
                            .add_enabled(has_disabled, restore_btn)
                            .clicked()
                        {
                            if let Ok(restored) =
                                restore_all(&mut self.store, self.relaunch_on_restore)
                            {
                                self.scan_apps();
                                self.status_line =
                                    format!("Restored {restored} app(s) to original settings.");
                            }
                        }

                        let scan_btn = egui::Button::new(
                            RichText::new("Scan Apps").size(12.5).color(p.text),
                        )
                        .fill(p.surface_alt)
                        .stroke(Stroke::new(1.0, p.border))
                        .rounding(Rounding::same(7.0));
                        if ui.add(scan_btn).clicked() {
                            self.scan_apps();
                        }
                    });
                });
            });
    }

    fn render_stats_strip(&self, ui: &mut egui::Ui, p: &Palette) {
        let running_count = self.apps.len();
        let disabled_count = self.store.suppressed.len();
        let active_ram: u64 = self.apps.iter().map(|a| a.total_ram_mb()).sum();
        let hooks_saved: usize = self.store.suppressed.values().map(|r| r.hooks.len()).sum();

        Frame::none()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::symmetric(18.0, 14.0))
            .show(ui, |ui| {
                ui.columns(4, |cols| {
                    stat_cell(&mut cols[0], p, "Active background apps", &format!("{running_count}"), "grouped live", p.text);
                    stat_cell(&mut cols[1], p, "Disabled for good", &format!("{disabled_count}"), "auto-start off", p.text);
                    stat_cell(&mut cols[2], p, "Memory in use", &format_ram(active_ram), "across running PIDs", p.text);
                    stat_cell(&mut cols[3], p, "Hooks backed up", &format!("{hooks_saved}"), "reversible in state.json", p.success);
                });
            });
    }

    fn render_apps_page(&mut self, ctx: &egui::Context, ui: &mut egui::Ui, p: &Palette) {
        ui.label(
            RichText::new("Background Apps")
                .size(22.0)
                .strong()
                .color(p.text),
        );
        ui.label(
            RichText::new("Click any row to inspect child PIDs and startup hooks. Kill & Disable turns auto-start off so apps stay stopped across reboots.")
                .size(13.0)
                .color(p.text_muted),
        );
        ui.add_space(12.0);

        self.render_stats_strip(ui, p);
        ui.add_space(14.0);

        // Search + Segmented Filter Tabs + Last scan
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text("Filter app or executable...")
                    .desired_width(230.0)
                    .margin(Vec2::new(10.0, 7.0)),
            );

            ui.add_space(4.0);

            Frame::none()
                .fill(p.surface_alt)
                .stroke(Stroke::new(1.0, p.border))
                .rounding(Rounding::same(7.0))
                .inner_margin(Margin::same(3.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (tab, label) in [
                            (FilterTab::All, "All"),
                            (FilterTab::Running, "Running"),
                            (FilterTab::Disabled, "Disabled"),
                            (FilterTab::Pinned, "Pinned"),
                            (FilterTab::Protected, "Core"),
                        ] {
                            let selected = self.filter == tab;
                            let btn = egui::Button::new(
                                RichText::new(label)
                                    .size(12.0)
                                    .color(if selected { p.text } else { p.text_muted }),
                            )
                            .fill(if selected { p.surface } else { Color32::TRANSPARENT })
                            .stroke(if selected {
                                Stroke::new(1.0, p.border)
                            } else {
                                Stroke::NONE
                            })
                            .rounding(Rounding::same(5.0))
                            .min_size(Vec2::new(0.0, 24.0));
                            if ui.add(btn).clicked() {
                                self.filter = tab;
                            }
                        }
                    });
                });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(format!("Last scan {}", self.last_scan_time))
                        .size(11.5)
                        .monospace()
                        .color(p.text_subtle),
                );
                ui.checkbox(&mut self.relaunch_on_restore, "Relaunch on restore");
            });
        });

        ui.add_space(10.0);

        // Main App Table Container
        Frame::none()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::same(0.0))
            .show(ui, |ui| {
                // Header row
                Frame::none()
                    .fill(p.surface_alt)
                    .inner_margin(Margin::symmetric(16.0, 9.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Application").size(12.0).color(p.text_subtle));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add_sized([180.0, 16.0], egui::Label::new(RichText::new("Actions").size(12.0).color(p.text_subtle)));
                                ui.add_sized([92.0, 16.0], egui::Label::new(RichText::new("Memory").size(12.0).color(p.text_subtle)));
                                ui.add_sized([82.0, 16.0], egui::Label::new(RichText::new("State").size(12.0).color(p.text_subtle)));
                            });
                        });
                    });

                ui.add(egui::Separator::default().spacing(1.0));

                let query = self.search.trim().to_ascii_lowercase();
                let snapshot_apps = self.apps.clone();

                let mut visible_count = 0usize;

                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        // Show running apps unless Disabled-only filter
                        if self.filter != FilterTab::Disabled {
                            for app in snapshot_apps {
                                let is_suppressed = self.store.suppressed.contains_key(&app.id);
                                let is_pinned = self.store.pinned_app_ids.contains(&app.id);

                                if !query.is_empty()
                                    && !app.display_name.to_ascii_lowercase().contains(&query)
                                    && !app.id.to_ascii_lowercase().contains(&query)
                                {
                                    continue;
                                }

                                match self.filter {
                                    FilterTab::Running if is_suppressed => continue,
                                    FilterTab::Pinned if !is_pinned => continue,
                                    FilterTab::Protected if app.safety != SafetyTier::Protected => continue,
                                    _ => {}
                                }

                                visible_count += 1;
                                self.render_app_row(ctx, ui, p, &app, is_suppressed, is_pinned);
                                ui.add(egui::Separator::default().spacing(1.0));
                            }
                        }

                        // Show suppressed-only apps (no longer actively running)
                        if self.filter == FilterTab::All || self.filter == FilterTab::Disabled {
                            let suppressed_only: Vec<_> = self
                                .store
                                .suppressed
                                .values()
                                .filter(|r| !self.apps.iter().any(|a| a.id == r.app_id))
                                .filter(|r| {
                                    query.is_empty()
                                        || r.display_name.to_ascii_lowercase().contains(&query)
                                })
                                .cloned()
                                .collect();

                            for rec in suppressed_only {
                                visible_count += 1;
                                Frame::none()
                                    .inner_margin(Margin::symmetric(16.0, 10.0))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.vertical(|ui| {
                                                ui.label(RichText::new(&rec.display_name).size(13.5).strong().color(p.text_muted));
                                                ui.label(
                                                    RichText::new(format!("{} hook(s) saved", rec.hooks.len()))
                                                        .size(11.5)
                                                        .color(p.text_subtle),
                                                );
                                            });
                                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                                let restore_btn = egui::Button::new(
                                                    RichText::new("Restore").size(12.0).color(p.success),
                                                )
                                                .fill(p.success_bg)
                                                .stroke(Stroke::new(1.0, p.success_border))
                                                .rounding(Rounding::same(6.0))
                                                .min_size(Vec2::new(82.0, 28.0));
                                                ui.allocate_ui_with_layout(Vec2::new(180.0, 28.0), Layout::right_to_left(Align::Center), |ui| {
                                                    if ui.add(restore_btn).clicked() {
                                                        let _ = restore_app(&rec.app_id, &mut self.store, self.relaunch_on_restore);
                                                        self.scan_apps();
                                                    }
                                                });
                                                ui.add_sized([92.0, 20.0], egui::Label::new(RichText::new("0 MB").size(12.0).monospace().color(p.text_subtle)));
                                                ui.add_sized([82.0, 20.0], egui::Label::new(RichText::new("Disabled").size(12.0).color(p.danger)));
                                            });
                                        });
                                    });
                                ui.add(egui::Separator::default().spacing(1.0));
                            }
                        }

                        if visible_count == 0 {
                            Frame::none()
                                .inner_margin(Margin::symmetric(24.0, 40.0))
                                .show(ui, |ui| {
                                    ui.vertical_centered(|ui| {
                                        ui.label(RichText::new("No matching background apps").size(14.0).strong().color(p.text));
                                        ui.label(RichText::new("Try clearing your search or switching back to All.").size(12.0).color(p.text_subtle));
                                    });
                                });
                        }
                    });
            });
    }

    fn render_app_row(
        &mut self,
        ctx: &egui::Context,
        ui: &mut egui::Ui,
        p: &Palette,
        app: &BackgroundApp,
        is_suppressed: bool,
        is_pinned: bool,
    ) {
        let is_expanded = self.expanded_ids.contains(&app.id);
        let row_bg = if is_expanded { p.surface_alt } else { Color32::TRANSPARENT };
        let icon_tex = self.get_or_load_icon(ctx, app);

        Frame::none()
            .fill(row_bg)
            .inner_margin(Margin::symmetric(16.0, 10.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let arrow = if is_expanded { "v" } else { ">" };
                    let expand_btn = egui::Button::new(
                        RichText::new(arrow).size(11.0).monospace().color(p.text_subtle),
                    )
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::NONE)
                    .min_size(Vec2::new(18.0, 24.0));
                    if ui.add(expand_btn).clicked() {
                        if is_expanded {
                            self.expanded_ids.remove(&app.id);
                        } else {
                            self.expanded_ids.insert(app.id.clone());
                        }
                    }

                    // Real .exe logo (or crisp monogram fallback)
                    let icon_size = Vec2::new(26.0, 26.0);
                    if let Some(ref tex) = icon_tex {
                        ui.add(
                            egui::Image::new(tex)
                                .fit_to_exact_size(icon_size)
                                .rounding(Rounding::same(5.0)),
                        );
                    } else {
                        let (rect, _resp) = ui.allocate_exact_size(icon_size, egui::Sense::hover());
                        ui.painter().rect_filled(
                            rect,
                            Rounding::same(6.0),
                            app_badge_color(&app.id),
                        );
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            app_monogram(&app.display_name),
                            egui::FontId::proportional(10.5),
                            Color32::WHITE,
                        );
                    }
                    ui.add_space(4.0);

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            RichText::new(&app.display_name)
                                .size(13.5)
                                .strong()
                                .color(if is_suppressed { p.text_muted } else { p.text }),
                        );
                        let mut meta = format!(
                            "{} {} · {} {}",
                            app.processes.len(),
                            if app.processes.len() == 1 { "PID" } else { "PIDs" },
                            app.hooks.len(),
                            if app.hooks.len() == 1 { "hook" } else { "hooks" }
                        );
                        if is_pinned {
                            meta.push_str(" · Pinned");
                        }
                        ui.label(RichText::new(meta).size(11.5).color(p.text_subtle));
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        // Actions slot (180px)
                        ui.allocate_ui_with_layout(
                            Vec2::new(180.0, 28.0),
                            Layout::right_to_left(Align::Center),
                            |ui| {
                                if app.safety == SafetyTier::Protected {
                                    ui.label(RichText::new("Locked").size(12.0).color(p.text_subtle));
                                } else if is_suppressed {
                                    let restore_btn = egui::Button::new(
                                        RichText::new("Restore").size(12.0).color(p.success),
                                    )
                                    .fill(p.success_bg)
                                    .stroke(Stroke::new(1.0, p.success_border))
                                    .rounding(Rounding::same(6.0))
                                    .min_size(Vec2::new(82.0, 28.0));
                                    if ui.add(restore_btn).clicked() {
                                        let _ = restore_app(
                                            &app.id,
                                            &mut self.store,
                                            self.relaunch_on_restore,
                                        );
                                        self.scan_apps();
                                    }
                                } else {
                                    let kill_btn = egui::Button::new(
                                        RichText::new("Kill & Disable")
                                            .size(12.0)
                                            .color(Color32::WHITE),
                                    )
                                    .fill(p.danger)
                                    .stroke(Stroke::NONE)
                                    .rounding(Rounding::same(6.0))
                                    .min_size(Vec2::new(104.0, 28.0));
                                    if ui.add(kill_btn).clicked() {
                                        let _ = suppress_app(app, &mut self.store);
                                        self.scan_apps();
                                    }

                                    let pin_btn = egui::Button::new(
                                        RichText::new(if is_pinned { "Pinned" } else { "Pin" })
                                            .size(12.0)
                                            .color(if is_pinned { p.nav_active_text } else { p.text_muted }),
                                    )
                                    .fill(if is_pinned { p.nav_active_bg } else { p.surface })
                                    .stroke(Stroke::new(1.0, p.border))
                                    .rounding(Rounding::same(6.0))
                                    .min_size(Vec2::new(56.0, 28.0));
                                    if ui.add(pin_btn).clicked() {
                                        if is_pinned {
                                            self.store.pinned_app_ids.retain(|id| id != &app.id);
                                        } else {
                                            self.store.pinned_app_ids.push(app.id.clone());
                                        }
                                        let _ = save_state(&mut self.store);
                                    }
                                }
                            },
                        );

                        // Memory slot (92px)
                        ui.add_sized(
                            [92.0, 20.0],
                            egui::Label::new(
                                RichText::new(format_ram(app.total_ram_mb()))
                                    .size(12.0)
                                    .monospace()
                                    .color(p.text),
                            ),
                        );

                        // State slot (82px)
                        let (state_text, state_color) = if app.safety == SafetyTier::Protected {
                            ("Protected", p.text_subtle)
                        } else if is_suppressed {
                            ("Disabled", p.danger)
                        } else {
                            ("Running", p.success)
                        };
                        ui.add_sized(
                            [82.0, 20.0],
                            egui::Label::new(
                                RichText::new(state_text).size(12.0).color(state_color),
                            ),
                        );
                    });
                });

                if is_expanded {
                    ui.add_space(8.0);
                    Frame::none()
                        .fill(p.surface)
                        .stroke(Stroke::new(1.0, p.border))
                        .rounding(Rounding::same(8.0))
                        .inner_margin(Margin::symmetric(14.0, 10.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("Processes ({})", app.processes.len()))
                                    .size(12.0)
                                    .strong()
                                    .color(p.text),
                            );
                            ui.add_space(4.0);
                            for proc_item in app.processes.iter().take(10) {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("PID {:>6}", proc_item.pid))
                                            .size(11.5)
                                            .monospace()
                                            .color(p.text_subtle),
                                    );
                                    ui.label(
                                        RichText::new(&proc_item.name)
                                            .size(11.5)
                                            .monospace()
                                            .color(p.text),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format_ram(proc_item.ram_mb))
                                                .size(11.5)
                                                .monospace()
                                                .color(p.text_muted),
                                        );
                                    });
                                });
                            }
                            if app.processes.len() > 10 {
                                ui.label(
                                    RichText::new(format!("... and {} more child process(es)", app.processes.len() - 10))
                                        .size(11.0)
                                        .color(p.text_subtle),
                                );
                            }
                            if !app.hooks.is_empty() {
                                ui.add_space(8.0);
                                ui.label(
                                    RichText::new(format!("Auto-start hooks ({})", app.hooks.len()))
                                        .size(12.0)
                                        .strong()
                                        .color(p.text),
                                );
                                for hook in &app.hooks {
                                    ui.label(
                                        RichText::new(format!("{:?}: {}", hook.kind, hook.target))
                                            .size(11.5)
                                            .monospace()
                                            .color(p.text_muted),
                                    );
                                }
                            }
                        });
                }
            });
    }

    fn render_snapshots_page(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.label(RichText::new("Snapshots").size(22.0).strong().color(p.text));
        let path_str = state_file_path()
            .map(|pb| pb.to_string_lossy().to_string())
            .unwrap_or_else(|_| "%APPDATA%\\quietwin\\state.json".into());
        ui.label(RichText::new(format!("Saved at {path_str}")).size(12.0).monospace().color(p.text_subtle));
        ui.add_space(12.0);

        let records: Vec<_> = self.store.suppressed.values().cloned().collect();
        Frame::none()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::same(16.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("Disabled apps awaiting restore ({})", records.len()))
                            .size(14.0)
                            .strong()
                            .color(p.text),
                    );
                });
                ui.add_space(8.0);

                if records.is_empty() {
                    ui.label(
                        RichText::new("No apps are currently disabled. Disable an app from Background Apps to back up its startup hooks here.")
                            .size(12.5)
                            .color(p.text_muted),
                    );
                } else {
                    for rec in records {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&rec.display_name).size(13.5).strong().color(p.text));
                                ui.label(
                                    RichText::new(format!("{} hook(s) saved", rec.hooks.len()))
                                        .size(11.5)
                                        .color(p.text_subtle),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let restore_btn = egui::Button::new(
                                    RichText::new("Restore").size(12.0).color(p.success),
                                )
                                .fill(p.success_bg)
                                .stroke(Stroke::new(1.0, p.success_border))
                                .rounding(Rounding::same(6.0));
                                if ui.add(restore_btn).clicked() {
                                    let _ = restore_app(&rec.app_id, &mut self.store, self.relaunch_on_restore);
                                    self.scan_apps();
                                }
                            });
                        });
                        ui.add(egui::Separator::default().spacing(6.0));
                    }
                }
            });
    }

    fn render_guardrails_page(&mut self, ui: &mut egui::Ui, p: &Palette) {
        ui.label(RichText::new("Core Guardrails").size(22.0).strong().color(p.text));
        ui.label(
            RichText::new("Critical Windows processes are locked so bulk shutdown can never crash your PC or taskbar.")
                .size(13.0)
                .color(p.text_muted),
        );
        ui.add_space(12.0);

        Frame::none()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .rounding(Rounding::same(10.0))
            .inner_margin(Margin::same(16.0))
            .show(ui, |ui| {
                ui.label(RichText::new("Currently locked Windows Core processes").size(14.0).strong().color(p.text));
                ui.add_space(8.0);
                egui::ScrollArea::vertical().max_height(460.0).show(ui, |ui| {
                    for app in self.apps.iter().filter(|a| a.safety == SafetyTier::Protected) {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&app.display_name).size(13.0).strong().color(p.text));
                            ui.label(
                                RichText::new(format!("{} · {} PIDs", format_ram(app.total_ram_mb()), app.processes.len()))
                                    .size(12.0)
                                    .monospace()
                                    .color(p.text_subtle),
                            );
                        });
                        ui.add(egui::Separator::default().spacing(4.0));
                    }
                });
            });
    }

    fn render_confirm_modal(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.confirm_bulk_open {
            return;
        }
        let targets = self.bulk_candidates();
        let total_ram: u64 = targets.iter().map(|a| a.total_ram_mb()).sum();

        egui::Window::new("Shutdown All Safe?")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .fixed_width(420.0)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(format!(
                        "This will terminate {} background app(s) (~{}) and save their startup hooks for one-click restore.",
                        targets.len(),
                        format_ram(total_ram)
                    ))
                    .size(13.0)
                    .color(p.text_muted),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new("Windows Core processes and pinned apps are automatically skipped.")
                        .size(11.5)
                        .color(p.text_subtle),
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let confirm = egui::Button::new(
                            RichText::new(format!("Shutdown & Disable ({})", targets.len()))
                                .size(12.5)
                                .color(Color32::WHITE),
                        )
                        .fill(p.danger)
                        .stroke(Stroke::NONE)
                        .rounding(Rounding::same(6.0));
                        if ui.add(confirm).clicked() {
                            let mut count = 0;
                            for app in targets {
                                if suppress_app(&app, &mut self.store).is_ok() {
                                    count += 1;
                                }
                            }
                            self.confirm_bulk_open = false;
                            self.scan_apps();
                            self.status_line = format!("Disabled {count} background app(s).");
                        }

                        if ui.button("Cancel").clicked() {
                            self.confirm_bulk_open = false;
                        }
                    });
                });
            });
    }
}

fn stat_cell(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    value: &str,
    sub: &str,
    value_color: Color32,
) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(RichText::new(label).size(11.5).color(p.text_subtle));
        ui.label(RichText::new(value).size(22.0).strong().monospace().color(value_color));
        ui.label(RichText::new(sub).size(11.0).color(p.text_subtle));
    });
}

impl eframe::App for QuietWinApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.applied_dark != Some(self.store.dark_mode) {
            apply_egui_theme(ctx, self.store.dark_mode);
            self.applied_dark = Some(self.store.dark_mode);
        }

        let p = Palette::for_mode(self.store.dark_mode);

        self.render_sidebar(ctx, &p);
        self.render_topbar(ctx, &p);

        egui::TopBottomPanel::bottom("statusbar")
            .frame(
                Frame::none()
                    .fill(p.surface)
                    .stroke(Stroke::new(1.0, p.border))
                    .inner_margin(Margin::symmetric(20.0, 7.0)),
            )
            .show(ctx, |ui| {
                ui.label(RichText::new(&self.status_line).size(11.5).color(p.text_subtle));
            });

        egui::CentralPanel::default()
            .frame(
                Frame::none()
                    .fill(p.canvas)
                    .inner_margin(Margin::symmetric(24.0, 20.0)),
            )
            .show(ctx, |ui| match self.page {
                NavPage::Apps => self.render_apps_page(ctx, ui, &p),
                NavPage::Snapshots => self.render_snapshots_page(ui, &p),
                NavPage::Guardrails => self.render_guardrails_page(ui, &p),
            });

        self.render_confirm_modal(ctx, &p);
    }
}
