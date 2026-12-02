//! Faders, whose cap slides along a slot.

use std::sync::Arc;

use potpot::Material;
use potpot::glam::Vec2;
use potpot::parts::{self, Fader};
use potpot_window::controls::interaction::{Control, Drag, Readout, Target};

use crate::{Panel, Parameter, Placed, SEAT};

impl<P> Panel<P> {
  /// Adds a fader that slides a parameter.
  ///
  /// The slot's middle is at `at`, and the cap slides `travel` points along it over the
  /// parameter's whole turn, from the bottom up. A drag moves the cap as far as the pointer goes
  /// along the slot. The slot is [`Style::slot`](crate::Style::slot) wide, and the cap and its
  /// stripe take [`Style::cap`](crate::Style::cap).
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  pub fn fader(
    &mut self,
    parameter: Parameter,
    at: impl Into<Vec2>,
    fader: Fader,
    travel: f32,
  ) -> Placed<'_, P> {
    let at = at.into();
    let mut control = Control::new(
      self.place_of(parameter),
      Readout::new(self.style.readout_room),
    );
    control.feel.drag = Drag::Along {
      way: [0.0, -1.0],
      turn: 1.0 / travel,
    };
    let control = self.push_control(control);
    let materials = self.style.cap;
    let slot = parts::fader_slot(travel, self.style.slot);
    let meshes = [fader.body(), fader.line()].map(Arc::new);
    let target = Some(Target::Control(control.place()));
    let sheet = self.sheet();
    sheet.fixed.put(slot, at, Material::matte(SEAT));
    sheet.elements.push(Box::new(move |frame, drawn| {
      let transform = parts::fader_transform(at.x, at.y, travel, frame.value(parameter));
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
}
