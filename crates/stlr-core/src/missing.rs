//! What a gap says (issue #160 part 2, decision 160-p2.1): the regions of one missing feature are
//! one, and its likely kind, size, place and the feature it sits on are told in plain words, or
//! that the plugin can't tell.

use crate::faces::{EdgeKind, FaceModel};
use crate::evaluate::Tri;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::program::Program;
use crate::surface::Surface;

/// Which way the model is off the STL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Off {
    Missing,
    Extra,
    Mixed,
    /// A face of no thickness that only the model has.
    Sheet,
}

/// One region of the STL to describe.
#[derive(Debug, Clone, Default)]
pub struct Spot {
    pub faces: Vec<u32>,
    /// Which way it is off, where the model was measured there.
    pub off: Option<Off>,
    /// The feature that was meant to make it and couldn't be built, or that made it wrong.
    pub feature: Option<String>,
    /// That feature is a cut that found nothing to take away: what is off beside it isn't its doing.
    pub idle: bool,
    pub lo: V3,
    pub hi: V3,
    pub area: f64,
}

/// One missing feature.
#[derive(Debug, Clone, PartialEq)]
pub struct Missing {
    /// The spots it takes in, the largest first.
    pub spots: Vec<usize>,
    pub faces: Vec<u32>,
    pub kind: &'static str,
    /// The feature whose faces it meets along the longest edge.
    pub on: Option<String>,
    pub text: String,
    /// Its shape's size in words; empty where that can't be told.
    size: String,
}

/// A region's faces share a direction or an axis within this (the cosine of 1°).
const ALONG: f64 = 0.99985;
/// The share of a region's area that has to fit a shape for it to be named.
const MOST: f64 = 0.9;
/// Two axes this near, in mm, are one.
const SAME_AXIS: f64 = 0.05;

/// A region this many times a refused feature's area, at most, is part of that feature.
const SCRAPS: f64 = 2.0;

/// A face as the shapes are read from it.
struct Side {
    face: u32,
    area: f64,
    /// Which way it faces, over its whole area, and its middle.
    normal: V3,
    middle: V3,
}

/// A shape's name and its size in words.
struct Shape {
    kind: &'static str,
    size: String,
    /// The way it opens or stands, when that is known.
    towards: Option<V3>,
}

/// Whether a group is of faces of no thickness.
fn sheets(spots: &[Spot], of: &[usize]) -> bool {
    of.iter().all(|&s| spots[s].off == Some(Off::Sheet))
}

/// The missing features `spots` belong to, the largest first.
pub fn describe(mesh: &Mesh, model: &FaceModel, program: &Program, spots: &[Spot]) -> Vec<Missing> {
    let mut out: Vec<(f64, Missing)> = groups(model, spots)
        .into_iter()
        .map(|mut of| {
            of.sort_by(|&a, &b| spots[b].area.total_cmp(&spots[a].area));
            let mut faces: Vec<u32> = of.iter().flat_map(|&s| spots[s].faces.iter().copied()).filter(|&f| (f as usize) < model.faces.len()).collect();
            faces.sort_unstable();
            faces.dedup();
            let shape = shape(mesh, model, &faces);
            let on = sits_on(model, program, &faces);
            let text = words(model, spots, &of, &faces, shape.as_ref(), on.as_deref());
            let (kind, size) = shape.map_or(("unknown", String::new()), |s| (s.kind, s.size));
            (of.iter().map(|&s| spots[s].area).sum(), Missing { kind: if sheets(spots, &of) { "sheet" } else { kind }, spots: of, faces, on, text, size })
        })
        .collect();
    out.sort_by(|a, b| b.0.total_cmp(&a.0));
    out.into_iter().map(|x| x.1).collect()
}

/// Two areas this near, as a share of the larger, are those of alike places. Copies in an STL differ
/// by their facets.
const ALIKE: f64 = 0.005;

/// The missing features of `found` that are alike, such as the copies of a pattern, each set by its
/// places in `found`, the largest first: of one kind and size, off the same way, on as many faces of
/// the same kinds and of one area. One that a feature was refused for has a name of its own.
pub fn alike(model: &FaceModel, spots: &[Spot], found: &[Missing]) -> Vec<Vec<usize>> {
    let area = |m: &Missing| m.spots.iter().map(|&s| spots[s].area).sum::<f64>();
    let surfaces = |m: &Missing| {
        let mut kinds: Vec<&str> = m.faces.iter().map(|&f| model.faces[f as usize].kind()).collect();
        kinds.sort_unstable();
        kinds
    };
    // The box of a part turned another way has a diagonal up to 1.73 times as long.
    let across = |m: &Missing| {
        let (lo, hi) = bounds(spots, &m.spots);
        geom::norm(geom::sub(hi, lo))
    };
    let same = |a: &Missing, b: &Missing| {
        let ((x, y), (d, e)) = ((area(a), area(b)), (across(a), across(b)));
        a.kind == b.kind && a.size == b.size && spots[a.spots[0]].off == spots[b.spots[0]].off && (x - y).abs() <= ALIKE * x.max(y) && d.max(e) <= 1.75 * d.min(e) && surfaces(a) == surfaces(b)
    };
    let mut sets: Vec<Vec<usize>> = Vec::new();
    for (i, m) in found.iter().enumerate().filter(|(_, m)| !m.spots.is_empty() && m.spots.iter().all(|&s| spots[s].feature.is_none())) {
        match sets.iter_mut().find(|set| same(&found[set[0]], m)) {
            Some(set) => set.push(i),
            None => sets.push(vec![i]),
        }
    }
    sets.retain(|set| set.len() > 1);
    sets
}

/// The most places of alike ones that a text names.
const NAMED: usize = 6;

/// What a missing feature that is one of the `set` of alike ones says after its own text: how many
/// there are, and where the others are.
pub fn others(spots: &[Spot], found: &[Missing], set: &[usize], this: usize) -> String {
    let at: Vec<String> = set.iter().filter(|&&i| i != this).map(|&i| format!("({})", middle(bounds(spots, &found[i].spots)))).collect();
    let more = at.len().saturating_sub(NAMED);
    let at = at[..at.len() - more].join(", ");
    format!("one of {} alike, the other{} around {at}{}", set.len(), if set.len() > 2 { "s" } else { "" }, if more > 0 { format!(" and {more} more") } else { String::new() })
}

/// The box round the spots `of`.
fn bounds(spots: &[Spot], of: &[usize]) -> (V3, V3) {
    of.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), &s| ([0, 1, 2].map(|i| lo[i].min(spots[s].lo[i])), [0, 1, 2].map(|i| hi[i].max(spots[s].hi[i]))))
}

