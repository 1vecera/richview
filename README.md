<p align="center">
  <a href="https://richview.ai">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/readme/logo-dark.svg">
      <img src="docs/readme/logo-light.svg" width="300" alt="RichView">
    </picture>
  </a>
</p>

<h3 align="center">Let your agent present.</h3>

<p align="center">
  Your coding agent writes plain text and data. RichView turns it into an interactive report: one HTML file you can open and share.
</p>

<p align="center">
  <a href="https://github.com/1vecera/richview/releases/latest"><img src="https://img.shields.io/github/v/release/1vecera/richview?style=flat-square&color=1A6DAC&label=release" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-1A6DAC?style=flat-square" alt="MIT licence"></a>
  <img src="https://img.shields.io/badge/platforms-macOS%20%7C%20Linux%20%7C%20Windows-1A6DAC?style=flat-square" alt="macOS, Linux and Windows">
  <a href="https://richview.ai/docs/mcp"><img src="https://img.shields.io/badge/MCP-server-1A6DAC?style=flat-square" alt="MCP server"></a>
</p>

<p align="center">
  <a href="https://richview.ai"><b>Website</b></a> &nbsp;·&nbsp;
  <a href="#try-it"><b>Install</b></a> &nbsp;·&nbsp;
  <a href="https://richview.ai/playground"><b>Try it in your browser</b></a> &nbsp;·&nbsp;
  <a href="https://richview.ai/docs/charts">Charts</a> &nbsp;·&nbsp;
  <a href="https://richview.ai/docs">Docs</a>
</p>

<p align="center">
  <a href="#what-your-agent-writes">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/hero-still.webp">
      <img src="docs/readme/hero.webp" width="100%" alt="On the left, a Rich Markdown chart block is written line by line and richview generate runs; on the right, the rendered report scrolls to a line chart of life expectancy by world region, which draws itself in. Then a second report plays a bubble chart of babies per woman against life expectancy, country by country, from 1960 to 2020.">
    </picture>
  </a>
</p>

<p align="center"><sub>Two real reports, rendered by <code>richview generate</code> from <a href="assets/landing/anchor/report.rmd">Longer lives</a> and <a href="docs/public/gallery/families-and-lives/report.rmd">Families and longer lives</a> in this repository.</sub></p>

https://github.com/user-attachments/assets/bec09472-c6ce-407a-848a-6c1edc3b0d09

## Try it

**Ask your agent.** Paste this into Claude Code, Codex, Cursor or another coding agent that can run commands:

```text
Install RichView from https://github.com/1vecera/richview/releases/latest and
run richview learn. Then make me a beautiful report from my data, or from the
starter example if I have none. Check it, fix anything it flags, and show me
the result. Keep everything on my machine.
```

