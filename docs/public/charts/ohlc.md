---
title: OHLC chart
description: OHLC chart for prices that open, peak, bottom and close in each period, drawn as a range line with a tick for the open and one for the close.
styles: [scientific]
---

Use an OHLC chart when each period has an open, a high, a low and a close and you want a lighter mark than a candlestick, such as daily prices over many periods.

```chart
type: ohlc
title: Wheat climbed through the dry spell and eased once the rain came
digits: 4
subtitle: Daily open, high, low and close in euros per tonne
data:
  inline:
    - { day: '2025-05-05', open: 212.0, high: 212.6, low: 211.3, close: 211.6 }
    - { day: '2025-05-06', open: 211.6, high: 212.1, low: 211.1, close: 211.5 }
    - { day: '2025-05-07', open: 211.6, high: 212.0, low: 210.1, close: 211.4 }
    - { day: '2025-05-08', open: 211.4, high: 212.8, low: 210.6, close: 212.5 }
    - { day: '2025-05-09', open: 212.2, high: 214.1, low: 210.8, close: 213.1 }
    - { day: '2025-05-12', open: 213.4, high: 214.8, low: 211.5, close: 212.8 }
    - { day: '2025-05-13', open: 212.4, high: 214.9, low: 212.0, close: 213.3 }
    - { day: '2025-05-14', open: 212.9, high: 213.5, low: 212.0, close: 213.2 }
    - { day: '2025-05-15', open: 213.0, high: 215.3, low: 211.2, close: 214.5 }
    - { day: '2025-05-16', open: 214.1, high: 215.1, low: 213.1, close: 214.1 }
    - { day: '2025-05-19', open: 213.6, high: 214.8, low: 211.8, close: 213.0 }
    - { day: '2025-05-20', open: 212.6, high: 216.9, low: 211.4, close: 214.8 }
    - { day: '2025-05-21', open: 214.5, high: 216.4, low: 214.1, close: 216.2 }
    - { day: '2025-05-22', open: 215.8, high: 219.6, low: 215.6, close: 217.1 }
    - { day: '2025-05-23', open: 217.0, high: 218.3, low: 215.7, close: 217.2 }
    - { day: '2025-05-26', open: 216.9, high: 221.1, low: 215.1, close: 218.9 }
    - { day: '2025-05-27', open: 218.5, high: 219.2, low: 217.8, close: 218.5 }
    - { day: '2025-05-28', open: 219.0, high: 221.6, low: 218.8, close: 220.9 }
    - { day: '2025-05-29', open: 221.1, high: 223.5, low: 220.7, close: 223.1 }
    - { day: '2025-05-30', open: 223.0, high: 224.9, low: 221.6, close: 224.1 }
    - { day: '2025-06-02', open: 224.4, high: 227.2, low: 223.3, close: 226.5 }
    - { day: '2025-06-03', open: 226.5, high: 229.1, low: 222.6, close: 224.5 }
    - { day: '2025-06-04', open: 224.6, high: 225.8, low: 223.9, close: 225.4 }
    - { day: '2025-06-05', open: 225.1, high: 226.1, low: 224.5, close: 225.0 }
    - { day: '2025-06-06', open: 224.6, high: 225.1, low: 223.1, close: 223.3 }
    - { day: '2025-06-09', open: 223.6, high: 224.2, low: 221.1, close: 222.4 }
    - { day: '2025-06-10', open: 222.6, high: 224.4, low: 220.8, close: 221.6 }
    - { day: '2025-06-11', open: 222.1, high: 223.1, low: 220.6, close: 221.4 }
    - { day: '2025-06-12', open: 221.8, high: 223.1, low: 218.7, close: 219.8 }
    - { day: '2025-06-13', open: 219.6, high: 223.1, low: 218.6, close: 220.3 }
encoding: { x: day, open: open, high: high, low: low, close: close }
annotations:
  - { kind: line, at: { x: '2025-06-03' }, text: Rain }
axes:
  y: { label: Price per tonne, unit: € }
```

## Source

