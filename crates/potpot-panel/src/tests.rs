use std::sync::Arc;

use potpot::glam::Vec2;
use potpot::parts::{Fader, Keybed, Knob, Meter, Screen};
use potpot_window::controls::flat::{Flat, Shape};
use potpot_window::controls::interaction::{Control, Dial, Drag, Interaction, Target};
use potpot_window::{Param, Pressed, Settings};

use crate::frame::Frame;
use crate::{ControlId, Dot, Face, Panel, Parameter};

const KNOBS: [[f32; 2]; 2] = [[70.0, 55.0], [170.0, 55.0]];

/// Returns a panel of two knobs with readouts.
///
/// Its parameters and controls come with it.
fn panel_of_two_knobs() -> (Panel<Param>, [Parameter; 2], [ControlId; 2]) {
  let mut panel = Panel::new("two knobs", [240.0, 150.0]);
  let knob = Knob::chicken_head(22.0, 18.0);
  let parameters = KNOBS.map(|_| {
    let dial = Dial::linear([-24.0, 24.0], 0.0, None, 1, " DB");
    panel.param(Param::free(dial))
  });
  let controls = std::array::from_fn(|knob_at| {
    let (parameter, at) = (parameters[knob_at], KNOBS[knob_at]);
    panel.knob(parameter, at, knob).label("KNOB").readout().id()
  });
  (panel, parameters, controls)
}

/// Returns a panel's face and what turns its controls.
fn wired(panel: Panel<Param>) -> (Face, Interaction) {
  let (settings, params, wiring, face) = panel.into_parts();
  (face, interaction(&settings, params, wiring))
}

/// Returns what turns a panel's controls.
fn interaction(settings: &Settings, params: Vec<Param>, wiring: Vec<Control>) -> Interaction {
  let dials = params.into_iter().map(|param| param.dial).collect();
  let (size, scales) = (settings.size, settings.scales);
  Interaction::paged(dials, wiring, size, scales, settings.pages, settings.page)
}

/// Returns two knobs with readouts, and what turns them.
fn two_knobs() -> (Face, Interaction, [ControlId; 2]) {
  let (panel, _, controls) = panel_of_two_knobs();
  let (face, interaction) = wired(panel);
  (face, interaction, controls)
}

/// Lays out a face's first page with parameters at `values`.
fn lay_out(face: &mut Face, interaction: &Interaction, values: &[f32]) {
  lay_out_page(face, interaction, values, 0);
}

/// Lays out a page of a face with each parameter at `values`.
fn lay_out_page(face: &mut Face, interaction: &Interaction, values: &[f32], page: usize) {
  let readings = interaction.readings(values);
  let frame = Frame {
    values,
    readings: &readings,
    edit: None,
    feed: &[],
    held: None,
    arrow: None,
    page,
    notes: Pressed::default(),
  };
  face.frame(&frame, &mut Flat::default());
}

/// Returns the target the face's scene shows at a point.
fn picked(face: &Face, at: Vec2) -> Option<Target> {
  face.target_at(at, |at| face.shown().scene.pick(at))
}

#[test]
fn each_knob_and_readout_is_picked_as_its_own_control() {
  let (mut face, interaction, controls) = two_knobs();
  lay_out(&mut face, &interaction, &[0.2, 0.8]);
  let readout_offset = crate::Style::default().readout_offset;
  for (at, control) in KNOBS.into_iter().zip(controls) {
    let at = Vec2::from(at);
    let place = control.place();
    assert_eq!(picked(&face, at), Some(Target::Control(place)));
    let readout = at + readout_offset;
    assert_eq!(picked(&face, readout), Some(Target::Readout(place)));
  }
}

#[test]
fn a_frame_replaces_the_moving_objects_and_keeps_the_fixed_ones() {
  let (mut face, interaction, _) = two_knobs();
  lay_out(&mut face, &interaction, &[0.0, 0.0]);
  let first: Vec<_> = (face.shown().scene.objects.iter())
    .map(|object| (Arc::clone(&object.mesh), object.transform))
    .collect();
  lay_out(&mut face, &interaction, &[1.0, 0.5]);
  let page = face.shown();
  let objects = &page.scene.objects;
  assert_eq!(objects.len(), first.len());
  assert_eq!(page.targets.len(), objects.len());
  for (place, (object, (mesh, transform))) in objects.iter().zip(&first).enumerate() {
    assert!(Arc::ptr_eq(&object.mesh, mesh));
    let moved = object.transform != *transform;
    assert_eq!(moved, place >= page.fixed, "object {place}");
  }
}

