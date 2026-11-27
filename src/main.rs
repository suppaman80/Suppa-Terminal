// SPDX-License-Identifier: GPL-3.0-or-later
mod app;
mod catalog;
mod config;
mod distro;
mod theme;
mod tools;

#[cfg(test)]
mod tests;

use app::SuppaTerminal;
use eframe::egui::{self, Color32, Stroke, Vec2};
use theme::{BACKGROUND, LINE, SURFACE, SURFACE_DARK, TEXT};

pub(crate) fn application_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!("../assets/suppa-terminal.png"))
        .expect("bundled application icon must be a valid PNG")
        .into_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    }
}

fn main() -> eframe::Result {
    // The embedded PTY inherits this process environment, so TERM is set once
    // before any worker thread is created.
    // SAFETY: this is the first statement in `main`, run before `eframe` spawns
    // its threads, so no other thread can read the environment concurrently.
    unsafe {
        std::env::set_var("TERM", "xterm-256color");
    }

    eframe::run_native(
        "Suppa-Terminal",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_app_id("suppa-terminal")
                .with_icon(application_icon())
                .with_inner_size([1180.0, 760.0])
                .with_min_inner_size([820.0, 560.0]),
            ..Default::default()
        },
        Box::new(|context| {
            context.egui_ctx.set_visuals(egui::Visuals::dark());
            let mut style = (*context.egui_ctx.style()).clone();
            style.visuals.panel_fill = BACKGROUND;
            style.visuals.window_fill = SURFACE;
            style.visuals.extreme_bg_color = SURFACE_DARK;
            style.visuals.faint_bg_color = SURFACE;
            style.visuals.override_text_color = Some(TEXT);
            style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
            style.visuals.widgets.inactive.bg_fill = SURFACE;
            style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(49, 39, 51);
            style.visuals.widgets.active.bg_fill = Color32::from_rgb(75, 42, 63);
            style.spacing.item_spacing = Vec2::new(8.0, 5.0);
            style.spacing.button_padding = Vec2::new(10.0, 5.0);
            style.spacing.interact_size.y = 28.0;
            style
                .text_styles
                .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
            style
                .text_styles
                .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
            context.egui_ctx.set_style(style);
            Ok(Box::new(SuppaTerminal::new()))
        }),
    )
}
