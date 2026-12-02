//! Selectors and steppers.
//!
//! Both choose among a parameter's steps.

use std::sync::Arc;

use potpot::Material;
use potpot::glam::{Mat4, Vec2, Vec3};
use potpot::parts::{Arrow, Selector, Stepper};
use potpot_window::controls::interaction::{Control, Readout, Target};

use crate::drawn::lettering;
use crate::elements::readout::written;
use crate::{BLACK, Panel, Parameter, Placed, SEAT};

impl<P> Panel<P> {
  /// Adds a selector, a row of keys of which one is chosen.
  ///
  /// The row's middle is at `at`, and each key has its name of `names` printed on it. A press
  /// on a key puts the parameter as many steps from the start of its turn as the key is from the
  /// first, as a [`Target::Choice`] does. The key in and lit is the one the value is nearest, with
  /// the first at the turn's start and the last at its end. So the parameter's dial has to have one
  /// step fewer over its whole turn than there are `names`.
  ///
  /// The keys are [`Style::rubber`](crate::Style::rubber), the chosen one
  /// [`Style::chosen`](crate::Style::chosen), in a frame of
  /// [`Style::selector`](crate::Style::selector). Their names are
  /// [`Style::key_tall`](crate::Style::key_tall) in [`Style::key_ink`](crate::Style::key_ink).
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  ///
  /// Panics if `names` does not have a name for each key.
  pub fn selector(
    &mut self,
    parameter: Parameter,
    at: impl Into<Vec2>,
    selector: Selector,
    names: &[&str],
  ) -> Placed<'_, P> {
    let row = selector.row;
    assert_eq!(
      names.len(),
      row.count,
      "the selector has a name for each key"
    );
    let at = at.into();
    let readout = Readout::new(self.style.readout_room);
    let control = self.push_control(Control::new(self.place_of(parameter), readout));
    let style = self.style;
    let segment = Arc::new(row.body());
    let names: Vec<_> = (names.iter())
      .map(|name| Arc::new(lettering(name, style.key_tall)))
      .collect();
    let last = row.count as f32 - 1.0;
    let sheet = self.sheet();
    sheet.fixed.put(selector.frame(), at, style.selector);
    sheet.elements.push(Box::new(move |frame, drawn| {
      let chosen = (frame.value(parameter) * last).round() as usize;
      for (choice, name) in names.iter().enumerate() {
        let target = Some(Target::Choice {
          control: control.place(),
          choice,
        });
        let lit = choice == chosen;
        let key = if lit { style.chosen } else { style.rubber };
        drawn.place(
          &segment,
          row.transform(at.x, at.y, choice, lit),
          key,
          target,
        );
        let printed = row.name(at.x, at.y, choice, lit);
        drawn.place(name, printed, style.key_ink, target);
      }
    }));
    Placed {
      panel: self,
      control,
      at,
    }
  }

  /// Adds a stepper, a value in a window between two arrow keys.
  ///
  /// The window's middle is at `at`. The key to its left moves the parameter a step back and
  /// the one to its right a step on, and each goes in while it is held. The value is written in
  /// the window as in a readout, and a double click on the window starts a value being typed.
  ///
  /// The keys are [`Style::rubber`](crate::Style::rubber) in seats
  /// [`Style::gap`](crate::Style::gap) wider than them, and their signs are
  /// [`Style::key_ink`](crate::Style::key_ink).
  ///
  /// # Panics
  ///
  /// Panics if `parameter` is not one of this panel's.
  pub fn stepper(
    &mut self,
    parameter: Parameter,
    at: impl Into<Vec2>,
    stepper: Stepper,
  ) -> Placed<'_, P> {
    let at = at.into();
    let readout = Readout::new(self.style.readout_room);
    let control = self.push_control(Control::new(self.place_of(parameter), readout));
    let style = self.style;
    let on_panel = |at: Vec2| Mat4::from_translation(at.extend(0.0));
    let glass = Arc::new(stepper.glass());
    let seat = Arc::new(stepper.seat(style.gap));
    let key = Arc::new(stepper.body());
    let [minus, plus] = stepper.signs().map(Arc::new);
    let arrows = [
      (Arrow::Back, Target::Decrement(control.place()), minus),
      (Arrow::On, Target::Increment(control.place()), plus),
    ];
    let sheet = self.sheet();
    sheet
      .fixed
      .put(stepper.frame(), at, Material::glossy(BLACK));
    let pane = Material::pane(Vec3::splat(0.01));
    let window = Some(Target::Readout(control.place()));
    sheet.fixed.place(&glass, on_panel(at), pane, window);
    for arrow in [Arrow::Back, Arrow::On] {
      let middle = on_panel(at + stepper.middle(arrow));
      sheet
        .fixed
        .place(&seat, middle, Material::matte(SEAT), None);
    }
    sheet.elements.push(Box::new(move |frame, drawn| {
      for (arrow, target, sign) in &arrows {
        let held = frame.arrow_held(*target);
        let pressed = stepper.transform(at.x, at.y, *arrow, held);
        drawn.place(&key, pressed, style.rubber, Some(*target));
        let printed = stepper.sign(at.x, at.y, *arrow, held);
        drawn.place(sign, printed, style.key_ink, Some(*target));
      }
      written(&mut drawn.flat, frame, control, at, &style);
    }));
    Placed {
      panel: self,
      control,
      at,
    }
  }
}
