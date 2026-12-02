//! Parts of a lit plugin panel, each bound to a parameter.
//!
//! A [`Panel`] holds a panel's parameters and the parts on it. [`Panel::param`] adds a
//! parameter and returns its [`Parameter`], and [`Panel::knob`] puts a knob for one at a point.
//! The [`Placed`] that comes back gives the knob a label and a readout. [`Panel::open`] opens
//! the panel in a window. [`Panel::into_parts`] hands over what [`window::open`] takes instead,
//! with the panel's [`Face`] for a [`Lit`] to draw.
//!
//! Faders, switches, buttons, pads, selectors and steppers are added the same way, and
//! [`Panel::keybed`] adds keys that play notes. A panel with more than one page sets
//! [`Settings::pages`], and [`Panel::page`] chooses the page that parts land on.
//!
//! [`Panel::screen`] adds a screen, whose picture [`Panel::layer`] draws in layers.
//! [`Panel::dot`] adds a [`Dot`] over the picture that a press drags.
//! [`Panel::control`] and [`Panel::control_pad`] add a control with nothing drawn for it, and
//! [`Panel::draw`] adds the caller's own drawing to each [`Frame`].
//!
//! [`nice_plug::editor`] makes a panel the editor of a plugin.
//!
//! # Examples
//!
//! ```no_run
//! use potpot_panel::Panel;
//! use potpot_panel::potpot::parts::Knob;
//! use potpot_panel::window::controls::interaction::Dial;
//! use potpot_panel::window::{Opening, Param, baseview};
//!
//! fn main() -> Result<(), baseview::Error> {
//!   let mut panel = Panel::new("pan and gain", [240.0, 150.0]);
//!   let pan = panel.param(Param::free(Dial::linear([-100.0, 100.0], 0.0, None, 0, "")));
//!   let gain = panel.param(Param::free(Dial::linear([-24.0, 24.0], 0.0, None, 1, " DB")));
//!   let knob = Knob::chicken_head(22.0, 18.0);
//!   panel.knob(pan, [70.0, 55.0], knob).label("PAN").readout();
//!   panel.knob(gain, [170.0, 55.0], knob).label("GAIN").readout();
//!   panel.open(Opening::alone())?.window.run_until_closed()
//! }
//! ```

mod drawn;
mod elements;
mod face;
mod frame;
#[cfg(feature = "nice-plug")]
pub mod nice_plug;
#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::Arc;

use potpot::glam::{Vec2, Vec3};
use potpot::parts::{self, Knob, Meter};
use potpot::{Light, Look, Material, Mesh, Scene};
use potpot_window::controls::Point;
use potpot_window::controls::flat::Color;
use potpot_window::controls::interaction::{Control, Drag};
use potpot_window::wgpu::rwh::HasWindowHandle;
use potpot_window::{Opened, Opening, Param, Settings, baseview};

pub use crate::drawn::Drawn;
use crate::elements::{Bed, Mounted};
pub use crate::elements::{Dot, Glow, Wired};
use crate::face::Element;
pub use crate::face::{Face, Lit};
pub use crate::frame::Frame;
// what a panel is made of, so that a caller builds on the same versions
pub use potpot;
pub use potpot_window as window;

// builds the example in the workspace's README as a doc test
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct Readme;

/// The black of knob lines and the frames of readouts.
///
/// It is sRGB, and gives back about two hundredths of the light, as black plastic does.
const BLACK: Vec3 = Vec3::new(0.17, 0.17, 0.18);
/// The amber of readouts and of chosen and played keys.
const AMBER: Vec3 = Vec3::new(1.0, 0.66, 0.14);
/// The color of the dark gap around what is set into a panel.
const SEAT: Vec3 = Vec3::splat(0.012);
/// The thickness of the panel's plate in points.
const PLATE: f32 = 6.0;

/// A panel's parameter, known by its place.
///
/// The place is among the panel's parameters. It is of the panel whose [`Panel::param`]
/// returned it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parameter(usize);

