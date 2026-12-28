//! Sections of the STL cut here, without SolidCraft (WP2.1, decision 162): the mesh is cut by a
//! plane into closed polygons, and each polygon is read as the lines, arcs and circles a
//! designer would have drawn. A cut through a mesh always closes (each crossed edge is shared by
//! exactly two facets), so there are no gaps at small corner rounds to bridge, and no host calls.

use std::collections::HashMap;

use crate::fit;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::{Loop, P2, Seg};

/// The closed polygons where the plane through `h·d` square to `d` cuts the mesh, in the frame
/// (`x`, `y`), each counter-clockwise around material seen from `+d` (holes clockwise). `None`
/// when a polygon does not close (an open mesh).
pub fn polygons(mesh: &Mesh, d: V3, x: V3, y: V3, h: f64) -> Option<Vec<Vec<P2>>> {
    polygons_by(mesh, d, h, &|a, b, t| {
        let p = geom::add(a, geom::scale(geom::sub(b, a), t));
        [geom::dot(p, x), geom::dot(p, y)]
    })
}

/// [`polygons`], with the point drawn where the plane crosses the edge from one vertex to another, at
/// a share of its length, as `place` says.
pub fn polygons_by(mesh: &Mesh, d: V3, h: f64, place: &dyn Fn(V3, V3, f64) -> P2) -> Option<Vec<Vec<P2>>> {
    // A vertex exactly on the plane counts as above it (a symbolic shift), so each facet the
    // plane crosses has exactly two crossed edges.
    let above: Vec<bool> = mesh.vertices.iter().map(|v| geom::dot(*v, d) >= h).collect();
    let key = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
    let point = |a: u32, b: u32| -> Option<P2> {
        let (pa, pb) = (*mesh.vertices.get(a as usize)?, *mesh.vertices.get(b as usize)?);
        let (sa, sb) = (geom::dot(pa, d) - h, geom::dot(pb, d) - h);
        let t = if (sa - sb).abs() > 0.0 { (sa / (sa - sb)).clamp(0.0, 1.0) } else { 0.5 };
        Some(place(pa, pb, t))
    };
    // Each crossed facet's segment, from one crossed edge to the other, along d × n (material on
    // its left seen from +d).
    let mut next: HashMap<(u32, u32), (u32, u32)> = HashMap::new();
    // A facet of no area (an exporter's T-junction closer) has no side: its two crossed edges
    // cross at one point and are one link of the chain, either way round.
    let mut same: HashMap<(u32, u32), Vec<(u32, u32)>> = HashMap::new();
    for (t, ids) in mesh.triangles.iter().enumerate() {
        let side = |v: u32| above.get(v as usize).copied().unwrap_or(false);
        // Round the facet in its own (outward) order: the cut runs from the edge that goes from
        // above the plane to below it, to the edge that comes back up; so material is on its
        // left seen from +d. Taken from the order, not from the normal, which says nothing on a
        // sliver.
        let mut down = None;
        let mut up = None;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            let (a, b) = (ids[i], ids[j]);
            match (side(a), side(b)) {
                (true, false) => down = Some(key(a, b)),
                (false, true) => up = Some(key(a, b)),
                _ => {}
            }
        }
        let (Some(from), Some(to)) = (down, up) else { continue };
        if mesh.normal_area(t).is_none() {
            same.entry(from).or_default().push(to);
            same.entry(to).or_default().push(from);
            continue;
        }
        next.insert(from, to);
    }
    let mut out = Vec::new();
    let mut seen: std::collections::HashSet<(u32, u32)> = std::collections::HashSet::new();
    let mut starts: Vec<(u32, u32)> = next.keys().copied().collect();
    starts.sort_unstable();
    for start in starts {
        if seen.contains(&start) {
            continue;
        }
        let mut poly = Vec::new();
        let mut at = start;
        loop {
            if !seen.insert(at) {
                if at != start {
                    return None;
                }
                break;
            }
            poly.push(point(at.0, at.1)?);
            at = match next.get(&at) {
                Some(n) => *n,
                None => follow_same(&at, &next, &same)?,
            };
        }
        // Points closer than a nanometre are one, the last and the first too (a loop that comes
        // back to its start through a facet of no area repeats it, and the repeat, with no length
        // to its neighbour, would read as straight and take the corner with it).
        let same_point = |a: &P2, b: &P2| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9;
        poly.dedup_by(|a, b| same_point(a, b));
        while poly.len() > 1 && poly.first().zip(poly.last()).is_some_and(|(a, b)| same_point(a, b)) {
            poly.pop();
        }
        if poly.len() >= 3 {
            out.push(poly);
        }
    }
    Some(out)
}

