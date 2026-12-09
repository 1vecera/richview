---
title: The 2023-24 Premier League
description: The final table, with the places that mattered banded and the two points deductions flagged.
styles: [scientific]
---

[Back to the tables gallery](https://richview.ai/docs/tables#gallery)

Who won, who went down and who lost points: the 2023-24 Premier League as one table that reads at a glance.

{{table}}

Download [the report](https://richview.ai/docs/examples/premier-league-2023-24/report.rmd) and [its data](https://richview.ai/docs/examples/premier-league-2023-24/data/premier-league-2023-24.csv), keep the data in a `data` folder beside the report, and `richview generate report.rmd` builds the table on your machine.

## Decisions

- **Order is the point, so the table does not sort.** `sortable: false` keeps the league in the order the season ended. A sortable league table lets a reader scramble the one thing it exists to show.
- **Two bands, no more.** The top four, who played in the Champions League, and the bottom three, who went down, are banded. Two zones in bold could not be told apart, so each takes a band of its own colour, and a band of four rows is one block. The Europa League and Conference League places stay plain, so a band still means something.
- **Points are a bar, goal difference an arrow.** Points decided the table, so they get the length. Goal difference only needs its direction. The warning after Everton's 40 and Nottingham Forest's 32 marks the points they lost, eight and four; it stands after the figure as a note does, never on the bar.

## Change this

Delete `sortable: false`. Every heading becomes a sort button, and the order the season ended in is no longer the table's point.

## The data

Wikipedia's article on the season gave the wins, draws, losses and goals, and every row was recomputed from the 380 match results at football-data.co.uk on 8 December 2026; all twenty rows agreed. Points are three for a win and one for a draw, less the deductions. The CSV carries a `zone` column that says which rows get a band, so the bands come from the data, not from positions typed into the table.
