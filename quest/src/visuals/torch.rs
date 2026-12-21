//! Vintage brass & forest-green enamel flashlight modeled from the torch reference sheet:
//! fluted brass tailcap + D-ring bail loop, diamond-knurled antique brass grip barrel,
//! worn forest-green enamel mid-body sleeve, thin brass collar rings, sliding brass thumb
//! switch (animates forward when ON), flared stepped brass bezel, recessed chrome reflector
//! dish, and warm glowing filament bulb + lens.

use relic::prelude::*;
use slidepark::interact::kit::Parts;
use slidepark::interact::spec::Pose3;

use super::MeshMemo;
use crate::toolbelt::Toolbelt;

/// Materials for the vintage brass & enamel flashlight.
#[derive(Clone, Copy)]
pub struct TorchMaterials {
    /// Diamond-knurled antique brass (textured PBR).
    pub brass_knurl: StandardMaterial,
    /// Smooth weathered antique brass for bezel, collars, tailcap, D-ring, and switch.
    pub brass_trim: StandardMaterial,
    /// Worn forest-green enamel paint for the mid-body sleeve (textured PBR).
    pub enamel: StandardMaterial,
}

/// Pre-spawned nodes for one vintage flashlight inside a zone scene.
pub struct TorchNodes {
    brass_knurl: NodeId,
    brass_trim: NodeId,
    enamel_body: NodeId,
    switch_slider: NodeId,
    reflector: NodeId,
    bulb_lens: NodeId,
}

impl TorchNodes {
    /// Spawns all flashlight sub-meshes (hidden until updated) into `scene`.
    pub fn spawn(scene: &mut Scene, mats: TorchMaterials) -> Self {
        Self::spawn_shared(scene, &mut MeshMemo::default(), mats)
    }

    /// [`Self::spawn`], taking the geometry from `memo` when it was built there before, so that
    /// every zone scene shares one set of flashlight meshes.
    pub fn spawn_shared(scene: &mut Scene, memo: &mut MeshMemo, mats: TorchMaterials) -> Self {
        // 1. Knurled antique brass rear grip barrel (+0.024..+0.072 along Z).
        let mut knurl = Parts::new();
        knurl.rod(Vec3::Z * 0.024, Vec3::Z * 0.072, 0.0215, 18);
        let brass_knurl = add_hidden(
            scene,
            memo,
            || knurl.mesh(),
            mats.brass_knurl,
            "vr-torch-knurl",
        );

        // 2. Smooth weathered brass trim: fluted tailcap, D-ring bail, collar rings, switch plate,
        //    and flared stepped head bezel (-Z is forward).
        let mut trim = Parts::new();
        // Tailcap stepped rings & rear cap (+0.072..+0.098).
        trim.rod(Vec3::Z * 0.072, Vec3::Z * 0.096, 0.0225, 18)
            .ring(Vec3::Z * 0.076, Vec3::Z, 0.0228, 0.0022)
            .ring(Vec3::Z * 0.084, Vec3::Z, 0.0228, 0.0022)
            .ring(Vec3::Z * 0.094, Vec3::Z, 0.0222, 0.0024)
            // Tailcap bail bracket + brass D-ring loop.
            .cuboid(
                Vec3::new(0.018, 0.008, 0.008),
                Vec3::new(0.0, 0.0, 0.099),
                Quat::IDENTITY,
            )
            .ring(Vec3::new(0.0, -0.008, 0.112), Vec3::Y, 0.014, 0.0022)
            // Brass collar rings framing the enamel sleeve.
            .ring(Vec3::Z * 0.023, Vec3::Z, 0.0222, 0.0025)
            .ring(Vec3::Z * -0.044, Vec3::Z, 0.0228, 0.0028)
            // Switch mounting plate on top (+Y) of the enamel sleeve.
            .cuboid(
                Vec3::new(0.013, 0.005, 0.036),
                Vec3::new(0.0, 0.022, -0.012),
                Quat::IDENTITY,
            )
            // Flared stepped brass head bezel (-0.044..-0.104).
            .cone(Vec3::Z * -0.044, Vec3::Z * -0.064, 0.0225, 0.0305, 20)
            .cone(Vec3::Z * -0.064, Vec3::Z * -0.096, 0.0305, 0.0355, 20)
            .ring(Vec3::Z * -0.064, Vec3::Z, 0.0312, 0.0026)
            .ring(Vec3::Z * -0.096, Vec3::Z, 0.0358, 0.0032)
            .ring(Vec3::Z * -0.102, Vec3::Z, 0.0352, 0.0026);
        let brass_trim = add_hidden(
            scene,
            memo,
            || trim.mesh(),
            mats.brass_trim,
            "vr-torch-trim",
        );

        // 3. Dark forest-green enamel mid-body sleeve (-0.044..+0.023).
        let mut enamel = Parts::new();
        enamel.rod(Vec3::Z * 0.023, Vec3::Z * -0.044, 0.0212, 18);
        let enamel_body = add_hidden(
            scene,
            memo,
            || enamel.mesh(),
            mats.enamel,
            "vr-torch-enamel",
        );

        // 4. Sliding brass thumb switch (offset dynamically along -Z when ON).
        let mut slider = Parts::new();
        slider
            .cuboid(
                Vec3::new(0.009, 0.006, 0.016),
                Vec3::new(0.0, 0.0265, -0.006),
                Quat::IDENTITY,
            )
            .cuboid(
                Vec3::new(0.0095, 0.0035, 0.005),
                Vec3::new(0.0, 0.0295, -0.002),
                Quat::IDENTITY,
            );
        let switch_slider = add_hidden(
            scene,
            memo,
            || slider.mesh(),
            mats.brass_trim,
            "vr-torch-switch",
        );

        // 5. Recessed polished chrome reflector dish inside the flared head.
        let mut dish = Parts::new();
        dish.cone(Vec3::Z * -0.058, Vec3::Z * -0.098, 0.010, 0.0315, 20);
        let chrome = StandardMaterial::from_hex(0xdce2e6)
            .with_roughness(0.12)
            .with_metallic(0.95);
        let reflector = add_hidden(scene, memo, || dish.mesh(), chrome, "vr-torch-reflector");

        // 6. Warm incandescent filament bulb + front lens disc.
        let mut bulb = Parts::new();
        bulb.cone(Vec3::Z * -0.062, Vec3::Z * -0.076, 0.004, 0.0085, 12)
            .cone(Vec3::Z * -0.076, Vec3::Z * -0.084, 0.0085, 0.003, 12)
            .rod(Vec3::Z * -0.098, Vec3::Z * -0.100, 0.0305, 18);
        let bulb_mat = StandardMaterial::emissive_hex(0xffe19c, 0.0)
            .with_roughness(0.18)
            .with_metallic(0.0);
        let bulb_lens = add_hidden(scene, memo, || bulb.mesh(), bulb_mat, "vr-torch-lens");

        Self {
            brass_knurl,
            brass_trim,
            enamel_body,
            switch_slider,
            reflector,
            bulb_lens,
        }
    }

