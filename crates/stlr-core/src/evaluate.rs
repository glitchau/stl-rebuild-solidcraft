//! The tester (DESIGN.md §4.5, milestone T2): whether a point is inside the solid a Program
//! builds, worked out in the plugin's own geometry, without SolidCraft.
//!
//! Each feature is a solid a point is tested against, and the features combine in order (join,
//! cut, intersect, trim):
//! - an extrude: the point in the sketch's regions and in the extent (a taper widens or narrows
//!   the profile with the height);
//! - a revolve: the point's radius and height in the profile, its angle in the span;
//! - a sweep: the point's place across the path, beside each piece of the path that it lies along,
//!   carried back to the profile at the path's start;
//! - a hole: its bore, counterbore or countersink and drill point, at each start and copy;
//! - a pattern or mirror: the point mapped back through each copy;
//! - a shell: the walls within the thickness of the body's faces, the openings left open;
//! - a loft through parallel sections: ruled walls between paired points of the sections.
//!
//! Where the plugin can't be exact the answer is [`Tri::Unknown`]: round blends (a band round
//! their sharp edges), draft (a wedge round each drafted face), section sketches, and the
//! shell's walls within the band of the thickness, a loft's walls where the tester can't pair its
//! sections as SolidCraft does, and lofts through sections that aren't parallel. SolidCraft verifies those (§4.7).

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use crate::geom::{self, V3};
use crate::profile::{Loop, Seg, P2};
use crate::program::{Axis, Curve, EdgeRef, ExtentDirection, Feature, Op, Operation, Pattern, Plane, Program, Size, Threaded};

/// In, out, or not known here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tri {
    In,
    Out,
    Unknown,
}

impl Tri {
    fn of(b: bool) -> Tri {
        if b { Tri::In } else { Tri::Out }
    }
    fn or(self, o: Tri) -> Tri {
        match (self, o) {
            (Tri::In, _) | (_, Tri::In) => Tri::In,
            (Tri::Out, Tri::Out) => Tri::Out,
            _ => Tri::Unknown,
        }
    }
    fn and(self, o: Tri) -> Tri {
        match (self, o) {
            (Tri::Out, _) | (_, Tri::Out) => Tri::Out,
            (Tri::In, Tri::In) => Tri::In,
            _ => Tri::Unknown,
        }
    }
    fn not(self) -> Tri {
        match self {
            Tri::In => Tri::Out,
            Tri::Out => Tri::In,
            Tri::Unknown => Tri::Unknown,
        }
    }
}

/// A sketch plane's frame: origin, x, y and normal.
#[derive(Clone, Copy, Debug)]
struct Frame {
    o: V3,
    x: V3,
    y: V3,
    n: V3,
}

impl Frame {
    fn local(&self, p: V3) -> (P2, f64) {
        let v = geom::sub(p, self.o);
        ([geom::dot(v, self.x), geom::dot(v, self.y)], geom::dot(v, self.n))
    }
}

/// A sketch's material: its loops by even-odd, or the regions holding its region points.
#[derive(Clone)]
struct Region {
    drawn: Rc<Drawn>,
    /// Each chosen region by which loops hold it; empty: every region of material.
    picks: Vec<Vec<bool>>,
    /// Loose curves or a section: not known here.
    unknown: bool,
}

/// A sketch's loops, and what is drawn of them once for every tree with that sketch.
struct Drawn {
    loops: Vec<Loop>,
    /// The loops' polygons, drawn once for every point tested (decision 7-p2b.1).
    outlines: Vec<crate::profile::Outline>,
    /// The box round each outline: a point further from it than matters is outside, without going
    /// round the polygons (decision 9-p21.19).
    boxes: Vec<(P2, P2)>,
    /// A point inside the first loop, once asked for.
    inner: OnceCell<Option<P2>>,
}

impl Drawn {
    fn new(loops: Vec<Loop>) -> Drawn {
        let outlines: Vec<_> = loops.iter().map(Loop::outline).collect();
        let boxes = outlines.iter().map(crate::profile::Outline::bounds).collect();
        Drawn { loops, outlines, boxes, inner: OnceCell::new() }
    }
}

/// Without the outlines, which the loops make: a step's printed form keys `Prefixes`.
impl std::fmt::Debug for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Region").field("loops", &self.drawn.loops).field("picks", &self.picks).field("unknown", &self.unknown).finish()
    }
}

impl Region {
    /// Whether the region holds `q`, how far `q` is from its edge (more than `limit` where that is
    /// further than `limit`), and the work it took: the corners gone round, one for an outline too
    /// far off. The work is the count of all corners, also of those a box passes over: the
    /// search's budget is in it, and with another count it would end at other trees.
    fn test(&self, q: P2, limit: f64) -> (bool, f64, u64) {
        let (mut edge, mut work) = (f64::INFINITY, 0);
        let n = self.drawn.outlines.len();
        let (mut few, mut many) = ([false; 32], Vec::new());
        let inside = if n <= few.len() {
            &mut few[..n]
        } else {
            many.resize(n, false);
            &mut many[..]
        };
        for (inside, (l, (lo, hi))) in inside.iter_mut().zip(self.drawn.outlines.iter().zip(&self.drawn.boxes)) {
            let off = |k: usize| (lo[k] - q[k]).max(q[k] - hi[k]).max(0.0);
            if off(0).hypot(off(1)) > limit {
                work += 1;
                continue;
            }
            work += l.corners() as u64;
            edge = edge.min(l.boundary_distance(q, limit));
            *inside = l.contains(q);
        }
        let holds = if self.picks.is_empty() { inside.iter().filter(|b| **b).count() % 2 == 1 } else { self.picks.iter().any(|p| p == inside) };
        (holds, edge, work)
    }
}

#[derive(Clone, Debug)]
enum Tool {
    Extrude { frame: Frame, region: Region, lo: f64, hi: f64, taper: f64 },
    /// An outline that turns `per` radians each mm up its frame's normal, about a point of it.
    Twisted { frame: Frame, region: Region, lo: f64, hi: f64, about: P2, per: f64 },
    Revolve { region: Region, axis: Axis, a0: P2, ad: P2, pd: P2, e0: V3, span: Option<(f64, f64)> },
    Holes { starts: Vec<(V3, V3)>, r: f64, depth: Option<f64>, tip: Option<f64>, bore: Option<(f64, f64)>, sink: Option<(f64, f64)> },
    /// Copies of earlier features, each by its transform (the point mapped back into the seed's
    /// place).
    Copies { seeds: Vec<usize>, maps: Vec<Map> },
    Shell { thickness: f64, open: Vec<(V3, V3)> },
    /// Not known within these zones; elsewhere the body is as before.
    Bands { edges: Vec<Vec<V3>>, reaches: Vec<f64>, balls: Vec<V3>, reach: f64 },
    Draft { faces: Vec<(V3, V3)>, origin: V3, pull: V3, tan: f64 },
    /// Not known within a thread's band, whose teeth start where SolidCraft starts them.
    Thread(crate::thread::Thread),
    /// A section wound round its frame's y axis from where it is drawn, `pitch` up each turn.
    Coil { frame: Frame, region: Region, pitch: f64, turns: f64, left: bool },
    Loft(Lofted),
    /// Not known inside the box, out of the body outside it.
    Hull { lo: V3, hi: V3 },
    /// The profile's plane, the path's pieces, where the path starts, and whether it ends there too.
    Sweep { frame: Frame, region: Region, pieces: Vec<Across>, p0: V3, closed: bool },
}

/// A loft through parallel sections, in the first section's frame (decision 9-p7a.1).
#[derive(Clone, Debug)]
struct Lofted {
    frame: Frame,
    /// Each section's height along the frame's normal, rising or falling in order.
    heights: Vec<f64>,
    /// Between each section and the next: the loops of both as points paired one to one.
    spans: Vec<Span>,
}

#[derive(Clone, Debug)]
struct Span {
    from: Vec<Vec<P2>>,
    to: Vec<Vec<P2>>,
    /// How far SolidCraft's walls may stand from the ruled walls drawn here, halfway along: 0 where
    /// the pairing is SolidCraft's (as many segments in each loop, corner to corner).
    slack: f64,
}

/// A piece of a sweep's path with its plane's normal `b`, and what lies along `b` and along `b` × the
/// path's direction carried back to the path's start (`up`, `side`).
#[derive(Clone, Copy, Debug)]
struct Across {
    piece: Piece,
    b: V3,
    up: V3,
    side: V3,
}

/// A piece of a sweep's path, in the world.
#[derive(Clone, Copy, Debug)]
enum Piece {
    /// From `a`, `len` along unit `t`.
    Line { a: V3, t: V3, len: f64 },
    /// Round `c` at radius `r`, from unit `u0` (centre to start), turning `phi` radians about the
    /// path plane's normal (negative: the other way).
    Arc { c: V3, r: f64, u0: V3, phi: f64 },
}

impl Piece {
    /// Where `p` lies along the piece (from its start, in mm along the path at `p`'s distance) and
    /// its length so measured, the path's point beside `p` and the path's direction there.
    fn beside(&self, p: V3, b: V3) -> (f64, f64, V3, V3) {
        match *self {
            Piece::Line { a, t, len } => {
                let s = geom::dot(geom::sub(p, a), t);
                (s, len, geom::add(a, geom::scale(t, s)), t)
            }
            Piece::Arc { c, r, u0, phi } => {
                let v = geom::sub(p, c);
                let radial = geom::sub(v, geom::scale(b, geom::dot(v, b)));
                let rho = geom::norm(radial);
                // On the arc's axis every point of the arc is as far: any will do.
                let u = geom::unit(radial).unwrap_or(u0);
                let turn = phi.signum();
                // The angle from the start, the arc's way round, measured from the middle of the gap
                // the arc leaves.
                let mut theta = turn * geom::dot(geom::cross(u0, u), b).atan2(geom::dot(u0, u));
                let gap = std::f64::consts::TAU - phi.abs();
                if theta < -0.5 * gap {
                    theta += std::f64::consts::TAU;
                }
                (theta * rho, phi.abs() * rho, geom::add(c, geom::scale(u, r)), geom::scale(geom::cross(b, u), turn))
            }
        }
    }
}

/// A copy's transform, applied to a point to find where it came from.
#[derive(Clone, Copy, Debug)]
enum Map {
    Shift(V3),
    Turn { o: V3, d: V3, angle: f64 },
    Reflect { o: V3, n: V3 },
}

impl Map {
    fn back(&self, p: V3) -> V3 {
        match *self {
            Map::Shift(s) => geom::sub(p, s),
            Map::Turn { o, d, angle } => rotate(p, o, d, -angle),
            Map::Reflect { o, n } => geom::sub(p, geom::scale(n, 2.0 * geom::dot(geom::sub(p, o), n))),
        }
    }
}

/// `p` turned by `angle` (radians) about the line through `o` along unit `d`.
pub(crate) fn rotate(p: V3, o: V3, d: V3, angle: f64) -> V3 {
    let v = geom::sub(p, o);
    let (c, s) = (angle.cos(), angle.sin());
    let along = geom::scale(d, geom::dot(v, d));
    let perp = geom::sub(v, along);
    geom::add(o, geom::add(along, geom::add(geom::scale(perp, c), geom::scale(geom::cross(d, perp), s))))
}

#[derive(Clone, Debug)]
struct Step {
    tool: Tool,
    op: Operation,
}

/// An extrusion's place ([`Tester::prism`]).
pub(crate) struct Prism {
    pub o: V3,
    pub x: V3,
    pub y: V3,
    pub n: V3,
    pub lo: f64,
    pub hi: f64,
}

/// A Program made ready to test points against.
pub struct Tester {
    steps: Vec<Step>,
    /// The tolerance band: points this near a boundary the tester can't place exactly are Unknown.
    band: f64,
    /// The work done so far: for each step applied at a point, one, and one more for each corner of
    /// a sketch's polygons, each hole and each point of a band's edges it tests there (each copy's
    /// too). What the state before the step or a box settles counts as one. A caller's budget,
    /// since the plugin has no clock (decisions 7-p2b.1, 9-p21.19).
    work: Cell<u64>,
    /// Whether a shell's thicker wall at an inner corner is looked for ([`Tester::with_corners`]).
    corners: bool,
    /// Each step's number in `met`.
    ids: Vec<u32>,
    met: Rc<RefCell<Met>>,
}

/// The steps that matter in a small ball ([`Tester::near`]), after the state `from`: each a
/// feature's own solid, the step it is applied at and, for a copy, its transform.
struct Near {
    from: Tri,
    steps: Vec<(usize, usize, Option<Map>)>,
}

/// What testers have worked out before, for the next one with the same features in the same place
/// (decision 315-p3.1). An answer kept is the answer that would be worked out again, and its work
/// counts again, so a budget ends a search at the same tree as without it.
#[derive(Default)]
struct Met {
    /// Each step met, by its printed form, numbered.
    steps: HashMap<String, u32>,
    drawn: HashMap<Key, Rc<Drawn>>,
    /// What was read round an edge ([`Tester::read_once`]), and the work it took.
    read: HashMap<Key, (u64, u64)>,
}

/// The most sketches and readings [`Met`] keeps: about 10 MB of each. Past it, no new one is kept.
const DRAWN_KEPT: usize = 300;
const READ_KEPT: usize = 200_000;

impl Met {
    fn number(&mut self, step: &Step) -> u32 {
        let next = self.steps.len() as u32;
        *self.steps.entry(format!("{step:?}")).or_insert(next)
    }

    fn drawn(&mut self, curves: &[Vec<Curve>]) -> Rc<Drawn> {
        let loops: Vec<Loop> = curves.iter().map(|c| to_loop(c)).collect();
        let mut key = Key::default();
        for l in &loops {
            key.add(l.segs.len() as u64);
            for s in &l.segs {
                match s {
                    Seg::Line { a, b } => key.add(0).floats(a).floats(b),
                    Seg::Arc { c, r, a, b, ccw } => key.add(1 + u64::from(*ccw)).floats(c).floats(&[*r]).floats(a).floats(b),
                    Seg::Circle { c, r } => key.add(3).floats(c).floats(&[*r]),
                };
            }
        }
        if let Some(d) = self.drawn.get(&key) {
            return d.clone();
        }
        let d = Rc::new(Drawn::new(loops));
        if self.drawn.len() < DRAWN_KEPT {
            self.drawn.insert(key, d.clone());
        }
        d
    }
}

/// Numbers in order as one of 128 bits: two lists that differ have the same one by a chance of
/// about 1 in 10^38.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Key(u128);

impl Key {
    fn add(&mut self, n: u64) -> &mut Key {
        let k = (self.0 ^ u128::from(n) ^ 0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c834).wrapping_mul(0xda94_2042_e4dd_58b5_2545_f491_4f6c_dd1d);
        self.0 = k ^ (k >> 61);
        self
    }

    fn floats(&mut self, v: &[f64]) -> &mut Key {
        for x in v {
            self.add(x.to_bits());
        }
        self
    }
}

/// The directions from a cube's centre to the points of a grid on its surface, `n` steps from the
/// centre to a side, each of unit length: 26 with 1 (the cube's neighbours), 98 with 2.
fn directions(n: i32) -> Vec<V3> {
    let mut out = Vec::new();
    for i in -n..=n {
        for j in -n..=n {
            for k in -n..=n {
                if i.abs().max(j.abs()).max(k.abs()) == n {
                    out.extend(geom::unit([f64::from(i), f64::from(j), f64::from(k)]));
                }
            }
        }
    }
    out
}

impl Tester {
    /// Ready to test `program`'s solid, with `band` (mm) round what it can't place exactly.
    pub fn new(program: &Program, band: f64) -> Result<Tester, String> {
        Tester::with(program, band, Rc::default())
    }

