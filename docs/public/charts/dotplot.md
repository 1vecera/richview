---
title: Dot plot
description: Dot plot for counting every observation of a numeric field in equal-width intervals.
styles: [scientific]
---

Use a dot plot for a small sample, where each observation deserves its own mark and the gaps matter.

```chart
type: dotplot
title: The new grinder pulls every shot within a second of 28; the old one wanders
subtitle: Extraction time of 28 espresso shots, one dot per shot
data:
  inline:
    - { grinder: New, seconds: 27.5 }
    - { grinder: New, seconds: 27.5 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 29.0 }
    - { grinder: New, seconds: 29.0 }
    - { grinder: Old, seconds: 24.0 }
    - { grinder: Old, seconds: 25.5 }
    - { grinder: Old, seconds: 26.0 }
    - { grinder: Old, seconds: 27.0 }
    - { grinder: Old, seconds: 27.5 }
    - { grinder: Old, seconds: 28.0 }
    - { grinder: Old, seconds: 28.5 }
    - { grinder: Old, seconds: 29.5 }
    - { grinder: Old, seconds: 30.0 }
    - { grinder: Old, seconds: 31.0 }
    - { grinder: Old, seconds: 31.5 }
    - { grinder: Old, seconds: 32.5 }
    - { grinder: Old, seconds: 33.0 }
    - { grinder: Old, seconds: 34.5 }
encoding: { x: seconds, color: grinder }
axes:
  x: { label: Extraction time (seconds) }
  y: { label: Shots }
```

## Source

````rmd
```chart
type: dotplot
title: The new grinder pulls every shot within a second of 28; the old one wanders
subtitle: Extraction time of 28 espresso shots, one dot per shot
data:
  inline:
    - { grinder: New, seconds: 27.5 }
    - { grinder: New, seconds: 27.5 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.0 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 28.5 }
    - { grinder: New, seconds: 29.0 }
    - { grinder: New, seconds: 29.0 }
    - { grinder: Old, seconds: 24.0 }
    - { grinder: Old, seconds: 25.5 }
    - { grinder: Old, seconds: 26.0 }
    - { grinder: Old, seconds: 27.0 }
    - { grinder: Old, seconds: 27.5 }
    - { grinder: Old, seconds: 28.0 }
    - { grinder: Old, seconds: 28.5 }
    - { grinder: Old, seconds: 29.5 }
    - { grinder: Old, seconds: 30.0 }
    - { grinder: Old, seconds: 31.0 }
    - { grinder: Old, seconds: 31.5 }
    - { grinder: Old, seconds: 32.5 }
    - { grinder: Old, seconds: 33.0 }
    - { grinder: Old, seconds: 34.5 }
encoding: { x: seconds, color: grinder }
axes:
  x: { label: Extraction time (seconds) }
  y: { label: Shots }
```
````

## Fields that matter

- `type: dotplot` with `encoding.x` for the numeric field; each row is one observation and one dot
- `encoding.color` stacks one group on top of another within an interval
- The data are cut into 30 equal-width intervals from the smallest to the largest value, and a dot stands at the centre of its interval; the vertical axis counts observations
- Every panel of a faceted chart shares the same intervals
- `axes.x` and `axes.y` set `label` and, for the value axis, `format` and `unit`

## Interactions

- Hover or focus a column of dots to read its interval and the number of observations per group. A dark outline marks the column's dots under the pointer.
- Click a legend entry to hide a group when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.
