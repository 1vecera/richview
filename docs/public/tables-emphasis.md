---
title: Emphasis
description: Point at what matters and shade the rest quietly.
styles: [scientific]
---

Marks, bands, heat, bars and sparklines all say "look here". One rule runs through them: give each column one encoding, so the eye is never asked to read two things at once. Each part below has a live table, the source that makes it and one line to change.

## Mark the value that matters

Mark the highest margin so the eye lands on it.

`mark` emphasises cells. `best: max` or `min` marks the highest or lowest value the cells of each scope show, and `top: 3` the three highest or lowest; values that show the same number are all marked. `where` marks the value cells of the rows it matches, and `columns` limits a rule to the columns it names.

`emphasis` decides how a marked value looks: `bold` (the default), `italic`, `background` (the style's mark tint behind it) or a list of them, and `[]` leaves only an `icon`. Emphasis takes the least ink that carries it: weight first, and a tint only where weight cannot tell the marks apart. Two labels left at the default would look alike in bold, so each takes a tint of its own instead, up to four, and the key shows each one's tint; a mark inside a bold band takes its tint for the same reason. Write `emphasis: background` for the tint yourself. The icons are `up`, `down`, `dot`, `star`, `check`, `cross`, `flag` and `warning`. Each `label` becomes a key under the table and is read after each marked value. `arrows: true` puts an arrow before each number by its sign, in the style's good and bad colours; `arrows: inverse` when down is good. In a column of data bars an icon never sits on a bar: the arrow and a mark's icon stand after the figure, as a note mark does, in the room the cell already has, so the figures stay in line.

```result table wide context=docs/public/examples/big-tech
title: Which company keeps the most of each dollar
description: Net income as a share of revenue, in each company's latest fiscal year.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3}
  - {key: net_income, label: Net income, unit: $, format: number_compact, digits: 3}
  - {key: margin, label: Margin, unit: "%", decimals: 1}
mark:
  - {best: max, scale: column, columns: [margin], icon: star, label: highest margin}
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026. Net income is the amount attributable to the company's shareholders.*

### Decisions

- **One question, one mark.** The mark answers who earns the most from each dollar, in bold with a star and nothing else on the table set apart, so the eye goes to NVIDIA at once.
- **Mark within a scope.** `scale: column` compares margins with margins; revenue and net income, which grow with size, stay unmarked.
- **The label is the key.** "highest margin" stands under the table beside the star and is read after the marked value, so the mark never has to be guessed.

### Change this

Change `columns: [margin]` to `columns: [revenue]`: the mark moves to Amazon, and the table now names the biggest company, not the best business.

The data: [Big tech](https://richview.ai/docs/examples/big-tech/data/big-tech.csv). For `where` and an icon on chosen rows, see the two clubs flagged in [the 2023-24 Premier League](https://richview.ai/docs/examples/premier-league-2023-24/).

## Band what belongs together

Band the companies whose fiscal year does not end in December.

`highlight` sets whole columns or rows apart: `columns` names columns, `group` takes a column group, `where` the rows it matches and `section` a whole section. It takes `emphasis` as a mark does, `bold` by default, so the least ink comes first; `emphasis: background` lays a light band in the style's accent behind them instead, from the heading through any group heading the columns fill alone to the last row. Two labels in bold could not be told apart, so when two or more labels are left at the default each takes a band of its own colour, the first in the accent and the rest in other colours of the style, up to four; bands that share a label share a colour. A band fills its cells to their edges and is one block however many rows it holds, and it runs behind a data bar and a coloured number as behind any cell. A marked cell inside keeps its mark, and each `label` becomes a key.

```result table wide context=docs/public/examples/big-tech
title: Whose year is not the calendar year
description: Fiscal years end in different months, so the revenue columns cover different twelve months.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: year_end, label: Fiscal year ends}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3}
  - {key: net_income, label: Net income, unit: $, format: number_compact, digits: 3}
highlight:
  - {where: {calendar_year: "no"}, emphasis: background, label: fiscal year does not end in December}
