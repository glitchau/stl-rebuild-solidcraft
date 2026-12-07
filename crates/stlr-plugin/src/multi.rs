//! Milestone M4: parts made from several sides. The main direction is built the 2.5D way (each
//! slab's fullest section, since features from other sides only take material away); then, side
//! by side, the openings the STL has from that side and the rebuild doesn't (cross holes, side
//! pockets) become Hole and pocket features. Each side is kept only if it brings the rebuild
//! closer to the STL.

use serde_json::{Value, json};
use stlr_core::prism::{self, Direction};
use stlr_core::geom;
use stlr_core::profile::{Loop, P2, Seg};
use stlr_core::recipe::{self, Options, SlabSection};

use crate::features::{self, Params, step};
use crate::host;
use crate::rebuild::NO_ARCS;
use crate::rebuild::{self, Built, Context};

/// The heights (fractions of a slab) its section is read at in the main direction.
const SAMPLES: [f64; 3] = [0.5, 0.2, 0.8];
/// Heights read along the other sides. More than the main side's: across a round bar the
/// sections at 0.5, 0.2 and 0.8 can have the same area (golden cross-drilled, 910 mm² each),
/// and the middle one, which a cross hole from another side cuts, won the tie.
const SIDE_SAMPLES: [f64; 5] = [0.5, 0.35, 0.65, 0.2, 0.8];

pub fn axis_name(d: [f64; 3]) -> String {
    match d {
        [1.0, 0.0, 0.0] => "X".into(),
        [0.0, 1.0, 0.0] => "Y".into(),
        [0.0, 0.0, 1.0] => "Z".into(),
        _ => format!("({:.2}, {:.2}, {:.2})", d[0], d[1], d[2]),
    }
}

/// The STL's sections with only the openings the rebuilt body's sections don't have: its outer
/// loops, and inner loops with no match among the rebuild's loops in the same slab.
fn new_openings(stl: &[SlabSection], rebuilt: &[SlabSection], same: f64) -> Vec<SlabSection> {
    stl.iter()
        .zip(rebuilt)
        .map(|(s, r)| {
            let depth = |i: usize, l: &Loop| -> usize {
                let on = l.segs.first().map(stlr_core::profile::Seg::start).unwrap_or([0.0; 2]);
                s.loops.iter().enumerate().filter(|(j, o)| *j != i && o.contains(on)).count()
            };
            let loops = s
                .loops
                .iter()
                .enumerate()
                .filter(|(i, l)| depth(*i, l) % 2 == 0 || !r.loops.iter().any(|q| q.same(l, same)))
                .map(|(_, l)| l.clone())
                .collect();
            SlabSection { from: s.from, to: s.to, loops }
        })
        .collect()
}

/// A section's outline: its loops that are not inside another (islands in a cavity are left to
/// the main side, which has them).
fn outline(s: &SlabSection) -> Vec<&Loop> {
    s.loops
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            let on = l.segs.first().map(Seg::start).unwrap_or([0.0; 2]);
            !s.loops.iter().enumerate().any(|(j, o)| j != *i && o.contains(on))
        })
        .map(|(_, l)| l)
        .collect()
}

/// How far past the part a trim's sides along the rebuild's own outline are drawn (mm).
const CUT_CLEARANCE: f64 = 0.05;

/// A trim's segments with each straight piece of the rebuild's outline that the STL's doesn't
/// share, and that the part's surface curves away from, drawn `CUT_CLEARANCE` outward, joined back to the STL's outline by short lines: a cut
/// whose side lies on the part's own surface leaves a sheet of no thickness where it touches
/// a curved face along a line (golden keyed-shaft on SolidCraft 0.56: the keyway's top at the
/// shaft's 7.998 mm chord radius left a 0.75 mm skin; tangency-labs/solidcraft#2963). Arcs are
/// left as they are, and so is a piece within `tol` of the STL's outline; the regions are still
/// chosen by the true outlines.
fn clear_of_part(segs: Vec<Seg>, keep: &[&Loop], have: &[&Loop], tol: f64, curves_away: &dyn Fn(P2) -> Result<bool, String>) -> Result<Vec<Seg>, String> {
    const ON: f64 = 1e-6;
    let on = |loops: &[&Loop], p: P2| loops.iter().any(|l| l.boundary_distance(p) <= ON);
    let inside = |loops: &[&Loop], p: P2| loops.iter().any(|l| l.contains(p));
    let same = |p: P2, q: P2| (p[0] - q[0]).hypot(p[1] - q[1]) <= ON;
    let mut out = Vec::new();
    // The pieces to move: their ends and outward unit normal.
    let mut moved: Vec<(P2, P2, P2)> = Vec::new();
    for s in segs {
        let Seg::Line { a, b } = s else {
            out.push(s);
            continue;
        };
        let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        let (d, len) = ([b[0] - a[0], b[1] - a[1]], (b[0] - a[0]).hypot(b[1] - a[1]));
        // Within the tolerance of the STL's outline is the same edge read twice (a bore's chords
        // and its circle: golden keyed-pulley), not material the trim takes away.
        let near_keep = keep.iter().any(|l| l.boundary_distance(m) <= tol);
        // Only where the part's surface curves away from the piece along the extrusion: a flat
        // face under it is cut cleanly as it is (the user's perno stond lost its trims when
        // every piece was moved).
        if len <= 1e-9 || !on(have, m) || near_keep || !curves_away(m)? {
            out.push(s);
            continue;
        }
        // Outward: the side of the piece away from the rebuild's inside.
        let n = [d[1] / len, -d[0] / len];
        let n = if inside(have, [m[0] + 1e-3 * n[0], m[1] + 1e-3 * n[1]]) { [-n[0], -n[1]] } else { n };
        moved.push((a, b, n));
    }
    let shifted = |(a, b, n): (P2, P2, P2)| -> (P2, P2) { ([a[0] + CUT_CLEARANCE * n[0], a[1] + CUT_CLEARANCE * n[1]], [b[0] + CUT_CLEARANCE * n[0], b[1] + CUT_CLEARANCE * n[1]]) };
    // Where piece `i`'s moved line meets the moved line of another piece sharing its end `e`
    // (a corner of the rebuild's outline both sides of which move); `None` when none does.
    let corner = |i: usize, e: P2| -> Option<P2> {
        let (p, q) = shifted(moved[i]);
        let u = [q[0] - p[0], q[1] - p[1]];
        moved.iter().enumerate().find(|(j, m)| *j != i && (same(m.0, e) || same(m.1, e))).map(|(_, &m)| {
            let (r, t) = shifted(m);
            let v = [t[0] - r[0], t[1] - r[1]];
            let cross = u[0] * v[1] - u[1] * v[0];
            if cross.abs() <= 1e-12 * (u[0].hypot(u[1]) * v[0].hypot(v[1])).max(1e-300) {
                // In line: the moved ends meet already.
                return if same(moved[i].0, e) { p } else { q };
            }
            let k = ((r[0] - p[0]) * v[1] - (r[1] - p[1]) * v[0]) / cross;
            [p[0] + k * u[0], p[1] + k * u[1]]
        })
    };
    for (i, &m) in moved.iter().enumerate() {
        let (a, b, _) = m;
        let (a2, b2) = shifted(m);
        let mut ends = [a2, b2];
        for (k, e) in [a, b].into_iter().enumerate() {
            match corner(i, e) {
                Some(c) => ends[k] = c,
                // Joined back to the outline it leaves (the STL's, or an arc of the rebuild's).
                None => out.push(Seg::Line { a: e, b: ends[k] }),
            }
        }
        out.push(Seg::Line { a: ends[0], b: ends[1] });
    }
    Ok(out)
}

