//! The sections of a loft between its two ends (decision 441-p4.1): its wall is cut at many heights,
//! and the fewest sections whose loft goes through all the cuts are the loft's.

use super::Frame;
use crate::evaluate::paired;
use crate::mesh::Mesh;
use crate::profile::{Loop, P2, Seg};
use crate::skin::{PER, Skin, measured, mixed, points};

/// The most sections between the ends.
const MOST: usize = 3;
/// The cuts the wall is compared at.
const CUTS: usize = 20;

/// A size read off a cut is this near to its round number.
const ROUND: f64 = 0.08;
/// The most choices of round heights that are tried.
const SETS: usize = 20_000;

/// A cut: its height, its outline, and points along that.
type Cut = (f64, Loop, Vec<P2>);

/// The sections between `ends` of the loft whose wall is `wall`: none where the walls run straight from
/// one end to the other. Also the corner that the first section is drawn from. `None`: no loft of few
/// sections has this wall.
pub fn sections(wall: &Mesh, frame: &Frame, levels: [f64; 2], ends: &[Loop; 2], tol: f64) -> Option<(Vec<(f64, Loop)>, usize)> {
    let first = around(&ends[0]);
    let start: Cut = (levels[0], first.clone(), points(&first, 1));
    let alike = |l: &Loop| l.segs.len() == first.segs.len() && lines(l) == lines(&first);
    let read = |h: f64| -> Option<Cut> {
        let found = crate::slice::polygons(wall, frame.normal, frame.x, frame.y, h)?;
        let [points_of] = found.as_slice() else { return None };
        let l = match first.circle() {
            Some(_) => round(points_of, tol)?,
            None => around(&crate::slice::read_loop(points_of, tol)),
        };
        alike(&l).then(|| (h, paired(&start.2, points(&l, 1), PER), l)).map(|(h, p, l)| (h, l, p))
    };
    let last = around(&ends[1]);
    if !alike(&last) {
        return None;
    }
    let last: Cut = (levels[1], last.clone(), paired(&start.2, points(&last, 1), PER));
    let high = levels[1] - levels[0];
    let cuts: Vec<Cut> = (0..CUTS).filter_map(|i| read(levels[0] + high * (i as f64 + 0.5) / CUTS as f64)).collect();
    if 5 * cuts.len() < 4 * CUTS {
        return None;
    }
    // How far the loft through the ends and `between` is off the cuts: at most, and on the whole.
    let corners = first.segs.len();
    let off = |between: &[&Cut], start_at: Option<usize>| -> Option<(f64, f64)> {
        let mut all: Vec<&Cut> = vec![&start];
        all.extend(between);
        all.push(&last);
        let through: Vec<Vec<P2>> = all.iter().map(|c| c.2.clone()).collect();
        let mut at = measured(&first, 1, start_at.unwrap_or(0));
        if start_at.is_none() {
            at.pop();
        }
        let skin = Skin::new(&all.iter().map(|c| c.0).collect::<Vec<_>>(), &through, &at)?;
        let (mut most, mut sum) = (0.0_f64, 0.0);
        for (h, _, own) in &cuts {
            for (a, b) in mixed(&through, &skin.at(*h)).iter().zip(own) {
                let d = (a[0] - b[0]).hypot(a[1] - b[1]);
                most = most.max(d);
                sum += d * d;
            }
        }
        Some((most, (sum / (cuts.len() * start.2.len()) as f64).sqrt()))
    };
    if off(&[], None)?.0 <= tol {
        return Some((Vec::new(), 0));
    }
    for n in 1..=MOST {
        let mut best: Option<(f64, Vec<usize>)> = None;
        for set in sets(cuts.len(), n) {
            if let Some((_, whole)) = off(&set.iter().map(|&i| &cuts[i]).collect::<Vec<_>>(), None)
                && best.as_ref().is_none_or(|b| whole < b.0)
            {
                best = Some((whole, set));
            }
        }
        let Some((_, set)) = best else { continue };
        let mut found: Vec<Cut> = set.iter().map(|&i| cuts[i].clone()).collect();
        // The corner it starts at, by the same measure.
        let Some((mut whole, start_at)) = (0..corners).filter_map(|c| Some((off(&found.iter().collect::<Vec<_>>(), Some(c))?.1, c))).min_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
        // Far from right, no height near these mends it.
        if whole > high / CUTS as f64 {
            continue;
        }
        let with = |found: &[Cut], k: usize, h: f64| -> Option<(Vec<Cut>, (f64, f64))> {
            let mut all = found.to_vec();
            all[k] = read(h)?;
            if all.windows(2).any(|w| w[1].0 <= w[0].0) || h <= levels[0] || h >= levels[1] {
                return None;
            }
            let by = off(&all.iter().collect::<Vec<_>>(), Some(start_at))?;
            Some((all, by))
        };
        let mut step = 0.5 * high / CUTS as f64;
        while step > 0.01 {
            let mut better = false;
            for k in 0..n {
                for h in [found[k].0 - step, found[k].0 + step] {
                    if let Some((all, by)) = with(&found, k, h)
                        && by.1 < whole
                    {
                        (found, whole, better) = (all, by.1, true);
                    }
                }
            }
            if !better {
                step *= 0.5;
            }
        }
        // Sections at other heights can go through the cuts as well: a cubic goes on through any four
        // of its points. A designer's are at round heights and have round sizes.
        let good = |by: (f64, f64)| by.0 <= tol && by.1 <= whole + 0.2 * tol;
        let mut round: Option<(f64, Vec<usize>, usize)> = None;
        for grid in [5.0, 1.0] {
            let places: Vec<Cut> = (1..(high / grid).ceil() as usize).filter_map(|i| read(levels[0] + grid * i as f64)).collect();
            let smooth: Vec<f64> = places.iter().map(|c| rough(&c.1)).collect();
            let sets = sets(places.len(), n);
            if sets.len() > SETS {
                break;
            }
            for set in sets.into_iter().filter(|s| s.iter().all(|&i| smooth[i] <= ROUND)) {
                let own: Vec<&Cut> = set.iter().map(|&i| &places[i]).collect();
                let by = (0..corners).filter_map(|c| Some((off(&own, Some(c))?, c))).min_by(|a, b| a.0.1.total_cmp(&b.0.1));
                if let Some((by, c)) = by
                    && good(by)
                    && round.as_ref().is_none_or(|b| by.1 < b.0)
                {
                    round = Some((by.1, set, c));
                }
            }
            if let Some((_, set, c)) = &round {
                return Some((set.iter().map(|&i| (places[i].0, tidy(&places[i].1))).collect(), *c));
            }
        }
        if off(&found.iter().collect::<Vec<_>>(), Some(start_at))?.0 <= 1.5 * tol {
            return Some((found.into_iter().map(|c| (c.0, c.1)).collect(), start_at));
        }
    }
    None
}

