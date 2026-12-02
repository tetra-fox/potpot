//! The part of a screen its picture is drawn in.

use crate::Point;
use crate::flat::{Color, Flat};

/// The part of a screen its picture is drawn in.
///
/// A place in it is a part of the way across and a part of the way up, which is where two
/// parameters stand whose axes the plot is drawn along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
  /// The top left corner, in the panel's points.
  pub min: Point,
  /// The bottom right corner, in the panel's points.
  pub max: Point,
}

impl Plot {
  /// Returns the plot's width and height in points.
  pub fn size(&self) -> Point {
    [self.max[0] - self.min[0], self.max[1] - self.min[1]]
  }

  /// Returns the point of the panel at a place in the plot.
  ///
  /// The place is a part of the way across the plot and a part of the way up it.
  pub fn at(&self, [across, up]: [f32; 2]) -> Point {
    let [width, height] = self.size();
    [self.min[0] + across * width, self.max[1] - up * height]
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
