---
title: Pivot table
description: Pivot table for sums by row and column, with row, column and grand totals.
styles: [scientific]
---

Use a pivot table to read one measure for every pair of a row field and a column field, with totals.

```chart
type: pivot
title: Everything sells best on Saturday except rye, which peaks on Wednesday
subtitle: Loaves and pastries sold at a village bakery on four days of one week
data:
  inline:
    - { Bake: Baguette, Day: Mon, sold: 42 }
    - { Bake: Baguette, Day: Wed, sold: 45 }
    - { Bake: Baguette, Day: Fri, sold: 61 }
    - { Bake: Baguette, Day: Sat, sold: 96 }
    - { Bake: Croissant, Day: Mon, sold: 30 }
    - { Bake: Croissant, Day: Wed, sold: 28 }
    - { Bake: Croissant, Day: Fri, sold: 52 }
    - { Bake: Croissant, Day: Sat, sold: 98 }
    - { Bake: Sourdough, Day: Mon, sold: 18 }
    - { Bake: Sourdough, Day: Wed, sold: 22 }
    - { Bake: Sourdough, Day: Fri, sold: 31 }
    - { Bake: Sourdough, Day: Sat, sold: 47 }
    - { Bake: Rye, Day: Mon, sold: 12 }
    - { Bake: Rye, Day: Wed, sold: 25 }
    - { Bake: Rye, Day: Fri, sold: 14 }
    - { Bake: Rye, Day: Sat, sold: 11 }
encoding: { rows: Bake, columns: Day, values: sold }
style: { shade: true }
```

## Source

````rmd
```chart
type: pivot
title: Everything sells best on Saturday except rye, which peaks on Wednesday
subtitle: Loaves and pastries sold at a village bakery on four days of one week
data:
  inline:
    - { Bake: Baguette, Day: Mon, sold: 42 }
    - { Bake: Baguette, Day: Wed, sold: 45 }
    - { Bake: Baguette, Day: Fri, sold: 61 }
    - { Bake: Baguette, Day: Sat, sold: 96 }
    - { Bake: Croissant, Day: Mon, sold: 30 }
    - { Bake: Croissant, Day: Wed, sold: 28 }
    - { Bake: Croissant, Day: Fri, sold: 52 }
    - { Bake: Croissant, Day: Sat, sold: 98 }
    - { Bake: Sourdough, Day: Mon, sold: 18 }
    - { Bake: Sourdough, Day: Wed, sold: 22 }
    - { Bake: Sourdough, Day: Fri, sold: 31 }
    - { Bake: Sourdough, Day: Sat, sold: 47 }
    - { Bake: Rye, Day: Mon, sold: 12 }
    - { Bake: Rye, Day: Wed, sold: 25 }
    - { Bake: Rye, Day: Fri, sold: 14 }
    - { Bake: Rye, Day: Sat, sold: 11 }
encoding: { rows: Bake, columns: Day, values: sold }
style: { shade: true }
```
````

## Fields that matter

- `type: pivot` with `encoding.rows` for the field down the side, `encoding.columns` for the field across the top and `encoding.values` for the number to sum
- Each cell is the sum of the rows that fall in it; a cell, a row total, a column total and the grand total are computed by RichView and marked as derived in the readout
- Rows and columns keep the order of the source; a pair with no row stays empty
- A pivot table takes at most 40 rows and 12 columns; above either the table is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count, so a total always covers every row shown
- A figure too narrow for the columns narrows them all alike; a number or header that no longer fits is reported as left out
- A row without a row name, a column name or a value is left out and reported; a value that is not a number is an error
- `style.shade: true` tints each cell along the style's ramp by its value
- `axes.y` sets the format and unit of every number in the table

## Interactions

- Hover or focus a cell to read its row, column and value; a dark outline traces the cell under the pointer.
- Open the Table view, Download CSV, or Expand the chart.
