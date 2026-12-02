//! The view of a frame that a panel's parts read.

use potpot_window::controls::interaction::{Edit, Reading};

use crate::{ControlId, Parameter};

/// What a frame shows that can change between frames.
///
/// The panel's parts read it. It is the part of a [`View`](potpot_window::View) that needs no
/// graphics device.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame<'a> {
  /// The value of each parameter, in the panel's order.
  pub(crate) values: &'a [f32],
  /// The [`Reading`] of each control, in the panel's order.
  pub(crate) readings: &'a [Reading],
  /// The value being typed, if there is one.
  pub(crate) edit: Option<&'a Edit>,
}

impl<'a> Frame<'a> {
  /// Returns where a parameter stands in its whole turn.
  pub(crate) fn value(&self, parameter: Parameter) -> f32 {
    self.values[parameter.place()]
  }

  /// Returns what a control shows.
  pub(crate) fn reading(&self, control: ControlId) -> &'a Reading {
    &self.readings[control.place()]
  }

  /// Returns the value being typed into a control, if one is.
  pub(crate) fn typed(&self, control: ControlId) -> Option<&'a Edit> {
    self.edit.filter(|edit| edit.control == control.place())
  }
}
