# shojiwm-clock

A system clock app for [ShojiWM](https://github.com/roland-mgn/ShojiWM), and the place where a new look for the whole desktop gets tried out first. The name is provisional.

![The clock in the dark theme](docs/app/2026-12-27-one-look-dark.jpg)

## Status

This is the second beta, `0.2.0-beta.2`.

- **Timezones:** a scrolling grid of clocks, one per city, with a search that opens out of its button into a list of 6258 cities to pin. Behind each clock is the sky over its city: blue by day, red as the sun sets, and at night with stars that turn as the real ones do. In the light theme it is paler. In a narrow window they are wide, low cards with the clock on the left. Built.
- **World view:** opens from the globe button over the whole main section, and every clock lands on its city. A globe and a flat map with the saved cities, their time, and day and night. Built.
- **Edit:** pick cities, alarms or timers and delete them, or drag cities into another order. Built.
- **Stopwatch:** a big dial of water glass. A drop glides round its rim once a minute with a lamp in the system colour behind it, a lap falls off it into the list, and a reset has everything flow back. It keeps counting while the window is closed. Built.
- **Timer:** several at once, each a flat card with a ring that empties. Four chips start the times you use most with one click. Or set a time with wheels or arrows, twist a dial to change it, and give each one a name and a colour. Drag them into another order at any time. They keep counting while the window is closed. Built.
- **Alarm:** the day as a ring of sky, with a drop of water glass on it for each alarm. Press the ring to add one, and drag it to another time. The ring turns into a list and back, where the last row adds one. Each has its own days, sound and snooze. When one rings, the island of the clock in shoji-bar-4 opens with Stop and Snooze, or a notification without that bar, also with the window closed. Built.
- **Commands:** `shojiwm-clock timer 10m tea`, `timer pause`, `stopwatch start`, `alarm 7:30 wake up`, `stop`, `snooze`. They work without the window. `shojiwm-clock help` has them all. Built.

The sections are a bar with their names in the middle of the top. The selected one has a pill behind it, which turns into a clear drop on its way to another one and can be dragged there. In a narrow window it is a bar of icons at the bottom.

Apple Clock is the main inspiration, reimagined rather than copied. Corners, edges, buttons and bars have the sizes that Apple gives them on the Mac.

## Look

Three materials, each in its place: a black window of frosted glass that the desktop shines through a little, clocks of water glass in the sky of their city, the bar of sections, buttons and the search of water glass, and toggles that are held by a clear drop. What scrolls out of view melts into the window. `notes.md` has them as L22 to L43, with all the values, and the sizes as S3 to S20. Once a look works well here, it moves to the rest of the desktop.

To try other values, open [the materials page](docs/looks/2026-12-26-glass-materials.html), press "Copy values" and paste them into `~/.config/shojiwm-clock/materials.txt`. The open window follows the file. Without it the app uses `assets/materials.txt`. The page opens with the values of L19 to L21, which have more flow and rounder corners than the app has now.

## History

[notes.md](notes.md) keeps every look, layout and change, with the values needed to bring an old one back.

## Build

Rust, on the [AntiWebUI fork](https://github.com/roland-mgn/AntiWebUI) that shoji-bar-4 uses. On Ubuntu, install the libraries first:

```sh
sudo apt install libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libfontconfig-dev libfreetype-dev
cargo run
```

ShojiWM tells the app the system colour and light or dark, and learns the corners of the window from it, through `src/clock-glass.tsx` of the configuration in [roland-mgn/Linux](https://github.com/roland-mgn/Linux). Without it the app has its own colours. The window needs a Wayland compositor.

Opening the window also turns on a small helper that rings the alarms and timers while it is closed. It starts at login and sleeps until the next one. `systemctl --user disable --now shojiwm-clock-ringer.service` turns it off, and it stays off.

| Variable | For testing |
|---|---|
| `SHOJIWM_CLOCK_NOW=2026-12-26T16:42:10Z` | Stops the clock at a moment |
| `SHOJIWM_CLOCK_THEME=light` | Starts in the light theme, where ShojiWM doesn't say which it is |
| `SHOJIWM_CLOCK_SIZE=420x560` | Opens the window in another size |
| `SHOJIWM_CLOCK_HELPER=off` | Leaves the helper that rings as it is. Without it, that becomes the build that was opened last |
| `SHOJIWM_CLOCK_BENCH=stopwatch:10` | Opens a section, has it move for so many seconds and ends. `ANTIWEBUI_FRAME_STATS=out.csv` then tells what the frames took |
| `SHOJIWM_CLOCK_SOCKET=<path>` | The socket of another ShojiWM, such as that of `dev/preview.sh` |

`cargo run --example shot -- out.png` draws the window into a picture without a compositor. It can click and type first: see the top of `examples/shot.rs`.

`cargo run -- --glass` opens a window to set up the liquid glass of ShojiWM in. All glass on the screen changes while a slider moves, and Save keeps it in `~/.config/shojiwm/glass.json`.

The glass is drawn by ShojiWM where it has `shoji-liquid-glass-v1` ([roland-mgn/ShojiWM](https://github.com/roland-mgn/ShojiWM)), and by the clock itself elsewhere. `ANTIWEBUI_NO_GLASS=1` has the clock draw it anyway.

## Credits

- The lens of the glass is adapted from [ShojiWM](https://github.com/bea4dev/ShojiWM) (MIT License, Copyright (c) 2026 bea4dev).
- Coasts and cities: [Natural Earth](https://www.naturalearthdata.com), public domain.
- Font: [Roboto Flex](https://github.com/googlefonts/roboto-flex), SIL Open Font License (`assets/fonts/RobotoFlex-OFL.txt`).
- Numerals: M PLUS Rounded 1c Bold from [Google Fonts](https://github.com/google/fonts/tree/main/ofl/mplusrounded1c), cut down by `tools/numerals.py`, SIL Open Font License (`assets/fonts/ClockNumerals-OFL.txt`).
