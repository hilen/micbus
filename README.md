# MicBus

MicBus mixes every microphone on the Mac into one virtual microphone. A call app
like Preply or Zoom picks "MicBus 2ch" as its mic and hears the mix, for example
a guitar interface and a voice mic at the same time. Each mic also has a monitor
toggle, so you can hear yourself through the default output.

Built on the [hilen](https://github.com/hilen/test-engine) engine. The UI is one
skeuomorphic patch board: an IN panel with a row per microphone and an OUT panel
with one socket per row, standing for the virtual device.

## Using it

- A cable from a mic jack to its OUT socket means the mic is in the mix. Drag a
  cable end off the socket to unplug it, drag it back to reconnect. New installs
  start with every mic plugged in.
- The fader sets that mic's gain, 0 to 2.
- The toggle switch turns self monitoring for that mic on and off. On means the
  mic also plays through the default output, so you hear yourself.
- The LED next to each row shows live signal. The lamps on the OUT panel show
  the mix level. The status line at the bottom says where the mix goes.
- Wires, toggles and gains persist in `~/.micbus`.

## Virtual device

macOS only lets a HAL driver create an audio device, so MicBus ships one at
`driver/MicBus.driver`. On first launch, when no MicBus or BlackHole device
exists, the app asks for the admin password once, copies the driver to
`/Library/Audio/Plug-Ins/HAL/` and restarts `coreaudiod`. No manual steps.

The driver is a renamed build of [BlackHole](https://github.com/ExistentialAudio/BlackHole),
GPL-3.0. Rebuilding it needs the BlackHole source and Xcode:

```bash
xcodebuild -project BlackHole.xcodeproj -target BlackHole -configuration Release \
  CONFIGURATION_BUILD_DIR=build PRODUCT_BUNDLE_IDENTIFIER=vladas.micbus.driver \
  CODE_SIGN_IDENTITY="-" \
  GCC_PREPROCESSOR_DEFINITIONS='$GCC_PREPROCESSOR_DEFINITIONS kDriver_Name=\"MicBus\" kPlugIn_BundleID=\"vladas.micbus.driver\" kPlugIn_Icon=\"BlackHole.icns\"'
```

If a plain BlackHole is already installed, MicBus uses it instead of installing
its own driver.

## Code layout

- `src/audio/` — the mixer. cpal streams per device, one ring buffer per input
  and output pair, linear resampling between device rates, per input gain and
  peak in lock free atomics. macOS only behind `cfg`, other platforms get a stub
  so the UI still builds everywhere.
- `src/ui/patch_board.rs` — the whole board: the style palette, the painters for
  jacks, faders, toggles, lamps, screws and cables over the engine's gradient
  paints, and the touch handling for drags.
- `src/ui/root_screen.rs` — wires the board to the mixer, drives the driver
  install and the status line.
- `src/driver.rs` — driver bundle lookup and the privileged install.
- `src/settings.rs` — per mic settings as one JSON file through `OnDisk`.
- `src/bin/gallery.rs` — the design gallery used to pick the board style.

## Development

```bash
cargo run                 # the app
cargo test                # resampler tests
cargo run --bin gallery   # style gallery
```

The mixer runs on the main thread because cpal streams are not Send. Audio
callbacks only touch ring buffers and atomics, never allocate and never lock.
