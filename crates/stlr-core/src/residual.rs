//! Residual regions: where the STL is still off the rebuild after a build, grouped into connected
//! patches, each with its size, where it is, how far off, and which way (material the rebuild is
//! missing, or material it has that the STL doesn't).

use crate::geom::{self, V3};
use crate::mesh::Mesh;

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    /// STL vertices in it, all beyond the tolerance.
    pub vertices: usize,
    /// Its share of the STL's surface: a third of each triangle's area per vertex of it in the
    /// region, counting only triangles with at least two vertices off (a lone vertex at the hub
    /// of a fan of long triangles would otherwise claim a third of each).
    pub area: f64,
    pub centroid: V3,
    pub lo: V3,
    pub hi: V3,
    /// The largest distance in it, and where.
    pub max: f64,
    pub at: V3,
    /// Vertices outside the rebuild (the rebuild lacks material there) and inside it (the
    /// rebuild has material the STL doesn't).
    pub missing: usize,
    pub extra: usize,
}

impl Region {
    /// `"missing"`, `"extra"` or `"mixed"` (neither has three quarters of the vertices).
    pub fn kind(&self) -> &'static str {
        if 4 * self.missing >= 3 * self.vertices {
            "missing"
        } else if 4 * self.extra >= 3 * self.vertices {
            "extra"
        } else {
            "mixed"
        }
    }
}

fn find(parent: &mut [u32], mut i: u32) -> u32 {
    while let Some(&p) = parent.get(i as usize) {
        if p == i {
            break;
        }
        // Path halving.
        let gp = parent.get(p as usize).copied().unwrap_or(p);
        if let Some(slot) = parent.get_mut(i as usize) {
            *slot = gp;
        }
        i = gp;
    }
    i
}

