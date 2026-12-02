//! A panel as a nice-plug editor.

use std::sync::Arc;

use nice_plug::params::{Param, Params};
use potpot_window::controls::interaction::Readout;
use potpot_window::nice_plug::{Bound, Editor, Misbound};
use potpot_window::{Gpu, Remembered};

use crate::{Lit, Panel, Parameter};

impl Panel<Bound> {
  /// Adds a plugin's parameter, moved by its own steps.
  ///
  /// The parts the parameter is given set the way it is turned and its readout.
  pub fn bind(&mut self, param: &impl Param) -> Parameter {
    // the panel's parts are its controls, so the readout here is never read
    self.param(Bound::new(param, Readout::new(self.style.readout_room)))
  }
}

/// Creates a plugin's editor for the panel `build` makes.
///
/// `build` is given `params` and adds a [`Bound`] for each of the panel's parameters, most simply
/// with [`Panel::bind`]. Of a [`Bound`] the panel takes its parameter and `step` alone, and the
/// way a part is turned is set on the part. `build` is called once here and again each time the
/// editor opens, and has to make the same panel each time. The size the user gives the window
/// is kept in `remembered`.
///
/// # Errors
///
/// Returns an error if a parameter of the panel is outside `params`' own.
///
/// Returns an error if a control names one parameter twice, as a wheel on its own parameter
/// does.
///
/// # Panics
///
/// Panics if a part is on a page past the count of [`Settings::pages`].
///
/// [`Settings::pages`]: potpot_window::Settings::pages
///
/// # Examples
///
/// ```
/// use std::sync::Arc;
///
/// use nice_plug::prelude::{FloatParam, FloatRange, Params};
/// use potpot_panel::Panel;
/// use potpot_panel::nice_plug::editor;
/// use potpot_panel::potpot::parts::Knob;
/// use potpot_panel::window::Remembered;
/// use potpot_panel::window::nice_plug::Misbound;
///
/// #[derive(Params)]
/// struct Gain {
///   #[id = "gain"]
///   gain: FloatParam,
/// }
///
/// let params = Arc::new(Gain {
///   gain: FloatParam::new("Gain", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
/// });
/// let editor = editor(params, Remembered::new(1.0), |params| {
///   let mut panel = Panel::new("gain", [200.0, 150.0]);
///   let gain = panel.bind(&params.gain);
///   let knob = Knob::chicken_head(22.0, 18.0);
///   panel.knob(gain, [100.0, 55.0], knob).label("GAIN").readout();
///   panel
/// })?;
/// # Ok::<(), Misbound>(())
/// ```
pub fn editor<T: Params + 'static>(
  params: Arc<T>,
  remembered: Remembered,
  build: impl Fn(&T) -> Panel<Bound> + Send + Sync + 'static,
) -> Result<Editor<Lit>, Misbound> {
  // the face of this first build is left unused: each window draws a face of its own
  let (settings, bound, controls, _) = build(&params).into_parts();
  let made = Arc::clone(&params);
  let skin = move |gpu: &Gpu<'_>| Lit::new(gpu, build(&made).into_parts().3);
  Editor::with_controls(params, settings, bound, controls, remembered, skin)
}
