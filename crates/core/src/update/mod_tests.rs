use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{Ed25519KeyPair, KeyPair as _};

use super::*;

fn keypair() -> Ed25519KeyPair {
    let pkcs8 = Ed25519KeyPair::generate_pkcs8(&SystemRandom::new()).expect("generate");
    Ed25519KeyPair::from_pkcs8(pkcs8.as_ref()).expect("parse")
}

fn sha256_hex(bytes: &[u8]) -> String {
    digest::digest(&digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A manifest for `build` on `target`, signed by `key` as the publisher would.
fn signed(key: &Ed25519KeyPair, version: &str, target: &str, build: &[u8]) -> Manifest {
    let sha256 = sha256_hex(build);
    let signature = key.sign(
        Product::Desktop
            .signed_message(version, target, &sha256)
            .as_bytes(),
    );
    Manifest {
        version: version.to_owned(),
        page: "https://github.com/tuanngocptn/nport/releases/tag/desktop-v3.1.0".to_owned(),
        platforms: BTreeMap::from([(
            target.to_owned(),
            Artifact {
                url: "https://example.test/build.zip".to_owned(),
                sha256,
                signature: STANDARD.encode(signature.as_ref()),
            },
        )]),
    }
}

#[test]
fn a_build_signed_by_the_key_verifies_and_its_bytes_match() {
    let key = keypair();
    let manifest = signed(&key, "3.1.0", "macos-aarch64", b"the build");
    let artifact = manifest
        .verified(Product::Desktop, "macos-aarch64", key.public_key().as_ref())
        .expect("verifies");
    assert_eq!(check_bytes(artifact, b"the build"), Ok(()));
}

#[test]
fn another_key_is_refused() {
    let manifest = signed(&keypair(), "3.1.0", "macos-aarch64", b"the build");
    assert_eq!(
        manifest.verified(
            Product::Desktop,
            "macos-aarch64",
            keypair().public_key().as_ref()
        ),
        Err(Rejected::Signature)
    );
}

#[test]
fn a_signature_cannot_be_moved_to_another_version_or_platform() {
    let key = keypair();
    let mut bumped = signed(&key, "3.0.0", "macos-aarch64", b"old build");
    bumped.version = "9.9.9".into();
    assert_eq!(
        bumped.verified(Product::Desktop, "macos-aarch64", key.public_key().as_ref()),
        Err(Rejected::Signature)
    );

    let mut moved = signed(&key, "3.1.0", "macos-aarch64", b"mac build");
    let entry = moved.platforms.remove("macos-aarch64").expect("entry");
    moved.platforms.insert("windows-x86_64".into(), entry);
    assert_eq!(
        moved.verified(
            Product::Desktop,
            "windows-x86_64",
            key.public_key().as_ref()
        ),
        Err(Rejected::Signature)
    );
}

#[test]
fn a_download_that_differs_from_the_signed_hash_is_refused() {
    let key = keypair();
    let manifest = signed(&key, "3.1.0", "linux-x86_64", b"the build");
    let artifact = manifest
        .verified(Product::Desktop, "linux-x86_64", key.public_key().as_ref())
        .expect("verifies");
    assert_eq!(
        check_bytes(artifact, b"a swapped build"),
        Err(Rejected::Hash)
    );
}

#[test]
fn a_platform_with_no_build_is_named_as_such() {
    let key = keypair();
    let manifest = signed(&key, "3.1.0", "linux-x86_64", b"the build");
    assert_eq!(
        manifest.verified(
            Product::Desktop,
            "windows-x86_64",
            key.public_key().as_ref()
        ),
        Err(Rejected::NoBuild)
    );
}

#[test]
fn newer_is_semver_and_garbage_is_never_newer() {
    assert!(is_newer("3.0.0", "3.0.1"));
    assert!(is_newer("3.0.0-rc.1", "3.0.0"));
    assert!(is_newer("3.0.0-rc.1", "3.0.0-rc.2"));
    assert!(!is_newer("3.0.0", "3.0.0"));
    assert!(!is_newer("3.1.0", "3.0.9"));
    assert!(!is_newer("3.0.0", "not a version"));
    assert!(!is_newer("3.0.0-dev", ""));
}

#[test]
fn the_compiled_in_key_is_a_real_ed25519_key() {
    assert_eq!(public_key().map(|key| key.len()), Some(32));
}

#[test]
fn the_manifest_reads_the_shape_the_publisher_writes() {
    let json = r#"{"version":"3.1.0","page":"https://x","platforms":{"linux-x86_64":
        {"url":"https://x/a.tar.gz","sha256":"ab","signature":"cd"}}}"#;
    let manifest: Manifest = serde_json::from_str(json).expect("parses");
    assert_eq!(manifest.platforms["linux-x86_64"].sha256, "ab");
}

/// The publisher adds `installer` (the DMG, setup or .deb the site links to) beside the signed
/// archive. The app has no use for it and must still read the manifest, or one publish with the
/// field would stop every installed copy from updating.
#[test]
fn a_field_the_app_does_not_know_is_ignored() {
    let json = r#"{"version":"3.1.0","page":"https://x","platforms":{"windows-x86_64":
        {"url":"https://x/a.zip","sha256":"ab","signature":"cd",
         "installer":"https://x/NPort-Setup-3.1.0-windows-x86_64.exe"}}}"#;
    let manifest: Manifest = serde_json::from_str(json).expect("parses");
    assert_eq!(manifest.platforms["windows-x86_64"].url, "https://x/a.zip");
}

/// Signed by Node's `crypto.sign(null, …)` with a throwaway ed25519 key, as
/// `scripts/desktop-release.mjs` signs: the publisher and this verifier agree on bytes, not just
/// in theory.
#[test]
fn a_signature_from_the_publish_script_verifies() {
    let public_key = STANDARD
        .decode("4U+uaeaYcQVSeYZexSLaFppB1in2KP2P5Mk0ocCWk+Q=")
        .expect("key");
    let manifest = Manifest {
        version: "3.1.0".into(),
        page: String::new(),
        platforms: BTreeMap::from([(
            "linux-x86_64".into(),
            Artifact {
                url: String::new(),
                sha256: sha256_hex(b"the build"),
                signature: "g7oSQuAZnCif9ZvMxSMpCyZXO+91RpPYlPbjRE0R5xOAchKWdzfYwnH9+3lcGWji4abddBJW5RWe427n5Or9Aw=="
                    .into(),
            },
        )]),
    };
    let artifact = manifest
        .verified(Product::Desktop, "linux-x86_64", &public_key)
        .expect("verifies");
    assert_eq!(check_bytes(artifact, b"the build"), Ok(()));
}

#[test]
fn a_signature_for_one_product_never_verifies_as_the_other() {
    let key = keypair();
    let desktop = signed(&key, "3.1.0", "linux-x86_64", b"the build");
    assert_eq!(
        desktop.verified(Product::Cli, "linux-x86_64", key.public_key().as_ref()),
        Err(Rejected::Signature)
    );
}

#[test]
fn each_product_reads_its_own_channel_release() {
    assert_eq!(
        Product::Desktop.manifest_url("stable"),
        "https://github.com/tuanngocptn/nport/releases/download/desktop-stable/latest.json"
    );
    assert_eq!(
        Product::Cli.manifest_url("stable"),
        "https://github.com/tuanngocptn/nport/releases/download/cli-stable/latest.json"
    );
    assert_eq!(
        Product::Cli.signed_message("3.1.0", "linux-x86_64", "ab"),
        "nport-cli-update\n3.1.0\nlinux-x86_64\nab\n"
    );
}
