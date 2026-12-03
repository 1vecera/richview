---
title: 2-D bin chart
description: 2-D bin chart for showing where many observations of two numeric fields pile up.
styles: [scientific]
---

Use a 2-D bin chart when a scatter plot has too many points to read: each cell counts the observations inside it and is coloured by that count.

```chart
type: bin2d
title: Most flats for sale are small and cheap; family flats form a second cluster
subtitle: 90 flats listed in one district, counted in cells of floor area and price
data:
  inline:
    - { area: 31, price: 35 }
    - { area: 34, price: 38 }
    - { area: 43, price: 41 }
    - { area: 36, price: 39 }
    - { area: 32, price: 37 }
    - { area: 38, price: 56 }
    - { area: 40, price: 46 }
    - { area: 44, price: 45 }
    - { area: 34, price: 42 }
    - { area: 34, price: 35 }
    - { area: 34, price: 33 }
    - { area: 46, price: 59 }
    - { area: 56, price: 62 }
    - { area: 36, price: 41 }
    - { area: 42, price: 48 }
    - { area: 44, price: 48 }
    - { area: 28, price: 41 }
    - { area: 35, price: 46 }
    - { area: 36, price: 42 }
    - { area: 26, price: 27 }
    - { area: 41, price: 50 }
    - { area: 36, price: 43 }
    - { area: 25, price: 31 }
    - { area: 33, price: 34 }
    - { area: 40, price: 44 }
    - { area: 32, price: 35 }
    - { area: 35, price: 40 }
    - { area: 39, price: 42 }
    - { area: 44, price: 58 }
    - { area: 45, price: 50 }
    - { area: 33, price: 41 }
    - { area: 37, price: 49 }
    - { area: 40, price: 48 }
    - { area: 34, price: 40 }
    - { area: 30, price: 28 }
    - { area: 39, price: 40 }
    - { area: 34, price: 44 }
    - { area: 49, price: 56 }
    - { area: 35, price: 45 }
    - { area: 45, price: 54 }
    - { area: 32, price: 35 }
    - { area: 45, price: 46 }
    - { area: 38, price: 50 }
    - { area: 45, price: 48 }
    - { area: 36, price: 41 }
    - { area: 30, price: 36 }
    - { area: 32, price: 41 }
    - { area: 31, price: 33 }
    - { area: 34, price: 40 }
    - { area: 21, price: 31 }
    - { area: 36, price: 43 }
    - { area: 47, price: 53 }
    - { area: 41, price: 48 }
    - { area: 44, price: 54 }
    - { area: 46, price: 52 }
    - { area: 31, price: 38 }
    - { area: 30, price: 36 }
    - { area: 36, price: 31 }
    - { area: 71, price: 76 }
    - { area: 64, price: 63 }
    - { area: 77, price: 94 }
    - { area: 65, price: 70 }
    - { area: 67, price: 72 }
    - { area: 78, price: 83 }
    - { area: 81, price: 76 }
    - { area: 59, price: 77 }
    - { area: 71, price: 68 }
    - { area: 91, price: 107 }
    - { area: 76, price: 70 }
    - { area: 81, price: 92 }
    - { area: 72, price: 80 }
    - { area: 59, price: 62 }
    - { area: 77, price: 95 }
    - { area: 79, price: 93 }
    - { area: 75, price: 90 }
    - { area: 91, price: 103 }
    - { area: 61, price: 76 }
    - { area: 71, price: 75 }
    - { area: 64, price: 80 }
    - { area: 68, price: 78 }
    - { area: 67, price: 86 }
    - { area: 70, price: 79 }
    - { area: 61, price: 64 }
    - { area: 82, price: 87 }
    - { area: 82, price: 97 }
    - { area: 76, price: 90 }
    - { area: 74, price: 93 }
    - { area: 75, price: 77 }
    - { area: 72, price: 94 }
    - { area: 64, price: 76 }
encoding: { x: area, y: price }
axes:
  x: { label: Floor area (m²) }
  y: { label: Price (thousand EUR) }
```

## Source

