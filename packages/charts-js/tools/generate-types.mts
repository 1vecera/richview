// Host reason (ARC-03): Generate language declarations from the Rust-produced schema at build time.
/** Generate both bindings from the standalone chart JSON Schema. */
import { readFileSync, writeFileSync } from "node:fs";

type Schema = {
  type?: string | string[];
  description?: string;
  properties?: Record<string, Schema>;
  required?: string[];
  items?: Schema;
  enum?: string[];
  const?: string | number;
  oneOf?: Schema[];
  anyOf?: Schema[];
};

type Json = string | number | boolean | null | Json[] | { [key: string]: Json };
type Fixture = {
  rows: Record<string, Json>[];
  spec: { title: string; encoding?: Record<string, string | string[]>; nodes?: { title: string }[] };
};

const root = new URL("../../../", import.meta.url);
const read = (file: string) => readFileSync(new URL(file, root), "utf8");
const { name: packageName } = JSON.parse(read("packages/charts-js/package.json")) as { name: string };
const schema = JSON.parse(read("packages/charts-js/schema/chart.v1.schema.json")) as Schema;
const docs = read("docs/RMD-SPEC.md").split("<!-- registry:begin chart-types -->")[1].split("<!-- registry:end -->")[0];
const styles = read("docs/public/styles.md");
const fixtures = JSON.parse(read("crates/richview-charts/tests/fixtures/builder-docs.json")) as Record<string, Fixture>;
const purposes = new Map([...docs.matchAll(/^\| `([^`]+)` \| [^|\n]*\| [^|\n]*\| (.+) \|$/gm)]
  .map(([, kind, summary]) => [kind, summary]));
const styleSettings = new Map([...styles.matchAll(/^\| `([^`]+)` \| ([^|\n]+) \|/gm)]
  .map(([, setting, summary]) => [setting, summary]));
const fields = schema.properties!;
const charts = schema.oneOf!.map(({ properties }) => ({
  kind: String(properties!.type.const),
  encoding: properties!.encoding,
}));
const chartKinds = new Set(charts.map(({ kind }) => kind));
if (charts.map(({ kind }) => kind).join(",") !== fields.type.enum!.join(",")) {
  throw new Error("Every chart type must have one matching encoding branch in registry order");
}

const name = (key: string) => key.replace(/(^|[-_])([a-z])/g, (_, _separator, letter) => letter.toUpperCase());
const literal = (value: string | number) => JSON.stringify(value);
const header = "Generated from the chart schema, registry reference and docs fixtures.";
const keys = (node: Schema) => Object.entries(node.properties ?? {});
const pythonKeywords = new Set(
  "False None True and as assert async await break class continue def del elif else except finally for from global if import in is lambda nonlocal not or pass raise return try while with yield".split(" "),
);
const branches = (node: Schema) => node.oneOf ?? node.anyOf;
const axis = fields.axes.properties!;
const theme = fields.theme.oneOf!;
const base = Object.fromEntries(keys(schema).filter(([key]) => key !== "type" && key !== "encoding"));
const steps = theme[1].properties!["text-size"].enum!;
const code = (text: string) => "`" + text + "`";
const stepDescription = `Use ${steps.map(code).join(", ")}. The preset's own value is ${code("medium")}.`;
const themeFields = keys(theme[1]).filter(([key]) => key !== "preset" && key !== "colors")
  .map(([key, field]) => [key, { ...field, description: sentence(styleSettings.get(key), key) }] as const)
  .concat(keys(theme[1].properties!.colors).map(([key, field]) => [
    key, { ...field, description: `The authored ${key} colour.` },
  ] as const));
const tsTheme = Object.fromEntries(themeFields.map(([key, field]) => [key === "text-size" ? "textSize" : key, field]));
const pyTheme = Object.fromEntries(themeFields.map(([key, field]) => [key.replaceAll("-", "_"), field]));

