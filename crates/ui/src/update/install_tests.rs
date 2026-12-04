use super::*;

/// A fresh, empty directory under the system temp dir.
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

#[test]
fn staging_and_the_retired_app_are_hidden_siblings() {
    let app = Path::new("/Applications/NPort.app");
    assert_eq!(staging(app), Path::new("/Applications/.NPort.app.update"));
    assert_eq!(retired(app), Path::new("/Applications/.NPort.app.old"));
}

#[test]
fn a_swap_puts_the_new_app_in_place_and_keeps_the_old_one_aside() {
    let dir = scratch("swap");
    let installed = dir.join("nport-desktop");
    std::fs::write(&installed, "old").expect("old");
    let stage = staging(&installed);
    std::fs::create_dir(&stage).expect("stage");
    let new = stage.join("nport-desktop");
    std::fs::write(&new, "new").expect("new");

    swap(&installed, &new).expect("swaps");

    assert_eq!(std::fs::read_to_string(&installed).expect("read"), "new");
    assert_eq!(
        std::fs::read_to_string(retired(&installed)).expect("read"),
        "old"
    );
    assert!(!stage.exists(), "staging is cleared");

    clean(&installed);
    assert!(!retired(&installed).exists());
    assert_eq!(std::fs::read_to_string(&installed).expect("read"), "new");
}

#[test]
fn a_failed_swap_leaves_the_installed_app_where_it_was() {
    let dir = scratch("rollback");
    let installed = dir.join("nport-desktop");
    std::fs::write(&installed, "old").expect("old");

    let missing = dir.join("nothing-here");
    assert!(swap(&installed, &missing).is_err());

    assert_eq!(std::fs::read_to_string(&installed).expect("read"), "old");
}

#[cfg(unix)]
#[test]
fn a_linux_archive_is_unpacked_beside_the_installed_app() {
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

#[cfg(unix)]
#[test]
fn an_archive_without_the_app_is_refused() {
    let dir = scratch("empty");
    let installed = dir.join("nport-desktop");
    let build = scratch("empty-build");
    std::fs::write(build.join("something-else"), "x").expect("write");
    let archive = dir.join("build.tar.gz");
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&build)
        .arg("something-else")
        .status()
        .expect("tar");
    assert!(packed.success());

    let error = stage(&archive, &installed, Os::Linux).expect_err("refused");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}
