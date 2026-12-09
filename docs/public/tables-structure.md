---
title: Structure
description: Say how rows and columns belong together and the table organises itself.
styles: [scientific]
---

Groups over columns, stubs and sections over rows, a total at the foot and a pivot that lays all of it out from long data. Each part below has a live table, the source that makes it and one line to change. [The overview](https://richview.ai/docs/tables#what-every-part-is-called) names every part of a table.

## Put one heading over the columns that belong together

Matches and goals are two ideas, so the header says each of them once.

Adjacent columns with the same `group` share one heading over them. A sub-column's sort button and its download heading carry the group's name too.

```result table wide source=closed context=docs/public/examples/premier-league-2023-24
title: Without groups
description: Every heading has to say everything.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 6
sortable: false
filter: false
columns:
  - {key: pos, label: "#", stub: true}
  - {key: team, label: Team, stub: true}
  - {key: played, label: Played}
  - {key: won, label: Won}
  - {key: drawn, label: Drawn}
  - {key: lost, label: Lost}
  - {key: gf, label: Goals for}
  - {key: ga, label: Goals against}
  - {key: gd, label: Goal difference, decimals: 0, sign: always}
  - {key: pts, label: Points}
```
*Source: 2023-24 Premier League, Wikipedia, retrieved 8 December 2026; every row recomputed from the 380 match results at football-data.co.uk. Everton lost eight points and Nottingham Forest four.*

```result table wide context=docs/public/examples/premier-league-2023-24
title: With groups
description: Matches and goals each say it once.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 6
sortable: false
filter: false
columns:
  - {key: pos, label: "#", stub: true}
  - {key: team, label: Team, stub: true}
  - {key: played, label: P, group: Matches}
  - {key: won, label: W, group: Matches}
  - {key: drawn, label: D, group: Matches}
  - {key: lost, label: L, group: Matches}
  - {key: gf, label: For, group: Goals}
  - {key: ga, label: Against, group: Goals}
  - {key: gd, label: Diff, group: Goals, decimals: 0, sign: always}
  - {key: pts, label: Pts}
```
*Source: 2023-24 Premier League, Wikipedia, retrieved 8 December 2026; every row recomputed from the 380 match results at football-data.co.uk. Everton lost eight points and Nottingham Forest four.*

With `entities: true` each heading that names an entity takes the colour charts give it, in the order the names first appear, so a table and a chart of the same economies match.

```result table wide context=docs/public/examples/table-scopes
title: Three economies, side by side
description: GDP growth and inflation, percent a year.
data:
  csv: data/three-economies.csv
entities: true
columns:
  - {key: year, label: Year, stub: true, format: year}
  - {key: cz_growth, label: Czechia, group: GDP growth, decimals: 1, sign: always}
  - {key: de_growth, label: Germany, group: GDP growth, decimals: 1, sign: always}
  - {key: pl_growth, label: Poland, group: GDP growth, decimals: 1, sign: always}
  - {key: cz_inflation, label: Czechia, group: Inflation, decimals: 1}
  - {key: de_inflation, label: Germany, group: Inflation, decimals: 1}
  - {key: pl_inflation, label: Poland, group: Inflation, decimals: 1}
```
*Source: World Bank, World Development Indicators, indicators NY.GDP.MKTP.KD.ZG and FP.CPI.TOTL.ZG, retrieved 8 December 2026 (last updated 11 November 2026).*

```result chart context=docs/public/examples/table-scopes
type: line
title: GDP growth of the same three economies
data: { csv: data/three-growth.csv }
encoding: { x: year, y: growth, color: country }
axes:
  y: { label: GDP growth, unit: "%" }
```
*Source: World Bank, World Development Indicators, indicator NY.GDP.MKTP.KD.ZG, retrieved 8 December 2026 (last updated 11 November 2026).*

### Decisions

- **The heading says it once.** Matches and Goals each appear once, over four and three columns, so the column headings shrink to P, W, D, L and For, Against, Diff.
- **Groups follow the reader's questions.** Played, won, drawn and lost answer how a club did; goals for, against and the difference answer how it scored. Points stand alone because they decide the order.
- **The data keeps its own names.** The CSV says `played` and `gf`; `group` and `label` carry the presentation, so nothing is renamed for the page.

### Change this

Delete the three `group: Goals` lines: the goal columns lose their heading, and For, Against and Diff no longer say what they count.

The data: [the league table](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv), [three economies](https://richview.ai/docs/examples/table-scopes/data/three-economies.csv) and [their growth, long](https://richview.ai/docs/examples/table-scopes/data/three-growth.csv).

## Name a row with a stub, head a run of rows with a section

A stub prints a repeating label once for its rows. A section is a heading over them.

A `stub: true` column prints a value once for each run of rows that share it, with a firmer rule where the group changes. Stubs are row headings, so a screen reader names each cell by its row. A reader's sort runs within each group.

```result table wide source=closed context=docs/public/examples/anatomy
title: Region as a stub
description: A repeated region prints once for each run of rows.
data:
  csv: data/eight-economies.csv
columns:
  - {key: region, label: Region, stub: true}
  - {key: country, label: Country, stub: true}
  - {key: gdp_2024, label: GDP per person, unit: $, decimals: 0}
  - {key: growth, label: Growth, unit: "%", decimals: 1, sign: always}
  - {key: life, label: Life expectancy, decimals: 1}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026).*

`sections` names a column whose values become bands across the table, each over its rows, in the order the values first appear. The column leaves the headings; when a reader sorts across the sections it returns beside each row. Rows are never folded under "Show remaining rows" in a table with sections.

```result table wide context=docs/public/examples/anatomy
title: Region as a section
description: The same rows, with the region as a heading over each run.
data:
  csv: data/eight-economies.csv
sections: region
columns:
  - {key: region, label: Region}
  - {key: country, label: Country, stub: true}
  - {key: gdp_2024, label: GDP per person, unit: $, decimals: 0}
  - {key: growth, label: Growth, unit: "%", decimals: 1, sign: always}
  - {key: life, label: Life expectancy, decimals: 1}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026).*

### Decisions

- **A stub says whose row it is.** Country names are row headings, so a screen reader names every cell by its row, and a region that repeats prints once for each run.
- **A section says what the rows are.** Region is less a fact about a country than a heading over a few of them; as a section it stops costing a column.
- **Sorting stays inside the group.** A reader who sorts by GDP per person sorts within each region; sorting across the sections brings the region back beside each row.

### Change this

Replace `sections: region` with `stub: true` on the region column: the bands turn back into a column of names, printed once for each run of rows.

The data: [eight economies](https://richview.ai/docs/examples/anatomy/data/eight-economies.csv).

## Add up the table

One total row at the foot, for the columns you name.

`total` adds a row at the foot that sums the columns you list. `total: true` sums every numeric column except percentages and years, since rates and years do not add up, and says which it skipped. A table has one total row; for a subtotal under each group, use a pivot (below).

```result table wide context=docs/public/examples/big-tech
title: Big tech, a year of results
description: Each company's latest fiscal year, and its revenue in each of its last eight reported quarters.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: year_end, label: Fiscal year ends}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3}
  - {key: net_income, label: Net income, unit: $, format: number_compact, digits: 3}
  - {key: margin, label: Margin, unit: "%", decimals: 1}
  - {key: trend, label: Last 8 quarters, spark: {from: [q1, q2, q3, q4, q5, q6, q7, q8], dots: [last]}}
total: [revenue, net_income]
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026. Net income is the amount attributable to the company's shareholders. A fourth quarter is the fiscal year less its first nine months.*

### Decisions

- **Sum what adds up.** Revenue and net income are amounts, so they total; margin is a rate and is left out of the list.
- **Name the columns.** `total: [revenue, net_income]` says what is summed; `total: true` would skip the margin on its own but also sums any amount you did not mean.
- **One total, honestly.** The fiscal years end in different months, so the foot is a sum of seven companies' latest years, not of one calendar year; the column of year ends beside the names says so.

### Change this

Add `margin` to the `total` list: the foot sums seven margins into one figure above 200 percent, a total of rates.

The data: [Big tech](https://richview.ai/docs/examples/big-tech/data/big-tech.csv).

## Turn long data into the table

Keep one row for each observation and let the table lay it out.

`pivot` lays long rows out as a table: one row for each combination of `rows`, one column for each combination of `columns`, in the order the members first appear, each cell the `aggregate` of the rows that land in it. The `rows` dimensions become the stubs and the outer `columns` the column groups. A `columns` entry for a row dimension sets its heading, and one for the value column sets the format of every cell. Hover a cell to read how its number was made.

```result table wide source=closed context=docs/public/examples/growth-by-region
title: The data as it is kept
description: The first six of 120 rows, one for each country and year.
data:
  csv: data/growth-long.csv
max_rows: 6
filter: false
columns:
  - {key: region, label: Region}
  - {key: country, label: Country}
  - {key: year, label: Year, format: year}
  - {key: growth, label: GDP growth, unit: "%", decimals: 2}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026).*

```result table wide context=docs/public/examples/growth-by-region
title: GDP growth by region and year
description: Mean of the economies in each region.
data:
  csv: data/growth-long.csv
pivot: {rows: [region], columns: [year], value: growth, aggregate: mean, totals: both}
columns:
  - {key: region, label: Region}
  - {key: growth, decimals: 1, sign: always}
heat: diverging
heat_scale: table
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026). Means are unweighted.*

The default aggregate, `one`, takes exactly one row a cell and reports a second as an error, so a pivot never sums or averages without being asked. `sum`, `mean`, `median`, `min`, `max` and `count` aggregate. `totals` adds a total row, a total column or both, and `subtotals` a row after each outer row member; each aggregates the underlying rows, so the total of a mean is the mean of the rows, not of the cells. `spark` adds a last column that draws each row's cells, in column order, as a small chart: `type`, `dots` and a heading `label` ("Trend" by default).

Leave the aggregate out and the table tells you what to do. Each region holds several economies, so every cell has more than one row:

```text diagnostic
error table.pivot-duplicate: pivot cell 'Europe · 2019' gets more than one row, and the default aggregate `one` takes exactly one; the first row is shown
fix: Set pivot.aggregate to sum, mean, median, min, max or count, or add the dimension that tells the rows apart to pivot.rows or pivot.columns
```

### Decisions

- **Keep the data long.** One row for each country and year is how the data arrives and how a CSV stays tidy; the grid is a view of it, not a second copy.
- **Ask for the arithmetic.** The default aggregate refuses to sum or average unasked, so a pivot never changes a number silently; `mean` is a choice the author wrote down.
- **Totals come from the rows.** The Total column and row aggregate the underlying rows, so the total of a mean is the mean of the rows, not of the cells.

### Change this

Change `aggregate: mean` to `median`: every region cell and both totals follow, and the long data does not move.

The data: [growth, long](https://richview.ai/docs/examples/growth-by-region/data/growth-long.csv). With the region and the economy as two row dimensions and a subtotal for each region, it becomes [the 2020 shock and the rebound](https://richview.ai/docs/examples/growth-by-region/). A table `pivot` is the analysis table: several dimensions on each side, any aggregate, and every table feature on these pages. The [pivot chart](https://richview.ai/docs/charts/pivot) draws one row field against one column field as a summed matrix with its totals, in the chart's own figure.

Next: [Numbers](https://richview.ai/docs/tables-numbers), units, signs, digits and arrows.
