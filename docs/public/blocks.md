---
title: Blocks and media
description: Working examples of every rich block, with source and resources you can reuse.
styles: [scientific]
---

Open the [live block tour](https://richview.ai/docs/gallery/blocks/) to try every block in one report. It includes local image, audio, video, captions and transcript files. The [format reference](https://richview.ai/docs/reference#rich-fences) supplies the exact fields and types; this page explains when to reach for each block.

## Evidence in charts, tables and metrics

A chart maps source columns to marks; choose a form in the [chart gallery](https://richview.ai/docs/charts). A table shows the observations and supports sorting, row limits and a total. `heat: true` on a numeric column shades its cells by value in the style's colours, `heat: diverging` on both sides of zero, and every cell still prints its number. A table of more than 10 rows gets a filter box that keeps the rows holding the typed text; `filter: true` or `false` decides, and `sortable: false` keeps the headings plain. For the compact tables analysis reports live on (column groups, row groups, sections, a format for each row, marked best values, icons, heat on any scale and pivots from long data) see [Tables](https://richview.ai/docs/tables). A metric states one authored value: it does not calculate itself from a chart. Keep that value and its evidence consistent.

````rmd
```metric
value: 450
label: Total orders
```

```table
title: Three fictional months
data:
  inline:
    - { month: Jul, orders: 120 }
    - { month: Aug, orders: 150 }
    - { month: Sep, orders: 180 }
columns:
  - { key: month, label: Month }
  - { key: orders, label: Orders, format: number, align: right }
total: true
```

*Source: fictional tutorial observations; 120 + 150 + 180 = 450.*
````

Every table has two tools at the end of the line under its title, beside the filter box where there is one. **Expand** opens the table over the whole window, as wide as its columns need. A table that fills the window has its title, tools and headings standing at the top while the rows scroll; a shorter one stands in the middle of the window with roomier rows and, where there is room, a slightly larger type and wider columns. Sorting and filtering still work, and a filter takes rows away without moving the headings; Escape, the browser's Back or the same button, now Close, returns it to its place. **Download** opens a CSV and an Excel (`.xlsx`) file beside it. Both files hold every row your data has, in your order, whatever the reader has sorted or filtered and including the rows folded under "Show remaining rows"; a total row is left out, because the rows already give it. Neither file has more precision than the table shows. The CSV is written as a chart's CSV is. The Excel file keeps numbers as numbers in the decimals of their column, a share as a percentage, a column of ISO dates as dates, and everything else as text, so it sorts and sums where it opens.

Try both on this table: expand it, filter for "ring", sort by price, then download the Excel file and open it.

````rmd
```table
title: Fuel prices at six stations
data:
  inline:
    - { day: "2024-03-01", station: "North, depot", price: 1.499, share: 0.452 }
    - { day: "2024-03-02", station: "Ring road", price: 1.519, share: 0.18 }
    - { day: "2024-03-03", station: "Old town", price: 1.5, share: 0.1 }
    - { day: "2024-03-04", station: "Airport", price: 1.689, share: 0.12 }
    - { day: "2024-03-05", station: "Ring road east", price: 1.509, share: 0.098 }
    - { day: "2024-03-06", station: "Harbour", price: 1.549, share: 0.05 }
columns:
  - { key: day, label: Day }
  - { key: station, label: Station }
  - { key: price, label: Price per litre, unit: €, decimals: 3 }
  - { key: share, label: Share of sales, format: percent, decimals: 1 }
max_rows: 4
```

*Source: fictional tutorial observations.*
````

Axis, table-column and metric formatting share a vocabulary. Percent formatting expects a fraction; a unit labels the value without converting it. Display rounding preserves the source observations. Expanded table-column entries let you give a column a label, format, unit and alignment.

## Keep the caveat near the claim

````rmd
```callout
kind: hold
title: A small sample
body: These observations are fictional. Replace the data and the authored total together.
```
````

Callout bodies support Markdown. Use a direction that matches the message and keep the evidence in the surrounding report.

## Images and header pictures

An image block needs a source and alt text. A frontmatter `title_image` opens the report with the same image vocabulary. Local image files are embedded by native export. Dimensions reserve space; captions explain what the picture contributes.

````rmd context=examples/elements
```image
src: media/nightingale.jpg
alt: Nightingale's original area diagrams of mortality in the Army in the East
caption: Florence Nightingale, Diagram of the Causes of Mortality in the Army in the East, 1858. David Rumsey Map Collection; public domain.
```
````

### Use a local picture

Save a PNG, JPEG, SVG, WebP or GIF inside your report folder and give `src` its relative path. The local picture appears in preview, exported HTML, PDF and a published report. This example shows a JPEG saved next to the report's CSV. [Publish the example in one command](https://richview.ai/docs/publishing#publish-a-folder-with-data-and-pictures).

{{report:geyser-waits}}

### Use a credited Unsplash photo

Credited Unsplash photos are the supported remote-image path for image blocks and header pictures. They remain hotlinks with visible credit. The reader needs the network for the photo; its box, alt text and credit remain offline. Other remote images must be saved inside the report folder. A Markdown image remains a local resource even when its URL points to Unsplash.

With `UNSPLASH_ACCESS_KEY` in the environment, `richview image search "calm sea" --orientation landscape` finds candidates. `richview image use` takes the chosen photo ID and `--as title-image` or `--as block`; it fetches metadata, registers a download and prints ready-to-paste YAML. The MCP photo tools do the same. `RICHVIEW_UNSPLASH_APP` selects the attribution campaign, and `RICHVIEW_UNSPLASH_API` can select a signing proxy. The [command reference](https://richview.ai/docs/tools) gives the accepted flags. Never put the key in source. Rendering does not register another download.

## Audio, video and transcripts

Players use native browser controls and need a title as their accessible name. Add transcripts; add a WebVTT captions file to video. The block tour uses a NASA mission recording and a silent archival video excerpt, with transcripts and captions.

````rmd context=examples/elements
```audio
src: media/apollo-step.mp3
title: Neil Armstrong's first words on the Moon
caption: Apollo 11, 21 July 1969 UTC. NASA Historical Sounds; public-domain mission recording.
transcript: media/transcript.md
```

```video
src: media/apollo-step.mp4
title: Buzz Aldrin comes down the lunar module ladder
caption: A 12-second silent excerpt from the Apollo 11 television video that NASA partially restored in 2009. NASA/Goddard Space Flight Center; public domain.
poster: media/apollo-poster.jpg
transcript: media/video-transcript.md
captions: media/captions.vtt
```
````

Local files and safe supported data URIs work. Remote audio, video and posters are not report-local resources. PDF output uses a poster or text card for video and links for audio. [The live tour](https://richview.ai/docs/gallery/blocks/) includes a transcript and captions so you can inspect the complete bundle.

## Embed an external page

````rmd
```embed
url: https://www.youtube-nocookie.com/embed/aqz-KE-bpKQ
height: 360
caption: An external player; its destination needs the network.
```
````

An embed needs HTTPS and an allowed host. The [embed reference](https://richview.ai/docs/reference#callouts-and-media) describes the host allowlist and sandbox rules. An authored `allow` list replaces the default. Embeds retain their external availability and privacy properties; they are not offline copies.

## Explain a figure as the reader scrolls

A scrolly block keeps one image or chart beside ordered narrative steps. Image steps set a view and an optional highlighted region. Chart steps set authored chart control states. Reduced motion keeps the narrative usable; the steps remain content rather than executable code.

````rmd context=examples/elements
```scrolly
title: Read Nightingale's original diagram
image:
  src: media/nightingale.jpg
  alt: Nightingale's original mortality diagrams, with the first winter on the right
steps:
  - title: The whole picture
    text: Compare both periods before looking closer.
    view: { x: 0, y: 0, zoom: 1 }
  - title: The first winter
    text: The area assigned to preventable disease dominates the first winter.
    view: { x: 0.35, y: 0.05, zoom: 1.6 }
```
````

The [scrolly fields](https://richview.ai/docs/reference#callouts-and-media) define both figure forms. Open the [block tour](https://richview.ai/docs/gallery/blocks/) for a running example with all its local files.
