# Notes: every iteration of the clock app

Each look, layout and feature has a short ID, so you can ask for one by name: "go back to L0" or "add F2 back". Nothing is removed from this file. A replaced entry is marked as replaced and keeps its values.

## Where things stand

| | Current |
|---|---|
| Look | Not picked. L1 (Night) is the starting point. |
| Layout | S1, sketch only |
| Features | None built |

## How to go back

- **A look or layout that was only previewed:** its values and pictures are below. Nothing in the app has to be undone.
- **Something that was built:** its entry names the pull request. Find the commit with `git log --oneline --grep "#<number>"`, then `git show <commit>` to read it, `git revert <commit>` to undo it, or `git checkout <commit> -- <path>` to bring back a file as it was then.
- **A removed feature:** check out its files from the last commit that had them, in the same way.

## Looks

| ID | Name | State |
|---|---|---|
| L0 | Crystal Ice (taken to be the "broken ice" style) | What shoji-bar-4 `main` uses. To be replaced or evolved. |
| L1 | Night | Starting point for the clock. Previewed. |
| L2 | Thaw | Previewed, not picked. The effect looked broken and was hard to understand. |
| L3 | Lens | Previewed, not picked. The constant glow on the borders was not liked. |
| L4 | Rain on deep glass | Previewed live, waiting for a pick |
| L5 | Meniscus with sundial | Previewed live, waiting for a pick |
| L6 | Fluted with prism | Previewed live, waiting for a pick |
| L7 | Still water with caustics | Previewed live, waiting for a pick |

L1 to L3 exist as a browser preview only: [the comparison page](docs/looks/2026-12-26-three-directions.html) (download it and open it in a browser). The preview's blur is the browser's, not ShojiWM's.

L4 to L7 are a live WebGL preview: [the combinations page](docs/looks/2026-12-26-liquid-combinations.html) (download it and open it in a browser). They replace painted highlights with real refraction, and none has a constant border glow.

### L0: Crystal Ice

Source: shoji-bar-4 at `be7bbae`, `src/theme.rs` (`git show be7bbae:src/theme.rs`). The colour mixes are at the default accent, 0.5.

| Surface | Dark mode | Light mode |
|---|---|---|
| Pill (bar, dock, OSD) | surface_container, 0.24 toward primary, alpha set per user (dock 0.34, OSD 0.42) | white, 0.30 toward primary_container, alpha + 0.08, at most 0.65 |
| Panel | surface_container, 0.16 toward primary, alpha 0.36 | white, 0.26 toward primary_container, alpha 0.36 |
| Context menu | same mix as panel, alpha 0.42 | same mix as panel, alpha 0.42 |
| Card | `#222836` at 0.42 | `#f6f9ff` at 0.52 |
| Inner tile | `#2a3142` at 0.44 | `#ffffff` at 0.56 |
| Nested element | white at 0.08 | white at 0.40 |
| Hairline border | `#eaf4ff` at 0.18 | white at 0.72 |
| Menu hover | primary at 0.26 | primary at 0.22 |
| Menu separator | on_surface at 0.12 | on_surface at 0.10 |

- **Edge:** a 1 px inset rim, `#f4fbff` at 0.56, and a drop shadow (2 px down, 8 px blur, black at 0.18 to 0.22).
- **Tint slider** (default 0.4): moves the fills, except nested elements, toward clear slate (`#5a6474` dark, `#aab3c0` light, up to 0.6 of the way) or toward deep (`#030407` dark, `#ffffff` light, up to 0.82). Alpha does not change.

### L1: Night, the Live Activity glass

![L1 Night on a light and a dark wallpaper](docs/looks/l1-night.jpg)

The same in light and dark mode. Source for the values used in the bar: shoji-bar-4 branch `feat/live-activities` at `5df6ced`, in `src/theme.rs`, `src/liquid.rs` and `src/shaders/liquid.wgsl`.

| Token | Value |
|---|---|
| Glass | `#0b0e14` at 0.52, shadow 0.18 |
| Text | white at 1.0, 0.62 (muted), 0.16 (faint) |
| Status | blue `#8ecbff`, waiting `#ffc069`, done `#7fe0ae`, failed `#ff8590` |
| Bar pill | solid `#0d1017`, 1 px inset white at 0.12, drop shadow 2 px / 8 px black at 0.30 |
| Shape | corner radius 24, up to 3 shapes that merge within 26 px |
| Light | rim along the edge, white 0.13 at the bottom to 0.26 at the top, inner sheen 0.05 |

Motion, as spring stiffness / damping ratio:

