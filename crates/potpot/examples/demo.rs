//! A small instrument's face and its settings.
//!
//! `just example demo` opens them in a window. `just render demo out.png` draws the face to a
//! file in place of the window, and `just render demo out.png 2 --page 1` draws the settings.
//!
//! The face has one of each kind of control, and each changes something on the panel. A thread
//! standing in for a plugin's audio thread writes a sound into a [`Feed`], which the needle
//! meter and the scope show.
//!
//! - `LAMP`: a knob in a ring of lights sets how bright the lamp between the knobs is, a second
//!   knob its color, a switch turns it on, and the pad flashes it while it is held
//! - `LEVEL`: a fader sets how loud the sound is, and the needle meter and the scope show it
//! - `LIGHT`: the puck of the xy pad sets where the light over the panel comes from, and the
//!   knob under it, which clicks from stop to stop, how much of it bounces between neighbors
//!
//! `SETUP` shows the settings of the plugin the demo stands in for, and `DONE` the face again:
//! oversampling on a selector, the number of voices on a stepper, and a switch.

mod shared;

use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::time::Duration;

use potpot::glam::{Mat4, Vec2, Vec3};
use potpot::parts::{
  self, Button, Fader, Knob, LedRing, LedStops, Pad, PushSwitch, Screen, Selector, Stepper, Vu,
};
use potpot::{Light, Material, Mesh, Object};
use potpot_panel::{Frame, Glow, Lit, Panel, Parameter, Plot};
use potpot_window::controls::flat::Flat;
use potpot_window::controls::interaction::{Dial, Push};
use potpot_window::{Feed, Param};

use crate::shared::{ALUMINUM, BLACK, GRID, SEAT};

const SIZE: [f32; 2] = [900.0, 480.0];
// the pages: the face, and the settings behind it
const FACE: usize = 0;
const SETUP: usize = 1;
// the slots of the feed: how loud the sound is on the left and on the right, and then the
// last stretch of the wave, which the scope draws
const LEFT: usize = 0;
const RIGHT: usize = 1;
const WAVE: usize = 2;
/// The count of the wave's samples in the feed.
const SAMPLES: usize = 64;
/// The time between two blocks of the sound the meters show.
const BLOCK: Duration = Duration::from_millis(10);
/// The count of sound blocks before a picture is drawn.
const PICTURED_AFTER: u32 = 60;
/// The light that bounces with its knob at the last stop.
const MOST_BOUNCE: f32 = 6.0;
/// The light's reach to a side, for each unit of its height.
///
/// The first is with the puck of the xy pad at the left or the foot of its room, and the second
/// with it at the right or the top.
const LIGHT_REACH: [f32; 2] = [-1.0, 1.0];
/// The color of what is lit that has no color of its own.
const AMBER: Vec3 = Vec3::new(1.0, 0.55, 0.05);
/// The color of the panel's powder coat, on both pages.
const PLATE: Vec3 = Vec3::new(0.30, 0.31, 0.33);

