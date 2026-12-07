---
title: Dense tables
description: Column groups, row groups, sections, formats per row, marks, icons, heat on any scale and pivots from long data, for the compact tables analysis reports live on.
styles: [scientific]
---

Analysis reports carry their evidence in compact tables: a measure in every row, models across the top, the best value marked, the gains shaded. A RichView `table` block builds them from validated fields alone, so the same source renders the same table on screen, on a phone and on paper, in every style. Each section below shows one capability live, with its source. The numbers are invented.

## The whole table

Column groups over the models, the measure printed once for its depths, a number format for each measure, the best value of each row marked for each customer group, and one line under the title that says what the numbers are.

```table
title: Accuracy of the models
description: Mean over four test weeks; runs averaged first. Higher is better.
data:
  inline:
    - {measure: NDCG, depth: top 10, u_pop: 0.0594, u_cur: 0.0546, u_new: 0.1392, a_pop: 0.228, a_cur: 0.2435, a_new: 0.3809}
    - {measure: NDCG, depth: top 100, u_pop: 0.0847, u_cur: 0.0809, u_new: 0.1945, a_pop: 0.2807, a_cur: 0.2851, a_new: 0.451}
    - {measure: hit rate, depth: top 10, u_pop: 0.2489, u_cur: 0.2371, u_new: 0.562, a_pop: 0.94, a_cur: 0.95, a_new: 0.96}
    - {measure: hit rate, depth: top 100, u_pop: 0.4521, u_cur: 0.4159, u_new: 0.96, a_pop: 0.94, a_cur: 0.95, a_new: 0.96}
    - {measure: recall, depth: top 10, u_pop: 0.0587, u_cur: 0.0545, u_new: 0.1364, a_pop: 0.2384, a_cur: 0.2383, a_new: 0.3859}
    - {measure: recall, depth: top 100, u_pop: 0.1513, u_cur: 0.1384, u_new: 0.346, a_pop: 0.3603, a_cur: 0.3741, a_new: 0.5964}
columns:
  - {key: measure, label: Measure, stub: true}
  - {key: depth, label: Depth, stub: true}
  - {key: u_pop, label: baseline, group: New customers}
  - {key: u_cur, label: current, group: New customers}
  - {key: u_new, label: candidate, group: New customers}
  - {key: a_pop, label: baseline, group: All customers}
  - {key: a_cur, label: current, group: All customers}
  - {key: a_new, label: candidate, group: All customers}
entities: true
rows:
  - {match: {measure: [hit rate, recall]}, format: percent, decimals: 1}
  - {match: {measure: NDCG}, decimals: 4}
mark:
  - {best: max, scale: [row, group], label: "the best value in the row, for each customer group"}
```

*Source: illustrative data.*

A table with column groups, stubs, sections or a pivot is set compact: the numbers at the small size, tight rows, short labels on one line. `density: regular` keeps the usual spacing, and `density: compact` makes any table compact. On a phone the outer stubs fold into the innermost one, which stays in place while the numbers scroll sideways.

## A line under the title

`description` is one small line under the title that says what the table holds. It is part of the table's accessible description. A note under the table is still a source note: an emphasised paragraph that starts with `Note:` or `Source:` directly after the block.

```table
title: Catalogue reach
description: Share of the catalogue that at least one model offers.
data:
  inline:
    - {depth: top 10, baseline: 0.007, candidate: 0.141}
    - {depth: top 100, baseline: 0.023, candidate: 0.198}
columns:
  - {key: depth, label: Depth}
  - {key: baseline, format: percent, decimals: 1}
  - {key: candidate, format: percent, decimals: 1}
```

*Source: illustrative data.*

## Column groups

Adjacent columns with the same `group` share one heading over them. With `entities: true` each heading that names an entity takes the colour charts give it, in the order the names first appear, so a table and a chart of the same models match. A sub-column's sort button and its download heading carry the group's name too.

```table
title: Hits by model
data:
  inline:
    - {measure: hits, u_pop: 342750, u_new: 562498, a_pop: 2157458, a_new: 2715738}
    - {measure: customers with a hit, u_pop: 77, u_new: 1334, a_pop: 422, a_new: 2488}
columns:
  - {key: measure, label: Measure}
  - {key: u_pop, label: baseline, group: New customers}
  - {key: u_new, label: candidate, group: New customers}
  - {key: a_pop, label: baseline, group: All customers}
  - {key: a_new, label: candidate, group: All customers}
entities: true
```

