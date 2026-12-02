//! A parametric equalizer of four bands, opened by `just example equalizer`.
//!
//! `just render equalizer out.png` draws it to a file in place of the window, with a gain set on
//! each band.
//!
//! Each band has four parameters: its frequency, its gain, its Q and whether it is on. Five
//! controls turn them, and each shows where the others have put them:
//!
//! - a dot on the screen, dragged across for the frequency and up for the gain, with the wheel
//!   on the Q
//! - a knob on the frequency
//! - a fader on the gain
//! - a knob on the Q
//! - a button that turns the band on and off
//!
//! A control names the parameters it turns, and several controls name the same one. So a
//! dragged dot turns its band's knob and slides its fader, and the knob moves the dot. A double
//! click on a dot, a knob or a fader puts back what it turns, and a double click on a readout
//! types a value.
//!
//! The dots' parameters lie along the same [`Axis`] each as the curve is drawn along, so a dot
//! is at its band's frequency and gain in the picture. The screen draws the curve of the bands
//! that are on, over a spectrum that a thread standing in for a plugin's audio thread writes
//! through a [`Feed`]. That thread reads the same parameters, so the spectrum and the two
//! meters beside the screen rise and fall with the bands.

mod shared;

use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::time::Duration;

use potpot::glam::{Mat4, Vec2, Vec3};
use potpot::parts::{self, Button, Fader, Knob, Meter, Screen};
use potpot::{Light, Material, Mesh};
use potpot_panel::{ControlId, Frame, Glow, Lit, Panel, Parameter};
use potpot_window::controls::Point;
use potpot_window::controls::axis::Axis;
use potpot_window::controls::flat::{Color, Flat};
use potpot_window::controls::interaction::{Dial, Push, Target};
use potpot_window::controls::layout::{self, Pack};
use potpot_window::controls::plot::Plot;
use potpot_window::controls::response::{self, Band, Kind};
use potpot_window::controls::stroke;
use potpot_window::{Feed, Param};

use crate::shared::{ALUMINUM, BLACK, CYAN, LABELS, Noise, SEAT};

const SIZE: [f32; 2] = [840.0, 520.0];
/// The middle of the screen.
const SCREEN: Vec2 = Vec2::new(384.0, 162.0);
/// The width and length of the screen's face.
const GLASS: Vec2 = Vec2::new(700.0, 230.0);
/// The distance from the edge of the face in to the picture.
const INSET: f32 = 12.0;

/// A band as it starts out.
struct Start {
  name: &'static str,
  kind: Kind,
  /// The frequency in hertz.
  frequency: f32,
  q: f32,
  /// The color of its dot and of its button's light.
  color: Vec3,
}

/// The bands, from the lowest.
const BANDS: [Start; 4] = [
  Start {
    name: "LOW",
    kind: Kind::LowShelf,
    frequency: 90.0,
    q: 0.7,
    color: Vec3::new(1.0, 0.45, 0.1),
  },
  Start {
    name: "LOW MID",
    kind: Kind::Bell,
    frequency: 400.0,
    q: 1.0,
    color: Vec3::new(1.0, 0.85, 0.15),
  },
  Start {
    name: "HIGH MID",
    kind: Kind::Bell,
    frequency: 2400.0,
    q: 1.0,
    color: Vec3::new(0.4, 1.0, 0.35),
  },
  Start {
    name: "HIGH",
    kind: Kind::HighShelf,
    frequency: 9000.0,
    q: 0.7,
    color: Vec3::new(0.75, 0.5, 1.0),
  },
];

