//! 2D profiles: the closed loops of lines, arcs and circles a cross-section is made of, and what
//! the rebuild reads from them: areas, containment, corner fillets, and values snapped to the
//! round numbers a designer would have typed.

pub type P2 = [f64; 2];

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: P2, s: f64) -> P2 {
    [a[0] * s, a[1] * s]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn len(a: P2) -> f64 {
    dot(a, a).sqrt()
}
fn dist(a: P2, b: P2) -> f64 {
    len(sub(a, b))
}
fn unit(a: P2) -> Option<P2> {
    let l = len(a);
    (l > 1e-300).then(|| mul(a, 1.0 / l))
}
fn perp(a: P2) -> P2 {
    [-a[1], a[0]]
}

#[derive(Debug, Clone, PartialEq)]
pub enum Seg {
    Line { a: P2, b: P2 },
    /// From `a` to `b` about `c`, counter-clockwise when `ccw`.
    Arc { c: P2, r: f64, a: P2, b: P2, ccw: bool },
    Circle { c: P2, r: f64 },
}

impl Seg {
    pub fn start(&self) -> P2 {
        match self {
            Seg::Line { a, .. } | Seg::Arc { a, .. } => *a,
            Seg::Circle { c, r } => [c[0] + r, c[1]],
        }
    }
    pub fn end(&self) -> P2 {
        match self {
            Seg::Line { b, .. } | Seg::Arc { b, .. } => *b,
            Seg::Circle { c, r } => [c[0] + r, c[1]],
        }
    }
    pub fn reversed(&self) -> Seg {
        match self {
            Seg::Line { a, b } => Seg::Line { a: *b, b: *a },
            Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: *c, r: *r, a: *b, b: *a, ccw: !ccw },
            Seg::Circle { .. } => self.clone(),
        }
    }
    /// Signed sweep of an arc, radians: positive counter-clockwise, in (0, 2π].
    pub fn sweep(&self) -> f64 {
        match self {
            Seg::Arc { c, a, b, ccw, .. } => {
                let ta = (a[1] - c[1]).atan2(a[0] - c[0]);
                let tb = (b[1] - c[1]).atan2(b[0] - c[0]);
                let mut s = tb - ta;
                if *ccw {
                    while s <= 1e-12 {
                        s += std::f64::consts::TAU;
                    }
                    s
                } else {
                    while s >= -1e-12 {
                        s -= std::f64::consts::TAU;
                    }
                    s
                }
            }
            Seg::Circle { .. } => std::f64::consts::TAU,
            Seg::Line { .. } => 0.0,
        }
    }
    /// Unit direction of travel at the start and at the end.
    fn tangents(&self) -> (P2, P2) {
        match self {
            Seg::Line { a, b } => {
                let d = unit(sub(*b, *a)).unwrap_or([1.0, 0.0]);
                (d, d)
            }
            Seg::Arc { c, a, b, ccw, .. } => {
                let s = if *ccw { 1.0 } else { -1.0 };
                let ta = unit(perp(sub(*a, *c))).unwrap_or([1.0, 0.0]);
                let tb = unit(perp(sub(*b, *c))).unwrap_or([1.0, 0.0]);
                (mul(ta, s), mul(tb, s))
            }
            Seg::Circle { .. } => ([0.0, 1.0], [0.0, 1.0]),
        }
    }
    /// Points along the segment, for containment tests (not geometry output).
    fn polyline(&self, out: &mut Vec<P2>) {
        match self {
            Seg::Line { a, .. } => out.push(*a),
            Seg::Arc { c, r, a, .. } => {
                let t0 = (a[1] - c[1]).atan2(a[0] - c[0]);
                let sweep = self.sweep();
                let n = ((sweep.abs() / std::f64::consts::TAU) * 64.0).ceil().max(2.0) as usize;
                for i in 0..n {
                    let t = t0 + sweep * i as f64 / n as f64;
                    out.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                }
            }
            Seg::Circle { c, r } => {
                for i in 0..64 {
                    let t = std::f64::consts::TAU * f64::from(i) / 64.0;
                    out.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                }
            }
        }
    }
}

/// Whether `p` is inside the closed polygon `poly` (even-odd rule).
fn polygon_contains(poly: &[P2], p: P2) -> bool {
    let mut inside = false;
    for (i, a) in poly.iter().enumerate() {
        let b = poly.get((i + 1) % poly.len()).copied().unwrap_or(*a);
        if (a[1] > p[1]) != (b[1] > p[1]) {
            let x = a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]);
            if p[0] < x {
                inside = !inside;
            }
        }
    }
    inside
}

/// Distance from `p` to the closed polygon `poly`'s sides.
fn polygon_distance(poly: &[P2], p: P2) -> f64 {
    sides(poly).map(|(a, b)| side_distance(a, b, p)).fold(f64::INFINITY, f64::min)
}

/// The closed polygon `poly`'s sides.
fn sides(poly: &[P2]) -> impl Iterator<Item = (P2, P2)> + '_ {
    poly.iter().zip(poly.iter().cycle().skip(1)).map(|(a, b)| (*a, *b))
}

/// The point of the side from `a` to `b` nearest to `p`.
fn on_side(a: P2, b: P2, p: P2) -> P2 {
    let d = sub(b, a);
    let l2 = dot(d, d);
    let t = if l2 > 0.0 { (dot(sub(p, a), d) / l2).clamp(0.0, 1.0) } else { 0.0 };
    add(a, mul(d, t))
}

fn side_distance(a: P2, b: P2, p: P2) -> f64 {
    dist(p, on_side(a, b, p))
}

/// The sides a box is drawn round ([`Polygon`]).
const RUN: usize = 8;

/// A closed polygon with a box round every [`RUN`] sides: a point's place and distance are read
/// from the few sides that matter, to the last digit as from all of them (decision 315-p3.1).
#[derive(Clone, Debug)]
pub struct Polygon {
    corners: Vec<P2>,
    boxes: Vec<(P2, P2)>,
}

impl Polygon {
    fn new(corners: Vec<P2>) -> Polygon {
        let ends: Vec<(P2, P2)> = sides(&corners).collect();
        let boxes = ends
            .chunks(RUN)
            .map(|run| {
                // A little wider, for the rounding of a point on a side.
                let (lo, hi) = corner_box(run.iter().flat_map(|(a, b)| [a, b]));
                (lo.map(|v| v - 1e-9 * (1.0 + v.abs())), hi.map(|v| v + 1e-9 * (1.0 + v.abs())))
            })
            .collect();
        Polygon { corners, boxes }
    }

    /// The sides of the box at `k`.
    fn run(&self, k: usize) -> impl Iterator<Item = (P2, P2)> + '_ {
        let n = self.corners.len();
        (k * RUN..((k + 1) * RUN).min(n)).map(move |i| (self.corners[i], self.corners[if i + 1 == n { 0 } else { i + 1 }]))
    }

    /// As [`polygon_contains`].
    fn contains(&self, p: P2) -> bool {
        let mut inside = false;
        for (k, (lo, hi)) in self.boxes.iter().enumerate() {
            // No side of it crosses the line to the right of `p`.
            if p[1] < lo[1] || p[1] >= hi[1] {
                continue;
            }
            for (a, b) in self.run(k) {
                if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// As [`polygon_distance`]; where that is further than `limit`, it is more than `limit` too.
    fn distance(&self, p: P2, limit: f64) -> f64 {
        // The square of the distance: the root of the least square is the least distance.
        let mut best = f64::INFINITY;
        let limit = limit * limit * (1.0 + 1e-9);
        for (k, (lo, hi)) in self.boxes.iter().enumerate() {
            let off = |i: usize| (lo[i] - p[i]).max(p[i] - hi[i]).max(0.0);
            let (x, y) = (off(0), off(1));
            if x * x + y * y > best.min(limit) {
                continue;
            }
            for (a, b) in self.run(k) {
                let v = sub(p, on_side(a, b, p));
                best = best.min(dot(v, v));
            }
        }
        best.sqrt()
    }
}

/// The box round some points.
fn corner_box<'a>(points: impl Iterator<Item = &'a P2>) -> (P2, P2) {
    points.fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]))
}

/// A loop's polygons, drawn once ([`Loop::outline`]): a circle as itself.
#[derive(Clone, Debug)]
pub enum Outline {
    Circle(P2, f64),
    /// The polygon [`Loop::contains`] tests, and the finer one [`Loop::boundary_distance`] measures.
    Polygons { coarse: Polygon, fine: Polygon },
}

impl Outline {
    /// As [`Loop::contains`].
    pub fn contains(&self, p: P2) -> bool {
        match self {
            Outline::Circle(c, r) => dist(p, *c) < *r,
            Outline::Polygons { coarse, .. } => coarse.contains(p),
        }
    }

    /// As [`Loop::boundary_distance`]; where that is further than `limit`, some number more than `limit`.
    pub fn boundary_distance(&self, p: P2, limit: f64) -> f64 {
        match self {
            Outline::Circle(c, r) => (dist(p, *c) - r).abs(),
            Outline::Polygons { fine, .. } => fine.distance(p, limit),
        }
    }

    /// The corners of the box round it.
    pub fn bounds(&self) -> (P2, P2) {
        match self {
            Outline::Circle(c, r) => ([c[0] - r, c[1] - r], [c[0] + r, c[1] + r]),
            Outline::Polygons { coarse, fine } => corner_box(coarse.corners.iter().chain(&fine.corners)),
        }
    }

    /// The corners a test at one point goes round: a work count.
    pub fn corners(&self) -> usize {
        match self {
            Outline::Circle(..) => 1,
            Outline::Polygons { coarse, fine } => coarse.corners.len() + fine.corners.len(),
        }
    }
}

/// A closed loop: each segment ends where the next starts, the last where the first starts. A
/// circle is a loop of one segment.
#[derive(Debug, Clone, PartialEq)]
pub struct Loop {
    pub segs: Vec<Seg>,
}

impl Loop {
    pub fn circle(&self) -> Option<(P2, f64)> {
        match self.segs.as_slice() {
            [Seg::Circle { c, r }] => Some((*c, *r)),
            _ => None,
        }
    }

    /// The size of a regular polygon of five sides or more: across its flats, or a side of one with
    /// an odd number. `None` for any other outline. (A square is a rectangle.)
    pub fn regular(&self) -> Option<f64> {
        // As near as the plugin asks of a polygon it gives the constraint.
        const NEAR: f64 = 3e-6;
        let n = self.segs.len();
        let corners: Vec<P2> = self.segs.iter().filter_map(|s| if let Seg::Line { a, .. } = s { Some(*a) } else { None }).collect();
        if n < 5 || corners.len() != n {
            return None;
        }
        let centre: P2 = std::array::from_fn(|k| corners.iter().map(|q| q[k]).sum::<f64>() / n as f64);
        let from = |q: &P2| [q[0] - centre[0], q[1] - centre[1]];
        let first = from(&corners[0]);
        let next = from(&corners[1]);
        // The way round from the first corner to the second; each corner is the first, turned.
        let step = std::f64::consts::TAU / n as f64 * (first[0] * next[1] - first[1] * next[0]).signum();
        let round = corners.iter().enumerate().all(|(i, q)| {
            let (sin, cos) = (step * i as f64).sin_cos();
            let q = from(q);
            (first[0] * cos - first[1] * sin - q[0]).hypot(first[0] * sin + first[1] * cos - q[1]) <= NEAR
        });
        let (radius, half) = (first[0].hypot(first[1]), 0.5 * step.abs());
        round.then(|| 2.0 * radius * if n.is_multiple_of(2) { half.cos() } else { half.sin() })
    }

    /// Signed area: positive when the loop runs counter-clockwise.
    pub fn signed_area(&self) -> f64 {
        let mut a = 0.0;
        for s in &self.segs {
            match s {
                Seg::Circle { r, .. } => return std::f64::consts::PI * r * r,
                Seg::Line { a: p, b: q } => a += 0.5 * cross(*p, *q),
                Seg::Arc { r, a: p, b: q, .. } => {
                    let t = s.sweep();
                    a += 0.5 * cross(*p, *q) + 0.5 * r * r * (t - t.sin());
                }
            }
        }
        a
    }

    pub fn area(&self) -> f64 {
        self.signed_area().abs()
    }

