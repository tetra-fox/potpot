//! A compressor, opened by `just example compressor`.
//!
//! `just render compressor out.png` draws it to a file in place of the window.
//!
//! Five knobs turn the threshold, the ratio, the attack, the release and the makeup gain. The
//! screen on the left draws what they make of a level: the level in across and the level out up,
//! bent at the threshold. The dot on the bend is a sixth control on the same parameters as the
//! first two knobs. A drag along the slope of the curve under the bend moves the threshold and
//! the wheel over the dot turns the ratio, and either way the knobs turn with it.
//!
//! A thread standing in for a plugin's audio thread runs a made-up drum loop through a
//! compressor that reads the same parameters, a sample at a time. Through a [`Feed`] it hands
//! over what the rest of the panel shows:
//!
//! - the levels in and out and the gain reduction, on the three meters
//! - the last few seconds of the level in and the reduction, on the wide screen
//! - the small dot that rides the curve at the level of the sound

mod shared;

use std::f32::consts::{PI, TAU};
use std::sync::Arc;
use std::sync::atomic::AtomicU32;
use std::time::Duration;

use potpot::glam::{Mat4, Vec2, Vec3};
use potpot::parts::{self, Knob, Meter, Screen};
use potpot::{Light, Material, Object};
use potpot_panel::{Frame, Lit, Panel, Parameter, Style};
use potpot_window::controls::axis::Axis;
use potpot_window::controls::flat::{Color, Flat};
use potpot_window::controls::interaction::{Dial, Drag, Target};
use potpot_window::controls::layout;
use potpot_window::controls::plot::{Chart, Plot};
use potpot_window::{Feed, Param};

use crate::shared::{GRID, LABELS, Noise};

const SIZE: [f32; 2] = [760.0, 470.0];

/// The quietest level there is, in decibels.
///
/// Levels are counted from the loudest that goes in, which is zero.
const QUIETEST: f32 = -60.0;
/// The most decibels the makeup adds.
const MOST_MAKEUP: f32 = 24.0;
// what the parameters lie along. the threshold is a level in, and the screens are drawn along
// the same axis
const LEVELS: Axis = Axis::linear([QUIETEST, 0.0]);
const RATIOS: Axis = Axis::log([1.0, 20.0]);
const ATTACKS: Axis = Axis::log([0.1, 100.0]);
const RELEASES: Axis = Axis::log([10.0, 1000.0]);
const MAKEUPS: Axis = Axis::linear([0.0, MOST_MAKEUP]);
/// The levels that come out, which the curve is drawn up along.
///
/// The loudest is the loudest that goes in with all the makeup, so the curve and its bend are
/// in the picture wherever the parameters stand.
const LEVELS_OUT: Axis = Axis::linear([QUIETEST, MOST_MAKEUP]);
/// The reduction on the wide screen, which hangs from the top.
///
/// A decibel of it is as long as a decibel of [`LEVELS`].
const HUNG: Axis = Axis::linear([-QUIETEST, 0.0]);
/// The blocks the wide screen looks back over, oldest first.
const BLOCKS_PAST: Axis = Axis::linear([0.0, (BLOCKS - 1) as f32]);
/// The decibels of reduction that light all of its meter.
const REDUCTIONS: Axis = Axis::linear([0.0, 24.0]);
/// The decibels the level meters show, from no light to all.
const METERED: Axis = Axis::linear([-42.0, 0.0]);

// the slots of the feed: the level in, the level out and the reduction, in decibels, then the
// level in over the last blocks, oldest first, and then the reduction over the same blocks
const IN: usize = 0;
const OUT: usize = 1;
const REDUCTION: usize = 2;
const PAST: usize = 3;
/// The count of blocks the wide screen looks back over.
const BLOCKS: usize = 110;
/// The sample rate of the made-up sound, in hertz.
const RATE: f32 = 48000.0;
/// The time between two blocks of it.
const BLOCK: Duration = Duration::from_millis(30);
/// The count of blocks of the sound that a picture is drawn after.
const PICTURED_AFTER: u32 = 150;

