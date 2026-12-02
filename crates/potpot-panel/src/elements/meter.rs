//! Level meters, which light up to a level the frame has.

use std::sync::Arc;

use potpot::Mesh;
use potpot::glam::Vec2;
use potpot::parts::Meter;

use crate::Panel;
use crate::frame::Frame;

impl<P> Panel<P> {
  /// Adds a meter whose foot is at `foot`.
  ///
  /// For each frame, `level` reads the level it shows, from zero to one. Its lights throw their
  /// light on the panel around the top lit one.
  pub fn meter(
    &mut self,
    foot: impl Into<Vec2>,
    meter: Meter,
    mut level: impl FnMut(&Frame<'_>) -> f32 + Send + 'static,
  ) {
    let foot = foot.into();
    let [segment, seat] = self.meter_meshes(meter);
    let sheet = self.sheet();
    sheet.fixed.extend(meter.seats(&seat, foot.x, foot.y));
    sheet.elements.push(Box::new(move |frame, drawn| {
      let shown = level(frame);
      drawn.extend(meter.lights(&segment, foot.x, foot.y, shown, None));
      drawn.lamps.extend(meter.lamp(foot.x, foot.y, shown));
    }));
  }

  /// Returns the meshes of a meter's light and of its seat.
  ///
  /// A meter alike with one made before has that one's meshes.
  fn meter_meshes(&mut self, meter: Meter) -> [Arc<Mesh>; 2] {
    if let Some((_, meshes)) = self.meters.iter().find(|(made, _)| *made == meter) {
      return meshes.clone();
    }
    let meshes = [meter.segment(), meter.seat()].map(Arc::new);
    self.meters.push((meter, meshes.clone()));
    meshes
  }
}
