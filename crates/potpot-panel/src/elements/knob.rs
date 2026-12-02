//! Knobs, which turn a parameter.

use std::sync::Arc;

use potpot::Mesh;
use potpot::glam::Vec2;
use potpot::parts::{self, Knob};
use potpot_window::controls::interaction::{Control, Readout, Target};

use crate::{Panel, Parameter, Placed};

impl<P> Panel<P> {
  /// Adds a knob that turns a parameter.
  ///
  /// The knob's middle is at `at`. It turns through [`Style::sweep`](crate::Style::sweep) over
  /// the parameter's whole turn, and its body and line take [`Style::knob`](crate::Style::knob).
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  pub fn knob(&mut self, parameter: Parameter, at: impl Into<Vec2>, knob: Knob) -> Placed<'_, P> {
    let at = at.into();
    let readout = Readout::new(self.style.readout_room);
    let control = self.push_control(Control::new(self.place_of(parameter), readout));
    let meshes = self.knob_meshes(knob);
    let (materials, sweep) = (self.style.knob, self.style.sweep);
    let target = Some(Target::Control(control.place()));
    self.sheet().elements.push(Box::new(move |frame, drawn| {
      let turn = frame.value(parameter);
      let transform = parts::knob_transform(at.x, at.y, turn, sweep);
      for (mesh, material) in meshes.iter().zip(materials) {
        drawn.place(mesh, transform, material, target);
      }
    }));
    Placed {
      panel: self,
      control,
      at,
    }
  }

  /// Returns the meshes of a knob's body and of its line.
  ///
  /// A knob alike with one made before has that one's meshes.
  fn knob_meshes(&mut self, knob: Knob) -> [Arc<Mesh>; 2] {
    if let Some((_, meshes)) = self.knobs.iter().find(|(made, _)| *made == knob) {
      return meshes.clone();
    }
    let meshes = [knob.body(), knob.line()].map(Arc::new);
    self.knobs.push((knob, meshes.clone()));
    meshes
  }
}