/// The middle of a box, in words.
fn middle((lo, hi): (V3, V3)) -> String {
    [0, 1, 2].map(|i| mm_bare(0.5 * (lo[i] + hi[i]))).join(", ")
}

/// A shape that the Program has, and that a later feature of it undoes.
#[derive(Debug, Clone, PartialEq)]
pub struct Undone {
    /// The feature that has the shape.
    pub had: String,
    /// Those that take it away or fill it, the one with the most of it first.
    pub by: Vec<String>,
    /// Whether that holds for the whole place, not only for most of it.
    pub all: bool,
}

/// A bit of the STL's surface where the model is off, from [`undone`]'s side: a point just off the
/// surface, where the one has material and the other has none, the bit's area and its face.
pub struct Bit {
    pub at: V3,
    pub area: f64,
    pub face: Option<u32>,
}

/// Whether the Program has what is missing at `bits`, and which later features undo it: a cut takes
/// a lug away, or a boss fills a bore whose wall an earlier feature explains (decision 160-p4f.1).
/// Said only where it holds for most of the area, and never for a place that is off both ways.
pub fn undone(program: &Program, bits: &[Bit], off: Off, tolerance: f64) -> Option<Undone> {
    let missing = match off {
        Off::Missing => true,
        Off::Extra => false,
        Off::Mixed | Off::Sheet => return None,
    };
    let points: Vec<V3> = bits.iter().map(|b| b.at).collect();
    let changes = crate::evaluate::changes(program, &points, tolerance).ok()?;
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for (bit, changes) in bits.iter().zip(&changes) {
        let pair = match changes.as_slice() {
            [.., (had, Tri::In), (by, Tri::Out)] if missing => Some((*had, *by)),
            [.., (by, Tri::In)] if !missing => {
                let owner = bit.face.and_then(|f| program.features.iter().position(|x| x.explains.as_ref().is_some_and(|e| e.faces.contains(&f))));
                owner.filter(|had| had < by).map(|had| (had, *by))
            }
            _ => None,
        };
        let Some((had, by)) = pair else { continue };
        match pairs.iter_mut().find(|p| (p.1, p.2) == (had, by)) {
            Some(p) => p.0 += bit.area,
            None => pairs.push((bit.area, had, by)),
        }
    }
    let whole: f64 = bits.iter().map(|b| b.area).sum();
    let of = |had: usize| pairs.iter().filter(|p| p.1 == had).map(|p| p.0).sum::<f64>();
    let had = pairs.iter().map(|p| p.1).max_by(|a, b| of(*a).total_cmp(&of(*b)))?;
    if of(had) <= 0.5 * whole {
        return None;
    }
    let mut by: Vec<_> = pairs.iter().filter(|p| p.1 == had).collect();
    by.sort_by(|a, b| b.0.total_cmp(&a.0));
    let name = |k: usize| program.features[k].name.clone().unwrap_or_else(|| program.features[k].id.clone());
    Some(Undone { had: name(had), all: of(had) >= MOST * whole, by: by.into_iter().map(|p| name(p.2)).collect() })
}

impl Undone {
    /// In words, after a gap's own.
    pub fn text(&self, off: Off) -> String {
        let by = match self.by.as_slice() {
            [] => String::new(),
            [one] => one.clone(),
            [first @ .., last] => format!("{} and {last}", first.join(", ")),
        };
        let one = self.by.len() == 1;
        if off == Off::Missing {
            format!("the design has {} already, in {}, and {by} {} it away", if self.all { "it" } else { "most of it" }, self.had, if one { "cuts" } else { "cut" })
        } else {
            format!("{} leaves {} open, and {by} {} it", self.had, if self.all { "this" } else { "most of this" }, if one { "fills" } else { "fill" })
        }
    }
}

/// The spots of one feature together: those it was refused for, those whose faces meet, and round
/// ones about one axis that follow each other along it. A place too much is never joined to one
/// too little, nor a place to a cut that had nothing to take away.
fn groups(model: &FaceModel, spots: &[Spot]) -> Vec<Vec<usize>> {
    let meet = |a: &Spot, b: &Spot| model.edges.iter().any(|e| (a.faces.contains(&e.faces[0]) && b.faces.contains(&e.faces[1])) || (a.faces.contains(&e.faces[1]) && b.faces.contains(&e.faces[0])));
    let round = |s: &Spot| s.faces.iter().filter_map(|&f| model.faces.get(f as usize)).filter_map(|f| Some((axis_of(f.surface.as_ref()?)?, f.area))).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
    let follow = |a: &Spot, b: &Spot| {
        let (Some(x), Some(y)) = (round(a), round(b)) else { return false };
        let size = |s: &Spot| geom::norm(geom::sub(s.hi, s.lo));
        let apart = (0..3).map(|i| (a.lo[i].max(b.lo[i]) - a.hi[i].min(b.hi[i])).max(0.0).powi(2)).sum::<f64>().sqrt();
        one_axis(x, y) && apart <= 0.5 * size(a).min(size(b))
    };
    let mut group: Vec<usize> = (0..spots.len()).collect();
    for i in 0..spots.len() {
        for j in 0..i {
            let (a, b) = (&spots[i], &spots[j]);
            let opposed = matches!((a.off, b.off), (Some(x), Some(y)) if x != y);
            let one = match (&a.feature, &b.feature) {
                (Some(x), Some(y)) => x == y,
                _ if a.idle || b.idle => false,
                (None, None) => meet(a, b) || follow(a, b),
                // A refused feature takes in the scraps beside it, not a region much larger than it.
                (Some(_), None) => b.area <= SCRAPS * a.area && meet(a, b),
                (None, Some(_)) => a.area <= SCRAPS * b.area && meet(a, b),
            };
            if one && !opposed && group[i] != group[j] {
                let (from, to) = (group[i], group[j]);
                group.iter_mut().filter(|g| **g == from).for_each(|g| *g = to);
            }
        }
    }
    let mut out: std::collections::BTreeMap<usize, Vec<usize>> = std::collections::BTreeMap::new();
    for (i, g) in group.into_iter().enumerate() {
        out.entry(g).or_default().push(i);
    }
    out.into_values().collect()
}

/// The line a face turns about.
fn axis_of(s: &Surface) -> Option<(V3, V3)> {
    match *s {
        Surface::Cylinder { origin, axis, .. } => Some((origin, axis)),
        Surface::Cone { apex, axis, .. } => Some((apex, axis)),
        Surface::Torus { centre, axis, .. } => Some((centre, axis)),
        Surface::Plane { .. } | Surface::Sphere { .. } => None,
    }
}

