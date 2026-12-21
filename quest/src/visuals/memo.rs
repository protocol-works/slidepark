//! [`MeshMemo`]: the geometry of the VR overlay meshes, built once and shared by every scene.

use std::collections::HashMap;

use relic::prelude::*;

/// Geometry of the pre-spawned VR overlay meshes (gloves, flashlight), by node name. Built the
/// first time a node of that name is spawned and shared (reference counted) by every zone scene
/// it is spawned into afterwards, so a streamed-in zone gets its overlays without lofting a
/// single ring on the game thread.
#[derive(Default)]
pub struct MeshMemo(HashMap<String, Geometry>);

impl MeshMemo {
    /// The geometry of the node `name`, built by `build` the first time it is asked for.
    pub fn geometry(&mut self, name: &str, build: impl FnOnce() -> MeshData) -> Geometry {
        if let Some(geometry) = self.0.get(name) {
            return geometry.clone();
        }
        let geometry = Geometry::custom(build());
        self.0.insert(name.to_owned(), geometry.clone());
        geometry
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_each_name_once() {
        let mut memo = MeshMemo::default();
        let mut builds = 0;
        let mut build = || {
            builds += 1;
            CylinderGeometry::new(0.1, 0.1, 0.2, 8).to_mesh_data()
        };
        let first = memo.geometry("a", &mut build);
        let again = memo.geometry("a", &mut build);
        memo.geometry("b", &mut build);
        assert_eq!(builds, 2);
        let (Geometry::Custom(first), Geometry::Custom(again)) = (first, again) else {
            panic!("custom geometry expected");
        };
        assert!(std::sync::Arc::ptr_eq(&first, &again));
    }
}
