---
title: Rose chart
description: Rose chart with one wedge per category around a circle, its reach the value.
styles: [scientific]
---

Use a rose chart for a cycle, such as months of a year, where the shape around the circle matters.

```chart
type: rose
title: The lake has two seasons, swimmers in July and skaters in January
subtitle: Visitors to the lake per month, in thousands
data:
  inline:
    - { month: Jan, visitors: 18 }
    - { month: Feb, visitors: 15 }
    - { month: Mar, visitors: 7 }
    - { month: Apr, visitors: 6 }
    - { month: May, visitors: 11 }
    - { month: Jun, visitors: 19 }
    - { month: Jul, visitors: 27 }
    - { month: Aug, visitors: 24 }
    - { month: Sep, visitors: 12 }
    - { month: Oct, visitors: 7 }
    - { month: Nov, visitors: 5 }
    - { month: Dec, visitors: 10 }
encoding: { x: month, y: visitors }
axes:
  y: { label: Visitors (thousand) }
```

## Source

````rmd
```chart
type: rose
title: The lake has two seasons, swimmers in July and skaters in January
subtitle: Visitors to the lake per month, in thousands
data:
  inline:
    - { month: Jan, visitors: 18 }
    - { month: Feb, visitors: 15 }
    - { month: Mar, visitors: 7 }
    - { month: Apr, visitors: 6 }
    - { month: May, visitors: 11 }
    - { month: Jun, visitors: 19 }
    - { month: Jul, visitors: 27 }
    - { month: Aug, visitors: 24 }
    - { month: Sep, visitors: 12 }
    - { month: Oct, visitors: 7 }
    - { month: Nov, visitors: 5 }
    - { month: Dec, visitors: 10 }
encoding: { x: month, y: visitors }
axes:
  y: { label: Visitors (thousand) }
```
````

## Fields that matter

- `type: rose` with `encoding.x` for the category and `encoding.y` for its value
- Wedges run clockwise from 12 o'clock in source order, and the radius grows linearly from a zero centre
- `style.scale: area` makes the wedge area proportional to the value instead, and the chart says which it drew
- `encoding.color` splits each category into groups side by side inside its sector, with a legend
- `axes.y` sets `label`, `format`, `unit` and `max`; `encoding.facet` makes one rose per value and `style.facet_scale: free` gives each its own scale

## Interactions

- Hover or focus a wedge to read its category and value; a dark outline traces the wedge and the others keep their colour.
- Open the Table view, Download PNG or CSV, or Expand the chart.
