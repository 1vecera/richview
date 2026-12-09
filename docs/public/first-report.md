---
title: Your first report
description: From an empty folder to an interactive report, then to your own data.
styles: [scientific]
---

Install RichView, make a report and open it in a few minutes, or hand the job to your agent. You need a terminal and a browser, and the report at the end is one HTML file.

{{finished-report}}

## Paste one sentence; the agent does the rest

Paste this prompt into a coding agent that can read your files and run commands, and the agent installs RichView, writes the report, checks it and shows you the file.

```text
{{agent-prompt}}
```

Nothing is uploaded: publishing is a separate step you must ask for. The agent writes ordinary Rich Markdown and data files on your computer, which you can read, put in Git and keep working on after an interrupted session. Review the interpretation as well as the chart.

To build the report from your own data, add the file and your question to the prompt.

## Install RichView with one command

One command installs RichView into a new `~/.richview` folder. In a test run of the release installer it took about three seconds and used 62 MB. It removes its temporary download files, does not overwrite an existing `~/.richview`, does not change your shell configuration and starts no service.

### macOS and Linux

{{native-install}}

```text output
Installed RichView 3.2.2 (commit 86d6fdb965) in /Users/<you>/.richview
Add /Users/<you>/.richview/bin to PATH, or invoke /Users/<you>/.richview/bin/richview directly.
Start a report: '/Users/<you>/.richview/bin/richview' init my-report
Agent MCP command: '/Users/<you>/.richview/bin/richview' mcp
Run your own report server, RichView Cowork: '/Users/<you>/.richview/bin/richview' server --help
When you publish, choose RichView Cowork hosted by RichView at app.richview.ai, or your own server; no hosted service was started.
Uninstall: sh '/Users/<you>/.richview/uninstall.sh' --uninstall --prefix '/Users/<you>/.richview'
```

The output names the next command, so nothing else needs finding. Until `bin` is on your PATH, run `richview` by its full path, such as `~/.richview/bin/richview init first-report`.

### Windows

{{windows-install}}

The installer verifies the archive and installs into a new `.richview` folder in your home folder, and starts no service.