impl Parameter {
  /// Returns its place among the panel's parameters.
  pub fn place(self) -> usize {
    self.0
  }
}

/// A panel's control, known by its place.
///
/// The place is among the panel's controls. It is of the panel that made it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlId(usize);

impl ControlId {
  /// Returns its place among the panel's controls.
  pub fn place(self) -> usize {
    self.0
  }
}

/// A panel's screen, known by its place.
///
/// The place is among the panel's screens. It is of the panel whose [`Panel::screen`] returned
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenId(usize);

/// The look a panel's parts take unless one is given.
#[derive(Clone, Copy, Debug)]
pub struct Style {
  /// The material labels are printed in.
  pub ink: Material,
  /// The materials of a knob's body and of its line.
  pub knob: [Material; 2],
  /// The angle in radians a knob turns through.
  ///
  /// The knob turns through it over its parameter's whole turn.
  pub sweep: f32,
  /// A label's middle from its part's middle, in points.
  pub label_offset: Vec2,
  /// The height of a label's letters in points.
  pub label_tall: f32,
  /// A readout's middle from its part's middle, in points.
  pub readout_offset: Vec2,
  /// Half the size of a readout's glass in points.
  pub readout_half: Vec2,
  /// The height of a readout's letters in points.
  pub readout_tall: f32,
  /// The number of letters a readout has room for.
  pub readout_room: usize,
  /// The color a readout's value is written in.
  pub readout_ink: Color,
  /// The color of the block under selected letters in a readout.
  pub selected: Color,
  /// The material of a screen's face.
  pub glass: Material,
  /// The material of the bezel around a screen.
  pub bezel: Material,
  /// The rubber of buttons, keys and the pucks of pads.
  pub rubber: Material,
  /// The rubber of a selector's chosen key.
  pub chosen: Material,
  /// The ink of the lettering on keys.
  pub key_ink: Material,
  /// The height of the lettering on keys, in points.
  pub key_tall: f32,
  /// The width of the gap around a key or button, in points.
  pub gap: f32,
  /// The materials of a fader's cap and of its stripe.
  pub cap: [Material; 2],
  /// The width of a fader's slot in points.
  pub slot: f32,
  /// The material of a switch's collar and of a pad's rim.
  pub chrome: Material,
  /// The material of a pad's surface.
  pub surface: Material,
  /// The material of the frame around a selector's keys.
  pub selector: Material,
  /// The materials of white keys and of black keys.
  pub keys: [Material; 2],
  /// The color a key is lit in while its note is down.
  pub played: Vec3,
}

impl Default for Style {
  /// Returns cream knobs over names and amber readouts.
  ///
  /// - Knobs turn through [`parts::KNOB_SWEEP`].
  /// - Labels are 7 points tall in pale gray ink, 54 points under a part's middle.
  /// - Readouts are 64 by 20 points of glass, 80 points under a part's middle, with room for 8
  ///   letters 7 points tall.
  /// - Screens are the glass of a vacuum fluorescent display with cells a point and a half
  ///   apart, in a black glossy bezel.
  /// - Buttons, keys and pucks are pale rubber, and a selector's chosen key is lit amber.
  ///   Lettering on keys is 7 points tall in near black ink.
  /// - Buttons and keys sit in a dark gap 2 points wide.
  /// - Faders have a black glossy cap with a white stripe, in a slot 5 points wide.
  /// - Collars and rims are chrome, pads have a black glossy surface, and selectors a darker
  ///   chrome frame.
  /// - A keybed's keys are glossy ivory and black, and lit amber while their notes are down.
  fn default() -> Self {
    let rubber = Material::silicone(Vec3::splat(0.62));
    Self {
      ink: Material::ink(Vec3::splat(0.88)),
      knob: [
        Material::satin(Vec3::new(0.74, 0.72, 0.66)),
        Material::matte(BLACK),
      ],
      sweep: parts::KNOB_SWEEP,
      label_offset: Vec2::new(0.0, 54.0),
      label_tall: 7.0,
      readout_offset: Vec2::new(0.0, 80.0),
      readout_half: Vec2::new(32.0, 10.0),
      readout_tall: 7.0,
      readout_room: 8,
      readout_ink: AMBER.extend(1.0).to_array(),
      selected: [0.45, 0.28, 0.05, 1.0],
      glass: Material::display_glass(Vec3::new(0.012, 0.016, 0.018), 1.5),
      bezel: Material::glossy(BLACK),
      rubber,
      // lit evenly and low, so that no hot middle or bloom covers the ink on it
      chosen: rubber.lit(AMBER, 0.35, 0.0),
      key_ink: Material::ink(Vec3::splat(0.06)),
      key_tall: 7.0,
      gap: 2.0,
      cap: [
        Material::glossy(Vec3::splat(0.04)),
        Material::matte(Vec3::splat(0.9)),
      ],
      slot: 5.0,
      chrome: Material::chrome(Vec3::splat(0.8)),
      surface: Material::glossy(Vec3::splat(0.02)),
      selector: Material::chrome(Vec3::splat(0.7)),
      keys: [
        Material::glossy(Vec3::new(0.95, 0.94, 0.9)),
        Material::glossy(BLACK),
      ],
      played: AMBER,
    }
  }
}