*Source: illustrative data.*

## Row groups

A `stub: true` column prints a value once for each run of rows that share it, with a firmer rule where the group changes. Stubs are row headings, so a screen reader names each cell by its row. A reader's sort runs within each group.

```table
title: Accuracy at two depths
data:
  inline:
    - {measure: NDCG, depth: top 10, baseline: 0.0594, candidate: 0.1392}
    - {measure: NDCG, depth: top 100, baseline: 0.0847, candidate: 0.1945}
    - {measure: hit rate, depth: top 10, baseline: 0.2489, candidate: 0.562}
    - {measure: hit rate, depth: top 100, baseline: 0.4521, candidate: 0.96}
    - {measure: recall, depth: top 10, baseline: 0.0587, candidate: 0.1364}
    - {measure: recall, depth: top 100, baseline: 0.1513, candidate: 0.346}
columns:
  - {key: measure, label: Measure, stub: true}
  - {key: depth, label: Depth, stub: true}
  - {key: baseline, decimals: 4}
  - {key: candidate, decimals: 4}
```

*Source: illustrative data.*

## Sections

`sections` names a column whose values become bands across the table, each over its rows, in the order the values first appear. The column leaves the headings; when a reader sorts across the sections it returns beside each row. Rows are never folded under "Show remaining rows" in a table with sections.

```table
title: Gain of the candidate over the current version, by customer group
data:
  inline:
    - {section: Account age, group: under 1 month, share: 0.071, ndcg: 0.059, hit: 22.1, recall: 14.1}
    - {section: Account age, group: 1 to 6 months, share: 0.269, ndcg: 0.0507, hit: 18.9, recall: 11.6}
    - {section: Account age, group: 6 to 24 months, share: 0.287, ndcg: 0.0461, hit: 16.3, recall: 9.7}
    - {section: Account age, group: over 2 years, share: 0.373, ndcg: 0.0344, hit: 10.3, recall: 6.6}
    - {section: Plan, group: "Basic", share: 0.203, ndcg: 0.06, hit: 23.4, recall: 14.4}
    - {section: Plan, group: "Standard", share: 0.393, ndcg: 0.048, hit: 17.1, recall: 10.2}
    - {section: Plan, group: "Premium", share: 0.404, ndcg: 0.035, hit: 10.8, recall: 7.3}
    - {section: Device, group: phone, share: 0.897, ndcg: 0.0604, hit: 23.1, recall: 14.7}
    - {section: Device, group: TV, share: 0.103, ndcg: 0.0466, hit: -1.3, recall: -1.3}
sections: section
columns:
  - {key: section, label: Breakdown}
  - {key: group, label: Group, stub: true}
  - {key: share, label: Share of customers, format: percent, decimals: 1}
  - {key: ndcg, label: NDCG, decimals: 4, sign: always}
  - {key: hit, label: hit rate (points), decimals: 1, sign: always}
  - {key: recall, label: recall (points), decimals: 1, sign: always}
```

*Source: illustrative data.*

## Sorting within sections or across them

Every heading sorts, a sub-column under a group too. In a table with sections or row groups the rows sort within each, and while a reader sorts, a line under the tools says what the table is sorted by. Its switch, **Keep sections**, sorts across them all instead, with each row's section beside it. `sort` sets the author's order the same way: `sections: keep` (the default) or `flatten`.

```table
title: Groups ranked by their hit-rate gain
data:
  inline:
    - {section: Account age, group: under 1 month, share: 0.071, ndcg: 0.059, hit: 22.1, recall: 14.1}
    - {section: Account age, group: 1 to 6 months, share: 0.269, ndcg: 0.0507, hit: 18.9, recall: 11.6}
    - {section: Account age, group: 6 to 24 months, share: 0.287, ndcg: 0.0461, hit: 16.3, recall: 9.7}
    - {section: Account age, group: over 2 years, share: 0.373, ndcg: 0.0344, hit: 10.3, recall: 6.6}
    - {section: Plan, group: "Basic", share: 0.203, ndcg: 0.06, hit: 23.4, recall: 14.4}
    - {section: Plan, group: "Standard", share: 0.393, ndcg: 0.048, hit: 17.1, recall: 10.2}
    - {section: Plan, group: "Premium", share: 0.404, ndcg: 0.035, hit: 10.8, recall: 7.3}
    - {section: Device, group: phone, share: 0.897, ndcg: 0.0604, hit: 23.1, recall: 14.7}
    - {section: Device, group: TV, share: 0.103, ndcg: 0.0466, hit: -1.3, recall: -1.3}
sections: section
columns:
  - {key: section, label: Breakdown}
  - {key: group, label: Group, stub: true}
  - {key: hit, label: hit rate (points), decimals: 1, sign: always}
sort: {key: hit, dir: desc, sections: keep}
```

