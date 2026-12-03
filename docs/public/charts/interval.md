---
title: Interval chart
description: Interval chart for authored ranges such as forecasts and confidence intervals.
styles: [scientific]
---

Use an interval chart to show a range per category, such as a forecast, a confidence interval or a planned range.

```chart
type: interval
title: Only the library has majority support beyond the margin of error
subtitle: Residents backing each proposal, more than one allowed; bars span the 95% interval
data:
  inline:
    - { proposal: Library, low: 54, high: 62, share: 58 }
    - { proposal: Sports hall, low: 43, high: 51, share: 47 }
    - { proposal: Car park, low: 27, high: 35, share: 31 }
encoding: { x: proposal, lower: low, upper: high, y: share }
annotations:
  - { kind: line, at: { y: 50 }, text: Majority }
axes: { y: { label: In favour, unit: "%" } }
```

## Source

````rmd
```chart
type: interval
title: Only the library has majority support beyond the margin of error
subtitle: Residents backing each proposal, more than one allowed; bars span the 95% interval
data:
  inline:
    - { proposal: Library, low: 54, high: 62, share: 58 }
    - { proposal: Sports hall, low: 43, high: 51, share: 47 }
    - { proposal: Car park, low: 27, high: 35, share: 31 }
encoding: { x: proposal, lower: low, upper: high, y: share }
annotations:
  - { kind: line, at: { y: 50 }, text: Majority }
axes: { y: { label: In favour, unit: "%" } }
```
````

## Fields that matter

- `type: interval` with categorical `encoding.x`
- `encoding.lower` and `encoding.upper` are the required numeric bounds
- `encoding.y` optionally supplies a point estimate
- `encoding.color` and `encoding.facet` split groups and panels
- `axes.y.label`, `format` and `unit` describe the value axis
- `style.orientation` is `auto` (default), `vertical` or `horizontal`
- `annotations` add a rule at a value, such as a threshold, whichever way the chart lies
- Each category and color pair supplies exactly one interval; lower must not exceed upper

## Interactions

- Hover or focus an interval to read its lower and upper bounds separately, with the estimate if given. A dark outline marks the interval under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
