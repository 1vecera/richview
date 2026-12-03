---
title: Bar chart
description: Bar chart for comparing values across discrete categories.
styles: [scientific]
---

Use a bar chart to compare a value across discrete categories, such as years, regions or products.

```chart
type: bar
title: Terminal 1 North kept passengers waiting twice the promised time
subtitle: Median security wait, Friday 6 to 9 am
data:
  inline:
    - { checkpoint: Terminal 1 North, minutes: 31 }
    - { checkpoint: Terminal 2 West, minutes: 14 }
    - { checkpoint: Terminal 1 South, minutes: 12 }
    - { checkpoint: Terminal 3, minutes: 11 }
    - { checkpoint: Terminal 2 East, minutes: 9 }
    - { checkpoint: Transfer hall, minutes: 7 }
    - { checkpoint: Fast track, minutes: 4 }
encoding: { x: checkpoint, y: minutes }
highlight: { by: checkpoint, include: [Terminal 1 North] }
annotations:
  - { kind: line, at: { y: 15 }, text: 15-minute promise }
axes: { y: { label: Median wait (minutes) } }
```

The highlight keeps one bar in colour, the rule marks the promise, and every bar prints its own value.

## Source

````rmd
```chart
type: bar
title: Terminal 1 North kept passengers waiting twice the promised time
subtitle: Median security wait, Friday 6 to 9 am
data:
  inline:
    - { checkpoint: Terminal 1 North, minutes: 31 }
    - { checkpoint: Terminal 2 West, minutes: 14 }
    - { checkpoint: Terminal 1 South, minutes: 12 }
    - { checkpoint: Terminal 3, minutes: 11 }
    - { checkpoint: Terminal 2 East, minutes: 9 }
    - { checkpoint: Transfer hall, minutes: 7 }
    - { checkpoint: Fast track, minutes: 4 }
encoding: { x: checkpoint, y: minutes }
highlight: { by: checkpoint, include: [Terminal 1 North] }
annotations:
  - { kind: line, at: { y: 15 }, text: 15-minute promise }
axes: { y: { label: Median wait (minutes) } }
```
````

## Fields that matter

- `type: bar` with `encoding.x` for the category and `encoding.y` for the value
- `encoding.color` groups bars by a second category
- `stack: true` stacks the groups of `encoding.color` instead of placing them side by side
- `style.orientation` is `auto` (default), `vertical` or `horizontal`
- `axes.y.label`, `format` and `unit` describe the value axis
- `axes.y.min` and `axes.y.max` fix the ends of the value axis
- `highlight` keeps the colour of the bars it names and draws the others in quiet ink
- `annotations` add a rule at a value, such as a target, or a note on a bar
- Each category and series slot takes one observation; repeats are rejected

Values appear automatically when complete text fits inside its own bar, or beside an ordinary bar without crossing ink. Large stacked parts use their raw part value; tiny parts stay unlabelled. The text matches the primary readout at the author’s precision. `auto_annotations: false` turns the values off.

## Interactions

- Point at a bar to read its value. A dark outline marks the bar and the other bars keep their colour. In a stacked chart the segment's series keeps its colour in every stack and the other series fade. Use the arrow keys to select a mark and see the same outline and readout.
- Click a legend entry to toggle a series when the chart has several.
- Open the Table view, Download PNG or CSV, or Expand the chart.

## Compare groups side by side

Separate bars give paid and free Fridays the same starting point in every row. Horizontal bars leave room for the names, and the highlight keeps the colours and values of the museum the title names.

```chart
type: bar
title: Free entry doubled Friday visits at the Maritime Museum
subtitle: Average visitors on a Friday, before and after entry became free
data:
  inline:
    - { museum: City Gallery, entry: Paid, visitors: 2400 }
    - { museum: City Gallery, entry: Free, visitors: 2900 }
    - { museum: Science Centre, entry: Paid, visitors: 1900 }
    - { museum: Science Centre, entry: Free, visitors: 2500 }
    - { museum: Natural History, entry: Paid, visitors: 1500 }
    - { museum: Natural History, entry: Free, visitors: 2100 }
    - { museum: Maritime Museum, entry: Paid, visitors: 600 }
    - { museum: Maritime Museum, entry: Free, visitors: 1250 }
encoding: { x: museum, y: visitors, color: entry }
style: { orientation: horizontal }
highlight: { by: museum, include: [Maritime Museum] }
axes: { y: { label: Visitors on a Friday } }
```

*Source: illustrative museum admission counts.*

## Show totals with stacked columns

Use vertical bars with `stack: true` when readers need the overall height of each column as well as its parts. The rule shows how close the total came to the limit. Hover a segment or open Table to inspect its own value.

```chart
type: bar
title: Weekend passes pushed the festival towards its licensed capacity
data:
  inline:
    - { year: "2021", ticket: Day ticket, sold: 9800 }
    - { year: "2021", ticket: Weekend pass, sold: 6200 }
    - { year: "2021", ticket: Camping pass, sold: 2100 }
    - { year: "2022", ticket: Day ticket, sold: 10400 }
    - { year: "2022", ticket: Weekend pass, sold: 9700 }
    - { year: "2022", ticket: Camping pass, sold: 3300 }
    - { year: "2023", ticket: Day ticket, sold: 10900 }
    - { year: "2023", ticket: Weekend pass, sold: 14200 }
    - { year: "2023", ticket: Camping pass, sold: 4800 }
    - { year: "2024", ticket: Day ticket, sold: 11200 }
    - { year: "2024", ticket: Weekend pass, sold: 19600 }
    - { year: "2024", ticket: Camping pass, sold: 6100 }
    - { year: "2025", ticket: Day ticket, sold: 11500 }
    - { year: "2025", ticket: Weekend pass, sold: 24300 }
    - { year: "2025", ticket: Camping pass, sold: 7400 }
encoding: { x: year, y: sold, color: ticket }
stack: true
style: { orientation: vertical }
annotations:
  - { kind: line, at: { y: 45000 }, text: Licensed capacity }
axes: { y: { label: Tickets sold, format: number_compact } }
```

*Source: illustrative festival box-office ledger.*
