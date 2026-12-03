---
title: Word cloud
description: Word cloud for the words or topics of a text sized by how often they occur.
styles: [scientific]
---

Use a word cloud for a first look at which words matter most in a text or a list of topics. Reach for a bar chart when readers need to compare the values.

```chart
type: wordcloud
title: The quiet and the breakfast come up most in the guesthouse's reviews
subtitle: Words used most often in 1,200 reviews of a mountain guesthouse
data:
  inline:
    - { word: quiet, reviews: 412 }
    - { word: breakfast, reviews: 388 }
    - { word: view, reviews: 301 }
    - { word: friendly, reviews: 274 }
    - { word: clean, reviews: 236 }
    - { word: trails, reviews: 198 }
    - { word: sauna, reviews: 171 }
    - { word: fireplace, reviews: 143 }
    - { word: cosy, reviews: 128 }
    - { word: hosts, reviews: 117 }
    - { word: garden, reviews: 96 }
    - { word: homemade, reviews: 88 }
    - { word: stars, reviews: 74 }
    - { word: parking, reviews: 63 }
    - { word: spacious, reviews: 57 }
    - { word: dogs, reviews: 49 }
    - { word: wifi, reviews: 41 }
    - { word: steep, reviews: 33 }
    - { word: remote, reviews: 28 }
    - { word: cold, reviews: 19 }
encoding: { label: word, y: reviews }
axes:
  y: { label: Reviews }
```

## Source

````rmd
```chart
type: wordcloud
title: The quiet and the breakfast come up most in the guesthouse's reviews
subtitle: Words used most often in 1,200 reviews of a mountain guesthouse
data:
  inline:
    - { word: quiet, reviews: 412 }
    - { word: breakfast, reviews: 388 }
    - { word: view, reviews: 301 }
    - { word: friendly, reviews: 274 }
    - { word: clean, reviews: 236 }
    - { word: trails, reviews: 198 }
    - { word: sauna, reviews: 171 }
    - { word: fireplace, reviews: 143 }
    - { word: cosy, reviews: 128 }
    - { word: hosts, reviews: 117 }
    - { word: garden, reviews: 96 }
    - { word: homemade, reviews: 88 }
    - { word: stars, reviews: 74 }
    - { word: parking, reviews: 63 }
    - { word: spacious, reviews: 57 }
    - { word: dogs, reviews: 49 }
    - { word: wifi, reviews: 41 }
    - { word: steep, reviews: 33 }
    - { word: remote, reviews: 28 }
    - { word: cold, reviews: 19 }
encoding: { label: word, y: reviews }
axes:
  y: { label: Reviews }
```
````

## Fields that matter

- `type: wordcloud` with `encoding.label` for the word and `encoding.y` for its value, such as a count
- A word's size follows the square root of its value between the smallest size the chart text allows and a largest that fits the plot, on one scale in every panel; words are set horizontally and coloured along the style's ramp by the same value
- Words go in from the largest to the smallest at the first free place out of the centre, so the same data always gives the same picture
- A word that finds no room is not drawn and is reported, and stays in the readouts, the table and the keyboard order, where its readout names it and nothing is outlined; a panel takes at most 150 words, and above that the chart is not drawn and `check` raises `chart.limit-exceeded` naming the limit and the count
- A row without a word or a value above zero is left out and reported
- The share in a readout is computed by RichView and marked as derived
- `encoding.facet` makes one cloud per value; `axes.y.label` names the value

## Interactions

- Hover or focus a word to read its value and its share. A dark outline marks the word.
- Open the Table view, Download PNG or CSV, or Expand the chart.