/// The segments of `loops` with no edge twice: lines are cut where another line's end lies on
/// them, and pieces or arcs that repeat are dropped.
fn distinct_segments<'a>(loops: impl Iterator<Item = &'a Loop>) -> Vec<Seg> {
    let all: Vec<Seg> = loops.flat_map(|l| l.segs.iter().cloned()).collect();
    let ends: Vec<P2> = all.iter().flat_map(|s| [s.start(), s.end()]).collect();
    let q = |p: P2| ((p[0] * 1e6).round() as i64, (p[1] * 1e6).round() as i64);
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for s in &all {
        match s {
            Seg::Line { a, b } => {
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let len2 = dx * dx + dy * dy;
                if len2 <= 0.0 {
                    continue;
                }
                // The ends of other segments lying on this line, inside it: where it is cut.
                let mut ts: Vec<f64> = ends
                    .iter()
                    .filter_map(|p| {
                        let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2;
                        let off = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len2.sqrt();
                        (off < 1e-6 && t > 1e-9 && t < 1.0 - 1e-9).then_some(t)
                    })
                    .collect();
                ts.sort_by(f64::total_cmp);
                ts.dedup_by(|x, y| (*x - *y).abs() < 1e-9);
                let mut cuts = vec![0.0];
                cuts.extend(ts);
                cuts.push(1.0);
                for w in cuts.windows(2) {
                    let (p, r) = ([a[0] + w[0] * dx, a[1] + w[0] * dy], [a[0] + w[1] * dx, a[1] + w[1] * dy]);
                    // A sliver piece is refused as a zero-length line, ending the run (second_box).
                    if (w[1] - w[0]) * len2.sqrt() < 1e-5 {
                        continue;
                    }
                    let key = if q(p) <= q(r) { (0, q(p), q(r)) } else { (0, q(r), q(p)) };
                    if seen.insert((key.0, key.1, key.2, (0, 0))) {
                        out.push(Seg::Line { a: p, b: r });
                    }
                }
            }
            Seg::Arc { c, r, a, b, .. } => {
                let (ka, kb) = (q(*a), q(*b));
                let ends = if ka <= kb { (ka, kb) } else { (kb, ka) };
                if seen.insert((1, ends.0, ends.1, (q(*c).0, ((r * 1e6).round()) as i64))) {
                    out.push(s.clone());
                }
            }
            Seg::Circle { c, r } => {
                if seen.insert((2, q(*c), (0, 0), (((r * 1e6).round()) as i64, 0))) {
                    out.push(s.clone());
                }
            }
        }
    }
    out
}

/// A short name for a side direction, for parameter names.
fn side_tag(d: [f64; 3]) -> String {
    axis_name(d).to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect()
}

/// How many chords keep an arc of radius `r` and this sweep within 2 µm: at least 8, at most 256.
fn chords(r: f64, sweep: f64) -> u32 {
    let step = 2.0 * (1.0 - (0.002 / r.max(1e-9)).min(1.0)).acos();
    if step.is_nan() || step <= 0.0 {
        return 8;
    }
    ((sweep / step).ceil() as u32).clamp(8, 256)
}

/// A loop as a polygon with its bounding box, for many point-in-loop questions.
struct Poly {
    pts: Vec<P2>,
    lo: P2,
    hi: P2,
}

