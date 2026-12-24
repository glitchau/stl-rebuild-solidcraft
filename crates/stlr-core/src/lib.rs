//! The analysis half of the STL Rebuild plugin. Nothing here knows about SolidCraft: it reads an
//! STL, finds the surfaces and features it is made of, and says what to build. Every algorithm is
//! written from first principles or from papers; no code from other CAD tools is used.

pub mod assemble;
pub mod axes;
pub mod blends;
pub mod deviation;
pub mod evaluate;
pub mod faces;
pub mod fit;
pub mod fit3d;
pub mod geom;
pub mod index;
pub mod knurl;
pub mod meets;
pub mod mesh;
pub mod missing;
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
pub mod sharp;
pub mod slice;
pub mod stl;
pub mod surface;
pub mod thread;
pub mod turn_faces;
pub mod union;
pub mod walls;

/// TEMPORARY: which trials are on.
pub fn trial(c: char) -> bool {
    static T: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    T.get_or_init(|| std::env::var("STLR_TRIAL").unwrap_or_default()).contains(c)
}