// the face's three sections, their left and right edges and the line under their names
const SECTIONS: [(&str, [f32; 2]); 3] = [
  ("LAMP", [40.0, 320.0]),
  ("LEVEL", [340.0, 620.0]),
  ("LIGHT", [640.0, 860.0]),
];
const SECTION_Y: f32 = 72.0;
// the middles of the two rows the face's parts stand in, how far under its middle each part's
// name is in each row, and the readouts of the knobs in the upper row
const UPPER: f32 = 158.0;
const LOWER: f32 = 341.0;
const UPPER_NAMES: f32 = 62.0;
const LOWER_NAMES: f32 = 66.0;
const READOUTS: f32 = 88.0;
/// Half a readout's width and height.
const READOUT: Vec2 = Vec2::new(30.0, 10.0);
const LETTERS: f32 = 8.0;
// the knobs and the lamp between two of them, and its size
const BRIGHT_AT: Vec2 = Vec2::new(105.0, UPPER);
const LAMP: Vec2 = Vec2::new(180.0, UPPER);
const HUE_AT: Vec2 = Vec2::new(255.0, UPPER);
const BOUNCE_AT: Vec2 = Vec2::new(750.0, LOWER);
const LAMP_SIZE: f32 = 16.0;
// the switch that turns the lamp on and the pad that flashes it
const SWITCH_AT: Vec2 = Vec2::new(105.0, LOWER);
const FLASH_AT: Vec2 = Vec2::new(255.0, LOWER);
// the needle meter, the fader and how far it slides, and the scope
const VU_AT: Vec2 = Vec2::new(480.0, UPPER);
const VU_FACE: Vec2 = Vec2::new(140.0, 70.0);
const FADER: Vec2 = Vec2::new(395.0, LOWER);
const TRAVEL: f32 = 72.0;
const SCOPE: Vec2 = Vec2::new(530.0, LOWER);
const SCOPE_SIZE: Vec2 = Vec2::new(130.0, 88.0);
/// The middle of the xy pad, and its width and height.
const XY: Vec2 = Vec2::new(750.0, UPPER);
const XY_SIZE: Vec2 = Vec2::new(150.0, 88.0);
/// The middle of the key that shows the other page.
///
/// It is the same on both pages.
const PAGE_KEY: Vec2 = Vec2::new(826.0, 36.0);
/// The width of the dark gap around the page keys.
///
/// The flash pad has the same gap.
const KEY_GAP: f32 = 2.5;
/// The width of the dark gap around the stepper's keys.
const STEPPER_GAP: f32 = 2.0;

// the settings: the field they are set out on, the middles of its rows, and where the names
// and the parts of each row go across it
const FIELD: Vec2 = Vec2::new(450.0, 260.0);
const FIELD_SIZE: Vec2 = Vec2::new(600.0, 300.0);
const ROWS: [f32; 3] = [170.0, 260.0, 350.0];
const NAMES_X: f32 = 300.0;
const PARTS_X: f32 = 590.0;
/// What each choice of the oversampling is called.
const FACTORS: [&str; 4] = ["1X", "2X", "4X", "8X"];

/// Returns the knob that sets the lamp's brightness.
fn bright_knob() -> Knob {
  Knob::round(26.0, 24.0)
}

/// Returns the ring of lights around the brightness knob.
fn ring() -> LedRing {
  LedRing::new(21, bright_knob().radius + 16.0, 5.0)
}

/// Returns the knob that sets the lamp's color.
fn hue_knob() -> Knob {
  Knob::fluted(26.0, 24.0)
}

/// Returns the knob that sets how much light bounces.
fn bounce_knob() -> Knob {
  Knob::knurled(24.0, 24.0)
}

/// Returns the lights at the stops of the bounce knob.
fn stops() -> LedStops {
  LedStops::new(5, bounce_knob().radius + 16.0, 6.0)
}

/// The demo's parameters.
#[derive(Clone, Copy)]
struct Params {
  bright: Parameter,
  hue: Parameter,
  bounce: Parameter,
  level: Parameter,
  on: Parameter,
  flash: Parameter,
  /// Where the light is across the panel.
  ///
  /// The xy pad turns it.
  light_across: Parameter,
  /// Where the light is up the panel.
  ///
  /// The xy pad turns it.
  light_up: Parameter,
  oversampling: Parameter,
  voices: Parameter,
  low_latency: Parameter,
}

impl Params {
  /// Adds the parameters to a panel that has none yet.
  ///
  /// Their dials are the ones [`dials`] returns. Each stands where `values` has it at its place
  /// among the panel's parameters.
  fn add(panel: &mut Panel<Param>, values: &Arc<[AtomicU32]>, dials: [Dial; 11]) -> Self {
    let mut place = 0;
    let [
      bright,
      hue,
      bounce,
      level,
      on,
      flash,
      light_across,
      light_up,
      oversampling,
      voices,
      low_latency,
    ] = dials.map(|dial| {
      let param = shared::param(values, place, dial);
      place += 1;
      panel.param(param)
    });
    Self {
      bright,
      hue,
      bounce,
      level,
      on,
      flash,
      light_across,
      light_up,
      oversampling,
      voices,
      low_latency,
    }
  }
}

