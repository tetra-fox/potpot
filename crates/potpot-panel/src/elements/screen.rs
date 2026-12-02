//! Screens, whose pictures are drawn in layers.

use std::sync::Arc;

use potpot::glam::{Vec2, Vec3};
use potpot::parts::Screen;
use potpot_window::controls::flat::Flat;

use crate::face::Layer;
use crate::frame::Frame;
use crate::{Panel, ScreenId, Style};

/// A screen set into a panel.
pub(crate) struct Mounted {
  screen: Screen,
  /// The screen's middle on the panel.
  at: Vec2,
  /// The place of the page the screen is on.
  pub(crate) page: usize,
  /// The place of the screen's face.
  ///
  /// It is among the page's fixed objects, not counting the plate.
  pub(crate) face: usize,
  /// The layers of its picture, the first at the bottom.
  pub(crate) layers: Vec<Layer>,
}

impl<P> Panel<P> {
  /// Adds a screen whose middle is at `at`.
  ///
  /// Its face is [`Style::glass`](crate::Style::glass) and its bezel
  /// [`Style::bezel`](crate::Style::bezel). Its picture is made of the layers [`Panel::layer`]
  /// adds.
  pub fn screen(&mut self, screen: Screen, at: impl Into<Vec2>) -> ScreenId {
    let at = at.into();
    let Style { glass, bezel, .. } = self.style;
    let fixed = &mut self.sheet().fixed;
    let face = fixed.objects.len();
    fixed.put(screen.face(), at, glass);
    fixed.put(screen.bezel(), at, bezel);
    self.screens.push(Mounted {
      screen,
      at,
      page: self.page,
      face,
      layers: Vec::new(),
    });
    ScreenId(self.screens.len() - 1)
  }

  /// Adds a layer over a screen's picture.
  ///
  /// For each frame, `source` reads what the layer shows. `draw` draws the layer from it, and
  /// only when it differs from what the layer was last drawn from.
  ///
  /// # Panics
  ///
  /// Panics if `screen` is not one of this panel's.
  pub fn layer<S>(
    &mut self,
    screen: ScreenId,
    mut source: impl FnMut(&Frame<'_>) -> S + Send + 'static,
    draw: impl FnMut(&S) -> Flat + Send + 'static,
  ) where
    S: PartialEq + Send + 'static,
  {
    let mut drawn = cached(draw);
    let layer: Layer = Box::new(move |frame, _| drawn(source(frame)));
    self.mounted(screen).layers.push(layer);
  }

  /// Adds the light a screen's picture throws.
  ///
  /// It falls on the panel around the screen, on the screen's page.
  ///
  /// The light is `color` at `level`, from zero to one.
  ///
  /// # Panics
  ///
  /// Panics if `screen` is not one of this panel's.
  pub fn glow(&mut self, screen: ScreenId, color: Vec3, level: f32) {
    let Mounted {
      screen, at, page, ..
    } = *self.mounted(screen);
    (self.pages[page].fixed.lamps).extend(screen.lamps(at.x, at.y, color, level));
  }

  /// Returns one of this panel's screens.
  pub(super) fn mounted(&mut self, screen: ScreenId) -> &mut Mounted {
    assert!(
      screen.0 < self.screens.len(),
      "the screen is one of this panel's"
    );
    &mut self.screens[screen.0]
  }
}

/// Returns a layer drawn by `draw` from a source.
///
/// It is drawn again only when the source differs from the one it was last drawn from.
pub(super) fn cached<S: PartialEq>(mut draw: impl FnMut(&S) -> Flat) -> impl FnMut(S) -> Arc<Flat> {
  // the source last drawn and its layer. a frame with the same source hands the renderer the
  // same layer, which it draws nothing of
  let mut drawn: Option<(S, Arc<Flat>)> = None;
  move |source| match &drawn {
    Some((last, layer)) if *last == source => Arc::clone(layer),
    _ => {
      let layer = Arc::new(draw(&source));
      drawn = Some((source, Arc::clone(&layer)));
      layer
    }
  }
}
