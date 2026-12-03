---
title: Scatter plot
description: Scatter plot for the relationship between two continuous variables.
styles: [scientific]
---

Use a scatter plot to show how two continuous variables relate, optionally split by a category.

```chart
type: scatter
title: Higher farms scored better, with one frost-hit exception
subtitle: Coffee lots at the 2025 regional auction
data:
  inline:
    - { farm: La Esperanza, process: Natural, altitude: 1720, score: 90.5, bags: 22 }
    - { farm: Las Nubes, process: Natural, altitude: 1900, score: 89.0, bags: 30 }
    - { farm: San Isidro, process: Natural, altitude: 1560, score: 87.5, bags: 75 }
    - { farm: El Roble, process: Natural, altitude: 1420, score: 86.0, bags: 95 }
    - { farm: La Palma, process: Natural, altitude: 1250, score: 84.5, bags: 150 }
    - { farm: Finca Alba, process: Washed, altitude: 1980, score: 89.5, bags: 38 }
    - { farm: El Mirador, process: Washed, altitude: 1850, score: 88.0, bags: 64 }
    - { farm: Santa Rita, process: Washed, altitude: 1640, score: 86.5, bags: 120 }
    - { farm: Los Pinos, process: Washed, altitude: 1510, score: 85.0, bags: 180 }
    - { farm: Buena Vista, process: Washed, altitude: 1380, score: 83.5, bags: 240 }
    - { farm: Valle Bajo, process: Washed, altitude: 1180, score: 82.5, bags: 210 }
    - { farm: Monte Verde, process: Honey, altitude: 1790, score: 87.0, bags: 55 }
    - { farm: Río Claro, process: Honey, altitude: 1600, score: 85.5, bags: 110 }
    - { farm: Tres Cruces, process: Honey, altitude: 1340, score: 83.0, bags: 160 }
    - { farm: Cerro Azul, process: Honey, altitude: 2040, score: 84.0, bags: 18 }
encoding: { x: altitude, y: score, color: process, size: bags, label: farm }
highlight: { by: farm, include: [La Esperanza] }
annotations:
  - { kind: point, at: { x: 2040, y: 84.0 }, text: Frost damage }
axes:
  x: { label: Altitude (m) }
  y: { label: Cupping score, min: 82, max: 92 }
```

Bubble area shows the size of each lot, colour its processing, the highlight names the top score, and a note explains the one farm that breaks the pattern.

## Source

````rmd
```chart
type: scatter
title: Higher farms scored better, with one frost-hit exception
subtitle: Coffee lots at the 2025 regional auction
data:
  inline:
    - { farm: La Esperanza, process: Natural, altitude: 1720, score: 90.5, bags: 22 }
    - { farm: Las Nubes, process: Natural, altitude: 1900, score: 89.0, bags: 30 }
    - { farm: San Isidro, process: Natural, altitude: 1560, score: 87.5, bags: 75 }
    - { farm: El Roble, process: Natural, altitude: 1420, score: 86.0, bags: 95 }
    - { farm: La Palma, process: Natural, altitude: 1250, score: 84.5, bags: 150 }
    - { farm: Finca Alba, process: Washed, altitude: 1980, score: 89.5, bags: 38 }
    - { farm: El Mirador, process: Washed, altitude: 1850, score: 88.0, bags: 64 }
    - { farm: Santa Rita, process: Washed, altitude: 1640, score: 86.5, bags: 120 }
    - { farm: Los Pinos, process: Washed, altitude: 1510, score: 85.0, bags: 180 }
    - { farm: Buena Vista, process: Washed, altitude: 1380, score: 83.5, bags: 240 }
    - { farm: Valle Bajo, process: Washed, altitude: 1180, score: 82.5, bags: 210 }
    - { farm: Monte Verde, process: Honey, altitude: 1790, score: 87.0, bags: 55 }
    - { farm: Río Claro, process: Honey, altitude: 1600, score: 85.5, bags: 110 }
    - { farm: Tres Cruces, process: Honey, altitude: 1340, score: 83.0, bags: 160 }
    - { farm: Cerro Azul, process: Honey, altitude: 2040, score: 84.0, bags: 18 }
encoding: { x: altitude, y: score, color: process, size: bags, label: farm }
highlight: { by: farm, include: [La Esperanza] }
annotations:
  - { kind: point, at: { x: 2040, y: 84.0 }, text: Frost damage }
axes:
  x: { label: Altitude (m) }
  y: { label: Cupping score, min: 82, max: 92 }
```
````

