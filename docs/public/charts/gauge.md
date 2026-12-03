---
title: Gauge chart
description: Gauge chart for one value on an arc, with optional bands that split the scale.
styles: [scientific]
---

Use a gauge to show where a single value stands against a scale the reader already knows, such as a score out of 100 or a target.

```chart
type: gauge
title: Tuesday's air was unhealthy for sensitive groups
subtitle: Air quality index at the city-centre station
data:
  inline:
    - { station: City centre, aqi: 132 }
encoding: { x: station, y: aqi }
axes:
  y: { label: Air quality index }
style:
  min: 0
  max: 300
  bands:
    - { to: 50, label: Good }
    - { to: 100, label: Moderate }
    - { to: 150, label: Sensitive groups }
    - { to: 200, label: Unhealthy }
    - { to: 300, label: Very unhealthy }
```

## Source

````rmd
```chart
type: gauge
title: Tuesday's air was unhealthy for sensitive groups
subtitle: Air quality index at the city-centre station
data:
  inline:
    - { station: City centre, aqi: 132 }
encoding: { x: station, y: aqi }
axes:
  y: { label: Air quality index }
style:
  min: 0
  max: 300
  bands:
    - { to: 50, label: Good }
    - { to: 100, label: Moderate }
    - { to: 150, label: Sensitive groups }
    - { to: 200, label: Unhealthy }
    - { to: 300, label: Very unhealthy }
```
````

## Fields that matter

- `type: gauge` with `encoding.y` for the value; `encoding.x` is an optional name shown under it
- A gauge holds one row per panel; use `encoding.facet` for one gauge per row
- `style.min` and `style.max` set the scale (they default to 0 and the end of the last band, or the next round number above the value); a value outside the scale is drawn at its edge and counted
- `style.bands` is a list of `{to, label, color}`, each band running from the end of the one before; `label` defaults to the range, and `color` picks a palette slot, otherwise bands take the style's ramp from light to dark
- With bands the arc is split and a needle points at the value, and a key under the arc names every band; without them the arc fills up to the value
- RichView draws the bands as written and grades nothing; `axes.y` sets `label`, `format` and `unit`

## Interactions

- Hover or focus the chart to read the value, its band and the scale; a dark outline traces the band the needle is in.
- Open the Table view, Download PNG or CSV, or Expand the chart.

## Compare gauges side by side

`encoding.facet` draws one gauge for each row on the same scale and bands, so two reservoirs can be read against each other.

```chart
type: gauge
title: The upper reservoir is at drought level while the lower one is still comfortable
subtitle: Water stored on 1 June as a share of capacity
data:
  inline:
    - { reservoir: Upper, full: 24 }
    - { reservoir: Lower, full: 71 }
encoding: { y: full, facet: reservoir }
axes:
  y: { label: Full, unit: "%" }
style:
  min: 0
  max: 100
  bands:
    - { to: 30, label: Drought }
    - { to: 60, label: Low }
    - { to: 100, label: Comfortable }
```

*Source: illustrative reservoir levels.*
