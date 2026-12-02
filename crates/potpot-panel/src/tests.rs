use std::sync::Arc;

use potpot::glam::Vec2;
use potpot::parts::Knob;
use potpot_window::Param;
use potpot_window::controls::flat::Flat;
use potpot_window::controls::interaction::{Dial, Interaction, Target};

use crate::frame::Frame;
use crate::{ControlId, Face, Panel};

const KNOBS: [[f32; 2]; 2] = [[70.0, 55.0], [170.0, 55.0]];

/// Returns two knobs with readouts, and what turns them.
fn two_knobs() -> (Face, Interaction, [ControlId; 2]) {
  let mut panel = Panel::new("two knobs", [240.0, 150.0]);
  let knob = Knob::chicken_head(22.0, 18.0);
  let controls = KNOBS.map(|at| {
    let dial = Dial::linear([-24.0, 24.0], 0.0, None, 1, " DB");
    let parameter = panel.param(Param::free(dial));
    panel.knob(parameter, at, knob).label("KNOB").readout().id()
  });
  let (settings, params, wiring, face) = panel.into_parts();
  let dials = params.into_iter().map(|param| param.dial).collect();
  let interaction = Interaction::new(dials, wiring, settings.size, settings.scales);
  (face, interaction, controls)
}

/// Lays out a face with each parameter at `values`.
fn lay_out(face: &mut Face, interaction: &Interaction, values: &[f32]) {
  let readings = interaction.readings(values);
  let frame = Frame {
    values,
    readings: &readings,
    edit: None,
  };
  face.frame(&frame, &mut Flat::default());
}

/// Returns the target the face's scene shows at a point.
fn picked(face: &Face, at: Vec2) -> Option<Target> {
  face.target_at(at, |at| face.scene.pick(at))
}

#[test]
fn each_knob_and_readout_is_picked_as_its_own_control() {
  let (mut face, interaction, controls) = two_knobs();
  lay_out(&mut face, &interaction, &[0.2, 0.8]);
  let readout_below = crate::Style::default().readout_below;
  for (at, control) in KNOBS.into_iter().zip(controls) {
    let at = Vec2::from(at);
    let place = control.place();
    assert_eq!(picked(&face, at), Some(Target::Control(place)));
    let readout = at + Vec2::new(0.0, readout_below);
    assert_eq!(picked(&face, readout), Some(Target::Readout(place)));
  }
}

#[test]
fn a_frame_replaces_the_moving_objects_and_keeps_the_fixed_ones() {
  let (mut face, interaction, _) = two_knobs();
  lay_out(&mut face, &interaction, &[0.0, 0.0]);
  let first: Vec<_> = (face.scene.objects.iter())
    .map(|object| (Arc::clone(&object.mesh), object.transform))
    .collect();
  lay_out(&mut face, &interaction, &[1.0, 0.5]);
  let objects = &face.scene.objects;
  assert_eq!(objects.len(), first.len());
  assert_eq!(face.targets.len(), objects.len());
  for (place, (object, (mesh, transform))) in objects.iter().zip(&first).enumerate() {
    assert!(Arc::ptr_eq(&object.mesh, mesh));
    let moved = object.transform != *transform;
    assert_eq!(moved, place >= face.fixed, "object {place}");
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