/// The circle that a cut through a wall of few facets lies on: its points are on the facets' chords, up to
/// a chord's sag inside it, so the outer ones say more.
fn round(points: &[P2], tol: f64) -> Option<Loop> {
    let mut on = points.to_vec();
    let (mut c, mut r) = crate::fit::circle_fit(&on)?;
    for _ in 0..4 {
        let out = |p: &P2| (p[0] - c[0]).hypot(p[1] - c[1]) - r;
        let next: Vec<P2> = points.iter().copied().filter(|p| out(p) >= -0.1 * tol).collect();
        if next.len() < 12 {
            break;
        }
        on = next;
        (c, r) = crate::fit::circle_fit(&on)?;
    }
    let out = |p: &P2| (p[0] - c[0]).hypot(p[1] - c[1]) - r;
    (points.len() >= 12 && points.iter().all(|p| (-0.02 * r - tol..=tol).contains(&out(p)))).then(|| Loop { segs: vec![Seg::Circle { c, r }] })
}

fn lines(l: &Loop) -> usize {
    l.segs.iter().filter(|s| matches!(s, Seg::Line { .. })).count()
}

/// How far the outline's width, depth and middle are from halves of a mm, at most.
fn rough(l: &Loop) -> f64 {
    let points = points(l, 1);
    let (lo, hi) = points.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), q| ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])]));
    (0..2).flat_map(|k| [hi[k] - lo[k], 0.5 * (hi[k] + lo[k])]).map(|v| (v - (2.0 * v).round() / 2.0).abs()).fold(0.0, f64::max)
}

/// The outline with each corner on the quarter of a mm that it is near: a cut runs along the facets'
/// chords, a little beside the curve.
fn tidy(l: &Loop) -> Loop {
    let near = |v: f64| if (v - (4.0 * v).round() / 4.0).abs() <= 0.5 * ROUND { (4.0 * v).round() / 4.0 } else { v };
    let at = |p: &P2| p.map(near);
    if l.segs.iter().any(|s| matches!(s, Seg::Arc { .. })) {
        return l.clone();
    }
    Loop { segs: l.segs.iter().map(|s| match s { Seg::Line { a, b } => Seg::Line { a: at(a), b: at(b) }, Seg::Circle { c, r } => Seg::Circle { c: at(c), r: near(*r) }, s => s.clone() }).collect() }
}

/// The outline counter-clockwise.
fn around(l: &Loop) -> Loop {
    if l.signed_area() < 0.0 { l.reversed() } else { l.clone() }
}

