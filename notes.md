# Notes: every iteration of the clock app

Each look, layout and feature has a short ID, so you can ask for one by name: "go back to L0" or "add F2 back". Nothing is removed from this file. A replaced entry is marked as replaced and keeps its values.

## Where things stand

| | Current |
|---|---|
| Look | Where ShojiWM has liquid glass, it draws all glass of the clock, in the colours of what is behind it (L44), and the window is deep frosted without a black ground (L45). Without it all is as follows. L37 has round numerals, one kind of corner and quicker motion. L36 has Apple's colours and frosted glass behind all of the window, under L31 and L30 on L27 and L26: a window without a sidebar, where every city card is the sky over that city and its clock a disc of water glass in it. The sections are a bar of water glass with their names at the top, or with icons at the bottom of a narrow window, and the selected one has a dark pill that turns into a clear drop (L42). The buttons and the search are water glass, those of the timer flat (L43), and the toggles are held by a drop (L38). What scrolls out melts into the window (L39). Materials of L22, with the corners, edges and little flow of L23. The stopwatch is L32: a big dial of water glass with a violet lamp behind it, and glass buttons in green and red. The timer is L33 with the flat rings of L36, and its colours pour out of a dot (L41). The alarms are L34: the day as a ring of sky with a drop of water glass on it for each, whose list has lines in place of cards (L40), and what rings opens the island of the clock in the bar (F23), or else is a notification (F20). The slider of L38 is used in the window of F32. |
| Layout | S19, built: the names of the sections in the middle of the top, with the search as a button beside them. Below 640 they are a bar of icons at the bottom (S6) and the cards are wide and low (S7). The stopwatch is S13: the dial alone in the middle, and with laps beside its list, which scrolls under the glass in narrow windows. There are four sections (S16). The timer is S14: a grid of cards like that of the cities, with the one to set a time in first. In large windows the cards are bigger (S17). The alarms are S15: the ring in the middle or a list, and in narrow windows a small ring with the list under it, with the button for the list beside the window buttons (S18) and a last row for a new alarm (S20). |
| Features | F1 (Timezones, with the search of F13 and the sky of F15), F7 (Edit, moving as in F12) and F8 (World view over the whole window, opening as in F11) are built, and so are F2 (Alarm), F3 (Stopwatch) and F4 (Timer, with the colours of F17), the last two with the buttons of F16. A small helper rings alarms and timers with the window closed (F18), with the sounds of F19. F5 was never built and is dropped. There are commands (F21), only one window (F22), and presets for the timer (F24). Timers are picked in Edit like cities (F26) and dragged into another order at any time (F27). The search takes in the sections (F29), a row adds an alarm (F30), and alarms are picked by circles in Edit (F31). The slider of F25 is in the window that sets up ShojiWM's glass (F32). A dragged card is right under the pointer (F33). |

## How to go back

- **A look or layout that was only previewed:** its values and pictures are below. Nothing in the app has to be undone.
- **Something that was built:** its entry names the pull request. Find the commit with `git log --oneline --grep "#<number>"`, then `git show <commit>` to read it, `git revert <commit>` to undo it, or `git checkout <commit> -- <path>` to bring back a file as it was then.
- **A removed feature:** check out its files from the last commit that had them, in the same way.

## Looks

| ID | Name | State |
|---|---|---|
| L0 | Crystal Ice (taken to be the "broken ice" style) | What shoji-bar-4 `main` uses. To be replaced or evolved. |
| L1 | Night | Was the starting point for the clock. Replaced by L3. |
| L2 | Thaw | Previewed, not picked. The effect looked broken and was hard to understand. |
| L3 | Lens | Picked as the direction, but not as it was: the border glow had to go and it felt sloppy. Replaced by L13 to L15, then L16 to L18. |
| L4 | Rain on deep glass | Previewed live, not picked |
| L5 | Meniscus with sundial | Previewed live, not picked |
| L6 | Fluted with prism | Previewed live, not picked |
| L7 | Still water with caustics | Previewed live, not picked |
| L8 | Slow drops on black water (from L4) | Previewed live, not picked |
| L9 | Fine rain on clear glass (from L4) | Previewed live, not picked |
| L10 | Drops on a fogged window (from L4) | Previewed live, not picked |
| L11 | Liquid glass, Apple style | Previewed live, not picked |
| L12 | Liquid ice | Previewed live, not picked |
| L13 | Lens, Clear (from L3) | Previewed live. The border was not liked. Replaced by L16. |
| L14 | Lens, Satin (from L3) | Previewed live. The border was not liked. Replaced by L17. |
| L15 | Lens, Tinted (from L3) | Previewed live. The border was not liked. Replaced by L18. |
| L16 | Lens, Clear, no border (from L13) | Previewed live, not picked. Replaced by L19 to L21. |
| L17 | Lens, Satin, no border (from L14) | Tuned to refraction 35, refraction width 18, colour split 27, frost 0, tint 0, flow 21, which became the start of L19. Replaced by L19 to L21. |
| L18 | Lens, Tinted, no border (from L15) | Previewed live, not picked. Replaced by L19 to L21. |
| L19 | Water glass (from L17) | Replaced by L44 where ShojiWM has liquid glass, and otherwise current, for the rail, the bar at the bottom (L30), the buttons and the search bar. Flow, merge distance and shadow replaced by L23. |
| L20 | Frosted glass | Current, for the corners of the window and the grain of the scroll edges. As the sidebar replaced by L25 and L26, and as the bar at the bottom by L30. Roundness, flow and merge distance replaced by L23. |
| L21 | Flat colour | Its shades are replaced by the colours of L36. Was for the main section and everything solid in it but the city cards (L27). Roundness, flow and merge distance replaced by L23. |
| L22 | Materials by area | Built (pull request 5). The shades are current, and which material goes where except for the sidebar, which L25 replaces. Corners, edges, shadow, flow and merging replaced by L23, and the colours of the city cards and of the clocks by L27. |
| L23 | Apple's corners and edges, little flow | Current, built (pull request 6). The selected section as a row of its own is replaced by L24, the speed of Edit by F9 (now F12) and that of the world view by F10 (now F11). |
| L24 | Selected section in one piece with the main section | Built (pull request 7). Replaced by L25. |
| L25 | No sidebar, sections in water glass at the top | Built (pull request 9). Replaced by L26. |
| L26 | Droplet rail | Built (pull request 10). The glass of its bar at the bottom is replaced by L30, and the rail by L42. |
| L27 | Living sky | Current, built (pull request 11) |
| L28 | Scroll edges that scatter light | Built (pull request 12). Too big, and it flickered when scrolled slowly. Replaced by L29. |
| L29 | Short dark scroll edges with grain | Built (pull request 13). Replaced by L39. |
| L30 | The bar at the bottom in water glass | Current, built (pull request 14). The part behind the selected section is replaced by L42. |
| L31 | The seconds drop keeps its size | Current, built (pull request 14) |
| L32 | Stopwatch: a glass dial with a running drop | Current, built (pull request 15) |
| L33 | Timer: a soft kitchen timer dial on flat cards | Built (pull request 16). The dial, its light and shadow, and the colours are replaced by L36. |
| L34 | Alarm: the day as a ring of sky, with drops on it | Current, built (pull request 17). The cards of its list are replaced by L40. |
| L35 | A drop falls out of the bar when something rings | Built (pull request 17). Replaced by F20. |
| L36 | Black glass, in Apple's colours | Current, built (pull request 21). Where ShojiWM has liquid glass, its ground of 72% is replaced by L45 and its water glass of 12% white by L44. |
| L37 | Round numerals, one kind of corner, and quicker motion | Current, built (pull request 22) |
| L38 | Water-drop toggle and slider | Current, built (pull request 23). The toggle is in use since pull request 25, and the slider in the window of F32. With ShojiWM's glass its drop is that of L44. |
| L39 | Scroll edges that melt | Current, built (pull request 24) |
| L40 | Alarm list with lines | Current, built (pull request 24) |
| L41 | Colours that pour out in a line | Current, built (pull request 24) |
| L42 | Names at the top with a clear drop | Current, built (pull request 25) |
| L43 | Flat buttons in the timer | Current, built (pull request 25) |
| L44 | Liquid glass drawn by ShojiWM | Current, built (pull request 25) |
| L45 | Deep frosted window | Current, built (pull request 25) |

L1 to L3 exist as a browser preview only: [the comparison page](docs/looks/2026-12-26-three-directions.html) (download it and open it in a browser). The preview's blur is the browser's, not ShojiWM's.

L4 to L7 are a live WebGL preview: [the combinations page](docs/looks/2026-12-26-liquid-combinations.html) (download it and open it in a browser). They replace painted highlights with real refraction, and none has a constant border glow.

L8 to L12 are a second live preview: [the rain, liquid glass and ice page](docs/looks/2026-12-26-rain-liquid-glass-ice.html). The page calls them A1, A2, A3, E and F.

L13 to L15 are a third live preview, with sliders to fine tune each one: [the Lens page](docs/looks/2026-12-26-lens-three-ways.html).

L16 to L18 are the same page after the border was removed: [the borderless Lens page](docs/looks/2026-12-26-lens-borderless.html).

L19 to L21 are a fourth live preview, with a tab of sliders per material: [the materials page](docs/looks/2026-12-26-glass-materials.html). It opens with the values below.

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

### L8 to L12: what they share

Values are from the `DRAW` and `SIM` shaders, the `RAIN` list and the `Stage` class in the second page. Merging, springs, stretch, ripple steps, tap and radius are the same as L4 to L7. Light ink is `#ffffff`, secondary at 0.88. Dark ink is `#0b141c`, secondary at 0.84. `lit` runs from 0 to 1 as the background behind goes from brightness 0.45 to 1.

| Token | L8 | L9 | L10 | L11 | L12 |
|---|---|---|---|---|---|
| Edge band | 16 px | 15 px | 14 px | 19 px | 24 px |
| Edge bend | 42 px inward, `(1-t)^2.2` | 38 px inward, `(1-t)^2.2` | 34 px inward, `(1-t)^2.2` | rounded bevel, Snell's law at index 1.5, depth 34 px | same bevel as L11 |
| Bend by ripples | 150 | 300 | 60 | 70 | 90 |
| Ripple factor / damping per step | 0.20 / 0.988 | 0.30 / 0.966 | 0.30 / 0.950 | 0.30 / 0.970 | 0.24 / 0.985 |
| Blur radius setting | 7 | 3 | 11 | 8 | 6 |
| Drops a second at the default (slider 0.5) | 3.4 | 34 | 46 | none | none |
| Drop width | 7 to 12 px | 2.8 to 4.4 px | 2.6 to 3.4 px | none | none |
| Drop strength | 0.80 to 1.30 | 0.42 to 0.77 | 0.10 to 0.20 | none | none |

Drops a second go up with the square of the slider.

### L8: Slow drops on black water

![L8 on a day and a night background](docs/looks/l8-slow-drops-black-water.jpg)

Body `rgb(4,6,10)` at 0.50 edge to 0.83 centre, up to 0.08 more where `lit`. The slopes of a ring that face up mirror the sky at 0.72, down to 0.42 where `lit`. Away from the edge, brightness is capped at 0.36 so a ring never outshines the text. White ink.

### L9: Fine rain on clear glass

![L9 on a day and a night background](docs/looks/l9-fine-rain-clear-glass.jpg)

Body `rgb(8,13,19)` at 0.20 edge to 0.34 centre, rising to 0.77 as the background brightness goes from 0.12 to 0.80. Red and blue shift by 46 on the ripples. Brightness capped at 0.38. White ink.

### L10: Drops on a fogged window

![L10 on a day and a night background](docs/looks/l10-drops-fogged-window.jpg)

- **Mist:** the background blurred 0.7 to 1.0, with `rgb(14,19,26)` at 0.42 edge to 0.60 centre, up to 0.18 more where `lit`.
- **Drops:** radius 1.5 to 5.7 px, at most 520. Each shows the background sharp and upside down (20 to 46 px away), darkened 0.30 to 0.66 as that background gets brighter, with a small highlight of 0.50.
- **Movement:** drops that touch join, up to 11 px. Above 5.4 px they run down and leave drops of 1 to 2.3 px. Shaking a card slides them the other way.
- White ink. The drops stay on the glass when the rain stops.

### L11: Liquid glass, Apple style

![L11 with the lens held on the tab bar, on a day and a night background](docs/looks/l11-liquid-glass-apple.jpg)

- **Body:** `rgb(247,251,255)` or `rgb(15,20,28)`, at 0.20 edge to between 0.26 and 0.56 centre, more when the background fights the text. Colours split by 7% in the bevel.
- **Light or dark:** each piece decides on its own. It turns dark below a brightness of 0.46 behind it and light above 0.54.
- **Highlight:** a 1 px hairline on the two corners facing the light (0.62 top left, 0.34 bottom right). It turns with movement. No glow along the rest of the edge.
- **Hold:** a held card grows by 4.5% and lights up under the pointer (0.20).
- **Tab bar:** new here, World, Alarms, Stopwatch, Timers, 420 by 60 px. The selection is a flat pill (0.10) that lifts into a lens while dragged: 1.19 times larger inside, bevel depth 9 px. Lens spring, stiffness / damping: 520 / 34 held, 230 / 20 released.
- Still at rest.

### L12: Liquid ice

![L12 with the Rome card melted, on a day and a night background](docs/looks/l12-liquid-ice.jpg)

Smooth, wet ice with no cracks and no facets.

- **Surface:** smooth gradient noise, pattern size 58 px, bends the background by 24 px per unit of slope. The outline wobbles by about 3 px either way, pattern size 42 px.
- **Cold:** light through it is multiplied by `rgb(179,230,255)` at 0.35 to 0.80. Body `rgb(214,241,255)` at 0.20 to 0.42 on bright backgrounds, `rgb(18,43,64)` at 0.20 to 0.60 on dark ones. Light or dark is picked as in L11.
- **Bubbles:** 1.1 to 2.9 px, in about a third of the 27 px cells.
- **Frost:** matte patches, stronger toward the corners, 0.88 at most.
- **Melting:** the pointer heats a spot 30 px wide. Frost and wisps clear, the blur drops by 70% and the body by 12%. Heat fades by 0.9968 a step, so it freezes back in a few seconds.
- Still at rest.

### L13 to L15: Lens, refined

What changed from L3: the full white border, the 16 px inner glow, the corner tint, the diagonal sheen and the text shadows are gone. So are the capitals on the city name and the ring around the clock face. There are no ripples.

Values are from the `WAYS` list, the `DRAW` shader and the `Stage` class in the Lens page. The six sliders go from 0 to 100.

| Slider | L13 Clear | L14 Satin | L15 Tinted |
|---|---|---|---|
| Edge light | 24 | 26 | 12 |
| Edge colour | 0 | 12 | 50 |
| Edge bend | 75 | 40 | 60 |
| Frost | 15 | 75 | 40 |
| Tint | 6 | 35 | 70 |
| Flow | 60 | 55 | 75 |

What the sliders do, with each one as a share from 0 to 1:

- **Edge light:** a line about 1 px wide, on the edge that faces the top left (white, 0.8 times the slider) and faintly on the opposite one (0.3 times). It fades out along the sides.
- **Edge colour:** multiplies the last 5 px by the accent, up to 0.7. It makes the edge deeper, never brighter.
- **Edge bend:** the rounded bevel of L11, 22 px wide and up to 46 px deep.
- **Frost:** blur level 0.42 to 1, and body 0.12 to 0.40. Up to 0.42 more body where the background fights the text.
- **Tint:** the glass filters the background through the accent, then adds a little of its own colour (up to 0.42 on light glass, 0.78 on dark).
- **Flow:** how loose the movement is, below.

Shared values:

| Token | Value |
|---|---|
| Ink, light glass | `#141220`, secondary at 0.80 |
| Ink, dark glass | `#ffffff`, secondary at 0.80 |
| Body | `rgb(251,250,255)` light, `rgb(16,14,28)` dark |
| Light or dark | each piece on its own: dark below a brightness of 0.34 behind it, light above 0.42 |
| Accents, for light and dark glass | Violet `#6750a4` `#d0bcff` (default), Blue `#2a5fb0` `#a9c8ff`, Green `#2c6a50` `#9bdcba`, Clay `#9c4632` `#ffb8a2` |
| Shadow | 10 px down, fading over 15 px, 0.17 |
| Type | Red Hat Display for the time (600, 40 px), Red Hat Text for the rest |
| Layout | 24 px gaps. Cards 212 by 240 with continuous corners (radius 46). Three rows of 64 px line up with the cards. Section bar 520 by 56. |

Movement, from flow 0 to flow 1:

| Part | Value |
|---|---|
| Going home, stiffness / damping ratio | 460 / 1.0 to 150 / 0.56 |
| Trailing edge | 1400 / 0.80 to 150 / 0.80, at most 64 px behind |
| Joining | smooth union over 6 to 42 px, only while something moves. At rest every shape is crisp. |
| Section selection | front edge 700 / 1.0 to 330 / 0.74, back edge 700 / 1.0 to 150 / 0.86. It magnifies the words while it travels. |
| New timer | a drop falls out of the + button, then runs out sideways into a pill. It goes back the same way. |

Tried and removed: the edge reaching toward the pointer. It looked like a bump on the glass.

All three are still at rest. The page plays the movement once per look, then stops.

#### L13: Lens, Clear

![L13 in the morning and at night](docs/looks/l13-lens-clear.jpg)

#### L14: Lens, Satin

![L14 in the morning and at night](docs/looks/l14-lens-satin.jpg)

The closest to L3.

#### L15: Lens, Tinted

![L15 in the morning and at night](docs/looks/l15-lens-tinted.jpg)

### L16 to L18: Lens without a border

Asked for: no border, a look like liquid glass, the refraction behind, and the frost on top across the whole piece instead of only the middle.

The highlight line, the edge colour and the lighter band of frost near the edge are gone. Movement, layout, type, ink, accents and shadow are the same as L13 to L15.

Drawn in three steps:

1. **Behind:** the desktop, bent by a rounded bevel all around the piece (index 1.5). The bend is `bevel * min(170 px, 2.3 * half the short side) * refraction`, so thin pills do not fold the picture over itself. It reaches 8 to 56 px in from the edge.
2. **Frost:** that picture is blurred by the same amount everywhere, 1.5 to 16.5 px.
3. **On top:** one even body, the same from edge to edge. 0.06 to 0.36 with the frost slider, and up to 0.32 more where the background fights the text. Then the tint, as in L13 to L15.

| Slider | L16 Clear | L17 Satin | L18 Tinted |
|---|---|---|---|
| Refraction | 90 | 90 | 90 |
| Refraction width | 45 | 50 | 50 |
| Colour split (red and blue up to 12% either way) | 20 | 10 | 10 |
| Frost | 10 | 32 | 22 |
| Tint | 4 | 20 | 62 |
| Flow | 60 | 55 | 75 |

#### L16: Lens, Clear, no border

![L16 in the morning and at night](docs/looks/l16-lens-clear-borderless.jpg)

#### L17: Lens, Satin, no border

![L17 in the morning and at night](docs/looks/l17-lens-satin-borderless.jpg)

#### L18: Lens, Tinted, no border

![L18 in the morning and at night](docs/looks/l18-lens-tinted-borderless.jpg)

### L19 to L21: three materials

Asked for: a water glass, a more frosted glass with some noise inside, and a liquid flat colour, which the UI mixes.

