---
title: Dumbbell chart
description: Dumbbell chart for the change between two measurements per category.
styles: [scientific]
---

Use a dumbbell chart to compare a start and an end value for each category, where the direction of change matters.

```chart
type: dumbbell
title: Reading scores rose in every school, most where they started lowest
subtitle: Pupils reading at the expected level; hollow dot 2023, filled dot 2025
data:
  inline:
    - { school: Elm Park, before: 48, after: 66 }
    - { school: Mill Lane, before: 52, after: 67 }
    - { school: St Anne's, before: 61, after: 70 }
    - { school: Kingsway, before: 68, after: 73 }
    - { school: Oakfield, before: 74, after: 77 }
encoding: { x: school, lower: before, upper: after }
auto_annotations: false
axes:
  y: { label: At the expected level, unit: "%" }
```

## Source

````rmd
```chart
type: dumbbell
title: Reading scores rose in every school, most where they started lowest
subtitle: Pupils reading at the expected level; hollow dot 2023, filled dot 2025
data:
  inline:
    - { school: Elm Park, before: 48, after: 66 }
    - { school: Mill Lane, before: 52, after: 67 }
    - { school: St Anne's, before: 61, after: 70 }
    - { school: Kingsway, before: 68, after: 73 }
    - { school: Oakfield, before: 74, after: 77 }
encoding: { x: school, lower: before, upper: after }
auto_annotations: false
axes:
  y: { label: At the expected level, unit: "%" }
```
````

## Fields that matter

- `type: dumbbell` with `encoding.x` for the category
- `encoding.lower` is the start value (hollow dot) and `encoding.upper` the end value (filled dot); the change is signed, so the order matters
- `encoding.color` splits each category into groups
- `axes.y` sets `label`, `format`, `unit`, `min` and `max`; the value axis does not need zero
- Up to five rows, three on a narrow chart, print both values beyond their dots, all rows or none; `auto_annotations: false` leaves them to the readout
- `style.ratio` sets the width to height ratio, and `style.facet_scale: free` gives each facet its own scale

## Interactions

- Hover or focus a dumbbell to read its start, end and signed change. A dark outline marks the dumbbell's dots under the pointer.
- Click a legend entry to toggle a series when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.