fn one_axis(a: (V3, V3), b: (V3, V3)) -> bool {
    geom::dot(a.1, b.1).abs() >= ALONG && off_axis(b.0, a) <= SAME_AXIS
}

/// How far `p` is from the line `axis`.
fn off_axis(p: V3, axis: (V3, V3)) -> f64 {
    let v = geom::sub(p, axis.0);
    geom::norm(geom::sub(v, geom::scale(axis.1, geom::dot(v, axis.1))))
}

fn side(mesh: &Mesh, model: &FaceModel, face: u32) -> Side {
    let (mut normal, mut middle, mut area) = ([0.0; 3], [0.0; 3], 0.0);
    for &t in &model.faces[face as usize].triangles {
        if let (Some((n, a)), Some([p, q, r])) = (mesh.normal_area(t as usize), mesh.corners(t as usize)) {
            normal = geom::add(normal, geom::scale(n, a));
            middle = geom::add(middle, geom::scale(geom::add(geom::add(p, q), r), a / 3.0));
            area += a;
        }
    }
    Side { face, area, normal: geom::unit(normal).unwrap_or([0.0; 3]), middle: geom::scale(middle, 1.0 / area.max(1e-12)) }
}

/// The corners of a face's triangles.
fn points<'a>(mesh: &'a Mesh, model: &'a FaceModel, faces: impl IntoIterator<Item = u32> + 'a) -> impl Iterator<Item = V3> + 'a {
    faces.into_iter().flat_map(|f| &model.faces[f as usize].triangles).filter_map(|&t| mesh.corners(t as usize)).flatten()
}

/// How far `points` reach along `d`.
fn reach(points: impl Iterator<Item = V3>, d: V3) -> (f64, f64) {
    points.map(|p| geom::dot(p, d)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)))
}

/// The length of the edges round `face` of each kind: tangent, convex, concave.
fn edges(model: &FaceModel, face: u32) -> [f64; 3] {
    let mut out = [0.0; 3];
    for e in model.edges.iter().filter(|e| e.faces.contains(&face)) {
        let k = match e.kind {
            EdgeKind::Tangent => 0,
            EdgeKind::Convex => 1,
            EdgeKind::Concave => 2,
        };
        out[k] += length(&e.polyline);
    }
    out
}

fn length(line: &[V3]) -> f64 {
    line.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum()
}

/// A region's shape: as a whole, else that of each of its pieces, where all can be told.
fn shape(mesh: &Mesh, model: &FaceModel, faces: &[u32]) -> Option<Shape> {
    if let Some(whole) = one_shape(mesh, model, faces) {
        return Some(whole);
    }
    let pieces = pieces(model, faces);
    let each: Vec<Shape> = pieces.iter().map(|p| one_shape(mesh, model, p)).collect::<Option<_>>()?;
    let first = each.first()?;
    let kind = if each.iter().all(|s| s.kind == first.kind) { first.kind } else { "several" };
    let size = if each.iter().all(|s| s.size == first.size) {
        format!("{} alike, each {}", each.len(), first.size)
    } else if each.len() <= 3 {
        each.iter().map(|s| s.size.as_str()).collect::<Vec<_>>().join(" and ")
    } else {
        return None;
    };
    Some(Shape { kind, size, towards: first.towards.filter(|_| kind != "several") })
}

/// `faces` in pieces that meet.
fn pieces(model: &FaceModel, faces: &[u32]) -> Vec<Vec<u32>> {
    let mut left = faces.to_vec();
    let mut out = Vec::new();
    while let Some(f) = left.pop() {
        let mut piece = vec![f];
        let mut k = 0;
        while let Some(&f) = piece.get(k) {
            k += 1;
            for e in model.edges.iter().filter(|e| e.faces.contains(&f)) {
                let other = if e.faces[0] == f { e.faces[1] } else { e.faces[0] };
                if let Some(at) = left.iter().position(|&x| x == other) {
                    piece.push(left.swap_remove(at));
                }
            }
        }
        out.push(piece);
    }
    out
}

fn one_shape(mesh: &Mesh, model: &FaceModel, faces: &[u32]) -> Option<Shape> {
    if faces.is_empty() {
        return None;
    }
    let sides: Vec<Side> = faces.iter().map(|&f| side(mesh, model, f)).collect();
    let all: f64 = sides.iter().map(|s| s.area).sum();
    rounded_edge(model, &sides, all).or_else(|| round(mesh, model, &sides, all)).or_else(|| part_turn(mesh, model, &sides, all)).or_else(|| straight(mesh, model, &sides, all))
}

/// Faces that run smoothly into the ones beside them: a round along an edge.
fn rounded_edge(model: &FaceModel, sides: &[Side], all: f64) -> Option<Shape> {
    let mut largest: Option<(f64, f64)> = None;
    let mut smooth = 0.0;
    for s in sides {
        let r = match model.faces[s.face as usize].surface {
            Some(Surface::Cylinder { radius, .. }) => radius,
            Some(Surface::Torus { minor, .. }) => minor,
            Some(Surface::Sphere { radius, .. }) => radius,
            _ => continue,
        };
        let [tangent, convex, concave] = edges(model, s.face);
        if tangent > convex + concave {
            smooth += s.area;
            if largest.is_none_or(|l| s.area > l.0) {
                largest = Some((s.area, r));
            }
        }
    }
    let (_, r) = largest.filter(|_| smooth >= MOST * all)?;
    Some(Shape { kind: "rounded edge", size: format!("a rounded edge, radius {}", mm(r)), towards: None })
}

