---
title: Sketches
description: Rows of labelled cells, braces and lines that set out a calculation step by step, in plain HTML that prints and reads aloud.
styles: [scientific]
---

Some ideas are a calculation: a batch of scores turned into shares, a word turned into a vector, a token gathering from the others. A chart hides the steps and a table hides the shape. A sketch draws them as you would on a whiteboard: rows of cells in shared columns, a brace over the cells that belong together, a line from each cell to the one it feeds. It is plain HTML, so it reads without scripts, prints whole, and a screen reader reads it as the table it is.

```result sketch
title: How the token “it” gathers from the other tokens
rows:
  - id: tok
    label: token
    kind: token
    cells: [The, animal, was, tired, { text: it, tone: accent }]
  - { id: score, label: "score $q \\cdot k$", cells: ["1.2", "3.6", "0.4", "0.9", "2.0"] }
  - { id: scaled, label: "$\\div \\sqrt{d}$", cells: ["0.60", "1.80", "0.20", "0.45", "1.00"] }
  - { id: share, label: share, kind: shade, cells: ["0.14", "0.45", "0.09", "0.12", "0.20"] }
  - { id: value, label: value v, cells: ["0.1", "0.9", "0.0", "0.2", "0.3"] }
  - { id: out, label: new it, cells: [~, ~, ~, ~, "0.50"] }
links:
  - { link: "value.1 -> out.5", weight: 0.14 }
  - { link: "value.2 -> out.5", weight: 0.45 }
  - { link: "value.3 -> out.5", weight: 0.09 }
  - { link: "value.4 -> out.5", weight: 0.12 }
  - { link: "value.5 -> out.5", weight: 0.20 }
```

*Source: scaled dot-product attention as in Vaswani et al. (2017). Every number is invented for this example.*

## Rows and cells

A sketch is a title and its rows. Each row has an `id` the other parts address it by, a `label` set at its left, and its `cells`, which stand in the same columns in every row, so rows of equal length read as a matrix. A sketch holds up to 8 rows of up to 12 cells; past that, a table reads better. A cell is text, a number written as text, `~` for an empty place, or `{ text, tone }`: `muted` draws what is outside the point (dashed and faint), `accent` the one cell the reader should look at.

A row's `kind` says how its cells are drawn. A box is the default. A token is a word or a symbol on a filled tab, and a first row of tokens heads the columns. A shade row tints each cell by its own number, on one scale shared with the shade rows next to it, and still prints the number. A plain row is words without boxes, for a note under each column. Numbers keep the digits you wrote, `0.80` stays `0.80`, and a minus is set as a true minus.

```result sketch
title: Five tokens, their ids and their vectors
rows:
  - { id: tok, label: token, kind: token, cells: [The, animal, was, tired, it] }
  - { id: ids, label: id, cells: ["464", "5044", "373", "10032", "270"] }
  - { id: d1, label: dim 1, kind: shade, cells: ["0.2", "0.9", "0.1", "0.3", "0.4"] }
  - { id: d2, label: dim 2, kind: shade, cells: ["0.7", "0.1", "0.5", "0.8", "0.3"] }
  - { id: d3, label: dim 3, kind: shade, cells: ["0.1", "0.6", "0.2", "0.1", "0.5"] }
  - { id: d4, label: dim 4, kind: shade, cells: ["0.5", "0.3", "0.9", "0.2", "0.4"] }
```

*Source: schematic. The ids and vectors are invented for this example.*

## Braces over a run of cells

A group puts a labelled brace over a run of one row's cells: `over: item.1-4` covers the first four cells of the row `item`. A `muted` group marks what is left out, as the rest of the catalogue is here. Labels, cells and braces take inline mathematics between dollar signs, set by the same converter as the report's formulas.

```result sketch
title: One batch of four pairs, seen from user $x_1$
rows:
  - id: item
    label: item
    kind: token
    cells: ["$y_1$", "$y_2$", "$y_3$", "$y_4$", { text: "$y_5$", tone: muted }, { text: "$y_6$", tone: muted }, { text: "…", tone: muted }]
  - { id: whose, label: whose, kind: plain, cells: [own, other’s, other’s, other’s] }
  - { id: score, label: "$s(x_1, y_j)$", cells: ["0.80", "0.60", "0.10", "−0.20"] }
  - { id: temp, label: "$s / \\tau$", cells: ["1.60", "1.20", "0.20", "−0.40"] }
  - { id: logq, label: "$-\\log p_j$", cells: ["+3.00", "+0.92", "+2.30", "+3.91"] }
  - { id: exp, label: "$\\exp(\\ldots)$", cells: ["99.1", "8.30", "12.2", "33.5"] }
groups:
  - { id: batch, label: "in the sum: the items of this batch", over: item.1-4 }
  - { id: rest, label: "not in the sum: the rest of the catalogue", over: item.5-7, tone: muted }
```