function sentence(text: string | undefined, field: string): string {
  if (!text) throw new Error(`Missing documentation for ${field}`);
  return text[0].toUpperCase() + text.slice(1).replace(/\.?$/, ".");
}

function docType(node: Schema, indent = "  "): string {
  return ["{", ...keys(node).flatMap(([key, field]) => [
    `${indent}/** ${sentence(field.description, key)} */`,
    `${indent}${literal(key)}${node.required?.includes(key) ? "" : "?"}: ${tsType(field)};`,
  ]), "}"].join("\n");
}

function channelsInOrder(encoding: Schema) {
  const required = encoding.required ?? [];
  return [
    ...required.map(key => [key, encoding.properties![key]] as const),
    ...keys(encoding).filter(([key]) => !required.includes(key)),
  ];
}

function example(kind: string, encoding: Schema) {
  const { rows, spec } = fixtures[kind];
  // The flow docs use authored nodes. Their titles also make a runnable column-based example.
  const columns: Record<string, string | string[]> = spec.encoding ?? (spec.nodes ? { label: "title" } : {});
  const observations = rows.length ? rows.slice(0, 3) : (spec.nodes ?? []).slice(0, 3).map(({ title }) => ({ title }));
  const names = new Set(observations.flatMap(row => Object.keys(row)));
  if (!observations.length || !encoding.required?.every(key => key in columns)
      || !Object.values(columns).flat().every(name => names.has(name))) {
    throw new Error(`The docs fixture has no runnable column example for ${kind}`);
  }
  const bindings = channelsInOrder(encoding)
    .filter(([key]) => Object.hasOwn(columns, key))
    .map(([key]) => [key, columns[key]] as const);
  return { observations, options: { ...Object.fromEntries(bindings), title: spec.title } };
}

function tsProperty(key: string): string {
  return /^[$_\p{ID_Start}][$_\p{ID_Continue}\u200c\u200d]*$/u.test(key) ? key : literal(key);
}

function tsLiteral(value: Json): string {
  if (Array.isArray(value)) return `[${value.map(tsLiteral).join(", ")}]`;
  if (value !== null && typeof value === "object") {
    const entries = Object.entries(value).map(([key, item]) => `${tsProperty(key)}: ${tsLiteral(item)}`);
    return entries.length ? `{ ${entries.join(", ")} }` : "{}";
  }
  return JSON.stringify(value);
}

function tsExampleCall(factory: string, options: Record<string, Json>): string[] {
  const prefix = `const chart = ${factory}(rows, `;
  const inline = `${prefix}${tsLiteral(options)});`;
  if (inline.length <= 88) return [inline];
  return [
    prefix + "{",
    ...Object.entries(options).map(([key, value]) => `  ${tsProperty(key)}: ${tsLiteral(value)},`),
    "});",
  ];
}

function purpose(kind: string): string {
  const summary = purposes.get(kind);
  if (!summary) throw new Error(`Missing registry description for ${kind}`);
  return `Draw ${summary[0].toLowerCase()}${summary.slice(1)}`;
}

function channelSummary(kind: string, text: string): string | undefined {
  // Resolve only the registry prose's explicit prefixes containing canonical type names.
  const clauses = [...text.matchAll(/(?:^|(?<=\. ))([a-z\d][a-z\d ,_-]*): /gi)].map(match => ({
    start: match.index,
    textStart: match.index + match[0].length,
    kinds: match[1].toLowerCase().replace(/ only$/, "").split(/,?\s+and\s+|,\s*/),
  }));
  if (!clauses.some(({ kinds }) => kinds.some(name => chartKinds.has(name)))) return text;
  const index = clauses.findIndex(({ kinds }) => kinds.includes(kind));
  if (index < 0) return undefined;
  return text.slice(clauses[index].textStart, clauses[index + 1]?.start).trim();
}

