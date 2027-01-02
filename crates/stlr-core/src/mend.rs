//! Small faults of an STL's mesh, mended where there is only one way to do it (#432): a triangle
//! that is there twice, one that faces the wrong way, points that don't quite meet, a small hole.
//! A closed mesh is left as it is, and a real opening stays open.

use std::collections::{BTreeMap, HashMap};

use crate::geom::{self, V3};
use crate::mesh::Mesh;

/// The largest hole that is closed, as a share of the mesh's surface.
const HOLE_SHARE: f64 = 1e-3;

/// The edges of the longest loop that is closed: the work grows with their cube.
const LOOP: usize = 64;

/// The edges of the longest loop that is closed without being flat or a crack.
const SHORT: usize = 8;

/// A loop is a crack where its area is at most this share of its length squared (a circle's is 0.08).
const CRACK: f64 = 1e-3;

/// What was mended.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mended {
    /// The triangles taken away: copies of another.
    pub copies: usize,
    /// The triangles turned to face the way their neighbours do.
    pub turned: usize,
    /// The points moved onto another beside them.
    pub joined: usize,
    pub holes: Vec<Opening>,
}

impl Mended {
    pub fn nothing(&self) -> bool {
        *self == Mended::default()
    }
}

/// A loop of open edges.
#[derive(Debug, Clone, PartialEq)]
pub struct Opening {
    pub edges: usize,
    /// The middle of its box, and the box's sides.
    pub at: V3,
    pub size: V3,
    /// The least area that closes it; `None` where it is too long to tell.
    pub area: Option<f64>,
}

/// Mends `mesh` as far as that takes no guess. Points of open edges closer than `near` are one.
pub fn mend(mesh: &mut Mesh, near: f64) -> Mended {
    let mut done = Mended::default();
    if mesh.stats().closed() {
        return done;
    }
    done.copies = drop_copies(mesh);
    done.turned = turn_flipped(mesh);
    done.joined = join_points(mesh, near);
    done.holes = close_holes(mesh);
    done
}

/// The openings of `mesh`, the longest first.
pub fn openings(mesh: &Mesh) -> Vec<Opening> {
    let mut out: Vec<Opening> = loops(mesh).iter().map(|l| opening(mesh, l, fill(mesh, l).map(|f| f.1))).collect();
    out.sort_by(|a, b| geom::norm(b.size).total_cmp(&geom::norm(a.size)));
    out
}

