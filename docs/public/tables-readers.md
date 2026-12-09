---
title: Readers and phone
description: Let the reader sort, filter, fold, download and expand the table, on a phone too.
styles: [scientific]
---

You give the reader the tools to find a row in a long table, and keep the key column in sight on a phone. Each part below has a live table, the source that makes it and one line to change.

## Give the reader a filter, a sort, a fold and a download

Twenty teams are too many to scan for one club, so the table carries its own tools.

- **Sort** by any heading. `sortable: false` keeps the order you wrote.
- **Filter** with a box that keeps the rows holding the typed text. It shows above 10 rows, and `filter: true` or `false` decides.
- **Fold** the rows past `max_rows` under a summary line the reader opens.
- **Download** the table as CSV and Excel, and **expand** it to the width of the window.

Try it: type `ham` in the filter box.

```result table wide context=docs/public/examples/premier-league-2023-24
title: Find a club in the 2023-24 Premier League
description: Twenty teams, folded after eight rows. Sort by a heading, filter by a name, or open the summary for the rest.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 8
filter: true
columns:
  - {key: pos, label: "#"}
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

### Decisions

- **Twenty rows earn the tools.** The filter box appears by default above 10 rows, so a reader who came for one club types its name instead of scanning the table.
- **Fold after eight.** `max_rows: 8` shows the top of the league and folds the other twelve under a summary line the reader opens.
- **Sort and filter reach the folded rows.** Sorting by Pts brings Sheffield United, from the fold, to the top, and the filter finds Fulham and West Ham United there.
- **One stub, so the sort moves rows.** A reader's sort runs within the groups the leading stub makes, so a position stub in front of the team would make every row a group of its own and move nothing; here the position is a plain column.

### Change this

Set `filter: false`: the box goes, and a reader who wants one club opens the summary and scrolls.

The data: [the league table](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv).

## Put the column that decides the order beside the name

On a phone the stubs fold into one, the stub stays in sight and the numbers scroll sideways.

So put the key column right after the stub. In the league table that is Points: at the end it sits off screen on a phone, and the order of the league is the one thing the reader came for.

```result table wide context=docs/public/examples/premier-league-2023-24
title: Points beside the team
description: The column that decides the order comes first, so it stays in sight on a phone.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 6
sortable: false
filter: false
columns:
  - {key: pos, label: "#", stub: true}
  - {key: team, label: Team, stub: true}
  - {key: pts, label: Pts}
  - {key: played, label: P, group: Matches}
  - {key: won, label: W, group: Matches}
  - {key: drawn, label: D, group: Matches}
  - {key: lost, label: L, group: Matches}
  - {key: gf, label: For, group: Goals}
  - {key: ga, label: Against, group: Goals}
  - {key: gd, label: Diff, group: Goals, decimals: 0, sign: always}
```
*Source: 2023-24 Premier League, Wikipedia, retrieved 8 December 2026; every row recomputed from the 380 match results at football-data.co.uk. Everton lost eight points and Nottingham Forest four.*

### Decisions

- **Points follow the name.** A reader on a phone reads the order without scrolling sideways, and scrolls only for the matches behind it.
- **The stub stays.** Position and team are the row's name, so they remain in sight while the rest of the row scrolls.
- **One column before the scroll.** Only Points must be read at a glance; played, won and the goals explain the order and can wait for the scroll.

### Change this

Move the `pts` column to the end of the list: at 390 px Points now starts to the right of the screen and shows only after the table is scrolled sideways.

The data: [the league table](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv).

## Let the check tell you the line to fix

A table with a mistake prints the line it stopped at and the fix beside it, so you can correct the source instead of guessing.

This report lays long rows out as a pivot, but gives two economies in Europe the same year and no way to combine them:

````text
---
title: Growth by region
styles: [scientific]
---

```table
title: GDP growth by region
data:
  inline:
    - {region: Europe, country: Germany, year: 2019, growth: 0.98}
    - {region: Europe, country: France, year: 2019, growth: 2.03}
    - {region: Asia-Pacific, country: Japan, year: 2019, growth: -0.31}
    - {region: Asia-Pacific, country: India, year: 2019, growth: 3.87}
pivot: {rows: [region], columns: [year], value: growth}
```

*Source: World Bank, World Development Indicators, retrieved 8 December 2026.*
````

Saved as `report.rmd`, the check stops on the first cell with more than one row:

```sh
richview check report.rmd
```

```text
report.rmd:14 error table.pivot-duplicate: pivot cell 'Europe · 2019' gets more than one row, and the default aggregate `one` takes exactly one; the first row is shown
  fix: Set pivot.aggregate to sum, mean, median, min, max or count, or add the dimension that tells the rows apart to pivot.rows or pivot.columns
Checked 0 charts: issues
```

Name the aggregate, and the same long data lays out as a table:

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

### Decisions

- **The default refuses to guess.** `one` takes exactly one row a cell and reports a second as an error, so a pivot never sums or averages without being asked.
- **The message names the cell and the fix.** It stops at Europe in 2019 and offers an aggregate or the dimension that tells the rows apart.
- **The data stays long.** The fix is one field in the source; the CSV keeps one row for each country and year.

### Change this

Delete `aggregate: mean,`: the check stops with `table.pivot-duplicate`, the Total row and column are left out, and Europe in 2019 shows +1.0, the first economy's figure, instead of the mean, +2.3.

The data: [growth, long](https://richview.ai/docs/examples/growth-by-region/data/growth-long.csv).

## Name every row and label every mark for a screen reader

A stub is a row heading, a mark's label is read after its value, and a sparkline is read as its first value, its last, its low and its high.

The title is also the table's accessible name, and the description is read with it. So the name, the row headings and the labels carry the reading that the colours carry on screen.

```result table wide context=docs/public/examples/big-tech
title: Which company keeps the most of each dollar
description: Net income as a share of revenue, in each company's latest fiscal year. The star marks the highest margin.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3}
  - {key: margin, label: Margin, unit: "%", decimals: 1}
  - {key: trend, label: Eight quarters, spark: {from: [q1, q2, q3, q4, q5, q6, q7, q8], dots: [min, max, last]}}
mark:
  - {best: max, scale: column, columns: [margin], icon: star, label: highest margin}
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026. Net income is the amount attributable to the company's shareholders. Fiscal quarters end in different months.*

### Decisions

- **The company names the row.** Company is a stub, so a screen reader names each cell by its company as it reads across.
- **The label says what the star means.** "highest margin" stands under the table beside the star and is read after the marked value, so the mark never has to be guessed.
- **The line is read as values.** A screen reader hears the first and last values of each sparkline with its low and its high, so the shape is not lost when there is no screen to see it on.

### Change this

Delete the `label: highest margin` part of the mark rule: the key under the table and the words read after 55.6% fall back to "highest in each column", which says the star is the top value and not that the column is the margin.

The data: [Big tech](https://richview.ai/docs/examples/big-tech/data/big-tech.csv).

Back to [Emphasis](https://richview.ai/docs/tables-emphasis) or the [overview](https://richview.ai/docs/tables).
