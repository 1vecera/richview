---
title: Line chart
description: Line chart for time series and ordered comparisons, with one series per category.
styles: [scientific]
---

Use a line chart for a time series or any ordered x axis where the shape of change matters.

```chart
type: line
title: Monthly company mentions
data:
  inline:
    - { month: "2026-04", company: Fieldwork, mentions: 1120 }
    - { month: "2026-05", company: Fieldwork, mentions: 1340 }
    - { month: "2026-06", company: Fieldwork, mentions: 1580 }
    - { month: "2026-04", company: Northstar, mentions: 2210 }
    - { month: "2026-05", company: Northstar, mentions: 2180 }
    - { month: "2026-06", company: Northstar, mentions: 2060 }
encoding: { x: month, y: mentions, color: company }
```

## Source

````rmd
```chart
type: line
title: Monthly company mentions
data:
  inline:
    - { month: "2026-04", company: Fieldwork, mentions: 1120 }
    - { month: "2026-05", company: Fieldwork, mentions: 1340 }
    - { month: "2026-06", company: Fieldwork, mentions: 1580 }
    - { month: "2026-04", company: Northstar, mentions: 2210 }
    - { month: "2026-05", company: Northstar, mentions: 2180 }
    - { month: "2026-06", company: Northstar, mentions: 2060 }
encoding: { x: month, y: mentions, color: company }
```
````

## Fields that matter

- `type: line` with `encoding.x` for the ordered axis and `encoding.y` for the measure
- `encoding.color` splits one series per category
- For measures in different units, use a [combo chart](https://richview.ai/docs/charts/combo) with a second value axis
- `axes.x` and `axes.y` set `label`, `format`, `unit`, and `axes.y.min` / `axes.y.max` fix the value axis
- `style.curve` is `monotone` (default), `linear`, `step`, `step_before` or `step_after`
- `style.curve: step_after` holds a value until the next observation
- `style.ratio` sets the width to height ratio (16:9 by default)

Primary values appear automatically in complete groups across the shown series: last values first, then first values, then extremes. The total is at most five, or three below 480 px of plot width. If all last-value labels cannot fit clearly, none are drawn. Series names remain separate. `auto_annotations: false` turns the values off and keeps the series names.

## Interactions

- Point at the line to read the nearest observation. A ring surrounds each filled dot at that position, including where the dot crosses an axis. Use the arrow keys to select a mark and see the same ring and readout.
- Click a legend entry to target or toggle a series when the chart has several.
- Zoom and pan on the time axis with brush, wheel, pinch, keys or double-click; Escape or reset returns to the full range.
- Open the Table view, Download PNG or CSV, or Expand the chart.

## Hold a value until it changes

A step line shows staffing levels that stay in effect until the next change. The annotation marks when the second night crew joined.

```chart
type: line
title: Night-shift capacity doubled on Thursday
style: { curve: step_after }
data:
  inline:
    - { day: "2026-05-11", shift: Day, workers: 6 }
    - { day: "2026-05-12", shift: Day, workers: 6 }
    - { day: "2026-05-13", shift: Day, workers: 7 }
    - { day: "2026-05-14", shift: Day, workers: 7 }
    - { day: "2026-05-15", shift: Day, workers: 6 }
    - { day: "2026-05-16", shift: Day, workers: 6 }
    - { day: "2026-05-11", shift: Night, workers: 2 }
    - { day: "2026-05-12", shift: Night, workers: 2 }
    - { day: "2026-05-13", shift: Night, workers: 2 }
    - { day: "2026-05-14", shift: Night, workers: 4 }
    - { day: "2026-05-15", shift: Night, workers: 4 }
    - { day: "2026-05-16", shift: Night, workers: 4 }
encoding: { x: day, y: workers, color: shift }
highlight: { by: shift, include: [Night] }
axes: { y: { label: Staff on shift, min: 0, max: 8 } }
annotations:
  - { kind: line, at: { x: "2026-05-14" }, text: Second night crew }
```

*Source: illustrative support staffing roster.*