/// Faces all about one axis, at least one of them a whole turn: a hole, a pocket, a boss, a tube.
fn round(mesh: &Mesh, model: &FaceModel, sides: &[Side], all: f64) -> Option<Shape> {
    let wall = sides.iter().filter(|s| matches!(model.faces[s.face as usize].surface, Some(Surface::Cylinder { .. }))).max_by(|a, b| a.area.total_cmp(&b.area))?;
    let axis = axis_of(model.faces[wall.face as usize].surface.as_ref()?)?;
    let about = |s: &Side| match model.faces[s.face as usize].surface {
        Some(Surface::Plane { normal, .. }) => geom::dot(normal, axis.1).abs() >= ALONG,
        Some(Surface::Sphere { centre, .. }) => off_axis(centre, axis) <= SAME_AXIS,
        Some(ref x) => axis_of(x).is_some_and(|a| one_axis(axis, a)),
        None => false,
    };
    if sides.iter().filter(|s| about(s)).map(|s| s.area).sum::<f64>() < MOST * all {
        return None;
    }
    // Each whole wall: its diameter, and whether it faces its axis.
    let mut walls: Vec<(f64, bool)> = Vec::new();
    for s in sides.iter().filter(|s| about(s)) {
        if let Some(Surface::Cylinder { radius, .. }) = model.faces[s.face as usize].surface
            && whole_turn(mesh, model, s.face, axis)
        {
            let d = 2.0 * radius;
            let inward = faces_axis(mesh, model, s.face, axis);
            if !walls.iter().any(|w| w.1 == inward && (w.0 - d).abs() <= 0.05) {
                walls.push((d, inward));
            }
        }
    }
    let (from, to) = reach(points(mesh, model, sides.iter().map(|s| s.face)), axis.1);
    let long = to - from;
    let across = |inward: bool| {
        let mut d: Vec<f64> = walls.iter().filter(|w| w.1 == inward).map(|w| w.0).collect();
        d.sort_by(|a, b| b.total_cmp(a));
        d
    };
    let (holes, bosses) = (across(true), across(false));
    let steps = |d: &[f64]| d.iter().map(|x| mm_bare(*x)).collect::<Vec<_>>().join(" and ");
    // The way the one flat end faces.
    let ends: Vec<V3> = sides.iter().filter(|s| about(s) && matches!(model.faces[s.face as usize].surface, Some(Surface::Plane { .. }))).map(|s| s.normal).collect();
    let towards = ends.first().copied().filter(|n| ends.iter().all(|m| geom::dot(*n, *m) > 0.0));
    let made = |kind, size| Some(Shape { kind, size, towards });
    match (holes.as_slice(), bosses.as_slice()) {
        ([], []) => None,
        ([d], []) if edges(model, wall.face)[2] > 0.0 => made("round pocket", format!("a round pocket, {} across and {} deep", mm(*d), mm(long))),
        ([d], []) => made("round hole", format!("a round hole, {} across and {} long", mm(*d), mm(long))),
        (d, []) => made("stepped hole", format!("a stepped round hole, {} mm across and {} deep in all", steps(d), mm(long))),
        ([], [d]) => made("round boss", format!("a round boss, {} across and {} high", mm(*d), mm(long))),
        ([], d) => made("stepped boss", format!("a stepped round boss, {} mm across and {} high in all", steps(d), mm(long))),
        (h, b) => made("tube", format!("a tube, {} across outside and {} inside, {} long", mm(b[0]), mm(h[0]), mm(long))),
    }
}

/// Whether a face goes all the way round `axis`: no gap of over 60° between its points.
fn whole_turn(mesh: &Mesh, model: &FaceModel, face: u32, axis: (V3, V3)) -> bool {
    let (u, v) = geom::frame(axis.1);
    let mut at: Vec<f64> = points(mesh, model, [face]).map(|p| geom::sub(p, axis.0)).map(|p| geom::dot(p, v).atan2(geom::dot(p, u)).to_degrees()).collect();
    at.sort_by(f64::total_cmp);
    let (Some(first), Some(last)) = (at.first(), at.last()) else { return false };
    at.windows(2).map(|w| w[1] - w[0]).fold(first + 360.0 - last, f64::max) <= 60.0
}

fn faces_axis(mesh: &Mesh, model: &FaceModel, face: u32, axis: (V3, V3)) -> bool {
    model.faces[face as usize].triangles.iter().filter_map(|&t| Some((mesh.normal_area(t as usize)?, mesh.corners(t as usize)?))).map(|((n, a), c)| a * geom::dot(n, geom::sub(c[0], axis.0))).sum::<f64>() < 0.0
}

/// Walls along one direction, with or without an end across it: a pocket, an opening, a groove, a
/// step or a block.
fn straight(mesh: &Mesh, model: &FaceModel, sides: &[Side], all: f64) -> Option<Shape> {
    let plane = |s: &Side| matches!(model.faces[s.face as usize].surface, Some(Surface::Plane { .. }));
    let is_wall = |s: &Side, d: V3| match model.faces[s.face as usize].surface {
        Some(Surface::Plane { normal, .. }) => geom::dot(normal, d).abs() <= 0.0175,
        Some(Surface::Cylinder { axis, .. }) => geom::dot(axis, d).abs() >= ALONG,
        _ => false,
    };
    let is_end = |s: &Side, d: V3| plane(s) && geom::dot(s.normal, d).abs() >= ALONG;
    // The direction it is drawn along: across a flat face, or along two walls that meet at an angle.
    let flats: Vec<&Side> = sides.iter().filter(|s| plane(s)).collect();
    let mut ways: Vec<V3> = flats.iter().map(|s| s.normal).collect();
    ways.extend(flats.iter().enumerate().flat_map(|(i, a)| flats[..i].iter().map(|b| geom::cross(a.normal, b.normal))).filter(|c| geom::norm(*c) > 0.1).filter_map(geom::unit));
    // One open end before two, before none; then the largest end.
    let score = |d: V3| {
        let end = |sign: f64| sides.iter().filter(|s| is_end(s, d) && sign * geom::dot(s.normal, d) > 0.0).map(|s| s.area).sum::<f64>();
        let (a, b) = (end(1.0), end(-1.0));
        let open: f64 = match (a > 0.0, b > 0.0) {
            (true, true) => 0.0,
            (false, false) => 1.0,
            _ => 2.0,
        };
        (open, a + b)
    };
    let d = ways
        .into_iter()
        .filter(|d| sides.iter().any(|s| is_wall(s, *d)) && sides.iter().filter(|s| is_wall(s, *d) || is_end(s, *d)).map(|s| s.area).sum::<f64>() >= MOST * all)
        .max_by(|a, b| score(*a).0.total_cmp(&score(*b).0).then(score(*a).1.total_cmp(&score(*b).1)))?;
    let ends: Vec<&Side> = sides.iter().filter(|s| is_end(s, d)).collect();
    let walls: Vec<&Side> = sides.iter().filter(|s| is_wall(s, d) && plane(s)).collect();
    // Whether its faces look at one another (a cut) or away from one another (material).
    let (lo, hi) = geom::bounds(points(mesh, model, sides.iter().map(|s| s.face)))?;
    let facing = facing(sides, geom::scale(geom::add(lo, hi), 0.5))?;
    let u = walls.iter().max_by(|a, b| a.area.total_cmp(&b.area))?.normal;
    let v = geom::cross(d, u);
    let size = |along: V3| {
        let (a, b) = reach(points(mesh, model, sides.iter().map(|s| s.face)), along);
        b - a
    };
    let (across, along, deep) = (size(u), size(v), size(d));
    let (wide, long) = (across.min(along), across.max(along));
    let towards = ends.first().map(|e| e.normal).filter(|n| ends.iter().all(|e| geom::dot(e.normal, *n) > 0.0));
    let turns = |a: &&Side, b: &&Side| geom::dot(a.normal, b.normal);
    let opposite = walls.iter().any(|a| walls.iter().any(|b| turns(a, b) < -ALONG));
    let crossed = walls.iter().any(|a| walls.iter().any(|b| turns(a, b).abs() < 0.9)) || sides.iter().any(|s| is_wall(s, d) && !plane(s));
    let made = |kind, size| Some(Shape { kind, size, towards });
    match (facing < 0.0, ends.is_empty()) {
        (false, _) if opposite && crossed => made("block", format!("a raised block, {} x {} and {} high", mm_bare(long), mm(wide), mm(deep))),
        (true, false) if opposite && crossed => made("pocket", format!("a pocket, {} x {} and {} deep", mm_bare(long), mm(wide), mm(deep))),
        (true, true) if opposite && crossed => made("opening", format!("an opening, {} x {} and {} long", mm_bare(long), mm(wide), mm(deep))),
        (true, false) if opposite => made("groove", format!("a groove, {} wide, {} deep and {} long", mm(across), mm(deep), mm(along))),
        (true, false) if !crossed => made("step", format!("a step, {} deep and {} long", mm(deep), mm(along))),
        _ => None,
    }
}

