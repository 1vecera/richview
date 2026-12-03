// Browser tests for reviewing by importance: the importance and topic filters of a part, the
// cross-part Key decisions view (#/key) saving through the same path as a part, answered items
// reading as done, and the answer help. Uses the repository's Playwright (Chromium) and skips when
// it is not installed.
// Run: node --test tools/lockdown-app/test/ui-review.test.mts
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import type { ChildProcessByStdio } from "node:child_process";
import type { Readable } from "node:stream";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { after, before, test } from "node:test";
import type { Browser, BrowserType, Page } from "playwright";
import type { SavedAnswer } from "../types.mts";

const SERVER = path.join(import.meta.dirname, "..", "server.mjs");
let chromium: BrowserType | null;
try {
	({ chromium } = await import(path.join(import.meta.dirname, "..", "..", "..", "node_modules", "playwright", "index.mjs")));
} catch {
	chromium = null;
}
const skip = chromium ? false : "Playwright is not installed (npm ci in the repository root)";

type TestServer = ChildProcessByStdio<null, Readable, Readable>;

let root: string;
let server: TestServer;
let port: number;
let browser: Browser;

const item = (id: string, importance: string | null, group: string, extra: Record<string, unknown> = {}) => ({
	id,
	kind: "decision",
	group,
	title: `Title ${id}`,
	question: "Keep it?",
	proposed: `Proposal for ${id}.`,
	confidence: "observed",
	sources: [{ label: "Code", ref: "README.md:1" }],
	...(importance ? { importance } : {}),
	...extra,
});

const OPTIONS = {
	options: [
		{ label: "Keep the noun", detail: "Presentation layer." },
		{ label: "Change the noun", detail: "Report product." },
	],
	recommendation: "Keep the noun: it is what the code does.",
};

const PARTS = {
	"01-intent": {
		order: 1,
		title: "Purpose",
		items: [
			item("INT-01", "detail", "Definition"),
			item("INT-02", "key", "Definition", OPTIONS),
			item("INT-03", "important", "Audience"),
			item("INT-04", null, "Audience"),
		],
	},
	"02-delivery": { order: 2, title: "Delivery", items: [item("DEL-01", "key", "Gates"), item("DEL-02", "detail", "Gates")] },
	"03-architecture": { order: 3, title: "Architecture", items: [item("ARC-01", "key", "Components")] },
	"08-open-work": {
		order: 8,
		title: "Open work",
		items: [
			item("OPN-50", "key", "Cross-part contradictions"),
			item("OPN-51", "important", "Cross-part contradictions"),
			item("OPN-70", "key", "Other open work"),
			item("OPN-71", "detail", "Other open work"),
		],
	},
};

async function readAnswers(partId: string): Promise<Record<string, SavedAnswer>> {
	try {
		return JSON.parse(await readFile(path.join(root, "docs", "lockdown", "answers", `${partId}.json`), "utf8")).answers;
	} catch (error) {
		if ((error as NodeJS.ErrnoException).code === "ENOENT") return {};
		throw error;
	}
}

function startServer(dir: string): Promise<{ child: TestServer; port: number }> {
	return new Promise((resolve, reject) => {
		const child = spawn(process.execPath, [SERVER, "--port", "0", "--root", dir], { stdio: ["ignore", "pipe", "pipe"] });
		let output = "";
		child.stdout.on("data", (chunk) => {
			output += chunk;
			const match = /http:\/\/127\.0\.0\.1:(\d+)\//.exec(output);
			if (match) resolve({ child, port: Number(match[1]) });
		});
		child.stderr.on("data", (chunk) => {
			output += chunk;
		});
		child.on("exit", (code) => reject(new Error(`The server exited (${code}): ${output}`)));
	});
}

async function until<T>(check: () => T | Promise<T>, label: string, timeout = 12_000) {
	const end = Date.now() + timeout;
	for (;;) {
		const value = await check();
		if (value) return value;
		if (Date.now() > end) throw new Error(`Timed out waiting for ${label}`);
		await new Promise((resolve) => setTimeout(resolve, 200));
	}
}