/// The next link after `at` across facets of no area: the edge they join it to whose own link
/// goes on (returned itself, so the walk marks it as used and never starts from it again).
fn follow_same(at: &(u32, u32), next: &HashMap<(u32, u32), (u32, u32)>, same: &HashMap<(u32, u32), Vec<(u32, u32)>>) -> Option<(u32, u32)> {
    let mut seen = vec![*at];
    let mut todo = vec![*at];
    while let Some(e) = todo.pop() {
        for o in same.get(&e).into_iter().flatten() {
            if seen.contains(o) {
                continue;
            }
            if next.contains_key(o) {
                return Some(*o);
            }
            seen.push(*o);
            todo.push(*o);
        }
    }
    None
}

fn dist(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn line_dist(p: P2, a: P2, b: P2) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = dx.hypot(dy);
    if l <= 0.0 {
        return dist(p, a);
    }
    ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / l
}

/// Whether the points `pts[i..=j]` lie within `band` of the chord from `pts[i]` to `pts[j]`.
fn straight(pts: &[P2], band: f64) -> bool {
    let (Some(&a), Some(&b)) = (pts.first(), pts.last()) else { return false };
    pts.iter().all(|p| line_dist(*p, a, b) <= band)
}

/// The circle through `pts` (at least 3, turning one way, within `band` of it), and whether it
/// runs counter-clockwise.
fn arc(pts: &[P2], band: f64) -> Option<(P2, f64, bool)> {
    if pts.len() < 3 {
        return None;
    }
    let (c, r) = fit::circle_fit(pts)?;
    if pts.iter().any(|p| (dist(*p, c) - r).abs() > band) {
        return None;
    }
    // A mesh cuts a curve into pieces of about one length, less where the cut crosses a facet's
    // diagonal close to a vertex. Three points always fit some circle, and one through a long
    // straight side and the ends of the rounds beside it (a huge radius) is not a curve of the
    // part: no piece may be much longer than the run's typical (lower median) piece.
    if !even_pieces(pts) {
        return None;
    }
    // Every step turns the same way about the centre, and the whole run under a full turn.
    let ang = |p: P2| (p[1] - c[1]).atan2(p[0] - c[0]);
    let mut sweep = 0.0;
    let mut sign = 0.0f64;
    for w in pts.windows(2) {
        let mut s = ang(w[1]) - ang(w[0]);
        if s > std::f64::consts::PI {
            s -= std::f64::consts::TAU;
        } else if s < -std::f64::consts::PI {
            s += std::f64::consts::TAU;
        }
        if s.abs() < 1e-12 {
            continue;
        }
        if sign != 0.0 && s.signum() != sign {
            return None;
        }
        sign = s.signum();
        sweep += s;
    }
    (sign != 0.0 && sweep.abs() < std::f64::consts::TAU - 1e-6).then_some((c, r, sign > 0.0))
}

/// Whether no piece of the run `pts` is much longer than its typical (lower median) piece.
fn even_pieces(pts: &[P2]) -> bool {
    let mut lengths: Vec<f64> = pts.windows(2).map(|w| dist(w[0], w[1])).collect();
    lengths.sort_by(f64::total_cmp);
    match (lengths.get(lengths.len().saturating_sub(1) / 2), lengths.last()) {
        (Some(typical), Some(long)) => *long <= 3.0 * typical,
        _ => false,
    }
}

/// The polygon's turning at each point, in radians (0 on a straight run).
fn turning(pts: &[P2]) -> Vec<f64> {
    let n = pts.len();
    (0..n)
        .map(|i| {
            let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs()
        })
        .collect()
}

/// A sharp corner: the outline turns more than this at one point (a rounded corner turns a
/// little at each of its facets).
const CORNER: f64 = 0.35;

