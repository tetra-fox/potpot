//! Pictures on a screen, placed by part or by plain value.

use crate::axis::Axis;
use crate::flat::{Color, Dashes, Flat};
use crate::{Point, stroke};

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

  /// Adds the region under a line through points.
  ///
  /// The region runs through `points` and down to the plot's foot, in `color`.
  pub fn fill(&self, flat: &mut Flat, points: &[Point], color: Color) {
    flat.area(points, self.max[1], color);
  }
}

/// A plot with an [`Axis`] across it and one up it.
///
/// A place in it is a pair of plain values, such as a frequency in hertz and a gain in
/// decibels, and each axis lays its value along the plot's width or height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chart {
  /// The part of the screen the chart is drawn in.
  pub plot: Plot,
  /// The axis across the plot.
  ///
  /// The first value of a place lies along it, from the left edge to the right.
  pub across: Axis,
  /// The axis up the plot.
  ///
  /// The second value of a place lies along it, from the foot to the top.
  pub up: Axis,
}

impl Chart {
  /// Returns the point of the panel at a pair of plain values.
  ///
  /// A value past either end of its axis lands on that end's edge.
  pub fn at(&self, [across, up]: [f32; 2]) -> Point {
    self.plot.at([self.across.turn(across), self.up.turn(up)])
  }

  /// Returns the points of values spread evenly.
  ///
  /// The first value is at the left edge and the last at the right, each as high as
  /// [`up`](Self::up) puts it. A single value is at the left edge. The values are evenly
  /// spaced whatever [`across`](Self::across) is.
  pub fn spread(&self, values: &[f32]) -> Vec<Point> {
    let last = values.len().saturating_sub(1).max(1) as f32;
    (values.iter().enumerate())
      .map(|(place, value)| self.plot.at([place as f32 / last, self.up.turn(*value)]))
      .collect()
  }

  /// Returns the points of a function of the plain value across.
  ///
  /// There are `count` points evenly spread from the left edge to the right. Each is as high
  /// as [`up`](Self::up) puts what `value` gives for the plain value of
  /// [`across`](Self::across) under it. A single point is at the left edge.
  pub fn sampled(&self, count: usize, mut value: impl FnMut(f32) -> f32) -> Vec<Point> {
    let last = count.saturating_sub(1).max(1) as f32;
    (0..count)
      .map(|place| {
        let along = place as f32 / last;
        self
          .plot
          .at([along, self.up.turn(value(self.across.plain(along)))])
      })
      .collect()
  }

  /// Adds lines through the chart at plain values.
  ///
  /// A line at each of `across` runs from the foot to the top, and one at each of `up` from the
  /// left edge to the right, all in `color`. A value past either end of its axis gets no line,
  /// since [`at`](Self::at) would put it on the edge.
  pub fn lines(&self, flat: &mut Flat, across: &[f32], up: &[f32], color: Color) {
    for &value in across.iter().filter(|value| self.across.holds(**value)) {
      let x = self.across.turn(value);
      flat.line(self.plot.at([x, 0.0]), self.plot.at([x, 1.0]), 1.0, color);
    }
    for &value in up.iter().filter(|value| self.up.holds(**value)) {
      let y = self.up.turn(value);
      flat.line(self.plot.at([0.0, y]), self.plot.at([1.0, y]), 1.0, color);
    }
  }

  /// Adds the names of plain values beside their lines.
  ///
  /// A name of `across` stands just right of its line, over the foot. A name of `up` ends at
  /// the right edge, over its line. The names are lettering `height` tall in `color`. A value
  /// past either end of its axis gets no name, as it gets no line from [`lines`](Self::lines).
  pub fn names(
    &self,
    flat: &mut Flat,
    across: &[(f32, &str)],
    up: &[(f32, &str)],
    height: f32,
    color: Color,
  ) {
    for &(value, name) in across.iter().filter(|(value, _)| self.across.holds(*value)) {
      let [x, y] = self.plot.at([self.across.turn(value), 0.0]);
      flat.legend(name, [x + 4.0, y - (height + 4.0)], height, 1.0, color);
    }
    for &(value, name) in up.iter().filter(|(value, _)| self.up.holds(*value)) {
      let [x, y] = self.plot.at([1.0, self.up.turn(value)]);
      let left = x - 2.0 - stroke::width(name.chars().count(), height);
      flat.legend(name, [left, y - (height + 3.0)], height, 1.0, color);
    }
  }

