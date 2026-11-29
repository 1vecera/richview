---
title: Bar chart
description: Bar chart for comparing values across discrete categories.
styles: [scientific]
---

Use a bar chart to compare a value across discrete categories, such as years, regions or products.

```chart
type: bar
title: Fieldwork's share of company mentions
data:
  inline:
    - { year: "2023", share: 3.0 }
    - { year: "2024", share: 18.2 }
    - { year: "2025", share: 42.8 }
    - { year: "2026*", share: 68.2 }
encoding: { x: year, y: share }
axes: { y: { label: Share of mentions (%) } }
```

## Source

````rmd
```chart
type: bar
title: Fieldwork's share of company mentions
data:
  inline:
    - { year: "2023", share: 3.0 }
    - { year: "2024", share: 18.2 }
    - { year: "2025", share: 42.8 }
    - { year: "2026*", share: 68.2 }
encoding: { x: year, y: share }
axes: { y: { label: Share of mentions (%) } }
```
````

## Fields that matter

- `type: bar` with `encoding.x` for the category and `encoding.y` for the value
- `encoding.color` groups bars by a second category
- `stack: true` stacks the groups of `encoding.color` instead of placing them side by side
- `style.orientation` is `auto` (default), `vertical` or `horizontal`
- `axes.y.label`, `format` and `unit` describe the value axis
- `axes.y.min` and `axes.y.max` fix the ends of the value axis
- Each category and series slot takes one observation; repeats are rejected

Values appear automatically when complete text fits inside its own bar, or beside an ordinary bar without crossing ink. Large stacked parts use their raw part value; tiny parts stay unlabelled. The text matches the primary readout at the author’s precision. `auto_annotations: false` turns the values off.

## Interactions

- Point at a bar to read its value. A ring outlines the bar in its own colour and the other bars keep their colour. In a stacked chart the segment's series keeps its colour in every stack and the other series fade. Use the arrow keys to select a mark and see the same ring and readout.
- Click a legend entry to toggle a series when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.

## Compare groups side by side

Separate bars give each shift the same starting point. Horizontal bars leave room for queue names.

```chart
type: bar
title: Returns took longest to answer on weekends
subtitle: Median first reply by queue and shift
data:
  inline:
    - { queue: Orders, shift: Day, hours: 2.2 }
    - { queue: Orders, shift: Night, hours: 4.1 }
    - { queue: Orders, shift: Weekend, hours: 5.5 }
    - { queue: Returns, shift: Day, hours: 3.1 }
    - { queue: Returns, shift: Night, hours: 5.6 }
    - { queue: Returns, shift: Weekend, hours: 8.2 }
    - { queue: Payments, shift: Day, hours: 1.6 }
    - { queue: Payments, shift: Night, hours: 2.7 }
    - { queue: Payments, shift: Weekend, hours: 4.3 }
encoding: { x: queue, y: hours, color: shift }
style: { orientation: horizontal }
axes: { y: { label: First reply (hours) } }
```

*Source: illustrative support desk ticket log.*

## Show totals with stacked columns

Use vertical bars with `stack: true` when readers need the overall height of each column as well as its parts. Hover a segment or open Table to inspect its own value.

```chart
type: bar
title: Mobile orders drove most of the increase
data:
  inline:
    - { month: Jan, channel: Web, orders: 1380 }
    - { month: Jan, channel: Mobile, orders: 620 }
    - { month: Jan, channel: Support, orders: 280 }
    - { month: Feb, channel: Web, orders: 1430 }
    - { month: Feb, channel: Mobile, orders: 790 }
    - { month: Feb, channel: Support, orders: 270 }
    - { month: Mar, channel: Web, orders: 1480 }
    - { month: Mar, channel: Mobile, orders: 1080 }
    - { month: Mar, channel: Support, orders: 310 }
    - { month: Apr, channel: Web, orders: 1510 }
    - { month: Apr, channel: Mobile, orders: 1360 }
    - { month: Apr, channel: Support, orders: 330 }
encoding: { x: month, y: orders, color: channel }
stack: true
style: { orientation: vertical }
axes: { y: { label: Completed orders } }
```

*Source: illustrative monthly checkout ledger.*
