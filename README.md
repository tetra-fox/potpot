# potpot

![potpot's controls](img/screen.png)

Panels for audio plugins built on a [baseview](https://github.com/RustAudio/baseview)
window, drawn live on the GPU as a lit 3D scene. Controls, lamps and lettering are geometry
under one light, so shadows, shine and the spill of a lamp come from the scene.

## Crates

| Crate             | Description                                                                                                  |
| ----------------- | ------------------------------------------------------------------------------------------------------------ |
| `potpot`          | Draws a lit scene of parts with wgpu and returns the object under a point                                    |
| `potpot-controls` | What a panel's controls do and its displays plot, with no look and no dependencies                           |
| `potpot-window`   | A baseview window for a panel of controls, and an editor for [nice-plug](https://crates.io/crates/nice-plug) |
| `potpot-panel`    | Parts of a lit plugin panel, each bound to a parameter                                                       |

## Usage

```sh
just example demo                   # an instrument's face, with its settings behind SETUP
just example gallery                # a page for each kind of part, switched by tabs
just example equalizer              # dots, knobs and faders on the same four bands
just example compressor             # a curve to drag, and meters from an audio thread
just example synth                  # a wave, a filter and an envelope on screens, and keys
just example flat                   # a panel drawn with flat shapes alone
just render demo out.png            # any of those, drawn to a file with no window
just render demo out.png 2 --page 1 # the demo's settings, at twice its size
just render gallery out.png knobs   # one page: knobs, faders, buttons, lights, rings, meters, pads, screens, selectors, retro, industrial, materials
```

A panel of two knobs, in a window of its own:

```rust,no_run
use potpot_panel::Panel;
use potpot_panel::potpot::parts::Knob;
use potpot_panel::window::controls::interaction::Dial;
use potpot_panel::window::{Opening, Param, baseview};

fn main() -> Result<(), baseview::Error> {
  let mut panel = Panel::new("pan and gain", [240.0, 150.0]);
  let pan = panel.param(Param::free(Dial::linear([-100.0, 100.0], 0.0, None, 0, "")));
  let gain = panel.param(Param::free(Dial::linear([-24.0, 24.0], 0.0, None, 1, " DB")));
  let knob = Knob::chicken_head(22.0, 18.0);
  panel.knob(pan, [70.0, 55.0], knob).label("PAN").readout();
  panel.knob(gain, [170.0, 55.0], knob).label("GAIN").readout();
  panel.open(Opening::alone())?.window.run_until_closed()
}
```

`potpot_window::picture` draws a panel to pixels with no window, and `potpot_window::nice_plug`
makes one the editor of a plugin. A panel drawn some other way is a `potpot_window::Skin`, as
in `crates/potpot-window/examples/flat.rs`.

## Platform support

The window draws with Vulkan, Direct3D 12 or Metal, on a graphics device with BC texture
compression, which the renderer's texture sets are stored in.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
