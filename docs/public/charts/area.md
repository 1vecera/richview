---
title: Area chart
description: Area chart for magnitude over an ordered axis, one band per series, overlaid or stacked.
styles: [scientific]
---

Use an area chart for the magnitude of a total and its parts over an ordered axis; prefer a line chart when comparing categories.

```chart
type: area
title: Solar carried the island's midday load; diesel filled the evening peak
subtitle: Power supplied by source on a clear July day
data:
  inline:
    - { hour: 0, source: Wind, mw: 22 }
    - { hour: 2, source: Wind, mw: 24 }
    - { hour: 4, source: Wind, mw: 23 }
    - { hour: 6, source: Wind, mw: 21 }
    - { hour: 8, source: Wind, mw: 17 }
    - { hour: 10, source: Wind, mw: 13 }
    - { hour: 12, source: Wind, mw: 11 }
    - { hour: 14, source: Wind, mw: 12 }
    - { hour: 16, source: Wind, mw: 14 }
    - { hour: 18, source: Wind, mw: 24 }
    - { hour: 20, source: Wind, mw: 28 }
    - { hour: 22, source: Wind, mw: 28 }
    - { hour: 24, source: Wind, mw: 24 }
    - { hour: 0, source: Solar, mw: 0 }
    - { hour: 2, source: Solar, mw: 0 }
    - { hour: 4, source: Solar, mw: 0 }
    - { hour: 6, source: Solar, mw: 3 }
    - { hour: 8, source: Solar, mw: 18 }
    - { hour: 10, source: Solar, mw: 36 }
    - { hour: 12, source: Solar, mw: 46 }
    - { hour: 14, source: Solar, mw: 42 }
    - { hour: 16, source: Solar, mw: 27 }
    - { hour: 18, source: Solar, mw: 6 }
    - { hour: 20, source: Solar, mw: 0 }
    - { hour: 22, source: Solar, mw: 0 }
    - { hour: 24, source: Solar, mw: 0 }
    - { hour: 0, source: Diesel, mw: 20 }
    - { hour: 2, source: Diesel, mw: 14 }
    - { hour: 4, source: Diesel, mw: 14 }
    - { hour: 6, source: Diesel, mw: 23 }
    - { hour: 8, source: Diesel, mw: 25 }
    - { hour: 10, source: Diesel, mw: 20 }
    - { hour: 12, source: Diesel, mw: 17 }
    - { hour: 14, source: Diesel, mw: 18 }
    - { hour: 16, source: Diesel, mw: 29 }
    - { hour: 18, source: Diesel, mw: 53 }
    - { hour: 20, source: Diesel, mw: 44 }
    - { hour: 22, source: Diesel, mw: 32 }
    - { hour: 24, source: Diesel, mw: 21 }
encoding: { x: hour, y: mw, color: source }
stack: true
annotations:
  - { kind: band, from: { x: 17 }, to: { x: 20 }, text: Evening peak }
axes:
  x: { label: Hour of day }
  y: { label: Power supplied, unit: MW }
```

Stacked bands show the total and what it is made of: the upper edge is the island's demand, each band's thickness is one source, and the shaded band marks the evening peak.

## Source

````rmd
```chart
type: area
title: Solar carried the island's midday load; diesel filled the evening peak
subtitle: Power supplied by source on a clear July day
data:
  inline:
    - { hour: 0, source: Wind, mw: 22 }
    - { hour: 2, source: Wind, mw: 24 }
    - { hour: 4, source: Wind, mw: 23 }
    - { hour: 6, source: Wind, mw: 21 }
    - { hour: 8, source: Wind, mw: 17 }
    - { hour: 10, source: Wind, mw: 13 }
    - { hour: 12, source: Wind, mw: 11 }
    - { hour: 14, source: Wind, mw: 12 }
    - { hour: 16, source: Wind, mw: 14 }
    - { hour: 18, source: Wind, mw: 24 }
    - { hour: 20, source: Wind, mw: 28 }
    - { hour: 22, source: Wind, mw: 28 }
    - { hour: 24, source: Wind, mw: 24 }
    - { hour: 0, source: Solar, mw: 0 }
    - { hour: 2, source: Solar, mw: 0 }
    - { hour: 4, source: Solar, mw: 0 }
    - { hour: 6, source: Solar, mw: 3 }
    - { hour: 8, source: Solar, mw: 18 }
    - { hour: 10, source: Solar, mw: 36 }
    - { hour: 12, source: Solar, mw: 46 }
    - { hour: 14, source: Solar, mw: 42 }
    - { hour: 16, source: Solar, mw: 27 }
    - { hour: 18, source: Solar, mw: 6 }
    - { hour: 20, source: Solar, mw: 0 }
    - { hour: 22, source: Solar, mw: 0 }
    - { hour: 24, source: Solar, mw: 0 }
    - { hour: 0, source: Diesel, mw: 20 }
    - { hour: 2, source: Diesel, mw: 14 }
    - { hour: 4, source: Diesel, mw: 14 }
    - { hour: 6, source: Diesel, mw: 23 }
    - { hour: 8, source: Diesel, mw: 25 }
    - { hour: 10, source: Diesel, mw: 20 }
    - { hour: 12, source: Diesel, mw: 17 }
    - { hour: 14, source: Diesel, mw: 18 }
    - { hour: 16, source: Diesel, mw: 29 }
    - { hour: 18, source: Diesel, mw: 53 }
    - { hour: 20, source: Diesel, mw: 44 }
    - { hour: 22, source: Diesel, mw: 32 }
    - { hour: 24, source: Diesel, mw: 21 }
encoding: { x: hour, y: mw, color: source }
stack: true
annotations:
  - { kind: band, from: { x: 17 }, to: { x: 20 }, text: Evening peak }
axes:
  x: { label: Hour of day }
  y: { label: Power supplied, unit: MW }
```
````

