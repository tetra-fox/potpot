//! The view of a frame that a panel's parts read.

use potpot_window::Pressed;
use potpot_window::controls::interaction::{Edit, Reading, Target};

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
  /// The numbers in each [`Feed`](potpot_window::Feed) slot.
  pub(crate) feed: &'a [f32],
  /// The place of the control the left button holds down.
  pub(crate) held: Option<usize>,
  /// The arrow the left button holds down.
  ///
  /// It is a [`Target::Decrement`] or a [`Target::Increment`].
  pub(crate) arrow: Option<Target>,
  /// The place of the page shown among the panel's pages.
  pub(crate) page: usize,
  /// The notes whose keys are down.
  pub(crate) notes: Pressed,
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

  /// Returns the numbers in the feed's slots.
  ///
  /// They are in the order of the slots.
  pub fn feed(&self) -> &'a [f32] {
    self.feed
  }

  /// Returns whether the left button holds a control down.
  pub fn held(&self, control: ControlId) -> bool {
    self.held == Some(control.place())
  }

  /// Returns whether the left button holds an arrow down.
  pub(crate) fn arrow_held(&self, arrow: Target) -> bool {
    self.arrow == Some(arrow)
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