    pub fn reversed(&self) -> Loop {
        Loop { segs: self.segs.iter().rev().map(Seg::reversed).collect() }
    }

    pub(crate) fn polygon(&self) -> Vec<P2> {
        let mut out = Vec::new();
        for s in &self.segs {
            s.polyline(&mut out);
        }
        out
    }

    /// Whether `p` is inside (even-odd rule on a fine polygon of the loop).
    pub fn contains(&self, p: P2) -> bool {
        if let Some((c, r)) = self.circle() {
            return dist(p, c) < r;
        }
        polygon_contains(&self.polygon(), p)
    }

    /// The loop's polygons, made once for testing many points: [`Outline::contains`] and
    /// [`Outline::boundary_distance`] answer as [`Loop::contains`] and
    /// [`Loop::boundary_distance`] do, without drawing the polygons again for each point.
    pub fn outline(&self) -> Outline {
        match self.circle() {
            Some((c, r)) => Outline::Circle(c, r),
            None => Outline::Polygons { coarse: Polygon::new(self.polygon()), fine: Polygon::new(self.fine_polygon()) },
        }
    }

    /// The loop's size: the diagonal of its box.
    pub fn size(&self) -> f64 {
        let poly = self.polygon();
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in &poly {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        if poly.is_empty() { 0.0 } else { len(sub(hi, lo)) }
    }

    /// A point inside the loop, away from its edges.
    pub fn interior_point(&self) -> P2 {
        if let Some((c, _)) = self.circle() {
            return c;
        }
        let poly = self.polygon();
        let n = poly.len().max(1) as f64;
        let centroid = poly.iter().fold([0.0, 0.0], |acc, p| add(acc, mul(*p, 1.0 / n)));
        if self.contains(centroid) {
            return centroid;
        }
        // Step in from the middle of each edge until a point is inside.
        let ccw = self.signed_area() > 0.0;
        let eps = 1e-3 * self.size().max(1e-6);
        for (i, a) in poly.iter().enumerate() {
            let b = poly.get((i + 1) % poly.len()).copied().unwrap_or(*a);
            let Some(d) = unit(sub(b, *a)) else { continue };
            let inward = if ccw { perp(d) } else { mul(perp(d), -1.0) };
            let q = add(mul(add(*a, b), 0.5), mul(inward, eps));
            if self.contains(q) {
                return q;
            }
        }
        centroid
    }

    /// A point inside the region this loop bounds less `holes`, as far from its edges as a scan
    /// of its box finds: the point names the region (a sketch's region by a point, in a Program).
    /// A region's centroid can lie outside it (a bent wall), and an interior point can fall in a
    /// hole. `None`: no point found inside.
    pub fn region_point(&self, holes: &[Loop]) -> Option<P2> {
        let inside = |p: P2| self.contains(p) && !holes.iter().any(|h| h.contains(p));
        let poly = self.polygon();
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in &poly {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        const N: usize = 32;
        let mut best: Option<(f64, P2)> = None;
        if lo[0].is_finite() && hi[0].is_finite() {
            for i in 0..N {
                for j in 0..N {
                    let p = [lo[0] + (i as f64 + 0.5) / N as f64 * (hi[0] - lo[0]), lo[1] + (j as f64 + 0.5) / N as f64 * (hi[1] - lo[1])];
                    if !inside(p) {
                        continue;
                    }
                    let d = holes.iter().map(|h| h.boundary_distance(p)).fold(self.boundary_distance(p), f64::min);
                    if best.is_none_or(|(b, _)| d > b) {
                        best = Some((d, p));
                    }
                }
            }
        }
        let fallback = self.interior_point();
        best.map(|(_, p)| p).or_else(|| inside(fallback).then_some(fallback))
    }

    /// Distance from `p` to the loop's boundary (on a fine polygon of it: arcs within a few
    /// microns per millimetre of radius).
    pub fn boundary_distance(&self, p: P2) -> f64 {
        if let Some((c, r)) = self.circle() {
            return (dist(p, c) - r).abs();
        }
        polygon_distance(&self.fine_polygon(), p)
    }

    /// The fine polygon [`Loop::boundary_distance`] measures to: arcs in 1024 steps a turn.
    fn fine_polygon(&self) -> Vec<P2> {
        let mut poly = Vec::new();
        for s in &self.segs {
            match s {
                Seg::Arc { c, r, a, .. } => {
                    let t0 = (a[1] - c[1]).atan2(a[0] - c[0]);
                    let sweep = s.sweep();
                    let k = ((sweep.abs() / std::f64::consts::TAU) * 1024.0).ceil().max(2.0) as usize;
                    for i in 0..k {
                        let t = t0 + sweep * i as f64 / k as f64;
                        poly.push([c[0] + r * t.cos(), c[1] + r * t.sin()]);
                    }
                }
                _ => s.polyline(&mut poly),
            }
        }
        poly
    }

    /// A point just inside the loop's rim: what lies above or below an opening is judged there,
    /// since its middle can be over a narrower opening (a counterbore's floor is a ring).
    pub fn rim_point(&self) -> P2 {
        if let Some((c, r)) = self.circle() {
            return [c[0] + 0.98 * r, c[1]];
        }
        let poly = self.polygon();
        let ccw = self.signed_area() > 0.0;
        let eps = 1e-2 * self.size().max(1e-6);
        for (i, a) in poly.iter().enumerate() {
            let b = poly.get((i + 1) % poly.len()).copied().unwrap_or(*a);
            let Some(d) = unit(sub(b, *a)) else { continue };
            let inward = if ccw { perp(d) } else { mul(perp(d), -1.0) };
            let q = add(mul(add(*a, b), 0.5), mul(inward, eps));
            if self.contains(q) {
                return q;
            }
        }
        self.interior_point()
    }

    /// Whether two loops are the same shape in the same place, within `tol`, whatever their
    /// starting segment or direction.
    pub fn same(&self, other: &Loop, tol: f64) -> bool {
        if self.segs.len() != other.segs.len() || (self.area() - other.area()).abs() > tol * self.size().max(1.0) * 4.0 {
            return false;
        }
        let mut used = vec![false; other.segs.len()];
        'outer: for s in &self.segs {
            for (j, o) in other.segs.iter().enumerate() {
                if !used.get(j).copied().unwrap_or(true) && seg_same(s, o, tol) {
                    if let Some(u) = used.get_mut(j) {
                        *u = true;
                    }
                    continue 'outer;
                }
            }
            return false;
        }
        true
    }
}

fn seg_same(s: &Seg, o: &Seg, tol: f64) -> bool {
    let ends = |a: P2, b: P2, c: P2, d: P2| (dist(a, c) <= tol && dist(b, d) <= tol) || (dist(a, d) <= tol && dist(b, c) <= tol);
    match (s, o) {
        (Seg::Line { a, b }, Seg::Line { a: c, b: d }) => ends(*a, *b, *c, *d),
        (Seg::Arc { c, r, a, b, .. }, Seg::Arc { c: c2, r: r2, a: a2, b: b2, .. }) => {
            dist(*c, *c2) <= tol && (r - r2).abs() <= tol && ends(*a, *b, *a2, *b2)
        }
        (Seg::Circle { c, r }, Seg::Circle { c: c2, r: r2 }) => dist(*c, *c2) <= tol && (r - r2).abs() <= tol,
        _ => false,
    }
}

/// The area of material a section's loops enclose: a loop inside an even number of others is
/// material, inside an odd number a hole.
pub fn material_area(loops: &[Loop]) -> f64 {
    loops
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let on = l.segs.first().map(Seg::start).unwrap_or([0.0; 2]);
            let depth = loops.iter().enumerate().filter(|(j, o)| *j != i && o.contains(on)).count();
            if depth % 2 == 0 { l.area() } else { -l.area() }
        })
        .sum()
}

/// The most an open chain of a section may span and be dropped as a sliver (mm).
const SLIVER: f64 = 0.01;

/// Chain loose segments (as a sketch lists them) into closed loops. `None` when some segment
/// does not close into a loop, unless all it forms is a sliver of at most [`SLIVER`].
pub fn chain(segs: Vec<Seg>, tol: f64) -> Option<Vec<Loop>> {
    chain_bridged(segs, tol, 0.0)
}

/// As [`chain`], with a chain that goes nowhere carried on by a straight line to the nearest
/// other end within `bridge`: SolidCraft's fitted section of the user's 20mm leaves gaps of up
/// to 0.1 mm at small corner rounds, at every height of a slab (decision 157).
pub fn chain_bridged(mut segs: Vec<Seg>, tol: f64, bridge: f64) -> Option<Vec<Loop>> {
    let mut loops = Vec::new();
    segs.retain(|s| {
        if matches!(s, Seg::Circle { .. }) {
            loops.push(Loop { segs: vec![s.clone()] });
            false
        } else {
            true
        }
    });
    'chains: while let Some(first) = segs.pop() {
        let start = first.start();
        let mut lp = vec![first];
        loop {
            let end = lp.last().map(Seg::end)?;
            if dist(end, start) <= tol && lp.len() > 1 {
                break;
            }
            let found = segs.iter().position(|s| dist(s.start(), end) <= tol || dist(s.end(), end) <= tol);
            if found.is_none() && bridge > tol {
                // The nearest end within the bridge: another segment's or this chain's start.
                let near = segs.iter().enumerate().flat_map(|(i, s)| [(dist(s.start(), end), Some(i), false), (dist(s.end(), end), Some(i), true)]);
                let own = (lp.len() > 1).then(|| (dist(start, end), None, false));
                let best = near.chain(own).filter(|(d, _, _)| *d <= bridge).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, which, flip)) = best {
                    // A straight side next to the gap is stretched across it (the joints are
                    // made exact below, so a line after the gap starts where it ends); only two
                    // arcs get a short line between them. The 0.1 mm lines alone left
                    // SolidCraft finding no closed profile in 20mm's base.
                    let ends_line = matches!(lp.last(), Some(Seg::Line { .. }));
                    match which {
                        None => {
                            let first_line = matches!(lp.first(), Some(Seg::Line { .. }));
                            if !first_line {
                                if let Some(Seg::Line { b, .. }) = lp.last_mut() {
                                    *b = start;
                                } else {
                                    lp.push(Seg::Line { a: end, b: start });
                                }
                            }
                            break;
                        }
                        Some(i) => {
                            let s = segs.swap_remove(i);
                            let s = if flip { s.reversed() } else { s };
                            if !matches!(s, Seg::Line { .. }) {
                                if ends_line {
                                    if let Some(Seg::Line { b, .. }) = lp.last_mut() {
                                        *b = s.start();
                                    }
                                } else {
                                    lp.push(Seg::Line { a: end, b: s.start() });
                                }
                            }
                            lp.push(s);
                            continue;
                        }
                    }
                }
            }
            let Some(i) = found else {
                // A chain that goes nowhere: a sliver of the mesh cut edge-on (the user's Dyson
                // mount, 0.002 mm spurs at a corner) is dropped; anything bigger is an open
                // section.
                let pts: Vec<P2> = lp.iter().flat_map(|s| [s.start(), s.end()]).collect();
                let (lo, hi) = pts.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
                if dist(lo, hi) <= SLIVER {
                    continue 'chains;
                }
                return None;
            };
            let s = segs.swap_remove(i);
            let s = if dist(s.start(), end) <= tol { s } else { s.reversed() };
            lp.push(s);
        }
        // Make the joints exact: each segment starts where the one before ends.
        let n = lp.len();
        for i in 0..n {
            let end = lp.get(i).map(Seg::end).unwrap_or([0.0; 2]);
            if let Some(next) = lp.get_mut((i + 1) % n) {
                match next {
                    Seg::Line { a, .. } | Seg::Arc { a, .. } => *a = end,
                    Seg::Circle { .. } => {}
                }
            }
        }
        loops.push(as_circle(Loop { segs: lp }, tol.max(1e-4)));
    }
    Some(loops)
}