## Fields that matter

- `type: scatter` with `encoding.x` and `encoding.y` as the two numeric fields
- `encoding.color` adds a categorical dimension
- `encoding.size` makes bubble area proportional to a nonnegative value
- `encoding.label` names points; top-level `highlight` prioritizes values of `highlight.by` through `include` and optional `priority`
- `auto_annotations: false` names only the `highlight` points instead of the automatic few
- `axes.x` and `axes.y` set `label`, `format` and `unit`
- `style.ratio` defaults to 4:3 for scatter

## Interactions

- Point at a mark to read its values. A small point grows by 60%, or by 25% when a field sets its size. The dark outline follows its new size across an axis, within the same 8 px allowance as the point. Use the arrow keys to select a mark and see the same outline and readout.
- Click a legend entry to toggle a group when the chart has several.
- Zoom and pan on both axes: drag a rectangle, use Ctrl or ⌘ with the wheel or a pinch, press + and −, and Shift-drag to pan; double-click, Escape or Reset zoom returns to the full range. [Zoom on both axes](#zoom-on-both-axes) has a chart to try it on.
- Every observation stays in the readouts and the Table view even when its label is hidden.
- Download PNG or CSV, or Expand the chart.

## Mark exceptional runs

Compare load-test runs before and after caching checkout responses. Highlight the cold-cache outlier and the fastest run, and annotate the run where retries began.

```chart
type: scatter
title: Caching raised checkout throughput at lower latency
data:
  inline:
    - { run: A1, cache: Before, rps: 820, latency: 116 }
    - { run: A2, cache: Before, rps: 930, latency: 135 }
    - { run: A3, cache: Before, rps: 1020, latency: 149 }
    - { run: A4, cache: Before, rps: 1140, latency: 169 }
    - { run: A5, cache: Before, rps: 1230, latency: 175 }
    - { run: A6, cache: Before, rps: 1360, latency: 211 }
    - { run: A7, cache: Before, rps: 1440, latency: 226 }
    - { run: A8, cache: Before, rps: 1530, latency: 241 }
    - { run: B1, cache: After, rps: 1040, latency: 94 }
    - { run: B2, cache: After, rps: 1230, latency: 102 }
    - { run: B3, cache: After, rps: 1450, latency: 115 }
    - { run: B4, cache: After, rps: 1640, latency: 121 }
    - { run: B5, cache: After, rps: 1780, latency: 133 }
    - { run: B6, cache: After, rps: 1930, latency: 141 }
    - { run: B7, cache: After, rps: 2060, latency: 155 }
    - { run: Peak throughput, cache: After, rps: 2220, latency: 174 }
    - { run: Cold cache, cache: After, rps: 1270, latency: 265 }
encoding: { x: rps, y: latency, color: cache, label: run }
highlight: { by: run, include: [Cold cache, Peak throughput], mute: false }
auto_annotations: false
annotations:
  - { kind: point, at: { x: 1360, y: 211 }, text: Retries began }
axes:
  x: { label: Requests per second }
  y: { label: p95 latency (ms), min: 75, max: 300 }
```

*Source: illustrative checkout load-test log.*

## Zoom on both axes

Drag a rectangle across the chart below to zoom into it. Its ticks, gridlines and labels follow the window, so zooming into the crowded middle shows finer steps on both axes.

```chart
type: scatter
title: Hybrids use about half the fuel of petrol cars at the same engine power
subtitle: Fuel use and engine power of 96 cars
data:
  inline:
    - {fuel: Petrol, power_kw: 92, l_100km: 7.4}
    - {fuel: Petrol, power_kw: 100, l_100km: 8.6}
    - {fuel: Petrol, power_kw: 128, l_100km: 9.2}
    - {fuel: Petrol, power_kw: 93, l_100km: 7.6}
    - {fuel: Petrol, power_kw: 81, l_100km: 6.9}
    - {fuel: Petrol, power_kw: 56, l_100km: 5.7}
    - {fuel: Petrol, power_kw: 114, l_100km: 8.4}
    - {fuel: Petrol, power_kw: 114, l_100km: 7.8}
    - {fuel: Petrol, power_kw: 97, l_100km: 7.9}
    - {fuel: Petrol, power_kw: 106, l_100km: 8.1}
    - {fuel: Petrol, power_kw: 112, l_100km: 8.8}
    - {fuel: Petrol, power_kw: 121, l_100km: 7.8}
    - {fuel: Petrol, power_kw: 65, l_100km: 7.4}
    - {fuel: Petrol, power_kw: 149, l_100km: 9.9}
    - {fuel: Petrol, power_kw: 85, l_100km: 8.0}
    - {fuel: Petrol, power_kw: 97, l_100km: 8.0}
    - {fuel: Petrol, power_kw: 122, l_100km: 8.8}
    - {fuel: Petrol, power_kw: 54, l_100km: 6.1}
    - {fuel: Petrol, power_kw: 106, l_100km: 7.8}
    - {fuel: Petrol, power_kw: 100, l_100km: 7.8}
    - {fuel: Petrol, power_kw: 104, l_100km: 7.9}
    - {fuel: Petrol, power_kw: 112, l_100km: 8.2}
    - {fuel: Petrol, power_kw: 68, l_100km: 7.1}
    - {fuel: Petrol, power_kw: 100, l_100km: 8.1}
    - {fuel: Petrol, power_kw: 59, l_100km: 6.4}
    - {fuel: Petrol, power_kw: 114, l_100km: 8.6}
    - {fuel: Petrol, power_kw: 66, l_100km: 7.4}
    - {fuel: Petrol, power_kw: 102, l_100km: 8.1}
    - {fuel: Petrol, power_kw: 82, l_100km: 7.3}
    - {fuel: Petrol, power_kw: 103, l_100km: 7.1}
    - {fuel: Petrol, power_kw: 84, l_100km: 6.9}
    - {fuel: Petrol, power_kw: 102, l_100km: 8.1}
    - {fuel: Petrol, power_kw: 93, l_100km: 7.9}
    - {fuel: Petrol, power_kw: 129, l_100km: 9.8}
    - {fuel: Diesel, power_kw: 77, l_100km: 6.5}
    - {fuel: Diesel, power_kw: 115, l_100km: 6.1}
    - {fuel: Diesel, power_kw: 149, l_100km: 7.4}
    - {fuel: Diesel, power_kw: 94, l_100km: 6.6}
    - {fuel: Diesel, power_kw: 106, l_100km: 6.6}
    - {fuel: Diesel, power_kw: 147, l_100km: 7.8}
    - {fuel: Diesel, power_kw: 45, l_100km: 4.8}
    - {fuel: Diesel, power_kw: 74, l_100km: 5.2}
    - {fuel: Diesel, power_kw: 75, l_100km: 5.8}
    - {fuel: Diesel, power_kw: 115, l_100km: 6.7}
    - {fuel: Diesel, power_kw: 141, l_100km: 7.6}
    - {fuel: Diesel, power_kw: 104, l_100km: 6.9}
    - {fuel: Diesel, power_kw: 128, l_100km: 7.3}
    - {fuel: Diesel, power_kw: 143, l_100km: 7.9}
    - {fuel: Diesel, power_kw: 118, l_100km: 6.9}
    - {fuel: Diesel, power_kw: 100, l_100km: 6.0}
    - {fuel: Diesel, power_kw: 178, l_100km: 8.6}
    - {fuel: Diesel, power_kw: 46, l_100km: 5.0}
    - {fuel: Diesel, power_kw: 91, l_100km: 5.8}
    - {fuel: Diesel, power_kw: 102, l_100km: 6.6}
    - {fuel: Diesel, power_kw: 141, l_100km: 7.4}
    - {fuel: Diesel, power_kw: 107, l_100km: 6.8}
    - {fuel: Diesel, power_kw: 46, l_100km: 4.3}
    - {fuel: Diesel, power_kw: 71, l_100km: 6.0}
    - {fuel: Diesel, power_kw: 102, l_100km: 6.0}
    - {fuel: Diesel, power_kw: 86, l_100km: 5.5}
    - {fuel: Diesel, power_kw: 120, l_100km: 6.9}
    - {fuel: Diesel, power_kw: 125, l_100km: 7.3}
    - {fuel: Diesel, power_kw: 133, l_100km: 7.4}
    - {fuel: Diesel, power_kw: 94, l_100km: 6.3}
    - {fuel: Diesel, power_kw: 109, l_100km: 6.6}
    - {fuel: Diesel, power_kw: 150, l_100km: 7.4}
    - {fuel: Diesel, power_kw: 127, l_100km: 7.3}
    - {fuel: Diesel, power_kw: 113, l_100km: 6.5}
    - {fuel: Hybrid, power_kw: 98, l_100km: 4.1}
    - {fuel: Hybrid, power_kw: 78, l_100km: 3.6}
    - {fuel: Hybrid, power_kw: 67, l_100km: 3.7}
    - {fuel: Hybrid, power_kw: 147, l_100km: 4.3}
    - {fuel: Hybrid, power_kw: 118, l_100km: 4.5}
    - {fuel: Hybrid, power_kw: 120, l_100km: 4.8}
    - {fuel: Hybrid, power_kw: 101, l_100km: 4.4}
    - {fuel: Hybrid, power_kw: 101, l_100km: 4.2}
    - {fuel: Hybrid, power_kw: 97, l_100km: 4.4}
    - {fuel: Hybrid, power_kw: 65, l_100km: 3.7}
    - {fuel: Hybrid, power_kw: 95, l_100km: 3.8}
    - {fuel: Hybrid, power_kw: 97, l_100km: 4.8}
    - {fuel: Hybrid, power_kw: 94, l_100km: 4.6}
    - {fuel: Hybrid, power_kw: 121, l_100km: 4.3}
    - {fuel: Hybrid, power_kw: 92, l_100km: 4.1}
    - {fuel: Hybrid, power_kw: 95, l_100km: 5.0}
    - {fuel: Hybrid, power_kw: 104, l_100km: 4.3}
    - {fuel: Hybrid, power_kw: 86, l_100km: 3.9}
    - {fuel: Hybrid, power_kw: 87, l_100km: 3.9}
    - {fuel: Hybrid, power_kw: 101, l_100km: 4.5}
    - {fuel: Hybrid, power_kw: 92, l_100km: 3.6}
    - {fuel: Hybrid, power_kw: 126, l_100km: 4.6}
    - {fuel: Hybrid, power_kw: 100, l_100km: 3.8}
    - {fuel: Hybrid, power_kw: 100, l_100km: 4.2}
    - {fuel: Hybrid, power_kw: 106, l_100km: 4.2}
    - {fuel: Hybrid, power_kw: 104, l_100km: 4.2}
    - {fuel: Hybrid, power_kw: 154, l_100km: 4.1}
    - {fuel: Hybrid, power_kw: 101, l_100km: 3.4}
encoding: {x: power_kw, y: l_100km, color: fuel}
axes:
  x: {label: Engine power (kW)}
  y: {label: Fuel use (L/100 km)}
```

*Source: illustrative figures for 96 cars.*

- **Drag a rectangle** to zoom to it. A drag along one axis, within a few pixels of level or upright, zooms that axis alone and keeps the other window.
- **Wheel and pinch.** Hold Ctrl or ⌘ and turn the wheel to zoom around the pointer on both axes; a plain wheel still scrolls the page. On a phone, pinch and drag in the expanded view, where the page does not scroll under the chart.
- **Pan.** Shift-drag moves the window along both axes; in the expanded view on a phone, one finger does.
- **Keys.** With the chart focused, + and − zoom around the middle of the plot, and Escape returns to the full range, a selection first.
- **Reset.** Double-click, press Escape or choose Reset zoom.
- Only the points inside the window are drawn and read, in the hover readout, with the arrow keys and in the labels. The Table and CSV always hold every row.
- A zoom stops where one step of the data's position grid spans about two pixels, on each axis, so the chart never shows more digits than the author chose.
- Facets that set `style.facet_scale: free` have a value scale for each panel and zoom along x only.
