//! Readouts, the windows a control's value is written in.

use potpot::glam::Vec2;
use potpot_window::controls::flat::Flat;

use crate::frame::Frame;
use crate::{ControlId, Placed, Style};

impl<P> Placed<'_, P> {
  /// Adds a window under the part that its value is written in.
  ///
  /// The window is [`Style::readout_below`] under the part's middle, and its glass reaches
  /// [`Style::readout_half`] to each side. A double click on it starts a value being typed.
  pub fn readout(self) -> Self {
    let style = self.panel.style;
    let middle = self.at + Vec2::new(0.0, style.readout_below);
    let control = self.control;
    let sheet = self.panel.sheet();
    sheet.fixed.readout(middle, style.readout_half, control);
    sheet.elements.push(Box::new(move |frame, drawn| {
      written(&mut drawn.flat, frame, control, middle, &style);
    }));
    self
  }
}

/// Adds a control's value, or the value being typed into it.
///
/// It is centered on `middle`, flat over the glass of the control's readout.
pub(crate) fn written(
  over: &mut Flat,
  frame: &Frame<'_>,
  control: ControlId,
  middle: Vec2,
  style: &Style,
) {
  let tall = style.readout_tall;
  let weight = (tall * 0.15).max(1.0);
  let ink = style.readout_ink;
  match frame.typed(control) {
    Some(edit) => over.typed(edit, middle.into(), tall, weight, ink, style.selected),
    None => {
      let reading = frame.reading(control);
      let value = format!("{}{}", reading.text, reading.unit);
      over.centered(&value, middle.into(), tall, weight, ink);
    }
  }
}
