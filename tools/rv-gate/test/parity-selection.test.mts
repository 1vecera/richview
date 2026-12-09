// Host reason (ARC-03): drives the real selectors (the fast gate's question and the release run's plan) over fixture change sets, without Git or Cargo.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import test from "node:test";
import { affected, parityReason } from "../lib/impact.mts";
import type { WorkspaceCrate } from "../lib/impact.mts";
import { devWasmScript, parityCommands } from "../lib/fast.mts";
import { releasePlan } from "../lib/release.mts";
import { STEPS } from "../lib/steps.mts";

const crate = (name: string, dir: string, deps: string[] = []): WorkspaceCrate => ({ name, dir, deps, targets: [] });
// The workspace's real dependency edges among the crates that matter here.
const graph = [
	crate("richview-chart", "richview-chart"),
	crate("richview-chart-spec", "crates/richview-chart-spec", ["richview-chart"]),
	crate("richview-core", "crates/richview-core", ["richview-chart", "richview-chart-spec"]),
	crate("richview-share", "crates/richview-share", ["richview-chart", "richview-core"]),
	crate("richview-app", "crates/richview-app", ["richview-core", "richview-share"]),
	crate("richview-publish-server", "crates/richview-publish-server", ["richview-core"]),
	crate("richview-publish", "crates/richview-publish", ["richview-app", "richview-chart", "richview-core", "richview-publish-server", "richview-share"]),
	crate("richview-runtime", "crates/richview-runtime", ["richview-chart", "richview-chart-spec", "richview-core"]),
	crate("richview-site", "crates/richview-site", ["richview-chart", "richview-core"]),
];

/** What a change selects: the fast gate's reason, and whether the release run's plan runs the same step. */
function selection(changed: string[]) {
	const impact = affected(changed, graph, new Map());
	const plan = releasePlan(STEPS, changed, graph, new Map(), { read: () => null });
	const release = [...plan.cheap, ...plan.parallel, ...plan.afterBuild, ...plan.alone].some((step) => step.id === "publish-tests");
	return { fast: parityReason(changed, impact.crates), release };
}

test("the fast gate runs the parity sequence for exactly the changes the release run runs it for", () => {
	const cases: [string, string[], boolean][] = [
		["the Publish server's routes", ["crates/richview-publish-server/src/routes.rs"], true],
		["the Publish builder", ["crates/richview-publish/src/build.rs"], true],
		["the Worker's tests", ["cloudflare/publish/test/parity.test.ts"], true],
		["the Worker", ["cloudflare/publish/adapter.ts"], true],
		["the News publication", ["publications/news/site.yaml"], true],
		["a News story", ["publications/news/items/small-samples/index.rmd"], true],
		["the renderer, which the Publish server builds against", ["crates/richview-core/src/render.rs"], true],
		["the report stylesheet inside core", ["crates/richview-core/assets/report.css"], true],
		["the chart engine, below core", ["richview-chart/src/lib.rs"], true],
		["the lockfile", ["Cargo.lock"], true],
		["the browser runtime, which the parity test stubs", ["crates/richview-runtime/src/web/reading.rs"], false],
		["the site crate", ["crates/richview-site/src/lib.rs"], false],
		["a docs page", ["docs/public/styles.md"], false],
		["the gate itself", ["tools/rv-gate/lib/fast.mts"], false],
	];
	for (const [name, changed, expected] of cases) {
		const { fast, release } = selection(changed);
		assert.equal(Boolean(fast), expected, `fast, ${name}: ${fast}`);
		assert.equal(release, expected, `release, ${name}`);
	}
});

test("the reason names what reached the sequence", () => {
	const { fast } = selection(["crates/richview-publish-server/src/routes.rs", "cloudflare/publish/adapter.ts"]);
	assert.equal(fast, "cloudflare/publish/adapter.ts changed; richview-publish-server and richview-publish affected");
	assert.equal(selection(["publications/news/site.yaml"]).fast, "publications/news/site.yaml changed");
	assert.equal(selection(["crates/richview-core/src/render.rs"]).fast, "richview-publish-server and richview-publish affected");
});

