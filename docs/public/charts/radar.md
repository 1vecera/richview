---
title: Radar chart
description: Radar chart for several measures of one or more groups on spokes of one scale.
styles: [scientific]
---

Use a radar chart to compare groups across a handful of measures that share a scale.

```chart
type: radar
title: The superzoom reaches furthest but gives up low light and pocket size
subtitle: Review scores out of 10
data:
  inline:
    - { measure: Zoom, camera: Superzoom, score: 9 }
    - { measure: Low light, camera: Superzoom, score: 4 }
    - { measure: Battery, camera: Superzoom, score: 7 }
    - { measure: Pocket size, camera: Superzoom, score: 2 }
    - { measure: Video, camera: Superzoom, score: 6 }
    - { measure: Zoom, camera: Compact, score: 3 }
    - { measure: Low light, camera: Compact, score: 8 }
    - { measure: Battery, camera: Compact, score: 6 }
    - { measure: Pocket size, camera: Compact, score: 9 }
    - { measure: Video, camera: Compact, score: 7 }
encoding: { x: measure, y: score, color: camera }
axes:
  y: { label: Score, min: 0, max: 10 }
```

## Source

````rmd
```chart
type: radar
title: The superzoom reaches furthest but gives up low light and pocket size
subtitle: Review scores out of 10
data:
  inline:
    - { measure: Zoom, camera: Superzoom, score: 9 }
    - { measure: Low light, camera: Superzoom, score: 4 }
    - { measure: Battery, camera: Superzoom, score: 7 }
    - { measure: Pocket size, camera: Superzoom, score: 2 }
    - { measure: Video, camera: Superzoom, score: 6 }
    - { measure: Zoom, camera: Compact, score: 3 }
    - { measure: Low light, camera: Compact, score: 8 }
    - { measure: Battery, camera: Compact, score: 6 }
    - { measure: Pocket size, camera: Compact, score: 9 }
    - { measure: Video, camera: Compact, score: 7 }
encoding: { x: measure, y: score, color: camera }
axes:
  y: { label: Score, min: 0, max: 10 }
```
````

## Fields that matter

- `type: radar` with `encoding.x` for the axis (spoke) name, `encoding.y` for the value and `encoding.color` for one polygon per group
- At least three axes are needed, and a repeated axis is rejected
- A missing value breaks the polygon at its spoke and is disclosed; it is never joined across
- All spokes share one scale; `axes.y` sets `label`, `format`, `unit`, `min` and `max`, and values outside a fixed scale are drawn at its edge and counted
- `encoding.facet` makes one radar per value; `style.ratio` sets the width to height ratio and `style.facet_scale: free` gives each facet its own scale

## Interactions

- Hover or focus a point to read its value; the pointer picks the nearest point within reach, and a dark outline marks it.
- Click a legend entry to toggle a series when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.