// the middles of the two screens and the widths and lengths of their faces
const CURVE: Vec2 = Vec2::new(146.0, 160.0);
const CURVE_GLASS: Vec2 = Vec2::new(220.0, 220.0);
const PAST_SCREEN: Vec2 = Vec2::new(455.0, 160.0);
const PAST_GLASS: Vec2 = Vec2::new(330.0, 220.0);
/// The distance from the edge of a face in to its picture.
const INSET: f32 = 12.0;
// what the three meters show and their names, the room each has across the panel, and how far
// down their foot and their top are
const METERS: [(usize, &str); 3] = [(IN, "IN"), (REDUCTION, "GR"), (OUT, "OUT")];
const METER_SLOT: f32 = 28.0;
const METER_FOOT: f32 = CURVE.y + CURVE_GLASS.y / 2.0;
const METER_TOP: f32 = CURVE.y - CURVE_GLASS.y / 2.0;

/// The room across the panel for each knob of a pair.
const KNOB_SLOT: f32 = 110.0;
/// How far down the knobs' middles are.
///
/// Their names and readouts are as far under them as [`Style`] has it.
const KNOB_Y: f32 = 346.0;

/// How far from its middle the dot on the bend reaches.
const DOT_REACH: f32 = 6.0;
const TRACE: Color = [0.5, 1.0, 0.6, 1.0];
/// The amber of the reduction's trace and of the dot on the bend.
const AMBER: Color = [1.0, 0.66, 0.14, 1.0];
// the level in on the wide screen: its filled region and the line along its top
const LOUD: Color = [0.04, 0.17, 0.2, 1.0];
const LOUD_EDGE: Color = [0.2, 0.62, 0.7, 1.0];
/// How far down the names printed under the screens are.
const CAPTION_Y: f32 = 294.0;

/// Returns the chart on the curve's screen.
///
/// The level in runs across it and the level out up it.
fn curve_chart() -> Chart {
  Chart {
    plot: Screen::new(CURVE_GLASS.x, CURVE_GLASS.y).plot(CURVE, INSET),
    across: LEVELS,
    up: LEVELS_OUT,
  }
}

/// Returns the place of the wide screen's picture.
fn past_plot() -> Plot {
  Screen::new(PAST_GLASS.x, PAST_GLASS.y).plot(PAST_SCREEN, INSET)
}

/// Returns the chart of the wide screen's blocks with `up` up it.
fn past_chart(up: Axis) -> Chart {
  Chart {
    plot: past_plot(),
    across: BLOCKS_PAST,
    up,
  }
}

/// Returns how many decibels a compressor takes off a level.
///
/// What a level is over the `threshold` by comes out as one part in `ratio` of it. All three
/// are in decibels but the ratio.
fn reduction(level: f32, threshold: f32, ratio: f32) -> f32 {
  ((level - threshold) * (1.0 - 1.0 / ratio)).max(0.0)
}

/// The compressor's parameters.
#[derive(Clone, Copy)]
struct Params {
  threshold: Parameter,
  ratio: Parameter,
  attack: Parameter,
  release: Parameter,
  makeup: Parameter,
}

impl Params {
  /// Adds the parameters to a panel that has none yet.
  ///
  /// Their dials are the ones [`dials`] returns. Each stands where `values` has it at its place
  /// among the panel's parameters.
  fn add(panel: &mut Panel<Param>, values: &Arc<[AtomicU32]>, dials: [Dial; 5]) -> Self {
    let mut place = 0;
    let [threshold, ratio, attack, release, makeup] = dials.map(|dial| {
      let param = shared::param(values, place, dial);
      place += 1;
      panel.param(param)
    });
    Self {
      threshold,
      ratio,
      attack,
      release,
      makeup,
    }
  }
}

/// Returns the dials of the compressor's parameters.
///
/// They are the threshold, the ratio, the attack, the release and the makeup, in that order.
fn dials() -> [Dial; 5] {
  [
    Dial::along(LEVELS, -24.0, None, 1, " DB"),
    Dial::along(RATIOS, 4.0, None, 1, ":1"),
    Dial::along(ATTACKS, 5.0, None, 1, " MS"),
    Dial::along(RELEASES, 120.0, None, 0, " MS"),
    Dial::along(MAKEUPS, 0.0, None, 1, " DB"),
  ]
}

