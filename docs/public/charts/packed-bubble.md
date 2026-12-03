---
title: Packed bubble chart
description: Packed bubble chart for the parts of a total as circles whose area is their value.
styles: [scientific]
---

Use a packed bubble chart to compare many parts of different size at a glance, when the exact order matters less than the overall picture.

```chart
type: packed-bubble
title: Coffee and tourism each earn more than all industry together
subtitle: Export earnings by product in millions of dollars, 2025
data:
  inline:
    - { product: Coffee, usd: 480, sector: Farming }
    - { product: Flowers, usd: 310, sector: Farming }
    - { product: Tea, usd: 190, sector: Farming }
    - { product: Fruit, usd: 90, sector: Farming }
    - { product: Tourism, usd: 420, sector: Services }
    - { product: Shipping, usd: 150, sector: Services }
    - { product: Textiles, usd: 120, sector: Industry }
    - { product: Cement, usd: 70, sector: Industry }
encoding: { label: product, y: usd, color: sector }
axes:
  y: { label: "Earnings, USD m" }
```

## Source

````rmd
```chart
type: packed-bubble
title: Coffee and tourism each earn more than all industry together
subtitle: Export earnings by product in millions of dollars, 2025
data:
  inline:
    - { product: Coffee, usd: 480, sector: Farming }
    - { product: Flowers, usd: 310, sector: Farming }
    - { product: Tea, usd: 190, sector: Farming }
    - { product: Fruit, usd: 90, sector: Farming }
    - { product: Tourism, usd: 420, sector: Services }
    - { product: Shipping, usd: 150, sector: Services }
    - { product: Textiles, usd: 120, sector: Industry }
    - { product: Cement, usd: 70, sector: Industry }
encoding: { label: product, y: usd, color: sector }
axes:
  y: { label: "Earnings, USD m" }
```
````

## Fields that matter

- `type: packed-bubble` with `encoding.label` for the name and `encoding.y` for the value, and optional `encoding.color` for a group
- A circle's area is proportional to its value, on one scale in every panel; the circles are packed deterministically, largest first, so the same data always gives the same picture
- A name is written inside its circle only when it fits, on one line or wrapped onto two; the others are reported and stay in the readouts and the table
- A row without a name, a group or a value above zero is left out and reported; a panel takes at most 200 circles, and above that the chart is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count; a part under a four-hundredth of the largest radius is too small to draw
- The share in a readout is computed by RichView and marked as derived
- `encoding.facet` makes one packing per value; `axes.y.label` names the value

## Interactions

- Point at a circle to read its name, group, value and share. A dark outline follows its edge while the other circles keep their colour. Use the arrow keys to select a part and see its outline and readout. A part too small to draw is indicated beside a packed circle.
- Click a legend entry to remove a group and back.
- Open the Table view, Download PNG or CSV, or Expand the chart.
