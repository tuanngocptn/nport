use super::*;

#[test]
fn installs_only_a_staged_update_and_only_with_no_tunnel_running() {
    let ready = Status::Ready {
        version: "3.1.0".into(),
    };
    assert!(should_install(&ready, false));
    assert!(!should_install(&ready, true));
    for status in [
        Status::Off,
        Status::UpToDate,
        Status::Downloading {
            version: "3.1.0".into(),
        },
        Status::Installing {
            version: "3.1.0".into(),
        },
        Status::Failed,
    ] {
        assert!(!should_install(&status, false), "{status:?}");
    }
}

#[test]
fn the_manifest_lives_on_the_channels_release() {
    assert_eq!(
        manifest_url("stable"),
        "https://github.com/tuanngocptn/nport/releases/download/desktop-stable/latest.json"
    );
}
