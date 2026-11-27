// SPDX-License-Identifier: GPL-3.0-or-later
mod dialogs;
mod panels;
mod shortcuts;
mod startup;
mod terminal_runner;

use crate::catalog::{CommandEntry, command_catalog};
use crate::config::{self, Config, MAX_FONT_SCALE, MIN_FONT_SCALE};
use crate::distro::{Distro, ShellChoice};
use crate::theme::{BACKGROUND, LINE, MUTED, SURFACE_DARK};
use crate::tools::Tools;
use eframe::egui::{self, Align, Layout, RichText, Stroke, Vec2};
use egui_term::{PtyEvent, TerminalBackend};
use std::{rc::Rc, sync::mpsc::Receiver, time::Duration};

/// Thickness of a collapsed side or bottom panel that keeps its expand arrow visible.
pub(crate) const COLLAPSED_BAR: f32 = 30.0;
/// Thickness of the draggable splitters between the terminal, info, and catalog panels.
pub(crate) const PANEL_HANDLE: f32 = 8.0;
pub(crate) const MIN_CATALOG_WIDTH: f32 = 220.0;
pub(crate) const MIN_TERMINAL_WIDTH: f32 = 320.0;
pub(crate) const MIN_INFO_HEIGHT: f32 = 90.0;
pub(crate) const MIN_TERMINAL_HEIGHT: f32 = 140.0;

pub(crate) struct SuppaTerminal {
    pub(crate) brand_texture: Option<egui::TextureHandle>,
    pub(crate) distro: Distro,
    pub(crate) shell_choice: ShellChoice,
    pub(crate) distro_prompt_open: bool,
    pub(crate) terminal: Option<TerminalBackend>,
    pub(crate) terminal_view_id: Option<egui::Id>,
    pub(crate) terminal_events: Option<Receiver<(u64, PtyEvent)>>,
    pub(crate) selected_category: String,
    pub(crate) command_search: String,
    pub(crate) selected_command: Option<CommandEntry>,
    pub(crate) command_dialog: Option<(CommandEntry, String)>,
    pub(crate) confirm_dialog: Option<(CommandEntry, String)>,
    pub(crate) error_message: Option<String>,
    pub(crate) catalog_distro: Option<Distro>,
    pub(crate) catalog: Rc<Vec<CommandEntry>>,
    pub(crate) favorites: Vec<String>,
    pub(crate) recent: Vec<String>,
    pub(crate) font_scale: f32,
    pub(crate) applied_scale: Option<f32>,
    pub(crate) focus_search: bool,
    pub(crate) tools: Tools,
    pub(crate) catalog_visible: bool,
    pub(crate) details_visible: bool,
    pub(crate) catalog_width: f32,
    pub(crate) info_height: f32,
}

impl SuppaTerminal {
    pub(crate) fn new() -> Self {
        let config = config::load();
        let font_scale = config.clamped_font_scale();
        Self {
            brand_texture: None,
            distro: config.distro.unwrap_or_else(Distro::detect),
            shell_choice: ShellChoice::UserDefault,
            distro_prompt_open: true,
            terminal: None,
            terminal_view_id: None,
            terminal_events: None,
            selected_category: crate::theme::ALL_COMMANDS_CATEGORY.to_owned(),
            command_search: String::new(),
            selected_command: None,
            command_dialog: None,
            confirm_dialog: None,
            error_message: None,
            catalog_distro: None,
            catalog: Rc::new(Vec::new()),
            favorites: config.favorites,
            recent: config.recent,
            font_scale,
            applied_scale: None,
            focus_search: false,
            tools: Tools::detect(),
            catalog_visible: true,
            details_visible: true,
            catalog_width: config.catalog_width,
            info_height: config.info_height,
        }
    }

    pub(crate) fn save_config(&mut self) {
        let config = Config {
            distro: Some(self.distro),
            font_scale: self.font_scale,
            catalog_width: self.catalog_width,
            info_height: self.info_height,
            favorites: self.favorites.clone(),
            recent: self.recent.clone(),
        };
        let _ = config::save(&config);
    }

    pub(crate) fn is_favorite(&self, command: &str) -> bool {
        self.favorites.iter().any(|favorite| favorite == command)
    }

    pub(crate) fn toggle_favorite(&mut self, command: &str) {
        if let Some(index) = self
            .favorites
            .iter()
            .position(|favorite| favorite == command)
        {
            self.favorites.remove(index);
        } else {
            self.favorites.push(command.to_owned());
        }
        self.save_config();
    }

    pub(crate) fn push_recent(&mut self, command: &str) {
        const MAX_RECENT: usize = 30;
        let command = command.trim();
        if command.is_empty() {
            return;
        }
        self.recent.retain(|existing| existing != command);
        self.recent.insert(0, command.to_owned());
        self.recent.truncate(MAX_RECENT);
        self.save_config();
    }