/// Where the parameters that bend the curve stand.
///
/// Each is in its own units.
#[derive(Clone, Copy, PartialEq)]
struct Shape {
  /// The threshold in decibels.
  threshold: f32,
  ratio: f32,
  /// The makeup gain in decibels.
  makeup: f32,
}

impl Shape {
  /// Returns the shape as the parameters stand in a frame.
  fn of(frame: &Frame<'_>, params: Params) -> Self {
    Self::at(
      [params.threshold, params.ratio, params.makeup].map(|parameter| frame.value(parameter)),
    )
  }

  /// Returns the shape at parts of the parameters' turns.
  ///
  /// The parts are of the threshold, the ratio and the makeup.
  fn at([threshold, ratio, makeup]: [f32; 3]) -> Self {
    Self {
      threshold: LEVELS.plain(threshold),
      ratio: RATIOS.plain(ratio),
      makeup: MAKEUPS.plain(makeup),
    }
  }

  /// Returns the level that comes out for a level that goes in.
  ///
  /// Both are in decibels.
  fn level_out(self, level: f32) -> f32 {
    level - reduction(level, self.threshold, self.ratio) + self.makeup
  }

  /// Returns where on the curve's picture a level in is.
  fn on_curve(self, level: f32) -> [f32; 2] {
    curve_chart().at([level, self.level_out(level)])
  }

  /// Returns where the dot on the bend is.
  fn bend(self) -> [f32; 2] {
    self.on_curve(self.threshold)
  }
}

/// Returns the way the dot on the bend is dragged.
///
/// As the threshold turns, the bend goes along a line that rises a decibel out for each decibel
/// in, which the makeup lifts whole. Dragged along the way of that line the dot keeps to the
/// pointer, over the length of the line for the whole turn.
fn bend_drag() -> Drag {
  let [from, to] = [0.0, 1.0].map(|threshold| Vec2::from(Shape::at([threshold, 0.0, 0.0]).bend()));
  let line = to - from;
  Drag::Along {
    way: line.normalize().into(),
    turn: 1.0 / line.length(),
  }
}

/// Returns the lines that divide the curve's picture.
///
/// There is one for each twelve decibels, and one where the level out is the level in.
fn curve_grid() -> Flat {
  let (mut flat, chart) = (Flat::default(), curve_chart());
  chart.plot.divide(&mut flat, 5, 7, GRID);
  flat.line(chart.at([QUIETEST; 2]), chart.at([0.0; 2]), 1.0, GRID);
  // the loudest that goes in, as a level out, named at the left, where the curve is under it
  // whatever the makeup
  let [x, y] = chart.at([QUIETEST, 0.0]);
  flat.legend("0 DB", [x + 4.0, y + 4.0], 6.0, 1.0, LABELS);
  // over the curve's left end wherever the makeup puts it
  let [x, y] = chart.plot.at([0.0, 0.42]);
  flat.legend("OUT", [x + 4.0, y], 6.0, 1.0, LABELS);
  let [x, y] = chart.at([0.0, QUIETEST]);
  flat.legend("IN", [x - 16.0, y - 10.0], 6.0, 1.0, LABELS);
  flat
}

/// Returns the curve of the level out over the level in.
///
/// The dot is on its bend. `held` is whether the dot is held down.
fn curve(shape: Shape, held: bool) -> Flat {
  let mut flat = Flat::default();
  // straight to the bend and straight on from it
  let levels = [QUIETEST, shape.threshold, 0.0];
  flat.curve(&levels.map(|level| shape.on_curve(level)), 2.2, TRACE);
  shared::dot(&mut flat, shape.bend(), DOT_REACH, AMBER, held);
  flat
}

/// Returns the small dot that rides the curve.
///
/// `at` is where on the picture it is.
fn riding(at: [f32; 2]) -> Flat {
  let mut flat = Flat::default();
  flat.line(at, at, 5.0, [1.0, 1.0, 1.0, 1.0]);
  flat
}

/// Returns the lines that divide the wide screen's picture.
///
/// There is one for each twelve decibels up.
fn past_grid() -> Flat {
  let (mut flat, plot) = (Flat::default(), past_plot());
  plot.divide(&mut flat, 6, 5, GRID);
  flat
}