/// Returns the dials of the demo's parameters.
///
/// They are in the order of the fields of [`Params`].
fn dials() -> [Dial; 11] {
  let switch = |default| Dial::linear([0.0, 1.0], default, Some(1.0), 0, "");
  // the light starts where it is by default, which is up the panel and to the left
  let toward = Light::default().toward;
  let factors = FACTORS.len() as f32 - 1.0;
  let mut oversampling = Dial::new(
    1.0 / factors,
    move |value| value * factors,
    move |plain| (plain / factors).clamp(0.0, 1.0),
    move |value| format!("{}X", 1_u32 << (value * factors).round() as u32),
    move |text| {
      let times: f32 = text.trim().trim_end_matches(['x', 'X']).parse().ok()?;
      Some((times.log2() / factors).clamp(0.0, 1.0))
    },
  );
  oversampling.step = Some(1.0);
  [
    Dial::linear([0.0, 100.0], 80.0, None, 0, "%"),
    Dial::linear([0.0, 360.0], 8.0, None, 0, ""),
    Dial::linear([0.0, 4.0], 2.0, Some(1.0), 0, ""),
    Dial::linear([0.0, 100.0], 70.0, None, 0, "%"),
    switch(1.0),
    switch(0.0),
    Dial::linear(LIGHT_REACH, toward.x, None, 2, ""),
    Dial::linear(LIGHT_REACH, -toward.y, None, 2, ""),
    oversampling,
    Dial::linear([1.0, 16.0], 8.0, Some(1.0), 0, ""),
    switch(0.0),
  ]
}

/// Returns the color a part of the way around the color wheel.
///
/// A whole `turn` goes from red through green and blue back to red. The color is as bright
/// as a color gets.
fn hue(turn: f32) -> Vec3 {
  let around = turn * 6.0;
  let color = Vec3::new(
    (around - 3.0).abs() - 1.0,
    2.0 - (around - 2.0).abs(),
    2.0 - (around - 4.0).abs(),
  );
  color.clamp(Vec3::splat(0.04), Vec3::ONE)
}

/// Returns the trace of a wave on the scope.
///
/// The wave's samples run from minus one to one, across the scope from the left.
fn traced(wave: &[f32]) -> Flat {
  let scope = Screen::new(SCOPE_SIZE.x, SCOPE_SIZE.y);
  let plot = Plot::of(&scope, SCOPE, 8.0);
  let mut flat = Flat::default();
  plot.divide(&mut flat, 8, 4, GRID);
  let last = (wave.len() - 1) as f32;
  let trace: Vec<[f32; 2]> = (wave.iter().enumerate())
    .map(|(sample, height)| plot.at([sample as f32 / last, 0.5 + 0.45 * height]))
    .collect();
  flat.curve(&trace, 1.8, [0.4, 1.0, 0.5, 1.0]);
  flat
}

/// Returns the ink the panel is printed in.
fn ink() -> Material {
  Material::ink(Vec3::splat(0.9))
}

/// Returns a line printed across the panel at `y`.
///
/// It runs from `from` to `to` points across.
fn rule(from: f32, to: f32, y: f32) -> Mesh {
  Mesh::cuboid(Vec3::new(from, y - 0.5, 0.0), Vec3::new(to, y + 0.5, 0.02))
}

/// Adds objects that never move to the panel.
fn place_all(panel: &mut Panel<Param>, objects: impl IntoIterator<Item = Object>) {
  for object in objects {
    panel.place(&object.mesh, object.transform, object.material);
  }
}

