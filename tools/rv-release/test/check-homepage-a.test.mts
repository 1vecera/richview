// Host reason (ARC-03): tests of the release's homepage check. The homepage Daniel approved for candidate/35 and /36 (28 Nov 2026)
// lists Slides as an ecosystem card that links to its guide and shows one decorative slide picture; the check accepts exactly that,
// and still refuses the old slide block, deck links, slide pictures elsewhere, other slides-guide links and a second Slides card.
import test from "node:test";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";

const here = import.meta.dirname;
const approved = readFileSync(join(here, "fixtures/homepage-36.html"), "utf8");
const card = '<li class="eco__card">\n\t\t\t\t\t\t<h3><a href="/docs/slides">';

function check(html: string) {
	const dir = mkdtempSync(join(tmpdir(), "rv-homepage-a-"));
	writeFileSync(join(dir, "index.html"), html);
	const sha256 = createHash("sha256").update(html).digest("hex");
	writeFileSync(join(dir, "build-manifest.json"), JSON.stringify({ outputs: { "checkout:dist/web/index.html": { sha256 } } }));
	const run = spawnSync(process.execPath, [join(here, "../steps/check-homepage-a.mjs"), join(dir, "index.html"), join(dir, "build-manifest.json")], { encoding: "utf8" });
	return { ok: run.status === 0, err: run.stderr };
}
const changed = (from: string, to: string) => { assert.ok(approved.includes(from), `fixture holds ${from}`); return approved.replace(from, to); };

test("the approved homepage passes: Slides as an ecosystem card with its guide link and one decorative picture", () => {
	assert.ok(approved.includes(card));
	assert.equal(check(approved).ok, true);
});

test("a slides-guide link anywhere but the Slides card's heading fails", () => {
	const r = check(changed("<p>Present charts, numbers and text in a deck.</p>", '<p>Present charts in a <a href="/docs/slides/layouts">deck</a>.</p>'));
	assert.equal(r.ok, false); assert.match(r.err, /slide link or block/);
});

test("the old slide block, a deck link and a slide picture outside the card each fail", () => {
	for (const [from, to] of [
		['<section class="close" id="close"', '<section class="home-slides" id="h-home-slides"></section><section class="close" id="close"'],
		['<section class="close" id="close"', '<a href="/monthly-review/">Deck</a><section class="close" id="close"'],
		['<section class="close" id="close"', '<img src="/landing/slides/warmest-years.webp" alt=""><section class="close" id="close"'],
	]) {
		const r = check(changed(from, to));
		assert.equal(r.ok, false, to); assert.match(r.err, /slide link or block/);
	}
});

test("a second Slides card fails, and the card's picture must stay decorative and inside its visual", () => {
	assert.match(check(changed(card, card.replace("<li", '<li class="eco__card"><h3><a href="/docs/slides">Slides</a></h3></li><li'))).err, /more than one Slides ecosystem card/);
	assert.equal(check(changed('class="eco__slide" src="/landing/slides/warmest-years.webp" alt=""', 'class="eco__slide" src="/landing/slides/warmest-years.webp" alt="A slide"')).ok, false);
});

test("a link inside the ecosystem sentence still fails", () => {
	const r = check(changed("adds publishing, a VS Code extension, slides,", 'adds publishing, a VS Code extension, <a href="/docs/slides">slides</a>,'));
	assert.equal(r.ok, false);
});
