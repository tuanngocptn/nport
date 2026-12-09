use std::collections::HashMap;

use super::*;

fn saved_with(backend: Option<&str>, registry: Option<&str>) -> Config {
    Config {
        backend: backend.map(ToOwned::to_owned),
        registry: registry.map(ToOwned::to_owned),
        ..Config::default()
    }
}

/// A fresh directory under the system temp dir, never the real home.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nport-ui-real-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

#[test]
fn the_backend_is_the_saved_one_else_the_default() {
    assert_eq!(
        effective_backend(&saved_with(Some("https://gw.nport.online"), None)),
        "https://gw.nport.online"
    );
    assert_eq!(
        effective_backend(&saved_with(None, None)),
        crate::backend::DEFAULT_BACKEND
    );
}

#[test]
fn tunnels_discover_only_through_a_saved_registry() {
    assert_eq!(effective_registry(&saved_with(None, None)), None);
    assert_eq!(
        effective_registry(&saved_with(None, Some("https://r.example"))).as_deref(),
        Some("https://r.example")
    );
}

#[test]
fn the_directory_is_the_saved_registry_else_the_builtin() {
    assert_eq!(
        resolve_registry(&saved_with(None, Some("https://r.example"))),
        "https://r.example"
    );
    assert_eq!(
        resolve_registry(&saved_with(None, None)),
        crate::backend::DEFAULT_DIRECTORY
    );
}

#[test]
fn a_saved_backend_alone_does_not_move_the_directory() {
    let saved = saved_with(Some("https://gw.nport.online"), None);
    assert_eq!(resolve_registry(&saved), crate::backend::DEFAULT_DIRECTORY);
    assert_eq!(effective_registry(&saved), None);
}

/// Defects 202 and 207: an `Api` built without consulting the saved config.
#[test]
fn every_api_client_is_built_through_a_resolver() {
    const CONSTRUCTOR: &str = concat!("Api", "::new(");
    let offenders: Vec<&str> = include_str!("mod.rs")
        .lines()
        .filter(|line| line.contains(CONSTRUCTOR) && !line.trim_start().starts_with("//"))
        .filter(|line| !line.contains("effective_backend(") && !line.contains("resolve_registry("))
        // GitHub, not a control plane: no saved setting could ever point it elsewhere.
        .filter(|line| !line.contains("stars::REPO_API"))
        // A URL the directory listed, and the directory was fetched through `resolve_registry`.
        .filter(|line| !line.contains("Api::new(&listed_node_url)"))
        .collect();
    assert!(offenders.is_empty(), "{offenders:#?}");
}

