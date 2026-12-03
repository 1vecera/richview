---
title: Empirical distribution chart
description: Empirical distribution chart for the exact share of a sample at or below each value.
styles: [scientific]
---

Use an empirical distribution chart (ECDF) to read what share of a sample falls at or below any value, with nothing smoothed.

```chart
type: ecdf
title: Four in five member trips end within 15 minutes; most visitor trips run longer
subtitle: Bike-share trip lengths on one Saturday
data:
  inline:
    - { rider: Member, minutes: 3 }
    - { rider: Member, minutes: 4 }
    - { rider: Member, minutes: 5 }
    - { rider: Member, minutes: 6 }
    - { rider: Member, minutes: 8 }
    - { rider: Member, minutes: 9 }
    - { rider: Member, minutes: 10 }
    - { rider: Member, minutes: 10 }
    - { rider: Member, minutes: 11 }
    - { rider: Member, minutes: 12 }
    - { rider: Member, minutes: 13 }
    - { rider: Member, minutes: 13 }
    - { rider: Member, minutes: 14 }
    - { rider: Member, minutes: 16 }
    - { rider: Member, minutes: 17 }
    - { rider: Member, minutes: 21 }
    - { rider: Visitor, minutes: 12 }
    - { rider: Visitor, minutes: 12 }
    - { rider: Visitor, minutes: 17 }
    - { rider: Visitor, minutes: 17 }
    - { rider: Visitor, minutes: 20 }
    - { rider: Visitor, minutes: 21 }
    - { rider: Visitor, minutes: 22 }
    - { rider: Visitor, minutes: 24 }
    - { rider: Visitor, minutes: 28 }
    - { rider: Visitor, minutes: 29 }
    - { rider: Visitor, minutes: 32 }
    - { rider: Visitor, minutes: 35 }
    - { rider: Visitor, minutes: 36 }
    - { rider: Visitor, minutes: 41 }
    - { rider: Visitor, minutes: 51 }
    - { rider: Visitor, minutes: 66 }
encoding: { x: minutes, color: rider }
annotations:
  - { kind: line, at: { x: 15 }, text: 15 min }
axes:
  x: { label: Trip length (minutes) }
```

## Source

````rmd
```chart
type: ecdf
title: Four in five member trips end within 15 minutes; most visitor trips run longer
subtitle: Bike-share trip lengths on one Saturday
data:
  inline:
    - { rider: Member, minutes: 3 }
    - { rider: Member, minutes: 4 }
    - { rider: Member, minutes: 5 }
    - { rider: Member, minutes: 6 }
    - { rider: Member, minutes: 8 }
    - { rider: Member, minutes: 9 }
    - { rider: Member, minutes: 10 }
    - { rider: Member, minutes: 10 }
    - { rider: Member, minutes: 11 }
    - { rider: Member, minutes: 12 }
    - { rider: Member, minutes: 13 }
    - { rider: Member, minutes: 13 }
    - { rider: Member, minutes: 14 }
    - { rider: Member, minutes: 16 }
    - { rider: Member, minutes: 17 }
    - { rider: Member, minutes: 21 }
    - { rider: Visitor, minutes: 12 }
    - { rider: Visitor, minutes: 12 }
    - { rider: Visitor, minutes: 17 }
    - { rider: Visitor, minutes: 17 }
    - { rider: Visitor, minutes: 20 }
    - { rider: Visitor, minutes: 21 }
    - { rider: Visitor, minutes: 22 }
    - { rider: Visitor, minutes: 24 }
    - { rider: Visitor, minutes: 28 }
    - { rider: Visitor, minutes: 29 }
    - { rider: Visitor, minutes: 32 }
    - { rider: Visitor, minutes: 35 }
    - { rider: Visitor, minutes: 36 }
    - { rider: Visitor, minutes: 41 }
    - { rider: Visitor, minutes: 51 }
    - { rider: Visitor, minutes: 66 }
encoding: { x: minutes, color: rider }
annotations:
  - { kind: line, at: { x: 15 }, text: 15 min }
axes:
  x: { label: Trip length (minutes) }
```
````

## Fields that matter

- `type: ecdf` with `encoding.x` for the numeric field, one value per row
- `encoding.color` draws one step line per group; `encoding.facet` splits the chart into panels
- The value axis runs from 0 % to 100 %; each jump sits exactly at an observed value
- Readouts give the share at or below the value and the number of observations exactly at it; RichView computes both, so they are marked as derived
- Rows without an x are listed as excluded; text that is not a number is an error
- `axes.x` sets `label`, `format` and `unit`
- `annotations` add a rule at a value on the x axis, or at a share written as a fraction in `y`, such as the 15 minutes a title cites

## Interactions

- Hover or focus the chart to read the values at the nearest x; the crosshair snaps to the nearest observation, and the dark outline surrounds the filled dot on each step line, as it does on a line chart.
- Click a legend entry to toggle a group when the chart has several.
- Zoom and pan on the x axis with brush, wheel, pinch, keys or double-click; Escape or reset returns to the full range.
- Open the Table view, Download PNG or CSV, or Expand the chart.