*Source: illustrative data.*

## A number format for each row

When each row holds a different measure, `rows` formats the rows a rule matches: `match` names a column and the value or values it must hold, and the rule's `format`, `decimals`, `digits`, `unit`, `sign` and `arrows` take the place of the column's. A row two rules match takes the first, and `check` says so.

```table
title: Reach, rating and coverage of the models
data:
  inline:
    - {measure: reach, pop: 524241.4, cur: 49993.2, new: 228256.9}
    - {measure: rating, pop: 2.58912, cur: 9.6331, new: 5.22217}
    - {measure: coverage, pop: 0.026, cur: 1.0, new: 0.549}
columns:
  - {key: measure, label: Measure}
  - {key: pop, label: baseline}
  - {key: cur, label: current}
  - {key: new, label: candidate}
rows:
  - {match: {measure: reach}, decimals: 0}
  - {match: {measure: rating}, decimals: 3}
  - {match: {measure: coverage}, format: percent, decimals: 1}
```

*Source: illustrative data.*

## One set of scopes for heat and marks

Heat and marks compare cells within a scope, and both name it with the same words. `heat_scale` sets which cells share one heat range; a mark's `scale` sets which cells compete for `best`.

| Scope | The cells it compares |
| --- | --- |
| `table` | every value cell in the table |
| `group` | each column group, across all its rows |
| `column` | each column |
| `row` | each row |
| `section` | each section, or each row group of the stubs in a table without sections |

A list compares within each of its scopes at once: `[row, group]` is each row within each column group, `[column, section]` each column within each section. Heat takes `column` unless the author names one; a mark takes `row`.

## Highlight the best values

`mark` emphasises cells. `best: max` or `min` marks the highest or lowest value the cells of each scope show, and `top: 3` the three highest or lowest; values that show the same number are all marked. `where` marks the value cells of the rows it matches, and `columns` limits a rule to the columns it names.

