//! A panel's scenes over frames, and the skin that draws them.

use std::fmt;
use std::mem;
use std::sync::Arc;

use potpot::glam::Vec2;
use potpot::{Light, Place, Renderer, Scene};
use potpot_window::controls::Point;
use potpot_window::controls::flat::Flat;
use potpot_window::controls::interaction::Target;
use potpot_window::{Gpu, Skin, View, wgpu};

use crate::drawn::{Drawn, Spot};
use crate::elements::Bed;
use crate::frame::Frame;

/// A part of a panel that is drawn again for each frame.
pub(crate) type Element = Box<dyn FnMut(&Frame<'_>, &mut Drawn) + Send>;

/// A layer of a screen's picture, as a frame has it.
///
/// It adds the spots a press on what it draws is on.
pub(crate) type Layer = Box<dyn FnMut(&Frame<'_>, &mut Vec<Spot>) -> Arc<Flat> + Send>;

/// A screen's face and the layers of its picture.
pub(crate) struct Screen {
  /// The place of the screen's face among the scene's objects.
  pub(crate) face: usize,
  /// The layers of its picture, the first at the bottom.
  pub(crate) layers: Vec<Layer>,
}

/// A page's scene and the parts that move in it.
///
/// The objects and lamps that never move come first in the scene and are kept from frame to
/// frame. Each frame drops the ones after them, and the moving parts add theirs again as the
/// frame has them.
pub(crate) struct Page {
  pub(crate) scene: Scene,
  /// What a press on each of the scene's objects is on.
  pub(crate) targets: Vec<Option<Target>>,
  /// The count of objects that never move.
  pub(crate) fixed: usize,
  /// The count of lamps that never move.
  fixed_lamps: usize,
  /// The spots of the frame last laid out.
  spots: Vec<Spot>,
  beds: Vec<Bed>,
  elements: Vec<Element>,
  screens: Vec<Screen>,
}

impl Page {
  /// Creates the page of a scene.
  ///
  /// The scene holds the fixed objects and lamps alone.
  ///
  /// `targets` has an entry for each of those objects.
  pub(crate) fn new(
    scene: Scene,
    targets: Vec<Option<Target>>,
    beds: Vec<Bed>,
    elements: Vec<Element>,
    screens: Vec<Screen>,
  ) -> Self {
    Self {
      fixed: scene.objects.len(),
      fixed_lamps: scene.lamps.len(),
      scene,
      targets,
      spots: Vec::new(),
      beds,
      elements,
      screens,
    }
  }

  /// Lays out the scene as `frame` has it.
  ///
  /// The scene is under `light` unless a part changes it.
  ///
  /// The flat shapes of the moving parts go in `over`.
  fn frame(&mut self, frame: &Frame<'_>, light: Light, over: &mut Flat) {
    self.scene.objects.truncate(self.fixed);
    self.targets.truncate(self.fixed);
    self.scene.lamps.truncate(self.fixed_lamps);
    self.spots.clear();
    let mut drawn = Drawn {
      objects: mem::take(&mut self.scene.objects),
      targets: mem::take(&mut self.targets),
      lamps: mem::take(&mut self.scene.lamps),
      spots: mem::take(&mut self.spots),
      flat: mem::take(over),
      light,
    };
    for element in &mut self.elements {
      element(frame, &mut drawn);
    }
    for screen in &mut self.screens {
      let picture = (screen.layers.iter_mut())
        .map(|layer| layer(frame, &mut drawn.spots))
        .collect();
      drawn.objects[screen.face].picture = picture;
    }
    self.scene.objects = drawn.objects;
    self.targets = drawn.targets;
    self.scene.lamps = drawn.lamps;
    self.scene.light = drawn.light;
    self.spots = drawn.spots;
    *over = drawn.flat;
  }

  /// Returns the [`Target`] at a point as last laid out.
  ///
  /// The last spot that reaches the point has it, and then a key of a keybed. With neither,
  /// `pick` returns the object seen at the point, by its place in the scene.
  fn target_at(&self, at: Vec2, pick: impl FnOnce(Vec2) -> Option<usize>) -> Option<Target> {
    let spot = (self.spots.iter()).rfind(|spot| spot.at.distance(at) <= spot.reach);
    if let Some(spot) = spot {
      return Some(spot.target);
    }
    let lean = self.scene.lean;
    if let Some(key) = (self.beds.iter()).find_map(|bed| bed.target_at(at, lean)) {
      return Some(key);
    }
    self.targets[pick(at)?]
  }
}

/// A panel's pages and the parts that move on them.
pub struct Face {
  pages: Vec<Page>,
  /// The light over the panel.
  ///
  /// A part may change it for a frame.
  light: Light,
  /// The place of the page last laid out.
  shown: usize,
}

impl Face {
  /// Creates the face of a panel's pages under `light`.
  ///
  /// `shown` is the page shown first.
  pub(crate) fn new(pages: Vec<Page>, light: Light, shown: usize) -> Self {
    Self {
      pages,
      light,
      shown,
    }
  }

  /// Lays out the page `frame` shows, as it has it.
  ///
  /// The flat shapes of the moving parts go in `over`.
  pub(crate) fn frame(&mut self, frame: &Frame<'_>, over: &mut Flat) {
    self.shown = frame.page;
    self.pages[frame.page].frame(frame, self.light, over);
  }

  /// Returns the page last laid out.
  pub(crate) fn shown(&self) -> &Page {
    &self.pages[self.shown]
  }

  /// Returns the [`Target`] at a point of the page last laid out.
  ///
  /// The last spot that reaches the point has it, and then a key of a keybed. With neither,
  /// `pick` returns the object seen at the point, by its place in the page's scene.
  pub(crate) fn target_at(
    &self,
    at: Vec2,
    pick: impl FnOnce(Vec2) -> Option<usize>,
  ) -> Option<Target> {
    self.shown().target_at(at, pick)
  }
}

impl fmt::Debug for Face {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Face")
      .field("pages", &self.pages.len())
      .field("shown", &self.shown)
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
      feed: view.feed,
      held: view.held,
      arrow: view.arrow,
      page: view.page,
      notes: view.notes,
    };
    self.face.frame(&frame, over);
    let scene = &self.face.shown().scene;
    (self.renderer).prepare(gpu.device, gpu.queue, scene, view.pixels);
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