  /// Adds a tint over a range of plain values across.
  ///
  /// The tint is a rectangle in `tint` from the foot to the top, between the two values of
  /// `range` in either order. Over it a line in `edge`, dashed as `dashes` says, runs from the
  /// foot to the top at each value. A value past either end of the axis gets no line, as it
  /// gets none from [`lines`](Self::lines), and the tint stops at that end.
  ///
  /// # Panics
  ///
  /// Panics if a value of `range` is on the axis and the length of a dash of `dashes` is not
  /// a finite number of at least zero.
  ///
  /// Panics if a value of `range` is on the axis and the gap of `dashes` is not a finite
  /// number above zero.
  pub fn range(&self, flat: &mut Flat, range: [f32; 2], tint: Color, dashes: Dashes, edge: Color) {
    let [from, to] = range.map(|value| self.across.turn(value));
    let (left, right) = (from.min(to), from.max(to));
    flat.rect(self.plot.at([left, 1.0]), self.plot.at([right, 0.0]), tint);
    for value in range.into_iter().filter(|value| self.across.holds(*value)) {
      let x = self.across.turn(value);
      let line = [self.plot.at([x, 0.0]), self.plot.at([x, 1.0])];
      flat.dashed(&line, 1.0, dashes, edge);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  const PLOT: Plot = Plot {
    min: [10.0, 20.0],
    max: [310.0, 120.0],
  };

  #[test]
  fn a_log_axis_puts_its_ends_on_the_corners_and_a_decade_in_a_third() {
    let chart = Chart {
      plot: PLOT,
      across: Axis::log([20.0, 20000.0]),
      up: Axis::linear([-12.0, 12.0]),
    };
    assert_eq!(chart.at([20.0, -12.0]), [10.0, 120.0]);
    assert_eq!(chart.at([20000.0, 12.0]), [310.0, 20.0]);
    let [x, y] = chart.at([200.0, 0.0]);
    assert!((x - 110.0).abs() < 1e-3, "{x}");
    assert!((y - 70.0).abs() < 1e-3, "{y}");
  }

  #[test]
  fn spread_values_run_edge_to_edge_and_one_sits_on_the_left() {
    let chart = Chart {
      plot: PLOT,
      across: Axis::linear([0.0, 1.0]),
      up: Axis::linear([0.0, 10.0]),
    };
    let points = chart.spread(&[0.0, 5.0, 10.0]);
    assert_eq!(points, [[10.0, 120.0], [160.0, 70.0], [310.0, 20.0]]);
    assert_eq!(chart.spread(&[10.0]), [[10.0, 20.0]]);
    assert!(chart.spread(&[]).is_empty());
  }

  #[test]
  fn sampled_points_ask_at_the_ends_and_the_geometric_middle() {
    let chart = Chart {
      plot: PLOT,
      across: Axis::log([20.0, 20000.0]),
      up: Axis::linear([0.0, 1.0]),
    };
    let mut asked = Vec::new();
    let points = chart.sampled(3, |hertz| {
      asked.push(hertz);
      0.5
    });
    assert_eq!([asked[0], asked[2]], [20.0, 20000.0]);
    let middle = (20.0_f32 * 20000.0).sqrt();
    assert!((asked[1] - middle).abs() < 0.01, "{}", asked[1]);
    assert_eq!(points, [[10.0, 70.0], [160.0, 70.0], [310.0, 70.0]]);
    assert_eq!(chart.sampled(1, |_| 1.0), [[10.0, 20.0]]);
  }

  #[test]
  fn lines_run_edge_to_edge_at_values_on_the_axes_only() {
    let chart = Chart {
      plot: PLOT,
      across: Axis::log([20.0, 20000.0]),
      up: Axis::linear([12.0, -12.0]),
    };
    let mut flat = Flat::default();
    chart.lines(&mut flat, &[10.0, 200.0, 30000.0], &[-6.0, 18.0], [1.0; 4]);
    let lines: Vec<[Point; 2]> = (flat.shapes().iter())
      .map(|shape| match *shape {
        crate::flat::Shape::Line { from, to, .. } => [from, to],
        other => panic!("a line was added, not {other:?}"),
      })
      .collect();
    let x = chart.at([200.0, 0.0])[0];
    let y = chart.at([20.0, -6.0])[1];
    assert_eq!(lines, [[[x, 120.0], [x, 20.0]], [[10.0, y], [310.0, y]]]);
  }

  #[test]
  fn a_range_tints_between_its_values_then_dashes_each_on_the_axis() {
    let chart = Chart {
      plot: PLOT,
      across: Axis::log([20.0, 20000.0]),
      up: Axis::linear([0.0, 1.0]),
    };
    let dashes = Dashes {
      length: 4.0,
      gap: 3.0,
    };
    let (tint, edge) = ([1.0, 0.6, 0.1, 0.2], [0.8, 0.5, 0.1, 1.0]);
    let drawn = |range: [f32; 2]| {
      let mut flat = Flat::default();
      chart.range(&mut flat, range, tint, dashes, edge);
      flat
    };
    // a rect between two places across, then a dashed line up at each of `lines`
    let expected = |[left, right]: [f32; 2], lines: &[f32]| {
      let mut flat = Flat::default();
      flat.rect([left, 20.0], [right, 120.0], tint);
      for &x in lines {
        flat.dashed(&[[x, 120.0], [x, 20.0]], 1.0, dashes, edge);
      }
      flat
    };
    let [low, high] = [200.0, 2000.0].map(|hertz| chart.at([hertz, 0.0])[0]);
    assert_eq!(drawn([200.0, 2000.0]), expected([low, high], &[low, high]));
    assert_eq!(drawn([2000.0, 200.0]), expected([low, high], &[high, low]));
    // the end past the axis has no line, and the tint stops at the axis's end
    assert_eq!(drawn([2000.0, 50000.0]), expected([high, 310.0], &[high]));
  }
}