/// Whether the faces look away from `centre` (above 0: material) or at one another (a cut); `None`
/// when that can't be told.
fn facing(sides: &[Side], centre: V3) -> Option<f64> {
    let (mut out, mut whole) = (0.0, 1e-12);
    for s in sides {
        let from = geom::sub(s.middle, centre);
        out += s.area * geom::dot(s.normal, from);
        whole += s.area * geom::norm(from);
    }
    Some(out / whole).filter(|f| f.abs() >= 0.2)
}

/// Faces about one axis that go only part of the way round it, closed at their ends by flat ones
/// along it: a lug, or a slot between two.
fn part_turn(mesh: &Mesh, model: &FaceModel, sides: &[Side], all: f64) -> Option<Shape> {
    let surface = |s: &Side| model.faces[s.face as usize].surface.as_ref();
    let widest = sides.iter().filter(|s| surface(s).and_then(axis_of).is_some()).max_by(|a, b| a.area.total_cmp(&b.area))?;
    let axis = axis_of(surface(widest)?)?;
    let about = |s: &Side| match surface(s) {
        Some(Surface::Plane { normal, .. }) => geom::dot(*normal, axis.1).abs() >= ALONG || geom::dot(*normal, axis.1).abs() <= 0.0175,
        Some(x) => axis_of(x).is_some_and(|a| one_axis(axis, a)),
        None => false,
    };
    if sides.iter().filter(|s| about(s)).map(|s| s.area).sum::<f64>() < MOST * all {
        return None;
    }
    let at = || points(mesh, model, sides.iter().map(|s| s.face));
    let (u, v) = geom::frame(axis.1);
    let mut round: Vec<f64> = at().map(|p| geom::sub(p, axis.0)).map(|p| geom::dot(p, v).atan2(geom::dot(p, u)).to_degrees()).collect();
    round.sort_by(f64::total_cmp);
    let gap = round.windows(2).map(|w| w[1] - w[0]).fold(round.first()? + 360.0 - round.last()?, f64::max);
    let radius = at().map(|p| off_axis(p, axis)).fold((f64::INFINITY, 0.0), |(a, b), r| (f64::min(a, r), f64::max(b, r)));
    let (from, to) = reach(at(), axis.1);
    if gap <= 60.0 || radius.1 - radius.0 < 0.1 {
        return None;
    }
    let (lo, hi) = geom::bounds(at())?;
    let material = facing(sides, geom::scale(geom::add(lo, hi), 0.5))? > 0.0;
    let (kind, name) = if material { ("lug", "a lug") } else { ("slot", "a slot") };
    let size = format!("{name} {:.0}\u{b0} of the way round, from {} to {} across and {} along its axis", 360.0 - gap, mm_bare(2.0 * radius.0), mm(2.0 * radius.1), mm(to - from));
    Some(Shape { kind, size, towards: None })
}

/// The feature whose faces the region meets along the longest edge.
fn sits_on(model: &FaceModel, program: &Program, faces: &[u32]) -> Option<String> {
    let mut met: Vec<(f64, usize)> = Vec::new();
    for e in &model.edges {
        let other = match (faces.contains(&e.faces[0]), faces.contains(&e.faces[1])) {
            (true, false) => e.faces[1],
            (false, true) => e.faces[0],
            _ => continue,
        };
        let Some(k) = program.features.iter().position(|f| f.explains.as_ref().is_some_and(|x| x.faces.contains(&other))) else { continue };
        match met.iter_mut().find(|m| m.1 == k) {
            Some(m) => m.0 += length(&e.polyline),
            None => met.push((length(&e.polyline), k)),
        }
    }
    let f = &program.features[met.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))?.1];
    Some(f.name.clone().unwrap_or_else(|| f.id.clone()))
}

/// The side of the part a direction points to, in SolidCraft's words.
fn side_name(d: V3) -> Option<&'static str> {
    const NAMES: [[&str; 2]; 3] = [["right", "left"], ["back", "front"], ["top", "bottom"]];
    (0..3).find(|&i| d[i].abs() >= ALONG).map(|i| NAMES[i][usize::from(d[i] < 0.0)])
}

/// What a place without a shape is, by the way the model is off there, when all of it is off one way.
fn side_off(spots: &[Spot], group: &[usize]) -> Option<&'static str> {
    let off = spots[*group.first()?].off?;
    group.iter().all(|&s| spots[s].off == Some(off)).then_some(match off {
        Off::Missing => "material that only the STL has",
        Off::Extra => "material that only the model has",
        Off::Mixed => "a surface that lies off the STL's, in some places over it and in others under it",
        Off::Sheet => return None,
    })
}

