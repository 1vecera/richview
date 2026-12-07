---
title: Line chart
description: Line chart for time series and ordered comparisons, with one series per category.
styles: [scientific]
---

Use a line chart for a time series or any ordered x axis where the shape of change matters.

```chart
type: line
title: E-bikes overtook classic bikes in July
subtitle: Monthly trips on the city bike share, 2025
data:
  inline:
    - { month: "2025-01", bike: Classic, trips: 41200 }
    - { month: "2025-02", bike: Classic, trips: 43900 }
    - { month: "2025-03", bike: Classic, trips: 58300 }
    - { month: "2025-04", bike: Classic, trips: 71600 }
    - { month: "2025-05", bike: Classic, trips: 84100 }
    - { month: "2025-06", bike: Classic, trips: 88700 }
    - { month: "2025-07", bike: Classic, trips: 86200 }
    - { month: "2025-08", bike: Classic, trips: 83500 }
    - { month: "2025-09", bike: Classic, trips: 74800 }
    - { month: "2025-10", bike: Classic, trips: 61300 }
    - { month: "2025-11", bike: Classic, trips: 47900 }
    - { month: "2025-12", bike: Classic, trips: 39400 }
    - { month: "2025-01", bike: E-bike, trips: 12800 }
    - { month: "2025-02", bike: E-bike, trips: 14100 }
    - { month: "2025-03", bike: E-bike, trips: 21700 }
    - { month: "2025-04", bike: E-bike, trips: 33400 }
    - { month: "2025-05", bike: E-bike, trips: 52900 }
    - { month: "2025-06", bike: E-bike, trips: 78300 }
    - { month: "2025-07", bike: E-bike, trips: 93600 }
    - { month: "2025-08", bike: E-bike, trips: 97200 }
    - { month: "2025-09", bike: E-bike, trips: 91400 }
    - { month: "2025-10", bike: E-bike, trips: 80600 }
    - { month: "2025-11", bike: E-bike, trips: 68900 }
    - { month: "2025-12", bike: E-bike, trips: 61700 }
encoding: { x: month, y: trips, color: bike }
highlight: { by: bike, include: [E-bike] }
annotations:
  - { kind: line, at: { x: "2025-05" }, text: Docks open }
  - { kind: text, at: { x: "2025-02", y: 43900 }, text: Classic }
axes: { y: { label: Trips per month, format: number_compact } }
```

The highlighted series keeps its colour, its name and its values, and the other recedes into quiet ink, where a text annotation names it. A rule marks the month the charging docks opened.

## Source

````rmd
```chart
type: line
title: E-bikes overtook classic bikes in July
subtitle: Monthly trips on the city bike share, 2025
data:
  inline:
    - { month: "2025-01", bike: Classic, trips: 41200 }
    - { month: "2025-02", bike: Classic, trips: 43900 }
    - { month: "2025-03", bike: Classic, trips: 58300 }
    - { month: "2025-04", bike: Classic, trips: 71600 }
    - { month: "2025-05", bike: Classic, trips: 84100 }
    - { month: "2025-06", bike: Classic, trips: 88700 }
    - { month: "2025-07", bike: Classic, trips: 86200 }
    - { month: "2025-08", bike: Classic, trips: 83500 }
    - { month: "2025-09", bike: Classic, trips: 74800 }
    - { month: "2025-10", bike: Classic, trips: 61300 }
    - { month: "2025-11", bike: Classic, trips: 47900 }
    - { month: "2025-12", bike: Classic, trips: 39400 }
    - { month: "2025-01", bike: E-bike, trips: 12800 }
    - { month: "2025-02", bike: E-bike, trips: 14100 }
    - { month: "2025-03", bike: E-bike, trips: 21700 }
    - { month: "2025-04", bike: E-bike, trips: 33400 }
    - { month: "2025-05", bike: E-bike, trips: 52900 }
    - { month: "2025-06", bike: E-bike, trips: 78300 }
    - { month: "2025-07", bike: E-bike, trips: 93600 }
    - { month: "2025-08", bike: E-bike, trips: 97200 }
    - { month: "2025-09", bike: E-bike, trips: 91400 }
    - { month: "2025-10", bike: E-bike, trips: 80600 }
    - { month: "2025-11", bike: E-bike, trips: 68900 }
    - { month: "2025-12", bike: E-bike, trips: 61700 }
encoding: { x: month, y: trips, color: bike }
highlight: { by: bike, include: [E-bike] }
annotations:
  - { kind: line, at: { x: "2025-05" }, text: Docks open }
  - { kind: text, at: { x: "2025-02", y: 43900 }, text: Classic }
axes: { y: { label: Trips per month, format: number_compact } }
```
````

## Fields that matter

