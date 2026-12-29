//! The sizes of an outline with arcs (decision 442-p5.1). What its corners, middles and radii can
//! still do is counted: each relation and each size is taken only where it holds something that
//! nothing held yet, until the outline as a whole can only move.

use std::f64::consts::{PI, TAU};

use super::outline::{AXES, MOST, Size, is_round};
use crate::profile::{Loop, P2, Seg};
use crate::program::{Constraint, DimensionKind, SketchAxis};

/// Two places, radii or directions (as a cosine) are one within this.
const SAME: f64 = 1e-4;
/// Something is held already where a relation says this little that is new.
const NEW: f64 = 1e-3;

/// What is held so far: directions square to each other, of the outline's unknowns.
struct Held(Vec<Vec<f64>>);

impl Held {
    /// Holds `row`: whether it says something new.
    fn hold(&mut self, row: &Row, unknowns: usize) -> bool {
        let mut v = vec![0.0; unknowns];
        for &(i, x) in row {
            v[i] += x;
        }
        let norm = |v: &[f64]| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let long = norm(&v);
        if long < 1e-9 {
            return false;
        }
        // Twice over: once leaves rounding noise.
        for _ in 0..2 {
            for h in &self.0 {
                let along: f64 = h.iter().zip(&v).map(|(a, b)| a * b).sum();
                v.iter_mut().zip(h).for_each(|(x, a)| *x -= along * a);
            }
        }
        let left = norm(&v);
        if left < NEW * long {
            return false;
        }
        v.iter_mut().for_each(|x| *x /= left);
        self.0.push(v);
        true
    }
}

