use super::*;

/// A fresh, empty directory under the system temp dir. Only the Unix-only test below needs one.
#[cfg(unix)]
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nport-update-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

#[test]
fn the_installed_app_is_the_bundle_on_macos_and_the_executable_elsewhere() {
    let exe = Path::new("/Applications/NPort.app/Contents/MacOS/nport-desktop");
    assert_eq!(
        installed(exe, Os::Mac),
        Some(PathBuf::from("/Applications/NPort.app"))
    );
    assert_eq!(installed(exe, Os::Linux), Some(exe.to_path_buf()));
    // A `cargo run` on macOS is not in a bundle, so there is nothing to replace.
    assert_eq!(
        installed(Path::new("/src/target/debug/nport-desktop"), Os::Mac),
        None
    );
}

#[cfg(unix)]
#[test]
fn a_linux_archive_is_unpacked_to_the_desktop_executable() {
    let dir = scratch("stage");
    let installed = dir.join("nport-desktop");
    std::fs::write(&installed, "old").expect("old");

    let build = scratch("stage-build");
    std::fs::write(build.join("nport-desktop"), "new").expect("new");
    let archive = dir.join("build.tar.gz");
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&build)
        .arg("nport-desktop")
        .status()
        .expect("tar");
    assert!(packed.success());

    let new = stage(&archive, &installed, Os::Linux).expect("stages");
    assert_eq!(new, staging(&installed).join("nport-desktop"));
    assert_eq!(std::fs::read_to_string(&new).expect("read"), "new");
}

#[test]
fn only_a_linux_copy_under_usr_is_the_package_managers() {
    assert!(managed(Path::new("/usr/bin/nport-desktop"), Os::Linux));
    assert!(!managed(
        Path::new("/home/me/.local/bin/nport-desktop"),
        Os::Linux
    ));
    assert!(!managed(Path::new("/usr/local/NPort.app"), Os::Mac));
}

#[test]
fn an_app_on_its_disk_image_or_translocated_is_offered_the_move() {
    assert!(needs_move(Path::new("/Volumes/NPort/NPort.app")));
    assert!(needs_move(Path::new(
        "/private/var/folders/x1/abc/T/AppTranslocation/0A1B-2C3D/d/NPort.app"
    )));
    assert!(!needs_move(Path::new("/Applications/NPort.app")));
    assert!(!needs_move(Path::new("/Users/me/Applications/NPort.app")));
}

#[cfg(target_os = "macos")]
#[test]
fn moving_replaces_an_older_copy_whole() {
    let from = scratch("move-from").join("NPort.app");
    std::fs::create_dir_all(from.join("Contents")).expect("bundle");
    std::fs::write(from.join("Contents/new"), "new").expect("new");
    let dir = scratch("move-to");
    std::fs::create_dir_all(dir.join("NPort.app/Contents")).expect("old bundle");
    std::fs::write(dir.join("NPort.app/Contents/old"), "old").expect("old");

    let moved = move_into(&from, &dir).expect("moves");
    assert_eq!(moved, dir.join("NPort.app"));
    assert!(moved.join("Contents/new").exists());
    assert!(
        !moved.join("Contents/old").exists(),
        "the old copy is gone, not merged"
    );
    assert!(!staging(&moved).exists() && !retired(&moved).exists());
    // The source stays: it is the read-only disk image or translocated copy.
    assert!(from.exists());
}