const card = (page: Page, id: string) => page.locator(`article[data-item="${id}"]`);
const shownIds = (page: Page) => page.locator("#cards article.card:not([hidden])").evaluateAll((cards) => cards.map((entry) => (entry as HTMLElement).dataset.item));

async function open(page: Page, hash: string, firstId: string) {
	await page.goto(`http://127.0.0.1:${port}/${hash}`);
	await card(page, firstId).waitFor();
}

before(async () => {
	if (skip) return;
	root = await mkdtemp(path.join(os.tmpdir(), "lockdown-ui-review-"));
	await mkdir(path.join(root, "docs", "lockdown", "parts"), { recursive: true });
	for (const [id, part] of Object.entries(PARTS)) {
		const body = { id, status: "ready", summary: "Test part.", ...part };
		await writeFile(path.join(root, "docs", "lockdown", "parts", `${id}.json`), JSON.stringify(body));
	}
	({ child: server, port } = await startServer(root));
	// Full Chromium in headless mode, not the headless shell: under a macOS launchd job, a headless shell
	// installed on an external volume runs no animation frames, so every click waits forever for the
	// element to be stable (probe of 29 Nov 2026). Full Chromium runs frames there.
	browser = await chromium!.launch({ channel: "chromium" });
});

after(async () => {
	await browser?.close();
	server?.kill();
	if (root) await rm(root, { recursive: true, force: true });
});

test("the importance filter narrows a part, sorts key first, is remembered across parts and limits Select all shown", { skip }, async () => {
	const context = await browser.newContext();
	const page = await context.newPage();
	await open(page, "#/part/01-intent", "INT-01");
	// Within a group the key card comes first; an unrated card shows no badge.
	assert.deepEqual(await shownIds(page), ["INT-02", "INT-01", "INT-03", "INT-04"]);
	assert.equal(await card(page, "INT-02").locator(".card-margin .importance-key").textContent(), "Key");
	assert.equal(await card(page, "INT-01").locator(".card-margin .importance").textContent(), "Detail");
	assert.equal(await card(page, "INT-04").locator(".importance").count(), 0);
	assert.match((await page.locator("#part-progress").textContent())!, /0 of 4 answered\s*key 0 of 1/);

	await page.selectOption("#filter-importance", "key");
	assert.deepEqual(await shownIds(page), ["INT-02"]);
	assert.equal(await page.locator("#showing").textContent(), "Showing 1 of 4");
	await page.selectOption("#filter-importance", "important");
	assert.deepEqual(await shownIds(page), ["INT-02", "INT-03"]);
	assert.equal(await page.evaluate(() => localStorage.getItem("richview-lockdown.importance")), "important");

	// Another part opens with the remembered choice; Select all shown and the bulk decision only
	// reach what it shows.
	await open(page, "#/part/02-delivery", "DEL-01");
	assert.equal(await page.locator("#filter-importance").inputValue(), "important");
	assert.deepEqual(await shownIds(page), ["DEL-01"]);
	await page.locator("[data-layout='rows']").click();
	assert.equal(await page.locator("#select-all-label").textContent(), "Select all 1 shown");
	await page.locator("#select-all").check();
	await page.locator("#selection-bar [data-act='sel-defer']").click();
	await until(async () => (await readAnswers("02-delivery"))["DEL-01"]?.decision === "defer", "the bulk defer");
	assert.equal((await readAnswers("02-delivery"))["DEL-02"], undefined);
	await page.selectOption("#filter-importance", "all");
	assert.deepEqual(await shownIds(page), ["DEL-01", "DEL-02"]);
	await context.close();
});

