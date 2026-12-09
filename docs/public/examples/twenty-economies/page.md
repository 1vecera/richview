---
title: Twenty economies at a glance
description: Income, growth and everyday life for twenty large economies, from the World Bank.
styles: [scientific]
---

[Back to the tables gallery](https://richview.ai/docs/tables#gallery)

Who is richest, who is growing fastest, who has run into inflation and how long people live: twenty large economies in one table, grouped by region.

{{table}}

Download [the report](https://richview.ai/docs/examples/twenty-economies/report.rmd) and [its data](https://richview.ai/docs/examples/twenty-economies/data/scorecard.csv), keep the data in a `data` folder beside the report, and `richview generate report.rmd` builds the table on your machine.

## Decisions

- **Income is a bar, and only a bar.** A bar reads as an amount from zero, so the eye compares twenty rows before it reads a number. The line beside it shows the trend since 2019, so no column carries two encodings.
- **Regions are sections, not a column.** Four short groups are easier to scan than twenty rows, and a reader's sort still runs inside each region. The total row adds the population column and nothing else.
- **Only what needs to stand out does.** Growth shows its direction with an arrow and a sign, and no cell is shaded for it. The one mark flags the two highest inflation rates, 33.2% in Nigeria and 28.3% in Egypt, in bold with a warning and no tint, the only numbers in the table worth finding at a glance.

## Change this

Change `heat_style: text` on life expectancy to `heat_style: bar`. Two columns of bars now compete with each other, and the table gets busier without saying more.

## The data

Every number comes from the World Bank's World Development Indicators: `NY.GDP.PCAP.PP.CD` (GDP per person at purchasing power parity), `NY.GDP.MKTP.KD.ZG` (GDP growth), `FP.CPI.TOTL.ZG` (inflation), `SP.POP.TOTL` (population), `SP.DYN.LE00.IN` (life expectancy at birth) and `IT.NET.USER.ZS` (individuals using the internet). The table shows 2024; GDP per person for each year from 2019 feeds the line and the change since 2019, which the CSV computes from the first and last year. The regions are ours, not the World Bank's.
