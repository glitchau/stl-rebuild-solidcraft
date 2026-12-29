//! The sizes of an outline with slanted sides (decision 442-p4.1): enough lengths and angles to set
//! every corner's place against the others once, and no more. SolidCraft's auto-constrain then only
//! has to place the outline as a whole, and nothing it adds fights a size that changes.

use crate::profile::{Loop, P2, Seg};
use crate::program::{Constraint, DimensionKind, SketchAxis};

/// The most sizes an outline gets: more say less than the drawing does (a gear's flanks).
pub const MOST: usize = 12;
/// A length is round where it is this near to hundredths of a mm, and an angle to half degrees.
const ROUND_MM: f64 = 1e-3;
/// What a corner may be put on, half of what a width is typed to.
const GRID: f64 = 0.005;
pub const ROUND_DEG: f64 = 0.005;

/// A size: its name's end, its kind, its curve, the other curve, the axis it runs along, its value.
#[derive(Debug, Clone, PartialEq)]
pub struct Size {
    pub name: String,
    pub kind: DimensionKind,
    pub curve: usize,
    pub to: Option<usize>,
    pub along: Option<SketchAxis>,
    pub value: f64,
}

/// Which corners are held against which, along one axis.
struct Tied(Vec<usize>);

impl Tied {
    fn root(&self, mut x: usize) -> usize {
        while self.0[x] != x {
            x = self.0[x];
        }
        x
    }

    /// Ties two: whether they were apart.
    fn tie(&mut self, a: usize, b: usize) -> bool {
        let (a, b) = (self.root(a), self.root(b));
        self.0[a] = b;
        a != b
    }

    fn same(&self, a: usize, b: usize) -> bool {
        self.root(a) == self.root(b)
    }
}

pub fn is_round(v: f64) -> bool {
    (v - (100.0 * v).round() / 100.0).abs() <= ROUND_MM
}

/// The sizes of `lp`, an outline of lines of which one or more are slanted, and what holds its corners
/// level with each other. `up`: the sketch's y is the world's up. `None`: a curve is no line, a size
/// would be no round number, or there would be too many.
pub fn sizes(lp: &Loop, up: bool) -> Option<(Vec<Size>, Vec<Constraint>)> {
    sizes_with(lp, up, false).or_else(|| sizes_with(lp, up, true))
}

