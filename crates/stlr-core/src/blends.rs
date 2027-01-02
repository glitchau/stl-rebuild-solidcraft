//! Fillets and chamfers found in the face model (E2, WP3.1): which faces are blends, their kind
//! and size, the faces they join (supports), the sharp edge they replaced, and how they chain.
//!
//! - A **fillet** is a cylinder, torus or sphere face that meets two other faces tangentially along
//!   its long sides (a boss's wall is tangent to nothing along its length; a slot's round end turns
//!   half a circle between parallel walls, which no rolling ball does). Its radius is the fit's: a
//!   cylinder's or sphere's radius, a torus' tube radius.
//! - A **chamfer** is a plane or cone strip between two faces it meets at a bend (not tangent),
//!   most of its boundary on them. Its sizes are the distances from the sharp edge to where it meets
//!   each support.
//! - The **sharp edge** is where the supports meet: traced from the blend's own edge points, each
//!   projected onto one support and then the other until it settles on both.
//! - A **variable fillet** along a straight edge between planes is a cone tangent to both supports
//!   along its generators (balls whose radius grows linearly along a line sweep a cone); its radius
//!   at each end of the sharp edge is the ball's there.
//! - **Chains** are blends of one kind and size joined tangentially end to end; a sphere fillet that
//!   meets three or more fillets of its radius is a rolling-ball **corner**.

use std::collections::{HashMap, HashSet};

use crate::faces::{EdgeKind, FaceModel};
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::surface::Surface;

mod rolling;

#[derive(Debug, Clone, PartialEq)]
pub enum BlendKind {
    Fillet { r: f64 },
    /// A fillet whose radius runs linearly from `r1` at the first point of the sharp edge to `r2`
    /// at the last: a cone (spheres whose radius grows linearly as their centre moves along a
    /// line sweep a cone about that line).
    VariableFillet { r1: f64, r2: f64 },
    /// `d1` along the first support, `d2` along the second.
    Chamfer { d1: f64, d2: f64 },
}

#[derive(Debug, Clone)]
pub struct Blend {
    pub face: u32,
    pub kind: BlendKind,
    pub supports: [u32; 2],
    /// Where the supports meet, along the blend.
    pub sharp_edge: Vec<V3>,
    /// Material on the inside of the blend (an outside edge rounded or cut off).
    pub convex: bool,
}

