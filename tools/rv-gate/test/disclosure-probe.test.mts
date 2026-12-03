import assert from "node:assert/strict";
import { test } from "node:test";
import { deflateSync } from "node:zlib";
import { readFileSync } from "node:fs";
import { disclosures, finerCsv, finerJson, finerReport, plantPrivate, refinedPositions } from "../disclosure-probe.mts";
import { expandedColumns } from "../compact-columns.mts";

test("finerReport writes a block's inline rows and a metric's value finer, never its settings", () => {
	const source = [
		"```chart",
		"type: gauge",
		"data:",
		"  inline:",
		"    - {month: 3, share: 0.42, label: North}",
		"style:",
		"  bands:",
		"    - {from: 0, to: 50}",
		"```",
		"",
		"```metric",
		"value: 12480",
		"delta: 0.004",
		"digits: 3",
		"```",
		"",
		"Prose with 61.7 stays.",
	].join("\n");
	const { text, values } = finerReport(source);
	assert.deepEqual(values, [0.420051852, 12481.5407, 0.00400049383]);
	assert.match(text, /- \{month: 3, share: 0\.420051852, label: North\}/);
	assert.match(text, /- \{from: 0, to: 50\}/, "style bands are the author's settings");
	assert.match(text, /^digits: 3$/m);
	assert.match(text, /Prose with 61\.7 stays\./);
});

test("finerReport reads rows at their key's own indent, a block sequence YAML allows", () => {
	const { text, values } = finerReport(["```chart", "type: line", "data:", "  inline:", "  - {month: 2024-11, posts: 12603}", "```"].join("\n"));
	assert.deepEqual(values, [12604.5559]);
	assert.match(text, /^ {2}- \{month: 2024-11, posts: 12604\.5559\}$/m);
});

test("finerCsv writes measured columns finer and keeps placing columns, quoted lines and CRLF headers", () => {
	const values: number[] = [];
	const csv = finerCsv('call,ms\r\n1,191.4\r\n2,"160"\r\n3,86\r\n', values);
	assert.deepEqual(values, [191.42363, 86.0106173]);
	assert.equal(csv.split("\n")[1], "1,191.42363");
	assert.equal(csv.split("\n")[2], '2,"160"\r');
});

test("finerJson writes the numbers under measuring keys finer and keeps placing keys and arrays", () => {
	const values: number[] = [];
	const json = JSON.parse(finerJson('{"nodes":[{"id":3,"weight":12.5,"x":4}],"bounds":[1,2],"total":0}', values));
	assert.deepEqual(values, [12.5015432]);
	assert.deepEqual(json, { nodes: [{ id: 3, weight: 12.5015432, x: 4 }], bounds: [1, 2], total: 0 });
	assert.throws(() => finerJson("not json", []));
});

test("disclosures finds a finer value in an attribute or a payload and ignores media bytes", () => {
	const html = [
		'<td data-rv-sort-value="61.7076173">61.7</td>',
		'<script type="application/json" data-rv-payload>{"derived":[[69.1085,2],[71.1,3]]}</script>',
		'<img src="data:image/png;base64,AAAA/61.7076173AAAA">',
	].join("");
	const found = disclosures(html, [61.7076173, 69.1085309, 71.1087778]);
	assert.deepEqual(
		found.map((f) => [f.raw, f.where]),
		[
			["61.7076173", "attribute data-rv-sort-value"],
			["69.1085", "embedded chart data"],
		],
	);
});