test("the topic filter and Unanswered only combine with importance; answered rows read as done", { skip }, async () => {
	const context = await browser.newContext();
	const page = await context.newPage();
	await open(page, "#/part/01-intent", "INT-01");
	await page.locator("[data-layout='rows']").click();
	assert.deepEqual(await page.locator("#filter-topic option").allTextContents(), ["Any topic", "Definition (2)", "Audience (2)"]);
	await page.selectOption("#filter-topic", "Audience");
	assert.deepEqual(await shownIds(page), ["INT-03", "INT-04"]);
	await page.selectOption("#filter-importance", "important");
	assert.deepEqual(await shownIds(page), ["INT-03"]);
	await page.selectOption("#filter-importance", "all");

	// An answered row says what it holds; an open one says Open.
	await card(page, "INT-03").locator(".row-actions [data-act='accept']").click();
	await until(async () => (await readAnswers("01-intent"))["INT-03"]?.decision === "accept", "the accept");
	const badge = card(page, "INT-03").locator(".row-meta .decision-state");
	assert.equal(await badge.textContent(), "Accepted");
	assert.match((await badge.getAttribute("class"))!, /is-accept/);
	assert.equal(await card(page, "INT-04").locator(".row-meta .decision-state").textContent(), "Open");

	await page.locator("#filter-unanswered").check();
	assert.deepEqual(await shownIds(page), ["INT-04"]);
	assert.equal(await page.locator("#filter-view").inputValue(), "unanswered");
	await page.selectOption("#filter-topic", "any");
	assert.deepEqual(await shownIds(page), ["INT-02", "INT-01", "INT-04"]);
	await page.locator("#filter-unanswered").uncheck();
	assert.equal(await page.locator("#filter-view").inputValue(), "all");
	await context.close();
});

test("#/key lists every key card in the start page's order and saves through the part's own path", { skip }, async () => {
	const context = await browser.newContext();
	const page = await context.newPage();
	await page.goto(`http://127.0.0.1:${port}/#/`);
	// The tests share one server: DEL-01 was deferred and INT-03 accepted above.
	const startLine = page.locator(".start-key-line");
	await until(async () => /Key decisions\s*1 of 5 answered/.test((await startLine.textContent())!), "the key progress on the start page");
	await page.locator("#rail-key").click();
	await card(page, "OPN-50").waitFor();
	assert.equal(await page.locator("#rail-key").getAttribute("aria-current"), "page");
	assert.deepEqual(await page.locator(".group-title").evaluateAll((titles) => titles.map((title) => title.firstChild!.textContent)), [
		"Part 08 · Cross-part contradictions",
		"Part 01 · Purpose",
		"Part 02 · Delivery",
		"Part 03 · Architecture",
		"Part 08 · Open work",
	]);
	assert.deepEqual(await shownIds(page), ["OPN-50", "INT-02", "DEL-01", "ARC-01", "OPN-70"]);
	assert.match((await page.locator("#part-progress").textContent())!, /1 of 5 key decisions answered/);

	// Choosing an option on a card opened in place saves to that card's part.
	await card(page, "INT-02").locator(".row-title").click();
	await card(page, "INT-02").locator("[data-act='choose'][data-option='1']").click();
	await until(async () => (await readAnswers("01-intent"))["INT-02"]?.decision === "edit", "the choice saved to part 01");
	assert.match((await readAnswers("01-intent"))["INT-02"].text!, /^Chosen option: Change the noun\./);
	assert.equal(await card(page, "INT-02").locator(".card-status .decision-state").textContent(), "Chosen: Change the noun");
	await until(async () => /Saved as your choice/.test((await card(page, "INT-02").locator(".card-status .save-state").textContent())!), "Saved as your choice");
	assert.match((await page.locator(".group[data-group='Part 01 · Purpose'] .group-count").textContent())!, /1 of 1 answered/);

	// A decision that fails is journaled under its own part and retried, as in a part.
	await page.route("**/api/answers/**", (route) => route.abort("connectionrefused"));
	await card(page, "OPN-50").locator(".row-actions [data-act='reject']").click();
	await until(async () => (await card(page, "OPN-50").textContent())!.includes("Not saved"), "Not saved");
	const journal = JSON.parse((await page.evaluate(() => localStorage.getItem("lockdown.journal.v1")))!);
	assert.equal(journal.entries["08-open-work/OPN-50"].intent.decision, "reject");
	await page.unroute("**/api/answers/**");
	// The network is back: say so, as the browser does, rather than wait for the 5 s poll, whose
	// refresh can take longer than the deadline on a loaded host. The app skips a retry
	// while one is reading the part or saving the card, so the event is sent until one lands. The
	// poll's own retry stays covered by ui-journal.test.mts.
	await until(async () => {
		await page.evaluate(() => window.dispatchEvent(new Event("online")));
		return (await readAnswers("08-open-work"))["OPN-50"]?.decision === "reject";
	}, "the retried reject");
	const log = (await readFile(path.join(root, "docs", "lockdown", "answers", "log.jsonl"), "utf8")).trim().split("\n").map((line) => JSON.parse(line));
	assert.ok(log.some((line) => line.partId === "08-open-work" && line.itemId === "OPN-50" && line.decision === "reject"));
	await until(async () => /3 of 5 key decisions answered/.test((await page.locator("#part-progress").textContent())!), "the progress");

	// Unanswered only, then widening to key and important cards.
	await page.locator("#filter-unanswered").check();
	assert.deepEqual(await shownIds(page), ["ARC-01", "OPN-70"]);
	await page.selectOption("#filter-importance", "important");
	assert.deepEqual(await shownIds(page), ["OPN-51", "ARC-01", "OPN-70"]);
	assert.match((await page.locator("#part-progress").textContent())!, /4 of 7 key and important cards answered/);
	assert.equal(await page.evaluate(() => localStorage.getItem("richview-lockdown.importance.key")), "important");
	// The part filter keeps its own remembered choice.
	assert.equal(await page.evaluate(() => localStorage.getItem("richview-lockdown.importance")), null);

	// The part shows the answer given in the Key decisions view.
	await open(page, "#/part/01-intent", "INT-02");
	assert.equal(await card(page, "INT-02").locator(".card-status .decision-state").textContent(), "Chosen: Change the noun");
	assert.equal(await page.evaluate(() => localStorage.getItem("lockdown.journal.v1")), null);
	// The address of a key card opens it in the Key decisions view.
	await page.goto(`http://127.0.0.1:${port}/#/key/ARC-01`);
	await until(async () => (await card(page, "ARC-01").getAttribute("class"))!.includes("is-open"), "ARC-01 opened in place");
	await context.close();
});