#[test]
#[should_panic(expected = "the parameter is one of this panel's")]
fn a_knob_on_another_panels_parameter_panics() {
  let mut other = Panel::new("other", [100.0, 100.0]);
  let dial = || Param::free(Dial::linear([0.0, 1.0], 0.0, None, 1, ""));
  other.param(dial());
  let parameter = other.param(dial());
  let mut panel = Panel::<Param>::new("panel", [100.0, 100.0]);
  panel.knob(parameter, [50.0, 50.0], Knob::chicken_head(22.0, 18.0));
}

#[test]
fn a_second_control_on_a_parameter_wheels_another() {
  let (mut panel, [first, second], knobs) = panel_of_two_knobs();
  let bend = panel.control(first).wheel(second).id();
  let (_, _, controls, _) = panel.into_parts();
  assert_eq!(controls[bend.place()].parameter, first.place());
  assert_eq!(controls[bend.place()].wheel, Some(second.place()));
  assert_eq!(controls[knobs[0].place()].wheel, None);
}

#[test]
fn a_spot_is_found_before_the_object_under_it() {
  let (mut panel, [first, _], [knob, other]) = panel_of_two_knobs();
  let bend = panel.control(first).id();
  let [left, right] = KNOBS.map(Vec2::from);
  panel.draw(move |_, drawn| {
    drawn.spot(left, 6.0, Target::Control(bend.place()));
    // two spots that overlap between the knobs
    let between = (left + right) / 2.0;
    drawn.spot(between - Vec2::X * 4.0, 6.0, Target::Control(knob.place()));
    drawn.spot(between + Vec2::X * 4.0, 6.0, Target::Readout(knob.place()));
  });
  let (mut face, interaction) = wired(panel);
  lay_out(&mut face, &interaction, &[0.5, 0.5]);
  assert_eq!(picked(&face, left), Some(Target::Control(bend.place())));
  let between = (left + right) / 2.0;
  assert_eq!(picked(&face, between), Some(Target::Readout(knob.place())));
  assert_eq!(picked(&face, right), Some(Target::Control(other.place())));
}

#[test]
fn a_frame_replaces_the_lamps_and_spots_and_keeps_an_unchanged_layer() {
  let (mut panel, [first, _], _) = panel_of_two_knobs();
  panel.meter([230.0, 140.0], Meter::ladder(4, 4.0, 20.0), |_| 1.0);
  let screen = panel.screen(Screen::new(20.0, 10.0), [120.0, 130.0]);
  panel.layer(screen, move |frame| frame.value(first), |_| Flat::default());
  let bend = panel.control(first).id();
  let target = Target::Control(bend.place());
  let spot_at = move |value: f32| Vec2::new(20.0 + 200.0 * value, 10.0);
  panel.draw(move |frame, drawn| drawn.spot(spot_at(frame.value(first)), 6.0, target));
  let (mut face, interaction) = wired(panel);
  let layer = |face: &Face| {
    let mut pictures = (face.shown().scene.objects.iter()).map(|object| &object.picture);
    let picture = pictures.find(|picture| !picture.is_empty());
    Arc::clone(&picture.expect("the screen has a picture")[0])
  };

  lay_out(&mut face, &interaction, &[0.0, 0.0]);
  let (lamps, first_layer) = (face.shown().scene.lamps.len(), layer(&face));
  lay_out(&mut face, &interaction, &[0.0, 0.5]);
  assert!(Arc::ptr_eq(&layer(&face), &first_layer));
  lay_out(&mut face, &interaction, &[1.0, 0.5]);
  assert!(!Arc::ptr_eq(&layer(&face), &first_layer));
  assert_eq!(face.shown().scene.lamps.len(), lamps);
  assert_eq!(picked(&face, spot_at(1.0)), Some(target));
  assert_ne!(picked(&face, spot_at(0.0)), Some(target));
}

