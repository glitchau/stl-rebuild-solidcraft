//! The Program (`stl-rebuild.program/1`, DESIGN.md §4.5 and §6): the feature tree a rebuild makes,
//! as data. Every feature the plugin builds has a form here: extrudes (new, join, cut, or trim to
//! an outline: pockets, side extrudes and outline trims are extrudes on their own planes), holes
//! with their patterns and stacks, fillets, chamfers and revolves, full or partial. Edges and
//! faces are named by geometry (a sharp edge's ends, a point on a face), resolved when built,
//! never by SolidCraft's indexes or names. A size is a number or an expression over the
//! Program's parameters.
//!
//! The JSON schema is `schemas/program-1.schema.json`; [`Program::check`] holds what a schema
//! can't say (ids, references, closed loops, names in expressions).

use crate::geom;
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "stl-rebuild.program/1";

pub type P2 = [f64; 2];
pub type P3 = [f64; 3];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Program {
    pub schema: String,
    #[serde(default = "mm")]
    pub units: String,
    pub body_name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parameters: Vec<Parameter>,
    #[serde(default)]
    pub features: Vec<Feature>,
    /// Parts of the STL no feature explains.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub leftovers: Vec<Leftover>,
}

fn mm() -> String {
    "mm".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    pub value: f64,
    /// What it measures, such as `outline.length` or `fillet.radius`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub comment: String,
    /// Lengths are in mm, angles (named `…angle`) in degrees.
    #[serde(default, skip_serializing_if = "Unit::is_mm")]
    pub unit: Unit,
}

/// A parameter's unit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    #[default]
    Mm,
    Deg,
    /// How many there are of something: a whole number.
    Count,
}

impl Unit {
    pub fn is_mm(&self) -> bool {
        *self == Unit::Mm
    }

    /// As SolidCraft writes it after a value.
    pub fn suffix(self) -> &'static str {
        match self {
            Unit::Mm => "mm",
            Unit::Deg => "deg",
            Unit::Count => "",
        }
    }
}

/// A size: a number, or an expression over the parameters (`"plate_length / 2 - 10"`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Size {
    Number(f64),
    Expr(String),
}

impl From<f64> for Size {
    fn from(v: f64) -> Size {
        Size::Number(v)
    }
}

