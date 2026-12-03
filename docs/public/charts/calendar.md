---
title: Calendar chart
description: Calendar chart for one value per day, in week columns grouped by month.
styles: [scientific]
---

Use a calendar chart to show a daily value over weeks and months, such as activity, sales or readings, where weekly rhythm and gaps matter.

```chart
type: calendar
title: The weekly long run grows for six weeks, then tapers before the race
subtitle: Kilometres run per day in eight weeks of marathon training; rest days are empty
data:
  inline:
    - { day: 2025-03-04, km: 9 }
    - { day: 2025-03-05, km: 10 }
    - { day: 2025-03-06, km: 6 }
    - { day: 2025-03-08, km: 5 }
    - { day: 2025-03-09, km: 18 }
    - { day: 2025-03-11, km: 8 }
    - { day: 2025-03-12, km: 11 }
    - { day: 2025-03-13, km: 8 }
    - { day: 2025-03-14, km: 6 }
    - { day: 2025-03-15, km: 5 }
    - { day: 2025-03-16, km: 21 }
    - { day: 2025-03-18, km: 6 }
    - { day: 2025-03-19, km: 12 }
    - { day: 2025-03-20, km: 7 }
    - { day: 2025-03-22, km: 5 }
    - { day: 2025-03-23, km: 24 }
    - { day: 2025-03-25, km: 9 }
    - { day: 2025-03-26, km: 13 }
    - { day: 2025-03-27, km: 8 }
    - { day: 2025-03-28, km: 8 }
    - { day: 2025-03-29, km: 5 }
    - { day: 2025-03-30, km: 26 }
    - { day: 2025-04-01, km: 8 }
    - { day: 2025-04-02, km: 14 }
    - { day: 2025-04-03, km: 6 }
    - { day: 2025-04-05, km: 5 }
    - { day: 2025-04-06, km: 29 }
    - { day: 2025-04-08, km: 8 }
    - { day: 2025-04-09, km: 15 }
    - { day: 2025-04-10, km: 8 }
    - { day: 2025-04-11, km: 7 }
    - { day: 2025-04-12, km: 5 }
    - { day: 2025-04-13, km: 32 }
    - { day: 2025-04-15, km: 8 }
    - { day: 2025-04-16, km: 8 }
    - { day: 2025-04-17, km: 9 }
    - { day: 2025-04-19, km: 5 }
    - { day: 2025-04-20, km: 22 }
    - { day: 2025-04-22, km: 9 }
    - { day: 2025-04-23, km: 8 }
    - { day: 2025-04-24, km: 6 }
    - { day: 2025-04-25, km: 7 }
    - { day: 2025-04-26, km: 5 }
    - { day: 2025-04-27, km: 12 }
encoding: { x: day, y: km }
axes:
  y: { label: Distance, unit: km }
```

## Source

````rmd
```chart
type: calendar
title: The weekly long run grows for six weeks, then tapers before the race
subtitle: Kilometres run per day in eight weeks of marathon training; rest days are empty
data:
  inline:
    - { day: 2025-03-04, km: 9 }
    - { day: 2025-03-05, km: 10 }
    - { day: 2025-03-06, km: 6 }
    - { day: 2025-03-08, km: 5 }
    - { day: 2025-03-09, km: 18 }
    - { day: 2025-03-11, km: 8 }
    - { day: 2025-03-12, km: 11 }
    - { day: 2025-03-13, km: 8 }
    - { day: 2025-03-14, km: 6 }
    - { day: 2025-03-15, km: 5 }
    - { day: 2025-03-16, km: 21 }
    - { day: 2025-03-18, km: 6 }
    - { day: 2025-03-19, km: 12 }
    - { day: 2025-03-20, km: 7 }
    - { day: 2025-03-22, km: 5 }
    - { day: 2025-03-23, km: 24 }
    - { day: 2025-03-25, km: 9 }
    - { day: 2025-03-26, km: 13 }
    - { day: 2025-03-27, km: 8 }
    - { day: 2025-03-28, km: 8 }
    - { day: 2025-03-29, km: 5 }
    - { day: 2025-03-30, km: 26 }
    - { day: 2025-04-01, km: 8 }
    - { day: 2025-04-02, km: 14 }
    - { day: 2025-04-03, km: 6 }
    - { day: 2025-04-05, km: 5 }
    - { day: 2025-04-06, km: 29 }
    - { day: 2025-04-08, km: 8 }
    - { day: 2025-04-09, km: 15 }
    - { day: 2025-04-10, km: 8 }
    - { day: 2025-04-11, km: 7 }
    - { day: 2025-04-12, km: 5 }
    - { day: 2025-04-13, km: 32 }
    - { day: 2025-04-15, km: 8 }
    - { day: 2025-04-16, km: 8 }
    - { day: 2025-04-17, km: 9 }
    - { day: 2025-04-19, km: 5 }
    - { day: 2025-04-20, km: 22 }
    - { day: 2025-04-22, km: 9 }
    - { day: 2025-04-23, km: 8 }
    - { day: 2025-04-24, km: 6 }
    - { day: 2025-04-25, km: 7 }
    - { day: 2025-04-26, km: 5 }
    - { day: 2025-04-27, km: 12 }
encoding: { x: day, y: km }
axes:
  y: { label: Distance, unit: km }
```
````

## Fields that matter

- `type: calendar` with `encoding.x` for the date and `encoding.y` for the value coloured on the style's ramp
- Dates need a day (`2025-03-14`); a date may appear once per panel, and a calendar spans at most twelve years
- Days fall in week columns with Monday at the top; there is one strip for each calendar year, covering whole months from the first month of the data to the last, with each month labelled and outlined
- A day without a row is an empty outline, never a zero, and a key under the chart decodes the colour and names the empty outline
- Negative values take the style's second arm of the ramp
- `encoding.facet` makes one calendar per value, all on one colour scale; `axes.y` sets `label`, `format` and `unit`

## Interactions

- Hover or focus a day to read its date and value; a dark outline traces the day under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
