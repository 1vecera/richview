/// One-sentence fixes for the error codes (TYP-53, TYP-69), keyed by code.
pub const FIXES: &[(&str, &str)] = &[
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.mapping",
        "Write the frontmatter as a YAML mapping, such as `title: A report`, or remove its delimiters to render it as body text.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "source.limit",
        "Split the report or shrink its inline data below 16 MiB.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.yaml",
        "Rewrite the frontmatter between the --- lines as valid YAML.",
    ),
    (
        "block.yaml",
        "Align sibling keys at the same indentation, indent nested fields consistently, use `key: value` mappings, and quote a text value that contains a colon followed by a space or starts with a symbol such as `%`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.date",
        "Use an ISO date such as `date: 2026-10-30`, or an RFC 3339 date-time such as `date: 2026-10-30T08:00:00Z`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.version",
        "Use a quoted semantic version such as `version: \"1.0.0\"`; remove literal backslashes around the quotes.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "yaml.unsupported",
        "Remove anchors, aliases, tags and extra documents; write plain YAML.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "yaml.duplicate-key",
        "Delete or rename the repeated key so each key appears once per mapping.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.renamed",
        "Replace the retired frontmatter key with the replacement the message names.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.format",
        "Set `format: rmd/<major>` to a major version this renderer reads.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.data",
        "Remove the header data and give each block its own `data` source.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.metadata",
        "Add a title, a description and a version to the frontmatter.",
    ),
    (
        "block.type",
        "Make the block's YAML a mapping of keys to values.",
    ),
    (
        "block.field",
        "Name a column that exists in the block's data, or add that column.",
    ),
    (
        "block.renamed",
        "Replace the retired key, tag or value with the replacement the message names.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "schema.invalid",
        "Fix the value so it matches the public schema for that field.",
    ),
    (
        "data.local",
        "Keep exactly one `data` source (`inline`, `csv`, `json`, `parquet`, `url`, `sql`, `metricflow` or `cache`) and remove the others.",
    ),
    (
        "data.unresolved",
        "Resolve the data file before rendering, or render through the CLI or host.",
    ),
    (
        "data.limit",
        "Reduce the dataset below 16 MiB by filtering rows or dropping columns; aggregate a large Parquet file with SQL through a `parquet` connector.",
    ),
    (
        "data.csv",
        "Repair the CSV so it parses: consistent columns, valid quoting, UTF-8.",
    ),
    (
        "data.parquet",
        "Export the file again as unencrypted Parquet with scalar columns, or save the data as CSV and use `data.csv`.",
    ),
    (
        "data.parquet.non-finite",
        "Write those values as nulls when exporting the file, or check the calculation that produced them.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "markdown.table-header",
        "Give each table column a distinct header.",
    ),
    (
        "data.csv.header",
        "Give every CSV column a non-empty, unique header.",
    ),
    (
        "data.inline",
        "Write inline data as a list of flat row mappings, one value per key.",
    ),
    (
        "data.json",
        "Make the JSON file an array of flat row mappings.",
    ),
    (
        "data.connector.unknown",
        "Use a registered connector name, or register the connector first.",
    ),
    (
        "data.connector.rejected",
        "Correct the query or its parameters to what the connector accepts.",
    ),
    (
        "data.connector.failed",
        "Check the connector's access and the query, then run it again.",
    ),
    (
        "data.connector.io",
        "Check that the connector's file exists and is readable.",
    ),
    (
        "data.cache.miss",
        "Run the query again to fill the cache, or remove the cached reference.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "image.credit-missing",
        "Add the photographer's credit to the Unsplash image.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "image.credit-invalid",
        "Fix the Unsplash credit to follow the credit rules.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.embed",
        "Use an https embed URL on an allowed host.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "asset.mapping",
        "Write the remote asset as a mapping with url, bytes, sha256 and type.",
    ),
    ("asset.url", "Set a valid https `url` on the remote asset."),
    #[cfg(feature = "report-fixes")]
    (
        "asset.presigned",
        "Use a stable public URL without signing parameters.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "asset.bytes",
        "Set `bytes` to the asset's exact size as a positive integer.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "asset.sha256",
        "Set `sha256` to the asset's 64-character hex digest.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "asset.type",
        "Set a media type that this use of the asset allows.",
    ),
    ("asset.visibility", "Set `visibility` to public or private."),
    #[cfg(feature = "report-fixes")]
    (
        "asset.duration",
        "Set a valid positive `duration`, or remove it where it does not apply.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "asset.dimensions",
        "Set valid positive `width` and `height`, or remove them where they do not apply.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.slug",
        "Use a slug of lowercase letters, digits and hyphens.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.version-exists",
        "Bump the version, or publish content identical to the existing one.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.version-deleted",
        "Publish under a new, higher version number.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.version-missing",
        "Pin a version that is published for this report, or drop the pin.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.new-slug",
        "Check the slug or pass --new to create a separate report.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.quota",
        "Delete old versions or shrink the report to fit the storage quota.",
    ),
    (
        "style.unresolved",
        "Put the styles file inside the report folder and name it correctly.",
    ),
    (
        "style.limit",
        "Name each style once, and name fewer of them.",
    ),
    (
        "style.renamed",
        "Replace the style name with the one the message names.",
    ),
    (
        "style.unknown",
        "Use a built-in style name, or a styles file in the report folder.",
    ),
    (
        "style.properties",
        "Fix the custom style properties to the documented names and values.",
    ),
    (
        "style.sink",
        "Remove quotes, braces, semicolons and other CSS-breaking characters from the style value.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "options.width",
        "Set every chart width to a finite number from 240 through 4096.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "options.style",
        "Pass the render options' styles as an ordered array of style references.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "render.output.invalid",
        "Set the output option to a value the renderer accepts.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "render.page.invalid",
        "Set the page option to a value the renderer accepts.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "render.output-limit",
        "Shrink the report's data, images or charts below the 64 MiB HTML limit.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "render.failed",
        "Fix the errors reported with this one and render again.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "editor.service",
        "Retry the request; restart the editor service if it keeps failing.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "editor.render",
        "Fix the errors listed under the source; the last good report stays shown until the source renders again.",
    ),
    (
        "block.nested",
        "Move the rich block out of the list, quote or note to the top level.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "code.mark",
        "Mark only lines the code has, or add the lines you meant.",
    ),
    (
        "chart.invalid",
        "Fix the chart block's fields to match the chart schema.",
    ),
    (
        "chart.failed",
        "Check the chart's data and encodings, then fix the errors reported with it.",
    ),
    (
        "chart.ambiguous-bar-slot",
        "Aggregate the data so each category and series has one row.",
    ),
    (
        "chart.ambiguous-missing-cell",
        "Remove the duplicate missing-value rows so each x and y appears once.",
    ),
    (
        "chart.ambiguous-numeric-cell",
        "Aggregate the data so each x and y coordinate has one row.",
    ),
    (
        "chart.empty-data",
        "Give the chart at least one data row, or remove the chart.",
    ),
    (
        "chart.histogram",
        "Use a numeric field with valid bin options and non-empty data.",
    ),
    (
        "chart.limit-exceeded",
        "Filter or aggregate the rows to fit the limit named in the message, or choose a chart type that takes more.",
    ),
    (
        "chart.invalid-bubble-size",
        "Make every bubble size a non-negative number.",
    ),
    (
        "chart.invalid-color-values",
        "Make the colour field numeric, or leave missing values empty.",
    ),
    (
        "chart.missing-color-values",
        "Give the heatmap's colour field at least one numeric value.",
    ),
    (
        "chart.negative-pie-value",
        "Make every pie value zero or positive.",
    ),
    (
        "chart.non-numeric",
        "Make the field a number: remove units, text and thousands separators.",
    ),
    (
        "chart.source-error",
        "Replace the unreadable source value with a plain number or text.",
    ),
    (
        "chart.unlocated-color-values",
        "Give every heatmap row both an x and a y value.",
    ),
    (
        "chart.value-overflow",
        "Use smaller values or rescale the data so totals stay finite.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.root.missing",
        "Put the report in its own folder with a single .rmd source.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.root.invalid",
        "Use a valid report folder and a valid .rmd source name.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.root.escape",
        "Keep every report path inside the report folder, without .. or links.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.root.shared",
        "Remove duplicate paths and keep one .rmd source per report folder.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.root.unresolved",
        "Check that the report folder exists and is readable.",
    ),
    ("report.file-limit", "Reduce or split this file."),
    #[cfg(feature = "report-fixes")]
    (
        "report.input-limit",
        "Reduce the inputs or split the report.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.asset.remote",
        "Download the file into the report folder and reference it by relative path.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.asset.escape",
        "Move the asset into the report folder and reference it by relative path.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.asset.missing",
        "Add the missing asset to the report folder or correct its path.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.output.escape",
        "Write output inside the Rendered folder, without .. in the path.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.output.invalid",
        "Use an allowed output file name with a plain relative path.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.output.collision",
        "Rename the authored asset so it does not match a generated output.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "report.output.runtime",
        "Build the chart runtime first, or export without interactive charts.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.browser-missing",
        "Install a Chromium-based browser or point the export at one.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.platform",
        "Export the PDF on a supported platform, or use the HTML report.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.browser-failed",
        "Retry the export; check that the browser starts and can print.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.settle-timeout",
        "Retry the export, or reduce the report's charts and images.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.image-failed",
        "Replace the undecodable images with valid PNG, JPEG or SVG files.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "resource.resolve",
        "Check that the resource exists in the report folder and is readable.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "authoring.field",
        "Use a field name that exists in the data.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.type",
        "Give the field a value of the type the message names, or remove it.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.unknown-key",
        "Remove the key, or rename it to the known key the message names.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.unclosed",
        "Close the frontmatter with a `---` line after its last key.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.lang",
        "Set `lang` to `en`, `en-GB`, `cs`, `de` or `ja` to print numbers in that language's format; any other tag only names the page language.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.tabs",
        "Write `tabs` as a mapping whose `panels` give each tab a unique `id`, a `label` and the heading anchor it starts `from`.",
    ),
    (
        "block.schema",
        "Give the field the value the message asks for; `richview learn` lists each block's fields and their types.",
    ),
    (
        "block.unknown-key",
        "Remove the key, or rename it to the known key the message names.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.slug",
        "Write `slug` as 1 to 80 characters of a-z, 0-9 and single hyphens, with no hyphen at either end, such as `q3-sales`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "publish.slug-derived",
        "Add a `slug` to the frontmatter so the report keeps its address when its title changes.",
    ),
    (
        "data.provenance",
        "Nothing to change; this records which connector query supplied the block's data, and the rows are reused on later renders until the query changes unless `cache: {refresh: true}` under `sql` or `metricflow` runs it every time.",
    ),
    (
        "data.cache.stale",
        "Run the query again to refresh the snapshot, or keep it; the reader's source note says it is stale.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "image.credit-incomplete",
        "Give `credit.author` the creator's name, or remove `credit`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "image.credit-url",
        "Make the credit's `author_url` and `source_url` http or https addresses, or remove them.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "image.color-invalid",
        "Write `color` as a `#rrggbb` hex colour, such as `\u{23}1f6feb`, or remove it.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.media",
        "Use an audio or video file in the report folder, or a `data:` URI of an audio or video type.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.video-poster",
        "Add a `poster` image from the report folder so the PDF shows a frame of the video.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "assets.external-reference",
        "Generate the report with `richview generate`, which embeds the report folder's files, so it needs nothing beside it.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "assets.network-dependent",
        "Nothing to change if readers are online; offline, the photo or embed does not load and its placeholder shows.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "markdown.math",
        "Correct the TeX the message quotes, or write the formula as plain text.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.html",
        "Write the content in Markdown or a rich block; raw HTML never renders.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.image",
        "Use an image file in the report folder or a `data:` image URI.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.link",
        "Link to an http(s), mailto or tel address, a # anchor or a file in the report folder.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "asset.unknown-key",
        "Remove the key; the message lists the keys a remote asset reference takes.",
    ),
    (
        "style.print-dark",
        "Give the style light surfaces and dark inks to print in its own colours; otherwise paper uses Air's.",
    ),
    (
        "style.type",
        "Write the style file as a YAML mapping of style keys to values.",
    ),
    (
        "style.retired",
        "Remove the retired setting or use the replacement named in the message.",
    ),
    (
        "style.schema",
        "Give the leaf a value of the type the message names, or remove it.",
    ),
    (
        "style.company-adjusted",
        "Keep the adjusted colour for legibility or choose a brand colour with enough contrast.",
    ),
    (
        "style.company-secondary",
        "Choose a second colour that is distinguishable from the first, or keep the derived palette.",
    ),
    (
        "style.company-palette",
        "Choose another brand colour or supply a checked explicit palette.",
    ),
    (
        "style.logo-path",
        "Use a file path inside the report folder.",
    ),
    (
        "style.logo-missing",
        "Put the logo file inside the report folder.",
    ),
    (
        "style.logo-format",
        "Use a valid still PNG, JPEG or WebP logo.",
    ),
    ("style.logo-size", "Use a logo no larger than 512 KiB."),
    (
        "style.logo-dimensions",
        "Use a logo no larger than 1024 pixels on either side.",
    ),
    ("style.logo-animated", "Use a still PNG, JPEG or WebP logo."),
    (
        "style.logo-name",
        "Set company.name to the company name, or leave the mark decorative.",
    ),
    (
        "style.background-path",
        "Use a file path inside the report folder.",
    ),
    (
        "style.background-missing",
        "Put the background picture file inside the report folder.",
    ),
    (
        "style.background-format",
        "Use a valid still PNG, JPEG or WebP image.",
    ),
    (
        "style.background-size",
        "Use a file no larger than 400 KiB.",
    ),
    (
        "style.background-dimensions",
        "Use an image no larger than 2400 pixels on either side.",
    ),
    (
        "style.background-animated",
        "Use a still PNG, JPEG or WebP image.",
    ),
    (
        "style.background-conflict",
        "Keep the picture, or remove it to use the texture and gradient.",
    ),
    (
        "style.background-adjusted",
        "Keep it, or choose a lower strength or a lighter page colour.",
    ),
    (
        "style.fonts-unavailable",
        "Generate the report with the CLI, which embeds the bundled fonts.",
    ),
    (
        "style.unknown-key",
        "Remove the leaf, or rename it to the style key the message names.",
    ),
    (
        "style.experimental",
        "Remove the leaf, or keep it only after checking the report at phone and desktop widths.",
    ),
    (
        "style.internal",
        "Remove the leaf; the page sets it itself.",
    ),
    (
        "style.contrast",
        "Darken or lighten the colour until it reaches the floor the message names on that surface.",
    ),
    (
        "style.type-scale",
        "Move the two sizes apart until each step is at least the ratio the message names.",
    ),
    (
        "style.weights",
        "Use at most three font weights across the style.",
    ),
    (
        "style.font-missing",
        "Add the font's files to the report folder, or choose a bundled family.",
    ),
    (
        "style.glyph-missing",
        "Choose a face that covers these characters, or add one to the report folder that does.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "assets.runtime-external",
        "Nothing to change in a preview; `richview generate` embeds the runtime for offline readers.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.id",
        "Choose an id or label that does not start with rv, richview, tab- or panel-.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.class",
        "Remove the classes and attributes from the heading, keeping only `{#id}`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "image.alt-missing",
        "Describe the image in `alt`, or write `alt: \"\"` to mark it decorative.",
    ),
    (
        "block.unknown-tag",
        "Change the fence tag to the rich tag the message suggests, or keep the fence as code.",
    ),
    (
        "block.misfenced",
        "Open the fence with the rich tag alone, with the block's fields as its YAML, or keep the fence as code.",
    ),
    ("callout.title", "Add a `title` that names the finding."),
    (
        "block.source",
        "Add a source note directly after the block, such as *Source: data/sales.csv.*, or in a deck a `source` line to its slide, and name synthetic data as such.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.title",
        "Add a `title` that names the table's subject.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "image.context",
        "Add a `caption` or a `credit` to the header image.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "markdown.heading-id",
        "Name the anchor in a tab panel's `from`, or remove the `{#id}`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.markdown",
        "Write the cell as plain text, or use a Markdown table in the prose when cells need emphasis or links.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "media.captions",
        "Add `captions` with a WebVTT file from the report folder.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "media.transcript",
        "Add `transcript` with a text or Markdown file from the report folder.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "markdown.footnote",
        "Add the footnote's definition, `[^label]: text`, or remove the reference.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "markdown.heading-depth",
        "Use at most five heading levels, with # for the top level.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "markdown.quote",
        "Write the quotation as a block quote and end it with — Name.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "markdown.wikilink",
        "Write a Markdown link, `[text](target)`, in place of the wikilink.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.total",
        "List the columns to sum, such as `total: [accounts, revenue]`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.heat",
        "Set `heat` only on a column whose cells are all numbers, or remove it.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.row-format",
        "Make each row match one `rows` rule, or remove the rule that matches it second.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.pivot-duplicate",
        "Set `pivot.aggregate`, such as mean or sum, or add the dimension that tells the rows apart to `pivot.rows` or `pivot.columns`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.pivot-total",
        "Set `pivot.aggregate`, such as sum or mean, or remove `totals` and `subtotals`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.mark-nothing",
        "Check the rule's `best`, `where`, `within` and `columns` against the table's data, or remove the rule.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "table.sections-fold",
        "Remove `max_rows` from a table with sections or subtotals, or split it into smaller tables.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "security.runtime-url",
        "Use the embedded runtime, or a root-relative path or an https base without credentials, query or fragment.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "tabs.anchor-missing",
        "Give the body a heading with the panel's anchor, such as `## Costs {#costs}`, or correct the panel's `from`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "section.anchor-missing",
        "Use the generated anchor of a top-level heading in collapsed_sections, or remove the entry.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "section.heading-interactive",
        "Move links out of the section heading, or remove its entry from collapsed_sections.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "tabs.order",
        "List the panels in the order their headings appear, each starting from a different anchor.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.count",
        "Write two to four `::: column` sections between `::: columns` and its closing `:::`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.empty",
        "Put prose or a block in every column, or remove the empty `::: column` and its `:::`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.nested",
        "Close the outer columns before opening the next, or put the blocks in the outer columns.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.heading",
        "Move the level 1 or 2 heading, or the heading a tab starts at, above the `::: columns` line.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.block",
        "Move the scrolly block out of the columns.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.unclosed",
        "Close each `::: column` and the `::: columns` itself with a line of `:::`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.stray",
        "Put every line between `::: columns` and its closing `:::` inside a `::: column`, and open columns before a `::: column`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.widths",
        "Give `widths` one part per column, such as `2-1` for two columns, or remove it.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "columns.options",
        "Write the options as a mapping, such as `::: columns {widths: 2-1, gap: large}`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "frontmatter.slides",
        "Write the deck as a `.rslide` file whose first line is `format: rslide/1`; `richview learn slides` is the guide.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "deck.empty",
        "Open each slide with a line of `---` and put at least a `title` or a piece in it.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "deck.syntax",
        "Write each setting as `key: value` at the left edge, indent what belongs to a key with spaces, and write each key once.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "deck.key",
        "Remove the key, or use one the format reads: `title`, `subtitle`, `source`, `footer`, `cols`, `rows`, a slot, or one piece.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "deck.layout",
        "Use the slots of one layout: left and right; top and bottom; left, middle and right; top, middle and bottom; top over bottom-left and bottom-right; bottom under top-left and top-right; left beside top-right and bottom-right; or right beside top-left and bottom-left.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "deck.piece",
        "Put text, or one `chart:`, `metric:` or `table:` mapping with its fields indented under it, in each slot.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "deck.span",
        "Write `cols` or `rows` as parts of 24 joined by `-`, one part for each track the layout cuts, such as `9-15` or `8-8-8`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "slides.density",
        "Start a new slide for the part that does not fit, or cut the text.",
    ),
    (
        "chart.states-unchecked",
        "Nothing to change if the checked states are typical; fewer control values let every state be checked.",
    ),
    (
        "chart.aggregation",
        "Nothing to change if means and ranges are intended; choose `style.points: all` to draw every observation, accepting its rendering cost.",
    ),
    (
        "chart.decimation",
        "Nothing to change if reduction is intended; choose `style.points: all` to draw every observation, accepting its rendering cost.",
    ),
    (
        "chart.binning",
        "Nothing to change; set `binning.count` or `binning.edges` to choose other bins.",
    ),
    (
        "chart.boxplot-summary",
        "Nothing to change; this records how the boxes and whiskers summarise the data.",
    ),
    (
        "chart.clipped-interval",
        "Widen `axes.y.min` and `axes.y.max` to cover every interval, or remove them.",
    ),
    (
        "chart.clipping",
        "Shorten the text or give the chart more room.",
    ),
    (
        "chart.collapsed-interval",
        "Check the row's bounds; an interval narrower than the chart can show is drawn as a point.",
    ),
    (
        "chart.contrast",
        "Darken or lighten the ink token the message names.",
    ),
    (
        "chart.empty-region",
        "Check that the data has values in the encoded fields and that not every series is hidden.",
    ),
    (
        "chart.missing-observations",
        "Nothing to change if the values are missing; fill them in the data to draw them.",
    ),
    (
        "chart.excluded-observations",
        "Give every row the values the message names, or remove the rows.",
    ),
    (
        "chart.label-collision",
        "Shorten the labels or widen the chart.",
    ),
    (
        "chart.label-dropped",
        "Nothing to change for a value or axis label, whose value stays in the readout, the Table view and the CSV; shorten or move an annotation's text, and read `details.width` for the chart width it was left out at, often the phone layout.",
    ),
    (
        "chart.label-thinned",
        "Nothing to change; shorter category names or a wider chart show more of them.",
    ),
    (
        "chart.label-unfit",
        "Shorten the names, or give the chart more room.",
    ),
    (
        "chart.missing-bubble-size",
        "Give the row a size value, or remove the row.",
    ),
    (
        "chart.palette-rule",
        "Pick a palette whose colours differ more, or keep the patterns.",
    ),
    (
        "chart.points-overlap",
        "Widen the chart, filter the data, or facet it.",
    ),
    (
        "chart.series-differentiation",
        "Show fewer series, or split the chart into facets with `encoding.facet`.",
    ),
    (
        "chart.style-invalid",
        "Give the style setting a value this chart type uses, or remove it.",
    ),
    (
        "chart.too-few-observations",
        "Give the group at least two different values, or leave it out.",
    ),
    (
        "chart.unresolved-annotation",
        "Place the annotation at values inside the chart's data range; a range or band needs `from` and `to` at two different positions.",
    ),
    (
        "chart.unresolved-highlight",
        "Match the highlighted value to one in the data, checking its spelling.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "scrolly.state",
        "Use a control id and option value from the chart's `controls`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "sketch.address",
        "Name a row by its `id` and its cells from 1, as `item.3` or `item.1-4`, within the row's length.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "sketch.id-duplicate",
        "Give each row and each brace its own `id`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "sketch.size",
        "Split the sketch in two, or end a long row with an ellipsis cell such as `{text: …, tone: muted}`.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "sketch.phone-fit",
        "Show fewer cells, for example the first few and an ellipsis cell, if the sketch should fit a phone without scrolling.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "sketch.link-rows",
        "Join two drawn cells of neighbouring rows, moving the target row right under the source row if need be.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "sketch.group-range",
        "Write `over` as one run of one row, such as `item.1-4`, that no other brace over that row covers.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "sketch.shade-value",
        "Write a number in every cell of a `shade` row, or `~` for an empty place, or make the row a `box` row.",
    ),
    (
        "chart.print-height",
        "Show fewer rows or categories, or give the chart a wider `style.ratio`, such as `16:9`, so it prints shorter.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.browser-version",
        "Use a current Chromium, Google Chrome or Microsoft Edge.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.photo-unavailable",
        "Check that the photo's address loads, then export again.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.font-fallback",
        "Choose a style whose faces cover these characters, then export again.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.pdf-untagged",
        "Export with a current Chromium, Google Chrome or Microsoft Edge, which writes PDF tags and an outline.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.network-blocked",
        "Put the file in the report folder so the report embeds it, then export again.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.local-link",
        "Nothing to change; link to a public address if PDF readers should open the file.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.font-check",
        "Export again; until the check completes, the PDF may depend on this machine's fonts.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "export.browser-sandbox",
        "Run RichView as an ordinary user so Chrome prints inside its sandbox.",
    ),
    #[cfg(feature = "report-fixes")]
    (
        "authoring.key",
        "Remove the key, or move it to where the block reads it.",
    ),
];
/// The catalogue's fix for `code`, if it has one.
pub fn fix(code: &str) -> Option<&'static str> {
    FIXES.iter().find(|(c, _)| *c == code).map(|(_, f)| *f)
}