/// Starts a page with its title and screws.
///
/// It also adds the light the xy pad moves.
fn start_page(panel: &mut Panel<Param>, page: usize, title: &str, params: Params) {
  panel.page(page);
  let size = Vec2::from(SIZE);
  let title = parts::legend(title, 11.0, 2.0);
  panel.put(title, [size.x / 2.0, 36.0], ink());
  panel.screws(18.0, 7.0);
  // the light comes from the side of the panel the puck is on, on either page
  panel.draw(move |frame, drawn| {
    let [across, up] = [params.light_across, params.light_up].map(|light| frame.value(light));
    let [left, right] = LIGHT_REACH;
    let reach = |turn: f32| left + (right - left) * turn;
    // dimmed, so that what the lamps do shows
    drawn.light = Light {
      toward: Vec3::new(reach(across), -reach(up), 1.0),
      color: Vec3::splat(0.6),
      bounce: frame.value(params.bounce) * MOST_BOUNCE,
      ..Light::default()
    };
  });
}

/// Adds the key that shows the other page, last on a page.
fn page_key(panel: &mut Panel<Param>, name: &str, to: usize) {
  panel.style.gap = KEY_GAP;
  panel.page_key(PAGE_KEY, Button::key(64.0, 24.0, 6.0), name, to);
}

/// Returns the panel and its parameters.
///
/// `values` holds where each parameter stands, `dials` are the ones [`dials`] returns, and `feed`
/// is what the thread that makes the sound writes.
fn panel(values: &Arc<[AtomicU32]>, dials: [Dial; 11], feed: Feed) -> (Panel<Param>, Params) {
  let mut panel = Panel::new("potpot", SIZE);
  panel.settings.pages = 2;
  panel.settings.feed = feed;
  panel.heights = [-8.0, 48.0];
  panel.plate = Some(Material::powder_coat(PLATE));
  let style = &mut panel.style;
  style.ink = ink();
  style.readout_offset = Vec2::new(0.0, READOUTS);
  style.readout_half = READOUT;
  style.readout_tall = LETTERS;
  style.readout_room = 5;
  let params = Params::add(&mut panel, values, dials);
  face(&mut panel, params);
  setup(&mut panel, params);
  (panel, params)
}