// what the picture is drawn along and the parameters lie along: hertz across and decibels up,
// and the run of a band's q
const HERTZ: Axis = Axis::log([20.0, 20000.0]);
const DECIBELS: Axis = Axis::linear([-18.0, 18.0]);
const QS: Axis = Axis::log([0.3, 8.0]);
/// The decibels the spectrum shows, from its foot to its top.
const LOUDNESS: Axis = Axis::linear([-60.0, 0.0]);
/// The decibels the meters show, from no lights to all.
const METERED: Axis = Axis::linear([-48.0, -20.0]);
/// The sample rate the curve is drawn for, in hertz.
const RATE: f32 = 48000.0;
/// The count of the feed's slots that are the spectrum.
///
/// Each is how loud the sound is at one frequency, in decibels. After them comes how loud
/// each side is, in decibels too.
const BINS: usize = 64;
// the made-up sound, in decibels: how loud its lowest frequency is, how much quieter its
// highest is, and how far its drifting peaks and its noise go either way
const BASS: f32 = -30.0;
const TILT: f32 = 14.0;
const DRIFT: f32 = 7.0;
const JITTER: f32 = 8.0;
/// The time between two blocks of the made-up sound.
const BLOCK: Duration = Duration::from_millis(30);
/// The count of blocks of the sound that a picture is drawn after.
const PICTURED_AFTER: u32 = 40;
/// Each band's gain in a picture, in decibels.
const PICTURED_GAINS: [f32; BANDS.len()] = [5.0, -7.0, 4.0, -3.0];

// a band's strip under the screen: how wide it is, how far down its row of controls and what
// is printed under them are, and the room each of its controls has across the panel
const STRIP: f32 = 200.0;
const TITLE_Y: f32 = 312.0;
const CONTROLS_Y: f32 = 392.0;
const NAME_Y: f32 = 456.0;
const READOUT_Y: f32 = 482.0;
const ASIDE: f32 = 66.0;
// the line cut in the panel between two strips: its length and how far down its middle is
const DIVIDER: f32 = 196.0;
const DIVIDER_Y: f32 = 398.0;
const BUTTON_SIZE: f32 = 18.0;
const TITLE_LETTERS: f32 = 7.5;
/// How far the fader slides.
const TRAVEL: f32 = 84.0;
/// Half a readout's width and height.
const READOUT: Vec2 = Vec2::new(28.0, 9.0);
const LETTERS: f32 = 6.5;
// the two meters: how far across their middle is, the room each has across the panel, and how
// far down their foot is
const METERS: usize = 2;
const METERS_X: f32 = 785.0;
const METER_SLOT: f32 = 18.0;
const METER_FOOT: f32 = SCREEN.y + GLASS.y / 2.0;

/// How far from its middle a band's dot reaches.
const DOT_REACH: f32 = 6.0;
const SPECTRUM: Color = [0.04, 0.2, 0.24, 1.0];

/// Returns the picture's place on the screen.
fn plot() -> Plot {
  Screen::new(GLASS.x, GLASS.y).plot(SCREEN, INSET)
}

/// Where a band's parts are across the panel.
struct Strip {
  /// The strip's left end and right end.
  span: [f32; 2],
  /// The middles of the frequency knob, fader and Q knob.
  controls: [f32; 3],
  /// The middle of the button.
  button: f32,
  /// The middle of the band's name, beside the button.
  name: f32,
}

/// Returns where each band's parts are across the panel.
///
/// The strips are side by side in the middle of the panel, and a band's button and name are
/// side by side in the middle of its strip.
fn strips() -> [Strip; BANDS.len()] {
  let spans = layout::pack([0.0, SIZE[0]], &[STRIP; BANDS.len()], Pack::Center);
  std::array::from_fn(|band| {
    let span = spans[band];
    let name = stroke::width(BANDS[band].name.chars().count(), TITLE_LETTERS);
    let title = layout::pack(span, &[BUTTON_SIZE, 10.0, name], Pack::Center);
    Strip {
      span,
      controls: shared::centered(span, ASIDE),
      button: layout::middle(title[0]),
      name: layout::middle(title[2]),
    }
  })
}

/// A band's parameters.
#[derive(Clone, Copy)]
struct BandParams {
  frequency: Parameter,
  gain: Parameter,
  q: Parameter,
  /// Whether the band is on.
  on: Parameter,
}