/// A loop made only of arcs about one centre with one radius (a circle fitted in pieces) as the
/// circle it is.
pub fn as_circle(lp: Loop, tol: f64) -> Loop {
    let arcs: Vec<(P2, f64)> = lp.segs.iter().filter_map(|s| if let Seg::Arc { c, r, .. } = s { Some((*c, *r)) } else { None }).collect();
    let Some(&(c0, r0)) = arcs.first() else { return lp };
    if arcs.len() < 2 {
        return lp;
    }
    let scale = tol.max(1e-3 * r0);
    let same = arcs.iter().all(|(c, r)| dist(*c, c0) <= 10.0 * scale && (r - r0).abs() <= 10.0 * scale);
    // Lines in it must be short pieces on that circle (where a coarse cut joined two arcs).
    let lines_ok = lp.segs.iter().all(|s| match s {
        Seg::Line { a, b } => dist(*a, *b) <= 0.05 * r0 && (dist(*a, c0) - r0).abs() <= 10.0 * scale && (dist(*b, c0) - r0).abs() <= 10.0 * scale,
        _ => true,
    });
    if same && lines_ok {
        let n = arcs.len() as f64;
        let c = arcs.iter().fold([0.0, 0.0], |a, (c, _)| [a[0] + c[0] / n, a[1] + c[1] / n]);
        let r = arcs.iter().map(|(_, r)| r).sum::<f64>() / n;
        return Loop { segs: vec![Seg::Circle { c, r }] };
    }
    lp
}

/// Arcs on one circle that a section fit split in two, side by side or joined by a short line
/// lying on that circle, as the one arc they are. SolidCraft fits a bar's semicircular end that
/// way (Dyson mount: R14.143, a 0.017 mm line, R14.155), and [`remove_fillets`] would then read
/// two quarter-round fillets that only just fit side by side, which SolidCraft refuses
/// (decision 122). Same circle as [`as_circle`] takes it; the joined arc's centre and radius are
/// the means, its ends the outer ends.
pub fn merge_split_arcs(lp: &Loop, tol: f64) -> Loop {
    let mut segs = lp.segs.clone();
    // Within twice the band each (the user's tolerance), tighter than `as_circle`'s test: a
    // wrong merge moves material.
    let same = |c1: P2, r1: f64, c2: P2, r2: f64| dist(c1, c2) <= 2.0 * tol && (r1 - r2).abs() <= 2.0 * tol;
    let mut i = 0;
    while segs.len() > 2 && i < segs.len() {
        let n = segs.len();
        let (j, k) = ((i + 1) % n, (i + 2) % n);
        let (Some(Seg::Arc { c: c1, r: r1, a, ccw, .. }), Some(next)) = (segs.get(i).cloned(), segs.get(j).cloned()) else {
            i += 1;
            continue;
        };
        // The arc after it, directly or after a short line on the circle.
        let (second, take) = match next {
            Seg::Arc { .. } => (Some(next), 1),
            Seg::Line { a: la, b: lb }
                if dist(la, lb) <= 2.0 * tol && n > 3 =>
            {
                (segs.get(k).cloned(), 2)
            }
            _ => (None, 0),
        };
        match second {
            // Not into a whole turn (a circle fitted in pieces is `as_circle`'s).
            // And running on smoothly: the first's end tangent along the second's start tangent.
            Some(second @ Seg::Arc { c: c2, r: r2, b, ccw: ccw2, .. })
                if ccw2 == ccw
                    && same(c1, r1, c2, r2)
                    && dist(a, b) > 0.05 * r1
                    && segs.len() > take + 1
                    && segs.get(i).is_some_and(|first| {
                        let (_, t1) = first.tangents();
                        let (t0, _) = second.tangents();
                        t1[0] * t0[0] + t1[1] * t0[1] >= 0.9986
                    }) =>
            {
                let c = [(c1[0] + c2[0]) / 2.0, (c1[1] + c2[1]) / 2.0];
                let r = (r1 + r2) / 2.0;
                let merged = Seg::Arc { c, r, a, b, ccw };
                // Remove the pieces after `i` (wrapping), then put the merged arc in `i`'s place.
                let mut drop: Vec<usize> = (1..=take).map(|d| (i + d) % n).collect();
                drop.sort_unstable_by(|x, y| y.cmp(x));
                for d in &drop {
                    segs.remove(*d);
                }
                let shift = drop.iter().filter(|d| **d < i).count();
                if let Some(slot) = segs.get_mut(i - shift) {
                    *slot = merged;
                }
                i = i.saturating_sub(shift);
            }
            _ => i += 1,
        }
    }
    Loop { segs }
}

/// The loop with each of its arcs ending on its own circle (decision 556-p13.1). Corners come from the
/// STL's points, which a file with two decimals leaves up to 0.007 mm off: SolidCraft puts an arc's
/// end on its circle, and the next curve no longer touches it. Arcs of one circle in a row are one
/// arc, and where an arc meets a line or an arc of another circle they end where the two cross, or,
/// if they just miss, at the circle's nearest point. A loop whose arcs do end on their circles is
/// left as it is.
pub fn on_circles(lp: Loop) -> Loop {
    const OFF: f64 = 1e-4;
    let off = |s: &Seg, p: P2| if let Seg::Arc { c, r, .. } = s { (dist(*c, p) - r).abs() } else { 0.0 };
    if lp.segs.len() < 3 || lp.segs.iter().all(|s| off(s, s.start()).max(off(s, s.end())) <= OFF) {
        return lp;
    }
    let same = |s: &Seg, t: &Seg| matches!((s, t), (Seg::Arc { c, r, ccw, .. }, Seg::Arc { c: c2, r: r2, ccw: w2, .. }) if ccw == w2 && dist(*c, *c2) <= OFF && (r - r2).abs() <= OFF);
    let mut segs = lp.segs;
    let mut i = 0;
    while segs.len() > 2 && i < segs.len() {
        let j = (i + 1) % segs.len();
        if !same(&segs[i], &segs[j]) {
            i += 1;
            continue;
        }
        let to = segs[j].end();
        set_ends(&mut segs[i], None, Some(to));
        segs.remove(j);
        i = i.min(segs.len() - 1);
    }
    for i in 0..segs.len() {
        let j = (i + 1) % segs.len();
        let p = segs[i].end();
        let miss = off(&segs[i], p).max(off(&segs[j], p));
        if miss <= OFF {
            continue;
        }
        let met = match (&segs[i], &segs[j]) {
            (Seg::Arc { c, r, .. }, Seg::Line { a, b }) | (Seg::Line { a, b }, Seg::Arc { c, r, .. }) => unit(sub(*b, *a)).and_then(|d| {
                let f = foot(*a, d, *c);
                let h = dist(f, *c);
                if h < *r {
                    let along = mul(d, (r * r - h * h).sqrt());
                    let (q, s) = (add(f, along), sub(f, along));
                    Some(if dist(q, p) <= dist(s, p) { q } else { s })
                } else {
                    Some(add(*c, mul(unit(sub(f, *c))?, *r)))
                }
            }),
            (Seg::Arc { c, r, .. }, Seg::Arc { c: c2, r: r2, .. }) => circles_cross(*c, *r, *c2, *r2, p),
            _ => None,
        };
        // A curve that runs along the circle meets it some way off; no further than that.
        let round = [&segs[i], &segs[j]].into_iter().filter_map(|s| if let Seg::Arc { r, .. } = s { Some(*r) } else { None }).fold(0.0, f64::max);
        if let Some(q) = met.filter(|q| dist(*q, p) <= 2.0 * miss + 2.0 * (2.0 * round * miss).sqrt()) {
            set_ends(&mut segs[i], None, Some(q));
            set_ends(&mut segs[j], Some(q), None);
        }
    }
    Loop { segs }
}

/// Moves a line's or an arc's start and end.
fn set_ends(s: &mut Seg, from: Option<P2>, to: Option<P2>) {
    if let Seg::Line { a, b } | Seg::Arc { a, b, .. } = s {
        *a = from.unwrap_or(*a);
        *b = to.unwrap_or(*b);
    }
}

/// A rounded corner taken out of a loop: the sharp corner it rounds and its radius.
#[derive(Debug, Clone, PartialEq)]
pub struct Fillet {
    pub corner: P2,
    pub r: f64,
}

/// Directions within this angle (radians) count as tangent: about 1°.
const TANGENT: f64 = 0.0175;

fn tangent(a: P2, b: P2) -> bool {
    dot(a, b) > 0.0 && cross(a, b).abs() < TANGENT
}

fn line_intersection(p: P2, d: P2, q: P2, e: P2) -> Option<P2> {
    let den = cross(d, e);
    if den.abs() < 1e-12 {
        return None;
    }
    let t = cross(sub(q, p), e) / den;
    Some(add(p, mul(d, t)))
}

/// Replace each arc that rounds a corner between two lines (tangent to both, the lines not
/// parallel) by the sharp corner, and list the fillets taken out.
pub fn remove_fillets(lp: &Loop) -> (Loop, Vec<Fillet>) {
    remove_fillets_keeping(lp, &[])
}

/// How near a corner must be to one in `keep` to stay an arc (mm). The sharp corner is where the
/// two lines meet, so one corner read with different radii in two slabs (18 DP: R1 in one, R11
/// in the next) is the same point.
pub const KEEP_WITHIN: f64 = 0.5;

/// As [`remove_fillets`], leaving as arcs those whose sharp corner is within [`KEEP_WITHIN`] of
/// a point in `keep` (corners SolidCraft refused as Fillet features; decisions 121, 126).
pub fn remove_fillets_keeping(lp: &Loop, keep: &[P2]) -> (Loop, Vec<Fillet>) {
    let mut segs = lp.segs.clone();
    let mut fillets = Vec::new();
    let mut i = 0;
    while i < segs.len() && segs.len() >= 4 {
        let n = segs.len();
        let (prev, next) = ((i + n - 1) % n, (i + 1) % n);
        let (Some(Seg::Line { a: pa, b: pb }), Some(arc @ Seg::Arc { r, .. }), Some(Seg::Line { a: na, b: nb })) =
            (segs.get(prev).cloned(), segs.get(i).cloned(), segs.get(next).cloned())
        else {
            i += 1;
            continue;
        };
        let (Some(dp), Some(dn)) = (unit(sub(pb, pa)), unit(sub(nb, na))) else {
            i += 1;
            continue;
        };
        let (t0, t1) = arc.tangents();
        let corner = line_intersection(pa, dp, nb, dn);
        let sweep = arc.sweep().abs();
        match corner {
            // A quarter turn or less of turning in a corner: an arc of 180° between parallel
            // lines is a slot's end, not a fillet.
            // The lines must turn by 10 degrees or more: a nearly straight run is no corner, and a
            // fillet sent to an edge whose faces meet tangentially fails the whole run.
            Some(corner) if !keep.iter().any(|k| len(sub(*k, corner)) < KEEP_WITHIN) && tangent(dp, t0) && tangent(t1, dn) && sweep < std::f64::consts::PI - 0.01 && cross(dp, dn).abs() > 0.17 => {
                // The corner must lie ahead of both lines' kept parts.
                if dot(sub(corner, pa), dp) <= 0.0 || dot(sub(nb, corner), dn) <= 0.0 {
                    i += 1;
                    continue;
                }
                if let Some(Seg::Line { b, .. }) = segs.get_mut(prev) {
                    *b = corner;
                }
                if let Some(Seg::Line { a, .. }) = segs.get_mut(next) {
                    *a = corner;
                }
                segs.remove(i);
                fillets.push(Fillet { corner, r });
            }
            _ => i += 1,
        }
    }
    (Loop { segs }, fillets)
}

/// An equal-leg chamfer taken out of a corner: the sharp corner and the leg along each line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Chamfer {
    pub corner: P2,
    pub d: f64,
}