function describesChannel(kind: string, key: string, field: Schema, encoding: Schema): string {
  const shape = field.type === "array" ? "Column names" : "Column name";
  const requirement = encoding.required?.includes(key) ? "Required" : "Optional";
  if (!field.description) throw new Error(`Missing documentation for ${kind}.${key}`);
  const summary = channelSummary(kind, field.description);
  return `${requirement}. ${shape}.${summary ? " " + sentence(summary, key) : ""}`;
}

function tsType(node: Schema): string {
  if (node.const !== undefined) return literal(node.const);
  if (node.enum) return node.enum.map(literal).join(" | ");
  const choices = branches(node);
  if (choices) return choices.map(tsType).join(" | ");
  if (Array.isArray(node.type)) return node.type.map(type => tsType({ type })).join(" | ");
  if (node.type === "array") return `ReadonlyArray<${tsType(node.items ?? {})}>`;
  if (node.properties) return `{ ${keys(node).map(([key, field]) =>
    `${literal(key)}${node.required?.includes(key) ? "" : "?"}: ${tsType(field)}`).join("; ")} }`;
  if (node.type === "integer") return "number";
  if (node.type === "object") return "Record<string, unknown>";
  return node.type ?? "unknown";
}

const ts = [
  "// Host reason (ARC-03): expose the schema-defined chart builders to TypeScript callers.",
  `// ${header}`,
  'import { Chart, type Column, type HighlightValue } from "./builder.js";',
  'import type { ChartData, ChartRow } from "./runtime.js";',
  "",
  `export type ChartType = ${tsType(fields.type)};`,
  `export type ChartFields = ${tsType({ properties: base })};`,
  `export type XAxis = ${docType(axis.x)};`,
  `export type YAxis = ${docType(axis.y)};`,
  "/** The base palette, typography and visual settings for the chart. */",
  // The indexed tuple lets TypeScript show the valid strings in call diagnostics.
  `export type Preset = [${theme[0].enum!.map(literal).join(", ")}][number];`,
  `export type Theme = ${tsType(fields.theme)};`,
  `/** Override the chosen preset. ${stepDescription} */`,
  `export type ThemeSettings = ${docType({ properties: tsTheme })};`,
];

for (const { kind, encoding } of charts) {
  const title = name(kind);
  const factory = title[0].toLowerCase() + title.slice(1);
  const channels = channelsInOrder(encoding);
  const canHighlight = channels.some(([key]) => key === "color");
  const { observations, options } = example(kind, encoding);
  ts.push(
    "",
    `export type ${title}Encoding<C extends string = string> = {`,
    ...channels.map(([key, field]) => {
      return `  /** ${describesChannel(kind, key, field, encoding)} */\n  ${key}${encoding.required?.includes(key) ? "" : "?"}: ${field.type === "array" ? "readonly C[]" : "C"};`;
    }),
    "};",
    `export type ${title}Spec<C extends string = string> = ChartFields & { type: "${kind}"; encoding: ${title}Encoding<C> };`,
    `export type ${title}Options<R extends object> = ${title}Encoding<Column<R>> & {`,
    `  /** ${sentence(fields.title.description, "title")} */`,
    "  title?: string;",
    ...(canHighlight ? [
      "  /** One or more values from the bound color column to emphasize. */",
      "  highlight?: HighlightValue | readonly HighlightValue[];",
    ] : []),
    "};",
    "/**",
    ` * ${purpose(kind)}`,
    " *",
    ...channels.map(([key, field]) => ` * - ${code(key)}. ${describesChannel(kind, key, field, encoding)}`),
    " * @param data - Rows or named columns that supply the chart.",
    " * @param options - Bind the chart's channels to columns in the data.",
    " * @example",
    " * \`\`\`ts",
    ` * import { ${factory} } from "${packageName}";`,
    " * const rows = [",
    ...observations.map(row => ` *   ${tsLiteral(row)},`),
    " * ];",
    ...tsExampleCall(factory, options).map(line => ` * ${line}`),
    " * chart.spec();",
    " * \`\`\`",
    " */",
    `export function ${factory}<D extends ChartData>(data: D, options: ${title}Options<NoInfer<ChartRow<D>>>): Chart<ChartRow<D>, ${title}Spec<Column<ChartRow<D>>>> {`,
    `  return new Chart<ChartRow<D>, ${title}Spec<Column<ChartRow<D>>>>(data, "${kind}", options);`,
    "}",
  );
}
ts.push("", `export type ChartSpec<C extends string = string> =`,
  ...charts.map(({ kind }, index) => `  | ${name(kind)}Spec<C>${index + 1 === charts.length ? ";" : ""}`));