test("compact data is expanded for precision and private-field scans and invalid data fails closed", () => {
	const u32 = (n: number) => { const b = Buffer.alloc(4); b.writeUInt32LE(n); return b; };
	const number = (n: number) => { const b = Buffer.alloc(8); b.writeDoubleLE(n); return Buffer.concat([Buffer.from([3]), b]); };
	const fixture = (values: number[], dictionary: string[]) => {
		const strings = dictionary.flatMap((s) => [u32(Buffer.byteLength(s)), Buffer.from(s)]);
		const raw = Buffer.concat([Buffer.from("RVC1"), u32(values.length), u32(2), Buffer.from([1]), ...values.map(number), Buffer.from([2]), u32(dictionary.length), ...strings, ...values.map((_, i) => u32(i + 1))]);
		return { columns: ["value", "detail"], compact: { version: 1, bytes: raw.length, data: deflateSync(raw).toString("base64") } };
	};
	const html = (payload: unknown) => `<script type="application/json" data-rv-payload>${JSON.stringify(payload)}</script>`;
	assert.deepEqual(disclosures(html(fixture([61.7, 9.2], ["safe", "also safe"])), [61.7076173], ["private-secret", "unprojected-value"]), []);
	const found = disclosures(html(fixture([61.7076173, 9.2], ["private-secret", "unprojected-value"])), [61.7076173], ["private-secret", "unprojected-value"]);
	assert.ok(found.some((f) => f.raw === "61.7076173"));
	assert.ok(found.some((f) => f.raw === "private-secret"));
	assert.ok(found.some((f) => f.raw === "unprojected-value"));
	const mixedRaw = Buffer.concat([Buffer.from("RVC1"), u32(2), u32(1), Buffer.from([4]), u32(1), u32(0), number(61.7076173), Buffer.from([4]), u32(0)]);
	const mixed = { columns: ["value"], compact: { version: 1, bytes: mixedRaw.length, data: deflateSync(mixedRaw).toString("base64") } };
	assert.ok(disclosures(html(mixed), [61.7076173]).some((f) => f.raw === "61.7076173"));
	const bad = fixture([1], ["safe"]);
	bad.compact.version = 2;
	assert.ok(disclosures(html(bad), []).some((f) => "kind" in f && f.kind === "decode"));
	bad.compact.version = 1;
	bad.compact.bytes = 129 * 1024 * 1024;
	assert.ok(disclosures(html(bad), []).some((f) => "kind" in f && f.kind === "decode"));
	bad.compact.bytes = 12;
	bad.compact.data = "invalid";
	assert.ok(disclosures(html(bad), []).some((f) => "kind" in f && f.kind === "decode"));
	const trailing = fixture([1], ["safe"]);
	trailing.compact.data = Buffer.concat([Buffer.from(trailing.compact.data, "base64"), Buffer.from([0])]).toString("base64");
	assert.ok(disclosures(html(trailing), []).some((f) => "kind" in f && f.kind === "decode"));
	const planted = plantPrivate("```chart\ndata:\n  inline:\n  - {x: 1, y: 2}\n  - {x: 2, y: 3}\n```");
	assert.equal(planted.planted, true);
	assert.equal((planted.text.match(/rv_private_disclosure_probe_8c49/g) ?? []).length, 1);
});

test("the offline decoder matches the fixture written and checked by the Rust codec", () => {
	const fixture = JSON.parse(readFileSync(new URL("../fixtures/compact-columns.json", import.meta.url), "utf8"));
	assert.deepEqual(expandedColumns(fixture).rows, fixture.expectedRows);
});

test("refinedPositions takes a refined grid's row positions at their shown value or a base step, never finer", () => {
	// Income on a grid of units (66,000 steps); the base grid's step is 66,000 / 4,095 = 16.117.
	const payload = {
		columns: ["income", "region"],
		quant: { income: { min: 0, max: 66000, steps: 66000 }, life: { min: 37, max: 84, steps: 47 } },
		rows: [
			[9501, "Europe"],
			[10000, "Europe"],
			[10009, "Asia"],
			[10001, "Asia"],
		],
		shown: { income: [9501, 10000, 10000, 10000] },
	};
	const { violations, payload: rest } = refinedPositions(payload);
	assert.deepEqual(violations, [{ column: "income", row: 3, position: 10001, shown: 10000 }]);
	assert.deepEqual(rest.rows, [
		[null, "Europe"],
		[null, "Europe"],
		[null, "Asia"],
		[null, "Asia"],
	]);
	assert.equal(payload.rows[3][0], 10001, "the payload it was given stays as it was");
	const html = `<script type="application/json" data-rv-payload>${JSON.stringify(payload)}</script>`;
	assert.deepEqual(
		disclosures(html, [10001.2346, 10009.31]).map((d) => ["kind" in d ? d.kind : undefined, d.raw, d.where]),
		[["position", "10001", "rows of income, row 3"]],
		"the digit scan does not read a base step on a source value's fifth digit (10009)",
	);
});
