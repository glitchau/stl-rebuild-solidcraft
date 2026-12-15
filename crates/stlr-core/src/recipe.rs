//! From a stack of cross-sections to the features a designer would have made: extrudes for runs
//! of slabs with the same outline, Hole features (with patterns) for round openings, pocket cuts
//! for other openings, and fillets for rounded vertical corners. All in the prism's frame: 2D
//! points in the sketch plane, heights along the extrusion direction.

use crate::profile::{self, Fillet, Loop, P2};

#[derive(Debug, Clone)]
pub struct SlabSection {
    pub from: f64,
    pub to: f64,
    pub loops: Vec<Loop>,
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// How far a value may move to become a round number.
    pub snap: f64,
    /// How far a joint of a profile may move when its values are snapped.
    pub moves: f64,
    /// Two loops within this are the same loop.
    pub same: f64,
    /// Snap coordinates (not only sizes): only when the sketch frame is the world's.
    pub positions: bool,
    /// A shaped opening through exactly one run stays in that run's sketch (a window); off, it is
    /// a pocket cut like any other (for openings found from a second side).
    pub windows: bool,
    /// Rounded corners of the outlines become Fillet features (taken out of the sketches); off,
    /// they stay in the sketches as arcs.
    pub fillets: bool,
    /// Rounded corners at these points (within [`profile::KEEP_WITHIN`]) stay arcs even with
    /// `fillets`, whatever their radius in each slab (SolidCraft refused them as Fillet
    /// features); unused slots are NaN (decisions 121, 126).
    pub keep_arcs: [P2; KEEP_ARCS],
}

/// How many corners [`Options::keep_arcs`] holds.
pub const KEEP_ARCS: usize = 24;

/// No corners kept as arcs.
pub const NO_ARCS: [P2; KEEP_ARCS] = [[f64::NAN; 2]; KEEP_ARCS];

