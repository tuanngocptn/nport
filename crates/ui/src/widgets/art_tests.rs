use super::*;

#[test]
fn every_mark_parses_and_covers_pixels() {
    for mark in [
        Mark::GitHub,
        Mark::Npm,
        Mark::Cloudflare,
        Mark::Star,
        Mark::Heart,
    ] {
        let image = rasterize(mark, 32).unwrap_or_else(|| panic!("{mark:?} did not rasterize"));
        let covered = image.pixels().iter().filter(|p| p.a() > 0).count();
        assert!(covered > 32, "{mark:?} covers {covered} pixels");
    }
}

/// The octocat's eyes are holes; a fill that ignored the winding would paint a solid disc.
#[test]
fn the_github_mark_keeps_its_holes() {
    let image = rasterize(Mark::GitHub, 64).unwrap_or_else(|| panic!("no image"));
    let covered = image.pixels().iter().filter(|p| p.a() > 128).count();
    let disc = (std::f32::consts::PI * 32.0 * 32.0) as usize;
    assert!(
        covered < disc * 9 / 10,
        "{covered} of a {disc}-pixel disc is filled"
    );
}

#[test]
fn every_picture_decodes() {
    for picture in [Picture::LogoDark, Picture::LogoLight, Picture::Coffee] {
        let image = decode(picture).unwrap_or_else(|| panic!("{picture:?} did not decode"));
        assert!(image.resolution()[0] > 0 && image.resolution()[1] > 0);
    }
    let coffee = decode(Picture::Coffee).unwrap_or_else(|| panic!("no coffee"));
    assert_eq!(coffee.resolution(), [33, 48]);
}