/// A panel of parts, each bound to a parameter.
///
/// `P` is a parameter as the window takes it: a [`Param`] for a window of its own, and a
/// [`Bound`](window::nice_plug::Bound) for a plugin's editor.
///
/// # Examples
///
/// A part with a look of the caller's own is a [`Panel::control`] and a [`Panel::draw`]
/// closure.
///
/// ```
/// use std::sync::Arc;
///
/// use potpot_panel::Panel;
/// use potpot_panel::potpot::glam::{Mat4, Vec2, Vec3};
/// use potpot_panel::potpot::{Material, Mesh, Object};
/// use potpot_panel::window::Param;
/// use potpot_panel::window::controls::interaction::{Dial, Drag, Target};
///
/// let mut panel = Panel::new("level", [200.0, 80.0]);
/// let level = panel.param(Param::free(Dial::linear([0.0, 1.0], 0.5, None, 2, "")));
/// // a bead that slides 160 points across
/// let bead = (panel.control(level))
///   .drag(Drag::Along { way: [1.0, 0.0], turn: 1.0 / 160.0 })
///   .id();
/// let mesh = Arc::new(Mesh::lathe(&[[8.0, 0.0], [8.0, 6.0], [0.0, 6.0]], 24, true));
/// panel.draw(move |frame, drawn| {
///   let at = Vec2::new(20.0 + 160.0 * frame.value(level), 40.0);
///   drawn.extend([Object {
///     mesh: Arc::clone(&mesh),
///     transform: Mat4::from_translation(at.extend(0.0)),
///     material: Material::glossy(Vec3::splat(0.1)),
///     picture: Vec::new(),
///   }]);
///   drawn.spot(at, 8.0, Target::Control(bead.place()));
/// });
/// let (settings, params, controls, _face) = panel.into_parts();
/// assert_eq!(settings.size, [200.0, 80.0]);
/// assert_eq!((params.len(), controls.len()), (1, 1));
/// ```
pub struct Panel<P> {
  /// The settings the panel's window opens with.
  ///
  /// Their size is the panel's.
  pub settings: Settings,
  /// The light over the panel.
  pub light: Light,
  /// How crude the panel's picture is.
  pub look: Look,
  /// The lowest and highest z anything on the panel reaches.
  pub heights: [f32; 2],
  /// How far a point slides across the picture per unit height.
  pub lean: Vec2,
  /// The material of the plate under the parts, if any.
  pub plate: Option<Material>,
  /// The look of the parts added from here on.
  pub style: Style,
  params: Vec<P>,
  controls: Vec<Control>,
  /// The parts on each page so far.
  ///
  /// A page past the last here has none yet.
  pages: Vec<Sheet>,
  /// The place of the page that parts added next land on.
  page: usize,
  /// The meshes of each knob made so far.
  ///
  /// Knobs alike share them.
  knobs: Vec<(Knob, [Arc<Mesh>; 2])>,
  /// The meshes of each meter's light and seat made so far.
  ///
  /// Meters alike share them.
  meters: Vec<(Meter, [Arc<Mesh>; 2])>,
  screens: Vec<Mounted>,
}