    /// Updates all flashlight sub-meshes, thumb-switch slide position, and bulb glow (zero allocs).
    pub fn update(&self, scene: &mut Scene, toolbelt: &Toolbelt, walking: bool) {
        for node in [
            self.brass_knurl,
            self.brass_trim,
            self.enamel_body,
            self.switch_slider,
            self.reflector,
            self.bulb_lens,
        ] {
            scene.set_visible(node, walking);
        }
        if !walking {
            return;
        }
        let Pose3 { position, rotation } = toolbelt.pose();
        for node in [
            self.brass_knurl,
            self.brass_trim,
            self.enamel_body,
            self.reflector,
            self.bulb_lens,
        ] {
            if let Some(t) = scene.transform_mut(node) {
                t.position = position;
                t.rotation = rotation;
            }
        }
        // Slide the brass thumb switch forward along -Z when the beam is ON.
        let slide = if toolbelt.is_on() { -0.011 } else { 0.0 };
        if let Some(t) = scene.transform_mut(self.switch_slider) {
            t.position = position + rotation * (Vec3::Z * slide);
            t.rotation = rotation;
        }
        if let Some(m) = scene.material_mut(self.bulb_lens) {
            m.emissive = if toolbelt.is_on() { 11.0 } else { 0.0 };
        }
    }
}

fn add_hidden(
    scene: &mut Scene,
    memo: &mut MeshMemo,
    mesh: impl FnOnce() -> MeshData,
    mat: StandardMaterial,
    name: &str,
) -> NodeId {
    let geometry = memo.geometry(name, mesh);
    let node = scene.add(
        Mesh::new(geometry, mat)
            .with_name(name)
            .with_cast_shadow(false)
            .with_reflect_in_mirrors(false),
    );
    scene.set_visible(node, false);
    node
}
