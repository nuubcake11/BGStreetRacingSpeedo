![BG Street Racing Speedometer for GTA VI](assets/banner.png)

# BGStreetRacingSpeedo

![Release 0.1.1](https://img.shields.io/badge/release-v0.1.1-64f6f6?style=flat-square)
![Windows x64](https://img.shields.io/badge/Windows-x64-2882bf?style=flat-square)
![Direct3D 12](https://img.shields.io/badge/Direct3D-12-93c83e?style=flat-square)
[![GPL 3.0 or later](https://img.shields.io/badge/license-GPL--3.0--or--later-8899bb?style=flat-square)](LICENSE)

A customizable speedometer for **GTA VI on LARP 1.0.2.1**. Choose a dial, switch between km/h and mph, and position the overlay above the minimap or in the bottom-right corner. Press **F6** to preview changes while you play.

[Installation](#installation) · [Styles](#styles) · [Controls](#controls) · [Troubleshooting](#troubleshooting) · [Build from source](#build-from-source)

## Installation

1. Open **Releases** on this repository and download **bgstreesracingspeedo-0.1.1.zip**. Choose the release asset containing the DLL. GitHub's automatic source archives contain the code.
2. Close the game. Move any previous `villain_fpv.dll` or `StreetSpeedo.dll` outside the mods folder to avoid duplicate overlays.
3. Extract `mods/bgstreesracingspeedo.dll` into `Larp/mods/`. Enable it in the launcher if required.
4. Start the game and enter a vehicle. Press **F6** to customize the display and press it again to save.

**Upgrading?** Replace the DLL and keep `bgstreesracingspeedo.ini` beside it. To uninstall, close the game and remove the DLL.

## Styles

| BG_Standard | BG_Pulse |
| :---: | :---: |
| ![Circular tachometer with boost and nitrous dials](assets/standard.png) | ![Digital speed and horizontal RPM bar](assets/pulse.png) |
| Circular tachometer, digital speed and an optional wheelspin warning. | Compact RPM bar and large digits. A good fit above the minimap. |
| **BG_Frost** | **BG_Apex** |
| ![Blue dial with a glowing red needle](assets/frost.png) | ![Turquoise RPM ring with a digital display](assets/apex.png) |
| Ice-blue markings, a glowing needle and separate boost and nitrous gauges. | Turquoise RPM ring, segmented speed display and a blue nitrous bar. |

*These previews were rendered by the mod against a plain background. The game world shows through the transparent areas.*

## Controls

<img src="assets/editor.png" alt="F6 settings panel showing the Above Map preset and wheelspin toggle" width="320" align="right">

Press **F6** to open the editor, even on foot. Use the mouse to select options and drag sliders, or use the keyboard. While the editor is open, the game ignores the keyboard, mouse buttons and movement, and controllers. It continues to run, so stop the car first.

| Key | Action |
| --- | --- |
| **F6** | Open or save and close |
| **Tab** / **Shift + Tab** | Next / previous setting |
| **←** / **→** | Adjust the highlighted option |
| **↑** / **↓** | Move vertically when Position Y is selected |
| **Shift** + adjustment | Make finer adjustments |
| **Page Up / Down** or **Numpad + / −** | Resize from 50% to 200% |
| **U** | Switch units |
| **Home** | Restore defaults, including the colors of every style |
| **Shift + F9** | Hide or show the overlay outside the editor |

Xbox-type (XInput), DualSense and DualShock 4 controllers also work:

| Xbox | PlayStation | Action |
| --- | --- | --- |
| Hold **R3**, press **View** | Hold **R3**, press **Create** / **Share** or the touchpad | Open or save and close |
| **D-pad** or **left stick** up / down | Same | Previous / next setting |
| **D-pad** or **left stick** left / right | Same | Adjust the highlighted option |
| Hold **LB** | Hold **L1** | Make finer adjustments |
| **A** | **Cross** | Press **Reset colors** when it is highlighted |
| **B** | **Circle** | Save and close |

<br clear="all">

**Standard** starts in the bottom-right corner. **Above Map** centers a smaller display over the default minimap. Each preset saves its own scale and X/Y adjustments. If you use a custom HUD, fine-tune the position with the sliders.

### Colors

The **Colors** panel in the editor recolors the selected style. Each style keeps its own colors. Pick a part, then set its hue, saturation and brightness.

| Part | What it colors |
| --- | --- |
| **Main** | Markings, units and most labels, or the RPM bar and ring |
| **Accent** | Needles and the redline |
| **Detail** | White parts, such as the speed digits or the plate behind them |

**Reset colors** restores the selected style only. With the keyboard, reach it with **Tab** and press **←** or **→**. Colors are saved in `bgstreesracingspeedo.ini` when you close the editor.

## Reading the gauges

- **Speed, gear, RPM and nitrous** use vehicle telemetry.
- **Boats and aircraft** show speed and RPM only. **Bicycles and kayaks** show speed only, as does any boat or aircraft without engine data. Road vehicles show every gauge.
- **Boat/aircraft knots** is off by default. Turn it on in the editor to show speed in knots (KTS) in boats, kayaks and aircraft. Other vehicles keep your km/h or mph setting.
- **Boost** is simulated on a 0–1 scale. It follows throttle input until you press W, then follows W until you switch vehicles. At full throttle, upshifts briefly drop boost to about 56%. Boost recovers faster as RPM rises.
- **Tracking control icon** is an optional amber wheelspin warning available on all four styles. It flashes when a driven wheel slips under throttle below 60 km/h. It requires wheel telemetry and does not change vehicle handling.

![Wheelspin warning on all four styles](assets/tracking.png)

## Troubleshooting

**The mouse is locked in the editor, or keys still reach the game**

Check `bgstreesracingspeedo.log` beside the DLL. The `input hooks` line shows `true` for each kind of input the mod can read and block.

With TrueKeys 0.6.3, find the existing `[options]` section in `truekeys.ini`, set the following value and restart the game.

```ini
[options]
overlay_key = F6
```

TrueKeys uses F6 to release the cursor and suspend gameplay keys and clicks. Restore the previous value if you uninstall the mod.

**The overlay is missing**

Check the DLL path and launcher settings, enter a vehicle, then try **Shift + F9** with the editor closed. Check `bgstreesracingspeedo.log` beside the DLL for startup errors.

**Compatibility**

The overlay reads vehicle data without changing fuel, engine damage, camera or transmission settings. Compatibility with the native fuel and engine indicators still needs in-game verification.

## Build from source

Use Rust 1.98.1 for `x86_64-pc-windows-msvc` and Visual Studio Build Tools with C++ support. Run these commands from the repository root.

```powershell
cargo test --offline
cargo build --release --offline
```

The compiled DLL is written to `target/release/bgstreesracingspeedo.dll`.

## Credits and license

This independent project adapts Windows and Direct3D integration, drawing code, font and telemetry readings from [Villain-GH/Villain-FPV 1.5.2](https://github.com/Villain-GH/Villain-FPV).

Modified on December 30, 2026. Distributed under [GPL-3.0-or-later](LICENSE).


