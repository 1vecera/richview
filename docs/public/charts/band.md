---
title: Band chart
description: Band chart for a range between two bounds over time or a number, with an optional centre line.
styles: [scientific]
---

Use a band chart to show a range, such as a low and a high, along a time or numeric x axis.

```chart
type: band
title: The river could pass its flood stage this weekend
subtitle: Forecast river level at the town bridge; the line is the median forecast
data:
  inline:
    - { day: 2025-04-07, low: 2.0, high: 2.2, level: 2.1 }
    - { day: 2025-04-08, low: 2.1, high: 2.5, level: 2.3 }
    - { day: 2025-04-09, low: 2.5, high: 3.0, level: 2.7 }
    - { day: 2025-04-10, low: 2.9, high: 3.6, level: 3.2 }
    - { day: 2025-04-11, low: 3.2, high: 4.1, level: 3.6 }
    - { day: 2025-04-12, low: 3.3, high: 4.4, level: 3.8 }
    - { day: 2025-04-13, low: 3.1, high: 4.4, level: 3.7 }
    - { day: 2025-04-14, low: 2.7, high: 4.2, level: 3.4 }
    - { day: 2025-04-15, low: 2.2, high: 4.0, level: 3.0 }
    - { day: 2025-04-16, low: 1.9, high: 3.8, level: 2.7 }
encoding: { x: day, lower: low, upper: high, y: level }
annotations:
  - { kind: line, at: { y: 4.2 }, text: Flood stage }
axes:
  y: { label: River level, unit: m }
```

## Source

````rmd
```chart
type: band
title: The river could pass its flood stage this weekend
subtitle: Forecast river level at the town bridge; the line is the median forecast
data:
  inline:
    - { day: 2025-04-07, low: 2.0, high: 2.2, level: 2.1 }
    - { day: 2025-04-08, low: 2.1, high: 2.5, level: 2.3 }
    - { day: 2025-04-09, low: 2.5, high: 3.0, level: 2.7 }
    - { day: 2025-04-10, low: 2.9, high: 3.6, level: 3.2 }
    - { day: 2025-04-11, low: 3.2, high: 4.1, level: 3.6 }
    - { day: 2025-04-12, low: 3.3, high: 4.4, level: 3.8 }
    - { day: 2025-04-13, low: 3.1, high: 4.4, level: 3.7 }
    - { day: 2025-04-14, low: 2.7, high: 4.2, level: 3.4 }
    - { day: 2025-04-15, low: 2.2, high: 4.0, level: 3.0 }
    - { day: 2025-04-16, low: 1.9, high: 3.8, level: 2.7 }
encoding: { x: day, lower: low, upper: high, y: level }
annotations:
  - { kind: line, at: { y: 4.2 }, text: Flood stage }
axes:
  y: { label: River level, unit: m }
```
````

## Fields that matter

- `type: band` with `encoding.x` for a date or a number
- `encoding.lower` and `encoding.upper` are the bounds; a lower bound above its upper bound is rejected
- `encoding.y` adds an optional centre line, such as a mean; RichView draws the bounds it is given and infers none
- `encoding.color` draws one band per group
- `axes.x` and `axes.y` set `label`, `format` and `unit`; `axes.y.min` / `axes.y.max` fix the value axis
- `annotations` add a rule at a value or a date, or shade a range, such as a threshold the forecast may cross

## Interactions

- Hover or focus the chart to read the bounds at the nearest x value; the crosshair snaps to the nearest observation, and the dark outline surrounds the filled dot on each band's centre line, as it does on a line chart.
- Click a legend entry to toggle a series when the chart has several.
- Zoom and pan on the x axis with brush, wheel, pinch, keys or double-click; Escape or reset returns to the full range.
- Open the Table view, Download PNG or CSV, or Expand the chart.