/// A turn over this is a corner even where its neighbours turn as much: a round in facets of
/// more than about 43° each is not one a mesh exporter makes, and a 45° chamfer's two turns are
/// corners.
const SHARP: f64 = 0.75;

/// The polygon's sharp corners. A coarse round turns as much at each of its facets as a corner
/// does (plate-holes' R5 corners in 22.5° facets turn 0.39 at each point), but its neighbours turn
/// the same way too; a corner's neighbours do not.
fn corners(pts: &[P2]) -> Vec<bool> {
    let n = pts.len();
    let signed: Vec<f64> = (0..n)
        .map(|i| {
            let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
            (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1])
        })
        .collect();
    (0..n)
        .map(|i| {
            let t = signed[i];
            let rounds_on = |j: usize| signed[j].signum() == t.signum() && signed[j].abs() >= 0.4 * t.abs();
            t.abs() > SHARP || (t.abs() > CORNER && !rounds_on((i + n - 1) % n) && !rounds_on((i + 1) % n))
        })
        .collect()
}

/// A point turning less than this (radians) lies on a straight run: a real curve would need
/// 60,000 facets round to turn so little at each.
const STRAIGHT: f64 = 1e-4;

/// Read one closed polygon as lines, arcs or one circle, each within `band` of its points: a
/// polygon on one circle is a circle; else it is cut at its sharp corners, and each run between
/// them taken greedily as the longest line or arc that fits from where it starts. The ends of
/// the pieces are polygon points, so the loop is closed.
pub fn read_loop(pts: &[P2], band: f64) -> Loop {
    // Points in line with their neighbours go: where the cut crosses a facet's diagonal it adds
    // a point on the chord between two of the wall's own vertices, which says nothing and lies
    // off an arc's circle by the facet's sag.
    let mut pts: Vec<P2> = pts.to_vec();
    // A polygon given closed (its first point again at the end) is the same polygon.
    while pts.len() > 1 && pts.first() == pts.last() {
        pts.pop();
    }
    loop {
        let turn = turning(&pts);
        let keep: Vec<P2> = pts.iter().zip(&turn).filter(|(_, t)| **t > STRAIGHT).map(|(p, _)| *p).collect();
        if keep.len() == pts.len() || keep.len() < 3 {
            break;
        }
        pts = keep;
    }
    let pts = &pts[..];
    let n = pts.len();
    // A faceted circle: many even pieces, none turning like a corner. The corners of a square
    // with equal chamfers (golden chamfered-cube) lie on one circle too.
    let closed: Vec<P2> = pts.iter().chain(pts.first()).copied().collect();
    if n >= 8
        && even_pieces(&closed)
        && turning(pts).iter().all(|t| *t <= SHARP)
        && let Some((c, r)) = fit::circle_fit(pts)
        && pts.iter().all(|p| (dist(*p, c) - r).abs() <= band)
    {
        return Loop { segs: vec![Seg::Circle { c, r }] };
    }
    let sharp = corners(pts);
    // Start at a sharp corner, else where the longest piece starts (a straight side, not the
    // middle of a round).
    let first = (0..n)
        .find(|&i| sharp[i])
        .unwrap_or_else(|| (0..n).max_by(|&a, &b| dist(pts[a], pts[(a + 1) % n]).total_cmp(&dist(pts[b], pts[(b + 1) % n]))).unwrap_or(0));
    let ring: Vec<P2> = (0..=n).map(|k| pts[(first + k) % n]).collect();
    let corner: Vec<bool> = (0..=n).map(|k| k == 0 || k == n || sharp[(first + k) % n]).collect();
    // Pieces as (is an arc, first point, last point) on `ring`.
    let mut pieces: Vec<(bool, usize, usize)> = Vec::new();
    let mut i = 0;
    while i < n {
        // The run ends at the next sharp corner.
        let end = (i + 1..=n).find(|&k| corner[k]).unwrap_or(n);
        // The longest line from i, and the longest arc.
        let mut line_to = i + 1;
        while line_to < end && straight(&ring[i..=line_to + 1], band) {
            line_to += 1;
        }
        let mut arc_to = i;
        let mut arc_fit = None;
        let mut j = i + 2;
        while j <= end {
            match arc(&ring[i..=j], band) {
                Some(f) => {
                    arc_to = j;
                    arc_fit = Some(f);
                    j += 1;
                }
                // A circle fit can fail on three points and fit on more: try a little further.
                None if j < i + 4 => j += 1,
                None => break,
            }
        }
        match arc_fit {
            Some(_) if arc_to > line_to => {
                pieces.push((true, i, arc_to));
                i = arc_to;
            }
            _ => {
                pieces.push((false, i, line_to));
                i = line_to;
            }
        }
    }
    tidy(&ring, &corner, &mut pieces, band);
    let mut segs: Vec<Seg> = pieces
        .iter()
        .map(|&(is_arc, a, b)| match arc(&ring[a..=b], band) {
            Some((c, r, ccw)) if is_arc => Seg::Arc { c, r, a: ring[a], b: ring[b], ccw },
            _ => Seg::Line { a: ring[a], b: ring[b] },
        })
        .collect();
    true_up(&mut segs, band);
    Loop { segs }
}