## Fields that matter

- `type: area` with `encoding.x` for the ordered axis and `encoding.y` for the measure
- `encoding.color` splits the area into one band per category; bands overlay from the baseline, and `stack: true` stacks them and adds a total to the readout
- `style.curve` is `monotone` (default), `linear`, `step`, `step_before` or `step_after`
- `style.curve: step_after` holds a value until the next observation
- `axes.y.label`, `format` and `unit` describe the value axis
- `axes.y.min` and `axes.y.max` fix the ends of the value axis
- `highlight` keeps the colour of the bands it names and draws the others in quiet ink
- `annotations` add a rule, a band or a note at a position or a value

Unstacked areas use automatic primary values in complete groups across the shown series: last values first, then first values, then extremes. The total is at most five, or three below 480 px of plot width; if all last values cannot fit, none are drawn. A value stands on the far side of its own line from its fill, on the page or on another band's tint, and never inside its own fill; with no room there it is left out and recorded. Stacked areas keep their part values in readouts and do not add numeric labels. `auto_annotations: false` turns the values off.

## Interactions

- Hover or focus a point to read the values of every band at that position. The dark outline surrounds the filled dot on each band's line, as it does on a line chart. In a stacked chart the band under the pointer keeps its colour, the others fade, and the dot with its outline marks that band's upper edge.
- Click a legend entry to toggle a band.
- Zoom and pan on the ordered axis with brush, wheel, pinch, keys or double-click.
- Open the Table view, Download PNG or CSV, or Expand the chart.

## Compare a season with its normal

Overlaid areas start from the same baseline, so one can be read against the other. The highlight keeps this winter in colour and draws the long-run median in quiet ink behind it, where a text annotation names it.

```chart
type: area
title: The snowpack peaked a month early and was gone by June
subtitle: Snow water equivalent at the pass on the first of each month, water year 2025
data:
  inline:
    - { month: "2024-10", season: Median 2005–2024, mm: 0 }
    - { month: "2024-11", season: Median 2005–2024, mm: 40 }
    - { month: "2024-12", season: Median 2005–2024, mm: 130 }
    - { month: "2025-01", season: Median 2005–2024, mm: 240 }
    - { month: "2025-02", season: Median 2005–2024, mm: 340 }
    - { month: "2025-03", season: Median 2005–2024, mm: 420 }
    - { month: "2025-04", season: Median 2005–2024, mm: 450 }
    - { month: "2025-05", season: Median 2005–2024, mm: 330 }
    - { month: "2025-06", season: Median 2005–2024, mm: 140 }
    - { month: "2025-07", season: Median 2005–2024, mm: 10 }
    - { month: "2025-08", season: Median 2005–2024, mm: 0 }
    - { month: "2025-09", season: Median 2005–2024, mm: 0 }
    - { month: "2024-10", season: Winter 2024–25, mm: 0 }
    - { month: "2024-11", season: Winter 2024–25, mm: 55 }
    - { month: "2024-12", season: Winter 2024–25, mm: 170 }
    - { month: "2025-01", season: Winter 2024–25, mm: 290 }
    - { month: "2025-02", season: Winter 2024–25, mm: 380 }
    - { month: "2025-03", season: Winter 2024–25, mm: 400 }
    - { month: "2025-04", season: Winter 2024–25, mm: 310 }
    - { month: "2025-05", season: Winter 2024–25, mm: 120 }
    - { month: "2025-06", season: Winter 2024–25, mm: 0 }
    - { month: "2025-07", season: Winter 2024–25, mm: 0 }
    - { month: "2025-08", season: Winter 2024–25, mm: 0 }
    - { month: "2025-09", season: Winter 2024–25, mm: 0 }
encoding: { x: month, y: mm, color: season }
highlight: { by: season, include: [Winter 2024–25] }
annotations:
  - { kind: line, at: { x: "2025-04" }, text: Heat wave }
  - { kind: text, at: { x: "2025-06", y: 140 }, text: Median }
axes: { y: { label: Snow water equivalent, unit: mm } }
```

*Source: illustrative snow survey at a mountain pass.*
