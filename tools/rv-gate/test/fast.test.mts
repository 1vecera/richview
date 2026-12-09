// Host reason (ARC-03): run the actual fast selector against Cargo metadata without compiling or using the shared target.
import assert from "node:assert/strict";
import childProcess, { execFileSync } from "node:child_process";
import { EventEmitter } from "node:events";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { syncBuiltinESMExports } from "node:module";
import { dirname, join } from "node:path";
import { PassThrough } from "node:stream";
import test from "node:test";
import type { CargoMetadata } from "../lib/impact.mts";
import { committedCoverage, fastGate, testBinaries } from "../lib/fast.mts";

test("chart changes run the core authored type contracts without selecting every core integration", async t => {
	mkdirSync("tmp", { recursive: true });
	const cwd = mkdtempSync(join(process.cwd(), "tmp/fast-chart-contracts-"));
	t.after(() => rmSync(cwd, { recursive: true, force: true }));
	const put = (file: string, source: string | Uint8Array) => {
		mkdirSync(dirname(join(cwd, file)), { recursive: true });
		writeFileSync(join(cwd, file), source);
	};
	put("Cargo.toml", '[workspace]\nresolver = "3"\nmembers = ["richview-chart", "crates/richview-core"]\n');
	for (const [name, dir] of [["richview-chart", "richview-chart"], ["richview-core", "crates/richview-core"]]) {
		put(`${dir}/Cargo.toml`, `[package]\nname = "${name}"\nversion = "0.0.0"\nedition = "2024"\n${name === "richview-core" ? '[dependencies]\nrichview-chart = { path = "../../richview-chart" }\n' : ""}`);
		put(`${dir}/src/lib.rs`, "pub fn value() -> u8 { 1 }\n");
	}
	for (const name of ["chart_types", "spec_docs", "type_contracts", "boxplot_contract", "histogram_contract", "interval_contract", "numeric_range_contract", "host_contract"])
		put(`crates/richview-core/tests/${name}.rs`, "#[test]\nfn contract() {}\n");
	const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", "-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", stdio: "pipe" }).trim();
	git("init", "-q"); git("add", "."); git("commit", "-qm", "Base");
	const base = git("rev-parse", "HEAD");
	put("richview-chart/src/lib.rs", "pub fn value() -> u8 { 2 }\n");
	const lines: string[] = [];
	t.mock.method(console, "log", (...args: unknown[]) => lines.push(args.join(" ")));
	assert.equal(await fastGate({ cwd, target: join(cwd, "protocol-cache"), base, plan: true }), 0);
	const plan = lines.join("\n");
	assert.ok(plan.includes("richview-core --test type_contracts (integration)"), plan);
	assert.ok(plan.includes("richview-core --test chart_types (integration)"), "Keep the existing chart contract");
	assert.ok(!plan.includes("richview-core --test host_contract"), "Unrelated dependent integrations stay outside the default chart plan");
});