    pub(crate) fn set_font_scale(&mut self, scale: f32) {
        let clamped = scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE);
        if (clamped - self.font_scale).abs() > f32::EPSILON {
            self.font_scale = clamped;
            self.save_config();
        }
    }

    pub(crate) fn catalog(&mut self) -> Rc<Vec<CommandEntry>> {
        if self.catalog_distro != Some(self.distro) {
            self.catalog = Rc::new(command_catalog(self.distro));
            self.catalog_distro = Some(self.distro);
        }
        Rc::clone(&self.catalog)
    }
}

impl eframe::App for SuppaTerminal {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(events) = &self.terminal_events {
            while events.try_recv().is_ok() {}
        }

        self.handle_shortcuts(ctx);
        if self.applied_scale != Some(self.font_scale) {
            ctx.set_pixels_per_point(self.font_scale);
            self.applied_scale = Some(self.font_scale);
        }

        if self.distro_prompt_open && self.terminal.is_none() {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(BACKGROUND).inner_margin(12.0))
                .show(ctx, |ui| self.draw_startup_screen(ui, ctx));
            if self.terminal.is_some() {
                ctx.request_repaint();
            }
            return;
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BACKGROUND).inner_margin(12.0))
            .show(ctx, |ui| {
                self.draw_header(ui);
                ui.add_space(8.0);

                let body_size = Vec2::new(
                    ui.available_width(),
                    (ui.available_height() - 30.0).max(240.0),
                );
                ui.allocate_ui_with_layout(body_size, Layout::left_to_right(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let catalog_width = if self.catalog_visible {
                        let max = (body_size.x - MIN_TERMINAL_WIDTH - PANEL_HANDLE)
                            .max(MIN_CATALOG_WIDTH);
                        self.catalog_width.clamp(MIN_CATALOG_WIDTH, max)
                    } else {
                        COLLAPSED_BAR
                    };
                    let left_width = body_size.x - catalog_width - PANEL_HANDLE;
                    let terminal_width = left_width - 8.0;
                    let info_height = if self.details_visible {
                        let max =
                            (body_size.y - MIN_TERMINAL_HEIGHT - PANEL_HANDLE).max(MIN_INFO_HEIGHT);
                        self.info_height.clamp(MIN_INFO_HEIGHT, max)
                    } else {
                        COLLAPSED_BAR
                    };
                    let terminal_height = body_size.y - PANEL_HANDLE - info_height;

                    ui.allocate_ui_with_layout(
                        Vec2::new(left_width, body_size.y),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.spacing_mut().item_spacing = Vec2::ZERO;
                            egui::Frame::new()
                                .fill(SURFACE_DARK)
                                .stroke(Stroke::new(1.0_f32, LINE))
                                .corner_radius(8.0)
                                .inner_margin(4.0)
                                .show(ui, |ui| {
                                    ui.set_min_size(Vec2::new(
                                        terminal_width,
                                        terminal_height - 8.0,
                                    ));
                                    ui.set_max_size(Vec2::new(
                                        terminal_width,
                                        terminal_height - 8.0,
                                    ));
                                    self.draw_terminal(ui);
                                });

                            if self.details_visible {
                                self.split_top_bottom(ui, left_width, body_size);
                            } else {
                                ui.add_space(PANEL_HANDLE);
                            }
                            if self.details_visible {
                                ui.allocate_ui_with_layout(
                                    Vec2::new(left_width, info_height),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 5.0);
                                        ui.set_min_size(Vec2::new(left_width, info_height));
                                        ui.set_max_size(Vec2::new(left_width, info_height));
                                        self.draw_command_details(ui);
                                    },
                                );
                            } else {
                                self.draw_details_strip(ui, left_width, info_height);
                            }
                        },
                    );

                    if self.catalog_visible {
                        self.split_left_right(ui, body_size);
                    } else {
                        ui.add_space(PANEL_HANDLE);
                    }
                    ui.allocate_ui_with_layout(
                        Vec2::new(catalog_width, body_size.y),
                        Layout::top_down(Align::Min),
                        |ui| {
                            if self.catalog_visible {
                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 5.0);
                                ui.set_min_size(Vec2::new(catalog_width, body_size.y));
                                self.draw_catalog(ui);
                            } else {
                                self.draw_catalog_strip(ui, catalog_width, body_size.y);
                            }
                        },
                    );
                });

                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Comandi eseguiti nella shell integrata")
                                .color(MUTED)
                                .size(11.0),
                        );
                    });
                });
            });

        self.draw_command_dialog(ctx);
        self.draw_confirm_dialog(ctx);
        if self.terminal.is_some() {
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
}
