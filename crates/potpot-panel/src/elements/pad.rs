//! Pads, whose puck turns two parameters at once.

use std::sync::Arc;

use potpot::glam::{Vec2, Vec3};
use potpot::parts::Pad;
use potpot_window::controls::interaction::{Control, Readout, Target};

use crate::elements::Glow;
use crate::frame::Frame;
use crate::{Panel, Parameter, Placed};

impl<P> Panel<P> {
  /// Adds a pad whose puck is dragged two ways.
  ///
  /// The pad's middle is at `at`. A drag to the right turns `across` and a drag up the panel
  /// turns `up`, which is the control's own parameter. The puck keeps to the pointer, and each
  /// parameter goes through its whole turn over its side of the room the puck has. For each
  /// frame, `glow` says how the puck is lit. The puck is [`Style::rubber`](crate::Style::rubber),
  /// on [`Style::surface`](crate::Style::surface) in a rim of
  /// [`Style::chrome`](crate::Style::chrome).
  ///
  /// # Panics
  ///
  /// Panics if `across` or `up` is not one of this panel's parameters.
  ///
  /// Panics if the puck leaves itself no room on the pad.
  pub fn pad(
    &mut self,
    across: Parameter,
    up: Parameter,
    at: impl Into<Vec2>,
    pad: Pad,
    mut glow: impl FnMut(&Frame<'_>) -> Glow + Send + 'static,
  ) -> Placed<'_, P> {
    let at = at.into();
    let readout = Readout::new(self.style.readout_room);
    let wired = Control::pad(
      self.place_of(across),
      self.place_of(up),
      pad.travel().into(),
      readout,
    );
    let control = self.push_control(wired);
    let style = self.style;
    let puck = Arc::new(pad.puck());
    let target = Some(Target::Control(control.place()));
    let sheet = self.sheet();
    sheet.fixed.put(pad.surface(), at, style.surface);
    sheet.fixed.put(pad.rim(), at, style.chrome);
    sheet.elements.push(Box::new(move |frame, drawn| {
      let moved = pad.transform(at.x, at.y, frame.value(across), frame.value(up));
      let Glow {
        color,
        level,
        thrown,
      } = glow(frame);
      let lit = style.rubber.lit(color, level, pad.puck.emission_radius());
      drawn.place(&puck, moved, lit, target);
      if thrown > 0.0 {
        let middle = moved.transform_point3(Vec3::ZERO);
        drawn
          .lamps
          .push(pad.puck.lamp(middle.x, middle.y, color, thrown));
      }
    }));
    Placed {
      panel: self,
      control,
      at,
    }
  }
}
