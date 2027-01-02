//! Recognisers (DESIGN.md §4.4): candidate designer features read from the sharp model, each
//! with the faces it explains. Extrusions ([`extrude`]), holes ([`hole`]) and shells
//! ([`shell`]), revolves ([`revolve`]), lofts ([`loft`]) and round tops that rise ([`crest`]).
//!
//! A candidate says what it is, where its sketch goes and what it explains: whole faces (caps,
//! hole walls, floors) and walls over a range of heights (a wall shared by a base and a boss
//! standing flush on it is explained in two parts).

pub mod bent;
mod beside;
pub mod block;
pub mod bore;
pub mod cove;
pub mod crest;
pub mod drawn;
pub mod drilled;
pub mod extrude;
pub mod flat;
pub mod foot;
mod arm;
pub mod full_round;
pub mod groove;
pub mod hole;
pub mod lettering;
pub mod lip;
pub mod level;
mod between;
pub mod loft;
pub mod notch;
pub mod obround;
pub mod pin;
pub mod rail;
pub mod region;
pub mod revolve;
pub mod rib;
pub mod hollow;
pub mod rim;
pub mod ring;
pub mod room;
pub mod slit;
mod section;
pub mod shell;
pub mod slanted;
pub mod slope;
pub mod slope_round;
pub mod spoke;
mod spun;
mod stepped;
pub mod sweep;
pub mod top;
pub mod tower;
pub mod trace;
pub mod trough;
pub mod turn_steps;
pub mod undercut;
pub mod web;

use crate::blends::Blends;
use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::Loop;
use crate::sharp::SharpModel;
use crate::surface::Surface;

/// What a candidate is, as a designer would call it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A solid prism: the part's base, or a body joined to it.
    Prism,
    /// A prism standing on a face of the part (a boss, a rib, an upright).
    Boss,
    /// A cut down to a floor, closed all round (a blind pocket).
    Pocket,
    /// A cut down to a floor, open to the side (a step or a slot).
    Step,
    /// A cut through the part.
    Through,
    Hole,
    /// The body hollowed to one wall thickness.
    Shell,
    /// A step of the hollow reading of a turned tube with branches ([`hollow`]): its solid base, its
    /// cavity or a branch's bore. They come together, in a tree that starts from them.
    Hollow,
    /// A turned base: a half profile revolved about an axis.
    Revolve,
    /// A loft between two sections: a base, or joined to or cut from the part.
    Loft,
    /// A base swept along a path of legs and bends (a bent tube or rod).
    Sweep,
    /// A round-bottomed groove cut along such a path.
    Channel,
}

impl Kind {
    /// The feature kind in the reply and the golden runner's scale.
    pub fn feature_kind(self) -> &'static str {
        match self {
            Kind::Prism | Kind::Boss => "extrude",
            Kind::Pocket | Kind::Step | Kind::Through | Kind::Hollow => "cut",
            Kind::Hole => "hole",
            Kind::Shell => "shell",
            Kind::Revolve => "revolve",
            Kind::Loft => "loft",
            Kind::Sweep | Kind::Channel => "sweep",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Prism => "prism",
            Kind::Boss => "boss",
            Kind::Pocket => "pocket",
            Kind::Step => "step",
            Kind::Through => "through cut",
            Kind::Hole => "hole",
            Kind::Shell => "shell",
            Kind::Hollow => "hollow",
            Kind::Revolve => "revolve",
            Kind::Loft => "loft",
            Kind::Sweep => "sweep",
            Kind::Channel => "groove",
        }
    }
}

/// A sketch plane: square to `normal`, its x and y in the world; 2D points are (p·x, p·y), so
/// every plane square to one direction shares the same 2D coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub normal: V3,
    pub x: V3,
    pub y: V3,
}