test("a merged integration binary runs only the modules that read an untraced changed file, and all of it when its crate changed", async t => {
	mkdirSync("tmp", { recursive: true });
	const cwd = mkdtempSync(join(process.cwd(), "tmp/fast-merged-"));
	t.after(() => rmSync(cwd, { recursive: true, force: true }));
	const put = (file: string, source: string | Uint8Array) => {
		mkdirSync(dirname(join(cwd, file)), { recursive: true });
		writeFileSync(join(cwd, file), source);
	};
	put("Cargo.toml", '[workspace]\nresolver = "3"\nmembers = ["crates/merged"]\n');
	put("crates/merged/Cargo.toml", '[package]\nname = "merged"\nversion = "0.0.0"\nedition = "2024"\nautotests = false\n\n[[test]]\nname = "integration"\npath = "tests/integration.rs"\n');
	put("crates/merged/src/lib.rs", "pub fn value() -> u8 { 1 }\n");
	put("crates/merged/tests/integration.rs", 'mod common;\n#[path = "alpha.rs"]\nmod alpha;\n#[path = "beta.rs"]\nmod beta;\n');
	put("crates/merged/tests/common/mod.rs", "pub fn help() {}\n");
	put("crates/merged/tests/alpha.rs", 'use super::common;\n#[test]\nfn works() { common::help(); let _ = "data/first/sample.csv"; }\n');
	put("crates/merged/tests/beta.rs", 'use super::common;\n#[test]\nfn works() { common::help(); let _ = "data/second/sample.csv"; }\n');
	put("data/first/sample.csv", "a\n1\n");
	put("data/second/sample.csv", "a\n1\n");
	const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", "-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", stdio: "pipe" }).trim();
	git("init", "-q"); git("add", "."); git("commit", "-qm", "Base");
	const base = git("rev-parse", "HEAD");
	const planFor = async () => {
		const lines: string[] = [];
		const log = t.mock.method(console, "log", (...args: unknown[]) => lines.push(args.join(" ")));
		try { assert.equal(await fastGate({ cwd, target: join(cwd, "protocol-cache"), base, plan: true }), 0); } finally { log.mock.restore(); }
		return lines.join("\n");
	};
	put("data/first/sample.csv", "a\n2\n");
	const one = await planFor();
	assert.ok(one.includes("merged --test integration -- alpha:: (integration)"), one);
	assert.ok(!one.includes("beta::"), "a module that does not read the changed file is not selected");
	put("data/second/sample.csv", "a\n2\n");
	const two = await planFor();
	assert.ok(two.includes("merged --test integration -- alpha:: beta:: (integration)"), two);
	put("crates/merged/src/lib.rs", "pub fn value() -> u8 { 2 }\n");
	const crate = await planFor();
	assert.ok(crate.includes("merged --test integration (integration)"), `a change to the crate runs its whole merged binary: ${crate}`);
	assert.ok(!crate.includes(" -- alpha::"), crate);
});

test("a file one crate compiles in and another crate's test reads at run time selects both", async t => {
	mkdirSync("tmp", { recursive: true });
	const cwd = mkdtempSync(join(process.cwd(), "tmp/fast-traced-reader-"));
	t.after(() => rmSync(cwd, { recursive: true, force: true }));
	const put = (file: string, source: string | Uint8Array) => {
		mkdirSync(dirname(join(cwd, file)), { recursive: true });
		writeFileSync(join(cwd, file), source);
	};
	put("Cargo.toml", '[workspace]\nresolver = "3"\nmembers = ["crates/richview-core", "crates/richview-app"]\n');
	put("crates/richview-core/Cargo.toml", '[package]\nname = "richview-core"\nversion = "0.0.0"\nedition = "2024"\nautotests = false\n\n[[test]]\nname = "integration"\npath = "tests/integration.rs"\n');
	put("crates/richview-core/src/lib.rs", "pub fn value() -> u8 { 1 }\n");
	put("crates/richview-core/tests/integration.rs", '#[path = "palettes.rs"]\nmod palettes;\n#[path = "showcase.rs"]\nmod showcase;\n#[path = "other.rs"]\nmod other;\n');
	// The palettes check walks whole folders, as crates/richview-core/tests/palettes.rs does.
	put("crates/richview-core/tests/palettes.rs", '#[test]\nfn product_colours_are_authored_in_oklch() { for _ in ["assets/docs", "assets/showcase"] {} }\n');
	put("crates/richview-core/tests/showcase.rs", '#[test]\nfn reads_one_file() { let _ = "assets/showcase/showcase.css"; }\n');
	put("crates/richview-core/tests/other.rs", "#[test]\nfn unrelated() {}\n");
	put("crates/richview-app/Cargo.toml", '[package]\nname = "richview-app"\nversion = "0.0.0"\nedition = "2024"\n');
	put("crates/richview-app/src/lib.rs", 'pub const DOCS_CSS: &str = include_str!("../../../assets/docs/docs.css");\n#[test]\nfn serves_docs_css() {}\n');
	put("assets/docs/docs.css", "a { color: oklch(0.2 0 0); }\n");
	put("assets/showcase/showcase.css", "a { color: oklch(0.2 0 0); }\n");
	put("assets/showcase/themes/v05.rstyle.yaml", "name: v05\n");
	const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", "-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", stdio: "pipe" }).trim();
	git("init", "-q"); git("add", "."); git("commit", "-qm", "Base");
	const base = git("rev-parse", "HEAD");
	const planFor = async (file: string, source: string) => {
		put(file, source);
		const lines: string[] = [];
		const log = t.mock.method(console, "log", (...args: unknown[]) => lines.push(args.join(" ")));
		try { assert.equal(await fastGate({ cwd, target: join(cwd, "protocol-cache"), base, plan: true }), 0); } finally { log.mock.restore(); git("checkout", "-q", "--", file); }
		return lines.join("\n");
	};
	// fdb2865d7 wrote #000 into docs.css: fast ran the app that compiles it in, and the full failed in palettes.
	const docs = await planFor("assets/docs/docs.css", "a { color: #000; }\n");
	assert.ok(docs.includes("crates changed: richview-app"), docs);
	assert.ok(docs.includes("richview-app (lib)"), `the crate that compiles the file in still runs: ${docs}`);
	assert.ok(docs.includes("richview-core --test integration -- palettes:: (integration)"), `the test that reads it at run time runs too: ${docs}`);
	assert.ok(!docs.includes("other::") && !docs.includes("showcase::"), docs);
	// A file deeper than the folder a test walks is read too; a test naming a sibling path is not selected.
	const theme = await planFor("assets/showcase/themes/v05.rstyle.yaml", "name: v05\nbackground: \"#000\"\n");
	assert.ok(theme.includes("richview-core --test integration -- palettes:: (integration)"), theme);
	assert.ok(!theme.includes("showcase::") && !theme.includes("other::"), theme);
});