- One material per piece, never one inside another. Frosted glass is for panels, water glass for controls, flat colour for the selected part.
- The system colour shows most in frosted glass and only as a hint in water glass. Flat colour ignores it and has one dark and one light shade, by theme.
- Water glass picks dark or light text from what is behind it. The other two follow the theme.
- Nothing is redrawn while the pieces are still. If looks and smoothness conflict, smoothness wins.

The lens is adapted from [ShojiWM](https://github.com/bea4dev/ShojiWM)'s `island-refract.frag` (MIT, copyright 2026 bea4dev). Its licence is in the page's source. Two things differ: the shapes are computed instead of read from a mask, and the bend may be longer than the edge is wide. ShojiWM caps it there, which would cut L19 from 47.9 to 12.3 px.

Slider values from 0 to 100. "Start" is what the page first opened with, "now" is after tuning:

| Slider | L19 start | L19 now | L20 start | L20 now | L21 start | L21 now |
|---|---|---|---|---|---|---|
| Refraction | 35 | **49** | 15 | **12** | | |
| Refraction width | 18 | **9** | 40 | **50** | | |
| Colour split | 27 | **25** | 0 | **0** | | |
| Frost | 0 | **3** | 60 | **35** | | |
| Grain | | | 25 | **21** | | |
| System colour | 4 | **3** | 35 | **20** | | |
| Dark shade | | | | | 15 | **30** |
| Light shade | | | | | 10 | **10** |
| Roundness | 60 | **40** | 60 | **60** | 60 | **60** |
| Softness | 20 | **20** | 30 | **42** | 0 | **0** |
| Highlight | 0 | **7** | 0 | **8** | | |
| Flow | 21 | **21** | 21 | **21** | 21 | **21** |
| Merge distance | 40 | **40** | 40 | **40** | 40 | **40** |

The system colour is violet: `#6750a4` deep, `#d0bcff` pale.

What a slider value `v` means, in CSS pixels:

| Slider | Meaning | L19 now | L20 now | L21 now |
|---|---|---|---|---|
| Refraction | longest bend, `v/100 * 0.575 * min(170, 2.3 * half the short side)`, less on pieces thinner than the edge | 47.9 on a 232 by 248 card, 20.7 on a 64 px button | 11.7 on the card | |
| Refraction width | `8 + 0.48 * v` | 12.3 | 32 | |
| Colour split | red and blue moved `0.041 * v` each way | 1.0 | 0 | |
| Frost | blur (standard deviation) `0.24 * v`, mixed in gradually below 5 | 0.7 | 8.4 | |
| Grain | one grain is one screen pixel, fixed to the piece, mixed towards white or black by up to `v/100 * 0.24` in dark mode and `0.3` in light mode | | 0.05 and 0.06 | |
| Roundness | corner radius `4 + 0.7 * v`, at most half the short side | 32 | 46 | 46 |
| Softness | slope of the edge `0.1 * v` on glass, feather `0.24 * v` on flat colour | 2 | 4.2 | 0 |
| Dark shade | `rgb(93, 100, 120) * v/100` | | | `#1c1e24` |
| Light shade | from white towards `rgb(165, 165, 175)` by `v/100` | | | `#f6f6f7` |

Movement:

- Springs at flow 21, as stiffness and damping ratio: going home 395 and 0.91, under the finger 1332 and 0.88, the trailing end 1138 and 0.80.
- A new piece grows out of another in 1 second with `cubic-bezier(.1, .9, .2, 1)`. The neck thins and snaps. This follows bea4dev's island demo, as an idea only, because that repository has no licence.
- Pieces of the same material merge within the merge distance while something moves, and stay merged when dropped less than 14 px apart.

One correction after tuning: frosted glass got a slightly stronger body on backgrounds that fight the text, `0.18 + 0.42 * need + 0.26 * system colour`. It was `0.36 * need`, and white text dropped to 4.3 to 1 over a white window in dark mode.

Speed is not measured yet. The previews were made without a graphics card.

Each picture shows morning in dark mode, morning in light mode, night in dark mode, and an app window in light mode.

#### L19: Water glass

![L19 on four backgrounds](docs/looks/l19-water-glass.jpg)

#### L20: Frosted glass

![L20 on four backgrounds](docs/looks/l20-frosted-glass.jpg)

#### L21: Flat colour

![L21 on four backgrounds](docs/looks/l21-flat-colour.jpg)

### L22: materials by area

Built in pull request 5, with the glass of the sidebar in [roland-mgn/Linux](https://github.com/roland-mgn/Linux) (`shojiwm/.config/shojiwm/src/clock-glass.tsx`). It replaces the mix of the materials page, where every panel was frosted glass.

![The clock in the dark theme](docs/app/2026-12-26-timezones-dark.jpg)
![The clock in the light theme](docs/app/2026-12-26-timezones-light.jpg)

**Which material goes where**

- The sidebar is frosted glass (L20). ShojiWM draws it behind the window, as only the compositor sees the desktop.
- The main section, the city cards, the search results and the world view are solid (L21). The selected section in the sidebar is a piece of the main section that reaches into the glass.
- The globe button, the search bar, Edit and its three parts, and the Globe and Map switch are water glass (L19). The app draws it over its own content.

The values are those of L19 to L21, unchanged. They come with the app in `assets/materials.txt`, in the format that "Copy values" on the materials page gives. A file at `~/.config/shojiwm-clock/materials.txt` replaces them, and the open window follows it within two seconds.

**Shades of the flat colour**, from its dark shade 30 and light shade 10

| | Shade, dark | Dark | Shade, light | Light |
|---|---|---|---|---|
| Main section | 30 | `#1c1e24` | 10 | `#f6f6f7` |
| Cards and world view | 30 + 15 | `#2a2d36` | 10 + 14 | `#e9e9ec` |
| Hovered or picked card | 30 + 27 | `#353944` | 10 + 26 | `#dfdfe2` |
| Words | | `#f4f4f7` | | `#15161a` |
| Quieter words | | `#b0b2bb` | | `#5a5b63` |
| Disc where it is day | | `#f6f6f7` | | `#ffffff` |
| Disc where it is night | 30 x 0.42 | `#0c0d0f` | 30 | `#1c1e24` |
| Sea, day and night | | `#d7d7dc`, `#0c0d0f` | | `#dddde1`, `#1c1e24` |
| Land, day and night | | `#fbfbfc`, `#2d303a` | | `#ffffff`, `#343843` |

The accent is the pale tone of the system colour in the dark theme and the deep one in the light theme (violet: `#d0bcff` and `#6750a4`). Corners: 46 px for the window, the main section and the cards.

**What was adjusted for the app**

- Water glass over a solid colour would not show, so it catches a little light: 8.5% towards white in the dark theme, 55% in the light one, less where the glass is already filled in.
- It is filled in by up to 55% where the words need it (36% on the materials page), because the map behind it can be black and white at once.
- Words on it are light or dark by what is behind each control, not by the theme. That matters over the map only.
- Its shadow is 11% (light) to 26% (dark) black, 6 px down, gone after 22 px.
- The search bar and Edit don't merge with each other. Edit's own parts do while they split.
- The glass of the sidebar has no border and no focus ring. ShojiWM's shadow still shows the focus.

**Readability**, words of the sidebar against the glass right next to them, inside ShojiWM, lowest of four places

| Wallpaper | Dark | Light |
|---|---|---|
| Morning | 4.9:1 | 12.9:1 |
| Night | 10.6:1 | 7.7:1 |
| App window (white) | 5.0:1 | 12.0:1 |

Not measured: speed on a real graphics card. All of this ran on a computer without one. While nothing moves the app draws nothing, apart from the drop that marks the seconds (0.26 s of movement each second).

### L23: Apple's corners and edges, little flow

Built in pull request 6, after the first try on the real desktop. Asked for: much less merging and flow, and Apple's borders one to one. "Borders" was read as the corners, the fine line along the edges and the sizes. The sizes are in S3.

![The clock in the dark theme](docs/app/2026-12-26-apple-sizes-timezones-dark.jpg)
![The clock in the light theme](docs/app/2026-12-26-apple-sizes-timezones-light.jpg)

**Slider values** (`assets/materials.txt`). The ones that aren't here are those of L19 to L21.

| Slider | Water glass | Frosted glass | Flat colour |
|---|---|---|---|
| Flow | 21, now **5** | 21, now **5** | 21, now **5** |
| Merge distance | 40, now **10** | 40, now **10** | 40, now **10** |
| Roundness | 40 (no change) | 60, now **22.86** | 60, now **22.86** |
| Border (new) | **100** | **100** | |

- Roundness 22.86 is 20 px. That is the corner of the window (frosted glass) and of the city cards (flat colour), both 46 before. Buttons, the search bar and switches are capsules.
- Border is how strong the fine line along the edge is, and 100 is Apple's. The materials page doesn't have this slider. Values copied from there leave it as it is.

**The fine lines**, 0.5 px, or one pixel of the screen where that is more

| Where | Dark | Light |
|---|---|---|
| Window, inside its edge | white, 14% | black, 10% |
| Buttons and search bar, inside | white, 24% | white, 60% |
| Buttons and search bar, outside | black, 30% | black, 7% |

The light line of a button is at 45% of that on its sides, and at all of it where the light falls on it and where it comes out again. There is no glow. The shadow under the buttons went from 11% to 8% (light) and from 26% to 20% (dark).

**Movement at flow 5**, as stiffness and damping ratio

| | Flow 21 | Flow 5 |
|---|---|---|
| Going home | 395, 0.91 | 445, 0.98 |
| World view, edges away from the button | 260, 0.80 | 382, 0.95 |
| World view, edges next to it | 170, 0.92 | 330, 0.98 |
| What is left behind | 260, 1.0 | 412, 1.0 |
| Edit splits in | 1000 ms | 558 ms |
| Under the pointer a button grows by | 1.5 px | 0.36 px |
| Pressed it shrinks by | 2.5 px | 0.98 px |

The sidebar goes on 420 with ratio 1.0 whatever the flow is, so that nothing of it looks in again.

- The selected section in the sidebar is a row of its own. In L22 it was joined to the main section.
- The world view has the shade of the main section (`#1c1e24`, `#f6f6f7`), and the names of the cities on it that of the cards (`#2a2d36`, `#e9e9ec`). In L22 it had that of the cards.
- The ring around what the keyboard is at: 3 px, 1 px away, the accent at 75%. It was 2 px, 2 px away, at 100%.

**Readability**, words of the sidebar against the glass next to them, inside ShojiWM, lowest of the four rows that aren't selected, leaving out the worst 5% of the pixels

| Wallpaper | Dark | Light |
|---|---|---|
| Morning | 5.0:1 | 12.8:1 |
| Night | 10.2:1 | 7.7:1 |
| App window (white) | 4.7:1 | 9.4:1 |

### L24: selected section in one piece with the main section

Built in pull request 7. Asked for: the button on the left merges into the right panel when it is selected. "The button on the left" was read as the selected section of the sidebar (Timezones, Alarm and so on). In L22 the two were joined as well, with a sidebar and sizes that are no longer there, and in L23 the section was a row of its own. What isn't here is as in L23.

![The selected section in the dark theme](docs/app/2026-12-26-merged-option-dark.jpg)
![The selected section in the light theme](docs/app/2026-12-26-merged-option-light.jpg)
![From Timezones to Stopwatch, 0 to 600 ms](docs/app/2026-12-26-merged-option-moving.jpg)

- **Shape:** round on the left as before (18), and on the right it runs into the main section, with a round way in of 14 above and below it. That is 6 + 0.8 x the merge distance of the flat colour.
- **Movement:** when another section is selected, it lets go of the main section in 110 ms (ease out), glides there, and from 190 ms on runs into it again, on the spring for going home. While it has let go it ends 8 before the main section, as in L23.
- **Next to the open map** it has the colour of the sea beside it, night or day, as the map goes up to the edge there. The change takes 240 ms (ease in and out). Its name and icon are light on the night side and dark on the day side, in both themes.
- In the bar at the bottom of a narrow window the selected section stays a capsule of its own, as that bar floats over the main section.
- To bring the row of L23 back, pass `None` instead of `Some(SIDEBAR)` to `selected` in `src/sidebar.rs`.

### L25: no sidebar, sections in water glass at the top

Built in pull request 9, picked as "C. Tabs at the top" out of the four sketches of S8 to S11. The layout is S8. What isn't here is as in L23.

![The sections at the top, dark](docs/app/2026-12-26-top-tabs.jpg)
![The sections at the top, light](docs/app/2026-12-26-top-tabs-light.jpg)
![From Timezones to Stopwatch, 0 to 500 ms](docs/app/2026-12-26-top-tabs-moving.jpg)

- **No frosted sidebar.** The main section fills the window. ShojiWM is still asked over `clock.glass` for glass, 0 wide: that keeps the window's corners of 20 and brings the system colour and light or dark. Nothing has to change in [roland-mgn/Linux](https://github.com/roland-mgn/Linux).
- **The bar of sections** is one piece of water glass (L19 with L23), 398 x 36 with corners of 18, so it bends and lights like the buttons next to it.
- **The selected section** is a capsule of flat colour in it, 28 high with corners of 14 and as wide as its section: white at 14% where the words are light, and at 92% in the light theme where they are dark.
- **Words:** 13 px, the selected one semibold (600) and the others medium (500). Over the open map they are light or dark by what is behind the bar, as on the buttons.
- **Under the pointer** a section that isn't selected gets 8% of the colour of the words, 28 high.
- **Movement:** the front of the capsule goes on the spring for going home (445, 0.98), its back on the one for what is left behind (412, 1.0). The back stays within 1.5 sections of the front and gets up to 35% thinner on the way.
- The window buttons and the globe are where they were with the sidebar put away: at 19 and at 93.
- **To bring the sidebar back:** it is as it was at commit `807881c` (`src/sidebar.rs`, and what `src/ui.rs`, `src/bar.rs`, `src/cards.rs` and `src/world.rs` do for it), or revert pull request 9.

### L26: droplet rail

Built in pull request 10. Asked for after trying L25 on the desktop: "revert and make it in to a droplet rail menu". That is "B" of the sketches of S9 to S11, built as the layout S12. What isn't here is as in L23.

![The rail at 1120 x 800](docs/app/2026-12-26-droplet-rail.jpg)
![Shut, open, and open in the light theme](docs/app/2026-12-26-droplet-rail-open.jpg)
![From Timezones to Pomodoro in 0 to 500 ms, and from a window 700 wide to 620 wide in 0 to 600 ms](docs/app/2026-12-26-droplet-rail-moving.jpg)

| | Shut | Open |
|---|---|---|
| The rail | **52 x 228**, corners 26, 8 from the left, in the middle of the height (from 186 down in a window 600 high) | **168** wide |
| Glass | water glass (L19 with L23) | the same, milky as the open search bar of F13: 88% solid over a blur of 14, with its wider shadow |
| Icons | 20, 44 apart, 26 from the left edge of the rail, the selected one filled | the same |
| Names | none | 14 px semibold (600), 48 from the left edge of the rail |
| Selected | a round of flat system colour, **40**, 6 from the sides | the same as a capsule of **156 x 40** |
| On it | `#1c1e24` in the dark theme, white in the light one | the same |

- **It opens** while the pointer or the keyboard's focus is on it: 500 ms, `cubic-bezier(.2, 1.15, .3, 1)`, both ways. The names fade in 250 ms (ease out).
- **Under the pointer** a section that isn't selected gets 8% of the colour of the words, 44 high with corners of 22.
- **The filled part** slides with its front on the spring for going home (445, 0.98) and its back on the one for what is left behind (412, 1.0), within 1.5 sections and up to 35% thinner. An icon and its name take the other colour as it gets under them.
- **Over the open map** the icons are light or dark by what is behind the rail.
- **In a low window** the sections move together, down to 32 apart (a rail of 168, a filled part of 28), and the rail stays below the window buttons, from 56 down. Where it would reach the switch between Globe and Map, below a height of 276, the switch stands next to it.
- **In a narrow window** (below 640) the rail comes down and lies along the bottom as the bar of S6, on a spring of 420 with ratio 1.0: the water glass fades out as the frosted glass fades in, and the icons and the filled part go along. The bar doesn't swell.

Picked by Claude while building, not in the sketch: water glass in place of a plain blur of 14, the keyboard's focus opening it, the low windows, and the way it turns into the bar.

### L27: living sky

Built in pull request 11. Asked for as "a drawn background based on the time" with a night, a day and in-between gradients and stars at night, then "make the disk background liquid glass", and then three screenshots of the iPhone's clock with "here are the colors you should follow". What makes it move is F15.

![At 17:05 in Rome, dark](docs/app/2026-12-26-living-sky.jpg)
![The same moment in the light theme](docs/app/2026-12-26-living-sky-light.jpg)
![Rome on 26 December, from 06:20 to 22:00, dark](docs/app/2026-12-26-living-sky-day.jpg)
![The same day in the light theme](docs/app/2026-12-26-living-sky-day-light.jpg)
![Low cards at 17:05, dark and light](docs/app/2026-12-26-living-sky-narrow.jpg)

**It replaces** the flat colours of L22 on the city cards (`#2a2d36` dark, `#e9e9ec` light, hovered or picked `#353944` and `#dfdfe2`) and on the clocks (day `#f6f6f7` and `#ffffff`, night `#0c0d0f` and `#1c1e24`, with hands and hours of `#15161a` by day and `#f4f4f7` by night, and the seconds in the deep or the pale tone of the system colour). To bring them back, revert pull request 11.

**The sky in the dark theme**, from the top of a card to its bottom in six even steps, by how high the sun is. Mixed in Oklab.

| Sun | Morning | Evening |
|---|---|---|
| -18 and below, night | `#010107 #01030a #02040d #030510 #040713 #060815` (measured) | the same |
| -12 | `#03081a #070f28 #0d1733 #161f3b #212843 #2e3048` | `#030718 #080d24 #10142e #1c1b34 #2b2336 #3b2b36` |
| -8 | `#07112a #0e1c3c #1b2848 #2f3650 #494452 #614f50` | `#07102a #0f183a #1f2145 #382b4a #553647 #6e3f3f` |
| -3.1 | `#0f2148 #1e3058 #384064 #5b4d64 #7f5a5c #9c684e` | `#0f1c3e #1e274b #383355 #5e4055 #824c4b #9c5839` (measured) |
| 0 | `#123058 #243f6a #425072 #695f70 #8b6c67 #a57a5c` | `#122c58 #243a68 #434870 #6e566e #916361 #aa704b` |
| 4 | `#15386a #284978 #465c82 #6a6e80 #887d78 #9f8b70` | `#15376a #284778 #475a82 #6d6c80 #8c7b76 #a38868` |
| 9.2 | `#173d76 #2c4f81 #47638b #657790 #80868f #95938c` (measured) | the same |
| 16 and above, day | `#1f4a87 #2e5b92 #446b9a #5f7e9e #7a8da0 #8e99a1` (measured) | the same |

The measured ones are from the screenshots, with the height of the sun worked out from the city and the time. The others were picked by Claude to go between them.

**The sky in the light theme** is paler, picked over "Same skies in both themes". Night is the same, and so is everything with the sun at -12 and below.

| Sun | Morning | Evening |
|---|---|---|
| -8 | `#1c2f58 #2a3f6a #434f77 #5f5a7a #7c6876 #8c7571` | `#1d2c58 #2c3768 #464172 #644b73 #7d5769 #8a6560` |
| -3.1 | `#7089c0 #8f9bcd #b3a9cf #d3b0c6 #e8b8b6 #f3c3a2` | `#6f83bb #9196c9 #b9a3ca #dca9bd #f1b0a2 #fbba85` |
| 0 | `#7f9fd2 #a0b1dc #c5c0dc #e2c6d2 #f2ccbf #f9d3a8` | `#7f9cd0 #a1addb #c9b9d9 #e7bdcb #f6c3b2 #fccb98` |
| 4 | `#86a9da #a2bbe2 #c2cbe3 #dcd3dc #eed9cd #f6deba` | `#86a8da #a3b9e1 #c5c7e2 #e0cfd9 #f2d3c6 #f9d8b0` |
| 9.2 | `#86aee0 #9fbfe6 #bacee8 #d2dae6 #e4e2e0 #eee6d6` | the same |
| 16 and above, day | `#86b1e4 #9cc0e9 #b3cfed #c9dcf0 #dbe6f1 #e6ebf0` | the same |

**The stars** are scattered: at most one in each cell of 30, in 80% of the cells, with a radius of 0.55 to 1.05 and a light around it up to 6 away (12% at the star). From bluish `rgb(204, 224, 255)` to warm `rgb(255, 235, 209)`. Behind the glass they are at 60%.

**The clock** is a disc of water glass (L19 with L23) over the sky, which bends it at the edge:

- "Gathers light": the edge shows the sky from up to 0.95 of the radius outside of it, over 34 for a clock of 165. Water glass on the buttons bends the other way, by 0.28 x 170 over 12.3.
- 12.5% lighter than the sky behind it, or 36% on a pale sky, with half of the hint of the system colour. Its highlight is 3 times that of the buttons.
- Around it a light line, 60% white where the light comes from (above, a little from the left) and opposite, 12% at the sides, and outside of that a dark one, 20% and 55% (10% and 27% on a pale sky).
- Its shadow is 20% black, or 12% on a pale sky, 6 down, gone after 22.
- **Turned down in the sketch:** "Like a drop" (from up to 1.7 of the radius across it, so the edge shows the sky upside down, over 30, highlight x 2) and "Like the buttons" (0.58 of the radius, over 12.3, highlight x 1).

**On it** hands, hours and words are white, and the seconds are the pale tone of the system colour, 35% towards white. Behind the words is a shade: black at 80%, 0.5 down, with a deviation of 2.5. The difference in time is medium (500) instead of regular. Along the edge of a card is a line of 1, white at 10%. A picked, held or hovered card in Edit is 8% lighter.

**On a pale sky** all of that is `#15161a` instead of white, without a shade, and the seconds are the deep tone of the system colour. The line along the edge is dark too, and a picked card is 8% darker. The words, the hands and the marks of Edit each change where the sky behind them has a luminance of 0.197, which is as far from white as from the dark colour, in 600 ms (`ease-in-out`). In the evening the marks of a tall card change with the sun 4.2 degrees down, the hands at 5.4 and the words at 6.9.

**Readability**, white against what is right next to the letters, at the words of a tall card and of a low one

| | Name | Difference |
|---|---|---|
| Day, tall | 4.9:1 | 4.2:1 |
| Day, low | 7.5:1 | 5.4:1 |
| Sunset, tall | 8.1:1 | 7.0:1 |

In the light theme the words have at least 3.8:1 in the minutes around their change, and about 10:1 or more by day and as the sun sets.

The 14 px words of tall cards by day are a little below the 4.5 of WCAG AA. A darker day would fix that, but it would not be the colour that was asked for.

**The first colours**, only in [the sketch](docs/looks/2026-12-26-living-sky-first-colours.html) (download it and open it in a browser): picked as "Natural" over "Vivid", "Soft" and "Violet", and replaced by those of the screenshots. All the values are at the top of the page. At 0, 26, 52, 74, 92 and 100% of the height, night was `#050816 #080d22 #0c1430 #111b3e #17244d #1b2a57` and day `#174f9c #1b5aab #2166b8 #266cba #2a6db8 #3179c8`, with stars 17 apart.

### L28: scroll edges that scatter light

Replaced by L29 (pull request 13): it was too big, and bright dots and hands flickered when scrolled slowly, as its blur read only 24 places around each pixel. To bring it back, take `src/edges.rs`, `src/shaders/scatter.wgsl` and `spread.wgsl` from `9c1daa6`.

Built in pull request 12. Asked for as "light scattering blurred edges, the same that apple uses", in place of what was "just gray and ugly half transparent bar". It is the soft one of Apple's two scroll edge effects: a blur that gets stronger towards the edge, without a line where it starts.

![Before and after, under the controls](docs/app/2026-12-26-scroll-edges-before-after.jpg)
![Half a row scrolled, dark](docs/app/2026-12-26-scroll-edges.jpg)
![The same in the light theme](docs/app/2026-12-26-scroll-edges-light.jpg)
![Low cards, dark and light](docs/app/2026-12-26-scroll-edges-narrow.jpg)

**It replaces** two strips in the colour of the ground, which were there from pull request 5 on and also at rest:

| | Height | Solid | Then |
|---|---|---|---|
| Top | 70 | 90% over the outer 42% | gone at the end, by 1 - t² (3 - 2t) |
| Bottom | 56 | 94% over the outer 10% | the same |

To bring them back, revert pull request 12, or take `src/shaders/veil.wgsl` and `VEIL` in `src/cards.rs` from `8b2c8a1`.

| | Now |
|---|---|
| Height | **84** at the top (32 past the controls), **56** at the bottom, **92** at the bottom of a narrow window (32 past the bar) |
| Blur | a standard deviation of **16** over the outer 20%, then less and less down to 0, by t² (3 - 2t) |
| Ground in it | **12%** at the very edge, falling off faster than the blur. Everything else is the light of the cards |
| It comes | over the first **28** that are scrolled, and goes over the last 28 before the end of the list. At rest nothing lies over the cards at the top |

- **Light is added up as light:** colours are squared before they are mixed, and the root is taken after. White hands and hours glow into the dark around them, where a blur of the stored numbers would make them grey.
- **No line anywhere:** every row of pixels has its own blur. It is made from the picture itself and two blurs of it (2 and 6), each read in 24 places around the pixel, and one goes over into the next little by little. Less than one step of noise keeps stripes out of the dark skies.
- **The controls** bend the scattered light like everything behind them. "Search for a city" has a contrast of at least 5.3 to 1 on it, measured in ten places down the list in both themes in a window 420 wide.
- **What it costs:** nothing while the list is at rest at the top and there is nothing below. Not measured on the desktop's graphics card yet.

Apple gives no numbers for its effect. These were picked by Claude from how it looks. The code is `src/edges.rs`, `src/shaders/scatter.wgsl` and `spread.wgsl`.

### L29: short dark scroll edges with grain

Built in pull request 13. Asked for after trying L28 on the desktop: "if i go slowly it flickers a lot", "it's too big, make it more subtle and still add a darker gradient and a bit of noise on top of it". It replaces L28.

![L28 above and L29 below](docs/app/2026-12-26-scroll-edges-subtle-before-after.jpg)
![Half a row scrolled, dark](docs/app/2026-12-26-scroll-edges-subtle.jpg)
![The same in the light theme](docs/app/2026-12-26-scroll-edges-subtle-light.jpg)
![Low cards, dark and light](docs/app/2026-12-26-scroll-edges-subtle-narrow.jpg)

| | L29 | L28 |
|---|---|---|
| Height | **60** at the top (8 past the controls), **36** at the bottom, **68** at the bottom of a narrow window (8 past the bar) | 84, 56, 92 |
| Blur | a standard deviation of **7** at the edge, then less and less down to 0 at the end, by t² (3 - 2t) | 16 over the outer 20% |
| Darkness | black at the edge, **55%** in the dark theme and **20%** in the light one, falling off with the blur | 12% of the ground |
| Grain | still, one pixel of the screen each, toward white or black: the frosted glass's **21** (L20) times **0.24** in the dark theme and **0.3** in the light one, falling off with the blur | none |
| It comes | over the first **28** that are scrolled, and goes over the last 28 before the end of the list | the same |

- **No flicker:** the blur is made in two passes, sideways and then up and down, and reads every pixel within three standard deviations. A dot keeps its shape as it moves. Measured by scrolling one pixel at a time: in L28 about 320 pixels a frame changed by more than 6 steps of 255 on top of the scroll itself, and in L29 none do.
- **Light is still added up as light**, so white hands and hours glow into the dark around them.
- **Contrast** of "Search for a city" is at least 4.7 to 1, measured in ten places down the list in both themes in a window 420 wide.
- **Cost:** less than L28. In software rendering a scrolled frame took 91 ms, against 142 with L28 and 74 at rest. Not measured on the desktop's graphics card.

The code is `src/edges.rs` and `src/shaders/scatter.wgsl`.

### L30: the bar at the bottom in water glass

Built in pull request 14. Asked for as "make the bottom bar liquid glass as well not frosted glass". It replaces the frosted glass of the bar (L20 with L23, as S6 and L26 had it).

![Before and now, over a card, dark and light](docs/app/2026-12-26-glass-bar.jpg)
![Narrow windows: dark, light, another section and the world view](docs/app/2026-12-26-glass-bar-narrow.jpg)

| | L30 | before (L26) |
|---|---|---|
| Glass of the bar | water glass (L19 with L23), the same as the rail shut | frosted glass (L20 with L23) |
| Size and place | **52** high, corners 26, 8 from the bottom, in the middle, 56 a section and less in a narrow window | the same |
| Icons | 24, `#15161a` in the light theme and `#f4f4f7` in the dark one, and over the open map by what is behind the bar | by the theme only |
| Selected | a capsule of flat colour, `#353944` in the dark theme and `#f6f6f7` in the light one, its icon in the system colour | the same |
| From the rail to the bar | **one piece of glass** changes its shape, on a spring of 420 with ratio 1.0 | the water glass faded out as the frosted glass faded in |

- Frosted glass (L20) is still in the corners of the window and in the grain of the scroll edges, and its values stay in `assets/materials.txt`.
- **To bring the frosted bar back:** revert pull request 14, or take `src/shaders/frosted.wgsl`, `frosted()` in `src/controls.rs` and what `src/rail.rs` does with it from commit `0e6cd4f`.

### L31: the seconds drop keeps its size

Built in pull request 14. Asked for as "the tiny dot of the seconds flickers a lot every time it moves". It replaces the drop of S2.

![Before above and now below, through one second](docs/app/2026-12-26-seconds-drop.jpg)

The radii are parts of the radius of the clock. The drop goes round at 0.83 of it.

| | L31 | S2 |
|---|---|---|
| Still | 0.034 | 0.034 |
| Moving, its front | **0.034** | 0.05, from the first moment to the last |
| Moving, its back | from 0.034 down to **0.024** by the time the two ends are 0.07 apart | 0.034 |

- **Why:** the front was one and a half times as thick as soon as the drop moved at all, and shrank again as it arrived. Once a second, that read as flicker.
- The movement is as it was: the front in 170 ms, `cubic-bezier(.1, .9, .2, 1)`, the back in 260 ms, `cubic-bezier(.3, 0, .2, 1)`. It still runs into the hours as it passes them.

### L32: stopwatch, a glass dial with a running drop

Built in pull request 15, after eleven questions and a [playable sketch](docs/sketches/s13-stopwatch/index.html) (download the folder and open it in a browser). What it does is F3, where things are is S13, and the buttons are F16.

![Running, with laps](docs/app/2026-12-27-stopwatch.jpg)
![At rest](docs/app/2026-12-27-stopwatch-rest.jpg)
![The light theme](docs/app/2026-12-27-stopwatch-light.jpg)

Lengths are parts of the radius of the dial, unless they say otherwise.

| | Value |
|---|---|
| Dial | water glass of L22 with the edge of the city clocks: bend -2.2, edge 0.02435 x the refraction width, colour split x 2.15. The glass is 5.5% white (light 42%). |
| Marks | 60 round ones at 0.89, radius 0.0052 at 42%, and 0.0135 at 92% at each five seconds |
| Drop | radius 0.036 at 0.89, in the colour of the seconds drop of the city clocks |
| Tail | up to 0.34 radians, ending at 0.08 of the drop's radius, by (1 - u)^1.35 along it |
| Lamp | behind the glass at 0.8, on the side of the drop: 0.62 x exp(-3.6 d²) + 0.30 x exp(-1.75 d), from `#6750a4` to `#d0bcff`. Full while it runs, 0.5 at rest, 0.75 during a reset, in 500 ms. |
| Numbers | Roboto Flex, weight 760, width 122, 0.355 high and 0.265 from one hour on. The hundredths are half as high. |
| Lap under them | weight 500, 0.078 high and at least 13 px, ink at 80% |
| Fastest, slowest | `#7fe3a4` and `#ff958d`, light `#0b7337` and `#bb2a23` |

- **Turned down:** thin or liquid or glass numbers, a drop that hops from second to second, a wet ring behind it, the sky or a still gradient or nothing behind the dial.

### L33: timer, a soft kitchen timer dial on flat cards

Built in pull request 16, after eleven questions and four rounds of a [playable sketch](docs/sketches/s14-timer/index.html) (download it and open it in a browser). What it does is F4, where things are is S14, and the colours are F17.

![Running, paused, ready and over](docs/app/2026-12-27-timer.jpg)
![The light theme, with a colour being picked](docs/app/2026-12-27-timer-light.jpg)

The cards are flat, in the shade of the city cards of L22 (`#2a2d36`, light `#e9e9ec`), with corners of 20 and no shadow. Only the dial is neumorphic: of the colour of the card and lit from the upper left. Lengths are for a tall card, with R = (width - 26) / 2, at most 101. In brackets are those of a low card, which has a small dial.

| | Value |
|---|---|
| Light and shadow | `#3b404c` and `#17191f`, light `#ffffff` and `#bdbec8` |
| Groove | from R - 29 to R - 17 (24 to 32), sunk: 34% to the shadow, with a shadow 2.5 (1.5) from the upper left and light from the lower right, soft by 5 (3) |
| Time in it | the colour of the timer with round ends, 2 (1.5) free at the sides, from 22% lighter at the upper left to 10% darker at the lower right. Half as strong unless it runs. |
| Knob | radius R - 34 (19), raised: a shadow 6 (2.5) to the lower right, soft by 14 (6), light 4.8 (2) to the upper left, and a face from 60% to the light to 21.6% to the shadow |
| Mark | one line on the knob from 4 (3.5) to 12 (9) inside its edge, 5 (3.4) wide, in the colour of the timer |
| Numbers around it | at R - 7, 12 px, weight 650, upright, as they stand still. A small dial has none. |
| Big numbers | those of L32, weight 760, width 122: 41, 32 from 10:00 on and 28 from one hour on, times R / 102 |
| Name, and what is under it | 14 px, weight 600, width 108, and 13 px, weight 500 |
| Over | the card in the colour of the timer: light 42% to white (light theme 26%), shadow 66% of it, and `#17131f` on it (light `#ffffff`) |
| Buttons | the water glass of F16, 36 high, in full colours |
| Band behind the wheels | the ground of the window, or white in the light theme, 38 high, corners 12 |

- **Turned down on the way,** each a page of its own beside the sketch:
  - [Glasses of water](docs/sketches/s14-timer/water.html): each card a glass full of water that drains as the time runs, with a slow swell on top, numbers that change colour at the waterline, and a rush of water that fills it again at the end. Asked for at first, then: "remove the water line and use a click dial design like a kitchen timer, also remove all of that liquid glass and use more flat colors liquid glass only for the buttons".
  - [Flat dials](docs/sketches/s14-timer/flat-dials.html): a flat scalloped ring that turns under a fixed tip, with the buttons of L32. "Too material ui", and the pills had to be as intense as Apple's.
  - [Soft cards](docs/sketches/s14-timer/soft-cards.html): the cards raised too, a sunk band behind the wheels, raised arrows, and a knob with grip lines and a ring of dots. "Keep the new morphism for the dial but simplify it a bit, but the card should be flat."

### L34: alarm, the day as a ring of sky

Built in pull request 17, after twelve questions, a [sketch of four layouts](docs/sketches/s15-alarm/layouts/index.html) and a [playable sketch](docs/sketches/s15-alarm/index.html) of the one that was picked (download the folder and open it in a browser). What it does is F2, where things are is S15, and what falls out of the bar is L35.

![The ring](docs/app/2026-12-27-alarm.jpg)
![An alarm open in the middle, and its sounds](docs/app/2026-12-27-alarm-open.jpg)
![The light theme](docs/app/2026-12-27-alarm-light.jpg)

The ring is one day, with noon at the top and midnight at the bottom. All of it is drawn by one shader, `src/shaders/alarm.wgsl`.

| | Value |
|---|---|
| Sky | the living sky of F15 over this place, at each time of the day as the sun goes today, with its stars, 26 apart |
| Now | a white line across the ring, 2 wide, at 85% |
| Drop | water glass with the lens of L22, and a shadow 6 under it: 20% (light 12%), from 22 outside it to 8 inside, to the power of 1.7 |
| Rings within 24 hours | the system colour in it, 0.42 of its radius, and 0.56 while it is open or held |
| Rings later | clear, with its day next to its name |
| Off | clear, 0.62 as big, and its name at 62% |
| Open or held | 0.24 bigger, or 0.1 where it is close to others |
| Picked in Edit | a line of 2.5 in the system colour, 3.5 outside it |
| Names | the time 16 px, weight 650, and the name 13 px, weight 500, outside the ring, on the side of their drop. At 50% while another alarm is open. |
| Big time | the numbers of L32, 88 px, or 72 when it is open |
| Rows of the list | flat, in the shade of the city cards of L22, corners of 20. An open one has the raised shade. |

- **Springs** (stiffness, damping): places 260, 0.86; held 1100, 0.9; new 120, 0.86; sizes 260, 0.82; names 320, 1, and 900 while one is held; rows 260, 0.95; the colour in a drop 90, 1.
- **Nothing moves or is drawn** while nothing changes. There is no glow, and no ripple.
- **Turned down:** alarms that hang from the top as drops of water, a strip of sky for the next 24 hours, and low cards each with the sky of its hour. All are in the sketch of the layouts. Also a colour for alarms on other days.

### L35: a drop falls out of the bar when something rings

Replaced by F20 (pull request 18): it "looks broken and ugly". To bring it back, take `src/fall.rs` and `src/shaders/fall.wgsl` from `c196014`, with `Sky::rows` in `src/sky.rs`, `Spot::push` in `src/alarm.rs`, and `ring` and `show_ring` in `src/lib.rs`.

Built in pull request 17 (`src/fall.rs` and `src/shaders/fall.wgsl`). When it does is F18.

![It falls, pushes out its buttons and hangs there. At night, and one that was missed.](docs/app/2026-12-27-alarm-ringing.jpg)

It is a layer of its own over everything, 380 x 350, in the middle of the top edge under the bar, and only its buttons take the pointer.

| | Value |
|---|---|
| Drop | radius 92, its middle 156 under the bar. It starts 8 above the edge with a radius of 8. |
| Fall | springs (120, 0.8) for the place and (130, 0.86) for the size, and (210, 1) for both on the way back |
| Thread | 1.8 to each side, runs into the drop by 46 and into the edge by 34, in the colour of the bar, `#0d1017` |
| In it | the sky at the time of the alarm, narrower at the rim, with stars at night |
| Name, time, note | 15 px, 46 px in the numbers of L32, 13 px, all white |
| Buttons | 112 x 44, 116 under the middle, 60 to each side. They are pushed out of the drop after 430 and 520 ms, by a spring (190, 0.86). The left one has the system colour and the right one is `#2a2d36`. |
| Swell | 46 at each sound, every 3200 ms |
| Shadow | 42%, 7 under it, gone within about 40 |

- **Turned down:** the bar's own pill, the whole screen, and a normal notification.

### L36: black glass, in Apple's colours

Built in pull request 21. Asked for as "change the color to match as much as possible apple colors", with six screenshots of the clock of iOS and iPadOS, together with the frosted window. Eight questions decided the rest.

![The dark theme](docs/app/2026-12-27-black-glass-dark.jpg)
![The light theme](docs/app/2026-12-27-black-glass-light.jpg)
![The list, the search and narrow windows](docs/app/2026-12-27-black-glass-more.jpg)

The desktop in these pictures is made up.

| | Dark | Light | Before: dark, light |
|---|---|---|---|
| Ground | `#000000` (measured) | `#f2f2f7` | `#1c1e24`, `#f6f6f7` |
| Cards, rows, open search and rail | `#1c1c1e` (measured) | `#ffffff` | `#2a2d36`, `#e9e9ec` |
| Raised | `#2c2c2e` | `#e5e5ea` | `#353944`, `#dfdfe2` |
| Words | `#ffffff` | `#000000` | `#f4f4f7`, `#15161a` |
| Quieter words | `#98989f` (measured `#98989b`) | `#5f5f64` | `#b0b2bb`, `#5a5b63` |
| Fastest, slowest | `#30d158`, `#ff4245` | `#0b7337`, `#c80014` | `#7fe3a4` `#ff958d`, `#0b7337` `#bb2a23` |
| Sea and land by day | `#d1d1d6`, `#ffffff` | the same | `#d7d7dc` `#fbfbfc`, `#dddde1` `#ffffff` |
| Sea and land by night | `#0a0a0a`, `#2c2c2e` | `#1c1c1e`, `#3a3a3c` | `#0c0d0f` `#2d303a`, `#1c1e24` `#343843` |

- **The window** is frosted glass of ShojiWM (L20) from edge to edge, with the ground at **72%** over it. With the body of the glass that is about 80%. Frost is **60**, a deviation of 14.4 (it was 35), as the words of a window behind it could still be read. Without ShojiWM the ground is solid. Cards, glass and the world view are always solid.
- **The system colour** is that of ShojiWM now. `assets/materials.txt` had it at violet since L19.
- **Water glass** on black is 12% white (measured `#202020`), 8.5% before, and the dial of the stopwatch 11%, 5.5% before.
- **Buttons:** dark glass with bright words, 92% solid, in the timer and the stopwatch. In place of the full colours of F16 (`#30d158`, `#ff9230`, `#ff4245` at 97%, words `#0d0f12`) and the thin ones of the stopwatch (44%, light 34%).

| | Glass, dark | Words, dark | Glass, light | Words, light |
|---|---|---|---|---|
| Start, Resume, Repeat | `#092911` (measured) | `#30d158` | `#d6f4de` | `#0b7337` |
| Pause | `#331d0a` | `#ff9230` | `#ffe8d4` | `#a34400` |
| Stop, Reset | `#330d0e` | `#ff4245` | `#ffd7d8` | `#c80014` |

- **The ring of a timer** is flat, where the groove of L33 was: the empty part `#3a3a3c`, light `#e5e5ea`, and what is left in the colour of the timer, half as strong unless it runs. On a card that is over it is 78% of the colour. The knob, its mark and its rattle are gone.
- **The colours of the timers** (F17), dark and light: red `#ff4245` `#d70015`, orange `#ff9230` `#b84300`, yellow `#ffd600` `#856200`, green `#30d158` `#0b7337`, teal `#00d2e0` `#0f766e`, blue `#0091ff` `#0064d2`, pink `#ff375f` `#d30f45`. Those in F17 were before.
- **Turned down:** Apple's orange as the accent, solid black, black at 60%, Apple's thin digits, and its layouts.
- **To bring the old colours back,** take `src/theme.rs`, `src/controls.rs`, `src/timer.rs`, `src/material.rs` and `src/shaders` from `claude/ring-in-bar`.

### L37: round numerals, one kind of corner, and quicker motion

Built in pull request 22. The numerals were picked from three in the real clock.

![Dark](docs/app/2026-12-27-one-look-dark.jpg)
![Light](docs/app/2026-12-27-one-look-light.jpg)
![The three typefaces, under Roboto Flex](docs/app/2026-12-27-numerals.jpg)

- **Numerals:** M PLUS Rounded 1c Bold in the stopwatch, the timers and their wheels, and the times of the alarms. Everything else stays Roboto Flex. `tools/numerals.py` makes the font (`assets/fonts/ClockNumerals.ttf`, 13 KB): every digit is **0.65** of the text size wide, the colon and the dot take at most 0.3 before scaling (0.418 and 0.338 in the original), and the line is centred on the digits. Before: Roboto Flex, weight 760, width 122 (116 in the list of alarms, and weight 720 and width 116 in the wheels).
- **Turned down:** Saira, weight 650, width 105 (technical), and Unbounded, weight 600 (expressive), each with digits of the same 0.65.
- **Corners:** a plain round corner everywhere. Next to Apple's continuous corner, as others read it from UIKit, it is off by at most **0.25 px** at a radius of 20. The curve that the glass panels, the rows of the alarms and the selected section had (exponent 2.6 at the same radius) was off by **1.5 px**. A continuous curve of exponent 3.26 over 1.5287 times the radius, as planned, comes to 0.23 px, which nobody sees. The radii are as they were: window and cards 20, open search 18.

| Part | L37 | Before |
|---|---|---|
| Band behind the numbers of a new timer | 8, the card's 20 less the 12 between them | 12 |
| Name of a timer | capsule, 12 | 8 |
| Name of an alarm in the ring, in the list | capsule, 16 and 11 | 12, 8 |
| Time of an alarm in the ring, in the list | 20, and a capsule of 18 | 16, 12 |

| Motion | L37 | Before |
|---|---|---|
| The rail opens, its names come | 240 ms, 160 ms | 500, 250 |
| Edit comes apart (F12) | 300 ms | 820 |
| Start comes apart (F16) | 240 ms | 490 |
| The world view opens (F11) | 520 ms | 1080 |
| A lap falls, and the list goes to its start for it | 420 ms, 255 ms | 760, 460 |

Their curves and the order of their parts are as before: they are played faster (`TAKES` in `src/bar.rs`, `src/controls.rs` and `src/world.rs`, `LAPS` in `src/stopwatch.rs`).

### L38: water-drop toggle and slider

Built in pull request 23 (`src/lens.rs` and `src/shaders/lens.wgsl`), and only shown in the window of `shojiwm-clock --controls`. No screen of the clock uses them yet, and the switches of the alarm are as they were. How they behave is F25.

![A toggle pulled past its end and a held slider, dark](docs/app/2026-12-28-water-drop-dark.jpg)
![The same in the light theme, the slider on a panel that the desktop shows through](docs/app/2026-12-28-water-drop-light.jpg)

Made after six screenshots of iOS 26 and tuned live on [this page](docs/looks/2026-12-28-water-drop-controls.html) (download it and open it in a browser), which still has the first movement. A white pill at rest, and while it is held a clear drop of water over its track.

| | Regular | Compact, times 0.8 |
|---|---|---|
| Track of the toggle | 63 x 28 | 50.4 x 22.4 |
| Drop at rest | 37 x 24 | 29.6 x 19.2 |
| Drop held | 58 x 38.34 | 46.4 x 30.7 |
| Track of the slider | 6 | 4.8 |

| | Value |
|---|---|
| Colour of the track | the system colour: the deep one in the light theme, in the dark one 35% of the way from the deep to the pale one (violet: `#6750a4`, `#8c76c4`), as white has only 1.7:1 on the pale one |
| Track that is off | the ink at 28% (toggle) and 16% (slider) in the dark theme, 30% and 17% in the light one |
| Bend | 16 at the rim, over 9. The track of the toggle looks 80% as big in the drop, that of the slider as big as it is. A flat drop bends less, by the square of its height. |
| Rim bent in from the side | 30% as strong at the edge, all of it after 16% of the radius |
| Body | 7% white, 13% at the rim, gone over 2.5 |
| Line of light | 32% white at the top and 42% at the bottom, 0.8 wide, none at the sides. 1.6 times that in the light theme. |
| Shade inside the rim | up to 30.5% darker from the top and the left, on the colours only, gone over 57% of the radius |
| Light in the glass | the colour of the track, 35% towards white: 9% in the body, 5% more at the bottom right and up to 10% more in the shade, none at the edge |
| Line around it | black, 44% dark and 22% light, 0.7 wide |
| Shadow | 2 under it, gone after 7: held 22% dark and 17% light, at rest 18% on a slider and 7% on a toggle |
| Marks | 3 wide, white at 80% on the filled part, the ink at 50% on the rest |

Movement, as stiffness and damping ratio

| | Value |
|---|---|
| Swells, shrinks | in a hand (830, 1.0) and (270, 1.0), without a bounce. By itself (830, 0.6) and (270, 0.7). |
| Glides | (340, 1.0) |
| By itself, longer with speed | up to 38%, as much thinner, by `tanh(lag / 36)`, where lag is how far a spring (900, 1.0) is behind |
| By itself, shorter as it arrives | up to 18%, by `tanh(how much slower than just before / 5)`, just before being a spring (380, 1.0). Both go through (900, 0.75). |
| In a hand | it only answers the hand, through (900, 1.0): longer by 38% of `tanh(lag / 60)`, shorter by 18% of `tanh((how much slower / 28)²)`, so a small move shows next to nothing and a hard stop a lot |
| Pushed against an end | squashed by 14% of `tanh(push / 4)`, where push is how far it gave |
| Past an end | the drop alone, by `sqrt(d + 0.25) - 0.5` |

- The track is drawn in the same shader as the drop. Bending what is behind would show the straight track through the drop on a panel that can be seen through. So a picture behind a control isn't bent.
- **By itself** is after a click, a press of the track, a key or the wheel.
- **Turned down on the way:** the same bounce in a hand as by itself (it went "boing boing alone like an npc"), a glow just outside the drop, colour along its border, and a stronger shadow (36%, 52% and 26%).
- **Speed:** a frame with a clear drop on its way is done 0.6 ms after it starts (median, 1.1 at 95%), with a Radeon 780M at 60 Hz, and none of 474 was skipped. At rest nothing is drawn.

### L39: scroll edges that melt

Built in pull request 24. Asked for as "the blur looks off, and i dont like that its dark, its too harsh, i want something softer that will blend only the color". Replaces L29. Picked over the same with a light blur.

![Half a row scrolled, dark and light](docs/app/2026-12-27-melting-edges.jpg)

| | L39 | L29 |
|---|---|---|
| What happens | the list itself gets see-through, so the glass of the window shows | a blur, black and grain are laid over it |
| Height | **96** at the top and at the bottom, **44** past the bar at the bottom of a narrow window, and **44** under the small ring of the alarms | 60, 36, 8 past the bar |
| Curve | t³ (t (6t - 15) + 10) | t² (3 - 2t) |
| It comes | over the first **28** that are scrolled, and goes over the last 28 | the same |

- The 14 px strip in the colour of the ground under the small ring of the alarms is gone. On the see-through window of L36 it was a dark line.
- **In AntiWebUI** the filter has to be on a box around the list. On the list itself, what it drew of the filter and of what scrolls get mixed up, and the list is cut off.
- **Cost:** under Speed. Any change in a list has its edges drawn again over all of the window. Since 28 December 2026 only while something is out of view at either end: a list that fits has no filter, which looks the same.

The code is `src/edges.rs` and `src/shaders/melt.wgsl`, which the alarms use too. `src/shaders/scatter.wgsl` is gone.

### L40: alarm list with lines

Built in pull request 24, asked for as "make a line separator just like the stopwatch lapses".

![Scrolled, with one open, without alarms, and while typing](docs/app/2026-12-27-alarm-lines.jpg)

- **Rows** are still 68 high, and **0** apart. They were 8 apart, each on a card in the card colour.
- **A line** of 1 px in 10% of the ink is under each, from 24 (16 in narrow windows) to 20 before the right edge. It goes away next to a row with a card.
- **A card** is only behind a row that is open, picked or under the pointer, and behind one on its way to the ring or from it. Corners of 20, as before.

### L41: colours that pour out in a line

Built in pull request 24, asked for as "make the colors exit one after another like the liquid animation for edit, and dont go around the circle but in a straight vertical line". It replaces how F17 shows them.

![On their way, and all out](docs/app/2026-12-27-timer-colours-pour.jpg)

| | L41 | F17 |
|---|---|---|
| Where | straight down from the dot, 22 from the right, as far apart as there is room above the buttons, at most **28** | around the dial |
| In a low card | in a row, from 108 to 22 before the right edge, at most 36 apart | the same |
| Order | each comes out of the one before it, **40 ms** after it, in **200 ms**, on `cubic-bezier(0.35, 0, 0.2, 1)` | one after the other, clockwise |
| All together | **520 ms**, and back 1.3 times as fast | 320 ms |
| Between two | a neck of up to **12**, which lets go between 0.7 and 0.98 of the way | nothing |
| Ring around the one it has | 1.5 thick, 1 away | 2 thick, 2 away |

On the card of a timer that is over, the colours to pick from show as they are. They were all in the colour of the words.

The code is `colours` in `src/timer.rs` and `src/shaders/pick.wgsl`.

### Readability in the preview

Contrast ratios to 1, measured behind the text on stand-in wallpapers. WCAG AA asks for 4.5 on normal text and 3 on large text such as the time. Bold is below that.

| Look | Light: time, caption, labels | Dark: time, caption, labels |
|---|---|---|
| L1 Night | 4.9, **3.2**, 4.6 | 18.1, 7.4, 16.4 |
| L2 Thaw | 12.9, 5.5, 12.4 | 10.6, 6.7, 9.9 |
| L3 Lens | 15.8, 6.7, 15.1 | 16.1, 9.5, 12.8 |

L2's numbers assume light or dark mode matches the wallpaper. When they don't match, it drops to about 3:1.

L4 to L7, measured the same way on the day, night and app window backgrounds, with rain falling on L4, ripples on L7, and L5 and L6 at rest. The lowest value of any text was 5.7 (L4), 6.7 (L5), 5.5 (L6) and 5.6 (L7).

L8 to L12, on the same three backgrounds, with rain falling on L8 to L10 at the default amount: 5.3 or better on L8 and L9, 5.7 on L10, 7.6 on L11 and 5.8 on L12. Freshly melted ice drops to 4.5 on L12. Rain is random, so L8 to L10 move a little between runs. L11's tab labels were checked by eye only.

L13 to L15 at rest, on the morning, night and app window backgrounds, tab labels included: the lowest value was 5.2 (L13), 5.6 (L14) and 5.2 (L15), each time on the selected tab.

L16 to L18, measured the same way: the lowest value was 4.6 (L16), 5.0 (L17) and 4.9 (L18).

L19 to L21 at rest with the values above, on the morning, night and app window backgrounds, in both modes, with violet and green as the system colour. Leaving out the worst 5% of the pixels behind each text, the lowest value was 5.9 (L19), 5.2 (L20) and 16.7 (L21).

### L42: names at the top with a clear drop

Built in pull request 25, asked for as "remove the sidebar and move it on top", with names, and the drop after six photos of the clock of iPadOS 26, "for the color instead of orange use the system color". It replaces the rail of L26 and the flat part of L30. Where things are is S19.

![At rest, held, on the way and let go past the end, dark](docs/app/2026-12-28-names-dark.jpg)
![The same in the light theme](docs/app/2026-12-28-names-light.jpg)
![In a narrow window](docs/app/2026-12-28-names-narrow.jpg)

Measured in the photos, where the bar is 44 high, and scaled to ours of 36:

| | Photos | Top | Bottom |
|---|---|---|---|
| Bar | 44 | 36 | 52 |
| Pill at rest | 36, 4 from the edge | 30, **3** from the edge | 44, 4 from the edge |
| Drop, held | 54 | **44** | 60 |
| Wider than the pill | 8.5 on each side | 6 on each side | the same |
| Bar seen in the drop | 39 of 45 | 86.7% as thick | the same |

| | Value |
|---|---|
| Pill | black at **69%** in the dark theme (`#0a0a0a` on `#202020`, as in the photos), at 10% in the light one |
| Selected name or icon | the system colour, semibold (600), the others medium (500). Between two, by how much of the drop is over each. |
| Drop | what is behind it, as it is up to 8 from its middle, and from there on pushed together |
| Bend | up to 6 to the sides, over 10 of its rim, with red and blue 6% apart |
| Line of light | 10% to 32%, times 0.75 in the dark theme and 2.2 in the light one, brightest at the top and the bottom |
| Line around it, shadow | as in L38: 40% dark, 12% light, and 22% and 12% |
| The bar while it is held | 3% wider, and up to 4 to the side of the drop |
| Under the pointer | 8% of the colour of the words |

- **Movement** is that of L38: a click has it swell and glide there, in a hand it follows and gives past the ends.
- **Globe and Map** in the world view have the same pill and drop. The part there was solid, in the colour of the words.
- **The stopwatch** that runs while another section is open has a drop of 5 after its name. At the bottom it circles the icon as before.
- **Not as in the photos:** where the drop sticks out over the bar, the clock can't show the desktop bent, only its own black. With L44 it does.

The code is `Picker` in `src/lens.rs`, `src/shaders/drop.wgsl` and `src/tabs.rs` (which was `src/rail.rs`).

### L43: flat buttons in the timer

Built in pull request 25, asked for as "make these buttons flat". Start, Pause, Resume, Stop, Reset and Repeat on the cards have the colours of L36, now solid, without a rim, a shine, a shadow or a bend. **+1 min** is the raised grey, `#2c2c2e` and `#e5e5ea`. The second one still drops out of the first (F16). The stopwatch keeps its glass.

![Dark and light](docs/app/2026-12-28-flat-buttons.jpg)

The code is `Made::Flat` in `src/controls.rs` and `src/shaders/pair.wgsl`.

### L44: liquid glass drawn by ShojiWM

Built in pull request 25, asked for as "a highly customizable liquid glass component in shojiwm" that works on top of the app, after "it looks a bit too gray to me". The clock can't see the desktop, so its own glass took black to be behind it and put 12% white on that. ShojiWM sees all that is below and gives the glass that colour. Over solid black it is still `#202020`.

![All four sections, dark](docs/app/2026-12-28-native-glass-dark.jpg)
![All four sections, light](docs/app/2026-12-28-native-glass-light.jpg)
![The drop over the names, a toggle, and Edit pressed and parting](docs/app/2026-12-28-native-glass-parts.jpg)
![The search](docs/app/2026-12-28-native-glass-search.jpg)

The desktop in these pictures is made up.

There are eight looks. ShojiWM has them, in `src/shojiwm_lib/src/liquid_glass` of roland-mgn/ShojiWM, and `glass.json` changes them (F32). What isn't in the table is as in Regular.

| | Regular | Clear | Frosted | Deep frosted |
|---|---|---|---|---|
| Used for | globe, names, search, Edit and its drops, bar at the bottom, dial of the stopwatch | clocks of the cities, drops of the alarms, drops of the toggles, sliders and names | open search | the window (L45) |
| Blur | 5 | 0 | 14 | 40 |
| Bend, edge width | 28%, 12 | the same | the same | 2%, 32 |
| Colour split | 1 | 1 | 1 | 0 |
| Edge roundness | 2 | 2 | 2 | 2 |
| Brightness | +22% | +12% | +22% | -10% |
| Light over black | 12.5% | 7% | 12.5% | 0 |
| Colour strength | 1.25 | 1.1 | 1.25 | 1.4 |
| Near black or white | 0 | 0 | 55% | 62% |
| Shine, line along the edge | 10%, 1 | the same | the same | 6%, 1 |
| Shadow, grain | 20%, 0 | 20%, 0 | 34%, 0 | 0, 4% |
| Pressed: swells by, light | 1.5, 55% | the same | the same | 0, 0 |

**Tinted** is Regular with 85% of a colour, for the buttons of the stopwatch. **Tinted clear** is Clear with 45%, **Theme** is Regular 72% near black or white, and **Theme clear** Clear with 45%. The clock doesn't use those three.

- **Layers:** the clock is on five. From the bottom: cards, lists and sky; the hands of the clocks, the dial, and the drops of alarms and toggles; the world view, or a card that is dragged; the hands of that card, and Globe and Map; the names, buttons and search. The glass of a layer lies right under it and shows all that is below.
- **A card that is dragged** covers the hands of the others.
- **Pressed,** a piece swells, wobbles back and lights up around the pointer. Drops still part and join.
- **The drop over the names** bends what is behind it only at its two ends, so that the bar keeps its edges in it, 86.7% as thick, as in L42.
- **Still drawn by the clock:** the clocks that fly to and from the world view.
- **Without this ShojiWM,** and in the pictures of `examples/shot.rs`, the clock draws its own glass, to the pixel as before. `ANTIWEBUI_NO_GLASS=1` has it do that anyway.

The code is `Drops::glass` in `src/controls.rs`, and the numbers of the layers are in `src/ui.rs`.

### L45: deep frosted window

Built in pull request 25, asked for as a "background for windows and large surfaces that resembles windows 11 blurred background". The window is the look Deep frosted of L44, edge to edge, in place of L20 with the ground of L36 at 72% over it. The clock's ground is at **0%** there: `solid` in the answer of `clock.glass` says so, and without that word it is 72% as before.

- Measured in the dark theme: over white it is `#2e2e2e`, with Edit on it `#444444`, and over black `#070707`, with Edit `#282828`.
- What is behind it can be everything, which it starts with, or only the wallpaper.

The other end is `src/clock-glass.tsx` in the ShojiWM configuration.

## Layouts

| ID | Name | State |
|---|---|---|
| S1 | First window sketch | Replaced by S2 |
| S2 | First built window | Built (pull request 5). Replaced by S3. |
| S3 | Apple's sizes, and small windows | Built (pull request 6). The sizes are current. The rows of the sidebar are replaced by S5 and the sidebar by S8 and then S12, and what narrow windows do by S4. |
| S4 | Round sidebar button, and a bar at the bottom | Built (pull request 6). How the bar works and its material are current, its names and size are replaced by S6, and the width below which it shows by S8 and then S12. The round button is replaced by S5, which has that of S3 again. |
| S5 | Bigger, round sections in the sidebar | Built (pull request 6). Replaced by S8. |
| S6 | Bar at the bottom without names | Current, built (pull request 6) |
| S7 | Wide, low cards in narrow windows | Current, built (pull request 7). "Narrow" was below 680 with S8 and is below 640 again with S12. |
| S8 | Tabs at the top | Built (pull request 9). Replaced by S12. |
| S9 | Floating inset panel | Sketched, not picked |
| S10 | Droplet rail | Sketched with S8, picked later and built as S12 |
| S11 | Bottom dock at every size | Sketched, not picked |
| S12 | Droplet rail | Built (pull request 10). Replaced by S19. |
| S13 | Stopwatch: the dial, then the list beside it | Current, built (pull request 15) |
| S14 | Timer: a grid of cards, the first one to set a time | Current, built (pull request 16) |
| S15 | Alarm: the ring or the list, and both in narrow windows | Current, built (pull request 17). Where its button is, is replaced by S18, and what is between its rows by L40. |
| S16 | Four sections in the rail and in the bar | Built (pull request 18). The rail is replaced by S19, the bar is current. |
| S17 | Cards that grow with the window | Current, built (pull request 22) |
| S18 | Alarm: its button beside the window buttons | Current, built (pull request 24) |
| S19 | Names in the middle of the top | Current, built (pull request 25) |
| S20 | Alarm: no field, and a row for a new one | Current, built (pull request 25) |

### S1: first window sketch (25 December 2026)

![Hand-drawn window with a sidebar and a grid of glass clock cards](docs/sketches/s1-window.jpeg)

- Window buttons and a sidebar toggle at the top left.
- Sidebar: Timezones, Alarm, Stopwatch, Timer, Pomodoro.
- Top bar: a round button, a centred search field, Edit.
- A scrolling grid, three columns wide, of glass cards with an analog clock and a city name, fading at the bottom edge.

### S2: first built window (26 December 2026)

S1 as an app (pull request 5). The pictures are under L22, F6 and F7. Lengths are logical pixels.

- **Window:** opens at 1120 x 800. It has its own title bar: drag it by the sidebar or the top of the main section, double click to maximize.
- **Sidebar:** 248 wide, folded 80 (the button next to the window buttons, or Ctrl+B). Rows of 44, 50 apart, the first at 96 (136 folded). Window buttons of 12.5 as in ShojiWM's frames, their middle at 44.
- **Round button:** a globe, not a plus. It opens the world view (F6). S1 left open what it was, and the demo window of the materials page had a plus there by mistake.
- **Top bar:** 48 high at 20 from the top, 24 from the sides. Globe button 48, search bar up to 400 in the middle, Edit 76.
- **Cards:** at least 232 wide, as many columns as fit, 16 apart, 24 from the sides. Three columns at the size it opens with. The clock is 64% of the card's width, between 120 and 176. Under it the city (18 px, 600), its time and how far ahead or behind it is (14 px).
- **Clocks:** a light disc where it is day and a dark one where it is night. No numerals. Hands that run into each other like drops, and a drop on the rim for the seconds.
- **Font:** Roboto Flex, which comes with the app.

Chosen by Claude and not confirmed yet: the light and dark discs, and the drop for the seconds.

### S3: Apple's sizes, and small windows (26 December 2026)

S2 with the sizes that Apple has on the Mac (pull request 6). They are in `src/metrics.rs`. The pictures are under L23. Lengths are logical pixels, which are points on the Mac.

![The sidebar put away, and Edit split in three](docs/app/2026-12-26-no-sidebar-edit-dark.jpg)

| | S2 | S3 |
|---|---|---|
| Corners of the window | 46 | **20** |
| Bar at the top | 48 high, 20 from the top | **52** high, from the top |
| Buttons and search bar | 48 high | **36** high, 8 from the edge, 12 apart |
| Icons in buttons, text on them | 24, 15 | **20**, **13** |
| Window buttons | 12.5 | **14**, 9 apart, 19 from the corner |
| Their colours, with the line around them | `#ff5f57`, `#febc2e`, `#28c840`, no line | `#ff5c60` `#fb1627`, `#fac800` `#f8b700`, `#35c759` `#00b512` |
| Sidebar | 248 wide, folded 80 | **220** wide, put away 0 |
| Its rows | 44 high, 50 apart | **28** high, right under each other, corners 7, text 14 |
| Edit, End, Select all, Delete | 76, 72, 120, 112 wide | 56, 52, 92, 92 wide |
| Search bar | up to 400 wide | up to 320 wide |
| Cards | 24 from the sides | 20 from the sides (12 in less than 400), the first row at 60 |

**Where Apple's numbers come from.** Apple writes that large controls are capsules and that corners share a centre, but gives no numbers ([WWDC 2025, session 310](https://developer.apple.com/videos/play/wwdc2025/310/)). These were measured by others:

- The corners are those of macOS 27, where all windows have 20 ([MacBreeze](https://macbreeze.com/macos-27-window-corner-radius-resizing-fix/), [MacRumors forums](https://forums.macrumors.com/threads/override-window-corner-radius-disable-floating-sidebar.2484925/)). In macOS 26 they were 26 with a toolbar and 16 without. There the sidebar reaches the edges of the window again ([MacRumors](https://www.macrumors.com/2026/06/09/macos-golden-gate-liquid-glass/)), as it does here.
- Toolbar, buttons, window buttons, sidebar, rows, text and lines were measured on macOS 26.6.2 for [@1bye/macos](https://www.npmjs.com/package/@1bye/macos) (MIT). Nothing was found that measured them on macOS 27.
- The widths of Edit and its parts, the search bar and the cards aren't Apple's. They follow from what is in them.

**Sidebar.** Put away it is gone, its icons too. Its button moves next to the window buttons, at 93, and becomes water glass there. In S2 a strip with the icons stayed. Asked for was that it "disappears completely", which could also have been about something that went wrong. This reading was picked without asking again.

**Small windows**

![Windows of 600 and 360 to 420 by 420](docs/app/2026-12-26-small-windows-dark.jpg)

- Below 640 the sidebar goes away by itself, and comes back with the room. Opened there, it pushes the main section aside instead of squeezing it, and a press on that or on a section puts it away again.
- The search bar gets narrower first and is only its icon where less than 96 is left. Used where it has less than 150, it takes the place of the globe and Edit until it is left.
- Select all and Delete become icons of 36, 8 apart, where their words don't fit.
- Tried down to 250 x 220, and while the size changes.

### S4: round sidebar button, and a bar at the bottom (26 December 2026)

S3 with two changes, both in pull request 6. Asked for: a sidebar button that is "bigger and rounder like all other buttons", and a sidebar that goes to the bottom in a narrow window and can't be hidden there. What isn't here is as in S3.

![The round sidebar button in the dark theme](docs/app/2026-12-26-round-sidebar-button-dark.jpg)
![The round sidebar button in the light theme](docs/app/2026-12-26-round-sidebar-button-light.jpg)

**Sidebar button:** a round piece of water glass of 36 with an icon of 20, as the globe next to it. In S3 it was an icon without glass while the sidebar was there. On the frosted glass, which only ShojiWM sees, it can't bend anything. There it is a film of white, 12% in the dark theme and 50% in the light one, with the lines, light and shadow of the other buttons.

**Narrow windows**

![Windows of 420 and 250 by 560](docs/app/2026-12-26-bottom-bar.jpg)

- Below 640 the sections are a bar at the bottom of the window, which is always there. The sidebar button is gone, and Ctrl+B does nothing. With the room the sidebar comes back, unless it was put away before.
- In S3 the sidebar went away by itself below 640, and pushed the main section aside when it was opened.
- **Size:** 62 high, 8 from the bottom, in the middle. Each section is 72 wide, less where the window is narrower than 384, with 4 around them. Icons 24, names 11. Below 314 the names don't fit and only the icons stay.
- **Apple's numbers:** 62 is the height of the tab bar in iOS 26 ([Apple's developer forums](https://developer.apple.com/forums/thread/796986)) and 11 the size of its names ([Learn UI Design](https://learnui.design/blog/ios-design-guidelines-templates.html)). There it is 21 from the edges, which follows the corners of a phone. Here it is 8 from the bottom, as the controls at the top are from their edge.
- **Material:** the frosted glass of the sidebar (L20 with L23), over the main section, which scrolls under it. The app draws it, so it needs nothing from ShojiWM. The selected section is a capsule of flat colour: `#353944` in the dark theme, as the main section's own shade would hardly show, and `#f6f6f7` in the light one.
- **Movement:** the bar comes up while the sidebar leaves, both on 420 with ratio 1.0.
- The Globe and Map switch, the Undo message and the search results stay above the bar. The globe and the names on the map do too, and the flat map goes on under it.
- The search bar says "Search" where it is narrower than 150. In the narrowest windows (up to about 280) the globe makes room while Edit is split.
- **Readability:** the names in the bar at 4.6:1 or better over the brightest part of the map in the dark theme, 15:1 in the light one, leaving out the worst 5% of the pixels. The icon of the sidebar button is at 3.5:1 or better in the dark theme over a white window (3 is enough for icons).

### S5: bigger, round sections in the sidebar (26 December 2026)

What the first change of S4 was meant to be (pull request 6): "sidebar button" stood for Timezones, Alarm, Stopwatch, Timer and Pomodoro, not for the button that hides the sidebar. What isn't here is as in S4.

![The bigger sections in the dark theme](docs/app/2026-12-26-round-sections-dark.jpg)
![The bigger sections in the light theme](docs/app/2026-12-26-round-sections-light.jpg)

| | S3 and S4 | S5 |
|---|---|---|
| Height of a section | 28 | **36**, as the other buttons |
| Corners | 7 | **18**, a capsule |
| Between two sections | 0 | **4** |
| From the sides of the sidebar | 10 | **8** |
| Icon | 18 | **20**, starting at 19, where the window buttons do |
| Between icon and name | 7 | **9** |
| Name | 14 | 14 |

- The button that hides the sidebar is that of S3 again: an icon without glass on the sidebar, and round water glass once the sidebar is gone. To bring the round one back, see `src/shaders/water.wgsl` and `chrome` in `src/sidebar.rs` at commit `675ddc4`.
- The selected section is exactly as big as the others now, here and in the bar at the bottom. It was 1.1 px bigger on each side.
- **Readability** of the names, measured as in L23: 4.9:1 (morning, dark), 12.8:1 (morning, light), 4.7:1 (white app window, dark) and 7.5:1 (night, light).

### S6: bar at the bottom without names (26 December 2026)

The bar of S4 with only its icons, as asked for (pull request 6). The sidebar keeps the names. What isn't here is as in S4 and S5.

![Windows of 420 and 250 by 560, with icons in the bar at the bottom](docs/app/2026-12-26-bottom-bar-icons.jpg)

| | S4 | S6 |
|---|---|---|
| Names | 11 px, from 314 wide | none |
| Height of the bar | 62 | **52**, as the bar at the top |
| Width of a section | 72, less below 384 | **56**, less below 304 |
| Height of a section | 54 | **44** |
| Icons | 24 | 24 |

The smaller size wasn't asked for. It follows from the icons alone, and leaves 10 px more for what is above. Screen readers still get the names.

### S7: wide, low cards in narrow windows (26 December 2026)

Built in pull request 7. Asked for: in a window that is narrow enough, the saved timezones become wide and low, with the clock on the left. "Narrow enough" is below 640, where the sidebar becomes a bar at the bottom (S4). From 640 on the cards are those of S3.

![Windows of 420, 600 (editing), 250 and 360 by 620](docs/app/2026-12-26-low-cards.jpg)

| | S3, below 640 | S7 |
|---|---|---|
| Columns | 1, or 2 from about 520 | **1** |
| Clock | on top, 64% of the width, 80 to 176 | **left**, 19% of the width, **48 to 64**, 12 from the edges |
| Height of a card | 104 + the clock | **24 + the clock**, 72 to 88 |
| Between two cards | 16 | **10** |
| City | 18, in the middle | **17**, next to the clock, 14 from it |
| How far ahead or behind | 14, after the time | **13**, under the city |
| Time | 14, under the city | **26**, on the right, 18 from the edge |

- **Cards narrower than 300** (windows below 324): the time is 20, the words start 10 from the clock and end 14 from the edge.
- Where "tomorrow, 8 h ahead" doesn't fit it is "tomorrow, +8 h", and then "+8 h". A city's name that doesn't fit ends in "…".
- **Editing:** the mark is on the right, in the middle of the height. The time moves 36 to the left for it. In a card narrower than 400 the mark takes the place of the time instead.
- **From one to the other:** the cards change shape while the sidebar goes to the bottom, on the same spring (420, ratio 1.0). The clock shrinks and moves to the left, and the words fade out below it and in again next to it.
- Dragging cards into another order works as before.

The time on the right and its size weren't asked for. They fill the width that the clock leaves.

### S8: tabs at the top (26 December 2026)

Built in pull request 9. Asked for: research on what sidebar designs would look good with the app, then "C. Tabs at the top" from a playable sketch of four (S8 to S11). "No sidebar. The five sections sit in the top bar, and search becomes a round button." What isn't here is as in S3, S6 and S7.

![The sketch that was picked](docs/sketches/s8-top-tabs.jpg)
![Making way: the open search bar at 1120, editing at 900 and at 760](docs/app/2026-12-26-top-tabs-make-way.jpg)
![Windows of 680 and 679 wide](docs/app/2026-12-26-top-tabs-narrow.jpg)

| In the bar at the top | |
|---|---|
| Window buttons | at 19 from the left |
| Globe | 36, at 93 |
| Sections | **398 x 36**, in the middle of the window: 90, 60, 90, 60 and 90 wide, with 4 around them |
| Search | **36, round**, 12 before Edit |
| Edit | 56, 8 from the right |
| Cards | over the whole width, the first row at 60 |

- **Below 680** (it was 640) the sections are the bar at the bottom of S4 and S6, and the cards those of S7. 680 is where the sections in the middle are 12 from the globe.
- **The sections make way.** Where the open search bar, or Select all and Delete, would be over them, they move left, as far as 12 from the globe. Where even that isn't enough they shrink away, and come back afterwards. They move on a spring of 420 and leave on one of 520, both with ratio 1.0.

| Window | Open search bar | Editing |
|---|---|---|
| in the middle | from 1374 | from 1062 |
| moved left | 1027 to 1373 | 871 to 1061 |
| gone | below 1027 | below 871 |

- The sidebar, its button and Ctrl+B are gone. The window moves by the top edge, also over the world view.

Picked by Claude while building, not asked for: that the sections make way instead of being covered, that the search bar opens to the left of its button, and the width of 680.

### S9 to S11: the other three sketches (26 December 2026)

Sketched with S8 in a browser imitation of the glass and not built. All three would be drawn by the app, with no ShojiWM change. In S9 and S10 the selected part slides with its front in .26 s, `cubic-bezier(.2, .9, .3, 1)`, and its back in .5 s, `cubic-bezier(.3, 1.2, .4, 1)`. Sizes are for a window of 680 x 600.

**S9, floating inset panel** (A in the sketch; the sidebar as a glass panel set inside the window)

![Floating inset panel](docs/sketches/s9-floating-panel.jpg)

- Panel 188 wide, 8 from the window's edges, corners 12, frosted (blur 22), a line of 0.5, shadow 8 down, 26 wide, 20%.
- Sections 172 x 36 with corners of 18, 40 apart, the first 48 below the top of the panel. Selected: white 14% (dark), 92% (light).
- The main section starts at 204, with two columns of cards. Globe at 208, search bar 240 wide at 322.
- For: closest to the sidebar, names always there. Against: still about 200 wide, and macOS 27 dropped floating sidebars.

**S10, droplet rail** (B, the one Claude recommended)

![Droplet rail](docs/sketches/s10-droplet-rail.jpg)

- A capsule of icons, 52 x 228 with corners of 26, 8 from the left, in the middle of the height. Glass blur 14.
- Icons 44 apart, the selected one on a pill of 40 filled with the system colour.
- Under the pointer or at a tap it swells to 168 and shows the names, in .5 s, `cubic-bezier(.2, 1.15, .3, 1)`.
- Cards from 72, three columns. Globe at 93, search bar 260 at 210. In a narrow window it would turn into the bar at the bottom.

**S11, bottom dock at every size** (D)

![Bottom dock](docs/sketches/s11-bottom-dock.jpg)

- A capsule of 52 at the bottom, 8 from the edge, in the middle. Frosted, blur 20.
- Each section 48 wide, the selected one grows to show its name (icon and name, 96 to 130 wide). Selected pill 44 high, corners 22, moving in .45 s, `cubic-bezier(.3, 1.25, .4, 1)`.
- Cards over the whole width. Globe at 93, search bar 260 at 210.
- For: mostly built already, one look at every size. Against: covers the bottom, and feels more like an iPhone than a Mac.

### S12: droplet rail (26 December 2026)

Built in pull request 10. S10 as sketched, in place of the tabs of S8. Its values are in L26. What isn't here is as in S3, S6 and S7.

![The sketch](docs/sketches/s10-droplet-rail.jpg)
![Windows of 640 and 639 wide](docs/app/2026-12-26-droplet-rail-bar.jpg)

| | S8 | S12 |
|---|---|---|
| Sections | in the middle of the top bar | **a rail at the left**, 52 wide |
| Cards | over the whole width, the first row at 60 | **from 72** to 20 before the right edge, the first row at 60 |
| Search | round button before Edit | **the bar of F13**, 320, in the middle |
| Globe | 36, at 93 | the same |
| Bar at the bottom | below 680 | **below 640** |
| Switch between Globe and Map | 8 from the left and the bottom | the same, at 72 from the left in a window lower than 276 |

- The sketch had the search bar 260 wide at 210. The app's own of F13 was kept.
- **To bring the tabs at the top back:** they are as they were at commit `eb0e2a3` (`src/tabs.rs`, and what `src/ui.rs`, `src/bar.rs` and `src/metrics.rs` do for them), or revert pull request 10.

### S13: stopwatch, the dial and then the list (27 December 2026)

Built in pull request 15. It looks as L32.

![A narrow window](docs/app/2026-12-27-stopwatch-narrow.jpg)
![Laps scrolled under the glass, in both themes](docs/app/2026-12-27-stopwatch-under-glass.jpg)

| | From 640 wide | Narrow |
|---|---|---|
| Dial without laps | in the middle of the window, radius (height - 180) / 2 and at most 0.235 of the width | in the middle above the bar, radius at most 0.41 of the width |
| Dial with laps | glides to the left, by a spring (120, 0.95) | glides up under the top edge, radius at most 0.215 of the height |
| List | 64 beside the dial, 400 wide and at least 216 | 20 from both sides, from the top edge of the window down to the bar. The first row starts under the buttons, and the rest scrolls up under the glass. |
| Middle of the buttons | 54 under the dial | 42 under the dial |

- Rows are 46 high: the lap, its time, and what the watch showed then. That last one is left out where the list is narrower than 310.
- **Under the glass,** in narrow windows, asked for as "make the laps be scrollable and go under the glass dial and glass buttons but you can only click the one under the buttons". The dial bends the laps as they pass: they are sharp near its rim, and further in than half to one and a half times the width of the bend they are blurred by 5 px and at half strength, so that the numbers stay easy to read. The buttons bend them as all water glass does. Above the line where the first row starts a lap takes no clicks. The wheel scrolls the list over the dial and the buttons as well.
- At the top the laps fade out from 52 to 8 under the edge of the window, before they get to the buttons of the window.
- A lap that is taken while the list is scrolled brings it back to its start in 460 ms, so that its drop lands in sight.
- **Before that,** in the same pull request, the list of a narrow window started under the buttons and its laps went away there. That is back with `list: [20, buttons + 38, w - 40, floor - buttons - 38]` and `lead: 0` in `Place::low` of `src/stopwatch.rs`.
- **Turned down:** the list always beside the dial, and always under it.

### S14: timer, a grid of cards (27 December 2026)

Built in pull request 16. It looks as L33.

![A narrow window](docs/app/2026-12-27-timer-narrow.jpg)

| | From 640 wide | Narrow |
|---|---|---|
| Cards | in the grid of the cities, as wide and as high as those | one below the other, 84 high and 10 apart |
| The first one | as big as the others | 250 high |
| Dial | in the middle, 7 under the top | at the left, its middle 45 from the edge |
| Time and name | in the dial | 90 from the left edge, the time at most 28 px, or 24 from one hour on, and smaller where there is less room |
| Buttons | 92 wide, 12 above the bottom | 72 wide, or 60 in cards narrower than 340, 12 from the right edge |

- **The first card** has three wheels, each 74 wide with its numbers 34 apart, 24 px, weight 720, width 116, and an arrow of 52 x 34 above and below each. Its button is 92 wide.
- **The dot** in the colour of a timer is 12 big, 22 from the corner of a tall card, and before the name in a low one.
- **Edit** is where it is over the cities. While it is on, a cross of 28 is in the place of the dot, or of the buttons in a low card.
- **Turned down:** one timer in the middle of the window, one big with the others small beside it, a plus button, and wheels above all the timers.

### S15: alarm, the ring or the list (27 December 2026)

Built in pull request 17. It looks as L34.

![The list, with an alarm open](docs/app/2026-12-27-alarm-list.jpg)
![From the list to the ring](docs/app/2026-12-27-alarm-switch.jpg)
![A narrow window](docs/app/2026-12-27-alarm-narrow.jpg)

| | From 640 wide | Narrow |
|---|---|---|
| Ring | in the middle beside the rail. Its outer radius is half the height under the top bar less 78, at most half the width less 160, and at most 400. | in the middle at the top, outer radius 0.293 of the width and at most 0.154 of the height |
| Width of the ring | 0.245 of that radius, at most 92 | 0.309 of it |
| Drops | radius 0.583 of half that width, at most 24. Close to each other 1.4 times smaller. | 0.58 and 0.395 of half that width |
| Names | 24 outside the ring, 38 apart, closer where there is no room for that | none |
| List | in place of the ring, at most 720 wide | always there, under the ring, 12 from both sides |
| Settings of an alarm | in the middle of the ring, or in its row of the list | in its row |

- **Close to each other,** asked for as "when two alarms are near each other they overlap make sure to let both be seen at the same time": drops that would be less than 49 apart get smaller and take two lanes of the ring, where they are 35 apart (both for drops of 21). Their names stay in order and never lie on each other. Up to 40 alarms.
- **Rows** are 68 high and 8 apart, and 254 high when open, under Today, Tomorrow and Later, with what rings next first. The drop of an alarm is the switch of its row: radius 19 on and 13 off, 13 to each side of the middle of a groove of 60 x 34.
- **Switching,** asked for as "make a list view for the alarms that you can switch and when you switch the list becomes the dots": each row closes around the drop of its switch, which flies to its place on the ring, one after the other, 26 ms apart. On the way back each drop opens into its row. The button for that is round, 8 to the left of the bar, and the app remembers which of the two was open.
- **The bar** in the top bar takes a new alarm, "New alarm, like 15:30 stretch".
- Windows without room for the names around the ring (an outer radius under 170) leave them out.

### S16: four sections (27 December 2026)

Built in pull request 18. Pomodoro (F5) is gone from the rail of L26 and the bar of L30. What isn't here is as there.

![The rail with four sections](docs/app/2026-12-27-four-sections.jpg)

| | S16 | before |
|---|---|---|
| The rail | 52 x **184**, from **208** down in a window 600 high | 52 x 228, from 186 down |
| The bar at the bottom | **232** wide, its sections less than 56 below a window of **248** | 288, below 304 |

To bring it back, add `Pomodoro` to `Section` in `src/ui.rs` and `icons::NUTRITION` to `symbol` in `src/rail.rs`.

### S17: cards that grow with the window (27 December 2026)

Built in pull request 22. Up to 1120 wide the cards are as in S3 and S14.

![A window of 1800 x 1100, and a narrow one](docs/app/2026-12-27-presets.jpg)

| | S17 | Before |
|---|---|---|
| The least a card is wide | **232** up to a window of 1120, then more, up to **340** at 2020 | 232 |
| Clock of a city | 0.64 of the card, 80 to **216** | 80 to 176 |
| Dial of a timer, half | 60 to **131**, at most half of the card's height less 59 | 60 to 101 |

In a window of 1800 that is five cards of 329 in a row in place of six of 271.

### S18: alarm, its button beside the window buttons (27 December 2026)

Built in pull request 24. The button that turns the ring into the list and back is 14 after the window buttons, 36 round, where the globe is in Timezones. It was 8 to the left of the bar (S15). There is still none in narrow windows. The picture is with L40.

### S19: names in the middle of the top (28 December 2026)

Built in pull request 25, in place of the rail of S12. What isn't here is as in S3, S6 and S7.

| | S12 | S19 |
|---|---|---|
| Sections | a rail at the left, 52 wide | **308 x 36** in the middle of the top: 90, 60, 90 and 60 wide, with 4 around them |
| Cards | from 72 to 20 before the right edge | **from 20 to 20** |
| Ring of the alarms, its list, the stopwatch with its laps | in the middle of what the rail left | in the middle |
| Search | a bar of 320 in the middle | **a button of 36**, 12 right of the sections, in Timezones only (F29) |
| Switch between Globe and Map | 72 from the left in low windows | always 8 |
| Bar at the bottom | below 640 | the same |

- **In Edit** the sections stay in the middle from 876 on, and below that move left for Select all and Delete. From 640 to 732 those two have icons and no words, so that all of it fits.
- The sections don't move between the four. They leave the top as the bar comes up from the bottom, and the other way round.

### S20: alarm, no field, and a row for a new one (28 December 2026)

Built in pull request 25, asked for as "remove this bar completely". The field for a new alarm of S15 is gone, and nothing is in its place. The last row of the list, 68 high as the others, is "New alarm" (F30). The button of S18 stays.

## Features

| ID | Feature | State |
|---|---|---|
| F1 | Timezones | Built (pull request 5). The list of the search is replaced by F13. |
| F2 | Alarm | Current, built (pull request 17) |
| F3 | Stopwatch | Current, built (pull request 15) |
| F4 | Timer | Current, built (pull request 16). It makes a sound since pull request 17 (F18). |
| F5 | Pomodoro | Dropped in pull request 18, never built |
| F6 | World view | Built (pull request 5). Replaced by F8. |
| F7 | Edit: End, Select all, Delete | Built (pull request 5). Its sizes are now those of S3. How it splits is replaced by F9, and that by F12. |
| F8 | World view over the whole main section | Current, built (pull request 6). How it opens and closes is replaced by F10, and that by F11. |
| F9 | Edit: the others come through the main button | Built (pull request 7). Replaced by F12. |
| F10 | World view that opens like a drop | Built (pull request 7). Replaced by F11. |
| F11 | World view: every clock lands on its city | Current, built (pull request 8) |
| F12 | Edit: Delete drops out first, then Select all | Current, built (pull request 8) |
| F13 | Search bar that opens into the list, with pins | Current, built (pull request 8). Shut it is the button of F29. |
| F14 | Search as a round button | Built (pull request 9). Replaced by the bar of F13 again (pull request 10). |
| F15 | Sky that follows the sun of each city | Current, built (pull request 11) |
| F16 | One glass button that splits in two | Current, built (pull request 15), in the stopwatch. Its colours are replaced by those of pull request 16, and in the timer it is flat (L43). |
| F17 | A colour for each timer | Current, built (pull request 16). The colours are those of L36, and how they come out is replaced by L41. |
| F18 | A helper that rings with the window closed | Current, built (pull request 17). What it shows is replaced by F20. |
| F19 | Six sounds made for the clock, and any file | Current, built (pull request 17) |
| F20 | What rings is a notification | Current, built (pull request 18), where the bar doesn't show it (F23) |
| F21 | Commands | Current, built (pull request 20) |
| F22 | One window only | Current, built (pull request 20) |
| F23 | Live activity in the bar | Current, built (pull request 21, and `ed1dd43` in shoji-bar-4) |
| F24 | Timer presets | Current, built (pull request 22) |
| F25 | A toggle and a slider that are held by a drop | Current, built (pull request 23). The toggle is in the alarms since pull request 25. The slider is only in a window to try it in. |
| F26 | Timers are picked in Edit | Current, built (pull request 24) |
| F27 | Timers can be dragged into another order | Current, built (pull request 24) |
| F28 | A cross that cancels a new alarm, and words where there are none | Built (pull request 24). The field and its cross are replaced by F30, the words without alarms are current. |
| F29 | Search that takes in the sections | Current, built (pull request 25) |
| F30 | A row that adds an alarm | Current, built (pull request 25) |
| F31 | Circles in place of the toggles in Edit | Current, built (pull request 25) |
| F32 | A window that sets up the glass | Current, built (pull request 25) |
| F33 | A dragged card is right under the pointer | Current, built (pull request 25) |

### F1: Timezones

- The city of this computer's time zone comes first, then New York, London, Tokyo, Sydney and São Paulo. The list is kept in `~/.local/state/shojiwm-clock/cities.json`.
- Search finds 6258 cities by name, with or without accents, or by country. "paris, fr" narrows it down. Names that start with what was typed come first and the biggest cities first, but a city of exactly that name counts 20 times its size. Arrow keys and Enter pick one of the six that show.
- Times follow the system's time zone data, including summer time.

### F6: World view

![The globe, open over the saved cities](docs/app/2026-12-26-world-globe-dark.jpg)
![The flat map in the light theme](docs/app/2026-12-26-world-map-light.jpg)

- It grows out of the globe button from the top down, 12 from the edges. The search bar and Edit stay on top of it. In a main section at least 640 high it leaves 30% (at least 220) at the bottom, where the saved cities still scroll. In a lower one it takes everything.
- The globe button turns into the close button. Escape closes it too.
- **Movement:** that of the Live Activities (`feel` in `src/liquid.rs` of shoji-bar-4, branch `feat/live-activities`). Right and bottom edges on a spring of 260 with ratio 0.80, left and top on 170 with 0.92, closing on 620 with 1.0.
- **Globe and Map:** a switch in the bottom left corner. The ball unrolls into the flat map in 1.1 s, `cubic-bezier(.6, 0, .2, 1)`.
- Drag to turn, with some momentum. Scroll or pinch to zoom, up to 8 times. A click on a saved city turns the map to it. A city that was searched for shows up on the map, with a plus to keep it.
- Day and night are where they are at that moment, with twilight between the sun at 0.8 and 6 degrees below the horizon. Names never cover each other.
- Coasts and cities come from Natural Earth (public domain), made with `tools/make_data.py`.

**Asked for and dropped the same day, never built:** a bar at the bottom of the world view to close it, like the bar of the Live Activities. The close button replaced it.

### F7: Edit

![Edit split in three, with two cities picked](docs/app/2026-12-26-edit-dark.jpg)

- Edit (76 wide) splits like a drop into Select all (120), Delete (112) and End (72), 12 apart, in 1 s with `cubic-bezier(.1, .9, .2, 1)`. End is where Edit was.
- Clicking cards picks them, Delete removes them. Cards can be dragged into another order while editing.
- Undo is there for 8 seconds after deleting. It wasn't asked for.
- Later: picking cities on the map as well.

### F8: World view over the whole main section

![The globe over the whole main section](docs/app/2026-12-26-world-everything-globe-dark.jpg)
![The flat map in the light theme, with the sidebar put away](docs/app/2026-12-26-world-everything-map-light.jpg)

F6 with these changes. What isn't here is as in F6.

- It covers the main section from edge to edge, 0 from the sides, with no border of its own. In F6 it stayed 12 away from them.
- **No saved cities below it any more.** In F6 they had 30% of the height, and still scrolled. Their names and times are on the map.
- Edit closes it and starts picking in the list, as there is no list to pick from next to it. Opening it ends Edit.
- **Globe:** as big as fits between the bar at the top (60) and 16 from the bottom, 16 from the sides.
- **Flat map:** from side to side, and at least 76% as high as the world view. In a tall window it goes on past the sides, and dragging brings those in. Above the north pole there is sea and below the south pole ice, where the map repeated itself in reverse.
- **Globe and Map:** two halves of 78 x 36, 8 from the corner, the solid part 3 inside the glass.
- The Earth turns to a city in 1000 ms, `cubic-bezier(.1, .9, .2, 1)`, whatever the flow is.

### F9: Edit, the others come through the main button

F7 with another movement (pull request 7). Asked for: nothing gets thicker while the parts are still together, and the other buttons come right through the main one without changing width, similar to bea4dev's [true-liquid-glass-shojiwm](https://github.com/bea4dev/true-liquid-glass-shojiwm). That repository has no licence, so nothing was copied from it. Its page could not be opened while this was built, so the movement follows what was asked for and what was noted about its demo before: `cubic-bezier(.1, .9, .2, 1)`, 1000 ms, a blend of 40.

![Edit splitting, 0 to 600 ms](docs/app/2026-12-26-edit-through.jpg)

| | F7 with L23 | F9 |
|---|---|---|
| Edit and End | 56 and 52 wide, Edit shrank | both **56**: it stays as it is and only its word changes |
| Select all and Delete | grew from inside Edit to their width | slide out from behind it **at their full width** (92, or 36 as icons) |
| Height while together | up to 2.5 px more where they overlapped, a quarter of the merge distance | **36 all the time** |
| Between two that part | one merge distance (10) for all, letting go at the end | a neck of up to **24** (2.4 x the merge distance), only once they are nearly apart, gone at 95% of the final gap |
| Time at flow 5 | 558 ms | **848 ms** (800 at flow 0, 1000 at 21) |

- The words are on the parts from the start and show from 60% to 95% of the way out.
- Going back is the same the other way round.
- The search bar and the globe never reach for the parts.

### F10: world view that opens like a drop

F8 with another way to open and close (pull request 7). Asked for: a more liquid opening.

![Opening as a globe and as a map, and closing](docs/app/2026-12-26-liquid-world-view.jpg)

In F6 and F8 a rounded rectangle grew out of the globe button. Now it is a drop:

- **It leaves the button** with a neck between the two, which reaches 80 (40 + 4 x the merge distance of water glass) and is gone when the drop is large.
- **It grows** as a round body and wets the sides of the main section once it is within 120 of them (60 + 6 x the merge distance). It climbs along them, and the corners fill last.
- **Its edge** bends what is in it like a lens, up to 23 px over the outer 46, less in a small drop. It has a thin light line (white, 40% in the dark theme and 75% in the light one) and a shadow (black, 28%, 8 lower). All of that fades away as it fills up, so the open world view looks as in F8.
- **Closing** it draws together first and is then pulled back into the button.

| Springs, stiffness and damping ratio | Flow 0 | Flow 5 | Flow 21 |
|---|---|---|---|
| Opening, its middle | 250, 1.0 | 231, 0.95 | 170, 0.80 |
| Opening, its size | 125, 1.0 | 115, 0.98 | 85, 0.92 |
| Closing, its middle | 230, 1.0 | 230, 1.0 | 230, 1.0 |
| Closing, its size | 460, 1.0 | 460, 1.0 | 460, 1.0 |

In L23 the edges were on 382 with 0.95 and 330 with 0.98 at flow 5, and closed on 620 with 1.0. The shape is in `src/shaders/drop.wgsl` and `Drop` in `src/world.rs`.

### F11: world view, every clock lands on its city

F8 with another way to open and close, instead of the drop of F10 (pull request 8). Picked from three openings that could be played in a sketch.

![Opening, as a globe](docs/app/2026-12-26-clocks-land.jpg)

**Opening, 1080 ms.** Times are from the click, and `late` is 34 ms for each clock before it, or less when there are more than six, so that the last one is never more than 170 ms late. The clocks in view go first.

| What | When | How |
|---|---|---|
| The ground covers the cards | 0 to 200 | smoothstep |
| The Earth shows | 60 to 360 | smoothstep |
| The Earth grows from 93% to its size | 40 to 800 | 1 - (1 - t)³ |
| A clock shrinks from its size in the card to a dot of 11 | late + 10 to late + 610 | `cubic-bezier(.3, 0, .25, 1)` |
| It flies to its city, bowed by 10% of the way | late + 60 to late + 740 | `cubic-bezier(.55, 0, .2, 1)` |
| The dot and the name of the city | late + 620 to late + 860 | smoothstep |
| The clock gives way to the dot | late + 700 to late + 860 | smoothstep |
| The switch between Globe and Map | 780 to 1050 | smoothstep |

- A city on the far side: its clock goes to the rim of the globe, shrinks to 2 and is gone at 98% of the way.
- In the flat map the clocks land in the same way.
- **Closing, 320 ms:** everything fades, `cubic-bezier(.3, 0, .4, 1)`, and nothing moves. The cards are in place underneath. Opened again while it fades, it comes back in 160 ms.
- **Tried in the sketch and turned down:** the world growing out of the globe button as a blurred circle (800 ms, `cubic-bezier(.45, 0, .15, 1)`).
- **In the same sketch, not picked.** Daylight, 1050 ms: the Earth comes up at night (70 to 330, from 96.5% of its size) and then daylight spreads from under the sun to where it is now (210 to 960, `cubic-bezier(.3, 0, .1, 1)`). Turn, 1150 ms: the Earth comes up from 86% of its size and turns 80 degrees into place, `cubic-bezier(.12, .75, .12, 1)`.

### F12: Edit, Delete drops out first, then Select all

F7 with another movement, instead of F9 (pull request 8).

![Edit opening, 50 to 860 ms](docs/app/2026-12-26-edit-drops.jpg)

| | F9 | F12 |
|---|---|---|
| Order | both at once, from behind Edit | **Delete out of Edit at 0 ms, Select all out of Delete at 330 ms**, when Delete is nearly open |
| Size when they come out | 92 or 36 wide, 36 high | **drops of 26**, which open to 92 or 36 wide and 36 high |
| Coming out | 848 ms at flow 5 | 300 ms each, `cubic-bezier(.35, 0, .2, 1)` |
| Opening | not | from 170 ms after the drop starts, 320 ms, `cubic-bezier(.3, .1, .15, 1)` |
| All of it | 848 ms | **820 ms**, whatever the flow is, and 631 ms back |
| Neck | 24 (2.4 x the merge distance) | 22 (2.2 x), gone at 95% of the final gap |

- End plays it backwards, so Select all goes back into Delete first.
- The words show from 55% to 95% of the opening. The light of the pointer on Edit is off while they are still one piece.
- The search bar and the globe make way in 450 ms, `cubic-bezier(.3, 0, .1, 1)`.

### F13: search bar that opens into the list, with pins

Replaces the separate sheet of F1 with six results under the search bar (pull request 8). That sheet was solid, at least 300 wide, 52 from the top, with corners of 13, and a check on the saved cities.

![Opening, a pin on the city under the pointer, and the light theme](docs/app/2026-12-26-search-opens.jpg)

- **It is one piece:** the bar itself grows from 320 to 400 wide, and down to as many as 8 rows of 40. Its corners stay 18. Where fewer than 300 are left next to the other controls it takes their place.
- **A click opens it** with all 6258 cities, the biggest first. Typing narrows them down and the bar gets as low as the list.
- **The glass turns milky:** 88% solid (the sketch had 84%, raised for more contrast over the map in daylight) in a shade between the ground and the cards (45%), over a blur of 14. The shadow grows to 44 wide, 14 lower and 40% (20% in the light theme).
- **The line** under what is typed is 1 high, 12% of the text colour, and starts and ends 15 from the sides.
- **The pin** shows on the city that the pointer or the arrow keys are at. On a saved city it is always there, filled, in the system colour. It is 28, with an icon of 18.
- **The part that marks the city** glides to the next one in 220 ms, `cubic-bezier(.2, .9, .2, 1)`.

| | In the timezones | Over the open map |
|---|---|---|
| Press the pin | saves the city, the list stays open | the same |
| Press a filled pin | removes it, with Undo for 8 seconds | the same |
| Click the name, or Enter | saves the city and closes | turns the map to it and closes |
| Escape, the x, or a click elsewhere | closes (Escape clears what was typed first) | the same |

| Springs, stiffness and damping ratio | Opening | Closing |
|---|---|---|
| Width | 420, 0.9 | 520, 0.9 |
| Height | 230, 0.84 | 420, 1.0 |
| Milk | 260, 1.0 | 420, 1.0 |

The plus on a city that was looked up on the map is the same pin now. Undo says "removed" instead of "deleted".

### F14: search as a round button

Built in pull request 9, with S8. Shut, the search bar of F13 is a round button of water glass, 36, with an icon of 18, 12 before Edit. Before, it was a bar of 320 in the middle. What it opens into is as in F13.

- **Opening:** it grows from the button to the left, to 400 and down into the list, on the springs of F13. Its right edge stays where the button's was.
- **Under the pointer** it swells and gives like the other buttons, and gets 8% of the colour of the words.
- Where fewer than 300 are left of it, open, it takes the place of the other controls, as in F13.
- While editing it stays before Select all. Where it can't open next to the parts of Edit, pressing it ends editing first.

### F15: sky that follows the sun of each city

Built in pull request 11. How it looks is L27.

- **The sun:** each card has the colours for how high the sun is over that city at that moment, so winter days are short and polar nights are dark all day. By day and by night the colours don't change.
- **Morning or evening:** morning turns into evening around noon and back around midnight, by 0.5 + 0.8 x the sine of the sun's hour angle, between 0 and 1. Nothing jumps, also where the sun stays low all day.
- **Stars** come out little by little, the bright ones first, and leave in the same way. The faintest magnitude to be seen is -2.01 - 0.81 x the sun's height down to -7.7 degrees and 2.78 - 0.18 x it below ([Belokrylov and Nikiforov, 2011](https://www.astro.bas.bg/AIJ/issues/n16/08_MNikifor2.pdf), with the sign of the second one made to fit their measurements). The first show with the sun 2.5 degrees down, and all of them at 13.
- **They turn** around the middle of the clock at the speed of the real sky, once in 23 h 56 min: against the clock in the north and with it in the south. They are scattered and not the real constellations.
- The sky is drawn again every 10 seconds, and not at all while nothing in it changes. The glass is worked out together with the sky, so nothing behind it has to be read back.
- **In the world view** (F11) each clock takes its piece of the sky along to its city.
- **Turned down:** the real stars, trails, a turn on opening, and stars that drift all the time.

### F2: alarm

Built in pull request 17. It looks as L34, laid out as S15.

- **Adding one:** press the ring at its hour, in steps of 5 minutes, and type its name in the middle. Or type it in the top bar: "15:30 stretch", "stretch at 9", "tea in 20 min", "7pm run", "1530 call".
- **Changing its time:** drag its drop round the ring, type it in the middle, or use the arrow keys, 5 minutes at a time.
- **Opening one:** press its drop. In the middle of the ring are its name, its time, the days, the sound, snooze and how long that is, and Delete, Turn off and Done. Escape closes it.
- **Days,** asked for as "just like apple does": any of Monday to Sunday. None is once. It says "Every Tuesday", "Weekdays", "Weekends", "Every day" or "Mon, Wed".
- **Snooze:** on or off for each alarm, from 1 to 60 minutes, and 9 at first.
- **One that rings once** stays on the ring, off, until midnight, so that it can be used again. The next morning it is gone.
- **Edit** picks drops or rows, with Select all and Delete as in F12. What was deleted can be brought back for 8 seconds.
- **The middle** shows what rings next and in how long.
- They are kept in `~/.local/state/shojiwm-clock/alarms.json`. What is in there is at the top of `src/alarms.rs`.

### F3: Stopwatch

Built in pull request 15. It looks as L32, laid out as S13.

![The first two and a half seconds](docs/app/2026-12-27-stopwatch-start.jpg)
![A lap](docs/app/2026-12-27-stopwatch-lap.jpg)
![A reset](docs/app/2026-12-27-stopwatch-reset.jpg)

- **Running:** the drop glides round the rim once a minute.
- **The tail** starts at the place where the drop was started and never reaches further back: after a way of w radians it is 0.34 x (1 - exp(-w / 0.34)) long. The first sketch had it come out at its full length within half a second, behind the start, which was turned down as "longer than the place it started". After a stop it runs into the drop by a spring (60, 1), and a start before that is over goes on from what is left.
- **Lap:** a drop buds off the running one, hangs on the rim, and falls into the list in 760 ms: 0.11 x ease-out over the first 42%, and from 26% on 0.89 x t^2.3. It spreads over its row in 420 ms and clears, and the words come up behind it one after the other, 60 ms apart. The other rows make room in 720 ms, slow at both ends: 6t^5 - 15t^4 + 10t^3.
- **Water is kept:** the running drop is up to 30% smaller just after a lap, 12% smaller with its whole tail, and bigger by up to 40% as drops come back.
- **Reset:** every row in view draws together into a drop in 180 ms, the lowest first, and flows back in 420 ms, faster and faster. The drop goes the short way to the top in 440 ms and 110 ms more for each radian, with its tail reaching to where it was 70 ms ago and the lamp 95 ms behind. The numbers run to zero with it.
- **Fastest and slowest** lap in green and red, from two laps on.
- **It keeps counting** in another section, with the window closed, and after a restart. It is kept by the time of day in `~/.local/state/shojiwm-clock/stopwatch.json`: `since` (milliseconds since 1970, or null while it stands still), `before` (what it had counted until then) and `laps`.
- **In another section** a small drop circles the icon in the rail, 0.125 of the icon in radius, five times a second, and once a second since pull request 19.
- **Keys:** Space starts and stops, L takes a lap, R resets.
- **Turned down:** laps as bars or as differences, stopping when the window closes.

### F4: timer

Built in pull request 16. It looks as L33, laid out as S14.

![A new one slides out of the first card and winds up](docs/app/2026-12-27-timer-start.jpg)

- **Several at once,** each in a card of its own, the newest first. They stay when they are over, ready to go again.
- **Setting a time:** scroll or drag a wheel, press a number or an arrow, or type two digits. A notch of the mouse wheel is one. An arrow that is held goes on after 380 ms, every 190 ms and then faster, down to 45 ms. Up to 23 h 59 min 59 s.
- **Start** has a new card slide out from under the first one, by a spring (220, 0.96), and its dial winds up from zero in clicks in 800 ms.
- **The dial goes back to zero** like that of a kitchen timer, one click for each second, with a spring that gives a little (1100, 0.42). In between nothing moves and nothing is drawn.
- **Dials** have the scale that fits the time: a turn of 1, 5, 15, 30 min, 1, 2, 3, 12 or 24 h, in clicks of 1, 5, 15, 30 s, 1, 2, 5, 15 or 30 min.
- **Twisting a dial** adds and takes away time, a click at a time, also while it runs. The arrow keys do the same. Let go at the end of the turn, it gets the next bigger scale.
- **Buttons** (F16): Start, then Pause and +1 min, then Resume and Reset, and at the end Stop and Repeat.
- **When it is over** the colour of the timer spreads from the dial over the card in 500 ms, and the knob rattles for 750 ms every 1.5 s, for a minute. It makes no sound yet: the sound and ringing with the window closed come with the alarms. (They came with pull request 17, F18.)
- **Names:** a timer is named by its time, such as "10 min". Press the name to write another one. An empty one goes back to the time.
- **Edit** shows a cross on each, and what was deleted can be brought back for 8 seconds.
- **It keeps counting** in another section, with the window closed, and after a restart. They are kept by the time of day in `~/.local/state/shojiwm-clock/timers.json`. What is in there is at the top of `src/timers.rs`.

### F16: one glass button that splits in two

Built in pull request 15, for the stopwatch and the timer: `split_button` and `drop_out` in `src/controls.rs`.

- **At rest** there is one, 148 x 48. The second drops out of it as Delete does out of Edit (F12), and both are 124 x 48, 12 apart. That takes 490 ms, and 1.3 times faster back: moving apart 300 ms, `cubic-bezier(.35, 0, .2, 1)`, and from 170 ms on the drop of 32 opens, `cubic-bezier(.3, .1, .15, 1)`.
- **Colours,** asked for as "add some colors to stop and start buttons": Start and Resume `#30b453`, Stop and Reset `#f0453d`, at 44% in the glass and at 34% in the light theme. Lap is plain glass. From one colour to the next the glass clears in between, 260 ms.
- **Words** give way to each other: 90 ms out, 170 ms in.
- **Changed by pull request 16:** Apple's system colours take the place of those above, Start, Resume and Repeat `#30d158` (light `#34c759`), Pause `#ff9230` (light `#ff8d28`), Stop and Reset `#ff4245` (light `#ff383c`). In the stopwatch they are as strong as before, so that the laps show through. In the timer they are at 97% in both themes, with `#0d0f12` on them, asked for as "make the pills colors more intenze just like apple does". There the buttons are 36 high, 92 wide and 8 apart, and the drop is 26. The colour of a button no longer reaches the one beside it.

### F17: a colour for each timer

Built in pull request 16, asked for as "you can decide the colors yourself for each timer between a given list, system colors are the default one".

- **Picking one:** press the dot in the card. The numbers around the dial give way to eight dots of 18, which come up one after the other, clockwise, in 320 ms. In a low card they are in a row in place of the time and the buttons. The one it has gets a ring. Escape or the dot closes it again.
- **The list:** the system colour, which every new timer has, and seven more. The first value is for the dark theme and the second for the light one, and what is written on them has a contrast of 4.5 to 1 or more.

| Colour | Dark | Light |
|---|---|---|
| System | `#d0bcff` or what ShojiWM says | `#6750a4` or what ShojiWM says |
| Red | `#ff9a94` | `#c0303a` |
| Orange | `#ffb27d` | `#b8480f` |
| Yellow | `#f2d266` | `#856200` |
| Green | `#8ee08a` | `#2a7535` |
| Teal | `#5fdccf` | `#0f766e` |
| Blue | `#7db8ff` | `#1f6fd0` |
| Pink | `#ff9cc0` | `#c02f6c` |

### F18: a helper that rings with the window closed

Built in pull request 17: `shojiwm-clock --ringer`, in `src/ringer.rs`.

- **It starts at login.** The window writes `~/.config/systemd/user/shojiwm-clock-ringer.service` when it opens, turns it on and starts it, without a password. It is started again after the app was built again.
- **To turn it off:** `systemctl --user disable --now shojiwm-clock-ringer.service`. The window leaves it off then. `systemctl --user enable --now` with the same name brings it back.
- **It sleeps until the next alarm or timer** and does nothing in between. It wakes when the lists, the clock of the computer or its time zone change. It takes about 8 MB.
- **When something rings** it shows the drop of L35 (`shojiwm-clock --ring`), with Stop and Snooze for an alarm, and Stop and Repeat for a timer. The sound starts after 380 ms. After 5 minutes it is quiet, and the drop hangs there until it is answered. Several come one after the other.
- **While the computer sleeps it stays asleep.** What came more than a minute ago is shown when it wakes up, without a sound: "Missed, 1 h ago", with OK.
- **Turned down:** ringing only while the window is open, and waking the computer.

### F19: six sounds made for the clock, and any file

Built in pull request 17: `src/sound.rs`. Asked for as a small set of water and glass sounds, plus files of your own. They are worked out by the app itself, so there are no sound files.

| Sound | What it is |
|---|---|
| Drip, for new alarms | four drops, at 620, 760, 540 and 690 Hz |
| Glass | two struck glasses, 1046.5 and 1568 Hz |
| Bell | a bowl, 440 Hz |
| Tide | two soft waves with 392 and 523.25 Hz in them |
| Chime, for timers | three tubes, 783.99, 987.77 and 1174.66 Hz, 200 ms apart |
| Pulse | twice three short tones, 659.25, 659.25 and 880 Hz |

- Each is at most 3.1 s long and starts again every 3.2 s. Pressing one in the settings plays it once.
- **Files:** "Choose a file..." opens the file window of the desktop. If the file is gone later, Drip plays.
- It plays them with the first of these that is there: `pw-play`, `paplay`, `aplay`, `mpv`, `ffplay`, and mpv first for files that aren't WAV.

### F20: what rings is a notification

Built in pull request 18 (`src/ring.rs`), in place of the drop of L35. The clock's island in the bar is to take its place later.

- `shojiwm-clock --ring` has no window any more. It sends a critical notification, which stays until it is answered and also comes while others are kept quiet.
- **What it says:** the name, and under it the time of an alarm, "Time is up" for a timer, or "14:40. Missed, 1 h ago".
- **Buttons:** Stop, with Snooze or Repeat, and only OK for one that was missed. Putting it away stops it as well.
- The sound starts after 380 ms, again every 3200 ms, and is quiet after 5 minutes, as before.
- Where nothing shows notifications it opens the window of the clock.

### F21: commands

Built in pull request 20 (`src/cli.rs`), for a terminal, a launcher or key bindings. They change the files that the window and the helper follow, so nothing has to be open.

| Command | |
|---|---|
| `timer 10m tea` | starts one: `10m`, `1h30m`, `1 h 30 min`, `90s`, `1:30`, `1:00:00`, or `10` for minutes, from 1 s to 24 h |
| `timer list` | number, time, name and state |
| `timer pause`, `resume`, `add`, `stop`, with a number or without | without one it is the one with the least left that this can be done to. `add` is one minute. |
| `stopwatch`, `start`, `stop`, `lap`, `reset` | alone it tells the time |
| `alarm 7:30 wake up` | rings once, and reads what the bar of the alarms does |
| `stop`, `snooze` | what rings now. `snooze` repeats a timer. |

The stopwatch of an open window follows them without the drops of F3.

### F22: one window only

Built in pull request 20. A second start brings the window that is open to the front, through ShojiWM's `workspaces.get` and `windows.activate`, and ends. Two windows wrote over what the other kept. The open one holds `window.lock` in `~/.local/state/shojiwm-clock`.

### F23: live activity in the bar

Built in pull request 21 here, and on the branch `feat/clock-activity` of shoji-bar-4 (`src/clock_activity.rs`).

![The pill, its island, and one that rings](docs/app/2026-12-27-bar-island.jpg)

- **The bar works out the times itself** from the files of the clock, so the clock can be closed. The buttons run the commands of F21.
- **Pill:** 60 long as the others, a ring of 15 that is 2.5 thick and empties in the colour of the timer (F17, dark), and the time, "6:10" or "1h04". That of the stopwatch fills once a minute, in the system colour. In front is what rings, then the timer that ends next, then paused ones and the stopwatch.
- **Island:** a row for each with a ring of 40, 5 thick, the name, and the time at 26 px, weight 600. Pause and 1 min, or Resume and Stop. The stopwatch has Stop and Lap, or Resume and Reset for 20 s after it was stopped.
- **When something rings** the island opens after 180 ms, on the overlay layer and without the keyboard. Clicks elsewhere go where they should, and it stays until it is answered. The ring is `#ffc069`.
- **How the two talk:** `--ring` writes `ringing.json` (`key`, `name`, `time`, `note`, `other`, `timer`) and removes it at the end. It asks the bar with `clock` on its socket, and again every 3 s. Without an "ok" it sends the notification of F20.

### F24: timer presets

Built in pull request 22. Four chips in the first card, between the wheels and Start, with the times that are used most. One click starts a timer.

- **Which ones:** the four lengths that were started most, by Start, a chip or a command, the shortest first. Until there are four, 1, 5, 10 and 25 min fill up. What was used is counted in `presets.json` in `~/.local/state/shojiwm-clock`, as `{ "300": 4 }`. Counts don't fade.
- **Chips:** 28 high, capsules, 6 apart, 12 from the sides of the card and at most 336 together. 12 px, weight 600, on 8% of the ink, 17% under the pointer and 24% pressed.

### F25: a toggle and a slider that are held by a drop

Built in pull request 23 (`src/lens.rs`), in `shojiwm-clock --controls` only. That window is replaced by F32, whose sliders and toggle these are. The look is L38. It was F21 until pull request 21 was merged with it, which has the commands under that number.

- **Toggle:** a click changes it at once and the drop goes over in about 0.6 s. Dragged, the colour follows the drop, and it changes when it is let go, by the side of the middle it is on.
- **Slider:** pressed anywhere, the value goes there at once and the drop glides after it. With marks it only stops at those.
- **Wheel:** a notch is 5%, or one mark. A slider under the pointer keeps the page from scrolling.
- **Clear** while it is held, for 300 ms after a click and 350 ms after a key or the wheel.
- **Focus ring** for the keyboard only. A mouse, a touchpad or a finger never brings it up, and takes it away if it is there.

### F26: timers are picked in Edit

Built in pull request 24, asked for as "make the edit button work like any other button".

![Two picked, and one held](docs/app/2026-12-27-timer-edit-drag.jpg)
![Narrow windows](docs/app/2026-12-27-notes-narrow.jpg)

- **As in Timezones and Alarm:** Delete and Select all drop out of Edit (F12), a click anywhere on a card picks it, and Undo brings back what was deleted for 8 s. Dial, name, colour and buttons rest meanwhile.
- **The mark** is that of the cities, 24, 12 from the corner in place of the dot, and in a low card 18 from the right in place of the buttons. A picked card is in the raised colour.
- **Before:** a round cross of 28 on each card deleted it at once, and Edit was not there without timers.

### F27: timers can be dragged into another order

Built in pull request 24, asked for as "make them grabbable and rearrangable". A card is dragged by any part that does nothing else, also without Edit. It moves as that of a city (how it follows the pointer is replaced by F33): 1.025 times as big, with a shadow 14 down, blurred by 34, at 30%. The card where a time is set stays first. The order is that in `timers.json`. The window can no longer be moved by a card.

### F28: a cross that cancels a new alarm, and words where there are none

Built in pull request 24. The pictures are with L40.

- **Cancel:** the plus in the field turns by 45° in 160 ms once something is typed. Pressing it empties the field and leaves it. Escape does as before.
- **Without alarms** the list says "No alarms yet" and "Type one above, like 15:30 stretch, then press Enter.", and the ring "No alarms yet" and "Press the ring to add one". The list was empty, and the ring said "No alarm is on", which it still does when all are off.

### F29: search that takes in the sections

Built in pull request 25, asked for as "turn it into an icon and put it beside the new tabs on the right, every time you use the search bar it will [take in] the tabs and go on top of them completely".

![Opening, and over the world](docs/app/2026-12-28-search-takes-in.jpg)

- **Opening:** the button grows to the left over the sections, to **404**, and down into the list of F13, on the springs of that. Its right end stays where the button's was. Each name goes as the search gets to it.
- **Over the world** it opens by itself into the bar, without the list. That comes with a click. Closing the world with the x at the left brings the sections back.
- **In a narrow window** the button is 12 left of Edit. It opens over the room up to the globe, and over all of the row where that is less than 300.
- **In Edit** it isn't there. Opening it ends Edit.

### F30: a row that adds an alarm

Built in pull request 25, in place of the field of F28. "New alarm", in the system colour with a plus, is under the last alarm. It adds one at the next full hour, scrolls to it and opens it with the cursor in its name. Pressing the ring adds one there as before. The list without alarms says "No alarms yet" and "Press New alarm to add one."

A time and a name in one line can still be typed as a command (F21): `shojiwm-clock alarm 15:30 stretch`.

### F31: circles in place of the toggles in Edit

Built in pull request 25, asked for as "when you enter edit mode the toggle disappear and a circle for selection appears".

![Edit, and the toggles](docs/app/2026-12-28-alarm-toggles.jpg)

- The toggles of the alarms and of Snooze are those of L38 and F25, 63 x 28, 20 from the right edge of a row. On the way to the ring the drop of an alarm comes out of its toggle in the last 14% of the way.
- In Edit a toggle gets 60% as big and fades in the first 60% of the way, and the circle of 24 that cities and timers have grows in its place. A picked row keeps the card in 26% of the system colour.

### F32: a window that sets up the glass

Built in pull request 25 (`src/glass.rs`), as `shojiwm-clock --glass`. It is 760 x 660 and replaces the window of `--controls` (F25), which only had the toggle and the slider to try.

![The window, with the clock behind it](docs/app/2026-12-28-glass-window.jpg)

- **A sample** at the top has three pieces of the look over soft colours with sharp lines. They can be pressed.
- **Eight buttons** pick the look, and a slider for each value of L44 changes it. All glass on the screen follows while it moves, in every app.
- **Windows show only the wallpaper** is a toggle, for looks that are the background of a window.
- **Save** writes `~/.config/shojiwm/glass.json`, only with what is different from the built-in looks. **Reset this look** brings those back, and Save keeps that too. Closed without Save, all is as before within 4 s.
- What the file says about single apps (`apps`) and about the look that others get in place of Regular (`default`) is left as it is. A file with a mistake is not written over.
- The blur has ten steps: 1.8, 3, 3.8, 6.5, 7.7, 13.3, 15.5, 26.6, 31 and 53.

### F33: a dragged card is right under the pointer

Asked for as "when i try to move the clocks or the timers around its extremely laggy". For the cards of the cities (F7) and of the timers (F27).

- **Before:** the place of a held card was a spring after the pointer, of stiffness 1500 to 700 for a flow of 0 to 100 (1332 at a flow of 21) and damping ratio 0.88. It trailed a steady pointer by 2 x 0.88 / the root of the stiffness, 48 ms at a flow of 21.
- **Now:** it is where the pointer is, in the next frame.
- **As before:** it grows by 1.025 and gets its shadow on that spring, the others make room, and it goes home on a spring when it is let go.
- **What is left:** 49 ms from the start of a frame of the clock to the screen, on the real desktop at 60 Hz, with ShojiWM's glass and without. Part of it is ShojiWM drawing a frame ahead (`COMPOSITOR.rendering.framePacing`, "throughput"). With "low-latency" while the clock is focused, set in the config of ShojiWM and not here, it is 32 ms instead of 39 to 48 (Alarm, two runs each).
- **Frames weren't lost:** 60 a second when dragged on the real desktop (3840 x 2160 at 60 Hz) before the change, with frames of the clock of 1.9 and 2.7 ms for a timer and 6.9 and 9.0 ms for a city (median and 95%). In a test session with a pointer that moves 1000 times a second it is 60 before and after. While all cores were busy with something else, cities fell to 31.

## Speed

Measured with `SHOJIWM_CLOCK_BENCH`, 9 s a section, in a window of 1120 x 800 on a screen of 3840 x 2160 at 60 Hz, scale 1.3, with a Radeon 780M. From the start of a frame until the graphics card is done with it, in ms. There are 16.7 for each.

| | Timezones | Stopwatch, running with 3 laps | Alarm, from the ring to the list and back | Timer, two running |
|---|---|---|---|---|
| Pull request 18, median and 95% | 11.8, 19.6 | 59.3, 75.2 | 499.9, 516.1 | 11.2, 20.6 |
| With AntiWebUI at `07d907a` | 11.7, 18.4 | 9.3, 12.5 | 9.3, 15.9 | 11.6, 19.8 |
| Pull request 19 | **1.8, 4.9** | **3.5, 4.6** | **3.2, 5.1** | **3.3, 6.7** |
| With the see-through ground of L36 | 1.4, 5.0 | 4.8, 5.8 | 4.4, 5.8 | 2.4, 5.1 |
| With L37 | 2.3, 5.5 | 4.7, 5.5 | 4.4, 5.7 | 2.4, 5.1 |
| Graphics card busy, ms a second: pull request 18, 19, L36, and L37 | 160, 24, 34, **39** | 1359, 109, 160, **161** | 1606, 106, 163, **156** | 138, 40, 38, **38** |

Pull request 24 against the beta of 22, on the same day on a screen at 165 Hz, one or two runs of 7 to 8 s each. Median and 95%, and in brackets how long the graphics card was busy, in ms a second. There are 6.1 ms for each frame there.

| | Timezones | Alarm | Timer, two running |
|---|---|---|---|
| Pull request 22 | 3.2 to 4.0, 6.0 to 8.6 (45 to 69) | 4.5, 6.9 (294) | 3.6, 5.6 to 6.0 (72 to 75) |
| Pull request 24 | 4.3 to 5.0, 7.3 to 8.4 (54 to 76) | 4.7, 7.9 (295) | **4.8, 8.0 to 8.3 (121)** |

Then the timers were brought back to what they took in pull request 22, with the same look (28 December 2026). The screen was at 60 Hz that day, so these don't compare with the table above. Two or three runs of 6 to 7 s each, median and in brackets how long the graphics card was busy, in ms a second. They vary a lot from run to run, so the timers were also measured with the frames of 3 s drawn 10 times without a pause, off the screen at 1120 x 800 and scale 1.3: median and 95% in ms, and how much of the window changes in a frame.

| | Timezones | Alarm | Timer, two running | Timer, off the screen | Timer, 9 of them, off the screen |
|---|---|---|---|---|---|
| Pull request 22 | not measured | not measured | 2.4 to 4.5 (24 to 40) | 1.12, 1.16 to 1.22 (520k pixels) | 1.50, 1.61 (674k) |
| Pull request 24, before | 1.7 to 3.7 (33 to 41) | 5.0 to 5.2 (171 to 173) | 3.0 to 4.6 (30 to 37) | 1.52 to 1.56, 1.69 (780k) | 1.74 to 1.79, 1.93 to 2.10 (780k) |
| Pull request 24, after | 1.5 to 3.7 (30 to 47) | 4.9 to 5.1 (169 to 170) | **2.4 to 3.4 (29 to 30)** | **1.17, 1.23 to 1.24 (520k)** | 1.73 to 1.76, 1.91 to 1.94 (674k) |

- **Glass of Edit in the timers:** its box was as wide as the window since F26, so every tick had the top of the window drawn again. It is **INSET + 56 + 30** wide at the right edge now, as in pull request 22, and as wide as the window only while Select all and Delete are out.
- **Edges (L39):** no filter while nothing is out of view. With more timers than fit it is there, and costs about 0.25 of those ms a frame.

The glass of L44 against the clock's own, in a ShojiWM inside a window of 2048 x 1280 at 165 Hz, scale 1, runs of 6 s, on 28 December 2026. Median and 95% of a frame of the clock in ms, and how long the graphics card was busy, in ms a second, for the clock and for ShojiWM.

| | Clock's own glass | Drawn by ShojiWM |
|---|---|---|
| Timezones, scrolling | 3.2, 3.9 (34 and 91) | 3.1, 4.3 (48 and 195) |
| Stopwatch, running | 2.4, 3.0 (55 and 91), 165 frames a second | 2.8, 3.0 (21 and 141), 165 frames a second |
| Timezones, still | none (0 and 92) | none (0 and 137) |

That ShojiWM draws all of its window in every frame. In a real session it only draws what changed, which isn't measured yet.

Pull request 25 with the screen at 165 Hz, one run of 8 s each, median and 95%: Timezones **2.9, 4.9**, Alarm **3.9, 5.3**. Without the rail there is less glass over the cards. The timers were not running in that run, so they aren't compared.

What pull request 19 changed. It looks as before, but for the seconds drop of the city clocks, which can be half a pixel off.

- **Parameters of a shader** are read where they are, which AntiWebUI does since [its pull request 2](https://github.com/roland-mgn/AntiWebUI/pull/2). Every pixel copied all of them before, 4.8 KB for the ring of the alarms.
- **Glass:** whatever changes within what a piece of glass reads has all of that drawn again. So clear glass has one blur of **4** in place of two of 0.7 and 14, the one of 14 is only there while glass is milky, and the boxes of the rail, the split buttons and the Edit of the timers end **30** around the glass. They were 60 around the rail and as wide as the window.
- **Stopwatch:** the running drop is a layer of its own, on a grid of 20, and covers the window only while other drops are on their way. The lamp and the dial move on every **50 ms**, in which the lamp gets about a pixel further.
- **The drop at the icon of the stopwatch** in the rail (F3) moves once a second. It was five times.
- **City clocks:** the seconds drop has a small box, and the hands and the sky stay as they are.
- **Alarms:** without the list only the ring is drawn, and 60 around it.
- All shaders are compiled before the first frame.

## Change log

Newest first.

### 28 December 2026
- Pull request 25, after the first try on the real desktop: a dragged card is right under the pointer (F33).
- Pull request 25, second part: ShojiWM draws the glass (L44) and the window is deep frosted (L45), and `--glass` sets both up (F32). `--controls` is gone.
- Pull request 25, the second beta (`0.2.0-beta.2`), from five more notes on the canvas: L42 and S19 put the names of the sections at the top with a clear drop, F29 has the search take them in, S20 and F30 have a row in place of the field for alarms, F31 has circles in Edit, and L43 makes the buttons of the timer flat. The toggle of L38 is in use.
- Pull request 24, too: running timers draw about as fast as in the first beta again, with the same look. What changed and what it takes is under Speed.
- Pull request 23: L38 and F25 are a toggle and a slider that are held by a drop of water, with a window to try them in. Nothing in the clock uses them yet.

### 27 December 2026
- Pull request 24, from notes on a canvas of the screens: L39 lets lists melt at their edges, L40 puts lines in the list of alarms, L41 pours the colours of a timer out in a line, S18 moves the button of the alarms, and F26 to F28 are picking and dragging timers, and cancelling an alarm.
- Pull request 22, the first beta (`0.2.0-beta.1`): L37 has round numerals, one kind of corner and quicker motion, S17 lets the cards grow with the window, and F24 has presets for the timer.
- Pull request 21, too: L36 has Apple's colours, and frosted glass behind all of the window.
- Pull request 21: what rings opens the island of the clock in the bar, which has a pill for timers and the stopwatch now (F23).
- Pull request 20: commands for timers, the stopwatch and alarms (F21), and a second start brings the open window back (F22).
- Pull request 19: every section draws in a fraction of the time, with the same look. What changed and what it takes is under Speed.
- Pull request 18: the drop of L35 is gone and what rings is a notification (F20). Pomodoro (F5) is dropped, which leaves four sections (S16). `SHOJIWM_CLOCK_BENCH` measures the sections.
- Pull request 17: F2 is the alarm, a ring of the day's sky with a drop of water glass for each (L34), which turns into a list and back (S15). F18 rings alarms and timers with the window closed, as a drop that falls out of the bar (L35), and F19 has the sounds for that.
- Pull request 16: F4 is the timer, with the soft kitchen timer dials of L33 on the flat cards of S14, and F17 gives each one a colour from a list. The buttons of F16 get Apple's green, orange and red, also in the stopwatch.
- Pull request 15: F3 is the stopwatch, with the look of L32 and the layout S13, and F16 is its glass button that splits in two, in green and red. In narrow windows the laps scroll under the glass of the dial and the buttons.

### 26 December 2026
- Pull request 14: L30 makes the bar at the bottom water glass, L31 stops the seconds drop from changing size at every second, and shadows and fine lines no longer flicker. The window drew only what had changed, and drew shadows twice where two changes overlapped. That was in AntiWebUI, so it showed in every app built on it, and is fixed there.
- Pull request 13: L29 makes the scroll edges shorter and softer, with a black gradient and grain, and stops the flicker of L28.
- Pull request 12: L28 lets the cards scroll out in their own scattered light, as in Apple's soft scroll edges, in place of a grey strip at the top and at the bottom.
- Pull request 11: L27 and F15 put the sky over each city behind its clock, with stars at night, and make the clocks discs of water glass in it. The skies are paler in the light theme. The colours are those of three screenshots of the iPhone's clock.
- Pull request 10: L26 and S12 put the droplet rail of S10 in place of the tabs at the top, and search is the bar of F13 again instead of F14.
- Pull request 9: L25 and S8 take the sidebar away and put the sections in the top bar, and F14 makes search a round button. Picked from four sketches, of which S9 to S11 weren't.
- Pull request 8: F11 opens the world view with every clock landing on its city, and closes it with a fade. F12 lets Delete drop out of Edit first and Select all out of Delete. F13 makes the search bar itself open into the list of cities, with pins.
- Pull request 7: L24 joins the selected section of the sidebar with the main section, S7 makes the cards wide and low in narrow windows, F9 lets the parts of Edit come through it without anything getting thicker, and F10 opens and closes the world view like a drop.
- S6 (pull request 6): no names in the bar at the bottom, which is lower and narrower for that.
- S5 (pull request 6): the sections in the sidebar are 36 high and round, and the button that hides it is as it was in S3.
- S4 (pull request 6): the sidebar button is a round piece of glass like the others, and in narrow windows the sidebar is a bar at the bottom that is always there.
- After the first try on the real desktop (pull request 6): L23 takes most of the flow and merging out and brings Apple's corners and edges, S3 brings Apple's sizes, a sidebar that goes away completely and small windows that hold together, and F8 lets the world view cover the whole main section.
- First version of the app (pull request 5): L22 puts each material in its place, S2 replaces S1, and F1, F6 and F7 are built. Asked for on the way: the globe button instead of a plus, two kinds of map, a solid main section with a frosted sidebar and water glass controls only, the world view that opens from its button, a close button in place of a bar at the bottom, and Edit in three parts.
- L19 to L21 replace L16 to L18: three materials instead of one look, first shown with their start values and then tuned (pull request 4).
- L16 to L18 replace L13 to L15: no border, refraction as the layer behind, and an even frost on top across the whole piece (pull request 3).
- L3 (Lens) picked as the direction, with less glow on the borders, a tidier look and more liquid movement without ripples. L13 to L15 added as three refinements (pull request 3). L4 to L12 not picked.
- L8 to L12 added as a second live preview (pull request 3): three more versions of L4, an Apple-style liquid glass, and a liquid ice. All five were asked for.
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

1. Give it the next free ID (after L45, S20, F33).
2. Write the exact values, and add a screenshot under `docs/` when there is something to see.
3. Name the pull request.
4. Mark what it replaces as "replaced by" the new ID. Keep the old entry.
5. Add a line to the change log and update "Where things stand".