impl Frame {
    /// The frame square to `d`: a world plane's own frame when `d` is a world axis (either
    /// way), so sketches go on XY, XZ and YZ with SolidCraft's axes.
    pub fn along(d: V3) -> Frame {
        for (n, x, y) in [([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]), ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])] {
            if geom::dot(d, n).abs() > 1.0 - 1e-9 {
                return Frame { normal: n, x, y };
            }
        }
        let (x, y) = geom::frame(d);
        // x × y must be the normal.
        let y = if geom::dot(geom::cross(x, y), d) < 0.0 { geom::scale(y, -1.0) } else { y };
        Frame { normal: d, x, y }
    }

    pub fn to2(&self, p: V3) -> [f64; 2] {
        [geom::dot(p, self.x), geom::dot(p, self.y)]
    }

    /// The world point of `q` at `level` along the normal.
    pub fn to3(&self, q: [f64; 2], level: f64) -> V3 {
        geom::add(geom::scale(self.normal, level), geom::add(geom::scale(self.x, q[0]), geom::scale(self.y, q[1])))
    }

    pub fn level(&self, p: V3) -> f64 {
        geom::dot(p, self.normal)
    }
}

/// A prism: a profile (outer loop and islands) between two levels along the frame's normal.
#[derive(Debug, Clone)]
pub struct Prism {
    pub frame: Frame,
    pub outer: Loop,
    pub islands: Vec<Loop>,
    /// The sketch's level along the normal.
    pub sketch: f64,
    /// Where it goes to; `None`: through all, away from `towards`'s sign.
    pub to: Option<f64>,
    /// Through all: +1 along the normal, -1 against it.
    pub towards: f64,
    /// Whether it adds material (else it cuts).
    pub adds: bool,
    /// A point on the face the sketch goes on, when the part has one there.
    pub face_point: Option<V3>,
    /// Degrees the walls lean, positive when the far end is the wider (a drafted extrude).
    pub taper: f64,
    /// Sides leaning too far for a taper, or where the ends it meets stand straight: a Draft
    /// after the extrude (decision 6-p8b.1).
    pub draft: Option<Draft>,
}

/// A Draft of an extrude's sides.
#[derive(Debug, Clone)]
pub struct Draft {
    /// Degrees, narrowing along `pull`.
    pub angle: f64,
    /// A point on each side as the extrude makes it, before the draft.
    pub faces: Vec<V3>,
    /// On the neutral plane, where the sides stay.
    pub origin: V3,
    pub pull: V3,
}

#[derive(Debug, Clone)]
pub struct HoleShape {
    /// On the axis, at the mouth.
    pub at: V3,
    /// Into the material.
    pub into: V3,
    pub diameter: f64,
    /// From the mouth to the end of the straight wall; `None`: through.
    pub depth: Option<f64>,
    /// Diameter and depth.
    pub counterbore: Option<(f64, f64)>,
    /// Diameter at the mouth and included angle (degrees).
    pub countersink: Option<(f64, f64)>,
    /// The drill point's included angle (degrees).
    pub tip_angle: Option<f64>,
    /// The face the hole starts on.
    pub mouth_face: Option<u32>,
}

impl HoleShape {
    /// Whether this hole starts further down the axis of the hole `wide`, on its way in.
    pub(crate) fn goes_on_from(&self, wide: &Self, tol: f64) -> bool {
        let on = geom::sub(self.at, wide.at);
        let down = geom::dot(on, wide.into);
        self.diameter < wide.diameter - tol && geom::dot(self.into, wide.into) >= CAP_COS && down > tol && geom::norm(geom::sub(on, geom::scale(wide.into, down))) <= tol
    }
}

#[derive(Debug, Clone)]
pub enum Shape {
    Prism(Prism),
    Hole(HoleShape),
    Shell(shell::ShellShape),
    Revolve(revolve::RevolveShape),
    Loft(loft::LoftShape),
    Sweep(sweep::SweepShape),
}

/// A wall explained over a range of heights along a direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallSpan {
    pub face: u32,
    pub dir: V3,
    pub lo: f64,
    pub hi: f64,
}

