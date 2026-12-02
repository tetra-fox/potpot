//! Colors, materials and parameter values that the examples share.
//!
//! An example includes this with `mod shared;` and keeps what is its own: its parameters, its
//! controls and where everything stands.

#![allow(dead_code, reason = "each example uses a part of this")]

use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use potpot::glam::Vec3;
use potpot::parts;
use potpot::{Material, Mesh, Place, Renderer};
use potpot_window::controls::flat::{Color, Flat};
use potpot_window::controls::interaction::Dial;
use potpot_window::controls::layout::{self, Pack};
use potpot_window::{Param, wgpu};

// the way an example is run, which the one of potpot-window shares
#[path = "../../../potpot-window/examples/shared/mod.rs"]
pub mod window;

/// The black of knob bodies, caps and the frames of readouts.
///
/// It is sRGB, and gives back about two hundredths of the light, as black plastic does.
pub const BLACK: Vec3 = Vec3::new(0.17, 0.17, 0.18);
/// The color of aluminum turned on a lathe.
pub const ALUMINUM: Vec3 = Vec3::new(0.78, 0.79, 0.81);
/// The color of the dark gap around what is set into a panel.
pub const SEAT: Vec3 = Vec3::splat(0.012);
/// The color of a screen's face.
const FACE: Vec3 = Vec3::new(0.012, 0.016, 0.018);
/// The color of the lines that divide a screen.
pub const GRID: Color = [0.09, 0.13, 0.15, 1.0];
/// The color of the lettering on a screen that names its lines.
pub const LABELS: Color = [0.3, 0.42, 0.46, 1.0];
/// The color of a response curve on a screen.
pub const CYAN: Color = [0.45, 0.95, 1.0, 1.0];
/// The amber a readout's value is written in.
pub const INK: Color = [1.0, 0.66, 0.14, 1.0];

/// Returns lettering `tall` high.
///
/// Its strokes are wide enough to show when it is small.
pub fn lettering(text: &str, tall: f32) -> Mesh {
  parts::legend(text, tall, (tall * 0.17).max(1.0))
}

/// Returns the middles of `N` slots centered in a span.
///
/// The slots are each `slot` wide and touch.
pub fn centered<const N: usize>(span: [f32; 2], slot: f32) -> [f32; N] {
  let slots = layout::pack(span, &[slot; N], Pack::Center);
  std::array::from_fn(|place| layout::middle(slots[place]))
}

/// Returns the pale rubber of keys and buttons.
pub fn rubber() -> Material {
  Material::silicone(Vec3::splat(0.62))
}

/// Returns a key's rubber, lit in amber while it is chosen.
///
/// It is lit evenly and low, so that no hot middle or bloom covers the ink on it.
pub fn key(chosen: bool) -> Material {
  let amber = Vec3::new(1.0, 0.66, 0.14);
  rubber().lit(amber, if chosen { 0.35 } else { 0.0 }, 0.0)
}

/// Returns the ink that lettering on a key is printed in.
pub fn key_ink() -> Material {
  Material::ink(Vec3::splat(0.06))
}

/// Adds a dot for something on a screen that is dragged.
///
/// The dot is a ring of `color` `reach` out from `at`, and filled while `held`.
pub fn dot(flat: &mut Flat, at: [f32; 2], reach: f32, color: Color, held: bool) {
  flat.line(at, at, reach * 2.0, color);
  if !held {
    let [red, green, blue, cover] = color;
    let dark = [red * 0.1, green * 0.1, blue * 0.1, cover];
    flat.line(at, at, reach, dark);
  }
}

/// Returns the material of a screen's face.
pub fn glass() -> Material {
  // a VFD, its cells a point and a half apart
  Material::display_glass(FACE, 1.5)
}

/// Returns where each of `dials` stands at first.
///
/// The values are for parameters that [`param`] makes.
pub fn values(dials: &[Dial]) -> Arc<[AtomicU32]> {
  (dials.iter())
    .map(|dial| AtomicU32::new(dial.default.to_bits()))
    .collect()
}

/// Returns a parameter that `values` holds the value of.
///
/// It stands where `values` has it at the place `parameter`.
///
/// No host has it: it stands where the panel last set it.
pub fn param(values: &Arc<[AtomicU32]>, parameter: usize, dial: Dial) -> Param {
  let (read, write) = (Arc::clone(values), Arc::clone(values));
  Param::new(
    dial,
    move || value(&read, parameter),
    || {},
    move |to| set(&write, parameter, to),
    || {},
  )
}

/// Returns where a parameter stands, as a part of its turn.
pub fn value(values: &[AtomicU32], parameter: usize) -> f32 {
  f32::from_bits(values[parameter].load(Ordering::Relaxed))
}

/// Puts a parameter somewhere, as a part of its turn.
pub fn set(values: &[AtomicU32], parameter: usize, to: f32) {
  values[parameter].store(to.to_bits(), Ordering::Relaxed);
}

/// Draws what a renderer last prepared onto a target.
///
/// `place` is as [`Skin::draw`](potpot_window::Skin::draw) is given it.
pub fn render(
  renderer: &Renderer,
  encoder: &mut wgpu::CommandEncoder,
  target: &wgpu::TextureView,
  place: [u32; 4],
) {
  let [x, y, width, height] = place.map(|side| side as f32);
  let on = Place {
    x,
    y,
    width,
    height,
  };
  renderer.render(encoder, target, on, place);
}

/// A made-up noise, the same on every run.
pub struct Noise(u32);

impl Noise {
  pub fn new() -> Self {
    Self(0x2545_f491)
  }

  /// Returns the next number, from minus a half to a half.
  pub fn sample(&mut self) -> f32 {
    // a xorshift step, whose top bits are spread over the range
    self.0 ^= self.0 << 13;
    self.0 ^= self.0 >> 17;
    self.0 ^= self.0 << 5;
    (self.0 >> 8) as f32 / (1 << 24) as f32 - 0.5
  }
}