fn key(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

fn sides(t: [u32; 3]) -> [(u32, u32); 3] {
    [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]
}

fn users(mesh: &Mesh) -> HashMap<(u32, u32), u32> {
    let mut out = HashMap::with_capacity(mesh.triangles.len() * 3 / 2);
    for (a, b) in mesh.triangles.iter().flat_map(|t| sides(*t)) {
        *out.entry(key(a, b)).or_insert(0) += 1;
    }
    out
}

/// Takes away the copies of a triangle: all but one where the faces beside it need one, and all of
/// them where the faces beside them close without it. So go the two back to back that rounding folds
/// flat onto the faces beside them: their last side is one only they have (decision 556-p19.1).
fn drop_copies(mesh: &mut Mesh) -> usize {
    let mut same: BTreeMap<[u32; 3], Vec<usize>> = BTreeMap::new();
    for (k, t) in mesh.triangles.iter().enumerate() {
        let mut ids = *t;
        ids.sort_unstable();
        same.entry(ids).or_default().push(k);
    }
    same.retain(|_, all| all.len() > 1);
    if same.is_empty() {
        return 0;
    }
    let users = users(mesh);
    let mut gone = vec![false; mesh.triangles.len()];
    for (ids, all) in &same {
        let others = sides(*ids).map(|(a, b)| users.get(&key(a, b)).copied().unwrap_or(0) as usize - all.len());
        let keep = match others {
            [1, 1, 1] => 1,
            [2, 2, 2] => 0,
            _ if all.len() == 2 && others.contains(&2) && others.iter().all(|o| [0, 2].contains(o)) => 0,
            _ => continue,
        };
        all[keep..].iter().for_each(|&k| gone[k] = true);
    }
    let dropped = gone.iter().filter(|g| **g).count();
    if dropped > 0 {
        *mesh = mesh.with(mesh.triangles.iter().zip(&gone).filter(|(_, g)| !**g).map(|(t, _)| *t).collect());
    }
    dropped
}

/// Turns the triangles that face against the most of the surface they are part of. A surface with
/// only one side (no way to turn it fits all its edges) stays as it is.
fn turn_flipped(mesh: &mut Mesh) -> usize {
    let beside = mesh.neighbours();
    let runs = |t: usize, a: u32, b: u32| sides(mesh.triangles[t]).contains(&(a, b));
    let mut turned: Vec<Option<bool>> = vec![None; mesh.triangles.len()];
    let mut flips = Vec::new();
    for from in 0..turned.len() {
        if turned[from].is_some() {
            continue;
        }
        turned[from] = Some(false);
        let (mut part, mut k, mut fits) = (vec![from], 0, true);
        while let Some(&t) = part.get(k) {
            k += 1;
            let mine = turned[t] == Some(true);
            for (side, &n) in sides(mesh.triangles[t]).into_iter().zip(&beside[t]) {
                let Some(n) = n.map(|n| n as usize) else { continue };
                // Two triangles that agree run along their edge in opposite ways.
                let want = mine != runs(n, side.0, side.1);
                match turned[n] {
                    None => {
                        turned[n] = Some(want);
                        part.push(n);
                    }
                    Some(has) => fits &= has == want,
                }
            }
        }
        if fits {
            let other = part.iter().filter(|&&t| turned[t] == Some(true)).count();
            let less = 2 * other <= part.len();
            flips.extend(part.into_iter().filter(|&t| (turned[t] == Some(true)) == less));
        }
    }
    if !flips.is_empty() {
        let mut triangles = mesh.triangles.clone();
        flips.iter().for_each(|&t| triangles[t].swap(1, 2));
        *mesh = mesh.with(triangles);
    }
    flips.len()
}

/// Makes one of two points of open edges closer than `near`. No other point moves, so the two sides
/// of a thin wall never meet.
fn join_points(mesh: &mut Mesh, near: f64) -> usize {
    let mut open: Vec<u32> = users(mesh).into_iter().filter(|(_, n)| *n == 1).flat_map(|((a, b), _)| [a, b]).collect();
    open.sort_unstable();
    open.dedup();
    let at = |v: u32| mesh.vertices.get(v as usize).copied().unwrap_or([f64::NAN; 3]);
    // By x, so that only the points near in x are looked at.
    let mut by_x = open.clone();
    by_x.sort_by(|a, b| at(*a)[0].total_cmp(&at(*b)[0]));
    let mut onto: HashMap<u32, u32> = HashMap::new();
    for (k, &a) in by_x.iter().enumerate() {
        if onto.contains_key(&a) {
            continue;
        }
        for &b in by_x[k + 1..].iter().take_while(|b| at(**b)[0] - at(a)[0] <= near) {
            if !onto.contains_key(&b) && geom::norm(geom::sub(at(a), at(b))) <= near {
                onto.insert(b, a);
            }
        }
    }
    if !onto.is_empty() {
        let moved = mesh.triangles.iter().map(|t| t.map(|v| onto.get(&v).copied().unwrap_or(v)));
        *mesh = mesh.with(moved.filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).collect());
    }
    onto.len()
}

/// Closes the holes there is one way to close, and tells which.
fn close_holes(mesh: &mut Mesh) -> Vec<Opening> {
    let most = HOLE_SHARE * mesh.stats().area;
    let mut triangles = mesh.triangles.clone();
    let mut closed = Vec::new();
    for l in loops(mesh) {
        let Some((new, area)) = fill(mesh, &l) else { continue };
        let at: Vec<V3> = l.iter().filter_map(|v| mesh.vertices.get(*v as usize).copied()).collect();
        let round: f64 = (0..at.len()).map(|k| geom::norm(geom::sub(at[k], at[(k + 1) % at.len()]))).sum();
        let one_way = l.len() <= SHORT || area <= CRACK * round * round || flat(&at, 1e-3 * round);
        if (area <= most && one_way) || (l.len() == 3 && goes_on(mesh, &l)) {
            triangles.extend(new);
            closed.push(opening(mesh, &l, Some(area)));
        }
    }
    if !closed.is_empty() {
        *mesh = mesh.with(triangles);
    }
    closed
}

/// Whether a face beside the hole of three edges lies in its plane: a triangle of a flat face is
/// missing. The end of an open tube has none.
fn goes_on(mesh: &Mesh, hole: &[u32]) -> bool {
    let normal = |t: [u32; 3]| {
        let [a, b, c] = t.map(|v| mesh.vertices.get(v as usize).copied().unwrap_or([f64::NAN; 3]));
        geom::unit(geom::cross(geom::sub(b, a), geom::sub(c, a)))
    };
    let &[a, b, c] = hole else { return false };
    let Some(n) = normal([a, b, c]) else { return false };
    let edge = |t: &[u32; 3]| sides(*t).iter().any(|&(p, q)| [(b, a), (c, b), (a, c)].contains(&(p, q)));
    mesh.triangles.iter().filter(|t| edge(t)).filter_map(|t| normal(*t)).any(|m| geom::dot(n, m) > 0.9999)
}

