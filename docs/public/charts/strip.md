---
title: Strip chart
description: Strip chart that draws every observation as a point, one strip per category.
styles: [scientific]
---

Use a strip chart to show every observation in each category, so the spread, the clusters and the ties stay visible.

```chart
type: strip
title: Roma plants yield alike; Brandywine is a gamble
subtitle: Harvest per plant over one season, one point per plant
data:
  inline:
    - { variety: Roma, kg: 4.7 }
    - { variety: Roma, kg: 3.9 }
    - { variety: Roma, kg: 4.2 }
    - { variety: Roma, kg: 4.1 }
    - { variety: Roma, kg: 4.3 }
    - { variety: Roma, kg: 3.7 }
    - { variety: Roma, kg: 4.0 }
    - { variety: Roma, kg: 3.9 }
    - { variety: Roma, kg: 3.8 }
    - { variety: Roma, kg: 3.9 }
    - { variety: Roma, kg: 4.0 }
    - { variety: Roma, kg: 4.0 }
    - { variety: San Marzano, kg: 3.1 }
    - { variety: San Marzano, kg: 3.8 }
    - { variety: San Marzano, kg: 3.3 }
    - { variety: San Marzano, kg: 2.0 }
    - { variety: San Marzano, kg: 4.2 }
    - { variety: San Marzano, kg: 3.4 }
    - { variety: San Marzano, kg: 3.2 }
    - { variety: San Marzano, kg: 3.7 }
    - { variety: San Marzano, kg: 3.7 }
    - { variety: San Marzano, kg: 3.6 }
    - { variety: San Marzano, kg: 3.2 }
    - { variety: San Marzano, kg: 3.7 }
    - { variety: Brandywine, kg: 1.9 }
    - { variety: Brandywine, kg: 5.8 }
    - { variety: Brandywine, kg: 2.3 }
    - { variety: Brandywine, kg: 3.6 }
    - { variety: Brandywine, kg: 3.9 }
    - { variety: Brandywine, kg: 4.2 }
    - { variety: Brandywine, kg: 3.6 }
    - { variety: Brandywine, kg: 4.5 }
    - { variety: Brandywine, kg: 0.8 }
    - { variety: Brandywine, kg: 3.6 }
    - { variety: Brandywine, kg: 3.5 }
    - { variety: Brandywine, kg: 3.2 }
encoding: { x: variety, y: kg }
axes:
  y: { label: Harvest per plant, unit: kg }
```

## Source

````rmd
```chart
type: strip
title: Roma plants yield alike; Brandywine is a gamble
subtitle: Harvest per plant over one season, one point per plant
data:
  inline:
    - { variety: Roma, kg: 4.7 }
    - { variety: Roma, kg: 3.9 }
    - { variety: Roma, kg: 4.2 }
    - { variety: Roma, kg: 4.1 }
    - { variety: Roma, kg: 4.3 }
    - { variety: Roma, kg: 3.7 }
    - { variety: Roma, kg: 4.0 }
    - { variety: Roma, kg: 3.9 }
    - { variety: Roma, kg: 3.8 }
    - { variety: Roma, kg: 3.9 }
    - { variety: Roma, kg: 4.0 }
    - { variety: Roma, kg: 4.0 }
    - { variety: San Marzano, kg: 3.1 }
    - { variety: San Marzano, kg: 3.8 }
    - { variety: San Marzano, kg: 3.3 }
    - { variety: San Marzano, kg: 2.0 }
    - { variety: San Marzano, kg: 4.2 }
    - { variety: San Marzano, kg: 3.4 }
    - { variety: San Marzano, kg: 3.2 }
    - { variety: San Marzano, kg: 3.7 }
    - { variety: San Marzano, kg: 3.7 }
    - { variety: San Marzano, kg: 3.6 }
    - { variety: San Marzano, kg: 3.2 }
    - { variety: San Marzano, kg: 3.7 }
    - { variety: Brandywine, kg: 1.9 }
    - { variety: Brandywine, kg: 5.8 }
    - { variety: Brandywine, kg: 2.3 }
    - { variety: Brandywine, kg: 3.6 }
    - { variety: Brandywine, kg: 3.9 }
    - { variety: Brandywine, kg: 4.2 }
    - { variety: Brandywine, kg: 3.6 }
    - { variety: Brandywine, kg: 4.5 }
    - { variety: Brandywine, kg: 0.8 }
    - { variety: Brandywine, kg: 3.6 }
    - { variety: Brandywine, kg: 3.5 }
    - { variety: Brandywine, kg: 3.2 }
encoding: { x: variety, y: kg }
axes:
  y: { label: Harvest per plant, unit: kg }
```
````

## Fields that matter

- `type: strip` with `encoding.y` for the numeric value, one point per row
- `encoding.x` names the category, one strip each; without it all points share one strip
- `encoding.color` places groups side by side within each category; `encoding.facet` splits the chart into panels
- Points that would overlap are spread sideways by a fixed beeswarm: values in order, each at the smallest offset that clears the earlier points; the same data always gives the same picture and the sideways position carries no value
- Readouts give the value as you wrote it, its category and its row
- `axes.y` sets `label`, `format` and `unit`; `style.orientation: horizontal` lays the strips out sideways

## Interactions

- Hover or focus a point to read its value, category and row. The point grows and takes the dark outline, as a scatter point does.
- Click a legend entry to toggle a group when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.
