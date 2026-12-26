# shojiwm-clock

A system clock app for [ShojiWM](https://github.com/roland-mgn/ShojiWM), and the place where a new look for the whole desktop gets tried out first. The name is provisional.

## Status

No clock features yet. The project is at the setup and design stage.

## Planned

From the [first window sketch](docs/sketches/s1-window.jpeg), a sidebar with five sections:

- **Timezones:** a scrolling grid of glass cards, one analog clock per city
- **Alarm**
- **Stopwatch**
- **Timer**
- **Pomodoro**

The sketch also has a search field and an Edit button. Apple Clock is the main inspiration, reimagined rather than copied.

## Look

Not settled. The aim is a daily-driving style that replaces or evolves Crystal Ice, follows the readability and UX of Apple's Liquid Glass, and matches the liquid feel of the Live Activities on the `feat/live-activities` branch of [shoji-bar-4](https://github.com/roland-mgn/shoji-bar-4). The starting point is dark glass with white text. Three directions have been previewed: Thaw, Night and Lens.

Once a look works well here, it moves to the rest of the desktop.

## History

[notes.md](notes.md) keeps every look, layout and change, with the values needed to bring an old one back.

## Build

Rust, on the [AntiWebUI fork](https://github.com/roland-mgn/AntiWebUI) that shoji-bar-4 uses. On Ubuntu, install the libraries first:

```sh
sudo apt install libxcb1-dev libxkbcommon-dev libxkbcommon-x11-dev libfontconfig-dev libfreetype-dev
cargo run
```

For now this opens an empty window.