/// Each end of an arc moved onto its circle, and the piece beside it with it. An arc's ends are
/// polygon points, within the band of the fitted circle but not on it, and SolidCraft draws an
/// arc from its centre, start and end with the start's radius: the end then moves, the loop opens,
/// and the sketch has no closed profile (perno stond's base). Where two arcs meet, the point goes
/// to where their circles cross nearest it. Two circles that run into each other smoothly often miss
/// by a few hundredths, or cross far along from the point: it then goes halfway between them, and each
/// arc's centre moves until the arc passes through both its ends (18 DP's engraved letters).
fn true_up(segs: &mut [Seg], band: f64) {
    let n = segs.len();
    let circle = |s: &Seg| if let Seg::Arc { c, r, .. } = s { Some((*c, *r)) } else { None };
    let onto = |(c, r): (P2, f64), p: P2| {
        let d = dist(p, c);
        if d > 0.0 { [c[0] + (p[0] - c[0]) * r / d, c[1] + (p[1] - c[1]) * r / d] } else { p }
    };
    for k in 0..n {
        let (Some(here), Some(next)) = (segs.get(k), segs.get((k + 1) % n)) else { continue };
        let p = match here {
            Seg::Line { b, .. } | Seg::Arc { b, .. } => *b,
            Seg::Circle { .. } => continue,
        };
        let q = match (circle(here), circle(next)) {
            (None, None) => continue,
            (Some(a), None) | (None, Some(a)) => onto(a, p),
            (Some(a), Some(b)) => crossing(a, b, p).filter(|q| dist(*q, p) <= band).unwrap_or_else(|| {
                let (q, t) = (onto(a, p), onto(b, p));
                [0.5 * (q[0] + t[0]), 0.5 * (q[1] + t[1])]
            }),
        };
        if let Some(Seg::Line { b, .. } | Seg::Arc { b, .. }) = segs.get_mut(k) {
            *b = q;
        }
        if let Some(Seg::Line { a, .. } | Seg::Arc { a, .. }) = segs.get_mut((k + 1) % n) {
            *a = q;
        }
    }
    for s in segs {
        if let Seg::Arc { c, r, a, b, .. } = s
            && (dist(*c, *a) - *r).abs().max((dist(*c, *b) - *r).abs()) > 1e-9
        {
            // The point nearest the centre that is as far from one end as from the other.
            let (l, m) = (dist(*a, *b), [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]);
            if l > 0.0 {
                let u = [(a[1] - b[1]) / l, (b[0] - a[0]) / l];
                let t = (c[0] - m[0]) * u[0] + (c[1] - m[1]) * u[1];
                *c = [m[0] + t * u[0], m[1] + t * u[1]];
                *r = dist(*c, *a);
            }
        }
    }
}

/// Where two circles cross, the point nearest `p`.
fn crossing((c0, r0): (P2, f64), (c1, r1): (P2, f64), p: P2) -> Option<P2> {
    let d = dist(c0, c1);
    if d <= 0.0 || d > r0 + r1 || d < (r0 - r1).abs() {
        return None;
    }
    let a = (r0 * r0 - r1 * r1 + d * d) / (2.0 * d);
    let h = (r0 * r0 - a * a).max(0.0).sqrt();
    let (ux, uy) = ((c1[0] - c0[0]) / d, (c1[1] - c0[1]) / d);
    let m = [c0[0] + a * ux, c0[1] + a * uy];
    let (s, t) = ([m[0] - h * uy, m[1] + h * ux], [m[0] + h * uy, m[1] - h * ux]);
    Some(if dist(s, p) <= dist(t, p) { s } else { t })
}