#[derive(Debug, Clone)]
pub struct Candidate {
    pub kind: Kind,
    pub shape: Shape,
    /// Faces explained whole.
    pub faces: Vec<u32>,
    pub walls: Vec<WallSpan>,
    /// Faces that must be in the part before this is made (the face a boss stands on).
    pub needs: Vec<u32>,
    /// Walls whose far end falls short of the prism's (a block cut down later): each with the
    /// level it ends at.
    pub short: Vec<(u32, f64)>,
    pub confidence: f64,
}

impl Candidate {
    pub fn adds(&self) -> bool {
        matches!(&self.shape, Shape::Prism(p) if p.adds) || matches!(&self.shape, Shape::Loft(l) if l.adds)
    }
}

/// The STL as the recognisers see it.
pub struct Part<'a> {
    pub mesh: &'a Mesh,
    pub model: &'a FaceModel,
    pub sharp: &'a SharpModel,
    pub blends: &'a Blends,
    /// The run's tolerance.
    pub tol: f64,
    /// The bounding box's diagonal.
    pub size: f64,
    /// Each face's outward normal (its facets' mean).
    pub outward: Vec<V3>,
    /// Each face's vertices.
    pub verts: Vec<Vec<V3>>,
    /// The triangles along each direction a drill was tried in.
    beside: std::cell::RefCell<Vec<std::rc::Rc<beside::Beside>>>,
}