/// Returns the level in over the last blocks.
///
/// It is a filled region that stands on the foot of the picture, with a line along its top.
fn past_level(levels: &[f32]) -> Flat {
  let (mut flat, chart) = (Flat::default(), past_chart(LEVELS));
  let edge = chart.spread(levels);
  chart.plot.fill(&mut flat, &edge, LOUD);
  flat.curve(&edge, 1.2, LOUD_EDGE);
  flat
}

/// Returns the reduction over the last blocks.
///
/// It is a line that hangs from the top of the picture, drawn with the threshold's line.
///
/// `threshold` is where its parameter stands. The threshold's name is under its line, or over it
/// where the line is too near the foot of the picture for that.
fn past_reduction((reductions, threshold): &(Vec<f32>, f32)) -> Flat {
  let (mut flat, chart) = (Flat::default(), past_chart(HUNG));
  flat.curve(&chart.spread(reductions), 1.8, AMBER);
  let plot = chart.plot;
  flat.line(
    plot.at([0.0, *threshold]),
    plot.at([1.0, *threshold]),
    1.2,
    TRACE,
  );
  let [x, y] = plot.at([1.0, *threshold]);
  let top = if y + 12.0 < plot.max[1] {
    y + 4.0
  } else {
    y - 10.0
  };
  flat.legend("THRESHOLD", [x - 56.0, top], 6.0, 1.0, TRACE);
  flat
}

/// Returns the panel and its parameters.
///
/// `values` holds where each parameter stands, `dials` are the ones [`dials`] returns, and `feed`
/// is what the audio thread writes.
fn panel(values: &Arc<[AtomicU32]>, dials: [Dial; 5], feed: Feed) -> (Panel<Param>, Params) {
  let mut panel = Panel::new("potpot compressor", SIZE);
  panel.settings.feed = feed;
  // dimmed, so that what the screens show stands out
  panel.light = Light {
    color: Vec3::splat(0.7),
    ..Light::default()
  };
  let params = Params::add(&mut panel, values, dials);
  let size = Vec2::from(SIZE);
  let ink = Style::default().ink;
  panel.letters("COMPRESSOR", [size.x / 2.0, 22.0], 9.0, ink);
  panel.screws(16.0, 6.0);

  let [curve_screen, past_screen] = [(CURVE_GLASS, CURVE), (PAST_GLASS, PAST_SCREEN)]
    .map(|(glass, middle)| panel.screen(Screen::new(glass.x, glass.y), middle));
  // what the wide screen's two lines are, each named under it in paint of its own color
  let paint = |[red, green, blue, _]: Color| Material::ink(Vec3::new(red, green, blue));
  // each at an end of the screen, clear of the knobs under its middle
  let named = [("LEVEL IN", -130.0, LOUD_EDGE), ("REDUCTION", 130.0, AMBER)];
  for (name, aside, color) in named {
    let at = [PAST_SCREEN.x + aside, CAPTION_Y];
    panel.letters(name, at, 6.5, paint(color));
  }

  // the gaps the meters' lights sit in, with what each shows over it
  let level = Meter::ladder(18, 12.0, METER_FOOT - METER_TOP);
  // the meters, and the knob under them, in the room right of the wide screen
  let across = |middle: Vec2, glass: Vec2| [middle.x - glass.x / 2.0, middle.x + glass.x / 2.0];
  let room = [across(PAST_SCREEN, PAST_GLASS)[1], size.x];
  let meter_xs: [f32; METERS.len()] = shared::centered(room, METER_SLOT);
  for ((slot, name), x) in METERS.into_iter().zip(meter_xs) {
    if slot == REDUCTION {
      reduction_meter(&mut panel, level, x);
    } else {
      let shown = move |frame: &Frame<'_>| METERED.turn(frame.feed()[slot]);
      panel.meter([x, METER_FOOT], level, shown);
    }
    panel.letters(name, [x, METER_TOP - 14.0], 6.5, ink);
  }

  let knob = Knob::chicken_head(26.0, 22.0);
  let scale = Arc::new(parts::ticks(
    11,
    parts::KNOB_SWEEP,
    knob.radius + 6.0,
    knob.radius + 11.0,
    5,
  ));
  let [threshold, ratio] = shared::centered(across(CURVE, CURVE_GLASS), KNOB_SLOT);
  let [attack, release] = shared::centered(across(PAST_SCREEN, PAST_GLASS), KNOB_SLOT);
  // two under each screen, and the last under the meters
  let knobs = [
    (params.threshold, "THRESHOLD", threshold),
    (params.ratio, "RATIO", ratio),
    (params.attack, "ATTACK", attack),
    (params.release, "RELEASE", release),
    (params.makeup, "MAKEUP", layout::middle(room)),
  ];
  for (parameter, name, x) in knobs {
    let on_panel = Mat4::from_translation(Vec3::new(x, KNOB_Y, 0.0));
    panel.place(&scale, on_panel, ink);
    panel
      .knob(parameter, [x, KNOB_Y], knob)
      .label(name)
      .readout();
  }

  // the dot on the bend, a control on the threshold whose wheel turns the ratio
  let bend = (panel.control(params.threshold))
    .drag(bend_drag())
    .wheel(params.ratio)
    .id();
  // the dot lies flat on the screen, so it is found by its place
  panel.draw(move |frame, drawn| {
    let at = Shape::of(frame, params).bend();
    drawn.spot(at, DOT_REACH, Target::Control(bend.place()));
  });

  // each layer is made again only when what it shows is new
  panel.layer(curve_screen, |_| (), |()| curve_grid());
  let bent = move |frame: &Frame<'_>| (Shape::of(frame, params), frame.held(bend));
  panel.layer(curve_screen, bent, |&(shape, held)| curve(shape, held));
  let at = move |frame: &Frame<'_>| Shape::of(frame, params).on_curve(frame.feed()[IN]);
  panel.layer(curve_screen, at, |at| riding(*at));
  let levels = |frame: &Frame<'_>| frame.feed()[PAST..PAST + BLOCKS].to_vec();
  panel.layer(past_screen, levels, |levels| past_level(levels));
  panel.layer(past_screen, |_| (), |()| past_grid());
  let reductions = move |frame: &Frame<'_>| {
    let reductions = frame.feed()[PAST + BLOCKS..].to_vec();
    (reductions, frame.value(params.threshold))
  };
  panel.layer(past_screen, reductions, past_reduction);

  let [red, green, blue, _] = TRACE;
  panel.glow(curve_screen, Vec3::new(red, green, blue), 0.8);
  panel.glow(past_screen, Vec3::new(1.0, 0.7, 0.3), 0.8);
  (panel, params)
}