#[derive(Debug, Clone)]
pub struct BlendChain {
    /// Indices into `Blends::blends`.
    pub blends: Vec<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct Blends {
    pub blends: Vec<Blend>,
    pub chains: Vec<BlendChain>,
    /// Sphere faces where three or more fillets of their radius meet (rolling-ball corners).
    pub corners: Vec<u32>,
    /// Corners where three or more fillets of one radius stop short of the vertex their sharp
    /// edges meet at, further than a rolling ball would (set back, filled by a freeform patch).
    pub setbacks: Vec<Setback>,
    /// Rounds as deep as the step they stand in (decision 9-p21.9): nothing is left of the wall one
    /// of their sides ran up to. Their faces stay in the sharp model, as `blends`' do not.
    pub deep: Vec<Blend>,
    /// Cones that round the corners of drafted walls: arcs of an outline that a taper widens, so
    /// faces of the shape (decision 436-p1.1).
    pub drafted: Vec<u32>,
}

#[derive(Debug, Clone)]
pub struct Setback {
    /// Where the fillets' sharp edges meet.
    pub vertex: V3,
    /// How far from it each fillet stops, along its edge (their median).
    pub distance: f64,
    /// The fillets (indices into `Blends::blends`).
    pub blends: Vec<usize>,
}

/// What a face touches: for each neighbour, the edge length shared, whether tangent, convex, and
/// the shared edges' points.
#[derive(Default, Clone)]
struct Touch {
    length: f64,
    /// The bend's angle, weighted by length (summed; divide by `length`).
    angle_len: f64,
    tangent: bool,
    convex: usize,
    concave: usize,
    points: Vec<V3>,
    /// How much of the shared edges each point stands for: half of each piece it ends.
    weights: Vec<f64>,
}

fn polyline_length(p: &[V3]) -> f64 {
    p.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum()
}

/// The point on both surfaces nearest `p`, by projecting onto each in turn; `None` when it does
/// not settle (the surfaces don't meet near `p`).
fn on_both(a: &Surface, b: &Surface, p: V3) -> Option<V3> {
    let mut q = p;
    for _ in 0..500 {
        let next = a.project(b.project(q));
        let moved = geom::norm(geom::sub(next, q));
        q = next;
        if moved < 1e-10 {
            return (b.distance(q) < 1e-7).then_some(q);
        }
    }
    (b.distance(q) < 1e-6 && a.distance(q) < 1e-6).then_some(q)
}

/// Whether most of an edge (80% of its length: where the faces' boundary bends near a corner a
/// little strays) falls on one point of a flat view along a line or circle, measured from its
/// median, `within` that. By length, not by points: a straight edge can have its two ends alone, with a few
/// stray points at the corners beside them (decision 129-p8.1).
fn mostly_one_point(flat: &[[f64; 2]], weights: &[f64], within: f64) -> bool {
    let total: f64 = weights.iter().sum();
    let median = |k: usize| -> f64 {
        let mut v: Vec<(f64, f64)> = flat.iter().map(|q| q[k]).zip(weights.iter().copied()).collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut sum = 0.0;
        v.iter()
            .find(|x| {
                sum += x.1;
                sum >= 0.5 * total
            })
            .map_or(0.0, |x| x.0)
    };
    let mid = [median(0), median(1)];
    let on: f64 = flat.iter().zip(weights).filter(|(q, _)| (q[0] - mid[0]).hypot(q[1] - mid[1]) <= within).map(|(_, w)| w).sum();
    total > 0.0 && on >= 0.8 * total
}

/// Whether an edge of a chamfer keeps its distance `d` from the sharp edge of `a` and `b`, within a
/// tenth, for most of its length (80%, as in `mostly_one_point`).
fn steady(edge: &Touch, d: f64, a: &Surface, b: &Surface) -> bool {
    let near = |p: &V3| on_both(a, b, *p).is_some_and(|q| (geom::norm(geom::sub(*p, q)) - d).abs() <= 0.1 * d);
    let on: f64 = edge.points.iter().zip(&edge.weights).filter(|(p, _)| near(p)).map(|(_, w)| w).sum();
    on >= 0.8 * edge.weights.iter().sum::<f64>()
}

/// How far the points where a round meets its supports may stray from that line, in face tolerances: a
/// file's own last decimal moves them along the support, where the round hardly leaves it (up to
/// 3.6, decision 556-p14.1).
const STRAY: f64 = 4.0;

/// Whether `t` runs along the round `surface`: a cylinder along lines parallel to its axis, a torus
/// along circles about its axis. A fillet's supports meet it so. Other tangent neighbours meet it
/// across its ends (a fillet run over it: golden round-top-plate's top round over its corner
/// rounds), and are not supports. `eps` is the face model's own tolerance: an edge may stray by [`STRAY`] of it.
fn lengthwise(surface: &Surface, t: &Touch, eps: f64) -> bool {
    let mut within = 1e-3;
    let flat: Vec<[f64; 2]> = match surface {
        // Each point square to the axis, in a frame across it.
        Surface::Cylinder { axis, radius, .. } => {
            // A large round's axis is fitted to a thousandth of its radius (decision 9-p21.11).
            within *= radius.max(1.0);
            let (u, v) = geom::frame(*axis);
            t.points.iter().map(|p| [geom::dot(*p, u), geom::dot(*p, v)]).collect()
        }
        // Its height along the axis and its distance from it.
        Surface::Torus { centre, axis, .. } => t
            .points
            .iter()
            .map(|p| {
                let v = geom::sub(*p, *centre);
                let h = geom::dot(v, *axis);
                [h, geom::norm(geom::sub(v, geom::scale(*axis, h)))]
            })
            .collect(),
        _ => return !t.points.is_empty(),
    };
    mostly_one_point(&flat, &t.weights, within.max(STRAY * eps))
}

/// Positive when the facets (each a point and its normal) face away from the round's centre (its
/// axis, tube centre or centre): an outside round.
fn away(facets: &[(V3, V3)], surface: &Surface) -> f64 {
    facets
        .iter()
        .filter_map(|(c, n)| {
            let out = match surface {
                Surface::Cylinder { origin, axis, .. } => {
                    let v = geom::sub(*c, *origin);
                    geom::sub(v, geom::scale(*axis, geom::dot(v, *axis)))
                }
                Surface::Sphere { centre, .. } => geom::sub(*c, *centre),
                Surface::Torus { centre, axis, major, .. } => {
                    let v = geom::sub(*c, *centre);
                    let radial = geom::unit(geom::sub(v, geom::scale(*axis, geom::dot(v, *axis))))?;
                    geom::sub(*c, geom::add(*centre, geom::scale(radial, *major)))
                }
                _ => return None,
            };
            Some(geom::dot(out, *n))
        })
        .fold(0.0, |s, d| s + d.signum())
}

/// The round `f` that runs into one plane and ends square on another, parallel to it and one
/// radius off: the wall between them is as low as the round is high, so none of it shows. Its
/// supports are the two planes, its sharp edge where that wall met the first. An outside round can
/// end on the plane through an inside round as well, where the two make an S.
fn deep_round(model: &FaceModel, f: usize, surface: &Surface, touch: &[HashMap<u32, Touch>], outside: &dyn Fn() -> bool) -> Option<Blend> {
    let Surface::Cylinder { origin, axis, radius } = surface else { return None };
    let plane = |g: u32| if let Some(Surface::Plane { point, normal }) = &model.faces[g as usize].surface { Some((*point, *normal)) } else { None };
    let mut around: Vec<(&u32, &Touch)> = touch[f].iter().filter(|(_, t)| lengthwise(surface, t, 0.0)).collect();
    around.sort_by_key(|(g, _)| **g);
    let mut sides = around.iter().filter(|(g, t)| t.tangent && plane(**g).is_some());
    let (Some((side, edge)), None) = (sides.next(), sides.next()) else { return None };
    let (p, n) = plane(**side)?;
    let near = |x: f64| (x - radius).abs() <= 2e-3 * (1.0 + radius);
    let level = |q: V3| geom::dot(geom::sub(q, p), n);
    let up = level(*origin).signum();
    let parallel = |g: u32| plane(g).is_some_and(|(q, m)| geom::dot(m, n).abs() > 0.99999 && near(up * level(q)));
    let (mut top, mut rim, mut convex) = (None, None, false);
    for (g, t) in around.iter().filter(|(g, _)| *g != *side) {
        if !t.tangent && parallel(**g) {
            (top, rim, convex) = (Some(**g), t.points.first(), t.concave > t.convex);
        } else if t.tangent
            && let Some(s @ Surface::Cylinder { axis: other, .. }) = &model.faces[**g as usize].surface
            && geom::dot(*other, *axis).abs() > 0.99999
            && let Some((h, _)) = touch[**g as usize].iter().find(|(h, t)| **h != f as u32 && t.tangent && lengthwise(s, t, 0.0) && parallel(**h))
            && outside()
        {
            (top, rim, convex) = (Some(*h), t.points.first(), true);
        }
    }
    // From the axis to the wall that is gone, across the round.
    let q = *rim?;
    let foot = geom::add(*origin, geom::scale(*axis, geom::dot(geom::sub(q, *origin), *axis)));
    let across = geom::sub(q, foot);
    if !near(geom::norm(across)) || geom::dot(across, n).abs() > 1e-2 * radius {
        return None;
    }
    let mut sharp_edge: Vec<V3> = edge.points.iter().map(|&q| geom::add(q, across)).collect();
    sharp_edge.sort_by(|a, b| geom::dot(*a, *axis).total_cmp(&geom::dot(*b, *axis)));
    Some(Blend { face: f as u32, kind: BlendKind::Fillet { r: *radius }, supports: [**side, top?], sharp_edge, convex })
}

/// Whether a short chamfer with the neighbours `around` cuts the whole edge between its `supports`:
/// at each end it meets a chamfer of its own `sizes` in a mitre, or a face that both supports end on
/// (decision 9-p17.19).
fn whole_edge<'a>(touch: &[HashMap<u32, Touch>], around: &[(u32, Touch)], supports: [u32; 2], sizes: [f64; 2], blend: &dyn Fn(u32) -> Option<&'a BlendKind>) -> bool {
    let mut ends = around.iter().filter(|(g, _)| !supports.contains(g)).peekable();
    ends.peek().is_some()
        && ends.all(|(g, _)| match blend(*g) {
            Some(BlendKind::Chamfer { d1, d2 }) => one_size(sizes, [*d1, *d2]),
            Some(_) => false,
            None => supports.iter().all(|s| touch[*g as usize].contains_key(s)),
        })
}

/// Whether two chamfers have the same two sizes, either way round.
pub fn one_size(a: [f64; 2], b: [f64; 2]) -> bool {
    let near = |x: f64, y: f64| (x - y).abs() <= 1e-3 * (1.0 + x.abs());
    (near(a[0], b[0]) && near(a[1], b[1])) || (near(a[0], b[1]) && near(a[1], b[0]))
}

/// How far from its axis, in radii, the corner a round replaces may be: a turn of 151 degrees.
const FARTHEST_CORNER: f64 = 4.0;

/// Whether a round between two flat sides is the end of a shape that narrows, as a tapered leg's
/// is: the sides would meet far beyond it, in a point nobody drew (decision 235-p19.1).
fn round_end(round: &Surface, a: &Surface, b: &Surface, sharp: &[V3]) -> bool {
    let (Surface::Cylinder { origin, axis, radius }, Surface::Plane { .. }, Surface::Plane { .. }) = (round, a, b) else { return false };
    sharp.iter().all(|p| {
        let w = geom::sub(*p, *origin);
        geom::norm(geom::sub(w, geom::scale(*axis, geom::dot(w, *axis)))) > FARTHEST_CORNER * radius
    })
}

