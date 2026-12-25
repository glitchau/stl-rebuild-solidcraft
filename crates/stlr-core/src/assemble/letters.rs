//! Lettering is cut last (decision 9-p16c.2): one sketch and one cut for all the letters on a flat.

use super::{Gap, Tree, add_param, curves, face_pick, leave_out, leftovers, plane, regions, round6, typed_prism};
use crate::profile;
use crate::program::{Explains, Extent, ExtentDirection, Feature, Op, Operation, Size, Sketch, Unit};
use crate::recognise::Part;
use crate::recognise::lettering::Lettering;

/// Adds each of `lettering` to `t` as its last cuts. A round or chamfer read between a letter's own
/// sides is in its outline already, and goes.
pub(super) fn cut_last(part: &Part, t: &mut Tree, lettering: &[Lettering]) {
    if t.program.features.is_empty() || lettering.is_empty() {
        return;
    }
    let all: Vec<u32> = lettering.iter().flat_map(|l| l.faces.iter().copied()).collect();
    let own: Vec<String> = t
        .program
        .features
        .iter()
        .filter(|f| matches!(f.op, Op::Fillet(_) | Op::Chamfer(_)))
        .filter(|f| f.explains.as_ref().is_some_and(|e| !e.faces.is_empty() && e.faces.iter().all(|x| all.contains(x))))
        .map(|f| f.id.clone())
        .collect();
    if !own.is_empty() {
        t.program = leave_out(&t.program, &own).0;
        t.kinds.retain(|k| !own.contains(&k.0));
    }
    let snap_tol = (0.2 * part.tol).min(0.01);
    let move_tol = 0.5 * part.tol;
    for (k, l) in lettering.iter().enumerate() {
        let label = if lettering.len() == 1 { "Lettering".to_string() } else { format!("Lettering {}", k + 1) };
        let cuts: Vec<_> = l.letters.iter().map(|p| typed_prism(p, snap_tol, move_tol)).collect();
        let Some(first) = cuts.first() else { continue };
        let Some(to) = first.to else { continue };
        let loops = cuts.iter().flat_map(|p| std::iter::once(&p.outer).chain(&p.islands)).map(curves).collect();
        let mut sk = Sketch::new(plane(first.frame.normal, first.frame.x, first.frame.y, first.sketch), loops);
        sk.name = Some(format!("{label} sketch"));
        sk.group = true;
        sk.face = first.face_point.map(|q| face_pick(q, first.frame.normal, first.sketch, move_tol));
        sk.regions = cuts.iter().filter_map(|p| p.outer.region_point(&p.islands)).map(|q| q.map(round6)).collect();
        if sk.regions.len() < cuts.len() {
            continue;
        }
        let depth = add_param(&mut t.program.parameters, format!("{}_depth", label.to_lowercase().replace(' ', "_")), profile::typed((to - first.sketch).abs(), snap_tol), "extent.distance", Unit::Mm);
        let extent = Extent { distance: Some(Size::Expr(depth)), direction: if to > first.sketch { ExtentDirection::Positive } else { ExtentDirection::Negative }, ..Default::default() };
        let area: f64 = l.faces.iter().map(|&f| part.area(f)).sum();
        let explains = Explains { faces: l.faces.clone(), area_mm2: (area * 100.0).round() / 100.0, sharp_edges: Vec::new() };
        t.program.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Extrude { sketch: sk, extent, operation: Operation::Cut }, explains: Some(explains), confidence: 0.9 });
        t.kinds.push((label, "pocket"));
        made(part, t, &l.faces);
    }
}

/// Takes `faces` out of `t`'s gaps, and counts them as explained.
fn made(part: &Part, t: &mut Tree, faces: &[u32]) {
    let whole = part.model.faces.iter().map(|f| f.area).sum::<f64>().max(1e-12);
    let (touched, mut gaps): (Vec<Gap>, Vec<Gap>) = std::mem::take(&mut t.gaps).into_iter().partition(|g| g.faces.iter().any(|f| faces.contains(f)));
    let (gone, left): (Vec<u32>, Vec<u32>) = touched.iter().flat_map(|g| g.faces.iter().copied()).partition(|f| faces.contains(f));
    t.explained = (t.explained + gone.iter().map(|&f| part.area(f)).sum::<f64>() / whole).min(1.0);
    gaps.extend(regions(part, &left));
    gaps.sort_by(|a, b| b.area.total_cmp(&a.area));
    t.program.leftovers = leftovers(&gaps);
    t.gaps = gaps;
}
