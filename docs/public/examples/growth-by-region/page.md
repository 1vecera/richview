---
title: The 2020 shock and the rebound
description: Yearly GDP growth for twenty economies, with a subtotal for each region, from one row of data for each country and year.
styles: [scientific]
---

[Back to the tables gallery](https://richview.ai/docs/tables#gallery)

How hard did 2020 hit twenty large economies, and how fast did they come back? One table: a row for each country, a column for each year and a subtotal for each region.

{{table}}

Download [the report](https://richview.ai/docs/examples/growth-by-region/report.rmd) and [its data](https://richview.ai/docs/examples/growth-by-region/data/growth-long.csv), keep the data in a `data` folder beside the report, and `richview generate report.rmd` builds the table on your machine.

## Decisions

- **One scale for the whole table.** `heat_scale: table` colours every cell against the same range, so Spain's -10.9% in 2020 is as red as it should be beside Poland's -2.0%. A scale for each column would hide that 2020 was the shock.
- **Diverging around zero.** Red is below zero and green above, so a contraction shows before a digit is read. Every cell still prints its number.
- **Totals come from the rows, not from the cells.** A region's row is the mean of its countries and the last row is the mean of all twenty, so the total is not a mean of four regional means.

## Change this

Change `aggregate: mean` to `median`. Every region row and total follows, and the country rows stay put because each holds one value.

## The data

The CSV is long: one row for each country and year, 120 rows in all, with the columns `region`, `country`, `year` and `growth`. The `pivot` fields lay it out as the table. Growth is the World Bank indicator `NY.GDP.MKTP.KD.ZG`, annual GDP growth in percent. The regions are ours, not the World Bank's.