test("a change to any chart page selects the editor's snippets test, even when its example is unchanged", async t => {
	mkdirSync("tmp", { recursive: true });
	const cwd = mkdtempSync(join(process.cwd(), "tmp/fast-snippets-"));
	t.after(() => rmSync(cwd, { recursive: true, force: true }));
	const put = (file: string, source: string | Uint8Array) => {
		mkdirSync(dirname(join(cwd, file)), { recursive: true });
		writeFileSync(join(cwd, file), source);
	};
	put("Cargo.toml", '[workspace]\nresolver = "3"\nmembers = ["crates/richview-editor"]\n');
	put("crates/richview-editor/Cargo.toml", '[package]\nname = "richview-editor"\nversion = "0.0.0"\nedition = "2024"\n');
	put("crates/richview-editor/src/lib.rs", "pub fn value() -> u8 { 1 }\n");
	put("crates/richview-editor/tests/snippets.rs", "#[test]\nfn committed_snippets_match_the_generator() {}\n");
	const page = (prose: string) => `# Bar\n\n## Source\n\n\`\`\`\`rmd\n\`\`\`chart\ntype: bar\n\`\`\`\n\`\`\`\`\n\n${prose}\n`;
	put("docs/public/charts/bar.md", page("Bars compare."));
	const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", "-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", stdio: "pipe" }).trim();
	git("init", "-q"); git("add", "."); git("commit", "-qm", "Base");
	const base = git("rev-parse", "HEAD");
	// Prose only: the page's first example, the snippet itself, is unchanged.
	put("docs/public/charts/bar.md", page("Bars compare amounts across categories."));
	const lines: string[] = [];
	t.mock.method(console, "log", (...args: unknown[]) => lines.push(args.join(" ")));
	assert.equal(await fastGate({ cwd, target: join(cwd, "protocol-cache"), base, plan: true }), 0);
	const plan = lines.join("\n");
	assert.ok(plan.includes("richview-editor --test snippets (integration)"), plan);
	assert.match(plan, /snippets: docs\/public\/charts\/bar\.md \(the snippets' source\)/);
});

test("fast runs a changed crate's unchanged Cargo integration targets, and with --dependent-tests its dependents' too, without expanding features", async t => {
	mkdirSync("tmp", { recursive: true });
	const root = mkdtempSync(join(process.cwd(), "tmp/fast-integrations-")), cwd = join(root, "workspace");
	t.after(() => rmSync(root, { recursive: true, force: true }));
	mkdirSync(cwd);
	const packages = ["writer", "reader", "integration"].map((name): CargoMetadata["packages"][number] => {
		mkdirSync(join(cwd, name, "src"), { recursive: true });
		mkdirSync(join(cwd, name, "tests"));
		const manifest_path = join(cwd, name, "Cargo.toml"), src_path = join(cwd, name, "src/lib.rs");
		writeFileSync(manifest_path, `[package]\nname="${name}"\nversion="0.1.0"\nedition="2024"\n`);
		writeFileSync(src_path, name === "integration" ? "pub fn value() {}\n" : "#[test]\nfn unit_contract() {}\n");
		return { name, manifest_path, dependencies: name === "reader" ? [{ name: "writer" }] : [], targets: [{ name, kind: ["lib"], src_path }] };
	});
	const addTest = (pkg: CargoMetadata["packages"][number], name: string, file = `tests/${name}.rs`, flags: { test?: boolean } = {}) => {
		const src_path = join(cwd, pkg.name, file); mkdirSync(join(src_path, ".."), { recursive: true });
		writeFileSync(src_path, name === "ignored" ? '#[test]\n#[ignore = "requires the release runtime"]\nfn release_case() {}\n' : "#[test]\nfn contract() {}\n");
		pkg.targets.push({ name, kind: ["test"], test: true, src_path, ...flags });
	};
	addTest(packages[0], "contract"); addTest(packages[0], "ignored"); addTest(packages[0], "nested", "tests/nested/main.rs");
	addTest(packages[0], "outside", "verification/check.rs"); addTest(packages[0], "disabled", undefined, { test: false });
	addTest(packages[1], "consumer"); addTest(packages[2], "only_contract");
	writeFileSync(packages[0].manifest_path, readFileSync(packages[0].manifest_path, "utf8") + '\n[[test]]\nname="outside"\npath="verification/check.rs"\n\n[[test]]\nname="disabled"\ntest=false\n');
	writeFileSync(packages[1].manifest_path, readFileSync(packages[1].manifest_path, "utf8") + '\n[dependencies]\nwriter={path="../writer"}\n');
	writeFileSync(join(cwd, "Cargo.toml"), '[workspace]\nmembers=["writer","reader","integration"]\n');
	const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", ...args], { cwd, stdio: "pipe" });
	git("init", "-q"); git("add", "."); git("commit", "-qm", "base"); git("update-ref", "refs/remotes/origin/dev", "HEAD");
	const previousHome = process.env.RV_GATE_HOME; process.env.RV_GATE_HOME = join(root, "gate-home");
	t.after(() => { if (previousHome === undefined) delete process.env.RV_GATE_HOME; else process.env.RV_GATE_HOME = previousHome; });
	const originalSync = childProcess.spawnSync, originalSpawn = childProcess.spawn;
	t.mock.method(childProcess, "spawnSync", (command: string, args: readonly string[], options: childProcess.SpawnSyncOptionsWithStringEncoding) => {
		if (command === "df") return { status: 0, stdout: "Filesystem blocks used available capacity mounted\nfixture 200 1 100 1% /\n" };
		if (command !== "cargo") return originalSync(command, args, options);
		assert.equal(args[0], "metadata"); return { status: 0, stdout: JSON.stringify({ packages }) };
	});
	const commands: string[][] = [];
	t.mock.method(childProcess, "spawn", (command: string, args: readonly string[]|undefined, options: childProcess.SpawnOptionsWithoutStdio|undefined) => {
		if (command !== "cargo") return originalSpawn(command, args, options);
		assert.ok(args);
		commands.push([...args]);
		const child = Object.assign(new EventEmitter(), { stdout: new PassThrough(), stderr: new PassThrough() });
		setImmediate(() => { child.stdout.end("test result: ok. 1 passed; 0 failed\n"); child.emit("close", 0); });
		return child;
	});
	syncBuiltinESMExports(); t.after(() => { t.mock.restoreAll(); syncBuiltinESMExports(); });
	const selected = () => commands.filter(args => args[0] === "test").flatMap(args => args.flatMap((value: string, i: number) => value === "--test" ? [`${args[args.indexOf("-p") + 1]}:${args[i + 1]}`] : []));
	const run = async (dependentTests: boolean) => {
		commands.length = 0;
		assert.equal(await fastGate({ cwd, target: join(root, "protocol-target"), dependentTests }), 0);
		assert.ok(commands.every(args => !["--ignored", "--all-features", "--no-default-features", "--features"].some(flag => args.includes(flag))), "Existing feature and ignore modes stay unchanged");
	};
	writeFileSync(join(cwd, "writer/src/lib.rs"), readFileSync(join(cwd, "writer/src/lib.rs"), "utf8") + "pub fn changed() {}\n");
	for (const dependentTests of [false, true]) {
		await run(dependentTests);
		// The dependent's integration test runs only on request; the unrelated crate's never does.
		assert.deepEqual(selected(), ["writer:contract", "writer:ignored", "writer:nested", "writer:outside", ...(dependentTests ? ["reader:consumer"] : [])]);
		const unit = commands.find(args => args[0] === "test" && args.includes("--lib"));
		assert.ok(unit);
		assert.equal(unit.includes("reader"), dependentTests, "The existing dependent-unit opt-in stays exact");
	}
	git("restore", ".");
	writeFileSync(join(cwd, "writer/tests/contract.rs"), "#[test]\nfn contract() {}\n// changed assertion source\n");
	await run(false);
	assert.deepEqual(selected(), ["writer:contract", "writer:ignored", "writer:nested", "writer:outside"], "A changed integration target is not scheduled twice");
	git("restore", ".");
	writeFileSync(join(cwd, "integration/src/lib.rs"), "pub fn changed() {}\n");
	await run(false);
	assert.deepEqual(selected(), ["integration:only_contract"], "Integration-only crates still exercise their unchanged contract");
	assert.ok(commands.filter(args => args[0] === "test").every(args => !args.includes("--lib")), "No library unit target is invented");
	const fixtureFile = join(cwd, "writer/src/lib.rs"), before = readFileSync(fixtureFile, "utf8");
	writeFileSync(fixtureFile, before + `\nconst secret = "${"CANARY_".repeat(5)}";\n`);
	commands.length = 0;
	assert.equal(await fastGate({ cwd, target: join(root, "protocol-target") }), 1, "The unchanged credential-assignment rule runs before testing");
	assert.deepEqual(commands, [], "No Cargo build/test begins for a secrets failure");
	writeFileSync(fixtureFile, before);
	git("add", "."); git("commit", "-qm", "Changed integration\n\nitems: PRF-02");
	commands.length = 0;
	assert.equal(await fastGate({ cwd, target: join(root, "protocol-target") }), 1, "An unmapped committed card fails before testing");
	assert.deepEqual(commands, [], "No Cargo build/test begins for a failed declaration check");
});

test("prospective fast coverage checks every new commit, excludes the base and validates actual check paths", t => {
	mkdirSync("tmp", { recursive: true });
	const cwd = mkdtempSync(join(process.cwd(), "tmp/fast-coverage-"));
	t.after(() => rmSync(cwd, { recursive: true, force: true }));
	const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", "-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", stdio: "pipe" }).trim();
	git("init", "-q"); writeFileSync(join(cwd, "fixture"), "base"); git("add", "."); git("commit", "-qm", "Base\n\nitems: PRF-31");
	const base = git("rev-parse", "HEAD");
	assert.equal(committedCoverage(cwd, base).status, "pass", "The base's declarations are not this stack's work");
	writeFileSync(join(cwd, "fixture"), "first"); git("commit", "-qam", "First\n\nitems: PRF-02");
	writeFileSync(join(cwd, "fixture"), "second"); git("commit", "-qam", "Second\n\nitems: PRF-21");
	const path = join(cwd, "tools/rv-gate/coverage.json"); mkdirSync(join(cwd, "tools/rv-gate"), { recursive: true });
	const map: { items: Record<string, { checks: string[] }> } = { items: { "PRF-21": { checks: ["perf"] } } };
	writeFileSync(path, JSON.stringify(map));
	const uncovered = committedCoverage(cwd, base);
	assert.equal(uncovered.status, "fail");
	assert.match(uncovered.reason, /PRF-02/, "A mapped newest commit cannot hide an earlier missing card");
	map.items["PRF-02"] = { checks: ["exports:scripts/missing.mjs"] }; writeFileSync(path, JSON.stringify(map));
	const missing = committedCoverage(cwd, base);
	assert.equal(missing.status, "fail");
	assert.match(missing.reason, /missing\.mjs/, "A named mapping still needs a real check path");
	map.items["PRF-02"] = { checks: ["perf"] }; writeFileSync(path, JSON.stringify(map));
	assert.equal(committedCoverage(cwd, base).status, "pass");
});

test("the test binaries of a cargo test run are read from its Running lines", () => {
	const output = [
		"   Compiling richview-chart v0.1.0 (/work/richview-chart)",
		"    Finished `test` profile [unoptimized + debuginfo] target(s) in 41.20s",
		"     Running unittests src/lib.rs (/target/debug/deps/richview_chart-0123456789abcdef)",
		"running 12 tests",
		"     Running tests/line_contract.rs (/target/debug/deps/line_contract-fedcba9876543210)",
		"test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s",
		"     Running unittests src/main.rs (/target/debug/deps/richview-00112233445566ff)",
		"   Doc-tests richview_chart",
		"test a_running_example ... ok",
	].join("\n");
	assert.deepEqual(testBinaries(output), [
		"/target/debug/deps/richview_chart-0123456789abcdef",
		"/target/debug/deps/line_contract-fedcba9876543210",
		"/target/debug/deps/richview-00112233445566ff",
	]);
});

test("fast plans the News parity sequence for a change the Publish server or the renderer can carry into it, and for nothing else", async t => {
	mkdirSync("tmp", { recursive: true });
	const cwd = mkdtempSync(join(process.cwd(), "tmp/fast-parity-"));
	t.after(() => rmSync(cwd, { recursive: true, force: true }));
	const put = (file: string, source: string) => {
		mkdirSync(dirname(join(cwd, file)), { recursive: true });
		writeFileSync(join(cwd, file), source);
	};
	// The real edges: the Publish server and the builder build against core; the site crate is not among their dependencies.
	const crates: [string, string, string[]][] = [
		["richview-core", "crates/richview-core", []],
		["richview-publish-server", "crates/richview-publish-server", ["richview-core"]],
		["richview-publish", "crates/richview-publish", ["richview-core", "richview-publish-server"]],
		["richview-site", "crates/richview-site", ["richview-core"]],
	];
	put("Cargo.toml", `[workspace]\nresolver = "3"\nmembers = [${crates.map(([, dir]) => `"${dir}"`).join(", ")}]\n`);
	for (const [name, dir, deps] of crates) {
		const deplines = deps.map(dep => `${dep} = { path = "../${dep}" }`).join("\n");
		put(`${dir}/Cargo.toml`, `[package]\nname = "${name}"\nversion = "0.0.0"\nedition = "2024"\n${deps.length ? `[dependencies]\n${deplines}\n` : ""}`);
		put(`${dir}/src/lib.rs`, "pub fn value() -> u8 { 1 }\n");
	}
	put("crates/richview-publish-server/src/routes.rs", "pub fn embed_style() -> &'static str { \".rv-report__footer\" }\n");
	put("cloudflare/publish/adapter.ts", "export const adapter = 1;\n");
	put("publications/news/site.yaml", "title: News\n");
	const git = (...args: string[]) => execFileSync("git", ["-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", "-c", "commit.gpgsign=false", ...args], { cwd, encoding: "utf8", stdio: "pipe" }).trim();
	git("init", "-q"); git("add", "."); git("commit", "-qm", "Base");
	const base = git("rev-parse", "HEAD");
	const planFor = async (file: string, source: string) => {
		put(file, source);
		const lines: string[] = [];
		const log = t.mock.method(console, "log", (...args: unknown[]) => lines.push(args.join(" ")));
		try { assert.equal(await fastGate({ cwd, target: join(cwd, "protocol-cache"), base, plan: true }), 0); } finally { log.mock.restore(); }
		git("checkout", "-q", "--", ".");
		return lines.join("\n");
	};
	// The 7 December miss: one selector added to the embed hide rule in the Publish server's routes passed fast and failed the next full's parity step.
	const routes = await planFor("crates/richview-publish-server/src/routes.rs", "pub fn embed_style() -> &'static str { \".rv-report__footer,.rv-footer\" }\n");
	assert.match(routes, /publish parity \(the publish-tests step[^)]*\): richview-publish-server and richview-publish affected/, routes);
	// A renderer change reaches it through the crates that build against core.
	const core = await planFor("crates/richview-core/src/lib.rs", "pub fn value() -> u8 { 2 }\n");
	assert.match(core, /publish parity .*: richview-publish-server and richview-publish affected/, core);
	// A Worker change runs the Worker tests inside the sequence, not a second time as the Worker suite.
	const worker = await planFor("cloudflare/publish/adapter.ts", "export const adapter = 2;\n");
	assert.match(worker, /publish parity .*: cloudflare\/publish\/adapter\.ts changed/, worker);
	assert.ok(!worker.includes("tools: publish-worker"), worker);
	const news = await planFor("publications/news/site.yaml", "title: News 2\n");
	assert.match(news, /publish parity .*: publications\/news\/site\.yaml changed/, news);
	const site = await planFor("crates/richview-site/src/lib.rs", "pub fn value() -> u8 { 2 }\n");
	assert.ok(!site.includes("publish parity"), site);
});
