---
title: Box plot
description: Box plot for the distribution of a value within each category.
styles: [scientific]
---

Use a box plot when median and spread matter more than the mean, compared across categories.

```chart
type: boxplot
title: The wood-fired oven bakes a pizza in half the time, and more evenly
subtitle: Bake times of 28 margherita pizzas on one evening, by oven
data:
  inline:
    - { oven: Wood-fired, seconds: 88 }
    - { oven: Wood-fired, seconds: 90 }
    - { oven: Wood-fired, seconds: 92 }
    - { oven: Wood-fired, seconds: 93 }
    - { oven: Wood-fired, seconds: 95 }
    - { oven: Wood-fired, seconds: 95 }
    - { oven: Wood-fired, seconds: 96 }
    - { oven: Wood-fired, seconds: 98 }
    - { oven: Wood-fired, seconds: 99 }
    - { oven: Wood-fired, seconds: 100 }
    - { oven: Wood-fired, seconds: 102 }
    - { oven: Wood-fired, seconds: 104 }
    - { oven: Wood-fired, seconds: 105 }
    - { oven: Wood-fired, seconds: 108 }
    - { oven: Electric, seconds: 150 }
    - { oven: Electric, seconds: 158 }
    - { oven: Electric, seconds: 165 }
    - { oven: Electric, seconds: 170 }
    - { oven: Electric, seconds: 176 }
    - { oven: Electric, seconds: 181 }
    - { oven: Electric, seconds: 185 }
    - { oven: Electric, seconds: 190 }
    - { oven: Electric, seconds: 197 }
    - { oven: Electric, seconds: 204 }
    - { oven: Electric, seconds: 212 }
    - { oven: Electric, seconds: 221 }
    - { oven: Electric, seconds: 236 }
    - { oven: Electric, seconds: 262 }
encoding: { x: oven, y: seconds }
axes:
  y: { label: Bake time (seconds) }
```

## Source

````rmd
```chart
type: boxplot
title: The wood-fired oven bakes a pizza in half the time, and more evenly
subtitle: Bake times of 28 margherita pizzas on one evening, by oven
data:
  inline:
    - { oven: Wood-fired, seconds: 88 }
    - { oven: Wood-fired, seconds: 90 }
    - { oven: Wood-fired, seconds: 92 }
    - { oven: Wood-fired, seconds: 93 }
    - { oven: Wood-fired, seconds: 95 }
    - { oven: Wood-fired, seconds: 95 }
    - { oven: Wood-fired, seconds: 96 }
    - { oven: Wood-fired, seconds: 98 }
    - { oven: Wood-fired, seconds: 99 }
    - { oven: Wood-fired, seconds: 100 }
    - { oven: Wood-fired, seconds: 102 }
    - { oven: Wood-fired, seconds: 104 }
    - { oven: Wood-fired, seconds: 105 }
    - { oven: Wood-fired, seconds: 108 }
    - { oven: Electric, seconds: 150 }
    - { oven: Electric, seconds: 158 }
    - { oven: Electric, seconds: 165 }
    - { oven: Electric, seconds: 170 }
    - { oven: Electric, seconds: 176 }
    - { oven: Electric, seconds: 181 }
    - { oven: Electric, seconds: 185 }
    - { oven: Electric, seconds: 190 }
    - { oven: Electric, seconds: 197 }
    - { oven: Electric, seconds: 204 }
    - { oven: Electric, seconds: 212 }
    - { oven: Electric, seconds: 221 }
    - { oven: Electric, seconds: 236 }
    - { oven: Electric, seconds: 262 }
encoding: { x: oven, y: seconds }
axes:
  y: { label: Bake time (seconds) }
```
````

## Fields that matter

- `type: boxplot` with numeric `encoding.y` and optional categorical `encoding.x`
- Without `encoding.x`, one box covers all observations
- `encoding.color` and `encoding.facet` split boxes and panels
- Quartiles use R-7 interpolation; whiskers end at the most extreme observed values within 1.5 IQR
- Observations beyond the fences are drawn individually
- Up to five boxes, three on a narrow chart, print their median beside the box, all boxes or none; `auto_annotations: false` leaves it to the readout
- `style.orientation` is `auto` (default), `vertical` or `horizontal`

## Interactions

- Hover or focus a box to read its derived summary, kept separate from individual outliers. A dark outline marks the box and whiskers under the pointer.
- Scroll a long readout with the pointer or Page Up and Page Down while the chart has focus.
- Open the Table view, Download PNG or CSV, or Expand the chart.