/// Adds the face.
fn face(panel: &mut Panel<Param>, params: Params) {
  start_page(panel, FACE, "POTPOT", params);
  let hole = Material::matte(SEAT);
  let chrome = Material::chrome(Vec3::splat(0.8));
  for (name, [left, right]) in SECTIONS {
    let middle = (left + right) / 2.0;
    panel.letters(name, [middle, SECTION_Y], 7.0, ink());
    let line = rule(left + 10.0, right - 10.0, SECTION_Y + 10.0);
    panel.put(line, Vec2::ZERO, ink());
  }

  // the knobs' rings, scale and stops, each knob's name, and the windows of the values of two
  let ring = ring();
  place_all(
    panel,
    ring.seats(&Arc::new(ring.seat()), BRIGHT_AT.x, BRIGHT_AT.y),
  );
  let radius = hue_knob().radius;
  let scale = parts::ticks(11, parts::KNOB_SWEEP, radius + 5.0, radius + 10.0, 5);
  panel.put(scale, HUE_AT, ink());
  let stops = stops();
  place_all(
    panel,
    stops.seats(&Arc::new(stops.seat()), BOUNCE_AT.x, BOUNCE_AT.y),
  );
  panel.style.label_offset = Vec2::new(0.0, UPPER_NAMES);
  panel.style.knob = [Material::glossy(BLACK), Material::matte(Vec3::splat(0.9))];
  panel
    .knob(params.bright, BRIGHT_AT, bright_knob())
    .readout()
    .label("BRIGHT");
  panel
    .knob(params.hue, HUE_AT, hue_knob())
    .readout()
    .label("HUE");
  panel.style.label_offset = Vec2::new(0.0, LOWER_NAMES);
  panel.style.knob = [Material::spun(ALUMINUM), Material::matte(BLACK)];
  panel
    .knob(params.bounce, BOUNCE_AT, bounce_knob())
    .label("BOUNCE");

  // the lights of the ring and the stops, and the lamp in its bezel, as bright as its knob has
  // it while it is on and all the way while the pad is held
  panel.put(parts::led_seat(LAMP_SIZE), LAMP, hole);
  let bezel = parts::bezel(LAMP_SIZE * 0.56 + 0.4, LAMP_SIZE * 0.56 + 3.0, 2.0);
  panel.put(bezel, LAMP, chrome);
  let lamp_level = move |frame: &Frame<'_>| match (
    frame.value(params.flash) > 0.5,
    frame.value(params.on) > 0.5,
  ) {
    (true, _) => 1.0,
    (false, true) => frame.value(params.bright),
    (false, false) => 0.0,
  };
  let (ring_light, stop_light) = (Arc::new(ring.segment()), Arc::new(stops.light()));
  let lamp = Arc::new(parts::led(LAMP_SIZE));
  panel.draw(move |frame, drawn| {
    let lit = [0.0, frame.value(params.bright)];
    drawn.extend(ring.lights(&ring_light, BRIGHT_AT.x, BRIGHT_AT.y, lit, AMBER));
    let stop = frame.value(params.bounce);
    drawn.extend(stops.lights(&stop_light, BOUNCE_AT.x, BOUNCE_AT.y, stop, AMBER));
    let (color, level) = (hue(frame.value(params.hue)), lamp_level(frame));
    drawn.extend([Object {
      mesh: Arc::clone(&lamp),
      transform: Mat4::from_translation(LAMP.extend(0.0)),
      material: parts::led_material(color, level, LAMP_SIZE),
      picture: Vec::new(),
    }]);
    let lit = parts::led_lamp(LAMP.extend(LAMP_SIZE), color, level, LAMP_SIZE, 150.0);
    drawn.lamp(lit);
  });

  // the switch, in and lit as the lamp is while it is on, and the pad that flashes the lamp
  let switch = PushSwitch::square(44.0, 22.0);
  let lit_as_lamp = move |frame: &Frame<'_>| Glow {
    color: hue(frame.value(params.hue)),
    level: lamp_level(frame),
    thrown: 0.0,
  };
  panel
    .switch(params.on, SWITCH_AT, switch, Push::Latching, lit_as_lamp)
    .label("ON");
  let flashing = move |frame: &Frame<'_>| {
    let flashing = f32::from(u8::from(frame.value(params.flash) > 0.5));
    Glow {
      color: hue(frame.value(params.hue)),
      level: flashing,
      thrown: flashing,
    }
  };
  panel.style.gap = KEY_GAP;
  let flash = Button::pad(64.0, 13.0);
  (panel.button(params.flash, FLASH_AT, flash, Push::Momentary, flashing)).label("FLASH");

  // the fader stands where the level is, and the needle meter and the scope show the sound
  let fader = Fader::console(24.0, 38.0, 14.0);
  panel
    .fader(params.level, FADER, fader, TRAVEL)
    .label("LEVEL");
  panel.put(parts::fader_ticks(11, TRAVEL, 16.0, 22.0, 5), FADER, ink());
  let vu = Vu::new(VU_FACE.x, VU_FACE.y);
  panel.draw(move |frame, drawn| {
    let loudest = frame.feed()[LEFT].max(frame.feed()[RIGHT]);
    drawn.extend(vu.objects(VU_AT.x, VU_AT.y, loudest, 1.0));
  });
  let scope = panel.screen(Screen::new(SCOPE_SIZE.x, SCOPE_SIZE.y), SCOPE);
  let wave = |frame: &Frame<'_>| frame.feed()[WAVE..].to_vec();
  panel.layer(scope, wave, |wave| traced(wave));
  panel.glow(scope, Vec3::new(0.3, 1.0, 0.45), 1.0);
  panel.letters("SCOPE", [SCOPE.x, SCOPE.y + LOWER_NAMES], 7.0, ink());

  // the xy pad, whose puck sets where the light comes from
  panel.style.label_offset = Vec2::new(0.0, UPPER_NAMES);
  let xy = Pad::new(XY_SIZE.x, XY_SIZE.y);
  let unlit = |_: &Frame<'_>| Glow::default();
  (panel.pad(params.light_across, params.light_up, XY, xy, unlit)).label("ANGLE");
  page_key(panel, "SETUP", SETUP);
}