impl BandParams {
  /// Returns where the band's parameters stand.
  ///
  /// `value` reads where a parameter stands, as a part of its whole turn.
  fn stand(self, value: impl Fn(Parameter) -> f32) -> Stand {
    Stand {
      frequency: value(self.frequency),
      gain: value(self.gain),
      q: value(self.q),
      on: value(self.on) > 0.5,
    }
  }
}

/// Where a band's parameters stand.
///
/// Each number is a part of its parameter's whole turn.
#[derive(Clone, Copy, PartialEq)]
struct Stand {
  frequency: f32,
  gain: f32,
  q: f32,
  /// Whether the band is on.
  on: bool,
}

impl Stand {
  /// Returns where the band's dot is.
  ///
  /// The dot's two parameters lie along the picture's own axes, so they are its place in the
  /// picture: across at the band's frequency and up at its gain.
  fn dot(self) -> Point {
    plot().at([self.frequency, self.gain])
  }
}

/// Returns where each band's parameters stand.
///
/// `value` reads where a parameter stands, as a part of its whole turn.
fn stands(
  params: [BandParams; BANDS.len()],
  value: impl Fn(Parameter) -> f32,
) -> [Stand; BANDS.len()] {
  params.map(|band| band.stand(&value))
}

/// Returns each band as its parameters have it.
///
/// A band that is off is `None`.
fn bands(stands: &[Stand; BANDS.len()]) -> [Option<Band>; BANDS.len()] {
  std::array::from_fn(|band| {
    let stand = stands[band];
    stand.on.then(|| Band {
      kind: BANDS[band].kind,
      frequency: HERTZ.plain(stand.frequency),
      gain: DECIBELS.plain(stand.gain),
      q: QS.plain(stand.q),
    })
  })
}

/// Returns the dials of each band's parameters.
///
/// A band's are its frequency, its gain, its Q and whether it is on, in that order.
fn dials() -> [[Dial; 4]; BANDS.len()] {
  BANDS.each_ref().map(|band| {
    [
      Dial::along(HERTZ, band.frequency, None, 0, " HZ"),
      Dial::along(DECIBELS, 0.0, None, 1, " DB"),
      Dial::along(QS, band.q, None, 2, ""),
      Dial::linear([0.0, 1.0], 1.0, Some(1.0), 0, ""),
    ]
  })
}

/// Adds the parameters to a panel that has none yet.
///
/// Their dials are the ones [`dials`] returns. Each stands where `values` has it at its place
/// among the panel's parameters.
fn add_params(
  panel: &mut Panel<Param>,
  values: &Arc<[AtomicU32]>,
  dials: [[Dial; 4]; BANDS.len()],
) -> [BandParams; BANDS.len()] {
  let mut place = 0;
  dials.map(|band| {
    let [frequency, gain, q, on] = band.map(|dial| {
      let param = shared::param(values, place, dial);
      place += 1;
      panel.param(param)
    });
    BandParams {
      frequency,
      gain,
      q,
      on,
    }
  })
}

/// Returns how far across the picture a slot of the feed is.
fn bin_place(bin: usize) -> f32 {
  bin as f32 / (BINS - 1) as f32
}

/// Returns the spectrum as a filled region.
///
/// The region lies under how loud each frequency is. `bins` is how loud the sound is at each
/// of its frequencies, in decibels.
fn spectrum(bins: &[f32]) -> Flat {
  let (mut flat, plot) = (Flat::default(), plot());
  let edge: Vec<[f32; 2]> = (bins.iter().enumerate())
    .map(|(bin, loud)| plot.at([bin_place(bin), LOUDNESS.turn(*loud)]))
    .collect();
  flat.area(&edge, plot.max[1], SPECTRUM);
  flat
}

