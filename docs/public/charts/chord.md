---
title: Chord diagram
description: Chord diagram for flows between a few nodes, with arcs around a circle and ribbons as wide as the flow between them.
styles: [scientific]
---

Use a chord diagram to show how much flows between every pair among a small set of nodes, such as trade between regions or moves between teams.

```chart
type: chord
title: Most ferry passengers travel between the three largest islands
subtitle: Passengers per week in thousands, from one island to another
data:
  inline:
    - { from: Main Island, to: Sandray, k: 42 }
    - { from: Main Island, to: Kelda, k: 35 }
    - { from: Main Island, to: Orsay, k: 12 }
    - { from: Main Island, to: Fenn, k: 6 }
    - { from: Sandray, to: Main Island, k: 44 }
    - { from: Sandray, to: Kelda, k: 21 }
    - { from: Sandray, to: Orsay, k: 5 }
    - { from: Kelda, to: Main Island, k: 33 }
    - { from: Kelda, to: Sandray, k: 19 }
    - { from: Kelda, to: Fenn, k: 4 }
    - { from: Orsay, to: Main Island, k: 13 }
    - { from: Orsay, to: Sandray, k: 4 }
    - { from: Fenn, to: Main Island, k: 7 }
    - { from: Fenn, to: Kelda, k: 3 }
encoding: { source: from, target: to, y: k }
axes:
  y: { label: Thousand passengers }
```

## Source

````rmd
```chart
type: chord
title: Most ferry passengers travel between the three largest islands
subtitle: Passengers per week in thousands, from one island to another
data:
  inline:
    - { from: Main Island, to: Sandray, k: 42 }
    - { from: Main Island, to: Kelda, k: 35 }
    - { from: Main Island, to: Orsay, k: 12 }
    - { from: Main Island, to: Fenn, k: 6 }
    - { from: Sandray, to: Main Island, k: 44 }
    - { from: Sandray, to: Kelda, k: 21 }
    - { from: Sandray, to: Orsay, k: 5 }
    - { from: Kelda, to: Main Island, k: 33 }
    - { from: Kelda, to: Sandray, k: 19 }
    - { from: Kelda, to: Fenn, k: 4 }
    - { from: Orsay, to: Main Island, k: 13 }
    - { from: Orsay, to: Sandray, k: 4 }
    - { from: Fenn, to: Main Island, k: 7 }
    - { from: Fenn, to: Kelda, k: 3 }
encoding: { source: from, target: to, y: k }
axes:
  y: { label: Thousand passengers }
```
````

## Fields that matter

- `type: chord` with `encoding.source` for the node a flow starts at, `encoding.target` for the node it ends at and `encoding.y` for its value; each ordered pair may have one row, so two directions between the same nodes are two ribbons, and a node may link to itself
- Each node is an arc around the circle, as long as the flow that leaves and enters it; arcs follow the order in which the rows first name the nodes
- A ribbon is as wide at each end as its flow and takes the colour of its source; the ends along an arc follow the circle, so routes to neighbours leave from the side that faces them
- Names stand outside the ring; a name that does not fit is left out and listed, and the legend appears in its place
- Rows without a node, with a missing or negative value, or with a value of zero are left out and counted
- A chord diagram takes at most 300 nodes and 2,000 links in a panel; above that the chart is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count
- Arc sizes and shares are computed by RichView and marked as derived in the readout; `encoding.facet` makes one diagram per value

## Interactions

- Hover or focus an arc to read what the node sends, what it receives and its share of the circle. A dark outline marks the arc.
- Hover or focus a ribbon to read its value and its share of all flows. A dark outline marks the ribbon.
- Click a legend entry to remove a node and its ribbons, and back.
- Open the Table view, Download PNG or CSV, or Expand the chart.