impl Options {
    pub fn for_tolerance(tol: f64, positions: bool) -> Options {
        let snap = (0.1 * tol).clamp(1e-4, 0.005);
        Options { snap, moves: (0.5 * tol).max(2.0 * snap), same: (0.2 * tol).clamp(1e-4, 0.01), positions, windows: true, fillets: true, keep_arcs: NO_ARCS }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The first extrude, from its own plane.
    Base,
    /// Sketched on the top of what is below, extruded up (along the direction).
    Up,
    /// Sketched on the bottom of what is above, extruded down.
    Down,
}

#[derive(Debug, Clone)]
pub struct Extrude {
    pub from: f64,
    pub to: f64,
    /// Outer loops, and openings that run through exactly this extrude.
    pub loops: Vec<Loop>,
    pub side: Side,
}

impl Extrude {
    pub fn height(&self) -> f64 {
        self.to - self.from
    }
    /// The level its sketch sits on.
    pub fn sketch_level(&self) -> f64 {
        if self.side == Side::Down { self.to } else { self.from }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Pattern {
    /// Each hole on its own (a sketch point each, one Hole feature).
    Points,
    /// Copies along one or two directions from `seed`.
    Grid { seed: P2, dir1: P2, count1: usize, spacing1: f64, dir2: Option<(P2, usize, f64)> },
    /// Copies round `center`, evenly over a full turn.
    Circular { seed: P2, center: P2, count: usize },
}

#[derive(Debug, Clone)]
pub struct HoleGroup {
    pub r: f64,
    /// A counterbore: its radius and depth.
    pub cb: Option<(f64, f64)>,
    /// The level of the face the holes start on.
    pub level: f64,
    /// Drilled against the direction (from a top face).
    pub down: bool,
    /// `None`: through all.
    pub depth: Option<f64>,
    pub centers: Vec<P2>,
    pub pattern: Pattern,
}

#[derive(Debug, Clone)]
pub struct Pocket {
    pub lp: Loop,
    pub level: f64,
    pub down: bool,
    pub depth: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct FilletGroup {
    pub r: f64,
    /// Each edge: its corner in the plane and the height of its middle.
    pub edges: Vec<(P2, f64)>,
}

#[derive(Debug, Clone, Default)]
pub struct Recipe {
    pub extrudes: Vec<Extrude>,
    pub pockets: Vec<Pocket>,
    pub holes: Vec<HoleGroup>,
    pub fillets: Vec<FilletGroup>,
    /// The rounded corners of the pockets: filleted after the pockets are cut.
    pub pocket_fillets: Vec<FilletGroup>,
    /// Why parts of the section could not be read as features; the rebuild then falls back to one
    /// extrude per slab.
    pub problems: Vec<String>,
}

/// A loop of one slab, as read: snapped, with its rounded corners taken out.
#[derive(Debug, Clone)]
struct Read {
    lp: Loop,
    fillets: Vec<Fillet>,
    outer: bool,
}

/// `anchors`: the values of the slabs read before this one, sorted; this slab's loops are
/// snapped onto them where they agree within `o.same`.
fn read_slab(s: &SlabSection, o: Options, anchors: &[f64]) -> Vec<Read> {
    let depth = |i: usize| -> usize {
        // A point on the loop itself: a loop's middle can lie in a hole of its own.
        let p = s.loops.get(i).and_then(|l| l.segs.first()).map(profile::Seg::start).unwrap_or([0.0; 2]);
        s.loops.iter().enumerate().filter(|(j, l)| *j != i && l.contains(p)).count()
    };
    (0..s.loops.len())
        .filter_map(|i| {
            let raw = s.loops.get(i)?;
            let outer = depth(i) % 2 == 0;
            let (sharp, fillets) = if raw.circle().is_some() || !o.fillets { (raw.clone(), Vec::new()) } else { profile::remove_fillets_keeping(raw, &o.keep_arcs) };
            // Snapped; else at least with its joints re-derived from its (refitted) circles, so
            // tangencies are exact; else as fitted.
            // Snapped to round values; else on a 0.1 µm grid (so near-identical readings in two
            // slabs become identical); else with its joints re-derived; else as read.
            let snapped = profile::snap_loop(&sharp, o.snap, o.moves, o.positions)
                .or_else(|| o.positions.then(|| profile::grid_loop(&sharp, 1e-4, o.moves)).flatten())
                .or_else(|| profile::snap_loop(&sharp, 0.0, o.moves, o.positions));
            // Onto the numbers of the slabs before it, so touching outlines share their corners.
            let snapped = snapped.map(|lp| profile::anchor_loop(&lp, anchors, o.same, o.moves).unwrap_or(lp));
            let Some(lp) = snapped else {
                // As read, rounded corners and all: its curves are known to join. Still onto the
                // numbers of the slabs before it where that keeps it whole.
                let lp = profile::anchor_loop(raw, anchors, o.same, o.moves).unwrap_or_else(|| raw.clone());
                return Some(Read { lp: profile::typed_loop(&lp, o.snap, o.moves), fillets: Vec::new(), outer });
            };
            // Then as a person types it. The slabs after this one are read onto these numbers.
            let lp = profile::typed_loop(&lp, o.snap, o.moves);
            // Corners from the snapped loop (the nearest joint), radii snapped.
            let joints: Vec<P2> = lp.segs.iter().map(profile::Seg::end).collect();
            let fillets = fillets
                .into_iter()
                .map(|f| {
                    let corner = joints
                        .iter()
                        .copied()
                        .min_by(|a, b| d2(*a, f.corner).total_cmp(&d2(*b, f.corner)))
                        .unwrap_or(f.corner);
                    Fillet { corner, r: profile::snap(f.r, o.snap) }
                })
                .collect();
            Some(Read { lp, fillets, outer })
        })
        .collect()
}

fn d2(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// Whether slab `reads` has material at `p`: inside an odd number of its loops.
fn material(reads: &[Read], p: P2) -> bool {
    reads.iter().filter(|r| r.lp.contains(p)).count() % 2 == 1
}

fn same_sets(a: &[&Loop], b: &[&Loop], tol: f64) -> bool {
    a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| x.same(y, tol)))
}

/// A round opening as read: radius, counterbore, start level, drilled down, depth, centre.
type HoleRead = (f64, Option<(f64, f64)>, f64, bool, Option<f64>, P2);

/// One opening followed through consecutive slabs.
struct Span {
    lp: Loop,
    fillets: Vec<Fillet>,
    a: usize,
    b: usize,
}

pub fn build(slabs: &[SlabSection], o: Options) -> Recipe {
    let mut recipe = Recipe::default();
    // Each slab is snapped onto the values of the slabs read before it.
    let mut anchors: Vec<f64> = Vec::new();
    let mut reads: Vec<Vec<Read>> = Vec::with_capacity(slabs.len());
    for s in slabs {
        let read = read_slab(s, o, &anchors);
        anchors.extend(read.iter().flat_map(|r| profile::loop_values(&r.lp)));
        anchors.sort_by(f64::total_cmp);
        anchors.dedup();
        reads.push(read);
    }
    let n = slabs.len();
    let level_top = |i: usize| slabs.get(i).map_or(0.0, |s| s.to);
    let level_bottom = |i: usize| slabs.get(i).map_or(0.0, |s| s.from);
    let has = |i: usize, p: P2| reads.get(i).is_some_and(|r| material(r, p));

    // Runs: consecutive slabs with the same outer loops.
    let outers = |i: usize| -> Vec<&Loop> { reads.get(i).map(|r| r.iter().filter(|x| x.outer).map(|x| &x.lp).collect()).unwrap_or_default() };
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for i in 0..n {
        match runs.last_mut() {
            Some(run) if same_sets(&outers(run.0), &outers(i), o.same) => run.1 = i,
            _ => runs.push((i, i)),
        }
    }

    // Openings: inner loops followed up the stack.
    let mut spans: Vec<Span> = Vec::new();
    for (i, slab) in reads.iter().enumerate() {
        for r in slab.iter().filter(|r| !r.outer) {
            match spans.iter_mut().find(|s| s.b + 1 == i && s.lp.same(&r.lp, o.same)) {
                Some(s) => s.b = i,
                None => spans.push(Span { lp: r.lp.clone(), fillets: r.fillets.clone(), a: i, b: i }),
            }
        }
    }
    let mut windows: Vec<(usize, Loop, Vec<Fillet>)> = Vec::new();
    let mut holes: Vec<(f64, f64, bool, Option<f64>, P2)> = Vec::new();
    for s in &spans {
        let p = s.lp.rim_point();
        let open_top = !has(s.b + 1, p);
        let open_bottom = s.a == 0 || !has(s.a - 1, p);
        let clear_above = (s.b + 1..n).all(|i| !has(i, p));
        let clear_below = (0..s.a).all(|i| !has(i, p));
        let height = level_top(s.b) - level_bottom(s.a);
        let run = runs.iter().position(|r| r.0 == s.a && r.1 == s.b);
        if let Some((c, r)) = s.lp.circle() {
            if open_top || open_bottom {
                let down = open_top;
                let level = if down { level_top(s.b) } else { level_bottom(s.a) };
                let through = if down { clear_below } else { clear_above };
                holes.push((r, level, down, (!through).then_some(height), c));
                continue;
            }
        } else if let Some(run) = run.filter(|_| o.windows) {
            // A shaped opening through exactly one run stays in that run's sketch.
            windows.push((run, s.lp.clone(), s.fillets.clone()));
            continue;
        } else if open_top || open_bottom {
            let down = open_top;
            let level = if down { level_top(s.b) } else { level_bottom(s.a) };
            let through = if down { clear_below } else { clear_above };
            let mid = 0.5 * (level_top(s.b) + level_bottom(s.a));
            if !s.fillets.is_empty() {
                add_fillets(&mut recipe.pocket_fillets, &s.fillets, mid, o.moves);
            }
            recipe.pockets.push(Pocket { lp: s.lp.clone(), level, down, depth: (!through).then_some(height) });
            continue;
        }
        if let Some(run) = run {
            windows.push((run, s.lp.clone(), s.fillets.clone()));
        } else {
            recipe.problems.push(format!(
                "an opening from {:.3} to {:.3} mm is closed at both ends, so no single feature makes it",
                level_bottom(s.a),
                level_top(s.b)
            ));
        }
    }

    // Extrudes: the base first, then outwards from it. The base is the biggest of the runs whose
    // section is in the fewest pieces: a new extrude makes one body per piece, and the joins
    // after it name one body only. Golden rail-frame: its biggest run is the base plate and
    // three separate rails, which made four bodies (decision 128); its wall, one piece, is the
    // base now, and the rails join onto it.
    let volume = |run: (usize, usize), k: usize| -> f64 {
        let area: f64 = outers(run.0).iter().map(|l| l.area()).sum::<f64>()
            - windows.iter().filter(|w| w.0 == k).map(|w| w.1.area()).sum::<f64>();
        area * (level_top(run.1) - level_bottom(run.0))
    };
    let pieces = |k: usize| runs.get(k).map_or(usize::MAX, |r| outers(r.0).len());
    // A run with no section (a slab that never closed, left empty) has no pieces at all: never
    // the base (decision 157: the user's 20mm, a 0.02 mm slab at its top).
    let fewest = (0..runs.len()).map(pieces).filter(|&n| n > 0).min().unwrap_or(0);
    let base = (0..runs.len())
        .filter(|&k| pieces(k) == fewest)
        .max_by(|&a, &b| volume(runs.get(a).copied().unwrap_or((0, 0)), a).total_cmp(&volume(runs.get(b).copied().unwrap_or((0, 0)), b)))
        .unwrap_or(0);
    let order: Vec<(usize, Side)> = std::iter::once((base, Side::Base))
        .chain((base + 1..runs.len()).map(|k| (k, Side::Up)))
        .chain((0..base).rev().map(|k| (k, Side::Down)))
        .collect();
    for (k, side) in order {
        let Some(&(a, b)) = runs.get(k) else { continue };
        let Some(slab) = reads.get(a) else { continue };
        let mut loops: Vec<Loop> = slab.iter().filter(|r| r.outer).map(|r| r.lp.clone()).collect();
        let mid = 0.5 * (level_bottom(a) + level_top(b));
        for r in slab.iter().filter(|r| r.outer) {
            add_fillets(&mut recipe.fillets, &r.fillets, mid, o.moves);
        }
        for (_, lp, fillets) in windows.iter().filter(|w| w.0 == k) {
            loops.push(lp.clone());
            add_fillets(&mut recipe.fillets, fillets, mid, o.moves);
        }
        recipe.extrudes.push(Extrude { from: level_bottom(a), to: level_top(b), loops, side });
    }

    // Counterbores: a wider blind hole whose floor is where a narrower one on the same axis
    // starts is one counterbored hole. Its depth counts from the top, as SolidCraft's does.
    let mut cb_holes: Vec<HoleRead> = Vec::new();
    let mut used = vec![false; holes.len()];
    for (i, &(r, level, down, depth, c)) in holes.iter().enumerate() {
        let Some(dw) = depth else { continue };
        let floor = if down { level - dw } else { level + dw };
        let inner = holes.iter().enumerate().find(|(j, h)| {
            *j != i && h.2 == down && h.0 < r - o.same && (h.1 - floor).abs() <= o.same && d2(h.4, c).sqrt() <= o.same
        });
        if let Some((j, h)) = inner {
            if used.get(i).copied().unwrap_or(true) || used.get(j).copied().unwrap_or(true) {
                continue;
            }
            cb_holes.push((h.0, Some((r, dw)), level, down, h.3.map(|d| d + dw), c));
            for k in [i, j] {
                if let Some(u) = used.get_mut(k) {
                    *u = true;
                }
            }
        }
    }
    for (i, &(r, level, down, depth, c)) in holes.iter().enumerate() {
        if !used.get(i).copied().unwrap_or(false) {
            cb_holes.push((r, None, level, down, depth, c));
        }
    }

    // Holes: grouped by size, start and depth, then patterns found in each group.
    let close = |a: f64, b: f64| (a - b).abs() <= o.same;
    for (r, cb, level, down, depth, c) in cb_holes {
        match recipe.holes.iter_mut().find(|g| {
            close(g.r, r)
                && match (g.cb, cb) {
                    (None, None) => true,
                    (Some(x), Some(y)) => close(x.0, y.0) && close(x.1, y.1),
                    _ => false,
                }
                && close(g.level, level)
                && g.down == down
                && match (g.depth, depth) {
                    (None, None) => true,
                    (Some(x), Some(y)) => (x - y).abs() <= o.same,
                    _ => false,
                }
        }) {
            Some(g) => g.centers.push(c),
            None => recipe.holes.push(HoleGroup { r, cb, level, down, depth, centers: vec![c], pattern: Pattern::Points }),
        }
    }
    // Drill from the outside in: a hole that starts on a floor another one leaves comes after it.
    recipe.holes.sort_by(|a, b| {
        let key = |g: &HoleGroup| if g.down { -g.level } else { g.level };
        key(a).total_cmp(&key(b))
    });
    for g in &mut recipe.holes {
        g.centers.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
        g.pattern = find_pattern(&g.centers, o);
    }
    recipe.holes = recipe.holes.into_iter().flat_map(|g| by_ring(g, o)).collect();
    recipe
}

/// A group in no one pattern, as a group for each ring its holes make (each a circular pattern)
/// and one for the rest; any other group as it is.
fn by_ring(g: HoleGroup, o: Options) -> Vec<HoleGroup> {
    let Some(split) = (g.pattern == Pattern::Points).then(|| crate::rings::split(&g.centers, o.same)).flatten() else { return vec![g] };
    let part = |of: &Vec<usize>| {
        let centers: Vec<P2> = of.iter().map(|&i| g.centers[i]).collect();
        HoleGroup { pattern: find_pattern(&centers, o), centers, ..g.clone() }
    };
    split.rings.iter().chain(Some(&split.rest).filter(|r| !r.is_empty())).map(part).collect()
}

/// Adds each rounded corner to the group of its radius: radii within `tol` (the distance a value
/// may move, `o.moves`) are one Fillet, whose radius is the mean of its readings. One round read
/// in several slabs comes out a little different in each (Dyson mount: R14.143, 14.155, 14.163),
/// and as separate radius groups SolidCraft refused them (decision 122).
fn add_fillets(groups: &mut Vec<FilletGroup>, fillets: &[Fillet], mid: f64, tol: f64) {
    for f in fillets {
        match groups.iter_mut().find(|g| (g.r - f.r).abs() <= tol) {
            Some(g) => {
                g.edges.push((f.corner, mid));
                g.r += (f.r - g.r) / g.edges.len() as f64;
            }
            None => groups.push(FilletGroup { r: f.r, edges: vec![(f.corner, mid)] }),
        }
    }
}

/// Distinct values (within `tol`), sorted.
fn distinct(values: impl Iterator<Item = f64>, tol: f64) -> Vec<f64> {
    let mut v: Vec<f64> = values.collect();
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() <= tol);
    v
}

fn even(v: &[f64], tol: f64) -> Option<f64> {
    let step = v.get(1).zip(v.first()).map(|(b, a)| b - a)?;
    v.windows(2).all(|w| ((w[1] - w[0]) - step).abs() <= tol).then_some(step)
}

pub fn find_pattern(centers: &[P2], o: Options) -> Pattern {
    let n = centers.len();
    let tol = o.same;
    if n < 2 {
        return Pattern::Points;
    }
    // A grid along the sketch axes.
    let xs = distinct(centers.iter().map(|c| c[0]), tol);
    let ys = distinct(centers.iter().map(|c| c[1]), tol);
    if xs.len() * ys.len() == n {
        let all = xs.iter().all(|x| ys.iter().all(|y| centers.iter().any(|c| (c[0] - x).abs() <= tol && (c[1] - y).abs() <= tol)));
        let sx = if xs.len() > 1 { even(&xs, tol) } else { Some(0.0) };
        let sy = if ys.len() > 1 { even(&ys, tol) } else { Some(0.0) };
        if let (true, Some(sx), Some(sy), Some(&x0), Some(&y0)) = (all, sx, sy, xs.first(), ys.first()) {
            let seed = [x0, y0];
            let sx = profile::snap(sx, o.snap);
            let sy = profile::snap(sy, o.snap);
            return match (xs.len(), ys.len()) {
                (nx, 1) => Pattern::Grid { seed, dir1: [1.0, 0.0], count1: nx, spacing1: sx, dir2: None },
                (1, ny) => Pattern::Grid { seed, dir1: [0.0, 1.0], count1: ny, spacing1: sy, dir2: None },
                (nx, ny) => Pattern::Grid { seed, dir1: [1.0, 0.0], count1: nx, spacing1: sx, dir2: Some(([0.0, 1.0], ny, sy)) },
            };
        }
    }
    // Evenly round a centre.
    if n >= 3 {
        let center = centers.iter().fold([0.0, 0.0], |a, c| [a[0] + c[0] / n as f64, a[1] + c[1] / n as f64]);
        let radius = d2(centers.first().copied().unwrap_or(center), center).sqrt();
        let mut angles: Vec<f64> = centers.iter().map(|c| (c[1] - center[1]).atan2(c[0] - center[0])).collect();
        angles.sort_by(f64::total_cmp);
        let step = std::f64::consts::TAU / n as f64;
        let round = radius > tol
            && centers.iter().all(|c| (d2(*c, center).sqrt() - radius).abs() <= tol)
            && angles.windows(2).all(|w| ((w[1] - w[0]) - step).abs() * radius <= tol);
        if round {
            let center = if o.positions { [profile::snap(center[0], o.snap), profile::snap(center[1], o.snap)] } else { center };
            // The seed from the snapped pitch radius and start angle, so every copy lands where
            // the pattern puts it (a separately snapped seed would turn its error round the circle).
            let radius = profile::snap(radius, o.snap);
            let first = angles.iter().copied().min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.0);
            let deg = profile::snap_steps(first.to_degrees(), (o.snap / radius).to_degrees(), &[15.0, 5.0, 1.0, 0.5, 0.1, 0.01]);
            let t = deg.to_radians();
            let seed = [center[0] + radius * t.cos(), center[1] + radius * t.sin()];
            return Pattern::Circular { seed, center, count: n };
        }
    }
    // Evenly along one slanted line.
    if let (Some(a), Some(b)) = (centers.first(), centers.last()) {
        let len = d2(*a, *b).sqrt();
        if len > tol {
            let dir = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
            let mut t: Vec<f64> = centers.iter().map(|c| (c[0] - a[0]) * dir[0] + (c[1] - a[1]) * dir[1]).collect();
            t.sort_by(f64::total_cmp);
            let on_line = centers.iter().all(|c| ((c[0] - a[0]) * dir[1] - (c[1] - a[1]) * dir[0]).abs() <= tol);
            if let (true, Some(step)) = (on_line, even(&t, tol)) {
                return Pattern::Grid { seed: *a, dir1: dir, count1: n, spacing1: profile::snap(step, o.snap), dir2: None };
            }
        }
    }
    Pattern::Points
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::Seg;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Loop {
        Loop {
            segs: vec![
                Seg::Line { a: [x0, y0], b: [x1, y0] },
                Seg::Line { a: [x1, y0], b: [x1, y1] },
                Seg::Line { a: [x1, y1], b: [x0, y1] },
                Seg::Line { a: [x0, y1], b: [x0, y0] },
            ],
        }
    }
    fn circle(x: f64, y: f64, r: f64) -> Loop {
        Loop { segs: vec![Seg::Circle { c: [x, y], r }] }
    }
    const O: Options = Options { snap: 0.005, moves: 0.025, same: 0.01, positions: true, windows: true, fillets: true, keep_arcs: NO_ARCS };