impl<'a> Part<'a> {
    pub fn new(mesh: &'a Mesh, model: &'a FaceModel, sharp: &'a SharpModel, blends: &'a Blends, tol: f64) -> Part<'a> {
        let s = mesh.stats();
        let size = geom::norm(geom::sub(s.bbox_max, s.bbox_min));
        let mut outward = Vec::with_capacity(model.faces.len());
        let mut verts = Vec::with_capacity(model.faces.len());
        for f in &model.faces {
            let mut sum = [0.0; 3];
            let mut seen = std::collections::HashSet::new();
            let mut vs = Vec::new();
            for &t in &f.triangles {
                if let Some((n, a)) = mesh.normal_area(t as usize) {
                    sum = geom::add(sum, geom::scale(n, a));
                }
                for &v in mesh.triangles.get(t as usize).map(|x| x.as_slice()).unwrap_or(&[]) {
                    if seen.insert(v)
                        && let Some(p) = mesh.vertices.get(v as usize)
                    {
                        vs.push(*p);
                    }
                }
            }
            outward.push(geom::unit(sum).unwrap_or([0.0; 3]));
            verts.push(vs);
        }
        Part { mesh, model, sharp, blends, tol, size, outward, verts, beside: Default::default() }
    }

    /// The mesh's triangles by where they lie across `dir`: made once for each direction.
    pub(crate) fn beside(&self, dir: V3) -> std::rc::Rc<beside::Beside> {
        let mut all = self.beside.borrow_mut();
        if let Some(b) = all.iter().find(|b| b.serves(dir)) {
            return b.clone();
        }
        // A part whose drills all go other ways needs no more than the last few.
        if all.len() >= 8 {
            all.remove(0);
        }
        all.push(std::rc::Rc::new(beside::Beside::new(self.mesh, dir)));
        all[all.len() - 1].clone()
    }

    pub fn surface(&self, f: u32) -> Option<&Surface> {
        self.model.faces.get(f as usize)?.surface.as_ref()
    }

    pub fn area(&self, f: u32) -> f64 {
        self.model.faces.get(f as usize).map_or(0.0, |x| x.area)
    }

    /// The face's lowest and highest vertex along `d`.
    pub fn span(&self, f: u32, d: V3) -> (f64, f64) {
        self.verts.get(f as usize).map_or((0.0, 0.0), |vs| vs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(geom::dot(*p, d)), hi.max(geom::dot(*p, d)))))
    }

    /// The face's extent along `d` in the sharp model: its vertices', stretched to the caps of
    /// `d` it meets (a wall that stops short of a cap at a round reaches the cap once the round
    /// is out).
    pub fn sharp_span(&self, f: u32, d: V3) -> (f64, f64) {
        let (mut lo, mut hi) = self.span(f, d);
        for (g, _) in self.sharp.neighbours(f) {
            if self.cap_side(g, d).is_some() {
                let l = self.level(g, d);
                lo = lo.min(l);
                hi = hi.max(l);
            }
        }
        (lo, hi)
    }

    /// The part's lowest and highest vertex along `d`.
    pub fn extent(&self, d: V3) -> (f64, f64) {
        self.mesh.vertices.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(geom::dot(*p, d)), hi.max(geom::dot(*p, d))))
    }

    /// Whether faces `f` and `g` lie on one surface: a plane or a cylinder that something standing on
    /// it, or cut across it, left as two faces.
    pub fn one_surface(&self, f: u32, g: u32) -> bool {
        use crate::surface::Surface::{Cylinder, Plane};
        let along = |d: &V3, e: &V3| geom::norm(geom::cross(*d, *e)) <= 1e-3;
        f == g
            || match (self.surface(f), self.surface(g)) {
                (Some(Cylinder { origin: o, axis: d, radius: r }), Some(Cylinder { origin: p, axis: e, radius: q })) => {
                    (r - q).abs() <= self.tol && along(d, e) && geom::norm(geom::cross(geom::sub(*p, *o), *d)) <= self.tol
                }
                (Some(Plane { point: o, normal: d }), Some(Plane { point: p, normal: e })) => along(d, e) && geom::dot(geom::sub(*p, *o), *d).abs() <= self.tol,
                _ => false,
            }
    }

    /// How far apart two levels may be and still be one.
    pub fn same_level(&self) -> f64 {
        (0.5 * self.tol).max(1e-4)
    }

    /// Whether `f` is a cap of `d`: a plane square to it. Its outward side: +1 along `d`, -1
    /// against.
    pub fn cap_side(&self, f: u32, d: V3) -> Option<f64> {
        match self.surface(f)? {
            Surface::Plane { normal, .. } if geom::dot(*normal, d).abs() >= CAP_COS => Some(if geom::dot(self.outward[f as usize], d) >= 0.0 { 1.0 } else { -1.0 }),
            _ => None,
        }
    }

    /// Whether `f` is a wall along `d`: a plane containing it, or a cylinder along it.
    pub fn is_wall(&self, f: u32, d: V3) -> bool {
        match self.surface(f) {
            Some(Surface::Plane { normal, .. }) => geom::dot(*normal, d).abs() <= WALL_SIN,
            Some(Surface::Cylinder { axis, .. }) => geom::dot(*axis, d).abs() >= CAP_COS,
            _ => false,
        }
    }

    /// How far wall `f` leans from `d`, in radians: 0 for a wall along it, up to 15° for a
    /// drafted plane or a cone round `d`; `None` for a face that is no wall of `d`.
    pub fn lean(&self, f: u32, d: V3) -> Option<f64> {
        self.lean_within(f, d, 15f64.to_radians())
    }

    /// How far `f` leans from `d` (radians), where it leans `max` at most: a wall's lean.
    pub fn lean_within(&self, f: u32, d: V3, max: f64) -> Option<f64> {
        if self.is_wall(f, d) {
            return Some(0.0);
        }
        match self.surface(f)? {
            Surface::Plane { normal, .. } => {
                let s = geom::dot(*normal, d).abs();
                (s <= max.sin()).then(|| s.asin())
            }
            Surface::Cone { axis, half_angle, .. } if geom::dot(*axis, d).abs() >= CAP_COS && *half_angle <= max => Some(*half_angle),
            _ => None,
        }
    }

    /// The level of a cap along `d`.
    pub fn level(&self, f: u32, d: V3) -> f64 {
        match self.surface(f) {
            Some(Surface::Plane { point, .. }) => geom::dot(*point, d),
            _ => 0.5 * (self.span(f, d).0 + self.span(f, d).1),
        }
    }
}

/// A cap's normal is within 0.25° of the direction; a wall's within 0.25° of square to it.
pub const CAP_COS: f64 = 0.999_990_480_720_734;
pub const WALL_SIN: f64 = 0.004_363_309_284_7;

