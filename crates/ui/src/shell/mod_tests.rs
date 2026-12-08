use super::toolbar::subtitle;
use super::{docs_url, format_stars};
use crate::Screen;
use crate::i18n::Lang;

#[test]
fn stars_group_the_en_us_way_and_unknown_is_a_dash() {
    assert_eq!(format_stars(Some(752)), "752");
    assert_eq!(format_stars(Some(1_204)), "1,204");
    assert_eq!(format_stars(Some(1_204_567)), "1,204,567");
    assert_eq!(format_stars(Some(0)), "0");
    assert_eq!(format_stars(None), "—");
}

#[test]
fn the_tunnels_subtitle_names_the_lease_in_hours_or_says_the_server_decides() {
    assert_eq!(
        subtitle(Lang::En, Screen::Tunnels, Some(14_400_000)),
        "Pooled across NPort servers · each tunnel closes after 4 hours"
    );
    assert_eq!(
        subtitle(Lang::En, Screen::Tunnels, Some(3_600_000)),
        "Pooled across NPort servers · each tunnel closes after 1 hour"
    );
    assert_eq!(
        subtitle(Lang::En, Screen::Tunnels, None),
        "Pooled across NPort servers · the server closes each tunnel when its lease ends"
    );
}

#[test]
fn a_zero_duration_says_no_time_limit_instead_of_zero_hours() {
    let s = subtitle(Lang::En, Screen::Tunnels, Some(0));
    assert!(s.contains("no time limit"), "{s}");
    assert!(!s.contains("0 hour"), "{s}");
    assert!(
        subtitle(Lang::En, Screen::Tunnels, Some(14_400_000)).contains("4 hours"),
        "a real lease still names its hours"
    );
}

#[test]
fn every_language_has_two_filled_clauses() {
    for lang in Lang::ALL {
        for ms in [Some(14_400_000), Some(3_600_000), Some(0), None] {
            let s = subtitle(lang, Screen::Tunnels, ms);
            let clauses: Vec<_> = s.split(" · ").collect();
            assert_eq!(clauses.len(), 2, "{lang:?}: {s}");
            assert!(
                clauses.iter().all(|c| !c.trim().is_empty()),
                "{lang:?}: {s}"
            );
            assert!(!s.contains('{') && !s.contains('}'), "{lang:?}: {s}");
        }
    }
}

#[test]
fn settings_shows_the_config_path_in_every_language() {
    for lang in Lang::ALL {
        assert_eq!(
            subtitle(lang, Screen::Settings, None),
            "~/.nport/config.toml"
        );
    }
}

#[test]
fn docs_open_in_the_apps_language() {
    assert_eq!(
        docs_url(Lang::En, "operator"),
        "https://nport.link/docs/operator"
    );
    assert_eq!(
        docs_url(Lang::Vibe, "operator"),
        "https://nport.link/vibe/docs/operator"
    );
    assert_eq!(
        docs_url(Lang::Vi, "operator"),
        "https://nport.link/vi/docs/operator"
    );
    assert_eq!(
        docs_url(Lang::Es, "operator"),
        "https://nport.link/es/docs/operator"
    );
}
