// SPDX-License-Identifier: GPL-3.0-or-later
use super::SuppaTerminal;
use crate::theme::{MUTED, RISK_DANGER, SURFACE_DARK, TEXT};
use eframe::egui::{self, Align2, Color32, RichText, Vec2};

impl SuppaTerminal {
    pub(crate) fn draw_command_dialog(&mut self, ctx: &egui::Context) {
        let Some((entry, mut command)) = self.command_dialog.take() else {
            return;
        };
        let mut keep_open = true;
        let mut submitted = false;
        let mut cancelled = false;
        egui::Window::new("Personalizza comando")
            .id(egui::Id::new("command-editor"))
            .collapsible(false)
            .resizable(false)
            .open(&mut keep_open)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new(entry.title).color(TEXT).strong());
                ui.label(RichText::new(entry.description).color(MUTED).size(11.0));
                ui.add_space(8.0);
                ui.label(RichText::new("Comando da eseguire").color(MUTED).size(10.0));
                let response = ui.add(
                    egui::TextEdit::singleline(&mut command)
                        .desired_width(420.0)
                        .font(egui::TextStyle::Monospace),
                );
                response.request_focus();
                let enter_pressed = ui.input(|input| input.key_pressed(egui::Key::Enter));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Annulla").color(MUTED)).clicked() {
                        cancelled = true;
                    }
                    if ui
                        .button(
                            RichText::new("Invia al terminale")
                                .color(Color32::WHITE)
                                .strong(),
                        )
                        .clicked()
                        || (enter_pressed && response.has_focus())
                    {
                        submitted = true;
                    }
                });
            });

        if submitted {
            self.request_execution(&entry, command);
        } else if keep_open && !cancelled {
            self.command_dialog = Some((entry, command));
        }
    }

    pub(crate) fn draw_confirm_dialog(&mut self, ctx: &egui::Context) {
        let Some((entry, command)) = self.confirm_dialog.take() else {
            return;
        };
        let mut keep_open = true;
        let mut confirmed = false;
        let mut cancelled = false;
        egui::Window::new("Conferma comando rischioso")
            .id(egui::Id::new("command-confirm"))
            .collapsible(false)
            .resizable(false)
            .open(&mut keep_open)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label(RichText::new(entry.title).color(RISK_DANGER).strong());
                ui.label(
                    RichText::new(
                        "Questo comando può modificare o eliminare dati o servizi. Verifica prima di eseguire.",
                    )
                    .color(MUTED)
                    .size(12.0),
                );
                ui.add_space(6.0);
                egui::Frame::new()
                    .fill(SURFACE_DARK)
                    .corner_radius(5.0)
                    .inner_margin(8.0)
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(command.as_str())
                                    .color(TEXT)
                                    .monospace()
                                    .size(12.0),
                            )
                            .wrap(),
                        );
                    });
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new("Annulla").color(MUTED)).clicked() {
                        cancelled = true;
                    }
                    if ui
                        .button(
                            RichText::new("Esegui comunque")
                                .color(Color32::WHITE)
                                .strong(),
                        )
                        .clicked()
                    {
                        confirmed = true;
                    }
                });
            });

        if confirmed {
            self.send_command(&command);
            self.push_recent(&command);
        } else if keep_open && !cancelled {
            self.confirm_dialog = Some((entry, command));
        }
    }
}
