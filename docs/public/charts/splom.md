---
title: Scatterplot matrix
description: Scatterplot matrix for the relationships between several numeric fields, with a small scatterplot for every pair.
styles: [scientific]
---

Use a scatterplot matrix to look at every pair of several measures at once and to see which groups or relationships stand out.

```chart
type: splom
title: Thicker cherry trees hold far more timber; height tells much less
subtitle: Diameter in inches, height in feet and timber volume in cubic feet of 31 felled black cherry trees
data:
  inline:
    - { Diameter: 8.3, Height: 70, Volume: 10.3 }
    - { Diameter: 8.6, Height: 65, Volume: 10.3 }
    - { Diameter: 8.8, Height: 63, Volume: 10.2 }
    - { Diameter: 10.5, Height: 72, Volume: 16.4 }
    - { Diameter: 10.7, Height: 81, Volume: 18.8 }
    - { Diameter: 10.8, Height: 83, Volume: 19.7 }
    - { Diameter: 11.0, Height: 66, Volume: 15.6 }
    - { Diameter: 11.0, Height: 75, Volume: 18.2 }
    - { Diameter: 11.1, Height: 80, Volume: 22.6 }
    - { Diameter: 11.2, Height: 75, Volume: 19.9 }
    - { Diameter: 11.3, Height: 79, Volume: 24.2 }
    - { Diameter: 11.4, Height: 76, Volume: 21.0 }
    - { Diameter: 11.4, Height: 76, Volume: 21.4 }
    - { Diameter: 11.7, Height: 69, Volume: 21.3 }
    - { Diameter: 12.0, Height: 75, Volume: 19.1 }
    - { Diameter: 12.9, Height: 74, Volume: 22.2 }
    - { Diameter: 12.9, Height: 85, Volume: 33.8 }
    - { Diameter: 13.3, Height: 86, Volume: 27.4 }
    - { Diameter: 13.7, Height: 71, Volume: 25.7 }
    - { Diameter: 13.8, Height: 64, Volume: 24.9 }
    - { Diameter: 14.0, Height: 78, Volume: 34.5 }
    - { Diameter: 14.2, Height: 80, Volume: 31.7 }
    - { Diameter: 14.5, Height: 74, Volume: 36.3 }
    - { Diameter: 16.0, Height: 72, Volume: 38.3 }
    - { Diameter: 16.3, Height: 77, Volume: 42.6 }
    - { Diameter: 17.3, Height: 81, Volume: 55.4 }
    - { Diameter: 17.5, Height: 82, Volume: 55.7 }
    - { Diameter: 17.9, Height: 80, Volume: 58.3 }
    - { Diameter: 18.0, Height: 80, Volume: 51.5 }
    - { Diameter: 18.0, Height: 80, Volume: 51.0 }
    - { Diameter: 20.6, Height: 87, Volume: 77.0 }
encoding:
  dimensions: [Diameter, Height, Volume]
```

## Source

````rmd
```chart
type: splom
title: Thicker cherry trees hold far more timber; height tells much less
subtitle: Diameter in inches, height in feet and timber volume in cubic feet of 31 felled black cherry trees
data:
  inline:
    - { Diameter: 8.3, Height: 70, Volume: 10.3 }
    - { Diameter: 8.6, Height: 65, Volume: 10.3 }
    - { Diameter: 8.8, Height: 63, Volume: 10.2 }
    - { Diameter: 10.5, Height: 72, Volume: 16.4 }
    - { Diameter: 10.7, Height: 81, Volume: 18.8 }
    - { Diameter: 10.8, Height: 83, Volume: 19.7 }
    - { Diameter: 11.0, Height: 66, Volume: 15.6 }
    - { Diameter: 11.0, Height: 75, Volume: 18.2 }
    - { Diameter: 11.1, Height: 80, Volume: 22.6 }
    - { Diameter: 11.2, Height: 75, Volume: 19.9 }
    - { Diameter: 11.3, Height: 79, Volume: 24.2 }
    - { Diameter: 11.4, Height: 76, Volume: 21.0 }
    - { Diameter: 11.4, Height: 76, Volume: 21.4 }
    - { Diameter: 11.7, Height: 69, Volume: 21.3 }
    - { Diameter: 12.0, Height: 75, Volume: 19.1 }
    - { Diameter: 12.9, Height: 74, Volume: 22.2 }
    - { Diameter: 12.9, Height: 85, Volume: 33.8 }
    - { Diameter: 13.3, Height: 86, Volume: 27.4 }
    - { Diameter: 13.7, Height: 71, Volume: 25.7 }
    - { Diameter: 13.8, Height: 64, Volume: 24.9 }
    - { Diameter: 14.0, Height: 78, Volume: 34.5 }
    - { Diameter: 14.2, Height: 80, Volume: 31.7 }
    - { Diameter: 14.5, Height: 74, Volume: 36.3 }
    - { Diameter: 16.0, Height: 72, Volume: 38.3 }
    - { Diameter: 16.3, Height: 77, Volume: 42.6 }
    - { Diameter: 17.3, Height: 81, Volume: 55.4 }
    - { Diameter: 17.5, Height: 82, Volume: 55.7 }
    - { Diameter: 17.9, Height: 80, Volume: 58.3 }
    - { Diameter: 18.0, Height: 80, Volume: 51.5 }
    - { Diameter: 18.0, Height: 80, Volume: 51.0 }
    - { Diameter: 20.6, Height: 87, Volume: 77.0 }
encoding:
  dimensions: [Diameter, Height, Volume]
```
````

*Data: the 31 black cherry trees of the Minitab Student Handbook (Ryan, Joiner and Ryan, 1976), distributed with R as `trees`. The diameter is measured 4 ft 6 in above the ground.*

## Fields that matter

- `type: splom` with `encoding.dimensions` listing two or more numeric columns; the grid has a row and a column for each
- Below the diagonal each cell plots one point per row, with the column's field across and the row's field up
- The diagonal names each field and gives its range; every cell of a field uses that range
- Above the diagonal each cell gives the Pearson correlation of its two fields, computed by RichView and marked as derived in the readout
- A scatterplot matrix takes at most six dimensions; above that the chart is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count
- `encoding.color` colours the points by group and `encoding.label` names each row in its readout
- A row with a missing value in any field is left out and reported; a value that is not a number is an error
- Field names that do not fit their cell are left out and reported, so keep names short
- `encoding.facet` makes one grid per value, all on the same ranges unless `style.facet_scale` is `free`

## Interactions

- Hover or focus a point to read the row's values in that cell, or a diagonal or upper cell for the range or the correlation. The point grows and takes the dark outline, as a scatter point does.
- Click a legend entry to remove a group and back.
- Open the Table view, Download PNG or CSV, or Expand the chart.
