//! The part of a screen its picture is drawn in.

use potpot::glam::Vec2;
use potpot::parts::Screen;
use potpot_window::controls::Point;
use potpot_window::controls::flat::{Color, Flat};

/// The part of a screen its picture is drawn in.
///
/// A place in it is a part of the way across and a part of the way up, which is where two
/// parameters stand whose axes the plot is drawn along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
  /// The top left corner, in the panel's points.
  pub min: Vec2,
  /// The bottom right corner, in the panel's points.
  pub max: Vec2,
}

impl Plot {
  /// Creates the plot of a screen whose middle is at `middle`.
  ///
  /// It is `inset` points in from the edges of the screen's face.
  pub fn of(screen: &Screen, middle: impl Into<Vec2>, inset: f32) -> Self {
    let middle = middle.into();
    let half = Vec2::new(screen.width, screen.length) / 2.0 - Vec2::splat(inset);
    Self {
      min: middle - half,
      max: middle + half,
    }
  }

  /// Returns the plot's width and height in points.
  pub fn size(&self) -> Vec2 {
    self.max - self.min
  }

  /// Returns the point of the panel at a place in the plot.
  ///
  /// The place is a part of the way across the plot and a part of the way up it.
  pub fn at(&self, [across, up]: [f32; 2]) -> Point {
    let size = self.size();
    [self.min.x + across * size.x, self.max.y - up * size.y]
  }

  /// Adds lines that divide the plot into columns and rows.
  ///
  /// The lines are `color`. There are `across` columns and `up` rows.
  pub fn divide(&self, flat: &mut Flat, across: u8, up: u8, color: Color) {
    for column in 0..=across {
      let x = f32::from(column) / f32::from(across);
      flat.line(self.at([x, 0.0]), self.at([x, 1.0]), 1.0, color);
    }
    for row in 0..=up {
      let y = f32::from(row) / f32::from(up);
      flat.line(self.at([0.0, y]), self.at([1.0, y]), 1.0, color);
    }
  }
}