/// Returns the lines and lettering that divide the picture.
///
/// There is a line for each tenfold step of frequency and for each six decibels.
fn grid() -> Flat {
  let (mut flat, plot) = (Flat::default(), plot());
  let hertz = [(100.0, "100"), (1000.0, "1K"), (10000.0, "10K")];
  for (frequency, _) in hertz {
    let place = HERTZ.turn(frequency);
    flat.line(
      plot.at([place, 0.0]),
      plot.at([place, 1.0]),
      1.0,
      shared::GRID,
    );
  }
  let decibels = [
    (-12.0, "-12"),
    (-6.0, ""),
    (0.0, "0"),
    (6.0, ""),
    (12.0, "+12"),
  ];
  for (gain, _) in decibels {
    let up = DECIBELS.turn(gain);
    flat.line(plot.at([0.0, up]), plot.at([1.0, up]), 1.0, shared::GRID);
  }
  // after every line, so that the two colors are two objects on the screen
  for (frequency, name) in hertz {
    let [x, y] = plot.at([HERTZ.turn(frequency), 0.0]);
    flat.legend(name, [x + 4.0, y - 10.0], 6.0, 1.0, LABELS);
  }
  for (gain, name) in decibels {
    let [x, y] = plot.at([1.0, DECIBELS.turn(gain)]);
    // at the right
    let left = x - 2.0 - stroke::width(name.chars().count(), 6.0);
    flat.legend(name, [left, y - 9.0], 6.0, 1.0, LABELS);
  }
  flat
}

/// Returns the curve of the bands that are on, and the dots.
///
/// There is a dot for each band, on or off.
///
/// `held` is the band one of whose controls is held down. That band's dot is filled, and where
/// the band stands is written out at the top right of the picture, or at its foot while the
/// curve is up there.
fn curve(stands: &[Stand; BANDS.len()], held: Option<usize>) -> Flat {
  let (mut flat, plot) = (Flat::default(), plot());
  let sounding: Vec<Band> = bands(stands).into_iter().flatten().collect();
  let points: Vec<[f32; 2]> = response::trace(&sounding, RATE, HERTZ, DECIBELS, 280)
    .into_iter()
    .map(|point| plot.at(point))
    .collect();
  flat.curve(&points, 2.2, CYAN);
  if let Some(band) = held {
    let stand = stands[band];
    let written = format!(
      "{}  {:.0} HZ  {:+.1} DB  Q {:.2}",
      BANDS[band].name,
      HERTZ.plain(stand.frequency),
      DECIBELS.plain(stand.gain),
      QS.plain(stand.q),
    );
    let [red, green, blue] = BANDS[band].color.to_array();
    let [x, y] = plot.at([1.0, 1.0]);
    let left = x - 6.0 - stroke::width(written.chars().count(), 7.0);
    // at the top right, or over the names of the frequencies at the foot while the curve is
    // up where the top one would be
    let crossed = (points.iter()).any(|point| point[0] > left - 6.0 && point[1] < y + 22.0);
    let top = if crossed { plot.max[1] - 30.0 } else { y + 6.0 };
    flat.legend(&written, [left, top], 7.0, 1.2, [red, green, blue, 1.0]);
  }
  for (band, stand) in stands.iter().enumerate() {
    // a band that is off keeps its dot, dimmed
    let dimmed = if stand.on { 1.0 } else { 0.3 };
    let [red, green, blue] = (BANDS[band].color * dimmed).to_array();
    shared::dot(
      &mut flat,
      stand.dot(),
      DOT_REACH,
      [red, green, blue, 1.0],
      held == Some(band),
    );
  }
  flat
}

