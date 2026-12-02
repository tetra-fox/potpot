//! Dots on a screen's picture that a press drags.

use potpot::glam::Vec2;
use potpot_window::controls::Point;
use potpot_window::controls::flat::{Color, Flat};
use potpot_window::controls::interaction::Target;

use crate::drawn::Spot;
use crate::elements::screen::cached;
use crate::face::Layer;
use crate::frame::Frame;
use crate::{ControlId, Panel, ScreenId};

/// A dot on a screen's picture that a press is on.
///
/// It is a disc of [`color`](Dot::color). Unless it is [`filled`](Dot::filled), its inner half
/// is the same color at a tenth of the brightness, which leaves a ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dot {
  /// The dot's middle on the panel.
  pub at: Point,
  /// How far the dot reaches from its middle, in points.
  pub reach: f32,
  /// The color of the dot's ring.
  pub color: Color,
  /// Whether the dot is filled in, with no ring.
  pub filled: bool,
}

impl Dot {
  /// Returns the dot drawn alone.
  fn draw(&self) -> Flat {
    let Self {
      at,
      reach,
      color,
      filled,
    } = *self;
    let mut flat = Flat::default();
    flat.line(at, at, reach * 2.0, color);
    if !filled {
      let [red, green, blue, cover] = color;
      let dark = [red * 0.1, green * 0.1, blue * 0.1, cover];
      flat.line(at, at, reach, dark);
    }
    flat
  }
}

impl<P> Panel<P> {
  /// Adds a dot over a screen's picture that turns a control.
  ///
  /// For each frame, `dot` returns the [`Dot`] as the frame has it. The dot goes over the
  /// layers added to `screen` before it, and a press within its reach is on `control`. The dot
  /// is drawn again only when it differs from the one last drawn.
  ///
  /// The dot is pressed ahead of the spots of [`Panel::draw`] closures where the two overlap.
  ///
  /// # Panics
  ///
  /// Panics if `screen` is not one of this panel's.
  ///
  /// Panics if `control` is not one of this panel's.
  pub fn dot(
    &mut self,
    screen: ScreenId,
    control: ControlId,
    mut dot: impl FnMut(&Frame<'_>) -> Dot + Send + 'static,
  ) {
    assert!(
      control.place() < self.controls.len(),
      "the control is one of this panel's"
    );
    let target = Target::Control(control.place());
    let mut drawn = cached(Dot::draw);
    let layer: Layer = Box::new(move |frame, spots| {
      let dot = dot(frame);
      let (at, reach) = (Vec2::from(dot.at), dot.reach);
      spots.push(Spot { at, reach, target });
      drawn(dot)
    });
    self.mounted(screen).layers.push(layer);
  }
}