/// The connected regions of STL vertices farther than `tolerance` from the rebuild, largest area
/// first. `distance[v]` is vertex `v`'s distance (`None`: not measured), and `outside[v]` whether
/// it lies outside the rebuild. Two vertices are connected when a triangle has both.
pub fn regions(mesh: &Mesh, distance: &[Option<f64>], outside: &[bool], tolerance: f64) -> Vec<Region> {
    let n = mesh.vertices.len();
    let off = |v: u32| distance.get(v as usize).copied().flatten().is_some_and(|d| d > tolerance);
    let mut parent: Vec<u32> = (0..n as u32).collect();
    let mut share = vec![0.0f64; n];
    for (t, ids) in mesh.triangles.iter().enumerate() {
        let offs = ids.iter().filter(|&&v| off(v)).count();
        let third = if offs >= 2 { mesh.normal_area(t).map_or(0.0, |(_, a)| a / 3.0) } else { 0.0 };
        for k in 0..3 {
            let (a, b) = (ids[k], ids[(k + 1) % 3]);
            if !off(a) {
                continue;
            }
            if let Some(s) = share.get_mut(a as usize) {
                *s += third;
            }
            if off(b) {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                if ra != rb
                    && let Some(slot) = parent.get_mut(ra as usize)
                {
                    *slot = rb;
                }
            }
        }
    }
    let mut index: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    let mut out: Vec<Region> = Vec::new();
    let mut sums: Vec<V3> = Vec::new();
    for v in 0..n as u32 {
        if !off(v) {
            continue;
        }
        let Some(&p) = mesh.vertices.get(v as usize) else { continue };
        let d = distance.get(v as usize).copied().flatten().unwrap_or(0.0);
        let root = find(&mut parent, v);
        let k = *index.entry(root).or_insert_with(|| {
            out.push(Region { vertices: 0, area: 0.0, centroid: [0.0; 3], lo: p, hi: p, max: 0.0, at: p, missing: 0, extra: 0 });
            sums.push([0.0; 3]);
            out.len() - 1
        });
        let (Some(r), Some(sum)) = (out.get_mut(k), sums.get_mut(k)) else { continue };
        r.vertices += 1;
        r.area += share.get(v as usize).copied().unwrap_or(0.0);
        *sum = geom::add(*sum, p);
        r.lo = [r.lo[0].min(p[0]), r.lo[1].min(p[1]), r.lo[2].min(p[2])];
        r.hi = [r.hi[0].max(p[0]), r.hi[1].max(p[1]), r.hi[2].max(p[2])];
        if d > r.max {
            r.max = d;
            r.at = p;
        }
        if outside.get(v as usize).copied().unwrap_or(false) {
            r.missing += 1;
        } else {
            r.extra += 1;
        }
    }
    for (r, sum) in out.iter_mut().zip(&sums) {
        r.centroid = geom::scale(*sum, 1.0 / r.vertices.max(1) as f64);
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

/// A facet of the STL or of the model that lies off the other, for [`places`].
#[derive(Debug, Clone)]
pub struct Off {
    pub corners: [V3; 3],
    /// Its middle, on the model's exact surface where it is the model's.
    pub middle: V3,
    /// The STL has material here that the model lacks (else the model has material the STL lacks).
    pub missing: bool,
    /// Of the STL (else of the model).
    pub stl: bool,
    /// Its triangle in the STL's mesh.
    pub triangle: Option<u32>,
    /// A facet of the STL that lies next to it on the other solid, by its place in the list.
    pub beside: Option<usize>,
    /// A facet of the model beside a triangle of the STL that a gap has already.
    pub known: bool,
}

/// One place where the two solids part, from both sides: a pocket the model lacks is the STL's
/// pocket and the model's lid over it.
#[derive(Debug, Clone)]
pub struct Place {
    /// Its area on the STL, or on the model where the STL has none of it.
    pub area: f64,
    /// The share of its area where material is missing from the model.
    pub missing: f64,
    pub lo: V3,
    pub hi: V3,
    /// The middle of a facet near the place's middle, and whether that facet is the STL's.
    pub at: V3,
    /// That facet's normal.
    pub normal: V3,
    pub on_stl: bool,
    /// The STL's triangles in it.
    pub triangles: Vec<u32>,
}

/// The places the off facets make, largest first: facets that share a corner, on either solid,
/// and those that lie beside one of the STL's. Facets of the model alone, one of them `known`,
/// are no place of their own: the lid over a pocket whose walls are a gap. `real`: which of the
/// facets count.
pub fn places(off: &[Off], real: &[bool]) -> Vec<Place> {
    let mut parent: Vec<u32> = (0..off.len() as u32).collect();
    let mut join = |a: usize, b: usize| {
        let (ra, rb) = (find(&mut parent, a as u32), find(&mut parent, b as u32));
        if let Some(slot) = parent.get_mut(ra as usize) {
            *slot = rb;
        }
    };
    let mut at_corner: std::collections::HashMap<(bool, [i64; 3]), usize> = std::collections::HashMap::new();
    let counts = |i: usize| real.get(i).copied().unwrap_or(true);
    for (i, f) in off.iter().enumerate().filter(|(i, _)| counts(*i)) {
        for c in &f.corners {
            let j = *at_corner.entry((f.stl, c.map(|x| (x * 1e5).round() as i64))).or_insert(i);
            join(i, j);
        }
        if let Some(b) = f.beside.filter(|b| *b < off.len() && counts(*b)) {
            join(i, b);
        }
    }
    let mut groups: std::collections::BTreeMap<u32, Vec<&Off>> = std::collections::BTreeMap::new();
    for (i, f) in off.iter().enumerate().filter(|(i, _)| counts(*i)) {
        groups.entry(find(&mut parent, i as u32)).or_default().push(f);
    }
    let area = |f: &Off| 0.5 * geom::norm(geom::cross(geom::sub(f.corners[1], f.corners[0]), geom::sub(f.corners[2], f.corners[0])));
    let mut out: Vec<Place> = groups
        .into_values()
        .filter_map(|all| {
            // The STL's own facets where it has any here.
            let on_stl = all.iter().any(|f| f.stl);
            if !on_stl && all.iter().any(|f| f.known) {
                return None;
            }
            let group: Vec<&Off> = all.into_iter().filter(|f| f.stl == on_stl).collect();
            let whole: f64 = group.iter().map(|f| area(f)).sum::<f64>().max(1e-12);
            let centre = group.iter().fold([0.0; 3], |s, f| geom::add(s, geom::scale(f.middle, area(f) / whole)));
            let far = |f: &Off| geom::norm(geom::sub(f.middle, centre));
            let near = group.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
            let corners = || group.iter().flat_map(|f| f.corners);
            Some(Place {
                area: whole,
                missing: group.iter().filter(|f| f.missing).map(|f| area(f)).sum::<f64>() / whole,
                lo: corners().fold([f64::INFINITY; 3], |l, p| [l[0].min(p[0]), l[1].min(p[1]), l[2].min(p[2])]),
                hi: corners().fold([f64::NEG_INFINITY; 3], |h, p| [h[0].max(p[0]), h[1].max(p[1]), h[2].max(p[2])]),
                at: near.middle,
                normal: geom::unit(geom::cross(geom::sub(near.corners[1], near.corners[0]), geom::sub(near.corners[2], near.corners[0]))).unwrap_or([0.0, 0.0, 1.0]),
                on_stl,
                triangles: group.iter().filter_map(|f| f.triangle).collect(),
            })
        })
        .collect();
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    #[test]
    fn a_place_off_is_one_from_both_sides() {
        let facet = |x: f64, z: f64, stl: bool, missing: bool, beside: Option<usize>| Off { corners: [[x, 0.0, z], [x + 1.0, 0.0, z], [x, 1.0, z]], middle: [x + 1.0 / 3.0, 1.0 / 3.0, z], missing, stl, triangle: None, beside, known: false };
        // A pocket's floor on the STL, two facets with a corner in common, and the model's lid
        // over it; a boss of the model's own, 20 mm away.
        let off = [facet(0.0, 0.0, true, false, None), facet(1.0, 0.0, true, false, None), facet(0.0, 3.0, false, false, Some(0)), facet(20.0, 3.0, false, false, None)];
        let found = places(&off, &[]);
        assert_eq!(found.len(), 2);
        assert!((found[0].area - 1.0).abs() < 1e-12 && found[0].on_stl && found[0].missing == 0.0);
        assert_eq!((found[0].lo, found[0].hi), ([0.0; 3], [2.0, 1.0, 0.0]));
        // The boss beside a triangle that a gap has: said already.
        let known = [off[0].clone(), off[1].clone(), off[2].clone(), Off { known: true, ..off[3].clone() }];
        assert_eq!(places(&known, &[]).len(), 1);
        // The boss is not really off.
        assert_eq!(places(&off, &[true, true, true, false]).len(), 1);
        assert!((found[1].area - 0.5).abs() < 1e-12 && !found[1].on_stl && found[1].at[0] > 20.0);
    }

    #[test]
    fn two_separate_patches_are_two_regions() {
        // Two boxes in one mesh: all of the first box's corners off and outside, two corners of
        // the second off and inside, sharing a triangle edge; the rest on.
        let mut soup = box_soup([0.0; 3], [1.0; 3]);
        soup.triangles.extend(box_soup([5.0, 0.0, 0.0], [6.0, 1.0, 1.0]).triangles);
        let mesh = Mesh::weld(&soup, 1e-9);
        let mut distance = vec![Some(0.0); mesh.vertices.len()];
        let mut outside = vec![false; mesh.vertices.len()];
        for (v, p) in mesh.vertices.iter().enumerate() {
            if p[0] < 2.0 {
                distance[v] = Some(0.5);
                outside[v] = true;
            } else if p[0] == 5.0 && p[2] == 0.0 {
                distance[v] = Some(if p[1] == 0.0 { 0.2 } else { 0.3 });
            }
        }
        let r = regions(&mesh, &distance, &outside, 0.1);
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].vertices, r[0].kind()), (8, "missing"));
        assert!((r[0].area - 6.0).abs() < 1e-9, "{}", r[0].area);
        assert_eq!((r[1].vertices, r[1].kind(), r[1].max), (2, "extra", 0.3));
        assert_eq!(r[1].at, [5.0, 1.0, 0.0]);
        assert!(regions(&mesh, &distance, &outside, 1.0).is_empty());
    }

    #[test]
    fn a_lone_vertex_has_no_area() {
        // One corner of a box off: it is a region of its own, with no area, so it sorts last.
        let mesh = Mesh::weld(&box_soup([0.0; 3], [10.0; 3]), 1e-9);
        let mut distance = vec![Some(0.0); mesh.vertices.len()];
        let outside = vec![true; mesh.vertices.len()];
        let lone = mesh.vertices.iter().position(|p| *p == [0.0, 0.0, 0.0]).unwrap_or(0);
        distance[lone] = Some(0.5);
        let r = regions(&mesh, &distance, &outside, 0.1);
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].vertices, r[0].area, r[0].max), (1, 0.0, 0.5));
    }
}
