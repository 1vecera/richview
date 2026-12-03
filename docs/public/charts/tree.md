---
title: Tree
description: Tree for a hierarchy drawn as nodes joined by elbow curves, with an optional value per node.
styles: [scientific]
---

Use a tree to show how parts belong to the parts above them, read from left to right.

```chart
type: tree
title: Strings fill four of the orchestra's ten sections
subtitle: Sections and their instruments; the readout gives the number of players
data:
  inline:
    - { part: Orchestra }
    - { part: Strings, section: Orchestra }
    - { part: Violins, section: Strings, players: 30 }
    - { part: Violas, section: Strings, players: 12 }
    - { part: Cellos, section: Strings, players: 10 }
    - { part: Basses, section: Strings, players: 8 }
    - { part: Woodwind, section: Orchestra }
    - { part: Flutes, section: Woodwind, players: 4 }
    - { part: Oboes, section: Woodwind, players: 4 }
    - { part: Clarinets, section: Woodwind, players: 4 }
    - { part: Brass, section: Orchestra }
    - { part: Horns, section: Brass, players: 6 }
    - { part: Trumpets, section: Brass, players: 6 }
    - { part: Percussion, section: Orchestra, players: 6 }
encoding: { label: part, parent: section, y: players }
```

## Source

````rmd
```chart
type: tree
title: Strings fill four of the orchestra's ten sections
subtitle: Sections and their instruments; the readout gives the number of players
data:
  inline:
    - { part: Orchestra }
    - { part: Strings, section: Orchestra }
    - { part: Violins, section: Strings, players: 30 }
    - { part: Violas, section: Strings, players: 12 }
    - { part: Cellos, section: Strings, players: 10 }
    - { part: Basses, section: Strings, players: 8 }
    - { part: Woodwind, section: Orchestra }
    - { part: Flutes, section: Woodwind, players: 4 }
    - { part: Oboes, section: Woodwind, players: 4 }
    - { part: Clarinets, section: Woodwind, players: 4 }
    - { part: Brass, section: Orchestra }
    - { part: Horns, section: Brass, players: 6 }
    - { part: Trumpets, section: Brass, players: 6 }
    - { part: Percussion, section: Orchestra, players: 6 }
encoding: { label: part, parent: section, y: players }
```
````

## Fields that matter

- `type: tree` with `encoding.label` for the part name and `encoding.parent` for the name of its parent
- A row with no parent is a root; leaves are spaced evenly in source order and each parent sits centred over its children
- `encoding.y` is optional and only shown in the readout; it never sizes a node, and a part with children needs none
- Colour follows the top-level part, and a legend appears when there is more than one root
- `encoding.facet` makes one tree per value; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a node to read its path, its value where given and how many parts sit under it. A dark ring marks the node under the pointer.
- Open the Table view, Download PNG or CSV, or Expand the chart.
