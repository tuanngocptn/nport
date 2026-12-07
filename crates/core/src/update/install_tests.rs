use super::*;

/// A fresh, empty directory under the system temp dir.
fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("nport-core-update-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

#[test]
fn staging_and_the_retired_copy_are_hidden_siblings() {
    let app = Path::new("/Applications/NPort.app");
    assert_eq!(staging(app), Path::new("/Applications/.NPort.app.update"));
    assert_eq!(retired(app), Path::new("/Applications/.NPort.app.old"));
}

#[test]
fn a_swap_puts_the_new_copy_in_place_and_keeps_the_old_one_aside() {
    let dir = scratch("swap");
    let installed = dir.join("nport");
    std::fs::write(&installed, "old").expect("old");
    let stage = staging(&installed);
    std::fs::create_dir(&stage).expect("stage");
    let new = stage.join("nport");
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
fn a_failed_swap_leaves_the_installed_copy_where_it_was() {
    let dir = scratch("rollback");
    let installed = dir.join("nport");
    std::fs::write(&installed, "old").expect("old");

    let missing = dir.join("nothing-here");
    assert!(swap(&installed, &missing).is_err());

    assert_eq!(std::fs::read_to_string(&installed).expect("read"), "old");
}

#[cfg(unix)]
fn tarball(dir: &Path, name: &str) -> PathBuf {
    let build = scratch(&format!("{name}-build"));
    std::fs::write(build.join(name), "new").expect("new");
    let archive = dir.join("build.tar.gz");
    let packed = Command::new("tar")
        .arg("-czf")
        .arg(&archive)
        .arg("-C")
        .arg(&build)
        .arg(name)
        .status()
        .expect("tar");
    assert!(packed.success());
    archive
}

#[cfg(unix)]
#[test]
fn a_tarball_is_unpacked_beside_the_installed_copy() {
    let dir = scratch("stage");
    let installed = dir.join("nport");
    std::fs::write(&installed, "old").expect("old");
    let archive = tarball(&dir, "nport");

    let new = stage(&archive, &installed, OS, |dir| Some(dir.join("nport"))).expect("stages");
    assert_eq!(new, staging(&installed).join("nport"));
    assert_eq!(std::fs::read_to_string(&new).expect("read"), "new");
}

#[cfg(unix)]
#[test]
fn an_archive_without_the_payload_is_refused() {
    let dir = scratch("empty");
    let installed = dir.join("nport");
    let archive = tarball(&dir, "something-else");

    let error = stage(&archive, &installed, OS, |dir| {
        Some(dir.join("nport")).filter(|path| path.exists())
    })
    .expect_err("refused");
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
}