```
*Source: each company's 10-K filings with the SEC, through EDGAR company facts, retrieved 8 December 2026. Net income is the amount attributable to the company's shareholders.*

A column can be set apart too. Left at the default it is set in bold, the least ink that says "read this one":

```result table wide source=closed context=docs/public/examples/big-tech
title: The column to compare
description: Revenue, net income and margin, with the margin set in bold.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3}
  - {key: net_income, label: Net income, unit: $, format: number_compact, digits: 3}
  - {key: margin, label: Margin, unit: "%", decimals: 1}
highlight:
  - {columns: [margin], label: the number to compare}
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026. Net income is the amount attributable to the company's shareholders.*

### Decisions

- **A band for a group, bold for a figure.** Three companies set in bold would read as the winners; a light band reads as a group that shares a fact, so this table asks for `emphasis: background`. The margin column, the one figure to compare, needs only weight.
- **A band means one thing.** The tint says this company's fiscal year ends in a month other than December, and the key under the table says so in words.
- **Band by a fact in the data.** The `calendar_year` column holds yes or no, so the rule reads the data instead of listing company names.
- **Nothing competes with it.** The table has no bars or heat, so the band is the only shape on it besides the numbers.

### Change this

Change `where: {calendar_year: "no"}` to `where: {calendar_year: "yes"}`: the other four companies are banded instead.