impl<P> Panel<P> {
  /// Creates a panel called `title`, `size` points wide and high.
  ///
  /// The panel has no parameters and no parts yet. It is lit by [`Light::default`] and looks as
  /// [`Look::default`] has it. Its heights reach from 8 points under the plate's face to 40
  /// over it, and it leans a quarter of a point up the picture for each point of height, so that
  /// the fronts of its parts show. Its plate is dark brushed metal, and its parts take
  /// [`Style::default`].
  pub fn new(title: impl Into<String>, size: Point) -> Self {
    Self {
      settings: Settings::new(title, size),
      light: Light::default(),
      look: Look::default(),
      heights: [-8.0, 40.0],
      lean: Vec2::new(0.0, -0.25),
      plate: Some(Material::brushed(Vec3::new(0.24, 0.25, 0.28))),
      style: Style::default(),
      params: Vec::new(),
      controls: Vec::new(),
      pages: Vec::new(),
      page: 0,
      knobs: Vec::new(),
      meters: Vec::new(),
      screens: Vec::new(),
    }
  }

  /// Adds a parameter to the panel.
  pub fn param(&mut self, param: P) -> Parameter {
    self.params.push(param);
    Parameter(self.params.len() - 1)
  }

  /// Sets the page that the parts added next land on.
  ///
  /// The page is known by its place among the panel's pages, of which
  /// [`Settings::pages`] has the count. Parts land on the first page until this is called.
  ///
  /// # Panics
  ///
  /// Panics if `page` is not one of the panel's pages.
  pub fn page(&mut self, page: usize) {
    assert!(page < self.settings.pages, "the page is one of the panel's");
    self.page = page;
  }

  /// Returns the panel's settings, parameters, controls and face.
  ///
  /// They are what [`window::open`] and [`window::picture`] take, with a [`Lit`] made from the
  /// face as the skin. Each page has the plate under its parts.
  ///
  /// # Panics
  ///
  /// Panics if a part is on a page past the count of [`Settings::pages`].
  pub fn into_parts(mut self) -> (Settings, Vec<P>, Vec<Control>, Face) {
    let count = self.settings.pages;
    assert!(
      self.pages.len() <= count,
      "every page with parts is one of the panel's"
    );
    self.pages.resize_with(count, Sheet::default);
    let mut screens: Vec<Vec<face::Screen>> = (0..count).map(|_| Vec::new()).collect();
    let size = Vec2::from(self.settings.size);
    let mut plate = Drawn::default();
    if let Some(material) = self.plate {
      plate.put(parts::plate(size.x, size.y, PLATE), Vec2::ZERO, material);
    }
    // the plate comes before the objects the screens' faces were counted among
    let ahead = plate.objects.len();
    for mounted in self.screens {
      screens[mounted.page].push(face::Screen {
        face: ahead + mounted.face,
        layers: mounted.layers,
      });
    }
    let pages = (self.pages.into_iter().zip(screens))
      .map(|(sheet, screens)| {
        // each page's scene has its plate, whose mesh they share
        let mut objects = plate.objects.clone();
        objects.extend(sheet.fixed.objects);
        let mut targets = plate.targets.clone();
        targets.extend(sheet.fixed.targets);
        let scene = Scene {
          size,
          heights: self.heights,
          lean: self.lean,
          light: self.light,
          look: self.look,
          objects,
          lamps: sheet.fixed.lamps,
        };
        face::Page::new(scene, targets, sheet.beds, sheet.elements, screens)
      })
      .collect();
    let face = Face::new(pages, self.light, self.settings.page);
    (self.settings, self.params, self.controls, face)
  }

