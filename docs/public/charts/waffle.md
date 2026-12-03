---
title: Waffle chart
description: Waffle chart that gives each category the squares its share of the whole earns.
styles: [scientific]
---

Use a waffle chart to show shares of a whole as a count of squares.

```chart
type: waffle
title: Types O and A make up 85 of every 100 blood donors
subtitle: Each square is one donor in a hundred
data:
  inline:
    - { type: O, donors: 45 }
    - { type: A, donors: 40 }
    - { type: B, donors: 11 }
    - { type: AB, donors: 4 }
encoding: { x: type, y: donors }
axes:
  y: { label: Donors }
```

## Source

````rmd
```chart
type: waffle
title: Types O and A make up 85 of every 100 blood donors
subtitle: Each square is one donor in a hundred
data:
  inline:
    - { type: O, donors: 45 }
    - { type: A, donors: 40 }
    - { type: B, donors: 11 }
    - { type: AB, donors: 4 }
encoding: { x: type, y: donors }
axes:
  y: { label: Donors }
```
````

## Fields that matter

- `type: waffle` with `encoding.x` for the category and `encoding.y` for its nonnegative value
- Squares are shared out by the largest remainder method, so they always add up to the whole grid; they fill column by column from the bottom left in source order
- `style.cells` is 25, 50 or 100 (the default is 100); any other number draws 100 with a warning
- `encoding.color` sets the colour field, and a legend appears when there is more than one category
- `encoding.facet` makes one grid per value; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a square or a category to read its value, its share and its squares. A dark outline marks the square.
- Open the Table view, Download PNG or CSV, or Expand the chart.
