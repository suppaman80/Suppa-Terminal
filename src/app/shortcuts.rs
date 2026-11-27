// SPDX-License-Identifier: GPL-3.0-or-later
use super::SuppaTerminal;
use eframe::egui::{self, Key};

impl SuppaTerminal {
    pub(crate) fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        let (zoom_in, zoom_out, zoom_reset, focus_search) = ctx.input(|input| {
            (
                input.modifiers.command
                    && (input.key_pressed(Key::Plus) || input.key_pressed(Key::Equals)),
                input.modifiers.command && input.key_pressed(Key::Minus),
                input.modifiers.command && input.key_pressed(Key::Num0),
                input.modifiers.command && input.key_pressed(Key::F),
            )
        });
        if zoom_in {
            self.set_font_scale(self.font_scale + 0.1);
        }
        if zoom_out {
            self.set_font_scale(self.font_scale - 0.1);
        }
        if zoom_reset {
            self.set_font_scale(1.0);
        }
        if focus_search {
            self.focus_search = true;
        }
    }
}
