// SPDX-License-Identifier: GPL-3.0-or-later
use eframe::egui::Color32;

pub(crate) const BACKGROUND: Color32 = Color32::from_rgb(12, 13, 19);
pub(crate) const SURFACE: Color32 = Color32::from_rgb(24, 25, 34);
pub(crate) const SURFACE_DARK: Color32 = Color32::from_rgb(17, 18, 25);
pub(crate) const LINE: Color32 = Color32::from_rgb(43, 44, 55);
pub(crate) const TEXT: Color32 = Color32::from_rgb(239, 237, 244);
pub(crate) const MUTED: Color32 = Color32::from_rgb(139, 140, 153);
pub(crate) const PINK: Color32 = Color32::from_rgb(220, 78, 137);
pub(crate) const BLUE: Color32 = Color32::from_rgb(127, 181, 239);
pub(crate) const RISK_DANGER: Color32 = Color32::from_rgb(232, 96, 96);
pub(crate) const RISK_CAUTION: Color32 = Color32::from_rgb(230, 178, 84);
pub(crate) const FAVORITES_CATEGORY: &str = "★ Preferiti";
pub(crate) const RECENT_CATEGORY: &str = "Recenti";
pub(crate) const COMMAND_CATEGORIES: [&str; 16] = [
    "Pacchetti",
    "File e directory",
    "Storage e dischi",
    "Sistema",
    "Avvio e kernel",
    "Hardware",
    "Prestazioni e processi",
    "Utenti e permessi",
    "Servizi e log",
    "Rete",
    "Firewall e sicurezza",
    "Sicurezza sistema",
    "Podman",
    "Docker",
    "Testo e pipeline",
    "Sviluppo",
];
pub(crate) const ALL_COMMANDS_CATEGORY: &str = "Tutte le categorie";
