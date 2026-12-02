//! Switches, buttons and the keys that show a page.

use std::sync::Arc;

use potpot::Material;
use potpot::glam::{Mat4, Vec2, Vec3};
use potpot::parts::{Button, PushSwitch};
use potpot_window::controls::interaction::{Control, Push, Readout, Target, Touch};

use crate::drawn::lettering;
use crate::frame::Frame;
use crate::{Panel, Parameter, Placed, SEAT};

/// The light a part gives off in a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
  /// The color of the light.
  pub color: Vec3,
  /// How brightly the part is lit, from zero to one.
  pub level: f32,
  /// How brightly it lights the panel, from zero to one.
  ///
  /// At zero it lights nothing around it.
  pub thrown: f32,
}

impl Default for Glow {
  /// Returns a glow of no light.
  fn default() -> Self {
    Self {
      color: Vec3::ZERO,
      level: 0.0,
      thrown: 0.0,
    }
  }
}

impl<P> Panel<P> {
  /// Adds a switch that is pressed in a collar.
  ///
  /// The switch's middle is at `at`. Its parameter is on at the end of its turn and off at the
  /// start, and `push` says how a press turns it. It is most of the way in while a latching one
  /// is on, and all the way while it is held. For each frame, `glow` says how its plunger is
  /// lit. The plunger is [`Style::rubber`](crate::Style::rubber) and the collar
  /// [`Style::chrome`](crate::Style::chrome).
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  pub fn switch(
    &mut self,
    parameter: Parameter,
    at: impl Into<Vec2>,
    switch: PushSwitch,
    push: Push,
    glow: impl FnMut(&Frame<'_>) -> Glow + Send + 'static,
  ) -> Placed<'_, P> {
    let at = at.into();
    let chrome = self.style.chrome;
    self.sheet().fixed.put(switch.collar(), at, chrome);
    let sunk = move |depth| switch.transform(at.x, at.y, depth);
    self.pressed(parameter, at, switch.plunger, sunk, push, glow)
  }

  /// Adds a button that is pressed in a dark seat.
  ///
  /// The button's middle is at `at`. Its parameter is on at the end of its turn and off at the
  /// start, and `push` says how a press turns it. It is most of the way in while a latching one
  /// is on, and all the way while it is held. For each frame, `glow` says how it is lit. It is
  /// [`Style::rubber`](crate::Style::rubber), in a seat [`Style::gap`](crate::Style::gap) wider
  /// than it.
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  pub fn button(
    &mut self,
    parameter: Parameter,
    at: impl Into<Vec2>,
    button: Button,
    push: Push,
    glow: impl FnMut(&Frame<'_>) -> Glow + Send + 'static,
  ) -> Placed<'_, P> {
    let at = at.into();
    let seat = button.seat(self.style.gap);
    self.sheet().fixed.put(seat, at, Material::matte(SEAT));
    let sunk = move |depth| button.transform(at.x, at.y, depth);
    self.pressed(parameter, at, button, sunk, push, glow)
  }

  /// Adds a key that shows another page.
  ///
  /// The key's middle is at `at`, and `name` is printed on it. A press on it shows `page`. It is
  /// [`Style::rubber`](crate::Style::rubber), in a seat [`Style::gap`](crate::Style::gap) wider
  /// than it, and its name is [`Style::key_tall`](crate::Style::key_tall) in
  /// [`Style::key_ink`](crate::Style::key_ink).
  ///
  /// # Panics
  ///
  /// Panics if `page` is not one of the panel's pages.
  pub fn page_key(&mut self, at: impl Into<Vec2>, key: Button, name: &str, page: usize) {
    assert!(page < self.settings.pages, "the page is one of the panel's");
    let at = at.into();
    let style = self.style;
    let body = Arc::new(key.body());
    let name = Arc::new(lettering(name, style.key_tall));
    let target = Some(Target::Page(page));
    let sheet = self.sheet();
    sheet
      .fixed
      .put(key.seat(style.gap), at, Material::matte(SEAT));
    sheet.elements.push(Box::new(move |_, drawn| {
      let transform = key.transform(at.x, at.y, 0.0);
      drawn.place(&body, transform, style.rubber, target);
      let printed = transform * Mat4::from_translation(Vec3::Z * key.top());
      drawn.place(&name, printed, style.key_ink, target);
    }));
  }

  /// Adds a switch's or a button's moving part and control.
  ///
  /// `button` is what goes in. `sunk` returns its transform at a depth from zero for out to
  /// one for all the way in.
  fn pressed(
    &mut self,
    parameter: Parameter,
    at: Vec2,
    button: Button,
    sunk: impl Fn(f32) -> Mat4 + Send + 'static,
    push: Push,
    mut glow: impl FnMut(&Frame<'_>) -> Glow + Send + 'static,
  ) -> Placed<'_, P> {
    let mut control = Control::new(
      self.place_of(parameter),
      Readout::new(self.style.readout_room),
    );
    control.touch = Touch::Press(push);
    let control = self.push_control(control);
    let rubber = self.style.rubber;
    let mesh = Arc::new(button.body());
    let target = Some(Target::Control(control.place()));
    self.sheet().elements.push(Box::new(move |frame, drawn| {
      let on = frame.value(parameter) > 0.5;
      let depth = push.depth(on, frame.held(control));
      let Glow {
        color,
        level,
        thrown,
      } = glow(frame);
      let lit = rubber.lit(color, level, button.emission_radius());
      drawn.place(&mesh, sunk(depth), lit, target);
      if thrown > 0.0 {
        drawn.lamps.push(button.lamp(at.x, at.y, color, thrown));
      }
    }));
    Placed {
      panel: self,
      control,
      at,
    }
  }
}