/// The greedy read's pieces, tidied: neighbours that are one arc together (not across a sharp
/// corner) become that arc, and where a line meets an arc the boundary moves onto the arc's
/// tangent point. A line grown greedily takes the round's first point when it is within the band
/// of the line (plate-holes' sides: 0.019 mm), and the round then reads as an arc and a short line.
fn tidy(ring: &[P2], corner: &[bool], pieces: &mut Vec<(bool, usize, usize)>, band: f64) {
    let mut k = 0;
    while k + 1 < pieces.len() {
        let ((_, a, m), (_, _, b)) = (pieces[k], pieces[k + 1]);
        if !corner[m] && arc(&ring[a..=b], band).is_some() {
            pieces[k] = (true, a, b);
            pieces.remove(k + 1);
            k = k.saturating_sub(1);
        } else {
            k += 1;
        }
    }
    let on = |c: P2, r: f64, p: P2| (dist(p, c) - r).abs() <= 0.25 * band;
    for k in 0..pieces.len().saturating_sub(1) {
        let ((arc0, a, m), (arc1, _, b)) = (pieces[k], pieces[k + 1]);
        if corner[m] {
            continue;
        }
        let mut m = m;
        if !arc0 && arc1 {
            // A line then an arc: give the arc the line's last points that lie on its circle.
            while m > a + 1 {
                match arc(&ring[m - 1..=b], band) {
                    Some((c, r, _)) if on(c, r, ring[m - 1]) => m -= 1,
                    _ => break,
                }
            }
        } else if arc0 && !arc1 {
            while m + 1 < b {
                match arc(&ring[a..=m + 1], band) {
                    Some((c, r, _)) if on(c, r, ring[m + 1]) => m += 1,
                    _ => break,
                }
            }
        }
        pieces[k].2 = m;
        pieces[k + 1].1 = m;
    }
}

/// The section of the mesh at height `h` along `d`, read as loops (see [`read_loop`]); `None`
/// when the cut does not close or crosses nothing.
pub fn section(mesh: &Mesh, d: V3, x: V3, y: V3, h: f64, band: f64) -> Option<Vec<Loop>> {
    let polys = polygons(mesh, d, x, y, h)?;
    if polys.is_empty() {
        return None;
    }
    // A loop smaller than the band squared is a sliver where the plane grazes an edge, not a
    // shape anyone drew.
    let loops: Vec<Loop> = polys.iter().filter(|p| shoelace(p).abs() >= band * band).map(|p| read_loop(p, band)).collect();
    (!loops.is_empty()).then_some(loops)
}

