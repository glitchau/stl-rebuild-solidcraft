//! The analysis half of the STL Rebuild plugin. Nothing here knows about SolidCraft: it reads an
//! STL, finds the surfaces and features it is made of, and says what to build. Every algorithm is
//! written from first principles or from papers; no code from other CAD tools is used.

pub mod assemble;
pub mod axes;
pub mod blends;
pub mod deviation;
pub mod ellipse;
pub mod evaluate;
pub mod faces;
pub mod fit;
pub mod fit3d;
pub mod frame;
pub mod free_curve;
pub mod geom;
pub mod helix;
pub mod index;
mod inside;
pub mod kept;
pub mod knurl;
pub mod lattice;
pub mod meets;
pub mod mend;
pub mod mesh;
pub mod missing;
pub mod polygon;
pub mod prism;
pub mod profile;
pub mod program;
pub mod recipe;
pub mod recognise;
pub mod residual;
pub mod revolve;
pub mod rings;
pub mod sample;
pub mod segment;
pub mod settle;
pub mod sharp;
pub mod skin;
pub mod slice;
pub mod stl;
pub mod surface;
pub mod thread;
pub mod time_up;
pub mod turn_faces;
pub mod union;
pub mod units;
pub mod walls;