/// Adds the meter of the gain reduction.
///
/// Its middle is `x` across. The reduction grows down from the top: its meter is a level's
/// turned half around. Its lights are all of one color, and throw no light on the panel.
fn reduction_meter(panel: &mut Panel<Param>, level: Meter, x: f32) {
  let seat = Arc::new(level.seat());
  for seat in level.seats(&seat, x, METER_FOOT) {
    panel.place(&seat.mesh, seat.transform, seat.material);
  }
  let reduced = Meter {
    yellow_from: 0.0,
    red_from: 2.0,
    ..level
  };
  let segment = Arc::new(level.segment());
  let turned = Mat4::from_translation(Vec3::new(x, METER_TOP, 0.0)) * Mat4::from_rotation_z(PI);
  panel.draw(move |frame, drawn| {
    let shown = REDUCTIONS.turn(frame.feed()[REDUCTION]);
    let lights = reduced.lights(&segment, 0.0, 0.0, shown, None);
    drawn.extend(lights.map(|light| Object {
      transform: turned * light.transform,
      ..light
    }));
  });
}

/// A made-up drum loop, a sample at a time.
///
/// It is a kick on every beat, softer in every other bar, a burst of noise on every other beat,
/// a tick between the beats and a low note under it all.
struct Drums {
  noise: Noise,
  /// The count of samples since the two bars it repeats began.
  sample: usize,
  /// How far the low note is through its turn, in radians.
  low: f32,
}

impl Drums {
  /// The count of samples in a beat, of which a bar has four.
  const BEAT: usize = (RATE / 2.0) as usize;