/// Whether the points lie in one plane, to `off`.
fn flat(at: &[V3], off: f64) -> bool {
    let Some(&o) = at.first() else { return false };
    let sum = (0..at.len()).fold([0.0; 3], |n, k| geom::add(n, geom::cross(geom::sub(at[k], o), geom::sub(at[(k + 1) % at.len()], o))));
    geom::unit(sum).is_some_and(|n| at.iter().all(|p| geom::dot(geom::sub(*p, o), n).abs() <= off))
}

/// The loops of open edges, each the way round the triangles that close it run.
fn loops(mesh: &Mesh) -> Vec<Vec<u32>> {
    let users = users(mesh);
    let mut next: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (a, b) in mesh.triangles.iter().flat_map(|t| sides(*t)).filter(|&(a, b)| users.get(&key(a, b)) == Some(&1)) {
        next.entry(b).or_default().push(a);
    }
    let mut out = Vec::new();
    while let Some(from) = next.iter().find(|(_, to)| !to.is_empty()).map(|(v, _)| *v) {
        // Where the way comes back to a point, what lies between is a loop of its own.
        let mut way = vec![from];
        while let Some(to) = way.last().and_then(|v| next.get_mut(v)).and_then(Vec::pop) {
            if let Some(k) = way.iter().position(|v| *v == to) {
                let around = way.split_off(k);
                if around.len() > 2 {
                    out.push(around);
                }
            }
            way.push(to);
        }
        next.retain(|_, to| !to.is_empty());
    }
    out
}

/// The triangles of least area that close a loop, and that area.
fn fill(mesh: &Mesh, hole: &[u32]) -> Option<(Vec<[u32; 3]>, f64)> {
    let n = hole.len();
    if !(3..=LOOP).contains(&n) {
        return None;
    }
    let at: Vec<V3> = hole.iter().map(|v| mesh.vertices.get(*v as usize).copied()).collect::<Option<_>>()?;
    let area = |i: usize, j: usize, k: usize| 0.5 * geom::norm(geom::cross(geom::sub(at[j], at[i]), geom::sub(at[k], at[i])));
    // The least area over the points from i to k, and the point between them that gives it.
    let mut least = vec![vec![(0.0, 0); n]; n];
    for span in 2..n {
        for i in 0..n - span {
            let k = i + span;
            least[i][k] = (i + 1..k).map(|j| (least[i][j].0 + least[j][k].0 + area(i, j, k), j)).min_by(|a, b| a.0.total_cmp(&b.0))?;
        }
    }
    let (mut out, mut todo) = (Vec::with_capacity(n - 2), vec![(0, n - 1)]);
    while let Some((i, k)) = todo.pop() {
        if k > i + 1 {
            let j = least[i][k].1;
            out.push([hole[i], hole[j], hole[k]]);
            todo.extend([(i, j), (j, k)]);
        }
    }
    Some((out, least[0][n - 1].0))
}