/// How far round an arc goes.
fn turn(s: &Seg) -> f64 {
    let Seg::Arc { c, a, b, ccw, .. } = s else { return 0.0 };
    let at = |p: &P2| (p[1] - c[1]).atan2(p[0] - c[0]);
    let round = (at(b) - at(a)).rem_euclid(TAU);
    if *ccw { round } else { TAU - round }
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn unit(v: P2) -> P2 {
    let l = v[0].hypot(v[1]).max(1e-12);
    [v[0] / l, v[1] / l]
}

/// What a relation or a size says: how it changes with each unknown it depends on.
type Row = [(usize, f64)];

/// Takes a size by its name's end, where its row says something new.
type Take<'a> = dyn FnMut(&mut Vec<Size>, &str, Size, &Row) + 'a;

struct Arc {
    curve: usize,
    c: P2,
    r: f64,
    /// Whether it runs on smoothly at each end into the curve there.
    smooth: [bool; 2],
}

/// Whether `lp` is a bent sheet's edge (decision 541-p1.1): each of its arcs runs on smoothly at both
/// ends, and turns about one middle with another as far round, a thickness further out or in.
pub fn bent_sheet(lp: &Loop) -> bool {
    let n = lp.segs.len();
    let arcs: Vec<(P2, f64, f64, bool)> = (lp.segs.iter().enumerate())
        .filter_map(|(i, s)| {
            let Seg::Arc { c, r, a, b, ccw } = s else { return None };
            let runs_on = |q: &P2, other: &Seg| matches!(other, Seg::Line { a, b } if { let (d, v) = (unit(sub(*b, *a)), unit(sub(*q, *c))); (d[0] * v[0] + d[1] * v[1]).abs() <= SAME });
            (runs_on(a, &lp.segs[(i + n - 1) % n]) && runs_on(b, &lp.segs[(i + 1) % n])).then_some((*c, *r, turn(s), *ccw))
        })
        .collect();
    let all = lp.segs.iter().filter(|s| !matches!(s, Seg::Line { .. })).count();
    let Some(thick) = arcs.first().and_then(|a| arcs.iter().find(|b| pair(a, b)).map(|b| (a.1 - b.1).abs())) else { return false };
    all == arcs.len() && arcs.iter().all(|a| arcs.iter().any(|b| pair(a, b) && ((a.1 - b.1).abs() - thick).abs() <= SAME))
}

/// Whether `lp` is fitted to a round that something else makes: a rib's foot on a cap, hollow between
/// two corners. It follows that round, so a radius of its own would part them (decision 442-p3.2).
pub fn seated(lp: &Loop) -> bool {
    let (n, round) = (lp.segs.len(), lp.signed_area().signum());
    (0..n).any(|i| {
        let Seg::Arc { c, a, b, ccw, .. } = &lp.segs[i] else { return false };
        // At a corner, the side there doesn't run on along the arc.
        let corner = |q: &P2, other: &Seg| match other {
            Seg::Line { a, b } => {
                let (d, v) = (unit(sub(*b, *a)), unit(sub(*q, *c)));
                (d[0] * v[0] + d[1] * v[1]).abs() > SAME
            }
            _ => false,
        };
        (*ccw == (round < 0.0)) && corner(a, &lp.segs[(i + n - 1) % n]) && corner(b, &lp.segs[(i + 1) % n])
    })
}

/// Whether two arcs (middle, radius, turn, way round) are the two sides of one bend.
fn pair(a: &(P2, f64, f64, bool), b: &(P2, f64, f64, bool)) -> bool {
    (0..2).all(|x| (a.0[x] - b.0[x]).abs() <= SAME) && (a.1 - b.1).abs() > SAME && (a.2 - b.2).abs() <= SAME && a.3 != b.3
}

/// The sizes of `lp`, an outline of lines and one or more arcs, and the relations between its curves.
/// `up`: the sketch's y is the world's up. `None`: a size would be no round number, there would be too
/// many, or they don't hold it all.
pub fn sizes(lp: &Loop, up: bool) -> Option<(Vec<Size>, Vec<Constraint>)> {
    let segs = &lp.segs;
    let n = segs.len();
    if n < 3 || segs.iter().any(|s| matches!(s, Seg::Circle { .. })) {
        return None;
    }
    let p: Vec<P2> = segs.iter().map(Seg::start).collect();
    let next = |i: usize| (i + 1) % n;
    let before = |i: usize| (i + n - 1) % n;
    if (0..n).any(|i| (0..2).any(|k| (segs[i].end()[k] - p[next(i)][k]).abs() > SAME)) {
        return None;
    }
    let mut arcs: Vec<Arc> = segs.iter().enumerate().filter_map(|(curve, s)| if let Seg::Arc { c, r, .. } = s { Some(Arc { curve, c: *c, r: *r, smooth: [false; 2] }) } else { None }).collect();
    if arcs.is_empty() {
        return None;
    }
    // The unknowns: each corner's x and y, then each arc's middle and radius.
    let unknowns = 2 * n + 3 * arcs.len();
    let mid = |k: usize, axis: usize| 2 * n + 3 * k + axis;
    let radius = |k: usize| 2 * n + 3 * k + 2;
    let mut held = Held(Vec::new());
    let mut hold = |row: &Row| held.hold(row, unknowns);
    let mut relations = Vec::new();

    // What the drawing itself says: an arc's ends are on it, and a level side stays level.
    for (k, a) in arcs.iter().enumerate() {
        for i in [a.curve, next(a.curve)] {
            let v = sub(p[i], a.c);
            hold(&[(2 * i, v[0]), (2 * i + 1, v[1]), (mid(k, 0), -v[0]), (mid(k, 1), -v[1]), (radius(k), -a.r)]);
        }
    }
    let runs: Vec<Option<usize>> = (0..n).map(|i| if matches!(segs[i], Seg::Line { .. }) { (0..2).find(|&axis| (p[i][1 - axis] - p[next(i)][1 - axis]).abs() <= 1e-6) } else { None }).collect();
    for (i, run) in runs.iter().enumerate() {
        if let Some(axis) = run {
            hold(&[(2 * i + 1 - axis, 1.0), (2 * next(i) + 1 - axis, -1.0)]);
        }
    }
    // Smooth joins, at the start of curve `i`.
    let of = |arcs: &[Arc], i: usize| arcs.iter().position(|a| a.curve == i);
    for i in 0..n {
        let (a, b) = (before(i), i);
        let row = match (of(&arcs, a), of(&arcs, b)) {
            (None, None) => continue,
            (Some(j), Some(k)) => {
                let (u, v) = (unit(sub(p[i], arcs[j].c)), unit(sub(p[i], arcs[k].c)));
                if (u[0] * v[1] - u[1] * v[0]).abs() > SAME {
                    continue;
                }
                let (u, v) = (sub(p[i], arcs[j].c), sub(p[i], arcs[k].c));
                vec![(2 * i, v[1] - u[1]), (2 * i + 1, u[0] - v[0]), (mid(j, 0), -v[1]), (mid(j, 1), v[0]), (mid(k, 0), u[1]), (mid(k, 1), -u[0])]
            }
            (j, k) => {
                let (k, line) = if let Some(k) = k { (k, a) } else { (j?, b) };
                let (s, e) = (line, next(line));
                let long = sub(p[e], p[s]);
                let (d, v) = (unit(long), sub(p[i], arcs[k].c));
                if (d[0] * unit(v)[0] + d[1] * unit(v)[1]).abs() > SAME {
                    continue;
                }
                let l = long[0].hypot(long[1]);
                (0..2).flat_map(|x| [(2 * i + x, d[x]), (mid(k, x), -d[x]), (2 * e + x, v[x] / l), (2 * s + x, -v[x] / l)]).collect()
            }
        };
        for (arc, end) in [(of(&arcs, a), 1), (of(&arcs, b), 0)] {
            if let Some(k) = arc {
                arcs[k].smooth[end] = true;
            }
        }
        if hold(&row) {
            relations.push(Constraint::Tangent([a, b]));
        }
    }
    // Sides as far to either side of the sketch's own axis stay so.
    for i in 0..n {
        for j in 0..i {
            if let (Some(a), Some(b)) = (runs[i], runs[j])
                && a == b
                && p[i][1 - a].abs() > SAME
                && (p[i][1 - a] + p[j][1 - a]).abs() <= 1e-6
                && hold(&[(2 * i + 1 - a, 1.0), (2 * j + 1 - a, 1.0)])
            {
                relations.push(Constraint::Symmetric { curves: [j, i], about: AXES[a] });
            }
        }
    }
    // Arcs with one middle, and of one radius.
    for k in 0..arcs.len() {
        for j in 0..k {
            if (0..2).all(|x| (arcs[k].c[x] - arcs[j].c[x]).abs() <= SAME) {
                let row = |x: usize| [(mid(k, x), 1.0), (mid(j, x), -1.0)];
                // One or both: the drawing takes them as one relation.
                if hold(&row(0)) | hold(&row(1)) {
                    relations.push(Constraint::Concentric([arcs[j].curve, arcs[k].curve]));
                }
            }
            if (arcs[k].r - arcs[j].r).abs() <= SAME && hold(&[(radius(k), 1.0), (radius(j), -1.0)]) {
                relations.push(Constraint::Equal([arcs[j].curve, arcs[k].curve]));
            }
        }
    }
    // Where no side says where an arc's middle is, the sketch's origin does (a retaining ring): on one
    // of its axes it stays there.
    let level = |axis: usize| runs.contains(&Some(1 - axis));
    for axis in (0..2).filter(|&axis| !level(axis)) {
        for (k, a) in arcs.iter().enumerate() {
            if a.c[axis].abs() <= SAME && hold(&[(mid(k, axis), 1.0)]) {
                relations.push(Constraint::Centered { curve: a.curve, on: AXES[1 - axis] });
            }
        }
    }
    // Corners at one place along an axis.
    for axis in 0..2 {
        for i in 0..n {
            for j in 0..i {
                if (p[i][axis] - p[j][axis]).abs() <= 1e-6 && hold(&[(2 * i + axis, 1.0), (2 * j + axis, -1.0)]) {
                    relations.push(Constraint::Level { ends: [before(i), before(j)], along: AXES[axis] });
                }
            }
        }
    }

    let mut out: Vec<Size> = Vec::new();
    let base = |axis: usize| if axis == 0 { "length" } else if up { "height" } else { "width" };
    let mut take = |out: &mut Vec<Size>, what: &str, size: Size, row: &Row| {
        if (size.kind == DimensionKind::Angle || is_round(size.value)) && size.value > SAME && hold(row) {
            let k = out.iter().filter(|s| s.name == what || s.name.starts_with(&format!("{what}_"))).count();
            out.push(Size { name: if k == 0 { what.to_string() } else { format!("{what}_{}", k + 1) }, ..size });
        }
    };
    let plain = |kind, curve, to, along, value| Size { name: String::new(), kind, curve, to, along, value };
    // Half round or more has a diameter, a boss's or a bore's, also where a gap parts it.
    // A bend has its inside radius and the sheet's thickness: the outside follows.
    let sheet = bent_sheet(lp);
    let inside = |a: &Arc| !arcs.iter().any(|b| (0..2).all(|x| (a.c[x] - b.c[x]).abs() <= SAME) && b.r < a.r - SAME);
    let thick = arcs.iter().find(|a| sheet && inside(a)).and_then(|a| arcs.iter().find(|b| b.r > a.r + SAME && (0..2).all(|x| (a.c[x] - b.c[x]).abs() <= SAME)).map(|b| b.r - a.r));
    for (k, a) in arcs.iter().enumerate().filter(|(_, a)| !sheet || inside(a)) {
        let whole: f64 = arcs.iter().filter(|b| (0..2).all(|x| (a.c[x] - b.c[x]).abs() <= SAME) && (a.r - b.r).abs() <= SAME).map(|b| turn(&segs[b.curve])).sum();
        let (what, kind, value) = if whole >= PI - 1e-6 { ("diameter", DimensionKind::Diameter, 2.0 * a.r) } else { ("radius", DimensionKind::Radius, a.r) };
        take(&mut out, what, plain(kind, a.curve, None, None, value), &[(radius(k), 1.0)]);
    }
    // The corners whose place along each axis a side sets, by that place.
    let sides: Vec<Vec<usize>> = (0..2)
        .map(|axis| {
            let mut own: Vec<usize> = (0..n).filter(|&i| runs[i] == Some(1 - axis)).collect();
            own.sort_by(|&i, &j| p[i][axis].total_cmp(&p[j][axis]));
            own
        })
        .collect();
    // From the end of the side before corner `i` to that before `j`, or that side's own length.
    let run = |i: usize, j: usize, axis: usize| {
        let value = (p[i][axis] - p[j][axis]).abs();
        let line = [(i, j), (j, i)].into_iter().find(|&(s, e)| next(s) == e && runs[s] == Some(axis));
        let size = match line {
            Some((s, _)) => plain(DimensionKind::Length, s, None, None, value),
            None => plain(DimensionKind::Distance, before(i), Some(before(j)), Some(AXES[axis]), value),
        };
        (size, [(2 * i + axis, 1.0), (2 * j + axis, -1.0)])
    };
    // Over all.
    for axis in 0..2 {
        if let (Some(&i), Some(&j)) = (sides[axis].last(), sides[axis].first()) {
            // By a side that long, where there is one.
            let whole = (0..n).find(|&s| runs[s] == Some(axis) && ((p[s][axis] - p[next(s)][axis]).abs() - (p[i][axis] - p[j][axis]).abs()).abs() <= 1e-6);
            let (size, row) = whole.map_or_else(|| run(i, j, axis), |s| run(s, next(s), axis));
            take(&mut out, base(axis), size, &row);
        } else if let Some(s) = (0..n).filter(|&s| runs[s] == Some(axis)).max_by(|&s, &t| (p[s][axis] - p[next(s)][axis]).abs().total_cmp(&(p[t][axis] - p[next(t)][axis]).abs())) {
            // An arm's foot, whose slanted sides run on to a round end.
            let (size, row) = run(s, next(s), axis);
            take(&mut out, base(axis), size, &row);
        }
    }
    // Where an arc's middle is, from the side nearest the sketch's own axis: a boss's or a bore's, then
    // (last of all) a rounded corner's and what is left.
    let middles = |out: &mut Vec<Size>, take: &mut Take, last: bool| {
        for (k, a) in arcs.iter().enumerate() {
            // A round end, not a rounded corner: a tapered arm's turns a little less than half round.
            let end = turn(&segs[a.curve]) >= 2.0 * PI / 3.0;
            if !last && a.smooth == [true; 2] && !end {
                continue;
            }
            for axis in 0..2 {
                if !level(axis) {
                    // As far from the origin as another, by one name.
                    let same = out.iter().find(|s| s.kind == DimensionKind::Middle && s.to.is_none() && (s.value - a.c[axis].abs()).abs() <= SAME).map(|s| s.name.clone());
                    let count = out.len();
                    let what = if axis == 1 && up { "center_height" } else { "center_offset" };
                    take(out, what, plain(DimensionKind::Middle, a.curve, None, Some(AXES[axis]), a.c[axis].abs()), &[(mid(k, axis), 1.0)]);
                    if let (Some(name), true) = (same, out.len() > count) {
                        out[count].name = name;
                    }
                    continue;
                }
                let Some(&i) = sides[axis].iter().min_by(|&&i, &&j| p[i][axis].abs().total_cmp(&p[j][axis].abs())) else { continue };
                // One on the sketch's own axis is there by what is as far to either side.
                if !last && a.c[axis].abs() <= SAME {
                    continue;
                }
                let what = if axis == 1 && up { "center_height" } else { "center_offset" };
                take(out, what, plain(DimensionKind::Middle, a.curve, Some(before(i)), Some(AXES[axis]), (a.c[axis] - p[i][axis]).abs()), &[(mid(k, axis), 1.0), (2 * i + axis, -1.0)]);
            }
        }
    };
    middles(&mut out, &mut take, false);
    // Between two sides, the nearest first.
    let mut between: Vec<(f64, usize, usize, usize)> = Vec::new();
    for (axis, own) in sides.iter().enumerate() {
        for (at, &i) in own.iter().enumerate() {
            between.extend(own[..at].iter().map(|&j| ((p[i][axis] - p[j][axis]).abs(), i, j, axis)));
        }
    }
    // A side's own length where the two are its ends.
    let own_length = |i: usize, j: usize, axis: usize| {
        let ends = |i: usize| [i, next(i)];
        ends(i).into_iter().flat_map(|a| ends(j).map(|b| (a, b))).find(|&(a, b)| (next(a) == b && runs[a] == Some(axis)) || (next(b) == a && runs[b] == Some(axis))).unwrap_or((i, j))
    };
    between.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, i, j, axis) in between {
        let (i, j) = own_length(i, j, axis);
        let (size, row) = run(i, j, axis);
        let what = if thick.is_some_and(|t| (t - size.value).abs() <= SAME) { "thickness" } else { base(axis) };
        take(&mut out, what, size, &row);
    }
    // A slanted side's angle, or how far it runs each way.
    for i in (0..n).filter(|&i| runs[i].is_none() && matches!(segs[i], Seg::Line { .. })) {
        let v = sub(p[next(i)], p[i]);
        let from_x = v[1].abs().atan2(v[0].abs()).to_degrees();
        let (deg, along) = if from_x <= 45.0 { (from_x, SketchAxis::XAxis) } else { (90.0 - from_x, SketchAxis::YAxis) };
        let whole = (2.0 * deg).round() / 2.0;
        if whole >= 0.5 && (deg - whole).abs() <= super::outline::ROUND_DEG && !(is_round(v[0]) && is_round(v[1])) {
            let d = unit(v);
            let e = next(i);
            take(&mut out, "angle", plain(DimensionKind::Angle, i, None, Some(along), whole), &[(2 * e, -d[1]), (2 * e + 1, d[0]), (2 * i, d[1]), (2 * i + 1, -d[0])]);
        }
        // Where it meets an arc follows from both, so a number nearly round there is chance.
        let met = of(&arcs, before(i)).or(of(&arcs, next(i))).is_some();
        for axis in 0..2 {
            let (size, row) = run(next(i), i, axis);
            if !met || (size.value * 100.0 - (size.value * 100.0).round()).abs() <= 5e-3 {
                take(&mut out, base(axis), size, &row);
            }
        }
    }
    middles(&mut out, &mut take, true);
    // Now it can only move, along x and along y.
    for axis in 0..2 {
        let all: Vec<(usize, f64)> = (0..n).map(|i| (2 * i + axis, 1.0)).chain((0..arcs.len()).map(|k| (mid(k, axis), 1.0))).collect();
        hold(&all);
    }
    (held.0.len() == unknowns && !out.is_empty() && out.len() <= MOST).then_some((out, relations))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(a: P2, b: P2) -> Seg {
        Seg::Line { a, b }
    }

    fn named(lp: &Loop) -> Vec<(String, f64)> {
        sizes(lp, true).unwrap().0.into_iter().map(|s| (s.name, (s.value * 1e6).round() / 1e6)).collect()
    }

    fn list(own: &[(&str, f64)]) -> Vec<(String, f64)> {
        own.iter().map(|s| (s.0.to_string(), s.1)).collect()
    }

    #[test]
    fn a_tapered_arm_with_a_round_end_has_its_foots_length() {
        // Golden caster-fork: a foot of 30 whose sides run on to a round of 9, 38 away.
        let (x, y) = (8.893_710_875, -39.379_096_398);
        let arm = Loop { segs: vec![line([-15.0, 0.0], [-x, y]), Seg::Arc { c: [0.0, -38.0], r: 9.0, a: [-x, y], b: [x, y], ccw: true }, line([x, y], [15.0, 0.0]), line([15.0, 0.0], [-15.0, 0.0])] };
        assert_eq!(named(&arm), list(&[("radius", 9.0), ("length", 30.0), ("center_height", 38.0)]));
        assert!(!seated(&arm));
    }

    #[test]
    fn where_a_slant_meets_an_arc_is_no_size() {
        // v-crank: an arm that narrows from 18 onto a boss of 16, 80 away, meets it 76.2992 along.
        let (x, y) = (76.299_169, 7.092_521);
        let arm = Loop { segs: vec![line([x, -y], [0.0, -9.0]), line([0.0, -9.0], [0.0, 9.0]), line([0.0, 9.0], [x, y]), Seg::Arc { c: [80.0, 0.0], r: 8.0, a: [x, y], b: [x, -y], ccw: false }] };
        assert!(sizes(&arm, false).is_none());
    }

    #[test]
    fn a_rib_on_a_round_is_seated_on_it() {
        // Golden bottle-cap: a rib 1.2 wide from a cap of 17 out to 18.2.
        let x = (17.0f64 * 17.0 - 0.36).sqrt();
        let rib = Loop { segs: vec![line([x, -0.6], [18.2, -0.6]), line([18.2, -0.6], [18.2, 0.6]), line([18.2, 0.6], [x, 0.6]), Seg::Arc { c: [0.0, 0.0], r: 17.0, a: [x, 0.6], b: [x, -0.6], ccw: false }] };
        assert!(seated(&rib) && seated(&rib.reversed()));
        assert!(!seated(&pillow()));
    }

    /// Golden pillow-block: a foot 80 long and 10 high, and a round top of 18 about a bore 28 up.
    fn pillow() -> Loop {
        Loop {
            segs: vec![
                line([-40.0, 0.0], [-40.0, 10.0]),
                line([-40.0, 10.0], [-18.0, 10.0]),
                line([-18.0, 10.0], [-18.0, 28.0]),
                Seg::Arc { c: [0.0, 28.0], r: 18.0, a: [-18.0, 28.0], b: [18.0, 28.0], ccw: false },
                line([18.0, 28.0], [18.0, 10.0]),
                line([18.0, 10.0], [40.0, 10.0]),
                line([40.0, 10.0], [40.0, 0.0]),
                line([40.0, 0.0], [-40.0, 0.0]),
            ],
        }
    }

    #[test]
    fn a_pillow_block_has_its_radius_length_center_and_foot() {
        assert_eq!(named(&pillow()), list(&[("diameter", 36.0), ("length", 80.0), ("height", 10.0), ("center_height", 28.0)]));
        // It stays about the sketch's middle.
        let relations = sizes(&pillow(), true).unwrap().1;
        assert!(relations.iter().any(|c| matches!(c, Constraint::Symmetric { about: SketchAxis::YAxis, .. })), "{relations:?}");
        assert!(relations.contains(&Constraint::Tangent([2, 3])), "{relations:?}");
    }

    /// Golden sheet-tab: 1.5 thick, 40 long and bent up 25 high, 1.5 inside its bend.
    fn tab() -> Loop {
        Loop {
            segs: vec![
                line([-20.0, 0.0], [17.0, 0.0]),
                Seg::Arc { c: [17.0, 3.0], r: 3.0, a: [17.0, 0.0], b: [20.0, 3.0], ccw: true },
                line([20.0, 3.0], [20.0, 25.0]),
                line([20.0, 25.0], [18.5, 25.0]),
                line([18.5, 25.0], [18.5, 3.0]),
                Seg::Arc { c: [17.0, 3.0], r: 1.5, a: [18.5, 3.0], b: [17.0, 1.5], ccw: false },
                line([17.0, 1.5], [-20.0, 1.5]),
                line([-20.0, 1.5], [-20.0, 0.0]),
            ],
        }
    }

    #[test]
    fn a_bent_sheet_has_its_inside_radius_and_one_thickness() {
        assert!(bent_sheet(&tab()) && !bent_sheet(&pillow()));
        assert_eq!(named(&tab()), list(&[("radius", 1.5), ("length", 40.0), ("height", 25.0), ("thickness", 1.5)]));
    }

    #[test]
    fn a_slotted_clamp_has_its_slot_and_its_bore() {
        // Golden clamp-block: a bore of 6 in a block of 50 by 40, open at the top by a slot of 2.
        let y = 20.0 + 35f64.sqrt();
        let clamp = Loop {
            segs: vec![
                Seg::Arc { c: [25.0, 20.0], r: 6.0, a: [26.0, y], b: [24.0, y], ccw: false },
                line([24.0, y], [24.0, 40.0]),
                line([24.0, 40.0], [0.0, 40.0]),
                line([0.0, 40.0], [0.0, 0.0]),
                line([0.0, 0.0], [50.0, 0.0]),
                line([50.0, 0.0], [50.0, 40.0]),
                line([50.0, 40.0], [26.0, 40.0]),
                line([26.0, 40.0], [26.0, y]),
            ],
        };
        assert_eq!(named(&clamp), list(&[("diameter", 12.0), ("length", 50.0), ("height", 40.0), ("center_offset", 25.0), ("center_height", 20.0), ("length_2", 2.0)]));
    }

    #[test]
    fn a_ring_of_arcs_alone_is_placed_from_the_origin() {
        // An outside edge of 25 set 1 back, a bore of 18.6 about the origin, and two round lugs.
        let (o, r, q) = ([-1.0, 0.0], 12.5, 3.0);
        let lug = [9.43, 5.67];
        // Where two circles meet, on the side `way`.
        let meet = |c: P2, r: f64, d: P2, q: f64, way: f64| {
            let v = sub(d, c);
            let l = v[0].hypot(v[1]);
            let along = (l * l + r * r - q * q) / (2.0 * l);
            let across = (r * r - along * along).sqrt() * way;
            [c[0] + (v[0] * along - v[1] * across) / l, c[1] + (v[1] * along + v[0] * across) / l]
        };
        let (out, inn) = (meet(o, r, lug, q, 1.0), meet([0.0; 2], 9.3, lug, q, -1.0));
        let down = |p: P2| [p[0], -p[1]];
        let ring = Loop {
            segs: vec![
                Seg::Arc { c: lug, r: q, a: inn, b: out, ccw: true },
                Seg::Arc { c: o, r, a: out, b: down(out), ccw: true },
                Seg::Arc { c: down(lug), r: q, a: down(out), b: down(inn), ccw: true },
                Seg::Arc { c: [0.0; 2], r: 9.3, a: down(inn), b: inn, ccw: false },
            ],
        };
        let own = named(&ring);
        for size in list(&[("diameter", 25.0), ("diameter_2", 18.6), ("center_offset", 9.43), ("center_offset_2", 1.0), ("center_offset_3", 5.67)]) {
            assert!(own.iter().any(|s| s.1 == size.1), "{size:?} in {own:?}");
        }
        // The two lugs share their sizes' names.
        assert_eq!(own.iter().filter(|s| s.1 == 9.43).map(|s| &s.0).collect::<std::collections::BTreeSet<_>>().len(), 1, "{own:?}");
    }

    #[test]
    fn an_outline_that_is_no_round_size_is_left_unnamed() {
        let mut odd = pillow();
        for s in &mut odd.segs {
            let by = |q: &mut P2| *q = [q[0] * 1.012_34, q[1] * 1.012_34];
            match s {
                Seg::Line { a, b } => [a, b].into_iter().for_each(by),
                Seg::Arc { c, r, a, b, .. } => {
                    [c, a, b].into_iter().for_each(by);
                    *r *= 1.012_34;
                }
                Seg::Circle { .. } => {}
            }
        }
        assert!(sizes(&odd, true).is_none());
        // Lines alone are sized elsewhere.
        assert!(sizes(&Loop { segs: vec![line([0.0, 0.0], [9.0, 0.0]), line([9.0, 0.0], [0.0, 5.0]), line([0.0, 5.0], [0.0, 0.0])] }, true).is_none());
    }
}