fn shoelace(p: &[P2]) -> f64 {
    p.iter().zip(p.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stl::Soup;

    fn weld(tris: Vec<[V3; 3]>) -> Mesh {
        Mesh::weld(&Soup { triangles: tris, ascii: false }, 1e-9)
    }

    #[test]
    fn two_arcs_whose_circles_miss_each_other_meet_at_one_point() {
        // An S: the circles are 0.03 apart, then 0.03 into each other, where they cross 0.27 off.
        for gap in [0.03, -0.03] {
            let (r, far, m) = (5.0, 10.0 + gap, 5.0 + 0.5 * gap);
            let mut segs = vec![
                Seg::Arc { c: [0.0, 0.0], r, a: [0.0, 5.0], b: [m, 0.0], ccw: false },
                Seg::Arc { c: [far, 0.0], r, a: [m, 0.0], b: [far, -5.0], ccw: true },
                Seg::Line { a: [far, -5.0], b: [0.0, -5.0] },
                Seg::Line { a: [0.0, -5.0], b: [0.0, 5.0] },
            ];
            true_up(&mut segs, 0.025);
            for (k, s) in segs.iter().enumerate() {
                assert!(dist(s.end(), segs[(k + 1) % 4].start()) < 1e-9, "{gap}: {segs:?}");
                if let Seg::Arc { c, r, a, b, .. } = s {
                    assert!((dist(*c, *a) - r).abs() < 1e-9 && (dist(*c, *b) - r).abs() < 1e-9, "{gap}: {segs:?}");
                    assert!((r - 5.0).abs() < 0.03, "{gap}: {segs:?}");
                }
            }
            assert!(dist(segs[0].end(), [m, 0.0]) < 0.03, "{gap}: {segs:?}");
        }
    }

    /// A prism of the polygon `pts` (counter-clockwise) from z = 0 to 10, closed with fans.
    fn prism(pts: &[P2], hole: Option<&[P2]>) -> Mesh {
        let mut tris = Vec::new();
        let p3 = |p: P2, z: f64| [p[0], p[1], z];
        let mut wall = |pts: &[P2], flip: bool| {
            let n = pts.len();
            for i in 0..n {
                let (a, b) = (pts[i], pts[(i + 1) % n]);
                let (a, b) = if flip { (b, a) } else { (a, b) };
                tris.push([p3(a, 0.0), p3(b, 0.0), p3(b, 10.0)]);
                tris.push([p3(a, 0.0), p3(b, 10.0), p3(a, 10.0)]);
            }
        };
        wall(pts, false);
        if let Some(h) = hole {
            wall(h, true);
        }
        // Caps: not needed for the cut (the plane at z = 5 crosses only walls), and a welded
        // mesh need not be closed for `polygons`.
        weld(tris)
    }

    fn rounded_rect() -> Vec<P2> {
        // 40 × 20 with R5 corners, each arc in 8 pieces.
        let mut pts = Vec::new();
        let corners = [([35.0, 5.0], -90.0), ([35.0, 15.0], 0.0), ([5.0, 15.0], 90.0), ([5.0, 5.0], 180.0)];
        for (c, start) in corners {
            for k in 0..=8 {
                let a = (start + 90.0 * k as f64 / 8.0f64).to_radians();
                pts.push([c[0] + 5.0 * a.cos(), c[1] + 5.0 * a.sin()]);
            }
        }
        pts
    }

    #[test]
    fn a_rounded_rectangle_reads_as_four_lines_and_four_arcs() {
        let mesh = prism(&rounded_rect(), None);
        let loops = section(&mesh, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 5.0, 1e-3).expect("closes");
        assert_eq!(loops.len(), 1);
        let lines = loops[0].segs.iter().filter(|s| matches!(s, Seg::Line { .. })).count();
        let arcs: Vec<f64> = loops[0].segs.iter().filter_map(|s| if let Seg::Arc { r, .. } = s { Some(*r) } else { None }).collect();
        assert_eq!(lines, 4, "{:?}", loops[0].segs);
        assert_eq!(arcs.len(), 4, "{:?}", loops[0].segs);
        assert!(arcs.iter().all(|r| (r - 5.0).abs() < 1e-6));
        assert!((loops[0].area() - (800.0 - (4.0 - std::f64::consts::PI) * 25.0)).abs() < 1.0);
        assert!(loops[0].signed_area() > 0.0);
    }

    #[test]
    fn a_hole_reads_as_a_circle_wound_the_other_way() {
        let square = [[0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];
        let hole: Vec<P2> = (0..32).map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 32.0;
            [10.0 + 4.0 * a.cos(), 10.0 + 4.0 * a.sin()]
        }).collect();
        let mesh = prism(&square, Some(&hole));
        let polys = polygons(&mesh, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 5.0).expect("closes");
        assert_eq!(polys.len(), 2);
        let area = |p: &[P2]| 0.5 * (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a[0] * b[1] - a[1] * b[0] }).sum::<f64>();
        let mut areas: Vec<f64> = polys.iter().map(|p| area(p)).collect();
        areas.sort_by(f64::total_cmp);
        assert!(areas[0] < 0.0 && areas[1] > 0.0, "{areas:?}");
        let loops = section(&mesh, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 5.0, 1e-3).expect("closes");
        let circle = loops.iter().find_map(|l| l.circle()).expect("a circle");
        assert!((circle.1 - 4.0).abs() < 0.05 && dist(circle.0, [10.0, 10.0]) < 1e-6);
        let square = loops.iter().find(|l| l.circle().is_none()).expect("the square");
        assert_eq!(square.segs.len(), 4);
    }

    #[test]
    fn a_t_junction_closed_by_a_facet_of_no_area_still_closes() {
        // A 20 × 20 square prism whose second wall is split at a point M on its vertical edge
        // at b, so the first wall's long edge b0-b10 meets two short ones, joined by a facet of
        // no area (b0, M, b10), as exporters close T-junctions (Dyson V7 wall mount).
        let (a, b, c, e) = ([0.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]);
        let p3 = |p: P2, z: f64| [p[0], p[1], z];
        let m = p3(b, 7.0);
        let mut tris = vec![
            [p3(a, 0.0), p3(b, 0.0), p3(b, 10.0)],
            [p3(a, 0.0), p3(b, 10.0), p3(a, 10.0)],
            [p3(b, 0.0), p3(c, 0.0), m],
            [m, p3(c, 0.0), p3(c, 10.0)],
            [m, p3(c, 10.0), p3(b, 10.0)],
            [p3(b, 0.0), m, p3(b, 10.0)],
        ];
        for (u, v) in [(c, e), (e, a)] {
            tris.push([p3(u, 0.0), p3(v, 0.0), p3(v, 10.0)]);
            tris.push([p3(u, 0.0), p3(v, 10.0), p3(u, 10.0)]);
        }
        let mesh = weld(tris);
        for h in [3.0, 5.0, 8.0, 9.0] {
            let polys = polygons(&mesh, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], h).expect("closes");
            assert_eq!(polys.len(), 1, "at {h}: {polys:?}");
            assert!((shoelace(&polys[0]) - 400.0).abs() < 1e-9, "at {h}: {polys:?}");
        }
    }

    #[test]
    fn a_polygon_given_closed_keeps_its_first_corner() {
        // The L of golden side-profile, its first point repeated at the end: the repeat, with no
        // length to its neighbour, once read as straight and took the corner at (8, 25) with it.
        let l = [[8.0, 25.0], [0.0, 25.0], [0.0, 0.0], [30.0, 0.0], [30.0, 5.0], [8.0, 5.0], [8.0, 15.0], [8.0, 25.0]];
        let segs = read_loop(&l, 0.025).segs;
        assert_eq!(segs.len(), 6, "{segs:?}");
        assert!(segs.iter().all(|s| matches!(s, Seg::Line { .. })));
        assert!(segs.iter().any(|s| matches!(s, Seg::Line { a, .. } if *a == [8.0, 25.0])), "{segs:?}");
    }

    #[test]
    fn a_square_with_equal_chamfers_is_not_a_circle() {
        // Golden chamfered-cube: its eight corners lie on one circle.
        let c = 5.0;
        let oct = [[c, 0.0], [30.0 - c, 0.0], [30.0, c], [30.0, 30.0 - c], [30.0 - c, 30.0], [c, 30.0], [0.0, 30.0 - c], [0.0, c]];
        let segs = read_loop(&oct, 0.025).segs;
        assert_eq!(segs.len(), 8, "{segs:?}");
        assert!(segs.iter().all(|s| matches!(s, Seg::Line { .. })), "{segs:?}");
    }

    #[test]
    fn every_arc_end_lies_on_its_circle() {
        // The round of a rounded rectangle cut where its points stagger off the circle, as an
        // exporter's do: the arc's ends must be on its circle, or SolidCraft opens the loop.
        let mut pts = rounded_rect();
        for (i, p) in pts.iter_mut().enumerate() {
            let wobble = if i % 2 == 0 { 0.004 } else { -0.004 };
            p[0] += wobble;
        }
        let segs = read_loop(&pts, 0.025).segs;
        for (k, s) in segs.iter().enumerate() {
            if let Seg::Arc { c, r, a, b, .. } = s {
                assert!((dist(*a, *c) - r).abs() < 1e-9 && (dist(*b, *c) - r).abs() < 1e-9, "{k}: {s:?}");
            }
            let end = match s { Seg::Line { b, .. } | Seg::Arc { b, .. } => *b, Seg::Circle { .. } => continue };
            let next = match &segs[(k + 1) % segs.len()] { Seg::Line { a, .. } | Seg::Arc { a, .. } => *a, Seg::Circle { .. } => continue };
            assert!(dist(end, next) < 1e-12, "gap after {k}");
        }
    }
}
