---
title: Numbers
description: Every number printed the way its measure is read.
styles: [scientific]
---

Each column prints in its own form: a currency sign or a unit, a sign, and as many digits as the measure needs. Each part below has a live table, the source that makes it and one line to change. [The overview](https://richview.ai/docs/tables#what-every-part-is-called) names every part of a table.

## Print each measure the way it is read

Give money a sign, a rate a percent and a large count a short form, and each column reads at a glance.

A column carries its format. `unit` prints a currency sign before the number and any other unit after it, `decimals` sets the places after the point, `digits` the significant digits, `sign: always` prints a plus, and `format: number_compact` shortens a large count.

```result table wide context=docs/public/examples/anatomy
title: Eight economies, each measure in its own form
description: GDP per person in dollars, growth and inflation in percent, population shortened, life expectancy in years.
data:
  csv: data/eight-economies.csv
columns:
  - {key: country, label: Country, stub: true}
  - {key: gdp_2024, label: GDP per person, unit: $, decimals: 0}
  - {key: growth, label: Growth, unit: "%", decimals: 1, sign: always}
  - {key: infl, label: Inflation, unit: "%", decimals: 1}
  - {key: pop, label: Population, format: number_compact, digits: 3}
  - {key: life, label: Life expectancy, decimals: 1}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026).*

### Decisions

- **One format for each measure.** Dollars round to a whole number, rates keep a tenth of a percent, a population of more than a billion shortens to three digits, and years of life keep a tenth.
- **The sign is part of the format.** Growth prints its plus or minus, because the direction is the news in that column; inflation prints no plus, because it is read as a level.
- **The data keeps its own names.** The CSV says `gdp_2024` and `infl`; `label`, `unit` and `decimals` carry the presentation, so nothing is renamed for the page.

### Change this

Change `digits: 3` on the population column to `digits: 2`: India prints as 1.5 billion instead of 1.45 billion, and Germany as 84 million instead of 83.5 million.

The data: [eight economies](https://richview.ai/docs/examples/anatomy/data/eight-economies.csv).

## See what each format prints

One value in every row, printed by the format its row names, so the difference between two rows is the format alone.

A `rows` rule gives the row it matches its own format. Each row below names its format in the first cell, holds the raw value as a quoted string, so the rule leaves it as text, and prints the same number again in the last cell.

```result table
title: What each option prints
description: The raw column holds the value as text; the last column takes each row's format.
data:
  inline:
    - {option: "unit: $, decimals: 2", raw: "1234.5", shown: 1234.5}
    - {option: "digits: 3", raw: "0.0123456", shown: 0.0123456}
    - {option: "format: number_compact, digits: 3", raw: "2418000000", shown: 2418000000}
    - {option: "format: number_compact, digits: 2", raw: "2418000000", shown: 2418000000}
    - {option: "format: percent, decimals: 1", raw: "0.4567", shown: 0.4567}
    - {option: "sign: always, decimals: 1", raw: "4.14", shown: 4.14}
    - {option: "unit: kg, decimals: 1", raw: "68.24", shown: 68.24}
columns:
  - {key: option, label: Option}
  - {key: raw, label: Raw value}
  - {key: shown, label: Shown as}
rows:
  - {match: {option: "unit: $, decimals: 2"}, unit: $, decimals: 2}
  - {match: {option: "digits: 3"}, digits: 3}
  - {match: {option: "format: number_compact, digits: 3"}, format: number_compact, digits: 3}
  - {match: {option: "format: number_compact, digits: 2"}, format: number_compact, digits: 2}
  - {match: {option: "format: percent, decimals: 1"}, format: percent, decimals: 1}
  - {match: {option: "sign: always, decimals: 1"}, sign: always, decimals: 1}
  - {match: {option: "unit: kg, decimals: 1"}, unit: kg, decimals: 1}
sortable: false
filter: false
```
*The figures are invented, to show what each format prints.*

### Decisions

- **The raw value is text.** Quoted, `"1234.5"` stays 1234.5 beside $1,234.50, and `"0.0123456"` stays beside 0.0123.
- **Digits count figures, decimals count places.** `digits: 3` prints 2.42 billion where `digits: 2` prints 2.4 billion, and keeps 0.0123 of 0.0123456.
- **A unit follows the number, a currency sign leads.** `unit: kg` prints 68.2 kg and `unit: $` prints $1,234.50.

### Change this

Take the quotes off `1234.5` in the raw column: it is a number now, so the row's rule formats it too and the raw column prints $1,234.50.

## Give each row its own format when the rows are measures

When every row is a different measure, one format for the column would suit almost none of them.

A `rows` rule matches a row by the value of one of its cells and sets that row's `unit`, `decimals`, `digits`, `format`, `sign` or `arrows`; it takes the place of the column's format.

```result table wide
title: Czechia beside Germany and Poland
description: Each row is a different measure, so each row has its own format.
data:
  inline:
    - {measure: GDP per person, czechia: 57625, germany: 73957, poland: 51263}
    - {measure: Change since 2019, czechia: 0.2633, germany: 0.2469, poland: 0.4286}
    - {measure: GDP growth, czechia: 1.25, germany: -0.5, poland: 3.03}
    - {measure: Inflation, czechia: 2.44, germany: 2.26, poland: 3.79}
    - {measure: Population, czechia: 10905028, germany: 83516593, poland: 36559233}
    - {measure: Life expectancy, czechia: 80.0, germany: 80.8, poland: 78.4}
    - {measure: Online, czechia: 87.7, germany: 93.5, poland: 88.6}
columns:
  - {key: measure, label: Measure, stub: true}
  - {key: czechia, label: Czechia}
  - {key: germany, label: Germany}
  - {key: poland, label: Poland}
rows:
  - {match: {measure: GDP per person}, unit: $, decimals: 0}
  - {match: {measure: Change since 2019}, format: percent, decimals: 0, sign: always}
  - {match: {measure: GDP growth}, unit: "%", decimals: 1, sign: always, arrows: true}
  - {match: {measure: Inflation}, unit: "%", decimals: 1}
  - {match: {measure: Population}, format: number_compact, digits: 3}
  - {match: {measure: Life expectancy}, decimals: 1}
  - {match: {measure: Online}, unit: "%", decimals: 0}
sortable: false
filter: false
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026). GDP per person is in current international dollars at purchasing power parity; the change since 2019 is the rise in that figure. Online is the share of people using the internet.*

