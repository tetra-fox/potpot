//! The view of a frame that a panel's parts read.

use potpot_window::controls::interaction::{Edit, Reading};

use crate::{ControlId, Parameter};

/// What a frame shows that can change between frames.
///
/// The panel's parts read it. It is the part of a [`View`](potpot_window::View) that needs no
/// graphics device.
#[derive(Clone, Copy, Debug)]
pub struct Frame<'a> {
  /// The value of each parameter, in the panel's order.
  pub(crate) values: &'a [f32],
  /// The [`Reading`] of each control, in the panel's order.
  pub(crate) readings: &'a [Reading],
  /// The value being typed, if there is one.
  pub(crate) edit: Option<&'a Edit>,
  /// The number in each slot of the [`Feed`](potpot_window::Feed).
  pub(crate) feed: &'a [f32],
  /// The place of the control held down by the left button, if any.
  pub(crate) held: Option<usize>,
}

impl<'a> Frame<'a> {
  /// Returns where a parameter stands in its whole turn.
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of the panel's.
  pub fn value(&self, parameter: Parameter) -> f32 {
    self.values[parameter.place()]
  }

  /// Returns the number in each slot of the feed, in the order of the slots.
  pub fn feed(&self) -> &'a [f32] {
    self.feed
  }

  /// Returns whether the left button holds a control down.
  pub fn held(&self, control: ControlId) -> bool {
    self.held == Some(control.place())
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