/// Replace each short line cutting a convex square corner of a turned profile by the sharp
/// corner, and list the chamfers taken out (WP3.4). In the profile's frame (x across the axis, y
/// along it) the lines on either side must run one along the axis and one square to it, both
/// legs must be equal (within `same`), and each line must keep some length of its own. Corners
/// within [`KEEP_WITHIN`] of a point in `keep` stay as drawn (SolidCraft refused them).
pub fn remove_chamfers_keeping(lp: &Loop, keep: &[P2], same: f64) -> (Loop, Vec<Chamfer>) {
    let mut segs = lp.segs.clone();
    let mut chamfers = Vec::new();
    let axial = |d: P2| d[0].abs() < 1e-6 || d[1].abs() < 1e-6;
    let mut i = 0;
    while i < segs.len() && segs.len() >= 4 {
        let n = segs.len();
        let (prev, next) = ((i + n - 1) % n, (i + 1) % n);
        let (Some(Seg::Line { a: pa, b: pb }), Some(Seg::Line { a: ca, b: cb }), Some(Seg::Line { a: na, b: nb })) = (segs.get(prev).cloned(), segs.get(i).cloned(), segs.get(next).cloned()) else {
            i += 1;
            continue;
        };
        let (Some(dp), Some(dc), Some(dn)) = (unit(sub(pb, pa)), unit(sub(cb, ca)), unit(sub(nb, na))) else {
            i += 1;
            continue;
        };
        // Neighbours square to each other and to the axis; the cut itself neither.
        let square = axial(dp) && axial(dn) && dot(dp, dn).abs() < 1e-6 && !axial(dc);
        let corner = if square { line_intersection(pa, dp, nb, dn) } else { None };
        let Some(corner) = corner else {
            i += 1;
            continue;
        };
        let (l1, l2) = (len(sub(corner, pb)), len(sub(na, corner)));
        // Convex: the corner lies ahead of the previous line's end and behind the next line's
        // start, and turning there keeps the loop's sense (material on the same side).
        let ahead = dot(sub(corner, pb), dp) > 0.0 && dot(sub(na, corner), dn) > 0.0;
        let convex = cross(dp, dn) * lp.signed_area() > 0.0;
        let kept_len = dot(sub(pb, pa), dp) > l1 && dot(sub(nb, na), dn) > l2;
        let kept = keep.iter().any(|k| len(sub(*k, corner)) < KEEP_WITHIN);
        if !(ahead && convex && kept_len && !kept && (l1 - l2).abs() <= same && corner[0] > same) {
            i += 1;
            continue;
        }
        if let Some(Seg::Line { b, .. }) = segs.get_mut(prev) {
            *b = corner;
        }
        if let Some(Seg::Line { a, .. }) = segs.get_mut(next) {
            *a = corner;
        }
        segs.remove(i);
        chamfers.push(Chamfer { corner, d: 0.5 * (l1 + l2) });
    }
    (Loop { segs }, chamfers)
}

/// The step sizes values are snapped to, coarsest first.
const STEPS: [f64; 11] = [10.0, 5.0, 1.0, 0.5, 0.25, 0.1, 0.05, 0.01, 0.005, 0.001, 0.0005];

/// `v` rounded to the coarsest step that moves it no more than `tol`, and no more than a fifth
/// of the step: a value halfway between two steps (3.175 between 3.17 and 3.18) belongs to a
/// finer one.
pub fn snap(v: f64, tol: f64) -> f64 {
    snap_steps(v, tol, &STEPS)
}

/// [`snap`] over other step sizes (degrees for angles).
pub fn snap_steps(v: f64, tol: f64, steps: &[f64]) -> f64 {
    for &step in steps {
        let s = (v / step).round() * step;
        if (s - v).abs() <= tol.min(0.2 * step) {
            // Round off float noise from the division, and turn -0 into 0.
            return (s * 1e9).round() / 1e9 + 0.0;
        }
    }
    v
}

/// The finest step a person types for a length in a sketch, in mm.
pub const TYPED: f64 = 0.01;

/// A length in mm as a person types it in a sketch: [`snap`]ped, and to two decimal places at
/// most. A tolerance too fine for that (the move is up to half of 0.01 mm) keeps the snapped
/// value. The STL's noise comes off first, so readings either side of a half step (3.1749999 and
/// 3.1750001) round the same way; no more than that, or 17.0345 would go to 17.04 by way of 17.035.
pub fn typed(v: f64, tol: f64) -> f64 {
    if tol < 0.5 * TYPED {
        return snap(v, tol);
    }
    let s = snap(v, 1e-4);
    let steps = (s.abs() / TYPED + 1e-6).round();
    // Divided, not multiplied: 1235 / 100 is 12.35 exactly as typed.
    (steps / (1.0 / TYPED).round()).copysign(s) + 0.0
}

/// The loop with the values a person types for it rounded ([`typed`]): where its lines along the
/// axes lie, its arcs' centres and radii, a circle's centre and diameter. Corners between slanted
/// lines stay as they are, as rounding them would turn a hexagon into six unequal sides; tangent
/// points and corners on arcs follow. Where the rounded places contradict each other, places are
/// rounded from one side instead (decision 9-p23.2). The loop unchanged when rounding would move a joint more
/// than `move_tol`, slant a line that runs along an axis, or undo what a slanted line has with
/// another line: parallel, square to it, or equally long.
pub fn typed_loop(lp: &Loop, tol: f64, move_tol: f64) -> Loop {
    let clean = through_origin(&without_noise(&squared(whole_lines(lp), 0.5 * tol), tol));
    let lp = &clean;
    if let Some((c, r)) = lp.circle() {
        return Loop { segs: vec![Seg::Circle { c: c.map(|v| typed(v, tol)), r: 0.5 * typed(2.0 * r, tol) }] };
    }
    let round = |place: &dyn Fn(usize, f64) -> f64| -> Option<Loop> {
        // Each value to round, with what it becomes: a line's two ends go to one number.
        let mut to: Vec<(f64, f64)> = Vec::new();
        for s in &lp.segs {
            match s {
                Seg::Line { a, b } => {
                    if let Some((axis, k)) = axis_line(*a, *b) {
                        let k2 = place(axis, k);
                        to.extend([(a[axis], k2), (b[axis], k2), (k, k2)]);
                    }
                }
                Seg::Arc { c, r, .. } => to.extend([(c[0], place(0, c[0])), (c[1], place(1, c[1])), (*r, typed(*r, tol))]),
                Seg::Circle { .. } => {}
            }
        }
        let value = |v: f64| to.iter().find(|(from, _)| (from - v).abs() <= 1e-9).map_or(v, |(_, t)| *t);
        snap_loop_with(lp, &value, move_tol, true).filter(|out| keeps_relations(lp, out))
    };
    let each = round(&|_, v| typed(v, tol));
    if each.is_some() || tol < 0.5 * TYPED {
        return each.unwrap_or_else(|| lp.clone());
    }
    // Round sizes at a place that isn't round contradict each other once each place is rounded by
    // itself: a side at 78.5248 goes to 78.52, and the centre of its R4 corner, at 74.5252, to
    // 74.53. Then one side's place is rounded, and the others by their distance from it.
    let mut from = [f64::INFINITY; 2];
    for s in &lp.segs {
        if let Seg::Line { a, b } = s
            && let Some((axis, k)) = axis_line(*a, *b)
        {
            from[axis] = from[axis].min(k);
        }
    }
    round(&|axis, v| if from[axis].is_finite() { typed(typed(from[axis], tol) + typed(v - from[axis], tol), tol) } else { typed(v, tol) }).unwrap_or_else(|| lp.clone())
}

/// A rectangle along the sketch's axes in place of four lines that miss one by no more than `off`
/// from end to end (decision 391-p1.1). One line so far off its axis may be a slanted wall; four at
/// once are a pocket read from walls the mesh tilts.
fn squared(lp: Loop, off: f64) -> Loop {
    let corners: Vec<P2> = lp.segs.iter().filter_map(|s| if let Seg::Line { a, .. } = s { Some(*a) } else { None }).collect();
    let (4, Ok(q)) = (lp.segs.len(), <[P2; 4]>::try_from(corners)) else { return lp };
    // Which coordinate each side keeps, and where.
    let side = |i: usize| {
        let (a, b) = (q[i], q[(i + 1) % 4]);
        let k = usize::from((a[0] - b[0]).abs() > (a[1] - b[1]).abs());
        (k, 0.5 * (a[k] + b[k]), (a[k] - b[k]).abs(), (a[1 - k] - b[1 - k]).abs())
    };
    let sides = [side(0), side(1), side(2), side(3)];
    // No thin sliver, whose tilt would be a share of its width.
    if (0..4).any(|i| sides[i].0 == sides[(i + 1) % 4].0 || sides[i].2 > off || sides[i].3 < 100.0 * off) || sides.iter().all(|s| s.2 <= 1e-9) {
        return lp;
    }
    let corner = |i: usize| {
        let (before, after) = (sides[(i + 3) % 4], sides[i]);
        let mut p = [0.0; 2];
        p[before.0] = before.1;
        p[after.0] = after.1;
        p
    };
    Loop { segs: (0..4).map(|i| Seg::Line { a: corner(i), b: corner((i + 1) % 4) }).collect() }
}

/// The most an STL's 32-bit numbers and the fits on them put a coordinate off a typed number, in mm.
const NOISE: f64 = 1e-5;

/// The loop with every coordinate and radius that only the STL's noise keeps off a typed number put
/// on it, corners between slanted lines too (decision 255-p5.1): 35.900002 is 35.9. The others keep
/// their values. Unchanged where that would undo what its lines have with each other.
fn without_noise(lp: &Loop, tol: f64) -> Loop {
    if tol < 0.5 * TYPED {
        return lp.clone();
    }
    let value = |v: f64| Some(typed(v, tol)).filter(|t| (t - v).abs() <= NOISE).unwrap_or(v);
    snap_loop_with(lp, &value, 2.0 * NOISE, true).filter(|out| keeps_relations(lp, out)).unwrap_or_else(|| lp.clone())
}

/// The loop with every slanted side between two arcs about the origin put on the origin, where only
/// the STL's noise keeps it off (decision 255-p7.1): a short side far from the origin points past it
/// by its ends' noise many times over. Its ends turn along their arcs, so no radius changes.
fn through_origin(lp: &Loop) -> Loop {
    let n = lp.segs.len();
    let about = |s: Option<&Seg>| matches!(s, Some(Seg::Arc { c, .. }) if dist(*c, [0.0, 0.0]) <= 1e-9);
    let mut out = lp.clone();
    for i in 0..n {
        let (before, after) = ((i + n - 1) % n, (i + 1) % n);
        let Some(Seg::Line { a, b }) = lp.segs.get(i).cloned() else { continue };
        if before == after || axis_line(a, b).is_some() || !about(lp.segs.get(before)) || !about(lp.segs.get(after)) {
            continue;
        }
        let Some(u) = unit(sub(b, a)) else { continue };
        let off = (u[0] * a[1] - u[1] * a[0]).abs();
        let reach = dist(a, [0.0, 0.0]).max(dist(b, [0.0, 0.0]));
        // On one side of the origin, and past it by no more than its ends' noise can point it.
        if off <= 1e-9 || dot(u, a) * dot(u, b) <= 0.0 || off > NOISE * (reach / dist(a, b)).max(1.0) || off > 10.0 * NOISE {
            continue;
        }
        let on = |p: P2| {
            let r = dist(p, [0.0, 0.0]).copysign(dot(u, p));
            [r * u[0], r * u[1]]
        };
        let (a, b) = (on(a), on(b));
        if let Some(s) = out.segs.get_mut(i) {
            *s = Seg::Line { a, b };
        }
        if let Some(Seg::Arc { b: end, .. }) = out.segs.get_mut(before) {
            *end = a;
        }
        if let Some(Seg::Arc { a: start, .. }) = out.segs.get_mut(after) {
            *start = b;
        }
    }
    out
}

/// The loop with a straight side drawn as one line where it was read in pieces: a joint within
/// [`NOISE`] of the line past it is no corner. Two parallel lines have no crossing to put such a
/// joint on, so it kept the whole outline from being typed, and it gave each piece a length.
fn whole_lines(lp: &Loop) -> Loop {
    let mut segs = lp.segs.clone();
    let mut i = 0;
    while segs.len() > 3 && i < segs.len() {
        let j = (i + 1) % segs.len();
        let (Some(Seg::Line { a, b }), Some(Seg::Line { b: end, .. })) = (segs.get(i).cloned(), segs.get(j).cloned()) else {
            i += 1;
            continue;
        };
        let along = unit(sub(end, a));
        let straight = along.is_some_and(|u| {
            let v = sub(b, a);
            (u[0] * v[1] - u[1] * v[0]).abs() <= NOISE && dot(u, v) > 0.0 && dot(u, sub(end, b)) > 0.0
        });
        if !straight {
            i += 1;
            continue;
        }
        if let Some(s) = segs.get_mut(i) {
            *s = Seg::Line { a, b: end };
        }
        segs.remove(j);
        if j < i {
            break;
        }
    }
    Loop { segs }
}