    /// [`Tester::new`], with what others of the same `band` have `met`.
    fn with(program: &Program, band: f64, met: Rc<RefCell<Met>>) -> Result<Tester, String> {
        let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
        let size = |s: &Size| -> Result<f64, String> {
            match s {
                Size::Number(v) => Ok(*v),
                Size::Expr(e) => expression(e, &values),
            }
        };
        let mut t = Tester { steps: Vec::new(), band, work: Cell::new(0), corners: false, ids: Vec::new(), met };
        let mut index: HashMap<&str, usize> = HashMap::new();
        for f in &program.features {
            let step = t.step(f, &size, &index)?;
            index.insert(f.id.as_str(), t.steps.len());
            t.ids.push(t.met.borrow_mut().number(&step));
            t.steps.push(step);
        }
        Ok(t)
    }

    /// Leaves unknown the thicker wall a shell has where two faces meet in an inner corner, to
    /// compare with the body SolidCraft built. It nearly doubles a shell's cost, so the search,
    /// which compares trees with each other, goes without (decision 7-p3d.1).
    pub fn with_corners(mut self) -> Tester {
        self.corners = true;
        self
    }

    fn frame(plane: &Plane, size: &dyn Fn(&Size) -> Result<f64, String>) -> Result<Frame, String> {
        Ok(match plane {
            Plane::World { world, offset } => {
                let (n, x, y) = world.axes();
                Frame { o: geom::scale(n, size(offset)?), x, y, n }
            }
            Plane::Frame { origin, x_dir, y_dir } => {
                let x = geom::unit(*x_dir).ok_or("a sketch's x direction is zero")?;
                let y = geom::unit(*y_dir).ok_or("a sketch's y direction is zero")?;
                Frame { o: *origin, x, y, n: geom::cross(x, y) }
            }
            Plane::Moved { origin, x_dir, y_dir, offset } => {
                let f = Self::frame(&Plane::Frame { origin: *origin, x_dir: *x_dir, y_dir: *y_dir }, size)?;
                Frame { o: geom::add(f.o, geom::scale(f.n, size(offset)?)), ..f }
            }
        })
    }

    fn region(&self, sk: &crate::program::Sketch) -> Region {
        let drawn = self.met.borrow_mut().drawn(&sk.loops);
        let unknown = sk.section || !sk.curves.is_empty();
        let picks = sk.regions.iter().map(|q| drawn.outlines.iter().map(|l| l.contains(*q)).collect()).collect();
        Region { drawn, picks, unknown }
    }

    fn step(&self, f: &Feature, size: &dyn Fn(&Size) -> Result<f64, String>, index: &HashMap<&str, usize>) -> Result<Step, String> {
        let at = |id: &str| index.get(id).copied().ok_or_else(|| format!("{}: {id:?} is not an earlier feature", f.id));
        Ok(match &f.op {
            Op::Extrude { sketch, extent, operation } => {
                let frame = Self::frame(&sketch.plane, size)?;
                let d = match (&extent.distance, extent.to) {
                    (Some(d), _) => size(d)?,
                    (None, Some(to)) => geom::dot(geom::sub(to, frame.o), frame.n).abs(),
                    (None, None) => f64::INFINITY,
                };
                let (mut lo, mut hi) = match extent.direction {
                    ExtentDirection::Positive => (0.0, d),
                    ExtentDirection::Negative => (-d, 0.0),
                    ExtentDirection::Symmetric => (-0.5 * d, 0.5 * d),
                };
                if extent.through_all2 {
                    if extent.direction == ExtentDirection::Negative { hi = f64::INFINITY } else { lo = f64::NEG_INFINITY }
                } else if let Some(d2) = &extent.distance2 {
                    let d2 = size(d2)?;
                    if extent.direction == ExtentDirection::Negative { hi = d2 } else { lo = -d2 }
                }
                if let Some(t) = &extent.twist {
                    let per = size(&t.angle)?.to_radians() / d;
                    return Ok(Step { tool: Tool::Twisted { frame, region: self.region(sketch), lo, hi, about: t.about, per }, op: *operation });
                }
                let taper = extent.taper.as_ref().map(size).transpose()?.unwrap_or(0.0).to_radians().tan();
                Step { tool: Tool::Extrude { frame, region: self.region(sketch), lo, hi, taper }, op: *operation }
            }
            Op::Revolve { sketch, axis, angle, symmetric, operation } => {
                let frame = Self::frame(&sketch.plane, size)?;
                let region = self.region(sketch);
                let d = geom::unit(axis.dir).ok_or("a revolve's axis is zero")?;
                let (a0, _) = frame.local(axis.origin);
                let ad = [geom::dot(d, frame.x), geom::dot(d, frame.y)];
                let mut pd = [-ad[1], ad[0]];
                // The profile's side of the axis.
                if let Some(q) = *region.drawn.inner.get_or_init(|| region.drawn.loops.first().map(Loop::interior_point)) {
                    let side = (q[0] - a0[0]) * pd[0] + (q[1] - a0[1]) * pd[1];
                    if side < 0.0 {
                        pd = [-pd[0], -pd[1]];
                    }
                }
                let e0 = geom::add(geom::scale(frame.x, pd[0]), geom::scale(frame.y, pd[1]));
                let span = match angle {
                    None => None,
                    Some(a) => {
                        let a = size(a)?.to_radians();
                        Some(if *symmetric { (-0.5 * a, 0.5 * a) } else { (0.0, a) })
                    }
                };
                Step { tool: Tool::Revolve { region, axis: Axis { origin: axis.origin, dir: d }, a0, ad, pd, e0, span }, op: *operation }
            }
            Op::Sweep(sw) => {
                let frame = Self::frame(&sw.sketch.plane, size)?;
                let mut pieces: Vec<Across> = Vec::new();
                let mut end: Option<(V3, V3)> = None;
                for part in sw.paths() {
                    let pf = Self::frame(&part.plane, size)?;
                    let w = |q: P2| geom::add(pf.o, geom::add(geom::scale(pf.x, q[0]), geom::scale(pf.y, q[1])));
                    for c in &part.curves {
                        let piece = match c {
                            Curve::Line([a, e]) => {
                                let (a, e) = (w(*a), w(*e));
                                Piece::Line { a, t: geom::unit(geom::sub(e, a)).ok_or("a sweep's path has a line of no length")?, len: geom::norm(geom::sub(e, a)) }
                            }
                            Curve::Arc { center, radius, start, end, ccw } => {
                                let angle = |q: &P2| (q[1] - center[1]).atan2(q[0] - center[0]);
                                let sweep = (angle(end) - angle(start)).rem_euclid(std::f64::consts::TAU);
                                let phi = if *ccw { sweep } else { sweep - std::f64::consts::TAU };
                                let c = w(*center);
                                Piece::Arc { c, r: *radius, u0: geom::unit(geom::sub(w(*start), c)).ok_or("a sweep's arc starts at its centre")?, phi }
                            }
                            Curve::Circle { .. } => return Err(format!("{}: a sweep's path has a circle", f.id)),
                        };
                        let from = w(c.start());
                        let t = piece.beside(from, pf.n).3;
                        // Between two planes the path's own direction stays, and what is across it turns.
                        let (up, side) = match (pieces.last(), end) {
                            (Some(before), Some((at, along))) => {
                                if geom::norm(geom::sub(from, at)) > 1e-4 || geom::dot(along, t) < 1.0 - 1e-6 {
                                    return Err(format!("{}: a sweep's path is broken or turns a corner", f.id));
                                }
                                let (c, s) = (geom::dot(pf.n, before.b), geom::dot(pf.n, geom::cross(before.b, along)));
                                let mix = |c: f64, s: f64| geom::add(geom::scale(before.up, c), geom::scale(before.side, s));
                                (mix(c, s), mix(-s, c))
                            }
                            _ => (pf.n, geom::cross(pf.n, t)),
                        };
                        let to = w(c.end());
                        end = Some((to, piece.beside(to, pf.n).3));
                        pieces.push(Across { piece, b: pf.n, up, side });
                    }
                }
                let (Some(first), Some((to, _))) = (pieces.first(), end) else { return Err(format!("{}: a sweep with no path", f.id)) };
                let p0 = match first.piece {
                    Piece::Line { a, .. } => a,
                    Piece::Arc { c, r, u0, .. } => geom::add(c, geom::scale(u0, r)),
                };
                let t0 = first.piece.beside(p0, first.b).3;
                if geom::dot(t0, frame.n).abs() < 1.0 - 1e-6 || frame.local(p0).1.abs() > 1e-4 {
                    return Err(format!("{}: a sweep's profile is not square to its path at the path's start", f.id));
                }
                let closed = geom::norm(geom::sub(to, p0)) <= 1e-4;
                Step { tool: Tool::Sweep { frame, region: self.region(&sw.sketch), pieces, p0, closed }, op: sw.operation }
            }
            Op::Hole(h) => {
                let d = h.direction.and_then(geom::unit).ok_or_else(|| format!("{}: a hole without a direction", f.id))?;
                let on = |p: V3| h.placed(p).map_or(Ok(p), |(s, middle, out)| Ok::<_, String>(geom::add(middle, geom::scale(out, 0.5 * size(s)?))));
                let mut starts: Vec<(V3, V3)> = h.at.iter().map(|p| Ok((on(*p)?, d))).collect::<Result<_, String>>()?;
                if let Some(p) = &h.pattern {
                    let maps = pattern_maps(p, size)?;
                    let seeds = starts.clone();
                    for m in maps {
                        // Forward: the copy of each start (a back-map's inverse).
                        starts.extend(seeds.iter().map(|(s, d)| forward(&m, *s, *d)));
                    }
                }
                let bore = h.counterbore.as_ref().map(|c| Ok::<_, String>((0.5 * size(&c.diameter)?, size(&c.depth)?))).transpose()?;
                let sink = h.countersink.as_ref().map(|c| Ok::<_, String>((0.5 * size(&c.diameter)?, (0.5 * size(&c.angle)?).to_radians()))).transpose()?;
                let tip = h.tip_angle.as_ref().map(|a| size(a).map(|a| (0.5 * a).to_radians())).transpose()?;
                Step { tool: Tool::Holes { starts, r: 0.5 * size(&h.diameter)?, depth: h.depth.as_ref().map(size).transpose()?, tip, bore, sink }, op: Operation::Cut }
            }
            Op::Pattern(c) => {
                let seeds = c.features.iter().map(|id| at(id)).collect::<Result<Vec<_>, _>>()?;
                Step { tool: Tool::Copies { seeds, maps: pattern_maps(&c.pattern, size)? }, op: Operation::Join }
            }
            Op::Mirror(m) => {
                let seeds = m.features.iter().map(|id| at(id)).collect::<Result<Vec<_>, _>>()?;
                let fr = Self::frame(&m.plane, size)?;
                Step { tool: Tool::Copies { seeds, maps: vec![Map::Reflect { o: fr.o, n: fr.n }] }, op: Operation::Join }
            }
            Op::Shell(s) => {
                let thickness = size(&s.thickness)?;
                let open = s.faces.iter().map(|q| (*q, self.plane_normal_at(*q))).collect();
                Step { tool: Tool::Shell { thickness, open }, op: Operation::Intersect }
            }
            Op::Fillet(fl) => {
                let r = size(&fl.radius)?.max(fl.radius2.as_ref().map(size).transpose()?.unwrap_or(0.0));
                // A round meets its faces r / tan(half the corner's angle) from the sharp edge (a
                // star's 36-degree points: 3.1r); each edge's angle is read from the body so far.
                let mut step = blend_step(f, &fl.edges, r, self.band);
                self.drop_edges_not_there(&mut step, r, &fl.hollow);
                if let Tool::Bands { edges, reaches, .. } = &mut step.tool {
                    *reaches = edges.iter().map(|e| self.round_reach(e, r) + self.band).collect();
                    // A setback corner's patch reaches further into the faces than the rounds do.
                    for s in &fl.setbacks {
                        edges.push(vec![s.vertex]);
                        reaches.push(crate::assemble::setback::reach(size(&s.distance)?, r) + self.band);
                    }
                }
                step
            }
            Op::Chamfer(ch) => {
                let mut r = size(&ch.distance)?;
                if let Some(d2) = &ch.distance2 {
                    r = r.max(size(d2)?);
                }
                if let Some(a) = &ch.angle {
                    r = r.max(r * size(a)?.to_radians().tan().abs());
                }
                // A chamfer is set by its distances along the faces.
                let mut step = blend_step(f, &ch.edges, 1.5 * r, self.band);
                self.drop_edges_not_there(&mut step, r, &[]);
                step
            }
            Op::Loft(l) => {
                let frames = l.sections.iter().map(|sk| Self::frame(&sk.plane, size)).collect::<Result<Vec<_>, _>>()?;
                let loops: Vec<Vec<Loop>> = l.sections.iter().map(|sk| sk.loops.iter().map(|c| to_loop(c)).collect()).collect();
                Step { tool: loft_tool(&frames, &loops).ok_or_else(|| format!("{}: a loft needs two sections or more, with as many loops in each", f.id))?, op: l.operation }
            }
            Op::Draft(dr) => {
                let faces = dr.faces.iter().map(|q| (*q, self.plane_normal_at(*q))).collect();
                let pull = geom::unit(dr.normal).ok_or("a draft's pull direction is zero")?;
                Step { tool: Tool::Draft { faces, origin: dr.origin, pull, tan: size(&dr.angle)?.to_radians().tan().abs() }, op: Operation::Intersect }
            }
            // The tree is read and tested on the plain round outside a knurl is cut into.
            Op::Knurl(_) => Step { tool: Tool::Bands { edges: Vec::new(), reaches: Vec::new(), balls: Vec::new(), reach: 0.0 }, op: Operation::Intersect },
            Op::Coil(c) => {
                let (pitch, height) = (size(&c.pitch)?, size(&c.height)?);
                if !(pitch > 0.0 && height > 0.0) {
                    return Err(format!("{}: a coil goes up its axis", f.id));
                }
                let tool = Tool::Coil { frame: Self::frame(&c.sketch.plane, size)?, region: self.region(&c.sketch), pitch, turns: height / pitch, left: c.left };
                Step { tool, op: c.operation }
            }
            Op::Thread(Threaded { groove: Some(g), pitch, left, .. }) => {
                let tool = Tool::Coil { frame: Self::frame(&g.sketch.plane, size)?, region: self.region(&g.sketch), pitch: *pitch, turns: g.turns, left: *left };
                Step { tool, op: Operation::Cut }
            }
            Op::Thread(t) => {
                let dir = geom::unit(t.dir).ok_or("a thread's direction is zero")?;
                let trapezoidal = t.size.contains("Tr");
                let loose = t.clearance.as_ref().map_or(Ok(0.0), size)?;
                // Across: a trapezoid's half pitch and its clearance on either side, half a mm at most;
                // a nut's groove goes that much past its size.
                let depth = if trapezoidal { t.pitch + 1.0 } else { 0.625 * 0.866_025_403_784_438_6 * t.pitch * 2.0 };
                let (minor, major) = crate::thread::tapered::reach(&t.size, t.diameter, t.pitch, t.length)
                    .unwrap_or((t.diameter - depth - 2.0 * loose, t.diameter + if trapezoidal { 1.0 } else { 0.0 } + 2.0 * loose));
                let band = crate::thread::Thread {
                    origin: t.from,
                    dir,
                    pitch: t.pitch,
                    starts: 1,
                    trapezoidal,
                    right_hand: !t.left,
                    internal: false,
                    major,
                    minor,
                    start: 0.0,
                    end: t.length,
                    cut: [0.0, t.length],
                    designation: None,
                    clearance: 0.0,
                    taper: None,
                    diameter: t.diameter,
                    residual: 0.0,
                    triangles: Vec::new(),
                    groove: None,
                    out: None,
                    clear: [0.0; 2],
                };
                Step { tool: Tool::Thread(band), op: Operation::Intersect }
            }
        })
    }

