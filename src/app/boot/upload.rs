//! Moving the textures of a scene to the GPU as soon as the scene is built, so that the pixels of
//! one scene at a time are in main memory.
//!
//! The park's textures come to three gigabytes, and a page has four for everything. A texture is
//! on the GPU anyway before it is drawn, so its copy there is made the only one: the renderer
//! keeps it for good, and the scene and the [`Builder`]'s caches let go of the pixels. A ride that is
//! seen through an opening keeps its own, and so does the room behind the last door: what films
//! them there has a renderer of its own. That holds from the first lap on: the page loads the whole park once, before
//! anybody has come as far as that door.
//!
//! Nothing can upload such a texture again, so losing the GPU device means loading the park again:
//! [`Device`] tells.

use std::cell::Cell;
use std::rc::Rc;

use relic::prelude::{EmbeddedViewport, WarmBudget};
use relic::wgpu;

use crate::links::LINKS;
use crate::world::{Builder, Part};

/// Textures uploaded per loading frame.
const TEXTURES_PER_FRAME: usize = 8;

/// The scenes that building some parts gave new textures to, on their way to the GPU.
#[derive(Debug)]
pub struct Upload {
    left: Vec<Part>,
}

impl Upload {
    /// The upload that follows the building of `parts`: a ride also adds to the rooms it joins.
    ///
    /// `parts` must be all that were built since the last one, because the end of it makes the
    /// [`Builder`] forget every texture that is not on the GPU.
    pub fn after(parts: impl IntoIterator<Item = Part>) -> Self {
        let mut left = Vec::new();
        for part in parts {
            left.push(part);
            if let Part::Link(index) = part {
                let link = &LINKS[index];
                left.extend([Part::Zone(link.from), Part::Zone(link.to)]);
            }
        }
        Self { left }
    }

    /// Whether everything is on the GPU.
    pub fn is_done(&self) -> bool {
        self.left.is_empty()
    }

    /// Uploads the next few textures to `viewport`, which draws the game. A scene that has all of
    /// its own there lets go of their pixels, and after the last one so does `builder`.
    pub fn step(
        &mut self,
        builder: &mut Builder,
        viewport: &mut EmbeddedViewport,
        (device, queue): (&wgpu::Device, &wgpu::Queue),
    ) {
        let Some(&part) = self.left.last() else {
            return;
        };
        let budget = WarmBudget {
            max_textures: TEXTURES_PER_FRAME,
            max_meshes: 0,
            max_pipelines: 0,
        };
        let filmed = builder.is_filmed(part);
        if let Some(scene) = builder.scene_mut(part) {
            let progress = viewport.warm_scene(device, queue, scene, budget);
            if progress.uploaded_textures >= TEXTURES_PER_FRAME {
                return;
            }
            if !filmed {
                viewport.renderer_mut().keep_textures(scene);
            }
        }
        self.left.pop();
        if self.is_done() {
            builder.release_textures(|texture| viewport.renderer_mut().keep_texture(texture));
        }
    }
}

/// Which GPU device the game draws on, counted: the compositor's hook counts one more whenever it
/// lets go of a device and of all that was on it.
#[derive(Clone, Debug, Default)]
pub struct Device(Rc<Cell<u32>>);

impl Device {
    /// Another device from now on.
    pub fn changed(&self) {
        self.0.set(self.0.get().wrapping_add(1));
    }

    /// The one in use now.
    pub fn now(&self) -> u32 {
        self.0.get()
    }
}
