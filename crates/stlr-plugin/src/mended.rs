//! The faults mended in the STL a run reads (#432): done where it is loaded, and told in the reply.

use std::cell::RefCell;

use serde_json::{Value, json};
use stlr_core::mend::{self, Mended, Opening};
use stlr_core::mesh::Mesh;

use crate::craft::plugin::types::PluginError;
use crate::rebuild::round3;

/// The holes a reply lists.
const LISTED: usize = 20;

thread_local! {
    static LAST: RefCell<Mended> = RefCell::new(Mended::default());
}

/// How close two points of open edges are to be one: a tenth of the tolerance.
pub fn near(params: &Value) -> f64 {
    0.1 * params.get("tolerance").and_then(Value::as_f64).filter(|t| *t > 0.0).unwrap_or(0.05)
}

/// Mends the STL just loaded.
pub fn mend(mesh: &mut Mesh, params: &Value) {
    let done = mend::mend(mesh, near(params));
    LAST.with(|l| *l.borrow_mut() = done);
}

/// Adds what was mended to the reply: `mended`, and a note before the others.
pub fn tell(reply: &mut Value) {
    LAST.with(|l| {
        let done = l.borrow();
        if done.nothing() || !reply.is_object() {
            return;
        }
        reply["mended"] = json!({
            "copies_removed": done.copies,
            "triangles_turned": done.turned,
            "points_joined": done.joined,
            "holes_closed": done.holes.len(),
            "holes": done.holes.iter().take(LISTED).map(hole).collect::<Vec<_>>(),
        });
        if let Some(notes) = reply["notes"].as_array_mut() {
            notes.insert(0, json!(note(&done)));
        }
    });
}

fn hole(h: &Opening) -> Value {
    json!({"edges": h.edges, "at": round3(h.at), "size_mm": round3(h.size), "area_mm2": h.area.map(|a| (a * 1e3).round() / 1e3)})
}

fn note(done: &Mended) -> String {
    let count = |n: usize, one: &str, many: &str| (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { many }));
    let did = [
        count(done.copies, "triangle that was there twice was removed", "triangles that were there twice were removed"),
        count(done.turned, "triangle that faced the wrong way was turned", "triangles that faced the wrong way were turned"),
        count(done.joined, "point was joined to the one beside it", "points were joined to those beside them"),
        count(done.holes.len(), "hole was closed", "holes were closed"),
    ];
    let largest = done.holes.iter().max_by(|a, b| a.area.unwrap_or(0.0).total_cmp(&b.area.unwrap_or(0.0)));
    let at = largest.map_or(String::new(), |h| format!(", the largest of {:.3} mm2 around {:?}", h.area.unwrap_or(0.0), round3(h.at)));
    format!("the STL had small faults, which were mended before it was read: {}{at}. The check compares with the mended STL", did.into_iter().flatten().collect::<Vec<_>>().join("; "))
}

/// Why a mesh that isn't closed is refused: where its largest opening is.
pub fn not_closed(mesh: &Mesh) -> PluginError {
    let stats = mesh.stats();
    let open = mend::openings(mesh);
    let place = open.first().map_or(String::new(), |h| {
        let [x, y, z] = round3(h.size);
        let more = if open.len() > 1 { format!("{} openings, the largest", open.len()) } else { "an opening".to_string() };
        format!(": {more} of {} edges and {x} x {y} x {z} mm, around {:?}", h.edges, round3(h.at))
    });
    PluginError::Unsupported(format!(
        "the STL's surface is not closed ({} open, {} non-manifold, {} flipped edges){place}. Small faults are mended, and this is more than that; repair it first",
        stats.open_edges, stats.nonmanifold_edges, stats.misoriented_edges
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reply_says_what_was_mended_and_a_clean_stl_says_nothing() {
        let mut reply = json!({"notes": ["another"]});
        LAST.with(|l| *l.borrow_mut() = Mended::default());
        tell(&mut reply);
        assert_eq!(reply, json!({"notes": ["another"]}));
        let hole = Opening { edges: 3, at: [1.0, 2.0, 3.0], size: [1.0, 1.0, 0.0], area: Some(0.5) };
        LAST.with(|l| *l.borrow_mut() = Mended { turned: 2, holes: vec![hole], ..Mended::default() });
        tell(&mut reply);
        assert_eq!((&reply["mended"]["holes_closed"], &reply["mended"]["holes"][0]["edges"]), (&json!(1), &json!(3)));
        assert_eq!(reply["notes"][0], json!("the STL had small faults, which were mended before it was read: 2 triangles that faced the wrong way were turned; 1 hole was closed, the largest of 0.500 mm2 around [1.0, 2.0, 3.0]. The check compares with the mended STL"));
        LAST.with(|l| *l.borrow_mut() = Mended::default());
    }

    #[test]
    fn a_refusal_says_where_the_largest_opening_is() {
        // A box of 10 x 10 x 5 mm without its top.
        let p = |k: usize, z: f64| [[0.0, 0.0, z], [10.0, 0.0, z], [10.0, 10.0, z], [0.0, 10.0, z]][k];
        let sides = (0..4).flat_map(|k| { let n = (k + 1) % 4; [[p(k, 0.0), p(n, 0.0), p(n, 5.0)], [p(k, 0.0), p(n, 5.0), p(k, 5.0)]] });
        let triangles = sides.chain([[p(0, 0.0), p(2, 0.0), p(1, 0.0)], [p(0, 0.0), p(3, 0.0), p(2, 0.0)]]).collect();
        let mut mesh = Mesh::weld(&stlr_core::stl::Soup { triangles, ascii: false }, 1e-9);
        mend(&mut mesh, &json!({}));
        let PluginError::Unsupported(why) = not_closed(&mesh) else { panic!("a refusal") };
        assert!(why.contains("an opening of 4 edges and 10.0 x 10.0 x 0.0 mm, around [5.0, 5.0, 5.0]") || why.contains("an opening of 4 edges and 10 x 10 x 0 mm, around [5.0, 5.0, 5.0]"), "{why}");
    }
}
