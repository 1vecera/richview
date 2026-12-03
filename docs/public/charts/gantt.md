---
title: Gantt chart
description: Gantt chart for a plan, with one bar per task from its start to its end on a time axis.
styles: [scientific]
---

Use a Gantt chart to show when each task of a plan runs and where tasks overlap.

```chart
type: gantt
title: Harvest, pressing and fermentation all crowd into September
subtitle: A vineyard's year from pruning to bottling
data:
  inline:
    - { task: Winter pruning, phase: Vines, start: 2025-01-08, end: 2025-02-28 }
    - { task: Tying the shoots, phase: Vines, start: 2025-04-14, end: 2025-05-30 }
    - { task: Leaf thinning, phase: Vines, start: 2025-06-09, end: 2025-07-18 }
    - { task: Netting against birds, phase: Vines, start: 2025-08-04, end: 2025-09-05 }
    - { task: Harvest, phase: Harvest, start: 2025-09-08, end: 2025-10-03 }
    - { task: Pressing, phase: Cellar, start: 2025-09-10, end: 2025-10-06 }
    - { task: Fermentation, phase: Cellar, start: 2025-09-12, end: 2025-11-14 }
    - { task: Barrel ageing, phase: Cellar, start: 2025-11-17, end: 2026-03-20 }
    - { task: Bottling, phase: Cellar, start: 2026-03-27, end: 2026-03-27 }
encoding: { label: task, start: start, end: end, color: phase }
```

## Source

````rmd
```chart
type: gantt
title: Harvest, pressing and fermentation all crowd into September
subtitle: A vineyard's year from pruning to bottling
data:
  inline:
    - { task: Winter pruning, phase: Vines, start: 2025-01-08, end: 2025-02-28 }
    - { task: Tying the shoots, phase: Vines, start: 2025-04-14, end: 2025-05-30 }
    - { task: Leaf thinning, phase: Vines, start: 2025-06-09, end: 2025-07-18 }
    - { task: Netting against birds, phase: Vines, start: 2025-08-04, end: 2025-09-05 }
    - { task: Harvest, phase: Harvest, start: 2025-09-08, end: 2025-10-03 }
    - { task: Pressing, phase: Cellar, start: 2025-09-10, end: 2025-10-06 }
    - { task: Fermentation, phase: Cellar, start: 2025-09-12, end: 2025-11-14 }
    - { task: Barrel ageing, phase: Cellar, start: 2025-11-17, end: 2026-03-20 }
    - { task: Bottling, phase: Cellar, start: 2026-03-27, end: 2026-03-27 }
encoding: { label: task, start: start, end: end, color: phase }
```
````

## Fields that matter

- `type: gantt` with `encoding.label` for the task, `encoding.start` and `encoding.end` for its bounds, and optional `encoding.color` for a group such as a phase
- Starts and ends are ISO dates or numbers, and both must be the same kind; the time axis follows the data
- Tasks keep the order of the source, from top to bottom; RichView does not sort them or move them
- A task that starts and ends at the same instant is a milestone, drawn as a diamond; a task that ends before it starts is an error
- A row without a label, a start or an end is left out and reported
- A panel takes at most 60 tasks; above that the chart is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count
- The duration in a readout is computed by RichView and marked as derived
- `encoding.facet` makes one Gantt chart per value on a shared time axis; `axes.x.label` titles the time axis

## Interactions

- Hover or focus a bar to read the task, its start, end and duration. A dark outline marks the bar under the pointer.
- Click a legend entry to remove a group of tasks and back.
- Zoom the time axis to look at part of the plan.
- Open the Table view, Download PNG or CSV, or Expand the chart.
