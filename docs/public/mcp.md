---
title: Connect your agent
description: Copy the configuration for your client, then ask for a render.
styles: [scientific]
---

Connect your agent to RichView over MCP, then ask in plain words for a check, a render or a publish. Your agent calls the tools directly, and each finding comes back in `structuredContent` to fix.

## One entry per client

Each client starts a local stdio process with the argument `mcp`. No network server is needed.

The installer prints the command for your client:

```text output
Agent MCP command: '<path>' mcp
```

Use the absolute path in the entries below, because each client starts the process itself. If you need the path, find it with `command -v richview`, then replace `/absolute/path/to/richview`.

### Claude Code

Run this from your report project. Project scope writes a local `.mcp.json` file; approve it when Claude Code next opens the project.

```sh
claude mcp add --scope project richview -- /absolute/path/to/richview mcp
```

See [Claude Code's MCP setup](https://code.claude.com/docs/en/mcp).

### Codex

Add this to `~/.codex/config.toml`, then start a new Codex session:

```text config
[mcp_servers.richview]
command = "/absolute/path/to/richview"
args = ["mcp"]
```

See [Codex MCP configuration](https://developers.openai.com/codex/mcp/).

### Cursor

Create `.cursor/mcp.json` in your report project, then enable the server in Cursor's MCP settings:

```json
{
  "mcpServers": {
    "richview": {
      "type": "stdio",
      "command": "/absolute/path/to/richview",
      "args": ["mcp"]
    }
  }
}
```

See [Cursor's MCP configuration](https://cursor.com/docs/mcp).

### Other clients

Any client that can start a local stdio process uses the same entry: the absolute path to `richview` as the command, and `mcp` as its only argument.

### Ask for a render

Once connected, ask: "Render first-report/report.rmd with RichView and fix what it reports." Your agent creates and edits the source with its file tools, and RichView validates, checks and renders the saved report. For a PDF, ask for PDF output and A4 or Letter paper. A PDF render uses a local Chromium-family browser.

## Call the operations as tools

Your agent calls RichView as tools instead of shell commands. Arguments such as `section`, `chartWidth`, `styles` and `output` belong to individual tools; [the tool reference](https://richview.ai/docs/tools#mcp-over-standard-input-output) defines every argument and shows the raw render request.

| Tool | What it does |
| --- | --- |
| `richview_learn` | Prints the authoring guide. Pass a `section` to read one section instead of the whole guide. |
| `richview_validate` | Checks a report structure without rendering it. |
| `richview_check` | Renders a report and returns every diagnostic. |
| `richview_render` | Renders a report, as HTML or as a PDF. |
| `richview_publish` | Creates a report or publishes a version at its address. |
| `richview_asset_put` | Uploads integrity-pinned remote data or media. |
| `richview_asset_verify` | Verifies an uploaded asset. |
| `richview_image_search` | Searches stock photos for a report. |
| `richview_image_use` | Prints the YAML for a credited photo, with its credit, to place in a report. |

The server also exposes the format at `richview://spec/rmd` and the starter at `richview://examples/hello-world`. Store and photo credentials belong in the environment of the server process, not in a report. [Publishing](https://richview.ai/docs/publishing) is a separate, explicit operation.

## A finding is data the agent can act on

A tool result carries a short text summary, and the finding itself sits in `structuredContent`. `isError: false` here means the tool ran; the finding is in `structuredContent`.

```json
{
  "content": [
    {
      "text": "check: has errors, 1 diagnostic (status: issues).",
      "type": "text"
    }
  ],
  "isError": false,
  "structuredContent": {
    "charts": [],
    "diagnostics": [
      {
        "code": "report.asset.missing",
        "column": 9,
        "fix": "Add the missing asset to the report folder or correct its path.",
        "level": "error",
        "line": 21,
        "message": "Asset 'data/missing.csv' is absent from the report folder. Add the file there or correct its report-relative path.",
        "path": "chart.data.csv",
        "tag": "chart"
      }
    ],
    "ok": false,
    "output": null,
    "status": "issues"
  }
}
```

The same call on a report that is fine returns `check: ok, 0 diagnostics (status: clean).` with `ok: true`, `status: clean` and an empty `diagnostics` list; `structuredContent` also carries the measured charts.

Read the diagnostics, not the summary line alone. `status: clean` means no errors or warnings. `ok: true` can still include warnings, so read each diagnostic either way.

## Three ways to hand an agent RichView

MCP gives the tools. The skill gives the workflow. `richview learn` gives the format.

| Way | What your agent gets | Use it when |
| --- | --- | --- |
| The skill | A short instruction file, about 260 words, that sends the agent to the guide, at [SKILL.md](https://richview.ai/skill/SKILL.md) | The agent should know the workflow before it drafts |
| MCP | The tools above, called over stdio | The agent should call RichView without a shell |
| `richview learn` | The format guide the CLI prints, one section at a time | Always, before the agent writes a report |
