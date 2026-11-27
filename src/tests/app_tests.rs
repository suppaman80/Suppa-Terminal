// SPDX-License-Identifier: GPL-3.0-or-later
use crate::app::SuppaTerminal;
use crate::catalog::command_catalog;
use crate::distro::Distro;
use std::rc::Rc;

#[test]
fn startup_layout_fits_supported_window_widths() {
    use eframe::egui::{self, Vec2};

    for size in [Vec2::new(820.0, 560.0), Vec2::new(1180.0, 760.0)] {
        let context = egui::Context::default();
        let mut app = SuppaTerminal::new();
        for _ in 0..3 {
            let _ = context.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .frame(egui::Frame::new().inner_margin(12.0))
                        .show(ctx, |ui| {
                            app.draw_startup_screen(ui, ctx);
                            assert!(
                                ui.min_rect().right() <= size.x,
                                "startup content exceeds window: {:?}",
                                ui.min_rect()
                            );
                        });
                },
            );
        }
    }
}

#[test]
fn bundled_application_icon_is_valid_rgba() {
    let icon = crate::application_icon();
    assert_eq!((icon.width, icon.height), (512, 512));
    assert_eq!(icon.rgba.len(), (icon.width * icon.height * 4) as usize);
}

#[test]
fn search_keeps_focus_and_terminal_can_reclaim_it() {
    use eframe::egui::{self, Vec2};
    use egui_term::{BackendSettings, TerminalBackend};
    use std::sync::mpsc;

    let context = egui::Context::default();
    let (sender, _receiver) = mpsc::channel();
    let mut app = SuppaTerminal::new();
    app.terminal = Some(
        TerminalBackend::new(
            987654,
            context.clone(),
            sender,
            BackendSettings {
                shell: "/bin/sh".into(),
                args: Vec::new(),
                working_directory: None,
            },
        )
        .expect("test terminal should start"),
    );
    let frame = |app: &mut SuppaTerminal, events: Vec<egui::Event>| {
        let _ = context.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(1000.0, 600.0),
                )),
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.allocate_ui_with_layout(
                            Vec2::new(550.0, 500.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| app.draw_terminal(ui),
                        );
                        ui.allocate_ui_with_layout(
                            Vec2::new(350.0, 500.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| app.draw_catalog(ui),
                        );
                    });
                });
            },
        );
    };

    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    frame(&mut app, vec![]);
    let terminal_id = app.terminal_view_id.unwrap();
    assert_eq!(context.memory(|memory| memory.focused()), Some(terminal_id));

    let search_id = egui::Id::new("command-search");
    let search_position = context.read_response(search_id).unwrap().rect.center();
    frame(
        &mut app,
        vec![
            egui::Event::PointerMoved(search_position),
            egui::Event::PointerButton {
                pos: search_position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(
        &mut app,
        vec![egui::Event::PointerButton {
            pos: search_position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert_eq!(
        context.memory(|memory| memory.focused()),
        Some(search_id),
        "search rect {:?}, terminal rect {:?}",
        context.read_response(search_id).unwrap().rect,
        context.read_response(terminal_id).unwrap().rect,
    );
    frame(&mut app, vec![egui::Event::Text("ping".to_owned())]);
    frame(&mut app, vec![egui::Event::Text(" -c".to_owned())]);
    assert_eq!(app.command_search, "ping -c");
    assert_eq!(context.memory(|memory| memory.focused()), Some(search_id));

    app.selected_category = "Rete".to_owned();
    let search_rect = context.read_response(search_id).unwrap().rect;
    let clear_position = egui::pos2(search_rect.right() + 8.0 + 14.0, search_rect.center().y);
    frame(
        &mut app,
        vec![
            egui::Event::PointerMoved(clear_position),
            egui::Event::PointerButton {
                pos: clear_position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(
        &mut app,
        vec![egui::Event::PointerButton {
            pos: clear_position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    assert!(app.command_search.is_empty());
    assert_eq!(app.selected_category, "Rete");
    assert_eq!(context.memory(|memory| memory.focused()), Some(search_id));
    frame(&mut app, vec![egui::Event::Text("ssh".to_owned())]);
    assert_eq!(app.command_search, "ssh");

    let position = context.read_response(terminal_id).unwrap().rect.center();
    frame(
        &mut app,
        vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    frame(
        &mut app,
        vec![egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    frame(&mut app, vec![]);
    assert_eq!(context.memory(|memory| memory.focused()), Some(terminal_id));
}

#[test]
fn compact_panels_stay_within_allocated_bounds() {
    use eframe::egui::{self, Vec2};

    for size in [Vec2::new(300.0, 180.0), Vec2::new(440.0, 400.0)] {
        let context = egui::Context::default();
        let mut app = SuppaTerminal::new();
        app.selected_command = command_catalog(Distro::FedoraNobara).into_iter().next();
        for _ in 0..3 {
            let _ = context.run(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(1180.0, 760.0),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let catalog = ui.allocate_ui(size, |ui| app.draw_catalog(ui));
                        assert!(catalog.response.rect.width() <= size.x + 2.0);
                        assert!(
                            catalog.response.rect.height() <= size.y + 2.0,
                            "catalog {:?}, allocation {:?}",
                            catalog.response.rect,
                            size
                        );
                        let details = ui.allocate_ui(size, |ui| app.draw_command_details(ui));
                        assert!(details.response.rect.width() <= size.x + 2.0);
                        assert!(
                            details.response.rect.height() <= size.y + 2.0,
                            "details {:?}, allocation {:?}",
                            details.response.rect,
                            size
                        );
                    });
                },
            );
        }
    }
}

#[test]
fn catalog_cache_is_reused_until_the_distribution_changes() {
    let mut app = SuppaTerminal::new();
    app.distro = Distro::FedoraNobara;
    let first = app.catalog();
    let second = app.catalog();
    assert!(Rc::ptr_eq(&first, &second));
    assert!(!first.is_empty());

    app.distro = Distro::Arch;
    let third = app.catalog();
    assert!(!Rc::ptr_eq(&first, &third));
    assert!(
        third
            .iter()
            .any(|entry| entry.command == "sudo pacman -Syu")
    );
}