impl Poly {
    fn of(l: &Loop) -> Poly {
        // As coarse as will do: the vertex checks ask it about every STL corner in a slab. An
        // arc's chords stay within 2 µm of it: eight to an arc left perno stond's R4 full round
        // 0.08 mm inside its chords, and its own vertices then blocked the trims (decision 156).
        let mut pts: Vec<P2> = Vec::new();
        for seg in &l.segs {
            match seg {
                Seg::Line { a, .. } => pts.push(*a),
                Seg::Arc { c, r, a, b, ccw } => {
                    let t0 = (a[1] - c[1]).atan2(a[0] - c[0]);
                    let t1 = (b[1] - c[1]).atan2(b[0] - c[0]);
                    let mut sweep = t1 - t0;
                    if *ccw && sweep <= 0.0 {
                        sweep += std::f64::consts::TAU;
                    } else if !*ccw && sweep >= 0.0 {
                        sweep -= std::f64::consts::TAU;
                    }
                    let n = chords(*r, sweep.abs());
                    for k in 0..n {
                        let t = t0 + sweep * f64::from(k) / f64::from(n);
                        pts.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                    }
                }
                Seg::Circle { c, r } => {
                    let n = chords(*r, std::f64::consts::TAU).max(24);
                    for k in 0..n {
                        let t = std::f64::consts::TAU * f64::from(k) / f64::from(n);
                        pts.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                    }
                }
            }
        }
        let lo = pts.iter().fold([f64::INFINITY; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let hi = pts.iter().fold([f64::NEG_INFINITY; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        Poly { pts, lo, hi }
    }

    fn contains(&self, p: P2) -> bool {
        if p[0] < self.lo[0] || p[0] > self.hi[0] || p[1] < self.lo[1] || p[1] > self.hi[1] {
            return false;
        }
        let mut inside = false;
        for (a, b) in self.pts.iter().zip(self.pts.iter().cycle().skip(1)) {
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                inside = !inside;
            }
        }
        inside
    }
}

/// Where a side's outline differs from the rebuild's, cut away what the rebuild has outside the
/// STL's outline over those slabs: one sketch of both outlines, cut through the run of slabs
/// with the regions inside the rebuild's outline and outside the STL's. This is how an edge
/// chamfered or rounded along this side (seen from the main side, it is not there) is put back:
/// golden clamp-block's top chamfers, enclosure-lid's rounded edge. The side's features are kept
/// only if they bring the rebuild closer.
///
/// With `add`, the other way round: the regions inside the STL's outline and outside the
/// rebuild's are joined on. A bar running along this side, crossing the main side's slabs
/// between its levels, is missed by the main side's readings (golden arch-rack's rails, the
/// user's second_box): only a region solid all through the slab is added (no STL corner inside
/// it), and only within the slab.
fn build_trims(ctx: &Context, stl: &[SlabSection], rebuilt: &[SlabSection], same: f64, body: &str, add: bool, out: (&mut Vec<Value>, &mut Vec<String>)) -> Result<usize, String> {
    let (features_out, notes) = out;
    let stats = ctx.mesh.stats();
    let far = 10.0 * geom::norm(geom::sub(stats.bbox_max, stats.bbox_min)) + 1000.0;
    let alike = |a: &[&Loop], b: &[&Loop]| -> bool { a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| x.same(y, same))) };
    let pr = ctx.prism;
    let tol = ctx.settings.tolerance.max(0.02);
    let within = |loops: &[&Loop], p: P2, by: f64| -> bool {
        [[0.0, 0.0], [by, 0.0], [-by, 0.0], [0.0, by], [0.0, -by]].iter().any(|o| loops.iter().any(|l| l.contains([p[0] + o[0], p[1] + o[1]])))
    };
    // The same tests on outlines made into polygons once: the vertex check below asks them for
    // every STL corner in a slab, and a loop's polygon is worked out again on each `contains`.
    let polys = |loops: &[&Loop]| -> Vec<Poly> { loops.iter().map(|l| Poly::of(l)).collect() };
    let near = |ps: &[Poly], p: P2, by: f64| -> bool {
        if by == 0.0 {
            return ps.iter().any(|q| q.contains(p));
        }
        [[0.0, 0.0], [by, 0.0], [-by, 0.0], [0.0, by], [0.0, -by]].iter().any(|o| ps.iter().any(|q| q.contains([p[0] + o[0], p[1] + o[1]])))
    };
    // Inside by more than `by`: every point around it inside too.
    let deep = |ps: &[Poly], p: P2, by: f64| -> bool {
        [[0.0, 0.0], [by, 0.0], [-by, 0.0], [0.0, by], [0.0, -by]].iter().all(|o| ps.iter().any(|q| q.contains([p[0] + o[0], p[1] + o[1]])))
    };
    // Where in slab `i` the change can be made: the outlines differ, and the region changed
    // (cut: inside the rebuild's outline, outside the STL's; added: the other way) holds none of
    // the STL's corners. Each corner in it rules out the heights round it, and the stretches
    // between are kept: a slab's one reading can miss a boss elsewhere in it (golden
    // enclosure-lid), and a bar along this side can end inside a post that fills part of the slab
    // (golden arch-rack: the rail runs on into the post, and only the post's own surface is in
    // the way).
    // The STL's edges, each as its two corners (lower index first).
    let along: std::collections::HashSet<(u32, u32)> = ctx.mesh.triangles.iter().flat_map(|t| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]).map(|(a, b)| (a.min(b), a.max(b))).collect();
    let clear = |i: usize| -> Vec<(f64, f64)> {
        let (Some(s), Some(r)) = (stl.get(i), rebuilt.get(i)) else { return Vec::new() };
        let (keep, have) = (outline(s), outline(r));
        if keep.is_empty() || alike(&keep, &have) {
            return Vec::new();
        }
        let (keep, have) = (polys(&keep), polys(&have));
        // The corners inside the slab, seen along the side: each 2D point once, with the heights
        // it has corners at (a bar along this side puts all its corners on a few points).
        let mut seen: Vec<((i64, i64), f64, u32)> = ctx
            .mesh
            .vertices
            .iter()
            .enumerate()
            .filter_map(|(k, v)| {
                let h = geom::dot(*v, pr.direction.d);
                (h > s.from + tol && h < s.to - tol)
                    .then(|| (((geom::dot(*v, pr.x_dir) * 1e4).round() as i64, (geom::dot(*v, pr.y_dir) * 1e4).round() as i64), h, k as u32))
            })
            .collect();
        seen.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut blocked: Vec<(f64, f64)> = Vec::new();
        for group in seen.chunk_by(|a, b| a.0 == b.0) {
            let Some(first) = group.first() else { continue };
            let p = [first.0.0 as f64 * 1e-4, first.0.1 as f64 * 1e-4];
            // The cheap test first: most corners lie on the rebuild's own outline.
            let fine = if add { near(&have, p, tol) || !deep(&keep, p, tol) } else { !near(&have, p, 0.0) || near(&keep, p, tol) };
            if fine {
                continue;
            }
            // Between two corners on one point only where an edge of the STL runs from one to the
            // other (a bar along this side): two features apart that look alike from the side
            // (perno stond's mirrored corner rounds at either end of its full round) block only
            // round themselves (decision 156).
            let mut span = (first.1 - tol, first.1 + tol);
            for w in group.windows(2) {
                if along.contains(&(w[0].2.min(w[1].2), w[0].2.max(w[1].2))) {
                    span.1 = w[1].1 + tol;
                } else {
                    blocked.push(span);
                    span = (w[1].1 - tol, w[1].1 + tol);
                }
            }
            blocked.push(span);
        }
        blocked.sort_by(|a, b| a.0.total_cmp(&b.0));
        let min_len = (4.0 * tol).max(1.0);
        let mut out = Vec::new();
        let mut at = s.from;
        for (b0, b1) in blocked {
            if b0 - at >= min_len {
                out.push((at, b0));
            }
            at = at.max(b1);
        }
        if s.to - at >= min_len {
            out.push((at, s.to));
        }
        out
    };
    // Each clear stretch, by slab; whole slabs in a row with the same outlines are one.
    let mut runs: Vec<(usize, f64, f64)> = Vec::new();
    for i in 0..stl.len() {
        for (from, to) in clear(i) {
            let whole = |k: usize, f: f64, t: f64| stl.get(k).is_some_and(|s| (s.from - f).abs() < 1e-9 && (s.to - t).abs() < 1e-9);
            let joins = runs.last().is_some_and(|&(k, f, t)| {
                // The run so far ends at the end of slab i - 1, and this stretch is all of slab i.
                whole(i, from, to)
                    && stl.get(i.wrapping_sub(1)).is_some_and(|p| (p.to - t).abs() < 1e-9)
                    && stl.get(k).is_some_and(|s| (s.from - f).abs() < 1e-9)
                    && match (stl.get(k), stl.get(i), rebuilt.get(k), rebuilt.get(i)) {
                        (Some(s0), Some(s1), Some(r0), Some(r1)) => alike(&outline(s0), &outline(s1)) && alike(&outline(r0), &outline(r1)),
                        _ => false,
                    }
            });
            match runs.last_mut() {
                Some(run) if joins => run.2 = to,
                _ => runs.push((i, from, to)),
            }
        }
    }
    let levels = &pr.levels;
    let (first, last) = (levels.first().copied().unwrap_or(0.0), levels.last().copied().unwrap_or(0.0));
    let mut made = 0;
    for (k, &(i, from, to)) in runs.iter().enumerate() {
        let (Some(s), Some(r)) = (stl.get(i), rebuilt.get(i)) else { continue };
        // Past the part's ends, so the cut has no face lying on the part's own end faces.
        let from = if !add && (from - first).abs() < 1e-9 { from - 1.0 } else { from };
        let to = if !add && (to - last).abs() < 1e-9 { to + 1.0 } else { to };
        let mid = 0.5 * (from + to);
        let name = format!("{} {} {}", axis_name(pr.direction.d), if add { "addition" } else { "trim" }, k + 1);
        // Tried first in a copy (decision 89): the sketch is placed by a parameter, parked far
        // along the side where the feature meets nothing, and `inspect.parameter_variants`
        // rebuilds a copy with it at 0. A kernel failure there is reported, where adding the
        // feature in place would end the whole run (perno stond, 18 DP, second_box).
        let offset = format!("side_{}_{}_{}_offset", side_tag(pr.direction.d), if add { "addition" } else { "trim" }, k + 1);
        step("parameters.add", json!({"name": offset, "expression": format!("{}", far.round()), "comment": format!("{name}: kept at 0; it moves the sketch along the side")}))?;
        let o = crate::rebuild::round3(geom::scale(pr.direction.d, mid));
        let origin: Vec<String> = (0..3).map(|i| format!("({}) + ({}) * {offset}", o[i], pr.direction.d[i])).collect();
        let plane = json!({"origin": origin, "x_dir": pr.x_dir, "y_dir": pr.y_dir});
        let (keep, have) = (outline(s), outline(r));
        // Each edge once: where the two outlines share one, drawing it twice makes the tool's
        // faces have coincident edges, which the kernel refuses even with the tool parked
        // (second_box). A refusal there ends the run.
        let plain = distinct_segments(keep.iter().chain(&have).copied());
        // A trim is drawn clear of the part first (`clear_of_part`), and as read when that leaves
        // no region to cut (the user's perno stond: its Y trims' regions then judged wrongly).
        let mut drawings = vec![plain.clone()];
        if !add {
            // Off the piece along the extrusion (a quarter of its length each way), the part is
            // outside where its surface curves away (a shaft's top under a keyway's).
            let curves_away = |p: P2| -> Result<bool, String> {
                let w = geom::add(geom::scale(pr.direction.d, mid), geom::add(geom::scale(pr.x_dir, p[0]), geom::scale(pr.y_dir, p[1])));
                let h = 0.25 * (to - from);
                let probes = [geom::add(w, geom::scale(pr.direction.d, h)), geom::add(w, geom::scale(pr.direction.d, -h))];
                Ok(features::classify(body, &probes)?.iter().all(|c| c == "outside"))
            };
            let moved = clear_of_part(plain, &keep, &have, tol, &curves_away)?;
            if moved != drawings[0] {
                drawings.insert(0, moved);
            }
        }
        let mut chosen: Option<(Value, Vec<Value>)> = None;
        let mut why = String::new();
        for segs in drawings {
            let sketch = features::Sketch::open(plane.clone(), &format!("{name} sketch"))?;
            for seg in segs {
                sketch.draw(ctx, &Loop { segs: vec![seg] }, mid)?;
            }
            let (sketch_id, _, profiles) = sketch.finish_counted()?;
            if profiles == 0 {
                why = format!("{name} was left out: its sketch has no closed region");
                step("timeline.delete", json!({"feature": sketch_id}))?;
                continue;
            }
            // The regions to cut, by a point inside each (the sketch's frame is the side's, so its
            // coordinates are the sections').
            let inspected = step("sketch.inspect", json!({"sketch": sketch_id}))?;
            // The change itself (cut: the rebuild's outline less the STL's; added: the other way).
            let change = {
                let own = |ls: &[&Loop]| -> Vec<Loop> { ls.iter().map(|l| (*l).clone()).collect() };
                let (inside, outside) = if add { (own(&keep), own(&have)) } else { (own(&have), own(&keep)) };
                stlr_core::union::difference(&inside, &outside, 1e-7)
            };
            let cut: Vec<Value> = inspected["profiles"]
                .as_array()
                .map(|ps| {
                    ps.iter()
                        .filter(|p| {
                            let c = [p["centroid_sketch"][0].as_f64().unwrap_or(f64::NAN), p["centroid_sketch"][1].as_f64().unwrap_or(f64::NAN)];
                            // A bent region's centroid can lie outside it (18 DP: the STL's own
                            // L-shaped wall, its centroid in the corner the rebuild fills and the STL
                            // doesn't, was cut away). So the piece of the change round the centroid
                            // must be about the region's size, not a small part of it (decision 155).
                            let area = p["area_mm2"].as_f64().unwrap_or(0.0);
                            let fits = change.as_ref().is_none_or(|loops| loops.iter().find(|l| l.contains(c)).is_none_or(|l| area <= 1.5 * l.area() + 10.0 * tol * tol));
                            // No slivers: two readings a few microns apart make regions the kernel
                            // can't cut (18 DP: an edge 0.4 µm long), and its refusal ends the run.
                            let big = p["area_mm2"].as_f64().is_some_and(|a| a > 10.0 * tol * tol) && !thin(&inspected, p, tol);
                            let (inside, outside) = if add { (&keep, &have) } else { (&have, &keep) };
                            big && within(inside, c, 0.0) && !within(outside, c, 0.0) && fits
                        })
                        .map(|p| p["curves"].clone())
                        // A region is named by its curves, and SolidCraft refuses a name that fits two
                        // regions (second_box), which ends the run: such a region is left out.
                        .filter(|c| features::unique_curves(&inspected, c))
                        .collect()
                })
                .unwrap_or_default();
            if cut.is_empty() {
                // The largest three regions, enough to see what was there (funnel's had 84).
                let mut regions: Vec<(f64, String)> = inspected["profiles"].as_array().map(|ps| ps.iter().map(|p| (p["area_mm2"].as_f64().unwrap_or(0.0), p["centroid_sketch"].to_string())).collect()).unwrap_or_default();
                let count = regions.len();
                regions.sort_by(|a, b| b.0.total_cmp(&a.0));
                let largest: Vec<String> = regions.iter().take(3).map(|(a, c)| format!("{a:.3} mm2 at {c}")).collect();
                why = format!("{name} was left out: none of its sketch's {count} region(s) is one to {} (largest: {})", if add { "add" } else { "cut" }, largest.join("; "));
                step("timeline.delete", json!({"feature": sketch_id}))?;
                continue;
            }
            chosen = Some((sketch_id, cut));
            break;
        }
        let Some((sketch_id, cut)) = chosen else {
            notes.push(why);
            step("parameters.delete", json!({"name": offset}))?;
            continue;
        };
        let give_up = |feature: Option<&Value>| -> Result<(), String> {
            if let Some(f) = feature {
                step("timeline.delete", json!({"feature": f}))?;
            }
            step("timeline.delete", json!({"feature": sketch_id}))?;
            step("parameters.delete", json!({"name": offset}))?;
            Ok(())
        };
        let def = json!({
            "type": "extrude", "name": name, "sketch": sketch_id, "operation": if add { "join" } else { "cut" }, "targets": [body],
            "extent": {"convention": "total_distance", "direction": "symmetric", "distance": format!("{}", crate::rebuild::round_len(to - from))},
            "profiles": {"type": "curves", "loops": cut},
        });
        // The part before, to judge the change by: parked, a join is a piece of its own far
        // away, which the copy's baseline already counts.
        let pre = step("inspect.measure", json!({}))?;
        // Parked, it meets nothing: no boolean with the part, so nothing for the kernel to refuse.
        let added = step("timeline.add", json!({"feature": def}))?;
        if !added["error"].is_null() {
            give_up(Some(&added["feature"]))?;
            continue;
        }
        let probe = step("inspect.parameter_variants", json!({"variants": [{"name": "in place", "set": {offset.clone(): 0}}]}))?;
        let result = &probe["results"][0];
        let clean = result["ok"].as_bool() == Some(true)
            && result["diagnostics"]["failed"].as_array().is_some_and(Vec::is_empty)
            && result["metrics"]["bodies"] == pre["body_count"];
        // And it changes the part (a cut that removes nothing, a join that adds nothing, is no use).
        let before = pre["total"]["volume_mm3"].as_f64().unwrap_or(f64::NAN);
        let after = result["metrics"]["volume_mm3"].as_f64().unwrap_or(f64::NAN);
        let changes = (after - before).abs() > 1e-6 * before.abs().max(1.0);
        if !(clean && changes) {
            notes.push(format!(
                "{name} was tried in a copy and left out: {}",
                if result["ok"].as_bool() != Some(true) {
                    format!("it would not rebuild cleanly ({})", result["error"].as_str().map(str::to_string).unwrap_or_else(|| result["diagnostics"]["failed"].to_string()))
                } else if result["metrics"]["bodies"] != pre["body_count"] {
                    // A cut that leaves a piece of its own (decision 152).
                    format!("it would leave {} bodies where there are {}", result["metrics"]["bodies"], pre["body_count"])
                } else if !clean {
                    format!("it would not rebuild cleanly ({})", result["diagnostics"]["failed"])
                } else {
                    "it changes nothing".to_string()
                }
            ));
            give_up(Some(&added["feature"]))?;
            continue;
        }
        step("parameters.change", json!({"name": offset, "expression": "0"}))?;
        features_out.push(json!({"feature": name, "kind": if add { "side extrude" } else { "outline trim" }, "length_mm": crate::rebuild::round_len(to - from)}));
        made += 1;
    }
    Ok(made)
}

