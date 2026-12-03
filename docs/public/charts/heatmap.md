---
title: Heatmap
description: Heatmap for a numeric value across two categorical axes.
styles: [scientific]
---

Use a heatmap to see how a numeric value varies across two categories, such as weekday and hour.

```chart
type: heatmap
title: The pool is busiest on weekday evenings and Saturday mornings
subtitle: Average swimmers in the water by weekday and hour
data:
  inline:
    - { day: Mon, hour: "06:00", swimmers: 40 }
    - { day: Mon, hour: "09:00", swimmers: 16 }
    - { day: Mon, hour: "12:00", swimmers: 34 }
    - { day: Mon, hour: "15:00", swimmers: 17 }
    - { day: Mon, hour: "18:00", swimmers: 57 }
    - { day: Mon, hour: "21:00", swimmers: 24 }
    - { day: Tue, hour: "06:00", swimmers: 35 }
    - { day: Tue, hour: "09:00", swimmers: 18 }
    - { day: Tue, hour: "12:00", swimmers: 24 }
    - { day: Tue, hour: "15:00", swimmers: 14 }
    - { day: Tue, hour: "18:00", swimmers: 60 }
    - { day: Tue, hour: "21:00", swimmers: 23 }
    - { day: Wed, hour: "06:00", swimmers: 43 }
    - { day: Wed, hour: "09:00", swimmers: 19 }
    - { day: Wed, hour: "12:00", swimmers: 33 }
    - { day: Wed, hour: "15:00", swimmers: 12 }
    - { day: Wed, hour: "18:00", swimmers: 55 }
    - { day: Wed, hour: "21:00", swimmers: 19 }
    - { day: Thu, hour: "06:00", swimmers: 43 }
    - { day: Thu, hour: "09:00", swimmers: 21 }
    - { day: Thu, hour: "12:00", swimmers: 26 }
    - { day: Thu, hour: "15:00", swimmers: 16 }
    - { day: Thu, hour: "18:00", swimmers: 58 }
    - { day: Thu, hour: "21:00", swimmers: 21 }
    - { day: Fri, hour: "06:00", swimmers: 38 }
    - { day: Fri, hour: "09:00", swimmers: 15 }
    - { day: Fri, hour: "12:00", swimmers: 24 }
    - { day: Fri, hour: "15:00", swimmers: 18 }
    - { day: Fri, hour: "18:00", swimmers: 42 }
    - { day: Fri, hour: "21:00", swimmers: 12 }
    - { day: Sat, hour: "06:00", swimmers: 12 }
    - { day: Sat, hour: "09:00", swimmers: 61 }
    - { day: Sat, hour: "12:00", swimmers: 48 }
    - { day: Sat, hour: "15:00", swimmers: 33 }
    - { day: Sat, hour: "18:00", swimmers: 19 }
    - { day: Sat, hour: "21:00", swimmers: 8 }
    - { day: Sun, hour: "06:00", swimmers: 6 }
    - { day: Sun, hour: "09:00", swimmers: 44 }
    - { day: Sun, hour: "12:00", swimmers: 41 }
    - { day: Sun, hour: "15:00", swimmers: 27 }
    - { day: Sun, hour: "18:00", swimmers: 15 }
    - { day: Sun, hour: "21:00", swimmers: 5 }
encoding: { x: hour, y: day, color: swimmers }
axes:
  color: { label: Swimmers }
```

## Source

````rmd
```chart
type: heatmap
title: The pool is busiest on weekday evenings and Saturday mornings
subtitle: Average swimmers in the water by weekday and hour
data:
  inline:
    - { day: Mon, hour: "06:00", swimmers: 40 }
    - { day: Mon, hour: "09:00", swimmers: 16 }
    - { day: Mon, hour: "12:00", swimmers: 34 }
    - { day: Mon, hour: "15:00", swimmers: 17 }
    - { day: Mon, hour: "18:00", swimmers: 57 }
    - { day: Mon, hour: "21:00", swimmers: 24 }
    - { day: Tue, hour: "06:00", swimmers: 35 }
    - { day: Tue, hour: "09:00", swimmers: 18 }
    - { day: Tue, hour: "12:00", swimmers: 24 }
    - { day: Tue, hour: "15:00", swimmers: 14 }
    - { day: Tue, hour: "18:00", swimmers: 60 }
    - { day: Tue, hour: "21:00", swimmers: 23 }
    - { day: Wed, hour: "06:00", swimmers: 43 }
    - { day: Wed, hour: "09:00", swimmers: 19 }
    - { day: Wed, hour: "12:00", swimmers: 33 }
    - { day: Wed, hour: "15:00", swimmers: 12 }
    - { day: Wed, hour: "18:00", swimmers: 55 }
    - { day: Wed, hour: "21:00", swimmers: 19 }
    - { day: Thu, hour: "06:00", swimmers: 43 }
    - { day: Thu, hour: "09:00", swimmers: 21 }
    - { day: Thu, hour: "12:00", swimmers: 26 }
    - { day: Thu, hour: "15:00", swimmers: 16 }
    - { day: Thu, hour: "18:00", swimmers: 58 }
    - { day: Thu, hour: "21:00", swimmers: 21 }
    - { day: Fri, hour: "06:00", swimmers: 38 }
    - { day: Fri, hour: "09:00", swimmers: 15 }
    - { day: Fri, hour: "12:00", swimmers: 24 }
    - { day: Fri, hour: "15:00", swimmers: 18 }
    - { day: Fri, hour: "18:00", swimmers: 42 }
    - { day: Fri, hour: "21:00", swimmers: 12 }
    - { day: Sat, hour: "06:00", swimmers: 12 }
    - { day: Sat, hour: "09:00", swimmers: 61 }
    - { day: Sat, hour: "12:00", swimmers: 48 }
    - { day: Sat, hour: "15:00", swimmers: 33 }
    - { day: Sat, hour: "18:00", swimmers: 19 }
    - { day: Sat, hour: "21:00", swimmers: 8 }
    - { day: Sun, hour: "06:00", swimmers: 6 }
    - { day: Sun, hour: "09:00", swimmers: 44 }
    - { day: Sun, hour: "12:00", swimmers: 41 }
    - { day: Sun, hour: "15:00", swimmers: 27 }
    - { day: Sun, hour: "18:00", swimmers: 15 }
    - { day: Sun, hour: "21:00", swimmers: 5 }
encoding: { x: hour, y: day, color: swimmers }
axes:
  color: { label: Swimmers }
```
````

## Fields that matter

- `type: heatmap` with `encoding.x` and `encoding.y` as the two categorical axes
- `encoding.color` is the cell value
- `axes.color` sets `format` and `unit` for cell values
- One numeric value per cell; repeated coordinates reject the chart
- Missing values show as a neutral `n/a` cell
- Cells with room print their value; `auto_annotations: false` prints none and draws the colour key instead
- The default palette is monotone, and heatmaps have no color bar

## Interactions

- Hover or focus a cell to read its coordinates and value; a dark outline traces the cell under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