  /// Returns the place of one of this panel's parameters.
  ///
  /// It fails at the call that took `parameter`, not later where the window counts them.
  fn place_of(&self, parameter: Parameter) -> usize {
    assert!(
      parameter.place() < self.params.len(),
      "the parameter is one of this panel's"
    );
    parameter.place()
  }

  /// Adds a control on the page parts land on, and returns it.
  fn push_control(&mut self, mut control: Control) -> ControlId {
    control.page = self.page;
    self.controls.push(control);
    ControlId(self.controls.len() - 1)
  }

  /// Returns the parts so far on the page that parts land on.
  fn sheet(&mut self) -> &mut Sheet {
    if self.pages.len() <= self.page {
      self.pages.resize_with(self.page + 1, Sheet::default);
    }
    &mut self.pages[self.page]
  }
}

/// The parts on one of a panel's pages, as they are added.
#[derive(Default)]
struct Sheet {
  /// The objects that never move.
  fixed: Drawn,
  /// The parts that are drawn again for each frame.
  elements: Vec<Element>,
  /// The keybeds, where a press plays a key.
  beds: Vec<Bed>,
}

impl Panel<Param> {
  /// Opens a window on the panel.
  ///
  /// The window is the one [`window::open`] opens, with a [`Lit`] drawing the panel.
  ///
  /// # Errors
  ///
  /// Returns an error if a side of the panel's size is not a finite number of points, one at
  /// least.
  ///
  /// Returns an error if the system cannot make the window.
  ///
  /// Returns an error if the window cannot be set up in it.
  ///
  /// # Panics
  ///
  /// Panics if a part is on a page past the count of [`Settings::pages`].
  pub fn open<W: HasWindowHandle>(
    self,
    opening: Opening<'_, W>,
  ) -> Result<Opened, baseview::Error> {
    let (settings, params, controls, face) = self.into_parts();
    potpot_window::open(settings, params, controls, opening, |gpu| {
      Lit::new(gpu, face)
    })
  }
}

impl<P> fmt::Debug for Panel<P> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Panel")
      .field("settings", &self.settings)
      .field("parameters", &self.params.len())
      .field("controls", &self.controls)
      .field("page", &self.page)
      .finish_non_exhaustive()
  }
}

/// A part just put on a panel.
///
/// It takes a label, a readout and the way a drag turns it.
pub struct Placed<'a, P> {
  panel: &'a mut Panel<P>,
  control: ControlId,
  /// The part's middle on the panel.
  at: Vec2,
}

impl<P> Placed<'_, P> {
  /// Adds the part's name by it.
  ///
  /// It is printed in [`Style::ink`], [`Style::label_offset`] from the part's middle.
  pub fn label(self, text: &str) -> Self {
    let style = self.panel.style;
    let at = self.at + style.label_offset;
    self.panel.letters(text, at, style.label_tall, style.ink);
    self
  }

  /// Sets the way a drag turns the part.
  ///
  /// On a [`Panel::pad`] it sets only the drag that turns `up`. It replaces the one that keeps
  /// the puck to the pointer, and a drag across still turns `across` as before. On a
  /// [`Panel::fader`] it replaces the drag that keeps the cap to the pointer. A
  /// [`Panel::button`] or [`Panel::switch`] is pressed, not dragged, so it changes nothing there.
  pub fn drag(self, drag: Drag) -> Self {
    self.panel.controls[self.control.place()].feel.drag = drag;
    self
  }

  /// Returns the part's control.
  pub fn id(self) -> ControlId {
    self.control
  }
}

impl<P> fmt::Debug for Placed<'_, P> {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    f.debug_struct("Placed")
      .field("control", &self.control)
      .field("at", &self.at)
      .finish_non_exhaustive()
  }
}