/// Whether `new` (the same segments as `old`, moved a little) keeps what a designer sees in the
/// lines of `old`: those along an axis still are, and a slanted one that was parallel, square or
/// equal in length to another line still is.
fn keeps_relations(old: &Loop, new: &Loop) -> bool {
    let line = |s: &Seg| if let Seg::Line { a, b } = s { Some((*a, *b)) } else { None };
    let pairs: Vec<((P2, P2), (P2, P2))> = old.segs.iter().zip(&new.segs).filter_map(|(s, t)| Some((line(s)?, line(t)?))).collect();
    let along = |(a, b): (P2, P2)| (a[0] - b[0]).abs() <= 1e-9 || (a[1] - b[1]).abs() <= 1e-9;
    if pairs.iter().any(|(o, n)| axis_line(o.0, o.1).is_some() && !along(*n)) {
        return false;
    }
    let slanted = |o: (P2, P2)| axis_line(o.0, o.1).is_none();
    // Two lines' cross and dot products of directions, and the difference of their lengths.
    let between = |p: (P2, P2), q: (P2, P2)| -> Option<[f64; 3]> {
        let (u, v) = (unit(sub(p.1, p.0))?, unit(sub(q.1, q.0))?);
        Some([u[0] * v[1] - u[1] * v[0], dot(u, v), dist(p.0, p.1) - dist(q.0, q.1)])
    };
    pairs.iter().enumerate().all(|(i, (o1, n1))| {
        pairs.iter().skip(i + 1).filter(|(o2, _)| slanted(*o1) || slanted(*o2)).all(|(o2, n2)| {
            let (Some(o), Some(n)) = (between(*o1, *o2), between(*n1, *n2)) else { return false };
            o.iter().zip(&n).all(|(x, y)| x.abs() > 1e-5 || y.abs() <= 1e-5)
        })
    })
}

/// How a line's end is held: at a corner point, or tangent to a circle.
#[derive(Clone, Copy)]
enum Anchor {
    Point(P2),
    Tangent(P2, f64),
}

/// The lines through `anchor` and `other` (as found from both); the one nearest `(a, b)`.
fn solve_line(s: Anchor, e: Anchor, a: P2, b: P2) -> Option<(P2, P2)> {
    // A line is a point on it and a unit direction; candidates come from the anchors.
    let mut cands: Vec<(P2, P2)> = Vec::new();
    match (s, e) {
        (Anchor::Point(p), Anchor::Point(q)) => cands.push((p, unit(sub(q, p))?)),
        (Anchor::Point(p), Anchor::Tangent(c, r)) | (Anchor::Tangent(c, r), Anchor::Point(p)) => {
            let v = sub(c, p);
            let dd = len(v);
            if dd <= r {
                return None;
            }
            let half = (r / dd).asin();
            for sgn in [1.0, -1.0] {
                let ang = v[1].atan2(v[0]) + sgn * half;
                cands.push((p, [ang.cos(), ang.sin()]));
            }
        }
        (Anchor::Tangent(c1, r1), Anchor::Tangent(c2, r2)) => {
            // Lines n·x = k with |n·c1 - k| = r1, |n·c2 - k| = r2, signs s1, s2.
            let v = sub(c2, c1);
            let dd = len(v);
            for s1 in [1.0, -1.0] {
                for s2 in [1.0, -1.0] {
                    // n·c1 - k = s1 r1 and n·c2 - k = s2 r2, so n·v = s2 r2 - s1 r1; n unit.
                    // (With the sign the other way round, a line between arcs that turn
                    // opposite ways was tangent to the first circle only, and the loop failed
                    // to snap.)
                    let w = (s2 * r2 - s1 * r1) / dd;
                    if w.abs() > 1.0 {
                        continue;
                    }
                    let base = v[1].atan2(v[0]);
                    for sg in [1.0, -1.0] {
                        let phi = base + sg * w.acos();
                        let n = [phi.cos(), phi.sin()];
                        // The tangent point on circle 1: c1 - s1 r1 n (so n·x = n·c1 - s1 r1).
                        let p = sub(c1, mul(n, s1 * r1));
                        cands.push((p, perp(n)));
                    }
                }
            }
        }
    }
    // The candidate nearest the original line's two ends.
    let off = |p: P2, d: P2, x: P2| cross(d, sub(x, p)).abs();
    let ad = unit(sub(b, a))?;
    cands
        .into_iter()
        .map(|(p, d)| if dot(d, ad) < 0.0 { (p, mul(d, -1.0)) } else { (p, d) })
        .min_by(|x, y| {
            let fx = off(x.0, x.1, a) + off(x.0, x.1, b);
            let fy = off(y.0, y.1, a) + off(y.0, y.1, b);
            fx.total_cmp(&fy)
        })
}

/// Where two circles cross, nearest `near`.
fn circles_cross(c1: P2, r1: f64, c2: P2, r2: f64, near: P2) -> Option<P2> {
    let d = dist(c1, c2);
    if d <= 0.0 || d > r1 + r2 || d < (r1 - r2).abs() {
        return None;
    }
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h = (r1 * r1 - a * a).max(0.0).sqrt();
    let u = mul(sub(c2, c1), 1.0 / d);
    let m = add(c1, mul(u, a));
    let (p, q) = (add(m, mul(perp(u), h)), sub(m, mul(perp(u), h)));
    Some(if dist(p, near) <= dist(q, near) { p } else { q })
}

fn foot(p: P2, d: P2, x: P2) -> P2 {
    add(p, mul(d, dot(sub(x, p), d)))
}

/// The loop with its values snapped: arc centres and radii, corner points, and the lines held
/// by them recomputed so tangencies stay exact. `None` when snapping would move any joint more
/// than `move_tol`; the caller then keeps the loop as fitted.
///
/// `positions`: snap coordinates too. Off when the sketch frame is not the part's own (a part
/// turned to an odd angle), where round coordinates mean nothing; sizes still snap.
pub fn snap_loop(lp: &Loop, tol: f64, move_tol: f64, positions: bool) -> Option<Loop> {
    snap_loop_with(lp, &|v| snap(v, tol), move_tol, positions)
}

/// The loop's values on a fixed grid (centres, radii, corners; tangent points re-derived): two
/// readings of one edge that differ by microns become the same numbers, so faces that should
/// meet do meet exactly (near-coincident faces are what a boolean can't join).
pub fn grid_loop(lp: &Loop, grid: f64, move_tol: f64) -> Option<Loop> {
    snap_loop_with(lp, &|v| (v / grid).round() * grid + 0.0, move_tol, true)
}

/// The loop with each value (coordinate, centre, radius) that lies within `within` of one of
/// `anchors` (sorted) moved onto it, tangent points re-derived: a slab's outline that agrees with
/// the slabs before it to a few µm then shares their numbers exactly. Corners a fraction of a
/// micron apart on touching faces are what SolidCraft's boolean refuses to join.
pub fn anchor_loop(lp: &Loop, anchors: &[f64], within: f64, move_tol: f64) -> Option<Loop> {
    let value = |v: f64| {
        let i = anchors.partition_point(|a| *a < v);
        [i.checked_sub(1), Some(i)]
            .into_iter()
            .flatten()
            .filter_map(|k| anchors.get(k).copied())
            .filter(|a| (a - v).abs() <= within)
            .min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()))
            .unwrap_or(v)
    };
    snap_loop_with(lp, &value, move_tol, true)
}

/// Every value [`anchor_loop`] can snap to: the loop's coordinates, centres and radii.
pub fn loop_values(lp: &Loop) -> Vec<f64> {
    let mut out = Vec::new();
    for s in &lp.segs {
        match s {
            Seg::Line { a, b } => out.extend([a[0], a[1], b[0], b[1]]),
            Seg::Arc { c, r, a, b, .. } => out.extend([c[0], c[1], *r, a[0], a[1], b[0], b[1]]),
            Seg::Circle { c, r } => out.extend([c[0], c[1], *r]),
        }
    }
    out
}

/// A line that runs along an axis: `(0, x)` for a vertical line at `x`, `(1, y)` for a
/// horizontal one at `y`. Within 1e-5 of its length, as fitted lines are, or within 1e-4 of it
/// where that is no more than 2 µm: a mesh places a wall no better (decision 9-p19.9).
fn axis_line(a: P2, b: P2) -> Option<(usize, f64)> {
    let len = dist(a, b);
    if len < 1e-9 {
        return None;
    }
    let off = (1e-5 * len).max((1e-4 * len).min(2e-3));
    if (a[0] - b[0]).abs() <= off {
        Some((0, 0.5 * (a[0] + b[0])))
    } else if (a[1] - b[1]).abs() <= off {
        Some((1, 0.5 * (a[1] + b[1])))
    } else {
        None
    }
}

/// Where the line `coordinate[axis] = k` crosses the circle, the crossing nearest `near`.
fn line_circle_nearest(axis: usize, k: f64, c: P2, r: f64, near: P2) -> Option<P2> {
    let other = 1 - axis;
    let d = k - c[axis];
    let h2 = r * r - d * d;
    if h2 < 0.0 {
        return None;
    }
    let h = h2.sqrt();
    let point = |t: f64| {
        let mut p = [0.0; 2];
        p[axis] = k;
        p[other] = c[other] + t;
        p
    };
    let (p, q) = (point(h), point(-h));
    Some(if dist(p, near) <= dist(q, near) { p } else { q })
}