test("the 7 December change set, which broke the next full's parity step behind a green fast, selects the sequence", () => {
	// `git diff 0498a6579 3eb49000e --name-only`: the report footer, and with it one selector in the Publish server's embed hide rule.
	const changed = [
		"assets/docs/docs.css", "assets/showcase/showcase.css", "crates/richview-app/src/export_pdf.rs", "crates/richview-app/tests/report_folders.rs",
		"crates/richview-build/src/documentation.rs", "crates/richview-build/src/documentation/previews.rs", "crates/richview-core/assets/print.css",
		"crates/richview-core/assets/report.css", "crates/richview-core/src/company_brand.rs", "crates/richview-core/src/footer.rs", "crates/richview-core/src/lib.rs",
		"crates/richview-core/src/reading.rs", "crates/richview-core/src/registry.rs", "crates/richview-core/src/render.rs", "crates/richview-core/src/style.rs",
		"crates/richview-core/src/style/components.rs", "crates/richview-core/src/style/vocabulary.rs", "crates/richview-core/tests/fixtures/style-dev/preset-hand-drawn.json",
		"crates/richview-core/tests/footer.rs", "crates/richview-core/tests/integration.rs", "crates/richview-core/tests/print_a11y.rs", "crates/richview-core/tests/shell.rs",
		"crates/richview-core/tests/style_rules.rs", "crates/richview-publish-server/src/routes.rs", "crates/richview-publish/tests/news.rs", "crates/richview-runtime/src/web/reading.rs",
		"docs/RMD-SPEC.md", "docs/how-it-works/core.md", "docs/lockdown/drafts/report-footer-cards.json", "docs/public/authoring.md", "docs/public/footers.md", "docs/public/styles.md",
		"scripts/verify-figure-expand.ts", "tools/api-contracts/snapshots/core-root.json", "tools/rv-gate/coverage.json",
	];
	const { fast, release } = selection(changed);
	assert.ok(fast?.includes("richview-publish-server"), String(fast));
	assert.ok(release, "the release run already ran its publish-tests step for this set");
	// The one file that broke it, alone, selects it too.
	assert.ok(selection(["crates/richview-publish-server/src/routes.rs"]).fast);
});

const repository = fileURLToPath(new URL("../../..", import.meta.url));

test("the fast gate runs the registry's publish-tests commands, so it cannot test less than the full does", () => {
	const step = STEPS.find((candidate) => candidate.id === "publish-tests");
	assert.ok(step?.run);
	const commands = parityCommands("/run", repository);
	assert.equal(commands.length, step.run.length);
	assert.ok(!JSON.stringify(commands).includes("{run}"), "every {run} is filled in");
	const build = commands.find((command) => command.cmd === "cargo");
	const parity = commands.find((command) => command.args.includes("cloudflare/publish/test/parity.test.ts"));
	assert.ok(build && parity);
	assert.equal(parity.env.PARITY_REQUIRED, "1", "a missing release fails the sequence, as in the full");
	assert.equal(parity.env.PARITY_RELEASE_DIR, build.args[build.args.indexOf("--output") + 1], "the parity test reads the release the News build wrote");
	assert.ok(commands.indexOf(build) < commands.indexOf(parity));
	assert.ok(commands.some((command) => command.args.includes("cloudflare/publish/test/*.test.ts")), "the Worker tests run in it, which the Worker suite would otherwise run alone");
	// Every command is the registry's, in its order, but the Wasm build.
	const same = commands.filter((command) => command.cmd !== "sh");
	assert.deepEqual(same.map(({ cmd, args }) => [cmd, args]), step.run.filter(({ cmd, args }) => !(cmd === "npm" && args[1] === "build:wasm")).map(({ cmd, args }) => [cmd, args.map((arg) => arg.replaceAll("{run}", "/run"))]));
});

test("the Wasm build in the fast gate is the package's own script in the dev profile, which takes no release hold", () => {
	const wasm = parityCommands("/run", repository).filter((command) => command.cmd === "sh");
	assert.equal(wasm.length, 1);
	const [{ args, cwd, cargo }] = wasm;
	assert.equal(cwd, "cloudflare/publish");
	assert.ok(cargo, "it builds with Cargo, so it takes the fast hold like the News build");
	const script = (JSON.parse(readFileSync(join(repository, "cloudflare/publish/package.json"), "utf8")) as { scripts: Record<string, string> }).scripts["build:wasm"];
	assert.equal(args[1], devWasmScript(script));
	assert.ok(!/release/.test(args[1]), args[1]);
	for (const part of ["cargo build --locked -p richview-publish-server --target wasm32-unknown-unknown", "wasm-bindgen --target web --out-dir pkg", "/wasm32-unknown-unknown/debug/richview_publish_server.wasm"]) assert.ok(args[1].includes(part), part);
	// A script that changes shape is not guessed at: the registry's release build stays.
	assert.equal(devWasmScript("cargo build -p x --target wasm32-unknown-unknown && wasm-bindgen --out-dir pkg target/wasm32-unknown-unknown/debug/x.wasm"), undefined);
	assert.equal(devWasmScript("cargo build --release -p x && wasm-bindgen target/release/x.wasm"), undefined);
});