- `type: line` with `encoding.x` for the ordered axis and `encoding.y` for the measure
- `encoding.color` splits one series per category
- For measures in different units, use a [combo chart](https://richview.ai/docs/charts/combo) with a second value axis
- `axes.x` and `axes.y` set `label`, `format`, `unit`, and `axes.y.min` / `axes.y.max` fix the value axis
- `style.curve` is `monotone` (default), `linear`, `step`, `step_before` or `step_after`
- `style.curve: step_after` holds a value until the next observation
- `style.ratio` sets the width to height ratio (16:9 by default)
- `highlight` makes the series it names the subject and draws the others in quiet ink, each named in that ink beside its line where room is left (at most five, three on a narrow plot), unless an annotation already names it
- `annotations` add a rule, a band or a note at a date or a value
- `encoding.facet` draws one panel for each value of a field

Primary values appear automatically in complete groups across the shown series: last values first, then first values, then extremes. The total is at most five, or three below 480 px of plot width. If all last-value labels cannot fit clearly, none are drawn. Series names remain separate. `auto_annotations: false` turns the values off and keeps the series names.

## Interactions

- Point at the line to read the nearest observation. The dark outline surrounds each filled dot at that position, including where the dot crosses an axis. Use the arrow keys to select a mark and see the same outline and readout.
- Click a legend entry to target or toggle a series when the chart has several.
- Zoom and pan on the time axis with brush, wheel, pinch, keys or double-click; Escape or reset returns to the full range.
- Open the Table view, Download PNG or CSV, or Expand the chart.

## Hold a value until it changes

A step line shows posted prices, which stay in effect until the next change. The rule marks the reform, and the highlight keeps the eye on the night rate.

```chart
type: line
title: The night rate fell to under half the day rate after the April reform
subtitle: Posted household electricity prices, 2025
style: { curve: step_after }
data:
  inline:
    - { day: "2025-01-01", tariff: Day, price: 0.31 }
    - { day: "2025-04-01", tariff: Day, price: 0.34 }
    - { day: "2025-07-01", tariff: Day, price: 0.36 }
    - { day: "2025-10-01", tariff: Day, price: 0.33 }
    - { day: "2025-12-31", tariff: Day, price: 0.33 }
    - { day: "2025-01-01", tariff: Night, price: 0.24 }
    - { day: "2025-04-01", tariff: Night, price: 0.16 }
    - { day: "2025-07-01", tariff: Night, price: 0.14 }
    - { day: "2025-10-01", tariff: Night, price: 0.15 }
    - { day: "2025-12-31", tariff: Night, price: 0.15 }
encoding: { x: day, y: price, color: tariff }
highlight: { by: tariff, include: [Night] }
annotations:
  - { kind: line, at: { x: "2025-04-01" }, text: Tariff reform }
  - { kind: text, at: { x: "2025-10-01", y: 0.33 }, text: Day }
axes: { y: { label: Price per kWh, unit: €, min: 0, max: 0.5 } }
```

*Source: illustrative household tariff sheet.*

## Compare panels on one scale

`encoding.facet` draws a panel for each line of the network. The panels share one value scale, so the line that never recovered stands out without a legend, and the rule at 100 marks the level before the closures in every panel.

```chart
type: line
title: Three lines won their riders back; the Harbour line did not
subtitle: Weekday boardings as an index; the dashed line is the 2019 average
data:
  inline:
    - { year: 2019, line: Airport, index: 100 }
    - { year: 2020, line: Airport, index: 38 }
    - { year: 2021, line: Airport, index: 54 }
    - { year: 2022, line: Airport, index: 81 }
    - { year: 2023, line: Airport, index: 97 }
    - { year: 2024, line: Airport, index: 108 }
    - { year: 2025, line: Airport, index: 114 }
    - { year: 2019, line: University, index: 100 }
    - { year: 2020, line: University, index: 46 }
    - { year: 2021, line: University, index: 63 }
    - { year: 2022, line: University, index: 88 }
    - { year: 2023, line: University, index: 99 }
    - { year: 2024, line: University, index: 103 }
    - { year: 2025, line: University, index: 105 }
    - { year: 2019, line: Riverside, index: 100 }
    - { year: 2020, line: Riverside, index: 57 }
    - { year: 2021, line: Riverside, index: 69 }
    - { year: 2022, line: Riverside, index: 84 }
    - { year: 2023, line: Riverside, index: 93 }
    - { year: 2024, line: Riverside, index: 98 }
    - { year: 2025, line: Riverside, index: 101 }
    - { year: 2019, line: Harbour, index: 100 }
    - { year: 2020, line: Harbour, index: 52 }
    - { year: 2021, line: Harbour, index: 58 }
    - { year: 2022, line: Harbour, index: 66 }
    - { year: 2023, line: Harbour, index: 71 }
    - { year: 2024, line: Harbour, index: 73 }
    - { year: 2025, line: Harbour, index: 72 }
encoding: { x: year, y: index, facet: line }
auto_annotations: false
annotations:
  - { kind: line, at: { y: 100 } }
axes: { y: { label: Boardings index, min: 0, max: 120 } }
```

*Source: illustrative transit boardings counts.*
