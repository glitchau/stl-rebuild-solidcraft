//! A drawn sketch's constraints and dimensions, as a person would give them (issue #15, decision
//! 229). Auto-constrain picks what to dimension, and some of what it picks is long though the
//! points are typed ([`profile::typed`]): a slanted line's length, or a line up to an arc. Two
//! things help:
//! - a long dimension takes its typed value, as a person types over it ([`type_long`]);
//! - where some stay long, what is round already is dimensioned first ([`round_first`]), after the
//!   relations that auto-constrain doesn't look for ([`relations`]).
use serde_json::{Value, json};
use stlr_core::profile::{self, P2};

use crate::features::step;

/// The most parameters `inspect.parameter_variants` takes in one variant.
const GROUP: usize = 16;

/// The most groups tried in one sketch: each is a solve in a copy of the design.
const TRIES: usize = 30;

/// A dimension to type: its parameter and its new value.
type Long = (String, f64);

/// How far a sketch's points may move from where they were drawn, to make its dimensions round.
#[derive(Clone, Copy, PartialEq)]
pub enum Points {
    /// 0.2 of the tolerance.
    Free,
    /// Not at all: a cut that shares a wall with another (decision 9-p2f.2). Its relations are given,
    /// as they say only what is drawn already, and kept if no point moved (decision 255-p4.1).
    Placed,
    /// Not at all, and no relation is given: the routes' trees (decision 229).
    Still,
}

/// A constrained sketch: its degrees of freedom, its closed profiles and how many of its
/// dimensions are long.
struct Constrained {
    dof: i64,
    profiles: u64,
    long: usize,
}

/// Constrains the open `sketch` from the origin and closes it: the degrees of freedom left, and
/// how many closed profiles it has. `tol` is the STL's tolerance. Where no point may
/// move ([`Points`]), a dimension that stays long keeps its value.
///
/// Auto-constrain's own choice stands when it leaves nothing long. Else what is round is dimensioned
/// first, then that with the sketch's relations: each is kept only if it leaves fewer long ones.
pub fn finish(sketch: &Value, tol: f64, may: Points) -> Result<(i64, u64), String> {
    let checkpoint = || -> Result<Value, String> { Ok(step("edit.checkpoint", json!({}))?["checkpoint"].clone()) };
    let restore = |c: &Value, forget: bool| step("edit.restore_checkpoint", if forget { json!({"checkpoint": c, "forget": true}) } else { json!({"checkpoint": c}) });
    let drawn = places(&step("sketch.inspect", json!({}))?);
    let mut start = checkpoint()?;
    let mut kept = constrained(sketch, tol, None)?;
    // The choice kept, and the one the sketch has now.
    let (mut best, mut made) = (None, None);
    let tries: &[bool] = if may == Points::Still { &[false] } else { &[false, true] };
    for &related in tries {
        if kept.long == 0 {
            break;
        }
        restore(&start, false)?;
        start = checkpoint()?;
        made = Some(related);
        let round = constrained(sketch, tol, made)?;
        let mut better = round.long < kept.long && round.dof == kept.dof && round.profiles == kept.profiles;
        if better && related {
            let now = places(&step("sketch.inspect", json!({"sketch": sketch}))?);
            better = if may == Points::Placed { stay(&drawn, &now) } else { keeps_places(&drawn, &now) };
        }
        if better {
            (kept, best) = (round, made);
        }
    }
    if best == made {
        restore(&start, true)?;
    } else {
        // The choice kept, made again (it is the same each time).
        restore(&start, false)?;
        kept = constrained(sketch, tol, best)?;
    }
    // A point may move 0.2 of the tolerance: less than typing the outline may, as the faces it
    // meets are drawn already.
    if may == Points::Free {
        type_long(sketch, 0.2 * tol, 0.2 * tol)?;
    }
    Ok((kept.dof, kept.profiles))
}

/// `round`: what is round is dimensioned first, after the sketch's own relations when it is true.
fn constrained(sketch: &Value, tol: f64, round: Option<bool>) -> Result<Constrained, String> {
    if let Some(related) = round {
        round_first(related)?;
    }
    let dof = step("sketch.auto_constrain_from_datum", json!({}))?["dof"].as_i64().unwrap_or(-1);
    let profiles = step("sketch.finish", json!({}))?["profiles"].as_u64().unwrap_or(0);
    let long = long(&step("sketch.inspect", json!({"sketch": sketch}))?, 0.2 * tol).len();
    Ok(Constrained { dof, profiles, long })
}

/// Dimensions what is round in the open sketch, after its relations (parallel, tangent, and with
/// `related` a star's circles and those of [`relations`]): the radii, the centres' places, the run and rise of slanted
/// lines, their distance from the origin and their angle, then the corners' places. One that others
/// already fix is taken out again.
fn round_first(related: bool) -> Result<(), String> {
    if related {
        for star in stars(&lines(&step("sketch.inspect", json!({}))?)) {
            draw_star(&star)?;
        }
    }
    let mut dof = step("sketch.auto_constrain_from_datum", json!({"dimensions": false}))?["dof"].as_i64().unwrap_or(0);
    if related {
        for (kind, between) in relations(&step("sketch.inspect", json!({}))?) {
            dof = relate(kind, between)?.unwrap_or(dof);
        }
    }
    for size in round_sizes(&step("sketch.inspect", json!({}))?, related) {
        if dof <= 0 {
            break;
        }
        // Made as measured: where others fix it a few millionths off its round value, SolidCraft
        // refuses that value, and a refused command ends the run.
        let args = json!({"entities": size.between, "type": size.kind, "if_redundant": "driven", "scale_sketch": false});
        let made = step("sketch.dimension", args)?;
        if made["driven"].as_bool() == Some(true) {
            if let Some(ids) = made_ids(&made, "dimensions") {
                step("sketch.delete", json!({"entities": ids}))?;
            }
            continue;
        }
        dof = made["sketch"]["dof"].as_i64().unwrap_or(dof);
        if let (Some(v), Some(name)) = (size.value.filter(|_| related), made["param"].as_str())
            && made["measured"].as_f64().is_none_or(|m| (m - v).abs() > 1e-9)
        {
            let changes = serde_json::Map::from_iter([(name.to_string(), json!(v))]);
            step("parameters.change", json!({"changes": changes}))?;
        }
    }
    Ok(())
}