    /// How far from `edge` (a sharp edge of the body so far) a round of radius `r` reaches: its
    /// faces meet the round r / tan(a / 2) from the edge, where a is the corner's angle, in the
    /// material or out of it, read on a small circle round the edge's middle, small enough that one
    /// half its size reads the same angle: a wide circle runs out of a thin wall (decision
    /// 9-p22.4). Ten percent is added, and the reach is at least r (a corner the reading can't
    /// place: 4r).
    fn round_reach(&self, edge: &[V3], r: f64) -> f64 {
        let k = edge.len() / 2;
        let (Some(a), Some(b)) = (edge.get(k.saturating_sub(1)), edge.get(k.max(1).min(edge.len().saturating_sub(1)))) else { return 4.0 * r };
        let Some(t) = geom::unit(geom::sub(*b, *a)) else { return 4.0 * r };
        let m = geom::scale(geom::add(*a, *b), 0.5);
        let (u, v) = geom::frame(t);
        let read = |rho: f64| -> Option<f64> {
            let near = self.near(m, rho);
            let found = self.read_once(&near, *Key::default().add(1).floats(&m).floats(&t).floats(&[rho]), || {
                let (mut inside, mut known) = (0, 0);
                for i in 0..72 {
                    let th = (i as f64 * 5.0).to_radians();
                    let q = geom::add(m, geom::add(geom::scale(u, rho * th.cos()), geom::scale(v, rho * th.sin())));
                    match self.at_near(&near, q) {
                        Tri::In => {
                            inside += 1;
                            known += 1;
                        }
                        Tri::Out => known += 1,
                        Tri::Unknown => {}
                    }
                }
                inside << 32 | known
            });
            let (inside, known) = (found >> 32, found & 0xffff_ffff);
            (known >= 36).then_some(360.0 * inside as f64 / known as f64)
        };
        let least = 4.0 * self.band;
        let mut rho = (0.5 * r).max(least);
        let mut found = read(rho);
        while 0.5 * rho >= least {
            rho *= 0.5;
            let Some(next) = read(rho) else { break };
            let settled = found.is_some_and(|f| (f - next).abs() <= 15.0);
            if settled {
                break;
            }
            found = Some(next);
        }
        let Some(phi) = found else { return 4.0 * r };
        let alpha = phi.min(360.0 - phi).clamp(20.0, 180.0);
        (1.1 * r / (0.5 * alpha).to_radians().tan()).max(r)
    }

    /// The outward normal of the body so far at `q`, a point on one of its faces: the mean of the
    /// directions that step out of the body there, and back in on the other side.
    fn normal_at(&self, q: V3) -> V3 {
        let e = (2.0 * self.band).max(1e-3);
        let mut sum = [0.0; 3];
        for d in directions(1) {
            if self.at(geom::add(q, geom::scale(d, e)), self.steps.len()) == Tri::Out && self.at(geom::sub(q, geom::scale(d, e)), self.steps.len()) == Tri::In {
                sum = geom::add(sum, d);
            }
        }
        geom::unit(sum).unwrap_or([0.0, 0.0, 1.0])
    }

    /// The normal of the plane face through `q`, from where the body's surface crosses three
    /// lines near it; `normal_at`'s 26 directions place a slanted face's normal only to about
    /// 20°, which a draft's foot on the plane can't take (decision 6-p8b.1).
    fn plane_normal_at(&self, q: V3) -> V3 {
        let n = self.normal_at(q);
        // Lines `u` apart on the face, searched `s` either side: within the face's reach, and
        // across it even where `n` is 20° out.
        let u = (2.0 * self.band).max(1e-3);
        let s = 2.0 * u;
        let (t1, t2) = geom::frame(n);
        // Where the line through `p` along `n` leaves what is surely the body, within `s` of
        // `p`: the band inside the face, as deep on every line (they are parallel), so the
        // plane through three such points lies along the face.
        let cross = |p: V3| -> Option<V3> {
            let at = |t: f64| self.at(geom::add(p, geom::scale(n, t)), self.steps.len());
            let (mut lo, mut hi) = (-s, s);
            if at(lo) != Tri::In || at(hi) != Tri::Out {
                return None;
            }
            for _ in 0..40 {
                let m = 0.5 * (lo + hi);
                if at(m) == Tri::In {
                    lo = m;
                } else {
                    hi = m;
                }
            }
            Some(geom::add(p, geom::scale(n, 0.5 * (lo + hi))))
        };
        let pts = [q, geom::add(q, geom::scale(t1, u)), geom::add(q, geom::scale(t2, u))].map(cross);
        let [Some(a), Some(b), Some(c)] = pts else { return n };
        match geom::unit(geom::cross(geom::sub(b, a), geom::sub(c, a))) {
            Some(m) if geom::dot(m, n) < 0.0 => geom::scale(m, -1.0),
            Some(m) => m,
            None => n,
        }
    }

    /// How many of `n` points on a circle of radius `rho` round `m`, square to `along`, the sharp
    /// body so far holds, and how many of them it answers for.
    fn round(&self, near: &Near, m: V3, along: V3, rho: f64, n: usize) -> Option<(usize, usize)> {
        let (u, v) = geom::frame(geom::unit(along)?);
        let (mut inside, mut known) = (0, 0);
        for i in 0..n {
            let th = std::f64::consts::TAU * i as f64 / n as f64;
            let q = geom::add(m, geom::add(geom::scale(u, rho * th.cos()), geom::scale(v, rho * th.sin())));
            match self.at_near(near, q) {
                Tri::In => {
                    inside += 1;
                    known += 1;
                }
                Tri::Out => known += 1,
                Tri::Unknown => {}
            }
        }
        Some((inside, known))
    }

    /// Takes out of a blend of size `r` the stretches of its edges the body so far doesn't have:
    /// nothing but space, or nothing but material, round them, or a flat face with no edge on it.
    /// SolidCraft makes no blend there, so nothing is unknown there (decision 9-p21.14). Nor is an
    /// outer edge the place of a hollow round, or a hollow one of an outer round: `hollow` says
    /// which each edge should be, where it is known (decision 9-p21.17).
    fn drop_edges_not_there(&self, step: &mut Step, r: f64, hollow: &[bool]) {
        let Tool::Bands { edges, reaches, .. } = &mut step.tool else { return };
        let there = |m: V3, d: V3, hollow: Option<bool>| {
            // A round larger than the part leaves all of it inside a wide circle: narrower ones count too.
            let near = self.near(m, (0.5 * r).max(8.0 * self.band));
            let mixed = |rho: f64| self.round(&near, m, d, rho, 24).is_none_or(|(inside, known)| known < 24 || inside > 0 && inside < known);
            let least = 4.0 * self.band;
            let said = hollow.map_or(0, |h| 1 + u64::from(h));
            let at = *Key::default().add(2).floats(&m).floats(&d).floats(&[r]).add(said);
            let found = || {
                let some = std::iter::successors(Some((0.5 * r).max(least)), |rho| Some(0.5 * rho).filter(|q| *q >= least)).any(mixed);
                // On a flat face half of a small circle is inside, within ten degrees.
                some && self.round(&near, m, d, 8.0 * self.band, 72).is_none_or(|(inside, known)| {
                    let (full, bare) = (2 * inside > known + 4, 2 * inside + 4 < known);
                    known < 48 || hollow.map_or(full || bare, |h| if h { full } else { bare })
                })
            };
            self.read_once(&near, at, || u64::from(found())) == 1
        };
        let mut kept = (Vec::new(), Vec::new());
        for (k, (edge, reach)) in edges.drain(..).zip(reaches.drain(..)).enumerate() {
            let total: f64 = edge.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum();
            // In stretches about twice the blend's size, eight at most.
            let step = (2.0 * r).max(total / 8.0);
            let (mut run, mut whole) = (Vec::new(), true);
            let mut runs = Vec::new();
            for (j, w) in edge.windows(2).enumerate() {
                let (d, sag) = (geom::sub(w[1], w[0]), sag(&edge, j));
                let n = (geom::norm(d) / step).ceil().max(1.0) as usize;
                for i in 0..n {
                    let at = |i: usize| if i == n { w[1] } else { geom::add(w[0], geom::scale(d, i as f64 / n as f64)) };
                    let (a, b) = (at(i), at(i + 1));
                    let (t, chord) = ((i as f64 + 0.5) / n as f64, geom::scale(geom::add(a, b), 0.5));
                    let m = geom::add(chord, geom::scale(sag, 4.0 * t * (1.0 - t)));
                    if there(m, geom::sub(b, a), hollow.get(k).copied()) {
                        if run.is_empty() {
                            run.push(a);
                        }
                        run.push(b);
                    } else {
                        whole = false;
                        if !run.is_empty() {
                            runs.push(std::mem::take(&mut run));
                        }
                    }
                }
            }
            if whole {
                runs = vec![edge];
            } else if !run.is_empty() {
                runs.push(run);
            }
            for x in runs {
                kept.0.push(x);
                kept.1.push(reach);
            }
        }
        (*edges, *reaches) = kept;
    }

    /// Whether the finished solid holds `p`.
    pub fn classify(&self, p: V3) -> Tri {
        self.at(p, self.steps.len())
    }

    /// The body before feature `k`, at `p`.
    pub(crate) fn before(&self, k: usize, p: V3) -> Tri {
        self.at(p, k)
    }

    /// Feature `k` as an extrusion: its sketch's frame, and between which heights along the normal.
    pub(crate) fn prism(&self, k: usize) -> Option<Prism> {
        match &self.steps.get(k)?.tool {
            Tool::Extrude { frame, lo, hi, .. } => Some(Prism { o: frame.o, x: frame.x, y: frame.y, n: frame.n, lo: *lo, hi: *hi }),
            _ => None,
        }
    }

    /// The body after the first `upto` steps, at `p`.
    fn at(&self, p: V3, upto: usize) -> Tri {
        self.at_with(p, upto, false)
    }

    /// As [`Tester::at`]; `sharp`: the blends' and drafts' bands left out (the sharp body, whose
    /// corners a round's reach is read from).
    fn at_with(&self, p: V3, upto: usize, sharp: bool) -> Tri {
        let mut state = Tri::Out;
        for k in 0..upto {
            if sharp && matches!(self.steps[k].tool, Tool::Bands { .. } | Tool::Draft { .. } | Tool::Thread(_)) {
                continue;
            }
            state = self.apply(state, k, p);
        }
        state
    }

    /// What of the sharp body so far matters within `rho` of `m` ([`Tester::at_near`]): a step whose
    /// solid holds that whole ball, or none of it, is settled here once for all points in it.
    fn near(&self, m: V3, rho: f64) -> Near {
        let mut near = Near { from: Tri::Out, steps: Vec::new() };
        let mut add = |i: usize, k: usize, map: Option<Map>| {
            let c = map.map_or(m, |t| t.back(m));
            let op = self.steps[i].op;
            match self.same_within(i, c, rho) {
                // It changes nothing here.
                Some(Tri::Out) if !matches!(op, Operation::Intersect | Operation::Trim) => {}
                // It settles all that came before.
                Some(Tri::In) if matches!(op, Operation::New | Operation::Join | Operation::Cut) => {
                    near.steps.clear();
                    near.from = if op == Operation::Cut { Tri::Out } else { Tri::In };
                }
                _ => near.steps.push((i, k, map)),
            }
        };
        for (k, step) in self.steps.iter().enumerate() {
            match &step.tool {
                Tool::Bands { .. } | Tool::Draft { .. } | Tool::Thread(_) => {}
                Tool::Copies { seeds, maps } => maps.iter().for_each(|t| seeds.iter().for_each(|&i| add(i, k, Some(*t)))),
                _ => add(k, k, None),
            }
        }
        near
    }

    /// What `read` finds among the steps `near` a place, which `at` and the steps say all about: as
    /// it was found before, with the work it took then.
    fn read_once(&self, near: &Near, mut at: Key, read: impl FnOnce() -> u64) -> u64 {
        at.add(near.from as u64);
        for &(i, k, map) in &near.steps {
            at.add(u64::from(self.ids[i]));
            match map {
                // A shell is read from the whole body before it.
                None if matches!(self.steps[i].tool, Tool::Shell { .. }) => {
                    at.add(k as u64);
                    for id in &self.ids[..k] {
                        at.add(u64::from(*id));
                    }
                }
                None => {}
                Some(Map::Shift(s)) => _ = at.add(1).floats(&s),
                Some(Map::Turn { o, d, angle }) => _ = at.add(2).floats(&o).floats(&d).floats(&[angle]),
                Some(Map::Reflect { o, n }) => _ = at.add(3).floats(&o).floats(&n),
            }
        }
        if let Some(&(found, work)) = self.met.borrow().read.get(&at) {
            self.spend(work);
            return found;
        }
        let before = self.work.get();
        let found = read();
        let mut met = self.met.borrow_mut();
        if met.read.len() < READ_KEPT {
            met.read.insert(at, (found, self.work.get() - before));
        }
        found
    }

    /// The sharp body so far at `p`, a point of the ball `near` was made for: the answer of
    /// [`Tester::at_with`].
    fn at_near(&self, near: &Near, p: V3) -> Tri {
        near.steps.iter().fold(near.from, |state, &(i, k, map)| {
            let step = &self.steps[i];
            self.spend(1);
            if let Tool::Shell { thickness, open } = &step.tool
                && map.is_none()
            {
                return if state == Tri::In { self.shell(p, k, *thickness, open) } else { state };
            }
            if settled(state, step.op) {
                return state;
            }
            let q = map.map_or(p, |t| t.back(p));
            combine(state, self.tool(i, q), step.op, self.trim_outside(i, q))
        })
    }

    /// Step `i`'s own solid at every point within `rho` of `m`, where it is the same at all of them
    /// and that is easily seen: an extrusion with its faces further off.
    fn same_within(&self, i: usize, m: V3, rho: f64) -> Option<Tri> {
        self.spend(1);
        let Tool::Extrude { frame, region, lo, hi, taper } = &self.steps[i].tool else { return None };
        let (q, w) = frame.local(m);
        // A little more than `rho`, for rounding.
        let (rho, band) = (rho + 1e-6, self.band);
        if w + rho < lo - band || w - rho > hi + band {
            return Some(Tri::Out);
        }
        if region.unknown || (w - lo).abs() <= rho + band || (w - hi).abs() <= rho + band {
            return None;
        }
        let limit = rho + band + (w.abs() + rho) * taper.abs();
        let (inside, edge) = self.region_at(region, q, limit);
        (edge > limit).then(|| Tri::of(inside))
    }

