---
title: Funnel chart
description: Funnel chart for stages in order, each as wide as its value, with the share kept between stages.
styles: [scientific]
---

Use a funnel chart for stages that lose part of the quantity at each step, such as a signup flow.

```chart
type: funnel
title: One in five seedlings became an established tree
subtitle: Seedlings alive at each stage of the 2019 hillside planting
data:
  inline:
    - { stage: Planted, trees: 9600 }
    - { stage: First summer, trees: 6900 }
    - { stage: First winter, trees: 4700 }
    - { stage: Third year, trees: 3300 }
    - { stage: Established, trees: 2000 }
encoding: { x: stage, y: trees }
axes:
  y: { label: Trees }
```

## Source

````rmd
```chart
type: funnel
title: One in five seedlings became an established tree
subtitle: Seedlings alive at each stage of the 2019 hillside planting
data:
  inline:
    - { stage: Planted, trees: 9600 }
    - { stage: First summer, trees: 6900 }
    - { stage: First winter, trees: 4700 }
    - { stage: Third year, trees: 3300 }
    - { stage: Established, trees: 2000 }
encoding: { x: stage, y: trees }
axes:
  y: { label: Trees }
```
````

## Fields that matter

- `type: funnel` with `encoding.x` for the stage name and `encoding.y` for its value
- Stages run from top to bottom in source order
- There is no value axis; names stand at the left and values at the right of each band; `auto_annotations: false` leaves the values to the readout and gives their room to the stages
- A negative value, or text that is not a number, fails the chart instead of being drawn
- `encoding.facet` makes one funnel per value; `style.ratio` sets the width to height ratio and `style.facet_scale: free` gives each facet its own width scale

## Interactions

- Hover or focus a stage to read its value and its share; the pointer picks the band it is inside. A dark outline marks the stage under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