**Or install it yourself.** On **macOS / Linux**, run the following; on Windows, use [PowerShell](https://richview.ai/docs/install#windows).

```sh
curl -fsSL https://github.com/1vecera/richview/releases/latest/download/install.sh | sh
export PATH="$HOME/.richview/bin:$PATH"
richview --help
```

The installer verifies the archive's checksum, puts everything in `~/.richview` and leaves your shell configuration alone, so add the `PATH` line to your profile to keep it. The [install guide](https://richview.ai/docs/install) covers removal and building from source.

**Or install nothing.** Write and render a report in your browser in the [playground](https://richview.ai/playground).

| Platform | Status |
| --- | --- |
| macOS on Apple Silicon | Supported |
| Linux x64, glibc 2.35 or newer | Supported. SQL queries and Parquet files also need kernel 6.2 or newer with Landlock ABI 3. |
| Windows x64 | Supported, with the same features. Tested on Windows Server 2025; the programs are unsigned. |
| Intel Mac | Use the playground. |

## 56 chart types, one short block each

<p align="center">
  <a href="https://richview.ai/docs/charts"><img src="docs/readme/charts.webp" width="100%" alt="Sixteen charts on a dark page, four to a row, each named by its type: a line chart of e-bikes overtaking classic bikes, a Sankey diagram of a vegetable harvest, 3-D bars of rainfall by season, a sunburst of a weekday's hours, a streamgraph of outdoor shop sales, a chord diagram of ferry passengers, a candlestick chart of a share price, packed bubbles of export earnings, a world map of subscribers, density curves of hawk weights, a 3-D surface of crop yield, a flow chart of a nightly data run, an alluvial diagram of household waste, a word cloud of guesthouse reviews, a gauge of air quality and a ribbon chart of court bookings."></a>
</p>

From a line chart to a Sankey diagram, a flow chart, a map or a 3-D surface, every chart is a short block of YAML: its type, its data and what goes where. RichView draws it, labels it and lays it out for a phone and a desktop. The [chart gallery](https://richview.ai/docs/charts) has a live example and copyable source for every type.

<p align="center"><sub>Sixteen of the gallery's examples, rendered in Sleek by <code>richview generate</code> from <a href="docs/public/charts/">their pages</a> in this repository.</sub></p>

## Readers explore the numbers

<p align="center">
  <a href="https://richview.ai/docs/chart-reference#inspect-expand-and-download">
    <picture>
      <source media="(prefers-reduced-motion: reduce)" srcset="docs/readme/explore-still.webp">
      <img src="docs/readme/explore.webp" width="100%" alt="A report's line chart of monthly CO₂ at Mauna Loa since 1958. The pointer moves along the line and a readout names each month's value; a drag across the last few years zooms in to show the yearly up and down of the seasons, with an overview strip below; a double-click returns to the whole record.">
    </picture>
  </a>
</p>

Point at any value to read it. Drag across a chart to zoom, and double-click to return. Every chart opens the table behind it, downloads its values as CSV or the view as a picture, and expands for a closer look; a playback chart moves through the years at the press of play, as in the [Gapminder example](https://richview.ai/docs/charts/gapminder). A line chart draws [half a million points](https://richview.ai/docs/charts-half-million) and still gives the exact reading under the pointer. [Inspect, expand and download](https://richview.ai/docs/chart-reference#inspect-expand-and-download) lists every interaction.

## More than charts

<p align="center">
  <a href="https://richview.ai/docs/elements"><img src="docs/readme/blocks.webp" width="100%" alt="Five blocks cropped from real reports in the Air style, each labelled with its tag: three metrics of global temperature, a callout on five record years, a table of the warmest years with a heat-shaded column and a filter box, a sketch that works out a death rate step by step, and an image of Florence Nightingale's diagram with its credit."></a>
</p>

A report is Markdown with tagged blocks. Tables shade a column by value, sort by any heading, filter their rows and download as CSV or Excel, and a pivot table sums a measure across two fields. Metrics state the number that matters, callouts keep the caveat beside the claim, and sketches show how a number is worked out. Pictures carry their credits, audio and video their transcripts, and code, mathematics, expands, embedded pages and figures that change as the reader scrolls sit in the same text. The [elements gallery](https://richview.ai/docs/elements) shows each one live, and [Tables](https://richview.ai/docs/tables) goes deep on the table.

## One source, every style

<p align="center">
  <img src="docs/readme/style-sleek.webp" width="270" alt="The Longer lives report in Sleek, the default: light sans-serif type and bright lines on a near-black page.">
  <img src="docs/readme/style-air.webp" width="270" alt="The same report in Air: sans-serif type on a white page.">
  <img src="docs/readme/style-scientific.webp" width="270" alt="The same report in Scientific: serif type on a warm off-white page, with the chart's subtitle set under it as a caption.">
  <img src="docs/readme/style-brutalist.webp" width="270" alt="The same report in Brutalist: heavy condensed capitals between thick black rules.">
  <img src="docs/readme/style-hand-drawn.webp" width="270" alt="The same report in Hand-drawn: marker capitals and black pencil lines told apart by dashes and point markers.">
  <img src="docs/readme/style-brand.webp" width="270" alt="The same report in an invented company's brand: its logo and name in the header, its serif typeface for the headings and its own colours for the lines.">
</p>

RichView ships five main styles and five more presets. Choose one in the frontmatter (`styles: [scientific]`) or with `--style scientific` on the command line. A small `report.rstyle.yaml` beside the report sets your colours, typefaces and logo, so every report your agent writes comes out in your brand. See the [styles guide](https://richview.ai/docs/styles).

<p align="center"><sub>The <a href="assets/landing/anchor/report.rmd">Longer lives</a> report, rendered by <code>richview generate</code> in each style; the last is the invented Tidewell Health's <a href="assets/landing/brand/company.rstyle.yaml">style file</a> over Air.</sub></p>

## Slides from the same data

<p align="center">
  <a href="https://richview.ai/docs/slides"><img src="docs/readme/slides.webp" width="100%" alt="Four slides of a deck on the warmest years on record, in Sleek: a cover, a line chart of the global temperature index since 1880, bullet points beside a bar chart of twenty-year means, and three big numbers for the three warmest years."></a>
</p>

A `.rslide` deck places charts, tables, numbers and text on a grid, one screen a slide, in every style. Present it in the browser with the keyboard, a click or a swipe, and print it to PDF one slide a page. [Slides](https://richview.ai/docs/slides) shows the deck above live.

<p align="center"><sub>The <a href="docs/public/gallery/warmest-years/deck.rslide">warmest years deck</a>, rendered by <code>richview generate</code>.</sub></p>

## Share it

- **One file.** `richview generate` writes one HTML page with its runtime, fonts and data inside. Mail it or put it on a drive: it opens in a browser with its charts live and nothing to install.
- **A PDF.** `richview generate report.rmd --to pdf` prints it with a local Chromium, Chrome or Edge. See [HTML and PDF export](https://richview.ai/docs/export).
- **A link.** `richview publish` sends the report to RichView Cowork, the report server: hosted by RichView at [app.richview.ai](https://app.richview.ai), or [your own](https://richview.ai/docs/self-hosting) with `richview server`. Each version keeps a permanent address, new reports stay private until you share them, and the [online editor](https://richview.ai/docs/online-editor) changes a published report in the browser.

```sh
richview publish first-report/report.rmd --slug first-report
```

The first publish signs this computer in through your browser, or with a short code on a computer without one; scripts set `RICHVIEW_SERVER` and `RICHVIEW_TOKEN`. Follow the [hosted walkthrough](https://richview.ai/docs/publishing#publish-to-the-hosted-server) or [try a server on your own computer](https://richview.ai/docs/publishing#try-your-own-server-on-this-computer); [publishing and access](https://richview.ai/docs/access) covers permissions, pinning and deletion.

## Built for agents

<p align="center">
  <a href="https://richview.ai/docs/mcp"><img src="docs/readme/agent.webp" width="100%" alt="A terminal: richview check reports that the chart block on line 6 has no source note; the agent appends a source line to report.rmd; richview check now reports the chart clean; richview generate writes Rendered/report.html."></a>
</p>

- **`richview learn`** prints the authoring guide, whole or one section at a time, so the agent knows the format before it writes.
- **`richview check`** validates the source and lays out every chart at a phone and a desktop width. With `--format json` it returns each finding with its line and code, and a summary of what each chart shows, so the agent fixes what is broken before you see it.
- **`richview mcp`** serves the same tools over MCP to Claude Code, Codex, Cursor and other clients, and the [skill](skill/SKILL.md) gives an agent the workflow in about 260 words. See [MCP setup](https://richview.ai/docs/mcp) and the [CLI](https://richview.ai/docs/cli).

Everything runs on your machine. Data comes from inline rows, CSV and Parquet files, SQL through a local DuckDB or Parquet connector, or a MetricFlow project ([data and connectors](https://richview.ai/docs/data)); the report carries the resulting rows, never a live connection.

## Where you work

- **VS Code.** The extension in each [release](https://github.com/1vecera/richview/releases/latest) opens a report beside its live preview, with completion, formatting, export and publishing. See the [VS Code guide](https://richview.ai/docs/vscode).
- **The browser.** The [playground](https://richview.ai/playground) edits a report beside its preview, compares styles and exports a draft, with no install.
- **Your own code.** [RichView Charts](https://richview.ai/docs/charts-library) draws the same charts from JavaScript, Python and Rust: `npm install @richviewai/richview-charts` or `pip install richview-charts`.

## What your agent writes

Rich Markdown (`.rmd`) is plain Markdown with blocks such as `chart`, `table`, `metric` and `callout`. This is the source of the line chart at the top of this page. The whole report, [`assets/landing/anchor/report.rmd`](assets/landing/anchor/report.rmd), adds a title photo, a source note, two paragraphs and a table:

````text
---
title: Longer lives
description: Life expectancy at birth in Gapminder's four world regions, 1950 to 2019.
version: 1.0.0
author: RichView example
date: 2026-11-07
styles: [sleek, report.rstyle.yaml]
---

```chart
type: line
title: Every region gained at least 14 years
subtitle: The years a newborn could expect to live, by world region
data:
  csv: data/life-expectancy-by-region.csv
encoding: { x: year, y: life, color: region }
axes:
  x: { format: year }
  y: { label: Years, min: 40 }
style: { ratio: "2:1" }
annotations:
  - { kind: point, at: { x: 1960, y: 40.7 }, text: "Famine in China, 1959–61" }
```
````

The agent writes the story and the data; RichView owns the typography, the charts and the layout. The source, style file and CSV come to about 7 KB and diff and review like code, and the same source renders the same way every time. The rendered page is about 1.6 MB, because it carries its runtime and fonts.

## Your first report

```sh
richview init first-report                      # a starter report folder
richview check first-report/report.rmd          # diagnostics and per-chart checks
richview generate first-report/report.rmd       # writes first-report/Rendered/report.html
```

Open `first-report/Rendered/report.html` in a browser, edit `report.rmd` and generate again. [Your first report](https://richview.ai/docs/first-report) walks through it step by step, with a live preview that reloads as you edit.

## Documentation

- [Install](https://richview.ai/docs/install) and [your first report](https://richview.ai/docs/first-report)
- [Authoring guide](https://richview.ai/docs/authoring), [chart gallery](https://richview.ai/docs/charts), [elements](https://richview.ai/docs/elements), [tables](https://richview.ai/docs/tables), [styles](https://richview.ai/docs/styles) and [slides](https://richview.ai/docs/slides)
- [CLI](https://richview.ai/docs/cli), [MCP](https://richview.ai/docs/mcp), [VS Code](https://richview.ai/docs/vscode) and [RichView Charts](https://richview.ai/docs/charts-library)
- [HTML and PDF export](https://richview.ai/docs/export), [publishing](https://richview.ai/docs/publishing), [the online editor](https://richview.ai/docs/online-editor) and [self-hosting](https://richview.ai/docs/self-hosting)
- [The `.rmd` format specification](docs/RMD-SPEC.md)
- [Examples](examples/) in this repository: [`first-report`](examples/first-report/report.rmd) is a small starter with a CSV, [`every-block`](examples/every-block/report.rmd) uses every block and chart type, and [`openai-vs-anthropic`](examples/openai-vs-anthropic/README.md) is a larger sourced research report.

The sources of the documentation pages are in [`docs/public/`](docs/public/).

## Contributing and problems

Found a bug, or a report that renders badly? [Open an issue](https://github.com/1vecera/richview/issues) with the smallest `.rmd` that shows it, your RichView version and your platform.

To change RichView itself, read [CONTRIBUTING.md](CONTRIBUTING.md) for the source build, the checks and the rules the code keeps. Pull requests go to `main`. [AGENTS.md](AGENTS.md) holds the same rules for coding agents.

## Licence

MIT, everywhere: every crate, the VS Code extension, the documentation, the examples and the tooling. See [LICENSE](LICENSE). Bundled fonts keep their own licences and notices, which are packaged with each build, and third-party example data keeps its own licence, recorded beside the data.