The data: [Big tech](https://richview.ai/docs/examples/big-tech/data/big-tech.csv).

## Shade on a scale that fits the question

Show which months were good and which were bad, on one scale for the whole table.

`heat` on a column, or on the table for every numeric column, shades each cell by its value: `true` or `sequential` from the lowest to the highest, `diverging` by the distance from zero on both sides. `heat_scale` takes the scopes in the next section. The shade is the style's own heat colour, capped where the number keeps its contrast, and every number stays printed.

Under the table one short grey phrase says what the heat means, such as "A stronger shade is higher, in each row". `legend: full` adds a ramp from low to high, and `legend: none` leaves the line out.

```result table wide context=docs/public/examples/sp500-monthly
title: S&P 500, monthly price return
description: Percent change of the month-end close. The last column is the change over the whole year.
data:
  csv: data/sp500-monthly.csv
columns:
  - {key: year, label: Year, stub: true, format: year}
  - {key: jan, label: Jan, decimals: 1, sign: always}
  - {key: feb, label: Feb, decimals: 1, sign: always}
  - {key: mar, label: Mar, decimals: 1, sign: always}
  - {key: apr, label: Apr, decimals: 1, sign: always}
  - {key: may, label: May, decimals: 1, sign: always}
  - {key: jun, label: Jun, decimals: 1, sign: always}
  - {key: jul, label: Jul, decimals: 1, sign: always}
  - {key: aug, label: Aug, decimals: 1, sign: always}
  - {key: sep, label: Sep, decimals: 1, sign: always}
  - {key: oct, label: Oct, decimals: 1, sign: always}
  - {key: nov, label: Nov, decimals: 1, sign: always}
  - {key: dec, label: Dec, decimals: 1, sign: always}
  - {key: year_total, label: Year, decimals: 1, sign: always, heat: false}
heat: diverging
heat_scale: table
legend: full
```
*Source: FRED, Federal Reserve Bank of St. Louis, series SP500 (S&P Dow Jones Indices), retrieved 8 December 2026. A month's return is its last close over the last close before it; prices only, dividends left out. 2026 runs to 30 November.*

### Decisions

- **Diverging, because zero means something.** Red is below zero and green above, so a bad month shows before a digit is read; a ramp from lowest to highest would put no mark on where zero sits.
- **One scale for the whole table.** March and April 2020, at −12.5 and +12.7, set the ends of the scale, so most months stay pale and only the real swings take colour. A scale for each row would make every year look as dramatic as 2020.
- **The year is a figure, not a shade.** The last column sums up the other twelve at a different size, so `heat: false` on it keeps it from stretching the scale; the months are what the shading compares.
- **Every number stays printed.** The shade guides the eye and the figure carries the value, rounded to a tenth of a point.

### Change this

Change `heat_scale: table` to `row`: each year gets its own scale, its worst month turns red whatever its size, and 2020 stops standing out.

The data: [S&P 500 monthly returns](https://richview.ai/docs/examples/sp500-monthly/data/sp500-monthly.csv), computed from FRED's daily closes.

## Say which cells share a scale

Say which cells are compared: the whole table, a group, a column, a row or a section.

Heat and marks compare cells within a scope, and both name it with the same words. `heat_scale` sets which cells share one heat range; a mark's `scale` sets which cells compete for `best`.

| Scope | The cells it compares |
| --- | --- |
| `table` | every value cell in the table |
| `group` | each column group, across all its rows |
| `column` | each column |
| `row` | each row |
| `section` | each section, or each row group of the stubs in a table without sections |

A list compares within each of its scopes at once: `[row, group]` is each row within each column group, `[column, section]` each column within each section. Heat takes `column` unless the author names one; a mark takes `row`.

The same grid of GDP growth, shaded under `table`:

```result table wide context=docs/public/examples/table-scopes
title: GDP growth, shaded across the whole table
description: Percent a year; heat_scale is table.
data:
  csv: data/growth-grid.csv
sections: region
columns:
  - {key: region, label: Region}
  - {key: country, label: Country, stub: true}
  - {key: y2020, label: "2020", group: Shock, decimals: 1, sign: always}
  - {key: y2021, label: "2021", group: Shock, decimals: 1, sign: always}
  - {key: y2022, label: "2022", group: After, decimals: 1, sign: always}
  - {key: y2023, label: "2023", group: After, decimals: 1, sign: always}
heat: diverging
heat_scale: table
```
*Source: World Bank, World Development Indicators, indicator NY.GDP.MKTP.KD.ZG, retrieved 8 December 2026 (last updated 11 November 2026).*

And under each of the others, with only the `heat_scale` line changed:

::: columns {widths: equal}

::: column
```result table source=none context=docs/public/examples/table-scopes
title: heat_scale is group
data:
  csv: data/growth-grid.csv
sections: region
columns:
  - {key: region, label: Region}
  - {key: country, label: Country, stub: true}
  - {key: y2020, label: "2020", group: Shock, decimals: 1, sign: always}
  - {key: y2021, label: "2021", group: Shock, decimals: 1, sign: always}
  - {key: y2022, label: "2022", group: After, decimals: 1, sign: always}
  - {key: y2023, label: "2023", group: After, decimals: 1, sign: always}
heat: diverging
heat_scale: group
legend: none
```
:::

::: column
```result table source=none context=docs/public/examples/table-scopes
title: heat_scale is column
data:
  csv: data/growth-grid.csv
sections: region
columns:
  - {key: region, label: Region}
  - {key: country, label: Country, stub: true}
  - {key: y2020, label: "2020", group: Shock, decimals: 1, sign: always}
  - {key: y2021, label: "2021", group: Shock, decimals: 1, sign: always}
  - {key: y2022, label: "2022", group: After, decimals: 1, sign: always}
  - {key: y2023, label: "2023", group: After, decimals: 1, sign: always}
heat: diverging
heat_scale: column
legend: none
```
:::

:::

::: columns {widths: equal}

::: column
```result table source=none context=docs/public/examples/table-scopes
title: heat_scale is row
data:
  csv: data/growth-grid.csv
sections: region
columns:
  - {key: region, label: Region}
  - {key: country, label: Country, stub: true}
  - {key: y2020, label: "2020", group: Shock, decimals: 1, sign: always}
  - {key: y2021, label: "2021", group: Shock, decimals: 1, sign: always}
  - {key: y2022, label: "2022", group: After, decimals: 1, sign: always}
  - {key: y2023, label: "2023", group: After, decimals: 1, sign: always}
heat: diverging
heat_scale: row
legend: none
```
:::

::: column
```result table source=none context=docs/public/examples/table-scopes
title: heat_scale is section
data:
  csv: data/growth-grid.csv
sections: region
columns:
  - {key: region, label: Region}
  - {key: country, label: Country, stub: true}
  - {key: y2020, label: "2020", group: Shock, decimals: 1, sign: always}
  - {key: y2021, label: "2021", group: Shock, decimals: 1, sign: always}
  - {key: y2022, label: "2022", group: After, decimals: 1, sign: always}
  - {key: y2023, label: "2023", group: After, decimals: 1, sign: always}
heat: diverging
heat_scale: section
legend: none
```
:::

:::

### Decisions

- **The same numbers, five readings.** Under `table` Spain's −10.9 in 2020 is the only deep red; under `row` Germany's −4.1 and Japan's −4.3 turn as deep, because each economy is read against its own years.
- **Pick the scope the question needs.** Which cell is extreme overall is `table`; which economy did worst in a year is `column`; which year was worst for an economy is `row`.
- **Marks use the same words.** A mark's `scale` takes the same names, so a table's shades and its marks can answer the same question.

### Change this

Change `heat_scale: table` to `[row, group]`: each economy is shaded within each of the two column groups, so its shock years and its years after are read apart.

The data: [GDP growth of four economies](https://richview.ai/docs/examples/table-scopes/data/growth-grid.csv).

## Draw a bar from zero

Draw the year's change as a bar from zero: a loss grows to the left, in its own colour.

`heat_style` decides how heat shows, for the table or for one column: `background` (the default) shades the cell, `bar` draws a data bar behind the number, as a spreadsheet does, and `text` colours the number itself. A bar's length runs from zero on the scope's scale, so a value twice as large draws a bar twice as long; zero sits at its place between the scope's lowest and highest values, at the cell's start when none is negative, and a bar grows rightwards from it above zero and leftwards below, in the below-zero colour.

```result table context=docs/public/examples/sp500-monthly
title: S&P 500, each year in one bar
description: Percent change from the last close of the year before. 2026 runs to 30 November.
data:
  csv: data/sp500-monthly.csv
columns:
  - {key: year, label: Year, stub: true, format: year}
  - {key: year_total, label: Change in the year, unit: "%", decimals: 1, sign: always, heat: diverging, heat_style: bar}
  - {key: close, label: Last close, decimals: 0}
```
*Source: FRED, Federal Reserve Bank of St. Louis, series SP500 (S&P Dow Jones Indices), retrieved 8 December 2026. Prices only, dividends left out.*

### Decisions

- **A bar is a length from zero.** 2019's +28.9 draws a bar about one and a half times as long as 2017's +19.4, which is what the numbers say.
- **A loss is a direction.** 2018 and 2022 grow to the left in the below-zero colour, so a down year is read before its sign is.
- **Only one column is a bar.** The closing level is a plain number; one bar for each table keeps the eye on one comparison.

### Change this

Change `heat_style: bar` to `background`: the same lengths become shades, a reader can no longer compare 28.9 with 19.4 at a glance, and the losing years are still red.

The data: [S&P 500 monthly returns](https://richview.ai/docs/examples/sp500-monthly/data/sp500-monthly.csv).

## Draw the trend beside the number

Show where each company's revenue has been going, next to what it is now.

A column with `spark` draws each row's values from other columns as a small chart: `from` names the columns in order, `type` is `line` (the default) or `bar`, and `dots` marks the `min`, `max` and `last` values, by default the last. It needs no data of its own and is drawn in the style's first series colour. A screen reader hears the first and last values with the low and high, the sort uses the last value, and the downloads carry every value at the column's precision. A pivot draws one per row with `spark` (see [Structure](https://richview.ai/docs/tables-structure#turn-long-data-into-the-table)).

```result table context=docs/public/examples/big-tech
title: Revenue in each company's last eight quarters
description: The latest quarter beside its line; the dots mark the lowest, the highest and the latest.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: q8, label: Latest quarter, unit: $, format: number_compact, digits: 3}
  - {key: trend, label: Eight quarters, spark: {from: [q1, q2, q3, q4, q5, q6, q7, q8], dots: [min, max, last]}}
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026. Fiscal quarters end in different months. A fourth quarter is the fiscal year less its first nine months.*

### Decisions

- **The shape beside the amount.** A line this small cannot be read for a value; it answers up, down or flat, and the number beside it answers how much.
- **Dots tell the story.** Lowest, highest and latest separate Apple's seasonal year, with its high in the December quarter, from NVIDIA's climb, where the high is the last point.
- **No column of its own.** The line reads the eight quarter columns already in the CSV, so the table adds no data to draw it.

### Change this

Change `dots: [min, max, last]` to `dots: [last]`: the peak and the trough go, and Apple's holiday quarter looks like noise.

The data: [Big tech](https://richview.ai/docs/examples/big-tech/data/big-tech.csv).

## Keep it calm

One encoding for each column, and at most three hues on the table.

The same seven companies twice. The first table gives every column everything it can take.

```result table wide source=closed context=docs/public/examples/big-tech
title: Busy
description: A bar, a shade, a number colour and a mark, all in the same three columns.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3, heat: true, heat_style: bar}
  - {key: net_income, label: Net income, unit: $, format: number_compact, digits: 3, heat: true}
  - {key: margin, label: Margin, unit: "%", decimals: 1, heat: true, heat_style: text}
  - {key: trend, label: Eight quarters, spark: {from: [q1, q2, q3, q4, q5, q6, q7, q8], dots: [min, max, last]}}
mark:
  - {best: max, scale: column, columns: [revenue, net_income, margin], icon: star, label: highest in its column}
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026.*

The second gives each column one job.

```result table wide context=docs/public/examples/big-tech
title: Calm
description: Revenue is a bar, margin a number, the last column a line.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3, heat: true, heat_style: bar}
  - {key: net_income, label: Net income, unit: $, format: number_compact, digits: 3}
  - {key: margin, label: Margin, unit: "%", decimals: 1}
  - {key: trend, label: Eight quarters, spark: {from: [q1, q2, q3, q4, q5, q6, q7, q8], dots: [last]}}
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026.*

### Decisions

- **One job for each column.** Revenue is a bar, margin and net income are numbers and the last column is a line; nothing is two things at once.
- **Colour says one thing.** In the busy table green means high revenue, high income and high margin all together, and the reader has to relearn it column by column.
- **Add an encoding when a question asks for it.** The calm table answers how big and which way; the margin mark of the first section answers who keeps the most, and only there.

### Change this

Add `heat: true` to the net income and margin columns of the calm table: it turns back into the busy one.

The data: [Big tech](https://richview.ai/docs/examples/big-tech/data/big-tech.csv).

## Where the colours come from

Every colour in a table is the style's own, so a brand colour or a dark scheme changes them all together:

- **Heat** is the colour the style's heatmap charts use (`chart.ramp`), mixed into the page only as far as the number keeps 7:1 contrast; below zero it takes the style's negative ramp (`chart.negative-ramp`). A data bar is the same shade, and coloured numbers hold 4.5:1 against the page.
- **A mark's tint**, where a mark takes one, is the style's colour for good news (`up`), mixed 60 % into the page and capped like heat. The marks of other labels take the style's series colours, each the one furthest from the tints before it.
- **A band**, where a highlight takes one, is the style's accent, mixed lightly into the page, so a mark inside it still stands out. The bands of other labels take series colours the same way.
- **Bold** is the style's own text face at a heavier weight, so a mark or a highlight left at its default adds no colour at all.
- **Entity headings** take the series colours charts give the same names, in the order they first appear.
- **Arrows** use the style's colours for good and bad news (`up` and `down`).
- **Sparklines** draw in the style's first series colour.

[The scorecard in three styles](https://richview.ai/docs/tables#everything-at-once-and-still-calm) shows them changing together.

Back to [Numbers](https://richview.ai/docs/tables-numbers) or the [overview](https://richview.ai/docs/tables). Next: [Readers and phone](https://richview.ai/docs/tables-readers), the reader's tools and the small screen.