/// Outline trims are tried only on a body of at most this many features so far. A trim the
/// kernel refuses ends the whole run, however it is added (decision 85): on 18 DP (11 extrudes)
/// and second_box the cuts met near-coincident edges and did. A heuristic, not a guarantee.
const MAX_FEATURES_TO_TRIM: usize = 60;

/// The rebuild's sections at the heights the STL's were read at. A slab whose rebuilt section
/// doesn't close is left out on both sides (its STL section is emptied too, so nothing is read
/// from it) rather than the whole side: on 18 DP one such slab, after the X side's holes, cost
/// the X side's trims and the whole Z side.
fn read_rebuilt(ctx: &Context, body: &str, used: &[Vec<f64>], stl: &mut [SlabSection]) -> Result<Vec<SlabSection>, String> {
    let rebuilt: Vec<SlabSection> = features::read_sections_open(ctx, body, used, false, true)?.into_iter().map(|(s, _)| s).collect();
    for (s, r) in stl.iter_mut().zip(&rebuilt) {
        if r.loops.is_empty() {
            s.loops.clear();
        }
    }
    Ok(rebuilt)
}

/// A sliver region of a sketch: a line in it under 1 µm, or a mean thickness (its area over its
/// longest extent) under half the tolerance. Even parked away from the part, the kernel can fail
/// to extrude such a region on its own (18 DP: "SMLib's result is not a closed solid"), and that
/// ends the whole run (tangency-labs/solidcraft#24815). A sliver adds nothing worth the risk.
fn thin(inspected: &Value, profile: &Value, tol: f64) -> bool {
    let ids: Vec<&str> = profile["curves"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let curves = inspected["curves"].as_array().cloned().unwrap_or_default();
    let at = |v: &Value| -> Option<P2> { Some([v.get(0)?.as_f64()?, v.get(1)?.as_f64()?]) };
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let mut grow = |p: P2| {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    };
    for c in curves.iter().filter(|c| c["id"].as_str().is_some_and(|id| ids.contains(&id))) {
        let (a, b) = (at(&c["start_at"]), at(&c["end_at"]));
        if c["type"].as_str() == Some("line")
            && let (Some(a), Some(b)) = (a, b)
            && ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt() < 1e-3
        {
            return true;
        }
        if let (Some(m), Some(r)) = (at(&c["center_at"]), c["radius"].as_f64()) {
            grow([m[0] - r, m[1] - r]);
            grow([m[0] + r, m[1] + r]);
        }
        a.into_iter().chain(b).for_each(&mut grow);
    }
    let extent = (hi[0] - lo[0]).max(hi[1] - lo[1]);
    let area = profile["area_mm2"].as_f64().unwrap_or(0.0);
    extent.is_finite() && extent > 0.0 && area / extent < 0.5 * tol
}

/// Whether `after` is closer to the STL than `current`: a lower mean deviation both ways, without
/// the volume moving further off by more than half a percent. The mean alone let second_box's
/// X side add 18 pockets that took it from −0.4% to −7.5%.
fn better(after: &Value, current: &Value) -> bool {
    let off = |c: &Value| c["volume_mm3"]["difference_percent"].as_f64().map_or(f64::INFINITY, f64::abs);
    score(after) < score(current) && off(after) <= off(current) + 0.5
}

/// Mean deviation both ways: the score each side must improve.
fn score(check: &Value) -> f64 {
    let dv = &check["deviation"];
    dv["stl_to_rebuilt"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY) + dv["rebuilt_to_stl"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY)
}

/// How [`build`]'s error starts when the main side has slabs it could not read and `allow_open`
/// is false: the caller tries the other sides first (decision 157).
pub const OPEN_SLABS: &str = "its sections would not close in ";

/// The part built from the main side, then the others'. `allow_open`: build even when some of
/// the main side's slabs could not be read (they are left out, and said so); otherwise refuse
/// before making anything, so a side that reads whole is tried first: the user's 20mm, read
/// from Z with slabs open, ran out of fuel where X builds it.
pub fn build(ctx: &Context, others: &[Direction], allow_open: bool) -> Result<Built, String> {

    let all = vec![SAMPLES.to_vec(); ctx.prism.slabs.len()];
    let sections: Vec<SlabSection> = features::read_sections_with(ctx, ctx.reference, &all, true, true, true)?.into_iter().map(|(s, _)| s).collect();
    let open = sections.iter().filter(|s| s.loops.is_empty()).count();
    if open > 0 && !allow_open {
        return Err(format!("{OPEN_SLABS}{open} of its {} slabs", sections.len()));
    }
    // The main side's edges are rounded last, after the other sides' features: cut into a
    // rounded body, second_box's pockets were refused, which ended the run (decision 123).
    let sharp = Context { rounds: false, fillets: ctx.fillets, keep_arcs: ctx.keep_arcs, mesh: ctx.mesh, prism: ctx.prism, reference: ctx.reference, settings: ctx.settings };
    let main = features::build_from(&sharp, &sections)?;
    // A refused fillet means the caller builds the side again with that radius as arcs: stop
    // here rather than make the other sides' features first (minutes on second_box).
    if main.features.iter().any(|f| f["kind"] == "fillet (not made)") {
        return Ok(main);
    }
    let body = main.body.clone();
    let features_out = main.features;
    let mut notes = main.notes;
    let params = Params(main.parameters, main.log);
    notes.push(format!("built from the {} side first", axis_name(ctx.prism.direction.d)));
    if open > 0 {
        notes.push(format!("{open} slab(s) of the main side had sections that would not close and were left out"));
    }

    let mut built = Built { body, features: features_out, parameters: params.0, notes, log: params.1 };
    add_sides(ctx, &mut built, others)?;
    if ctx.rounds && ctx.settings.round_edges {
        let mut params = Params(std::mem::take(&mut built.parameters), built.log.clone());
        crate::blend_build::build(ctx, &mut params, &built.body, &mut built.features, &mut built.notes)?;
        crate::rounds::build(ctx, &mut params, &built.body, &mut built.features, &mut built.notes)?;
        (built.parameters, built.log) = (params.0, params.1);
    }
    Ok(built)
}

/// Features from other sides on a part already built (by the main side's extrusions, or by a
/// revolve): pockets and holes, material added along a side, outlines trimmed. Each side's
/// features are kept only if they bring the part closer to the STL.
pub fn add_sides(ctx: &Context, built: &mut Built, others: &[Direction]) -> Result<(), String> {
    let tol = ctx.settings.tolerance;
    let body = built.body.clone();
    let mut features_out = std::mem::take(&mut built.features);
    let mut notes = std::mem::take(&mut built.notes);
    let mut params = Params(std::mem::take(&mut built.parameters), built.log.clone());
    let mut current = rebuild::check_quick(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
    for dir in others {
        let name = axis_name(dir.d);
        if rebuild::over_budget() {
            notes.push(format!("the {name} side was not read: the run was near its fuel limit"));
            continue;
        }
        host::progress(0.6, &format!("Features from the {name} side"));
        let merge = (0.1 * tol).max(1e-5);
        let mut side = prism::slabs(ctx.mesh, dir.clone(), merge);
        // The part's own ends along this side are levels too, where no face faces along it there:
        // a round bar seen across has no flat face at its top, so a keyway in it (golden
        // keyed-shaft, floor at z = 5 of a bar to z = 8) had no slab to show in, and holes drilled
        // across a bar (cross-drilled) had no slab at all.
        let (lo, hi) = ctx.mesh.vertices.iter().map(|v| geom::dot(*v, dir.d)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        if !(lo.is_finite() && hi > lo) {
            continue;
        }
        let mut levels = side.levels.clone();
        if levels.first().is_none_or(|f| *f > lo + 10.0 * merge) {
            levels.insert(0, lo);
        }
        if levels.last().is_none_or(|l| *l < hi - 10.0 * merge) {
            levels.push(hi);
        }
        if levels.len() != side.levels.len() {
            side.slabs = levels.windows(2).map(|w| prism::Slab { from: w[0], to: w[1] }).collect();
            side.levels = levels;
        }
        let side_ctx = Context { rounds: false, fillets: false, keep_arcs: NO_ARCS, mesh: ctx.mesh, prism: &side, reference: ctx.reference, settings: ctx.settings };
        // The STL's fullest section in each slab (a hole from another side can cut a section
        // in two), and the rebuild cut at the same height.
        let all = vec![SIDE_SAMPLES.to_vec(); side.slabs.len()];
        let read = match features::read_sections_both(&side_ctx, ctx.reference, &all, true, false, false) {
            Ok(r) => r,
            Err(why) => {
                notes.push(format!("the {name} side was not read: {why}"));
                continue;
            }
        };
        let used: Vec<Vec<f64>> = read.iter().map(|(_, _, f)| vec![*f]).collect();
        let world = dir.d.iter().filter(|v| **v == 0.0).count() == 2;
        let options = Options { windows: false, ..Options::for_tolerance(tol, world) };
        // The trims read the union of the slab's sections: they cut only what none of its
        // heights has (perno stond's X side: the fullest section was read where a corner round
        // had taken the full round back, and blocked the trims; decision 156). Additions and
        // openings read the fullest.
        let (mut stl, mut stl_united): (Vec<SlabSection>, Vec<SlabSection>) = read.into_iter().map(|(s, u, _)| (s, u)).unzip();
        let rebuilt: Vec<SlabSection> = match read_rebuilt(&side_ctx, &body, &used, &mut stl) {
            Ok(r) => r,
            Err(why) => {
                notes.push(format!("the rebuild's {name} side was not read: {why}"));
                continue;
            }
        };
        for (u, s) in stl_united.iter_mut().zip(&stl) {
            if s.loops.is_empty() {
                u.loops.clear();
            }
        }
        let same = (5.0 * options.same).max(0.05);

        // The outline first: material this side's outline has and the rebuild lacks (a bar along
        // this side), then an edge chamfered or rounded along it. Small bodies only: a cut or
        // join the kernel refuses ends the whole run, and on a complex body that is likelier
        // (second_box, 18 DP).
        for add in [true, false] {
            if features_out.len() > MAX_FEATURES_TO_TRIM {
                break;
            }
            if rebuild::over_budget() {
                notes.push(format!("the {name} side's {} were not tried: the run was near its fuel limit", if add { "extrusions" } else { "trims" }));
                continue;
            }
            let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
            let kept_features = features_out.len();
            let made = build_trims(&side_ctx, if add { &stl } else { &stl_united }, &rebuilt, same, &body, add, (&mut features_out, &mut notes))?;
            if made == 0 {
                // Checkpoints not used are forgotten: SolidCraft keeps only the last 16, and the
                // callers' own would be dropped (decision 123).
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
                continue;
            }
            let what = if add { "side extrusion(s)" } else { "outline trim(s)" };
            let after = match rebuild::check_quick(ctx.mesh, &body, tol) {
                Ok(a) => a,
                Err(e) if rebuild::too_many_faces(&e) => {
                    step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
                    features_out.truncate(kept_features);
                    notes.push(format!("{what} from the {name} side were taken out again: with them the body has {}", rebuild::TOO_MANY_FACES));
                    continue;
                }
                Err(e) => return Err(format!("check failed: {e:?}")),
            };
            if better(&after, &current) {
                notes.push(format!("{made} {what} from the {name} side"));
                current = after;
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
            } else {
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
                features_out.truncate(kept_features);
                notes.push(format!(
                    "{what} from the {name} side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways {:.3} mm before, {:.3} mm after; volume {:+.2}% before, {:+.2}% after)",
                    score(&current),
                    score(&after),
                    current["volume_mm3"]["difference_percent"].as_f64().unwrap_or(f64::NAN),
                    after["volume_mm3"]["difference_percent"].as_f64().unwrap_or(f64::NAN)
                ));
            }
        }

        // Then openings (holes and pockets). The outline goes first: on 18 DP, side extrusions
        // made after the holes no longer brought it closer, and the result was worse.
        let found = recipe::build(&new_openings(&stl, &rebuilt, same), options);
        if !(found.holes.is_empty() && found.pockets.is_empty()) && rebuild::over_budget() {
            notes.push(format!("the {name} side's openings were not tried: the run was near its fuel limit"));
        } else if !(found.holes.is_empty() && found.pockets.is_empty()) {
            let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
            let (kept_features, kept_params) = (features_out.len(), params.mark());
            features::build_pockets(&side_ctx, &found.pockets, &format!("{name} pocket"), &mut params, &body, &mut features_out)?;
            features::build_holes(&side_ctx, &found.holes, &mut params, &body, &mut features_out)?;
            let after = match rebuild::check_quick(ctx.mesh, &body, tol) {
                Ok(a) => Some(a),
                Err(e) if rebuild::too_many_faces(&e) => None,
                Err(e) => return Err(format!("check failed: {e:?}")),
            };
            let Some(after) = after else {
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
                features_out.truncate(kept_features);
                params.restore(kept_params);
                notes.push(format!("openings from the {name} side were taken out again: with them the body has {}", rebuild::TOO_MANY_FACES));
                continue;
            };
            if better(&after, &current) {
                notes.push(format!("{} feature(s) from the {name} side", features_out.len() - kept_features));
                current = after;
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
            } else {
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
                let tried: Vec<String> = features_out[kept_features..].iter().map(|f| f["kind"].as_str().unwrap_or("feature").to_string() + f["why"].as_str().map(|w| format!(" ({w})")).unwrap_or_default().as_str()).collect();
                features_out.truncate(kept_features);
                params.restore(kept_params);
                notes.push(format!(
                    "openings from the {name} side ({}) were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways {:.3} mm before, {:.3} mm after)",
                    if tried.is_empty() { "none made".to_string() } else { tried.join(", ") },
                    score(&current),
                    score(&after)
                ));
            }
        }
    }
    *built = Built { body, features: features_out, parameters: params.0, notes, log: params.1 };
    Ok(())
}
