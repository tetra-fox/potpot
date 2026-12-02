//! Controls with no look of their own, which the caller draws.

use std::fmt;

use potpot::glam::Vec2;
use potpot_window::controls::interaction::{Control, Drag, Readout};

use crate::{ControlId, Panel, Parameter};

impl<P> Panel<P> {
  /// Adds a control with nothing drawn for it.
  ///
  /// It turns `parameter`.
  ///
  /// A [`Panel::dot`] on a screen, or a [`Drawn::spot`](crate::Drawn::spot) in a [`Panel::draw`]
  /// closure, is where it is pressed.
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  pub fn control(&mut self, parameter: Parameter) -> Wired<'_, P> {
    let readout = Readout::new(self.style.readout_room);
    let control = self.push_control(Control::new(self.place_of(parameter), readout));
    Wired {
      panel: self,
      control,
    }
  }

  /// Adds a bare control dragged both ways.
  ///
  /// Nothing is drawn for it. A drag to the right turns `across` and a drag up the panel turns
  /// `up`, which is the control's own parameter. Each parameter goes through its whole turn over
  /// its side of `room`, the width and height in points of the room the drawn control moves in.
  /// So a dot drawn where the two parameters put it in that room keeps to the pointer.
  ///
  /// A [`Panel::dot`] on a screen, or a [`Drawn::spot`](crate::Drawn::spot) in a [`Panel::draw`]
  /// closure, is where it is pressed.
  ///
  /// # Panics
  ///
  /// Panics if `across` or `up` is not one of this panel's parameters.
  ///
  /// Panics if a side of `room` is not a finite number of points above zero.
  pub fn control_pad(
    &mut self,
    across: Parameter,
    up: Parameter,
    room: impl Into<Vec2>,
  ) -> Wired<'_, P> {
    let readout = Readout::new(self.style.readout_room);
    let wired = Control::pad(
      self.place_of(across),
      self.place_of(up),
      room.into().into(),
      readout,
    );
    let control = self.push_control(wired);
    Wired {
      panel: self,
      control,
    }
  }
}

/// A control just added to a panel with nothing drawn for it.
///
/// It takes the way it is dragged and the parameter its wheel turns.
pub struct Wired<'a, P> {
  panel: &'a mut Panel<P>,
  control: ControlId,
}

impl<P> Wired<'_, P> {
  /// Sets the way a drag turns the control.
  ///
  /// On a control from [`Panel::control_pad`] it sets only the drag that turns `up`. It
  /// replaces the one that keeps the drawn control to the pointer, and a drag across still
  /// turns `across` as before.
  pub fn drag(self, drag: Drag) -> Self {
    self.panel.controls[self.control.place()].feel.drag = drag;
    self
  }

  /// Sets the parameter the wheel turns over the control.
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  pub fn wheel(self, parameter: Parameter) -> Self {
    let place = self.panel.place_of(parameter);
    self.panel.controls[self.control.place()].wheel = Some(place);
    self
  }

  /// Returns the control.
  pub fn id(self) -> ControlId {
    self.control
  }
}

impl<P> fmt::Debug for Wired<'_, P> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Wired")
      .field("control", &self.control)
      .finish_non_exhaustive()
  }
}