*Source: the batch softmax with the logQ correction of Yi et al. (2019). Every number is invented for this example.*

## Lines between rows

A link joins a cell of one row to a cell of another, `value.2 -> out.5`, and its `weight`, from 0 to 1, sets how thick and how dark the line is; a weight of 0 still draws a fine line. The lines run between neighbouring rows, as in the attention sketch at the top, where each value flows into the new *it* in proportion to its share.

Each line leaves its cell straight down and arrives straight down, bending halfway like the links of a flow diagram. Where several lines meet one cell they stand side by side, in the order of the cells they come from, so they never pile onto one point, and two lines cross only where their cells do. The strongest line is drawn last, on top, and the room between the rows grows with how far the lines travel sideways.

```result sketch
title: Each token gathers only from itself and the tokens before it
rows:
  - { id: tok, label: token, kind: token, cells: [The, cat, sat, down] }
  - { id: out, label: gathered, cells: ["$h_1$", "$h_2$", "$h_3$", "$h_4$"] }
links:
  - { link: "tok.1 -> out.1", weight: 1.00 }
  - { link: "tok.1 -> out.2", weight: 0.30 }
  - { link: "tok.2 -> out.2", weight: 0.70 }
  - { link: "tok.1 -> out.3", weight: 0.15 }
  - { link: "tok.2 -> out.3", weight: 0.55 }
  - { link: "tok.3 -> out.3", weight: 0.30 }
  - { link: "tok.1 -> out.4", weight: 0.10 }
  - { link: "tok.2 -> out.4", weight: 0.20 }
  - { link: "tok.3 -> out.4", weight: 0.45 }
  - { link: "tok.4 -> out.4", weight: 0.25 }
```

*Source: causal self-attention, as in a decoder. The weights are invented for this example.*

## Signs between rows

`op` sets a sign before a row: the row adds to, takes from, multiplies or divides the one above it, or, with `=`, is their result, drawn under a rule as a sum is worked on paper.

```result sketch
title: The input for “animal” is its embedding plus its position
rows:
  - { id: emb, label: embedding, cells: ["0.9", "0.1", "0.6", "0.3"] }
  - { id: pos, label: position 2, op: "+", cells: ["0.84", "-0.42", "0.10", "0.99"] }
  - { id: input, label: input, op: "=", cells: ["1.74", "-0.32", "0.70", "1.29"] }
```

*Source: invented numbers.*

## Addresses and the messages they give

Groups and links name a row as `row`, one cell as `row.3` and a run as `row.1-4`; cells count from 1. A name the sketch does not have, a cell past a row's end or a link between rows that are not neighbours is an error that names the fix, and `richview check` prints it at its line. With `valu.2` for `value.2` in the attention sketch above:

```text
report.rmd:20 error sketch.address: `valu.2` names no row `valu`; did you mean `value`? The rows are `tok`, `score`, `scaled`, `share`, `value`, `out`
  fix: Name a row by its `id`; the rows are `tok`, `score`, `scaled`, `share`, `value`, `out`.
```

The [diagnostics reference](https://richview.ai/docs/recovery) lists every message a sketch can give.

## On a phone and on paper

Every column is as wide as the others, so every line keeps its place on its cells at any width. A column grows with the room up to a comfortable width and never shrinks below its widest cell. On a phone the cells and labels are set a little smaller; a sketch that is still wider than the screen scrolls sideways with its row labels pinned, and `richview check` tells you so before a reader finds out. On paper a sketch is kept on one page, with its tints and lines.

## For screen readers

A sketch is a table: the title names it, each label heads its row, a first row of tokens heads the columns and each brace heads its run of columns. A sign is read as a word ("plus", "equals"), and the lines are listed under the table with their weights, so nothing is only drawn.

## When to use another block

A sketch shows the steps of a calculation with a handful of numbers that you write. Numbers that come from data belong in a [table](https://richview.ai/docs/tables) or a [chart](https://richview.ai/docs/charts), which compute and check them for you.