    fn poly(pts: &[P2]) -> Loop {
        Loop { segs: (0..pts.len()).map(|i| Seg::Line { a: pts[i], b: pts[(i + 1) % pts.len()] }).collect() }
    }

    #[test]
    fn touching_slabs_share_their_corners() {
        // Two readings of one corner, 0.02 µm apart: a boolean refuses to join faces whose
        // corners are that close and yet not the same.
        let lower = poly(&[[0.12345495, 0.0], [70.0, 0.0], [70.0, 35.0], [0.0, 35.0]]);
        let upper = poly(&[[0.12345493, 0.0], [60.0, 0.0], [60.0, 35.0], [0.0, 35.0]]);
        let slabs = vec![SlabSection { from: 0.0, to: 0.6, loops: vec![lower] }, SlabSection { from: 0.6, to: 0.9, loops: vec![upper] }];
        // Positions not snapped to round values (a frame off the world axes, or a loop whose snap
        // would move it too far): only the anchoring can make them agree.
        let r = build(&slabs, Options { positions: false, ..O });
        assert_eq!(r.extrudes.len(), 2);
        let corner = |e: &Extrude| -> f64 {
            e.loops[0].segs.iter().map(|s| s.start()).filter(|p| p[1].abs() < 1e-9 && p[0] < 1.0).map(|p| p[0]).next().unwrap()
        };
        assert_eq!(corner(&r.extrudes[0]), corner(&r.extrudes[1]));
    }

