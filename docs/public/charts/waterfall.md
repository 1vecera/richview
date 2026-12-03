---
title: Waterfall chart
description: Waterfall chart for a total built from signed steps, with starts and totals marked by the author.
styles: [scientific]
---

Use a waterfall chart to show how a start value becomes an end value through a series of additions and subtractions.

```chart
type: waterfall
title: Referrals more than made up for every reader the newsletter lost
subtitle: Subscribers in 2025; each bar starts where the last one ended
data:
  inline:
    - { step: January, amount: 2000, kind: start }
    - { step: Referrals, amount: 900 }
    - { step: Search, amount: 350 }
    - { step: Unsubscribed, amount: -520 }
    - { step: Bounced, amount: -130 }
    - { step: December, amount: 2600, kind: total }
encoding: { x: step, y: amount, measure: kind }
axes:
  y: { label: Subscribers }
```

## Source

````rmd
```chart
type: waterfall
title: Referrals more than made up for every reader the newsletter lost
subtitle: Subscribers in 2025; each bar starts where the last one ended
data:
  inline:
    - { step: January, amount: 2000, kind: start }
    - { step: Referrals, amount: 900 }
    - { step: Search, amount: 350 }
    - { step: Unsubscribed, amount: -520 }
    - { step: Bounced, amount: -130 }
    - { step: December, amount: 2600, kind: total }
encoding: { x: step, y: amount, measure: kind }
axes:
  y: { label: Subscribers }
```
````

## Fields that matter

- `type: waterfall` with `encoding.x` for the step name and `encoding.y` for its signed amount
- `encoding.measure` names the field that marks a row: `start` (also `absolute`, `reset`) begins from that value, `total` (also `subtotal`) ends a run, and `delta` (also `relative`, `change`) or an empty cell is a change added to the running sum; any other value is an error
- A total that disagrees with the sum of the steps is reported, not replaced
- Each step prints its change beyond its bar; `auto_annotations: false` leaves the values to the readout
- `annotations` add a note, a rule or a ring at a step and a level of the running sum, such as the start, the end and the step a title names; `x` names the step as its row writes it
- `axes.y` sets `label`, `format`, `unit`, `min` and `max`
- `style.ratio` sets the width to height ratio, and `style.facet_scale: free` gives each facet its own value scale

## Interactions

- Hover or focus a bar to read the step's change and the running total it leads to. A dark outline marks the bar under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