/// [`sizes`], where `mirror`: two slanted sides that mirror each other about one of the sketch's axes
/// stay so, and need no size for how far they lean (a tapered arm's, decision 443-p5.3).
fn sizes_with(lp: &Loop, up: bool, mirror: bool) -> Option<(Vec<Size>, Vec<Constraint>)> {
    let n = lp.segs.len();
    let corners: Vec<P2> = lp.segs.iter().map(|s| if let Seg::Line { a, .. } = s { Some(*a) } else { None }).collect::<Option<_>>()?;
    let run = |i: usize, axis: usize| (corners[(i + 1) % n][axis] - corners[i][axis]).abs();
    // Along which axis each side runs: `None` for a slanted one.
    let runs: Vec<Option<usize>> = (0..n).map(|i| (0..2).find(|&axis| run(i, 1 - axis) <= 1e-6)).collect();
    if n < 3 || runs.iter().all(Option::is_some) {
        return None;
    }
    let mut tied = [Tied((0..n).collect()), Tied((0..n).collect())];
    for (i, r) in runs.iter().enumerate() {
        if let Some(axis) = r {
            tied[1 - axis].tie(i, (i + 1) % n);
        }
    }
    // Corners at one place along an axis stay so. A corner is the end of the side before it.
    let mut levels = Vec::new();
    for axis in 0..2 {
        for i in 0..n {
            for j in 0..i {
                if (corners[i][axis] - corners[j][axis]).abs() <= 1e-6 && tied[axis].tie(i, j) {
                    // Level along y: the two are at one y.
                    levels.push(Constraint::Level { ends: [(i + n - 1) % n, (j + n - 1) % n], along: AXES[axis] });
                }
            }
        }
    }
    let mut out: Vec<Size> = Vec::new();
    let named = |out: &[Size], base: &str| {
        let k = out.iter().filter(|s| s.name == base || s.name.starts_with(&format!("{base}_"))).count();
        if k == 0 { base.to_string() } else { format!("{base}_{}", k + 1) }
    };
    let base = |axis: usize| if axis == 0 { "length" } else if up { "height" } else { "width" };
    // The sides along each axis: the longest first, then the shortest up, as for a stepped outline.
    for (axis, tied) in tied.iter_mut().enumerate() {
        let mut own: Vec<usize> = (0..n).filter(|&i| runs[i] == Some(axis)).collect();
        own.sort_by(|&i, &j| run(i, axis).total_cmp(&run(j, axis)));
        if let Some(longest) = own.pop() {
            own.insert(0, longest);
        }
        for i in own {
            if tied.tie(i, (i + 1) % n) {
                out.push(Size { name: named(&out, base(axis)), kind: DimensionKind::Length, curve: i, to: None, along: None, value: run(i, axis) });
            }
        }
    }
    for axis in (0..2).filter(|_| mirror) {
        // Side `j` drawn the other way round is side `i` on the axis's far side.
        let twin = |i: usize, j: usize| [(i, (j + 1) % n), ((i + 1) % n, j)].iter().all(|&(p, q)| (corners[p][axis] + corners[q][axis]).abs() <= 1e-6 && (corners[p][1 - axis] - corners[q][1 - axis]).abs() <= 1e-6);
        for i in (0..n).filter(|&i| runs[i].is_none()) {
            if let Some(j) = (0..i).find(|&j| runs[j].is_none() && twin(i, j))
                && tied[axis].tie(i, (i + 1) % n)
            {
                levels.push(Constraint::Symmetric { curves: [j, i], about: AXES[1 - axis] });
            }
        }
    }
    // Then the slanted ones: by the angle where the other way is held and the run is no round number, else
    // by the run.
    loop {
        let open: Vec<usize> = (0..n).filter(|&i| runs[i].is_none()).collect();
        let apart = |tied: &[Tied; 2], i: usize, axis: usize| !tied[axis].same(i, (i + 1) % n);
        if !open.iter().any(|&i| apart(&tied, i, 0) || apart(&tied, i, 1)) {
            break;
        }
        let angled = open.iter().find_map(|&i| {
            let axis = (0..2).find(|&axis| apart(&tied, i, axis) && !apart(&tied, i, 1 - axis))?;
            let from_x = run(i, 1).atan2(run(i, 0)).to_degrees();
            let (deg, along) = if from_x <= 45.0 { (from_x, SketchAxis::XAxis) } else { (90.0 - from_x, SketchAxis::YAxis) };
            let whole = (2.0 * deg).round() / 2.0;
            (!is_round(run(i, axis)) && whole >= 0.5 && (deg - whole).abs() <= ROUND_DEG).then_some((i, axis, whole, along))
        });
        if let Some((i, axis, value, along)) = angled {
            tied[axis].tie(i, (i + 1) % n);
            out.push(Size { name: named(&out, "angle"), kind: DimensionKind::Angle, curve: i, to: None, along: Some(along), value });
            continue;
        }
        let (i, axis) = open.iter().flat_map(|&i| [(i, 0), (i, 1)]).filter(|&(i, axis)| apart(&tied, i, axis) && is_round(run(i, axis))).max_by(|a, b| run(a.0, a.1).total_cmp(&run(b.0, b.1)))?;
        tied[axis].tie(i, (i + 1) % n);
        out.push(Size { name: named(&out, base(axis)), kind: DimensionKind::Distance, curve: i, to: Some((i + n - 1) % n), along: Some(AXES[axis]), value: run(i, axis) });
    }
    let whole = tied.iter().all(|t| (1..n).all(|i| t.same(0, i)));
    (whole && out.len() <= MOST && out.iter().all(|s| s.kind == DimensionKind::Angle || is_round(s.value))).then_some((out, levels))
}