    #[test]
    fn the_base_is_a_run_in_one_piece() {
        // Golden rail-frame read along X (decision 128): a wall, then the base plate and a rail
        // as two separate pieces over a longer run, then the other wall.
        let wall = rect(0.0, 0.0, 100.0, 43.0);
        let middle = vec![rect(0.0, 0.0, 100.0, 5.0), circle(50.0, 40.0, 3.0)];
        let slabs = vec![
            SlabSection { from: 0.0, to: 4.0, loops: vec![wall.clone()] },
            SlabSection { from: 4.0, to: 56.0, loops: middle },
            SlabSection { from: 56.0, to: 60.0, loops: vec![wall] },
        ];
        let r = build(&slabs, O);
        assert!(r.problems.is_empty(), "{:?}", r.problems);
        assert_eq!(r.extrudes.len(), 3);
        // Either wall: they are the same.
        assert_eq!(r.extrudes[0].side, Side::Base);
        assert_eq!(r.extrudes[0].height(), 4.0);
        assert!(r.extrudes.iter().any(|e| e.from == 4.0 && e.loops.len() == 2));
    }

    #[test]
    fn plate_with_boss_and_bore() {
        let slabs = vec![
            SlabSection { from: 0.0, to: 10.0, loops: vec![rect(0.0, 0.0, 80.0, 50.0), circle(40.0, 25.0, 6.00003)] },
            SlabSection { from: 10.0, to: 25.0, loops: vec![circle(40.0, 25.0, 12.0), circle(40.0, 25.0, 5.99998)] },
        ];
        let r = build(&slabs, O);
        assert!(r.problems.is_empty(), "{:?}", r.problems);
        assert_eq!(r.extrudes.len(), 2);
        assert_eq!(r.extrudes[0].side, Side::Base);
        assert_eq!((r.extrudes[0].from, r.extrudes[0].to), (0.0, 10.0));
        assert_eq!(r.extrudes[1].side, Side::Up);
        assert_eq!(r.extrudes[0].loops.len(), 1, "the bore is a hole, not part of the sketch");
        assert_eq!(r.holes.len(), 1);
        let h = &r.holes[0];
        assert_eq!((h.r, h.level, h.down, h.depth), (6.0, 25.0, true, None));
    }

