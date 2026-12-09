---
title: Diagnostics and repair
description: Start with the saved source and one useful diagnostic.
styles: [scientific]
---

Keep the `.rmd` and its local resources as the working state; `Rendered` can be regenerated. The two repairs below start from the starter that `richview init first-report` creates: run `check`, read the first diagnostic, fix the source, and run `check` again.

## Fix a chart type that is not known

Change `type: bar` to `type: lin` in the starter chart, then run `check`:

```sh
richview check first-report/report.rmd
```

```text
report.rmd:19 error block.schema: chart.type 'lin' is not a known chart type; did you mean 'line'?
  fix: Set `chart.type` to `line`.
Checked 0 charts: issues
```

The diagnostic names the chart type, suggests `line`, and the `fix:` line gives the value to set. Set `type: line` and run `check` again:

```text output
Checked 1 chart: clean
```

Change `type: line` back to `type: lin` and the same error returns at line 19.

## Fix a missing data file

In the starter, change `csv: data/visits.csv` to `csv: data/missing.csv`, then run `check`:

```sh
richview check first-report/report.rmd
```

```text
report.rmd:21 error report.asset.missing: Asset 'data/missing.csv' is absent from the report folder. Add the file there or correct its report-relative path.
  fix: Add the missing asset to the report folder or correct its path.
Checked 0 charts: issues
```

The message names the absent asset and its report-relative path, and the fix line gives both repairs: add the file or correct the path. Restore `csv: data/visits.csv` and run `check` again:

```text output
Checked 1 chart: clean
```

With `--format json`, the same diagnostic travels as one record with code `report.asset.missing`, line 21, column 9 and path `chart.data.csv`. Keep the data inside its report folder: pointing `csv:` at a remote URL does not repair the missing file, it brings a `report.asset.escape` error instead.

## Start from the saved source

After an interrupted session, read the saved source, validate it and continue from the first hard failure:

```sh
richview validate first-report/report.rmd
richview check first-report/report.rmd
richview generate first-report/report.rmd
```

## Diagnose by symptom

| Symptom | Next action |
| --- | --- |
| Multiple `.rmd` sources or an escaping path | Put each report in its own folder; move source backups outside it; fix paths to bounded local files. |
| YAML/schema failure | Read the diagnostic line/path, compare the block with the copyable example, repair indentation and required fields. |
| Chart renders as code | Inspect the rich-fence diagnostics; it needs a supported type, data mapping, encoding and a title. |
| Missing styling file | Restore the referenced YAML, or remove that reference to use builtin/default styling. |
| No change after a theme edit | Save the local YAML; check the ordered styles and explicit chart palette; regenerate or refresh the preview. |
| Export says runtime missing | Install the complete native release again; its report runtime is embedded. For a source build, run the documented build command before exporting. |
| A linked download fails after sharing | Include the copied files in the entire `Rendered` folder, not only its HTML. |
| A check succeeds but a label is hard to read | Inspect warnings and actual browser glyphs; shorten/reposition labels without changing values. |
| Publish returns unauthorized | Confirm the selected server and its token; the public static website is not a native publishing server. |
| Republish shows old content | Same slug/version is immutable; use a new version for the revised source. |
| VS Code preview or diagnostics are stale | Save referenced files, check workspace trust and the packaged native service, then reopen Live Preview. |

`--format json` exposes machine-readable diagnostics and nonzero exits for hard failures. Geometry diagnostics include clipping, collisions and dropped-label provenance. Native checks estimate font bounds; desktop and mobile browser inspection adds actual font geometry. A clean check is evidence about the tested output, not a universal readability guarantee.

## Keep the agent's next step small

Give the agent the report path, the failed command and the diagnostic. Ask it to preserve observations, units, source references and caveats while fixing the source, then render again. A useful handoff contains the saved source/resources, output path, remaining warnings and the next edit; it does not need a system architecture dump.

For exact grammar, run `richview learn grammar` or read the [full source contract](https://richview.ai/docs/reference). For a known good baseline, return to [your first report](https://richview.ai/docs/first-report).

## Read a diagnostic

Each record carries a level, code, message and path, with a fix, expected value, retry guidance, file, line, column, tag or details where applicable. Locations start at 1 and include frontmatter. A named `file` makes the line relative to that data or style file; otherwise it refers to the `.rmd`. The same records travel through CLI, MCP, HTTP and editor surfaces.

For what `status` and `ok` mean in a JSON result, see [your first report](https://richview.ai/docs/first-report).

## Find a code

Search documentation for an exact code, or open the [diagnostic code reference](https://richview.ai/docs/reference#diagnostic-codes). Its table comes from the schema registry.