/// Returns the panel and its parameters.
///
/// `values` holds where each parameter stands, `dials` are the ones [`dials`] returns, and `feed`
/// is the spectrum and then how loud each side is, as the audio thread writes them.
fn panel(
  values: &Arc<[AtomicU32]>,
  dials: [[Dial; 4]; BANDS.len()],
  feed: Feed,
) -> (Panel<Param>, [BandParams; BANDS.len()]) {
  let mut panel = Panel::new("potpot equalizer", SIZE);
  panel.settings.feed = feed;
  // dimmed, so that what the screen shows stands out
  panel.light = Light {
    color: Vec3::splat(0.6),
    ..Light::default()
  };
  panel.plate = Some(Material::powder_coat(Vec3::new(0.075, 0.08, 0.09)));
  let ink = Material::ink(Vec3::splat(0.8));
  let style = &mut panel.style;
  style.ink = ink;
  style.knob = [Material::spun(ALUMINUM), Material::matte(BLACK)];
  style.label_offset = Vec2::new(0.0, NAME_Y - CONTROLS_Y);
  style.label_tall = LETTERS;
  style.readout_offset = Vec2::new(0.0, READOUT_Y - CONTROLS_Y);
  style.readout_half = READOUT;
  style.readout_tall = LETTERS;
  let params = add_params(&mut panel, values, dials);
  panel.letters("EQUALIZER", [SCREEN.x, 22.0], 9.0, ink);
  panel.screws(16.0, 6.0);
  let screen = panel.screen(Screen::new(GLASS.x, GLASS.y), SCREEN);

  // each band's strip: its name beside its button, the scales of its knobs and its fader, what
  // each is, and a readout under each
  let knob = Knob::knurled(22.0, 22.0);
  let scale = Arc::new(parts::ticks(
    11,
    parts::KNOB_SWEEP,
    knob.radius + 5.0,
    knob.radius + 9.0,
    5,
  ));
  let cap = Fader::console(22.0, 32.0, 13.0);
  let button = Button::round(BUTTON_SIZE, 7.0);
  let hole = Material::matte(SEAT);
  let strips = strips();
  // each band's dot, and all five of its controls
  let controls: [(ControlId, [ControlId; 5]); BANDS.len()] = std::array::from_fn(|place| {
    let (start, strip, band) = (&BANDS[place], &strips[place], params[place]);
    // dragged over the whole picture, so the dot keeps to the pointer
    let dot = (panel.control_pad(band.frequency, band.gain, plot().size()))
      .wheel(band.q)
      .id();
    let [frequency, fader, q] = strip.controls.map(|x| Vec2::new(x, CONTROLS_Y));
    let [frequency_knob, q_knob] =
      [(band.frequency, "FREQ", frequency), (band.q, "Q", q)].map(|(parameter, name, at)| {
        panel.place(&scale, Mat4::from_translation(at.extend(0.0)), ink);
        (panel.knob(parameter, at, knob)).label(name).readout().id()
      });
    let fader_control = (panel.fader(band.gain, fader, cap, TRAVEL))
      .label("GAIN")
      .readout()
      .id();
    panel.put(parts::fader_ticks(9, TRAVEL, 15.0, 20.0, 4), fader, ink);

    // the button is lit in its band's color and most of the way in while the band is on
    let color = start.color;
    let lit = move |frame: &Frame<'_>| {
      let on = f32::from(u8::from(frame.value(band.on) > 0.5));
      Glow {
        color,
        level: on,
        thrown: 0.6 * on,
      }
    };
    let at = Vec2::new(strip.button, TITLE_Y);
    let on_button = (panel.button(band.on, at, button, Push::Latching, lit)).id();
    panel.letters(start.name, [strip.name, TITLE_Y], TITLE_LETTERS, ink);
    // a line cut in the panel between this strip and the next
    if place > 0 {
      let half = Vec3::new(0.7, DIVIDER / 2.0, 0.0);
      let line = Mesh::cuboid(-half, half + Vec3::Z * 0.2);
      panel.put(line, [strip.span[0], DIVIDER_Y], hole);
    }
    (dot, [dot, frequency_knob, fader_control, q_knob, on_button])
  });
  let dots = controls.map(|(dot, _)| dot);
  let held_by = controls.map(|(_, band)| band);

  // the gaps the meters' lights sit in, and what they show over them
  let meter = Meter::ladder(18, 11.0, GLASS.y);
  let half = METER_SLOT * METERS as f32 / 2.0;
  let meter_xs: [f32; METERS] = shared::centered([METERS_X - half, METERS_X + half], METER_SLOT);
  for (side, x) in meter_xs.into_iter().enumerate() {
    let shown = move |frame: &Frame<'_>| METERED.turn(frame.feed()[BINS + side]);
    panel.meter([x, METER_FOOT], meter, shown);
  }
  panel.letters("OUT", [METERS_X, 30.0], 6.5, ink);

  // the dots lie flat on the screen, so each is found by its place
  panel.draw(move |frame, drawn| {
    for (band, dot) in params.iter().zip(dots) {
      let at = band.stand(|parameter| frame.value(parameter)).dot();
      drawn.spot(at, DOT_REACH, Target::Control(dot.place()));
    }
  });

  // the screen's three layers, each made again only when what it shows is new
  let bins = |frame: &Frame<'_>| frame.feed()[..BINS].to_vec();
  panel.layer(screen, bins, |bins| spectrum(bins));
  panel.layer(screen, |_| (), |()| grid());
  let shown = move |frame: &Frame<'_>| {
    let stands = stands(params, |parameter| frame.value(parameter));
    let held = (held_by.iter()).position(|band| band.iter().any(|control| frame.held(*control)));
    (stands, held)
  };
  panel.layer(screen, shown, |(stands, held)| curve(stands, *held));
  let [red, green, blue, _] = CYAN;
  panel.glow(screen, Vec3::new(red, green, blue), 1.0);
  (panel, params)
}

