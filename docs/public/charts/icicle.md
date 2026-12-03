---
title: Icicle chart
description: Icicle chart for a hierarchy of parts, with width in proportion to value and rows for depth.
styles: [scientific]
---

Use an icicle chart to show the parts of a whole and the parts inside them as stacked rows.

```chart
type: icicle
title: Images weigh more than all the code on the page
subtitle: Kilobytes sent for one product page; width is size, colour is the kind of file
data:
  inline:
    - { part: Images }
    - { part: Hero photo, kind: Images, kb: 820 }
    - { part: Gallery, kind: Images, kb: 640 }
    - { part: Icons, kind: Images, kb: 60 }
    - { part: Scripts }
    - { part: Framework, kind: Scripts, kb: 310 }
    - { part: App code, kind: Scripts, kb: 220 }
    - { part: Analytics, kind: Scripts, kb: 140 }
    - { part: Fonts }
    - { part: Display font, kind: Fonts, kb: 110 }
    - { part: Text font, kind: Fonts, kb: 90 }
    - { part: Styles, kb: 70 }
    - { part: HTML, kb: 40 }
encoding: { label: part, parent: kind, y: kb }
axes:
  y: { unit: kB }
```

## Source

````rmd
```chart
type: icicle
title: Images weigh more than all the code on the page
subtitle: Kilobytes sent for one product page; width is size, colour is the kind of file
data:
  inline:
    - { part: Images }
    - { part: Hero photo, kind: Images, kb: 820 }
    - { part: Gallery, kind: Images, kb: 640 }
    - { part: Icons, kind: Images, kb: 60 }
    - { part: Scripts }
    - { part: Framework, kind: Scripts, kb: 310 }
    - { part: App code, kind: Scripts, kb: 220 }
    - { part: Analytics, kind: Scripts, kb: 140 }
    - { part: Fonts }
    - { part: Display font, kind: Fonts, kb: 110 }
    - { part: Text font, kind: Fonts, kb: 90 }
    - { part: Styles, kb: 70 }
    - { part: HTML, kb: 40 }
encoding: { label: part, parent: kind, y: kb }
axes:
  y: { unit: kB }
```
````

## Fields that matter

- `type: icicle` with `encoding.label` for the part name, `encoding.parent` for the name of its group and `encoding.y` for its value
- A part with children takes the sum of them and needs no value of its own; a row with no parent is a root
- A parent that is not in the data, a repeated name, a cycle or a negative value is reported and the chart is not drawn
- Colour follows the top-level group, and a legend appears when there is more than one
- `axes.y.unit` and `format` describe the value; `encoding.facet` makes one panel per value; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a cell to read its value and its share of the whole; the pointer picks the cell it is inside and a dark outline traces it.
- Open the Table view, Download PNG or CSV, or Expand the chart.