impl From<&str> for Size {
    fn from(v: &str) -> Size {
        Size::Expr(v.to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Feature {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Features this one must come after, besides those before it in the list.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub after: Vec<String>,
    #[serde(flatten)]
    pub op: Op,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub explains: Option<Explains>,
    #[serde(default = "one", skip_serializing_if = "is_one")]
    pub confidence: f64,
}

fn one() -> f64 {
    1.0
}

fn is_one(v: &f64) -> bool {
    *v == 1.0
}

fn yes() -> bool {
    true
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn is_true(v: &bool) -> bool {
    *v
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Op {
    Extrude { sketch: Sketch, extent: Extent, operation: Operation },
    Revolve {
        sketch: Sketch,
        axis: Axis,
        /// `None`: a full turn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        angle: Option<Size>,
        /// The angle split evenly either side of the sketch's plane.
        #[serde(default, skip_serializing_if = "is_false")]
        symmetric: bool,
        operation: Operation,
    },
    Hole(Hole),
    Fillet(Fillet),
    Chamfer(Chamfer),
    /// Copies of earlier features (by id) as one feature: lugs round a bore.
    Pattern(Copies),
    /// Earlier features (by id) mirrored in a plane.
    Mirror(Mirrored),
    /// The body hollowed to a wall `thickness` thick, inside its faces, open at `faces`.
    Shell(Shelled),
    /// `faces` leaned by `angle` from the pull direction, hinged on the neutral plane.
    Draft(Drafted),
    /// A modelled thread cut into a shaft's or a hole's cylindrical face.
    Thread(Threaded),
    /// A solid through planar sections in order, ruled between two (decision 9-p7a.1).
    Loft(Lofted),
    /// A profile swept along a path of lines and arcs (decision 9-p8a.1).
    Sweep(Swept),
    /// A knurl cut into a round outside (decision 9-p20.13).
    Knurl(Knurled),
    /// A section wound round an axis: a track or an oil groove.
    Coil(Coiled),
}

/// A knurl: V grooves evenly round an axis, cut in one twisted sweep along it for each way they wind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Knurled {
    /// The point of the axis the grooves are drawn at, the way they run and how far.
    pub from: P3,
    pub dir: P3,
    pub length: Size,
    /// From the axis at `from`, the way to the bottom of one groove.
    pub groove: P3,
    /// Of crossed grooves, the way to one that winds to the left, where that is another place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_groove: Option<P3>,
    pub teeth: u32,
    /// The diameter the teeth reach, how deep the grooves go, and how far along the axis one of
    /// them goes in a turn (mm).
    pub diameter: Size,
    pub depth: Size,
    pub lead: Size,
    pub hand: Hand,
}

/// The way a knurl's grooves wind: `right` as a common screw's, `left`, or crossed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hand {
    Right,
    Left,
    Both,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Threaded {
    /// A point on the cylindrical face, at its nominal diameter.
    pub face: P3,
    /// The point of the axis where the thread starts, the way it runs, and how far.
    pub from: P3,
    pub dir: P3,
    pub length: f64,
    /// The size as SolidCraft's thread service reads it: `M24x1.5`, `Custom 12x1.27x60`.
    pub size: String,
    /// How far the whole profile stands away from the material, for a loose fit in print.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clearance: Option<Size>,
    /// Its nominal diameter and pitch, for the tester (mm).
    pub diameter: f64,
    pub pitch: f64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub left: bool,
    /// The thread's groove, where its size's doesn't fit: cut as drawn, wound round the axis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groove: Option<Groove>,
    /// Which way its groove points at `from`, for what it is cut into to start it there (decision
    /// 556-p10.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<ThreadStart>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadStart {
    /// The way out from the axis to the groove's middle.
    pub out: P3,
    /// How far the groove climbs in a turn (mm).
    pub lead: f64,
    /// How far the groove's middle keeps clear of what the thread stops at, at `from` and at its
    /// other end (mm).
    pub clear: [f64; 2],
    /// Whether it starts on the frame of the sketched circle it is cut into, not at SolidCraft's
    /// fixed angle.
    #[serde(default, skip_serializing_if = "is_false")]
    pub on_face: bool,
}

/// A thread's groove (decision 9-p20.1): its section, wound round the thread's axis and up it, a
/// pitch each turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Groove {
    /// On a plane through the axis: its origin on the axis, x out from it and y along it.
    pub sketch: Sketch,
    pub turns: f64,
}

/// A section wound round an axis and up it (decision 440-p2.1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Coiled {
    /// On a plane through the axis, where the coil starts: its origin on the axis, x out from it and
    /// y along it, the way the coil goes.
    pub sketch: Sketch,
    /// How far up a whole turn goes, and how far up the coil goes in all.
    pub pitch: Size,
    pub height: Size,
    #[serde(default, skip_serializing_if = "is_false")]
    pub left: bool,
    pub operation: Operation,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lofted {
    /// The sections, 2 to 50, each a sketch of closed loops: the same number of loops in each
    /// (holes pair with holes, in order).
    pub sections: Vec<Sketch>,
    pub operation: Operation,
}

/// A sweep: the sketch's profile carried along the path, kept square to it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Swept {
    /// The profile, on a plane square to the path at its start, through that start.
    pub sketch: Sketch,
    pub path: SweepPath,
    /// Where the path goes on in other planes, each from the end of the one before (decision
    /// 439-p3.1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub then: Vec<SweepPath>,
    pub operation: Operation,
}

/// A sweep's path: lines and arcs in one plane, in its coordinates, each starting where the one
/// before ends and tangent to it there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SweepPath {
    pub plane: Plane,
    pub curves: Vec<Curve>,
    /// Its bends' radii and legs' lengths, by the curves (decision 439-p6.1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimensions: Vec<Dimension>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shelled {
    /// A point on each face taken away (the openings); none: a closed hollow body.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<P3>,
    pub thickness: Size,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drafted {
    /// A point on each face drafted.
    pub faces: Vec<P3>,
    /// Degrees.
    pub angle: Size,
    /// The neutral plane: a point on it and its normal, which is the pull direction.
    pub origin: P3,
    pub normal: P3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mirrored {
    pub features: Vec<String>,
    pub plane: Plane,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Copies {
    pub features: Vec<String>,
    pub pattern: Pattern,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fillet {
    pub edges: Vec<EdgeRef>,
    pub radius: Size,
    /// A variable round: `radius` at the end nearest `start`, `radius2` at the other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius2: Option<Size>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<P3>,
    /// Each picked edge's tangent chain with it (SolidCraft's default); false: the edges alone.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub tangent_chain: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corner: Option<Corner>,
    /// Corners set back: each corner's vertex, and how far along its edges its patch starts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setbacks: Vec<Setback>,
    /// For each of its `Explains::sharp_edges`, whether it is in a hollow corner, which the round
    /// fills. Empty: not known. For the tester only, and not in the JSON.
    #[serde(skip)]
    pub hollow: Vec<bool>,
}

impl Fillet {
    /// A round of one radius on `edges`, with SolidCraft's defaults.
    pub fn new(edges: Vec<EdgeRef>, radius: Size) -> Fillet {
        Fillet { edges, radius, radius2: None, start: None, tangent_chain: true, corner: None, setbacks: Vec::new(), hollow: Vec::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Setback {
    pub vertex: P3,
    pub distance: Size,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chamfer {
    pub edges: Vec<EdgeRef>,
    /// Along the first face: the one facing up most.
    pub distance: Size,
    /// Along the second face (else the same as `distance`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance2: Option<Size>,
    /// Instead of `distance2`: the angle from the first face.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angle: Option<Size>,
    /// Each picked edge's tangent chain with it (SolidCraft's default); false: the edges alone.
    #[serde(default = "yes", skip_serializing_if = "is_true")]
    pub tangent_chain: bool,
}

impl Chamfer {
    /// An equal-distance chamfer on `edges`, with SolidCraft's defaults.
    pub fn new(edges: Vec<EdgeRef>, distance: Size) -> Chamfer {
        Chamfer { edges, distance, distance2: None, angle: None, tangent_chain: true }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    New,
    Join,
    Cut,
    /// Keep only what the feature and the body share.
    Intersect,
    /// Cut away what lies outside the sketch's regions, over the extent (an outline trim).
    Trim,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Corner {
    Rolling,
    G2,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sketch {
    /// Its name in the design (else the feature's name and " sketch").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub plane: Plane,
    /// A point on a face of the body built so far, in `plane`: the sketch goes on that face when
    /// the body has it there (for a join, also when the face's outline leaves the loops whole),
    /// else on `plane` itself. Either way the loops are in `plane`'s coordinates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<P3>,
    /// Closed loops of curves, each ending where the next starts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub loops: Vec<Vec<Curve>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dimensions: Vec<Dimension>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constraints: Vec<Constraint>,
    /// Loose curves, each drawn as it is: with the loops, they bound the sketch's regions (a
    /// side's two outlines, each edge once).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub curves: Vec<Curve>,
    /// Its curves are SolidCraft's fit of the STL's section on the plane, not given here (a
    /// partial build's slab).
    #[serde(default, skip_serializing_if = "is_false")]
    pub section: bool,
    /// Its loops keep their shape as one SolidCraft group, placed by two dimensions: an outline read
    /// off the STL, such as lettering, has no sizes of its own (decision 9-p22.14).
    #[serde(default, skip_serializing_if = "is_false")]
    pub group: bool,
    /// Its one loop, given as arcs, is this ellipse, and is drawn as one (decision 435-p4.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ellipse: Option<Ellipse>,
    /// The runs of a group's curves that are one free curve each, drawn as a spline (decision
    /// 435-p5.1).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub free: Vec<FreeCurve>,
    /// The regions the feature uses, by a point inside each (in the plane's coordinates); none:
    /// every region of material.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<P2>,
}

impl Sketch {
    pub fn new(plane: Plane, loops: Vec<Vec<Curve>>) -> Sketch {
        Sketch { name: None, plane, face: None, loops, dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, group: false, ellipse: None, free: Vec::new(), regions: Vec::new() }
    }
}

/// Curves of a loop, one after another, that follow one free curve.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FreeCurve {
    /// The loop, counted over the sketch's.
    #[serde(rename = "loop")]
    pub of: usize,
    /// The first of them, counted round the loop, and how many: past the loop's last comes its first.
    pub first: usize,
    pub count: usize,
}

/// An ellipse in the sketch's coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ellipse {
    pub center: P2,
    /// Its long axis's direction, in degrees from the sketch's x axis.
    pub angle: f64,
    /// Along its long axis, end to end.
    pub length: Size,
    /// Across it.
    pub width: Size,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Plane {
    /// A world plane, moved along its normal, with SolidCraft's frame for it ([`WorldPlane::axes`]).
    World { world: WorldPlane, offset: Size },
    /// Any other plane, `offset` along its normal from `origin`, to follow a size (decision
    /// 131-p3b.1). Read before [`Plane::Frame`], which is the same without the offset.
    Moved { origin: P3, x_dir: P3, y_dir: P3, offset: Size },
    Frame { origin: P3, x_dir: P3, y_dir: P3 },
}

impl Swept {
    /// Every stretch of the path, in order.
    pub fn paths(&self) -> impl Iterator<Item = &SweepPath> {
        std::iter::once(&self.path).chain(&self.then)
    }

    pub fn paths_mut(&mut self) -> impl Iterator<Item = &mut SweepPath> {
        std::iter::once(&mut self.path).chain(&mut self.then)
    }
}

impl Plane {
    /// The size that moves the plane along its normal.
    pub fn offset(&self) -> Option<&Size> {
        match self {
            Plane::World { offset, .. } | Plane::Moved { offset, .. } => Some(offset),
            Plane::Frame { .. } => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WorldPlane {
    XY,
    XZ,
    YZ,
}

impl WorldPlane {
    /// SolidCraft's frame for the plane: its normal, x and y (x × y is the normal). XZ's y runs
    /// down −Z, so its normal is +Y.
    pub fn axes(self) -> (P3, P3, P3) {
        match self {
            WorldPlane::XY => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            WorldPlane::XZ => ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
            WorldPlane::YZ => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        }
    }
}

/// A curve in the sketch's coordinates.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Curve {
    Line([P2; 2]),
    Arc { center: P2, radius: f64, start: P2, end: P2, ccw: bool },
    Circle { center: P2, radius: f64 },
}

impl Curve {
    pub fn start(&self) -> P2 {
        match self {
            Curve::Line([a, _]) => *a,
            Curve::Arc { start, .. } => *start,
            Curve::Circle { center, radius } => [center[0] + radius, center[1]],
        }
    }
    pub fn end(&self) -> P2 {
        match self {
            Curve::Line([_, b]) => *b,
            Curve::Arc { end, .. } => *end,
            Curve::Circle { center, radius } => [center[0] + radius, center[1]],
        }
    }
    /// The unit directions it runs in at its start and its end; `None` for a circle or a curve
    /// of no length.
    pub fn tangents(&self) -> Option<(P2, P2)> {
        let unit = |v: P2| {
            let n = (v[0] * v[0] + v[1] * v[1]).sqrt();
            (n > 1e-12).then(|| [v[0] / n, v[1] / n])
        };
        match self {
            Curve::Line([a, b]) => unit([b[0] - a[0], b[1] - a[1]]).map(|t| (t, t)),
            Curve::Arc { center, start, end, ccw, .. } => {
                // Square to the radius, turning the arc's way.
                let along = |p: &P2| {
                    let r = [p[0] - center[0], p[1] - center[1]];
                    unit(if *ccw { [-r[1], r[0]] } else { [r[1], -r[0]] })
                };
                Some((along(start)?, along(end)?))
            }
            Curve::Circle { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dimension {
    /// The parameter that drives it, an expression over the parameters (`base_diameter / 2`), or a
    /// number: a size held where it is (a turned profile's point that nothing names).
    pub name: String,
    #[serde(rename = "type")]
    pub kind: DimensionKind,
    /// The curve, counted over the sketch's loops in order.
    pub curve: usize,
    /// For a distance: the other curve (or none: from the sketch's origin).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<usize>,
    /// Along one of the sketch's axes: a distance's run along it, from the end of `to` (or the
    /// sketch's origin) to the end of `curve`; an angle's from it to `curve` (a turned profile's
    /// point and slope, decision 9-p4c.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub along: Option<SketchAxis>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimensionKind {
    Length,
    Radius,
    Diameter,
    Distance,
    Angle,
    /// From the end of `to` to the middle of the arc `curve`, along an axis (decision 442-p5.1).
    Middle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Constraint {
    /// Two curves symmetric about one of the sketch's axes.
    Symmetric { curves: [usize; 2], about: SketchAxis },
    Horizontal(usize),
    Vertical(usize),
    Equal([usize; 2]),
    /// Two lines along one straight line (decision 9-p4d.1).
    Collinear([usize; 2]),
    /// Two curves that run on smoothly into each other (decision 442-p5.1).
    Tangent([usize; 2]),
    /// An arc's middle on one of the sketch's axes (decision 442-p5.1).
    Centered { curve: usize, on: SketchAxis },
    /// A line that points at the sketch's origin (decision 521-p1.1).
    Radial(usize),
    /// Two arcs about one middle (decision 442-p5.1).
    Concentric([usize; 2]),
    /// Two curves' ends at one place along one of the sketch's axes (decision 131-p4.1).
    Level { ends: [usize; 2], along: SketchAxis },
    /// Where a curve's end is along one of the sketch's axes, measured: a read-only size (a driven
    /// dimension with a name) that later features are placed by (decision 131-p4l.1).
    Measured { end: usize, along: SketchAxis, name: String },
    /// Lines one after the other that are a regular polygon: it stays one, about its own centre, as
    /// its size changes (decision 438-p3.1).
    Regular(Vec<usize>),
}

/// The role of a parameter that a sketch measures ([`Constraint::Measured`]): nobody can change it.
pub const MEASURED: &str = "sketch.measured";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SketchAxis {
    XAxis,
    YAxis,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Extent {
    /// `None`: through all (or up to `to`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance: Option<Size>,
    pub direction: ExtentDirection,
    /// A draft on the walls, in degrees: positive widens the far end, negative narrows it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub taper: Option<Size>,
    /// The outline turns evenly on its way (decision 440-p4.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twist: Option<Twist>,
    /// Up to a face: a point on it (parallel to the sketch), instead of a distance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<P3>,
    /// Two sides: the distance on the other side of the sketch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance2: Option<Size>,
    /// Two sides: the other side runs through all.
    #[serde(default, skip_serializing_if = "is_false")]
    pub through_all2: bool,
}

/// How an extruded outline turns on its way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Twist {
    /// In degrees, from the sketch to the far end: positive as a common screw turns.
    pub angle: Size,
    /// The point of the sketch it turns about.
    pub about: P2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtentDirection {
    /// Along the sketch's normal.
    #[default]
    Positive,
    Negative,
    Symmetric,
}

/// An axis in the world.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Axis {
    pub origin: P3,
    pub dir: P3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hole {
    /// Points on the face each hole starts at.
    pub at: Vec<P3>,
    /// Into the material (default: against the face's outward normal).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<P3>,
    pub diameter: Size,
    /// `None`: through all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<Size>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counterbore: Option<Counterbore>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub countersink: Option<Countersink>,
    /// A drill point's angle (blind holes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tip_angle: Option<Size>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<Pattern>,
    /// The diameter of the circle that a circular pattern's holes are on: it places the first
    /// ([`Hole::on_circle`]; decision 442-p3.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub circle: Option<Size>,
    /// How far apart the two holes of a pair are: it places both, from the middle between them
    /// ([`Hole::placed`]; decision 442-p8.1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing: Option<Size>,
    /// The plane the holes start on, facing against `direction`: holes in no pattern are drilled
    /// from points sketched on it, and its x and y are the sideways directions looked along round
    /// each hole. Left out: a plane through the first point, square to the direction.
    /// Moved by an expression, it takes the holes with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane: Option<Plane>,
    /// A point on the face the holes start on, to sketch their points on it when the body has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face: Option<P3>,
}

impl Hole {
    /// Where `at`, a hole on the circle of a circular pattern, is seen from: the point of the
    /// pattern's axis beside it, and the way out from there to the hole, one long.
    pub fn on_circle(&self, at: P3) -> Option<(P3, P3)> {
        let Some(Pattern::Circular { axis, .. }) = &self.pattern else { return None };
        let dir = geom::unit(axis.dir)?;
        let middle = geom::add(axis.origin, geom::scale(dir, geom::dot(geom::sub(at, axis.origin), dir)));
        Some((middle, geom::unit(geom::sub(at, middle))?))
    }

    /// The size that places `at`, one of the holes: it is half that size from a point, along a way out.
    pub fn placed(&self, at: P3) -> Option<(&Size, P3, P3)> {
        if let Some(across) = &self.circle {
            return self.on_circle(at).map(|(middle, out)| (across, middle, out));
        }
        let (Some(apart), None, [a, b]) = (&self.spacing, &self.pattern, &self.at[..]) else { return None };
        let middle = geom::scale(geom::add(*a, *b), 0.5);
        Some((apart, middle, geom::unit(geom::sub(at, middle))?))
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Counterbore {
    pub diameter: Size,
    pub depth: Size,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Countersink {
    pub diameter: Size,
    pub angle: Size,
}

/// Copies of the holes at `at` (which are the pattern's seeds).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Pattern {
    Grid {
        dir1: P3,
        count1: u32,
        spacing1: Size,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        dir2: Option<P3>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        count2: Option<u32>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        spacing2: Option<Size>,
        /// How many there are along each direction as a size, which goes before `count1` and `count2`
        /// (decision 442-p9.1).
        #[serde(default, skip_serializing_if = "uncounted")]
        counted: [Option<Size>; 2],
        /// The copies go out from the first both ways along each direction, and not one way.
        #[serde(default, skip_serializing_if = "is_false")]
        centred: bool,
        /// The places left out, numbered from 2 along the second direction first
        /// ([`crate::lattice::places`]).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        skip: Vec<u32>,
    },
    Circular {
        axis: Axis,
        count: u32,
        /// How many there are as a size, which goes before `count` (decision 442-p7.1).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        counted: Option<Size>,
        /// `None`: evenly over a full turn.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        angle: Option<Size>,
    },
}

/// An edge, by geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeRef {
    /// A straight edge's two ends.
    SharpEdge([P3; 2]),
    /// A point on the edge.
    Point(P3),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Explains {
    /// The face model's faces it makes.
    pub faces: Vec<u32>,
    pub area_mm2: f64,
    /// For a blend: the sharp edges it rounds or cuts, as polylines (the tester leaves a band
    /// round them; decision 223). The builder picks edges by `edges`, not by these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sharp_edges: Vec<Vec<P3>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leftover {
    pub region: u32,
    pub kind: String,
    pub area_mm2: f64,
    /// The face model's faces in the region.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub faces: Vec<u32>,
    /// The middle of its bounding box.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub centre: Option<P3>,
}

fn uncounted(counted: &[Option<Size>; 2]) -> bool {
    counted.iter().all(Option::is_none)
}

impl Pattern {
    fn sizes_mut(&mut self) -> Vec<&mut Size> {
        match self {
            Pattern::Grid { spacing1, spacing2, counted, .. } => std::iter::once(spacing1).chain(spacing2.as_mut()).chain(counted.iter_mut().flatten()).collect(),
            Pattern::Circular { angle, counted, .. } => angle.as_mut().into_iter().chain(counted.as_mut()).collect(),
        }
    }

    /// Its sizes, and what is wrong with its counts and directions.
    fn check<'a>(&'a self, at: &str, bad: &mut Vec<String>, sizes: &mut Vec<&'a Size>) {
        match self {
            Pattern::Grid { count1, spacing1, dir2, count2, spacing2, counted, skip, .. } => {
                sizes.push(spacing1);
                sizes.extend(counted.iter().flatten());
                sizes.extend(spacing2.as_ref());
                if *count1 < 1 || count2.is_some_and(|c| c < 1) {
                    bad.push(format!("{at}: a pattern's counts are at least 1"));
                }
                if dir2.is_some() != count2.is_some() || dir2.is_some() != spacing2.is_some() {
                    bad.push(format!("{at}: a grid's second direction needs dir2, count2 and spacing2 together"));
                }
                if counted[1].is_some() && dir2.is_none() {
                    bad.push(format!("{at}: a row has no second count"));
                }
                if skip.iter().any(|&k| k < 2 || k > count1.saturating_mul(count2.unwrap_or(1))) {
                    bad.push(format!("{at}: a grid skips places from 2 to its last"));
                }
            }
            Pattern::Circular { count, counted, angle, axis } => {
                sizes.extend(angle.as_ref().into_iter().chain(counted));
                if *count < 2 {
                    bad.push(format!("{at}: a circular pattern has at least 2 copies"));
                }
                if norm(axis.dir) < 1e-9 {
                    bad.push(format!("{at}: the pattern's axis has no direction"));
                }
            }
        }
    }
}

impl Feature {
    /// Every size the feature has, to rename a parameter in them.
    pub fn sizes_mut(&mut self) -> Vec<&mut Size> {
        let mut out: Vec<&mut Size> = Vec::new();
        fn plane(p: &mut Plane) -> Option<&mut Size> {
            match p {
                Plane::World { offset, .. } | Plane::Moved { offset, .. } => Some(offset),
                Plane::Frame { .. } => None,
            }
        }
        match &mut self.op {
            Op::Extrude { sketch, extent, .. } => {
                out.extend(plane(&mut sketch.plane));
                out.extend(sketch.ellipse.iter_mut().flat_map(|e| [&mut e.length, &mut e.width]));
                out.extend(extent.distance.as_mut());
                out.extend(extent.taper.as_mut());
                out.extend(extent.twist.as_mut().map(|t| &mut t.angle));
                out.extend(extent.distance2.as_mut());
            }
            Op::Mirror(m) => out.extend(plane(&mut m.plane)),
            Op::Shell(sh) => out.push(&mut sh.thickness),
            Op::Draft(d) => out.push(&mut d.angle),
            Op::Thread(_) => {}
            Op::Knurl(n) => out.extend([&mut n.length, &mut n.diameter, &mut n.depth, &mut n.lead]),
            Op::Coil(c) => out.extend([&mut c.pitch, &mut c.height]),
            Op::Loft(l) => {
                for sk in &mut l.sections {
                    out.extend(plane(&mut sk.plane));
                }
            }
            Op::Sweep(sw) => {
                out.extend(plane(&mut sw.sketch.plane));
                out.extend(std::iter::once(&mut sw.path).chain(&mut sw.then).filter_map(|p| plane(&mut p.plane)));
            }
            Op::Revolve { sketch, angle, .. } => {
                out.extend(plane(&mut sketch.plane));
                out.extend(angle.as_mut());
            }
            Op::Pattern(c) => out.extend(c.pattern.sizes_mut()),
            Op::Hole(h) => {
                out.push(&mut h.diameter);
                out.extend(h.depth.as_mut());
                if let Some(c) = &mut h.countersink {
                    out.extend([&mut c.diameter, &mut c.angle]);
                }
                if let Some(c) = &mut h.counterbore {
                    out.extend([&mut c.diameter, &mut c.depth]);
                }
                out.extend(h.tip_angle.as_mut());
                out.extend(h.circle.as_mut());
                out.extend(h.spacing.as_mut());
                out.extend(h.pattern.as_mut().map(Pattern::sizes_mut).unwrap_or_default());
                out.extend(h.plane.as_mut().and_then(plane));
            }
            Op::Fillet(f) => {
                out.push(&mut f.radius);
                out.extend(f.radius2.as_mut());
                out.extend(f.setbacks.iter_mut().map(|s| &mut s.distance));
            }
            Op::Chamfer(c) => {
                out.push(&mut c.distance);
                out.extend(c.distance2.as_mut());
                out.extend(c.angle.as_mut());
            }
        }
        out
    }
}

/// `expr` with the parameter `from` called `to` (whole names only).
pub fn rename(expr: &str, from: &str, to: &str) -> String {
    let mut out = String::new();
    let mut rest = expr;
    for w in words(expr) {
        // `words` gives slices of `expr`, in order: copy up to each, and the name or its new one.
        let start = w.as_ptr() as usize - rest.as_ptr() as usize;
        out.push_str(&rest[..start]);
        out.push_str(if w == from { to } else { w });
        rest = &rest[start + w.len()..];
    }
    out.push_str(rest);
    out
}

/// How far a loop's curve may end from where the next starts.
const JOIN: f64 = 1e-6;

impl Program {
    pub fn new(body_name: &str) -> Program {
        Program { schema: SCHEMA.to_string(), units: mm(), body_name: body_name.to_string(), parameters: Vec::new(), features: Vec::new(), leftovers: Vec::new() }
    }

    /// The names of the tree of body `k`, where a design gets one tree for each of several bodies:
    /// every parameter is `body_k_...`, and every feature and sketch ends in ` (k)`. The ids stay.
    pub fn of_body(&mut self, k: usize) {
        self.call(|p| format!("body_{k}_{p}"), |n| format!("{n} ({k})"));
    }

    /// The names of the design's `k`th tree, where those of an earlier run are still in it: every
    /// parameter ends in `_k`, and every feature and sketch in ` (k)`. The ids stay.
    pub fn of_run(&mut self, k: usize) {
        self.call(|p| format!("{p}_{k}"), |n| format!("{n} ({k})"));
    }

    /// Takes [`Program::of_run`]'s names back.
    pub fn without_run(&mut self, k: usize) {
        let strip = |s: &str, end: String| s.strip_suffix(&end).unwrap_or(s).to_string();
        self.call(|p| strip(p, format!("_{k}")), |n| strip(n, format!(" ({k})")));
    }

    /// The parameter `from` called `to`, wherever it is used.
    pub fn rename_parameter(&mut self, from: &str, to: &str) {
        self.call(|p| if p == from { to.to_string() } else { p.to_string() }, str::to_string);
    }

    /// Gives every parameter and every feature and sketch a new name.
    fn call(&mut self, parameter: impl Fn(&str) -> String, name: impl Fn(&str) -> String) {
        // Each old name, a stand-in and the new one: a new name can be another's old one.
        let known: Vec<(String, String, String)> = self.parameters.iter().enumerate().map(|(i, p)| (p.name.clone(), format!("stand_in_{i}_"), parameter(&p.name))).collect();
        let again = |e: &str| {
            let apart = known.iter().fold(e.to_string(), |e, (old, stand_in, _)| rename(&e, old, stand_in));
            known.iter().fold(apart, |e, (_, stand_in, new)| rename(&e, stand_in, new))
        };
        for p in &mut self.parameters {
            p.name = parameter(&p.name);
        }
        for f in &mut self.features {
            f.name = Some(name(f.name.as_deref().unwrap_or(&f.id)));
            for size in f.sizes_mut() {
                if let Size::Expr(e) = size {
                    *e = again(e);
                }
            }
            if let Op::Sweep(s) = &mut f.op {
                s.paths_mut().flat_map(|p| &mut p.dimensions).for_each(|d| d.name = again(&d.name));
            }
            let sketches: Vec<&mut Sketch> = match &mut f.op {
                Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => vec![sketch],
                Op::Loft(l) => l.sections.iter_mut().collect(),
                Op::Sweep(s) => vec![&mut s.sketch],
                Op::Coil(c) => vec![&mut c.sketch],
                _ => Vec::new(),
            };
            for s in sketches {
                s.name = s.name.as_deref().map(&name);
                for d in &mut s.dimensions {
                    // A turned profile's is half a diameter: `d / 2`, no name alone.
                    d.name = again(&d.name);
                }
                for c in &mut s.constraints {
                    if let Constraint::Measured { name, .. } = c {
                        *name = again(name);
                    }
                }
            }
        }
    }

    pub fn from_json(text: &str) -> Result<Program, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// What the schema can't say: the schema name and units, unique parameter names and feature
    /// ids, `after` naming earlier features, names in expressions being parameters, closed loops,
    /// dimensions on curves that exist, and the first solid feature making the body. Every
    /// problem found, or none.
    pub fn check(&self) -> Result<(), Vec<String>> {
        let mut bad = Vec::new();
        if self.schema != SCHEMA {
            bad.push(format!("schema is {:?}, not {SCHEMA:?}", self.schema));
        }
        if self.units != "mm" {
            bad.push(format!("units are {:?}; only mm", self.units));
        }
        let mut names: Vec<&str> = Vec::new();
        for p in &self.parameters {
            if !is_name(&p.name) {
                bad.push(format!("parameter {:?} is not a name (a letter or _, then letters, digits or _)", p.name));
            }
            if names.contains(&p.name.as_str()) {
                bad.push(format!("parameter {:?} is given twice", p.name));
            }
            if !p.value.is_finite() {
                bad.push(format!("parameter {:?} has no finite value", p.name));
            }
            names.push(&p.name);
        }
        let mut ids: Vec<&str> = Vec::new();
        for (k, f) in self.features.iter().enumerate() {
            let at = format!("feature {:?}", f.id);
            if f.id.is_empty() || ids.contains(&f.id.as_str()) {
                bad.push(format!("{at}: its id is empty or given twice"));
            }
            for a in &f.after {
                if !ids.contains(&a.as_str()) {
                    bad.push(format!("{at}: `after` names {a:?}, which is not an earlier feature"));
                }
            }
            ids.push(&f.id);
            let mut sizes: Vec<&Size> = Vec::new();
            match &f.op {
                Op::Extrude { sketch, extent, operation } => {
                    check_sketch(sketch, &names, &at, &mut bad, &mut sizes);
                    sizes.extend(extent.distance.as_ref());
                    sizes.extend(extent.taper.as_ref());
                    if let Some(t) = &extent.twist {
                        sizes.push(&t.angle);
                        if extent.distance.is_none() || extent.taper.is_some() || extent.distance2.is_some() || extent.through_all2 || extent.direction == ExtentDirection::Symmetric {
                            bad.push(format!("{at}: a twisted extrude goes one way, over its distance, without a taper"));
                        }
                    }
                    sizes.extend(extent.distance2.as_ref());
                    if extent.distance.is_some() && extent.to.is_some() {
                        bad.push(format!("{at}: an extent goes a distance or up to a face, not both"));
                    }
                    if extent.direction == ExtentDirection::Symmetric && (extent.distance2.is_some() || extent.through_all2) {
                        bad.push(format!("{at}: a symmetric extent has no second side"));
                    }
                    if k == 0 && *operation != Operation::New {
                        bad.push(format!("{at}: the first feature must make the body (operation new)"));
                    }
                    if *operation == Operation::New && k > 0 {
                        bad.push(format!("{at}: only the first feature makes a new body"));
                    }
                }
                Op::Revolve { sketch, axis, angle, operation, .. } => {
                    check_sketch(sketch, &names, &at, &mut bad, &mut sizes);
                    if norm(axis.dir) < 1e-9 {
                        bad.push(format!("{at}: the axis has no direction"));
                    }
                    sizes.extend(angle.as_ref());
                    if (k == 0) != (*operation == Operation::New) {
                        bad.push(format!("{at}: only the first feature makes the body (operation new)"));
                    }
                }
                Op::Hole(h) => {
                    if h.at.is_empty() {
                        bad.push(format!("{at}: a hole needs at least one point"));
                    }
                    sizes.push(&h.diameter);
                    sizes.extend(h.depth.as_ref());
                    sizes.extend(h.tip_angle.as_ref());
                    sizes.extend(h.circle.as_ref());
                    sizes.extend(h.spacing.as_ref());
                    if let Some(c) = &h.counterbore {
                        sizes.extend([&c.diameter, &c.depth]);
                    }
                    if let Some(c) = &h.countersink {
                        sizes.extend([&c.diameter, &c.angle]);
                    }
                    if h.counterbore.is_some() && h.countersink.is_some() {
                        bad.push(format!("{at}: a hole has a counterbore or a countersink, not both"));
                    }
                    sizes.extend(h.plane.as_ref().and_then(Plane::offset));
                    if let Some(pattern) = &h.pattern {
                        pattern.check(&at, &mut bad, &mut sizes);
                    }
                    if k == 0 {
                        bad.push(format!("{at}: the first feature must make the body"));
                    }
                }
                Op::Fillet(fl) => {
                    sizes.push(&fl.radius);
                    sizes.extend(fl.radius2.as_ref());
                    sizes.extend(fl.setbacks.iter().map(|s| &s.distance));
                    if fl.edges.is_empty() {
                        bad.push(format!("{at}: no edges"));
                    }
                    if k == 0 {
                        bad.push(format!("{at}: the first feature must make the body"));
                    }
                }
                Op::Pattern(c) => {
                    c.pattern.check(&at, &mut bad, &mut sizes);
                    if c.features.is_empty() {
                        bad.push(format!("{at}: a pattern copies at least one feature"));
                    }
                    for of in &c.features {
                        if !ids[..ids.len() - 1].contains(&of.as_str()) {
                            bad.push(format!("{at}: it copies {of:?}, which is not an earlier feature"));
                        }
                    }
                }
                Op::Mirror(m) => {
                    if m.features.is_empty() {
                        bad.push(format!("{at}: a mirror copies at least one feature"));
                    }
                    for of in &m.features {
                        if !ids[..ids.len() - 1].contains(&of.as_str()) {
                            bad.push(format!("{at}: it mirrors {of:?}, which is not an earlier feature"));
                        }
                    }
                    sizes.extend(m.plane.offset());
                }
                Op::Shell(sh) => {
                    sizes.push(&sh.thickness);
                    if k == 0 {
                        bad.push(format!("{at}: the first feature must make the body"));
                    }
                }
                Op::Knurl(n) => {
                    sizes.extend([&n.length, &n.diameter, &n.depth, &n.lead]);
                    if norm(n.dir) < 1e-9 || norm(n.groove) < 1e-9 {
                        bad.push(format!("{at}: the knurl has no direction"));
                    }
                    if !(3..=500).contains(&n.teeth) {
                        bad.push(format!("{at}: 3 to 500 teeth"));
                    }
                    if k == 0 {
                        bad.push(format!("{at}: the first feature must make the body"));
                    }
                }
                Op::Thread(t) => {
                    if t.size.is_empty() || t.pitch <= 0.0 || t.length <= 0.0 || t.diameter <= 0.0 || norm(t.dir) < 1e-9 {
                        bad.push(format!("{at}: a thread needs its size, pitch, length, diameter and direction"));
                    }
                    if k == 0 {
                        bad.push(format!("{at}: the first feature must make the body"));
                    }
                    if let Some(g) = &t.groove {
                        check_sketch(&g.sketch, &names, &at, &mut bad, &mut sizes);
                        if g.turns <= 0.0 || !matches!(g.sketch.plane, Plane::Frame { .. }) {
                            bad.push(format!("{at}: a thread's groove needs its turns and a plane of its own"));
                        }
                    }
                }
                Op::Coil(c) => {
                    sizes.extend([&c.pitch, &c.height]);
                    check_sketch(&c.sketch, &names, &at, &mut bad, &mut sizes);
                    if !matches!(c.sketch.plane, Plane::Frame { .. }) || c.sketch.section || !c.sketch.curves.is_empty() || !c.sketch.regions.is_empty() || c.sketch.loops.len() != 1 {
                        bad.push(format!("{at}: a coil's section is one loop on a plane of its own"));
                    }
                    if (k == 0) != (c.operation == Operation::New) || c.operation == Operation::Trim {
                        bad.push(format!("{at}: only the first feature makes the body (operation new), and a coil doesn't trim"));
                    }
                }
                Op::Sweep(sw) => {
                    check_sketch(&sw.sketch, &names, &at, &mut bad, &mut sizes);
                    for p in sw.paths() {
                        sizes.extend(p.plane.offset());
                        check_path(&p.curves, &at, &mut bad);
                        for d in &p.dimensions {
                            let fits = match p.curves.get(d.curve) {
                                Some(Curve::Line(_)) => d.kind == DimensionKind::Length,
                                Some(Curve::Arc { .. }) => d.kind == DimensionKind::Radius,
                                _ => false,
                            };
                            if !fits || !names.contains(&d.name.as_str()) {
                                bad.push(format!("{at}: the path's size {} is no parameter that gives a leg's length or a bend's radius", d.name));
                            }
                        }
                    }
                    if sw.sketch.section || !sw.sketch.curves.is_empty() || !sw.sketch.regions.is_empty() {
                        bad.push(format!("{at}: a sweep's profile is its loops, every region of them"));
                    }
                    if (k == 0) != (sw.operation == Operation::New) || sw.operation == Operation::Trim {
                        bad.push(format!("{at}: only the first feature makes the body (operation new), and a sweep doesn't trim"));
                    }
                }
                Op::Draft(d) => {
                    sizes.push(&d.angle);
                    if d.faces.is_empty() {
                        bad.push(format!("{at}: no faces"));
                    }
                    if norm(d.normal) < 1e-9 {
                        bad.push(format!("{at}: the neutral plane has no normal"));
                    }
                    if k == 0 {
                        bad.push(format!("{at}: the first feature must make the body"));
                    }
                }
                Op::Loft(l) => {
                    for sk in &l.sections {
                        check_sketch(sk, &names, &at, &mut bad, &mut sizes);
                        if sk.section || !sk.curves.is_empty() || !sk.regions.is_empty() {
                            bad.push(format!("{at}: a loft's section is closed loops only"));
                        }
                    }
                    if !(2..=50).contains(&l.sections.len()) {
                        bad.push(format!("{at}: a loft has 2 to 50 sections"));
                    }
                    if l.sections.iter().any(|sk| sk.loops.len() != l.sections[0].loops.len() || sk.loops.is_empty()) {
                        bad.push(format!("{at}: a loft's sections have the same number of loops, at least one"));
                    }
                    if l.operation == Operation::Trim {
                        bad.push(format!("{at}: a loft doesn't trim"));
                    }
                    if (k == 0) != (l.operation == Operation::New) {
                        bad.push(format!("{at}: only the first feature makes the body (operation new)"));
                    }
                }
                Op::Chamfer(c) => {
                    sizes.push(&c.distance);
                    sizes.extend(c.distance2.as_ref());
                    sizes.extend(c.angle.as_ref());
                    if c.distance2.is_some() && c.angle.is_some() {
                        bad.push(format!("{at}: a chamfer has a second distance or an angle, not both"));
                    }
                    if c.edges.is_empty() {
                        bad.push(format!("{at}: no edges"));
                    }
                    if k == 0 {
                        bad.push(format!("{at}: the first feature must make the body"));
                    }
                }
            }
            for s in sizes {
                match s {
                    Size::Number(v) if !v.is_finite() => bad.push(format!("{at}: a size is not finite")),
                    Size::Expr(e) => {
                        for n in words(e) {
                            if !names.contains(&n) && !UNITS.contains(&n) && !FUNCTIONS.contains(&n) {
                                bad.push(format!("{at}: {e:?} names {n:?}, which is no parameter"));
                            }
                        }
                    }
                    Size::Number(_) => {}
                }
            }
        }
        if bad.is_empty() { Ok(()) } else { Err(bad) }
    }
}

/// Words an expression may hold that are not parameters.
const UNITS: &[&str] = &["mm", "cm", "m", "in", "ft", "deg", "rad"];
const FUNCTIONS: &[&str] = &["sin", "cos", "tan", "asin", "acos", "atan", "atan2", "sqrt", "abs", "min", "max", "round", "floor", "ceil", "pi", "PI"];

fn is_name(s: &str) -> bool {
    let mut c = s.chars();
    c.next().is_some_and(|f| f.is_ascii_alphabetic() || f == '_') && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// The names in an expression (not numbers such as `2e3`).
pub fn words(e: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let b = e.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c.is_ascii_digit() || c == b'.' {
            // A number, with any exponent: skip it whole.
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'.' || ((b[i] == b'+' || b[i] == b'-') && matches!(b[i - 1], b'e' | b'E'))) {
                i += 1;
            }
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let s = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.extend(e.get(s..i));
        } else {
            i += 1;
        }
    }
    out
}

fn norm(v: P3) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// A sweep's path: at least one line or arc, no circle, each curve starting where the one before
/// ends and tangent to it there (within about 0.06 degrees).
fn check_path(curves: &[Curve], at: &str, bad: &mut Vec<String>) {
    if curves.is_empty() {
        bad.push(format!("{at}: the path has no curves"));
    }
    if curves.iter().any(|c| c.tangents().is_none()) {
        bad.push(format!("{at}: the path has a circle or a curve of no length"));
        return;
    }
    for (k, w) in curves.windows(2).enumerate() {
        let (e, s) = (w[0].end(), w[1].start());
        if ((e[0] - s[0]).powi(2) + (e[1] - s[1]).powi(2)).sqrt() > JOIN {
            bad.push(format!("{at}: the path is broken after curve {k}"));
        }
        let (Some((_, t0)), Some((t1, _))) = (w[0].tangents(), w[1].tangents()) else { continue };
        if t0[0] * t1[0] + t0[1] * t1[1] < 1.0 - 5e-7 {
            bad.push(format!("{at}: the path turns a corner after curve {k}"));
        }
    }
}

fn check_sketch<'a>(s: &'a Sketch, names: &[&str], at: &str, bad: &mut Vec<String>, sizes: &mut Vec<&'a Size>) {
    sizes.extend(s.plane.offset());
    if let Plane::Frame { x_dir, y_dir, .. } | Plane::Moved { x_dir, y_dir, .. } = &s.plane {
        let dot = x_dir[0] * y_dir[0] + x_dir[1] * y_dir[1] + x_dir[2] * y_dir[2];
        if (norm(*x_dir) - 1.0).abs() > 1e-6 || (norm(*y_dir) - 1.0).abs() > 1e-6 || dot.abs() > 1e-6 {
            bad.push(format!("{at}: the sketch plane's x_dir and y_dir are not unit and square"));
        }
    }
    if s.section && !(s.loops.is_empty() && s.curves.is_empty()) {
        bad.push(format!("{at}: a section's curves come from the STL: it has no loops or curves of its own"));
    }
    if s.group && (s.section || !s.dimensions.is_empty() || !s.constraints.is_empty()) {
        bad.push(format!("{at}: a group keeps its shape: its sketch has no dimensions, constraints or section"));
    }
    if !s.free.is_empty() && !s.group {
        bad.push(format!("{at}: only a group's curves are drawn as free curves"));
    }
    for f in &s.free {
        let n = s.loops.get(f.of).map_or(0, Vec::len);
        if f.count == 0 || f.count > n || f.first >= n {
            bad.push(format!("{at}: a free curve of {} curves from {} on is not in loop {}", f.count, f.first, f.of));
        }
    }
    for (k, a) in s.free.iter().enumerate() {
        let covers = |f: &FreeCurve, i: usize, n: usize| (i + n - f.first % n) % n < f.count;
        let n = s.loops.get(a.of).map_or(0, Vec::len);
        if s.free[..k].iter().any(|b| b.of == a.of && (0..n).any(|i| covers(a, i, n) && covers(b, i, n))) {
            bad.push(format!("{at}: two free curves share a curve of loop {}", a.of));
        }
    }
    if let Some(e) = &s.ellipse {
        sizes.extend([&e.length, &e.width]);
        if s.loops.len() != 1 || s.group || s.section || !s.curves.is_empty() || !s.dimensions.is_empty() || !s.constraints.is_empty() {
            bad.push(format!("{at}: a sketch of an ellipse has one loop, its outline in arcs, and nothing else"));
        }
        if !e.angle.is_finite() || e.center.iter().any(|v| !v.is_finite()) {
            bad.push(format!("{at}: the ellipse has a centre or angle that is not a number"));
        }
    }
    if !s.section && s.loops.is_empty() && s.curves.is_empty() {
        bad.push(format!("{at}: the sketch has no loops or curves"));
    }
    for (j, lp) in s.loops.iter().enumerate() {
        if lp.is_empty() {
            bad.push(format!("{at}: loop {j} is empty"));
            continue;
        }
        if lp.len() == 1 && !matches!(lp[0], Curve::Circle { .. }) {
            bad.push(format!("{at}: loop {j} is one curve but not a circle"));
        }
        if lp.len() > 1 && lp.iter().any(|c| matches!(c, Curve::Circle { .. })) {
            bad.push(format!("{at}: loop {j} has a circle among other curves"));
        }
        for (k, c) in lp.iter().enumerate() {
            let next = &lp[(k + 1) % lp.len()];
            let (e, s) = (c.end(), next.start());
            if lp.len() > 1 && ((e[0] - s[0]).powi(2) + (e[1] - s[1]).powi(2)).sqrt() > JOIN {
                bad.push(format!("{at}: loop {j} is open after curve {k}"));
            }
        }
    }
    let count: usize = s.loops.iter().map(Vec::len).sum();
    for d in &s.dimensions {
        // A parameter, or an expression over them (a diameter dimensioned as its radius), or a
        // number (a point held where it is).
        let used = words(&d.name);
        if (used.is_empty() && d.name.trim().parse::<f64>().is_err()) || used.iter().any(|w| !names.contains(w)) {
            bad.push(format!("{at}: a dimension names {:?}, which is no parameter", d.name));
        }
        if d.curve >= count || d.to.is_some_and(|t| t >= count) {
            bad.push(format!("{at}: a dimension's curve is past the sketch's {count}"));
        }
    }
    for c in &s.constraints {
        let used: Vec<usize> = match c {
            Constraint::Symmetric { curves, .. } | Constraint::Equal(curves) | Constraint::Collinear(curves) | Constraint::Tangent(curves) | Constraint::Concentric(curves) | Constraint::Level { ends: curves, .. } => curves.to_vec(),
            Constraint::Horizontal(a) | Constraint::Vertical(a) | Constraint::Radial(a) | Constraint::Centered { curve: a, .. } => vec![*a],
            Constraint::Regular(curves) => curves.clone(),
            Constraint::Measured { end, name, .. } => {
                if !names.contains(&name.as_str()) {
                    bad.push(format!("{at}: it measures {name:?}, which is no parameter"));
                }
                vec![*end]
            }
        };
        if used.iter().any(|&u| u >= count) {
            bad.push(format!("{at}: a constraint's curve is past the sketch's {count}"));
        }
    }
}

/// A rod of 8 mm bent 90 degrees on a 15 mm radius, with 20 mm straight legs: a sweep, for tests.
#[cfg(test)]
pub(crate) const BENT_ROD: &str = r#"{
  "schema": "stl-rebuild.program/1", "body_name": "bent-rod",
  "parameters": [{"name": "rod_diameter", "value": 8, "role": "sweep.diameter"}],
  "features": [{"id": "Rod", "kind": "sweep", "operation": "new",
    "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"circle": {"center": [0, 0], "radius": 4}}]],
               "dimensions": [{"name": "rod_diameter", "type": "diameter", "curve": 0}]},
    "path": {"plane": {"world": "XZ", "offset": 0},
             "curves": [{"line": [[0, 0], [0, -20]]},
                        {"arc": {"center": [15, -20], "radius": 15, "start": [0, -20], "end": [15, -35], "ccw": true}},
                        {"line": [[15, -35], [35, -35]]}]}}]
}"#;

#[cfg(test)]
mod tests {
    use super::*;

    /// E14's example, filled in: an 80 x 50 x 20 cover with R6 corners and a hole pattern.
    const E14: &str = r#"{
      "schema": "stl-rebuild.program/1",
      "units": "mm",
      "body_name": "Cover",
      "parameters": [
        {"name": "plate_length", "value": 80, "role": "outline.length"},
        {"name": "plate_width", "value": 50, "role": "outline.width"},
        {"name": "plate_height", "value": 20, "role": "extrude.height"},
        {"name": "corner_radius", "value": 6, "role": "fillet.radius"},
        {"name": "hole_diameter", "value": 6.6, "role": "hole.diameter"}
      ],
      "features": [
        {"id": "f1", "kind": "extrude", "name": "Base",
         "sketch": {"plane": {"world": "XY", "offset": 0},
                    "loops": [[{"line": [[0, 0], [80, 0]]}, {"line": [[80, 0], [80, 50]]}, {"line": [[80, 50], [0, 50]]}, {"line": [[0, 50], [0, 0]]}]],
                    "dimensions": [{"name": "plate_length", "type": "length", "curve": 0}, {"name": "plate_width", "type": "length", "curve": 1}],
                    "constraints": [{"symmetric": {"curves": [1, 3], "about": "y_axis"}}, {"horizontal": 0}]},
         "extent": {"distance": "plate_height", "direction": "positive"}, "operation": "new",
         "explains": {"faces": [1, 2, 3, 4, 5, 6], "area_mm2": 9400.0}},
        {"id": "f2", "kind": "fillet", "after": ["f1"],
         "edges": [{"sharp_edge": [[0, 0, 0], [0, 0, 20]]}, {"point": [80, 0, 10]}],
         "radius": "corner_radius", "tangent_chain": false, "corner": "rolling"},
        {"id": "f3", "kind": "hole", "at": [[10, 10, 20]], "diameter": "hole_diameter",
         "pattern": {"type": "grid", "dir1": [1, 0, 0], "count1": 2, "spacing1": "plate_length - 20", "dir2": [0, 1, 0], "count2": 2, "spacing2": 30},
         "confidence": 0.9},
        {"id": "f4", "kind": "chamfer", "edges": [{"point": [40, 0, 20]}], "distance": 1.5, "tangent_chain": true},
        {"id": "f5", "kind": "shell", "faces": [[40, 25, 20]], "thickness": 2},
        {"id": "f6", "kind": "draft", "faces": [[40, 0, 10]], "angle": 3, "origin": [0, 0, 0], "normal": [0, 0, 1]}
      ],
      "leftovers": [{"region": 3, "kind": "text", "area_mm2": 42.0}]
    }"#;

    #[test]
    fn e14s_example_reads_checks_and_round_trips() {
        let p = Program::from_json(E14).expect("parses");
        assert_eq!(p.check(), Ok(()));
        assert_eq!(p.features.len(), 6);
        assert!(matches!(&p.features[4].op, Op::Shell(s) if s.faces.len() == 1));
        assert!(matches!(&p.features[5].op, Op::Draft(d) if d.normal == [0.0, 0.0, 1.0]));
        assert!(matches!(p.features[2].op, Op::Hole(Hole { pattern: Some(Pattern::Grid { count1: 2, .. }), .. })));
        assert_eq!(p.features[2].confidence, 0.9);
        let again = Program::from_json(&p.to_json()).expect("its own JSON parses");
        assert_eq!(again, p);
    }

    #[test]
    fn a_bodys_tree_has_names_of_its_own() {
        let mut p = Program::from_json(&E14.replace(r#""sketch": {"#, r#""sketch": {"name": "Base sketch", "#)).expect("parses");
        p.of_body(2);
        assert_eq!(p.check(), Ok(()));
        assert!(p.parameters.iter().all(|x| x.name.starts_with("body_2_")));
        assert_eq!((p.features[0].id.as_str(), p.features[0].name.as_deref(), p.features[1].name.as_deref()), ("f1", Some("Base (2)"), Some("f2 (2)")));
        let Op::Extrude { sketch, extent, .. } = &p.features[0].op else { panic!("an extrude") };
        assert_eq!(sketch.name.as_deref(), Some("Base sketch (2)"));
        assert_eq!((sketch.dimensions[0].name.as_str(), &extent.distance), ("body_2_plate_length", &Some("body_2_plate_height".into())));
        assert!(matches!(&p.features[2].op, Op::Hole(Hole { pattern: Some(Pattern::Grid { spacing1: Size::Expr(e), .. }), .. }) if e == "body_2_plate_length - 20"));
    }

    #[test]
    fn a_later_runs_names_are_free_and_can_be_taken_back() {
        // One parameter has the name that another gets.
        let mut p = Program::from_json(&E14.replace("plate_height", "plate_length_2")).expect("parses");
        p.of_run(2);
        assert_eq!(p.check(), Ok(()));
        let first = p.clone();
        let Op::Extrude { sketch, extent, .. } = &first.features[0].op else { panic!("an extrude") };
        assert_eq!((sketch.dimensions[0].name.as_str(), &extent.distance), ("plate_length_2", &Some("plate_length_2_2".into())));
        assert_eq!(first.features[0].name.as_deref(), Some("Base (2)"));
        p.without_run(2);
        assert_eq!(p.check(), Ok(()));
        assert_eq!((p.parameters.iter().any(|x| x.name == "plate_length"), p.features[0].name.as_deref()), (true, Some("Base")));
        p.of_run(2);
        assert_eq!(p, first);
    }

    #[test]
    fn a_dimension_of_half_a_diameter_gets_the_new_name_too() {
        // Golden bulkhead-fitting built twice: the second revolve's sketch followed the first one's
        // diameters (decision 160-p4c.2).
        let mut p = Program::from_json(E14).expect("parses");
        let half = |p: &mut Program| {
            let Op::Extrude { sketch, .. } = &mut p.features[0].op else { panic!("an extrude") };
            std::mem::replace(&mut sketch.dimensions[0].name, "plate_length / 2".into())
        };
        half(&mut p);
        let given = p.clone();
        p.of_run(2);
        assert_eq!(half(&mut p.clone()), "plate_length_2 / 2");
        p.without_run(2);
        assert_eq!(half(&mut p), "plate_length / 2");
        let mut p = given;
        p.of_body(1);
        assert_eq!(half(&mut p), "body_1_plate_length / 2");
    }

    #[test]
    fn every_kind_round_trips() {
        let sq = |s: f64| vec![Curve::Line([[0.0, 0.0], [s, 0.0]]), Curve::Line([[s, 0.0], [s, s]]), Curve::Line([[s, s], [0.0, s]]), Curve::Line([[0.0, s], [0.0, 0.0]])];
        let frame = Plane::Frame { origin: [0.0, 5.0, 0.0], x_dir: [1.0, 0.0, 0.0], y_dir: [0.0, 0.0, 1.0] };
        let mut p = Program::new("Everything");
        p.parameters.push(Parameter { name: "w".into(), value: 20.0, role: String::new(), comment: "width".into(), unit: Unit::Mm });
        p.parameters.push(Parameter { name: "lug_angle".into(), value: 30.0, role: "revolve.angle".into(), comment: String::new(), unit: Unit::Deg });
        let feat = |id: &str, op: Op| Feature { id: id.into(), name: None, after: Vec::new(), op, explains: None, confidence: 1.0 };
        p.features = vec![
            feat("base", Op::Revolve {
                sketch: Sketch { name: None, face: None, plane: Plane::World { world: WorldPlane::XZ, offset: 0.0.into() }, loops: vec![sq(10.0)], dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, group: false, ellipse: None, free: Vec::new(), regions: Vec::new() },
                axis: Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] },
                angle: Some("90 deg".into()),
                symmetric: false,
                operation: Operation::New,
            }),
            feat("lug", Op::Revolve {
                sketch: Sketch { name: Some("Lug sketch".into()), face: None, plane: frame.clone(), loops: vec![sq(2.0)], dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, group: false, ellipse: None, free: Vec::new(), regions: Vec::new() },
                axis: Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] },
                angle: Some("lug_angle".into()),
                symmetric: true,
                operation: Operation::Join,
            }),
            feat("slab", Op::Extrude {
                sketch: Sketch { name: Some("Section 2".into()), section: true, ..Sketch::new(frame.clone(), Vec::new()) },
                extent: Extent { distance: Some(2.5.into()), direction: ExtentDirection::Symmetric, ..Default::default() },
                operation: Operation::Join,
            }),
            feat("side trim", Op::Extrude {
                sketch: Sketch { curves: sq(3.0).into_iter().chain([Curve::Line([[1.0, 0.0], [1.0, 3.0]])]).collect(), regions: vec![[0.5, 1.5]], ..Sketch::new(frame.clone(), Vec::new()) },
                extent: Extent { distance: Some(4.0.into()), direction: ExtentDirection::Symmetric, ..Default::default() },
                operation: Operation::Cut,
            }),
            feat("lugs", Op::Pattern(Copies { features: vec!["lug".into()], pattern: Pattern::Circular { axis: Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] }, count: 3, angle: None, counted: None } })),
            feat("boss", Op::Extrude {
                sketch: Sketch { name: None, face: None, plane: frame.clone(), loops: vec![vec![Curve::Circle { center: [2.0, 3.0], radius: 1.5 }]], dimensions: vec![Dimension { name: "w".into(), kind: DimensionKind::Diameter, curve: 0, to: None, along: None }], constraints: Vec::new(), curves: Vec::new(), section: false, group: false, ellipse: None, free: Vec::new(), regions: Vec::new() },
                extent: Extent { distance: Some("w / 4".into()), direction: ExtentDirection::Symmetric, ..Default::default() },
                operation: Operation::Join,
            }),
            feat("trim", Op::Extrude {
                sketch: Sketch {
                    name: None,
                    face: None,
                    plane: frame,
                    loops: vec![vec![
                        Curve::Line([[0.0, 0.0], [4.0, 0.0]]),
                        Curve::Arc { center: [4.0, 2.0], radius: 2.0, start: [4.0, 0.0], end: [4.0, 4.0], ccw: true },
                        Curve::Line([[4.0, 4.0], [0.0, 4.0]]),
                        Curve::Line([[0.0, 4.0], [0.0, 0.0]]),
                    ]],
                    dimensions: Vec::new(),
                    constraints: vec![Constraint::Vertical(3), Constraint::Equal([0, 2])],
                    curves: Vec::new(),
                    section: false, group: false, ellipse: None, free: Vec::new(),
                    regions: Vec::new(),
                },
                extent: Extent { distance: None, direction: ExtentDirection::Negative, ..Default::default() },
                operation: Operation::Trim,
            }),
            feat("holes", Op::Hole(Hole {
                at: vec![[1.0, 1.0, 10.0]],
                direction: Some([0.0, 0.0, -1.0]),
                diameter: 3.0.into(),
                depth: Some(5.0.into()),
                counterbore: Some(Counterbore { diameter: 6.0.into(), depth: 1.0.into() }),
                countersink: None,
                tip_angle: Some("118 deg".into()), circle: None, spacing: None,
                plane: None,
                face: Some([1.0, 1.0, 10.0]),
                pattern: Some(Pattern::Circular { axis: Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] }, count: 5, angle: Some("120 deg".into()), counted: None }),
            })),
            feat("round", Op::Fillet(Fillet { corner: Some(Corner::G2), setbacks: vec![Setback { vertex: [0.0; 3], distance: "w / 5".into() }], ..Fillet::new(vec![EdgeRef::Point([0.0, 0.0, 1.0])], "w / 10".into()) })),
            feat("taper", Op::Fillet(Fillet { radius2: Some(1.0.into()), start: Some([0.0; 3]), tangent_chain: false, ..Fillet::new(vec![EdgeRef::Point([1.0, 0.0, 1.0])], 2.0.into()) })),
            feat("bevel", Op::Chamfer(Chamfer { angle: Some("30 deg".into()), tangent_chain: false, ..Chamfer::new(vec![EdgeRef::SharpEdge([[0.0; 3], [1.0, 0.0, 0.0]])], 1.0.into()) })),
            feat("bevel2", Op::Chamfer(Chamfer { distance2: Some(2.0.into()), ..Chamfer::new(vec![EdgeRef::Point([0.0, 1.0, 1.0])], 1.0.into()) })),
        ];
        assert_eq!(p.check(), Ok(()));
        let text = p.to_json();
        assert_eq!(Program::from_json(&text), Ok(p));
        // Defaults are left out of the JSON.
        assert!(!text.contains("confidence") && !text.contains("\"after\""));
        // Only the angle says its unit (mm is the default).
        assert_eq!(text.matches("\"unit\"").count(), 1);
        assert!(text.contains("\"unit\": \"deg\""));
    }

    #[test]
    fn problems_are_all_reported() {
        let mut p = Program::from_json(E14).expect("parses");
        p.schema = "stl-rebuild.recipe/1".into();
        p.parameters.push(Parameter { name: "plate_length".into(), value: 1.0, role: String::new(), comment: String::new(), unit: Unit::Mm });
        p.features[1].after = vec!["f9".into()];
        if let Op::Extrude { sketch, .. } = &mut p.features[0].op {
            sketch.loops[0][1] = Curve::Line([[80.0, 0.5], [80.0, 50.0]]);
            sketch.dimensions[0].curve = 9;
        }
        if let Op::Hole(h) = &mut p.features[2].op {
            h.diameter = "hole_dia * 2".into();
        }
        p.features[3].id = "f1".into();
        let bad = p.check().expect_err("bad");
        for want in ["schema is", "given twice", "not an earlier feature", "open after curve 0", "past the sketch's", "names \"hole_dia\"", "id is empty or given twice"] {
            assert!(bad.iter().any(|b| b.contains(want)), "{want:?} not in {bad:#?}");
        }
    }

    #[test]
    fn unknown_fields_and_kinds_are_refused() {
        assert!(Program::from_json(&E14.replace("\"units\": \"mm\",", "\"units\": \"mm\", \"colour\": 1,")).is_err());
        assert!(Program::from_json(&E14.replace("\"kind\": \"chamfer\"", "\"kind\": \"emboss\"")).is_err());
    }

    #[test]
    fn the_json_schema_names_the_same_kinds_and_operations() {
        let schema: serde_json::Value = serde_json::from_str(include_str!("../../../schemas/program-1.schema.json")).expect("the schema is JSON");
        assert_eq!(schema["$id"], SCHEMA);
        let kinds = &schema["$defs"]["feature"]["properties"]["kind"]["enum"];
        assert_eq!(kinds, &serde_json::json!(["extrude", "revolve", "hole", "fillet", "chamfer", "pattern", "mirror", "shell", "draft", "loft", "sweep", "knurl", "coil"]));
        assert_eq!(schema["$defs"]["operation"]["enum"], serde_json::json!(["new", "join", "cut", "intersect", "trim"]));
        // Each kind's JSON, made by the types, uses only the properties the schema gives it.
        let p = Program::from_json(E14).expect("parses");
        let v = serde_json::to_value(&p).expect("to JSON");
        let mut allowed: Vec<String> = schema["$defs"]["feature"]["properties"].as_object().expect("properties").keys().cloned().collect();
        for branch in schema["$defs"]["feature"]["allOf"].as_array().expect("allOf") {
            allowed.extend(branch["then"]["properties"].as_object().expect("then").keys().cloned());
        }
        for f in v["features"].as_array().expect("features") {
            for k in f.as_object().expect("object").keys() {
                assert!(allowed.contains(k), "{k} is not in the schema");
            }
        }
    }

    /// A square base lofted up to a round top, on a plate.
    const LOFT: &str = r#"{
      "schema": "stl-rebuild.program/1", "body_name": "Neck",
      "parameters": [{"name": "neck_height", "value": 30}],
      "features": [
        {"id": "base", "kind": "extrude", "operation": "new", "extent": {"direction": "positive", "distance": 5},
         "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"circle": {"center": [0, 0], "radius": 30}}]]}},
        {"id": "neck", "kind": "loft", "operation": "join", "sections": [
          {"plane": {"world": "XY", "offset": 5}, "loops": [[{"line": [[-10, -10], [10, -10]]}, {"line": [[10, -10], [10, 10]]}, {"line": [[10, 10], [-10, 10]]}, {"line": [[-10, 10], [-10, -10]]}]]},
          {"plane": {"world": "XY", "offset": "5 + neck_height"}, "loops": [[{"circle": {"center": [0, 0], "radius": 6}}]]}]}
      ]
    }"#;

    #[test]
    fn a_loft_reads_checks_round_trips_and_keeps_to_the_schema() {
        let mut p = Program::from_json(LOFT).expect("parses");
        assert_eq!(p.check(), Ok(()));
        assert!(matches!(&p.features[1].op, Op::Loft(l) if l.sections.len() == 2 && l.operation == Operation::Join));
        assert_eq!(Program::from_json(&p.to_json()).expect("its own JSON parses"), p);
        let schema: serde_json::Value = serde_json::from_str(include_str!("../../../schemas/program-1.schema.json")).expect("the schema is JSON");
        let branch = schema["$defs"]["feature"]["allOf"].as_array().expect("allOf").iter().find(|b| b["if"]["properties"]["kind"]["const"] == "loft").expect("a loft branch");
        let v = serde_json::to_value(&p.features[1]).expect("to JSON");
        for k in v.as_object().expect("object").keys() {
            assert!(schema["$defs"]["feature"]["properties"].get(k).is_some() || branch["then"]["properties"].get(k).is_some(), "{k} is not in the schema");
        }
        // The section planes' offsets are sizes: renamed with the parameters.
        let mut f = p.features[1].clone();
        assert_eq!(f.sizes_mut().len(), 2);
        // One section, mismatched loops and a trim are refused.
        let Op::Loft(l) = &mut p.features[1].op else { unreachable!() };
        let again = l.sections[1].loops[0].clone();
        l.sections[1].loops.push(again);
        l.operation = Operation::Trim;
        let bad = p.check().expect_err("bad");
        for want in ["same number of loops", "doesn't trim"] {
            assert!(bad.iter().any(|b| b.contains(want)), "{want:?} not in {bad:#?}");
        }
        let Op::Loft(l) = &mut p.features[1].op else { unreachable!() };
        l.sections.truncate(1);
        assert!(p.check().expect_err("bad").iter().any(|b| b.contains("2 to 50 sections")));
    }

    #[test]
    fn a_grouped_sketch_round_trips_and_has_no_sizes_of_its_own() {
        let mut p = Program::from_json(LOFT).expect("parses");
        let Op::Loft(l) = &mut p.features[1].op else { unreachable!() };
        l.sections[0].group = true;
        assert_eq!(p.check(), Ok(()));
        assert_eq!(Program::from_json(&p.to_json()).expect("its own JSON parses"), p);
        let schema: serde_json::Value = serde_json::from_str(include_str!("../../../schemas/program-1.schema.json")).expect("the schema is JSON");
        assert!(schema["$defs"]["sketch"]["properties"].get("group").is_some());
        let Op::Loft(l) = &mut p.features[1].op else { unreachable!() };
        l.sections[0].constraints.push(Constraint::Collinear([0, 1]));
        assert!(p.check().expect_err("bad").iter().any(|b| b.contains("a group keeps its shape")));
    }

    #[test]
    fn expression_names_skip_numbers_units_and_functions() {
        assert_eq!(words("2e-3 * plate_length + sin(a1) - 4 mm"), vec!["plate_length", "sin", "a1", "mm"]);
    }

    #[test]
    fn parameters_are_renamed_in_whole_names_only() {
        assert_eq!(rename("w / 2 + w_2 - 3e2 * w", "w", "width"), "width / 2 + w_2 - 3e2 * width");
        assert_eq!(rename("hole_1_diameter", "hole_1_diameter", "hole_1_diameter_2"), "hole_1_diameter_2");
        let mut f = Feature {
            id: "h".into(),
            name: None,
            after: Vec::new(),
            op: Op::Hole(Hole {
                at: vec![[0.0; 3]],
                direction: None,
                diameter: "d".into(),
                depth: Some(4.0.into()),
                counterbore: None,
                countersink: Some(Countersink { diameter: "2 * d".into(), angle: 90.0.into() }),
                tip_angle: None, circle: None, spacing: None,
                pattern: Some(Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: "s".into(), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() }),
                plane: None,
                face: None,
            }),
            explains: None,
            confidence: 1.0,
        };
        for size in f.sizes_mut() {
            if let Size::Expr(e) = size {
                *e = rename(e, "d", "dia");
            }
        }
        let Op::Hole(h) = &f.op else { unreachable!() };
        assert_eq!((&h.diameter, &h.countersink.as_ref().map(|c| c.diameter.clone())), (&Size::from("dia"), &Some(Size::from("2 * dia"))));
    }

    #[test]
    fn a_sweep_round_trips_and_its_path_must_be_one_smooth_chain() {
        let p = Program::from_json(BENT_ROD).expect("parses");
        assert_eq!(p.check(), Ok(()));
        assert_eq!(Program::from_json(&p.to_json()), Ok(p.clone()));
        let with = |curves: Vec<Curve>| {
            let mut q = p.clone();
            let Op::Sweep(sw) = &mut q.features[0].op else { unreachable!() };
            sw.path.curves = curves;
            q.check().err().unwrap_or_default().join("; ")
        };
        let leg = |a: P2, b: P2| Curve::Line([a, b]);
        assert!(with(vec![leg([0.0, 0.0], [0.0, -20.0]), leg([0.0, -20.0], [20.0, -20.0])]).contains("turns a corner"));
        assert!(with(vec![leg([0.0, 0.0], [0.0, -20.0]), leg([0.0, -21.0], [0.0, -30.0])]).contains("broken"));
        assert!(with(vec![Curve::Circle { center: [0.0, 0.0], radius: 5.0 }]).contains("circle"));
        assert!(with(Vec::new()).contains("no curves"));
        // The arc turning the other way leaves the line at a corner.
        assert!(with(vec![leg([0.0, 0.0], [0.0, -20.0]), Curve::Arc { center: [15.0, -20.0], radius: 15.0, start: [0.0, -20.0], end: [15.0, -35.0], ccw: false }]).contains("corner"));
    }
}