  /// Returns the next sample.
  fn sample(&mut self) -> f32 {
    let beats = self.sample / Self::BEAT;
    let since = (self.sample % Self::BEAT) as f32 / RATE;
    let soft = if beats < 4 { 1.0 } else { 0.45 };
    let kick = 0.8 * soft * (-since * 9.0).exp() * (TAU * 55.0 * since).sin();
    let hiss = 2.0 * self.noise.sample();
    let snare = if beats % 2 == 1 {
      0.45 * (-since * 16.0).exp() * hiss
    } else {
      0.0
    };
    let half = (self.sample % (Self::BEAT / 2)) as f32 / RATE;
    let tick = 0.1 * (-half * 60.0).exp() * hiss;
    let low = 0.12 * self.low.sin();
    // both are kept small, so that neither loses its last digits as the loop goes on
    self.sample = (self.sample + 1) % (Self::BEAT * 8);
    self.low = (self.low + TAU * 82.0 / RATE) % TAU;
    kick + snare + tick + low
  }
}

/// Returns the level in decibels of a sample of a given size.
fn decibels(size: f32) -> f32 {
  20.0 * size.abs().max(1e-3).log10()
}

/// Returns the function that compresses one block of the sound.
///
/// The sound is made up. The parameters are as `values` has them, and what is seen of the sound
/// goes into `feed`.
///
/// It works a sample at a time within the block, the way a plugin's audio thread does, and writes
/// the feed at the end of the block.
fn sound(feed: Feed, values: Arc<[AtomicU32]>, params: Params) -> impl FnMut() + Send {
  let samples = (RATE * BLOCK.as_secs_f32()) as usize;
  let mut drums = Drums {
    noise: Noise::new(),
    sample: 0,
    low: 0.0,
  };
  // the decibels taken off at the last sample, and the meters' two levels
  let mut reduced = 0.0_f32;
  let mut shown = [LEVELS.plain(0.0); 2];
  let mut past = [[LEVELS.plain(0.0); BLOCKS], [0.0; BLOCKS]];
  move || {
    let plain =
      |parameter: Parameter, axis: Axis| axis.plain(shared::value(&values, parameter.place()));
    let (threshold, ratio) = (plain(params.threshold, LEVELS), plain(params.ratio, RATIOS));
    let makeup = plain(params.makeup, MAKEUPS);
    // the part of its way to a new reduction that is left after one sample
    let left = |milliseconds: f32| (-1000.0 / (milliseconds * RATE)).exp();
    let (attack, release) = (
      left(plain(params.attack, ATTACKS)),
      left(plain(params.release, RELEASES)),
    );

    let (mut largest, mut most) = ([0.0_f32; 2], 0.0_f32);
    for _ in 0..samples {
      let dry = drums.sample();
      // the reduction the level asks for, which the one in use goes toward at the pace of the
      // attack when it is to grow and of the release when it is to shrink
      let wanted = reduction(decibels(dry), threshold, ratio);
      let left = if wanted > reduced { attack } else { release };
      reduced = wanted + (reduced - wanted) * left;
      let wet = dry * 10.0_f32.powf((makeup - reduced) / 20.0);
      largest = [largest[IN].max(dry.abs()), largest[OUT].max(wet.abs())];
      most = most.max(reduced);
    }

    // a meter jumps up to a level and falls back slowly
    for (shown, largest) in shown.iter_mut().zip(largest) {
      *shown = decibels(largest).max(*shown - 1.5);
    }
    feed.set(IN, shown[IN]);
    feed.set(OUT, shown[OUT]);
    feed.set(REDUCTION, most);
    let [levels, reductions] = &mut past;
    levels.rotate_left(1);
    reductions.rotate_left(1);
    levels[BLOCKS - 1] = decibels(largest[IN]);
    reductions[BLOCKS - 1] = most;
    for (slot, number) in (PAST..).zip(levels.iter().chain(reductions.iter())) {
      feed.set(slot, *number);
    }
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let feed = Feed::new(PAST + BLOCKS * 2);
  let dials = dials();
  let values = shared::values(&dials);
  let (panel, params) = panel(&values, dials, feed.clone());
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
