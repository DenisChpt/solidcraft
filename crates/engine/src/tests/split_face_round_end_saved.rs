use super::*;

/// The body P's volume and the number of faces it shows.
#[track_caller]
fn slot_holds(s: &mut Session, when: &str, volume: f64, faces: u64) {
    let m = run(s, "inspect.measure", json!({}));
    let bodies = m["bodies"].as_array().unwrap();
    assert!(bodies.len() == 1 && bodies[0]["name"] == "P" && bodies[0]["closed"] == true, "{when}: {m}");
    let (v, f) = (bodies[0]["volume_mm3"].as_f64().unwrap(), bodies[0]["faces"].as_u64().unwrap());
    assert!(rel(v, volume) < 1e-6 && f == faces, "{when}: {v}, {f} faces, against {volume}, {faces}");
}

/// #46494: `split-face-round-end-in-two-0.80.0.sc`, saved by SolidCraft 0.80.0, is a box 20 x 8 x 10
/// with a cylinder of radius 4 joined at the middle of each short side, its round end at x = 10
/// split at z = 5.5 with one pick and shelled 1 open above the split. The seam of the cylinder runs
/// down that end, which the part holds in two faces on one surface, and 0.80.0 split only the
/// picked one: the Shell opened the end below the split too.
///
/// The solid holds `10 (20 x 8 + 16 pi)`. With `d = 4 - 1`, a closed section of its hollow is
/// `20 x 2d + pi d^2`, and an open one has the half disc of radius 4 between the inner walls
/// y = -+d in place of the half disc of radius d: `20 x 2d + pi d^2 / 2 + 8 pi - (16 acos(d / 4) - d
/// sqrt(16 - d^2))`. As saved the hollow is open from z = 1 to 9, 857.508. Rebuilt, it is closed up
/// to the split and open above it, 890.668, in the 14 faces a pick on each piece gives: the end
/// below the split, its inside and the rim between them are three more.
///
/// The design opens as saved, the rebuild says P came out differently and keeps it, and Undo
/// shows it rebuilt.
#[test]
fn a_round_end_0_80_0_split_in_one_of_its_two_pieces_is_split_whole_when_rebuilt() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/fixtures/split-face-round-end-in-two-0.80.0.sc");
    let mut s = Session { open_stale: Some(Box::new(|_| panic!("nothing view-only is shown"))), ..Session::default() };
    run(&mut s, "doc.open", json!({"path": path}));
    let d = 3.0_f64;
    let closed = 20.0 * 2.0 * d + PI * d * d;
    let open = 20.0 * 2.0 * d + PI * d * d / 2.0 + 8.0 * PI - (16.0 * (d / 4.0).det_acos() - d * (16.0 - d * d).sqrt());
    let solid = 10.0 * (20.0 * 8.0 + 16.0 * PI);
    let (saved, rebuilt) = (solid - 8.0 * open, solid - (4.5 * closed + 3.5 * open));
    slot_holds(&mut s, "shown as saved", saved, 11);
    let said = s.settle_recheck(true).join(" ");
    assert!(said.contains("P came out differently"), "{said}");
    slot_holds(&mut s, "kept as saved", saved, 11);
    run(&mut s, "edit.undo", json!({}));
    assert!(s.model.results.iter().all(|r| r.error.is_none()), "{:?}", s.model.results);
    slot_holds(&mut s, "rebuilt", rebuilt, 14);
}
