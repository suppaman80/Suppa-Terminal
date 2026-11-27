// SPDX-License-Identifier: GPL-3.0-or-later
use super::SuppaTerminal;
use crate::distro::{Distro, ShellChoice, bash_path, default_shell_path};
use crate::theme::{LINE, MUTED, PINK, SURFACE, SURFACE_DARK, TEXT};
use eframe::egui::{self, Align, Color32, Layout, RichText, Stroke, Vec2};

fn shell_option_card(
    ui: &mut egui::Ui,
    selected: bool,
    enabled: bool,
    width: f32,
    title: &str,
    description: &str,
) -> egui::Response {
    egui::Frame::new()
        .fill(if selected {
            Color32::from_rgb(49, 33, 45)
        } else {
            SURFACE_DARK
        })
        .stroke(Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            if selected { PINK } else { LINE },
        ))
        .corner_radius(7.0)
        .inner_margin(8.0)
        .show(ui, |ui| {
            ui.set_min_size(Vec2::new(width, 54.0));
            ui.set_max_width(width);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("{}  {title}", if selected { "[X]" } else { "[ ]" }))
                        .color(if enabled { TEXT } else { MUTED })
                        .size(13.0)
                        .strong(),
                );
                ui.add_space(3.0);
                ui.add(egui::Label::new(RichText::new(description).color(MUTED).size(12.0)).wrap());
            });
        })
        .response
        .interact(egui::Sense::click())
}

impl SuppaTerminal {
    pub(crate) fn draw_startup_screen(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical()
            .id_salt("startup-screen-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
            ui.set_max_width(ui.available_width().min(820.0));
            ui.add_space(8.0);
            let title_width = ui.painter().layout_no_wrap(
                "Suppa-Terminal".to_owned(),
                egui::FontId::proportional(24.0),
                TEXT,
            ).size().x;
            ui.horizontal(|ui| {
                let brand_width = 48.0 + ui.spacing().item_spacing.x + title_width;
                ui.add_space(((ui.available_width() - brand_width) * 0.5).max(0.0));
                self.draw_brand(ui, 48.0, 24.0);
            });
            ui.add_space(3.0);
            ui.label(
                RichText::new("Il tuo terminale Linux, con i comandi giusti a portata di mano.")
                    .color(MUTED)
                    .size(13.0),
            );
            ui.add_space(12.0);

            egui::Frame::new()
                .fill(SURFACE)
                .stroke(Stroke::new(1.0_f32, LINE))
                .corner_radius(10.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    let content_width = (ui.available_width() - 28.0).clamp(280.0, 760.0);
                    ui.set_width(content_width);
                    ui.label(
                        RichText::new("Scegli la tua distribuzione")
                            .color(TEXT)
                            .size(16.0)
                            .strong(),
                    );
                    ui.add_space(3.0);
                    ui.label(
                        RichText::new(format!(
                            "Rilevata automaticamente: {}. Puoi selezionarne un'altra.",
                            Distro::detect().label()
                        ))
                        .color(MUTED)
                        .size(12.0),
                    );
                    ui.add_space(12.0);

                    let columns = if content_width >= 680.0 { 4 } else { 3 };
                    let card_width =
                        (content_width - (columns - 1) as f32 * 8.0) / columns as f32 - 16.0;
                    egui::Grid::new("startup-distro-cards")
                        .num_columns(columns)
                        .spacing(Vec2::new(8.0, 8.0))
                        .show(ui, |ui| {
                            for (index, distro) in Distro::ALL.into_iter().enumerate() {
                                let selected = self.distro == distro;
                                let card = egui::Frame::new()
                                    .fill(if selected {
                                        Color32::from_rgb(49, 33, 45)
                                    } else {
                                        SURFACE_DARK
                                    })
                                    .stroke(Stroke::new(
                                        if selected { 1.5_f32 } else { 1.0_f32 },
                                        if selected { PINK } else { LINE },
                                    ))
                                    .corner_radius(7.0)
                                    .inner_margin(8.0)
                                    .show(ui, |ui| {
                                        ui.set_min_size(Vec2::new(card_width, 42.0));
                                        ui.set_max_width(card_width);
                                        ui.vertical_centered(|ui| {
                                            ui.label(
                                                RichText::new(distro.label())
                                                    .color(TEXT)
                                                    .size(13.0)
                                                    .strong(),
                                            );
                                            ui.add_space(2.0);
                                            ui.label(
                                                RichText::new(distro.package_manager())
                                                    .color(MUTED)
                                                    .size(12.0),
                                            );
                                        });
                                    });
                                if card.response.interact(egui::Sense::click()).clicked() {
                                    self.distro = distro;
                                }
                                if (index + 1) % columns == 0 {
                                    ui.end_row();
                                }
                            }
                        });

                    ui.add_space(9.0);
                    ui.label(
                        RichText::new(
                            "La scelta filtra i suggerimenti: non cambia il sistema operativo.",
                        )
                        .color(MUTED)
                        .size(12.0),
                    );
                    ui.add_space(9.0);
                    ui.label(
                        RichText::new("Scegli la shell del terminale")
                            .color(TEXT)
                            .size(16.0)
                            .strong(),
                    );
                    ui.add_space(4.0);
                    let user_shell = default_shell_path();
                    let bash_available = bash_path().is_some();
                    let shell_card_width =
                        (((ui.available_width() - 8.0) * 0.5) - 16.0).max(180.0);
                    ui.horizontal(|ui| {
                        let user_choice = shell_option_card(
                            ui,
                            self.shell_choice == ShellChoice::UserDefault,
                            true,
                            shell_card_width,
                            "Shell predefinita",
                            &format!("{user_shell}\nConfigurazione del tuo account."),
                        );
                        if user_choice.clicked() {
                            self.shell_choice = ShellChoice::UserDefault;
                        }

                        let bash_choice = shell_option_card(
                            ui,
                            self.shell_choice == ShellChoice::CleanBash,
                            bash_available,
                            shell_card_width,
                            if bash_available {
                                "Bash pulita"
                            } else {
                                "Bash non disponibile"
                            },
                            if bash_available {
                                "Senza .bashrc o profili personali."
                            } else {
                                "Bash non è installata; usa la shell predefinita."
                            },
                        );
                        if bash_available && bash_choice.clicked() {
                            self.shell_choice = ShellChoice::CleanBash;
                        }
                    });
                    ui.label(
                        RichText::new(
                            "Comandi sul sistema con i permessi utente; Bash pulita non è una sandbox.",
                        )
                            .color(MUTED)
                            .size(12.0),
                    );
                    if let Some(message) = &self.error_message {
                        ui.add_space(5.0);
                        ui.label(RichText::new(message).color(Color32::LIGHT_RED).size(12.0));
                    }

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Selezionata: {}", self.distro.label()))
                                .color(PINK)
                                .size(12.0)
                                .strong(),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add_sized(
                                    Vec2::new(170.0, 34.0),
                                    egui::Button::new(
                                        RichText::new("Avvia terminale")
                                            .color(Color32::WHITE)
                                            .size(13.0)
                                            .strong(),
                                    )
                                    .fill(PINK)
                                    .corner_radius(6.0),
                                )
                                .clicked()
                            {
                                self.launch_terminal(ctx);
                            }
                        });
                    });
                });
                });
            });
    }
}