    fn apply(&self, state: Tri, k: usize, p: V3) -> Tri {
        let step = &self.steps[k];
        self.spend(1);
        // What the step can't change needs no test of it.
        if match &step.tool {
            Tool::Copies { .. } | Tool::Shell { .. } => false,
            Tool::Bands { .. } | Tool::Thread(_) | Tool::Draft { .. } => state == Tri::Unknown,
            _ => settled(state, step.op),
        } {
            return state;
        }
        match &step.tool {
            Tool::Copies { seeds, maps } => {
                let mut s = state;
                for m in maps {
                    let q = m.back(p);
                    for &i in seeds {
                        self.spend(1);
                        if settled(s, self.steps[i].op) {
                            continue;
                        }
                        s = combine(s, self.tool(i, q), self.steps[i].op, self.trim_outside(i, q));
                    }
                }
                s
            }
            Tool::Shell { thickness, open } => {
                if state != Tri::In {
                    return state;
                }
                self.shell(p, k, *thickness, open)
            }
            Tool::Bands { edges, reaches, balls, reach } => {
                let near = edges.iter().zip(reaches).any(|(e, r)| {
                    self.spend(1);
                    // Far from the edge's box is far from the edge.
                    if e.len() > 2 && !in_box(p, e, *r) {
                        return false;
                    }
                    self.spend(e.len() as u64);
                    polyline_distance(p, e) <= *r
                }) || balls.iter().any(|b| geom::norm(geom::sub(p, *b)) <= *reach);
                if near { Tri::Unknown } else { state }
            }
            Tool::Thread(t) => {
                if t.holds(p, self.band) { Tri::Unknown } else { state }
            }
            Tool::Draft { faces, origin, pull, tan } => {
                self.spend(faces.len() as u64);
                let h = geom::dot(geom::sub(p, *origin), *pull).abs();
                // In a face's wedge where that face is: its foot on the face's plane has the body on
                // one side and none on the other. Elsewhere along the plane the draft moves nothing,
                // which a steep draft's wedge would otherwise cover (decision 6-p8b.1).
                let e = 2.0 * self.band.max(1e-3);
                let near = faces.iter().any(|(q, n)| {
                    let d = geom::dot(geom::sub(p, *q), *n);
                    if d.abs() > h * tan + self.band {
                        return false;
                    }
                    let foot = geom::sub(p, geom::scale(*n, d));
                    let (a, b) = (self.at_with(geom::sub(foot, geom::scale(*n, e)), k, true), self.at_with(geom::add(foot, geom::scale(*n, e)), k, true));
                    a != b || a == Tri::Unknown
                });
                if near { Tri::Unknown } else { state }
            }
            _ => combine(state, self.tool(k, p), step.op, self.trim_outside(k, p)),
        }
    }

    /// Counts `n` more of the tester's work.
    fn spend(&self, n: u64) {
        self.work.set(self.work.get() + n);
    }

    /// [`Region::test`], its work counted.
    fn region_at(&self, region: &Region, q: P2, limit: f64) -> (bool, f64) {
        let (holds, edge, work) = region.test(q, limit);
        self.spend(work);
        (holds, edge)
    }

    /// For a trim: whether `p` is within the feature's extent and outside its regions.
    fn trim_outside(&self, k: usize, p: V3) -> Tri {
        let step = &self.steps[k];
        if step.op != Operation::Trim {
            return Tri::Out;
        }
        match &step.tool {
            Tool::Extrude { frame, region, lo, hi, .. } => {
                let (q, w) = frame.local(p);
                if w < *lo || w > *hi { Tri::Out } else if region.unknown { Tri::Unknown } else { Tri::of(!self.region_at(region, q, 0.0).0) }
            }
            _ => Tri::Unknown,
        }
    }

    /// The feature's own solid (its tool) at `p`.
    fn tool(&self, k: usize, p: V3) -> Tri {
        let band = self.band;
        match &self.steps[k].tool {
            Tool::Extrude { frame, region, lo, hi, taper } => {
                let (q, w) = frame.local(p);
                if w < lo - band || w > hi + band {
                    return Tri::Out;
                }
                if region.unknown {
                    return Tri::Unknown;
                }
                // How far the wall has moved out at this height (from the sketch plane).
                let grow = w.abs() * taper;
                if (w - lo).abs() <= band || (w - hi).abs() <= band {
                    return Tri::Unknown;
                }
                let (inside, edge) = self.region_at(region, q, band + grow.abs());
                let signed = if inside { edge } else { -edge };
                let held = signed + grow;
                if held.abs() <= band {
                    return Tri::Unknown;
                }
                Tri::of(held > 0.0)
            }
            Tool::Revolve { region, axis, a0, ad, pd, e0, span } => {
                let v = geom::sub(p, axis.origin);
                let h = geom::dot(v, axis.dir);
                let radial = geom::sub(v, geom::scale(axis.dir, h));
                let rho = geom::norm(radial);
                if let Some((from, to)) = span {
                    let theta = geom::dot(radial, geom::cross(axis.dir, *e0)).atan2(geom::dot(radial, *e0));
                    let off = (rho * (theta - from).sin().abs()).min(rho * (theta - to).sin().abs());
                    let within = theta >= *from && theta <= *to;
                    if off <= band && rho > band {
                        return Tri::Unknown;
                    }
                    if !within {
                        return Tri::Out;
                    }
                }
                if region.unknown {
                    return Tri::Unknown;
                }
                let q = [a0[0] + h * ad[0] + rho * pd[0], a0[1] + h * ad[1] + rho * pd[1]];
                let (holds, edge) = self.region_at(region, q, band);
                if edge <= band { Tri::Unknown } else { Tri::of(holds) }
            }
            Tool::Holes { starts, r, depth, tip, bore, sink } => {
                self.spend(starts.len() as u64);
                let mut out = Tri::Out;
                for (s, d) in starts {
                    let v = geom::sub(p, *s);
                    let t = geom::dot(v, *d);
                    let rho = geom::norm(geom::sub(v, geom::scale(*d, t)));
                    // The radius cut at depth t: the bore, a counterbore or countersink at the mouth,
                    // and the drill point past a blind hole's depth.
                    let mut cut = if t < 0.0 { -1.0 } else { *r };
                    if let Some(dp) = depth
                        && t > *dp
                    {
                        // The drill point narrows to nothing over r / tan(half its angle).
                        cut = match tip {
                            Some(half) => r - (t - dp) * half.tan(),
                            None => -1.0,
                        };
                    }
                    if let Some((rb, db)) = bore
                        && t >= 0.0
                        && t <= *db
                    {
                        cut = cut.max(*rb);
                    }
                    if let Some((rs, half)) = sink
                        && t >= 0.0
                    {
                        cut = cut.max(rs - t * half.tan());
                    }
                    let near_wall = (rho - cut).abs() <= band || (t.abs() <= band && rho <= cut + band);
                    let here = if near_wall { Tri::Unknown } else { Tri::of(rho < cut) };
                    out = out.or(here);
                }
                out
            }
            Tool::Loft(l) => l.at(p, band),
            Tool::Hull { lo, hi } => {
                let inside = (0..3).all(|k| p[k] >= lo[k] - band && p[k] <= hi[k] + band);
                if inside { Tri::Unknown } else { Tri::Out }
            }
            Tool::Sweep { frame, region, pieces, p0, closed } => {
                if region.unknown {
                    return Tri::Unknown;
                }
                let last = pieces.len() - 1;
                let mut out = Tri::Out;
                for (k, Across { piece, b, up, side }) in pieces.iter().enumerate() {
                    let (s, len, on, t) = piece.beside(p, *b);
                    // Across the path here, carried back to its start: up off the path's plane, and
                    // sideways in it.
                    let v = geom::sub(p, on);
                    let back = geom::add(*p0, geom::add(geom::scale(*up, geom::dot(v, *b)), geom::scale(*side, geom::dot(v, geom::cross(*b, t)))));
                    let (q, _) = frame.local(back);
                    let (holds, edge) = self.region_at(region, q, band);
                    let here = if edge <= band { Tri::Unknown } else { Tri::of(holds) };
                    // The path's own ends are caps; between pieces the next piece takes over.
                    let at_end = !closed && ((k == 0 && s.abs() <= band) || (k == last && (s - len).abs() <= band));
                    out = out.or(if at_end && here != Tri::Out {
                        Tri::Unknown
                    } else if (0.0..=len).contains(&s) {
                        here
                    } else {
                        Tri::Out
                    });
                }
                out
            }
            Tool::Twisted { frame, region, lo, hi, about, per } => {
                let (q, h) = frame.local(p);
                let (sin, cos) = (-per * h.clamp(*lo, *hi)).sin_cos();
                let v = [q[0] - about[0], q[1] - about[1]];
                let (holds, edge) = self.region_at(region, [about[0] + cos * v[0] - sin * v[1], about[1] + sin * v[0] + cos * v[1]], band);
                let end = (h - lo).min(hi - h);
                if !holds && edge > band || end < -band {
                    Tri::Out
                } else if edge <= band || end <= band {
                    Tri::Unknown
                } else {
                    Tri::In
                }
            }
            Tool::Coil { frame, region, pitch, turns, left } => {
                let ([x, y], w) = frame.local(p);
                let r = x.hypot(w);
                // Anticlockwise about y, from x: y × x is -n, so that way is towards -n.
                let turn = (if *left { w } else { -w }).atan2(x) / std::f64::consts::TAU;
                let turn = turn.rem_euclid(1.0);
                let mut out = Tri::Out;
                // The turns whose section can reach this height.
                let mut at = turn + (y / pitch - turn).floor() - 1.0;
                for _ in 0..4 {
                    let q = [r, y - at * pitch];
                    let (holds, edge) = self.region_at(region, q, band);
                    let here = if edge <= band { Tri::Unknown } else { Tri::of(holds) };
                    let past = std::f64::consts::TAU * r * (-at).max(at - turns);
                    out = out.or(if here != Tri::Out && past.abs() <= band { Tri::Unknown } else if past < 0.0 { here } else { Tri::Out });
                    at += 1.0;
                }
                out
            }
            // Copies, shells, bands and drafts act on the body, not as a tool.
            _ => Tri::Unknown,
        }
    }

    /// A shell's walls: inside the body before step `k`, a point is wall when a face other than an
    /// opening lies within `thickness` of it, along one of the 26 directions.
    fn shell(&self, p: V3, k: usize, thickness: f64, open: &[(V3, V3)]) -> Tri {
        let band = self.band.max(0.05 * thickness);
        let mut nearest = f64::INFINITY;
        let mut unsure = false;
        for d in directions(1) {
            // March out to the first point outside, then halve the step to its boundary.
            let steps = 8;
            let reach = thickness + 2.0 * band;
            let mut inside_at = 0.0;
            let mut exit = None;
            for i in 1..=steps {
                let s = reach * i as f64 / steps as f64;
                match self.at(geom::add(p, geom::scale(d, s)), k) {
                    Tri::In => inside_at = s,
                    Tri::Out => {
                        exit = Some((inside_at, s));
                        break;
                    }
                    Tri::Unknown => {
                        unsure = true;
                        break;
                    }
                }
            }
            let Some((mut a, mut b)) = exit else { continue };
            for _ in 0..12 {
                let m = 0.5 * (a + b);
                if self.at(geom::add(p, geom::scale(d, m)), k) == Tri::In { a = m } else { b = m }
            }
            let e = geom::add(p, geom::scale(d, 0.5 * (a + b)));
            // An exit through an opening doesn't make a wall.
            if self.through(open, e, d, k, band) {
                continue;
            }
            nearest = nearest.min(0.5 * (a + b));
        }
        if (nearest - thickness).abs() <= band || unsure && nearest > thickness || nearest > thickness && self.corners && self.in_a_corner(p, k, thickness, open) {
            Tri::Unknown
        } else {
            Tri::of(nearest < thickness)
        }
    }

    /// Whether a ray along `d` that leaves the body after `k` steps at `e` leaves it through one of
    /// the openings `open`: on the opening's plane, going out across it, with the body still there
    /// just under the plane a little further on (a point just under the opening inside a side wall
    /// exits sideways, through the wall).
    fn through(&self, open: &[(V3, V3)], e: V3, d: V3, k: usize, band: f64) -> bool {
        let past = geom::add(e, geom::scale(d, band));
        open.iter().any(|(q, n)| {
            let under = geom::scale(*n, -geom::dot(geom::sub(past, *q), *n) - band);
            geom::dot(geom::sub(e, *q), *n).abs() <= band && geom::dot(d, *n) > 1e-6 && self.at(geom::add(past, under), k) == Tri::In
        })
    }

    /// Whether `p`, further than `thickness` from the outside of the body after `k` steps, may still
    /// be in the wall of its shell. Where two faces meet in an inner corner (a branch on a tube),
    /// CAD offsets each face and carries both on until they meet, so the wall is thicker at the
    /// corner than `thickness`. Such a point is within `thickness` of a face's plane, but past the
    /// face's end. The faces within three thicknesses are looked at: far enough for a branch that
    /// leaves its tube at 40 degrees (decision 7-p3d.1).
    fn in_a_corner(&self, p: V3, k: usize, thickness: f64, open: &[(V3, V3)]) -> bool {
        let held = |q: V3, d: V3, s: f64| self.at(geom::add(q, geom::scale(d, s)), k);
        // How far along `d` from `q` the body ends, between `a` (inside) and `b` (outside).
        let ends = |q: V3, d: V3, mut a: f64, mut b: f64| {
            if held(q, d, a) != Tri::In || held(q, d, b) != Tri::Out {
                return None;
            }
            for _ in 0..16 {
                let m = 0.5 * (a + b);
                if held(q, d, m) == Tri::In { a = m } else { b = m }
            }
            Some(0.5 * (a + b))
        };
        let side = 0.02 * thickness;
        directions(2).into_iter().any(|d| {
            let Some(s) = ends(p, d, 0.0, 3.0 * thickness) else { return false };
            if self.through(open, geom::add(p, geom::scale(d, s)), d, k, self.band.max(0.05 * thickness)) {
                return false;
            }
            // The face's slope there, from two rays beside this one.
            let (u, v) = geom::frame(d);
            let beside = |w: V3| ends(geom::add(p, geom::scale(w, side)), d, s - 4.0 * side, s + 4.0 * side).map(|t| (t - s) / side);
            let (Some(a), Some(b)) = (beside(u), beside(v)) else { return false };
            // Along the ray, then square to the face.
            s / (1.0 + a * a + b * b).sqrt() < thickness + self.band
        })
    }
}

/// How a Program's solid compares with an STL, both ways, in the plugin's own geometry: the STL's
/// test points (`sample`) classified by the tester, those it leaves unknown left out. With the
/// share of points left unknown. The search's fit (DESIGN.md §4.5–4.6), and T3's offline measure.
pub fn score(program: &Program, mesh: &crate::mesh::Mesh, tolerance: f64) -> Result<(crate::sample::Comparison, f64), String> {
    let points = crate::sample::points(mesh, tolerance, 1500, 1000, 1.5e8);
    score_at(program, &points, mesh.stats().volume.abs(), tolerance)
}

/// [`score`] at points already sampled (the STL's points, sampled once for every tree tried).
pub fn score_at(program: &Program, points: &[crate::sample::Point], stl_volume: f64, tolerance: f64) -> Result<(crate::sample::Comparison, f64), String> {
    score_with(program, points, stl_volume, tolerance, &mut Prefixes::default())
}

/// The most prefixes [`Prefixes`] keeps: one byte a point each, so about 2.5 MB at the search's
/// 2500 points. Past it, prefixes already kept are still used, and no new one is kept.
const PREFIXES_KEPT: usize = 1000;

/// The tester's answer at each test point after the first steps of the Programs scored so far,
/// for one set of points and one tolerance. The search scores many trees that begin alike (the
/// base and the shell, whose walls cost 26 directions of marching at each point), so each tree
/// starts from the longest beginning met before and tests only its own later steps.
///
/// A step's answer at a point depends only on the answer before it, the step and the point, and
/// a step is made from its feature and the steps before it. So two Programs whose first `k` steps
/// are the same have the same answers after them, and the scores are the same as without it.
/// Steps are compared by their full printed form, numbers to the last digit (decision 7-p2a.1).
#[derive(Default)]
pub struct Prefixes {
    /// The points and the tolerance the answers are for (their count, and the tolerance's bits).
    of: Option<(usize, u64)>,
    met: Rc<RefCell<Met>>,
    /// Each prefix, by its steps' numbers, and the answers after it.
    kept: HashMap<Vec<u32>, Vec<Tri>>,
    /// The tester's work in every score made with these prefixes ([`Tester`]'s count).
    work: u64,
}