fn snap_loop_with(lp: &Loop, value: &dyn Fn(f64) -> f64, move_tol: f64, positions: bool) -> Option<Loop> {
    let snap = |v: f64, _tol: f64| value(v);
    let snap2 = |p: P2, _tol: f64| if positions { [value(p[0]), value(p[1])] } else { p };
    let tol = 0.0;
    if let Some((c, r)) = lp.circle() {
        return Some(Loop { segs: vec![Seg::Circle { c: snap2(c, tol), r: snap(r, tol) }] });
    }
    let n = lp.segs.len();
    // Snapped circles of the arcs.
    let circles: Vec<Option<(P2, f64)>> = lp
        .segs
        .iter()
        .map(|s| match s {
            Seg::Arc { c, r, .. } => Some((snap2(*c, tol), snap(*r, tol))),
            _ => None,
        })
        .collect();
    // Joint i is between segment i and segment i + 1: tangent or a corner.
    let tangent_at: Vec<bool> = (0..n)
        .map(|i| {
            let (Some(s), Some(t)) = (lp.segs.get(i), lp.segs.get((i + 1) % n)) else { return false };
            tangent(s.tangents().1, t.tangents().0)
        })
        .collect();
    let joint = |i: usize| lp.segs.get(i).map(Seg::end).unwrap_or([0.0; 2]);
    let mut points: Vec<P2> = (0..n).map(|i| snap2(joint(i), tol)).collect();
    // A corner where a curve meets at an angle lies on that curve's (snapped) circle: on the
    // circle along its radius, or where two circles cross.
    for (j, point) in points.iter_mut().enumerate() {
        if tangent_at.get(j).copied().unwrap_or(false) {
            continue;
        }
        let (cs, ct) = (circles.get(j).copied().flatten(), circles.get((j + 1) % n).copied().flatten());
        *point = match (cs, ct) {
            (Some((c1, r1)), Some((c2, r2))) => circles_cross(c1, r1, c2, r2, *point).unwrap_or(*point),
            (Some((c, r)), None) | (None, Some((c, r))) => {
                // The other side is a line: an axis-aligned one keeps its snapped coordinate, and
                // the corner is where it crosses the circle (golden cable-clip: the tab's top at
                // y = 2 meets the ring). Pushed along the radius instead, the corner left the line
                // slanted by a fraction of a micron, and the loop was refused and kept unsnapped.
                let other = if cs.is_some() { lp.segs.get((j + 1) % n) } else { lp.segs.get(j) };
                let on_axis = match other {
                    Some(Seg::Line { a, b }) => axis_line(*a, *b).map(|(axis, k)| (axis, snap2(if axis == 0 { [k, 0.0] } else { [0.0, k] }, tol)[axis])),
                    _ => None,
                };
                match on_axis.and_then(|(axis, k)| line_circle_nearest(axis, k, c, r, *point)) {
                    Some(q) => q,
                    None => match unit(sub(*point, c)) {
                        Some(u) => add(c, mul(u, r)),
                        None => *point,
                    },
                }
            }
            (None, None) => *point,
        };
    }
    // Lines: each held at its two joints.
    let mut lines: Vec<Option<(P2, P2)>> = vec![None; n];
    for i in 0..n {
        let Some(Seg::Line { a, b }) = lp.segs.get(i) else { continue };
        let anchor = |j: usize, other: usize| -> Anchor {
            match (tangent_at.get(j).copied().unwrap_or(false), circles.get(other).copied().flatten()) {
                (true, Some((c, r))) => Anchor::Tangent(c, r),
                _ => Anchor::Point(points.get(j).copied().unwrap_or([0.0; 2])),
            }
        };
        let start = anchor((i + n - 1) % n, (i + n - 1) % n);
        let end = anchor(i, (i + 1) % n);
        if let Some(slot) = lines.get_mut(i) {
            *slot = Some(solve_line(start, end, *a, *b)?);
        }
    }
    // Joints: where the two segments meet, from their snapped geometry.
    for j in 0..n {
        let (s, t) = (j, (j + 1) % n);
        let orig = joint(j);
        let p = match (lines.get(s).copied().flatten(), lines.get(t).copied().flatten(), circles.get(s).copied().flatten(), circles.get(t).copied().flatten()) {
            (Some((p, d)), Some((q, e)), _, _) => line_intersection(p, d, q, e).unwrap_or(orig),
            (Some((p, d)), None, _, Some((c, _))) | (None, Some((p, d)), Some((c, _)), _) if tangent_at.get(j).copied().unwrap_or(false) => foot(p, d, c),
            (None, None, Some((c1, r1)), Some((c2, _))) if tangent_at.get(j).copied().unwrap_or(false) => {
                let u = unit(sub(c2, c1))?;
                let a = add(c1, mul(u, r1));
                let b = sub(c1, mul(u, r1));
                if dist(a, orig) < dist(b, orig) { a } else { b }
            }
            // A corner where an arc meets a line or arc at an angle: the snapped point, which
            // must then lie on the snapped circles (checked below).
            _ => points.get(j).copied().unwrap_or(orig),
        };
        if dist(p, orig) > move_tol {
            return None;
        }
        if let Some(slot) = points.get_mut(j) {
            *slot = p;
        }
    }
    // A joint next to one arc goes exactly onto that arc's circle (solving can leave it a few
    // microns off, and an arc end off its circle would leave a gap where the sketch joins).
    for (j, point) in points.iter_mut().enumerate() {
        let (cs, ct) = (circles.get(j).copied().flatten(), circles.get((j + 1) % n).copied().flatten());
        if let (Some((c, r)), None) | (None, Some((c, r))) = (cs, ct)
            && let Some(u) = unit(sub(*point, c))
        {
            *point = add(c, mul(u, r));
        }
    }
    let mut segs = Vec::with_capacity(n);
    for i in 0..n {
        let a = points.get((i + n - 1) % n).copied()?;
        let b = points.get(i).copied()?;
        match lp.segs.get(i)? {
            Seg::Line { .. } => {
                if dist(a, b) < 1e-9 {
                    return None;
                }
                segs.push(Seg::Line { a, b });
            }
            Seg::Arc { ccw, .. } => {
                let (c, r) = circles.get(i).copied().flatten()?;
                if (dist(a, c) - r).abs() > 1e-6 || (dist(b, c) - r).abs() > 1e-6 {
                    return None;
                }
                segs.push(Seg::Arc { c, r, a, b, ccw: *ccw });
            }
            Seg::Circle { .. } => return None,
        }
    }
    Some(Loop { segs })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polyline(pts: &[P2]) -> Loop {
        Loop { segs: (0..pts.len()).map(|i| Seg::Line { a: pts[i], b: pts[(i + 1) % pts.len()] }).collect() }
    }

    #[test]
    fn a_polygon_in_runs_answers_as_all_its_sides() {
        // A plate with a round end and a notch: arcs of many sides beside long lines.
        let arc = Seg::Arc { c: [30.0, 5.0], r: 5.0, a: [30.0, 0.0], b: [30.0, 10.0], ccw: true };
        let line = |a: P2, b: P2| Seg::Line { a, b };
        let l = Loop { segs: vec![line([0.0, 0.0], [30.0, 0.0]), arc, line([30.0, 10.0], [12.0, 10.0]), line([12.0, 10.0], [10.0, 4.0]), line([10.0, 4.0], [8.0, 10.0]), line([8.0, 10.0], [0.0, 10.0]), line([0.0, 10.0], [0.0, 0.0])] };
        let outline = l.outline();
        for i in 0..90 {
            for j in 0..40 {
                let p = [-4.0 + 0.5 * f64::from(i), -4.0 + 0.5 * f64::from(j) + 1e-3 * f64::from(i)];
                assert_eq!(outline.contains(p), l.contains(p), "{p:?}");
                let d = l.boundary_distance(p);
                assert_eq!(outline.boundary_distance(p, f64::INFINITY).to_bits(), d.to_bits(), "{p:?}");
                let near = outline.boundary_distance(p, 0.7);
                assert!(if d <= 0.7 { near.to_bits() == d.to_bits() } else { near > 0.7 }, "{p:?}: {near}, {d}");
            }
        }
    }

    #[test]
    fn a_region_point_is_inside_the_region() {
        // An L whose centroid lies in its missing corner.
        let l = polyline(&[[0.0, 0.0], [10.0, 0.0], [10.0, 1.0], [1.0, 1.0], [1.0, 10.0], [0.0, 10.0]]);
        let p = l.region_point(&[]).expect("a point");
        assert!(l.contains(p));
        // A ring: not in the hole, and clear of both edges.
        let ring = Loop { segs: vec![Seg::Circle { c: [0.0, 0.0], r: 10.0 }] };
        let hole = Loop { segs: vec![Seg::Circle { c: [0.0, 0.0], r: 6.0 }] };
        let q = ring.region_point(std::slice::from_ref(&hole)).expect("a point");
        let r = len(q);
        assert!(r > 6.5 && r < 9.5, "{q:?}");
    }

    #[test]
    fn a_turned_end_chamfer_is_taken_out() {
        // Half profile of a shaft r 10, length 50, its bottom end chamfered 1 × 45°.
        let lp = polyline(&[[0.0, 0.0], [9.0, 0.0], [10.0, 1.0], [10.0, 50.0], [0.0, 50.0]]);
        let (sharp, found) = remove_chamfers_keeping(&lp, &[], 1e-6);
        assert_eq!(found.len(), 1);
        assert!(len(sub(found[0].corner, [10.0, 0.0])) < 1e-9 && (found[0].d - 1.0).abs() < 1e-9);
        assert_eq!(sharp.segs.len(), 4);
        // Kept as drawn when SolidCraft refused it.
        assert!(remove_chamfers_keeping(&lp, &[[10.0, 0.0]], 1e-6).1.is_empty());
    }

    #[test]
    fn unequal_legs_and_concave_cuts_stay() {
        let unequal = polyline(&[[0.0, 0.0], [9.0, 0.0], [10.0, 2.0], [10.0, 50.0], [0.0, 50.0]]);
        assert!(remove_chamfers_keeping(&unequal, &[], 1e-6).1.is_empty());
        // A shoulder: r 10 up to y 20, then r 6; the inside corner at (6, 20) cut 1 × 45° is concave.
        let shoulder = polyline(&[[0.0, 0.0], [10.0, 0.0], [10.0, 20.0], [7.0, 20.0], [6.0, 21.0], [6.0, 50.0], [0.0, 50.0]]);
        assert!(remove_chamfers_keeping(&shoulder, &[], 1e-6).1.is_empty());
    }

    #[test]
    fn a_line_between_arcs_that_turn_opposite_ways_snaps() {
        // An S-bend: the line from (0, 0) to (10, 0) leaves a ccw arc whose centre is above it
        // and enters a cw arc whose centre is below it (a cross tangent of the two circles).
        let lp = Loop {
            segs: vec![
                Seg::Arc { c: [0.0, 5.0], r: 5.0, a: [-5.0, 5.0], b: [0.0, 0.0], ccw: true },
                Seg::Line { a: [0.0, 0.0], b: [10.0, 0.0] },
                Seg::Arc { c: [10.0, -5.0], r: 5.0, a: [10.0, 0.0], b: [15.0, -5.0], ccw: false },
                Seg::Line { a: [15.0, -5.0], b: [15.0, -20.0] },
                Seg::Line { a: [15.0, -20.0], b: [-5.0, -20.0] },
                Seg::Line { a: [-5.0, -20.0], b: [-5.0, 5.0] },
            ],
        };
        let snapped = snap_loop(&lp, 0.005, 0.025, true).expect("the S-bend loop snaps");
        let Seg::Line { a, b } = snapped.segs[1] else { panic!("segment 1 is the line") };
        assert!(dist(a, [0.0, 0.0]) < 1e-9 && dist(b, [10.0, 0.0]) < 1e-9, "{a:?} {b:?}");
    }

    /// An 80 × 50 rectangle with R6 corners, as a section fit lists it (noisy values).
    #[test]
    fn a_semicircle_split_in_two_is_one_arc() {
        // A 28.3 mm wide bar's round end, fitted as two arcs joined by a 0.017 mm line.
        let (r, w) = (14.15, 28.3);
        let c = [100.0, w / 2.0];
        let lp = Loop {
            segs: vec![
                Seg::Line { a: [0.0, 0.0], b: [100.0, 0.0] },
                Seg::Arc { c: [100.0, 14.142], r: 14.142, a: [100.0, 0.0], b: [114.15, 14.141], ccw: true },
                Seg::Line { a: [114.15, 14.141], b: [114.15, 14.158] },
                Seg::Arc { c: [100.0, 14.158], r: 14.155, a: [114.15, 14.158], b: [100.0, w], ccw: true },
                Seg::Line { a: [100.0, w], b: [0.0, w] },
                Seg::Line { a: [0.0, w], b: [0.0, 0.0] },
            ],
        };
        let m = merge_split_arcs(&lp, 0.01);
        assert_eq!(m.segs.len(), 4, "{m:?}");
        let Some(Seg::Arc { c: mc, r: mr, a, b, .. }) = m.segs.get(1) else { panic!("{m:?}") };
        assert!(dist(*mc, c) < 0.01 && (mr - r).abs() < 0.01);
        assert_eq!((*a, *b), ([100.0, 0.0], [100.0, w]));
        // No fillets are read from it now: a half turn between parallel lines is a slot's end.
        assert!(remove_fillets(&m).1.is_empty());
        // Two arcs of different circles stay apart; a rounded rectangle is unchanged.
        assert_eq!(merge_split_arcs(&rounded_rect(0.0), 0.01), rounded_rect(0.0));
        // A circle fitted as two half arcs stays two arcs here (as_circle makes it a circle).
        let halves = Loop {
            segs: vec![
                Seg::Arc { c: [0.0, 0.0], r: 3.0, a: [3.0, 0.0], b: [-3.0, 0.0], ccw: true },
                Seg::Arc { c: [0.0, 0.0], r: 3.0, a: [-3.0, 0.0], b: [3.0, 0.0], ccw: true },
            ],
        };
        assert_eq!(merge_split_arcs(&halves, 0.01), halves);
        let thirds = Loop {
            segs: vec![
                Seg::Arc { c: [0.0, 0.0], r: 3.0, a: [3.0, 0.0], b: [-1.5, 2.598], ccw: true },
                Seg::Arc { c: [0.0, 0.0], r: 3.0, a: [-1.5, 2.598], b: [-1.5, -2.598], ccw: true },
                Seg::Arc { c: [0.0, 0.0], r: 3.0, a: [-1.5, -2.598], b: [3.0, 0.0], ccw: true },
            ],
        };
        let m = merge_split_arcs(&thirds, 0.01);
        assert!(m.segs.iter().all(|s| !matches!(s, Seg::Arc { a, b, .. } if dist(*a, *b) < 0.1)), "{m:?}");
    }

    #[test]
    fn arcs_from_rounded_points_end_on_their_circle() {
        // A bottle cap's edge round as an STL with two decimals has it: one circle in three arcs, and
        // their corners 0.012 off it. The line above starts before the round does.
        let arc = |a: P2, b: P2| Seg::Arc { c: [15.5, -16.5], r: 1.5, a, b, ccw: false };
        let (p, q, s) = ([17.0, -16.58], [15.776, -17.974389], [15.692, -18.0]);
        let corner = [0.0, -18.0];
        let segs = vec![Seg::Line { a: corner, b: [0.0, 0.0] }, Seg::Line { a: [0.0, 0.0], b: [17.0, 0.0] }, Seg::Line { a: [17.0, 0.0], b: p }, arc(p, q), arc(q, s), arc(s, [15.49, -18.0]), Seg::Line { a: [15.49, -18.0], b: corner }];
        let lp = on_circles(Loop { segs });
        let [_, _, wall, Seg::Arc { a, b, .. }, floor] = lp.segs.as_slice() else { panic!("{lp:?}") };
        assert!(dist(*a, [17.0, -16.5]) < 1e-6 && (dist(*b, [15.5, -16.5]) - 1.5).abs() < 1e-4, "{lp:?}");
        assert!(wall.end() == *a && floor.start() == *b && floor.end() == corner, "{lp:?}");
        // Exact ones stay as they are.
        assert_eq!(on_circles(rounded_rect(0.0)), rounded_rect(0.0));
    }

    pub fn rounded_rect(noise: f64) -> Loop {
        let (w, h, r) = (80.0, 50.0, 6.0);
        let e = noise;
        let segs = vec![
            Seg::Line { a: [r + e, 0.0], b: [w - r, e] },
            Seg::Arc { c: [w - r, r - e], r: r + e, a: [w - r, e], b: [w, r], ccw: true },
            Seg::Line { a: [w, r], b: [w - e, h - r] },
            Seg::Arc { c: [w - r, h - r], r, a: [w - e, h - r], b: [w - r, h], ccw: true },
            Seg::Line { a: [w - r, h], b: [r, h + e] },
            Seg::Arc { c: [r, h - r], r: r - e, a: [r, h + e], b: [0.0, h - r], ccw: true },
            Seg::Line { a: [0.0, h - r], b: [e, r] },
            Seg::Arc { c: [r, r], r, a: [e, r], b: [r + e, 0.0], ccw: true },
        ];
        Loop { segs }
    }

    #[test]
    fn a_ring_cut_by_axis_lines_snaps_exactly() {
        // Golden cable-clip's section as fitted: a split ring standing on a tab. The corners where
        // the tab's top and the gap's sides meet the ring must stay on those lines.
        let c = [0.0, -8.000079];
        let (ro, ri) = (6.999977, 4.999822);
        let segs = vec![
            Seg::Line { a: [-15.0, 0.0], b: [-15.0, -1.999869] },
            Seg::Line { a: [-15.0, -1.999869], b: [-3.605157, -1.999869] },
            Seg::Arc { c, r: ro, a: [-3.605157, -1.999869], b: [-1.999765, -14.708329], ccw: true },
            Seg::Line { a: [-1.999765, -14.708329], b: [-1.999765, -12.582563] },
            Seg::Arc { c, r: ri, a: [-1.999765, -12.582563], b: [1.999765, -12.582563], ccw: false },
            Seg::Line { a: [1.999765, -12.582563], b: [1.999765, -14.708329] },
            Seg::Arc { c, r: ro, a: [1.999765, -14.708329], b: [3.605157, -1.999869], ccw: true },
            Seg::Line { a: [3.605157, -1.999869], b: [15.0, -1.999869] },
            Seg::Line { a: [15.0, -1.999869], b: [15.0, 0.0] },
            Seg::Line { a: [15.0, 0.0], b: [-15.0, 0.0] },
        ];
        let s = snap_loop(&Loop { segs }, 0.005, 0.025, true).expect("the ring snaps");
        let Seg::Line { a, b } = s.segs[1] else { panic!("segment 1 is the tab's top") };
        assert!((a[1] + 2.0).abs() < 1e-9 && (b[1] + 2.0).abs() < 1e-9, "tab top at y = -2: {a:?} {b:?}");
        let Seg::Line { a, b } = s.segs[3] else { panic!("segment 3 is a side of the gap") };
        assert!((a[0] + 2.0).abs() < 1e-9 && (b[0] + 2.0).abs() < 1e-9, "gap side at x = -2: {a:?} {b:?}");
        let Seg::Arc { c, r, .. } = s.segs[2] else { panic!("segment 2 is the ring") };
        assert!((r - 7.0).abs() < 1e-12 && (c[1] + 8.0).abs() < 1e-12);
    }

    #[test]
    fn snapping() {
        assert_eq!(snap(5.99993, 0.005), 6.0);
        assert_eq!(snap(3.1749, 0.001), 3.175);
        assert_eq!(snap(-0.00001, 0.005), 0.0);
        assert_eq!(snap(12.3456789, 1e-6), 12.3456789);
        assert_eq!(snap(25.4002, 0.001), 25.4);
        assert_eq!(snap(3.175, 0.005), 3.175);
        assert_eq!(snap(3.17499999, 0.005), 3.175);
    }

    #[test]
    fn typed_values_have_two_places() {
        assert_eq!(typed(12.3479, 0.005), 12.35);
        assert_eq!(typed(12.347912, 0.01), 12.35);
        assert_eq!(typed(-28.9452890653, 0.005), -28.95);
        assert_eq!(typed(5.99993, 0.005), 6.0);
        assert!(typed(-0.00001, 0.005).is_sign_positive());
        // Readings either side of a half step become one number, the same size either side of 0.
        for v in [3.1749999, 3.175, 3.1750001] {
            assert_eq!((typed(v, 0.005), typed(-v, 0.005)), (3.18, -3.18));
        }
        // A tolerance finer than the rounding keeps the value.
        assert_eq!(typed(12.3479, 0.001), snap(12.3479, 0.001));
    }

    fn polygon(pts: &[P2]) -> Loop {
        Loop { segs: (0..pts.len()).map(|k| Seg::Line { a: pts[k], b: pts[(k + 1) % pts.len()] }).collect() }
    }

    #[test]
    fn a_typed_loop_rounds_sides_centres_and_diameters() {
        let lp = typed_loop(&polygon(&[[0.0, 0.0], [39.99674, 0.0], [39.99671, 17.0345], [0.0, 17.0345]]), 0.01, 0.025);
        assert!(lp.same(&polygon(&[[0.0, 0.0], [40.0, 0.0], [40.0, 17.03], [0.0, 17.03]]), 1e-12), "{lp:?}");
        // A circle's diameter is typed, not its radius: 6.35 stays 6.35.
        let c = typed_loop(&Loop { segs: vec![Seg::Circle { c: [12.3479, -4.0], r: 3.175 }] }, 0.01, 0.025);
        assert_eq!(c.circle(), Some(([12.35, -4.0], 3.175)));
    }

    #[test]
    fn a_typed_loop_keeps_tangency() {
        // A slot 5.9349 wide: round ends tangent to both sides.
        let r = 2.96745;
        let slot = Loop {
            segs: vec![
                Seg::Line { a: [0.0, -r], b: [17.0345, -r] },
                Seg::Arc { c: [17.0345, 0.0], r, a: [17.0345, -r], b: [17.0345, r], ccw: true },
                Seg::Line { a: [17.0345, r], b: [0.0, r] },
                Seg::Arc { c: [0.0, 0.0], r, a: [0.0, r], b: [0.0, -r], ccw: true },
            ],
        };
        let out = typed_loop(&slot, 0.01, 0.025);
        let Seg::Arc { c, r, a, b, .. } = out.segs[1] else { panic!("an arc") };
        assert!((r - 2.97).abs() < 1e-12 && (c[0] - 17.03).abs() < 1e-12, "{out:?}");
        assert!(dist(a, [17.03, -2.97]) < 1e-9 && dist(b, [17.03, 2.97]) < 1e-9, "{out:?}");
    }

    #[test]
    fn round_sizes_at_a_place_that_is_not_round_stay_round() {
        // A plate 13.6 wide, two R4 corners at its foot and a full round (R6.8) at its top, put
        // down anywhere: its left side at 64.92484, its foot at 54.34638.
        let (x, y, n) = (64.92484, 54.34638, 2e-4);
        let at = |a: f64, b: f64| [x + a, y + b];
        let lp = Loop {
            segs: vec![
                Seg::Line { a: at(4.0, 0.0), b: at(9.6, 0.0) },
                Seg::Arc { c: at(9.6 + n, 4.0), r: 4.0 - n, a: at(9.6 + n, n), b: at(13.6, 4.0), ccw: true },
                Seg::Line { a: at(13.6, 4.0), b: at(13.6, 23.2) },
                Seg::Arc { c: at(6.8, 23.2), r: 6.8, a: at(13.6, 23.2), b: at(0.0, 23.2), ccw: true },
                Seg::Line { a: at(0.0, 23.2), b: at(0.0, 4.0) },
                Seg::Arc { c: at(4.0, 4.0), r: 4.0, a: at(0.0, 4.0), b: at(4.0, 0.0), ccw: true },
            ],
        };
        let out = typed_loop(&lp, 0.01, 0.025);
        let arcs: Vec<(P2, f64)> = out.segs.iter().filter_map(|s| if let Seg::Arc { c, r, .. } = s { Some((*c, *r)) } else { None }).collect();
        assert_eq!(arcs, vec![([74.52, 58.35], 4.0), ([71.72, 77.55], 6.8), ([68.92, 58.35], 4.0)]);
        let Seg::Line { a, b } = out.segs[2] else { panic!("a line") };
        assert!(dist(a, [78.52, 58.35]) < 1e-9 && dist(b, [78.52, 77.55]) < 1e-9, "{out:?}");
    }

    #[test]
    fn a_corner_loses_the_stls_noise_though_its_other_place_is_not_round() {
        // A slot 4 wide with a point at each end at 55 degrees, as read from an STL.
        let slot = polygon(&[[5.77e-6, 39.606294], [2.0, 36.750001], [2.0, 26.749999], [5.77e-6, 23.893703], [-2.0, 26.749999], [-2.0, 36.750001]]);
        let ends: Vec<P2> = typed_loop(&slot, 0.01, 0.025).segs.iter().map(Seg::end).collect();
        for want in [[2.0, 36.75], [2.0, 26.75], [0.0, 23.893703], [-2.0, 26.75], [-2.0, 36.75], [0.0, 39.606294]] {
            assert!(ends.iter().any(|p| dist(*p, want) < 1e-9), "{want:?} in {ends:?}");
        }
        // Half a micron from round is a size of its own.
        assert_eq!(without_noise(&polygon(&[[0.0, 0.0], [7.5005, 0.0], [3.0, 4.0]]), 0.01).segs[0].end(), [7.5005, 0.0]);
    }

    #[test]
    fn a_slots_end_at_45_degrees_runs_through_the_axis() {
        // The golden elbow-90-bayonet's slot: its end misses the tube's axis by 0.000015 mm.
        let slot = |off: f64| {
            let end = |r: f64| [r * 0.5f64.sqrt() + off, r * 0.5f64.sqrt() - off];
            let arc = |a: P2, b: P2, r: f64, ccw: bool| Seg::Arc { c: [0.0, 0.0], r, a, b, ccw };
            let line = |a: P2, b: P2| Seg::Line { a, b };
            let foot = [(27.3f64 * 27.3 - 64.0).sqrt(), 8.0];
            Loop { segs: vec![line([25.8, 8.0], foot), arc(foot, end(27.3), 27.3, true), line(end(27.3), end(25.8)), arc(end(25.8), [25.8, 0.0], 25.8, false), line([25.8, 0.0], [25.8, 8.0])] }
        };
        let out = typed_loop(&slot(1.05e-5), 0.01, 0.025);
        let (Seg::Line { a, b }, Seg::Arc { b: before, .. }, Seg::Arc { a: after, .. }) = (&out.segs[2], &out.segs[1], &out.segs[3]) else { panic!("{out:?}") };
        assert!((a[0] - a[1]).abs() < 1e-9 && (b[0] - b[1]).abs() < 1e-9, "{out:?}");
        assert!((dist(*a, [0.0, 0.0]) - 27.3).abs() < 1e-9 && (dist(*b, [0.0, 0.0]) - 25.8).abs() < 1e-9 && a == before && b == after, "{out:?}");
        // A tenth of a hundredth beside the axis is a place of its own.
        let out = typed_loop(&slot(1e-3), 0.01, 0.025);
        assert!(matches!(&out.segs[2], Seg::Line { a, .. } if a[0] - a[1] > 1e-3), "{out:?}");
    }

    #[test]
    fn a_straight_side_read_in_two_pieces_is_one_line() {
        // A step's outline as read from an STL, a joint of no meaning on its long side.
        let x = 35.900001526;
        let step = [[x, -39.0], [40.900001526, -39.0], [40.900001526, -53.0], [x, -58.0], [x, -42.291286469]];
        let want = [[35.9, -39.0], [40.9, -39.0], [40.9, -53.0], [35.9, -58.0]];
        // Wherever the loop starts.
        for k in 0..5 {
            let mut from = step;
            from.rotate_left(k);
            let out = typed_loop(&polygon(&from), 0.01, 0.025);
            assert_eq!(out.segs.len(), 4, "{out:?}");
            assert!(want.iter().all(|w| out.segs.iter().any(|s| dist(s.end(), *w) < 1e-9)), "{out:?}");
        }
        // A corner of a hundredth is one.
        assert_eq!(whole_lines(&polygon(&[[0.0, 0.0], [5.0, 0.01], [10.0, 0.0], [10.0, 8.0], [0.0, 8.0]])).segs.len(), 5);
    }

    #[test]
    fn a_typed_loop_keeps_a_hexagon_regular() {
        let hexagon = |r: f64| polygon(&(0..6).map(|k| (k as f64 * std::f64::consts::PI / 3.0).sin_cos()).map(|(y, x)| [r * x, r * y]).collect::<Vec<_>>());
        // Its flats at y = ±8.6646 would go to 8.66 and leave the slanted sides where they are.
        let lp = hexagon(10.005);
        assert!(typed_loop(&lp, 0.01, 0.025).same(&lp, 1e-12));
    }

    #[test]
    fn a_wall_the_mesh_tilts_by_a_hair_is_typed_square() {
        // The U of a trough: its sides 0.0007 mm off square over 63 mm, its round tangent to them.
        let u = |tilt: f64| {
            let q = [[-3.7624723, 21.783579588], [-3.7624723 + tilt, 84.973162808], [24.563499896, 84.97284629], [24.563499896 - tilt, 21.783263069]];
            let mut segs: Vec<Seg> = (0..3).map(|i| Seg::Line { a: q[i], b: q[i + 1] }).collect();
            segs.push(Seg::Arc { c: [10.400160745, 21.783421329], r: 14.162633, a: q[3], b: q[0], ccw: false });
            Loop { segs }
        };
        let out = typed_loop(&u(0.000706), 0.01, 0.025);
        let across: Vec<f64> = out.segs.iter().take(3).step_by(2).filter_map(|s| if let Seg::Line { a, b } = s { Some([a[0], b[0]]) } else { None }).flatten().collect();
        assert!(across.iter().zip([-3.76, -3.76, 24.56, 24.56]).all(|(x, y)| (x - y).abs() < 1e-6), "{out:?}");
        // One that leans by a tenth of a degree is a slanted wall.
        assert!(axis_line([0.0, 0.0], [0.1, 60.0]).is_none() && axis_line([0.0, 0.0], [0.003, 60.0]).is_none());
    }

    #[test]
    fn four_lines_a_hair_off_a_rectangle_are_one() {
        // The wall mount's pocket, read from its two side walls.
        let q = |tilt: f64| [[-3.7721445, 0.0], [24.5601079, -0.0029656], [24.5635024 + tilt, 32.4234603], [-3.76875, 32.4264263]];
        let lines = |q: [P2; 4]| Loop { segs: (0..4).map(|i| Seg::Line { a: q[i], b: q[(i + 1) % 4] }).collect() };
        let out = typed_loop(&lines(q(0.0)), 0.01, 0.025);
        let want = lines([[-3.77, 0.0], [24.56, 0.0], [24.56, 32.42], [-3.77, 32.42]]);
        assert!(out.same(&want, 0.0101) && out.segs.iter().all(|s| matches!(s, Seg::Line { a, b } if axis_line(*a, *b).is_some())), "{out:?}");
        // A side that leans by a fiftieth of a millimetre is a slanted one.
        let lean = lines(q(0.02));
        assert!(squared(lean.clone(), 0.005).same(&lean, 1e-12));
    }

    #[test]
    fn areas_and_containment() {
        let lp = rounded_rect(0.0);
        let want = 80.0 * 50.0 - (4.0 - std::f64::consts::PI) * 36.0;
        assert!((lp.signed_area() - want).abs() < 1e-9, "{}", lp.signed_area());
        assert!((lp.reversed().signed_area() + want).abs() < 1e-9);
        assert!(lp.contains([40.0, 25.0]) && !lp.contains([0.5, 0.5]) && !lp.contains([90.0, 25.0]));
        let c = Loop { segs: vec![Seg::Circle { c: [1.0, 2.0], r: 3.0 }] };
        assert!((c.area() - std::f64::consts::PI * 9.0).abs() < 1e-12);
        assert!(lp.contains(lp.interior_point()));
    }

    #[test]
    fn a_kept_corner_stays_an_arc_whatever_its_radius() {
        // Decision 126: arcs are kept by their sharp corner, not their radius.
        let (sharp, fillets) = remove_fillets_keeping(&rounded_rect(0.0), &[[80.2, 49.9], [f64::NAN; 2]]);
        assert_eq!(fillets.len(), 3);
        assert_eq!(sharp.segs.len(), 5);
        assert!(fillets.iter().all(|f| len(sub(f.corner, [80.0, 50.0])) > 1.0));
    }

    #[test]
    fn fillets_come_out_as_sharp_corners() {
        let (sharp, fillets) = remove_fillets(&rounded_rect(0.0));
        assert_eq!(sharp.segs.len(), 4);
        assert_eq!(fillets.len(), 4);
        assert!(fillets.iter().all(|f| (f.r - 6.0).abs() < 1e-12));
        assert!((sharp.area() - 4000.0).abs() < 1e-9);
        let mut corners: Vec<P2> = fillets.iter().map(|f| f.corner.map(|v| (v * 1e9).round() / 1e9 + 0.0)).collect();
        corners.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
        assert_eq!(corners, vec![[0.0, 0.0], [0.0, 50.0], [80.0, 0.0], [80.0, 50.0]]);
    }

    #[test]
    fn a_slot_end_is_not_a_fillet() {
        // A 20 × 6 slot: two lines and two half circles.
        let lp = Loop {
            segs: vec![
                Seg::Line { a: [0.0, 0.0], b: [20.0, 0.0] },
                Seg::Arc { c: [20.0, 3.0], r: 3.0, a: [20.0, 0.0], b: [20.0, 6.0], ccw: true },
                Seg::Line { a: [20.0, 6.0], b: [0.0, 6.0] },
                Seg::Arc { c: [0.0, 3.0], r: 3.0, a: [0.0, 6.0], b: [0.0, 0.0], ccw: true },
            ],
        };
        assert!(remove_fillets(&lp).1.is_empty());
    }

    #[test]
    fn snapped_loop_keeps_tangency_exactly() {
        let lp = rounded_rect(3e-5);
        let s = snap_loop(&lp, 0.005, 0.01, true).expect("snaps");
        assert!(s.same(&rounded_rect(0.0), 1e-9), "{s:?}");
        for seg in &s.segs {
            if let Seg::Arc { c, r, a, b, .. } = seg {
                assert!((dist(*a, *c) - r).abs() < 1e-12 && (dist(*b, *c) - r).abs() < 1e-12);
            }
        }
        // With noise beyond the snap tolerance, nothing moves to a round value it can't reach.
        let far = rounded_rect(0.02);
        let s = snap_loop(&far, 0.005, 0.01, true);
        assert!(s.is_none_or(|l| !l.same(&rounded_rect(0.0), 1e-9)));
    }

    #[test]
    fn a_circle_in_two_arcs_is_a_circle() {
        let segs = vec![
            Seg::Arc { c: [5.0, 5.0], r: 2.0, a: [7.0, 5.0], b: [3.0, 5.0], ccw: true },
            Seg::Arc { c: [5.00001, 5.0], r: 2.00001, a: [3.0, 5.0], b: [7.0, 5.0], ccw: true },
        ];
        let loops = chain(segs, 1e-6).unwrap();
        assert_eq!(loops.len(), 1);
        let (c, r) = loops[0].circle().expect("a circle");
        assert!(dist(c, [5.0, 5.0]) < 1e-4 && (r - 2.0).abs() < 1e-4);
    }

    #[test]
    fn chaining_reorders_and_flips() {
        let lp = rounded_rect(0.0);
        let mut segs: Vec<Seg> = lp.segs.clone();
        segs.swap(0, 5);
        segs[2] = segs[2].reversed();
        segs.push(Seg::Circle { c: [10.0, 10.0], r: 3.0 });
        let loops = chain(segs, 1e-6).expect("closed");
        assert_eq!(loops.len(), 2);
        let big = loops.iter().find(|l| l.circle().is_none()).unwrap();
        assert!(big.same(&lp, 1e-9));
        assert!((big.area() - lp.area()).abs() < 1e-9);
        // An open chain is refused.
        let mut open = lp.segs.clone();
        open.pop();
        assert!(chain(open, 1e-6).is_none());
    }

    #[test]
    fn small_gaps_are_bridged() {
        // A 10 x 6 rectangle with a 0.08 mm gap at two corners, one segment reversed.
        let l = |a: P2, b: P2| Seg::Line { a, b };
        let segs = vec![l([0.0, 0.0], [9.95, 0.0]), l([10.0, 0.08], [10.0, 6.0]), l([0.0, 6.0], [10.0, 6.0]), l([0.0, 6.0], [0.0, 0.06])];
        assert!(chain(segs.clone(), 1e-6).is_none());
        let loops = chain_bridged(segs.clone(), 1e-6, 0.1).expect("bridged");
        assert_eq!(loops.len(), 1);
        assert!((loops[0].area().abs() - 60.0).abs() < 0.5);
        // A gap wider than the bridge stays open.
        assert!(chain_bridged(segs, 1e-6, 0.05).is_none());
    }

    #[test]
    fn a_sliver_spur_is_dropped_and_a_real_gap_is_not() {
        let line = |a: P2, b: P2| Seg::Line { a, b };
        let square = vec![line([0.0, 0.0], [10.0, 0.0]), line([10.0, 0.0], [10.0, 10.0]), line([10.0, 10.0], [0.0, 10.0]), line([0.0, 10.0], [0.0, 0.0])];
        let mut with_spur = square.clone();
        with_spur.push(line([10.02, 5.0], [10.02, 5.002]));
        assert_eq!(chain(with_spur, 1e-4).map(|l| l.len()), Some(1));
        let mut open = square;
        open.pop();
        assert!(chain(open, 1e-4).is_none());
    }

    #[test]
    fn a_regular_polygon_has_one_size() {
        let polygon = |n: usize, r: f64, turn: f64| {
            let at = |k: usize| {
                let a = turn + std::f64::consts::TAU * (k % n) as f64 / n as f64;
                [10.0 + r * a.cos(), 5.0 - r * a.sin()]
            };
            Loop { segs: (0..n).map(|k| Seg::Line { a: at(k), b: at(k + 1) }).collect() }
        };
        let near = |lp: &Loop, size: f64| lp.regular().is_some_and(|v| (v - size).abs() < 1e-9);
        let corner = 3.0 / 30_f64.to_radians().cos();
        // Across the flats of a hexagon, however it is turned; a pentagon's side.
        assert!(near(&polygon(6, corner, 0.0), 6.0) && near(&polygon(6, corner, 0.3), 6.0));
        assert!(near(&polygon(5, 10.0, 0.1), 20.0 * 36_f64.to_radians().sin()));
        // A square is a rectangle, and a hexagon with a corner off its place is none.
        let mut bent = polygon(6, corner, 0.0);
        if let Seg::Line { a, .. } = &mut bent.segs[2] {
            a[0] += 0.001;
        }
        assert!(polygon(4, 5.0, 0.0).regular().is_none() && bent.regular().is_none());
    }
}
