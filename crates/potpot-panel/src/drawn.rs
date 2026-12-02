//! Objects on their way into a panel's scene.

use std::sync::Arc;

use potpot::glam::{Mat4, Vec2, Vec3};
use potpot::{Material, Mesh, Object, parts};
use potpot_window::controls::flat::Flat;
use potpot_window::controls::interaction::Target;

use crate::{BLACK, ControlId};

/// Objects on their way into a panel's scene.
///
/// The flat shapes over the scene's picture go with them.
#[derive(Debug, Default)]
pub(crate) struct Drawn {
  pub(crate) objects: Vec<Object>,
  /// What a press on each of the objects is on.
  pub(crate) targets: Vec<Option<Target>>,
  /// The flat shapes the window draws over the scene's picture.
  pub(crate) flat: Flat,
}

impl Drawn {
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
    // strokes wide enough to show when the lettering is small
    let mesh = parts::legend(text, tall, (tall * 0.17).max(1.0));
    self.put(mesh, at, material);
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
}
