//! Bosses on a round wall whose underside slants out from it (decision 9-p17.8), so that they print
//! without support: the underside is a cone about the wall's axis. Such a boss is drawn from the
//! level where the slant leaves the wall, and what is under the slant is cut away by a turned slot.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, Seg};
use crate::program::Plane;
use crate::surface::Surface;

use super::revolve::RevolveShape;
use super::{CAP_COS, Candidate, Kind, Part, Shape};

/// How far the slot reaches past the boss at each side, in degrees, and outside it, in mm.
const PAST_DEG: f64 = 2.0;
const PAST: f64 = 0.5;

/// Lengthens the bosses of `all` that stand on a slanted underside to where it starts, and returns
/// the slots that cut the undersides.
pub(super) fn undercuts(part: &Part, all: &mut [Candidate]) -> Vec<Candidate> {
    let mut axes: Vec<(V3, V3)> = Vec::new();
    for c in all.iter() {
        if let Shape::Revolve(r) = &c.shape
            && c.kind == Kind::Revolve
            && !axes.iter().any(|(o, d)| geom::norm(geom::sub(*o, r.origin)) < 1e-6 && geom::dot(*d, r.dir) > 1.0 - 1e-9)
        {
            axes.push((r.origin, r.dir));
        }
    }
    let mut out = Vec::new();
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f) && matches!(part.surface(f), Some(Surface::Cone { .. }))) {
        if let Some(cut) = axes.iter().find_map(|&(o, d)| undercut(part, all, f, o, d)) {
            out.push(cut);
        }
    }
    out
}

