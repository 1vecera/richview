---
title: Network diagram
description: Network diagram for who is linked to whom, with nodes sized by their links and lines between them.
styles: [scientific]
---

Use a network diagram to show how a set of things are linked, such as people who message each other, when the pattern of links matters more than any one value.

```chart
type: network
title: Garlic and olive oil hold the menu together
subtitle: A line joins each dish to the main ingredients it uses
data:
  inline:
    - { ingredient: Garlic, dish: Soup }
    - { ingredient: Garlic, dish: Stew }
    - { ingredient: Garlic, dish: Curry }
    - { ingredient: Garlic, dish: Pasta }
    - { ingredient: Olive oil, dish: Pasta }
    - { ingredient: Olive oil, dish: Salad }
    - { ingredient: Olive oil, dish: Bread }
    - { ingredient: Olive oil, dish: Fish }
    - { ingredient: Lemon, dish: Fish }
    - { ingredient: Lemon, dish: Salad }
    - { ingredient: Garlic, dish: Roast }
    - { ingredient: Olive oil, dish: Roast }
encoding: { source: ingredient, target: dish }
```

## Source

````rmd
```chart
type: network
title: Garlic and olive oil hold the menu together
subtitle: A line joins each dish to the main ingredients it uses
data:
  inline:
    - { ingredient: Garlic, dish: Soup }
    - { ingredient: Garlic, dish: Stew }
    - { ingredient: Garlic, dish: Curry }
    - { ingredient: Garlic, dish: Pasta }
    - { ingredient: Olive oil, dish: Pasta }
    - { ingredient: Olive oil, dish: Salad }
    - { ingredient: Olive oil, dish: Bread }
    - { ingredient: Olive oil, dish: Fish }
    - { ingredient: Lemon, dish: Fish }
    - { ingredient: Lemon, dish: Salad }
    - { ingredient: Garlic, dish: Roast }
    - { ingredient: Olive oil, dish: Roast }
encoding: { source: ingredient, target: dish }
```
````

## Fields that matter

- `type: network` with `encoding.source` and `encoding.target` for the two ends of a link, and an optional `encoding.y` that widens the line; without it every line has one width
- A node is as large as the number of links it has; the layout is a fixed force relaxation that starts from the order of the rows, so the same rows always give the same picture, and a position carries no value
- Nodes that are joined take one colour, and each separate part takes the next; the legend names the parts
- Each ordered pair of nodes may have one row; a link from a node to itself, and rows without a node or with a negative value, are left out and counted; a missing value is a link without a weight
- A network takes at most 400 nodes and 2,000 links in a panel; above that the chart is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count
- Names stand beside their nodes, most linked first; a name that finds no clear spot is left out and listed
- Link counts and totals are computed by RichView and marked as derived in the readout; `encoding.facet` makes one network per value

## Interactions

- Hover or focus a node to read its number of links and the total on them. A dark outline marks the node under the pointer.
- Hover or focus the middle of a line to read its value, or the two nodes it joins.
- Click a legend entry to remove a connected part, and back.
- Open the Table view, Download PNG or CSV, or Expand the chart.
