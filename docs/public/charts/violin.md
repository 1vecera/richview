---
title: Violin chart
description: Violin chart for comparing the shape of a value's distribution across categories.
styles: [scientific]
---

Use a violin chart when averages hide how the values spread: the width of each shape is how common a value is.

```chart
type: violin
title: Both classes average 68, but class B is split in two
subtitle: Final exam scores of 36 students
data:
  inline:
    - { class: Class A, score: 52 }
    - { class: Class A, score: 55 }
    - { class: Class A, score: 58 }
    - { class: Class A, score: 60 }
    - { class: Class A, score: 62 }
    - { class: Class A, score: 64 }
    - { class: Class A, score: 65 }
    - { class: Class A, score: 67 }
    - { class: Class A, score: 68 }
    - { class: Class A, score: 68 }
    - { class: Class A, score: 69 }
    - { class: Class A, score: 71 }
    - { class: Class A, score: 72 }
    - { class: Class A, score: 74 }
    - { class: Class A, score: 76 }
    - { class: Class A, score: 78 }
    - { class: Class A, score: 81 }
    - { class: Class A, score: 84 }
    - { class: Class B, score: 55 }
    - { class: Class B, score: 56 }
    - { class: Class B, score: 57 }
    - { class: Class B, score: 57 }
    - { class: Class B, score: 58 }
    - { class: Class B, score: 58 }
    - { class: Class B, score: 59 }
    - { class: Class B, score: 60 }
    - { class: Class B, score: 62 }
    - { class: Class B, score: 75 }
    - { class: Class B, score: 76 }
    - { class: Class B, score: 77 }
    - { class: Class B, score: 78 }
    - { class: Class B, score: 78 }
    - { class: Class B, score: 79 }
    - { class: Class B, score: 79 }
    - { class: Class B, score: 80 }
    - { class: Class B, score: 80 }
encoding: { x: class, y: score }
axes:
  y: { label: Exam score }
```

## Source

````rmd
```chart
type: violin
title: Both classes average 68, but class B is split in two
subtitle: Final exam scores of 36 students
data:
  inline:
    - { class: Class A, score: 52 }
    - { class: Class A, score: 55 }
    - { class: Class A, score: 58 }
    - { class: Class A, score: 60 }
    - { class: Class A, score: 62 }
    - { class: Class A, score: 64 }
    - { class: Class A, score: 65 }
    - { class: Class A, score: 67 }
    - { class: Class A, score: 68 }
    - { class: Class A, score: 68 }
    - { class: Class A, score: 69 }
    - { class: Class A, score: 71 }
    - { class: Class A, score: 72 }
    - { class: Class A, score: 74 }
    - { class: Class A, score: 76 }
    - { class: Class A, score: 78 }
    - { class: Class A, score: 81 }
    - { class: Class A, score: 84 }
    - { class: Class B, score: 55 }
    - { class: Class B, score: 56 }
    - { class: Class B, score: 57 }
    - { class: Class B, score: 57 }
    - { class: Class B, score: 58 }
    - { class: Class B, score: 58 }
    - { class: Class B, score: 59 }
    - { class: Class B, score: 60 }
    - { class: Class B, score: 62 }
    - { class: Class B, score: 75 }
    - { class: Class B, score: 76 }
    - { class: Class B, score: 77 }
    - { class: Class B, score: 78 }
    - { class: Class B, score: 78 }
    - { class: Class B, score: 79 }
    - { class: Class B, score: 79 }
    - { class: Class B, score: 80 }
    - { class: Class B, score: 80 }
encoding: { x: class, y: score }
axes:
  y: { label: Exam score }
```
````

## Fields that matter

- `type: violin` with `encoding.x` for the category and `encoding.y` for the value; each row is one observation
- `encoding.color` splits each category into groups side by side
- The shape is a Gaussian kernel density with Silverman's bandwidth, drawn from the smallest to the largest value; RichView computes it, and every shape uses one density scale
- The thick bar inside is the lower to upper quartile and the dot is the median
- A category with one value, or equal values, is a dot, not a shape
- `axes.y` sets `label`, `format`, `unit`, `min` and `max`; `style.orientation: horizontal` lays the categories down the page

## Interactions

- Hover or focus a violin to read its observations, maximum, quartiles, median and minimum. A dark outline traces the violin under the pointer.
- Click a legend entry to toggle a group when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.