fn words(model: &FaceModel, spots: &[Spot], group: &[usize], faces: &[u32], shape: Option<&Shape>, on: Option<&str>) -> String {
    let named = group.iter().find_map(|&s| spots[s].feature.as_deref());
    let (lo, hi) = bounds(spots, group);
    // A refused feature that is known by no face, such as a draft: it has no place to tell.
    if let (Some(f), true, true) = (named, faces.is_empty(), geom::norm(geom::sub(hi, lo)) == 0.0) {
        return format!("{f}, which could not be built");
    }
    let what = match shape {
        _ if sheets(spots, group) => format!("a face of no thickness within {} mm, which the STL lacks", [0, 1, 2].map(|i| mm_bare(hi[i] - lo[i])).join(" x ")),
        Some(s) => s.size.clone(),
        None => {
            let mut kinds: Vec<&str> = faces.iter().map(|&f| model.faces[f as usize].kind()).collect();
            kinds.sort_unstable();
            kinds.dedup();
            let of = if faces.is_empty() { String::new() } else { format!(": {} face(s) of the STL ({})", faces.len(), kinds.join(", ")) };
            let size = [0, 1, 2].map(|i| mm_bare(hi[i] - lo[i])).join(" x ");
            let what = side_off(spots, group).unwrap_or("something the plugin can't name");
            format!("{what}{of} within {size} mm{}", largest(model, faces))
        }
    };
    let side = shape.and_then(|s| s.towards).and_then(side_name);
    let cut = shape.is_some_and(|s| matches!(s.kind, "pocket" | "opening" | "groove" | "step" | "round pocket" | "round hole" | "stepped hole" | "slot"));
    let by = if cut { "in" } else { "on" };
    let place = match (side, on) {
        (Some(s), Some(f)) => format!(", {by} the {s} of {f}"),
        (Some(s), None) => format!(", facing the {s}"),
        (None, Some(f)) => format!(", {by} {f}"),
        (None, None) => String::new(),
    };
    let at = middle((lo, hi));
    let named = named.map(|f| format!("{f}, ")).unwrap_or_default();
    format!("{named}{what}{place}, around ({at})")
}

/// The largest curved face of a region of several, as a start for whoever draws it.
fn largest(model: &FaceModel, faces: &[u32]) -> String {
    let of = faces.iter().map(|&f| &model.faces[f as usize]).max_by(|a, b| a.area.total_cmp(&b.area)).filter(|_| faces.len() > 1);
    match of.and_then(|f| f.surface.as_ref()) {
        Some(Surface::Cylinder { radius, .. }) => format!(", its largest face a cylinder {} across", mm(2.0 * radius)),
        Some(Surface::Sphere { radius, .. }) => format!(", its largest face a sphere {} across", mm(2.0 * radius)),
        _ => String::new(),
    }
}

fn mm(v: f64) -> String {
    format!("{} mm", mm_bare(v))
}

