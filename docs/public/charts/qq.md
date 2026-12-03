---
title: Quantile-quantile chart
description: Normal quantile-quantile chart that checks whether a numeric sample follows a normal curve.
styles: [scientific]
---

Use a quantile-quantile chart (Q-Q plot) to check how closely a sample follows a normal distribution: points near the line are normal-like, points that bend away are not.

```chart
type: qq
title: Apple weights follow a normal curve, apart from three giants
subtitle: Weight of 24 apples against the normal quantile; the dashed line passes through the quartiles
data:
  inline:
    - { grams: 157 }
    - { grams: 166 }
    - { grams: 171 }
    - { grams: 172 }
    - { grams: 175 }
    - { grams: 178 }
    - { grams: 180 }
    - { grams: 181 }
    - { grams: 181 }
    - { grams: 183 }
    - { grams: 186 }
    - { grams: 188 }
    - { grams: 190 }
    - { grams: 191 }
    - { grams: 191 }
    - { grams: 192 }
    - { grams: 193 }
    - { grams: 196 }
    - { grams: 199 }
    - { grams: 203 }
    - { grams: 205 }
    - { grams: 236 }
    - { grams: 251 }
    - { grams: 268 }
encoding: { y: grams }
axes:
  y: { label: Weight (g) }
```

## Source

````rmd
```chart
type: qq
title: Apple weights follow a normal curve, apart from three giants
subtitle: Weight of 24 apples against the normal quantile; the dashed line passes through the quartiles
data:
  inline:
    - { grams: 157 }
    - { grams: 166 }
    - { grams: 171 }
    - { grams: 172 }
    - { grams: 175 }
    - { grams: 178 }
    - { grams: 180 }
    - { grams: 181 }
    - { grams: 181 }
    - { grams: 183 }
    - { grams: 186 }
    - { grams: 188 }
    - { grams: 190 }
    - { grams: 191 }
    - { grams: 191 }
    - { grams: 192 }
    - { grams: 193 }
    - { grams: 196 }
    - { grams: 199 }
    - { grams: 203 }
    - { grams: 205 }
    - { grams: 236 }
    - { grams: 251 }
    - { grams: 268 }
encoding: { y: grams }
axes:
  y: { label: Weight (g) }
```
````

## Fields that matter

- `type: qq` with `encoding.y` for the numeric sample, one value per row
- `encoding.color` draws one set of points and one line per group; `encoding.facet` splits the chart into panels
- x is the standard-normal quantile at plotting position (rank - 0.5) / n; the dashed reference line runs through the first and third quartile pairs
- Readouts give the sample value as you wrote it, its theoretical quantile and its rank; RichView computes the last two, so they are marked as derived
- Rows without a value are listed as excluded; text that is not a number is an error
- `axes.y` sets `label`, `format` and `unit`; the chart is square by default (`style.ratio` changes it)

## Interactions

- Hover or focus a point to read its value, quantile and rank. The point grows and takes the dark outline, as a scatter point does.
- Click a legend entry to toggle a group when the chart has several.
- Zoom and pan on the x axis with brush, wheel, pinch, keys or double-click; Escape or reset returns to the full range.
- Open the Table view, Download PNG or CSV, or Expand the chart.
