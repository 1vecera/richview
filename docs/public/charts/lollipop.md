---
title: Lollipop chart
description: Lollipop chart for values per category, drawn with a stem and a dot instead of a bar.
styles: [scientific]
---

Use a lollipop chart for the comparisons a bar chart makes when many bars would carry too much ink.

```chart
type: lollipop
title: Swifts fell furthest while blackcaps boomed
subtitle: Change in garden sightings by species, 2015 to 2025
data:
  inline:
    - { species: Blackcap, change: 38 }
    - { species: Goldfinch, change: 27 }
    - { species: Wood pigeon, change: 19 }
    - { species: Robin, change: 6 }
    - { species: Blackbird, change: -4 }
    - { species: House sparrow, change: -12 }
    - { species: Starling, change: -23 }
    - { species: Greenfinch, change: -31 }
    - { species: Swift, change: -41 }
encoding: { x: species, y: change }
highlight: { by: species, include: [Swift] }
axes:
  y: { label: Change in sightings, unit: "%" }
```

## Source

````rmd
```chart
type: lollipop
title: Swifts fell furthest while blackcaps boomed
subtitle: Change in garden sightings by species, 2015 to 2025
data:
  inline:
    - { species: Blackcap, change: 38 }
    - { species: Goldfinch, change: 27 }
    - { species: Wood pigeon, change: 19 }
    - { species: Robin, change: 6 }
    - { species: Blackbird, change: -4 }
    - { species: House sparrow, change: -12 }
    - { species: Starling, change: -23 }
    - { species: Greenfinch, change: -31 }
    - { species: Swift, change: -41 }
encoding: { x: species, y: change }
highlight: { by: species, include: [Swift] }
axes:
  y: { label: Change in sightings, unit: "%" }
```
````

## Fields that matter

- `type: lollipop` with `encoding.x` for the category and `encoding.y` for the value
- `encoding.color` groups the dots side by side within each category
- Stems start at the zero baseline, and negative values hang below it
- One lollipop per category prints its value beyond the dot; `auto_annotations: false` leaves the values to the readout
- A repeated category and group is rejected
- `axes.y` sets `label`, `format`, `unit`, `min` and `max`; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a dot to read its value; the pointer picks the stem or dot it is over, and a dark outline marks the dot and its stem.
- Click a legend entry to toggle a series when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.