/// Whether a cone rounds the corner between two flat walls that lean from its axis as it does,
/// square to a flat face of the part. Between two chamfers it is a chamfer's own corner.
fn drafted(model: &FaceModel, axis: V3, half_angle: f64, around: &[(u32, Touch)], blend: &dyn Fn(u32) -> bool) -> bool {
    let flat = |f: usize| match model.faces.get(f).and_then(|x| x.surface.as_ref()) {
        Some(Surface::Plane { normal, .. }) => Some(geom::dot(*normal, axis).abs()),
        _ => None,
    };
    let walls = around.iter().filter(|(f, t)| t.tangent && !blend(*f) && flat(*f as usize).is_some_and(|c| (c - half_angle.sin()).abs() <= 1e-3)).count();
    // A foot that leans by 45 degrees is there but for the last digit.
    half_angle <= 45.01f64.to_radians() && walls == 2 && (0..model.faces.len()).any(|f| flat(f).is_some_and(|c| c > 1.0 - 1e-9))
}

/// The blends of a face model.
pub fn blends(mesh: &Mesh, model: &FaceModel) -> Blends {
    // Each face's neighbours.
    let mut touch: Vec<HashMap<u32, Touch>> = vec![HashMap::new(); model.faces.len()];
    for e in &model.edges {
        let [a, b] = e.faces;
        for (x, y) in [(a, b), (b, a)] {
            let Some(map) = touch.get_mut(x as usize) else { continue };
            let t = map.entry(y).or_default();
            let len = polyline_length(&e.polyline);
            t.length += len;
            t.angle_len += e.angle_deg * len;
            t.tangent |= e.kind == EdgeKind::Tangent;
            match e.kind {
                EdgeKind::Convex => t.convex += 1,
                EdgeKind::Concave => t.concave += 1,
                EdgeKind::Tangent => {}
            }
            t.points.extend(e.polyline.iter().copied());
            let step = |i: usize| e.polyline.get(i..i + 2).map_or(0.0, |w| 0.5 * geom::norm(geom::sub(w[1], w[0])));
            t.weights.extend((0..e.polyline.len()).map(|i| step(i) + i.checked_sub(1).map_or(0.0, step)));
        }
    }
    let facets = |f: usize| -> Vec<(V3, V3)> {
        model.faces[f]
            .triangles
            .iter()
            .filter_map(|&t| {
                let (n, _) = mesh.normal_area(t as usize)?;
                let c = mesh.corners(t as usize)?;
                Some((geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0), n))
            })
            .collect()
    };
    // The smallest chamfer believed: 0.05 mm, or twenty times the face model's ε on a big part.
    let eps = crate::faces::eps(mesh);
    let smallest = (20.0 * eps).max(0.05);
    let mut out = Blends::default();
    let mut blend_of: HashMap<u32, usize> = HashMap::new();
    // Cones last: whether one is a variable fillet depends on its neighbours being blends or not.
    let is_cone = |f: usize| matches!(model.faces[f].surface, Some(Surface::Cone { .. }));
    let mut order: Vec<usize> = (0..model.faces.len()).filter(|&f| !is_cone(f)).chain((0..model.faces.len()).filter(|&f| is_cone(f))).collect();
    // Short chamfers after all others: they are judged by the faces at their ends too.
    let first = order.len();
    let mut at = 0;
    while let Some(&f) = order.get(at) {
        at += 1;
        let face = &model.faces[f];
        // A round its rolling ball showed: its walls are known.
        if let Some(round) = model.rounds.iter().find(|x| x.face as usize == f) {
            let [s1, s2] = round.walls;
            let (Some(a), Some(b), Some(t)) = (model.faces[s1 as usize].surface.clone(), model.faces[s2 as usize].surface.clone(), touch[f].get(&s1)) else { continue };
            let sharp = sharp_edge(&a, &b, &t.points);
            if !sharp.is_empty() {
                // Convex when the sharp edge it replaced is outside it.
                let own = facets(f);
                let away: f64 = own.iter().filter_map(|(c, n)| sharp.iter().min_by(|p, q| geom::norm(geom::sub(**p, *c)).total_cmp(&geom::norm(geom::sub(**q, *c)))).map(|p| geom::dot(geom::sub(*p, *c), *n).signum())).sum();
                blend_of.insert(f as u32, out.blends.len());
                out.blends.push(Blend { face: f as u32, kind: BlendKind::Fillet { r: round.radius }, supports: [s1, s2], sharp_edge: sharp, convex: away > 0.0 });
            }
            continue;
        }
        let Some(surface) = &face.surface else { continue };
        let mut around: Vec<(u32, Touch)> = touch[f].iter().map(|(k, v)| (*k, v.clone())).collect();
        around.sort_by(|a, b| b.1.length.total_cmp(&a.1.length).then(a.0.cmp(&b.0)));
        let perimeter: f64 = around.iter().map(|(_, t)| t.length).sum();
        // A cone is a variable fillet when it passes every test below; otherwise it may still be
        // a chamfer carried round a rounded edge (golden slot-round-and-chamfer, pocket-floor-and-rim),
        // read by the chamfer arm.
        if let Surface::Cone { apex, axis, half_angle } = surface {
            if drafted(model, *axis, *half_angle, &around, &|f| blend_of.contains_key(&f)) {
                out.drafted.push(f as u32);
                continue;
            }
            let variable = (|| -> Option<Blend> {
                    let (s1, s2) = variable_fillet(&touch[f], *apex)?;
                // It rests on two faces of the part. A cone between two blends is a chamfer or
                // round carried round a rounded corner (golden block-round-then-chamfer: the 2 mm
                // chamfer over the R5 corners; pocket-floor-and-rim), read by the chamfer arm.
                if blend_of.contains_key(&s1) || blend_of.contains_key(&s2) {
                    return None;
                }
                    let (Some(a), Some(b)) = (model.faces[s1 as usize].surface.clone(), model.faces[s2 as usize].surface.clone()) else { return None };
                    let (Some(t1), Some(t2)) = (touch[f].get(&s1), touch[f].get(&s2)) else { return None };
                    let pa = t1.points.first().copied();
                    let pb = t2.points.first().copied();
                    let (Some(na), Some(nb)) = (pa.and_then(|p| a.normal(p)), pb.and_then(|p| b.normal(p))) else { return None };
                    if geom::dot(na, nb).abs() > 0.9998 {
                        return None;
                    }
                    let sharp = sharp_edge(&a, &b, &t1.points);
                    let (Some(&first), Some(&last)) = (sharp.first(), sharp.last()) else { return None };
                    let e = geom::unit(geom::sub(last, first))?;
                    // The ball for a point of the sharp edge has its centre on the axis in the plane
                    // square to the edge there, and its radius is that centre's distance from the
                    // apex times the sine of the half angle.
                    let along = geom::dot(*axis, e);
                    if along.abs() < 0.5 {
                        return None;
                    }
                    let radius = |p: V3| (geom::dot(geom::sub(p, *apex), e) / along).abs() * half_angle.sin();
                    let (r1, r2) = (radius(first), radius(last));
                    if r1.min(r2) < smallest || (r1 - r2).abs() < 1e-3 * r1.max(r2) {
                        return None;
                    }
                    let away = facets(f)
                        .iter()
                        .map(|(c, n)| {
                            let v = geom::sub(*c, *apex);
                            geom::dot(geom::sub(v, geom::scale(*axis, geom::dot(v, *axis))), *n).signum()
                        })
                        .sum::<f64>();
                    Some(Blend { face: f as u32, kind: BlendKind::VariableFillet { r1, r2 }, supports: [s1, s2], sharp_edge: sharp, convex: away > 0.0 })
            })();
            if let Some(blend) = variable {
                blend_of.insert(f as u32, out.blends.len());
                out.blends.push(blend);
                continue;
            }
        }
        match surface {
            Surface::Cylinder { .. } | Surface::Torus { .. } | Surface::Sphere { .. } => {
                let convex = || away(&facets(f), surface) > 0.0;
                if let Some(deep) = deep_round(model, f, surface, &touch, &convex) {
                    out.deep.push(deep);
                    continue;
                }
                // A flat face one radius from a cylinder's axis touches it along its length, also
                // where a long facet lies across that line (decision 9-p19.12).
                let rests = |s: u32| -> bool {
                    match (surface, model.faces.get(s as usize).and_then(|x| x.surface.as_ref())) {
                        (Surface::Cylinder { origin, axis, radius }, Some(Surface::Plane { point, normal })) => {
                            geom::dot(*axis, *normal).abs() < 1e-4 && (geom::dot(geom::sub(*point, *origin), *normal).abs() - radius).abs() <= crate::faces::eps(mesh)
                        }
                        _ => false,
                    }
                };
                let tangent: Vec<&(u32, Touch)> = around.iter().filter(|(s, t)| t.tangent && (lengthwise(surface, t, eps) || rests(*s))).collect();
                if tangent.len() < 2 {
                    continue;
                }
                let r = match surface {
                    Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => *radius,
                    Surface::Torus { minor, .. } => *minor,
                    _ => continue,
                };
                let (s1, s2) = (tangent[0].0, tangent[1].0);
                let (Some(a), Some(b)) = (model.faces[s1 as usize].surface.clone(), model.faces[s2 as usize].surface.clone()) else { continue };
                // The supports must turn by less than a half circle (a slot's end joins parallel
                // walls; so does a cylinder's whole round), measured at the tangent edges.
                let pa = tangent[0].1.points.first().copied();
                let pb = tangent[1].1.points.first().copied();
                let (Some(na), Some(nb)) = (pa.and_then(|p| a.normal(p)), pb.and_then(|p| b.normal(p))) else { continue };
                if geom::dot(na, nb).abs() > 0.9998 {
                    continue;
                }
                let sharp = sharp_edge(&a, &b, &tangent[0].1.points);
                if sharp.is_empty() || round_end(surface, &a, &b, &sharp) {
                    continue;
                }
                blend_of.insert(f as u32, out.blends.len());
                out.blends.push(Blend { face: f as u32, kind: BlendKind::Fillet { r }, supports: [s1, s2], sharp_edge: sharp, convex: convex() });
            }
            Surface::Plane { .. } | Surface::Cone { .. } => {
                // Two bends (not tangent) carrying most of its boundary.
                let bends: Vec<&(u32, Touch)> = around.iter().filter(|(_, t)| !t.tangent).take(2).collect();
                if bends.len() < 2 || perimeter <= 0.0 {
                    continue;
                }
                let (e1, e2) = (&bends[0].1, &bends[1].1);
                // Where a wide chamfer goes round a tight corner, its ends are as long as its sides:
                // one that runs on tangentially from a chamfer is judged below, by that one's sizes.
                let before = around.iter().filter(|(_, t)| t.tangent).find_map(|(k, _)| match out.blends[*blend_of.get(k)?].kind {
                    BlendKind::Chamfer { d1, d2 } => Some([d1, d2]),
                    _ => None,
                });
                let short = (e1.length + e2.length) < 0.6 * perimeter;
                if short && before.is_none() && at <= first {
                    order.push(f);
                    continue;
                }
                // Each bend shallower than a right angle: a block's own faces meet at 90°.
                let angle = |t: &Touch| if t.length > 0.0 { t.angle_len / t.length } else { 90.0 };
                if angle(e1) >= 85.0 || angle(e2) >= 85.0 {
                    continue;
                }
                let convex = e1.convex >= e1.concave && e2.convex >= e2.concave;
                let concave = e1.concave > e1.convex && e2.concave > e2.convex;
                if !(convex || concave) {
                    continue;
                }
                let (s1, s2) = (bends[0].0, bends[1].0);
                let (Some(a), Some(b)) = (model.faces[s1 as usize].surface.clone(), model.faces[s2 as usize].surface.clone()) else { continue };
                let sharp = sharp_edge(&a, &b, &e1.points);
                if sharp.is_empty() {
                    continue;
                }
                // A side that a channel cuts in two borders the chamfer twice, with the channel's
                // floor between: the size is the side's, though the floor may be the longer
                // (decision 9-p20.3).
                let split = around.iter().enumerate().filter(|(_, (g, t))| !t.tangent && *g != s1 && *g != s2).find_map(|(k, (g, t))| {
                    let Some(Surface::Plane { point, normal }) = &model.faces[*g as usize].surface else { return None };
                    let one = |g: u32| matches!(&model.faces[g as usize].surface, Some(Surface::Plane { point: q, normal: m }) if geom::dot(*normal, *m).abs() > 1.0 - 1e-6 && geom::dot(geom::sub(*q, *point), *normal).abs() <= smallest);
                    let more: f64 = around[k + 1..].iter().filter(|(g, t)| !t.tangent && one(*g)).map(|(_, t)| t.length).sum();
                    (matches!((&a, &b), (Surface::Plane { .. }, Surface::Plane { .. })) && !one(s1) && !one(s2) && more > 0.0 && t.length + more > e2.length).then(|| (model.faces[*g as usize].surface.clone(), t))
                });
                let (b, e2) = match split {
                    Some((Some(side), t)) => (side, t),
                    _ => (b, e2),
                };
                // Each size: how far the chamfer's edge on that support is from the sharp edge.
                let d = |pts: &[V3]| -> Option<f64> {
                    let mut ds: Vec<f64> = pts.iter().filter_map(|p| on_both(&a, &b, *p).map(|q| geom::norm(geom::sub(*p, q)))).collect();
                    if ds.is_empty() {
                        return None;
                    }
                    ds.sort_by(f64::total_cmp);
                    Some(ds[ds.len() / 2])
                };
                let (Some(d1), Some(d2)) = (d(&e1.points), d(&e2.points)) else { continue };
                if short && !before.is_some_and(|x| one_size([d1, d2], x)) && !(at > first && whole_edge(&touch, &around, [s1, s2], [d1, d2], &|g| out.blends.get(*blend_of.get(&g)?).map(|b| &b.kind))) {
                    continue;
                }
                // A cone between two flat faces is a turned cut across their edge, not a chamfer, when
                // its width changes along it (golden hex-cone-chamfer; decision 129-p8.2).
                if matches!((surface, &a, &b), (Surface::Cone { .. }, Surface::Plane { .. }, Surface::Plane { .. })) && !(steady(e1, d1, &a, &b) && steady(e2, d2, &a, &b)) {
                    continue;
                }
                // Not a sliver where the tessellation passes between two faces (the user's STLs
                // had dozens, 0.0-0.2 mm and lopsided): both sizes at least `smallest`, and
                // within 10:1 of each other.
                if d1.min(d2) < smallest || d1.max(d2) > 10.0 * d1.min(d2) {
                    continue;
                }
                // A face no narrower than it is long is a sloped face, not a chamfer cut on an edge.
                let long = e1.length.max(e2.length);
                if d1.max(d2) > long {
                    continue;
                }
                if flat_top(model, f, s1 as usize, s2 as usize) {
                    continue;
                }
                blend_of.insert(f as u32, out.blends.len());
                out.blends.push(Blend { face: f as u32, kind: BlendKind::Chamfer { d1, d2 }, supports: [s1, s2], sharp_edge: sharp, convex });
            }
        }
    }
    let gone_on = rolling::go_on(mesh, model, &touch, &mut out.blends, &mut blend_of);
    // Rolling-ball corners: spheres tangent to three or more fillets of their radius (their own
    // supports are those fillets, so they are not blends of their own).
    for (f, face) in model.faces.iter().enumerate() {
        let Some(Surface::Sphere { radius, .. }) = &face.surface else { continue };
        let fillets = touch[f]
            .iter()
            .filter(|(k, t)| t.tangent && blend_of.get(k).is_some_and(|&i| matches!(out.blends[i].kind, BlendKind::Fillet { r } if (r - radius).abs() <= 1e-4 * (1.0 + radius))))
            .count();
        if fillets >= 3 {
            if let Some(&i) = blend_of.get(&(f as u32)) {
                // Taken for a fillet between two of them: it is the corner instead.
                out.blends[i].sharp_edge.clear();
            }
            out.corners.push(f as u32);
        }
    }
    // In face order, as before cones were classified last.
    out.blends.sort_by_key(|b| b.face);
    out.blends.retain(|b| !b.sharp_edge.is_empty());
    blend_of = out.blends.iter().enumerate().map(|(i, b)| (b.face, i)).collect();
    // Chains: blends of one kind and size joined tangentially.
    let n = out.blends.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], mut i: usize) -> usize {
        while p[i] != i {
            p[i] = p[p[i]];
            i = p[i];
        }
        i
    }
    let same = |a: &BlendKind, b: &BlendKind| match (a, b) {
        (BlendKind::Fillet { r: x }, BlendKind::Fillet { r: y }) => (x - y).abs() <= 1e-4 * (1.0 + x.abs()),
        (BlendKind::Chamfer { d1: a1, d2: a2 }, BlendKind::Chamfer { d1: b1, d2: b2 }) => {
            let near = |x: f64, y: f64| (x - y).abs() <= 1e-4 * (1.0 + x.abs());
            (near(*a1, *b1) && near(*a2, *b2)) || (near(*a1, *b2) && near(*a2, *b1))
        }
        _ => false,
    };
    for (i, b) in out.blends.iter().enumerate() {
        for (other, t) in &touch[b.face as usize] {
            let Some(&j) = blend_of.get(other) else { continue };
            let chamfer = matches!(b.kind, BlendKind::Chamfer { .. });
            if (t.tangent || chamfer) && same(&b.kind, &out.blends[j].kind) {
                let (ri, rj) = (root(&mut parent, i), root(&mut parent, j));
                if ri != rj {
                    parent[rj] = ri;
                }
            }
        }
    }
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..n {
        let r = root(&mut parent, i);
        groups.entry(r).or_default().push(i);
    }
    let mut chains: Vec<BlendChain> = groups.into_values().map(|blends| BlendChain { blends }).collect();
    chains.sort_by_key(|c| c.blends[0]);
    out.chains = chains;
    out.setbacks = setbacks(&out.blends, &gone_on, crate::faces::eps(mesh));
    out
}

