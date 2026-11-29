---
title: Histogram
description: Histogram for the distribution of one continuous variable.
styles: [scientific]
---

Use a histogram to see the shape of one continuous variable, such as durations or sizes. The reference line marks the 90-second build target.

```chart
type: histogram
title: Build durations (seconds)
data:
  inline:
    - { duration: 42 }
    - { duration: 48 }
    - { duration: 55 }
    - { duration: 58 }
    - { duration: 61 }
    - { duration: 63 }
    - { duration: 66 }
    - { duration: 71 }
    - { duration: 73 }
    - { duration: 78 }
    - { duration: 89 }
    - { duration: 94 }
    - { duration: 112 }
encoding: { x: duration }
annotations:
  - { kind: line, at: { x: 90 }, text: Build target }
```

## Source

````rmd
```chart
type: histogram
title: Build durations (seconds)
data:
  inline:
    - { duration: 42 }
    - { duration: 48 }
    - { duration: 55 }
    - { duration: 58 }
    - { duration: 61 }
    - { duration: 63 }
    - { duration: 66 }
    - { duration: 71 }
    - { duration: 73 }
    - { duration: 78 }
    - { duration: 89 }
    - { duration: 94 }
    - { duration: 112 }
encoding: { x: duration }
annotations:
  - { kind: line, at: { x: 90 }, text: Build target }
```
````

## Fields that matter

- `type: histogram` with `encoding.x` as the numeric observation field
- `binning.count` sets 1 to 256 equal-width bins; the default is Sturges
- `binning.extent` limits the range; `binning.edges` sets explicit boundaries
- `binning.measure` is `count` (default), `proportion` or `density`
- `encoding.color` stacks groups within each bin and `encoding.facet` splits panels
- `encoding.y` is not supported; the engine calculates the measure

## Interactions

- Hover or focus a bin to read its range and measure; a dark outline traces the bin under the pointer.
- Click a legend entry to toggle a group when colors are used.
- Open the Table view, Download PNG or CSV, or Expand the chart.

## See the long tail

Use bins ten seconds wide to compare the peak with the slower runs. Hover a bin to read its interval and count.

```chart
type: histogram
title: Most builds finished within a minute
data:
  inline:
    - { duration: 14 }
    - { duration: 18 }
    - { duration: 22 }
    - { duration: 24 }
    - { duration: 25 }
    - { duration: 27 }
    - { duration: 28 }
    - { duration: 29 }
    - { duration: 30 }
    - { duration: 31 }
    - { duration: 32 }
    - { duration: 32 }
    - { duration: 33 }
    - { duration: 34 }
    - { duration: 34 }
    - { duration: 35 }
    - { duration: 35 }
    - { duration: 36 }
    - { duration: 37 }
    - { duration: 37 }
    - { duration: 38 }
    - { duration: 38 }
    - { duration: 39 }
    - { duration: 39 }
    - { duration: 40 }
    - { duration: 41 }
    - { duration: 42 }
    - { duration: 42 }
    - { duration: 43 }
    - { duration: 44 }
    - { duration: 45 }
    - { duration: 47 }
    - { duration: 49 }
    - { duration: 51 }
    - { duration: 53 }
    - { duration: 54 }
    - { duration: 57 }
    - { duration: 59 }
    - { duration: 62 }
    - { duration: 67 }
    - { duration: 72 }
    - { duration: 77 }
    - { duration: 84 }
    - { duration: 93 }
    - { duration: 101 }
    - { duration: 106 }
    - { duration: 117 }
    - { duration: 128 }
encoding: { x: duration }
binning: { extent: [10, 140], count: 13 }
axes:
  x: { label: Build duration (seconds) }
  y: { label: Builds }
```

*Source: illustrative continuous-integration run log.*

## Split each bin by cache result

Set `encoding.color` to stack groups within each interval. The bar counts all builds in its interval, and the readout lists the contributions from hits and misses.

```chart
type: histogram
title: Cache misses dominate the slowest builds
data:
  inline:
    - { cache: Hit, duration: 14 }
    - { cache: Hit, duration: 17 }
    - { cache: Hit, duration: 18 }
    - { cache: Hit, duration: 22 }
    - { cache: Hit, duration: 24 }
    - { cache: Hit, duration: 26 }
    - { cache: Hit, duration: 28 }
    - { cache: Hit, duration: 29 }
    - { cache: Hit, duration: 31 }
    - { cache: Hit, duration: 32 }
    - { cache: Hit, duration: 33 }
    - { cache: Hit, duration: 35 }
    - { cache: Hit, duration: 35 }
    - { cache: Hit, duration: 36 }
    - { cache: Hit, duration: 38 }
    - { cache: Hit, duration: 40 }
    - { cache: Hit, duration: 41 }
    - { cache: Hit, duration: 44 }
    - { cache: Hit, duration: 48 }
    - { cache: Hit, duration: 52 }
    - { cache: Hit, duration: 58 }
    - { cache: Hit, duration: 62 }
    - { cache: Hit, duration: 74 }
    - { cache: Miss, duration: 25 }
    - { cache: Miss, duration: 30 }
    - { cache: Miss, duration: 34 }
    - { cache: Miss, duration: 38 }
    - { cache: Miss, duration: 42 }
    - { cache: Miss, duration: 45 }
    - { cache: Miss, duration: 49 }
    - { cache: Miss, duration: 53 }
    - { cache: Miss, duration: 57 }
    - { cache: Miss, duration: 59 }
    - { cache: Miss, duration: 65 }
    - { cache: Miss, duration: 67 }
    - { cache: Miss, duration: 69 }
    - { cache: Miss, duration: 72 }
    - { cache: Miss, duration: 76 }
    - { cache: Miss, duration: 79 }
    - { cache: Miss, duration: 86 }
    - { cache: Miss, duration: 89 }
    - { cache: Miss, duration: 93 }
    - { cache: Miss, duration: 101 }
    - { cache: Miss, duration: 110 }
    - { cache: Miss, duration: 125 }
encoding: { x: duration, color: cache }
binning: { extent: [10, 130], count: 12 }
axes:
  x: { label: Build duration (seconds) }
  y: { label: Builds }
```

*Source: illustrative build log with cache outcomes.*