/// The directions extrusions are looked for along: the normals of planes and axes of cylinders
/// in the sharp model, either way round as one, by the area of faces that are caps or walls of
/// each, largest first.
pub fn directions(part: &Part) -> Vec<V3> {
    let mut dirs: Vec<(V3, f64)> = Vec::new();
    let canon = |d: V3| {
        let k = (0..3).max_by(|&a, &b| d[a].abs().total_cmp(&d[b].abs())).unwrap_or(0);
        if d[k] < 0.0 { geom::scale(d, -1.0) } else { d }
    };
    for (f, face) in part.model.faces.iter().enumerate() {
        if !part.sharp.kept(f as u32) {
            continue;
        }
        let d = match &face.surface {
            Some(Surface::Plane { normal, .. }) => *normal,
            Some(Surface::Cylinder { axis, .. }) => *axis,
            _ => continue,
        };
        let d = canon(d);
        // Snapped to a world axis when within the cap angle of one.
        let d = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, d) >= CAP_COS).unwrap_or_else(|| typed_way(d));
        if !dirs.iter().any(|(e, _)| geom::dot(*e, d).abs() >= CAP_COS) {
            dirs.push((d, 0.0));
        }
    }
    for (d, score) in &mut dirs {
        *score = (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f) && (part.cap_side(f, *d).is_some() || part.is_wall(f, *d))).map(|f| part.area(f)).sum();
    }
    dirs.sort_by(|a, b| b.1.total_cmp(&a.1));
    dirs.into_iter().map(|(d, _)| d).collect()
}

/// The direction `d` at the angle a person types, where it lies square to a world axis and the STL's
/// rounding is all that keeps it from that. A window through a tube, read at 29.99999 degrees, began
/// beside the plane its body is drawn on, and SolidCraft refused it at other sizes (decision 131-p4m.1).
fn typed_way(d: V3) -> V3 {
    let square = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, d).abs() < 1e-9);
    square.map_or(d, |w| turn_steps::whole_way(w, d, &[1.0, 0.5, 0.25, 0.1, 0.05]))
}

