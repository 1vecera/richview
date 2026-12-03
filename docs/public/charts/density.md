---
title: Density chart
description: Density chart for how a numeric sample is spread, one smooth curve per group.
styles: [scientific]
---

Use a density chart to show where the values of a sample cluster and how far they trail, with one curve per group.

```chart
type: density
title: Female hawks are heavier than males, with little overlap
subtitle: Body mass of 30 ringed red-tailed hawks
data:
  inline:
    - { sex: Female, grams: 1050 }
    - { sex: Female, grams: 1120 }
    - { sex: Female, grams: 1120 }
    - { sex: Female, grams: 1160 }
    - { sex: Female, grams: 1160 }
    - { sex: Female, grams: 1180 }
    - { sex: Female, grams: 1210 }
    - { sex: Female, grams: 1220 }
    - { sex: Female, grams: 1240 }
    - { sex: Female, grams: 1250 }
    - { sex: Female, grams: 1270 }
    - { sex: Female, grams: 1290 }
    - { sex: Female, grams: 1300 }
    - { sex: Female, grams: 1340 }
    - { sex: Female, grams: 1380 }
    - { sex: Male, grams: 800 }
    - { sex: Male, grams: 830 }
    - { sex: Male, grams: 860 }
    - { sex: Male, grams: 880 }
    - { sex: Male, grams: 900 }
    - { sex: Male, grams: 900 }
    - { sex: Male, grams: 910 }
    - { sex: Male, grams: 920 }
    - { sex: Male, grams: 940 }
    - { sex: Male, grams: 950 }
    - { sex: Male, grams: 970 }
    - { sex: Male, grams: 980 }
    - { sex: Male, grams: 1000 }
    - { sex: Male, grams: 1020 }
    - { sex: Male, grams: 1060 }
encoding: { x: grams, color: sex }
auto_annotations: false
axes:
  x: { label: Body mass, unit: g }
```

## Source

````rmd
```chart
type: density
title: Female hawks are heavier than males, with little overlap
subtitle: Body mass of 30 ringed red-tailed hawks
data:
  inline:
    - { sex: Female, grams: 1050 }
    - { sex: Female, grams: 1120 }
    - { sex: Female, grams: 1120 }
    - { sex: Female, grams: 1160 }
    - { sex: Female, grams: 1160 }
    - { sex: Female, grams: 1180 }
    - { sex: Female, grams: 1210 }
    - { sex: Female, grams: 1220 }
    - { sex: Female, grams: 1240 }
    - { sex: Female, grams: 1250 }
    - { sex: Female, grams: 1270 }
    - { sex: Female, grams: 1290 }
    - { sex: Female, grams: 1300 }
    - { sex: Female, grams: 1340 }
    - { sex: Female, grams: 1380 }
    - { sex: Male, grams: 800 }
    - { sex: Male, grams: 830 }
    - { sex: Male, grams: 860 }
    - { sex: Male, grams: 880 }
    - { sex: Male, grams: 900 }
    - { sex: Male, grams: 900 }
    - { sex: Male, grams: 910 }
    - { sex: Male, grams: 920 }
    - { sex: Male, grams: 940 }
    - { sex: Male, grams: 950 }
    - { sex: Male, grams: 970 }
    - { sex: Male, grams: 980 }
    - { sex: Male, grams: 1000 }
    - { sex: Male, grams: 1020 }
    - { sex: Male, grams: 1060 }
encoding: { x: grams, color: sex }
auto_annotations: false
axes:
  x: { label: Body mass, unit: g }
```
````

## Fields that matter

- `type: density` with `encoding.x` for the numeric field, one value per row
- `encoding.color` draws one curve per group; `encoding.facet` splits the chart into panels
- `style.bandwidth` sets the kernel bandwidth as a positive number; without it RichView uses Silverman's rule of thumb and says so in the note under the chart
- RichView computes the curve (a Gaussian kernel estimate on 128 points, padded by three bandwidths either side), so every value in a readout is marked as derived
- A group with fewer than two distinct values is reported and not drawn; rows without an x are listed as excluded
- `axes.x` and `axes.y` set `label`, `format` and `unit`

A curve may show one existing recorded density evaluation near its sampled peak, at the readout’s precision. This is a derived sampled value, not an analytic maximum. Groups share a total budget of five labels, or three below 480 px of plot width; a value with no clear position stays unlabelled. `auto_annotations: false` turns the value off.

## Interactions

- Hover or focus the chart to read the values at the nearest x; the crosshair snaps to the nearest observation, and the dark outline surrounds the filled dot on each curve, as it does on a line chart.
- Click a legend entry to toggle a group when the chart has several.
- Zoom and pan on the x axis with brush, wheel, pinch, keys or double-click; Escape or reset returns to the full range.
- Open the Table view, Download PNG or CSV, or Expand the chart.