const pySpec = [
  `# ${header}`,
  "from typing import Literal, NotRequired, TypeAlias, TypedDict",
  "",
];
function pyType(node: Schema, title: string): string {
  if (node.const !== undefined) return `Literal[${literal(node.const)}]`;
  if (node.enum) return `Literal[${node.enum.map(literal).join(", ")}]`;
  const choices = branches(node);
  if (choices) return choices.map((choice, index) => pyType(choice, `${title}Option${index + 1}`)).join(" | ");
  if (Array.isArray(node.type)) return node.type.map(type => pyType({ type }, title)).join(" | ");
  if (node.type === "array") return `list[${pyType(node.items ?? {}, `${title}Item`)}]`;
  if (node.properties) {
    pyDict(title, node);
    return title;
  }
  return ({ string: "str", integer: "int", number: "float", boolean: "bool", object: "dict[str, object]" } as const)[
    node.type as "string"
  ] ?? "object";
}
function pyDict(title: string, node: Schema, parent = "TypedDict", overrides: Record<string, string> = {}) {
  const members = keys(node).map(([key, field]) => {
    const value = overrides[key] ?? pyType(field, `${title}${name(key)}`);
    return [key, node.required?.includes(key) ? value : `NotRequired[${value}]`] as const;
  });
  if (members.some(([key]) => !/^[A-Za-z_]\w*$/.test(key) || pythonKeywords.has(key))) {
    pySpec.push(`${title} = TypedDict(`, `    "${title}",`, "    {",
      ...members.map(([key, value]) => `        "${key}": ${value},`), "    },", ")", "");
  } else {
    pySpec.push(`class ${title}(${parent}):`,
      ...(members.length ? members.map(([key, value]) => `    ${key}: ${value}`) : ["    pass"]), "", "");
  }
}
pyDict("ChartFields", { properties: base });
pyDict("XAxis", axis.x);
pyDict("YAxis", axis.y);
const sequenceChannels = [...new Set(charts.flatMap(({ encoding }) => keys(encoding)
  .filter(([, field]) => field.type === "array").map(([key]) => key)))].sort();
pySpec.push(
  `Preset: TypeAlias = ${pyType(theme[0], "Preset")}`,
  `ThemeStep: TypeAlias = ${pyType({ enum: steps }, "ThemeStep")}`,
  `_SEQUENCE_CHANNELS = frozenset({${sequenceChannels.map(literal).join(", ")}})`, "",
);
pyDict("ThemeSettings", { properties: pyTheme }, "TypedDict", Object.fromEntries(
  Object.entries(pyTheme).filter(([, field]) => field.enum).map(([key]) => [key, "ThemeStep"]),
));

function pythonValue(value: Json): string {
  if (value === null) return "None";
  if (typeof value === "boolean") return value ? "True" : "False";
  if (Array.isArray(value)) return `[${value.map(pythonValue).join(", ")}]`;
  if (typeof value === "object") return `{${Object.entries(value).map(([key, item]) =>
    `${literal(key)}: ${pythonValue(item)}`).join(", ")}}`;
  return literal(value);
}

function pythonDoc(indent: string, summary: string, args: string[], examples: string[], details: string[] = []) {
  const lines = [
    `"""${summary}`,
    ...(details.length ? ["", ...details] : []),
    "", "Args:", ...args.map(text => `    ${text}`),
    "", "Example:", ...examples.map(line => `    ${line}`),
    '"""',
  ];
  return lines.map(line => line ? indent + line : "");
}

