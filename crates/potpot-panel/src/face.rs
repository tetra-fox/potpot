//! A panel's scene over frames, and the skin that draws it.

use std::fmt;
use std::mem;

use potpot::glam::Vec2;
use potpot::{Place, Renderer, Scene};
use potpot_window::controls::Point;
use potpot_window::controls::flat::Flat;
use potpot_window::controls::interaction::Target;
use potpot_window::{Gpu, Skin, View, wgpu};

use crate::drawn::Drawn;
use crate::frame::Frame;

/// A part of a panel that is drawn again for each frame.
pub(crate) type Element = Box<dyn FnMut(&Frame<'_>, &mut Drawn) + Send>;

/// A panel's scene and the parts that move in it.
///
/// The objects that never move come first in the scene and are kept from frame to frame. Each
/// frame drops the objects after them, and the moving parts add theirs again as the frame has
/// them.
pub struct Face {
  pub(crate) scene: Scene,
  /// What a press on each of the scene's objects is on.
  pub(crate) targets: Vec<Option<Target>>,
  /// The count of objects that never move.
  pub(crate) fixed: usize,
  elements: Vec<Element>,
}

impl Face {
  /// Creates the face of a scene of the fixed objects alone.
  ///
  /// `targets` has an entry for each of those objects.
  pub(crate) fn new(scene: Scene, targets: Vec<Option<Target>>, elements: Vec<Element>) -> Self {
    Self {
      fixed: scene.objects.len(),
      scene,
      targets,
      elements,
    }
  }

  /// Lays out the scene as `frame` has it.
  ///
  /// The flat shapes of the moving parts go in `over`.
  pub(crate) fn frame(&mut self, frame: &Frame<'_>, over: &mut Flat) {
    self.scene.objects.truncate(self.fixed);
    self.targets.truncate(self.fixed);
    let mut drawn = Drawn {
      objects: mem::take(&mut self.scene.objects),
      targets: mem::take(&mut self.targets),
      flat: mem::take(over),
    };
    for element in &mut self.elements {
      element(frame, &mut drawn);
    }
    self.scene.objects = drawn.objects;
    self.targets = drawn.targets;
    *over = drawn.flat;
  }

  /// Returns the [`Target`] at a point as last laid out.
  ///
  /// `pick` returns the object seen at a point, by its place in the scene.
  pub(crate) fn target_at(
    &self,
    at: Vec2,
    pick: impl FnOnce(Vec2) -> Option<usize>,
  ) -> Option<Target> {
    self.targets[pick(at)?]
  }
}

impl fmt::Debug for Face {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Face")
      .field("objects", &self.scene.objects.len())
      .field("fixed", &self.fixed)
      .field("elements", &self.elements.len())
      .finish_non_exhaustive()
  }
}

/// The skin that draws a panel's [`Face`] as a lit scene.
pub struct Lit {
  /// The renderer, which also finds the pointer on the scene.
  renderer: Renderer,
  face: Face,
}

impl Lit {
  /// Creates the skin of a face, drawn with `gpu`.
  pub fn new(gpu: &Gpu<'_>, face: Face) -> Self {
    Self {
      renderer: Renderer::new(gpu.device, gpu.format),
      face,
    }
  }
}

impl fmt::Debug for Lit {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Lit")
      .field("face", &self.face)
      .finish_non_exhaustive()
  }
}

impl Skin for Lit {
  fn prepare(&mut self, gpu: &Gpu, view: &View, over: &mut Flat) {
    let frame = Frame {
      values: view.values,
      readings: view.controls,
      edit: view.edit,
    };
    self.face.frame(&frame, over);
    (self.renderer).prepare(gpu.device, gpu.queue, &self.face.scene, view.pixels);
  }

  fn draw(&self, encoder: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, place: [u32; 4]) {
    let [x, y, width, height] = place.map(|side| side as f32);
    let on = Place {
      x,
      y,
      width,
      height,
    };
    self.renderer.render(encoder, target, on, place);
  }

  fn changed(&self) -> Option<&[[u32; 4]]> {
    self.renderer.changed()
  }

  fn settled(&self) -> bool {
    self.renderer.settled()
  }

  fn target_at(&self, at: Point) -> Option<Target> {
    self.face.target_at(at.into(), |at| self.renderer.pick(at))
  }
}
