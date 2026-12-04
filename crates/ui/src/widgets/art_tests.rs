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

#[test]
fn the_menu_bar_mark_is_the_logo_small_and_inked() {
    let mark = menu_bar_mark(44, Color32::WHITE).unwrap();
    assert_eq!(
        (mark.width, mark.height, mark.rgba.len()),
        (44, 44, 44 * 44 * 4)
    );
    let alpha = |x: usize, y: usize| mark.rgba[(y * 44 + x) * 4 + 3];
    // The logo's two arcs touch the top edge in the middle; its corners are empty.
    assert!(alpha(22, 1) > 128, "{}", alpha(22, 1));
    assert_eq!(alpha(0, 0), 0);
    assert_eq!(&mark.rgba[..3], &[255, 255, 255]);
}

#[test]
fn a_dot_sits_in_the_corner_inside_a_clear_ring() {
    let mut icon = egui::IconData {
        rgba: [0, 0, 0, 255].repeat(44 * 44),
        width: 44,
        height: 44,
    };
    with_dot(&mut icon, Color32::from_rgb(1, 2, 3));
    let px = |x: usize, y: usize| &icon.rgba[(y * 44 + x) * 4..(y * 44 + x) * 4 + 4];
    // Radius 8.8 around (35.2, 35.2), ring 3.08 beyond it.
    assert_eq!(px(35, 35), &[1, 2, 3, 255]);
    assert_eq!(px(35, 24)[3], 0, "the ring is clear");
    assert_eq!(px(10, 10), &[0, 0, 0, 255], "the rest is untouched");
}
