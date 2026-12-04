use egui::FontFamily;

use super::{FontSource, Weight, coffee, definitions, mono, ui};

/// The old bundle 404'd its one webfont for a release (defect 154). `include_bytes!` makes a missing
/// file a compile error; this checks the families every widget asks for actually exist.
#[test]
fn every_family_a_widget_can_ask_for_is_defined() {
    let defs = definitions(&FontSource::bundled());
    for weight in Weight::ALL {
        assert!(
            defs.families.contains_key(&ui(13.0, weight).family),
            "{weight:?} ui"
        );
        assert!(
            defs.families.contains_key(&mono(13.0, weight).family),
            "{weight:?} mono"
        );
    }
    assert!(defs.families.contains_key(&coffee(21.0).family));
    assert!(defs.families.contains_key(&FontFamily::Proportional));
    assert!(defs.families.contains_key(&FontFamily::Monospace));
}

/// Cookie is the coffee label's face only; a cursive face in the UI stack would set the whole window in it.
#[test]
fn cookie_is_never_in_the_ui_or_mono_stacks() {
    let defs = definitions(&FontSource::bundled());
    for (family, faces) in &defs.families {
        if *family != coffee(1.0).family {
            assert!(
                !faces.iter().any(|f| f == "coffee"),
                "{family:?} carries Cookie"
            );
        }
    }
}

#[test]
fn text_lays_out_in_every_family() {
    let ctx = egui::Context::default();
    ctx.set_fonts(definitions(&FontSource::bundled()));
    let mut out = ctx.run_ui(Default::default(), |u| {
        for weight in Weight::ALL {
            let g = u.painter().layout_no_wrap(
                "NPort 3000 →".into(),
                ui(13.0, weight),
                egui::Color32::WHITE,
            );
            assert!(g.size().x > 20.0, "{weight:?}");
        }
        let g = u.painter().layout_no_wrap(
            "Buy me a coffee".into(),
            coffee(21.0),
            egui::Color32::WHITE,
        );
        assert!(g.size().x > 20.0);
        // Cookie has no Vietnamese; the coffee family must still draw the vi title.
        let g = u.painter().layout_no_wrap(
            "Mời tôi ly cà phê".into(),
            coffee(21.0),
            egui::Color32::WHITE,
        );
        assert!(g.size().x > 20.0);
    });
    // Nothing renders here, so the font atlas upload is dropped on purpose.
    out.textures_delta.clear();
}
