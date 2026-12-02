//! Controls with no look of their own, which the caller draws.

use std::fmt;

use potpot_window::controls::interaction::{Control, Drag, Readout};

use crate::{ControlId, Panel, Parameter};

impl<P> Panel<P> {
  /// Adds a control with nothing drawn for it.
  ///
  /// It turns `parameter`.
  ///
  /// A [`Drawn::spot`](crate::Drawn::spot) in a [`Panel::draw`] closure is where it is pressed.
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
