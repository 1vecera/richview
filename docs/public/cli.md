---
title: Command line
description: Validate, inspect, render and preview the same saved source.
styles: [scientific]
---

One command takes a report from source to result. You read the format, check the source, fix what each finding names, and write a presentation to read.

Continue from [your first report](https://richview.ai/docs/first-report). Run these commands from the folder that holds `first-report/`.

## Read the format one section at a time

`learn` prints the guide your agent reads. Ask for the section you need: the whole guide is far longer than any one task uses.

```sh
richview learn grammar
richview learn chart-contract
richview learn anti-slop
```

`richview learn --help` lists the sections. The smallest, `anti-slop`, printed in full:

```text output
- Content leads. Every chart deserves an interpretation and every heading should make an evidence-backed claim.
- Keep analytical content identical across themes.
- Reuse the existing semantic styles and font assets; favor precise axes, units, restrained spacing and purposeful annotations.
- Preserve data provenance and label thinning decisions.
- Avoid generic dashboard grids, decorative gradients, glass effects, hover lifts and misleading chart scales.
- Add chrome only when it helps someone author or understand the story.
```

You read the sections from the installed build, so the guide and the checker agree. Replace `anti-slop` with `grammar` in the last command and you read the grammar section instead, a much longer one.

## Start a report and validate its structure

`init` starts a report folder from the template and never overwrites one. `validate` checks the structure without rendering it:

```sh
richview init first-report
richview validate first-report/report.rmd
```

```text output
Created /Users/<you>/first-report/report.rmd
Try: '/Users/<you>/.richview/bin/richview' serve '/Users/<you>/first-report/report.rmd'  ·  '/Users/<you>/.richview/bin/richview' check '/Users/<you>/first-report/report.rmd'
Valid, 3 rich blocks
```

Run `init` again on the same folder and it prints that the report already exists, that nothing was written, and exits 1. The commands below use this starter, which draws its chart from invented figures in `data/visits.csv`.

## Let check tell you what to fix

`check` renders the report and returns every diagnostic and each chart's geometry. A clean report prints one line:

```sh
richview check first-report/report.rmd
```

```text output
Checked 1 chart: clean
```

A finding names the line, its level, a code and the problem. Remove the source note under the chart and `check` warns:

```text
report.rmd:18 warning block.source: This block has no source note
Checked 1 chart: issues
```

An info records what the renderer did and needs no change. The NASA example of [your first report](https://richview.ai/docs/first-report#make-a-report-from-your-own-data) draws a line chart whose last labels have no room:

```sh
richview check nasa-temp/report.rmd
```

```text
report.rmd:16 info chart.label-dropped: '−0.18' was not drawn: no clear position
report.rmd:16 info chart.label-dropped: '1.28' was not drawn: no clear position
Checked 1 chart: clean
```

An error stops the chart. Change `type: bar` to `type: lin` in the starter and `check` prints the line, the problem and a `fix:` line:

```text
report.rmd:19 error block.schema: chart.type 'lin' is not a known chart type; did you mean 'line'?
  fix: Set `chart.type` to `line`.
Checked 0 charts: issues
```

Change it to `type: line`: the error and its fix line go, and the chart is checked.

With `--format json` the same check prints one object, for an agent or a script that reads the result. This is the finding for a data file that is not in the report folder; a chart type typo also carries an `expected` field that lists the valid chart types:

```sh
richview check first-report/report.rmd --format json
```

```json
{"charts":[],"diagnostics":[{"code":"report.asset.missing","column":9,"fix":"Add the missing asset to the report folder or correct its path.","level":"error","line":21,"message":"Asset 'data/missing.csv' is absent from the report folder. Add the file there or correct its report-relative path.","path":"chart.data.csv","tag":"chart"}],"ok":false,"output":null,"status":"issues"}
```

Exit status is 0 when no finding is an error, 1 on any error and 2 on a usage error. The warning above exits 0, because no finding is an error. The `asset` and `image` commands exit 2 on invalid input or configuration and 3 when a transfer or a photo request fails, and `asset` exits 4 on a verification mismatch.

`check` measures charts at the width readers get. Measure at another width with `--chart-width`, for example `--chart-width 390`.

## Check a folder of reports at once

`check reports` checks every report below the folder. The folder that holds one report stands for that report, so `richview check first-report` checks `first-report/report.rmd`.

```sh
richview init reports/q1
richview init reports/q2
richview check reports
```

```text output
reports/q1/report.rmd: Checked 1 chart: clean
reports/q2/report.rmd: Checked 1 chart: clean
2 reports, 0 with errors
```

Each report's findings and result line start with its own path, the last line counts the reports with errors, and the command exits 1 when any report has an error. With `--format json` the one object holds each report's own result under `reports`. Put a report with `type: lin` in the folder and run `richview check reports` again: its error carries its own path, the last line reads `2 reports, 1 with errors` and the exit status is 1.

## Write the same report in another style

`generate` writes the report into the report folder's `Rendered/` folder. With `--style air` and `-o review.html` it writes `first-report/Rendered/review.html` beside `report.html`; each file is about 2 MB:

```sh
richview generate first-report/report.rmd --style air -o review.html
```

```text output
Generated /Users/<you>/first-report/Rendered/review.html (3 rich blocks)
```

An output name changes the file name inside `Rendered/`, not the output root. `--style` supplies the complete style list for this call and replaces the source's list; it does not edit the source, so the saved report keeps the presentation you chose. `--to pdf` writes a PDF in place of the interactive report. Leave `--style` and `-o` out and `Rendered/report.html` holds the style the source names.

## Preview one report while you edit it

`serve` previews one report in a browser and reloads it when the folder changes. It takes one report, keeps running until stopped, and by default binds to 127.0.0.1 on port 4711:

```sh
richview serve first-report/report.rmd
```

```text output
RichView at http://127.0.0.1:4711 (data: <a temporary folder>)
```

Add `-p 4712` to the command and the preview serves on port 4712 instead. `serve` and `publish` take a single report, where `check` and `generate` also take a folder.

## Use the command for the job

| You want to… | Use |
| --- | --- |
| Start a report folder from the template, never overwriting it | `init` |
| Check the structure of a report without rendering it | `validate` |
| Render the report and return every diagnostic and each chart's geometry | `check` |
| Write the self-contained report, or a PDF, into `Rendered/` | `generate` |
| Preview one report in a browser, with reload on save | `serve` |
| Print the authoring guide, or one section of it | `learn` |
| Connect an agent over stdio | `mcp` |
| Create a report or publish another version at its address | `publish` |
| Run RichView Cowork, the report server | `server` |
| Delete, pin, unpin or regenerate a stored report on a server | `report` |
| Upload, verify and abort integrity-pinned remote data and media | `asset` |
| Search for a photo and place a credited photo in a report | `image` |
| Update the installer-owned CLI and SQL worker, or restore the previous release | `update` |
| Sign this computer in to a RichView server, so publishing needs no token again | `login` |
| Forget the sign-in this computer keeps for a server | `logout` |

`publish` creates a private report by default and prints its address. Keep the slug and raise the version to publish a revision. Use `--new` when you want the same file to create a second address on that server. Local preparation with `check` and `generate` stores nothing on a server; `publish` is the command that stores a version.

`login` signs this computer in to a server, through the browser by default, with `--device` for a short code confirmed on any device, `--with-token` to read a token from standard input, and `--no-browser` to print a code and a page address instead. `logout` forgets the sign-in kept for a server. `update` installs updates to the installer-owned CLI and SQL worker, with `--rollback` to restore the previous installation without downloading anything, `--allow-downgrade` for a manual update to an older release, and `--auto on` or `--auto off` for silent installs or notifications. `serve`, `server` and `mcp` keep running until stopped, and `asset` and image commands print their own JSON results.
