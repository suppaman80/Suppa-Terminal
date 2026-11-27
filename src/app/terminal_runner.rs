// SPDX-License-Identifier: GPL-3.0-or-later
use super::SuppaTerminal;
use crate::application_icon;
use crate::catalog::{CommandEntry, Risk, risk_for};
use crate::distro::{ShellChoice, bash_path, default_shell_path};
use crate::theme::TEXT;
use eframe::egui::{self, RichText, Vec2, Widget};
use egui_term::{
    BackendCommand, BackendSettings, ColorPalette, TerminalBackend, TerminalTheme, TerminalView,
};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc,
};

static NEXT_TERMINAL_ID: AtomicU64 = AtomicU64::new(1);

impl SuppaTerminal {
    pub(crate) fn launch_terminal(&mut self, ctx: &egui::Context) {
        let (sender, receiver) = mpsc::channel();
        let (shell, args) = match self.shell_choice {
            ShellChoice::UserDefault => (default_shell_path(), Vec::new()),
            ShellChoice::CleanBash => {
                let Some(shell) = bash_path() else {
                    self.error_message =
                        Some("Bash non è installata: scegli la shell predefinita.".to_owned());
                    return;
                };
                (shell, vec!["--noprofile".to_owned(), "--norc".to_owned()])
            }
        };
        let id = NEXT_TERMINAL_ID.fetch_add(1, Ordering::Relaxed);
        match TerminalBackend::new(
            id,
            ctx.clone(),
            sender,
            BackendSettings {
                shell,
                args,
                working_directory: None,
            },
        ) {
            Ok(terminal) => {
                self.terminal_events = Some(receiver);
                self.terminal = Some(terminal);
                self.distro_prompt_open = false;
                self.error_message = None;
            }
            Err(error) => {
                self.error_message = Some(format!("Impossibile avviare la shell: {error}"));
            }
        }
    }

    pub(crate) fn send_command(&mut self, command: &str) {
        let command = command.trim();
        if command.is_empty() {
            return;
        }

        if let Some(terminal) = &mut self.terminal {
            terminal.process_command(BackendCommand::Write(format!("{command}\r").into_bytes()));
        }
    }

    pub(crate) fn request_execution(&mut self, entry: &CommandEntry, command: String) {
        if risk_for(&command) == Risk::Dangerous {
            self.confirm_dialog = Some((entry.clone(), command));
        } else {
            self.send_command(&command);
            self.push_recent(&command);
        }
    }

    pub(crate) fn draw_terminal(&mut self, ui: &mut egui::Ui) {
        if let Some(terminal) = &mut self.terminal {
            let focused = ui.memory(|memory| memory.focused());
            let terminal_has_focus = match self.terminal_view_id {
                Some(id) => focused == Some(id),
                None => focused.is_none() && self.command_dialog.is_none(),
            };
            let response = TerminalView::new(ui, terminal)
                .set_focus(terminal_has_focus)
                .set_theme(terminal_theme())
                .set_size(ui.available_size())
                .ui(ui);
            self.terminal_view_id = Some(response.id);
            if response.clicked() && self.command_dialog.is_none() {
                response.request_focus();
            }
        }
    }

    pub(crate) fn draw_brand(&mut self, ui: &mut egui::Ui, icon_size: f32, text_size: f32) {
        let texture = self.brand_texture.get_or_insert_with(|| {
            let icon = application_icon();
            ui.ctx().load_texture(
                "suppa-terminal-brand",
                egui::ColorImage::from_rgba_unmultiplied(
                    [icon.width as usize, icon.height as usize],
                    &icon.rgba,
                ),
                egui::TextureOptions::LINEAR,
            )
        });
        ui.add(
            egui::Image::new((texture.id(), Vec2::splat(icon_size)))
                .alt_text("Icona Suppa-Terminal"),
        );
        ui.label(
            RichText::new("Suppa-Terminal")
                .color(TEXT)
                .size(text_size)
                .strong(),
        );
    }
}

fn terminal_theme() -> TerminalTheme {
    let mut palette = ColorPalette::default();
    palette.foreground = "#efedf4".to_owned();
    palette.background = "#111219".to_owned();
    palette.black = "#111219".to_owned();
    palette.bright_black = "#8b8c99".to_owned();
    palette.magenta = "#dc4e89".to_owned();
    palette.bright_magenta = "#ee78a8".to_owned();
    TerminalTheme::new(Box::new(palette))
}