impl Prefixes {
    /// The tester's work in every score made with these prefixes: the same on every machine, so
    /// a budget in it ends a search at the same tree everywhere.
    pub fn work(&self) -> u64 {
        self.work
    }
}

/// [`score_at`], starting from the longest beginning of `program` that `prefixes` holds, and
/// keeping the beginnings it meets.
pub fn score_with(program: &Program, points: &[crate::sample::Point], stl_volume: f64, tolerance: f64, prefixes: &mut Prefixes) -> Result<(crate::sample::Comparison, f64), String> {
    use crate::sample::{self, Held};
    let of = Some((points.len(), tolerance.to_bits()));
    if prefixes.of != of {
        *prefixes = Prefixes { of, work: prefixes.work, ..Prefixes::default() };
    }
    let tester = Tester::with(program, 0.5 * tolerance, prefixes.met.clone())?;
    let ids = &tester.ids;
    // The longest prefix kept: its answers, and the first step still to apply.
    let (mut state, start) = match (1..=ids.len()).rev().find(|&k| prefixes.kept.contains_key(&ids[..k])) {
        Some(k) => (prefixes.kept[&ids[..k]].clone(), k),
        None => (vec![Tri::Out; points.len()], 0),
    };
    for k in start..ids.len() {
        for (s, p) in state.iter_mut().zip(points) {
            *s = tester.apply(*s, k, p.p);
        }
        if prefixes.kept.len() < PREFIXES_KEPT {
            prefixes.kept.insert(ids[..=k].to_vec(), state.clone());
        }
    }
    prefixes.work += tester.work.get();
    let held: Vec<Option<Held>> = state
        .iter()
        .map(|t| match t {
            Tri::In => Some(Held::Inside),
            Tri::Out => Some(Held::Outside),
            Tri::Unknown => None,
        })
        .collect();
    let unknown = held.iter().filter(|h| h.is_none()).count() as f64 / points.len().max(1) as f64;
    Ok((sample::compare(points, &held, stl_volume), unknown))
}

/// Past this share of the points unknown, the rest say nothing about a tree.
pub const BLIND: f64 = 0.9;

/// How far `program` is off the STL, for ranking trees: the larger of its surface and volume
/// shares ([`score_with`]). A tree the tester can't make, or can't see (nearly all of the points
/// unknown), is as far off as any: it is never kept for what is hidden (decision 9-p18.2).
pub fn off(program: &Program, points: &[crate::sample::Point], stl_volume: f64, tolerance: f64, prefixes: &mut Prefixes) -> f64 {
    match score_with(program, points, stl_volume, tolerance, prefixes) {
        Ok((c, unknown)) if unknown <= BLIND => c.surface_share.max(c.volume_share),
        _ => f64::INFINITY,
    }
}

/// What `program`'s solid should be at each of `points`, and the place of the feature that last
/// changed the answer there (`None`: no feature reaches the point). Compared with the body
/// SolidCraft built, it says which feature was built differently (DESIGN.md §4.7). Among a knurl's
/// teeth it is unknown: the tester has the plain round outside there.
pub fn expected(program: &Program, points: &[crate::sample::Point], tolerance: f64) -> Result<Vec<(Tri, Option<usize>)>, String> {
    let tester = Tester::new(program, 0.5 * tolerance)?.with_corners();
    let at = |p: V3| {
        let mut now = (Tri::Out, None);
        for k in 0..tester.steps.len() {
            let after = tester.apply(now.0, k, p);
            if after != now.0 {
                now = (after, Some(k));
            }
        }
        now
    };
    let teeth = knurled(program, tolerance)?;
    Ok(points.iter().map(|p| if teeth.iter().any(|t| t.holds(p.p)) { (Tri::Unknown, None) } else { at(p.p) }).collect())
}

/// The ring a knurl's teeth stand in: its foot, its direction, its length and its two radii, all a
/// tolerance wider.
struct Teeth {
    from: V3,
    dir: V3,
    along: [f64; 2],
    out: [f64; 2],
}

impl Teeth {
    fn holds(&self, p: V3) -> bool {
        let v = geom::sub(p, self.from);
        let up = geom::dot(v, self.dir);
        let out = geom::norm(geom::sub(v, geom::scale(self.dir, up)));
        (self.along[0]..=self.along[1]).contains(&up) && (self.out[0]..=self.out[1]).contains(&out)
    }
}

/// The rings of `program`'s knurls.
fn knurled(program: &Program, tolerance: f64) -> Result<Vec<Teeth>, String> {
    let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
    let size = |s: &Size| match s {
        Size::Number(v) => Ok(*v),
        Size::Expr(e) => expression(e, &values),
    };
    let mut rings = Vec::new();
    for f in &program.features {
        let Op::Knurl(n) = &f.op else { continue };
        let crest = 0.5 * size(&n.diameter)?;
        rings.push(Teeth {
            from: n.from,
            dir: geom::unit(n.dir).ok_or("a knurl's direction is zero")?,
            along: [-tolerance, size(&n.length)? + tolerance],
            out: [crest - size(&n.depth)? - tolerance, crest + tolerance],
        });
    }
    Ok(rings)
}

/// How `program`'s features change the answer at each of `points`: the place of each feature that
/// does, and what it makes of the point. One that leaves it unknown is left out.
pub fn changes(program: &Program, points: &[V3], tolerance: f64) -> Result<Vec<Vec<(usize, Tri)>>, String> {
    let tester = Tester::new(program, 0.5 * tolerance)?.with_corners();
    let at = |p: V3| {
        let (mut now, mut out) = (Tri::Out, Vec::new());
        for k in 0..tester.steps.len() {
            let after = tester.apply(now, k, p);
            if after != now && after != Tri::Unknown {
                out.push((k, after));
                now = after;
            }
        }
        out
    };
    Ok(points.iter().map(|p| at(*p)).collect())
}

/// The value of a size expression: numbers (with an optional mm or deg), parameter names,
/// + - * /, a leading minus, brackets, and `tan(angle)` and `min(a, b)` (decision 9-p20.12).
pub fn expression(text: &str, values: &HashMap<&str, f64>) -> Result<f64, String> {
    fn tokens(t: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut word = String::new();
        for c in t.chars() {
            if c.is_alphanumeric() || c == '_' || c == '.' {
                word.push(c);
            } else {
                if !word.is_empty() {
                    out.push(std::mem::take(&mut word));
                }
                if !c.is_whitespace() {
                    out.push(c.to_string());
                }
            }
        }
        if !word.is_empty() {
            out.push(word);
        }
        // Units after a number or name are dropped: sizes are in mm and degrees already.
        out.into_iter().filter(|w| w != "mm" && w != "deg").collect()
    }
    struct P<'a> {
        t: Vec<String>,
        i: usize,
        v: &'a HashMap<&'a str, f64>,
    }
    impl P<'_> {
        fn peek(&self) -> Option<&str> {
            self.t.get(self.i).map(String::as_str)
        }
        fn sum(&mut self) -> Result<f64, String> {
            let mut x = self.product()?;
            while let Some(op) = self.peek().filter(|o| *o == "+" || *o == "-").map(str::to_string) {
                self.i += 1;
                let y = self.product()?;
                x = if op == "+" { x + y } else { x - y };
            }
            Ok(x)
        }
        fn product(&mut self) -> Result<f64, String> {
            let mut x = self.unary()?;
            while let Some(op) = self.peek().filter(|o| *o == "*" || *o == "/").map(str::to_string) {
                self.i += 1;
                let y = self.unary()?;
                x = if op == "*" { x * y } else { x / y };
            }
            Ok(x)
        }
        fn unary(&mut self) -> Result<f64, String> {
            match self.peek() {
                Some("-") => {
                    self.i += 1;
                    Ok(-self.unary()?)
                }
                Some("+") => {
                    self.i += 1;
                    self.unary()
                }
                Some("(") => {
                    self.i += 1;
                    let x = self.sum()?;
                    if self.peek() != Some(")") {
                        return Err("a bracket is not closed".into());
                    }
                    self.i += 1;
                    Ok(x)
                }
                Some(w @ ("tan" | "min")) if self.t.get(self.i + 1).is_some_and(|b| b == "(") => {
                    let smallest = w == "min";
                    self.i += 2;
                    let mut x = self.sum()?;
                    while smallest && self.peek() == Some(",") {
                        self.i += 1;
                        x = x.min(self.sum()?);
                    }
                    if self.peek() != Some(")") {
                        return Err("a bracket is not closed".into());
                    }
                    self.i += 1;
                    Ok(if smallest { x } else { x.to_radians().tan() })
                }
                Some(w) => {
                    let w = w.to_string();
                    self.i += 1;
                    w.parse::<f64>().ok().or_else(|| self.v.get(w.as_str()).copied()).ok_or_else(|| format!("`{w}` is not a parameter or a number"))
                }
                None => Err("the expression ends early".into()),
            }
        }
    }
    let mut p = P { t: tokens(text), i: 0, v: values };
    let x = p.sum()?;
    if p.i != p.t.len() {
        return Err(format!("`{text}` has more after its value"));
    }
    Ok(x)
}

/// The body `state` with a tool combined by `op`; `trim`: for a trim, where it cuts.
fn combine(state: Tri, tool: Tri, op: Operation, trim: Tri) -> Tri {
    match op {
        Operation::New | Operation::Join => state.or(tool),
        Operation::Cut => state.and(tool.not()),
        Operation::Intersect => state.and(tool),
        Operation::Trim => state.and(trim.not()),
    }
}

/// Whether a body where `state` is known stays so whatever a feature with `op` is at that point: a
/// join can't take from what is in, nor any other operation add to what is out.
fn settled(state: Tri, op: Operation) -> bool {
    state == if matches!(op, Operation::New | Operation::Join) { Tri::In } else { Tri::Out }
}

/// Whether `p` is within `reach` of the box round `line`.
/// From the middle of the chord `j` of `line` to the arc it stands for, by how the line turns at the
/// chord's ends. Only a chord of about the same length beyond an end says so: a straight edge that
/// runs on into an arc is no arc, nor is a line that turns more than 45 degrees.
fn sag(line: &[V3], j: usize) -> V3 {
    let chord = |j: usize| geom::sub(line[j + 1], line[j]);
    let (n, d) = (line.len() - 1, chord(j));
    let l = geom::norm(d);
    let closed = n > 2 && geom::norm(geom::sub(line[n], line[0])) <= 1e-9 * (1.0 + l);
    let before = if j > 0 { Some(j - 1) } else { closed.then_some(n - 1) };
    let after = if j + 1 < n { Some(j + 1) } else { closed.then_some(0) };
    let bend = |k: Option<usize>, sign: f64| {
        let e = chord(k?);
        let m = geom::norm(e);
        if l <= 0.0 || m < 0.5 * l || m > 2.0 * l || geom::dot(d, e) < std::f64::consts::FRAC_1_SQRT_2 * l * m {
            return None;
        }
        // How far the direction turns for each mm, away from the arc's centre.
        Some(geom::scale(geom::sub(geom::scale(e, 1.0 / m), geom::scale(d, 1.0 / l)), sign * 2.0 / (l + m)))
    };
    match (bend(before, 1.0), bend(after, -1.0)) {
        (Some(a), Some(b)) => geom::scale(geom::add(a, b), l * l / 16.0),
        (Some(a), None) | (None, Some(a)) => geom::scale(a, l * l / 8.0),
        _ => [0.0; 3],
    }
}

fn in_box(p: V3, line: &[V3], reach: f64) -> bool {
    (0..3).all(|k| line.iter().any(|q| q[k] <= p[k] + reach) && line.iter().any(|q| q[k] >= p[k] - reach))
}

fn blend_step(f: &Feature, edges: &[EdgeRef], reach: f64, band: f64) -> Step {
    let mut lines: Vec<Vec<V3>> = f.explains.as_ref().map(|e| e.sharp_edges.clone()).unwrap_or_default();
    let mut balls = Vec::new();
    if lines.is_empty() {
        for e in edges {
            match e {
                EdgeRef::SharpEdge([a, b]) => lines.push(vec![*a, *b]),
                // Only a point of the edge is known: a ball round it (its chain is not followed).
                EdgeRef::Point(p) => balls.push(*p),
            }
        }
    }
    let reaches = vec![reach + band; lines.len()];
    Step { tool: Tool::Bands { edges: lines, reaches, balls, reach: reach + band }, op: Operation::Intersect }
}

