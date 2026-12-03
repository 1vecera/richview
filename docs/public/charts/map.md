---
title: Map
description: Map of countries coloured by value, or points placed by latitude and longitude.
styles: [scientific]
---

Use a map when the place is the point: countries coloured by a value, or points at known coordinates.

```chart
type: map
title: Subscribers on every inhabited continent, led by the United States and India
subtitle: Newsletter subscribers by country in thousands; the stronger the colour, the more
data:
  inline:
    - { country: United States, readers: 412 }
    - { country: India, readers: 288 }
    - { country: Germany, readers: 164 }
    - { country: United Kingdom, readers: 141 }
    - { country: Brazil, readers: 126 }
    - { country: Canada, readers: 97 }
    - { country: France, readers: 84 }
    - { country: Australia, readers: 71 }
    - { country: Japan, readers: 66 }
    - { country: Mexico, readers: 52 }
    - { country: Nigeria, readers: 47 }
    - { country: Indonesia, readers: 44 }
    - { country: Spain, readers: 39 }
    - { country: South Africa, readers: 31 }
    - { country: Argentina, readers: 28 }
    - { country: Poland, readers: 26 }
    - { country: Kenya, readers: 19 }
    - { country: Sweden, readers: 17 }
encoding: { region: country, y: readers }
axes:
  y: { label: Subscribers (thousands) }
```

## Source

````rmd
```chart
type: map
title: Subscribers on every inhabited continent, led by the United States and India
subtitle: Newsletter subscribers by country in thousands; the stronger the colour, the more
data:
  inline:
    - { country: United States, readers: 412 }
    - { country: India, readers: 288 }
    - { country: Germany, readers: 164 }
    - { country: United Kingdom, readers: 141 }
    - { country: Brazil, readers: 126 }
    - { country: Canada, readers: 97 }
    - { country: France, readers: 84 }
    - { country: Australia, readers: 71 }
    - { country: Japan, readers: 66 }
    - { country: Mexico, readers: 52 }
    - { country: Nigeria, readers: 47 }
    - { country: Indonesia, readers: 44 }
    - { country: Spain, readers: 39 }
    - { country: South Africa, readers: 31 }
    - { country: Argentina, readers: 28 }
    - { country: Poland, readers: 26 }
    - { country: Kenya, readers: 19 }
    - { country: Sweden, readers: 17 }
encoding: { region: country, y: readers }
axes:
  y: { label: Subscribers (thousands) }
```
````

## Fields that matter

- `type: map` with `encoding.region` for a country name or ISO code and `encoding.y` for the value that colours it
- Or `encoding.lat` and `encoding.lon` for points, with `encoding.size` for dot size and `encoding.color` for groups; a map needs one of the two
- A region the data does not name stays plain, and a name that matches no boundary is reported
- `style.projection` is `natural-earth` (default), `equal-earth`, `mercator` or `equirectangular`
- `axes.y` sets `label`, `format` and `unit` for the value; `encoding.facet` makes one panel per value; `style.ratio` sets the width to height ratio

## Interactions

- Hover or focus a country or a point to read its value; the pointer picks the shape it is inside, and a dark outline traces a country.
- Click a legend entry to toggle a group when points are coloured by group.
- Zoom and pan the map: drag a rectangle, Shift-drag, wheel with Ctrl or ⌘, pinch, keys or double-click; Escape or reset returns to the whole map.
- Open the Table view, Download PNG or CSV, or Expand the chart.