    #[test]
    fn block_with_pocket_and_four_holes() {
        let mut bottom = vec![rect(0.0, 0.0, 60.0, 40.0)];
        let mut top = vec![rect(0.0, 0.0, 60.0, 40.0), rect(15.0, 10.0, 45.0, 30.0)];
        for (x, y) in [(5.0, 5.0), (55.0, 5.0), (5.0, 35.0), (55.0, 35.0)] {
            bottom.push(circle(x, y, 2.0));
            top.push(circle(x, y, 2.0));
        }
        let slabs = vec![SlabSection { from: 0.0, to: 12.0, loops: bottom }, SlabSection { from: 12.0, to: 20.0, loops: top }];
        let r = build(&slabs, O);
        assert_eq!(r.extrudes.len(), 1, "one run: the outline doesn't change");
        assert_eq!((r.extrudes[0].from, r.extrudes[0].to), (0.0, 20.0));
        assert_eq!(r.pockets.len(), 1);
        assert_eq!((r.pockets[0].level, r.pockets[0].down, r.pockets[0].depth), (20.0, true, Some(8.0)));
        assert_eq!(r.holes.len(), 1);
        assert_eq!(
            r.holes[0].pattern,
            Pattern::Grid { seed: [5.0, 5.0], dir1: [1.0, 0.0], count1: 2, spacing1: 50.0, dir2: Some(([0.0, 1.0], 2, 30.0)) }
        );
    }

