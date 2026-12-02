//! Keybeds, whose keys play notes.

use std::sync::Arc;

use potpot::glam::{Vec2, Vec3};
use potpot::parts::Keybed;
use potpot::{Material, Mesh};
use potpot_window::controls::interaction::Target;

use crate::{Panel, SEAT};

/// A keybed on a panel, where a press plays a key.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bed {
  keybed: Keybed,
  /// The bed's middle on the panel.
  at: Vec2,
}

impl Bed {
  /// Returns the key a press at a point plays.
  ///
  /// The point is on the panel, and the key's target says how hard it is struck. The scene
  /// leans `lean` per unit height, so the key drawn at the point is the one where the line of
  /// sight meets the white keys' tops.
  pub(crate) fn target_at(&self, at: Vec2, lean: Vec2) -> Option<Target> {
    let on_bed = at - self.at - lean * self.keybed.height;
    let note = self.keybed.note_at(on_bed)?;
    let velocity = self.keybed.velocity_at(note, on_bed.y);
    Some(Target::Key { note, velocity })
  }
}

impl<P> Panel<P> {
  /// Adds a keybed whose keys play notes.
  ///
  /// The bed's middle is at `at`. A press on a key plays its note, harder the nearer the key's
  /// front it lands, and a slide with the button down plays each key it comes to. A key is down
  /// while its note is, whether the panel or the host plays it.
  ///
  /// The keys are [`Style::keys`](crate::Style::keys), in a seat
  /// [`Style::gap`](crate::Style::gap) wider than the bed. A white key that is down glows in
  /// [`Style::played`](crate::Style::played), and a black one lights a strip across its top.
  pub fn keybed(&mut self, at: impl Into<Vec2>, keybed: Keybed) {
    let at = at.into();
    let style = self.style;
    let [ivory, ebony] = style.keys;
    let [white, black] = [keybed.white(), keybed.black()].map(Arc::new);
    // across the middle of a black key's top, toward its front. a glow would wash the black out
    let half = Vec2::new(keybed.black_width * 0.28, keybed.black_length * 0.04);
    let middle = Vec3::new(0.0, keybed.black_length * 0.3, keybed.black_height);
    let strip = Arc::new(Mesh::cuboid(
      middle - half.extend(0.0),
      middle + half.extend(0.4),
    ));
    let sheet = self.sheet();
    sheet
      .fixed
      .put(keybed.seat(style.gap), at, Material::matte(SEAT));
    sheet.beds.push(Bed { keybed, at });
    sheet.elements.push(Box::new(move |frame, drawn| {
      for note in keybed.notes() {
        let pressed = f32::from(u8::from(frame.notes.holds(note)));
        let tipped = keybed.transform(at.x, at.y, note, pressed);
        // a press is on the bed, found by where it is, and on none of the keys' objects
        if Keybed::is_black(note) {
          drawn.place(&black, tipped, ebony, None);
          let lit = ebony.lit(style.played, pressed, keybed.black_width);
          drawn.place(&strip, tipped, lit, None);
        } else {
          let glowing = ivory.lit(style.played, pressed * 0.4, keybed.length);
          drawn.place(&white, tipped, glowing, None);
        }
      }
    }));
  }
}
