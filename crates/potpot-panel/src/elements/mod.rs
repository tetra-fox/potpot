//! The kinds of part a panel is made of.
//!
//! Each kind has a block of [`Panel`](crate::Panel) methods.

mod knob;
mod readout;

use std::sync::Arc;

use potpot::glam::{Mat4, Vec2};
use potpot::{Material, Mesh};

use crate::Panel;

impl<P> Panel<P> {
  /// Adds a mesh that goes in one place only, which never moves.
  ///
  /// The mesh's origin goes at `at`.
  pub fn put(&mut self, mesh: Mesh, at: impl Into<Vec2>, material: Material) {
    self.fixed.put(mesh, at.into(), material);
  }

  /// Adds a mesh that never moves, placed by a transform.
  ///
  /// The mesh is kept in an [`Arc`], so that one placed many times is made once.
  pub fn place(&mut self, mesh: &Arc<Mesh>, transform: Mat4, material: Material) {
    self.fixed.place(mesh, transform, material, None);
  }

  /// Adds lettering `tall` points high, centered on a point.
  pub fn letters(&mut self, text: &str, at: impl Into<Vec2>, tall: f32, material: Material) {
    self.fixed.letters(text, at.into(), tall, material);
  }
}
