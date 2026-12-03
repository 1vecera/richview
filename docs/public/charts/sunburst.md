---
title: Sunburst chart
description: Sunburst chart for a hierarchy of parts, with angle in proportion to value and rings for depth.
styles: [scientific]
---

Use a sunburst chart to show the parts of a whole and the parts inside them as rings.

```chart
type: sunburst
title: Screens take more of the day than sport and friends together
subtitle: Hours of an average weekday; angle is time, colour is the part of the day
data:
  inline:
    - { part: Sleep, hours: 8.2 }
    - { part: Work }
    - { part: Focused work, of: Work, hours: 3.9 }
    - { part: Meetings, of: Work, hours: 2.6 }
    - { part: Email, of: Work, hours: 1.3 }
    - { part: Home }
    - { part: Cooking and eating, of: Home, hours: 1.9 }
    - { part: Chores, of: Home, hours: 1.2 }
    - { part: Care, of: Home, hours: 0.9 }
    - { part: Free time }
    - { part: Screens, of: Free time, hours: 2.4 }
    - { part: Friends, of: Free time, hours: 1.0 }
    - { part: Sport, of: Free time, hours: 0.6 }
encoding: { label: part, parent: of, y: hours }
axes:
  y: { unit: h }
```

## Source

````rmd
```chart
type: sunburst
title: Screens take more of the day than sport and friends together
subtitle: Hours of an average weekday; angle is time, colour is the part of the day
data:
  inline:
    - { part: Sleep, hours: 8.2 }
    - { part: Work }
    - { part: Focused work, of: Work, hours: 3.9 }
    - { part: Meetings, of: Work, hours: 2.6 }
    - { part: Email, of: Work, hours: 1.3 }
    - { part: Home }
    - { part: Cooking and eating, of: Home, hours: 1.9 }
    - { part: Chores, of: Home, hours: 1.2 }
    - { part: Care, of: Home, hours: 0.9 }
    - { part: Free time }
    - { part: Screens, of: Free time, hours: 2.4 }
    - { part: Friends, of: Free time, hours: 1.0 }
    - { part: Sport, of: Free time, hours: 0.6 }
encoding: { label: part, parent: of, y: hours }
axes:
  y: { unit: h }
```
````

## Fields that matter

- `type: sunburst` with `encoding.label` for the part name, `encoding.parent` for the name of its group and `encoding.y` for its value
- A part with children takes the sum of them and needs no value of its own; a row with no parent is a root
- A parent that is not in the data, a repeated name, a cycle or a negative value is reported and the chart is not drawn
- Colour follows the top-level group, and a legend appears when there is more than one
- `axes.y.unit` and `format` describe the value; `encoding.facet` makes one panel per value; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a ring segment to read its value and its share of the whole; the pointer picks the segment it is inside and a dark outline traces it.
- Open the Table view, Download PNG or CSV, or Expand the chart.
