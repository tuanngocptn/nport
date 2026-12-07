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