````rmd
```chart
type: ohlc
title: Wheat climbed through the dry spell and eased once the rain came
digits: 4
subtitle: Daily open, high, low and close in euros per tonne
data:
  inline:
    - { day: '2025-05-05', open: 212.0, high: 212.6, low: 211.3, close: 211.6 }
    - { day: '2025-05-06', open: 211.6, high: 212.1, low: 211.1, close: 211.5 }
    - { day: '2025-05-07', open: 211.6, high: 212.0, low: 210.1, close: 211.4 }
    - { day: '2025-05-08', open: 211.4, high: 212.8, low: 210.6, close: 212.5 }
    - { day: '2025-05-09', open: 212.2, high: 214.1, low: 210.8, close: 213.1 }
    - { day: '2025-05-12', open: 213.4, high: 214.8, low: 211.5, close: 212.8 }
    - { day: '2025-05-13', open: 212.4, high: 214.9, low: 212.0, close: 213.3 }
    - { day: '2025-05-14', open: 212.9, high: 213.5, low: 212.0, close: 213.2 }
    - { day: '2025-05-15', open: 213.0, high: 215.3, low: 211.2, close: 214.5 }
    - { day: '2025-05-16', open: 214.1, high: 215.1, low: 213.1, close: 214.1 }
    - { day: '2025-05-19', open: 213.6, high: 214.8, low: 211.8, close: 213.0 }
    - { day: '2025-05-20', open: 212.6, high: 216.9, low: 211.4, close: 214.8 }
    - { day: '2025-05-21', open: 214.5, high: 216.4, low: 214.1, close: 216.2 }
    - { day: '2025-05-22', open: 215.8, high: 219.6, low: 215.6, close: 217.1 }
    - { day: '2025-05-23', open: 217.0, high: 218.3, low: 215.7, close: 217.2 }
    - { day: '2025-05-26', open: 216.9, high: 221.1, low: 215.1, close: 218.9 }
    - { day: '2025-05-27', open: 218.5, high: 219.2, low: 217.8, close: 218.5 }
    - { day: '2025-05-28', open: 219.0, high: 221.6, low: 218.8, close: 220.9 }
    - { day: '2025-05-29', open: 221.1, high: 223.5, low: 220.7, close: 223.1 }
    - { day: '2025-05-30', open: 223.0, high: 224.9, low: 221.6, close: 224.1 }
    - { day: '2025-06-02', open: 224.4, high: 227.2, low: 223.3, close: 226.5 }
    - { day: '2025-06-03', open: 226.5, high: 229.1, low: 222.6, close: 224.5 }
    - { day: '2025-06-04', open: 224.6, high: 225.8, low: 223.9, close: 225.4 }
    - { day: '2025-06-05', open: 225.1, high: 226.1, low: 224.5, close: 225.0 }
    - { day: '2025-06-06', open: 224.6, high: 225.1, low: 223.1, close: 223.3 }
    - { day: '2025-06-09', open: 223.6, high: 224.2, low: 221.1, close: 222.4 }
    - { day: '2025-06-10', open: 222.6, high: 224.4, low: 220.8, close: 221.6 }
    - { day: '2025-06-11', open: 222.1, high: 223.1, low: 220.6, close: 221.4 }
    - { day: '2025-06-12', open: 221.8, high: 223.1, low: 218.7, close: 219.8 }
    - { day: '2025-06-13', open: 219.6, high: 223.1, low: 218.6, close: 220.3 }
encoding: { x: day, open: open, high: high, low: low, close: close }
annotations:
  - { kind: line, at: { x: '2025-06-03' }, text: Rain }
axes:
  y: { label: Price per tonne, unit: € }
```
````

## Fields that matter

- `type: ohlc` with `encoding.x` for the period, kept in source order, and `encoding.open`, `encoding.high`, `encoding.low` and `encoding.close` for the four prices
- `encoding.facet` splits one panel per value, all on one price scale
- A row whose high is below its open or close, or whose low is above them, fails the chart and names the row; rows missing a price are left out and reported
- `axes.y` sets `label`, `unit` and `min` / `max`; the price axis does not have to include zero
- `digits` sets the precision of axis labels and readouts, so prices with decimals need it
- `annotations` add a rule on a period or at a price, such as the day of an announcement; `x` names the period as the rows write it
- On an upright chart the last close stands right of the plot at its own height as a tag in the last period's colour, joined to its mark by a hairline; the period's high is printed over its wick as `High` and the number, the low under its wick as `Low` and the number. The two come as a pair: where either would meet the tag or a mark, or has no room, neither is printed. An upright chart whose panel (the chart, or each of its facets) is at least 480 px wide keeps a line of room past the highest and the lowest wick for them; a narrower one prints the pair only where its axis leaves a place for both. A horizontal chart has no room for any of the three and prints none. `auto_annotations: false` prints none of the three and gives the plot the tag's room and that of the two lines
- `style.ratio` sets the width to height ratio (16:9 by default)

## Interactions

- The tick on the left of a bar marks the open and the tick on the right the close; the colour says whether the close was at or above the open (Up) or below it (Down).
- Hover or focus a bar to read Open, High, Low, Close and the change from open to close. A dark outline marks the bar under the pointer.
- Dense series thin the period names instead of overlapping them.
- Open the Table view, Download PNG or CSV, or Expand the chart.
