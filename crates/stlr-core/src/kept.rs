//! A reading kept for a later run: the trees chosen for an STL, as data, so that the run that
//! builds them needn't search again (issue #383). The STL is known again by its triangles.

use serde::{Deserialize, Serialize};

use crate::assemble::{Gap, Reading, Tree};
use crate::mesh::Mesh;
use crate::program::Program;

pub const SCHEMA: &str = "stl-rebuild.reading/1";

/// An STL's reading.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    pub schema: String,
    /// The whole STL ([`mark`]).
    pub stl: String,
    pub tolerance: f64,
    /// What the rebuilt body is called.
    pub name: String,
    /// A tree for each of its bodies, the largest first.
    pub trees: Vec<KeptTree>,
}

/// One body's tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeptTree {
    /// The body it was read from ([`mark`]).
    pub mesh: String,
    /// The faces and candidates it was chosen from: the tree names them by their places.
    pub read: String,
    /// The search's work left for choosing again.
    pub work: u64,
    pub program: Program,
    gaps: Vec<Gap>,
    explained: f64,
    kinds: Vec<(String, String)>,
    chosen: Vec<usize>,
}

/// FNV-1a over 64-bit words.
struct Hash(u64);

impl Hash {
    fn new() -> Hash {
        Hash(0xcbf2_9ce4_8422_2325)
    }
    fn add(&mut self, word: u64) {
        for b in word.to_le_bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    fn text(&self) -> String {
        format!("{:016x}", self.0)
    }
}

/// What a mesh is known again by: its triangles, corner for corner.
pub fn mark(mesh: &Mesh) -> String {
    let mut h = Hash::new();
    h.add(mesh.triangles.len() as u64);
    for c in (0..mesh.triangles.len()).filter_map(|t| mesh.corners(t)).flatten().flatten() {
        h.add(c.to_bits());
    }
    h.text()
}

/// What a reading's faces and candidates are known again by.
fn read_mark(reading: &Reading) -> String {
    let mut h = Hash::new();
    for f in &reading.model.of {
        h.add(u64::from(*f));
    }
    h.add(reading.candidates.len() as u64);
    for c in &reading.candidates {
        c.kind.name().bytes().for_each(|b| h.add(u64::from(b)));
        c.faces.iter().for_each(|f| h.add(u64::from(*f)));
    }
    h.text()
}

impl KeptTree {
    /// `tree`, chosen from `reading` of `mesh`, with the `work` that its search left.
    pub fn new(mesh: &Mesh, reading: &Reading, tree: &Tree, work: u64) -> KeptTree {
        KeptTree {
            mesh: mark(mesh),
            read: read_mark(reading),
            work,
            program: tree.program.clone(),
            gaps: tree.gaps.clone(),
            explained: tree.explained,
            kinds: tree.kinds.iter().map(|(id, k)| (id.clone(), (*k).to_string())).collect(),
            chosen: tree.chosen.clone(),
        }
    }

    /// The tree, where `reading` is of the same `mesh` and has the same faces and candidates as the one
    /// it was chosen from.
    pub fn tree(&self, mesh: &Mesh, reading: &Reading) -> Option<Tree> {
        if self.mesh != mark(mesh) || self.read != read_mark(reading) || self.chosen.iter().any(|&i| i >= reading.candidates.len()) {
            return None;
        }
        // A tree's kinds are names in the code. These few bytes stay until the run ends: a list of the
        // names here would refuse a tree with one it lacks.
        let kinds = self.kinds.iter().map(|(id, k)| (id.clone(), &*Box::leak(k.clone().into_boxed_str())));
        Some(Tree { program: self.program.clone(), gaps: self.gaps.clone(), explained: self.explained, kinds: kinds.collect(), chosen: self.chosen.clone() })
    }
}

impl Kept {
    pub fn from_json(text: &str) -> Result<Kept, String> {
        let kept: Kept = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if kept.schema != SCHEMA {
            return Err(format!("its schema is `{}`, not `{SCHEMA}`", kept.schema));
        }
        for tree in &kept.trees {
            tree.program.check().map_err(|problems| problems.join("; "))?;
        }
        Ok(kept)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::recognise::tests::extruded;

    #[test]
    fn a_kept_tree_is_the_one_that_was_read() {
        // Corners at thirds, which not every reader of JSON gives back bit for bit.
        let block = |x: f64| extruded(&[[[0.0, 0.0], [x, 0.0], [x, 70.0 / 3.0], [0.0, 70.0 / 3.0]]], 37.0 / 3.0);
        let mesh = block(40.0);
        let reading = Reading::new(&mesh, 0.05, 1_000_000);
        let (mut tree, _) = reading.tree(Some(1_000_000), "Block", &[]);
        assert!(!tree.program.features.is_empty());
        // Of any kind: lettering's is one that few parts have.
        tree.kinds.push(("Lettering 1".into(), "pocket"));
        let kept = Kept { schema: SCHEMA.into(), stl: mark(&mesh), tolerance: 0.05, name: "Block".into(), trees: vec![KeptTree::new(&mesh, &reading, &tree, 7)] };
        let back = Kept::from_json(&kept.to_json()).unwrap();
        let again = back.trees[0].tree(&mesh, &Reading::new(&mesh, 0.05, 1_000_000)).unwrap();
        assert_eq!((format!("{again:?}"), back.trees[0].work), (format!("{tree:?}"), 7));
        // Another STL is told apart, and so is a reading whose face model was cut short.
        assert!(back.stl == mark(&block(40.0)) && back.stl != mark(&block(40.0 + 1e-9)));
        assert!(back.trees[0].tree(&block(9.0), &reading).is_none());
        let mut cut = Reading::new(&mesh, 0.05, 1_000_000);
        cut.candidates.pop();
        assert!(back.trees[0].tree(&mesh, &cut).is_none());
        assert!(Kept::from_json(&kept.to_json().replace("reading/1", "reading/2")).is_err());
    }
}