### Decisions

- **The rule finds its row by name.** `match: {measure: Population}` reads as the table does, so each rule names the row it formats.
- **One rule for each measure.** Dollars to the unit, the rise since 2019 as a signed percent, a population shortened to three digits, a share online to a whole percent.
- **Only growth carries an arrow.** A rise or a fall in growth is the news; the other rows are levels.

### Change this

Change `decimals: 1` on the inflation rule to `decimals: 2`: inflation prints 2.44%, 2.26% and 3.79%, and no other row changes.

The data: [twenty economies](https://richview.ai/docs/examples/twenty-economies/data/scorecard.csv), whose figures these are.

## Put a currency sign first and other units after

Write amounts as money and rates as percents, so the sign never has to be guessed.

A currency sign in `unit` leads the number, and any other unit follows it. `format: number_compact` with `digits: 3` prints a revenue in billions to three significant digits, while a margin in percent keeps its decimal places.

```result table wide context=docs/public/examples/big-tech
title: Big tech, a year of results
description: Each company's latest fiscal year.
data:
  csv: data/big-tech.csv
columns:
  - {key: company, label: Company, stub: true}
  - {key: revenue, label: Revenue, unit: $, format: number_compact, digits: 3}
  - {key: net_income, label: Net income, unit: $, format: number_compact, digits: 3}
  - {key: margin, label: Margin, unit: "%", decimals: 1}
```
*Source: each company's 10-K and 10-Q filings with the SEC, through EDGAR company facts, retrieved 8 December 2026. Net income is the amount attributable to the company's shareholders.*

### Decisions

- **Money leads with its sign.** Revenue and net income print with a leading `$`, shortened to billions, because the reader compares companies, not digits.
- **A rate follows with its unit.** Margin prints as a percent with one decimal place, so 27.6 is read as a share of revenue and not as an amount.
- **Digits count the size.** Three significant digits hold for a revenue of $479 billion and for Tesla at $94.8 billion alike.

### Change this

Remove `unit: $` from the revenue column: the amounts print as bare billions, 479 billion instead of $479 billion, with nothing to say it is money.

The data: [Big tech](https://richview.ai/docs/examples/big-tech/data/big-tech.csv). The same form, with a total at the foot, is in [Structure](https://richview.ai/docs/tables-structure#add-up-the-table).

## Count figures, not places, on a large number

A count in the billions and one in the millions need the same number of figures, not the same number of places.

`digits` counts significant figures, so the unit that `format: number_compact` picks changes and the precision does not.

```result table wide context=docs/public/examples/anatomy
title: Population, to two, three and four digits
description: The same count in three precisions.
data:
  csv: data/eight-economies.csv
columns:
  - {key: country, label: Country, stub: true}
  - {key: pop, label: digits 2, format: number_compact, digits: 2}
  - {key: pop, label: digits 3, format: number_compact, digits: 3}
  - {key: pop, label: digits 4, format: number_compact, digits: 4}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026).*

### Decisions

- **Figures, not places.** India's count prints as 1.45 billion and Germany's as 83.5 million at `digits: 3`: three figures each, in different units.
- **The size picks the unit, the digits pick the detail.** `format: number_compact` takes the count to millions or billions, and `digits` decides how much of it shows.
- **Fewer digits make a calmer table.** At `digits: 2` India prints as 1.5 billion and Germany as 84 million, enough to compare sizes without reading the count out.

### Change this

Change `digits: 3` to `digits: 4` in the middle column: India prints as 1.451 billion and Germany as 83.52 million.

The data: [eight economies](https://richview.ai/docs/examples/anatomy/data/eight-economies.csv).

## Print no digit the cell does not show

A reader never gets a digit a cell does not show, and sorting follows the shown value.

Round a column and different values print the same number. Germany, Czechia and South Korea print 2.3%, 2.4% and 2.3% to a tenth, and all three print 2% to a whole percent. The second column is the same data column again, with its own format. Try it: sort by the second column, and the three stand equal, in the order of the table.

```result table wide context=docs/public/examples/anatomy
title: Inflation, to a tenth and to a whole percent
description: The same figure twice; the second column rounds it to a whole percent.
data:
  csv: data/eight-economies.csv
columns:
  - {key: country, label: Country, stub: true}
  - {key: infl, label: To a tenth, unit: "%", decimals: 1}
  - {key: infl, label: To a whole percent, unit: "%", decimals: 0}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026).*

### Decisions

- **The shown value is the value.** Sorting the whole-percent column uses the printed 2, so Germany, Czechia and South Korea stand equal, exactly as printed.
- **Rounding is a choice the author wrote down.** `decimals: 0` says a whole percent is enough to rank the economies; the digits it removes are removed from the sort as well.
- **The same data column can appear twice.** Each column carries its own format, so a table can show a figure to a tenth and rounded side by side.

### Change this

Change `decimals: 0` to `decimals: 2` in the second column: the three print 2.26%, 2.44% and 2.32%, three different numbers that sort apart.

The data: [eight economies](https://richview.ai/docs/examples/anatomy/data/eight-economies.csv).

## Show the sign, and add an arrow where direction is the news

Print a plus where a rise and a fall are both news, and an arrow where the direction matters more than the size.

`sign: always` prints a plus before a positive number and a minus before a negative one. `arrows: true` puts an arrow before each number by its sign, in the style's good and bad colours; `arrows: inverse` swaps the colours where down is good.

```result table wide context=docs/public/examples/anatomy
title: Growth, with its sign showing
description: A minus for a fall, a plus for a rise.
data:
  csv: data/eight-economies.csv
columns:
  - {key: country, label: Country, stub: true}
  - {key: growth, label: Growth, unit: "%", decimals: 1, sign: always, arrows: true}
  - {key: infl, label: Inflation, unit: "%", decimals: 1}
  - {key: life, label: Life expectancy, decimals: 1}
```
*Source: World Bank, World Development Indicators, retrieved 8 December 2026 (last updated 11 November 2026).*

### Decisions

- **Direction first, size second.** Germany and Japan print a minus before a small fall, so a reader sees which economies shrank before reading how much.
- **An arrow where up is good.** Growth rising is good news, so its arrow takes the style's good colour; `arrows: inverse` is for a column where a fall is the good news.
- **No sign where the level is the news.** Inflation keeps its plain number, so the table carries one signed column instead of two.

### Change this

Remove `sign: always` from the growth column: the falls keep their minus, the rises lose their plus, and the arrows still show which way each went.

The data: [eight economies](https://richview.ai/docs/examples/anatomy/data/eight-economies.csv).

Back to [Structure](https://richview.ai/docs/tables-structure), or on to [Emphasis](https://richview.ai/docs/tables-emphasis) and the [overview](https://richview.ai/docs/tables).