/// Returns the function that writes one block of the sound.
///
/// It writes how loud a made-up sound is at each frequency and then on each side into `feed`, as
/// the bands shape it. The sound is louder in the bass, with peaks that drift, and each band that
/// is on adds its gain as `values` has it. This is what a plugin's audio thread does at the end
/// of each block.
fn sound(
  feed: Feed,
  values: Arc<[AtomicU32]>,
  params: [BandParams; BANDS.len()],
) -> impl FnMut() + Send {
  let mut blocks = 0.0_f32;
  let mut noise = Noise::new();
  let mut levels = [LOUDNESS.plain(0.0); BINS];
  move || {
    let stands = stands(params, |parameter| {
      shared::value(&values, parameter.place())
    });
    let bands = bands(&stands);
    let mut power = 0.0;
    for (bin, level) in levels.iter_mut().enumerate() {
      let place = bin_place(bin);
      let frequency = HERTZ.plain(place);
      let drift = (blocks * 0.05 + place * 9.0).sin() * (blocks * 0.017 + place * 23.0).sin();
      let shaped: f32 = (bands.iter().flatten())
        .map(|band| band.gain_at(frequency, RATE))
        .sum();
      let made_up = BASS - TILT * place + DRIFT * drift + JITTER * noise.sample();
      let loud = made_up + shaped;
      // an analyzer follows the sound with a lag
      *level += (loud - *level) * 0.35;
      feed.set(bin, *level);
      power += 10.0_f32.powf(*level / 10.0);
    }
    // the two sides are as loud as the mean power of the frequencies, each a little off the
    // other
    let loud = 10.0 * (power / BINS as f32).log10();
    for side in 0..METERS {
      feed.set(BINS + side, loud + 2.0 * noise.sample());
    }
    blocks += 1.0;
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let feed = Feed::new(BINS + METERS);
  let dials = dials();
  let values = shared::values(dials.as_flattened());
  let (panel, params) = panel(&values, dials, feed.clone());
  if shared::window::file().is_some() {
    for (band, gain) in params.iter().zip(PICTURED_GAINS) {
      shared::set(&values, band.gain.place(), DECIBELS.turn(gain));
    }
  }
  let sound = shared::window::Sound {
    block: Box::new(sound(feed, values, params)),
    every: BLOCK,
    pictured_after: PICTURED_AFTER,
  };
  let (settings, params, controls, face) = panel.into_parts();
  shared::window::run(settings, params, controls, Some(sound), |gpu| {
    Lit::new(gpu, face)
  })
}
