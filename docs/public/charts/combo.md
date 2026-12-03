---
title: Combo chart
description: Combo chart with bars for one measure and a line for another on its own axis.
styles: [scientific]
---

Use a combo chart to read two measures with different units against the same categories.

```chart
type: combo
title: Ice-cream sales rise and fall with the temperature
subtitle: Litres sold by a seaside kiosk and the mean temperature, March to October
data:
  inline:
    - { month: Mar, litres: 140, temp: 7 }
    - { month: Apr, litres: 220, temp: 12 }
    - { month: May, litres: 350, temp: 17 }
    - { month: Jun, litres: 510, temp: 21 }
    - { month: Jul, litres: 640, temp: 24 }
    - { month: Aug, litres: 610, temp: 23 }
    - { month: Sep, litres: 400, temp: 18 }
    - { month: Oct, litres: 210, temp: 12 }
encoding: { x: month, y: litres, line: temp }
auto_annotations: false
axes:
  y: { label: Ice cream, unit: L }
  y2: { label: Temperature, unit: °C }
```

## Source

````rmd
```chart
type: combo
title: Ice-cream sales rise and fall with the temperature
subtitle: Litres sold by a seaside kiosk and the mean temperature, March to October
data:
  inline:
    - { month: Mar, litres: 140, temp: 7 }
    - { month: Apr, litres: 220, temp: 12 }
    - { month: May, litres: 350, temp: 17 }
    - { month: Jun, litres: 510, temp: 21 }
    - { month: Jul, litres: 640, temp: 24 }
    - { month: Aug, litres: 610, temp: 23 }
    - { month: Sep, litres: 400, temp: 18 }
    - { month: Oct, litres: 210, temp: 12 }
encoding: { x: month, y: litres, line: temp }
auto_annotations: false
axes:
  y: { label: Ice cream, unit: L }
  y2: { label: Temperature, unit: °C }
```
````

## Fields that matter

- `type: combo` with `encoding.x` for the category, `encoding.y` for the bars and `encoding.line` for the line; all three are required
- `axes.y` labels the bar axis at the left and `axes.y2` the line axis at the right; both take `label`, `unit`, `format`, `digits`, `min` and `max`, and each has its own scale
- A missing line value breaks the line unless `style.gaps` is `bridge`; nothing is interpolated
- The bars print their values and each line its last value, each in its own unit; a value with no clear place is left to the readout, and `auto_annotations: false` prints none
- `encoding.color` splits both measures by group, with a legend
- `encoding.facet` makes one panel per value; `style.facet_scale: free` gives each its own scales and `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a category to read its bar value and its line value together. A dark outline marks the bar and the line's point under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
