---
title: Tables
description: The same numbers, as Markdown and as a table an analyst would sign.
styles: [scientific]
---

{{table-actions}}

{{docs-wide}}

::: columns {widths: 2-1}

::: column
```result table source=closed context=docs/public/examples/anatomy
title: Eight economies, 2024
description: GDP per person at purchasing power parity.
data:
  csv: data/eight-economies.csv
columns:
  - {key: country, label: Country, stub: true}
  - {key: gdp_2024, label: GDP per person, unit: $, decimals: 0, heat: true, heat_style: bar}
  - {key: trend, label: 2019 to 2024, spark: {from: [gdp_2019, gdp_2020, gdp_2021, gdp_2022, gdp_2023, gdp_2024], dots: [last]}}
  - {key: growth, label: Growth, unit: "%", decimals: 1, sign: always, arrows: true}
  - {key: life, label: Life expectancy, decimals: 1, heat: true, heat_style: text}
  - {key: net, label: Online, unit: "%", decimals: 0}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026.*
:::

::: column
**The same numbers as Markdown**

| Country | GDP per person | Growth |
| --- | --- | --- |
| Germany | 73957 | -0.5 |
| Czechia | 57625 | 1.25 |
| Japan | 54156 | -0.24 |
| India | 10719 | 7.1 |
| South Korea | 61051 | 2.0 |
| United States | 86170 | 2.79 |
| Brazil | 22371 | 3.42 |
| Nigeria | 9100 | 4.07 |
:::

:::

{{/docs-wide}}

## What every part is called

Every part of a table has a name, and the name is the field that sets it. Here is a table with every part in use, each part numbered. [Open its source](https://richview.ai/docs/examples/anatomy/report.rmd).

{{table-anatomy}}

**1** · `title`
: The caption above the table. It is also the table's accessible name.

**2** · `description`
: One small line under the title that says what the table holds.

**3** · `filter`
: A box that keeps the rows holding the typed text. It shows above ten rows, or when `filter: true` asks for it.

**4** · tools
: Download the table as CSV or Excel, and expand it to the report's full width.

**5** · `group`
: A label shared by adjacent columns, drawn once over them.

**6** · `sections`
: A column whose values become bands across the table, with their rows under each.

**7** · `stub: true`
: A leading column that names the row. A repeated value prints once for each run of rows.

**8** · `heat_style: bar`
: Heat as a data bar behind the number, its length running from zero.

**9** · `unit`
: A unit printed with each value: a currency sign before it, any other unit after it.

**10** · `spark`
: A small line chart drawn from other columns of the row.

**11** · `arrows`
: An arrow before each number by its sign. With `sign: always` the positive numbers carry a plus.

**12** · `mark`
: Emphasises the best value or the rows you match. Its `label` becomes the key under the table.

**13** · `total`
: A total row that sums the columns you list.

**14** · the source note
: An emphasised paragraph that starts with `Source:`, directly after the block.

## Gallery

Three tables to start from. Each opens with its source, its data to download, the decisions behind it and one line to change.

{{table-gallery}}

## Everything at once, and still calm

Twenty economies, nine columns and four regions, with every encoding in use and each column carrying only one: a bar for income, a line for its trend, an arrow for growth, colour on the numbers for life expectancy, one mark for the two highest inflation rates and a total for population. [Open the example](https://richview.ai/docs/examples/twenty-economies/) for the data and the decisions behind it.

{{table:twenty-economies}}

The same source in three styles. Only `styles:` in the frontmatter changes.

{{table-styles}}

## A few more capabilities, one at a time

Analysis reports carry their evidence in compact tables. A `table` block builds them from validated fields alone, so the same source renders the same table on screen, on a phone and on paper, in every style. The sections below show four capabilities, live, with invented numbers.

These pages go deeper, each on real data: [Build a table](https://richview.ai/docs/tables-build) adds one layer at a time, [Structure](https://richview.ai/docs/tables-structure) covers groups, stubs, sections, totals and pivots, [Numbers](https://richview.ai/docs/tables-numbers) units, signs, digits and arrows, [Emphasis](https://richview.ai/docs/tables-emphasis) marks, bands, heat, bars and sparklines, and [Readers and phone](https://richview.ai/docs/tables-readers) the reader's tools and the small screen.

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

## Sorting within sections or across them

Every heading sorts, a sub-column under a group too. In a table with [sections or row groups](https://richview.ai/docs/tables-structure#name-a-row-with-a-stub-head-a-run-of-rows-with-a-section) the rows sort within each, and while a reader sorts, a line under the tools says what the table is sorted by. Its switch, **Keep sections**, sorts across them all instead, with each row's section beside it. `sort` sets the author's order the same way: `sections: keep` (the default) or `flatten`.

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