#[test]
fn a_control_on_the_second_page_is_picked_there_alone() {
  let (mut panel, [first, _], [knob, _]) = panel_of_two_knobs();
  panel.settings.pages = 2;
  panel.page(1);
  let [left, _] = KNOBS;
  let behind = panel.knob(first, left, Knob::round(20.0, 20.0)).id();
  let (settings, params, wiring, mut face) = panel.into_parts();
  assert_eq!(wiring[knob.place()].page, 0);
  assert_eq!(wiring[behind.place()].page, 1);
  let interaction = interaction(&settings, params, wiring);
  let at = Vec2::from(left);
  lay_out_page(&mut face, &interaction, &[0.5, 0.5], 0);
  assert_eq!(picked(&face, at), Some(Target::Control(knob.place())));
  lay_out_page(&mut face, &interaction, &[0.5, 0.5], 1);
  assert_eq!(picked(&face, at), Some(Target::Control(behind.place())));
}

#[test]
fn a_faders_cap_is_picked_where_its_value_puts_it() {
  let mut panel = Panel::new("fader", [100.0, 200.0]);
  let level = panel.param(Param::free(Dial::linear([0.0, 1.0], 0.0, None, 1, "")));
  let (middle, travel) = (Vec2::new(50.0, 100.0), 120.0);
  let cap = Fader::console(24.0, 30.0, 14.0);
  let fader = panel.fader(level, middle, cap, travel).id();
  let (settings, params, wiring, mut face) = panel.into_parts();
  let drag = Drag::Along {
    way: [0.0, -1.0],
    turn: 1.0 / travel,
  };
  assert_eq!(wiring[fader.place()].feel.drag, drag);
  let interaction = interaction(&settings, params, wiring);
  let target = Some(Target::Control(fader.place()));
  for value in [0.0, 0.25, 1.0] {
    lay_out(&mut face, &interaction, &[value]);
    let at = middle + Vec2::new(0.0, travel * (0.5 - value));
    assert_eq!(picked(&face, at), target, "the cap at {value}");
  }
}

#[test]
fn a_press_on_a_keybed_plays_the_key_seen_there() {
  let (mut panel, _, [knob, _]) = panel_of_two_knobs();
  let middle = Vec2::new(120.0, 120.0);
  // two white keys, C and D, with C sharp over the gap between them
  let keybed = Keybed::new(60..=62, 30.0, 40.0);
  panel.keybed(middle, keybed);
  let (mut face, interaction) = wired(panel);
  lay_out(&mut face, &interaction, &[0.5, 0.5]);
  // the line of sight meets the keys' tops a little up the panel from where they are drawn
  let seen = |at: Vec2| picked(&face, middle + at + face.shown().scene.lean * keybed.height);
  let key = |note, velocity| Some(Target::Key { note, velocity });
  // near the front of the white keys, struck hard, and near the back of the black key
  assert_eq!(seen(Vec2::new(-15.0, 19.0)), key(60, 124));
  assert_eq!(seen(Vec2::new(0.0, -19.0)), key(61, 6));
  assert_eq!(seen(Vec2::new(15.0, 19.0)), key(62, 124));
  let left = Vec2::from(KNOBS[0]);
  assert_eq!(picked(&face, left), Some(Target::Control(knob.place())));
}

#[test]
fn a_dot_is_picked_where_its_ring_is_drawn() {
  let (mut panel, [first, _], _) = panel_of_two_knobs();
  let screen = panel.screen(Screen::new(220.0, 40.0), [120.0, 120.0]);
  let bend = panel.control(first).id();
  let dot_at = move |value: f32| [20.0 + 200.0 * value, 120.0];
  panel.dot(screen, bend, move |frame| Dot {
    at: dot_at(frame.value(first)),
    reach: 6.0,
    color: [1.0; 4],
    filled: frame.held(bend),
  });
  let (mut face, interaction) = wired(panel);
  let target = Some(Target::Control(bend.place()));
  let ring = |face: &Face| {
    let mut pictures = (face.shown().scene.objects.iter()).map(|object| &object.picture);
    let picture = pictures.find(|picture| !picture.is_empty());
    match picture.expect("the screen has a picture")[0].shapes()[0] {
      Shape::Line { from, .. } => from,
      shape => panic!("the dot is drawn as a line, not {shape:?}"),
    }
  };

  lay_out(&mut face, &interaction, &[0.25, 0.5]);
  assert_eq!(ring(&face), dot_at(0.25));
  assert_eq!(picked(&face, dot_at(0.25).into()), target);
  lay_out(&mut face, &interaction, &[0.75, 0.5]);
  assert_eq!(ring(&face), dot_at(0.75));
  assert_eq!(picked(&face, dot_at(0.75).into()), target);
  assert_ne!(picked(&face, dot_at(0.25).into()), target);
}