/// D9 / spec §9 item 6: the preferred node reaches the tunnel.
#[test]
fn the_saved_node_reaches_the_tunnel_config() {
    let dir = scratch("node");
    let config_path = dir.join(".nport/config.toml");
    let saved = Config {
        node: Some("fra1".to_owned()),
        registry: Some("https://r.example".to_owned()),
        ..Config::default()
    };
    write_settings(Some(&config_path), &saved).unwrap();
    let (tx, _rx) = mpsc::channel();
    let shared = Shared {
        options: Options {
            config_path: Some(config_path),
            data_dir: Some(dir.join("data")),
            update: None,
            login: None,
            moving: None,
        },
        tunnels: Registry::default(),
        counters: Counters::default(),
        history: Mutex::new(()),
        pending: Mutex::new(Vec::new()),
        outbox: Outbox {
            tx,
            ctx: egui::Context::default(),
        },
        staged: Mutex::new(None),
        checking: AtomicBool::new(false),
    };

    let config = shared.tunnel_config(3000, None, Some("myapp".to_owned()));
    assert_eq!(config.node.as_deref(), Some("fra1"));
    assert_eq!(config.registry.as_deref(), Some("https://r.example"));
    assert_eq!(config.backend, crate::backend::DEFAULT_BACKEND);
    assert_eq!(config.shutdown_grace, Duration::from_secs(10));
    assert_eq!(config.nodes_cache, Some(dir.join("data/nodes.json")));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn settings_round_trip_through_a_file_in_a_fresh_dir() {
    let dir = scratch("settings");
    let path = dir.join("deep/.nport/config.toml");
    assert_eq!(read_settings(Some(&path)), Ok(Config::default()));

    let config = Config {
        subdomain: Some("myapp".to_owned()),
        lang: Some("vi".to_owned()),
        port: Some(3000),
        ..Config::default()
    };
    assert_eq!(write_settings(Some(&path), &config), Ok(()));
    assert_eq!(read_settings(Some(&path)), Ok(config));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn a_corrupt_config_is_unreadable_and_saved_falls_back_to_default() {
    let dir = scratch("corrupt");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.toml");
    std::fs::write(&path, "nonsense = true\n").unwrap();
    assert_eq!(read_settings(Some(&path)), Err(ErrorCode::ConfigUnreadable));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_config_path_reads_default_and_cannot_write() {
    assert_eq!(read_settings(None), Ok(Config::default()));
    assert_eq!(
        write_settings(None, &Config::default()),
        Err(ErrorCode::ConfigUnwritable)
    );
}

#[test]
fn onboarding_is_needed_until_the_marker_is_written() {
    let dir = scratch("onboarding");
    assert!(needs_onboarding(Some(&dir)));
    finish_onboarding(Some(&dir));
    assert!(dir.join("onboarded").exists());
    assert!(!needs_onboarding(Some(&dir)));
    // Without a data dir there is nowhere to remember it, so it is never shown.
    assert!(!needs_onboarding(None));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_menu_bar_preference_is_on_until_turned_off() {
    let dir = scratch("keep-menu-bar");
    assert!(keeps_menu_bar(Some(&dir)));
    keep_menu_bar(Some(&dir), false);
    assert!(dir.join("quit-on-close").exists());
    assert!(!keeps_menu_bar(Some(&dir)));
    keep_menu_bar(Some(&dir), true);
    assert!(keeps_menu_bar(Some(&dir)));
    // No data dir: on, and turning it off writes nowhere.
    keep_menu_bar(None, false);
    assert!(keeps_menu_bar(None));
}

#[test]
fn the_theme_follows_the_os_until_one_is_chosen() {
    use egui::ThemePreference::{Dark, Light, System};
    let dir = scratch("theme");
    assert_eq!(theme(Some(&dir)), System);
    set_theme(Some(&dir), Dark);
    assert_eq!(theme(Some(&dir)), Dark);
    set_theme(Some(&dir), Light);
    assert_eq!(theme(Some(&dir)), Light);
    set_theme(Some(&dir), System);
    assert!(!dir.join("theme").exists());
    assert_eq!(theme(Some(&dir)), System);
    // A file this build cannot read follows the OS rather than guessing.
    std::fs::write(dir.join("theme"), b"sepia").unwrap();
    assert_eq!(theme(Some(&dir)), System);
    set_theme(None, Dark);
    assert_eq!(theme(None), System);
    std::fs::remove_dir_all(&dir).unwrap();
}

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn the_data_dir_is_the_old_apps_on_every_os() {
    let home = env(&[("HOME", "/Users/me")]);
    assert_eq!(
        data_dir(&home, "macos"),
        Some(PathBuf::from(
            "/Users/me/Library/Application Support/link.nport.desktop"
        ))
    );
    assert_eq!(
        data_dir(
            &env(&[("APPDATA", r"C:\Users\me\AppData\Roaming")]),
            "windows"
        ),
        Some(PathBuf::from(r"C:\Users\me\AppData\Roaming").join("link.nport.desktop"))
    );
    // Unix paths below: `/xdg` is not absolute on a Windows host, and `join` writes a backslash there.
    if !cfg!(unix) {
        return;
    }
    assert_eq!(
        data_dir(
            &env(&[("HOME", "/home/me"), ("XDG_DATA_HOME", "/xdg")]),
            "linux"
        ),
        Some(PathBuf::from("/xdg/link.nport.desktop"))
    );
    assert_eq!(
        data_dir(&env(&[("HOME", "/home/me")]), "linux"),
        Some(PathBuf::from("/home/me/.local/share/link.nport.desktop"))
    );
    // A relative XDG_DATA_HOME is invalid by the spec and ignored, as Tauri's `dirs` does.
    assert_eq!(
        data_dir(
            &env(&[("HOME", "/home/me"), ("XDG_DATA_HOME", "rel")]),
            "linux"
        ),
        Some(PathBuf::from("/home/me/.local/share/link.nport.desktop"))
    );
    assert_eq!(data_dir(&env(&[("HOME", "")]), "macos"), None);
}

#[test]
fn options_put_the_config_where_the_cli_reads_it() {
    let options = Options::resolve(
        &env(&[("HOME", "/Users/me"), ("NPORT_HOME", "/custom")]),
        "macos",
    );
    assert_eq!(
        options.config_path,
        Some(PathBuf::from("/custom/.nport/config.toml"))
    );
    assert_eq!(
        options.data_dir,
        Some(PathBuf::from(
            "/Users/me/Library/Application Support/link.nport.desktop"
        ))
    );
}