/// Setback corners: vertices where the straight sharp edges of three or more fillets of one
/// radius meet (each line within `reach` of it), beyond each fillet's end by more than 1.2 r (a
/// rolling ball's sphere starts r from a square corner's vertex). Not of `scraps`, the faces a
/// fillet goes on over ([`rolling`]): a short one looks straight.
fn setbacks(blends: &[Blend], scraps: &HashSet<u32>, eps: f64) -> Vec<Setback> {
    let reach = (50.0 * eps).max(1e-3);
    // The straight fillets: (index, radius, first, last, direction).
    let lines: Vec<(usize, f64, V3, V3, V3)> = blends
        .iter()
        .enumerate()
        .filter(|(_, b)| !scraps.contains(&b.face))
        .filter_map(|(i, b)| {
            let BlendKind::Fillet { r } = b.kind else { return None };
            let (&a, &z) = (b.sharp_edge.first()?, b.sharp_edge.last()?);
            let u = geom::unit(geom::sub(z, a))?;
            let straight = b.sharp_edge.iter().all(|p| {
                let w = geom::sub(*p, a);
                geom::norm(geom::sub(w, geom::scale(u, geom::dot(w, u)))) <= reach
            });
            straight.then_some((i, r, a, z, u))
        })
        .collect();
    // Where two lines meet: the middle of their closest points, when within reach of each other.
    let meet = |(_, _, a, _, u): &(usize, f64, V3, V3, V3), (_, _, c, _, v): &(usize, f64, V3, V3, V3)| -> Option<V3> {
        let w = geom::sub(*a, *c);
        let (b, d, e) = (geom::dot(*u, *v), geom::dot(*u, w), geom::dot(*v, w));
        let den = 1.0 - b * b;
        if den < 1e-6 {
            return None;
        }
        let (s, t) = ((b * e - d) / den, (e - b * d) / den);
        let (p, q) = (geom::add(*a, geom::scale(*u, s)), geom::add(*c, geom::scale(*v, t)));
        (geom::norm(geom::sub(p, q)) <= reach).then(|| geom::scale(geom::add(p, q), 0.5))
    };
    // How far past its nearer end a line's fillet stops short of `v` (None when `v` lies within
    // the trace or is far from its ends).
    let short = |(_, r, a, z, u): &(usize, f64, V3, V3, V3), v: V3| -> Option<f64> {
        let len = geom::norm(geom::sub(*z, *a));
        let s = geom::dot(geom::sub(v, *a), *u);
        let past = if s < 0.0 { -s } else if s > len { s - len } else { return None };
        (past <= 10.0 * r).then_some(past)
    };
    let mut out: Vec<Setback> = Vec::new();
    for (k, x) in lines.iter().enumerate() {
        for y in lines.iter().skip(k + 1) {
            if (x.1 - y.1).abs() > 1e-3 * (1.0 + x.1) {
                continue;
            }
            let Some(v) = meet(x, y) else { continue };
            if short(x, v).is_none() || short(y, v).is_none() || out.iter().any(|s| geom::norm(geom::sub(s.vertex, v)) <= 2.0 * reach) {
                continue;
            }
            // Every line of this radius through `v`.
            let at: Vec<(usize, f64)> = lines
                .iter()
                .filter(|l| (l.1 - x.1).abs() <= 1e-3 * (1.0 + x.1))
                .filter_map(|l| {
                    let w = geom::sub(v, l.2);
                    let off = geom::norm(geom::sub(w, geom::scale(l.4, geom::dot(w, l.4))));
                    if off > reach {
                        return None;
                    }
                    short(l, v).map(|d| (l.0, d))
                })
                .collect();
            if at.len() < 3 {
                continue;
            }
            let mut ds: Vec<f64> = at.iter().map(|x| x.1).collect();
            ds.sort_by(f64::total_cmp);
            let distance = ds[ds.len() / 2];
            // At a sharper corner than a square one the ball itself ends further away.
            let along: Vec<V3> = at.iter().filter_map(|l| geom::unit(geom::sub(geom::add(blends[l.0].sharp_edge[0], *blends[l.0].sharp_edge.last()?), geom::scale(v, 2.0)))).collect();
            if distance <= 1.2 * x.1 * ball_ends(&along) {
                continue;
            }
            out.push(Setback { vertex: v, distance, blends: at.iter().map(|x| x.0).collect() });
        }
    }
    out
}

