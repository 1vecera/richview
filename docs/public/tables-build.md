---
title: Build a table
description: One table, built one layer at a time.
styles: [scientific]
---

Build one table one layer at a time, from the data as it is kept to the mark that points at the leader. Each layer below has a live table, the source that makes it and one line to change.

## Start with the data as it is

Top six of the 2023-24 Premier League, with nothing added to the CSV.

With no `columns` list the table reads every column the data gives. The headings are the column names, in the order the file keeps them, and there is no stub, group, format or emphasis yet.

```result table wide context=docs/public/examples/premier-league-2023-24
title: Top six, from the CSV
description: Every column as the data names it.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 6
sortable: false
filter: false
```
*Source: 2023-24 Premier League, Wikipedia, retrieved 8 December 2026; every row recomputed from the 380 match results at football-data.co.uk. Everton lost eight points and Nottingham Forest four.*

### Decisions

- **Start from the file.** The CSV names its columns `pos`, `team`, `played` and so on, and the headings keep those names for now.
- **Every column shows.** With no `columns` list that includes `deducted` and `zone`, which hold a value for only a few clubs.
- **Show six rows.** `max_rows: 6` keeps the top of the league in sight and folds the rest under a summary line.

### Change this

Change `max_rows: 6` to `max_rows: 20`: all twenty clubs show, and the summary line goes.

The data: [the league table](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv).

## Name the rows and group the columns

Choose the columns, name each row and group the columns that answer one question.

A `columns` list chooses and orders the columns and gives each a `label`. A `stub: true` column names its row, so position and team become row headings. Adjacent columns with the same `group` share one heading over them, so the column headings can be short.

```result table wide context=docs/public/examples/premier-league-2023-24
title: Top six, with rows named and columns grouped
description: Matches over wins, draws and losses, and one heading for each of the rest.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 6
sortable: false
filter: false
columns:
  - {key: pos, label: "#", stub: true}
  - {key: team, label: Team, stub: true}
  - {key: won, label: W, group: Matches}
  - {key: drawn, label: D, group: Matches}
  - {key: lost, label: L, group: Matches}
  - {key: gd, label: Goal diff}
  - {key: pts, label: Points}
```
*Source: 2023-24 Premier League, Wikipedia, retrieved 8 December 2026; every row recomputed from the 380 match results at football-data.co.uk. Everton lost eight points and Nottingham Forest four.*

### Decisions

- **A stub says whose row it is.** Position and team are row headings, so a reader can name any cell by its row.
- **The group carries the meaning.** Matches stands over W, D and L, so the short headings keep their sense.
- **The columns that explain the rest are left out.** Matches played, goals for and against, the deductions and the zone are in the CSV and not in the table.

### Change this

Delete the three `group: Matches` lines: W, D and L lose their heading and no longer say what they count.

The data: [the league table](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv). For groups and stubs in full, see [Structure](https://richview.ai/docs/tables-structure#put-one-heading-over-the-columns-that-belong-together).

## Format the difference so its sign reads at once

Give goal difference its sign, and an arrow before each number.

`sign: always` prints a plus before a positive difference, and `arrows: true` puts an arrow before each number by its sign. `decimals: 0` keeps the whole numbers whole.

```result table wide context=docs/public/examples/premier-league-2023-24
title: Top six, with goal difference signed
description: A plus and an arrow before each goal difference.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 6
sortable: false
filter: false
columns:
  - {key: pos, label: "#", stub: true}
  - {key: team, label: Team, stub: true}
  - {key: won, label: W, group: Matches}
  - {key: drawn, label: D, group: Matches}
  - {key: lost, label: L, group: Matches}
  - {key: gd, label: Goal diff, decimals: 0, sign: always, arrows: true}
  - {key: pts, label: Points}
```
*Source: 2023-24 Premier League, Wikipedia, retrieved 8 December 2026; every row recomputed from the 380 match results at football-data.co.uk. Everton lost eight points and Nottingham Forest four.*

### Decisions

- **The sign is the reading.** In the top six every team has a positive difference, and the plus says so before a digit is read.
- **The arrow repeats the sign in shape.** A reader who scans the column sees six upward arrows, all pointing the same way.
- **Only the difference is formatted.** Wins, draws, losses and points are counts, so they stay plain numbers.

### Change this

Delete `sign: always` from the goal difference column: the plus signs go, and the arrows are the only sign left.

The data: [the league table](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv).

## Point at the leader with a bar and a star

Draw each club's points as a bar and star the most.

`heat: true` with `heat_style: bar` draws a bar behind each points figure, its length from zero. A `mark` with `best: max` sets the highest value of the column it names in bold with an `icon` after it, and its `label` becomes the key under the table.

```result table wide context=docs/public/examples/premier-league-2023-24
title: Top six, with the leader pointed at
description: Points as bars, and a star on the most points.
data:
  csv: data/premier-league-2023-24.csv
max_rows: 6
sortable: false
filter: false
columns:
  - {key: pos, label: "#", stub: true}
  - {key: team, label: Team, stub: true}
  - {key: won, label: W, group: Matches}
  - {key: drawn, label: D, group: Matches}
  - {key: lost, label: L, group: Matches}
  - {key: gd, label: Goal diff, decimals: 0, sign: always, arrows: true}
  - {key: pts, label: Points, heat: true, heat_style: bar}
mark:
  - {best: max, scale: column, columns: [pts], icon: star, label: most points}
```
*Source: 2023-24 Premier League, Wikipedia, retrieved 8 December 2026; every row recomputed from the 380 match results at football-data.co.uk. Everton lost eight points and Nottingham Forest four.*

### Decisions

- **One bar, for one comparison.** Points are drawn as bars because the six clubs are compared on points; the other columns stay numbers.
- **The star names the leader.** The key under the table says "most points", so the star never has to be guessed.
- **The star stands after the figure.** It hangs in the end of the cell, off the bar, so the figure and the bar keep their place.
- **The earlier layers stay.** The stub, the groups, the signed difference and its arrows are still there; this layer adds emphasis and removes nothing.

### Change this

Change `best: max` to `best: max, top: 3`: the star goes to the three highest points, and the key still says "most points".

The data: [the league table](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv). For marks, bars and the other emphasis, see [Emphasis](https://richview.ai/docs/tables-emphasis).

Back to the [overview](https://richview.ai/docs/tables) or on to [Structure](https://richview.ai/docs/tables-structure).