/// Every candidate the recognisers find, over the first `max_dirs` directions.
pub fn candidates(part: &Part, max_dirs: usize) -> Vec<Candidate> {
    let step = |name| crate::time_up::at(crate::time_up::Stage::Search, name);
    let mut out = Vec::new();
    for d in directions(part).into_iter().take(max_dirs) {
        step("along");
        out.extend(extrude::along(part, d));
        step("along");
        out.extend(loft::along(part, d));
        step("walled");
        out.extend(extrude::walled(part, d));
        step("tapered");
        let mut tapered = extrude::tapered(part, d);
        step("towers");
        out.extend(tower::towers(part, d, &mut tapered));
        let steps = stepped::stepped(part, d, &out, &tapered);
        out.extend(steps);
        out.extend(tapered);
        step("ringed");
        out.extend(ring::ringed(part, d));
        step("blocks");
        let blocks = block::blocks(part, d, &out);
        out.extend(blocks);
    }
    // A loft's two ends can look like chamfers between its walls, which are no direction above.
    let tried: Vec<V3> = directions(part).into_iter().take(max_dirs).collect();
    for d in loft::ends(part) {
        if !tried.iter().any(|t| geom::dot(*t, d).abs() >= CAP_COS) {
            step("along");
            out.extend(loft::along(part, d));
        }
    }
    for d in directions(part).into_iter().take(max_dirs) {
        step("rooms");
        let rooms = room::rooms(part, d, &out);
        out.extend(rooms);
    }
    // A leaning side of a solid already proposed (a drafted bar's) is no channel's floor.
    step("channels");
    let mut channels = extrude::channels(part);
    channels.retain(|c| !out.iter().any(|o| o.adds() && o.walls.iter().any(|w| c.faces.contains(&w.face))));
    out.extend(channels);
    step("wall cuts");
    out.extend(extrude::wall_cuts(part));
    step("flats");
    out.extend(flat::flats(part));
    step("tops");
    let tops = top::tops(part, &out);
    out.extend(tops);
    step("troughs");
    let troughs = trough::troughs(part, &out);
    out.extend(troughs);
    step("notches");
    out.extend(notch::notches(part));
    step("grooves");
    let grooves = groove::grooves(part, &out);
    out.extend(grooves);
    step("full rounds");
    let rounds = full_round::full_rounds(part, &out);
    step("posts");
    let posts = slope::posts(part, &out);
    out.retain(|c| !slope::without_slope(c, &posts, part.tol));
    out.extend(rounds);
    out.extend(posts);
    step("rails");
    let rails = rail::rails(part);
    out.retain(|c| !rail::traces(c, &rails, part.tol));
    let bars: Vec<u32> = rails.iter().flat_map(|r| r.faces.iter().copied()).collect();
    for c in &mut out {
        rail::split_walls(part, c, &bars);
    }
    out.extend(rails);
    step("holes");
    out.extend(hole::holes(part));
    step("drills");
    let drills = drilled::drills(part, &mut out);
    out.extend(drills);
    step("rim holes");
    let rims = rim::rim_holes(part, &out);
    out.extend(rims);
    step("stepped bores");
    out.extend(bore::stepped_bores(part));
    step("shell");
    out.extend(shell::shell(part));
    if !out.iter().any(|c| c.kind == Kind::Shell)
        && let Some(shell) = loft::hollow(part, &out)
    {
        out.push(shell);
    }
    // What a shell hollows is no loft's cut (decision 617-p4.2).
    if let Some(hollow) = out.iter().find(|c| c.kind == Kind::Shell).map(|c| c.faces.clone()) {
        out.retain(|c| !matches!(&c.shape, Shape::Loft(l) if !l.adds) || c.faces.iter().any(|f| !hollow.contains(f)));
    }
    let stems: Vec<Candidate> = out.iter().filter(|c| c.kind == Kind::Shell).flat_map(|c| shell::stems(part, c, &out)).collect();
    out.extend(stems);
    step("revolves");
    out.extend(revolve::revolves(part));
    out.iter_mut().for_each(|c| arm::into_hubs(part, c));
    step("sweeps");
    out.extend(sweep::sweeps(part));
    out.extend(section::sections(part));
    step("crests");
    let crests = crest::crests(part, &mut out);
    out.extend(crests);
    step("corner cuts");
    out.extend(revolve::corner_cuts(part));
    drop_sideways(&mut out);
    step("slots");
    let slots = obround::slots(part, &out);
    obround::drop_steps(&mut out, &slots);
    out.extend(slots);
    step("webs");
    let webs = web::webs(part, &out);
    out.extend(webs);
    step("pins");
    let pins = pin::pins(part, &out);
    pin::drop_pieces(&mut out, &pins);
    out.extend(pins);
    step("spokes");
    let spokes = spoke::spokes(part, &out);
    out.extend(spokes);
    step("ridge slots");
    let slots = region::ridge_slots(part, &out);
    let sides: Vec<u32> = slots.iter().flat_map(|c| c.walls.iter().map(|w| w.face)).collect();
    for c in &mut out {
        rail::split_walls(part, c, &sides);
    }
    out.extend(slots);
    step("bent sheets");
    let sheets = bent::sheets(part);
    out.retain(|c| !bent::sharp_form(c, &sheets, part.tol));
    out.extend(sheets);
    step("levels");
    out.extend(level::levels(part));
    step("coves");
    let coves = cove::coves(part, &out);
    out.extend(coves);
    step("fits");
    let fits = region::fits(part, &out);
    out.extend(fits);
    out.retain(|c| !matches!(&c.shape, Shape::Prism(p) if c.kind == Kind::Boss && empty(part, p)));
    step("lips");
    let lips: Vec<Candidate> = directions(part).into_iter().take(max_dirs).flat_map(|d| lip::lips(part, d)).collect();
    out.retain(|c| !lips.iter().any(|l| lip::redraws(part, c, l)));
    out.iter_mut().for_each(|c| lips.iter().for_each(|l| lip::stand_on(part, c, l)));
    out.extend(lips);
    step("root");
    foot::root(part, &mut out);
    step("hollowed");
    let hollow = hollow::hollowed(part, &out);
    out.extend(hollow);
    step("undercuts");
    let slots = undercut::undercuts(part, &mut out);
    out.extend(slots);
    out
}