`emphasis` decides how a marked value looks: `bold`, `italic`, `background` (the style's mark tint behind it) or a list of them; the default is `[bold, background]`, and `[]` leaves only an `icon`. The icons are `up`, `down`, `dot`, `star`, `check`, `cross`, `flag` and `warning`. Each `label` becomes a key under the table and is read after each marked value.

`arrows: true` puts an arrow before each number by its sign, in the style's good and bad colours; `arrows: inverse` when down is good.

```table
title: Gain over the current version
data:
  inline:
    - {group: under 1 month, ndcg: 0.059, hit: 22.1}
    - {group: 1 to 6 months, ndcg: 0.0507, hit: 18.9}
    - {group: 6 to 24 months, ndcg: 0.0461, hit: 16.3}
    - {group: over 2 years, ndcg: 0.0344, hit: 10.3}
    - {group: phone, ndcg: 0.0604, hit: 23.1}
    - {group: TV, ndcg: 0.0466, hit: -1.3}
columns:
  - {key: group, label: Group, stub: true}
  - {key: ndcg, label: NDCG, decimals: 4, sign: always}
  - {key: hit, label: hit rate (points), decimals: 1, sign: always, arrows: true}
mark:
  - {best: max, scale: column, columns: [ndcg], label: largest NDCG gain}
  - {where: {group: TV}, icon: flag, emphasis: [], label: under review}
```

*Source: illustrative data.*

The three largest gains of each measure, its column group, in italics on the tint:

```table
title: The three largest gains of each measure
data:
  inline:
    - {group: under 1 month, n10: 0.059, n100: 0.0885, h10: 22.1, h100: 17.7}
    - {group: 1 to 6 months, n10: 0.0507, n100: 0.0761, h10: 18.9, h100: 15.1}
    - {group: 6 to 24 months, n10: 0.0461, n100: 0.0692, h10: 16.3, h100: 13.0}
    - {group: over 2 years, n10: 0.0344, n100: 0.0516, h10: 10.3, h100: 8.2}
    - {group: "Basic", n10: 0.06, n100: 0.09, h10: 23.4, h100: 18.7}
    - {group: "Standard", n10: 0.048, n100: 0.072, h10: 17.1, h100: 13.7}
    - {group: "Premium", n10: 0.035, n100: 0.0525, h10: 10.8, h100: 8.6}
    - {group: phone, n10: 0.0604, n100: 0.0906, h10: 23.1, h100: 18.5}
    - {group: TV, n10: 0.0466, n100: 0.0699, h10: -1.3, h100: -1.0}
columns:
  - {key: group, label: Group, stub: true}
  - {key: n10, label: top 10, group: NDCG, decimals: 4}
  - {key: n100, label: top 100, group: NDCG, decimals: 4}
  - {key: h10, label: top 10, group: hit rate (points), decimals: 1}
  - {key: h100, label: top 100, group: hit rate (points), decimals: 1}
mark:
  - {best: max, scale: group, top: 3, emphasis: [italic, background], label: three largest of the measure}
```

*Source: illustrative data.*

## Bands behind whole columns and rows

`highlight` lays a light band in the style's accent behind whole columns, from the heading through any group heading the columns fill alone to the last row: `columns` names them, `group` takes a column group. `where` bands the rows it matches, and `section` a whole section. A marked cell inside a band keeps its mark, and each `label` becomes a key.

```table
title: Accuracy, with the candidate model banded
data:
  inline:
    - {measure: NDCG, depth: top 10, u_pop: 0.0594, u_cur: 0.0546, u_new: 0.1392, a_pop: 0.228, a_cur: 0.2435, a_new: 0.3809}
    - {measure: NDCG, depth: top 100, u_pop: 0.0847, u_cur: 0.0809, u_new: 0.1945, a_pop: 0.2807, a_cur: 0.2851, a_new: 0.451}
    - {measure: hit rate, depth: top 10, u_pop: 0.2489, u_cur: 0.2371, u_new: 0.562, a_pop: 0.94, a_cur: 0.95, a_new: 0.96}
    - {measure: hit rate, depth: top 100, u_pop: 0.4521, u_cur: 0.4159, u_new: 0.96, a_pop: 0.94, a_cur: 0.95, a_new: 0.96}
    - {measure: recall, depth: top 10, u_pop: 0.0587, u_cur: 0.0545, u_new: 0.1364, a_pop: 0.2384, a_cur: 0.2383, a_new: 0.3859}
    - {measure: recall, depth: top 100, u_pop: 0.1513, u_cur: 0.1384, u_new: 0.346, a_pop: 0.3603, a_cur: 0.3741, a_new: 0.5964}
columns:
  - {key: measure, label: Measure, stub: true}
  - {key: depth, label: Depth, stub: true}
  - {key: u_pop, label: baseline, group: New customers}
  - {key: u_cur, label: current, group: New customers}
  - {key: u_new, label: candidate, group: New customers}
  - {key: a_pop, label: baseline, group: All customers}
  - {key: a_cur, label: current, group: All customers}
  - {key: a_new, label: candidate, group: All customers}
rows:
  - {match: {measure: [hit rate, recall]}, format: percent, decimals: 1}
  - {match: {measure: NDCG}, decimals: 4}
highlight:
  - {columns: [u_new, a_new], label: the candidate model}
mark:
  - {best: max, scale: [row, group], emphasis: bold}
legend: none
```

*Source: illustrative data.*

## Heat on any scale

`heat` on a column, or on the table for every numeric column, shades each cell by its value: `true` or `sequential` from the lowest to the highest, `diverging` by the distance from zero on both sides. `heat_scale` takes the scopes above. The shade is the style's own heat colour, capped where the number keeps its contrast, and every number stays printed.

`heat_style` decides how heat shows, for the table or for one column: `background` (the default) shades the cell, `bar` draws a data bar behind the number, as a spreadsheet does, and `text` colours the number itself. A bar's length runs from zero on the scope's scale, so a value twice as large draws a bar twice as long; zero sits at its place between the scope's lowest and highest values, at the cell's start when none is negative, and a bar grows rightwards from it above zero and leftwards below, in the below-zero colour.

Under the table one short grey phrase says what the heat means, such as "A stronger shade is higher, in each row". `legend: full` adds a ramp from low to high, and `legend: none` leaves the line out.

```table
title: Gains, shaded on one scale for each measure
data:
  inline:
    - {group: under 1 month, n10: 0.059, n100: 0.0885, h10: 22.1, h100: 17.7}
    - {group: 1 to 6 months, n10: 0.0507, n100: 0.0761, h10: 18.9, h100: 15.1}
    - {group: 6 to 24 months, n10: 0.0461, n100: 0.0692, h10: 16.3, h100: 13.0}
    - {group: over 2 years, n10: 0.0344, n100: 0.0516, h10: 10.3, h100: 8.2}
    - {group: "Basic", n10: 0.06, n100: 0.09, h10: 23.4, h100: 18.7}
    - {group: "Standard", n10: 0.048, n100: 0.072, h10: 17.1, h100: 13.7}
    - {group: "Premium", n10: 0.035, n100: 0.0525, h10: 10.8, h100: 8.6}
    - {group: phone, n10: 0.0604, n100: 0.0906, h10: 23.1, h100: 18.5}
    - {group: TV, n10: 0.0466, n100: 0.0699, h10: -1.3, h100: -1.0}
columns:
  - {key: group, label: Group, stub: true}
  - {key: n10, label: top 10, group: NDCG, decimals: 4}
  - {key: n100, label: top 100, group: NDCG, decimals: 4}
  - {key: h10, label: top 10, group: hit rate (points), decimals: 1}
  - {key: h100, label: top 100, group: hit rate (points), decimals: 1}
heat: diverging
heat_scale: group
```

*Source: illustrative data.*

The same gains as data bars, one scale for each column:

```table
title: Gains as bars
data:
  inline:
    - {group: under 1 month, n10: 0.059, n100: 0.0885, h10: 22.1, h100: 17.7}
    - {group: 1 to 6 months, n10: 0.0507, n100: 0.0761, h10: 18.9, h100: 15.1}
    - {group: 6 to 24 months, n10: 0.0461, n100: 0.0692, h10: 16.3, h100: 13.0}
    - {group: over 2 years, n10: 0.0344, n100: 0.0516, h10: 10.3, h100: 8.2}
    - {group: "Basic", n10: 0.06, n100: 0.09, h10: 23.4, h100: 18.7}
    - {group: "Standard", n10: 0.048, n100: 0.072, h10: 17.1, h100: 13.7}
    - {group: "Premium", n10: 0.035, n100: 0.0525, h10: 10.8, h100: 8.6}
    - {group: phone, n10: 0.0604, n100: 0.0906, h10: 23.1, h100: 18.5}
    - {group: TV, n10: 0.0466, n100: 0.0699, h10: -1.3, h100: -1.0}
columns:
  - {key: group, label: Group, stub: true}
  - {key: n10, label: top 10, group: NDCG, decimals: 4}
  - {key: n100, label: top 100, group: NDCG, decimals: 4}
  - {key: h10, label: top 10, group: hit rate (points), decimals: 1}
  - {key: h100, label: top 100, group: hit rate (points), decimals: 1}
heat: diverging
heat_style: bar
```

*Source: illustrative data.*

Shaded across each row within each column group, the accuracy table shows which model leads where; its numbers take the heat colour instead of a background:

```table
title: Accuracy, coloured within each row
data:
  inline:
    - {measure: NDCG, depth: top 10, u_pop: 0.0594, u_cur: 0.0546, u_new: 0.1392, a_pop: 0.228, a_cur: 0.2435, a_new: 0.3809}
    - {measure: NDCG, depth: top 100, u_pop: 0.0847, u_cur: 0.0809, u_new: 0.1945, a_pop: 0.2807, a_cur: 0.2851, a_new: 0.451}
    - {measure: hit rate, depth: top 10, u_pop: 0.2489, u_cur: 0.2371, u_new: 0.562, a_pop: 0.94, a_cur: 0.95, a_new: 0.96}
    - {measure: hit rate, depth: top 100, u_pop: 0.4521, u_cur: 0.4159, u_new: 0.96, a_pop: 0.94, a_cur: 0.95, a_new: 0.96}
    - {measure: recall, depth: top 10, u_pop: 0.0587, u_cur: 0.0545, u_new: 0.1364, a_pop: 0.2384, a_cur: 0.2383, a_new: 0.3859}
    - {measure: recall, depth: top 100, u_pop: 0.1513, u_cur: 0.1384, u_new: 0.346, a_pop: 0.3603, a_cur: 0.3741, a_new: 0.5964}
columns:
  - {key: measure, label: Measure, stub: true}
  - {key: depth, label: Depth, stub: true}
  - {key: u_pop, label: baseline, group: New customers}
  - {key: u_cur, label: current, group: New customers}
  - {key: u_new, label: candidate, group: New customers}
  - {key: a_pop, label: baseline, group: All customers}
  - {key: a_cur, label: current, group: All customers}
  - {key: a_new, label: candidate, group: All customers}
rows:
  - {match: {measure: [hit rate, recall]}, format: percent, decimals: 1}
  - {match: {measure: NDCG}, decimals: 4}
heat: true
heat_scale: [row, group]
heat_style: text
```

*Source: illustrative data.*

## Sparklines

A column with `spark` draws each row's values from other columns as a small chart: `from` names the columns in order, `type` is `line` (the default) or `bar`, and `dots` marks the `min`, `max` and `last` values, by default the last. It needs no data of its own and is drawn in the style's first series colour. A screen reader hears the first and last values with the low and high, the sort uses the last value, and the downloads carry every value at the column's precision. A pivot draws one per row with `spark` (see below).

```table
title: Weekly hit rate by customer group
description: Points; the last week is the latest test.
data:
  inline:
    - {group: under 1 month, w1: 18.2, w2: 19.5, w3: 21.0, w4: 22.1}
    - {group: 1 to 6 months, w1: 17.0, w2: 17.4, w3: 18.1, w4: 18.9}
    - {group: 6 to 24 months, w1: 16.8, w2: 16.1, w3: 16.5, w4: 16.3}
    - {group: over 2 years, w1: 12.2, w2: 11.4, w3: 10.9, w4: 10.3}
    - {group: TV, w1: 1.2, w2: 0.4, w3: -0.6, w4: -1.3}
columns:
  - {key: group, label: Group, stub: true}
  - {key: trend, label: Trend, decimals: 1, spark: {from: [w1, w2, w3, w4], dots: [min, max, last]}}
  - {key: w4, label: Latest week, decimals: 1}
```

*Source: illustrative data.*

## Pivot tables from long data

`pivot` lays long rows out as a table: one row for each combination of `rows`, one column for each combination of `columns`, in the order the members first appear, each cell the `aggregate` of the rows that land in it. The `rows` dimensions become the stubs and the outer `columns` the column groups. A `columns` entry for a row dimension sets its heading, and one for the value column sets the format of every cell. Hover a cell to read how its number was made.

The default aggregate, `one`, takes exactly one row a cell and reports a second as an error, so a pivot never sums or averages without being asked. `sum`, `mean`, `median`, `min`, `max` and `count` aggregate. `totals` adds a total row, a total column or both, and `subtotals` a row after each outer row member; each aggregates the underlying rows, so the total of a mean is the mean of the rows, not of the cells. `spark` adds a last column that draws each row's cells, in column order, as a small chart: `type`, `dots` and a heading `label` ("Trend" by default).

```table
title: Accuracy, from one row per run
description: Mean of the two runs in each cell.
data:
  inline:
    - {measure: NDCG, depth: top 10, scope: New customers, model: baseline, run: 1, value: 0.0606}
    - {measure: NDCG, depth: top 10, scope: New customers, model: baseline, run: 2, value: 0.0582}
    - {measure: NDCG, depth: top 10, scope: New customers, model: candidate, run: 1, value: 0.142}
    - {measure: NDCG, depth: top 10, scope: New customers, model: candidate, run: 2, value: 0.1364}
    - {measure: NDCG, depth: top 10, scope: All customers, model: baseline, run: 1, value: 0.2326}
    - {measure: NDCG, depth: top 10, scope: All customers, model: baseline, run: 2, value: 0.2234}
    - {measure: NDCG, depth: top 10, scope: All customers, model: candidate, run: 1, value: 0.3885}
    - {measure: NDCG, depth: top 10, scope: All customers, model: candidate, run: 2, value: 0.3733}
    - {measure: NDCG, depth: top 100, scope: New customers, model: baseline, run: 1, value: 0.0864}
    - {measure: NDCG, depth: top 100, scope: New customers, model: baseline, run: 2, value: 0.083}
    - {measure: NDCG, depth: top 100, scope: New customers, model: candidate, run: 1, value: 0.1984}
    - {measure: NDCG, depth: top 100, scope: New customers, model: candidate, run: 2, value: 0.1906}
    - {measure: NDCG, depth: top 100, scope: All customers, model: baseline, run: 1, value: 0.2863}
    - {measure: NDCG, depth: top 100, scope: All customers, model: baseline, run: 2, value: 0.2751}
    - {measure: NDCG, depth: top 100, scope: All customers, model: candidate, run: 1, value: 0.46}
    - {measure: NDCG, depth: top 100, scope: All customers, model: candidate, run: 2, value: 0.442}
    - {measure: hit rate, depth: top 10, scope: New customers, model: baseline, run: 1, value: 0.2539}
    - {measure: hit rate, depth: top 10, scope: New customers, model: baseline, run: 2, value: 0.2439}
    - {measure: hit rate, depth: top 10, scope: New customers, model: candidate, run: 1, value: 0.5732}
    - {measure: hit rate, depth: top 10, scope: New customers, model: candidate, run: 2, value: 0.5508}
    - {measure: hit rate, depth: top 10, scope: All customers, model: baseline, run: 1, value: 0.9588}
    - {measure: hit rate, depth: top 10, scope: All customers, model: baseline, run: 2, value: 0.9212}
    - {measure: hit rate, depth: top 10, scope: All customers, model: candidate, run: 1, value: 0.9792}
    - {measure: hit rate, depth: top 10, scope: All customers, model: candidate, run: 2, value: 0.9408}
    - {measure: hit rate, depth: top 100, scope: New customers, model: baseline, run: 1, value: 0.4611}
    - {measure: hit rate, depth: top 100, scope: New customers, model: baseline, run: 2, value: 0.4431}
    - {measure: hit rate, depth: top 100, scope: New customers, model: candidate, run: 1, value: 0.9792}
    - {measure: hit rate, depth: top 100, scope: New customers, model: candidate, run: 2, value: 0.9408}
    - {measure: hit rate, depth: top 100, scope: All customers, model: baseline, run: 1, value: 0.9588}
    - {measure: hit rate, depth: top 100, scope: All customers, model: baseline, run: 2, value: 0.9212}
    - {measure: hit rate, depth: top 100, scope: All customers, model: candidate, run: 1, value: 0.9792}
    - {measure: hit rate, depth: top 100, scope: All customers, model: candidate, run: 2, value: 0.9408}
pivot: {rows: [measure, depth], columns: [scope, model], value: value, aggregate: mean}
columns:
  - {key: measure, label: Measure}
  - {key: depth, label: Depth}
  - {key: value, decimals: 4}
entities: model
mark:
  - {best: max, scale: [row, group], label: "the best value in the row, for each customer group"}
```

*Source: illustrative data.*

A table `pivot` is the analysis table: several dimensions on each side, any aggregate, and every table feature above. The [pivot chart](https://richview.ai/docs/charts/pivot) draws one row field against one column field as a summed matrix with its totals, in the chart's own figure.

## Where the colours come from

Every colour in a table is the style's own, so a brand colour or a dark scheme changes them all together:

- **Heat** is the colour the style's heatmap charts use (`chart.ramp`), mixed into the page only as far as the number keeps 7:1 contrast; below zero it takes the style's negative ramp (`chart.negative-ramp`). A data bar is the same shade, and coloured numbers hold 4.5:1 against the page.
- **A mark's tint** is the style's colour for good news (`up`), mixed 60 % into the page and capped like heat.
- **A band** is the style's accent, mixed lightly into the page, so a mark inside it still stands out.
- **Entity headings** take the series colours charts give the same names, in the order they first appear.
- **Arrows** use the style's colours for good and bad news (`up` and `down`).
- **Sparklines** draw in the style's first series colour.
