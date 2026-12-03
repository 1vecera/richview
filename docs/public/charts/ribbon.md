---
title: Ribbon chart
description: Ribbon chart for how groups rank in each category, with ribbons that follow each group from one category to the next.
styles: [scientific]
---

Use a ribbon chart to show how groups rank within each category, such as month, and when that ranking changes.

```chart
type: ribbon
title: Padel climbed from last to first in four years while squash fell to last
subtitle: Court hours booked at the club per year, in hundreds, ranked in each year
data:
  inline:
    - { year: "2021", sport: Tennis, hours: 48 }
    - { year: "2022", sport: Tennis, hours: 46 }
    - { year: "2023", sport: Tennis, hours: 45 }
    - { year: "2024", sport: Tennis, hours: 43 }
    - { year: "2025", sport: Tennis, hours: 41 }
    - { year: "2021", sport: Badminton, hours: 30 }
    - { year: "2022", sport: Badminton, hours: 29 }
    - { year: "2023", sport: Badminton, hours: 27 }
    - { year: "2024", sport: Badminton, hours: 28 }
    - { year: "2025", sport: Badminton, hours: 26 }
    - { year: "2021", sport: Squash, hours: 22 }
    - { year: "2022", sport: Squash, hours: 19 }
    - { year: "2023", sport: Squash, hours: 15 }
    - { year: "2024", sport: Squash, hours: 12 }
    - { year: "2025", sport: Squash, hours: 9 }
    - { year: "2021", sport: Padel, hours: 6 }
    - { year: "2022", sport: Padel, hours: 14 }
    - { year: "2023", sport: Padel, hours: 25 }
    - { year: "2024", sport: Padel, hours: 38 }
    - { year: "2025", sport: Padel, hours: 52 }
encoding: { x: year, y: hours, color: sport }
auto_annotations: false
axes:
  y: { label: Court hours (hundreds) }
```

## Source

````rmd
```chart
type: ribbon
title: Padel climbed from last to first in four years while squash fell to last
subtitle: Court hours booked at the club per year, in hundreds, ranked in each year
data:
  inline:
    - { year: "2021", sport: Tennis, hours: 48 }
    - { year: "2022", sport: Tennis, hours: 46 }
    - { year: "2023", sport: Tennis, hours: 45 }
    - { year: "2024", sport: Tennis, hours: 43 }
    - { year: "2025", sport: Tennis, hours: 41 }
    - { year: "2021", sport: Badminton, hours: 30 }
    - { year: "2022", sport: Badminton, hours: 29 }
    - { year: "2023", sport: Badminton, hours: 27 }
    - { year: "2024", sport: Badminton, hours: 28 }
    - { year: "2025", sport: Badminton, hours: 26 }
    - { year: "2021", sport: Squash, hours: 22 }
    - { year: "2022", sport: Squash, hours: 19 }
    - { year: "2023", sport: Squash, hours: 15 }
    - { year: "2024", sport: Squash, hours: 12 }
    - { year: "2025", sport: Squash, hours: 9 }
    - { year: "2021", sport: Padel, hours: 6 }
    - { year: "2022", sport: Padel, hours: 14 }
    - { year: "2023", sport: Padel, hours: 25 }
    - { year: "2024", sport: Padel, hours: 38 }
    - { year: "2025", sport: Padel, hours: 52 }
encoding: { x: year, y: hours, color: sport }
auto_annotations: false
axes:
  y: { label: Court hours (hundreds) }
```
````

## Fields that matter

- `type: ribbon` with `encoding.x` for the category, `encoding.y` for the value and `encoding.color` for the group
- Categories keep the order of the source and run left to right; in each one the groups are stacked by value, the largest on top
- A ribbon joins a group's segment to its segment in the next category; a group with no row in a category, or a value of zero, has no ribbon into or out of it
- A value cannot be negative, and each category and group may have one row per panel
- Values are printed in the segments that have room, and `auto_annotations: false` prints none; rank and share in the readout are computed by RichView and marked as derived
- `encoding.facet` makes one ribbon chart per value; `axes.y` sets `label`, `format`, `unit`, `min` and `max`

## Interactions

- Hover or focus a segment to read its value, rank and share. A dark outline marks the segment.
- Click a legend entry to remove a group from the stack and back.
- Open the Table view, Download PNG or CSV, or Expand the chart.
