use std::path::{Path, PathBuf};

use super::*;

fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |key| {
        pairs
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| (*v).to_owned())
    }
}

fn file(item: Option<LoginItem>) -> (PathBuf, String) {
    match item {
        Some(LoginItem::File { path, contents }) => (path, contents),
        other => panic!("not a file entry: {other:?}"),
    }
}

#[test]
fn macos_writes_a_launch_agent_that_opens_the_bundle() {
    let (path, contents) = file(LoginItem::resolve(
        &env(&[("HOME", "/Users/me")]),
        Os::Mac,
        Path::new("/Applications/R&D <x>/NPort.app"),
    ));
    assert_eq!(
        path,
        PathBuf::from("/Users/me/Library/LaunchAgents/link.nport.desktop.plist")
    );
    assert!(contents.contains(
        "<string>/usr/bin/open</string><string>/Applications/R&amp;D &lt;x&gt;/NPort.app</string>"
    ));
    assert!(contents.contains("<key>RunAtLoad</key><true/>"));
}

// Unix only: `/xdg` is not an absolute path on Windows, and this entry is only ever written on Linux.
#[cfg(unix)]
#[test]
fn linux_writes_an_xdg_autostart_entry() {
    let app = Path::new("/opt/nport/nport-desktop");
    let (path, contents) = file(LoginItem::resolve(
        &env(&[("HOME", "/home/me"), ("XDG_CONFIG_HOME", "relative")]),
        Os::Linux,
        app,
    ));
    assert_eq!(
        path,
        PathBuf::from("/home/me/.config/autostart/link.nport.desktop.desktop")
    );
    assert!(contents.contains("Exec=\"/opt/nport/nport-desktop\"\n"));
    let (path, _) = file(LoginItem::resolve(
        &env(&[("HOME", "/home/me"), ("XDG_CONFIG_HOME", "/xdg")]),
        Os::Linux,
        app,
    ));
    assert_eq!(
        path,
        PathBuf::from("/xdg/autostart/link.nport.desktop.desktop")
    );
}

#[test]
fn a_path_exec_would_misread_is_refused_not_written() {
    let home = env(&[("HOME", "/home/me")]);
    assert_eq!(
        LoginItem::resolve(&home, Os::Linux, Path::new("/opt/$HOME/nport")),
        None
    );
    assert_eq!(
        LoginItem::resolve(&env(&[]), Os::Mac, Path::new("/A.app")),
        None
    );
}

#[test]
fn windows_quotes_the_executable() {
    assert_eq!(
        LoginItem::resolve(
            &env(&[]),
            Os::Windows,
            Path::new(r"C:\Users\Ngọc\nport-desktop.exe")
        ),
        Some(LoginItem::Run {
            command: r#""C:\Users\Ngọc\nport-desktop.exe""#.into()
        })
    );
}

#[test]
fn on_off_round_trips_and_another_copys_entry_reads_as_off() {
    let dir = std::env::temp_dir().join(format!("nport-login-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let item = LoginItem::File {
        path: dir.join("autostart/entry"),
        contents: "this copy".into(),
    };
    assert!(!item.enabled());
    item.set(false).expect("off when already off");
    item.set(true).expect("on");
    assert!(item.enabled());
    std::fs::write(dir.join("autostart/entry"), "another copy").expect("write");
    assert!(!item.enabled());
    item.set(false).expect("off");
    assert!(!dir.join("autostart/entry").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