    #[test]
    fn a_blind_hole_from_below_and_a_window() {
        let slabs = vec![
            SlabSection { from: 0.0, to: 5.0, loops: vec![rect(0.0, 0.0, 30.0, 30.0), circle(15.0, 15.0, 3.0), rect(2.0, 2.0, 6.0, 6.0)] },
            SlabSection { from: 5.0, to: 10.0, loops: vec![rect(0.0, 0.0, 30.0, 30.0), rect(2.0, 2.0, 6.0, 6.0)] },
        ];
        let r = build(&slabs, O);
        assert_eq!(r.extrudes.len(), 1);
        assert_eq!(r.extrudes[0].loops.len(), 2, "the square window stays in the sketch");
        let h = &r.holes[0];
        assert_eq!((h.level, h.down, h.depth), (0.0, false, Some(5.0)));
    }

    #[test]
    fn counterbore() {
        let slabs = vec![
            SlabSection { from: 0.0, to: 5.5, loops: vec![rect(0.0, 0.0, 60.0, 30.0), circle(15.0, 15.0, 3.3), circle(45.0, 15.0, 3.3)] },
            SlabSection { from: 5.5, to: 12.0, loops: vec![rect(0.0, 0.0, 60.0, 30.0), circle(15.0, 15.0, 5.5), circle(45.0, 15.0, 5.5)] },
        ];
        let r = build(&slabs, O);
        assert_eq!(r.holes.len(), 1, "{:?}", r.holes);
        let h = &r.holes[0];
        assert_eq!((h.r, h.cb, h.level, h.down, h.depth), (3.3, Some((5.5, 6.5)), 12.0, true, None));
        assert!(matches!(h.pattern, Pattern::Grid { count1: 2, .. }));
    }