````rmd
```chart
type: bin2d
title: Most flats for sale are small and cheap; family flats form a second cluster
subtitle: 90 flats listed in one district, counted in cells of floor area and price
data:
  inline:
    - { area: 31, price: 35 }
    - { area: 34, price: 38 }
    - { area: 43, price: 41 }
    - { area: 36, price: 39 }
    - { area: 32, price: 37 }
    - { area: 38, price: 56 }
    - { area: 40, price: 46 }
    - { area: 44, price: 45 }
    - { area: 34, price: 42 }
    - { area: 34, price: 35 }
    - { area: 34, price: 33 }
    - { area: 46, price: 59 }
    - { area: 56, price: 62 }
    - { area: 36, price: 41 }
    - { area: 42, price: 48 }
    - { area: 44, price: 48 }
    - { area: 28, price: 41 }
    - { area: 35, price: 46 }
    - { area: 36, price: 42 }
    - { area: 26, price: 27 }
    - { area: 41, price: 50 }
    - { area: 36, price: 43 }
    - { area: 25, price: 31 }
    - { area: 33, price: 34 }
    - { area: 40, price: 44 }
    - { area: 32, price: 35 }
    - { area: 35, price: 40 }
    - { area: 39, price: 42 }
    - { area: 44, price: 58 }
    - { area: 45, price: 50 }
    - { area: 33, price: 41 }
    - { area: 37, price: 49 }
    - { area: 40, price: 48 }
    - { area: 34, price: 40 }
    - { area: 30, price: 28 }
    - { area: 39, price: 40 }
    - { area: 34, price: 44 }
    - { area: 49, price: 56 }
    - { area: 35, price: 45 }
    - { area: 45, price: 54 }
    - { area: 32, price: 35 }
    - { area: 45, price: 46 }
    - { area: 38, price: 50 }
    - { area: 45, price: 48 }
    - { area: 36, price: 41 }
    - { area: 30, price: 36 }
    - { area: 32, price: 41 }
    - { area: 31, price: 33 }
    - { area: 34, price: 40 }
    - { area: 21, price: 31 }
    - { area: 36, price: 43 }
    - { area: 47, price: 53 }
    - { area: 41, price: 48 }
    - { area: 44, price: 54 }
    - { area: 46, price: 52 }
    - { area: 31, price: 38 }
    - { area: 30, price: 36 }
    - { area: 36, price: 31 }
    - { area: 71, price: 76 }
    - { area: 64, price: 63 }
    - { area: 77, price: 94 }
    - { area: 65, price: 70 }
    - { area: 67, price: 72 }
    - { area: 78, price: 83 }
    - { area: 81, price: 76 }
    - { area: 59, price: 77 }
    - { area: 71, price: 68 }
    - { area: 91, price: 107 }
    - { area: 76, price: 70 }
    - { area: 81, price: 92 }
    - { area: 72, price: 80 }
    - { area: 59, price: 62 }
    - { area: 77, price: 95 }
    - { area: 79, price: 93 }
    - { area: 75, price: 90 }
    - { area: 91, price: 103 }
    - { area: 61, price: 76 }
    - { area: 71, price: 75 }
    - { area: 64, price: 80 }
    - { area: 68, price: 78 }
    - { area: 67, price: 86 }
    - { area: 70, price: 79 }
    - { area: 61, price: 64 }
    - { area: 82, price: 87 }
    - { area: 82, price: 97 }
    - { area: 76, price: 90 }
    - { area: 74, price: 93 }
    - { area: 75, price: 77 }
    - { area: 72, price: 94 }
    - { area: 64, price: 76 }
encoding: { x: area, y: price }
axes:
  x: { label: Floor area (m²) }
  y: { label: Price (thousand EUR) }
```
````

## Fields that matter

- `type: bin2d` with `encoding.x` and `encoding.y`, both numeric; each row is one observation
- The plane is cut into equal-width rectangles, as many along each axis as the square root of the number of observations (5 to 24); a cell includes its lower edges
- Colour is the count, on the style's sequential ramp from one observation to the fullest cell, and each cell prints its count
- When a cell is too small for its count, none is printed and a key under the chart names both ends of the colour; `auto_annotations: false` asks for the key instead of the counts
- Empty cells stay plain, so nothing is drawn where no observation is
- Every panel of a faceted chart shares the same cells and the same colour scale
- `axes.x` and `axes.y` set `label` and `format`

## Interactions

- Hover or focus a cell to read its x range, its y range and the number of observations; a dark outline traces the cell under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