test("answering explains itself: tooltips on every answer button, the options line and the help panel", { skip }, async () => {
	const context = await browser.newContext();
	const page = await context.newPage();
	await open(page, "#/part/03-architecture", "ARC-01");
	const arc = card(page, "ARC-01");
	const help = async (selector: string) => {
		const button = arc.locator(selector).first();
		return [await button.getAttribute("title"), await button.getAttribute("aria-description")];
	};
	for (const [selector, text] of [
		[".actions [data-act='accept']", /Keep the proposal as written/],
		[".actions [data-act='edit']", /replaces the proposal, so no Accept is needed/],
		[".actions [data-act='reject']", /rewrite does not build or follow it/],
		[".actions [data-act='defer']", /Decide later/],
		[".row-actions [data-act='accept']", /Keep the proposal as written/],
		["[data-act='note']", /not an answer/],
		["[data-act='clear']", /Remove your decision/],
	] as const) {
		const [title, description] = await help(selector);
		assert.match(title!, text, selector);
		assert.equal(description, title, selector);
	}
	await open(page, "#/part/01-intent", "INT-02");
	const int = card(page, "INT-02");
	assert.match((await int.locator(".options-hint").textContent())!, /Choose an option, or Accept takes the recommended one\. Choosing is your whole answer\./);
	assert.match((await int.locator("[data-act='choose']").first().getAttribute("title"))!, /that is your full answer/);
	// INT-02 holds a choice (above): Accept says it would replace it.
	assert.match((await int.locator(".actions [data-act='accept']").getAttribute("title"))!, /Replaces your choice with the recommended option/);

	// The help opens from the header and with ?, and Esc closes it.
	await page.locator("#help-toggle").click();
	assert.equal(await page.locator("#help").isVisible(), true);
	assert.match((await page.locator("#help").textContent())!, /Note.*A comment for the agents, not an answer/s);
	await page.keyboard.press("Escape");
	assert.equal(await page.locator("#help").isHidden(), true);
	await page.locator("body").press("?");
	assert.equal(await page.locator("#help").isVisible(), true);
	assert.equal(await page.locator("#help-toggle").getAttribute("aria-expanded"), "true");
	await page.keyboard.press("?");
	assert.equal(await page.locator("#help").isHidden(), true);
	await context.close();
});

