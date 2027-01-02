use super::*;

/// #46552: `tooth-pattern-from-point-0.80.0.sc`, saved by SolidCraft 0.80.0: a disc of radius 50 and
/// height 20 with a tooth on its round side, a rectangle 8 by 10 on the plane y = 60 extruded 5 away
/// from the disc and joined, From Object on the side at (14, 48, 10) by that point alone (the design
/// names no face), and a circular pattern of the tooth, 6 about Z. 0.80.0 built the copies from that
/// point in the model the tooth had joined, where it found the tooth's own side: they started on the
/// plane y = 48, and the design holds 159374.820 mm³.
///
/// Opened, the body is kept as saved, and the rebuild says it came out differently. Undo shows it
/// rebuilt: each copy starts on the round side, as the tooth does. Any line along y through the
/// profile crosses a tooth over 5, the side's curve moved by 5, so each of the 6 adds
/// 8 × 10 × 5 = 400 to the disc's π 50² 20: 159479.633 mm³.
#[test]
fn a_pattern_of_a_tooth_0_80_0_kept_as_saved_is_rebuilt_on_the_round_side_by_undo() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/fixtures/tooth-pattern-from-point-0.80.0.sc");
    let mut s = Session { open_stale: Some(Box::new(|_| panic!("nothing view-only is shown"))), ..Session::default() };
    run(&mut s, "doc.open", json!({"path": path}));
    let part = |s: &mut Session| {
        let m = run(s, "inspect.measure", json!({}));
        let bodies = m["bodies"].as_array().unwrap();
        assert!(bodies.len() == 1 && bodies[0]["name"] == "Body1" && bodies[0]["closed"] == true, "{m}");
        bodies[0]["volume_mm3"].as_f64().unwrap()
    };
    let saved = part(&mut s);
    assert!(rel(saved, 159374.81961728068) < 1e-6, "shown as saved: {saved}");
    let said = s.settle_recheck(true);
    let line = said.iter().find(|line| line.starts_with("Body1 came out differently")).unwrap_or_else(|| panic!("{said:?}"));
    assert!(line.contains("Undo shows the rebuilt one"), "{line}");
    let kept = part(&mut s);
    assert!(rel(kept, saved) < 1e-9, "kept as saved: {kept}");
    run(&mut s, "edit.undo", json!({}));
    assert!(s.model.results.iter().all(|r| r.error.is_none()), "{:?}", s.model.results);
    let rebuilt = part(&mut s);
    let expect = PI * 50.0 * 50.0 * 20.0 + 6.0 * 8.0 * 10.0 * 5.0;
    assert!(rel(rebuilt, expect) < 1e-6, "{rebuilt} against {expect}");
}
