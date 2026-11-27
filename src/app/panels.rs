// SPDX-License-Identifier: GPL-3.0-or-later
use super::{
    MIN_CATALOG_WIDTH, MIN_INFO_HEIGHT, MIN_TERMINAL_HEIGHT, MIN_TERMINAL_WIDTH, PANEL_HANDLE,
    SuppaTerminal,
};
use crate::catalog::{CommandEntry, Risk, command_example, command_explanation};
use crate::distro::Distro;
use crate::theme::{
    ALL_COMMANDS_CATEGORY, BLUE, COMMAND_CATEGORIES, FAVORITES_CATEGORY, LINE, MUTED, PINK,
    RECENT_CATEGORY, RISK_CAUTION, RISK_DANGER, SURFACE, SURFACE_DARK, TEXT,
};
use crate::tools::Tool;
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke, Vec2};

impl SuppaTerminal {
    pub(crate) fn draw_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            self.draw_brand(ui, 32.0, 19.0);

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let distro_label = self.distro.label().to_owned();
                egui::ComboBox::from_id_salt("active-distro")
                    .selected_text(RichText::new(distro_label.as_str()).color(TEXT).size(13.0))
                    .width(190.0)
                    .show_ui(ui, |ui| {
                        for distro in Distro::ALL {
                            ui.selectable_value(&mut self.distro, distro, distro.label());
                        }
                    });
                if distro_label != self.distro.label() {
                    self.selected_command = None;
                    self.save_config();
                }
                ui.label(RichText::new("Distribuzione").color(MUTED).size(12.0));
            });
        });
    }

    pub(crate) fn draw_catalog_strip(&mut self, ui: &mut egui::Ui, width: f32, height: f32) {
        let content = (Vec2::new(width, height) - Vec2::splat(8.0)).max(Vec2::splat(1.0));
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, LINE))
            .corner_radius(8.0)
            .inner_margin(4.0)
            .show(ui, |ui| {
                ui.set_min_size(content);
                ui.set_max_size(content);
                ui.vertical(|ui| {
                    if ui
                        .small_button("«")
                        .on_hover_text("Mostra il catalogo dei comandi")
                        .clicked()
                    {
                        self.catalog_visible = true;
                    }
                });
            });
    }

    pub(crate) fn draw_details_strip(&mut self, ui: &mut egui::Ui, width: f32, height: f32) {
        let content = (Vec2::new(width, height) - Vec2::splat(8.0)).max(Vec2::splat(1.0));
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, LINE))
            .corner_radius(8.0)
            .inner_margin(4.0)
            .show(ui, |ui| {
                ui.set_min_size(content);
                ui.set_max_size(content);
                ui.horizontal_centered(|ui| {
                    if ui
                        .small_button("⏶")
                        .on_hover_text("Mostra il pannello info ed espandi il terminale")
                        .clicked()
                    {
                        self.details_visible = true;
                    }
                    ui.label(
                        RichText::new("Mostra guida comando")
                            .color(MUTED)
                            .size(11.0),
                    );
                });
            });
    }

    /// Draggable splitter between the left column and the catalog panel.
    pub(crate) fn split_left_right(&mut self, ui: &mut egui::Ui, body: Vec2) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(PANEL_HANDLE, body.y), egui::Sense::drag());
        let highlighted = response.hovered() || response.dragged();
        let color = if highlighted { PINK } else { LINE };
        let bar = egui::Rect::from_center_size(rect.center(), Vec2::new(2.0, 40.0));
        ui.painter().rect_filled(bar, 1.0, color);
        if highlighted {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        if response.dragged() {
            let max = (body.x - MIN_TERMINAL_WIDTH - PANEL_HANDLE).max(MIN_CATALOG_WIDTH);
            self.catalog_width =
                (self.catalog_width - response.drag_delta().x).clamp(MIN_CATALOG_WIDTH, max);
        }
        if response.drag_stopped() {
            self.save_config();
        }
    }

    /// Draggable splitter between the terminal and the info panel.
    pub(crate) fn split_top_bottom(&mut self, ui: &mut egui::Ui, width: f32, body: Vec2) {
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(width, PANEL_HANDLE), egui::Sense::drag());
        let highlighted = response.hovered() || response.dragged();
        let color = if highlighted { PINK } else { LINE };
        let bar = egui::Rect::from_center_size(rect.center(), Vec2::new(40.0, 2.0));
        ui.painter().rect_filled(bar, 1.0, color);
        if highlighted {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        }
        if response.dragged() {
            let max = (body.y - MIN_TERMINAL_HEIGHT - PANEL_HANDLE).max(MIN_INFO_HEIGHT);
            self.info_height =
                (self.info_height - response.drag_delta().y).clamp(MIN_INFO_HEIGHT, max);
        }
        if response.drag_stopped() {
            self.save_config();
        }
    }

    pub(crate) fn draw_catalog(&mut self, ui: &mut egui::Ui) {
        let content_size = (ui.available_size() - Vec2::splat(22.0)).max(Vec2::splat(1.0));
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, LINE))
            .corner_radius(8.0)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width(content_size.x);
                ui.set_height(content_size.y);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Comandi").color(TEXT).size(16.0).strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button("»")
                            .on_hover_text("Nascondi il catalogo ed espandi il terminale")
                            .clicked()
                        {
                            self.catalog_visible = false;
                        }
                        ui.label(
                            RichText::new(self.distro.package_manager())
                                .color(MUTED)
                                .size(12.0),
                        );
                    });
                });
                ui.add_space(4.0);
                let selected_category = self.selected_category.clone();
                egui::ComboBox::from_id_salt("command-category-filter")
                    .selected_text(RichText::new(selected_category).color(TEXT).size(13.0))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        ui.selectable_value(
                            &mut self.selected_category,
                            ALL_COMMANDS_CATEGORY.to_owned(),
                            ALL_COMMANDS_CATEGORY,
                        );
                        ui.selectable_value(
                            &mut self.selected_category,
                            FAVORITES_CATEGORY.to_owned(),
                            FAVORITES_CATEGORY,
                        );
                        ui.selectable_value(
                            &mut self.selected_category,
                            RECENT_CATEGORY.to_owned(),
                            RECENT_CATEGORY,
                        );
                        for category in COMMAND_CATEGORIES {
                            ui.selectable_value(
                                &mut self.selected_category,
                                category.to_owned(),
                                category,
                            );
                        }
                    });
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    let button_size = 28.0;
                    let search_width =
                        (ui.available_width() - button_size - ui.spacing().item_spacing.x).max(0.0);
                    let search = ui.add_sized(
                        Vec2::new(search_width, button_size),
                        egui::TextEdit::singleline(&mut self.command_search)
                            .id(egui::Id::new("command-search"))
                            .hint_text("Cerca comando o opzione... (Ctrl+F)")
                            .font(egui::FontId::proportional(13.0)),
                    );
                    if self.focus_search {
                        search.request_focus();
                        self.focus_search = false;
                    }
                    if ui
                        .add_enabled(
                            !self.command_search.is_empty(),
                            egui::Button::new("X").min_size(Vec2::splat(button_size)),
                        )
                        .on_hover_text("Cancella ricerca")
                        .clicked()
                    {
                        self.command_search.clear();
                        search.request_focus();
                    }
                });
                ui.add_space(4.0);

                let entries = self.catalog();
                let query = self.command_search.trim().to_lowercase();
                let matches_query = |entry: &CommandEntry| {
                    query.is_empty()
                        || entry.title.to_lowercase().contains(&query)
                        || entry.command.to_lowercase().contains(&query)
                        || entry.description.to_lowercase().contains(&query)
                        || entry.guide.to_lowercase().contains(&query)
                        || entry.example.to_lowercase().contains(&query)
                };
                let category_filter = self.selected_category.as_str();
                let visible: Vec<&CommandEntry> = if category_filter == FAVORITES_CATEGORY {
                    entries
                        .iter()
                        .filter(|entry| self.is_favorite(entry.command) && matches_query(entry))
                        .collect()
                } else if category_filter == RECENT_CATEGORY {
                    self.recent
                        .iter()
                        .filter_map(|command| entries.iter().find(|entry| entry.command == command))
                        .filter(|entry| matches_query(entry))
                        .collect()
                } else {
                    entries
                        .iter()
                        .filter(|entry| {
                            (category_filter == ALL_COMMANDS_CATEGORY
                                || entry.category == category_filter)
                                && matches_query(entry)
                        })
                        .collect()
                };
                self.handle_catalog_keys(ui, &visible);
                let selected_command = self
                    .selected_command
                    .as_ref()
                    .map(|entry| entry.command.to_owned());
                let mut selected_entry = None;
                let row_width = ui.available_width();
                let command_width = row_width * 0.56;
                let description_width = (row_width - command_width - 8.0).max(72.0);

                let mut header_rects = None;
                ui.horizontal(|ui| {
                    let command_header = ui.add_sized(
                        Vec2::new(command_width, 20.0),
                        egui::Label::new(RichText::new("COMANDO").color(MUTED).size(11.0).strong()),
                    );
                    let description_header = ui.add_sized(
                        Vec2::new(description_width, 20.0),
                        egui::Label::new(RichText::new("COSA FA").color(MUTED).size(11.0).strong()),
                    );
                    header_rects = Some((command_header.rect, description_header.rect));
                });
                if let Some((command_rect, description_rect)) = header_rects {
                    let divider_x = (command_rect.right() + description_rect.left()) * 0.5;
                    let divider_y = description_rect.bottom() + 2.0;
                    ui.painter().line_segment(
                        [
                            egui::pos2(command_rect.left(), divider_y),
                            egui::pos2(description_rect.right(), divider_y),
                        ],
                        Stroke::new(0.65_f32, LINE),
                    );
                    ui.painter().line_segment(
                        [
                            egui::pos2(divider_x, command_rect.top()),
                            egui::pos2(divider_x, command_rect.bottom()),
                        ],
                        Stroke::new(0.65_f32, LINE),
                    );
                }

                egui::ScrollArea::vertical()
                    .id_salt("command-catalog-scroll")
                    .min_scrolled_height(0.0)
                    .max_height((ui.available_height() - ui.spacing().item_spacing.y).max(1.0))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if visible.is_empty() {
                            ui.label(
                                RichText::new("Nessun comando trovato con questi filtri.")
                                    .color(MUTED)
                                    .size(11.0),
                            );
                        } else {
                            egui::Grid::new("commands")
                                .num_columns(2)
                                .spacing(Vec2::new(8.0, 3.0))
                                .show(ui, |ui| {
                                    for entry in visible {
                                        let is_selected =
                                            selected_command.as_deref() == Some(entry.command);
                                        let mut prefix = String::new();
                                        if self.is_favorite(entry.command) {
                                            prefix.push('★');
                                            prefix.push(' ');
                                        }
                                        let risk_color = match entry.risk {
                                            Risk::Dangerous => RISK_DANGER,
                                            Risk::Caution => RISK_CAUTION,
                                            Risk::Safe => TEXT,
                                        };
                                        let label_color =
                                            if is_selected { PINK } else { risk_color };
                                        let display = format!("{prefix}{}", entry.command);
                                        let response = ui.add_sized(
                                            Vec2::new(command_width, 28.0),
                                            egui::Label::new(
                                                RichText::new(display)
                                                    .color(label_color)
                                                    .monospace()
                                                    .size(12.5),
                                            )
                                            .truncate()
                                            .sense(egui::Sense::click()),
                                        );
                                        if response.clicked() {
                                            selected_entry = Some(entry.clone());
                                        }
                                        let command_rect = response.rect;
                                        response.on_hover_text(format!(
                                            "{}\n{}\nRischio: {}",
                                            entry.title,
                                            entry.command,
                                            entry.risk.label()
                                        ));
                                        let description = ui.add_sized(
                                            Vec2::new(description_width, 28.0),
                                            egui::Label::new(
                                                RichText::new(entry.description)
                                                    .color(TEXT)
                                                    .size(12.0),
                                            )
                                            .truncate()
                                            .sense(egui::Sense::click()),
                                        );
                                        if description.clicked() {
                                            selected_entry = Some(entry.clone());
                                        }
                                        description.clone().on_hover_text(entry.description);
                                        let divider_x =
                                            (command_rect.right() + description.rect.left()) * 0.5;
                                        let divider_y = description.rect.bottom() + 1.5;
                                        ui.painter().line_segment(
                                            [
                                                egui::pos2(divider_x, command_rect.top()),
                                                egui::pos2(divider_x, command_rect.bottom()),
                                            ],
                                            Stroke::new(0.65_f32, LINE),
                                        );
                                        ui.painter().line_segment(
                                            [
                                                egui::pos2(command_rect.left(), divider_y),
                                                egui::pos2(description.rect.right(), divider_y),
                                            ],
                                            Stroke::new(0.65_f32, LINE),
                                        );
                                        ui.end_row();
                                    }
                                });
                        }
                    });

                if let Some(entry) = selected_entry {
                    self.selected_command = Some(entry);
                }
            });
    }

    pub(crate) fn draw_command_details(&mut self, ui: &mut egui::Ui) {
        let entry = self.selected_command.clone();
        let content_size = (ui.available_size() - Vec2::splat(22.0)).max(Vec2::splat(1.0));
        egui::Frame::new()
            .fill(SURFACE)
            .stroke(Stroke::new(1.0_f32, LINE))
            .corner_radius(8.0)
            .inner_margin(10.0)
            .show(ui, |ui| {
                ui.set_width(content_size.x);
                ui.set_height(content_size.y);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Guida comando")
                            .color(TEXT)
                            .size(16.0)
                            .strong(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button("⏷")
                            .on_hover_text("Nascondi il pannello info ed espandi il terminale")
                            .clicked()
                        {
                            self.details_visible = false;
                        }
                        if let Some(entry) = &entry {
                            if ui.small_button("X").clicked() {
                                self.selected_command = None;
                            }
                            let action = if entry.needs_edit {
                                "Modifica e invia"
                            } else {
                                "Esegui comando"
                            };
                            if ui
                                .button(RichText::new(action).color(Color32::WHITE).strong())
                                .clicked()
                            {
                                if entry.needs_edit {
                                    self.command_dialog =
                                        Some((entry.clone(), entry.command.to_owned()));
                                } else {
                                    self.request_execution(entry, entry.command.to_owned());
                                }
                            }
                            let star = if self.is_favorite(entry.command) {
                                "★ Preferito"
                            } else {
                                "☆ Preferiti"
                            };
                            if ui
                                .button(RichText::new(star).color(PINK))
                                .on_hover_text("Aggiungi o rimuovi dai preferiti")
                                .clicked()
                            {
                                self.toggle_favorite(entry.command);
                            }
                        }
                    });
                });
                ui.add_space(6.0);

                if let Some(entry) = entry {
                    egui::ScrollArea::vertical()
                        .id_salt("command-details-scroll")
                        .min_scrolled_height(0.0)
                        .max_height((ui.available_height() - ui.spacing().item_spacing.y).max(1.0))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if self.distro == Distro::Alpine {
                                ui.label(
                                    RichText::new("Alpine: strumenti opzionali e opzioni BusyBox possono differire. Verifica comando e --help prima dell'uso.")
                                        .color(MUTED)
                                        .size(12.0),
                                );
                                ui.add_space(4.0);
                            }
                            ui.label(RichText::new(entry.title).color(PINK).size(14.0).strong());
                            ui.add_space(3.0);
                            ui.horizontal(|ui| {
                                let (risk_color, risk_text) = match entry.risk {
                                    Risk::Dangerous => (RISK_DANGER, "Rischio ALTO"),
                                    Risk::Caution => (RISK_CAUTION, "Rischio MEDIO"),
                                    Risk::Safe => (MUTED, "Rischio basso"),
                                };
                                ui.label(RichText::new(risk_text).color(risk_color).size(11.0).strong());
                                ui.add_space(6.0);
                                ui.label(RichText::new(entry.category).color(MUTED).size(11.0));
                            });
                            if let Some(tool) = Tool::for_command(entry.command) {
                                if !self.tools.has(tool) {
                                    ui.add_space(2.0);
                                    ui.label(
                                        RichText::new(format!(
                                            "Strumento non rilevato: {}. Potrebbe non essere installato.",
                                            tool.label()
                                        ))
                                        .color(RISK_CAUTION)
                                        .size(11.0),
                                    );
                                }
                            }
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("COMANDO").color(MUTED).size(10.0).strong());
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .small_button("Copia")
                                        .on_hover_text("Copia il comando")
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(entry.command.to_owned());
                                    }
                                });
                            });
                            egui::Frame::new()
                                .fill(SURFACE_DARK)
                                .corner_radius(5.0)
                                .inner_margin(8.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(entry.command)
                                                .color(TEXT)
                                                .monospace()
                                                .size(12.0),
                                        )
                                        .wrap(),
                                    );
                                });

                            ui.add_space(7.0);
                            ui.label(
                                RichText::new("GUIDA, OPZIONI E VARIANTI")
                                    .color(MUTED)
                                    .size(10.0)
                                    .strong(),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(command_explanation(&entry))
                                        .color(TEXT)
                                        .size(13.0),
                                )
                                .wrap(),
                            );

                            ui.add_space(7.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("ESEMPIO").color(MUTED).size(10.0).strong());
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui
                                        .small_button("Copia")
                                        .on_hover_text("Copia l'esempio")
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(command_example(&entry).to_owned());
                                    }
                                });
                            });
                            egui::Frame::new()
                                .fill(SURFACE_DARK)
                                .corner_radius(5.0)
                                .inner_margin(8.0)
                                .show(ui, |ui| {
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(command_example(&entry))
                                                .color(BLUE)
                                                .monospace()
                                                .size(12.0),
                                        )
                                        .wrap(),
                                    );
                                });
                        });
                } else {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            RichText::new(
                                "Seleziona un comando dalla tabella per vederne i dettagli.",
                            )
                            .color(MUTED)
                            .size(13.0),
                        );
                    });
                }
            });
    }

    fn handle_catalog_keys(&mut self, ui: &egui::Ui, visible: &[&CommandEntry]) {
        if !ui.memory(|memory| memory.has_focus(egui::Id::new("command-search"))) {
            return;
        }
        if ui.input(|input| input.key_pressed(egui::Key::Escape)) {
            self.command_search.clear();
            return;
        }
        if visible.is_empty() {
            return;
        }
        let current = self
            .selected_command
            .as_ref()
            .map(|entry| entry.command)
            .and_then(|command| visible.iter().position(|entry| entry.command == command));
        if ui.input(|input| input.key_pressed(egui::Key::ArrowDown)) {
            let next = match current {
                Some(index) if index + 1 < visible.len() => index + 1,
                Some(index) => index,
                None => 0,
            };
            self.selected_command = Some((*visible[next]).clone());
        } else if ui.input(|input| input.key_pressed(egui::Key::ArrowUp)) {
            let next = match current {
                Some(index) if index > 0 => index - 1,
                Some(index) => index,
                None => 0,
            };
            self.selected_command = Some((*visible[next]).clone());
        }
    }
}
