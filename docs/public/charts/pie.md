---
title: Pie chart
description: Pie chart for part-to-whole shares across a handful of categories.
styles: [scientific]
---

Use a pie chart for the share each of a few categories contributes to a whole.

```chart
type: pie
title: Showers and toilets use more than half of a household's water
subtitle: Share of indoor and garden use in an average home
data:
  inline:
    - { use: Showers, litres: 34 }
    - { use: Toilets, litres: 24 }
    - { use: Laundry, litres: 17 }
    - { use: Kitchen, litres: 13 }
    - { use: Garden, litres: 12 }
encoding: { x: use, y: litres }
style: { inner: 0.55 }
```

## Source

````rmd
```chart
type: pie
title: Showers and toilets use more than half of a household's water
subtitle: Share of indoor and garden use in an average home
data:
  inline:
    - { use: Showers, litres: 34 }
    - { use: Toilets, litres: 24 }
    - { use: Laundry, litres: 17 }
    - { use: Kitchen, litres: 13 }
    - { use: Garden, litres: 12 }
encoding: { x: use, y: litres }
style: { inner: 0.55 }
```
````

## Fields that matter

- `type: pie` with `encoding.x` for the category name and `encoding.y` for the value
- Slices follow the order of the rows; past eight slices the palette repeats and `richview check` warns (`chart.series-differentiation`), so merge small categories first
- `style.ratio` defaults to 1:1
- Labels sit around the disk when names and percentages fit; otherwise a wrapped key is used
- `auto_annotations: false` leaves the percentages to the readout and keeps the names
- `chart.decals` in a style adds hatch patterns for slices and key swatches

## Interactions

- Hover or focus a slice, or a key entry, to read its value; a dark outline traces the slice and the others keep their colour.
- Tiny and zero shares stay inspectable through the key.
- Open the Table view, Download PNG or CSV, or Expand the chart.
