// SPDX-License-Identifier: GPL-3.0-or-later
use crate::config;
use crate::distro::Distro;

#[test]
fn config_round_trip_preserves_state() {
    let config = config::Config {
        distro: Some(Distro::Alpine),
        font_scale: 1.25,
        catalog_width: 420.0,
        info_height: 260.0,
        favorites: vec!["pwd".to_owned(), "ls -lah".to_owned()],
        recent: vec!["uptime".to_owned()],
    };
    let serialized = config::serialize(&config);
    let parsed = config::parse(&serialized);
    assert_eq!(parsed.distro, Some(Distro::Alpine));
    assert!((parsed.font_scale - 1.25).abs() < 1e-6);
    assert!((parsed.catalog_width - 420.0).abs() < 1e-6);
    assert!((parsed.info_height - 260.0).abs() < 1e-6);
    assert_eq!(parsed.favorites, config.favorites);
    assert_eq!(parsed.recent, config.recent);
}

#[test]
fn config_clamps_font_scale_and_falls_back_to_defaults_on_invalid_toml() {
    let parsed = config::parse("font_scale = 9.0\n");
    assert!(parsed.font_scale <= config::MAX_FONT_SCALE);
    assert!(parsed.font_scale >= config::MIN_FONT_SCALE);

    let defaulted = config::parse("distro=non-esiste\nriga-senza-uguale\n");
    assert_eq!(defaulted.distro, None);
}
