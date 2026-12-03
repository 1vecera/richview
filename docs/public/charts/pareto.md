---
title: Pareto chart
description: Pareto chart that ranks causes from the largest down and adds a running share of the total.
styles: [scientific]
---

Use a Pareto chart to show how few causes account for most of a total, such as defects by cause.

```chart
type: pareto
title: Three causes explain four in five help-desk tickets
subtitle: Tickets by cause in March, with the running share of the total
data:
  inline:
    - { cause: Password resets, tickets: 410 }
    - { cause: Printers, tickets: 260 }
    - { cause: VPN, tickets: 190 }
    - { cause: Email, tickets: 110 }
    - { cause: Other, tickets: 90 }
encoding: { x: cause, y: tickets }
auto_annotations: false
annotations:
  - { kind: line, at: { x: VPN }, text: 81% }
axes:
  y: { label: Tickets }
```

## Source

````rmd
```chart
type: pareto
title: Three causes explain four in five help-desk tickets
subtitle: Tickets by cause in March, with the running share of the total
data:
  inline:
    - { cause: Password resets, tickets: 410 }
    - { cause: Printers, tickets: 260 }
    - { cause: VPN, tickets: 190 }
    - { cause: Email, tickets: 110 }
    - { cause: Other, tickets: 90 }
encoding: { x: cause, y: tickets }
auto_annotations: false
annotations:
  - { kind: line, at: { x: VPN }, text: 81% }
axes:
  y: { label: Tickets }
```
````

## Fields that matter

- `type: pareto` with `encoding.x` for the cause and `encoding.y` for its nonnegative value
- Bars are sorted from the largest down, and a line at the right adds them up as a share of the total on a 0 to 100 % axis
- Only sorting and adding up are done for you; a negative value fails the chart
- Each bar prints its value; `auto_annotations: false` leaves the values to the readout
- `annotations` add a rule on a bar or at a value, or a ring at the end of a bar, such as the cause at which the running share passes four fifths; `x` names the bar as its row writes it
- The chart summary says how many causes were needed to pass most of the total
- `axes.y` sets `label`, `format`, `unit`, `min` and `max`; `encoding.facet` makes one panel per value and `style.facet_scale: free` gives each its own value scale; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a bar to read its value, its share and the share of the causes up to it. A dark outline marks the bar under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