/// Gives the open sketch a relation, or takes it out again where others fix it already (decision
/// 255-p1.2): the degrees of freedom left. (SolidCraft can refuse such a one itself, but a refused
/// command ends the run.)
fn relate(kind: &str, between: Value) -> Result<Option<i64>, String> {
    let made = step(&format!("sketch.constraint.{kind}"), between)?;
    // A polygon's constraints are several, and some may always follow.
    if let Some(ids) = unneeded(&made).filter(|_| kind != "polygon") {
        step("sketch.delete", json!({"entities": ids}))?;
    }
    Ok(made["sketch"]["dof"].as_i64())
}

/// The constraints a command made that only say what others fix already.
fn unneeded(made: &Value) -> Option<Value> {
    made_ids(made, "constraints").filter(|_| made["redundant"].as_bool() == Some(true))
}

/// What a command made of a kind, by id. SolidCraft can answer that a size or a relation adds
/// nothing without having made one, and then there is nothing to take out: it refuses a
/// `sketch.delete` without ids, which would end the run.
fn made_ids(made: &Value, kind: &str) -> Option<Value> {
    made["created"][kind].as_array().filter(|ids| !ids.is_empty()).map(|ids| json!(ids))
}

/// How far a drawn point can be from its place: it is drawn to 1e-6 mm, and the solver moves it by
/// as much again.
const DRAWN: f64 = 3e-6;

/// A straight curve of an inspected sketch: its id and its two ends.
type Line = (String, P2, P2);

fn p2(v: &Value) -> Option<P2> {
    Some([v[0].as_f64()?, v[1].as_f64()?])
}

/// The inspected sketch's drawn lines (no construction lines).
fn lines(inspected: &Value) -> Vec<Line> {
    let drawn = |c: &&Value| c["type"].as_str() == Some("line") && c["construction"].as_bool() != Some(true);
    inspected["curves"].as_array().into_iter().flatten().filter(drawn).filter_map(|c| Some((c["id"].as_str()?.to_string(), p2(&c["start_at"])?, p2(&c["end_at"])?))).collect()
}

fn slanted(a: P2, b: P2) -> bool {
    (0..2).all(|k| (a[k] - b[k]).abs() > 2.0 * DRAWN)
}

/// How far the line passes from the origin, and how far off that can be: a short line far from the
/// origin points past it by its ends' noise many times over.
fn reach(a: P2, b: P2) -> (f64, f64) {
    let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-12);
    let far = a[0].hypot(a[1]).max(b[0].hypot(b[1]));
    ((a[0] * b[1] - a[1] * b[0]).abs() / len, DRAWN * (1.0 + far / len))
}

fn apart(p: P2, q: P2) -> f64 {
    (p[0] - q[0]).hypot(p[1] - q[1])
}

/// The closed chains of lines drawn one after the other.
fn closed(lines: &[Line]) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut from = 0;
    while from < lines.len() {
        let mut to = from + 1;
        while to < lines.len() && apart(lines[to - 1].2, lines[to].1) <= 2.0 * DRAWN {
            to += 1;
        }
        if apart(lines[to - 1].2, lines[from].1) <= 2.0 * DRAWN {
            out.push(from..to);
        }
        from = to;
    }
    out
}