| Spring | Value | Used for |
|---|---|---|
| lead | 260 / 0.80 | the edge leaving the bar |
| trail | 170 / 0.92 | the edge next to the bar |
| along | 300 / 0.84 | moving along the bar |
| home | 620 / 1.0 | going back into the bar |
| swap | 580, 390, 620 / 1.0 | one island taking another's place |
| resize | 300 / 0.94 | content getting taller or shorter |
| back | 420 / 0.82 | pulled, but not far enough |

Gestures: 6 px before a direction locks, one third of the way or a 650 px/s flick to commit.

In the preview the glass has a 16 px blur, and the clock card has a top sheen (white 0.08 fading out by 44%).

### L2: Thaw, an evolved Crystal Ice

![L2 Thaw on a light and a dark wallpaper](docs/looks/l2-thaw.jpg)

Keeps the cold frosted body, the icy edge and ink that follows light or dark mode. Adds a diagonal glint across the clock card, like the streaks in the sketch.

| Token | Light mode | Dark mode |
|---|---|---|
| Ink | `#16202e` | `#f3f7fc` |
| Body (160° gradient) | `rgba(249,252,255,.56)` to `rgba(218,230,243,.5)` | `rgba(74,84,100,.52)` to `rgba(14,18,26,.56)` |
| Blur | 20 px, saturation 1.15 | 20 px, saturation 1.1 |
| Rim, 1 px then 4 px inset | `rgba(244,251,255,.7)`, `rgba(255,255,255,.12)` | `rgba(234,244,255,.3)`, `rgba(255,255,255,.05)` |
| Drop shadow | `0 12px 28px rgba(18,40,70,.16)` | `0 12px 28px rgba(0,0,0,.3)` |
| Accent | `#3d78c4` | `#8fb8ea` |

Secondary ink is the ink at 0.72. The glint is two thin bands on a 118° gradient, white 0.42 at 38% and white 0.24 at 61%, at 0.6 strength in dark mode.

### L3: Lens, adaptive and tinted

![L3 Lens on a light and a dark wallpaper](docs/looks/l3-lens.jpg)

The glass takes the colour scheme's primary tint and has a bright inner edge like a lens. The ink is picked from the brightness of the wallpaper behind it, which needs new code.

| Token | Light wallpaper | Dark wallpaper |
|---|---|---|
| Ink | `#141220` | `#ffffff` |
| Body (135° gradient) | white 0.62 to 0.48 | `rgba(50,42,76,.54)` to `rgba(18,16,28,.5)` |
| Corner tint (top left) | `rgba(103,80,164,.24)` | `rgba(208,188,255,.24)` |
| Blur | 24 px, saturation 1.6 | 24 px, saturation 1.5 |
| Inner edge | 1 px white .75, 16 px glow white .34 | 1 px white .26, 16 px glow `rgba(208,188,255,.16)` |
| Sheen (150°, gone by 36%) | white .40 | white .16 |
| Drop shadow | `0 14px 30px rgba(44,32,76,.18)` | `0 14px 30px rgba(0,0,0,.34)` |
| Text shadow | `0 1px 1px rgba(255,255,255,.35)` | `0 1px 2px rgba(0,0,0,.3)` |
| Accent | `#6750a4` | `#d0bcff` |

Secondary ink is the ink at 0.72 on light and 0.74 on dark.

### L4 to L7: what they share

Values are from the `DRAW` and `SIM` shaders and the `Stage` class in the combinations page. Lengths are CSS px. `t` runs from 0 at the edge to 1 at the end of the edge band.

| Token | Value |
|---|---|
| Merging | smooth union over 30 px |
| Springs, stiffness / damping ratio | 170 / 0.52 back home, 620 / 0.80 while dragged |
| Stretch while moving | speed / 5200 per axis, at most 0.13 |
| Ripples | wave equation at half resolution, 120 steps a second, factor 0.30, reflecting off the glass edge |
| Tap | drop 9 px wide, strength 0.9 |
| Ink, light glass | `#0f1a24`, secondary at 0.82 |
| Ink, dark glass | `#ffffff`, secondary at 0.86 |
| Radius | cards 38, alarm and buttons 27, bar pill 19 |

