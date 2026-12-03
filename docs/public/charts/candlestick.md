---
title: Candlestick chart
description: Candlestick chart for prices that open, peak, bottom and close in each period, with hollow candles for rises and filled ones for falls.
styles: [scientific]
---

Use a candlestick chart when each period has an open, a high, a low and a close, such as daily prices.

```chart
type: candlestick
title: Shares fell 12% on the profit warning and won back half within two weeks
digits: 4
subtitle: Daily open, high, low and close in euros
data:
  inline:
    - { day: '2025-10-06', open: 83.4, high: 84.6, low: 82.8, close: 84.2 }
    - { day: '2025-10-07', open: 83.9, high: 85.5, low: 83.3, close: 85.1 }
    - { day: '2025-10-08', open: 85.4, high: 86.3, low: 83.7, close: 84.6 }
    - { day: '2025-10-09', open: 84.4, high: 86.6, low: 83.9, close: 85.9 }
    - { day: '2025-10-10', open: 85.6, high: 86.8, low: 85.1, close: 86.4 }
    - { day: '2025-10-13', open: 78.9, high: 79.9, low: 75.1, close: 76.1 }
    - { day: '2025-10-14', open: 76.3, high: 77.2, low: 74.3, close: 74.8 }
    - { day: '2025-10-15', open: 74.6, high: 76.7, low: 73.7, close: 75.9 }
    - { day: '2025-10-16', open: 76.2, high: 78.2, low: 75.8, close: 77.2 }
    - { day: '2025-10-17', open: 77.3, high: 78.1, low: 75.9, close: 76.6 }
    - { day: '2025-10-20', open: 76.3, high: 79.1, low: 75.9, close: 78.4 }
    - { day: '2025-10-21', open: 78.7, high: 80.1, low: 78.0, close: 79.1 }
    - { day: '2025-10-22', open: 78.9, high: 79.9, low: 77.7, close: 78.5 }
    - { day: '2025-10-23', open: 78.8, high: 81.3, low: 78.1, close: 80.3 }
    - { day: '2025-10-24', open: 80.2, high: 81.8, low: 79.6, close: 81.0 }
encoding: { x: day, open: open, high: high, low: low, close: close }
annotations:
  - { kind: line, at: { x: '2025-10-13' }, text: Profit warning }
axes:
  y: { label: Share price, unit: € }
```

## Source

````rmd
```chart
type: candlestick
title: Shares fell 12% on the profit warning and won back half within two weeks
digits: 4
subtitle: Daily open, high, low and close in euros
data:
  inline:
    - { day: '2025-10-06', open: 83.4, high: 84.6, low: 82.8, close: 84.2 }
    - { day: '2025-10-07', open: 83.9, high: 85.5, low: 83.3, close: 85.1 }
    - { day: '2025-10-08', open: 85.4, high: 86.3, low: 83.7, close: 84.6 }
    - { day: '2025-10-09', open: 84.4, high: 86.6, low: 83.9, close: 85.9 }
    - { day: '2025-10-10', open: 85.6, high: 86.8, low: 85.1, close: 86.4 }
    - { day: '2025-10-13', open: 78.9, high: 79.9, low: 75.1, close: 76.1 }
    - { day: '2025-10-14', open: 76.3, high: 77.2, low: 74.3, close: 74.8 }
    - { day: '2025-10-15', open: 74.6, high: 76.7, low: 73.7, close: 75.9 }
    - { day: '2025-10-16', open: 76.2, high: 78.2, low: 75.8, close: 77.2 }
    - { day: '2025-10-17', open: 77.3, high: 78.1, low: 75.9, close: 76.6 }
    - { day: '2025-10-20', open: 76.3, high: 79.1, low: 75.9, close: 78.4 }
    - { day: '2025-10-21', open: 78.7, high: 80.1, low: 78.0, close: 79.1 }
    - { day: '2025-10-22', open: 78.9, high: 79.9, low: 77.7, close: 78.5 }
    - { day: '2025-10-23', open: 78.8, high: 81.3, low: 78.1, close: 80.3 }
    - { day: '2025-10-24', open: 80.2, high: 81.8, low: 79.6, close: 81.0 }
encoding: { x: day, open: open, high: high, low: low, close: close }
annotations:
  - { kind: line, at: { x: '2025-10-13' }, text: Profit warning }
axes:
  y: { label: Share price, unit: € }
```
````

## Fields that matter

- `type: candlestick` with `encoding.x` for the period, kept in source order, and `encoding.open`, `encoding.high`, `encoding.low` and `encoding.close` for the four prices
- `encoding.facet` splits one panel per value, all on one price scale
- A row whose high is below its open or close, or whose low is above them, fails the chart and names the row; rows missing a price are left out and reported
- `axes.y` sets `label`, `unit` and `min` / `max`; the price axis does not have to include zero
- `digits` sets the precision of axis labels and readouts, so prices with decimals need it
- `annotations` add a rule on a period or at a price, such as the day of an announcement; `x` names the period as the rows write it
- On an upright chart the last close stands right of the plot at its own height as a tag in the last period's colour, joined to its mark by a hairline; the period's high is printed over its wick as `High` and the number, the low under its wick as `Low` and the number. The two come as a pair: where either would meet the tag or a mark, or has no room, neither is printed. An upright chart whose panel (the chart, or each of its facets) is at least 480 px wide keeps a line of room past the highest and the lowest wick for them; a narrower one prints the pair only where its axis leaves a place for both. A horizontal chart has no room for any of the three and prints none. `auto_annotations: false` prints none of the three and gives the plot the tag's room and that of the two lines
- `style.ratio` sets the width to height ratio (16:9 by default)

## Interactions

- A candle is hollow when the close is at or above the open, and filled when it is below; with decals on, the two also differ by hatch.
- Hover or focus a candle to read Open, High, Low, Close and the change from open to close. A dark outline marks the candle under the pointer; a hollow candle keeps its own outline inside it.
- Dense series thin the period names instead of overlapping them.
- Open the Table view, Download PNG or CSV, or Expand the chart.
