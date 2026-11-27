// SPDX-License-Identifier: GPL-3.0-or-later
use crate::distro::Distro;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

pub(crate) const MIN_FONT_SCALE: f32 = 0.7;
pub(crate) const MAX_FONT_SCALE: f32 = 1.8;
pub(crate) const DEFAULT_CATALOG_WIDTH: f32 = 380.0;
pub(crate) const DEFAULT_INFO_HEIGHT: f32 = 235.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Config {
    pub(crate) distro: Option<Distro>,
    pub(crate) font_scale: f32,
    pub(crate) catalog_width: f32,
    pub(crate) info_height: f32,
    pub(crate) favorites: Vec<String>,
    pub(crate) recent: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            distro: None,
            font_scale: 1.0,
            catalog_width: DEFAULT_CATALOG_WIDTH,
            info_height: DEFAULT_INFO_HEIGHT,
            favorites: Vec::new(),
            recent: Vec::new(),
        }
    }
}

impl Config {
    pub(crate) fn clamped_font_scale(&self) -> f32 {
        self.font_scale.clamp(MIN_FONT_SCALE, MAX_FONT_SCALE)
    }

    fn sanitize(&mut self) {
        self.font_scale = self.clamped_font_scale();
        if self.catalog_width <= 0.0 {
            self.catalog_width = DEFAULT_CATALOG_WIDTH;
        }
        if self.info_height <= 0.0 {
            self.info_height = DEFAULT_INFO_HEIGHT;
        }
    }
}

pub(crate) fn config_path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
    Some(base.join("suppa-terminal").join("config"))
}

pub(crate) fn load() -> Config {
    let Some(path) = config_path() else {
        return Config::default();
    };
    match fs::read_to_string(&path) {
        Ok(contents) => parse(&contents),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Config::default(),
        Err(error) => {
            eprintln!("[suppa-terminal] impossibile leggere la config {path:?}: {error}");
            Config::default()
        }
    }
}

pub(crate) fn save(config: &Config) -> std::io::Result<()> {
    let path = match config_path() {
        Some(path) => path,
        None => return Ok(()),
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, serialize(config)).inspect_err(|error| {
        eprintln!("[suppa-terminal] impossibile salvare la config {path:?}: {error}");
    })
}

pub(crate) fn parse(contents: &str) -> Config {
    let mut config = match toml::from_str::<Config>(contents) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("[suppa-terminal] config non valida, uso i valori predefiniti: {error}");
            Config::default()
        }
    };
    config.sanitize();
    config
}

pub(crate) fn serialize(config: &Config) -> String {
    toml::to_string_pretty(config).expect("config should always serialize")
}