| Token | L4 | L5 | L6 | L7 |
|---|---|---|---|---|
| Edge band | 18 px | 15 px, up to 2.1 times wider on the leading side | 10 px | 16 px |
| Edge bend | 44 px inward, `(1-t)^2.2` | 30 px outward, `(1-t)^2` | 18 px inward, `(1-t)^2` | 34 px inward, `(1-t)^2.2` |
| Bend by ripples | 160 | 46 | 40 | 200 |
| Ripple damping per step | 0.974 | 0.972 | 0.955 | 0.990 |
| Blur radius setting | 5 | 9 | 3.2 | 7 |
| Body, light background | `rgb(7,11,17)` at 0.46 edge to 0.70 centre, up to 0.17 more over bright areas | `rgb(246,250,252)` at 0.20 to 0.56 | `rgb(245,249,251)` at 0.56 | `rgb(237,251,252)` at 0.30 to 0.46 |
| Body, dark background | same as light | `rgb(13,20,31)` at 0.20 to 0.58 | `rgb(14,20,29)` at 0.54 | `rgb(8,26,36)` at 0.30 to 0.52 |

### L4: Rain on deep glass

![L4 on a day and a night background](docs/looks/l4-rain-deep-glass.jpg)

Dark glass that absorbs more where it is thick, with rain rings all over the surface. White ink on every background. Rain slider default 0.32, giving `150 * amount^2` drops a second across all pieces. Each drop is 3.2 to 5.8 px wide with strength 0.50 to 1.10. Redraws for as long as it rains.

### L5: Meniscus with sundial

![L5 at 9:30 and at 20:00](docs/looks/l5-meniscus-sundial.jpg)

Flat clear glass whose edge curls up. One sun (6:00 to 18:00) or moon crosses the desktop. The glint is about 24 px long on the edge nearest to it, and the shadow falls away from it (black 0.25 by day, 0.16 by night). Still at rest.

### L6: Fluted with prism

![L6 while moving, on a day and a night background](docs/looks/l6-fluted-prism.jpg)

Upright ribs 13 px wide, each shifting the background by up to 27 px either way. While moving, red and blue split apart by up to 22 px either way, full at 420 px/s, gone at rest. Still at rest.

### L7: Still water with caustics

![L7 after a tap, on a day and a night background](docs/looks/l7-still-water-caustics.jpg)

Clear glass that is flat until tapped. In place of a shadow, light lands 20 px right and 44 px below as moving lines (pattern size 150 px, speed 0.55), and answers the ripples. The light keeps drifting at rest.

### Readability in the preview

Contrast ratios to 1, measured behind the text on stand-in wallpapers. WCAG AA asks for 4.5 on normal text and 3 on large text such as the time. Bold is below that.

| Look | Light: time, caption, labels | Dark: time, caption, labels |
|---|---|---|
| L1 Night | 4.9, **3.2**, 4.6 | 18.1, 7.4, 16.4 |
| L2 Thaw | 12.9, 5.5, 12.4 | 10.6, 6.7, 9.9 |
| L3 Lens | 15.8, 6.7, 15.1 | 16.1, 9.5, 12.8 |

L2's numbers assume light or dark mode matches the wallpaper. When they don't match, it drops to about 3:1.

L4 to L7, measured the same way on the day, night and app window backgrounds, with rain falling on L4, ripples on L7, and L5 and L6 at rest. The lowest value of any text was 5.7 (L4), 6.7 (L5), 5.5 (L6) and 5.6 (L7).

## Layouts

### S1: first window sketch (25 December 2026)

![Hand-drawn window with a sidebar and a grid of glass clock cards](docs/sketches/s1-window.jpeg)

- Window buttons and a sidebar toggle at the top left.
- Sidebar: Timezones, Alarm, Stopwatch, Timer, Pomodoro.
- Top bar: a round button, a centred search field, Edit.
- A scrolling grid, three columns wide, of glass cards with an analog clock and a city name, fading at the bottom edge.

## Features

| ID | Feature | State |
|---|---|---|
| F1 | Timezones | Planned |
| F2 | Alarm | Planned |
| F3 | Stopwatch | Planned |
| F4 | Timer | Planned |
| F5 | Pomodoro | Planned |

## Change log

Newest first.

### 26 December 2026
- L4 to L7 added as a live preview: four combinations of refraction styles. Rain was asked for. A style with a visible waterline in each card was turned down.
- L2 and L3 turned down as they were.
- Repository set up as a Rust project on AntiWebUI, with an empty window and no features. A draft of a first version was started and dropped before it was pushed, so there is nothing of it to restore.
- L1, L2 and L3 compared side by side on light and dark wallpapers.
- README and these notes added.

### 25 December 2026
- S1 sketched.
- L1 set as the starting point by Claude, from the goal of matching the Live Activities. Not confirmed yet.

## Adding an entry

Every change to the look, layout or features goes in here, in the same pull request as the change.

1. Give it the next free ID (L4, S2, F6).
2. Write the exact values, and add a screenshot under `docs/` when there is something to see.
3. Name the pull request.
4. Mark what it replaces as "replaced by" the new ID. Keep the old entry.
5. Add a line to the change log and update "Where things stand".