/// A star: its lines, equally long, and the two circles its corners lie on by turns, the first
/// line's start on the first.
#[derive(Debug, PartialEq)]
struct Star {
    lines: Vec<String>,
    centre: P2,
    radii: [f64; 2],
    /// A corner straight above or beside the centre: which, and the relation.
    level: Option<(usize, &'static str)>,
}

/// The stars among the lines whose two circles have a round diameter (decision 255-p3.1).
fn stars(lines: &[Line]) -> Vec<Star> {
    let near = 2.0 * DRAWN;
    let star = |chain: &[Line]| -> Option<Star> {
        let n = chain.len();
        if n < 6 || n % 2 == 1 {
            return None;
        }
        let centre: P2 = std::array::from_fn(|k| chain.iter().map(|l| l.1[k]).sum::<f64>() / n as f64);
        let centre = if centre.iter().all(|v| v.abs() <= DRAWN) { [0.0; 2] } else { centre };
        let radii = [apart(chain[0].1, centre), apart(chain[1].1, centre)].map(|r| 0.5 * profile::typed(2.0 * r, profile::TYPED));
        let side = apart(chain[0].1, chain[0].2);
        // Each side goes on round the centre the same way.
        let about = |l: &Line| (l.1[0] - centre[0]) * (l.2[1] - centre[1]) - (l.1[1] - centre[1]) * (l.2[0] - centre[0]);
        let fits = (radii[0] - radii[1]).abs() > profile::TYPED
            && chain.iter().enumerate().all(|(i, l)| (apart(l.1, centre) - radii[i % 2]).abs() <= near && (apart(l.1, l.2) - side).abs() <= 2.0 * near)
            && chain.iter().all(|l| about(l) * about(&chain[0]) > 0.0);
        let level = chain.iter().enumerate().find_map(|(i, l)| match [0, 1].map(|k| (l.1[k] - centre[k]).abs() <= DRAWN) {
            [true, false] => Some((i, "vertical")),
            [false, true] => Some((i, "horizontal")),
            _ => None,
        });
        fits.then(|| Star { lines: chain.iter().map(|l| l.0.clone()).collect(), centre, radii, level })
    };
    closed(lines).into_iter().filter_map(|c| star(&lines[c])).collect()
}

/// Draws a star's two construction circles in the open sketch and puts its corners on them, its
/// sides equal.
fn draw_star(star: &Star) -> Result<(), String> {
    let mut centre = if star.centre == [0.0; 2] { json!("origin") } else { json!(star.centre) };
    let mut circles = Vec::new();
    for r in star.radii {
        let made = step("sketch.circle.center", json!({"center": centre, "radius": r, "construction": true}))?;
        let id = made["curves"][0].as_str().ok_or("a circle without an id")?.to_string();
        if star.centre != [0.0; 2] {
            centre = json!(format!("{id}.center"));
        }
        circles.push(id);
    }
    for (line, circle) in star.lines.iter().zip(circles.iter().cycle()) {
        relate("coincident", json!({"a": format!("{line}.start"), "b": circle}))?;
    }
    step("sketch.constraint.equal", json!({"curves": star.lines}))?;
    if let Some((i, kind)) = star.level {
        let corner = star.lines.get(i).map(|l| format!("{l}.start"));
        relate(kind, json!({"points": [format!("{}.center", circles[0]), corner]}))?;
    }
    Ok(())
}

/// The regular polygons among the lines, each its lines' places in order: closed chains of five or
/// more, all equally long and turning equally. (A square's sides have their relations already.)
fn polygons(lines: &[Line]) -> Vec<Vec<usize>> {
    let mut out = Vec::new();
    for range in closed(lines) {
        let chain = &lines[range.clone()];
        let n = chain.len();
        let sides: Vec<P2> = chain.iter().map(|l| [l.2[0] - l.1[0], l.2[1] - l.1[1]]).collect();
        let length = |s: P2| s[0].hypot(s[1]);
        // Both products of neighbouring sides are the same all round.
        let turn = |i: usize| -> P2 {
            let (u, v) = (sides[i], sides[(i + 1) % n]);
            [u[0] * v[0] + u[1] * v[1], u[0] * v[1] - u[1] * v[0]]
        };
        let near = 4.0 * DRAWN;
        let regular = n >= 5
            && sides.iter().all(|s| (length(*s) - length(sides[0])).abs() <= near)
            && (1..n).all(|i| apart(turn(i), turn(0)) <= 4.0 * near * length(sides[0]));
        if regular {
            out.push(range.collect());
        }
    }
    out
}

/// The regular polygons of an inspected sketch whose neighbouring sides share their corner's point:
/// SolidCraft refuses the constraint where two points only lie on each other, and a refused command
/// ends the run.
fn joined_polygons(inspected: &Value, lines: &[Line]) -> Vec<Vec<usize>> {
    let end = |i: usize, which: &str| inspected["curves"].as_array()?.iter().find(|c| c["id"].as_str() == Some(lines[i].0.as_str()))?[which].as_str();
    let mut out = polygons(lines);
    out.retain(|p| p.iter().zip(p.iter().cycle().skip(1)).all(|(&i, &j)| end(i, "end").is_some_and(|e| end(j, "start") == Some(e))));
    out
}

/// Holds the open sketch's `lines` as a regular polygon where it is drawn (decision 438-p3.1): its
/// centre by its place, and its turn by an angle when no side runs along an axis. Its size is left
/// to its dimension. Does nothing for lines that SolidCraft would refuse.
pub fn hold_polygon(ids: &[String]) -> Result<(), String> {
    let inspected = step("sketch.inspect", json!({}))?;
    let lines = lines(&inspected);
    let Some(sides) = joined_polygons(&inspected, &lines).into_iter().find(|p| p.len() == ids.len() && p.iter().all(|&i| ids.contains(&lines[i].0))) else { return Ok(()) };
    let made = step("sketch.constraint.polygon", json!({"lines": ids}))?;
    let Some(circle) = made["created"]["curves"][0].as_str() else { return Ok(()) };
    let centre = format!("{circle}.center");
    let at = middle(&lines, &sides);
    match at.map(|v| v.abs() <= DRAWN) {
        [true, true] => drop(step("sketch.constraint.coincident", json!({"a": centre, "b": "origin"}))?),
        on => {
            for (k, kind) in [(0, "distance_x"), (1, "distance_y")] {
                if on[k] {
                    step(&format!("sketch.constraint.{}", ["vertical", "horizontal"][k]), json!({"points": ["origin", centre]}))?;
                    continue;
                }
                let mut size = json!({"entities": ["origin", centre], "type": kind, "if_redundant": "driven", "scale_sketch": false});
                if is_typed(at[k], DRAWN) {
                    size["value"] = json!(profile::typed(at[k].abs(), profile::TYPED));
                }
                step("sketch.dimension", size)?;
            }
        }
    }
    if sides.iter().all(|&i| slanted(lines[i].1, lines[i].2)) {
        step("sketch.dimension", json!({"entities": ["x", ids[0]], "type": "angle", "if_redundant": "driven", "scale_sketch": false}))?;
    }
    Ok(())
}

/// The middle of the corners of a closed chain among the lines.
fn middle(lines: &[Line], chain: &[usize]) -> P2 {
    std::array::from_fn(|k| chain.iter().map(|&i| lines[i].1[k]).sum::<f64>() / chain.len() as f64)
}

/// Whether the inspected sketch has the circle through the polygon's corners that its constraint
/// draws: it is held already ([`hold_polygon`]).
fn held(inspected: &Value, lines: &[Line], polygon: &[usize]) -> bool {
    let centre = middle(lines, polygon);
    let radius = apart(lines[polygon[0]].1, centre);
    let circles = inspected["curves"].as_array().into_iter().flatten().filter(|c| c["type"].as_str() == Some("circle") && c["construction"].as_bool() == Some(true));
    circles.filter_map(|c| Some((p2(&c["center_at"])?, c["radius"].as_f64()?))).any(|(q, r)| apart(q, centre) <= 4.0 * DRAWN && (r - radius).abs() <= 4.0 * DRAWN)
}

/// Whether the polyline `run` is a regular polygon, its last point its first again: it is drawn
/// closed then, so that its corners are shared ([`joined_polygons`]).
pub fn is_regular(run: &[P2]) -> bool {
    let sides: Vec<Line> = run.windows(2).map(|w| (String::new(), w[0], w[1])).collect();
    polygons(&sides).first().is_some_and(|p| p.len() == sides.len())
}

/// The relations a person gives a sketch that auto-constrain doesn't look for, each a constraint's
/// kind and what it is between (decision 255-p1.1): a slanted line square or parallel to one drawn
/// before it, one that runs through the origin, a regular polygon (decision 255-p2.1), a centre
/// straight above or beside the origin, and an edge along one of its axes (decision 443-p5.2). A star's sides have theirs already ([`draw_star`]).
fn relations(inspected: &Value) -> Vec<(&'static str, Value)> {
    let lines = lines(inspected);
    let polygons = joined_polygons(inspected, &lines);
    let mut out: Vec<(&str, Value)> = polygons.iter().filter(|p| !held(inspected, &lines, p)).map(|p| ("polygon", json!({"lines": p.iter().map(|&i| &lines[i].0).collect::<Vec<_>>()}))).collect();
    let stars = stars(&lines);
    let in_one = |i: usize| polygons.iter().any(|p| p.contains(&i)) || stars.iter().any(|s| s.lines.contains(&lines[i].0));
    for (j, (id, a, b)) in lines.iter().enumerate().filter(|(j, l)| slanted(l.1, l.2) && !in_one(*j)) {
        let first = lines[..j].iter().filter(|l| slanted(l.1, l.2)).find_map(|(other, c, d)| {
            let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
            let (l, m) = (u[0].hypot(u[1]), v[0].hypot(v[1]));
            let within = 2.0 * DRAWN * (1.0 / l + 1.0 / m);
            let kind = if (u[0] * v[1] - u[1] * v[0]).abs() <= within * l * m {
                "parallel"
            } else if (u[0] * v[0] + u[1] * v[1]).abs() <= within * l * m {
                "perpendicular"
            } else {
                return None;
            };
            Some((kind, json!({"a": other, "b": id})))
        });
        out.extend(first);
        let ends_there = [a, b].iter().any(|p| p[0].hypot(p[1]) <= 2.0 * DRAWN);
        let (off, noise) = reach(*a, *b);
        if off <= noise && !ends_there {
            out.push(("coincident", json!({"a": "origin", "b": id})));
        }
    }
    out.extend(mirrored(&lines).into_iter().filter(|(i, j)| !in_one(*i) && !in_one(*j)).map(|(i, j)| ("equal", json!({"curves": [lines[i].0, lines[j].0]}))));
    let mut seen: Vec<&str> = Vec::new();
    for c in inspected["curves"].as_array().into_iter().flatten() {
        let (Some(at), Some(centre)) = (p2(&c["center_at"]), c["center"].as_str()) else { continue };
        if seen.contains(&centre) {
            continue;
        }
        seen.push(centre);
        let on = at.map(|v| v.abs() <= DRAWN);
        if on[0] != on[1] {
            out.push((if on[0] { "vertical" } else { "horizontal" }, json!({"points": ["origin", centre]})));
        }
    }
    // An edge along one of the origin's axes, past the origin: nothing else says its place, which is 0.
    for c in inspected["curves"].as_array().into_iter().flatten().filter(|c| c["type"].as_str() == Some("line") && c["construction"].as_bool() != Some(true)) {
        let (Some(a), Some(b), Some(start)) = (p2(&c["start_at"]), p2(&c["end_at"]), c["start"].as_str()) else { continue };
        let on = [0, 1].map(|k| a[k].abs() <= DRAWN && b[k].abs() <= DRAWN);
        if on[0] != on[1] && [a, b].iter().all(|p| p[0].hypot(p[1]) > 2.0 * DRAWN) {
            out.push((if on[0] { "vertical" } else { "horizontal" }, json!({"points": ["origin", start]})));
        }
    }
    out
}

/// Pairs of slanted lines that mirror each other about one of the origin's axes, each line in one
/// pair at most: a point's two flanks (decision 255-p6.2).
fn mirrored(lines: &[Line]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (j, (_, a, b)) in lines.iter().enumerate().filter(|(_, l)| slanted(l.1, l.2)) {
        let twin = |l: &Line| {
            [[-1.0, 1.0], [1.0, -1.0]].iter().any(|m| {
                let [p, q] = [l.1, l.2].map(|p| [p[0] * m[0], p[1] * m[1]]);
                (apart(p, *a).max(apart(q, *b))).min(apart(p, *b).max(apart(q, *a))) <= 2.0 * DRAWN
            })
        };
        let free = |i: usize| out.iter().all(|(m, n)| *m != i && *n != i);
        if let Some(i) = (0..j).find(|&i| free(i) && slanted(lines[i].1, lines[i].2) && twin(&lines[i])) {
            out.push((i, j));
        }
    }
    out
}

/// How far a thickness can be from its round value: the STL's noise at both of its sides. Chance
/// puts one number in fifty this near to two decimals.
const NEARLY: f64 = 1e-4;

/// The round distances between slanted lines that are parallel, and from an arc's centre to a
/// straight line, where the line's own place isn't round (decision 255-p6.1). None is given its
/// round number here: [`type_long`] types it, if the drawing allows.
fn thicknesses(inspected: &Value, lines: &[Line]) -> Vec<Size> {
    let round = |v: f64, near: f64| v > near && (v - profile::typed(v, profile::TYPED)).abs() <= near;
    // The distance of a point from a line.
    let off = |p: P2, l: &Line| reach([l.1[0] - p[0], l.1[1] - p[1]], [l.2[0] - p[0], l.2[1] - p[1]]);
    let placed = |l: &Line| {
        let (d, noise) = off([0.0; 2], l);
        d <= noise || round(d, noise)
    };
    let size = |a: &str, b: &str| Size { between: vec![a.to_string(), b.to_string()], kind: "distance", value: None };
    let loose: Vec<&Line> = lines.iter().filter(|l| !placed(l)).collect();
    let mut out = Vec::new();
    for (j, l) in loose.iter().enumerate().filter(|(_, l)| slanted(l.1, l.2)) {
        let v = [l.2[0] - l.1[0], l.2[1] - l.1[1]];
        let across = loose[..j].iter().filter(|k| slanted(k.1, k.2)).find(|k| {
            let u = [k.2[0] - k.1[0], k.2[1] - k.1[1]];
            let within = 2.0 * DRAWN * (u[0].hypot(u[1]) + v[0].hypot(v[1]));
            let middle = [0.5 * (l.1[0] + l.2[0]), 0.5 * (l.1[1] + l.2[1])];
            (u[0] * v[1] - u[1] * v[0]).abs() <= within && round(off(middle, k).0, NEARLY)
        });
        out.extend(across.map(|k| size(&k.0, &l.0)));
    }
    let mut seen: Vec<P2> = Vec::new();
    for c in inspected["curves"].as_array().into_iter().flatten() {
        let (Some(at), Some(centre)) = (p2(&c["center_at"]), c["center"].as_str()) else { continue };
        if at[0].hypot(at[1]) <= DRAWN || seen.iter().any(|s| apart(*s, at) <= 2.0 * DRAWN) {
            continue;
        }
        seen.push(at);
        out.extend(loose.iter().filter(|l| round(off(at, l).0, NEARLY)).map(|l| size(centre, &l.0)));
    }
    out
}

/// A dimension to give: what it is between, its type, and its value where it is typed (an angle is
/// measured: which of the two between a pair of lines it is, SolidCraft picks).
#[derive(Debug, PartialEq)]
struct Size {
    between: Vec<String>,
    kind: &'static str,
    value: Option<f64>,
}

/// The sizes of the inspected sketch that are round, in the order [`round_first`] gives them. With
/// `related`, a slanted line whose run and rise aren't round is placed by its distance from the
/// origin and its angle.
fn round_sizes(inspected: &Value, related: bool) -> Vec<Size> {
    let near = if related { DRAWN } else { 1e-6 };
    let round = |v: f64| v.abs() > near && (v - profile::typed(v, profile::TYPED)).abs() <= near;
    let size = |between: &[&str], kind: &'static str, v: f64| Size { between: between.iter().map(|s| s.to_string()).collect(), kind, value: Some(profile::typed(v.abs(), profile::TYPED)) };
    let axes = ["distance_x", "distance_y"];
    // A regular polygon is sized across its flats: three sides' distances fix it and its place.
    let lines = lines(inspected);
    let polygons = if related { joined_polygons(inspected, &lines) } else { Vec::new() };
    let flats = polygons.iter().flat_map(|p| p.iter().take(3)).map(|&i| &lines[i]).filter_map(|(id, a, b)| {
        let (off, noise) = reach(*a, *b);
        (off > noise && (off - profile::typed(off, profile::TYPED)).abs() <= noise).then(|| size(&["origin", id], "distance", off))
    });
    let (mut radii, mut centres, mut slants, mut turned, mut lone, mut corners) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for c in inspected["curves"].as_array().into_iter().flatten() {
        let Some(id) = c["id"].as_str() else { continue };
        if let (Some(r), Some(q), Some(centre)) = (c["radius"].as_f64(), p2(&c["center_at"]), c["center"].as_str()) {
            let (v, kind) = if c["type"].as_str() == Some("circle") { (2.0 * r, "diameter") } else { (r, "radius") };
            if round(v) {
                radii.push(size(&[id], kind, v));
            }
            centres.extend((0..2).filter(|&k| round(q[k])).map(|k| size(&["origin", centre], axes[k], q[k])));
        }
        if let (Some(a), Some(b), Some(start), Some(end)) = (p2(&c["start_at"]), p2(&c["end_at"]), c["start"].as_str(), c["end"].as_str()) {
            if c["type"].as_str() == Some("line") && slanted(a, b) {
                let along: Vec<usize> = (0..2).filter(|&k| round(a[k] - b[k])).collect();
                if related && along.len() < 2 && c["construction"].as_bool() != Some(true) {
                    let (off, noise) = reach(a, b);
                    if (off - profile::typed(off, profile::TYPED)).abs() <= noise && off > noise {
                        turned.push(size(&["origin", id], "distance", off));
                    }
                    let angle = (b[1] - a[1]).atan2(b[0] - a[0]).to_degrees();
                    if (2.0 * angle - (2.0 * angle).round()).abs() <= 2e-3 {
                        turned.push(Size { between: vec!["x".to_string(), id.to_string()], kind: "angle", value: None });
                    }
                }
                // One of the two alone says less than the distance and the angle.
                let to = if related && along.len() < 2 { &mut lone } else { &mut slants };
                to.extend(along.into_iter().map(|k| size(&[start, end], axes[k], a[k] - b[k])));
            }
            corners.extend((0..2).filter(|&k| round(a[k])).map(|k| size(&["origin", start], axes[k], a[k])));
        }
    }
    let thick = if related { thicknesses(inspected, &lines) } else { Vec::new() };
    flats.chain(radii).chain(centres).chain(slants).chain(turned).chain(thick).chain(lone).chain(corners).collect()
}

/// Types the long dimensions of the finished `sketch`, as many as it takes. A group that conflicts
/// with the sketch's constraints, or moves the drawing too far ([`holds`]), is halved; a dimension
/// refused on its own keeps its value.
///
/// Each group is first tried in a copy of the design: SolidCraft refuses a change that conflicts,
/// and a refused command would end the run.
fn type_long(sketch: &Value, tol: f64, limit: f64) -> Result<(), String> {
    if tol < 0.5 * profile::TYPED {
        return Ok(());
    }
    let before = step("sketch.inspect", json!({"sketch": sketch}))?;
    let drawn = points(&before);
    let mut groups: Vec<Vec<Long>> = long(&before, tol).chunks(GROUP).map(<[Long]>::to_vec).collect();
    groups.reverse();
    let mut tries = 0;
    while let Some(group) = groups.pop() {
        tries += 1;
        if tries > TRIES {
            break;
        }
        if !taken(sketch, &group, &drawn, limit)? && group.len() > 1 {
            let (a, b) = group.split_at(group.len() / 2);
            groups.extend([b.to_vec(), a.to_vec()]);
        }
    }
    Ok(())
}

/// Changes the dimensions of `group` together; whether they stayed changed.
fn taken(sketch: &Value, group: &[Long], drawn: &[P2], limit: f64) -> Result<bool, String> {
    let set: serde_json::Map<String, Value> = group.iter().map(|(p, v)| (p.clone(), json!(v))).collect();
    let tried = step("inspect.parameter_variants", json!({"variants": [{"name": "typed", "set": set}]}))?;
    let result = &tried["results"][0];
    let clean = ["failed", "sketches_failed", "sketches_flipped"].iter().all(|k| result["diagnostics"][k].as_array().is_none_or(Vec::is_empty));
    if result["ok"].as_bool() != Some(true) || !clean {
        return Ok(false);
    }
    let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
    step("parameters.change", json!({"changes": set}))?;
    let now = points(&step("sketch.inspect", json!({"sketch": sketch}))?);
    let near = holds(drawn, &now, limit);
    step("edit.restore_checkpoint", if near { json!({"checkpoint": checkpoint, "forget": true}) } else { json!({"checkpoint": checkpoint}) })?;
    Ok(near)
}

fn is_typed(v: f64, near: f64) -> bool {
    (v / profile::TYPED - (v / profile::TYPED).round()).abs() * profile::TYPED <= near
}

/// Whether the points `now` still are the drawing: none more than `limit` from where it was drawn,
/// and no coordinate that was typed moved off its number. A gusset's slanted edge at 42.43 for
/// 42.4264 put its corner at 40.005 for 40, and a dome's centre off the axis it turns about. One that
/// only follows from others can be 0.00001 off its number, and counts as typed too: net-cup's floor
/// at 1.599995 went to 1.605.
fn holds(drawn: &[P2], now: &[P2], limit: f64) -> bool {
    now.len() == drawn.len()
        && now.iter().zip(drawn).all(|(n, d)| (n[0] - d[0]).hypot(n[1] - d[1]) <= limit && (0..2).all(|k| [1e-6, 1e-5].iter().all(|&near| !is_typed(d[k], near) || is_typed(n[k], near))))
}

/// The points of an inspected sketch by their ids.
fn places(inspected: &Value) -> Vec<(String, P2)> {
    inspected["points"].as_array().into_iter().flatten().filter_map(|p| Some((p["id"].as_str()?.to_string(), p2(&p["at"])?))).collect()
}

/// Whether every coordinate `drawn` on a typed number is still on it, to the noise of drawing it
/// (decision 255-p1.4).
fn keeps_places(drawn: &[(String, P2)], now: &[(String, P2)]) -> bool {
    drawn.iter().all(|(id, at)| now.iter().any(|(other, p)| other == id && (0..2).all(|k| !is_typed(at[k], 1e-6) || (p[k] - at[k]).abs() <= DRAWN)))
}

/// Whether every point `drawn` is still there and in its place, to the noise of drawing it.
fn stay(drawn: &[(String, P2)], now: &[(String, P2)]) -> bool {
    drawn.iter().all(|(id, at)| now.iter().any(|(other, p)| other == id && apart(*at, *p) <= DRAWN))
}

fn points(inspected: &Value) -> Vec<P2> {
    inspected["points"].as_array().into_iter().flatten().filter_map(|p| Some([p["at"][0].as_f64()?, p["at"][1].as_f64()?])).collect()
}

/// The inspected sketch's dimensions in mm that aren't typed, with their typed values. Left out:
/// angles, driven dimensions, one given by a named parameter, and one that would come to 0.
fn long(inspected: &Value, tol: f64) -> Vec<Long> {
    inspected["constraints"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["type"].as_str() != Some("angle") && c["driven"].as_bool() != Some(true))
        .filter_map(|c| {
            let (param, value, expression) = (c["param"].as_str()?, c["value"].as_f64()?, c["expression"].as_str()?);
            expression.trim_end_matches("mm").trim().parse::<f64>().ok()?;
            let to = profile::typed(value, tol);
            (to != 0.0 && (to - value).abs() > 1e-9).then(|| (param.to_string(), to))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_coordinate_stays_typed() {
        let drawn = [[5.0, 35.0], [35.0, 5.0], [5.7735, 2.0]];
        // A point that was not round may move a little, and one that was may move to another round place.
        assert!(holds(&drawn, &[[5.0, 35.0], [35.01, 5.0], [5.77, 2.0]], 0.011));
        assert!(!holds(&drawn, &[[5.0, 35.005], [35.0, 5.0], [5.77, 2.0]], 0.01));
        assert!(!holds(&drawn, &[[5.0, 35.0], [35.0, 5.0], [5.75, 2.0]], 0.01), "too far");
        assert!(!holds(&drawn, &drawn[..2], 0.01), "a point gone");
        // A place that follows from others is a few millionths off its number.
        assert!(!holds(&[[20.605541, 1.599995]], &[[20.605541, 1.605172]], 0.01));
        assert!(holds(&[[20.605541, 1.599995]], &[[20.61, 1.599995]], 0.01));
    }

    #[test]
    fn a_relation_that_others_fix_is_taken_out() {
        let made = |redundant: bool| json!({"constraint": "k5", "created": {"constraints": ["k5"], "curves": [], "dimensions": []}, "redundant": redundant});
        assert_eq!(unneeded(&made(true)), Some(json!(["k5"])));
        assert_eq!(unneeded(&made(false)), None);
        assert_eq!(unneeded(&json!({"constraint": "k5", "created": {"constraints": ["k5"]}})), None);
    }

    #[test]
    fn nothing_made_is_nothing_to_take_out() {
        let made = json!({"driven": true, "redundant": true, "created": {"constraints": [], "dimensions": []}});
        assert_eq!((unneeded(&made), made_ids(&made, "dimensions")), (None, None));
        assert_eq!(made_ids(&json!({"driven": true}), "dimensions"), None);
        assert_eq!(made_ids(&json!({"created": {"dimensions": ["d4"]}}), "dimensions"), Some(json!(["d4"])));
    }

    #[test]
    fn a_floor_that_would_only_follow_from_other_sizes_keeps_its_own() {
        let at = |y: f64| vec![("l5.end".to_string(), [4.0, y])];
        assert!(!keeps_places(&at(1.6), &at(1.599995)));
        assert!(keeps_places(&at(1.6), &at(1.600001)));
        // Not a typed place: it may be off by more.
        assert!(keeps_places(&at(1.605172), &at(1.60519)));
        assert!(!keeps_places(&at(1.6), &[]), "a point gone");
    }

    #[test]
    fn what_is_round_is_dimensioned_before_what_follows_from_it() {
        // A slanted line between two corners on round numbers, then an arc it runs up to.
        let sketch = json!({"curves": [
            {"type": "line", "id": "l1", "start": "l1.start", "end": "l1.end", "start_at": [35.0, 5.0], "end_at": [5.0, 35.0]},
            {"type": "arc", "id": "a1", "center": "a1.center", "center_at": [0.0, 12.5], "radius": 8.0, "start": "l1.end", "end": "a1.end", "start_at": [5.0, 35.0], "end_at": [7.7312, 9.1]},
        ]});
        let sizes: Vec<(String, &str)> = round_sizes(&sketch, false).into_iter().map(|s| (s.between.join(" "), s.kind)).collect();
        let want = [("a1", "radius"), ("origin a1.center", "distance_y"), ("l1.start l1.end", "distance_x"), ("l1.start l1.end", "distance_y"),
                    ("origin l1.start", "distance_x"), ("origin l1.start", "distance_y"), ("origin l1.end", "distance_x"), ("origin l1.end", "distance_y")];
        assert_eq!(sizes, want.map(|(e, k)| (e.to_string(), k)));
    }

    fn line(id: &str, a: P2, b: P2) -> Value {
        json!({"type": "line", "id": id, "start": format!("{id}.start"), "end": format!("{id}.end"), "start_at": a, "end_at": b})
    }

    fn arc(id: &str, c: P2, r: f64, a: P2, b: P2) -> Value {
        json!({"type": "arc", "id": id, "center": format!("{id}.center"), "center_at": c, "radius": r, "start": format!("{id}.start"), "end": format!("{id}.end"), "start_at": a, "end_at": b})
    }

    #[test]
    fn a_lug_turned_round_the_axis_is_held_by_its_width_and_its_angle() {
        // 16 wide, from 25.8 out to R28.3, its middle at 60 degrees below the axis.
        let sketch = json!({"curves": [
            line("l1", [-5.971797, -26.343455], [-6.644657, -27.508881]),
            arc("a1", [0.0, 0.0], 28.3, [-6.644657, -27.508881], [-20.501063, -19.50888]),
            line("l2", [-20.501063, -19.50888], [-19.828205, -18.343455]),
            line("l3", [-19.828205, -18.343455], [-5.971797, -26.343455]),
        ]});
        let found = relations(&sketch);
        assert_eq!(found, vec![("parallel", json!({"a": "l1", "b": "l2"})), ("perpendicular", json!({"a": "l1", "b": "l3"}))]);
        let sizes: Vec<(String, &str, Option<f64>)> = round_sizes(&sketch, true).into_iter().map(|s| (s.between.join(" "), s.kind, s.value)).collect();
        for want in [("a1", "radius", Some(28.3)), ("origin l1", "distance", Some(8.0)), ("x l1", "angle", None), ("origin l3", "distance", Some(25.8))] {
            assert!(sizes.contains(&(want.0.to_string(), want.1, want.2)), "{want:?} in {sizes:?}");
        }
    }

    #[test]
    fn a_hexagon_is_regular_and_sized_across_its_flats() {
        let ring = |r: f64, n: usize| -> Vec<Value> {
            let at = |k: usize| -> P2 {
                let (s, c) = (k as f64 / n as f64 * std::f64::consts::TAU).sin_cos();
                [c, s].map(|v| (v * r * 1e6).round() / 1e6)
            };
            let side = |k: usize| {
                let mut l = line(&format!("l{}", k + 1), at(k), at(k + 1));
                l["end"] = json!(format!("l{}.start", (k + 1) % n + 1));
                l
            };
            (0..n).map(side).collect()
        };
        // 10 across flats, centred on the origin.
        let hexagon = json!({"curves": ring(10.0 / 3f64.sqrt(), 6)});
        assert_eq!(relations(&hexagon), vec![("polygon", json!({"lines": ["l1", "l2", "l3", "l4", "l5", "l6"]}))]);
        let first: Vec<Size> = round_sizes(&hexagon, true).into_iter().take(3).collect();
        assert!(first.iter().all(|s| s.kind == "distance" && s.value == Some(5.0)), "{first:?}");
        // Its last side only lies on the first one's start: SolidCraft would refuse the constraint.
        let mut open = ring(10.0 / 3f64.sqrt(), 6);
        open[5]["end"] = json!("l6.end");
        assert!(relations(&json!({"curves": open})).iter().all(|r| r.0 != "polygon"));
        let corners: Vec<P2> = (0..7).map(|k| (k as f64 / 6.0 * std::f64::consts::TAU).sin_cos()).map(|(s, c)| [5.0 * c, 5.0 * s]).collect();
        assert!(is_regular(&corners) && !is_regular(&corners[..6]), "drawn closed only with its first point again");
        // One corner moved a hundredth: no longer regular.
        let mut bent = ring(10.0 / 3f64.sqrt(), 6);
        bent[0]["end_at"][0] = json!(bent[0]["end_at"][0].as_f64().expect("a number") + 0.01);
        bent[1]["start_at"] = bent[0]["end_at"].clone();
        assert!(relations(&json!({"curves": bent})).iter().all(|r| r.0 != "polygon"));
        // A square has its relations from auto-constrain.
        assert!(polygons(&lines(&json!({"curves": ring(10.0, 4)}))).is_empty());
    }

    #[test]
    fn a_wall_is_held_by_its_thickness_where_its_place_is_not_round() {
        // Two flanks at 45 degrees, 1 apart, and a slit 2 wide about an arc's centre.
        let r = 0.5f64.sqrt();
        let sketch = json!({"curves": [
            line("l1", [10.1234, 3.0], [14.1234, 7.0]),
            line("l2", [14.1234 + r, 7.0 - r], [10.1234 + r, 3.0 - r]),
            line("l3", [41.33871, 40.2], [41.33871, 42.2]),
            line("l4", [43.33877, 42.2], [43.33877, 40.2]),
            arc("a1", [42.33874, 49.16415], 9.0, [41.33871, 40.219885], [30.0, 49.0]),
            arc("a2", [42.33874, 49.16415], 7.0, [41.33871, 42.235955], [43.33877, 42.235955]),
        ]});
        let found: Vec<String> = thicknesses(&sketch, &lines(&sketch)).into_iter().map(|s| s.between.join(" ")).collect();
        assert_eq!(found, ["l1 l2", "a1.center l3", "a1.center l4"]);
        // A line at a round place has a size of its own already.
        let placed = json!({"curves": [line("l3", [41.34, 40.2], [41.34, 42.2]), arc("a1", [42.34, 49.0], 9.0, [41.34, 40.2], [30.0, 49.0])]});
        assert_eq!(thicknesses(&placed, &lines(&placed)), vec![]);
    }

    #[test]
    fn a_points_two_flanks_are_equal() {
        let (left, right) = (line("l1", [-3.246933, 22.54554], [0.0, 25.0]), line("l2", [0.0, 25.0], [3.246933, 22.54554]));
        let equal = ("equal", json!({"curves": ["l1", "l2"]}));
        assert!(relations(&json!({"curves": [left, right]})).contains(&equal));
        let off = line("l2", [0.0, 25.0], [3.25, 22.54554]);
        assert!(!relations(&json!({"curves": [left, off]})).contains(&equal));
    }

    #[test]
    fn a_star_is_two_circles_and_equal_sides() {
        let ring = |c: P2, r: [f64; 2]| -> Vec<Value> {
            let at = |k: usize| -> P2 {
                let (s, co) = ((0.25 + k as f64 / 10.0) * std::f64::consts::TAU).sin_cos();
                [c[0] + co * r[k % 2], c[1] + s * r[k % 2]].map(|v| (v * 1e6).round() / 1e6)
            };
            (0..10).map(|k| line(&format!("l{}", k + 1), at(k), at((k + 1) % 10))).collect()
        };
        let found = |curves: Vec<Value>| stars(&lines(&json!({"curves": curves})));
        let star = found(ring([0.0, 0.0], [30.0, 15.0]));
        assert_eq!(star.len(), 1);
        assert_eq!((star[0].centre, star[0].radii, star[0].level, star[0].lines.len()), ([0.0, 0.0], [30.0, 15.0], Some((0, "vertical")), 10));
        assert!(relations(&json!({"curves": ring([0.0, 0.0], [30.0, 15.0])})).is_empty());
        let beside = found(ring([40.0, 25.5], [30.0, 15.0]));
        assert!(beside.len() == 1 && apart(beside[0].centre, [40.0, 25.5]) < DRAWN, "{beside:?}");
        // Not a star: a regular ten-sided ring, circles whose sizes aren't round, a corner moved.
        assert!(found(ring([0.0, 0.0], [30.0, 30.0])).is_empty());
        assert!(found(ring([0.0, 0.0], [30.0, 15.0033])).is_empty());
        let mut bent = ring([0.0, 0.0], [30.0, 15.0]);
        bent[3]["end_at"] = json!([bent[3]["end_at"][0].as_f64().expect("a number") + 0.01, bent[3]["end_at"][1]]);
        bent[4]["start_at"] = bent[3]["end_at"].clone();
        assert!(found(bent).is_empty());
    }

    #[test]
    fn a_side_through_the_axis_and_a_centre_above_it_are_said() {
        // A slot's end at 45 degrees, and a knuckle whose centre is straight above the origin.
        let sketch = json!({"curves": [
            line("l1", [19.304026, 19.304005], [18.243365, 18.243344]),
            line("l2", [0.0, 0.0], [3.0, 4.0]),
            line("l3", [3.872983, 3.0], [4.5, 3.2]),
            arc("a1", [0.0, 4.0], 4.0, [3.872983, 3.0], [0.0, 0.0]),
        ]});
        assert_eq!(relations(&sketch), vec![("coincident", json!({"a": "origin", "b": "l1"})), ("vertical", json!({"points": ["origin", "a1.center"]}))]);
    }

    #[test]
    fn an_edge_along_an_axis_is_level_with_the_origin() {
        let sketch = |a: P2, b: P2| json!({"curves": [line("l1", a, b)]});
        assert_eq!(relations(&sketch([15.0, 0.0], [-15.0, 0.0])), vec![("horizontal", json!({"points": ["origin", "l1.start"]}))]);
        assert_eq!(relations(&sketch([0.0, 5.0], [0.0, 12.0])), vec![("vertical", json!({"points": ["origin", "l1.start"]}))]);
        // One that starts at the origin is on it already, and one beside the axis has a distance.
        assert!(relations(&sketch([0.0, 0.0], [0.0, 12.0])).is_empty());
        assert!(relations(&sketch([15.0, 3.0], [-15.0, 3.0])).is_empty());
    }

    #[test]
    fn a_placed_cut_keeps_its_points() {
        let at = |x: f64| vec![("l1.start".to_string(), [x, 5.0]), ("l1.end".to_string(), [3.0, 4.0])];
        let mut more = at(19.304026);
        more.push(("c1.center".to_string(), [0.0, 0.0]));
        assert!(stay(&at(19.304025), &more), "the noise of drawing it, and a point of a construction circle");
        assert!(!stay(&at(19.304026), &at(19.30404)), "a film between two cuts");
        assert!(!stay(&more, &at(19.304026)), "a point gone");
    }

    #[test]
    fn only_long_lengths_of_their_own_are_typed() {
        let sketch = json!({"constraints": [
            {"type": "horizontal", "id": "k1"},
            {"type": "length", "param": "d1", "value": 5.7735, "expression": "5.7735"},
            {"type": "distance_x", "param": "d2", "value": 26.41, "expression": "26.41"},
            {"type": "radius", "param": "d3", "value": 5.999999, "expression": "5.999999 mm"},
            {"type": "angle", "param": "d4", "value": 33.3333, "expression": "33.3333 deg"},
            {"type": "length", "param": "d5", "value": 12.3456, "expression": "base_length"},
            {"type": "length", "param": "d6", "value": 12.3456, "expression": "12.3456", "driven": true},
            {"type": "length", "param": "d7", "value": 0.004, "expression": "0.004"},
        ]});
        assert_eq!(long(&sketch, 0.005), vec![("d1".to_string(), 5.77), ("d3".to_string(), 6.0)]);
    }
}