/// The slot under cone face `f`, when it is the underside of a boss about the axis through `o`
/// along `d`.
fn undercut(part: &Part, all: &mut [Candidate], f: u32, o: V3, d: V3) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let across = |p: V3| {
        let w = geom::sub(p, o);
        geom::sub(w, geom::scale(d, geom::dot(w, d)))
    };
    let rh = |p: V3| [geom::norm(across(p)), geom::dot(geom::sub(p, o), d)];
    // Its trace: the line from its innermost point to its outermost.
    let verts = part.verts.get(f as usize)?;
    let a = verts.iter().map(|p| rh(*p)).min_by(|x, y| x[0].total_cmp(&y[0]))?;
    let b = verts.iter().map(|p| rh(*p)).max_by(|x, y| x[0].total_cmp(&y[0]))?;
    let slope = (b[1] - a[1]) / (b[0] - a[0]);
    if b[0] - a[0] <= 2.0 * tol || !slope.is_finite() || slope.abs() < 0.1 || verts.iter().map(|p| rh(*p)).any(|q| (a[1] + slope * (q[0] - a[0]) - q[1]).abs() > tol) {
        return None;
    }
    // The bosses whose sides end on it, growing the way it slants.
    let sides: Vec<u32> = part.sharp.neighbours(f).into_iter().filter(|(_, k)| *k == EdgeKind::Convex).map(|x| x.0).collect();
    let grows = |c: &Candidate| match &c.shape {
        Shape::Prism(p) if c.kind == Kind::Boss && p.adds && geom::dot(p.frame.normal, d).abs() >= CAP_COS => p.to.map(|t| (t - p.sketch).signum() * geom::dot(p.frame.normal, d).signum()),
        _ => None,
    };
    let mine: Vec<usize> = (0..all.len()).filter(|&i| grows(&all[i]).is_some_and(|s| s == slope.signum()) && all[i].walls.iter().filter(|w| sides.contains(&w.face)).count() >= 2).collect();
    let boss = mine.iter().copied().max_by(|&i, &j| height(&all[i]).total_cmp(&height(&all[j])))?;
    // The turn it takes, about its middle.
    let m = geom::unit(verts.iter().filter_map(|p| geom::unit(across(*p))).fold([0.0; 3], geom::add))?;
    let side = geom::cross(d, m);
    let half = verts.iter().map(|p| geom::dot(across(*p), side).atan2(geom::dot(across(*p), m)).abs()).fold(0.0, f64::max).to_degrees();
    let half = (half + PAST_DEG).ceil();
    if half > 60.0 {
        return None;
    }
    // From where it leaves the wall to past the boss's outside, all of it empty.
    let r = (b[0] + PAST).ceil();
    let tip = [r, a[1] + slope * (r - a[0])];
    let points = [a, tip, [r, a[1]]];
    let empty = |deg: f64| {
        let t = deg.to_radians();
        let x = geom::add(geom::scale(m, t.cos()), geom::scale(side, t.sin()));
        let inside = |q: [f64; 2]| part.mesh.contains(geom::add(o, geom::add(geom::scale(x, q[0]), geom::scale(d, q[1]))));
        // Near its three corners and in its middle.
        (0..4).all(|k| {
            let w = |i: usize| if k == 3 { 1.0 / 3.0 } else if i == k { 0.9 } else { 0.05 };
            !inside([0, 1].map(|j| (0..3).map(|i| w(i) * points[i][j]).sum()))
        })
    };
    if ![-1.0, -0.5, 0.0, 0.5, 1.0].iter().all(|k| empty(k * (half - 0.1))) {
        return None;
    }
    for &i in &mine {
        // A boss drawn over its outer end alone (a slice of it) stays as it is.
        if height(&all[i]) < height(&all[boss]) - tol {
            continue;
        }
        let c = &mut all[i];
        let Shape::Prism(p) = &mut c.shape else { continue };
        let foot = geom::dot(geom::add(o, geom::scale(d, a[1])), p.frame.normal);
        let up = p.to.is_some_and(|t| t > p.sketch);
        if up == (foot < p.sketch) {
            for w in &mut c.walls {
                if up && (w.lo - p.sketch).abs() <= tol {
                    w.lo = foot;
                } else if !up && (w.hi - p.sketch).abs() <= tol {
                    w.hi = foot;
                }
            }
            p.sketch = foot;
        }
    }
    let mut lp = Loop { segs: (0..3).map(|i| Seg::Line { a: points[i], b: points[(i + 1) % 3] }).collect() };
    if lp.signed_area() < 0.0 {
        lp = lp.reversed();
    }
    Some(Candidate {
        kind: Kind::Pocket,
        shape: Shape::Revolve(RevolveShape {
            plane: Plane::Frame { origin: o, x_dir: m, y_dir: d },
            x: m,
            y: d,
            loops: vec![lp],
            origin: o,
            dir: d,
            up: true,
            angle: Some(2.0 * half),
            adds: false,
            radial: m,
            branch: false,
            opening: None,
        }),
        faces: vec![f],
        walls: Vec::new(),
        // Nothing to cut without the boss.
        needs: all[boss].faces.clone(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// How far a boss reaches along its direction.
fn height(c: &Candidate) -> f64 {
    if let Shape::Prism(p) = &c.shape { p.to.map_or(0.0, |t| (t - p.sketch).abs()) } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A post (radius 10, 30 high) with a boss over 30° of its side: out to radius 16, its top 20
    /// high, its underside a slant of 45° from the post at 10 to its outside at 16.
    fn post() -> crate::mesh::Mesh {
        const N: usize = 120;
        let step = std::f64::consts::TAU / N as f64;
        let at = |i: usize, [r, z]: [f64; 2]| [r * (step * (i % N) as f64).cos(), r * (step * (i % N) as f64).sin(), z];
        let mut soup = crate::stl::Soup::default();
        let boss = [[10.0, 10.0], [16.0, 16.0], [16.0, 20.0], [10.0, 20.0]];
        for i in 0..N {
            let mut row = vec![[0.0, 0.0], [10.0, 0.0]];
            if i < 10 { row.extend(boss) } else { row.extend([boss[0], boss[3]]) }
            row.extend([[10.0, 30.0], [0.0, 30.0]]);
            for w in row.windows(2) {
                let (p, q) = (w[0], w[1]);
                for t in [[at(i, p), at(i + 1, p), at(i + 1, q)], [at(i, p), at(i + 1, q), at(i, q)]] {
                    if geom::norm(geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]))) > 1e-9 {
                        soup.triangles.push(t);
                    }
                }
            }
        }
        for (i, back) in [(0, false), (10, true)] {
            for k in [1, 2] {
                let t = [at(i, boss[0]), at(i, boss[k]), at(i, boss[k + 1])];
                soup.triangles.push(if back { [t[0], t[2], t[1]] } else { t });
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_boss_with_a_slanted_underside_starts_at_its_foot_and_is_cut_below() {
        let mesh = post();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, ..) = crate::assemble::chosen_tree(&mesh, 0.05, u64::MAX, Some(crate::assemble::search::WORK), "Post");
        let ids: Vec<&str> = tree.program.features.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["Base", "Boss 1", "Slot 1"]);
        let value = |name: &str| tree.program.parameters.iter().find(|p| p.name == name).map(|p| p.value);
        assert_eq!(value("boss_1_height"), Some(10.0));
        let (off, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(off.volume_share < 0.002 && tree.explained > 0.99, "{off:?}, {} explained", tree.explained);
    }
}