fn opening(mesh: &Mesh, hole: &[u32], area: Option<f64>) -> Opening {
    let (lo, hi) = geom::bounds(hole.iter().filter_map(|v| mesh.vertices.get(*v as usize).copied())).unwrap_or_default();
    Opening { edges: hole.len(), at: geom::scale(geom::add(lo, hi), 0.5), size: geom::sub(hi, lo), area }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box of 20 x 20 x 10 mm, each side `n` x `n` squares.
    fn block(n: usize) -> Mesh {
        let cuts = |to: f64| (0..=n).map(|k| to * k as f64 / n as f64).collect::<Vec<_>>();
        let (xy, z) = (cuts(20.0), cuts(10.0));
        crate::mesh::tests::cells([&xy, &xy, &z], &|_| true, &|p| p)
    }

    /// `change` made to the triangles, and what mending then did.
    fn after(mesh: &Mesh, change: impl Fn(&mut Vec<[u32; 3]>)) -> (Mesh, Mended) {
        let mut triangles = mesh.triangles.clone();
        change(&mut triangles);
        let mut broken = mesh.with(triangles);
        assert!(!broken.stats().closed());
        let done = mend(&mut broken, 0.005);
        (broken, done)
    }

    fn whole(mesh: &Mesh) -> bool {
        mesh.stats().closed() && (mesh.stats().volume - 4000.0).abs() < 1e-6
    }

    #[test]
    fn a_closed_mesh_stays_as_it_is() {
        let mut m = block(3);
        let before = m.triangles.clone();
        assert!(mend(&mut m, 0.005).nothing() && m.triangles == before);
    }

    #[test]
    fn copies_go_and_flipped_triangles_are_turned() {
        let m = block(8);
        let (fixed, done) = after(&m, |t| t.extend([t[5], [t[9][0], t[9][2], t[9][1]]]));
        assert!(whole(&fixed), "{done:?}");
        assert_eq!((done.copies, done.holes.len()), (2, 0));
        let (fixed, done) = after(&m, |t| [3, 4, 50, 200].iter().for_each(|&k| t[k].swap(1, 2)));
        assert!(whole(&fixed));
        assert_eq!(done, Mended { turned: 4, ..Mended::default() });
    }

    /// Rounding folds a sliver's two sides onto each other (golden threaded-rod-m10 at two decimals).
    #[test]
    fn two_triangles_folded_flat_onto_their_neighbours_go() {
        let m = block(8);
        let [a, b, c] = m.triangles[40];
        let beside = m.triangles.iter().find(|t| sides(**t).contains(&(b, a))).unwrap();
        let d = *beside.iter().find(|v| ![a, b].contains(v)).unwrap();
        let (fixed, done) = after(&m, |t| t.extend([[c, a, d], [d, a, c]]));
        assert!(whole(&fixed), "{done:?}");
        assert_eq!(done, Mended { copies: 2, ..Mended::default() });
    }

    #[test]
    fn a_missing_triangle_is_put_back_however_large() {
        for n in [1, 8] {
            let (fixed, done) = after(&block(n), |t| { t.remove(7); });
            assert!(whole(&fixed), "{n}: {done:?}");
            assert_eq!(done.holes.iter().map(|h| h.edges).collect::<Vec<_>>(), [3]);
        }
    }

    #[test]
    fn a_small_hole_is_closed_and_a_missing_side_is_not() {
        let m = block(40);
        // The four squares round one point of the top.
        let v = m.vertices.iter().position(|p| geom::norm(geom::sub(*p, [10.0, 10.0, 10.0])) < 1e-9).unwrap() as u32;
        let (fixed, done) = after(&m, |t| t.retain(|t| !t.contains(&v)));
        assert!(whole(&fixed), "{done:?}");
        assert!((geom::norm(geom::sub(done.holes[0].at, [10.0, 10.0, 10.0]))) < 1e-9);
        let top = |t: &[u32; 3]| t.iter().all(|&v| m.vertices[v as usize][2] > 9.99);
        let (open, done) = after(&m, |t| t.retain(|t| !top(t)));
        assert!(done.nothing() && !open.stats().closed());
        let left = openings(&open);
        assert_eq!((left.len(), left[0].edges, left[0].size), (1, 160, [20.0, 20.0, 0.0]));
    }

    #[test]
    fn an_open_tube_of_three_sides_stays_open() {
        let p = |k: u32, z: f64| [[0.0, 0.0, z], [10.0, 0.0, z], [0.0, 10.0, z]][k as usize];
        let vertices = (0..6).map(|v| p(v % 3, if v < 3 { 0.0 } else { 30.0 })).collect();
        let triangles = (0..3).flat_map(|a| { let b = (a + 1) % 3; [[a, b, b + 3], [a, b + 3, a + 3]] }).collect();
        let mut tube = Mesh::default().moved(vertices).with(triangles);
        assert!(mend(&mut tube, 0.005).nothing());
        assert_eq!(openings(&tube).len(), 2);
    }

    #[test]
    fn points_that_almost_meet_are_joined_and_cracks_closed() {
        // One corner of one triangle 0.002 mm off.
        let m = block(8);
        let mut moved = m.vertices.clone();
        let mut triangles = m.triangles.clone();
        let v = triangles[40][0];
        moved.push(geom::add(m.vertices[v as usize], [0.002, 0.0, 0.0]));
        triangles[40][0] = moved.len() as u32 - 1;
        let mut off = m.moved(moved).with(triangles);
        let done = mend(&mut off, 0.005);
        assert!(whole(&off) || (off.stats().closed() && (off.stats().volume - 4000.0).abs() < 0.1), "{done:?}");
        assert_eq!((done.joined, done.holes.len()), (1, 0));
        // A point on one side of an edge only.
        let (a, b, c) = (m.triangles[40][0], m.triangles[40][1], m.triangles[40][2]);
        let mid = geom::scale(geom::add(m.vertices[a as usize], m.vertices[b as usize]), 0.5);
        let mut vertices = m.vertices.clone();
        vertices.push(mid);
        let k = vertices.len() as u32 - 1;
        let mut triangles = m.triangles.clone();
        triangles[40] = [a, k, c];
        triangles.push([k, b, c]);
        let mut split = m.moved(vertices).with(triangles);
        assert!(!split.stats().closed());
        let done = mend(&mut split, 0.005);
        assert!(whole(&split) && done.holes.len() == 1 && done.holes[0].area.unwrap() < 1e-9, "{done:?}");
    }
}