    #[test]
    fn bolt_circle() {
        let centers: Vec<P2> = (0..6)
            .map(|i| {
                let t = std::f64::consts::TAU * f64::from(i) / 6.0 + 0.3;
                [10.0 + 25.0 * t.cos(), -4.0 + 25.0 * t.sin()]
            })
            .collect();
        match find_pattern(&centers, O) {
            Pattern::Circular { center, count, .. } => {
                assert_eq!(count, 6);
                assert_eq!(center, [10.0, -4.0]);
            }
            p => panic!("{p:?}"),
        }
        assert_eq!(find_pattern(&[[0.0, 0.0], [1.0, 3.0], [7.0, 1.0]], O), Pattern::Points);
        assert!(matches!(find_pattern(&[[0.0, 0.0], [3.0, 4.0], [6.0, 8.0]], O), Pattern::Grid { count1: 3, spacing1: 5.0, .. }));
    }

    #[test]
    fn a_sealed_cavity_is_a_problem() {
        let slabs = vec![
            SlabSection { from: 0.0, to: 2.0, loops: vec![rect(0.0, 0.0, 10.0, 10.0)] },
            SlabSection { from: 2.0, to: 4.0, loops: vec![rect(0.0, 0.0, 10.0, 10.0), rect(3.0, 3.0, 7.0, 7.0)] },
            SlabSection { from: 4.0, to: 6.0, loops: vec![rect(0.0, 0.0, 10.0, 10.0)] },
        ];
        let r = build(&slabs, O);
        assert_eq!(r.problems.len(), 1);
    }
}
