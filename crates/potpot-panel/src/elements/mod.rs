//! The kinds of part a panel is made of.
//!
//! Each kind has a block of [`Panel`](crate::Panel) methods.

mod choice;
mod control;
mod dot;
mod fader;
mod keybed;
mod knob;
mod meter;
mod pad;
mod press;
mod readout;
mod screen;

use std::sync::Arc;

use potpot::glam::{Mat4, Vec2};
use potpot::{Material, Mesh};

pub use crate::elements::control::Wired;
pub use crate::elements::dot::Dot;
pub(crate) use crate::elements::keybed::Bed;
pub use crate::elements::press::Glow;
pub(crate) use crate::elements::screen::Mounted;
use crate::frame::Frame;
use crate::{Drawn, Panel};

impl<P> Panel<P> {
  /// Adds a mesh that goes in one place only, which never moves.
  ///
  /// The mesh's origin goes at `at`.
  pub fn put(&mut self, mesh: Mesh, at: impl Into<Vec2>, material: Material) {
    self.sheet().fixed.put(mesh, at.into(), material);
  }

  /// Adds a mesh that never moves, placed by a transform.
  ///
  /// The mesh is kept in an [`Arc`], so that one placed many times is made once.
  pub fn place(&mut self, mesh: &Arc<Mesh>, transform: Mat4, material: Material) {
    self.sheet().fixed.place(mesh, transform, material, None);
  }

  /// Adds lettering `tall` points high, centered on a point.
  pub fn letters(&mut self, text: &str, at: impl Into<Vec2>, tall: f32, material: Material) {
    self.sheet().fixed.letters(text, at.into(), tall, material);
  }

  /// Adds a screw in a dark seat at each corner of the panel.
  ///
  /// The screws are `inset` points from the panel's edges, and `radius` points in radius.
  pub fn screws(&mut self, inset: f32, radius: f32) {
    let size = Vec2::from(self.settings.size);
    self.sheet().fixed.screws(size, inset, radius);
  }

  /// Adds the caller's own drawing.
  ///
  /// It is done again for each frame. `draw` adds to the [`Drawn`] what the [`Frame`] has it
  /// show. Its objects and spots come after those of the parts added before it.
  pub fn draw(&mut self, draw: impl FnMut(&Frame<'_>, &mut Drawn) + Send + 'static) {
    self.sheet().elements.push(Box::new(draw));
  }
}