function pythonFactory(kind: string, encoding: Schema) {
  const factory = kind.replaceAll("-", "_");
  const spec = `${name(kind)}Spec`;
  const channels = channelsInOrder(encoding);
  const options = channels.map(([key, field]) => [key, field.type === "array" ? "Sequence[str]" : "str",
    !!encoding.required?.includes(key)] as const);
  const canHighlight = channels.some(([key]) => key === "color");
  const requiredNames = channels.filter(([key]) => encoding.required?.includes(key)).map(([key]) => literal(key));
  const params = [...options, ["title", "str", false] as const,
    ...(canHighlight ? [["highlight", "HighlightValue | Sequence[HighlightValue]", false] as const] : [])];
  const fixture = example(kind, encoding);
  const documentation = pythonDoc("    ", purpose(kind), [
    "table: A list of rows, or a pandas, Polars or PyArrow table.",
    ...channels.map(([key, field]) => `${key}: ${describesChannel(kind, key, field, encoding)}`),
    `title: ${sentence(fields.title.description, "title")}`,
    ...(canHighlight ? ["highlight: One or more values from the color column to emphasize."] : []),
  ], [
    "import richview_charts as rv",
    "rows = [",
    ...fixture.observations.map(row => `    ${pythonValue(row)},`),
    "]",
    `chart = rv.${factory}(`,
    "    rows,",
    ...Object.entries(fixture.options).map(([key, value]) => `    ${key}=${pythonValue(value)},`),
    ")",
    "chart.spec()",
  ]);
  return {
    signature: [`def ${factory}(`, "    table: object,", "    /,", "    *,",
      ...params.map(([key, type, required]) => `    ${key}: ${type}${required ? "" : " | None = None"},`),
      `) -> Chart[${spec}]:`],
    documentation,
    body: ["    options = {",
      ...params.map(([key]) => `        "${key}": ${key},`), "    }",
      `    return Chart(table, "${kind}", {`,
      `        key: value for key, value in options.items() if value is not None${
        requiredNames.length ? ` or key in {${requiredNames.join(", ")}}` : ""}`,
      "    })"],
  };
}

const functions = charts.map(({ kind }) => kind.replaceAll("-", "_"));
const exports = ["Chart", "ChartSpec", "ChartError", "Diagnostic", "theme", ...functions];
const pyInit = [
  `# ${header}`,
  "from __future__ import annotations",
  "",
  "from collections.abc import Sequence",
  "",
  "from ._builder import Chart, ChartError, Diagnostic, HighlightValue, theme",
  "from ._spec import ChartSpec",
  ...charts.map(({ kind }) => `from ._spec import ${name(kind)}Spec`),
  "",
  "__all__ = [",
  ...exports.map(symbol => `    "${symbol}",`),
  "]", "",
];
const pyStubs = [
  `# ${header}`,
  "from collections.abc import Sequence",
  "",
  "from ._builder import Chart as Chart",
  "from ._builder import ChartError as ChartError",
  "from ._builder import Diagnostic as Diagnostic",
  "from ._builder import HighlightValue",
  "from ._builder import theme as theme",
  "from ._spec import ChartSpec as ChartSpec",
  "",
  ...charts.map(({ kind }) => `from ._spec import ${name(kind)}Spec`),
  "",
  "__all__ = [",
  ...exports.map(symbol => `    "${symbol}",`),
  "]", "",
];
for (const { kind, encoding } of charts) {
  const title = name(kind);
  pyDict(`${title}Encoding`, encoding);
  pyDict(`${title}Spec`, {
    properties: { type: { const: kind }, encoding },
    required: ["type", "encoding"],
  }, "ChartFields", { encoding: `${title}Encoding` });
  const { signature, documentation, body } = pythonFactory(kind, encoding);
  pyInit.push(...signature, ...documentation, ...body, "", "");
  pyStubs.push(...signature, ...documentation, "    ...", "", "");
}
pySpec.push("ChartSpec: TypeAlias = (", ...charts.map(({ kind }, index) =>
  `    ${index === 0 ? "" : "| "}${name(kind)}Spec`), ")", "");