/// Adds the settings.
fn setup(panel: &mut Panel<Param>, params: Params) {
  start_page(panel, SETUP, "SETUP", params);
  let inset = parts::inset(FIELD_SIZE.x, FIELD_SIZE.y, 10.0, 3.0, 8.0);
  panel.put(inset, FIELD, Material::powder_coat(PLATE));
  let names = ["OVERSAMPLING", "POLYPHONY", "LOW LATENCY"];
  for (name, y) in names.into_iter().zip(ROWS) {
    panel.letters(name, [NAMES_X, y], 8.0, ink());
  }
  // a line between each two rows, inside the field's rim
  let [left, right] = [
    FIELD.x - FIELD_SIZE.x / 2.0 + 30.0,
    FIELD.x + FIELD_SIZE.x / 2.0 - 30.0,
  ];
  for pair in ROWS.windows(2) {
    panel.put(
      rule(left, right, (pair[0] + pair[1]) / 2.0),
      Vec2::ZERO,
      ink(),
    );
  }

  // the oversampling on a selector, the voices on a stepper, and the switch, in and lit while it
  // is on
  let [oversampling, voices, latency] = ROWS.map(|y| Vec2::new(PARTS_X, y));
  let selector = Selector::new(FACTORS.len(), 56.0, 28.0, 6.0);
  panel.selector(params.oversampling, oversampling, selector, &FACTORS);
  panel.style.gap = STEPPER_GAP;
  panel.stepper(params.voices, voices, Stepper::new(56.0, 22.0, 7.0));
  let on = move |frame: &Frame<'_>| Glow {
    color: AMBER,
    level: f32::from(u8::from(frame.value(params.low_latency) > 0.5)),
    thrown: 0.0,
  };
  let switch = PushSwitch::square(30.0, 16.0);
  panel.switch(params.low_latency, latency, switch, Push::Latching, on);
  page_key(panel, "DONE", FACE);
}

/// Returns the function that writes one block of the sound.
///
/// It writes how loud a made-up sound is on each side into `feed`, and the last stretch of its
/// wave. The sound swells and dies away, a little later on the right, and is as loud at most as
/// the level among `values` has it. This is what a plugin's audio thread does at the end of each
/// block.
fn sound(feed: Feed, values: Arc<[AtomicU32]>, level: Parameter) -> impl FnMut() + Send {
  let mut blocks = 0.0_f32;
  move || {
    let level = shared::value(&values, level.place());
    let swell = |behind: f32| ((blocks - behind) * 0.02).sin().max(0.0);
    feed.set(LEFT, level * swell(0.0));
    feed.set(RIGHT, level * swell(20.0));
    // three turns of a wave with a third of its own third harmonic, drifting along each block
    for sample in 0..SAMPLES {
      let turn = std::f32::consts::TAU * (sample as f32 / SAMPLES as f32 * 3.0 + blocks * 0.05);
      let wave = (turn.sin() + (turn * 3.0).sin() / 3.0) * 0.75;
      feed.set(WAVE + sample, level * swell(0.0) * wave);
    }
    blocks += 1.0;
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let feed = Feed::new(WAVE + SAMPLES);
  let dials = dials();
  let values = shared::values(&dials);
  let (panel, params) = panel(&values, dials, feed.clone());
  let sound = shared::window::Sound {
    block: Box::new(sound(feed, values, params.level)),
    every: BLOCK,
    pictured_after: PICTURED_AFTER,
  };
  let (settings, params, controls, face) = panel.into_parts();
  shared::window::run(settings, params, controls, Some(sound), |gpu| {
    Lit::new(gpu, face)
  })
}