/// Every choice of `n` places of `of`, each in order.
fn sets(of: usize, n: usize) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..n {
        out = out.iter().flat_map(|s| (s.last().map_or(0, |l| l + 1)..of).map(|i| [s.as_slice(), &[i]].concat())).collect();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A solid through `sections`, each a height with corners or points of a round, as SolidCraft lofts it.
    fn lofted(sections: &[(f64, Vec<P2>)], measured: &[usize]) -> Mesh {
        const UP: usize = 60;
        let heights: Vec<f64> = sections.iter().map(|s| s.0).collect();
        let points: Vec<Vec<P2>> = sections.iter().map(|s| s.1.clone()).collect();
        let skin = Skin::new(&heights, &points, measured).unwrap();
        let (low, high) = (heights[0], heights[heights.len() - 1]);
        let rings: Vec<Vec<[f64; 3]>> = (0..=UP)
            .map(|k| low + (high - low) * k as f64 / UP as f64)
            .map(|h| mixed(&points, &skin.at(h)).iter().map(|p| [p[0], p[1], h]).collect())
            .collect();
        let mut soup = crate::stl::Soup::default();
        let n = points[0].len();
        for i in 1..n - 1 {
            soup.triangles.push([rings[0][0], rings[0][i + 1], rings[0][i]]);
            soup.triangles.push([rings[UP][0], rings[UP][i], rings[UP][i + 1]]);
        }
        for w in rings.windows(2) {
            for i in 0..n {
                let j = (i + 1) % n;
                soup.triangles.extend([[w[0][i], w[0][j], w[1][j]], [w[0][i], w[1][j], w[1][i]]]);
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    fn rectangle(w: f64, l: f64, c: P2) -> Vec<P2> {
        [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].iter().map(|k| [c[0] + w * k[0], c[1] + l * k[1]]).collect()
    }

    fn circle(d: f64, c: P2) -> Vec<P2> {
        (0..96).map(|k| std::f64::consts::TAU * f64::from(k) / 96.0).map(|a| [c[0] + 0.5 * d * a.cos(), c[1] + 0.5 * d * a.sin()]).collect()
    }

    /// The design of `mesh`: its features, its parameters, and how far it is off.
    fn read(mesh: &Mesh) -> (Vec<String>, Vec<(String, f64)>, f64) {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, off, _) = crate::assemble::search::search_tree(mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Vase");
        (tree.program.features.iter().map(|f| f.id.clone()).collect(), tree.program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect(), off)
    }

    #[track_caller]
    fn has(found: &[(String, f64)], wanted: &[(&str, f64)]) {
        for (name, v) in wanted {
            assert!(found.iter().any(|f| f.0 == *name && (f.1 - v).abs() < 1e-6), "{name} = {v} is not in {found:?}");
        }
    }

    #[test]
    fn a_vase_through_three_squares_has_the_sizes_and_heights_it_was_drawn_with() {
        let mesh = lofted(&[(0.0, rectangle(40.0, 40.0, [0.0; 2])), (40.0, rectangle(60.0, 60.0, [0.0; 2])), (80.0, rectangle(30.0, 30.0, [0.0; 2]))], &[0, 1, 2, 3, 3]);
        let (features, sizes, off) = read(&mesh);
        assert!(features.len() == 1 && off <= 2e-3, "{features:?} {off}");
        has(&sizes, &[("base_middle_length", 60.0), ("base_middle_width", 60.0), ("base_middle_height", 40.0), ("base_height", 80.0)]);
    }

    #[test]
    fn an_s_duct_through_three_circles_is_one_loft() {
        let measured: Vec<usize> = (0..16).map(|k| 6 * k).chain([0]).collect();
        let mesh = lofted(&[(0.0, circle(40.0, [0.0; 2])), (30.0, circle(30.0, [20.0, 0.0])), (60.0, circle(20.0, [20.0, 10.0]))], &measured);
        let (features, sizes, off) = read(&mesh);
        assert!(features.len() == 1 && off <= 2e-3, "{features:?} {off}");
        has(&sizes, &[("base_start_diameter", 40.0), ("base_middle_diameter", 30.0), ("base_end_diameter", 20.0), ("base_middle_height", 30.0)]);
    }

    #[test]
    fn two_circles_beside_each_other_are_one_loft_though_one_side_is_upright() {
        // Pieces of its wall are read as cones, as upright walls or as rounds.
        let mesh = lofted(&[(0.0, circle(60.0, [0.0; 2])), (60.0, circle(30.0, [15.0, 0.0]))], &[0]);
        let (features, sizes, off) = read(&mesh);
        assert!(features.len() == 1 && off <= 2e-3, "{features:?} {off}");
        has(&sizes, &[("base_start_diameter", 60.0), ("base_end_diameter", 30.0), ("base_height", 60.0), ("base_end_offset", 15.0)]);
    }

    #[test]
    fn straight_walls_need_no_section_between() {
        let ends = [rectangle(40.0, 20.0, [0.0; 2]), rectangle(20.0, 30.0, [0.0; 2])];
        let mesh = lofted(&[(0.0, ends[0].clone()), (25.0, ends[1].clone())], &[0]);
        let frame = Frame { normal: [0.0, 0.0, 1.0], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0] };
        let outline = |p: &Vec<P2>| Loop { segs: (0..4).map(|i| Seg::Line { a: p[i], b: p[(i + 1) % 4] }).collect() };
        let (between, _) = sections(&mesh, &frame, [0.0, 25.0], &[outline(&ends[0]), outline(&ends[1])], 0.05).unwrap();
        assert!(between.is_empty(), "{between:?}");
    }
}