/// A length to 0.1 mm, without a needless ".0" or "-0".
fn mm_bare(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0 + 0.0;
    format!("{r}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Explains, Extent, Feature, Op, Operation, Plane, Sketch};

    /// A fixture's mesh and faces.
    fn load(name: &str) -> (Mesh, FaceModel) {
        let path = format!("{}/../../stl-rebuild/tests/stl/{name}.stl", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mesh = Mesh::weld(&crate::stl::parse(&bytes).expect("an STL"), 1e-9);
        let model = crate::faces::faces(&mesh);
        (mesh, model)
    }

    /// The faces `keep` holds, by their middle.
    fn pick(mesh: &Mesh, model: &FaceModel, keep: impl Fn(&Side) -> bool) -> Vec<u32> {
        (0..model.faces.len() as u32).filter(|&f| keep(&side(mesh, model, f))).collect()
    }

    fn spot(mesh: &Mesh, model: &FaceModel, faces: Vec<u32>) -> Spot {
        let (lo, hi) = geom::bounds(points(mesh, model, faces.iter().copied())).expect("points");
        let area = faces.iter().map(|&f| model.faces[f as usize].area).sum();
        Spot { faces, lo, hi, area, ..Spot::default() }
    }

    /// A Program whose Base makes the faces not in `spots`.
    fn based(model: &FaceModel, spots: &[Spot]) -> Program {
        let faces = (0..model.faces.len() as u32).filter(|f| !spots.iter().any(|s| s.faces.contains(f))).collect();
        let mut p = Program::new("part");
        p.features.push(Feature {
            id: "Base".to_string(),
            name: None,
            after: Vec::new(),
            op: Op::Extrude { sketch: Sketch::new(Plane::Frame { origin: [0.0; 3], x_dir: [1.0, 0.0, 0.0], y_dir: [0.0, 1.0, 0.0] }, Vec::new()), extent: Extent::default(), operation: Operation::New },
            explains: Some(Explains { faces, area_mm2: 0.0, sharp_edges: Vec::new() }),
            confidence: 1.0,
        });
        p
    }

    /// What is told of the faces of `name` that each of `parts` keeps, one spot each.
    fn told(name: &str, parts: &[&dyn Fn(&Side) -> bool]) -> Vec<Missing> {
        let (mesh, model) = load(name);
        let spots: Vec<Spot> = parts.iter().map(|keep| spot(&mesh, &model, pick(&mesh, &model, keep))).collect();
        describe(&mesh, &model, &based(&model, &spots), &spots)
    }

    #[test]
    fn a_place_without_a_shape_says_which_way_it_is_off() {
        let (mesh, model) = load("block-pocket");
        let text = |spot: Spot| describe(&mesh, &model, &based(&model, &[]), &[spot])[0].text.clone();
        let place = |off| Spot { off, lo: [1.0, 2.0, 20.0], hi: [5.0, 4.0, 21.0], area: 1.0, ..Spot::default() };
        assert_eq!(text(place(Some(Off::Missing))), "material that only the STL has within 4 x 2 x 1 mm, around (3, 3, 20.5)");
        assert_eq!(text(place(Some(Off::Extra))), "material that only the model has within 4 x 2 x 1 mm, around (3, 3, 20.5)");
        assert!(text(place(Some(Off::Mixed))).starts_with("a surface that lies off the STL's, in some places over it"));
        assert!(text(place(None)).starts_with("something the plugin can't name within"));
        // A draft that SolidCraft refused has no faces and no place.
        assert_eq!(text(Spot { feature: Some("Boss 3 draft".to_string()), ..Spot::default() }), "Boss 3 draft, which could not be built");
    }

    /// Off the side walls of the fixtures' plates.
    fn inner(s: &Side) -> bool {
        s.middle[0] > 5.0 && s.middle[0] < 75.0 && s.middle[1] > 5.0 && s.middle[1] < 45.0
    }

    #[test]
    fn a_pocket_is_one_gap_with_its_size_and_place() {
        // Its floor and its walls come as two regions.
        let floor = |s: &Side| (s.middle[2] - 12.0).abs() < 0.1;
        let walls = |s: &Side| (s.middle[2] - 16.0).abs() < 0.1;
        let found = told("block-pocket", &[&floor, &walls]);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].kind, found[0].on.as_deref(), found[0].spots.len(), found[0].faces.len()), ("pocket", Some("Base"), 2, 5));
        assert_eq!(found[0].text, "a pocket, 30 x 20 mm and 8 mm deep, in the top of Base, around (30, 20, 16)");
    }

    #[test]
    fn a_boss_stands_on_the_top_and_holes_are_told_apart() {
        let boss = told("plate-boss", &[&|s| s.middle[2] > 15.0]);
        assert_eq!(boss[0].text, "a round boss, 24 mm across and 15 mm high, on the top of Base, around (40, 25, 17.5)");
        let hole = |x: f64, y: f64| move |s: &Side| inner(s) && (s.middle[2] - 5.0).abs() < 0.1 && geom::norm([s.middle[0] - x, s.middle[1] - y, 0.0]) < 1.0;
        let holes = told("plate-holes", &[&hole(10.0, 10.0), &hole(70.0, 10.0)]);
        assert_eq!(holes.iter().map(|h| h.kind).collect::<Vec<_>>(), ["round hole", "round hole"]);
        let mut texts: Vec<&str> = holes.iter().map(|h| h.text.as_str()).collect();
        texts.sort_unstable();
        assert_eq!(texts[0], "a round hole, 6 mm across and 10 mm long, in Base, around (10, 10, 5)");
        // Four holes of one refused feature.
        let four = told("plate-holes", &[&|s| inner(s) && (s.middle[2] - 5.0).abs() < 0.1]);
        assert_eq!(four[0].text, "4 alike, each a round hole, 6 mm across and 10 mm long, in Base, around (40, 25, 5)");
    }

    #[test]
    fn what_cannot_be_told_is_said_to_be_so() {
        // One wall of a pocket is no shape; a place that only the model has is on no face at all.
        let wall = told("block-pocket", &[&|s| (s.middle[0] - 45.0).abs() < 0.1]);
        assert_eq!(wall[0].kind, "unknown");
        assert_eq!(wall[0].text, "something the plugin can't name: 1 face(s) of the STL (plane) within 0 x 20 x 8 mm, on Base, around (45, 20, 16)");
        let (mesh, model) = load("block-pocket");
        let extra = Spot { off: Some(Off::Extra), lo: [1.0, 2.0, 20.0], hi: [5.0, 4.0, 21.0], area: 8.0, ..Spot::default() };
        let found = describe(&mesh, &model, &based(&model, &[]), &[extra]);
        assert_eq!((found[0].kind, found[0].text.as_str()), ("unknown", "material that only the model has within 4 x 2 x 1 mm, around (3, 3, 20.5)"));
        let sheet = Spot { off: Some(Off::Sheet), lo: [1.0, 2.0, 20.0], hi: [5.0, 4.0, 20.0], area: 8.0, ..Spot::default() };
        let found = describe(&mesh, &model, &based(&model, &[]), &[sheet]);
        assert_eq!((found[0].kind, found[0].text.as_str()), ("sheet", "a face of no thickness within 4 x 2 x 0 mm, which the STL lacks, around (3, 3, 20)"));
    }

    #[test]
    fn alike_places_say_where_the_others_are() {
        let (mesh, model) = load("plate-holes");
        let hole = |x: f64, y: f64| spot(&mesh, &model, pick(&mesh, &model, |s| inner(s) && (s.middle[2] - 5.0).abs() < 0.1 && geom::norm([s.middle[0] - x, s.middle[1] - y, 0.0]) < 1.0));
        let place = |x: f64, dy: f64, area: f64, off: Off| Spot { off: Some(off), lo: [x, 0.0, 10.0], hi: [x + 4.0, dy, 11.0], area, ..Spot::default() };
        // Two holes, three places too much and turned to each other, one of another area, one too
        // little and one much longer.
        let spots = [hole(10.0, 10.0), hole(70.0, 10.0), place(20.0, 3.0, 8.0, Off::Extra), place(30.0, 1.0, 8.02, Off::Extra), place(40.0, 3.0, 8.01, Off::Extra), place(50.0, 3.0, 8.1, Off::Extra), place(20.0, 3.0, 8.0, Off::Missing), place(60.0, 20.0, 8.0, Off::Extra)];
        let found = describe(&mesh, &model, &Program::new("part"), &spots);
        let sets = alike(&model, &spots, &found);
        let mut of: Vec<Vec<usize>> = sets.iter().map(|set| set.iter().flat_map(|&i| found[i].spots.iter().copied()).collect()).collect();
        of.iter_mut().for_each(|s| s.sort_unstable());
        of.sort();
        assert_eq!(of, [vec![0, 1], vec![2, 3, 4]]);
        let first = |s: usize| found.iter().position(|m| m.spots == [s]).expect("told");
        assert_eq!(others(&spots, &found, &[first(0), first(1)], first(0)), "one of 2 alike, the other around (70, 10, 5)");
        assert_eq!(others(&spots, &found, &[first(2), first(3), first(4)], first(3)), "one of 3 alike, the others around (22, 1.5, 10.5), (42, 1.5, 10.5)");
        // A refused feature has a name of its own.
        let refused = [Spot { feature: Some("Hole 1".to_string()), ..hole(10.0, 10.0) }, hole(70.0, 10.0)];
        assert!(alike(&model, &refused, &describe(&mesh, &model, &Program::new("part"), &refused)).is_empty());
    }

    #[test]
    fn too_much_and_too_little_are_never_one_and_a_refused_feature_is_named() {
        let (mesh, model) = load("block-pocket");
        let at = |z: f64| spot(&mesh, &model, pick(&mesh, &model, |s| (s.middle[2] - z).abs() < 0.1));
        let spots = [Spot { off: Some(Off::Extra), ..at(12.0) }, Spot { off: Some(Off::Missing), ..at(16.0) }];
        assert_eq!(describe(&mesh, &model, &based(&model, &spots), &spots).len(), 2);
        let refused = [Spot { feature: Some("Pocket 1".to_string()), ..at(12.0) }, at(16.0)];
        let found = describe(&mesh, &model, &based(&model, &refused), &refused);
        assert_eq!(found.len(), 1);
        assert!(found[0].text.starts_with("Pocket 1, a pocket, 30 x 20 mm"), "{}", found[0].text);
    }

    #[test]
    fn a_refused_feature_does_not_take_in_all_that_is_left() {
        let (mesh, model) = load("block-pocket");
        let floor = spot(&mesh, &model, pick(&mesh, &model, |s| (s.middle[2] - 12.0).abs() < 0.1));
        let rest = spot(&mesh, &model, pick(&mesh, &model, |s| (s.middle[2] - 12.0).abs() >= 0.1));
        let found = describe(&mesh, &model, &Program::new("part"), &[Spot { feature: Some("Hole 1".to_string()), ..floor }, rest]);
        assert_eq!(found.len(), 2);
        assert!(!found[0].text.contains("Hole 1") && found[1].text.starts_with("Hole 1, "), "{found:?}");
    }

    #[test]
    fn a_cut_that_found_nothing_to_cut_names_only_its_own_faces() {
        let (mesh, model) = load("block-pocket");
        let at = |z: f64| spot(&mesh, &model, pick(&mesh, &model, |s| (s.middle[2] - z).abs() < 0.1));
        let told = |idle: bool| describe(&mesh, &model, &Program::new("part"), &[Spot { feature: Some("Step 7".to_string()), idle, ..at(16.0) }, at(12.0)]);
        assert_eq!(told(false).len(), 1);
        let found = told(true);
        assert_eq!(found.iter().map(|m| m.text.starts_with("Step 7, ")).collect::<Vec<_>>(), [true, false], "{found:?}");
    }

    #[test]
    fn a_shape_that_a_later_feature_undoes_is_said_to_be_there() {
        // A block of 20 x 20 x 10 with a hole 8 across, a boss of 4 x 4 x 5 on it, a cut that takes
        // the boss away, and a post that fills the hole.
        let program = Program::from_json(r#"{"schema": "stl-rebuild.program/1", "units": "mm", "body_name": "part", "parameters": [], "leftovers": [], "features": [
            {"id": "Base", "kind": "extrude", "operation": "new", "extent": {"distance": 10, "direction": "positive"}, "explains": {"faces": [0, 1], "area_mm2": 1},
             "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"line": [[0, 0], [20, 0]]}, {"line": [[20, 0], [20, 20]]}, {"line": [[20, 20], [0, 20]]}, {"line": [[0, 20], [0, 0]]}], [{"circle": {"center": [6, 6], "radius": 4}}]]}},
            {"id": "Boss 1", "name": "Peg", "kind": "extrude", "operation": "join", "extent": {"distance": 5, "direction": "positive"},
             "sketch": {"plane": {"world": "XY", "offset": 10}, "loops": [[{"line": [[14, 14], [18, 14]]}, {"line": [[18, 14], [18, 18]]}, {"line": [[18, 18], [14, 18]]}, {"line": [[14, 18], [14, 14]]}]]}},
            {"id": "Step 1", "kind": "extrude", "operation": "cut", "extent": {"distance": 6, "direction": "positive"},
             "sketch": {"plane": {"world": "XY", "offset": 10}, "loops": [[{"line": [[12, 12], [20, 12]]}, {"line": [[20, 12], [20, 20]]}, {"line": [[20, 20], [12, 20]]}, {"line": [[12, 20], [12, 12]]}]]}},
            {"id": "Post 1", "kind": "extrude", "operation": "join", "extent": {"distance": 10, "direction": "positive"},
             "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"circle": {"center": [6, 6], "radius": 5}}]]}}
        ]}"#).expect("a Program");
        let bit = |at: V3, area: f64, face: Option<u32>| Bit { at, area, face };
        let said = |bits: &[Bit], off: Off| undone(&program, bits, off, 0.05).map(|u| u.text(off));
        // The boss the cut takes away, and the hole's wall, which is Base's, under the post.
        let boss = [bit([16.0, 16.0, 14.0], 9.0, None), bit([15.0, 17.0, 12.0], 9.0, None)];
        assert_eq!(said(&boss, Off::Missing).as_deref(), Some("the design has it already, in Peg, and Step 1 cuts it away"));
        let hole = [bit([8.0, 6.0, 5.0], 4.0, Some(1))];
        assert_eq!(said(&hole, Off::Extra).as_deref(), Some("Base leaves this open, and Post 1 fills it"));
        // Part of it is nowhere in the design: most of it, then nothing.
        let more = |area: f64| [bit([16.0, 16.0, 14.0], 9.0, None), bit([4.0, 16.0, 14.0], area, None)];
        assert!(said(&more(5.0), Off::Missing).is_some_and(|s| s.starts_with("the design has most of it already, in Peg")));
        assert_eq!(said(&more(9.5), Off::Missing), None);
        // Material too much on a face that no feature explains, or off both ways: nothing to say.
        assert_eq!(said(&[bit([8.0, 6.0, 5.0], 4.0, None)], Off::Extra), None);
        assert_eq!(said(&boss, Off::Mixed), None);
    }

    #[test]
    fn a_lug_and_a_slot_go_part_of_the_way_round() {
        // A quarter turn between radii 10 and 12, 5 mm high, about Z: closed, or seen from inside.
        let at = |r: f64, k: usize, z: f64| { let a = (3.0 * k as f64).to_radians(); [r * a.cos(), r * a.sin(), z] };
        let mut tris: Vec<[V3; 3]> = Vec::new();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| tris.extend([[a, b, c], [a, c, d]]);
        for k in 0..30 {
            quad(at(12.0, k, 0.0), at(12.0, k + 1, 0.0), at(12.0, k + 1, 5.0), at(12.0, k, 5.0));
            quad(at(10.0, k + 1, 0.0), at(10.0, k, 0.0), at(10.0, k, 5.0), at(10.0, k + 1, 5.0));
            quad(at(10.0, k, 5.0), at(12.0, k, 5.0), at(12.0, k + 1, 5.0), at(10.0, k + 1, 5.0));
            quad(at(10.0, k + 1, 0.0), at(12.0, k + 1, 0.0), at(12.0, k, 0.0), at(10.0, k, 0.0));
        }
        quad(at(10.0, 0, 0.0), at(12.0, 0, 0.0), at(12.0, 0, 5.0), at(10.0, 0, 5.0));
        quad(at(12.0, 30, 0.0), at(10.0, 30, 0.0), at(10.0, 30, 5.0), at(12.0, 30, 5.0));
        let inside: Vec<[V3; 3]> = tris.iter().map(|t| [t[0], t[2], t[1]]).collect();
        for (soup, kind, name) in [(tris, "lug", "a lug"), (inside, "slot", "a slot")] {
            let mesh = Mesh::weld(&crate::stl::Soup { triangles: soup, ascii: false }, 1e-9);
            let model = crate::faces::faces(&mesh);
            let spots = [spot(&mesh, &model, (0..model.faces.len() as u32).collect())];
            let found = describe(&mesh, &model, &Program::new("part"), &spots);
            assert_eq!(found[0].kind, kind);
            assert!(found[0].text.starts_with(&format!("{name} 90\u{b0} of the way round, from 20 to 24 mm across and 5 mm along its axis")), "{}", found[0].text);
        }
    }
}
