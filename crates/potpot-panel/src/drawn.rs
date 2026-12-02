//! Objects on their way into a panel's scene.

use std::sync::Arc;

use potpot::glam::{Mat4, Vec2, Vec3};
use potpot::{Lamp, Light, Material, Mesh, Object, parts};
use potpot_window::controls::flat::Flat;
use potpot_window::controls::interaction::Target;

use crate::{BLACK, ControlId, SEAT};

/// Objects on their way into a panel's scene.
///
/// The spots a press is on go with them.
#[derive(Debug, Default)]
pub struct Drawn {
  pub(crate) objects: Vec<Object>,
  /// What a press on each of the objects is on.
  pub(crate) targets: Vec<Option<Target>>,
  pub(crate) lamps: Vec<Lamp>,
  /// The round places a press is on.
  ///
  /// A press on one is on its target whatever object is seen there.
  pub(crate) spots: Vec<Spot>,
  /// The flat shapes the window draws over the scene's picture.
  pub(crate) flat: Flat,
  /// The light over the panel.
  ///
  /// It starts each frame as [`Panel::light`](crate::Panel::light) has it.
  pub light: Light,
}

/// A round place on the panel that a press is on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spot {
  /// The spot's middle on the panel.
  pub(crate) at: Vec2,
  /// How far the spot reaches from its middle, in points.
  pub(crate) reach: f32,
  /// What a press on the spot is on.
  pub(crate) target: Target,
}

impl Drawn {
  /// Adds objects a part made itself, which no press is on.
  pub fn extend(&mut self, objects: impl IntoIterator<Item = Object>) {
    self.objects.extend(objects);
    self.targets.resize(self.objects.len(), None);
  }

  /// Adds a lamp that lights the panel around it.
  pub fn lamp(&mut self, lamp: Lamp) {
    self.lamps.push(lamp);
  }

  /// Adds a round place that a press is on.
  ///
  /// It reaches `reach` points out from `at`.
  ///
  /// A press on a spot is on `target` whatever object is seen there. Of two spots under the
  /// pointer, the one added last has the press.
  pub fn spot(&mut self, at: impl Into<Vec2>, reach: f32, target: Target) {
    let at = at.into();
    self.spots.push(Spot { at, reach, target });
  }

  /// Adds a mesh that is placed as often as wanted.
  pub(crate) fn place(
    &mut self,
    mesh: &Arc<Mesh>,
    transform: Mat4,
    material: Material,
    target: Option<Target>,
  ) {
    self.objects.push(Object {
      mesh: Arc::clone(mesh),
      transform,
      material,
      picture: Vec::new(),
    });
    self.targets.push(target);
  }

  /// Adds a mesh that goes in one place only.
  ///
  /// No press is on it.
  pub(crate) fn put(&mut self, mesh: Mesh, at: Vec2, material: Material) {
    let transform = Mat4::from_translation(at.extend(0.0));
    self.place(&Arc::new(mesh), transform, material, None);
  }

  /// Adds lettering `tall` points high, centered on a point.
  pub(crate) fn letters(&mut self, text: &str, at: Vec2, tall: f32, material: Material) {
    self.put(lettering(text, tall), at, material);
  }

  /// Adds the window a control's value is written in.
  ///
  /// The window is a frame around dark glass, which reaches `half` to each side of `middle`. A
  /// press on either is on the readout of `control`.
  pub(crate) fn readout(&mut self, middle: Vec2, half: Vec2, control: ControlId) {
    let (wide, tall) = (half.x * 2.0, half.y * 2.0);
    let target = Some(Target::Readout(control.place()));
    let on_panel = Mat4::from_translation(middle.extend(0.0));
    let frame = parts::frame(wide + 6.0, tall + 6.0, 3.0, 2.0, 3.0);
    self.place(&Arc::new(frame), on_panel, Material::glossy(BLACK), target);
    let glass = Mesh::cuboid(
      Vec3::new(-half.x, -half.y, 0.0),
      Vec3::new(half.x, half.y, 0.4),
    );
    let pane = Material::pane(Vec3::splat(0.01));
    self.place(&Arc::new(glass), on_panel, pane, target);
  }

  /// Adds a screw in a dark seat at each corner of a panel.
  ///
  /// The panel is `size` across and down, and the screws are `inset` from its edges. Each is
  /// turned its own way.
  pub(crate) fn screws(&mut self, size: Vec2, inset: f32, radius: f32) {
    let seat = Arc::new(parts::screw_seat(radius, 1.5));
    let screw = Arc::new(parts::screw(radius));
    for corner in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(Vec2::from) {
      let at = Vec2::splat(inset) + corner * (size - Vec2::splat(inset * 2.0));
      let on_panel = Mat4::from_translation(at.extend(0.0));
      self.place(&seat, on_panel, Material::matte(SEAT), None);
      let turned = on_panel * Mat4::from_rotation_z(at.x * 0.3 + at.y);
      self.place(&screw, turned, Material::chrome(Vec3::splat(0.8)), None);
    }
  }
}

/// Returns lettering `tall` points high.
///
/// It is centered on the origin.
pub(crate) fn lettering(text: &str, tall: f32) -> Mesh {
  // strokes wide enough to show when the lettering is small
  parts::legend(text, tall, (tall * 0.17).max(1.0))
}