const builderPath = "bindings/python/src/richview_charts/_builder.py";
let builder = read(builderPath);

function pythonSettings(
  marker: string, method: string, scope: "module" | "chart", fields: Record<string, Schema>,
  summary: string, sample: string,
) {
  const indent = scope === "chart" ? "    " : "";
  const body = indent + "    ";
  const theming = method === "theme";
  const names = Object.keys(fields);
  const options = [
    body + "options: dict[str, object] = {",
    ...names.map(key => `${body}    "${key}": ${key},`),
    body + "}",
  ];
  const docs = pythonDoc(body, summary, [
    ...(theming ? ["preset: The base palette, typography and visual settings."] : []),
    ...Object.entries(fields).map(([key, field]) => `${key}: ${sentence(field.description, key)}`),
  ], [sample], theming ? [stepDescription] : []);
  const code = [
    `${indent}def ${method}(`,
    ...(scope === "chart" ? [body + "self,"] : []),
    ...(theming ? [body + "preset: Preset,"] : []),
    body + "*,",
    ...Object.entries(fields).map(([key, field]) =>
      `${body}${key}: ${theming && field.enum ? "ThemeStep" : pyType(field, name(key))} | None = None,`,
    ),
    `${indent}) -> ${scope === "chart" ? "Self" : "None"}:`,
    ...docs,
    ...options,
    ...(theming
      ? scope === "chart"
        ? [body + 'self._settings["theme"] = _make_theme(preset, options)', body + "self._invalidate()", body + "return self"]
        : [body + "global _default_theme", body + "_default_theme = _make_theme(preset, options)"]
      : [`${body}return self._axis("${method}", options=options)`]),
  ].join("\n");
  const start = `${indent}# BEGIN GENERATED ${marker}`;
  const end = `\n${indent}# END GENERATED ${marker}`;
  const [before, current] = builder.split(start);
  if (!current?.includes(end)) throw new Error(`Missing builder section ${marker}`);
  const padding = scope === "module" ? "\n\n" : "\n";
  builder = before + start + "\n" + code + padding + end + current.slice(current.indexOf(end) + end.length);
}

pythonSettings("default theme", "theme", "module", pyTheme, "Set the default theme for charts created afterwards.",
  'rv.theme("air", text_size="large")');
pythonSettings("x axis", "x", "chart", axis.x.properties!, "Set the x-axis options.",
  'chart.x(label="Month")');
pythonSettings("y axis", "y", "chart", axis.y.properties!, "Set the y-axis options.",
  'chart.y(format="percent", label="Share")');
pythonSettings("chart theme", "theme", "chart", pyTheme, "Set a preset and override its whole-chart settings.",
  'chart.theme("air", gridlines="small", text_size="large")');

const outputs = {
  "packages/charts-js/src/charts.ts": ts.join("\n") + "\n",
  "bindings/python/src/richview_charts/__init__.py": pyInit.join("\n").trimEnd() + "\n",
  "bindings/python/src/richview_charts/__init__.pyi": pyStubs.join("\n").trimEnd() + "\n",
  "bindings/python/src/richview_charts/_spec.py": pySpec.join("\n"),
  [builderPath]: builder,
};

for (const [file, contents] of Object.entries(outputs)) {
  const path = new URL(file, root);
  if (process.argv.includes("--check")) {
    if (readFileSync(path, "utf8") !== contents) {
      console.error(`${file} is stale; run node packages/charts-js/tools/generate-types.mts`);
      process.exitCode = 1;
    }
  } else {
    writeFileSync(path, contents);
  }
}
