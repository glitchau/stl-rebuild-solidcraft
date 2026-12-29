//! A wall drawn as two outlines (issue #541): a lip's inside follows its outside by the wall's
//! thickness. Were the two sized each on its own, or only the outer one, they would cross as soon as
//! one grew alone.

use crate::profile;
use crate::program::{Constraint, Curve, Dimension, DimensionKind, Parameter, Sketch, Unit};

/// The second outline of `sketch` held inside its first by one named thickness, where it is that
/// everywhere: each of its lines as far from the outer one beside it, its arcs about their middles.
pub(super) fn follows(sketch: &mut Sketch, key: &str, params: &mut Vec<Parameter>, snap_tol: f64) {
    let [outer, inner] = &sketch.loops[..] else { return };
    let n = outer.len();
    let mut lines: Vec<(usize, usize)> = Vec::new();
    let mut arcs: Vec<(usize, usize)> = Vec::new();
    let mut thick: Option<f64> = None;
    let mut same = |t: f64| t > 0.0 && (t - *thick.get_or_insert(t)).abs() <= snap_tol.max(1e-6);
    for (j, c) in inner.iter().enumerate() {
        let beside = outer.iter().enumerate().filter_map(|(i, o)| Some((i, gap(o, c)?))).min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, _)) = beside.filter(|x| same(x.1)) else { return };
        if matches!(c, Curve::Line(_)) { &mut lines } else { &mut arcs }.push((n + j, i));
    }
    let Some(t) = thick.filter(|_| !lines.is_empty()) else { return };
    let name = super::add_param(params, format!("{key}_wall"), profile::typed(t, snap_tol), "profile.wall", Unit::Mm);
    sketch.dimensions.extend(lines.iter().map(|&(j, i)| Dimension { name: name.clone(), kind: DimensionKind::Distance, curve: i, to: Some(j), along: None }));
    sketch.constraints.extend(arcs.iter().map(|&(j, i)| Constraint::Concentric([i, j])));
}

/// How far the curve `inner` lies from `outer` beside it: two parallel lines that share some of
/// their run, or two arcs about one middle.
fn gap(outer: &Curve, inner: &Curve) -> Option<f64> {
    match (outer, inner) {
        (Curve::Line([a, b]), Curve::Line([p, q])) => {
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = d[0].hypot(d[1]);
            let at = |x: &[f64; 2]| [((x[0] - a[0]) * d[0] + (x[1] - a[1]) * d[1]) / len, ((x[0] - a[0]) * d[1] - (x[1] - a[1]) * d[0]) / len];
            let (p, q) = (at(p), at(q));
            let shared = p[0].max(q[0]).min(len) - p[0].min(q[0]).max(0.0);
            ((p[1] - q[1]).abs() <= 1e-6 * len.max(1.0) && shared > 0.0).then_some(p[1].abs())
        }
        (Curve::Arc { center: c, radius: r, .. }, Curve::Arc { center: o, radius: q, .. }) => ((c[0] - o[0]).hypot(c[1] - o[1]) <= 1e-3).then_some(r - q),
        _ => None,
    }
}
