---
title: Vector chart
description: Vector chart for the direction and strength of a measure at many positions, drawn as arrows.
styles: [scientific]
---

Use a vector chart for a field that has a direction as well as a size, such as wind, currents or the gradient of a surface.

```chart
type: vector
title: The wind circles the low and blows hardest on its eastern side
subtitle: Wind on a 50 km grid around a low-pressure centre; direction in degrees counter-clockwise from east
data:
  inline:
    - { east: 0, north: 0, direction: 322, speed: 15 }
    - { east: 50, north: 0, direction: 333, speed: 18 }
    - { east: 100, north: 0, direction: 351, speed: 19 }
    - { east: 150, north: 0, direction: 18, speed: 20 }
    - { east: 200, north: 0, direction: 45, speed: 25 }
    - { east: 250, north: 0, direction: 63, speed: 22 }
    - { east: 300, north: 0, direction: 74, speed: 19 }
    - { east: 0, north: 50, direction: 306, speed: 16 }
    - { east: 50, north: 50, direction: 315, speed: 19 }
    - { east: 100, north: 50, direction: 333, speed: 19 }
    - { east: 150, north: 50, direction: 18, speed: 17 }
    - { east: 200, north: 50, direction: 63, speed: 25 }
    - { east: 250, north: 50, direction: 81, speed: 25 }
    - { east: 300, north: 50, direction: 90, speed: 21 }
    - { east: 0, north: 100, direction: 288, speed: 17 }
    - { east: 50, north: 100, direction: 288, speed: 20 }
    - { east: 100, north: 100, direction: 288, speed: 17 }
    - { east: 200, north: 100, direction: 108, speed: 22 }
    - { east: 250, north: 100, direction: 108, speed: 25 }
    - { east: 300, north: 100, direction: 108, speed: 22 }
    - { east: 0, north: 150, direction: 270, speed: 16 }
    - { east: 50, north: 150, direction: 261, speed: 19 }
    - { east: 100, north: 150, direction: 243, speed: 19 }
    - { east: 150, north: 150, direction: 198, speed: 17 }
    - { east: 200, north: 150, direction: 153, speed: 25 }
    - { east: 250, north: 150, direction: 135, speed: 25 }
    - { east: 300, north: 150, direction: 126, speed: 21 }
    - { east: 0, north: 200, direction: 254, speed: 15 }
    - { east: 50, north: 200, direction: 243, speed: 18 }
    - { east: 100, north: 200, direction: 225, speed: 19 }
    - { east: 150, north: 200, direction: 198, speed: 20 }
    - { east: 200, north: 200, direction: 171, speed: 25 }
    - { east: 250, north: 200, direction: 153, speed: 22 }
    - { east: 300, north: 200, direction: 142, speed: 19 }
encoding: { x: east, y: north, angle: direction, size: speed }
axes:
  x: { label: East (km) }
  y: { label: North (km) }
  color: { label: Wind speed (m/s) }
```

## Source

````rmd
```chart
type: vector
title: The wind circles the low and blows hardest on its eastern side
subtitle: Wind on a 50 km grid around a low-pressure centre; direction in degrees counter-clockwise from east
data:
  inline:
    - { east: 0, north: 0, direction: 322, speed: 15 }
    - { east: 50, north: 0, direction: 333, speed: 18 }
    - { east: 100, north: 0, direction: 351, speed: 19 }
    - { east: 150, north: 0, direction: 18, speed: 20 }
    - { east: 200, north: 0, direction: 45, speed: 25 }
    - { east: 250, north: 0, direction: 63, speed: 22 }
    - { east: 300, north: 0, direction: 74, speed: 19 }
    - { east: 0, north: 50, direction: 306, speed: 16 }
    - { east: 50, north: 50, direction: 315, speed: 19 }
    - { east: 100, north: 50, direction: 333, speed: 19 }
    - { east: 150, north: 50, direction: 18, speed: 17 }
    - { east: 200, north: 50, direction: 63, speed: 25 }
    - { east: 250, north: 50, direction: 81, speed: 25 }
    - { east: 300, north: 50, direction: 90, speed: 21 }
    - { east: 0, north: 100, direction: 288, speed: 17 }
    - { east: 50, north: 100, direction: 288, speed: 20 }
    - { east: 100, north: 100, direction: 288, speed: 17 }
    - { east: 200, north: 100, direction: 108, speed: 22 }
    - { east: 250, north: 100, direction: 108, speed: 25 }
    - { east: 300, north: 100, direction: 108, speed: 22 }
    - { east: 0, north: 150, direction: 270, speed: 16 }
    - { east: 50, north: 150, direction: 261, speed: 19 }
    - { east: 100, north: 150, direction: 243, speed: 19 }
    - { east: 150, north: 150, direction: 198, speed: 17 }
    - { east: 200, north: 150, direction: 153, speed: 25 }
    - { east: 250, north: 150, direction: 135, speed: 25 }
    - { east: 300, north: 150, direction: 126, speed: 21 }
    - { east: 0, north: 200, direction: 254, speed: 15 }
    - { east: 50, north: 200, direction: 243, speed: 18 }
    - { east: 100, north: 200, direction: 225, speed: 19 }
    - { east: 150, north: 200, direction: 198, speed: 20 }
    - { east: 200, north: 200, direction: 171, speed: 25 }
    - { east: 250, north: 200, direction: 153, speed: 22 }
    - { east: 300, north: 200, direction: 142, speed: 19 }
encoding: { x: east, y: north, angle: direction, size: speed }
axes:
  x: { label: East (km) }
  y: { label: North (km) }
  color: { label: Wind speed (m/s) }
```
````

## Fields that matter

- `type: vector` with `encoding.x` and `encoding.y` for the position and `encoding.angle` for the direction in degrees counter-clockwise from east, so 0 points right and 90 points up
- `encoding.size` is optional: with it an arrow is as long as its value is large against the largest value and is coloured along the style's ramp, with a key under the chart, and `axes.color` names and formats it; without it every arrow has the same length and colour
- Arrows are centred on their position, are never longer than the spacing of the positions allows, and the axes leave room for every arrow; an arrow of zero length is a dot
- A row without an x, a y, an angle or, when `size` is given, a value of zero or more is left out and reported; a panel takes at most 1,500 arrows, and above that the chart is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count
- Nothing is computed: every number in a readout is the author's
- `encoding.facet` makes one field per value on shared axes and one scale for the arrows

## Interactions

- Hover or focus an arrow to read its position, direction and value. A dark outline marks the arrow.
- Zoom a rectangle of the field with a drag, or either axis alone with a drag along it; Ctrl or ⌘ with the wheel zooms around the pointer, Shift-drag pans, and double-click, Escape or Reset zoom returns. Arrows outside the window are not drawn.
- Open the Table view, Download PNG or CSV, or Expand the chart.