/// A cone face's two supports when it is a variable fillet: two tangent neighbours, each meeting
/// it along one generator (80% of the shared points on one line through the apex), the longest
/// such pair.
fn variable_fillet(touch: &HashMap<u32, Touch>, apex: V3) -> Option<(u32, u32)> {
    let mut found: Vec<(u32, f64)> = touch
        .iter()
        .filter(|(_, t)| t.tangent && t.points.len() >= 2)
        .filter(|(_, t)| {
            let dirs: Vec<V3> = t.points.iter().filter_map(|p| geom::unit(geom::sub(*p, apex))).collect();
            let Some(&mid) = dirs.get(dirs.len() / 2) else { return false };
            dirs.iter().filter(|d| geom::norm(geom::sub(**d, mid)) <= 1e-3).count() * 5 >= dirs.len() * 4
        })
        .map(|(k, t)| (*k, t.length))
        .collect();
    found.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    match found.as_slice() {
        [a, b, ..] => Some((a.0, b.0)),
        _ => None,
    }
}

/// Whether plane `f`, narrow between planes `s1` and `s2`, is a face the part is built square to:
/// the top of a spoke or rib with sloped sides, not a chamfer on a ridge (decision 9-p1.1). So it
/// is when far more of the part's flat area faces along `f` than along either side.
fn flat_top(model: &FaceModel, f: usize, s1: usize, s2: usize) -> bool {
    let plane = |i: usize| match model.faces.get(i).and_then(|x| x.surface.as_ref()) {
        Some(Surface::Plane { normal, .. }) => Some(*normal),
        _ => None,
    };
    let (Some(n), Some(a), Some(b)) = (plane(f), plane(s1), plane(s2)) else { return false };
    // The flat area facing along `d`, either way, without `f` itself.
    let facing = |d: V3| -> f64 { (0..model.faces.len()).filter(|&i| i != f && plane(i).is_some_and(|m| geom::dot(m, d).abs() > 0.99999)).map(|i| model.faces[i].area).sum() };
    facing(n) > 2.0 * facing(a).max(facing(b))
}