fn polyline_distance(p: V3, line: &[V3]) -> f64 {
    match line {
        [] => f64::INFINITY,
        [a] => geom::norm(geom::sub(p, *a)),
        _ => line
            .windows(2)
            .map(|w| {
                let (a, b) = (w[0], w[1]);
                let ab = geom::sub(b, a);
                let l2 = geom::dot(ab, ab);
                let t = if l2 > 0.0 { (geom::dot(geom::sub(p, a), ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
                geom::norm(geom::sub(p, geom::add(a, geom::scale(ab, t))))
            })
            .fold(f64::INFINITY, f64::min),
    }
}

/// How many copies there are along one way of a pattern: the size that says so, or the number.
fn copies(count: u32, counted: Option<&Size>, size: &dyn Fn(&Size) -> Result<f64, String>) -> Result<u32, String> {
    match counted.map(size).transpose()? {
        None => Ok(count),
        Some(n) if n.fract().abs() < 1e-9 && (1.0..=500.0).contains(&n) => Ok(n as u32),
        Some(n) => Err(format!("a pattern can't have {n} copies")),
    }
}

/// The transforms of a pattern's copies (the seed itself left out).
fn pattern_maps(p: &Pattern, size: &dyn Fn(&Size) -> Result<f64, String>) -> Result<Vec<Map>, String> {
    Ok(match p {
        Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2, counted, centred, skip } => {
            let [count1, count2] = [copies(*count1, counted[0].as_ref(), size)?, copies(count2.unwrap_or(1), counted[1].as_ref(), size)?];
            let d1 = geom::unit(*dir1).ok_or("a pattern direction is zero")?;
            let s1 = size(spacing1)?;
            let (d2, n2, s2) = match (dir2, count2, spacing2) {
                (Some(d), n, Some(s)) => (geom::unit(*d).ok_or("a pattern direction is zero")?, n, size(s)?),
                _ => ([0.0; 3], 1, 0.0),
            };
            let place = |[i, j]: [i32; 2]| Map::Shift(geom::add(geom::scale(d1, s1 * f64::from(i)), geom::scale(d2, s2 * f64::from(j))));
            crate::lattice::places([count1, n2], *centred).zip(1u32..).skip(1).filter(|(_, k)| !skip.contains(k)).map(|(at, _)| place(at)).collect()
        }
        Pattern::Circular { axis, count, counted, angle } => {
            let count = &copies(*count, counted.as_ref(), size)?;
            let d = geom::unit(axis.dir).ok_or("a pattern axis is zero")?;
            let total = angle.as_ref().map(size).transpose()?.unwrap_or(360.0);
            // A full turn shares it out; a part turn runs from the first copy to the last.
            let step = if (total - 360.0).abs() < 1e-9 || *count < 2 { total / (*count).max(1) as f64 } else { total / (*count - 1) as f64 };
            (1..*count).map(|k| Map::Turn { o: axis.origin, d, angle: (step * k as f64).to_radians() }).collect()
        }
    })
}

/// A start and direction carried forward by a copy's transform.
fn forward(m: &Map, s: V3, d: V3) -> (V3, V3) {
    match *m {
        Map::Shift(v) => (geom::add(s, v), d),
        Map::Turn { o, d: axis, angle } => (rotate(s, o, axis, angle), geom::sub(rotate(geom::add(o, d), o, axis, angle), o)),
        Map::Reflect { n, .. } => (m.back(s), geom::sub(d, geom::scale(n, 2.0 * geom::dot(d, n)))),
    }
}

/// Points per segment where the sections pair corner to corner; points per loop where they don't.
const PER_SEG: usize = 64;
const EVEN: usize = 256;

/// A loft's tool: ruled between its sections when they are parallel and in order along their
/// normal, else the box round them, unknown. `None`: under two sections, or loops that don't pair.
fn loft_tool(frames: &[Frame], loops: &[Vec<Loop>]) -> Option<Tool> {
    let f0 = *frames.first()?;
    if frames.len() < 2 || loops.iter().any(|l| l.len() != loops[0].len() || l.is_empty()) {
        return None;
    }
    let world = |f: &Frame, q: P2| geom::add(f.o, geom::add(geom::scale(f.x, q[0]), geom::scale(f.y, q[1])));
    // Each section's loops in the first section's frame, counter-clockwise.
    let local = |k: usize, pts: Vec<P2>| -> Vec<P2> { ccw(pts.into_iter().map(|q| f0.local(world(&frames[k], q)).0).collect()) };
    let heights: Vec<f64> = frames.iter().map(|f| geom::dot(geom::sub(f.o, f0.o), f0.n)).collect();
    let parallel = frames.iter().all(|f| geom::dot(f.n, f0.n).abs() > 1.0 - 1e-9);
    let ordered = heights.windows(2).all(|w| w[1] > w[0] + 1e-9) || heights.windows(2).all(|w| w[1] < w[0] - 1e-9);
    if !parallel || !ordered {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for (k, ls) in loops.iter().enumerate() {
            for q in ls.iter().flat_map(|l| corner_points(l, 4)) {
                let w = world(&frames[k], q);
                for i in 0..3 {
                    lo[i] = lo[i].min(w[i]);
                    hi[i] = hi[i].max(w[i]);
                }
            }
        }
        // A smooth loft may bulge a little past its sections.
        let grow = 0.05 * geom::norm(geom::sub(hi, lo));
        return Some(Tool::Hull { lo: lo.map(|v| v - grow), hi: hi.map(|v| v + grow) });
    }
    let mut spans = Vec::new();
    if let Some(l) = smooth(f0, &heights, loops, &local) {
        return Some(Tool::Loft(l));
    }
    for k in 0..frames.len() - 1 {
        let (mut from, mut to, mut slack) = (Vec::new(), Vec::new(), 0.0f64);
        for (a, b) in loops[k].iter().zip(&loops[k + 1]) {
            let corners = a.segs.len() == b.segs.len();
            let (pa, pb, step) = if corners {
                (local(k, corner_points(a, PER_SEG)), local(k + 1, corner_points(b, PER_SEG)), PER_SEG)
            } else {
                slack = slack.max(0.1 * a.size().max(b.size()));
                (local(k, even_points(a)), local(k + 1, even_points(b)), 1)
            };
            let pb = paired(&pa, pb, step);
            from.push(pa);
            to.push(pb);
        }
        // Through three sections or more SolidCraft's loft is smooth, not ruled.
        if frames.len() > 2 {
            slack = slack.max(0.05 * loops[k].iter().chain(&loops[k + 1]).map(Loop::size).fold(0.0, f64::max));
        }
        spans.push(Span { from, to, slack });
    }
    Some(Tool::Loft(Lofted { frame: f0, heights, spans }))
}

/// A loft through three sections or more of as many corners each: SolidCraft's own walls ([`crate::skin`]),
/// cut in thin layers. `None`: it has two, or their corners aren't one to one.
fn smooth(frame: Frame, sections: &[f64], loops: &[Vec<Loop>], local: &dyn Fn(usize, Vec<P2>) -> Vec<P2>) -> Option<Lofted> {
    const LAYERS: usize = 48;
    const FINE: usize = 4;
    let [_, _, _, ..] = sections else { return None };
    if loops.iter().any(|l| l.len() != 1 || l[0].segs.len() != loops[0][0].segs.len()) {
        return None;
    }
    let mut points: Vec<Vec<P2>> = Vec::new();
    for (k, l) in loops.iter().enumerate() {
        let own = local(k, crate::skin::points(&l[0], FINE));
        points.push(match points.first() {
            Some(first) => paired(first, own, FINE * crate::skin::PER),
            None => own,
        });
    }
    let skin = crate::skin::Skin::new(sections, &points, &crate::skin::measured(&loops[0][0], FINE, 0))?;
    let (from, to) = (sections[0], sections[sections.len() - 1]);
    let heights: Vec<f64> = (0..=LAYERS).map(|i| from + (to - from) * i as f64 / LAYERS as f64).collect();
    let layers: Vec<Vec<P2>> = heights.iter().map(|&h| crate::skin::mixed(&points, &skin.at(h))).collect();
    // A layer's straight walls are off the curve by an eighth of its bend.
    let bend = layers.windows(3).flat_map(|w| (0..w[1].len()).map(move |i| (w[0][i][0] + w[2][i][0] - 2.0 * w[1][i][0]).hypot(w[0][i][1] + w[2][i][1] - 2.0 * w[1][i][1]))).fold(0.0, f64::max);
    let spans = layers.windows(2).map(|w| Span { from: vec![w[0].clone()], to: vec![w[1].clone()], slack: 0.125 * bend }).collect();
    Some(Lofted { frame, heights, spans })
}

impl Lofted {
    fn at(&self, p: V3, band: f64) -> Tri {
        let (q, w) = self.frame.local(p);
        let (first, last) = (self.heights[0], self.heights[self.heights.len() - 1]);
        let (lo, hi) = (first.min(last), first.max(last));
        if w < lo - band || w > hi + band {
            return Tri::Out;
        }
        let near_end = (w - lo).abs() <= band || (w - hi).abs() <= band;
        let w = w.clamp(lo, hi);
        let k = self.heights.windows(2).position(|h| w >= h[0].min(h[1]) && w <= h[0].max(h[1])).unwrap_or(0);
        let t = ((w - self.heights[k]) / (self.heights[k + 1] - self.heights[k])).clamp(0.0, 1.0);
        let span = &self.spans[k];
        let (mut inside, mut edge) = (false, f64::INFINITY);
        for (a, b) in span.from.iter().zip(&span.to) {
            let pts: Vec<P2> = a.iter().zip(b).map(|(u, v)| [u[0] + t * (v[0] - u[0]), u[1] + t * (v[1] - u[1])]).collect();
            let lp = Loop { segs: (0..pts.len()).map(|i| Seg::Line { a: pts[i], b: pts[(i + 1) % pts.len()] }).collect() };
            inside ^= lp.contains(q);
            edge = edge.min(lp.boundary_distance(q));
        }
        let margin = band + 4.0 * t * (1.0 - t) * span.slack;
        if edge <= margin || near_end && inside {
            return Tri::Unknown;
        }
        Tri::of(inside)
    }
}

/// `per` points along each segment, from its start: each corner is a multiple of `per` along.
pub(crate) fn corner_points(lp: &Loop, per: usize) -> Vec<P2> {
    let mut out = Vec::new();
    for s in &lp.segs {
        for i in 0..per {
            let f = i as f64 / per as f64;
            out.push(match s {
                Seg::Line { a, b } => [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])],
                Seg::Arc { c, r, a, .. } => {
                    let t = (a[1] - c[1]).atan2(a[0] - c[0]) + f * s.sweep();
                    [c[0] + r * t.cos(), c[1] + r * t.sin()]
                }
                Seg::Circle { c, r } => {
                    let t = f * std::f64::consts::TAU;
                    [c[0] + r * t.cos(), c[1] + r * t.sin()]
                }
            });
        }
    }
    out
}

/// [`EVEN`] points evenly spaced along the loop.
fn even_points(lp: &Loop) -> Vec<P2> {
    let fine = corner_points(lp, 64);
    let n = fine.len();
    let seg = |i: usize| (fine[i], fine[(i + 1) % n]);
    let lens: Vec<f64> = (0..n).map(|i| {
        let (a, b) = seg(i);
        (b[0] - a[0]).hypot(b[1] - a[1])
    }).collect();
    let total: f64 = lens.iter().sum();
    let (mut out, mut i, mut before) = (Vec::with_capacity(EVEN), 0, 0.0);
    for j in 0..EVEN {
        let at = total * j as f64 / EVEN as f64;
        while i + 1 < n && before + lens[i] < at {
            before += lens[i];
            i += 1;
        }
        let (a, b) = seg(i);
        let f = if lens[i] > 0.0 { ((at - before) / lens[i]).clamp(0.0, 1.0) } else { 0.0 };
        out.push([a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])]);
    }
    out
}

/// The points counter-clockwise, still starting at the first (so corners stay at their steps).
fn ccw(mut pts: Vec<P2>) -> Vec<P2> {
    let n = pts.len();
    let area: f64 = (0..n).map(|i| pts[i][0] * pts[(i + 1) % n][1] - pts[(i + 1) % n][0] * pts[i][1]).sum();
    if area < 0.0 && n > 1 {
        pts[1..].reverse();
    }
    pts
}

/// `b` turned round (by a multiple of `step` points) to pair best with `a`: the least sum of
/// squared distances, each loop about its own centre.
pub(crate) fn paired(a: &[P2], b: Vec<P2>, step: usize) -> Vec<P2> {
    let n = a.len();
    if n == 0 || b.len() != n {
        return b;
    }
    let centre = |pts: &[P2]| pts.iter().fold([0.0, 0.0], |c, q| [c[0] + q[0] / n as f64, c[1] + q[1] / n as f64]);
    let (ca, cb) = (centre(a), centre(&b));
    let cost = |s: usize| -> f64 {
        (0..n).map(|i| {
            let (u, v) = (a[i], b[(i + s) % n]);
            ((u[0] - ca[0]) - (v[0] - cb[0])).powi(2) + ((u[1] - ca[1]) - (v[1] - cb[1])).powi(2)
        }).sum()
    };
    let best = (0..n).step_by(step.max(1)).min_by(|x, y| cost(*x).total_cmp(&cost(*y))).unwrap_or(0);
    (0..n).map(|i| b[(i + best) % n]).collect()
}