test("dashboard opens the technical reader and an open question moves to the filtered answer list", { skip }, async () => {
	const dir = path.join(root, "docs/how-it-works");
	await mkdir(path.join(dir, "diagrams"), { recursive: true });
	await writeFile(path.join(dir, "README.md"), "# How RichView works\n\n## Parts\n\n[Renderer](core.md#modules)");
	await writeFile(path.join(dir, "core.md"), "# Renderer\n\n## Modules\n\n- Library\n  - [Source](../../crates/core/lib.rs#L5)\n\n![Flow](diagrams/core.svg)\n\n| Name | Path |\n| --- | --- |\n| Lib | `src` |\n\n```rs\nfn main() {}\n```");
	await writeFile(path.join(dir, "diagrams/core.svg"), '<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"/>');
	const context = await browser.newContext();
	const page = await context.newPage();
	try {
		await page.goto(`http://127.0.0.1:${port}/`);
		const doors = page.getByRole("navigation", { name: "Project dashboard" });
		const { totals } = await (await page.request.get(`http://127.0.0.1:${port}/api/parts`)).json();
		await doors.getByText(`${totals.itemCount - totals.answeredCount} questions`, { exact: true }).waitFor();
		await doors.getByRole("link", { name: /How it works.*2 pages/ }).click();
		await page.getByRole("link", { name: "Renderer", exact: true }).first().click();
		await page.locator(".doc-body li li code").waitFor();
		assert.match(await page.locator(".doc-body li li").innerText(), /crates\/core\/lib.rs/);
		assert.equal(await page.locator(".doc-body table tbody tr").count(), 1);
		assert.equal(await page.locator(".doc-body pre code").innerText(), "fn main() {}");
		assert.ok(await page.locator(".doc-contents").isVisible());
		await until(() => page.locator(".doc-body img").evaluate(img => (img as HTMLImageElement).naturalWidth > 0), "loaded diagram");
		await page.goto(`http://127.0.0.1:${port}/#/open`);
		await card(page, "OPN-71").waitFor();
		const ids = await shownIds(page);
		assert.ok(ids.includes("OPN-70") && ids.indexOf("OPN-70") < ids.indexOf("OPN-71"));
		const row = card(page, "OPN-71");
		await row.locator(".row [data-act='edit']").click();
		await row.locator("[data-role='edit']").fill("Dashboard edit");
		await row.locator("[data-role='edit']").press("Control+Enter");
		await until(async () => (await readAnswers("08-open-work"))["OPN-71"]?.text === "Dashboard edit", "saved through the card");
		await until(async () => !await row.isVisible(), "answered row leaves the queue");
		await page.goto(`http://127.0.0.1:${port}/#/answered`);
		await page.getByRole("combobox", { name: "Part", exact: true }).selectOption("08-open-work");
		await page.getByRole("combobox", { name: "Decision", exact: true }).selectOption("edit");
		await page.getByRole("searchbox", { name: "Search", exact: true }).fill("Dashboard edit");
		const entry = page.locator(".answer-entry:visible");
		assert.equal(await entry.count(), 1);
		assert.match(await entry.innerText(), /Dashboard edit/);
		assert.match(await entry.innerText(), /Proposal for OPN-71/);
		await entry.getByRole("link", { name: /OPN-71 Title/ }).click();
		await card(page, "OPN-71").waitFor();
		assert.match(page.url(), /#\/part\/08-open-work\/OPN-71$/);
	} finally {
		await context.close();
	}
});

test("How it works updates from an empty directory to a page list and then the index", { skip }, async () => {
	const dir = path.join(root, "docs/how-it-works");
	await rm(dir, { recursive: true, force: true });
	const page = await browser.newPage();
	try {
		await page.goto(`http://127.0.0.1:${port}/#/how-it-works`);
		await page.getByText(/Technical pages appear here/).waitFor();
		await mkdir(dir);
		await writeFile(path.join(dir, "core.md"), "# Renderer");
		await page.getByRole("main").getByRole("link", { name: "Renderer" }).waitFor();
		await writeFile(path.join(dir, "README.md"), "# Technical index\n\n## Modules\n\n[Renderer](core.md)");
		await page.getByRole("heading", { name: "Technical index" }).waitFor();
	} finally {
		await page.close();
	}
});