/// The sharp edge where supports `a` and `b` meet, traced from points along the blend's edge with
/// `a`: each settled onto both surfaces, in order, repeats dropped.
fn sharp_edge(a: &Surface, b: &Surface, along: &[V3]) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::new();
    for p in along {
        if let Some(q) = on_both(a, b, *p)
            && out.last().is_none_or(|l| geom::norm(geom::sub(*l, q)) > 1e-6)
        {
            out.push(q);
        }
    }
    out
}

/// How far along the edges `along` (unit directions out of one corner) a ball that touches every
/// face between them has its feet, in its own radii (their median): 1 at a square corner, more at
/// a sharper one. 1 too where no one ball touches every face.
fn ball_ends(along: &[V3]) -> f64 {
    let Some(axis) = geom::unit(along.iter().fold([0.0; 3], |s, u| geom::add(s, *u))) else { return 1.0 };
    // The edges in order round the corner: each two neighbours span a face.
    let (x, y) = geom::frame(axis);
    let mut round = along.to_vec();
    round.sort_by(|a, b| geom::dot(*a, y).atan2(geom::dot(*a, x)).total_cmp(&geom::dot(*b, y).atan2(geom::dot(*b, x))));
    // The faces' normals, away from the axis, on whose side the ball lies.
    let normals: Option<Vec<V3>> = (0..round.len())
        .map(|i| geom::unit(geom::cross(round[i], round[(i + 1) % round.len()])).map(|n| if geom::dot(n, axis) > 0.0 { geom::scale(n, -1.0) } else { n }))
        .collect();
    let Some(normals) = normals else { return 1.0 };
    // The ball's centre from the corner: n . c = -1 for every face. The three that stand most
    // apart give it, and the others must agree.
    let mut best: Option<(f64, V3)> = None;
    for (i, a) in normals.iter().enumerate() {
        for (j, b) in normals.iter().enumerate().skip(i + 1) {
            for c in &normals[j + 1..] {
                let (ab, bc, ca) = (geom::cross(*a, *b), geom::cross(*b, *c), geom::cross(*c, *a));
                let det = geom::dot(*a, bc);
                if det.abs() > best.map_or(1e-3, |x| x.0) {
                    best = Some((det.abs(), geom::scale(geom::add(geom::add(ab, bc), ca), -1.0 / det)));
                }
            }
        }
    }
    let Some((_, centre)) = best else { return 1.0 };
    if normals.iter().any(|n| (geom::dot(*n, centre) + 1.0).abs() > 0.02) {
        return 1.0;
    }
    let mut ends: Vec<f64> = along.iter().map(|u| geom::dot(centre, *u)).collect();
    ends.sort_by(f64::total_cmp);
    ends[ends.len() / 2]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::faces;
    use crate::stl::Soup;

    /// A block 20 × 10 × 10 with its top front edge (y = 0, z = 10, along x) rounded (R2) or
    /// chamfered (2 × 2, or 2 × 3), as a mesh.
    fn block(cut: &str) -> Soup {
        let mut soup = Soup::default();
        // Wound so the normals face out of the block.
        let mut quad = |a: V3, b: V3, c: V3, d: V3| {
            soup.triangles.push([a, c, b]);
            soup.triangles.push([a, d, c]);
        };
        // The profile in (y, z), counter-clockwise seen from +x.
        let mut prof: Vec<[f64; 2]> = vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0]];
        match cut {
            "round" => {
                for k in 0..=16 {
                    let t = std::f64::consts::FRAC_PI_2 * f64::from(k) / 16.0;
                    prof.push([2.0 - 2.0 * t.sin(), 8.0 + 2.0 * t.cos()]);
                }
            }
            "chamfer" => prof.extend([[2.0, 10.0], [0.0, 8.0]]),
            _ => prof.extend([[3.0, 10.0], [0.0, 8.0]]),
        }
        let n = prof.len();
        for i in 0..n {
            let (p, q) = (prof[i], prof[(i + 1) % n]);
            quad([0.0, p[0], p[1]], [20.0, p[0], p[1]], [20.0, q[0], q[1]], [0.0, q[0], q[1]]);
        }
        // The two ends: fans from the profile's first point.
        for i in 1..n - 1 {
            let (p, q) = (prof[i], prof[i + 1]);
            soup.triangles.push([[0.0, prof[0][0], prof[0][1]], [0.0, p[0], p[1]], [0.0, q[0], q[1]]]);
            soup.triangles.push([[20.0, prof[0][0], prof[0][1]], [20.0, q[0], q[1]], [20.0, p[0], p[1]]]);
        }
        soup
    }

    fn mesh_is_outward() -> bool {
        Mesh::weld(&block("round"), 1e-9).stats().volume > 0.0
    }

    fn found(cut: &str) -> Blends {
        let mesh = Mesh::weld(&block(cut), 1e-9);
        let model = faces::faces(&mesh);
        if std::env::var("DBG").is_ok() {
            for f in &model.faces { eprintln!("face {} {} {:?}", f.kind(), f.triangles.len(), f.surface); }
            for e in &model.edges { eprintln!("edge {:?} {:?} {:.2}", e.faces, e.kind, e.angle_deg); }
        }
        blends(&mesh, &model)
    }

    #[test]
    fn a_rounded_edge_is_a_convex_fillet_with_its_sharp_edge() {
        let b = found("round");
        assert_eq!(b.blends.len(), 1, "{b:?}");
        let f = &b.blends[0];
        assert!(matches!(f.kind, BlendKind::Fillet { r } if (r - 2.0).abs() < 1e-6), "{:?}", f.kind);
        assert!(f.convex);
        assert!(mesh_is_outward(), "the test block faces out");
        // The sharp edge runs along y = 0, z = 10.
        assert!(f.sharp_edge.iter().all(|p| p[1].abs() < 1e-6 && (p[2] - 10.0).abs() < 1e-6), "{:?}", f.sharp_edge);
    }

    /// A straight edge with points at its ends alone, and a corner's stray points beside it: the
    /// edge is judged by its length. Two edges at different places are not one.
    #[test]
    fn an_edge_is_judged_by_its_length_not_its_points() {
        let edge = [[0.0, 0.0], [0.0, 0.0], [0.01, 0.0], [0.04, 0.01], [0.09, 0.02]];
        assert!(mostly_one_point(&edge, &[10.0, 10.0, 0.1, 0.1, 0.1], 1e-3));
        assert!(!mostly_one_point(&edge, &[1.0; 5], 1e-3));
        assert!(!mostly_one_point(&[[0.0, 0.0], [0.0, 0.0], [1.0, 0.0], [1.0, 0.0]], &[1.0; 4], 1e-3));
        assert!(!mostly_one_point(&[], &[], 1e-3));
    }

    #[test]
    fn an_edge_along_a_large_round_may_wander_by_a_thousandth_of_its_radius() {
        let along = |radius: f64| {
            let t = Touch { points: vec![[0.0, 0.0, 0.0], [0.03, 0.0, 10.0], [-0.03, 0.0, 20.0]], weights: vec![10.0; 3], tangent: true, ..Default::default() };
            lengthwise(&Surface::Cylinder { origin: [radius, 0.0, 0.0], axis: [0.0, 0.0, 1.0], radius }, &t, 0.0)
        };
        assert!(along(100.0) && !along(3.0));
    }

    #[test]
    fn a_long_edge_a_hair_askew_still_runs_along_its_round() {
        // The round's lower edge, 200 mm long, ends 2 um higher than it starts, as in an export
        // whose last row of facets ends at the vertex beside the corner. That is within the face
        // model's own 4 um for a block this long, and it is still a fillet.
        let mut soup = block("round");
        for p in soup.triangles.iter_mut().flatten() {
            p[0] *= 10.0;
            if p[0] > 100.0 && p[1] == 0.0 && p[2] == 8.0 {
                p[2] += 2e-3;
            }
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let found = blends(&mesh, &faces::faces(&mesh));
        assert!(found.blends.iter().any(|b| matches!(b.kind, BlendKind::Fillet { r } if (r - 2.0).abs() < 0.01)), "{:?}", found.blends);
    }

    /// A flat chamfer's edge stays at one distance from the sharp edge; a turned cut's does not.
    #[test]
    fn a_chamfers_edge_keeps_its_distance_and_a_turned_cuts_does_not() {
        let a = Surface::Plane { point: [0.0; 3], normal: [0.0, 0.0, 1.0] };
        let b = Surface::Plane { point: [0.0; 3], normal: [0.0, 1.0, 0.0] };
        let edge = |ds: [f64; 5]| Touch { points: ds.iter().enumerate().map(|(i, d)| [i as f64, *d, 0.0]).collect(), weights: vec![0.5, 1.0, 1.0, 1.0, 0.5], ..Touch::default() };
        assert!(steady(&edge([0.5; 5]), 0.5, &a, &b));
        assert!(steady(&edge([0.5, 0.5, 0.5, 0.52, 0.0]), 0.5, &a, &b));
        assert!(!steady(&edge([0.0, 0.8, 1.1, 0.8, 0.0]), 1.1, &a, &b));
    }

    #[test]
    fn chamfers_have_their_two_distances() {
        let b = found("chamfer");
        assert_eq!(b.blends.len(), 1, "{b:?}");
        assert!(matches!(b.blends[0].kind, BlendKind::Chamfer { d1, d2 } if (d1 - 2.0).abs() < 1e-6 && (d2 - 2.0).abs() < 1e-6), "{:?}", b.blends[0].kind);
        let b = found("two");
        let BlendKind::Chamfer { d1, d2 } = b.blends[0].kind else { panic!("{b:?}") };
        let (lo, hi) = (d1.min(d2), d1.max(d2));
        assert!((lo - 2.0).abs() < 1e-6 && (hi - 3.0).abs() < 1e-6, "{d1} {d2}");
    }

    #[test]
    fn a_short_chamfer_across_a_whole_edge_is_a_chamfer() {
        // The block 4 long: the chamfer is 2.8 wide, so its two long sides are 58% of its boundary.
        let mut soup = block("chamfer");
        soup.triangles.iter_mut().flatten().for_each(|p| p[0] *= 0.2);
        let mesh = Mesh::weld(&soup, 1e-9);
        let b = blends(&mesh, &faces::faces(&mesh));
        assert_eq!(b.blends.len(), 1, "{b:?}");
        assert!(matches!(b.blends[0].kind, BlendKind::Chamfer { d1, d2 } if (d1 - 2.0).abs() < 1e-6 && (d2 - 2.0).abs() < 1e-6), "{b:?}");
        // As wide as it is long, it is a sloped face.
        soup.triangles.iter_mut().flatten().for_each(|p| p[0] *= 0.6);
        let mesh = Mesh::weld(&soup, 1e-9);
        assert!(blends(&mesh, &faces::faces(&mesh)).blends.is_empty());
    }

    #[test]
    fn a_ribs_narrow_top_between_its_slopes_is_no_chamfer() {
        // A plate 40 by 20 by 5, a rib along it: 6 wide at its foot, 2 at its top, 2 high.
        let mut soup = Soup::default();
        let prof: [[f64; 2]; 8] = [[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [13.0, 5.0], [11.0, 7.0], [9.0, 7.0], [7.0, 5.0], [0.0, 5.0]];
        let mut tri = |a: V3, b: V3, c: V3| soup.triangles.push([a, b, c]);
        for i in 0..prof.len() {
            let (p, q) = (prof[i], prof[(i + 1) % prof.len()]);
            let (a, b, c, d) = ([0.0, p[0], p[1]], [40.0, p[0], p[1]], [40.0, q[0], q[1]], [0.0, q[0], q[1]]);
            tri(a, c, b);
            tri(a, d, c);
        }
        // The ends: the plate's (with the rib's feet on its top edge) and the rib's.
        for (x, turned) in [(0.0, false), (40.0, true)] {
            for t in [[0, 1, 2], [0, 2, 3], [0, 3, 6], [0, 6, 7], [6, 3, 4], [6, 4, 5]] {
                let [a, b, c] = t.map(|i: usize| [x, prof[i][0], prof[i][1]]);
                if turned { tri(a, c, b) } else { tri(a, b, c) }
            }
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let model = faces::faces(&mesh);
        assert_eq!(model.faces.len(), 10, "{:?}", model.faces.iter().map(|f| f.area).collect::<Vec<_>>());
        let b = blends(&mesh, &model);
        assert!(b.blends.is_empty(), "{b:?}");
    }

    /// The tip of the user's Nut3: the four edges of a pyramid, where a ball ends 1.24 r away.
    #[test]
    fn a_ball_ends_further_from_a_sharper_corner() {
        assert!((ball_ends(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]) - 1.0).abs() < 1e-9);
        let edge = |x: f64, y: f64| geom::unit([0.7 * x, 0.7 * y, -1.0]).unwrap();
        let tip = [edge(1.0, 1.0), edge(-1.0, -1.0), edge(-1.0, 1.0), edge(1.0, -1.0)];
        assert!((ball_ends(&tip) - 1.239).abs() < 1e-3, "{}", ball_ends(&tip));
        // Its rounds, of R1 and ending `d` from the tip: set back only beyond what the ball does.
        let rounds = |d: f64| tip.map(|u| Blend { face: 0, kind: BlendKind::Fillet { r: 1.0 }, supports: [0, 1], sharp_edge: vec![geom::scale(u, d), geom::scale(u, 9.0)], convex: true });
        let set_back = |b: &[Blend]| setbacks(b, &HashSet::new(), 1e-6);
        assert!(set_back(&rounds(1.24)).is_empty());
        assert_eq!(set_back(&rounds(2.0)).len(), 1);
        // No one ball touches the faces of a corner whose edges aren't even.
        assert_eq!(ball_ends(&[edge(1.0, 1.0), edge(-1.0, 0.2), edge(-0.3, 1.5), edge(1.0, -1.0)]), 1.0);
    }

    #[test]
    fn the_round_end_of_a_leg_that_narrows_is_no_fillet() {
        // A leg from 30 wide at x 0 to a round end of radius 9 about x 38, and one from 60 wide, whose
        // sides turn far enough for the round between them to be a fillet's.
        for (half, fillet) in [(15.0f64, false), (60.0, true)] {
            // The sides touch the round where its radius is square to them.
            let turn = (half / 38.0).atan() - (9.0 / half.hypot(38.0)).asin();
            let touch = std::f64::consts::FRAC_PI_2 - turn;
            let mut edge: Vec<[f64; 2]> = vec![[0.0, half]];
            edge.extend((0..=16).map(|i| touch * (1.0 - i as f64 / 16.0)).map(|t| [38.0 + 9.0 * t.cos(), 9.0 * t.sin()]));
            let quads: Vec<[[f64; 2]; 4]> = edge.windows(2).map(|w| [[w[0][0], -w[0][1]], [w[1][0], -w[1][1]], w[1], w[0]]).collect();
            let mesh = crate::recognise::tests::extruded(&quads, 4.0);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let found = blends(&mesh, &crate::faces::faces(&mesh));
            assert_eq!(!found.blends.is_empty(), fillet, "{half}: {:?}", found.blends);
        }
    }

    /// A corner torus of a 2 mm round, its points at two decimals: it runs along the flat it rests on,
    /// and across the straight round beside it.
    #[test]
    fn a_strayed_line_still_runs_along_its_support() {
        let torus = Surface::Torus { centre: [74.0, 6.0, 2.0], axis: [0.0, 0.0, 1.0], major: 4.0, minor: 2.0 };
        let touch = |points: Vec<V3>| Touch { length: 1.0, tangent: true, weights: vec![1.0; points.len()], points, ..Touch::default() };
        let quarter = |i: usize| (std::f64::consts::FRAC_PI_2 * i as f64 / 12.0).sin_cos();
        let at = |x: f64| (x * 100.0).round() / 100.0;
        let along = touch((0..=12).map(|i| [at(74.0 + 4.0 * quarter(i).1), at(6.0 - 4.0 * quarter(i).0), 0.0]).collect());
        let across = touch((0..=12).map(|i| [78.0 + 2.0 * quarter(i).0, 6.0, 2.0 - 2.0 * quarter(i).1]).collect());
        assert!(lengthwise(&torus, &along, 0.001));
        assert!(!lengthwise(&torus, &across, 0.001));
    }
}