pub(crate) fn to_loop(curves: &[Curve]) -> Loop {
    Loop {
        segs: curves
            .iter()
            .map(|c| match c {
                Curve::Line([a, b]) => Seg::Line { a: *a, b: *b },
                Curve::Arc { center, radius, start, end, ccw } => Seg::Arc { c: *center, r: *radius, a: *start, b: *end, ccw: *ccw },
                Curve::Circle { center, radius } => Seg::Circle { c: *center, r: *radius },
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Copies, Extent, Hole, Sketch, WorldPlane};

    fn rect(w: f64, h: f64) -> Vec<Curve> {
        let p = [[-w / 2.0, -h / 2.0], [w / 2.0, -h / 2.0], [w / 2.0, h / 2.0], [-w / 2.0, h / 2.0]];
        (0..4).map(|i| Curve::Line([p[i], p[(i + 1) % 4]])).collect()
    }

    #[test]
    fn a_points_answer_names_the_feature_that_made_it() {
        let block = |id: &str, w: f64, d: f64, operation| Feature {
            id: id.into(),
            name: None,
            after: Vec::new(),
            op: Op::Extrude {
                sketch: Sketch { name: None, plane: Plane::World { world: WorldPlane::XY, offset: Size::Number(0.0) }, face: None, loops: vec![rect(w, w)], dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, group: false, ellipse: None, free: Vec::new(), regions: Vec::new() },
                extent: Extent { distance: Some(Size::Number(d)), ..Extent::default() },
                operation,
            },
            explains: None,
            confidence: 1.0,
        };
        let program = Program { features: vec![block("Base", 20.0, 5.0, Operation::New), block("Boss", 10.0, 9.0, Operation::Join), block("Pocket", 4.0, 7.0, Operation::Cut)], ..Program::new("Test") };
        let at = |p: V3| crate::sample::Point { p, inside: true, band: crate::sample::Band::Volume, weight: 1.0 };
        let got = expected(&program, &[at([8.0, 0.0, 2.0]), at([4.0, 0.0, 8.0]), at([4.0, 0.0, 2.0]), at([1.0, 0.0, 2.0]), at([1.0, 0.0, 8.0]), at([30.0, 0.0, 2.0])], 0.05).expect("a tester");
        // In the base alone; in the boss above it; in both; in the pocket; over it; in nothing.
        assert_eq!(got, vec![(Tri::In, Some(0)), (Tri::In, Some(1)), (Tri::In, Some(0)), (Tri::Out, Some(2)), (Tri::In, Some(1)), (Tri::Out, None)]);
    }

    fn feat(id: &str, op: Op) -> Feature {
        Feature { id: id.into(), name: None, after: Vec::new(), op, explains: None, confidence: 1.0 }
    }

    fn plate() -> Program {
        let mut p = Program::new("Plate");
        let sk = Sketch::new(Plane::World { world: WorldPlane::XY, offset: 0.0.into() }, vec![rect(40.0, 20.0)]);
        p.features.push(feat("Base", Op::Extrude { sketch: sk, extent: Extent { distance: Some(5.0.into()), ..Default::default() }, operation: Operation::New }));
        p
    }

    #[test]
    fn a_blend_on_an_edge_the_body_lacks_hides_nothing() {
        use crate::program::{Chamfer, Explains, Fillet};
        // The plate goes up to z 5. An edge up its corner is there; one up another goes on
        // over it, one is inside it, and one lies on its flat side.
        let edges = [[[5.0, 10.0, 0.5], [5.0, 10.0, 4.5]], [[20.0, 10.0, 0.0], [20.0, 10.0, 5.0]], [[-20.0, 10.0, 0.0], [-20.0, 10.0, 40.0]], [[0.0, 0.0, 1.0], [0.0, 0.0, 4.0]]];
        for chamfer in [false, true] {
            let mut p = plate();
            let refs = edges.iter().map(|e| EdgeRef::SharpEdge(*e)).collect();
            let op = if chamfer { Op::Chamfer(Chamfer { edges: refs, distance: 1.0.into(), distance2: None, angle: None, tangent_chain: false }) } else { Op::Fillet(Fillet { tangent_chain: false, ..Fillet::new(refs, 1.0.into()) }) };
            let mut f = feat("Blend 1", op);
            f.explains = Some(Explains { faces: Vec::new(), area_mm2: 0.0, sharp_edges: edges.iter().map(|e| e.to_vec()).collect() });
            p.features.push(f);
            let t = Tester::new(&p, 0.025).expect("a tester");
            assert_eq!(t.classify([19.9, 9.9, 2.5]), Tri::Unknown);
            assert_eq!(t.classify([-19.9, 9.9, 2.0]), Tri::Unknown);
            assert_eq!(t.classify([-19.9, 9.9, 25.0]), Tri::Out);
            assert_eq!(t.classify([0.0, 0.0, 2.5]), Tri::In);
            assert_eq!(t.classify([5.0, 9.5, 2.5]), Tri::In);
            assert_eq!(t.classify([5.0, 10.5, 2.5]), Tri::Out);
        }
    }

    #[test]
    fn the_middle_of_a_long_chord_is_put_on_its_arc() {
        let at = |k: usize| {
            let a = std::f64::consts::TAU * (k % 36) as f64 / 36.0;
            [30.0 * a.cos(), 35.0, 30.0 * a.sin()]
        };
        let mut ring: Vec<V3> = (0..=36).map(at).collect();
        let off = |line: &[V3], j: usize| {
            let m = geom::add(geom::scale(geom::add(line[j], line[j + 1]), 0.5), sag(line, j));
            (30.0 - m[0].hypot(m[2])).abs()
        };
        assert!([0, 17, 35].iter().all(|&j| off(&ring, j) < 1e-3));
        // An open arc's end has one neighbour, and a straight edge that runs on into it stays straight.
        ring.truncate(5);
        assert!(off(&ring, 3) < 1e-3);
        ring[0] = [30.0, 35.0, -40.0];
        assert_eq!(sag(&ring, 0), [0.0; 3]);
    }

    #[test]
    fn a_hollow_round_on_an_outer_edge_hides_nothing() {
        use crate::program::{Explains, Fillet};
        // The plate's outer edge, up its corner: a round that takes the corner away is there, one
        // that would fill a hollow corner is not.
        let edge = [[20.0, 10.0, 0.0], [20.0, 10.0, 5.0]];
        for (hollow, answer) in [(vec![], Tri::Unknown), (vec![false], Tri::Unknown), (vec![true], Tri::In)] {
            let mut p = plate();
            let mut f = feat("Round", Op::Fillet(Fillet { hollow, ..Fillet::new(vec![EdgeRef::SharpEdge(edge)], 1.0.into()) }));
            f.explains = Some(Explains { faces: Vec::new(), area_mm2: 0.0, sharp_edges: vec![edge.to_vec()] });
            p.features.push(f);
            assert_eq!(Tester::new(&p, 0.025).expect("a tester").classify([19.9, 9.9, 2.5]), answer);
        }
    }

    #[test]
    fn a_round_larger_than_the_part_still_hides_its_edge() {
        // Half its radius reaches past the whole plate.
        let mut p = plate();
        p.features.push(feat("Round", Op::Fillet(crate::program::Fillet::new(vec![EdgeRef::SharpEdge([[20.0, 10.0, 0.0], [20.0, 10.0, 5.0]])], 100.0.into()))));
        assert_eq!(Tester::new(&p, 0.025).expect("a tester").classify([0.0, 0.0, 2.5]), Tri::Unknown);
    }

    #[test]
    fn expressions_take_names_signs_and_units() {
        let v: HashMap<&str, f64> = [("w", 10.0), ("a", 3.0)].into_iter().collect();
        assert_eq!(expression("-a", &v), Ok(-3.0));
        assert_eq!(expression("w / 5 + 1 mm", &v), Ok(3.0));
        assert_eq!(expression("(w - a) * 2", &v), Ok(14.0));
        assert_eq!(expression("30 deg", &v), Ok(30.0));
        assert!((expression("min(w, a * 2) / 2 / tan(45 deg)", &v).unwrap() - 3.0).abs() < 1e-9);
        assert!(expression("min(w, a", &v).is_err());
        assert!(expression("q", &v).is_err());
    }

    #[test]
    fn an_extrude_holds_what_it_should() {
        let t = Tester::new(&plate(), 0.01).unwrap();
        assert_eq!(t.classify([0.0, 0.0, 2.5]), Tri::In);
        assert_eq!(t.classify([19.0, 9.0, 4.0]), Tri::In);
        assert_eq!(t.classify([21.0, 0.0, 2.5]), Tri::Out);
        assert_eq!(t.classify([0.0, 0.0, 5.5]), Tri::Out);
        assert_eq!(t.classify([20.0, 0.0, 2.5]), Tri::Unknown, "on the wall");
    }

    #[test]
    fn a_steep_drafts_wedge_is_only_where_its_face_is() {
        // The plate's front wall drafted 45° from its foot, narrowing upwards.
        let mut p = plate();
        let draft = crate::program::Drafted { faces: vec![[0.0, -10.0, 2.5]], angle: 45.0.into(), origin: [0.0; 3], normal: [0.0, 0.0, 1.0] };
        p.features.push(feat("Draft", Op::Draft(draft)));
        let t = Tester::new(&p, 0.01).unwrap();
        // Between the wall and where the draft takes it (y -7.5 at this height): not placed.
        assert_eq!(t.classify([0.0, -9.0, 2.5]), Tri::Unknown);
        assert_eq!(t.classify([0.0, 0.0, 2.5]), Tri::In);
        // Along the wall's plane past the plate's end the draft moves nothing.
        assert_eq!(t.classify([30.0, -9.0, 2.5]), Tri::Out);
    }

    #[test]
    fn a_slanted_walls_normal_is_found_exactly() {
        // A wedge's slanted wall, from (30, 0) to (0, 10): its normal (1, 3) / √10.
        let mut p = Program::new("Wedge");
        let tri = vec![Curve::Line([[0.0, 0.0], [30.0, 0.0]]), Curve::Line([[30.0, 0.0], [0.0, 10.0]]), Curve::Line([[0.0, 10.0], [0.0, 0.0]])];
        let sk = Sketch::new(Plane::World { world: WorldPlane::XY, offset: 0.0.into() }, vec![tri]);
        p.features.push(feat("Base", Op::Extrude { sketch: sk, extent: Extent { distance: Some(5.0.into()), ..Default::default() }, operation: Operation::New }));
        let t = Tester::new(&p, 0.01).unwrap();
        let n = t.plane_normal_at([15.0, 5.0, 2.5]);
        let want = [1.0 / 10f64.sqrt(), 3.0 / 10f64.sqrt(), 0.0];
        assert!(geom::norm(geom::sub(n, want)) < 1e-6, "{n:?}");
        assert!(geom::norm(geom::sub(t.normal_at([15.0, 5.0, 2.5]), want)) > 1e-3, "the coarse normal is off");
    }

    #[test]
    fn holes_and_their_pattern_cut() {
        let mut p = plate();
        let hole = Hole {
            at: vec![[-15.0, 0.0, 5.0]],
            direction: Some([0.0, 0.0, -1.0]),
            diameter: 4.0.into(),
            depth: None,
            counterbore: None,
            countersink: None,
            tip_angle: None, circle: None, spacing: None,
            pattern: Some(Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: 15.0.into(), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() }),
            plane: None,
            face: None,
        };
        p.features.push(feat("Holes", Op::Hole(hole)));
        let t = Tester::new(&p, 0.01).unwrap();
        for x in [-15.0, 0.0, 15.0] {
            assert_eq!(t.classify([x, 0.0, 2.5]), Tri::Out, "hole at {x}");
            assert_eq!(t.classify([x + 3.0, 0.0, 2.5]), Tri::In);
        }
    }

    #[test]
    fn a_grid_leaves_out_the_places_it_skips() {
        let size = |s: &Size| if let Size::Number(v) = s { Ok(*v) } else { Err(String::new()) };
        let grid = |centred: bool, skip: Vec<u32>| Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: 10.0.into(), dir2: Some([0.0, 1.0, 0.0]), count2: Some(5), spacing2: Some(7.0.into()), counted: [None, None], centred, skip };
        let at = |p: &Pattern| -> Vec<[f64; 2]> { pattern_maps(p, &size).unwrap().iter().map(|m| if let Map::Shift(v) = m { [v[0], v[1]] } else { panic!() }).collect() };
        // As SolidCraft 0.75.0 numbers them: up the second direction first, and from the middle by turns.
        assert_eq!(at(&grid(false, Vec::new()))[..2], [[0.0, 7.0], [0.0, 14.0]]);
        assert_eq!((at(&grid(false, vec![2])).len(), at(&grid(false, vec![2]))[0]), (13, [0.0, 14.0]));
        assert_eq!(at(&grid(true, vec![4]))[..4], [[0.0, 7.0], [0.0, -7.0], [0.0, -14.0], [10.0, 0.0]]);
    }

    #[test]
    fn a_revolve_and_a_circular_pattern_of_a_boss() {
        let mut p = Program::new("Disc");
        // A disc of radius 20 and height 4, revolved about Z from a sketch on XZ.
        let sk = Sketch::new(Plane::Frame { origin: [0.0; 3], x_dir: [1.0, 0.0, 0.0], y_dir: [0.0, 0.0, 1.0] }, vec![vec![
            Curve::Line([[0.0, 0.0], [20.0, 0.0]]),
            Curve::Line([[20.0, 0.0], [20.0, 4.0]]),
            Curve::Line([[20.0, 4.0], [0.0, 4.0]]),
            Curve::Line([[0.0, 4.0], [0.0, 0.0]]),
        ]]);
        p.features.push(feat("Base", Op::Revolve { sketch: sk, axis: Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] }, angle: None, symmetric: false, operation: Operation::New }));
        // A boss at x = 15 on top, patterned four times round Z.
        let boss = Sketch::new(Plane::World { world: WorldPlane::XY, offset: 4.0.into() }, vec![vec![Curve::Circle { center: [15.0, 0.0], radius: 2.0 }]]);
        p.features.push(feat("Boss", Op::Extrude { sketch: boss, extent: Extent { distance: Some(3.0.into()), ..Default::default() }, operation: Operation::Join }));
        p.features.push(feat("Bosses", Op::Pattern(Copies { features: vec!["Boss".into()], pattern: Pattern::Circular { axis: Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] }, count: 4, angle: None, counted: None } })));
        let t = Tester::new(&p, 0.01).unwrap();
        assert_eq!(t.classify([10.0, 10.0, 2.0]), Tri::In);
        assert_eq!(t.classify([25.0, 0.0, 2.0]), Tri::Out);
        for q in [[15.0, 0.0, 5.0], [0.0, 15.0, 5.0], [-15.0, 0.0, 5.0], [0.0, -15.0, 5.0]] {
            assert_eq!(t.classify(q), Tri::In, "boss at {q:?}");
        }
        assert_eq!(t.classify([10.6, 10.6, 5.0]), Tri::Out, "between bosses");
    }

    #[test]
    fn a_round_hides_only_what_it_can_reach() {
        // A corner's upright edge of the plate.
        let p = plate();
        let corner = [[20.0, 10.0, 0.0], [20.0, 10.0, 5.0]];
        let rounded = |edge: [V3; 2], r: f64| {
            let mut q = p.clone();
            q.features.push(feat("Round", Op::Fillet(crate::program::Fillet::new(vec![EdgeRef::SharpEdge(edge)], r.into()))));
            q
        };
        let at = |q: &Program, x: V3| Tester::new(q, 0.01).unwrap().classify(x);
        assert_eq!(at(&rounded(corner, 4.0), [19.0, 9.0, 2.0]), Tri::Unknown, "in the round's reach");
        assert_eq!(at(&rounded(corner, 4.0), [-10.0, 0.0, 2.0]), Tri::In, "past it");
        // A round of 8 inside the corner of an L of walls 1 thick: a circle of half its radius
        // leaves the walls, and read a corner sharper than the walls' right angle.
        let mut l = p.clone();
        let c = [[-19.0, -9.0], [30.0, -9.0], [30.0, 20.0], [-19.0, 20.0]];
        let inside = Sketch::new(Plane::World { world: WorldPlane::XY, offset: 0.0.into() }, vec![(0..4).map(|k| Curve::Line([c[k], c[(k + 1) % 4]])).collect()]);
        l.features.push(feat("Inside", Op::Extrude { sketch: inside, extent: Extent { distance: Some(5.0.into()), ..Default::default() }, operation: Operation::Cut }));
        l.features.push(feat("Round", Op::Fillet(crate::program::Fillet::new(vec![EdgeRef::SharpEdge([[-19.0, -9.0, 0.0], [-19.0, -9.0, 5.0]])], 8.0.into()))));
        assert_eq!(at(&l, [-9.0, -9.5, 2.0]), Tri::In, "past the round");
        assert_eq!(at(&l, [-15.0, -9.5, 2.0]), Tri::Unknown, "in its reach");
    }

    #[test]
    fn near_a_point_the_steps_that_matter_answer_as_the_whole_body() {
        // The plate with a tapered boss in a row of three, an oblong cut through it and a hole.
        let mut p = plate();
        let on = |offset: f64, loops| Sketch::new(Plane::World { world: WorldPlane::XY, offset: offset.into() }, loops);
        let boss = Extent { distance: Some(4.0.into()), taper: Some((-10.0).into()), ..Default::default() };
        p.features.push(feat("Boss", Op::Extrude { sketch: on(5.0, vec![rect(6.0, 6.0)]), extent: boss, operation: Operation::Join }));
        p.features.push(feat("Bosses", Op::Pattern(Copies { features: vec!["Boss".into()], pattern: Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: 8.0.into(), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() } })));
        p.features.push(feat("Cut", Op::Extrude { sketch: on(-1.0, vec![vec![Curve::Circle { center: [8.0, 3.0], radius: 3.0 }]]), extent: Extent { distance: Some(8.0.into()), ..Default::default() }, operation: Operation::Cut }));
        let t = Tester::new(&p, 0.05).unwrap();
        let upto = t.steps.len();
        let mut seen = [0; 3];
        for i in 0..4000_u32 {
            // Spread over the part and a little past it, each asked from a ball it lies in.
            let u = |k: f64| (f64::from(i) * k).fract();
            let m = [-22.0 + 46.0 * u(0.618_034), -12.0 + 24.0 * u(0.754_878), -2.0 + 13.0 * u(0.569_840)];
            let rho = [0.2, 1.5, 6.0][i as usize % 3];
            let q = geom::add(m, geom::scale([u(0.414_214) - 0.5, u(0.732_051) - 0.5, u(0.236_068) - 0.5], rho));
            let whole = t.at_with(q, upto, true);
            assert_eq!(t.at_near(&t.near(m, rho), q), whole, "{q:?} from {m:?}");
            seen[match whole { Tri::In => 0, Tri::Out => 1, Tri::Unknown => 2 }] += 1;
        }
        assert!(seen.iter().all(|n| *n > 50), "{seen:?}");
        // Far from every face no step is left.
        assert!(t.near([-15.0, 0.0, 2.5], 1.0).steps.is_empty());
    }

    #[test]
    fn a_tree_that_is_hidden_is_not_ranked() {
        // A round far bigger than the plate leaves every point unknown; a small one doesn't.
        let point = |x: f64, y: f64| crate::sample::Point { p: [x, y, 2.0], inside: true, band: crate::sample::Band::Volume, weight: 1.0 };
        let pts: Vec<_> = (0..20).flat_map(|i| (0..10).map(move |j| point(f64::from(i) * 1.7 - 16.0, f64::from(j) * 1.9 - 9.0))).collect();
        let off = |r: f64| {
            let mut q = plate();
            q.features.push(feat("Round", Op::Fillet(crate::program::Fillet::new(vec![EdgeRef::SharpEdge([[20.0, 10.0, 0.0], [20.0, 10.0, 5.0]])], r.into()))));
            super::off(&q, &pts, 1000.0, 0.02, &mut Prefixes::default())
        };
        assert!(off(4.0).is_finite() && off(45.0).is_infinite());
    }

    #[test]
    fn a_shell_hollows_and_keeps_its_walls() {
        let mut p = plate();
        p.features.push(feat("Shell", Op::Shell(crate::program::Shelled { faces: vec![[0.0, 0.0, 5.0]], thickness: 1.0.into() })));
        let t = Tester::new(&p, 0.01).unwrap();
        assert_eq!(t.classify([0.0, 0.0, 2.5]), Tri::Out, "hollow");
        assert_eq!(t.classify([0.0, 0.0, 0.5]), Tri::In, "floor");
        assert_eq!(t.classify([19.5, 0.0, 2.5]), Tri::In, "side wall");
        assert_eq!(t.classify([0.0, 0.0, 4.5]), Tri::Out, "under the opening");
    }

    #[test]
    fn a_shells_wall_is_thicker_where_two_faces_meet_in_an_inner_corner() {
        // An L: 20 x 20 with the corner beyond (0, 0) cut away, 10 high, shelled 2 thick. The inner
        // corner's wall reaches (-2, -2), 2.83 from the corner.
        let corners = [[-10.0, -10.0], [10.0, -10.0], [10.0, 0.0], [0.0, 0.0], [0.0, 10.0], [-10.0, 10.0]];
        let mut p = plate();
        let Op::Extrude { sketch, extent, .. } = &mut p.features[0].op else { panic!("an extrude") };
        sketch.loops = vec![(0..6).map(|i| Curve::Line([corners[i], corners[(i + 1) % 6]])).collect()];
        extent.distance = Some(10.0.into());
        p.features.truncate(1);
        p.features.push(feat("Shell", Op::Shell(crate::program::Shelled { faces: vec![[-5.0, -5.0, 10.0]], thickness: 2.0.into() })));
        let rough = Tester::new(&p, 0.01).unwrap();
        let t = Tester::new(&p, 0.01).unwrap().with_corners();
        let (corner, wall, hollow) = ([-1.8, -1.8, 6.0], [-1.0, 5.0, 6.0], [-5.0, -5.0, 6.0]);
        assert_eq!((rough.classify(corner), t.classify(corner)), (Tri::Out, Tri::Unknown));
        for t in [rough, t] {
            assert_eq!((t.classify(wall), t.classify(hollow)), (Tri::In, Tri::Out));
            // Just under the opening, away from the walls.
            assert_eq!(t.classify([-5.0, -5.0, 9.9]), Tri::Out);
        }
    }

    #[test]
    fn a_slanted_opening_makes_no_wall() {
        // A bar 40 long and 20 square, its axis leaning 40 degrees, open at the far end.
        let (sin, cos) = 40f64.to_radians().sin_cos();
        let mut p = plate();
        let Op::Extrude { sketch, extent, .. } = &mut p.features[0].op else { panic!("an extrude") };
        sketch.plane = Plane::Frame { origin: [0.0; 3], x_dir: [0.0, 1.0, 0.0], y_dir: [-cos, 0.0, sin] };
        sketch.loops = vec![rect(20.0, 20.0)];
        extent.distance = Some(40.0.into());
        p.features.truncate(1);
        // Along the bar by `t`, and across it by `u`.
        let at = |t: f64, u: f64| [t * sin - u * cos, 0.0, t * cos + u * sin];
        p.features.push(feat("Shell", Op::Shell(crate::program::Shelled { faces: vec![at(40.0, 0.0)], thickness: 2.0.into() })));
        let t = Tester::new(&p, 0.01).unwrap();
        for (d, u) in [(38.7, 0.0), (38.7, 5.0), (38.7, -5.0), (20.0, 5.0)] {
            assert_eq!(t.classify(at(d, u)), Tri::Out, "{d} along, {u} across");
        }
        assert_eq!((t.classify(at(39.9, 9.0)), t.classify(at(1.0, 0.0))), (Tri::In, Tri::In));
        // Close under the opening, where some rays leave through it at a shallow angle.
        assert_ne!(t.classify(at(39.87, 3.0)), Tri::In);
    }

    #[test]
    fn trees_that_begin_alike_score_the_same_from_the_answers_kept() {
        let mesh = crate::mesh::Mesh::weld(&crate::mesh::tests::box_soup([-20.0, -10.0, 0.0], [20.0, 10.0, 5.0]), 1e-9);
        let (pts, volume) = (crate::sample::points(&mesh, 0.05, 300, 200, 1e7), mesh.stats().volume.abs());
        let hole = |x: f64| Hole { at: vec![[x, 0.0, 5.0]], direction: Some([0.0, 0.0, -1.0]), diameter: 4.0.into(), depth: None, counterbore: None, countersink: None, tip_angle: None, circle: None, spacing: None, pattern: None, plane: None, face: None };
        let shelled = || {
            let mut p = plate();
            p.features.push(feat("Shell", Op::Shell(crate::program::Shelled { faces: vec![[0.0, 0.0, 5.0]], thickness: 1.0.into() })));
            p
        };
        let with_hole = |x: f64| {
            let mut p = shelled();
            p.features.push(feat("Hole", Op::Hole(hole(x))));
            p
        };
        let mut prefixes = Prefixes::default();
        // Three steps kept, then one more for the second hole; the shell alone is a prefix kept.
        for (program, kept) in [(with_hole(-10.0), 3), (with_hole(10.0), 4), (shelled(), 4), (plate(), 4)] {
            let fresh = score_at(&program, &pts, volume, 0.05).unwrap();
            let reused = score_with(&program, &pts, volume, 0.05, &mut prefixes).unwrap();
            assert_eq!(fresh, reused);
            assert_eq!(prefixes.kept.len(), kept);
        }
    }

    fn loft(sections: Vec<(f64, Vec<Curve>)>) -> Program {
        let mut p = Program::new("Loft");
        let sections = sections.into_iter().map(|(z, c)| Sketch::new(Plane::World { world: WorldPlane::XY, offset: z.into() }, vec![c])).collect();
        p.features.push(feat("Loft", Op::Loft(crate::program::Lofted { sections, operation: Operation::New })));
        p
    }

    fn circle(r: f64) -> Vec<Curve> {
        vec![Curve::Circle { center: [0.0, 0.0], radius: r }]
    }

    #[test]
    fn a_loft_between_two_circles_is_a_cone() {
        // Radius 10 at z = 0 to 5 at z = 20: 7.5 halfway.
        let t = Tester::new(&loft(vec![(0.0, circle(10.0)), (20.0, circle(5.0))]), 0.01).unwrap();
        assert_eq!(t.classify([0.0, 0.0, 10.0]), Tri::In);
        assert_eq!(t.classify([0.0, 7.4, 10.0]), Tri::In);
        assert_eq!(t.classify([-7.6, 0.0, 10.0]), Tri::Out);
        assert_eq!(t.classify([7.5, 0.0, 10.0]), Tri::Unknown, "on the wall");
        assert_eq!(t.classify([0.0, 0.0, 20.5]), Tri::Out, "past the top");
        assert_eq!(t.classify([9.0, 0.0, 1.0]), Tri::In);
    }

    #[test]
    fn a_loft_between_squares_pairs_their_corners() {
        // A square 20 wide at z = 0 to one 10 wide at z = 20, the second drawn clockwise from
        // another corner: 15 wide halfway, corners and all.
        let mut top = rect(10.0, 10.0);
        top.rotate_left(2);
        let top: Vec<Curve> = top.iter().rev().map(|c| match c { Curve::Line([a, b]) => Curve::Line([*b, *a]), c => c.clone() }).collect();
        let t = Tester::new(&loft(vec![(0.0, rect(20.0, 20.0)), (20.0, top)]), 0.01).unwrap();
        assert_eq!(t.classify([7.4, 7.4, 10.0]), Tri::In, "in the corner");
        assert_eq!(t.classify([7.6, 0.0, 10.0]), Tri::Out);
        assert_eq!(t.classify([-7.5, 3.0, 10.0]), Tri::Unknown, "on the wall");
    }

    #[test]
    fn a_loft_the_tester_cant_pair_is_known_only_away_from_its_walls() {
        // A square 20 wide to a circle of radius 6: the walls are unknown within 10% of the size.
        let t = Tester::new(&loft(vec![(0.0, rect(20.0, 20.0)), (30.0, circle(6.0))]), 0.01).unwrap();
        assert_eq!(t.classify([0.0, 0.0, 15.0]), Tri::In);
        assert_eq!(t.classify([12.0, 0.0, 15.0]), Tri::Out);
        assert_eq!(t.classify([8.0, 0.0, 15.0]), Tri::Unknown);
        // Sections on planes that aren't parallel: unknown within their box, out past it.
        let mut p = loft(vec![(0.0, circle(10.0)), (20.0, circle(5.0))]);
        let Op::Loft(l) = &mut p.features[0].op else { unreachable!() };
        l.sections[1].plane = Plane::Frame { origin: [0.0, 0.0, 20.0], x_dir: [1.0, 0.0, 0.0], y_dir: [0.0, 0.6, 0.8] };
        let t = Tester::new(&p, 0.01).unwrap();
        assert_eq!(t.classify([0.0, 0.0, 10.0]), Tri::Unknown);
        assert_eq!(t.classify([0.0, 0.0, 40.0]), Tri::Out);
    }

    #[test]
    fn a_threads_own_groove_winds_up_its_axis() {
        // A square groove 1 mm wide in a 10 mm shaft, 2 mm up each turn, from x round 3 turns.
        let shaft = r#"{"schema": "stl-rebuild.program/1", "units": "mm", "body_name": "Rod", "parameters": [], "features": [
            {"id": "Base", "kind": "extrude", "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"circle": {"center": [0, 0], "radius": 5}}]]}, "extent": {"distance": 10, "direction": "positive"}, "operation": "new"},
            {"id": "Thread 1", "kind": "thread", "face": [5, 0, 5], "from": [0, 0, 0], "dir": [0, 0, 1], "length": 6, "size": "M10x2", "diameter": 10, "pitch": 2, LEFT "groove": {"turns": 3, "sketch":
                {"plane": {"origin": [0, 0, 2], "x_dir": [1, 0, 0], "y_dir": [0, 0, 1]}, "loops": [[{"line": [[4, -0.5], [6, -0.5]]}, {"line": [[6, -0.5], [6, 0.5]]}, {"line": [[6, 0.5], [4, 0.5]]}, {"line": [[4, 0.5], [4, -0.5]]}]]}}}]}"#;
        for (left, side) in [(false, 1.0), (true, -1.0)] {
            let p = Program::from_json(&shaft.replace("LEFT", if left { "\"left\": true," } else { "" })).expect("a Program");
            assert!(p.check().is_ok(), "{:?}", p.check());
            let t = Tester::new(&p, 0.01).expect("a tester");
            // A quarter turn on, the groove is half a millimetre up; it ends after three turns.
            for (at, want) in [([0.0, 4.5 * side, 2.5], Tri::Out), ([0.0, -4.5 * side, 3.5], Tri::Out), ([0.0, 4.5 * side, 3.5], Tri::In), ([0.0, -4.5 * side, 7.5], Tri::Out), ([0.0, 4.5 * side, 8.5], Tri::In), ([0.0, -4.5 * side, 1.5], Tri::In), ([3.0, 0.0, 2.0], Tri::In)] {
                assert_eq!(t.classify(at), want, "{at:?} left {left}");
            }
        }
    }

    #[test]
    fn a_sweep_goes_on_in_another_plane() {
        // The bent rod (from (0, 0, 0) up to (35, 0, 35)), then a bend towards +Y and a leg.
        let bar = |section: &str| {
            let mut p: serde_json::Value = serde_json::from_str(crate::program::BENT_ROD).unwrap();
            let f = &mut p["features"][0];
            f["then"] = serde_json::json!([{"plane": {"origin": [35, 0, 35], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]},
                "curves": [{"arc": {"center": [0, 10], "radius": 10, "start": [0, 0], "end": [10, 10], "ccw": true}}, {"line": [[10, 10], [10, 30]]}]}]);
            f["sketch"]["loops"] = serde_json::from_str(section).unwrap();
            f["sketch"]["dimensions"] = serde_json::json!([]);
            Program::from_json(&p.to_string()).unwrap()
        };
        let rod = bar(r#"[[{"circle": {"center": [0, 0], "radius": 4}}]]"#);
        assert_eq!(rod.check(), Ok(()));
        let t = Tester::new(&rod, 0.01).unwrap();
        for (q, want) in [([35.0, 0.0, 35.0], Tri::In), ([42.071, 2.929, 35.0], Tri::In), ([45.0, 20.0, 38.5], Tri::In), ([45.0, 20.0, 39.5], Tri::Out), ([45.0, 41.0, 35.0], Tri::Out), ([45.0, 0.0, 35.0], Tri::Out)] {
            assert_eq!(t.classify(q), want, "{q:?}");
        }
        // A flat bar, 6 across the first plane and 2 along it: seen along the last leg it lies in the
        // second plane.
        let flat = bar(r#"[[{"line": [[-1, -3], [1, -3]]}, {"line": [[1, -3], [1, 3]]}, {"line": [[1, 3], [-1, 3]]}, {"line": [[-1, 3], [-1, -3]]}]]"#);
        let t = Tester::new(&flat, 0.01).unwrap();
        let wide = |a: V3, b: V3| (t.classify(a), t.classify(b));
        let (first, last) = (wide([2.5, 0.0, 10.0], [0.0, 2.5, 10.0]), wide([45.0, 20.0, 37.5], [47.5, 20.0, 35.0]));
        assert_ne!(first.0, first.1);
        assert_eq!(first, last);
        // Its second plane must go on where the first one ends.
        let mut broken = rod.clone();
        let Op::Sweep(sw) = &mut broken.features[0].op else { panic!() };
        sw.then[0].plane = crate::program::Plane::Frame { origin: [35.0, 0.0, 36.0], x_dir: [1.0, 0.0, 0.0], y_dir: [0.0, 1.0, 0.0] };
        assert!(Tester::new(&broken, 0.01).is_err());
    }

    #[test]
    fn a_sweep_holds_its_profile_along_the_whole_path() {
        let p = Program::from_json(crate::program::BENT_ROD).unwrap();
        let t = Tester::new(&p, 0.01).unwrap();
        let cases = [
            ([0.0, 0.0, 10.0], Tri::In, "first leg"),
            ([3.5, 0.0, 10.0], Tri::In, "first leg, near its side"),
            ([4.5, 0.0, 10.0], Tri::Out, "beside the first leg"),
            ([0.0, 4.5, 10.0], Tri::Out, "beside the first leg, off the path's plane"),
            ([0.0, 0.0, -0.5], Tri::Out, "before the start"),
            ([0.0, 0.0, 0.0], Tri::Unknown, "on the start's cap"),
            ([4.393, 0.0, 30.607], Tri::In, "the bend's middle"),
            ([4.393, 3.5, 30.607], Tri::In, "the bend, off the path's plane"),
            ([4.393, 4.5, 30.607], Tri::Out, "above the bend"),
            ([1.211, 0.0, 33.789], Tri::Out, "outside the bend"),
            ([7.929, 0.0, 27.071], Tri::Out, "inside the bend"),
            ([15.0, 0.0, 20.0], Tri::Out, "the bend's centre"),
            ([25.0, 0.0, 35.0], Tri::In, "last leg"),
            ([25.0, 0.0, 39.5], Tri::Out, "above the last leg"),
            ([36.0, 0.0, 35.0], Tri::Out, "past the end"),
        ];
        for (q, want, what) in cases {
            assert_eq!(t.classify(q), want, "{what} at {q:?}");
        }
        // On a 0.5 mm grid, every point it knows agrees with the rod worked out by hand: two legs
        // and a quarter torus.
        let rod = |[x, y, z]: V3| {
            let bend = ((x - 15.0).hypot(z - 20.0) - 15.0).powi(2) + y * y < 16.0 && x <= 15.0 && z >= 20.0;
            ((0.0..=20.0).contains(&z) && x * x + y * y < 16.0) || ((15.0..=35.0).contains(&x) && (z - 35.0).powi(2) + y * y < 16.0) || bend
        };
        let (mut known, mut wrong) = (0, 0);
        for i in 0..90 {
            for j in 0..18 {
                for k in 0..82 {
                    let q = [-5.0 + 0.5 * i as f64 + 0.25, -4.5 + 0.5 * j as f64 + 0.25, -1.0 + 0.5 * k as f64 + 0.25];
                    match t.classify(q) {
                        Tri::Unknown => {}
                        got => {
                            known += 1;
                            wrong += usize::from((got == Tri::In) != rod(q));
                        }
                    }
                }
            }
        }
        assert_eq!(wrong, 0, "of {known} points known");
        assert!(known > 131_000, "only {known} points known");
    }
}
