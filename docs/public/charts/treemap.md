---
title: Treemap
description: Treemap that gives each part an area in proportion to its value, nested inside its group.
styles: [scientific]
---

Use a treemap to show the parts of a whole by area, with groups nested inside each other.

```chart
type: treemap
title: Forest covers more than half the national park
subtitle: Land cover in square kilometres; colour is the kind of land
data:
  inline:
    - { part: Forest }
    - { part: Conifer forest, kind: Forest, km2: 310 }
    - { part: Broadleaf forest, kind: Forest, km2: 190 }
    - { part: Mixed forest, kind: Forest, km2: 120 }
    - { part: Open land }
    - { part: Grassland, kind: Open land, km2: 160 }
    - { part: Heath, kind: Open land, km2: 90 }
    - { part: Water }
    - { part: Lakes, kind: Water, km2: 70 }
    - { part: Wetland, kind: Water, km2: 40 }
    - { part: Rock and ice }
    - { part: Scree, kind: Rock and ice, km2: 50 }
    - { part: Glacier, kind: Rock and ice, km2: 30 }
encoding: { label: part, parent: kind, y: km2 }
axes:
  y: { unit: km² }
```

## Source

````rmd
```chart
type: treemap
title: Forest covers more than half the national park
subtitle: Land cover in square kilometres; colour is the kind of land
data:
  inline:
    - { part: Forest }
    - { part: Conifer forest, kind: Forest, km2: 310 }
    - { part: Broadleaf forest, kind: Forest, km2: 190 }
    - { part: Mixed forest, kind: Forest, km2: 120 }
    - { part: Open land }
    - { part: Grassland, kind: Open land, km2: 160 }
    - { part: Heath, kind: Open land, km2: 90 }
    - { part: Water }
    - { part: Lakes, kind: Water, km2: 70 }
    - { part: Wetland, kind: Water, km2: 40 }
    - { part: Rock and ice }
    - { part: Scree, kind: Rock and ice, km2: 50 }
    - { part: Glacier, kind: Rock and ice, km2: 30 }
encoding: { label: part, parent: kind, y: km2 }
axes:
  y: { unit: km² }
```
````

## Fields that matter

- `type: treemap` with `encoding.label` for the part name, `encoding.parent` for the name of its group and `encoding.y` for its value
- A part with children takes the sum of them and needs no value of its own; a row with no parent is a root
- A parent that is not in the data, a repeated name, a cycle or a negative value is reported and the chart is not drawn
- Colour follows the top-level group, and a legend appears when there is more than one
- The five largest rectangles, three on a narrow chart, print their value under the name where both lines fit; `auto_annotations: false` leaves it to the readout
- `axes.y.unit` and `format` describe the value; `encoding.facet` makes one panel per value; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a rectangle to read its value and its share of the whole; the pointer picks the rectangle it is inside and a dark outline traces it.
- Open the Table view, Download PNG or CSV, or Expand the chart.
