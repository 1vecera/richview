import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
const { band, line, pivot } = await import(new URL("../dist/index.js", import.meta.url).href) as typeof import("../src/index.js");

type Observation = { date: string; share: number; country: string };

test("builds the same compact spec as the Python builder", async () => {
  const rows = JSON.parse(await readFile(new URL("market-share.data.json", import.meta.url), "utf8")) as Observation[];
  const chart = line(rows, { x: "date", y: "share", color: "country", title: "CZ leads since March" })
    .subtitle("Monthly market share by country")
    .y({ format: "percent", label: "Share" })
    .highlight("CZ")
    .note("Price cut", { date: "2026-03-01", share: 0.31 })
    .rule({ y: 0.25 }, "Target")
    .band({ x: ["2026-06-01", "2026-08-31"] }, "Summer")
    .theme("midnight", { brand: "#0b5fff", textSize: "large" });

  const expected = await readFile(new URL("market-share.spec.json", import.meta.url), "utf8");
  assert.equal(JSON.stringify(chart.spec()) + "\n", expected);
});

test("supports the remaining chained annotations and snapshot isolation", () => {
  const chart = line([{ date: "2026-01-01", value: 1, country: "CZ" }], {
    x: "date", y: "value", color: "country", highlight: ["CZ"],
  }).x({ locale: "cs-CZ" })
    .rule({ x: "2026-01-01" })
    .band({ y: [0, 1] })
    .range({ x: "2026-01-01", y: 0 }, { x: "2026-01-02", y: 1 }, "Range")
    .label("Here", { x: "2026-01-01", y: 1 });
  const expected = {
    v: 1, type: "line", encoding: { x: "date", y: "value", color: "country" },
    highlight: { by: "country", include: ["CZ"] },
    axes: { x: { locale: "cs-CZ" } },
    annotations: [
      { kind: "line", at: { x: "2026-01-01" } },
      { kind: "band", from: { y: 0 }, to: { y: 1 } },
      { kind: "range", from: { x: "2026-01-01", y: 0 }, to: { x: "2026-01-02", y: 1 }, text: "Range" },
      { kind: "text", at: { x: "2026-01-01", y: 1 }, text: "Here" },
    ],
  };
  assert.deepEqual(chart.spec(), expected);
  chart.spec().encoding.x = "value";
  assert.deepEqual(chart.spec(), expected);
});

test("distinguishes channels named like builder functions or the input table", () => {
  const rows = [{ day: "Mon", lower: 2, upper: 4 }];
  assert.deepEqual(band(rows, { x: "day", lower: "lower", upper: "upper" }).spec().encoding, {
    x: "day", lower: "lower", upper: "upper",
  });
  assert.equal(pivot(rows, { rows: "day", columns: "lower", values: "upper" }).spec().encoding.rows, "day");
});