You need macOS on Apple silicon, Linux x64 with glibc 2.35 or newer, or Windows x64. [Install and update](https://richview.ai/docs/install) covers kernel notes for SQL and Parquet on Linux, Windows details, updating and uninstalling.

## Make the smallest useful report in four commands

Four commands take under a second. In a fresh working folder, run:

```sh
richview init first-report
richview validate first-report/report.rmd
richview check first-report/report.rmd
richview generate first-report/report.rmd
```

```text output
Created /Users/<you>/first-report/report.rmd
Try: '/Users/<you>/.richview/bin/richview' serve '/Users/<you>/first-report/report.rmd'  ·  '/Users/<you>/.richview/bin/richview' check '/Users/<you>/first-report/report.rmd'
Valid, 3 rich blocks
Checked 1 chart: clean
Generated /Users/<you>/first-report/Rendered/report.html (3 rich blocks)
```

`init` creates `report.rmd` and `data/visits.csv`. `validate` checks syntax, schema and local resources without rendering. `check` renders the report and measures each chart. An info, such as a label left out for lack of room, needs no change. Each command prints text for a person; with `--format json` it prints one object for an agent or a script, in which `status: clean` means no errors or warnings and `ok: true` can still include warnings.

The frame below is the starter's own chart block, so the source shown is the text that draws the chart.

```result chart context=docs/public/examples/first-report
type: bar
title: Direct visits lead, search follows
data: { csv: data/visits.csv }
encoding: { x: source, y: visits }
axes:
  y: { label: Visits }
```
*Source: Fictional example data in data/visits.csv; the figures are invented.*

- **One report file in the folder.** Keep exactly one `.rmd` in each report folder, including its subfolders. Store source backups outside that folder or use Git. Generated files go into `Rendered/` with a capital R.
- **The metric is written, the bars are read.** The chart reads `data/visits.csv`, while the 910 in the metric is written in `report.rmd`. The next section changes both.

## Open `first-report/Rendered/report.html`

Open the generated file in your browser: it is a complete interactive report and needs no server. Hover or focus the chart to read its values, open the table behind it and download those values. The same CSV rows draw the bars and fill the table, so the values behind a bar are never a second copy.

```result table context=docs/public/examples/first-report
title: The table behind the chart
description: The visits the bar chart draws.
data:
  csv: data/visits.csv
columns:
  - {key: source, label: Source, stub: true}
  - {key: visits, label: Visits}
```
*Source: Fictional example data in data/visits.csv; the figures are invented.*

Keep the source beside the result while you work: you edit `report.rmd`, run `richview generate first-report/report.rmd` again and reopen the file.

## Change one number and make it again

Change `Direct,420` to `Direct,520` in `first-report/data/visits.csv`, and `value: 910` to `value: 1010` in `first-report/report.rmd`. The chart reads the CSV, but the metric is written in the source, so the number has to change in both places; one edit on its own leaves the report disagreeing with itself.

Run `richview check first-report/report.rmd` and `richview generate first-report/report.rmd`, then reopen the HTML. The Direct bar shows 520 visits and **Visits this week** totals 1,010. Run `check` before `generate`, so a wrong edit is reported before a new file replaces the one you have open.

To restore the starter, change `Direct,520` back to `Direct,420` and `value: 1010` back to `value: 910`, then check and generate again.

## Keep a preview open while you edit

Run the local preview on the same report:

```sh
richview serve first-report/report.rmd --port 4711
```

```text output
RichView at http://127.0.0.1:4711 (data: <a temporary folder>)
```

Open `http://127.0.0.1:4711/`. The line names the address and the temporary folder the preview keeps its data in. Save an edit to the source or its data and the page reloads, with no `generate` in between. Stop the command with Ctrl+C. The server binds to loopback by default, so it is a preview of one local report.

## Make a report from your own data

The same path carries real data. This example draws 146 annual values from 1880 to 2025, and you can download its [source](https://richview.ai/docs/examples/nasa-temp/report.rmd) and its [data](https://richview.ai/docs/examples/nasa-temp/data/annual.csv), or attach the CSV to an agent prompt:

```text prompt
Make a report from the attached annual.csv: which year was warmest?
```

```result chart context=docs/public/examples/nasa-temp
type: line
title: Each of the last three years is hotter than any year before 2016
data: { csv: data/annual.csv }
encoding: { x: year, y: anomaly }
axes:
  y: { label: "°C above the 1951 to 1980 average" }
annotations:
  - { kind: point, at: { x: 2024, y: 1.28 }, text: "2024: 1.28" }
```
*Source: NASA GISS Surface Temperature Analysis (GISTEMP v4), Land-Ocean annual mean, J-D column, retrieved 8 December 2026. 2026 is left out because the year is not complete.*

The report reads as a claim title, a metric for the warmest year, the chart, a source line and a callout that says what the 1951 to 1980 baseline means, so 1.28 is not read against 1880. Checked as it stands, it prints infos for labels left out for lack of room and ends `Checked 1 chart: clean`.

## Take a finished example apart

The [orders example](https://richview.ai/docs/example/Rendered/report) uses a different fictional dataset to show a metric, a table, a caveat and local styling. Download its [source](https://richview.ai/docs/example/report.rmd), [style YAML](https://richview.ai/docs/example/report.rstyle.yaml) and [CSV](https://richview.ai/docs/example/data/orders.csv) into this layout:

```text
orders/
  report.rmd
  report.rstyle.yaml
  data/orders.csv
```

## Fix the report when check finds a problem

`check` prints the line, the problem and a `fix:` line saying what to change. Two common findings look like this, and [Diagnostics and repair](https://richview.ai/docs/recovery) covers more of them.

Change `type: bar` to `type: lin` in the starter and run `check`:

```text
report.rmd:19 error block.schema: chart.type 'lin' is not a known chart type; did you mean 'line'?
  fix: Set `chart.type` to `line`.
Checked 0 charts: issues
```

Change `csv: data/visits.csv` to `csv: data/missing.csv` and run `check`:

```text
report.rmd:21 error report.asset.missing: Asset 'data/missing.csv' is absent from the report folder. Add the file there or correct its report-relative path.
  fix: Add the missing asset to the report folder or correct its path.
Checked 0 charts: issues
```

Set `type: line`, or put the CSV path back, and run `check` again: the error is replaced by `Checked 1 chart: clean`.

## Next

Continue with the [command line](https://richview.ai/docs/cli), [choose a style](https://richview.ai/docs/styles), [connect your agent](https://richview.ai/docs/mcp), or [learn the source format](https://richview.ai/docs/authoring).