/// `lp`, an outline of four lines, with its corners on the grid of 0.005 mm where that gives it sizes (decision
/// 443-p5.3). A tapered arm's wide end lies hidden in its hub, at no round width: 17.4889 mm, and the
/// arm then had the length of its slanted side as its only size, 70.0217 mm. `None`: it has sizes as
/// it is, or none either way.
pub fn settled(lp: &Loop, up: bool) -> Option<Loop> {
    // Four sides alone: a star's points would get widths nobody drew it by.
    if lp.segs.len() != 4 || sizes(lp, up).is_some() {
        return None;
    }
    let grid = |v: f64| (v / GRID).round() * GRID;
    let onto = |p: &P2| [grid(p[0]), grid(p[1])];
    let segs = lp.segs.iter().map(|s| if let Seg::Line { a, b } = s { Some(Seg::Line { a: onto(a), b: onto(b) }) } else { None }).collect::<Option<Vec<_>>>()?;
    let lp = Loop { segs };
    sizes(&lp, up).is_some().then_some(lp)
}

pub const AXES: [SketchAxis; 2] = [SketchAxis::XAxis, SketchAxis::YAxis];

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(pts: &[P2]) -> Loop {
        Loop { segs: (0..pts.len()).map(|k| Seg::Line { a: pts[k], b: pts[(k + 1) % pts.len()] }).collect() }
    }

    fn named(pts: &[P2]) -> Vec<(String, f64)> {
        named_of(&outline(pts))
    }

    fn named_of(lp: &Loop) -> Vec<(String, f64)> {
        sizes(lp, true).unwrap().0.into_iter().map(|s| (s.name, s.value)).collect()
    }

    #[test]
    fn a_wedge_has_its_length_and_its_two_heights() {
        let own = named(&[[60.0, 0.0], [60.0, -10.0], [0.0, -30.0], [0.0, 0.0]]);
        assert_eq!(own, [("length".to_string(), 60.0), ("height".to_string(), 30.0), ("height_2".to_string(), 10.0)]);
    }

    #[test]
    fn a_dovetail_has_both_its_widths_its_height_and_how_far_a_side_leans() {
        let own = named(&[[6.0, 0.0], [0.0, 12.0], [40.0, 12.0], [34.0, 0.0]]);
        let values: Vec<f64> = own.iter().map(|s| s.1).collect();
        assert_eq!(values, [40.0, 28.0, 12.0, 6.0], "{own:?}");
    }

    #[test]
    fn a_roof_whose_height_is_no_round_number_has_its_angle() {
        let rise = 20.0 * 30f64.to_radians().tan();
        let (own, _) = sizes(&outline(&[[0.0, 0.0], [0.0, 10.0], [20.0, 10.0 + rise], [40.0, 10.0], [40.0, 0.0]]), true).unwrap();
        assert!(own.iter().any(|s| s.kind == DimensionKind::Angle && s.value == 30.0 && s.along == Some(SketchAxis::XAxis)), "{own:?}");
        // The length, the walls' height, the ridge's place and the angle: no size twice.
        assert_eq!(own.len(), 4, "{own:?}");
    }

    #[test]
    fn a_tapered_arm_has_both_its_widths_and_its_length() {
        let arm = outline(&[[80.0, -7.0], [10.0, -8.744461], [10.0, 8.744461], [80.0, 7.0]]);
        let own = named_of(&settled(&arm, false).unwrap());
        assert_eq!(own.iter().map(|s| (s.1 * 1e6).round() / 1e6).collect::<Vec<_>>(), [17.49, 14.0, 70.0], "{own:?}");
        // One that has sizes as it is stays as it is.
        assert!(settled(&outline(&[[60.0, 0.0], [60.0, -10.0], [0.0, -30.0], [0.0, 0.0]]), true).is_none());
    }

    #[test]
    fn what_is_no_round_number_is_left_unnamed() {
        assert!(sizes(&outline(&[[0.0, 0.0], [31.417_3, 0.0], [12.345_6, 17.891_2]]), false).is_none());
        // All square: a stepped outline's sizes are named elsewhere.
        assert!(sizes(&outline(&[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0], [0.0, 5.0]]), false).is_none());
    }
}