/// Whether the STL has no material anywhere in the prism `p`, by a grid of points in it: a boss
/// whose outline was closed on the wrong side, such as the sector between the axis of a bore and the
/// lug on its wall (decision 160-p4i.3). A boss with a hole through its middle has some.
fn empty(part: &Part, p: &Prism) -> bool {
    let Some(to) = p.to else { return false };
    let poly = p.outer.polygon();
    let (lo, hi) = poly.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), q| ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])]));
    const N: usize = 12;
    let at = |i: usize, k: usize| lo[k] + (i as f64 + 0.5) / N as f64 * (hi[k] - lo[k]);
    let mut points = (0..N * N).map(|i| [at(i / N, 0), at(i % N, 1)]).filter(|q| p.outer.contains(*q) && !p.islands.iter().any(|l| l.contains(*q))).peekable();
    // Too thin for the grid: not judged.
    points.peek().is_some() && !points.any(|q| [0.5, 0.1, 0.9].iter().any(|t| part.mesh.contains(p.frame.to3(q, p.sketch + t * (to - p.sketch)))))
}

/// A step whose every face belongs to one pocket is that pocket cut from its side: a person draws
/// the pocket, from its mouth (decision 9-p21.6).
fn drop_sideways(all: &mut Vec<Candidate>) {
    let own = |c: &Candidate| -> Vec<u32> { c.faces.iter().copied().chain(c.walls.iter().map(|w| w.face)).collect() };
    let pockets: Vec<Vec<u32>> = all.iter().filter(|c| c.kind == Kind::Pocket).map(own).collect();
    all.retain(|c| c.kind != Kind::Step || !pockets.iter().any(|p| own(c).iter().all(|f| p.contains(f))));
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn a_walls_direction_loses_the_stls_rounding() {
        // A window's flat as a user part's STL gives it: 0.0000095 degrees off 30.
        let d = typed_way([-0.4999998566168, 0.0, 0.866025486566752]);
        let (sin, cos) = 30_f64.to_radians().sin_cos();
        assert!((d[0] + sin).abs() < 1e-14 && d[1] == 0.0 && (d[2] - cos).abs() < 1e-14, "{d:?}");
        // One that is really off a typed angle stays, and so does one that slants to every axis.
        let a = 30.00042_f64.to_radians();
        assert_eq!(typed_way([a.cos(), a.sin(), 0.0]), [a.cos(), a.sin(), 0.0]);
        // A slope of 1 in 3 is 18.43495 degrees, not 18.435 (golden boss-on-slope).
        let slope = 10_f64.sqrt().recip();
        assert_eq!(typed_way([3.0 * slope, 0.0, -slope]), [3.0 * slope, 0.0, -slope]);
        let t = geom::unit([1.0, 1.0, 1.0]).unwrap();
        assert_eq!(typed_way(t), t);
    }
    use crate::profile::P2;

    /// A section made of quadrilaterals (each counter-clockwise, sharing whole sides), extruded
    /// along z from 0 to `h`.
    pub(crate) fn extruded(quads: &[[P2; 4]], h: f64) -> Mesh {
        let key = |q: P2| q.map(|v| (v * 1e6).round() as i64);
        let sides: Vec<(P2, P2)> = quads.iter().flat_map(|q| (0..4).map(|k| (q[k], q[(k + 1) % 4]))).filter(|(a, b)| key(*a) != key(*b)).collect();
        let mut soup = crate::stl::Soup::default();
        let mut quad = |p: [V3; 4]| soup.triangles.extend([[p[0], p[1], p[2]], [p[0], p[2], p[3]]].into_iter().filter(|t| geom::norm(geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]))) > 1e-12));
        for q in quads {
            quad(q.map(|p| [p[0], p[1], h]));
            quad([q[3], q[2], q[1], q[0]].map(|p| [p[0], p[1], 0.0]));
        }
        for &(a, b) in &sides {
            if !sides.iter().any(|&(c, d)| key(c) == key(b) && key(d) == key(a)) {
                quad([[a[0], a[1], 0.0], [b[0], b[1], 0.0], [b[0], b[1], h], [a[0], a[1], h]]);
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    /// `f` on the mesh as the recognisers see it.
    pub(crate) fn seen<T>(mesh: &Mesh, f: impl FnOnce(&Part) -> T) -> T {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(mesh, u64::MAX);
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        f(&Part::new(mesh, &model, &sharp, &blends, 0.05))
    }

    /// A tube round Z of `radius` and `length`, closed at both ends and hollow, its wall `t`.
    pub(crate) fn closed_tube(radius: f64, length: f64, t: f64) -> Mesh {
        let mut soup = crate::stl::Soup::default();
        for (r, z0, z1, out) in [(radius, 0.0, length, true), (radius - t, t, length - t, false)] {
            let at = |k: usize, r: f64, z: f64| {
                let a = std::f64::consts::TAU * (k % 48) as f64 / 48.0;
                [r * a.cos(), r * a.sin(), z]
            };
            for k in 0..48 {
                let (a, b, c, d) = (at(k, r, z0), at(k + 1, r, z0), at(k + 1, r, z1), at(k, r, z1));
                for [p, q, s] in [[a, b, c], [a, c, d], [[0.0, 0.0, z0], b, a], [[0.0, 0.0, z1], d, c]] {
                    soup.triangles.push(if out { [p, q, s] } else { [p, s, q] });
                }
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    /// The least and greatest x and y of a loop's corners.
    pub(crate) fn bounds(l: &Loop) -> [f64; 4] {
        l.segs.iter().map(|s| s.start()).fold([f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY], |b, p| [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])])
    }

    /// Quadrilaterals (each counter-clockwise, sharing whole sides), each a solid between its own two
    /// heights, together a closed mesh.
    pub(crate) fn stepped(quads: &[([P2; 4], [f64; 2])]) -> Mesh {
        let key = |q: P2| q.map(|v| (v * 1e6).round() as i64);
        let mut zs: Vec<f64> = quads.iter().flat_map(|q| q.1).collect();
        zs.sort_by(f64::total_cmp);
        zs.dedup();
        let sides: std::collections::HashMap<_, [f64; 2]> = quads.iter().flat_map(|(q, z)| (0..4).map(move |k| ((key(q[k]), key(q[(k + 1) % 4])), *z))).collect();
        let mut soup = crate::stl::Soup::default();
        let mut quad = |p: [V3; 4]| soup.triangles.extend([[p[0], p[1], p[2]], [p[0], p[2], p[3]]].into_iter().filter(|t| geom::norm(geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]))) > 1e-9));
        for (q, [lo, hi]) in quads {
            quad(q.map(|p| [p[0], p[1], *hi]));
            quad([q[3], q[2], q[1], q[0]].map(|p| [p[0], p[1], *lo]));
            for (a, b) in (0..4).map(|k| (q[k], q[(k + 1) % 4])).filter(|(a, b)| key(*a) != key(*b)) {
                let beside = sides.get(&(key(b), key(a)));
                for w in zs.windows(2).filter(|w| w[0] >= *lo && w[1] <= *hi && !beside.is_some_and(|z| w[0] >= z[0] && w[1] <= z[1])) {
                    quad([[a[0], a[1], w[0]], [b[0], b[1], w[0]], [b[0], b[1], w[1]], [a[0], a[1], w[1]]]);
                }
            }
        }
        Mesh::weld(&soup, 1e-9)
    }
}
