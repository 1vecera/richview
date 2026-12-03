---
title: Streamgraph
description: Streamgraph for how the parts of a changing total rise and fall, stacked around a moving centre line.
styles: [scientific]
---

Use a streamgraph to show how several groups share a total over time or along a number when the overall shape and the rise and fall of each part matter more than exact heights.

```chart
type: streamgraph
title: Ski gear gives way to hiking and swimwear, then returns in autumn
subtitle: Outdoor shop sales per month in thousands of euros, 2025
data:
  inline:
    - { month: 2025-01, range: Ski, sales: 92 }
    - { month: 2025-02, range: Ski, sales: 84 }
    - { month: 2025-03, range: Ski, sales: 51 }
    - { month: 2025-04, range: Ski, sales: 18 }
    - { month: 2025-05, range: Ski, sales: 6 }
    - { month: 2025-06, range: Ski, sales: 3 }
    - { month: 2025-07, range: Ski, sales: 2 }
    - { month: 2025-08, range: Ski, sales: 4 }
    - { month: 2025-09, range: Ski, sales: 14 }
    - { month: 2025-10, range: Ski, sales: 39 }
    - { month: 2025-11, range: Ski, sales: 77 }
    - { month: 2025-12, range: Ski, sales: 108 }
    - { month: 2025-01, range: Hiking, sales: 14 }
    - { month: 2025-02, range: Hiking, sales: 17 }
    - { month: 2025-03, range: Hiking, sales: 31 }
    - { month: 2025-04, range: Hiking, sales: 52 }
    - { month: 2025-05, range: Hiking, sales: 71 }
    - { month: 2025-06, range: Hiking, sales: 78 }
    - { month: 2025-07, range: Hiking, sales: 74 }
    - { month: 2025-08, range: Hiking, sales: 69 }
    - { month: 2025-09, range: Hiking, sales: 63 }
    - { month: 2025-10, range: Hiking, sales: 44 }
    - { month: 2025-11, range: Hiking, sales: 22 }
    - { month: 2025-12, range: Hiking, sales: 19 }
    - { month: 2025-01, range: Swimwear, sales: 4 }
    - { month: 2025-02, range: Swimwear, sales: 6 }
    - { month: 2025-03, range: Swimwear, sales: 11 }
    - { month: 2025-04, range: Swimwear, sales: 24 }
    - { month: 2025-05, range: Swimwear, sales: 46 }
    - { month: 2025-06, range: Swimwear, sales: 73 }
    - { month: 2025-07, range: Swimwear, sales: 88 }
    - { month: 2025-08, range: Swimwear, sales: 67 }
    - { month: 2025-09, range: Swimwear, sales: 25 }
    - { month: 2025-10, range: Swimwear, sales: 9 }
    - { month: 2025-11, range: Swimwear, sales: 5 }
    - { month: 2025-12, range: Swimwear, sales: 7 }
encoding: { x: month, y: sales, color: range }
axes:
  y: { label: Sales (k EUR) }
```

## Source

````rmd
```chart
type: streamgraph
title: Ski gear gives way to hiking and swimwear, then returns in autumn
subtitle: Outdoor shop sales per month in thousands of euros, 2025
data:
  inline:
    - { month: 2025-01, range: Ski, sales: 92 }
    - { month: 2025-02, range: Ski, sales: 84 }
    - { month: 2025-03, range: Ski, sales: 51 }
    - { month: 2025-04, range: Ski, sales: 18 }
    - { month: 2025-05, range: Ski, sales: 6 }
    - { month: 2025-06, range: Ski, sales: 3 }
    - { month: 2025-07, range: Ski, sales: 2 }
    - { month: 2025-08, range: Ski, sales: 4 }
    - { month: 2025-09, range: Ski, sales: 14 }
    - { month: 2025-10, range: Ski, sales: 39 }
    - { month: 2025-11, range: Ski, sales: 77 }
    - { month: 2025-12, range: Ski, sales: 108 }
    - { month: 2025-01, range: Hiking, sales: 14 }
    - { month: 2025-02, range: Hiking, sales: 17 }
    - { month: 2025-03, range: Hiking, sales: 31 }
    - { month: 2025-04, range: Hiking, sales: 52 }
    - { month: 2025-05, range: Hiking, sales: 71 }
    - { month: 2025-06, range: Hiking, sales: 78 }
    - { month: 2025-07, range: Hiking, sales: 74 }
    - { month: 2025-08, range: Hiking, sales: 69 }
    - { month: 2025-09, range: Hiking, sales: 63 }
    - { month: 2025-10, range: Hiking, sales: 44 }
    - { month: 2025-11, range: Hiking, sales: 22 }
    - { month: 2025-12, range: Hiking, sales: 19 }
    - { month: 2025-01, range: Swimwear, sales: 4 }
    - { month: 2025-02, range: Swimwear, sales: 6 }
    - { month: 2025-03, range: Swimwear, sales: 11 }
    - { month: 2025-04, range: Swimwear, sales: 24 }
    - { month: 2025-05, range: Swimwear, sales: 46 }
    - { month: 2025-06, range: Swimwear, sales: 73 }
    - { month: 2025-07, range: Swimwear, sales: 88 }
    - { month: 2025-08, range: Swimwear, sales: 67 }
    - { month: 2025-09, range: Swimwear, sales: 25 }
    - { month: 2025-10, range: Swimwear, sales: 9 }
    - { month: 2025-11, range: Swimwear, sales: 5 }
    - { month: 2025-12, range: Swimwear, sales: 7 }
encoding: { x: month, y: sales, color: range }
axes:
  y: { label: Sales (k EUR) }
```
````

## Fields that matter

- `type: streamgraph` with `encoding.x` for a date or a number, `encoding.y` for the value and `encoding.color` for one stream per group
- Streams stack in the order the groups first appear, which is the legend order, and the stack at each x is centred on zero; the thickness of a stream is its value, so there is a scale bar instead of a value axis
- A value cannot be negative, and a group may appear once per x
- A group with no row at an x another group has is drawn at zero width there and disclosed; RichView never joins across it
- A stream is named inside its widest stretch when the name fits whole, and the legend names every stream
- `style.curve` and `style.curvature` set how streams connect; `encoding.facet` makes one streamgraph per value

## Interactions

- Hover or focus the chart to read every group's value and the total at the nearest x. The stream under the pointer keeps its colour and the others fade, and a dot with the dark outline marks that stream's upper edge, as it does on a stacked area.
- Click a legend entry to remove a stream from the stack and back.
- Zoom and pan on the x axis with brush, wheel, pinch, keys or double-click; Escape or reset returns to the full range.
- Open the Table view, Download PNG or CSV, or Expand the chart.
